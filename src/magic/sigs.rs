//! Each ability's own signature: so that no two spells look alike, every one of them is told apart in every part of
//! it. How it is gathered at the hands while it is cast, and the circles it writes (their figure, their colour, which
//! way they turn); how it flies, and the line it draws behind it; how it lands, and what it leaves on the land. A
//! school keeps its palette, but each spell takes its own part of it (fire is white-hot, molten, red with rage or plain
//! orange; frost is shards, mist or deep blue; the wild is leaves, thorns, water or spirit light), its own shapes (rings
//! going out or closing in, spirals, rain, cracks running along the ground, shards, pillars, pools) and its own timing
//! (a wind-up, a second blast a moment after the first, an echo).
//!
//! All of it is made of the same few things as every other spell (the marks, the seals, the strokes): nothing here
//! makes an entity per mark, a material or a shader of its own. The great spells are great, but none takes more than a
//! few hundred marks, and every recipe draws less when the air is already full (see [`MagicFx::g`]).

use super::bolt::{Stroke, StrokeKind};
use super::kind::*;
use super::seal::{style, Seal};
use super::spells::{BOLT_BLUE, PETALS, STEEL, EMBER};
use super::{MagicFx, Mark, G};
use crate::data::abilities::Ab;
use crate::data::School;
use bevy::prelude::*;

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

// ------------------------------------------------------------------------------------------------ colours

pub const WHITE_HOT: [f32; 3] = [1.0, 0.95, 0.82];
pub const EMBER_RED: [f32; 3] = [1.0, 0.28, 0.08];
pub const CRIMSON: [f32; 3] = [0.95, 0.1, 0.12];
pub const BLOOD: [f32; 3] = [0.32, 0.02, 0.03];
pub const LAVA: [f32; 3] = [1.0, 0.42, 0.06];
pub const ROCK: [f32; 3] = [0.2, 0.17, 0.15];
pub const EARTH: [f32; 3] = [0.5, 0.38, 0.26];
pub const DUST: [f32; 3] = [0.55, 0.5, 0.42];
pub const SMOKE: [f32; 3] = [0.12, 0.11, 0.13];
pub const STEEL_C: [f32; 3] = [1.0, 0.98, 0.92];
pub const GOLD: [f32; 3] = [1.0, 0.82, 0.4];
pub const ICE: [f32; 3] = [0.72, 0.93, 1.0];
pub const DEEP_ICE: [f32; 3] = [0.28, 0.6, 1.0];
pub const MIST: [f32; 3] = [0.85, 0.93, 1.0];
pub const WATER: [f32; 3] = [0.3, 0.78, 0.95];
pub const FOAM: [f32; 3] = [0.85, 0.97, 1.0];
pub const PINK: [f32; 3] = [1.0, 0.55, 0.9];
pub const VIOLET: [f32; 3] = [0.7, 0.35, 1.0];
pub const STARLIGHT: [f32; 3] = [0.9, 0.88, 1.0];
pub const MOONLIGHT: [f32; 3] = [0.72, 0.84, 1.0];
pub const SAND: [f32; 3] = [1.0, 0.8, 0.45];
pub const TEAL: [f32; 3] = [0.4, 1.0, 0.9];
pub const LEAF_GREEN: [f32; 3] = [0.38, 0.62, 0.14];
pub const SPRING: [f32; 3] = [0.75, 1.0, 0.4];
pub const SPIRIT: [f32; 3] = [0.5, 1.0, 0.75];
pub const BEAR_SPIRIT: [f32; 3] = [0.4, 0.85, 1.0];
pub const ZAP: [f32; 3] = [0.75, 0.9, 1.0];
pub const SHADE: [f32; 3] = [0.06, 0.03, 0.09];
/// (fire's own colours are kept under a tint: green ghost fire needs its red taken almost all out)
pub const GHOST_FIRE: [f32; 3] = [0.3, 1.3, 0.8];
pub const BONE: [f32; 3] = [0.95, 0.92, 0.82];
pub const PLAGUE: [f32; 3] = [0.72, 0.95, 0.22];
pub const PLAGUE_SMOKE: [f32; 3] = [0.4, 0.52, 0.1];
pub const SOUL: [f32; 3] = [0.6, 0.92, 1.0];
pub const BARK: [f32; 3] = [0.36, 0.24, 0.14];
pub const FEATHER: [f32; 3] = [0.86, 0.86, 0.82];
/// Kettenblitz's own lightning: violet, with teal about it
pub const CHAIN_VIOLET: Vec3 = Vec3::new(2.3, 0.5, 2.6);

/// a seal's colour (brighter than white) from a mark's
fn bright(c: [f32; 3], k: f32) -> Vec3 {
    Vec3::new(c[0], c[1], c[2]) * k
}

fn up(y: f32) -> Vec3 {
    Vec3::Y * y
}

/// a way round, on the level
fn lvl(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// the way across `d`, on the level
fn across(d: Vec3) -> Vec3 {
    Vec3::Y.cross(d).normalize_or(Vec3::X)
}

/// a template mark, its life shaken a little
fn vary(m: Mark, g: &mut G) -> Mark {
    Mark { life: m.life * (0.75 + 0.5 * g.f()), ..m }
}

fn light(c: [f32; 3], k: f32) -> LinearRgba {
    LinearRgba::rgb(c[0] * k, c[1] * k, c[2] * k)
}

// ------------------------------------------------------------------------------------------------ the kit

impl MagicFx {
    /// `n` of `m` round `c` on the level, `r0` out, each going out at `speed` (in, below nought) and up at `rise`.
    #[allow(clippy::too_many_arguments)]
    pub fn ring_of(&mut self, g: &mut G, c: Vec3, n: f32, r0: f32, speed: f32, rise: f32, m: Mark) {
        let k = g.n(n).max(1);
        for i in 0..k {
            let a = (i as f32 + g.f() * 0.5) / k as f32 * TAU;
            let d = lvl(a);
            let mm = vary(m, g);
            self.spawn(Mark { p: c + d * r0, v: d * speed + up(rise), ..mm });
        }
    }

    /// `n` of `m` going round `c`, between `r.0` and `r.1` out and `h.0` and `h.1` up: `tang` along the way round,
    /// `rise` up, `pull` in toward the middle.
    #[allow(clippy::too_many_arguments)]
    pub fn swirl(&mut self, g: &mut G, c: Vec3, n: f32, r: (f32, f32), h: (f32, f32), tang: f32, rise: f32, pull: f32, m: Mark) {
        for _ in 0..g.n(n) {
            let a = g.f() * TAU;
            let d = lvl(a);
            let rr = r.0 + (r.1 - r.0) * g.f();
            let t = Vec3::new(-d.z, 0.0, d.x);
            let mm = vary(m, g);
            self.spawn(Mark { p: c + d * rr + up(h.0 + (h.1 - h.0) * g.f()), v: t * tang - d * pull + up(rise), ..mm });
        }
    }

    /// `n` of `m` thrown from `c` about `dir`, up to `spread` (0 a line, 1 a half sphere) off it, at speeds between
    /// `sp.0` and `sp.1`.
    #[allow(clippy::too_many_arguments)]
    pub fn spray(&mut self, g: &mut G, c: Vec3, dir: Vec3, spread: f32, n: f32, sp: (f32, f32), m: Mark) {
        for _ in 0..g.n(n) {
            let d = (dir + Vec3::new(g.r(1.0), g.r(1.0), g.r(1.0)).normalize_or(Vec3::Y) * spread).normalize_or(dir);
            let mm = vary(m, g);
            self.spawn(Mark { p: c, v: d * g.range(sp.0, sp.1), ..mm });
        }
    }

    /// `n` of `m` falling onto a disc `r` round `c` from `h` above at `speed` (leaning by `lean`), each gone as it
    /// lands.
    #[allow(clippy::too_many_arguments)]
    pub fn fall(&mut self, g: &mut G, c: Vec3, r: f32, n: f32, h: f32, speed: f32, lean: Vec3, m: Mark) {
        for _ in 0..g.n(n) {
            let to = c + g.disc(r);
            let v = (lean - Vec3::Y).normalize() * speed;
            let t = h / speed * g.range(0.85, 1.15);
            self.spawn(Mark { p: to - v * t, v, life: t, ..m });
        }
    }

    /// `n` of `m` along a–b, up to `off` aside at random, each going at `v` (and a little at random).
    #[allow(clippy::too_many_arguments)]
    pub fn along(&mut self, g: &mut G, a: Vec3, b: Vec3, n: f32, off: f32, v: Vec3, jit: f32, m: Mark) {
        for _ in 0..g.n(n) {
            let mm = vary(m, g);
            self.spawn(Mark { p: a.lerp(b, g.f()) + g.v(off), v: v + g.v(jit), ..mm });
        }
    }

    /// A crack in the ground from `from` along `dir` (on the level), `len` long, glowing `col`: in three lengths, each
    /// kinked a little from the last, running out one after another.
    pub fn crack(&mut self, g: &mut G, from: Vec3, dir: Vec3, len: f32, col: [f32; 3], wide: f32, life: f32) {
        let mut at = from;
        let mut d = dir.with_y(0.0).normalize_or(Vec3::Z);
        let part = len / 3.0;
        for k in 0..3 {
            let mid = at + d * part * 0.5;
            // (the mark is drawn wider than the crack, for the glow about it)
            let w = wide * 3.6;
            self.spawn(Mark::new(CRACK, mid + up(0.04)).vel(d * 0.01).life(life + k as f32 * 0.08).size(w, w * 0.85).col(col).alpha(0.95).rot(part / (2.0 * w)));
            at += d * part;
            let turn = g.r(0.55);
            d = Vec3::new(d.x * turn.cos() - d.z * turn.sin(), 0.0, d.x * turn.sin() + d.z * turn.cos());
        }
    }

    /// Cracks running out from `c` all round, `n` of them.
    pub fn cracks(&mut self, g: &mut G, c: Vec3, n: u32, len: f32, col: [f32; 3], wide: f32, life: f32) {
        let a0 = g.f() * TAU;
        for i in 0..n {
            let a = a0 + i as f32 / n as f32 * TAU + g.r(0.3);
            let l = len * g.range(0.7, 1.1);
            self.crack(g, c + lvl(a) * 0.4, lvl(a), l, col, wide, life);
        }
    }

    /// Clods, stones, splinters thrown up from `c`: chips turning as they fly, and falling.
    pub fn debris(&mut self, g: &mut G, c: Vec3, n: f32, speed: f32, col: [f32; 3], size: f32) {
        for _ in 0..g.n(n) {
            let v = g.dir() * speed * g.range(0.3, 1.0) + up(speed * g.range(0.8, 1.6));
            let (rot, spin) = (g.f() * TAU, g.r(14.0));
            let k = g.range(0.7, 1.3);
            let shade = g.range(0.75, 1.15);
            self.spawn(Mark::new(LEAF, c + g.v(0.25) + up(0.15)).vel(v).life(0.9 + 0.5 * g.f()).size(size * k, size * k).col([col[0] * shade, col[1] * shade, col[2] * shade]).grav(-16.0).drag(0.3).rot(rot).spin(spin));
        }
    }

    /// A ring going out over the ground from `r0` to `r1`.
    pub fn ground_ring(&mut self, c: Vec3, r0: f32, r1: f32, life: f32, col: [f32; 3], alpha: f32) {
        self.spawn(Mark::new(RING, c + up(0.05)).life(life).size(r0, r1).col(col).alpha(alpha));
    }

    /// A pool of light on the ground.
    pub fn pool(&mut self, c: Vec3, r: f32, life: f32, col: [f32; 3], alpha: f32) {
        self.spawn(Mark::new(POOL, c + up(0.05)).life(life).size(r * 0.85, r).col(col).alpha(alpha));
    }

    /// A stain on the ground (a puddle, a scorch).
    pub fn stain(&mut self, c: Vec3, r: f32, life: f32, col: [f32; 3], alpha: f32) {
        self.spawn(Mark::new(STAIN, c + up(0.04)).life(life).size(r * 0.7, r).col(col).alpha(alpha));
    }

    pub fn glow(&mut self, c: Vec3, s0: f32, s1: f32, life: f32, col: [f32; 3], alpha: f32) {
        self.spawn(Mark::new(GLOW, c).life(life).size(s0, s1).col(col).alpha(alpha));
    }

    /// Lines of light going out from `c` like the rays of a star (`n` of them, evenly).
    pub fn star_rays(&mut self, g: &mut G, c: Vec3, n: u32, speed: f32, col: [f32; 3], wide: f32, life: f32) {
        let a0 = g.f() * TAU;
        let tilt = g.r(0.5);
        for i in 0..n {
            let a = a0 + i as f32 / n as f32 * TAU;
            let d = (Vec3::new(a.cos(), a.sin() * 0.8 + tilt * 0.2, a.sin() * tilt)).normalize_or(Vec3::Y);
            self.spawn(Mark::new(STREAK, c + d * 0.2).vel(d * speed).life(life).size(wide, wide * 0.6).col(col).alpha(0.9).rot(18.0));
        }
    }

    /// Motes drawn from each of `from` into `to` over `secs` (life, a soul, sickness drawn out).
    pub fn draw_in(&mut self, g: &mut G, from: &[Vec3], to: Vec3, n: f32, secs: f32, col: [f32; 3], size: f32) {
        for f in from.iter().take(8) {
            for _ in 0..g.n(n) {
                let p = *f + g.v(0.4);
                let t = secs * g.range(0.8, 1.2);
                // (bowed: thrown up first, and coming down onto them just as they go)
                let bow = g.range(4.0, 12.0);
                let v = (to - p) / t + up(0.5 * bow * t) + across(to - p) * g.r(1.2);
                self.spawn(Mark::new(MOTE, p).vel(v).life(t).size(size, size * 0.4).col(col).grav(-bow));
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ while it is cast

/// One of the circles a cast writes: which circle, how many corners, its colour, which way it turns.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub style: u8,
    pub sides: f32,
    pub col: Vec3,
    pub spin: f32,
}

const fn circle(style: u8, sides: f32, col: Vec3, spin: f32) -> Option<Circle> {
    Some(Circle { style, sides, col, spin })
}

/// What gathers at the hands while a spell is cast.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gather {
    None,
    /// the school's own (as it always was)
    School,
    /// a ball of white fire, flames drawn in to it in a spiral
    WhiteHot,
    /// molten: dark fire, glowing drops falling, smoke
    Molten,
    /// fire carried up into the sky over the caster
    Skyward,
    /// shards of ice going round the hands in the mist
    Shards,
    /// pink sparkles and runes
    Charm,
    /// starlight falling into the hands from above
    Starfall,
    /// silver light, drawn in slowly
    Moonlight,
    /// lightning crackling about the hands
    Crackle,
    /// water rising round the caster in a spiral
    Tide,
    /// a seed of light, leaves drawn in to it
    Seed,
    /// petals and leaves going round
    Bloom,
    /// wind going round the hands, leaves in it
    Gale,
    /// spirit light rising from the ground before the caster
    Spirit,
    /// smoke darker than smoke curling into the hands
    Gloom,
    /// splinters of bone and ghost fire coming up out of the ground
    Grave,
    /// the bow drawn: lines of air drawn to the arrow's point
    Aim,
    /// gold motes and runes, as the ancestors come
    Ancestors,
}

/// How a spell is gathered while it is cast: the circle before the hands, the one under the feet, the one where it
/// will fall, and what gathers at the hands.
#[derive(Clone, Copy, Debug)]
pub struct CastLook {
    pub hand: Option<Circle>,
    pub feet: Option<Circle>,
    pub fall: Option<Circle>,
    pub gather: Gather,
}

/// A spell's cast, by the ability.
pub fn cast_look(ab: Ab, school: School) -> CastLook {
    use style::*;
    let sc = super::seal::col(school);
    let (hand, feet, fall, gather) = match ab {
        Ab::Fireball => (circle(SIGIL, 3.0, sc, 1.2), circle(SIGIL, 3.0, sc, 0.6), None, Gather::School),
        Ab::Pyroblast => (circle(SUN, 8.0, Vec3::new(1.9, 1.3, 0.55), 0.8), circle(SUN, 8.0, Vec3::new(1.6, 0.5, 0.1), -0.5), None, Gather::WhiteHot),
        Ab::LavaBurst => (circle(SIGIL, 3.0, Vec3::new(1.5, 0.25, 0.05), -1.0), circle(RIPPLE, 6.0, Vec3::new(1.6, 0.35, 0.05), 0.7), None, Gather::Molten),
        Ab::Flamestrike => (circle(SUN, 4.0, sc, 1.0), circle(SIGIL, 3.0, sc, 0.5), circle(SIGIL, 3.0, sc, -0.7), Gather::Skyward),
        Ab::Meteor => (circle(SUN, 6.0, Vec3::new(1.6, 0.35, 0.08), 0.6), circle(SUN, 6.0, Vec3::new(1.6, 0.35, 0.08), -0.4), circle(SIGIL, 6.0, Vec3::new(1.7, 0.4, 0.08), 0.3), Gather::Skyward),
        Ab::Frostbolt => (circle(STAR, 6.0, sc, 1.4), circle(STAR, 6.0, sc, -0.6), None, Gather::Shards),
        Ab::Polymorph => (circle(RUNES, 5.0, bright(PINK, 1.6), 1.6), circle(RUNES, 5.0, bright(PINK, 1.4), -1.0), None, Gather::Charm),
        Ab::ArcaneMissiles => (circle(SIGIL, 5.0, Vec3::new(1.5, 0.5, 1.6), 2.0), circle(RUNES, 5.0, sc, 0.8), None, Gather::School),
        Ab::Evocation => (circle(SIGIL, 5.0, sc, 1.2), circle(SIGIL, 5.0, sc, 0.6), None, Gather::None),
        Ab::StarShards => (circle(STAR, 5.0, bright(STARLIGHT, 1.6), 1.0), circle(STAR, 5.0, bright(STARLIGHT, 1.3), -0.5), circle(STAR, 5.0, bright(STARLIGHT, 1.5), 0.6), Gather::Starfall),
        Ab::StarBeam => (circle(STAR, 5.0, Vec3::new(1.6, 0.9, 1.6), 1.6), circle(MOON, 5.0, Vec3::new(1.3, 0.75, 1.4), 0.3), None, Gather::Starfall),
        Ab::AimedShot => (Some(Circle { style: STAR, sides: 4.0, col: Vec3::new(1.5, 1.4, 1.1), spin: 0.0 }), None, None, Gather::Aim),
        Ab::SpiritWolf => (None, circle(CLAW, 3.0, bright(SPIRIT, 1.4), 0.6), None, Gather::Spirit),
        Ab::SpiritBear => (None, circle(RIPPLE, 6.0, bright(BEAR_SPIRIT, 1.5), -0.3), None, Gather::Spirit),
        Ab::LightningBolt => (circle(RUNES, 6.0, BOLT_BLUE * 0.8, 2.4), circle(STAR, 6.0, BOLT_BLUE * 0.7, -1.0), None, Gather::Crackle),
        Ab::ChainLightning => (circle(STAR, 3.0, CHAIN_VIOLET * 0.8, -2.0), circle(RUNES, 3.0, bright(TEAL, 1.3), 1.2), None, Gather::Crackle),
        Ab::BallLightning => (circle(RIPPLE, 8.0, BOLT_BLUE * 0.8, 1.8), circle(RUNES, 8.0, BOLT_BLUE * 0.6, -0.8), None, Gather::Crackle),
        Ab::HealingWave => (circle(RIPPLE, 6.0, bright(WATER, 1.6), 0.8), circle(RIPPLE, 8.0, bright(WATER, 1.4), -0.4), None, Gather::Tide),
        Ab::AncestorSpirit => (None, circle(RUNES, 8.0, bright(GOLD, 1.5), 0.5), None, Gather::Ancestors),
        Ab::Wrath => (circle(RIPPLE, 5.0, sc, 1.2), circle(RIPPLE, 5.0, sc, -0.4), None, Gather::Seed),
        Ab::Regrowth => (circle(STAR, 5.0, Vec3::new(1.2, 1.5, 0.5), 0.7), circle(RIPPLE, 5.0, sc, 0.3), None, Gather::Bloom),
        Ab::Starfire => (circle(MOON, 5.0, bright(MOONLIGHT, 1.6), 0.6), circle(MOON, 5.0, bright(MOONLIGHT, 1.3), -0.3), None, Gather::Moonlight),
        Ab::Hurricane => (circle(RUNES, 4.0, Vec3::new(0.9, 1.5, 0.8), 2.6), None, circle(RIPPLE, 3.0, Vec3::new(0.9, 1.5, 0.8), 2.0), Gather::Gale),
        Ab::ShadowBolt => (circle(SIGIL, 7.0, sc, -1.2), circle(SIGIL, 7.0, sc, 0.6), None, Gather::Gloom),
        Ab::RaiseSkeleton => (circle(RUNES, 5.0, Vec3::new(0.9, 1.4, 0.8), -1.0), circle(SIGIL, 5.0, Vec3::new(0.7, 1.2, 0.6), 0.5), None, Gather::Grave),
        Ab::DrainLife => (circle(RUNES, 7.0, bright(CRIMSON, 1.5), -1.6), circle(SIGIL, 7.0, Vec3::new(1.2, 0.15, 0.4), 0.5), None, Gather::None),
        Ab::Whirlwind | Ab::HundredCuts => (None, None, None, Gather::None),
        _ => (circle(SIGIL, super::seal::sides(school), sc, 1.2), circle(SIGIL, super::seal::sides(school), sc, 0.55), Some(Circle { style: SIGIL, sides: super::seal::sides(school), col: sc, spin: 0.55 }), Gather::School),
    };
    CastLook { hand, feet, fall, gather }
}

/// The circles a cast writes (before the hands and under the feet, carried by the caster `pe`; where it will fall),
/// to be let go when it is.
pub fn cast_seals(commands: &mut Commands, pe: Entity, ab: Ab, school: School, cast_time: f32, ground: Option<(Vec3, f32)>) -> Vec<Entity> {
    let look = cast_look(ab, school);
    let life = cast_time + 30.0;
    let mut out = Vec::new();
    if let Some(c) = look.hand {
        let s = Seal::new(school, 1.0, (cast_time * 0.9).min(1.6), life).style(c.style).sides(c.sides).colour(c.col).spin(c.spin).fade(0.2);
        out.push(super::seal::spawn(commands, s, Transform::from_translation(Vec3::new(0.0, 1.45, 1.15)), Some(pe)));
    }
    if let Some(c) = look.feet {
        let s = Seal::new(school, 1.9, (cast_time * 0.8).min(1.4), life).on_ground().style(c.style).sides(c.sides).colour(c.col).spin(c.spin);
        out.push(super::seal::spawn(commands, s, Transform::from_xyz(0.0, 0.05, 0.0), Some(pe)));
    }
    if let (Some((at, r)), Some(c)) = (ground, look.fall) {
        let s = Seal::new(school, r, cast_time * 0.95, life).on_ground().style(c.style).sides(c.sides).colour(c.col).spin(c.spin);
        out.push(super::seal::spawn(commands, s, Transform::from_translation(at), None));
    }
    out
}

impl MagicFx {
    /// While `ab` is cast: what gathers at the hands (`hand`), and about the caster (`feet`), `k` how far the cast has
    /// come (0..1).
    pub fn gather_sig(&mut self, ab: Ab, school: School, hand: Vec3, feet: Vec3, k: f32, dt: f32) {
        let look = cast_look(ab, school);
        let c = k.clamp(0.0, 1.0);
        if ab == Ab::SpiritWolf {
            self.aim = Some((feet, (hand - feet).with_y(0.0).normalize_or(Vec3::Z)));
        }
        let mut g = self.g();
        match look.gather {
            Gather::None => {}
            Gather::School => {
                self.put(g);
                if ab == Ab::ArcaneMissiles {
                    // (violet light going round the hands, fast)
                    let mut g = self.g();
                    self.swirl(&mut g, hand, 70.0 * dt, (0.3, 0.6), (-0.3, 0.3), 5.0, 0.2, 1.0, Mark::new(MOTE, hand).life(0.3).size(0.1, 0.03).col(PINK));
                    self.put(g);
                }
                self.gather(hand, school, k, dt);
                return;
            }
            Gather::WhiteHot => {
                // flames drawn in to the hands in a spiral, a white heart growing, black smoke going up off it
                for _ in 0..g.per(60.0 + 80.0 * c, dt) {
                    let a = g.f() * TAU;
                    let rr = 1.4 - 0.6 * c;
                    let d = lvl(a);
                    let p = hand + d * rr + up(g.r(0.4));
                    let t = 0.35;
                    let v = (hand - p) / t + Vec3::new(-d.z, 0.0, d.x) * 3.0;
                    self.spawn(Mark::new(FLAME, p).vel(v).life(t).size(0.22, 0.08).alpha(0.9));
                }
                self.spawn(Mark::new(MOTE, hand).life(dt * 1.5 + 0.02).size(0.25 + 0.45 * c, 0.3).col(WHITE_HOT));
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.8 + 1.4 * c, 0.8 + 1.4 * c).col([1.0, 0.75, 0.4]).alpha(0.3 + 0.2 * c));
                if g.chance(6.0 * dt) {
                    self.spawn(Mark::new(PUFF, hand + up(0.4)).vel(up(1.2)).life(1.4).size(0.2, 0.9).col(SMOKE).alpha(0.35).wind(0.6));
                }
                for _ in 0..g.per(20.0 * c, dt) {
                    self.spawn(Mark::new(SPARK, hand).vel(g.v(3.0) + up(1.0)).life(0.4).size(0.03, 0.01).col([1.0, 0.85, 0.5]).drag(1.5));
                }
            }
            Gather::Molten => {
                for _ in 0..g.per(50.0 + 60.0 * c, dt) {
                    self.spawn(Mark::new(FLAME, hand + g.v(0.08 + 0.08 * c)).vel(Vec3::new(g.r(0.2), 0.3 + 0.4 * g.f(), g.r(0.2))).life(0.25).size(0.1 + 0.1 * c, 0.18 + 0.12 * c).col([1.0, 0.55, 0.45]));
                }
                // (glowing drops falling from the hands)
                for _ in 0..g.per(8.0 + 10.0 * c, dt) {
                    self.spawn(Mark::new(SPARK, hand + g.v(0.12)).vel(g.v(0.3)).life(0.7).size(0.045, 0.02).col(LAVA).grav(-9.0));
                }
                if g.chance(5.0 * dt) {
                    self.spawn(Mark::new(PUFF, hand + up(0.3)).vel(up(0.8)).life(1.2).size(0.2, 0.8).col([0.1, 0.08, 0.08]).alpha(0.4).wind(0.5));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.6 + 0.7 * c, 0.6 + 0.7 * c).col([1.0, 0.3, 0.05]).alpha(0.25));
            }
            Gather::Skyward => {
                // fire carried up from the hands into the sky
                for _ in 0..g.per(40.0 + 40.0 * c, dt) {
                    self.spawn(Mark::new(FLAME, hand + g.v(0.1)).vel(up(4.0 + 3.0 * g.f()) + g.v(0.4)).life(0.45).size(0.15, 0.3).alpha(0.85));
                }
                for _ in 0..g.per(25.0, dt) {
                    let p = hand + up(g.f() * 5.0) + g.v(0.3);
                    self.spawn(Mark::new(STREAK, p).vel(up(9.0)).life(0.3).size(0.03, 0.0225).col([1.0, 0.7, 0.35]).alpha(0.6).rot(30.0));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.6 + 0.6 * c, 0.6 + 0.6 * c).col([1.0, 0.5, 0.12]).alpha(0.22));
            }
            Gather::Shards => {
                self.put(g);
                self.gather(hand, school, k, dt);
                let mut g = self.g();
                // (shards of ice going round the hands)
                for _ in 0..g.per(14.0 + 14.0 * c, dt) {
                    let a = g.f() * TAU;
                    let d = lvl(a);
                    self.spawn(Mark::new(SHARD, hand + d * 0.45 + up(g.r(0.2))).vel(Vec3::new(-d.z, 0.0, d.x) * 3.0 - d * 0.8).life(0.35).size(0.05, 0.03).col(ICE));
                }
                self.put(g);
                return;
            }
            Gather::Charm => {
                for _ in 0..g.per(30.0 + 30.0 * c, dt) {
                    let a = g.f() * TAU;
                    let p = hand + Vec3::new(a.cos() * 0.55, g.r(0.4), a.sin() * 0.55);
                    self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.5, a.cos()) * 1.4).life(0.5).size(0.1, 0.02).col(if g.chance(0.5) { PINK } else { [1.0, 0.85, 0.95] }));
                }
                if g.chance(5.0 * dt) {
                    self.spawn(Mark::new(RUNE, hand + g.v(0.4)).vel(up(0.4)).life(0.7).size(0.14, 0.2).col(PINK));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.5 * c, 0.5 + 0.5 * c).col([1.0, 0.45, 0.85]).alpha(0.2));
            }
            Gather::Starfall => {
                // starlight falling into the hands from high above
                for _ in 0..g.per(20.0 + 20.0 * c, dt) {
                    let from = hand + Vec3::new(g.r(1.2), 4.0 + 2.0 * g.f(), g.r(1.2));
                    let t = 0.45;
                    self.spawn(Mark::new(MOTE, from).vel((hand - from) / t).life(t).size(0.09, 0.14).col(STARLIGHT));
                }
                if g.chance(10.0 * dt) {
                    self.spawn(Mark::new(SHARD, hand + g.v(0.3)).vel(g.v(1.5)).life(0.35).size(0.05, 0.02).col([0.85, 0.75, 1.0]));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.7 * c, 0.5 + 0.7 * c).col([0.8, 0.75, 1.0]).alpha(0.22));
            }
            Gather::Moonlight => {
                for _ in 0..g.per(16.0 + 16.0 * c, dt) {
                    let d = Vec3::new(g.r(1.0), g.r(0.6), g.r(1.0)).normalize_or(Vec3::Y);
                    let far = 1.0 + 0.6 * g.f();
                    let t = 0.8;
                    self.spawn(Mark::new(MOTE, hand + d * far).vel(-d * far / t).life(t).size(0.05, 0.12).col(MOONLIGHT));
                }
                self.spawn(Mark::new(MOTE, hand).life(dt * 1.5 + 0.02).size(0.2 + 0.3 * c, 0.3).col([0.85, 0.92, 1.0]).rot(k * 2.0));
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.7 + 0.9 * c, 0.7 + 0.9 * c).col([0.55, 0.7, 1.0]).alpha(0.22));
            }
            Gather::Crackle => {
                // (sparks leaping about the hands, and now and then an arc over them: Kettenblitz's violet and teal)
                let chain = ab == Ab::ChainLightning;
                for _ in 0..g.per(30.0 + 40.0 * c, dt) {
                    let col = if chain && g.chance(0.5) { TEAL } else if chain { VIOLET } else { ZAP };
                    self.spawn(Mark::new(SPARK, hand + g.v(0.25)).vel(g.v(4.0)).life(0.12).size(0.03, 0.01).col(col));
                }
                if g.chance((2.0 + 6.0 * c) * dt) {
                    let seed = g.u();
                    self.stroke(Stroke::new(StrokeKind::Crawl { at: hand - up(0.5), r: 0.35, low: 0.2, high: 0.8, many: 2 }, if chain { CHAIN_VIOLET } else { BOLT_BLUE }, seed).lasting(0.25));
                }
                let flick = 0.6 + 0.4 * (k * 37.0).sin().abs();
                let glow = if chain { [0.6, 0.55, 1.0] } else { [0.55, 0.75, 1.0] };
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.6 * c, 0.5 + 0.6 * c).col(glow).alpha(0.3 * flick));
            }
            Gather::Tide => {
                // water rising round the caster in a spiral, to the hands
                for _ in 0..g.per(50.0 + 40.0 * c, dt) {
                    let a = g.f() * TAU + k * 9.0;
                    let d = lvl(a);
                    let h = g.f() * 1.6;
                    self.spawn(Mark::new(MOTE, feet + d * (0.9 - h * 0.2) + up(h)).vel(Vec3::new(-d.z, 0.0, d.x) * 2.4 + up(1.4)).life(0.45).size(0.11, 0.03).col(if g.chance(0.3) { FOAM } else { WATER }));
                }
                if g.chance(4.0 * dt) {
                    self.spawn(Mark::new(PUFF, feet + g.disc(0.8) + up(0.3)).vel(up(0.4)).life(1.0).size(0.3, 0.9).col([0.6, 0.85, 0.95]).alpha(0.22));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.5 * c, 0.5 + 0.5 * c).col([0.3, 0.75, 1.0]).alpha(0.2));
            }
            Gather::Seed => {
                for _ in 0..g.per(9.0 + 6.0 * c, dt) {
                    let a = g.f() * TAU;
                    let p = hand + Vec3::new(a.cos() * 0.7, g.r(0.3), a.sin() * 0.7);
                    let (rot, spin) = (g.f() * TAU, g.r(9.0));
                    self.spawn(Mark::new(LEAF, p).vel((hand - p) * 2.2 + Vec3::new(-a.sin(), 0.0, a.cos()) * 1.5).life(0.45).size(0.06, 0.03).col(LEAF_GREEN).rot(rot).spin(spin));
                }
                self.spawn(Mark::new(MOTE, hand).life(dt * 1.5 + 0.02).size(0.18 + 0.22 * c, 0.3).col(SPRING).rot(k * 6.0));
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.5 * c, 0.5 + 0.5 * c).col([0.5, 1.0, 0.3]).alpha(0.18));
            }
            Gather::Bloom => {
                for _ in 0..g.per(14.0, dt) {
                    let a = g.f() * TAU;
                    let p = feet + Vec3::new(a.cos() * 1.0, 0.4 + g.f() * 1.4, a.sin() * 1.0);
                    let (rot, spin) = (g.f() * TAU, g.r(6.0));
                    self.spawn(Mark::new(LEAF, p).vel(Vec3::new(-a.sin(), 0.5, a.cos()) * 1.3).life(0.8).size(0.07, 0.08).col(g.pick(&PETALS)).rot(rot).spin(spin));
                }
                for _ in 0..g.per(20.0, dt) {
                    self.spawn(Mark::new(MOTE, feet + g.disc(0.9) + up(0.1)).vel(up(1.2 + g.f())).life(0.7).size(0.08, 0.02).col(SPRING));
                }
            }
            Gather::Gale => {
                for _ in 0..g.per(40.0, dt) {
                    let a = g.f() * TAU;
                    let p = hand + Vec3::new(a.cos() * 0.6, g.r(0.3), a.sin() * 0.6);
                    self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin(), 0.2, a.cos()) * 7.0).life(0.18).size(0.03, 0.0225).col([0.9, 1.0, 0.85]).alpha(0.55).rot(30.0));
                }
                if g.chance(8.0 * dt) {
                    let a = g.f() * TAU;
                    let (rot, spin) = (g.f() * TAU, g.r(9.0));
                    self.spawn(Mark::new(LEAF, hand + lvl(a) * 0.6).vel(Vec3::new(-a.sin(), 0.4, a.cos()) * 4.0).life(0.5).size(0.06, 0.06).col(LEAF_GREEN).rot(rot).spin(spin));
                }
            }
            Gather::Spirit => {
                // spirit light rising out of the ground before the caster, where the beast will come
                let at = feet + (hand - feet).with_y(0.0).normalize_or(Vec3::Z) * 2.4;
                let col = if ab == Ab::SpiritBear { BEAR_SPIRIT } else { SPIRIT };
                for _ in 0..g.per(25.0 + 35.0 * c, dt) {
                    self.spawn(Mark::new(MOTE, at + g.disc(1.0 + 0.4 * c) + up(0.1)).vel(up(1.0 + 2.0 * c) + g.v(0.2)).life(0.8).size(0.1, 0.03).col(col));
                }
                self.spawn(Mark::new(POOL, at + up(0.05)).life(dt * 1.5 + 0.02).size(1.2 * c + 0.3, 1.2 * c + 0.3).col(col).alpha(0.25));
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5, 0.5).col(col).alpha(0.18));
            }
            Gather::Gloom => {
                for _ in 0..g.per(8.0 + 6.0 * c, dt) {
                    let d = Vec3::new(g.r(1.0), g.r(0.5), g.r(1.0)).normalize_or(Vec3::Y);
                    let t = 0.6;
                    self.spawn(Mark::new(PUFF, hand + d * 0.9).vel(-d * 0.9 / t + Vec3::new(-d.z, 0.0, d.x) * 1.5).life(t).size(0.35, 0.12).col(SHADE).alpha(0.6));
                }
                for _ in 0..g.per(20.0 + 20.0 * c, dt) {
                    let a = g.f() * TAU;
                    self.spawn(Mark::new(SPARK, hand + lvl(a) * 0.35 + up(g.r(0.2))).vel(Vec3::new(-a.sin(), 0.3, a.cos()) * 2.5).life(0.3).size(0.03, 0.01).col(VIOLET));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.5 * c, 0.5 + 0.5 * c).col([0.45, 0.12, 0.8]).alpha(0.22));
            }
            Gather::Grave => {
                let at = feet + (hand - feet).with_y(0.0).normalize_or(Vec3::Z) * 2.0;
                for _ in 0..g.per(10.0 + 20.0 * c, dt) {
                    self.spawn(Mark::new(SHARD, at + g.disc(0.9)).vel(up(2.5 + 3.0 * g.f()) + g.v(0.6)).life(0.35).size(0.05, 0.02).col(BONE).grav(-12.0));
                }
                for _ in 0..g.per(20.0 * c, dt) {
                    self.spawn(Mark::new(FLAME, at + g.disc(0.8)).vel(up(1.0 + g.f())).life(0.4).size(0.15, 0.3).col(GHOST_FIRE).alpha(0.7));
                }
                self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5, 0.5).col([0.4, 1.0, 0.6]).alpha(0.15));
            }
            Gather::Aim => {
                // the bow drawn: lines of air drawn in to the arrow's point, and its point a star
                for _ in 0..g.per(30.0 + 40.0 * c, dt) {
                    let d = Vec3::new(g.r(1.0), g.r(0.5), g.r(1.0)).normalize_or(Vec3::X);
                    let far = 1.2 + 0.6 * g.f();
                    let sp = 6.0;
                    self.spawn(Mark::new(STREAK, hand + d * far).vel(-d * sp).life(far / sp).size(0.018, 0.015).col([1.0, 0.97, 0.88]).alpha(0.5).rot(16.0));
                }
                self.spawn(Mark::new(MOTE, hand).life(dt * 1.5 + 0.02).size(0.1 + 0.35 * c * c, 0.3).col([1.0, 0.95, 0.8]).rot(k * 3.0));
            }
            Gather::Ancestors => {
                for _ in 0..g.per(26.0, dt) {
                    let a = g.f() * TAU;
                    let p = feet + Vec3::new(a.cos() * 1.3, 0.2 + g.f() * 2.0, a.sin() * 1.3);
                    self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.8, a.cos()) * 1.0).life(0.9).size(0.08, 0.02).col(GOLD));
                }
                if g.chance(4.0 * dt) {
                    let a = g.f() * TAU;
                    self.spawn(Mark::new(RUNE, feet + lvl(a) * 1.3 + up(1.2)).vel(Vec3::new(-a.sin(), 0.3, a.cos())).life(1.0).size(0.2, 0.22).col(GOLD).alpha(0.8));
                }
            }
        }
        self.put(g);
        // (and for all of them, the light of the air drawn in)
        if look.gather != Gather::None {
            let mut g = self.g();
            for _ in 0..g.per(14.0 + 16.0 * c, dt) {
                let d = Vec3::new(g.r(1.0), g.r(0.7), g.r(1.0)).normalize_or(Vec3::Y);
                let far = 0.9 + 0.7 * g.f();
                let sp = 2.6 + 2.0 * c;
                let col = super::spells::palette(school).1;
                self.spawn(Mark::new(MOTE, hand + d * far).vel(-d * sp).life(far / sp).size(0.03, 0.1).col(col).alpha(0.8));
            }
            self.put(g);
        }
    }
}

// ------------------------------------------------------------------------------------------------ in flight

/// The line a bolt of this ability draws behind it: colour, how wide, how long it stays (None: as its school's).
pub fn tracer(ab: Ab, big: f32) -> Option<(Vec3, f32, f32)> {
    Some(match ab {
        Ab::Pyroblast => (Vec3::new(2.6, 1.6, 0.6), 0.3, 0.22),
        Ab::LavaBurst => (Vec3::new(1.6, 0.35, 0.05), 0.2, 0.25),
        Ab::ArcaneMissiles => (Vec3::new(1.8, 0.7, 1.7), 0.06, 0.14),
        Ab::Wrath => (Vec3::new(0.9, 1.8, 0.4), 0.08, 0.16),
        Ab::Starfire => (Vec3::new(2.2, 1.9, 1.2), 0.14, 0.3),
        Ab::Starsurge => (Vec3::new(1.3, 1.0, 2.6), 0.22, 0.3),
        Ab::ShadowBolt => (Vec3::new(0.9, 0.25, 1.5), 0.12, 0.2),
        Ab::ShieldThrow => (Vec3::new(2.3, 1.9, 0.9), 0.1, 0.12),
        Ab::BallLightning => (Vec3::new(1.0, 1.4, 2.6), 0.18, 0.15),
        Ab::AimedShot => (Vec3::new(2.5, 2.2, 1.5), 0.11, 0.22),
        // (a short gold needle: wide enough to be seen at the length of a fight, gone almost at once behind it)
        Ab::QuickShot => (Vec3::new(2.6, 1.9, 0.7), 0.06, 0.07),
        Ab::KillShot => (Vec3::new(2.6, 0.35, 0.3), 0.13, 0.25),
        Ab::MultiShot => (Vec3::new(1.1, 1.7, 2.6), 0.065, 0.12),
        Ab::SerpentSting => (Vec3::new(1.0, 2.0, 0.3), 0.06, 0.18),
        Ab::ShadowArrow => (Vec3::new(1.1, 0.35, 1.9) * (0.5 + 0.5 * big), 0.1, 0.22),
        Ab::SearingTotem => (Vec3::new(2.4, 0.8, 0.2), 0.08, 0.12),
        _ => return None,
    })
}

impl MagicFx {
    /// A bolt of `ab` in flight, each frame (as [`MagicFx::flight`]). False: it has no flight of its own.
    #[allow(clippy::too_many_arguments)]
    pub fn bolt_flight(&mut self, ab: Ab, p: Vec3, v: Vec3, age: f32, dt: f32, big: f32) -> bool {
        let mut g = self.g();
        let dir = v.normalize_or(Vec3::Z);
        let side = across(dir);
        let upv = dir.cross(side).normalize_or(Vec3::Y);
        let grow = (0.25 + age * 3.0).min(1.0);
        match ab {
            Ab::Pyroblast => {
                // a small sun: a white heart, flames going round it, a column of black smoke behind
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.9 * grow, 0.6).col(WHITE_HOT).rot(age * 4.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(2.2, 2.2).col([1.0, 0.7, 0.35]).alpha(0.45));
                for i in 0..g.n(5.0) {
                    let a = age * 14.0 + i as f32 * TAU / 5.0 + g.r(0.3);
                    let o = (side * a.cos() + upv * a.sin()) * 0.75 * grow;
                    let t = (side * -a.sin() + upv * a.cos()) * 5.0;
                    self.spawn(Mark::new(FLAME, p + o).vel(t + v * 0.3).life(0.2).size(0.35, 0.5));
                }
                for _ in 0..g.per(110.0, dt) {
                    self.spawn(Mark::new(FLAME, p + g.v(0.4)).vel(v * 0.1 + g.v(0.8) + up(0.6)).life(0.3 + 0.2 * g.f()).size(0.35 * grow, 0.6 * grow));
                }
                for _ in 0..g.per(26.0, dt) {
                    self.spawn(Mark::new(PUFF, p - dir * 0.6 + g.v(0.3)).vel(up(0.9) + g.v(0.3)).life(1.6).size(0.4, 1.8).col(SMOKE).alpha(0.4).wind(0.7).drag(0.4));
                }
                if g.chance(25.0 * dt) {
                    self.spawn(Mark::new(SPARK, p).vel(g.v(4.0)).life(0.6).size(0.04, 0.012).col([1.0, 0.75, 0.3]).grav(-5.0));
                }
            }
            Ab::LavaBurst => {
                // molten rock: a dark heart, dark flames, glowing drops falling off it, smoke
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.4 * grow, 0.4).col([1.0, 0.45, 0.15]).rot(age * 3.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.3, 1.3).col([1.0, 0.25, 0.04]).alpha(0.45));
                for _ in 0..g.per(80.0, dt) {
                    self.spawn(Mark::new(FLAME, p + g.v(0.2)).vel(v * 0.08 + g.v(0.5) + up(0.3)).life(0.25).size(0.3 * grow, 0.4 * grow).col([1.0, 0.5, 0.42]));
                }
                for _ in 0..g.per(24.0, dt) {
                    self.spawn(Mark::new(SPARK, p + g.v(0.15)).vel(v * 0.2 + g.v(1.0)).life(0.8).size(0.05, 0.025).col(LAVA).grav(-11.0));
                }
                for _ in 0..g.per(16.0, dt) {
                    self.spawn(Mark::new(PUFF, p - dir * 0.3).vel(up(0.5) + g.v(0.3)).life(1.1).size(0.25, 1.0).col([0.08, 0.06, 0.06]).alpha(0.45).wind(0.6));
                }
            }
            Ab::ArcaneMissiles => {
                // a dart of pink light, its sparks winding round the way it goes
                let a = age * 28.0;
                let o = (side * a.cos() + upv * a.sin()) * 0.22;
                for _ in 0..g.per(90.0, dt) {
                    self.spawn(Mark::new(MOTE, p + o + g.v(0.03)).vel(o * 2.0).life(0.32).size(0.08, 0.02).col(if g.chance(0.6) { PINK } else { [0.75, 0.6, 1.0] }));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.6, 0.4).col([1.0, 0.7, 1.0]).rot(age * 9.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.4, 1.4).col([0.9, 0.35, 1.0]).alpha(0.4));
            }
            Ab::Wrath => {
                // a seed of green light turning, two leaves going round it
                for i in 0..2 {
                    let a = age * 16.0 + i as f32 * PI;
                    let o = (side * a.cos() + upv * a.sin()) * 0.3;
                    if g.chance(40.0 * dt) {
                        let (rot, spin) = (a, 12.0);
                        self.spawn(Mark::new(LEAF, p + o).vel(o * 3.0 - v * 0.05).life(0.45).size(0.07, 0.04).col(LEAF_GREEN).rot(rot).spin(spin));
                    }
                }
                for _ in 0..g.per(50.0, dt) {
                    self.spawn(Mark::new(MOTE, p + g.v(0.1)).vel(g.v(0.5)).life(0.4).size(0.07, 0.02).col(SPRING));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.42 * grow, 0.3).col([0.8, 1.0, 0.5]).rot(age * 12.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.0, 1.0).col([0.45, 1.0, 0.25]).alpha(0.3));
            }
            Ab::Starfire => {
                // a golden star, turning slowly, leaving sparkles that hang in the air behind it
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.75 * grow, 0.5).col([1.0, 0.93, 0.7]).rot(age * 2.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.6, 1.6).col([1.0, 0.8, 0.45]).alpha(0.4));
                for _ in 0..g.per(45.0, dt) {
                    self.spawn(Mark::new(MOTE, p + g.v(0.35)).vel(g.v(0.15)).life(0.6 + 0.4 * g.f()).size(0.09, 0.02).col(if g.chance(0.5) { [1.0, 0.9, 0.6] } else { STARLIGHT }));
                }
            }
            Ab::Starsurge => {
                // a comet: a blue-violet head and a long tail of shards behind it
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.5 * grow, 0.4).col([0.85, 0.85, 1.0]).rot(age * 8.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.4, 1.4).col([0.5, 0.45, 1.0]).alpha(0.45));
                for _ in 0..g.per(70.0, dt) {
                    self.spawn(Mark::new(SHARD, p + g.v(0.12)).vel(-v * 0.15 + g.v(0.6)).life(0.35).size(0.06, 0.02).col(if g.chance(0.5) { [0.6, 0.55, 1.0] } else { STARLIGHT }));
                }
                for _ in 0..g.per(30.0, dt) {
                    self.spawn(Mark::new(STREAK, p - dir * 0.4).vel(-v * 0.3).life(0.3).size(0.03, 0.01).col([0.6, 0.55, 1.0]).alpha(0.7).rot(25.0));
                }
            }
            Ab::ShadowBolt => {
                // a dark orb: smoke darker than smoke pouring off it, violet sparks winding round it
                for _ in 0..g.per(34.0, dt) {
                    self.spawn(Mark::new(PUFF, p + g.v(0.15)).vel(-v * 0.05 + g.v(0.4)).life(0.7).size(0.4, 0.9).col(SHADE).alpha(0.65).drag(1.2));
                }
                let a = age * 20.0;
                for i in 0..2 {
                    let a = a + i as f32 * PI;
                    let o = (side * a.cos() + upv * a.sin()) * 0.35;
                    self.spawn(Mark::new(SPARK, p + o).vel(o * 4.0).life(0.25).size(0.035, 0.012).col(VIOLET));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.3, 0.3).col([0.7, 0.4, 1.0]).rot(age * 5.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.1, 1.1).col([0.4, 0.1, 0.75]).alpha(0.35));
            }
            Ab::ShieldThrow => {
                // the shield turning as it flies: a ring of gold going round, a glint of steel
                for i in 0..g.n(10.0) {
                    let a = age * 30.0 + i as f32 * TAU / 10.0;
                    let o = (side * a.cos() + dir * a.sin()) * 0.7;
                    let t = (side * -a.sin() + dir * a.cos()) * 18.0;
                    self.spawn(Mark::new(STREAK, p + o).vel(t).life(0.07).size(0.045, 0.04).col(GOLD).alpha(0.85).rot(10.0));
                }
                for _ in 0..g.per(40.0, dt) {
                    self.spawn(Mark::new(MOTE, p + g.v(0.3)).vel(g.v(0.5)).life(0.4).size(0.1, 0.02).col(GOLD));
                }
                self.spawn(Mark::new(MOTE, p + upv * 0.1).life(0.05).size(0.6, 0.4).col(STEEL_C).rot(age * 20.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.8, 1.8).col([1.0, 0.85, 0.45]).alpha(0.35));
            }
            Ab::BallLightning => {
                // crackling: sparks leaping from it, an arc over it now and then
                for _ in 0..g.per(80.0, dt) {
                    self.spawn(Mark::new(SPARK, p + g.v(0.3)).vel(g.v(5.0)).life(0.1).size(0.035, 0.01).col(ZAP));
                }
                if g.chance(7.0 * dt) {
                    let seed = g.u();
                    self.stroke(Stroke::new(StrokeKind::Crawl { at: p - up(0.6), r: 0.5, low: 0.2, high: 1.0, many: 3 }, BOLT_BLUE, seed).lasting(0.2));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.6 * grow, 0.4).col([0.85, 0.95, 1.0]).rot(age * 15.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.8, 1.8).col([0.45, 0.65, 1.0]).alpha(0.4));
            }
            Ab::QuickShot => {
                // a short gold needle with a bright head: no trail to speak of, only the flick of it
                self.spawn(Mark::new(STREAK, p - dir * 0.35).vel(v * 0.97).life(0.08).size(0.06, 0.05).col([1.0, 0.82, 0.38]).alpha(0.95).rot(13.0));
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.24, 0.2).col([1.0, 0.93, 0.62]).rot(age * 10.0));
                self.spawn(Mark::new(GLOW, p).life(0.06).size(0.7, 0.7).col([1.0, 0.78, 0.3]).alpha(0.3));
            }
            Ab::MultiShot => {
                // icy-blue: each arrow sheds the frost of its fletching as it goes, sparks peeling off to either side
                for _ in 0..g.per(26.0, dt) {
                    self.spawn(Mark::new(STREAK, p).vel(v * 0.9).life(0.12).size(0.05, 0.04).col([0.6, 0.85, 1.0]).alpha(0.6).rot(18.0));
                }
                for _ in 0..g.per(34.0, dt) {
                    let s = if g.chance(0.5) { 1.0 } else { -1.0 };
                    self.spawn(Mark::new(SPARK, p - dir * 0.3).vel(side * s * g.range(1.5, 3.0) + upv * g.r(1.0) - v * 0.04).life(0.28).size(0.06, 0.02).col([0.55, 0.85, 1.0]).drag(3.0));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.18, 0.15).col([0.8, 0.94, 1.0]));
            }
            Ab::AimedShot => {
                for _ in 0..g.per(70.0, dt) {
                    self.spawn(Mark::new(STREAK, p).vel(v * 0.9).life(0.14).size(0.055, 0.04).col([1.0, 0.95, 0.75]).alpha(0.55).rot(22.0));
                }
                // (rings of air left behind it as it goes)
                if g.chance(9.0 * dt) {
                    for i in 0..g.n(10.0) {
                        let a = i as f32 / 10.0 * TAU;
                        let o = side * a.cos() + upv * a.sin();
                        self.spawn(Mark::new(STREAK, p + o * 0.3).vel(o * 3.5).life(0.25).size(0.04, 0.03).col([1.0, 0.97, 0.88]).alpha(0.6).rot(8.0));
                    }
                }
                self.spawn(Mark::new(GLOW, p).life(0.06).size(0.6, 0.6).col([1.0, 0.9, 0.6]).alpha(0.2));
            }
            Ab::KillShot => {
                for _ in 0..g.per(60.0, dt) {
                    self.spawn(Mark::new(SPARK, p + g.v(0.06)).vel(g.v(0.8) - v * 0.05).life(0.35).size(0.035, 0.012).col(CRIMSON).drag(1.0));
                }
                self.spawn(Mark::new(MOTE, p).life(0.05).size(0.3, 0.2).col([1.0, 0.4, 0.35]));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(0.9, 0.9).col([1.0, 0.1, 0.08]).alpha(0.35));
            }
            Ab::SerpentSting => {
                // venom winding after it, dripping
                let a = age * 30.0;
                let o = side * a.sin() * 0.22 + upv * (a * 0.5).cos() * 0.08;
                for _ in 0..g.per(70.0, dt) {
                    self.spawn(Mark::new(MOTE, p + o + g.v(0.03)).vel(g.v(0.2)).life(0.5).size(0.13, 0.03).col(PLAGUE));
                }
                if g.chance(18.0 * dt) {
                    self.spawn(Mark::new(SPARK, p).vel(g.v(0.5)).life(0.6).size(0.04, 0.02).col([0.55, 1.0, 0.2]).grav(-9.0));
                }
                self.spawn(Mark::new(GLOW, p).life(0.06).size(0.6, 0.6).col([0.5, 1.0, 0.15]).alpha(0.22));
            }
            Ab::ShadowArrow => {
                // violet smoke left hanging behind it (thinner, a ghost of it, on its echo)
                for _ in 0..g.per(26.0 * (0.4 + 0.6 * big), dt) {
                    self.spawn(Mark::new(PUFF, p + g.v(0.08)).vel(g.v(0.3)).life(0.8).size(0.25, 0.7).col([0.16, 0.06, 0.26]).alpha(0.4 * (0.5 + 0.5 * big)).drag(1.5));
                }
                for _ in 0..g.per(30.0, dt) {
                    self.spawn(Mark::new(MOTE, p + g.v(0.06)).vel(g.v(0.4)).life(0.35).size(0.08, 0.02).col(VIOLET).alpha(0.5 + 0.5 * big));
                }
                self.spawn(Mark::new(GLOW, p).life(0.06).size(0.8, 0.8).col([0.55, 0.15, 0.95]).alpha(0.25 * (0.5 + 0.5 * big)));
            }
            Ab::SearingTotem => {
                // a spat gobbet of flame
                for _ in 0..g.per(70.0, dt) {
                    self.spawn(Mark::new(FLAME, p + g.v(0.08)).vel(v * 0.1 + g.v(0.4) + up(0.5)).life(0.22).size(0.2, 0.3));
                }
                self.spawn(Mark::new(GLOW, p).life(0.07).size(0.8, 0.8).col([1.0, 0.5, 0.12]).alpha(0.3));
            }
            _ => {
                self.put(g);
                return false;
            }
        }
        self.put(g);
        true
    }

    /// Where a bolt of `ab` lands (`dir` the way it came). False: it lands as its school does.
    pub fn bolt_hit(&mut self, ab: Ab, p: Vec3, dir: Vec3, scale: f32, crit: bool) -> bool {
        let mut g = self.g();
        let foot = p - up(1.0);
        let k = if crit { 1.3 } else { 1.0 };
        match ab {
            Ab::Fireball => {
                self.put(g);
                self.burst(p, School::Fire, scale);
                return true;
            }
            Ab::Frostbolt => {
                self.put(g);
                self.burst(p, School::Frost, scale);
                let mut g = self.g();
                self.spray(&mut g, p, dir, 0.8, 16.0 * k, (6.0, 11.0), Mark::new(SHARD, p).life(0.4).size(0.07, 0.03).col(ICE).grav(-8.0).drag(1.0));
                self.put(g);
                return true;
            }
            Ab::Pyroblast => {
                // a white flash, and a moment later the sun breaks open
                self.glow(p, 3.0, 6.0, 0.2, WHITE_HOT, 0.8);
                self.flash(p, LinearRgba::rgb(2.4, 2.0, 1.4), 600_000.0, 16.0, 0.3);
                self.spray(&mut g, p, Vec3::Y, 1.0, 40.0, (6.0, 14.0), Mark::new(SHARD, p).life(0.3).size(0.06, 0.02).col(WHITE_HOT).drag(2.0));
                self.put(g);
                self.after(0.12, move |m| {
                    m.fire_burst(p, 1.0);
                    m.ground_ring(foot, 0.5, 6.5, 0.7, [1.0, 0.55, 0.15], 0.9);
                    m.ground_ring(foot, 0.3, 4.0, 0.9, [1.0, 0.85, 0.55], 0.6);
                });
                return true;
            }
            Ab::LavaBurst => {
                // molten rock splashed out: glowing drops arcing down, stones, black smoke, a pool of it left cooling
                self.spray(&mut g, p, Vec3::Y, 0.9, 80.0 * k, (5.0, 11.0), Mark::new(SPARK, p).life(1.1).size(0.08, 0.035).col(LAVA).grav(-14.0).drag(0.2));
                self.spray(&mut g, p, Vec3::Y, 0.7, 60.0, (2.0, 7.0), Mark::new(FLAME, p).life(0.5).size(0.55, 1.0).col([1.0, 0.55, 0.45]).drag(2.0));
                self.spray(&mut g, foot + up(0.2), Vec3::Y, 0.15, 30.0, (5.0, 9.0), Mark::new(FLAME, p).life(0.45).size(0.4, 0.8).col([1.0, 0.5, 0.4]).drag(1.0));
                self.debris(&mut g, foot, 24.0, 5.0, ROCK, 0.13);
                for _ in 0..g.n(8.0) {
                    self.spawn(Mark::new(PUFF, p + g.v(0.4)).vel(up(1.4) + g.v(0.8)).life(2.0).size(0.6, 2.2).col([0.08, 0.06, 0.06]).alpha(0.5).wind(0.8).drag(0.5));
                }
                self.put(g);
                self.glow(p, 2.0, 4.0, 0.3, [1.0, 0.45, 0.1], 0.6);
                self.pool(foot, 2.4, 3.0, [1.0, 0.3, 0.04], 0.55);
                self.ground_ring(foot, 0.3, 3.2, 0.5, LAVA, 0.8);
                self.flash(p, LinearRgba::rgb(2.2, 0.7, 0.15), 400_000.0, 12.0, 0.5);
                self.mark_land(foot, 1.6, School::Fire, 0.6);
                self.shake(0.2);
                return true;
            }
            Ab::ArcaneMissiles => {
                self.spawn(Mark::new(RUNE, p).vel(up(1.2) + g.v(0.6)).life(0.6).size(0.22, 0.1).col(PINK).spin(g.r(4.0)));
                self.spray(&mut g, p, -dir, 1.0, 20.0, (2.0, 5.0), Mark::new(MOTE, p).life(0.4).size(0.12, 0.02).col(PINK).drag(2.0));
                self.put(g);
                self.glow(p, 1.0, 2.4, 0.22, [1.0, 0.5, 1.0], 0.5);
                self.ground_ring(foot, 0.2, 1.8, 0.35, PINK, 0.6);
                self.flash(p, LinearRgba::rgb(1.6, 0.6, 2.0), 120_000.0, 6.0, 0.25);
                return true;
            }
            Ab::Wrath => {
                self.put(g);
                self.nature_burst(p, 0.15);
                let mut g = self.g();
                self.spray(&mut g, p, Vec3::Y, 1.0, 18.0, (4.0, 8.0), Mark::new(SHARD, p).life(0.35).size(0.05, 0.02).col([0.6, 1.0, 0.3]).drag(1.5));
                self.put(g);
                return true;
            }
            Ab::Starfire => {
                // a star bursting: rays of gold and white all round, and a moon written in the air an instant
                self.star_rays(&mut g, p, 10, 9.0, [1.0, 0.9, 0.6], 0.05, 0.35);
                self.spray(&mut g, p, Vec3::Y, 1.0, 40.0 * k, (2.0, 5.0), Mark::new(MOTE, p).life(0.8).size(0.14, 0.03).col([1.0, 0.92, 0.65]).drag(1.6));
                self.put(g);
                self.glow(p, 2.5, 5.0, 0.3, [1.0, 0.9, 0.6], 0.6);
                self.pool(foot, 2.4, 1.6, [1.0, 0.85, 0.5], 0.4);
                let cam_free = Transform::from_translation(p).looking_to(Vec3::Y, Vec3::Z);
                self.seal(Seal::new(School::Arcane, 1.6, 0.1, 0.6).style(style::MOON).colour(bright([1.0, 0.85, 0.55], 1.8)).spin(1.0).fade(0.3), cam_free);
                self.flash(p, LinearRgba::rgb(2.2, 1.9, 1.2), 350_000.0, 12.0, 0.4);
                self.shake(0.12);
                return true;
            }
            Ab::Starsurge => {
                // shards of blue starlight driven on through, a ring going out over the ground
                self.spray(&mut g, p, dir, 0.6, 50.0 * k, (6.0, 13.0), Mark::new(SHARD, p).life(0.45).size(0.07, 0.025).col([0.65, 0.6, 1.0]).drag(1.5));
                for _ in 0..g.n(6.0) {
                    self.spawn(Mark::new(RUNE, p + g.v(0.4)).vel(g.v(1.5) + up(1.0)).life(0.7).size(0.24, 0.1).col([0.7, 0.6, 1.0]).drag(1.5));
                }
                self.put(g);
                self.ground_ring(foot, 0.4, 4.5, 0.6, [0.55, 0.5, 1.0], 0.8);
                self.glow(p, 2.0, 4.5, 0.25, [0.6, 0.55, 1.0], 0.6);
                self.seal(Seal::new(School::Arcane, 2.2, 0.08, 0.7).on_ground().style(style::STAR).sides(5.0).colour(Vec3::new(1.0, 0.9, 2.2)).spin(2.0).fade(0.4), Transform::from_translation(foot));
                self.flash(p, LinearRgba::rgb(1.2, 1.0, 2.6), 350_000.0, 12.0, 0.4);
                self.shake(0.15);
                return true;
            }
            Ab::ShadowBolt => {
                // it falls in on itself first (the light round it drawn in), then breaks
                for _ in 0..g.n(30.0) {
                    let d = g.v(1.0).normalize_or(Vec3::Y);
                    let far = 1.4 + 0.4 * g.f();
                    self.spawn(Mark::new(MOTE, p + d * far).vel(-d * far / 0.15).life(0.15).size(0.1, 0.03).col(VIOLET));
                }
                self.put(g);
                self.glow(p, 1.5, 0.3, 0.15, [0.4, 0.1, 0.8], 0.6);
                self.after(0.14, move |m| {
                    m.shadow_burst(p, 0.4);
                    m.ground_ring(foot, 0.3, 3.0, 0.6, [0.55, 0.2, 0.95], 0.7);
                    m.stain(foot, 1.3, 3.0, [0.05, 0.02, 0.07], 0.6);
                });
                return true;
            }
            Ab::ShieldThrow => {
                // the clang of it: a star of gold, sparks of steel
                self.star_rays(&mut g, p, 6, 7.0, GOLD, 0.045, 0.2);
                self.spray(&mut g, p, -dir, 0.9, 26.0, (3.0, 8.0), Mark::new(SPARK, p).life(0.45).size(0.045, 0.012).col(STEEL_C).grav(-9.0).drag(0.8));
                self.put(g);
                self.glow(p, 1.2, 2.6, 0.18, [1.0, 0.85, 0.5], 0.6);
                self.flash(p, LinearRgba::rgb(2.2, 1.8, 0.9), 150_000.0, 8.0, 0.25);
                return true;
            }
            Ab::AimedShot => {
                // the arrow drives on through: a spray of sparks the way it went, and a puff of dust
                self.spray(&mut g, p, dir, 0.5, 30.0 * k, (6.0, 12.0), Mark::new(SPARK, p).life(0.4).size(0.045, 0.012).col([1.0, 0.92, 0.65]).grav(-7.0).drag(0.7));
                self.put(g);
                self.blow(p, 0.4);
                self.glow(p, 1.4, 3.2, 0.25, [1.0, 0.9, 0.6], 0.5);
                self.ground_ring(foot, 0.3, 2.6, 0.45, [1.0, 0.92, 0.7], 0.8);
                return true;
            }
            Ab::QuickShot => {
                // a gold flick where it bites: a small star of four, sparks, a ring a pace and a half across
                self.star_rays(&mut g, p, 4, 7.0, [1.0, 0.85, 0.45], 0.05, 0.16);
                self.spray(&mut g, p, -dir, 0.8, 12.0 * k, (3.0, 7.0), Mark::new(SPARK, p).life(0.3).size(0.06, 0.02).col([1.0, 0.82, 0.4]).grav(-8.0).drag(0.8));
                self.put(g);
                self.spawn(Mark::new(MOTE, p).life(0.16).size(0.7 * k, 0.1).col([1.0, 0.9, 0.6]).rot(0.4));
                self.glow(p, 0.8, 1.6, 0.16, [1.0, 0.75, 0.3], 0.45);
                self.ground_ring(foot, 0.2, 1.5, 0.35, [1.0, 0.8, 0.4], 0.85);
                return true;
            }
            Ab::MultiShot => {
                self.spray(&mut g, p, -dir, 0.9, 18.0, (2.0, 6.0), Mark::new(SPARK, p).life(0.35).size(0.06, 0.02).col([0.6, 0.86, 1.0]).grav(-6.0));
                // (each arrow scores the ground behind its foe, a short bright scratch the way it flew)
                let flat = dir.with_y(0.0).normalize_or(Vec3::Z);
                let off = across(flat) * g.r(0.3);
                self.crack(&mut g, foot - flat * 0.2 + off, flat, 1.8, [0.55, 0.85, 1.0], 0.07, 0.7);
                self.put(g);
                self.glow(p, 0.9, 2.0, 0.2, [0.6, 0.85, 1.0], 0.45);
                self.ground_ring(foot, 0.2, 1.6, 0.35, [0.6, 0.86, 1.0], 0.7);
                return true;
            }
            Ab::KillShot => {
                // a crimson burst, the line of it drawn on through the foe
                self.spray(&mut g, p, dir, 0.7, 50.0 * k, (5.0, 12.0), Mark::new(SPARK, p).life(0.6).size(0.055, 0.015).col(CRIMSON).grav(-9.0).drag(0.6));
                self.along(&mut g, p, p + dir * 3.0, 20.0, 0.05, dir * 20.0, 0.5, Mark::new(STREAK, p).life(0.2).size(0.03, 0.02).col([1.0, 0.3, 0.25]).alpha(0.8).rot(30.0));
                self.put(g);
                self.blow(p, 0.6);
                self.glow(p, 1.6, 3.6, 0.25, [1.0, 0.15, 0.1], 0.6);
                self.ground_ring(foot, 0.3, 2.5, 0.5, CRIMSON, 0.7);
                self.flash(p, LinearRgba::rgb(2.4, 0.4, 0.3), 250_000.0, 10.0, 0.35);
                return true;
            }
            Ab::SerpentSting => {
                // venom splashed: green drops falling, a breath of it
                self.spray(&mut g, p, Vec3::Y, 1.0, 22.0, (2.0, 5.0), Mark::new(SPARK, p).life(0.8).size(0.05, 0.025).col([0.55, 1.0, 0.2]).grav(-10.0));
                for _ in 0..g.n(4.0) {
                    self.spawn(Mark::new(PUFF, p + g.v(0.3)).vel(g.v(0.5) + up(0.3)).life(1.2).size(0.3, 1.0).col(PLAGUE_SMOKE).alpha(0.4).drag(1.0));
                }
                self.put(g);
                self.glow(p, 1.0, 2.4, 0.3, [0.6, 1.0, 0.2], 0.45);
                self.ground_ring(foot, 0.3, 2.0, 0.5, PLAGUE, 0.6);
                self.stain(foot, 0.9, 4.0, [0.14, 0.2, 0.04], 0.55);
                return true;
            }
            Ab::ShadowArrow => {
                // (a burst of dark round the foe, a violet ring under it; its echo the same, fainter)
                let k = if scale < 0.5 { 0.6 } else { 1.0 };
                self.ring_of(&mut g, p, 14.0 * k, 0.3, 3.5, 0.2, Mark::new(PUFF, p).life(1.0).size(0.5, 1.5).col(SHADE).alpha(0.55).drag(1.5));
                self.spray(&mut g, p, -dir, 1.0, 26.0 * k, (2.0, 7.0), Mark::new(SPARK, p).life(0.5).size(0.05, 0.014).col(VIOLET).grav(-4.0));
                for _ in 0..g.n(3.0 * k) {
                    self.spawn(Mark::new(RUNE, p + g.v(0.4)).vel(up(1.2) + g.v(0.6)).life(0.7).size(0.24, 0.1).col(VIOLET).drag(1.2));
                }
                self.put(g);
                self.glow(p, 1.4, 3.0, 0.3, [0.5, 0.15, 0.9], 0.5 * k);
                self.ground_ring(foot, 0.3, 2.6, 0.5, VIOLET, 0.7 * k);
                return true;
            }
            Ab::SearingTotem => {
                self.put(g);
                self.fire_burst(p, 0.05);
                return true;
            }
            _ => {}
        }
        self.put(g);
        false
    }
}

// ------------------------------------------------------------------------------------------------ on the ground, ticking

impl MagicFx {
    /// A ground effect of `ab` striking (its `n`th time).
    pub fn ground_tick(&mut self, ab: Ab, c: Vec3, r: f32, scale: f32, n: u32) {
        let mut g = self.g();
        match ab {
            Ab::Flamestrike => {
                // the column of fire (see `flamestrike_fall`) bursting over the ground
                self.put(g);
                self.blast(c, r, School::Fire, scale);
                self.ground_ring(c, 0.6, r * 1.1, 0.6, [1.0, 0.6, 0.2], 0.9);
                self.fire_pillar(c, 3.0, r * 0.3);
                return;
            }
            Ab::Hurricane => {
                // a tornado over the circle: wind and leaves going round and up, dust off the ground
                let k = 0.8 + 0.2 * (n % 2) as f32;
                self.swirl(&mut g, c, 110.0 * k, (0.5, r * 0.8), (0.2, 4.5), 10.0, 2.5, 2.0, Mark::new(STREAK, c).life(0.9).size(0.05, 0.045).col([0.9, 1.0, 0.88]).alpha(0.8).rot(45.0));
                for _ in 0..g.n(40.0 * k) {
                    let a = g.f() * TAU;
                    let rr = 0.6 + r * 0.7 * g.f();
                    let (rot, spin) = (g.f() * TAU, g.r(12.0));
                    let col = if g.chance(0.2) { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.6, 0.12] };
                    self.spawn(Mark::new(LEAF, c + lvl(a) * rr + up(0.3 + g.f() * 3.0)).vel(Vec3::new(-a.sin(), 0.0, a.cos()) * 8.0 + up(2.0 + 2.0 * g.f())).life(1.2).size(0.14, 0.16).col(col).grav(-1.0).drag(0.4).rot(rot).spin(spin));
                }
                self.swirl(&mut g, c, 10.0, (0.5, r * 0.6), (0.2, 0.8), 6.0, 0.8, 0.5, Mark::new(PUFF, c).life(1.2).size(0.5, 1.6).col(DUST).alpha(0.3).drag(1.0));
                self.put(g);
                self.ground_ring(c, r * 0.2, r, 0.9, [0.75, 1.0, 0.7], 0.45);
                return;
            }
            Ab::PlagueCloud => {
                // the plague rolling low over its circle: sickly smoke, bubbles rising, drops
                for _ in 0..g.n(14.0) {
                    let p = c + g.disc(r * 0.85) + up(0.3 + g.f() * 0.8);
                    let a = g.f() * TAU;
                    self.spawn(Mark::new(PUFF, p).vel(lvl(a) * 0.6 + up(0.15)).life(2.4).size(1.1, 3.0).col(PLAGUE_SMOKE).alpha(0.38).drag(0.6).wind(0.3));
                }
                for _ in 0..g.n(36.0) {
                    self.spawn(Mark::new(MOTE, c + g.disc(r * 0.9) + up(0.1)).vel(up(0.6 + g.f())).life(1.3).size(0.15, 0.04).col(PLAGUE));
                }
                self.put(g);
                if n <= 1 {
                    self.stain(c, r * 0.8, 8.0, [0.14, 0.2, 0.04], 0.55);
                }
                self.pool(c, r * 0.7, 1.2, [0.5, 0.8, 0.1], 0.2);
                self.ground_ring(c, 0.5, r, 1.0, PLAGUE, 0.45);
                return;
            }
            Ab::StarShards => {
                // a star landing: shards of starlight in the shape of a star, a ring, sparkles left hanging
                self.star_rays(&mut g, c + up(0.4), 5, 10.0, STARLIGHT, 0.05, 0.3);
                self.spray(&mut g, c + up(0.3), Vec3::Y, 0.9, 36.0, (5.0, 11.0), Mark::new(SHARD, c).life(0.5).size(0.07, 0.025).col([0.8, 0.75, 1.0]).grav(-6.0).drag(1.0));
                for _ in 0..g.n(24.0) {
                    self.spawn(Mark::new(MOTE, c + g.disc(r * 0.8) + up(0.2 + g.f())).vel(g.v(0.2)).life(1.0 + 0.6 * g.f()).size(0.08, 0.02).col(STARLIGHT));
                }
                self.put(g);
                self.ground_ring(c, 0.3, r, 0.5, [0.8, 0.75, 1.0], 0.85);
                self.glow(c + up(0.6), 2.0, 4.5, 0.25, [0.85, 0.8, 1.0], 0.55);
                self.flash(c + up(1.0), LinearRgba::rgb(1.8, 1.6, 2.6), 250_000.0, 10.0, 0.35);
                self.shake(0.12);
                return;
            }
            Ab::CorpseExplosion => {
                self.put(g);
                self.ground_ring(c, 0.4, r, 0.5, [0.6, 1.0, 0.4], 0.5);
                return;
            }
            Ab::GroveAwakening => {
                self.put(g);
                self.ground_ring(c, 0.5, r, 0.8, SPRING, 0.6);
                return;
            }
            Ab::FeralCharge => {
                // the cat's bound ends in its claws: three marks raked across, leaves and dust thrown up
                let f = g.dir();
                self.put(g);
                let gold = Vec3::new(2.2, 1.9, 0.7);
                for k in 0..3 {
                    self.slash(c + up(1.0) + across(f) * (k as f32 - 1.0) * 0.18, f, 1.2, 1.25, 0.8, 0.22, gold, 0.05 + 0.02 * k as f32);
                }
                self.blow(c + up(0.9), 0.5);
                self.dust_ring(c, 2.0, 0.6);
                let mut g = self.g();
                self.debris(&mut g, c, 10.0, 3.0, LEAF_GREEN, 0.08);
                self.put(g);
                self.ground_ring(c, 0.3, 2.6, 0.5, [0.9, 1.0, 0.5], 0.6);
                return;
            }
            _ => {}
        }
        self.put(g);
        self.blast(c, r, ab_school(ab), scale);
    }
}

fn ab_school(ab: Ab) -> School {
    crate::data::abilities::def(ab).school
}

// ------------------------------------------------------------------------------------------------ the warrior

impl MagicFx {
    /// Heldenhafter Stoß: the blade brought straight down, a star where it bites, the ground split before the foe.
    pub fn heroic_strike(&mut self, from: Vec3, dir: Vec3, at: Vec3, foot: Vec3, crit: bool) {
        self.slash(from + up(0.2), dir, 1.9, 1.38, 1.05, 0.6, STEEL, 0.1);
        self.after(0.09, move |m| {
            let mut g = m.g();
            m.spawn(Mark::new(MOTE, at).life(0.25).size(if crit { 1.6 } else { 1.1 }, 0.2).col([1.0, 0.97, 0.88]).rot(0.4));
            m.spray(&mut g, at, Vec3::Y, 0.8, 26.0, (3.0, 8.0), Mark::new(SPARK, at).life(0.5).size(0.045, 0.012).col([1.0, 0.92, 0.7]).grav(-9.0).drag(0.6));
            // (the ground split under the blow, the cracks running out every way from it)
            m.crack(&mut g, foot - dir * 0.6, dir, if crit { 3.6 } else { 2.6 }, [1.0, 0.85, 0.55], 0.12, 0.9);
            let s = across(dir);
            m.crack(&mut g, foot, (s - dir * 0.6).normalize(), 1.8, [1.0, 0.85, 0.55], 0.1, 0.8);
            m.crack(&mut g, foot, (-s - dir * 0.6).normalize(), 1.8, [1.0, 0.85, 0.55], 0.1, 0.8);
            m.spray(&mut g, at + up(0.4), Vec3::Y, 0.35, 24.0, (5.0, 9.0), Mark::new(SPARK, at).life(0.6).size(0.05, 0.014).col([1.0, 0.9, 0.6]).grav(-10.0));
            m.debris(&mut g, foot, 8.0, 3.0, EARTH, 0.07);
            m.put(g);
            m.ground_ring(foot, 0.3, if crit { 3.6 } else { 2.8 }, 0.4, [1.0, 0.92, 0.7], 0.8);
            m.heavy_blow(at, crit, false);
        });
    }

    /// Sturmangriff going out: a furrow of dust thrown up along the way, from the start to the end, as the warrior goes.
    pub fn charge_go(&mut self, from: Vec3, to: Vec3, secs: f32) {
        let d = (to - from).with_y(0.0).normalize_or(Vec3::Z);
        for k in 0..6 {
            let t = k as f32 / 5.0;
            let p = from.lerp(to, t);
            self.after(t * secs, move |m| {
                let mut g = m.g();
                for s in [-1.0f32, 1.0] {
                    let side = across(d) * s;
                    m.spawn(Mark::new(PUFF, p + side * 0.5 + up(0.2)).vel(side * 2.4 + up(1.0) + d * 1.5).life(0.9 + 0.4 * g.f()).size(0.35, 1.2).col(DUST).alpha(0.32).drag(1.4));
                }
                m.debris(&mut g, p, 3.0, 2.5, EARTH, 0.06);
                m.put(g);
            });
        }
    }

    /// Spalten: one great flat sweep before the warrior, a fainter one after it, sparks flung off its edge and dust
    /// driven out in a fan.
    pub fn cleave(&mut self, from: Vec3, facing: Vec3, r: f32) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        self.slash(from, f, r * 0.85, 0.06, 1.45, 0.85, STEEL, 0.12);
        self.slash(from - up(0.2), f, r * 0.6, 0.1, 1.3, 0.35, STEEL * 0.55, 0.17);
        let mut g = self.g();
        let base = f.z.atan2(f.x);
        for i in 0..g.n(30.0) {
            let a = base - 1.4 + 2.8 * (i as f32 / 30.0);
            let d = lvl(a);
            self.spawn(Mark::new(SPARK, from + d * r * 0.85).vel(d * (5.0 + 4.0 * g.f()) + up(1.5 + 2.0 * g.f())).life(0.45).size(0.04, 0.012).col([1.0, 0.93, 0.75]).grav(-8.0).drag(0.6));
        }
        for _ in 0..g.n(8.0) {
            let a = base + g.r(1.3);
            let d = lvl(a);
            self.spawn(Mark::new(PUFF, from - up(0.8) + d * (1.0 + g.f() * r * 0.6)).vel(d * 3.0 + up(0.4)).life(0.9).size(0.4, 1.5).col(DUST).alpha(0.3).drag(1.3));
        }
        self.put(g);
    }

    /// Donnerschlag: the warrior strikes the ground. Rings go out over it, cracks run out from the blow, the ground's
    /// own lightning runs along them and crawls over all it struck (the sky stays still: that is the shaman's storm).
    pub fn thunder_slam(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let mut g = self.g();
        self.cracks(&mut g, at, 7, r * 0.75, [0.55, 0.75, 1.0], 0.16, 1.2);
        self.spray(&mut g, at + up(0.2), Vec3::Y, 0.6, 36.0, (4.0, 9.0), Mark::new(SPARK, at).life(0.5).size(0.045, 0.012).col(ZAP).grav(-8.0).drag(0.6));
        self.debris(&mut g, at, 16.0, 4.0, EARTH, 0.08);
        for h in hits.iter().take(6) {
            let seed = g.u();
            self.stroke(Stroke::new(StrokeKind::Crawl { at: *h, r: 0.55, low: 0.1, high: 1.6, many: 4 }, BOLT_BLUE, seed).after(0.1).lasting(0.5));
        }
        let seed = g.u();
        self.stroke(Stroke::new(StrokeKind::Earth { at, far: r * 0.95, many: 10 }, BOLT_BLUE, seed).lasting(0.55));
        self.put(g);
        self.ground_ring(at, 0.5, r, 0.45, [0.75, 0.88, 1.0], 0.9);
        self.after(0.12, move |m| {
            m.ground_ring(at, 0.4, r * 0.8, 0.6, DUST, 0.6);
            m.dust_ring(at, r * 0.8, 1.0);
        });
        self.glow(at + up(0.6), r * 0.4, r * 1.1, 0.25, [0.6, 0.8, 1.0], 0.45);
        self.seal(Seal::new(School::Physical, r * 0.42, 0.06, 0.9).on_ground().style(style::STAR).sides(4.0).colour(Vec3::new(0.8, 1.1, 2.2)).spin(1.6).strength(0.7), Transform::from_translation(at));
        self.flash(at + up(2.0), LinearRgba::rgb(0.7, 0.9, 2.2), 600_000.0, 18.0, 0.4);
    }

    /// Kampfrausch: the warrior's blood up: red heat pouring off them, streaks of it rising, a red ring at their feet and
    /// three throbs of red light.
    pub fn enrage(&mut self, at: Vec3) {
        let mut g = self.g();
        self.swirl(&mut g, at, 50.0, (0.3, 0.7), (0.2, 1.8), 1.2, 3.5, 0.0, Mark::new(FLAME, at).life(0.5).size(0.25, 0.45).col([1.3, 0.45, 0.4]).alpha(0.85).drag(0.8));
        self.swirl(&mut g, at, 26.0, (0.4, 0.8), (0.3, 2.0), 0.6, 6.0, 0.0, Mark::new(STREAK, at).life(0.45).size(0.0375, 0.03).col([1.0, 0.25, 0.2]).alpha(0.75).rot(30.0));
        for _ in 0..g.n(10.0) {
            self.spawn(Mark::new(PUFF, at + g.disc(0.6) + up(0.6 + g.f())).vel(up(1.2) + g.v(0.4)).life(1.4).size(0.4, 1.3).col([0.42, 0.06, 0.05]).alpha(0.35).drag(0.6));
        }
        self.put(g);
        self.ground_ring(at, 0.4, 2.2, 0.6, [1.0, 0.2, 0.12], 0.8);
        for k in 0..3 {
            self.after(k as f32 * 0.22, move |m| m.glow(at + up(1.1), 1.2, 2.6, 0.25, [1.0, 0.15, 0.08], 0.35));
        }
        self.flash(at + up(1.3), LinearRgba::rgb(2.2, 0.4, 0.25), 250_000.0, 9.0, 0.6);
    }

    /// Wirbelwind, each turn: the blade's ring, sparks flung off it, and dust drawn round.
    pub fn whirl_steel(&mut self, at: Vec3, r: f32) {
        self.whirlwind(at, r);
        let mut g = self.g();
        self.swirl(&mut g, at, 24.0, (r * 0.4, r * 0.55), (0.8, 1.3), 10.0, 1.5, -3.0, Mark::new(SPARK, at).life(0.35).size(0.04, 0.012).col([1.0, 0.92, 0.7]).grav(-6.0));
        self.swirl(&mut g, at, 8.0, (0.8, r * 0.5), (0.1, 0.4), 6.0, 0.5, 0.0, Mark::new(PUFF, at).life(0.9).size(0.4, 1.2).col(DUST).alpha(0.28).drag(1.0));
        self.put(g);
    }

    /// Schildwall: a wall of steel and gold before the warrior (its circle upright), a clang of sparks off it, and a
    /// dome of light coming down over them.
    pub fn shield_wall(&mut self, at: Vec3, facing: Vec3) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let mut g = self.g();
        self.spray(&mut g, at + up(1.2) + f * 0.9, f, 0.9, 30.0, (3.0, 7.0), Mark::new(SPARK, at).life(0.45).size(0.045, 0.012).col([1.0, 0.92, 0.7]).grav(-9.0));
        // (a dome: motes on a half sphere, drawn down to the ground)
        for _ in 0..g.n(60.0) {
            let d = Vec3::new(g.r(1.0), g.f(), g.r(1.0)).normalize_or(Vec3::Y);
            let p = at + d * 1.9 + up(0.1);
            self.spawn(Mark::new(MOTE, p).vel(-up(0.6) + d * 0.2).life(0.8 + 0.4 * g.f()).size(0.12, 0.03).col(if g.chance(0.5) { GOLD } else { STEEL_C }));
        }
        self.put(g);
        self.ground_ring(at, 2.2, 1.6, 0.6, GOLD, 0.6);
        self.glow(at + up(1.2) + f * 0.8, 1.5, 2.5, 0.3, [1.0, 0.9, 0.6], 0.4);
        self.flash(at + up(1.5), LinearRgba::rgb(2.2, 1.9, 1.2), 200_000.0, 8.0, 0.4);
    }

    /// Hinrichten: an executioner's stroke from high overhead, burning; then a crimson blow that splits the ground.
    pub fn execute(&mut self, from: Vec3, dir: Vec3, at: Vec3, foot: Vec3, crit: bool) {
        self.slash(from + up(0.4), dir, 2.3, 1.5, 1.2, 0.85, EMBER, 0.13);
        self.slash(from + up(0.4), dir, 2.05, 1.5, 1.1, 0.3, STEEL, 0.11);
        self.after(0.11, move |m| {
            let mut g = m.g();
            m.crack(&mut g, foot - dir * 0.4, dir, 4.0, [1.0, 0.3, 0.1], 0.15, 1.2);
            let s = across(dir);
            m.crack(&mut g, foot, (s - dir).normalize(), 2.6, [1.0, 0.3, 0.1], 0.12, 1.1);
            m.crack(&mut g, foot, (-s - dir).normalize(), 2.6, [1.0, 0.3, 0.1], 0.12, 1.1);
            // (a gout of crimson fire up off the foe, over the warrior's head)
            m.spray(&mut g, at, Vec3::Y, 0.25, if crit { 50.0 } else { 36.0 }, (5.0, 10.0), Mark::new(FLAME, at).life(0.5).size(0.35, 0.7).col([1.3, 0.35, 0.3]).drag(1.5));
            m.spray(&mut g, at, Vec3::Y, 0.8, if crit { 60.0 } else { 40.0 }, (3.0, 9.0), Mark::new(SPARK, at).life(0.8).size(0.05, 0.014).col([1.0, 0.4, 0.12]).grav(-8.0).drag(0.5));
            for _ in 0..g.n(6.0) {
                m.spawn(Mark::new(PUFF, at + g.v(0.4)).vel(up(1.0) + g.v(0.6)).life(1.3).size(0.4, 1.5).col([0.3, 0.05, 0.04]).alpha(0.45).drag(0.8));
            }
            m.put(g);
            m.heavy_blow(at, crit, false);
            m.ground_ring(foot, 0.3, 4.5, 0.55, CRIMSON, 0.9);
            m.glow(at + up(1.0), 2.0, 4.5, 0.3, [1.0, 0.2, 0.08], 0.5);
            m.flash(at, LinearRgba::rgb(2.4, 0.6, 0.2), 350_000.0, 10.0, 0.4);
        });
    }

    /// Glutzorn: the warrior is a pillar of fire: flames going round them and up in a whirl, rings of fire going out
    /// one after another, the land burnt.
    pub fn ember_wrath(&mut self, at: Vec3) {
        let mut g = self.g();
        self.swirl(&mut g, at, 140.0, (0.5, 1.6), (0.0, 2.0), 7.0, 5.0, 1.0, Mark::new(FLAME, at).life(0.6).size(0.35, 0.75).drag(0.6));
        self.swirl(&mut g, at, 60.0, (0.4, 2.0), (0.3, 2.5), 5.0, 6.0, 0.0, Mark::new(SPARK, at).life(1.0).size(0.04, 0.012).col([1.0, 0.65, 0.2]).grav(-3.0).drag(0.5));
        self.put(g);
        self.fire_pillar(at, 5.0, 0.7);
        // (a crown of fire: jets of it going up round the warrior, one after another round the ring)
        for k in 0..8 {
            let p = at + lvl(k as f32 / 8.0 * TAU) * 2.8;
            self.after(0.08 + k as f32 * 0.04, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p, Vec3::Y, 0.15, 22.0, (5.0, 9.0), Mark::new(FLAME, p).life(0.5).size(0.35, 0.7).drag(1.2));
                m.put(g);
            });
        }
        for k in 0..3 {
            self.after(k as f32 * 0.18, move |m| {
                let mut g = m.g();
                m.ring_of(&mut g, at, 28.0, 0.6, 6.0 + 2.0 * k as f32, 0.6, Mark::new(FLAME, at).life(0.45).size(0.45, 0.9).drag(1.6));
                m.put(g);
                m.ground_ring(at, 0.5, 3.5 + 1.5 * k as f32, 0.55, [1.0, 0.5, 0.12], 0.8);
            });
        }
        self.glow(at + up(1.2), 3.0, 6.0, 0.5, [1.0, 0.45, 0.1], 0.35);
        self.mark_land(at, 3.5, School::Fire, 1.2);
        self.flash(at + up(1.5), LinearRgba::rgb(2.4, 1.0, 0.3), 800_000.0, 20.0, 0.7);
        self.shake(0.35);
    }
}

// ------------------------------------------------------------------------------------------------ the mage

impl MagicFx {
    /// Feuerschlag: no bolt, no pillar: the fire is set off where the foe stands, white-hot, in a sharp star of sparks
    /// and a wash of flame thrown out level.
    pub fn fire_blast(&mut self, at: Vec3, foot: Vec3) {
        let mut g = self.g();
        self.glow(at, 3.5, 6.0, 0.18, WHITE_HOT, 0.75);
        self.spawn(Mark::new(MOTE, at).life(0.2).size(1.8, 0.4).col(WHITE_HOT).rot(0.3));
        self.star_rays(&mut g, at, 12, 18.0, [1.0, 0.9, 0.6], 0.08, 0.32);
        // (white-hot flame thrown up and out, and a ring of it level over the ground)
        self.spray(&mut g, at - up(0.3), Vec3::Y, 0.55, 70.0, (3.0, 8.0), Mark::new(FLAME, at).life(0.55).size(0.6, 1.1).col([1.25, 1.15, 0.9]).drag(1.4));
        self.ring_of(&mut g, foot + up(0.4), 40.0, 0.3, 9.0, 1.0, Mark::new(FLAME, at).life(0.35).size(0.4, 0.7).col([1.25, 1.1, 0.85]).drag(3.0));
        self.spray(&mut g, at, Vec3::Y, 1.0, 50.0, (6.0, 14.0), Mark::new(SPARK, at).life(0.7).size(0.05, 0.014).col([1.0, 0.85, 0.5]).grav(-6.0).drag(0.8));
        for _ in 0..g.n(5.0) {
            self.spawn(Mark::new(PUFF, at + g.v(0.3)).vel(up(1.8) + g.v(0.6)).life(1.6).size(0.5, 1.6).col(SMOKE).alpha(0.32).wind(0.8));
        }
        self.put(g);
        self.ground_ring(foot, 0.3, 3.5, 0.45, [1.0, 0.75, 0.35], 0.9);
        self.mark_land(foot, 1.4, School::Fire, 0.5);
        self.flash(at, LinearRgba::rgb(2.4, 2.0, 1.2), 450_000.0, 12.0, 0.3);
        self.shake(0.15);
    }

    /// Flammenstoß: the fire comes down out of its circle in the sky in a column, landing in `secs` (as it strikes).
    pub fn flamestrike_fall(&mut self, c: Vec3, r: f32, secs: f32) {
        let mut g = self.g();
        for _ in 0..g.n(110.0) {
            let to = c + g.disc(r * 0.35);
            let t = secs * g.range(0.55, 1.0);
            let wait = secs - t;
            let v = Vec3::new(g.r(1.0), -9.0 / t, g.r(1.0));
            let size = g.range(0.45, 0.8);
            self.after(wait, move |m| m.spawn(Mark::new(FLAME, to - v * t).vel(v).life(t + 0.05).size(size, size * 1.5).alpha(0.95)));
        }
        for _ in 0..g.n(30.0) {
            let to = c + g.disc(r * 0.5);
            let v = up(-9.5 / secs);
            self.spawn(Mark::new(STREAK, to - v * secs).vel(v).life(secs).size(0.04, 0.03).col([1.0, 0.75, 0.35]).alpha(0.8).rot(40.0));
        }
        self.put(g);
        self.glow(c + up(4.0), 1.5, 4.0, secs, [1.0, 0.55, 0.15], 0.25);
    }

    /// Pyroschlag leaving the hands: a flash of white, a ring of fire blown off them, and black smoke.
    pub fn pyro_release(&mut self, hand: Vec3, dir: Vec3) {
        self.release(hand, dir, School::Fire);
        let mut g = self.g();
        let side = across(dir);
        let upv = dir.cross(side).normalize_or(Vec3::Y);
        for i in 0..g.n(24.0) {
            let a = i as f32 / 24.0 * TAU;
            let o = side * a.cos() + upv * a.sin();
            self.spawn(Mark::new(FLAME, hand + o * 0.3).vel(o * 5.0 + dir * 2.0).life(0.3).size(0.3, 0.5).drag(3.0));
        }
        for _ in 0..g.n(6.0) {
            self.spawn(Mark::new(PUFF, hand + g.v(0.3)).vel(up(1.0) - dir + g.v(0.5)).life(1.6).size(0.4, 1.5).col(SMOKE).alpha(0.4).wind(0.7));
        }
        self.put(g);
        self.glow(hand, 1.5, 3.0, 0.2, WHITE_HOT, 0.7);
        self.flash(hand, LinearRgba::rgb(2.4, 1.8, 1.0), 250_000.0, 8.0, 0.3);
    }

    /// Where the meteor struck: a crater: stones thrown up, a ring of dust, a scorch that smoulders.
    pub fn meteor_crater(&mut self, at: Vec3) {
        let mut g = self.g();
        self.debris(&mut g, at, 36.0, 7.0, ROCK, 0.14);
        self.cracks(&mut g, at, 8, 6.5, [1.0, 0.45, 0.1], 0.18, 2.4);
        self.put(g);
        self.ground_ring(at, 1.0, 11.0, 0.8, [1.0, 0.6, 0.25], 0.8);
        self.after(0.1, move |m| m.ground_ring(at, 0.6, 8.0, 1.0, DUST, 0.6));
        self.pool(at, 3.5, 4.0, [1.0, 0.3, 0.04], 0.5);
    }

    /// Verwandlung, beside its pink cloud: puffs of white wool, and sparkles going round where the foe was.
    pub fn polymorph_sig(&mut self, at: Vec3) {
        self.polymorph(at);
        let mut g = self.g();
        for _ in 0..g.n(8.0) {
            self.spawn(Mark::new(PUFF, at + g.v(0.6) + up(0.6)).vel(g.v(1.4) + up(0.6)).life(1.2).size(0.4, 1.1).col([1.0, 0.97, 0.94]).alpha(0.6).drag(1.6));
        }
        self.swirl(&mut g, at, 40.0, (0.6, 1.0), (0.2, 1.8), 4.0, 1.5, 0.3, Mark::new(MOTE, at).life(0.7).size(0.1, 0.02).col([1.0, 0.85, 0.95]));
        self.put(g);
    }
}

// ------------------------------------------------------------------------------------------------ the ranger

impl MagicFx {
    /// An arrow let go, each shot its own way: the aimed shot with a ring of air and a glint, the quick shot a flick,
    /// the killing shot with red drawn in to the point first, the many with a fan of lines.
    pub fn loose(&mut self, ab: Ab, hand: Vec3, dir: Vec3) {
        let mut g = self.g();
        let side = across(dir);
        let upv = dir.cross(side).normalize_or(Vec3::Y);
        match ab {
            Ab::AimedShot => {
                for i in 0..g.n(20.0) {
                    let a = i as f32 / 20.0 * TAU;
                    let o = side * a.cos() + upv * a.sin();
                    self.spawn(Mark::new(STREAK, hand + o * 0.35 + dir * 0.3).vel(o * 5.0 + dir * 2.0).life(0.3).size(0.04, 0.03).col([1.0, 0.97, 0.88]).alpha(0.8).rot(10.0));
                }
                self.spawn(Mark::new(MOTE, hand).life(0.25).size(1.3, 0.2).col([1.0, 0.95, 0.75]));
                self.glow(hand, 1.2, 2.4, 0.2, [1.0, 0.9, 0.6], 0.5);
            }
            Ab::QuickShot => {
                for k in [-1.0f32, 1.0] {
                    self.spawn(Mark::new(STREAK, hand + side * k * 0.15).vel(dir * 20.0 + side * k * 2.0).life(0.15).size(0.05, 0.03).col([1.0, 0.86, 0.45]).alpha(0.75).rot(16.0));
                }
                self.spawn(Mark::new(MOTE, hand).life(0.14).size(0.5, 0.1).col([1.0, 0.9, 0.55]));
            }
            Ab::KillShot => {
                for _ in 0..g.n(24.0) {
                    let d = g.v(1.0).normalize_or(Vec3::X);
                    self.spawn(Mark::new(STREAK, hand + d * 1.2).vel(-d * 8.0).life(0.15).size(0.04, 0.03).col([1.0, 0.25, 0.2]).alpha(0.8).rot(16.0));
                }
                self.glow(hand, 1.4, 3.0, 0.25, [1.0, 0.15, 0.1], 0.6);
                self.spawn(Mark::new(MOTE, hand).life(0.3).size(1.5, 0.2).col([1.0, 0.45, 0.4]));
            }
            Ab::MultiShot => {
                for k in 0..5 {
                    let a = (k as f32 - 2.0) * 0.22;
                    let d = (dir * a.cos() + side * a.sin()).normalize();
                    self.spawn(Mark::new(STREAK, hand + d * 0.4).vel(d * 16.0).life(0.25).size(0.045, 0.03).col([0.8, 0.9, 1.0]).alpha(0.8).rot(22.0));
                }
                self.spray(&mut g, hand, dir, 0.6, 20.0, (2.0, 6.0), Mark::new(SPARK, hand).life(0.35).size(0.045, 0.012).col([0.8, 0.9, 1.0]).drag(2.0));
                self.glow(hand, 1.0, 2.0, 0.2, [0.7, 0.85, 1.0], 0.45);
            }
            _ => {
                self.put(g);
                self.release(hand, dir, ab_school(ab));
                return;
            }
        }
        self.put(g);
    }

    /// Rückzug: the ranger springs back in a burst of feathers, the air rushing round them, dust where they stood.
    pub fn disengage(&mut self, at: Vec3, back: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(26.0) {
            let (rot, spin) = (g.f() * TAU, g.r(8.0));
            self.spawn(Mark::new(LEAF, at + up(0.6 + g.f()) + g.v(0.3)).vel(g.v(2.5) - back * 1.5 + up(1.5)).life(1.4 + 0.6 * g.f()).size(0.07, 0.11).col(FEATHER).grav(-1.2).drag(1.2).rot(rot).spin(spin));
        }
        // (the air rushing after them, curving up over the leap)
        for _ in 0..g.n(30.0) {
            let k = g.f();
            let p = at + back * k * 4.0 + up(0.3 + (k * PI).sin() * 2.0) + across(back) * g.r(0.6);
            self.spawn(Mark::new(STREAK, p).vel(back * 10.0 + up((0.5 - k) * 8.0)).life(0.25).size(0.03, 0.0225).col([0.95, 1.0, 0.95]).alpha(0.6).rot(30.0));
        }
        self.put(g);
        self.dust_ring(at, 1.8, 0.5);
        self.ground_ring(at, 0.3, 2.2, 0.4, [0.9, 0.95, 0.85], 0.5);
    }

    /// Wurzelfalle (the ranger's snare): dark thorned vines winding up round the foe, thorns flying, a dark ring.
    pub fn thorn_snare(&mut self, at: Vec3) {
        let mut g = self.g();
        for strand in 0..4 {
            for i in 0..g.n(16.0) {
                let t = i as f32 / 16.0;
                let a = strand as f32 / 4.0 * TAU + t * TAU * 1.4;
                let p = at + lvl(a) * (0.8 - 0.3 * t) + up(t * 2.0);
                self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin(), 1.0, a.cos()) * 1.2).life(1.0).size(0.055, 0.045).col([0.3, 0.6, 0.18]).alpha(0.95).rot(14.0));
                if g.chance(0.5) {
                    self.spawn(Mark::new(SHARD, p).vel(lvl(a) * 3.0 + up(1.0)).life(0.4).size(0.07, 0.03).col([0.8, 0.6, 0.3]).drag(2.0));
                }
            }
        }
        self.debris(&mut g, at, 8.0, 2.5, [0.3, 0.4, 0.12], 0.07);
        self.put(g);
        self.ground_ring(at, 2.2, 0.6, 0.6, [0.45, 0.8, 0.25], 0.8);
        self.stain(at, 1.4, 4.0, [0.12, 0.18, 0.06], 0.6);
        self.glow(at + up(0.8), 1.2, 2.4, 0.5, [0.35, 0.7, 0.2], 0.3);
    }

    /// Geisterwolf: no column of light: the wolf is called up low and fast, its light bounding off from where it comes
    /// the way the ranger faced, a trail of green streaks along the ground behind it.
    pub fn spirit_wolf_call(&mut self, at: Vec3) {
        // (which way it runs: the way the ranger faced while calling it, else a way at chance)
        let dir = match self.aim.take() {
            Some((feet, d)) if feet.distance(at) < 5.0 => d,
            _ => self.g.dir(),
        };
        let bow = if self.g.chance(0.5) { 2.4 } else { -2.4 };
        self.wolf_run(at - dir * 1.2, dir, 8.0, 1.0, bow);
        let mut g = self.g();
        for _ in 0..g.n(24.0) {
            self.spawn(Mark::new(MOTE, at + g.disc(0.9) + up(0.1)).vel(up(0.6 + g.f()) + dir * 2.0).life(0.6).size(0.12, 0.03).col(SPIRIT));
        }
        self.put(g);
        self.ground_ring(at, 0.3, 2.6, 0.45, SPIRIT, 0.75);
        self.pool(at, 1.2, 1.0, [0.4, 1.0, 0.6], 0.3);
        self.flash(at + up(0.8), LinearRgba::rgb(0.9, 2.2, 1.2), 150_000.0, 8.0, 0.4);
    }

    /// A spirit wolf's run: its light bounding low along the ground from `from` along `dir` for `len`, swinging out to
    /// one side by `bow` on the way (so that its run is seen from behind as well), quick, a trail of green streaks behind
    /// it, grass and dust kicked up where its feet come down (`k`: how much of it, 1 for one wolf).
    pub fn wolf_run(&mut self, from: Vec3, dir: Vec3, len: f32, k: f32, bow: f32) {
        let d = dir.with_y(0.0).normalize_or(Vec3::Z);
        let s = across(d);
        let secs = 0.42;
        let path = move |t: f32| from + d * len * t + s * bow * (t * PI).sin();
        let parts = 7;
        let step = secs / parts as f32;
        for j in 0..parts {
            let (t0, t1) = (j as f32 / parts as f32, (j + 1) as f32 / parts as f32);
            self.after(t0 * secs, move |m| {
                let (p0, p1) = (path(t0), path(t1));
                let v = (p1 - p0) / step;
                // (its head: a bright mote and a glow, going on to the next stretch)
                m.spawn(Mark::new(MOTE, p0 + up(0.55)).vel(v).life(step + 0.02).size(0.34, 0.3).col([0.8, 1.0, 0.85]).rot(j as f32));
                m.spawn(Mark::new(GLOW, p0 + up(0.55)).vel(v).life(step + 0.02).size(1.0, 1.0).col(SPIRIT).alpha(0.45));
                let mut g = m.g();
                for _ in 0..g.n(9.0 * k) {
                    let t = t0 + g.f() * (t1 - t0);
                    // (it bounds: low, and lower where its feet come down)
                    let h = 0.25 + 0.35 * (t * PI * 5.0).sin().abs();
                    let p = path(t) + up(h) + g.v(0.12);
                    m.spawn(Mark::new(STREAK, p).vel(v * 0.5).life(0.3 + 0.15 * g.f()).size(0.06, 0.04).col(SPIRIT).alpha(0.85).rot(9.0 + 4.0 * g.f()));
                }
                let foot = path((t0 + t1) * 0.5);
                m.debris(&mut g, foot, 3.0 * k, 2.0, LEAF_GREEN, 0.07);
                m.put(g);
                m.spawn(Mark::new(PUFF, foot + up(0.15)).vel(up(0.5) - v.normalize_or(d)).life(0.7).size(0.25, 0.8).col(DUST).alpha(0.25 * k).drag(1.2));
            });
        }
    }

    /// Verjüngung: leaves rising round the ranger in a double spiral, green light at their feet.
    pub fn rejuvenation(&mut self, at: Vec3) {
        let mut g = self.g();
        for strand in 0..2 {
            for i in 0..g.n(26.0) {
                let t = i as f32 / 26.0;
                let a = strand as f32 * PI + t * TAU * 1.5;
                let p = at + lvl(a) * 1.0 + up(t * 2.4);
                let (rot, spin) = (g.f() * TAU, g.r(5.0));
                self.spawn(Mark::new(LEAF, p).vel(Vec3::new(-a.sin(), 0.6, a.cos()) * 1.6).life(1.0 + t * 0.5).size(0.12, 0.14).col([0.35 + 0.3 * g.f(), 0.7, 0.15]).drag(0.6).rot(rot).spin(spin));
                self.spawn(Mark::new(MOTE, p).vel(up(0.9)).life(1.0).size(0.15, 0.03).col(SPRING));
                if i % 2 == 0 {
                    self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin(), 1.2, a.cos()) * 2.5).life(0.5).size(0.035, 0.03).col([0.7, 1.0, 0.5]).alpha(0.7).rot(16.0));
                }
            }
        }
        self.put(g);
        self.pool(at, 1.8, 1.8, [0.5, 1.0, 0.3], 0.4);
        self.ground_ring(at, 0.3, 2.4, 0.7, SPRING, 0.6);
        self.flash(at + up(1.0), LinearRgba::rgb(0.9, 2.0, 0.6), 180_000.0, 8.0, 0.5);
    }

    /// Durchbohrender Schuss: the line of light, and the air going round it in a spiral the length of the shot.
    pub fn piercing_sig(&mut self, from: Vec3, to: Vec3) {
        self.piercing_shot(from, to);
        let mut g = self.g();
        let d = (to - from).normalize_or(Vec3::Z);
        let side = across(d);
        let upv = d.cross(side).normalize_or(Vec3::Y);
        let len = from.distance(to);
        for i in 0..g.n(50.0) {
            let k = i as f32 / 50.0;
            let a = k * len * 2.2;
            let o = side * a.cos() + upv * a.sin();
            self.spawn(Mark::new(STREAK, from + d * len * k + o * 0.35).vel(o * 3.0 + d * 6.0).life(0.35).size(0.03, 0.0225).col([1.0, 0.97, 0.88]).alpha(0.55).rot(12.0));
        }
        self.put(g);
    }

    /// Wilder Zorn: green-gold spirit fire bursting up off the ranger, a ring of it going out, the beast's claws on the
    /// ground.
    pub fn bestial_wrath(&mut self, at: Vec3) {
        let mut g = self.g();
        // (spirit fire, not fire: tongues of green light, added to what is behind them, so that they stay green and are
        // not taken for the gold of Urgebrüll; a fire's own colours under a green tint go olive)
        self.swirl(&mut g, at, 70.0, (0.2, 0.9), (0.0, 1.2), 2.0, 4.5, 0.0, Mark::new(STREAK, at).life(0.55).size(0.075, 0.05).col([0.4, 1.0, 0.3]).alpha(0.85).rot(7.0));
        self.swirl(&mut g, at, 40.0, (0.2, 0.8), (0.0, 1.6), 1.5, 3.0, 0.0, Mark::new(MOTE, at).life(0.7).size(0.16, 0.04).col([0.6, 1.0, 0.45]));
        self.glow(at + up(1.1), 1.4, 2.6, 0.45, [0.4, 1.0, 0.3], 0.4);
        self.ring_of(&mut g, at, 36.0, 0.6, 9.0, 0.5, Mark::new(STREAK, at + up(1.0)).life(0.35).size(0.045, 0.04).col([0.8, 1.0, 0.5]).alpha(0.7).rot(22.0));
        self.put(g);
        self.ground_ring(at, 0.5, 5.0, 0.6, [0.8, 1.0, 0.4], 0.8);
        self.seal(Seal::new(School::Nature, 2.6, 0.1, 1.2).on_ground().style(style::CLAW).colour(Vec3::new(1.3, 1.9, 0.5)).spin(0.6), Transform::from_translation(at));
        self.dust_ring(at, 3.5, 0.9);
        self.flash(at + up(1.5), LinearRgba::rgb(1.4, 2.2, 0.6), 400_000.0, 14.0, 0.5);
        self.shake(0.3);
    }

    /// Geisterbär: the bear comes down out of the air onto its place, heavy: blue light falling, then the slam: the
    /// ground split in blue cracks, stones thrown up, a ring of dust and one of blue light going out, and its two great
    /// paws printed in light before it.
    pub fn spirit_bear_call(&mut self, at: Vec3, facing: Vec3) {
        let mut g = self.g();
        let drop = 0.3;
        self.fall(&mut g, at, 1.3, 30.0, 4.5, 4.5 / drop, Vec3::ZERO, Mark::new(MOTE, at).size(0.16, 0.08).col(BEAR_SPIRIT));
        self.put(g);
        self.spawn(Mark::new(GLOW, at + up(4.5)).vel(up(-4.0 / drop)).life(drop).size(1.6, 2.4).col([0.4, 0.75, 1.0]).alpha(0.4));
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let s = across(f);
        self.after(drop, move |m| {
            let mut g = m.g();
            m.cracks(&mut g, at, 6, 3.4, [0.45, 0.8, 1.0], 0.16, 1.3);
            m.debris(&mut g, at, 30.0, 6.0, ROCK, 0.17);
            m.debris(&mut g, at, 12.0, 4.0, EARTH, 0.1);
            m.spray(&mut g, at + up(0.2), Vec3::Y, 0.5, 26.0, (4.0, 8.0), Mark::new(SHARD, at).life(0.5).size(0.09, 0.04).col(BEAR_SPIRIT).grav(-10.0).drag(0.6));
            m.put(g);
            m.dust_ring(at, 3.4, 1.3);
            m.ground_ring(at, 0.6, 5.2, 0.7, BEAR_SPIRIT, 0.9);
            m.after(0.1, move |m| m.ground_ring(at, 0.4, 3.2, 0.55, [0.8, 0.92, 1.0], 0.6));
            // (its paws, before it: a great pad and four toes each, in light, a stride apart)
            for (x, z) in [(-0.85f32, 1.0f32), (0.85, 1.6)] {
                let pad = at + s * x + f * z;
                m.pool(pad, 0.9, 2.6, BEAR_SPIRIT, 0.55);
                for t in 0..4 {
                    let a = (t as f32 - 1.5) * 0.42;
                    m.pool(pad + (f * a.cos() + s * a.sin()) * 1.05, 0.3, 2.6, BEAR_SPIRIT, 0.55);
                }
            }
            m.stain(at, 1.6, 3.0, [0.05, 0.06, 0.09], 0.45);
            m.glow(at + up(0.8), 2.0, 4.0, 0.3, [0.4, 0.8, 1.0], 0.45);
            m.shake(0.35);
        });
        self.flash(at + up(1.5), LinearRgba::rgb(0.8, 1.6, 2.4), 300_000.0, 12.0, 0.6);
    }
}

// ------------------------------------------------------------------------------------------------ the shaman

impl MagicFx {
    /// Where lightning strikes a body: sparks, arcs crawling over it, a blue ring on the ground (no leaves: lightning
    /// is not the wild's growth). Blitzschlag adds [`MagicFx::bolt_strike`] to it; Kettenblitz uses [`MagicFx::chain_hop`]
    /// instead.
    pub fn zap_burst(&mut self, at: Vec3, big: f32) {
        let mut g = self.g();
        self.spray(&mut g, at, Vec3::Y, 1.0, 20.0 + 30.0 * big, (3.0, 8.0), Mark::new(SPARK, at).life(0.35).size(0.04, 0.012).col(ZAP).grav(-6.0).drag(1.0));
        let seed = g.u();
        self.stroke(Stroke::new(StrokeKind::Crawl { at: at - up(1.0), r: 0.5, low: 0.2, high: 1.7, many: 3 }, BOLT_BLUE, seed).after(0.04).lasting(0.4));
        self.put(g);
        self.ground_ring(at - up(1.0), 0.3, 2.4 + 1.5 * big, 0.4, ZAP, 0.75);
        self.glow(at, 1.4 + big, 3.0 + 2.0 * big, 0.22, [0.55, 0.75, 1.0], 0.5);
        self.flash(at, LinearRgba::rgb(0.8, 1.1, 2.4), 150_000.0 * (1.0 + big), 8.0, 0.25);
    }

    /// Blitzschlag's answer out of the sky: as the bolt from the hands strikes, a heavier one comes straight down onto
    /// the foe, runs out along the ground, and leaves a scorched ring there with a rim of blue light.
    pub fn bolt_strike(&mut self, at: Vec3) {
        let foot = at - up(1.0);
        let mut g = self.g();
        let top = foot + Vec3::new(g.r(1.2), 17.0, g.r(1.2));
        self.put(g);
        self.lightning(top, foot, Vec3::new(1.0, 1.25, 2.6), 0.07, true);
        self.after(0.07, move |m| {
            let mut g = m.g();
            m.spray(&mut g, foot + up(0.2), Vec3::Y, 0.6, 30.0, (4.0, 9.0), Mark::new(SPARK, foot).life(0.45).size(0.06, 0.02).col(ZAP).grav(-9.0).drag(0.6));
            m.debris(&mut g, foot, 8.0, 3.5, ROCK, 0.08);
            m.put(g);
            m.ground_ring(foot, 0.3, 3.2, 0.5, [0.7, 0.85, 1.0], 0.9);
            // (the scorch: dark, a ring of blue light round it a while)
            m.stain(foot, 1.3, 3.5, [0.04, 0.045, 0.07], 0.6);
            m.spawn(Mark::new(RING, foot + up(0.05)).life(1.4).size(1.25, 1.45).col([0.45, 0.65, 1.0]).alpha(0.9));
            // (and the burn it leaves: forked lines of blue light run out over the ground from where it struck)
            let mut g = m.g();
            m.cracks(&mut g, foot, 6, 1.9, [0.55, 0.75, 1.0], 0.09, 1.3);
            m.put(g);
            m.mark_land(foot, 1.8, School::Fire, 0.3);
            m.glow(foot + up(1.5), 1.5, 3.5, 0.25, [0.6, 0.8, 1.0], 0.5);
            m.shake(0.12);
        });
    }

    /// One hop of Kettenblitz: its stroke turned violet-teal, teal arcs crawling over whoever it reached, sparks of both
    /// colours, and a teal ring on the ground under each one, so that the way it leapt can be followed foe to foe.
    pub fn chain_hop(&mut self, at: Vec3) {
        let mut from = None;
        for s in self.strokes.iter_mut() {
            if let StrokeKind::Bolt { a, b } = s.kind {
                if b.distance(at) < 1e-3 && s.col == BOLT_BLUE {
                    s.col = CHAIN_VIOLET;
                    from = Some(a);
                }
            }
        }
        let foot = at - up(1.0);
        let mut g = self.g();
        // (the way it leapt: a thin teal arc under the violet stroke, sparkling)
        if let Some(a) = from {
            let mid = a.lerp(at, 0.5) + up(0.25 * a.distance(at).min(8.0) * 0.25);
            self.line(vec![a, mid, at], Vec3::new(0.45, 2.2, 2.0), 0.1, 0.35);
            self.along(&mut g, a, at, 20.0, 0.15, Vec3::ZERO, 0.6, Mark::new(MOTE, a).life(0.4).size(0.12, 0.03).col(TEAL));
        }
        self.spray(&mut g, at, Vec3::Y, 1.0, 14.0, (3.0, 8.0), Mark::new(SPARK, at).life(0.35).size(0.05, 0.015).col(TEAL).grav(-6.0).drag(1.0));
        self.spray(&mut g, at, Vec3::Y, 1.0, 12.0, (3.0, 8.0), Mark::new(SPARK, at).life(0.35).size(0.05, 0.015).col(VIOLET).grav(-6.0).drag(1.0));
        let seed = g.u();
        self.stroke(Stroke::new(StrokeKind::Crawl { at: foot, r: 0.5, low: 0.2, high: 1.7, many: 3 }, Vec3::new(0.6, 2.0, 1.8), seed).after(0.03).lasting(0.45));
        self.put(g);
        self.ground_ring(foot, 0.3, 2.2, 0.5, TEAL, 0.9);
        self.spawn(Mark::new(RING, foot + up(0.05)).life(0.9).size(0.9, 1.0).col([0.7, 0.45, 1.0]).alpha(0.6));
        self.glow(at, 1.0, 2.4, 0.22, [0.5, 0.8, 1.0], 0.45);
        self.flash(at, LinearRgba::rgb(1.0, 1.2, 2.4), 120_000.0, 8.0, 0.25);
    }

    /// Erdschock: a broad crack runs from the shaman's feet to the foe's, and the ground bursts up under it: spikes of
    /// rock, clods, dust, cracks all round, a ring of dust that takes its time going out.
    pub fn earth_shock(&mut self, from: Vec3, at: Vec3) {
        let mut g = self.g();
        let d = (at - from).with_y(0.0);
        let len = d.length().max(1.0);
        self.crack(&mut g, from + d.normalize_or(Vec3::Z) * 0.6, d, len - 0.6, [1.0, 0.6, 0.25], 0.25, 1.0);
        self.put(g);
        let t = (len / 30.0).min(0.35);
        self.after(t, move |m| {
            let mut g = m.g();
            m.debris(&mut g, at, 40.0, 7.0, EARTH, 0.15);
            // (spikes of rock thrust up out of the ground round the foe)
            for _ in 0..g.n(14.0) {
                let p = at + g.disc(1.4);
                m.spawn(Mark::new(SHARD, p).vel(up(5.0 + 3.0 * g.f()) + g.v(0.8)).life(0.45).size(0.2, 0.1).col([0.95, 0.68, 0.38]).grav(-14.0).drag(0.5));
            }
            m.spray(&mut g, at, Vec3::Y, 0.3, 16.0, (4.0, 8.0), Mark::new(PUFF, at).life(1.4).size(0.6, 2.0).col(DUST).alpha(0.45).drag(1.4));
            m.cracks(&mut g, at, 5, 2.8, [1.0, 0.6, 0.25], 0.22, 1.1);
            m.put(g);
            m.dust_ring(at, 3.0, 1.0);
            m.ground_ring(at, 0.4, 4.2, 1.0, [0.95, 0.75, 0.45], 0.8);
            m.shake(0.2);
        });
    }

    /// Flammenschock: a ring of flame closing round the foe's feet and licking up it; the ground left burning there.
    pub fn flame_shock(&mut self, at: Vec3) {
        let mut g = self.g();
        self.swirl(&mut g, at, 90.0, (1.6, 2.4), (0.0, 0.3), 6.0, 1.8, 2.2, Mark::new(FLAME, at).life(0.7).size(0.5, 0.9).drag(0.6));
        self.spray(&mut g, at + up(0.3), Vec3::Y, 0.18, 50.0, (5.0, 9.0), Mark::new(FLAME, at).life(0.5).size(0.4, 0.8).drag(1.2));
        self.spray(&mut g, at + up(0.5), Vec3::Y, 0.6, 30.0, (3.0, 7.0), Mark::new(SPARK, at).life(0.8).size(0.045, 0.012).col([1.0, 0.6, 0.15]).grav(-6.0));
        self.put(g);
        self.ground_ring(at, 3.0, 0.4, 0.9, [1.0, 0.5, 0.12], 0.9);
        self.mark_land(at, 1.5, School::Fire, 0.5);
        self.flash(at + up(1.0), LinearRgba::rgb(2.2, 0.9, 0.3), 250_000.0, 9.0, 0.5);
    }

    /// A totem put up, each in its element's way: fire going up off the searing one, stones heaving round the earth's,
    /// a fountain of water off the healing stream's.
    pub fn totem_rise(&mut self, ab: Ab, at: Vec3) {
        let mut g = self.g();
        let top = at + up(2.1);
        match ab {
            Ab::SearingTotem => {
                self.spray(&mut g, top, Vec3::Y, 0.3, 40.0, (3.0, 6.0), Mark::new(FLAME, top).life(0.5).size(0.3, 0.6).drag(1.0));
                self.swirl(&mut g, at, 30.0, (0.5, 1.0), (0.0, 0.3), 4.0, 2.0, 0.0, Mark::new(SPARK, at).life(0.8).size(0.04, 0.012).col([1.0, 0.6, 0.15]).grav(-3.0));
                self.put(g);
                self.ground_ring(at, 0.3, 2.5, 0.5, [1.0, 0.55, 0.15], 0.7);
                self.mark_land(at, 1.2, School::Fire, 0.3);
            }
            Ab::EarthbindTotem => {
                self.debris(&mut g, at, 24.0, 4.0, EARTH, 0.1);
                self.ring_of(&mut g, at, 14.0, 0.5, 3.0, 0.4, Mark::new(PUFF, at + up(0.2)).life(1.0).size(0.4, 1.4).col(DUST).alpha(0.35).drag(1.5));
                self.put(g);
                self.cracks_once(at, 5, 2.5, [0.9, 0.65, 0.3]);
                self.ground_ring(at, 0.3, 4.0, 0.8, [0.85, 0.65, 0.4], 0.6);
            }
            _ => {
                // (water thrown up off its crown, falling back round it)
                for _ in 0..g.n(50.0) {
                    let d = g.dir();
                    self.spawn(Mark::new(MOTE, top).vel(d * (1.0 + 1.5 * g.f()) + up(3.0 + 2.0 * g.f())).life(1.1).size(0.17, 0.05).col(if g.chance(0.3) { FOAM } else { WATER }).grav(-7.0));
                }
                self.put(g);
                self.ground_ring(at, 0.3, 2.5, 0.8, WATER, 0.7);
                self.pool(at, 1.4, 2.0, [0.3, 0.75, 1.0], 0.3);
            }
        }
        self.flash(top, light(super::seal::col(ab_school(ab)).to_array(), 1.2), 150_000.0, 8.0, 0.5);
    }

    fn cracks_once(&mut self, at: Vec3, n: u32, len: f32, col: [f32; 3]) {
        let mut g = self.g();
        self.cracks(&mut g, at, n, len, col, 0.1, 1.2);
        self.put(g);
    }

    /// Welle der Heilung: water rising round the shaman in a spiral, foam at its crest, drops falling back.
    pub fn healing_wave(&mut self, at: Vec3) {
        let mut g = self.g();
        for strand in 0..3 {
            for i in 0..g.n(30.0) {
                let t = i as f32 / 30.0;
                let a = strand as f32 / 3.0 * TAU + t * TAU * 1.2;
                let p = at + lvl(a) * (1.0 - 0.3 * t) + up(t * 2.4);
                self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.8, a.cos()) * 2.0).life(0.7 + 0.3 * t).size(0.2, 0.05).col(if t > 0.8 { FOAM } else { WATER }));
            }
        }
        self.spray(&mut g, at + up(2.4), Vec3::Y, 1.0, 30.0, (1.0, 3.0), Mark::new(SPARK, at).life(1.0).size(0.04, 0.02).col(FOAM).grav(-8.0));
        for _ in 0..g.n(5.0) {
            self.spawn(Mark::new(PUFF, at + g.disc(1.0) + up(0.3)).vel(up(0.5)).life(1.4).size(0.4, 1.2).col([0.6, 0.85, 0.95]).alpha(0.25).drag(1.0));
        }
        self.put(g);
        self.pool(at, 1.6, 1.5, [0.3, 0.75, 1.0], 0.35);
        self.flash(at + up(1.5), LinearRgba::rgb(0.6, 1.6, 2.2), 200_000.0, 9.0, 0.6);
    }

    /// Springflut: a ring of water bursting out low round the shaman, spray thrown up off it, a swirl left.
    pub fn riptide(&mut self, at: Vec3) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.3), 50.0, 0.4, 7.0, 2.0, Mark::new(MOTE, at).life(0.5).size(0.14, 0.04).col(WATER).grav(-6.0).drag(1.5));
        self.ring_of(&mut g, at + up(0.2), 26.0, 0.6, 4.0, 5.0, Mark::new(SPARK, at).life(0.8).size(0.05, 0.02).col(FOAM).grav(-12.0).drag(0.5));
        self.swirl(&mut g, at, 40.0, (0.5, 1.4), (0.1, 0.5), 4.0, 0.5, 0.5, Mark::new(MOTE, at).life(1.2).size(0.09, 0.02).col(WATER));
        self.put(g);
        self.ground_ring(at, 0.4, 3.6, 0.6, WATER, 0.85);
        self.after(0.15, move |m| m.ground_ring(at, 0.3, 2.4, 0.6, FOAM, 0.6));
        self.pool(at, 1.8, 2.0, [0.25, 0.7, 1.0], 0.3);
        self.flash(at + up(1.0), LinearRgba::rgb(0.6, 1.6, 2.2), 150_000.0, 8.0, 0.5);
    }

    /// Gewittersturm: a storm called down: dark cloud gathering over the shaman, lightning out of it all round, and a
    /// gale thrown out from them that flattens the grass.
    pub fn thunderstorm(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let mut g = self.g();
        for _ in 0..g.n(18.0) {
            let p = at + g.disc(r * 0.9) + up(4.5 + g.f() * 1.5);
            self.spawn(Mark::new(PUFF, p).vel(g.v(0.6)).life(1.8).size(1.5, 3.5).col([0.22, 0.24, 0.3]).alpha(0.45).drag(0.8));
        }
        for i in 0..5 {
            let b = at + g.dir() * r * (0.3 + 0.6 * g.f());
            let top = b + Vec3::new(g.r(2.0), 5.5, g.r(2.0));
            self.lightning(top, b, BOLT_BLUE, 0.05 + i as f32 * 0.07, true);
        }
        for (i, h) in hits.iter().take(6).enumerate() {
            let top = *h + Vec3::new(g.r(1.5), 5.5, g.r(1.5));
            self.lightning(top, *h + up(1.0), BOLT_BLUE, 0.08 + i as f32 * 0.05, false);
        }
        // (the gale)
        self.ring_of(&mut g, at + up(0.8), 40.0, 0.8, 14.0, 0.3, Mark::new(STREAK, at).life(0.4).size(0.03, 0.025).col([0.9, 0.95, 1.0]).alpha(0.65).rot(30.0));
        self.put(g);
        self.dust_ring(at, r, 1.0);
        self.ground_ring(at, 0.5, r, 0.5, [0.8, 0.9, 1.0], 0.6);
        self.flash(at + up(5.0), LinearRgba::rgb(0.7, 0.9, 2.2), 800_000.0, 22.0, 0.5);
        self.shake(0.3);
    }

    /// Geisterwolf-Gestalt: grey ghost mist going round the shaman and away, wisps in it.
    pub fn ghost_wolf(&mut self, at: Vec3) {
        let mut g = self.g();
        self.swirl(&mut g, at, 14.0, (0.4, 1.2), (0.2, 1.2), 3.0, 0.5, -0.5, Mark::new(PUFF, at).life(1.2).size(0.4, 1.4).col([0.6, 0.75, 0.75]).alpha(0.35).drag(1.0));
        self.swirl(&mut g, at, 40.0, (0.3, 1.0), (0.2, 1.4), 4.0, 1.0, 0.0, Mark::new(MOTE, at).life(0.7).size(0.1, 0.02).col([0.6, 1.0, 0.9]));
        self.put(g);
        self.ground_ring(at, 0.4, 2.2, 0.5, [0.6, 1.0, 0.9], 0.5);
    }

    /// Feuerelementar: the ground breaks open where it comes: cracks of magma running out, a geyser of fire and molten
    /// drops thrown straight up, a pool of glowing rock left, black smoke going up over it.
    pub fn fire_elemental_rise(&mut self, at: Vec3) {
        let mut g = self.g();
        self.cracks(&mut g, at, 6, 3.0, [1.0, 0.4, 0.06], 0.16, 1.6);
        self.spray(&mut g, at + up(0.2), Vec3::Y, 0.18, 130.0, (6.0, 13.0), Mark::new(FLAME, at).life(0.6).size(0.55, 1.0).drag(1.0));
        self.spray(&mut g, at + up(0.3), Vec3::Y, 0.5, 40.0, (5.0, 9.0), Mark::new(SPARK, at).life(1.2).size(0.06, 0.03).col(LAVA).grav(-12.0).drag(0.2));
        for _ in 0..g.n(10.0) {
            self.spawn(Mark::new(PUFF, at + g.v(0.5) + up(1.5 + g.f() * 2.0)).vel(up(2.0) + g.v(0.4)).life(2.2).size(0.6, 2.4).col([0.08, 0.06, 0.06]).alpha(0.45).wind(0.8).drag(0.4));
        }
        self.put(g);
        self.pool(at, 1.8, 4.0, [1.0, 0.3, 0.04], 0.5);
        self.seal(Seal::new(School::Fire, 2.4, 0.15, 1.3).on_ground().style(style::SUN).sides(6.0).colour(Vec3::new(1.6, 0.3, 0.04)).spin(0.8), Transform::from_translation(at));
        self.mark_land(at, 2.0, School::Fire, 0.8);
        self.flash(at + up(2.0), LinearRgba::rgb(2.4, 0.8, 0.2), 500_000.0, 14.0, 0.6);
        self.shake(0.25);
    }

    /// Gewitterkrone put on: sparks going up round the shaman into the crown, one stroke out of the sky onto it.
    pub fn thunder_crown_call(&mut self, at: Vec3) {
        let mut g = self.g();
        for strand in 0..3 {
            for i in 0..g.n(20.0) {
                let t = i as f32 / 20.0;
                let a = strand as f32 / 3.0 * TAU + t * TAU * 1.5;
                let p = at + lvl(a) * (1.1 - 0.4 * t) + up(t * 2.5);
                self.spawn(Mark::new(SPARK, p).vel(Vec3::new(-a.sin(), 1.0, a.cos()) * 2.0).life(0.5).size(0.04, 0.012).col(ZAP));
            }
        }
        self.put(g);
        self.lightning(at + Vec3::new(1.0, 16.0, -0.5), at + up(2.5), BOLT_BLUE, 0.15, false);
        self.ground_ring(at, 0.4, 3.5, 0.5, ZAP, 0.7);
        self.flash(at + up(2.5), LinearRgba::rgb(0.8, 1.1, 2.4), 300_000.0, 12.0, 0.4);
    }
}

// ------------------------------------------------------------------------------------------------ the druid

const CLAW_RED: Vec3 = Vec3::new(2.2, 0.55, 0.4);
const CLAW_BONE: Vec3 = Vec3::new(2.0, 1.85, 1.5);
/// Prankenhieb's gashes: a deeper red than the cat's, so that they stay red round their white-hot middles
const SWIPE_RED: Vec3 = Vec3::new(2.5, 0.3, 0.22);

impl MagicFx {
    /// Mondfeuer: no needle of light: a soft column of blue-silver moonlight standing on the foe (glows stacked one
    /// over another, brightest at the foot), motes of it drifting down, and a crescent written under it that grows.
    pub fn moonfire(&mut self, at: Vec3) {
        let mut g = self.g();
        // (bright enough to stand against a pale sky: the glows overlap into one column, widest and brightest below)
        for i in 0..11 {
            let h = 0.5 + i as f32 * 0.95;
            let k = 1.0 - i as f32 / 11.0;
            let w = 1.1 + 0.4 * k;
            self.spawn(Mark::new(GLOW, at + up(h) + g.v(0.05)).vel(up(-0.4)).life(0.9 + 0.3 * k).size(w * 0.8, w).col([1.45, 1.7, 2.2]).alpha(0.3 + 0.25 * k));
        }
        self.spawn(Mark::new(GLOW, at + up(0.9)).life(0.6).size(1.6, 2.2).col([0.75, 0.85, 1.0]).alpha(0.3));
        self.fall(&mut g, at, 0.7, 30.0, 8.0, 9.0, Vec3::ZERO, Mark::new(MOTE, at).size(0.14, 0.06).col([0.8, 0.88, 1.0]));
        self.spray(&mut g, at + up(0.3), Vec3::Y, 0.8, 20.0, (1.5, 4.0), Mark::new(MOTE, at).life(0.7).size(0.12, 0.02).col(MOONLIGHT).drag(1.5));
        self.put(g);
        self.seal(Seal::new(School::Arcane, 2.4, 0.15, 1.4).on_ground().style(style::MOON).colour(bright(MOONLIGHT, 1.7)).spin(0.8).fade(0.5).grow(3.5), Transform::from_translation(at));
        self.pool(at, 1.8, 1.4, [0.5, 0.65, 1.0], 0.4);
        self.flash(at + up(1.5), LinearRgba::rgb(1.4, 1.7, 2.4), 200_000.0, 10.0, 0.5);
    }

    /// Zerfleischen: the bear's paw brought down: three claws raking straight down the foe, the ground split under it.
    pub fn maul(&mut self, from: Vec3, dir: Vec3, at: Vec3, foot: Vec3, crit: bool) {
        let s = across(dir);
        for k in 0..3 {
            self.slash(from + up(0.3) + s * (k as f32 - 1.0) * 0.22, dir, 1.7, 1.42, 0.95, 0.28, CLAW_BONE, 0.08 + 0.015 * k as f32);
        }
        self.after(0.08, move |m| {
            let mut g = m.g();
            m.crack(&mut g, foot - dir * 0.3, dir, 2.2, [1.0, 0.75, 0.45], 0.1, 0.8);
            m.debris(&mut g, foot, 10.0, 3.0, EARTH, 0.08);
            m.put(g);
            m.blow(at, if crit { 0.8 } else { 0.5 });
            m.dust_ring(foot, 2.0, 0.7);
        });
    }

    /// Schreddern: quick rakes, three one way and three back across, and blood.
    pub fn shred(&mut self, from: Vec3, dir: Vec3, at: Vec3, foot: Vec3, crit: bool) {
        let s = across(dir);
        for k in 0..3 {
            let o = s * 0.0 + up((k as f32 - 1.0) * 0.16);
            self.slash(from + o, dir, 1.4, 0.75, 0.8, 0.2, CLAW_RED, 0.05);
        }
        self.after(0.1, move |m| {
            for k in 0..3 {
                m.slash(from + up((k as f32 - 1.0) * 0.16), dir, 1.4, -0.75, 0.8, 0.2, CLAW_RED, 0.05);
            }
            let mut g = m.g();
            m.spray(&mut g, at, Vec3::Y, 0.9, if crit { 30.0 } else { 18.0 }, (2.0, 5.0), Mark::new(SPARK, at).life(0.7).size(0.05, 0.02).col([0.75, 0.05, 0.05]).grav(-9.0));
            m.put(g);
            m.stain(foot, 0.8, 4.0, BLOOD, 0.7);
            m.blow(at, 0.25);
        });
    }

    /// Wilder Biss: jaws: one stroke down from above, one up from below, closing on the foe at once, and blood.
    pub fn ferocious_bite(&mut self, from: Vec3, dir: Vec3, at: Vec3, foot: Vec3, crit: bool) {
        self.slash(from + up(0.35), dir, 1.5, 1.15, 0.9, 0.45, CLAW_BONE, 0.08);
        self.slash(from - up(0.25), dir, 1.5, -1.15, 0.9, 0.45, CLAW_BONE, 0.08);
        self.after(0.08, move |m| {
            let mut g = m.g();
            m.spray(&mut g, at, -dir, 0.8, if crit { 40.0 } else { 26.0 }, (2.0, 6.0), Mark::new(SPARK, at).life(0.7).size(0.055, 0.02).col([0.75, 0.05, 0.05]).grav(-9.0));
            m.put(g);
            m.spawn(Mark::new(MOTE, at).life(0.2).size(1.0, 0.2).col([1.0, 0.85, 0.8]));
            m.stain(foot, 1.0, 4.0, BLOOD, 0.75);
            m.heavy_blow(at, crit, false);
        });
    }

    /// Nachwachsen: a flower opening round the druid: petals drawn in to them in a spiral, lines of green light going up
    /// through them, a green pool at their feet.
    pub fn regrowth(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(44.0) {
            let a = i as f32 / 44.0 * TAU * 2.0;
            let rr = 2.0 - (i as f32 / 44.0) * 1.0;
            let p = at + lvl(a) * rr + up(0.4 + (i as f32 / 44.0) * 1.4);
            let (rot, spin) = (g.f() * TAU, g.r(5.0));
            self.spawn(Mark::new(LEAF, p).vel(-lvl(a) * 1.5 + Vec3::new(-a.sin(), 0.4, a.cos()) * 1.5).life(1.0).size(0.15, 0.17).col(g.pick(&PETALS)).drag(0.8).rot(rot).spin(spin));
        }
        self.swirl(&mut g, at, 36.0, (0.3, 1.0), (0.0, 0.6), 1.5, 5.0, 0.0, Mark::new(STREAK, at).life(0.6).size(0.04, 0.035).col([0.75, 1.0, 0.55]).alpha(0.75).rot(20.0));
        self.swirl(&mut g, at, 40.0, (0.2, 1.0), (0.0, 0.6), 1.0, 2.5, 0.0, Mark::new(MOTE, at).life(1.0).size(0.16, 0.04).col(SPRING));
        self.put(g);
        self.pool(at, 1.8, 1.6, [0.5, 1.0, 0.35], 0.4);
        self.glow(at + up(1.2), 1.4, 2.6, 0.6, [0.6, 1.0, 0.4], 0.3);
        self.flash(at + up(1.2), LinearRgba::rgb(1.0, 2.0, 0.6), 180_000.0, 8.0, 0.5);
    }

    /// Wucherwurzeln (the druid's): roots winding up round the foe, flowering as they go; the grass grows tall there.
    pub fn bloom_roots(&mut self, at: Vec3) {
        self.roots(at);
        let mut g = self.g();
        for _ in 0..g.n(36.0) {
            let a = g.f() * TAU;
            let p = at + lvl(a) * (0.5 + 0.5 * g.f()) + up(0.3 + g.f() * 1.8);
            let (rot, spin) = (g.f() * TAU, g.r(4.0));
            self.spawn(Mark::new(LEAF, p).vel(up(0.5) + g.v(0.4)).life(1.8).size(0.15, 0.17).col(g.pick(&PETALS)).grav(-0.8).drag(1.0).rot(rot).spin(spin));
        }
        self.swirl(&mut g, at, 30.0, (0.4, 0.9), (0.0, 0.3), 2.0, 4.0, 0.3, Mark::new(STREAK, at).life(0.7).size(0.045, 0.04).col([0.5, 0.9, 0.3]).alpha(0.85).rot(16.0));
        self.put(g);
        self.ground_ring(at, 0.3, 2.4, 0.8, SPRING, 0.6);
        self.glow(at + up(1.0), 1.2, 2.4, 0.6, [0.6, 1.0, 0.4], 0.3);
        self.grow_land(at, 2.8, 14.0);
    }

    /// Prankenhieb: the bear swipes before it, not round: three red gashes torn across the front side by side, three
    /// raked into the ground before it, leaves and turf thrown up off them.
    pub fn swipe(&mut self, at: Vec3, facing: Vec3) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let s = across(f);
        // (high and wide enough to be seen round the bear from behind it)
        for k in 0..3 {
            let h = 1.25 + k as f32 * 0.24;
            self.slash(at + up(h), f, 2.6, 0.18, 1.35, 0.26, SWIPE_RED * (1.0 - 0.1 * k as f32), 0.11 + 0.015 * k as f32);
        }
        let mut g = self.g();
        for k in 0..3 {
            let o = (k as f32 - 1.0) * 0.4;
            self.crack(&mut g, at + f * (1.3 + o) - s * 1.1, (s + f * 0.2).normalize(), 2.2, [1.0, 0.35, 0.25], 0.1, 0.8);
        }
        self.debris(&mut g, at + f * 1.6, 22.0, 4.0, LEAF_GREEN, 0.12);
        self.debris(&mut g, at + f * 1.6, 8.0, 3.0, EARTH, 0.08);
        let base = f.z.atan2(f.x);
        for _ in 0..g.n(8.0) {
            let d = lvl(base + g.r(1.0));
            self.spawn(Mark::new(PUFF, at + d * (1.0 + g.f() * 1.2) + up(0.2)).vel(d * 2.5 + up(0.4)).life(0.9).size(0.4, 1.2).col(DUST).alpha(0.28).drag(1.2));
        }
        self.put(g);
    }

    /// Baumrinde: plates of bark drawn in onto the druid in a spiral, rings of wood going up round them, moss-green light.
    pub fn barkskin(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(40.0) {
            let a = g.f() * TAU;
            let h = 0.2 + g.f() * 1.8;
            let p = at + lvl(a) * 1.8 + up(h);
            let t = 0.5;
            let (rot, spin) = (g.f() * TAU, g.r(8.0));
            self.spawn(Mark::new(LEAF, p).vel((at + up(h) - p) / t + Vec3::new(-a.sin(), 0.0, a.cos()) * 2.0).life(t).size(0.2, 0.14).col(BARK).rot(rot).spin(spin));
        }
        // (rings of wood going up round them, one after another)
        for k in 0..3 {
            let h = 0.4 + 0.6 * k as f32;
            for i in 0..g.n(16.0) {
                let a = i as f32 / 16.0 * TAU;
                let d = lvl(a);
                self.spawn(Mark::new(STREAK, at + d * 1.0 + up(h)).vel(Vec3::new(-d.z, 0.0, d.x) * 3.0 + up(0.6)).life(0.6 + 0.2 * k as f32).size(0.05, 0.045).col([0.85, 0.6, 0.3]).alpha(0.8).rot(10.0));
            }
        }
        self.swirl(&mut g, at, 30.0, (0.4, 0.8), (0.2, 1.8), 1.0, 0.8, 0.0, Mark::new(MOTE, at).life(1.0).size(0.13, 0.03).col([0.65, 0.9, 0.3]));
        self.put(g);
        self.ground_ring(at, 2.2, 0.8, 0.7, [0.85, 0.6, 0.3], 0.7);
        self.glow(at + up(1.0), 1.4, 2.2, 0.6, [0.7, 0.5, 0.2], 0.35);
    }

    /// Macht der Natur, for each treant: the earth heaves where it comes, roots break out, the grass grows tall.
    pub fn treant_rise(&mut self, at: Vec3) {
        let mut g = self.g();
        self.debris(&mut g, at, 18.0, 4.0, EARTH, 0.1);
        self.cracks(&mut g, at, 4, 1.6, [0.6, 0.9, 0.3], 0.08, 1.0);
        self.swirl(&mut g, at, 24.0, (0.2, 0.8), (0.0, 0.3), 1.5, 3.0, 0.0, Mark::new(STREAK, at).life(0.7).size(0.035, 0.03).col([0.5, 0.8, 0.25]).alpha(0.8).rot(18.0));
        self.put(g);
        self.dust_ring(at, 1.8, 0.8);
        self.grow_land(at, 2.4, 20.0);
    }

    /// Knurren: the bear's growl going out at the foe in arcs, and the foe marked with red.
    pub fn growl(&mut self, from: Vec3, at: Vec3) {
        let d = (at - from).with_y(0.0).normalize_or(Vec3::Z);
        let s = across(d);
        let dist = from.distance(at).max(1.0);
        for k in 0..4 {
            self.after(k as f32 * 0.07, move |m| {
                let mut g = m.g();
                for i in 0..g.n(12.0) {
                    let a = (i as f32 / 11.0 - 0.5) * 1.4;
                    let o = (d * a.cos() + s * a.sin()) * 0.8;
                    m.spawn(Mark::new(STREAK, from + up(1.2) + o).vel((d * a.cos() + s * a.sin()) * dist * 1.6).life(0.4).size(0.03, 0.03).col([1.0, 0.8, 0.6]).alpha(0.6).rot(10.0));
                }
                m.put(g);
            });
        }
        self.dust_ring(from, 2.0, 0.6);
        self.after(0.3, move |m| {
            m.glow(at + up(1.4), 1.2, 2.4, 0.5, [1.0, 0.2, 0.1], 0.5);
            m.blow(at + up(1.6), 0.4);
        });
    }

    /// Wilde Regeneration: three throbs of red and green going up through the bear.
    pub fn frenzied_regen(&mut self, at: Vec3) {
        for k in 0..3 {
            self.after(k as f32 * 0.3, move |m| {
                let mut g = m.g();
                let col = if k % 2 == 0 { [1.0, 0.35, 0.25] } else { [0.7, 1.0, 0.45] };
                m.swirl(&mut g, at, 24.0, (0.5, 1.1), (0.0, 0.5), 1.5, 5.0, 0.0, Mark::new(STREAK, at).life(0.5).size(0.045, 0.04).col(col).alpha(0.8).rot(18.0));
                m.swirl(&mut g, at, 24.0, (0.4, 0.9), (0.0, 0.5), 1.5, 3.5, 0.0, Mark::new(MOTE, at).life(0.7).size(0.16, 0.04).col(SPRING));
                m.swirl(&mut g, at, 14.0, (0.4, 0.9), (0.0, 0.5), 1.5, 4.0, 0.0, Mark::new(SPARK, at).life(0.6).size(0.05, 0.014).col([1.0, 0.3, 0.2]).drag(0.5));
                m.put(g);
                m.ground_ring(at, 0.3, 2.2, 0.45, col, 0.75);
                m.glow(at + up(1.0), 1.4, 2.6, 0.3, col, 0.3);
            });
        }
    }

    /// Spurt: wind at the cat's feet, leaves blown back off it, a ring of air.
    pub fn dash_burst(&mut self, at: Vec3, facing: Vec3) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let mut g = self.g();
        self.spray(&mut g, at + up(0.4), -f, 0.5, 40.0, (8.0, 14.0), Mark::new(STREAK, at).life(0.35).size(0.045, 0.035).col([0.95, 1.0, 0.95]).alpha(0.75).rot(30.0));
        self.debris(&mut g, at, 18.0, 3.0, LEAF_GREEN, 0.13);
        self.put(g);
        self.ground_ring(at, 0.3, 2.6, 0.4, [0.95, 1.0, 0.9], 0.7);
        self.dust_ring(at, 1.8, 0.5);
    }

    /// The druid back in their own shape: a whirl of leaves and petals where the animal stood, green light going up.
    pub fn shape_poof(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(60.0) {
            let a = g.f() * TAU;
            let p = at + lvl(a) * (0.3 + 0.7 * g.f()) + up(0.2 + g.f() * 2.0);
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            let col = if g.chance(0.3) { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.62, 0.12] };
            self.spawn(Mark::new(LEAF, p).vel(Vec3::new(-a.sin(), 0.5, a.cos()) * 4.5 + lvl(a) * 1.5).life(1.1).size(0.15, 0.17).col(col).grav(-2.0).drag(1.2).rot(rot).spin(spin));
        }
        self.swirl(&mut g, at, 24.0, (0.4, 1.0), (0.0, 0.5), 4.0, 4.0, 0.0, Mark::new(STREAK, at).life(0.5).size(0.04, 0.035).col([0.7, 1.0, 0.5]).alpha(0.7).rot(20.0));
        self.put(g);
        self.ground_ring(at, 0.3, 2.2, 0.5, SPRING, 0.6);
        self.glow(at + up(1.0), 1.2, 2.4, 0.35, [0.5, 1.0, 0.3], 0.4);
    }

    /// Wildwuchs: a wave of growth rolling out over the land, the grass growing tall behind it, petals thrown up.
    pub fn wild_growth(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.2), 60.0, 0.6, r * 1.2, 1.2, Mark::new(LEAF, at).life(1.0).size(0.08, 0.1).col(LEAF_GREEN).grav(-2.0).drag(1.0).spin(6.0));
        self.ring_of(&mut g, at + up(0.3), 40.0, 0.5, r * 1.1, 1.5, Mark::new(MOTE, at).life(0.9).size(0.12, 0.03).col(SPRING).drag(1.0));
        for _ in 0..g.n(30.0) {
            let (rot, spin) = (g.f() * TAU, g.r(6.0));
            self.spawn(Mark::new(LEAF, at + g.disc(r * 0.8) + up(0.1)).vel(up(2.0 + 2.0 * g.f()) + g.v(0.5)).life(1.6).size(0.08, 0.1).col(g.pick(&PETALS)).grav(-1.5).drag(0.8).rot(rot).spin(spin));
        }
        self.put(g);
        self.ground_ring(at, 0.6, r, 0.9, SPRING, 0.7);
        self.grow_land(at, r * 0.9, 18.0);
        self.flash(at + up(1.5), LinearRgba::rgb(1.0, 2.2, 0.6), 300_000.0, 14.0, 0.6);
    }

    /// Rudelruf: the howl seen: rings of it going out upright before the druid, one after another, a moon written on
    /// the ground under them, and the wolves bounding out from them to where they come.
    pub fn pack_call(&mut self, at: Vec3, wolves: &[Vec3]) {
        let mid = if wolves.is_empty() { at } else { wolves.iter().copied().sum::<Vec3>() / wolves.len() as f32 };
        let f = (mid - at).with_y(0.0).normalize_or(Vec3::Z);
        let s = across(f);
        let c = at + up(1.7) + f * 0.6;
        // (the howl: rings standing upright, facing the way the druid faces, going out one after another)
        for k in 0..3 {
            self.after(k as f32 * 0.13, move |m| {
                let mut g = m.g();
                let n = g.n(30.0).max(12);
                for i in 0..n {
                    let a = i as f32 / n as f32 * TAU;
                    let o = s * a.cos() + Vec3::Y * a.sin();
                    m.spawn(Mark::new(MOTE, c + o * 0.5 + f * 0.3 * k as f32).vel(o * 6.0 + f * 3.0).life(0.45).size(0.16, 0.05).col(SPIRIT).alpha(1.0 - 0.2 * k as f32).drag(1.5));
                    if i % 2 == 0 {
                        m.spawn(Mark::new(STREAK, c + o * 0.6).vel(o * 7.0 + f * 3.0).life(0.3).size(0.05, 0.04).col([0.75, 1.0, 0.85]).alpha(0.7).rot(7.0));
                    }
                }
                m.put(g);
            });
        }
        self.glow(c, 1.0, 2.2, 0.35, SPIRIT, 0.4);
        self.seal(Seal::new(School::Nature, 3.0, 0.12, 1.6).on_ground().style(style::MOON).colour(bright(SPIRIT, 1.6)).spin(0.5).fade(0.5), Transform::from_translation(at));
        self.ground_ring(at, 0.5, 6.0, 0.8, SPIRIT, 0.6);
        for w in wolves.iter().take(4) {
            let d = (*w - at).with_y(0.0).normalize_or(f);
            let from = at + d * 0.6;
            let len = (w.distance(at) + 3.0).min(8.0);
            let bow = 1.4 * across(f).dot(d).signum();
            self.after(0.15, move |m| m.wolf_run(from, d, len, 0.6, bow));
        }
        self.shake(0.2);
    }
}

// ------------------------------------------------------------------------------------------------ the necromancer

impl MagicFx {
    /// Verderbnis: dark tendrils writhing up round the foe, taller than it, smoke at its feet, a violet circle under it
    /// for a moment, a sick glow.
    pub fn corruption(&mut self, at: Vec3) {
        let mut g = self.g();
        for strand in 0..5 {
            let a0 = strand as f32 / 5.0 * TAU + g.r(0.4);
            for i in 0..g.n(16.0) {
                let t = i as f32 / 16.0;
                let a = a0 + (t * 9.0).sin() * 0.5;
                let p = at + lvl(a) * (1.3 - 0.6 * t) + up(t * 3.5);
                self.spawn(Mark::new(STREAK, p).vel(up(1.8) + lvl(a + 1.5) * 1.0).life(0.7 + 0.4 * t).size(0.07, 0.05).col([0.62, 0.24, 0.95]).alpha(0.9).rot(12.0));
                if i % 4 == 0 {
                    self.spawn(Mark::new(MOTE, p).vel(up(0.8)).life(0.6).size(0.12, 0.03).col([0.6, 1.0, 0.35]).alpha(0.8));
                }
            }
        }
        for _ in 0..g.n(8.0) {
            self.spawn(Mark::new(PUFF, at + g.disc(0.9) + up(0.2)).vel(up(0.4) + g.v(0.3)).life(1.6).size(0.5, 1.4).col(SHADE).alpha(0.4).drag(1.0));
        }
        self.put(g);
        self.glow(at + up(1.4), 1.2, 2.8, 0.6, [0.55, 0.3, 0.85], 0.4);
        self.stain(at, 1.2, 3.0, [0.06, 0.02, 0.08], 0.5);
        self.seal(Seal::new(School::Shadow, 1.6, 0.12, 1.2).on_ground().style(style::RUNES).sides(7.0).colour(Vec3::new(1.2, 0.35, 1.9)).spin(-0.9).fade(0.45), Transform::from_translation(at));
    }

    /// A dead one called up out of the ground: splinters of bone jumping out of it, ghost fire, dust, the grave's ring.
    pub fn grave_rise(&mut self, at: Vec3) {
        let mut g = self.g();
        self.spray(&mut g, at + up(0.1), Vec3::Y, 0.5, 30.0, (3.0, 7.0), Mark::new(SHARD, at).life(0.7).size(0.06, 0.025).col(BONE).grav(-14.0));
        self.swirl(&mut g, at, 30.0, (0.3, 0.9), (0.0, 0.2), 1.0, 2.0, 0.3, Mark::new(FLAME, at).life(0.6).size(0.25, 0.5).col(GHOST_FIRE).alpha(0.75));
        self.debris(&mut g, at, 10.0, 3.0, EARTH, 0.08);
        self.put(g);
        self.dust_ring(at, 1.5, 0.7);
        self.ground_ring(at, 0.3, 2.0, 0.6, [0.55, 1.0, 0.6], 0.6);
        self.pool(at, 1.2, 1.5, [0.3, 0.8, 0.45], 0.3);
    }

    /// Lebensentzug, each tick: a crimson thread from the foe to the necromancer, hanging slack between them, that stays
    /// until the next; life running along it in drops.
    pub fn drain_tick(&mut self, from: Vec3, to: Vec3) {
        let sag = (from.distance(to) * 0.08).clamp(0.3, 1.4);
        let pts: Vec<Vec3> = (0..=10)
            .map(|i| {
                let k = i as f32 / 10.0;
                from.lerp(to, k) - up(sag * 4.0 * k * (1.0 - k))
            })
            .collect();
        // (a line of light is brightest at its far end, so it is drawn both ways, for the thread to be even)
        let back: Vec<Vec3> = pts.iter().rev().copied().collect();
        self.line(pts, Vec3::new(2.2, 0.18, 0.4), 0.2, 0.7);
        self.line(back, Vec3::new(2.2, 0.18, 0.4), 0.2, 0.7);
        let mut g = self.g();
        self.draw_in(&mut g, &[from], to, 10.0, 0.45, [1.0, 0.2, 0.25], 0.12);
        self.put(g);
        self.glow(to, 0.6, 1.2, 0.3, [1.0, 0.2, 0.25], 0.35);
        self.glow(from, 0.8, 1.4, 0.25, [0.6, 0.1, 0.4], 0.35);
    }

    /// Knochenspeer: splinters of bone driven along the line, and spikes of it coming up out of the ground after it.
    pub fn bone_spear(&mut self, from: Vec3, to: Vec3) {
        let d = (to - from).normalize_or(Vec3::Z);
        let len = from.distance(to);
        let mut g = self.g();
        self.along(&mut g, from, to, 50.0, 0.15, d * 30.0, 2.0, Mark::new(SHARD, from).life(0.25).size(0.07, 0.025).col(BONE));
        self.put(g);
        self.line(vec![from, from + d * len * 0.5, to], Vec3::new(2.0, 1.9, 1.6), 0.14, 0.35);
        let foot = Vec3::new(from.x, from.y - 1.4, from.z);
        let flat = d.with_y(0.0).normalize_or(Vec3::Z);
        for k in 0..8 {
            let p = foot + flat * (2.0 + k as f32 * len / 9.0);
            self.after(k as f32 * 0.035, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p, Vec3::Y, 0.25, 6.0, (5.0, 8.0), Mark::new(SHARD, p).life(0.4).size(0.13, 0.05).col(BONE).grav(-10.0));
                m.spawn(Mark::new(PUFF, p + up(0.2)).vel(up(0.5)).life(0.9).size(0.3, 1.0).col([0.3, 0.25, 0.32]).alpha(0.35));
                m.put(g);
            });
        }
        self.blow(to, 0.4);
    }

    /// Furcht: a scream seen: dark smoke thrown off the foe in a ring, lines shooting up off it, runes spun out fast, and
    /// a violet ring going out from it over the ground (the terror spreading).
    pub fn fear(&mut self, at: Vec3) {
        let mut g = self.g();
        let c = at + up(1.2);
        self.ring_of(&mut g, c - up(0.6), 22.0, 0.4, 5.0, 0.3, Mark::new(PUFF, c).life(1.1).size(0.6, 1.9).col(SHADE).alpha(0.5).drag(1.4));
        self.spray(&mut g, c + up(0.5), Vec3::Y, 0.5, 32.0, (9.0, 15.0), Mark::new(STREAK, c).life(0.35).size(0.06, 0.045).col([0.8, 0.6, 1.0]).alpha(0.85).rot(20.0));
        for i in 0..g.n(10.0) {
            let a = i as f32 / 10.0 * TAU;
            self.spawn(Mark::new(RUNE, c + lvl(a) * 0.9).vel(Vec3::new(-a.sin(), 0.1, a.cos()) * 4.0 + lvl(a) * 2.5).life(0.8).size(0.6, 0.35).col(VIOLET).spin(6.0).drag(1.0));
        }
        self.put(g);
        self.glow(c + up(0.4), 1.2, 2.6, 0.45, [0.9, 0.85, 1.0], 0.35);
        self.ground_ring(at, 0.4, 4.5, 0.7, VIOLET, 0.85);
        self.after(0.12, move |m| m.ground_ring(at, 0.3, 3.0, 0.6, [0.85, 0.7, 1.0], 0.5));
    }

    /// Leichenexplosion: the dead burst: bone flung all ways, a gout of sick green-violet gas, dark blood.
    pub fn corpse_explosion(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        let c = at + up(0.6);
        self.spray(&mut g, c, Vec3::Y, 1.0, 70.0, (5.0, 12.0), Mark::new(SHARD, c).life(0.8).size(0.2, 0.07).col(BONE).grav(-12.0).drag(0.4));
        self.spray(&mut g, c, Vec3::Y, 1.0, 36.0, (3.0, 8.0), Mark::new(SPARK, c).life(0.8).size(0.06, 0.025).col([0.6, 0.06, 0.05]).grav(-12.0));
        for _ in 0..g.n(20.0) {
            let col = if g.chance(0.5) { [0.4, 0.55, 0.12] } else { [0.3, 0.1, 0.36] };
            self.spawn(Mark::new(PUFF, c + g.v(0.6)).vel(g.dir() * (1.5 + 2.5 * g.f()) + up(1.4)).life(2.0).size(0.8, 2.8).col(col).alpha(0.5).drag(0.9));
        }
        self.put(g);
        self.ground_ring(at, 0.4, r, 0.55, [0.75, 0.45, 1.0], 0.85);
        self.stain(at, r * 0.7, 5.0, BLOOD, 0.55);
        self.glow(c, 2.5, 5.0, 0.3, [0.6, 0.9, 0.4], 0.45);
        self.flash(c, LinearRgba::rgb(1.2, 1.4, 0.8), 350_000.0, 12.0, 0.4);
        self.shake(0.25);
    }

    /// Knochenpanzer: plates of bone going round the necromancer at three heights, a violet light in them.
    pub fn bone_armor(&mut self, at: Vec3) {
        let mut g = self.g();
        for h in [0.6f32, 1.2, 1.8] {
            for i in 0..g.n(10.0) {
                let a = i as f32 / 10.0 * TAU + h * 2.0;
                let d = lvl(a);
                self.spawn(Mark::new(SHARD, at + d * 0.9 + up(h)).vel(Vec3::new(-d.z, 0.0, d.x) * 4.0 - d * 0.6).life(0.7).size(0.08, 0.04).col(BONE).drag(0.5));
            }
        }
        self.put(g);
        self.glow(at + up(1.2), 1.2, 2.4, 0.5, [0.5, 0.2, 0.9], 0.35);
        self.ground_ring(at, 1.6, 0.5, 0.6, [0.75, 0.6, 1.0], 0.55);
    }

    /// Seuchenwolke laid: a puddle of plague spreading, its first breath of smoke.
    pub fn plague_cloud_cast(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.3), 20.0, 0.5, r * 0.4, 0.3, Mark::new(PUFF, at).life(1.6).size(0.6, 2.2).col(PLAGUE_SMOKE).alpha(0.4).drag(0.8));
        self.put(g);
        self.plague_puff(at + up(0.6), 0.5);
        self.ground_ring(at, 0.4, r, 0.7, PLAGUE, 0.5);
    }

    /// Totenpakt: the servants given up: their life drawn to the necromancer in red, and a dark red ring about them.
    pub fn death_pact(&mut self, at: Vec3, from: &[Vec3]) {
        let mut g = self.g();
        let to = at + up(1.2);
        self.draw_in(&mut g, from, to, 20.0, 0.55, [1.0, 0.15, 0.18], 0.15);
        for f in from.iter().take(6) {
            for _ in 0..g.n(5.0) {
                self.spawn(Mark::new(PUFF, *f + up(0.6) + g.v(0.4)).vel(up(0.6) + g.v(0.4)).life(1.0).size(0.4, 1.2).col(SHADE).alpha(0.5).drag(1.0));
            }
        }
        self.put(g);
        self.after(0.5, move |m| {
            m.ground_ring(at, 2.6, 0.5, 0.6, CRIMSON, 0.8);
            m.glow(at + up(1.2), 1.5, 3.0, 0.5, [1.0, 0.15, 0.2], 0.45);
            m.flash(at + up(1.5), LinearRgba::rgb(2.2, 0.3, 0.4), 250_000.0, 10.0, 0.5);
        });
    }

    /// Knochengolem: the ground heaves and bone breaks up out of it in a great spray, a violet ring going out.
    pub fn golem_rise(&mut self, at: Vec3) {
        let mut g = self.g();
        self.spray(&mut g, at + up(0.2), Vec3::Y, 0.6, 70.0, (4.0, 10.0), Mark::new(SHARD, at).life(0.9).size(0.08, 0.03).col(BONE).grav(-14.0));
        self.debris(&mut g, at, 30.0, 5.0, EARTH, 0.12);
        self.cracks(&mut g, at, 6, 3.5, [0.7, 0.5, 1.0], 0.12, 1.4);
        self.put(g);
        self.dust_ring(at, 3.0, 1.2);
        self.ground_ring(at, 0.6, 4.5, 0.7, [0.7, 0.5, 1.0], 0.8);
        self.flash(at + up(1.5), LinearRgba::rgb(1.6, 1.3, 2.0), 300_000.0, 12.0, 0.5);
    }

    /// Seelenernte: pale souls torn out of every foe about the necromancer and drawn into them, rings of pale blue light
    /// going out (light, not smoke: a dark smoke on grass reads as dirt).
    pub fn soul_harvest(&mut self, at: Vec3, r: f32, from: &[Vec3]) {
        let mut g = self.g();
        let from: Vec<Vec3> = from.iter().map(|p| *p + up(1.2)).collect();
        self.draw_in(&mut g, &from, at + up(1.2), 14.0, 0.6, SOUL, 0.16);
        for f in from.iter().take(8) {
            self.spawn(Mark::new(GLOW, *f).life(0.4).size(1.2, 0.4).col([0.5, 0.8, 1.0]).alpha(0.45));
        }
        self.ring_of(&mut g, at + up(0.8), 36.0, 0.6, r * 1.6, 0.3, Mark::new(STREAK, at).life(0.4).size(0.05, 0.04).col(SOUL).alpha(0.7).rot(8.0));
        self.ring_of(&mut g, at + up(0.5), 10.0, 0.6, r * 1.2, 0.3, Mark::new(PUFF, at).life(0.8).size(0.4, 1.2).col([0.1, 0.12, 0.2]).alpha(0.18).drag(1.5));
        self.put(g);
        self.ground_ring(at, 0.6, r, 0.5, [0.5, 0.75, 1.0], 0.8);
        self.after(0.12, move |m| m.ground_ring(at, 0.4, r * 0.75, 0.55, [0.75, 0.9, 1.0], 0.5));
        self.after(0.6, move |m| m.glow(at + up(1.2), 1.0, 2.6, 0.4, [0.55, 0.85, 1.0], 0.45));
    }

    /// Blutnova: the necromancer's own blood thrown out in crimson rings of light, a thin red haze, drops falling, the
    /// ground stained (the haze kept faint: a dark red smoke on grass reads as dirt).
    pub fn blood_nova(&mut self, at: Vec3, r: f32) {
        // (the light is a deep red leaning to magenta, and not bright: a bright red added over green grass turns orange or
        // pink; a thin dark red haze under it, low enough not to read as dirt, keeps it crimson)
        let red = [0.8, 0.0, 0.16];
        let mut g = self.g();
        self.ring_of(&mut g, at + up(1.0), 40.0, 0.5, r * 1.8, 0.3, Mark::new(STREAK, at).life(0.4).size(0.06, 0.045).col(red).alpha(0.85).rot(8.0));
        self.ring_of(&mut g, at + up(0.8), 12.0, 0.5, r * 1.4, 0.4, Mark::new(PUFF, at).life(0.7).size(0.4, 1.3).col([0.4, 0.0, 0.04]).alpha(0.33).drag(1.6));
        self.ring_of(&mut g, at + up(1.0), 40.0, 0.4, r * 1.6, 3.0, Mark::new(SPARK, at).life(0.7).size(0.06, 0.025).col([0.95, 0.05, 0.18]).grav(-10.0).drag(0.5));
        self.put(g);
        self.ground_ring(at, 0.5, r, 0.6, red, 0.95);
        self.after(0.1, move |m| m.ground_ring(at, 0.4, r * 0.7, 0.6, [0.9, 0.12, 0.3], 0.6));
        self.after(0.2, move |m| m.ground_ring(at, 0.3, r * 0.45, 0.5, red, 0.45));
        self.stain(at, 2.0, 5.0, BLOOD, 0.6);
        self.glow(at + up(1.0), 2.0, 4.0, 0.3, [1.0, 0.1, 0.1], 0.5);
        self.flash(at + up(1.2), LinearRgba::rgb(2.4, 0.3, 0.3), 400_000.0, 14.0, 0.45);
        self.shake(0.3);
    }
}

impl MagicFx {
    /// The healing stream reaching someone: a splash of water at them, drops falling.
    pub fn stream_heal(&mut self, at: Vec3) {
        let mut g = self.g();
        self.spray(&mut g, at + up(1.2), Vec3::Y, 0.8, 16.0, (1.5, 3.0), Mark::new(MOTE, at).life(0.7).size(0.1, 0.03).col(WATER).grav(-7.0));
        self.put(g);
        self.ground_ring(at, 0.3, 1.2, 0.5, WATER, 0.5);
    }
}
