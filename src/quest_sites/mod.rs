//! What stands where the quests send the hero: the spring that is to be cleansed, the cage that is to be opened, the
//! wounded scout who waits for the salve, the caravan that is to be held. Every place an objective names
//! (`SpotLook`, `Waiting`, `Guarded` in `crate::data::quests`) and every landmark an exploration looks for
//! (`sets::MARKS`) is a set piece of a few models and painted shapes, built near the hero (as the towns are) and shown
//! as the quest has come: the spring foul before, clear after; the scout there while the salve is on its way.
//!
//! What the hero changes by a deed changes at once (with the flash of the deed); what changes otherwise (people who
//! come or go when a quest is taken or handed in) changes only where the hero does not see it, so that nobody pops up
//! before their eyes.

pub mod sets;
pub mod shapes;

use crate::combat::Player;
use crate::data::npcs::Npc;
use crate::data::quests::{def, Obj, Q, QUESTS};
use crate::data::{CharModel, School};
use crate::models::{self, AnimCtl, Look, ProcAssets};
use crate::paint::{LeafMat, PaintDynTex, PaintMaps, SolidMat, SolidU, WaterMat, WaterU};
use crate::save::Character;
use crate::states::AppState;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use crate::world::build::Flora;
use crate::world::layout::ZoneId;
use crate::world::meshgen::MeshBuf;
use crate::world::props::{Colliders, TreeKind};
use crate::world::terrain::{ground_height, Terrain};
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use sets::{Facing, Mark};
use shapes::Shape;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// How far one objective of a quest has come.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    NotTaken,
    Open,
    Done,
    Finished,
}

impl Phase {
    /// Before the deed (whether or not the quest is taken).
    fn before(self) -> bool {
        matches!(self, Phase::NotTaken | Phase::Open)
    }
}

pub fn phase(c: &Character, q: Q, i: usize) -> Phase {
    if c.quest_done(q) {
        return Phase::Finished;
    }
    if c.quest_active(q).is_none() {
        return Phase::NotTaken;
    }
    if crate::quests::objective_progress(c, q, i) >= def(q).objs[i].count() {
        Phase::Done
    } else {
        Phase::Open
    }
}

/// When a part of a place is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum When {
    Always,
    /// until the deed is done
    Before,
    /// once the deed is done (and ever after)
    After,
    /// while the quest is taken (and not yet handed in)
    Active,
    /// while the quest is taken and the objective still to do
    Open,
    /// once the objective is done, until the quest is handed in
    Done,
    /// until the quest is handed in
    Pending,
    /// until the deed is done, and only while this other quest has not been handed in (Jonte's goods: seized, or
    /// taken away by Jonte himself when he was warned)
    BeforeUnless(Q),
}

impl When {
    /// Whether it stands for good (in one state or the other), rather than coming and going with a quest's course.
    pub fn lasting(&self) -> bool {
        matches!(self, When::Always | When::Before | When::After | When::BeforeUnless(_))
    }
    pub fn holds(self, ph: Phase, c: &Character) -> bool {
        match self {
            When::Always => true,
            When::Before => ph.before(),
            When::After => !ph.before(),
            When::Active => matches!(ph, Phase::Open | Phase::Done),
            When::Open => ph == Phase::Open,
            When::Done => ph == Phase::Done,
            When::Pending => ph != Phase::Finished,
            When::BeforeUnless(o) => ph.before() && !c.quest_done(o),
        }
    }
    /// Whether it shows (or goes) at once when the deed is done before the hero's eyes.
    fn with_the_deed(self) -> bool {
        matches!(self, When::Before | When::After | When::Done | When::BeforeUnless(_))
    }
}

/// How someone stands (or lies).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Stand,
    /// standing, and now and then busy with their hands
    Work,
    Sit,
    /// lying on the ground (wounded, fevered, or a beast fallen)
    Lie,
}

/// What a height is reckoned from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anchor {
    /// the ground where the part stands
    Ground,
    /// the ground at the middle of the place (things that must lie level: a jetty)
    Root,
    /// the height above the sea (a boat at its mooring)
    Sea,
}

#[derive(Clone)]
pub enum What {
    Model(&'static str),
    Shape(Shape),
    /// a shape made for this one place (a rope ladder down its own cliff)
    Mesh(Arc<MeshBuf>),
    /// one of the world's painted trees
    Tree(TreeKind, u32),
    Folk { model: CharModel, seed: u32, tint: u32, show: &'static [&'static str], pose: Pose, old: bool },
    Beast { model: CharModel, tint: Option<u32>, pose: Pose },
    /// a fire's flames, sparks and smoke, and its light
    Fire,
    /// motes of a school drifting up (the scale is their size)
    Motes(School, f32),
    /// a pool's water: foul (green), or clear (the scale is its radius)
    Water(bool),
    /// a seal of a school (the scale is its radius); on the ground, or upright
    Seal(School, bool),
}

/// One thing of a place: what, where (in the place's own frame), turned and sized how, when it is there, and how wide
/// a circle of it blocks the way.
#[derive(Clone)]
pub struct Part {
    pub when: When,
    pub what: What,
    pub at: Vec3,
    pub anchor: Anchor,
    pub yaw: f32,
    pub tilt: Vec2,
    pub scale: f32,
    pub col: f32,
}

impl Part {
    pub fn col(&mut self, r: f32) -> &mut Self {
        self.col = r;
        self
    }
    pub fn yaw(&mut self, y: f32) -> &mut Self {
        self.yaw = y;
        self
    }
    /// Turned over about its own x (and then z): a barrel lying on its side.
    pub fn tilt(&mut self, x: f32, z: f32) -> &mut Self {
        self.tilt = Vec2::new(x, z);
        self
    }
    pub fn lift(&mut self, y: f32) -> &mut Self {
        self.at.y = y;
        self
    }
    pub fn scale(&mut self, s: f32) -> &mut Self {
        self.scale = s;
        self
    }
    /// So high over the ground at the middle of the place.
    pub fn anchor_root(&mut self, y: f32) -> &mut Self {
        self.anchor = Anchor::Root;
        self.at.y = y;
        self
    }
    /// So high over the sea.
    pub fn sea(&mut self, y: f32) -> &mut Self {
        self.anchor = Anchor::Sea;
        self.at.y = y;
        self
    }
    /// (a seal) lying on the land
    pub fn ground(&mut self) -> &mut Self {
        if let What::Seal(s, _) = self.what {
            self.what = What::Seal(s, true);
        }
        self
    }
    /// (someone) grey-haired
    pub fn old(&mut self) -> &mut Self {
        if let What::Folk { old, .. } = &mut self.what {
            *old = true;
        }
        self
    }
}

/// The parts of one place, laid out in its frame.
pub struct Kit<'a> {
    parts: Vec<Part>,
    t: &'a Terrain,
    at: Vec2,
    yaw: f32,
    pub zone: ZoneId,
}

impl<'a> Kit<'a> {
    fn push(&mut self, when: When, what: What, x: f32, z: f32, scale: f32) -> &mut Part {
        self.parts.push(Part { when, what, at: Vec3::new(x, 0.0, z), anchor: Anchor::Ground, yaw: 0.0, tilt: Vec2::ZERO, scale, col: 0.0 });
        self.parts.last_mut().unwrap()
    }
    pub fn model(&mut self, when: When, m: sets::M, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Model(m.0), x, z, m.1)
    }
    pub fn shape(&mut self, when: When, s: Shape, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Shape(s), x, z, 1.0)
    }
    pub fn mesh(&mut self, when: When, mb: MeshBuf) -> &mut Part {
        self.push(when, What::Mesh(Arc::new(mb)), 0.0, 0.0, 1.0).anchor_root(0.0)
    }
    pub fn tree(&mut self, when: When, kind: TreeKind, variant: u32, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Tree(kind, variant), x, z, 1.0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn folk(&mut self, when: When, model: CharModel, seed: u32, tint: u32, show: &'static [&'static str], pose: Pose, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Folk { model, seed, tint, show, pose, old: false }, x, z, 1.0)
    }
    pub fn beast(&mut self, when: When, model: CharModel, tint: Option<u32>, pose: Pose, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Beast { model, tint, pose }, x, z, 1.0)
    }
    pub fn fire(&mut self, when: When, x: f32, z: f32, y: f32) -> &mut Part {
        self.push(when, What::Fire, x, z, 1.0).lift(y)
    }
    pub fn motes(&mut self, when: When, school: School, rate: f32, x: f32, y: f32, z: f32) -> &mut Part {
        self.push(when, What::Motes(school, rate), x, z, 0.2).lift(y)
    }
    pub fn seal(&mut self, when: When, school: School, r: f32, x: f32, y: f32, z: f32) -> &mut Part {
        self.push(when, What::Seal(school, false), x, z, r).lift(y)
    }
    /// A seal lying in the grass (its light on the ground about a thing).
    pub fn ground_seal(&mut self, when: When, school: School, r: f32, x: f32, z: f32) -> &mut Part {
        self.push(when, What::Seal(school, true), x, z, r).lift(0.06)
    }
    /// A pool's water, level, a little over the highest ground under it (its rim of stones hides the edge).
    pub fn water(&mut self, when: When, foul: bool, r: f32, x: f32, z: f32) -> &mut Part {
        let mut top = f32::MIN;
        for k in 0..9 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let p = if k == 8 { Vec2::new(x, z) } else { Vec2::new(x + a.cos() * r * 0.8, z + a.sin() * r * 0.8) };
            top = top.max(self.ground_at(p));
        }
        self.push(when, What::Water(foul), x, z, r).sea(top + 0.16)
    }
    /// A point of the place's frame, in the world.
    pub fn world(&self, x: f32, z: f32) -> Vec2 {
        to_world(self.at, self.yaw, Vec2::new(x, z))
    }
    /// A point of the world, in the place's frame.
    pub fn local(&self, w: Vec2) -> Vec2 {
        let d = w - self.at;
        let (s, c) = self.yaw.sin_cos();
        Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c)
    }
    pub fn ground_at(&self, l: Vec2) -> f32 {
        let w = self.world(l.x, l.y);
        ground_height(self.t, w.x, w.y)
    }
    /// The land's own height here (without the walks built over it).
    pub fn land_at(&self, l: Vec2) -> f32 {
        let w = self.world(l.x, l.y);
        self.t.height(w.x, w.y)
    }
    pub fn root_ground(&self) -> f32 {
        ground_height(self.t, self.at.x, self.at.y)
    }
    /// The turn (in the place's frame) that points a part standing here toward a point of the world.
    pub fn face_world(&self, x: f32, z: f32, target: Vec2) -> f32 {
        let d = target - self.world(x, z);
        d.x.atan2(d.y) - self.yaw
    }
    /// Points along +z from `from`, a metre apart, each this far over the ground, down to the water (or for `len`).
    pub fn down_the_slope(&self, from: f32, len: f32, lift: f32) -> Vec<Vec3> {
        let base = self.root_ground();
        let mut v = Vec::new();
        let mut z = from;
        while z <= from + len {
            let h = self.ground_at(Vec2::new(0.0, z));
            v.push(Vec3::new(0.0, h.max(crate::world::layout::WATER_Y - 0.3) + lift - base, z));
            if h < crate::world::layout::WATER_Y - 0.2 {
                break;
            }
            z += 1.0;
        }
        v
    }
}

/// A point of a place's frame (turned by `yaw`), in the world.
fn to_world(at: Vec2, yaw: f32, l: Vec2) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    at + Vec2::new(l.x * c + l.y * s, -l.x * s + l.y * c)
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Use(crate::data::quests::SpotLook),
    Courier(crate::data::quests::Waiting),
    Defend(crate::data::quests::Guarded),
    Mark(Mark),
}

/// A place the quests send the hero to, and what stands there.
pub struct Site {
    pub at: Vec2,
    pub yaw: f32,
    pub quest: Option<(Q, usize)>,
    pub kind: Kind,
}

impl Site {
    /// Its parts, laid out on the land.
    pub fn parts(&self, t: &Terrain) -> Vec<Part> {
        let mut k = Kit { parts: Vec::new(), t, at: self.at, yaw: self.yaw, zone: t.zone(self.at.x, self.at.y) };
        match self.kind {
            Kind::Use(l) => sets::use_parts(&mut k, l),
            Kind::Courier(w) => sets::courier_parts(&mut k, w),
            Kind::Defend(g) => sets::defend_parts(&mut k, g),
            Kind::Mark(m) => sets::mark_parts(&mut k, m),
        }
        k.parts
    }
    fn phase(&self, c: &Character) -> Phase {
        self.quest.map(|(q, i)| phase(c, q, i)).unwrap_or(Phase::NotTaken)
    }
    /// Where in the world a part of it stands.
    pub fn part_at(&self, p: &Part) -> Vec2 {
        to_world(self.at, self.yaw, Vec2::new(p.at.x, p.at.z))
    }
}

/// The direction a place faces (its +z), as a turn about y.
fn yaw_of(f: Facing, at: Vec2, giver: Option<Npc>, t: &Terrain) -> f32 {
    let dir = match f {
        Facing::Giver => giver.map(|g| crate::data::npcs::pos(g) - at),
        Facing::Toward(p) => Some(p - at),
        Facing::Downhill => {
            let low = (0..24)
                .map(|k| {
                    let a = k as f32 / 24.0 * std::f32::consts::TAU;
                    let d = Vec2::new(a.cos(), a.sin());
                    let h = t.height(at.x + d.x * 9.0, at.y + d.y * 9.0) + t.height(at.x + d.x * 16.0, at.y + d.y * 16.0);
                    (h, d)
                })
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            low.map(|l| l.1)
        }
        Facing::FromRoad => {
            let r = |p: Vec2| crate::world::terrain::road_distance(p);
            let e = 1.0;
            Some(Vec2::new(r(at + Vec2::X * e) - r(at - Vec2::X * e), r(at + Vec2::Y * e) - r(at - Vec2::Y * e)))
        }
    };
    dir.filter(|d| d.length() > 1e-3).map(|d| d.x.atan2(d.y)).unwrap_or(0.0)
}

fn make_sites(t: &Terrain) -> Vec<Site> {
    let mut v = Vec::new();
    for q in QUESTS {
        for (i, o) in q.objs.iter().enumerate() {
            let (kind, facing, at) = match *o {
                Obj::Use { x, z, look, .. } => (Kind::Use(look), sets::facing_use(look), Vec2::new(x, z)),
                Obj::Courier { x, z, to, .. } => (Kind::Courier(to), sets::facing_courier(to), Vec2::new(x, z)),
                Obj::Defend { x, z, guard, .. } => (Kind::Defend(guard), sets::facing_defend(guard), Vec2::new(x, z)),
                _ => continue,
            };
            v.push(Site { at, yaw: yaw_of(facing, at, Some(q.giver), t), quest: Some((q.id, i)), kind });
        }
    }
    for (m, at, quest, facing) in sets::MARKS {
        v.push(Site { at: *at, yaw: yaw_of(*facing, *at, None, t), quest: *quest, kind: Kind::Mark(*m) });
    }
    v
}

/// Every place the quests send the hero to (the land is the same every time, and so are they).
pub fn sites(t: &Terrain) -> &'static [Site] {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    SITES.get_or_init(|| make_sites(t))
}

/// The ground the places keep clear of the world's bushes, trees and boulders (so that none grows into a spring's
/// rim or before a cage), as circles: known from the quests alone, before the land is made.
pub fn clearings() -> &'static [(Vec2, f32)] {
    static C: OnceLock<Vec<(Vec2, f32)>> = OnceLock::new();
    C.get_or_init(|| {
        let mut v = Vec::new();
        for q in QUESTS {
            for o in q.objs {
                match *o {
                    Obj::Use { x, z, .. } => v.push((Vec2::new(x, z), 3.5)),
                    Obj::Courier { x, z, to, .. } if to != crate::data::quests::Waiting::Town => v.push((Vec2::new(x, z), 7.0)),
                    Obj::Defend { x, z, radius, .. } => v.push((Vec2::new(x, z), radius.min(10.0))),
                    _ => {}
                }
            }
        }
        for (m, at, _, _) in sets::MARKS {
            let r = match m {
                Mark::TrollBridge => 0.0,
                Mark::Barrows => 14.0,
                Mark::GoblinCamp | Mark::DryadGrove | Mark::GorgeMouth => 12.0,
                _ => 8.0,
            };
            v.push((*at, r));
        }
        v
    })
}

/// Whether a point is on ground a place keeps clear.
pub fn cleared(p: Vec2) -> bool {
    clearings().iter().any(|(c, r)| p.distance_squared(*c) < r * r)
}

/// Where the glint over a quest's deed hangs: before the thing to be done, toward whoever comes, at a hand's height
/// (the thing itself may be a well, a stone, a pillar: the glint is not to be hidden in it).
pub fn glint_at(t: &Terrain, q: Q, i: usize) -> Vec3 {
    let Some(s) = sites(t).iter().find(|s| s.quest == Some((q, i)) && matches!(s.kind, Kind::Use(_))) else { return Vec3::new(0.0, 1.5, 0.0) };
    let solid = s.parts(t).iter().filter(|p| p.col > 0.0 && Vec2::new(p.at.x, p.at.z).length() < 0.5).map(|p| p.col).fold(0.0, f32::max);
    let l = Vec2::new(0.0, if solid > 0.0 { solid + 0.45 } else { 0.0 });
    let w = to_world(Vec2::ZERO, s.yaw, l);
    Vec3::new(w.x, 1.45, w.y)
}

// ------------------------------------------------------------------------------------------------ in the world

/// A place standing near the hero: its parts, which of them are up, and how far its quest had come when last looked.
#[derive(Component)]
pub struct SiteRoot {
    site: usize,
    parts: Vec<Part>,
    live: Vec<Option<Entity>>,
    last: Phase,
}

/// Someone (or some beast) of a place, at what they do.
#[derive(Component)]
pub struct SiteFolk {
    pose: Pose,
    cd: f32,
}

/// The meshes and materials the places share.
#[derive(Resource, Default)]
struct SiteAssets {
    mat: Option<Handle<StandardMaterial>>,
    meshes: HashMap<Shape, Handle<Mesh>>,
    disc: Option<Handle<Mesh>>,
    water: Option<[Handle<WaterMat>; 2]>,
    leaf: Option<Handle<LeafMat>>,
    bark: Option<Handle<SolidMat>>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct SiteCtx<'w> {
    server: Res<'w, AssetServer>,
    pa: Res<'w, ProcAssets>,
    vfxa: Res<'w, VfxAssets>,
    meshes: ResMut<'w, Assets<Mesh>>,
    std: ResMut<'w, Assets<StandardMaterial>>,
    waters: ResMut<'w, Assets<WaterMat>>,
    leaves: ResMut<'w, Assets<LeafMat>>,
    solids: ResMut<'w, Assets<SolidMat>>,
    maps: Option<Res<'w, PaintMaps>>,
    dyn_tex: Res<'w, PaintDynTex>,
    flora: Option<Res<'w, Flora>>,
    assets: ResMut<'w, SiteAssets>,
}

impl SiteCtx<'_> {
    fn mat(&mut self) -> Handle<StandardMaterial> {
        let std = &mut self.std;
        self.assets.mat.get_or_insert_with(|| std.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.85, ..default() })).clone()
    }
    fn shape(&mut self, s: Shape) -> Handle<Mesh> {
        if let Some(h) = self.assets.meshes.get(&s) {
            return h.clone();
        }
        let h = self.meshes.add(shapes::build(s).build());
        self.assets.meshes.insert(s, h.clone());
        h
    }
    fn water(&mut self, foul: bool) -> Option<Handle<WaterMat>> {
        if self.assets.water.is_none() {
            let maps = self.maps.as_ref()?;
            let pd = self.dyn_tex.0.clone();
            let mut mk = |deep: u32, shallow: u32, sky_low: u32, sky_high: u32| {
                self.waters.add(WaterMat {
                    pd: pd.clone(),
                    height: maps.height.clone(),
                    kind: maps.kind.clone(),
                    zone: maps.zone.clone(),
                    shade: maps.shade.clone(),
                    water: WaterU { deep: hex4(deep), shallow: hex4(shallow), sky_low: hex4(sky_low), sky_high: hex4(sky_high) },
                })
            };
            // (the foul water is green as bile, and so murky that even the sky in it is green; the clean as clear as
            // the world's other water)
            let foul_mat = mk(0x2e4a0e, 0x8cc030, 0xb4d468, 0x5a8a24);
            let clear_mat = mk(0x2a78a4, 0x6fd0c4, 0xb9e2ff, 0x3f86ea);
            self.assets.water = Some([foul_mat, clear_mat]);
        }
        self.assets.water.as_ref().map(|w| w[if foul { 0 } else { 1 }].clone())
    }
    fn disc(&mut self) -> Handle<Mesh> {
        let meshes = &mut self.meshes;
        self.assets.disc.get_or_insert_with(|| meshes.add(Circle::new(1.0).mesh().resolution(28).build())).clone()
    }
    fn tree_mats(&mut self) -> (Handle<LeafMat>, Handle<SolidMat>) {
        let pd = self.dyn_tex.0.clone();
        let leaves = &mut self.leaves;
        let leaf = self.assets.leaf.get_or_insert_with(|| leaves.add(LeafMat { pd })).clone();
        let solids = &mut self.solids;
        let bark = self.assets.bark.get_or_insert_with(|| solids.add(SolidMat { solid: SolidU { kind: Vec4::new(0.0, 2.2, 5.0, 0.35), moss: Vec4::new(0.165, 0.42, 0.18, 1.0) } })).clone();
        (leaf, bark)
    }
}

fn hex4(c: u32) -> Vec4 {
    let l = lin_hex(c);
    Vec4::new(l.red, l.green, l.blue, 1.0)
}

/// Put up one part of a place, as a child of its root.
fn spawn_part(commands: &mut Commands, ctx: &mut SiteCtx, t: &Terrain, root: Entity, site: &Site, root_y: f32, p: &Part) -> Option<Entity> {
    let w = site.part_at(p);
    let y = match p.anchor {
        Anchor::Ground => ground_height(t, w.x, w.y) + p.at.y,
        Anchor::Root => root_y + p.at.y,
        Anchor::Sea => p.at.y,
    };
    let rot = Quat::from_rotation_y(p.yaw) * Quat::from_rotation_x(p.tilt.x) * Quat::from_rotation_z(p.tilt.y);
    let tf = Transform::from_xyz(p.at.x, y - root_y, p.at.z).with_rotation(rot).with_scale(Vec3::splat(p.scale));
    let e = match &p.what {
        What::Model(path) => {
            let scene: Handle<bevy::world_serialization::WorldAsset> = ctx.server.load(GltfAssetLabel::Scene(0).from_asset(*path));
            commands.spawn((WorldAssetRoot(scene), tf, crate::world::towns::WorldModel)).id()
        }
        What::Shape(s) => {
            let (m, mat) = (ctx.shape(*s), ctx.mat());
            commands.spawn((Mesh3d(m), MeshMaterial3d(mat), tf, NotShadowCaster)).id()
        }
        What::Mesh(mb) => {
            let m = ctx.meshes.add((**mb).clone().build());
            let mat = ctx.mat();
            commands.spawn((Mesh3d(m), MeshMaterial3d(mat), tf, NotShadowCaster)).id()
        }
        What::Tree(kind, variant) => {
            let flora = ctx.flora.as_ref()?;
            let proto = flora.protos.get(&(*kind, *variant)).or_else(|| flora.protos.get(&(*kind, 0)))?;
            let (near, wood) = (proto.near.clone(), proto.wood.clone());
            let (leaf, bark) = ctx.tree_mats();
            let e = commands.spawn((tf, Visibility::default())).id();
            if let Some((m, aabb)) = near {
                let c = commands.spawn((Mesh3d(m), MeshMaterial3d(leaf), Transform::IDENTITY, aabb, VisibilityRange::abrupt(0.0, 150.0), NotShadowCaster)).id();
                commands.entity(e).add_child(c);
            }
            if let Some(m) = wood {
                let c = commands.spawn((Mesh3d(m), MeshMaterial3d(bark), Transform::IDENTITY, VisibilityRange::abrupt(0.0, 150.0), NotShadowCaster)).id();
                commands.entity(e).add_child(c);
            }
            e
        }
        What::Folk { model, seed, tint, show, pose, old } => {
            let e = commands.spawn((tf.with_scale(Vec3::ONE), Visibility::default(), AnimCtl { rate: 1.0, ..default() }, SiteFolk { pose: *pose, cd: 2.0 + (*seed % 5) as f32 })).id();
            let mut app = crate::appearance::Appearance::from_seed(*seed as u64 * 2654435761 + 977);
            if *old {
                app.hair_col = 8 + (*seed % 2) as u8;
            }
            let show: Vec<String> = show.iter().map(|s| s.to_string()).collect();
            let gear = crate::gear::npc_gear(&app, *model, show.clone(), Some(srgb_hex(*tint).to_linear()), &mut ctx.meshes);
            let look = Look { show, tint: None, glow: None, ghost: false, skin: 0, gear: Some(Arc::new(gear)) };
            models::spawn_visual(commands, &ctx.server, e, *model, p.scale * app.scale(), look, &ctx.pa, &mut ctx.meshes);
            e
        }
        What::Beast { model, tint, pose } => {
            let e = commands.spawn((tf.with_scale(Vec3::ONE), Visibility::default(), AnimCtl { rate: 1.0, ..default() }, SiteFolk { pose: *pose, cd: 3.0 })).id();
            let look = Look { show: vec![], tint: tint.map(srgb_hex), glow: None, ghost: false, skin: 0, gear: None };
            models::spawn_visual(commands, &ctx.server, e, *model, p.scale, look, &ctx.pa, &mut ctx.meshes);
            e
        }
        What::Fire => {
            let e = commands
                .spawn((tf, Visibility::default(), vfx::Emitter { school: School::Fire, rate: 22.0 * p.scale, acc: 0.0, size: 0.32 * p.scale, life: 0.75, speed: 0.9, smoke: true }))
                .id();
            let light = commands
                .spawn((
                    PointLight { color: Color::srgb(1.0, 0.62, 0.3), intensity: 90_000.0, range: 12.0, shadow_maps_enabled: false, ..default() },
                    Transform::from_xyz(0.0, 0.8, 0.0),
                    crate::world::towns::Flicker,
                ))
                .id();
            commands.entity(e).add_child(light);
            e
        }
        What::Motes(school, rate) => commands
            .spawn((tf.with_scale(Vec3::ONE), Visibility::default(), vfx::Emitter { school: *school, rate: *rate, acc: 0.0, size: p.scale, life: 1.8, speed: 0.35, smoke: false }))
            .id(),
        What::Water(foul) => {
            let mat = ctx.water(*foul)?;
            let disc = ctx.disc();
            commands.spawn((Mesh3d(disc), MeshMaterial3d(mat), tf.with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), NotShadowCaster)).id()
        }
        What::Seal(school, on_ground) => {
            use crate::magic::seal::{spawn as seal, Seal};
            let mut s = Seal::new(*school, p.scale, 1.2, f32::INFINITY).spin(0.18).strength(0.7);
            if *on_ground {
                s = s.on_ground();
            }
            return Some(seal(commands, s, tf.with_scale(Vec3::ONE), Some(root)));
        }
    };
    // (people and beasts stand in the way while they are there, and so do the wagons a quest brings: their circles
    // come and go with them; see `site_blockers`)
    let block = match &p.what {
        What::Folk { .. } => 0.42,
        What::Beast { model, .. } => if *model == CharModel::Horse { 0.85 } else { 0.6 },
        _ if !p.when.lasting() => p.col,
        _ => 0.0,
    };
    if block > 0.0 {
        commands.entity(e).try_insert(Blocker { at: w, r: block });
    }
    commands.entity(root).add_child(e);
    Some(e)
}

/// A thing of a place that blocks the way only while it stands (see `spawn_part`).
#[derive(Component)]
struct Blocker {
    at: Vec2,
    r: f32,
}

/// The world's passing colliders follow the blockers that stand: rebuilt whenever one comes or goes.
fn site_blockers(added: Query<(), Added<Blocker>>, mut gone: RemovedComponents<Blocker>, all: Query<&Blocker>, colliders: Option<ResMut<Colliders>>) {
    let changed = !added.is_empty() | (gone.read().count() > 0);
    let Some(mut cols) = colliders else { return };
    if !changed {
        return;
    }
    cols.transient = all.iter().map(|b| crate::world::props::Collider { center: b.at, radius: b.r }).collect();
}

/// The places near the hero stand, as far as their quests have come; those left behind are taken down.
#[allow(clippy::too_many_arguments)]
fn stream_sites(
    mut commands: Commands,
    time: Res<Time>,
    character: Res<Character>,
    terrain: Option<Res<Terrain>>,
    player: Query<&Transform, With<Player>>,
    cam: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    mut roots: Query<(Entity, &mut SiteRoot)>,
    mut ctx: SiteCtx,
    mut tick: Local<f32>,
) {
    *tick -= time.delta_secs();
    if *tick > 0.0 && !character.is_changed() {
        return;
    }
    *tick = 0.4;
    let Some(t) = terrain else { return };
    let Ok(ptf) = player.single() else { return };
    let p = Vec2::new(ptf.translation.x, ptf.translation.z);
    let fwd = cam.iter().next().map(|c| {
        let f = c.forward();
        Vec2::new(f.x, f.z).normalize_or_zero()
    });
    let all = sites(&t);
    let mut up = vec![false; all.len()];
    for (e, mut root) in &mut roots {
        let s = &all[root.site];
        let d = s.at.distance(p);
        if d > 190.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        up[root.site] = true;
        let ph = s.phase(&character);
        // (what the hero just did here shows at once; anything else waits until the hero does not see it)
        let deed = ph.before() != root.last.before() || (root.last == Phase::Open && ph == Phase::Done);
        let unseen = d > 75.0 || fwd.is_some_and(|f| d > 14.0 && f.dot((s.at - p) / d) < 0.1);
        let root_y = ground_height(&t, s.at.x, s.at.y);
        for k in 0..root.parts.len() {
            let want = root.parts[k].when.holds(ph, &character);
            let have = root.live[k].is_some();
            if want == have || !(unseen || (deed && root.parts[k].when.with_the_deed())) {
                continue;
            }
            if want {
                let part = root.parts[k].clone();
                root.live[k] = spawn_part(&mut commands, &mut ctx, &t, e, s, root_y, &part);
                if !unseen && !matches!(s.kind, Kind::Use(_)) {
                    // (what is handed over appears with a little burst, as the deed's own flash does at a quest's spot)
                    let w = s.part_at(&part);
                    vfx::aoe_burst(&mut commands, &ctx.vfxa, Vec3::new(w.x, ground_height(&t, w.x, w.y) + 0.4, w.y), 1.2, School::Holy, 0.6);
                }
            } else if let Some(x) = root.live[k].take() {
                commands.entity(x).try_despawn();
            }
        }
        root.last = ph;
    }
    for (i, s) in all.iter().enumerate() {
        if up[i] || s.at.distance(p) > 160.0 {
            continue;
        }
        let root_y = ground_height(&t, s.at.x, s.at.y);
        let e = commands.spawn((Transform::from_xyz(s.at.x, root_y, s.at.y).with_rotation(Quat::from_rotation_y(s.yaw)), Visibility::default(), DespawnOnExit(AppState::Playing))).id();
        let parts = s.parts(&t);
        let ph = s.phase(&character);
        let live = parts.iter().map(|part| if part.when.holds(ph, &character) { spawn_part(&mut commands, &mut ctx, &t, e, s, root_y, part) } else { None }).collect();
        commands.entity(e).try_insert(SiteRoot { site: i, parts, live, last: ph });
    }
}

/// The people of the places at what they do: sitting, lying, now and then busy with their hands.
fn folk_at_work(time: Res<Time>, mut q: Query<(&mut SiteFolk, &mut AnimCtl)>) {
    let dt = time.delta_secs();
    for (mut f, mut anim) in &mut q {
        match f.pose {
            Pose::Sit => anim.hold = Some(crate::assets::Anim::Sit),
            Pose::Lie => anim.dead = true,
            Pose::Stand => {}
            Pose::Work => {
                f.cd -= dt;
                if f.cd <= 0.0 {
                    f.cd = 5.0 + (f.cd * 13.0).rem_euclid(4.0);
                    anim.play = Some(if f.cd > 7.0 { crate::assets::Anim::Use } else { crate::assets::Anim::Interact });
                }
            }
        }
    }
}

/// The solid things of the places block the way (once, when the world's colliders are made).
fn add_site_colliders(terrain: Option<Res<Terrain>>, colliders: Option<ResMut<Colliders>>) {
    let (Some(t), Some(mut cols)) = (terrain, colliders) else { return };
    for (at, r) in solid_circles(&t) {
        cols.add(at, r);
    }
    // (the troll bridge's rails: one walks over it from rim to rim, and neither steps off it into the gully nor, from
    // the stream below, up onto it; its ends stay open)
    let (a, b, half) = crate::world::layout::TROLL_DECK;
    let (len, dir) = (a.distance(b), (b - a).normalize());
    let mut s = 1.6;
    while s < len - 1.6 {
        for side in [-1.0, 1.0] {
            cols.add(a + dir * s + dir.perp() * side * (half + 0.35), 0.35);
        }
        s += 0.7;
    }
}

/// The circles the places' lasting things block (those that come and go with a quest do not: a wagon gone would
/// leave an unseen wall).
pub fn solid_circles(t: &Terrain) -> Vec<(Vec2, f32)> {
    let mut v: Vec<(Vec2, f32)> = Vec::new();
    for s in sites(t) {
        for p in s.parts(t) {
            if p.col > 0.0 && matches!(p.when, When::Always | When::Before | When::After | When::BeforeUnless(_)) {
                let at = s.part_at(&p);
                if !v.iter().any(|(c, _)| c.distance(at) < 0.2) {
                    v.push((at, p.col));
                }
            }
        }
    }
    v
}

pub struct QuestSitesPlugin;

impl Plugin for QuestSitesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SiteAssets>()
            .add_systems(Update, add_site_colliders.run_if(resource_added::<Colliders>))
            .add_systems(Update, (stream_sites, folk_at_work, site_blockers).chain().run_if(in_state(AppState::Playing)));
    }
}

/// A tour of the places for the screenshot harness (`EMBERDAWN_AUTOTEST=sites`): each seen from before it, as its
/// quest stands untaken or open, and again once its deed is done. `EMBERDAWN_SITES` (names of looks, comma
/// separated) keeps the tour to some of them; `EMBERDAWN_SITES_BACK` sets how far back the camera stands.
pub fn tour() -> Vec<crate::devtools::Step> {
    use crate::devtools::Step::{self, *};
    static TOUR: OnceLock<Vec<Step>> = OnceLock::new();
    TOUR.get_or_init(|| {
        let t = crate::world::terrain::generate();
        let all = sites(&t);
        let only: Vec<String> = std::env::var("EMBERDAWN_SITES").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        let name = |s: &Site| match s.kind {
            Kind::Use(l) => format!("{l:?}"),
            Kind::Courier(w) => format!("{w:?}"),
            Kind::Defend(g) => format!("{g:?}"),
            Kind::Mark(m) => format!("{m:?}"),
        };
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        // (each seen from the south at a little over head height, the camera held there, the hero standing beside
        // it for its size; the big ones from farther back)
        // (`EMBERDAWN_SITES_NEAR` puts the hero beside it for its size; otherwise the hero waits out of the picture,
        // behind the camera, where the foes about the place do not see them)
        let near = std::env::var("EMBERDAWN_SITES_NEAR").is_ok();
        let look_at = |s: &Site| -> Vec<Step> {
            let (h, back): (f32, f32) = match s.kind {
                Kind::Use(_) => (3.0, 8.5),
                Kind::Courier(_) => (3.6, 11.0),
                Kind::Defend(_) | Kind::Mark(_) => (6.5, 20.0),
            };
            let back = std::env::var("EMBERDAWN_SITES_BACK").ok().and_then(|v| v.parse().ok()).unwrap_or(back);
            // (over a dune or a bank between, the camera is raised to see over it)
            let base = t.height(s.at.x, s.at.y);
            let rise = (0..=8).map(|k| t.height(s.at.x, s.at.y + back * k as f32 / 8.0) - base).fold(0.0f32, f32::max);
            let h = h.max(rise + 2.0);
            let offs: &[Vec2] = if near {
                &[Vec2::new(3.0, 2.4), Vec2::new(-3.0, 2.4), Vec2::new(4.5, 0.0), Vec2::new(-4.5, 0.0), Vec2::new(0.0, 4.0)]
            } else {
                &[Vec2::new(0.0, 45.0), Vec2::new(25.0, 40.0), Vec2::new(-25.0, 40.0), Vec2::new(0.0, 70.0), Vec2::new(40.0, 60.0)]
            };
            let side = offs.iter().map(|o| s.at + *o).find(|p| t.walkable(p.x, p.y) && t.height(p.x, p.y) > 0.2).unwrap_or(s.at + offs[0]);
            vec![Tp(side.x, side.y), Aerial(s.at.x, s.at.y, h, back)]
        };
        let mut v = vec![Wait(2.0), Level(40), Gear(3), Hud(false), Wait(1.0)];
        let mut k = 0;
        while k < all.len() {
            let s = &all[k];
            // (the places of one quest are seen together: all before, then all after)
            let group: Vec<usize> = match s.quest {
                Some((q, _)) if !matches!(s.kind, Kind::Mark(_)) => (k..all.len()).take_while(|j| all[*j].quest.map(|x| x.0) == Some(q) && !matches!(all[*j].kind, Kind::Mark(_))).collect(),
                _ => vec![k],
            };
            k += group.len();
            let wanted: Vec<usize> = group.iter().copied().filter(|j| only.is_empty() || only.iter().any(|o| name(&all[*j]).contains(o.as_str()))).collect();
            if wanted.is_empty() {
                continue;
            }
            let q = all[wanted[0]].quest.filter(|_| !matches!(all[wanted[0]].kind, Kind::Mark(_))).map(|x| x.0);
            v.extend([Aerial(0.0, 0.0, 0.0, 0.0), Tp(0.0, 0.0), Wait(1.5)]);
            if let Some(q) = q {
                v.push(Accept(q));
            }
            let look = |j: usize| -> Vec<Step> { look_at(&all[j]) };
            for j in &wanted {
                v.extend(look(*j));
                v.extend([Wait(4.0), Shot(leak(format!("{}_{}_{}a", j, name(&all[*j]), q.map(|q| format!("{q:?}")).unwrap_or_default())))]);
            }
            if let Some(q) = q {
                v.extend([Finish(q), Wait(2.0)]);
                for j in &wanted {
                    v.extend(look(*j));
                    v.extend([Wait(2.5), Shot(leak(format!("{}_{}_{q:?}b", j, name(&all[*j]))))]);
                }
            }
        }
        // (the last picture is written a moment after it is taken)
        v.extend([Wait(4.0), Exit]);
        v
    })
    .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::quests::{SpotLook, Waiting};
    use crate::world::town_plan::{plans, Role};

    fn land() -> &'static Terrain {
        static T: OnceLock<Terrain> = OnceLock::new();
        T.get_or_init(crate::world::terrain::generate)
    }

    fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        p.distance(a + ab * t)
    }

    /// Every place a quest sends the hero to shows what its text says is there: the thing a deed is done to (and the
    /// deed changes it), whoever waits at the end of a ride, the thing that is to be held.
    #[test]
    fn every_place_shows_its_thing() {
        let t = land();
        let all = sites(t);
        let c = Character::default();
        let mut bad = Vec::new();
        for q in QUESTS {
            for (i, o) in q.objs.iter().enumerate() {
                if !matches!(o, Obj::Use { .. } | Obj::Courier { .. } | Obj::Defend { .. }) {
                    continue;
                }
                let Some(s) = all.iter().find(|s| s.quest == Some((q.id, i)) && !matches!(s.kind, Kind::Mark(_))) else {
                    bad.push(format!("{:?} #{i}: no place", q.id));
                    continue;
                };
                let parts = s.parts(t);
                // (what stands for good at the same place counts too: the stump a seed bag lies on)
                let lasting: usize = all.iter().filter(|o| o.at.distance(s.at) < 1.5).map(|o| o.parts(t).iter().filter(|p| p.when == When::Always).count()).sum();
                let shown = |ph: Phase| parts.iter().filter(|p| p.when.holds(ph, &c)).count() + lasting;
                match s.kind {
                    Kind::Use(l) => {
                        // (something there before the deed and after it, and the deed shows; but the ridge's own fire
                        // stays as it was when a blade has been held into it)
                        let changes = parts.iter().any(|p| p.when.holds(Phase::Open, &c) != p.when.holds(Phase::Done, &c));
                        if shown(Phase::Open) == 0 || shown(Phase::Done) == 0 || !(changes || l == SpotLook::AshVent) {
                            bad.push(format!("{:?} #{i}: {l:?} shows nothing, or no change", q.id));
                        }
                    }
                    Kind::Courier(w) => {
                        let (_, r) = o.place().unwrap();
                        let folk = parts.iter().any(|p| matches!(p.what, What::Folk { .. }) && p.when.holds(Phase::Open, &c));
                        let stands_there = crate::data::npcs::NPCS.iter().any(|d| crate::data::npcs::pos(d.id).distance(s.at) < r);
                        let town = plans().iter().any(|p| p.outside(s.at) <= 0.0);
                        if !(folk || (stands_there && !parts.is_empty()) || (w == Waiting::Town && town)) {
                            bad.push(format!("{:?}: nobody waits for the rider ({w:?})", q.id));
                        }
                    }
                    Kind::Defend(g) => {
                        if !parts.iter().any(|p| matches!(p.what, What::Model(_) | What::Shape(_)) && p.when.holds(Phase::Open, &c)) {
                            bad.push(format!("{:?}: nothing to hold ({g:?})", q.id));
                        }
                    }
                    Kind::Mark(_) => {}
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// What the places put up stands on land, clear of the roads (half of a road stays free), of the towns' houses and
    /// walls, of the world's other placed things, of the people who stand there, and of each other.
    #[test]
    fn set_pieces_stand_clear() {
        let t = land();
        let mut bad = Vec::new();
        let mut circles: Vec<(usize, Vec2, f32)> = Vec::new();
        for (k, s) in sites(t).iter().enumerate() {
            for p in s.parts(t) {
                if p.col > 0.0 {
                    circles.push((k, s.part_at(&p), p.col));
                }
            }
        }
        for (k, at, r) in &circles {
            let who = || format!("{:?} at ({:.0}, {:.0})", sites(t)[*k].kind, at.x, at.y);
            if !t.walkable(at.x, at.y) {
                bad.push(format!("{} in the water", who()));
            }
            let road = crate::world::terrain::road_distance(*at);
            if road < r + 1.6 {
                bad.push(format!("{} on a road ({road:.1} m, r {r})", who()));
            }
            for plan in plans() {
                for b in &plan.buildings {
                    if !matches!(b.role, Role::Yard | Role::Plaza) && b.pos.distance(*at) < b.radius + r {
                        bad.push(format!("{} in {}", who(), b.path));
                    }
                }
                for pc in &plan.pieces {
                    if pc.col > 0.0 && pc.pos.distance(*at) < pc.col + r {
                        bad.push(format!("{} against {}", who(), pc.path));
                    }
                    if let Some((dir, h, _)) = pc.line
                        && seg_dist(*at, pc.pos - dir * h, pc.pos + dir * h) < r + 1.0
                    {
                        bad.push(format!("{} in a town wall", who()));
                    }
                }
            }
            for pl in crate::world::towns::PLACES {
                if pl.col > 0.0 && pl.pos.distance(*at) < pl.col + r {
                    bad.push(format!("{} against {}", who(), pl.path));
                }
            }
            for d in crate::data::npcs::NPCS {
                if crate::data::npcs::pos(d.id).distance(*at) < r + 0.5 {
                    bad.push(format!("{} on {}", who(), d.name));
                }
            }
            for d in crate::data::dungeons::DUNGEONS.iter() {
                if d.entrance.distance(*at) < r + 4.0 {
                    bad.push(format!("{} before the gate of {}", who(), d.name));
                }
            }
            for (k2, at2, r2) in &circles {
                if k2 > k && at.distance(*at2) < r + r2 {
                    bad.push(format!("{} into {:?}", who(), sites(t)[*k2].kind));
                }
            }
        }
        // (a deed is done on dry land, not out in the shallows)
        for s in sites(t).iter().filter(|s| matches!(s.kind, Kind::Use(_))) {
            if t.height(s.at.x, s.at.y) < 0.1 {
                bad.push(format!("{:?} at {:?} in the water", s.kind, s.at));
            }
        }
        // (and whoever stands at a place stands on land, not in its things; but one up a tree, or a captive in its
        // cage)
        for (k, s) in sites(t).iter().enumerate() {
            for p in s.parts(t) {
                if !matches!(p.what, What::Folk { .. } | What::Beast { .. }) || p.at.y > 1.0 || matches!(s.kind, Kind::Use(SpotLook::GoblinCage)) {
                    continue;
                }
                let at = s.part_at(&p);
                if !t.walkable(at.x, at.y) {
                    bad.push(format!("someone of {:?} in the water", s.kind));
                }
                for (k2, c, r) in &circles {
                    if *k2 == k && c.distance(at) < r - 0.1 {
                        bad.push(format!("someone of {:?} inside its things at ({:.0}, {:.0})", s.kind, at.x, at.y));
                    }
                }
            }
        }
        bad.sort();
        bad.dedup();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Every place an exploration sends the hero to has something there to be seen: a landmark the world places, a
    /// dungeon's gate, someone who stands there, or one of the places put up here.
    #[test]
    fn explorations_find_a_landmark() {
        let t = land();
        let mut bad = Vec::new();
        for q in QUESTS {
            for o in q.objs {
                let Obj::Explore { x, z, radius, label } = *o else { continue };
                let at = Vec2::new(x, z);
                let near = |p: Vec2| p.distance(at) < radius;
                let placed = crate::world::towns::PLACES.iter().any(|p| p.pos.distance(at) < radius + p.col);
                let gate = crate::data::dungeons::DUNGEONS.iter().any(|d| near(d.entrance));
                let site = sites(t).iter().any(|s| s.parts(t).iter().any(|p| matches!(p.what, What::Model(_) | What::Shape(_) | What::Tree(..)) && near(s.part_at(p))));
                if !(placed || gate || site) {
                    bad.push(format!("{:?}: {label} at {at:?}", q.id));
                }
            }
        }
        assert!(bad.is_empty(), "nothing to see:\n{}", bad.join("\n"));
    }

    /// The hero can step up to every thing a deed is done to (near enough for the action button), round what stands
    /// there.
    #[test]
    fn deeds_can_be_reached() {
        let t = land();
        let solid = solid_circles(t);
        let mut bad = Vec::new();
        for s in sites(t).iter().filter(|s| matches!(s.kind, Kind::Use(_))) {
            let free = |p: Vec2| {
                t.walkable(p.x, p.y)
                    && solid.iter().all(|(c, r)| c.distance(p) > r + 0.5)
                    && crate::world::towns::PLACES.iter().all(|pl| pl.col <= 0.0 || pl.pos.distance(p) > pl.col + 0.5)
            };
            let ok = (0..24).any(|k| {
                let a = k as f32 / 24.0 * std::f32::consts::TAU;
                [1.6f32, 2.2, 2.8].iter().any(|d| free(s.at + Vec2::new(a.cos(), a.sin()) * *d))
            });
            if !ok {
                bad.push(format!("{:?} at {:?}", s.kind, s.at));
            }
        }
        assert!(bad.is_empty(), "out of reach:\n{}", bad.join("\n"));
    }
}
