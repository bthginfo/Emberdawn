//! What the specialisations' abilities look like (see `combat::specs`), made of the same marks, seals and strokes as
//! every other spell: steel for the fencer, gold for the iron wall and the ancestors, starlight and violet for the
//! star smith and the time weaver, green spirits for the beast binder, the wild beast and the grove, violet smoke for
//! the shadow archer, lightning for the storm herald, white bone and sickly green for the necromancer's two ways.

use super::bolt::{Stroke, StrokeKind};
use super::kind::*;
use super::seal::Seal;
use super::spells::{BOLT_BLUE, PETALS, STEEL};
use super::{MagicFx, Mark};
use crate::data::School;
use bevy::prelude::*;

const TAU: f32 = std::f32::consts::TAU;
/// starlight: white with a breath of violet
const STAR: [f32; 3] = [0.88, 0.86, 1.0];
const ARCANE: [f32; 3] = [0.8, 0.6, 1.0];
/// the star beam's own: starlight gone pink
const PINK_STAR: [f32; 3] = [1.0, 0.4, 0.85];
const GOLD: [f32; 3] = [1.0, 0.88, 0.5];
const SPIRIT: [f32; 3] = [0.55, 1.0, 0.8];
const BONE: [f32; 3] = [0.95, 0.92, 0.82];
const PLAGUE: [f32; 3] = [0.72, 0.95, 0.22];
const PLAGUE_SMOKE: [f32; 3] = [0.4, 0.52, 0.1];
const DARK: [f32; 3] = [0.06, 0.03, 0.09];
const VIOLET: [f32; 3] = [0.7, 0.35, 1.0];
const ARCANE_LINE: Vec3 = Vec3::new(1.5, 0.9, 2.6);
const GOLD_LINE: Vec3 = Vec3::new(2.4, 1.9, 0.9);
const PLAGUE_LINE: Vec3 = Vec3::new(1.2, 2.0, 0.35);
/// time's own colours: sand of an hourglass, and a cold teal
const SAND: [f32; 3] = [1.0, 0.8, 0.45];
const TIME_TEAL: [f32; 3] = [0.4, 1.0, 0.9];

fn up(y: f32) -> Vec3 {
    Vec3::Y * y
}

impl MagicFx {
    // ============================================================================================ Fechtmeister

    /// Gegenhaltung: the blade held across, two strokes of steel crossing, a star where they cross (the parry), a ring
    /// of steel drawn round the fencer.
    pub fn riposte(&mut self, at: Vec3, facing: Vec3) {
        self.slash(at + up(1.25), facing, 1.5, 0.65, 1.2, 0.38, STEEL, 0.1);
        self.slash(at + up(1.05), facing, 1.4, -0.65, 1.2, 0.34, STEEL * 0.8, 0.14);
        let mut g = self.g();
        for i in 0..g.n(36.0) {
            let a = i as f32 / 36.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let rot = 26.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, at + d * 1.3 + up(1.0 + g.r(0.25))).vel(Vec3::new(-d.z, 0.0, d.x) * 7.0).life(0.3).size(0.025, 0.02).col([1.0, 0.97, 0.88]).alpha(0.8).rot(rot));
        }
        let cross = at + up(1.15) + facing * 0.9;
        self.star_rays(&mut g, cross, 4, 6.0, [1.0, 0.97, 0.9], 0.04, 0.18);
        for _ in 0..g.n(14.0) {
            self.spawn(Mark::new(SPARK, cross).vel(g.v(3.0) + up(1.5)).life(0.4).size(0.04, 0.012).col([1.0, 0.9, 0.6]).grav(-8.0));
        }
        self.put(g);
        self.spawn(Mark::new(MOTE, cross).life(0.25).size(1.0, 0.2).col([1.0, 0.98, 0.92]).rot(0.3));
        self.flash(at + up(1.2), LinearRgba::rgb(2.0, 1.9, 1.6), 120_000.0, 6.0, 0.3);
    }

    /// A riposte struck: the blade flicks out at whoever struck, sparks where it bites.
    pub fn riposte_strike(&mut self, from: Vec3, dir: Vec3, at: Vec3) {
        let tilt = if self.g.chance(0.5) { 0.4 } else { -0.4 };
        self.slash(from, dir, 1.6, tilt, 0.9, 0.3, STEEL, 0.07);
        self.blow(at, 0.35);
    }

    /// Klingenlauf: a rush of wind along the way, the blade drawn three times through whatever stood on it, one after
    /// another as the fencer passes; afterimages of steel left hanging along the way.
    pub fn blade_rush(&mut self, from: Vec3, to: Vec3) {
        let d = (to - from).with_y(0.0).normalize_or(Vec3::Z);
        let len = from.distance(to);
        let secs = (len / 42.0).max(0.12);
        for (i, k) in [0.3f32, 0.6, 0.9].into_iter().enumerate() {
            let p = from.lerp(to, k) + up(1.1);
            let tilt = if i % 2 == 0 { 0.5 } else { -0.5 };
            self.after(k * secs, move |m| m.slash(p, d, 1.7, tilt, 1.1, 0.45, STEEL, 0.08));
        }
        let mut g = self.g();
        for _ in 0..g.n(50.0) {
            let k = g.f();
            let p = from.lerp(to, k) + up(0.3 + g.f() * 1.6) + Vec3::new(-d.z, 0.0, d.x) * g.r(0.8);
            let rot = 30.0 + 20.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(d * (20.0 + 10.0 * g.f())).life(0.2 + 0.15 * g.f()).size(0.025, 0.02).col([1.0, 1.0, 0.95]).alpha(0.7).rot(rot));
        }
        // (the afterimages: motes of steel hanging where the fencer went, at the height of the blade)
        for i in 0..g.n(18.0) {
            let k = i as f32 / 18.0;
            self.spawn(Mark::new(MOTE, from.lerp(to, k) + up(1.0 + g.r(0.3))).vel(d * 0.5).life(0.5 + 0.5 * k).size(0.16, 0.04).col([0.95, 0.97, 1.0]).alpha(0.7));
        }
        self.put(g);
        self.dust_ring(from, 1.4, 0.5);
        self.dust_ring(to, 1.8, 0.6);
        self.after(secs, move |m| m.blow(to + up(1.0) - d * (len * 0.1).min(1.5), 0.4));
    }

    /// Hundert Schnitte: one cut of the flurry (the `k`th), thin and quick, from ever another side, sparks off it; the
    /// last a star of six strokes at once, and a flash.
    pub fn hundred_cuts(&mut self, from: Vec3, dir: Vec3, at: Vec3, k: u32, crit: bool) {
        let tilt = [0.9, -0.9, 0.2, -0.3, 1.3, 0.0][(k as usize).saturating_sub(1) % 6];
        let r = 1.3 + 0.1 * (k % 3) as f32;
        self.slash(from + up(0.08 * (k % 3) as f32), dir, r, tilt, 1.0, 0.18, STEEL, 0.05);
        let mut g = self.g();
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        let cut = (side * (tilt as f32).cos() + Vec3::Y * (tilt as f32).sin()).normalize_or(side);
        for s in [-1.0f32, 1.0] {
            for _ in 0..g.n(8.0) {
                self.spawn(Mark::new(SPARK, at).vel(cut * s * (4.0 + 4.0 * g.f()) + g.v(1.5)).life(0.3).size(0.035, 0.01).col([1.0, 0.95, 0.8]).grav(-6.0));
            }
        }
        // (the blade's light criss-crossing the foe, seen over and round whoever cuts)
        for _ in 0..g.n(7.0) {
            let d = Vec3::new(g.r(1.0), g.r(0.6), g.r(1.0)).normalize_or(Vec3::X);
            self.spawn(Mark::new(STREAK, at + up(0.4) - d * 1.4).vel(d * 12.0).life(0.22).size(0.03, 0.025).col([1.0, 0.98, 0.9]).alpha(0.85).rot(26.0));
        }
        self.put(g);
        self.blow(at, if crit { 0.5 } else { 0.12 });
        if k >= 6 {
            for (i, t) in [0.0f32, 0.55, 1.1, 1.6, -0.55, -1.1].into_iter().enumerate() {
                self.slash(from, dir, 1.9, t, 1.3, 0.4, STEEL, 0.06 + 0.01 * i as f32);
            }
            self.spawn(Mark::new(MOTE, at).life(0.35).size(1.8, 0.3).col([1.0, 0.98, 0.92]).rot(0.4));
            self.ground_ring(at - up(1.0), 0.4, 3.0, 0.5, [1.0, 0.97, 0.88], 0.8);
            self.flash(at, LinearRgba::rgb(2.2, 2.0, 1.6), 300_000.0, 9.0, 0.35);
        }
    }

    // ============================================================================================ Eisenwall

    /// Eiserner Ruf: a horn's call seen: three rings of gold going out over the ground one after another, and the anger
    /// of every foe drawn back in chains of light to the one who called.
    pub fn iron_call(&mut self, at: Vec3, r: f32, foes: &[Vec3]) {
        for k in 0..3 {
            self.after(k as f32 * 0.14, move |m| {
                m.ground_ring(at, 0.6, r * (0.7 + 0.2 * k as f32), 0.55, GOLD, 0.85 - 0.2 * k as f32);
                let mut g = m.g();
                m.ring_of(&mut g, at + up(1.0 + 0.3 * k as f32), 24.0, 0.8, r * 1.8, 0.2, Mark::new(STREAK, at).life(0.35).size(0.035, 0.03).col(GOLD).alpha(0.75).rot(14.0));
                m.put(g);
            });
        }
        let mut g = self.g();
        for f in foes.iter().take(8) {
            let a = *f + up(1.1);
            let b = at + up(1.2);
            for i in 0..g.n(10.0) {
                let k = i as f32 / 10.0;
                let p = a.lerp(b, k);
                self.spawn(Mark::new(MOTE, p).vel((b - a) * 1.2).life(0.35 + 0.25 * (1.0 - k)).size(0.11, 0.03).col([1.0, 0.6, 0.3]));
            }
        }
        self.put(g);
        self.dust_ring(at, r * 0.5, 0.8);
        self.seal(Seal::new(School::Holy, r * 0.55, 0.08, 1.0).on_ground().style(super::seal::style::STAR).sides(4.0).spin(1.6).strength(0.8), Transform::from_translation(at));
        self.flash(at + up(2.0), LinearRgba::rgb(2.2, 1.7, 0.8), 400_000.0, 16.0, 0.5);
    }

    /// Eiserne Bastion: four tower shields of gold light standing up about the hero, light going up their faces, runes
    /// going round between them, and the ground shaken.
    pub fn iron_bastion(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..4 {
            let a = i as f32 / 4.0 * TAU + std::f32::consts::FRAC_PI_4;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let p = at + d * 1.8;
            let tf = Transform::from_translation(p + up(1.1)).looking_to(d, Vec3::Y);
            self.seal(Seal::new(School::Holy, 0.95, 0.15 + 0.06 * i as f32, 1.8).style(super::seal::style::STAR).sides(4.0).colour(Vec3::new(1.7, 1.35, 0.6)).spin(0.4).fade(0.6), tf);
            for _ in 0..g.n(12.0) {
                let side = Vec3::new(-d.z, 0.0, d.x) * g.r(0.8);
                self.spawn(Mark::new(STREAK, p + side + up(0.1)).vel(up(5.0 + 3.0 * g.f())).life(0.5).size(0.035, 0.03).col(GOLD).alpha(0.7).rot(26.0));
            }
        }
        for i in 0..g.n(16.0) {
            let a = i as f32 / 16.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(RUNE, at + d * 1.4 + up(1.2)).vel(Vec3::new(-d.z, 0.3, d.x) * 1.6).life(1.4).size(0.28, 0.12).col([1.0, 0.85, 0.45]).drag(0.4));
        }
        self.put(g);
        self.ground_ring(at, 0.5, 3.0, 0.6, GOLD, 0.7);
        self.dust_ring(at, 2.4, 0.9);
        self.flash(at + up(1.5), LinearRgba::rgb(2.2, 1.8, 0.9), 300_000.0, 12.0, 0.6);
    }

    // ============================================================================================ Sternenschmied

    /// A star falling out of the sky onto `at`, landing in `delay` seconds: its head and the tail behind it.
    pub fn falling_star(&mut self, at: Vec3, delay: f32, big: f32) {
        let mut g = self.g();
        let from = at + Vec3::new(-7.0 + g.r(2.0), 20.0, -4.0 + g.r(2.0));
        let v = (at - from) / delay.max(0.05);
        // (the head, and its tail: marks behind it on the same way, each gone as it reaches the ground; and a long line
        // of light drawn after it)
        self.spawn(Mark::new(GLOW, from).vel(v).life(delay).size(2.2 * big, 1.6 * big).col(STAR).alpha(0.7));
        self.spawn(Mark::new(MOTE, from).vel(v).life(delay).size(1.0 * big, 0.7 * big).col([1.0, 1.0, 1.0]));
        self.spawn(Mark::new(STREAK, from - v * 0.06).vel(v).life(delay).size(0.07 * big, 0.06 * big).col([0.85, 0.8, 1.0]).alpha(0.9).rot(45.0));
        for i in 1..14 {
            let back = i as f32 * 0.025;
            let p = from - v * back;
            self.spawn(Mark::new(MOTE, p).vel(v).life(delay + back).size(0.28 * big * (1.0 - i as f32 / 16.0), 0.04).col(if i % 2 == 0 { STAR } else { ARCANE }));
        }
        for _ in 0..g.n(10.0) {
            let back = g.f() * 0.3;
            self.spawn(Mark::new(SPARK, from - v * back + g.v(0.3)).vel(v * 0.9 + g.v(1.0)).life(delay + back).size(0.04, 0.012).col(STAR));
        }
        self.put(g);
        self.seal(Seal::new(School::Arcane, 1.2 * big, delay * 0.8, delay + 0.2).on_ground().sides(5.0).spin(2.0).fade(0.2), Transform::from_translation(at));
    }

    /// Sternenstrahl, each tick: a beam of pink-violet starlight out of the sky onto the target, small stars falling
    /// down it and round it with their tails behind them, rings of it sliding down the beam, sparks where it burns, a
    /// pool of it under it, the mage's hand alight.
    pub fn star_beam(&mut self, hand: Vec3, at: Vec3) {
        let mut g = self.g();
        let top = at + Vec3::new(g.r(0.6), 22.0, g.r(0.6));
        self.line(vec![top, at.lerp(top, 0.5) + g.v(0.15), at + up(0.1)], Vec3::new(2.6, 0.55, 2.3), 0.38, 0.55);
        // (a haze of pink round the beam, so that it is not taken for a plain white one)
        for i in 0..7 {
            let k = 1.0 - i as f32 / 7.0;
            self.spawn(Mark::new(GLOW, at + up(0.6 + i as f32 * 1.6)).life(0.5).size(0.9 + 0.3 * k, 1.1 + 0.3 * k).col([2.0, 0.7, 1.8]).alpha(0.25 + 0.15 * k));
        }
        // (falling stars: a bright head and a line of light behind it, coming down the beam and about it)
        for _ in 0..g.n(14.0) {
            let k = g.f();
            let p = at.lerp(top, 0.25 + k * 0.5) + Vec3::new(g.r(1.4), 0.0, g.r(1.4));
            let v = up(-(14.0 + 8.0 * g.f())) + g.v(0.6);
            let life = (p.y - at.y) / -v.y;
            let col = if g.chance(0.5) { PINK_STAR } else { STAR };
            self.spawn(Mark::new(MOTE, p).vel(v).life(life).size(0.16, 0.12).col(col));
            self.spawn(Mark::new(STREAK, p - v * 0.04).vel(v).life(life).size(0.05, 0.04).col(col).alpha(0.8).rot(26.0));
        }
        // (a ring sliding down the beam)
        let h = 3.0 + g.f() * 3.0;
        for i in 0..g.n(12.0) {
            let a = i as f32 / 12.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(MOTE, at + up(h) + d * 0.7).vel(up(-h / 0.4) + d * 0.5).life(0.4).size(0.1, 0.03).col(PINK_STAR));
        }
        for _ in 0..g.n(14.0) {
            self.spawn(Mark::new(SPARK, at + up(0.3)).vel(g.dir() * (2.0 + 3.0 * g.f()) + up(2.0 + 3.0 * g.f())).life(0.5).size(0.05, 0.015).col(if g.chance(0.5) { PINK_STAR } else { ARCANE }).grav(-7.0));
        }
        self.spawn(Mark::new(GLOW, at + up(0.6)).life(0.4).size(1.6, 2.6).col([1.0, 0.6, 1.0]).alpha(0.4));
        self.spawn(Mark::new(GLOW, hand).life(0.4).size(0.6, 0.9).col(ARCANE).alpha(0.5));
        self.put(g);
        self.pool(at, 1.6, 0.6, [1.0, 0.55, 0.95], 0.4);
        self.flash(at + up(1.5), LinearRgba::rgb(2.2, 1.0, 2.6), 160_000.0, 10.0, 0.4);
    }

    /// Schwarzer Stern while it draws: a heart of darkness with a violet rim, and the light round it pulled in.
    pub fn black_star(&mut self, c: Vec3, r: f32, k: f32, dt: f32) {
        let mut g = self.g();
        let heart = c + up(2.2);
        for _ in 0..g.per(90.0, dt) {
            let a = g.f() * TAU;
            let rr = r * (0.55 + 0.45 * g.f());
            let p = c + Vec3::new(a.cos() * rr, 0.3 + g.f() * 2.5, a.sin() * rr);
            let to = (heart - p).normalize_or(Vec3::Y);
            let tang = Vec3::new(-a.sin(), 0.0, a.cos());
            let rot = 30.0 + 20.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(to * (8.0 + 8.0 * k) + tang * 4.0).life(0.5).size(0.03, 0.025).col(ARCANE).alpha(0.7).rot(rot));
        }
        for _ in 0..g.per(14.0, dt) {
            let life = 0.6 + 0.4 * g.f();
            self.spawn(Mark::new(PUFF, heart + g.v(0.5 + 0.6 * k)).vel(g.v(0.4)).life(life).size(0.6, 1.4 + k).col(DARK).alpha(0.75).drag(1.0));
        }
        for _ in 0..g.per(30.0, dt) {
            let a = g.f() * TAU;
            let p = heart + Vec3::new(a.cos(), g.r(0.3), a.sin()) * (0.9 + 0.4 * k);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.0, a.cos()) * 3.0).life(0.3).size(0.16, 0.04).col(VIOLET));
        }
        self.spawn(Mark::new(GLOW, heart).life(dt * 1.5).size(1.6 + k, 2.4 + 2.0 * k).col([0.5, 0.25, 0.9]).alpha(0.35));
        self.put(g);
    }

    /// Schwarzer Stern falling in on itself: a flash, a ring of violet thrown out, lightning to everything it held.
    pub fn black_star_collapse(&mut self, c: Vec3, r: f32, hits: &[Vec3]) {
        self.arcane_explosion(c, r * 0.7);
        self.blast(c, r, School::Arcane, 1.6);
        let heart = c + up(2.2);
        for (i, h) in hits.iter().take(8).enumerate() {
            self.lightning(heart, *h + up(1.0), ARCANE_LINE, i as f32 * 0.03, false);
        }
        self.flash(heart, LinearRgba::rgb(1.6, 0.8, 2.6), 900_000.0, 24.0, 0.6);
        self.shake(0.5);
    }

    // ============================================================================================ Zeitwirker

    /// Zeitsprung: time turned back: the sand of an hourglass falling where the hero stood, golden afterimages of them
    /// along the way back, and a clock face at each end, its hands running backwards.
    pub fn time_leap(&mut self, from: Vec3, to: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(50.0) {
            let p = from + g.disc(0.7) + up(2.2 + g.f() * 0.5);
            let life = 0.6 + 0.5 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(up(-2.5) + g.v(0.2)).life(life).size(0.08, 0.02).col(SAND));
        }
        // (the way back: the hero's ghosts, fainter the further back, and a stream of sand and teal running backwards)
        for i in 0..6 {
            let k = i as f32 / 5.0;
            let p = from.lerp(to, k);
            self.spawn(Mark::new(GLOW, p + up(1.0)).life(0.5 + 0.4 * k).size(0.8, 1.6).col([1.0, 0.85, 0.5]).alpha(0.3 * (1.0 - 0.5 * k)));
            for _ in 0..g.n(6.0) {
                self.spawn(Mark::new(MOTE, p + up(0.3 + g.f() * 1.6) + g.v(0.25)).vel((to - from).normalize_or(Vec3::Z) * 3.0).life(0.6).size(0.1, 0.02).col(if g.chance(0.5) { SAND } else { TIME_TEAL }));
            }
        }
        for i in 0..g.n(24.0) {
            let a = i as f32 / 24.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(RUNE, to + d * 1.2 + up(1.0)).vel(Vec3::new(d.z, 0.0, -d.x) * 2.0 + up(0.5)).life(0.9).size(0.24, 0.1).col(SAND).drag(1.0));
        }
        self.put(g);
        // (an hourglass where they come back: sand pouring from a cone above into a cone below)
        let mut g = self.g();
        for _ in 0..g.n(60.0) {
            let a = g.f() * TAU;
            let k = g.f();
            let top = to + Vec3::new(a.cos(), 0.0, a.sin()) * (1.0 - k) * 1.1 + up(2.6 - k * 1.2);
            self.spawn(Mark::new(MOTE, top).vel((to + up(1.3) - top) * 2.0 + up(-0.5)).life(0.5).size(0.09, 0.03).col(SAND));
            let bot = to + Vec3::new(a.cos(), 0.0, a.sin()) * k * 1.1 + up(1.3 - k * 1.1);
            self.spawn(Mark::new(MOTE, to + up(1.3)).vel((bot - to - up(1.3)) * 2.0).life(0.5).size(0.08, 0.03).col(if g.chance(0.4) { TIME_TEAL } else { SAND }));
        }
        self.put(g);
        self.seal(Seal::new(School::Arcane, 1.8, 0.15, 1.1).on_ground().style(super::seal::style::CLOCK).colour(Vec3::new(1.6, 1.25, 0.6)).spin(-6.0), Transform::from_translation(to));
        self.seal(Seal::new(School::Arcane, 1.3, 0.1, 0.8).on_ground().style(super::seal::style::CLOCK).colour(Vec3::new(0.8, 1.6, 1.5)).spin(-6.0).fade(0.3), Transform::from_translation(from));
        self.ground_ring(to, 2.2, 0.4, 0.5, SAND, 0.7);
        self.flash(to + up(1.2), LinearRgba::rgb(2.2, 1.8, 1.0), 200_000.0, 8.0, 0.4);
    }

    /// Zeitfessel laid on: a stream of teal light wound round the held foe, sand and runes hanging still about it.
    pub fn stasis_bind(&mut self, at: Vec3, h: f32) {
        let mut g = self.g();
        for i in 0..g.n(30.0) {
            let t = i as f32 / 30.0;
            let a = t * TAU * 3.0;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * 1.0 + up(t * h);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.0, a.cos()) * 0.4).life(0.6 + t).size(0.12, 0.03).col(TIME_TEAL));
        }
        for i in 0..g.n(12.0) {
            let a = i as f32 / 12.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(RUNE, at + d * 1.15 + up(h * 0.5)).vel(Vec3::new(-d.z, 0.0, d.x) * 0.25).life(3.8).size(0.22, 0.1).col(SAND).drag(0.2));
        }
        for _ in 0..g.n(30.0) {
            self.spawn(Mark::new(MOTE, at + g.v(0.8) + up(h * 0.5)).vel(g.v(0.03)).life(3.6).size(0.07, 0.02).col(if g.chance(0.5) { SAND } else { TIME_TEAL }));
        }
        self.put(g);
        self.glow(at + up(h * 0.5), 1.5, 2.2, 0.6, [0.4, 1.0, 0.9], 0.3);
    }

    /// Zeitfessel let go: the time held flows back at once: lines of it closing on the foe, a ring of sand going out.
    pub fn stasis_release(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(36.0) {
            let a = i as f32 / 36.0 * TAU;
            let d = Vec3::new(a.cos(), g.r(0.3), a.sin());
            let rot = 20.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, at + d * 2.4).vel(-d * 12.0).life(0.18).size(0.03, 0.025).col(if i % 2 == 0 { TIME_TEAL } else { SAND }).alpha(0.9).rot(rot));
        }
        self.put(g);
        self.after(0.18, move |m| {
            m.ground_ring(at - up(1.0), 0.3, 3.0, 0.5, SAND, 0.8);
            m.glow(at, 1.5, 3.0, 0.25, [0.6, 1.0, 0.9], 0.5);
        });
        self.flash(at, LinearRgba::rgb(1.4, 2.0, 1.8), 300_000.0, 10.0, 0.4);
    }

    /// Zeitriss: the circle of the hours burst open: rings closing in toward the mage (time drawn back), shards of time
    /// going backwards, every foe in it crawling with teal light, motes of sand hanging still in the air.
    pub fn time_rift(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        // (three clock faces high over the circle, above where the camera stands, so that they are looked up at and do
        // not lie between the eye and the fight as one great disc of light)
        for (i, (h, k)) in [(7.5f32, 0.42f32), (11.5, 0.32), (16.0, 0.24)].into_iter().enumerate() {
            let tf = Transform::from_translation(at + up(h)).looking_to(Vec3::NEG_Y, Vec3::Z);
            let s = Seal::new(School::Arcane, r * k, 0.3 + 0.08 * i as f32, 0.95).style(super::seal::style::CLOCK).colour(Vec3::new(1.2, 1.0, 0.55)).spin(if i % 2 == 0 { -1.4 } else { 1.4 }).strength(0.55).fade(0.4);
            self.seal(s, tf);
        }
        for k in 0..3 {
            self.after(k as f32 * 0.15, move |m| m.ground_ring(at, r * (1.0 - 0.15 * k as f32), 0.5, 0.6, if k % 2 == 0 { SAND } else { TIME_TEAL }, 0.4));
        }
        let mut g = self.g();
        for h in hits.iter().take(8) {
            let seed = g.u();
            self.stroke(Stroke::new(StrokeKind::Crawl { at: *h, r: 0.6, low: 0.2, high: 1.9, many: 5 }, Vec3::new(0.8, 2.0, 1.8), seed).after(0.05).lasting(1.2));
        }
        for _ in 0..g.n(40.0) {
            let d = Vec3::new(g.r(1.0), 0.0, g.r(1.0)).normalize_or(Vec3::X);
            let far = r * (0.6 + 0.4 * g.f());
            let p = at + d * far + up(0.5 + g.f() * 2.0);
            self.spawn(Mark::new(SHARD, p).vel(-d * far / 0.6).life(0.6).size(0.07, 0.03).col(if g.chance(0.5) { SAND } else { TIME_TEAL }));
        }
        for _ in 0..g.n(80.0) {
            let p = at + g.disc(r) + up(0.3 + g.f() * 2.2);
            let life = 1.6 + g.f();
            self.spawn(Mark::new(MOTE, p).vel(g.v(0.08)).life(life).size(0.08, 0.02).col(if g.chance(0.5) { SAND } else { TIME_TEAL }));
        }
        self.put(g);
        self.glow(at + up(1.2), 1.6, 3.0, 0.4, [0.6, 1.0, 0.9], 0.12);
        self.flash(at + up(2.0), LinearRgba::rgb(1.2, 2.0, 1.8), 120_000.0, 11.0, 0.45);
    }

    // ============================================================================================ Tierbändiger

    /// Befehl: Reißen: the wolf's leap, seen as a spirit wolf's head of green light bounding in an arc onto the foe with
    /// a wake of spirit light behind it, and its bite where it lands: two rakes, a ring, a rent in the ground.
    pub fn command_rend(&mut self, from: Vec3, to: Vec3) {
        let d = (to - from).normalize_or(Vec3::Z);
        let flat = d.with_y(0.0).normalize_or(Vec3::Z);
        // (the bound: marks that fly as the wolf does, landing on the foe in `t`)
        let t = 0.26;
        let grav = -22.0;
        let (a, b) = (from + up(0.7), to + up(0.9));
        let v = (b - a) / t - up(0.5 * grav * t);
        self.spawn(Mark::new(MOTE, a).vel(v).grav(grav).life(t).size(0.45, 0.5).col([0.75, 1.0, 0.85]).spin(6.0));
        self.spawn(Mark::new(GLOW, a).vel(v).grav(grav).life(t).size(1.3, 1.5).col(SPIRIT).alpha(0.5));
        // (its wake, left behind it as it passes)
        for j in 0..4 {
            let k0 = j as f32 / 4.0 * t;
            self.after(k0, move |m| {
                let mut g = m.g();
                for _ in 0..g.n(9.0) {
                    let k = k0 + g.f() * t / 4.0;
                    let p = a + v * k + up(0.5 * grav * k * k) + g.v(0.15);
                    let rot = 10.0 + 6.0 * g.f();
                    m.spawn(Mark::new(STREAK, p).vel(d * 14.0).life(0.3).size(0.06, 0.04).col(SPIRIT).alpha(0.8).rot(rot));
                }
                m.put(g);
            });
        }
        let side = Vec3::Y.cross(d).normalize_or(Vec3::X);
        self.after(t, move |m| {
            m.slash(to + up(1.0) - d * 0.8, d, 1.3, 0.9, 0.9, 0.38, Vec3::new(1.4, 2.4, 1.6), 0.07);
            m.slash(to + up(0.8) - d * 0.8 + side * 0.2, d, 1.3, -0.9, 0.9, 0.38, Vec3::new(1.4, 2.4, 1.6), 0.1);
            m.nature_burst(to + up(0.8), 0.4);
            m.dust_ring(to, 1.6, 0.7);
            let mut g = m.g();
            m.crack(&mut g, to - flat * 0.6, flat, 1.8, [0.55, 1.0, 0.7], 0.1, 0.8);
            m.put(g);
            m.ground_ring(to, 0.3, 2.4, 0.45, SPIRIT, 0.85);
            m.glow(to + up(1.0), 1.2, 2.4, 0.25, SPIRIT, 0.5);
        });
    }

    /// A spirit coming out of the ground (the bear, the wolves of the pack, an ancestor): wisps of its light rising.
    pub fn spirit_rise(&mut self, at: Vec3, school: School, big: f32) {
        let col = match school {
            School::Holy => GOLD,
            _ => SPIRIT,
        };
        let mut g = self.g();
        for _ in 0..g.n(30.0 + 30.0 * big) {
            let p = at + g.disc(1.2) + up(0.1);
            let life = 0.8 + 0.6 * g.f();
            self.spawn(Mark::new(MOTE, p).vel(up(1.5 + 2.5 * g.f()) + g.v(0.3)).life(life).size(0.14, 0.03).col(col));
        }
        for _ in 0..g.n(14.0 + 10.0 * big) {
            let rot = 20.0 + 10.0 * g.f();
            self.spawn(Mark::new(STREAK, at + g.disc(0.9)).vel(up(4.0 + 3.0 * g.f())).life(0.6).size(0.025, 0.02).col(col).alpha(0.7).rot(rot));
        }
        self.spawn(Mark::new(GLOW, at + up(1.0)).life(0.6).size(2.0 * big, 3.0 * big).col(col).alpha(0.35));
        self.put(g);
        self.flash(at + up(1.5), LinearRgba::rgb(col[0] * 2.0, col[1] * 2.0, col[2] * 2.0), 220_000.0, 10.0, 0.6);
    }

    /// Geisterherde, one wave: spirit-deer running out along the line, leaves and dust thrown up behind them.
    pub fn herd_wave(&mut self, from: Vec3, dir: Vec3, len: f32) {
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        let speed = 26.0;
        let life = len / speed;
        let mut g = self.g();
        for _ in 0..g.n(70.0) {
            let p = from + side * g.r(2.6) + up(0.4 + g.f() * 1.8) - dir * g.f() * 2.0;
            let rot = 30.0 + 30.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(dir * speed * (0.9 + 0.2 * g.f())).life(life).size(0.04, 0.03).col(SPIRIT).alpha(0.55).rot(rot));
        }
        for _ in 0..g.n(18.0) {
            let p = from + side * g.r(2.2) + up(1.0 + g.f());
            self.spawn(Mark::new(GLOW, p).vel(dir * speed).life(life).size(0.7, 1.2).col(SPIRIT).alpha(0.22));
            self.spawn(Mark::new(RUNE, p + up(0.6)).vel(dir * speed).life(life).size(0.3, 0.14).col([0.7, 1.0, 0.75]));
        }
        for _ in 0..g.n(30.0) {
            let k = g.f();
            let p = from + dir * len * k + side * g.r(2.5) + up(0.2);
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            self.spawn(Mark::new(LEAF, p).vel(g.v(1.5) + up(2.0) + dir * 3.0).life(0.8 + k * life).size(0.08, 0.1).col([0.3 + 0.3 * g.f(), 0.62, 0.12]).grav(-3.0).drag(0.7).rot(rot).spin(spin));
            if g.chance(0.4) {
                self.spawn(Mark::new(PUFF, p).vel(up(0.6) + dir).life(0.6 + k * life).size(0.4, 1.4).col([0.55, 0.5, 0.42]).alpha(0.3).drag(1.0));
            }
        }
        self.put(g);
        self.flash(from + dir * len * 0.5 + up(1.5), LinearRgba::rgb(0.8, 2.2, 1.4), 300_000.0, 18.0, 0.6);
    }

    // ============================================================================================ Schattenschütze

    /// Todesmal: the foe marked for death: a violet crosshair written under it and a ring closing in on it, lines of
    /// shadow driven in at it from four sides, and a sign of shadow left hanging over its head.
    pub fn death_mark(&mut self, at: Vec3, h: f32) {
        self.shadow_burst(at + up(h * 0.6), 0.25);
        let mut g = self.g();
        let c = at + up(h * 0.6);
        for i in 0..4 {
            let a = i as f32 / 4.0 * TAU + std::f32::consts::FRAC_PI_4;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            for k in 0..g.n(7.0) {
                let p = c + d * (2.4 + k as f32 * 0.3);
                self.spawn(Mark::new(STREAK, p).vel(-d * 11.0).life(0.24).size(0.065, 0.05).col(VIOLET).alpha(0.95).rot(16.0));
            }
        }
        // (the sign over its head: a rune of shadow, slowly turning, that stays a moment)
        self.spawn(Mark::new(RUNE, c + up(h * 0.55 + 0.5)).vel(up(0.15)).life(1.3).size(0.6, 0.5).col([0.85, 0.5, 1.0]).spin(1.2));
        self.spawn(Mark::new(GLOW, c + up(h * 0.55 + 0.5)).life(1.0).size(1.0, 1.4).col([0.55, 0.15, 0.95]).alpha(0.35));
        self.put(g);
        self.ground_ring(at, 2.8, 0.4, 0.55, VIOLET, 0.9);
        self.seal(Seal::new(School::Shadow, 1.5, 0.08, 1.3).on_ground().style(super::seal::style::STAR).sides(4.0).colour(Vec3::new(1.4, 0.55, 2.2)).spin(-1.4).fade(0.5), Transform::from_translation(at));
    }

    /// Nachtfall: darkness thrown about the archer, a moon written under them, violet sparks in it, and the archer half
    /// gone in it.
    pub fn nightfall(&mut self, at: Vec3) {
        self.shadow_burst(at + up(1.0), 0.45);
        let mut g = self.g();
        // (a ring of dark going out low along the ground, thin enough not to hide the fight from the one in it)
        for i in 0..g.n(28.0) {
            let a = i as f32 / 28.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 1.1 + 0.6 * g.f();
            self.spawn(Mark::new(PUFF, at + d * 1.0 + up(0.3 + g.f() * 0.6)).vel(d * (3.0 + 2.0 * g.f()) + up(0.2)).life(life).size(0.45, 1.3).col(DARK).alpha(0.38).drag(1.2));
        }
        for _ in 0..g.n(30.0) {
            let a = g.f() * TAU;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.7 + up(0.3 + g.f() * 1.8);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.6, a.cos()) * 1.4).life(1.2).size(0.1, 0.025).col(VIOLET));
        }
        self.put(g);
        self.seal(Seal::new(School::Shadow, 3.0, 0.15, 1.6).on_ground().style(super::seal::style::MOON).colour(Vec3::new(0.9, 0.6, 1.8)).spin(-0.8).fade(0.6), Transform::from_translation(at));
    }

    // ============================================================================================ Sturmherold

    /// Gewitterkrone, each frame: sparks going round the crown over the hero's head, small arcs leaping in it.
    pub fn thunder_crown(&mut self, at: Vec3, dt: f32) {
        let mut g = self.g();
        let c = at + up(2.55);
        for _ in 0..g.per(26.0, dt) {
            let a = g.f() * TAU;
            let p = c + Vec3::new(a.cos(), 0.0, a.sin()) * 0.7;
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.2, a.cos()) * 2.2).life(0.35).size(0.1, 0.025).col([0.75, 0.9, 1.0]));
        }
        if g.chance(3.0 * dt) {
            let a = g.f() * TAU;
            let p = c + Vec3::new(a.cos(), 0.0, a.sin()) * 0.7;
            let q = c + Vec3::new((a + 1.6).cos(), 0.1, (a + 1.6).sin()) * 0.7;
            self.put(g);
            self.lightning(p, q, BOLT_BLUE, 0.0, false);
            return;
        }
        self.put(g);
    }

    /// Kugelblitz bursting: a blue-white flash, lightning thrown out to every foe in reach, the ground crawling with it.
    pub fn ball_lightning_burst(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        let foot = at.with_y(at.y - 1.0);
        let mut g = self.g();
        for (i, h) in hits.iter().take(8).enumerate() {
            self.lightning(at, *h, BOLT_BLUE, i as f32 * 0.03, false);
        }
        for i in 0..6 {
            let d = g.dir();
            self.lightning(at, at + d * r * (0.6 + 0.4 * g.f()), BOLT_BLUE, 0.02 * i as f32, false);
        }
        let seed = g.u();
        self.stroke(Stroke::new(StrokeKind::Earth { at: foot, far: r, many: 8 }, BOLT_BLUE, seed).lasting(0.5));
        for _ in 0..g.n(50.0) {
            self.spawn(Mark::new(SPARK, at).vel(g.v(9.0)).life(0.3).size(0.045, 0.012).col([0.75, 0.9, 1.0]).drag(1.0));
        }
        self.put(g);
        self.ground_ring(foot, 0.5, r, 0.4, [0.7, 0.85, 1.0], 0.9);
        self.spawn(Mark::new(GLOW, at).life(0.25).size(2.5, 5.0).col([0.6, 0.75, 1.0]).alpha(0.6));
        self.flash(at, LinearRgba::rgb(0.8, 1.1, 2.4), 600_000.0, 16.0, 0.45);
    }

    // ============================================================================================ Ahnensprecher

    /// Ahnenschild: golden runes going round the hero at three heights, a bubble of gold motes closing round them.
    pub fn ancestral_ward(&mut self, at: Vec3) {
        let mut g = self.g();
        for (j, h) in [0.5f32, 1.2, 1.9].into_iter().enumerate() {
            for i in 0..g.n(8.0) {
                let a = i as f32 / 8.0 * TAU + j as f32 * 0.4;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                self.spawn(Mark::new(RUNE, at + d * 1.25 + up(h)).vel(Vec3::new(-d.z, 0.0, d.x) * 2.0 * s).life(1.1).size(0.26, 0.12).col(GOLD).alpha(0.85).drag(0.5));
            }
        }
        for _ in 0..g.n(50.0) {
            let d = Vec3::new(g.r(1.0), g.f() * 1.2, g.r(1.0)).normalize_or(Vec3::Y);
            self.spawn(Mark::new(MOTE, at + up(0.8) + d * 2.0).vel(-d * 1.8).life(0.6).size(0.1, 0.03).col(GOLD));
        }
        self.put(g);
        self.ground_ring(at, 1.8, 0.8, 0.6, GOLD, 0.6);
    }

    /// The ancestors' ward bursting: a ring of gold thrown out, lines of it to whatever it struck.
    pub fn ancestral_ward_burst(&mut self, at: Vec3, r: f32, hits: &[Vec3]) {
        self.blast(at, r, School::Holy, 1.0);
        self.holy_burst(at + up(1.2), 0.6);
        for (i, h) in hits.iter().take(8).enumerate() {
            self.lightning(at + up(1.2), *h + up(1.0), GOLD_LINE, i as f32 * 0.03, false);
        }
    }

    /// Flut der Ahnen: a tide of gold rolling out low over the land in three waves, the ancestors rising faintly in it,
    /// a soft light about the shaman (soft: it heals, it does not blind).
    pub fn ancestral_tide(&mut self, at: Vec3) {
        for k in 0..3 {
            self.after(k as f32 * 0.22, move |m| {
                let mut g = m.g();
                m.ring_of(&mut g, at + up(0.3), 40.0, 1.0, 9.0 - 1.5 * k as f32, 0.3, Mark::new(PUFF, at).life(1.0).size(0.45, 1.4).col([0.85, 0.78, 0.55]).alpha(0.14).drag(1.4));
                m.ring_of(&mut g, at + up(0.5), 30.0, 0.8, 12.0 - 2.0 * k as f32, 0.6, Mark::new(MOTE, at).life(0.6).size(0.12, 0.03).col(if k == 1 { [0.6, 1.0, 0.9] } else { GOLD }).drag(1.2));
                m.put(g);
                m.ground_ring(at, 0.8, 8.0 - k as f32, 0.8, GOLD, 0.55);
            });
        }
        let mut g = self.g();
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * 3.5;
            for _ in 0..g.n(14.0) {
                self.spawn(Mark::new(MOTE, p + g.disc(0.6)).vel(up(1.5 + 1.5 * g.f())).life(1.1).size(0.12, 0.03).col(GOLD).alpha(0.8));
            }
            self.spawn(Mark::new(GLOW, p + up(1.2)).life(0.9).size(1.0, 2.0).col([1.0, 0.85, 0.5]).alpha(0.16));
        }
        self.put(g);
        self.glow(at + up(1.2), 1.5, 3.0, 0.8, [1.0, 0.85, 0.5], 0.2);
        self.flash(at + up(2.0), LinearRgba::rgb(2.0, 1.7, 0.9), 250_000.0, 14.0, 0.8);
    }

    /// An ancestor's healing: motes of gold drawn from the spirit to each one it heals.
    pub fn ancestor_heal(&mut self, from: Vec3, to: &[Vec3]) {
        let mut g = self.g();
        for t in to.iter().take(6) {
            for _ in 0..g.n(10.0) {
                let p = from + g.v(0.3);
                let life = 0.45 + 0.1 * g.f();
                self.spawn(Mark::new(MOTE, p).vel((*t - p) / life + g.v(0.6)).life(life).size(0.13, 0.03).col(GOLD));
            }
            self.spawn(Mark::new(GLOW, *t).life(0.5).size(1.0, 1.6).col(GOLD).alpha(0.4));
        }
        self.spawn(Mark::new(GLOW, from).life(0.4).size(1.0, 1.4).col(GOLD).alpha(0.4));
        self.put(g);
    }

    // ============================================================================================ Blütenhüter

    /// Blütenhain planted: flowers coming up all over the circle (small lights of pink and white, low), petals going up
    /// in a slow spiral, and the grass growing tall and lush for as long as the grove stands.
    pub fn grove_bloom(&mut self, at: Vec3, r: f32) {
        let mut g = self.g();
        for i in 0..g.n(50.0) {
            let t = i as f32 / 50.0;
            let a = t * TAU * 2.5;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * (0.5 + t * r * 0.8) + up(0.15);
            let (rot, spin) = (g.f() * TAU, g.r(4.0));
            self.spawn(Mark::new(LEAF, p).vel(Vec3::new(-a.sin(), 0.0, a.cos()) * 0.8 + up(1.0 + g.f())).life(1.6 + 0.6 * g.f()).size(0.08, 0.1).col(g.pick(&PETALS)).grav(-0.8).drag(0.8).rot(rot).spin(spin));
        }
        for _ in 0..g.n(30.0) {
            let p = at + g.disc(r * 0.9) + up(0.15);
            let c = if g.chance(0.5) { [1.0, 0.6, 0.75] } else { [1.0, 1.0, 0.75] };
            self.spawn(Mark::new(MOTE, p).vel(up(0.15)).life(1.8 + g.f()).size(0.12, 0.08).col(c).alpha(0.7));
        }
        self.put(g);
        self.ground_ring(at, 0.5, r, 1.2, [0.75, 1.0, 0.5], 0.45);
        self.pool(at, r * 0.8, 2.0, [0.5, 0.9, 0.35], 0.12);
        self.grow_land(at, r, 13.0);
        self.flash(at + up(1.0), LinearRgba::rgb(1.4, 1.8, 0.8), 120_000.0, 10.0, 0.6);
    }

    /// The grove while it stands: petals drifting in it, and fireflies (motes of soft green and gold, slow, rising and
    /// sinking).
    pub fn grove_air(&mut self, at: Vec3, r: f32, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(6.0 * r, dt) {
            let p = at + g.disc(r) + up(0.2 + g.f() * 2.0);
            let c = g.pick(&PETALS);
            let (rot, spin) = (g.f() * TAU, g.r(4.0));
            self.spawn(Mark::new(LEAF, p).vel(g.v(0.4) + up(0.2)).life(1.6).size(0.06, 0.08).col(c).grav(-0.6).drag(0.6).rot(rot).spin(spin));
        }
        for _ in 0..g.per(3.0 * r, dt) {
            let c = if g.chance(0.6) { [0.75, 1.0, 0.45] } else { [1.0, 0.9, 0.5] };
            self.spawn(Mark::new(MOTE, at + g.disc(r) + up(0.3 + g.f())).vel(g.v(0.3) + up(0.2)).life(1.8).size(0.07, 0.03).col(c).alpha(0.8));
        }
        self.put(g);
    }

    /// The grove's pulse of healing: a soft green ring going out over the ground, motes rising at each one healed.
    pub fn grove_pulse(&mut self, at: Vec3, r: f32, healed: &[Vec3]) {
        self.ground_ring(at, 0.5, r, 0.9, [0.6, 1.0, 0.45], 0.5);
        let mut g = self.g();
        for h in healed.iter().take(5) {
            for _ in 0..g.n(12.0) {
                self.spawn(Mark::new(MOTE, *h + g.disc(0.5) + up(0.2)).vel(up(1.5 + g.f())).life(0.8).size(0.1, 0.03).col([0.7, 1.0, 0.5]));
            }
        }
        self.put(g);
    }

    /// Lebensblüte opening on the hero: petals going round them.
    pub fn bloom_open(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(30.0) {
            let a = i as f32 / 30.0 * TAU;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.9 + up(0.6 + i as f32 * 0.05);
            let (rot, spin) = (g.f() * TAU, g.r(5.0));
            self.spawn(Mark::new(LEAF, p).vel(Vec3::new(-a.sin(), 0.6, a.cos()) * 1.6).life(1.3).size(0.09, 0.12).col(g.pick(&PETALS)).drag(0.8).rot(rot).spin(spin));
        }
        self.put(g);
        self.growth(at, 1.2, 0.3);
    }

    /// Lebensblüte bursting: a flower of petals thrown open, green light rising.
    pub fn bloom_burst(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(80.0) {
            let d = g.dir();
            let (rot, spin) = (g.f() * TAU, g.r(8.0));
            let life = 1.2 + 0.6 * g.f();
            self.spawn(Mark::new(LEAF, at + up(1.6)).vel(d * (2.0 + 3.0 * g.f()) + up(2.0)).life(life).size(0.1, 0.13).col(g.pick(&PETALS)).grav(-3.0).drag(0.9).rot(rot).spin(spin));
        }
        // (green light going up round the hero in a spiral as the flower falls open: a soft light, not a blinding one)
        for i in 0..g.n(36.0) {
            let t = i as f32 / 36.0;
            let a = t * TAU * 2.0;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.9 + up(t * 2.2);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.8, a.cos()) * 1.5).life(0.8).size(0.12, 0.03).col([0.75, 1.0, 0.5]));
        }
        self.spawn(Mark::new(GLOW, at + up(1.4)).life(0.6).size(1.6, 2.6).col([1.0, 0.75, 0.85]).alpha(0.35));
        self.put(g);
        self.ground_ring(at, 0.4, 3.0, 0.7, [1.0, 0.7, 0.85], 0.6);
        self.flash(at + up(1.5), LinearRgba::rgb(1.6, 1.3, 1.4), 150_000.0, 8.0, 0.5);
    }

    /// Erwachen des Hains: roots bursting out of the ground all over the circle, one after another, clods thrown up with
    /// them; the land greening and growing tall; the hero healed. (All of it kept low, under the foes' heads, so that
    /// their names and health stay readable over it.)
    pub fn grove_awakening(&mut self, at: Vec3, r: f32, hero: Vec3) {
        let mut g = self.g();
        for k in 0..8 {
            let p = at + if k == 0 { Vec3::ZERO } else { g.disc(r * 0.8) };
            self.after(k as f32 * 0.06, move |m| {
                m.grove_root(p);
                let mut g = m.g();
                m.debris(&mut g, p, 6.0, 4.0, super::sigs::EARTH, 0.09);
                m.put(g);
            });
        }
        // (green rising off the whole circle, but not above the height of a man, and not out of its middle)
        for _ in 0..g.n(50.0) {
            let a = g.f() * TAU;
            let rr = r * (0.25 + 0.75 * g.f());
            let p = at + Vec3::new(a.cos() * rr, 0.05, a.sin() * rr);
            let rot = 10.0 + 6.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(up(1.6 + 1.4 * g.f()) + Vec3::new(-a.sin(), 0.0, a.cos()) * 1.2).life(0.6).size(0.04, 0.03).col([0.45, 0.8, 0.25]).alpha(0.7).rot(rot));
        }
        for _ in 0..g.n(24.0) {
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            let c = if g.chance(0.3) { g.pick(&PETALS) } else { [0.3 + 0.3 * g.f(), 0.62, 0.12] };
            self.spawn(Mark::new(LEAF, at + g.disc(r * 0.8) + up(0.2)).vel(g.v(1.2) + up(1.5 + g.f())).life(1.2).size(0.09, 0.12).col(c).grav(-3.0).drag(0.8).rot(rot).spin(spin));
        }
        self.put(g);
        self.ground_ring(at, 0.6, r, 0.9, [0.6, 1.0, 0.4], 0.6);
        self.pool(at, r * 0.7, 1.4, [0.45, 0.9, 0.3], 0.18);
        self.flash(at + up(1.0), LinearRgba::rgb(0.9, 2.0, 0.6), 200_000.0, 12.0, 0.5);
        self.grow_land(at, r, 20.0);
        self.growth(hero, 1.6, 0.5);
    }

    /// One of the grove's roots breaking out: thick strands of green winding up round a place, low, leaves and clods off
    /// them, the ground greened under them.
    fn grove_root(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(18.0) {
            let a = i as f32 / 18.0 * TAU * 2.0;
            let p = at + Vec3::new(a.cos() * 0.6, 0.05, a.sin() * 0.6);
            let rot = 9.0 + 5.0 * g.f();
            self.spawn(Mark::new(STREAK, p).vel(Vec3::new(-a.sin() * 1.2, 1.3 + 0.6 * g.f(), a.cos() * 1.2)).life(0.55).size(0.05, 0.04).col([0.42, 0.75, 0.22]).alpha(0.85).rot(rot));
        }
        for _ in 0..g.n(8.0) {
            let (rot, spin) = (g.f() * TAU, g.r(9.0));
            self.spawn(Mark::new(LEAF, at + g.v(0.4) + up(0.3)).vel(g.v(1.4) + up(1.6)).life(1.0).size(0.08, 0.1).col([0.3 + 0.3 * g.f(), 0.62, 0.12]).grav(-4.0).drag(0.7).rot(rot).spin(spin));
        }
        self.put(g);
        self.ground_ring(at, 0.2, 1.4, 0.5, [0.6, 1.0, 0.4], 0.5);
    }

    // ============================================================================================ Wilde Bestie

    /// Urgebrüll: the roar seen as a wave going out, the ground shaken, dust thrown up, claws written on the ground.
    pub fn primal_roar(&mut self, at: Vec3, r: f32) {
        self.dust_ring(at, r, 1.4);
        let mut g = self.g();
        for k in 0..3 {
            let ring = g.n(40.0).max(20);
            for i in 0..ring {
                let a = i as f32 / ring as f32 * TAU;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let rot = 20.0 + 8.0 * g.f();
                self.spawn(Mark::new(STREAK, at + d * (1.0 + k as f32 * 0.6) + up(1.2 + k as f32 * 0.2)).vel(d * r * (1.6 - k as f32 * 0.3)).life(0.45).size(0.04, 0.035).col([1.0, 0.75, 0.5]).alpha(0.7 - k as f32 * 0.15).rot(rot));
            }
        }
        self.put(g);
        self.ground_ring(at, 0.6, r, 0.6, [1.0, 0.7, 0.4], 0.8);
        self.seal(Seal::new(School::Physical, r * 0.6, 0.08, 1.0).on_ground().style(super::seal::style::CLAW).colour(Vec3::new(2.2, 1.1, 0.5)).spin(0.6), Transform::from_translation(at));
        self.flash(at + up(1.5), LinearRgba::rgb(2.2, 1.2, 0.5), 400_000.0, 14.0, 0.5);
        self.shake(0.4);
    }

    /// Raubsprung landing: claws raking down, a blow and blood, dust, the ground struck.
    pub fn pounce_land(&mut self, at: Vec3, dir: Vec3) {
        let red = Vec3::new(2.4, 0.6, 0.4);
        self.slash(at + up(1.2) - dir * 1.2, dir, 1.4, 1.1, 0.9, 0.35, red, 0.06);
        self.slash(at + up(1.0) - dir * 1.2, dir, 1.4, 0.8, 0.9, 0.3, STEEL, 0.09);
        self.blow(at + up(0.9), 0.5);
        self.dust_ring(at, 2.0, 0.8);
        self.ground_ring(at, 0.3, 2.6, 0.45, [1.0, 0.6, 0.45], 0.7);
        self.stain(at, 0.9, 4.0, super::sigs::BLOOD, 0.7);
    }

    // ============================================================================================ Knochenfürst

    /// Knochenwall breaking out: spikes of bone breaking up out of the ground from one end of it to the other, earth and
    /// splinters thrown up all along it.
    pub fn bone_wall(&mut self, a: Vec3, b: Vec3) {
        for k in 0..9 {
            let p = a.lerp(b, k as f32 / 8.0);
            self.after(k as f32 * 0.03, move |m| {
                let mut g = m.g();
                m.spray(&mut g, p + up(0.1), Vec3::Y, 0.3, 8.0, (5.0, 9.0), Mark::new(SHARD, p).life(0.5).size(0.08, 0.03).col(BONE).grav(-16.0));
                m.debris(&mut g, p, 3.0, 3.0, super::sigs::EARTH, 0.08);
                m.put(g);
            });
        }
        let mut g = self.g();
        for _ in 0..g.n(20.0) {
            let p = a.lerp(b, g.f()) + up(0.3);
            let life = 1.0 + 0.6 * g.f();
            self.spawn(Mark::new(PUFF, p).vel(g.v(0.6) + up(0.8)).life(life).size(0.6, 1.8).col([0.55, 0.5, 0.42]).alpha(0.4).drag(1.0));
        }
        self.put(g);
        self.flash(a.lerp(b, 0.5) + up(1.0), LinearRgba::rgb(1.6, 1.5, 1.3), 200_000.0, 12.0, 0.4);
    }

    /// Knochensturm, each frame: splinters of bone going round the hero, dust in their wake.
    pub fn bone_storm(&mut self, at: Vec3, r: f32, age: f32, dt: f32) {
        let mut g = self.g();
        for _ in 0..g.per(110.0, dt) {
            let a = g.f() * TAU;
            let rr = r * (0.35 + 0.55 * g.f());
            let p = at + Vec3::new(a.cos() * rr, 0.4 + g.f() * 1.6, a.sin() * rr);
            let tang = Vec3::new(-a.sin(), 0.0, a.cos());
            let rot = 22.0 + 10.0 * g.f();
            if g.chance(0.6) {
                self.spawn(Mark::new(STREAK, p).vel(tang * (9.0 + 3.0 * g.f())).life(0.2).size(0.05, 0.04).col(BONE).alpha(0.9).rot(rot));
            } else {
                self.spawn(Mark::new(SPARK, p).vel(tang * 8.0 + up(0.3)).life(0.25).size(0.06, 0.025).col(BONE));
            }
        }
        for _ in 0..g.per(10.0, dt) {
            let a = g.f() * TAU;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.7 + up(0.2);
            self.spawn(Mark::new(PUFF, p).vel(Vec3::new(-a.sin(), 0.2, a.cos()) * 2.0).life(0.8).size(0.4, 1.2).col([0.5, 0.46, 0.42]).alpha(0.25).drag(1.0));
        }
        if (age * 2.0).fract() < dt * 2.0 {
            self.spawn(Mark::new(GLOW, at + up(1.0)).life(0.3).size(r * 0.6, r).col(VIOLET).alpha(0.12));
        }
        self.put(g);
    }

    /// Seelenkäfig closing on a foe: a ring of violet tightening round it, a breath of shadow, splinters of bone.
    pub fn soul_cage(&mut self, at: Vec3) {
        self.shadow_burst(at + up(1.0), 0.25);
        let mut g = self.g();
        for _ in 0..g.n(24.0) {
            self.spawn(Mark::new(SHARD, at + g.disc(1.0) + up(0.2)).vel(up(3.0 + 3.0 * g.f()) + g.v(1.0)).life(0.6).size(0.06, 0.025).col(BONE).grav(-10.0));
        }
        self.put(g);
        self.ground_ring(at, 2.2, 0.8, 0.5, [0.75, 0.45, 1.0], 0.8);
    }

    // ============================================================================================ Pestsäer

    /// A puff of plague: sickly green smoke and motes, drops falling.
    pub fn plague_puff(&mut self, at: Vec3, big: f32) {
        let mut g = self.g();
        for _ in 0..g.n(8.0 + 12.0 * big) {
            let life = 1.0 + 0.8 * g.f();
            self.spawn(Mark::new(PUFF, at + g.v(0.4)).vel(g.v(1.0) + up(0.5)).life(life).size(0.5, 1.6 + big).col(PLAGUE_SMOKE).alpha(0.5).drag(1.0));
        }
        for _ in 0..g.n(16.0 + 24.0 * big) {
            let life = 0.6 + 0.6 * g.f();
            self.spawn(Mark::new(MOTE, at + g.v(0.3)).vel(g.dir() * (1.5 + 2.5 * g.f()) + up(1.0)).life(life).size(0.16, 0.04).col(PLAGUE).grav(-3.0).drag(0.6));
        }
        self.spawn(Mark::new(GLOW, at).life(0.4).size(1.2 + big, 2.0 + 2.0 * big).col(PLAGUE).alpha(0.35));
        self.put(g);
        self.flash(at, LinearRgba::rgb(1.0, 1.8, 0.3), 120_000.0 * (1.0 + big), 7.0, 0.4);
    }

    /// Pestausbruch: every plague broken open at once, each foe a fountain of it; green lines from the necromancer.
    pub fn plague_burst(&mut self, at: Vec3, hits: &[Vec3]) {
        for (i, h) in hits.iter().take(10).enumerate() {
            let p = *h;
            self.after(i as f32 * 0.04, move |m| {
                m.plague_puff(p + up(1.0), 0.6);
                let mut g = m.g();
                m.spray(&mut g, p + up(1.0), Vec3::Y, 0.4, 24.0, (4.0, 7.0), Mark::new(MOTE, p).life(1.0).size(0.12, 0.03).col(PLAGUE).grav(-9.0));
                m.put(g);
                m.stain(p, 1.1, 4.0, [0.14, 0.2, 0.04], 0.6);
            });
            if i < 6 {
                self.line(vec![at + up(1.4), (at + *h) * 0.5 + up(2.5), *h + up(1.0)], PLAGUE_LINE, 0.25, 0.4);
            }
        }
        self.plague_puff(at + up(1.2), 0.3);
        self.ground_ring(at, 0.5, 6.0, 0.5, PLAGUE, 0.5);
    }

    /// Die Große Seuche: a miasma rolling out low over the whole circle, the sickness leaping to every foe in it.
    pub fn great_plague(&mut self, at: Vec3, r: f32, spots: &[Vec3]) {
        let mut g = self.g();
        for i in 0..g.n(60.0) {
            let a = i as f32 / 60.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let life = 1.4 + 0.4 * g.f();
            self.spawn(Mark::new(PUFF, at + d + up(0.4)).vel(d * r * 0.5 + up(0.15)).life(life).size(0.7, 2.2).col(PLAGUE_SMOKE).alpha(0.3).drag(0.8));
        }
        self.put(g);
        for (i, s) in spots.iter().take(10).enumerate() {
            let p = *s;
            self.line(vec![at + up(1.6), (at + p) * 0.5 + up(3.0), p + up(1.0)], PLAGUE_LINE * 0.7, 0.2, 0.5);
            self.after(0.15 + i as f32 * 0.05, move |m| m.plague_puff(p + up(1.0), 0.35));
        }
        self.ground_ring(at, 1.0, r * 0.4, 1.2, PLAGUE, 0.6);
        self.seal(Seal::new(School::Nature, 6.0, 0.25, 1.6).on_ground().colour(PLAGUE_LINE * 0.8).sides(3.0).spin(-1.2).strength(0.8), Transform::from_translation(at));
        self.flash(at + up(2.0), LinearRgba::rgb(1.0, 2.0, 0.3), 300_000.0, 20.0, 0.6);
    }

    /// The plague leaping from a corpse to the next foes: arcs of green, a breath of it where it lands.
    pub fn plague_leap(&mut self, from: Vec3, to: &[Vec3]) {
        self.plague_puff(from, 0.5);
        for t in to {
            self.line(vec![from, (from + *t) * 0.5 + up(2.2), *t], PLAGUE_LINE, 0.35, 0.4);
            self.plague_puff(*t, 0.3);
        }
    }

    /// Ahnengeist: the ancestor's spirit coming up as golden smoke, runes and motes going up in it.
    pub fn ancestor_call(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(14.0) {
            self.spawn(Mark::new(PUFF, at + g.disc(0.7) + up(0.3)).vel(up(1.4 + g.f()) + g.v(0.3)).life(1.6).size(0.4, 1.6).col([0.75, 0.6, 0.35]).alpha(0.3).drag(0.6));
        }
        self.put(g);
        self.spirit_rise(at, School::Holy, 0.8);
        let mut g = self.g();
        for _ in 0..g.n(6.0) {
            let a = g.f() * TAU;
            self.spawn(Mark::new(RUNE, at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.8 + up(0.6)).vel(up(1.5)).life(1.2).size(0.26, 0.12).col(GOLD));
        }
        self.put(g);
    }

    /// Knochensturm called up: splinters of bone thrown up all round the necromancer and caught up into the whirl.
    pub fn bone_storm_call(&mut self, at: Vec3) {
        let mut g = self.g();
        for _ in 0..g.n(50.0) {
            let a = g.f() * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            self.spawn(Mark::new(SHARD, at + d * 0.6 + up(0.3)).vel(Vec3::new(-d.z, 0.0, d.x) * 7.0 + up(3.0 + 2.0 * g.f()) + d * 2.0).life(0.6).size(0.07, 0.03).col(BONE).grav(-6.0));
        }
        self.put(g);
        self.dust_ring(at, 3.0, 0.8);
        self.ground_ring(at, 0.5, 4.0, 0.5, [0.8, 0.65, 1.0], 0.6);
    }

    /// Seuchenkeim: a spore pod bursting on the foe: sick motes going round it, drops, a little stain at its feet.
    pub fn plague_seed_sig(&mut self, at: Vec3) {
        let mut g = self.g();
        for i in 0..g.n(30.0) {
            let t = i as f32 / 30.0;
            let a = t * TAU * 2.0;
            let p = at + Vec3::new(a.cos(), 0.0, a.sin()) * (0.9 - 0.4 * t) + up(0.3 + t * 1.6);
            self.spawn(Mark::new(MOTE, p).vel(Vec3::new(-a.sin(), 0.3, a.cos()) * 2.0).life(0.7).size(0.16, 0.04).col(PLAGUE));
        }
        for _ in 0..g.n(14.0) {
            self.spawn(Mark::new(SPARK, at + up(1.2) + g.v(0.4)).vel(g.v(1.0)).life(0.8).size(0.05, 0.025).col([0.6, 0.9, 0.15]).grav(-9.0));
        }
        self.put(g);
        self.plague_puff(at + up(0.9), 0.5);
        self.ground_ring(at, 0.3, 2.2, 0.6, PLAGUE, 0.7);
        self.stain(at, 1.0, 5.0, [0.2, 0.28, 0.05], 0.6);
    }
}
