//! Weapons and what is held in the other hand. Early and plain ones are the figures' own or KayKit's (swords, axes,
//! hammers, staves, bows, shields); finer ones are made here, in the hand's own space (the grip at the origin, the
//! weapon along +Y, its edges along X, its flat facing Z; a shield's face toward +Z), and grow with the level and the
//! rarity: guards and pommels, wider and longer blades, runes glowing along them, the motif's head on a staff
//! (an orb held in claws, a crystal, a skull, a crescent moon, a totem, a branch in leaf, a sun disc), and the motif's
//! emblem on a shield.

use super::deco::{emblem, skull};
use super::forms::*;
use super::style::{gold, hex, Motif, Style};
use super::{Maker, Pen};
use crate::data::Class;
use bevy::prelude::*;

fn lit(c: LinearRgba) -> Paint {
    paint(c, 0.0)
}

/// The hand slots at rest, in the figure's space (the same on every adventurer): the right and the left.
fn hand(left: bool) -> Transform {
    let m = Mat4::from_cols(Vec4::new(-1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 1.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(if left { 0.883 } else { -0.883 }, 1.049, 0.0, 1.0));
    Transform::from_matrix(m)
}

/// What the main hand holds: the figure's own weapon, one of KayKit's, or one made here (and where its magic sits,
/// in the hand's space).
pub enum Held {
    /// a part of the figure (shown and dyed)
    Own(&'static str),
    /// a KayKit weapon by name
    Bits(&'static str),
    /// made here
    Made,
}

fn metal_of(s: &Style) -> Paint {
    // (blades are steel, coloured a little by what they are made of; the finest take the set's own colour)
    let steel = hex(0xb8c0c8);
    let c = if s.set > 0 || s.orn >= 4 { steel.mix(&s.base(), 0.35) } else { steel.mix(&s.base(), 0.15) };
    paint(c, 0.9)
}

fn grip(s: &Style) -> Paint {
    paint(hex(0x4a3222).mix(&s.base(), 0.2), 0.1)
}

fn fine(s: &Style) -> Paint {
    paint(if s.orn >= 3 { gold() } else { s.trim() }, 0.9)
}

/// A blade cut to an outline along +Y, from `y0`, `len` long and `w` wide at its root.
fn blade(pen: &mut Pen, s: &Style, y0: f32, len: f32, w: f32, curve: f32, wavy: bool) {
    let n = 7;
    let mut right = Vec::new();
    let mut left = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let half = w * 0.5 * (1.0 - t.powf(2.4)) * if wavy && i % 2 == 1 { 0.75 } else { 1.0 };
        let bend = curve * t * t;
        right.push(Vec2::new(half + bend, y0 + len * t));
        left.push(Vec2::new(-half + bend, y0 + len * t));
    }
    // (up the right edge to the point, down the left)
    let mut o2: Vec<Vec2> = right.clone();
    o2.push(Vec2::new(curve, y0 + len * 1.04));
    o2.extend(left.iter().rev().copied());
    plate(&mut pen.mb, &o2, 0.045, Transform::IDENTITY, metal_of(s));
    // the fuller, and the runes in it on the finest
    if s.tier >= 3 || (s.set > 0 && s.tier >= 2) {
        for i in 0..4 {
            let y = y0 + len * (0.15 + 0.17 * i as f32);
            let bend = curve * ((y - y0) / len).powi(2);
            block(&mut pen.glow, Vec3::new(bend, y, 0.0), Vec3::new(0.018, 0.045, 0.027), Quat::from_rotation_z(0.3 * if i % 2 == 0 { 1.0 } else { -1.0 }), lit(s.light()));
        }
    } else if s.orn >= 1 {
        block(&mut pen.mb, Vec3::new(curve * 0.2, y0 + len * 0.35, 0.0), Vec3::new(0.012, len * 0.3, 0.025), Quat::IDENTITY, metal_of(s).darker(0.6));
    }
}

/// A guard across the root of a blade.
fn guard(pen: &mut Pen, s: &Style, y: f32, w: f32) {
    match s.motif {
        Motif::Dragon | Motif::Bone | Motif::Tusk | Motif::Chitin => {
            let p = if s.motif == Motif::Dragon { paint(hex(0x2a1a18), 0.6) } else { paint(hex(0xe0d6b8), 0.1) };
            for x in [-1.0f32, 1.0] {
                horn(&mut pen.mb, Vec3::new(0.0, y, 0.0), Vec3::new(x, 0.15, 0.0), Vec3::new(0.0, 0.5, 0.0), w * 0.7, 0.045, p);
            }
        }
        Motif::Leaf => {
            for x in [-1.0f32, 1.0] {
                leaf(&mut pen.mb, Vec3::new(0.0, y, 0.0), Vec3::new(x * w * 0.6, 0.06, 0.0), Vec3::Z, 0.1, 0.03, paint(hex(0x5a9a3a), 0.0));
            }
        }
        Motif::Ice => {
            for x in [-1.0f32, 1.0] {
                crystal(&mut pen.mb, Vec3::new(0.0, y, 0.0), Vec3::new(x * w * 0.6, 0.1, 0.0), 0.04, paint(hex(0xd8f0ff), 0.9));
            }
        }
        _ => {
            block(&mut pen.mb, Vec3::new(0.0, y, 0.0), Vec3::new(w * 0.5, 0.03, 0.04), Quat::IDENTITY, fine(s));
            if s.orn >= 2 {
                for x in [-1.0f32, 1.0] {
                    ball(&mut pen.mb, Vec3::new(x * w * 0.5, y + 0.02, 0.0), 0.045, fine(s));
                }
            }
        }
    }
    if s.tier >= 2 {
        gem(&mut pen.glow, Vec3::new(0.0, y, 0.045), 0.04, s.light());
    }
}

/// A grip from `y0` to `y1` and its pommel.
fn hilt(pen: &mut Pen, s: &Style, y0: f32, y1: f32) {
    tube(&mut pen.mb, Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 0.04, 0.04, 8, grip(s));
    if s.tier >= 2 {
        gem(&mut pen.glow, Vec3::new(0.0, y0 - 0.05, 0.0), 0.05, s.light());
        hoop(&mut pen.mb, Vec3::new(0.0, y0 - 0.03, 0.0), Vec3::Y, 0.05, 0.015, fine(s));
    } else {
        ball(&mut pen.mb, Vec3::new(0.0, y0 - 0.04, 0.0), 0.055, fine(s));
    }
}

/// The weapon of the main hand.
pub fn main_hand(m: &mut Maker, s: &Style, noun: &str, class: Class, own_sword: bool) -> (Held, Vec3) {
    let n = noun.to_lowercase();
    let g = s.grow();
    let mut pen = Pen::default();
    let band = s.band.max(s.orn.min(4));
    let plain = band <= 1 && s.tier <= 1 && s.set == 0;
    let k = s.choose(3, 7);
    let aura_at;
    let held = match () {
        // ---- bows and crossbows: KayKit's (and the figure's own)
        _ if n.contains("armbrust") => return (Held::Own(if n.contains("repetier") { "2H_Crossbow" } else { "1H_Crossbow" }), Vec3::new(0.0, 0.05, 0.6)),
        _ if n.contains("bogen") => return (Held::Bits(if n.contains("lang") || n.contains("komposit") || band >= 3 { "bow_B_withString" } else { "bow_A_withString" }), Vec3::new(0.0, 0.05, 0.6)),
        // ---- staves
        _ if n.contains("stab") && !n.contains("zauberstab") || n.contains("ast") => {
            if plain && !n.contains("knochen") && !n.contains("schädel") && !n.contains("totem") {
                return (Held::Bits(if k == 0 { "staff_A" } else { "staff_B" }), Vec3::new(0.0, 1.15, 0.0));
            }
            let wood = if n.contains("knochen") || n.contains("schädel") { paint(hex(0xd8ceb0), 0.1) } else { paint(hex(0x6a4a30).mix(&s.base(), 0.25), 0.1) };
            let len = 1.15 + 0.06 * band as f32;
            let path: Vec<Vec3> = (0..5).map(|i| Vec3::new(0.03 * ((i as f32) * 1.3).sin(), -0.95 + (len + 0.95) * i as f32 / 4.0, 0.0)).collect();
            sweep(&mut pen.mb, &path, &[0.045, 0.04, 0.04, 0.042, 0.05], 1.0, Vec3::Z, 7, wood);
            let top = Vec3::new(0.0, len, 0.0);
            staff_head(&mut pen, s, &n, top, g);
            aura_at = top + Vec3::Y * 0.25 * g;
            Held::Made
        }
        _ if n.contains("zauberstab") => {
            if plain {
                return (Held::Bits("wand_A"), Vec3::new(0.0, 0.62, 0.0));
            }
            sweep(
                &mut pen.mb,
                &[Vec3::new(0.0, -0.15, 0.0), Vec3::new(0.0, 0.25, 0.0), Vec3::new(0.0, 0.55, 0.0)],
                &[0.035, 0.03, 0.022],
                1.0,
                Vec3::Z,
                6,
                if n.contains("knochen") || class == Class::Necromancer { paint(hex(0xd8ceb0), 0.1) } else { grip(s) },
            );
            hoop(&mut pen.mb, Vec3::new(0.0, 0.1, 0.0), Vec3::Y, 0.04, 0.015, fine(s));
            crystal(&mut pen.mb, Vec3::new(0.0, 0.54, 0.0), Vec3::Y * 0.2 * g, 0.045, paint(s.accent(), 0.8));
            gem(&mut pen.glow, Vec3::new(0.0, 0.64, 0.0), 0.05, s.light());
            aura_at = Vec3::new(0.0, 0.66, 0.0);
            Held::Made
        }
        // ---- the warrior's and shaman's arms
        _ if n.contains("hellebarde") => return (Held::Bits("halberd"), Vec3::new(0.0, 1.15, 0.0)),
        _ if n.contains("speer") => {
            if plain {
                return (Held::Bits("spear_A"), Vec3::new(0.0, 1.15, 0.0));
            }
            tube(&mut pen.mb, Vec3::new(0.0, -0.9, 0.0), Vec3::new(0.0, 1.4, 0.0), 0.04, 0.04, 8, grip(s));
            blade(&mut pen, s, 1.4, 0.45 * g, 0.16, 0.0, false);
            hoop(&mut pen.mb, Vec3::new(0.0, 1.38, 0.0), Vec3::Y, 0.05, 0.02, fine(s));
            if s.orn >= 2 {
                for x in [-1.0f32, 1.0] {
                    leaf(&mut pen.mb, Vec3::new(0.0, 1.33, 0.0), Vec3::new(x * 0.12, -0.2, 0.0), Vec3::Z, 0.06, 0.02, paint(s.accent(), 0.0));
                }
            }
            aura_at = Vec3::new(0.0, 1.6, 0.0);
            Held::Made
        }
        _ if n.contains("axt") => {
            let great = n.contains("streit");
            if plain {
                return (
                    Held::Bits(if great {
                        if k == 0 {
                            "axe_B"
                        } else {
                            "axe_C"
                        }
                    } else {
                        "axe_A"
                    }),
                    Vec3::new(0.0, 1.0, 0.0),
                );
            }
            let top = if great { 1.05 } else { 0.78 };
            tube(&mut pen.mb, Vec3::new(0.0, -0.3, 0.0), Vec3::new(0.0, top + 0.1, 0.0), 0.042, 0.04, 8, grip(s));
            hoop(&mut pen.mb, Vec3::new(0.0, -0.28, 0.0), Vec3::Y, 0.05, 0.02, fine(s));
            let r = (if great { 0.44 } else { 0.34 }) * g;
            // (a bearded blade: its edge bulging out between two horns, its back curving in to the haft)
            let head = |side: f32| -> Vec<Vec2> {
                let mut v = vec![Vec2::new(side * 0.05, top + 0.1)];
                v.push(Vec2::new(side * (0.12 + 0.28 * r), top + 0.32 * r));
                for i in 0..=6 {
                    let a = 1.05 - i as f32 / 6.0 * 2.1;
                    v.push(Vec2::new(side * (0.12 + r * (0.12 + 0.86 * a.cos())), top + r * a.sin() * 0.95));
                }
                v.push(Vec2::new(side * (0.12 + 0.28 * r), top - 0.36 * r));
                v.push(Vec2::new(side * 0.05, top - 0.12));
                v
            };
            plate(&mut pen.mb, &head(-1.0), 0.05, Transform::IDENTITY, metal_of(s));
            if great || s.orn >= 3 {
                plate(&mut pen.mb, &head(1.0), 0.05, Transform::IDENTITY, metal_of(s));
            } else {
                spike(&mut pen.mb, Vec3::new(0.04, top, 0.0), Vec3::new(0.26, top - 0.04, 0.0), 0.05, metal_of(s));
            }
            // the socket about the haft: eight-sided, banded at its ends, a spike or a cap above it
            let sock =
                [(0.055, -0.19), (0.072, -0.15), (0.072, -0.13), (0.064, -0.11), (0.064, 0.1), (0.072, 0.12), (0.072, 0.15), (0.05, 0.19)].map(|(r, y)| Vec2::new(r, top + y));
            lathe(
                &mut pen.mb,
                Vec3::ZERO,
                Quat::IDENTITY,
                &sock,
                8,
                Vec2::new(1.0, 0.8),
                |_, _| Vec2::X,
                |_, i| if (1..=2).contains(&i) || (5..=6).contains(&i) { fine(s) } else { metal_of(s).darker(0.8) },
            );
            if s.orn >= 2 {
                spike(&mut pen.mb, Vec3::new(0.0, top + 0.17, 0.0), Vec3::new(0.0, top + 0.17 + 0.2 * g, 0.0), 0.05, metal_of(s));
            }
            if s.tier >= 2 {
                gem(&mut pen.glow, Vec3::new(0.0, top, 0.06), 0.045, s.light());
            }
            if s.tier >= 3 {
                block(&mut pen.glow, Vec3::new(-(0.12 + r * 0.7), top, 0.0), Vec3::new(0.02, r * 0.5, 0.028), Quat::IDENTITY, lit(s.light()));
            }
            aura_at = Vec3::new(0.0, top, 0.0);
            Held::Made
        }
        _ if n.contains("hammer") || n.contains("kolben") => {
            if plain {
                return (
                    Held::Bits(if n.contains("kolben") {
                        "hammer_C"
                    } else if k == 0 {
                        "hammer_A"
                    } else {
                        "hammer_B"
                    }),
                    Vec3::new(0.0, 1.0, 0.0),
                );
            }
            let top = if n.contains("hammer") { 0.95 } else { 0.72 };
            tube(&mut pen.mb, Vec3::new(0.0, -0.3, 0.0), Vec3::new(0.0, top, 0.0), 0.042, 0.042, 8, grip(s));
            // (the grip wound with leather)
            for y in [-0.16f32, 0.0] {
                hoop(&mut pen.mb, Vec3::new(0.0, y, 0.0), Vec3::new(0.0, 1.0, 0.25), 0.046, 0.012, grip(s).darker(0.7));
            }
            if n.contains("hammer") {
                war_hammer(&mut pen, s, top, g, k);
            } else {
                // a flanged mace: a ball on a collar, its flanges cut to a leaf and standing out round it
                turned(
                    &mut pen.mb,
                    Vec3::new(0.0, top - 0.2, 0.0),
                    Quat::IDENTITY,
                    &[Vec2::new(0.05, 0.0), Vec2::new(0.065, 0.06), Vec2::new(0.07, 0.1), Vec2::new(0.06, 0.12)],
                    8,
                    fine(s),
                );
                ball(&mut pen.mb, Vec3::new(0.0, top, 0.0), 0.12 * g, metal_of(s));
                for i in 0..6 {
                    let a = i as f32 / 6.0 * std::f32::consts::TAU;
                    if s.orn >= 3 || s.motif != Motif::None {
                        spike(&mut pen.mb, Vec3::new(a.cos() * 0.1, top, a.sin() * 0.1), Vec3::new(a.cos() * 0.26, top + 0.02, a.sin() * 0.26) * Vec3::new(g, 1.0, g), 0.04, metal_of(s));
                    } else {
                        let flange = [Vec2::new(0.0, -0.17), Vec2::new(0.09, -0.09), Vec2::new(0.13, 0.02), Vec2::new(0.1, 0.1), Vec2::new(0.0, 0.17)].map(|v| v * g);
                        plate(&mut pen.mb, &flange, 0.025, Transform::from_xyz(0.0, top, 0.0).with_rotation(Quat::from_rotation_y(-a)), metal_of(s));
                    }
                }
                spike(&mut pen.mb, Vec3::new(0.0, top + 0.1, 0.0), Vec3::new(0.0, top + 0.3 * g, 0.0), 0.05, metal_of(s));
                if s.tier >= 2 {
                    gem(&mut pen.glow, Vec3::new(0.0, top, 0.0), 0.16, s.light() * 0.6);
                }
            }
            hoop(&mut pen.mb, Vec3::new(0.0, -0.28, 0.0), Vec3::Y, 0.05, 0.02, fine(s));
            aura_at = Vec3::new(0.0, top, 0.0);
            Held::Made
        }
        // ---- swords (and anything else in a warrior's hand)
        _ => {
            if plain && class == Class::Warrior {
                if own_sword && band == 0 {
                    return (Held::Own("1H_Sword"), Vec3::new(0.0, 0.95, 0.0));
                }
                let b = if n.contains("lang") {
                    "sword_C"
                } else if n.contains("breit") {
                    "sword_D"
                } else if k == 0 {
                    "sword_A"
                } else {
                    "sword_B"
                };
                return (Held::Bits(b), Vec3::new(0.0, 0.95, 0.0));
            }
            let long = n.contains("lang") || (band >= 3 && n.contains("breit"));
            let len = if long { 1.25 } else { 0.95 } * (1.0 + 0.04 * band as f32);
            let w = if n.contains("breit") {
                0.24
            } else if long {
                0.17
            } else {
                0.16
            } * g;
            let curve = if s.motif == Motif::Strap || s.motif == Motif::Shell { 0.12 } else { 0.0 };
            hilt(&mut pen, s, if long { -0.36 } else { -0.18 }, 0.12);
            guard(&mut pen, s, 0.14, 0.42 * g);
            blade(&mut pen, s, 0.16, len, w, curve, s.motif == Motif::Forge || s.motif == Motif::Dragon);
            aura_at = Vec3::new(0.0, 0.2 + len * 0.6, 0.0);
            Held::Made
        }
    };
    let h = hand(false);
    m.put("handslot.r", pen.mb, h, false);
    m.put("handslot.r", pen.glow, h, true);
    (held, aura_at)
}

/// A war hammer's head across the top of its haft (`top`): a core banded at both ends, a face on either side
/// flaring from a waisted neck to a bevelled striking face (eight-sided), or (on some, and the grandest) a face and a
/// curved beak; a spike above, the emblem on the core, and straps of iron down the haft.
fn war_hammer(pen: &mut Pen, s: &Style, top: f32, g: f32, k: usize) {
    let steel = metal_of(s);
    let side = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2);
    let (hx, fr) = (0.3 * g, 0.135 * g);
    // the core
    turned(
        &mut pen.mb,
        Vec3::new(-0.1 * g, top, 0.0),
        side,
        &[Vec2::new(0.11 * g, 0.0), Vec2::new(0.115 * g, 0.03 * g), Vec2::new(0.115 * g, 0.17 * g), Vec2::new(0.11 * g, 0.2 * g)],
        8,
        steel.darker(0.85),
    );
    for x in [-1.0f32, 1.0] {
        hoop(&mut pen.mb, Vec3::new(x * 0.1 * g, top, 0.0), Vec3::X, 0.118 * g, 0.022, fine(s));
    }
    // a face, from the core out to x = hx (on the side `x`)
    let face = |pen: &mut Pen, x: f32| {
        let prof = [(0.085, 0.09), (0.08, 0.13), (fr * 0.86, hx - 0.08 * g), (fr, hx - 0.035 * g), (fr * 1.02, hx - 0.018 * g), (fr * 0.88, hx), (0.0, hx + 0.006)]
            .map(|(r, y)| Vec2::new(r, y));
        let q = if x > 0.0 { side } else { Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) };
        lathe(&mut pen.mb, Vec3::new(0.0, top, 0.0), q, &prof, 8, Vec2::ONE, |_, _| Vec2::X, |_, i| if i == 4 { steel.darker(0.75) } else { steel });
    };
    face(pen, 1.0);
    if k == 0 || s.orn >= 4 {
        // the beak, curving down
        let path: Vec<Vec3> = (0..5)
            .map(|i| {
                let t = i as f32 / 4.0;
                Vec3::new(-0.08 * g - 0.36 * g * t, top + 0.02 - 0.12 * g * t * t, 0.0)
            })
            .collect();
        sweep(&mut pen.mb, &path, &[0.085 * g, 0.07 * g, 0.05 * g, 0.03 * g, 0.005], 0.75, Vec3::Z, 6, steel);
    } else {
        face(pen, -1.0);
    }
    spike(&mut pen.mb, Vec3::new(0.0, top + 0.09 * g, 0.0), Vec3::new(0.0, top + 0.34 * g, 0.0), 0.055 * g, steel);
    // the straps down the haft, riveted
    for z in [-1.0f32, 1.0] {
        block(&mut pen.mb, Vec3::new(0.0, top - 0.2, z * 0.043), Vec3::new(0.022, 0.13, 0.008), Quat::IDENTITY, steel.darker(0.8));
        ball(&mut pen.mb, Vec3::new(0.0, top - 0.28, z * 0.05), 0.014, fine(s));
    }
    emblem(&mut pen.mb, &mut pen.glow, s, Vec3::new(0.0, top, 0.115 * g), Vec3::Z, 0.2);
}

/// The head of a staff at `top`: by the staff's noun, else by its motif.
fn staff_head(pen: &mut Pen, s: &Style, noun: &str, top: Vec3, g: f32) {
    let claws = |pen: &mut Pen, p: Paint| {
        for i in 0..3 {
            let a = i as f32 / 3.0 * std::f32::consts::TAU;
            horn(&mut pen.mb, top - Vec3::Y * 0.04, Vec3::new(a.cos() * 0.6, 1.0, a.sin() * 0.6), Vec3::new(-a.cos() * 0.5, 0.0, -a.sin() * 0.5), 0.3 * g, 0.03, p);
        }
    };
    let light = s.light();
    if noun.contains("schädel") || (noun.contains("knochen") && s.orn >= 2) || s.motif == Motif::Bone {
        let bs = Style { motif: Motif::Bone, tier: s.tier.max(2), ..*s };
        skull(&mut pen.mb, &mut pen.glow, &bs, top + Vec3::Y * 0.16, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), 0.5 * g);
        claws(pen, paint(hex(0xd8ceb0), 0.1));
        return;
    }
    if noun.contains("mond") || noun.contains("sichel") {
        crescent(&mut pen.mb, top + Vec3::Y * 0.24 * g, 0.24 * g, 0.05, Quat::from_rotation_z(-0.5), paint(hex(0xe8e4d8), 0.8));
        gem(&mut pen.glow, top + Vec3::Y * 0.2 * g, 0.07, light);
        return;
    }
    if noun.contains("totem") || noun.contains("sturm") || s.motif == Motif::Tusk {
        // a totem carved in three heads one over another, each turned a little: a swelling drum with two eyes and a
        // beak; feathers and horns at its top
        let dark = paint(hex(0x1a1410), 0.0);
        for i in 0..3 {
            let y = top.y + 0.02 + i as f32 * 0.14 * g;
            let r = (0.1 - 0.008 * i as f32) * g;
            let q = Quat::from_rotation_y(0.45 * (i as f32 - 1.0));
            let wood = paint(if i == 1 { s.accent() } else { hex(0x8a6a44) }, 0.1);
            let prof = [(r * 0.78, 0.0), (r, 0.03 * g), (r * 1.06, 0.075 * g), (r * 0.92, 0.12 * g), (r * 0.72, 0.135 * g)].map(|(a, b)| Vec2::new(a, b));
            lathe(&mut pen.mb, Vec3::new(top.x, y, top.z), q, &prof, 8, Vec2::new(1.0, 0.85), |_, _| Vec2::X, |_, _| wood);
            let (fwd, side) = (q * Vec3::Z, q * Vec3::X);
            let face = Vec3::new(top.x, y + 0.085 * g, top.z) + fwd * r * 0.86;
            for sx in [-1.0f32, 1.0] {
                ball(&mut pen.mb, face + side * sx * 0.042 * g, 0.022 * g, dark);
            }
            spike(&mut pen.mb, face - Vec3::Y * 0.03 * g, face - Vec3::Y * 0.05 * g + fwd * 0.09 * g, 0.03 * g, paint(if i == 1 { hex(0xe0d6b8) } else { s.accent() }, 0.1));
        }
        for x in [-1.0f32, 1.0] {
            leaf(&mut pen.mb, top + Vec3::new(x * 0.1, 0.15, 0.0), Vec3::new(x * 0.3, 0.12, 0.0) * g, Vec3::Z, 0.1, 0.02, paint(hex(0xe8e0d0), 0.0));
            horn(&mut pen.mb, top + Vec3::new(x * 0.1, 0.42 * g, 0.0), Vec3::new(x, 0.6, 0.0), Vec3::new(-x * 0.2, 0.6, 0.0), 0.25 * g, 0.04, paint(hex(0xe0d6b8), 0.1));
        }
        if noun.contains("sturm") || s.tier >= 2 {
            gem(&mut pen.glow, top + Vec3::new(0.0, 0.22 * g, 0.11 * g), 0.05, light);
        }
        return;
    }
    if noun.contains("hain") || noun.contains("ast") || noun.contains("krallen") || s.motif == Motif::Leaf {
        let wood = paint(hex(0x6a4a30), 0.1);
        for i in 0..3 {
            let a = i as f32 / 3.0 * std::f32::consts::TAU + 0.3;
            let path = [top, top + Vec3::new(a.cos() * 0.12, 0.2, a.sin() * 0.12) * g, top + Vec3::new(a.cos() * 0.08, 0.42, a.sin() * 0.08) * g];
            sweep(&mut pen.mb, &path, &[0.04, 0.03, 0.01], 1.0, Vec3::Z, 5, wood);
            leaf(&mut pen.mb, path[1], Vec3::new(a.cos() * 0.2, 0.08, a.sin() * 0.2) * g, Vec3::Y, 0.12, 0.03, paint(hex(0x5a9a3a), 0.0));
        }
        if noun.contains("krallen") {
            claws(pen, paint(hex(0xe0d6b8), 0.1));
        }
        ball(&mut pen.glow, top + Vec3::Y * 0.24 * g, 0.08 * g, lit(light));
        return;
    }
    if noun.contains("kristall") || matches!(s.motif, Motif::Ice | Motif::Shell | Motif::Sun) {
        let p = paint(if s.motif == Motif::Sun { hex(0x7af8ff) } else { s.accent().mix(&hex(0xd8f0ff), 0.5) }, 0.9);
        crystal(&mut pen.mb, top + Vec3::Y * 0.05, Vec3::Y * 0.5 * g, 0.08 * g, p);
        for i in 0..3 {
            let a = i as f32 / 3.0 * std::f32::consts::TAU;
            crystal(&mut pen.mb, top + Vec3::new(a.cos() * 0.06, 0.06, a.sin() * 0.06), Vec3::new(a.cos() * 0.15, 0.3, a.sin() * 0.15) * g, 0.05, p);
        }
        hoop(&mut pen.mb, top + Vec3::Y * 0.02, Vec3::Y, 0.08, 0.025, fine(s));
        if s.tier >= 2 {
            hoop(&mut pen.glow, top + Vec3::Y * 0.3 * g, Vec3::new(0.3, 1.0, 0.0), 0.2 * g, 0.012, lit(light));
        }
        if s.motif == Motif::Sun {
            hoop(&mut pen.mb, top + Vec3::Y * 0.3 * g, Vec3::Z, 0.24 * g, 0.025, paint(gold(), 1.0));
        }
        return;
    }
    if noun.contains("runen") || s.motif == Motif::Rune || s.motif == Motif::Veil {
        hoop(&mut pen.mb, top + Vec3::Y * 0.22 * g, Vec3::Z, 0.2 * g, 0.03, fine(s));
        for i in 0..4 {
            let a = i as f32 / 4.0 * std::f32::consts::TAU;
            block(&mut pen.glow, top + Vec3::new(a.cos() * 0.2, 0.22 + a.sin() * 0.2, 0.0) * g, Vec3::new(0.03, 0.045, 0.015), Quat::from_rotation_z(a), lit(light));
        }
        ball(&mut pen.glow, top + Vec3::Y * 0.22 * g, 0.07 * g, lit(light));
        return;
    }
    // an orb held in claws (in the set's metal)
    claws(pen, fine(s));
    ball(&mut pen.glow, top + Vec3::Y * 0.16 * g, 0.12 * g, lit(light));
    if s.motif == Motif::Dragon || s.motif == Motif::Forge || s.motif == Motif::Chitin {
        for x in [-1.0f32, 1.0] {
            horn(&mut pen.mb, top + Vec3::new(x * 0.1, 0.0, 0.0), Vec3::new(x, -0.4, 0.0), Vec3::new(0.0, 0.8, 0.0), 0.3 * g, 0.04, paint(hex(0x2a1a18), 0.6));
        }
    }
}

/// The iron (or, on the grandest, the gold) of a shield's rim, boss and bands: never the colour of its face.
fn fittings(s: &Style) -> Paint {
    if s.orn >= 3 {
        paint(gold(), 0.95)
    } else {
        paint(hex(0x8a9098).mix(&s.base(), 0.2), 0.9)
    }
}

/// A boss (a dome of metal on a flange) at `at`, facing +z.
fn boss(pen: &mut Pen, at: Vec3, r: f32, p: Paint) {
    let prof = [(r, 0.0), (r, 0.012), (r * 0.72, 0.03), (r * 0.62, 0.07), (r * 0.36, 0.1), (0.0, 0.11)].map(|(a, b)| Vec2::new(a, b));
    turned(&mut pen.mb, at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), &prof, 12, p);
}

/// The right half of an outline from its foot (x = 0) round to its top (x = 0), made whole (counter-clockwise).
fn mirrored(right: &[(f32, f32)], k: f32) -> Vec<Vec2> {
    let mut v: Vec<Vec2> = right.iter().map(|(x, y)| Vec2::new(*x, *y) * k).collect();
    v.extend(right[1..right.len() - 1].iter().rev().map(|(x, y)| Vec2::new(-*x, *y) * k));
    v
}

/// A shield, its face toward +z: a round one dished and rimmed, with a boss or the motif's emblem, bands or a ring of
/// rivets; a heater, a kite or a tower bent back at its sides, rimmed, with bands across it, a boss and the emblem.
fn shield(pen: &mut Pen, s: &Style, n: &str, shape: usize, g: f32) {
    let face = if s.motif == Motif::None { paint(s.accent(), s.metal().min(0.6)) } else { paint(s.base(), s.metal().min(0.7)) };
    let iron = fittings(s);
    let dark = paint(hex(0x3a3430).mix(&s.base(), 0.2), 0.4);
    // (its back: wood, or leather over it)
    let wood = paint(hex(0x6a4c34).mix(&s.base(), 0.15), 0.1);
    let z = 0.1;
    let carved = Style { motif: if n.contains("totem") { Motif::Tusk } else { s.motif }, ..*s };
    let metal = s.metal() >= 0.6;
    match shape {
        0 => {
            let r = 0.44 * g;
            let rot = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let at = Vec3::new(0.0, 0.02, z);
            // (its face rising from the rim to the middle; the back flat)
            let dish = |t: f32| 0.075 * (1.0 - t * t);
            let prof = [(0.0, -0.03), (r * 0.98, -0.03), (r, -0.005), (r * 0.96, dish(0.96) + 0.006), (r * 0.6, dish(0.6)), (0.0, dish(0.0))].map(|(a, b)| Vec2::new(a, b));
            lathe(&mut pen.mb, at, rot, &prof, 16, Vec2::ONE, |_, _| Vec2::X, |_, i| if i <= 1 { wood } else { face });
            // (the straps the arm goes through, on its back)
            for y in [0.14f32, -0.14] {
                let (a, b) = (at + Vec3::new(-r * 0.5, y * r, -0.035), at + Vec3::new(r * 0.5, y * r, -0.035));
                sweep(&mut pen.mb, &[a, (a + b) * 0.5 - Vec3::Z * 0.05, b], &[0.03], 0.4, Vec3::Z, 4, dark);
            }
            let on = |t: f32, a: f32| at + Vec3::new(a.sin() * t * r, a.cos() * t * r, dish(t) + 0.008);
            // (the seams between the planks of a wooden one with a boss)
            if !metal && s.motif == Motif::None && !n.contains("totem") {
                for x in [-0.5f32, -0.17, 0.17, 0.5] {
                    let h = (1.0 - x * x).sqrt() * 0.95;
                    let path: Vec<Vec3> = (0..=5).map(|k| -h + 2.0 * h * k as f32 / 5.0).map(|y| at + Vec3::new(x * r, y * r, dish((x * x + y * y).sqrt()) + 0.002)).collect();
                    sweep(&mut pen.mb, &path, &[0.012], 0.5, Vec3::Z, 4, dark);
                }
            }
            hoop(&mut pen.mb, at + Vec3::Z * 0.004, Vec3::Z, r * 0.99, 0.042, iron);
            let rivets = if s.orn >= 2 && s.motif == Motif::None { 6 } else { 4 };
            for i in 0..rivets {
                let a = (i as f32 + 0.5) / rivets as f32 * std::f32::consts::TAU;
                ball(&mut pen.mb, on(0.84, a), 0.026, iron);
            }
            if s.motif == Motif::None && !n.contains("totem") {
                // a boss in the middle and bands of iron from it to the rim
                boss(pen, at + Vec3::Z * dish(0.0), 0.15 * g, iron);
                for a in [0.0f32, 1.5708, 3.1416, 4.7124].map(|a| a + if metal { 0.785 } else { 0.0 }) {
                    let path: Vec<Vec3> = [0.32f32, 0.55, 0.78, 0.97].iter().map(|t| on(*t, a)).collect();
                    sweep(&mut pen.mb, &path, &[0.045, 0.038, 0.038, 0.045], 0.4, Vec3::Z, 5, iron);
                }
                if s.tier >= 2 {
                    gem(&mut pen.glow, at + Vec3::Z * (dish(0.0) + 0.1), 0.05, s.light());
                }
            } else {
                // the motif's emblem in the middle
                emblem(&mut pen.mb, &mut pen.glow, &carved, at + Vec3::Z * (dish(0.0) + 0.01), Vec3::Z, 0.58);
            }
        }
        _ => {
            // (the right half of each outline from its foot up round to the middle of its top)
            let (right, bend): (&[(f32, f32)], f32) = match shape {
                // a heater: a flat top with round corners, straight sides curving to a point
                1 => (
                    &[(0.0, -0.46), (0.08, -0.38), (0.17, -0.27), (0.27, -0.13), (0.35, 0.02), (0.39, 0.16), (0.4, 0.3), (0.38, 0.39), (0.3, 0.43), (0.15, 0.44), (0.0, 0.44)],
                    0.55,
                ),
                // a kite: a round top and a long point
                2 => (&[(0.0, -0.68), (0.07, -0.52), (0.15, -0.34), (0.24, -0.15), (0.31, 0.03), (0.34, 0.17), (0.32, 0.29), (0.24, 0.38), (0.12, 0.42), (0.0, 0.43)], 0.6),
                // a tower: tall, an arched top, a blunt point
                _ => (&[(0.0, -0.56), (0.2, -0.52), (0.38, -0.46), (0.42, -0.34), (0.42, 0.0), (0.42, 0.42), (0.38, 0.52), (0.26, 0.6), (0.13, 0.64), (0.0, 0.65)], 0.45),
            };
            let outline = mirrored(right, g);
            let w = right.iter().map(|p| p.0).fold(0.0, f32::max) * g;
            // (bent back at its sides, swelling a little at its middle)
            let surf = move |v: Vec2| -bend * (v.x / w.max(0.1)).powi(2) * w * 0.32 + 0.03 * (1.0 - (v.length() / (0.7 * g)).powi(2)).max(0.0);
            let tf = Transform::from_xyz(0.0, 0.03, z);
            panel(&mut pen.mb, &outline, 0.06, surf, tf, face, wood);
            rim(&mut pen.mb, &outline, surf, 0.0, 0.034, tf, iron);
            let on = |v: Vec2, lift: f32| tf.transform_point(Vec3::new(v.x, v.y, surf(v) + lift));
            // (the straps the arm goes through, on its back)
            for y in [0.16f32, -0.12] {
                let a = on(Vec2::new(-w * 0.5, y * g), -0.06);
                let b = on(Vec2::new(w * 0.5, y * g), -0.06);
                sweep(&mut pen.mb, &[a, (a + b) * 0.5 - Vec3::Z * 0.05, b], &[0.03], 0.4, Vec3::Z, 4, dark);
            }
            let top = right.last().map(|p| p.1).unwrap_or(0.4) * g;
            let foot = right[0].1 * g;
            // bands of the trim across it: a cross on a heater, a pale on a kite, three bars on a tower
            // (never the colour of its face: on a face in the trim's colour, iron)
            let band = if s.motif == Motif::None { iron } else { paint(s.trim(), 0.8) };
            let line = |pen: &mut Pen, a: Vec2, b: Vec2, r: f32, p: Paint| {
                let path: Vec<Vec3> = (0..=4).map(|k| on(a.lerp(b, k as f32 / 4.0), 0.012)).collect();
                sweep(&mut pen.mb, &path, &[r], 0.45, Vec3::Z, 4, p);
            };
            let mid = Vec2::new(
                0.0,
                match shape {
                    1 => 0.12 * g,
                    2 => 0.1 * g,
                    _ => 0.05 * g,
                },
            );
            match shape {
                1 => {
                    line(pen, Vec2::new(0.0, top - 0.04), Vec2::new(0.0, foot + 0.07), 0.035, band);
                    line(pen, Vec2::new(-w + 0.05, mid.y), Vec2::new(w - 0.05, mid.y), 0.035, band);
                }
                2 => {
                    line(pen, Vec2::new(0.0, top - 0.04), Vec2::new(0.0, foot + 0.09), 0.035, band);
                }
                _ => {
                    for y in [0.36f32, -0.3] {
                        line(pen, Vec2::new(-w + 0.04, y * g), Vec2::new(w - 0.04, y * g), 0.032, band);
                    }
                    line(pen, Vec2::new(0.0, top - 0.05), Vec2::new(0.0, foot + 0.05), 0.032, band);
                }
            }
            // rivets about the rim on the finer ones
            if s.orn >= 3 {
                for (i, v) in outline.iter().enumerate() {
                    if i % 5 == 2 {
                        ball(&mut pen.mb, on(*v * 0.88 + mid * 0.12, 0.012), 0.022, iron);
                    }
                }
            }
            let at = on(mid, 0.0);
            if s.motif == Motif::None {
                boss(pen, at, 0.12 * g, iron);
                if s.tier >= 2 {
                    gem(&mut pen.glow, at + Vec3::Z * 0.1, 0.045, s.light());
                }
            } else {
                emblem(&mut pen.mb, &mut pen.glow, &carved, at + Vec3::Z * 0.02, Vec3::Z, 0.5);
            }
        }
    }
}

/// What is held in the other hand: a shield, a book, an idol, a crescent, a skull, a knife; returns the figure's own
/// part or KayKit's to show instead, if it is one of those.
pub fn off_hand(m: &mut Maker, s: &Style, noun: &str, class: Class, has_book: bool) -> Option<Held> {
    let n = noun.to_lowercase();
    let g = s.grow();
    let mut pen = Pen::default();
    let band = s.band.max(s.orn.min(4));
    let plain = band <= 1 && s.tier <= 1 && s.set == 0;
    if n.contains("schild") {
        // (the shapes: round, a heater, a kite, a tower)
        let shape = match () {
            _ if n.contains("rund") || n.contains("totem") => 0,
            _ if n.contains("turm") => 3,
            _ if n.contains("wappen") => 1,
            _ => [1, 2, 0][s.choose(3, 8)],
        };
        if plain {
            return Some(match shape {
                0 if class == Class::Shaman => Held::Bits("shield_C"),
                0 => Held::Own("Round_Shield"),
                3 => Held::Bits("shield_B"),
                _ if class == Class::Warrior => Held::Own(if band == 0 { "Rectangle_Shield" } else { "Badge_Shield" }),
                _ => Held::Bits("shield_A"),
            });
        }
        shield(&mut pen, s, &n, shape, g);
        if s.orn >= 3 && s.motif != Motif::None {
            for x in [-1.0f32, 1.0] {
                super::deco::spike(&mut pen.mb, &mut pen.glow, s, Vec3::new(x * 0.36 * g, 0.3 * g, 0.1), Vec3::new(x, 0.8, 0.2), 0.22 * g);
            }
        }
    } else if n.contains("buch") || n.contains("foliant") {
        if has_book && plain {
            return Some(Held::Own("Spellbook"));
        }
        let cover = paint(if class == Class::Necromancer { hex(0x2a2a2a).mix(&s.base(), 0.4) } else { s.base() }, 0.2);
        // a tome: two boards over the cream edges of its pages, a round spine, corners of metal and a clasp
        let (hw, hh, hd) = (0.2 * g, 0.26 * g, 0.07 * g);
        let c = Vec3::new(0.0, 0.18, 0.12);
        for z in [-1.0f32, 1.0] {
            block(&mut pen.mb, c + Vec3::new(0.0, 0.0, z * (hd - 0.012)), Vec3::new(hw, hh, 0.014), Quat::IDENTITY, cover);
        }
        block(&mut pen.mb, c + Vec3::new(0.012, 0.0, 0.0), Vec3::new(hw - 0.012, hh - 0.014, hd - 0.02), Quat::IDENTITY, paint(hex(0xe8dcc0), 0.0));
        tube(&mut pen.mb, c + Vec3::new(-hw, -hh, 0.0), c + Vec3::new(-hw, hh, 0.0), hd, hd, 8, cover.darker(0.85));
        let metal = paint(s.fine(), 0.9);
        for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            block(&mut pen.mb, c + Vec3::new(x * (hw - 0.03), y * (hh - 0.03), hd), Vec3::new(0.035, 0.035, 0.01), Quat::from_rotation_z(0.785), metal);
        }
        block(&mut pen.mb, c + Vec3::new(hw + 0.01, 0.0, 0.0), Vec3::new(0.015, 0.04, hd + 0.005), Quat::IDENTITY, metal);
        let em = Style { motif: if class == Class::Necromancer && s.motif == Motif::None { Motif::Bone } else { s.motif }, ..*s };
        emblem(&mut pen.mb, &mut pen.glow, &em, c + Vec3::new(0.0, 0.0, hd + 0.005), Vec3::Z, 0.3);
        if s.tier >= 3 {
            for i in 0..3 {
                let a = i as f32 / 3.0 * std::f32::consts::TAU;
                block(&mut pen.glow, Vec3::new(a.cos() * 0.3, 0.2 + a.sin() * 0.1, 0.4), Vec3::new(0.03, 0.045, 0.01), Quat::IDENTITY, lit(s.light()));
            }
        }
    } else if n.contains("schädel") {
        let bs = Style { motif: Motif::Bone, tier: s.tier.max(2), ..*s };
        skull(&mut pen.mb, &mut pen.glow, &bs, Vec3::new(0.0, 0.08, 0.2), Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), 0.55 * g);
        if s.orn >= 2 {
            hoop(&mut pen.glow, Vec3::new(0.0, 0.08, 0.2), Vec3::Z, 0.24 * g, 0.012, lit(s.light()));
        }
    } else if n.contains("götze") {
        let wood = paint(hex(0x8a6a44).mix(&s.base(), 0.2), 0.1);
        egg(&mut pen.mb, Vec3::new(0.0, 0.1, 0.18), Vec3::new(0.11, 0.15, 0.1) * g, Quat::IDENTITY, wood);
        ball(&mut pen.mb, Vec3::new(0.0, 0.3 * g, 0.18), 0.09 * g, wood);
        for x in [-1.0f32, 1.0] {
            leaf(&mut pen.mb, Vec3::new(x * 0.05, 0.36 * g, 0.18), Vec3::new(x * 0.14, 0.18, 0.0) * g, Vec3::Z, 0.1, 0.02, paint(hex(0x5a9a3a), 0.0));
        }
        gem(&mut pen.glow, Vec3::new(0.0, 0.32 * g, 0.27), 0.035, s.light());
    } else if n.contains("sichel") {
        crescent(&mut pen.mb, Vec3::new(0.0, 0.12, 0.25), 0.26 * g, 0.05, Quat::from_rotation_z(-0.5), paint(hex(0xe8e4d8), 0.8));
        gem(&mut pen.glow, Vec3::new(0.0, 0.1, 0.25), 0.06, s.light());
    } else if n.contains("dolch") || n.contains("messer") || n.contains("kurzschwert") {
        if plain {
            return Some(if n.contains("messer") {
                Held::Bits("dagger_B")
            } else if n.contains("dolch") {
                Held::Bits("dagger_A")
            } else {
                Held::Own("Knife_Offhand")
            });
        }
        hilt(&mut pen, s, -0.12, 0.08);
        guard(&mut pen, s, 0.1, 0.28 * g);
        blade(&mut pen, s, 0.12, if n.contains("kurzschwert") { 0.7 } else { 0.5 } * g, 0.13, if n.contains("messer") { 0.08 } else { 0.0 }, false);
    } else {
        return None;
    }
    let h = hand(true);
    m.put("handslot.l", pen.mb, h, false);
    m.put("handslot.l", pen.glow, h, true);
    Some(Held::Made)
}
