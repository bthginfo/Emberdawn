//! What the abilities of mastery look like (see `combat::mastery`): the two last of each class and the third ways'.
//! Made of the same marks, seals, strokes and lines as every other spell: rock and dust for the shockwave and the quake,
//! fire and gold for the war banner and the berserker, ice for the orb and the frost trap, steel for the storm and
//! the spikes, the void's black and violet for the astral weaver, pale frost-blue spirits for the spirit walker,
//! moonlight for the star warden, and the blue-white fire of souls for the soul smith.

use super::kind::*;
use super::seal::{style, Seal};
use super::spells::STEEL;
use super::{MagicFx, Mark};
use crate::combat::mastery::TrapKind;
use crate::data::School;
use bevy::prelude::*;

const TAU: f32 = std::f32::consts::TAU;
const ROCK: [f32; 3] = [0.42, 0.34, 0.26];
const DUST: [f32; 3] = [0.6, 0.53, 0.42];
const LAVA: [f32; 3] = [1.0, 0.45, 0.1];
const EMBER: [f32; 3] = [1.0, 0.55, 0.15];
const GOLD: [f32; 3] = [1.0, 0.82, 0.4];
const BLOOD_RED: [f32; 3] = [0.95, 0.12, 0.08];
const ICE: [f32; 3] = [0.72, 0.93, 1.0];
const DEEP_ICE: [f32; 3] = [0.3, 0.62, 1.0];
const WIND: [f32; 3] = [0.82, 1.0, 0.85];
const GREEN: [f32; 3] = [0.45, 0.75, 0.2];
const SPIRIT_FROST: [f32; 3] = [0.6, 0.85, 1.0];
const VOID: [f32; 3] = [0.08, 0.02, 0.14];
const VOID_VIOLET: [f32; 3] = [0.62, 0.25, 1.0];
const STARLIGHT: [f32; 3] = [0.9, 0.88, 1.0];
const MOON: [f32; 3] = [0.72, 0.84, 1.0];
const SOUL: [f32; 3] = [0.55, 0.9, 1.0];
const SOUL_DEEP: [f32; 3] = [0.25, 0.5, 1.0];
const GRIP: [f32; 3] = [0.35, 0.95, 0.55];
const STEEL_C: [f32; 3] = [1.0, 0.98, 0.92];
const VOID_LINE: Vec3 = Vec3::new(1.1, 0.4, 2.4);
const SOUL_LINE: Vec3 = Vec3::new(0.8, 1.6, 2.6);
const MOON_LINE: Vec3 = Vec3::new(1.4, 1.7, 2.6);
const GRIP_LINE: Vec3 = Vec3::new(0.5, 1.9, 0.9);

fn up(y: f32) -> Vec3 {
    Vec3::Y * y
}

fn lvl(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

impl MagicFx {
    // ============================================================================================ Krieger

    /// Schockwelle: the blade driven into the ground, and a wave of rock breaking out ahead in a fan: cracks running
    /// out along it, stones thrown up one rank after another, dust rolling behind.
    pub fn shockwave(&mut self, at: Vec3, dir: Vec3, r: f32) {
        let d = dir.with_y(0.0).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(d);
        let mut g = self.g();
        for k in [-0.5f32, -0.25, 0.0, 0.25, 0.5] {
            let way = (d + side * k).normalize();
            self.crack(&mut g, at + way * 0.6, way, r * 0.95, LAVA, 0.07, 1.4);
        }
        for step in 1..6 {
            let dist = r * step as f32 / 6.0;
            let t = step as f32 * 0.05;
            let c = at + d * dist;
            let w = dist * 0.65;
            self.after(t, move |m| {
                let mut g = m.g();
                for _ in 0..g.n(7.0) {
                    let p = c + side * g.r(w);
                    m.debris(&mut g, p, 1.0, 5.0, ROCK, 0.22);
                    m.spawn(Mark::new(PUFF, p + up(0.3)).vel(d * 2.0 + up(1.2)).life(1.0 + 0.4 * g.f()).size(0.7, 1.8).col(DUST).alpha(0.5));
                }
                m.put(g);
            });
        }
        self.put(g);
        self.dust_ring(at, 1.6, 0.7);
        self.flash(at + d * 2.0 + up(0.5), LinearRgba::rgb(1.8, 0.9, 0.4), 80_000.0, 8.0, 0.3);
    }

    /// Kriegsbanner: the pole driven in with a ring of fire about it; its line of light stays as long as it stands.
    pub fn war_banner(&mut self, at: Vec3, r: f32, secs: f32) {
        self.line(vec![at, at + up(3.6)], Vec3::new(2.2, 1.6, 0.8), 0.07, secs);
        self.ground_ring(at, 0.4, r, 0.6, EMBER, 0.8);
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.4), 30.0, 0.8, r * 1.6, 1.2, Mark::new(FLAME, at).life(0.5).size(0.35, 0.1).col(EMBER).alpha(0.8));
        self.star_rays(&mut g, at + up(3.6), 6, 5.0, GOLD, 0.05, 0.35);
        self.put(g);
        self.dust_ring(at, 1.2, 0.6);
        self.flash(at + up(2.0), LinearRgba::rgb(2.2, 1.3, 0.4), 120_000.0, 10.0, 0.4);
    }

    /// The war banner standing: its cloth of fire waving from the top of the pole, embers going up from it, a slow
    /// ring of gold going out to the edge of its reach.
    pub fn war_banner_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        let wave = g.f() * TAU;
        for _ in 0..g.per(60.0, dt) {
            let u = g.f();
            let v = g.f();
            let p = at + up(2.4 + v * 1.1) + Vec3::X * (0.1 + u * 1.3) + Vec3::Z * ((wave + u * 5.0).sin() * 0.25 * u);
            self.spawn(Mark::new(FLAME, p).vel(up(0.4)).life(0.3).size(0.22, 0.12).col(if v > 0.5 { GOLD } else { EMBER }).alpha(0.9));
        }
        for _ in 0..g.per(10.0, dt) {
            self.spawn(Mark::new(SPARK, at + up(2.4 + g.f()) + Vec3::X * g.f() * 1.3).vel(up(1.6) + g.v(0.5)).life(1.2).size(0.04, 0.01).col(EMBER).grav(0.6));
        }
        if g.per(0.7, dt) > 0 {
            self.ground_ring(at, 0.6, r, 1.4, GOLD, 0.35);
        }
        self.put(g);
    }

    // ============================================================================================ Magier

    /// Frostsphäre rolling: a ball of ice turning, shards going round it, mist trailing behind, frost on the ground.
    pub fn frost_orb_roll(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.spawn(Mark::new(GLOW, c).life(dt * 1.5 + 0.02).size(1.6, 1.6).col(ICE).alpha(0.6));
        self.spawn(Mark::new(MOTE, c).life(dt * 1.5 + 0.02).size(0.7, 0.7).col([0.95, 1.0, 1.0]));
        self.swirl(&mut g, c - up(0.6), 30.0 * dt * 30.0, (0.7, 1.0), (0.0, 1.2), 6.0, 0.2, 0.5, Mark::new(SHARD, c).life(0.35).size(0.12, 0.05).col(ICE).alpha(0.9));
        for _ in 0..g.per(20.0, dt) {
            self.spawn(Mark::new(PUFF, c + g.v(0.6) - up(0.6)).vel(g.v(0.4)).life(1.2).size(0.5, 1.5).col([0.85, 0.93, 1.0]).alpha(0.35));
        }
        if g.per(3.0, dt) > 0 {
            self.stain(c - up(1.15) + g.disc(r * 0.5), 1.2, 3.0, DEEP_ICE, 0.4);
        }
        self.put(g);
    }

    /// The frost orb's pulse each second: a ring of cold going out, and a shard flying into each foe it slows.
    pub fn frost_orb_pulse(&mut self, c: Vec3, r: f32, hits: &[Vec3]) {
        self.ground_ring(c - up(1.15), 0.5, r, 0.5, ICE, 0.7);
        let mut g = self.g();
        for h in hits.iter().take(10) {
            let v = (*h - c) / 0.18;
            self.spawn(Mark::new(SHARD, c).vel(v).life(0.18).size(0.25, 0.08).col(ICE).rot(10.0));
            self.spray(&mut g, *h, up(1.0), 0.8, 6.0, (1.0, 3.0), Mark::new(SHARD, *h).life(0.4).size(0.08, 0.03).col(ICE).grav(-6.0));
        }
        self.put(g);
    }

    /// Flammenwand rising: fire bursting up along the whole length, a line of molten ground, a flash.
    pub fn flame_wall_rise(&mut self, a: Vec3, b: Vec3) {
        let mut g = self.g();
        self.along(&mut g, a, b, 60.0, 0.3, up(6.0), 1.5, Mark::new(FLAME, a).life(0.6).size(0.9, 0.3).col(LAVA).alpha(0.9));
        let d = (b - a).with_y(0.0).normalize_or(Vec3::X);
        self.crack(&mut g, a, d, a.distance(b) * 0.5, LAVA, 0.1, 8.0);
        self.crack(&mut g, b, -d, a.distance(b) * 0.5, LAVA, 0.1, 8.0);
        self.put(g);
        self.flash(a.lerp(b, 0.5) + up(1.5), LinearRgba::rgb(2.6, 1.0, 0.25), 200_000.0, 14.0, 0.5);
    }

    /// The wall of flame burning: flames licking up along it (`k` falls to nought as it dies), smoke over it.
    pub fn flame_wall_air(&mut self, a: Vec3, b: Vec3, k: f32, dt: f32) {
        let mut g = self.g();
        let len = a.distance(b);
        for _ in 0..g.per(90.0 * k * len / 14.0, dt) {
            let p = a.lerp(b, g.f()) + Vec3::new(g.r(0.25), 0.0, g.r(0.25));
            let hot = g.f();
            self.spawn(Mark::new(FLAME, p + up(0.2)).vel(up(2.5 + 2.5 * hot) + g.v(0.3)).life(0.45 + 0.3 * hot).size(0.7, 0.15).col(if hot > 0.7 { [1.0, 0.85, 0.4] } else { LAVA }).alpha(0.85));
        }
        for _ in 0..g.per(8.0 * k, dt) {
            self.spawn(Mark::new(PUFF, a.lerp(b, g.f()) + up(2.6)).vel(up(1.5) + g.v(0.3)).life(1.6).size(0.8, 2.4).col([0.15, 0.12, 0.1]).alpha(0.3));
        }
        self.put(g);
    }

    // ============================================================================================ Waldläufer

    /// Sperrfeuer, an arrow loosed: the string's snap, a streak leaving the bow.
    pub fn barrage_loose(&mut self, from: Vec3, dir: Vec3) {
        let mut g = self.g();
        self.spray(&mut g, from, (dir + up(0.6)).normalize(), 0.15, 5.0, (8.0, 14.0), Mark::new(STREAK, from).life(0.15).size(0.03, 0.025).col(STEEL_C).alpha(0.8).rot(20.0));
        self.put(g);
        self.spawn(Mark::new(MOTE, from).life(0.12).size(0.4, 0.1).col(STEEL_C));
    }

    /// Sturzfalke called: feathers of light whirling up from the hand, into the sky.
    pub fn falcon_call(&mut self, hand: Vec3) {
        let mut g = self.g();
        self.swirl(&mut g, hand, 24.0, (0.2, 0.8), (0.0, 0.6), 4.0, 9.0, 0.0, Mark::new(LEAF, hand).life(0.9).size(0.18, 0.06).col(WIND).alpha(0.8));
        self.spray(&mut g, hand, Vec3::Y, 0.2, 10.0, (14.0, 22.0), Mark::new(STREAK, hand).life(0.4).size(0.04, 0.03).col(WIND).rot(25.0));
        self.put(g);
    }

    /// A falcon of spirit light stooping onto its prey (`at`) out of the sky from the side `side`: its line through the
    /// air, the feathers bursting off it where it strikes, a ring on the ground.
    pub fn falcon_dive(&mut self, at: Vec3, side: f32) {
        let from = at + lvl(side) * 9.0 + up(14.0);
        let mid = at.lerp(from, 0.35) + lvl(side + 1.2) * 1.5;
        self.line(vec![from, mid, at], Vec3::new(1.0, 2.0, 1.2), 0.05, 0.35);
        let v = (at - from) / 0.2;
        self.spawn(Mark::new(GLOW, from).vel(v).life(0.2).size(1.1, 0.8).col(WIND).alpha(0.8));
        let mut g = self.g();
        self.spray(&mut g, at, up(1.0), 0.9, 18.0, (2.0, 6.0), Mark::new(LEAF, at).life(0.8).size(0.16, 0.06).col(WIND).grav(-3.0).drag(1.5));
        self.put(g);
        self.ground_ring(at - up(1.0), 0.3, 2.2, 0.4, WIND, 0.7);
        self.flash(at, LinearRgba::rgb(1.2, 2.0, 1.3), 60_000.0, 6.0, 0.2);
    }

    // ============================================================================================ Schamane

    /// Erdbeben begun: a ring of rock thrown up at the edge, cracks out of the middle.
    pub fn quake_start(&mut self, c: Vec3, r: f32) {
        let mut g = self.g();
        self.cracks(&mut g, c, 7, r * 0.9, [0.9, 0.55, 0.2], 0.06, 6.0);
        for i in 0..g.n(16.0) {
            let a = i as f32 / 16.0 * TAU;
            self.debris(&mut g, c + lvl(a) * r * 0.9, 1.0, 5.0, ROCK, 0.3);
        }
        self.put(g);
        self.dust_ring(c, r, 1.0);
    }

    /// The ground shaking: dust rising here and there, pebbles hopping.
    pub fn quake_air(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(18.0, dt) {
            let p = c + g.disc(r);
            self.spawn(Mark::new(PUFF, p + up(0.2)).vel(up(0.8) + g.v(0.4)).life(1.2).size(0.5, 1.4).col(DUST).alpha(0.4));
        }
        for _ in 0..g.per(14.0, dt) {
            let p = c + g.disc(r);
            self.spawn(Mark::new(LEAF, p + up(0.1)).vel(up(2.5 + 2.0 * g.f()) + g.v(0.4)).life(0.6).size(0.1, 0.1).col(ROCK).grav(-14.0).spin(g.r(10.0)));
        }
        self.put(g);
    }

    /// A shock of the quake: a ring of dust out from the middle, stones thrown up under each foe.
    pub fn quake_tick(&mut self, c: Vec3, r: f32, hits: &[Vec3]) {
        self.ground_ring(c, 0.5, r, 0.5, DUST, 0.5);
        let mut g = self.g();
        for h in hits.iter().take(10) {
            self.debris(&mut g, *h, 5.0, 4.0, ROCK, 0.2);
        }
        self.put(g);
        self.shake(0.15);
    }

    /// Steinwacht-Totem bursting from the ground: rock thrown out all round, a ring of stone light.
    pub fn stone_totem_burst(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        self.debris(&mut g, at, 30.0, 8.0, ROCK, 0.35);
        self.cracks(&mut g, at, 6, r * 0.6, [0.85, 0.7, 0.45], 0.06, 3.0);
        self.put(g);
        self.dust_ring(at, r * 0.8, 1.0);
        self.ground_ring(at, 0.5, r, 0.6, [0.85, 0.75, 0.55], 0.8);
        self.seal(Seal::new(School::Nature, r, 0.3, 1.2).on_ground().style(style::RUNES).sides(4.0).colour(Vec3::new(1.3, 1.1, 0.7)).spin(0.4), Transform::from_translation(at));
    }

    /// The stone ward's pulse: a faint ring of stone light, flakes of it rising.
    pub fn stone_pulse(&mut self, at: Vec3, r: f32) {
        self.ground_ring(at, 0.4, r, 0.9, [0.85, 0.75, 0.55], 0.3);
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.2), 10.0, r * 0.5, 0.0, 1.0, Mark::new(SHARD, at).life(0.9).size(0.08, 0.05).col([0.8, 0.7, 0.5]).alpha(0.7));
        self.put(g);
    }

    // ============================================================================================ Druide

    /// Taifun: a wall of wind rolling out ahead in a fan, leaves and dust caught in it, a funnel at its heart.
    pub fn typhoon(&mut self, at: Vec3, dir: Vec3, r: f32) {
        let d = dir.with_y(0.0).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(d);
        self.fan(at, Vec2::new(d.x, d.z), 0.6, r, School::Nature);
        let mut g = self.g();
        for _ in 0..g.n(70.0) {
            let k = g.f();
            let p = at + d * (1.0 + k * 2.0) + side * g.r(1.5) + up(0.3 + g.f() * 2.2);
            let v = (d + side * g.r(0.5)) * (14.0 + 8.0 * g.f()) + up(g.r(2.0));
            let leaf = g.chance(0.4);
            self.spawn(Mark::new(if leaf { LEAF } else { STREAK }, p).vel(v).life(0.55).size(if leaf { 0.14 } else { 0.04 }, 0.04).col(if leaf { GREEN } else { WIND }).alpha(0.8).rot(if leaf { 0.0 } else { 20.0 }).drag(1.2).spin(g.r(8.0)));
        }
        self.swirl(&mut g, at + d * 2.0, 40.0, (0.3, 1.4), (0.0, 3.0), 12.0, 3.0, 1.0, Mark::new(STREAK, at).life(0.5).size(0.04, 0.03).col(WIND).alpha(0.7).rot(18.0));
        self.put(g);
        self.dust_ring(at + d * 2.0, 2.5, 0.7);
    }

    /// Gelassenheit, each tick: leaves and motes of green light drifting down over the druid and onto each one healed.
    pub fn tranquility(&mut self, at: Vec3, n: u32, to: &[Vec3]) {
        let mut g = self.g();
        self.fall(&mut g, at, 6.0, 30.0, 8.0, 2.5, Vec3::new(0.2, 0.0, 0.1), Mark::new(LEAF, at).size(0.14, 0.06).col(GREEN).alpha(0.9).spin(3.0));
        for p in to.iter().take(10) {
            self.ring_of(&mut g, *p + up(0.2), 10.0, 0.8, -0.6, 1.5, Mark::new(MOTE, *p).life(0.9).size(0.14, 0.04).col([0.7, 1.0, 0.5]).alpha(0.9));
        }
        self.put(g);
        if n == 1 {
            self.seal(Seal::new(School::Nature, 4.0, 0.6, 4.0).on_ground().style(style::RIPPLE).sides(5.0).spin(0.2).strength(0.7), Transform::from_translation(at));
        }
        self.ground_ring(at, 0.6, 5.0, 0.9, [0.6, 1.0, 0.4], 0.45);
    }

    // ============================================================================================ Totenbeschwörer

    /// Todesgriff: a hand of shadow reaching out along a green line, closing on the foe, and the way it is dragged.
    pub fn death_grip(&mut self, hand: Vec3, at: Vec3, to: Vec3) {
        self.line(vec![hand, hand.lerp(at, 0.5) + up(0.6), at], GRIP_LINE, 0.06, 0.5);
        let mut g = self.g();
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU;
            let p = at + Vec3::new(a.cos(), a.sin(), 0.0) * 0.6;
            self.spawn(Mark::new(STREAK, p).vel((at - p) * 4.0).life(0.25).size(0.06, 0.05).col(GRIP).alpha(0.9).rot(10.0));
        }
        self.spray(&mut g, at, up(1.0), 1.0, 16.0, (1.0, 3.0), Mark::new(PUFF, at).life(0.8).size(0.4, 1.0).col(VOID).alpha(0.6));
        let dir = (to - at).with_y(0.0);
        self.along(&mut g, at, to + up(1.0), 20.0, 0.3, dir * 0.5, 0.3, Mark::new(MOTE, at).life(0.6).size(0.15, 0.04).col(GRIP).alpha(0.8));
        self.put(g);
    }

    /// Lichgestalt taken: frost bursting out from the necromancer, a crown of ice shards about the head.
    pub fn lich_form(&mut self, at: Vec3) {
        self.frost_nova(at, 4.0);
        let mut g = self.g();
        self.ring_of(&mut g, at + up(2.3), 12.0, 0.45, 0.0, 0.5, Mark::new(SHARD, at).life(1.0).size(0.18, 0.06).col(ICE).rot(0.0));
        self.put(g);
        self.flash(at + up(1.5), LinearRgba::rgb(0.8, 1.4, 2.4), 140_000.0, 9.0, 0.5);
    }

    /// The lich's cold about them: mist falling off them, motes of ice going round their head.
    pub fn lich_air(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(14.0, dt) {
            self.spawn(Mark::new(PUFF, at + up(0.8 + g.f()) + g.v(0.4)).vel(up(-0.4) + g.v(0.3)).life(1.1).size(0.35, 1.0).col([0.75, 0.9, 1.0]).alpha(0.3));
        }
        self.swirl(&mut g, at + up(2.2), 30.0 * dt, (0.4, 0.55), (0.0, 0.2), 2.5, 0.0, 0.0, Mark::new(MOTE, at).life(0.4).size(0.08, 0.03).col(ICE).alpha(0.9));
        self.put(g);
    }

    // ============================================================================================ Sturmbrecher

    /// Zornesschlag: one great blow, the axe's arc in red and white, the more rage the wider and redder; blood and
    /// sparks bursting off where it lands, the ground split under it.
    pub fn rage_blow(&mut self, from: Vec3, dir: Vec3, at: Vec3, k: f32, crit: bool) {
        let col = STEEL.lerp(Vec3::new(2.6, 0.4, 0.25), 0.4 + 0.6 * k);
        self.slash(from + up(0.3), dir, 1.8 + 0.5 * k, 1.2, 1.3, 0.45 + 0.3 * k, col, 0.1);
        let mut g = self.g();
        self.spray(&mut g, at, up(1.0), 0.9, 12.0 + 20.0 * k, (2.0, 6.0 + 4.0 * k), Mark::new(SPARK, at).life(0.4).size(0.05, 0.012).col([1.0, 0.6, 0.3]).grav(-9.0));
        self.spray(&mut g, at, up(0.6), 0.8, 6.0 + 10.0 * k, (1.0, 3.0), Mark::new(PUFF, at).life(0.6).size(0.25, 0.6).col(BLOOD_RED).alpha(0.6).grav(-4.0));
        let foot = at.with_y(from.y - 1.2);
        self.crack(&mut g, foot, dir, 2.0 + 3.0 * k, LAVA, 0.05, 1.0);
        self.put(g);
        self.blow(at, if crit { 0.7 } else { 0.4 + 0.3 * k });
        self.flash(at, LinearRgba::rgb(2.4, 0.6, 0.3), 80_000.0 + 150_000.0 * k, 7.0, 0.25);
    }

    /// Berserkerwut: a roar of red: fire bursting up about the warrior, a ring of blood-red rage on the ground.
    pub fn berserker_rage(&mut self, at: Vec3) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.3), 36.0, 0.6, 5.0, 3.5, Mark::new(FLAME, at).life(0.5).size(0.6, 0.15).col(BLOOD_RED).alpha(0.9));
        self.spray(&mut g, at + up(1.2), Vec3::Y, 0.6, 20.0, (3.0, 7.0), Mark::new(SPARK, at).life(0.6).size(0.05, 0.015).col(EMBER).grav(-4.0));
        self.put(g);
        self.ground_ring(at, 0.5, 4.0, 0.6, BLOOD_RED, 0.85);
        self.seal(Seal::new(School::Fire, 1.8, 0.2, 1.2).on_ground().style(style::CLAW).colour(Vec3::new(2.0, 0.25, 0.15)).spin(1.6), Transform::from_translation(at));
        self.flash(at + up(1.4), LinearRgba::rgb(2.6, 0.4, 0.2), 160_000.0, 9.0, 0.45);
    }

    /// Entfesselter Sturm about the warrior: rings of steel streaks going round, dust drawn in from the edge.
    pub fn tempest_air(&mut self, c: Vec3, r: f32, age: f32, dt: f32) {
        let mut g = self.g();
        self.swirl(&mut g, c, 120.0 * dt, (1.0, 2.6), (0.3, 2.0), 16.0, 0.4, 0.0, Mark::new(STREAK, c).life(0.25).size(0.035, 0.03).col(STEEL_C).alpha(0.85).rot(22.0));
        self.swirl(&mut g, c, 30.0 * dt, (r * 0.7, r), (0.0, 0.4), 6.0, 0.6, 4.0, Mark::new(PUFF, c).life(0.9).size(0.5, 1.2).col(DUST).alpha(0.4));
        self.put(g);
        if (age * 2.0).fract() < dt * 2.0 {
            let f = Vec3::new((age * 7.0).sin(), 0.0, (age * 7.0).cos());
            self.slash(c + up(1.1), f, 2.2, 0.15, 1.6, 0.3, STEEL, 0.12);
        }
    }

    // ============================================================================================ Astralweber

    /// Leerenblitz leaving: the air torn at the hand, a ring of black and violet folding in.
    pub fn void_tear(&mut self, hand: Vec3) {
        let mut g = self.g();
        self.ring_of(&mut g, hand, 16.0, 0.7, -3.0, 0.0, Mark::new(MOTE, hand).life(0.25).size(0.14, 0.04).col(VOID_VIOLET).alpha(0.9));
        self.put(g);
        self.spawn(Mark::new(GLOW, hand).life(0.3).size(1.2, 0.3).col(VOID).alpha(0.8));
    }

    /// An echo out of the void striking: a crack of violet light in the air, black shards falling off it.
    pub fn void_echo(&mut self, at: Vec3) {
        let mut g = self.g();
        self.star_rays(&mut g, at, 5, 5.0, VOID_VIOLET, 0.04, 0.25);
        self.spray(&mut g, at, up(0.5), 1.0, 8.0, (1.0, 3.0), Mark::new(SHARD, at).life(0.5).size(0.1, 0.04).col(VOID).grav(-5.0));
        self.put(g);
        self.spawn(Mark::new(GLOW, at).life(0.3).size(0.4, 1.4).col(VOID_VIOLET).alpha(0.6));
    }

    /// Astralnetz spun: threads of starlight thrown out from the middle to each foe and round the edge.
    pub fn astral_web(&mut self, c: Vec3, r: f32, hits: &[Vec3]) {
        let mid = c + up(1.0);
        for h in hits.iter().take(10) {
            self.line(vec![mid, *h + up(1.0)], VOID_LINE, 0.03, 1.0);
        }
        let n = 9;
        let pts: Vec<Vec3> = (0..=n).map(|i| c + lvl(i as f32 / n as f32 * TAU) * r + up(0.4)).collect();
        self.line(pts, VOID_LINE * 0.8, 0.025, 1.5);
        self.ground_ring(c, 0.5, r, 0.6, VOID_VIOLET, 0.7);
        self.flash(mid, LinearRgba::rgb(1.4, 0.7, 2.4), 90_000.0, 10.0, 0.4);
    }

    /// The web lying: motes of starlight crawling along its threads.
    pub fn web_air(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(22.0, dt) {
            let a = g.f() * TAU;
            let d = lvl(a);
            let p = c + d * g.f() * r + up(0.4);
            self.spawn(Mark::new(MOTE, p).vel(d * g.r(1.5)).life(0.8).size(0.1, 0.03).col(if g.chance(0.5) { STARLIGHT } else { VOID_VIOLET }).alpha(0.8));
        }
        self.put(g);
    }

    /// The threads drawn anew to the foes held.
    pub fn web_threads(&mut self, c: Vec3, held: &[Vec3]) {
        let mid = c + up(1.0);
        for h in held.iter().take(8) {
            self.line(vec![mid, *h], VOID_LINE * 0.6, 0.015, 0.5);
        }
    }

    /// Pain shared along the web: a thread flaring from the foe struck to another.
    pub fn web_share(&mut self, a: Vec3, b: Vec3) {
        if self.lines.len() < 24 {
            self.line(vec![a, b], VOID_LINE, 0.03, 0.25);
        }
        self.spawn(Mark::new(MOTE, b).life(0.2).size(0.35, 0.1).col(VOID_VIOLET));
    }

    /// Astrale Entrückung: the weaver half gone out of the world: a column of violet, rings going up.
    pub fn ascension(&mut self, at: Vec3) {
        let mut g = self.g();
        for k in 0..4 {
            self.ring_of(&mut g, at + up(0.2 + k as f32 * 0.5), 20.0, 0.9, 0.5, 2.0 + k as f32, Mark::new(MOTE, at).life(0.7).size(0.12, 0.04).col(VOID_VIOLET).alpha(0.9));
        }
        self.put(g);
        self.seal(Seal::new(School::Shadow, 2.2, 0.3, 1.6).on_ground().style(style::STAR).sides(7.0).colour(Vec3::new(1.2, 0.5, 2.2)).spin(1.2), Transform::from_translation(at));
        self.flash(at + up(1.5), LinearRgba::rgb(1.3, 0.6, 2.4), 150_000.0, 9.0, 0.5);
    }

    /// The ascended's air: a ghost of them rising off them, shreds of the void drifting.
    pub fn ascension_air(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(16.0, dt) {
            self.spawn(Mark::new(MOTE, at + up(g.f() * 2.0) + g.v(0.4)).vel(up(1.2)).life(0.7).size(0.1, 0.02).col(VOID_VIOLET).alpha(0.8));
        }
        for _ in 0..g.per(5.0, dt) {
            self.spawn(Mark::new(PUFF, at + up(1.0) + g.v(0.5)).vel(up(0.6) + g.v(0.3)).life(1.0).size(0.3, 0.9).col(VOID).alpha(0.4));
        }
        self.put(g);
    }

    // ============================================================================================ Fallensteller

    /// A trap thrown: its arc through the air to where it lands, a small ring there.
    pub fn trap_set(&mut self, hand: Vec3, at: Vec3, r: f32, kind: TrapKind) {
        let col = match kind {
            TrapKind::Spike => STEEL_C,
            TrapKind::Frost => ICE,
            TrapKind::Mine => EMBER,
        };
        let secs = 0.4;
        let v = (at - hand) / secs + up(0.5 * 12.0 * secs);
        self.spawn(Mark::new(MOTE, hand).vel(v).life(secs).size(0.25, 0.2).col(col).grav(-12.0));
        self.after(secs, move |m| {
            m.ground_ring(at, 0.2, (r * 0.5).max(1.0), 0.4, col, 0.8);
            m.dust_ring(at, 0.6, 0.4);
        });
    }

    /// A trap lying ready: a glint now and then, its kind's colour (dull until it is armed).
    pub fn trap_idle(&mut self, at: Vec3, kind: TrapKind, armed: bool, dt: f32) {
        let (col, rate) = match kind {
            TrapKind::Spike => (STEEL_C, 3.0),
            TrapKind::Frost => (ICE, 4.0),
            TrapKind::Mine => (EMBER, 5.0),
        };
        let mut g = self.g();
        for _ in 0..g.per(if armed { rate } else { 1.0 }, dt) {
            self.spawn(Mark::new(SPARK, at + up(0.15) + g.disc(0.4)).vel(up(0.6)).life(0.5).size(0.05, 0.012).col(col));
        }
        if armed && g.per(1.2, dt) > 0 {
            self.ground_ring(at, 0.15, 0.6, 0.6, col, 0.5);
        }
        self.put(g);
    }

    /// The spike trap snapping shut: steel teeth thrust up, blood, a ring.
    pub fn spike_trap_spring(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let mut g = self.g();
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            let p = at + lvl(a) * 0.5;
            self.spawn(Mark::new(STREAK, p).vel((lvl(a) * 0.4 + up(1.0)) * 7.0).life(0.18).size(0.05, 0.04).col(STEEL_C).rot(12.0));
        }
        for h in hits.iter().take(8) {
            self.spray(&mut g, *h, up(1.0), 0.8, 8.0, (1.0, 3.0), Mark::new(PUFF, *h).life(0.6).size(0.2, 0.5).col(BLOOD_RED).alpha(0.6).grav(-5.0));
        }
        self.put(g);
        self.ground_ring(at, 0.3, r, 0.4, STEEL_C, 0.8);
    }

    /// The frost trap bursting: ice thrust up in shards, a ring of rime out to its edge.
    pub fn frost_trap_spring(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        self.frost_nova(at, r);
        let mut g = self.g();
        for h in hits.iter().take(10) {
            self.ring_of(&mut g, h.with_y(at.y) + up(0.2), 6.0, 0.4, 0.0, 2.5, Mark::new(SHARD, *h).life(0.5).size(0.22, 0.08).col(ICE));
        }
        self.put(g);
    }

    /// A mine going off: fire and smoke up, stones out, a black scorch.
    pub fn mine_blast(&mut self, at: Vec3, r: f32) {
        self.fire_burst(at + up(0.5), 0.9);
        let mut g = self.g();
        self.debris(&mut g, at, 14.0, 6.0, ROCK, 0.18);
        self.spray(&mut g, at + up(0.3), Vec3::Y, 0.5, 14.0, (2.0, 5.0), Mark::new(PUFF, at).life(1.4).size(0.5, 1.6).col([0.14, 0.12, 0.1]).alpha(0.5));
        self.put(g);
        self.stain(at, r * 0.7, 6.0, [0.05, 0.04, 0.03], 0.6);
        self.flash(at + up(0.8), LinearRgba::rgb(2.6, 1.1, 0.3), 140_000.0, 8.0, 0.3);
    }

    /// The minefield thrown: six arcs out from the hand, each landing on its place.
    pub fn minefield_throw(&mut self, hand: Vec3, spots: &[Vec3]) {
        for (k, s) in spots.iter().enumerate() {
            let at = *s;
            let delay = k as f32 * 0.06;
            self.after(delay, move |m| m.trap_set(hand, at, 2.5, TrapKind::Mine));
        }
    }

    // ============================================================================================ Geistwandler

    /// Geisterwölfe called: the veil torn twice, frost-blue light pouring out where each wolf steps through.
    pub fn feral_spirits(&mut self, at: Vec3, spots: &[Vec3]) {
        let mut g = self.g();
        for s in spots {
            self.swirl(&mut g, *s, 30.0, (0.3, 1.2), (0.0, 1.6), 5.0, 2.0, 0.6, Mark::new(MOTE, *s).life(0.8).size(0.14, 0.04).col(SPIRIT_FROST).alpha(0.9));
            self.ground_ring(*s, 0.2, 1.6, 0.5, SPIRIT_FROST, 0.8);
            self.seal(Seal::new(School::Frost, 1.4, 0.2, 1.4).on_ground().style(style::CLAW).colour(Vec3::new(0.7, 1.3, 2.2)).spin(0.6), Transform::from_translation(*s));
        }
        self.put(g);
        self.flash(at + up(1.0), LinearRgba::rgb(0.8, 1.4, 2.4), 90_000.0, 8.0, 0.4);
    }

    /// Geisterwandel: the walker stepping through the veil: a ring of spirit light and a puff of frost where they stood.
    pub fn spirit_walk(&mut self, at: Vec3) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(1.0), 30.0, 0.4, 3.0, 0.3, Mark::new(MOTE, at).life(0.5).size(0.14, 0.04).col(SPIRIT_FROST).alpha(0.9));
        self.spray(&mut g, at + up(0.8), Vec3::Y, 1.0, 14.0, (0.5, 2.0), Mark::new(PUFF, at).life(1.0).size(0.3, 1.0).col([0.8, 0.92, 1.0]).alpha(0.4));
        self.put(g);
    }

    /// The walker in the spirit world: a pale ghost trail behind them.
    pub fn veil_air(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(30.0, dt) {
            self.spawn(Mark::new(MOTE, at + up(0.3 + g.f() * 1.6) + g.v(0.35)).vel(g.v(0.3)).life(0.6).size(0.16, 0.03).col(SPIRIT_FROST).alpha(0.7));
        }
        self.put(g);
    }

    /// The storm of spirits as the walker comes back: frost spirits bursting out all round.
    pub fn veil_burst(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let mut g = self.g();
        self.ring_of(&mut g, at + up(0.8), 40.0, 0.5, r * 2.0, 0.5, Mark::new(STREAK, at).life(0.45).size(0.05, 0.04).col(SPIRIT_FROST).alpha(0.9).rot(15.0));
        for h in hits.iter().take(10) {
            self.spray(&mut g, *h, up(1.0), 0.9, 8.0, (1.0, 3.0), Mark::new(SHARD, *h).life(0.5).size(0.12, 0.05).col(ICE).grav(-5.0));
        }
        self.put(g);
        self.ground_ring(at, 0.5, r, 0.5, SPIRIT_FROST, 0.8);
        self.flash(at + up(1.0), LinearRgba::rgb(0.8, 1.5, 2.6), 120_000.0, 9.0, 0.35);
    }

    /// Leitwolf der Geister: a howl seen: rings of frost-blue light going out, the foes in it rimed.
    pub fn alpha_howl(&mut self, at: Vec3, r: f32, hit: &[Vec3]) {
        for k in 0..3 {
            self.after(k as f32 * 0.15, move |m| {
                m.ground_ring(at, 0.8, r * (0.6 + 0.2 * k as f32), 0.6, SPIRIT_FROST, 0.8 - 0.2 * k as f32);
            });
        }
        let mut g = self.g();
        self.swirl(&mut g, at, 50.0, (0.4, 1.8), (0.0, 2.4), 4.0, 3.0, 0.4, Mark::new(MOTE, at).life(1.0).size(0.16, 0.05).col(SPIRIT_FROST).alpha(0.9));
        for h in hit.iter().take(10) {
            self.ring_of(&mut g, *h + up(0.3), 6.0, 0.6, 0.0, 1.5, Mark::new(SHARD, *h).life(0.7).size(0.12, 0.05).col(ICE));
        }
        self.put(g);
        self.seal(Seal::new(School::Frost, 3.0, 0.3, 2.0).on_ground().style(style::CLAW).colour(Vec3::new(0.8, 1.4, 2.4)).spin(-0.5), Transform::from_translation(at));
        self.flash(at + up(1.4), LinearRgba::rgb(0.8, 1.4, 2.6), 200_000.0, 12.0, 0.5);
    }

    // ============================================================================================ Sternenhüter

    /// Sichelmond: a crescent of moonlight sweeping from the hand 30 m on, its silver line behind it.
    pub fn moon_sickle(&mut self, from: Vec3, to: Vec3) {
        let secs = 0.45;
        let d = (to - from).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(d).normalize_or(Vec3::X);
        let v = (to - from) / secs;
        for k in 0..11 {
            let a = (k as f32 / 10.0 - 0.5) * 2.4;
            let p = from + side * a.sin() * 1.2 - d * (1.0 - a.cos()) * 0.6;
            self.spawn(Mark::new(MOTE, p).vel(v).life(secs).size(0.3, 0.12).col(if k % 2 == 0 { MOON } else { STARLIGHT }));
        }
        self.spawn(Mark::new(GLOW, from).vel(v).life(secs).size(2.0, 1.6).col(MOON).alpha(0.5));
        self.line(vec![from, to], MOON_LINE, 0.05, 0.5);
        let mut g = self.g();
        self.along(&mut g, from, to, 30.0, 0.5, up(0.4), 0.3, Mark::new(SPARK, from).life(0.7).size(0.05, 0.012).col(STARLIGHT));
        self.put(g);
    }

    /// Mondbrunnen opening: a pillar of moonlight down onto the place, a pool of it.
    pub fn moon_well_open(&mut self, c: Vec3, r: f32) {
        self.line(vec![c + up(24.0), c], MOON_LINE, 0.25, 0.8);
        self.pool(c, r, 8.0, MOON, 0.35);
        self.ground_ring(c, 0.5, r, 0.6, MOON, 0.9);
        self.flash(c + up(2.0), LinearRgba::rgb(1.2, 1.6, 2.6), 160_000.0, 12.0, 0.6);
    }

    /// The well pouring: drops of moonlight falling, motes rising from its pool.
    pub fn moon_well_air(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        self.fall(&mut g, c, r * 0.8, 40.0 * dt, 10.0, 9.0, Vec3::ZERO, Mark::new(STREAK, c).size(0.03, 0.03).col(MOON).alpha(0.8).rot(25.0));
        for _ in 0..g.per(14.0, dt) {
            self.spawn(Mark::new(MOTE, c + g.disc(r) + up(0.1)).vel(up(0.8)).life(1.0).size(0.1, 0.03).col(STARLIGHT).alpha(0.8));
        }
        self.put(g);
    }

    /// The well's pulse each second: a ring of silver, a mote of it onto each one healed.
    pub fn moon_well_pulse(&mut self, c: Vec3, r: f32, healed: &[Vec3]) {
        self.ground_ring(c, 0.3, r, 0.5, MOON, 0.5);
        for p in healed.iter().take(8) {
            self.spawn(Mark::new(MOTE, *p + up(1.0)).vel(up(1.0)).life(0.6).size(0.35, 0.1).col([0.85, 1.0, 0.9]));
        }
    }

    /// The starfall's sky over the druid: small stars glinting high up.
    pub fn starfall_air(&mut self, c: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(10.0, dt) {
            self.spawn(Mark::new(MOTE, c + g.disc(6.0) + up(10.0 + g.f() * 4.0)).life(0.6).size(0.2, 0.05).col(STARLIGHT).alpha(0.8));
        }
        self.put(g);
    }

    /// Sternenlicht: a critical arcane blow mends the druid: a breath of silver at their heart.
    pub fn starlight_mend(&mut self, at: Vec3) {
        self.spawn(Mark::new(MOTE, at + up(1.2)).vel(up(0.6)).life(0.5).size(0.5, 0.1).col(MOON));
    }

    // ============================================================================================ Seelenschmied

    /// A splinter of soul torn out of `from` and flying to the smith (`to`).
    pub fn soul_rend(&mut self, from: Vec3, to: Vec3) {
        let mut g = self.g();
        self.draw_in(&mut g, &[from], to, 10.0, 0.45, SOUL, 0.16);
        self.star_rays(&mut g, from, 4, 4.0, SOUL, 0.04, 0.2);
        self.put(g);
        self.spawn(Mark::new(SHARD, from).vel((to - from) / 0.45).life(0.45).size(0.3, 0.1).col(SOUL).rot(8.0));
        self.line(vec![from, to], SOUL_LINE, 0.025, 0.3);
    }

    /// Seelengeschoss: the shards leaving the smith all at once, a ring of soul fire about them.
    pub fn soul_barrage(&mut self, at: Vec3, n: u32) {
        self.ground_ring(at, 0.3, 2.0 + n as f32 * 0.3, 0.5, SOUL, 0.8);
        let mut g = self.g();
        self.ring_of(&mut g, at + up(2.2), 6.0 * n as f32, 0.9, 3.0, 2.0, Mark::new(MOTE, at).life(0.4).size(0.14, 0.04).col(SOUL));
        self.put(g);
    }

    /// The smith's shards going round them (`n` of them, the time `t`).
    pub fn soul_shards(&mut self, at: Vec3, n: u32, t: f32, dt: f32) {
        for k in 0..n {
            let a = t * 2.4 + k as f32 / n as f32 * TAU;
            let p = at + up(1.9 + (t * 3.0 + k as f32).sin() * 0.15) + lvl(a) * 0.95;
            self.spawn(Mark::new(SHARD, p).life(dt * 1.5 + 0.02).size(0.2, 0.07).col(SOUL).rot(a));
            self.spawn(Mark::new(GLOW, p).life(dt * 1.5 + 0.02).size(0.45, 0.45).col(SOUL_DEEP).alpha(0.5));
        }
    }

    /// Seelenschmiede opening: an anvil of soul fire struck into the ground, sparks all round.
    pub fn soul_forge_open(&mut self, c: Vec3, r: f32) {
        let mut g = self.g();
        self.spray(&mut g, c + up(0.6), Vec3::Y, 0.9, 40.0, (3.0, 8.0), Mark::new(SPARK, c).life(0.8).size(0.05, 0.012).col(SOUL).grav(-9.0));
        self.cracks(&mut g, c, 6, r * 0.8, SOUL, 0.05, 10.0);
        self.put(g);
        self.ground_ring(c, 0.4, r, 0.6, SOUL, 0.9);
        self.flash(c + up(1.0), LinearRgba::rgb(0.8, 1.6, 2.6), 180_000.0, 12.0, 0.5);
    }

    /// The forge burning: blue-white flames over its heart, embers of soul going up.
    pub fn soul_forge_air(&mut self, c: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(40.0, dt) {
            self.spawn(Mark::new(FLAME, c + g.disc(1.0) + up(0.2)).vel(up(2.0 + g.f() * 2.0)).life(0.5).size(0.5, 0.1).col(if g.chance(0.5) { SOUL } else { SOUL_DEEP }).alpha(0.85));
        }
        for _ in 0..g.per(10.0, dt) {
            self.spawn(Mark::new(MOTE, c + g.disc(r) + up(0.1)).vel(up(1.0)).life(1.0).size(0.1, 0.03).col(SOUL).alpha(0.7));
        }
        self.put(g);
    }

    /// A blow of the forge's hammer: a ring of soul fire, and (when it forges one) a shard flying to its smith.
    pub fn soul_forge_strike(&mut self, c: Vec3, to: Vec3) {
        self.ground_ring(c, 0.4, 3.0, 0.4, SOUL, 0.7);
        let mut g = self.g();
        self.star_rays(&mut g, c + up(0.8), 6, 6.0, SOUL, 0.05, 0.25);
        self.put(g);
        if to.distance(c) > 0.5 {
            self.soul_rend(c + up(1.0), to + up(1.6));
        }
    }
}
