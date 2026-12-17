//! Towns laid out as towns are, not thrown down, and no two alike. Herdmoor is the old walled crossroads: a main
//! street and a cross street through a square, plots along both, a lane inside the wall. Dornwacht is a camp in a ring
//! round its green behind a round palisade; Glutfeste a fortress whose castle stands on its own raised yard over a
//! parade ground; Reifwacht climbs its mountainside on three terraces, a street zigzagging up between them; Sturmhafen
//! opens on its bay with a quay and piers; Nebelfurt lies round a long green with its church, its graves and its pond
//! between two streets; Bernsteinwacht is one long street of farms among fields and mills, with no wall at all;
//! Drachenhort a hill fort, half fallen, its castle on a mound in a ring of broken walls; Smaragdhain a string of
//! clearings in the jungle; Sandmark a walled square city round its market and an oasis pool.
//!
//! The plans are pure data (no terrain needed), made once: the land is levelled from them (and raised and sunk where a
//! plan says) and their streets painted (`terrain`), the houses and walls are put up from them (`towns`), and the
//! townsfolk find their places and their ways in them.

use super::layout::*;
use crate::data::npcs::Npc;
use crate::util::{lerp, smoothstep};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// How a town is laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    /// the walled crossroads: main street and cross street through a square, a lane inside the wall
    Crossroads,
    /// houses and tents in a ring round a green, a ring street, a round palisade
    Ring,
    /// the castle on a raised yard at one end, a parade ground, crooked lanes, a stone wall
    Citadel,
    /// three terraces up a mountainside, a street zigzagging up them on ramps
    Terraces,
    /// open on the sea: a quay with piers, warehouses along it, walls on the landward sides
    Harbour,
    /// two streets round a long green (an Anger) with the church and a pond on it
    Anger,
    /// one long street, farms either side of it at their own distances, fields and mills behind, no wall
    Street,
    /// a ring of broken walls round a mound with the castle on it
    Hillfort,
    /// clearings in the jungle strung along a path, the trees between them
    Clearings,
    /// a walled square city round a great market and an oasis pool
    Bazaar,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    Tavern,
    Smithy,
    Church,
    Market,
    Barracks,
    Tower,
    Castle,
    Lumbermill,
    Mine,
    Watermill,
    Archery,
    Home,
    Tent,
    Windmill,
    /// a house fallen in
    Ruin,
    /// a house being built again
    Scaffold,
    /// a yard behind a fence, with crates and a cart
    Yard,
    /// a garden behind a fence, with a tree in it
    Garden,
    /// the square
    Plaza,
    /// a gate (the n-th way in)
    Gate,
}

impl Role {
    /// The model (with the town's colour, if it has one) and its size on the land: scale, footprint radius.
    fn model(self, palette: &str) -> (String, f32, f32) {
        let b = |name: &str| format!("models/town/building_{name}_{palette}.gltf");
        match self {
            Role::Tavern => (b("tavern"), 7.4, 6.3),
            Role::Smithy => (b("blacksmith"), 7.4, 5.7),
            Role::Church => (b("church"), 7.6, 5.4),
            Role::Market => (b("market"), 3.6, 4.0),
            Role::Barracks => (b("barracks"), 6.8, 6.3),
            Role::Tower => (b("tower_A"), 5.5, 3.4),
            Role::Castle => (b("castle"), 7.2, 8.6),
            Role::Lumbermill => (b("lumbermill"), 6.0, 5.4),
            Role::Mine => (b("mine"), 6.0, 6.2),
            Role::Watermill => (b("watermill"), 6.0, 5.0),
            Role::Archery => (b("archeryrange"), 5.5, 5.4),
            Role::Home => (b("home_A"), 7.6, 4.0),
            Role::Tent => ("models/town/tent.gltf".into(), 7.0, 2.2),
            Role::Windmill => (b("windmill"), 7.0, 4.6),
            Role::Ruin => ("models/town/building_destroyed.gltf".into(), 6.4, 5.0),
            Role::Scaffold => ("models/town/building_scaffolding.gltf".into(), 5.0, 5.2),
            Role::Yard | Role::Garden => (String::new(), 1.0, 4.0),
            Role::Plaza | Role::Gate => (String::new(), 1.0, 0.0),
        }
    }
    fn radius(self) -> f32 {
        self.model("blue").2
    }
}

pub struct TownDef {
    pub hub: HubId,
    pub layout: Layout,
    /// the town's own frame: its main direction, radians (0: along +x, π/2: along +z)
    pub axis: f32,
    /// its middle (the square, mostly)
    pub centre: Vec2,
    /// half its size along its axis and across (metres; each layout reads it its own way)
    pub half: Vec2,
    pub palette: &'static str,
    /// the buildings it must have, the first ones nearest where its rows begin
    pub must: &'static [Role],
    /// what fills the other plots
    pub fill: &'static [Role],
    pub seed: u32,
}

pub static TOWNS: &[TownDef] = &[
    TownDef {
        hub: HubId::Herdmoor,
        layout: Layout::Crossroads,
        // (four gates: north to the forest, south to the ember shrine, east and west along the main street)
        axis: 0.0,
        centre: Vec2::new(-248.0, 246.0),
        half: Vec2::new(52.0, 32.0),
        palette: "blue",
        must: &[Role::Tavern, Role::Smithy, Role::Church, Role::Market, Role::Barracks, Role::Lumbermill, Role::Market],
        fill: &[Role::Home, Role::Home, Role::Yard, Role::Home, Role::Garden],
        seed: 11,
    },
    TownDef {
        hub: HubId::Dornwacht,
        layout: Layout::Ring,
        axis: 0.6,
        centre: Vec2::new(-215.0, -176.0),
        half: Vec2::new(40.0, 40.0),
        palette: "green",
        must: &[Role::Archery, Role::Lumbermill, Role::Tent, Role::Home, Role::Tent],
        fill: &[Role::Tent, Role::Home, Role::Tent, Role::Yard, Role::Tent, Role::Garden],
        seed: 23,
    },
    TownDef {
        hub: HubId::Glutfeste,
        layout: Layout::Citadel,
        axis: 0.0,
        centre: Vec2::new(232.0, 200.0),
        half: Vec2::new(46.0, 40.0),
        palette: "red",
        must: &[Role::Barracks, Role::Smithy, Role::Tavern, Role::Market, Role::Mine, Role::Tower],
        fill: &[Role::Home, Role::Yard, Role::Home],
        seed: 37,
    },
    TownDef {
        hub: HubId::Reifwacht,
        layout: Layout::Terraces,
        axis: 0.35,
        centre: Vec2::new(214.0, -214.0),
        half: Vec2::new(42.0, 38.0),
        palette: "yellow",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Tower],
        fill: &[Role::Home, Role::Home, Role::Yard],
        seed: 41,
    },
    TownDef {
        hub: HubId::Sturmhafen,
        layout: Layout::Harbour,
        axis: FRAC_PI_2,
        centre: Vec2::new(-650.0, 40.0),
        half: Vec2::new(46.0, 34.0),
        palette: "blue",
        must: &[Role::Tavern, Role::Market, Role::Smithy, Role::Barracks, Role::Market, Role::Watermill],
        fill: &[Role::Home, Role::Yard, Role::Home],
        seed: 53,
    },
    TownDef {
        hub: HubId::Nebelfurt,
        layout: Layout::Anger,
        axis: -0.2,
        centre: Vec2::new(600.0, -28.0),
        half: Vec2::new(58.0, 37.0),
        palette: "green",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Tower],
        fill: &[Role::Home, Role::Home, Role::Garden, Role::Home, Role::Yard, Role::Home],
        seed: 67,
    },
    // ---------------------------------------------------------------- the new lands
    TownDef {
        hub: HubId::Bernsteinwacht,
        layout: Layout::Street,
        axis: 0.25,
        centre: Vec2::new(-250.0, -820.0),
        half: Vec2::new(82.0, 30.0),
        palette: "yellow",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Barracks, Role::Archery],
        fill: &[Role::Home, Role::Yard, Role::Home, Role::Garden, Role::Home],
        seed: 71,
    },
    TownDef {
        hub: HubId::Drachenhort,
        layout: Layout::Hillfort,
        axis: -0.2,
        centre: Vec2::new(250.0, -800.0),
        half: Vec2::new(52.0, 44.0),
        palette: "red",
        must: &[Role::Tavern, Role::Smithy, Role::Barracks, Role::Mine, Role::Tower],
        fill: &[Role::Home, Role::Ruin, Role::Home, Role::Scaffold, Role::Yard, Role::Home],
        seed: 79,
    },
    TownDef {
        hub: HubId::Smaragdhain,
        layout: Layout::Clearings,
        axis: 0.5,
        centre: Vec2::new(-250.0, 810.0),
        half: Vec2::new(44.0, 44.0),
        palette: "green",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Lumbermill],
        fill: &[Role::Home, Role::Home, Role::Garden, Role::Home],
        seed: 83,
    },
    TownDef {
        hub: HubId::Sandmark,
        layout: Layout::Bazaar,
        axis: 0.0,
        centre: Vec2::new(250.0, 820.0),
        half: Vec2::new(48.0, 42.0),
        palette: "yellow",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Market, Role::Barracks],
        fill: &[Role::Home, Role::Home, Role::Yard],
        seed: 89,
    },
    // ---------------------------------------------------------------- the Splitterlande
    TownDef {
        hub: HubId::Windhorst,
        layout: Layout::Terraces,
        axis: 3.01,
        centre: Vec2::new(778.0, -716.0),
        half: Vec2::new(50.4, 45.6),
        palette: "blue",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Tower, Role::Windmill],
        fill: &[Role::Home, Role::Windmill, Role::Home, Role::Yard],
        seed: 97,
    },
    TownDef {
        hub: HubId::Farnwacht,
        layout: Layout::Ring,
        axis: 0.3,
        centre: Vec2::new(778.0, 712.0),
        half: Vec2::new(40.0, 40.0),
        palette: "green",
        must: &[Role::Tavern, Role::Smithy, Role::Archery, Role::Tent, Role::Market],
        fill: &[Role::Tent, Role::Home, Role::Tent, Role::Yard, Role::Home],
        seed: 101,
    },
    TownDef {
        hub: HubId::Myzelheim,
        layout: Layout::Hillfort,
        axis: -0.14,
        centre: Vec2::new(-778.0, 712.0),
        half: Vec2::new(48.4, 48.4),
        palette: "red",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Church],
        fill: &[Role::Home, Role::Home, Role::Garden, Role::Home],
        seed: 103,
    },
    TownDef {
        hub: HubId::Prismenhall,
        layout: Layout::Citadel,
        axis: 0.11,
        centre: Vec2::new(-778.0, -716.0),
        half: Vec2::new(50.6, 44.0),
        palette: "blue",
        must: &[Role::Church, Role::Smithy, Role::Tavern, Role::Market, Role::Tower, Role::Barracks],
        fill: &[Role::Home, Role::Garden, Role::Home],
        seed: 107,
    },
    TownDef {
        hub: HubId::Sternenanker,
        layout: Layout::Ring,
        axis: 0.06,
        centre: Vec2::new(905.0, 20.0),
        half: Vec2::new(37.4, 37.4),
        palette: "yellow",
        must: &[Role::Tavern, Role::Tower, Role::Smithy, Role::Market, Role::Church],
        fill: &[Role::Home, Role::Tent, Role::Home, Role::Garden],
        seed: 109,
    },
    // ---------------------------------------------------------------- the Dämmermark
    TownDef {
        hub: HubId::Perlwacht,
        layout: Layout::Crossroads,
        axis: -2.99,
        centre: Vec2::new(-878.0, -58.0),
        half: Vec2::new(44.0, 34.0),
        palette: "blue",
        must: &[Role::Tavern, Role::Smithy, Role::Market, Role::Church, Role::Watermill],
        fill: &[Role::Home, Role::Home, Role::Garden, Role::Home, Role::Yard],
        seed: 113,
    },
    TownDef {
        hub: HubId::Gebeinwacht,
        layout: Layout::Citadel,
        axis: -0.74,
        centre: Vec2::new(-895.0, -282.0),
        half: Vec2::new(48.4, 48.4),
        palette: "red",
        must: &[Role::Tavern, Role::Smithy, Role::Barracks, Role::Tower, Role::Mine],
        fill: &[Role::Home, Role::Ruin, Role::Home, Role::Yard],
        seed: 127,
    },
    TownDef {
        hub: HubId::Letztlicht,
        layout: Layout::Ring,
        axis: 0.71,
        centre: Vec2::new(-895.0, 272.0),
        half: Vec2::new(44.0, 44.0),
        palette: "yellow",
        must: &[Role::Tavern, Role::Church, Role::Smithy, Role::Market, Role::Tower],
        fill: &[Role::Home, Role::Garden, Role::Home, Role::Tent],
        seed: 131,
    },
];

/// A building on its plot.
#[derive(Clone, Debug)]
pub struct Building {
    pub role: Role,
    pub path: String,
    pub pos: Vec2,
    pub yaw: f32,
    pub scale: f32,
    pub radius: f32,
    /// before its door, on the street
    pub door: Vec2,
}

/// Anything else put up: walls, towers, gates, lanterns, wells, stalls, crates.
#[derive(Clone, Debug)]
pub struct Piece {
    pub path: String,
    pub pos: Vec2,
    pub yaw: f32,
    pub scale: f32,
    /// a collider of this radius (0: none)
    pub col: f32,
    /// a wall: a line of colliders this long either side, along this way (with an opening in the middle if a gate)
    pub line: Option<(Vec2, f32, bool)>,
}

/// A way into a town: where it is, and which way is out.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub pos: Vec2,
    pub out: Vec2,
}

/// A piece of a town's ground, in its own frame.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// a rectangle: middle, half size
    Rect(Vec2, Vec2),
    /// an oval: middle, half size
    Oval(Vec2, Vec2),
    /// everything within a distance of a line (a round if the two ends are one)
    Capsule(Vec2, Vec2, f32),
}

impl Shape {
    /// How far inside it a point lies (in the town's frame; less than 0 outside, by about as far).
    pub fn depth(&self, l: Vec2) -> f32 {
        match *self {
            Shape::Rect(c, h) => {
                let d = (l - c).abs() - h;
                if d.x > 0.0 || d.y > 0.0 {
                    -d.max(Vec2::ZERO).length()
                } else {
                    -d.max_element()
                }
            }
            Shape::Oval(c, h) => (1.0 - ((l - c) / h).length()) * h.min_element(),
            Shape::Capsule(a, b, r) => r - seg_dist(l, a, b),
        }
    }
    pub fn outside(&self, l: Vec2) -> f32 {
        (-self.depth(l)).max(0.0)
    }
}

/// Ground raised above the rest of a town (in its own frame).
#[derive(Clone, Copy, Debug)]
pub enum Lift {
    /// level ground this much higher, rising to it over so many metres inside the shape's edge (where a retaining
    /// wall stands outside it, or the slope shows)
    Flat(Shape, f32, f32),
    /// a ramp from one point to another, this half wide, from one height to the other
    Ramp(Vec2, Vec2, f32, f32, f32),
}

impl Lift {
    fn at(&self, l: Vec2) -> f32 {
        match *self {
            Lift::Flat(s, h, soft) => h * smoothstep(0.0, soft, s.depth(l)),
            Lift::Ramp(a, b, half, h0, h1) => {
                let ab = b - a;
                let t = (l - a).dot(ab) / ab.length_squared().max(1e-6);
                if !(-0.05..=1.1).contains(&t) {
                    return 0.0;
                }
                let tc = t.clamp(0.0, 1.0);
                lerp(h0, h1, tc) * (1.0 - smoothstep(half, half + 1.5, l.distance(a + ab * tc)))
            }
        }
    }
}

pub struct TownPlan {
    pub hub: HubId,
    pub centre: Vec2,
    /// the town's own frame: along its axis, and across
    pub u: Vec2,
    pub v: Vec2,
    /// its ground: what lies inside these (its frame) is the town
    pub shape: Vec<Shape>,
    /// how high its ground is levelled
    pub ground: f32,
    /// raised ground: a castle's yard, terraces, a mound, the ramps up to them
    pub lifts: Vec<Lift>,
    /// pools sunk into it: middle, radius
    pub pools: Vec<(Vec2, f32)>,
    /// open on the sea beyond this (in its frame, across its axis): there the land falls away to the water at once
    pub shore: Option<f32>,
    /// trodden ground: squares, a parade ground, a market
    pub squares: Vec<Shape>,
    pub streets: Vec<(Vec2, Vec2)>,
    pub buildings: Vec<Building>,
    pub pieces: Vec<Piece>,
    pub gates: Vec<Gate>,
    /// inside each gate, beside the street, where someone keeps it
    pub gate_spots: Vec<Vec2>,
    /// round the square, where people stand on it
    pub spots: Vec<Vec2>,
    /// the fire on the square
    pub hearth: Vec2,
    /// places worth walking to for the townsfolk (doors, the well, the stalls, the gates)
    pub pois: Vec<Vec2>,
    /// trees planted: in gardens, on greens, round clearings (where, how big)
    pub trees: Vec<(Vec2, f32)>,
    /// piers out over the water: from the quay, to the end, how wide
    pub piers: Vec<(Vec2, Vec2, f32)>,
    /// the streets as a way to walk: where they meet or end, and the pieces of street between
    pub nodes: Vec<Vec2>,
    pub edges: Vec<(usize, usize)>,
}

impl TownPlan {
    /// A world point in the town's own frame (along its axis, across it).
    pub fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.centre;
        Vec2::new(d.dot(self.u), d.dot(self.v))
    }
    pub fn world(&self, l: Vec2) -> Vec2 {
        self.centre + self.u * l.x + self.v * l.y
    }
    /// How far a point lies outside the town's ground (0 inside).
    pub fn outside(&self, p: Vec2) -> f32 {
        let l = self.local(p);
        self.shape.iter().map(|s| s.outside(l)).fold(f32::MAX, f32::min)
    }
    /// How much the ground is raised here (a yard, a terrace, a ramp).
    pub fn lift(&self, p: Vec2) -> f32 {
        let l = self.local(p);
        self.lifts.iter().map(|x| x.at(l)).fold(0.0, f32::max)
    }
    /// The height the land is levelled to here.
    pub fn height_at(&self, p: Vec2) -> f32 {
        let mut h = self.ground + self.lift(p);
        for (c, r) in &self.pools {
            h = lerp(h, -1.3, smoothstep(r + POOL_BANK, r - 0.5, p.distance(*c)));
        }
        h
    }
    /// The door of the first building of a role (with the n-th one if there are several).
    pub fn door(&self, role: Role, n: usize) -> Option<Vec2> {
        let mut v: Vec<&Building> = self.buildings.iter().filter(|b| b.role == role).collect();
        v.sort_by(|a, b| a.pos.distance(self.centre).partial_cmp(&b.pos.distance(self.centre)).unwrap());
        v.get(n.min(v.len().saturating_sub(1))).map(|b| b.door)
    }
    /// A place round the square (k of eight), for those who stand on it.
    pub fn plaza_spot(&self, k: usize) -> Vec2 {
        if self.spots.is_empty() {
            return self.centre;
        }
        self.spots[k % self.spots.len()]
    }
    /// The fire on the square.
    pub fn fire(&self) -> Vec2 {
        self.hearth
    }
    /// Inside a gate (the n-th, or the last there is), beside the street.
    pub fn gate_spot(&self, n: usize) -> Vec2 {
        self.gate_spots.get(n.min(self.gate_spots.len().saturating_sub(1))).copied().unwrap_or(self.centre)
    }
}

/// A little random of our own, so that every town is the same each time.
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 10_000) as f32 / 10_000.0
    }
}

const STREET_HALF: f32 = ROAD_HALF_WIDTH;
const WALL_SCALE: f32 = 3.2;
/// a wall piece's length (the model is two units long)
const WALL_LEN: f32 = 2.0 * WALL_SCALE;
/// a palisade piece's scale (as long as a wall piece)
const PALE: f32 = 5.5;
/// how wide the bank of a pool is, from its water out to level ground
const POOL_BANK: f32 = 5.0;

fn yaw_facing(dir: Vec2) -> f32 {
    // (the town's models have their door on +z: turned by yaw, +z goes to (sin, cos))
    dir.x.atan2(dir.y)
}

fn yaw_along(dir: Vec2) -> f32 {
    // (a wall piece runs along its x: turned by yaw, +x goes to (cos, -sin))
    (-dir.y).atan2(dir.x)
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    p.distance(foot(p, a, b))
}

/// The point of a line nearest a point.
pub fn foot(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    a + ab * t
}

/// The fence pieces lie along their z, a unit off their middle on x: where to put one so that it runs along `along`
/// through `at`.
fn fence_at(at: Vec2, along: Vec2, scale: f32) -> Vec2 {
    // (turned to run along `along`, the piece's +x points to (cos, -sin) of its yaw: the model's line lies at x = -1)
    let yaw = yaw_facing(along);
    let x = Vec2::new(yaw.cos(), -yaw.sin());
    at + x * scale
}

fn l(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The way that lies at so many degrees (in a town's frame).
fn deg(a: f32) -> Vec2 {
    Vec2::from_angle(a.to_radians())
}

/// The corners of a wall round an oval, `n` of them, turned so that the first gate (an angle) lies in the middle of a
/// side; and each gate moved to the middle of the side nearest it: where it is, and its way out.
fn oval_ring(c: Vec2, half: Vec2, n: usize, gates: &[f32]) -> (Vec<Vec2>, Vec<(Vec2, Vec2)>) {
    let step = TAU / n as f32;
    // (the angles round the oval, not the ways out from its middle)
    let param = |g: f32| (g.sin() / half.y).atan2(g.cos() / half.x);
    let rot = gates.first().map(|g| param(*g)).unwrap_or(0.0) - step * 0.5;
    let corners: Vec<Vec2> = (0..n).map(|k| c + Vec2::new(half.x * (rot + k as f32 * step).cos(), half.y * (rot + k as f32 * step).sin())).collect();
    let gates = gates
        .iter()
        .map(|g| {
            let k = ((param(*g) - rot) / step).floor().rem_euclid(n as f32) as usize % n;
            let (a, b) = (corners[k], corners[(k + 1) % n]);
            let mid = (a + b) * 0.5;
            let along = (b - a).normalize();
            let mut out = Vec2::new(along.y, -along.x);
            if out.dot(mid - c) < 0.0 {
                out = -out;
            }
            (mid, out)
        })
        .collect();
    (corners, gates)
}

/// What a town is walled with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wall {
    /// stone, with a gate piece where a street goes through
    Stone,
    /// a timber palisade, open where a street goes through
    Pales,
    /// a low stone edge along the water, open where a pier goes out
    Quay,
}

/// A row of plots.
#[derive(Clone, Copy)]
enum Row {
    /// along a straight street: from `start` along `along` (the town's frame), the plots on `side`, so long
    Line { start: Vec2, along: Vec2, side: Vec2, len: f32 },
    /// outside an oval street (middle, half size), from one angle round to another (radians)
    Arc { c: Vec2, half: Vec2, a0: f32, a1: f32 },
    /// round the inside of a clearing (middle, radius), their backs to its edge, from one angle round to another
    Rim { c: Vec2, rad: f32, a0: f32, a1: f32 },
}

impl Row {
    /// Where a plot so far along the row lies, for a house of this radius standing back so far, and which way its door
    /// looks (none: the row is full).
    fn plot(&self, at: f32, r: f32, back: f32) -> Option<(Vec2, Vec2)> {
        let off = STREET_HALF + 1.6 + r + back;
        match *self {
            Row::Line { start, along, side, len } => (at + 2.0 * r <= len).then(|| (start + along * (at + r) + side * off, -side)),
            Row::Arc { c, half, a0, a1 } => {
                // (measured round where the houses stand, not along the street)
                let rad = (half.x + half.y) * 0.5 + STREET_HALF + 5.6;
                if (at + 2.0 * r) / rad > (a1 - a0).abs() {
                    return None;
                }
                let a = a0 + (at + r) / rad * (a1 - a0).signum();
                let on = c + Vec2::new(half.x * a.cos(), half.y * a.sin());
                let n = Vec2::new(a.cos() / half.x, a.sin() / half.y).normalize();
                Some((on + n * off, -n))
            }
            Row::Rim { c, rad, a0, a1 } => {
                let mid = rad - 6.0;
                if (at + 2.0 * r) / mid > (a1 - a0).abs() {
                    return None;
                }
                let n = Vec2::from_angle(a0 + (at + r) / mid * (a1 - a0).signum());
                Some((c + n * (rad - r - back), -n))
            }
        }
    }
}

/// A town being laid out.
struct Lay<'a> {
    def: &'a TownDef,
    p: TownPlan,
    dice: Dice,
    /// what it must still have
    must: Vec<Role>,
    fill_i: usize,
    /// places kept free of houses and things: where people stand, the fire (where, how far round)
    keep: Vec<(Vec2, f32)>,
    /// how far inside the edge of its ground the houses keep (a wall stands on it)
    edge: f32,
    /// how far a house may turn from square to its street (radians)
    jitter: f32,
}

impl<'a> Lay<'a> {
    fn new(def: &'a TownDef) -> Self {
        let u = Vec2::from_angle(def.axis);
        let v = Vec2::new(-u.y, u.x);
        let ground = ZONE_CENTERS[region_of(hub(def.hub).zone)].base + 1.0;
        Lay {
            def,
            p: TownPlan {
                hub: def.hub,
                centre: def.centre,
                u,
                v,
                shape: vec![],
                ground,
                lifts: vec![],
                pools: vec![],
                shore: None,
                squares: vec![],
                streets: vec![],
                buildings: vec![],
                pieces: vec![],
                gates: vec![],
                gate_spots: vec![],
                spots: vec![],
                hearth: def.centre,
                pois: vec![],
                trees: vec![],
                piers: vec![],
                nodes: vec![],
                edges: vec![],
            },
            dice: Dice(def.seed.wrapping_mul(2_654_435_761).max(1)),
            must: def.must.to_vec(),
            fill_i: 0,
            keep: vec![],
            edge: 2.0,
            jitter: 0.06,
        }
    }
    fn w(&self, l: Vec2) -> Vec2 {
        self.p.world(l)
    }
    fn wd(&self, d: Vec2) -> Vec2 {
        self.p.u * d.x + self.p.v * d.y
    }
    fn roll(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.dice.next()
    }
    fn pal(&self) -> &'static str {
        self.def.palette
    }

    // ------------------------------------------------------------------ streets (in the town's frame)
    fn street(&mut self, a: Vec2, b: Vec2) {
        let s = (self.w(a), self.w(b));
        self.p.streets.push(s);
    }
    fn path(&mut self, pts: &[Vec2]) {
        for w in pts.windows(2) {
            self.street(w[0], w[1]);
        }
    }
    fn oval_street(&mut self, c: Vec2, half: Vec2, n: usize) {
        let at = |k: usize| {
            let a = k as f32 / n as f32 * TAU;
            c + Vec2::new(half.x * a.cos(), half.y * a.sin())
        };
        for k in 0..n {
            self.street(at(k), at(k + 1));
        }
    }

    // ------------------------------------------------------------------ the houses
    /// Whether a house of this radius may stand here (world), its door toward `face`: on the town's ground and clear
    /// of its edge, on level ground, off the streets and squares, clear of the other houses and their doors, of
    /// walls, towers and wells, of the places kept for people, of water; and its door on open ground.
    fn fits(&self, pos: Vec2, r: f32, face: Vec2) -> bool {
        self.misfit(pos, r, face).is_none()
    }
    /// What stands in the way of a house here, if anything.
    fn misfit(&self, pos: Vec2, r: f32, face: Vec2) -> Option<&'static str> {
        let p = &self.p;
        if p.outside(pos) > 0.0 {
            return Some("outside");
        }
        let level = p.lift(pos);
        for k in 0..8 {
            let d = Vec2::from_angle(k as f32 * FRAC_PI_4);
            if p.outside(pos + d * (r + self.edge)) > 0.0 {
                return Some("edge");
            }
            if (p.lift(pos + d * r) - level).abs() > 0.3 {
                return Some("slope");
            }
        }
        if p.buildings.iter().any(|b| b.pos.distance(pos) < b.radius + r + 0.8 || b.door.distance(pos) < r + 1.0) {
            return Some("house");
        }
        if p.streets.iter().any(|(a, b)| seg_dist(pos, *a, *b) < r + STREET_HALF + 0.3) {
            return Some("street");
        }
        if p.squares.iter().any(|s| s.outside(p.local(pos)) < r + 0.5) {
            return Some("square");
        }
        if p.pools.iter().any(|(c, pr)| c.distance(pos) < pr + r + POOL_BANK) || p.trees.iter().any(|(c, _)| c.distance(pos) < r + 2.0) {
            return Some("pool/tree");
        }
        if p.pieces.iter().any(|pc| pc.col > 0.0 && pc.pos.distance(pos) < pc.col + r + 0.4) {
            return Some("piece");
        }
        if p.pieces.iter().any(|pc| pc.line.is_some_and(|(d, h, _)| seg_dist(pos, pc.pos - d * h, pc.pos + d * h) < r + 1.4)) {
            return Some("wall");
        }
        if self.keep.iter().any(|(c, kr)| c.distance(pos) < kr + r) {
            return Some("keep");
        }
        if kept_clear(pos, r) {
            return Some("kept");
        }
        let door = pos + face * (r + 1.6);
        if p.outside(door) > 0.0
            || p.buildings.iter().any(|b| b.pos.distance(door) < b.radius + 1.0)
            || p.pools.iter().any(|(c, pr)| c.distance(door) < pr + POOL_BANK)
            || p.pieces.iter().any(|pc| pc.col > 0.0 && pc.pos.distance(door) < pc.col + 0.6)
        {
            return Some("door");
        }
        None
    }

    /// Puts up a house of this role here (world), its door toward `face`, if the plot is free.
    fn build(&mut self, role: Role, pos: Vec2, face: Vec2) -> bool {
        if !self.fits(pos, role.radius(), face) {
            return false;
        }
        self.put(role, pos, face);
        true
    }

    /// Puts it up whatever is there (for what a town is built round: its castle, its church). Homes come in two kinds
    /// and sizes, and every house stands a little crooked, as houses do.
    fn put(&mut self, role: Role, pos: Vec2, face: Vec2) {
        let face = face.normalize_or(self.p.v);
        let (mut path, mut scale, r) = role.model(self.pal());
        if role == Role::Home {
            if self.dice.next() < 0.5 {
                path = path.replace("home_A", "home_B");
            }
            scale *= self.roll(0.94, 1.05);
        }
        let yaw = yaw_facing(face) + self.roll(-self.jitter, self.jitter);
        self.p.buildings.push(Building { role, path, pos, yaw, scale, radius: r, door: pos + face * (r + 1.6) });
    }

    /// Plots along the rows, round them all a plot at a time (so that what the town must have stands where the rows
    /// begin, on every side); `back` how far a house may stand back from its street, `gap` between houses. Where what
    /// is next does not fit, what comes after it may (a smaller house it must have, or what fills the rest): the big
    /// ones wait for a plot of their size.
    fn rows(&mut self, rows: &[Row], back: (f32, f32), gap: (f32, f32)) {
        let mut cur = vec![0.0f32; rows.len()];
        let mut open = vec![true; rows.len()];
        while open.iter().any(|o| *o) {
            for (i, row) in rows.iter().enumerate() {
                if !open[i] {
                    continue;
                }
                let b = self.roll(back.0, back.1);
                let fill = self.def.fill[self.fill_i % self.def.fill.len()];
                let mut tried: Vec<Role> = Vec::new();
                let mut done = false;
                let mut any = false;
                for (k, role) in self.must.iter().copied().map(Some).chain([Some(fill)]).enumerate().collect::<Vec<_>>() {
                    let Some(role) = role else { continue };
                    if tried.contains(&role) {
                        continue;
                    }
                    tried.push(role);
                    let r = role.radius();
                    let Some((at, face)) = row.plot(cur[i], r, b) else { continue };
                    any = true;
                    let (pos, face) = (self.w(at), self.wd(face));
                    if self.build(role, pos, face) {
                        if k < self.must.len() {
                            self.must.remove(k);
                        } else {
                            self.fill_i += 1;
                        }
                        cur[i] += 2.0 * r + self.roll(gap.0, gap.1);
                        done = true;
                        break;
                    }
                }
                if !any {
                    open[i] = false;
                } else if !done {
                    cur[i] += 3.0;
                }
            }
        }
    }

    /// The free plot for a house of this role nearest a place (the town's frame), its door toward the nearest street
    /// (or toward `face`); whether there was one.
    fn near(&mut self, role: Role, target: Vec2, face: Option<Vec2>) -> bool {
        let r = role.radius();
        let reach = self.def.half.max_element() * 1.6 + 10.0;
        let mut best: Option<(f32, Vec2, Vec2)> = None;
        let mut y = -reach;
        while y <= reach {
            let mut x = -reach;
            while x <= reach {
                let at = l(x, y);
                x += 2.0;
                let pos = self.w(at);
                if self.p.outside(pos) > 0.0 {
                    continue;
                }
                let face = match face {
                    Some(f) => self.wd(f),
                    None => {
                        let Some(foot) = self.p.streets.iter().map(|(a, b)| foot(pos, *a, *b)).min_by(|a, b| a.distance(pos).partial_cmp(&b.distance(pos)).unwrap()) else { continue };
                        if foot.distance(pos) > r + STREET_HALF + 6.0 {
                            continue;
                        }
                        (foot - pos).normalize_or(self.p.u)
                    }
                };
                let d = at.distance(target);
                if best.is_some_and(|b| b.0 <= d) || !self.fits(pos, r, face) {
                    continue;
                }
                best = Some((d, pos, face));
            }
            y += 2.0;
        }
        let Some((_, pos, face)) = best else { return false };
        self.put(role, pos, face);
        true
    }

    /// What the town must have and found no plot for along its rows: the free plot nearest its middle.
    fn place_rest(&mut self) {
        while let Some(role) = self.must.first().copied() {
            self.near(role, Vec2::ZERO, None);
            self.must.remove(0);
        }
    }

    // ------------------------------------------------------------------ things put up
    fn piece(&mut self, path: String, pos: Vec2, yaw: f32, scale: f32, col: f32) {
        self.p.pieces.push(Piece { path, pos, yaw, scale, col, line: None });
    }
    fn prop(&mut self, name: &str, pos: Vec2, yaw: f32) {
        self.piece(format!("models/town/{name}.gltf"), pos, yaw, 4.0, 0.0);
    }
    fn lantern(&mut self, pos: Vec2, face: Vec2) {
        self.piece("models/grave/post_lantern.gltf".into(), pos, yaw_facing(face), 1.1, 0.4);
    }
    fn flag(&mut self, pos: Vec2) {
        let (pal, yaw) = (self.pal(), self.roll(-0.4, 0.4) + 0.8);
        self.piece(format!("models/town/flag_{pal}.gltf"), pos, yaw, 10.0, 0.3);
    }
    fn tree(&mut self, pos: Vec2, scale: f32) {
        self.p.trees.push((pos, scale));
    }
    /// A tower (the town's frame): stone ones on stone walls, timber ones on palisades.
    fn tower(&mut self, at: Vec2, stone: bool) {
        let (pal, pos) = (self.pal(), self.w(at));
        let (path, scale) = if stone { (format!("models/town/building_tower_B_{pal}.gltf"), 3.8) } else { (format!("models/town/building_tower_A_{pal}.gltf"), 3.2) };
        let yaw = yaw_facing(self.p.centre - pos);
        self.piece(path, pos, yaw, scale, 2.6);
    }
    /// Whether a thing of this radius may stand here (world): on the town's ground, clear of houses, walls, towers,
    /// trees, water, and the places kept for people.
    fn free(&self, pos: Vec2, r: f32) -> bool {
        let p = &self.p;
        p.outside(pos) <= 0.0
            && p.buildings.iter().all(|b| b.pos.distance(pos) > b.radius + r && b.door.distance(pos) > r + 1.0)
            && p.pieces.iter().all(|pc| pc.col <= 0.0 || pc.pos.distance(pos) > pc.col + r)
            && p.pieces.iter().all(|pc| pc.line.is_none_or(|(d, h, _)| seg_dist(pos, pc.pos - d * h, pc.pos + d * h) > r + 1.4))
            && self.keep.iter().all(|(c, kr)| c.distance(pos) > kr + r)
            && p.pools.iter().all(|(c, pr)| c.distance(pos) > pr + 2.5 + r)
            && p.trees.iter().all(|(c, _)| c.distance(pos) > r + 1.2)
    }
    fn off_streets(&self, pos: Vec2, by: f32) -> bool {
        self.p.streets.iter().all(|(a, b)| seg_dist(pos, *a, *b) > STREET_HALF + by)
    }

    /// Fruit trees on the open ground behind the houses: wherever, on a loose grid, there is room for one well inside
    /// the town's edge and away from its streets, squares and doors.
    fn orchard(&mut self, spacing: f32, chance: f32) {
        let reach = self.def.half.max_element() * 1.3;
        let mut y = -reach;
        while y <= reach {
            let mut x = -reach;
            while x <= reach {
                let at = l(x + self.roll(-1.5, 1.5), y + self.roll(-1.5, 1.5));
                x += spacing;
                let p = self.w(at);
                let depth = self.p.shape.iter().map(|s| s.depth(at)).fold(f32::MIN, f32::max);
                if depth < 4.0 || self.dice.next() > chance || !self.off_streets(p, 3.0) || !self.free(p, 2.2) {
                    continue;
                }
                if self.p.squares.iter().any(|q| q.outside(at) < 3.0) || self.p.buildings.iter().any(|b| b.pos.distance(p) < b.radius + 3.0 || b.door.distance(p) < 3.5) {
                    continue;
                }
                let s = self.roll(0.7, 0.95);
                self.tree(p, s);
            }
            y += spacing;
        }
    }

    // ------------------------------------------------------------------ gates and walls (the town's frame)
    /// A way in where a street leaves the town (`at` on its edge, `out` the way out): the roads of the land are led to
    /// it (see `roads`), someone may keep it (a place just inside, beside the street), a lantern stands either side
    /// and the town's flags fly over it.
    fn gate(&mut self, at: Vec2, out: Vec2) {
        let out = out.normalize();
        let side = out.perp();
        let (pos, wout) = (self.w(at), self.wd(out));
        self.p.gates.push(Gate { pos, out: wout });
        let spot = self.w(at - out * 5.5 + side * 4.6);
        self.p.gate_spots.push(spot);
        self.keep.push((spot, 1.6));
        let poi = self.w(at - out * 6.0);
        self.p.pois.push(poi);
        for s in [-1.0, 1.0] {
            let (lp, lf) = (self.w(at - out * 2.5 + side * s * 4.4), self.wd(-side * s));
            self.lantern(lp, lf);
            let fp = self.w(at - out * 1.6 + side * s * 6.4);
            self.flag(fp);
        }
    }

    /// A wall from one corner to the next (the town's frame), a gate piece (or an opening) centred on each gate on it,
    /// the pieces between fitted to the length.
    fn wall_run(&mut self, a: Vec2, b: Vec2, kind: Wall, gates: &[Vec2]) {
        let len = a.distance(b);
        if len < 0.5 {
            return;
        }
        let dir = (b - a) / len;
        let mut ts: Vec<f32> = gates.iter().map(|g| (*g - a).dot(dir)).collect();
        ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let mut from = 0.0;
        for t in ts {
            self.wall_fill(a, dir, from, t - WALL_LEN * 0.5, kind);
            self.wall_piece(a + dir * t, dir, kind, true, WALL_LEN);
            from = t + WALL_LEN * 0.5;
        }
        self.wall_fill(a, dir, from, len, kind);
    }
    fn wall_fill(&mut self, a: Vec2, dir: Vec2, t0: f32, t1: f32, kind: Wall) {
        let len = t1 - t0;
        if len < 1.0 {
            return;
        }
        let n = (len / WALL_LEN - 0.15).ceil().max(1.0) as usize;
        let step = len / n as f32;
        for k in 0..n {
            self.wall_piece(a + dir * (t0 + (k as f32 + 0.5) * step), dir, kind, false, step);
        }
    }
    fn wall_piece(&mut self, at: Vec2, dir: Vec2, kind: Wall, gate: bool, len: f32) {
        let (pos, wdir) = (self.w(at), self.wd(dir));
        match kind {
            Wall::Stone => {
                let path = if gate { "models/town/wall_straight_gate.gltf" } else { "models/town/wall_straight.gltf" };
                self.p.pieces.push(Piece { path: path.into(), pos, yaw: yaw_along(wdir), scale: WALL_SCALE, col: 0.0, line: Some((wdir, len * 0.5, gate)) });
            }
            Wall::Pales | Wall::Quay if !gate => {
                let model = if kind == Wall::Pales { "fence_wood_straight" } else { "fence_stone_straight" };
                self.p.pieces.push(Piece { path: format!("models/town/{model}.gltf"), pos: fence_at(pos, wdir, PALE), yaw: yaw_facing(wdir), scale: PALE, col: 0.0, line: None });
                // (its colliders along the fence's own line, which lies off the piece's middle)
                self.p.pieces.push(Piece { path: String::new(), pos, yaw: 0.0, scale: 1.0, col: 0.0, line: Some((wdir, len * 0.5, false)) });
            }
            _ => {}
        }
    }
    /// A wall round (the last corner joined to the first), towers at its corners if asked.
    fn wall_loop(&mut self, corners: &[Vec2], kind: Wall, gates: &[Vec2], towers: bool) {
        let n = corners.len();
        for i in 0..n {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            let gs: Vec<Vec2> = gates.iter().copied().filter(|g| seg_dist(*g, a, b) < 0.6).collect();
            self.wall_run(a, b, kind, &gs);
            if towers {
                self.tower(a, kind == Wall::Stone);
            }
        }
    }
    /// A wall along a line of corners (open at its ends), towers at all of them if asked.
    fn wall_line(&mut self, pts: &[Vec2], kind: Wall, gates: &[Vec2], towers: bool) {
        for w in pts.windows(2) {
            let gs: Vec<Vec2> = gates.iter().copied().filter(|g| seg_dist(*g, w[0], w[1]) < 0.6).collect();
            self.wall_run(w[0], w[1], kind, &gs);
        }
        if towers {
            for p in pts {
                self.tower(*p, kind == Wall::Stone);
            }
        }
    }

    // ------------------------------------------------------------------ squares (the town's frame)
    /// Eight places round a square, on an oval round its middle, for those who stand on it.
    fn spots(&mut self, c: Vec2, rad: Vec2, phase: f32) {
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU + phase;
            let p = self.w(c + Vec2::new(a.cos() * rad.x, a.sin() * rad.y));
            self.p.spots.push(p);
            self.keep.push((p, 1.4));
        }
    }
    fn well(&mut self, at: Vec2) {
        let (pal, p) = (self.pal(), self.w(at));
        let yaw = self.p.v.x.atan2(self.p.v.y);
        self.piece(format!("models/town/building_well_{pal}.gltf"), p, yaw, 3.0, 1.4);
        let poi = p + self.p.u * 2.6;
        self.p.pois.push(poi);
    }
    fn hearth(&mut self, at: Vec2) {
        let p = self.w(at);
        self.p.hearth = p;
        self.keep.push((p, 1.8));
    }
    fn bench(&mut self, at: Vec2, face: Vec2) {
        let (p, f) = (self.w(at), self.wd(face));
        self.piece("models/grave/bench.gltf".into(), p, yaw_facing(f), 1.3, 0.0);
    }
    /// Wares on the ground: a crate, a sack, a barrel.
    fn stall(&mut self, at: Vec2) {
        let p = self.w(at);
        let (u, v) = (self.p.u, self.p.v);
        self.piece("models/town/crate_A_big.gltf".into(), p + u * 1.6, 0.3, 4.0, 0.0);
        self.piece("models/town/sack.gltf".into(), p - u * 1.4 + v * 0.8, 1.0, 4.0, 0.0);
        self.piece("models/town/barrel.gltf".into(), p - v * 1.5, 0.0, 4.0, 0.0);
        self.p.pois.push(p);
    }
    /// A market stall: a canopy on four posts, wares under it and beside it.
    fn canopy(&mut self, at: Vec2, turn: f32) {
        let p = self.w(at);
        let yaw = self.p.u.x.atan2(self.p.u.y) + turn;
        self.piece("models/town/tent.gltf".into(), p, yaw, 6.5, 1.3);
        let (a, b) = (Vec2::new(yaw.cos(), -yaw.sin()), Vec2::new(yaw.sin(), yaw.cos()));
        let wares: [&str; 3] = match (self.dice.next() * 3.0) as usize {
            0 => ["crate_A_big", "sack", "barrel"],
            1 => ["crate_long_A", "crate_B_big", "sack"],
            _ => ["barrel", "crate_A_big", "bucket_water"],
        };
        self.prop(wares[0], p + a * 0.5 + b * 0.3, yaw);
        self.prop(wares[1], p - a * 0.7 - b * 0.4, yaw + 0.6);
        self.prop(wares[2], p + a * 2.3 - b * 1.1, yaw + 1.3);
    }
    /// The old square: trodden ground, a well on one corner and the fire across it, benches, two stalls, lanterns.
    fn classic_square(&mut self, c: Vec2, r: f32) {
        self.p.squares.push(Shape::Rect(c, Vec2::splat(r)));
        self.spots(c, Vec2::splat(r - 3.0), 0.4);
        self.well(c + l(5.0, 5.0));
        self.hearth(c - l(5.0, 5.0));
        for k in 0..4 {
            let d = Vec2::from_angle(k as f32 * FRAC_PI_2 + FRAC_PI_4);
            if k != 0 {
                self.bench(c + d * (r - 2.5), -d);
            }
            let lp = self.w(c + d * (r + 0.5));
            self.piece("models/grave/post_lantern.gltf".into(), lp, 0.0, 1.1, 0.4);
        }
        for k in [1, 3] {
            let d = Vec2::from_angle(k as f32 * FRAC_PI_2 + FRAC_PI_4);
            self.stall(c + d * (r - 6.0));
        }
    }

    // ------------------------------------------------------------------ the layouts
    /// Herdmoor: the walled crossroads.
    fn crossroads(&mut self) {
        let plaza = 12.0;
        // (the wall's sides a whole number of pieces long, odd, so that a piece stands in the middle of each side, on
        // the street)
        let fit = |h: f32| {
            let mut n = ((h * 2.0 + 8.0) / WALL_LEN).ceil() as i32;
            if n % 2 == 0 {
                n += 1;
            }
            n as f32 * WALL_LEN * 0.5
        };
        let b = l(fit(self.def.half.x), fit(self.def.half.y));
        self.p.shape = vec![Shape::Rect(Vec2::ZERO, b)];
        self.jitter = 0.07;
        // the main street from gate to gate, the cross street likewise, and the lane round inside the wall
        self.street(l(-b.x - 10.0, 0.0), l(b.x + 10.0, 0.0));
        self.street(l(0.0, -b.y - 10.0), l(0.0, b.y + 10.0));
        let lane = b - Vec2::splat(4.5);
        self.path(&[l(-lane.x, -lane.y), l(lane.x, -lane.y), l(lane.x, lane.y), l(-lane.x, lane.y), l(-lane.x, -lane.y)]);
        let gates = [l(-b.x, 0.0), l(0.0, -b.y), l(b.x, 0.0), l(0.0, b.y)];
        for g in gates {
            self.gate(g, g);
        }
        self.classic_square(Vec2::ZERO, plaza);
        // plots along both streets, either side, outward from the square
        let mut rows = Vec::new();
        for along in [l(1.0, 0.0), l(-1.0, 0.0)] {
            for side in [l(0.0, 1.0), l(0.0, -1.0)] {
                rows.push(Row::Line { start: along * (plaza + 2.5), along, side, len: lane.x - STREET_HALF - 4.0 - plaza });
            }
        }
        for along in [l(0.0, 1.0), l(0.0, -1.0)] {
            for side in [l(1.0, 0.0), l(-1.0, 0.0)] {
                rows.push(Row::Line { start: along * (plaza + 2.5), along, side, len: lane.y - STREET_HALF - 4.0 - plaza });
            }
        }
        self.rows(&rows, (0.0, 1.0), (2.2, 3.2));
        // and the back rows: along the lane, doors toward it, filling the blocks between the streets
        let mut back = Vec::new();
        for (sx, sy) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            back.push(Row::Line { start: l(sx * (STREET_HALF + 3.0), sy * lane.y), along: l(sx, 0.0), side: l(0.0, -sy), len: lane.x - 9.0 - STREET_HALF });
            back.push(Row::Line { start: l(sx * lane.x, sy * (STREET_HALF + 3.0)), along: l(0.0, sy), side: l(-sx, 0.0), len: lane.y - 9.0 - STREET_HALF });
        }
        self.rows(&back, (0.0, 0.8), (2.2, 3.2));
        self.place_rest();
        let corners = [l(-b.x, -b.y), l(b.x, -b.y), l(b.x, b.y), l(-b.x, b.y)];
        self.wall_loop(&corners, Wall::Stone, &gates, true);
    }

    /// Dornwacht: a forest camp in a ring round its green, a round palisade, towers at its gates.
    fn ring(&mut self) {
        let rp = self.def.half.x;
        let rs = 21.0;
        self.p.shape = vec![Shape::Oval(Vec2::ZERO, Vec2::splat(rp))];
        self.jitter = 0.14;
        // (gates: toward Herdmoor, toward Reifwacht, toward the crypt)
        let n = (TAU * rp / WALL_LEN).round() as usize;
        let (corners, gates) = oval_ring(Vec2::ZERO, Vec2::splat(rp), n, &[62f32.to_radians(), (-61f32).to_radians(), (-170f32).to_radians()]);
        self.oval_street(Vec2::ZERO, Vec2::splat(rs), 18);
        for (g, out) in &gates {
            let d = g.normalize();
            self.street(d * rs, *g + *out * 10.0);
            self.gate(*g, *out);
        }
        // the green: trodden round the middle, the well and the fire on it, the watchtower over it
        self.p.squares.push(Shape::Oval(Vec2::ZERO, Vec2::splat(10.5)));
        self.spots(Vec2::ZERO, Vec2::splat(8.0), 0.4);
        self.well(deg(45.0) * 5.6);
        self.hearth(deg(225.0) * 5.6);
        for a in [135.0, 315.0] {
            self.bench(deg(a) * 9.6, -deg(a));
        }
        let tw = deg(-118.0) * 14.4;
        let (tp, tf) = (self.w(tw), self.wd(-tw));
        self.put(Role::Tower, tp, tf);
        for (k, a) in [10.0f32, 100.0, 165.0, -30.0, -80.0, -160.0].into_iter().enumerate() {
            let p = self.w(deg(a) * (14.0 + (k % 2) as f32 * 1.5));
            if self.free(p, 2.0) {
                let s = self.roll(0.8, 1.0);
                self.tree(p, s);
            }
        }
        // round the ring, between the gates
        let mut angles: Vec<f32> = gates.iter().map(|(g, _)| g.y.atan2(g.x)).collect();
        angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut rows = Vec::new();
        for (i, a0) in angles.iter().enumerate() {
            let a1 = if i + 1 < angles.len() { angles[i + 1] } else { angles[0] + TAU };
            let m = (a0 + a1) * 0.5;
            rows.push(Row::Arc { c: Vec2::ZERO, half: Vec2::splat(rs), a0: m, a1: *a0 + 0.12 });
            rows.push(Row::Arc { c: Vec2::ZERO, half: Vec2::splat(rs), a0: m + 0.02, a1: a1 - 0.12 });
        }
        self.rows(&rows, (0.0, 2.0), (1.2, 3.0));
        self.place_rest();
        // and tents and huts pitched against the palisade behind them, wherever there is room
        let rim: Vec<Row> = rows
            .iter()
            .filter_map(|r| match r {
                Row::Arc { a0, a1, .. } => Some(Row::Rim { c: Vec2::ZERO, rad: rp - 0.8, a0: *a0, a1: *a1 }),
                _ => None,
            })
            .collect();
        self.rows(&rim, (1.2, 2.2), (1.0, 2.5));
        let gs: Vec<Vec2> = gates.iter().map(|g| g.0).collect();
        self.wall_loop(&corners, Wall::Pales, &gs, false);
        // (a timber tower either side of each gate)
        for (g, out) in &gates {
            for s in [-1.0, 1.0] {
                let at = *g + out.perp() * s * 6.2 - *out * 1.0;
                self.tower(at, false);
            }
        }
    }

    /// Glutfeste: the castle on its raised yard at the south end, the parade ground before it, the barracks and the
    /// smithy and the mine round that, crooked lanes, a stone wall.
    fn citadel(&mut self) {
        let h = self.def.half;
        self.p.shape = vec![Shape::Rect(Vec2::ZERO, h)];
        self.jitter = 0.1;
        // the yard, raised, from its edge to beyond the wall; the ramp up to it from the parade ground
        let (yx, yy, up) = (20.0, 14.0, 3.0);
        self.p.lifts.push(Lift::Flat(Shape::Rect(l(0.0, (yy + h.y + 10.0) * 0.5), l(yx, (h.y + 10.0 - yy) * 0.5)), up, 2.0));
        self.p.lifts.push(Lift::Ramp(l(0.0, 0.5), l(0.0, yy + 2.5), 4.0, 0.0, up));
        let pg = l(0.0, -8.0);
        // streets: in at the north gate and the west, through the parade ground, up the ramp; lanes into the corners
        self.street(l(6.0, -h.y - 10.0), l(6.0, pg.y));
        self.street(l(-h.x - 10.0, pg.y), l(h.x - 6.0, pg.y));
        self.street(l(0.0, pg.y), l(0.0, 17.4));
        self.path(&[l(-20.0, pg.y), l(-27.0, 0.0), l(-27.0, h.y - 6.0)]);
        self.path(&[l(20.0, pg.y), l(27.0, 0.0), l(27.0, h.y - 6.0)]);
        self.gate(l(6.0, -h.y), l(0.0, -1.0));
        self.gate(l(-h.x, pg.y), l(-1.0, 0.0));
        // the castle, its towers, the walls holding up its yard
        let (cp, cf) = (self.w(l(0.0, 29.0)), self.wd(l(0.0, -1.0)));
        self.put(Role::Castle, cp, cf);
        let ry = yy - 0.3;
        self.wall_line(&[l(-yx - 0.3, h.y), l(-yx - 0.3, ry), l(-4.6, ry)], Wall::Stone, &[], false);
        self.wall_line(&[l(4.6, ry), l(yx + 0.3, ry), l(yx + 0.3, h.y)], Wall::Stone, &[], false);
        for s in [-1.0, 1.0] {
            self.tower(l(s * (yx + 0.3), ry), true);
            self.tower(l(s * 7.0, yy + 3.2), true);
            for k in 0..2 {
                let fp = self.w(l(s * (11.0 + k as f32 * 4.5), 19.5));
                self.flag(fp);
            }
            let tp = self.w(l(s * 14.0, 31.0));
            self.piece("models/town/tent.gltf".into(), tp, 0.3 * s, 6.5, 1.3);
            let wp = self.w(l(s * 14.0, 26.0));
            self.prop("weaponrack", wp, 0.0);
        }
        // the parade ground: the well and the fire at its back, targets and weapon racks along its front
        self.p.squares.push(Shape::Rect(pg, l(14.0, 7.0)));
        self.spots(pg, l(10.5, 4.3), 0.4);
        self.well(pg + l(-8.5, -4.5));
        self.hearth(pg + l(8.5, -4.5));
        for x in [-11.5, -8.5, 8.5, 11.5] {
            let p = self.w(pg + l(x, 5.6));
            if self.free(p, 0.8) {
                let yaw = self.p.v.x.atan2(self.p.v.y) + PI;
                self.prop("target", p, yaw);
            }
        }
        for x in [-12.5, 12.5] {
            let p = self.w(pg + l(x, 1.0));
            if self.free(p, 0.6) {
                self.prop("weaponrack", p, FRAC_PI_2);
            }
        }
        let rows = [
            Row::Line { start: l(6.0, pg.y - 7.0), along: l(0.0, -1.0), side: l(1.0, 0.0), len: h.y + pg.y - 9.0 },
            Row::Line { start: l(6.0, pg.y - 7.0), along: l(0.0, -1.0), side: l(-1.0, 0.0), len: h.y + pg.y - 9.0 },
            Row::Line { start: l(-14.0, pg.y), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - 16.0 },
            Row::Line { start: l(-14.0, pg.y), along: l(-1.0, 0.0), side: l(0.0, 1.0), len: h.x - 16.0 },
            Row::Line { start: l(14.0, pg.y), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - 16.0 },
            Row::Line { start: l(14.0, pg.y), along: l(1.0, 0.0), side: l(0.0, 1.0), len: h.x - 22.0 },
            Row::Line { start: l(-27.0, 0.0), along: l(0.0, 1.0), side: l(-1.0, 0.0), len: h.y - 4.0 },
            Row::Line { start: l(27.0, 0.0), along: l(0.0, 1.0), side: l(1.0, 0.0), len: h.y - 4.0 },
        ];
        self.rows(&rows, (0.0, 1.4), (1.4, 2.8));
        self.place_rest();
        // the town's wall, stepping up onto the yard at the south
        let corners = [l(-h.x, -h.y), l(h.x, -h.y), l(h.x, h.y), l(yx + 0.3, h.y), l(-yx - 0.3, h.y), l(-h.x, h.y)];
        self.wall_loop(&corners, Wall::Stone, &[l(6.0, -h.y), l(-h.x, pg.y)], true);
    }

    /// Reifwacht: three terraces up the mountain, each held by a wall; the street climbs from the south gate along
    /// the lower town, up a ramp at its east end, back along the middle terrace past the square to the west gate, up
    /// a ramp at the west, and along the upper town to the church.
    fn terraces(&mut self) {
        let h = self.def.half;
        self.p.shape = vec![Shape::Rect(Vec2::ZERO, h)];
        self.jitter = 0.08;
        let (e1, e2) = (14.0, -12.0);
        let (x1, x2) = (30.0, -30.0);
        let (y0, y1, y2) = (31.0, 8.0, -17.0);
        let far = h.y + 8.0;
        self.p.lifts.push(Lift::Flat(Shape::Rect(l(0.0, (e1 - far) * 0.5), l(h.x + 4.0, (e1 + far) * 0.5)), 3.0, 2.0));
        self.p.lifts.push(Lift::Flat(Shape::Rect(l(0.0, (e2 - far) * 0.5), l(h.x + 4.0, (e2 + far) * 0.5)), 6.0, 2.0));
        self.p.lifts.push(Lift::Ramp(l(x1, y0), l(x1, e1 - 2.0), 3.6, 0.0, 3.0));
        self.p.lifts.push(Lift::Ramp(l(x2, y1), l(x2, e2 - 2.0), 3.6, 3.0, 6.0));
        self.street(l(14.0, h.y + 10.0), l(14.0, y0));
        self.street(l(-36.0, y0), l(x1, y0));
        self.street(l(x1, y0), l(x1, y1));
        self.street(l(-h.x - 10.0, y1), l(x1, y1));
        self.street(l(x2, y1), l(x2, y2));
        self.street(l(x2, y2), l(36.0, y2));
        self.gate(l(-h.x, y1), l(-1.0, 0.0));
        self.gate(l(14.0, h.y), l(0.0, 1.0));
        // the walls holding up the terraces (on the lower side of each edge), open where the ramps go up
        self.wall_line(&[l(-h.x + 2.0, e1 + 0.3), l(x1 - 4.8, e1 + 0.3)], Wall::Stone, &[], false);
        self.wall_line(&[l(x1 + 4.8, e1 + 0.3), l(h.x - 2.0, e1 + 0.3)], Wall::Stone, &[], false);
        self.wall_line(&[l(-h.x + 2.0, e2 + 0.3), l(x2 - 4.8, e2 + 0.3)], Wall::Stone, &[], false);
        self.wall_line(&[l(x2 + 4.8, e2 + 0.3), l(h.x - 2.0, e2 + 0.3)], Wall::Stone, &[], false);
        // the square on the middle terrace, the church at the top
        let sq = l(-4.0, 0.5);
        self.p.squares.push(Shape::Rect(sq, l(12.0, 6.5)));
        self.spots(sq, l(9.0, 3.6), 0.4);
        self.well(sq + l(-7.5, -3.8));
        self.hearth(sq + l(7.5, -3.8));
        self.bench(sq + l(0.0, -5.0), l(0.0, 1.0));
        for x in [-12.0, -5.0, 3.0, 10.0] {
            let p = self.w(l(x, e1 - 2.4));
            if self.free(p, 0.4) && self.off_streets(p, 0.3) {
                self.flag(p);
            }
        }
        let (cp, cf) = (self.w(l(6.0, y2 - STREET_HALF - 1.6 - 5.4)), self.wd(l(0.0, 1.0)));
        self.put(Role::Church, cp, cf);
        let rows = [
            Row::Line { start: l(x1 - 4.5, y0), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: x1 - 4.5 + h.x - 4.0 },
            Row::Line { start: l(sq.x + 12.5, y1), along: l(1.0, 0.0), side: l(0.0, -1.0), len: x1 - 4.5 - sq.x - 12.5 },
            Row::Line { start: l(sq.x - 12.5, y1), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: sq.x - 12.5 - x2 - 4.5 },
            Row::Line { start: l(x2 + 4.5, y2), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - 4.0 - x2 - 4.5 },
        ];
        self.rows(&rows, (0.0, 1.0), (1.0, 2.2));
        self.place_rest();
        let p = self.w(l(h.x - 9.0, -h.y + 9.0));
        if self.free(p, 3.0) {
            let pal = self.pal();
            self.piece(format!("models/town/building_tower_A_{pal}.gltf"), p, 0.4, 4.6, 2.6);
        }
        // the town's wall, with a tower wherever it steps up a terrace
        let corners = [l(-h.x, -h.y), l(h.x, -h.y), l(h.x, e2 + 0.3), l(h.x, e1 + 0.3), l(h.x, h.y), l(-h.x, h.y), l(-h.x, e1 + 0.3), l(-h.x, e2 + 0.3)];
        self.wall_loop(&corners, Wall::Stone, &[l(-h.x, y1), l(14.0, h.y)], true);
    }

    /// Sturmhafen: walls on the landward sides, the quay open on the bay with piers out over the water, warehouses
    /// and taverns along the waterfront, the harbour square where the street from the land comes down to it.
    fn harbour(&mut self) {
        let h = self.def.half;
        let (back, quay) = (-h.y - 1.0, h.y - 3.0);
        self.p.shape = vec![Shape::Rect(l(0.0, (back + quay) * 0.5), l(h.x, (quay - back) * 0.5))];
        self.p.shore = Some(quay);
        // (low by the water)
        self.p.ground = 2.6;
        self.jitter = 0.08;
        let (ym, yq) = (-6.0, quay - 6.0);
        self.street(l(-h.x - 10.0, ym), l(h.x + 10.0, ym));
        self.street(l(0.0, back - 10.0), l(0.0, yq));
        self.street(l(-h.x + 4.0, yq), l(h.x - 4.0, yq));
        self.gate(l(0.0, back), l(0.0, -1.0));
        self.gate(l(h.x, ym), l(1.0, 0.0));
        self.gate(l(-h.x, ym), l(-1.0, 0.0));
        // the harbour square, on the waterfront
        let sq = l(0.0, yq - 7.0);
        self.p.squares.push(Shape::Rect(sq, l(12.0, 7.0)));
        self.spots(sq, l(9.0, 4.0), 0.4);
        self.well(sq + l(-8.8, -4.6));
        self.hearth(sq + l(8.8, -4.6));
        // the quay's edge, the piers, and what is landed on the quay
        let piers = [-27.0, 4.0, 27.0];
        let gaps: Vec<Vec2> = piers.iter().map(|x| l(*x, quay + 0.3)).collect();
        self.wall_line(&[l(-h.x + 1.5, quay + 0.3), l(h.x - 1.5, quay + 0.3)], Wall::Quay, &gaps, false);
        for x in piers {
            let (a, b) = (self.w(l(x, quay)), self.w(l(x, quay + 21.0)));
            self.p.piers.push((a, b, 4.2));
            for (dx, name) in [(-5.0, "crate_A_big"), (-6.4, "barrel"), (5.2, "sack"), (6.0, "crate_long_A"), (-5.6, "crate_B_big")] {
                let at = l(x + dx + self.dice.next() * 0.6, quay - 1.6 - self.dice.next() * 0.8);
                let p = self.w(at);
                if self.free(p, 0.5) {
                    let yaw = self.roll(0.0, TAU);
                    self.prop(name, p, yaw);
                }
            }
            let (lp, lf) = (self.w(l(x + 3.2, quay - 0.9)), self.p.v);
            self.lantern(lp, lf);
        }
        let rows = [
            Row::Line { start: l(STREET_HALF + 1.0, ym), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - 8.0 },
            Row::Line { start: l(-STREET_HALF - 1.0, ym), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - 8.0 },
            Row::Line { start: l(12.5, yq), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - 16.5 },
            Row::Line { start: l(-12.5, yq), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - 16.5 },
            Row::Line { start: l(STREET_HALF + 1.0, ym), along: l(1.0, 0.0), side: l(0.0, 1.0), len: h.x - 8.0 },
            Row::Line { start: l(-STREET_HALF - 1.0, ym), along: l(-1.0, 0.0), side: l(0.0, 1.0), len: h.x - 8.0 },
            Row::Line { start: l(0.0, ym - 4.0), along: l(0.0, -1.0), side: l(1.0, 0.0), len: ym - back - 6.0 },
            Row::Line { start: l(0.0, ym - 4.0), along: l(0.0, -1.0), side: l(-1.0, 0.0), len: ym - back - 6.0 },
        ];
        self.rows(&rows, (0.0, 1.0), (1.4, 2.6));
        self.place_rest();
        // walls on the landward sides, a tower on each end of the quay
        self.wall_line(&[l(-h.x, quay), l(-h.x, back), l(h.x, back), l(h.x, quay)], Wall::Stone, &[l(0.0, back), l(h.x, ym), l(-h.x, ym)], true);
    }

    /// Nebelfurt: the two streets parting at the west gate and meeting again at the east end round a long green; on
    /// the green the church with its graves, the square, the pond; the houses along the outer sides with their
    /// gardens; a palisade round it all.
    fn anger(&mut self) {
        let h = self.def.half;
        self.p.shape = vec![Shape::Oval(Vec2::ZERO, h)];
        // (low in the moor, its pond level with the pools round it)
        self.p.ground = 1.6;
        self.jitter = 0.15;
        let (jw, je, gx, gy) = (l(-46.0, 0.0), l(46.0, 0.0), 28.0, 12.0);
        // (gates: the road from the old island in the west, to the abbey north-east, to the wisps south-west)
        let (corners, gates) = oval_ring(Vec2::ZERO, h - Vec2::splat(1.0), 40, &[PI, (-55f32).to_radians(), 122f32.to_radians()]);
        self.path(&[jw, l(-gx, -gy), l(gx, -gy), je]);
        self.path(&[jw, l(-gx, gy), l(gx, gy), je]);
        let (gw, gne, gsw) = (gates[0], gates[1], gates[2]);
        self.street(jw, gw.0 + gw.1 * 10.0);
        self.street(l(gne.0.x.clamp(-gx, gx), -gy), gne.0 + gne.1 * 10.0);
        self.street(l(gsw.0.x.clamp(-gx, gx), gy), gsw.0 + gsw.1 * 10.0);
        for (g, out) in &gates {
            self.gate(*g, *out);
        }
        // the church at the west end of the green, its graves behind it; the square; the pond at the east end
        let (cp, cf) = (self.w(l(-15.0, 0.0)), self.wd(l(1.0, 0.0)));
        self.put(Role::Church, cp, cf);
        for (k, (x, y)) in [(-24.5, -2.6), (-24.5, 2.6), (-27.8, -2.4), (-27.8, 2.4), (-31.0, 0.0)].into_iter().enumerate() {
            let p = self.w(l(x, y));
            let yaw = self.p.u.x.atan2(self.p.u.y) + self.roll(-0.15, 0.15) - FRAC_PI_2;
            let model = if k % 2 == 0 { "models/grave/gravestone.gltf" } else { "models/grave/grave_A.gltf" };
            self.piece(model.into(), p, yaw, 1.2, 0.0);
        }
        let dt = self.w(l(-34.5, 0.0));
        self.piece("models/grave/tree_dead_medium.gltf".into(), dt, 0.7, 1.6, 0.4);
        for y in [-4.4, 4.4] {
            let p = self.w(l(-21.6, y));
            self.piece("models/grave/lantern_standing.gltf".into(), p, 0.0, 1.4, 0.0);
        }
        let sq = l(5.0, 0.0);
        self.p.squares.push(Shape::Oval(sq, l(9.0, 8.0)));
        self.spots(sq, l(7.0, 6.0), 0.4);
        self.well(sq + l(5.5, -5.5));
        self.hearth(sq + l(-5.5, 5.5));
        let pond = self.w(l(24.0, 0.0));
        self.p.pools.push((pond, 4.2));
        for (x, y, s) in [(30.5, 3.2, 0.8), (18.5, -4.8, 0.7)] {
            let p = self.w(l(x, y));
            self.tree(p, s);
        }
        // the houses along the outer sides of the two streets, outward from the middle
        let mut rows = Vec::new();
        for sy in [-1.0f32, 1.0] {
            for sx in [1.0f32, -1.0] {
                rows.push(Row::Line { start: l(0.0, sy * gy), along: l(sx, 0.0), side: l(0.0, sy), len: gx });
                let (a, b) = (l(sx * gx, sy * gy), l(sx * je.x, 0.0));
                let along = (b - a).normalize();
                let mut side = along.perp();
                if side.dot((a + b) * 0.5) < 0.0 {
                    side = -side;
                }
                rows.push(Row::Line { start: a + along * 2.0, along, side, len: a.distance(b) - 4.0 });
            }
        }
        self.rows(&rows, (0.5, 2.5), (1.5, 3.5));
        self.place_rest();
        self.orchard(7.5, 0.55);
        let gs: Vec<Vec2> = gates.iter().map(|g| g.0).collect();
        self.wall_loop(&corners, Wall::Pales, &gs, false);
        for (g, out) in &gates {
            let at = *g + out.perp() * 6.2 - *out * 1.0;
            self.tower(at, false);
        }
    }

    /// Bernsteinwacht: one long street, the farms either side of it each at its own distance and turn, yards and
    /// gardens between, the fields and the mills behind; the square where the street widens; a watchtower at each end
    /// and no wall.
    fn street_village(&mut self) {
        let h = self.def.half;
        self.p.shape = vec![Shape::Rect(Vec2::ZERO, h)];
        self.edge = 0.5;
        self.jitter = 0.16;
        self.street(l(-h.x - 12.0, 0.0), l(h.x + 12.0, 0.0));
        self.gate(l(h.x, 0.0), l(1.0, 0.0));
        self.gate(l(-h.x, 0.0), l(-1.0, 0.0));
        // the square: the street widening, the well and the fire, a lime tree either side with a bench under it
        let sq = l(13.0, 9.0);
        self.p.squares.push(Shape::Rect(Vec2::ZERO, sq));
        self.spots(Vec2::ZERO, l(10.0, 6.0), 0.4);
        self.well(l(7.5, -6.8));
        self.hearth(l(-7.5, 6.8));
        for s in [-1.0, 1.0] {
            let p = self.w(l(0.0, s * 10.2));
            self.tree(p, 1.05);
            self.bench(l(0.0, s * 7.6), l(0.0, -s));
        }
        let rows = [
            Row::Line { start: l(sq.x + 1.0, 0.0), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - sq.x - 5.0 },
            Row::Line { start: l(-sq.x - 1.0, 0.0), along: l(-1.0, 0.0), side: l(0.0, 1.0), len: h.x - sq.x - 5.0 },
            Row::Line { start: l(sq.x + 1.0, 0.0), along: l(1.0, 0.0), side: l(0.0, 1.0), len: h.x - sq.x - 5.0 },
            Row::Line { start: l(-sq.x - 1.0, 0.0), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - sq.x - 5.0 },
        ];
        self.rows(&rows, (0.0, 5.0), (2.0, 6.5));
        self.place_rest();
        // the mills behind the farms, and the watchtowers at either end
        self.near(Role::Windmill, l(-40.0, -22.0), Some(l(0.0, 1.0)));
        self.near(Role::Windmill, l(48.0, 22.0), Some(l(0.0, -1.0)));
        for (x, y) in [(h.x - 6.0, -8.5), (-h.x + 6.0, 8.5)] {
            let p = self.w(l(x, y));
            let (pal, yaw) = (self.pal(), self.roll(0.0, 1.0));
            self.piece(format!("models/town/building_tower_A_{pal}.gltf"), p, yaw, 3.6, 2.6);
        }
        // the fields: grain behind the farms (two strips where there is room), a fence along their fronts
        for sy in [-1.0f32, 1.0] {
            for (strip, depth) in [(0, h.y - 5.5), (1, h.y - 12.5)] {
                let mut x = -h.x + 8.0 + strip as f32 * 3.6;
                while x < h.x - 7.0 {
                    let at = l(x + self.dice.next() * 0.8, sy * depth);
                    x += 7.4;
                    let p = self.w(at);
                    if !self.free(p, 4.6) || !self.off_streets(p, 4.0) {
                        continue;
                    }
                    let yaw = (self.dice.next() * 6.0).floor() * PI / 3.0;
                    self.piece("models/town/building_grain.gltf".into(), p, yaw, 4.4, 0.0);
                    let f = self.w(at + l(0.0, -sy * 5.0));
                    if self.free(f, 0.8) && self.p.pieces.iter().all(|q| !q.path.ends_with("grain.gltf") || q.pos.distance(f) > 3.5) {
                        let along = self.p.u;
                        self.piece("models/town/fence_wood_straight.gltf".into(), fence_at(f, along, 3.4), yaw_facing(along), 3.4, 0.0);
                    }
                }
            }
        }
    }

    /// Drachenhort: the castle on its mound, the ramp up to it from the gate square, the houses round the ring street
    /// below; the ring wall broken in two places (one being mended), some of its towers fallen.
    fn hillfort(&mut self) {
        let h = self.def.half;
        let c = l(6.0, 0.0);
        self.p.shape = vec![Shape::Oval(c, h)];
        self.jitter = 0.16;
        let mound = l(14.0, 0.0);
        self.p.lifts.push(Lift::Flat(Shape::Oval(mound, l(20.0, 16.0)), 4.0, 5.0));
        self.p.lifts.push(Lift::Ramp(l(-22.0, 0.0), l(2.0, 0.0), 4.0, 0.0, 4.0));
        // (gates: the road in from the west; a postern east, up onto the ridge)
        let (corners, gates) = oval_ring(c, h - Vec2::splat(1.0), 12, &[PI, 0.0]);
        let ring = (l(8.0, 0.0), l(32.0, 25.0));
        self.oval_street(ring.0, ring.1, 20);
        let (gw, ge) = (gates[0], gates[1]);
        self.street(gw.0 + gw.1 * 10.0, l(ring.0.x - ring.1.x, 0.0));
        self.street(l(ring.0.x - ring.1.x, 0.0), l(5.0, 0.0));
        self.street(l(ring.0.x + ring.1.x, 0.0), ge.0 + ge.1 * 10.0);
        self.gate(gw.0, gw.1);
        self.gate(ge.0, ge.1);
        let (cp, cf) = (self.w(l(17.0, 0.0)), self.wd(l(-1.0, 0.0)));
        self.put(Role::Castle, cp, cf);
        for y in [-10.5, 10.5] {
            let p = self.w(l(10.0, y));
            self.flag(p);
        }
        // the gate square below the ramp
        let sq = l(-32.0, 0.0);
        self.p.squares.push(Shape::Rect(sq, l(7.5, 9.0)));
        self.spots(sq, l(4.6, 6.0), 0.4);
        self.well(sq + l(-4.8, -6.6));
        self.hearth(sq + l(-4.8, 6.6));
        let rows = [Row::Arc { c: ring.0, half: ring.1, a0: PI + 0.18, a1: TAU }, Row::Arc { c: ring.0, half: ring.1, a0: PI - 0.18, a1: 0.0 }];
        self.rows(&rows, (0.0, 2.5), (1.5, 4.0));
        self.place_rest();
        // the ring wall: whole, broken, or being mended; towers standing or fallen
        let n = corners.len();
        let gs: Vec<Vec2> = gates.iter().map(|g| g.0).collect();
        for i in 0..n {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            let on: Vec<Vec2> = gs.iter().copied().filter(|g| seg_dist(*g, a, b) < 0.6).collect();
            match i {
                3 | 8 if on.is_empty() => {
                    // (a breach: the wall stands at either end, its stones lie in the gap; one is being mended)
                    let (pa, pb) = (a + (b - a) * 0.34, a + (b - a) * 0.66);
                    self.wall_run(a, pa, Wall::Stone, &[]);
                    self.wall_run(pb, b, Wall::Stone, &[]);
                    let mid = self.w((a + b) * 0.5);
                    if i == 3 {
                        let yaw = yaw_facing(self.wd(b - a));
                        self.piece("models/town/building_scaffolding.gltf".into(), mid, yaw, 4.2, 2.5);
                        let lp = self.w((a + b) * 0.5 + (c - (a + b) * 0.5).normalize() * 5.0);
                        self.piece("models/town/building_stage_A.gltf".into(), lp, 0.5, 4.5, 0.0);
                    } else {
                        for (k, name) in ["rock_single_A", "resource_stone", "rock_single_C", "rock_single_E", "resource_stone"].iter().enumerate() {
                            let t = 0.36 + k as f32 * 0.07;
                            let off = self.roll(-1.5, 1.5);
                            let p = self.w(a + (b - a) * t + (c - a).normalize() * off);
                            let yaw = self.roll(0.0, TAU);
                            self.piece(format!("models/town/{name}.gltf"), p, yaw, 5.0, 0.0);
                        }
                    }
                }
                _ => self.wall_run(a, b, Wall::Stone, &on),
            }
            if i == 5 || i == 10 {
                let (p, yaw) = (self.w(a), self.roll(0.0, TAU));
                self.piece("models/town/building_destroyed.gltf".into(), p, yaw, 4.2, 2.6);
            } else {
                self.tower(a, true);
            }
        }
    }

    /// Smaragdhain: three clearings in the jungle strung along a path, the houses round each looking into it, the
    /// church across the middle one; the jungle's trees between them; carved poles where the path comes in.
    fn clearings(&mut self) {
        let (a, b, c) = (l(30.0, -38.0), l(0.0, 0.0), l(-36.0, 28.0));
        let (ra, rb, rc) = (21.0, 25.0, 20.0);
        let road = l(0.57, -0.82).normalize();
        let back = (c - b).normalize();
        let (g, e) = (a + road * (ra + 7.0), c + back * (rc + 7.0));
        self.p.shape = vec![
            Shape::Capsule(a, a, ra),
            Shape::Capsule(b, b, rb),
            Shape::Capsule(c, c, rc),
            Shape::Capsule(a, g - road * 6.0, 6.0),
            Shape::Capsule(a, b, 7.0),
            Shape::Capsule(b, c, 7.0),
            Shape::Capsule(c, e - back * 6.0, 6.0),
        ];
        self.edge = 1.0;
        self.jitter = 0.2;
        self.path(&[g + road * 10.0, g, a, b, c, e, e + back * 10.0]);
        self.gate(g, road);
        self.gate(e, back);
        for (at, out) in [(g, road), (e, back)] {
            for s in [-1.0, 1.0] {
                let (p, yaw) = (self.w(at - out * 1.5 + out.perp() * s * 5.0), yaw_facing(self.wd(out)));
                self.piece("models/props/totem_pole.glb".into(), p, yaw, 4.2, 0.5);
            }
        }
        // the middle clearing: its square, and the church looking across it
        self.p.squares.push(Shape::Oval(b, l(10.0, 10.0)));
        self.spots(b, l(7.2, 7.2), 0.4);
        self.well(b + deg(-10.0) * 5.4);
        self.hearth(b + deg(190.0) * 5.4);
        let ch = b + deg(55.0) * 15.6;
        let (cp, cf) = (self.w(ch), self.wd(b - ch));
        self.put(Role::Church, cp, cf);
        // the market in the first clearing
        self.p.squares.push(Shape::Oval(a, l(6.0, 6.0)));
        for k in 0..3 {
            let at = a + deg(160.0 + k as f32 * 55.0) * 4.2;
            if self.free(self.w(at), 1.5) {
                self.canopy(at, k as f32 * 0.9);
            }
        }
        let angle = |from: Vec2, to: Vec2| (to - from).y.atan2((to - from).x);
        let mut rows = Vec::new();
        for (m, rad, outs) in [(a, ra, [angle(a, g), angle(a, b)]), (b, rb, [angle(b, a), angle(b, c)]), (c, rc, [angle(c, b), angle(c, e)])] {
            let (mut o0, mut o1) = (outs[0], outs[1]);
            if o1 < o0 {
                std::mem::swap(&mut o0, &mut o1);
            }
            // (from the middle of each stretch of edge between the paths, both ways)
            let (m0, m1) = ((o0 + o1) * 0.5, (o0 + o1) * 0.5 + PI);
            rows.push(Row::Rim { c: m, rad, a0: m0, a1: o0 + 0.2 });
            rows.push(Row::Rim { c: m, rad, a0: m0 + 0.02, a1: o1 - 0.2 });
            rows.push(Row::Rim { c: m, rad, a0: m1, a1: o1 + 0.2 });
            rows.push(Row::Rim { c: m, rad, a0: m1 + 0.02, a1: o0 + TAU - 0.2 });
        }
        self.rows(&rows, (1.0, 3.0), (1.5, 3.5));
        self.place_rest();
        // the jungle round the clearings and between them
        for (m, rad) in [(a, ra), (b, rb), (c, rc)] {
            let n = (TAU * (rad + 4.0) / 8.5) as usize;
            for k in 0..n {
                let ang = k as f32 / n as f32 * TAU + self.dice.next() * 0.3;
                let dist = rad + self.roll(2.5, 6.0);
                let p = self.w(m + Vec2::from_angle(ang) * dist);
                if self.p.outside(p) < 1.5 || !self.off_streets(p, 3.5) || self.p.buildings.iter().any(|bd| bd.pos.distance(p) < bd.radius + 3.0) {
                    continue;
                }
                let s = self.roll(0.85, 1.15);
                self.tree(p, s);
            }
        }
    }

    /// Sandmark: a walled square city; inside, the great market (canopies in rows between two aisles, an oasis pool
    /// with its trees), the houses packed round it with their doors to it.
    fn bazaar(&mut self) {
        let h = self.def.half;
        self.p.shape = vec![Shape::Rect(Vec2::ZERO, h)];
        // (down in the hollow where the oasis is)
        self.p.ground = 1.8;
        self.jitter = 0.05;
        let sq = l(26.0, 20.0);
        let (lx, ly) = (sq.x + 1.0, sq.y + 1.0);
        self.path(&[l(-h.x + 4.0, -ly), l(h.x - 4.0, -ly)]);
        self.path(&[l(-h.x + 4.0, ly), l(h.x - 4.0, ly)]);
        self.street(l(-lx, -ly), l(-lx, ly));
        self.street(l(lx, -ly), l(lx, ly));
        let (gw, gs, ge) = (l(-h.x, -2.0), l(0.0, h.y), l(h.x, -2.0));
        self.street(gw - l(10.0, 0.0), l(-lx, gw.y));
        self.street(gs + l(0.0, 10.0), l(gs.x, ly));
        self.street(ge + l(10.0, 0.0), l(lx, ge.y));
        self.gate(gw, l(-1.0, 0.0));
        self.gate(gs, l(0.0, 1.0));
        self.gate(ge, l(1.0, 0.0));
        // the aisles across the market, on from the gates
        self.street(l(-lx, gw.y), l(lx, gw.y));
        self.street(l(0.0, -ly), l(0.0, ly));
        self.p.squares.push(Shape::Rect(Vec2::ZERO, sq));
        self.spots(Vec2::ZERO, sq - Vec2::splat(3.0), 0.4);
        let mid = self.w(Vec2::ZERO);
        self.keep.push((mid, 2.5));
        self.well(l(-15.0, -14.0));
        self.hearth(l(-16.0, 9.0));
        // the oasis
        let pool = l(13.0, 9.0);
        let pp = self.w(pool);
        self.p.pools.push((pp, 4.5));
        for k in 0..5 {
            let p = self.w(pool + deg(20.0 + k as f32 * 72.0) * 7.6);
            let s = self.roll(0.85, 1.05);
            self.tree(p, s);
        }
        // the stalls, in rows wherever there is room
        let mut n = 0;
        for y in [-16.5f32, -11.5, -6.8, 2.8, 8.0, 13.2, 17.0] {
            for x in [-23.0, -17.5, -12.0, -6.5, 6.5, 12.0, 17.5, 23.0] {
                let at = l(x, y);
                let p = self.w(at);
                if !self.free(p, 2.3) || !self.off_streets(p, 1.2) || self.p.squares[0].depth(at) < 2.0 {
                    continue;
                }
                self.canopy(at, if (y as i32) % 2 == 0 { 0.0 } else { FRAC_PI_2 });
                if n % 3 == 0 {
                    self.p.pois.push(p);
                }
                n += 1;
            }
        }
        let rows = [
            Row::Line { start: l(0.0, -ly), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - 6.0 },
            Row::Line { start: l(0.0, -ly), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - 6.0 },
            Row::Line { start: l(0.0, ly), along: l(1.0, 0.0), side: l(0.0, 1.0), len: h.x - 6.0 },
            Row::Line { start: l(0.0, ly), along: l(-1.0, 0.0), side: l(0.0, 1.0), len: h.x - 6.0 },
            Row::Line { start: l(-lx, 0.0), along: l(0.0, 1.0), side: l(-1.0, 0.0), len: ly - 4.0 },
            Row::Line { start: l(-lx, 0.0), along: l(0.0, -1.0), side: l(-1.0, 0.0), len: ly - 4.0 },
            Row::Line { start: l(lx, 0.0), along: l(0.0, 1.0), side: l(1.0, 0.0), len: ly - 4.0 },
            Row::Line { start: l(lx, 0.0), along: l(0.0, -1.0), side: l(1.0, 0.0), len: ly - 4.0 },
            Row::Line { start: l(lx + 4.0, -ly), along: l(1.0, 0.0), side: l(0.0, 1.0), len: h.x - lx - 8.0 },
            Row::Line { start: l(-lx - 4.0, -ly), along: l(-1.0, 0.0), side: l(0.0, 1.0), len: h.x - lx - 8.0 },
            Row::Line { start: l(lx + 4.0, ly), along: l(1.0, 0.0), side: l(0.0, -1.0), len: h.x - lx - 8.0 },
            Row::Line { start: l(-lx - 4.0, ly), along: l(-1.0, 0.0), side: l(0.0, -1.0), len: h.x - lx - 8.0 },
        ];
        self.rows(&rows, (0.0, 0.5), (1.0, 2.0));
        self.place_rest();
        let corners = [l(-h.x, -h.y), l(0.0, -h.y), l(h.x, -h.y), l(h.x, h.y), l(-h.x, h.y)];
        self.wall_loop(&corners, Wall::Stone, &[gw, gs, ge], true);
    }

    // ------------------------------------------------------------------ the finish
    /// Yards and gardens fenced, the work of the houses about them, lanterns along the streets, the doors to walk to,
    /// and the streets as a way to walk.
    fn finish(mut self) -> TownPlan {
        let plots: Vec<Building> = self.p.buildings.iter().filter(|b| matches!(b.role, Role::Yard | Role::Garden)).cloned().collect();
        for y in plots {
            let face = Vec2::new(y.yaw.sin(), y.yaw.cos());
            let back = -face;
            let along = back.perp();
            for k in -1..=1 {
                self.piece("models/town/fence_wood_straight.gltf".into(), fence_at(y.pos + back * 3.4 + along * k as f32 * 2.6, along, 2.4), yaw_facing(along), 2.4, 0.0);
            }
            if y.role == Role::Yard {
                for (k, prop) in ["crate_A_big", "barrel", "wheelbarrow", "sack"].iter().enumerate() {
                    let off = Vec2::new((k as f32 - 1.5) * 1.8, (self.dice.next() - 0.5) * 2.0);
                    let yaw = self.dice.next() * TAU;
                    self.prop(prop, y.pos + along * off.x + back * off.y, yaw);
                }
            } else {
                for s in [-1.0, 1.0] {
                    self.piece("models/town/fence_wood_straight.gltf".into(), fence_at(y.pos + along * s * 3.9 + back * 1.0, back, 2.4), yaw_facing(back), 2.4, 0.0);
                }
                let t = y.pos + back * 0.8 + along * self.roll(-1.0, 1.0);
                let s = self.roll(0.7, 0.9);
                self.tree(t, s);
                let yaw = self.dice.next() * TAU;
                self.prop("bucket_water", y.pos + face * 1.6 + along * 2.2, yaw);
                self.piece("models/grave/pumpkin_orange.gltf".into(), y.pos + face * 1.2 - along * 2.0, yaw, 0.8, 0.0);
            }
        }
        self.p.buildings.retain(|b| !matches!(b.role, Role::Yard | Role::Garden));
        // a few things by the houses that work
        for b in self.p.buildings.clone() {
            let face = Vec2::new(b.yaw.sin(), b.yaw.cos());
            let side = face.perp();
            let props: &[&str] = match b.role {
                Role::Smithy => &["weaponrack", "resource_stone", "barrel"],
                Role::Tavern => &["barrel", "barrel", "crate_long_A"],
                Role::Lumbermill => &["resource_lumber", "resource_lumber"],
                Role::Mine => &["resource_stone", "wheelbarrow"],
                Role::Barracks | Role::Archery => &["weaponrack", "target"],
                Role::Scaffold | Role::Ruin => &["resource_lumber", "pallet"],
                Role::Windmill => &["sack", "sack"],
                _ => &[],
            };
            for (k, prop) in props.iter().enumerate() {
                let p = b.pos + side * (b.radius + 1.4) * if k % 2 == 0 { 1.0 } else { -1.0 } + face * (b.radius * 0.5 - k as f32 * 1.2);
                if self.free(p, 0.3) && self.off_streets(p, 0.0) {
                    let yaw = self.dice.next() * TAU;
                    self.prop(prop, p, yaw);
                }
            }
            self.p.pois.push(b.door);
        }
        self.street_lanterns();
        let (nodes, edges) = graph(&self.p.streets);
        self.p.nodes = nodes;
        self.p.edges = edges;
        self.p
    }

    /// Lanterns along the streets, every fifteen metres or so, either side by turns.
    fn street_lanterns(&mut self) {
        let mut k = 0;
        let mut lit: Vec<Vec2> = self.p.pieces.iter().filter(|p| p.path.ends_with("post_lantern.gltf")).map(|p| p.pos).collect();
        for (a, b) in self.p.streets.clone() {
            let len = a.distance(b);
            if len < 5.0 {
                continue;
            }
            let dir = (b - a) / len;
            let side = dir.perp();
            let ts: Vec<f32> = if len < 18.0 { vec![len * 0.5] } else { (0..).map(|i| 8.0 + i as f32 * 15.0).take_while(|t| *t < len - 6.0).collect() };
            for t in ts {
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                k += 1;
                let p = a + dir * t + side * (STREET_HALF + 0.9) * s;
                let lp = self.p.local(p);
                if !self.free(p, 0.6)
                    || !self.off_streets(p, 0.5)
                    || lit.iter().any(|q| q.distance(p) < 8.0)
                    || self.p.squares.iter().any(|q| q.outside(lp) < 2.0)
                    || (self.p.lift(p) - self.p.lift(a + dir * t)).abs() > 0.5
                {
                    continue;
                }
                self.lantern(p, -side * s);
                lit.push(p);
            }
        }
    }
}

/// The streets as a way to walk: the points where they meet, cross or end, and the pieces of street between them.
fn graph(streets: &[(Vec2, Vec2)]) -> (Vec<Vec2>, Vec<(usize, usize)>) {
    let n = streets.len();
    let mut cuts: Vec<Vec<f32>> = vec![vec![0.0, 1.0]; n];
    let along = |p: Vec2, a: Vec2, b: Vec2| -> f32 {
        let ab = b - a;
        ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0)
    };
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let ((a, b), (c, d)) = (streets[i], streets[j]);
            let (r, s) = (b - a, d - c);
            let den = r.perp_dot(s);
            if den.abs() > 1e-6 {
                let (t, u) = ((c - a).perp_dot(s) / den, (c - a).perp_dot(r) / den);
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    cuts[i].push(t);
                }
            }
            // (where the other one runs into this one)
            for e in [c, d] {
                let t = along(e, a, b);
                if (a + r * t).distance(e) < 1.0 {
                    cuts[i].push(t);
                }
            }
        }
    }
    let mut nodes: Vec<Vec2> = Vec::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (i, (a, b)) in streets.iter().enumerate() {
        let mut ts = cuts[i].clone();
        ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let ids: Vec<usize> = ts
            .iter()
            .map(|t| {
                let p = *a + (*b - *a) * *t;
                match nodes.iter().position(|q| q.distance(p) < 1.2) {
                    Some(k) => k,
                    None => {
                        nodes.push(p);
                        nodes.len() - 1
                    }
                }
            })
            .collect();
        for w in ids.windows(2) {
            if w[0] != w[1] && !edges.contains(&(w[0], w[1])) && !edges.contains(&(w[1], w[0])) {
                edges.push((w[0], w[1]));
            }
        }
    }
    (nodes, edges)
}

fn make(def: &TownDef) -> TownPlan {
    let mut lay = Lay::new(def);
    match def.layout {
        Layout::Crossroads => lay.crossroads(),
        Layout::Ring => lay.ring(),
        Layout::Citadel => lay.citadel(),
        Layout::Terraces => lay.terraces(),
        Layout::Harbour => lay.harbour(),
        Layout::Anger => lay.anger(),
        Layout::Street => lay.street_village(),
        Layout::Hillfort => lay.hillfort(),
        Layout::Clearings => lay.clearings(),
        Layout::Bazaar => lay.bazaar(),
    }
    lay.finish()
}

pub fn plans() -> &'static [TownPlan] {
    static P: std::sync::OnceLock<Vec<TownPlan>> = std::sync::OnceLock::new();
    P.get_or_init(|| TOWNS.iter().map(make).collect())
}

pub fn plan_of(hub: HubId) -> Option<&'static TownPlan> {
    plans().iter().find(|p| p.hub == hub)
}

/// The roads of the land, led to the towns' gates: a road's points inside a town (and just round it) give way to the
/// gate nearest to where the road goes on, so that every road comes in through a gate and the town's own streets take
/// over inside.
pub fn roads() -> &'static [Vec<Vec2>] {
    static R: std::sync::OnceLock<Vec<Vec<Vec2>>> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        let near_town = |p: Vec2| plans().iter().find(|t| t.outside(p) < 10.0);
        ROADS
            .iter()
            .map(|road| {
                let mut out: Vec<Vec2> = Vec::new();
                for (i, p) in road.iter().enumerate() {
                    let Some(t) = near_town(*p) else {
                        out.push(*p);
                        continue;
                    };
                    // (the way it comes from or goes on to, outside)
                    let other = if i == 0 { road.get(1) } else { road.get(i - 1) }.copied().unwrap_or(*p);
                    let other = if near_town(other).is_some() { road.get(i + 1).copied().unwrap_or(other) } else { other };
                    let Some(g) = t.gates.iter().min_by(|a, b| a.pos.distance(other).partial_cmp(&b.pos.distance(other)).unwrap()) else {
                        out.push(*p);
                        continue;
                    };
                    let (gin, gout) = (g.pos - g.out * 2.0, g.pos + g.out * 6.0);
                    // (in from outside: to the gate's mouth, then through it; out again the other way)
                    if i == 0 {
                        out.extend([gin, gout]);
                    } else {
                        out.extend([gout, gin]);
                    }
                }
                out.dedup_by(|a, b| a.distance(*b) < 0.5);
                out
            })
            .collect()
    })
}

/// The nearest town street (for painting them as roads).
pub fn street_distance(p: Vec2) -> f32 {
    let mut best = f32::MAX;
    for plan in plans() {
        if plan.outside(p) > 40.0 {
            continue;
        }
        for (a, b) in &plan.streets {
            best = best.min(seg_dist(p, *a, *b));
        }
        // (the squares are trodden all over)
        let l = plan.local(p);
        if plan.squares.iter().any(|s| s.depth(l) >= 0.0) {
            best = 0.0;
        }
    }
    best
}

/// How much the land is levelled for a town here (1 on its ground, falling off outside it; quickly on a shore), and to
/// what height (its ground, raised or sunk where the plan says).
pub fn levelling(p: Vec2) -> Option<(f32, f32)> {
    for plan in plans() {
        let d = plan.outside(p);
        if d >= 26.0 {
            continue;
        }
        let fall = match plan.shore {
            Some(s) => lerp(26.0, 5.0, smoothstep(s - 16.0, s, plan.local(p).y)),
            None => 26.0,
        };
        if d < fall {
            let t = 1.0 - d / fall;
            return Some((t * t * (3.0 - 2.0 * t), plan.height_at(p)));
        }
    }
    None
}

/// A building of this radius here would stand on someone: a person's own place out in the open (a farmer by their
/// field), a spot a quest sends the hero to, or the graveyard where the fallen get up again.
fn kept_clear(pos: Vec2, r: f32) -> bool {
    crate::data::npcs::NPCS.iter().any(|d| d.pos.distance(pos) < r + 2.5)
        || crate::data::quests::QUESTS.iter().flat_map(|q| q.objs.iter()).any(|o| matches!(o, crate::data::quests::Obj::Use { .. }) && o.place().is_some_and(|(p, _)| p.distance(pos) < r + 2.5))
        || HUBS.iter().any(|h| h.graveyard.distance(pos) < r + 2.5)
}

/// Where a townsperson with a place of their own stands: the door they work at, or a place on the square.
pub fn npc_spot(id: Npc) -> Option<(Vec2, f32)> {
    let (hub, role, n) = npc_place(id)?;
    let plan = plan_of(hub)?;
    let at = match role {
        Role::Plaza => plan.plaza_spot(n),
        Role::Gate => plan.gate_spot(n),
        // (a stall on the square, or the market building if there is one)
        Role::Market => plan.door(Role::Market, n).unwrap_or(plan.plaza_spot(6)),
        r => plan.door(r, n).or_else(|| Some(plan.plaza_spot(n + 3)))?,
    };
    // (they look toward the square)
    let face = plan.centre - at;
    Some((at, face.x.atan2(face.y)))
}

/// Who has a place of their own in which town: the house they work at, a place on the square or at a gate.
fn npc_place(id: Npc) -> Option<(HubId, Role, usize)> {
    use HubId::*;
    use Npc::*;
    Some(match id {
        Roderick => (Herdmoor, Role::Gate, 1),
        Helga => (Herdmoor, Role::Market, 0),
        Brunhild => (Herdmoor, Role::Smithy, 0),
        Wenzel => (Herdmoor, Role::Tavern, 0),
        JorinHerdmoor => (Herdmoor, Role::Barracks, 0),
        Odila => (Herdmoor, Role::Plaza, 2),
        Sylva => (Dornwacht, Role::Plaza, 1),
        Kael => (Dornwacht, Role::Gate, 0),
        Moosbart => (Dornwacht, Role::Plaza, 5),
        Edda => (Dornwacht, Role::Archery, 0),
        Ulf => (Dornwacht, Role::Plaza, 3),
        JorinDornwacht => (Dornwacht, Role::Lumbermill, 0),
        Brakk => (Glutfeste, Role::Castle, 0),
        Kara => (Glutfeste, Role::Smithy, 0),
        Pip => (Glutfeste, Role::Market, 0),
        Dorrin => (Glutfeste, Role::Tavern, 0),
        JorinGlutfeste => (Glutfeste, Role::Gate, 0),
        Hrodgar => (Reifwacht, Role::Plaza, 1),
        Runa => (Reifwacht, Role::Church, 0),
        Skadi => (Reifwacht, Role::Smithy, 0),
        Sigrun => (Reifwacht, Role::Tavern, 0),
        JorinReifwacht => (Reifwacht, Role::Gate, 0),
        Brina => (Sturmhafen, Role::Plaza, 1),
        Merle => (Sturmhafen, Role::Market, 0),
        Gunnar => (Sturmhafen, Role::Smithy, 0),
        JorinSturmhafen => (Sturmhafen, Role::Gate, 0),
        Orm => (Sturmhafen, Role::Tavern, 0),
        Sela => (Nebelfurt, Role::Gate, 0),
        Anselm => (Nebelfurt, Role::Church, 0),
        Mora => (Nebelfurt, Role::Market, 0),
        Tarek => (Nebelfurt, Role::Smithy, 0),
        JorinNebelfurt => (Nebelfurt, Role::Plaza, 4),
        Yrsa => (Bernsteinwacht, Role::Plaza, 1),
        Bram => (Bernsteinwacht, Role::Gate, 1),
        Talla => (Bernsteinwacht, Role::Tavern, 0),
        Ortwin => (Bernsteinwacht, Role::Smithy, 0),
        Jasper => (Bernsteinwacht, Role::Gate, 0),
        Vaska => (Drachenhort, Role::Castle, 0),
        Sirion => (Drachenhort, Role::Plaza, 2),
        Bolgar => (Drachenhort, Role::Tavern, 0),
        Darvo => (Drachenhort, Role::Smithy, 0),
        Elin => (Drachenhort, Role::Gate, 0),
        Nayla => (Smaragdhain, Role::Church, 0),
        Saja => (Smaragdhain, Role::Market, 0),
        Pemm => (Smaragdhain, Role::Tavern, 0),
        Holt => (Smaragdhain, Role::Smithy, 0),
        Ari => (Smaragdhain, Role::Gate, 0),
        Zahra => (Sandmark, Role::Plaza, 1),
        Imrik => (Sandmark, Role::Market, 0),
        Dalia => (Sandmark, Role::Tavern, 0),
        Kasim => (Sandmark, Role::Smithy, 0),
        Rasul => (Sandmark, Role::Gate, 0),
        Solveig => (Windhorst, Role::Plaza, 0),
        Ansgar => (Windhorst, Role::Tower, 0),
        Fenja => (Windhorst, Role::Tavern, 0),
        Ragnar => (Windhorst, Role::Smithy, 0),
        Tjark => (Windhorst, Role::Gate, 0),
        Okoro => (Farnwacht, Role::Plaza, 0),
        Lenya => (Farnwacht, Role::Tent, 0),
        Bruno => (Farnwacht, Role::Market, 0),
        Hilde => (Farnwacht, Role::Smithy, 0),
        Kaspar => (Farnwacht, Role::Gate, 0),
        Morwen => (Myzelheim, Role::Church, 0),
        Isel => (Myzelheim, Role::Plaza, 1),
        Gorm => (Myzelheim, Role::Tavern, 0),
        Varn => (Myzelheim, Role::Smithy, 0),
        Lupo => (Myzelheim, Role::Gate, 0),
        Seraphine => (Prismenhall, Role::Plaza, 0),
        Elias => (Prismenhall, Role::Tower, 0),
        Rosalind => (Prismenhall, Role::Tavern, 0),
        Dorian => (Prismenhall, Role::Smithy, 0),
        Mila => (Prismenhall, Role::Gate, 0),
        Aurelia => (Sternenanker, Role::Tower, 0),
        Quill => (Sternenanker, Role::Church, 0),
        Orion => (Sternenanker, Role::Market, 0),
        Castor => (Sternenanker, Role::Tent, 0),
        Vela => (Sternenanker, Role::Gate, 0),
        Maris => (Perlwacht, Role::Plaza, 0),
        Tjalf => (Perlwacht, Role::Gate, 1),
        Perla => (Perlwacht, Role::Tavern, 0),
        Bosco => (Perlwacht, Role::Smithy, 0),
        Kjell => (Perlwacht, Role::Gate, 0),
        Hagen => (Gebeinwacht, Role::Plaza, 0),
        Thyra => (Gebeinwacht, Role::Tower, 0),
        Grimwald => (Gebeinwacht, Role::Tavern, 0),
        Brunna => (Gebeinwacht, Role::Smithy, 0),
        Oskar => (Gebeinwacht, Role::Gate, 0),
        Elowen => (Letztlicht, Role::Church, 0),
        Corvin => (Letztlicht, Role::Plaza, 1),
        Liora => (Letztlicht, Role::Tavern, 0),
        Taren => (Letztlicht, Role::Smithy, 0),
        Selma => (Letztlicht, Role::Gate, 0),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every town has its streets, its houses on plots that do not overlap, off the streets and on its ground, and
    /// its ways in.
    #[test]
    fn towns_are_laid_out() {
        for plan in plans() {
            assert!(plan.buildings.len() >= 8, "{:?}: only {} buildings", plan.hub, plan.buildings.len());
            assert!(plan.gates.len() >= 2, "{:?}: {} gates", plan.hub, plan.gates.len());
            for (i, a) in plan.buildings.iter().enumerate() {
                for b in &plan.buildings[i + 1..] {
                    assert!(a.pos.distance(b.pos) >= a.radius + b.radius, "{:?}: {:?} and {:?} overlap", plan.hub, a.role, b.role);
                }
                // (on the town's ground, and off the streets)
                assert!(plan.outside(a.pos) < 0.01, "{:?}: {:?} outside", plan.hub, a.role);
                for (s0, s1) in &plan.streets {
                    assert!(seg_dist(a.pos, *s0, *s1) > a.radius + STREET_HALF - 0.5, "{:?}: {:?} on a street", plan.hub, a.role);
                }
            }
        }
    }

    /// Every road of the land comes in through a gate that looks the way the road comes from.
    #[test]
    fn roads_meet_gates() {
        let mut bad = Vec::new();
        for (ri, road) in ROADS.iter().enumerate() {
            let led = &roads()[ri];
            for (i, p) in road.iter().enumerate() {
                let Some(t) = plans().iter().find(|t| t.outside(*p) < 10.0) else { continue };
                // (the road's nearest point beyond the town, either way)
                let beyond = road[..i].iter().rev().chain(road[i + 1..].iter()).find(|q| t.outside(**q) >= 10.0);
                let Some(g) = t.gates.iter().find(|g| led.iter().any(|q| q.distance(g.pos + g.out * 6.0) < 0.6)) else {
                    bad.push(format!("road {ri} into {:?}: no gate", t.hub));
                    continue;
                };
                if let Some(q) = beyond {
                    if (*q - g.pos).normalize().dot(g.out) < 0.2 {
                        bad.push(format!("road {ri} into {:?}: the gate at {:?} looks away from it", t.hub, g.pos));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Everyone with a place in a town stands there in the open: on its ground, on dry land, clear of walls, towers,
    /// wells and fires; and the house they work at is there.
    #[test]
    fn people_stand_in_the_open() {
        let mut bad = Vec::new();
        for d in crate::data::npcs::NPCS {
            let Some((hub, role, _)) = npc_place(d.id) else { continue };
            let plan = plan_of(hub).unwrap();
            let (at, _) = npc_spot(d.id).unwrap();
            if !matches!(role, Role::Plaza | Role::Gate | Role::Market) && !plan.buildings.iter().any(|b| b.role == role) {
                bad.push(format!("{}: no {:?} in {:?}", d.name, role, hub));
            }
            if plan.outside(at) > 0.01 {
                bad.push(format!("{} outside {:?}", d.name, hub));
            }
            if plan.height_at(at) < 0.3 || plan.shore.is_some_and(|s| plan.local(at).y > s - 1.0) {
                bad.push(format!("{} in the water in {:?}", d.name, hub));
            }
            for pc in &plan.pieces {
                if pc.col > 0.0 && pc.pos.distance(at) < pc.col + 0.5 {
                    bad.push(format!("{} in {:?} against {} ({:.1} m)", d.name, hub, pc.path, pc.pos.distance(at)));
                }
                if let Some((dir, h, _)) = pc.line {
                    if seg_dist(at, pc.pos - dir * h, pc.pos + dir * h) < 1.5 {
                        bad.push(format!("{} in {:?} in a wall", d.name, hub));
                    }
                }
            }
            if plan.fire().distance(at) < 1.8 {
                bad.push(format!("{} in {:?} in the fire", d.name, hub));
            }
        }
        // (and where the fallen get up again)
        for h in HUBS.iter() {
            let plan = plan_of(h.id).unwrap();
            if plan.buildings.iter().any(|b| b.pos.distance(h.graveyard) < b.radius + 1.0) {
                bad.push(format!("the graveyard of {} is in a house", h.name));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The streets of each town hang together: from any of them every other can be walked to.
    #[test]
    fn streets_hang_together() {
        for plan in plans() {
            let n = plan.nodes.len();
            let mut seen = vec![false; n];
            let mut todo = vec![0];
            while let Some(k) = todo.pop() {
                if seen[k] {
                    continue;
                }
                seen[k] = true;
                for (a, b) in &plan.edges {
                    if *a == k {
                        todo.push(*b);
                    } else if *b == k {
                        todo.push(*a);
                    }
                }
            }
            let cut: Vec<Vec2> = (0..n).filter(|k| !seen[*k]).map(|k| plan.nodes[k]).collect();
            assert!(cut.is_empty(), "{:?}: streets cut off at {:?}", plan.hub, cut);
        }
    }

    /// No town grows much beyond what the phone raises a few frames' worth at a time.
    #[test]
    fn towns_stay_light() {
        for plan in plans() {
            let n = plan.buildings.len() + plan.pieces.iter().filter(|p| !p.path.is_empty()).count();
            assert!(n <= 240, "{:?}: {} things to raise", plan.hub, n);
        }
    }
}

#[cfg(test)]
mod npc_tests {
    use super::*;

    /// Nobody stands inside a house: every person's place, and every place a quest sends the hero to, is clear of
    /// the buildings.
    #[test]
    fn people_and_quest_spots_are_not_in_houses() {
        let mut bad = Vec::new();
        for plan in plans() {
            for b in &plan.buildings {
                if matches!(b.role, Role::Yard | Role::Plaza) {
                    continue;
                }
                for d in crate::data::npcs::NPCS {
                    let p = crate::data::npcs::pos(d.id);
                    if p.distance(b.pos) < b.radius + 0.6 {
                        bad.push(format!("{} in {:?} {} at {:?} (r {:.1}, {:.1} m)", d.name, plan.hub, b.path, b.pos, b.radius, p.distance(b.pos)));
                    }
                }
                for q in crate::data::quests::QUESTS.iter() {
                    for o in q.objs {
                        if let (Some((p, _)), crate::data::quests::Obj::Use { .. }) = (o.place(), o) {
                            if p.distance(b.pos) < b.radius + 0.6 {
                                bad.push(format!("quest {} spot in {:?} {} at {:?}", q.name, plan.hub, b.path, b.pos));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Whoever stands in a town, and every spot in a town a quest sends the hero to, is on dry ground: not in a
    /// pool, not past the quay, not in a wall or a stall.
    #[test]
    fn people_and_quest_spots_are_on_dry_ground() {
        let mut spots: Vec<(String, Vec2)> = crate::data::npcs::NPCS.iter().map(|d| (d.name.to_string(), crate::data::npcs::pos(d.id))).collect();
        for q in crate::data::quests::QUESTS.iter() {
            for o in q.objs {
                if let (Some((p, _)), crate::data::quests::Obj::Use { .. }) = (o.place(), o) {
                    spots.push((format!("quest {}", q.name), p));
                }
            }
        }
        let mut bad = Vec::new();
        for plan in plans() {
            for (who, at) in &spots {
                if plan.outside(*at) > 0.0 {
                    continue;
                }
                if plan.pools.iter().any(|(c, r)| c.distance(*at) < r + 0.8) || plan.height_at(*at) < 0.3 || plan.shore.is_some_and(|s| plan.local(*at).y > s - 1.0) {
                    bad.push(format!("{who} in the water in {:?}", plan.hub));
                }
                for pc in &plan.pieces {
                    if pc.col > 0.0 && pc.pos.distance(*at) < pc.col + 0.3 {
                        bad.push(format!("{who} in {:?} against {} ({:.1} m)", plan.hub, pc.path, pc.pos.distance(*at)));
                    }
                    if let Some((dir, h, _)) = pc.line {
                        if seg_dist(*at, pc.pos - dir * h, pc.pos + dir * h) < 1.2 {
                            bad.push(format!("{who} in {:?} in a wall", plan.hub));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}

#[cfg(test)]
mod count_tests {
    #[test]
    fn print_counts() {
        for p in super::plans() {
            let shown = p.pieces.iter().filter(|x| !x.path.is_empty()).count();
            println!("{:?}: {} buildings, {} pieces ({} shown), {} gates, {} trees, {} streets", p.hub, p.buildings.len(), p.pieces.len(), shown, p.gates.len(), p.trees.len(), p.streets.len());
        }
    }
}

#[cfg(test)]
mod axis_search {
    use super::*;
    #[test]
    #[ignore]
    fn search_axes() {
        for def in TOWNS.iter().filter(|d| matches!(d.hub, HubId::Perlwacht | HubId::Gebeinwacht | HubId::Letztlicht)) {
            let layout = def.layout;
            let mut good = Vec::new();
            for hs in [1.0f32, 1.1, 1.2] {
                for k in 0..126 {
                    let axis = -PI + k as f32 * 0.05;
                    let d = TownDef { hub: def.hub, layout, axis, centre: def.centre, half: def.half * hs, palette: def.palette, must: def.must, fill: def.fill, seed: def.seed };
                    let t = make(&d);
                    if t.buildings.len() < 8 || t.gates.len() < 2 {
                        continue;
                    }
                    let mut ok = true;
                    for road in ROADS.iter() {
                        for (i, p) in road.iter().enumerate() {
                            if t.outside(*p) >= 10.0 {
                                continue;
                            }
                            let other = if i == 0 { road.get(1) } else { road.get(i - 1) }.copied().unwrap_or(*p);
                            let other = if t.outside(other) < 10.0 { road.get(i + 1).copied().unwrap_or(other) } else { other };
                            let g = t.gates.iter().min_by(|a, b| a.pos.distance(other).partial_cmp(&b.pos.distance(other)).unwrap()).unwrap();
                            let beyond = road[..i].iter().rev().chain(road[i + 1..].iter()).find(|q| t.outside(**q) >= 10.0);
                            if let Some(q) = beyond {
                                if (*q - g.pos).normalize().dot(g.out) < 0.35 {
                                    ok = false;
                                }
                            }
                        }
                    }
                    if ok {
                        good.push((hs, (axis * 100.0).round() / 100.0, t.buildings.len()));
                    }
                }
            }
            println!("{:?} {:?}: {:?}", def.hub, layout, good);
        }
    }
}
#[cfg(test)]
mod role_dump {
    #[test]
    #[ignore]
    fn roles() {
        for p in super::plans() {
            println!("{:?}: {:?}", p.hub, p.buildings.iter().map(|b| b.role).collect::<Vec<_>>());
        }
    }
}
