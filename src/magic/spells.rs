//! What each school and each spell is made of. The numbers for fire are Small Magic's own (`spells.js`: the bolt in
//! flight and the burst where it lands); the other schools are made the same way, of the same marks, after Small
//! Magic's water, wind and growth.

use super::bolt::{Stroke, StrokeKind};
use super::kind::*;
use super::seal::Seal;
use super::{Attract, MagicFx, Mark, G};
use crate::combat::projectile::ProjStyle;
use crate::data::School;
use bevy::prelude::*;

const TAU: f32 = std::f32::consts::TAU;

pub const PETALS: [[f32; 3]; 4] = [[0.9, 0.2, 0.12], [0.2, 0.35, 0.9], [1.0, 0.95, 0.85], [0.95, 0.75, 0.1]];
const DUST: [f32; 3] = [0.55, 0.5, 0.42];
const SMOKE: [f32; 3] = [0.1, 0.1, 0.13];
const MIST: [f32; 3] = [0.85, 0.93, 1.0];
/// lightning: blue-white
pub const BOLT_BLUE: Vec3 = Vec3::new(0.8, 1.05, 2.2);
/// the wild's lightning: green-white
pub const BOLT_GREEN: Vec3 = Vec3::new(0.85, 1.9, 0.9);
/// a blade's sweep: steel, white-gold
pub const STEEL: Vec3 = Vec3::new(2.3, 2.05, 1.55);
/// a blade's sweep, burning
pub const EMBER: Vec3 = Vec3::new(2.6, 0.95, 0.22);
/// what strikes the player: dark red
pub const BLOOD: Vec3 = Vec3::new(1.9, 0.32, 0.22);

fn up(y: f32) -> Vec3 {
    Vec3::Y * y
}

/// A school's own colours: (spark, mote, glow, streak, rune).
pub fn palette(s: School) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
    match s {
        School::Fire => ([1.0, 0.6, 0.15], [1.0, 0.8, 0.45], [1.0, 0.5, 0.12], [1.0, 0.75, 0.4], [1.0, 0.6, 0.25]),
        School::Frost => ([0.75, 0.95, 1.0], [0.85, 0.97, 1.0], [0.25, 0.65, 1.0], [0.35, 0.78, 1.0], [0.6, 0.9, 1.0]),
        School::Arcane => ([0.9, 0.6, 1.0], [1.0, 0.75, 1.0], [0.6, 0.3, 1.0], [0.8, 0.6, 1.0], [0.85, 0.55, 1.0]),
        School::Nature => ([0.8, 1.0, 0.45], [0.75, 1.0, 0.4], [0.35, 0.9, 0.25], [0.7, 1.0, 0.5], [0.6, 1.0, 0.45]),
        School::Shadow => ([0.75, 0.35, 1.0], [0.8, 0.5, 1.0], [0.45, 0.1, 0.7], [0.7, 0.35, 1.0], [0.7, 0.3, 1.0]),
        School::Holy => ([1.0, 0.9, 0.6], [1.0, 0.95, 0.6], [1.0, 0.85, 0.45], [1.0, 0.93, 0.7], [1.0, 0.85, 0.45]),
        School::Physical => ([1.0, 0.92, 0.7], [1.0, 0.95, 0.8], [1.0, 0.95, 0.8], [1.0, 1.0, 0.95], [1.0, 0.9, 0.6]),
    }
}

fn light_col(s: School) -> LinearRgba {
    let c = super::seal::col(s);
    LinearRgba::rgb(c.x, c.y, c.z)
}

/// How big an effect is, 0 (small) to 1 (great), from the scale the game asks for (0.5 a stray arrow, 1 a bolt, 2 a
/// meteor).
fn bigness(scale: f32) -> f32 {
    ((scale - 0.6) / 1.4).clamp(0.0, 1.0)
}

impl MagicFx {
    // ============================================================================================ where a spell lands

    /// Where a bolt or a blow lands.
    pub fn burst(&mut self, p: Vec3, school: School, scale: f32) {
        let big = bigness(scale);
        match school {
            School::Fire => self.fire_burst(p, big * 0.8 + 0.1 * scale.min(1.0)),
            School::Frost => self.frost_burst(p, big),
            School::Arcane => self.arcane_burst(p, big),
            School::Nature => self.nature_burst(p, big),
            School::Holy => self.holy_burst(p, big),
            School::Shadow => self.shadow_burst(p, big),
            School::Physical => self.blow(p, big),
        }
    }

    /// Small Magic's fire burst, as it is: tongues of fire flung out and up, embers that fall, smoke that rises and
    /// drifts, two glows (a flash and a long one), a light, a ring through the grass, and the land scorched.
    pub fn fire_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        let r = 1.5 + 2.3 * big;
        for _ in 0..g.n(70.0 + 150.0 * big) {
            let a = g.f() * TAU;
            let u = g.f();
            let sp = (2.0 + 7.0 * g.f()) * (1.0 + big);
            let at = p + Vec3::new(g.r(0.3), 0.2, g.r(0.3));
            let life = 0.35 + 0.55 * g.f();
            self.spawn(Mark::new(FLAME, at).vel(Vec3::new(a.cos() * sp * (1.0 - u * 0.6), 1.0 + u * sp * 0.8, a.sin() * sp * (1.0 - u * 0.6))).life(life).size(0.5 + 0.6 * big, 1.0 + 1.3 * big).drag(2.4));
        }
        for _ in 0..g.n(40.0 + 90.0 * big) {
            let a = g.f() * TAU;
            let sp = 4.0 + 12.0 * g.f();
            let v = Vec3::new(a.cos() * sp, 3.0 + 9.0 * g.f(), a.sin() * sp);
            let life = 0.8 + 1.2 * g.f();
            self.spawn(Mark::new(SPARK, p + up(0.3)).vel(v).life(life).size(0.045, 0.012).col([1.0, 0.6, 0.15]).grav(-9.0).drag(0.6));
        }
        // (fewer and smaller than Small Magic's, whose bursts are rarer: here a fire mage throws one every two seconds)
        for _ in 0..g.n(3.0 + 9.0 * big) {
            let at = p + Vec3::new(g.r(r * 0.5), 0.6 + g.f(), g.r(r * 0.5));
            let v = Vec3::new(g.r(1.2), 1.8 + 1.8 * g.f(), g.r(1.2));
            let life = 1.8 + 1.8 * g.f() * (0.5 + big);
            self.spawn(Mark::new(PUFF, at).vel(v).life(life).size(0.6 + big, 1.8 + 3.8 * big).col([0.16, 0.15, 0.17]).alpha(0.32 + 0.18 * big).wind(1.0).drag(0.5));
        }
        self.spawn(Mark::new(GLOW, p + up(0.8)).life(0.28).size(2.0 + 2.5 * big, 5.0 + 7.0 * big).col([1.0, 0.86, 0.55]).alpha(0.7));
        self.spawn(Mark::new(GLOW, p + up(1.2)).life(1.3).size(3.0 + 3.0 * big, 6.0 + 7.0 * big).col([1.0, 0.4, 0.08]).alpha(0.16));
        self.put(g);
        self.flash(p + up(1.0), LinearRgba::rgb(2.2, 1.0, 0.3), 350_000.0 * (1.0 + 2.0 * big), 10.0 + 10.0 * big, 0.5 + 0.3 * big);
        self.mark_land(p, 1.0 + 1.6 * big, School::Fire, 0.5 + big);
        self.shake(0.08 + 0.4 * big);
    }

    /// Cold: shards flung out that fall, motes of rime, a breath of mist, lines of cold running out along the ground.
    pub fn frost_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(45.0 + 80.0 * big) {
            let d = g.dir();
            let sp = 3.0 + 9.0 * g.f();
            let v = d * sp + up(2.0 + 6.0 * g.f());
            let c = if g.chance(0.5) { [0.75, 0.95, 1.0] } else { [0.5, 0.8, 1.0] };
            let life = 0.5 + 0.6 * g.f();
            self.spawn(Mark::new(SPARK, p).vel(v).life(life).size(0.055, 0.015).col(c).grav(-9.0).drag(0.8));
        }
        for _ in 0..g.n(22.0 + 30.0 * big) {
            let v = g.v(2.6) + up(0.8);
            let life = 0.5 + 0.5 * g.f();
            self.spawn(Mark::new(MOTE, p + g.v(0.3)).vel(v).life(life).size(0.16, 0.03).col([0.85, 0.97, 1.0]).drag(1.5));
        }
        for _ in 0..g.n(4.0 + 9.0 * big) {
            let at = p + g.disc(0.5 + big) + up(g.f() * 0.4);
            let v = g.dir() * (0.6 + 1.2 * g.f()) + up(0.3 + 0.6 * g.f());
            let life = 1.2 + 1.0 * g.f();
            self.spawn(Mark::new(PUFF, at).vel(v).life(life).size(0.35 + 0.5 * big, 1.2 + 2.2 * big).col(MIST).alpha(0.3 + 0.1 * big).drag(0.8).wind(0.5));
        }
        for _ in 0..g.n(10.0 + 16.0 * big) {
            let d = g.dir();
            let sp = 6.0 + 3.0 * g.f();
            let rot = 14.0 + 12.0 * g.f();
            self.spawn(Mark::new(STREAK, p + d * 0.3).vel(d * sp + up(g.r(0.6))).life(0.35).size(0.014, 0.012).col([0.35, 0.78, 1.0]).alpha(0.8).rot(rot));
        }
        self.spawn(Mark::new(GLOW, p).life(0.25).size(2.0 + 2.0 * big, 4.0 + 5.0 * big).col([0.6, 0.85, 1.0]).alpha(0.55));
        self.spawn(Mark::new(GLOW, p).life(1.0).size(3.0, 6.0 + 6.0 * big).col([0.25, 0.6, 1.0]).alpha(0.14));
        self.put(g);
        self.flash(p + up(0.5), LinearRgba::rgb(0.6, 0.9, 2.0), 250_000.0 * (1.0 + 1.5 * big), 9.0 + 8.0 * big, 0.45);
        self.mark_land(p, 1.0 + 1.4 * big, School::Frost, 0.5 + big);
        self.shake(0.05 + 0.25 * big);
    }

    /// The arcane: runes thrown loose that turn and fade, motes, lines that wind outward, and its circle, written in a
    /// blink and gone.
    pub fn arcane_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(10.0 + 18.0 * big) {
            let d = g.dir();
            let v = d * (1.5 + 2.0 * g.f()) + up(1.0 + 1.6 * g.f());
            let life = 0.7 + 0.5 * g.f();
            let spin = g.r(3.0);
            self.spawn(Mark::new(RUNE, p + g.v(0.4)).vel(v).life(life).size(0.3, 0.12).col([0.85, 0.6, 1.0]).drag(1.8).alpha(0.95).spin(spin));
        }
        for _ in 0..g.n(30.0 + 50.0 * big) {
            let v = g.v(4.0);
            let c = if g.chance(0.5) { [1.0, 0.75, 1.0] } else { [0.7, 0.6, 1.0] };
            let life = 0.4 + 0.5 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(v).life(life).size(0.16, 0.03).col(c).drag(2.0));
        }
        for _ in 0..g.n(14.0 + 22.0 * big) {
            let a = g.f() * TAU;
            let tang = Vec3::new(-a.sin(), 0.0, a.cos());
            let rad = Vec3::new(a.cos(), 0.0, a.sin());
            let rot = 10.0 + 8.0 * g.f();
            self.spawn(Mark::new(STREAK, p + rad * 0.3).vel(tang * 5.0 + rad * 2.0 + up(g.r(1.0))).life(0.3).size(0.013, 0.013).col([0.8, 0.6, 1.0]).alpha(0.75).rot(rot));
        }
        self.spawn(Mark::new(GLOW, p).life(0.25).size(1.6 + 2.0 * big, 4.0 + 5.0 * big).col([0.75, 0.45, 1.0]).alpha(0.6));
        self.spawn(Mark::new(GLOW, p).life(0.9).size(2.5, 5.0 + 5.0 * big).col([0.5, 0.25, 1.0]).alpha(0.15));
        self.put(g);
        let cam_free = Transform::from_translation(p).looking_to(Vec3::Y, Vec3::Z);
        self.seal(Seal::new(School::Arcane, 0.9 + 1.2 * big, 0.1, 0.55).spin(2.0).fade(0.3), cam_free);
        self.flash(p, LinearRgba::rgb(1.4, 0.6, 2.2), 220_000.0 * (1.0 + big), 8.0 + 6.0 * big, 0.4);
        self.shake(0.05 + 0.2 * big);
    }

    /// The wild: leaves and petals torn loose, motes, lines of growth rising, a breath of spores.
    pub fn nature_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(18.0 + 30.0 * big) {
            let petal = g.chance(0.25);
            let c = if petal { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.62, 0.12] };
            let v = Vec3::new(g.r(2.6), 1.5 + 3.0 * g.f(), g.r(2.6));
            let life = 1.2 + 0.8 * g.f();
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            self.spawn(Mark::new(LEAF, p + g.v(0.3)).vel(v).life(life).size(0.09, 0.12).col(c).grav(-3.5).drag(0.7).rot(rot).spin(spin));
        }
        for _ in 0..g.n(22.0 + 30.0 * big) {
            let c = if g.chance(0.6) { [0.75, 1.0, 0.4] } else { [1.0, 0.95, 0.6] };
            let v = g.v(2.0) + up(1.5);
            let life = 0.6 + 0.6 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(v).life(life).size(0.14, 0.03).col(c).drag(1.2));
        }
        for _ in 0..g.n(8.0 + 10.0 * big) {
            let v = Vec3::new(g.r(0.3), 2.2 + 1.5 * g.f(), g.r(0.3));
            let rot = 22.0 + 16.0 * g.f();
            let life = 0.7 + 0.4 * g.f();
            self.spawn(Mark::new(STREAK, p + g.disc(0.6)).vel(v).life(life).size(0.02, 0.02).col([0.7, 1.0, 0.5]).alpha(0.7).rot(rot));
        }
        for _ in 0..g.n(3.0 + 4.0 * big) {
            let life = 1.2 + 0.6 * g.f();
            self.spawn(Mark::new(PUFF, p + g.v(0.4)).vel(g.v(0.8) + up(0.6)).life(life).size(0.5, 1.8 + big).col([0.55, 0.72, 0.35]).alpha(0.25).drag(1.0).wind(0.6));
        }
        self.spawn(Mark::new(GLOW, p).life(0.3).size(1.4 + 2.0 * big, 3.5 + 4.0 * big).col([0.6, 1.0, 0.3]).alpha(0.45));
        self.put(g);
        self.flash(p, LinearRgba::rgb(0.9, 2.0, 0.5), 160_000.0 * (1.0 + big), 7.0 + 6.0 * big, 0.4);
    }

    /// Light: motes thrown out, lines rising, runes of gold.
    pub fn holy_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(30.0 + 50.0 * big) {
            let v = g.dir() * (2.0 + 3.0 * g.f()) + up(1.0 + 2.0 * g.f());
            let life = 0.6 + 0.6 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(v).life(life).size(0.17, 0.04).col([1.0, 0.95, 0.6]).drag(1.5));
        }
        for _ in 0..g.n(10.0 + 16.0 * big) {
            let v = up(5.0 + 5.0 * g.f()) + g.v(0.6);
            let rot = 16.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, p + g.disc(0.5)).vel(v).life(0.5).size(0.025, 0.02).col([1.0, 0.93, 0.7]).alpha(0.8).rot(rot));
        }
        for _ in 0..g.n(4.0 + 6.0 * big) {
            let v = g.dir() * 1.2 + up(1.2 + g.f());
            self.spawn(Mark::new(RUNE, p + g.v(0.4)).vel(v).life(0.9).size(0.26, 0.12).col([1.0, 0.85, 0.45]).drag(1.5));
        }
        self.spawn(Mark::new(GLOW, p).life(0.3).size(2.0 + 2.0 * big, 5.0 + 5.0 * big).col([1.0, 0.9, 0.55]).alpha(0.65));
        self.spawn(Mark::new(GLOW, p).life(1.2).size(3.0, 6.0 + 4.0 * big).col([1.0, 0.75, 0.3]).alpha(0.15));
        self.put(g);
        self.flash(p, LinearRgba::rgb(2.2, 1.8, 0.9), 250_000.0 * (1.0 + big), 9.0 + 6.0 * big, 0.45);
    }

    /// Shadow: smoke darker than smoke, violet embers, runes.
    pub fn shadow_burst(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(8.0 + 10.0 * big) {
            let v = g.dir() * (1.0 + 1.5 * g.f()) + up(0.5);
            let life = 1.2 + 0.8 * g.f();
            self.spawn(Mark::new(PUFF, p + g.v(0.3)).vel(v).life(life).size(0.5 + 0.5 * big, 1.8 + 1.6 * big).col([0.06, 0.03, 0.09]).alpha(0.55).drag(1.0));
        }
        for _ in 0..g.n(25.0 + 40.0 * big) {
            let v = g.dir() * (3.0 + 5.0 * g.f()) + up(1.0 + 3.0 * g.f());
            let life = 0.5 + 0.5 * g.f();
            self.spawn(Mark::new(SPARK, p).vel(v).life(life).size(0.045, 0.012).col([0.75, 0.35, 1.0]).grav(-4.0).drag(1.0));
        }
        for _ in 0..g.n(4.0 + 6.0 * big) {
            let v = g.dir() * 1.5 + up(0.8);
            self.spawn(Mark::new(RUNE, p + g.v(0.4)).vel(v).life(0.8).size(0.26, 0.1).col([0.7, 0.3, 1.0]).drag(1.5));
        }
        self.spawn(Mark::new(GLOW, p).life(0.3).size(1.4 + 2.0 * big, 3.5 + 4.0 * big).col([0.55, 0.15, 0.9]).alpha(0.5));
        self.put(g);
        self.flash(p, LinearRgba::rgb(1.2, 0.3, 2.0), 160_000.0 * (1.0 + big), 7.0 + 5.0 * big, 0.4);
        self.shake(0.05 + 0.2 * big);
    }

    /// A blow (steel, a claw, a club): sparks, a star where it struck, a breath of dust, the line of the stroke.
    pub fn blow(&mut self, p: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(16.0 + 30.0 * big) {
            let v = g.dir() * (4.0 + 6.0 * g.f()) + up(1.0 + 5.0 * g.f());
            let life = 0.25 + 0.3 * g.f();
            self.spawn(Mark::new(SPARK, p).vel(v).life(life).size(0.04, 0.012).col([1.0, 0.92, 0.7]).grav(-9.0).drag(0.8));
        }
        for _ in 0..g.n(2.0 + 5.0 * big) {
            let life = 0.9 + 0.5 * g.f();
            self.spawn(Mark::new(PUFF, p - up(0.4) + g.v(0.3)).vel(g.v(1.0) + up(0.6)).life(life).size(0.4, 1.4 + big).col(DUST).alpha(0.32).drag(1.0).wind(0.5));
        }
        // (the line the stroke went: drawn across where it struck)
        let side = Vec3::new(g.r(1.0), -0.6 - 0.3 * g.f(), g.r(1.0)).normalize_or(Vec3::NEG_Y);
        for k in 0..2 + (big * 2.0) as u32 {
            let off = side * (k as f32 * 0.08 - 0.06);
            self.spawn(Mark::new(STREAK, p + off).vel(side * 0.5).life(0.16).size(0.03 + 0.02 * big, 0.028).col([1.0, 1.0, 0.95]).alpha(0.85).rot(34.0));
        }
        self.spawn(Mark::new(MOTE, p).life(0.22).size(0.5 + 0.5 * big, 0.1).col([1.0, 0.95, 0.8]));
        self.spawn(Mark::new(GLOW, p).life(0.14).size(0.8 + 1.2 * big, 2.0 + 3.0 * big).col([1.0, 0.95, 0.8]).alpha(0.5));
        self.put(g);
    }

    // ============================================================================================ spells on an area

    /// A spell over a circle on the ground (centred at `c`, on the ground).
    pub fn blast(&mut self, c: Vec3, r: f32, school: School, scale: f32) {
        let mut g = self.g();
        let s = scale.clamp(0.3, 2.5);
        let area = (r * r).min(60.0);
        match school {
            School::Fire => {
                for _ in 0..g.n((30.0 + 9.0 * area * s.sqrt()).min(420.0)) {
                    let at = c + g.disc(r * 0.92) + up(0.1);
                    let v = Vec3::new(g.r(0.8), 1.5 + 4.0 * g.f(), g.r(0.8)) * (1.0 + 0.3 * s);
                    let life = 0.4 + 0.6 * g.f();
                    self.spawn(Mark::new(FLAME, at).vel(v).life(life).size(0.4 + 0.25 * s, 0.9 + 0.7 * s).drag(1.6));
                }
                // a ring of fire running outward
                let ring = g.n(12.0 * r).max(8);
                for i in 0..ring {
                    let a = i as f32 / ring as f32 * TAU + g.r(0.1);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let life = 0.45 + 0.2 * g.f();
                    self.spawn(Mark::new(FLAME, c + d * r * 0.35 + up(0.15)).vel(d * r * 2.0 + up(0.8)).life(life).size(0.5, 1.0).drag(1.6));
                }
                for _ in 0..g.n(30.0 + 8.0 * r * s) {
                    let v = g.dir() * (3.0 + 7.0 * g.f()) + up(3.0 + 7.0 * g.f());
                    let life = 0.8 + 1.2 * g.f();
                    self.spawn(Mark::new(SPARK, c + g.disc(r * 0.6) + up(0.3)).vel(v).life(life).size(0.045, 0.012).col([1.0, 0.6, 0.15]).grav(-9.0).drag(0.6));
                }
                for _ in 0..g.n((2.0 + 0.7 * r * s).min(12.0)) {
                    let life = 2.0 + 1.5 * g.f();
                    self.spawn(Mark::new(PUFF, c + g.disc(r * 0.7) + up(0.6 + g.f())).vel(Vec3::new(g.r(1.0), 1.6 + 1.6 * g.f(), g.r(1.0))).life(life).size(0.9, 2.2 + r * 0.25).col([0.16, 0.15, 0.17]).alpha(0.32).wind(1.0).drag(0.5));
                }
                self.spawn(Mark::new(GLOW, c + up(0.8)).life(0.3).size(r * 0.6, r * 1.6).col([1.0, 0.75, 0.4]).alpha(0.55));
                self.spawn(Mark::new(GLOW, c + up(1.2)).life(1.4).size(r, r * 2.0).col([1.0, 0.4, 0.08]).alpha(0.14));
            }
            School::Frost => {
                let ring = g.n(10.0 * r).max(8);
                for i in 0..ring {
                    let a = i as f32 / ring as f32 * TAU + g.r(0.15);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let life = 1.0 + 0.4 * g.f();
                    self.spawn(Mark::new(PUFF, c + d * r * 0.3 + up(0.3)).vel(d * r * 2.4 + up(0.2)).life(life).size(0.5, 1.7).col(MIST).alpha(0.36).drag(1.6));
                }
                for _ in 0..g.n(12.0 * r) {
                    let d = g.dir();
                    let at = c + d * r * g.f().sqrt() + up(0.1);
                    let life = 0.5 + 0.3 * g.f();
                    self.spawn(Mark::new(SPARK, at).vel(up(4.0 + 6.0 * g.f()) + d * 2.0).life(life).size(0.06, 0.02).col([0.8, 0.95, 1.0]).grav(-12.0));
                }
                for _ in 0..g.n(6.0 * r) {
                    let d = g.dir();
                    let sp = 5.0 + 3.0 * g.f();
                    let rot = 14.0 + 12.0 * g.f();
                    self.spawn(Mark::new(STREAK, c + d * 0.4 + up(0.14)).vel(d * sp).life((r * 0.9 / sp).min(1.1)).size(0.014, 0.012).col([0.35, 0.78, 1.0]).alpha(0.8).rot(rot));
                }
                for _ in 0..g.n(8.0 * r) {
                    let at = c + g.dir() * r * (0.75 + 0.25 * g.f()) + up(0.1 + 0.4 * g.f());
                    self.spawn(Mark::new(MOTE, at).vel(up(0.5)).life(0.6).size(0.1, 0.02).col([0.8, 0.95, 1.0]));
                }
                self.spawn(Mark::new(GLOW, c + up(0.5)).life(0.3).size(r * 0.5, r * 1.4).col([0.5, 0.8, 1.0]).alpha(0.5));
                self.seal(Seal::new(School::Frost, r, 0.12, 1.1).on_ground().spin(0.3).strength(0.8), Transform::from_translation(c));
            }
            School::Holy => {
                let ring = g.n(10.0 * r).max(8);
                for i in 0..ring {
                    let a = i as f32 / ring as f32 * TAU;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    self.spawn(Mark::new(MOTE, c + d * 0.5 + up(0.3)).vel(d * r * 2.0 + up(1.0)).life(0.6).size(0.16, 0.03).col([1.0, 0.95, 0.6]).drag(1.5));
                    let life = 0.9 + 0.4 * g.f();
                    self.spawn(Mark::new(PUFF, c + d * 0.6 + up(0.2)).vel(d * r * 1.6 + up(0.3)).life(life).size(0.5, 1.6).col(DUST).alpha(0.28).drag(1.5));
                }
                for _ in 0..g.n(16.0 + 4.0 * r) {
                    let rot = 18.0 + 12.0 * g.f();
                    self.spawn(Mark::new(STREAK, c + g.disc(r * 0.6) + up(0.2)).vel(up(6.0 + 6.0 * g.f())).life(0.6).size(0.03, 0.02).col([1.0, 0.93, 0.7]).alpha(0.8).rot(rot));
                }
                for _ in 0..g.n(6.0 * r) {
                    let life = 0.8 + 0.6 * g.f();
                    self.spawn(Mark::new(MOTE, c + g.disc(r) + up(0.2)).vel(up(1.0 + 2.0 * g.f())).life(life).size(0.12, 0.03).col([1.0, 0.9, 0.55]));
                }
                self.spawn(Mark::new(GLOW, c + up(0.8)).life(0.35).size(r * 0.6, r * 1.5).col([1.0, 0.9, 0.55]).alpha(0.5));
            }
            School::Nature => {
                for _ in 0..g.n(8.0 * r + 10.0) {
                    let a = g.f() * TAU;
                    let rr = r * (0.3 + 0.7 * g.f());
                    let at = c + Vec3::new(a.cos() * rr, 0.2, a.sin() * rr);
                    let petal = g.chance(0.3);
                    let col = if petal { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.62, 0.12] };
                    let v = Vec3::new(-a.sin() * 2.4 + g.r(0.4), 0.9 + 1.8 * g.f(), a.cos() * 2.4 + g.r(0.4));
                    let life = 1.4 + g.f();
                    let (rot, spin) = (g.f() * TAU, g.r(8.0));
                    self.spawn(Mark::new(LEAF, at).vel(v).life(life).size(0.1, 0.15).col(col).grav(-0.6).drag(0.5).rot(rot).spin(spin));
                }
                for _ in 0..g.n(6.0 * r + 8.0) {
                    let c2 = if g.chance(0.5) { [0.75, 1.0, 0.4] } else { [1.0, 0.95, 0.6] };
                    let life = 1.0 + g.f();
                    self.spawn(Mark::new(MOTE, c + g.disc(r) + up(0.1)).vel(Vec3::new(g.r(0.2), 0.8 + 1.8 * g.f(), g.r(0.2))).life(life).size(0.13, 0.04).col(c2));
                }
                for _ in 0..g.n(4.0 * r + 4.0) {
                    let rot = 22.0 + 16.0 * g.f();
                    let life = 0.9 + 0.6 * g.f();
                    self.spawn(Mark::new(STREAK, c + g.disc(r) + up(0.3)).vel(Vec3::new(g.r(0.3), 2.2 + 1.5 * g.f(), g.r(0.3))).life(life).size(0.02, 0.02).col([0.7, 1.0, 0.5]).alpha(0.7).rot(rot));
                }
                self.spawn(Mark::new(GLOW, c + up(0.6)).life(1.0 + 0.6 * g.f()).size(r * 0.4, r * 1.0).col([0.6, 1.0, 0.3]).alpha(0.12));
            }
            School::Arcane => {
                for _ in 0..g.n(3.0 * r + 6.0) {
                    let d = g.dir();
                    let at = c + d * r * (0.7 + 0.3 * g.f()) + up(0.2);
                    let v = Vec3::new(-d.z, 0.0, d.x) * 1.5 + up(1.2 + g.f());
                    let life = 0.9 + 0.4 * g.f();
                    self.spawn(Mark::new(RUNE, at).vel(v).life(life).size(0.32, 0.14).col([0.85, 0.6, 1.0]).drag(1.0));
                }
                for _ in 0..g.n(10.0 * r) {
                    let life = 0.5 + 0.5 * g.f();
                    self.spawn(Mark::new(MOTE, c + g.disc(r) + up(0.3)).vel(g.v(1.0) + up(1.5)).life(life).size(0.13, 0.03).col([1.0, 0.75, 1.0]).drag(1.0));
                }
                self.spawn(Mark::new(GLOW, c + up(0.6)).life(0.35).size(r * 0.5, r * 1.3).col([0.7, 0.4, 1.0]).alpha(0.45));
            }
            School::Shadow => {
                let ring = g.n(8.0 * r).max(6);
                for i in 0..ring {
                    let a = i as f32 / ring as f32 * TAU;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let life = 1.2 + 0.5 * g.f();
                    self.spawn(Mark::new(PUFF, c + d * 0.4 + up(0.4)).vel(d * r * 1.8 + up(0.5)).life(life).size(0.6, 2.0 + 0.2 * r).col([0.06, 0.03, 0.09]).alpha(0.5).drag(1.4));
                }
                for _ in 0..g.n(8.0 * r) {
                    let v = g.dir() * (2.0 + 4.0 * g.f()) + up(2.0 + 3.0 * g.f());
                    let life = 0.6 + 0.5 * g.f();
                    self.spawn(Mark::new(SPARK, c + g.disc(r * 0.6) + up(0.2)).vel(v).life(life).size(0.045, 0.012).col([0.75, 0.35, 1.0]).grav(-5.0).drag(1.0));
                }
                self.spawn(Mark::new(GLOW, c + up(0.6)).life(0.35).size(r * 0.5, r * 1.3).col([0.5, 0.12, 0.85]).alpha(0.45));
            }
            School::Physical => {
                self.put(g);
                self.dust_ring(c, r, s);
                return;
            }
        }
        self.put(g);
        self.flash(c + up(1.5), light_col(school), 200_000.0 * s * (1.0 + r * 0.15), 8.0 + r * 2.0, 0.5);
        self.mark_land(c, r, school, s);
        if r > 3.0 || s > 1.0 {
            self.shake(0.12 * s);
        }
    }

    /// Dust flung out along the ground in a ring, with grit and a ring through the grass: a landing, a slam.
    pub fn dust_ring(&mut self, c: Vec3, r: f32, s: f32) {
        let mut g = self.g();
        let ring = g.n(3.5 * r + 6.0).max(6);
        for i in 0..ring {
            let a = i as f32 / ring as f32 * TAU + g.r(0.2);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 1.0 + 0.5 * g.f();
            self.spawn(Mark::new(PUFF, c + d * 0.4 + up(0.25)).vel(d * r * (1.4 + 0.6 * g.f()) + up(0.4)).life(life * 0.8).size(0.5, 1.4 + 0.15 * r).col(DUST).alpha(0.3).drag(1.4).wind(0.4));
        }
        for _ in 0..g.n(6.0 * r * s) {
            let d = g.dir();
            let life = 0.5 + 0.4 * g.f();
            self.spawn(Mark::new(SPARK, c + d * 0.3 + up(0.2)).vel(d * (2.0 + 3.0 * g.f()) + up(3.0 + 5.0 * g.f())).life(life).size(0.05, 0.02).col([0.9, 0.8, 0.6]).grav(-12.0).drag(0.4));
        }
        self.spawn(Mark::new(GLOW, c + up(0.3)).life(0.18).size(r * 0.4, r * 1.0).col([1.0, 0.92, 0.75]).alpha(0.35));
        self.put(g);
        self.mark_land(c, r, School::Physical, s);
        if r >= 3.0 {
            self.shake(0.12 * s);
        }
    }

    /// A spell in a fan before `c` (a cleave, a breath of fire).
    pub fn fan(&mut self, c: Vec3, dir: Vec2, half: f32, r: f32, school: School) {
        let mut g = self.g();
        let base = dir.y.atan2(dir.x);
        match school {
            School::Physical => {
                // the sweep of the blade: lines along its arc, going round the way it goes
                for i in 0..g.n(26.0) {
                    let k = i as f32 / 26.0;
                    let a = base - half + k * half * 2.0;
                    let rr = 1.1 + 0.9 * g.f();
                    let at = c + Vec3::new(a.cos() * rr, 1.0 + g.r(0.25), a.sin() * rr);
                    let tang = Vec3::new(-a.sin(), 0.0, a.cos());
                    let rot = 26.0 + 10.0 * g.f();
                    self.spawn(Mark::new(STREAK, at).vel(tang * 6.0).life(0.2).size(0.035, 0.03).col([1.0, 1.0, 0.95]).alpha(0.8).rot(rot));
                }
                for _ in 0..g.n(6.0) {
                    let a = base + g.r(half);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let life = 0.8 + 0.4 * g.f();
                    self.spawn(Mark::new(PUFF, c + d * (0.8 + r * 0.5 * g.f()) + up(0.2)).vel(d * 2.0 + up(0.5)).life(life).size(0.4, 1.5).col(DUST).alpha(0.3).drag(1.2));
                }
            }
            School::Fire => {
                for _ in 0..g.n(14.0 * r) {
                    let a = base + g.r(half);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let at = c + d * (0.5 + g.f() * r * 0.4) + up(0.6 + g.f() * 0.6);
                    let life = 0.4 + 0.3 * g.f();
                    self.spawn(Mark::new(FLAME, at).vel(d * (r * 1.6) + up(1.0)).life(life).size(0.4, 1.2).drag(1.8));
                }
                for _ in 0..g.n(4.0 * r) {
                    let a = base + g.r(half);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let life = 2.0 + g.f();
                    self.spawn(Mark::new(PUFF, c + d * r * 0.8 + up(1.0)).vel(d + up(1.4)).life(life).size(1.0, 3.0).col(SMOKE).alpha(0.4).wind(1.0).drag(0.6));
                }
            }
            _ => {
                let (spark, mote, _, streak, _) = palette(school);
                for _ in 0..g.n(10.0 * r) {
                    let a = base + g.r(half);
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let at = c + d * (0.5 + g.f() * r) + up(0.3 + g.f() * 0.8);
                    let life = 0.4 + 0.4 * g.f();
                    self.spawn(Mark::new(MOTE, at).vel(d * 3.0 + up(1.0)).life(life).size(0.15, 0.03).col(mote).drag(1.5));
                    if g.chance(0.4) {
                        let rot = 14.0 + 10.0 * g.f();
                        self.spawn(Mark::new(STREAK, at).vel(d * 7.0).life(0.3).size(0.015, 0.012).col(streak).alpha(0.75).rot(rot));
                    }
                    if g.chance(0.3) {
                        self.spawn(Mark::new(SPARK, at).vel(d * 5.0 + up(2.0)).life(0.5).size(0.045, 0.012).col(spark).grav(-6.0));
                    }
                }
            }
        }
        self.put(g);
        let reach = Vec3::new(dir.x, 0.0, dir.y).normalize_or_zero() * r * 0.55;
        self.mark_land(c + reach, r * 0.5, school, 0.0);
    }

    // ============================================================================================ at the hands

    /// As a bolt leaves the hands: a spray of whatever it is made of.
    pub fn release(&mut self, hand: Vec3, dir: Vec3, school: School) {
        let mut g = self.g();
        let (spark, mote, glow, streak, _) = palette(school);
        for _ in 0..g.n(14.0) {
            let v = dir * 6.0 + g.v(3.0);
            let life = 0.3 + 0.3 * g.f();
            match school {
                School::Fire => self.spawn(Mark::new(SPARK, hand).vel(v).life(life).size(0.035, 0.01).col(spark).drag(2.0)),
                School::Nature | School::Physical => {
                    let rot = 30.0 + 30.0 * g.f();
                    self.spawn(Mark::new(STREAK, hand + g.v(0.2)).vel(dir * 26.0 + g.v(5.0)).life(0.25).size(0.012, 0.012).col(streak).alpha(0.5).rot(rot))
                }
                _ => self.spawn(Mark::new(MOTE, hand).vel(v).life(life).size(0.12, 0.02).col(mote).drag(2.0)),
            }
        }
        if school == School::Fire {
            for _ in 0..g.n(10.0) {
                let life = 0.2 + 0.15 * g.f();
                self.spawn(Mark::new(FLAME, hand + g.v(0.1)).vel(dir * 3.0 + g.v(0.8) + up(0.5)).life(life).size(0.15, 0.3));
            }
        }
        self.spawn(Mark::new(GLOW, hand).life(0.15).size(0.8, 1.6).col(glow).alpha(0.5));
        self.put(g);
    }

    /// The little bolt a staff or a wand casts between spells, leaving the hand: a few motes and sparks and a small
    /// glow, far less than a spell's release (it comes every two seconds or so).
    pub fn staff_shot(&mut self, hand: Vec3, dir: Vec3, school: School) {
        let mut g = self.g();
        let (spark, mote, glow, _, _) = palette(school);
        for _ in 0..g.n(5.0) {
            let v = dir * 4.0 + g.v(1.6);
            self.spawn(Mark::new(MOTE, hand).vel(v).life(0.22 + 0.15 * g.f()).size(0.07, 0.015).col(mote).drag(3.0));
        }
        for _ in 0..g.n(3.0) {
            self.spawn(Mark::new(SPARK, hand).vel(dir * 5.0 + g.v(2.0)).life(0.18).size(0.025, 0.008).col(spark).drag(2.0));
        }
        self.spawn(Mark::new(GLOW, hand).life(0.12).size(0.35, 0.7).col(glow).alpha(0.45));
        self.put(g);
    }

    /// A staff's little bolt in flight: a bright heart in a glow of the school's colour, and a few motes left behind.
    /// (The necromancer's wavers as it goes, see [`staff_wobble`], and leaves a thin dark wisp behind it.)
    pub fn staff_flight(&mut self, p: Vec3, v: Vec3, dt: f32, school: School) {
        let mut g = self.g();
        if school == School::Shadow {
            for _ in 0..g.per(16.0, dt) {
                self.spawn(Mark::new(PUFF, p + g.v(0.05)).vel(g.v(0.2) - v * 0.03).life(0.45).size(0.1, 0.3).col(super::sigs::SHADE).alpha(0.35).drag(2.0));
            }
        }
        let (spark, mote, glow, _, _) = palette(school);
        // (the heart lives a frame and a half, so that it shows at 30 frames a second as well as at 60)
        let beat = (dt * 1.6).max(0.05);
        // (a pale heart for the mage's arcane and the green of nature; a deep violet one for the necromancer's shadow,
        // so that the two staffs' bolts are not taken for each other)
        let heart = match school {
            School::Shadow => [0.62, 0.22, 0.95],
            _ => [0.5 + 0.5 * spark[0], 0.5 + 0.5 * spark[1], 0.5 + 0.5 * spark[2]],
        };
        self.spawn(Mark::new(MOTE, p).life(beat).size(0.22, 0.22).col(heart));
        self.spawn(Mark::new(GLOW, p).life(beat).size(0.8, 0.8).col(glow).alpha(0.45));
        for _ in 0..g.per(45.0, dt) {
            let life = 0.25 + 0.2 * g.f();
            self.spawn(Mark::new(MOTE, p + g.v(0.06)).vel(v * 0.06 + g.v(0.35)).life(life).size(0.07, 0.015).col(mote).drag(1.0));
        }
        self.put(g);
    }

    /// Where a staff's little bolt lands: sparks and motes of the school's colour and a short glow (a crit a little
    /// more), with no smoke, no light and no shaking.
    pub fn staff_hit(&mut self, p: Vec3, school: School, crit: bool) {
        let mut g = self.g();
        let (spark, mote, glow, _, _) = palette(school);
        let k = if crit { 1.6 } else { 1.0 };
        for _ in 0..g.n(10.0 * k) {
            let v = g.dir() * (2.0 + 3.0 * g.f()) + up(1.0);
            self.spawn(Mark::new(SPARK, p).vel(v).life(0.3 + 0.25 * g.f()).size(0.035, 0.01).col(spark).grav(-3.0).drag(1.5));
        }
        for _ in 0..g.n(4.0 * k) {
            self.spawn(Mark::new(MOTE, p + g.v(0.2)).vel(g.dir() * 1.2 + up(0.4)).life(0.45).size(0.1, 0.02).col(mote).drag(2.0));
        }
        self.spawn(Mark::new(GLOW, p).life(0.16).size(0.6 * k, 1.2 * k).col(glow).alpha(0.45));
        self.put(g);
    }

    /// While a spell is gathered at the hands: `k` is how far the cast has come (0..1).
    pub fn gather(&mut self, hand: Vec3, school: School, k: f32, dt: f32) {
        let mut g = self.g();
        let (_, mote, glow, _, rune) = palette(school);
        let c = k.clamp(0.0, 1.0);
        match school {
            School::Fire => {
                // (a ball of fire at the hands, growing as it is gathered)
                for _ in 0..g.per(70.0 + 120.0 * c, dt) {
                    let life = 0.2 + 0.18 * g.f();
                    self.spawn(Mark::new(FLAME, hand + g.v(0.06 + 0.1 * c)).vel(Vec3::new(g.r(0.3), 0.4 + 0.6 * g.f(), g.r(0.3))).life(life).size(0.07 + 0.12 * c, 0.12 + 0.18 * c).alpha(0.9));
                }
            }
            School::Frost => {
                for _ in 0..g.per(40.0 + 40.0 * c, dt) {
                    let life = 0.3 + 0.2 * g.f();
                    self.spawn(Mark::new(SPARK, hand + g.v(0.12)).vel(g.v(0.4)).life(life).size(0.035, 0.02).col([0.75, 0.95, 1.0]));
                }
                for _ in 0..g.per(4.0, dt) {
                    self.spawn(Mark::new(PUFF, hand + g.v(0.15)).vel(g.v(0.3)).life(0.8).size(0.2, 0.6).col(MIST).alpha(0.3));
                }
            }
            School::Nature => {
                for _ in 0..g.per(10.0, dt) {
                    let a = g.f() * TAU;
                    let at = hand + Vec3::new(a.cos() * 0.5, g.r(0.3), a.sin() * 0.5);
                    let (rot, spin) = (g.f() * TAU, g.r(9.0));
                    self.spawn(Mark::new(LEAF, at).vel(Vec3::new(-a.sin() * 1.6, 0.3, a.cos() * 1.6)).life(0.6).size(0.05, 0.07).col([0.3 + 0.3 * g.f(), 0.62, 0.12]).rot(rot).spin(spin));
                }
            }
            _ => {}
        }
        // light drawn in from round about, faster as the cast fills
        for _ in 0..g.per(26.0 + 30.0 * c, dt) {
            let d = Vec3::new(g.r(1.0), g.r(0.7), g.r(1.0)).normalize_or(Vec3::Y);
            let far = 0.9 + 0.7 * g.f();
            let sp = 2.6 + 2.0 * c;
            self.spawn(Mark::new(MOTE, hand + d * far).vel(-d * sp).life(far / sp).size(0.03, 0.11).col(mote).alpha(0.9));
        }
        if matches!(school, School::Arcane | School::Shadow | School::Holy) {
            for _ in 0..g.per(5.0 + 5.0 * c, dt) {
                let a = g.f() * TAU;
                let at = hand + Vec3::new(a.cos() * 0.45, g.r(0.25), a.sin() * 0.45);
                self.spawn(Mark::new(RUNE, at).vel(Vec3::new(-a.sin(), 0.4, a.cos()) * 0.9).life(0.7).size(0.12, 0.18).col(rune).alpha(0.9));
            }
        }
        self.spawn(Mark::new(GLOW, hand).life(dt * 1.5 + 0.02).size(0.5 + 0.6 * c, 0.5 + 0.6 * c).col(glow).alpha(0.12 + 0.12 * c));
        self.put(g);
    }

    // ============================================================================================ particular spells

    /// Thunder Clap: the warrior strikes the ground, and lightning answers out of the sky round them; it crawls over
    /// all it struck, and runs out along the ground.
    pub fn thunder_clap(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let mut g = self.g();
        let n = 5 + (r / 2.0) as u32;
        for i in 0..n {
            let a = (i as f32 + g.f() * 0.6) / n as f32 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let b = at + d * r * (0.35 + 0.6 * g.f());
            let top = b + Vec3::new(g.r(r * 0.4), 12.0 + 5.0 * g.f(), g.r(r * 0.4));
            self.lightning(top, b, BOLT_BLUE, i as f32 * 0.035, true);
        }
        for (i, h) in hits.iter().take(6).enumerate() {
            let top = *h + Vec3::new(g.r(2.0), 13.0, g.r(2.0));
            self.lightning(top, *h + up(1.0), BOLT_BLUE, 0.05 + i as f32 * 0.03, false);
            let seed = g.u();
            self.stroke(Stroke::new(StrokeKind::Crawl { at: *h, r: 0.55, low: 0.2, high: 1.8, many: 5 }, BOLT_BLUE, seed).after(0.08).lasting(0.55));
        }
        let seed = g.u();
        self.stroke(Stroke::new(StrokeKind::Earth { at, far: r * 0.9, many: 9 }, BOLT_BLUE, seed).lasting(0.5));
        for _ in 0..g.n(40.0) {
            let v = g.dir() * (3.0 + 6.0 * g.f()) + up(2.0 + 6.0 * g.f());
            let life = 0.4 + 0.4 * g.f();
            self.spawn(Mark::new(SPARK, at + up(0.3)).vel(v).life(life).size(0.045, 0.012).col([0.75, 0.9, 1.0]).grav(-8.0).drag(0.6));
        }
        self.spawn(Mark::new(GLOW, at + up(1.0)).life(0.3).size(r * 0.6, r * 1.6).col([0.6, 0.8, 1.0]).alpha(0.55));
        self.put(g);
        self.dust_ring(at, r, 1.2);
        self.seal(Seal::new(School::Physical, r * 0.9, 0.1, 0.9).on_ground().colour(Vec3::new(0.9, 1.3, 2.4)).spin(1.4), Transform::from_translation(at));
        self.flash(at + up(3.0), LinearRgba::rgb(0.7, 0.9, 2.2), 900_000.0, 22.0, 0.45);
    }

    /// The Wild Storm: the wild's lightning strikes round the ranger, again and again, and a gale of leaves goes round.
    pub fn wild_storm(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        for i in 0..7 {
            let b = at + g.dir() * r * (0.4 + 0.6 * g.f());
            let top = b + Vec3::new(g.r(3.0), 13.0 + 4.0 * g.f(), g.r(3.0));
            self.lightning(top, b, BOLT_GREEN, i as f32 * 0.09 + g.f() * 0.05, true);
        }
        for _ in 0..g.n(80.0) {
            let a = g.f() * TAU;
            let rr = 0.8 + r * 0.8 * g.f();
            let at2 = at + Vec3::new(a.cos() * rr, 0.2 + g.f() * 1.5, a.sin() * rr);
            let petal = g.chance(0.25);
            let col = if petal { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.62, 0.12] };
            let v = Vec3::new(-a.sin(), 0.0, a.cos()) * (5.0 + 3.0 * g.f()) + up(1.0 + 2.0 * g.f());
            let life = 1.2 + g.f();
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            self.spawn(Mark::new(LEAF, at2).vel(v).life(life).size(0.08, 0.1).col(col).grav(-2.0).drag(0.9).rot(rot).spin(spin));
        }
        for _ in 0..g.n(40.0) {
            let a = g.f() * TAU;
            let rr = 1.0 + r * 0.7 * g.f();
            let at2 = at + Vec3::new(a.cos() * rr, 0.3 + 2.5 * g.f(), a.sin() * rr);
            let rot = 40.0 + 40.0 * g.f();
            self.spawn(Mark::new(STREAK, at2).vel(Vec3::new(-a.sin(), 0.1, a.cos()) * 9.0).life(0.35 + 0.25 * g.f()).size(0.025, 0.025).col([0.94, 1.0, 0.9]).alpha(0.5).rot(rot));
        }
        self.put(g);
        self.blast(at, r, School::Nature, 1.4);
        self.flash(at + up(3.0), LinearRgba::rgb(0.9, 2.2, 0.8), 700_000.0, 20.0, 0.6);
        self.shake(0.35);
    }

    /// Fire Blast: the fire bursts out of the ground under them, a pillar of it.
    pub fn fire_pillar(&mut self, at: Vec3, height: f32, r: f32) {
        let mut g = self.g();
        for _ in 0..g.n(60.0 + 30.0 * height) {
            let p = at + g.disc(r) + up(g.f() * 0.4);
            let v = up(height * (1.5 + 1.5 * g.f())) + g.v(0.8);
            let life = 0.35 + 0.35 * g.f();
            self.spawn(Mark::new(FLAME, p).vel(v).life(life).size(0.35 + 0.1 * r, 0.8 + 0.3 * r).drag(1.2));
        }
        for _ in 0..g.n(20.0) {
            let life = 0.7 + 0.6 * g.f();
            self.spawn(Mark::new(SPARK, at + up(0.4)).vel(g.dir() * 2.0 + up(5.0 + 8.0 * g.f())).life(life).size(0.04, 0.012).col([1.0, 0.6, 0.15]).grav(-8.0));
        }
        self.put(g);
    }

    /// Meteor: the circles it falls through, stacked in the sky above where it will strike, written while it comes.
    pub fn sky_circles(&mut self, at: Vec3, r: f32, write: f32, school: School) {
        self.sky_circles_styled(at, r, write, school, super::seal::style::SIGIL);
    }

    /// The circles in the sky, written as one of the other circles (a star's, the moon's, the wind's).
    pub fn sky_circles_styled(&mut self, at: Vec3, r: f32, write: f32, school: School, style: u8) {
        let k = (r / 9.0).max(0.45);
        let heights = [3.5, 7.5, 11.5, 16.0, 21.0, 27.0];
        let radii = [9.0, 4.8, 7.2, 3.8, 11.5, 3.0];
        let sides = [3.0, 4.0, 6.0, 5.0, 8.0, 3.0];
        for i in 0..6 {
            let tf = Transform::from_translation(at + up(heights[i] * k.sqrt() * 1.1)).looking_to(Vec3::NEG_Y, Vec3::Z);
            let s = Seal::new(school, radii[i] * k, write * (0.55 + 0.08 * i as f32), write + 0.55).style(style).sides(sides[i]).spin(if i % 2 == 0 { 0.8 } else { -0.8 }).strength(0.85).fade(0.4);
            self.seal(s, tf);
        }
    }

    /// Frost Nova's ring of ice, and the circle frozen into the ground; spikes of ice breaking up out of it all round,
    /// one ring of them after another.
    pub fn frost_nova(&mut self, at: Vec3, r: f32) {
        self.blast(at, r, School::Frost, 1.3);
        self.frost_burst(at + up(1.0), 0.3);
        self.ground_ring(at, 0.6, r, 0.35, [0.75, 0.95, 1.0], 0.9);
        for k in 0..3 {
            let rr = r * (0.35 + 0.28 * k as f32);
            self.after(k as f32 * 0.07, move |m| {
                let mut g = m.g();
                let n = g.n(8.0 + 6.0 * k as f32).max(4);
                for i in 0..n {
                    let a = (i as f32 + g.f() * 0.5) / n as f32 * TAU;
                    let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * rr;
                    for _ in 0..3 {
                        m.spawn(Mark::new(SHARD, p + g.v(0.15)).vel(up(5.0 + 4.0 * g.f()) + Vec3::new(a.cos(), 0.0, a.sin()) * 1.5).life(0.45).size(0.14, 0.07).col([0.75, 0.95, 1.0]).grav(-14.0));
                    }
                }
                m.put(g);
            });
        }
    }

    /// Blink: gone in a twist of runes, and there again.
    pub fn blink(&mut self, from: Vec3, to: Vec3) {
        let mut g = self.g();
        let d = (to - from).normalize_or(Vec3::Z);
        let len = from.distance(to);
        for _ in 0..g.n(30.0) {
            let k = g.f();
            let at = from.lerp(to, k) + up(0.4 + g.f() * 1.4) + g.v(0.3);
            let rot = 30.0 + 20.0 * g.f();
            self.spawn(Mark::new(STREAK, at).vel(d * 18.0).life(0.25 + 0.15 * g.f()).size(0.02, 0.02).col([0.8, 0.6, 1.0]).alpha(0.6).rot(rot));
        }
        for _ in 0..g.n(8.0 * len.min(14.0) / 7.0) {
            let at = from.lerp(to, g.f()) + up(1.0) + g.v(0.4);
            self.spawn(Mark::new(MOTE, at).vel(g.v(0.5)).life(0.6).size(0.14, 0.03).col([1.0, 0.75, 1.0]));
        }
        for (p, k) in [(from, 1.0), (to, 0.8)] {
            for _ in 0..g.n(5.0) {
                let life = 0.6 + 0.4 * g.f();
                self.spawn(Mark::new(PUFF, p + up(0.6 + g.f()) + g.v(0.3)).vel(g.v(0.8) + up(0.3)).life(life).size(0.4, 1.4).col([0.55, 0.35, 0.8]).alpha(0.35 * k).drag(1.2));
            }
        }
        self.put(g);
        self.arcane_burst(from + up(1.0), 0.2);
        self.arcane_burst(to + up(1.0), 0.1);
        self.seal(Seal::new(School::Arcane, 1.3, 0.08, 0.7).on_ground().spin(2.5), Transform::from_translation(from));
        self.seal(Seal::new(School::Arcane, 1.3, 0.08, 0.7).on_ground().spin(-2.5), Transform::from_translation(to));
    }

    /// Polymorph: a cloud of pink, runes about it.
    pub fn polymorph(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(10.0) {
            let life = 1.0 + 0.6 * g.f();
            self.spawn(Mark::new(PUFF, at + g.v(0.5) + up(0.4)).vel(g.v(1.2) + up(0.5)).life(life).size(0.6, 1.8).col([1.0, 0.62, 0.9]).alpha(0.45).drag(1.4));
        }
        for i in 0..g.n(12.0) {
            let a = i as f32 / 12.0 * TAU;
            let p = at + Vec3::new(a.cos() * 0.9, 0.3 + g.f() * 1.4, a.sin() * 0.9);
            self.spawn(Mark::new(RUNE, p).vel(Vec3::new(-a.sin(), 0.5, a.cos()) * 1.6).life(0.9).size(0.25, 0.1).col([1.0, 0.6, 0.95]));
        }
        self.put(g);
        self.arcane_burst(at + up(0.8), 0.3);
    }

    /// Evocation: the light of the air drawn into the caster, runes and motes from all round.
    pub fn evocation(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(90.0, dt) {
            let d = Vec3::new(g.r(1.0), g.r(0.5) + 0.2, g.r(1.0)).normalize_or(Vec3::X);
            let p = at + d * (3.0 + 3.0 * g.f());
            let c = if g.chance(0.5) { [1.0, 0.75, 1.0] } else { [0.6, 0.75, 1.0] };
            let tang = Vec3::new(-d.z, 0.0, d.x) * 1.5;
            self.spawn(Mark::new(MOTE, p).vel(tang).life(3.0).size(0.14, 0.05).col(c));
        }
        for _ in 0..g.per(10.0, dt) {
            let d = g.dir();
            let p = at + d * (3.0 + 2.0 * g.f()) + up(g.f() * 2.0);
            self.spawn(Mark::new(RUNE, p).vel(Vec3::new(-d.z, 0.3, d.x)).life(3.0).size(0.3, 0.15).col([0.85, 0.6, 1.0]));
        }
        self.put(g);
        self.attract = Some(Attract { at, pull: 26.0, swirl: 0.6, kill: 0.35, range: 9.0 });
    }

    /// Ice Barrier: rime closing round the caster.
    pub fn ice_barrier(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(40.0) {
            let a = i as f32 / 40.0 * TAU;
            let rr = 1.4;
            let p = at + Vec3::new(a.cos() * rr, 0.2 + g.f() * 1.8, a.sin() * rr);
            let v = Vec3::new(-a.sin(), 0.0, a.cos()) * 2.5 - Vec3::new(a.cos(), 0.0, a.sin()) * 0.6;
            self.spawn(Mark::new(MOTE, p).vel(v).life(0.9).size(0.15, 0.04).col([0.85, 0.97, 1.0]).drag(0.5));
        }
        for _ in 0..g.n(10.0) {
            let d = g.dir();
            let life = 1.2 + 0.5 * g.f();
            self.spawn(Mark::new(PUFF, at + d * 1.2 + up(0.3 + g.f())).vel(-d * 0.6 + up(0.3)).life(life).size(0.5, 1.6).col(MIST).alpha(0.4).drag(1.0));
        }
        for _ in 0..g.n(30.0) {
            let v = up(2.0 + 4.0 * g.f()) + g.dir() * 1.5;
            self.spawn(Mark::new(SPARK, at + g.disc(1.2) + up(0.2)).vel(v).life(0.6).size(0.05, 0.015).col([0.75, 0.95, 1.0]).grav(-6.0));
        }
        // (shards of ice going round at three heights, closing in)
        for h in [0.5f32, 1.2, 1.9] {
            for i in 0..g.n(10.0) {
                let a = i as f32 / 10.0 * TAU + h;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                self.spawn(Mark::new(SHARD, at + d * 1.4 + up(h)).vel(Vec3::new(-d.z, 0.0, d.x) * 3.5 - d * 0.7).life(0.8).size(0.08, 0.04).col([0.8, 0.96, 1.0]).drag(0.4));
            }
        }
        self.put(g);
        self.mark_land(at, 1.6, School::Frost, 0.0);
        self.flash(at + up(1.2), LinearRgba::rgb(0.6, 0.9, 2.0), 200_000.0, 8.0, 0.5);
    }

    /// Fire about a body: Enrage, Ember Wrath (bigger).
    pub fn fire_aura(&mut self, at: Vec3, big: f32) {
        let mut g = self.g();
        let ring = g.n(40.0 + 80.0 * big);
        for _ in 0..ring {
            let d = g.dir();
            let rr = 0.6 + (0.6 + 2.0 * big) * g.f();
            let life = 0.5 + 0.4 * g.f();
            self.spawn(Mark::new(FLAME, at + d * rr + up(0.1)).vel(d * 0.6 + up(2.0 + 3.0 * g.f() * (1.0 + big))).life(life).size(0.35 + 0.2 * big, 0.8 + 0.6 * big).drag(1.0));
        }
        for _ in 0..g.n(30.0 + 60.0 * big) {
            let life = 0.8 + 0.8 * g.f();
            self.spawn(Mark::new(SPARK, at + g.disc(1.0) + up(0.5)).vel(g.dir() * 2.0 + up(3.0 + 6.0 * g.f())).life(life).size(0.04, 0.012).col([1.0, 0.6, 0.15]).grav(-5.0).drag(0.6));
        }
        self.spawn(Mark::new(GLOW, at + up(1.0)).life(0.5).size(2.0 + 2.0 * big, 4.0 + 5.0 * big).col([1.0, 0.45, 0.1]).alpha(0.3));
        self.put(g);
        if big > 0.5 {
            self.fire_pillar(at, 3.0 + 3.0 * big, 0.8);
            self.blast(at, 2.0 + 3.0 * big, School::Fire, 1.0 + big * 0.5);
        }
        self.flash(at + up(1.5), LinearRgba::rgb(2.2, 0.9, 0.3), 300_000.0 * (1.0 + 2.0 * big), 10.0 + 10.0 * big, 0.6);
    }

    /// Light rising round a body: a shield, a blessing, a level gained.
    pub fn holy_column(&mut self, at: Vec3, r: f32, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(30.0 + 50.0 * big) {
            let rot = 20.0 + 14.0 * g.f();
            let life = 0.6 + 0.5 * g.f();
            self.spawn(Mark::new(STREAK, at + g.disc(r) + up(0.2)).vel(up(5.0 + 7.0 * g.f())).life(life).size(0.03, 0.02).col([1.0, 0.93, 0.7]).alpha(0.75).rot(rot));
        }
        for _ in 0..g.n(30.0 + 40.0 * big) {
            let life = 1.0 + 0.8 * g.f();
            self.spawn(Mark::new(MOTE, at + g.disc(r) + up(0.2 + g.f())).vel(up(1.0 + 2.5 * g.f()) + g.v(0.3)).life(life).size(0.15, 0.04).col([1.0, 0.92, 0.55]));
        }
        for _ in 0..g.n(6.0 + 8.0 * big) {
            let d = g.dir();
            self.spawn(Mark::new(RUNE, at + d * r * 0.8 + up(0.4 + g.f())).vel(Vec3::new(-d.z, 0.0, d.x) * 1.2 + up(1.4)).life(1.1).size(0.28, 0.14).col([1.0, 0.85, 0.45]));
        }
        self.spawn(Mark::new(GLOW, at + up(1.2)).life(0.6).size(r * 1.2, r * 2.4).col([1.0, 0.85, 0.5]).alpha(0.3));
        self.put(g);
        self.flash(at + up(2.0), LinearRgba::rgb(2.2, 1.8, 0.9), 300_000.0 * (1.0 + big), 10.0 + 8.0 * big, 0.7);
    }

    /// Green life rising round a body: healing, a beast called up.
    pub fn growth(&mut self, at: Vec3, r: f32, big: f32) {
        self.blast(at, r, School::Nature, 0.6 + big);
        let mut g = self.g();
        for _ in 0..g.n(20.0 + 30.0 * big) {
            let a = g.f() * TAU;
            let rr = r * (0.4 + 0.6 * g.f());
            let p = at + Vec3::new(a.cos() * rr, 0.1, a.sin() * rr);
            let rot = 18.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin() * 1.2, 3.0 + 3.0 * g.f(), a.cos() * 1.2)).life(0.7 + 0.4 * g.f()).size(0.02, 0.02).col([0.7, 1.0, 0.5]).alpha(0.7).rot(rot));
        }
        self.put(g);
    }

    /// Arrows out of the sky over a circle (Thorn Volley): each a falling line, and a burst of leaves and dust where
    /// it lands.
    pub fn volley(&mut self, c: Vec3, r: f32) {
        let mut g = self.g();
        for _ in 0..g.n(14.0) {
            let p = c + g.disc(r);
            let fall = 0.18 + 0.12 * g.f();
            let v = Vec3::new(g.r(2.0), -36.0, g.r(2.0));
            self.spawn(Mark::new(STREAK, p - v * fall).vel(v).life(fall).size(0.02, 0.02).col([0.85, 1.0, 0.7]).alpha(0.9).rot(60.0));
            for _ in 0..3 {
                let (rot, spin) = (g.f() * TAU, g.r(9.0));
                self.spawn(Mark::new(LEAF, p + up(0.2)).vel(g.v(1.3) + up(1.5)).life(0.9).size(0.06, 0.09).col([0.3 + 0.3 * g.f(), 0.62, 0.12]).grav(-4.0).drag(0.6).rot(rot).spin(spin));
            }
            if g.chance(0.5) {
                self.spawn(Mark::new(PUFF, p + up(0.2)).vel(up(0.5)).life(0.8).size(0.3, 1.0).col(DUST).alpha(0.3));
            }
        }
        self.put(g);
    }

    /// Entangling Roots: lines of growth winding up round them, leaves, the circle in the ground.
    pub fn roots(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(30.0) {
            let a = i as f32 / 30.0 * TAU * 2.0;
            let p = at + Vec3::new(a.cos() * 0.7, 0.05, a.sin() * 0.7);
            let rot = 16.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin() * 1.5, 2.0 + g.f(), a.cos() * 1.5)).life(0.6).size(0.03, 0.03).col([0.5, 0.85, 0.3]).alpha(0.8).rot(rot));
        }
        self.put(g);
        self.nature_burst(at + up(0.5), 0.2);
    }

    /// Whirlwind: the blade goes all the way round, a ring of lines going round, and dust.
    pub fn whirlwind(&mut self, at: Vec3, r: f32) {
        let f = self.g.dir();
        self.slash(at + up(1.0), f, (r * 0.55).min(2.6), 0.12, std::f32::consts::PI, 0.55, STEEL, 0.2);
        let mut g = self.g();
        for i in 0..g.n(40.0) {
            let a = i as f32 / 40.0 * TAU + g.r(0.1);
            let rr = 1.2 + (r - 1.2) * 0.4 * g.f();
            let p = at + Vec3::new(a.cos() * rr, 0.8 + g.r(0.4), a.sin() * rr);
            let tang = Vec3::new(-a.sin(), 0.0, a.cos());
            let rot = 24.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(tang * 9.0).life(0.22).size(0.035, 0.03).col([1.0, 1.0, 0.95]).alpha(0.75).rot(rot));
        }
        self.put(g);
        self.dust_ring(at, r * 0.7, 0.6);
    }

    /// Heroic Strike, Execute: a blow, the line of the stroke drawn long, and for Execute, fire.
    pub fn heavy_blow(&mut self, at: Vec3, crit: bool, fire: bool) {
        let big = if crit { 0.8 } else { 0.4 };
        self.blow(at, big);
        let mut g = self.g();
        let side = Vec3::new(g.r(1.0), -0.7, g.r(1.0)).normalize_or(Vec3::NEG_Y);
        for k in 0..4 {
            let off = side.cross(Vec3::Y).normalize_or(Vec3::X) * (k as f32 * 0.07 - 0.1);
            self.spawn(Mark::new(STREAK, at + off).vel(side * 0.6).life(0.22).size(0.045, 0.04).col([1.0, 1.0, 0.95]).alpha(0.9).rot(44.0));
        }
        self.put(g);
        if fire {
            self.fire_burst(at, 0.35);
        }
    }

    /// Mortal Strike: two great strokes crossing, and blood.
    pub fn mortal_strike(&mut self, from: Vec3, dir: Vec3, at: Vec3, crit: bool) {
        self.slash(from, dir, 2.1, 0.9, 1.2, 0.75, STEEL, 0.1);
        self.slash(from + up(0.1), dir, 2.0, -0.9, 1.2, 0.7, BLOOD * 1.3, 0.13);
        self.heavy_blow(at, crit, false);
        let mut g = self.g();
        for _ in 0..g.n(30.0) {
            let life = 0.5 + 0.4 * g.f();
            self.spawn(Mark::new(SPARK, at).vel(g.dir() * (2.0 + 3.0 * g.f()) + up(1.0 + 3.0 * g.f())).life(life).size(0.05, 0.02).col([0.7, 0.05, 0.05]).grav(-9.0));
        }
        // (the wound: a red cross left a moment on the foe, and its blood on the ground)
        let side = Vec3::Y.cross(dir.with_y(0.0).normalize_or(Vec3::Z)).normalize_or(Vec3::X);
        for s in [-1.0f32, 1.0] {
            let d = (side * s + Vec3::Y).normalize();
            self.spawn(Mark::new(STREAK, at + up(1.0) + dir.with_y(0.0).normalize_or(Vec3::Z) * -0.3).vel(d * 0.02).life(0.8).size(0.1, 0.08).col([1.0, 0.12, 0.1]).alpha(0.95).rot(14.0));
        }
        self.put(g);
        self.ground_ring(at - up(1.0), 0.3, 3.0, 0.5, super::sigs::CRIMSON, 0.8);
        self.stain(at - up(1.0), 1.2, 4.0, super::sigs::BLOOD, 0.7);
    }

    /// Bloodthirst: a burning stroke, and the life of it drawn back into the warrior.
    pub fn bloodthirst(&mut self, from: Vec3, dir: Vec3, at: Vec3, back_to: Vec3, crit: bool) {
        self.slash(from, dir, 1.9, 0.6, 1.1, 0.6, EMBER, 0.1);
        self.blow(at, if crit { 0.7 } else { 0.4 });
        let mut g = self.g();
        for _ in 0..g.n(26.0) {
            let p = at + g.v(0.4);
            let d = back_to - p;
            let t = 0.35 + 0.25 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(d / t).life(t).size(0.16, 0.06).col([1.0, 0.3, 0.2]));
        }
        self.spawn(Mark::new(GLOW, back_to).life(0.5).size(1.4, 2.2).col([1.0, 0.25, 0.15]).alpha(0.3));
        self.put(g);
        self.after(0.4, move |m| m.ground_ring(back_to - up(1.1), 1.8, 0.4, 0.5, [1.0, 0.25, 0.15], 0.7));
    }

    /// Shield Slam: a circle of light like a shield where it strikes, and the ground jarred.
    pub fn shield_slam(&mut self, at: Vec3, dir: Vec3) {
        let tf = Transform::from_translation(at - dir * 0.6).looking_to(dir, Vec3::Y);
        self.seal(Seal::new(School::Holy, 1.2, 0.06, 0.55).style(super::seal::style::STAR).sides(6.0).spin(3.0).strength(1.3).fade(0.35), tf);
        let mut g = self.g();
        self.star_rays(&mut g, at, 8, 8.0, super::sigs::GOLD, 0.05, 0.22);
        self.put(g);
        self.blow(at, 0.8);
        self.holy_burst(at, 0.3);
        self.dust_ring(at - up(1.0), 2.5, 0.8);
    }

    /// Cone of Cold: a fan of frost before the mage, the ground rimed along it.
    pub fn cone_of_cold(&mut self, c: Vec3, facing: Vec3, r: f32) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let base = f.z.atan2(f.x);
        let mut g = self.g();
        for _ in 0..g.n(70.0) {
            let a = base + g.r(0.75);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 0.6 + 0.4 * g.f();
            self.spawn(Mark::new(PUFF, c + d * (0.8 + g.f() * 1.5) + up(0.6 + g.f() * 0.6)).vel(d * (r * 1.4) + up(0.2)).life(life).size(0.4, 1.7).col(MIST).alpha(0.4).drag(1.6));
        }
        for _ in 0..g.n(60.0) {
            let a = base + g.r(0.7);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 0.5 + 0.4 * g.f();
            self.spawn(Mark::new(SPARK, c + d + up(1.0)).vel(d * (8.0 + 8.0 * g.f()) + up(g.r(1.5))).life(life).size(0.06, 0.02).col([0.8, 0.95, 1.0]).grav(-6.0).drag(1.0));
        }
        for _ in 0..g.n(30.0) {
            let a = base + g.r(0.7);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let rot = 18.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, c + d + up(0.15)).vel(d * (9.0 + 4.0 * g.f())).life(0.7).size(0.016, 0.014).col([0.35, 0.78, 1.0]).alpha(0.85).rot(rot));
        }
        // (icicles driven out along it, low)
        for _ in 0..g.n(40.0) {
            let a = base + g.r(0.65);
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(SHARD, c + d * 0.8 + up(0.5 + g.f() * 0.8)).vel(d * (12.0 + 8.0 * g.f()) - up(1.0)).life(0.5).size(0.08, 0.04).col([0.8, 0.95, 1.0]).drag(1.2));
        }
        self.put(g);
        for k in [0.35f32, 0.65, 0.9] {
            self.mark_land(c + f * r * k, r * 0.18 + k * 1.5, School::Frost, 0.0);
        }
        self.flash(c + f * 3.0 + up(1.0), LinearRgba::rgb(0.6, 0.9, 2.0), 300_000.0, 12.0, 0.5);
    }

    /// Arcane Explosion: a wave of pure magic round the mage: its circle, runes thrown out, a ring of light.
    pub fn arcane_explosion(&mut self, c: Vec3, r: f32) {
        self.seal(Seal::new(School::Arcane, r, 0.08, 0.8).on_ground().spin(2.4).strength(1.2), Transform::from_translation(c));
        let mut g = self.g();
        let ring = g.n(48.0).max(24);
        for i in 0..ring {
            let a = i as f32 / ring as f32 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let rot = 14.0 + 8.0 * g.f();
            self.spawn(Mark::new(STREAK, c + d * 0.6 + up(0.8)).vel(d * r * 2.6).life(0.35).size(0.03, 0.025).col([0.8, 0.6, 1.0]).alpha(0.9).rot(rot));
            if i % 3 == 0 {
                self.spawn(Mark::new(RUNE, c + d * 0.8 + up(1.0)).vel(d * r * 1.4 + up(0.6)).life(0.6).size(0.3, 0.12).col([0.85, 0.6, 1.0]).drag(1.5));
            }
        }
        self.put(g);
        self.arcane_burst(c + up(1.0), 0.6);
        self.ground_ring(c, 0.6, r, 0.4, [0.85, 0.55, 1.0], 0.55);
        self.flash(c + up(1.5), LinearRgba::rgb(1.4, 0.6, 2.2), 400_000.0, 14.0, 0.45);
    }

    /// Piercing Shot: a line of light the length of the shot, and everything along it struck.
    pub fn piercing_shot(&mut self, from: Vec3, to: Vec3) {
        let d = (to - from).normalize_or(Vec3::Z);
        let len = from.distance(to);
        let mut g = self.g();
        for i in 0..g.n(60.0) {
            let k = i as f32 / 60.0;
            let p = from + (to - from) * k + g.v(0.08);
            let rot = 30.0 + 20.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(d * 30.0).life(0.25 + 0.2 * g.f()).size(0.03, 0.02).col([1.0, 0.95, 0.8]).alpha(0.9).rot(rot));
            if i % 4 == 0 {
                self.spawn(Mark::new(SPARK, p).vel(g.v(3.0)).life(0.4).size(0.04, 0.012).col([1.0, 0.9, 0.6]).grav(-6.0));
            }
        }
        self.put(g);
        self.line(vec![from, from + d * len * 0.5, to], Vec3::new(2.6, 2.3, 1.7), 0.12, 0.3);
        self.release(from, d, School::Physical);
        self.blow(to, 0.3);
    }

    /// Bestial Wrath: the ranger's roar, a ring of wind and green light going out.
    pub fn bestial_roar(&mut self, c: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(40.0) {
            let a = i as f32 / 40.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let rot = 26.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, c + d * 0.8 + up(1.0 + g.r(0.4))).vel(d * 14.0).life(0.35).size(0.03, 0.03).col([0.75, 1.0, 0.55]).alpha(0.75).rot(rot));
        }
        self.put(g);
        self.growth(c, 2.5, 0.8);
        self.dust_ring(c, 4.0, 1.0);
        self.flash(c + up(1.5), LinearRgba::rgb(0.9, 2.2, 0.6), 400_000.0, 14.0, 0.5);
    }

    /// A trap thrown in an arc: a canister of embers the size of a fist, glowing and spitting sparks as it turns over,
    /// landing where it is to burst (it lies there a breath, blinking, before it goes off).
    pub fn trap_throw(&mut self, from: Vec3, to: Vec3, r: f32) {
        // (it is in the air for `t`, thrown up so that it falls onto the spot: drawn by marks that fall as it does)
        let t = 0.42;
        let grav = -15.0;
        let at = to + up(0.2);
        let v = (at - from) / t - up(0.5 * grav * t);
        let ember = [1.0, 0.52, 0.16];
        self.spawn(Mark::new(MOTE, from).vel(v).grav(grav).life(t).size(0.26, 0.26).col([1.0, 0.75, 0.4]).spin(14.0));
        self.spawn(Mark::new(GLOW, from).vel(v).grav(grav).life(t).size(0.8, 0.9).col([1.0, 0.45, 0.1]).alpha(0.45));
        self.spawn(Mark::new(FLAME, from).vel(v).grav(grav).life(t).size(0.22, 0.26).col([1.0, 0.7, 0.55]).alpha(0.9));
        // (sparks spat off it as it goes, left hanging along its way)
        for i in 1..8 {
            let k = i as f32 / 8.0 * t;
            let p = from + v * k + up(0.5 * grav * k * k);
            self.after(k, move |m| {
                let mut g = m.g();
                for _ in 0..g.n(4.0) {
                    m.spawn(Mark::new(SPARK, p).vel(g.v(1.6) + up(0.6)).life(0.35 + 0.25 * g.f()).size(0.06, 0.02).col(ember).grav(-6.0).drag(1.0));
                }
                m.put(g);
                m.spawn(Mark::new(PUFF, p).vel(up(0.4)).life(0.6).size(0.12, 0.4).col([0.16, 0.12, 0.1]).alpha(0.3));
            });
        }
        // (and where it lands: a bounce of light, a ring, and the canister lying there blinking until it bursts)
        self.after(t, move |m| {
            m.spawn(Mark::new(MOTE, at).life(0.16).size(0.32, 0.22).col([1.0, 0.8, 0.45]));
            m.glow(at, 0.6, 1.4, 0.18, [1.0, 0.5, 0.12], 0.5);
            m.ground_ring(to, 0.2, 1.4, 0.3, [1.0, 0.55, 0.15], 0.8);
        });
        self.seal(Seal::new(School::Fire, r, 0.45, 0.85).on_ground().sides(6.0).spin(1.5), Transform::from_translation(to));
    }

    /// Charge's arrival: a blow and dust, a ring through the ground, and stars round their head.
    pub fn charge_hit(&mut self, at: Vec3) {
        self.blow(at + up(1.0), 0.6);
        self.dust_ring(at, 2.0, 0.6);
        self.ground_ring(at, 0.4, 3.0, 0.45, [1.0, 0.92, 0.75], 0.7);
        let g = self.g();
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            let p = at + Vec3::new(a.cos() * 0.5, 2.1, a.sin() * 0.5);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.0, a.cos()) * 2.0).life(1.2).size(0.18, 0.12).col([1.0, 0.95, 0.6]));
        }
        self.put(g);
    }

    /// Heroic Leap's landing: the ground thrown up and split, stones flung, a ring through the grass, a ring of fire.
    pub fn leap_land(&mut self, at: Vec3, r: f32) {
        self.dust_ring(at, r, 1.5);
        let mut g = self.g();
        self.cracks(&mut g, at, 6, r * 0.7, [1.0, 0.55, 0.2], 0.14, 1.4);
        self.debris(&mut g, at, 22.0, 5.0, super::sigs::EARTH, 0.11);
        self.ground_ring(at, 0.5, r * 1.1, 0.5, [1.0, 0.75, 0.45], 0.8);
        let ring = g.n(14.0 * r).max(10);
        for i in 0..ring {
            let a = i as f32 / ring as f32 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 0.4 + 0.2 * g.f();
            self.spawn(Mark::new(FLAME, at + d * 0.5 + up(0.2)).vel(d * r * 2.2 + up(1.0)).life(life).size(0.45, 0.9).drag(1.8));
        }
        for _ in 0..g.n(24.0) {
            let life = 0.9 + 0.5 * g.f();
            self.spawn(Mark::new(SPARK, at + up(0.3)).vel(g.dir() * (3.0 + 5.0 * g.f()) + up(5.0 + 6.0 * g.f())).life(life).size(0.08, 0.03).col([0.7, 0.6, 0.5]).grav(-14.0).drag(0.3));
        }
        self.put(g);
        self.flash(at + up(1.0), LinearRgba::rgb(2.2, 1.0, 0.4), 500_000.0, 14.0, 0.45);
        self.shake(0.45);
    }

    // ============================================================================================ in flight

    /// A bolt in flight, each frame: `p` where it is, `v` how it goes, `age` how long it has flown.
    #[allow(clippy::too_many_arguments)]
    pub fn flight(&mut self, p: Vec3, v: Vec3, age: f32, dt: f32, school: School, style: ProjStyle, big: f32) {
        let mut g = self.g();
        let grow = (0.25 + age * 3.0).min(1.0);
        match (style, school) {
            (ProjStyle::Arrow, _) => {
                for _ in 0..g.per(60.0, dt) {
                    let rot = 18.0 + 8.0 * g.f();
                    self.spawn(Mark::new(STREAK, p).vel(v * 0.9).life(0.12).size(0.008, 0.006).col([1.0, 1.0, 0.95]).alpha(0.35).rot(rot));
                }
                if school == School::Nature {
                    for _ in 0..g.per(50.0, dt) {
                        let life = 0.4 + 0.3 * g.f();
                        self.spawn(Mark::new(MOTE, p + g.v(0.06)).vel(g.v(0.4)).life(life).size(0.09, 0.02).col([0.75, 1.0, 0.4]));
                    }
                    if g.chance(6.0 * dt) {
                        let (rot, spin) = (g.f() * TAU, g.r(9.0));
                        self.spawn(Mark::new(LEAF, p).vel(g.v(1.0)).life(0.9).size(0.05, 0.06).col([0.3 + 0.3 * g.f(), 0.62, 0.12]).grav(-2.0).rot(rot).spin(spin));
                    }
                    self.spawn(Mark::new(GLOW, p).life(0.06).size(0.5, 0.5).col([0.5, 1.0, 0.3]).alpha(0.18));
                } else if school != School::Physical {
                    let (_, mote, glow, _, _) = palette(school);
                    for _ in 0..g.per(40.0, dt) {
                        self.spawn(Mark::new(MOTE, p + g.v(0.05)).vel(g.v(0.3)).life(0.4).size(0.09, 0.02).col(mote));
                    }
                    self.spawn(Mark::new(GLOW, p).life(0.06).size(0.5, 0.5).col(glow).alpha(0.18));
                }
            }
            (_, School::Fire) => {
                // Small Magic's fire bolt, as it flies
                let b = big;
                for _ in 0..g.per(130.0 + 150.0 * b, dt) {
                    let spread = 0.1 + 0.2 * b;
                    let at = p + g.v(spread);
                    let vel = Vec3::new(v.x * 0.12 + g.r(0.6), v.y * 0.12 + 0.8, v.z * 0.12 + g.r(0.6));
                    let life = 0.22 + 0.25 * g.f();
                    let rot = g.f() * TAU;
                    self.spawn(Mark::new(FLAME, at).vel(vel).life(life).size((0.13 + 0.2 * b) * grow, (0.24 + 0.34 * b) * grow).rot(rot));
                }
                self.spawn(Mark::new(SPARK, p).vel(v).life(0.05).size((0.12 + 0.14 * b) * (0.2 + age * 3.0).min(1.0), 0.1 + 0.1 * b).col([1.0, 0.72, 0.3]).alpha(0.9));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(0.6 + 0.6 * b, 0.6 + 0.6 * b).col([1.0, 0.5, 0.12]).alpha(0.16));
                // (its heart: a ball of white-gold fire, and a hot glow round it)
                self.spawn(Mark::new(MOTE, p).life(0.05).size((0.45 + 0.4 * b) * grow, 0.3).col([1.0, 0.85, 0.5]));
                self.spawn(Mark::new(GLOW, p).life(0.06).size(1.0 + 0.8 * b, 1.0 + 0.8 * b).col([1.0, 0.7, 0.35]).alpha(0.5));
                for _ in 0..g.per(60.0, dt) {
                    let life = 0.18 + 0.12 * g.f();
                    let rot = g.f() * TAU;
                    self.spawn(Mark::new(FLAME, p + g.v(0.15)).vel(v * 0.05 + g.v(0.4)).life(life).size(0.4 + 0.3 * b, 0.55 + 0.4 * b).rot(rot));
                }
                if g.chance((20.0 + 30.0 * b) * dt) {
                    let life = 0.5 + 0.5 * g.f();
                    self.spawn(Mark::new(SPARK, p).vel(g.v(3.0)).life(life).size(0.035, 0.01).col([1.0, 0.6, 0.15]).grav(-4.0).drag(1.0));
                }
                // (a little smoke for a bolt, a column of it for a falling star)
                let smoky = ((b - 0.92) * 12.0).clamp(0.0, 1.0);
                for _ in 0..g.per(6.0 + 40.0 * smoky, dt) {
                    self.spawn(Mark::new(PUFF, p).vel(up(0.6)).life(0.7 + 1.3 * smoky).size(0.2 + 0.5 * smoky, 0.7 + 2.4 * smoky).col([0.18, 0.16, 0.17]).alpha(0.16 + 0.3 * smoky).wind(0.6));
                }
            }
            (_, School::Frost) => {
                for _ in 0..g.per(120.0, dt) {
                    let vel = v * 0.08 + g.v(0.6);
                    let life = 0.35 + 0.35 * g.f();
                    let pick = g.f();
                    if pick < 0.36 {
                        let c = if g.chance(0.5) { [0.3, 0.72, 1.0] } else { [0.75, 0.95, 1.0] };
                        self.spawn(Mark::new(SPARK, p).vel(vel).life(life).size(0.03, 0.06).col(c));
                    } else if pick < 0.6 {
                        self.spawn(Mark::new(MOTE, p).vel(vel * 0.95).life(life).size(0.05, 0.11).col([0.85, 0.97, 1.0]).drag(0.1));
                    } else if pick < 0.8 {
                        self.spawn(Mark::new(GLOW, p).vel(vel).life(life).size(0.12, 0.75).col([0.25, 0.65, 1.0]).alpha(0.2));
                    } else {
                        self.spawn(Mark::new(PUFF, p).vel(vel).life(life.min(0.9)).size(0.07, 0.8).col([0.42, 0.66, 1.0]).alpha(0.3).drag(0.2));
                    }
                }
                if g.chance(15.0 * dt) {
                    self.spawn(Mark::new(SPARK, p).vel(g.v(1.0)).life(0.6).size(0.04, 0.015).col([0.85, 0.97, 1.0]).grav(-6.0));
                }
                self.spawn(Mark::new(SPARK, p).vel(v).life(0.05).size((0.25 + 0.25 * big) * grow, 0.2).col([0.75, 0.95, 1.0]).alpha(0.95));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.2 + 0.8 * big, 1.2 + 0.8 * big).col([0.35, 0.75, 1.0]).alpha(0.4));
                // (a shard of ice turning at its heart)
                let rot = age * 9.0;
                self.spawn(Mark::new(MOTE, p).life(0.05).size((0.55 + 0.35 * big) * grow, 0.4).col([0.8, 0.95, 1.0]).rot(rot));
            }
            (_, school) => {
                let (spark, mote, glow, streak, rune) = palette(school);
                let missile = style == ProjStyle::Missile;
                for _ in 0..g.per(if missile { 80.0 } else { 100.0 }, dt) {
                    let pick = g.f();
                    let life = 0.35 + 0.3 * g.f();
                    if pick < 0.5 {
                        self.spawn(Mark::new(MOTE, p + g.v(0.05)).vel(g.v(0.5)).life(life).size(0.08, 0.02).col(mote));
                    } else if pick < 0.8 {
                        let rot = 14.0 + 6.0 * g.f();
                        self.spawn(Mark::new(STREAK, p).vel(v * 0.3).life(0.2).size(0.01, 0.01).col(streak).alpha(0.6).rot(rot));
                    } else {
                        self.spawn(Mark::new(SPARK, p).vel(g.v(1.5)).life(life).size(0.03, 0.01).col(spark).drag(1.0));
                    }
                }
                if g.chance(8.0 * dt) && matches!(school, School::Arcane | School::Shadow | School::Holy) {
                    self.spawn(Mark::new(RUNE, p).vel(g.v(0.4) + up(0.4)).life(0.5).size(0.12, 0.05).col(rune));
                }
                if school == School::Shadow && g.chance(10.0 * dt) {
                    self.spawn(Mark::new(PUFF, p).vel(up(0.3)).life(0.9).size(0.2, 0.8).col([0.06, 0.03, 0.09]).alpha(0.4));
                }
                if school == School::Physical && g.chance(10.0 * dt) {
                    self.spawn(Mark::new(PUFF, p).vel(up(0.3)).life(0.7).size(0.2, 0.7).col(DUST).alpha(0.3));
                }
                let head = if missile { 0.45 } else { 0.55 + 0.25 * big };
                self.spawn(Mark::new(MOTE, p).life(0.05).size(head * grow, head * 0.8).col(mote).rot(age * 6.0));
                self.spawn(Mark::new(GLOW, p).life(0.07).size(1.2 + 0.6 * big, 1.2 + 0.6 * big).col(glow).alpha(0.4));
            }
        }
        self.put(g);
    }
}

// ================================================================================================ the systems

/// A bolt in flight, drawn by the marks it leaves and the line of light it draws behind it (the arrow alone is
/// also a thing).
#[derive(Component)]
pub struct Trail {
    pub school: School,
    pub style: ProjStyle,
    pub big: f32,
    pub age: f32,
    /// the ability it is of, if it has a look of its own (see `sigs`)
    pub look: Option<crate::data::abilities::Ab>,
    /// a staff's or a wand's little bolt between spells: it flies and lands in a small way of its own
    pub small: bool,
    last: Option<Vec3>,
    /// where it has been lately (and when)
    hist: Vec<(Vec3, f32)>,
}

impl Trail {
    pub fn new(school: School, style: ProjStyle, big: f32) -> Self {
        Self { school, style, big, age: 0.0, look: None, small: false, last: None, hist: Vec::new() }
    }
    /// A staff's or a wand's little bolt between spells.
    pub fn staff(school: School) -> Self {
        Self { small: true, ..Self::new(school, ProjStyle::Missile, 0.0) }
    }
    /// A bolt of an ability that flies and lands in a way of its own.
    pub fn of(ab: crate::data::abilities::Ab, school: School, style: ProjStyle, big: f32) -> Self {
        Self { look: Some(ab), ..Self::new(school, style, big) }
    }
}

/// Where a staff's little bolt is drawn, off the straight way it flies: the necromancer's wavers from side to side and
/// up and down (the mage's flies straight).
pub fn staff_wobble(school: School, age: f32, v: Vec3) -> Vec3 {
    if school != School::Shadow {
        return Vec3::ZERO;
    }
    let d = v.normalize_or(Vec3::Z);
    let side = Vec3::Y.cross(d).normalize_or(Vec3::X);
    let upv = d.cross(side).normalize_or(Vec3::Y);
    // (it grows into its waver over the first tenth of a second, so it still leaves the hand)
    let k = (age * 10.0).min(1.0);
    (side * (age * 19.0).sin() * 0.24 + upv * (age * 13.0).cos() * 0.1) * k
}

/// The colour and width of the line a bolt draws, and how long it stays (seconds).
fn tracer(school: School, style: ProjStyle, big: f32) -> (Vec3, f32, f32) {
    let c = super::seal::col(school);
    match (style, school) {
        (ProjStyle::Arrow, School::Physical) => (Vec3::new(2.1, 1.9, 1.45) * (1.0 + big * 0.4), 0.045 + 0.06 * big, 0.09 + 0.07 * big),
        (ProjStyle::Arrow, _) => (c * 1.2, 0.04 + 0.05 * big, 0.1 + 0.06 * big),
        (_, School::Fire) => (Vec3::new(2.4, 0.9, 0.22), 0.14 + 0.14 * big, 0.16),
        _ => (c * 1.5, 0.13 + 0.1 * big, 0.18),
    }
}

pub fn fly_trails(time: Res<Time>, mut q: Query<(&Transform, &mut Trail)>, mut fx: ResMut<MagicFx>, cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>) {
    fx.tracers.clear();
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    // (the lines that stay a while, fading)
    let mut lines = std::mem::take(&mut fx.lines);
    lines.retain_mut(|l| {
        l.3 -= dt;
        l.3 > 0.0
    });
    for (pts, col, wide, left, all) in &lines {
        let k = (left / all).clamp(0.0, 1.0);
        fx.tracers.push((pts.clone(), *col * k.sqrt(), *wide * (0.4 + 0.6 * k)));
    }
    fx.lines = lines;
    let now = time.elapsed_secs();
    let eye = cam.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    for (tf, mut t) in &mut q {
        let v = t.last.map(|l| (tf.translation - l) / dt).unwrap_or(Vec3::ZERO);
        t.last = Some(tf.translation);
        t.age += dt;
        let p = tf.translation + if t.small { staff_wobble(t.school, t.age, v) } else { Vec3::ZERO };
        let (col, wide, keep) = if t.small {
            (Vec3::from(palette(t.school).2) * 1.8, 0.07, 0.13)
        } else {
            t.look.and_then(|ab| super::sigs::tracer(ab, t.big)).unwrap_or_else(|| tracer(t.school, t.style, t.big))
        };
        t.hist.push((p, now));
        t.hist.retain(|(_, at)| now - *at <= keep);
        if p.distance(eye) > 110.0 {
            continue;
        }
        if t.hist.len() >= 2 {
            let pts: Vec<Vec3> = t.hist.iter().map(|(q, _)| *q).collect();
            fx.tracers.push((pts, col, wide));
        }
        if t.small {
            fx.staff_flight(p, v, dt, t.school);
        } else if !t.look.is_some_and(|ab| fx.bolt_flight(ab, p, v, t.age, dt, t.big)) {
            fx.flight(p, v, t.age, dt, t.school, t.style, t.big);
        }
    }
}

/// What a creature of the elements is made of, drawn each frame by the magic in the air round its heart (a
/// Glutling is fire, an ice wraith mist and rime).
#[derive(Component)]
pub struct Aura {
    pub school: School,
    pub size: f32,
    /// how far above the entity (at the scale of its figure) the magic gathers: about the middle of a figure stood on
    /// the ground (1.5), or at the entity itself (0, a weapon's blade)
    pub lift: f32,
}

pub fn auras(time: Res<Time>, q: Query<(&GlobalTransform, &Aura)>, mut fx: ResMut<MagicFx>, cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>) {
    let dt = time.delta_secs();
    let eye = cam.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let mut g = fx.g();
    for (gt, a) in &q {
        let (sc, _, at) = gt.to_scale_rotation_translation();
        if at.distance(eye) > 70.0 {
            continue;
        }
        let k = sc.x * a.size;
        let c = at + up(a.lift * sc.y);
        match a.school {
            School::Fire => {
                // a body of flame round its heart, rising off it, embers and a glow
                for _ in 0..g.per(110.0 * k, dt) {
                    let p = c + Vec3::new(g.r(0.32), g.r(0.45) - 0.1, g.r(0.32)) * k;
                    let life = 0.35 + 0.3 * g.f();
                    fx.spawn(Mark::new(FLAME, p).vel(Vec3::new(g.r(0.3), 1.2 + 1.2 * g.f(), g.r(0.3)) * k).life(life).size(0.2 * k, 0.42 * k).alpha(0.9));
                }
                if g.chance(8.0 * dt) {
                    let life = 0.8 + 0.6 * g.f();
                    fx.spawn(Mark::new(SPARK, c).vel(g.v(1.5) + up(2.5)).life(life).size(0.035, 0.01).col([1.0, 0.6, 0.15]).grav(-3.0));
                }
                fx.spawn(Mark::new(GLOW, c).life(0.07).size(1.5 * k, 1.5 * k).col([1.0, 0.5, 0.12]).alpha(0.2));
            }
            School::Arcane | School::Holy | School::Nature => {
                // motes of light rising off it, in the magic's colour, and a faint glow
                let col = match a.school {
                    School::Arcane => [0.78, 0.55, 1.0],
                    School::Holy => [1.0, 0.88, 0.5],
                    _ => [0.6, 1.0, 0.45],
                };
                for _ in 0..g.per(22.0 * k, dt) {
                    let life = 0.6 + 0.5 * g.f();
                    fx.spawn(Mark::new(MOTE, c + g.v(0.35) * k).vel(g.v(0.25) + up(0.5)).life(life).size(0.07, 0.02).col(col));
                }
                if g.chance(3.0 * dt) {
                    fx.spawn(Mark::new(SPARK, c).vel(g.v(0.8) + up(0.8)).life(0.6).size(0.03, 0.01).col(col));
                }
                fx.spawn(Mark::new(GLOW, c).life(0.07).size(0.8 * k, 0.8 * k).col(col).alpha(0.12));
            }
            School::Shadow => {
                // dark smoke curling off them, violet sparks in it
                for _ in 0..g.per(14.0 * k, dt) {
                    let life = 0.9 + 0.6 * g.f();
                    fx.spawn(Mark::new(PUFF, c + g.v(0.45) * k - up(0.6 * k)).vel(g.v(0.25) + up(0.5)).life(life).size(0.3 * k, 0.9 * k).col([0.1, 0.05, 0.16]).alpha(0.45).drag(1.0));
                }
                for _ in 0..g.per(16.0 * k, dt) {
                    let life = 0.5 + 0.5 * g.f();
                    fx.spawn(Mark::new(MOTE, c + g.v(0.7) * k).vel(g.v(0.4) + up(0.6)).life(life).size(0.07, 0.02).col([0.7, 0.35, 1.0]));
                }
            }
            _ => {
                // a ghost of mist, rime glittering in it, cold air going round
                for _ in 0..g.per(9.0 * k, dt) {
                    let life = 1.0 + 0.6 * g.f();
                    fx.spawn(Mark::new(PUFF, c + g.v(0.4) * k - up(0.3 * k)).vel(g.v(0.3) - up(0.2)).life(life).size(0.35 * k, 1.0 * k).col(MIST).alpha(0.3).drag(1.0));
                }
                for _ in 0..g.per(26.0 * k, dt) {
                    let life = 0.6 + 0.5 * g.f();
                    fx.spawn(Mark::new(MOTE, c + g.v(0.6) * k).vel(g.v(0.3)).life(life).size(0.08, 0.02).col([0.85, 0.97, 1.0]));
                }
                for _ in 0..g.per(10.0 * k, dt) {
                    let a2 = g.f() * TAU;
                    let p = c + Vec3::new(a2.cos(), g.r(0.5), a2.sin()) * 0.7 * k;
                    let rot = 16.0 + 8.0 * g.f();
                    fx.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a2.sin(), 0.2, a2.cos()) * 3.0).life(0.4).size(0.015, 0.012).col([0.6, 0.85, 1.0]).alpha(0.6).rot(rot));
                }
                fx.spawn(Mark::new(GLOW, c).life(0.07).size(1.3 * k, 1.3 * k).col([0.4, 0.7, 1.0]).alpha(0.16));
            }
        }
    }
    fx.put(g);
}

/// Whoever dashes (Charge, Heroic Leap, Disengage, Blink) leaves lines of rushing air behind them, and dust where
/// they go along the ground.
pub fn dash_fx(time: Res<Time>, q: Query<(&Transform, &crate::player::Mover)>, mut fx: ResMut<MagicFx>) {
    let dt = time.delta_secs();
    let mut g = fx.g();
    for (tf, mv) in &q {
        let Some(d) = &mv.dash else { continue };
        let dir = (d.to - d.from).normalize_or(Vec3::Z);
        let speed = d.from.distance(d.to) / d.dur.max(0.05);
        if speed < 4.0 {
            continue;
        }
        let p = tf.translation;
        for _ in 0..g.per(90.0, dt) {
            let at = p + up(0.2 + 1.6 * g.f()) + Vec3::new(g.r(0.5), 0.0, g.r(0.5)) - dir * g.f() * 0.6;
            let rot = 30.0 + 30.0 * g.f();
            fx.spawn(Mark::new(STREAK, at).vel(dir * speed * 0.35).life(0.22 + 0.1 * g.f()).size(0.02, 0.018).col([0.95, 0.97, 1.0]).alpha(0.55).rot(rot));
        }
        if d.arc < 1.0 {
            for _ in 0..g.per(26.0, dt) {
                let life = 0.7 + 0.4 * g.f();
                fx.spawn(Mark::new(PUFF, p + up(0.2) + g.v(0.3)).vel(-dir * 1.5 + g.v(0.6) + up(0.5)).life(life).size(0.3, 1.1).col(DUST).alpha(0.3).drag(1.4));
            }
        }
    }
    fx.put(g);
}

/// Fires (campfires, braziers) and other things that give off magic of their own.
/// The embers of the great halls: slow sparks rising from anywhere on their floor, near enough to be seen.
pub fn ash_drift(time: Res<Time>, cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>, q: Query<(&GlobalTransform, &crate::vfx::AshDrift, &InheritedVisibility)>, mut fx: ResMut<MagicFx>) {
    let dt = time.delta_secs();
    let eye = cam.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let mut g: G = fx.g();
    for (gt, a, vis) in &q {
        let p = gt.translation();
        if !vis.get() || p.distance(eye) > 70.0 {
            continue;
        }
        for _ in 0..g.per(a.rate, dt) {
            let at = p + Vec3::new(g.r(a.half.x), 0.1, g.r(a.half.y));
            let life = 3.5 + 2.5 * g.f();
            fx.spawn(Mark::new(SPARK, at).vel(Vec3::new(g.r(0.25), 0.35 + 0.5 * g.f(), g.r(0.25))).life(life).size(0.045, 0.015).col([1.0, 0.55, 0.15]).wind(0.3).drag(0.1));
        }
    }
    fx.put(g);
}

pub fn emitters(time: Res<Time>, cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>, q: Query<(&GlobalTransform, &crate::vfx::Emitter)>, mut fx: ResMut<MagicFx>) {
    let dt = time.delta_secs();
    let eye = cam.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let mut g: G = fx.g();
    for (gt, em) in &q {
        let p = gt.translation();
        if p.distance(eye) > 75.0 {
            continue;
        }
        let s = em.size;
        if em.school == School::Fire {
            // (a fire in a ring of stones: a few tongues of flame at a time, and the light of it)
            for _ in 0..g.per(em.rate * 1.2, dt) {
                let life = em.life * (0.6 + 0.6 * g.f());
                fx.spawn(Mark::new(FLAME, p + g.v(0.18 * s / 0.32) * Vec3::new(1.0, 0.3, 1.0)).vel(Vec3::new(g.r(0.2), 0.7 + 0.9 * g.f(), g.r(0.2)) * em.speed / 0.9).life(life).size(s * 0.75, s * 1.4).alpha(0.85));
            }
            fx.spawn(Mark::new(GLOW, p + up(0.2)).life(0.07).size(1.4, 1.4).col([1.0, 0.5, 0.12]).alpha(0.12));
            if g.chance(3.0 * dt) {
                let life = 1.0 + g.f();
                fx.spawn(Mark::new(SPARK, p + up(0.3)).vel(Vec3::new(g.r(0.6), 1.5 + 2.0 * g.f(), g.r(0.6))).life(life).size(0.03, 0.01).col([1.0, 0.6, 0.15]).wind(0.4).drag(0.4));
            }
            if em.smoke && g.chance(2.2 * dt) {
                let life = 3.0 + 1.5 * g.f();
                fx.spawn(Mark::new(PUFF, p + up(1.1)).vel(up(0.9)).life(life).size(0.4, 2.0).col([0.16, 0.15, 0.17]).alpha(0.22).wind(1.0).drag(0.3));
            }
        } else {
            let (_, mote, _, _, _) = palette(em.school);
            for _ in 0..g.per(em.rate, dt) {
                let life = em.life * (0.6 + 0.6 * g.f());
                fx.spawn(Mark::new(MOTE, p + g.v(0.15)).vel(g.v(em.speed) + up(0.3)).life(life).size(em.size * 0.6, em.size * 0.15).col(mote));
            }
        }
    }
    fx.put(g);
}
