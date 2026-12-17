#!/usr/bin/env python3
"""Brings a Polyfork creature into the game's set of clips: Idle, Walk and Run.

Creatures that fly (Fly, Fly fast) are always on the wing: their Idle and Walk become the Fly clip, their Run the
Fly fast clip. Those that swim (Swim, Swim fast) swim through the air: Walk is Swim, Run is Swim fast. Clips the game
never plays are dropped afterwards by tools/strip_anims.py.
Usage: python3 tools/import_creature.py <in.glb> <out.glb> [fly|swim|walk]
"""
import json, struct, sys

def main(src, dst, mode):
    raw = open(src, 'rb').read()
    jlen = struct.unpack('<I', raw[12:16])[0]
    j = json.loads(raw[20:20 + jlen])
    rest = raw[20 + jlen:]
    anims = j.get('animations', [])
    by = {a.get('name'): a for a in anims}
    def clone(a, name):
        b = json.loads(json.dumps(a))
        b['name'] = name
        return b
    out = []
    if mode == 'fly':
        fly = by.get('Fly') or by.get('Idle')
        fast = by.get('Fly fast') or fly
        out = [clone(fly, 'Idle'), clone(fly, 'Walk'), clone(fast, 'Run')]
    elif mode == 'swim':
        out = [clone(by['Idle'], 'Idle'), clone(by.get('Swim') or by['Idle'], 'Walk'), clone(by.get('Swim fast') or by.get('Swim'), 'Run')]
    else:
        walk = by.get('Walk') or by.get('Crawl')
        out = [clone(by['Idle'], 'Idle'), clone(walk, 'Walk'), clone(by.get('Run') or walk, 'Run')]
    j['animations'] = out
    js = json.dumps(j, separators=(',', ':')).encode()
    while len(js) % 4:
        js += b' '
    total = 12 + 8 + len(js) + len(rest)
    open(dst, 'wb').write(struct.pack('<4sII', b'glTF', 2, total) + struct.pack('<II', len(js), 0x4E4F534A) + js + rest)

if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else 'walk')
