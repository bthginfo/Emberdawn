//! The solid shapes of the ascents' spells (Aufstieg, see `data::ascents`), ported from the spell effects on Patch:
//! Chiro Visuals' Elemental Sandboxes (patch.gg/patch/abilities: Frost Lance, Glacial Crown, Earthen Spire, Kraken
//! Crown, Pyre Crown, Cinder Fall, Nova Beam, Voltaic Snare, Electrical Sphere, Verdant Gate, Tidewrought Ring, Fire
//! Portal; MIT) and Humpalumps' Ultra Elements (patch.gg/patch/elements: Radiant Lance, Judgment, Supernova, Phoenix,
//! Fire Tornado, Cyclone, Aegis, Aurora Veil, Rift, Singularity, Black Flame and the others; MIT). What lives on the
//! GPU there (raymarched volumes, fluids, instanced crystals with their own materials) is made here of the shapes
//! those effects are built around: crystals and spires grown from the ground, lances and pillars, rings and discs,
//! spheres and domes, funnels, a kraken's arms, curtains of light, slabs of rock, a bird of fire and a gate. Each is
//! a [`Form`], kept in [`MagicFx`] beside the marks, built anew each frame into one mesh and drawn with one material
//! (`assets/shaders/paint/arcana.wesl`), whose looks are ported from those effects' shaders. The sparks, smoke, mist,
//! rings and cracks around them are the marks every spell is made of (see `magic::ascfx`).

use super::{MagicFx, FX_A, FX_B, FX_C};
use crate::states::AppState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// The looks (see the shader).
pub mod style {
    pub const CRYSTAL: u8 = 0;
    pub const ENERGY: u8 = 1;
    pub const ROCK: u8 = 2;
    pub const FLESH: u8 = 3;
    pub const SHELL: u8 = 4;
    pub const CURTAIN: u8 = 5;
    pub const VOID: u8 = 6;
    pub const VINE: u8 = 7;
}

/// A shape, about its place (`Form::at`).
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// a crystal or a spire: a prism of `sides` faces, pointed at its top, standing along `dir`
    Spike { dir: Vec3, len: f32, r: f32, sides: u8, twist: f32 },
    /// a lance, a pillar, a beam: from its place along `dir`, `r0` wide there and `r1` at its far end
    Beam { dir: Vec3, len: f32, r0: f32, r1: f32 },
    /// a ring about `axis`
    Ring { axis: Vec3, r: f32, thick: f32 },
    /// a disc facing along `axis`
    Disc { axis: Vec3, r: f32 },
    /// a sphere, or (hemi) a dome on the ground
    Ball { r: f32, hemi: bool },
    /// a funnel of wind or fire: `r0` wide at the ground, `r1` at its top, turning
    Funnel { h: f32, r0: f32, r1: f32, spin: f32 },
    /// a kraken's arm, rising and swaying, leaning toward `lean`
    Arm { h: f32, r: f32, phase: f32, lean: Vec3 },
    /// a curtain of light along `dir`, `len` long and `h` high, waving
    Curtain { dir: Vec3, len: f32, h: f32 },
    /// a slab of rock, thrust up out of the ground and tilted
    Slab { size: Vec3, rot: Quat },
    /// a bird of fire, flying along `dir`
    Bird { dir: Vec3, span: f32 },
    /// a gate: an arch facing along `dir`
    Arch { dir: Vec3, w: f32, h: f32, thick: f32 },
}

/// One shape of a spell, as long as it lasts: it grows in, stands, and goes (eaten away, or faded if it is light).
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub shape: Shape,
    pub at: Vec3,
    pub vel: Vec3,
    /// going with this entity (its place then is the entity's, and `at` is from it)
    pub follow: Option<Entity>,
    pub style: u8,
    pub ca: [f32; 3],
    pub cb: [f32; 3],
    pub glow: f32,
    pub t: f32,
    pub delay: f32,
    pub life: f32,
    pub grow: f32,
    pub fade: f32,
    pub seed: f32,
    pub strength: f32,
}

impl Form {
    pub fn new(shape: Shape, at: Vec3, style: u8, ca: [f32; 3], cb: [f32; 3], life: f32) -> Self {
        Self { shape, at, vel: Vec3::ZERO, follow: None, style, ca, cb, glow: 1.0, t: 0.0, delay: 0.0, life, grow: 0.25, fade: 0.4, seed: 0.0, strength: 1.0 }
    }
    pub fn grow(mut self, s: f32) -> Self {
        self.grow = s.max(0.01);
        self
    }
    pub fn fade(mut self, s: f32) -> Self {
        self.fade = s.max(0.01);
        self
    }
    pub fn glow(mut self, g: f32) -> Self {
        self.glow = g;
        self
    }
    pub fn delay(mut self, s: f32) -> Self {
        self.delay = s;
        self
    }
    pub fn vel(mut self, v: Vec3) -> Self {
        self.vel = v;
        self
    }
    pub fn follow(mut self, e: Entity, off: Vec3) -> Self {
        self.follow = Some(e);
        self.at = off;
        self
    }
    pub fn seed(mut self, s: f32) -> Self {
        self.seed = s;
        self
    }
    pub fn strength(mut self, s: f32) -> Self {
        self.strength = s;
        self
    }
    /// How far it has grown (0..1, eased).
    fn grown(&self) -> f32 {
        let k = (self.t / self.grow).clamp(0.0, 1.0);
        1.0 - (1.0 - k).powi(3)
    }
    /// How far it is eaten away (solid looks) and how strong (light fades instead).
    fn going(&self) -> (f32, f32) {
        let left = self.life - self.t;
        let k = 1.0 - (left / self.fade).clamp(0.0, 1.0);
        let light = matches!(self.style, style::ENERGY | style::SHELL | style::CURTAIN);
        let fade_in = if light { (self.t / (self.grow * 0.6).max(0.05)).min(1.0) } else { 1.0 };
        if light {
            (0.0, self.strength * fade_in * (1.0 - k * k))
        } else {
            (k, self.strength)
        }
    }
}

impl MagicFx {
    /// Put up a shape (see [`Form`]).
    pub fn form(&mut self, f: Form) {
        if self.forms.len() < 600 {
            let mut f = f;
            if f.seed == 0.0 {
                let mut g = self.g();
                f.seed = g.f() * 100.0 + 1.0;
                self.put(g);
            }
            self.forms.push(f);
        }
    }
}

// ------------------------------------------------------------------------------------------------ the material

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct ArcMat {}

impl Material for ArcMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/arcana.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/arcana.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn depth_bias(&self) -> f32 {
        500.0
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
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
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

#[derive(Resource)]
struct ArcMesh(Entity, Handle<Mesh>);

#[derive(Default)]
struct Out {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    a: Vec<[f32; 4]>,
    b: Vec<[f32; 4]>,
    c: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

#[derive(Resource, Default)]
struct ArcScratch(Out);

/// What every vertex of one form carries.
#[derive(Clone, Copy)]
struct Tag {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

impl Out {
    fn clear(&mut self) {
        self.pos.clear();
        self.nrm.clear();
        self.uv.clear();
        self.a.clear();
        self.b.clear();
        self.c.clear();
        self.idx.clear();
    }
    fn v(&mut self, p: Vec3, n: Vec3, uv: [f32; 2], tag: Tag) -> u32 {
        let i = self.pos.len() as u32;
        self.pos.push(p.to_array());
        self.nrm.push(n.normalize_or(Vec3::Y).to_array());
        self.uv.push(uv);
        self.a.push(tag.a);
        self.b.push(tag.b);
        self.c.push(tag.c);
        i
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.idx.extend_from_slice(&[a, b, c, a, c, d]);
    }
    /// A tube through rings (centre, radius, side axes u and w, v along), `sides` round; `flat`: each face its own
    /// normal (a crystal's facets).
    fn lathe(&mut self, rings: &[(Vec3, f32, Vec3, Vec3, f32)], sides: u32, turn: f32, flat: bool, tag: Tag) {
        if rings.len() < 2 {
            return;
        }
        let at = |r: &(Vec3, f32, Vec3, Vec3, f32), k: f32| -> (Vec3, Vec3) {
            let a = k / sides as f32 * TAU + turn;
            let d = r.2 * a.cos() + r.3 * a.sin();
            (r.0 + d * r.1, d)
        };
        if flat {
            for w in rings.windows(2) {
                for k in 0..sides {
                    let (p0, _) = at(&w[0], k as f32);
                    let (p1, _) = at(&w[0], k as f32 + 1.0);
                    let (p2, _) = at(&w[1], k as f32 + 1.0);
                    let (p3, _) = at(&w[1], k as f32);
                    let mut n = (p1 - p0).cross(p3 - p0);
                    if (p3 - p0).length_squared() < 1e-8 {
                        n = (p1 - p0).cross(p2 - p0);
                    }
                    let mid = (p0 + p1 + p2 + p3) * 0.25;
                    if n.dot(mid - (w[0].0 + w[1].0) * 0.5) < 0.0 {
                        n = -n;
                    }
                    let u0 = k as f32 / sides as f32;
                    let u1 = (k + 1) as f32 / sides as f32;
                    let a = self.v(p0, n, [u0, w[0].4], tag);
                    let b = self.v(p1, n, [u1, w[0].4], tag);
                    let c = self.v(p2, n, [u1, w[1].4], tag);
                    let d = self.v(p3, n, [u0, w[1].4], tag);
                    self.quad(a, b, c, d);
                }
            }
            return;
        }
        let base = self.pos.len() as u32;
        for r in rings {
            for k in 0..=sides {
                let (p, d) = at(r, k as f32);
                self.v(p, d, [k as f32 / sides as f32, r.4], tag);
            }
        }
        let row = sides + 1;
        for j in 0..rings.len() as u32 - 1 {
            for k in 0..sides {
                let i = base + j * row + k;
                self.quad(i, i + 1, i + row + 1, i + row);
            }
        }
    }
}

/// Two axes at right angles to `d`.
fn frame(d: Vec3) -> (Vec3, Vec3) {
    let d = d.normalize_or(Vec3::Y);
    let u = if d.y.abs() < 0.95 { Vec3::Y.cross(d).normalize() } else { Vec3::X.cross(d).normalize() };
    (u, d.cross(u))
}

fn emit(out: &mut Out, f: &Form, origin: Vec3, now: f32) {
    let g = f.grown();
    let (eaten, power) = f.going();
    if power <= 0.002 {
        return;
    }
    let life01 = (f.t / f.life.max(1e-3)).clamp(0.0, 1.0);
    let tag = Tag { a: [f.ca[0], f.ca[1], f.ca[2], f.style as f32], b: [f.cb[0], f.cb[1], f.cb[2], power], c: [life01, f.seed, eaten, f.glow] };
    let p0 = origin;
    let _t = f.t;
    match f.shape {
        Shape::Spike { dir, len, r, sides, twist } => {
            let d = dir.normalize_or(Vec3::Y);
            let (u, w) = frame(d);
            let len = len * g;
            // (it rises out of the ground: its foot a little under it)
            let foot = p0 - d * (len * 0.12 + 0.1);
            let s = sides.max(3) as u32;
            let rings = [(foot, r * 0.92, u, w, 0.0), (p0 + d * len * 0.72, r, u, w, 0.72), (p0 + d * len, r * 0.02, u, w, 1.0)];
            out.lathe(&rings, s, twist + f.seed, true, tag);
        }
        Shape::Beam { dir, len, r0, r1 } => {
            let d = dir.normalize_or(Vec3::Z);
            let (u, w) = frame(d);
            let len = len * g;
            let n = 6;
            let rings: Vec<_> = (0..=n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    // (a little swelling and narrowing along it, which moves, so that it seems to pour)
                    let wob = 1.0 + 0.08 * (k * 14.0 - now * 9.0 + f.seed).sin();
                    (p0 + d * len * k, (r0 + (r1 - r0) * k) * wob, u, w, k)
                })
                .collect();
            out.lathe(&rings, 12, now * 2.0, false, tag);
        }
        Shape::Ring { axis, r, thick } => {
            let (u, w) = frame(axis);
            let n = 40;
            let base = out.pos.len() as u32;
            let m = 6;
            let r = r * g;
            for i in 0..=n {
                let a = i as f32 / n as f32 * TAU + now * 0.6;
                let c = p0 + (u * a.cos() + w * a.sin()) * r;
                let out_d = (c - p0).normalize_or(u);
                for j in 0..=m {
                    let b = j as f32 / m as f32 * TAU;
                    let nn = out_d * b.cos() + axis.normalize_or(Vec3::Y) * b.sin();
                    out.v(c + nn * thick, nn, [i as f32 / n as f32 * 4.0, j as f32 / m as f32], tag);
                }
            }
            for i in 0..n {
                for j in 0..m {
                    let k = base + i * (m + 1) + j;
                    out.quad(k, k + 1, k + m + 2, k + m + 1);
                }
            }
        }
        Shape::Disc { axis, r } => {
            let (u, w) = frame(axis);
            let n = 32;
            let r = r * g;
            let c = out.v(p0, axis, [0.5, 0.0], tag);
            let base = out.pos.len() as u32;
            for i in 0..=n {
                let a = i as f32 / n as f32 * TAU - now * 1.3;
                out.v(p0 + (u * a.cos() + w * a.sin()) * r, axis, [i as f32 / n as f32, 1.0], tag);
            }
            for i in 0..n {
                out.idx.extend_from_slice(&[c, base + i, base + i + 1]);
            }
        }
        Shape::Ball { r, hemi } => {
            let r = r * g;
            let (lat, lon) = (12u32, 24u32);
            let base = out.pos.len() as u32;
            let top = if hemi { PI * 0.5 } else { PI };
            for i in 0..=lat {
                let th = i as f32 / lat as f32 * top;
                for j in 0..=lon {
                    let ph = j as f32 / lon as f32 * TAU + now * 0.3;
                    // (from the top down: a dome's last ring lies on the ground)
                    let n = Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
                    out.v(p0 + n * r, n, [j as f32 / lon as f32, 1.0 - i as f32 / lat as f32], tag);
                }
            }
            for i in 0..lat {
                for j in 0..lon {
                    let k = base + i * (lon + 1) + j;
                    out.quad(k, k + 1, k + lon + 2, k + lon + 1);
                }
            }
        }
        Shape::Funnel { h, r0, r1, spin } => {
            let h = h * g;
            let n = 10;
            let rings: Vec<_> = (0..=n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    // (a funnel's waist sways, so that it seems to walk)
                    let sway = Vec3::new((now * 1.3 + k * 2.5 + f.seed).sin(), 0.0, (now * 1.1 + k * 2.0 + f.seed * 2.0).cos()) * k * h * 0.06;
                    (p0 + Vec3::Y * h * k + sway, r0 + (r1 - r0) * k.powf(1.4), Vec3::X, Vec3::Z, k)
                })
                .collect();
            out.lathe(&rings, 18, -now * spin, false, tag);
            // a second, thinner skin inside it, turning faster
            let inner: Vec<_> = rings.iter().map(|r| (r.0, r.1 * 0.62, r.2, r.3, r.4)).collect();
            out.lathe(&inner, 14, -now * spin * 1.7 + 1.0, false, tag);
        }
        Shape::Arm { h, r, phase, lean } => {
            let h = h * g;
            let n = 12;
            let side = Vec3::Y.cross(lean.with_y(0.0).normalize_or(Vec3::X)).normalize_or(Vec3::Z);
            let lean = lean.with_y(0.0).normalize_or(Vec3::X);
            let pt = |k: f32| -> Vec3 {
                let sway = (now * 1.7 + phase + k * 3.2).sin() * 0.45 * k * h * 0.3;
                let curl = (k * k * k) * h * 0.35;
                p0 + Vec3::Y * h * k * (1.0 - 0.25 * k * k) + lean * (k * k * h * 0.3 + curl) + side * sway
            };
            let rings: Vec<_> = (0..=n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    let d = (pt((k + 0.02).min(1.0)) - pt((k - 0.02).max(0.0))).normalize_or(Vec3::Y);
                    let (u, w) = frame(d);
                    (pt(k), r * (1.0 - k).powf(0.8).max(0.04), u, w, k)
                })
                .collect();
            out.lathe(&rings, 10, 0.0, false, tag);
        }
        Shape::Curtain { dir, len, h } => {
            let d = dir.with_y(0.0).normalize_or(Vec3::X);
            let nrm = Vec3::Y.cross(d);
            let n = 24;
            let base = out.pos.len() as u32;
            let h = h * g;
            for i in 0..=n {
                let k = i as f32 / n as f32;
                let wave = (k * 7.0 + now * 0.9 + f.seed).sin() * 0.8 + (k * 17.0 - now * 1.4).sin() * 0.25;
                let p = p0 + d * (k - 0.5) * len + nrm * wave;
                out.v(p, nrm, [k, 0.0], tag);
                out.v(p + Vec3::Y * h + nrm * wave * 0.6, nrm, [k, 1.0], tag);
            }
            for i in 0..n as u32 {
                let k = base + i * 2;
                out.quad(k, k + 2, k + 3, k + 1);
            }
        }
        Shape::Slab { size, rot } => {
            // (it comes up out of the ground)
            let c = p0 - Vec3::Y * size.y * (1.0 - g) * 1.1;
            let hs = size * 0.5;
            let faces = [
                (Vec3::X, Vec3::Y, Vec3::Z),
                (-Vec3::X, Vec3::Y, -Vec3::Z),
                (Vec3::Y, Vec3::Z, Vec3::X),
                (-Vec3::Y, Vec3::Z, -Vec3::X),
                (Vec3::Z, Vec3::Y, -Vec3::X),
                (-Vec3::Z, Vec3::Y, Vec3::X),
            ];
            for (n, a, b) in faces {
                let (ctr, ea, eb) = (n * hs.dot(n.abs()), a * hs.dot(a.abs()), b * hs.dot(b.abs()));
                let (n, ctr, ea, eb) = (rot * n, c + rot * ctr, rot * ea, rot * eb);
                let v0 = out.v(ctr - ea - eb, n, [0.0, 0.0], tag);
                let v1 = out.v(ctr + ea - eb, n, [0.0, 1.0], tag);
                let v2 = out.v(ctr + ea + eb, n, [1.0, 1.0], tag);
                let v3 = out.v(ctr - ea + eb, n, [1.0, 0.0], tag);
                out.quad(v0, v1, v2, v3);
            }
        }
        Shape::Bird { dir, span } => {
            let d = dir.normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(d).normalize_or(Vec3::X);
            let flap = (now * 11.0 + f.seed).sin() * 0.55;
            let span = span * g;
            // the body, and the tail behind it
            let rings = [(p0 - d * span * 0.9, 0.02, side, Vec3::Y, 0.0), (p0 - d * span * 0.2, span * 0.12, side, Vec3::Y, 0.5), (p0 + d * span * 0.35, span * 0.08, side, Vec3::Y, 0.9), (p0 + d * span * 0.5, 0.01, side, Vec3::Y, 1.0)];
            out.lathe(&rings, 8, 0.0, false, tag);
            // the wings, two fans of feathers swept back
            for s in [-1.0f32, 1.0] {
                let up = Vec3::Y * flap.sin() * span * 0.6;
                let root = p0 + side * s * span * 0.08;
                let n = 6;
                let base = out.pos.len() as u32;
                for i in 0..=n {
                    let k = i as f32 / n as f32;
                    let tip = root + side * s * span * k + up * k * k - d * span * 0.25 * k * k;
                    let back = tip - d * span * (0.45 - 0.25 * k);
                    let nn = Vec3::Y + side * s * flap * 0.5;
                    out.v(tip, nn, [k, 1.0], tag);
                    out.v(back, nn, [k, 0.0], tag);
                }
                for i in 0..n as u32 {
                    let k = base + i * 2;
                    out.quad(k, k + 2, k + 3, k + 1);
                }
            }
        }
        Shape::Arch { dir, w, h, thick } => {
            let d = dir.with_y(0.0).normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(d).normalize_or(Vec3::X);
            let n = 16;
            let rad = w * 0.5;
            let legs = (h - rad).max(0.0) * g;
            let pts: Vec<Vec3> = (0..=n + 4)
                .map(|i| {
                    if i <= 2 {
                        p0 + side * rad + Vec3::Y * legs * i as f32 / 2.0
                    } else if i >= n + 2 {
                        p0 - side * rad + Vec3::Y * legs * (n + 4 - i) as f32 / 2.0
                    } else {
                        let a = (i - 2) as f32 / n as f32 * PI;
                        p0 + Vec3::Y * legs + (side * a.cos() + Vec3::Y * a.sin()) * rad * g.max(0.2)
                    }
                })
                .collect();
            let m = pts.len();
            let rings: Vec<_> = (0..m)
                .map(|i| {
                    let a = pts[i.saturating_sub(1)];
                    let b = pts[(i + 1).min(m - 1)];
                    let (u, w) = frame(b - a);
                    let lump = 1.0 + 0.25 * (i as f32 * 2.3 + f.seed).sin();
                    (pts[i], thick * lump, u, w, i as f32 / (m - 1) as f32)
                })
                .collect();
            out.lathe(&rings, 8, 0.0, false, tag);
        }
    }
}

fn setup_arcana(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<ArcMat>>) {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32, -1.0e5, 0.0]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 3]);
    m.insert_attribute(FX_A, vec![[0.0f32; 4]; 3]);
    m.insert_attribute(FX_B, vec![[0.0f32; 4]; 3]);
    m.insert_attribute(FX_C, vec![[0.0f32; 4]; 3]);
    m.insert_indices(Indices::U32(vec![0, 1, 2]));
    let h = meshes.add(m);
    let e = commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(mats.add(ArcMat {})), Transform::IDENTITY, Visibility::Hidden, NoFrustumCulling, NotShadowCaster)).id();
    commands.insert_resource(ArcMesh(e, h));
}

/// Each frame: the forms age, go when their time is up, and are built into the mesh where they are now.
fn write_arcana(
    time: Res<Time>,
    mut fx: ResMut<MagicFx>,
    am: Option<Res<ArcMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vis: Query<&mut Visibility>,
    places: Query<&GlobalTransform>,
    mut scratch: ResMut<ArcScratch>,
) {
    let Some(am) = am else { return };
    let dt = time.delta_secs();
    let now = time.elapsed_secs_wrapped();
    let out = &mut scratch.0;
    out.clear();
    let forms = &mut fx.forms;
    forms.retain_mut(|f| {
        if f.delay > 0.0 {
            f.delay -= dt;
            return true;
        }
        f.t += dt;
        // (one going with someone who is gone goes too)
        f.follow.is_none_or(|e| places.get(e).is_ok()) && f.t < f.life
    });
    for f in forms.iter_mut() {
        if f.delay > 0.0 {
            continue;
        }
        let origin = match f.follow {
            Some(e) => places.get(e).map(|g| g.translation()).unwrap_or(f.at) + f.at,
            None => {
                f.at += f.vel * dt;
                f.at
            }
        };
        emit(out, f, origin, now);
    }
    let Ok(mut v) = vis.get_mut(am.0) else { return };
    if out.idx.is_empty() {
        if *v != Visibility::Hidden {
            *v = Visibility::Hidden;
        }
        return;
    }
    *v = Visibility::Visible;
    let Some(mut mesh) = meshes.get_mut(&am.1) else { return };
    fn put<T: Copy>(dst: Option<&mut VertexAttributeValues>, src: &[T], f: impl Fn(&mut VertexAttributeValues) -> Option<&mut Vec<T>>) {
        if let Some(d) = dst {
            if let Some(v) = f(d) {
                v.clear();
                v.extend_from_slice(src);
            }
        }
    }
    put(mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION), &out.pos, |d| if let VertexAttributeValues::Float32x3(v) = d { Some(v) } else { None });
    put(mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL), &out.nrm, |d| if let VertexAttributeValues::Float32x3(v) = d { Some(v) } else { None });
    put(mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0), &out.uv, |d| if let VertexAttributeValues::Float32x2(v) = d { Some(v) } else { None });
    put(mesh.attribute_mut(FX_A), &out.a, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
    put(mesh.attribute_mut(FX_B), &out.b, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
    put(mesh.attribute_mut(FX_C), &out.c, |d| if let VertexAttributeValues::Float32x4(v) = d { Some(v) } else { None });
    if let Some(Indices::U32(v)) = mesh.indices_mut() {
        v.clear();
        v.extend_from_slice(&out.idx);
    }
}

pub struct ArcanaPlugin;

impl Plugin for ArcanaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ArcMat>::default())
            .init_resource::<ArcScratch>()
            .add_systems(Startup, setup_arcana)
            .add_systems(PostUpdate, write_arcana.after(bevy::transform::TransformSystems::Propagate).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shape builds a mesh whose indices stay inside its vertices, with every normal a direction.
    #[test]
    fn every_shape_builds() {
        let shapes = [
            Shape::Spike { dir: Vec3::Y, len: 3.0, r: 0.5, sides: 6, twist: 0.2 },
            Shape::Beam { dir: Vec3::Z, len: 10.0, r0: 0.3, r1: 0.1 },
            Shape::Ring { axis: Vec3::Y, r: 3.0, thick: 0.2 },
            Shape::Disc { axis: Vec3::Z, r: 2.0 },
            Shape::Ball { r: 2.0, hemi: true },
            Shape::Ball { r: 1.0, hemi: false },
            Shape::Funnel { h: 8.0, r0: 0.8, r1: 4.0, spin: 3.0 },
            Shape::Arm { h: 4.0, r: 0.4, phase: 1.0, lean: Vec3::X },
            Shape::Curtain { dir: Vec3::X, len: 10.0, h: 6.0 },
            Shape::Slab { size: Vec3::new(2.0, 3.0, 1.0), rot: Quat::from_rotation_z(0.3) },
            Shape::Bird { dir: Vec3::Z, span: 2.0 },
            Shape::Arch { dir: Vec3::Z, w: 4.0, h: 5.0, thick: 0.4 },
        ];
        for s in shapes {
            let mut out = Out::default();
            let mut f = Form::new(s, Vec3::ZERO, style::ENERGY, [1.0; 3], [1.0; 3], 2.0);
            f.t = 1.0;
            emit(&mut out, &f, Vec3::ZERO, 1.0);
            assert!(!out.idx.is_empty(), "{s:?}");
            assert!(out.idx.iter().all(|i| (*i as usize) < out.pos.len()), "{s:?}");
            assert!(out.nrm.iter().all(|n| n.iter().all(|x| x.is_finite())), "{s:?}");
            assert!(out.pos.iter().all(|p| p.iter().all(|x| x.is_finite())), "{s:?}");
        }
    }
}
