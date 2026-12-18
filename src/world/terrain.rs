//! Procedural heightmap terrain with painted vertex colours.

use super::layout::*;
use crate::util::*;
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const CELL: f32 = 2.0;
pub const GRID: usize = (WORLD_HALF * 2.0 / CELL) as usize + 1; // vertices per side
pub const CHUNK_CELLS: usize = 32;

/// Sampled terrain data used by gameplay (ground height, zones) and rendering.
#[derive(Resource)]
pub struct Terrain {
    pub heights: Vec<f32>,
    pub colors: Vec<[f32; 3]>,
    pub zones: Vec<u8>,
    pub road: Vec<f32>,
    /// What the land is, per point: r bare earth (roads, yards), g shore, b flowers, a how well grass grows.
    pub kind: Vec<[u8; 4]>,
    /// The four zones' weights per point (meadow, forest, ashen, frost).
    pub zone_w: Vec<[u8; 4]>,
}

fn zone_from_u8(v: u8) -> ZoneId {
    match v {
        0 => ZoneId::Meadow,
        1 => ZoneId::Forest,
        2 => ZoneId::Ashen,
        3 => ZoneId::Frost,
        4 => ZoneId::Lake,
        6 => ZoneId::Coast,
        7 => ZoneId::Moor,
        8 => ZoneId::Steppe,
        9 => ZoneId::Jungle,
        10 => ZoneId::Desert,
        11 => ZoneId::Dragon,
        12 => ZoneId::Sky,
        13 => ZoneId::Primal,
        14 => ZoneId::Spore,
        15 => ZoneId::Crystal,
        16 => ZoneId::Astral,
        17 => ZoneId::Tide,
        18 => ZoneId::Titan,
        19 => ZoneId::Dusk,
        _ => ZoneId::Crypt,
    }
}

impl Terrain {
    #[inline]
    fn idx(ix: usize, iz: usize) -> usize {
        iz * GRID + ix
    }

    fn grid_coords(x: f32, z: f32) -> (f32, f32) {
        ((x + WORLD_HALF) / CELL, (z + WORLD_HALF) / CELL)
    }

    /// Bilinear terrain height (matches the rendered mesh closely).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if x > 1200.0 {
            return CRYPT_ORIGIN.y; // dungeon floor
        }
        let (gx, gz) = Self::grid_coords(x, z);
        let gx = gx.clamp(0.0, (GRID - 1) as f32 - 0.001);
        let gz = gz.clamp(0.0, (GRID - 1) as f32 - 0.001);
        let ix = gx.floor() as usize;
        let iz = gz.floor() as usize;
        let fx = gx - ix as f32;
        let fz = gz - iz as f32;
        let h00 = self.heights[Self::idx(ix, iz)];
        let h10 = self.heights[Self::idx(ix + 1, iz)];
        let h01 = self.heights[Self::idx(ix, iz + 1)];
        let h11 = self.heights[Self::idx(ix + 1, iz + 1)];
        // match triangle split used by the mesh (diagonal 00-11)
        if fx > fz {
            h00 + (h10 - h00) * fx + (h11 - h10) * fz
        } else {
            h00 + (h01 - h00) * fz + (h11 - h01) * fx
        }
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = 1.0;
        let hl = self.height(x - e, z);
        let hr = self.height(x + e, z);
        let hd = self.height(x, z - e);
        let hu = self.height(x, z + e);
        Vec3::new(hl - hr, 2.0 * e, hd - hu).normalize()
    }

    pub fn zone(&self, x: f32, z: f32) -> ZoneId {
        if x > 1200.0 {
            return ZoneId::Crypt;
        }
        let (gx, gz) = Self::grid_coords(x, z);
        let ix = (gx.round() as isize).clamp(0, GRID as isize - 1) as usize;
        let iz = (gz.round() as isize).clamp(0, GRID as isize - 1) as usize;
        zone_from_u8(self.zones[Self::idx(ix, iz)])
    }

    pub fn road_factor(&self, x: f32, z: f32) -> f32 {
        let (gx, gz) = Self::grid_coords(x, z);
        let ix = (gx.round() as isize).clamp(0, GRID as isize - 1) as usize;
        let iz = (gz.round() as isize).clamp(0, GRID as isize - 1) as usize;
        self.road[Self::idx(ix, iz)]
    }

    /// Can a walking unit stand here? (not deep water, not off the map)
    pub fn walkable(&self, x: f32, z: f32) -> bool {
        if x > 1200.0 {
            if let Some(d) = crate::data::dungeons::at(Vec2::new(x, z)) {
                return d.walkable(Vec2::new(x, z));
            }
            let lx = x - CRYPT_ORIGIN.x;
            let lz = z - CRYPT_ORIGIN.z;
            return lx.abs() < CRYPT_HALF.x && lz.abs() < CRYPT_HALF.y;
        }
        if x.abs() > WORLD_HALF - 8.0 || z.abs() > WORLD_HALF - 8.0 {
            return false;
        }
        // bridge to the tower
        if on_bridge(x, z) {
            return true;
        }
        self.height(x, z) > WATER_Y - 0.9
    }
}

pub fn on_bridge(x: f32, z: f32) -> bool {
    x.abs() < 3.4 && z < BRIDGE_START.y + 2.0 && z > BRIDGE_END.y - 2.0
}

pub fn bridge_height(z: f32) -> f32 {
    let t = ((z - BRIDGE_END.y) / (BRIDGE_START.y - BRIDGE_END.y)).clamp(0.0, 1.0);
    1.2 + (t * std::f32::consts::PI).sin() * 2.2
}

/// Ground height including walkable structures (the bridge to the tower, the troll bridge).
pub fn ground_height(terrain: &Terrain, x: f32, z: f32) -> f32 {
    let h = terrain.height(x, z);
    if on_bridge(x, z) {
        return h.max(bridge_height(z));
    }
    if let Some(d) = troll_deck(terrain, Vec2::new(x, z)) {
        return h.max(d);
    }
    h
}

/// The troll bridge's walk, where it is (a little past its ends, where its planks run onto the rims): its height,
/// rising evenly from the lower rim to the higher.
pub fn troll_deck(terrain: &Terrain, p: Vec2) -> Option<f32> {
    let (a, b, half) = TROLL_DECK;
    // (far off it: nothing to work out)
    if (p - (a + b) * 0.5).length_squared() > 22.0 * 22.0 {
        return None;
    }
    let ab = b - a;
    let len = ab.length();
    let along = (p - a).dot(ab) / len;
    let across = (p - a).perp_dot(ab / len).abs();
    if across > half || along < -1.0 || along > len + 1.0 {
        return None;
    }
    let (ha, hb) = (terrain.height(a.x, a.y), terrain.height(b.x, b.y));
    Some(ha + (hb - ha) * (along / len).clamp(0.0, 1.0) + TROLL_DECK_LIFT)
}

struct ZoneSample {
    /// the four kinds of land (meadow, forest, ashen, frost)
    weights: [f32; 4],
    /// each region of [`ZONE_CENTERS`]
    region: [f32; ZONE_CENTERS.len()],
    nearest: usize,
    edge: f32,
}

fn zone_sample(p: Vec2) -> ZoneSample {
    let warp = Vec2::new(fbm(p.x * 0.0032, p.y * 0.0032, 4, 11), fbm(p.x * 0.0032 + 9.1, p.y * 0.0032, 4, 17)) * 95.0;
    let q = p + warp;
    const N: usize = ZONE_CENTERS.len();
    let mut d = [0.0f32; N];
    for (i, zc) in ZONE_CENTERS.iter().enumerate() {
        d[i] = q.distance(zc.center) + zone_reach(zc.zone);
    }
    let mut order: [usize; N] = std::array::from_fn(|i| i);
    order.sort_by(|a, b| d[*a].partial_cmp(&d[*b]).unwrap());
    let d1 = d[order[0]];
    let d2 = d[order[1]];
    let mut region = [0.0f32; N];
    let mut sum = 0.0;
    for i in 0..N {
        let w = 1.0 / ((d[i] - d1) + 14.0).powi(3);
        region[i] = w;
        sum += w;
    }
    let mut weights = [0.0f32; 4];
    for i in 0..N {
        region[i] /= sum;
        weights[ZONE_CENTERS[i].biome] += region[i];
    }
    ZoneSample { weights, region, nearest: order[0], edge: d2 - d1 }
}

/// How far into one of the two new lands (north and south) a point is: 0 at its middle, 1 at its rim; joined to the
/// old island by a neck of land between its zones.
fn new_land_r(p: Vec2) -> f32 {
    let (cz, hx, hz) = NEW_LAND;
    let l = Vec2::new(p.x / hx, (p.y.abs() - cz) / hz).length();
    let neck = Vec2::new(p.x / 120.0, (p.y.abs() - 560.0) / 130.0).length();
    l.min(neck)
}

/// How far into one of the two lobes of land (the coast west, the moor east) a point is: 0 at its middle, 1 at its
/// rim.
fn lobe_r(p: Vec2) -> f32 {
    let (cx, hx, hz) = LOBE;
    let l = Vec2::new((p.x.abs() - cx) / hx, p.y / hz).length();
    // (the lobes join the old island along a neck)
    let neck = Vec2::new((p.x.abs() - 420.0) / 150.0, p.y / 170.0).length();
    l.min(neck)
}

/// How far into one of the four corner lands of the Splitterlande a point is: 0 at its middle, 1 at its rim (with
/// the necks that join them to the new lands beside them).
fn corner_r(p: Vec2) -> f32 {
    let (cx, cz, hx, hz) = CORNER;
    let l = Vec2::new((p.x.abs() - cx) / hx, (p.y.abs() - cz) / hz).length();
    let mut best = l;
    for (a, b, w) in CORNER_NECKS {
        best = best.min(dist_to_segment(p, a, b) / (w * 1.12));
    }
    best
}

/// How far into the Dämmermark (the long land west beyond the storm coast) a point is: 0 at its middle line, 1 at its
/// rim (with the necks that join it to the coast and the corner lands).
pub fn west_r(p: Vec2) -> f32 {
    let (cx, hx, hz) = WEST_LAND;
    let (a, b) = (((p.x - cx) / hx).abs(), (p.y / hz).abs());
    // (a long land with blunt ends, not an ellipse: the fourth power)
    let mut best = (a.powi(4) + b.powi(4)).powf(0.25);
    for (n0, n1, w) in WEST_NECKS {
        best = best.min(dist_to_segment(p, n0, n1) / (w * 1.12));
    }
    best
}

/// How much of the astral strip (east beyond the moor) a point is in: 1 inside it, 0 outside.
pub fn astral_strip(p: Vec2) -> f32 {
    let (x0, _, hz) = ASTRAL_STRIP;
    smoothstep(x0 - 14.0, x0 + 14.0, p.x) * (1.0 - smoothstep(hz - 20.0, hz + 10.0, p.y.abs()))
}

/// The land of the astral expanse at a point: how much of it is island or path (0 the void, 1 solid), and how high
/// that land lies.
pub fn astral_land(p: Vec2) -> (f32, f32) {
    // (nothing of it lies west of the moor's shore)
    if p.x < 690.0 {
        return (0.0, 0.0);
    }
    let mut m: f32 = 0.0;
    let mut level = 0.0;
    let mut wsum = 0.0;
    let wob = fbm(p.x * 0.045, p.y * 0.045, 3, 211) * 7.0;
    for (c, r, l) in ASTRAL_ISLES {
        let d = p.distance(*c) + wob;
        let k = smoothstep(*r, *r - 9.0, d);
        if k > 0.0 {
            m = m.max(k);
            level += l * k;
            wsum += k;
        }
    }
    let island = if wsum > 0.0 { level / wsum } else { 0.0 };
    // (the paths: flat, a little wider where they meet the islands, rising evenly from the one end to the other)
    let end_h = |e: Vec2| ASTRAL_ISLES.iter().find(|i| i.0.distance(e) < 1.0).map(|i| i.2).unwrap_or(3.2);
    let mut path_m: f32 = 0.0;
    let mut path_h = 0.0;
    for (a, b) in ASTRAL_PATHS {
        let ab = *b - *a;
        let t = ((p - *a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let d = p.distance(*a + ab * t);
        let k = smoothstep(ASTRAL_PATH_HALF + 1.0, ASTRAL_PATH_HALF - 0.6, d);
        if k > path_m {
            path_m = k;
            path_h = lerp(end_h(*a), end_h(*b), smoothstep(0.0, 1.0, t)) + 0.25;
        }
    }
    if path_m > m {
        (path_m, path_h)
    } else {
        (m, lerp(island, path_h, if path_m > 0.0 { path_m * (1.0 - m) } else { 0.0 }))
    }
}

/// How deep the void lies under the astral islands (and in the rifts of the Himmelsbruch).
pub const VOID_Y: f32 = -42.0;

/// The rift of the Himmelsbruch: where the land has torn open down to the void (0 none, 1 open).
fn sky_rift(p: Vec2) -> f32 {
    // (a jagged line across the land from the sea in the west to the sea in the east, through "Der Riss")
    let pts = [Vec2::new(700.0, -980.0), Vec2::new(790.0, -905.0), Vec2::new(870.0, -880.0), Vec2::new(950.0, -820.0), Vec2::new(1060.0, -800.0)];
    let mut d = f32::MAX;
    for w in pts.windows(2) {
        d = d.min(dist_to_segment(p, w[0], w[1]));
    }
    let width = 7.0 + 6.0 * fbm(p.x * 0.02, p.y * 0.02, 2, 223).abs() + 4.0 * smoothstep(80.0, 0.0, p.distance(Vec2::new(870.0, -880.0)));
    smoothstep(width + 4.0, width - 2.0, d + fbm(p.x * 0.09, p.y * 0.09, 2, 227) * 3.0)
}

pub fn road_distance(p: Vec2) -> f32 {
    // (the land's roads, led to the towns' gates, and the towns' own streets)
    let mut best = super::town_plan::street_distance(p);
    for road in super::town_plan::roads() {
        for w in road.windows(2) {
            best = best.min(dist_to_segment(p, w[0], w[1]));
        }
    }
    best
}

fn raw_height(p: Vec2, zs: &ZoneSample, road_d: f32) -> f32 {
    let mut base = 0.0;
    let mut hills = 0.0;
    for (i, zc) in ZONE_CENTERS.iter().enumerate() {
        base += zc.base * zs.region[i];
        hills += zc.hills * zs.region[i];
    }
    let road_m = smoothstep(ROAD_HALF_WIDTH + 16.0, ROAD_HALF_WIDTH, road_d);
    let n = fbm(p.x * 0.011, p.y * 0.011, 4, 3);
    let mut h = base + hills * n * (1.0 - road_m * 0.75);
    // small detail
    h += fbm(p.x * 0.05, p.y * 0.05, 2, 21) * 0.6;
    // ridges between zones (with passes where roads cross)
    let ridge = smoothstep(46.0, 0.0, zs.edge) * (20.0 + 10.0 * fbm(p.x * 0.02, p.y * 0.02, 3, 31))
        // (no ridge where the moor gives onto the void)
        * (1.0 - smoothstep(680.0, 740.0, p.x) * (1.0 - smoothstep(380.0, 440.0, p.y.abs())));
    h += ridge * (1.0 - road_m * 0.96);
    // frost peaks
    let frost_w = zs.weights[3];
    if frost_w > 0.01 {
        let m = fbm(p.x * 0.006 + 3.0, p.y * 0.006, 4, 41).max(0.0);
        h += frost_w * m.powf(1.4) * 34.0 * (1.0 - road_m * 0.9);
    }
    // ashen craters
    let ash_w = zs.weights[2];
    if ash_w > 0.01 {
        let c = fbm(p.x * 0.018, p.y * 0.018, 3, 51);
        h -= ash_w * smoothstep(0.25, 0.6, c) * 4.0 * (1.0 - road_m);
    }
    // the storm coast: grassy downs rising to cliffs over the sea, broken by coves where the land comes down to sand
    let coast_w = zs.region[region_of(ZoneId::Coast)];
    if coast_w > 0.01 {
        let lr = lobe_r(p);
        let cove = smoothstep(0.1, 0.45, fbm(p.x * 0.012 + 7.0, p.y * 0.012, 3, 81));
        let cliff = smoothstep(0.45, 0.78, lr) * (1.0 - smoothstep(0.86, 0.93, lr)) * (1.0 - cove);
        h += coast_w * (cliff * (9.0 + 5.0 * fbm(p.x * 0.03, p.y * 0.03, 2, 83)) - cove * smoothstep(0.6, 0.9, lr) * 3.0) * (1.0 - road_m * 0.8);
        // the harbour: a bay cut into the land west of Sturmhafen, with a beach round it
        let (hc, hr) = HARBOUR;
        let bay = smoothstep(hr + 30.0, hr - 10.0, p.distance(hc) + 8.0 * fbm(p.x * 0.05, p.y * 0.05, 2, 85));
        h = lerp(h, -4.0, bay);
    }
    // the shadow moor: low and flat, black pools between tussocks, the water shallow enough to wade
    let moor_w = zs.region[region_of(ZoneId::Moor)];
    if moor_w > 0.01 {
        let pool = smoothstep(-0.06, 0.26, fbm(p.x * 0.02 + 3.0, p.y * 0.02 + 5.0, 3, 91));
        let target = -0.55 - 0.25 * fbm(p.x * 0.08, p.y * 0.08, 2, 93).abs();
        h = lerp(h, target, moor_w * pool * (1.0 - road_m));
    }
    // the steppe: long low swells of golden grass
    let steppe_w = zs.region[region_of(ZoneId::Steppe)];
    if steppe_w > 0.01 {
        h += steppe_w * (fbm(p.x * 0.006, p.y * 0.006 + 3.0, 3, 101) * 4.0 - 1.0) * (1.0 - road_m);
    }
    // the dragon ridge: black peaks and smoking vents
    let dragon_w = zs.region[region_of(ZoneId::Dragon)];
    if dragon_w > 0.01 {
        let m = fbm(p.x * 0.007 + 11.0, p.y * 0.007, 4, 103).max(0.0);
        h += dragon_w * m.powf(1.3) * 30.0 * (1.0 - road_m * 0.9);
    }
    // the glass desert: dunes in long rows across the wind
    let desert_w = zs.region[region_of(ZoneId::Desert)];
    if desert_w > 0.01 {
        let dune = ((p.x * 0.035 + p.y * 0.012 + 2.5 * fbm(p.x * 0.01, p.y * 0.01, 2, 105)).sin() * 0.5 + 0.5).powf(1.6);
        h += desert_w * dune * 5.0 * (1.0 - road_m);
    }
    // ------------------------------------------------------------------ the Splitterlande
    // the Himmelsbruch: tablelands in steps one over another, broken off in cliffs, the wind over them
    let sky_w = zs.region[region_of(ZoneId::Sky)];
    if sky_w > 0.01 {
        let m = (fbm(p.x * 0.0065 + 4.0, p.y * 0.0065, 3, 231) * 0.5 + 0.5) * 4.2;
        let step = m.floor() + smoothstep(0.78, 0.98, m.fract());
        h += sky_w * (step * 6.5 - 6.0) * (1.0 - road_m * 0.85);
    }
    // the Urzeitkessel: a broad steaming basin round a volcano, its crater holding a lake of fire; tar pits south
    let primal_w = zs.region[region_of(ZoneId::Primal)];
    if primal_w > 0.01 {
        let vc = Vec2::new(900.0, 800.0);
        let dv = p.distance(vc) + fbm(p.x * 0.03, p.y * 0.03, 2, 241) * 8.0;
        let cone = smoothstep(150.0, 30.0, dv).powf(1.4) * 40.0;
        let crater = smoothstep(42.0, 26.0, dv);
        let bowl = smoothstep(0.0, 1.0, (dv - 150.0).abs() / 160.0) * 2.0;
        h += primal_w * (cone - bowl) * (1.0 - road_m * 0.9);
        h = lerp(h, -1.2, primal_w * crater);
        let tar = smoothstep(60.0, 36.0, p.distance(Vec2::new(935.0, 955.0)) + fbm(p.x * 0.04, p.y * 0.04, 2, 243) * 14.0);
        h = lerp(h, -0.5 - 0.3 * fbm(p.x * 0.1, p.y * 0.1, 2, 245).abs(), primal_w * tar * (1.0 - road_m));
    }
    // the Sporenschlund: low damp ground pitted with pools, and the great sinkhole the land is named for
    let spore_w = zs.region[region_of(ZoneId::Spore)];
    if spore_w > 0.01 {
        let pool = smoothstep(0.05, 0.3, fbm(p.x * 0.017 + 7.0, p.y * 0.017 + 2.0, 3, 251));
        h = lerp(h, -0.5, spore_w * pool * (1.0 - road_m));
        let ds = p.distance(Vec2::new(-900.0, 800.0)) + fbm(p.x * 0.04, p.y * 0.04, 2, 253) * 10.0;
        // (a ring of cliffs round it, and its floor far down, dry, where the great mushrooms grow)
        let rim = smoothstep(90.0, 66.0, ds) * smoothstep(40.0, 58.0, ds);
        let floor = smoothstep(62.0, 50.0, ds);
        h += spore_w * rim * 9.0 * (1.0 - road_m);
        h = lerp(h, 0.9, spore_w * floor * (1.0 - road_m * 0.5));
    }
    // the Kristallhain: sharp ridges of rock running north to south, valleys of pale grass between
    let crystal_w = zs.region[region_of(ZoneId::Crystal)];
    if crystal_w > 0.01 {
        let r = 1.0 - fbm(p.x * 0.012, p.y * 0.004, 3, 261).abs() * 2.6;
        h += crystal_w * r.max(0.0).powf(3.0) * 22.0 * (1.0 - road_m * 0.92);
        let mirror = smoothstep(70.0, 46.0, p.distance(Vec2::new(-930.0, -960.0)) + fbm(p.x * 0.04, p.y * 0.04, 2, 263) * 10.0);
        h = lerp(h, -2.5, crystal_w * mirror);
    }
    // ------------------------------------------------------------------ the Dämmermark
    // the Gezeitengrund: flats the sea has only just let go of, pools left by the tide in every hollow, and the lagoon
    // over the drowned city
    let tide_w = zs.region[region_of(ZoneId::Tide)];
    if tide_w > 0.01 {
        let pool = smoothstep(0.08, 0.32, fbm(p.x * 0.021 + 13.0, p.y * 0.021 - 4.0, 3, 281));
        h = lerp(h, -0.45 - 0.2 * fbm(p.x * 0.09, p.y * 0.09, 2, 283).abs(), tide_w * pool * (1.0 - road_m));
        let (lc, lr) = TIDE_LAGOON;
        let dl = p.distance(lc) + fbm(p.x * 0.04, p.y * 0.04, 2, 285) * 9.0;
        h = lerp(h, -3.2, tide_w * smoothstep(lr + 14.0, lr - 8.0, dl) * (1.0 - road_m * 0.8));
    }
    // the Titanengrab: a high bleak plateau, broad and rolling, cut by gullies (no frost peaks: the giants lie on it)
    let titan_w = zs.region[region_of(ZoneId::Titan)];
    if titan_w > 0.01 {
        let frost_w = zs.weights[3];
        let m = fbm(p.x * 0.006 + 3.0, p.y * 0.006, 4, 41).max(0.0);
        h -= titan_w * frost_w * m.powf(1.4) * 30.0 * (1.0 - road_m * 0.9);
        let gully = 1.0 - (fbm(p.x * 0.011 + 21.0, p.y * 0.011, 3, 291).abs() * 7.0).min(1.0);
        h -= titan_w * gully.powf(2.0) * 5.5 * (1.0 - road_m);
    }
    // the Dämmerreich: soft wooded hills, and the moon lake in a hollow among them
    let dusk_w = zs.region[region_of(ZoneId::Dusk)];
    if dusk_w > 0.01 {
        let (mc, mr) = MOON_LAKE;
        let dm = p.distance(mc) + fbm(p.x * 0.05, p.y * 0.05, 2, 295) * 6.0;
        h = lerp(h, -2.4, dusk_w * smoothstep(mr + 12.0, mr - 6.0, dm) * (1.0 - road_m * 0.8));
    }
    // the astral islands: their own gentle land (cut out of the void below, at the end)
    let astral_w = astral_strip(p);
    if astral_w > 0.0 {
        let (_, level) = astral_land(p);
        let isle = level + 2.2 * fbm(p.x * 0.03, p.y * 0.03, 3, 271) * (1.0 - road_m * 0.8);
        h = lerp(h, isle, astral_w);
    }
    // the troll bridge's gully: steep rock walls down to a stream, fading out at either end
    {
        let (a, b) = TROLL_GULLY;
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let across = p.distance(a + ab * t) + (fbm(p.x * 0.09, p.y * 0.09, 2, 107) - 0.5) * 2.0;
        let along = (t - 0.5).abs() * ab.length();
        let g = smoothstep(9.5, 3.5, across) * smoothstep(ab.length() * 0.5, ab.length() * 0.5 - 14.0, along);
        h = lerp(h, -0.6, g);
    }
    // towns: their ground levelled (and a little round it), raised where a castle's yard or a terrace stands and sunk
    // where a pool lies
    if let Some((t, level)) = super::town_plan::levelling(p) {
        h = lerp(h, level, t);
    }
    // shrine plateau & crypt entrance
    for (c, r, hh) in [(SHRINE_POS, 14.0, 5.0), (CRYPT_ENTRANCE, 14.0, 7.0)] {
        let t = smoothstep(r + 14.0, r, p.distance(c));
        h = lerp(h, hh, t);
    }
    // central lake + tower island
    let dl = p.length();
    let lake_t = smoothstep(LAKE_RADIUS + 34.0, LAKE_RADIUS - 6.0, dl);
    h = lerp(h, -6.0, lake_t);
    let isl = smoothstep(ISLAND_RADIUS + 8.0, ISLAND_RADIUS - 6.0, dl);
    h = lerp(h, 4.0 + fbm(p.x * 0.05, p.y * 0.05, 2, 61) * 0.6, isl);
    // ocean around the island (the old round island, and the two lobes of land beyond it east and west)
    let r = (dl / CORE_HALF).min(lobe_r(p) * 0.97).min(new_land_r(p) * 0.97).min(corner_r(p) * 0.97).min(west_r(p) * 0.97).min(1.0 - astral_w * 0.6)
        + 0.07 * fbm(p.x * 0.01, p.y * 0.01, 2, 5);
    let coast = smoothstep(1.02, 0.84, r);
    let mut h = lerp(-9.0, h, coast);
    // the void: the astral strip is nothing but the islands and the paths between them; the paths go on over the sea
    // to the moor and the corner lands; and in the Himmelsbruch the rift goes down into it
    let (land, path_h) = astral_land(p);
    if astral_w > 0.0 {
        h = lerp(VOID_Y, h, 1.0 - astral_w * (1.0 - land));
    }
    if astral_w < 1.0 && land > 0.0 && h < path_h {
        h = lerp(h, path_h, land * (1.0 - astral_w));
    }
    if sky_w > 0.01 {
        let rift = sky_rift(p) * (1.0 - road_m);
        h = lerp(h, VOID_Y, rift * smoothstep(0.2, 0.5, sky_w));
    }
    h
}

const ZONE_COLORS: [[u32; 4]; 4] = [
    // light, mid, dark, accent
    [0xa8a46a, 0x7d8048, 0x55603a, 0xc8783a], // meadow (the Glimmtal: ash-grey grass, rust where embers fell)
    [0x4f8f3a, 0x2f6e36, 0x1c4a30, 0x6a5a8a], // forest (purple moss accent)
    [0x8a6a50, 0x5a4636, 0x3a2b22, 0xc8501c], // ashen
    [0xf2f6fb, 0xdde6f2, 0xb8c8e0, 0x9fe6ff], // frost
];

fn paint(p: Vec2, h: f32, slope: f32, zs: &ZoneSample, road_d: f32) -> [f32; 3] {
    let mut col = Vec3::ZERO;
    let n1 = value_noise(p.x * 0.06, p.y * 0.06, 71);
    let n2 = value_noise(p.x * 0.013, p.y * 0.013, 73);
    for i in 0..4 {
        let w = zs.weights[i];
        if w < 0.001 {
            continue;
        }
        let pal = ZONE_COLORS[i];
        let light = lin_hex(pal[0]).to_vec3();
        let mid = lin_hex(pal[1]).to_vec3();
        let dark = lin_hex(pal[2]).to_vec3();
        let accent = lin_hex(pal[3]).to_vec3();
        let t = (n2 * 0.7 + n1 * 0.3).clamp(0.0, 1.0);
        let mut c = if t < 0.5 { dark.lerp(mid, t * 2.0) } else { mid.lerp(light, (t - 0.5) * 2.0) };
        let acc = smoothstep(0.78, 0.92, value_noise(p.x * 0.09 + 5.0, p.y * 0.09, 79));
        c = c.lerp(accent, acc * if i == 2 { 0.55 } else { 0.35 });
        col += c * w;
    }
    // rock on steep slopes
    let rock = lin_hex(if zs.weights[3] > 0.5 { 0x8e98a8 } else { 0x9c988f }).to_vec3()
        * (0.8 + 0.3 * n1);
    col = col.lerp(rock, smoothstep(0.42, 0.62, slope));
    // dirt roads
    let road = lin_hex(if zs.weights[2] > 0.5 { 0x6a5040 } else if zs.weights[3] > 0.5 { 0xa89a8a } else { 0xb89060 }).to_vec3();
    let rm = smoothstep(ROAD_HALF_WIDTH + 1.2, ROAD_HALF_WIDTH - 1.0, road_d + n1 * 1.4);
    col = col.lerp(road, rm * 0.92);
    // the coast's downs are wind-bleached, the moor's ground dark and peaty
    let coast_w = zs.region[region_of(ZoneId::Coast)];
    let moor_w = zs.region[region_of(ZoneId::Moor)];
    col = col.lerp(lin_hex(0xb8b878).to_vec3(), coast_w * 0.28);
    col = col.lerp(lin_hex(0x3c4a2c).to_vec3() * (0.8 + 0.4 * n1), moor_w * 0.45);
    // the new lands: golden steppe grass, deep jungle green, glassy desert sand, the dragon ridge's black rock
    col = col.lerp(lin_hex(0xc8a848).to_vec3() * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Steppe)] * 0.55);
    col = col.lerp(lin_hex(0x1e6a34).to_vec3() * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Jungle)] * 0.4);
    col = col.lerp(lin_hex(0xe6cf94).to_vec3() * (0.9 + 0.2 * n1), zs.region[region_of(ZoneId::Desert)] * 0.85);
    col = col.lerp(lin_hex(0x2e2626).to_vec3() * (0.8 + 0.4 * n1), zs.region[region_of(ZoneId::Dragon)] * 0.5);
    // the Splitterlande: the Himmelsbruch's wind-silvered grass, the Urzeitkessel's rank green and black volcanic
    // earth, the Sporenschlund's violet and teal mould, the Kristallhain's pale rose, the astral isles' dusk-blue
    col = col.lerp(lin_hex(0xa8c49a).to_vec3() * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Sky)] * 0.6);
    col = col.lerp(lin_hex(0x3c7a1e).to_vec3() * (0.8 + 0.4 * n1), zs.region[region_of(ZoneId::Primal)] * 0.55);
    col = col.lerp(lin_hex(0x5a3a6a).to_vec3().lerp(lin_hex(0x2a6a6a).to_vec3(), n2) * (0.8 + 0.4 * n1), zs.region[region_of(ZoneId::Spore)] * 0.65);
    col = col.lerp(lin_hex(0xd8b8c8).to_vec3().lerp(lin_hex(0xa8d0e0).to_vec3(), n2) * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Crystal)] * 0.6);
    col = col.lerp(lin_hex(0x3a4a8a).to_vec3().lerp(lin_hex(0x6a4aa0).to_vec3(), n2) * (0.8 + 0.4 * n1), zs.region[region_of(ZoneId::Astral)] * 0.7);
    // the Dämmermark: the tide flats' sea-grass and coral sand, the giants' plateau bone-grey and lichen, the twilight
    // realm's violet moss with silver in it
    col = col.lerp(lin_hex(0x4a8a6a).to_vec3().lerp(lin_hex(0xd8b890).to_vec3(), n2 * 0.6) * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Tide)] * 0.6);
    col = col.lerp(lin_hex(0xb0aa98).to_vec3().lerp(lin_hex(0x7a8a6a).to_vec3(), n2) * (0.85 + 0.3 * n1), zs.region[region_of(ZoneId::Titan)] * 0.65);
    col = col.lerp(lin_hex(0x3a2a5a).to_vec3().lerp(lin_hex(0x5a6a9a).to_vec3(), n2) * (0.8 + 0.4 * n1), zs.region[region_of(ZoneId::Dusk)] * 0.7);
    // beach / shore / seabed (in the moor, black mud)
    if h < 1.4 {
        let sand = lin_hex(if zs.weights[3] > 0.5 { 0xc8d0dc } else { 0xd8c890 }).to_vec3();
        let sand = sand.lerp(lin_hex(0x2e2a20).to_vec3(), moor_w);
        col = col.lerp(sand, smoothstep(1.4, 0.4, h));
    }
    if h < -0.5 {
        let bed = lin_hex(0x3a6a70).to_vec3();
        col = col.lerp(bed, smoothstep(-0.5, -4.0, h));
    }
    // (the cliffs of the astral islands and the rift go down into the dark)
    if h < -12.0 {
        col = col.lerp(lin_hex(0x1a1430).to_vec3(), smoothstep(-12.0, -30.0, h));
    }
    [col.x, col.y, col.z]
}

pub fn generate() -> Terrain {
    let n = GRID * GRID;
    let mut heights = vec![0.0; n];
    let mut zones = vec![0u8; n];
    let mut road = vec![0.0; n];
    let mut samples: Vec<ZoneSample> = Vec::with_capacity(n);
    let mut road_ds = vec![0.0; n];
    for iz in 0..GRID {
        for ix in 0..GRID {
            let p = Vec2::new(ix as f32 * CELL - WORLD_HALF, iz as f32 * CELL - WORLD_HALF);
            let zs = zone_sample(p);
            let rd = road_distance(p);
            let h = raw_height(p, &zs, rd);
            let i = iz * GRID + ix;
            heights[i] = h;
            zones[i] = if p.length() < LAKE_RADIUS + 10.0 { ZoneId::Lake as u8 } else { ZONE_CENTERS[zs.nearest].zone as u8 };
            road[i] = smoothstep(ROAD_HALF_WIDTH + 1.0, ROAD_HALF_WIDTH - 1.0, rd);
            road_ds[i] = rd;
            samples.push(zs);
        }
    }
    let mut colors = vec![[0.0; 3]; n];
    let mut kind = vec![[0u8; 4]; n];
    let mut zone_w = vec![[0u8; 4]; n];
    let perlin = crate::paint::sky::Perlin::new();
    for iz in 0..GRID {
        for ix in 0..GRID {
            let i = iz * GRID + ix;
            let hl = heights[iz * GRID + ix.saturating_sub(1)];
            let hr = heights[iz * GRID + (ix + 1).min(GRID - 1)];
            let hd = heights[iz.saturating_sub(1) * GRID + ix];
            let hu = heights[(iz + 1).min(GRID - 1) * GRID + ix];
            let nrm = Vec3::new(hl - hr, 2.0 * CELL, hd - hu).normalize();
            let slope = 1.0 - nrm.y;
            let p = Vec2::new(ix as f32 * CELL - WORLD_HALF, iz as f32 * CELL - WORLD_HALF);
            colors[i] = paint(p, heights[i], slope * 2.2, &samples[i], road_ds[i]);
            kind[i] = land_kind(p, heights[i], nrm.y, &samples[i], road_ds[i], &perlin);
            let w = samples[i].weights;
            zone_w[i] = [(w[0] * 255.0) as u8, (w[1] * 255.0) as u8, (w[2] * 255.0) as u8, (w[3] * 255.0) as u8];
        }
    }
    Terrain { heights, colors, zones, road, kind, zone_w }
}


/// What the land is at a point (Small Magic's `tKind`): bare earth, shore, flowers, grass.
fn land_kind(p: Vec2, h: f32, ny: f32, zs: &ZoneSample, road_d: f32, n: &crate::paint::sky::Perlin) -> [u8; 4] {
    let (x, z) = (p.x, p.y);
    // the roads, and the yards and squares trodden bare
    let mut path = smoothstep(ROAD_HALF_WIDTH + 1.4, ROAD_HALF_WIDTH - 0.6, road_d + 0.9 * n.noise(x * 0.45 + 9.0, z * 0.45));
    let mut footprint: f32 = 0.0;
    // (the towns' houses stand on bare ground, a little trodden round their doors)
    for plan in super::town_plan::plans() {
        if plan.outside(p) > 12.0 {
            continue;
        }
        for b in &plan.buildings {
            let d = p.distance(b.pos);
            if d > b.radius + 6.0 {
                continue;
            }
            path = path.max(0.55 * smoothstep(b.radius + 2.5, b.radius + 0.3, d + 1.0 * n.noise(x * 0.7, z * 0.7 + 2.0)));
            footprint = footprint.max(smoothstep(b.radius + 0.4, b.radius * 0.8, d));
        }
    }
    for pl in super::towns::PLACES {
        if pl.scale < 3.0 || pl.col <= 0.0 {
            continue;
        }
        let d = p.distance(pl.pos);
        if d > pl.col + 8.0 {
            continue;
        }
        path = path.max(0.6 * smoothstep(pl.col + 4.0, pl.col + 0.5, d + 1.2 * n.noise(x * 0.7, z * 0.7 + 2.0)));
        footprint = footprint.max(smoothstep(pl.col + 0.6, pl.col * 0.8, d));
    }
    for (c, r) in [(SHRINE_POS, 9.0), (CRYPT_ENTRANCE, 10.0)] {
        path = path.max(0.7 * smoothstep(r, r * 0.4, p.distance(c) + 2.0 * n.noise(x * 0.4, z * 0.4)));
    }
    // (the paths of light-stone over the void)
    let (aland, _) = astral_land(p);
    let isle_core = ASTRAL_ISLES.iter().any(|i| p.distance(i.0) < i.1 - 8.0);
    if !isle_core {
        path = path.max(aland * 0.9);
    }
    let path = path.clamp(0.0, 1.0) * smoothstep(WATER_Y + 0.05, WATER_Y + 0.35, h);
    // the shore: sand where the land comes down to the water
    // (the moor's pools have no beaches: grass and reeds come down to the black water)
    let shore = smoothstep(1.5, 0.45, h + 0.45 * n.noise(x * 0.3, z * 0.3)) * (1.0 - 0.85 * zs.region[region_of(ZoneId::Moor)]);
    // flowers: thick in drifts, none on the roads or the shore; most in the meadow
    let zf = (zs.weights[0] + zs.weights[1] * 0.4 + zs.weights[3] * 0.12)
        * (1.0 - 0.85 * zs.region[region_of(ZoneId::Moor)])
        * (1.0 - 0.5 * zs.region[region_of(ZoneId::Coast)])
        * (1.0 - zs.region[region_of(ZoneId::Desert)] - zs.region[region_of(ZoneId::Dragon)] * 0.8 - zs.region[region_of(ZoneId::Steppe)] * 0.5
            - zs.region[region_of(ZoneId::Primal)] * 0.6 - zs.region[region_of(ZoneId::Astral)] * 0.3
            - zs.region[region_of(ZoneId::Titan)] * 0.7 - zs.region[region_of(ZoneId::Tide)] * 0.5).max(0.0);
    let drift = (0.07 + 0.62 * smoothstep(0.12, 0.6, n.noise(x * 0.035 + 50.0, z * 0.035) + 0.5 * n.noise(x * 0.11, z * 0.11 + 9.0))) * (1.0 - path) * (1.0 - shore) * zf;
    // grass: everywhere but the roads, the water, the steep rock and the floors of houses
    let rock = smoothstep(0.84, 0.74, ny);
    // (no grass on the desert's sand, little on the dragon ridge)
    let bare = zs.region[region_of(ZoneId::Desert)] * 0.95 + zs.region[region_of(ZoneId::Dragon)] * 0.6;
    let bare = (bare + if isle_core { 0.0 } else { aland * 0.95 }).min(1.0);
    let grass = (1.0 - path) * smoothstep(WATER_Y + 0.2, WATER_Y + 0.6, h) * (1.0 - rock) * (1.0 - footprint) * (1.0 - 0.6 * shore) * (1.0 - bare);
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [b(path), b(shore), b(drift), b(grass)]
}

fn f16_bits(v: f32) -> u16 {
    let x = v.to_bits();
    let sign = ((x >> 16) & 0x8000) as u16;
    let exp = ((x >> 23) & 0xff) as i32 - 127 + 15;
    let mant = x & 0x7f_ffff;
    if exp <= 0 {
        return sign;
    }
    if exp >= 31 {
        return sign | 0x7c00;
    }
    sign | ((exp as u16) << 10) | ((mant >> 13) as u16)
}

/// The pictures of the land for the painted shaders: height (RGBA16F, r), kind (RGBA8), zone weights (RGBA8).
pub fn paint_map_images(t: &Terrain) -> (Image, Image, Image) {
    let n = GRID as u32;
    let size = Extent3d { width: n, height: n, depth_or_array_layers: 1 };
    let mut hdata = Vec::with_capacity(GRID * GRID * 8);
    for h in &t.heights {
        for v in [*h, 0.0, 0.0, 1.0] {
            hdata.extend_from_slice(&f16_bits(v).to_le_bytes());
        }
    }
    let mut kdata = Vec::with_capacity(GRID * GRID * 4);
    for k in &t.kind {
        kdata.extend_from_slice(k);
    }
    let mut zdata = Vec::with_capacity(GRID * GRID * 4);
    for z in &t.zone_w {
        zdata.extend_from_slice(z);
    }
    let mk = |data: Vec<u8>, fmt: TextureFormat| {
        let mut img = Image::new(size, TextureDimension::D2, data, fmt, RenderAssetUsages::RENDER_WORLD);
        img.sampler = ImageSampler::linear();
        img
    };
    (mk(hdata, TextureFormat::Rgba16Float), mk(kdata, TextureFormat::Rgba8Unorm), mk(zdata, TextureFormat::Rgba8Unorm))
}

/// Build one render mesh per chunk.
pub fn build_chunk_meshes(t: &Terrain) -> Vec<(Mesh, Vec3)> {
    let chunks = (GRID - 1) / CHUNK_CELLS;
    let mut out = Vec::new();
    for cz in 0..chunks {
        for cx in 0..chunks {
            let mut positions = Vec::new();
            let mut normals = Vec::new();
            let mut colors = Vec::new();
            let mut indices: Vec<u32> = Vec::new();
            let x0 = cx * CHUNK_CELLS;
            let z0 = cz * CHUNK_CELLS;
            let origin = Vec3::new(
                x0 as f32 * CELL - WORLD_HALF,
                0.0,
                z0 as f32 * CELL - WORLD_HALF,
            );
            let side = CHUNK_CELLS + 1;
            for lz in 0..side {
                for lx in 0..side {
                    let ix = x0 + lx;
                    let iz = z0 + lz;
                    let i = iz * GRID + ix;
                    let h = t.heights[i];
                    positions.push([lx as f32 * CELL, h, lz as f32 * CELL]);
                    let hl = t.heights[iz * GRID + ix.saturating_sub(1)];
                    let hr = t.heights[iz * GRID + (ix + 1).min(GRID - 1)];
                    let hd = t.heights[iz.saturating_sub(1) * GRID + ix];
                    let hu = t.heights[(iz + 1).min(GRID - 1) * GRID + ix];
                    let nrm = Vec3::new(hl - hr, 2.0 * CELL, hd - hu).normalize();
                    normals.push(nrm.to_array());
                    let c = t.colors[i];
                    colors.push([c[0], c[1], c[2], 1.0]);
                }
            }
            for lz in 0..CHUNK_CELLS {
                for lx in 0..CHUNK_CELLS {
                    let a = (lz * side + lx) as u32;
                    let b = a + 1;
                    let c = a + side as u32;
                    let d = c + 1;
                    // diagonal a-d (matches Terrain::height)
                    indices.extend_from_slice(&[a, d, b, a, c, d]);
                }
            }
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
                .with_inserted_indices(Indices::U32(indices));
            out.push((mesh, origin));
        }
    }
    out
}

/// Painted top-down map texture (north = -z at the top).
pub fn build_map_image(t: &Terrain, size: u32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let x = (px as f32 + 0.5) / size as f32 * 2.0 * WORLD_HALF - WORLD_HALF;
            let z = (py as f32 + 0.5) / size as f32 * 2.0 * WORLD_HALF - WORLD_HALF;
            let h = t.height(x, z);
            let (gx, gz) = Terrain::grid_coords(x, z);
            let ix = (gx.round() as usize).min(GRID - 1);
            let iz = (gz.round() as usize).min(GRID - 1);
            let c = t.colors[iz * GRID + ix];
            let mut col = Color::linear_rgb(c[0], c[1], c[2]).to_srgba();
            // hillshade
            let nrm = t.normal(x, z);
            let shade = (nrm.dot(Vec3::new(-0.5, 0.8, -0.4).normalize()) * 0.55 + 0.55).clamp(0.55, 1.15);
            col.red *= shade;
            col.green *= shade;
            col.blue *= shade;
            if h < WATER_Y {
                let depth = smoothstep(0.0, -6.0, h);
                let shallow = Srgba::hex("6fc8d0").unwrap();
                let deep = Srgba::hex("235f8c").unwrap();
                col = Srgba::new(
                    lerp(shallow.red, deep.red, depth),
                    lerp(shallow.green, deep.green, depth),
                    lerp(shallow.blue, deep.blue, depth),
                    1.0,
                );
            }
            let r = t.road_factor(x, z);
            if r > 0.3 && h >= WATER_Y {
                col = Srgba::new(lerp(col.red, 0.86, r * 0.6), lerp(col.green, 0.76, r * 0.6), lerp(col.blue, 0.56, r * 0.6), 1.0);
            }
            if on_bridge(x, z) {
                col = Srgba::hex("9a7a58").unwrap();
            }
            data.push((col.red.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((col.green.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((col.blue.clamp(0.0, 1.0) * 255.0) as u8);
            data.push(255);
        }
    }
    let mut img = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

#[cfg(test)]
mod shader_maps {
    use super::*;

    /// The shaders read the land's pictures (height, kind, zone, shade) with the world's measure written into them.
    #[test]
    fn shaders_know_the_size_of_the_world() {
        let maps = include_str!("../../assets/shaders/paint/maps.wesl");
        assert!(maps.contains(&format!("const MAP_HALF: f32 = {:.1};", WORLD_HALF)), "maps.wesl MAP_HALF must be WORLD_HALF");
        assert!(maps.contains(&format!("const MAP_CELL: f32 = {:.1};", CELL)), "maps.wesl MAP_CELL must be CELL");
        assert!(maps.contains(&format!("const MAP_N: f32 = {:.1};", GRID as f32)), "maps.wesl MAP_N must be GRID");
        let actor = include_str!("../../assets/shaders/paint/actor.wesl");
        assert!(actor.contains(&format!("(w.xz + {:.1}) / {:.1}", WORLD_HALF, WORLD_HALF * 2.0)), "actor.wesl shade lookup must span the world");
    }
}
