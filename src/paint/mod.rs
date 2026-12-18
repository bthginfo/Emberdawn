//! The painted look: custom materials for the land, the grass, brush-dab tree crowns, painted rock and bark, water,
//! sky and far ranges, and the painter's lighting for every modelled thing.
//!
//! The shading model and the shaders (assets/shaders/paint/*.wesl) are ported from Small Magic by Patch
//! (<https://patch.gg/play/blendi/small-magic>, source `git.patch.gg/blendi/small-magic`), version 2.2.1, which was
//! published under the MIT licence (see `CREDITS.md` and `LICENSES/small-magic-MIT.txt`).

pub mod flora;
pub mod ink;
pub mod shade;
pub mod sky;

use crate::settings::{Quality, Settings};
use crate::states::AppState;
use crate::world::layout::ZoneId;
use crate::world::CurrentZone;
use bevy::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, VertexFormat};
use bevy::shader::ShaderRef;

/// The direction toward the sun (Small Magic's: low in the north-west, so that most views look into it and the
/// grass is lit through).
pub const SUN: Vec3 = Vec3::new(-0.5, 0.56, -0.66);

pub fn sun_dir() -> Vec3 {
    SUN.normalize()
}

pub const ATTR_SEED: MeshVertexAttribute = MeshVertexAttribute::new("PaintSeed", 710_000_001, VertexFormat::Float32x4);
pub const ATTR_DAB: MeshVertexAttribute = MeshVertexAttribute::new("PaintDab", 710_000_002, VertexFormat::Float32x4);
pub const ATTR_DAB_SIZE: MeshVertexAttribute = MeshVertexAttribute::new("PaintDabSize", 710_000_003, VertexFormat::Float32x2);
pub const ATTR_DAT: MeshVertexAttribute = MeshVertexAttribute::new("PaintDat", 710_000_004, VertexFormat::Float32x4);

// ------------------------------------------------------------------------------------------------ shared uniforms

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct PaintDyn {
    pub wind: Vec4,
    pub params: Vec4,
    pub shock: Vec4,
    pub push: [Vec4; 4],
    pub marks: [Vec4; 12],
    pub greens: [Vec4; 16],
    pub earth: Vec4,
    pub sand: Vec4,
    pub ash: Vec4,
    pub frost: Vec4,
    /// where the hero is (the middle of their body): xyz, w 1 while there is one. The leaves between the eye and this
    /// are drawn away (see `leaf.wesl`).
    pub focus: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct GrassLayer {
    pub tile: Vec4,
    pub fade: Vec4,
    pub size: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct WaterU {
    pub deep: Vec4,
    pub shallow: Vec4,
    pub sky_low: Vec4,
    pub sky_high: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct SolidU {
    pub kind: Vec4,
    pub moss: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct SkyU {
    pub zenith: Vec4,
    pub horizon: Vec4,
    pub cloud: Vec4,
    pub cloud_mid: Vec4,
    pub cloud_shade: Vec4,
    pub params: Vec4,
}

fn no_cull(descriptor: &mut RenderPipelineDescriptor) {
    descriptor.primitive.cull_mode = None;
}

// ------------------------------------------------------------------------------------------------ materials

/// The ground.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
}

impl Material for GroundMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/ground.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// A ring of grass blades laid round the eye.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GrassMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub layer: GrassLayer,
}

impl Material for GrassMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/grass.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/grass.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), ATTR_SEED.at_shader_location(1)])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Flowers in the same tiling as the grass.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FlowerMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub layer: GrassLayer,
}

impl Material for FlowerMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/flowers.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/flowers.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), ATTR_SEED.at_shader_location(1)])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Water.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WaterMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    pub height: Handle<Image>,
    #[texture(3, visibility(vertex, fragment))]
    #[sampler(4, visibility(vertex, fragment))]
    pub kind: Handle<Image>,
    #[texture(5, visibility(vertex, fragment))]
    #[sampler(6, visibility(vertex, fragment))]
    pub zone: Handle<Image>,
    #[texture(7, visibility(vertex, fragment))]
    #[sampler(8, visibility(vertex, fragment))]
    pub shade: Handle<Image>,
    #[uniform(9)]
    pub water: WaterU,
}

impl Material for WaterMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/water.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Brush-dab tree crowns, bushes and pines.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct LeafMat {
    /// the per-frame state, as a strip of texels (see [`PaintDynTex`])
    #[texture(0, visibility(vertex, fragment), sample_type = "float", filterable = false)]
    pub pd: Handle<Image>,
}

impl Material for LeafMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/leaf.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/leaf.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTR_DAB.at_shader_location(8),
            ATTR_DAB_SIZE.at_shader_location(9),
        ])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// Painted bark, rock, and plain painted things (vertex colours).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SolidMat {
    #[uniform(0)]
    pub solid: SolidU,
}

impl Material for SolidMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/solid.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        no_cull(descriptor);
        Ok(())
    }
}

/// The sky dome.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SkyMat {
    #[uniform(0)]
    pub sky: SkyU,
}

impl Material for SkyMat {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/sky.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        no_cull(descriptor);
        Ok(())
    }
}

/// The far ranges.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RangeMat {
    #[uniform(0)]
    pub unused: Vec4,
}

impl Material for RangeMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/paint/ranges.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/ranges.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vl = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTR_DAT.at_shader_location(8),
        ])?;
        descriptor.vertex.buffers = vec![vl];
        no_cull(descriptor);
        Ok(())
    }
}

/// The painter's lighting for modelled things (KayKit characters and buildings, creatures, props).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PaintExt {
    #[uniform(100)]
    pub flags: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub shade: Handle<Image>,
    /// a colour for its clothes (rgb), and how much (a: 0 none); skin, hair, steel and bone keep their own
    #[uniform(103)]
    pub tint: Vec4,
    /// a figure's skin tone (rgb, at the lightest point of its skin), and whether to take it (a)
    #[uniform(104)]
    pub skin_tone: Vec4,
    /// a figure's hair colour (rgb, light end), and whether to take it (a): on its head only
    #[uniform(105)]
    pub hair: Vec4,
}

/// The colour each tinted material's clothes are to be dyed (set where a figure is tinted; read when it is painted).
#[derive(Resource, Default)]
pub struct TintOf(pub HashMap<AssetId<StandardMaterial>, LinearRgba>);

/// The skin painted over a creature's own colours, by its material: 1 lava (black rock and glowing veins that
/// throb), 3 sand (banded, dusty); 0 its own.
#[derive(Resource, Default)]
pub struct SkinOf(pub HashMap<AssetId<StandardMaterial>, u8>);

/// A figure's skin tone and hair colour, by its material (see `crate::appearance`).
#[derive(Resource, Default)]
pub struct LookOf(pub HashMap<AssetId<StandardMaterial>, (Vec4, Vec4)>);

impl MaterialExtension for PaintExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/paint/actor.wesl".into()
    }
}

pub type PaintMat = ExtendedMaterial<StandardMaterial, PaintExt>;

// ------------------------------------------------------------------------------------------------ resources

/// The pictures of the land, made once when the world is generated.
#[derive(Resource, Clone)]
pub struct PaintMaps {
    pub height: Handle<Image>,
    pub kind: Handle<Image>,
    pub zone: Handle<Image>,
    pub shade: Handle<Image>,
}

/// Handles of every painted world material, so their per-frame uniforms can be written.
#[derive(Resource, Default)]
pub struct PaintHandles {
    pub ground: Vec<Handle<GroundMat>>,
    pub grass: Vec<Handle<GrassMat>>,
    pub flowers: Vec<Handle<FlowerMat>>,
    pub water: Vec<Handle<WaterMat>>,
    pub leaves: Vec<Handle<LeafMat>>,
    pub sky: Vec<Handle<SkyMat>>,
}

/// A mark that a spell leaves on the land: scorched (and burning while fresh), rimed with frost, or overgrown (the
/// grass grown lush and tall where the wild's magic went).
#[derive(Clone, Copy)]
pub struct GroundMark {
    pub pos: Vec2,
    pub radius: f32,
    /// 0 burnt, 1 frost, 2 overgrown (as `dyn.wesl` reads it)
    pub kind: u8,
    pub life: f32,
    pub max: f32,
}

/// What happens to the land: marks, a blast's ring through the grass, the wind.
#[derive(Resource)]
pub struct LandFx {
    pub marks: Vec<GroundMark>,
    pub shock: Option<(Vec2, f32, f32)>,
    pub wind: Vec3,
}

impl Default for LandFx {
    fn default() -> Self {
        LandFx { marks: Vec::new(), shock: None, wind: Vec3::new(0.86, 0.5, 0.55) }
    }
}

impl LandFx {
    /// A spell has burnt (or frozen) the land here.
    pub fn mark(&mut self, pos: Vec2, radius: f32, frost: bool, seconds: f32) {
        self.mark_kind(pos, radius, u8::from(frost), seconds);
    }
    /// A spell has left its mark of this kind here (see [`GroundMark::kind`]).
    pub fn mark_kind(&mut self, pos: Vec2, radius: f32, kind: u8, seconds: f32) {
        if self.marks.len() >= 12 {
            // replace the one with least life left
            if let Some((i, _)) = self.marks.iter().enumerate().min_by(|a, b| (a.1.max - a.1.life).partial_cmp(&(b.1.max - b.1.life)).unwrap()) {
                self.marks.remove(i);
            }
        }
        self.marks.push(GroundMark { pos, radius, kind, life: 0.0, max: seconds });
    }
    /// A blast goes out through the grass as a ring.
    pub fn shockwave(&mut self, pos: Vec2, strength: f32) {
        self.shock = Some((pos, 0.0, strength));
    }
}

/// Things that bend the grass away from them.
#[derive(Component)]
pub struct GrassPusher {
    pub radius: f32,
    pub strength: f32,
}

fn hex(c: u32) -> Vec4 {
    let l = crate::util::lin_hex(c);
    Vec4::new(l.red, l.green, l.blue, 1.0)
}

/// Each zone's greens: fresh, yellow, straw, lush (meadow ones are Small Magic's own).
pub fn zone_greens() -> [Vec4; 16] {
    [
        // meadow (Emberdawn's Glimmtal: dry grass grey with ash, straw and rust between, dark olive where it grows thick)
        hex(0x7a8846), hex(0xa29a50), hex(0xc4a466), hex(0x4f6236),
        // forest: deeper, bluer, with moss
        hex(0x3f9440), hex(0x6aa83a), hex(0xa8b050), hex(0x1f6a48),
        // ashen: dry olive and straw under the char
        hex(0x8a8a40), hex(0xa89a48), hex(0xc8b060), hex(0x5a6a38),
        // frost: cold teal greens under the rime
        hex(0x5aa880), hex(0x86b898), hex(0xb8c8b0), hex(0x3a8a78),
    ]
}

pub fn base_dyn(settings: &Settings) -> PaintDyn {
    let (near, far_d, detail) = match settings.quality {
        Quality::Low => (0.0, 1.0, 0.0),
        Quality::Medium => (1.0, 26.0, 1.0),
        Quality::High => (1.0, 44.0, 2.0),
    };
    PaintDyn {
        wind: Vec4::new(0.86, 0.5, 0.55, 0.0),
        params: Vec4::new(near, far_d, detail, 0.0),
        greens: zone_greens(),
        earth: hex(0xd4a468),
        sand: hex(0xd9c896),
        ash: hex(0x3a302a),
        frost: hex(0xdff2ff),
        ..default()
    }
}

/// The per-frame state of every painted world material ([`PaintDyn`]), held as one strip of 39 texels that all of
/// them read. It is written in place each frame; the materials themselves never change, so Bevy never has to look
/// again at the thousands of trees, grass rings and patches of ground that use them (changing a material asset makes
/// it re-specialize every entity that uses it, every frame it changes).
#[derive(Resource)]
pub struct PaintDynTex(pub Handle<Image>);

pub const DYN_TEXELS: u32 = 40;

fn dyn_bytes(pd: &PaintDyn) -> Vec<u8> {
    let mut v: Vec<Vec4> = Vec::with_capacity(DYN_TEXELS as usize);
    v.extend([pd.wind, pd.params, pd.shock]);
    v.extend(pd.push);
    v.extend(pd.marks);
    v.extend(pd.greens);
    v.extend([pd.earth, pd.sand, pd.ash, pd.frost, pd.focus]);
    v.iter().flat_map(|x| x.to_array()).flat_map(f32::to_le_bytes).collect()
}

pub fn setup_dyn_tex(mut commands: Commands, settings: Res<Settings>, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let img = Image::new(
        Extent3d { width: DYN_TEXELS, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dyn_bytes(&base_dyn(&settings)),
        TextureFormat::Rgba32Float,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    commands.insert_resource(PaintDynTex(images.add(img)));
}

/// Write the per-frame state for every painted world material.
#[allow(clippy::too_many_arguments)]
fn update_paint_dyn(
    time: Res<Time>,
    real: Res<Time<Real>>,
    settings: Res<Settings>,
    mut fx: ResMut<LandFx>,
    tex: Option<Res<PaintDynTex>>,
    pushers: Query<(&GlobalTransform, &GrassPusher)>,
    cams: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    heroes: Query<&GlobalTransform, (With<crate::combat::Player>, Without<crate::party::Companion>)>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Vec<u8>>,
) {
    let dt = time.delta_secs();
    let mut pd = base_dyn(&settings);
    pd.wind = Vec4::new(fx.wind.x, fx.wind.y, fx.wind.z, 0.0);
    // marks age; fresh ones burn
    fx.marks.retain_mut(|m| {
        m.life += dt;
        m.life < m.max
    });
    for (i, m) in fx.marks.iter().enumerate().take(12) {
        let left = 1.0 - m.life / m.max;
        // (fresh: 1, and it stays strong most of its life, fading at the end)
        let s = (left * 1.6).min(1.0) * if m.kind != 0 { 1.0 } else { 0.55 + 0.45 * (1.0 - (m.life / 2.5).min(1.0)) };
        let kind = m.kind as f32;
        // (growth comes up slowly; fire and frost at once)
        let grow = (m.life * if m.kind == 2 { 1.5 } else { 6.0 }).min(1.0);
        pd.marks[i] = Vec4::new(m.pos.x, m.pos.y, m.radius * (0.4 + 0.6 * grow), kind * 4.0 + s.clamp(0.0, 0.999));
    }
    if let Some((p, r, s)) = fx.shock.as_mut() {
        *r += dt * 38.0;
        let strength = *s * (1.0 - *r / 60.0).max(0.0);
        pd.shock = Vec4::new(p.x, p.y, *r, strength);
        if *r > 60.0 {
            fx.shock = None;
        }
    }
    // those nearest the eye bend the grass
    let eye = cams.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let mut near: Vec<(f32, Vec4)> = pushers
        .iter()
        .map(|(t, p)| {
            let w = t.translation();
            (w.distance_squared(eye), Vec4::new(w.x, w.z, p.radius, p.strength))
        })
        .filter(|(d, _)| *d < 60.0 * 60.0)
        .collect();
    near.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for (i, (_, v)) in near.iter().take(4).enumerate() {
        pd.push[i] = *v;
    }
    // (the hero the eye looks at: the leaves between them are drawn away)
    if let Some(h) = heroes.iter().min_by(|a, b| a.translation().distance_squared(eye).total_cmp(&b.translation().distance_squared(eye))) {
        let p = h.translation();
        pd.focus = Vec4::new(p.x, p.y + 1.2, p.z, 1.0);
    }
    let _ = real.delta_secs();
    // (written only when it has changed: standing still in an untouched meadow, nothing is sent at all)
    let bytes = dyn_bytes(&pd);
    if *last != bytes {
        if let Some(t) = tex {
            if let Some(mut img) = images.get_mut(&t.0) {
                img.data = Some(bytes.clone());
                *last = bytes;
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ conversion

/// Keep this mesh on Bevy's own StandardMaterial (no painter's lighting).
#[derive(Component)]
pub struct KeepStandard;

#[derive(Resource, Default)]
struct ConvCache {
    map: HashMap<(AssetId<StandardMaterial>, bool), Handle<PaintMat>>,
    pending: Vec<Entity>,
    /// waiting for their mesh, to be inked
    ink_pending: Vec<(Entity, ink::InkKind)>,
}

/// Every lit StandardMaterial in the world (glTF characters and buildings, creatures, props) is repainted with the
/// painter's lighting, once, as it appears.
#[allow(clippy::too_many_arguments)]
fn convert_materials(
    mut commands: Commands,
    changed: Query<Entity, (Changed<MeshMaterial3d<StandardMaterial>>, Without<KeepStandard>)>,
    q: Query<&MeshMaterial3d<StandardMaterial>>,
    shapes: Query<(&Mesh3d, Option<&bevy::mesh::skinning::SkinnedMesh>), Without<ink::Inked>>,
    std_mats: Res<Assets<StandardMaterial>>,
    mut paint: ResMut<Assets<PaintMat>>,
    mut cache: ResMut<ConvCache>,
    maps: Option<Res<PaintMaps>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    ia: Option<ResMut<ink::InkAssets>>,
    tints: Res<TintOf>,
    skins: Res<SkinOf>,
    looks: Res<LookOf>,
    settings: Res<Settings>,
) {
    let Some(maps) = maps else { return };
    let Some(mut ia) = ia else { return };
    // (those still waiting for their mesh to be inked)
    for (e, kind) in std::mem::take(&mut cache.ink_pending) {
        if let Ok((m, skin)) = shapes.get(e) {
            if !ink::ink(&mut commands, e, m, skin, kind, &mut meshes, &mut ia) {
                cache.ink_pending.push((e, kind));
            }
        }
    }
    let mut todo: Vec<Entity> = std::mem::take(&mut cache.pending);
    todo.extend(changed.iter());
    for e in todo {
        let Ok(mm) = q.get(e) else { continue };
        let Some(m) = std_mats.get(&mm.0) else {
            cache.pending.push(e);
            continue;
        };
        if m.unlit || !matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_) | AlphaMode::Blend) {
            continue;
        }
        // (buildings do not take the trees' shade: their own would fall on their roofs)
        let path = server.get_path(mm.0.id()).map(|p| p.path().to_string_lossy().to_string()).unwrap_or_default();
        let building = path.starts_with("models/town") || path.starts_with("models/dungeon") || path.starts_with("models/grave");
        let key = (mm.0.id(), !building);
        let handle = if let Some(h) = cache.map.get(&key) {
            h.clone()
        } else {
            let mut base = m.clone();
            base.fog_enabled = false;
            let h = paint.add(PaintMat {
                base,
                extension: PaintExt {
                    flags: Vec4::new(if building { 0.0 } else { 1.0 }, if building { 0.35 } else { 1.0 }, 1.0, skins.0.get(&mm.0.id()).copied().unwrap_or(0) as f32),
                    shade: maps.shade.clone(),
                    tint: tints.0.get(&mm.0.id()).map(|t| Vec4::new(t.red, t.green, t.blue, 1.0)).unwrap_or(Vec4::ZERO),
                    skin_tone: looks.0.get(&mm.0.id()).map(|l| l.0).unwrap_or(Vec4::ZERO),
                    hair: looks.0.get(&mm.0.id()).map(|l| l.1).unwrap_or(Vec4::ZERO),
                },
            });
            cache.map.insert(key, h.clone());
            h
        };
        commands.entity(e).try_remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(handle));
        // and its ink line, if it is solid (not at the lowest quality: it draws each thing twice)
        if matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) && settings.quality != Quality::Low {
            let kind = if building { ink::InkKind::Building } else { ink::InkKind::Figure };
            if let Ok((mesh, skin)) = shapes.get(e) {
                if !ink::ink(&mut commands, e, mesh, skin, kind, &mut meshes, &mut ia) {
                    cache.ink_pending.push((e, kind));
                }
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------ atmosphere

/// The painter's palette of one zone's light and air.
#[derive(Clone, Copy)]
pub struct Palette {
    pub sun: Vec3,
    pub sky: Vec3,
    pub haze: Vec3,
    pub haze_sun: Vec3,
    pub density: f32,
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub cloud: Vec3,
    pub cloud_mid: Vec3,
    pub cloud_shade: Vec3,
    pub cloudiness: f32,
}

fn l3(c: u32, k: f32) -> Vec3 {
    hex(c).truncate() * k
}

/// Emberdawn's own air over every zone (3.1): the colours drawn toward a warm ash-grey, the shade deeper, the haze a
/// little thicker, so that the whole land reads as one smouldering country rather than Emberwake's bright one. The
/// halls underground (Crypt) keep their own light.
pub fn palette(zone: ZoneId) -> Palette {
    let p = palette_base(zone);
    if zone == ZoneId::Crypt {
        return p;
    }
    ash_grade(p)
}

/// Draw a palette toward ash: each colour partly to its own brightness in a warm grey, the shade light (`sky`, the
/// ambient) and the clouds darker.
pub fn ash_grade(p: Palette) -> Palette {
    let warm = Vec3::new(1.1, 0.97, 0.84);
    let g = |v: Vec3, k: f32| {
        let lum = v.dot(Vec3::new(0.3, 0.59, 0.11));
        v.lerp(warm * lum, k)
    };
    Palette {
        sun: g(p.sun, 0.3) * 0.95,
        sky: g(p.sky, 0.45) * 0.74,
        haze: g(p.haze, 0.5) * 0.86,
        haze_sun: g(p.haze_sun, 0.35),
        density: p.density * 1.15,
        zenith: g(p.zenith, 0.5) * 0.8,
        horizon: g(p.horizon, 0.45) * 0.88,
        cloud: g(p.cloud, 0.5) * 0.84,
        cloud_mid: g(p.cloud_mid, 0.5) * 0.8,
        cloud_shade: g(p.cloud_shade, 0.4) * 0.75,
        cloudiness: (p.cloudiness + 0.12).min(0.85),
    }
}

fn palette_base(zone: ZoneId) -> Palette {
    match zone {
        // ------------------------------------------------------------ the Dämmermark
        // the Gezeitengrund: sea light, bright and green-blue, the air thick with spray, a low pearl sun
        ZoneId::Tide => Palette {
            sun: l3(0xfff4e0, 1.25),
            sky: l3(0x70c0d8, 0.78),
            haze: l3(0xa8d8d8, 1.0),
            haze_sun: l3(0xfff0d8, 1.0),
            density: 0.0052,
            zenith: l3(0x2a78c0, 1.0),
            horizon: l3(0xc8ecec, 1.0),
            cloud: l3(0xffffff, 1.4),
            cloud_mid: l3(0xd8e8ec, 1.0),
            cloud_shade: l3(0x7898a8, 1.0),
            cloudiness: 0.5,
        },
        // the Titanengrab: a cold white overcast, the sun a pale disc behind it, the air grey and far-seeing
        ZoneId::Titan => Palette {
            sun: l3(0xf0f0f8, 1.05),
            sky: l3(0x8a98b0, 0.75),
            haze: l3(0xa8acb8, 1.0),
            haze_sun: l3(0xe8e8f0, 1.0),
            density: 0.0046,
            zenith: l3(0x4a5a7a, 1.0),
            horizon: l3(0xc8ccd4, 1.0),
            cloud: l3(0xe8ecf0, 1.2),
            cloud_mid: l3(0xa8b0bc, 1.0),
            cloud_shade: l3(0x5a6070, 1.0),
            cloudiness: 0.85,
        },
        // the Dämmerreich: the sun never rises here: a violet dusk, a red rim at the horizon, the first stars out
        ZoneId::Dusk => Palette {
            sun: l3(0xffb8a0, 0.78),
            sky: l3(0x5a48a8, 0.75),
            haze: l3(0x3a2a5a, 1.0),
            haze_sun: l3(0xe07a7a, 1.0),
            density: 0.0062,
            zenith: l3(0x120c34, 1.0),
            horizon: l3(0xc8607a, 1.0),
            cloud: l3(0xd8a8c8, 1.0),
            cloud_mid: l3(0x6a4a8a, 1.0),
            cloud_shade: l3(0x1a1238, 1.0),
            cloudiness: 0.45,
        },
        // the amber steppe: a low gold sun all day long, dust in the air, a pale warm sky
        ZoneId::Steppe => Palette {
            sun: l3(0xffe2a8, 1.3),
            sky: l3(0x8a9ae0, 0.7),
            haze: l3(0xdccfb8, 1.0),
            haze_sun: l3(0xffe6b0, 1.0),
            density: 0.0037,
            zenith: l3(0x3f7ad0, 1.0),
            horizon: l3(0xeee4d4, 1.0),
            cloud: l3(0xfff2d8, 1.4),
            cloud_mid: l3(0xf0d0b8, 1.0),
            cloud_shade: l3(0xa89ac0, 1.0),
            cloudiness: 0.42,
        },
        // the emerald wild: wet green air that swallows the distance, the sun coming down through it in gold
        ZoneId::Jungle => Palette {
            sun: l3(0xfff0b8, 1.18),
            sky: l3(0x62a8b8, 0.74),
            haze: l3(0x7ab8a0, 1.0),
            haze_sun: l3(0xe8ecb0, 1.0),
            density: 0.0072,
            zenith: l3(0x2a82c8, 1.0),
            horizon: l3(0xb4e4d0, 1.0),
            cloud: l3(0xfffbe8, 1.35),
            cloud_mid: l3(0xd8ead8, 1.0),
            cloud_shade: l3(0x7aa4b0, 1.0),
            cloudiness: 0.7,
        },
        // the glass desert: a white sun in a hard bleached sky, the far sand lost in glare
        ZoneId::Desert => Palette {
            sun: l3(0xfff2d8, 1.3),
            sky: l3(0x92b0f0, 0.8),
            haze: l3(0xd6ccb4, 1.0),
            haze_sun: l3(0xfff0d0, 1.0),
            density: 0.0033,
            zenith: l3(0x2a86ee, 1.0),
            horizon: l3(0xf2ead2, 1.0),
            cloud: l3(0xffffff, 1.45),
            cloud_mid: l3(0xf2ead8, 1.0),
            cloud_shade: l3(0xb8b8d0, 1.0),
            cloudiness: 0.22,
        },
        // the dragon ridge: smoke over everything, the sun a red coal in it, the shadows violet
        ZoneId::Dragon => Palette {
            sun: l3(0xff9a62, 1.2),
            sky: l3(0x8a6ab0, 0.62),
            haze: l3(0x7a4a4a, 1.0),
            haze_sun: l3(0xff9858, 1.0),
            density: 0.0068,
            zenith: l3(0x3a2a52, 1.0),
            horizon: l3(0xd8744a, 1.0),
            cloud: l3(0xffb890, 1.2),
            cloud_mid: l3(0xa85a5a, 1.0),
            cloud_shade: l3(0x3e2a44, 1.0),
            cloudiness: 0.78,
        },
        // the Himmelsbruch: high thin air, a white sun, the sky deep blue overhead and towers of cloud below the cliffs
        ZoneId::Sky => Palette {
            sun: l3(0xfff8ec, 1.35),
            sky: l3(0x7aa0ff, 0.8),
            haze: l3(0xb8d0f8, 1.0),
            haze_sun: l3(0xf4f0ff, 1.0),
            density: 0.0024,
            zenith: l3(0x1a5ad8, 1.0),
            horizon: l3(0xd8ecff, 1.0),
            cloud: l3(0xffffff, 1.55),
            cloud_mid: l3(0xe8eeff, 1.0),
            cloud_shade: l3(0x8aa0d8, 1.0),
            cloudiness: 0.55,
        },
        // the Urzeitkessel: steam and sulphur, a heavy yellow light, the volcano's smoke over half the sky
        ZoneId::Primal => Palette {
            sun: l3(0xffe0a0, 1.22),
            sky: l3(0x8ab070, 0.66),
            haze: l3(0xa8b078, 1.0),
            haze_sun: l3(0xffd890, 1.0),
            density: 0.0066,
            zenith: l3(0x4a7aa8, 1.0),
            horizon: l3(0xe0d8a0, 1.0),
            cloud: l3(0xfff0d0, 1.3),
            cloud_mid: l3(0xc8b8a0, 1.0),
            cloud_shade: l3(0x6a6a5a, 1.0),
            cloudiness: 0.72,
        },
        // the Sporenschlund: a sickly green dusk under a lid of cloud, spores drifting in the air
        ZoneId::Spore => Palette {
            sun: l3(0xd8f0c0, 0.95),
            sky: l3(0x7a5ab0, 0.7),
            haze: l3(0x4a6a68, 1.0),
            haze_sun: l3(0xb8e0a0, 1.0),
            density: 0.0085,
            zenith: l3(0x2a2a5a, 1.0),
            horizon: l3(0x6aa898, 1.0),
            cloud: l3(0xc8d8c0, 1.0),
            cloud_mid: l3(0x7a8a8a, 1.0),
            cloud_shade: l3(0x3a3050, 1.0),
            cloudiness: 0.82,
        },
        // the Kristallhain: everything clear and bright, the light broken into colours, a rose-gold sky at the rim
        ZoneId::Crystal => Palette {
            sun: l3(0xfff0f8, 1.3),
            sky: l3(0xa89af8, 0.8),
            haze: l3(0xe0d0f0, 1.0),
            haze_sun: l3(0xffe8f0, 1.0),
            density: 0.003,
            zenith: l3(0x4a6ae8, 1.0),
            horizon: l3(0xf8dcec, 1.0),
            cloud: l3(0xfff8ff, 1.5),
            cloud_mid: l3(0xf0d8f0, 1.0),
            cloud_shade: l3(0xa8a0e0, 1.0),
            cloudiness: 0.35,
        },
        // the Astralweite: no day here, only the starlit dusk of the void, violet and deep blue, a pale silver sun
        ZoneId::Astral => Palette {
            sun: l3(0xd8d8ff, 1.05),
            sky: l3(0x6a58d8, 0.85),
            haze: l3(0x2a2458, 1.0),
            haze_sun: l3(0x9a88e8, 1.0),
            density: 0.0042,
            zenith: l3(0x0a0828, 1.0),
            horizon: l3(0x5a3a9a, 1.0),
            cloud: l3(0xc8a8ff, 1.1),
            cloud_mid: l3(0x6a4aa8, 1.0),
            cloud_shade: l3(0x1a1440, 1.0),
            cloudiness: 0.4,
        },
        // Small Magic's own meadow
        ZoneId::Meadow => Palette {
            sun: l3(0xfff0d2, 1.22),
            sky: l3(0x7c92ff, 0.72),
            haze: l3(0x8fbdf6, 1.0),
            haze_sun: l3(0xe9e2d2, 1.0),
            density: 0.0036,
            zenith: l3(0x2f79e6, 1.0),
            horizon: l3(0xb9e2ff, 1.0),
            cloud: l3(0xfffaf0, 1.45),
            cloud_mid: l3(0xf6e4ee, 1.0),
            cloud_shade: l3(0x9fb4ea, 1.0),
            cloudiness: 0.6,
        },
        ZoneId::Forest => Palette {
            sun: l3(0xfff4d8, 1.1),
            sky: l3(0x6f94e8, 0.7),
            haze: l3(0x86b4c8, 1.0),
            haze_sun: l3(0xdfe6cc, 1.0),
            density: 0.0058,
            zenith: l3(0x3378d8, 1.0),
            horizon: l3(0xbadfe8, 1.0),
            cloud: l3(0xfffaf0, 1.35),
            cloud_mid: l3(0xe8e4ee, 1.0),
            cloud_shade: l3(0x93a8d8, 1.0),
            cloudiness: 0.56,
        },
        ZoneId::Ashen => Palette {
            sun: l3(0xffd2a0, 1.25),
            sky: l3(0xa88ab8, 0.6),
            haze: l3(0xc8968a, 1.0),
            haze_sun: l3(0xffd8a8, 1.0),
            density: 0.0052,
            zenith: l3(0x5a5a98, 1.0),
            horizon: l3(0xf0b890, 1.0),
            cloud: l3(0xffe0c0, 1.3),
            cloud_mid: l3(0xd8a0a0, 1.0),
            cloud_shade: l3(0x6a5878, 1.0),
            cloudiness: 0.5,
        },
        ZoneId::Frost => Palette {
            sun: l3(0xfff6ea, 1.28),
            sky: l3(0x86a0ff, 0.82),
            haze: l3(0xb4d2f4, 1.0),
            haze_sun: l3(0xf4f0e6, 1.0),
            density: 0.0042,
            zenith: l3(0x2f80ea, 1.0),
            horizon: l3(0xd6ecff, 1.0),
            cloud: l3(0xffffff, 1.4),
            cloud_mid: l3(0xeaeaf6, 1.0),
            cloud_shade: l3(0xa8bce8, 1.0),
            cloudiness: 0.58,
        },
        // the storm coast: a bright, wind-scoured sky over a grey-green sea, salt in the air
        ZoneId::Coast => Palette {
            sun: l3(0xfff2dc, 1.2),
            sky: l3(0x8aa4e8, 0.78),
            haze: l3(0xa6c2d8, 1.0),
            haze_sun: l3(0xeee8da, 1.0),
            density: 0.0046,
            zenith: l3(0x3a74c8, 1.0),
            horizon: l3(0xc8dcea, 1.0),
            cloud: l3(0xfafaf6, 1.35),
            cloud_mid: l3(0xd8dcea, 1.0),
            cloud_shade: l3(0x7a8cb4, 1.0),
            cloudiness: 0.72,
        },
        // the shadow moor: a low dim sun through green-grey fog, everything far off lost in it
        ZoneId::Moor => Palette {
            sun: l3(0xe8dcb0, 0.95),
            sky: l3(0x7a9a8a, 0.7),
            haze: l3(0x7a8c78, 1.0),
            haze_sun: l3(0xc8c8a0, 1.0),
            density: 0.0085,
            zenith: l3(0x48606a, 1.0),
            horizon: l3(0x9aae98, 1.0),
            cloud: l3(0xd8dcc8, 1.1),
            cloud_mid: l3(0xa8b0a0, 1.0),
            cloud_shade: l3(0x5a6a62, 1.0),
            cloudiness: 0.82,
        },
        ZoneId::Lake => Palette {
            sun: l3(0xffecd6, 1.2),
            sky: l3(0x8a90ff, 0.74),
            haze: l3(0x98b2f2, 1.0),
            haze_sun: l3(0xf0dcd4, 1.0),
            density: 0.0036,
            zenith: l3(0x3a6ee6, 1.0),
            horizon: l3(0xc4d8ff, 1.0),
            cloud: l3(0xfff6f0, 1.45),
            cloud_mid: l3(0xf4dcee, 1.0),
            cloud_shade: l3(0x9faaea, 1.0),
            cloudiness: 0.6,
        },
        ZoneId::Crypt => Palette {
            // (6.0: dimmer, so that the halls' own lights and the hero's glow carry the picture)
            sun: l3(0x6a58a0, 0.16),
            sky: l3(0x6a60b0, 0.27),
            haze: l3(0x120e1c, 1.0),
            haze_sun: l3(0x120e1c, 1.0),
            density: 0.03,
            zenith: l3(0x05040a, 1.0),
            horizon: l3(0x0a0812, 1.0),
            cloud: l3(0x0a0812, 1.0),
            cloud_mid: l3(0x0a0812, 1.0),
            cloud_shade: l3(0x0a0812, 1.0),
            cloudiness: 0.9,
        },
    }
}

fn lerp_pal(a: &Palette, b: &Palette, t: f32) -> Palette {
    Palette {
        sun: a.sun.lerp(b.sun, t),
        sky: a.sky.lerp(b.sky, t),
        haze: a.haze.lerp(b.haze, t),
        haze_sun: a.haze_sun.lerp(b.haze_sun, t),
        density: a.density + (b.density - a.density) * t,
        zenith: a.zenith.lerp(b.zenith, t),
        horizon: a.horizon.lerp(b.horizon, t),
        cloud: a.cloud.lerp(b.cloud, t),
        cloud_mid: a.cloud_mid.lerp(b.cloud_mid, t),
        cloud_shade: a.cloud_shade.lerp(b.cloud_shade, t),
        cloudiness: a.cloudiness + (b.cloudiness - a.cloudiness) * t,
    }
}

#[derive(Resource)]
pub struct CurrentPalette(pub Palette);

impl Default for CurrentPalette {
    fn default() -> Self {
        CurrentPalette(palette(ZoneId::Meadow))
    }
}

fn v3c(v: Vec3) -> Color {
    Color::LinearRgba(LinearRgba::rgb(v.x, v.y, v.z))
}

/// Blend toward the zone's palette and drive Bevy's sun, ambient light and fog from it (every painted shader reads
/// those), and the sky.
fn update_palette(
    real: Res<Time<Real>>,
    zone: Res<CurrentZone>,
    settings: Res<Settings>,
    mut cur: ResMut<CurrentPalette>,
    mut fog: Query<&mut DistanceFog>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut lights: Query<&mut DirectionalLight>,
    handles: Res<PaintHandles>,
    mut skies: ResMut<Assets<SkyMat>>,
    mut last: Local<Option<(ZoneId, f32)>>,
) {
    let target = palette(zone.0);
    let snap = last.is_none() || zone.0 == ZoneId::Crypt || last.is_some_and(|(z, _)| z == ZoneId::Crypt);
    let t = if snap && last.is_none_or(|(z, _)| z != zone.0) { 1.0 } else { (real.delta_secs() * 1.1).min(1.0) };
    let next = lerp_pal(&cur.0, &target, t);
    let moving = (next.sun - cur.0.sun).length() + (next.haze - cur.0.haze).length() + (next.density - cur.0.density).abs() * 100.0 > 1e-4;
    cur.0 = next;
    let p = cur.0;
    let exposure = bevy::camera::Exposure::default().exposure();
    let far_k = match settings.quality {
        Quality::Low => 1.35,
        Quality::Medium => 1.12,
        Quality::High => 1.0,
    };
    for mut f in &mut fog {
        f.color = v3c(p.haze);
        f.directional_light_color = v3c(p.haze_sun);
        f.directional_light_exponent = 3.0;
        f.falloff = FogFalloff::Exponential { density: p.density * far_k };
    }
    let amb = p.sky / exposure;
    let amb_b = amb.max_element().max(1e-3);
    ambient.color = v3c(amb / amb_b);
    ambient.brightness = amb_b;
    for mut l in &mut lights {
        let s = p.sun / exposure;
        let b = s.max_element().max(1e-3);
        l.color = v3c(s / b);
        l.illuminance = b;
    }
    let changed_zone = last.is_none_or(|(z, _)| z != zone.0);
    // (a sky made anew, for the title's view or the world, must be painted at once)
    if moving || changed_zone || handles.is_changed() {
        let oct = match settings.quality {
            Quality::Low => 3.0,
            Quality::Medium => 4.0,
            Quality::High => 5.0,
        };
        for h in &handles.sky {
            if let Some(mut s) = skies.get_mut(h) {
                s.sky = SkyU {
                    // (its alpha: how many stars show by day, in the void of the astral expanse and the rifts)
                    zenith: p.zenith.extend(match zone.0 {
                        ZoneId::Astral => 1.0,
                        ZoneId::Sky => 0.25,
                        ZoneId::Dusk => 0.7,
                        ZoneId::Tide => 0.08,
                        _ => 0.0,
                    }),
                    horizon: p.horizon.extend(1.0),
                    cloud: p.cloud.extend(1.0),
                    cloud_mid: p.cloud_mid.extend(1.0),
                    cloud_shade: p.cloud_shade.extend(1.0),
                    params: Vec4::new(p.cloudiness, oct, if zone.0 == ZoneId::Crypt { 0.0 } else { 1.0 }, 0.82),
                };
            }
        }
    }
    *last = Some((zone.0, p.density));
}

pub struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<GroundMat>::default(),
            MaterialPlugin::<GrassMat>::default(),
            MaterialPlugin::<FlowerMat>::default(),
            MaterialPlugin::<WaterMat>::default(),
            MaterialPlugin::<LeafMat>::default(),
            MaterialPlugin::<SolidMat>::default(),
            MaterialPlugin::<SkyMat>::default(),
            MaterialPlugin::<RangeMat>::default(),
            MaterialPlugin::<PaintMat>::default(),
            ink::InkPlugin,
        ))
        .init_resource::<PaintHandles>()
        .init_resource::<LandFx>()
        .init_resource::<CurrentPalette>()
        .init_resource::<ConvCache>()
        .init_resource::<TintOf>()
        .init_resource::<SkinOf>()
        .init_resource::<LookOf>()
        .add_systems(OnExit(AppState::Playing), |mut fx: ResMut<LandFx>| *fx = LandFx::default())
        .add_systems(Startup, setup_dyn_tex)
        .add_systems(Update, (update_paint_dyn, update_palette).run_if(not(in_state(AppState::Boot))))
        .add_systems(PostUpdate, convert_materials);
    }
}
