//! The ornaments of a motif, the same on every piece of a set: what stands out from a piece (`spike`: a tuft of fur, a
//! bone spike, a spider's leg, a stud, a shell, a rivet, a crystal, a shard, a tusk, leaves, a ray of the sun, a
//! dragon's horn, a floating rune), what crowns a helm (`crest`: wolf's ears, a ridge of bones, mandibles, a plume, a
//! fin, a crown of crystals or shards, horns, antlers, a sun disc, dragon's horns, a ring of runes), and what is shown
//! on a breast, a shield or a buckle (`emblem`: a wolf's head, a skull, a spider, a buckle, a scallop, an ember core, a
//! snowflake, an eye, crossed tusks, a rosette of leaves, a sun, a dragon's eye, a rune). Glowing parts go to `glow`.

use super::forms::{self, *};
use super::style::{gold, hex, Motif, Style};
use crate::world::meshgen::MeshBuf;
use bevy::prelude::*;

fn lit(c: LinearRgba) -> Paint {
    paint(c, 0.0)
}

fn bone_white() -> LinearRgba {
    hex(0xe0d6b8)
}

fn fur_of(s: &Style) -> LinearRgba {
    if s.set == 1 {
        hex(0x8a8a90)
    } else {
        hex(0x7a6048).mix(&s.f.base, 0.3)
    }
}

/// What stands out from a piece at `at`, pointing along `out` (a unit), `k` long.
pub fn spike(mb: &mut MeshBuf, glow: &mut MeshBuf, s: &Style, at: Vec3, out: Vec3, k: f32) {
    let out = out.normalize_or(Vec3::Y);
    let side = out.cross(if out.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y }).normalize_or(Vec3::X);
    let up = side.cross(out).normalize_or(Vec3::Y);
    let m = s.metal();
    match s.motif {
        Motif::Fur => {
            let c = fur_of(s);
            for (i, a) in [-0.5f32, 0.0, 0.5].iter().enumerate() {
                let d = (out + side * *a * 0.8 + up * 0.2).normalize() * k * (0.8 + 0.2 * (i == 1) as u8 as f32);
                leaf(mb, at, d, up, k * 0.38, k * 0.14, paint(c * (0.9 + 0.1 * i as f32), 0.0));
            }
        }
        Motif::Bone | Motif::Tusk => {
            let c = bone_white();
            if s.motif == Motif::Tusk {
                horn(mb, at, out, up * 0.5, k * 1.1, k * 0.2, paint(c, 0.1));
            } else {
                ball(mb, at, k * 0.16, paint(c * 0.9, 0.1));
                forms::spike(mb, at, at + out * k, k * 0.13, paint(c, 0.1));
            }
        }
        Motif::Chitin => {
            horn(mb, at, out, -up * 0.6, k * 1.1, k * 0.13, paint(s.accent(), 0.7));
            if s.tier >= 2 {
                gem(glow, at + out * k * 0.95 - up * k * 0.55, k * 0.06, s.light());
            }
        }
        Motif::Strap => {
            ball(mb, at, k * 0.13, paint(hex(0xc8a050), 0.9));
        }
        Motif::Shell => {
            let c = hex(0xe8dcc8);
            forms::spike(mb, at, at + out * k * 0.8, k * 0.2, paint(c, 0.3));
            hoop(mb, at + out * k * 0.18, out, k * 0.17, k * 0.035, paint(c * 0.8, 0.3));
            hoop(mb, at + out * k * 0.4, out, k * 0.12, k * 0.03, paint(c * 0.8, 0.3));
        }
        Motif::Forge => {
            block(mb, at + out * k * 0.12, Vec3::new(k * 0.16, k * 0.16, k * 0.16), frame(out, up), paint(s.base() * 0.7, 0.9));
            if s.tier >= 2 {
                gem(glow, at + out * k * 0.3, k * 0.07, s.light());
            }
        }
        Motif::Ice => {
            let p = paint(hex(0xd8f0ff), 0.9);
            crystal(mb, at, out * k * 1.1, k * 0.11, p);
            crystal(mb, at, (out + side * 0.5).normalize() * k * 0.7, k * 0.08, p);
            crystal(mb, at, (out - side * 0.5 + up * 0.2).normalize() * k * 0.6, k * 0.07, p);
            if s.tier >= 3 {
                gem(glow, at + out * k * 0.5, k * 0.07, s.light());
            }
        }
        Motif::Veil => {
            leaf(mb, at, out * k * 1.2, up, k * 0.22, k * 0.08, paint(s.base() * 0.8, 0.5));
            if s.tier >= 2 {
                gem(glow, at + out * k * 1.2, k * 0.06, s.light());
            }
        }
        Motif::Leaf => {
            let c = hex(0x6ab04a).mix(&s.f.base, 0.1);
            leaf(mb, at, (out + side * 0.4).normalize() * k, up, k * 0.4, k * 0.06, paint(c, 0.0));
            leaf(mb, at, (out - side * 0.4).normalize() * k * 0.85, up, k * 0.36, k * 0.06, paint(c * 0.85, 0.0));
            tube(mb, at, at + out * k * 0.5, k * 0.04, k * 0.02, 5, paint(hex(0x6a4a2a), 0.0));
        }
        Motif::Sun => {
            forms::spike(mb, at, at + out * k, k * 0.12, paint(gold(), 1.0));
            gem(glow, at + out * k * 0.25, k * 0.08, s.light());
        }
        Motif::Dragon => {
            horn(mb, at, out, -up * 0.3 + side * 0.0 - out * 0.1, k * 1.15, k * 0.17, paint(hex(0x2a1a18), 0.6));
        }
        Motif::Rune => {
            block(glow, at + out * k * 0.55, Vec3::new(k * 0.12, k * 0.18, k * 0.05), frame(up, out), lit(s.light()));
            block(mb, at + out * k * 0.55, Vec3::new(k * 0.14, k * 0.2, k * 0.04), frame(up, out), paint(hex(0x5a5a60), 0.3));
        }
        Motif::None => {
            forms::spike(mb, at, at + out * k, k * 0.14, paint(s.trim(), m.max(0.5)));
        }
    }
}

/// What crowns a helm or a hat whose top is at `top` (`k` about its size, `back` the way back).
pub fn crest(mb: &mut MeshBuf, glow: &mut MeshBuf, s: &Style, top: Vec3, k: f32) {
    let m = s.metal();
    match s.motif {
        Motif::Fur => {
            let c = fur_of(s);
            for x in [-1.0f32, 1.0] {
                leaf(mb, top + Vec3::new(x * 0.28 * k, -0.08 * k, 0.05 * k), Vec3::new(x * 0.12, 0.42, -0.04) * k, Vec3::Z, 0.26 * k, 0.08 * k, paint(c, 0.0));
            }
        }
        Motif::Bone => {
            for i in 0..5 {
                let z = 0.3 - i as f32 * 0.16;
                let y = -(z * z) * 0.6;
                forms::spike(mb, top + Vec3::new(0.0, y - 0.06, z) * k, top + Vec3::new(0.0, y + 0.26 - (i as f32 - 2.0).abs() * 0.04, z - 0.08) * k, 0.06 * k, paint(bone_white(), 0.1));
            }
        }
        Motif::Chitin => {
            for x in [-1.0f32, 1.0] {
                horn(mb, top + Vec3::new(x * 0.18, -0.12, 0.38) * k, Vec3::new(x * 0.2, 0.3, 1.0), Vec3::new(-x * 0.5, -0.9, 0.0), 0.45 * k, 0.06 * k, paint(s.accent(), 0.7));
            }
            for i in 0..3 {
                ball(mb, top + Vec3::new(0.0, 0.0, 0.15 - i as f32 * 0.22) * k, 0.12 * k, paint(s.base() * 0.8, 0.7));
            }
        }
        Motif::Strap | Motif::None => {
            // a plume, curving back
            let c = if s.motif == Motif::Strap { s.base() } else { s.trim() };
            let path: Vec<Vec3> = (0..6).map(|i| top + Vec3::new(0.0, 0.08 + (i as f32 * 0.5).sin() * 0.22, -0.06 * i as f32 - 0.02) * k).collect();
            let radii: Vec<f32> = (0..6).map(|i| (0.09 - i as f32 * 0.008) * k).collect();
            sweep(mb, &path, &radii, 2.2, Vec3::Y, 6, paint(c, 0.0));
        }
        Motif::Shell => {
            let p = paint(s.accent(), 0.4);
            plate(
                mb,
                &[Vec2::new(0.0, 0.0), Vec2::new(-0.36, 0.0), Vec2::new(-0.3, 0.2), Vec2::new(0.05, 0.42), Vec2::new(0.3, 0.28), Vec2::new(0.4, 0.0)].map(|v| v * k),
                0.05 * k,
                Transform::from_translation(top - Vec3::Y * 0.04 * k).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                p,
            );
            ball(glow, top + Vec3::new(0.0, 0.06, 0.38) * k, 0.06 * k, lit(s.light()));
        }
        Motif::Forge => {
            // a comb of iron from brow to nape, an ember-lit seam along it
            let comb = [(-0.4, -0.06), (-0.34, 0.1), (-0.18, 0.2), (0.04, 0.24), (0.24, 0.19), (0.38, 0.06), (0.42, -0.08)].map(|(x, y)| Vec2::new(x, y) * k);
            let tf = Transform::from_translation(top + Vec3::new(0.0, -0.02, -0.04) * k).with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
            plate(mb, &comb, 0.07 * k, tf, paint(s.base() * 0.75, 0.9));
            if s.tier >= 2 {
                let seam = comb.map(|v| v * Vec2::new(0.85, 0.55));
                plate(glow, &seam, 0.08 * k, tf, lit(s.light()));
            }
        }
        Motif::Ice => {
            let p = paint(hex(0xd8f0ff), 0.9);
            for i in 0..5 {
                let a = (i as f32 - 2.0) * 0.42;
                let d = Vec3::new(a.sin() * 0.6, 1.0, a.cos() * 0.2 - 0.1).normalize();
                let at = top + Vec3::new(a.sin() * 0.32, -0.1, a.cos() * 0.25) * k;
                crystal(mb, at, d * (0.5 - (i as f32 - 2.0).abs() * 0.1) * k, 0.07 * k, p);
            }
            if s.tier >= 3 {
                gem(glow, top + Vec3::new(0.0, 0.18, 0.25) * k, 0.07 * k, s.light());
            }
        }
        Motif::Veil => {
            // a ring of shards above the head
            for i in 0..7 {
                let a = i as f32 / 7.0 * std::f32::consts::TAU;
                let at = top + Vec3::new(a.cos() * 0.42, 0.22 + 0.04 * (a * 3.0).sin(), a.sin() * 0.42) * k;
                leaf(mb, at, Vec3::new(a.cos() * 0.1, 0.3, a.sin() * 0.1) * k, Vec3::new(a.cos(), 0.0, a.sin()), 0.09 * k, 0.04 * k, paint(s.base() * 0.9, 0.5));
                if s.tier >= 3 && i % 2 == 0 {
                    gem(glow, at + Vec3::Y * 0.3 * k, 0.035 * k, s.light());
                }
            }
        }
        Motif::Tusk => {
            for x in [-1.0f32, 1.0] {
                horn(mb, top + Vec3::new(x * 0.4, -0.25, 0.05) * k, Vec3::new(x, 0.35, 0.1), Vec3::new(-x * 0.2, 0.9, 0.2), 0.75 * k, 0.1 * k, paint(bone_white(), 0.1));
            }
            for (i, a) in [-0.4f32, 0.0, 0.4].iter().enumerate() {
                leaf(mb, top + Vec3::new(*a * 0.3, 0.0, -0.2) * k, Vec3::new(*a * 0.4, 0.6, -0.25) * k, Vec3::Z, 0.13 * k, 0.03 * k, paint(if i == 1 { s.accent() } else { hex(0xe8e0d0) }, 0.0));
            }
        }
        Motif::Leaf => {
            // antlers, branching
            let wood = paint(hex(0x8a6a44), 0.1);
            for x in [-1.0f32, 1.0] {
                let root = top + Vec3::new(x * 0.3, -0.12, 0.05) * k;
                let path = [root, root + Vec3::new(x * 0.18, 0.25, -0.02) * k, root + Vec3::new(x * 0.3, 0.5, -0.08) * k, root + Vec3::new(x * 0.34, 0.75, -0.16) * k];
                sweep(mb, &path, &[0.05 * k, 0.045 * k, 0.035 * k, 0.015 * k], 1.0, Vec3::Z, 5, wood);
                for (f, len) in [(1usize, 0.22f32), (2, 0.18)] {
                    let b = path[f];
                    horn(mb, b, Vec3::new(x * 0.6, 0.7, 0.3), Vec3::new(0.0, 0.3, 0.0), len * k, 0.03 * k, wood);
                }
                leaf(mb, root + Vec3::new(0.0, 0.05, 0.05) * k, Vec3::new(x * 0.2, 0.1, 0.12) * k, Vec3::Y, 0.12 * k, 0.03 * k, paint(hex(0x5a9a3a), 0.0));
            }
        }
        Motif::Sun => {
            // a sun disc behind the head
            let at = top + Vec3::new(0.0, -0.05, -0.42) * k;
            hoop(mb, at, Vec3::Z, 0.42 * k, 0.03 * k, paint(gold(), 1.0));
            for i in 0..12 {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                let d = Vec3::new(a.cos(), a.sin(), 0.0);
                forms::spike(mb, at + d * 0.44 * k, at + d * (0.62 + 0.08 * (i % 2) as f32) * k, 0.035 * k, paint(gold(), 1.0));
            }
            gem(glow, at + Vec3::Y * 0.46 * k, 0.06 * k, s.light());
        }
        Motif::Dragon => {
            for x in [-1.0f32, 1.0] {
                horn(mb, top + Vec3::new(x * 0.3, -0.18, 0.1) * k, Vec3::new(x * 0.4, 0.5, -0.6), Vec3::new(x * 0.1, 0.3, -0.5), 0.7 * k, 0.09 * k, paint(hex(0x2a1a18), 0.6));
            }
            for i in 0..4 {
                let z = 0.2 - i as f32 * 0.17;
                leaf(mb, top + Vec3::new(0.0, -0.04 - z * z * 0.5, z) * k, Vec3::new(0.0, 0.2, -0.1) * k, Vec3::X, 0.14 * k, 0.03 * k, paint(s.accent(), m));
            }
        }
        Motif::Rune => {
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU;
                let at = top + Vec3::new(a.cos() * 0.5, 0.1, a.sin() * 0.5) * k;
                block(glow, at, Vec3::new(0.05, 0.08, 0.02) * k, Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2), lit(s.light()));
            }
        }
    }
}

/// What is shown on a breast, a shield, a buckle: at `at`, facing `n`, `k` across.
pub fn emblem(mb: &mut MeshBuf, glow: &mut MeshBuf, s: &Style, at: Vec3, n: Vec3, k: f32) {
    let n = n.normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(n).normalize_or(Vec3::X);
    let y = n.cross(x);
    let q = Quat::from_mat3(&Mat3::from_cols(x, y, n));
    let m = s.metal();
    let p = |v: Vec3| at + q * (v * k);
    match s.motif {
        Motif::Fur => {
            let c = fur_of(s);
            egg(mb, p(Vec3::new(0.0, 0.05, 0.08)), Vec3::new(0.32, 0.3, 0.2) * k, q, paint(c, 0.0));
            egg(mb, p(Vec3::new(0.0, -0.12, 0.28)), Vec3::new(0.14, 0.12, 0.2) * k, q, paint(c * 0.9, 0.0));
            ball(mb, p(Vec3::new(0.0, -0.1, 0.48)), 0.05 * k, paint(hex(0x202020), 0.3));
            for sx in [-1.0f32, 1.0] {
                leaf(mb, p(Vec3::new(sx * 0.18, 0.25, 0.08)), q * Vec3::new(sx * 0.08, 0.28, 0.0) * k, n, 0.18 * k, 0.05 * k, paint(c, 0.0));
                gem(glow, p(Vec3::new(sx * 0.11, 0.08, 0.27)), 0.035 * k, s.light());
            }
        }
        Motif::Bone => skull(mb, glow, s, at, q, k),
        Motif::Chitin => {
            egg(mb, p(Vec3::new(0.0, 0.08, 0.06)), Vec3::new(0.17, 0.22, 0.12) * k, q, paint(s.base() * 0.7, 0.7));
            egg(mb, p(Vec3::new(0.0, -0.18, 0.05)), Vec3::new(0.11, 0.1, 0.09) * k, q, paint(s.base() * 0.7, 0.7));
            for sx in [-1.0f32, 1.0] {
                for i in 0..4 {
                    let a = 0.6 - i as f32 * 0.4;
                    let root = p(Vec3::new(sx * 0.12, 0.0, 0.05));
                    horn(mb, root, q * Vec3::new(sx * a.cos(), a.sin(), 0.0), q * Vec3::new(0.0, -0.4, 0.2), 0.36 * k, 0.025 * k, paint(s.accent(), 0.6));
                }
            }
            gem(glow, p(Vec3::new(0.0, 0.1, 0.17)), 0.05 * k, s.light());
        }
        Motif::Strap => {
            hoop_scaled(mb, at, n, 0.16 * k, 0.03 * k, Vec3::new(1.2, 1.0, 1.0), paint(hex(0xc8a050), 0.9));
            block(mb, p(Vec3::new(0.0, 0.0, 0.03)), Vec3::new(0.02, 0.15, 0.02) * k, q, paint(hex(0xc8a050), 0.9));
        }
        Motif::Shell => {
            for i in 0..7 {
                let a = (i as f32 - 3.0) * 0.32;
                leaf(mb, p(Vec3::new(0.0, -0.2, 0.04)), q * Vec3::new(a.sin(), a.cos(), 0.0) * 0.45 * k, n, 0.17 * k, 0.06 * k, paint(hex(0xe8dcc8) * (0.9 + 0.1 * (i % 2) as f32), 0.4));
            }
            gem(glow, p(Vec3::new(0.0, -0.18, 0.1)), 0.06 * k, s.light());
        }
        Motif::Forge => {
            let hexagon: Vec<Vec2> = (0..6).map(|i| Vec2::from_angle(i as f32 / 6.0 * std::f32::consts::TAU) * 0.26 * k).collect();
            plate(mb, &hexagon, 0.06 * k, Transform::from_translation(at).with_rotation(q), paint(s.base() * 0.6, 0.9));
            gem(glow, p(Vec3::new(0.0, 0.0, 0.05)), 0.12 * k, s.light());
        }
        Motif::Ice => {
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU;
                crystal(mb, p(Vec3::new(0.0, 0.0, 0.04)), q * Vec3::new(a.cos(), a.sin(), 0.0) * 0.34 * k, 0.04 * k, paint(hex(0xd8f0ff), 0.9));
            }
            gem(glow, p(Vec3::new(0.0, 0.0, 0.06)), 0.07 * k, s.light());
        }
        Motif::Veil => {
            egg(mb, p(Vec3::new(0.0, 0.0, 0.02)), Vec3::new(0.3, 0.15, 0.05) * k, q, paint(s.base() * 0.5, 0.5));
            gem(glow, p(Vec3::new(0.0, 0.0, 0.06)), 0.08 * k, s.light());
            for sx in [-1.0f32, 1.0] {
                leaf(mb, p(Vec3::new(sx * 0.28, 0.0, 0.02)), q * Vec3::new(sx * 0.22, 0.0, 0.0) * k, n, 0.08 * k, 0.03 * k, paint(s.accent(), 0.6));
            }
        }
        Motif::Tusk => {
            for sx in [-1.0f32, 1.0] {
                horn(mb, p(Vec3::new(sx * 0.2, -0.22, 0.04)), q * Vec3::new(-sx * 0.5, 1.0, 0.0), q * Vec3::new(sx * 0.4, 0.0, 0.1), 0.45 * k, 0.06 * k, paint(bone_white(), 0.1));
            }
            ball(mb, p(Vec3::new(0.0, 0.0, 0.04)), 0.09 * k, paint(s.accent(), 0.2));
        }
        Motif::Leaf => {
            for i in 0..5 {
                let a = i as f32 / 5.0 * std::f32::consts::TAU + 0.3;
                leaf(mb, p(Vec3::new(0.0, 0.0, 0.03)), q * Vec3::new(a.cos(), a.sin(), 0.0) * 0.32 * k, n, 0.16 * k, 0.04 * k, paint(hex(0x5a9a3a), 0.0));
            }
            gem(glow, p(Vec3::new(0.0, 0.0, 0.06)), 0.06 * k, s.light());
        }
        Motif::Sun => {
            hoop(mb, at, n, 0.2 * k, 0.03 * k, paint(gold(), 1.0));
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                leaf(mb, p(Vec3::new(a.cos() * 0.2, a.sin() * 0.2, 0.02)), q * Vec3::new(a.cos(), a.sin(), 0.0) * 0.16 * k, n, 0.08 * k, 0.03 * k, paint(gold(), 1.0));
            }
            gem(glow, p(Vec3::new(0.0, 0.0, 0.04)), 0.12 * k, s.light());
        }
        Motif::Dragon => {
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU + 0.5;
                leaf(mb, p(Vec3::new(a.cos() * 0.1, a.sin() * 0.1, 0.02)), q * Vec3::new(a.cos(), a.sin(), 0.0) * 0.28 * k, n, 0.15 * k, 0.05 * k, paint(s.accent(), m));
            }
            egg(glow, p(Vec3::new(0.0, 0.0, 0.05)), Vec3::new(0.06, 0.13, 0.04) * k, q, lit(s.light()));
        }
        Motif::Rune => {
            hoop(mb, at, n, 0.22 * k, 0.04 * k, paint(hex(0x6a6a74), 0.4));
            block(glow, p(Vec3::new(0.0, 0.0, 0.04)), Vec3::new(0.025, 0.16, 0.02) * k, q, lit(s.light()));
            block(glow, p(Vec3::new(0.0, 0.05, 0.04)), Vec3::new(0.12, 0.025, 0.02) * k, q * Quat::from_rotation_z(0.5), lit(s.light()));
        }
        Motif::None => {
            egg(mb, p(Vec3::new(0.0, 0.0, 0.02)), Vec3::new(0.16, 0.16, 0.07) * k, q, paint(s.fine(), m.max(0.6)));
            if s.tier >= 2 {
                gem(glow, p(Vec3::new(0.0, 0.0, 0.08)), 0.06 * k, s.light());
            }
        }
    }
}

/// A skull, facing along the z of `q`.
pub fn skull(mb: &mut MeshBuf, glow: &mut MeshBuf, s: &Style, at: Vec3, q: Quat, k: f32) {
    let p = |v: Vec3| at + q * (v * k);
    let c = bone_white();
    egg(mb, p(Vec3::new(0.0, 0.06, 0.0)), Vec3::new(0.24, 0.24, 0.22) * k, q, paint(c, 0.1));
    egg(mb, p(Vec3::new(0.0, -0.16, 0.06)), Vec3::new(0.15, 0.09, 0.14) * k, q, paint(c * 0.92, 0.1));
    for sx in [-1.0f32, 1.0] {
        if s.tier >= 2 {
            gem(glow, p(Vec3::new(sx * 0.09, 0.02, 0.19)), 0.055 * k, s.light());
        } else {
            ball(mb, p(Vec3::new(sx * 0.09, 0.02, 0.18)), 0.06 * k, paint(hex(0x1a1614), 0.0));
        }
    }
}
