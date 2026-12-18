//! Static world layout: zones, hubs, roads, landmarks. Everything else (terrain, props,
//! spawns, minimap) derives from these numbers.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// (twice the land of old: the island and its two lobes east and west, and the two new lands north and south)
pub const WORLD_HALF: f32 = 1088.0;
/// The old island's radius (the four first zones and the lake); the coast and the moor are lobes beyond it.
pub const CORE_HALF: f32 = 512.0;
/// The two lobes of land east and west of the old island: centre x (±), half width, half depth.
pub const LOBE: (f32, f32, f32) = (575.0, 176.0, 352.0);
/// The two new lands north and south of the old island: centre z (±), half width, half depth.
pub const NEW_LAND: (f32, f32, f32) = (845.0, 560.0, 205.0);
/// Sturmhafen's harbour bay, open to the sea: centre, radius.
pub const HARBOUR: (Vec2, f32) = (Vec2::new(-748.0, 40.0), 62.0);
pub const WATER_Y: f32 = 0.0;

/// The crypt dungeon lives far east of the island on its own floor.
pub const CRYPT_ORIGIN: Vec3 = Vec3::new(2000.0, 0.0, 0.0);
pub const CRYPT_HALF: Vec2 = Vec2::new(60.0, 120.0);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ZoneId {
    Meadow,
    Forest,
    Ashen,
    Frost,
    Lake,
    Crypt,
    Coast,
    Moor,
    // the new lands: the north (steppe, dragon ridge) and the south (jungle, glass desert)
    Steppe,
    Jungle,
    Desert,
    Dragon,
    // the Splitterlande (levels 40–50): four lands across the sea in the corners of the world, and the astral expanse
    // east beyond the moor, where the world has broken into islands hanging over the starry void
    Sky,
    Primal,
    Spore,
    Crystal,
    Astral,
    // the Dämmermark (levels 50–60): the land west beyond the storm coast that rose from the sea when the void lord
    // fell: the drowned kingdom's tide flats in the middle, the giants' graves north, the twilight realm south
    Tide,
    Titan,
    Dusk,
}

impl ZoneId {
    pub fn name(self) -> &'static str {
        match self {
            ZoneId::Meadow => "Glimmtal",
            ZoneId::Forest => "Rußwald",
            ZoneId::Ashen => "Schlackenöde",
            ZoneId::Frost => "Eiszacken",
            ZoneId::Lake => "Schwelsee",
            ZoneId::Crypt => "Die Rußgruft",
            ZoneId::Coast => "Brandküste",
            ZoneId::Moor => "Rauchmoor",
            ZoneId::Steppe => "Funkensteppe",
            ZoneId::Jungle => "Dampfwildnis",
            ZoneId::Desert => "Sengwüste",
            ZoneId::Dragon => "Lindwurmgrat",
            ZoneId::Sky => "Himmelsriss",
            ZoneId::Primal => "Urglutkessel",
            ZoneId::Spore => "Pilzschlund",
            ZoneId::Crystal => "Glashain",
            ZoneId::Astral => "Sternenöde",
            ZoneId::Tide => "Flutgrund",
            ZoneId::Titan => "Riesengrab",
            ZoneId::Dusk => "Zwielichtreich",
        }
    }
    pub fn levels(self) -> &'static str {
        match self {
            ZoneId::Meadow => "Akt I · Stufe 1–6",
            ZoneId::Forest => "Akt I · Stufe 6–11",
            ZoneId::Ashen => "Akt II · Stufe 15–20",
            ZoneId::Frost => "Akt II · Stufe 20–25",
            ZoneId::Lake => "Akt II · Stufe 30",
            ZoneId::Crypt => "Akt I · Dungeon · Stufe 9–11",
            ZoneId::Coast => "Akt I · Stufe 11–15",
            ZoneId::Moor => "Akt II · Stufe 25–29",
            ZoneId::Steppe => "Akt III · Stufe 30–33",
            ZoneId::Jungle => "Akt III · Stufe 32–35",
            ZoneId::Desert => "Akt III · Stufe 34–37",
            ZoneId::Dragon => "Akt III · Stufe 37–40",
            ZoneId::Sky => "Akt IV · Stufe 40–42",
            ZoneId::Primal => "Akt IV · Stufe 42–44",
            ZoneId::Spore => "Akt IV · Stufe 44–46",
            ZoneId::Crystal => "Akt IV · Stufe 46–48",
            ZoneId::Astral => "Akt IV · Stufe 48–50",
            ZoneId::Tide => "Akt V · Stufe 50–53",
            ZoneId::Titan => "Akt V · Stufe 53–56",
            ZoneId::Dusk => "Akt V · Stufe 56–60",
        }
    }
    /// The act of the campaign a land belongs to: its number and title.
    pub fn act(self) -> (u32, &'static str) {
        match self {
            ZoneId::Meadow | ZoneId::Forest | ZoneId::Crypt | ZoneId::Coast => (1, "Glimmende Asche"),
            ZoneId::Ashen | ZoneId::Frost | ZoneId::Moor | ZoneId::Lake => (2, "Die Schlackenlande"),
            ZoneId::Steppe | ZoneId::Jungle | ZoneId::Desert | ZoneId::Dragon => (3, "Funkenflug"),
            ZoneId::Sky | ZoneId::Primal | ZoneId::Spore | ZoneId::Crystal | ZoneId::Astral => (4, "Die Splitterlande"),
            ZoneId::Tide | ZoneId::Titan | ZoneId::Dusk => (5, "Zwielicht"),
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    /// One of the five lands of the Splitterlande (the expansion beyond level 40).
    pub fn shattered(self) -> bool {
        matches!(self, ZoneId::Sky | ZoneId::Primal | ZoneId::Spore | ZoneId::Crystal | ZoneId::Astral)
    }
    /// One of the three lands of the Dämmermark (the expansion beyond level 50).
    pub fn dusk_mark(self) -> bool {
        matches!(self, ZoneId::Tide | ZoneId::Titan | ZoneId::Dusk)
    }
    /// The level a hero should be to go there (the low end of its range).
    pub fn min_level(self) -> u32 {
        match self {
            ZoneId::Meadow => 1,
            ZoneId::Forest => 6,
            ZoneId::Crypt => 9,
            ZoneId::Coast => 11,
            ZoneId::Ashen => 15,
            ZoneId::Frost => 20,
            ZoneId::Moor => 25,
            ZoneId::Lake | ZoneId::Steppe => 30,
            ZoneId::Jungle => 32,
            ZoneId::Desert => 34,
            ZoneId::Dragon => 37,
            ZoneId::Sky => 40,
            ZoneId::Primal => 42,
            ZoneId::Spore => 44,
            ZoneId::Crystal => 46,
            ZoneId::Astral => 48,
            ZoneId::Tide => 50,
            ZoneId::Titan => 53,
            ZoneId::Dusk => 56,
        }
    }
}

/// The four lands of the Splitterlande in the corners of the world, across the sea: centre (x, z), half size.
/// Each is joined by a neck of land to the new land beside it (the dragon ridge, the desert, the jungle, the steppe).
pub const CORNER: (f32, f32, f32, f32) = (835.0, 752.0, 228.0, 300.0);
/// The necks that join the corner lands to the new lands: from, to, half width.
pub const CORNER_NECKS: [(Vec2, Vec2, f32); 4] = [
    (Vec2::new(470.0, -828.0), Vec2::new(700.0, -790.0), 46.0),
    (Vec2::new(470.0, 828.0), Vec2::new(700.0, 790.0), 46.0),
    (Vec2::new(-470.0, 828.0), Vec2::new(-700.0, 790.0), 46.0),
    (Vec2::new(-470.0, -828.0), Vec2::new(-700.0, -790.0), 46.0),
];
/// The astral expanse: the strip of the world east beyond the moor (x from, x to, half depth). It is no land but
/// the void, with islands hanging in it joined by paths of light-stone (see [`ASTRAL_ISLES`]).
pub const ASTRAL_STRIP: (f32, f32, f32) = (780.0, 1080.0, 400.0);
/// The islands of the astral expanse: centre, radius, how high their land lies.
pub const ASTRAL_ISLES: &[(Vec2, f32, f32)] = &[
    (Vec2::new(905.0, 20.0), 58.0, 6.0),   // Sternenanker
    (Vec2::new(868.0, -170.0), 40.0, 8.0),  // Nebelwirbel
    (Vec2::new(1000.0, -120.0), 38.0, 10.0), // Leere Kanzel
    (Vec2::new(880.0, -330.0), 42.0, 9.0),  // Sternensturz
    (Vec2::new(995.0, -290.0), 46.0, 12.0), // Thron des Leerenfürsten
    (Vec2::new(850.0, 200.0), 42.0, 7.0),   // Zeitenbruch
    (Vec2::new(992.0, 165.0), 44.0, 9.0),   // Spiegelgarten
    (Vec2::new(915.0, 330.0), 46.0, 11.0),  // Seelenbrunnen
    (Vec2::new(1018.0, 30.0), 30.0, 8.0),   // Kometenklippe
];
/// The paths of light-stone between the astral islands (and the one from the moor, and those on to the corner
/// lands north and south): from, to.
pub const ASTRAL_PATHS: &[(Vec2, Vec2)] = &[
    (Vec2::new(700.0, -14.0), Vec2::new(905.0, 20.0)),
    (Vec2::new(905.0, 20.0), Vec2::new(868.0, -170.0)),
    (Vec2::new(905.0, 20.0), Vec2::new(1018.0, 30.0)),
    (Vec2::new(1018.0, 30.0), Vec2::new(1000.0, -120.0)),
    (Vec2::new(868.0, -170.0), Vec2::new(1000.0, -120.0)),
    (Vec2::new(868.0, -170.0), Vec2::new(880.0, -330.0)),
    (Vec2::new(880.0, -330.0), Vec2::new(995.0, -290.0)),
    (Vec2::new(905.0, 20.0), Vec2::new(850.0, 200.0)),
    (Vec2::new(850.0, 200.0), Vec2::new(992.0, 165.0)),
    (Vec2::new(850.0, 200.0), Vec2::new(915.0, 330.0)),
    (Vec2::new(880.0, -330.0), Vec2::new(860.0, -500.0)),
    (Vec2::new(915.0, 330.0), Vec2::new(880.0, 500.0)),
];
/// Half the width of the paths of light-stone.
pub const ASTRAL_PATH_HALF: f32 = 4.2;

/// The Dämmermark: the long land west beyond the storm coast, across a strait: centre x, half width, half depth.
pub const WEST_LAND: (f32, f32, f32) = (-925.0, 138.0, 425.0);
/// The necks that join it: the causeway from the storm coast, and those north to the Kristallhain and south to the
/// Sporenschlund: from, to, half width.
pub const WEST_NECKS: [(Vec2, Vec2, f32); 3] = [
    (Vec2::new(-700.0, -150.0), Vec2::new(-830.0, -140.0), 34.0),
    (Vec2::new(-895.0, -370.0), Vec2::new(-860.0, -520.0), 40.0),
    (Vec2::new(-895.0, 370.0), Vec2::new(-860.0, 520.0), 40.0),
];
/// The Gezeitengrund's lagoon (the drowned city lies half in it): centre, radius.
pub const TIDE_LAGOON: (Vec2, f32) = (Vec2::new(-985.0, 50.0), 48.0);
/// The giants' ribs in the Titanengrab: where each great skeleton lies (its spine from, to).
pub const TITAN_BONES: [(Vec2, Vec2); 3] = [
    (Vec2::new(-990.0, -300.0), Vec2::new(-930.0, -360.0)),
    (Vec2::new(-860.0, -230.0), Vec2::new(-840.0, -330.0)),
    (Vec2::new(-1020.0, -190.0), Vec2::new(-960.0, -170.0)),
];
/// The Dämmerreich's moon lake: centre, radius.
pub const MOON_LAKE: (Vec2, f32) = (Vec2::new(-965.0, 370.0), 30.0);

pub struct ZoneCenter {
    pub zone: ZoneId,
    pub center: Vec2,
    /// which of the four kinds of land it is painted as (meadow, forest, ashen, frost)
    pub biome: usize,
    /// how high its land lies, and how hilly
    pub base: f32,
    pub hills: f32,
}

pub const ZONE_CENTERS: [ZoneCenter; 18] = [
    ZoneCenter { zone: ZoneId::Meadow, center: Vec2::new(-260.0, 240.0), biome: 0, base: 4.0, hills: 5.0 },
    ZoneCenter { zone: ZoneId::Forest, center: Vec2::new(-240.0, -230.0), biome: 1, base: 6.0, hills: 7.5 },
    ZoneCenter { zone: ZoneId::Ashen, center: Vec2::new(250.0, 230.0), biome: 2, base: 5.0, hills: 6.0 },
    ZoneCenter { zone: ZoneId::Frost, center: Vec2::new(240.0, -240.0), biome: 3, base: 13.0, hills: 9.0 },
    ZoneCenter { zone: ZoneId::Coast, center: Vec2::new(-585.0, 0.0), biome: 0, base: 4.5, hills: 5.0 },
    ZoneCenter { zone: ZoneId::Moor, center: Vec2::new(585.0, 0.0), biome: 1, base: 1.8, hills: 1.8 },
    ZoneCenter { zone: ZoneId::Steppe, center: Vec2::new(-280.0, -860.0), biome: 0, base: 5.0, hills: 4.0 },
    ZoneCenter { zone: ZoneId::Dragon, center: Vec2::new(290.0, -870.0), biome: 2, base: 8.0, hills: 9.0 },
    ZoneCenter { zone: ZoneId::Jungle, center: Vec2::new(-280.0, 860.0), biome: 1, base: 3.0, hills: 5.5 },
    ZoneCenter { zone: ZoneId::Desert, center: Vec2::new(290.0, 860.0), biome: 0, base: 4.0, hills: 5.0 },
    // the Splitterlande
    ZoneCenter { zone: ZoneId::Sky, center: Vec2::new(850.0, -770.0), biome: 0, base: 9.0, hills: 6.0 },
    ZoneCenter { zone: ZoneId::Primal, center: Vec2::new(850.0, 770.0), biome: 1, base: 4.0, hills: 6.0 },
    ZoneCenter { zone: ZoneId::Spore, center: Vec2::new(-850.0, 770.0), biome: 1, base: 3.0, hills: 5.0 },
    ZoneCenter { zone: ZoneId::Crystal, center: Vec2::new(-850.0, -770.0), biome: 0, base: 6.0, hills: 6.5 },
    ZoneCenter { zone: ZoneId::Astral, center: Vec2::new(935.0, 0.0), biome: 0, base: 7.0, hills: 3.0 },
    // the Dämmermark
    ZoneCenter { zone: ZoneId::Tide, center: Vec2::new(-930.0, 0.0), biome: 0, base: 3.0, hills: 3.5 },
    ZoneCenter { zone: ZoneId::Titan, center: Vec2::new(-930.0, -265.0), biome: 0, base: 9.0, hills: 6.0 },
    ZoneCenter { zone: ZoneId::Dusk, center: Vec2::new(-930.0, 265.0), biome: 1, base: 4.5, hills: 5.0 },
];

/// How far a zone's reach falls short of the others' (added to the distance to its centre): the lands of the
/// Dämmermark keep to their own shore and leave the storm coast and the corner lands theirs.
pub fn zone_reach(z: ZoneId) -> f32 {
    if z.dusk_mark() { 70.0 } else { 0.0 }
}

/// The region (index into [`ZONE_CENTERS`]) of a zone.
pub fn region_of(z: ZoneId) -> usize {
    ZONE_CENTERS.iter().position(|c| c.zone == z).unwrap_or(0)
}

pub const LAKE_RADIUS: f32 = 92.0;
pub const ISLAND_RADIUS: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum HubId {
    Herdmoor,
    Dornwacht,
    Glutfeste,
    Reifwacht,
    Sturmhafen,
    Nebelfurt,
    Bernsteinwacht,
    Drachenhort,
    Smaragdhain,
    Sandmark,
    Windhorst,
    Farnwacht,
    Myzelheim,
    Prismenhall,
    Sternenanker,
    Perlwacht,
    Gebeinwacht,
    Letztlicht,
}

pub struct Hub {
    pub id: HubId,
    pub name: &'static str,
    pub pos: Vec2,
    pub radius: f32,
    pub zone: ZoneId,
    /// where players revive after death
    pub graveyard: Vec2,
}

pub const HUBS: [Hub; 18] = [
    Hub { id: HubId::Herdmoor, name: "Kohlstatt", pos: Vec2::new(-250.0, 250.0), radius: 34.0, zone: ZoneId::Meadow, graveyard: Vec2::new(-280.0, 268.0) },
    Hub { id: HubId::Dornwacht, name: "Rußwacht", pos: Vec2::new(-215.0, -175.0), radius: 28.0, zone: ZoneId::Forest, graveyard: Vec2::new(-238.0, -150.0) },
    Hub { id: HubId::Glutfeste, name: "Schlackenfeste", pos: Vec2::new(230.0, 200.0), radius: 30.0, zone: ZoneId::Ashen, graveyard: Vec2::new(205.0, 228.0) },
    Hub { id: HubId::Reifwacht, name: "Weißwacht", pos: Vec2::new(215.0, -215.0), radius: 28.0, zone: ZoneId::Frost, graveyard: Vec2::new(192.0, -190.0) },
    Hub { id: HubId::Sturmhafen, name: "Brandhafen", pos: Vec2::new(-668.0, 40.0), radius: 30.0, zone: ZoneId::Coast, graveyard: Vec2::new(-640.0, 84.0) },
    Hub { id: HubId::Nebelfurt, name: "Rauchfurt", pos: Vec2::new(600.0, -30.0), radius: 30.0, zone: ZoneId::Moor, graveyard: Vec2::new(578.0, 6.0) },
    Hub { id: HubId::Bernsteinwacht, name: "Funkenwacht", pos: Vec2::new(-250.0, -820.0), radius: 32.0, zone: ZoneId::Steppe, graveyard: Vec2::new(-200.0, -790.0) },
    Hub { id: HubId::Drachenhort, name: "Wurmhort", pos: Vec2::new(250.0, -800.0), radius: 32.0, zone: ZoneId::Dragon, graveyard: Vec2::new(200.0, -775.0) },
    Hub { id: HubId::Smaragdhain, name: "Dampfhain", pos: Vec2::new(-250.0, 810.0), radius: 32.0, zone: ZoneId::Jungle, graveyard: Vec2::new(-198.0, 785.0) },
    Hub { id: HubId::Sandmark, name: "Sengmark", pos: Vec2::new(250.0, 820.0), radius: 32.0, zone: ZoneId::Desert, graveyard: Vec2::new(198.0, 790.0) },
    Hub { id: HubId::Windhorst, name: "Wolkenhorst", pos: Vec2::new(778.0, -716.0), radius: 32.0, zone: ZoneId::Sky, graveyard: Vec2::new(730.0, -760.0) },
    Hub { id: HubId::Farnwacht, name: "Kesselwacht", pos: Vec2::new(778.0, 712.0), radius: 32.0, zone: ZoneId::Primal, graveyard: Vec2::new(730.0, 758.0) },
    Hub { id: HubId::Myzelheim, name: "Pilzheim", pos: Vec2::new(-778.0, 712.0), radius: 32.0, zone: ZoneId::Spore, graveyard: Vec2::new(-730.0, 758.0) },
    Hub { id: HubId::Prismenhall, name: "Glashall", pos: Vec2::new(-778.0, -716.0), radius: 32.0, zone: ZoneId::Crystal, graveyard: Vec2::new(-730.0, -760.0) },
    Hub { id: HubId::Sternenanker, name: "Sternensteg", pos: Vec2::new(905.0, 20.0), radius: 30.0, zone: ZoneId::Astral, graveyard: Vec2::new(880.0, 52.0) },
    Hub { id: HubId::Perlwacht, name: "Flutwacht", pos: Vec2::new(-878.0, -58.0), radius: 30.0, zone: ZoneId::Tide, graveyard: Vec2::new(-845.0, -95.0) },
    Hub { id: HubId::Gebeinwacht, name: "Riesenwacht", pos: Vec2::new(-895.0, -282.0), radius: 30.0, zone: ZoneId::Titan, graveyard: Vec2::new(-860.0, -250.0) },
    Hub { id: HubId::Letztlicht, name: "Abendglut", pos: Vec2::new(-895.0, 272.0), radius: 30.0, zone: ZoneId::Dusk, graveyard: Vec2::new(-860.0, 240.0) },
];

pub fn hub(id: HubId) -> &'static Hub {
    HUBS.iter().find(|h| h.id == id).unwrap()
}

pub const START_POS: Vec2 = Vec2::new(-248.0, 294.0);
pub const SHRINE_POS: Vec2 = Vec2::new(-248.0, 302.0);
pub const CRYPT_ENTRANCE: Vec2 = Vec2::new(-338.0, -300.0);
/// (the bridge reaches the shore: since the island grew, the lake's shore lies at about 108)
pub const BRIDGE_START: Vec2 = Vec2::new(0.0, 112.0);
pub const BRIDGE_END: Vec2 = Vec2::new(0.0, 26.0);
/// The gully the troll bridge spans in the dragon ridge (a stream at its bottom): from one end of it to the other.
/// The bridge's two pillars stand on its rims (see the quest "Die Trollbrücke").
pub const TROLL_GULLY: (Vec2, Vec2) = (Vec2::new(86.0, -934.0), Vec2::new(154.0, -866.0));
/// The troll bridge's deck: from the rim on the one side to the rim on the other (the middle of each end of its walk),
/// and half its width. It is walked on: see `terrain::ground_height`.
pub const TROLL_DECK: (Vec2, Vec2, f32) = (Vec2::new(111.7, -888.3), Vec2::new(131.7, -908.3), 1.6);
/// How high the troll bridge's walk lies over the rims it rests on.
pub const TROLL_DECK_LIFT: f32 = 0.52;
pub const TOWER_POS: Vec2 = Vec2::new(0.0, 0.0);

/// Roads as polylines (xz).
pub const ROADS: &[&[Vec2]] = &[
    // Herdmoor -> Dornwacht (north)
    &[Vec2::new(-250.0, 250.0), Vec2::new(-272.0, 160.0), Vec2::new(-252.0, 40.0), Vec2::new(-226.0, -80.0), Vec2::new(-215.0, -175.0)],
    // Herdmoor -> Glutfeste (east)
    &[Vec2::new(-250.0, 250.0), Vec2::new(-140.0, 292.0), Vec2::new(-10.0, 236.0), Vec2::new(118.0, 232.0), Vec2::new(230.0, 200.0)],
    // Dornwacht -> Reifwacht (north east)
    &[Vec2::new(-215.0, -175.0), Vec2::new(-104.0, -232.0), Vec2::new(18.0, -198.0), Vec2::new(122.0, -232.0), Vec2::new(215.0, -215.0)],
    // Glutfeste -> Reifwacht (north)
    &[Vec2::new(230.0, 200.0), Vec2::new(282.0, 100.0), Vec2::new(262.0, -40.0), Vec2::new(232.0, -122.0), Vec2::new(215.0, -215.0)],
    // spur to the lake bridge
    &[Vec2::new(-10.0, 236.0), Vec2::new(4.0, 160.0), Vec2::new(0.0, 116.0)],
    // Dornwacht -> crypt
    &[Vec2::new(-215.0, -175.0), Vec2::new(-286.0, -246.0), Vec2::new(-338.0, -296.0)],
    // the west road to Sturmhafen on the coast
    &[Vec2::new(-252.0, 40.0), Vec2::new(-360.0, 18.0), Vec2::new(-460.0, 46.0), Vec2::new(-560.0, 30.0), Vec2::new(-668.0, 40.0)],
    // Sturmhafen to the lighthouse and the wreck bay
    &[Vec2::new(-650.0, 52.0), Vec2::new(-640.0, 120.0), Vec2::new(-668.0, 196.0)],
    &[Vec2::new(-650.0, 28.0), Vec2::new(-626.0, -60.0), Vec2::new(-640.0, -150.0)],
    // the east road to Nebelfurt in the moor
    &[Vec2::new(262.0, -40.0), Vec2::new(360.0, -36.0), Vec2::new(460.0, -14.0), Vec2::new(540.0, -40.0), Vec2::new(600.0, -30.0)],
    // Nebelfurt to the abbey and the gallows hill
    &[Vec2::new(600.0, -30.0), Vec2::new(640.0, -120.0), Vec2::new(668.0, -196.0)],
    &[Vec2::new(600.0, -30.0), Vec2::new(560.0, 80.0), Vec2::new(540.0, 170.0)],
    // north over the neck between the forest and the frost to the new land: Bernsteinwacht, on to Drachenhort
    &[Vec2::new(18.0, -198.0), Vec2::new(4.0, -330.0), Vec2::new(-10.0, -470.0), Vec2::new(-40.0, -640.0), Vec2::new(-150.0, -760.0), Vec2::new(-250.0, -820.0)],
    &[Vec2::new(-40.0, -640.0), Vec2::new(80.0, -720.0), Vec2::new(250.0, -800.0)],
    // south over the neck between the meadow and the ashes: Smaragdhain, on to Sandmark
    &[Vec2::new(-10.0, 236.0), Vec2::new(-4.0, 330.0), Vec2::new(10.0, 470.0), Vec2::new(30.0, 640.0), Vec2::new(-130.0, 750.0), Vec2::new(-250.0, 810.0)],
    &[Vec2::new(30.0, 640.0), Vec2::new(140.0, 740.0), Vec2::new(250.0, 820.0)],
    // the Splitterlande: over the four necks to the corner lands, and the path of light-stone to the astral expanse
    &[Vec2::new(250.0, -800.0), Vec2::new(380.0, -840.0), Vec2::new(500.0, -826.0), Vec2::new(640.0, -800.0), Vec2::new(778.0, -716.0)],
    &[Vec2::new(250.0, 820.0), Vec2::new(380.0, 846.0), Vec2::new(500.0, 826.0), Vec2::new(640.0, 800.0), Vec2::new(778.0, 712.0)],
    &[Vec2::new(-250.0, 810.0), Vec2::new(-380.0, 846.0), Vec2::new(-500.0, 826.0), Vec2::new(-640.0, 800.0), Vec2::new(-778.0, 712.0)],
    &[Vec2::new(-250.0, -820.0), Vec2::new(-380.0, -846.0), Vec2::new(-500.0, -826.0), Vec2::new(-640.0, -800.0), Vec2::new(-778.0, -716.0)],
    // (within the corner lands: from the town out to their far places)
    &[Vec2::new(778.0, -716.0), Vec2::new(880.0, -640.0), Vec2::new(960.0, -560.0)],
    &[Vec2::new(778.0, -716.0), Vec2::new(860.0, -840.0), Vec2::new(940.0, -960.0)],
    &[Vec2::new(778.0, 712.0), Vec2::new(880.0, 640.0), Vec2::new(960.0, 560.0)],
    &[Vec2::new(778.0, 712.0), Vec2::new(860.0, 840.0), Vec2::new(930.0, 950.0)],
    &[Vec2::new(-778.0, 712.0), Vec2::new(-880.0, 640.0), Vec2::new(-960.0, 560.0)],
    &[Vec2::new(-778.0, 712.0), Vec2::new(-860.0, 840.0), Vec2::new(-930.0, 950.0)],
    &[Vec2::new(-778.0, -716.0), Vec2::new(-880.0, -640.0), Vec2::new(-960.0, -560.0)],
    &[Vec2::new(-778.0, -716.0), Vec2::new(-860.0, -840.0), Vec2::new(-886.0, -904.0)],
    // Nebelfurt east to the edge of the world, where the path of light-stone begins
    &[Vec2::new(640.0, -120.0), Vec2::new(690.0, -50.0), Vec2::new(720.0, -12.0)],
    // the Dämmermark: from the wreck road over the causeway to Perlwacht, and on north and south
    &[Vec2::new(-626.0, -60.0), Vec2::new(-680.0, -128.0), Vec2::new(-760.0, -148.0), Vec2::new(-830.0, -132.0), Vec2::new(-878.0, -58.0)],
    &[Vec2::new(-878.0, -58.0), Vec2::new(-912.0, -140.0), Vec2::new(-905.0, -215.0), Vec2::new(-895.0, -282.0)],
    &[Vec2::new(-878.0, -58.0), Vec2::new(-918.0, 40.0), Vec2::new(-902.0, 160.0), Vec2::new(-895.0, 272.0)],
    // (on over the necks to Prismenhall and Myzelheim)
    &[Vec2::new(-895.0, -282.0), Vec2::new(-900.0, -380.0), Vec2::new(-872.0, -500.0), Vec2::new(-880.0, -640.0)],
    &[Vec2::new(-895.0, 272.0), Vec2::new(-900.0, 380.0), Vec2::new(-872.0, 500.0), Vec2::new(-880.0, 640.0)],
    // (within: from the towns out to their far places)
    &[Vec2::new(-910.0, 104.0), Vec2::new(-960.0, 108.0), Vec2::new(-1000.0, 106.0)],
    &[Vec2::new(-900.0, -380.0), Vec2::new(-940.0, -392.0), Vec2::new(-975.0, -396.0)],
    &[Vec2::new(-878.0, -58.0), Vec2::new(-940.0, -96.0), Vec2::new(-1010.0, -70.0)],
    &[Vec2::new(-895.0, -282.0), Vec2::new(-960.0, -300.0), Vec2::new(-1012.0, -340.0)],
    &[Vec2::new(-895.0, 272.0), Vec2::new(-960.0, 240.0), Vec2::new(-1012.0, 180.0)],
    &[Vec2::new(-895.0, 272.0), Vec2::new(-950.0, 330.0), Vec2::new(-1005.0, 343.0)],
];

pub const ROAD_HALF_WIDTH: f32 = 3.2;

/// Named sub-areas shown as "discovered" banners and on the map.
pub struct Landmark {
    pub name: &'static str,
    pub pos: Vec2,
    pub radius: f32,
}

/// Emberdawn 3.3 gave the world its own names: Emberwake's name of each place, land and person, and the new one.
/// Saves keep the places found by name (see `save::upgrade_world_names`).
pub const OLD_NAMES: &[(&str, &str)] = &[
    // (5.1: places called after a foe that has its own name now)
    (concat!("Grubbel", "s Pfuhl"), "Suhlbarts Pfuhl"),
    (concat!("Altgrimm", "s Höhle"), "Aschenbrumms Höhle"),
    // (5.0: the halls' and masters' names, where a place is called after them)
    ("Thron des Ignarok", "Thron des Glostrak"),
    ("Schleierturm", "Rußturm"),
    ("Goblinlager Krummzahn", "Goblinlager Scharthauer"),
    ("Hort der Glutschwinge", "Hort der Brandschwinge"),
    ("Sturmadlerhorst", "Blitzfederhorst"),
    ("Wolkentempel", "Dunsttempel"),
    ("Leere Kanzel", "Kahle Kanzel"),
    ("Seelenbrunnen", "Totenbrunnen"),
    ("Versunkene Hochstadt", "Gesunkene Hochstadt"),
    ("Titanenherz", "Hünenherz"),
    ("Dämmerturm", "Abendturm"),
    ("Krone der Dämmerung", "Krone des Zwielichts"),
    ("Aldmere", "Ascharon"),
    ("Schleierkult", "Rußkult"),
    ("Leerenfürsten", "Aschenfürsten"),
    ("Leerenfürst", "Aschenfürst"),
    ("Morgentau-Tal", "Glimmtal"),
    ("Flüsterwald", "Rußwald"),
    ("Aschenöde", "Schlackenöde"),
    ("Frostgipfeln", "Eiszacken"),
    ("Frostgipfel", "Eiszacken"),
    ("Spiegelsee", "Schwelsee"),
    ("Hohlen Gruft", "Rußgruft"),
    ("Hohle Gruft", "Rußgruft"),
    ("Sturmküste", "Brandküste"),
    ("Schattenmoor", "Rauchmoor"),
    ("Bernsteinsteppe", "Funkensteppe"),
    ("Smaragdwildnis", "Dampfwildnis"),
    ("Glaswüste", "Sengwüste"),
    ("Drachenkamm", "Lindwurmgrat"),
    ("Himmelsbruch", "Himmelsriss"),
    ("Urzeitkessel", "Urglutkessel"),
    ("Sporenschlund", "Pilzschlund"),
    ("Kristallhain", "Glashain"),
    ("Astralweite", "Sternenöde"),
    ("Gezeitengrund", "Flutgrund"),
    ("Titanengrab", "Riesengrab"),
    ("Dämmerreich", "Zwielichtreich"),
    ("Herdmoor", "Kohlstatt"),
    ("Dornwacht", "Rußwacht"),
    ("Glutfeste", "Schlackenfeste"),
    ("Reifwacht", "Weißwacht"),
    ("Sturmhafen", "Brandhafen"),
    ("Nebelfurt", "Rauchfurt"),
    ("Bernsteinwacht", "Funkenwacht"),
    ("Drachenhort", "Wurmhort"),
    ("Smaragdhain", "Dampfhain"),
    ("Sandmark", "Sengmark"),
    ("Windhorst", "Wolkenhorst"),
    ("Farnwacht", "Kesselwacht"),
    ("Myzelheim", "Pilzheim"),
    ("Prismenhall", "Glashall"),
    ("Sternenanker", "Sternensteg"),
    ("Perlwacht", "Flutwacht"),
    ("Gebeinwacht", "Riesenwacht"),
    ("Letztlicht", "Abendglut"),
    ("Roderick", "Garrik"),
    ("Brunhild", "Wilrun"),
    ("Wenzel", "Torben"),
    ("Maren", "Yrle"),
    ("Helga", "Saskia"),
    ("Tobin", "Kolja"),
];

/// A name as Emberdawn calls it now (see `OLD_NAMES`).
pub fn renamed(name: &str) -> String {
    let mut s = name.to_string();
    for (old, new) in OLD_NAMES {
        s = s.replace(old, new);
    }
    s
}

pub const LANDMARKS: &[Landmark] = &[
    Landmark { name: "Kohlstatt", pos: Vec2::new(-250.0, 250.0), radius: 40.0 },
    Landmark { name: "Glutschrein", pos: Vec2::new(-240.0, 292.0), radius: 14.0 },
    Landmark { name: "Goldähren-Felder", pos: Vec2::new(-170.0, 300.0), radius: 40.0 },
    Landmark { name: "Wolfshain", pos: Vec2::new(-330.0, 170.0), radius: 40.0 },
    Landmark { name: "Schlammsenke", pos: Vec2::new(-150.0, 170.0), radius: 40.0 },
    Landmark { name: "Suhlbarts Pfuhl", pos: Vec2::new(-110.0, 120.0), radius: 26.0 },
    Landmark { name: "Aschenbrumms Höhle", pos: Vec2::new(-342.0, 300.0), radius: 22.0 },
    Landmark { name: "Rußwacht", pos: Vec2::new(-215.0, -175.0), radius: 34.0 },
    Landmark { name: "Netzgrund", pos: Vec2::new(-140.0, -100.0), radius: 40.0 },
    Landmark { name: "Moosgrund", pos: Vec2::new(-320.0, -110.0), radius: 40.0 },
    Landmark { name: "Banditenpass", pos: Vec2::new(-90.0, -250.0), radius: 34.0 },
    Landmark { name: "Hexenkreis", pos: Vec2::new(-130.0, -330.0), radius: 30.0 },
    Landmark { name: "Die Rußgruft", pos: Vec2::new(-338.0, -300.0), radius: 20.0 },
    Landmark { name: "Schlackenfeste", pos: Vec2::new(230.0, 200.0), radius: 36.0 },
    Landmark { name: "Glutspalten", pos: Vec2::new(150.0, 120.0), radius: 40.0 },
    Landmark { name: "Skorpionsenke", pos: Vec2::new(330.0, 300.0), radius: 40.0 },
    Landmark { name: "Kultlager der Asche", pos: Vec2::new(340.0, 150.0), radius: 34.0 },
    Landmark { name: "Thron des Glostrak", pos: Vec2::new(150.0, 340.0), radius: 30.0 },
    Landmark { name: "Weißwacht", pos: Vec2::new(215.0, -215.0), radius: 34.0 },
    Landmark { name: "Heulende Hänge", pos: Vec2::new(130.0, -130.0), radius: 40.0 },
    Landmark { name: "Yetihöhlen", pos: Vec2::new(330.0, -150.0), radius: 36.0 },
    Landmark { name: "Gefrorener See", pos: Vec2::new(300.0, -320.0), radius: 40.0 },
    Landmark { name: "Kristallpalast", pos: Vec2::new(150.0, -350.0), radius: 30.0 },
    Landmark { name: "Schwelsee", pos: Vec2::new(0.0, 0.0), radius: 95.0 },
    Landmark { name: "Rußturm", pos: Vec2::new(0.0, 0.0), radius: 28.0 },
    // Sturmküste
    Landmark { name: "Brandhafen", pos: Vec2::new(-668.0, 40.0), radius: 38.0 },
    Landmark { name: "Krabbenstrand", pos: Vec2::new(-560.0, -210.0), radius: 50.0 },
    Landmark { name: "Wrackbucht", pos: Vec2::new(-688.0, -110.0), radius: 45.0 },
    Landmark { name: "Möwenklippen", pos: Vec2::new(-668.0, 196.0), radius: 40.0 },
    Landmark { name: "Sirenenfelsen", pos: Vec2::new(-520.0, 250.0), radius: 40.0 },
    Landmark { name: "Schmugglerhöhle", pos: Vec2::new(-615.0, -250.0), radius: 32.0 },
    Landmark { name: "Gezeitenhöhle", pos: Vec2::new(-470.0, -150.0), radius: 30.0 },
    // Schattenmoor
    Landmark { name: "Rauchfurt", pos: Vec2::new(600.0, -30.0), radius: 38.0 },
    Landmark { name: "Krötenteiche", pos: Vec2::new(650.0, 110.0), radius: 50.0 },
    Landmark { name: "Irrlichtsumpf", pos: Vec2::new(520.0, 170.0), radius: 50.0 },
    Landmark { name: "Versunkene Abtei", pos: Vec2::new(668.0, -196.0), radius: 40.0 },
    Landmark { name: "Galgenhügel", pos: Vec2::new(520.0, -220.0), radius: 36.0 },
    Landmark { name: "Schattenhain", pos: Vec2::new(605.0, 240.0), radius: 40.0 },
    Landmark { name: "Mutterschlick", pos: Vec2::new(470.0, 80.0), radius: 30.0 },
    // Bernsteinsteppe
    Landmark { name: "Funkenwacht", pos: Vec2::new(-250.0, -820.0), radius: 40.0 },
    Landmark { name: "Goldgrasebene", pos: Vec2::new(-420.0, -880.0), radius: 60.0 },
    Landmark { name: "Raptorenklamm", pos: Vec2::new(-120.0, -930.0), radius: 45.0 },
    Landmark { name: "Goblinlager Scharthauer", pos: Vec2::new(-470.0, -760.0), radius: 40.0 },
    Landmark { name: "Die Hünengräber", pos: Vec2::new(-300.0, -990.0), radius: 40.0 },
    // Drachenkamm
    Landmark { name: "Wurmhort", pos: Vec2::new(250.0, -800.0), radius: 40.0 },
    Landmark { name: "Aschenschlot", pos: Vec2::new(420.0, -900.0), radius: 50.0 },
    Landmark { name: "Trollbrücke", pos: Vec2::new(120.0, -900.0), radius: 40.0 },
    Landmark { name: "Hort der Brandschwinge", pos: Vec2::new(320.0, -975.0), radius: 40.0 },
    // Smaragdwildnis
    Landmark { name: "Dampfhain", pos: Vec2::new(-250.0, 810.0), radius: 40.0 },
    Landmark { name: "Froschgrund", pos: Vec2::new(-430.0, 880.0), radius: 55.0 },
    Landmark { name: "Fledermausgrotten", pos: Vec2::new(-110.0, 930.0), radius: 40.0 },
    Landmark { name: "Hain der Dryaden", pos: Vec2::new(-335.0, 955.0), radius: 40.0 },
    // Glaswüste
    Landmark { name: "Sengmark", pos: Vec2::new(250.0, 820.0), radius: 40.0 },
    Landmark { name: "Gläserne Dünen", pos: Vec2::new(420.0, 900.0), radius: 60.0 },
    Landmark { name: "Skorpionsgrube", pos: Vec2::new(150.0, 940.0), radius: 45.0 },
    Landmark { name: "Wurmsenke", pos: Vec2::new(340.0, 965.0), radius: 40.0 },
    // Himmelsbruch
    Landmark { name: "Wolkenhorst", pos: Vec2::new(778.0, -716.0), radius: 40.0 },
    Landmark { name: "Schwebende Klippen", pos: Vec2::new(940.0, -620.0), radius: 60.0 },
    Landmark { name: "Blitzfederhorst", pos: Vec2::new(960.0, -560.0), radius: 36.0 },
    Landmark { name: "Der Riss", pos: Vec2::new(866.0, -846.0), radius: 55.0 },
    Landmark { name: "Dunsttempel", pos: Vec2::new(940.0, -960.0), radius: 40.0 },
    Landmark { name: "Federsteppe", pos: Vec2::new(700.0, -900.0), radius: 50.0 },
    // Urzeitkessel
    Landmark { name: "Kesselwacht", pos: Vec2::new(778.0, 712.0), radius: 40.0 },
    Landmark { name: "Riesenfarnwald", pos: Vec2::new(700.0, 880.0), radius: 60.0 },
    Landmark { name: "Der Glutkrater", pos: Vec2::new(900.0, 745.0), radius: 55.0 },
    Landmark { name: "Nistplatz der Echsenkönige", pos: Vec2::new(960.0, 560.0), radius: 40.0 },
    Landmark { name: "Teersümpfe", pos: Vec2::new(930.0, 950.0), radius: 45.0 },
    // Sporenschlund
    Landmark { name: "Pilzheim", pos: Vec2::new(-778.0, 712.0), radius: 40.0 },
    Landmark { name: "Leuchtpilzwald", pos: Vec2::new(-700.0, 880.0), radius: 60.0 },
    Landmark { name: "Der Pilzschlund", pos: Vec2::new(-900.0, 800.0), radius: 55.0 },
    Landmark { name: "Brutkammern", pos: Vec2::new(-960.0, 560.0), radius: 40.0 },
    Landmark { name: "Faulwassergrund", pos: Vec2::new(-930.0, 950.0), radius: 45.0 },
    // Kristallhain
    Landmark { name: "Glashall", pos: Vec2::new(-778.0, -716.0), radius: 40.0 },
    Landmark { name: "Klingende Haine", pos: Vec2::new(-700.0, -890.0), radius: 60.0 },
    Landmark { name: "Splittertal", pos: Vec2::new(-920.0, -790.0), radius: 55.0 },
    Landmark { name: "Hort der Kristallmutter", pos: Vec2::new(-960.0, -560.0), radius: 40.0 },
    Landmark { name: "Gläserner Schwelsee", pos: Vec2::new(-886.0, -904.0), radius: 45.0 },
    // Astralweite
    Landmark { name: "Sternensteg", pos: Vec2::new(905.0, 20.0), radius: 50.0 },
    Landmark { name: "Nebelwirbel", pos: Vec2::new(868.0, -170.0), radius: 40.0 },
    Landmark { name: "Kahle Kanzel", pos: Vec2::new(1000.0, -120.0), radius: 38.0 },
    Landmark { name: "Sternensturz", pos: Vec2::new(880.0, -330.0), radius: 42.0 },
    Landmark { name: "Thron des Aschenfürsten", pos: Vec2::new(995.0, -290.0), radius: 46.0 },
    Landmark { name: "Zeitenbruch", pos: Vec2::new(850.0, 200.0), radius: 42.0 },
    Landmark { name: "Spiegelgarten", pos: Vec2::new(992.0, 165.0), radius: 44.0 },
    Landmark { name: "Totenbrunnen", pos: Vec2::new(915.0, 330.0), radius: 46.0 },
    Landmark { name: "Kometenklippe", pos: Vec2::new(1018.0, 30.0), radius: 30.0 },
    // Gezeitengrund
    Landmark { name: "Flutwacht", pos: Vec2::new(-878.0, -58.0), radius: 40.0 },
    Landmark { name: "Der Seufzerdamm", pos: Vec2::new(-770.0, -146.0), radius: 34.0 },
    Landmark { name: "Korallengärten", pos: Vec2::new(-975.0, -120.0), radius: 45.0 },
    Landmark { name: "Wrackfriedhof", pos: Vec2::new(-845.0, 55.0), radius: 42.0 },
    Landmark { name: "Gesunkene Hochstadt", pos: Vec2::new(-995.0, 100.0), radius: 40.0 },
    Landmark { name: "Tanggrund", pos: Vec2::new(-930.0, 110.0), radius: 40.0 },
    Landmark { name: "Gezeitenthron", pos: Vec2::new(-1028.0, -70.0), radius: 30.0 },
    // Titanengrab
    Landmark { name: "Riesenwacht", pos: Vec2::new(-895.0, -282.0), radius: 40.0 },
    Landmark { name: "Rippenpass", pos: Vec2::new(-908.0, -190.0), radius: 34.0 },
    Landmark { name: "Mammutsenke", pos: Vec2::new(-850.0, -360.0), radius: 45.0 },
    Landmark { name: "Feld der Gefallenen", pos: Vec2::new(-965.0, -235.0), radius: 42.0 },
    Landmark { name: "Schädelberg", pos: Vec2::new(-1012.0, -340.0), radius: 42.0 },
    Landmark { name: "Hünenherz", pos: Vec2::new(-975.0, -398.0), radius: 30.0 },
    // Dämmerreich
    Landmark { name: "Abendglut", pos: Vec2::new(-895.0, 272.0), radius: 40.0 },
    Landmark { name: "Silberhain", pos: Vec2::new(-955.0, 200.0), radius: 45.0 },
    Landmark { name: "Glimmergrund", pos: Vec2::new(-845.0, 350.0), radius: 40.0 },
    Landmark { name: "Netzklamm", pos: Vec2::new(-1000.0, 290.0), radius: 38.0 },
    Landmark { name: "Mondsee", pos: Vec2::new(-925.0, 352.0), radius: 36.0 },
    Landmark { name: "Abendturm", pos: Vec2::new(-1012.0, 180.0), radius: 32.0 },
    Landmark { name: "Krone des Zwielichts", pos: Vec2::new(-1005.0, 345.0), radius: 30.0 },
];

/// Spirit healers in the wilderness (resurrection points besides the hub graveyards).
pub const SPIRIT_HEALERS: &[Vec2] = &[
    Vec2::new(-150.0, 232.0),
    Vec2::new(-305.0, 122.0),
    Vec2::new(-185.0, -62.0),
    Vec2::new(-62.0, -298.0),
    Vec2::new(-292.0, -262.0),
    Vec2::new(118.0, 262.0),
    Vec2::new(300.0, 100.0),
    Vec2::new(128.0, -196.0),
    Vec2::new(296.0, -252.0),
    Vec2::new(6.0, 132.0),
    Vec2::new(-560.0, -150.0),
    Vec2::new(-560.0, 200.0),
    Vec2::new(560.0, 150.0),
    Vec2::new(570.0, -190.0),
    Vec2::new(-20.0, -560.0),
    Vec2::new(-380.0, -930.0),
    Vec2::new(380.0, -880.0),
    Vec2::new(20.0, 560.0),
    Vec2::new(-380.0, 930.0),
    Vec2::new(380.0, 920.0),
    // the Splitterlande
    Vec2::new(560.0, -815.0),
    Vec2::new(930.0, -840.0),
    Vec2::new(560.0, 815.0),
    Vec2::new(930.0, 840.0),
    Vec2::new(-560.0, 815.0),
    Vec2::new(-930.0, 840.0),
    Vec2::new(-560.0, -815.0),
    Vec2::new(-930.0, -840.0),
    Vec2::new(868.0, -150.0),
    Vec2::new(860.0, 190.0),
    Vec2::new(900.0, -330.0),
    // the Dämmermark
    Vec2::new(-790.0, -150.0),
    Vec2::new(-960.0, -40.0),
    Vec2::new(-930.0, 80.0),
    Vec2::new(-950.0, -230.0),
    Vec2::new(-870.0, -380.0),
    Vec2::new(-950.0, 230.0),
    Vec2::new(-880.0, 380.0),
];
