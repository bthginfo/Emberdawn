//! The forms painted pieces are built of, in the figure's space: balls and eggs, tubes and spikes, plates cut to an
//! outline, leaves and blades, horns and straps swept along a path, sheets that hang. Every form is coloured as it is
//! made, lighter where it faces up (as if lit from above), metal a little brighter and cooler there.

use crate::world::meshgen::{ico, MeshBuf};
use bevy::prelude::*;

/// The colour of a surface facing `n`.
pub fn tone(c: LinearRgba, metal: f32, n: Vec3) -> [f32; 4] {
    let k = 0.72 + 0.32 * (n.y * 0.5 + 0.5) + metal * 0.18 * n.y.max(0.0);
    [c.red * k, c.green * k, c.blue * k * (1.0 + 0.06 * metal), 1.0]
}

/// A paint: a colour and how much of a metal it is.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub c: LinearRgba,
    pub metal: f32,
}

pub fn paint(c: LinearRgba, metal: f32) -> Paint {
    Paint { c, metal }
}

impl Paint {
    fn at(&self, n: Vec3) -> [f32; 4] {
        tone(self.c, self.metal, n)
    }
    pub fn darker(&self, k: f32) -> Paint {
        Paint { c: self.c * k, metal: self.metal }
    }
}

/// A frame whose y axis points along `dir` (and whose z axis is as near `up` as it can be).
pub fn frame(dir: Vec3, up: Vec3) -> Quat {
    let y = dir.normalize_or(Vec3::Y);
    let mut x = up.cross(y);
    if x.length_squared() < 1e-6 {
        x = Vec3::X.cross(y);
        if x.length_squared() < 1e-6 {
            x = Vec3::Z.cross(y);
        }
    }
    let x = x.normalize();
    let z = x.cross(y);
    Quat::from_mat3(&Mat3::from_cols(x, y, z))
}

fn add(mb: &mut MeshBuf, mesh: &Mesh, tf: Transform, p: Paint) {
    mb.add(mesh, tf, move |_, _, n| p.at(n));
}

/// An egg (an ellipsoid) of these radii, turned.
pub fn egg(mb: &mut MeshBuf, at: Vec3, r: Vec3, rot: Quat, p: Paint) {
    let sub = match r.max_element() {
        m if m > 0.22 => 2,
        m if m > 0.07 => 1,
        _ => 0,
    };
    add(mb, &ico(1.0, sub), Transform::from_translation(at).with_rotation(rot).with_scale(r), p);
}

/// A ball.
pub fn ball(mb: &mut MeshBuf, at: Vec3, r: f32, p: Paint) {
    egg(mb, at, Vec3::splat(r), Quat::IDENTITY, p);
}

/// A tube from `a` to `b`, `ra` wide at `a` and `rb` at `b`, closed at its ends.
pub fn tube(mb: &mut MeshBuf, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: u32, p: Paint) {
    let d = b - a;
    let len = d.length().max(1e-4);
    let m = ConicalFrustum { radius_top: rb, radius_bottom: ra, height: len }.mesh().resolution(sides).build();
    add(mb, &m, Transform::from_translation((a + b) * 0.5).with_rotation(frame(d, Vec3::Z)), p);
}

/// A spike from its base (of this radius) to its tip.
pub fn spike(mb: &mut MeshBuf, base: Vec3, tip: Vec3, r: f32, p: Paint) {
    let d = tip - base;
    let len = d.length().max(1e-4);
    let m = Cone::new(r, len).mesh().resolution(8).build();
    add(mb, &m, Transform::from_translation(base + d * 0.5).with_rotation(frame(d, Vec3::Z)), p);
}

/// A box of these half-sizes, turned.
pub fn block(mb: &mut MeshBuf, at: Vec3, half: Vec3, rot: Quat, p: Paint) {
    let m = Cuboid::new(half.x * 2.0, half.y * 2.0, half.z * 2.0).mesh().build();
    add(mb, &m, Transform::from_translation(at).with_rotation(rot), p);
}

/// A hoop (a torus) about `normal`, of this radius and this thickness.
pub fn hoop(mb: &mut MeshBuf, at: Vec3, normal: Vec3, r: f32, thick: f32, p: Paint) {
    hoop_scaled(mb, at, normal, r, thick, Vec3::ONE, p);
}

/// A hoop stretched (in its own plane: x and z) to an oval.
pub fn hoop_scaled(mb: &mut MeshBuf, at: Vec3, normal: Vec3, r: f32, thick: f32, scale: Vec3, p: Paint) {
    let m = Torus::new((r - thick).max(0.001), r + thick)
        .mesh()
        .minor_resolution(if thick > 0.03 {
            5
        } else if thick > 0.018 {
            4
        } else {
            3
        })
        .major_resolution(if r > 0.3 {
            16
        } else if r > 0.12 {
            12
        } else {
            9
        })
        .build();
    add(mb, &m, Transform::from_translation(at).with_rotation(frame(normal, Vec3::Z)).with_scale(scale), p);
}

/// A shell cut from an egg: the triangles whose middle (on the unit ball) `keep` keeps; seen from outside.
pub fn shell(mb: &mut MeshBuf, at: Vec3, r: Vec3, rot: Quat, keep: impl Fn(Vec3) -> bool, sub: u32, p: Paint) {
    let m = ico(1.0, sub);
    let mut whole = MeshBuf::default();
    whole.add(&m, Transform::IDENTITY, |_, _, _| [1.0; 4]);
    for t in whole.idx.chunks_exact(3) {
        let c = (Vec3::from(whole.pos[t[0] as usize]) + Vec3::from(whole.pos[t[1] as usize]) + Vec3::from(whole.pos[t[2] as usize])) / 3.0;
        if !keep(c) {
            continue;
        }
        for &i in t {
            let pos = at + rot * (Vec3::from(whole.pos[i as usize]) * r);
            let n = (rot * (Vec3::from(whole.nrm[i as usize]) / r)).normalize_or_zero();
            mb.idx.push(mb.pos.len() as u32);
            mb.pos.push(pos.to_array());
            mb.nrm.push(n.to_array());
            mb.col.push(p.at(n));
        }
    }
}

/// A shell as `shell`, seen from both sides (the inside a little darker): for brims, hoods and collars one looks into.
pub fn shell2(mb: &mut MeshBuf, at: Vec3, r: Vec3, rot: Quat, keep: impl Fn(Vec3) -> bool + Copy, sub: u32, p: Paint) {
    shell(mb, at, r, rot, keep, sub, p);
    let mut inside = MeshBuf::default();
    shell(&mut inside, at, r * 0.97, rot, keep, sub, p.darker(0.6));
    for n in inside.nrm.iter_mut() {
        *n = (-Vec3::from(*n)).to_array();
    }
    for t in inside.idx.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    mb.append(&inside);
}

/// A flat triangle with its own colour (by the way it faces).
fn tri(mb: &mut MeshBuf, a: Vec3, b: Vec3, c: Vec3, p: Paint) {
    let n = (b - a).cross(c - a).normalize_or_zero();
    mb.tri(a, b, c, p.at(n));
}

/// A leaf (or a blade, a feather, a fin): a flat lozenge from its base along `dir` (its length), `width` across at
/// its widest (a third of the way), `thick` through, its flat side facing `normal`.
pub fn leaf(mb: &mut MeshBuf, base: Vec3, dir: Vec3, normal: Vec3, width: f32, thick: f32, p: Paint) {
    let tip = base + dir;
    let side = normal.cross(dir).normalize_or(Vec3::X) * width * 0.5;
    let n = normal.normalize_or(Vec3::Z) * thick * 0.5;
    let m = base + dir * 0.36;
    let (l, r, f, k) = (m + side, m - side, m + n, m - n);
    for (a, b) in [(base, l), (l, tip), (tip, r), (r, base)] {
        tri(mb, a, b, f, p);
        tri(mb, b, a, k, p);
    }
}

/// A plate cut to an outline (in its own plane, x across and y up, star-shaped about its first point), `thick`
/// through, placed by `tf`.
pub fn plate(mb: &mut MeshBuf, outline: &[Vec2], thick: f32, tf: Transform, p: Paint) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    // (wound counter-clockwise, so that its face looks out along +z)
    let area: f32 = (0..n).map(|i| outline[i].perp_dot(outline[(i + 1) % n])).sum();
    let flipped: Vec<Vec2>;
    let outline = if area < 0.0 {
        flipped = outline.iter().rev().copied().collect();
        &flipped[..]
    } else {
        outline
    };
    let c: Vec2 = outline.iter().copied().sum::<Vec2>() / n as f32;
    let h = thick * 0.5;
    let at = |v: Vec2, z: f32| tf.transform_point(Vec3::new(v.x, v.y, z));
    let (cf, cb) = (at(c, h), at(c, -h));
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        tri(mb, cf, at(a, h), at(b, h), p);
        tri(mb, cb, at(b, -h), at(a, -h), p);
        let (a0, a1, b0, b1) = (at(a, h), at(a, -h), at(b, h), at(b, -h));
        tri(mb, a0, a1, b1, p);
        tri(mb, a0, b1, b0, p);
    }
}

/// A tube swept along a path (a horn, a tusk, a strap, a branch, a lock of fur): its radius at every point, its
/// cross-section `flat` times as deep (toward `up`) as it is wide; closed at both ends.
pub fn sweep(mb: &mut MeshBuf, path: &[Vec3], radii: &[f32], flat: f32, up: Vec3, sides: usize, p: Paint) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let base = mb.pos.len() as u32;
    let mut prev_x: Option<Vec3> = None;
    for i in 0..n {
        let t = if i == 0 {
            path[1] - path[0]
        } else if i == n - 1 {
            path[n - 1] - path[n - 2]
        } else {
            path[i + 1] - path[i - 1]
        }
        .normalize_or(Vec3::Y);
        // (carried along the path, so that it does not twist)
        let x = match prev_x {
            Some(px) => (px - t * px.dot(t)).normalize_or(up.cross(t).normalize_or(Vec3::X)),
            None => up.cross(t).normalize_or(Vec3::X.cross(t).normalize_or(Vec3::Z)),
        };
        prev_x = Some(x);
        let z = x.cross(t);
        let r = radii[i.min(radii.len() - 1)];
        for j in 0..sides {
            let a = j as f32 / sides as f32 * std::f32::consts::TAU;
            let off = x * a.cos() * r + z * a.sin() * r * flat;
            let nrm = (x * a.cos() + z * a.sin() / flat.max(0.05)).normalize_or_zero();
            mb.pos.push((path[i] + off).to_array());
            mb.nrm.push(nrm.to_array());
            mb.col.push(p.at(nrm));
        }
    }
    let s = sides as u32;
    for i in 0..n as u32 - 1 {
        for j in 0..s {
            let a = base + i * s + j;
            let b = base + i * s + (j + 1) % s;
            let c = a + s;
            let d = b + s;
            mb.idx.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    // (the ends closed)
    for (ring, toward) in [(0u32, path[0] - path[1]), (n as u32 - 1, path[n - 1] - path[n - 2])] {
        let centre = path[ring as usize];
        let nrm = toward.normalize_or(Vec3::Y);
        let ci = mb.pos.len() as u32;
        mb.pos.push(centre.to_array());
        mb.nrm.push(nrm.to_array());
        mb.col.push(p.at(nrm));
        for j in 0..s {
            let a = base + ring * s + j;
            let b = base + ring * s + (j + 1) % s;
            if ring == 0 {
                mb.idx.extend_from_slice(&[ci, b, a]);
            } else {
                mb.idx.extend_from_slice(&[ci, a, b]);
            }
        }
    }
}

/// A horn: from its root along `dir`, curling toward `curl` as it goes, tapering to a point.
pub fn horn(mb: &mut MeshBuf, root: Vec3, dir: Vec3, curl: Vec3, len: f32, r: f32, p: Paint) {
    let k = 5;
    let mut path = Vec::with_capacity(k + 1);
    let mut radii = Vec::with_capacity(k + 1);
    let d = dir.normalize_or(Vec3::Y);
    for i in 0..=k {
        let f = i as f32 / k as f32;
        path.push(root + d * len * f + curl * len * f * f);
        radii.push(r * (1.0 - f * 0.92));
    }
    // (thin ones, legs and claws, need fewer sides)
    sweep(mb, &path, &radii, 1.0, Vec3::Z, if r < 0.035 { 4 } else { 6 }, p);
}

/// A sheet hanging (a cape, a tabard, a loincloth): from its top edge (`tl` to `tr`, its left to its right as seen
/// from outside), `len` down along `down`, widening by `flare` at its foot and bowed out by `bow` along `out`;
/// `tatter` cuts its foot into teeth. It falls in pleats that deepen toward its foot (outward, so that none goes into
/// the body), its hem a little longer in the middle. Seen from both sides: `inner` toward the body, `outer` away
/// from it. Returns the points along its hem.
#[allow(clippy::too_many_arguments)]
pub fn sheet(mb: &mut MeshBuf, tl: Vec3, tr: Vec3, down: Vec3, out: Vec3, len: f32, flare: f32, bow: f32, tatter: f32, thick: f32, inner: Paint, outer: Paint) -> Vec<Vec3> {
    let across = (tr - tl).normalize_or(Vec3::X);
    let width = (tr - tl).length();
    // (narrow sheets need fewer columns to hang and fold)
    let (cols, rows) = (if width < 0.45 { 4usize } else { 6 }, 4usize);
    let out = out.normalize_or(Vec3::Z);
    let mid = (tl + tr) * 0.5;
    let at = |u: f32, v: f32| -> Vec3 {
        let i = (u * cols as f32).round() as usize;
        let w = width * (1.0 + flare * v);
        let x = 2.0 * u - 1.0;
        // (the teeth of a tattered foot: every other column shorter)
        let teeth = if v > 0.99 && i % 2 == 1 { tatter * len / rows as f32 } else { 0.0 };
        let hem = v * v * 0.05 * len * (1.0 - x * x);
        // (every other column standing out: pleats)
        let pleat = if i % 2 == 1 && i < cols { (0.012 + 0.05 * width) * v.sqrt() } else { 0.0 };
        mid + across * (u - 0.5) * w + down * (len * v + hem - teeth) + out * (bow * (v * std::f32::consts::FRAC_PI_2).sin() + bow * 0.3 * (1.0 - x * x) + pleat)
    };
    drape(mb, cols, rows, at, thick, out, inner, outer);
    // (its hem, for a border along it)
    (0..=cols).map(|i| at(i as f32 / cols as f32, 1.0) + out * thick).collect()
}

/// A crescent moon in the xy plane about `at` (its horns up and to the sides), `r` across, `thick` through.
pub fn crescent(mb: &mut MeshBuf, at: Vec3, r: f32, thick: f32, rot: Quat, p: Paint) {
    let k = 8;
    let path: Vec<Vec3> = (0..=k).map(|i| at + rot * (Vec2::from_angle(-0.5 + i as f32 / k as f32 * 4.14).extend(0.0) * r)).collect();
    let radii: Vec<f32> = (0..=k).map(|i| r * 0.24 * (i as f32 / k as f32 * std::f32::consts::PI).sin().max(0.08)).collect();
    sweep(mb, &path, &radii, thick / (r * 0.24), rot * Vec3::Z, 7, p);
}

/// A gem: a small bright stone (drawn with the glowing pieces).
pub fn gem(mb: &mut MeshBuf, at: Vec3, r: f32, light: LinearRgba) {
    mb.add_solid(&ico(r, if r > 0.07 { 1 } else { 0 }), Transform::from_translation(at), LinearRgba::rgb(light.red, light.green, light.blue));
}

/// A crystal: a long six-sided stone with pointed ends, along `dir`, cut in flat facets.
pub fn crystal(mb: &mut MeshBuf, at: Vec3, dir: Vec3, r: f32, p: Paint) {
    let len = dir.length();
    let d = dir.normalize_or(Vec3::Y);
    let q = frame(d, Vec3::Z);
    let pt = |j: usize, h: f32| {
        let a = j as f32 / 6.0 * std::f32::consts::TAU;
        at + q * Vec3::new(a.cos() * r, h, a.sin() * r)
    };
    let (foot, tip) = (at, at + d * len);
    for j in 0..6 {
        let (a0, a1, c0, c1) = (pt(j, len * 0.2), pt(j + 1, len * 0.2), pt(j, len * 0.8), pt(j + 1, len * 0.8));
        tri(mb, a0, c0, a1, p);
        tri(mb, a1, c0, c1, p);
        tri(mb, c0, tip, c1, p);
        tri(mb, a0, a1, foot, p);
    }
}

/// A body turned on a lathe about the y axis of `rot`, placed at `at`: `profile` its (radius, height) from its foot to
/// its top, `squash` how wide (x) and how deep (z) it is for its radius. `shape(angle, ring)` gives every point a
/// radius factor (x) and a lift (y), the angle 0 at its front (+z) and growing toward +x, so that a helm has its visor
/// and its keel, a skirt its folds and a mantle its points; `paint(angle, ring)` colours it (rings at almost the same
/// height make a crisp band). Its ends are closed where their radius is not nothing; its normals are read from the
/// shape as it comes out, so that folds and ledges catch the light.
#[allow(clippy::too_many_arguments)]
pub fn lathe(mb: &mut MeshBuf, at: Vec3, rot: Quat, profile: &[Vec2], sides: usize, squash: Vec2, shape: impl Fn(f32, usize) -> Vec2, paint: impl Fn(f32, usize) -> Paint) {
    turn(mb, at, rot, profile, sides, squash, shape, paint, true);
}

/// A lathe left open at its ends (a shell: a cap, a hood).
#[allow(clippy::too_many_arguments)]
pub fn lathe_open(mb: &mut MeshBuf, at: Vec3, rot: Quat, profile: &[Vec2], sides: usize, squash: Vec2, shape: impl Fn(f32, usize) -> Vec2, paint: impl Fn(f32, usize) -> Paint) {
    turn(mb, at, rot, profile, sides, squash, shape, paint, false);
}

#[allow(clippy::too_many_arguments)]
fn turn(mb: &mut MeshBuf, at: Vec3, rot: Quat, profile: &[Vec2], sides: usize, squash: Vec2, shape: impl Fn(f32, usize) -> Vec2, paint: impl Fn(f32, usize) -> Paint, caps: bool) {
    let rings = profile.len();
    if rings < 2 || sides < 3 {
        return;
    }
    let ang = |j: usize| j as f32 / sides as f32 * std::f32::consts::TAU;
    let mut pts = Vec::with_capacity(rings * sides);
    for (i, pr) in profile.iter().enumerate() {
        for j in 0..sides {
            let a = ang(j);
            let k = shape(a, i);
            let r = pr.x * k.x;
            pts.push(Vec3::new(a.sin() * r * squash.x, pr.y + k.y, a.cos() * r * squash.y));
        }
    }
    // (a profile may run down, as a mantle's does: then its rings are joined the other way round, so that it is
    // always seen from outside)
    let up = profile[rings - 1].y + shape(0.0, rings - 1).y >= profile[0].y + shape(0.0, 0).y;
    let sign = if up { 1.0 } else { -1.0 };
    let base = mb.pos.len() as u32;
    for i in 0..rings {
        let (ia, ib) = (i.saturating_sub(1), (i + 1).min(rings - 1));
        let d = (profile[ib] - profile[ia]) * sign;
        for j in 0..sides {
            let a = ang(j);
            let radial = Vec3::new(a.sin() / squash.x.max(0.01), 0.0, a.cos() / squash.y.max(0.01)).normalize_or_zero();
            let guess = (radial * d.y - Vec3::Y * d.x).normalize_or(Vec3::Y);
            let tu = pts[i * sides + (j + 1) % sides] - pts[i * sides + (j + sides - 1) % sides];
            let tv = pts[ib * sides + j] - pts[ia * sides + j];
            // (read from the shape as it is; where it has none, at a point, from its profile)
            let n = tu.cross(tv) * sign;
            let n = if n.length_squared() > 1e-10 { n.normalize() } else { guess };
            let n = rot * n;
            mb.pos.push((at + rot * pts[i * sides + j]).to_array());
            mb.nrm.push(n.to_array());
            mb.col.push(paint(a, i).at(n));
        }
    }
    let s = sides as u32;
    for i in 0..rings as u32 - 1 {
        for j in 0..s {
            let a = base + i * s + j;
            let b = base + i * s + (j + 1) % s;
            let c = a + s;
            let d = b + s;
            if up {
                mb.idx.extend_from_slice(&[a, b, c, b, d, c]);
            } else {
                mb.idx.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }
    // (the ends closed)
    for (ring, up) in [(0usize, -sign), (rings - 1, sign)] {
        if !caps || profile[ring].x < 1e-3 {
            continue;
        }
        let n = rot * Vec3::Y * up;
        let ci = mb.pos.len() as u32;
        let mid: Vec3 = (0..sides).map(|j| pts[ring * sides + j]).sum::<Vec3>() / sides as f32;
        mb.pos.push((at + rot * mid).to_array());
        mb.nrm.push(n.to_array());
        mb.col.push(paint(0.0, ring).at(n));
        for j in 0..sides {
            mb.pos.push((at + rot * pts[ring * sides + j]).to_array());
            mb.nrm.push(n.to_array());
            mb.col.push(paint(ang(j), ring).at(n));
        }
        for j in 0..s {
            let (a, b) = (ci + 1 + j, ci + 1 + (j + 1) % s);
            if up > 0.0 {
                mb.idx.extend_from_slice(&[ci, a, b]);
            } else {
                mb.idx.extend_from_slice(&[ci, b, a]);
            }
        }
    }
}

/// A lathe with no shaping, in one paint.
pub fn turned(mb: &mut MeshBuf, at: Vec3, rot: Quat, profile: &[Vec2], sides: usize, p: Paint) {
    lathe(mb, at, rot, profile, sides, Vec2::ONE, |_, _| Vec2::X, |_, _| p);
}

/// Cloth hanging (a cape, a tabard): `cols` × `rows` cells whose points `at(u, v)` gives (u across from 0 to 1, v down
/// from 0 to 1); seen from both sides, `thick` apart, its `outer` paint on the side facing `out` and `inner` on the
/// other. Its normals follow its folds, so that they shade as cloth does.
#[allow(clippy::too_many_arguments)]
pub fn drape(mb: &mut MeshBuf, cols: usize, rows: usize, at: impl Fn(f32, f32) -> Vec3, thick: f32, out: Vec3, inner: Paint, outer: Paint) {
    let (w, h) = (cols + 1, rows + 1);
    let pts: Vec<Vec3> = (0..h).flat_map(|j| (0..w).map(move |i| (i, j))).map(|(i, j)| at(i as f32 / cols as f32, j as f32 / rows as f32)).collect();
    let p = |i: usize, j: usize| pts[j * w + i];
    let mut nrm = Vec::with_capacity(pts.len());
    for j in 0..h {
        for i in 0..w {
            let tu = p((i + 1).min(cols), j) - p(i.saturating_sub(1), j);
            let tv = p(i, (j + 1).min(rows)) - p(i, j.saturating_sub(1));
            nrm.push(tu.cross(tv).normalize_or(out));
        }
    }
    // (which way the cloth faces: its outer side is the one toward `out`)
    let flip = if nrm[(h / 2) * w + w / 2].dot(out) < 0.0 { -1.0 } else { 1.0 };
    for side in [1.0f32, -1.0] {
        let paint = if side > 0.0 { outer } else { inner };
        let base = mb.pos.len() as u32;
        for (q, n) in pts.iter().zip(nrm.iter()) {
            let n = *n * flip * side;
            mb.pos.push((*q + n * thick * 0.5).to_array());
            mb.nrm.push(n.to_array());
            mb.col.push(paint.at(n));
        }
        let wide = w as u32;
        let front = (side > 0.0) == (flip > 0.0);
        for j in 0..rows as u32 {
            for i in 0..cols as u32 {
                let a = base + j * wide + i;
                let b = a + 1;
                let c = a + wide;
                let d = c + 1;
                if front {
                    mb.idx.extend_from_slice(&[a, b, c, b, d, c]);
                } else {
                    mb.idx.extend_from_slice(&[a, c, b, b, c, d]);
                }
            }
        }
    }
}

/// A plate cut to an outline (as `plate`: x across, y up, star-shaped about its middle), its face lying on `face(v)`
/// (how far forward the face is at a point: a shield bent back at its sides, swelling at its middle), `thick` through,
/// placed by `tf`, its back painted `back`. Its face is cut into rings so that it can bend.
pub fn panel(mb: &mut MeshBuf, outline: &[Vec2], thick: f32, face: impl Fn(Vec2) -> f32, tf: Transform, p: Paint, back_paint: Paint) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    let area: f32 = (0..n).map(|i| outline[i].perp_dot(outline[(i + 1) % n])).sum();
    let flipped: Vec<Vec2>;
    let outline = if area < 0.0 {
        flipped = outline.iter().rev().copied().collect();
        &flipped[..]
    } else {
        outline
    };
    let c: Vec2 = outline.iter().copied().sum::<Vec2>() / n as f32;
    let rings = [0.0f32, 0.5, 1.0];
    let normal = |v: Vec2| {
        let e = 0.01;
        let dx = (face(v + Vec2::X * e) - face(v - Vec2::X * e)) / (2.0 * e);
        let dy = (face(v + Vec2::Y * e) - face(v - Vec2::Y * e)) / (2.0 * e);
        Vec3::new(-dx, -dy, 1.0).normalize()
    };
    let rot = tf.rotation;
    for back in [false, true] {
        let base = mb.pos.len() as u32;
        for t in rings {
            for i in 0..n {
                let v = c + (outline[i] - c) * t;
                let z = face(v) - if back { thick } else { 0.0 };
                let nn = if back { -normal(v) } else { normal(v) };
                let wn = (rot * nn).normalize_or_zero();
                mb.pos.push(tf.transform_point(Vec3::new(v.x, v.y, z)).to_array());
                mb.nrm.push(wn.to_array());
                mb.col.push(if back { back_paint.at(wn) } else { p.at(wn) });
            }
        }
        let nn = n as u32;
        for k in 0..rings.len() as u32 - 1 {
            for i in 0..nn {
                let a = base + k * nn + i;
                let b = base + k * nn + (i + 1) % nn;
                let cc = a + nn;
                let d = b + nn;
                // (the outline runs counter-clockwise, the rings outward: the face looks along +z)
                if back {
                    mb.idx.extend_from_slice(&[a, b, cc, b, d, cc]);
                } else {
                    mb.idx.extend_from_slice(&[a, cc, b, b, cc, d]);
                }
            }
        }
    }
    // the edge all round
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (fa, fb) = (face(a), face(b));
        let q = |v: Vec2, z: f32| tf.transform_point(Vec3::new(v.x, v.y, z));
        tri(mb, q(a, fa), q(a, fa - thick), q(b, fb - thick), p);
        tri(mb, q(a, fa), q(b, fb - thick), q(b, fb), p);
    }
}

/// A rim along a closed outline lying on a face (as `panel`'s), standing `lift` before it.
pub fn rim(mb: &mut MeshBuf, outline: &[Vec2], face: impl Fn(Vec2) -> f32, lift: f32, r: f32, tf: Transform, p: Paint) {
    let mut path: Vec<Vec3> = outline.iter().map(|v| tf.transform_point(Vec3::new(v.x, v.y, face(*v) + lift))).collect();
    if let Some(first) = path.first().copied() {
        path.push(first);
    }
    let nrm = tf.rotation * Vec3::Z;
    sweep(mb, &path, &[r], 1.0, nrm, 4, p);
}
