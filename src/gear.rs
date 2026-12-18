//! What the hero wears, seen on them. Every piece of gear is read from its name, which always says what it is made of,
//! what it is and whose it is ("Schattengewirkte Schulterplatten des Sturms"): what it is gives its kind of armour and
//! its shape (a helm, a pointed hat, a circlet, a hood; plates, pads or leather on the shoulders; plate, robe or a
//! jerkin on the body), what it is made of gives its colour and finish (shadow-woven is violet-black, ember-born
//! charred and glowing, star-forged midnight blue and silver, moss-grown green, ancient bronze), and whose it is gives
//! the colour of its trim (the storm's blue, the tiger's orange, the flame's red). The level it was found at gives its
//! silhouette, from plain and practical to big and ornate; the rarer it is, the more it has: a trim, gems that glow,
//! the ornaments of its motif, runes, wings. A piece of a dungeon's set (`Item::look`) takes the set's motif and
//! colours, so that a whole set reads as one outfit. See `style` for how a piece is read, `armour` and `arms` for the
//! shapes, `deco` for the motifs' ornaments.
//!
//! The figures (KayKit's adventurers) come with their weapons, shields and hats: early and plain pieces are those,
//! shown and dyed to match (their capes, smooth and glossy, are never worn: every cape is painted, in folds).
//! Everything else is painted pieces fixed to the bones, so they move with the hero (all the pieces on one bone made
//! into one mesh, the glowing ones into another). Under a helm, a hood or a hat the hair is tucked in.

mod armour;
mod arms;
mod deco;
mod forms;
pub mod style;

use crate::data::items::{Item, Slot};
use crate::data::{CharModel, Class, Rarity, School};
use crate::save::Character;
use crate::world::meshgen::{ico, MeshBuf};
use bevy::prelude::*;
use std::sync::Arc;

/// What a piece of gear is made of, and how fine it is.
#[derive(Clone, Copy, Debug)]
pub struct Finish {
    /// its main colour
    pub base: LinearRgba,
    /// the colour of its trim
    pub accent: LinearRgba,
    /// 0 cloth or leather .. 1 polished metal (lighter, cooler highlights)
    pub metal: f32,
    /// 0 poor/common, 1 uncommon, 2 rare, 3 epic, 4 legendary
    pub tier: u8,
    /// the light in its gems (and the magic in a fine weapon)
    pub glow: LinearRgba,
    /// what drifts off a fine weapon
    pub school: Option<School>,
}

fn hex(c: u32) -> LinearRgba {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear()
}

/// Read a piece of gear's finish from its name and rarity.
pub fn finish(it: &Item) -> Finish {
    let n = it.name.as_str();
    // (what it is made of: the first word, whatever its ending)
    let (base, metal, glow, school): (u32, f32, u32, Option<School>) = match () {
        _ if n.starts_with("Grob") => (0x6b5a48, 0.3, 0, None),
        _ if n.starts_with("Schlicht") => (0x8a806e, 0.2, 0, None),
        _ if n.starts_with("Abgenutzt") => (0x7a6650, 0.2, 0, None),
        _ if n.starts_with("Robust") => (0x5c4a36, 0.4, 0, None),
        _ if n.starts_with("Verstärkt") => (0x6f7a86, 0.8, 0, None),
        _ if n.starts_with("Moosbedeckt") => (0x557d3a, 0.3, 0x9ae070, Some(School::Nature)),
        _ if n.starts_with("Gehärtet") => (0x4a5058, 0.9, 0, None),
        _ if n.starts_with("Bestickt") => (0x34489a, 0.1, 0xffd870, None),
        _ if n.starts_with("Wachsam") => (0x2f6f6a, 0.4, 0x8af0e0, None),
        _ if n.starts_with("Glühend") => (0xb8482a, 0.6, 0xff8a30, Some(School::Fire)),
        _ if n.starts_with("Runenverziert") => (0x56679e, 0.7, 0x70d8ff, Some(School::Arcane)),
        _ if n.starts_with("Schimmernd") => (0x9ab4d4, 0.8, 0xd8ecff, Some(School::Arcane)),
        _ if n.starts_with("Geweiht") => (0xe4d6aa, 0.6, 0xffe07a, Some(School::Holy)),
        _ if n.starts_with("Reifbedeckt") => (0x94cce4, 0.6, 0xb8f0ff, Some(School::Frost)),
        _ if n.starts_with("Uralt") => (0x8a6a36, 0.8, 0x7ae0c0, Some(School::Nature)),
        _ if n.starts_with("Sternengeschmiedet") => (0x24346e, 0.9, 0xc8dcff, Some(School::Arcane)),
        _ if n.starts_with("Glutgeboren") => (0x3a1c14, 0.7, 0xff5a1a, Some(School::Fire)),
        _ if n.starts_with("Schattengewirkt") => (0x3a2050, 0.4, 0xb060ff, Some(School::Shadow)),
        _ if n.starts_with("Erhaben") => (0xd4aa48, 0.9, 0xfff0b0, Some(School::Holy)),
        _ => (0x7a6a58, 0.4, 0, None),
    };
    // (whose it is: the trim)
    let accent = match () {
        _ if n.contains("des Bären") => 0x7a4a2a,
        _ if n.contains("des Ambosses") => 0x7a4a2a,
        _ if n.contains("des Wolfes") => 0x8c8c94,
        _ if n.contains("des Rußläufers") => 0x8c8c94,
        _ if n.contains("der Eule") => 0xa8804e,
        _ if n.contains("der Weisen Glut") => 0xa8804e,
        _ if n.contains("des Tigers") => 0xe07a20,
        _ if n.contains("der Schlacke") => 0xe07a20,
        _ if n.contains("des Falken") => 0x9a5a30,
        _ if n.contains("des Funkenflugs") => 0x9a5a30,
        _ if n.contains("der Flamme") => 0xe0401a,
        _ if n.contains("des Sturms") => 0x3a7ae0,
        _ if n.contains("des Windes") => 0x88d0d0,
        _ if n.contains("des Blitzes") => 0xf0d040,
        _ if n.contains("der Wacht") => 0xa0a8b0,
        _ => 0,
    };
    let tier = match it.rarity {
        Rarity::Poor | Rarity::Common => 0,
        Rarity::Uncommon => 1,
        Rarity::Rare => 2,
        Rarity::Epic => 3,
        Rarity::Legendary => 4,
    };
    let base = hex(base);
    let accent = if accent == 0 { base * 0.6 } else { hex(accent) };
    // (no light of its own: the gem shines in the colour of its rarity)
    let glow = if glow != 0 {
        hex(glow)
    } else {
        match it.rarity {
            Rarity::Legendary => hex(0xffa040),
            Rarity::Epic => hex(0xc070ff),
            _ => hex(0x70b0ff),
        }
    };
    Finish { base, accent, metal, tier, glow, school }
}

/// One painted piece, fixed to a bone: its mesh, where it sits on the figure at rest (in the figure's own space:
/// Y up, facing +Z, its left at +X), and whether it is a gem that shines.
#[derive(Clone)]
pub struct Piece {
    pub bone: &'static str,
    pub mesh: Handle<Mesh>,
    pub at: Mat4,
    pub glows: bool,
}

/// Magic drifting off a fine weapon, at a point along it (in the hand's space).
#[derive(Clone, Copy)]
pub struct WeaponAura {
    pub hand: &'static str,
    pub offset: Vec3,
    pub school: School,
    pub size: f32,
}

/// Everything the hero wears, ready to be put on the figure.
#[derive(Clone, Default)]
pub struct Gear {
    /// the figure's own parts to show (weapons, shields, hats, capes)
    pub show: Vec<String>,
    /// the figure's parts to dye, by the name of their mesh
    pub dye: Vec<(String, LinearRgba)>,
    pub pieces: Vec<Piece>,
    pub auras: Vec<WeaponAura>,
    /// the dye of every part not dyed by name (a townsperson's clothes)
    pub tint_all: Option<LinearRgba>,
    /// the figure's skin tone and hair colour (see `crate::appearance`)
    pub skin: Option<LinearRgba>,
    pub hair: Option<LinearRgba>,
}

/// KayKit's adventurers: the figures with skin, hair and a palette of their own to restyle.
pub fn is_adventurer(model: CharModel) -> bool {
    matches!(model, CharModel::Knight | CharModel::Mage | CharModel::Rogue | CharModel::RogueHooded | CharModel::Barbarian)
}

/// A townsperson's or quest giver's look: the figure's own clothes in their colour, what they carry, and their own
/// skin, hair and beard.
pub fn npc_gear(app: &crate::appearance::Appearance, model: CharModel, show: Vec<String>, tint: Option<LinearRgba>, meshes: &mut Assets<Mesh>) -> Gear {
    let mut g = Gear { show, ..Default::default() };
    g.tint_all = tint.or(app.cloth_color());
    g.skin = Some(app.skin_tone());
    g.hair = Some(app.hair_color());
    let covered = model == CharModel::RogueHooded || g.show.iter().any(|s| s.ends_with("_Hat") || s.ends_with("_Helmet"));
    let mut m = Maker::default();
    hair(&mut m, app, covered, model);
    g.pieces = m.into_pieces(meshes);
    g
}

/// A shell cut from an ellipsoid of these radii: the triangles whose middle (on the unit sphere) `keep` keeps.
fn cut_shell(r: Vec3, keep: impl Fn(Vec3) -> bool, col: LinearRgba) -> MeshBuf {
    let m = ico(1.0, 3);
    let mut whole = MeshBuf::default();
    whole.add(&m, Transform::IDENTITY, |_, _, _| [1.0, 1.0, 1.0, 1.0]);
    let mut mb = MeshBuf::default();
    for t in whole.idx.chunks_exact(3) {
        let c = (Vec3::from(whole.pos[t[0] as usize]) + Vec3::from(whole.pos[t[1] as usize]) + Vec3::from(whole.pos[t[2] as usize])) / 3.0;
        if !keep(c) {
            continue;
        }
        for &i in t {
            let p = Vec3::from(whole.pos[i as usize]) * r;
            let n = (Vec3::from(whole.nrm[i as usize]) / r).normalize_or_zero();
            let k = 0.72 + 0.32 * (n.y * 0.5 + 0.5);
            mb.idx.push(mb.pos.len() as u32);
            mb.pos.push(p.to_array());
            mb.nrm.push(n.to_array());
            mb.col.push([col.red * k, col.green * k, col.blue * k, 1.0]);
        }
    }
    mb
}

/// Cuts of hair and beards, in the hair's colour, fixed to the head (the figure's space: Y up, facing +Z; the head
/// round about (0, 1.75, -0.05), its crown at 2.35, its chin at 1.2). Under a hat or a hood, nothing that would
/// stand up through it.
/// The head a cut of hair is laid on, as each figure has it (figure space, at rest, before the heroic shrinking that
/// the pieces then share): the top of the crown, the back of the skull, and the height of its middle. Read from the
/// figures' own heads: the knight's has a tuft of hair on top, the mage's hair falls down its back.
struct HeadFit {
    top: f32,
    back: f32,
    mid: f32,
    half: f32,
}

fn head_fit(model: CharModel) -> HeadFit {
    match model {
        CharModel::Knight => HeadFit { top: 2.27, back: -0.47, mid: 1.72, half: 0.53 },
        CharModel::Mage => HeadFit { top: 2.17, back: -0.5, mid: 1.66, half: 0.53 },
        CharModel::RogueHooded => HeadFit { top: 2.22, back: -0.55, mid: 1.7, half: 0.54 },
        _ => HeadFit { top: 2.16, back: -0.46, mid: 1.66, half: 0.53 },
    }
}

/// The cut of hair and the beard someone chose, laid on their figure's own head (each piece sunk a little into the
/// skull or the figure's own hair, so that none stands off it).
fn hair(m: &mut Maker, app: &crate::appearance::Appearance, covered: bool, model: CharModel) {
    let col = app.hair_color();
    let dark = col * 0.62;
    let h = head_fit(model);
    let blob = |mb: &mut MeshBuf, at: Vec3, r: Vec3, c: LinearRgba| {
        let (e, t) = ellipsoid(r);
        mb.add(&e, t.with_translation(at), shade(c, 0.05));
    };
    let mut mb = MeshBuf::default();
    // (under a helm, a hood or a hat the hair is tucked in: only what falls below its rim shows, from the nape and
    // from under the sides, so that none stands through it)
    let nape = h.mid - 0.3;
    match app.hair {
        // under a helm: the tail tied at the nape, falling from under the rim down the back of the neck
        1 if covered => {
            let z0 = h.back - 0.1;
            mb.add(&ring(0.085, 0.03), Transform::from_xyz(0.0, nape, z0).with_rotation(Quat::from_rotation_x(0.35)), shade(dark, 0.2));
            for (i, (dy, dz, r)) in [(0.1, -0.03, 0.105), (0.25, -0.05, 0.095), (0.4, -0.04, 0.075)].iter().enumerate() {
                blob(&mut mb, Vec3::new(0.0, nape - dy, z0 + dz), Vec3::new(*r, 0.12, *r * 0.85), col * (1.0 - i as f32 * 0.07));
            }
        }
        // a tail tied high at the back of the crown, falling down the back of the head to the nape
        1 => {
            let (y0, z0) = (h.top - 0.2, h.back + 0.06);
            blob(&mut mb, Vec3::new(0.0, y0, z0 + 0.02), Vec3::new(0.15, 0.13, 0.12), col);
            mb.add(&ring(0.1, 0.035), Transform::from_xyz(0.0, y0 - 0.05, z0 - 0.08).with_rotation(Quat::from_rotation_x(1.0)), shade(dark, 0.2));
            for (i, (dy, dz, r)) in [(0.16, -0.16, 0.13), (0.34, -0.2, 0.12), (0.52, -0.2, 0.105), (0.68, -0.17, 0.08)].iter().enumerate() {
                blob(&mut mb, Vec3::new(0.0, y0 - dy, z0 + dz), Vec3::new(*r, 0.13, *r * 0.85), col * (1.0 - i as f32 * 0.07));
            }
        }
        // a bun on the back of the crown, half sunk into the hair
        2 if !covered => {
            let at = Vec3::new(0.0, h.top - 0.07, h.back * 0.72);
            blob(&mut mb, at, Vec3::new(0.23, 0.21, 0.21), col);
            mb.add(&ring(0.16, 0.035), Transform::from_translation(at + Vec3::new(0.0, -0.06, 0.06)).with_rotation(Quat::from_rotation_x(-0.8)), shade(dark, 0.2));
        }
        // two braids from behind the ears down to the shoulders, each from a root on the side of the head
        3 => {
            for s in [-1.0f32, 1.0] {
                let x0 = s * (h.half - 0.06);
                // (under a helm, only from below its rim)
                if !covered {
                    blob(&mut mb, Vec3::new(x0, h.mid + 0.08, -0.2), Vec3::new(0.11, 0.14, 0.12), col);
                }
                for k in (if covered { 1 } else { 0 })..6 {
                    let f = k as f32 / 5.0;
                    let at = Vec3::new(x0 + s * 0.02 - s * f * 0.06, h.mid - 0.06 - f * 0.56, -0.2 + f * 0.12);
                    blob(&mut mb, at, Vec3::splat(0.09 - f * 0.02), if k % 2 == 0 { col } else { col * 0.86 });
                }
                mb.add(&ring(0.055, 0.025), Transform::from_xyz(x0 - s * 0.04, h.mid - 0.66, -0.07), shade(dark, 0.2));
                blob(&mut mb, Vec3::new(x0 - s * 0.04, h.mid - 0.76, -0.06), Vec3::new(0.065, 0.1, 0.065), col);
            }
        }
        // long hair: a cap over the back of the head, and the hair falling from it down the back to between the
        // shoulders, in locks
        4 => {
            if !covered {
                let cap = cut_shell(Vec3::new(h.half + 0.06, 0.6, 0.58), |c| c.z < 0.05 && c.y > -0.55, col);
                mb.append(&cap.transformed(Transform::from_xyz(0.0, h.mid + 0.06, -0.04)));
            }
            // (under a helm, the locks falling from under its rim, their roots tucked in toward the nape)
            for (x, w) in [(-0.3f32, 0.16f32), (-0.1, 0.18), (0.1, 0.18), (0.3, 0.16)] {
                for k in 0..4 {
                    let f = k as f32 / 3.0;
                    let tuck = if covered && k == 0 { 0.07 } else { 0.0 };
                    let at = Vec3::new(x * (1.0 - f * 0.25), h.mid - 0.18 - f * 0.5, h.back - 0.04 + f * 0.08 - (x.abs() * 0.4) + tuck);
                    blob(&mut mb, at, Vec3::new(w * (1.0 - f * 0.3), 0.2, 0.1), col * (1.0 - f * 0.12 - x.abs() * 0.1));
                }
            }
        }
        // a crest from brow to nape: a ridge lying on the crown, its spikes standing from it
        5 if !covered => {
            let ridge = cut_shell(Vec3::new(0.13, 0.16, 0.6), |c| c.y > -0.3, col);
            mb.append(&ridge.transformed(Transform::from_xyz(0.0, h.top - 0.1, -0.06).with_rotation(Quat::from_rotation_x(-0.12))));
            for k in 0..6 {
                let f = k as f32 / 5.0;
                let z = 0.32 - f * 0.78;
                // (following the curve of the skull, lower toward the nape)
                let y = h.top - 0.06 - (z + 0.06).powi(2) * 0.55;
                mb.add(&cone(0.12, 0.3), Transform::from_xyz(0.0, y, z).with_scale(Vec3::new(0.5, 1.0, 1.0)).with_rotation(Quat::from_rotation_x(-0.2 - f * 0.75)), shade(col * (1.0 - 0.05 * k as f32), 0.05));
            }
        }
        // a knot on top of the crown, half sunk into it
        6 if !covered => {
            let at = Vec3::new(0.0, h.top + 0.03, -0.1);
            blob(&mut mb, at, Vec3::new(0.15, 0.13, 0.15), col);
            mb.add(&ring(0.11, 0.03), Transform::from_translation(at - Vec3::Y * 0.09), shade(dark, 0.2));
        }
        _ => {}
    }
    // the beard
    let full = |mb: &mut MeshBuf| {
        let sheet = cut_shell(Vec3::new(0.6, 0.46, 0.56), |c| c.y < -0.3 && c.z > -0.25, col);
        mb.append(&sheet.transformed(Transform::from_xyz(0.0, 1.5, 0.04)));
    };
    let moustache = |mb: &mut MeshBuf| {
        for s in [-1.0f32, 1.0] {
            let (e, t) = ellipsoid(Vec3::new(0.14, 0.05, 0.06));
            mb.add(&e, t.with_translation(Vec3::new(s * 0.12, 1.47, 0.58)).with_rotation(Quat::from_rotation_z(s * -0.3)), shade(col, 0.05));
        }
    };
    match app.beard {
        1 => blob(&mut mb, Vec3::new(0.0, 1.24, 0.5), Vec3::new(0.13, 0.17, 0.1), col),
        2 => moustache(&mut mb),
        3 => {
            full(&mut mb);
            moustache(&mut mb);
        }
        4 => {
            full(&mut mb);
            moustache(&mut mb);
            blob(&mut mb, Vec3::new(0.0, 1.0, 0.44), Vec3::new(0.26, 0.34, 0.18), col * 0.94);
        }
        _ => {}
    }
    m.put("head", mb, Transform::IDENTITY, false);
}

/// The figure the hero is drawn as: a ranger or a druid in a hood wears the rogue's own hooded head (and a ranger
/// with nothing on their head the bare one).
pub fn hero_model(c: &Character) -> CharModel {
    match c.class {
        Class::Ranger | Class::Druid => match c.equipped(Slot::Head) {
            Some(it) if armour::head_shape(style::noun(it), &style::style_of(it, Slot::Head, c.class), CharModel::Rogue) == armour::Head::Hood => CharModel::RogueHooded,
            _ => CharModel::Rogue,
        },
        cl => cl.model(),
    }
}

// ---------------------------------------------------------------- shapes

fn shade(base: LinearRgba, metal: f32) -> impl Fn(Vec3, Vec3, Vec3) -> [f32; 4] {
    move |_, _, n: Vec3| {
        // (lighter on top, as if lit from above; metal brighter and cooler where it faces up)
        let k = 0.72 + 0.32 * (n.y * 0.5 + 0.5) + metal * 0.18 * n.y.max(0.0);
        [base.red * k, base.green * k, base.blue * k * (1.0 + 0.06 * metal), 1.0]
    }
}

fn ellipsoid(r: Vec3) -> (Mesh, Transform) {
    (ico(1.0, 2), Transform::from_scale(r))
}

fn ring(major: f32, minor: f32) -> Mesh {
    Torus::new(major - minor, major + minor).mesh().minor_resolution(8).major_resolution(24).build()
}

fn cone(radius: f32, height: f32) -> Mesh {
    Cone::new(radius, height).mesh().resolution(10).build()
}

/// A shell over the top, sides and back of a head, open at the face.
fn hood_shell(r: Vec3) -> MeshBuf {
    // (the egg of these radii without its face: the part of the unit ball before z = 0.35, between y = -0.75 and
    // y = 0.45, left open. Turned about the line from the face to the back of the head, every ring from the opening
    // back to the nape: ψ from the back, a the way round from the top)
    let open = |a: f32| {
        let up = a.cos();
        let mut th = 0.35f32.acos();
        if up > 1e-3 {
            th = th.min((0.45 / up).min(1.0).asin());
        } else if up < -1e-3 {
            th = th.min((0.75 / -up).min(1.0).asin());
        }
        std::f32::consts::PI - th
    };
    let rings = 8;
    let mut mb = MeshBuf::default();
    forms::lathe_open(
        &mut mb,
        Vec3::ZERO,
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        &[Vec2::new(1.0, 0.0); 8],
        16,
        Vec2::new(r.x, r.y),
        |a, i| {
            let psi = open(a) * (1.0 - i as f32 / (rings - 1) as f32);
            Vec2::new(psi.sin(), psi.cos() * r.z)
        },
        |_, _| forms::paint(LinearRgba::WHITE, 0.0),
    );
    // (white: the caller colours it)
    for c in mb.col.iter_mut() {
        *c = [1.0, 1.0, 1.0, 1.0];
    }
    mb
}

fn recolour(mb: &mut MeshBuf, base: LinearRgba, metal: f32) {
    let f = shade(base, metal);
    for (c, n) in mb.col.iter_mut().zip(mb.nrm.iter()) {
        *c = f(Vec3::ZERO, Vec3::ZERO, Vec3::from(*n));
    }
}

/// A piece being made: its painted parts and its glowing ones, in the figure's space.
#[derive(Default)]
pub struct Pen {
    pub mb: MeshBuf,
    pub glow: MeshBuf,
}

/// The pieces being made for one figure: everything on one bone in one mesh (and its glowing parts in another), so
/// that a whole outfit is a dozen meshes or so.
#[derive(Default)]
pub struct Maker {
    out: Vec<(&'static str, bool, MeshBuf)>,
}

impl Maker {
    /// Add a mesh (placed by `at` in the figure's space) to the pieces on a bone.
    fn put(&mut self, bone: &'static str, mb: MeshBuf, at: Transform, glows: bool) {
        if mb.idx.is_empty() {
            return;
        }
        let mb = if at == Transform::IDENTITY { mb } else { mb.transformed(at) };
        match self.out.iter_mut().find(|(b, g, _)| *b == bone && *g == glows) {
            Some((_, _, all)) => all.append(&mb),
            None => self.out.push((bone, glows, mb)),
        }
    }
    /// Add a piece to a bone.
    fn take(&mut self, bone: &'static str, pen: Pen) {
        self.put(bone, pen.mb, Transform::IDENTITY, false);
        self.put(bone, pen.glow, Transform::IDENTITY, true);
    }
    /// Add a piece to a bone that swings (a limb, the hips): its glowing parts painted with it, bright, so that the
    /// limbs are one mesh each.
    fn take_plain(&mut self, bone: &'static str, mut pen: Pen) {
        pen.mb.append(&pen.glow);
        self.put(bone, pen.mb, Transform::IDENTITY, false);
    }
    /// How many meshes and triangles the pieces are.
    pub fn cost(&self) -> (usize, usize) {
        (self.out.len(), self.out.iter().map(|(_, _, mb)| mb.idx.len() / 3).sum())
    }
    fn into_pieces(self, meshes: &mut Assets<Mesh>) -> Vec<Piece> {
        self.out.into_iter().map(|(bone, glows, mb)| Piece { bone, mesh: meshes.add(mb.build()), at: Mat4::IDENTITY, glows }).collect()
    }
}

/// An amulet: a ring on the chest and its stone.
fn neck(m: &mut Maker, it: &Item) {
    let f = finish(it);
    let mut pen = Pen::default();
    forms::hoop(&mut pen.mb, Vec3::new(0.0, 1.17, 0.4), Vec3::Z, 0.06, 0.014, forms::paint(LinearRgba::rgb(0.6, 0.45, 0.15), 1.0));
    let g = f.glow * (1.6 + 0.4 * f.tier.max(2) as f32);
    pen.glow.add_solid(&ico(0.04, 1), Transform::from_xyz(0.0, 1.17, 0.42), LinearRgba::rgb(g.red, g.green, g.blue));
    m.take("chest", pen);
}

/// What the hero wears, as parts of their figure to show and dye, and painted pieces on their bones.
pub fn hero_gear(c: &Character, meshes: &mut Assets<Mesh>) -> Gear {
    hero_gear_as(c, hero_model(c), meshes)
}

/// The gear of a character of a class worn on a figure of its own choosing (the companions: a warrior on the
/// barbarian's figure, with its axe, cap and round shield).
pub fn hero_gear_as(c: &Character, model: CharModel, meshes: &mut Assets<Mesh>) -> Gear {
    let mut m = Maker::default();
    let mut g = dress(c, model, &mut m);
    g.pieces = m.into_pieces(meshes);
    g
}

/// Everything a character wears on a figure: the figure's parts to show and dye, the magic on them, and the painted
/// pieces (made into `m`).
fn dress(c: &Character, model: CharModel, m: &mut Maker) -> Gear {
    use armour::Head;
    let mut g = Gear::default();
    let class = c.class;
    let barbarian = model == CharModel::Barbarian;
    let prefix = match model {
        CharModel::Knight => "Knight",
        CharModel::Mage => "Mage",
        CharModel::Barbarian => "Barbarian",
        _ => "Rogue",
    };
    let style = |s: Slot| c.equipped(s).map(|it| (style::style_of(it, s, class), style::noun(it).to_string()));
    let dye = |g: &mut Gear, name: &str, col: LinearRgba| g.dye.push((name.to_string(), col));
    // the weapon: the figure's own, KayKit's, or one made here; and the magic in the finest
    let mut archer = false;
    if let Some((s, noun)) = style(Slot::MainHand) {
        // (a warrior on the barbarian's figure fights with a great axe, two-handed)
        let noun = if barbarian && class == Class::Warrior { "Streitaxt".to_string() } else { noun };
        archer = noun.contains("bogen") || noun.contains("armbrust");
        let (held, offset) = arms::main_hand(m, &s, &noun, class, model == CharModel::Knight);
        match held {
            arms::Held::Own(part) => {
                g.show.push(part.into());
                dye(&mut g, part, s.accent());
            }
            arms::Held::Bits(b) => g.show.push(format!("bits:{b}")),
            arms::Held::Made => {}
        }
        if let Some(school) = s.f.school.filter(|_| s.tier >= 2) {
            g.auras.push(WeaponAura { hand: "handslot.r", offset, school, size: if s.tier >= 4 { 0.5 } else { 0.32 } });
        }
    }
    if let Some((s, noun)) = style(Slot::OffHand).filter(|_| !(barbarian && class == Class::Warrior)) {
        match arms::off_hand(m, &s, &noun, class, model == CharModel::Mage) {
            Some(arms::Held::Own(part)) => {
                g.show.push(part.into());
                dye(&mut g, part, if class == Class::Necromancer { s.base() * 0.6 } else { s.base() });
            }
            Some(arms::Held::Bits(b)) => g.show.push(format!("bits:l:{b}")),
            _ => {}
        }
    }
    // the body: the piece on it colours the body and sleeves, and what hangs at the back comes with it
    if let Some((s, noun)) = style(Slot::Chest) {
        for part in ["Body", "ArmLeft", "ArmRight"] {
            dye(&mut g, &format!("{prefix}_{part}"), s.base());
        }
        armour::chest(m, &s, armour::chest_shape(&noun, &s));
        armour::back(m, &s, armour::back_shape(&s, archer && class == Class::Ranger));
        // (the finest leave a trail of their magic about the hero)
        if let Some(school) = s.f.school.filter(|_| s.tier >= 4) {
            g.auras.push(WeaponAura { hand: "chest", offset: Vec3::new(0.0, 0.3, -0.5), school, size: 0.42 });
        }
    }
    if let Some((s, _)) = style(Slot::Legs) {
        dye(&mut g, &format!("{prefix}_LegLeft"), s.base());
        dye(&mut g, &format!("{prefix}_LegRight"), s.base());
        armour::legs(m, &s, armour::leg_shape(&s));
    }
    let mut covers = model == CharModel::RogueHooded;
    if let Some((s, noun)) = style(Slot::Head) {
        let shape = armour::head_shape(&noun, &s, model);
        let out = armour::head(m, &s, shape);
        if let Some(hat) = out.show {
            g.show.push(hat.into());
            dye(&mut g, hat, if class == Class::Necromancer { s.base() * 0.5 } else { s.base() });
        }
        if shape == Head::RogueHood {
            dye(&mut g, "Rogue_Head_Hooded", s.base());
        }
        covers |= out.covers;
    }
    if let Some((s, _)) = style(Slot::Shoulders) {
        armour::shoulders(m, &s, armour::shoulder_shape(&s));
    }
    if let Some((s, _)) = style(Slot::Hands) {
        armour::hands(m, &s, armour::hand_shape(&s));
    }
    if let Some((s, _)) = style(Slot::Feet) {
        armour::feet(m, &s, armour::foot_shape(&s));
    }
    if let Some(it) = c.equipped(Slot::Neck) {
        neck(m, it);
    }
    // the hero's own look: skin and hair, a cut and a beard, and plain clothes in their colour
    let app = c.appearance();
    g.skin = Some(app.skin_tone());
    g.hair = Some(app.hair_color());
    if let Some(cl) = app.cloth_color() {
        let plain = |s: Slot| c.equipped(s).is_none_or(|it| finish(it).tier == 0 && it.look == 0);
        let mut own = |parts: &[&str], col: LinearRgba| {
            for p in parts {
                let name = format!("{prefix}_{p}");
                g.dye.retain(|(n, _)| *n != name);
                g.dye.push((name, col));
            }
        };
        if plain(Slot::Chest) {
            own(&["Body", "ArmLeft", "ArmRight"], cl);
        }
        if plain(Slot::Legs) {
            own(&["LegLeft", "LegRight"], cl * 0.62);
        }
    }
    let covered = covers || g.show.iter().any(|s| s.ends_with("_Hat") || s.ends_with("_Helmet"));
    hair(m, &app, covered, model);
    g
}

/// The hero's look: their figure's parts and their gear.
pub fn hero_look(c: &Character, meshes: &mut Assets<Mesh>) -> crate::models::Look {
    let gear = hero_gear(c, meshes);
    crate::models::Look { show: gear.show.clone(), tint: None, glow: None, ghost: false, skin: 0, gear: Some(Arc::new(gear)) }
}

/// Heroes dressed for the look tests (`devtools`' "outfits"), a row at a time, each with the figure it is drawn as:
/// the class as its gear grows (common at level 3 to legendary raised far on the Glutpfad), in the twelve sets of the
/// dungeons (two rows), five pieces alike in level and rarity, every class in its finest, and the companions.
pub fn sample_outfits(class: Class, row: u8) -> Vec<(Character, CharModel)> {
    use crate::data::items::generate_equipment;
    let dress = |class: Class, level: u32, rarity: Rarity, seed: u64| -> Character {
        let mut c = Character::new(9, "Testheld".into(), class);
        c.level = level.min(40);
        let mut rng = crate::util::Rng::new(seed);
        for s in Slot::ALL {
            c.equipment[s.index()] = Some(generate_equipment(level, rarity, s, class, &mut rng));
        }
        c
    };
    let with_model = |c: Character| {
        let m = hero_model(&c);
        (c, m)
    };
    match row {
        0 => [(3, Rarity::Common), (12, Rarity::Uncommon), (21, Rarity::Rare), (31, Rarity::Epic), (60, Rarity::Legendary)].iter().enumerate().map(|(i, (l, r))| with_model(dress(class, *l, *r, 11 + i as u64))).collect(),
        // (the twelve sets, six to a row, each as the dungeon that gives it gives it: rare early, epic later)
        1 | 2 => (0..6u64)
            .map(|i| {
                let set = ((row as u64 - 1) * 6 + i + 1) as u8;
                let level = [5, 6, 9, 10, 14, 19, 23, 28, 31, 34, 36, 39][set as usize - 1];
                let mut c = dress(class, level, if level < 20 { Rarity::Rare } else { Rarity::Epic }, 100 + set as u64);
                for it in c.equipment.iter_mut().flatten() {
                    it.look = set;
                }
                with_model(c)
            })
            .collect(),
        3 => (0..5u64).map(|i| with_model(dress(class, 26, Rarity::Rare, 301 + i * 17))).collect(),
        4 => Class::ALL.iter().enumerate().map(|(i, cl)| with_model(dress(*cl, 38, Rarity::Epic, 401 + i as u64))).collect(),
        _ => {
            let mut c = dress(class, 30, Rarity::Rare, 501);
            c.level = 30;
            use crate::party::Comp;
            [Comp::Hagen, Comp::Ilvy, Comp::Fenn, Comp::Liora, Comp::Garrek].iter().map(|id| (crate::party::kit(*id, &c), crate::party::def(*id).model)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::items::generate_equipment;

    /// What an outfit costs: its meshes and triangles (without the hair, which is the hero's own).
    fn cost(c: &Character, model: CharModel) -> (usize, usize) {
        let mut c = c.clone();
        let mut app = c.appearance();
        app.hair = 0;
        app.beard = 0;
        c.look = Some(app);
        let mut m = Maker::default();
        dress(&c, model, &mut m);
        let (meshes, tris) = m.cost();
        if tris > 6600 {
            let bones: Vec<String> = m.out.iter().map(|(b, g, mb)| format!("{b}{}: {}", if *g { "*" } else { "" }, mb.idx.len() / 3)).collect();
            let names: Vec<&str> = c.equipment.iter().flatten().map(|i| i.name.as_str()).collect();
            println!("{:?} on {model:?}: {}\n  ({})", c.class, bones.join(", "), names.join(" | "));
        }
        (meshes, tris)
    }

    /// A whole outfit stays within what a phone draws easily, whatever the class, the level, the rarity and the set.
    #[test]
    fn outfits_stay_light() {
        let (mut worst, mut all, mut n, mut over) = ((0, 0), (0, 0), 0, Vec::new());
        for class in Class::ALL {
            for row in 0..6 {
                for (i, (c, model)) in sample_outfits(class, row).into_iter().enumerate() {
                    let (meshes, tris) = cost(&c, model);
                    worst = (worst.0.max(meshes), worst.1.max(tris));
                    all = (all.0 + meshes, all.1 + tris);
                    n += 1;
                    if meshes > 16 || tris > 7000 {
                        over.push(format!("{class:?} row {row}.{i}: {meshes} meshes, {tris} triangles"));
                    }
                }
            }
        }
        println!("the heaviest outfit: {} meshes, {} triangles; on average {} meshes, {} triangles", worst.0, worst.1, all.0 / n, all.1 / n);
        assert!(over.is_empty(), "too heavy: {}", over.join("; "));
    }

    /// The same piece always looks the same; a piece raised keeps its silhouette.
    #[test]
    fn the_same_piece_looks_the_same() {
        let mut rng = crate::util::Rng::new(77);
        for class in Class::ALL {
            let mut c = Character::new(9, "Testheld".into(), class);
            for s in Slot::ALL {
                c.equipment[s.index()] = Some(generate_equipment(24, Rarity::Epic, s, class, &mut rng));
            }
            let model = hero_model(&c);
            let a = cost(&c, model);
            let b = cost(&c, model);
            assert_eq!(a, b);
            let head = c.equipped(Slot::Head).unwrap().clone();
            let shape = armour::head_shape(style::noun(&head), &style::style_of(&head, Slot::Head, class), model);
            let mut raised = head.clone();
            crate::dungeon::upgrade(&mut raised);
            crate::dungeon::upgrade(&mut raised);
            assert_eq!(armour::head_shape(style::noun(&raised), &style::style_of(&raised, Slot::Head, class), model), shape);
        }
    }

    /// Every kind of armour has many shapes for every slot, not colours of one.
    #[test]
    fn many_shapes_per_slot() {
        use std::collections::HashSet;
        for class in Class::ALL {
            let (mut heads, mut shoulders, mut chests, mut hands, mut legs, mut feet) = (HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new());
            for level in [3, 8, 14, 22, 28, 34, 40, 60] {
                for (rarity, look) in [(Rarity::Common, 0), (Rarity::Uncommon, 0), (Rarity::Rare, 0), (Rarity::Epic, 0), (Rarity::Rare, 3), (Rarity::Epic, 9)] {
                    for seed in 0..6u64 {
                        let mut rng = crate::util::Rng::new(seed * 131 + level as u64);
                        let mut it = |slot: Slot| {
                            let mut it = generate_equipment(level, rarity, slot, class, &mut rng);
                            it.look = look;
                            let s = style::style_of(&it, slot, class);
                            (it, s)
                        };
                        let (h, s) = it(Slot::Head);
                        heads.insert(format!("{:?}", armour::head_shape(style::noun(&h), &s, CharModel::Knight)));
                        let (_, s) = it(Slot::Shoulders);
                        shoulders.insert(format!("{:?}", armour::shoulder_shape(&s)));
                        let (ch, s) = it(Slot::Chest);
                        chests.insert(format!("{:?}", armour::chest_shape(style::noun(&ch), &s)));
                        let (_, s) = it(Slot::Hands);
                        hands.insert(format!("{:?}", armour::hand_shape(&s)));
                        let (_, s) = it(Slot::Legs);
                        legs.insert(format!("{:?}", armour::leg_shape(&s)));
                        let (_, s) = it(Slot::Feet);
                        feet.insert(format!("{:?}", armour::foot_shape(&s)));
                    }
                }
            }
            for (slot, set) in [("head", &heads), ("shoulders", &shoulders), ("chest", &chests), ("hands", &hands), ("legs", &legs), ("feet", &feet)] {
                assert!(set.len() >= 3, "{class:?} {slot}: only {set:?}");
            }
            assert!(heads.len() >= 4 && shoulders.len() >= 4 && chests.len() >= 4, "{class:?}: {heads:?} {shoulders:?} {chests:?}");
        }
    }
}
