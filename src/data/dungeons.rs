//! The dungeons: four halls under the land, each entered through a gate in its zone, each with its own foes and
//! three masters. They are built of rooms on a grid of four-metre cells (the tiles of the dungeon kit), joined where
//! they touch; the walls stand wherever floor meets nothing.

use super::enemies::En;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DungeonId {
    Grotto,
    Forge,
    Frost,
    Veil,
    // v7: two halls under every land
    WolfDen,
    MillCrypt,
    WebMaw,
    RobberKeep,
    TideCatacombs,
    MagmaMaw,
    GlacierKeep,
    AbbeyCrypt,
    GoblinWarrens,
    TrollBarrow,
    RootTemple,
    BatGrotto,
    GlassPalace,
    WormNest,
    BroodCaves,
    CultKeep,
    // the Splitterlande: two halls under every new land, and the throne of the void lord
    CloudTemple,
    StormEyrie,
    CraterPits,
    LizardNest,
    MyceliumBrood,
    RotGrottoes,
    PrismMines,
    SingingDome,
    Observatory,
    SoulWell,
    VoidThrone,
    // the Dämmermark: two halls under every new land, and the crown of dusk
    SighingWreck,
    SunkenCity,
    SkullHalls,
    TitanHeart,
    DuskTower,
    MoonGrave,
    DuskCrown,
}

impl DungeonId {
    /// a raid: its masters tougher, its spoils finer, its marks threefold
    pub fn is_raid(self) -> bool {
        matches!(self, DungeonId::VoidThrone | DungeonId::DuskCrown)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    /// a sea cave: walls of rock, dirt underfoot, pools of sea water, smugglers' goods, green-blue light
    Grotto,
    /// a dwarves' forge under the mountain: built halls, glowing grates and channels of molten iron, orange light
    Forge,
    /// an ice cave: walls of blue rock, crystals of ice, frost in the air, pale light
    Frost,
    /// a castle: gatehouse, courtyard, barracks, armoury, knights' hall, a witch's tower, dungeons, library, chapel,
    /// throne room; violet light
    Castle,
    /// burrows dug in the earth: walls of earth and roots, pools, warm torchlight
    Burrow,
    /// a crypt: built halls of graves and coffins, pale green light
    Crypt,
    /// a lair in the fire: walls of black rock, channels of lava, glowing crystals, red light
    Lair,
    /// a temple: built halls of pale stone, crystals of glass, golden light
    Temple,
    /// a hall of ice: built halls, crystals of ice, pale blue light
    IceHall,
}

impl Theme {
    /// built of rock (a cave) rather than of the dungeon kit's walls
    pub fn cave(self) -> bool {
        matches!(self, Theme::Grotto | Theme::Frost | Theme::Burrow | Theme::Lair)
    }
}

/// What a room is, for what is put in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Hall,
    Corridor,
    /// a cave with a pool of water in it
    Pool,
    /// a hall with channels of molten iron
    Forge,
    /// a cave of ice crystals
    Crystal,
    Barracks,
    Armory,
    Dining,
    Library,
    Chapel,
    Throne,
    Cells,
    Tower,
}

/// The pack leaders and the rare masters in side rooms: what they do besides fighting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EliteKind {
    /// a great blow before it, to be stepped out of
    Cleave,
    /// a burst all about it, to be run from
    Nova,
    /// a war cry when wounded that drives the others into a rage: kill it first, or fast
    Warcry,
    /// heals the whole pack: interrupt it (a stun), or kill it first
    Mender,
    /// lays shields on the pack: kill it first
    Shielder,
    // ---- Emberdawn: the ways of champions
    /// leaves burning ground where it walks
    Molten,
    /// sets rings of frost about its prey, which burst after a moment
    Frozen,
    /// lays pools of shadow under its prey
    Desecrator,
    /// fast and furious from the start
    Swift,
}

impl EliteKind {
    /// What a champion of this kind is called after (Emberdawn): "Wolf der Glut".
    pub fn champion_title(self) -> &'static str {
        match self {
            EliteKind::Cleave => "der Klinge",
            EliteKind::Nova => "des Bebens",
            EliteKind::Warcry => "des Zorns",
            EliteKind::Mender => "der Heilung",
            EliteKind::Shielder => "des Schildes",
            EliteKind::Molten => "der Glut",
            EliteKind::Frozen => "des Frosts",
            EliteKind::Desecrator => "der Schändung",
            EliteKind::Swift => "der Raserei",
        }
    }
    /// The ways a pack of champions may have.
    pub const CHAMPION: [EliteKind; 7] = [EliteKind::Molten, EliteKind::Frozen, EliteKind::Desecrator, EliteKind::Swift, EliteKind::Nova, EliteKind::Cleave, EliteKind::Shielder];
}

#[derive(Clone, Copy, Debug)]
pub struct EliteDef {
    pub en: En,
    pub name: &'static str,
    pub kind: EliteKind,
    /// a rare master (an optional boss in a side room) rather than a pack leader
    pub rare: bool,
}

/// A room in cells (x0..x1, z0..z1), local to the dungeon's origin.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub kind: RoomKind,
}

impl Room {
    pub fn centre(&self) -> Vec2 {
        Vec2::new((self.x0 + self.x1) as f32 * 2.0, (self.z0 + self.z1) as f32 * 2.0)
    }
    pub fn size(&self) -> Vec2 {
        Vec2::new((self.x1 - self.x0) as f32 * 4.0, (self.z1 - self.z0) as f32 * 4.0)
    }
    pub fn has(&self, cx: i32, cz: i32) -> bool {
        cx >= self.x0 && cx < self.x1 && cz >= self.z0 && cz < self.z1
    }
}

/// A room: a corridor if it is narrow, else a hall.
const fn r(x0: i32, z0: i32, x1: i32, z1: i32) -> Room {
    let kind = if x1 - x0 <= 2 || z1 - z0 <= 2 { RoomKind::Corridor } else { RoomKind::Hall };
    Room { x0, z0, x1, z1, kind }
}

const fn rk(x0: i32, z0: i32, x1: i32, z1: i32, kind: RoomKind) -> Room {
    Room { x0, z0, x1, z1, kind }
}

/// A group of foes, about a place (local metres), perhaps led by an elite.
pub struct Pack {
    pub at: Vec2,
    pub mobs: &'static [(En, u32)],
    pub elite: Option<EliteDef>,
}

const fn p(x: f32, z: f32, mobs: &'static [(En, u32)]) -> Pack {
    Pack { at: Vec2::new(x, z), mobs, elite: None }
}

/// A pack with an elite leading it.
const fn pe(x: f32, z: f32, mobs: &'static [(En, u32)], en: En, name: &'static str, kind: EliteKind) -> Pack {
    Pack { at: Vec2::new(x, z), mobs, elite: Some(EliteDef { en, name, kind, rare: false }) }
}

/// A rare master in a side room (and whoever is with them).
const fn rare(x: f32, z: f32, mobs: &'static [(En, u32)], en: En, name: &'static str, kind: EliteKind) -> Pack {
    Pack { at: Vec2::new(x, z), mobs, elite: Some(EliteDef { en, name, kind, rare: true }) }
}

pub struct DungeonDef {
    pub id: DungeonId,
    pub name: &'static str,
    /// the zone it lies under
    pub zone: &'static str,
    pub levels: (u32, u32),
    pub theme: Theme,
    /// the gate in the world
    pub entrance: Vec2,
    /// where the dungeon lies, far from the island, on its own floor
    pub origin: Vec3,
    pub rooms: &'static [Room],
    /// where one arrives (and the way out stands), local metres
    pub start: Vec2,
    pub packs: &'static [Pack],
    /// the masters (three in a hall, six on the throne of the void), in the order they are met: who, and where
    /// (local metres)
    pub bosses: &'static [(En, Vec2)],
    /// how long a Glutpfad run may take, seconds
    pub par: f32,
    pub lore: &'static str,
    /// the seed its rooms were laid out with (0 for the halls built by hand)
    pub seed: u64,
}

impl DungeonDef {
    pub fn floor(&self, cx: i32, cz: i32) -> bool {
        self.rooms.iter().any(|r| r.has(cx, cz))
    }
    /// Can one stand here (world xz)? On the floor, and not up against a wall.
    pub fn walkable(&self, p: Vec2) -> bool {
        let l = p - Vec2::new(self.origin.x, self.origin.z);
        let cx = (l.x / 4.0).floor() as i32;
        let cz = (l.y / 4.0).floor() as i32;
        if !self.floor(cx, cz) {
            return false;
        }
        let fx = l.x - cx as f32 * 4.0;
        let fz = l.y - cz as f32 * 4.0;
        let m = 0.9;
        !((fx < m && !self.floor(cx - 1, cz))
            || (fx > 4.0 - m && !self.floor(cx + 1, cz))
            || (fz < m && !self.floor(cx, cz - 1))
            || (fz > 4.0 - m && !self.floor(cx, cz + 1))
            || (fx < m && fz < m && !self.floor(cx - 1, cz - 1))
            || (fx > 4.0 - m && fz < m && !self.floor(cx + 1, cz - 1))
            || (fx < m && fz > 4.0 - m && !self.floor(cx - 1, cz + 1))
            || (fx > 4.0 - m && fz > 4.0 - m && !self.floor(cx + 1, cz + 1)))
    }
    /// Is this place (world xz) inside the dungeon's walls (for the camera: not out in the dark)?
    pub fn open(&self, p: Vec2) -> bool {
        let l = p - Vec2::new(self.origin.x, self.origin.z);
        self.floor((l.x / 4.0).floor() as i32, (l.y / 4.0).floor() as i32)
    }
    /// Is this place (world xz) within the dungeon's grounds at all?
    pub fn contains(&self, p: Vec2) -> bool {
        let l = p - Vec2::new(self.origin.x, self.origin.z);
        l.x.abs() < 190.0 && l.y > -340.0 && l.y < 200.0
    }
    /// The room a place (local metres) is in.
    pub fn room_at(&self, local: Vec2) -> Option<&Room> {
        let (cx, cz) = ((local.x / 4.0).floor() as i32, (local.y / 4.0).floor() as i32);
        self.rooms.iter().find(|r| r.has(cx, cz))
    }
    pub fn world(&self, local: Vec2) -> Vec3 {
        Vec3::new(self.origin.x + local.x, self.origin.y, self.origin.z + local.y)
    }
    pub fn boss_index(&self, en: En) -> Option<usize> {
        self.bosses.iter().position(|b| b.0 == en)
    }
}

use En::*;

/// All the halls: the four built by hand, then those raised from their plans (sixteen, then the eleven of the
/// Splitterlande).
pub static DUNGEONS: std::sync::LazyLock<Halls> = std::sync::LazyLock::new(|| {
    let v: Vec<&'static DungeonDef> = HANDMADE.iter().chain(PLANS.iter().enumerate().map(|(i, s)| &*Box::leak(Box::new(raise(s, i))))).collect();
    Halls(std::sync::RwLock::new(Box::leak(v.into_boxed_slice())))
});

/// The table of the halls as they are laid out now (a hall raised from a plan is laid out anew for each visit, see
/// `reroll`; the table is then swapped for one with the new plan in it).
pub struct Halls(std::sync::RwLock<&'static [&'static DungeonDef]>);

impl Halls {
    fn table(&self) -> &'static [&'static DungeonDef] {
        *self.0.read().unwrap_or_else(|e| e.into_inner())
    }
    pub fn iter(&self) -> std::slice::Iter<'static, &'static DungeonDef> {
        self.table().iter()
    }
    pub fn len(&self) -> usize {
        self.table().len()
    }
    pub fn is_empty(&self) -> bool {
        self.table().is_empty()
    }
}

static HANDMADE: [DungeonDef; 4] = [
    // ---------------------------------------------------------------- a sea cave
    DungeonDef {
        id: DungeonId::Grotto,
        name: "Die Gischtgrotte",
        zone: "Brandküste",
        levels: (13, 16),
        theme: Theme::Grotto,
        entrance: Vec2::new(-604.0, 126.0),
        origin: Vec3::new(2400.0, 0.0, 0.0),
        rooms: &[
            r(-3, 34, 3, 40),
            r(-1, 30, 1, 34),
            r(-6, 20, 6, 30),
            r(6, 24, 11, 26),
            r(11, 20, 18, 30),
            r(-1, 16, 1, 20),
            rk(-7, 6, 7, 16, RoomKind::Pool),
            r(-13, 9, -7, 11),
            r(-15, 0, -13, 11),
            rk(-20, -10, -9, 0, RoomKind::Pool),
            r(-28, -8, -20, -2),
            r(-16, -16, -14, -10),
            rk(-22, -28, -8, -16, RoomKind::Pool),
            r(-8, -24, 0, -22),
            r(0, -30, 8, -16),
            r(2, -36, 4, -30),
            rk(-4, -46, 10, -36, RoomKind::Pool),
            r(2, -50, 4, -46),
            rk(-6, -64, 12, -50, RoomKind::Pool),
        ],
        start: Vec2::new(0.0, 150.0),
        packs: &[
            p(-12.0, 108.0, &[(Smuggler, 2), (SmugglerArcher, 1)]),
            p(13.0, 106.0, &[(Crab, 3)]),
            pe(0.0, 88.0, &[(Smuggler, 1), (SeaWitch, 1)], Smuggler, "Prisenhauptmann Tobbe", EliteKind::Warcry),
            pe(58.0, 100.0, &[(Smuggler, 2), (SmugglerArcher, 1)], SmugglerArcher, "Zahlmeisterin Wiebke", EliteKind::Shielder),
            p(0.0, 58.0, &[(Smuggler, 2)]),
            p(-50.0, -8.0, &[(Drowned, 3)]),
            pe(-68.0, -24.0, &[(SeaWitch, 1), (Drowned, 2)], SeaWitch, "Tangruferin Selke", EliteKind::Mender),
            p(-48.0, -32.0, &[(Crab, 2), (Drowned, 1)]),
            rare(-96.0, -20.0, &[(Crab, 2)], Crab, "Der Tangkneifer", EliteKind::Nova),
            p(16.0, -76.0, &[(Drowned, 2), (Crab, 1)]),
            pe(16.0, -106.0, &[(Smuggler, 2)], Drowned, "Ersoffener Bootsmann Jelle", EliteKind::Cleave),
            p(4.0, -152.0, &[(Drowned, 3)]),
            pe(26.0, -174.0, &[(SeaWitch, 2)], Crab, "Kalkscherenhüter", EliteKind::Shielder),
            p(12.0, -208.0, &[(Drowned, 2), (SeaWitch, 1)]),
        ],
        bosses: &[(Grollo, Vec2::new(0.0, 36.0)), (Nerissa, Vec2::new(-60.0, -94.0)), (Morvath, Vec2::new(12.0, -238.0))],
        par: 24.0 * 60.0,
        lore: "Unter den Klippen der Brandküste lagern Dornhals' Schmuggler in einer alten Grotte, was sie für den Rußkult anlanden. Doch weiter unten, wo das Meer durch den Fels drückt, sitzt Ulmgar, der Ertrunkene König. Seit die Glut ihn nicht mehr am Grund hält, gehorcht ihm die Flut.",
        seed: 0,
    },
    // ---------------------------------------------------------------- a dwarves' forge
    DungeonDef {
        id: DungeonId::Forge,
        name: "Die Schlackenesse",
        zone: "Schlackenöde",
        levels: (18, 21),
        theme: Theme::Forge,
        entrance: Vec2::new(296.0, 236.0),
        origin: Vec3::new(2800.0, 0.0, 0.0),
        rooms: &[
            r(-3, 34, 3, 40),
            r(-1, 29, 1, 34),
            r(-8, 17, 8, 29),
            r(-14, 21, -8, 23),
            rk(-22, 15, -14, 27, RoomKind::Forge),
            r(8, 21, 14, 23),
            rk(14, 17, 22, 27, RoomKind::Forge),
            r(-1, 12, 1, 17),
            rk(-8, 0, 8, 12, RoomKind::Armory),
            r(-1, -6, 1, 0),
            rk(-12, -16, 12, -6, RoomKind::Forge),
            r(-16, -14, -12, -12),
            rk(-28, -24, -16, -8, RoomKind::Forge),
            r(6, -22, 8, -16),
            rk(2, -36, 14, -22, RoomKind::Hall),
            r(7, -42, 9, -36),
            rk(0, -54, 16, -42, RoomKind::Armory),
            r(7, -60, 9, -54),
            rk(-2, -76, 20, -60, RoomKind::Forge),
        ],
        start: Vec2::new(0.0, 150.0),
        packs: &[
            p(-16.0, 104.0, &[(AshCultist, 2), (AshBrute, 1)]),
            p(16.0, 100.0, &[(Glutling, 3)]),
            pe(0.0, 80.0, &[(AshBrute, 2)], AshBrute, "Schürmeister Kroll", EliteKind::Cleave),
            p(-72.0, 96.0, &[(AshCultist, 2), (Glutling, 1)]),
            pe(-72.0, 72.0, &[(Scorpion, 2)], AshCultist, "Rußweberin Tilda", EliteKind::Mender),
            rare(72.0, 88.0, &[(Glutling, 2)], Glutling, "Der Sinterbrocken", EliteKind::Nova),
            p(0.0, 40.0, &[(AshCultist, 2)]),
            p(-28.0, -34.0, &[(Glutling, 2), (AshBrute, 1)]),
            pe(28.0, -52.0, &[(AshCultist, 2)], AshCultist, "Rußprediger Onno", EliteKind::Shielder),
            p(0.0, -44.0, &[(Scorpion, 3)]),
            p(32.0, -100.0, &[(AshBrute, 2), (AshCultist, 1)]),
            pe(32.0, -132.0, &[(Glutling, 2)], Glutling, "Zunderauge", EliteKind::Nova),
            p(20.0, -182.0, &[(Scorpion, 2), (AshCultist, 1)]),
            pe(44.0, -202.0, &[(AshBrute, 2)], AshBrute, "Hammerwart Bolko", EliteKind::Warcry),
            p(36.0, -250.0, &[(AshCultist, 2), (Glutling, 1)]),
        ],
        bosses: &[(Ferrox, Vec2::new(0.0, 16.0)), (Kor, Vec2::new(-88.0, -68.0)), (Ignivar, Vec2::new(36.0, -282.0))],
        par: 26.0 * 60.0,
        lore: "Tief im Berg unter Schlackenfeste liegt die erste Esse der Zwerge, an der die Feste einst ihre Glut entzündete. Die Rußigen halten sie besetzt und lassen dort Hacken und Klingen schmieden. Ganz unten brennt Lohvar, der Erste Funke, und ihn wollen sie mit hinabnehmen.",
        seed: 0,
    },
    // ---------------------------------------------------------------- an ice cave
    DungeonDef {
        id: DungeonId::Frost,
        name: "Die Frostkernkaverne",
        zone: "Eiszacken",
        levels: (22, 25),
        theme: Theme::Frost,
        entrance: Vec2::new(258.0, -268.0),
        origin: Vec3::new(3200.0, 0.0, 0.0),
        rooms: &[
            r(-3, 34, 3, 40),
            r(-1, 28, 1, 34),
            rk(-7, 18, 7, 28, RoomKind::Crystal),
            r(7, 22, 12, 24),
            r(12, 16, 20, 28),
            r(-1, 13, 1, 18),
            r(-6, 1, 6, 13),
            r(-12, 5, -6, 7),
            rk(-24, -6, -12, 10, RoomKind::Crystal),
            r(-32, -2, -24, 6),
            r(-19, -12, -17, -6),
            rk(-26, -26, -10, -12, RoomKind::Crystal),
            r(-10, -22, -2, -20),
            r(-2, -32, 8, -14),
            r(2, -38, 4, -32),
            rk(-6, -50, 12, -38, RoomKind::Crystal),
            r(2, -56, 4, -50),
            rk(-6, -72, 12, -56, RoomKind::Crystal),
        ],
        start: Vec2::new(0.0, 150.0),
        packs: &[
            p(-12.0, 100.0, &[(FrostWolf, 3)]),
            p(12.0, 98.0, &[(IceWraith, 2)]),
            pe(0.0, 80.0, &[(FrostWolf, 2)], FrostWolf, "Leitwolf Firnfang", EliteKind::Warcry),
            p(64.0, 98.0, &[(FrostWolf, 2)]),
            pe(64.0, 74.0, &[(IceWraith, 2)], IceWraith, "Reifspinnerin Isgard", EliteKind::Mender),
            p(0.0, 44.0, &[(FrostTroll, 1), (IceWraith, 1)]),
            p(-72.0, 28.0, &[(FrostTroll, 1), (IceWraith, 1)]),
            p(-64.0, 4.0, &[(FrostWolf, 3)]),
            pe(-80.0, -12.0, &[(IceWraith, 2)], FrostTroll, "Schollenbrecher Sverk", EliteKind::Cleave),
            rare(-112.0, 8.0, &[(FrostWolf, 2)], Yeti, "Der Firnwüterich", EliteKind::Nova),
            p(12.0, -68.0, &[(FrostTroll, 2)]),
            pe(12.0, -112.0, &[(IceWraith, 1), (FrostWolf, 2)], IceWraith, "Kaltlichthüterin", EliteKind::Shielder),
            p(0.0, -164.0, &[(Yeti, 1), (FrostWolf, 2)]),
            p(30.0, -188.0, &[(FrostTroll, 1), (IceWraith, 1)]),
            p(12.0, -232.0, &[(IceWraith, 2), (FrostWolf, 1)]),
        ],
        bosses: &[(Hrimgar, Vec2::new(0.0, 20.0)), (Ylva, Vec2::new(-72.0, -80.0)), (Skarn, Vec2::new(12.0, -264.0))],
        par: 25.0 * 60.0,
        lore: "Unter dem Gletscher von Weißwacht liegt eine Kaverne, in die keine Glut mehr reicht. Seit Hjelva fiel, sammelt sich dort die Kälte, und König Hrodvar, der auf seinem Thron erfror, hält wieder Hof.",
        seed: 0,
    },
    // ---------------------------------------------------------------- a castle
    DungeonDef {
        id: DungeonId::Veil,
        name: "Die Qualmfeste",
        zone: "Rauchmoor",
        levels: (27, 30),
        theme: Theme::Castle,
        entrance: Vec2::new(640.0, -118.0),
        origin: Vec3::new(3600.0, 0.0, 0.0),
        rooms: &[
            r(-3, 36, 3, 42),
            r(-1, 32, 1, 36),
            rk(-10, 18, 10, 32, RoomKind::Hall),
            r(-15, 23, -10, 25),
            rk(-25, 18, -15, 30, RoomKind::Barracks),
            r(10, 23, 15, 25),
            rk(15, 18, 25, 30, RoomKind::Armory),
            r(-1, 14, 1, 18),
            rk(-9, 2, 9, 14, RoomKind::Dining),
            r(-14, 6, -9, 8),
            rk(-24, 0, -14, 14, RoomKind::Tower),
            r(-1, -4, 1, 2),
            r(-1, -14, 1, -4),
            rk(-10, -24, 10, -14, RoomKind::Cells),
            rk(-8, -38, 8, -24, RoomKind::Cells),
            r(10, -20, 16, -18),
            rk(16, -28, 26, -12, RoomKind::Library),
            r(19, -34, 21, -28),
            rk(14, -46, 28, -34, RoomKind::Chapel),
            r(19, -52, 21, -46),
            rk(10, -72, 30, -52, RoomKind::Throne),
        ],
        start: Vec2::new(0.0, 160.0),
        packs: &[
            p(-24.0, 114.0, &[(VeilKnight, 2)]),
            p(24.0, 114.0, &[(Ghoul, 3)]),
            p(-22.0, 84.0, &[(VeilCaster, 2), (MoorWisp, 1)]),
            pe(22.0, 84.0, &[(VeilKnight, 1), (VeilCaster, 1)], VeilKnight, "Fallgattervogt Gerbod", EliteKind::Warcry),
            p(-80.0, 108.0, &[(VeilKnight, 2)]),
            pe(-80.0, 84.0, &[(Ghoul, 2)], VeilKnight, "Rüstmeister Wigand", EliteKind::Cleave),
            rare(80.0, 96.0, &[(VeilKnight, 1)], VeilKnight, "Der Waffenmeister des Rußes", EliteKind::Cleave),
            p(-20.0, 44.0, &[(VeilCaster, 2)]),
            p(20.0, 44.0, &[(Ghoul, 3)]),
            pe(0.0, 22.0, &[(VeilKnight, 2)], VeilCaster, "Truchsess Lambrecht", EliteKind::Mender),
            p(-76.0, 46.0, &[(BogWitch, 1), (Ghoul, 1)]),
            p(-24.0, -66.0, &[(Ghoul, 3)]),
            pe(24.0, -86.0, &[(Ghoul, 2)], Ghoul, "Verlieswart Nagrich", EliteKind::Cleave),
            p(84.0, -58.0, &[(VeilCaster, 2)]),
            pe(84.0, -98.0, &[(VeilCaster, 1), (MoorWisp, 2)], VeilCaster, "Schriftenhüterin Gesa", EliteKind::Shielder),
            p(72.0, -146.0, &[(VeilKnight, 2)]),
            pe(98.0, -172.0, &[(VeilCaster, 1)], BogWitch, "Rußpriesterin Ysra", EliteKind::Mender),
            p(80.0, -218.0, &[(VeilKnight, 2), (VeilCaster, 1)]),
        ],
        bosses: &[(Grauna, Vec2::new(-76.0, 22.0)), (Brak, Vec2::new(0.0, -128.0)), (Morwen, Vec2::new(80.0, -256.0))],
        par: 28.0 * 60.0,
        lore: "Wo das Rauchmoor am tiefsten ist, steht die Qualmfeste. Hier stapelt der Rußkult, was er dem Land genommen hat: Saatgut, Glocken, Schmiedeeisen, das Silber ganzer Dörfer. Ritter, Hexen und Ghule bewachen es, und Rußfürstin Mirvane will alles der Glut hinterherwerfen.",
        seed: 0,
    },
];

pub fn def(id: DungeonId) -> &'static DungeonDef {
    DUNGEONS.iter().find(|d| d.id == id).copied().expect("dungeon def")
}

/// The dungeon whose grounds a place (world xz) lies in.
pub fn at(p: Vec2) -> Option<&'static DungeonDef> {
    if p.x < 2200.0 {
        return None;
    }
    DUNGEONS.iter().find(|d| d.contains(p)).copied()
}

/// How a master is fought (the gate's journal tells it).
pub fn tactics(en: En) -> String {
    if let Some(t) = crate::combat::bosskit::tactics(en) {
        return t;
    }
    match en {
        Grollo => "Weicht dem Axthieb vor ihm und den Pulverfässern aus. Unterbrecht seine Breitseite (Betäubung), sonst trifft sie die ganze Gruppe. Bei halber Gesundheit ruft er Schmuggler.",
        Nerissa => "Bleibt nicht im Frost am Boden stehen. Wenn sie die Tiefe ruft: DICHT zu ihr, nur dort ist es sicher. Unterbrecht den Gesang der Tiefe, sonst heilt sie sich und ruft Ertrunkene.",
        Morvath => "Der Ankerwurf trifft in einer Linie – zur Seite! Vor der Flut weit weglaufen. Unterbrecht den Ruf der Tiefe. Unter 20 % tobt er.",
        Ferrox => "Der Hammerschlag vor ihm wirft zurück. Meidet die glühenden Kohlen. Unterbrecht das Anheizen der Esse, sonst schlägt er für den Rest des Kampfes härter zu.",
        Kor => "Vor der Feuernova weglaufen, den Meteoren ausweichen. Zunderlinge, die zu Zunn strömen, tötet, bevor sie ihn erreichen – jeder heilt ihn.",
        Ignivar => "Meteore und Feuerstrahl ausweichen. Unterbrecht den Urbrand, sonst brennt die ganze Gruppe. Ab 35 % kommt der Feuersturm: dann DICHT zu Lohvar.",
        Hrimgar => "Sein Schlag wirft zurück, Eisbrocken fallen um sein Ziel. Unterbrecht das Erdbeben, sonst werden alle betäubt. Unter 30 % rast er.",
        Ylva => "Raus aus dem Schneesturm am Boden, vor dem Seelensturm weit weg. Unterbrecht die Seelenfessel, sonst frieren zwei von Euch ein. Ihre Firngeister schnell töten.",
        Skarn => "Ewiger Winter: DICHT zum König, dort ist es warm. Der Hieb vor ihm trifft hart. Unterbrecht den Ruf des Throns (Heilung und Krieger).",
        Grauna => "Bei 70 % und 35 % wird sie unverwundbar: zerstört ihre Fluchgeister. Raus aus den Flüchen am Boden. Unterbrecht die Fluchwelle.",
        Brak => "Er nimmt immer wieder jemanden ins Visier – wer es ist, läuft weg, die anderen schlagen zu. Weicht Haken und Hieb aus. Unter 30 % rast er.",
        Morwen => "Raus aus den Schattensplittern, zur Seite vor dem Riss. Unterbrecht das Lied des Rußes. Unter 25 % kommt die Finsternis: sucht Schutz in den Glutlichtern!",
        _ => "",
    }
    .to_string()
}

/// The dungeon whose master this is.
pub fn of_boss(en: En) -> Option<(&'static DungeonDef, usize)> {
    DUNGEONS.iter().find_map(|d| d.boss_index(en).map(|i| (*d, i)))
}

// ==================================================================== the halls raised from plans

/// The plan of a hall: where it lies, what kind it is, who lives in it; its rooms are laid out from it.
pub struct HallPlan {
    pub id: DungeonId,
    pub name: &'static str,
    pub zone: &'static str,
    pub levels: (u32, u32),
    pub theme: Theme,
    pub entrance: Vec2,
    /// halls along the way down (the last is the third master's)
    pub steps: u32,
    /// the foes of its packs
    pub roster: &'static [En],
    /// the pack leaders: who, their names, their ways
    pub elites: &'static [(En, &'static str, EliteKind)],
    /// the rare master of a side room
    pub rare: (En, &'static str, EliteKind),
    /// its masters: three, or more for the throne of the void (the last in the great hall at the end)
    pub bosses: &'static [En],
    pub lore: &'static str,
}

/// What the halls of a theme are, along the way, off to the side, and at the end.
fn room_kinds(t: Theme) -> (&'static [RoomKind], RoomKind, RoomKind) {
    use RoomKind::*;
    match t {
        Theme::Burrow => (&[Hall, Pool, Hall], Hall, Hall),
        Theme::Crypt => (&[Cells, Chapel, Library, Hall], Tower, Chapel),
        Theme::Lair => (&[Forge, Hall, Crystal], Hall, Forge),
        Theme::Temple => (&[Hall, Library, Crystal, Chapel], Tower, Throne),
        Theme::IceHall => (&[Hall, Crystal, Barracks, Armory], Tower, Throne),
        Theme::Castle => (&[Hall, Barracks, Armory, Dining, Library, Cells], Tower, Throne),
        Theme::Grotto => (&[Pool, Hall], Hall, Pool),
        Theme::Forge => (&[Forge, Armory, Hall], Forge, Forge),
        Theme::Frost => (&[Crystal, Hall], Crystal, Crystal),
    }
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// The seed a hall is laid out with when the game starts (the same each time, for the tests and the gates); every
/// visit lays it out anew with a seed of its own (`reroll`).
pub fn first_seed(id: DungeonId) -> u64 {
    0x5eed_0000 + id as u64 * 7919
}

/// Lay out a hall from its plan, with the seed of this visit (Emberdawn: no two visits alike). Down from the
/// entrance, a passage and a hall at a time: passages that run straight or bend aside, halls of many shapes (plain,
/// with a wing, a cross), wandering left and right; branches off the halls, on either side and sometimes two rooms
/// deep, which hold the rare master, the masters met on the way and packs of their own; the last master in the great
/// hall at the end. Packs are many and large, as in the old games of the kind: three to five in a hall, one in a long
/// passage, each of four to seven foes.
pub fn raise(s: &HallPlan, index: usize) -> DungeonDef {
    raise_seeded(s, index, first_seed(s.id))
}

pub fn raise_seeded(s: &HallPlan, index: usize, seed: u64) -> DungeonDef {
    let mut rng = crate::util::Rng::new(seed);
    // (the first numbers of a seed differing in its low bits alone come out alike: stir it first)
    for _ in 0..4 {
        rng.next_u32();
    }
    let (kinds, side_kind, last_kind) = room_kinds(s.theme);
    let mut rooms: Vec<Room> = vec![r(-3, 34, 3, 40)];
    let mut packs: Vec<Pack> = Vec::new();
    let mut bosses: Vec<(En, Vec2)> = s.bosses.iter().map(|b| (*b, Vec2::ZERO)).collect();
    let nb = s.bosses.len() as i32;
    // (as many halls as the plan wants, give or take one, but never more than fit down to the end of the grounds)
    let steps = (s.steps as i32 + rng.int(-1, 1)).clamp(4, 6).max(nb - 1).min(7);
    let first_master = (steps / 3).max(1);
    let second_master = ((2 * steps) / 3).max(first_master + 1).min(steps - 2);
    let masters: Vec<(i32, bool)> = if nb == 3 {
        vec![(first_master, rng.chance(0.4)), (second_master, true)]
    } else {
        (0..nb - 1).map(|k| (((k + 1) * steps / nb).clamp(1, steps - 2), k % 2 == 1)).collect()
    };
    let main_master = |step: i32| masters.iter().position(|m| m.0 == step && !m.1);
    let side_master = |step: i32| masters.iter().position(|m| m.0 == step && m.1);
    let mut rare_laid = false;
    let mut elite = 0usize;
    let mut roster_at = rng.int(0, s.roster.len() as i32 - 1) as usize;
    // (a pack of two kinds from the roster: four to seven foes, more deeper down)
    let mut mobs = |step: i32, rng: &mut crate::util::Rng| -> &'static [(En, u32)] {
        let a = s.roster[roster_at % s.roster.len()];
        let b = s.roster[(roster_at + 1 + rng.int(0, 2) as usize) % s.roster.len()];
        roster_at += 1 + rng.int(0, 1) as usize;
        let deep = (step >= steps / 2) as u32;
        let n = 3 + deep + rng.int(0, 2) as u32;
        if a == b {
            leak(vec![(a, n + 1)])
        } else {
            leak(vec![(a, n), (b, 1 + rng.int(0, 1) as u32)])
        }
    };
    // a place for a pack in a room (local metres), kept off its walls
    let spot = |room: &Room, rng: &mut crate::util::Rng| -> Vec2 {
        let c = room.centre();
        let h = room.size() * 0.5 - Vec2::splat(5.0);
        c + Vec2::new(rng.range(-1.0, 1.0) * h.x.max(0.0), rng.range(-1.0, 1.0) * h.y.max(0.0))
    };
    let clamp_x = |x0: i32, w: i32| x0.clamp(-45, 45 - w);
    let (mut cx, mut z) = (rng.int(-2, 2), 34i32);
    for step in 0..steps {
        let last = step == steps - 1;
        // ---- a passage down: straight, or bending aside first
        if !last && step > 0 && rng.chance(0.45) {
            let dx = rng.int(5, 12) * if rng.chance(0.5) { -1 } else { 1 };
            let nx = (cx + dx).clamp(-30, 30);
            let (a, b) = if nx < cx { (nx - 1, cx + 1) } else { (cx - 1, nx + 1) };
            rooms.push(r(cx - 1, z - 2, cx + 1, z));
            rooms.push(r(a, z - 4, b, z - 2));
            z -= 4;
            cx = nx;
            if (b - a) >= 10 && rng.chance(0.5) {
                let at = Vec2::new((a + b) as f32 * 2.0, (z + 1) as f32 * 4.0);
                packs.push(p(at.x, at.y, mobs(step, &mut rng)));
            }
        }
        let clen = rng.int(2, 4);
        rooms.push(r(cx - 1, z - clen, cx + 1, z));
        z -= clen;
        // ---- the hall
        let w = if last { 18 } else { 10 + 2 * rng.int(0, 3) };
        let l = if last { 15 } else { 8 + 2 * rng.int(0, 2) };
        let x0 = clamp_x(cx - w / 2 + rng.int(-(w / 2 - 2), w / 2 - 2), w);
        let kind = if last { last_kind } else { kinds[(step as usize + index + rng.int(0, 3) as usize) % kinds.len()] };
        let hall = rk(x0, z - l, x0 + w, z, kind);
        rooms.push(hall);
        // (a wing on one side, or a cross through the middle: not every hall a box)
        if !last && rng.chance(0.45) {
            let wl = l / 2 + rng.int(0, 1);
            let ww = rng.int(3, 5);
            let zc = z - l / 2;
            if rng.chance(0.5) {
                let left = rng.chance(0.5) && x0 - ww > -45 || x0 + w + ww > 45;
                let (a, b) = if left { (x0 - ww, x0) } else { (x0 + w, x0 + w + ww) };
                rooms.push(rk(a, zc - wl / 2 - 1, b, zc + wl / 2 + 1, kind));
            } else {
                let bar = rng.int(2, 3);
                rooms.push(rk(clamp_x(x0 - 3, w + 6), zc - bar, clamp_x(x0 - 3, w + 6) + w + 6, zc + bar, kind));
            }
        }
        let c = hall.centre();
        let half = hall.size() * 0.5;
        if last {
            bosses[nb as usize - 1].1 = c + Vec2::new(0.0, -half.y * 0.25);
            packs.push(p(c.x - half.x * 0.45, c.y + half.y * 0.45, mobs(step, &mut rng)));
            packs.push(p(c.x + half.x * 0.45, c.y + half.y * 0.45, mobs(step, &mut rng)));
        } else if let Some(k) = main_master(step) {
            bosses[k].1 = c;
            packs.push(p(c.x - half.x * 0.5, c.y + half.y * 0.5, mobs(step, &mut rng)));
        } else {
            let n = if w * l >= 160 { 4 + rng.int(0, 1) } else { 3 };
            let mut laid: Vec<Vec2> = Vec::new();
            for k in 0..n {
                // (spread out: a pack not on another's heels)
                let mut at = spot(&hall, &mut rng);
                for _ in 0..8 {
                    if laid.iter().all(|o| o.distance(at) > 9.0) {
                        break;
                    }
                    at = spot(&hall, &mut rng);
                }
                laid.push(at);
                if k == 1 && !s.elites.is_empty() {
                    let (en, name, kind) = s.elites[elite % s.elites.len()];
                    elite += 1;
                    packs.push(pe(at.x, at.y, mobs(step, &mut rng), en, name, kind));
                } else {
                    packs.push(p(at.x, at.y, mobs(step, &mut rng)));
                }
            }
        }
        // ---- branches off the hall: one, sometimes one each side; two rooms deep now and then
        if !last && step >= 1 {
            let both = rng.chance(0.35);
            let first_left = rng.chance(0.5);
            for side in 0..(1 + both as i32) {
                let left = (side == 0) == first_left;
                let zc = z - l / 2 + rng.int(-(l / 2 - 2), l / 2 - 2);
                let slen = rng.int(3, 5);
                let sw = 8 + 2 * rng.int(0, 1);
                let fits = if left { x0 - slen - sw > -46 } else { x0 + w + slen + sw < 46 };
                if !fits {
                    continue;
                }
                let (sx0, sx1) = if left {
                    rooms.push(r(x0 - slen, zc - 1, x0, zc + 1));
                    (x0 - slen - sw, x0 - slen)
                } else {
                    rooms.push(r(x0 + w, zc - 1, x0 + w + slen, zc + 1));
                    (x0 + w + slen, x0 + w + slen + sw)
                };
                let sh = 3 + rng.int(0, 1);
                let side_room = rk(sx0, zc - sh, sx1, zc + sh, side_kind);
                rooms.push(side_room);
                let sc = side_room.centre();
                // (the first branch that fits takes the master; Emberdawn 3.0: before, only the first side, and when
                // that one did not fit the master stood in the rock)
                if let Some(k) = side_master(step).filter(|k| bosses[*k].1 == Vec2::ZERO) {
                    bosses[k].1 = sc;
                } else if !rare_laid {
                    rare_laid = true;
                    let (en, name, kind) = s.rare;
                    packs.push(rare(sc.x, sc.y, mobs(step, &mut rng), en, name, kind));
                } else {
                    packs.push(p(sc.x, sc.y, mobs(step, &mut rng)));
                }
                // (a room beyond, up or down from the first, now and then: a dead end with a pack of its own)
                if rng.chance(0.4) {
                    let up = rng.chance(0.5);
                    let (bx0, bx1) = (sx0 + 1, sx1 - 1);
                    let mid = (bx0 + bx1) / 2;
                    let (cz0, cz1, rz0, rz1) = if up { (zc + sh, zc + sh + 3, zc + sh + 3, zc + sh + 9) } else { (zc - sh - 3, zc - sh, zc - sh - 9, zc - sh - 3) };
                    if rz0 > -84 && rz1 < 49 {
                        rooms.push(r(mid - 1, cz0, mid + 1, cz1));
                        let beyond = rk(bx0, rz0, bx1, rz1, side_kind);
                        rooms.push(beyond);
                        let bc = beyond.centre();
                        packs.push(p(bc.x, bc.y, mobs(step, &mut rng)));
                    }
                }
            }
        }
        // (no branch fitted for a master meant for one: they wait in the hall itself)
        if let Some(k) = side_master(step).filter(|k| bosses[*k].1 == Vec2::ZERO) {
            bosses[k].1 = c;
        }
        z -= l;
        // the next passage leaves from somewhere along the bottom of the hall
        // (Emberdawn 3.0: a hall far out at the side has no cell inside ±24; the passage then leaves from its inner
        // edge, never from beside it, which cut the rest of the hall off now and then)
        let (lo, hi) = ((x0 + 2).max(-24), (x0 + w - 2).min(24));
        cx = if lo <= hi { rng.int(lo, hi) } else if x0 < 0 { x0 + w - 2 } else { x0 + 2 };
    }
    DungeonDef {
        id: s.id,
        name: s.name,
        zone: s.zone,
        levels: s.levels,
        theme: s.theme,
        entrance: s.entrance,
        origin: Vec3::new(2400.0 + 400.0 * (index % 4) as f32, 0.0, 700.0 * (1 + index / 4) as f32),
        rooms: leak(rooms),
        start: Vec2::new(0.0, 150.0),
        packs: leak(packs),
        bosses: leak(bosses),
        par: (16 + 2 * s.steps) as f32 * 60.0,
        lore: s.lore,
        seed,
    }
}

/// Lay a hall out anew for a visit (the halls built by hand stay as they are). Returns the new plan; `def` and `at`
/// give it from now on.
pub fn reroll(id: DungeonId, seed: u64) -> &'static DungeonDef {
    let Some(i) = PLANS.iter().position(|p| p.id == id) else { return def(id) };
    let fresh: &'static DungeonDef = Box::leak(Box::new(raise_seeded(&PLANS[i], i, seed)));
    let mut table = DUNGEONS.0.write().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<&'static DungeonDef> = table.to_vec();
    if let Some(slot) = v.iter_mut().find(|d| d.id == id) {
        *slot = fresh;
    }
    *table = Box::leak(v.into_boxed_slice());
    fresh
}

use EliteKind::*;

pub static PLANS: [HallPlan; 34] = [
    HallPlan {
        id: DungeonId::WolfDen, name: "Die Heulbaue", zone: "Glimmtal", levels: (4, 6), theme: Theme::Burrow, entrance: Vec2::new(-296.0, 56.0), steps: 4,
        roster: &[Wolf, Mudling, Boar, MudShaman],
        elites: &[(Wolf, "Schrammfell", Warcry), (MudShaman, "Brackrufer Glupp", Mender)],
        rare: (Boar, "Der Wühlkeiler", Cleave),
        bosses: &[Knurrzahn, Bubbel, Graumaehne],
        lore: "Unter dem Wolfshain graben die Wölfe seit Generationen ihre Baue. Seit Asche aus dem Boden quillt, tragen sie ihre Beute hinab und rühren sie nicht an. Unten liegt Rußmähne, die Rudelmutter, hoch wie ein Kalb, und Schlammlinge dienen ihr wie Hunde.",
    },
    HallPlan {
        id: DungeonId::MillCrypt, name: "Die Mahlsteingruft", zone: "Glimmtal", levels: (2, 4), theme: Theme::Crypt, entrance: Vec2::new(-24.0, 256.0), steps: 4,
        roster: &[SkelMinion, Slime, SkelWarrior, GrottoBat],
        elites: &[(SkelWarrior, "Markdrescher", Cleave), (SkelMage, "Urnenrufer", Mender)],
        rare: (Slime, "Der Kleieglibber", Nova),
        bosses: &[MillerHagen, Grummelbauch, Sackmann],
        lore: "Die alte Mühle am Bach mahlt nicht mehr, seit die Glut absackte und das Korn grau wurde. Nun quillt Asche aus der Gruft der Müllersleute, und keiner liegt mehr, wie er soll. Zwischen ihnen geht einer um, den niemand begraben hat: Im Dorf nennt man ihn den Sackschlepper.",
    },
    HallPlan {
        id: DungeonId::WebMaw, name: "Der Gespinstschlund", zone: "Rußwald", levels: (8, 10), theme: Theme::Burrow, entrance: Vec2::new(-56.0, -200.0), steps: 5,
        roster: &[Spider, Treant, GrottoBat],
        elites: &[(Spider, "Giftweberin Tzarra", Nova), (Treant, "Morschast", Cleave)],
        rare: (Spider, "Die Fadenlauerin", Warcry),
        bosses: &[Krix, Moosbart, Zyrra],
        lore: "Wo der Rußwald am dichtesten ist, öffnet sich der Boden zu einem Schlund voller Seide. Unten ist es warm vom Ruß, und im Warmen brütet Nesska, Königin des Schlunds. Jedes Jahr kriecht Größeres herauf.",
    },
    HallPlan {
        id: DungeonId::RobberKeep, name: "Die Raubritterfeste", zone: "Rußwald", levels: (9, 11), theme: Theme::Castle, entrance: Vec2::new(-40.0, -480.0), steps: 5,
        roster: &[Bandit, BanditArcher, Acolyte],
        elites: &[(Bandit, "Rottmeister Brask", Warcry), (BanditArcher, "Bolzenschützin Jorid", Shielder), (Acolyte, "Rußbote Ansgar", Mender)],
        rare: (Bandit, "Der Schlüsselknecht", Cleave),
        bosses: &[Gunther, Ysme, Ottokar],
        lore: "Kaum war die Wache aus der Grenzfeste im Norden des Waldes abgezogen, saß Radbod darin und hieß sich Baron. Er plündert die Nordstraße, und wen er lebend fängt, verkauft er den Rußigen für ihre Gruben.",
    },
    HallPlan {
        id: DungeonId::TideCatacombs, name: "Die Tidenkatakomben", zone: "Brandküste", levels: (12, 14), theme: Theme::Crypt, entrance: Vec2::new(-632.0, -168.0), steps: 5,
        roster: &[Drowned, Crab, SeaWitch, Smuggler],
        elites: &[(SeaWitch, "Brandungssängerin Nehle", Mender), (Drowned, "Decksknecht Spant", Cleave)],
        rare: (Crab, "Der Ebbenknacker", Nova),
        bosses: &[Edgar, Muschelhexe, Salzbart],
        lore: "Unter dem alten Leuchtturm begruben die Küstenleute ihre Seefahrer, und bei Springflut läuft das Meer durch die Gänge. Seit die Glut zu tief liegt, pfeift Kapitän Krustenbart die Toten Nacht für Nacht aus den Nischen wie zur Ausfahrt.",
    },
    HallPlan {
        id: DungeonId::MagmaMaw, name: "Der Schmelzschlund", zone: "Schlackenöde", levels: (16, 18), theme: Theme::Lair, entrance: Vec2::new(240.0, 48.0), steps: 5,
        roster: &[Glutling, Scorpion, AshCultist, AshBrute],
        elites: &[(AshBrute, "Schlotbrecher", Warcry), (AshCultist, "Aschensalberin Odla", Mender)],
        rare: (Scorpion, "Der Sengschwanz", Nova),
        bosses: &[Brosk, Ssarak, Vulkanherz],
        lore: "Ein Riss in der Schlackenöde, aus dem es Tag und Nacht glüht. Die Rußigen nennen ihn den Mund der Glut und stoßen Gefangene hinein. Unten schlägt nun ein Klumpen Glut: das Schlotherz. Jedes Opfer reißt die Öde weiter auf.",
    },
    HallPlan {
        id: DungeonId::GlacierKeep, name: "Die Firnfeste", zone: "Eiszacken", levels: (21, 23), theme: Theme::IceHall, entrance: Vec2::new(24.0, -304.0), steps: 5,
        roster: &[FrostWolf, IceWraith, FrostTroll, Yeti],
        elites: &[(FrostTroll, "Zapfenfaust", Cleave), (IceWraith, "Raureifhauch", Shielder)],
        rare: (Yeti, "Der bleiche Brüller", Nova),
        bosses: &[Hrothgar, Sigrun, Fjalar],
        lore: "Die Halle der alten Frostjarle, halb vom Gletscher verschluckt. Eisjarl Isbrand hat sie bezogen und den Riesen Skjeldur aus dem Eis gehauen. Mit jedem seiner Schritte kriecht der Gletscher talwärts.",
    },
    HallPlan {
        id: DungeonId::AbbeyCrypt, name: "Die Stiftsgruft", zone: "Rauchmoor", levels: (25, 27), theme: Theme::Crypt, entrance: Vec2::new(568.0, 112.0), steps: 5,
        roster: &[Ghoul, BogWitch, MoorWisp, BogLurker],
        elites: &[(Ghoul, "Aasschlinger", Cleave), (BogWitch, "Schwester Wibke", Mender)],
        rare: (MoorWisp, "Das Nachtlicht der Priorin", Nova),
        bosses: &[Kadaver, Glockenwaechterin, Morgane],
        lore: "Unter der im Moor versunkenen Abtei liegen die Grüfte der Schwestern. Als ihre Flamme kleiner wurde, ließ Äbtissin Hildrun graben, der Glut hinterher, und fand nur Ruß. Seither schlägt unten eine Glocke, an der kein Seil mehr hängt, und die Schwestern folgen ihr herauf.",
    },
    HallPlan {
        id: DungeonId::GoblinWarrens, name: "Die Scharthauerbaue", zone: "Funkensteppe", levels: (30, 32), theme: Theme::Burrow, entrance: Vec2::new(-136.0, -776.0), steps: 5,
        roster: &[Goblin, GoblinShaman, SteppeBoar, Raptor],
        elites: &[(Goblin, "Obermotz Zwack", Warcry), (GoblinShaman, "Zündelhexer Pfiff", Mender)],
        rare: (SteppeBoar, "Schartenzahn", Cleave),
        bosses: &[Grok, Ixxi, Krummzahn],
        lore: "Unter der Steppe haben die Scharthauer-Goblins ein Labyrinth gegraben, voller Raubgut, Pulver und Raptoren. Ganz unten schluckt ihr Häuptling jeden Glutstein, den der Funkenflug übrig ließ. Vor dem ersten Schnee will er Funkenwacht.",
    },
    HallPlan {
        id: DungeonId::TrollBarrow, name: "Das Trollkönigsgrab", zone: "Funkensteppe", levels: (32, 33), theme: Theme::Crypt, entrance: Vec2::new(-8.0, -584.0), steps: 5,
        roster: &[HillTroll, SkelWarrior, SkelArcher],
        elites: &[(HillTroll, "Kieselkauer", Cleave), (SkelMage, "Kuppenrufer", Mender)],
        rare: (HillTroll, "Der Moosgreis", Warcry),
        bosses: &[Ulf, Knochenseherin, Hrungnir],
        lore: "Ein Hügel am Hals der Steppe, der keiner ist: das Grab der alten Trollkönige. Ohne die Glut bleibt kein Toter liegen, und Trollkönig Dolgrund geht wieder um, mit seinen Knochenwächtern.",
    },
    HallPlan {
        id: DungeonId::RootTemple, name: "Der Lianentempel", zone: "Dampfwildnis", levels: (33, 34), theme: Theme::Temple, entrance: Vec2::new(-136.0, 768.0), steps: 5,
        roster: &[Dryad, Strangler, JungleToad],
        elites: &[(Strangler, "Drosselfürst", Cleave), (Dryad, "Doldenhüterin", Mender)],
        rare: (JungleToad, "Die Warzenamme", Nova),
        bosses: &[Xoc, Bluetenpriesterin, ErsterBaum],
        lore: "Ein Tempel aus hellem Stein, von Wurzeln gesprengt und wieder zusammengehalten. Mittendrin wächst der Ahnenbaum. Seit ein Funke in die Wildnis fiel, drängt jede Wurzel zu ihm hin, und die Dryaden nennen ihn Vater.",
    },
    HallPlan {
        id: DungeonId::BatGrotto, name: "Die Schwirrgrotte", zone: "Dampfwildnis", levels: (34, 35), theme: Theme::Burrow, entrance: Vec2::new(-64.0, 680.0), steps: 5,
        roster: &[GrottoBat, JungleSpider, JungleToad],
        elites: &[(JungleSpider, "Farnweberin", Nova), (GrottoBat, "Dunsthuscher", Warcry)],
        rare: (JungleSpider, "Die Greise Weberin", Cleave),
        bosses: &[Schreihals, Shaal, Hoehlenschlund],
        lore: "Wenn es dämmert, steigt aus der Grotte am Rand der Wildnis eine Wolke aus Flügeln und fällt über die Felder her. Sie flieht vor dem Grottenrachen, der sich tief drinnen durch den Fels wühlt, der Wärme nach.",
    },
    HallPlan {
        id: DungeonId::GlassPalace, name: "Der Scherbenpalast", zone: "Sengwüste", levels: (35, 36), theme: Theme::Temple, entrance: Vec2::new(136.0, 776.0), steps: 5,
        roster: &[DesertGhoul, GlassScorpion, Centipede],
        elites: &[(DesertGhoul, "Sengfürst", Cleave), (GlassScorpion, "Blendstachel", Shielder)],
        rare: (Centipede, "Der Vielbeiner", Nova),
        bosses: &[Quartz, Sandprophetin, Scherbensultan],
        lore: "Hier lagen die alten Sultane der Sengwüste begraben. Dann fiel ein Funke, der Palast brannte zu Glas, und nun hält dort wieder einer Hof: der Bruchglassultan, aus Scherben gefügt. Seine Dünenruferin holt die Toten aus dem Sand.",
    },
    HallPlan {
        id: DungeonId::WormNest, name: "Das Wühlernest", zone: "Sengwüste", levels: (36, 37), theme: Theme::Burrow, entrance: Vec2::new(96.0, 672.0), steps: 5,
        roster: &[SandWorm, Centipede, GlassScorpion],
        elites: &[(SandWorm, "Dünenpflug", Cleave), (Centipede, "Ätzkiefer", Nova)],
        rare: (GlassScorpion, "Splitterschwanz", Warcry),
        bosses: &[Bohrer, Gelegewaechterin, Wurmmutter],
        lore: "Wo die Karawanen verschwinden, bebt die Wüste von innen. Seit der Funke fiel, ist das Nest unter den Dünen warm wie ein Backofen, und die Wühlermutter legt und legt.",
    },
    HallPlan {
        id: DungeonId::BroodCaves, name: "Die Gelegekammern", zone: "Lindwurmgrat", levels: (38, 39), theme: Theme::Lair, entrance: Vec2::new(128.0, -776.0), steps: 6,
        roster: &[DragonWhelp, FireGolem, AshTroll],
        elites: &[(FireGolem, "Schmelzkern", Nova), (AshTroll, "Schlotfaust", Warcry)],
        rare: (DragonWhelp, "Der Zinnoberzahn", Cleave),
        bosses: &[Kragh, Glutglieder, Schwelgard],
        lore: "Im Bauch des Kamms liegen die Gelege der Drachen, warm gehalten von der Lava. Brandschwinges Schwester Sengrid hütet sie. Seit der Kult ihr Glut zuträgt, schlüpft jede Brut größer als die letzte.",
    },
    HallPlan {
        id: DungeonId::CultKeep, name: "Die Brandfeste des Lindwurms", zone: "Lindwurmgrat", levels: (39, 40), theme: Theme::Castle, entrance: Vec2::new(56.0, -680.0), steps: 6,
        roster: &[DragonCultist, AshTroll, FireGolem, DragonWhelp],
        elites: &[(DragonCultist, "Brandbeter", Mender), (AshTroll, "Pfortenbrecher", Cleave), (DragonCultist, "Schildmaid des Rußes", Shielder)],
        rare: (FireGolem, "Der Nimmerkalte", Nova),
        bosses: &[Branndt, Aschenseherin, Ashkar],
        lore: "Die Festung der Rußadepten am Hang des Kamms. Hier predigt Erzpriester Orvash, die Glut sei gerufen worden, und wer ihr den Weg bereite, verbrenne als Erster und Seligster. Dafür füttert er Brandschwinge mit Funken und Gefangenen.",
    },
    // ================================================================ the Splitterlande
    HallPlan {
        id: DungeonId::CloudTemple, name: "Der Dunsttempel", zone: "Himmelsriss", levels: (41, 43), theme: Theme::Temple, entrance: Vec2::new(941.0, -959.0), steps: 5,
        roster: &[StormSpirit, WindCaller, StormCrow, CloudLion],
        elites: &[(WindCaller, "Donnerpriesterin Hilka", Mender), (CloudLion, "Blitzmähne", Cleave), (StormSpirit, "Wirbelwächter", Shielder)],
        rare: (StormSpirit, "Das Grollen im Dunst", Nova),
        bosses: &[Zephyra, Donnerschwinge, Sturmwaechter],
        lore: "Jenseits des Risses, wo die Wolken am Boden liegen, steht der Dunsttempel. Unter ihm lag ein Splitter des Urfunkens, bis die Windrufer ihn dem Sturm zu fressen gaben. Nun beten sie zu dem, was daraus wurde, und es antwortet ihnen.",
    },
    HallPlan {
        id: DungeonId::StormEyrie, name: "Der Blitzfederhorst", zone: "Himmelsriss", levels: (42, 44), theme: Theme::Grotto, entrance: Vec2::new(961.0, -559.0), steps: 5,
        roster: &[CliffFlyer, StormCrow, SkyRay, CloudLion],
        elites: &[(CliffFlyer, "Gelegehüter Skrie", Warcry), (SkyRay, "Hagelrochen", Shielder)],
        rare: (StormCrow, "Die Rußschwinge", Cleave),
        bosses: &[Kaarr, Aquilon, Gorr],
        lore: "In den Klippen über dem Abgrund nisten die Sturmadler, so groß, dass ihr Schatten ein Haus verdunkelt. Seit das Land abbrach, finden sie keine Beute mehr und holen sich Vieh und Hirten aus Wolkenhorst. Was in ihren Horst getragen wird, kommt nicht wieder heraus.",
    },
    HallPlan {
        id: DungeonId::CraterPits, name: "Die Schlotgruben", zone: "Urglutkessel", levels: (43, 45), theme: Theme::Lair, entrance: Vec2::new(910.0, 698.0), steps: 5,
        roster: &[EmberShaman, LizardHunter, Snapper, TarCroc],
        elites: &[(EmberShaman, "Schwelrufer Tumm", Mender), (TarCroc, "Pechrachen", Cleave)],
        rare: (Clubtail, "Der Schlotkeuler", Nova),
        bosses: &[Lavaschlund, Tokra, Feuerschuppe],
        lore: "Unter dem Vulkan des Kessels haben die Echsenschamanen Gänge in den Fels geschmolzen. Hier blieb beim Absacken ein Rest Glut hängen, und sie füttern den Berg mit Opfern, damit er ihn nicht hergibt. Doch etwas in der Lava hat gelernt, sich zu bewegen.",
    },
    HallPlan {
        id: DungeonId::LizardNest, name: "Das Schuppenkönigsnest", zone: "Urglutkessel", levels: (44, 46), theme: Theme::Burrow, entrance: Vec2::new(961.0, 561.0), steps: 6,
        roster: &[LizardHunter, Snapper, Hornbull, Trumpeter],
        elites: &[(LizardHunter, "Pirschmeister Tzek", Warcry), (Hornbull, "Rammschädel", Cleave), (EmberShaman, "Nestpriester Ssur", Mender)],
        rare: (Plateback, "Der Basaltbuckel", Nova),
        bosses: &[Skrak, Dreihornmatriarchin, Rexxor],
        lore: "Wo die Schuppenjäger ihre Eier legen, herrscht König Zerrfang, älter als jedes Volk des Kessels. Seit der Kessel heißer wird, wächst sein Hunger: Seine Jäger zähmen Dreihörner und Schnapper und treiben sie in seine Höhlen – als Wachen, oder als Futter.",
    },
    HallPlan {
        id: DungeonId::MyceliumBrood, name: "Die Geflechtbrut", zone: "Pilzschlund", levels: (45, 47), theme: Theme::Burrow, entrance: Vec2::new(-959.0, 561.0), steps: 5,
        roster: &[MyceliumAnt, ShellBeetle, Mantis, SporeCultist],
        elites: &[(SporeCultist, "Schimmelmuhme Yrka", Mender), (Mantis, "Sichelarm", Cleave)],
        rare: (ShellBeetle, "Der Sporenpanzer", Nova),
        bosses: &[Panzerbrut, Xithra, Fresser],
        lore: "Die Ameisen des Schlunds graben nicht für sich. Wo die Glut fehlt, wärmt die Fäulnis, und das Myzel hat sich in der Tiefe eine Königin gezüchtet: Myrmeth. Ihre Gänge führen zu dem, was sie füttert: dem Vielfraß, der nie satt wird.",
    },
    HallPlan {
        id: DungeonId::RotGrottoes, name: "Die Trübwassergrotten", zone: "Pilzschlund", levels: (46, 48), theme: Theme::Grotto, entrance: Vec2::new(-920.0, 957.0), steps: 5,
        roster: &[GlowSlug, ChasmKraken, SporeDrake, SporeCultist],
        elites: &[(SporeCultist, "Mulmpriester Dorr", Shielder), (ChasmKraken, "Schachtgreifer", Cleave)],
        rare: (GlowSlug, "Die Trübleuchte", Mender),
        bosses: &[Schleimmaul, Okkra, Mycon],
        lore: "Unter dem Faulwassergrund liegt ein See, der leuchtet. Die Schimmelnovizen halten sein Glimmen für Glut und tauchen ihre Toten hinein, damit sie wiederkehren. Sie kehren wieder. Nur nicht als das, was sie waren.",
    },
    HallPlan {
        id: DungeonId::PrismMines, name: "Die Lichtbruchminen", zone: "Glashain", levels: (47, 49), theme: Theme::Frost, entrance: Vec2::new(-959.0, -559.0), steps: 5,
        roster: &[CrystalGolem, GlassWasp, CrystalWyrmling, PrismWolf],
        elites: &[(CrystalGolem, "Schichtmeister Spat", Warcry), (CrystalWyrmling, "Scherbenbrut", Nova)],
        rare: (CrystalGolem, "Der Ungeschliffene", Cleave),
        bosses: &[Quarzbart, Spiegelgolem, Facettenkoenigin],
        lore: "Glashall wurde reich an diesen Minen. Als die Gärten kahl wurden, gruben die Bergleute tiefer, der Wärme nach, und trafen auf ein Nest aus lebendem Kristall. Die Golems, die sie zum Schutz gebaut hatten, gehorchen nun der Schliffkönigin.",
    },
    HallPlan {
        id: DungeonId::SingingDome, name: "Der Tönende Dom", zone: "Glashain", levels: (48, 50), theme: Theme::IceHall, entrance: Vec2::new(-759.0, -959.0), steps: 6,
        roster: &[PrismWeaver, GlassWeaver, PrismWolf, GlassWasp],
        elites: &[(PrismWeaver, "Stimmführerin Ney", Mender), (PrismKnight, "Hallenritter Edrin", Shielder), (GlassWeaver, "Blendweberin", Nova)],
        rare: (PrismKnight, "Der Schiefe Klang", Cleave),
        bosses: &[Resonanzwaechter, Lyra, Glissar],
        lore: "Der Dom von Glashall war ein Ort der Musik. Sein Kristall klang mit jeder Stimme, die in ihm sang. Seit die Glut von unten an ihm zieht, singt er einen Unterton, der Glas bricht – und Verstand.",
    },
    HallPlan {
        id: DungeonId::Observatory, name: "Die Himmelswarte des Zeitenbruchs", zone: "Sternenöde", levels: (49, 50), theme: Theme::Castle, entrance: Vec2::new(851.0, 201.0), steps: 6,
        roster: &[VoidShade, StarGuard, AstralJelly, VoidCaller],
        elites: &[(StarGuard, "Zeigerwächter", Shielder), (VoidCaller, "Tiefenruferin Isk", Mender), (VoidShade, "Rußscherbe", Nova)],
        rare: (StarLion, "Halmar der Funkenlöwe", Cleave),
        bosses: &[Veyl, Zeitschleife, Uhrwerkkoloss],
        lore: "Auf der Insel des Zeitenbruchs maßen die Astronomen einst den Lauf der Sterne. Dann fiel ein Funke, hell wie ein Stern, in ihre Warte, und die Zeit darin zersprang. Nun laufen ihre Gänge im Kreis, und ihr Hüter kämpft in drei Augenblicken zugleich.",
    },
    HallPlan {
        id: DungeonId::SoulWell, name: "Der Totenbrunnen", zone: "Sternenöde", levels: (49, 50), theme: Theme::Crypt, entrance: Vec2::new(916.0, 331.0), steps: 6,
        roster: &[VoidShade, VoidEel, VoidWyrmling, VoidCaller],
        elites: &[(VoidCaller, "Aschenhirtin Odrun", Mender), (VoidWyrmling, "Aschenbrut", Nova), (VoidShade, "Der Ausgebrannte", Warcry)],
        rare: (VoidEel, "Der Brunnenaal", Warcry),
        bosses: &[Morna, Schemenschwarm, Leerenmaul],
        lore: "Einst ließ man die Toten in den Brunnen hinab, damit die Glut sie bettet. Die Glut ist fort, die Toten nicht. Und tief unten wartet das Brunnenmaul darauf, dass er voll wird.",
    },
    HallPlan {
        id: DungeonId::VoidThrone, name: "Thron des Aschenfürsten", zone: "Sternenöde", levels: (50, 50), theme: Theme::Castle, entrance: Vec2::new(1006.0, -276.0), steps: 7,
        roster: &[StarGuard, VoidShade, VoidCaller, VoidWyrmling, CometColossus],
        elites: &[(StarGuard, "Aschenritter Vaal", Shielder), (VoidCaller, "Hohepriester der Tiefe", Mender), (CometColossus, "Sternschmetterer", Cleave), (VoidShade, "Bote des Aschenthrons", Warcry)],
        rare: (StarLion, "Der Funkenschlinger", Nova),
        bosses: &[Kaelzor, Nox, Kometenherz, Astrael, Azhuul, Azoth],
        lore: "Der Schlachtzug. Auf der höchsten Insel der Sternenöde thront Azoth, der Aschenfürst, der letzte König von Ascharon. Aus Sternenmetall und geraubter Glut schmiedet er sich hier einen neuen Leib. Fünf seiner Diener stehen zwischen Euch und ihm. Geht nur mit Eurer stärksten Gruppe – und nur, wenn Ihr bereit seid, alles zu verlieren.",
    },    // ---------------------------------------------------------------- the Dämmermark
    HallPlan {
        id: DungeonId::SighingWreck, name: "Das Wrack der Raunerin", zone: "Flutgrund", levels: (51, 52), theme: Theme::Grotto, entrance: Vec2::new(-845.0, 60.0), steps: 5,
        roster: &[DrownedKnight, DeepEel, TideWraith, HermitCrab],
        elites: &[(DrownedKnight, "Rudergänger Hauke", Cleave), (TideWraith, "Die Wimmernde", Nova), (HermitCrab, "Scherenkapitän", Warcry)],
        rare: (ReefShark, "Der Plankenreißer", Warcry),
        bosses: &[Brackwasser, Seufzerin, Tiefenmaul],
        lore: "Die ‚Raunerin‘ sank in der Nacht, als die Glut absackte, mit einer Fracht, die in keinem Hafenbuch steht. Nun hat das Land sie mit heraufgehoben. Bei jeder Flut hört man sie Luft holen. Die Mannschaft ist noch an Bord. Und unter dem Kiel wartet etwas, das größer ist als das Schiff.",
    },
    HallPlan {
        id: DungeonId::SunkenCity, name: "Die Gesunkene Hochstadt", zone: "Flutgrund", levels: (52, 53), theme: Theme::Temple, entrance: Vec2::new(-1000.0, 108.0), steps: 6,
        roster: &[CoralWitch, DrownedKnight, TideWraith, DeepEel],
        elites: &[(CoralWitch, "Riffschwester Tilde", Mender), (DrownedKnight, "Gardist des Grundes", Shielder), (TideWraith, "Wogenschläger", Nova)],
        rare: (SeaTurtle, "Der Säulenrücken", Cleave),
        bosses: &[Korallenwaechter, Thalassa, Nerath],
        lore: "Als der alte König in der Glut verbrannte, setzte sich sein Statthalter Aldemar noch in derselben Nacht die Krone auf. Am Morgen stand das Meer über den Dächern. Nun hebt sich die Stadt, und König Aldemar sitzt noch immer dort – während Hohepriesterin Merune zur Flut betet.",
    },
    HallPlan {
        id: DungeonId::SkullHalls, name: "Die Kieferhallen", zone: "Riesengrab", levels: (54, 55), theme: Theme::Crypt, entrance: Vec2::new(-1012.0, -340.0), steps: 6,
        roster: &[BoneWarrior, BoneShaman, GraveWolf, CarrionCrow],
        elites: &[(BoneWarrior, "Hünenhauptmann", Warcry), (BoneShaman, "Vorväterrufer", Mender), (GraveWolf, "Gruftköter", Cleave)],
        rare: (StoneGiant, "Der Knochenschlepper", Cleave),
        bosses: &[Garrak, Grabmutter, Rippenbrecher],
        lore: "Im Schädel des gefallenen Titanen bestatteten seine Krieger ihre Toten – Reihe um Reihe, Halle um Halle. Seit das Riesengrab aus dem Meer stieg, singt die Grabamme ihnen wieder Wiegenlieder. Manche hören zu. Manche stehen auf.",
    },
    HallPlan {
        id: DungeonId::TitanHeart, name: "Das Hünenherz", zone: "Riesengrab", levels: (55, 56), theme: Theme::Lair, entrance: Vec2::new(-975.0, -398.0), steps: 6,
        roster: &[TitanSentinel, BoneShaman, StoneGiant, BoneWarrior],
        elites: &[(TitanSentinel, "Aderwacht", Shielder), (StoneGiant, "Geröllfaust", Cleave), (BoneShaman, "Zunderrufer", Nova)],
        rare: (BoneMammoth, "Der Altstoßzahn", Warcry),
        bosses: &[Herzwaechter, Glutader, Orgrom],
        lore: "Der Titan ist nicht tot. Tief unter seinen Rippen schlägt noch sein Herz, und seit die Glut wieder steigt, schlägt es schneller. In seiner Hitze hat sich der Zorn des Titanen einen Leib gebacken: Haldrum. Wenn er erwacht, steht der Titan mit ihm auf.",
    },
    HallPlan {
        id: DungeonId::DuskTower, name: "Der Abendturm", zone: "Zwielichtreich", levels: (57, 58), theme: Theme::Castle, entrance: Vec2::new(-1012.0, 180.0), steps: 6,
        roster: &[DuskKnight, DuskStalker, DuskWisp, WebWeaver],
        elites: &[(DuskKnight, "Zinnenritter Volkmar", Shielder), (DuskStalker, "Die Schneide der Herrin", Cleave), (DuskWisp, "Spätfeuer", Nova)],
        rare: (WebWeaver, "Die Turmspinnerin", Warcry),
        bosses: &[Morvel, Nyss, Vesper],
        lore: "Der Abendturm wirft keinen Schatten, denn er ist selbst einer. Jeden Abend läutet Turmherrin Serane dort der Königin die Glut zu, und danach brennen die Feuer im Reich ein Stück niedriger. Kastellan Durvain hält das Tor, und in den Gewölben spinnt Vhess ihre Netze.",
    },
    HallPlan {
        id: DungeonId::MoonGrave, name: "Das Mondlichtgrab", zone: "Zwielichtreich", levels: (59, 60), theme: Theme::Crypt, entrance: Vec2::new(-930.0, 395.0), steps: 7,
        roster: &[DuskWisp, GraveWolf, DuskStalker, TwilightDryad],
        elites: &[(TwilightDryad, "Sichelhüterin", Mender), (DuskStalker, "Sargschatten", Warcry), (GraveWolf, "Gräberheuler", Cleave), (DuskWisp, "Bleichflamme", Nova)],
        rare: (ShadowFox, "Der Fahlfuchs", Warcry),
        bosses: &[Mondwitwe, Lunaris, Sorn],
        lore: "Als die Glut absackte, kam Orlak herauf, der nichts Helles neben sich ertrug, und fraß zuletzt den Schein vom Himmel. Die Lichthüter schlossen ihn ein und legten Albaris zu ihm, das letzte Mondlicht, damit es ihn bannt. Doch Orlak ist hungrig geblieben, und Albaris verblasst.",
    },
    HallPlan {
        id: DungeonId::DuskCrown, name: "Die Krone des Zwielichts", zone: "Zwielichtreich", levels: (60, 60), theme: Theme::Castle, entrance: Vec2::new(-1005.0, 345.0), steps: 7,
        roster: &[DuskKnight, DuskStalker, TwilightDryad, DuskWisp, StoneGiant],
        elites: &[(DuskKnight, "Thronritter Gisbert", Shielder), (TwilightDryad, "Hofbaderin", Mender), (StoneGiant, "Pfortenbrecher", Cleave), (DuskStalker, "Ausrufer der Königin", Warcry)],
        rare: (DuskStag, "Der Abendröhrer", Nova),
        bosses: &[Gramm, Zwillingsschatten, Morgenfresser, Selenne, Kaelith, Nyxara],
        lore: "Der Schlachtzug. Im Süden der Dämmermark steht die Krone des Zwielichts, der Palast von Thymera, der Königin des Aschenfürsten. Mit ihrer Krone aus Dämmerglas hält sie die Glut auf halber Höhe fest und spart den Morgen für ihn auf. Fünf Wächter stehen zwischen Euch und ihrem Thron. Brecht die Krone, und der Morgen kehrt zurück.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every room touches the one before it (or one before it), so that all can be walked through; every pack, boss
    /// and the start stand on the floor, away from the walls.
    /// Emberdawn: every hall raised from a plan holds together with any seed, not only the first.
    #[test]
    fn rerolled_halls_hold_together() {
        for (i, s) in PLANS.iter().enumerate() {
            for k in 0..40u64 {
                let d = raise_seeded(s, i, k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xabcdef);
                check(&d, false);
            }
        }
    }

    #[test]
    fn rerolled_halls_hold_together_for_many_seeds() {
        // (seeds as the game makes them, from the clock: wide and arbitrary; one of them once cut the last hall off)
        let mut seeds = vec![1797574061690656581u64];
        let mut rng = crate::util::Rng::new(0x5EED_5EED);
        for _ in 0..300 {
            seeds.push(((rng.next_u32() as u64) << 32) | rng.next_u32() as u64);
        }
        for (i, s) in PLANS.iter().enumerate() {
            for seed in &seeds {
                check(&raise_seeded(s, i, *seed), false);
            }
        }
    }

    #[test]
    fn dungeons_hold_together() {
        for d in DUNGEONS.iter() {
            check(d, true);
        }
        assert_eq!(DUNGEONS.len(), 38);
    }

    fn check(d: &DungeonDef, listed: bool) {
        {
            // flood the floor from the start
            let start = d.world(d.start);
            let s = ((d.start.x / 4.0).floor() as i32, (d.start.y / 4.0).floor() as i32);
            assert!(d.floor(s.0, s.1), "{}: start off the floor", d.name);
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![s];
            while let Some((x, z)) = todo.pop() {
                if !d.floor(x, z) || !seen.insert((x, z)) {
                    continue;
                }
                todo.extend([(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)]);
            }
            for (i, r) in d.rooms.iter().enumerate() {
                for x in r.x0..r.x1 {
                    for z in r.z0..r.z1 {
                        assert!(seen.contains(&(x, z)), "{}: room {i} cut off at cell ({x}, {z})", d.name);
                    }
                }
            }
            let w = |l: Vec2| d.walkable(Vec2::new(d.origin.x + l.x, d.origin.z + l.y));
            assert!(w(d.start), "{}: start not walkable", d.name);
            assert!(d.walkable(Vec2::new(start.x, start.z + 4.0)), "{}: the way out not walkable", d.name);
            for p in d.packs {
                assert!(w(p.at), "{}: pack at {:?} not walkable", d.name, p.at);
                // (the pack spreads a little about its place)
                let n = (0..8).filter(|i| {
                    let a = *i as f32 / 8.0 * std::f32::consts::TAU;
                    w(p.at + Vec2::new(a.cos(), a.sin()) * 3.0)
                });
                assert!(n.count() >= 6, "{}: pack at {:?} hemmed in", d.name, p.at);
            }
            for (b, at) in d.bosses {
                assert!(w(*at), "{}: {:?} at {:?} not walkable", d.name, b, at);
            }
            if listed {
                assert!(at(Vec2::new(start.x, start.z)).is_some_and(|x| x.id == d.id));
            }
            // (all of it within its grounds, and the grounds of no two halls overlap)
            for r in d.rooms {
                for (cx, cz) in [(r.x0, r.z0), (r.x1, r.z1)] {
                    assert!(d.contains(Vec2::new(d.origin.x + cx as f32 * 4.0, d.origin.z + cz as f32 * 4.0)), "{}: room out of its grounds", d.name);
                }
            }
            for o in DUNGEONS.iter() {
                if o.id != d.id {
                    assert!(!d.contains(Vec2::new(o.origin.x, o.origin.z)), "{} and {} overlap", d.name, o.name);
                }
            }
        }
    }
}

#[cfg(test)]
mod gate_finder {
    use super::*;
    use crate::world::layout::{ZoneId, LANDMARKS};

    /// Candidates for new gates (run with `cargo test --lib find_gates -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn find_gates() {
        let t = crate::world::terrain::generate();
        let towns = crate::world::town_plan::plans();
        for zone in [ZoneId::Meadow, ZoneId::Forest, ZoneId::Coast, ZoneId::Ashen, ZoneId::Frost, ZoneId::Moor, ZoneId::Steppe, ZoneId::Jungle, ZoneId::Desert, ZoneId::Dragon] {
            let mut c: Vec<(f32, Vec2)> = Vec::new();
            let mut x = -1080.0;
            while x < 1080.0 {
                let mut z = -1080.0;
                while z < 1080.0 {
                    let p = Vec2::new(x, z);
                    z += 8.0;
                    if t.zone(p.x, p.y) != zone {
                        continue;
                    }
                    let around = (0..12).all(|i| {
                        let a = i as f32 / 12.0 * std::f32::consts::TAU;
                        let q = p + Vec2::new(a.cos(), a.sin()) * 9.0;
                        t.walkable(q.x, q.y) && t.zone(q.x, q.y) == zone
                    });
                    if !around || !t.walkable(p.x, p.y - 5.0) || t.normal(p.x, p.y).y < 0.93 {
                        continue;
                    }
                    if towns.iter().any(|tp| tp.centre.distance(p) < 120.0) {
                        continue;
                    }
                    if crate::data::spawns::CAMPS.iter().any(|k| k.center.distance(p) < k.radius + 30.0) {
                        continue;
                    }
                    if crate::data::spawns::NODES.iter().any(|k| k.center.distance(p) < k.radius + 15.0) {
                        continue;
                    }
                    if DUNGEONS.iter().any(|d| d.entrance.distance(p) < 150.0) || LANDMARKS.iter().any(|l| l.pos.distance(p) < l.radius + 25.0) {
                        continue;
                    }
                    let rd = crate::world::terrain::road_distance(p);
                    if !(10.0..40.0).contains(&rd) {
                        continue;
                    }
                    let zc = crate::world::layout::ZONE_CENTERS.iter().find(|z| z.zone == zone).unwrap().center;
                    let score = (rd - 20.0).abs() + (zc.distance(p) - 170.0).abs() * 0.4;
                    c.push((score, p));
                }
                x += 8.0;
            }
            // spread: greedily take points far from those taken
            let mut picked: Vec<Vec2> = Vec::new();
            c.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for (_, p) in &c {
                if picked.iter().all(|q| q.distance(*p) > 110.0) {
                    picked.push(*p);
                }
            }
            println!("{:?}: {} candidates; spread: {:?}", zone, c.len(), picked.iter().take(8).map(|p| (p.x as i32, p.y as i32)).collect::<Vec<_>>());
        }
    }
}

#[cfg(test)]
mod gate_near {
    use bevy::prelude::*;
    /// The best gate spot near each wished-for place (run with --ignored --nocapture).
    #[test]
    #[ignore]
    fn gates_near() {
        let t = crate::world::terrain::generate();
        let towns = crate::world::town_plan::plans();
        for (name, want) in [
            ("cloud", Vec2::new(940.0, -960.0)),
            ("eyrie", Vec2::new(960.0, -560.0)),
            ("crater", Vec2::new(900.0, 700.0)),
            ("lizard", Vec2::new(960.0, 560.0)),
            ("brood", Vec2::new(-960.0, 560.0)),
            ("rot", Vec2::new(-930.0, 950.0)),
            ("mines", Vec2::new(-960.0, -560.0)),
            ("dome", Vec2::new(-760.0, -960.0)),
            ("observ", Vec2::new(850.0, 200.0)),
            ("soul", Vec2::new(915.0, 330.0)),
            ("throne", Vec2::new(1005.0, -295.0)),
        ] {
            let mut best: Option<(f32, Vec2)> = None;
            let mut x = -50.0;
            while x <= 50.0 {
                let mut z = -50.0;
                while z <= 50.0 {
                    let p = want + Vec2::new(x, z);
                    z += 3.0;
                    let around = (0..12).all(|i| {
                        let a = i as f32 / 12.0 * std::f32::consts::TAU;
                        let q = p + Vec2::new(a.cos(), a.sin()) * 9.0;
                        t.walkable(q.x, q.y)
                    });
                    if !around || !t.walkable(p.x, p.y - 5.0) || t.normal(p.x, p.y).y < 0.93 {
                        continue;
                    }
                    if towns.iter().any(|tp| tp.outside(p) < 20.0) {
                        continue;
                    }
                    if crate::data::spawns::CAMPS.iter().any(|k| k.center.distance(p) < k.radius + 12.0) {
                        continue;
                    }
                    let s = p.distance(want);
                    if best.is_none_or(|b| s < b.0) {
                        best = Some((s, p));
                    }
                }
                x += 3.0;
            }
            println!("{name}: {:?}", best.map(|b| (b.1.x, b.1.y, b.0 as i32)));
        }
    }
}
