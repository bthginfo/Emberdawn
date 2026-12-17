//! What the ascents' abilities look like (see `combat::ascension`): each made after one of the spell effects on Patch
//! (see `magic::arcana` for whose, and `CREDITS.md`), of its solid shapes ([`Form`]) and of the marks, strokes and
//! seals every spell here is made of. The colours are the effects' own where they had them (the Sandbox's ice
//! `#8adaff`/`#3e737a`/`#f2feff`, its meteor's `#ff6a12`/`#fff3d0`, its beam's `#3ec6ff`, its snare's violet, its
//! sphere's red; Ultra Elements' presets for the others).

use super::arcana::{style, Form, Shape};
use super::kind::*;
use super::{MagicFx, Mark};
use bevy::prelude::*;

const TAU: f32 = std::f32::consts::TAU;

// ---- the palettes
const ICE: [f32; 3] = [0.54, 0.85, 1.0];
const ICE_DEEP: [f32; 3] = [0.24, 0.45, 0.48];
const ICE_RIM: [f32; 3] = [0.95, 0.99, 1.0];
const MIST: [f32; 3] = [0.85, 0.94, 1.0];
const ROCK: [f32; 3] = [0.43, 0.4, 0.37];
const CHAR: [f32; 3] = [0.17, 0.14, 0.12];
const LAVA: [f32; 3] = [1.0, 0.42, 0.07];
const HOT: [f32; 3] = [1.0, 0.95, 0.82];
const FLAME_MID: [f32; 3] = [1.0, 0.69, 0.18];
const FLAME_EDGE: [f32; 3] = [1.0, 0.24, 0.06];
const SMOKE: [f32; 3] = [0.3, 0.25, 0.22];
const SUN_GOLD: [f32; 3] = [1.0, 0.82, 0.42];
const SUN_WHITE: [f32; 3] = [1.0, 0.97, 0.86];
const BLUE_CORE: [f32; 3] = [0.83, 0.96, 1.0];
const BLUE_OUT: [f32; 3] = [0.24, 0.62, 1.0];
const VOLT: [f32; 3] = [0.55, 0.3, 1.0];
const VOLT_HI: [f32; 3] = [0.9, 0.82, 1.0];
const WATER: [f32; 3] = [0.1, 0.45, 0.8];
const FOAM: [f32; 3] = [0.85, 0.97, 1.0];
const KRAKEN: [f32; 3] = [0.62, 0.12, 0.2];
const KRAKEN_DEEP: [f32; 3] = [0.2, 0.03, 0.1];
const WIND: [f32; 3] = [0.75, 0.95, 0.85];
const WIND_HI: [f32; 3] = [0.95, 1.0, 0.97];
const DUST: [f32; 3] = [0.66, 0.52, 0.36];
const AURORA_LO: [f32; 3] = [0.25, 1.0, 0.55];
const AURORA_HI: [f32; 3] = [0.65, 0.3, 1.0];
const VINE: [f32; 3] = [0.24, 0.42, 0.14];
const VINE_GLOW: [f32; 3] = [0.5, 1.0, 0.35];
const AEGIS: [f32; 3] = [1.0, 0.75, 0.9];
const AEGIS_RIM: [f32; 3] = [1.0, 0.9, 0.6];
const PLASMA: [f32; 3] = [1.0, 0.35, 0.18];
const PLASMA_HOT: [f32; 3] = [1.0, 0.85, 0.6];
const STORM: [f32; 3] = [0.35, 0.4, 0.5];
const VOID: [f32; 3] = [0.02, 0.0, 0.04];
const VOID_FIRE: [f32; 3] = [0.6, 0.22, 1.0];
const ACID: [f32; 3] = [0.6, 1.0, 0.2];
const ACID_DEEP: [f32; 3] = [0.25, 0.55, 0.08];
const GAS: [f32; 3] = [0.62, 0.75, 0.25];

fn up(y: f32) -> Vec3 {
    Vec3::Y * y
}

fn lvl(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

fn v3(c: [f32; 3]) -> Vec3 {
    Vec3::new(c[0], c[1], c[2])
}

fn flat(d: Vec3) -> Vec3 {
    d.with_y(0.0).normalize_or(Vec3::Z)
}

impl MagicFx {
    // ============================================================================================ Krieger · Sonnenklinge

    /// Strahlenlanze (after Ultra Elements' Radiant Lance): the hero gone through the foes as a lance of light: a
    /// white-gold beam along the way, its wake of light fading, rays and motes thrown off it, the ground scorched.
    pub fn radiant_lance(&mut self, from: Vec3, to: Vec3) {
        let d = to - from;
        let len = d.length().max(0.5);
        let dir = d / len;
        self.form(Form::new(Shape::Beam { dir, len, r0: 0.55, r1: 0.25 }, from + up(1.1), style::ENERGY, SUN_GOLD, SUN_WHITE, 0.55).grow(0.12).fade(0.4).glow(1.6));
        self.form(Form::new(Shape::Beam { dir, len, r0: 1.3, r1: 0.6 }, from + up(1.1), style::ENERGY, [1.0, 0.6, 0.25], SUN_GOLD, 0.45).grow(0.1).fade(0.35).glow(0.6));
        let mut g = self.g();
        self.along(&mut g, from + up(1.1), to + up(1.1), 40.0, 0.5, Vec3::ZERO, 2.0, Mark::new(MOTE, from).life(0.8).size(0.22, 0.05).col(SUN_WHITE));
        self.along(&mut g, from + up(0.2), to + up(0.2), 18.0, 0.3, up(1.0), 0.8, Mark::new(SPARK, from).life(0.7).size(0.07, 0.02).col(SUN_GOLD).grav(-2.0));
        self.star_rays(&mut g, to + up(1.1), 8, 9.0, SUN_WHITE, 0.08, 0.35);
        for k in 0..4 {
            let p = from.lerp(to, k as f32 / 3.0);
            self.stain(p, 1.0, 2.5, [0.22, 0.15, 0.06], 0.5);
        }
        self.put(g);
        self.line(vec![from + up(1.1), to + up(1.1)], Vec3::new(2.4, 2.0, 1.2), 0.12, 0.3);
        self.flash(to + up(1.2), LinearRgba::rgb(2.4, 2.0, 1.2), 90_000.0, 10.0, 0.3);
    }

    /// Richtspruch, called: a circle written in the sky over the place, and a ring on the ground where it will fall.
    pub fn judgment_call(&mut self, at: Vec3, r: f32, delay: f32) {
        self.sky_circles_styled(at + up(9.0), r * 0.9, delay, crate::data::School::Holy, super::seal::style::SUN);
        self.ground_ring(at, r, r * 0.95, delay + 0.1, SUN_GOLD, 0.6);
        self.pool(at, r, delay + 0.3, SUN_GOLD, 0.35);
    }

    /// Richtspruch, falling (after Ultra Elements' Judgment): a pillar of light out of the sky onto the place, a
    /// narrower white one inside it, the ground ringed with gold and light going up from it.
    pub fn judgment_fall(&mut self, at: Vec3, r: f32) {
        let top = at + up(36.0);
        self.form(Form::new(Shape::Beam { dir: -Vec3::Y, len: 36.0, r0: r * 0.55, r1: r * 0.75 }, top, style::ENERGY, SUN_GOLD, SUN_WHITE, 0.9).grow(0.08).fade(0.6).glow(1.4));
        self.form(Form::new(Shape::Beam { dir: -Vec3::Y, len: 36.0, r0: r * 0.2, r1: r * 0.3 }, top, style::ENERGY, SUN_WHITE, [1.0, 1.0, 1.0], 0.7).grow(0.05).fade(0.4).glow(2.0));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: r * 0.95, thick: 0.12 }, at + up(0.15), style::ENERGY, SUN_GOLD, SUN_WHITE, 1.2).grow(0.15).fade(0.6));
        let mut g = self.g();
        self.ring_of(&mut g, at, 30.0, r * 0.9, 1.5, 3.0, Mark::new(MOTE, at).life(1.2).size(0.25, 0.05).col(SUN_WHITE));
        self.swirl(&mut g, at, 40.0, (0.2, r * 0.7), (0.0, 2.0), 2.0, 6.0, 0.0, Mark::new(SPARK, at).life(1.0).size(0.08, 0.02).col(SUN_GOLD));
        self.star_rays(&mut g, at + up(1.0), 12, 14.0, SUN_WHITE, 0.1, 0.4);
        self.put(g);
        self.ground_ring(at, 0.6, r * 1.8, 0.7, SUN_WHITE, 0.9);
        self.stain(at, r * 0.8, 4.0, [0.25, 0.18, 0.08], 0.55);
        self.flash(at + up(3.0), LinearRgba::rgb(3.0, 2.6, 1.6), 260_000.0, r * 4.0, 0.5);
        self.shake(0.45);
    }

    /// Supernova, gathering: a small sun about the hero, growing, light drawn into it.
    pub fn supernova_gather(&mut self, at: Vec3, secs: f32) {
        let c = at + up(1.3);
        self.form(Form::new(Shape::Ball { r: 1.0, hemi: false }, c, style::ENERGY, SUN_GOLD, SUN_WHITE, secs + 0.05).grow(secs).fade(0.05).glow(1.8));
        let mut g = self.g();
        self.swirl(&mut g, c, 60.0, (3.0, 7.0), (-1.0, 2.0), 3.0, 0.0, 6.0, Mark::new(MOTE, c).life(secs).size(0.2, 0.02).col(SUN_WHITE));
        self.put(g);
        self.ground_ring(at, 6.0, 1.0, secs, SUN_GOLD, 0.5);
    }

    /// Supernova, bursting (after Ultra Elements' Supernova): the sun blown out to the edge of its reach and gone, a
    /// shell of light behind it, rings over the ground, rays and a blinding flash.
    pub fn supernova(&mut self, at: Vec3, r: f32) {
        let c = at + up(1.3);
        self.form(Form::new(Shape::Ball { r, hemi: false }, c, style::ENERGY, [1.0, 0.55, 0.2], SUN_WHITE, 0.8).grow(0.3).fade(0.55).glow(1.4));
        self.form(Form::new(Shape::Ball { r: r * 1.1, hemi: true }, at, style::SHELL, SUN_GOLD, SUN_WHITE, 1.0).grow(0.35).fade(0.6));
        let mut g = self.g();
        self.spray(&mut g, c, Vec3::Y, 1.0, 120.0, (8.0, 22.0), Mark::new(SPARK, c).life(0.9).size(0.12, 0.03).col(SUN_GOLD).drag(1.5));
        self.star_rays(&mut g, c, 16, 22.0, SUN_WHITE, 0.14, 0.45);
        self.ring_of(&mut g, at, 40.0, 1.0, r * 2.0, 0.8, Mark::new(PUFF, at).life(1.0).size(1.2, 2.6).col([1.0, 0.85, 0.6]).alpha(0.35).drag(2.0));
        self.put(g);
        for k in 0..3 {
            self.after(k as f32 * 0.12, move |m| m.ground_ring(at, 1.0, r * (1.4 + k as f32 * 0.3), 0.8, if k == 0 { SUN_WHITE } else { SUN_GOLD }, 0.85));
        }
        self.stain(at, r * 0.7, 5.0, [0.22, 0.14, 0.05], 0.5);
        self.flash(c, LinearRgba::rgb(3.5, 2.8, 1.6), 500_000.0, r * 4.0, 0.6);
        self.shake(0.7);
    }

    // ============================================================================================ Krieger · Erdenbrecher

    /// Erdspitzen (after the Sandbox's Earthen Spire): spires of rock, red heat in their cracks, bursting out of the
    /// ground one after another along the way, leaning forward, stones and dust thrown up at each.
    pub fn earthen_spires(&mut self, from: Vec3, dir: Vec3, len: f32, ground: impl Fn(Vec3) -> f32) {
        let d = flat(dir);
        let side = Vec3::Y.cross(d);
        let n = (len / 1.6).ceil() as u32;
        let mut g = self.g();
        for i in 0..n {
            let k = (i as f32 + 0.8) / n as f32;
            let delay = i as f32 * 0.045;
            for _ in 0..2 {
                let mut p = from + d * len * k + side * g.r(1.0);
                p.y = ground(p);
                let lean = (Vec3::Y + d * g.range(0.15, 0.45) + side * g.r(0.3)).normalize();
                let h = g.range(1.6, 3.2) * (0.7 + 0.5 * k);
                let r = g.range(0.35, 0.6);
                self.form(Form::new(Shape::Spike { dir: lean, len: h, r, sides: 5, twist: g.f() }, p, style::ROCK, ROCK, LAVA, 1.9).grow(0.12).fade(0.6).delay(delay));
                self.after(delay, move |m| {
                    let mut g = m.g();
                    m.debris(&mut g, p, 5.0, 4.0, ROCK, 0.2);
                    m.spawn(Mark::new(PUFF, p + up(0.3)).vel(up(1.0) + g.v(0.8)).life(1.2).size(0.8, 2.0).col(DUST).alpha(0.45));
                    m.put(g);
                });
            }
        }
        self.crack(&mut g, from, d, len, LAVA, 0.08, 1.6);
        self.put(g);
        self.shake(0.35);
    }

    /// Aufbruch (after Ultra Elements' Upheaval): slabs of rock thrust up out of the ground about the place, leaning
    /// out, the ground between them cracked and glowing.
    pub fn upheaval(&mut self, at: Vec3, r: f32, ground: impl Fn(Vec3) -> f32) {
        let mut g = self.g();
        let n = 9;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + g.r(0.3);
            let dist = r * g.range(0.35, 0.85);
            let mut p = at + lvl(a) * dist;
            p.y = ground(p);
            let size = Vec3::new(g.range(1.2, 2.0), g.range(2.2, 3.8), g.range(0.6, 1.0));
            let rot = Quat::from_rotation_y(-a + g.r(0.4)) * Quat::from_rotation_z(g.range(0.2, 0.55)) * Quat::from_rotation_x(g.r(0.2));
            self.form(Form::new(Shape::Slab { size, rot }, p + up(size.y * 0.3), style::ROCK, ROCK, LAVA, 2.2).grow(0.18).fade(0.7).delay(i as f32 * 0.025));
            self.debris(&mut g, p, 6.0, 6.0, ROCK, 0.25);
        }
        self.cracks(&mut g, at, 7, r * 0.9, LAVA, 0.09, 2.0);
        self.put(g);
        self.dust_ring(at, r, 1.0);
        self.flash(at + up(1.0), LinearRgba::rgb(1.8, 0.8, 0.3), 80_000.0, r * 2.0, 0.3);
        self.shake(0.6);
    }

    /// Glutspalte (after Ultra Elements' Fissure): the ground torn open along the way, molten glow in the tear, rock
    /// lips standing at its edges.
    pub fn fissure(&mut self, from: Vec3, dir: Vec3, len: f32, secs: f32, ground: impl Fn(Vec3) -> f32) {
        let d = flat(dir);
        let side = Vec3::Y.cross(d);
        let mut g = self.g();
        for k in 0..4 {
            let a = from + d * len * k as f32 / 4.0;
            self.crack(&mut g, a, d, len / 4.0 + 0.4, LAVA, 0.22, secs);
        }
        let n = (len / 1.2) as u32;
        for i in 0..n {
            let k = (i as f32 + 0.5) / n as f32;
            for s in [-1.0f32, 1.0] {
                let mut p = from + d * len * k + side * s * g.range(0.6, 1.0);
                p.y = ground(p);
                let lean = (Vec3::Y * 0.6 + side * s * 0.8 + d * g.r(0.2)).normalize();
                self.form(Form::new(Shape::Spike { dir: lean, len: g.range(0.6, 1.3), r: g.range(0.3, 0.5), sides: 4, twist: g.f() }, p, style::ROCK, CHAR, LAVA, secs).grow(0.1).fade(0.5).delay(k * 0.25));
            }
        }
        self.put(g);
        self.shake(0.5);
    }

    /// The fissure burning: flames licking up out of it, embers rising.
    pub fn fissure_air(&mut self, from: Vec3, to: Vec3, dt: f32) {
        let mut g = self.g();
        self.along(&mut g, from + up(0.1), to + up(0.1), 30.0 * dt * 10.0, 0.3, up(1.6), 0.4, Mark::new(FLAME, from).life(0.5).size(0.4, 0.15).col(FLAME_MID).alpha(0.9));
        self.along(&mut g, from, to, 12.0 * dt * 10.0, 0.4, up(2.5), 0.8, Mark::new(SPARK, from).life(1.2).size(0.05, 0.01).col(LAVA).grav(0.5));
        self.put(g);
    }

    // ============================================================================================ Magier · Frostfürst

    /// Eislanze (after the Sandbox's Frost Lance): a lance of ice flying the length of its way, mist streaming from it,
    /// and a cluster of crystals bursting up where it ends.
    pub fn frost_lance(&mut self, from: Vec3, to: Vec3, ground: impl Fn(Vec3) -> f32) {
        let d = to - from;
        let len = d.length().max(0.5);
        let dir = d / len;
        let speed = 55.0;
        let secs = len / speed;
        self.form(Form::new(Shape::Spike { dir, len: 2.6, r: 0.26, sides: 6, twist: 0.0 }, from - dir * 1.3, style::CRYSTAL, ICE, ICE_DEEP, secs + 0.05).grow(0.05).fade(0.05).vel(dir * speed).glow(1.3));
        let steps = (len / 2.0) as u32;
        for i in 0..steps {
            let k = i as f32 / steps.max(1) as f32;
            let p = from.lerp(to, k);
            self.after(secs * k, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p, -dir, 0.5, 4.0, (0.5, 2.0), Mark::new(PUFF, p).life(1.1).size(0.4, 1.2).col(MIST).alpha(0.4).drag(1.5));
                m.spray(&mut g, p, -dir, 0.6, 3.0, (2.0, 6.0), Mark::new(SHARD, p).life(0.5).size(0.12, 0.04).col(ICE_RIM).grav(-6.0));
                m.put(g);
            });
        }
        let mut end = to;
        end.y = ground(to);
        self.after(secs, move |m| {
            let mut g = m.g();
            for _ in 0..7 {
                let lean = (Vec3::Y + g.v(0.7) + dir * 0.4).normalize();
                m.form(Form::new(Shape::Spike { dir: lean, len: g.range(0.8, 2.2), r: g.range(0.18, 0.35), sides: 6, twist: g.f() }, end + g.disc(0.8), style::CRYSTAL, ICE, ICE_DEEP, 2.0).grow(0.1).fade(0.6));
            }
            m.put(g);
            m.frost_burst(end + up(1.0), 1.2);
            m.ground_ring(end, 0.4, 4.0, 0.5, ICE, 0.8);
            m.stain(end, 2.5, 4.0, [0.75, 0.9, 1.0], 0.5);
        });
        self.flash(from, LinearRgba::rgb(0.8, 1.6, 2.4), 50_000.0, 8.0, 0.25);
    }

    /// Gletscherkrone (after the Sandbox's Glacial Crown): a crown of tall ice spires bursting up in a ring about the
    /// place, leaning out, smaller ones inside, a shockwave of cold and mist rolling out.
    pub fn glacial_crown(&mut self, at: Vec3, r: f32, secs: f32, ground: impl Fn(Vec3) -> f32) {
        let mut g = self.g();
        let n = 16;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + g.r(0.1);
            let mut p = at + lvl(a) * r * g.range(0.85, 1.0);
            p.y = ground(p);
            let lean = (Vec3::Y * 1.6 + lvl(a) * 0.55 + g.v(0.2)).normalize();
            self.form(Form::new(Shape::Spike { dir: lean, len: g.range(2.6, 4.2), r: g.range(0.35, 0.6), sides: 6, twist: g.f() }, p, style::CRYSTAL, ICE, ICE_DEEP, secs + 0.4).grow(0.2).fade(0.6).delay(i as f32 * 0.01));
        }
        for _ in 0..10 {
            let mut p = at + g.disc(r * 0.8);
            p.y = ground(p);
            let lean = (Vec3::Y + g.v(0.5)).normalize();
            self.form(Form::new(Shape::Spike { dir: lean, len: g.range(0.8, 1.8), r: g.range(0.18, 0.3), sides: 5, twist: g.f() }, p, style::CRYSTAL, ICE, ICE_DEEP, secs + 0.3).grow(0.15).fade(0.5));
        }
        self.ring_of(&mut g, at, 30.0, r * 0.4, r * 1.2, 0.4, Mark::new(PUFF, at).life(1.6).size(1.0, 2.6).col(MIST).alpha(0.45).drag(1.2));
        self.spray(&mut g, at + up(1.0), Vec3::Y, 1.0, 50.0, (3.0, 9.0), Mark::new(SHARD, at).life(0.8).size(0.14, 0.05).col(ICE_RIM).grav(-9.0));
        self.put(g);
        self.ground_ring(at, 0.5, r * 1.6, 0.6, [0.37, 0.82, 1.0], 0.9);
        self.stain(at, r, secs + 1.0, [0.8, 0.93, 1.0], 0.5);
        self.flash(at + up(2.0), LinearRgba::rgb(0.8, 1.6, 2.4), 120_000.0, r * 3.0, 0.4);
        self.shake(0.4);
    }

    /// Absoluter Nullpunkt (after Ultra Elements' Absolute Zero): a dome of cold over everything about the hero, thick
    /// freezing mist, and a crystal of ice over each foe held in it.
    pub fn absolute_zero(&mut self, at: Vec3, r: f32, secs: f32, foes: &[Vec3]) {
        self.form(Form::new(Shape::Ball { r, hemi: true }, at, style::SHELL, ICE, ICE_RIM, secs + 0.3).grow(0.4).fade(0.3));
        let mut g = self.g();
        for f in foes.iter().take(16) {
            for _ in 0..3 {
                let lean = (Vec3::Y + g.v(0.4)).normalize();
                self.form(Form::new(Shape::Spike { dir: lean, len: g.range(1.6, 2.6), r: g.range(0.4, 0.6), sides: 6, twist: g.f() }, *f + g.disc(0.4), style::CRYSTAL, ICE, ICE_DEEP, secs).grow(0.25).fade(0.15));
            }
        }
        self.ring_of(&mut g, at, 60.0, 1.0, r * 0.9, 0.2, Mark::new(PUFF, at).life(secs).size(2.0, 3.5).col(MIST).alpha(0.55).drag(1.4));
        self.put(g);
        self.ground_ring(at, 0.5, r, 0.8, ICE_RIM, 0.9);
        self.stain(at, r, secs + 2.0, [0.86, 0.95, 1.0], 0.65);
        self.flash(at + up(2.0), LinearRgba::rgb(1.0, 1.8, 2.6), 160_000.0, r * 2.5, 0.5);
    }

    /// The cold held as long as it lasts: mist curling inside the dome, glints in the air.
    pub fn absolute_zero_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.swirl(&mut g, at, 40.0 * dt * 10.0, (1.0, r * 0.9), (0.2, 2.5), 0.6, 0.1, 0.0, Mark::new(PUFF, at).life(1.6).size(1.2, 2.4).col(MIST).alpha(0.35));
        self.swirl(&mut g, at, 30.0 * dt * 10.0, (0.5, r * 0.9), (0.5, 4.0), 0.3, -0.2, 0.0, Mark::new(MOTE, at).life(1.0).size(0.12, 0.03).col(ICE_RIM));
        self.put(g);
    }

    /// The cold breaking: every crystal bursting into shards at once.
    pub fn absolute_zero_shatter(&mut self, at: Vec3, r: f32, foes: &[Vec3]) {
        let mut g = self.g();
        for f in foes.iter().take(16) {
            self.spray(&mut g, *f + up(1.0), Vec3::Y, 1.0, 26.0, (4.0, 12.0), Mark::new(SHARD, *f).life(0.9).size(0.18, 0.06).col(ICE_RIM).grav(-12.0).spin(10.0));
            self.frost_burst(*f + up(1.0), 1.0);
        }
        self.put(g);
        self.ground_ring(at, 0.5, r * 1.3, 0.6, ICE, 0.9);
        self.flash(at + up(2.0), LinearRgba::rgb(1.2, 2.0, 2.8), 260_000.0, r * 3.0, 0.4);
        self.shake(0.6);
    }

    // ============================================================================================ Magier · Phönixrufer

    /// Phönix (after Ultra Elements' Phoenix): a bird of fire flying the way, wings beating, a tail of flame and
    /// embers behind it.
    pub fn phoenix(&mut self, from: Vec3, to: Vec3, speed: f32) {
        let d = to - from;
        let len = d.length().max(0.5);
        let dir = d / len;
        let secs = len / speed;
        self.form(Form::new(Shape::Bird { dir, span: 2.6 }, from, style::ENERGY, FLAME_EDGE, HOT, secs + 0.15).grow(0.15).fade(0.2).vel(dir * speed).glow(1.6));
        let steps = (len / 1.2) as u32;
        for i in 0..steps {
            let k = i as f32 / steps.max(1) as f32;
            let p = from.lerp(to, k);
            self.after(secs * k, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p, -dir + up(0.3), 0.5, 6.0, (1.0, 4.0), Mark::new(FLAME, p).life(0.45).size(0.7, 0.2).col(FLAME_MID).alpha(0.9));
                m.spray(&mut g, p, up(1.0), 0.8, 4.0, (1.0, 4.0), Mark::new(SPARK, p).life(1.0).size(0.06, 0.02).col(LAVA).grav(-1.0));
                m.put(g);
            });
        }
        self.flash(from, LinearRgba::rgb(2.6, 1.2, 0.3), 80_000.0, 10.0, 0.3);
        self.after(secs, move |m| m.fire_burst(to, 1.3));
    }

    /// Glutportal (after the Sandbox's Fire Portal): a ring of fire opened in the air over the place, its inside
    /// glowing, a pool of firelight under it.
    pub fn fire_portal(&mut self, at: Vec3, r: f32, secs: f32) {
        let c = at + up(7.5);
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: r * 0.75, thick: 0.35 }, c, style::ENERGY, FLAME_EDGE, HOT, secs).grow(0.35).fade(0.5).glow(1.6));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: r * 0.6, thick: 0.15 }, c, style::ENERGY, LAVA, FLAME_MID, secs).grow(0.45).fade(0.5).glow(1.2));
        self.form(Form::new(Shape::Disc { axis: Vec3::Y, r: r * 0.72 }, c, style::VOID, [0.1, 0.02, 0.0], LAVA, secs).grow(0.4).fade(0.5));
        self.pool(at, r, secs, FLAME_MID, 0.3);
        self.ground_ring(at, r, r * 0.9, secs, LAVA, 0.4);
        self.flash(c, LinearRgba::rgb(2.6, 1.1, 0.3), 120_000.0, 16.0, 0.4);
    }

    /// The portal open: flames licking round its rim, embers raining out of it.
    pub fn fire_portal_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let c = at + up(7.5);
        let mut g = self.g();
        self.swirl(&mut g, c, 60.0 * dt * 10.0, (r * 0.7, r * 0.8), (-0.2, 0.2), 4.0, 1.0, 0.0, Mark::new(FLAME, c).life(0.35).size(0.6, 0.2).col(FLAME_MID).alpha(0.9));
        self.fall(&mut g, at, r * 0.8, 30.0 * dt * 10.0, 7.0, 16.0, Vec3::ZERO, Mark::new(SPARK, at).size(0.12, 0.05).col(HOT));
        self.fall(&mut g, at, r * 0.7, 6.0 * dt * 10.0, 7.0, 12.0, Vec3::ZERO, Mark::new(FLAME, at).size(0.6, 0.3).col(FLAME_EDGE).alpha(0.9));
        self.put(g);
    }

    /// Glut landing from the portal: small bursts of fire on the ground.
    pub fn fire_portal_tick(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        for _ in 0..3 {
            let p = at + g.disc(r * 0.8);
            self.spray(&mut g, p, Vec3::Y, 0.7, 6.0, (2.0, 5.0), Mark::new(FLAME, p).life(0.5).size(0.6, 0.2).col(FLAME_MID).alpha(0.9));
            self.stain(p, 0.8, 2.0, [0.15, 0.08, 0.04], 0.45);
        }
        self.put(g);
    }

    /// Flammenwirbel (after Ultra Elements' Fire Tornado): a funnel of fire, two skins turning against each other,
    /// going with the field it stands on.
    pub fn fire_tornado(&mut self, field: Entity, r: f32, secs: f32) {
        self.form(Form::new(Shape::Funnel { h: 11.0, r0: 0.9, r1: r * 0.55, spin: 5.0 }, Vec3::ZERO, style::ENERGY, FLAME_EDGE, HOT, secs).follow(field, Vec3::ZERO).grow(0.6).fade(0.6).glow(1.5));
    }

    /// The fire tornado tearing on: flames climbing it, embers flung from its rim, smoke above, scorch below.
    pub fn fire_tornado_air(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.swirl(&mut g, c, 70.0 * dt * 10.0, (0.6, r * 0.5), (0.0, 9.0), 7.0, 5.0, 0.0, Mark::new(FLAME, c).life(0.45).size(0.8, 0.3).col(FLAME_MID).alpha(0.9));
        self.swirl(&mut g, c, 30.0 * dt * 10.0, (r * 0.4, r * 0.7), (0.5, 8.0), 9.0, 3.0, -2.0, Mark::new(SPARK, c).life(1.0).size(0.07, 0.02).col(LAVA));
        self.swirl(&mut g, c + up(10.0), 6.0 * dt * 10.0, (1.0, r * 0.6), (0.0, 2.0), 3.0, 1.5, 0.0, Mark::new(PUFF, c).life(2.0).size(1.5, 3.5).col(SMOKE).alpha(0.5));
        if g.per(3.0, dt) > 0 {
            self.stain(c + g.disc(r * 0.4), 1.6, 3.0, [0.12, 0.07, 0.04], 0.5);
        }
        self.put(g);
    }

    // ============================================================================================ Waldläufer · Windläufer

    /// Windschnitt (after Ultra Elements' Wind Slash): a crescent of wind cut out along the way, swift streaks and
    /// dust torn up behind it.
    pub fn wind_slash(&mut self, from: Vec3, dir: Vec3, len: f32) {
        let d = flat(dir);
        let n = 6;
        for i in 0..n {
            let k = i as f32 / (n - 1) as f32;
            let p = from + d * len * k + up(1.2);
            self.after(k * 0.32, move |m| {
                m.slash(p, d, 2.6, 0.2, 1.1, 0.12, v3(WIND_HI) * 2.0, 0.12);
                let mut g = m.g();
                m.spray(&mut g, p, d, 0.4, 6.0, (10.0, 18.0), Mark::new(STREAK, p).life(0.3).size(0.06, 0.04).col(WIND_HI).alpha(0.8).rot(10.0));
                m.spray(&mut g, p - up(1.1), d + up(0.6), 0.6, 4.0, (2.0, 5.0), Mark::new(PUFF, p).life(1.0).size(0.5, 1.6).col(DUST).alpha(0.4).drag(1.5));
                m.put(g);
            });
        }
        self.form(Form::new(Shape::Beam { dir: d, len, r0: 0.25, r1: 1.4 }, from + up(1.2), style::ENERGY, WIND, WIND_HI, 0.5).grow(0.3).fade(0.25).glow(0.6));
    }

    /// Zyklon (after Ultra Elements' Cyclone): a funnel of wind going with its field.
    pub fn cyclone(&mut self, field: Entity, r: f32, secs: f32, dusty: bool) {
        let (ca, cb, h) = if dusty { (DUST, [0.95, 0.85, 0.65], 4.5) } else { (WIND, WIND_HI, 9.0) };
        self.form(Form::new(Shape::Funnel { h, r0: 0.5, r1: r * if dusty { 0.6 } else { 0.9 }, spin: 6.0 }, Vec3::ZERO, style::ENERGY, ca, cb, secs).follow(field, Vec3::ZERO).grow(0.5).fade(0.5).glow(if dusty { 0.55 } else { 0.7 }));
    }

    /// The wind of a cyclone or a dust devil: dust and leaves whirled up it, streaks of wind going round.
    pub fn cyclone_air(&mut self, c: Vec3, r: f32, dt: f32, dusty: bool) {
        let mut g = self.g();
        let h = if dusty { 4.0 } else { 8.0 };
        self.swirl(&mut g, c, 25.0 * dt * 10.0, (0.4, r * 0.7), (0.0, h), 8.0, 3.0, 0.5, Mark::new(PUFF, c).life(1.1).size(0.7, 1.8).col(DUST).alpha(0.4));
        self.swirl(&mut g, c, 18.0 * dt * 10.0, (0.6, r * 0.8), (0.3, h), 10.0, 2.0, 0.0, Mark::new(STREAK, c).life(0.4).size(0.05, 0.03).col(WIND_HI).alpha(0.7).rot(6.0));
        if !dusty {
            self.swirl(&mut g, c, 6.0 * dt * 10.0, (0.5, r * 0.6), (0.0, h), 9.0, 4.0, 0.0, Mark::new(LEAF, c).life(1.5).size(0.16, 0.12).col([0.45, 0.6, 0.2]).spin(8.0));
        }
        self.put(g);
    }

    // ============================================================================================ Waldläufer · Donnerschütze

    /// Sturmlanze (after the Sandbox's Storm Lance): a lance of lightning down the way, lightning crawling along it,
    /// the ground arcing under it.
    pub fn storm_lance(&mut self, from: Vec3, to: Vec3) {
        let d = to - from;
        let len = d.length().max(0.5);
        let dir = d / len;
        self.form(Form::new(Shape::Beam { dir, len, r0: 0.3, r1: 0.18 }, from, style::ENERGY, BLUE_OUT, BLUE_CORE, 0.35).grow(0.06).fade(0.25).glow(2.0));
        self.lightning(from, to, v3(BLUE_CORE) * 2.4, 0.0, true);
        self.lightning(from, to, v3(BLUE_OUT) * 2.0, 0.08, false);
        let mut g = self.g();
        self.along(&mut g, from, to, 40.0, 0.4, Vec3::ZERO, 3.0, Mark::new(SPARK, from).life(0.5).size(0.07, 0.02).col(BLUE_CORE).grav(-3.0));
        self.put(g);
        self.flash(from.lerp(to, 0.5), LinearRgba::rgb(1.0, 1.8, 3.0), 120_000.0, 14.0, 0.25);
    }

    /// Voltschlinge (after the Sandbox's Voltaic Snare): rings of violet lightning on the ground, and lightning going
    /// up from them like the strands of a snare.
    pub fn voltaic_snare(&mut self, at: Vec3, r: f32, secs: f32) {
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r, thick: 0.1 }, at + up(0.15), style::ENERGY, VOLT, VOLT_HI, secs).grow(0.2).fade(0.4).glow(1.6));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: r * 0.55, thick: 0.07 }, at + up(0.15), style::ENERGY, VOLT, VOLT_HI, secs).grow(0.3).fade(0.4).glow(1.3));
        self.form(Form::new(Shape::Disc { axis: Vec3::Y, r }, at + up(0.12), style::SHELL, VOLT, VOLT_HI, secs).grow(0.25).fade(0.4).strength(0.6));
        self.seal(super::seal::Seal::new(crate::data::School::Arcane, r, 0.3, secs).on_ground().colour(Vec3::new(1.0, 0.5, 2.2)).style(super::seal::style::RIPPLE), Transform::from_translation(at));
        self.flash(at + up(1.0), LinearRgba::rgb(1.4, 0.8, 3.0), 120_000.0, r * 3.0, 0.4);
    }

    /// The snare holding: strands of lightning rising from it, and arcs into each foe caught.
    pub fn voltaic_snare_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        if g.per(9.0, dt) > 0 {
            let p = at + g.disc(r * 0.9);
            self.lightning(p, p + up(g.range(3.0, 7.0)) + g.v(1.0), v3(VOLT_HI) * 1.8, 0.0, false);
        }
        self.ring_of(&mut g, at, 20.0 * dt * 10.0, r, 0.0, 2.0, Mark::new(SPARK, at).life(0.6).size(0.06, 0.02).col(VOLT_HI));
        self.put(g);
    }

    pub fn voltaic_snare_zap(&mut self, at: Vec3, foes: &[Vec3]) {
        for f in foes.iter().take(6) {
            self.lightning(at + up(0.5), *f + up(1.0), v3(VOLT_HI) * 2.0, 0.0, false);
        }
    }

    /// Donnerhall and the storm's strokes (after Ultra Elements' Thunderstrike): a stroke out of the sky, a column of
    /// light standing where it struck a moment, a ring and sparks.
    pub fn thunderstrike(&mut self, at: Vec3, col: [f32; 3]) {
        let top = at + up(24.0) + Vec3::new(1.5, 0.0, -1.0);
        self.lightning(top, at, v3(col) * 2.6, 0.0, true);
        self.form(Form::new(Shape::Beam { dir: (at - top).normalize(), len: (at - top).length(), r0: 0.18, r1: 0.35 }, top, style::ENERGY, BLUE_OUT, col, 0.3).grow(0.03).fade(0.25).glow(2.0));
        let mut g = self.g();
        self.spray(&mut g, at + up(0.2), Vec3::Y, 0.9, 30.0, (4.0, 12.0), Mark::new(SPARK, at).life(0.6).size(0.08, 0.02).col(col).grav(-10.0));
        self.put(g);
        self.ground_ring(at, 0.3, 4.0, 0.4, col, 0.9);
        self.stain(at, 1.6, 4.0, [0.05, 0.06, 0.08], 0.6);
        self.flash(at + up(2.0), LinearRgba::rgb(1.6, 2.0, 3.0), 200_000.0, 14.0, 0.25);
        self.shake(0.25);
    }

    /// The storm gathered over a place: dark cloud boiling, light flickering in it.
    pub fn storm_cloud(&mut self, at: Vec3, r: f32, dt: f32) {
        let c = at + up(14.0);
        let mut g = self.g();
        self.swirl(&mut g, c, 14.0 * dt * 10.0, (0.5, r), (-1.0, 1.5), 1.0, 0.0, 0.0, Mark::new(PUFF, c).life(2.2).size(3.0, 5.0).col(STORM).alpha(0.55));
        if g.per(4.0, dt) > 0 {
            self.glow(c + g.disc(r * 0.8), 2.0, 5.0, 0.15, BLUE_CORE, 0.6);
        }
        self.put(g);
    }

    // ============================================================================================ Schamane · Gezeitenrufer

    /// Gezeitenlanze (after Ultra Elements' Tidal Lance and the Sandbox's Tidewrought Ring): a ring of water turning
    /// before the hands, and a lance of water thrown from it down the way, spray and foam all along.
    pub fn tidal_lance(&mut self, from: Vec3, to: Vec3) {
        let d = to - from;
        let len = d.length().max(0.5);
        let dir = d / len;
        self.form(Form::new(Shape::Ring { axis: dir, r: 1.2, thick: 0.18 }, from, style::ENERGY, WATER, FOAM, 0.6).grow(0.15).fade(0.35).glow(1.2));
        self.form(Form::new(Shape::Beam { dir, len, r0: 0.6, r1: 0.35 }, from, style::ENERGY, WATER, FOAM, 0.55).grow(0.15).fade(0.35).glow(1.3));
        let mut g = self.g();
        self.along(&mut g, from, to, 30.0, 0.6, Vec3::ZERO, 3.0, Mark::new(PUFF, from).life(0.9).size(0.4, 1.2).col(FOAM).alpha(0.4).drag(1.5));
        self.along(&mut g, from, to, 40.0, 0.5, up(2.0), 3.0, Mark::new(SPARK, from).life(0.7).size(0.06, 0.03).col(FOAM).grav(-9.0));
        self.put(g);
        self.after(len / 60.0, move |m| {
            let mut g = m.g();
            m.spray(&mut g, to, up(1.0) + dir, 0.7, 30.0, (3.0, 9.0), Mark::new(SPARK, to).life(0.9).size(0.08, 0.04).col(FOAM).grav(-12.0));
            m.put(g);
            m.ground_ring(to, 0.5, 4.0, 0.6, FOAM, 0.8);
        });
    }

    /// Krakenkrone (after the Sandbox's Kraken Crown): the kraken's arms bursting out of a pool of dark water about
    /// the place, rising, swaying and curling in over the foes.
    pub fn kraken_crown(&mut self, at: Vec3, r: f32, secs: f32, ground: impl Fn(Vec3) -> f32) {
        let mut g = self.g();
        let n = 8;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + g.r(0.2);
            let mut p = at + lvl(a) * r * g.range(0.7, 0.95);
            p.y = ground(p) - 0.2;
            let h = g.range(3.5, 5.5);
            self.form(Form::new(Shape::Arm { h, r: g.range(0.35, 0.5), phase: g.f() * 6.0, lean: -lvl(a) }, p, style::FLESH, KRAKEN, KRAKEN_DEEP, secs + 0.3).grow(0.45).fade(0.6).delay(i as f32 * 0.04));
            self.spray(&mut g, p + up(0.2), Vec3::Y, 0.5, 14.0, (3.0, 7.0), Mark::new(SPARK, p).life(0.9).size(0.08, 0.04).col(FOAM).grav(-12.0));
        }
        for _ in 0..5 {
            let mut p = at + g.disc(r * 0.6);
            p.y = ground(p) - 0.1;
            self.form(Form::new(Shape::Arm { h: g.range(1.4, 2.2), r: 0.18, phase: g.f() * 6.0, lean: g.dir() }, p, style::FLESH, KRAKEN, KRAKEN_DEEP, secs + 0.2).grow(0.35).fade(0.5));
        }
        self.put(g);
        self.stain(at, r * 1.1, secs + 1.5, [0.02, 0.08, 0.14], 0.75);
        self.ground_ring(at, 0.5, r * 1.3, 0.8, FOAM, 0.7);
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: r * 1.05, thick: 0.1 }, at + up(0.1), style::ENERGY, WATER, FOAM, secs).grow(0.4).fade(0.5).glow(0.8));
        self.shake(0.35);
    }

    pub fn kraken_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        if g.per(2.0, dt) > 0 {
            self.ground_ring(at + g.disc(r * 0.6), 0.3, 2.0, 1.0, FOAM, 0.4);
        }
        self.swirl(&mut g, at, 10.0 * dt * 10.0, (0.5, r), (0.0, 0.4), 0.5, 1.0, 0.0, Mark::new(PUFF, at).life(1.2).size(0.5, 1.2).col(FOAM).alpha(0.3));
        self.put(g);
    }

    /// Flutwelle (after Ultra Elements' Tsunami): a wall of water rolling out along the way, foam on its crest,
    /// spray before it.
    pub fn tsunami(&mut self, from: Vec3, dir: Vec3, len: f32, wide: f32) {
        let d = flat(dir);
        let speed = 16.0;
        let secs = len / speed;
        let side = Vec3::Y.cross(d);
        self.form(Form::new(Shape::Curtain { dir: side, len: wide, h: 4.5 }, from + d * 1.5, style::ENERGY, WATER, FOAM, secs).grow(0.4).fade(0.5).vel(d * speed).glow(1.2));
        self.form(Form::new(Shape::Curtain { dir: side, len: wide * 0.9, h: 2.8 }, from + d * 0.5, style::ENERGY, [0.05, 0.25, 0.6], WATER, secs).grow(0.5).fade(0.5).vel(d * speed).glow(1.0));
        let steps = (len / 2.0) as u32;
        for i in 0..steps {
            let k = i as f32 / steps.max(1) as f32;
            let c = from + d * (1.5 + len * k);
            self.after(secs * k, move |m| {
                let mut g = m.g();
                m.along(&mut g, c - side * wide * 0.5 + up(4.2), c + side * wide * 0.5 + up(4.2), 10.0, 0.5, d * 6.0 + up(2.0), 2.0, Mark::new(PUFF, c).life(0.9).size(0.6, 1.8).col(FOAM).alpha(0.5).drag(1.0));
                m.along(&mut g, c - side * wide * 0.5, c + side * wide * 0.5, 12.0, 0.4, d * 8.0 + up(5.0), 3.0, Mark::new(SPARK, c).life(0.8).size(0.08, 0.04).col(FOAM).grav(-12.0));
                m.stain(c, 2.0, 3.0, [0.05, 0.12, 0.2], 0.5);
                m.put(g);
            });
        }
        self.shake(0.5);
    }

    // ============================================================================================ Schamane · Vulkanrufer

    /// Lavageysir (after Ultra Elements' Lava Geyser): lava thrown up out of the ground in a column, falling back as
    /// burning drops, a rim of black rock about the pool it leaves.
    pub fn lava_geyser(&mut self, at: Vec3, r: f32, secs: f32, ground: impl Fn(Vec3) -> f32) {
        self.form(Form::new(Shape::Beam { dir: Vec3::Y, len: 9.0, r0: r * 0.35, r1: r * 0.12 }, at, style::ENERGY, LAVA, HOT, 1.1).grow(0.2).fade(0.6).glow(1.6));
        let mut g = self.g();
        self.spray(&mut g, at + up(0.5), Vec3::Y, 0.35, 70.0, (8.0, 18.0), Mark::new(SPARK, at).life(1.6).size(0.16, 0.06).col(LAVA).grav(-14.0));
        self.spray(&mut g, at + up(0.5), Vec3::Y, 0.25, 26.0, (5.0, 12.0), Mark::new(FLAME, at).life(0.7).size(0.9, 0.3).col(FLAME_MID).alpha(0.9));
        self.ring_of(&mut g, at, 16.0, 0.5, 3.0, 0.5, Mark::new(PUFF, at).life(1.8).size(1.0, 2.4).col(SMOKE).alpha(0.5));
        for i in 0..7 {
            let a = i as f32 / 7.0 * TAU + g.r(0.3);
            let mut p = at + lvl(a) * r * 0.9;
            p.y = ground(p);
            let lean = (Vec3::Y + lvl(a) * 0.7).normalize();
            self.form(Form::new(Shape::Spike { dir: lean, len: g.range(0.6, 1.2), r: g.range(0.3, 0.5), sides: 5, twist: g.f() }, p, style::ROCK, CHAR, LAVA, secs).grow(0.15).fade(0.6));
        }
        self.put(g);
        self.pool(at, r, secs, LAVA, 0.6);
        self.stain(at, r * 1.1, secs + 1.0, [0.12, 0.06, 0.02], 0.6);
        self.flash(at + up(2.0), LinearRgba::rgb(2.8, 1.1, 0.2), 160_000.0, 14.0, 0.5);
        self.shake(0.4);
    }

    /// The lava lying: bubbling, flames licking up off it.
    pub fn lava_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.swirl(&mut g, at, 14.0 * dt * 10.0, (0.2, r * 0.8), (0.0, 0.2), 0.2, 1.6, 0.0, Mark::new(FLAME, at).life(0.5).size(0.45, 0.15).col(FLAME_MID).alpha(0.85));
        self.swirl(&mut g, at, 6.0 * dt * 10.0, (0.2, r * 0.8), (0.0, 0.2), 0.0, 2.5, 0.0, Mark::new(SPARK, at).life(1.0).size(0.05, 0.02).col(LAVA).grav(0.4));
        self.put(g);
    }

    /// Glutkrone (after the Sandbox's Pyre Crown): a crown of glowing rock bursting up in a ring about the place, fire
    /// pouring off the spikes.
    pub fn pyre_crown(&mut self, at: Vec3, r: f32, secs: f32, ground: impl Fn(Vec3) -> f32) {
        let mut g = self.g();
        let n = 14;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + g.r(0.12);
            let mut p = at + lvl(a) * r * g.range(0.8, 1.0);
            p.y = ground(p);
            let lean = (Vec3::Y * 1.3 + lvl(a) * 0.6 + g.v(0.2)).normalize();
            self.form(Form::new(Shape::Spike { dir: lean, len: g.range(1.6, 3.0), r: g.range(0.35, 0.55), sides: 5, twist: g.f() }, p, style::ROCK, [0.6, 0.2, 0.1], [1.0, 0.55, 0.15], secs).grow(0.18).fade(0.6).delay(i as f32 * 0.012));
            self.spray(&mut g, p + up(0.6), lean, 0.4, 6.0, (2.0, 6.0), Mark::new(FLAME, p).life(0.6).size(0.7, 0.2).col(FLAME_MID).alpha(0.9));
        }
        self.ring_of(&mut g, at, 26.0, r * 0.3, r * 1.0, 0.6, Mark::new(PUFF, at).life(1.4).size(1.0, 2.2).col(SMOKE).alpha(0.4));
        self.put(g);
        self.ground_ring(at, 0.5, r * 1.4, 0.6, LAVA, 0.9);
        self.stain(at, r, secs + 1.0, [0.12, 0.06, 0.02], 0.5);
        self.flash(at + up(2.0), LinearRgba::rgb(2.8, 1.0, 0.2), 140_000.0, r * 3.0, 0.4);
        self.shake(0.4);
    }

    pub fn pyre_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.ring_of(&mut g, at, 24.0 * dt * 10.0, r * 0.9, 0.2, 2.0, Mark::new(FLAME, at).life(0.5).size(0.5, 0.15).col(FLAME_MID).alpha(0.85));
        self.put(g);
    }

    /// Aschefall, falling (after the Sandbox's Cinder Fall): a stone of fire out of the sky, burning and smoking as
    /// it comes, onto the place in `secs`.
    pub fn cinder_fall(&mut self, at: Vec3, r: f32, secs: f32) {
        let start = at + Vec3::new(-10.0, 32.0, 6.0);
        let v = (at - start) / secs;
        self.form(Form::new(Shape::Ball { r: 1.6, hemi: false }, start, style::ROCK, ROCK, LAVA, secs).grow(0.15).fade(0.02).vel(v).glow(1.4));
        self.form(Form::new(Shape::Ball { r: 2.4, hemi: false }, start, style::ENERGY, FLAME_EDGE, HOT, secs).grow(0.2).fade(0.05).vel(v).glow(1.0));
        let steps = 14;
        for i in 0..steps {
            let k = i as f32 / steps as f32;
            let p = start.lerp(at, k);
            self.after(secs * k, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p, -v.normalize(), 0.4, 10.0, (2.0, 6.0), Mark::new(FLAME, p).life(0.6).size(1.4, 0.4).col(FLAME_MID).alpha(0.9));
                m.spray(&mut g, p, -v.normalize(), 0.6, 4.0, (1.0, 3.0), Mark::new(PUFF, p).life(2.0).size(1.5, 3.5).col(SMOKE).alpha(0.55));
                m.put(g);
            });
        }
        self.ground_ring(at, r, r * 0.9, secs, LAVA, 0.6);
        self.pool(at, r, secs + 0.2, FLAME_MID, 0.35);
    }

    /// Aschefall striking: a crater blown out, rock thrown, a ring of fire, a column of smoke.
    pub fn cinder_impact(&mut self, at: Vec3, r: f32) {
        self.form(Form::new(Shape::Ball { r: r * 0.8, hemi: true }, at, style::ENERGY, FLAME_EDGE, HOT, 0.7).grow(0.15).fade(0.5).glow(1.4));
        let mut g = self.g();
        self.debris(&mut g, at, 40.0, 12.0, CHAR, 0.4);
        self.spray(&mut g, at + up(0.5), Vec3::Y, 0.9, 80.0, (6.0, 18.0), Mark::new(SPARK, at).life(1.4).size(0.12, 0.04).col(LAVA).grav(-10.0));
        self.ring_of(&mut g, at, 40.0, 1.0, r * 1.6, 1.2, Mark::new(PUFF, at).life(2.2).size(1.6, 3.8).col(SMOKE).alpha(0.6).drag(1.2));
        self.cracks(&mut g, at, 8, r, LAVA, 0.12, 3.0);
        self.put(g);
        self.meteor_crater(at);
        self.ground_ring(at, 1.0, r * 2.0, 0.7, HOT, 0.95);
        self.flash(at + up(2.0), LinearRgba::rgb(3.0, 1.4, 0.3), 400_000.0, r * 5.0, 0.6);
        self.shake(0.9);
    }

    // ============================================================================================ Druide · Polarlichthüter

    /// Polarlichtschleier (after Ultra Elements' Aurora Veil): curtains of the northern lights let down about the
    /// place, green below and violet above, a circle of green on the ground.
    pub fn aurora_veil(&mut self, at: Vec3, r: f32, secs: f32) {
        let mut g = self.g();
        for i in 0..4 {
            let a = i as f32 / 4.0 * TAU + g.r(0.3);
            let c = at + lvl(a) * r * 0.55 + up(1.5);
            let dir = Vec3::new(-a.sin(), 0.0, a.cos());
            self.form(Form::new(Shape::Curtain { dir, len: r * 1.2, h: 9.0 }, c, style::CURTAIN, AURORA_LO, AURORA_HI, secs).grow(0.8).fade(0.9).glow(1.1));
        }
        self.put(g);
        self.seal(super::seal::Seal::new(crate::data::School::Nature, r, 0.6, secs).on_ground().colour(Vec3::new(0.4, 1.8, 0.9)).style(super::seal::style::STAR), Transform::from_translation(at));
        self.pool(at, r, secs, AURORA_LO, 0.25);
    }

    pub fn aurora_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        let col = if g.f() < 0.5 { AURORA_LO } else { AURORA_HI };
        self.swirl(&mut g, at, 20.0 * dt * 10.0, (0.3, r), (0.0, 6.0), 0.4, -0.8, 0.0, Mark::new(MOTE, at).life(1.6).size(0.16, 0.03).col(col));
        self.put(g);
    }

    /// The light falling on those it heals.
    pub fn aurora_heal(&mut self, on: &[Vec3]) {
        let mut g = self.g();
        for p in on.iter().take(6) {
            self.spray(&mut g, *p + up(2.4), -Vec3::Y, 0.3, 6.0, (1.0, 2.5), Mark::new(MOTE, *p).life(0.9).size(0.2, 0.04).col(AURORA_LO));
        }
        self.put(g);
    }

    /// Grünes Tor (after the Sandbox's Verdant Gate): an arch of living vine grown up out of the ground, a green
    /// light swirling inside it, leaves going round it.
    pub fn verdant_gate(&mut self, at: Vec3, facing: Vec3, secs: f32) {
        let d = flat(facing);
        self.form(Form::new(Shape::Arch { dir: d, w: 4.2, h: 5.6, thick: 0.38 }, at, style::VINE, VINE, VINE_GLOW, secs).grow(0.6).fade(0.8));
        self.form(Form::new(Shape::Disc { axis: d, r: 1.9 }, at + up(3.4), style::ENERGY, [0.15, 0.6, 0.1], VINE_GLOW, secs).grow(0.8).fade(0.7).glow(1.1));
        self.form(Form::new(Shape::Ring { axis: d, r: 1.95, thick: 0.08 }, at + up(3.4), style::ENERGY, VINE_GLOW, [0.9, 1.0, 0.7], secs).grow(0.8).fade(0.7));
        let mut g = self.g();
        self.ring_of(&mut g, at, 30.0, 0.4, 3.0, 2.0, Mark::new(LEAF, at).life(1.6).size(0.18, 0.12).col([0.4, 0.7, 0.2]).spin(6.0).grav(-2.0));
        self.put(g);
        self.growth(at, 4.0, 1.0);
        self.flash(at + up(3.0), LinearRgba::rgb(0.8, 2.4, 0.6), 100_000.0, 14.0, 0.5);
    }

    pub fn verdant_air(&mut self, at: Vec3, facing: Vec3, dt: f32) {
        let d = flat(facing);
        let side = Vec3::Y.cross(d);
        let c = at + up(3.4);
        let mut g = self.g();
        for _ in 0..g.per(14.0, dt) {
            let a = g.f() * TAU;
            let p = c + (side * a.cos() + Vec3::Y * a.sin()) * g.range(0.3, 1.8);
            self.spawn(Mark::new(MOTE, p).vel(d * g.r(1.0) + g.v(0.3)).life(1.0).size(0.14, 0.03).col(VINE_GLOW));
        }
        self.put(g);
    }

    /// The gate's pulse: green light to the friends it heals, thorns of vine to the foes it strikes.
    pub fn verdant_pulse(&mut self, at: Vec3, healed: &[Vec3], struck: &[Vec3]) {
        let c = at + up(3.4);
        let mut g = self.g();
        self.draw_in(&mut g, &[c], c, 0.0, 0.1, VINE_GLOW, 0.1);
        for p in healed.iter().take(6) {
            self.line(vec![c, *p + up(1.2)], Vec3::new(0.6, 2.0, 0.5), 0.05, 0.35);
            self.spray(&mut g, *p + up(1.0), Vec3::Y, 0.6, 6.0, (1.0, 2.0), Mark::new(MOTE, *p).life(0.8).size(0.16, 0.04).col(VINE_GLOW));
        }
        for p in struck.iter().take(3) {
            let dir = (*p - c).normalize_or(Vec3::Z);
            self.form(Form::new(Shape::Spike { dir: (Vec3::Y + dir.with_y(0.0) * 0.4).normalize(), len: 2.0, r: 0.25, sides: 4, twist: 0.0 }, *p - up(0.5), style::VINE, VINE, VINE_GLOW, 0.8).grow(0.1).fade(0.4));
        }
        self.put(g);
        self.ground_ring(at, 0.5, 8.0, 0.8, VINE_GLOW, 0.5);
    }

    /// Ägide (after Ultra Elements' Aegis): a dome of rose-gold light over the hero and those near, a lattice in it,
    /// going with the hero.
    pub fn aegis(&mut self, owner: Entity, r: f32, secs: f32) {
        self.form(Form::new(Shape::Ball { r, hemi: true }, Vec3::ZERO, style::SHELL, AEGIS, AEGIS_RIM, secs).follow(owner, Vec3::ZERO).grow(0.4).fade(0.5).glow(1.2));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r, thick: 0.08 }, up(0.1), style::ENERGY, AEGIS, AEGIS_RIM, secs).follow(owner, up(0.1)).grow(0.4).fade(0.5));
    }

    pub fn aegis_flash(&mut self, at: Vec3, r: f32) {
        self.ground_ring(at, 0.5, r, 0.6, AEGIS_RIM, 0.9);
        let mut g = self.g();
        self.ring_of(&mut g, at, 30.0, r, 0.0, 2.5, Mark::new(MOTE, at).life(1.2).size(0.2, 0.04).col(AEGIS));
        self.put(g);
        self.flash(at + up(2.0), LinearRgba::rgb(2.4, 1.8, 2.0), 120_000.0, r * 3.0, 0.5);
    }

    // ============================================================================================ Druide · Wetterwächter

    /// Wetterleuchten (after the Sandbox's Electrical Sphere): a sphere of red-gold plasma hanging over the place,
    /// arcs crawling over it, a ring under it on the ground.
    pub fn electric_sphere(&mut self, at: Vec3, secs: f32) {
        let c = at + up(3.6);
        self.form(Form::new(Shape::Ball { r: 1.5, hemi: false }, c, style::ENERGY, PLASMA, PLASMA_HOT, secs).grow(0.4).fade(0.4).glow(1.5));
        self.form(Form::new(Shape::Ball { r: 1.9, hemi: false }, c, style::SHELL, PLASMA, PLASMA_HOT, secs).grow(0.5).fade(0.4));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: 2.6, thick: 0.07 }, at + up(0.12), style::ENERGY, PLASMA, PLASMA_HOT, secs).grow(0.4).fade(0.4));
        self.form(Form::new(Shape::Ring { axis: Vec3::Y, r: 4.0, thick: 0.05 }, at + up(0.12), style::ENERGY, PLASMA, PLASMA_HOT, secs).grow(0.6).fade(0.4).glow(0.7));
        self.flash(c, LinearRgba::rgb(3.0, 1.2, 0.6), 100_000.0, 12.0, 0.4);
    }

    pub fn electric_sphere_air(&mut self, at: Vec3, dt: f32) {
        let c = at + up(3.6);
        let mut g = self.g();
        if g.per(6.0, dt) > 0 {
            let d = Vec3::new(g.r(1.0), g.r(1.0), g.r(1.0)).normalize_or(Vec3::Y);
            self.lightning(c + d * 1.2, c + d * 2.6 + g.v(0.6), v3(PLASMA_HOT) * 1.8, 0.0, false);
        }
        self.glow(c, 3.0, 3.6, dt * 2.0, PLASMA, 0.35);
        self.put(g);
    }

    pub fn electric_sphere_zap(&mut self, at: Vec3, foes: &[Vec3]) {
        let c = at + up(3.6);
        for f in foes.iter().take(5) {
            self.lightning(c, *f + up(1.0), v3(PLASMA_HOT) * 2.2, 0.0, true);
        }
    }

    /// Schneesturm (after Ultra Elements' Blizzard): a whirl of snow over the place, mist on the ground, frost.
    pub fn blizzard(&mut self, at: Vec3, r: f32, secs: f32) {
        self.form(Form::new(Shape::Ball { r: r * 1.05, hemi: true }, at, style::SHELL, [0.6, 0.75, 0.9], ICE_RIM, secs).grow(0.6).fade(0.6).strength(0.45));
        self.stain(at, r, secs + 1.5, [0.88, 0.95, 1.0], 0.6);
        self.ground_ring(at, 0.5, r, 0.7, ICE_RIM, 0.6);
    }

    pub fn blizzard_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        let lean = Vec3::new(0.6, 0.0, 0.3);
        self.fall(&mut g, at, r, 120.0 * dt * 10.0, 9.0, 9.0, lean, Mark::new(STREAK, at).size(0.04, 0.03).col(ICE_RIM).alpha(0.8).rot(3.0));
        self.fall(&mut g, at, r, 50.0 * dt * 10.0, 7.0, 4.0, lean, Mark::new(MOTE, at).size(0.1, 0.06).col(ICE_RIM));
        self.swirl(&mut g, at, 10.0 * dt * 10.0, (0.5, r), (0.0, 1.5), 2.0, 0.2, 0.0, Mark::new(PUFF, at).life(1.8).size(1.5, 3.0).col(MIST).alpha(0.4));
        self.put(g);
    }

    // ============================================================================================ Totenbeschwörer · Leerenrufer

    /// Leerenriss (after Ultra Elements' Rift): the world torn along the way, a black tear standing over it rimmed
    /// with violet fire, lightning of the void crawling along it.
    pub fn rift(&mut self, from: Vec3, dir: Vec3, len: f32) {
        let d = flat(dir);
        self.form(Form::new(Shape::Curtain { dir: d, len, h: 3.2 }, from + d * len * 0.5 - up(0.3), style::VOID, VOID, VOID_FIRE, 1.3).grow(0.2).fade(0.6));
        self.form(Form::new(Shape::Curtain { dir: d, len: len * 1.05, h: 4.0 }, from + d * len * 0.5 - up(0.5), style::ENERGY, VOID_FIRE, [0.9, 0.7, 1.0], 1.0).grow(0.2).fade(0.6).glow(0.9));
        for k in 0..3 {
            let a = from + d * len * k as f32 / 3.0 + up(1.6);
            self.lightning(a, a + d * len / 3.0, Vec3::new(1.4, 0.6, 2.6), k as f32 * 0.07, false);
        }
        let mut g = self.g();
        self.along(&mut g, from, from + d * len, 40.0, 0.4, up(2.0), 1.5, Mark::new(SPARK, from).life(0.8).size(0.07, 0.02).col(VOID_FIRE));
        self.crack(&mut g, from, d, len, VOID_FIRE, 0.1, 2.0);
        self.put(g);
        self.flash(from + d * len * 0.5 + up(1.5), LinearRgba::rgb(1.6, 0.6, 2.6), 100_000.0, 14.0, 0.3);
    }

    /// Singularität (after Ultra Elements' Singularity): a ball of black over the place, a ring of violet light
    /// going round it, all about it drawn in.
    pub fn singularity(&mut self, at: Vec3, r: f32, secs: f32) {
        let c = at + up(1.8);
        self.form(Form::new(Shape::Ball { r: 1.1, hemi: false }, c, style::VOID, VOID, VOID_FIRE, secs).grow(0.3).fade(0.2));
        self.form(Form::new(Shape::Ring { axis: Vec3::new(0.25, 1.0, 0.1).normalize(), r: 2.2, thick: 0.18 }, c, style::ENERGY, VOID_FIRE, [1.0, 0.75, 0.6], secs).grow(0.4).fade(0.2).glow(1.4));
        self.form(Form::new(Shape::Ring { axis: Vec3::new(-0.2, 1.0, 0.3).normalize(), r: 3.0, thick: 0.08 }, c, style::ENERGY, VOID_FIRE, [0.8, 0.6, 1.0], secs).grow(0.5).fade(0.2).glow(0.9));
        self.ground_ring(at, r, 0.8, 0.8, VOID_FIRE, 0.7);
        self.stain(at, r * 0.7, secs + 1.5, [0.06, 0.02, 0.1], 0.6);
    }

    pub fn singularity_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let c = at + up(1.8);
        let mut g = self.g();
        self.swirl(&mut g, c, 40.0 * dt * 10.0, (r * 0.6, r), (-1.6, 1.6), 6.0, 0.0, 5.0, Mark::new(STREAK, c).life(0.6).size(0.05, 0.03).col(VOID_FIRE).alpha(0.8).rot(4.0));
        self.swirl(&mut g, at, 12.0 * dt * 10.0, (r * 0.5, r), (0.0, 0.5), 3.0, 0.5, 4.0, Mark::new(PUFF, at).life(1.0).size(0.6, 0.2).col([0.2, 0.1, 0.3]).alpha(0.5));
        self.put(g);
        self.attract = Some(super::Attract { at: c, pull: 30.0, swirl: 0.6, kill: 1.0, range: r * 1.2 });
    }

    pub fn singularity_collapse(&mut self, at: Vec3, r: f32) {
        let c = at + up(1.8);
        self.form(Form::new(Shape::Ball { r, hemi: false }, c, style::SHELL, VOID_FIRE, [1.0, 0.8, 1.0], 0.6).grow(0.25).fade(0.35));
        let mut g = self.g();
        self.spray(&mut g, c, Vec3::Y, 1.0, 70.0, (8.0, 18.0), Mark::new(SPARK, c).life(0.8).size(0.1, 0.03).col(VOID_FIRE).drag(1.5));
        self.star_rays(&mut g, c, 10, 18.0, [0.9, 0.7, 1.0], 0.1, 0.4);
        self.put(g);
        self.ground_ring(at, 0.5, r * 1.6, 0.7, VOID_FIRE, 0.95);
        self.flash(c, LinearRgba::rgb(2.0, 0.8, 3.0), 260_000.0, r * 4.0, 0.5);
        self.shake(0.6);
    }

    /// Schwarze Flamme (after Ultra Elements' Black Flame): black fire bursting out of the foe, rimmed in violet, a
    /// circle of the void under it.
    pub fn black_flame(&mut self, at: Vec3, r: f32) {
        self.form(Form::new(Shape::Funnel { h: 4.5, r0: 0.9, r1: 0.2, spin: 4.0 }, at, style::VOID, VOID, VOID_FIRE, 1.4).grow(0.2).fade(0.6));
        self.seal(super::seal::Seal::new(crate::data::School::Shadow, r, 0.25, 1.6).on_ground().colour(Vec3::new(1.2, 0.4, 2.2)), Transform::from_translation(at));
        let mut g = self.g();
        self.spray(&mut g, at + up(1.0), Vec3::Y, 0.8, 30.0, (2.0, 6.0), Mark::new(PUFF, at).life(1.4).size(0.8, 2.0).col([0.08, 0.03, 0.12]).alpha(0.75));
        self.spray(&mut g, at + up(1.0), Vec3::Y, 0.6, 24.0, (2.0, 6.0), Mark::new(FLAME, at).life(0.6).size(0.7, 0.2).col([0.5, 0.2, 1.0]).alpha(0.9));
        self.put(g);
        self.ground_ring(at, 0.5, r, 0.6, VOID_FIRE, 0.9);
        self.flash(at + up(1.5), LinearRgba::rgb(1.4, 0.5, 2.4), 100_000.0, 12.0, 0.4);
    }

    /// One burning in black fire, each moment: dark flames and violet ones on them.
    pub fn black_burn(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(14.0, dt) {
            let p = at + g.disc(0.4) + up(g.range(0.3, 1.6));
            self.spawn(Mark::new(PUFF, p).vel(up(1.4)).life(0.7).size(0.3, 0.8).col([0.06, 0.02, 0.1]).alpha(0.7));
            self.spawn(Mark::new(FLAME, p).vel(up(1.6)).life(0.4).size(0.35, 0.1).col([0.5, 0.18, 1.0]).alpha(0.85));
        }
        self.put(g);
    }

    // ============================================================================================ Totenbeschwörer · Säurebeschwörer

    /// Giftblüte (after Ultra Elements' Toxic Bloom): a flower of poison opening out of the ground, its heart a
    /// glowing bulb, bursting in a cloud of spores and a splash of acid.
    pub fn toxic_bloom(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        for i in 0..7 {
            let a = i as f32 / 7.0 * TAU + g.r(0.2);
            let lean = (Vec3::Y * 0.6 + lvl(a)).normalize();
            self.form(Form::new(Shape::Spike { dir: lean, len: g.range(1.4, 2.0), r: 0.45, sides: 4, twist: a }, at + up(0.1), style::VINE, ACID_DEEP, ACID, 1.4).grow(0.25).fade(0.5));
        }
        self.form(Form::new(Shape::Ball { r: 0.7, hemi: false }, at + up(0.8), style::ENERGY, ACID_DEEP, ACID, 0.6).grow(0.25).fade(0.2).glow(1.4));
        self.after(0.35, move |m| {
            let mut g = m.g();
            m.ring_of(&mut g, at, 30.0, 0.5, r * 1.2, 1.0, Mark::new(PUFF, at).life(1.6).size(1.0, 2.6).col(GAS).alpha(0.55).drag(1.3));
            m.spray(&mut g, at + up(0.8), Vec3::Y, 0.9, 40.0, (3.0, 9.0), Mark::new(SPARK, at).life(1.0).size(0.1, 0.05).col(ACID).grav(-10.0));
            m.put(g);
            m.stain(at, r, 6.0, [0.25, 0.4, 0.05], 0.7);
            m.ground_ring(at, 0.5, r * 1.3, 0.6, ACID, 0.9);
            m.flash(at + up(1.0), LinearRgba::rgb(1.2, 2.4, 0.4), 80_000.0, 10.0, 0.35);
        });
        self.put(g);
    }

    /// Ätzwolke (after Ultra Elements' Corrosion Cloud): a heavy cloud of acid lying on the place.
    pub fn corrosion_cloud(&mut self, at: Vec3, r: f32, secs: f32) {
        self.stain(at, r, secs + 1.0, [0.3, 0.42, 0.06], 0.6);
        self.ground_ring(at, 0.5, r, 0.8, ACID, 0.6);
        let mut g = self.g();
        self.ring_of(&mut g, at, 30.0, 0.5, r * 0.8, 0.5, Mark::new(PUFF, at).life(2.0).size(1.6, 3.4).col(GAS).alpha(0.6).drag(1.0));
        self.put(g);
    }

    pub fn corrosion_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.swirl(&mut g, at, 18.0 * dt * 10.0, (0.3, r * 0.9), (0.0, 2.0), 0.5, 0.3, 0.0, Mark::new(PUFF, at).life(2.2).size(1.8, 3.4).col(GAS).alpha(0.45));
        self.swirl(&mut g, at, 10.0 * dt * 10.0, (0.3, r * 0.9), (0.0, 0.3), 0.0, 1.2, 0.0, Mark::new(MOTE, at).life(1.0).size(0.1, 0.04).col(ACID));
        self.put(g);
    }

    /// Seuchenschwarm (after Ultra Elements' Plague Swarm): a buzzing swarm going round each foe it hunts.
    pub fn plague_swarm(&mut self, foes: &[Vec3], dt: f32) {
        let mut g = self.g();
        for f in foes.iter().take(8) {
            self.swirl(&mut g, *f + up(0.3), 30.0 * dt * 10.0, (0.5, 1.2), (0.2, 2.2), 6.0, 0.5, 1.0, Mark::new(SPARK, *f).life(0.4).size(0.05, 0.03).col(ACID));
            self.swirl(&mut g, *f, 4.0 * dt * 10.0, (0.2, 0.8), (0.0, 1.5), 1.0, 0.6, 0.0, Mark::new(PUFF, *f).life(1.0).size(0.4, 1.0).col(GAS).alpha(0.35));
        }
        self.put(g);
    }

    pub fn plague_rise(&mut self, at: Vec3) {
        let mut g = self.g();
        self.spray(&mut g, at + up(1.2), Vec3::Y, 0.9, 60.0, (2.0, 7.0), Mark::new(SPARK, at).life(1.0).size(0.05, 0.03).col(ACID).drag(1.0));
        self.put(g);
        self.ground_ring(at, 0.5, 6.0, 0.6, ACID, 0.8);
    }

    /// The colour lightning of the storm front and Donnerhall strikes in.
    pub fn storm_col() -> [f32; 3] {
        BLUE_CORE
    }

    /// A small gleam where each healing lands (for the ascents' heals).
    pub fn heal_glint(&mut self, at: Vec3, col: [f32; 3]) {
        let mut g = self.g();
        self.spray(&mut g, at + up(1.0), Vec3::Y, 0.5, 5.0, (1.0, 2.0), Mark::new(MOTE, at).life(0.8).size(0.16, 0.03).col(col));
        self.put(g);
    }
}

