//! The magic seen in the air, after Small Magic by Patch (<https://patch.gg/play/blendi/small-magic>, MIT licence,
//! version 2.2.1; see `CREDITS.md`).
//!
//! Every spell is drawn from four things, each of them one mesh written again each frame there is any of it:
//! - **marks** ([`Mark`]): flames, sparks, smoke and mist, motes of light, torn leaves, streaks of wind, glows and
//!   runes adrift, each a small mark facing the eye. Light (flames, sparks, motes, streaks, glows, runes) is added to
//!   what is behind it; smoke and leaves cover it. Some lie flat on the ground instead: a ring going out, a pool of
//!   light, a stain, a glowing crack. Thousands at once cost next to nothing: they are not entities, only rows in a
//!   pool, moved on the CPU and drawn in one call per pool.
//! - **seals** ([`seal::Seal`]): the circle a spell writes before the hands, on the ground or in the sky, from the
//!   rim inward, its parts turning against one another.
//! - **strokes** ([`bolt`]): lightning that breaks its way through the air, strikes, gutters and strikes again; and
//!   the arcs that crawl over whoever it struck and run out along the ground from where it earthed.
//! - **recipes** ([`spells`], [`specfx`]): what each school and each spell is made of, out of the three above; and
//!   [`sigs`], each ability's own signature: how it is gathered at the hands, what circle it writes, how it flies,
//!   how it lands, so that no two spells look alike. A recipe can also ask for more of itself a moment later
//!   ([`MagicFx::after`]): an echo, a second blast, a crack running out along the ground.

pub mod arcana;
pub mod ascfx;
pub mod bolt;
pub mod seal;
pub mod sigs;
pub mod endfx;
pub mod specfx;
pub mod spells;

use crate::settings::{Quality, Settings};
use crate::states::AppState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::ImageSampler;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, TextureDimension, TextureFormat, VertexFormat};
use bevy::shader::ShaderRef;

pub const FX_A: MeshVertexAttribute = MeshVertexAttribute::new("FxA", 711_000_001, VertexFormat::Float32x4);
pub const FX_B: MeshVertexAttribute = MeshVertexAttribute::new("FxB", 711_000_002, VertexFormat::Float32x4);
pub const FX_C: MeshVertexAttribute = MeshVertexAttribute::new("FxC", 711_000_003, VertexFormat::Float32x4);

// ------------------------------------------------------------------------------------------------ marks

/// What a mark is (see `assets/shaders/paint/fx.wesl`).
pub mod kind {
    pub const FLAME: u8 = 0;
    pub const SPARK: u8 = 1;
    pub const PUFF: u8 = 2;
    pub const MOTE: u8 = 3;
    pub const LEAF: u8 = 4;
    pub const STREAK: u8 = 5;
    pub const GLOW: u8 = 6;
    pub const RUNE: u8 = 7;
    pub const SHARD: u8 = 8;
    /// (these lie flat on the ground, their size their radius)
    pub const RING: u8 = 9;
    pub const POOL: u8 = 10;
    pub const STAIN: u8 = 11;
    /// (its length is its turn, as a streak's)
    pub const CRACK: u8 = 12;
}

/// One mark, to be spawned: a builder, so a recipe reads like Small Magic's `fx.spawn({ ... })`.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub kind: u8,
    pub p: Vec3,
    pub v: Vec3,
    pub life: f32,
    pub size: (f32, f32),
    pub col: [f32; 3],
    pub alpha: f32,
    pub rot: Option<f32>,
    pub spin: f32,
    pub drag: f32,
    pub grav: f32,
    pub wind: f32,
}

impl Mark {
    pub fn new(kind: u8, p: Vec3) -> Self {
        Self { kind, p, v: Vec3::ZERO, life: 1.0, size: (0.3, 0.3), col: [1.0; 3], alpha: 1.0, rot: None, spin: 0.0, drag: 0.0, grav: 0.0, wind: 0.0 }
    }
    pub fn vel(mut self, v: Vec3) -> Self {
        self.v = v;
        self
    }
    pub fn life(mut self, l: f32) -> Self {
        self.life = l;
        self
    }
    pub fn size(mut self, a: f32, b: f32) -> Self {
        self.size = (a, b);
        self
    }
    pub fn col(mut self, c: [f32; 3]) -> Self {
        self.col = c;
        self
    }
    pub fn alpha(mut self, a: f32) -> Self {
        self.alpha = a;
        self
    }
    /// its turn (for a streak: how long it is)
    pub fn rot(mut self, r: f32) -> Self {
        self.rot = Some(r);
        self
    }
    pub fn spin(mut self, s: f32) -> Self {
        self.spin = s;
        self
    }
    pub fn drag(mut self, d: f32) -> Self {
        self.drag = d;
        self
    }
    pub fn grav(mut self, g: f32) -> Self {
        self.grav = g;
        self
    }
    pub fn wind(mut self, w: f32) -> Self {
        self.wind = w;
        self
    }
}

#[derive(Clone, Copy)]
struct Live {
    p: Vec3,
    v: Vec3,
    life: f32,
    max: f32,
    s0: f32,
    s1: f32,
    col: [f32; 4],
    kind: f32,
    seed: f32,
    rot: f32,
    spin: f32,
    drag: f32,
    grav: f32,
    wind: f32,
}

/// A place marks are drawn to (Evocation draws the air's light into the caster).
#[derive(Clone, Copy, Debug)]
pub struct Attract {
    pub at: Vec3,
    pub pull: f32,
    pub swirl: f32,
    pub kill: f32,
    pub range: f32,
}

#[derive(Default)]
struct Pool {
    live: Vec<Live>,
    cap: usize,
}

impl Pool {
    fn add(&mut self, m: &Mark, seed: f32, rot: f32) {
        if self.live.len() >= self.cap {
            return;
        }
        self.live.push(Live {
            p: m.p,
            v: m.v,
            life: 0.0,
            max: m.life.max(1e-3),
            s0: m.size.0,
            s1: m.size.1,
            col: [m.col[0], m.col[1], m.col[2], m.alpha],
            kind: m.kind as f32,
            seed,
            rot: m.rot.unwrap_or(rot),
            spin: m.spin,
            drag: m.drag,
            grav: m.grav,
            wind: m.wind,
        });
    }

    fn update(&mut self, dt: f32, wx: f32, wz: f32, att: Option<Attract>) {
        let mut i = 0;
        while i < self.live.len() {
            let m = &mut self.live[i];
            m.life += dt;
            if m.life >= m.max {
                self.live.swap_remove(i);
                continue;
            }
            if let Some(a) = att {
                let d = a.at - m.p;
                let r = d.length();
                if r < a.kill {
                    m.life = m.max;
                } else if r < a.range {
                    let g = a.pull * dt / (1.0 + r * 0.12) / r;
                    let slow = (-0.9 * dt).exp();
                    m.v = Vec3::new(m.v.x * slow + (d.x + d.z * a.swirl) * g, m.v.y * slow + d.y * g, m.v.z * slow + (d.z - d.x * a.swirl) * g);
                }
            }
            let k = (-m.drag * dt).exp();
            m.v = Vec3::new(m.v.x * k + wx * m.wind * dt, m.v.y * k + m.grav * dt, m.v.z * k + wz * m.wind * dt);
            m.p += m.v * dt;
            m.rot += m.spin * dt;
            i += 1;
        }
    }
}

/// Chance, for a recipe (a copy is taken out of [`MagicFx`] for each, so that a recipe can spawn as it rolls).
#[derive(Clone, Copy, Debug)]
pub struct G {
    s: u32,
    /// how much of a recipe is drawn, by the quality chosen
    pub q: f32,
}

impl G {
    pub fn new(seed: u32) -> Self {
        Self { s: seed | 1, q: 1.0 }
    }
    pub fn u(&mut self) -> u32 {
        let mut x = self.s;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.s = x;
        x
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16_777_216.0
    }
    /// -a..a
    pub fn r(&mut self, a: f32) -> f32 {
        (self.f() - 0.5) * 2.0 * a
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    /// How many of `n` to make, by the quality chosen (the fraction left over made by chance).
    pub fn n(&mut self, n: f32) -> u32 {
        let x = (n * self.q).max(0.0);
        x.floor() as u32 + u32::from(self.f() < x.fract())
    }
    /// How many of a rate (per second) to make in `dt`.
    pub fn per(&mut self, rate: f32, dt: f32) -> u32 {
        self.n(rate * dt)
    }
    /// -a..a on each axis
    pub fn v(&mut self, a: f32) -> Vec3 {
        Vec3::new(self.r(a), self.r(a), self.r(a))
    }
    /// a way round, on the level
    pub fn dir(&mut self) -> Vec3 {
        let a = self.f() * std::f32::consts::TAU;
        Vec3::new(a.cos(), 0.0, a.sin())
    }
    /// a place in a disc of radius r, on the level
    pub fn disc(&mut self, r: f32) -> Vec3 {
        self.dir() * self.f().sqrt() * r
    }
    pub fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.f() * xs.len() as f32) as usize % xs.len()]
    }
}

/// Everything magical in the air, and the means to make more of it.
#[derive(Resource)]
pub struct MagicFx {
    light: Pool,
    soft: Pool,
    pub(crate) g: G,
    seed: u32,
    /// (how much of a recipe is drawn, by the quality chosen: 0.45 to 1)
    pub q: f32,
    pub attract: Option<Attract>,
    pub(crate) strokes: Vec<bolt::Stroke>,
    /// point lights asked for this frame (where, colour, intensity, range, how long)
    pub(crate) flashes: Vec<(Vec3, LinearRgba, f32, f32, f32)>,
    pub(crate) shake: f32,
    pub(crate) land: Vec<(Vec3, f32, crate::data::School, f32)>,
    pub(crate) seals: Vec<(seal::Seal, Transform)>,
    /// frames left in which each mesh is drawn even when empty (an invisible speck), so that its pipelines are made
    /// while the world loads and not at the first spell
    pub(crate) warm: u32,
    /// the lines bolts in flight draw behind them this frame: (the way they came, oldest first; colour; how wide)
    pub(crate) tracers: Vec<(Vec<Vec3>, Vec3, f32)>,
    /// what recipes asked for later: (seconds until, what)
    later: Vec<(f32, Later)>,
    /// land grown lush (where, how far, how long)
    pub(crate) grow: Vec<(Vec3, f32, f32)>,
    /// lines of light that stay a while (a beam, a thread): (the way they go, colour, how wide, seconds left, in all)
    pub(crate) lines: Vec<(Vec<Vec3>, Vec3, f32, f32, f32)>,
    /// where the last beast was being called from, and which way the caller faced (its run sets off that way)
    pub(crate) aim: Option<(Vec3, Vec3)>,
    pub(crate) forms: Vec<arcana::Form>,
}

/// Something a recipe asked to happen a moment later.
pub type Later = Box<dyn FnOnce(&mut MagicFx) + Send + Sync>;

impl Default for MagicFx {
    fn default() -> Self {
        Self {
            light: Pool { live: Vec::new(), cap: 4000 },
            soft: Pool { live: Vec::new(), cap: 1400 },
            g: G::new(0x5ea1),
            seed: 0x9e37_79b9,
            q: 1.0,
            attract: None,
            strokes: Vec::new(),
            flashes: Vec::new(),
            shake: 0.0,
            land: Vec::new(),
            seals: Vec::new(),
            warm: 0,
            tracers: Vec::new(),
            later: Vec::new(),
            grow: Vec::new(),
            lines: Vec::new(),
            aim: None,
            forms: Vec::new(),
        }
    }
}

impl MagicFx {
    /// A copy of the chance, for a recipe; give it back with [`MagicFx::put`]. (A recipe draws less when the air is
    /// already full: a great spell does not leave the next nothing to be made of.)
    pub fn g(&mut self) -> G {
        self.g.q = self.q * self.room();
        self.g
    }
    /// How much room there is in the air for more, 0.3 (crowded) to 1.
    pub fn room(&self) -> f32 {
        let full = self.light.live.len() as f32 / self.light.cap.max(1) as f32;
        ((1.0 - full) * 1.7).clamp(0.3, 1.0)
    }
    /// Do this `secs` from now (a second blast, an echo, a crack running on).
    pub fn after(&mut self, secs: f32, f: impl FnOnce(&mut MagicFx) + Send + Sync + 'static) {
        if self.later.len() < 256 {
            self.later.push((secs, Box::new(f)));
        }
    }
    /// A line of light along `pts` that stays `secs`, thinning and fading as it goes (a beam out of the sky, a thread
    /// from one to another). (The lines bolts draw behind them are made anew each frame; this one is kept.)
    pub fn line(&mut self, pts: Vec<Vec3>, col: Vec3, wide: f32, secs: f32) {
        if self.lines.len() < 32 && pts.len() >= 2 {
            self.lines.push((pts, col, wide, secs, secs.max(1e-3)));
        }
    }
    /// The land grown lush and tall here, for a while (the wild's magic).
    pub fn grow_land(&mut self, at: Vec3, radius: f32, secs: f32) {
        self.grow.push((at, radius, secs));
    }
    pub fn put(&mut self, g: G) {
        self.g = g;
    }
    /// One mark.
    pub fn spawn(&mut self, m: Mark) {
        self.seed = self.seed.wrapping_mul(747796405).wrapping_add(2891336453);
        let h = (self.seed ^ (self.seed >> 15)).wrapping_mul(0x2c1b3c6d);
        let seed = (h >> 8) as f32 / 16_777_216.0;
        let rot = (((h << 7) >> 8) as f32 / 16_777_216.0 - 0.5) * 0.6;
        if m.kind == kind::PUFF || m.kind == kind::LEAF || m.kind == kind::STAIN {
            self.soft.add(&m, seed, rot);
        } else {
            self.light.add(&m, seed, rot);
        }
    }
    /// A seal (spawned at the end of the frame).
    pub fn seal(&mut self, s: seal::Seal, tf: Transform) {
        self.seals.push((s, tf));
    }
    pub fn count(&self) -> usize {
        self.light.live.len() + self.soft.live.len()
    }
    /// How many marks there are of light, and of smoke and leaves.
    pub fn counts(&self) -> (usize, usize) {
        (self.light.live.len(), self.soft.live.len())
    }
    /// A light that flares and fades.
    pub fn flash(&mut self, at: Vec3, col: LinearRgba, intensity: f32, range: f32, secs: f32) {
        self.flashes.push((at, col, intensity, range, secs));
    }
    pub fn shake(&mut self, t: f32) {
        self.shake += t;
    }
    /// Scorch or rime the land, and send a ring through the grass.
    pub fn mark_land(&mut self, at: Vec3, radius: f32, school: crate::data::School, scale: f32) {
        self.land.push((at, radius, school, scale));
    }
    pub fn clear(&mut self) {
        self.light.live.clear();
        self.soft.live.clear();
        self.strokes.clear();
        self.seals.clear();
        self.flashes.clear();
        self.attract = None;
        self.later.clear();
        self.grow.clear();
        self.lines.clear();
        self.forms.clear();
    }
}

/// Do something with the magic in the air, from wherever there are only `Commands`.
pub fn with(commands: &mut Commands, f: impl FnOnce(&mut MagicFx) + Send + 'static) {
    commands.queue(move |w: &mut World| {
        if let Some(mut m) = w.get_resource_mut::<MagicFx>() {
            f(&mut m);
        }
    });
}

/// As [`with`], with the height of the ground at a place to hand (the land's, or, where that is far from `near`'s,
/// as in a dungeon's halls, `near`'s own): for what stands on the ground (spires, crowns, arms).
pub fn with_ground(commands: &mut Commands, near: Vec3, f: impl FnOnce(&mut MagicFx, &dyn Fn(Vec3) -> f32) + Send + 'static) {
    commands.queue(move |w: &mut World| {
        if !w.contains_resource::<MagicFx>() {
            return;
        }
        w.resource_scope::<MagicFx, _>(|w, mut m| {
            let terrain = w.get_resource::<crate::world::terrain::Terrain>();
            let ground = |p: Vec3| match terrain {
                Some(t) => {
                    let h = crate::world::terrain::ground_height(t, p.x, p.z);
                    if (h - near.y).abs() < 2.5 { h } else { near.y }
                }
                None => near.y,
            };
            f(&mut m, &ground);
        });
    });
}

// ------------------------------------------------------------------------------------------------ materials

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct FxU {
    pub mode: Vec4,
}

/// A pool of marks: `mode.x` 0 for light, 1 for smoke and leaves.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FxMat {
    #[uniform(0)]
    pub u: FxU,
    #[texture(1)]
    #[sampler(2)]
    pub runes: Handle<Image>,
}

impl Material for FxMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/fx.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/fx.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        // (drawn after every other see-through thing: smoke first, the light last)
        if self.u.mode.x > 0.5 { 1000.0 } else { 4000.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_p: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _k: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            FX_A.at_shader_location(8),
            FX_B.at_shader_location(9),
            FX_C.at_shader_location(10),
        ])?;
        d.vertex.buffers = vec![vl];
        d.primitive.cull_mode = None;
        Ok(())
    }
}

/// The seals.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SealMat {
    #[uniform(0)]
    pub u: FxU,
    #[texture(1)]
    #[sampler(2)]
    pub runes: Handle<Image>,
}

impl Material for SealMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/seal.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/seal.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        2000.0
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_p: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _k: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            FX_A.at_shader_location(8),
            FX_B.at_shader_location(9),
        ])?;
        d.vertex.buffers = vec![vl];
        d.primitive.cull_mode = None;
        Ok(())
    }
}

/// The strokes.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct BoltMat {
    #[uniform(0)]
    pub u: FxU,
}

impl Material for BoltMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/bolt.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/bolt.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        3000.0
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(_p: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _k: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            FX_A.at_shader_location(8),
            FX_B.at_shader_location(9),
        ])?;
        d.vertex.buffers = vec![vl];
        d.primitive.cull_mode = None;
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------ the runes

/// This world's own letters, 32 of them in an 8 × 4 atlas of 64 px cells: every one a stave with strokes off it
/// (Small Magic's standing-stone runes, drawn here instead of on a canvas).
fn rune_atlas() -> Image {
    let (w, h) = (512usize, 256usize);
    let mut px = vec![0f32; w * h];
    let mut rng = crate::util::Rng::new(77);
    for k in 0..32usize {
        let (ox, oy) = ((k % 8) as f32 * 64.0, (k / 8) as f32 * 64.0);
        let p = |c: i32, r: i32| Vec2::new(ox + 20.0 + c as f32 * 12.0, oy + 10.0 + r as f32 * 11.0);
        let mut lines: Vec<(Vec2, Vec2)> = Vec::new();
        let mut dots: Vec<Vec2> = Vec::new();
        let stave = (rng.f() * 3.0) as i32;
        if rng.f() < 0.85 {
            lines.push((p(stave, 0), p(stave, 4)));
        }
        let strokes = 2 + (rng.f() * 2.0) as i32;
        for _ in 0..strokes {
            let r0 = (rng.f() * 4.0) as i32;
            let c1 = (stave + 1 + (rng.f() * 2.0) as i32) % 3;
            let sgn = if rng.f() < 0.5 { 1 } else { -1 };
            let r1 = (r0 + sgn * (1 + (rng.f() * 2.0) as i32)).clamp(0, 4);
            lines.push((p(stave, r0), p(c1, r1)));
            if rng.f() < 0.35 {
                lines.push((p(c1, r1), p(stave, (r1 + 1).min(4))));
            }
        }
        if rng.f() < 0.3 {
            dots.push(p((rng.f() * 3.0) as i32, (rng.f() * 5.0) as i32));
        }
        for y in (oy as usize)..(oy as usize + 64) {
            for x in (ox as usize)..(ox as usize + 64) {
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let mut v: f32 = 0.0;
                for (a, b) in &lines {
                    let ab = *b - *a;
                    let t = ((q - *a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    let d = (q - (*a + ab * t)).length();
                    v = v.max((2.25 + 0.5 - d).clamp(0.0, 1.0));
                }
                for c in &dots {
                    v = v.max((3.2 + 0.5 - (q - *c).length()).clamp(0.0, 1.0));
                }
                px[y * w + x] = v;
            }
        }
    }
    let data: Vec<u8> = px.iter().map(|v| (v * 255.0) as u8).collect();
    let mut img = Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

// ------------------------------------------------------------------------------------------------ the meshes

#[derive(Resource)]
pub struct MagicMeshes {
    light: (Entity, Handle<Mesh>),
    soft: (Entity, Handle<Mesh>),
    pub(crate) seals: (Entity, Handle<Mesh>),
    pub(crate) bolts: (Entity, Handle<Mesh>),
    pub runes: Handle<Image>,
}

fn empty_mesh(with_c: bool) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 4]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 4]);
    m.insert_attribute(FX_A, vec![[0.0f32; 4]; 4]);
    m.insert_attribute(FX_B, vec![[0.0f32; 4]; 4]);
    if with_c {
        m.insert_attribute(FX_C, vec![[0.0f32; 4]; 4]);
    }
    m.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    m
}

fn setup_magic(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut fx_mats: ResMut<Assets<FxMat>>,
    mut seal_mats: ResMut<Assets<SealMat>>,
    mut bolt_mats: ResMut<Assets<BoltMat>>,
) {
    let runes = images.add(rune_atlas());
    let spawn = |mesh: Handle<Mesh>, commands: &mut Commands| -> Entity {
        commands.spawn((Mesh3d(mesh), Transform::IDENTITY, Visibility::Hidden, NoFrustumCulling, NotShadowCaster)).id()
    };
    let lm = meshes.add(empty_mesh(true));
    let sm = meshes.add(empty_mesh(true));
    let gm = meshes.add(empty_mesh(false));
    let bm = meshes.add(empty_mesh(false));
    let le = spawn(lm.clone(), &mut commands);
    let se = spawn(sm.clone(), &mut commands);
    let ge = spawn(gm.clone(), &mut commands);
    let be = spawn(bm.clone(), &mut commands);
    commands.entity(le).try_insert(MeshMaterial3d(fx_mats.add(FxMat { u: FxU { mode: Vec4::ZERO }, runes: runes.clone() })));
    commands.entity(se).try_insert(MeshMaterial3d(fx_mats.add(FxMat { u: FxU { mode: Vec4::X }, runes: runes.clone() })));
    commands.entity(ge).try_insert(MeshMaterial3d(seal_mats.add(SealMat { u: FxU::default(), runes: runes.clone() })));
    commands.entity(be).try_insert(MeshMaterial3d(bolt_mats.add(BoltMat { u: FxU::default() })));
    commands.insert_resource(MagicMeshes { light: (le, lm), soft: (se, sm), seals: (ge, gm), bolts: (be, bm), runes });
}

/// Vertex data, written into a mesh's own buffers (kept from frame to frame, so nothing is allocated).
#[derive(Default)]
pub(crate) struct Verts {
    pub pos: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub a: Vec<[f32; 4]>,
    pub b: Vec<[f32; 4]>,
    pub c: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

impl Verts {
    pub fn clear(&mut self) {
        self.pos.clear();
        self.uv.clear();
        self.a.clear();
        self.b.clear();
        self.c.clear();
        self.idx.clear();
    }
    /// Into a mesh (and the mesh shown); or, when there is nothing, the mesh hidden.
    pub fn write(&mut self, mesh: &mut Mesh, vis: &mut Visibility) {
        if self.idx.is_empty() {
            *vis = Visibility::Hidden;
            return;
        }
        *vis = Visibility::Visible;
        fn put<T: Copy>(dst: Option<&mut VertexAttributeValues>, src: &[T], f: impl Fn(&mut VertexAttributeValues) -> Option<&mut Vec<T>>) {
            if let Some(d) = dst {
                if let Some(v) = f(d) {
                    v.clear();
                    v.extend_from_slice(src);
                }
            }
        }
        put(mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION), &self.pos, |d| if let VertexAttributeValues::Float32x3(v) = d { Some(v) } else { None });
        put(mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0), &self.uv, |d| if let VertexAttributeValues::Float32x2(v) = d { Some(v) } else { None });
        put(mesh.attribute_mut(FX_A), &self.a, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
        put(mesh.attribute_mut(FX_B), &self.b, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
        if !self.c.is_empty() {
            put(mesh.attribute_mut(FX_C), &self.c, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
        }
        if let Some(Indices::U32(v)) = mesh.indices_mut() {
            v.clear();
            v.extend_from_slice(&self.idx);
        }
    }
}

#[derive(Resource, Default)]
struct Scratch {
    light: Verts,
    soft: Verts,
}

const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// An invisible speck: one quad of no size, far below the world.
pub(crate) fn speck(out: &mut Verts, with_c: bool) {
    let b = out.pos.len() as u32;
    for c in CORNERS {
        out.pos.push([0.0, -1.0e5, 0.0]);
        out.uv.push(c);
        out.a.push([0.0, 0.5, 0.0, 6.0]);
        out.b.push([0.0; 4]);
        if with_c {
            out.c.push([0.0; 4]);
        }
    }
    out.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
}

fn write_marks(pool: &Pool, out: &mut Verts) {
    out.clear();
    // (written in blocks of 64, so that the mesh changes size seldom; what is left over is nothing, drawn nowhere)
    let n = pool.live.len().div_ceil(64) * 64;
    for (i, m) in pool.live.iter().enumerate() {
        let t = m.life / m.max;
        let size = m.s0 + (m.s1 - m.s0) * t;
        for c in CORNERS {
            out.pos.push(m.p.to_array());
            out.uv.push(c);
            out.a.push([size, t, m.seed, m.kind]);
            out.b.push(m.col);
            out.c.push([m.v.x, m.v.y, m.v.z, m.rot]);
        }
        let b = i as u32 * 4;
        out.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    for i in pool.live.len()..n {
        for c in CORNERS {
            out.pos.push([0.0, -1.0e5, 0.0]);
            out.uv.push(c);
            out.a.push([0.0, 0.5, 0.0, 6.0]);
            out.b.push([0.0; 4]);
            out.c.push([0.0; 4]);
        }
        let b = i as u32 * 4;
        out.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}

#[derive(Component)]
struct MagicLight {
    t: f32,
    max: f32,
    intensity: f32,
}

#[allow(clippy::too_many_arguments)]
fn update_magic(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<Settings>,
    mut fx: ResMut<MagicFx>,
    land: Option<Res<crate::paint::LandFx>>,
    mm: Option<Res<MagicMeshes>>,
    mut scratch: ResMut<Scratch>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vis: Query<&mut Visibility>,
    mut lights: Query<(Entity, &mut MagicLight, &mut PointLight)>,
    mut shake: ResMut<crate::vfx::Shake>,
) {
    let Some(mm) = mm else { return };
    let dt = time.delta_secs();
    let (q, light_cap, soft_cap) = match settings.quality {
        Quality::Low => (0.45, 1600, 500),
        Quality::Medium => (0.7, 2600, 900),
        Quality::High => (1.0, 4000, 1400),
    };
    fx.q = q;
    fx.light.cap = light_cap;
    fx.soft.cap = soft_cap;
    let w = land.map(|l| l.wind).unwrap_or(Vec3::new(0.86, 0.5, 0.55));
    let (wx, wz) = (w.x * w.z * 6.0, w.y * w.z * 6.0);
    let att = fx.attract;
    fx.light.update(dt, wx, wz, att);
    fx.soft.update(dt, wx, wz, att);
    fx.attract = None;

    // what recipes asked for a moment ago (in the order asked; more may be asked for meanwhile)
    if !fx.later.is_empty() {
        let mut due = Vec::new();
        for (t, f) in std::mem::take(&mut fx.later) {
            if t - dt <= 0.0 {
                due.push(f);
            } else {
                fx.later.push((t - dt, f));
            }
        }
        for f in due {
            f(&mut fx);
        }
    }

    // the lights it asked for
    let mut n_lights = lights.iter().count();
    for (at, col, intensity, range, secs) in std::mem::take(&mut fx.flashes) {
        if n_lights >= 6 {
            break;
        }
        n_lights += 1;
        let m = col.red.max(col.green).max(col.blue).max(1e-3);
        commands.spawn((
            PointLight { color: Color::LinearRgba(LinearRgba::rgb(col.red / m, col.green / m, col.blue / m)), intensity, range, shadow_maps_enabled: false, ..default() },
            Transform::from_translation(at),
            MagicLight { t: 0.0, max: secs, intensity },
            DespawnOnExit(AppState::Playing),
        ));
    }
    for (e, mut l, mut pl) in &mut lights {
        l.t += dt;
        if l.t >= l.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let k = 1.0 - l.t / l.max;
        pl.intensity = l.intensity * k * k;
    }
    if fx.shake > 0.0 {
        shake.add(fx.shake.min(1.0));
        fx.shake = 0.0;
    }
    for (s, tf) in std::mem::take(&mut fx.seals) {
        seal::spawn(&mut commands, s, tf, None);
    }
    for (at, r, school, scale) in std::mem::take(&mut fx.land) {
        crate::vfx::mark_land(&mut commands, at, r, school, scale);
    }
    for (at, r, secs) in std::mem::take(&mut fx.grow) {
        if at.x <= 1200.0 {
            commands.queue(move |w: &mut World| {
                if let Some(mut l) = w.get_resource_mut::<crate::paint::LandFx>() {
                    l.mark_kind(Vec2::new(at.x, at.z), r, 2, secs);
                }
            });
        }
    }

    let warm = fx.warm > 0;
    fx.warm = fx.warm.saturating_sub(1);
    let Scratch { light, soft } = &mut *scratch;
    for (pool, out, (e, h)) in [(&fx.light, light, &mm.light), (&fx.soft, soft, &mm.soft)] {
        let Ok(mut v) = vis.get_mut(*e) else { continue };
        if pool.live.is_empty() && !warm {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            continue;
        }
        write_marks(pool, out);
        if out.idx.is_empty() {
            speck(out, true);
        }
        if let Some(mut mesh) = meshes.get_mut(h) {
            out.write(&mut mesh, &mut v);
        }
    }
}

fn clear_magic(mut fx: ResMut<MagicFx>) {
    fx.clear();
}

fn warm_magic(mut fx: ResMut<MagicFx>) {
    fx.warm = 90;
}

pub struct MagicPlugin;

impl Plugin for MagicPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((arcana::ArcanaPlugin, MaterialPlugin::<FxMat>::default(), MaterialPlugin::<SealMat>::default(), MaterialPlugin::<BoltMat>::default()))
            .init_resource::<MagicFx>()
            .init_resource::<Scratch>()
            .init_resource::<seal::SealScratch>()
            .add_systems(Startup, setup_magic)
            .add_systems(OnExit(AppState::Playing), clear_magic)
            .add_systems(OnEnter(AppState::Playing), warm_magic)
            .add_systems(Update, (spells::fly_trails, spells::emitters, spells::ash_drift, spells::dash_fx, spells::auras, update_magic).chain().after(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing)))
            .add_systems(Update, (seal::tick_seals, bolt::tick_strokes).run_if(in_state(AppState::Playing)))
            .add_systems(PostUpdate, (seal::write_seals, bolt::write_strokes).after(bevy::transform::TransformSystems::Propagate));
    }
}
