#!/usr/bin/env python3
"""Removes from the figures' GLB files every animation clip the game never plays.

The KayKit figures come with 76 to 95 clips each; the game asks for about thirty by name
(`Anim::clips()` in src/assets.rs, plus the bat's "Fly"). The rest was most of each file.
The creatures' clips are sampled at 120 keys a second; those are thinned to 30.
Run from the repository root after adding or replacing a figure:  python3 tools/strip_anims.py
A file with nothing to remove is left untouched.
"""
import glob, json, re, struct, sys

def wanted():
    src = open('src/assets.rs', encoding='utf-8').read()
    body = src[src.index('pub fn clips(self)'):src.index('pub fn looping(self)')]
    return set(re.findall(r'"([^"]+)"', body)) | {'Fly'}

SIZES = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

def thin(j, bin_):
    """Clips sampled far more finely than they are played (the creatures' come at 120 keys a second) keep about
    thirty keys a second: the game blends between keys, and no screen shows more. The first and last key stay."""
    bin_ = bytearray(bin_)
    acc, views = j['accessors'], j['bufferViews']
    done = {}
    def take(i, keys):
        a = acc[i]
        if (i, tuple(keys)) in done or a.get('componentType') != 5126:
            return
        done[(i, tuple(keys))] = True
        n = SIZES[a['type']] * 4
        v = views[a['bufferView']]
        assert 'byteStride' not in v
        start = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        data = b''.join(bin_[start + k * n:start + (k + 1) * n] for k in keys)
        while len(bin_) % 4:
            bin_.append(0)
        views.append({'buffer': 0, 'byteOffset': len(bin_), 'byteLength': len(data)})
        bin_.extend(data)
        a['bufferView'], a['count'] = len(views) - 1, len(keys)
        a.pop('byteOffset', None)
    any_ = False
    plans = {}
    for an in j.get('animations', []):
        for s in an['samplers']:
            a = acc[s['input']]
            if s.get('interpolation', 'LINEAR') != 'LINEAR' or a['count'] < 8 or 'max' not in a:
                continue
            rate = (a['count'] - 1) / max(a['max'][0] - a.get('min', [0])[0], 1e-6)
            step = int(round(rate / 30.0))
            if step < 2 or acc[s['output']]['count'] != a['count']:
                continue
            keys = list(range(0, a['count'] - 1, step)) + [a['count'] - 1]
            plans.setdefault(s['input'], keys)
            plans.setdefault(s['output'], keys)
            if plans[s['input']] != keys or plans[s['output']] != keys:
                raise SystemExit('one key list shared by clips of different lengths')
    for i, keys in plans.items():
        take(i, keys)
        any_ = True
    return bytes(bin_), any_

def strip(path, keep):
    raw = open(path, 'rb').read()
    magic, version, _ = struct.unpack('<4sII', raw[:12])
    assert magic == b'glTF' and version == 2, path
    jlen, jtype = struct.unpack('<II', raw[12:20])
    assert jtype == 0x4E4F534A
    j = json.loads(raw[20:20 + jlen])
    off = 20 + jlen
    blen, btype = struct.unpack('<II', raw[off:off + 8])
    assert btype == 0x004E4942 and len(j['buffers']) == 1
    bin_ = raw[off + 8:off + 8 + blen]

    anims = j.get('animations', [])
    kept = [a for a in anims if a.get('name') in keep]
    j['animations'] = kept
    bin_, thinned = thin(j, bin_)
    if len(kept) == len(anims) and not thinned:
        return None
    if not kept:
        del j['animations']

    # every accessor still in use
    used = set()
    for m in j.get('meshes', []):
        for p in m['primitives']:
            used.update(p.get('attributes', {}).values())
            if 'indices' in p:
                used.add(p['indices'])
            for t in p.get('targets', []):
                used.update(t.values())
    for s in j.get('skins', []):
        if 'inverseBindMatrices' in s:
            used.add(s['inverseBindMatrices'])
    for a in kept:
        for s in a['samplers']:
            used.update((s['input'], s['output']))
    amap = {old: new for new, old in enumerate(sorted(used))}
    accessors = [j['accessors'][i] for i in sorted(used)]
    assert not any('sparse' in a for a in accessors), 'sparse accessors are not handled'

    # every buffer view still in use, and the binary made anew from those alone
    views = {a['bufferView'] for a in accessors if 'bufferView' in a}
    views |= {i['bufferView'] for i in j.get('images', []) if 'bufferView' in i}
    vmap = {old: new for new, old in enumerate(sorted(views))}
    out = bytearray()
    new_views = []
    for old in sorted(views):
        v = dict(j['bufferViews'][old])
        start = v.get('byteOffset', 0)
        while len(out) % 4:
            out.append(0)
        v['byteOffset'] = len(out)
        out += bin_[start:start + v['byteLength']]
        new_views.append(v)
    while len(out) % 4:
        out.append(0)

    for a in accessors:
        if 'bufferView' in a:
            a['bufferView'] = vmap[a['bufferView']]
    for i in j.get('images', []):
        if 'bufferView' in i:
            i['bufferView'] = vmap[i['bufferView']]
    for m in j.get('meshes', []):
        for p in m['primitives']:
            p['attributes'] = {k: amap[v] for k, v in p['attributes'].items()}
            if 'indices' in p:
                p['indices'] = amap[p['indices']]
            if 'targets' in p:
                p['targets'] = [{k: amap[v] for k, v in t.items()} for t in p['targets']]
    for s in j.get('skins', []):
        if 'inverseBindMatrices' in s:
            s['inverseBindMatrices'] = amap[s['inverseBindMatrices']]
    for a in kept:
        for s in a['samplers']:
            s['input'], s['output'] = amap[s['input']], amap[s['output']]
    j['accessors'], j['bufferViews'] = accessors, new_views
    j['buffers'][0]['byteLength'] = len(out)

    js = json.dumps(j, separators=(',', ':'), ensure_ascii=False).encode('utf-8')
    js += b' ' * (-len(js) % 4)
    total = 12 + 8 + len(js) + 8 + len(out)
    data = struct.pack('<4sII', b'glTF', 2, total) + struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(out), 0x004E4942) + bytes(out)
    open(path, 'wb').write(data)
    return len(raw), len(data), len(anims), len(kept)

if __name__ == '__main__':
    keep = wanted()
    saved = 0
    for f in sorted(glob.glob('assets/models/chars/*.glb') + glob.glob('assets/models/creatures/*.glb')):
        r = strip(f, keep)
        if r:
            saved += r[0] - r[1]
            print(f'{f}: {r[2]} -> {r[3]} clips (keys thinned to 30 a second where finer), {r[0] // 1024} -> {r[1] // 1024} KB')
    print(f'saved {saved / 1048576:.1f} MB')
