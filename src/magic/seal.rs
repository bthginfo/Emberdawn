//! Seals: the circle a spell writes (see `assets/shaders/paint/seal.wesl`). A seal is an entity, so it can be put
//! where a spell is (before the hands, under the feet, at the place a spell will fall, in the sky above it) and
//! carried with whoever casts it; all of them are drawn as one mesh. One on the ground lies over the land as a sheet,
//! following its rise and fall, so that it is never half under a slope.

use super::{MagicMeshes, Verts};
use crate::data::School;
use crate::states::AppState;
use crate::world::terrain::Terrain;
use bevy::prelude::*;

#[derive(Component, Clone, Debug)]
pub struct Seal {
    /// how far across, from the middle to the rim
    pub radius: f32,
    /// its colour (brighter than white)
    pub col: Vec3,
    /// how many corners its figure has
    pub sides: f32,
    /// which of the circles it is (see [`style`])
    pub style: u8,
    /// how fast its parts turn
    pub spin: f32,
    pub turn0: f32,
    /// how long it takes to write (seconds)
    pub write: f32,
    pub t: f32,
    /// how long it lasts in all (it fades out over its last `fade` seconds)
    pub life: f32,
    pub fade: f32,
    pub strength: f32,
    /// it lies on the land
    pub ground: bool,
    /// how far across it grows to over its life (none: it keeps its radius)
    pub grow_to: Option<f32>,
    /// when it flared (it is at its brightest just as it is let go)
    flare_at: Option<f32>,
}

impl Seal {
    pub fn new(school: School, radius: f32, write: f32, life: f32) -> Self {
        Self {
            radius,
            col: col(school),
            sides: sides(school),
            style: style::SIGIL,
            spin: 0.55,
            turn0: 0.0,
            write: write.max(0.05),
            t: 0.0,
            life,
            fade: 0.35,
            strength: 1.0,
            ground: false,
            grow_to: None,
            flare_at: None,
        }
    }
    pub fn on_ground(mut self) -> Self {
        self.ground = true;
        self
    }
    pub fn spin(mut self, s: f32) -> Self {
        self.spin = s;
        self
    }
    pub fn sides(mut self, n: f32) -> Self {
        self.sides = n;
        self
    }
    /// Which circle it is written as (one of [`style`]).
    pub fn style(mut self, s: u8) -> Self {
        self.style = s;
        self
    }
    pub fn strength(mut self, s: f32) -> Self {
        self.strength = s;
        self
    }
    pub fn colour(mut self, c: Vec3) -> Self {
        self.col = c;
        self
    }
    pub fn fade(mut self, f: f32) -> Self {
        self.fade = f;
        self
    }
    /// It grows to this radius over its life, quickly at first.
    pub fn grow(mut self, to: f32) -> Self {
        self.grow_to = Some(to);
        self
    }
    /// How far across it is now.
    fn radius_now(&self) -> f32 {
        match self.grow_to {
            Some(to) => {
                let k = (self.t / self.life.max(1e-3)).clamp(0.0, 1.0);
                self.radius + (to - self.radius) * (1.0 - (1.0 - k) * (1.0 - k))
            }
            None => self.radius,
        }
    }
    /// Let go of it: it flares and fades.
    pub fn release(&mut self) {
        if self.flare_at.is_none() {
            self.flare_at = Some(self.t);
            self.life = self.life.min(self.t + self.fade);
        }
    }
    fn power(&self) -> f32 {
        let fade_in = (self.t / 0.12).min(1.0);
        let fade_out = ((self.life - self.t) / self.fade.max(1e-3)).clamp(0.0, 1.0);
        let flare = self.flare_at.map(|f| 0.9 * (-(self.t - f) * 9.0).exp()).unwrap_or(0.0);
        self.strength * fade_in * fade_out.powf(0.7) * (1.0 + flare)
    }
}

/// The circles a spell can write (see `seal.wesl`): all of them one design drawn differently, so that a spell's
/// circle says which spell it is before it goes.
pub mod style {
    /// the full seal: dial, runes, the figure and its star, the rosette, the heart
    pub const SIGIL: u8 = 0;
    /// a ring of runes and little else
    pub const RUNES: u8 = 1;
    /// the figure alone: its star, a roundel at each corner, a double rim
    pub const STAR: u8 = 2;
    /// a clock face: the hours, the minutes, two hands going round
    pub const CLOCK: u8 = 3;
    /// rings within rings, wavering, like the rings of a tree or the ripples on water
    pub const RIPPLE: u8 = 4;
    /// a sun: rays about a ring of runes
    pub const SUN: u8 = 5;
    /// a crescent moon among small stars
    pub const MOON: u8 = 6;
    /// three claw marks torn across a rim
    pub const CLAW: u8 = 7;
}

/// The colour a school's seals are written in.
pub fn col(s: School) -> Vec3 {
    match s {
        School::Fire => Vec3::new(1.5, 0.42, 0.07),
        School::Frost => Vec3::new(0.4, 0.95, 1.8),
        School::Arcane => Vec3::new(1.15, 0.45, 1.8),
        School::Nature => Vec3::new(0.55, 1.45, 0.3),
        School::Shadow => Vec3::new(0.9, 0.22, 1.4),
        School::Holy => Vec3::new(1.55, 1.2, 0.5),
        School::Physical => Vec3::new(1.4, 1.05, 0.65),
    }
}

pub fn sides(s: School) -> f32 {
    match s {
        School::Fire => 3.0,
        School::Frost => 6.0,
        School::Arcane => 5.0,
        School::Nature => 4.0,
        School::Shadow => 7.0,
        School::Holy => 8.0,
        School::Physical => 4.0,
    }
}

/// A seal, at a place (and turned as `tf` is: a seal lies in its local XY plane, facing along local Z), or carried by
/// `parent`.
pub fn spawn(commands: &mut Commands, seal: Seal, tf: Transform, parent: Option<Entity>) -> Entity {
    let e = commands.spawn((seal, tf, Visibility::default(), DespawnOnExit(AppState::Playing))).id();
    if let Some(p) = parent {
        commands.entity(p).add_child(e);
    }
    e
}

/// A seal lying on the land, at `at`.
pub fn ground(commands: &mut Commands, at: Vec3, school: School, radius: f32, write: f32, life: f32) -> Entity {
    spawn(commands, Seal::new(school, radius, write, life).on_ground(), Transform::from_translation(at), None)
}

/// Let a seal go (it flares and fades), if it is still there.
pub fn release(commands: &mut Commands, e: Entity) {
    commands.queue(move |w: &mut World| {
        if let Ok(mut em) = w.get_entity_mut(e) {
            if let Some(mut s) = em.get_mut::<Seal>() {
                s.release();
            }
        }
    });
}

pub fn tick_seals(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Seal)>) {
    let dt = time.delta_secs();
    for (e, mut s) in &mut q {
        s.t += dt;
        if s.t >= s.life {
            commands.entity(e).try_despawn();
        }
    }
}

#[derive(Resource, Default)]
pub struct SealScratch(Verts);

const GRID: usize = 10;

pub fn write_seals(
    q: Query<(&Seal, &GlobalTransform, Option<&InheritedVisibility>)>,
    mm: Option<Res<MagicMeshes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vis: Query<&mut Visibility>,
    terrain: Option<Res<Terrain>>,
    mut scratch: ResMut<SealScratch>,
    fx: Res<super::MagicFx>,
) {
    let Some(mm) = mm else { return };
    let Ok(mut v) = vis.get_mut(mm.seals.0) else { return };
    let out = &mut scratch.0;
    out.clear();
    for (s, gt, iv) in &q {
        if iv.is_some_and(|v| !v.get()) {
            continue;
        }
        let power = s.power();
        if power <= 0.002 {
            continue;
        }
        let written = (s.t / s.write).clamp(0.0, 1.0);
        let radius = s.radius_now();
        let a = [s.col.x, s.col.y, s.col.z, s.sides + s.style as f32 * 100.0];
        let b = [s.turn0 + s.t * s.spin, written, power.min(2.0), if s.ground { 1.0 } else { 0.0 }];
        let c = gt.translation();
        let base = out.pos.len() as u32;
        if s.ground {
            // a sheet over the land
            for j in 0..=GRID {
                for i in 0..=GRID {
                    let u = i as f32 / GRID as f32 * 2.0 - 1.0;
                    let w = j as f32 / GRID as f32 * 2.0 - 1.0;
                    let x = c.x + u * radius;
                    let z = c.z - w * radius;
                    let y = terrain.as_ref().map(|t| t.height(x, z)).filter(|_| c.x < 1200.0).unwrap_or(c.y).max(c.y - 3.0) + 0.09;
                    out.pos.push([x, y, z]);
                    out.uv.push([u, w]);
                    out.a.push(a);
                    out.b.push(b);
                }
            }
            let row = GRID as u32 + 1;
            for j in 0..GRID as u32 {
                for i in 0..GRID as u32 {
                    let k = base + j * row + i;
                    out.idx.extend_from_slice(&[k, k + 1, k + row + 1, k, k + row + 1, k + row]);
                }
            }
        } else {
            let (_, rot, _) = gt.to_scale_rotation_translation();
            let ux = rot * Vec3::X * radius;
            let uy = rot * Vec3::Y * radius;
            for (u, w) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                out.pos.push((c + ux * u + uy * w).to_array());
                out.uv.push([u, w]);
                out.a.push(a);
                out.b.push(b);
            }
            out.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    if out.idx.is_empty() && fx.warm > 0 {
        super::speck(out, false);
    }
    if out.idx.is_empty() {
        if *v != Visibility::Hidden {
            *v = Visibility::Hidden;
        }
        return;
    }
    if let Some(mut mesh) = meshes.get_mut(&mm.seals.1) {
        out.write(&mut mesh, &mut v);
    }
}
