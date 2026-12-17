//! The armour, slot by slot, in the figure's space at rest (Y up, facing +Z, its left at +X; the head as the figure
//! has it, unshrunk: its middle about (0, 1.76, 0), its crown at 2.3, as wide as 0.54 at the cheeks; the shoulders at
//! 1.28, the arms straight out along X at 1.1, the hips at 0.4, the knees at 0.29). Every slot has shapes of its own
//! for each kind of armour, from plain ones found early to big and ornate ones found late; the motif of the piece's
//! set (or of what it is made of) adds its ornaments.

use super::deco::{crest, emblem, skull, spike as deco_spike};
use super::forms::*;
use super::style::{gold, hex, Family, Motif, Style};
use super::{Maker, Pen};
use crate::data::CharModel;
use crate::world::meshgen::MeshBuf;
use bevy::prelude::*;

/// The middle of the head.
const HC: Vec3 = Vec3::new(0.0, 1.76, -0.02);

fn lit(c: LinearRgba) -> Paint {
    paint(c, 0.0)
}

/// The plate (or the cloth) of a piece in its main colour.
fn main(s: &Style) -> Paint {
    match s.family {
        Family::Cloth => paint(s.base(), s.metal().min(0.15)),
        Family::Leather => paint(s.base(), s.metal().min(0.3)),
        _ => paint(s.base(), s.metal()),
    }
}

fn trim(s: &Style) -> Paint {
    paint(s.trim(), if s.family == Family::Cloth { 0.4 } else { s.metal().max(0.5) })
}

fn fine(s: &Style) -> Paint {
    paint(s.fine(), 0.9)
}

fn leather(s: &Style) -> Paint {
    let c = if s.family == Family::Leather { s.base() * 0.8 } else { hex(0x5a3e2a) };
    paint(c, 0.15)
}

fn fur(s: &Style) -> Paint {
    paint(if s.motif == Motif::Fur && s.set == 1 { hex(0x8a8a90) } else { hex(0x8a6c50) }, 0.0)
}

/// Whether the piece wears its motif's ornaments: from rare up, or once it is ornate enough (found from level 20 on);
/// the plain pieces found early have none.
fn ornamented(s: &Style) -> bool {
    s.motif != Motif::None && (s.tier >= 2 || s.orn >= 2)
}

// ================================================================ the head

/// The shapes of what is worn on the head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Head {
    /// the figures' own: the knight's visored helmet, the barbarian's horned cap, the mage's hat, the rogue's hood
    KnightHelm,
    BarbarianHat,
    MageHat,
    RogueHood,
    /// a round cap with a tail flaring over the nape, the face open
    Sallet,
    /// a cap with a wide brim
    Kettle,
    /// a tall cap of bands, a guard down the nose
    Spangen,
    /// a barrel over the whole head, an eye slit
    Great,
    /// a tall cap with a snouted visor
    Bascinet,
    /// a cap with wings of feathered plates
    Winged,
    /// a barrel helm with a crown about its top
    Crowned,
    /// a cap with great horns
    Horned,
    /// a cap with a skull's face over the eyes
    SkullVisor,
    /// a wolf's pelt, its head over the brow
    FurHood,
    /// a hood of mail under a cap
    Coif,
    /// a carved mask over the face, a crown of feathers
    Mask,
    /// a cloth hood with a point
    Hood,
    /// a deep cowl and a mantle
    Cowl,
    /// a band about the brow, its ends at the back
    Bandana,
    /// a leather cap with flaps over the ears
    Cap,
    /// a wide hat with a feather
    RangerHat,
    /// a wooden circlet with antlers
    Antlers,
    /// a wreath of leaves
    LeafCrown,
    /// a band of metal and a stone
    Circlet,
    /// a tall pointed hat, bent
    PointedHat,
    /// a circlet of bones
    BoneCrown,
    /// a tall hat of two plates
    Mitre,
    /// a circlet and a ring of light above it
    Halo,
}

/// Which shape the head piece takes: by its noun, among the shapes of its kind that fit the level it was found at.
pub fn head_shape(noun: &str, s: &Style, model: CharModel) -> Head {
    use Head::*;
    let n = noun.to_lowercase();
    // (shape, from band, to band)
    let helms: &[(Head, u8, u8)] = &[(KnightHelm, 0, 1), (Kettle, 0, 1), (Sallet, 0, 3), (Spangen, 1, 3), (Great, 2, 4), (Winged, 3, 4), (Crowned, 3, 4), (SkullVisor, 2, 4), (Horned, 2, 4)];
    let opts: &[(Head, u8, u8)] = match () {
        _ if model == CharModel::RogueHooded => &[(RogueHood, 0, 4)],
        _ if n.contains("visierhelm") => &[(KnightHelm, 0, 1), (Bascinet, 0, 4), (Great, 2, 4), (Crowned, 3, 4), (Winged, 3, 4)],
        _ if n.contains("hörnerhelm") => &[(Horned, 0, 4)],
        _ if n.contains("fellhaube") => &[(BarbarianHat, 0, 1), (FurHood, 0, 4), (Coif, 1, 3), (Mask, 2, 4)],
        _ if n.contains("helm") => helms,
        _ if n.contains("jägerkapuze") => &[(Hood, 0, 4), (Cowl, 2, 4)],
        _ if n.contains("blätterkapuze") => &[(Hood, 0, 4), (Cowl, 2, 4), (LeafCrown, 0, 2)],
        _ if n.contains("totenhaube") => &[(MageHat, 0, 1), (Cowl, 0, 4), (SkullVisor, 2, 4)],
        _ if n.contains("kapuze") => &[(Hood, 0, 4), (Cowl, 1, 4)],
        _ if n.contains("haube") => &[(Cap, 0, 2), (Bandana, 0, 3), (RangerHat, 1, 4), (Cap, 3, 4)],
        _ if n.contains("spitzhut") => &[(MageHat, 0, 4), (PointedHat, 1, 4)],
        _ if n.contains("stirnreif") => &[(Circlet, 0, 4), (Halo, 3, 4), (Mitre, 2, 4)],
        _ if n.contains("knochenreif") => &[(BoneCrown, 0, 4)],
        _ if n.contains("geweihkrone") => &[(LeafCrown, 0, 1), (Antlers, 1, 4)],
        _ => match s.family {
            Family::Plate => helms,
            Family::Mail => &[(BarbarianHat, 0, 2), (FurHood, 0, 4), (Coif, 1, 3), (Horned, 2, 4), (Mask, 2, 4)],
            Family::Leather => &[(Cap, 0, 2), (Bandana, 0, 3), (RangerHat, 1, 4), (Hood, 0, 4)],
            Family::Cloth => &[(Hood, 0, 4), (MageHat, 0, 2), (Circlet, 1, 4), (Cowl, 2, 4), (Halo, 4, 4)],
        },
    };
    // (the motif of a set has its own helm: the wolves' pelt, the crypts' skull, the sun's wings, the dragons' horns)
    if matches!(s.family, Family::Plate | Family::Mail) && opts.iter().any(|o| matches!(o.0, Sallet | Great | Spangen | FurHood | Horned)) {
        match s.motif {
            Motif::Fur if s.set > 0 => return FurHood,
            Motif::Bone if s.set > 0 => return SkullVisor,
            Motif::Sun if s.set > 0 && s.band >= 2 => return Winged,
            Motif::Tusk if s.set > 0 => return Horned,
            _ => {}
        }
    }
    let fit: Vec<Head> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    let fit = if fit.is_empty() { vec![opts[0].0] } else { fit };
    let h = fit[s.choose(fit.len(), 1)];
    // (the figures' own pieces on the figures that have them; on another, the like of it)
    match h {
        KnightHelm if model != CharModel::Knight => Bascinet,
        BarbarianHat if model != CharModel::Barbarian => Horned,
        MageHat if model != CharModel::Mage => PointedHat,
        RogueHood if model != CharModel::RogueHooded => Hood,
        h => h,
    }
}

/// What a head piece does to the figure: its own hat to show (and dye), and whether the hair is under it.
pub struct HeadOut {
    pub show: Option<&'static str>,
    pub covers: bool,
}

/// A cap over the crown and the back of the head, open at the face: down to the brow in front and to the nape behind.
fn dome(pen: &mut Pen, s: &Style, r: f32, tall: f32, p: Paint) {
    let at = HC + Vec3::new(0.0, -0.04, 0.0);
    // (the part of the egg (r, r * tall, r * 1.04) above a plane rising to the front, c.y - 0.31 c.z > -0.19 on the
    // unit ball: turned, every meridian from that plane up to the crown)
    let rings = 7;
    let rim = |a: f32| {
        let k = 0.31 * a.cos();
        (-0.19 / (1.0 + k * k).sqrt()).acos() - k.atan()
    };
    lathe_open(
        &mut pen.mb,
        at,
        Quat::IDENTITY,
        &[Vec2::new(1.0, 0.0); 7],
        14,
        Vec2::new(r, r * 1.04),
        |a, i| {
            let th = rim(a) * (1.0 - i as f32 / (rings - 1) as f32);
            Vec2::new(th.sin(), th.cos() * r * tall)
        },
        |_, _| p,
    );
    // the rim along its edge
    let n = Vec3::new(0.0, 1.0, -0.31 * tall / 1.04).normalize();
    hoop_scaled(&mut pen.mb, at + Vec3::new(0.0, -0.172 * r * tall, 0.053 * r * 1.04), n, r * 0.985, 0.03 + 0.008 * s.orn as f32, Vec3::new(1.0, 1.0, 1.04), trim(s));
}

/// A mantle of cloth about the shoulders (or a skirt about the legs): from a collar of radius `r0` at `y0` falling
/// and widening to `r1` at `y1`, in folds that deepen toward its hem, the hem cut into `points` (none: a straight hem)
/// and edged with the trim.
fn mantle(mb: &mut MeshBuf, s: &Style, y0: f32, r0: f32, y1: f32, r1: f32, folds: f32, points: f32) {
    let h = y0 - y1;
    let prof = [(r0, y0), (r0 * 1.03, y0 - 0.03 * h), (r0 + (r1 - r0) * 0.55, y0 - 0.45 * h), (r1 * 0.985, y1 + 0.07 * h), (r1, y1 + 0.05 * h), (r1 * 1.01, y1)]
        .map(|(r, y)| Vec2::new(r, y));
    let (body, edge) = (main(s), trim(s));
    lathe(
        mb,
        Vec3::new(0.0, 0.0, -0.02),
        Quat::IDENTITY,
        &prof,
        24,
        Vec2::ONE,
        |a, i| {
            let t = i as f32 / 5.0;
            let fold = 1.0 + 0.07 * t * (a * folds).cos();
            // (the points of its hem, hanging lowest between the folds)
            let drop = if points > 0.0 && i >= 3 { -0.06 * h.max(0.4) * (0.5 + 0.5 * (a * points).cos()).powi(2) * if i == 3 { 0.6 } else { 1.0 } } else { 0.0 };
            Vec2::new(fold, drop)
        },
        |_, i| if i >= 4 { edge } else { body },
    );
}

/// Bands from the rim of a dome up to its top (along the meridians at these angles).
fn bands(pen: &mut Pen, r: f32, tall: f32, angles: &[f32], p: Paint) {
    let at = HC + Vec3::new(0.0, -0.04, 0.0);
    for &a in angles {
        let path: Vec<Vec3> = (0..6)
            .map(|i| {
                let t = 0.1 + i as f32 / 5.0 * 1.45;
                let (sy, cy) = (t.cos(), t.sin());
                at + Vec3::new(a.sin() * cy * r * 1.025, sy * r * tall * 1.02, a.cos() * cy * r * 1.06)
            })
            .collect();
        sweep(&mut pen.mb, &path, &[0.028], 0.5, Vec3::Y, 4, p);
    }
}

/// Rivets along a rim.
fn rivets(pen: &mut Pen, at: Vec3, r: Vec3, n: usize, from: f32, to: f32, size: f32, p: Paint) {
    for i in 0..n {
        let a = from + (to - from) * i as f32 / (n.max(2) - 1) as f32;
        ball(&mut pen.mb, at + Vec3::new(a.sin() * r.x, 0.0, a.cos() * r.z), size, p);
    }
}

/// Feathered wings of plates at the sides of a helm.
fn wings(pen: &mut Pen, s: &Style, at: Vec3, k: f32) {
    let p = if s.motif == Motif::Dragon { paint(s.accent(), s.metal()) } else { fine(s) };
    for x in [-1.0f32, 1.0] {
        for i in 0..5 {
            let a = 0.25 + i as f32 * 0.28;
            let d = Vec3::new(x * a.sin() * 0.35, a.cos(), -0.35 - i as f32 * 0.05).normalize() * (0.55 - i as f32 * 0.06) * k;
            leaf(&mut pen.mb, at + Vec3::new(x * 0.56, 0.02 * i as f32, -0.05), d, Vec3::new(x, 0.0, 0.0), 0.15 * k, 0.04, p);
        }
    }
}

/// A great helm over the whole head: a barrel flaring at its foot, the visor below the eye slit standing a little
/// forward, a ledge of the trim over the brow, a keel down its front and over its top; rising to a sugar-loaf point,
/// or (`crowned`) rounded under a crown of points. Returns where the motif's crest sits, if it has one.
fn great_helm(pen: &mut Pen, s: &Style, crowned: bool) -> Option<Vec3> {
    let g = s.grow();
    let (body, band, slit) = (main(s), trim(s), paint(hex(0x121212), 0.0));
    // (radius, height) from the foot up; the roles of the rings below
    let mut prof: Vec<Vec2> = [
        (0.64, 1.25),
        (0.668, 1.285),
        (0.648, 1.325),
        (0.642, 1.336),
        (0.6, 1.44),
        (0.622, 1.65),
        (0.63, 1.69),
        (0.63, 1.702),
        (0.63, 1.782),
        (0.634, 1.795),
        (0.636, 1.85),
        (0.634, 1.862),
        (0.622, 1.96),
    ]
    .map(|(r, y)| Vec2::new(r, y))
    .to_vec();
    let top: &[(f32, f32)] =
        if crowned { &[(0.6, 2.06), (0.545, 2.15), (0.44, 2.24), (0.26, 2.31), (0.0, 2.34)] } else { &[(0.565, 2.08), (0.465, 2.2), (0.33, 2.3), (0.16, 2.38), (0.0, 2.43)] };
    prof.extend(top.iter().map(|(r, y)| Vec2::new(*r, *y)));
    let (foot, visor, eyes, brow) = (0..=2usize, 4..=6usize, 7..=8usize, 9..=10usize);
    // (the front: the visor and the slit across it, some 120 degrees wide)
    let front = |a: f32| ((a.cos() - 0.45) / 0.35).clamp(0.0, 1.0);
    let keel = |a: f32| ((a.cos().abs() - 0.94) / 0.06).max(0.0);
    let shape = |a: f32, i: usize| {
        let f = front(a);
        let k = if eyes.contains(&i) {
            1.0 - 0.09 * f + if a.cos() > 0.94 { 0.09 } else { 0.0 }
        } else if visor.contains(&i) {
            1.0 + 0.06 * f + 0.06 * keel(a) * (a.cos() > 0.0) as u8 as f32
        } else if brow.contains(&i) {
            1.012 + 0.02 * f
        } else if i >= 11 {
            1.0 + 0.06 * keel(a) * if crowned { 0.0 } else { 1.0 }
        } else {
            1.0
        };
        Vec2::new(k, 0.0)
    };
    // (the slit framed by the trim above and below, so that it reads on a dark helm)
    let paint_at = |a: f32, i: usize| {
        if foot.contains(&i) || brow.contains(&i) || (i == 6 && front(a) > 0.25) {
            band
        } else if eyes.contains(&i) && front(a) > 0.25 && a.cos() < 0.97 {
            slit
        } else {
            body
        }
    };
    lathe(&mut pen.mb, Vec3::new(0.0, 0.0, -0.02), Quat::IDENTITY, &prof, 16, Vec2::new(1.0, 1.06), shape, paint_at);
    // (a point on its surface, at the front (a = 0) or the back (a = π), ring i)
    let on = |a: f32, i: usize, lift: f32| {
        let r = prof[i].x * shape(a, i).x + lift;
        Vec3::new(a.sin() * r, prof[i].y, -0.02 + a.cos() * r * 1.06)
    };
    // the cross: a bar down its face from the slit to the foot, raised, in the finer metal
    let bar: Vec<Vec3> = [6usize, 5, 4, 3].iter().map(|i| on(0.0, *i, 0.01)).collect();
    sweep(&mut pen.mb, &bar, &[0.04], 0.55, Vec3::Z, 4, fine(s));
    // a comb over its top, from the brow to the nape
    let last = prof.len() - 1;
    let mut comb: Vec<Vec3> = (11..last).map(|i| on(0.0, i, 0.012)).collect();
    comb.push(Vec3::new(0.0, prof[last].y + 0.02, -0.02));
    comb.extend((11..last).rev().map(|i| on(std::f32::consts::PI, i, 0.012)));
    // (standing out from the helm, thin across it)
    let radii: Vec<f32> = (0..comb.len()).map(|k| 0.04 + 0.02 * (1.0 - ((k as f32 / (comb.len() - 1) as f32) * 2.0 - 1.0).abs())).collect();
    sweep(&mut pen.mb, &comb, &radii, 0.45, Vec3::X, 4, fine(s));
    // the breaths on its right cheek, and rivets on the band over the brow
    for (k, (a, y)) in [(-0.62f32, 1.46f32), (-0.76, 1.5), (-0.62, 1.54), (-0.76, 1.58), (-0.9, 1.54)].iter().enumerate() {
        let r = 0.62 * (1.0 + 0.06 * front(*a)) + 0.004;
        if k < 3 + (s.orn >= 2) as usize * 2 {
            ball(&mut pen.mb, Vec3::new(a.sin() * r, *y, -0.02 + a.cos() * r * 1.06), 0.022, slit);
        }
    }
    for a in [1.3f32, -1.3, std::f32::consts::PI] {
        let r = 0.636 * 1.012 + 0.012;
        ball(&mut pen.mb, Vec3::new(a.sin() * r, 1.82, -0.02 + a.cos() * r * 1.06), 0.03, fine(s));
    }
    if crowned {
        // a circlet and its points, lozenges standing round the crown, the tall ones tipped with a ball or a gem
        // (a crown is golden, whatever the helm is made of)
        let p = paint(gold().mix(&s.fine(), 0.25), 0.95);
        hoop_scaled(&mut pen.mb, Vec3::new(0.0, 2.1, -0.02), Vec3::Y, 0.592, 0.045, Vec3::new(1.0, 1.0, 1.06), p);
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            let at = Vec3::new(a.sin() * 0.59, 2.12, -0.02 + a.cos() * 0.59 * 1.06);
            let tall = i % 2 == 0;
            let d = Vec3::new(a.sin() * 0.06, if tall { 0.36 } else { 0.21 }, a.cos() * 0.06) * g;
            leaf(&mut pen.mb, at, d, Vec3::new(a.sin(), 0.1, a.cos()), if tall { 0.18 } else { 0.13 }, 0.04, p);
            if tall {
                if s.tier >= 2 {
                    gem(&mut pen.glow, at + d * 1.04, 0.04, s.light());
                } else {
                    ball(&mut pen.mb, at + d * 1.04, 0.035, p);
                }
            }
        }
        None
    } else {
        if s.orn >= 1 {
            ball(&mut pen.mb, Vec3::new(0.0, 2.43, -0.02), 0.045, fine(s));
        }
        Some(Vec3::new(0.0, 2.42, -0.03))
    }
}

/// Guards over the cheeks, hanging from the rim of a cap at the sides of the head (behind the face, so that it shows):
/// plates rounded above and narrowing to the jaw, leaning in a little, a rivet on each.
fn cheek_guards(pen: &mut Pen, s: &Style, p: Paint) {
    let guard = [(0.0, 0.0), (0.12, 0.02), (0.2, -0.06), (0.17, -0.24), (0.06, -0.4), (-0.04, -0.36), (-0.12, -0.2), (-0.13, -0.04)].map(|(x, y)| Vec2::new(x, y));
    for x in [-1.0f32, 1.0] {
        // (the plate's face looking out to the side, its front edge toward the face, leaning in at its foot)
        let q = Quat::from_rotation_y(x * std::f32::consts::FRAC_PI_2 - x * 0.35) * Quat::from_rotation_x(0.0) * Quat::from_rotation_z(x * 0.12);
        let tf = Transform::from_translation(HC + Vec3::new(x * 0.59, -0.06, 0.08)).with_rotation(q).with_scale(Vec3::new(x, 1.0, 1.0));
        plate(&mut pen.mb, &guard, 0.04, tf, p);
        ball(&mut pen.mb, tf.transform_point(Vec3::new(0.03, -0.1, 0.03)), 0.03, fine(s));
    }
}

pub fn head(m: &mut Maker, s: &Style, shape: Head) -> HeadOut {
    use Head::*;
    let mut pen = Pen::default();
    let g = s.grow();
    let mut out = HeadOut { show: None, covers: true };
    let top = Vec3::new(0.0, 2.3, -0.04);
    let mut crown_at = Some(top);
    match shape {
        KnightHelm => {
            out.show = Some("Knight_Helmet");
            crown_at = Some(Vec3::new(0.0, 2.42, -0.06));
        }
        BarbarianHat => {
            out.show = Some("Barbarian_Hat");
            crown_at = Some(Vec3::new(0.0, 2.38, -0.04));
        }
        MageHat => {
            out.show = Some("Mage_Hat");
            crown_at = None;
        }
        RogueHood => {
            crown_at = Some(Vec3::new(0.0, 2.2, -0.1));
        }
        Sallet => {
            dome(&mut pen, s, 0.6, 1.0, main(s));
            shell2(&mut pen.mb, HC + Vec3::new(0.0, -0.1, -0.02), Vec3::new(0.66, 0.52, 0.74), Quat::IDENTITY, |c| c.z < -0.3 && c.y < 0.2 && c.y > -0.75, 2, main(s));
            if s.orn >= 2 {
                bands(&mut pen, 0.6, 1.0, &[0.0], trim(s));
                rivets(&mut pen, HC + Vec3::new(0.0, 0.07, 0.0), Vec3::new(0.6, 0.0, 0.62), 5, -1.2, 1.2, 0.03, fine(s));
            }
        }
        Kettle => {
            dome(&mut pen, s, 0.58, 0.92, main(s));
            tube(&mut pen.mb, Vec3::new(0.0, 1.86, -0.02), Vec3::new(0.0, 1.8, -0.02), 0.6, 0.9 * g, 20, main(s));
            if s.orn >= 1 {
                hoop(&mut pen.mb, Vec3::new(0.0, 1.81, -0.02), Vec3::Y, 0.9 * g, 0.025, trim(s));
            }
        }
        Spangen | Horned | Coif => {
            if shape == Coif {
                pen.mb.append(&{
                    let mut h = super::hood_shell(Vec3::new(0.64, 0.66, 0.68));
                    super::recolour(&mut h, hex(0x8a9098).mix(&s.base(), 0.3), 0.8);
                    h.transformed(Transform::from_translation(Vec3::new(0.0, 1.7, -0.06)))
                });
            }
            dome(&mut pen, s, 0.6, if shape == Horned { 0.95 } else { 1.22 }, main(s));
            if shape != Horned {
                spike(&mut pen.mb, Vec3::new(0.0, 2.38, -0.03), Vec3::new(0.0, 2.5 + 0.03 * s.orn as f32, -0.04), 0.05, fine(s));
                block(&mut pen.mb, Vec3::new(0.0, 1.66, 0.62), Vec3::new(0.035, 0.13, 0.03), Quat::from_rotation_x(-0.1), trim(s));
            }
            bands(&mut pen, 0.6, if shape == Horned { 0.95 } else { 1.22 }, &[0.0, 1.57, -1.57, 3.14], trim(s));
            // (cheek guards on the finer and later ones)
            if (shape == Spangen && (s.orn >= 1 || s.band >= 2)) || (shape == Horned && s.band >= 2) {
                cheek_guards(&mut pen, s, main(s));
            }
            if shape == Horned {
                let hp = if s.motif == Motif::Dragon { paint(hex(0x2a1a18), 0.6) } else { paint(hex(0xe0d6b8), 0.1) };
                // (short horns standing up early on; then a bull's, sweeping out and up; at the last a ram's, curling
                // back and down round the ears, or two pairs)
                let kind = match s.band {
                    0 | 1 => 0,
                    2 => 1,
                    _ => 2 + s.choose(2, 9),
                };
                for x in [-1.0f32, 1.0] {
                    match kind {
                        0 => horn(&mut pen.mb, Vec3::new(x * 0.42, 2.08, 0.0), Vec3::new(x * 0.5, 1.0, 0.1), Vec3::new(x * 0.2, 0.0, -0.1), 0.34 * g, 0.09, hp),
                        1 => horn(&mut pen.mb, Vec3::new(x * 0.5, 2.0, 0.0), Vec3::new(x, 0.25, 0.15), Vec3::new(-x * 0.25, 0.95, 0.1), 0.62 * g, 0.12, hp),
                        2 => {
                            let root = Vec3::new(x * 0.48, 2.04, -0.05);
                            let path: Vec<Vec3> = (0..8)
                                .map(|i| {
                                    let a = i as f32 / 7.0 * 4.2;
                                    let r = 0.24 * g * (1.0 - i as f32 / 10.0);
                                    root + Vec3::new(x * (0.12 + 0.05 * i as f32), r * a.sin() + 0.04, -r * (1.0 - a.cos()) * 0.9 + 0.02 * i as f32)
                                })
                                .collect();
                            let radii: Vec<f32> = (0..8).map(|i| 0.12 * (1.0 - i as f32 / 8.5)).collect();
                            sweep(&mut pen.mb, &path, &radii, 1.0, Vec3::X, 7, hp);
                        }
                        _ => {
                            horn(&mut pen.mb, Vec3::new(x * 0.5, 2.0, 0.0), Vec3::new(x, 0.3, 0.1), Vec3::new(-x * 0.2, 0.9, 0.0), 0.55 * g, 0.11, hp);
                            horn(&mut pen.mb, Vec3::new(x * 0.32, 2.2, -0.12), Vec3::new(x * 0.4, 1.0, -0.4), Vec3::new(0.0, 0.2, -0.6), 0.42 * g, 0.08, hp);
                        }
                    }
                }
                if s.orn >= 2 {
                    let path: Vec<Vec3> = (0..9)
                        .map(|i| {
                            let a = (i as f32 / 8.0 - 0.5) * 4.6;
                            HC + Vec3::new(a.sin() * 0.6, -0.04 - 0.1 * (1.0 - a.cos()), a.cos() * 0.62)
                        })
                        .collect();
                    sweep(&mut pen.mb, &path, &[0.07], 1.0, Vec3::Y, 6, fur(s));
                }
                crown_at = None;
            }
        }
        Great | Crowned => {
            crown_at = great_helm(&mut pen, s, shape == Crowned);
        }
        Bascinet => {
            dome(&mut pen, s, 0.6, 1.18, main(s));
            spike(&mut pen.mb, Vec3::new(0.0, 1.6, 0.3), Vec3::new(0.0, 1.56, 0.95), 0.43, main(s));
            for x in [-1.0f32, 1.0] {
                leaf(&mut pen.mb, Vec3::new(x * 0.05, 1.79, 0.5), Vec3::new(x * 0.24, -0.02, 0.0), Vec3::new(0.0, 0.85, 0.5), 0.05, 0.03, paint(hex(0x141414), 0.0));
                ball(&mut pen.mb, Vec3::new(x * 0.58, 1.64, 0.18), 0.05, fine(s));
            }
            for i in 0..3 {
                ball(&mut pen.mb, Vec3::new(-0.16, 1.5 - i as f32 * 0.05, 0.62 + i as f32 * 0.02), 0.02, paint(hex(0x141414), 0.0));
            }
            if s.orn >= 1 {
                bands(&mut pen, 0.6, 1.18, &[0.0], trim(s));
            }
        }
        Winged => {
            dome(&mut pen, s, 0.6, 1.05, main(s));
            block(&mut pen.mb, Vec3::new(0.0, 1.66, 0.62), Vec3::new(0.035, 0.13, 0.03), Quat::from_rotation_x(-0.1), trim(s));
            bands(&mut pen, 0.6, 1.05, &[0.0], fine(s));
            cheek_guards(&mut pen, s, main(s));
            wings(&mut pen, s, Vec3::new(0.0, 1.88, 0.0), g);
            crown_at = if matches!(s.motif, Motif::Sun | Motif::None | Motif::Strap) { None } else { Some(top) };
        }
        SkullVisor => {
            dome(&mut pen, s, 0.6, 1.05, main(s));
            let bone = paint(hex(0xe0d6b8), 0.1);
            shell(&mut pen.mb, HC + Vec3::new(0.0, 0.0, 0.03), Vec3::new(0.6, 0.56, 0.62), Quat::IDENTITY, |c| c.z > 0.3 && c.y > -0.32 && c.y < 0.32, 3, bone);
            for x in [-1.0f32, 1.0] {
                if s.tier >= 2 {
                    gem(&mut pen.glow, Vec3::new(x * 0.21, 1.79, 0.56), 0.07, s.light());
                }
                egg(&mut pen.mb, Vec3::new(x * 0.21, 1.79, 0.55), Vec3::new(0.12, 0.09, 0.05), Quat::IDENTITY, paint(hex(0x141210), 0.0));
            }
            egg(&mut pen.mb, Vec3::new(0.0, 1.66, 0.6), Vec3::new(0.05, 0.06, 0.03), Quat::IDENTITY, paint(hex(0x141210), 0.0));
            for i in 0..6 {
                let a = (i as f32 - 2.5) * 0.12;
                block(&mut pen.mb, Vec3::new(a.sin() * 0.6, 1.58, a.cos() * 0.6), Vec3::new(0.028, 0.045, 0.02), Quat::from_rotation_y(a), bone);
            }
        }
        FurHood => {
            let mut h = super::hood_shell(Vec3::new(0.66, 0.66, 0.7));
            super::recolour(&mut h, fur(s).c, 0.0);
            pen.mb.append(&h.transformed(Transform::from_translation(Vec3::new(0.0, 1.74, -0.06))));
            let c = fur(s);
            // the wolf's head over the brow: its skull, its snout, its nose, its ears
            egg(&mut pen.mb, Vec3::new(0.0, 2.2, 0.15), Vec3::new(0.38, 0.22, 0.42), Quat::IDENTITY, c);
            egg(&mut pen.mb, Vec3::new(0.0, 2.08, 0.58), Vec3::new(0.17, 0.13, 0.26), Quat::from_rotation_x(0.25), c.darker(0.92));
            ball(&mut pen.mb, Vec3::new(0.0, 2.08, 0.84), 0.055, paint(hex(0x1a1a1a), 0.3));
            for x in [-1.0f32, 1.0] {
                leaf(&mut pen.mb, Vec3::new(x * 0.25, 2.3, 0.0), Vec3::new(x * 0.06, 0.3, -0.06), Vec3::Z, 0.2, 0.07, c);
                if s.tier >= 2 {
                    gem(&mut pen.glow, Vec3::new(x * 0.14, 2.2, 0.52), 0.04, s.light());
                } else {
                    ball(&mut pen.mb, Vec3::new(x * 0.14, 2.2, 0.51), 0.035, paint(hex(0x1a1a1a), 0.3));
                }
                // (teeth over the brow)
                spike(&mut pen.mb, Vec3::new(x * 0.12, 2.0, 0.7), Vec3::new(x * 0.12, 1.9, 0.72), 0.03, paint(hex(0xe8e0d0), 0.1));
            }
            crown_at = None;
        }
        Mask => {
            let mut h = super::hood_shell(Vec3::new(0.64, 0.64, 0.68));
            super::recolour(&mut h, fur(s).c, 0.0);
            pen.mb.append(&h.transformed(Transform::from_translation(Vec3::new(0.0, 1.74, -0.08))));
            let wood = paint(s.base().mix(&hex(0x8a6a44), 0.5), 0.1);
            let face = [(0.0, 0.42), (-0.3, 0.36), (-0.42, 0.1), (-0.36, -0.2), (-0.18, -0.4), (0.0, -0.48), (0.18, -0.4), (0.36, -0.2), (0.42, 0.1), (0.3, 0.36)].map(|(x, y)| Vec2::new(x, y));
            plate(&mut pen.mb, &face, 0.08, Transform::from_xyz(0.0, 1.66, 0.56), wood);
            for x in [-1.0f32, 1.0] {
                if s.tier >= 2 {
                    gem(&mut pen.glow, Vec3::new(x * 0.17, 1.76, 0.6), 0.05, s.light());
                }
                egg(&mut pen.mb, Vec3::new(x * 0.17, 1.76, 0.6), Vec3::new(0.09, 0.06, 0.02), Quat::from_rotation_z(x * 0.3), paint(hex(0x141210), 0.0));
                leaf(&mut pen.mb, Vec3::new(x * 0.2, 1.62, 0.61), Vec3::new(x * 0.02, -0.25, 0.0), Vec3::Z, 0.07, 0.02, paint(s.accent(), 0.0));
            }
            for i in 0..7 {
                let a = (i as f32 - 3.0) * 0.32;
                leaf(
                    &mut pen.mb,
                    Vec3::new(a.sin() * 0.45, 2.15, -0.1 + a.cos() * 0.3),
                    Vec3::new(a.sin() * 0.2, 0.55, -0.1) * g,
                    Vec3::new(0.0, 0.0, 1.0),
                    0.14,
                    0.03,
                    paint(if i % 2 == 0 { s.accent() } else { hex(0xe8e0d0) }, 0.0),
                );
            }
            crown_at = None;
        }
        Hood | Cowl => {
            let big = if shape == Cowl { 1.08 } else { 1.0 };
            let mut h = super::hood_shell(Vec3::new(0.66, 0.66, 0.7) * big);
            super::recolour(&mut h, s.base(), 0.05);
            pen.mb.append(&h.transformed(Transform::from_translation(Vec3::new(0.0, 1.72, -0.06 + if shape == Cowl { 0.05 } else { 0.0 }))));
            // (a band of the trim over the crown, from brow to nape)
            if s.orn >= 1 {
                let path: Vec<Vec3> = (0..6)
                    .map(|i| {
                        let t = 0.35 + i as f32 / 5.0 * 1.9;
                        Vec3::new(0.0, 1.72 + t.sin() * 0.67 * big, -0.06 + t.cos() * 0.71 * big)
                    })
                    .collect();
                sweep(&mut pen.mb, &path, &[0.04], 0.4, Vec3::Y, 5, trim(s));
            }
            if shape == Hood {
                // (its point falls back and down, longer the finer)
                let len = 0.4 + 0.12 * s.orn as f32;
                let path = [Vec3::new(0.0, 2.0, -0.5), Vec3::new(0.0, 2.0, -0.7), Vec3::new(0.0, 1.85, -0.85), Vec3::new(0.0, 1.85 - len * 0.6, -0.92)];
                sweep(&mut pen.mb, &path, &[0.17, 0.13, 0.08, 0.02], 1.0, Vec3::X, 7, main(s).darker(0.92));
            } else {
                // the mantle about the shoulders
                let mut cloak = Pen::default();
                mantle(&mut cloak.mb, s, 1.38, 0.36, 1.04, 0.57, 8.0, if s.orn >= 2 { 6.0 } else { 0.0 });
                if s.orn >= 2 {
                    emblem(&mut cloak.mb, &mut cloak.glow, s, Vec3::new(0.0, 1.2, 0.47), Vec3::new(0.0, 0.5, 1.0), 0.35);
                }
                m.take("chest", cloak);
            }
            // (the motif's crest sits on the crown of the hood: a wolf's ears, a ridge of bones, a fin, antlers)
            crown_at = Some(Vec3::new(0.0, 2.3, -0.08));
        }
        Bandana => {
            hoop_scaled(&mut pen.mb, Vec3::new(0.0, 1.88, -0.02), Vec3::new(0.0, 1.0, -0.15), 0.54, 0.055, Vec3::new(1.0, 1.0, 1.06), main(s));
            ball(&mut pen.mb, Vec3::new(0.0, 1.88, -0.6), 0.08, main(s));
            for x in [-1.0f32, 1.0] {
                leaf(&mut pen.mb, Vec3::new(0.0, 1.88, -0.62), Vec3::new(x * 0.12, -0.42, -0.12), Vec3::new(0.0, 0.0, -1.0), 0.12, 0.03, main(s).darker(0.9));
            }
            if s.orn >= 1 {
                horn(&mut pen.mb, Vec3::new(0.5, 1.92, -0.12), Vec3::new(0.25, 1.0, -0.35), Vec3::new(0.0, 0.0, -0.3), 0.5 * g, 0.05, paint(s.accent(), 0.0));
            }
            out.covers = false;
        }
        Cap => {
            dome(&mut pen, s, 0.58, 0.95, leather(s));
            for x in [-1.0f32, 1.0] {
                egg(&mut pen.mb, Vec3::new(x * 0.54, 1.6, -0.02), Vec3::new(0.08, 0.22, 0.18), Quat::IDENTITY, leather(s));
            }
            leaf(&mut pen.mb, Vec3::new(0.0, 1.84, 0.5), Vec3::new(0.0, -0.04, 0.22), Vec3::Y, 0.5, 0.03, leather(s).darker(0.85));
        }
        RangerHat => {
            egg(&mut pen.mb, Vec3::new(0.0, 2.08, -0.03), Vec3::new(0.44, 0.3, 0.44), Quat::IDENTITY, main(s));
            tube(&mut pen.mb, Vec3::new(0.0, 1.95, -0.02), Vec3::new(0.0, 1.9, -0.02), 0.5, 0.84 * g, 20, main(s));
            hoop(&mut pen.mb, Vec3::new(0.0, 1.98, -0.03), Vec3::Y, 0.46, 0.04, trim(s));
            let path = [Vec3::new(0.42, 2.02, -0.1), Vec3::new(0.52, 2.3, -0.3), Vec3::new(0.56, 2.5, -0.55), Vec3::new(0.54, 2.55, -0.75)];
            sweep(&mut pen.mb, &path, &[0.04, 0.07, 0.05, 0.01], 0.3, Vec3::X, 6, paint(if s.tier >= 1 { s.accent() } else { hex(0xd8d0c0) }, 0.0));
            crown_at = None;
        }
        Antlers => {
            hoop(&mut pen.mb, Vec3::new(0.0, 1.86, -0.02), Vec3::new(0.0, 1.0, -0.12), 0.56, 0.045, paint(hex(0x7a5a38), 0.1));
            let leafy = Style { motif: Motif::Leaf, ..*s };
            crest(&mut pen.mb, &mut pen.glow, &leafy, Vec3::new(0.0, 2.2, -0.05), 1.0 * g);
            out.covers = false;
            crown_at = None;
        }
        LeafCrown => {
            hoop(&mut pen.mb, Vec3::new(0.0, 1.86, -0.02), Vec3::new(0.0, 1.0, -0.12), 0.55, 0.04, paint(hex(0x7a5a38), 0.1));
            let green = hex(0x6ab04a).mix(&s.base(), 0.08);
            for i in 0..12 {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                let at = Vec3::new(a.sin() * 0.56, 1.88 - 0.06 * a.cos(), -0.02 + a.cos() * 0.57);
                let d = Vec3::new(a.sin() * 0.12, 0.2 + 0.06 * (i % 2) as f32, a.cos() * 0.12) * g;
                leaf(&mut pen.mb, at, d, Vec3::new(a.sin(), 0.2, a.cos()), 0.13, 0.03, paint(green * (0.85 + 0.15 * (i % 3) as f32), 0.0));
            }
            for x in [-0.22f32, 0.0, 0.22] {
                ball(&mut pen.mb, Vec3::new(x, 1.9, 0.58 - x.abs() * 0.2), 0.04, paint(s.accent(), 0.2));
            }
            out.covers = false;
            crown_at = None;
        }
        Circlet | Halo | Mitre => {
            let band = paint(gold().mix(&s.base(), 0.35), 0.9);
            hoop_scaled(&mut pen.mb, Vec3::new(0.0, 1.8, 0.02), Vec3::new(0.0, 1.0, -0.12), 0.56, 0.035, Vec3::new(1.0, 1.0, 0.98), band);
            gem(&mut pen.glow, Vec3::new(0.0, 1.76, 0.58), 0.06, s.light());
            if s.orn >= 3 && shape != Mitre {
                let spire = [Vec2::new(0.0, 0.32), Vec2::new(-0.12, 0.08), Vec2::new(-0.18, 0.0), Vec2::new(0.18, 0.0), Vec2::new(0.12, 0.08)];
                plate(&mut pen.mb, &spire, 0.04, Transform::from_xyz(0.0, 1.8, 0.57).with_rotation(Quat::from_rotation_x(-0.15)), band);
            }
            out.covers = false;
            if shape == Halo {
                hoop(&mut pen.glow, Vec3::new(0.0, 2.55, -0.08), Vec3::new(0.0, 1.0, -0.2), 0.42, 0.03, lit(s.light()));
                for i in 0..4 {
                    let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.4;
                    crystal(&mut pen.mb, Vec3::new(a.cos() * 0.62, 2.25, -0.05 + a.sin() * 0.62), Vec3::Y * 0.26, 0.05, paint(s.accent(), 0.9));
                }
                crown_at = None;
            }
            if shape == Mitre {
                let arch = [Vec2::new(0.0, 0.0), Vec2::new(-0.36, 0.0), Vec2::new(-0.38, 0.3), Vec2::new(-0.25, 0.62), Vec2::new(0.0, 0.85), Vec2::new(0.25, 0.62), Vec2::new(0.38, 0.3), Vec2::new(0.36, 0.0)];
                for z in [0.18f32, -0.24] {
                    plate(&mut pen.mb, &arch, 0.06, Transform::from_xyz(0.0, 1.88, z), main(s));
                }
                // (the cloth between its plates, swelling, on a band about the brow; a cross of the trim on its front)
                egg(&mut pen.mb, Vec3::new(0.0, 2.1, -0.03), Vec3::new(0.35, 0.34, 0.2), Quat::IDENTITY, main(s).darker(0.85));
                turned(
                    &mut pen.mb,
                    Vec3::new(0.0, 0.0, -0.03),
                    Quat::IDENTITY,
                    &[Vec2::new(0.6, 1.8), Vec2::new(0.61, 1.84), Vec2::new(0.58, 1.95), Vec2::new(0.5, 2.0)],
                    16,
                    fine(s),
                );
                block(&mut pen.mb, Vec3::new(0.0, 2.25, 0.215), Vec3::new(0.04, 0.3, 0.02), Quat::IDENTITY, fine(s));
                block(&mut pen.mb, Vec3::new(0.0, 2.3, 0.215), Vec3::new(0.18, 0.035, 0.02), Quat::IDENTITY, fine(s));
                out.covers = true;
                crown_at = None;
            }
        }
        PointedHat => {
            tube(&mut pen.mb, Vec3::new(0.0, 1.96, -0.02), Vec3::new(0.0, 1.92, -0.02), 0.58, 0.98 * g, 22, main(s));
            let h = 0.9 + 0.1 * s.orn as f32;
            let path = [Vec3::new(0.0, 1.95, -0.02), Vec3::new(0.0, 2.2, -0.04), Vec3::new(0.0, 2.2 + h * 0.4, -0.1), Vec3::new(0.0, 2.2 + h * 0.7, -0.25), Vec3::new(0.0, 2.15 + h * 0.85, -0.5)];
            sweep(&mut pen.mb, &path, &[0.52, 0.42, 0.26, 0.12, 0.02], 1.0, Vec3::Z, 12, main(s));
            hoop(&mut pen.mb, Vec3::new(0.0, 2.04, -0.02), Vec3::Y, 0.5, 0.05, trim(s));
            if s.orn >= 2 {
                emblem(&mut pen.mb, &mut pen.glow, s, Vec3::new(0.0, 2.04, 0.52), Vec3::Z, 0.3);
            }
            crown_at = None;
        }
        BoneCrown => {
            let bone = paint(hex(0xe0d6b8), 0.1);
            hoop_scaled(&mut pen.mb, Vec3::new(0.0, 1.86, -0.02), Vec3::new(0.0, 1.0, -0.12), 0.56, 0.04, Vec3::new(1.0, 1.0, 1.02), paint(s.base() * 0.7, 0.3));
            for i in 0..9 {
                let a = (i as f32 - 4.0) * 0.38;
                let at = Vec3::new(a.sin() * 0.56, 1.9, -0.02 + a.cos() * 0.57);
                let h = 0.22 + 0.1 * (4 - (i as i32 - 4).abs()) as f32 * 0.25;
                spike(&mut pen.mb, at, at + Vec3::new(a.sin() * 0.06, h * g, a.cos() * 0.06), 0.045, bone);
            }
            let bs = Style { motif: Motif::Bone, ..*s };
            skull(&mut pen.mb, &mut pen.glow, &bs, Vec3::new(0.0, 1.92, 0.6), Quat::IDENTITY, 0.36);
            out.covers = false;
            crown_at = None;
        }
    }
    // (a crown of bones or antlers, a wreath or a circlet of a set wears its set's crest above it too)
    if crown_at.is_none() && s.set > 0 && matches!(shape, BoneCrown | Antlers | LeafCrown | Circlet) && !matches!(s.motif, Motif::Bone | Motif::Leaf) {
        crown_at = Some(top + Vec3::Y * 0.04);
    }
    // the motif's crest on the finer pieces
    if let Some(at) = crown_at {
        if ornamented(s) || (s.motif == Motif::None && s.orn >= 3) {
            crest(&mut pen.mb, &mut pen.glow, s, at, g);
        }
    }
    m.take("head", pen);
    out
}

// ================================================================ the shoulders

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shoulders {
    /// plates in layers
    Lames,
    /// one great round plate with a rim and a ridge
    Dome,
    /// a round plate with spikes
    Spiked,
    /// rows of scales
    Scale,
    /// flat plates stacked like a roof, flaring out
    Angular,
    /// a thick roll of fur over both shoulders and the nape
    FurMantle,
    /// a pad of mail with a leather strap
    MailPad,
    /// caps of leather with a strap
    Caps,
    /// leather flaps over the upper arm
    Flaps,
    /// one great plate on the left, its strap across the chest
    Single,
    /// rolls of padded cloth
    Pads,
    /// a short cape about the shoulders
    Mantle,
    /// a collar standing up behind the head
    HighCollar,
    /// discs of light floating over the shoulders
    Discs,
}

pub fn shoulder_shape(s: &Style) -> Shoulders {
    use Shoulders::*;
    let opts: &[(Shoulders, u8, u8)] = match s.family {
        Family::Plate => &[(Lames, 0, 2), (Dome, 0, 4), (Angular, 1, 4), (Scale, 1, 4), (Spiked, 2, 4), (Lames, 3, 4)],
        Family::Mail => &[(MailPad, 0, 2), (FurMantle, 0, 4), (Scale, 1, 3), (Spiked, 2, 4), (Dome, 2, 4)],
        Family::Leather => &[(Caps, 0, 2), (Flaps, 0, 4), (Single, 1, 4), (FurMantle, 2, 4), (Scale, 3, 4)],
        Family::Cloth => &[(Pads, 0, 2), (Mantle, 0, 4), (HighCollar, 2, 4), (Discs, 3, 4), (Pads, 3, 4)],
    };
    if s.motif == Motif::Fur && s.set > 0 && s.family != Family::Cloth {
        return FurMantle;
    }
    if s.motif == Motif::Dragon && s.set > 0 && s.family == Family::Plate {
        return Scale;
    }
    let fit: Vec<Shoulders> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    if fit.is_empty() {
        return opts[0].0;
    }
    fit[s.choose(fit.len(), 2)]
}

pub fn shoulders(m: &mut Maker, s: &Style, shape: Shoulders) {
    use Shoulders::*;
    let g = s.grow();
    let mut pen = Pen::default();
    let orn = ornamented(s);
    match shape {
        FurMantle => {
            let c = fur(s);
            let path: Vec<Vec3> = (0..9)
                .map(|i| {
                    let a = (i as f32 / 8.0 - 0.5) * 3.6;
                    Vec3::new(a.sin() * 0.44, 1.3 + 0.04 * a.cos(), -0.04 - a.cos() * 0.2 + 0.02 * (a * 3.0).sin())
                })
                .collect();
            sweep(&mut pen.mb, &path, &[0.17 * g, 0.2 * g, 0.21 * g, 0.2 * g, 0.21 * g, 0.2 * g, 0.21 * g, 0.2 * g, 0.17 * g], 0.85, Vec3::Y, 9, c);
            for (i, p) in path.iter().enumerate().skip(1).step_by(2) {
                let out = Vec3::new(p.x, 0.5, p.z + 0.04).normalize();
                leaf(&mut pen.mb, *p + out * 0.12, out * 0.2 * g, Vec3::Y, 0.14, 0.05, c.darker(0.85 + 0.03 * i as f32));
            }
            for x in [-1.0f32, 1.0] {
                // (a skull of a beast, or a plate, on each shoulder of the finer)
                if s.orn >= 2 || orn {
                    let at = Vec3::new(x * 0.46, 1.42, 0.02);
                    if orn {
                        deco_spike(&mut pen.mb, &mut pen.glow, s, at, Vec3::new(x * 0.7, 0.7, 0.0), 0.28 * g);
                    } else {
                        egg(&mut pen.mb, at, Vec3::new(0.18, 0.08, 0.2), Quat::from_rotation_z(-x * 0.4), main(s));
                    }
                }
            }
            m.take("chest", pen);
            return;
        }
        Mantle => {
            mantle(&mut pen.mb, s, 1.36, 0.34, 1.08, 0.53 * g, 10.0, if s.orn >= 1 { 5.0 } else { 0.0 });
            if s.orn >= 2 {
                // (tassels from its points)
                for i in 0..5 {
                    let a = i as f32 / 5.0 * std::f32::consts::TAU;
                    let at = Vec3::new(a.sin() * 0.57 * g, 1.05, -0.02 + a.cos() * 0.57 * g);
                    tube(&mut pen.mb, at, at - Vec3::Y * 0.1, 0.018, 0.03, 5, fine(s));
                }
            }
            if orn {
                for x in [-1.0f32, 1.0] {
                    deco_spike(&mut pen.mb, &mut pen.glow, s, Vec3::new(x * 0.4, 1.26, 0.0), Vec3::new(x * 0.6, 0.8, 0.0), 0.24 * g);
                }
            }
            m.take("chest", pen);
            return;
        }
        HighCollar => {
            // (two fans standing beside and behind the head, clear of the hair falling down the nape)
            for x in [-1.0f32, 1.0] {
                let fan = [Vec2::new(0.0, 0.0), Vec2::new(0.34, 0.0), Vec2::new(0.42, 0.45), Vec2::new(0.3, 0.75), Vec2::new(0.08, 0.5)];
                let tf = Transform::from_xyz(x * 0.22, 1.28, -0.3).with_rotation(Quat::from_rotation_y(x * -0.7) * Quat::from_rotation_x(-0.25)).with_scale(Vec3::new(x * g, g, 1.0));
                plate(&mut pen.mb, &fan, 0.05, tf, main(s));
                let edge = [Vec2::new(0.34, 0.0), Vec2::new(0.42, 0.45), Vec2::new(0.3, 0.75)];
                let pts: Vec<Vec3> = edge.iter().map(|v| tf.transform_point(Vec3::new(v.x, v.y, 0.0))).collect();
                sweep(&mut pen.mb, &pts, &[0.03], 1.0, Vec3::Y, 5, trim(s));
                egg(&mut pen.mb, Vec3::new(x * 0.38, 1.28, 0.0), Vec3::new(0.2, 0.1, 0.22), Quat::from_rotation_z(-x * 0.32), main(s));
                if s.tier >= 2 {
                    gem(&mut pen.glow, pts[1] + Vec3::Y * 0.02, 0.04, s.light());
                }
            }
            if orn {
                for x in [-1.0f32, 1.0] {
                    deco_spike(&mut pen.mb, &mut pen.glow, s, Vec3::new(x * 0.42, 1.34, 0.02), Vec3::new(x * 0.5, 0.9, 0.0), 0.22 * g);
                }
            }
            m.take("chest", pen);
            return;
        }
        Single => {
            let x = 1.0f32;
            let at = Vec3::new(x * 0.4, 1.3, 0.0);
            shell(&mut pen.mb, at, Vec3::new(0.3, 0.2, 0.3) * g, Quat::from_rotation_z(-0.35), |c| c.y > -0.15, 2, main(s));
            shell(&mut pen.mb, at + Vec3::new(0.08, -0.12, 0.0), Vec3::new(0.27, 0.18, 0.28) * g, Quat::from_rotation_z(-0.5), |c| c.y > -0.1, 2, leather(s));
            // the strap across the chest to the other hip
            let path = [Vec3::new(0.3, 1.24, 0.3), Vec3::new(0.0, 0.95, 0.4), Vec3::new(-0.3, 0.62, 0.38)];
            sweep(&mut pen.mb, &path, &[0.05], 0.3, Vec3::Z, 5, leather(s).darker(0.8));
            let back = [Vec3::new(0.3, 1.24, -0.3), Vec3::new(0.0, 0.95, -0.38), Vec3::new(-0.3, 0.62, -0.36)];
            sweep(&mut pen.mb, &back, &[0.05], 0.3, Vec3::Z, 5, leather(s).darker(0.8));
            emblem(&mut pen.mb, &mut pen.glow, s, Vec3::new(0.0, 0.95, 0.42), Vec3::new(0.0, 0.2, 1.0), 0.28);
            // (and a small cap on the right)
            egg(&mut pen.mb, Vec3::new(-0.38, 1.3, 0.0), Vec3::new(0.18, 0.08, 0.19), Quat::from_rotation_z(0.32), leather(s));
            if orn {
                deco_spike(&mut pen.mb, &mut pen.glow, s, at + Vec3::new(0.08, 0.14, 0.0), Vec3::new(0.6, 0.8, 0.0), 0.3 * g);
            }
            m.take("chest", pen);
            return;
        }
        _ => {}
    }
    for x in [-1.0f32, 1.0] {
        // (the grander pieces grow outward, off the shoulder, so that their inner edge stays clear of the chin)
        let at = Vec3::new(x * (0.4 + 0.45 * (g - 1.0)), 1.3 - 0.1 * (g - 1.0), 0.0);
        let tilt = Quat::from_rotation_z(-x * 0.35);
        let out = Vec3::new(x * 0.8, 0.6, 0.0).normalize();
        match shape {
            Lames => {
                let n = 2 + (s.orn >= 2) as usize;
                for i in 0..n {
                    let f = i as f32;
                    let p = if i % 2 == 1 && s.tier >= 1 { trim(s) } else { main(s) };
                    shell(&mut pen.mb, at + Vec3::new(x * 0.05 * f, -0.09 * f, 0.0), Vec3::new(0.26 - 0.015 * f, 0.15, 0.28 - 0.01 * f) * g, Quat::from_rotation_z(-x * (0.35 + 0.18 * f)), |c| c.y > -0.05, 2, p);
                }
            }
            Dome | Spiked => {
                shell(&mut pen.mb, at + Vec3::new(x * 0.02, 0.0, 0.0), Vec3::new(0.31, 0.24, 0.32) * g, tilt, |c| c.y > -0.25, 2, main(s));
                hoop_scaled(&mut pen.mb, at + tilt * Vec3::new(x * 0.02, -0.06, 0.0), tilt * Vec3::Y, 0.3 * g, 0.03 + 0.005 * s.orn as f32, Vec3::new(1.0, 1.0, 1.05), trim(s));
                if s.orn >= 1 {
                    block(&mut pen.mb, at + tilt * Vec3::new(0.0, 0.22 * g, 0.0), Vec3::new(0.03, 0.03, 0.26 * g), tilt, fine(s));
                }
                if shape == Spiked && !orn {
                    for (dz, len) in [(-0.14f32, 0.22f32), (0.0, 0.3), (0.14, 0.22)] {
                        let base = at + tilt * Vec3::new(0.0, 0.2 * g, dz * g);
                        spike(&mut pen.mb, base, base + (out + Vec3::Y * 0.3).normalize() * len * g, 0.05, fine(s));
                    }
                }
                gem_on(&mut pen, s, at + tilt * Vec3::new(0.0, 0.08, 0.3 * g));
            }
            Scale => {
                for row in 0..3 {
                    for k in 0..4 {
                        let a = (k as f32 - 1.5) * 0.5;
                        let base = at + tilt * Vec3::new(x * 0.06 * row as f32, 0.2 - 0.1 * row as f32, a * 0.18) * g;
                        let d = tilt * Vec3::new(x * 0.18, -0.12, a * 0.05) * g;
                        let p = if (row + k) % 2 == 0 { main(s) } else { paint(s.accent(), s.metal()) };
                        leaf(&mut pen.mb, base, d, tilt * Vec3::Y, 0.17 * g, 0.04, p);
                    }
                }
                egg(&mut pen.mb, at, Vec3::new(0.22, 0.12, 0.24), tilt, main(s).darker(0.85));
            }
            Angular => {
                // (wide plates flaring up and out at their edge, each over the last, and a ridge standing on top)
                for i in 0..3 {
                    let f = i as f32;
                    let q = Quat::from_rotation_z(-x * (0.25 + 0.22 * f));
                    let p = if i == 1 && s.tier >= 1 { trim(s) } else { main(s) };
                    shell(&mut pen.mb, at + Vec3::new(x * (0.02 + 0.07 * f), 0.04 - 0.09 * f, 0.0), Vec3::new(0.3 - 0.02 * f, 0.09, 0.3 - 0.02 * f) * g, q, |c| c.y > 0.1, 2, p);
                }
                block(&mut pen.mb, at + Vec3::new(x * -0.01, 0.12, 0.0), Vec3::new(0.022, 0.07, 0.24) * g, tilt, fine(s));
                gem_on(&mut pen, s, at + Vec3::new(x * 0.06, 0.06, 0.28 * g));
            }
            MailPad => {
                shell(&mut pen.mb, at, Vec3::new(0.26, 0.18, 0.27) * g, tilt, |c| c.y > -0.3, 2, paint(hex(0x8a9098).mix(&s.base(), 0.25), 0.8));
                hoop(&mut pen.mb, at + Vec3::new(x * 0.06, -0.06, 0.0), Vec3::X, 0.17, 0.03, leather(s));
                if s.orn >= 1 {
                    egg(&mut pen.mb, at + Vec3::new(0.0, 0.06, 0.0), Vec3::new(0.18, 0.07, 0.2), tilt, leather(s));
                }
            }
            Caps => {
                egg(&mut pen.mb, at, Vec3::new(0.21, 0.1, 0.22) * g, tilt, leather(s));
                hoop(&mut pen.mb, at + Vec3::new(x * 0.04, -0.02, 0.0), Vec3::X, 0.16, 0.022, trim(s));
                if s.orn >= 2 {
                    rivets(&mut pen, at + Vec3::new(0.0, 0.08, 0.0), Vec3::new(0.12, 0.0, 0.14), 3, -1.0, 1.0, 0.025, fine(s));
                }
            }
            Flaps => {
                egg(&mut pen.mb, at, Vec3::new(0.2, 0.09, 0.21), tilt, leather(s));
                let n = 2 + (s.orn >= 2) as usize;
                for i in 0..n {
                    let f = i as f32;
                    let base = at + Vec3::new(x * (0.1 + 0.08 * f), 0.02 - 0.05 * f, 0.0);
                    leaf(&mut pen.mb, base, Vec3::new(x * 0.14, -0.2, 0.0) * g, Vec3::new(x * 0.6, 0.8, 0.0), 0.32 * g, 0.04, if i % 2 == 0 { main(s) } else { leather(s) });
                }
            }
            Pads => {
                for i in 0..2 + (s.orn >= 3) as usize {
                    let f = i as f32;
                    egg(
                        &mut pen.mb,
                        at + Vec3::new(x * 0.06 * f, -0.06 * f, 0.0),
                        Vec3::new(0.22 - 0.02 * f, 0.11, 0.24 - 0.02 * f) * g,
                        Quat::from_rotation_z(-x * (0.35 + 0.2 * f)),
                        if i == 1 { trim(s) } else { main(s) },
                    );
                }
                if s.orn >= 2 {
                    for k in 0..4 {
                        let a = (k as f32 - 1.5) * 0.35;
                        let base = at + Vec3::new(x * 0.18, -0.06, a * 0.3);
                        tube(&mut pen.mb, base, base - Vec3::Y * 0.14, 0.018, 0.03, 5, fine(s));
                    }
                }
            }
            Discs => {
                egg(&mut pen.mb, at, Vec3::new(0.2, 0.1, 0.22), tilt, main(s));
                let c = at + Vec3::new(x * 0.12, 0.3, 0.0);
                hoop(&mut pen.mb, c, Vec3::new(x * 0.4, 1.0, 0.0), 0.16 * g, 0.025, fine(s));
                block(&mut pen.glow, c, Vec3::new(0.11, 0.012, 0.11) * g, frame(Vec3::new(x * 0.4, 1.0, 0.0), Vec3::Z), lit(s.light()));
                ball(&mut pen.glow, c + Vec3::Y * 0.02, 0.05, lit(s.light()));
            }
            _ => {}
        }
        if orn && !matches!(shape, Discs) {
            deco_spike(&mut pen.mb, &mut pen.glow, s, at + Vec3::new(x * 0.06, 0.16, 0.0), out, 0.3 * g);
        }
    }
    m.take("chest", pen);
}

/// A gem on a finer piece (from rare up).
fn gem_on(pen: &mut Pen, s: &Style, at: Vec3) {
    if s.tier >= 2 {
        gem(&mut pen.glow, at, 0.045, s.light());
    }
}

// ================================================================ the body

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chest {
    /// a breastplate with a boss
    Breastplate,
    /// a breastplate, and a tabard hanging before it
    Tabard,
    /// a cuirass with bands about the belly
    Cuirass,
    /// a vest of studs
    Brigandine,
    /// rows of scales
    ScaleCoat,
    /// a breastplate under a great collar
    Gorget,
    /// a breastbone and ribs
    Ribs,
    /// mail, crossed straps and a round buckle
    MailHarness,
    /// a fur collar, a strap and toggles of bone
    FurHarness,
    /// a jerkin with a bandolier
    Jerkin,
    /// crossed straps with buckles and pouches
    Harness,
    /// leather flaps in rows
    Lamellar,
    /// a robe with a high collar
    Robe,
    /// a stole hanging from the neck
    Vestments,
    /// a sash across the robe
    Sash,
    /// a coat open at the sides over the robe, belted, the emblem on its front
    Surcoat,
}

pub fn chest_shape(noun: &str, s: &Style) -> Chest {
    use Chest::*;
    let n = noun.to_lowercase();
    let opts: &[(Chest, u8, u8)] = match s.family {
        Family::Plate => &[(Breastplate, 0, 2), (Cuirass, 0, 4), (Brigandine, 1, 3), (Tabard, 1, 4), (ScaleCoat, 2, 4), (Gorget, 3, 4)],
        Family::Mail if n.contains("fell") => &[(FurHarness, 0, 4), (MailHarness, 2, 4)],
        Family::Mail => &[(MailHarness, 0, 4), (Tabard, 0, 3), (ScaleCoat, 2, 4), (FurHarness, 1, 4)],
        Family::Leather => &[(Jerkin, 0, 2), (Harness, 0, 4), (Lamellar, 1, 4), (FurHarness, 2, 4), (Brigandine, 3, 4)],
        Family::Cloth => &[(Robe, 0, 4), (Sash, 0, 3), (Vestments, 1, 4), (Surcoat, 2, 4), (Robe, 3, 4)],
    };
    if s.motif == Motif::Bone && s.set > 0 && s.family == Family::Plate {
        return Ribs;
    }
    if s.motif == Motif::Bone && s.family == Family::Cloth && s.orn >= 3 {
        return Ribs;
    }
    let fit: Vec<Chest> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    if fit.is_empty() {
        return opts[0].0;
    }
    fit[s.choose(fit.len(), 3)]
}

/// A border of the trim along a hem, lying flat on the cloth (facing `out`).
fn border(pen: &mut Pen, hem: &[Vec3], out: Vec3, p: Paint) {
    sweep(&mut pen.mb, hem, &[0.024], 0.55, out, 4, p);
}

/// The breast's front (the torso is about 0.37 deep before the chest bone).
const FRONT: f32 = 0.35;

pub fn chest(m: &mut Maker, s: &Style, shape: Chest) {
    use Chest::*;
    let mut pen = Pen::default();
    let g = s.grow();
    let orn = ornamented(s);
    // where the emblem goes, if it has one
    let mut badge = Some((Vec3::new(0.0, 1.0, FRONT + 0.1), 0.42));
    match shape {
        Breastplate | Tabard | Cuirass | Gorget => {
            egg(&mut pen.mb, Vec3::new(0.0, 0.98, FRONT - 0.04), Vec3::new(0.38, 0.32, 0.12), Quat::IDENTITY, main(s));
            if s.orn >= 1 {
                block(&mut pen.mb, Vec3::new(0.0, 1.0, FRONT + 0.07), Vec3::new(0.025, 0.26, 0.02), Quat::from_rotation_x(-0.05), trim(s));
            }
            if shape == Cuirass {
                for (i, y) in [0.62f32, 0.72, 0.82].iter().enumerate() {
                    hoop_scaled(&mut pen.mb, Vec3::new(0.0, *y, 0.0), Vec3::Y, 0.4, 0.04, Vec3::new(1.0, 1.0, 0.92), if i == 1 && s.tier >= 1 { trim(s) } else { main(s) });
                }
            }
            if shape == Gorget {
                tube(&mut pen.mb, Vec3::new(0.0, 1.38, -0.02), Vec3::new(0.0, 1.2, -0.02), 0.32, 0.5 * g, 18, main(s));
                hoop(&mut pen.mb, Vec3::new(0.0, 1.21, -0.02), Vec3::Y, 0.5 * g, 0.035, fine(s));
                hoop(&mut pen.mb, Vec3::new(0.0, 1.37, -0.02), Vec3::Y, 0.32, 0.03, fine(s));
                rivets(&mut pen, Vec3::new(0.0, 1.27, -0.02), Vec3::new(0.44, 0.0, 0.44) * g, 7, -1.4, 1.4, 0.025, fine(s));
            }
            if shape == Tabard {
                let cloth = paint(if s.family == Family::Mail { s.base() } else { s.accent() }, 0.05);
                let back = cloth.darker(0.8);
                let front =
                    sheet(&mut pen.mb, Vec3::new(-0.17, 0.78, FRONT + 0.06), Vec3::new(0.17, 0.78, FRONT + 0.06), -Vec3::Y, Vec3::Z, 0.56, 0.15, 0.1, 0.0, 0.02, back, cloth);
                let rear = sheet(&mut pen.mb, Vec3::new(0.17, 0.78, -0.36), Vec3::new(-0.17, 0.78, -0.36), -Vec3::Y, -Vec3::Z, 0.56, 0.15, 0.1, 0.0, 0.02, back, cloth);
                border(&mut pen, &front, Vec3::Z, fine(s));
                border(&mut pen, &rear, -Vec3::Z, fine(s));
                badge = Some((Vec3::new(0.0, 0.5, FRONT + 0.16), 0.36));
            }
        }
        Brigandine => {
            egg(&mut pen.mb, Vec3::new(0.0, 0.88, FRONT - 0.08), Vec3::new(0.38, 0.4, 0.12), Quat::IDENTITY, if s.family == Family::Leather { leather(s) } else { paint(s.accent(), 0.2) });
            for row in 0..4 {
                for k in 0..5 {
                    let x = (k as f32 - 2.0) * 0.13;
                    let y = 0.62 + row as f32 * 0.14;
                    ball(&mut pen.mb, Vec3::new(x, y, FRONT + 0.03 - x * x * 0.6), 0.025, fine(s));
                }
            }
            badge = if s.orn >= 2 { Some((Vec3::new(0.0, 1.15, FRONT + 0.06), 0.3)) } else { None };
        }
        ScaleCoat => {
            for row in 0..5 {
                for k in 0..6 {
                    let x = (k as f32 - 2.5 + 0.5 * (row % 2) as f32) * 0.12;
                    let y = 1.2 - row as f32 * 0.13;
                    let z = FRONT + 0.02 - x * x * 0.9;
                    let p = if (row + k) % 3 == 0 && s.tier >= 1 { paint(s.accent(), s.metal()) } else { main(s) };
                    leaf(&mut pen.mb, Vec3::new(x, y, z), Vec3::new(0.0, -0.17, 0.03), Vec3::new(x, 0.1, 1.0).normalize(), 0.14, 0.035, p);
                }
            }
            badge = if s.orn >= 3 { Some((Vec3::new(0.0, 1.22, FRONT + 0.08), 0.32)) } else { None };
        }
        Ribs => {
            let bone = paint(hex(0xe0d6b8), 0.1);
            block(&mut pen.mb, Vec3::new(0.0, 0.94, FRONT + 0.03), Vec3::new(0.04, 0.26, 0.03), Quat::IDENTITY, bone);
            for i in 0..4 {
                let y = 1.12 - i as f32 * 0.12;
                for x in [-1.0f32, 1.0] {
                    let path = [Vec3::new(x * 0.04, y, FRONT + 0.04), Vec3::new(x * 0.2, y - 0.03, FRONT + 0.0), Vec3::new(x * 0.34, y - 0.08, FRONT - 0.15), Vec3::new(x * 0.38, y - 0.12, -0.05)];
                    sweep(&mut pen.mb, &path, &[0.03, 0.035, 0.03, 0.02], 0.7, Vec3::Y, 5, bone);
                }
            }
            badge = Some((Vec3::new(0.0, 1.2, FRONT + 0.1), 0.38));
        }
        MailHarness | FurHarness | Harness | Jerkin => {
            let strap = leather(s).darker(0.85);
            if shape == Jerkin {
                for z in [FRONT + 0.04, -0.36] {
                    let path = [Vec3::new(0.3, 1.26, z * 0.9), Vec3::new(0.0, 0.98, z), Vec3::new(-0.34, 0.62, z * 0.95)];
                    sweep(&mut pen.mb, &path, &[0.045], 0.35, Vec3::Z, 5, paint(s.accent(), 0.2));
                }
                tube(&mut pen.mb, Vec3::new(0.0, 1.36, -0.02), Vec3::new(0.0, 1.26, -0.02), 0.33, 0.4, 16, main(s));
                if s.orn >= 1 {
                    for i in 0..4 {
                        let t = 0.2 + i as f32 * 0.2;
                        let p = Vec3::new(0.3 - 0.64 * t, 1.26 - 0.64 * t, FRONT + 0.07);
                        block(&mut pen.mb, p, Vec3::new(0.025, 0.05, 0.02), Quat::from_rotation_z(0.85), fine(s));
                    }
                }
                badge = None;
            } else {
                for x in [-1.0f32, 1.0] {
                    let path = [Vec3::new(x * 0.3, 1.26, 0.2), Vec3::new(x * 0.15, 1.05, FRONT + 0.04), Vec3::new(-x * 0.15, 0.8, FRONT + 0.04), Vec3::new(-x * 0.33, 0.62, 0.22)];
                    sweep(&mut pen.mb, &path, &[0.045], 0.35, Vec3::Z, 5, strap);
                    let back = [Vec3::new(x * 0.3, 1.26, -0.2), Vec3::new(x * 0.15, 1.0, -0.38), Vec3::new(-x * 0.33, 0.62, -0.3)];
                    sweep(&mut pen.mb, &back, &[0.045], 0.35, Vec3::Z, 5, strap);
                }
                badge = Some((Vec3::new(0.0, 0.93, FRONT + 0.08), 0.3));
                if shape == FurHarness {
                    let path: Vec<Vec3> = (0..9)
                        .map(|i| {
                            let a = i as f32 / 8.0 * std::f32::consts::TAU;
                            Vec3::new(a.sin() * 0.36, 1.32, -0.02 + a.cos() * 0.36)
                        })
                        .collect();
                    sweep(&mut pen.mb, &path, &[0.12 * g], 0.8, Vec3::Y, 8, fur(s));
                    for x in [-1.0f32, 1.0] {
                        tube(&mut pen.mb, Vec3::new(x * 0.1, 1.2, FRONT + 0.06), Vec3::new(x * 0.1, 1.08, FRONT + 0.08), 0.025, 0.025, 6, paint(hex(0xe0d6b8), 0.1));
                    }
                }
                if shape == Harness {
                    for x in [-1.0f32, 1.0] {
                        block(&mut pen.mb, Vec3::new(x * 0.22, 0.7, FRONT + 0.06), Vec3::new(0.07, 0.07, 0.04), Quat::IDENTITY, strap);
                    }
                }
                if shape == MailHarness && s.orn >= 2 {
                    tube(&mut pen.mb, Vec3::new(0.0, 1.36, -0.02), Vec3::new(0.0, 1.24, -0.02), 0.33, 0.42, 16, paint(hex(0x8a9098).mix(&s.base(), 0.3), 0.8));
                }
            }
        }
        Lamellar => {
            for row in 0..3 {
                for k in 0..5 {
                    let x = (k as f32 - 2.0) * 0.15;
                    let y = 1.18 - row as f32 * 0.2;
                    let z = FRONT + 0.03 - x * x * 0.8;
                    leaf(&mut pen.mb, Vec3::new(x, y, z), Vec3::new(0.0, -0.24, 0.04), Vec3::new(x, 0.0, 1.0).normalize(), 0.17, 0.04, if row % 2 == 0 { leather(s) } else { main(s) });
                }
            }
            badge = if s.orn >= 2 { Some((Vec3::new(0.0, 1.22, FRONT + 0.08), 0.3)) } else { None };
        }
        Robe | Vestments | Sash | Surcoat => {
            tube(&mut pen.mb, Vec3::new(0.0, 1.27, -0.02), Vec3::new(0.0, 1.27 + 0.12 + 0.03 * s.orn as f32, -0.04), 0.4, 0.34 + 0.02 * s.orn as f32, 18, main(s));
            hoop(&mut pen.mb, Vec3::new(0.0, 1.39 + 0.03 * s.orn as f32, -0.04), Vec3::Y, 0.35 + 0.02 * s.orn as f32, 0.025, trim(s));
            match shape {
                Robe => {
                    block(&mut pen.mb, Vec3::new(0.0, 0.85, FRONT + 0.03), Vec3::new(0.07, 0.4, 0.02), Quat::IDENTITY, trim(s));
                    badge = Some((Vec3::new(0.0, 1.16, FRONT + 0.08), 0.3));
                }
                Vestments => {
                    for x in [-1.0f32, 1.0] {
                        sheet(&mut pen.mb, Vec3::new(x * 0.13 - 0.06, 1.28, FRONT + 0.03), Vec3::new(x * 0.13 + 0.06, 1.28, FRONT + 0.03), -Vec3::Y, Vec3::Z, 0.98, 0.5, 0.06, 0.0, 0.02, trim(s).darker(0.8), trim(s));
                        if s.orn >= 2 {
                            block(&mut pen.mb, Vec3::new(x * 0.13, 0.42, FRONT + 0.11), Vec3::new(0.05, 0.05, 0.015), Quat::IDENTITY, fine(s));
                        }
                    }
                    badge = if s.orn >= 2 { Some((Vec3::new(0.0, 1.12, FRONT + 0.08), 0.26)) } else { None };
                }
                Surcoat => {
                    let coat = paint(s.accent(), 0.1);
                    let front = sheet(
                        &mut pen.mb,
                        Vec3::new(-0.24, 1.24, FRONT + 0.03),
                        Vec3::new(0.24, 1.24, FRONT + 0.03),
                        -Vec3::Y,
                        Vec3::Z,
                        1.02,
                        0.25,
                        0.12,
                        0.0,
                        0.02,
                        coat.darker(0.75),
                        coat,
                    );
                    let rear =
                        sheet(&mut pen.mb, Vec3::new(0.26, 1.24, -0.38), Vec3::new(-0.26, 1.24, -0.38), -Vec3::Y, -Vec3::Z, 1.05, 0.3, 0.14, 0.0, 0.02, coat.darker(0.75), coat);
                    border(&mut pen, &front, Vec3::Z, trim(s));
                    border(&mut pen, &rear, -Vec3::Z, trim(s));
                    hoop_scaled(&mut pen.mb, Vec3::new(0.0, 0.62, 0.0), Vec3::Y, 0.42, 0.04, Vec3::new(1.0, 1.0, 1.05), trim(s));
                    badge = Some((Vec3::new(0.0, 0.95, FRONT + 0.1), 0.34));
                }
                _ => {
                    let path = [Vec3::new(0.32, 1.28, 0.1), Vec3::new(0.1, 1.05, FRONT + 0.05), Vec3::new(-0.15, 0.8, FRONT + 0.05), Vec3::new(-0.36, 0.58, 0.18)];
                    sweep(&mut pen.mb, &path, &[0.08], 0.3, Vec3::Z, 6, paint(s.accent(), 0.1));
                    let back = [Vec3::new(0.32, 1.28, -0.1), Vec3::new(0.0, 0.95, -0.4), Vec3::new(-0.36, 0.58, -0.28)];
                    sweep(&mut pen.mb, &back, &[0.08], 0.3, Vec3::Z, 6, paint(s.accent(), 0.1));
                    badge = Some((Vec3::new(0.18, 1.12, FRONT + 0.08), 0.24));
                }
            }
            // (runes glowing round the finest robes)
            if s.tier >= 3 {
                for i in 0..7 {
                    let a = (i as f32 - 3.0) * 0.32;
                    block(&mut pen.glow, Vec3::new(a.sin() * 0.39, 0.5, -0.02 + a.cos() * 0.39), Vec3::new(0.025, 0.04, 0.01), Quat::from_rotation_y(a), lit(s.light()));
                }
            }
        }
    }
    if let Some((at, k)) = badge {
        if orn || s.orn >= 2 || (shape == Breastplate && s.tier >= 1) {
            emblem(&mut pen.mb, &mut pen.glow, s, at, Vec3::new(0.0, 0.15, 1.0), k * g);
        }
    }
    m.take("chest", pen);
}

// ================================================================ the back

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Back {
    None,
    /// the figure's own cape
    Cape,
    /// a long cape with a trim and the emblem
    Long,
    /// a cape cut into tatters
    Tattered,
    /// a short cape of fur
    FurCape,
    /// wings
    Wings,
    /// a quiver of arrows
    Quiver,
}

/// What hangs at the back, from the piece on the body (and the weapon: an archer's quiver).
pub fn back_shape(s: &Style, archer: bool) -> Back {
    use Back::*;
    if archer && s.tier < 3 {
        return Quiver;
    }
    if s.tier == 0 && s.orn == 0 {
        return None;
    }
    if s.tier >= 4 || (s.set > 0 && s.tier >= 3 && matches!(s.motif, Motif::Sun | Motif::Dragon | Motif::Ice)) || (s.orn >= 5 && s.set == 0) {
        return Wings;
    }
    match s.motif {
        Motif::Veil | Motif::Bone | Motif::Chitin if s.tier >= 2 => return Tattered,
        Motif::Fur | Motif::Tusk if s.tier >= 1 => return FurCape,
        _ => {}
    }
    if s.orn >= 3 {
        Long
    } else if s.tier >= 1 {
        Cape
    } else {
        None
    }
}

/// A cape hung from the shoulders, of matte cloth: its top wrapped about the shoulders and gathered there under a
/// rolled collar with a clasp at each end, falling and widening (`flare`) `len` down, standing off the back and the
/// seat as the body is round; in folds that deepen toward its hem, the hem longer in the middle, or cut into points
/// (`tatter`).
fn cape(pen: &mut Pen, s: &Style, len: f32, flare: f32, tatter: f32, outer: Paint, inner: Paint) {
    let (cols, rows) = (10usize, 4usize);
    let folds = 2.5;
    let at = |u: f32, v: f32| -> Vec3 {
        let x = u * 2.0 - 1.0;
        let half = 0.31 * (1.0 + flare * v);
        // (forward over the shoulders at its top corners)
        let wrap = 0.24 * x * x * (1.0 - v).powi(3);
        // (off the back, most at the seat; a little more in the middle)
        let off = 0.15 * (v * std::f32::consts::FRAC_PI_2).sin() + 0.05 * (1.0 - x * x) * v.min(0.5) * 2.0;
        // (the folds, outward only, so that none goes into the body; none at the collar)
        let fold = (0.012 + 0.05 * v) * (0.5 + 0.5 * (x * folds * std::f32::consts::PI).cos());
        let i = (u * cols as f32).round() as usize;
        let teeth = if v > 0.99 && i % 2 == 1 { tatter * len / rows as f32 } else { 0.0 };
        let hem = v * v * 0.07 * (1.0 - x * x);
        Vec3::new(-x * half, 1.3 - len * v - hem + teeth, -0.37 + wrap - off - fold)
    };
    drape(&mut pen.mb, cols, rows, at, 0.025, -Vec3::Z, inner, outer);
    // the collar rolled along its top, and its clasps
    let collar: Vec<Vec3> = (0..=6).map(|k| at(k as f32 / 6.0, 0.0) + Vec3::new(0.0, 0.015, 0.0)).collect();
    sweep(&mut pen.mb, &collar, &[0.045], 0.8, Vec3::Y, 5, trim(s));
    for u in [0.0f32, 1.0] {
        let c = at(u, 0.0) + Vec3::new(0.0, 0.0, 0.02);
        ball(&mut pen.mb, c, 0.065, fine(s));
        if s.tier >= 2 {
            gem(&mut pen.glow, c + Vec3::new(0.0, 0.02, 0.05), 0.035, s.light());
        }
    }
}

/// The cape (or what is worn on the back), painted: the figures' own capes, smooth, glossy and all of a piece, are
/// never worn.
pub fn back(m: &mut Maker, s: &Style, shape: Back) {
    use Back::*;
    let mut pen = Pen::default();
    let g = s.grow();
    let cloth = paint(s.accent(), 0.05);
    let inner = paint(s.base() * 0.7, 0.05);
    match shape {
        None => return,
        Cape | Long | Tattered => {
            let (len, flare) = match shape {
                Cape => (0.86, 0.3),
                Long => (1.08, 0.45),
                _ => (1.0, 0.4),
            };
            cape(&mut pen, s, len, flare, if shape == Tattered { 1.3 } else { 0.0 }, cloth, inner);
            if shape == Long {
                emblem(&mut pen.mb, &mut pen.glow, s, Vec3::new(0.0, 0.8, -0.64), -Vec3::Z, 0.4);
            }
        }
        FurCape => {
            sheet(&mut pen.mb, Vec3::new(0.36, 1.28, -0.4), Vec3::new(-0.36, 1.28, -0.4), -Vec3::Y, -Vec3::Z, 0.62, 0.3, 0.12, 0.8, 0.04, fur(s).darker(0.8), fur(s));
            let path: Vec<Vec3> = (0..7).map(|i| Vec3::new(0.38 - i as f32 * 0.127, 1.3, -0.36 - 0.05 * (1.0 - ((i as f32 - 3.0) / 3.0).powi(2)))).collect();
            sweep(&mut pen.mb, &path, &[0.1], 1.0, Vec3::Y, 7, fur(s));
        }
        Wings => {
            // (a spar rising from the shoulder blades up and out, its feathers fanned down and out from it, the longest
            // in the middle; light, and their tips shining on the finest)
            let p = match s.motif {
                Motif::Dragon => paint(s.accent(), 0.6),
                Motif::Ice => paint(hex(0xd8f0ff), 0.9),
                Motif::Veil | Motif::Bone | Motif::Chitin => paint(s.accent().mix(&hex(0xc8c8d8), 0.4), 0.5),
                _ => paint(gold().mix(&hex(0xfff4d8), 0.35), 0.9),
            };
            for x in [-1.0f32, 1.0] {
                let root = Vec3::new(x * 0.16, 1.12, -0.42);
                let spar = [root, root + Vec3::new(x * 0.28, 0.34, -0.1) * g, root + Vec3::new(x * 0.62, 0.62, -0.14) * g, root + Vec3::new(x * 0.9, 0.7, -0.16) * g];
                sweep(&mut pen.mb, &spar, &[0.05, 0.045, 0.035, 0.015], 1.0, Vec3::Z, 6, p);
                for i in 0..7 {
                    let t = i as f32 / 6.0;
                    let at = root + Vec3::new(x * 0.9 * t, 0.7 * (1.0 - (1.0 - t).powi(2)), -0.14 * t - 0.02) * g;
                    let len = (0.32 + 0.38 * t) * g;
                    let d = Vec3::new(x * (0.25 + 0.55 * t), -1.0 + 0.45 * t, -0.08).normalize() * len;
                    leaf(&mut pen.mb, at, d, Vec3::new(0.0, 0.0, 1.0), 0.19 * g, 0.03, p.darker(0.92 + 0.08 * (i % 2) as f32));
                    if s.tier >= 4 && i % 2 == 0 {
                        gem(&mut pen.glow, at + d * 0.95, 0.03, s.light());
                    }
                }
            }
        }
        Quiver => {
            let at = Vec3::new(-0.12, 0.92, -0.46);
            let along = Vec3::new(-0.35, 1.0, -0.1).normalize();
            tube(&mut pen.mb, at - along * 0.32, at + along * 0.3, 0.12, 0.14, 10, leather(s));
            hoop(&mut pen.mb, at + along * 0.3, along, 0.14, 0.025, trim(s));
            for (i, off) in [Vec3::new(0.05, 0.0, 0.0), Vec3::new(-0.05, 0.0, 0.04), Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.02, 0.0, 0.06)].iter().enumerate() {
                let base = at + along * 0.3 + *off;
                tube(&mut pen.mb, base, base + along * 0.22, 0.012, 0.012, 4, paint(hex(0x8a6a44), 0.0));
                leaf(&mut pen.mb, base + along * 0.16, along * 0.14, Vec3::new(1.0, 0.0, 0.3 * i as f32).normalize(), 0.06, 0.01, paint(if i % 2 == 0 { s.accent() } else { hex(0xe8e0d0) }, 0.0));
            }
            let strap = [Vec3::new(0.3, 1.26, 0.25), Vec3::new(0.0, 0.98, FRONT + 0.05), Vec3::new(-0.3, 0.66, 0.3)];
            sweep(&mut pen.mb, &strap, &[0.035], 0.35, Vec3::Z, 5, leather(s).darker(0.8));
        }
    }
    m.take("chest", pen);
}

// ================================================================ the hands

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hands {
    /// a flared cuff and a plate over the hand
    Gauntlet,
    /// a gauntlet with spikes on its cuff
    SpikedGauntlet,
    /// bracers of overlapping lames
    Layered,
    /// gauntlets with claws
    Claws,
    /// mail with a cuff of fur
    MailGlove,
    /// wrappings
    Wraps,
    /// laced bracers
    Bracers,
    /// a guard on the bow arm
    ArcherGuard,
    /// wide bell sleeves
    Bell,
    /// cuffs with rings of light about them
    RuneCuffs,
}

pub fn hand_shape(s: &Style) -> Hands {
    use Hands::*;
    let opts: &[(Hands, u8, u8)] = match s.family {
        Family::Plate => &[(Gauntlet, 0, 2), (Layered, 1, 4), (SpikedGauntlet, 2, 4), (Claws, 3, 4)],
        Family::Mail => &[(MailGlove, 0, 4), (Wraps, 0, 2), (SpikedGauntlet, 2, 4), (Claws, 3, 4)],
        Family::Leather => &[(Bracers, 0, 4), (Wraps, 0, 2), (ArcherGuard, 1, 4), (Claws, 3, 4)],
        Family::Cloth => &[(Bell, 0, 4), (Wraps, 0, 1), (RuneCuffs, 2, 4), (Bell, 3, 4)],
    };
    let fit: Vec<Hands> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    if fit.is_empty() {
        return opts[0].0;
    }
    fit[s.choose(fit.len(), 4)]
}

pub fn hands(m: &mut Maker, s: &Style, shape: Hands) {
    use Hands::*;
    let g = s.grow();
    let orn = ornamented(s);
    for (x, bone) in [(1.0f32, "lowerarm.l"), (-1.0, "lowerarm.r")] {
        let mut pen = Pen::default();
        // (along the forearm, from the elbow out to the wrist and the hand: x from 0.46 to 0.8)
        let at = |t: f32| Vec3::new(x * t, 1.11, 0.0);
        let along = Vec3::X * x;
        match shape {
            Gauntlet | SpikedGauntlet | Claws => {
                tube(&mut pen.mb, at(0.5), at(0.72), 0.19 * g, 0.15, 14, main(s));
                hoop(&mut pen.mb, at(0.51), along, 0.19 * g, 0.03, trim(s));
                egg(&mut pen.mb, at(0.8) + Vec3::Y * 0.04, Vec3::new(0.1, 0.07, 0.13), Quat::IDENTITY, main(s));
                if shape == SpikedGauntlet {
                    for (a, len) in [(0.6f32, 0.16f32), (1.57, 0.2), (2.5, 0.16)] {
                        let d = Vec3::new(0.0, a.sin(), a.cos());
                        spike(&mut pen.mb, at(0.56) + d * 0.17, at(0.5) + d * (0.17 + len * g), 0.04, fine(s));
                    }
                }
                if shape == Claws {
                    for k in 0..3 {
                        let z = (k as f32 - 1.0) * 0.07;
                        horn(&mut pen.mb, at(0.86) + Vec3::new(0.0, 0.0, z), along + Vec3::new(0.0, -0.1, z), Vec3::new(0.0, -0.4, 0.0), 0.22 * g, 0.025, fine(s));
                    }
                }
                if s.orn >= 2 {
                    hoop(&mut pen.mb, at(0.66), along, 0.16, 0.022, trim(s));
                }
            }
            Layered => {
                for i in 0..3 {
                    let t = 0.5 + 0.08 * i as f32;
                    tube(&mut pen.mb, at(t), at(t + 0.1), 0.18 - 0.012 * i as f32 * g, 0.16 - 0.01 * i as f32, 14, if i == 1 && s.tier >= 1 { trim(s) } else { main(s) });
                }
                egg(&mut pen.mb, at(0.8) + Vec3::Y * 0.04, Vec3::new(0.1, 0.07, 0.13), Quat::IDENTITY, main(s));
            }
            MailGlove => {
                tube(&mut pen.mb, at(0.5), at(0.74), 0.16, 0.15, 12, paint(hex(0x8a9098).mix(&s.base(), 0.3), 0.8));
                let path: Vec<Vec3> = (0..9).map(|i| at(0.5) + Vec3::new(0.0, (i as f32 / 8.0 * std::f32::consts::TAU).cos() * 0.17, (i as f32 / 8.0 * std::f32::consts::TAU).sin() * 0.17)).collect();
                sweep(&mut pen.mb, &path, &[0.06 * g], 1.0, Vec3::X, 6, fur(s));
            }
            Wraps => {
                for i in 0..4 {
                    let t = 0.52 + 0.06 * i as f32;
                    hoop_scaled(&mut pen.mb, at(t), Vec3::new(x, 0.15 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.1), 0.145, 0.025, Vec3::ONE, if i % 2 == 0 { main(s) } else { leather(s) });
                }
            }
            Bracers | ArcherGuard => {
                tube(&mut pen.mb, at(0.52), at(0.72), 0.16, 0.15, 12, leather(s));
                for t in [0.56f32, 0.68] {
                    hoop(&mut pen.mb, at(t), along, 0.16, 0.016, trim(s));
                }
                if shape == ArcherGuard && x > 0.0 {
                    block(&mut pen.mb, at(0.62) + Vec3::new(0.0, 0.0, 0.15), Vec3::new(0.14, 0.11, 0.03) * g, Quat::IDENTITY, main(s));
                    if s.orn >= 2 {
                        emblem(&mut pen.mb, &mut pen.glow, s, at(0.62) + Vec3::new(0.0, 0.0, 0.19), Vec3::Z, 0.2);
                    }
                }
            }
            Bell => {
                tube(&mut pen.mb, at(0.5), at(0.74), 0.16, 0.26 * g, 16, main(s));
                hoop(&mut pen.mb, at(0.74), along, 0.26 * g, 0.03, trim(s));
                if s.orn >= 3 {
                    hoop(&mut pen.mb, at(0.66), along, 0.22 * g, 0.018, fine(s));
                }
            }
            RuneCuffs => {
                tube(&mut pen.mb, at(0.52), at(0.72), 0.16, 0.17, 12, main(s));
                hoop(&mut pen.mb, at(0.72), along, 0.17, 0.025, trim(s));
                hoop(&mut pen.glow, at(0.62), along + Vec3::new(0.0, 0.3, 0.0), 0.24 * g, 0.012, lit(s.light()));
                for k in 0..3 {
                    let a = k as f32 / 3.0 * std::f32::consts::TAU;
                    block(&mut pen.glow, at(0.62) + Vec3::new(0.0, a.cos(), a.sin()) * 0.24 * g, Vec3::new(0.02, 0.035, 0.012), Quat::IDENTITY, lit(s.light()));
                }
            }
        }
        if orn && !matches!(shape, RuneCuffs | Bell) {
            deco_spike(&mut pen.mb, &mut pen.glow, s, at(0.58) + Vec3::Y * 0.15, Vec3::new(x * -0.2, 1.0, 0.0), 0.2 * g);
        }
        if s.tier >= 2 && matches!(shape, Gauntlet | Layered | SpikedGauntlet | Claws | Bracers) {
            gem(&mut pen.glow, at(0.62) + Vec3::new(0.0, 0.17, 0.05), 0.035, s.light());
        }
        m.take_plain(bone, pen);
    }
}

// ================================================================ the legs

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Legs {
    /// plates over the thighs
    Tassets,
    /// a skirt of plates
    Faulds,
    /// a skirt of mail
    MailSkirt,
    /// flaps before and behind
    Loincloth,
    /// a kilt of fur
    FurKilt,
    /// pouches on the belt
    Pouches,
    /// a long robe to the ankles
    RobeSkirt,
    /// a sash knotted at the side
    Sash,
    /// an embroidered panel before
    Panel,
}

pub fn leg_shape(s: &Style) -> Legs {
    use Legs::*;
    let opts: &[(Legs, u8, u8)] = match s.family {
        Family::Plate => &[(Tassets, 0, 4), (Faulds, 1, 4), (Loincloth, 2, 4)],
        Family::Mail => &[(MailSkirt, 0, 4), (Loincloth, 0, 4), (FurKilt, 1, 4)],
        Family::Leather => &[(Pouches, 0, 4), (Loincloth, 1, 4), (Sash, 0, 3), (FurKilt, 3, 4)],
        Family::Cloth => &[(Panel, 0, 1), (RobeSkirt, 0, 4), (Sash, 1, 4), (RobeSkirt, 3, 4)],
    };
    if s.motif == Motif::Fur && s.set > 0 && s.family != Family::Cloth {
        return FurKilt;
    }
    let fit: Vec<Legs> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    if fit.is_empty() {
        return opts[0].0;
    }
    fit[s.choose(fit.len(), 5)]
}

pub fn legs(m: &mut Maker, s: &Style, shape: Legs) {
    use Legs::*;
    let mut pen = Pen::default();
    let g = s.grow();
    let orn = ornamented(s);
    let belt_y = 0.52;
    // the belt and its buckle
    hoop_scaled(&mut pen.mb, Vec3::new(0.0, belt_y, 0.0), Vec3::Y, 0.42, 0.045, Vec3::new(1.0, 1.0, 0.95), leather(s).darker(0.8));
    if orn {
        emblem(&mut pen.mb, &mut pen.glow, s, Vec3::new(0.0, belt_y, 0.43), Vec3::Z, 0.24);
    } else {
        block(&mut pen.mb, Vec3::new(0.0, belt_y, 0.42), Vec3::new(0.06, 0.05, 0.02), Quat::IDENTITY, fine(s));
    }
    match shape {
        Tassets => {
            let n = 1 + (s.orn >= 2) as usize + (s.orn >= 4) as usize;
            for x in [-1.0f32, 1.0] {
                for i in 0..n {
                    let f = i as f32;
                    let p = if i % 2 == 1 && s.tier >= 1 { trim(s) } else { main(s) };
                    shell(&mut pen.mb, Vec3::new(x * 0.2, 0.42 - 0.08 * f, 0.26 + 0.02 * f), Vec3::new(0.17, 0.15, 0.08) * g, Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(x * 0.1), |c| c.z > -0.2, 2, p);
                }
                if s.orn >= 1 {
                    ball(&mut pen.mb, Vec3::new(x * 0.2, 0.5, 0.36), 0.03, fine(s));
                }
            }
        }
        Faulds | MailSkirt => {
            let p = if shape == MailSkirt { paint(hex(0x8a9098).mix(&s.base(), 0.3), 0.8) } else { main(s) };
            tube(&mut pen.mb, Vec3::new(0.0, belt_y - 0.02, 0.0), Vec3::new(0.0, 0.28, 0.0), 0.42, 0.52 * g, 18, p);
            hoop(&mut pen.mb, Vec3::new(0.0, 0.29, 0.0), Vec3::Y, 0.52 * g, 0.025, trim(s));
            if shape == Faulds {
                hoop(&mut pen.mb, Vec3::new(0.0, 0.4, 0.0), Vec3::Y, 0.47 * g, 0.022, trim(s));
                // (the plates' edges, down the skirt)
                for i in 0..8 {
                    let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
                    let top = Vec3::new(a.sin() * 0.43, belt_y - 0.04, a.cos() * 0.43);
                    let bot = Vec3::new(a.sin() * 0.53 * g, 0.29, a.cos() * 0.53 * g);
                    tube(&mut pen.mb, top, bot, 0.015, 0.015, 4, main(s).darker(0.8));
                }
            }
        }
        Loincloth | FurKilt => {
            if shape == FurKilt {
                for i in 0..10 {
                    let a = i as f32 / 10.0 * std::f32::consts::TAU;
                    leaf(
                        &mut pen.mb,
                        Vec3::new(a.sin() * 0.42, belt_y - 0.02, a.cos() * 0.4),
                        Vec3::new(a.sin() * 0.08, -0.26, a.cos() * 0.08) * g,
                        Vec3::new(a.sin(), 0.0, a.cos()),
                        0.24,
                        0.06,
                        fur(s).darker(0.9 + 0.05 * (i % 2) as f32),
                    );
                }
            }
            let cloth = paint(if shape == FurKilt { s.accent() } else { s.base() }, 0.05);
            let front = sheet(
                &mut pen.mb,
                Vec3::new(-0.15, belt_y - 0.03, 0.43),
                Vec3::new(0.15, belt_y - 0.03, 0.43),
                -Vec3::Y,
                Vec3::Z,
                0.38 * g,
                0.2,
                0.1,
                if s.motif == Motif::Veil || s.motif == Motif::Tusk { 1.0 } else { 0.0 },
                0.02,
                cloth.darker(0.8),
                cloth,
            );
            let rear = sheet(
                &mut pen.mb,
                Vec3::new(0.17, belt_y - 0.03, -0.4),
                Vec3::new(-0.17, belt_y - 0.03, -0.4),
                -Vec3::Y,
                -Vec3::Z,
                0.4 * g,
                0.2,
                0.1,
                0.0,
                0.02,
                cloth.darker(0.8),
                cloth,
            );
            // (a border of the trim along the hems of the finer ones, not on a tattered one)
            if s.orn >= 1 {
                if !(s.motif == Motif::Veil || s.motif == Motif::Tusk) {
                    border(&mut pen, &front, Vec3::Z, trim(s));
                }
                border(&mut pen, &rear, -Vec3::Z, trim(s));
            }
        }
        Pouches => {
            for (x, z, w) in [(0.36f32, 0.2f32, 0.08f32), (-0.38, 0.12, 0.07), (0.22, -0.36, 0.06)] {
                block(&mut pen.mb, Vec3::new(x, belt_y - 0.09, z), Vec3::new(w, 0.08, 0.05), Quat::from_rotation_y(x.atan2(z)), leather(s));
                block(&mut pen.mb, Vec3::new(x, belt_y - 0.03, z) + Vec3::new(x, 0.0, z).normalize() * 0.01, Vec3::new(w + 0.005, 0.03, 0.052), Quat::from_rotation_y(x.atan2(z)), main(s));
            }
            if s.orn >= 2 {
                // a knife in its sheath at the back
                tube(&mut pen.mb, Vec3::new(-0.2, belt_y, -0.42), Vec3::new(-0.3, belt_y - 0.3, -0.42), 0.04, 0.025, 6, leather(s).darker(0.8));
                tube(&mut pen.mb, Vec3::new(-0.2, belt_y, -0.42), Vec3::new(-0.16, belt_y + 0.12, -0.42), 0.025, 0.025, 6, fine(s));
            }
        }
        RobeSkirt => {
            mantle(&mut pen.mb, s, belt_y, 0.42, 0.1, 0.58 * g, 8.0, 0.0);
            if s.orn >= 2 {
                block(&mut pen.mb, Vec3::new(0.0, 0.3, 0.5 * g), Vec3::new(0.07, 0.2, 0.015), Quat::from_rotation_x(-0.32), trim(s));
                hoop(&mut pen.mb, Vec3::new(0.0, 0.18, 0.0), Vec3::Y, 0.56 * g, 0.018, fine(s));
            }
        }
        Sash => {
            hoop_scaled(&mut pen.mb, Vec3::new(0.0, belt_y - 0.05, 0.0), Vec3::new(0.15, 1.0, 0.0), 0.43, 0.06, Vec3::new(1.0, 1.0, 0.95), paint(s.accent(), 0.1));
            ball(&mut pen.mb, Vec3::new(0.38, belt_y - 0.08, 0.18), 0.08, paint(s.accent(), 0.1));
            for dz in [-0.04f32, 0.06] {
                leaf(&mut pen.mb, Vec3::new(0.4, belt_y - 0.1, 0.18 + dz), Vec3::new(0.06, -0.38 * g, dz), Vec3::X, 0.12, 0.02, paint(s.accent(), 0.1));
            }
        }
        Panel => {
            block(&mut pen.mb, Vec3::new(0.0, 0.42, 0.38), Vec3::new(0.15, 0.11, 0.015), Quat::from_rotation_x(-0.12), main(s));
            block(&mut pen.mb, Vec3::new(0.0, 0.33, 0.4), Vec3::new(0.15, 0.015, 0.018), Quat::from_rotation_x(-0.12), trim(s));
        }
    }
    m.take_plain("hips", pen);
}

// ================================================================ the feet

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feet {
    /// greaves with a knee cop and toe caps
    Greaves,
    /// pointed and layered toes
    Sabatons,
    /// greaves with a spike at the knee
    SpikedGreaves,
    /// boots with a cuff of fur
    FurBoots,
    /// boots with a turned-down cuff
    Boots,
    /// tall boots with straps
    TallBoots,
    /// wrappings
    Wraps,
    /// sandal straps
    Sandals,
    /// slippers with curling toes
    Slippers,
}

pub fn foot_shape(s: &Style) -> Feet {
    use Feet::*;
    let opts: &[(Feet, u8, u8)] = match s.family {
        Family::Plate => &[(Greaves, 0, 4), (Sabatons, 1, 4), (SpikedGreaves, 2, 4)],
        Family::Mail => &[(FurBoots, 0, 4), (Wraps, 0, 2), (Greaves, 1, 4), (SpikedGreaves, 3, 4)],
        Family::Leather => &[(Boots, 0, 4), (Wraps, 0, 1), (TallBoots, 1, 4), (FurBoots, 2, 4)],
        Family::Cloth => &[(Sandals, 0, 2), (Slippers, 0, 4), (Wraps, 1, 3), (Slippers, 3, 4)],
    };
    if s.motif == Motif::Fur && s.set > 0 && s.family != Family::Cloth {
        return FurBoots;
    }
    let fit: Vec<Feet> = opts.iter().filter(|o| o.1 <= s.band && s.band <= o.2).map(|o| o.0).collect();
    if fit.is_empty() {
        return opts[0].0;
    }
    fit[s.choose(fit.len(), 6)]
}

pub fn feet(m: &mut Maker, s: &Style, shape: Feet) {
    use Feet::*;
    let g = s.grow();
    let orn = ornamented(s);
    for (x, shin, foot) in [(1.0f32, "lowerleg.l", "foot.l"), (-1.0, "lowerleg.r", "foot.r")] {
        let mut pen = Pen::default();
        let mut toe = Pen::default();
        let cx = x * 0.171;
        let leg = |y: f32| Vec3::new(cx, y, 0.01);
        match shape {
            Greaves | SpikedGreaves | Sabatons => {
                tube(&mut pen.mb, leg(0.1), leg(0.31), 0.15, 0.155, 12, main(s));
                hoop(&mut pen.mb, leg(0.3), Vec3::Y, 0.158, 0.028, trim(s));
                egg(&mut pen.mb, leg(0.31) + Vec3::Z * 0.12, Vec3::new(0.1, 0.09, 0.07) * g, Quat::IDENTITY, main(s));
                if s.orn >= 2 {
                    block(&mut pen.mb, leg(0.2) + Vec3::Z * 0.15, Vec3::new(0.02, 0.09, 0.015), Quat::IDENTITY, fine(s));
                }
                if shape == SpikedGreaves {
                    spike(&mut pen.mb, leg(0.31) + Vec3::Z * 0.16, leg(0.36) + Vec3::Z * (0.34 * g), 0.04, fine(s));
                }
                if shape == Sabatons {
                    for i in 0..3 {
                        let f = i as f32;
                        egg(&mut toe.mb, Vec3::new(cx, 0.08 - 0.012 * f, 0.1 + 0.07 * f), Vec3::new(0.12 - 0.02 * f, 0.065, 0.09), Quat::IDENTITY, if i == 1 { trim(s) } else { main(s) });
                    }
                    spike(&mut toe.mb, Vec3::new(cx, 0.07, 0.26), Vec3::new(cx, 0.06, 0.38), 0.04, main(s));
                } else {
                    egg(&mut toe.mb, Vec3::new(cx, 0.07, 0.12), Vec3::new(0.125, 0.07, 0.17), Quat::IDENTITY, main(s).darker(0.85));
                }
            }
            FurBoots => {
                tube(&mut pen.mb, leg(0.08), leg(0.28), 0.15, 0.155, 12, leather(s));
                let path: Vec<Vec3> = (0..9).map(|i| leg(0.29) + Vec3::new((i as f32 / 8.0 * std::f32::consts::TAU).cos() * 0.16, 0.0, (i as f32 / 8.0 * std::f32::consts::TAU).sin() * 0.16)).collect();
                sweep(&mut pen.mb, &path, &[0.065 * g], 1.0, Vec3::Y, 6, fur(s));
                egg(&mut toe.mb, Vec3::new(cx, 0.07, 0.12), Vec3::new(0.13, 0.08, 0.17), Quat::IDENTITY, leather(s));
            }
            Boots | TallBoots => {
                let topy = if shape == TallBoots { 0.36 } else { 0.27 };
                tube(&mut pen.mb, leg(0.06), leg(topy), 0.148, 0.155, 12, leather(s));
                tube(&mut pen.mb, leg(topy - 0.02), leg(topy + 0.06), 0.16, 0.19 * g, 12, paint(s.trim(), 0.2));
                if shape == TallBoots {
                    for y in [0.14f32, 0.24] {
                        hoop(&mut pen.mb, leg(y), Vec3::Y, 0.155, 0.018, leather(s).darker(0.7));
                        ball(&mut pen.mb, leg(y) + Vec3::new(x * 0.155, 0.0, 0.0), 0.022, fine(s));
                    }
                }
                egg(&mut toe.mb, Vec3::new(cx, 0.07, 0.12), Vec3::new(0.125, 0.075, 0.17), Quat::IDENTITY, leather(s));
            }
            Wraps => {
                for i in 0..4 {
                    hoop_scaled(&mut pen.mb, leg(0.1 + 0.05 * i as f32), Vec3::new(0.0, 1.0, 0.2 * if i % 2 == 0 { 1.0 } else { -1.0 }), 0.15, 0.022, Vec3::ONE, if i % 2 == 0 { main(s) } else { leather(s) });
                }
            }
            Sandals => {
                for y in [0.04f32, 0.12] {
                    hoop(&mut pen.mb, leg(y), Vec3::Y, 0.14, 0.016, paint(s.trim(), 0.2));
                }
            }
            Slippers => {
                hoop(&mut pen.mb, leg(0.1), Vec3::Y, 0.15, 0.03, trim(s));
                egg(&mut toe.mb, Vec3::new(cx, 0.07, 0.12), Vec3::new(0.13, 0.075, 0.18), Quat::IDENTITY, main(s));
                horn(&mut toe.mb, Vec3::new(cx, 0.07, 0.26), Vec3::new(0.0, 0.2, 1.0), Vec3::new(0.0, 0.8, -0.3), 0.18 * g, 0.05, main(s));
            }
        }
        if orn && matches!(shape, Greaves | SpikedGreaves | Sabatons | FurBoots | TallBoots) {
            deco_spike(&mut pen.mb, &mut pen.glow, s, leg(0.24) + Vec3::new(x * 0.15, 0.0, 0.0), Vec3::new(x, 0.4, 0.0), 0.16 * g);
        }
        m.take_plain(shin, pen);
        m.take_plain(foot, toe);
    }
}
