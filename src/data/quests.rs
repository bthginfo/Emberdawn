//! The quest campaign "Die erlöschende Glut" plus side quests.

use super::abilities::Glyph;
use super::enemies::En;
use super::items::Slot;
use super::npcs::Npc;
use super::spawns::NodeKind;
use super::dungeons::DungeonId;
use crate::world::layout::ZoneId;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Q {
    // Morgentau-Tal
    Awakening,
    ReportNorthGate,
    FirstDescent,
    BristlePlague,
    SunBlooms,
    WolfPlague,
    WellTrouble,
    Mudlings,
    StolenSeed,
    Grubbel,
    Altgrimm,
    CallOfTheForest,
    BorderStones,
    Harvest,
    IronBristle,
    SpareSlickfinger,
    PunishSlickfinger,
    OverturnedCoach,
    SlickfingersGift,
    // Flüsterwald
    WebHollow,
    Thornlings,
    GlowShrooms,
    Highwaymen,
    StolenSupplies,
    WitchCircle,
    VeilCult,
    Morthos,
    SilkMother,
    HollowCrypt,
    EmberSteed,
    ToCinderhold,
    RitualStones,
    Antidote,
    ForestCaravan,
    Nightfang,
    WheelSpokes,
    // Aschenöde
    FireVsFire,
    ScorpionVenom,
    CoolTheForges,
    AshCult,
    LostCargo,
    Magmar,
    HeartOfFire,
    Ignarok,
    ToRimeguard,
    Firethorn,
    BurnSalve,
    PoisonedSpring,
    RamCaravan,
    Scarhewer,
    OldMine,
    // Frostgipfel
    HowlingSlopes,
    YetiPelts,
    FrozenSouls,
    IceWraiths,
    FrostTrolls,
    CrystalPalace,
    Ysolde,
    TheEmberCrown,
    Malvoren,
    HomeToHerdmoor,
    HotMead,
    SledRunners,
    HuntersLodge,
    Whitemane,
    RuneVisions,
    YsoldeGrave,
    // Sturmküste
    ShellsOnTheShore,
    Flotsam,
    BlackPearls,
    DarkLighthouse,
    Beacons,
    SmugglerLetters,
    SmugglersCove,
    Ravenheart,
    SeaWitches,
    Drowned,
    SurfMother,
    ToGlutfeste,
    NoEscape,
    JonteWarned,
    JonteSeized,
    BeaconNight,
    Saltpelt,
    SpringTide,
    // Schattenmoor
    ToMoor,
    ToadPlague,
    BogLilies,
    Wisps,
    Lurkers,
    SunkenAbbey,
    SpiritLanterns,
    Ghouls,
    Coven,
    BogMother,
    VeilBrood,
    Vael,
    Ferryman,
    BargeLanding,
    Peatmaw,
    IlseSpared,
    IlsePunished,
    BlessedStakes,
    // Die verstreuten Funken: über die Landenge, und die Bernsteinsteppe
    BeyondTheNeck,
    SparksInTheGrass,
    SteppeFeast,
    RaptorTracks,
    Caravan,
    GoblinEmbers,
    RideToBarrows,
    BarrowTrolls,
    Outcasts,
    KnirzKnowsTheWay,
    Krummzahn,
    AmberSteel,
    RedCloak,
    Scharfzahn,
    ToSmaragdhain,
    // Smaragdwildnis
    Seedlings,
    PoisonedSprings,
    ToadLegs,
    EmeraldWebs,
    LostRafter,
    Glowlight,
    Gnarlstrangler,
    EmberSeeds,
    HealTheGrove,
    BurnTheThorns,
    DryadMother,
    ToSandmark,
    // Glaswüste
    BitterWater,
    WaterRun,
    StrandedCaravan,
    FireSpice,
    GlassMirrors,
    Shardclaw,
    ScorpionPit,
    LureWorms,
    WormHunt,
    GhoulWell,
    GlassQueen,
    ToDrachenhort,
    // Drachenkamm
    RidgeBeacons,
    RideToBridge,
    AshTrolls,
    CultCamp,
    FrostAle,
    GolemCores,
    DragonScales,
    LastEgg,
    BurnTheBrood,
    SlayerBlade,
    VoiceOfTheWing,
    NightOfWings,
    Glutschwinge,
    // Die Abenteurergilde und ihre Dungeons
    Guild,
    GrottoSalt,
    GrottoPearls,
    GrottoKing,
    ForgeHammer,
    ForgeHeart,
    ForgeSpark,
    FrostTrollQ,
    FrostSouls,
    FrostKing,
    VeilWitch,
    VeilButcher,
    VeilHeart,
    EmberPath,
    EmberPathMaster,
    // Handwerk
    Crafting,
    // v7: the quests of the sixteen new halls
    DenMother,
    MillTerror,
    SilkQueen,
    RobberBaron,
    SaltbeardsRest,
    HeartOfTheMaw,
    GiantInTheIce,
    TheAbbess,
    ChiefOfTheWarrens,
    TrollKing,
    FirstTree,
    GrottoMaw,
    ShardSultan,
    WormMother,
    BroodMother,
    SilenceTheVoice,
    // Die Splitterlande: der Weg dorthin
    RiftInTheSky,
    // Himmelsbruch
    CrowsOverWindhorst,
    StormFeathers,
    LionManes,
    StarbloomTea,
    WindCallers,
    AnchorStones,
    CoachUnderWings,
    NightWings,
    Aeris,
    EdgeOfTheRift,
    CloudTemple,
    Tempestor,
    ToFarnwacht,
    // Urzeitkessel
    SnappersAtTheGate,
    HornbullHides,
    RoastForBruno,
    VioletEggs,
    WarDrums,
    EmberShamans,
    StuckInTar,
    ArmouredGiants,
    CraterHeart,
    NestOfKings,
    OldHorn,
    RexMagmaris,
    ToMyzelheim,
    // Sporenschlund
    AntHills,
    BeetleShells,
    GlowBeer,
    FoulWater,
    KrakenInk,
    SporeDrakes,
    MushroomGardens,
    SealsOfTheChasm,
    BroodGuards,
    Xith,
    Ssylla,
    ToPrismenhall,
    // Kristallhain
    PrismWolves,
    ResonanceCores,
    GlassNectar,
    FalseSong,
    PrismWeavers,
    WebsOnTheRoad,
    ChoirOfRuins,
    WyrmlingsOfTheHort,
    FallenKnights,
    Diamondmane,
    Aurelith,
    ToSternenanker,
    // Astralweite
    EdgeOfTheVoid,
    JelliesOnThePath,
    JellyLight,
    StarMetal,
    TimeRift,
    SoulWell,
    StarFall,
    CometCliff,
    Ylith,
    Vorathul,
    ThroneGuard,
    BeforeTheThrone,
    // Tagesquests der Splitterwacht
    DailySkyCrows,
    DailySkyFeathers,
    DailySkySpirits,
    DailyPrimalMeat,
    DailyPrimalEggs,
    DailyPrimalHunters,
    DailySporeAnts,
    DailySporeSacs,
    DailySporeCult,
    DailyCrystalShards,
    DailyCrystalWolves,
    DailyCrystalGolems,
    DailyAstralShades,
    DailyAstralStars,
    DailyAstralJellies,
    // ================================================================ the Dämmermark
    ToPerlwacht,
    CausewayCrabs,
    SharkSoup,
    PearlDiver,
    TurtlePlates,
    WreckYard,
    CoralCircle,
    ThroneOfTides,
    Nerathis,
    Altpanzer,
    Tiefenkiefer,
    SighingWreck,
    SunkenKing,
    ToGebeinwacht,
    RibPass,
    FallenField,
    RuneReader,
    MammothIvory,
    BoneCallers,
    HeartWatch,
    AlterWanderer,
    Ymrok,
    SkullHalls,
    TitanHeart,
    ToLetztlicht,
    ShadowFoxes,
    GlimmerDust,
    SilverGrove,
    MoonBlossoms,
    MoonSilk,
    TowerWatch,
    Silbergeweih,
    NetzMutter,
    LastMoonlight,
    CrownGate,
    Umbrael,
    DuskTower,
    MoonGrave,
    DawnReturns,
    DailyTideSharks,
    DailyTideClams,
    DailyTitanBones,
    DailyTitanRunes,
    DailyDuskMoths,
    DailyDuskPetals,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Obj {
    Kill { enemies: &'static [En], count: u32, label: &'static str },
    Collect { key: &'static str, name: &'static str, glyph: Glyph, count: u32, from: &'static [En], chance: f32 },
    Gather { node: NodeKind, count: u32, label: &'static str },
    Talk { npc: Npc, label: &'static str },
    Explore { x: f32, z: f32, radius: f32, label: &'static str },
    /// clear a dungeon (any, if none is named), heroic or harder if asked
    Clear { dungeon: Option<super::dungeons::DungeonId>, heroic: bool, count: u32, label: &'static str },
    /// do something at a place (hold the action button there a moment): set a seal, light a beacon, pour an antidote
    /// into a spring. `verb` is the prompt ("Siegel setzen"); `look` is the thing itself that stands there, as the
    /// quest's text tells of it.
    Use { x: f32, z: f32, verb: &'static str, label: &'static str, look: SpotLook },
    /// hold a place against waves of foes: they come when the hero is there, one wave after the other; `guard` is
    /// what is held there (and who holds it with the hero)
    Defend { x: f32, z: f32, radius: f32, foes: &'static [En], waves: u32, label: &'static str, guard: Guarded },
    /// hunt down a named foe (a strong one of its kind) that waits at a place while the quest is open
    Hunt { en: En, name: &'static str, x: f32, z: f32, label: &'static str },
    /// ride to a place before the time runs out (the clock starts when the quest is taken; too late, and the quest is
    /// to be taken again); `to` is whoever waits there for what the hero brings
    Courier { x: f32, z: f32, radius: f32, secs: f32, label: &'static str, to: Waiting },
}

/// What stands where a quest has something done (`Obj::Use`): the thing the quest's text speaks of, seen as it is
/// before the deed and after it (see `crate::quest_sites`, which builds each of them).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpotLook {
    /// a farmer's well at the edge of a field, its shaft choked with green slime (clean, a full bucket by it, after)
    SlimedWell,
    /// an old boundary stone with an ember rune cut into it, the rune dark (glowing again after)
    RuneStone,
    /// a stump in the reeds, where a hungry little mudling is to find bread (the loaf on it after, until he takes it)
    OfferingStump,
    /// what the mudling left on that stump in return: a seed bag (gone after)
    SeedBag,
    /// a coach on its side by the road, a wheel off, the post sack in it (gone after)
    OverturnedCoach,
    /// a ritual stone of the witch circle under moss, a violet seal of the Veil on it (broken after)
    MossStone,
    /// the same, a reddish stone
    BloodStone,
    /// the same, a black stone
    ShadowStone,
    /// a cult war drum on its frame, banners by it (smashed after)
    CultDrum,
    /// a spring welling up in a ring of rocks, its water foul and green (clear after)
    FoulSpring,
    /// a cairn of stones with two names cut into its top stone (a frost lotus lying on it after)
    NameCairn,
    /// the smugglers' signal fire on the cliff, burning (out, charred, after)
    SignalFire,
    /// a rope ladder hanging from two posts down the cliff to the water (cut, the stumps of rope left, after)
    RopeLadder,
    /// a smuggler's goods in a cove: crates, barrels, sacks (taken away after)
    Contraband,
    /// a great grave opened from below, a bowl of holy water beside it (closed and blessed, candles lit, after)
    OpenGrave,
    /// a spot marked with a peg and a white rag where a blessed stake is to go (the stake standing after)
    StakePlace,
    /// a fallen spark glowing in a ring of singed grass (gone after, the ring burnt)
    FallenSpark,
    /// a wooden goblin cage with a captive in it (open and empty after)
    GoblinCage,
    /// a wilted dryad tree, embers smouldering in its bark (green again after)
    SickDryadTree,
    /// a desert well standing open (covered with boards and weighted with stones after)
    OpenWell,
    /// a flat stone on a dune crest where a mirror is to stand (the mirror on its frame after, catching the light)
    MirrorPlinth,
    /// a flat stone on the rim of the worm hollow where a sound glass is to stand (the glass on it after, humming)
    GlassPlinth,
    /// the ancient well of Old Sandmark, dark water deep in it (the counter-glass glowing down in it after)
    AncientWell,
    /// a stone pillar of the troll bridge, cracked and leaning (shored up with beams after)
    BridgePillar,
    /// a nest of the brood with one pale, cold egg in it (empty after)
    ColdEgg,
    /// a clutch of glowing dragon eggs in a nest (smashed after)
    DragonClutch,
    /// a vent where the ridge's own fire comes up through the rock (as it was after)
    AshVent,
}

/// Who waits where a ride against the clock ends (`Obj::Courier`), and what is round them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Waiting {
    /// Bren the ranger, bitten, sitting against her sacks of star oats at the forest's edge
    BittenRanger,
    /// Brakk's scout lying burnt on a bedroll, a comrade sitting by him
    BurntScout,
    /// the watch at the west pass: guards by a brazier, a tent, a banner
    PassWatch,
    /// Jonte at his hideout in the cove, his boat drawn up on the sand, his goods (see `SpotLook::Contraband`)
    Jonte,
    /// the shell gatherers out on the flats: women, a child, an old man, their baskets
    ShellGatherers,
    /// Ott the ferryman, fevered on his bedroll at the ferry landing, his boy beside him, the ferry at the jetty
    FeveredFerryman,
    /// Haldor (who always stands there) at his hut by the barrows
    Haldor,
    /// a town (the hero is to reach it, and whoever waits in it is in it already)
    Town,
    /// Nadir (who always stands there) and his stranded caravan: a wagon with a broken wheel, empty barrels, his
    /// family
    StrandedCaravan,
    /// Rurik (who always stands there) at the troll bridge, his men and their dog
    BridgeWatch,
}

/// What is held where a quest asks for a place to be held (`Obj::Defend`), and who holds it with the hero.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Guarded {
    /// the harvest wagon at the edge of the field, sheaves round it, the farmhands loading it
    HarvestWagon,
    /// the caravan's camp on the forest road: wagons, oxen, sacks and barrels, its people
    CaravanCamp,
    /// Holm's ram train resting by the rocks: rams, packs, a trough, the drovers
    RamTrain,
    /// Skadi's hunting lodge on the slope: a hut, pelts stretched on frames, a woodpile
    HuntingLodge,
    /// the signal fire at the lighthouse's foot, and its keeper's mate
    LighthouseFire,
    /// Ivo's barge landing: a jetty, the last barge at it, its cargo, the bargemen
    BargeLanding,
    /// Ilse's hut at the edge of the swamp, and Ilse (while she waits for the hero's help)
    IlseHut,
    /// the plundered caravan: its wagon overturned, a dead ox, crates in the grass
    PlunderedCaravan,
    /// the seedling gardens: raised beds of saplings, a fence, the gardeners
    SeedlingBeds,
    /// the ruins of Old Sandmark round its ancient well: broken walls and pillars
    SandmarkRuins,
    /// the brood rock: black boulders and charred bones round the nests
    BroodRock,
    /// the outpost on the north slope: a palisade, tents, watch fires, banners, its soldiers
    Outpost,
}

impl Obj {
    pub fn count(&self) -> u32 {
        match self {
            Obj::Kill { count, .. } | Obj::Collect { count, .. } | Obj::Gather { count, .. } | Obj::Clear { count, .. } => *count,
            Obj::Defend { waves, .. } => *waves,
            Obj::Talk { .. } | Obj::Explore { .. } | Obj::Use { .. } | Obj::Hunt { .. } | Obj::Courier { .. } => 1,
        }
    }
    /// The place it is done at, if it is one place.
    pub fn place(&self) -> Option<(Vec2, f32)> {
        match self {
            Obj::Explore { x, z, radius, .. } | Obj::Courier { x, z, radius, .. } => Some((Vec2::new(*x, *z), radius.max(8.0))),
            Obj::Defend { x, z, radius, .. } => Some((Vec2::new(*x, *z), radius.max(10.0))),
            Obj::Use { x, z, .. } => Some((Vec2::new(*x, *z), 8.0)),
            Obj::Hunt { x, z, .. } => Some((Vec2::new(*x, *z), 16.0)),
            _ => None,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Obj::Kill { label, .. }
            | Obj::Gather { label, .. }
            | Obj::Talk { label, .. }
            | Obj::Explore { label, .. }
            | Obj::Clear { label, .. }
            | Obj::Use { label, .. }
            | Obj::Defend { label, .. }
            | Obj::Hunt { label, .. }
            | Obj::Courier { label, .. } => label,
            Obj::Collect { name, .. } => name,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reward {
    None,
    /// choose one of generated items for these slots
    Choice(&'static [Slot]),
    /// fixed potions
    Potions(u32),
    /// unlocks the mount
    Mount,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RewardTier {
    Uncommon,
    Rare,
    Epic,
}

pub struct QuestDef {
    pub id: Q,
    pub name: &'static str,
    pub level: u32,
    pub min_level: u32,
    pub zone: ZoneId,
    pub giver: Npc,
    pub turnin: Npc,
    pub prereq: &'static [Q],
    pub story: bool,
    pub text: &'static str,
    pub summary: &'static str,
    pub progress: &'static str,
    pub complete: &'static str,
    pub objs: &'static [Obj],
    pub xp_mult: f32,
    pub gold: u32,
    pub reward: Reward,
    pub tier: RewardTier,
    /// map hint (center, radius) for the objective area
    pub area: Option<(Vec2, f32)>,
    /// a choice: taking this quest closes these (and taking one of them closes this)
    pub excludes: &'static [Q],
    /// a daily quest (Tagesquest): to be done again every day (see `crate::quests::complete`)
    pub daily: bool,
    /// marks of ember (Glutmarken) it brings
    pub marks: u32,
    /// standing with the Splitterwacht it brings (0: as its land has it, see `rep_reward`)
    pub rep: u32,
}

const fn q(id: Q, name: &'static str, level: u32, zone: ZoneId, giver: Npc, turnin: Npc) -> QuestDef {
    QuestDef {
        id,
        name,
        level,
        min_level: if level > 2 { level - 2 } else { 1 },
        zone,
        giver,
        turnin,
        prereq: &[],
        story: false,
        text: "",
        summary: "",
        progress: "",
        complete: "",
        objs: &[],
        xp_mult: 1.0,
        gold: 0,
        reward: Reward::None,
        tier: RewardTier::Uncommon,
        area: None,
        excludes: &[],
        daily: false,
        marks: 0,
        rep: 0,
    }
}

/// A daily quest of the Splitterwacht: gold, a few marks of ember and standing, every day anew (and some experience
/// for whoever is not yet at the highest level).
const fn dq(id: Q, name: &'static str, level: u32, zone: ZoneId, giver: Npc) -> QuestDef {
    QuestDef { daily: true, marks: 4, rep: 250, gold: 1100, xp_mult: 0.25, reward: Reward::None, ..q(id, name, level, zone, giver, giver) }
}

const fn area(x: f32, z: f32, r: f32) -> Option<(Vec2, f32)> {
    Some((Vec2::new(x, z), r))
}

use En::*;
use ZoneId::*;

pub static QUESTS: &[QuestDef] = &[
    // ==================================================================== Morgentau-Tal
    QuestDef {
        story: true, xp_mult: 0.6, gold: 10,
        text: "Ihr seid erwacht, Kind der Glut. Ich spüre den Funken in Euch – derselbe Funke, der einst die Weltenglut entfachte. Doch sie erlischt, seit der Rußkult die Glutkrone zerschlug.\n\nLegt Eure Hand auf den Glutschrein hinter mir. Er wird Euch erkennen … und Euch stärken.",
        summary: "Berührt den Glutschrein in Kohlstatt.",
        progress: "Der Schrein wartet. Habt keine Angst vor seiner Wärme.",
        complete: "Habt Ihr es gespürt? Die Glut hat Euch angenommen. Ihr seid ein Glutgeweckter – der erste seit drei Generationen.",
        objs: &[Obj::Gather { node: NodeKind::EmberShrine, count: 1, label: "Glutschrein berührt" }],
        area: area(-240.0, 294.0, 8.0),
        ..q(Q::Awakening, "Das Erwachen", 1, Meadow, Npc::Maren, Npc::Maren)
    },
    QuestDef {
        story: true, xp_mult: 0.5, gold: 10, prereq: &[Q::Awakening],
        text: "Die Glut allein schützt Kohlstatt nicht mehr. Hauptmann Varn am Nordtor braucht jede Klinge und jeden Zauber.\n\nGeht zu ihm. Sagt ihm, Asra schickt Euch.",
        summary: "Sprecht mit Hauptmann Varn am Nordtor von Kohlstatt.",
        progress: "",
        complete: "Asra schickt Euch? Dann seid Ihr mehr wert als zehn meiner Rekruten. Willkommen in der Wache, Glutgeweckter.",
        objs: &[Obj::Talk { npc: Npc::Roderick, label: "Mit Hauptmann Varn gesprochen" }],
        area: area(-240.0, 222.0, 8.0),
        ..q(Q::ReportNorthGate, "Meldung am Nordtor", 1, Meadow, Npc::Maren, Npc::Roderick)
    },
    QuestDef {
        story: true, prereq: &[Q::ReportNorthGate], gold: 50, xp_mult: 1.2, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Ihr kommt gerade recht. Unter der alten Mühle im Osten ist der Boden aufgebrochen. Seit drei Nächten quillt Asche aus der Gruft darunter, und mit ihr kommen Dinge, die längst begraben waren.\n\nSteigt hinab, ehe es mehr werden. Die Gänge dort unten verschieben sich bei jedem Abstieg; verlasst Euch nicht auf Karten, nur auf Eure Klinge. Bringt mir Gewissheit, dass ihr Herr gefallen ist.",
        summary: "Räumt die Mühlengruft östlich von Kohlstatt.",
        progress: "Steigt noch Asche aus der Mühle?",
        complete: "Ihr lebt, und die Asche ist versiegt. Mehr Glutgeweckte wie Euch, und Kohlstatt hätte keine Angst vor der Nacht. Nehmt Euch, was Ihr braucht.",
        objs: &[Obj::Clear { dungeon: Some(super::dungeons::DungeonId::MillCrypt), heroic: false, count: 1, label: "Mühlengruft geräumt" }],
        area: area(-24.0, 256.0, 10.0),
        min_level: 1,
        ..q(Q::FirstDescent, "Der erste Abstieg", 3, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::ReportNorthGate], gold: 40, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Die Borstenschweine sind wild geworden – sie zertrampeln Koljas Goldähren-Felder östlich des Dorfes. Bauer Kolja hat schon den halben Weizen verloren.\n\nErlegt sechs dieser Biester. Das ist eine gute erste Übung für Euch.",
        summary: "Erlegt 6 Borstenschweine auf den Goldähren-Feldern.",
        progress: "Sind die Felder sicher?",
        complete: "Ausgezeichnet. Kolja wird Euch ein Bier ausgeben – und ich eine anständige Ausrüstung.",
        objs: &[Obj::Kill { enemies: &[Boar], count: 6, label: "Borstenschweine erlegt" }],
        area: area(-165.0, 300.0, 40.0),
        ..q(Q::BristlePlague, "Borstige Plage", 2, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 1, gold: 35, reward: Reward::Potions(3),
        text: "Sonnenblüten wachsen überall im Tal – kleine goldene Blumen, die nach Honig duften. Aus ihnen brühe ich meine Heiltränke.\n\nSeit die Glut schwächer wird, gehen mir die Tränke aus, und die Wache braucht sie dringender denn je. Bringt mir sechs Blüten, ja?",
        summary: "Sammelt 6 Sonnenblüten im Glimmtal.",
        progress: "Sonnenblüten leuchten leicht golden. Ihr könnt sie nicht verfehlen.",
        complete: "Wunderbar, die sind frisch! Hier, nehmt ein paar Tränke für unterwegs – Ihr werdet sie brauchen.",
        objs: &[Obj::Gather { node: NodeKind::SunBloom, count: 6, label: "Sonnenblüten gesammelt" }],
        area: area(-205.0, 205.0, 50.0),
        ..q(Q::SunBlooms, "Sonnenblüten für Ysolde", 2, Meadow, Npc::Helga, Npc::Helga)
    },
    QuestDef {
        prereq: &[Q::BristlePlague], gold: 60, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::MainHand]),
        text: "Im Wolfshain westlich des Dorfes rottet sich ein Rudel Graupelzwölfe zusammen. Letzte Nacht haben sie zwei Schafe gerissen. Nächste Woche ist es ein Kind.\n\nDünnt das Rudel aus und bringt mir fünf Pelze als Beweis. Die Gerberin zahlt gut dafür.",
        summary: "Tötet 8 Graupelzwölfe im Wolfshain und sammelt 5 Wolfspelze.",
        progress: "Das Heulen hört nicht auf …",
        complete: "Gute Pelze – und keine Bisswunden an Euch? Ihr lernt schnell.",
        objs: &[
            Obj::Kill { enemies: &[Wolf], count: 8, label: "Graupelzwölfe getötet" },
            Obj::Collect { key: "q_wolfpelt", name: "Wolfspelz", glyph: Glyph::Paw, count: 5, from: &[Wolf], chance: 0.6 },
        ],
        area: area(-330.0, 170.0, 42.0),
        ..q(Q::WolfPlague, "Wolfsplage", 3, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 2, gold: 45, reward: Reward::Choice(&[Slot::Head, Slot::Ring, Slot::Neck]),
        text: "Mein Brunnen! Der am Feldrand, oben an der Schlammsenke! Irgendwas Grünes, Glibberiges ist aus der Senke heraufgekrochen und hat ihn verstopft. Jetzt schwappen diese Moorschleime überall herum!\n\nIhr seht stark aus. Haut sie platt – acht Stück sollten reichen – und dann holt mir den Glibber aus dem Schacht. Aber Vorsicht: Die Biester teilen sich, wenn man sie erschlägt!",
        summary: "Vernichtet 8 Moorschleime in der Schlammsenke und räumt Koljas Brunnen am Feldrand frei.",
        progress: "Riecht Ihr das? Das ist mein Brunnen.",
        complete: "Ihr seid ja voller Schleim! Hahaha! Danke, Freund. Das Wasser wird wieder klar.",
        objs: &[
            Obj::Kill { enemies: &[Slime], count: 8, label: "Moorschleime vernichtet" },
            Obj::Use { x: -188.0, z: 193.0, verb: "Brunnen freiräumen", label: "Brunnen freigeräumt", look: SpotLook::SlimedWell },
        ],
        area: area(-160.0, 175.0, 40.0),
        ..q(Q::WellTrouble, "Ärger am Brunnen", 3, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        prereq: &[Q::BorderStones], gold: 80, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::OffHand]),
        text: "Hinter der Schlammsenke hausen die Schlammlinge – kleine, gierige Kreaturen, die früher harmlos waren. Seit Kurzem haben sie Schamanen, die mit dem Schlamm selbst sprechen. Irgendjemand hat sie aufgewiegelt.\n\nZerschlagt ihr Lager. Acht Krieger und drei Schamanen.",
        summary: "Tötet 8 Schlammlinge und 3 Schlammling-Schamanen.",
        progress: "Die Schlammlinge werden mutiger.",
        complete: "Das wird sie lehren. Aber jemand hat ihnen Mut gemacht … ein Anführer.",
        objs: &[
            Obj::Kill { enemies: &[Mudling], count: 8, label: "Schlammlinge getötet" },
            Obj::Kill { enemies: &[MudShaman], count: 3, label: "Schamanen getötet" },
        ],
        area: area(-128.0, 150.0, 38.0),
        ..q(Q::Mudlings, "Schlammlinge!", 4, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::WellTrouble], gold: 70, reward: Reward::Choice(&[Slot::Feet, Slot::Trinket, Slot::Shoulders]),
        text: "Diese Schlammlinge haben meine Saatbeutel gestohlen! Die ganze Wintersaat! Ohne die gibt es nächstes Jahr kein Brot in Kohlstatt.\n\nHolt sie zurück. Sechs Beutel. Die kleinen Diebe tragen sie bestimmt mit sich herum.",
        summary: "Holt 6 Saatbeutel von den Schlammlingen zurück.",
        progress: "Ohne Saat kein Brot …",
        complete: "Meine Saat! Ihr habt ganz Kohlstatt gerettet – na ja, zumindest das Brot.",
        objs: &[Obj::Collect { key: "q_seed", name: "Saatbeutel", glyph: Glyph::Bag, count: 6, from: &[Mudling, MudShaman], chance: 0.55 }],
        area: area(-128.0, 150.0, 38.0),
        ..q(Q::StolenSeed, "Gestohlene Saat", 4, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        prereq: &[Q::Mudlings], story: true, gold: 150, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Meine Späher haben ihn gesehen: Grubbel, der sich selbst Schlammkönig nennt. Ein Riese von einem Schlammling, und er trägt ein Amulett, das schwarz-violett glimmt. Schleiermagie.\n\nIn Grubbels Pfuhl, östlich der Senke, hält er Hof. Nehmt Euch in Acht vor seinen Schlammwürfen – weicht aus, wenn der Boden rot glüht!",
        summary: "Besiegt Grubbel den Schlammkönig in Grubbels Pfuhl.",
        progress: "Lebt der Schlammkönig noch?",
        complete: "Ihr habt ihn besiegt! Und dieses Amulett … Asra muss es sehen. Der Rußkult ist zurück.",
        objs: &[Obj::Kill { enemies: &[Grubbel], count: 1, label: "Grubbel besiegt" }],
        area: area(-110.0, 120.0, 22.0),
        ..q(Q::Grubbel, "Grubbel der Schlammkönig", 5, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 4, gold: 140, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Schon mal von Altgrimm gehört? Ein Bär, so groß wie mein Schankraum, mit einem Fell grau wie Asche. Lebt in der Höhle im Südwesten. Mein Großvater hat ihn schon gesehen – und sein Großvater auch!\n\nWer Altgrimm erlegt, über den singt man in Kohlstatt noch in hundert Jahren. Aber seid gewarnt: Wenn er sich aufrichtet, tretet zur Seite.",
        summary: "Erlegt den legendären Bären Altgrimm in seiner Höhle.",
        progress: "Na? Lebt der alte Brummbär noch?",
        complete: "Bei allen Fässern … Ihr habt es wirklich getan! Heute Abend trinkt ganz Kohlstatt auf Euch!",
        objs: &[Obj::Kill { enemies: &[Altgrimm], count: 1, label: "Altgrimm erlegt" }],
        area: area(-342.0, 300.0, 22.0),
        ..q(Q::Altgrimm, "Die Legende von Altgrimm", 6, Meadow, Npc::Wenzel, Npc::Wenzel)
    },
    QuestDef {
        prereq: &[Q::Grubbel], story: true, gold: 60, min_level: 5, xp_mult: 0.8,
        text: "Dieses Amulett … es trägt das Zeichen des Schleiers. Ich hatte gehofft, ich würde es nie wieder sehen.\n\nIm Norden, im Rußwald, wacht Sylva mit ihren Waldläufern. Sie hat mir von Schatten zwischen den Bäumen geschrieben. Folgt der Straße nach Norden bis Rußwacht. Die Glut wird Euch leiten.",
        summary: "Folgt der Straße nach Norden und sprecht mit Waldhüterin Sylva in Rußwacht.",
        progress: "",
        complete: "Asra schickt Euch? Dann ist es schlimmer, als ich dachte. Willkommen in Rußwacht, Glutgeweckter.",
        objs: &[Obj::Talk { npc: Npc::Sylva, label: "Mit Waldhüterin Sylva gesprochen" }],
        area: area(-212.0, -186.0, 10.0),
        ..q(Q::CallOfTheForest, "Ruf des Waldes", 6, Meadow, Npc::Maren, Npc::Sylva)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::WolfPlague], gold: 60, xp_mult: 1.3, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Feet]),
        text: "Bevor wir gegen die Schlammlinge ziehen, braucht die Senke ihre alten Wächter zurück. Rings um die Schlammsenke stehen drei Grenzsteine mit Glutrunen – Asras Vorgängerinnen haben sie gesetzt, damit nichts aus dem Schlamm ins Tal kriecht.\n\nDie Runen sind erloschen, und seitdem werden die Schlammlinge frech. Legt Eure Hand auf jeden Stein und weckt die Glut darin. Ihr tragt sie in Euch – das genügt.",
        summary: "Erneuert die Glutrunen an den drei Grenzsteinen der Schlammsenke.",
        progress: "Einer im Westen, einer im Norden, einer im Osten der Senke. Haltet die Hand drauf, bis es warm wird.",
        complete: "Ich hab es vom Tor aus gesehen – drei Funken am Rand der Senke. Jetzt wissen die Schlammlinge, dass das Tal Zähne hat. Zeit, sie ihnen zu zeigen.",
        objs: &[
            Obj::Use { x: -202.0, z: 162.0, verb: "Rune erneuern", label: "Westlicher Grenzstein erneuert", look: SpotLook::RuneStone },
            Obj::Use { x: -162.0, z: 128.0, verb: "Rune erneuern", label: "Nördlicher Grenzstein erneuert", look: SpotLook::RuneStone },
            Obj::Use { x: -110.0, z: 182.0, verb: "Rune erneuern", label: "Östlicher Grenzstein erneuert", look: SpotLook::RuneStone },
        ],
        area: area(-158.0, 160.0, 44.0),
        ..q(Q::BorderStones, "Die Grenzsteine", 4, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::BristlePlague], gold: 50, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Hands, Slot::Legs, Slot::Chest]),
        text: "Dank Euch trauen sich meine Knechte wieder aufs Feld. Heute holen wir den Weizen ein – den ganzen Weizen, bevor der Regen kommt.\n\nAber die Borstenschweine riechen die Garben. Sobald der Wagen am Feldrand steht, brechen sie in Rotten aus dem Gebüsch. Stellt Euch zum Erntewagen und haltet sie fern, bis alles aufgeladen ist. Drei Rotten, schätze ich. Wenn's gut geht.",
        summary: "Verteidigt den Erntewagen auf den Goldähren-Feldern gegen 3 Rotten Borstenschweine.",
        progress: "Der Weizen wartet nicht. Die Schweine auch nicht.",
        complete: "Voll bis obenhin! Und kein Schwein hat auch nur eine Ähre gekriegt. Heute Abend gibt's frisches Brot – und für Euch das hier.",
        objs: &[Obj::Defend { x: -132.0, z: 322.0, radius: 12.0, foes: &[Boar], waves: 3, label: "Rotten zurückgeschlagen", guard: Guarded::HarvestWagon }],
        area: area(-132.0, 322.0, 18.0),
        ..q(Q::Harvest, "Erntezeit", 3, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        min_level: 3, gold: 80, xp_mult: 1.2, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]),
        text: "An der Oststraße, hinter den Goldähren-Feldern, läuft ein Keiler herum, den die Bauern Eisenborste nennen. Seine Borsten sind so hart, dass Koljas Mistgabel daran zerbrochen ist. Ich will wissen, ob sie auch meinem Stahl standhalten.\n\nErlegt ihn und bringt mir eine Handvoll Borsten. Und wenn er den Kopf senkt und scharrt: zur Seite springen, nicht nach hinten.",
        summary: "Erlegt den Keiler Eisenborste an der Oststraße hinter den Goldähren-Feldern.",
        progress: "Und? Ist er so hart, wie alle sagen?",
        complete: "Hm. Hm! Die Borsten stumpfen meine Feile ab. Daraus mache ich Bürsten für die Esse – und Euch etwas Besseres als Bürsten.",
        objs: &[Obj::Hunt { en: Boar, name: "Eisenborste", x: -88.0, z: 262.0, label: "Eisenborste erlegt" }],
        area: area(-90.0, 260.0, 26.0),
        ..q(Q::IronBristle, "Eisenborste", 5, Meadow, Npc::Brunhild, Npc::Brunhild)
    },
    QuestDef {
        prereq: &[Q::StolenSeed], excludes: &[Q::PunishSlickfinger], gold: 55, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Hands, Slot::Neck, Slot::Head]),
        text: "Habt Ihr ihn gesehen? Einen kleinen Schlammling, kaum größer als ein Kürbis, der sich am Ostrand der Senke im Schilf versteckt. Schlickfinger nennen ihn die Kinder. Er hat beim Saatraub mitgeschleppt, ja. Aber Grubbels Leute haben ihn davongejagt, und jetzt hat er Hunger und Angst.\n\nKolja will ihn erschlagen sehen. Ich sage: Legt ihm einen Laib Brot hin und lasst ihn leben. Wer satt ist, stiehlt nicht. Meistens.",
        summary: "Legt Schlickfinger am Ostrand der Schlammsenke ein Brot hin – und lasst ihn leben.",
        progress: "Leise. Er ist scheu.",
        complete: "Er hat es genommen? Und ist nicht weggelaufen? Dann kommt er wieder. Vielleicht bringt er uns eines Tages sogar etwas zurück. Danke, dass Ihr auf mich gehört habt – Kolja wird es verwinden. Hier, das hat mir ein Händler einmal für einen Trank gegeben. Bei Euch ist es besser aufgehoben.",
        objs: &[Obj::Use { x: -95.0, z: 180.0, verb: "Brot hinlegen", label: "Brot für Schlickfinger hingelegt", look: SpotLook::OfferingStump }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::SpareSlickfinger, "Brot für Schlickfinger", 5, Meadow, Npc::Helga, Npc::Helga)
    },
    QuestDef {
        prereq: &[Q::StolenSeed], excludes: &[Q::SpareSlickfinger], gold: 55, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Feet, Slot::Ring, Slot::Legs]),
        text: "Einer von den Dieben ist noch da. Schlickfinger – so ein kleiner, schleimiger Kerl, der sich am Ostrand der Senke im Schilf versteckt. Er hat meine Saatbeutel geschleppt, das hab ich mit eigenen Augen gesehen.\n\nYsolde sagt, er hat nur Hunger. Ich hab auch Hunger, wenn die Saat weg ist! Sorgt dafür, dass er nie wieder einen Beutel anrührt.",
        summary: "Stellt den Saatdieb Schlickfinger am Ostrand der Schlammsenke.",
        progress: "Er ist flinker, als er aussieht. Und gemeiner.",
        complete: "Erledigt? Gut. Hart, aber gerecht – mein Vater hätte es genauso gemacht. Ysolde redet eine Woche nicht mit mir, aber das ist es wert. Hier, das hab ich für schlechte Zeiten zurückgelegt.",
        objs: &[Obj::Hunt { en: Mudling, name: "Schlickfinger", x: -95.0, z: 180.0, label: "Schlickfinger gestellt" }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::PunishSlickfinger, "Der Saatdieb", 5, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        min_level: 3, gold: 60, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Neck]),
        text: "Meine Postkutsche nach Rußwacht ist nicht angekommen. Ein Bauer hat sie gefunden: umgestürzt an der Nordstraße, nicht weit vom Wolfshain, die Pferde fort, der Kutscher auf einen Baum geklettert. Er sitzt immer noch drauf, glaube ich.\n\nDie Graupelze streichen um den Wagen. Verjagt sie und holt den Postsack heraus – da sind Briefe für Rußwacht drin, und Asras Siegel ist auch dabei.",
        summary: "Vertreibt 5 Graupelzwölfe an der Nordstraße und bergt den Postsack aus der umgestürzten Kutsche.",
        progress: "Ohne Post wird es still zwischen Kohlstatt und Rußwacht. Zu still.",
        complete: "Der Postsack! Ein bisschen angeknabbert, aber die Siegel sind heil. Und der Kutscher kommt auch wieder runter, sagt Ihr? Na, immerhin. Danke, Glutgeweckter.",
        objs: &[
            Obj::Kill { enemies: &[Wolf], count: 5, label: "Graupelzwölfe vertrieben" },
            Obj::Use { x: -266.0, z: 126.0, verb: "Postsack bergen", label: "Postsack geborgen", look: SpotLook::OverturnedCoach },
        ],
        area: area(-274.0, 120.0, 28.0),
        ..q(Q::OverturnedCoach, "Die umgestürzte Kutsche", 5, Meadow, Npc::JorinHerdmoor, Npc::JorinHerdmoor)
    },
    QuestDef {
        prereq: &[Q::SpareSlickfinger], gold: 45, xp_mult: 0.7, reward: Reward::Potions(3),
        text: "Schlickfinger war wieder da! Heute früh, im Schilf am Ostrand der Senke, genau da, wo Ihr ihm das Brot hingelegt habt. Er hat mich angesehen, etwas fallen lassen und ist davongewatschelt.\n\nIch glaube, es ist ein Saatbeutel – einer von Koljas. Holt ihn und bringt ihn Kolja. Vielleicht glaubt er mir dann.",
        summary: "Hebt auf, was Schlickfinger am Ostrand der Schlammsenke zurückgelassen hat, und bringt es Bauer Kolja.",
        progress: "Na? Ist es ein Saatbeutel? Sagt, dass es ein Saatbeutel ist.",
        complete: "Das ist … mein Saatbeutel. Der letzte, der noch fehlte. Und kein Loch drin. Na gut. Na gut! Dann soll der kleine Kerl eben sein Brot haben. Aber sagt Ysolde nicht, dass ich das gesagt habe.",
        objs: &[Obj::Use { x: -95.0, z: 180.0, verb: "Beutel aufheben", label: "Schlickfingers Gabe gefunden", look: SpotLook::SeedBag }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::SlickfingersGift, "Schlickfingers Gabe", 6, Meadow, Npc::Helga, Npc::Tobin)
    },
    // ==================================================================== Flüsterwald
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 120, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Head]),
        text: "Östlich von hier, im Netzgrund, haben sich Netzspinnen eingenistet. Faszinierende Tiere! Leider fressen sie gerade die Waldläufer.\n\nTötet acht von ihnen und verbrennt fünf ihrer Eiernetze – sonst ist der ganze Wald in einem Monat eingesponnen.",
        summary: "Tötet 8 Netzspinnen und verbrennt 5 Eiernetze im Netzgrund.",
        progress: "Spinnen über Spinnen …",
        complete: "Verbrannt und erledigt – genau so soll es sein. Äh, also wissenschaftlich gesehen.",
        objs: &[
            Obj::Kill { enemies: &[Spider], count: 8, label: "Netzspinnen getötet" },
            Obj::Gather { node: NodeKind::WebSac, count: 5, label: "Eiernetze verbrannt" },
        ],
        area: area(-140.0, -100.0, 42.0),
        ..q(Q::WebHollow, "Netzgrund", 7, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 120, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Die Dornlinge im Moosgrund waren einst Hüter dieses Waldes – lebende Bäume, sanft und still. Jetzt sind ihre Herzen schwarz, und sie greifen jeden an, der sich nähert.\n\nEs schmerzt mich, das zu verlangen. Aber erlöst acht von ihnen.",
        summary: "Erlöst 8 verderbte Dornlinge im Moosgrund.",
        progress: "Der Wald stöhnt.",
        complete: "Sie haben ihren Frieden gefunden. Danke. Doch was hat sie verdorben?",
        objs: &[Obj::Kill { enemies: &[Treant], count: 8, label: "Dornlinge erlöst" }],
        area: area(-320.0, -110.0, 42.0),
        ..q(Q::Thornlings, "Verderbte Dornlinge", 7, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 100, reward: Reward::Potions(4),
        text: "Leuchtpilze! Sie wachsen nur dort, wo Magie in den Boden sickert – und ich glaube, sie wachsen gerade überall. Ein schlechtes Zeichen. Oder ein gutes Experiment!\n\nBringt mir acht. Sie leuchten blau-violett, Ihr könnt sie nicht übersehen.",
        summary: "Sammelt 8 Leuchtpilze im Rußwald.",
        progress: "Vorsicht beim Pflücken, sie kitzeln.",
        complete: "Hmm, ja … ja! Die Magie in ihnen ist Schleiermagie. Wie ich befürchtet hatte. Hier, ein paar Tränke für Eure Mühe.",
        objs: &[Obj::Gather { node: NodeKind::GlowShroom, count: 8, label: "Leuchtpilze gesammelt" }],
        area: area(-280.0, -60.0, 60.0),
        ..q(Q::GlowShrooms, "Leuchtpilze", 8, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], min_level: 7, gold: 140, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "Am Banditenpass im Osten lauern Wegelagerer. Sie überfallen jede Karawane nach Rußwacht. Seit zwei Wochen kam kein Mehl mehr durch.\n\nZehn von ihnen. Und passt auf die Schützen auf – sie zielen gut.",
        summary: "Tötet 10 Wegelagerer am Banditenpass.",
        progress: "Die Straße ist noch nicht sicher.",
        complete: "Das wird ihnen eine Lehre sein. Die Karawanen können wieder fahren.",
        objs: &[Obj::Kill { enemies: &[Bandit, BanditArcher], count: 10, label: "Wegelagerer getötet" }],
        area: area(-92.0, -250.0, 36.0),
        ..q(Q::Highwaymen, "Wegelagerer", 8, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], min_level: 7, gold: 130, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Neck]),
        text: "Die Banditen haben unsere Vorräte in ihr Lager geschleppt. Sechs Kisten voller Pfeile, Verbände und Pökelfleisch.\n\nHolt sie zurück, bevor sie alles verkaufen – oder auffressen.",
        summary: "Bergt 6 Vorratskisten aus dem Banditenlager.",
        progress: "Ohne Vorräte halten wir nicht lange durch.",
        complete: "Pfeile, Verbände … und ein halbes Fass Pökelfleisch. Gut gemacht.",
        objs: &[Obj::Gather { node: NodeKind::SupplyCrate, count: 6, label: "Vorratskisten geborgen" }],
        area: area(-92.0, -250.0, 36.0),
        ..q(Q::StolenSupplies, "Gestohlene Vorräte", 8, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::Highwaymen], story: true, gold: 90, xp_mult: 0.8,
        text: "Mein Partner Wendel ist nicht zurückgekehrt. Er wollte den Hexenkreis im Norden auskundschaften – einen alten Steinkreis, an dem nachts violettes Licht flackert.\n\nGeht hin und seht nach. Aber geht nicht allein hinein, wenn Ihr dort Kutten seht.",
        summary: "Erkundet den Hexenkreis im Norden des Rußwalds.",
        progress: "",
        complete: "Wendels Bogen … dann ist er tot. Und diese Kutten, dieses Zeichen. Der Rußkult. Ich muss es Sylva sagen.",
        objs: &[Obj::Explore { x: -130.0, z: -330.0, radius: 18.0, label: "Hexenkreis erkundet" }],
        area: area(-130.0, -330.0, 18.0),
        ..q(Q::WitchCircle, "Spuren im Hexenkreis", 9, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::WitchCircle], story: true, gold: 160, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Der Rußkult. Akolythen in violetten Kutten, die Rituale im Hexenkreis abhalten. Sie verderben den Wald mit ihrer Magie – das erklärt die Dornlinge, die Pilze, alles.\n\nVertreibt sie. Acht Akolythen. Unterbrecht ihre Schattenblitze, wenn Ihr könnt, oder weicht hinter Bäume aus.",
        summary: "Tötet 8 Schleier-Akolythen am Hexenkreis.",
        progress: "Der Kult wächst jeden Tag.",
        complete: "Ihr habt sie zerschlagen. Aber ihr Anführer lebt noch – ich spüre ihn.",
        objs: &[Obj::Kill { enemies: &[Acolyte], count: 8, label: "Akolythen getötet" }],
        area: area(-130.0, -330.0, 32.0),
        ..q(Q::VeilCult, "Der Rußkult", 9, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::RitualStones], story: true, gold: 260, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Trinket]),
        text: "Morthos. Einst ein Gelehrter in Kohlstatt, heute der Hexer des Schleiers. Er ist es, der die Rituale leitet.\n\nTretet ihm im Zentrum des Hexenkreises entgegen. Er ruft Schattenkreise herbei – bleibt nicht darin stehen. Und wenn er schwächer wird, wird er seine Jünger rufen.",
        summary: "Besiegt Morthos den Hexer im Hexenkreis.",
        progress: "Morthos lebt noch …",
        complete: "Morthos ist tot. In seinen Notizen steht ein Ort: Die Rußgruft. Dort liegt der erste Splitter der Glutkrone.\n\nUnd ein Name, auf jeder Seite, wie ein Gebet: Malvoren. Der Schleiergeborene, der vor dreihundert Jahren die Krone zerschlug. Ich hielt ihn für ein Märchen, mit dem man Kinder ins Bett schickt. Morthos nicht.",
        objs: &[Obj::Kill { enemies: &[Morthos], count: 1, label: "Morthos besiegt" }],
        area: area(-130.0, -335.0, 15.0),
        ..q(Q::Morthos, "Morthos der Hexer", 10, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::WebHollow], min_level: 8, gold: 220, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Die Spinnen haben eine Mutter. Natürlich haben sie das! Seidenmutter Ixra, so nennen die Waldläufer sie – ein Ungetüm im tiefsten Netzgrund, im Südosten.\n\nWenn wir sie nicht aufhalten, sind die Spinnen in einem Jahr wieder da. Seid vorsichtig: Sie spinnt Euch fest, wenn Ihr sie lasst.",
        summary: "Tötet Seidenmutter Ixra im tiefen Netzgrund.",
        progress: "Lebt sie noch?",
        complete: "Unglaublich. Unglaublich! Darf ich … nein, natürlich nicht. Aber seht Euch ihre Eier an: viel zu klein für ein Tier wie sie. Ixra war nicht die Älteste. Unten im Netzschlund lebt eine ältere – Waldläuferin Brisa an seinem Tor sagt es schon lange. Danke, Freund.",
        objs: &[Obj::Kill { enemies: &[WebQueen], count: 1, label: "Seidenmutter Ixra getötet" }],
        area: area(-110.0, -55.0, 20.0),
        ..q(Q::SilkMother, "Die Seidenmutter", 10, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::Morthos], story: true, gold: 500, xp_mult: 3.0, min_level: 9, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Die Rußgruft liegt im Nordwesten des Waldes, hinter einem alten Mausoleum. Drei Wächter des Schleiers ruhen dort: Knochenwächter Vardok, die Weinende Witwe und Gruftfürst Azrhan, der den ersten Splitter der Glutkrone hütet.\n\nDies ist der gefährlichste Ort, an den ich Euch je geschickt habe. Füllt Eure Tränke auf. Und kommt zurück.",
        summary: "Dringt in die Rußgruft ein und besiegt ihre drei Wächter.",
        progress: "Die Gruft wartet.",
        complete: "Ihr lebt! Und dieser Splitter … er glüht wie ein kleines Herz. Der erste Teil der Glutkrone ist unser.",
        objs: &[
            Obj::Kill { enemies: &[Vardok], count: 1, label: "Knochenwächter Vardok besiegt" },
            Obj::Kill { enemies: &[Widow], count: 1, label: "Die Weinende Witwe besiegt" },
            Obj::Kill { enemies: &[Azrhan], count: 1, label: "Gruftfürst Azrhan besiegt" },
        ],
        area: area(-338.0, -300.0, 14.0),
        ..q(Q::HollowCrypt, "Die Rußgruft", 11, Crypt, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        min_level: 10, gold: 0, reward: Reward::Mount, xp_mult: 0.8,
        text: "Ihr reist viel, das sehe ich an Euren Stiefeln. Zeit für ein Reittier!\n\nIch züchte Glutrösser – Pferde mit einem Funken der Glut im Blut. Sie fressen nur Sternenhafer, der an Waldrändern wächst. Bringt mir fünf Büschel, dann gehört eines Euch.",
        summary: "Sammelt 5 Büschel Sternenhafer am Waldrand.",
        progress: "Sternenhafer glitzert ein wenig im Licht.",
        complete: "Seht nur, wie es frisst! Es mag Euch. Ab jetzt ruft Ihr es jederzeit zu Euch. Gute Reise!",
        objs: &[Obj::Gather { node: NodeKind::StarOat, count: 5, label: "Sternenhafer gesammelt" }],
        area: area(-235.0, 20.0, 60.0),
        ..q(Q::EmberSteed, "Ein Ross aus Glut", 10, Forest, Npc::JorinDornwacht, Npc::JorinDornwacht)
    },
    QuestDef {
        prereq: &[Q::HollowCrypt], story: true, gold: 100, xp_mult: 0.8, min_level: 10,
        text: "Der zweite Splitter liegt in der Schlackenöde, weit im Osten. Doch bevor Ihr dorthin zieht: Unsere Späher melden, dass der Rußkult Glut aus dem Land schafft – auf Schmugglerschiffen, über die Brandküste im Westen.\n\nSeit dem Neumond ist dort das große Leuchtfeuer erloschen, und die Hafenmeisterin von Brandhafen bittet um Hilfe. Folgt der Weststraße bis ans Meer. Brina erwartet Euch.",
        summary: "Reist nach Brandhafen an der Brandküste und sprecht mit Hafenmeisterin Brina.",
        progress: "",
        complete: "Ihr seid der Glutgeweckte? Bei allen Gezeiten – Ihr kommt keinen Tag zu früh. Seht Euch um: halbe Netze, leere Kais, und nachts kein Licht am Kap.",
        objs: &[Obj::Talk { npc: Npc::Brina, label: "Mit Hafenmeisterin Brina gesprochen" }],
        area: area(-664.0, 48.0, 10.0),
        ..q(Q::ToCinderhold, "Zur Brandküste", 11, Forest, Npc::Sylva, Npc::Brina)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::VeilCult], story: true, gold: 140, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Neck]),
        text: "Wendel hat sich Notizen gemacht, bevor sie ihn erwischt haben. Ich hab sie in seinem Köcher gefunden. Drei Steine im Hexenkreis tragen Siegel des Schleiers – aus ihnen trinkt Morthos seine Kraft, Nacht für Nacht.\n\nSolange die Siegel halten, ist er kaum zu töten. Geht hin und brecht sie. Alle drei. Für Wendel.",
        summary: "Brecht die Siegel an den drei Ritualsteinen des Hexenkreises.",
        progress: "Die Steine summen, wenn man ihnen nahe kommt. Lasst Euch davon nicht aufhalten.",
        complete: "Drei Siegel gebrochen. Ich hab das violette Licht von hier aus flackern und verlöschen sehen. Jetzt ist Morthos nur noch ein Mann in einer Kutte. Geht zu Sylva – sie wird wissen wollen, dass seine Zeit gekommen ist.",
        objs: &[
            Obj::Use { x: -154.0, z: -326.0, verb: "Siegel brechen", label: "Siegel am Moosstein gebrochen", look: SpotLook::MossStone },
            Obj::Use { x: -106.0, z: -336.0, verb: "Siegel brechen", label: "Siegel am Blutstein gebrochen", look: SpotLook::BloodStone },
            Obj::Use { x: -128.0, z: -306.0, verb: "Siegel brechen", label: "Siegel am Schattenstein gebrochen", look: SpotLook::ShadowStone },
        ],
        area: area(-130.0, -325.0, 30.0),
        ..q(Q::RitualStones, "Die Siegel des Hexenkreises", 9, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        min_level: 10, gold: 120, xp_mult: 0.8, reward: Reward::Potions(5),
        text: "Schnell, schnell! Eine Waldläuferin – Bren, die mit den Sternenhafer-Säcken – ist am Waldrand gebissen worden. Von einer Netzspinne, so groß wie ein Hund, sagt der Bote. Das Gift wandert langsam, aber es wandert.\n\nHier, das Gegengift. Frisch gemischt, es hält nicht lange. Reitet zum Waldrand bei den Sternenhaferwiesen, so schnell Ihr könnt. Und verschüttet nichts!",
        summary: "Bringt das Gegengift zu Waldläuferin Bren am Waldrand, bevor die Zeit abläuft.",
        progress: "Lauft! Oder besser: reitet!",
        complete: "Sie lebt? Sie lebt! Bren hat einen Boten geschickt, noch bevor Ihr zurück wart: Sie schuldet Euch ein Fass Sternenhafer. Ich schulde Euch diese Tränke. Gut gemischt, wenn ich das sagen darf.",
        objs: &[Obj::Courier { x: -238.0, z: -5.0, radius: 10.0, secs: 66.0, label: "Gegengift überbracht", to: Waiting::BittenRanger }],
        area: area(-238.0, -5.0, 12.0),
        ..q(Q::Antidote, "Gegengift", 10, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::StolenSupplies], gold: 150, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::OffHand]),
        text: "Kohlstatt schickt uns endlich eine neue Karawane: Mehl, Pfeile, Lampenöl. Sie lagert heute Nacht an der Waldstraße, kurz vor dem Tor, weil die Ochsen nicht mehr können.\n\nDie Wegelagerer wissen das. Die wissen immer alles. Geht zum Lager und haltet es, bis die Wagen drin sind. Ich schätze, sie kommen in drei Haufen – erst die Mutigen, dann die Dummen, dann alle.",
        summary: "Verteidigt das Karawanenlager an der Waldstraße gegen 3 Angriffe der Wegelagerer.",
        progress: "Ohne diese Karawane hungern wir bis zum Frühling.",
        complete: "Kein Sack verloren, kein Ochse geklaut. Die Karawanenführerin hat gefragt, ob Ihr zu verkaufen seid. Ich hab gesagt: nein. Aber das hier dürft Ihr behalten.",
        objs: &[Obj::Defend { x: -236.0, z: -102.0, radius: 14.0, foes: &[Bandit, BanditArcher], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::CaravanCamp }],
        area: area(-236.0, -102.0, 20.0),
        ..q(Q::ForestCaravan, "Die Karawane aus Kohlstatt", 9, Forest, Npc::Edda, Npc::Edda)
    },
    QuestDef {
        min_level: 7, gold: 130, xp_mult: 0.9, reward: Reward::Choice(&[Slot::Ring, Slot::Trinket, Slot::Shoulders]),
        text: "Jede Nacht, wenn ich das Feuer schüre, hör ich ihn: ein Heulen, tiefer als das der anderen. Die Waldläufer nennen ihn Nachtfang. Ein Wolf mit einem Fell schwarz wie verkohltes Holz und Augen, die im Dunkeln glühen wie Kohlen.\n\nEr führt das Rudel an der Straße zur Gruft. Zwei Holzfäller hat er schon geholt. Holt Ihr ihn – dann schläft hier wieder jemand.",
        summary: "Erlegt den Wolf Nachtfang an der Straße zur Rußgruft.",
        progress: "Hört Ihr? Da ist er wieder.",
        complete: "Nachtfang? Ihr habt ihn wirklich erwischt? Dann bekommt Ihr heute den besten Platz am Feuer. Und das hier – das haben die Holzfäller für den zusammengelegt, der ihn erlegt.",
        objs: &[Obj::Hunt { en: Wolf, name: "Nachtfang", x: -305.0, z: -240.0, label: "Nachtfang erlegt" }],
        area: area(-300.0, -238.0, 26.0),
        ..q(Q::Nightfang, "Nachtfang", 9, Forest, Npc::Ulf, Npc::Ulf)
    },
    QuestDef {
        min_level: 6, gold: 100, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Head]),
        text: "Die Waldstraße frisst Räder. Wurzeln, Steine, Schlaglöcher – zwei Kutschen stehen bei mir mit gebrochenen Speichen, und das Holz aus Kohlstatt kommt nicht durch, solange die Wegelagerer am Pass sitzen.\n\nAm Weg zum Banditenpass liegen gefallene Eichen. Schlagt mir sechs gute Stücke Eichenholz. Daraus mache ich Speichen, die noch meine Enkel fahren.",
        summary: "Schlagt 6 Stücke Eichenholz bei den gefallenen Eichen am Weg zum Banditenpass.",
        progress: "Gerade gewachsen, ohne Astlöcher, wenn's geht.",
        complete: "Schönes Holz! Das wird halten. Die Kutschen fahren bald wieder – und für Euch hab ich etwas Besseres als eine Freifahrt.",
        objs: &[Obj::Gather { node: NodeKind::OakLog, count: 6, label: "Eichenholz geschlagen" }],
        area: area(-150.0, -260.0, 30.0),
        ..q(Q::WheelSpokes, "Speichen aus Eiche", 8, Forest, Npc::JorinDornwacht, Npc::JorinDornwacht)
    },
    // ==================================================================== Aschenöde
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 200, reward: Reward::Choice(&[Slot::Hands, Slot::Legs, Slot::Head]),
        text: "Die Glutspalten westlich der Feste speien Glutlinge aus – kleine Feuerelementare, wild und hungrig. Früher kamen sie einmal im Jahr. Jetzt jeden Tag.\n\nBekämpft Feuer mit Feuer – oder mit Stahl. Zehn Stück. Und geht nicht zu nah ran, wenn sie aufflammen!",
        summary: "Löscht 10 Glutlinge in den Glutspalten.",
        progress: "Es wird heißer, nicht wahr?",
        complete: "Gut gemacht! Die Spalten beruhigen sich schon ein wenig.",
        objs: &[Obj::Kill { enemies: &[Glutling], count: 10, label: "Glutlinge gelöscht" }],
        area: area(150.0, 120.0, 45.0),
        ..q(Q::FireVsFire, "Feuer gegen Feuer", 16, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 190, reward: Reward::Potions(5),
        text: "Aschenskorpione! Ihr Gift ist das Beste, was es für Tinkturen gibt. Und ich meine wirklich das Beste – es heilt fast alles, wenn man es richtig verdünnt. Und tötet fast alles, wenn nicht.\n\nIn der Skorpionsenke im Südosten gibt es genug davon. Sechs Giftdrüsen, bitte!",
        summary: "Sammelt 6 Giftdrüsen von Aschenskorpionen.",
        progress: "Nicht stechen lassen!",
        complete: "Perfekt! Hier, nehmt ein paar meiner besten Tränke. Garantiert explosionsfrei. Fast.",
        objs: &[Obj::Collect { key: "q_venom", name: "Giftdrüse", glyph: Glyph::Drop, count: 6, from: &[Scorpion], chance: 0.6 }],
        area: area(330.0, 300.0, 45.0),
        ..q(Q::ScorpionVenom, "Skorpiongift", 16, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 210, reward: Reward::Choice(&[Slot::OffHand, Slot::Shoulders, Slot::Feet]),
        text: "Unsere alten Außenschmieden in den Glutspalten glühen über. Die Runen, die sie kühlen sollten, sind erloschen. Wenn eine davon platzt, fliegt die halbe Senke in die Luft.\n\nGeht hin und erneuert die Kühlrunen an fünf Essen. Einfach die Hand drauf – die Glut in Euch erledigt den Rest.",
        summary: "Kühlt 5 überhitzte Essen in den Glutspalten.",
        progress: "Hört Ihr das Zischen? Das ist nicht gut.",
        complete: "Ihr habt sie gekühlt! Die Glut gehorcht Euch wirklich. Hier, ein Stück aus meiner Esse.",
        objs: &[Obj::Gather { node: NodeKind::EmberForge, count: 5, label: "Essen gekühlt" }],
        area: area(150.0, 120.0, 45.0),
        ..q(Q::CoolTheForges, "Kühlrunen", 17, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::FireVsFire], story: true, gold: 260, reward: Reward::Choice(&[Slot::Chest, Slot::MainHand, Slot::Ring]),
        text: "Der Aschenkult – Menschen, die das Feuer anbeten und den Schleier um Hilfe angerufen haben. Der Schleier hat ihnen etwas versprochen: Wenn die Weltenglut erlischt, gehört jedes Feuer, das übrig bleibt, ihnen. Ihr Lager liegt im Osten, und ihre Trommeln rufen jede Nacht neue Anhänger herbei.\n\nZerschlagt sie, bevor sie bereit sind. Zehn Kultisten oder Schläger – und zerschlagt ihre zwei großen Trommeln. Die Schläger schlagen hart – weicht ihren Hieben aus.",
        summary: "Tötet 10 Anhänger des Aschenkults in ihrem Lager und zerschlagt ihre 2 Kulttrommeln.",
        progress: "Die Trommeln des Kults schlagen lauter.",
        complete: "Ihr habt ihr Lager in Asche gelegt, und die Trommeln schweigen. Passend. Doch ihr Herr lebt noch.",
        objs: &[
            Obj::Kill { enemies: &[AshCultist, AshBrute], count: 10, label: "Kultanhänger getötet" },
            Obj::Use { x: 332.0, z: 140.0, verb: "Kulttrommel zerschlagen", label: "Erste Kulttrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Use { x: 342.0, z: 165.0, verb: "Kulttrommel zerschlagen", label: "Zweite Kulttrommel zerschlagen", look: SpotLook::CultDrum },
        ],
        area: area(340.0, 150.0, 38.0),
        ..q(Q::AshCult, "Der Aschenkult", 18, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::CoolTheForges], gold: 230, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::Trinket]),
        text: "Eine unserer Karawanen wurde auf der Straße nach Norden überfallen. Die Kisten liegen verstreut im Geröll östlich der Straße.\n\nSammelt sechs davon ein. Wer weiß, was die Kultisten sonst damit anstellen.",
        summary: "Bergt 6 verlorene Frachtkisten an der Nordstraße.",
        progress: "Runenstahl ist zu wertvoll, um ihn zu verlieren.",
        complete: "Alle sechs! Ihr habt Euch eine Belohnung verdient.",
        objs: &[Obj::Gather { node: NodeKind::CargoCrate, count: 6, label: "Frachtkisten geborgen" }],
        area: area(300.0, 50.0, 45.0),
        ..q(Q::LostCargo, "Verlorene Fracht", 18, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::ScorpionVenom], min_level: 17, gold: 320, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Head]),
        text: "Ich brauche … ähm … nur eine winzige Probe Lavawurmblut. Von Magmar. Dem größten Lavawurm, den die Öde je gesehen hat. Er gräbt sich im Süden durch die Lavafelder.\n\nKeine Sorge, er ist eigentlich ganz harmlos! Außer wenn er auftaucht. Oder Feuer spuckt. Oder Euch sieht.",
        summary: "Erlegt Magmar den Lavawurm im Süden der Schlackenöde.",
        progress: "Und? Und? Habt Ihr das Blut?",
        complete: "Es brodelt noch! Fantastisch! Ihr seid der mutigste – oder verrückteste – Mensch, den ich kenne.",
        objs: &[Obj::Kill { enemies: &[Magmar], count: 1, label: "Magmar erlegt" }],
        area: area(70.0, 340.0, 25.0),
        ..q(Q::Magmar, "Magmar der Lavawurm", 19, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::AshCult], story: true, gold: 150, xp_mult: 0.8,
        text: "Die Kultisten sprachen von ihrem Herrn: Ignarok, Herzog der Asche. Ein Feuerriese, den der Schleier aus der Tiefe gerufen hat. Er trägt den zweiten Splitter in seiner Brust.\n\nSein Thron liegt im Süden, über dem Lavasee. Späht ihn aus – aber greift nicht allein an, bevor Ihr bereit seid.",
        summary: "Erkundet den Thron des Ignarok im Süden.",
        progress: "",
        complete: "Ihr habt ihn gesehen? Dann wisst Ihr, was uns erwartet. Bereitet Euch vor, Glutgeweckter.",
        objs: &[Obj::Explore { x: 150.0, z: 330.0, radius: 22.0, label: "Thron des Ignarok erkundet" }],
        area: area(150.0, 340.0, 22.0),
        ..q(Q::HeartOfFire, "Das Herz des Feuers", 19, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::HeartOfFire], story: true, gold: 600, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Shoulders]),
        text: "Es ist Zeit. Ignarok wartet auf seinem Thron. Er wird Glut vom Himmel regnen lassen – wo der Boden rot leuchtet, schlägt Feuer ein. Und wenn er wütend wird, bleibt nicht vor ihm stehen.\n\nHolt Euch den Splitter, Glutgeweckter. Für Schlackenfeste. Für Ascharon.",
        summary: "Besiegt Ignarok, Herzog der Asche, und bergt den zweiten Splitter.",
        progress: "Der Thron des Ignarok glüht.",
        complete: "Bei Bart und Esse – Ihr habt es geschafft! Der zweite Splitter … Schlackenfeste steht für immer in Eurer Schuld.",
        objs: &[Obj::Kill { enemies: &[Ignarok], count: 1, label: "Ignarok besiegt" }],
        area: area(150.0, 345.0, 18.0),
        ..q(Q::Ignarok, "Ignarok, Herzog der Asche", 20, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::Ignarok], story: true, gold: 150, xp_mult: 0.8,
        text: "Der letzte Splitter liegt im Norden, im ewigen Eis der Eiszacken. Jarl Hrodgar von Weißwacht hat nach Hilfe geschickt – eine Frostkönigin bedroht seine Stadt.\n\nNehmt die Straße nach Norden. Und packt warm ein.",
        summary: "Reist nach Weißwacht und sprecht mit Jarl Hrodgar.",
        progress: "",
        complete: "Brakk schickt Euch? Gut. Wir brauchen jemanden, der Feuer im Herzen trägt.",
        objs: &[Obj::Talk { npc: Npc::Hrodgar, label: "Mit Jarl Hrodgar gesprochen" }],
        area: area(220.0, -226.0, 10.0),
        ..q(Q::ToRimeguard, "Nach Weißwacht", 20, Ashen, Npc::Brakk, Npc::Hrodgar)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 180, xp_mult: 0.7, reward: Reward::Potions(5),
        text: "Brandsalbe! Die Späher kommen mit Blasen bis zu den Ellbogen von den Lavafeldern zurück, und meine Salbe ist alle. Ich brauche Feuerdorn – ein zähes kleines Kraut, das nur dort wächst, wo der Boden schon einmal gebrannt hat.\n\nZwischen der Feste und den Lavafeldern gibt es genug davon. Sechs Zweige. Und nicht die Dornen anfassen. Oder doch – dann wisst Ihr gleich, wofür die Salbe gut ist.",
        summary: "Sammelt 6 Zweige Feuerdorn zwischen Schlackenfeste und den Lavafeldern.",
        progress: "Feuerdorn erkennt man daran, dass er zurückbeißt.",
        complete: "Prachtvoll! Die riechen ja noch nach Rauch. Daraus koche ich die Salbe – und Ihr bekommt die ersten Tränke aus dem neuen Kessel. Garantiert explosionsfrei. Diesmal wirklich.",
        objs: &[Obj::Gather { node: NodeKind::Firethorn, count: 6, label: "Feuerdorn gesammelt" }],
        area: area(180.0, 260.0, 30.0),
        ..q(Q::Firethorn, "Feuerdorn", 16, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::Firethorn], gold: 200, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Neck]),
        text: "Die Salbe ist fertig – und gerade rechtzeitig. Ein Späher von Brakk liegt draußen am Rand der Lavafelder, verbrannt von Kopf bis Fuß. Seine Kameraden trauen sich nicht, ihn zu bewegen.\n\nDas Dumme ist: Die Salbe wirkt nur, solange sie kühl ist, und hier draußen ist nichts kühl. Nehmt den Tiegel und reitet, so schnell Ihr könnt. Wenn sie zerläuft, ist sie nur noch Fett.",
        summary: "Bringt Pips Brandsalbe zum verwundeten Späher am Rand der Lavafelder, bevor sie zerläuft.",
        progress: "Lauft! Die Salbe schmilzt schon, wenn man sie nur ansieht!",
        complete: "Er wird wieder? Ha! Ich wusste es. Na ja, ich hab es gehofft. Na ja, ich hab es mir sehr gewünscht. Hier, für Eure schnellen Beine.",
        objs: &[Obj::Courier { x: 200.0, z: 315.0, radius: 10.0, secs: 57.0, label: "Brandsalbe überbracht", to: Waiting::BurntScout }],
        area: area(200.0, 315.0, 12.0),
        ..q(Q::BurnSalve, "Die Brandsalbe", 17, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::ScorpionVenom], gold: 190, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Shoulders]),
        text: "Ohne gutes Wasser kein gutes Glutbier. Und ohne Glutbier keine guten Zwerge. Die einzige süße Quelle in der ganzen Öde sprudelt draußen auf halbem Weg zur Skorpionsenke – und der Aschenkult hat sie vergiftet. Seitdem trinken wir Regenwasser. Es regnet hier nie.\n\nPip hat aus Euren Giftdrüsen ein Gegenmittel gebraut. Gießt es in die Quelle. Dann braue ich Euch ein Fass, das Ihr nie vergesst.",
        summary: "Gießt Pips Gegenmittel in die vergiftete Quelle auf dem Weg zur Skorpionsenke.",
        progress: "Ein Zwerg ohne Bier ist wie eine Esse ohne Feuer. Traurig und kalt.",
        complete: "Klar wie Bergkristall, sagt mein Lehrling! Das erste Fass setze ich heute noch an. Und weil Ihr nicht warten wollt, bis es fertig ist – nehmt das hier.",
        objs: &[Obj::Use { x: 280.0, z: 280.0, verb: "Gegenmittel eingießen", label: "Gegenmittel in die Quelle gegossen", look: SpotLook::FoulSpring }],
        area: area(280.0, 280.0, 14.0),
        ..q(Q::PoisonedSpring, "Die vergiftete Quelle", 17, Ashen, Npc::Dorrin, Npc::Dorrin)
    },
    QuestDef {
        prereq: &[Q::LostCargo], gold: 240, xp_mult: 0.8, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::MainHand]),
        text: "Die verlorene Fracht ist geborgen, dank Euch. Jetzt bringe ich sie nach Weißwacht – auf meinen Widdern, über die Nordstraße. Aber die Kultisten haben einmal zugeschlagen, und sie werden es wieder tun.\n\nMein Zug rastet an der Straße bei den Felsen, wo die Widder ein letztes Mal saufen. Haltet dort mit uns aus, bis die Herde getränkt ist. Und wenn die Kutten kommen: Zeigt ihnen, wem die Straße gehört.",
        summary: "Verteidigt Holms Widderkarawane an der Nordstraße gegen 3 Angriffe des Aschenkults.",
        progress: "Ein Widder ohne Wasser ist ein störrischer Widder. Und ein toter, wenn die Kultisten kommen.",
        complete: "Getränkt, beladen, unterwegs! Der Zug ist schon hinter dem Hügel. Meine Widder sind Euch dankbar – und ich auch. Nehmt das, aus der Fracht. Kara wird es nicht vermissen.",
        objs: &[Obj::Defend { x: 285.0, z: 95.0, radius: 14.0, foes: &[AshCultist, AshBrute], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::RamTrain }],
        area: area(285.0, 95.0, 20.0),
        ..q(Q::RamCaravan, "Die Widderkarawane", 18, Ashen, Npc::JorinGlutfeste, Npc::JorinGlutfeste)
    },
    QuestDef {
        prereq: &[Q::AshCult], gold: 260, xp_mult: 0.9, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Unter den Schlägern des Kults ist einer, den ich kenne. Grimm. Er war mein Lehrling, der beste, den ich je hatte – bis er sich am Amboss die Hand verbrannt hat und die Kultisten ihm versprachen, dass das Feuer ihm nie wieder wehtut.\n\nJetzt nennen sie ihn Narbenhauer. Er streift am Rand ihres Lagers umher und schlägt mit einem Hammer, den ich geschmiedet habe. Bringt ihn mir nicht zurück. Bringt mir den Hammer.",
        summary: "Stellt Narbenhauer Grimm am Rand des Kultlagers der Asche.",
        progress: "Ich habe ihm beigebracht, wie man zuschlägt. Passt auf.",
        complete: "Das ist mein Hammer. Die Kerbe am Stiel, die hat er reingeschnitzt, am ersten Tag. … Danke. Nehmt das. Es ist das Beste, was diese Esse je verlassen hat – er hätte gewollt, dass es jemand trägt, der es verdient.",
        objs: &[Obj::Hunt { en: AshBrute, name: "Narbenhauer Grimm", x: 368.0, z: 172.0, label: "Narbenhauer Grimm gestellt" }],
        area: area(360.0, 165.0, 22.0),
        ..q(Q::Scarhewer, "Narbenhauer Grimm", 18, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::FireVsFire], gold: 250, xp_mult: 0.8, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Legs]),
        text: "Nördlich der Feste, an der Straße nach Weißwacht, liegt die alte Mine meines Großvaters. Seit hundert Jahren leer – dachte ich. Gestern kam Rauch aus dem Stollen. Glutlinge, sagen die Späher, ein ganzes Nest.\n\nWenn sie sich dort vermehren, haben wir sie bald auf der Nordstraße. Seht nach, wie schlimm es ist, und löscht, was Ihr findet. Acht von den kleinen Biestern sollten den Rest lehren, wo sie hingehören.",
        summary: "Erkundet die alte Mine an der Nordstraße und löscht 8 Glutlinge darum herum.",
        progress: "Mein Großvater hat in dieser Mine Gold gefunden. Ich will dort keine Glutlinge finden.",
        complete: "Ein Nest, sagt Ihr? Und jetzt ein leeres Nest. Gut. Ich lasse den Stollen zumauern – mit einem Stein, auf dem Euer Name steht.",
        objs: &[
            Obj::Explore { x: 305.0, z: 52.0, radius: 12.0, label: "Alte Mine erkundet" },
            Obj::Kill { enemies: &[Glutling], count: 8, label: "Glutlinge gelöscht" },
        ],
        area: area(312.0, 46.0, 30.0),
        ..q(Q::OldMine, "Die alte Mine", 19, Ashen, Npc::Brakk, Npc::Brakk)
    },
    // ==================================================================== Frostgipfel
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 300, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Head]),
        text: "Die Frostwölfe an den Heulenden Hängen jagen unsere Jäger. Normalerweise sind wir die Jäger und sie die Beute.\n\nStellt das Gleichgewicht wieder her. Zehn Wölfe.",
        summary: "Erlegt 10 Frostwölfe an den Heulenden Hängen.",
        progress: "Hört Ihr sie heulen?",
        complete: "Gute Jagd! Die Hänge sind wieder sicherer.",
        objs: &[Obj::Kill { enemies: &[FrostWolf], count: 10, label: "Frostwölfe erlegt" }],
        area: area(130.0, -130.0, 45.0),
        ..q(Q::HowlingSlopes, "Heulende Hänge", 21, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 300, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Yetifelle sind die wärmsten der Welt. Und Weißwacht friert. Die Yetis in den Höhlen im Osten sind zwar groß, aber nicht klug.\n\nSechs Felle. Und duckt Euch, wenn sie mit den Fäusten auf den Boden schlagen.",
        summary: "Sammelt 6 Yetifelle in den Yetihöhlen.",
        progress: "Es wird nicht wärmer.",
        complete: "Prächtig! Die Kinder der Stadt werden diesen Winter nicht frieren.",
        objs: &[Obj::Collect { key: "q_yetipelt", name: "Yetifell", glyph: Glyph::Paw, count: 6, from: &[Yeti], chance: 0.65 }],
        area: area(330.0, -150.0, 40.0),
        ..q(Q::YetiPelts, "Yetifelle", 21, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 310, reward: Reward::Potions(5),
        text: "Im Gefrorenen See liegen Seelen gefangen – Jäger, Fischer, Kinder, die das Eis verschluckt hat, seit die Frostkönigin erwachte. Ich höre sie nachts.\n\nGeht hin. Legt Eure glühende Hand auf das Eis über ihnen und befreit sie. Sechs Seelen, Glutgeweckter.",
        summary: "Befreit 6 gefrorene Seelen am Gefrorenen See.",
        progress: "Sie rufen noch immer.",
        complete: "Ich höre sie nicht mehr weinen. Ich höre sie … danken.",
        objs: &[Obj::Gather { node: NodeKind::FrozenSoul, count: 6, label: "Seelen befreit" }],
        area: area(300.0, -320.0, 45.0),
        ..q(Q::FrozenSouls, "Gefrorene Seelen", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::FrozenSouls], gold: 330, reward: Reward::Choice(&[Slot::Ring, Slot::OffHand, Slot::Neck]),
        text: "Die Eisgeister sind die Diener der Frostkönigin. Sie bewachen den See und sammeln neue Seelen für sie.\n\nZerschlagt acht von ihnen. Feuer wirkt Wunder gegen sie – fast so gut wie gegen schlechte Laune.",
        summary: "Zerschlagt 8 Eisgeister am Gefrorenen See.",
        progress: "Ihre Kälte kriecht bis hierher.",
        complete: "Der See ist still. Die Frostkönigin wird es spüren.",
        objs: &[Obj::Kill { enemies: &[IceWraith], count: 8, label: "Eisgeister zerschlagen" }],
        area: area(300.0, -320.0, 45.0),
        ..q(Q::IceWraiths, "Eisgeister", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::HowlingSlopes], gold: 340, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Trinket]),
        text: "Reiftrolle! Sie haben sich im Westen festgesetzt und blockieren den Pass zum Kristallpalast. Riesige, dumme, gefährliche Brocken.\n\nSechs davon. Wir brauchen den Pass frei, wenn wir zur Königin wollen.",
        summary: "Tötet 6 Reiftrolle am Westpass.",
        progress: "Der Pass ist noch blockiert.",
        complete: "Der Weg zum Palast ist frei. Jetzt gibt es kein Zurück mehr.",
        objs: &[Obj::Kill { enemies: &[FrostTroll], count: 6, label: "Reiftrolle getötet" }],
        area: area(95.0, -290.0, 40.0),
        ..q(Q::FrostTrolls, "Reiftrolle", 22, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::FrostTrolls, Q::IceWraiths], story: true, gold: 200, xp_mult: 0.8,
        text: "Der Kristallpalast ragt im Nordwesten aus dem Eis – ein Gefängnis aus gefrorenem Licht. Dort sitzt Ysolde, die Frostkönigin, auf einem Thron aus Splittern.\n\nGeht hin und seht ihn Euch an. Dann kommt zurück. Wir planen den Angriff gemeinsam.",
        summary: "Erkundet den Kristallpalast.",
        progress: "",
        complete: "Ihr habt sie gesehen. Und sie Euch. Jetzt gibt es keinen Aufschub mehr.",
        objs: &[Obj::Explore { x: 150.0, z: -345.0, radius: 22.0, label: "Kristallpalast erkundet" }],
        area: area(150.0, -350.0, 22.0),
        ..q(Q::CrystalPalace, "Der Kristallpalast", 23, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::CrystalPalace], story: true, gold: 800, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Chest, Slot::OffHand, Slot::Trinket]),
        text: "Ysolde war einst Runas Schwester – eine Seherin wie sie. Der Schleier hat ihr den dritten Splitter ins Herz gepflanzt, und er hat sie in Eis verwandelt.\n\nBesiegt sie. Befreit sie. Weicht den Eisstürmen aus, und wenn sie ihre Nova vorbereitet: lauft.",
        summary: "Besiegt Ysolde, die Frostkönigin, im Kristallpalast.",
        progress: "Der Palast leuchtet kalt.",
        complete: "Es ist vorbei. Runa weint – aber ich glaube, vor Erleichterung. Der dritte Splitter ist Euer.",
        objs: &[Obj::Kill { enemies: &[Ysolde], count: 1, label: "Ysolde besiegt" }],
        area: area(150.0, -355.0, 18.0),
        ..q(Q::Ysolde, "Ysolde, die Frostkönigin", 23, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::Ysolde, Q::Ignarok, Q::HollowCrypt, Q::Vael], story: true, gold: 300, min_level: 28, xp_mult: 1.0,
        text: "Drei Splitter – und Vaels Schlüssel. Ich kann die Splitter fühlen, selbst von hier. Sie singen.\n\nGeht zum Schwelsee in der Mitte der Welt. Glutwächterin Amalie hütet dort die Brücke zum Schleierturm. Mit den Splittern und dem Schlüssel könnt Ihr die Barriere durchschreiten.",
        summary: "Bringt die drei Splitter zu Glutwächterin Amalie am Schwelsee.",
        progress: "",
        complete: "Die Splitter … sie formen sich zur Krone, in Euren Händen! Die Barriere fällt. Malvoren erwartet Euch, Glutgeweckter.",
        objs: &[Obj::Talk { npc: Npc::EmberWarden, label: "Mit Glutwächterin Amalie gesprochen" }],
        area: area(6.0, 108.0, 10.0),
        ..q(Q::TheEmberCrown, "Die Glutkrone", 30, Lake, Npc::Sela, Npc::EmberWarden)
    },
    QuestDef {
        prereq: &[Q::TheEmberCrown], story: true, gold: 2000, xp_mult: 4.0, min_level: 29, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Malvoren, der Schleiergeborene. Er zerschlug die Krone vor dreihundert Jahren und hat seitdem gewartet – im Turm, im Dunkeln, zwischen den Welten.\n\nEr wird Schatten werfen, Echos rufen und am Ende versuchen, alles Licht zu verschlingen. Wenn die Dunkelheit kommt: Sucht die Glutlichter. Steht im Licht.\n\nFür Ascharon.",
        summary: "Besiegt Malvoren den Schleiergeborenen im Schleierturm.",
        progress: "Der Turm wartet.",
        complete: "Ihr habt es vollbracht. Die Weltenglut brennt wieder, und ganz Ascharon wird Euren Namen kennen, Glutgeweckter.\n\nDoch seht – über dem Turm steigen Lichter auf und ziehen davon, nach Norden. Kommt zu mir, wenn Ihr wieder bei Atem seid.",
        objs: &[Obj::Kill { enemies: &[Malvoren], count: 1, label: "Malvoren besiegt" }],
        area: area(0.0, 0.0, 20.0),
        ..q(Q::Malvoren, "Der Schleiergeborene", 30, Lake, Npc::EmberWarden, Npc::EmberWarden)
    },
    QuestDef {
        prereq: &[Q::Malvoren], min_level: 29, gold: 200, xp_mult: 0.3,
        text: "Bevor Ihr weiterzieht: In Kohlstatt wartet jemand auf diese Nachricht, seit Ihr bei ihr am Glutschrein erwacht seid: Älteste Asra. Wir Hüterinnen der Glut kennen einander: Sie hat das Zeichen des Schleiers auf Grubbels Amulett erkannt, lange bevor Ihr wusstet, was es bedeutet – und Euch trotzdem losgeschickt.\n\nGeht heim nach Kohlstatt. Sagt es ihr selbst. Das seid Ihr ihr schuldig.",
        summary: "Kehrt nach Kohlstatt zurück und erzählt Ältester Asra von Malvorens Fall.",
        progress: "",
        complete: "Ihr seid zurück. Ihr seid wirklich zurück … Setzt Euch. Ich schulde Euch eine Geschichte.\n\nAls ich ein Mädchen war, kam der Schleier schon einmal nach Kohlstatt – nicht mit Heeren, sondern mit einem Lächeln und einem Amulett wie dem, das Grubbel trug. Meine Lehrmeisterin nahm es an. Ein Jahr später war die Glut im Schrein fast erloschen, und sie mit ihr. Ich habe den Schrein mit eigenen Händen wieder angefacht und geschworen, dass dieses Zeichen nie wieder durch unser Tor kommt.\n\nAls Ihr mir Grubbels Amulett gebracht habt, wusste ich: Den Schwur konnte ich nicht halten. Nur Ihr. Danke, Kind der Glut.",
        objs: &[Obj::Talk { npc: Npc::Maren, label: "Mit Ältester Asra gesprochen" }],
        ..q(Q::HomeToHerdmoor, "Heimkehr nach Kohlstatt", 30, Lake, Npc::EmberWarden, Npc::Maren)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 280, reward: Reward::Potions(6),
        text: "Die Wachen am Westpass frieren sich seit drei Tagen die Bärte ab, während sie die Reiftrolle beobachten. Ich hab ihnen einen Kessel Met gewärmt – mit Honig und Glutpfeffer. Das hält einen Mann bis zum Morgen warm.\n\nAber nur, solange er heiß ist. Kalter Met ist hier oben nur Eis mit Geschmack. Bringt den Kessel zum Wachposten am Pass, bevor er auskühlt.",
        summary: "Bringt den heißen Met zu den Wachen am Westpass, bevor er auskühlt.",
        progress: "Schneller! Ich seh ihn noch dampfen – das heißt, er kühlt aus!",
        complete: "Noch warm, sagen sie? Dann haben die Jungs heute Nacht etwas zum Singen. Und Ihr trinkt bei mir, solange Ihr in Weißwacht seid – auf Kosten des Hauses.",
        objs: &[Obj::Courier { x: 140.0, z: -278.0, radius: 10.0, secs: 52.0, label: "Met überbracht", to: Waiting::PassWatch }],
        area: area(140.0, -278.0, 12.0),
        ..q(Q::HotMead, "Heißer Met", 21, Frost, Npc::Sigrun, Npc::Sigrun)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 280, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::OffHand]),
        text: "Meine Schlitten laufen auf Kufen aus Kiefer, und Kiefer bricht bei dieser Kälte wie Glas. Was ich brauche, ist Schattenholz: schwarz, zäh, und es wird nur härter, je kälter es ist.\n\nAn der Straße nach Schlackenfeste stehen ein paar alte Schattenholzstämme. Schlagt mir fünf. Dann fahren meine Schlitten bis zum Kristallpalast und wieder zurück.",
        summary: "Schlagt 5 Schattenholzstämme an der Straße nach Schlackenfeste.",
        progress: "Schattenholz klingt wie Eisen, wenn man draufklopft. Daran erkennt Ihr es.",
        complete: "Das nenn ich Holz! Daraus werden Kufen, die noch über Euer Grab gleiten. Äh – das war als Kompliment gemeint. Hier, für Eure Mühe.",
        objs: &[Obj::Gather { node: NodeKind::ShadowLog, count: 5, label: "Schattenholz geschlagen" }],
        area: area(260.0, -120.0, 28.0),
        ..q(Q::SledRunners, "Kufen aus Schattenholz", 21, Frost, Npc::JorinReifwacht, Npc::JorinReifwacht)
    },
    QuestDef {
        prereq: &[Q::HowlingSlopes], gold: 320, reward: Reward::Choice(&[Slot::Legs, Slot::Chest, Slot::Feet]),
        text: "Meine Jagdhütte an den Hängen ist das Erste, was die Wölfe riechen, wenn sie hungrig sind. Und sie sind immer hungrig. Diese Nacht kommt der Schneesturm, und mit ihm das Rudel – das spüre ich so sicher wie den Frost in den Zehen.\n\nIn der Hütte liegen die Felle eines ganzen Winters. Haltet sie mit mir. Vier Angriffe, schätze ich, bis der Sturm vorbei ist.",
        summary: "Verteidigt Skadis Jagdhütte an den Heulenden Hängen gegen 4 Angriffe der Frostwölfe.",
        progress: "Wer die Hütte verliert, verliert den Winter.",
        complete: "Der Sturm ist durch, und die Hütte steht noch. Die Felle auch. Ihr kämpft wie eine von uns, Glutgeweckter – das ist das höchste Lob, das ich kenne.",
        objs: &[Obj::Defend { x: 140.0, z: -170.0, radius: 14.0, foes: &[FrostWolf], waves: 4, label: "Angriffe abgewehrt", guard: Guarded::HuntingLodge }],
        area: area(140.0, -170.0, 20.0),
        ..q(Q::HuntersLodge, "Die Jagdhütte", 22, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 330, xp_mult: 1.2, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Shoulders]),
        text: "Ein Yeti ist in unser Vorratshaus eingebrochen. Nicht irgendeiner: Weißmähne, der Alte aus den Yetihöhlen. Er hat die Tür aus den Angeln gerissen, drei Fässer Stockfisch gefressen und einen Wachmann durch die Wand geworfen. Durch die Wand!\n\nDer Wachmann lebt. Der Stockfisch nicht. Geht zu den Höhlen und bringt mir Weißmähnes Fell. Weißwacht wird es über das Tor hängen, damit jeder weiß: Wir sind nicht das Vorratshaus der Berge.",
        summary: "Erlegt den alten Yeti Weißmähne bei den Yetihöhlen.",
        progress: "Drei Fässer Stockfisch. Drei!",
        complete: "Bei den Ahnen, was für ein Fell! Es hängt noch heute Abend über dem Tor. Und Ihr bekommt einen Platz in der Halle, so nah am Feuer, wie Ihr wollt.",
        objs: &[Obj::Hunt { en: Yeti, name: "Weißmähne", x: 345.0, z: -165.0, label: "Weißmähne erlegt" }],
        area: area(340.0, -160.0, 24.0),
        ..q(Q::Whitemane, "Weißmähne", 22, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::FrozenSouls], gold: 300, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Trinket]),
        text: "Die Runen zeigen mir drei Orte. Immer dieselben drei, jede Nacht, seit die Seelen frei sind: einen Opferstein, über dem das Eis singt, ein Hügelgrab, in dem die alten Jarle schlafen, und ein Tor aus Eis, das es nicht geben dürfte.\n\nIch weiß nicht, was sie bedeuten. Aber Ysolde weiß es, und das macht mir Angst. Geht hin – zu allen dreien – und erzählt mir, was Ihr seht.",
        summary: "Sucht die drei Orte aus Runas Vision auf: den Opferstein, das Hügelgrab der Jarle und das Eistor.",
        progress: "Die Runen lügen nicht. Aber sie sagen auch nie die ganze Wahrheit.",
        complete: "Frostlinien im Fels, an allen drei Orten, und alle zeigen zum Palast? Dann zieht sie die Kälte aus dem ganzen Land zusammen. Ysolde sammelt Kraft … Gut, dass Ihr hier seid.",
        objs: &[
            Obj::Explore { x: 260.0, z: -95.0, radius: 14.0, label: "Opferstein erkundet" },
            Obj::Explore { x: 110.0, z: -215.0, radius: 14.0, label: "Hügelgrab der Jarle erkundet" },
            Obj::Explore { x: 360.0, z: -260.0, radius: 14.0, label: "Eistor erkundet" },
        ],
        ..q(Q::RuneVisions, "Was die Runen zeigen", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::Ysolde], gold: 260, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Als wir Kinder waren, Ysolde und ich, sind wir zu dem Steinhügel über dem Palast hinaufgeklettert. Dort haben wir unsere Namen in den Fels geritzt und geschworen, dass uns nichts trennt. Nichts.\n\nIch kann nicht hingehen. Noch nicht. Bringt Ihr diese Frostlotusblüte hinauf und legt sie auf den Stein. Sagt ihr … nein. Legt sie einfach hin. Sie wird es wissen.",
        summary: "Legt Runas Frostlotusblüte auf den Steinhügel über dem Kristallpalast.",
        progress: "Sie hat immer gesagt, Frostlotus sei die einzige Blume, die den Winter nicht fürchtet.",
        complete: "Ich habe es gespürt, als Ihr sie hingelegt habt. Wie eine warme Hand auf der Schulter. … Danke. Nehmt das. Es hat ihr gehört, und sie hätte gewollt, dass Ihr es tragt.",
        objs: &[Obj::Use { x: 182.0, z: -318.0, verb: "Blüte niederlegen", label: "Frostlotus niedergelegt", look: SpotLook::NameCairn }],
        area: area(182.0, -318.0, 14.0),
        ..q(Q::YsoldeGrave, "Eine Blüte für Ysolde", 24, Frost, Npc::Runa, Npc::Runa)
    },
    // ==================================================================== Sturmküste
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 10, gold: 180, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Seit das Leuchtfeuer erloschen ist, kommen die Krabben aus der Tiefe herauf – größer, als ich sie je gesehen habe. Sie zerschneiden die Netze, und gestern haben sie einen Fischer bis aufs Dach seiner Hütte gejagt.\n\nDer Krabbenstrand nordöstlich der Stadt ist schwarz von ihnen. Dünnt sie aus, bevor die nächste Springflut noch mehr heraufbringt.",
        summary: "Erschlagt 10 Strandkrabben am Krabbenstrand.",
        progress: "Klack, klack, klack. Hört Ihr das? Das sind sie. Nachts. Unter den Stegen.",
        complete: "Weniger Klappern auf dem Kai. Die Fischer danken Euch – und ich auch.",
        objs: &[Obj::Kill { enemies: &[Crab], count: 10, label: "Strandkrabben erschlagen" }],
        area: area(-560.0, -210.0, 50.0),
        ..q(Q::ShellsOnTheShore, "Scheren am Strand", 11, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 10, gold: 140, xp_mult: 0.55, reward: Reward::Potions(4),
        text: "Die Sturmnacht hat ein Handelsschiff auf die Klippen geworfen, unten in der Wrackbucht. Fässer und Kisten treiben seither an den Strand – Mehl, Salz, Tauwerk. Alles, was wir brauchen.\n\nBergt mir das Treibgut, bevor es die Flut wieder holt. Und, äh, falls Ihr dabei Ertrunkene seht: nicht stehen bleiben.",
        summary: "Bergt 8 Stück Treibgut in der Wrackbucht.",
        progress: "Jedes Fass zählt. Diese Woche essen wir Salzfisch mit Salz.",
        complete: "Mehl! Echtes Mehl! Heute Abend gibt es Brot in Brandhafen. Nehmt ein paar Tränke für die Mühe.",
        objs: &[Obj::Gather { node: NodeKind::Flotsam, count: 8, label: "Treibgut geborgen" }],
        area: area(-688.0, -100.0, 34.0),
        ..q(Q::Flotsam, "Treibgut", 11, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::Flotsam], gold: 190, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Wisst Ihr, warum die Krabben dieses Jahr so groß sind? Sie fressen die schwarzen Perlen, die die Flut vom Grund heraufspült. Wer eine Krabbe aufbricht, findet manchmal noch eine im Magen.\n\nBringt mir sechs. Ein Juwelier in Kohlstatt zahlt dafür ein Vermögen, und ich teile ehrlich.",
        summary: "Sammelt 6 Schwarze Perlen von Strandkrabben.",
        progress: "Kein Glück? Die großen alten Krabben haben sie öfter.",
        complete: "Sechs Stück, und keine einzige zerkratzt! Ihr habt ein Händchen dafür. Hier, Euer ehrlicher Anteil.",
        objs: &[Obj::Collect { key: "q_pearl", name: "Schwarze Perle", glyph: Glyph::Gem, count: 6, from: &[Crab], chance: 0.45 }],
        area: area(-560.0, -210.0, 50.0),
        ..q(Q::BlackPearls, "Schwarze Perlen", 12, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::ShellsOnTheShore], story: true, gold: 120, xp_mult: 0.55,
        text: "Das Leuchtfeuer auf den Möwenklippen ist seit dem Neumond erloschen. Seitdem sind zwei Schiffe zerschellt – und von einem hat man keine Planke gefunden, keine Leiche, nichts.\n\nFenno, der Wärter, sitzt seitdem oben im Turm und redet mit der See. Geht hinauf und findet heraus, was geschehen ist.",
        summary: "Sucht Leuchtturmwärter Fenno auf den Möwenklippen auf.",
        progress: "",
        complete: "Ihr kommt von Brina? Gut. Gut. Dann glaubt mir wenigstens einer: Das Licht ging nicht aus. Jemand hat es ausgemacht.",
        objs: &[Obj::Talk { npc: Npc::Fenno, label: "Mit Leuchtturmwärter Fenno gesprochen" }],
        area: area(-660.0, 190.0, 12.0),
        ..q(Q::DarkLighthouse, "Das erloschene Leuchtfeuer", 12, Coast, Npc::Brina, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::DarkLighthouse], gold: 200, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Head]),
        text: "Der große Spiegel ist zerschlagen, das kann ich nicht richten. Aber es gibt die alten Signalfeuer auf den Klippen. Wenn sie brennen, sehen die Schiffe die Felsen.\n\nJemand hat sie mit Seewasser gelöscht – absichtlich. Zündet sie wieder an. Mit dem, was in Euch glüht, sollte das ein Kinderspiel sein.",
        summary: "Entzündet 4 Signalfeuer auf den Möwenklippen.",
        progress: "Die See ist dunkel, solange die Klippen dunkel sind.",
        complete: "Seht nur! Vier Feuer auf den Klippen – das erste Licht seit Wochen. Die See ist wieder still. Für heute.",
        objs: &[Obj::Gather { node: NodeKind::SignalFire, count: 4, label: "Signalfeuer entzündet" }],
        area: area(-660.0, 210.0, 36.0),
        ..q(Q::Beacons, "Signalfeuer", 12, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::Beacons], story: true, gold: 220, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::OffHand]),
        text: "Ich habe nachgedacht. Wer will, dass die Schiffe zerschellen? Wer lebt davon, was an den Strand treibt? Schmuggler.\n\nIn der Höhle nördlich der Wrackbucht hausen welche, das weiß jeder. Nehmt ihnen ab, was sie bei sich tragen – Briefe, Befehle, irgendwas. Bringt es Brina. Sie wird wissen, was zu tun ist.",
        summary: "Erbeutet 5 Schmugglerbriefe und bringt sie Hafenmeisterin Brina.",
        progress: "Schmuggler schreiben nicht gern. Aber sie lesen Befehle.",
        complete: "Bei allen Gezeiten … das Siegel des Schleiers. Die Schmuggler arbeiten für den Kult. Sie löschen die Lichter, plündern die Wracks – und laden Glut aus dem Hinterland auf ihre Schiffe. Rabenherz. Immer wieder dieser Name.",
        objs: &[Obj::Collect { key: "q_letter", name: "Schmugglerbrief", glyph: Glyph::Scroll, count: 5, from: &[Smuggler, SmugglerArcher], chance: 0.5 }],
        area: area(-612.0, -248.0, 30.0),
        ..q(Q::SmugglerLetters, "Wer löschte das Licht?", 13, Coast, Npc::Fenno, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], gold: 240, xp_mult: 0.55, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "Die Schmuggler haben sich in der Höhle nördlich der Wrackbucht eingenistet. Sie haben Armbrüste, Messer und nichts zu verlieren.\n\nGeht hinein und räumt auf. Je weniger von ihnen übrig sind, desto weniger Männer hat Rabenherz, wenn wir ihn holen.",
        summary: "Besiegt 8 Schmuggler und 5 Schmugglerschützen bei der Schmugglerhöhle.",
        progress: "Die Höhle stinkt nach Teer und Verrat.",
        complete: "Die Höhle ist leer, die Kisten gehören wieder dem Hafen. Und Rabenherz hat keine Mannschaft mehr. Nur noch sich selbst.",
        objs: &[Obj::Kill { enemies: &[Smuggler], count: 8, label: "Schmuggler besiegt" }, Obj::Kill { enemies: &[SmugglerArcher], count: 5, label: "Schmugglerschützen besiegt" }],
        area: area(-612.0, -248.0, 30.0),
        ..q(Q::SmugglersCove, "Die Schmugglerhöhle", 13, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::NoEscape], story: true, gold: 320, xp_mult: 0.8, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Rabenherz. Ich bin mit ihm gefahren, damals, als er noch Ehre im Leib hatte. Dann kam der Schleier und versprach ihm ein Schiff, das nie sinkt, und einen Hafen, der ihm allein gehört.\n\nEr hält sich hinten in der Höhle, bei seiner Beute. Er schlägt zu wie eine Sturzsee – wenn er ausholt, macht, dass Ihr wegkommt. Bringt ihn zur Strecke. Für die Männer, die er ertränkt hat.",
        summary: "Besiegt Kapitän Rabenherz in der Schmugglerhöhle.",
        progress: "Er wird nicht kapitulieren. Hat er nie.",
        complete: "Rabenherz ist tot? Dann hat die See ihn endlich wieder. Bei seiner Beute lag eine Seekarte – mit einer Route quer durchs Land, bis nach Schlackenfeste. Der Kult will dort etwas holen. Aber zuerst …",
        objs: &[Obj::Kill { enemies: &[Ravenheart], count: 1, label: "Kapitän Rabenherz besiegt" }],
        area: area(-627.0, -266.0, 16.0),
        ..q(Q::Ravenheart, "Kapitän Rabenherz", 14, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 12, gold: 230, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Neck]),
        text: "Bei den Sirenenfelsen im Südosten singen die Seehexen. Früher haben sie nur gesungen. Jetzt singen sie Schiffe auf die Felsen und Fischer ins Wasser.\n\nJede von ihnen trägt ein Korallenamulett – damit rufen sie die Flut. Erschlagt sie und bringt mir die Amulette. Ich werfe sie ins tiefste Wasser, das ich kenne.",
        summary: "Besiegt 6 Seehexen bei den Sirenenfelsen und sammelt 5 Korallenamulette.",
        progress: "Stopft Euch Wachs in die Ohren. Glaubt mir.",
        complete: "Ihr hört sie auch nicht mehr, oder? Dieses Summen. Es ist weg. Gute Arbeit.",
        objs: &[Obj::Kill { enemies: &[SeaWitch], count: 6, label: "Seehexen besiegt" }, Obj::Collect { key: "q_coral", name: "Korallenamulett", glyph: Glyph::Amulet, count: 5, from: &[SeaWitch], chance: 0.6 }],
        area: area(-520.0, 250.0, 40.0),
        ..q(Q::SeaWitches, "Das Lied der Seehexen", 13, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::Beacons], gold: 210, xp_mult: 0.55, reward: Reward::Potions(5),
        text: "Die Seeleute von den zerschellten Schiffen … sie sind nicht in der Tiefe geblieben. Sie kommen nachts aus der Brandung in der Wrackbucht und suchen nach ihrem Schiff, nach ihrem Hafen, nach irgendwem.\n\nGebt ihnen Ruhe. Es ist das Letzte, was man für einen Seemann tun kann.",
        summary: "Gebt 10 Ertrunkenen in der Wrackbucht ihre Ruhe.",
        progress: "Sie rufen Namen. Meinen kennen sie auch.",
        complete: "Es ist still in der Bucht. Danke. Ich zünde heute ein Licht für jeden von ihnen an.",
        objs: &[Obj::Kill { enemies: &[Drowned], count: 10, label: "Ertrunkene zur Ruhe gelegt" }],
        area: area(-680.0, -105.0, 34.0),
        ..q(Q::Drowned, "Die Ertrunkenen", 14, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::Ravenheart, Q::SeaWitches], story: true, gold: 420, xp_mult: 0.9, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::MainHand]),
        text: "Die Seehexen haben gesungen, Rabenherz hat die Lichter gelöscht – und wofür? Um etwas zu wecken. Etwas Altes, das in der Wrackbucht unter dem Sand geschlafen hat.\n\nDie Fischer nennen sie die Mutter der Brandung: eine Krabbe so groß wie ein Fischerboot. Wenn sie sich erhebt, bebt der Strand. Tötet sie, bevor sie den Hafen erreicht. Brandhafen zählt auf Euch.",
        summary: "Besiegt die Mutter der Brandung in der Wrackbucht.",
        progress: "Der Boden zittert, wenn die Flut kommt. Das ist sie.",
        complete: "Die Mutter der Brandung ist tot! Die ganze Stadt hat vom Kai aus zugesehen. Brandhafen steht in Eurer Schuld, Glutgeweckter – und wird es nie vergessen.",
        objs: &[Obj::Kill { enemies: &[SurfMother], count: 1, label: "Mutter der Brandung besiegt" }],
        area: area(-712.0, -162.0, 20.0),
        ..q(Q::SurfMother, "Die Mutter der Brandung", 15, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::SurfMother], story: true, gold: 160, xp_mult: 0.55,
        text: "Rabenherz' Seekarte zeigt die Route der Glut: von hier quer durchs Land bis nach Schlackenfeste in der Schlackenöde. Dort sitzt der Aschenkult – und dort liegt der zweite Splitter.\n\nThane Brakk Glutbart hält Schlackenfeste gegen sie. Bringt ihm die Karte. Nehmt die Kutsche bis Kohlstatt und dann die Oststraße, oder reitet, wenn Ihr könnt.",
        summary: "Bringt Rabenherz' Seekarte zu Thane Brakk Glutbart nach Schlackenfeste.",
        progress: "",
        complete: "Eine Seekarte? Von der Küste? Bei Bart und Esse – damit wissen wir, wo sie die Glut entlangschaffen! Willkommen in Schlackenfeste, Glutgeweckter. Wir können jede Hilfe gebrauchen.",
        objs: &[Obj::Talk { npc: Npc::Brakk, label: "Mit Thane Brakk gesprochen" }],
        area: area(232.0, 212.0, 10.0),
        ..q(Q::ToGlutfeste, "Nach Schlackenfeste", 15, Coast, Npc::Brina, Npc::Brakk)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::SmugglersCove], story: true, gold: 200, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Hands, Slot::Shoulders, Slot::Neck]),
        text: "Rabenherz ist ein Fuchs. Wenn wir ihn in seiner Höhle stellen, wird er nicht kämpfen – er wird fliehen. Oben auf der Klippe hat er ein Signalfeuer, mit dem er sein Schiff ruft, und eine Strickleiter hängt über die Felswand bis hinunter ans Wasser.\n\nLöscht das Feuer und kappt die Leiter. Dann bleibt ihm nur noch eins: sich Euch zu stellen.",
        summary: "Löscht das Signalfeuer der Schmuggler und kappt die Strickleiter an den Klippen der Schmugglerhöhle.",
        progress: "Ein Fuchs hat immer zwei Ausgänge. Nehmt ihm beide.",
        complete: "Kein Feuer, keine Leiter. Ich hab vom Kai aus gesehen, wie sein Schiff abgedreht hat – ohne ihn. Jetzt sitzt er in seiner Höhle wie eine Ratte im Fass.",
        objs: &[
            Obj::Use { x: -600.0, z: -293.0, verb: "Feuer löschen", label: "Signalfeuer gelöscht", look: SpotLook::SignalFire },
            Obj::Use { x: -667.0, z: -239.0, verb: "Leiter kappen", label: "Strickleiter gekappt", look: SpotLook::RopeLadder },
        ],
        area: area(-628.0, -262.0, 34.0),
        ..q(Q::NoEscape, "Kein Entkommen", 13, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], excludes: &[Q::JonteSeized], gold: 175, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Feet]),
        text: "Ich muss Euch was gestehen. Mein Bruder Jonte … er fährt nachts ohne Zoll. Kein Kultgold, keine Glut, ich schwöre es bei der See! Heilkräuter aus dem Hinterland, Lampenöl, Salz für die Witwen am Kai – Dinge, die sich hier keiner leisten kann, wenn erst der Zoll draufliegt.\n\nGunnar hat Rabenherz' Briefe gelesen, und jetzt hält er jeden Schmuggler für einen Kultisten. Er schickt heute noch Leute zu Jontes Versteck in der kleinen Bucht vor den Sirenenfelsen. Reitet hin, bevor sie dort sind, und warnt ihn. Bitte.",
        summary: "Warnt Jonte in seinem Versteck vor den Sirenenfelsen, bevor Gunnars Leute dort sind.",
        progress: "Schnell. Gunnar ist gründlich, wenn er wütend ist.",
        complete: "Er ist fort? Mit dem Boot und allem? Den Gezeiten sei Dank. Gunnar wird schäumen – soll er. Jonte schuldet Euch was, und ich auch. Nehmt das – Jonte hat es mir für schlechte Zeiten dagelassen.",
        objs: &[Obj::Courier { x: -469.0, z: 223.0, radius: 10.0, secs: 58.0, label: "Jonte gewarnt", to: Waiting::Jonte }],
        area: area(-469.0, 223.0, 12.0),
        ..q(Q::JonteWarned, "Eine Warnung für Jonte", 13, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], excludes: &[Q::JonteWarned], gold: 175, xp_mult: 0.5, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Die Briefe, die Ihr Rabenherz' Leuten abgenommen habt, haben mir die Augen geöffnet. Jeder Schmuggler an dieser Küste fährt am Ende für den Kult – ob er es weiß oder nicht. Glut hinaus, Gift herein.\n\nEiner von ihnen hat sein Versteck in der kleinen Bucht vor den Sirenenfelsen: Jonte, Merles Bruder. Ja, ich weiß. Gesetz ist Gesetz. Geht hin und beschlagnahmt, was er dort lagert, bevor er es fortschafft. Im Namen des Hafens.",
        summary: "Beschlagnahmt Jontes Schmuggelgut in der Bucht vor den Sirenenfelsen.",
        progress: "Wer keinen Zoll zahlt, zahlt am Ende mit etwas anderem.",
        complete: "Heilkräuter, Lampenöl, Salz. Kein Kultgold, keine Glut. Gesetz ist Gesetz. Merle wird mir das nie verzeihen. Das ist der Preis.",
        objs: &[Obj::Use { x: -469.0, z: 223.0, verb: "Beschlagnahmen", label: "Schmuggelgut beschlagnahmt", look: SpotLook::Contraband }],
        area: area(-469.0, 223.0, 12.0),
        ..q(Q::JonteSeized, "Zoll ist Zoll", 13, Coast, Npc::Gunnar, Npc::Gunnar)
    },
    QuestDef {
        prereq: &[Q::Beacons], gold: 180, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Legs]),
        text: "Die Feuer brennen. Und die See weiß es. Letzte Nacht kamen sie aus der Brandung herauf – Ertrunkene, Krabben, alles, was das Licht nicht leiden kann – und haben versucht, das Feuer am Turm auszutreten.\n\nHeute Nacht kommen sie wieder, ich spür's in den Knochen. Stellt Euch zu mir an den Fuß des Turms und haltet sie vom Feuer fern, bis der Morgen graut.",
        summary: "Haltet das Signalfeuer am Leuchtturm gegen 3 Wellen aus der Brandung.",
        progress: "Solange das Licht brennt, ist die See nicht allein.",
        complete: "Der Morgen! Und das Feuer brennt noch. Die See ist zurückgekrochen, wo sie hingehört. Ihr habt mehr Mut als ein ganzer Hafen voll Kapitäne, Glutgeweckter.",
        objs: &[Obj::Defend { x: -636.0, z: 192.0, radius: 12.0, foes: &[Drowned, Crab], waves: 3, label: "Wellen zurückgeschlagen", guard: Guarded::LighthouseFire }],
        area: area(-636.0, 192.0, 18.0),
        ..q(Q::BeaconNight, "Die lange Nacht am Leuchtturm", 13, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        min_level: 10, gold: 150, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Trinket]),
        text: "Seit einer Woche lahmt die Hälfte meiner Pferde. Auf der Weststraße wartet ein Wolf auf die Kutsche, ein grauer, salzverkrusteter Riese – die Fuhrleute nennen ihn Salzpelz. Er springt aus dem Ginster, beißt die Pferde in die Fesseln und ist wieder fort, bevor einer die Peitsche hebt.\n\nEr haust mit seinem Rudel auf dem Hügel über der Straße. Erlegt ihn, bevor er einem Kutscher an die Kehle geht.",
        summary: "Erlegt den Wolf Salzpelz auf dem Hügel an der Weststraße.",
        progress: "Meine Pferde scheuen schon, wenn sie Salz riechen.",
        complete: "Salzpelz? Tot? Dann fahren meine Kutschen morgen wieder ohne Geleitschutz. Hier, das hat die Fuhrmannsgilde auf ihn ausgesetzt – und einen Schluck aus meiner Flasche, wenn Ihr wollt.",
        objs: &[Obj::Hunt { en: Wolf, name: "Salzpelz", x: -478.0, z: 90.0, label: "Salzpelz erlegt" }],
        area: area(-480.0, 100.0, 26.0),
        ..q(Q::Saltpelt, "Salzpelz", 12, Coast, Npc::JorinSturmhafen, Npc::JorinSturmhafen)
    },
    QuestDef {
        min_level: 12, gold: 160, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Orm sagt, heute kommt die Springflut – zwei Stunden zu früh, und höher als seit Jahren. Bei der Gezeitenhöhle sind noch die Muschelsammler draußen auf dem Watt: Frauen, Kinder, alte Männer. Wenn die Flut sie dort erwischt, holt sie keiner mehr zurück.\n\nReitet hin und warnt sie. Schneller, als das Wasser steigt.",
        summary: "Warnt die Muschelsammler bei der Gezeitenhöhle vor der Springflut, bevor das Wasser kommt.",
        progress: "Jeder Atemzug zählt. Das Wasser wartet nicht.",
        complete: "Alle zurück? Alle? Ich hab vom Kai aus gesehen, wie die Flut über das Watt gerollt ist – und keiner war mehr draußen. Brandhafen dankt Euch. Und ich auch.",
        objs: &[Obj::Courier { x: -451.0, z: -164.0, radius: 10.0, secs: 79.0, label: "Muschelsammler gewarnt", to: Waiting::ShellGatherers }],
        area: area(-451.0, -164.0, 12.0),
        ..q(Q::SpringTide, "Die Springflut", 14, Coast, Npc::Brina, Npc::Brina)
    },
    // ==================================================================== Schattenmoor
    QuestDef {
        prereq: &[Q::Ysolde], story: true, gold: 300,
        text: "Drei Splitter habt Ihr – doch die Krone allein öffnet den Turm nicht. Ich habe es in Ysoldes letztem Atem gesehen: Malvoren hat einen Diener, der den Schleierschlüssel trägt. Vael, den Schattenfürsten.\n\nEr herrscht im Rauchmoor, östlich von hier, wo der Nebel nie aufreißt. Wächterin Sela hält dort in Rauchfurt die letzte Furt. Geht zu ihr. Und geht nicht vom Weg ab.",
        summary: "Reist nach Rauchfurt im Rauchmoor und sprecht mit Wächterin Sela.",
        progress: "",
        complete: "Runa schickt Euch? Dann ist es so weit. Willkommen in Rauchfurt, Glutgeweckter. Viel mehr als ein Licht im Nebel sind wir nicht mehr.",
        objs: &[Obj::Talk { npc: Npc::Sela, label: "Mit Wächterin Sela gesprochen" }],
        area: area(606.0, -24.0, 10.0),
        ..q(Q::ToMoor, "Ins Rauchmoor", 25, Frost, Npc::Runa, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 360, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Die Moorkröten sind giftig, gefräßig und haben sich in den letzten Wochen verdoppelt. Der Nebel des Schleiers bekommt ihnen gut – und uns schlecht.\n\nAn den Krötenteichen südlich der Furt quaken sie die ganze Nacht. Zehn weniger, und wir schlafen vielleicht wieder.",
        summary: "Erschlagt 10 Moorkröten an den Krötenteichen.",
        progress: "Quak. Quak. Quak. Die ganze Nacht.",
        complete: "Ruhe! Wahrhaftig Ruhe! Vielleicht ist das Moor doch zu retten.",
        objs: &[Obj::Kill { enemies: &[BogToad], count: 10, label: "Moorkröten erschlagen" }],
        area: area(650.0, 110.0, 50.0),
        ..q(Q::ToadPlague, "Krötenplage", 25, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 300, xp_mult: 0.6, reward: Reward::Potions(6),
        text: "Die Moorlilie blüht nur in den schwarzen Tümpeln, und sie ist das Einzige, was gegen den Nebelhusten hilft. Halb Rauchfurt hustet.\n\nPflückt mir acht Blüten bei den Krötenteichen. Passt auf, wo Ihr hintretet – der Schlamm hält fest, was er einmal hat.",
        summary: "Pflückt 8 Moorlilien bei den Krötenteichen.",
        progress: "Weiß wie Mondlicht, mitten im Schlamm. Ihr könnt sie nicht verfehlen.",
        complete: "Acht vollkommene Blüten. Daraus koche ich Tee für die ganze Furt. Nehmt diese Tränke – meine stärksten.",
        objs: &[Obj::Gather { node: NodeKind::BogLily, count: 8, label: "Moorlilien gepflückt" }],
        area: area(640.0, 100.0, 50.0),
        ..q(Q::BogLilies, "Moorlilien", 25, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 380, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Die Irrlichter im Sumpf westlich von hier sind keine Lichter. Es sind die Seelen derer, die vom Weg abkamen – und der Schleier hat sie zu Ködern gemacht.\n\nErlöst sie. In jedem steckt ein Funke Glut, der ihnen nicht gehört. Bringt mir fünf davon, damit ich sie segnen kann.",
        summary: "Erlöst 8 Irrlichter im Irrlichtsumpf und sammelt 5 Funken Irrlichtglut.",
        progress: "Folgt ihnen nicht. Ruft sie zu Euch.",
        complete: "Fünf Funken, rein wie am ersten Tag. Möge das Licht sie heimführen. Und Euch auch.",
        objs: &[Obj::Kill { enemies: &[MoorWisp], count: 8, label: "Irrlichter erlöst" }, Obj::Collect { key: "q_wispglow", name: "Irrlichtglut", glyph: Glyph::Star, count: 5, from: &[MoorWisp], chance: 0.6 }],
        area: area(520.0, 170.0, 50.0),
        ..q(Q::Wisps, "Irrlichter", 26, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 390, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Head]),
        text: "Im Mutterschlick, westlich der Furt, regt sich etwas im Schlamm. Die Moorschlurfer – Schlamm, der aufgestanden ist und Hunger hat. Sie ziehen Wanderer hinab, Ochsen, einmal einen ganzen Karren.\n\nSchlagt acht von ihnen in Stücke. Und haltet Abstand, wenn sie ausholen.",
        summary: "Besiegt 8 Moorschlurfer im Mutterschlick.",
        progress: "Sie riechen nach Tod und Torf.",
        complete: "Acht weniger. Aber der Schlick blubbert weiter. Etwas Größeres liegt da unten, das spüre ich.",
        objs: &[Obj::Kill { enemies: &[BogLurker], count: 8, label: "Moorschlurfer besiegt" }],
        area: area(470.0, 80.0, 34.0),
        ..q(Q::Lurkers, "Was im Schlamm lauert", 26, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], story: true, gold: 260, xp_mult: 0.6,
        text: "Südlich von hier, halb versunken im Moor, liegt die alte Abtei. Einst brannte dort ein ewiges Licht. Heute haust dort nur noch Wenna, eine Einsiedlerin, die sich weigert zu gehen.\n\nSie schickt Nachricht: Die Toten der Abtei stehen auf. Geht zu ihr und hört, was sie zu sagen hat.",
        summary: "Sucht Einsiedlerin Wenna in der Versunkenen Abtei auf.",
        progress: "",
        complete: "Sela hat Euch geschickt? Endlich. Seht Euch um – das hier war ein heiliger Ort. Jetzt graben sich die Toten aus ihren Gräbern, und ich weiß, wer sie ruft.",
        objs: &[Obj::Talk { npc: Npc::Wenna, label: "Mit Einsiedlerin Wenna gesprochen" }],
        area: area(640.0, -168.0, 12.0),
        ..q(Q::SunkenAbbey, "Die versunkene Abtei", 26, Moor, Npc::Sela, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::Wisps], gold: 420, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::OffHand]),
        text: "Auf dem Galgenhügel stehen sechs Geisterlaternen. Früher brannten sie, damit die Gehenkten ihren Weg ins Licht fanden. Seit der Nebel kam, sind sie dunkel – und die Gehenkten gehen um.\n\nEntzündet sie wieder. Eure Glut wird reichen.",
        summary: "Entzündet 6 Geisterlaternen auf dem Galgenhügel.",
        progress: "Sechs Lichter für sechs Seelen.",
        complete: "Ich sehe sie von hier – sechs Lichter auf dem Hügel. Heute Nacht wird es still sein am Galgen.",
        objs: &[Obj::Gather { node: NodeKind::SpiritLantern, count: 6, label: "Geisterlaternen entzündet" }],
        area: area(520.0, -220.0, 30.0),
        ..q(Q::SpiritLanterns, "Geisterlaternen", 27, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::SunkenAbbey], gold: 440, xp_mult: 0.6, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Feet]),
        text: "Die Schwestern der Abtei liegen seit hundert Jahren in ihren Gräbern. Jetzt kriechen sie heraus, grau und hungrig, und der Schleier zieht an ihren Fäden.\n\nIch kann sie nicht alle begraben. Aber Ihr könnt dafür sorgen, dass sie liegen bleiben. Zehn, für den Anfang. Und dann segnet das große Grab am Friedhof neu – das Weihwasser steht schon dort. Aus diesem Grab sind die ersten gekommen.",
        summary: "Besiegt 10 Moorghule bei der Versunkenen Abtei und segnet das große Grab am Friedhof neu.",
        progress: "Sie riechen nach Weihrauch und Fäulnis.",
        complete: "Zehn, die wieder ruhen, und ein Grab, das wieder geweiht ist. Ich habe für jede von ihnen ein Gebet gesprochen. Doch solange die Hexen singen, stehen neue auf.",
        objs: &[
            Obj::Kill { enemies: &[Ghoul], count: 10, label: "Moorghule besiegt" },
            Obj::Use { x: 672.0, z: -198.0, verb: "Grab neu segnen", label: "Grab neu gesegnet", look: SpotLook::OpenGrave },
        ],
        area: area(680.0, -206.0, 30.0),
        ..q(Q::Ghouls, "Die Ghule der Abtei", 27, Moor, Npc::Wenna, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::Ghouls], gold: 460, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Ring]),
        text: "Die Sumpfhexen östlich der Furt rufen die Toten. Jede von ihnen trägt eine Puppe aus Moorgras und Knochen – damit bindet sie die Seelen.\n\nZerschlagt den Zirkel. Bringt mir vier Puppen, damit ich sie im heiligen Feuer verbrennen kann.",
        summary: "Besiegt 6 Sumpfhexen und sammelt 4 Hexenpuppen.",
        progress: "Wenn Ihr sie singen hört: Lauft nicht weg. Lauft hin.",
        complete: "Vier Puppen. Ins Feuer mit ihnen. Hört Ihr? Die Abtei ist still. Zum ersten Mal seit einem Jahr.",
        objs: &[Obj::Kill { enemies: &[BogWitch], count: 6, label: "Sumpfhexen besiegt" }, Obj::Collect { key: "q_doll", name: "Hexenpuppe", glyph: Glyph::Skull, count: 4, from: &[BogWitch], chance: 0.55 }],
        area: area(700.0, -60.0, 30.0),
        ..q(Q::Coven, "Der Hexenzirkel", 28, Moor, Npc::Wenna, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::BogLilies, Q::Lurkers], gold: 520, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Chest]),
        text: "Das Größere im Mutterschlick hat einen Namen. Die Alten nennen sie die Sumpfmutter: ein Baum, der im Moor ertrunken ist und nicht sterben wollte. Sie gebiert die Schlurfer, sie vergiftet die Lilien.\n\nWenn sie fällt, kann das Moor atmen. Seid vorsichtig – wenn sie die Äste hebt, schlägt sie den Boden in Stücke.",
        summary: "Fällt die Sumpfmutter im Mutterschlick.",
        progress: "Sie wartet. Sie hat Zeit. Wir nicht.",
        complete: "Ihr habt sie gefällt? Die Lilien blühen schon weißer, ich schwöre es. Nehmt das hier – es ist mehr wert als alles Gold in Rauchfurt.",
        objs: &[Obj::Kill { enemies: &[BogMother], count: 1, label: "Sumpfmutter gefällt" }],
        area: area(452.0, 92.0, 20.0),
        ..q(Q::BogMother, "Die Sumpfmutter", 28, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::BlessedStakes], story: true, gold: 480, xp_mult: 0.6, reward: Reward::Potions(6),
        text: "Im Schattenhain, ganz im Süden des Moores, sammelt sich die Schleierbrut: Ritter und Weber des Kults, Vaels eigene Garde. Solange sie stehen, kommen wir nicht an ihn heran.\n\nBrecht ihre Reihen. Vier Ritter, vier Weber. Dann ist der Weg zu Vael frei.",
        summary: "Besiegt 4 Schleierritter und 4 Schleierweber im Schattenhain.",
        progress: "Der Hain ist kalt, auch im Sommer.",
        complete: "Die Garde ist gebrochen. Vael steht allein in seinem Kreis. Jetzt oder nie.",
        objs: &[Obj::Kill { enemies: &[VeilKnight], count: 4, label: "Schleierritter besiegt" }, Obj::Kill { enemies: &[VeilCaster], count: 4, label: "Schleierweber besiegt" }],
        area: area(605.0, 240.0, 30.0),
        ..q(Q::VeilBrood, "Schleierbrut", 28, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::VeilBrood], story: true, gold: 900, xp_mult: 1.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Vael, der Schattenfürst. Malvorens rechte Hand. Er trägt den Schleierschlüssel – ohne ihn öffnet sich der Turm nicht, mit oder ohne Krone.\n\nEr steht im Steinkreis des Schattenhains. Er wird Schatten werfen und den Boden unter Euch spalten. Weicht aus, wenn er ausholt. Und bringt mir den Schlüssel.",
        summary: "Besiegt Schattenfürst Vael im Schattenhain und nehmt ihm den Schleierschlüssel ab.",
        progress: "Das Moor hält den Atem an.",
        complete: "Der Schleierschlüssel … er brennt kalt in Eurer Hand. Ihr habt Vael besiegt, Glutgeweckter. Rauchfurt wird Euren Namen in jeden Pfahl der Furt schnitzen. Jetzt geht – zum Schwelsee. Malvoren wartet.",
        objs: &[Obj::Kill { enemies: &[Vael], count: 1, label: "Schattenfürst Vael besiegt" }],
        area: area(611.0, 258.0, 18.0),
        ..q(Q::Vael, "Schattenfürst Vael", 29, Moor, Npc::Sela, Npc::Sela)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToMoor], gold: 340, xp_mult: 0.5, reward: Reward::Potions(6),
        text: "Ott, der Fährmann vom Schwarzwasser, hat das Sumpffieber. Sein Junge kam heute Morgen, ganz außer Atem: Der Vater glüht wie ein Ofen und redet mit Leuten, die nicht da sind.\n\nIch habe einen Fiebertrank gekocht, aber er verliert seine Kraft, sobald er kalt wird. Bringt ihn zur Fähre bei den Krötenteichen. Reitet, als ginge es um Euer eigenes Leben – für Ott tut es das.",
        summary: "Bringt Moras Fiebertrank zu Fährmann Ott am Schwarzwasser, bevor er kalt wird.",
        progress: "Bleibt auf den Bohlen, wo es geht. Aber bleibt nicht stehen.",
        complete: "Ott sitzt schon wieder und flucht? Dann wird er gesund. Bei Fährleuten ist Fluchen das sicherste Zeichen. Nehmt diese Tränke – Ihr habt sie Euch verdient.",
        objs: &[Obj::Courier { x: 714.0, z: 41.0, radius: 10.0, secs: 56.0, label: "Fiebertrank überbracht", to: Waiting::FeveredFerryman }],
        area: area(714.0, 41.0, 12.0),
        ..q(Q::Ferryman, "Fieber am Schwarzwasser", 26, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 360, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::Chest]),
        text: "Meine Kähne bringen alles in die Furt, was die Straße nicht schafft: Torf, Holz, Kranke. An der Anlegestelle vor der Stadt laden wir um. Seit einer Woche kommen dort nachts Kröten und Schlurfer aus dem Wasser und schlagen die Kähne leck.\n\nHeute legt der letzte Kahn vor dem Winter an. Bleibt an der Anlegestelle, bis er entladen ist. Drei Schübe, höchstens – das Moor hat auch nicht unendlich viele Mäuler.",
        summary: "Verteidigt Ivos Kahnanlegestelle gegen 3 Angriffe aus dem Moor.",
        progress: "Ein zerschlagener Kahn ist nur noch Brennholz. Nasses Brennholz.",
        complete: "Entladen, vertäut, und kein Leck im Rumpf. Ihr habt Euch einen Platz in jedem meiner Kähne verdient – und das hier, aus der Ladung.",
        objs: &[Obj::Defend { x: 494.0, z: -9.0, radius: 14.0, foes: &[BogLurker, BogToad], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::BargeLanding }],
        area: area(494.0, -9.0, 20.0),
        ..q(Q::BargeLanding, "Die Kahnanlegestelle", 26, Moor, Npc::JorinNebelfurt, Npc::JorinNebelfurt)
    },
    QuestDef {
        prereq: &[Q::Lurkers], gold: 400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Torfeisen holt man aus dem Schlick, mit Schaufel, Eimer und Geduld. Meine Torfstecher holen keins mehr, seit ihnen am Mutterschlick ein Schlurfer begegnet ist, so groß wie ein Heuschober. Torfschlund nennen sie ihn. Er hat einem die Schaufel aus der Hand gerissen und sie gefressen. Die Schaufel!\n\nIch brauche das Eisen, und meine Leute brauchen ihren Mut zurück. Stopft ihm den Schlund.",
        summary: "Erlegt den Moorschlurfer Torfschlund am Mutterschlick.",
        progress: "Wer eine Schaufel frisst, frisst auch einen Schmied.",
        complete: "Tot? Und – bei allen Ambossen – das ist ja meine Schaufel, die da aus ihm herausragt. Die schmelze ich ein. Daraus wird etwas für Euch.",
        objs: &[Obj::Hunt { en: BogLurker, name: "Torfschlund", x: 485.0, z: 48.0, label: "Torfschlund erlegt" }],
        area: area(480.0, 55.0, 24.0),
        ..q(Q::Peatmaw, "Torfschlund", 27, Moor, Npc::Tarek, Npc::Tarek)
    },
    QuestDef {
        prereq: &[Q::Coven], excludes: &[Q::IlsePunished], gold: 430, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Ein Mädchen aus der Furt, Ilse, ist letzten Winter zu den Sumpfhexen gegangen. Aus Kummer, aus Wut – wer weiß das schon. Jetzt, wo der Zirkel zerschlagen ist, hat sie mir eine Nachricht geschickt: Sie will heim.\n\nSela will sie vor Gericht stellen, für das, was sie getan hat. Ich sage: Wer heimkehren will, dem lässt man die Tür offen. Aber die Hexen lassen niemanden gehen. Heute Nacht kommen sie zu Ilses Hütte am Rand des Irrlichtsumpfs. Steht ihr bei.",
        summary: "Steht Ilse an ihrer Hütte am Irrlichtsumpf bei, wenn die Hexen kommen, um sie zu holen.",
        progress: "Licht sei mit Euch. Und mit ihr.",
        complete: "Sie ist hier. In der Kapelle, mit einer Decke und einer Suppe, und sie weint seit einer Stunde. Das ist gut. Tränen sind ein Anfang. Sela wird toben – aber auch Sela hat einmal jemandem eine zweite Chance gegeben. Mir.",
        objs: &[Obj::Defend { x: 565.0, z: 125.0, radius: 12.0, foes: &[BogWitch, Ghoul], waves: 3, label: "Hexen vertrieben", guard: Guarded::IlseHut }],
        area: area(565.0, 125.0, 18.0),
        ..q(Q::IlseSpared, "Ilses Heimkehr", 28, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::Coven], excludes: &[Q::IlseSpared], gold: 430, xp_mult: 0.5, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Head]),
        text: "Anselm wird Euch von Ilse erzählen. Ein armes Mädchen aus der Furt, verführt, verirrt, das jetzt heim will. Er wird Euch nicht erzählen, dass sie die Toten der Abtei mit eigener Stimme aus der Erde gesungen hat. Oder dass zwei meiner Wachen nie zurückkamen, nachdem sie ihnen den Weg in den Sumpf gezeigt hatte.\n\nSie wartet in ihrer Hütte am Rand des Irrlichtsumpfs. Geht hin. Wenn sie sich ergibt, gut. Sie wird sich nicht ergeben.",
        summary: "Stellt die abtrünnige Hexe Ilse an ihrer Hütte am Irrlichtsumpf.",
        progress: "Gerechtigkeit ist im Moor ein seltener Gast. Seid Ihr es heute.",
        complete: "Sie hat gekämpft. Natürlich hat sie das. … Es ist vorbei. Anselm wird mir das lange nachtragen, und vielleicht hat er recht. Aber zwei Witwen in der Furt werden heute Nacht ruhiger schlafen.",
        objs: &[Obj::Hunt { en: BogWitch, name: "Ilse die Abtrünnige", x: 565.0, z: 125.0, label: "Ilse gestellt" }],
        area: area(565.0, 125.0, 18.0),
        ..q(Q::IlsePunished, "Die Abtrünnige", 28, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::Coven], story: true, gold: 420, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Die Hexen sind gebrochen, aber Vaels Garde wird sich nicht stellen. Wenn Ihr in den Schattenhain geht, weichen die Ritter in den Nebel aus und fallen Euch in den Rücken. So hat der Schleier hier schon immer gekämpft.\n\nDiese drei Pfähle sind aus dem Gebälk der Abtei geschnitten, und ich habe über jedem eine Nacht lang gebetet. Setzt sie rund um den Hain. Wo sie stehen, lichtet sich der Nebel – und niemand kann sich mehr darin verstecken.",
        summary: "Setzt Wennas drei gesegnete Pfähle rund um den Schattenhain.",
        progress: "Drei Pfähle, drei Gebete. Mehr habe ich nicht. Es muss reichen.",
        complete: "Ich sehe es von hier: Der Nebel über dem Hain reißt auf, zum ersten Mal seit Jahren. Jetzt kann sich Vaels Garde nicht mehr verstecken. Geht zu Sela – sie wartet nur noch auf Euch.",
        objs: &[
            Obj::Use { x: 572.0, z: 212.0, verb: "Pfahl setzen", label: "Pfahl am Moorweg gesetzt", look: SpotLook::StakePlace },
            Obj::Use { x: 648.0, z: 214.0, verb: "Pfahl setzen", label: "Pfahl am Schwarzwasser gesetzt", look: SpotLook::StakePlace },
            Obj::Use { x: 612.0, z: 284.0, verb: "Pfahl setzen", label: "Pfahl am Steinkreis gesetzt", look: SpotLook::StakePlace },
        ],
        area: area(610.0, 240.0, 42.0),
        ..q(Q::BlessedStakes, "Gesegnete Pfähle", 28, Moor, Npc::Wenna, Npc::Wenna)
    },
    // ==================================================================== Die verstreuten Funken: über die Landenge
    QuestDef {
        prereq: &[Q::Malvoren], story: true, gold: 300, xp_mult: 0.5, min_level: 29,
        text: "Die Weltenglut brennt wieder – aber nicht ganz. Als Malvoren fiel, zerriss der Schleier, und was er in dreihundert Jahren geraubt hatte, kam frei: Funken der Weltenglut. Nicht alle sind heimgekehrt. Ich habe sie nach Norden ziehen sehen, über die Landenge hinaus, wie einen Schwarm Glühwürmchen.\n\nIn Funkenwacht hält Hauptfrau Yrsa die Wacht. Nehmt die Nordstraße zwischen Rußwald und Eiszacken. Was der Schleier gestohlen hat, soll kein anderer aufsammeln.",
        summary: "Reist über die nördliche Landenge nach Funkenwacht und sprecht mit Hauptfrau Yrsa.",
        progress: "",
        complete: "Vom Schwelsee kommt Ihr? Dann wisst Ihr, was nachts auf die Steppe regnet. Wir hielten es für Sternschnuppen – bis das Gras zu glimmen begann und das Getier wie toll wurde. Ich hätte nach Hilfe geschickt, wenn ich gewusst hätte, wohin. Und jetzt steht ein Glutgeweckter vor meinem Tor. Willkommen am Rand der Welt.",
        objs: &[Obj::Talk { npc: Npc::Yrsa, label: "Mit Hauptfrau Yrsa gesprochen" }],
        area: area(-250.0, -820.0, 12.0),
        ..q(Q::BeyondTheNeck, "Jenseits der Landenge", 30, Lake, Npc::EmberWarden, Npc::Yrsa)
    },
    // ==================================================================== Bernsteinsteppe (30–33)
    QuestDef {
        prereq: &[Q::BeyondTheNeck], story: true, gold: 380, xp_mult: 0.5, min_level: 29, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Seit drei Nächten fallen Sterne auf die Steppe. Keine Sterne – Funken. Wo sie liegen, glimmt das Goldgras, ohne zu verbrennen, und alles, was Zähne hat, kommt und kreist darum wie Motten ums Licht.\n\nMeine Leute verbrennen sich die Hände daran. Nehmt diese Laterne – ihr Glas ist Bernstein, und Bernstein hält Glut, ohne zu brennen, sagen die Alten. Drei Funken liegen in der Goldgrasebene westlich der Wacht. Fangt sie ein, bevor die Raptoren es tun.",
        summary: "Fangt drei gefallene Funken in der Goldgrasebene mit Yrsas Bernsteinlaterne ein.",
        progress: "Ihr seht sie nachts, aber auch am Tag: dort, wo das Gras golden flimmert. Haltet die Laterne ruhig.",
        complete: "Drei Funken in einer Laterne – und das Glas ist nicht einmal warm. Bei allen Winden. Ich schließe sie in der Wacht ein, bis wir wissen, wohin sie gehören. Aber Bram sagt, es seien Hunderte gefallen. Und nicht alle liegen noch im Gras.",
        objs: &[
            Obj::Use { x: -460.0, z: -855.0, verb: "Funken einfangen", label: "Erster Funke eingefangen", look: SpotLook::FallenSpark },
            Obj::Use { x: -470.0, z: -893.0, verb: "Funken einfangen", label: "Zweiter Funke eingefangen", look: SpotLook::FallenSpark },
            Obj::Use { x: -432.0, z: -938.0, verb: "Funken einfangen", label: "Dritter Funke eingefangen", look: SpotLook::FallenSpark },
        ],
        area: area(-465.0, -900.0, 40.0),
        ..q(Q::SparksInTheGrass, "Funken im Goldgras", 30, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::BeyondTheNeck], gold: 360, xp_mult: 0.4, min_level: 29, reward: Reward::Potions(6),
        text: "Wenn die Wacht schon nicht schlafen kann, soll sie wenigstens satt sein. Ich richte ein Fest aus – für die Wachleute, für die Hirten, für jeden, der noch lachen kann.\n\nDafür brauche ich Fleisch: sechs Goldhauerkeulen von den Keilern auf den Weiden südlich der Wacht. Und Sternenhafer fürs Brot, der wächst gleich daneben. Beeilt Euch, ehe die Goldhauer von selbst zum Fest kommen.",
        summary: "Bringt Talla 6 Goldhauerkeulen und schneidet 6 Bund Sternenhafer auf den Weiden südlich der Wacht.",
        progress: "Ohne Fleisch kein Fest. Ohne Brot auch nicht. Ohne Bier sowieso nicht, aber das habe ich.",
        complete: "Das wird ein Fest, von dem man bis nach Kohlstatt redet! Ihr sitzt natürlich am Kopfende. Und nehmt das hier – für unterwegs.",
        objs: &[
            Obj::Collect { key: "q_tuskham", name: "Goldhauerkeule", glyph: Glyph::Food, count: 6, from: &[SteppeBoar], chance: 0.6 },
            Obj::Gather { node: NodeKind::StarOat, count: 6, label: "Sternenhafer geschnitten" },
        ],
        area: area(-275.0, -725.0, 35.0),
        ..q(Q::SteppeFeast, "Ein Fest für die Wacht", 30, Steppe, Npc::Talla, Npc::Talla)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], story: true, gold: 400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Legs, Slot::Head, Slot::Hands]),
        text: "Raptoren jagen in Rudeln, fünf, sechs Tiere. Was ich jetzt in der Steppe sehe, sind keine Rudel mehr. Das sind Heere. Und sie fürchten das Feuer nicht mehr – sie laufen darauf zu.\n\nAlle Spuren führen nach Osten, in die Raptorenklamm. Geht hin, seht Euch den Eingang an und dünnt sie aus. Acht Raptoren weniger heißt acht Hirten mehr, die heimkommen.",
        summary: "Erkundet den Eingang der Raptorenklamm und erlegt 8 Steppenraptoren.",
        progress: "Hört Ihr das Klicken? Das sind ihre Krallen auf dem Stein.",
        complete: "Ein Leittier, sagt Ihr? Groß wie ein Ochse, mit Glut in den Augen? Dann ist es wahr. Scharfzahn. Die Hirten erzählen sich, er habe einen fallenden Stern gefressen. Ich hielt es für Geschwätz.",
        objs: &[
            Obj::Explore { x: -130.0, z: -895.0, radius: 18.0, label: "Eingang der Raptorenklamm erkundet" },
            Obj::Kill { enemies: &[Raptor], count: 8, label: "Steppenraptoren erlegt" },
        ],
        area: area(-145.0, -905.0, 30.0),
        ..q(Q::RaptorTracks, "Spuren zur Klamm", 31, Steppe, Npc::Bram, Npc::Bram)
    },
    QuestDef {
        prereq: &[Q::BeyondTheNeck], gold: 420, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Feet]),
        text: "Meine letzte Karawane aus dem Süden ist nie angekommen. Gestern hat ein Hirte den Wagen gefunden – westlich der Wacht, umgestürzt, die Ochsen fort, die Kisten im Gras verstreut. Goblins, sagt er. Krummzähne.\n\nBergt, was noch da ist. Aber seid gewarnt: Goblins kommen immer zurück, wenn es noch etwas zu holen gibt. Haltet den Wagen, bis sie es aufgeben.",
        summary: "Bergt 5 Frachtkisten bei der überfallenen Karawane und haltet sie gegen 3 Wellen Goblins.",
        progress: "Jede Kiste ist eine Woche Lohn für meine Fuhrleute.",
        complete: "Fünf Kisten – und die Goblins laufen? Ihr seid mehr wert als jede Eskorte, die ich je bezahlt habe. Sucht Euch etwas aus.",
        objs: &[
            Obj::Gather { node: NodeKind::CargoCrate, count: 5, label: "Frachtkisten geborgen" },
            Obj::Defend { x: -360.0, z: -760.0, radius: 14.0, foes: &[Goblin, GoblinShaman], waves: 3, label: "Die Karawane gehalten", guard: Guarded::PlunderedCaravan },
        ],
        area: area(-360.0, -760.0, 25.0),
        ..q(Q::Caravan, "Die überfallene Karawane", 31, Steppe, Npc::Jasper, Npc::Jasper)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], story: true, gold: 400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::OffHand]),
        text: "Die Krummzahn-Goblins im Westen sammeln die Funken. Sie tragen sie in Beuteln um den Hals, und darin werden die Funken hart und schwarz wie Kohle – Glutsteine nennen sie sie.\n\nGoblins sammeln nichts, was sie nicht essen oder verkaufen können. Holt mir sechs dieser Steine. Ich will wissen, wer dafür bezahlt.",
        summary: "Nehmt den Krummzahn-Goblins im Westen 6 Glutsteine ab.",
        progress: "Wenn ein Goblin flieht, lasst ihn nicht entkommen. Die schnellen tragen die meisten Steine.",
        complete: "Seht Euch das an: In jeden Stein ist ein Zeichen geritzt. Eine Schwinge. Die Goblins haben die Funken nicht für sich gesammelt. Jemand kauft sie ihnen ab – und Goblins nehmen nur Bezahlung von Leuten, vor denen sie Angst haben.",
        objs: &[Obj::Collect { key: "q_emberstone", name: "Glutstein", glyph: Glyph::Gem, count: 6, from: &[Goblin, GoblinShaman], chance: 0.55 }],
        area: area(-425.0, -787.0, 30.0),
        ..q(Q::GoblinEmbers, "Glutsteine der Krummzähne", 31, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::RaptorTracks], gold: 300, xp_mult: 0.3,
        text: "Schlechte Nachricht von den Weiden: Ein Trupp Hügeltrolle zieht nach Norden, zu den Hünengräbern. Dort oben lebt der alte Haldor, allein, mit einem Stab und zu viel Stolz, um wegzulaufen.\n\nReitet zu ihm, so schnell Ihr könnt – die Trolle sind langsam, aber nicht so langsam. Wenn Ihr vor ihnen da seid, erlebt er vielleicht noch den Winter.",
        summary: "Reitet zu Grabhüter Haldor an den Hünengräbern, ehe die Trolle dort sind.",
        progress: "",
        complete: "Ein Reiter aus der Wacht? Und nicht einmal außer Atem. Trolle, sagt Ihr? Ich höre sie seit einer Stunde. Gut, dass Ihr da seid – meine Knie sind älter als die Gräber.",
        objs: &[Obj::Courier { x: -345.0, z: -945.0, radius: 10.0, secs: 62.0, label: "Rechtzeitig bei Haldor", to: Waiting::Haldor }],
        area: area(-345.0, -945.0, 12.0),
        ..q(Q::RideToBarrows, "Eilritt zu den Hünengräbern", 31, Steppe, Npc::Bram, Npc::Haldor)
    },
    QuestDef {
        prereq: &[Q::RideToBarrows], gold: 440, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Head]),
        text: "Die Hügeltrolle graben in den Hünengräbern. Sie suchen kein Gold – sie suchen Glut. Die Alten legten ihren Toten Glutsteine in die Hände, damit sie im Dunkeln nicht frieren. Jetzt reißen die Trolle sie heraus, und die Toten frieren.\n\nErschlagt fünf von ihnen. Und entzündet die Grablichter wieder, die sie umgestoßen haben – vier Stück. Die Toten sollen sehen, dass noch jemand an sie denkt.",
        summary: "Erschlagt 5 Hügeltrolle bei den Hünengräbern und entzündet 4 Grablichter.",
        progress: "Hört Ihr es knirschen? Das sind keine Steine. Das sind die Deckel der Gräber.",
        complete: "Vier Lichter auf den Hügeln, und kein Troll mehr, der gräbt. Die Alten schlafen wieder. Und noch etwas, Glutgeweckter: Vor drei Nächten stand ein Mann in rotem Mantel zwischen den Gräbern und sprach mit den Goblins. Sagt das Yrsa.",
        objs: &[
            Obj::Kill { enemies: &[HillTroll], count: 5, label: "Hügeltrolle erschlagen" },
            Obj::Gather { node: NodeKind::SpiritLantern, count: 4, label: "Grablichter entzündet" },
        ],
        area: area(-275.0, -990.0, 30.0),
        ..q(Q::BarrowTrolls, "Grabschänder", 32, Steppe, Npc::Haldor, Npc::Haldor)
    },
    QuestDef {
        prereq: &[Q::GoblinEmbers], gold: 500, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]), excludes: &[Q::Krummzahn],
        text: "Nicht hauen! Nicht hauen! Knirz ist nicht wie die anderen. Knirz hat nur Ziegen gestohlen, nie Menschen.\n\nHäuptling Krummzahn frisst jetzt Glutsteine, unten in seinen Bauen, und wird groß und böse. Oben im Lager passt Schiefmaul auf, sein Vogt, und wer nicht mitfrisst, kommt in den Käfig. Drei Käfige, meine Brüder drin. Ihr macht sie auf, ja? Dann laufen wir weit weg, über die Berge, und stehlen nie wieder Ziegen. Fast nie.",
        summary: "Öffnet die drei Käfige im Goblinlager Krummzahn und befreit Knirz' Brüder.",
        progress: "Leise sein! Die Schamanen hören alles. Nur ihre eigenen Lügen nicht.",
        complete: "Alle draußen! Alle! Knirz vergisst das nie. Goblins vergessen alles – Knirz nicht. Hier, das hat Knirz … gefunden. Ehrlich gefunden. Fast ehrlich.",
        objs: &[
            Obj::Use { x: -432.0, z: -800.0, verb: "Käfig öffnen", label: "Erster Käfig geöffnet", look: SpotLook::GoblinCage },
            Obj::Use { x: -408.0, z: -778.0, verb: "Käfig öffnen", label: "Zweiter Käfig geöffnet", look: SpotLook::GoblinCage },
            Obj::Use { x: -450.0, z: -772.0, verb: "Käfig öffnen", label: "Dritter Käfig geöffnet", look: SpotLook::GoblinCage },
        ],
        area: area(-430.0, -785.0, 28.0),
        ..q(Q::Outcasts, "Die Ausgestoßenen", 32, Steppe, Npc::Knirz, Npc::Knirz)
    },
    QuestDef {
        prereq: &[Q::Outcasts], gold: 320, xp_mult: 0.3, reward: Reward::Potions(6),
        text: "Ihr wollt zu Krummzahn? Knirz kennt den Weg! Nicht durch das große Loch, wo der Kopfgeldmann steht – durch das kleine, wo die Luft rausgeht. Da sind Knirz und seine Brüder immer raus, wenn es Prügel gab.\n\nKnirz hat einen weißen Stein davorgelegt. Sucht ihn. Und dann sagt dem Kopfgeldmann, Knirz schickt Euch. Knirz glaubt er nicht. Euch vielleicht.",
        summary: "Sucht Knirz' geheimes Luftloch in die Krummzahnbaue und meldet es Kopfgeldjäger Rask am Tor.",
        progress: "",
        complete: "Ein Luftloch, hinter einem weißen Stein? Ich suche seit Wochen nach einem zweiten Weg in die Baue. Und das zeigt Euch ein Goblin? … Na, wenn Krummzahns eigene Leute ihn loswerden wollen, umso besser. Wenn wir hinuntergehen, weiß ich jetzt, wo keiner hinsieht.",
        objs: &[Obj::Explore { x: -158.0, z: -792.0, radius: 10.0, label: "Knirz' Luftloch gefunden" }],
        area: area(-150.0, -786.0, 16.0),
        ..q(Q::KnirzKnowsTheWay, "Knirz kennt den Weg", 32, Steppe, Npc::Knirz, Npc::Rask)
    },
    QuestDef {
        prereq: &[Q::Caravan], gold: 500, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]), excludes: &[Q::Outcasts],
        text: "Die Goblins, die meine Karawane geplündert haben, gehören zu Häuptling Krummzahn. Der Häuptling selbst hockt unten in seinen Bauen und frisst Glutsteine. Oben im Lager im Westen führt sein Vogt das Wort: Schiefmaul, fett und gierig, der die Raubzüge plant und die Beute zählt.\n\nKein Wagen fährt sicher, solange er lebt. Holt Euch den Vogt – und schickt ein paar seiner Krieger gleich hinterher. Mir ist gleich, ob er Ausgestoßene in Käfigen hält. Goblins sind Goblins.",
        summary: "Erschlagt Schiefmaul, Krummzahns Vogt, und 6 seiner Goblins im Lager Krummzahn.",
        progress: "Er ist leicht zu finden. Er ist der Dickste.",
        complete: "Der Vogt ist tot? Dann fahren die Wagen wieder – bis Krummzahn einen neuen schickt. Den Häuptling holt Ihr nicht allein aus seinen Bauen; Kopfgeldjäger Rask am Eingang sammelt Leute dafür. Was aus den Goblins in den Käfigen wird? Nicht mein Problem. Eures vielleicht. Hier, Euer Anteil.",
        objs: &[
            Obj::Hunt { en: Goblin, name: "Schiefmaul, Krummzahns Vogt", x: -455.0, z: -765.0, label: "Schiefmaul erschlagen" },
            Obj::Kill { enemies: &[Goblin, GoblinShaman], count: 6, label: "Krummzahn-Goblins erschlagen" },
        ],
        area: area(-435.0, -780.0, 30.0),
        ..q(Q::Krummzahn, "Krummzahns Vogt", 32, Steppe, Npc::Jasper, Npc::Jasper)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], gold: 420, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Die Palisade hält Raptoren ab – aber keine Raptoren, die keine Angst mehr haben. Ich will Spitzen auf die Pfähle setzen: Mondsilber, das beißt, und Raptorenkrallen, die man hineinschmiedet. Alte Steppenkunst. Das Tier fürchtet seine eigene Kralle.\n\nDas Mondsilber findet Ihr im Felsgrund nordöstlich der Wacht. Die Krallen tragen die Raptoren gleich daneben. Vier Brocken, fünf Krallen.",
        summary: "Baut 4 Brocken Mondsilber nordöstlich der Wacht ab und bringt Ortwin 5 Raptorenkrallen.",
        progress: "Ohne Spitzen ist eine Palisade nur ein Zaun.",
        complete: "Gutes Erz. Gute Krallen. Morgen hat die Wacht Zähne. Und Ihr – nehmt Euch etwas aus meiner Esse.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonsilverVein, count: 4, label: "Mondsilber abgebaut" },
            Obj::Collect { key: "q_raptorclaw", name: "Raptorenkralle", glyph: Glyph::Paw, count: 5, from: &[Raptor], chance: 0.6 },
        ],
        area: area(-190.0, -920.0, 35.0),
        ..q(Q::AmberSteel, "Zähne für die Palisade", 32, Steppe, Npc::Ortwin, Npc::Ortwin)
    },
    QuestDef {
        prereq: &[Q::GoblinEmbers, Q::RaptorTracks, Q::BarrowTrolls], story: true, gold: 600, xp_mult: 0.65, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Haldor hat ihn gesehen, und die Hirten auch: einen Mann in rotem Mantel, nachts bei den Hünengräbern im Norden. Die Goblins bringen ihm die Glutsteine, und er zahlt mit etwas, das sie mehr fürchten als lieben.\n\nHeute Nacht ist er wieder dort, bei den Gräbern östlich von Haldors Hütte. Sucht zuerst die Stelle, an der er die Goblins trifft – Haldor sagt, bei einem umgestürzten Grabstein –, und wartet dort auf ihn. Stellt ihn. Lebend wäre mir lieber – aber ich glaube nicht, dass er Euch die Wahl lässt.",
        summary: "Findet den Treffpunkt des Funkenträgers bei den Hünengräbern und stellt den Mann im roten Mantel.",
        progress: "Er wartet auf die Goblins. Lasst ihn auf Euch warten.",
        complete: "Er trug Briefe bei sich, mit dem Siegel einer Schwinge: ‚Die Schwinge ruft die Funken heim. Füttert den Rudelführer, bis er reif ist.‘ Reif! Sie mästen Scharfzahn mit Funken wie eine Gans, um ihn später auszuweiden und die Glut zu ernten. Für wen auch immer diese Schwinge ist.",
        objs: &[
            Obj::Explore { x: -232.0, z: -994.0, radius: 10.0, label: "Ossrics Treffpunkt gefunden" },
            Obj::Hunt { en: DragonCultist, name: "Funkenträger Ossric", x: -205.0, z: -1000.0, label: "Funkenträger Ossric gestellt" },
        ],
        area: area(-218.0, -997.0, 26.0),
        ..q(Q::RedCloak, "Der Mann im roten Mantel", 32, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::RedCloak], story: true, gold: 1100, xp_mult: 1.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Scharfzahn. Ich will nicht warten, bis der Kult kommt und ihn ‚erntet‘ – und ich will nicht wissen, was ein Funke in einem Raptor anrichtet, wenn er ganz aufgeht.\n\nEr liegt hinten in der Raptorenklamm auf dem warmen Stein, umgeben von seinem Rudel. Er springt, wenn man es am wenigsten erwartet, und er ruft sein Rudel, wenn er blutet. Bringt es zu Ende, Glutgeweckter. Für Funkenwacht.",
        summary: "Erlegt Scharfzahn den Rudelführer in der Raptorenklamm.",
        progress: "Die Klamm ist still. Zu still. Er weiß, dass Ihr kommt.",
        complete: "Er ist tot – und Ihr glüht. Der Funke aus seiner Brust ist zu Euch geflogen, nicht wahr? Ich hab es von der Palisade aus gesehen: eine Sternschnuppe, die nach oben fällt. Die Steppe wird wieder still. Funkenwacht dankt Euch, Glutgeweckter.",
        objs: &[Obj::Kill { enemies: &[Scharfzahn], count: 1, label: "Scharfzahn erlegt" }],
        area: area(-90.0, -960.0, 18.0),
        ..q(Q::Scharfzahn, "Scharfzahn der Rudelführer", 33, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::Scharfzahn], story: true, gold: 240, xp_mult: 0.3,
        text: "Ossrics Briefe nennen noch zwei Ernten: ‚die Mutter im Grün‘ und ‚die Königin im Glas‘. Das ist der Süden – die Dampfwildnis und die Sengwüste, jenseits der anderen Landenge.\n\nWurmhort liegt gleich nebenan im Osten, ja. Aber wenn diese Schwinge die Funken aus dem Süden bekommt, ist es gleich, wie viele Klingen Vaska dort oben hat. Schneidet ihr zuerst die Ernte ab. Hainhüterin Nayla in Dampfhain wird Euch brauchen. Jaspers Karawane bringt Euch bis Kohlstatt, von dort reitet Ihr die Straße nach Süden, über die andere Landenge.",
        summary: "Reist in die Dampfwildnis und sprecht mit Hainhüterin Nayla in Dampfhain.",
        progress: "",
        complete: "Aus der Steppe kommt Ihr? Mit einem Funken in der Brust, den man bis hierher spürt? Dann wisst Ihr, warum der Wald so schnell atmet. Willkommen in Dampfhain.",
        objs: &[Obj::Talk { npc: Npc::Nayla, label: "Mit Hainhüterin Nayla gesprochen" }],
        area: area(-250.0, 810.0, 12.0),
        ..q(Q::ToSmaragdhain, "Die Ernte im Süden", 33, Steppe, Npc::Yrsa, Npc::Nayla)
    },
    // ==================================================================== Smaragdwildnis (32–35)
    QuestDef {
        prereq: &[Q::ToSmaragdhain], story: true, gold: 440, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Ihr kommt keinen Augenblick zu früh. Nordwestlich der Palisade liegen unsere Setzlingsgärten – jeder Baum im Hain war einmal ein Setzling dort. Seit dem Sternenregen kriechen die Würgeranken aus dem Dickicht und reißen sie aus, und die Spinnen folgen ihnen.\n\nDer Wald hat uns nie angegriffen. Nie. Haltet die Gärten, bis sie aufgeben. Danach reden wir darüber, was ihn so wütend macht.",
        summary: "Haltet die Setzlingsgärten nordwestlich von Dampfhain gegen 3 Wellen aus Ranken und Spinnen.",
        progress: "Hört Ihr das Rascheln? Das ist kein Wind.",
        complete: "Sie ziehen sich zurück. Ihr habt die Gärten gehalten – und mit ihnen hundert Jahre Wald, die noch wachsen sollen. Ich danke Euch, Glutgeweckter.",
        objs: &[Obj::Defend { x: -320.0, z: 755.0, radius: 14.0, foes: &[Strangler, JungleSpider], waves: 3, label: "Setzlingsgärten gehalten", guard: Guarded::SeedlingBeds }],
        area: area(-320.0, 755.0, 20.0),
        ..q(Q::Seedlings, "Ranken an den Setzlingen", 33, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], story: true, gold: 420, xp_mult: 0.35, reward: Reward::Potions(6),
        text: "Das halbe Dorf hat Bauchkrämpfe, und die Kinder haben grüne Lippen. Das Wasser. Seit dem Sternenregen spucken die Giftkröten im Froschgrund ihr Gift in die Quellen – leuchtendes Gift, wie ich es noch nie gesehen habe.\n\nIch habe ein Gegenmittel gebraut. Gießt es in die drei Quellen im Froschgrund, westlich von hier. Und haltet den Mund geschlossen, wenn die Kröten spucken.",
        summary: "Gießt Sajas Gegengift in die drei vergifteten Quellen im Froschgrund.",
        progress: "Drei Quellen. Ihr erkennt sie am Leuchten – Wasser sollte nicht leuchten.",
        complete: "Das Wasser wird klar, ich sehe es schon in meinen Krügen. Aber wisst Ihr, was mich nicht schlafen lässt? Kröten spucken kein Licht. Irgendetwas hat sie damit gefüttert.",
        objs: &[
            Obj::Use { x: -455.0, z: 850.0, verb: "Gegengift eingießen", label: "Nördliche Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -470.0, z: 905.0, verb: "Gegengift eingießen", label: "Westliche Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -400.0, z: 915.0, verb: "Gegengift eingießen", label: "Südliche Quelle gereinigt", look: SpotLook::FoulSpring },
        ],
        area: area(-440.0, 885.0, 35.0),
        ..q(Q::PoisonedSprings, "Vergiftete Quellen", 33, Jungle, Npc::Saja, Npc::Saja)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 380, xp_mult: 0.25, reward: Reward::Potions(6),
        text: "Wisst Ihr, was in der Wildnis eine Delikatesse ist? Krötenschenkel. Gebraten, mit grünem Pfeffer. Die Leute stehen bis zur Palisade an.\n\nNur sind die Giftkröten am Südrand, bei den Fledermausgrotten, zu groß geworden für mein Netz. Bringt mir sechs Schenkel. Nur die Hinterbeine – das Gift sitzt vorn. Glaube ich.",
        summary: "Bringt Pemm 6 Krötenschenkel von den Giftkröten am Südrand der Wildnis.",
        progress: "Hinterbeine! Die Vorderbeine kann man nicht essen. Glaube ich.",
        complete: "Prächtige Schenkel! Heute Abend gibt es Krötenbraten für alle, und Ihr bekommt die erste Portion. Nein? Dann eben Tränke. Bleibt mehr für mich.",
        objs: &[Obj::Collect { key: "q_toadleg", name: "Krötenschenkel", glyph: Glyph::Food, count: 6, from: &[JungleToad], chance: 0.7 }],
        area: area(-200.0, 940.0, 30.0),
        ..q(Q::ToadLegs, "Krötenschenkel", 33, Jungle, Npc::Pemm, Npc::Pemm)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 420, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::Head]),
        text: "Der Westpfad, auf dem die Flößer ihr Holz schleppen, ist ein einziges Netz geworden. Smaragdspinnen, groß wie Hunde, spannen ihre Fäden über Nacht von Baum zu Baum. Gestern hing ein Händler darin. Wir haben ihn herausgeschnitten. Er redet nicht mehr viel.\n\nErschlagt fünf Spinnen und verbrennt fünf Eiernetze, bevor die Brut schlüpft. Mit Eurer Glut sollte das schnell gehen.",
        summary: "Erschlagt 5 Smaragdspinnen und verbrennt 5 Eiernetze am Westpfad.",
        progress: "Achtet auf Eure Füße. Und auf Eure Haare. Und auf alles.",
        complete: "Der Pfad ist frei, und die Eier sind Asche? Ihr seid mein Held. Na ja – nach meinem Vater. Und nach Tamo. Wo wir gerade von Tamo reden …",
        objs: &[
            Obj::Kill { enemies: &[JungleSpider], count: 5, label: "Smaragdspinnen erschlagen" },
            Obj::Gather { node: NodeKind::WebSac, count: 5, label: "Eiernetze verbrannt" },
        ],
        area: area(-400.0, 780.0, 30.0),
        ..q(Q::EmeraldWebs, "Netze am Westpfad", 33, Jungle, Npc::Ari, Npc::Ari)
    },
    QuestDef {
        prereq: &[Q::EmeraldWebs], gold: 260, xp_mult: 0.2,
        text: "Tamo, mein Flößer, ist vor vier Tagen zu den Fledermausgrotten im Südosten gegangen, um Harz zu holen. Er sagt immer: ‚Bin vor dem Abendessen zurück.‘ Er hat noch nie ein Abendessen verpasst. Nie.\n\nFindet ihn. Und wenn er lebt, sagt ihm, dass ich ihn umbringe.",
        summary: "Sucht Flößer Tamo bei den Fledermausgrotten im Südosten.",
        progress: "",
        complete: "Ari schickt Euch? Dieser alte Flusskrebs. Er bringt mich um, sagt er? Soll er sich hinten anstellen – die Fledermäuse waren zuerst da.",
        objs: &[Obj::Talk { npc: Npc::Tamo, label: "Flößer Tamo gefunden" }],
        area: area(-60.0, 965.0, 12.0),
        ..q(Q::LostRafter, "Der verschollene Flößer", 33, Jungle, Npc::Ari, Npc::Tamo)
    },
    QuestDef {
        prereq: &[Q::LostRafter], gold: 460, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Die Flatterer haben mir die Fackel aus der Hand geschlagen, und ohne Licht finde ich den Weg aus den Grotten nicht – nicht mit dem Harz auf dem Rücken. Ich sitze hier seit vier Tagen und zähle Fledermäuse.\n\nDrinnen wachsen Leuchtpilze. Pflückt mir sechs, dann leuchten sie mir heim. Und wenn Ihr schon dabei seid: fünf Flatterer weniger, und ich höre vielleicht auf zu zählen.",
        summary: "Pflückt 6 Leuchtpilze in den Fledermausgrotten und erschlagt 5 Grottenflatterer.",
        progress: "Einhundertzwölf. Einhundertdreizehn. Oh – Ihr seid es.",
        complete: "Licht! Echtes, grünes, stinkendes Pilzlicht! Damit finde ich heim. Sagt Ari, ich komme zum Abendessen. Und nehmt das hier – Flößerlohn, ehrlich verdient.",
        objs: &[
            Obj::Gather { node: NodeKind::GlowShroom, count: 6, label: "Leuchtpilze gepflückt" },
            Obj::Kill { enemies: &[GrottoBat], count: 5, label: "Grottenflatterer erschlagen" },
        ],
        area: area(-105.0, 930.0, 30.0),
        ..q(Q::Glowlight, "Pilzlicht", 34, Jungle, Npc::Tamo, Npc::Tamo)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 460, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Shoulders]),
        text: "Mein Holzplatz liegt südöstlich der Palisade, da, wo das Schattenholz wächst – das härteste Holz der Wildnis. Lag. Eine Würgeranke, so alt und knorrig wie die Bäume selbst, hat sich dort breitgemacht. Meine Leute nennen sie den Knorrenwürger. Er hat zwei Äxte gefressen. Und beinahe einen Holzfäller.\n\nFällt ihn. Und wenn er liegt, schlagt mir vier Stämme Schattenholz. Ich habe Aufträge.",
        summary: "Fällt den Knorrenwürger an Holts Holzplatz und schlagt 4 Schattenholzstämme.",
        progress: "Er sieht aus wie ein Baum. Bis er zuschlägt.",
        complete: "Der Knorrenwürger liegt? Dann ist mein Platz wieder ein Holzplatz und kein Friedhof für Äxte. Schaut, was ich aus dem ersten Stamm geschnitzt habe.",
        objs: &[
            Obj::Hunt { en: Strangler, name: "Der Knorrenwürger", x: -160.0, z: 900.0, label: "Knorrenwürger gefällt" },
            Obj::Gather { node: NodeKind::ShadowLog, count: 4, label: "Schattenholz geschlagen" },
        ],
        area: area(-175.0, 890.0, 25.0),
        ..q(Q::Gnarlstrangler, "Der Knorrenwürger", 34, Jungle, Npc::Holt, Npc::Holt)
    },
    QuestDef {
        prereq: &[Q::Seedlings, Q::PoisonedSprings], story: true, gold: 520, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Ranken, die angreifen. Kröten, die Licht spucken. Der Wald ist krank, und alles weist in den Hain der Dryaden im Süden, wo die Mutter der Dryaden wohnt. Sie hat den Wald geboren, sagen die Alten, und er gehorcht ihr.\n\nDie Dryaden und Ranken dort tragen seit dem Sternenregen glühende Samen in der Rinde. Bringt mir fünf davon. Und werft einen Blick in den Hain – aber geht der Mutter nicht zu nahe.",
        summary: "Sammelt 5 Glutsamen von Dornendryaden und Würgeranken und werft einen Blick in den Hain der Dryaden.",
        progress: "Die Samen glühen. Ihr werdet sie spüren, bevor Ihr sie seht.",
        complete: "Glutsamen. Funken, in Samen gesteckt und in die Rinde gepflanzt – das wächst nicht von selbst, das hat jemand gesät. Und die Mutter … Ihr habt es gesehen. Ihr Herz glüht. Jemand hat ihr einen Funken ins Herz gepflanzt, so wie sie Scharfzahn einen in den Bauch gestopft haben. Der Kult der Schwinge.",
        objs: &[
            Obj::Collect { key: "q_emberseed", name: "Glutsamen", glyph: Glyph::Flame, count: 5, from: &[Dryad, Strangler], chance: 0.6 },
            Obj::Explore { x: -330.0, z: 935.0, radius: 16.0, label: "Hain der Dryaden erkundet" },
        ],
        area: area(-315.0, 940.0, 30.0),
        ..q(Q::EmberSeeds, "Glutsamen", 34, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::PoisonedSprings], gold: 540, xp_mult: 0.35, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), excludes: &[Q::BurnTheThorns],
        text: "Holt will die Dryaden fällen. Holt würde auch einen kranken Hund fällen, wenn er bellt. Die Dryaden sind nicht böse – sie sind krank, so wie unsere Kinder krank waren. Die Glut in ihnen brennt, und sie schlagen um sich.\n\nIch habe eine Salbe aus Lotus und Harz gemischt. Tragt sie auf drei welke Dryadenbäume am Rand des Hains auf. Wenn ihre Geister sich erinnern, wer sie waren, legen sich die anderen vielleicht wieder schlafen.",
        summary: "Tragt Sajas Heilsalbe auf drei welke Dryadenbäume am Rand des Dryadenhains auf.",
        progress: "Seid sanft. Bäume merken sich, wer sie berührt hat.",
        complete: "Ich spüre es bis hierher – der Hain atmet ruhiger. Holt wird schimpfen. Soll er. Nehmt das hier, es ist aus dem Harz der alten Dryadenbäume gemacht – und meinen Dank, der schwerer wiegt.",
        objs: &[
            Obj::Use { x: -260.0, z: 975.0, verb: "Heilsalbe auftragen", label: "Erster Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
            Obj::Use { x: -375.0, z: 925.0, verb: "Heilsalbe auftragen", label: "Zweiter Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
            Obj::Use { x: -300.0, z: 905.0, verb: "Heilsalbe auftragen", label: "Dritter Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
        ],
        area: area(-310.0, 935.0, 40.0),
        ..q(Q::HealTheGrove, "Die kranken Dryaden", 34, Jungle, Npc::Saja, Npc::Saja)
    },
    QuestDef {
        prereq: &[Q::Gnarlstrangler], gold: 540, xp_mult: 0.35, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]), excludes: &[Q::HealTheGrove],
        text: "Saja sagt, die Dryaden sind krank. Mag sein. Kranke Wölfe beißen auch, und man krault ihnen nicht den Kopf. Die Dornendryaden haben letzte Woche drei Holzfäller an die Bäume genagelt – mit Dornen so lang wie mein Unterarm.\n\nFällt sechs von ihnen. Und bringt mir vier Stücke Herzholz. Aus Dryadenherzholz werden die besten Bögen, die es gibt, und wir werden Bögen brauchen.",
        summary: "Fällt 6 Dornendryaden im Hain und bringt Holt 4 Stücke Dryadenherzholz.",
        progress: "Sie heilen einander, wenn Ihr nicht aufpasst. Die Heilerinnen zuerst.",
        complete: "Sechs weniger, und das Herzholz ist gut – seht nur die Maserung. Saja redet nicht mehr mit mir. Das überlebe ich. Hier, aus dem ersten Stück.",
        objs: &[
            Obj::Kill { enemies: &[Dryad], count: 6, label: "Dornendryaden gefällt" },
            Obj::Collect { key: "q_heartwood", name: "Dryadenherzholz", glyph: Glyph::Leaf, count: 4, from: &[Dryad], chance: 0.55 },
        ],
        area: area(-320.0, 950.0, 28.0),
        ..q(Q::BurnTheThorns, "Herzholz", 34, Jungle, Npc::Holt, Npc::Holt)
    },
    QuestDef {
        prereq: &[Q::EmberSeeds], story: true, gold: 1300, xp_mult: 1.3, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Legs]),
        text: "Die Mutter der Dryaden. Ich habe als Kind zu ihren Füßen gespielt, und sie hat mir Blüten ins Haar gesteckt. Was jetzt im Hain steht, ist nicht mehr sie. Es ist der Funke, der sie von innen verbrennt, und er macht den ganzen Wald zu ihrer Waffe.\n\nBefreit sie. Sie wird Ranken aus dem Boden rufen und Dornen werfen, und sie heilt sich, wenn Ihr sie lasst. Lasst sie nicht. Und vergebt ihr – ich werde es tun.",
        summary: "Befreit die Mutter der Dryaden im Hain der Dryaden von ihrem Funken.",
        progress: "Der Hain ist still. Der Wald hält den Atem an.",
        complete: "Ich habe es gespürt, als sie fiel – wie ein Seufzen durch alle Bäume. Und den Funken habt Ihr, nicht der Kult. Zwei Funken in einer Brust. Brennt es? Ihr müsst es mir nicht sagen. Ich sehe es.",
        objs: &[Obj::Kill { enemies: &[DryadMother], count: 1, label: "Mutter der Dryaden befreit" }],
        area: area(-345.0, 962.0, 18.0),
        ..q(Q::DryadMother, "Die Mutter der Dryaden", 35, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::DryadMother], story: true, gold: 300, xp_mult: 0.2,
        text: "Ein Bote aus Sengmark kam heute Morgen, halb verdurstet: Die Brunnen der Sengwüste werden zu Glas. Karawanenmeisterin Zahra will die Stadt räumen lassen, wenn keine Hilfe kommt – die letzte Karawane bricht noch vor der Dämmerung auf.\n\nSengmark liegt im Osten, quer durch die Wildnis und den Sand. Reitet, so schnell Ihr könnt. Wenn die Karawane fort ist, ist auch die Stadt fort.",
        summary: "Reitet nach Sengmark, ehe Zahras Karawane aufbricht, und sprecht mit Karawanenmeisterin Zahra.",
        progress: "",
        complete: "Ihr kommt aus Dampfhain? Durch den Sand, in dieser Zeit? Gut – die Karawane bleibt. Wenn ein Glutgeweckter nach Sengmark reitet, räume ich nicht die Stadt. Willkommen.",
        objs: &[Obj::Courier { x: 250.0, z: 820.0, radius: 14.0, secs: 145.0, label: "Rechtzeitig in Sengmark", to: Waiting::Town }],
        area: area(250.0, 820.0, 14.0),
        ..q(Q::ToSandmark, "Ehe die Karawane geht", 35, Jungle, Npc::Nayla, Npc::Zahra)
    },
    // ==================================================================== Glaswüste (34–37)
    QuestDef {
        prereq: &[Q::ToSandmark], story: true, gold: 480, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Schmeckt Ihr das? Das Wasser aus dem Ostbrunnen. Bitter, und es glitzert im Becher wie zerstoßenes Glas. Wer zu viel davon trinkt, dem wird der Mund zu Stein.\n\nDie Wüstentausendfüßler kriechen nachts in die Brunnenschächte. Sie tragen Giftblasen voll flüssigem Glas im Leib, und irgendetwas schickt sie dorthin. Bringt mir fünf dieser Blasen, damit Imrik sie untersuchen kann, und deckt den Ostbrunnen ab, bevor noch mehr hineinkriechen.",
        summary: "Sammelt 5 Glasgiftblasen von Wüstentausendfüßlern und deckt den Ostbrunnen ab.",
        progress: "Trinkt nichts, was glitzert.",
        complete: "Fünf Blasen voll flüssigem Glas. Imrik wird blass werden. Und der Ostbrunnen ist zu – das kauft uns Zeit. Aber wer schickt die Tausendfüßler? Tiere tun so etwas nicht von selbst.",
        objs: &[
            Obj::Collect { key: "q_glassvenom", name: "Glasgiftblase", glyph: Glyph::Drop, count: 5, from: &[Centipede], chance: 0.55 },
            Obj::Use { x: 440.0, z: 760.0, verb: "Brunnen abdecken", label: "Ostbrunnen abgedeckt", look: SpotLook::OpenWell },
        ],
        area: area(430.0, 780.0, 30.0),
        ..q(Q::BitterWater, "Bitteres Wasser", 35, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 320, xp_mult: 0.25,
        text: "Nadirs Karawane sitzt bei den Gläsernen Dünen im Osten fest – ein Rad gebrochen, die Fässer leer. Sein Sohn ist zu Fuß hergelaufen, zwei Tage, mit nichts als einem Glasstein im Mund gegen den Durst.\n\nIch habe Wasserschläuche gefüllt. Nehmt sie und reitet. In dieser Hitze halten sie nicht mehr lange durch – weder die Schläuche noch die Leute.",
        summary: "Bringt Händler Nadir bei den Gläsernen Dünen Wasser, ehe es zu spät ist.",
        progress: "",
        complete: "Wasser! Bei allen Brunnen – Wasser! Trinkt, Kinder, trinkt langsam. Ihr habt uns das Leben gerettet, Fremder. Und meine Karawane dazu, und die ist mein Leben.",
        objs: &[Obj::Courier { x: 470.0, z: 855.0, radius: 10.0, secs: 90.0, label: "Wasser rechtzeitig gebracht", to: Waiting::StrandedCaravan }],
        area: area(470.0, 855.0, 12.0),
        ..q(Q::WaterRun, "Wasser für die Dünen", 35, Desert, Npc::Rasul, Npc::Nadir)
    },
    QuestDef {
        prereq: &[Q::WaterRun], gold: 500, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Head]),
        text: "Als das Rad brach, kippten die Wagen, und die Glasskorpione kamen aus dem Sand, als hätten sie darauf gewartet. Meine Kisten liegen in den Dünen verstreut, und die Skorpione hocken darauf wie Hennen auf ihren Eiern.\n\nHolt mir fünf Kisten zurück. Und jagt die Skorpione von meiner Ware – fünf sollten reichen, damit die anderen es sich merken.",
        summary: "Bergt 5 Frachtkisten von Nadirs Karawane und erschlagt 5 Glasskorpione.",
        progress: "Ihre Panzer sind aus Glas. Schlagt fest zu – oder klug.",
        complete: "Alles da, sogar das Spiegelglas für Imrik, und nicht einmal zerbrochen! Sucht Euch etwas aus. Nadir ist geizig, aber nicht undankbar.",
        objs: &[
            Obj::Gather { node: NodeKind::CargoCrate, count: 5, label: "Frachtkisten geborgen" },
            Obj::Kill { enemies: &[GlassScorpion], count: 5, label: "Glasskorpione erschlagen" },
        ],
        area: area(440.0, 885.0, 30.0),
        ..q(Q::StrandedCaravan, "Die gestrandete Karawane", 35, Desert, Npc::Nadir, Npc::Nadir)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 400, xp_mult: 0.25, reward: Reward::Potions(6),
        text: "Ihr seht aus, als bräuchtet Ihr einen Schnaps. Ich auch. Aber mein Feuerdornschnaps ist alle, und ohne ihn trinken die Fuhrleute das Brunnenwasser – und Ihr wisst ja, was dann geschieht.\n\nFeuerdorn wächst auf den Felsen nordöstlich der Stadt, zwischen den Dünen. Sechs Zweige, mit Beeren. Fasst die Dornen nicht an. Oder doch – dann wisst Ihr, warum er so heißt.",
        summary: "Sammelt 6 Zweige Feuerdorn auf den Felsen nordöstlich von Sengmark.",
        progress: "Die roten Beeren. Nicht die schwarzen. Die schwarzen sind für Feinde.",
        complete: "Sechs volle Zweige! Heute Abend brennt der Schnaps – im Glas und in der Kehle. Der erste Becher geht auf mich. Der zweite auch, wenn Ihr den ersten übersteht.",
        objs: &[Obj::Gather { node: NodeKind::Firethorn, count: 6, label: "Feuerdorn gesammelt" }],
        area: area(350.0, 745.0, 28.0),
        ..q(Q::FireSpice, "Feuerdornschnaps", 35, Desert, Npc::Dalia, Npc::Dalia)
    },
    QuestDef {
        prereq: &[Q::BitterWater], story: true, gold: 520, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Glas erinnert sich an das Feuer, das es gemacht hat. Diese Blasen hier – das Glas darin singt. Leise, aber ich höre es: Es ist nicht von dieser Wüste. Es ist von etwas, das tief unter dem Sand liegt und glüht.\n\nIch habe drei Spiegel geschliffen. Stellt sie auf den Kämmen der Gläsernen Dünen auf und richtet sie aus. Wenn sie das Glühen fangen, zeigen sie uns, woher es kommt.",
        summary: "Richtet Imriks drei Spiegel auf den Kämmen der Gläsernen Dünen aus.",
        progress: "Ein Spiegel ist nur so gut wie der Winkel, in dem er steht.",
        complete: "Seht – alle drei Spiegel werfen ihr Licht in dieselbe Richtung: nach Südwesten, zur Skorpionsgrube. Dort liegt es. Dort liegt sie. Die Glaskönigin. Ich dachte immer, sie sei ein Märchen für Kinder, die nachts nicht schlafen wollen.",
        objs: &[
            Obj::Use { x: 370.0, z: 870.0, verb: "Spiegel ausrichten", label: "Erster Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
            Obj::Use { x: 450.0, z: 920.0, verb: "Spiegel ausrichten", label: "Zweiter Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
            Obj::Use { x: 400.0, z: 945.0, verb: "Spiegel ausrichten", label: "Dritter Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
        ],
        area: area(410.0, 910.0, 40.0),
        ..q(Q::GlassMirrors, "Spiegel im Sand", 36, Desert, Npc::Imrik, Npc::Imrik)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 560, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]),
        text: "In den Dünen nördlich der Stadt jagt ein Glasskorpion, so groß wie ein Wagen. Die Fuhrleute nennen ihn Splitterschere, weil er mit der einen Schere einen Ochsen zerteilt und mit der anderen den Wagen. Zwei Karawanen hat er schon gefressen. Und meinen besten Lehrling.\n\nHolt mir seine Scheren. Aus ihrem Glas schleife ich Klingen, die durch Stahl gehen wie durch Wasser.",
        summary: "Erlegt den Glasskorpion Splitterschere in den Dünen nördlich von Sengmark.",
        progress: "Sein Panzer ist dicker als meine Esse. Sucht die Fugen.",
        complete: "Seine Scheren! Seht nur, wie das Licht darin bricht. Daraus wird etwas Großes – und das Erste davon gehört Euch.",
        objs: &[Obj::Hunt { en: GlassScorpion, name: "Splitterschere", x: 300.0, z: 700.0, label: "Splitterschere erlegt" }],
        area: area(300.0, 700.0, 20.0),
        ..q(Q::Shardclaw, "Splitterschere", 36, Desert, Npc::Kasim, Npc::Kasim)
    },
    QuestDef {
        prereq: &[Q::GlassMirrors], story: true, gold: 560, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "Die Skorpionsgrube. Seit meiner Kindheit meiden die Karawanen sie – man sagt, der Sand dort fresse Wagen. Jetzt weiß ich, warum: Dort unten liegt die Glaskönigin, und ihre Brut bewacht den Rand.\n\nRäumt die Grube. Sieben Glasskorpione, mindestens. Dann steigt hinab und seht nach, was dort unten glüht. Ich will wissen, womit wir es zu tun haben, bevor ich meine Leute hinschicke.",
        summary: "Erschlagt 7 Glasskorpione in der Skorpionsgrube und erkundet die Tiefe der Grube.",
        progress: "Der Sand dort ist warm. Das sollte er nicht sein.",
        complete: "Ein Krater aus schwarzem Glas, sagt Ihr, und darin etwas, das atmet? Dann ist sie wach. Und sie trinkt aus denselben Adern wie unsere Brunnen. Wir müssen ihr das Wasser nehmen, bevor sie uns unseres nimmt.",
        objs: &[
            Obj::Kill { enemies: &[GlassScorpion], count: 7, label: "Glasskorpione erschlagen" },
            Obj::Explore { x: 150.0, z: 960.0, radius: 12.0, label: "Tiefe der Grube erkundet" },
        ],
        area: area(150.0, 945.0, 30.0),
        ..q(Q::ScorpionPit, "Die Skorpionsgrube", 36, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GlassMirrors], gold: 570, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Ring]), excludes: &[Q::WormHunt],
        text: "Kasim will die Sandwürmer jagen. Kasim will alles jagen, was größer ist als er. Aber die Würmer sind älter als Sengmark – sie haben die Dünen gegraben, auf denen wir wohnen. Toll sind sie nur, weil die Königin singt und das Glas im Sand mitschwingt.\n\nIch habe drei Klanggläser geblasen. Stellt sie rund um die Wurmsenke auf. Ihr Ton ist tiefer als der der Königin – die Würmer werden ihm folgen, fort von der Karawanenstraße, und vielleicht wieder schlafen.",
        summary: "Stellt Imriks drei Klanggläser rund um die Wurmsenke auf.",
        progress: "Wenn der Boden summt, steht still. Würmer hören mit dem Bauch.",
        complete: "Hört Ihr das? Dieses tiefe Summen? Die Würmer ziehen nach Süden, fort von der Straße. Kein einziger tot, und die Karawanen fahren wieder. Kasim wird mich auslachen. Soll er.",
        objs: &[
            Obj::Use { x: 310.0, z: 995.0, verb: "Klangglas aufstellen", label: "Erstes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: 375.0, z: 955.0, verb: "Klangglas aufstellen", label: "Zweites Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: 335.0, z: 925.0, verb: "Klangglas aufstellen", label: "Drittes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
        ],
        area: area(340.0, 960.0, 40.0),
        ..q(Q::LureWorms, "Das Lied der Würmer", 36, Desert, Npc::Imrik, Npc::Imrik)
    },
    QuestDef {
        prereq: &[Q::Shardclaw], gold: 570, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Shoulders]), excludes: &[Q::LureWorms],
        text: "Imrik will den Würmern vorsingen. Mit Glas! Die Würmer fressen Karawanen, Freund, und sie hören nicht wegen eines Liedes damit auf. Ihre Zähne aber – Wurmzahn schneidet Glas, Stein und Stahl, und er wird nie stumpf.\n\nErlegt fünf Sandwürmer in der Wurmsenke und bringt mir drei Zähne. Dann ist die Straße frei, und ich habe Arbeit für ein Jahr.",
        summary: "Erlegt 5 Sandwürmer in der Wurmsenke und bringt Kasim 3 Wurmzähne.",
        progress: "Wenn der Sand sich hebt, springt. Nicht zur Seite – nach hinten.",
        complete: "Drei Zähne, lang wie Dolche! Imrik redet nicht mehr mit mir, aber das ist er gewohnt. Und Ihr bekommt die erste Klinge, die ich damit schneide.",
        objs: &[
            Obj::Kill { enemies: &[SandWorm], count: 5, label: "Sandwürmer erlegt" },
            Obj::Collect { key: "q_wormtooth", name: "Wurmzahn", glyph: Glyph::Bone, count: 3, from: &[SandWorm], chance: 0.6 },
        ],
        area: area(340.0, 965.0, 28.0),
        ..q(Q::WormHunt, "Wurmzähne", 36, Desert, Npc::Kasim, Npc::Kasim)
    },
    QuestDef {
        prereq: &[Q::ScorpionPit], story: true, gold: 600, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::Feet]),
        text: "Die Königin trinkt aus den Adern unter der Wüste. Der älteste Brunnen von allen liegt südlich der Stadt, in den Ruinen von Alt-Sengmark – dort, wo die Adern zusammenlaufen. Imrik hat aus den Giftblasen ein Gegenglas geschmolzen. Wenn es im Brunnen versinkt, wird ihr Wasser bitter.\n\nAber in den Ruinen hausen die Sandghule, die Toten von Alt-Sengmark, und sie hassen alles, was warm ist. Versenkt das Gegenglas im Brunnen und haltet ihn, bis es ganz versunken ist.",
        summary: "Versenkt Imriks Gegenglas im alten Brunnen von Alt-Sengmark und haltet ihn gegen 3 Wellen Sandghule.",
        progress: "Das Gegenglas sinkt langsam. Langsamer, als einem lieb ist.",
        complete: "Imrik sagt, das Glas ist ganz versunken, und die Adern schmecken jetzt nach seinem Gift statt nach ihrem. Die Königin wird durstig werden. Und wütend.",
        objs: &[
            Obj::Use { x: 260.0, z: 940.0, verb: "Gegenglas versenken", label: "Gegenglas versenkt", look: SpotLook::AncientWell },
            Obj::Defend { x: 260.0, z: 940.0, radius: 14.0, foes: &[DesertGhoul], waves: 3, label: "Alter Brunnen gehalten", guard: Guarded::SandmarkRuins },
        ],
        area: area(260.0, 940.0, 20.0),
        ..q(Q::GhoulWell, "Der Brunnen der Toten", 37, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GhoulWell], story: true, gold: 1500, xp_mult: 1.3, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Chest, Slot::MainHand, Slot::Trinket]),
        text: "Sie ist durstig, und sie kommt herauf. Die Späher sagen, der Krater in der Skorpionsgrube glüht wie ein Ofen. Wenn sie aus der Grube kriecht, frisst sie Sengmark – Brunnen, Mauern, Menschen.\n\nGeht ihr entgegen, Glutgeweckter. Ihr Panzer ist Glas, härter als Stahl, und ihr Stachel trägt das Gift, das unsere Brunnen verdorben hat. Wenn sie sich eingräbt, achtet auf den Sand. Bringt mir die Wüste zurück.",
        summary: "Erschlagt die Glaskönigin in ihrem Krater bei der Skorpionsgrube.",
        progress: "Der Sand bebt, wenn sie atmet.",
        complete: "Sie ist tot. Die Brunnen klären sich, und Imrik sagt, er hört das Glas nicht mehr singen. Und Ihr – drei Funken jetzt, Glutgeweckter. Ich sehe sie durch Eure Haut schimmern wie Kerzen hinter Pergament.",
        objs: &[Obj::Kill { enemies: &[GlassQueen], count: 1, label: "Glaskönigin erschlagen" }],
        area: area(140.0, 1000.0, 18.0),
        ..q(Q::GlassQueen, "Die Glaskönigin", 37, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GlassQueen], story: true, gold: 320, xp_mult: 0.2,
        text: "In Ossrics Briefen, in Naylas Glutsamen, im Krater der Königin – überall dasselbe Zeichen: eine Schwinge. Und Ihr wisst, wo eine Schwinge lebt, die Feuer frisst. Im Lindwurmgrat, gleich neben der Steppe, aus der Ihr gekommen seid.\n\nDrachenjägerin Vaska hält dort Wurmhort, seit zwanzig Jahren, gegen Glutschwinge und alles, was ihr dient. Geht zu ihr. Rasuls Wagen bringen Euch bis Funkenwacht, von dort ist es ein kurzer Ritt nach Osten. Nehmt Wasser mit – und unseren Dank. Sengmark vergisst nicht, wer ihm die Brunnen zurückgegeben hat.",
        summary: "Reist in den Lindwurmgrat und sprecht mit Drachenjägerin Vaska in Wurmhort.",
        progress: "",
        complete: "Drei Funken in einem Körper. Ich spüre die Hitze bis hierher, Glutgeweckter. Glutschwinge wird Euch über den ganzen Kamm riechen. Gut – dann müssen wir sie nicht suchen.",
        objs: &[Obj::Talk { npc: Npc::Vaska, label: "Mit Drachenjägerin Vaska gesprochen" }],
        area: area(250.0, -800.0, 12.0),
        ..q(Q::ToDrachenhort, "Das Zeichen der Schwinge", 37, Desert, Npc::Zahra, Npc::Vaska)
    },
    // ==================================================================== Drachenkamm (37–40)
    QuestDef {
        prereq: &[Q::ToDrachenhort], story: true, gold: 540, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Wenn Glutschwinge fliegt, sieht man sie nicht – man sieht ihren Schatten, und dann ist es zu spät. Darum haben wir Wachfeuer auf dem Kamm südwestlich der Feste: Wer sie brennen sieht, weiß, dass sie kommt, und läuft.\n\nDie Roten – ihr Kult – haben sie gelöscht, alle vier, in einer einzigen Nacht. Entzündet sie wieder. Ich will nicht im Dunkeln stehen, wenn sie kommt.",
        summary: "Entzündet die 4 Wachfeuer auf dem Kamm südwestlich von Wurmhort.",
        progress: "Vier Feuer. Ohne sie sind wir blind.",
        complete: "Ich sehe sie von der Mauer aus – vier Feuer auf dem Kamm. Zum ersten Mal seit einer Woche schlafe ich heute vielleicht.",
        objs: &[Obj::Gather { node: NodeKind::SignalFire, count: 4, label: "Wachfeuer entzündet" }],
        area: area(170.0, -740.0, 35.0),
        ..q(Q::RidgeBeacons, "Wachfeuer am Kamm", 37, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 340, xp_mult: 0.25,
        text: "Wachtmeister Rurik hält die Trollbrücke im Westen, mit vier Mann und einem Hund. Gestern kam sein Hund allein zurück, mit einem Zettel am Halsband: ‚Pech und Seile, schnell. Die Aschentrolle kommen.‘\n\nIch habe alles aufgeladen. Nehmt das schnellste Pferd, das wir haben, und reitet. Rurik ist stur, aber nicht dumm – er hält aus, solange er kann. Nicht länger.",
        summary: "Bringt Wachtmeister Rurik an der Trollbrücke Pech und Seile, ehe die Aschentrolle angreifen.",
        progress: "",
        complete: "Pech und Seile! Und ein Glutgeweckter obendrauf. Elin hat sich selbst übertroffen. Gerade rechtzeitig – hört Ihr das Grollen? Das sind sie.",
        objs: &[Obj::Courier { x: 75.0, z: -870.0, radius: 10.0, secs: 65.0, label: "Rechtzeitig an der Trollbrücke", to: Waiting::BridgeWatch }],
        area: area(75.0, -870.0, 12.0),
        ..q(Q::RideToBridge, "Pech und Seile", 37, Dragon, Npc::Elin, Npc::Rurik)
    },
    QuestDef {
        prereq: &[Q::RideToBridge], gold: 560, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Legs]),
        text: "Die Aschentrolle wollen die Brücke einreißen. Nicht, um hinüberzukommen – Trolle schwimmen nicht, und springen tun sie auch nicht. Sie wollen, dass niemand hinüberkommt. Jemand hat ihnen gesagt, dass die Straße zu bleiben soll.\n\nStützt die zwei Pfeiler ab, an denen sie schon gerüttelt haben, und erschlagt sechs von ihnen. Meine Männer halten Euch den Rücken frei. Soweit vier Mann einem den Rücken freihalten können.",
        summary: "Stützt die zwei Pfeiler der Trollbrücke ab und erschlagt 6 Aschentrolle.",
        progress: "Wenn ein Troll die Faust hebt, ist es zu spät zum Ausweichen. Weicht vorher aus.",
        complete: "Die Pfeiler stehen, und die Trolle liegen. Die Brücke hält – und die Straße nach Wurmhort bleibt offen. Wer immer den Trollen das eingeflüstert hat, wird sich ärgern.",
        objs: &[
            Obj::Use { x: 110.0, z: -890.0, verb: "Pfeiler abstützen", label: "Westpfeiler abgestützt", look: SpotLook::BridgePillar },
            Obj::Use { x: 130.0, z: -910.0, verb: "Pfeiler abstützen", label: "Ostpfeiler abgestützt", look: SpotLook::BridgePillar },
            Obj::Kill { enemies: &[AshTroll], count: 6, label: "Aschentrolle erschlagen" },
        ],
        area: area(120.0, -900.0, 30.0),
        ..q(Q::AshTrolls, "Die Trollbrücke", 38, Dragon, Npc::Rurik, Npc::Rurik)
    },
    QuestDef {
        prereq: &[Q::RidgeBeacons], story: true, gold: 640, xp_mult: 0.55, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Shoulders]),
        text: "Die Roten, wie wir sie nennen – der Kult der Schwinge – haben ihr Lager östlich der Feste aufgeschlagen, keine Meile vor unseren Mauern. Sie beten zu Glutschwinge, sie füttern sie, und sie bringen ihr, was sie in allen vier Ländern zusammenstehlen.\n\nGeht hin. Erschlagt sechs von ihnen und nehmt ihren Anführern die Befehle ab. Ich will wissen, was sie über Euch wissen.",
        summary: "Erschlagt 6 Drachenkultisten im Lager östlich der Feste und erbeutet 3 Kultbefehle.",
        progress: "Sie werfen Feuer. Drachenfeuer. Lasst Euch nicht anzünden.",
        complete: "‚Der Glutgeweckte kommt mit drei Funken. Lasst ihn kommen. Wenn er die Schwinge erreicht, ist die Ernte vollständig.‘ Sie wollen nicht, dass Ihr sie aufhaltet, Glutgeweckter. Sie wollen, dass Ihr zu ihr kommt. Ihr seid die letzte Ernte.",
        objs: &[
            Obj::Kill { enemies: &[DragonCultist], count: 6, label: "Drachenkultisten erschlagen" },
            Obj::Collect { key: "q_cultorder", name: "Kultbefehl", glyph: Glyph::Scroll, count: 3, from: &[DragonCultist], chance: 0.5 },
        ],
        area: area(430.0, -790.0, 30.0),
        ..q(Q::CultCamp, "Das Lager der Roten", 38, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 480, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Wisst Ihr, was gegen Drachenbrand hilft? Frostbier. Innen und außen. Man trinkt die Hälfte und kippt den Rest auf die Brandblasen – oder umgekehrt, je nachdem, wie schlimm es ist.\n\nDafür brauche ich Frostlotus. Der wächst am Hang östlich der Feste, wo das Schmelzwasser herunterkommt – das einzig Kalte im ganzen Kamm. Fünf Blüten, und der erste Krug geht auf mich.",
        summary: "Sammelt 5 Frostlotusblüten am Hang östlich von Wurmhort.",
        progress: "Kalt muss er sein. Wenn er warm ist, ist er welk.",
        complete: "Fünf Blüten, frisch wie ein Wintermorgen! Das Frostbier gärt bis morgen. Bis dahin nehmt die hier – gegen Brandblasen, falls Ihr nicht warten könnt.",
        objs: &[Obj::Gather { node: NodeKind::Frostlotus, count: 5, label: "Frostlotus gesammelt" }],
        area: area(380.0, -840.0, 30.0),
        ..q(Q::FrostAle, "Frostbier", 38, Dragon, Npc::Bolgar, Npc::Bolgar)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 560, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::OffHand]),
        text: "Am Aschenschlot im Osten wandern Feuergolems – Lava, die zu lange in der Sonne lag und auf die Idee kam, aufzustehen. In ihrer Brust brennt ein Glutkern, heißer als jede Esse, die ich je hatte.\n\nErschlagt fünf und bringt mir vier Kerne. Mit ihnen schmiede ich Runen, die selbst Drachenfeuer nicht schmilzt. Ihr werdet sie brauchen.",
        summary: "Erschlagt 5 Feuergolems am Aschenschlot und bringt Darvo 4 Glutkerne.",
        progress: "Fasst die Kerne nicht mit bloßen Händen an. Oh – Ihr könnt das? Na dann.",
        complete: "Vier Kerne, und sie glühen noch! Meine Esse wird singen. Die erste Rune geht an Euch.",
        objs: &[
            Obj::Kill { enemies: &[FireGolem], count: 5, label: "Feuergolems erschlagen" },
            Obj::Collect { key: "q_golemcore", name: "Glutkern", glyph: Glyph::Flame, count: 4, from: &[FireGolem], chance: 0.55 },
        ],
        area: area(420.0, -900.0, 32.0),
        ..q(Q::GolemCores, "Glutkerne", 38, Dragon, Npc::Darvo, Npc::Darvo)
    },
    QuestDef {
        prereq: &[Q::RidgeBeacons], story: true, gold: 600, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Head, Slot::OffHand, Slot::Neck]),
        text: "Ich studiere Glutschwinge seit dreißig Jahren und habe sie nie aus der Nähe gesehen. Das ist der Grund, warum ich noch lebe. Aber ihre Brut trägt ihr Feuer in den Schuppen. Die meisten Gelege hütet ihre Schwester Schwelgard tief im Bauch des Kamms, in den Brutkammern – dorthin geht niemand ohne eine ganze Gruppe. Ein paar aber liegen draußen auf dem Brutfelsen im Nordwesten, oberhalb der Trollbrücke.\n\nBringt mir von dort fünf Brutschuppen. Ich will verstehen, was sie mit den Funken macht.",
        summary: "Sammelt 5 Brutschuppen von der Drachenbrut am Brutfelsen im Nordwesten des Kamms.",
        progress: "Die Brut speit Feuer, lange bevor sie fliegen kann. Bedenkt das.",
        complete: "Diese Schuppen … sie glühen mit demselben Licht wie Ihr. Versteht Ihr? Sie sammelt die Funken nicht, um sie zu hüten. Sie frisst sie. Wenn sie genug gefressen hat, wird sie selbst zu einer Weltenglut – einer zweiten Sonne, die nicht wärmt, sondern verbrennt.",
        objs: &[Obj::Collect { key: "q_broodscale", name: "Brutschuppe", glyph: Glyph::Shield, count: 5, from: &[DragonWhelp], chance: 0.6 }],
        area: area(70.0, -990.0, 25.0),
        ..q(Q::DragonScales, "Schuppen der Brut", 38, Dragon, Npc::Sirion, Npc::Sirion)
    },
    QuestDef {
        prereq: &[Q::DragonScales], gold: 680, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Ring]), excludes: &[Q::BurnTheBrood],
        text: "Vaska will die Gelege am Brutfelsen zerschlagen. Ich verstehe sie. Aber eines der Eier ist kalt – noch nicht von ihrem Feuer berührt. Ein Drache, der nicht in ihrer Glut schlüpft, wäre … etwas anderes. Vielleicht ein Hüter des Kamms statt seiner Geißel.\n\nBergt dieses eine Ei und wickelt es in Glutmoos. Die Brut wird es nicht hergeben wollen – haltet sie fern, bis es sicher ist. Ich weiß, was ich verlange. Ich weiß auch, was es bedeuten könnte.",
        summary: "Bergt das kalte Drachenei am Brutfelsen und haltet die Brut fern, bis es sicher ist.",
        progress: "Es ist das graue Ei. Nicht das rote, nicht das schwarze. Das graue.",
        complete: "Es ist … warm geworden in Euren Händen. Nicht heiß – warm. Vielleicht ist das ein Anfang. Vaska wird mir das nie verzeihen. Aber in hundert Jahren wird vielleicht jemand anderes mir danken.",
        objs: &[
            Obj::Use { x: 62.0, z: -1000.0, verb: "Ei bergen", label: "Kaltes Drachenei geborgen", look: SpotLook::ColdEgg },
            Obj::Defend { x: 62.0, z: -1000.0, radius: 12.0, foes: &[DragonWhelp], waves: 2, label: "Die Brut ferngehalten", guard: Guarded::BroodRock },
        ],
        area: area(65.0, -995.0, 20.0),
        ..q(Q::LastEgg, "Das kalte Ei", 39, Dragon, Npc::Sirion, Npc::Sirion)
    },
    QuestDef {
        prereq: &[Q::DragonScales], gold: 680, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]), excludes: &[Q::LastEgg],
        text: "Sirion will ein Ei retten. Sirion hat nie gesehen, wie eine Drachenbrut ein Dorf frisst. Ich schon. Jedes Ei auf dem Brutfelsen ist ein Drache mehr für den Kult und ein Dorf weniger für uns.\n\nZerschlagt die drei Gelege und die Brut, die sie bewacht – fünf Junge. Ohne Brut kein Heer. Ohne Heer keine Schwinge, die über die Länder fliegt.",
        summary: "Zerschlagt die drei Gelege am Brutfelsen und erschlagt 5 Drachenbruten.",
        progress: "Kein Mitleid. Sie haben auch keins.",
        complete: "Erledigt. Ich weiß, was Sirion jetzt von mir denkt. Er hat das Recht dazu. Aber er wohnt hinter meinen Mauern, und die stehen noch – weil ich nie Mitleid mit Drachen hatte.",
        objs: &[
            Obj::Use { x: 52.0, z: -985.0, verb: "Gelege zerschlagen", label: "Erstes Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Use { x: 80.0, z: -1002.0, verb: "Gelege zerschlagen", label: "Zweites Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Use { x: 85.0, z: -980.0, verb: "Gelege zerschlagen", label: "Drittes Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Kill { enemies: &[DragonWhelp], count: 5, label: "Drachenbruten erschlagen" },
        ],
        area: area(70.0, -990.0, 25.0),
        ..q(Q::BurnTheBrood, "Keine Brut für die Schwinge", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::DragonScales], story: true, gold: 700, xp_mult: 0.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Sirion sagt, ihre Schuppen sind aus demselben Feuer wie Eure Funken. Dann schneidet nur eine Klinge hindurch, die in diesem Feuer gehärtet wurde: im Aschenschlot, wo der Kamm selbst glüht. So haben es die alten Drachentöter gemacht, sagen die Lieder.\n\nBringt mir vier Brocken Mondsilber aus dem Felsen nördlich der Feste. Ich schmiede die Klinge. Aber härten müsst Ihr sie selbst – im Schlot, mit Eurer Hand. Mir verbrennt er die Finger.",
        summary: "Baut 4 Brocken Mondsilber nördlich der Feste ab und härtet die Drachentöterklinge im Aschenschlot.",
        progress: "Kein Erz, keine Klinge. Keine Klinge, kein toter Drache.",
        complete: "Seht Ihr den Schimmer auf der Schneide? Rot wie ihre Schuppen. Diese Klinge wird sie spüren. Nehmt sie – oder etwas, das Euch besser in der Hand liegt. Die Rune ist dieselbe.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonsilverVein, count: 4, label: "Mondsilber abgebaut" },
            Obj::Use { x: 430.0, z: -905.0, verb: "Klinge härten", label: "Klinge im Aschenschlot gehärtet", look: SpotLook::AshVent },
        ],
        area: area(345.0, -910.0, 60.0),
        ..q(Q::SlayerBlade, "Die Klinge der Drachentöter", 39, Dragon, Npc::Darvo, Npc::Darvo)
    },
    QuestDef {
        prereq: &[Q::CultCamp], story: true, gold: 720, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Legs, Slot::Feet]),
        text: "Die Befehle tragen alle dieselbe Unterschrift: Kaldrak, Stimme der Schwinge. Er führt die Roten im Feld, und er spricht mit ihr, sagt man. Gepredigt wird oben in der Kultfeste am Hang, wo Erzpriester Ashkar sitzt – aber nachts steht Kaldrak am Opferstein bei ihrem zweiten Lager, westlich ihres Horts, und ruft sie bei ihrem Namen.\n\nNehmt ihr die Stimme. Ohne Kaldrak wissen die Roten nicht, was sie tun sollen – und Glutschwinge weiß nicht, wann Ihr kommt.",
        summary: "Bringt Kaldrak, die Stimme der Schwinge, am Opferstein zum Schweigen.",
        progress: "Er ruft Drachenfeuer. Steht nicht dort, wo es hinfällt.",
        complete: "Kaldrak ist tot? Dann schreit der Kult jetzt ohne Stimme. Aber Glutschwinge … sie hat es gespürt. Seht Ihr den Rauch über dem Hort? Sie ist wach. Und sie kommt.",
        objs: &[Obj::Hunt { en: DragonCultist, name: "Kaldrak, Stimme der Schwinge", x: 165.0, z: -985.0, label: "Kaldrak zum Schweigen gebracht" }],
        area: area(170.0, -975.0, 22.0),
        ..q(Q::VoiceOfTheWing, "Die Stimme der Schwinge", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::VoiceOfTheWing, Q::SlayerBlade], story: true, gold: 760, xp_mult: 0.8, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Hands]),
        text: "Sie schickt ihre Brut und ihre Roten gegen die Feste – alles, was sie hat, bevor sie selbst kommt. Die Wachfeuer brennen, Glutgeweckter. Wir sehen sie kommen, von Norden, vom Hort herab.\n\nHaltet den Vorposten am Nordhang. Vier Wellen, vielleicht mehr. Fällt er, stehen sie an unseren Mauern. Hält er, steht nur noch eine zwischen uns und dem Morgen.",
        summary: "Haltet den Vorposten am Nordhang von Wurmhort gegen 4 Wellen aus Brut und Kultisten.",
        progress: "Hört Ihr die Schwingen? Das sind die Jungen. Die Alte ist lauter.",
        complete: "Der Vorposten steht, und vor ihm liegt ihr halbes Heer. Jetzt ist sie allein, Glutgeweckter. Allein und hungrig. Und Ihr tragt, wonach sie hungert.",
        objs: &[Obj::Defend { x: 320.0, z: -885.0, radius: 16.0, foes: &[DragonWhelp, DragonCultist], waves: 4, label: "Vorposten gehalten", guard: Guarded::Outpost }],
        area: area(320.0, -885.0, 22.0),
        ..q(Q::NightOfWings, "Die Nacht der Schwingen", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::NightOfWings], story: true, gold: 3000, xp_mult: 1.8, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Glutschwinge. Sie war alt, als die Weltenglut noch jung war, und sie hat jeden Drachentöter überlebt, der zu ihr hinaufstieg – meinen Vater auch. Jetzt will sie die letzten Funken: die in Euch. Bekommt sie sie, wird sie eine zweite Sonne über Ascharon, und keine Krone und kein Turm hält sie dann noch auf.\n\nSie wartet in ihrem Hort auf dem Gipfel nördlich der Feste. Sie speit Feuer, sie ruft ihre Brut, und wenn sie die Schwingen hebt, brennt der Boden. Nehmt Darvos Klinge. Nehmt Euren Mut. Und kommt zurück.",
        summary: "Erschlagt Glutschwinge, die Herrin des Kamms, in ihrem Hort.",
        progress: "Der Gipfel raucht. Sie wartet auf Euch.",
        complete: "Sie ist gefallen. Glutschwinge ist gefallen! Und seht – die Funken. Sie steigen aus Euch auf, alle drei, und aus ihr hundert mehr, und ziehen nach Süden, zum Schwelsee, heim zur Weltenglut. Ganz Ascharon wird heute Nacht heller schlafen. Ihr habt die verstreuten Funken heimgebracht, Glutgeweckter. Das hat vor Euch noch keiner vollbracht.",
        objs: &[Obj::Kill { enemies: &[Glutschwinge], count: 1, label: "Glutschwinge erschlagen" }],
        area: area(320.0, -980.0, 20.0),
        ..q(Q::Glutschwinge, "Glutschwinge", 40, Dragon, Npc::Vaska, Npc::Vaska)
    },
    // ==================================================================== Die Splitterlande: der Weg dorthin
    QuestDef {
        prereq: &[Q::Glutschwinge], story: true, gold: 400, xp_mult: 0.3, min_level: 40,
        text: "Glutschwinge ist tot, und der Kamm atmet auf. Aber seht nach Osten, über das Meer: Seit sie fiel, steht dort ein Riss im Himmel. Nachts leuchtet er violett, und am Morgen fehlen Sterne, die am Abend noch da waren.\n\nDie Fischer erzählen, das Land jenseits der östlichen Landbrücke sei nicht mehr dasselbe – es hänge halb abgerissen über dem Wasser, als hätte jemand von unten daran gezogen. Dort drüben liegt Wolkenhorst. Windmeisterin Solveig hat zwei Boten um Hilfe geschickt. Einer kam an.\n\nReitet die Straße nach Osten, über die Landbrücke. Wenn irgendwer weiß, was da gerade zerbricht, dann die Leute, die darauf stehen.",
        summary: "Reist über die östliche Landbrücke nach Wolkenhorst im Himmelsriss und sprecht mit Windmeisterin Solveig.",
        progress: "",
        complete: "Aus Wurmhort kommt Ihr? Dann habt Ihr Glutschwinge fallen sehen … und den Himmel brechen. Hier oben nennen wir das Land, auf dem wir stehen, die Splitterlande: Stücke der Welt, losgerissen von etwas, das von unten zieht. Fünf Länder, fünf Städte, und keine weiß, wie lange sie noch hält. Willkommen in Wolkenhorst. Haltet Euch fest.",
        objs: &[Obj::Talk { npc: Npc::Solveig, label: "Mit Windmeisterin Solveig gesprochen" }],
        area: area(778.0, -716.0, 12.0),
        ..q(Q::RiftInTheSky, "Ein Riss im Himmel", 40, Dragon, Npc::Vaska, Npc::Solveig)
    },
    // ==================================================================== Himmelsbruch (40–42)
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, story: true, gold: 700, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Die Sturmkrähen kommen mit jedem Unwetter, und hier oben gibt es nur Unwetter. Sie hacken die Taue der Windharfen durch – der großen Seile, mit denen wir die Terrassen am Fels festbinden. Ohne Taue treibt Wolkenhorst ab. Ich meine das nicht im übertragenen Sinn.\n\nIhre Schwärme sitzen westlich des Tores, vor der Landbrücke. Holt acht von ihnen vom Himmel. Dann sehen wir weiter.",
        summary: "Erlegt 8 Sturmkrähen westlich von Wolkenhorst.",
        progress: "Hört Ihr das Krächzen? Jedes davon ist ein Tau weniger.",
        complete: "Die Harfen klingen wieder, alle sieben Saiten. Ihr habt gute Hände für jemanden, der vom Festland kommt. Ansgar sagt, die Krähen seien nicht das Problem, nur das Zeichen dafür. Hört ihn an, wenn Ihr Geduld habt – er braucht viel davon.",
        objs: &[Obj::Kill { enemies: &[StormCrow], count: 8, label: "Sturmkrähen erlegt" }],
        area: area(640.0, -760.0, 30.0),
        ..q(Q::CrowsOverWindhorst, "Krähen über Wolkenhorst", 40, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, story: true, gold: 700, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Die Wolken schreiben, wenn man lesen kann. Und was sie schreiben, lassen sie fallen: Sturmfedern, auf den Terrassen südöstlich der Stadt. Jede Feder trägt den Wind, der sie getragen hat – wer sie gegen das Licht hält, sieht, woher er kam.\n\nBringt mir sechs. Die Himmelsrochen jagen dort unten und halten Euch für einen Fisch. Seid kein Fisch.",
        summary: "Sammelt 6 Sturmfedern auf den Terrassen südöstlich von Wolkenhorst.",
        progress: "Federn, nicht Rochenschuppen. Obwohl ich die auch nehme.",
        complete: "Seht Ihr den violetten Schimmer im Kiel? Das ist kein Sturm, der da weht. Das ist Atem. Etwas jenseits des Himmels atmet ein – lang, langsam, seit Wochen. Und was es einatmet, ist unser Land.",
        objs: &[Obj::Gather { node: NodeKind::StormFeather, count: 6, label: "Sturmfedern gesammelt" }],
        area: area(900.0, -660.0, 35.0),
        ..q(Q::StormFeathers, "Was die Federn erzählen", 40, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 750, xp_mult: 0.35, reward: Reward::Choice(&[Slot::MainHand, Slot::Shoulders, Slot::Chest]),
        text: "Sturmstahl wird im Gewitter geschmiedet, und im Gewitter will man den Griff nicht in der Hand halten, wenn der Blitz einschlägt. Darum wickle ich die Griffe mit Wolkenlöwenmähne – die leitet nichts. Weder Blitz noch Mitleid.\n\nNordöstlich der Stadt, am Rand des Risses, jagen die Wolkenlöwen. Erlegt sechs und bringt mir fünf Mähnen. Aber nicht zerzausen.",
        summary: "Erlegt 6 Wolkenlöwen nordöstlich von Wolkenhorst und bringt Ragnar 5 Wolkenlöwenmähnen.",
        progress: "Eine Mähne, die nass ist, taugt nichts. Fangt sie, bevor es regnet. Also … sofort.",
        complete: "Fein wie Seide und zäh wie Draht. Daraus wird etwas. Sucht Euch aus, was Euch gefällt – der Blitz trifft heute andere.",
        objs: &[
            Obj::Kill { enemies: &[CloudLion], count: 6, label: "Wolkenlöwen erlegt" },
            Obj::Collect { key: "q_lionmane", name: "Wolkenlöwenmähne", glyph: Glyph::Paw, count: 5, from: &[CloudLion], chance: 0.6 },
        ],
        area: area(880.0, -790.0, 30.0),
        ..q(Q::LionManes, "Mähnen für den Sturmstahl", 40, Sky, Npc::Ragnar, Npc::Ragnar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 600, xp_mult: 0.25, reward: Reward::Potions(8),
        text: "Wisst Ihr, was gegen Höhenkrankheit hilft? Sternblütentee. Wisst Ihr, was gegen Sturmangst hilft? Sternblütentee mit Schnaps. Meine Gäste brauchen beides, und mir gehen die Blüten aus.\n\nDie Sternblüten wachsen auf der Federsteppe nordwestlich der Stadt. Sechs Stück, bitte. Und passt auf die Wolkenlöwen auf, die dort im Gras dösen – sie dösen nie lange.",
        summary: "Sammelt 6 Sternblüten auf der Federsteppe nordwestlich von Wolkenhorst.",
        progress: "Weiße Blüten mit einem Stern in der Mitte. Wenn sie leuchten, sind sie reif.",
        complete: "Die duften ja nach Mitternacht! Der erste Topf geht auf Euch. Und die hier nehmt mit – auf dem Weg nach oben fällt man öfter, als man denkt.",
        objs: &[Obj::Gather { node: NodeKind::Starbloom, count: 6, label: "Sternblüten gesammelt" }],
        area: area(700.0, -880.0, 35.0),
        ..q(Q::StarbloomTea, "Tee gegen Sturmangst", 40, Sky, Npc::Fenja, Npc::Fenja)
    },
    QuestDef {
        prereq: &[Q::CrowsOverWindhorst, Q::StormFeathers], min_level: 40, story: true, gold: 850, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Ansgars Federn und meine Krähen erzählen dasselbe: Der Sturm kommt nicht von allein. Er wird gerufen.\n\nSüdlich der Stadt, an den Hängen unter den Klippen, stehen Leute in blauen Kutten und singen in den Wind – die Windrufer. Früher waren sie unsere Wetterpriester. Sie haben die Stürme gebeten, an Wolkenhorst vorbeizuziehen. Jetzt bitten sie sie, zu bleiben.\n\nErschlagt sechs von ihnen und bringt mir ihre Rufsteine. Ich will wissen, für wen sie singen.",
        summary: "Erschlagt 6 Windrufer südlich von Wolkenhorst und erbeutet 3 Rufsteine.",
        progress: "Wenn sie die Arme heben, kommt der Blitz. Lasst sie die Arme nicht heben.",
        complete: "Die Steine summen noch. Hört Ihr? ‚Öffnet den Himmel, und der Fürst jenseits der Sterne trinkt.‘ Ein Fürst. Jenseits der Sterne. Unsere eigenen Priester singen für etwas, das unser Land austrinkt. Ansgar wird bleich werden, wenn ich ihm das sage.",
        objs: &[
            Obj::Kill { enemies: &[WindCaller], count: 6, label: "Windrufer erschlagen" },
            Obj::Collect { key: "q_callstone", name: "Rufstein", glyph: Glyph::Rune, count: 3, from: &[WindCaller], chance: 0.5 },
        ],
        area: area(805.0, -555.0, 28.0),
        ..q(Q::WindCallers, "Die Windrufer", 41, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::StormFeathers], min_level: 40, story: true, gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Die Erbauer von Wolkenhorst haben Ankerrunen in die Schwebenden Klippen südöstlich der Stadt geschlagen – Steine, die das Land an der Welt festhalten, wie Nägel ein Brett. Drei davon sind erloschen. Seitdem treibt der Fels nach Osten. Eine Handbreit am Tag. Ich habe nachgemessen.\n\nEntzündet die drei Runen wieder. Die Klippenflugechsen nisten dazwischen und lieben keinen Besuch – aber sie lieben noch weniger, ins Nichts zu treiben. Das macht sie zu unseren Verbündeten. Sie wissen es nur nicht.",
        summary: "Entzündet die 3 erloschenen Ankerrunen an den Schwebenden Klippen und erschlagt 6 Klippenflugechsen.",
        progress: "Die Runen sind die Steine mit den Rillen. Nicht die Echsen mit den Zähnen.",
        complete: "Drei Lichter auf den Klippen … und der Boden hat aufgehört zu zittern. Für den Augenblick. Die Runen halten das Land, aber gegen den Zug von unten kommen sie auf Dauer nicht an. Irgendwo muss es einen Anker geben, der stärker ist als alle Runen. Oder gegeben haben.",
        objs: &[
            Obj::Use { x: 935.0, z: -650.0, verb: "Ankerrune entzünden", label: "Erste Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Use { x: 960.0, z: -610.0, verb: "Ankerrune entzünden", label: "Zweite Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Use { x: 900.0, z: -585.0, verb: "Ankerrune entzünden", label: "Dritte Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Kill { enemies: &[CliffFlyer], count: 6, label: "Klippenflugechsen erschlagen" },
        ],
        area: area(930.0, -615.0, 40.0),
        ..q(Q::AnchorStones, "Die Ankerrunen", 41, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Shoulders]),
        text: "Meine Wagen fahren unten durch die Schlucht, über die Landbrücke, zurück zum Festland. Fuhren, sollte ich sagen. Seit einer Woche stürzen sich die Klippenflugechsen und die Krähen auf jeden Wagen, der sich bewegt.\n\nMein letzter Zug wartet westlich der Stadt, abseits der Straße vor der Landbrücke, und traut sich nicht weiter. Die Jungs spannen gerade neu an. Haltet ihnen die Biester vom Leib, bis sie losfahren können.",
        summary: "Haltet Tjarks Wagenzug westlich von Wolkenhorst gegen 3 Wellen aus Flugechsen und Krähen.",
        progress: "Wer oben fliegt, sieht jeden Wagen. Wer unten fährt, sieht nur Schatten.",
        complete: "Sie sind durch! Alle drei Wagen, und keiner hat ein Rad verloren. Ihr seid eine bessere Eskorte als jede Plane, die ich je gekauft habe. Hier, der Lohn für die Fahrt – Ihr habt ihn Euch verdient.",
        objs: &[Obj::Defend { x: 700.0, z: -790.0, radius: 14.0, foes: &[CliffFlyer, StormCrow], waves: 3, label: "Tjarks Wagenzug gehalten", guard: Guarded::CaravanCamp }],
        area: area(700.0, -790.0, 25.0),
        ..q(Q::CoachUnderWings, "Wagen unter Schwingen", 41, Sky, Npc::Tjark, Npc::Tjark)
    },
    QuestDef {
        prereq: &[Q::AnchorStones], gold: 900, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Zwischen den Ankerklippen im Osten nisten Nachtschwingen. Eulen, so groß wie ein Pferd, mit Augen, in denen Sterne schwimmen. Sie sind erst gekommen, als der Riss aufging, und sie jagen nicht, um zu fressen. Sie jagen, damit nichts mehr auf den Klippen lebt.\n\nZwei von ihnen haben die Nester. Geht nicht allein. Ich sage das selten. Ich meine es heute.",
        summary: "Erlegt 2 Nachtschwingen zwischen den Klippen östlich von Wolkenhorst.",
        progress: "Wenn es plötzlich still wird, schaut nach oben.",
        complete: "Ihre Federn sind schwarz bis in den Kiel, und sie riechen nach nichts. Gar nichts. Ich schmiede daraus nur, was ich muss – den Rest verbrenne ich. Nehmt, was Euch gefällt.",
        objs: &[Obj::Kill { enemies: &[NightWing], count: 2, label: "Nachtschwingen erlegt" }],
        area: area(960.0, -715.0, 20.0),
        ..q(Q::NightWings, "Nachtschwingen", 42, Sky, Npc::Ragnar, Npc::Ragnar)
    },
    QuestDef {
        prereq: &[Q::AnchorStones], gold: 1300, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Ganz im Osten, wo die Klippen über das Nichts ragen, kreist die Sturmmutter. Aeris. Die Alten sagen, sie habe jede Flugechse im Himmelsriss ausgebrütet, und jede Böe, die ein Dach abdeckt, sei ein Flügelschlag von ihr.\n\nSeit der Riss offen ist, ist sie größer geworden. Und wütender. Ich will nicht, dass meine Klippenrunen das nächste sind, was sie vom Fels fegt. Holt sie herunter.",
        summary: "Erlegt Aeris, die Sturmmutter, über den östlichen Klippen.",
        progress: "Sie schlägt mit den Flügeln, und der Boden geht weg. Steht fest.",
        complete: "Aeris ist tot? Dann wird der Wind über den Klippen heute Nacht leiser sein. Ein wenig. Die Leute auf den Terrassen werden Lieder über Euch singen – schlechte, aber laute.",
        objs: &[Obj::Kill { enemies: &[Aeris], count: 1, label: "Aeris erlegt" }],
        area: area(1012.0, -692.0, 18.0),
        ..q(Q::Aeris, "Die Sturmmutter", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::AnchorStones, Q::WindCallers], min_level: 40, story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Head, Slot::OffHand]),
        text: "Der Riss nordöstlich der Stadt ist nicht nur eine Schlucht. Er ist eine Wunde. Am Rand liegen Splitter, die glimmen wie Kohle – aber sie sind kalt. Ich habe einen gesehen, wie er nach oben fiel.\n\nBergt drei davon, am Nordrand des Risses. Aber fasst sie nicht mit bloßer Hand an, sonst fallt Ihr mit. Nach oben.",
        summary: "Bergt 3 glimmende Splitter am Rand des Risses nordöstlich von Wolkenhorst.",
        progress: "Wenn ein Splitter zuckt, lasst ihn liegen. Wenn er ruhig ist, auch. Nein – nehmt ihn. Vorsichtig.",
        complete: "Seht, wie sie zittern: Sie wollen nach Osten, über das Meer, zu den Inseln der Sternenöde. Alles, was in den Riss fällt, steigt dorthin auf. Dort sitzt, was uns aussaugt. Und die Windrufer kennen den Weg – ihr Hohepriester predigt im Wolkentempel jenseits des Risses. Solveig muss das hören.",
        objs: &[
            Obj::Use { x: 840.0, z: -865.0, verb: "Splitter bergen", label: "Erster Splitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 900.0, z: -830.0, verb: "Splitter bergen", label: "Zweiter Splitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 960.0, z: -800.0, verb: "Splitter bergen", label: "Dritter Splitter geborgen", look: SpotLook::FallenSpark },
        ],
        area: area(900.0, -830.0, 45.0),
        ..q(Q::EdgeOfTheRift, "Am Rand des Risses", 41, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::EdgeOfTheRift], story: true, gold: 1000, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Ansgar sagt, die Windrufer kennen den Weg zu dem, was uns aussaugt. Dann soll ihr Hohepriester ihn uns zeigen.\n\nSturmprediger Halvard predigt im Wolkentempel, im Norden jenseits des Risses. Er war mein Lehrer, als ich klein war. Er hat mir beigebracht, den Wind zu lesen. Jetzt liest er ihn für jemand anderen.\n\nFolgt der Straße über den Riss nach Norden. Schlagt Euch durch seine Gemeinde und stellt ihn. Wenn er reden will, hört zu. Wenn nicht – ich weine später.",
        summary: "Dringt zum Wolkentempel im Norden vor, erschlagt 6 seiner Wächter und stellt Sturmprediger Halvard.",
        progress: "Er hat mir das Fliegen nie beigebracht. Er sagte, ich solle lieber lernen zu fallen.",
        complete: "Er wollte nicht reden. Natürlich nicht. Aber er trug das hier: einen Splitter aus schwarzem Glas, kalt wie eine Winternacht, und hineingeritzt ein Thron. Und darunter ein Name: Tempestor. Der Wolkenfürst, der unter dem Tempel kreist, ist kein Sturm, der von selbst kam. Sie haben ihn gerufen – und er hält den Riss offen.",
        objs: &[
            Obj::Kill { enemies: &[WindCaller, StormSpirit], count: 6, label: "Wächter des Tempels erschlagen" },
            Obj::Hunt { en: WindCaller, name: "Sturmprediger Halvard", x: 935.0, z: -955.0, label: "Sturmprediger Halvard gestellt" },
        ],
        area: area(900.0, -975.0, 45.0),
        ..q(Q::CloudTemple, "Der Wolkentempel", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::CloudTemple], story: true, gold: 4000, xp_mult: 1.2, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Tempestor. Ein Sturm, der denkt, und der Riss ist sein Auge. Solange er kreist, reißt der Himmel weiter auf, und Wolkenhorst treibt ab – Ansgar hat nachgemessen: zwei Handbreit am Tag, seit Ihr Halvard gestellt habt. Er ist wütend.\n\nEr wartet unterhalb des Wolkentempels, wo der Fels über dem Nichts endet. Er schleudert Blitze, er reißt Euch mit dem Wind von den Füßen, und er ist größer als jedes Haus in Wolkenhorst. Nehmt Gefährten mit, wenn Ihr welche habt. Und kommt zurück. Wir haben nicht viele, die zurückkommen.",
        summary: "Bezwingt Tempestor, den Wolkenfürsten, unterhalb des Wolkentempels.",
        progress: "Der Himmel ist schwarz im Norden. Er weiß, dass Ihr kommt.",
        complete: "Der Himmel … ist still. Zum ersten Mal, seit ich denken kann, still. Und seht, was Ansgar aus dem Auge des Sturms gezogen hat: einen Splitter, schwer und kalt, groß wie eine Hand. Kein Glas. Fels. Ein Stück des Ankers, der dieses Land einst an der Welt hielt. Etwas hat ihn herausgebrochen und Tempestor gegeben, damit er ihn bewacht. Wir sollten wissen, wer.",
        objs: &[Obj::Kill { enemies: &[Tempestor], count: 1, label: "Tempestor bezwungen" }],
        area: area(842.0, -1012.0, 22.0),
        ..q(Q::Tempestor, "Tempestor, der Wolkenfürst", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::Tempestor], story: true, gold: 400, xp_mult: 0.2,
        text: "Ansgar sagt, der Ankersplitter ruft nach seinen Geschwistern. Er zittert, wenn man ihn nach Süden hält. Einer liegt dort, jenseits der Sengwüste: im Urglutkessel, wo Jagdmeister Okoro Kesselwacht hält.\n\nOkoro hat uns vor Wochen geschrieben, über Eier, die von innen violett leuchten. Wir hielten ihn für betrunken. Jetzt nicht mehr.\n\nDer Weg ist weit: zurück über die Landbrücke, quer durch die alten Länder bis nach Sengmark, dann nach Osten über die südliche Landbrücke. Tjark fährt Euch, so weit seine Wagen kommen. Und nehmt die Splitter mit. Sie gehören zusammen.",
        summary: "Reist in den Urglutkessel und sprecht mit Jagdmeister Okoro in Kesselwacht.",
        progress: "",
        complete: "Wolkenhorst schickt Euch? Mit einem Stück vom Himmel in der Tasche? Dann glaubt man mir endlich. Die Eier leuchten, und der Berg grollt, und meine Jäger kommen mit Geschichten zurück, die ich ihnen früher nicht geglaubt hätte. Willkommen in Kesselwacht, Jäger. Hier ist jeder Beute – passt auf, dass Ihr es nicht seid.",
        objs: &[Obj::Talk { npc: Npc::Okoro, label: "Mit Jagdmeister Okoro gesprochen" }],
        area: area(778.0, 712.0, 12.0),
        ..q(Q::ToFarnwacht, "Der zweite Splitter", 42, Sky, Npc::Solveig, Npc::Okoro)
    },
    // ==================================================================== Urzeitkessel (42–44)
    QuestDef {
        prereq: &[Q::ToFarnwacht], story: true, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Schnappechsen. Klein, schnell, und nie allein – wo eine ist, sind zwölf. Früher blieben sie unten im Farn und fraßen Käfer. Seit der Kessel bebt, kommen sie bis an die Palisade, nordwestlich der Stadt, und beißen in alles, was nach Fleisch riecht. Meine Jäger riechen nach Fleisch.\n\nErlegt zehn von ihnen. Das ist kein Heldenstück, ich weiß. Aber hier im Kessel fängt jeder Held mit den Kleinen an. Die Großen merken sich, wer das war.",
        summary: "Erlegt 10 Schnappechsen nordwestlich von Kesselwacht.",
        progress: "Schaut nach unten. Immer nach unten.",
        complete: "Zehn? Und alle Finger noch dran? Gut. Ihr lernt schnell, Jäger. Und Ihr seht jetzt, was ich sehe: Sie fliehen nicht vor uns. Sie fliehen vor etwas hinter ihnen. Vor dem Berg.",
        objs: &[Obj::Kill { enemies: &[Snapper], count: 10, label: "Schnappechsen erlegt" }],
        area: area(700.0, 600.0, 35.0),
        ..q(Q::SnappersAtTheGate, "Schnappechsen vor dem Tor", 42, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Knochen, Horn und Obsidian – daraus mache ich Rüstungen, die kein Eisen nachmacht. Und das beste Horn trägt der Dreihornbulle auf der Weide nördlich der Stadt: Platten am Nacken, so hart, dass ein Speer daran abprallt.\n\nIch brauche fünf davon. Dafür müsst Ihr sie den Bullen abnehmen, und die Bullen geben nichts her. Sechs sollten reichen. Zielt auf die Flanke, nicht auf die Hörner.",
        summary: "Erlegt 6 Dreihornbullen nördlich von Kesselwacht und bringt Hilde 5 Dreihornplatten.",
        progress: "Wenn er den Kopf senkt, springt. Zur Seite. Nicht über ihn.",
        complete: "Schöne Platten – und kaum Kratzer. Ihr habt ein Auge für Flanken. Daraus wird ein Harnisch, der einen Rex aushält. Fast. Hier, sucht Euch etwas aus, das schon fertig ist.",
        objs: &[
            Obj::Kill { enemies: &[Hornbull], count: 6, label: "Dreihornbullen erlegt" },
            Obj::Collect { key: "q_hornplate", name: "Dreihornplatte", glyph: Glyph::Horn, count: 5, from: &[Hornbull], chance: 0.6 },
        ],
        area: area(800.0, 580.0, 32.0),
        ..q(Q::HornbullHides, "Horn für Hilde", 42, Primal, Npc::Hilde, Npc::Hilde)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 700, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Hornbullenbraten ist gut. Trompetenechsenkeule ist besser – zart, saftig, und sie singt beim Braten. Wirklich. Fragt nicht.\n\nDie Trompetenechsen grasen nordöstlich der Stadt. Bringt mir sechs Keulen. Und für das Feuer vier Scheite Eisenfarn aus dem Hain gleich daneben – gewöhnliches Holz verbrennt hier zu schnell, die Luft ist zu heiß.",
        summary: "Bringt Bruno 6 Trompetenechsenkeulen und schlagt 4 Scheite Eisenfarn nordöstlich von Kesselwacht.",
        progress: "Ohne Eisenfarn kein Feuer. Ohne Feuer kein Braten. Ohne Braten keine gute Laune in Kesselwacht.",
        complete: "Hört Ihr das? Sie summt schon auf dem Spieß. Heute Abend isst ganz Kesselwacht auf Eure Rechnung – also auf meine. Nehmt das hier für unterwegs.",
        objs: &[
            Obj::Collect { key: "q_trumpham", name: "Trompetenechsenkeule", glyph: Glyph::Food, count: 6, from: &[Trumpeter], chance: 0.6 },
            Obj::Gather { node: NodeKind::IronfernLog, count: 4, label: "Eisenfarn geschlagen" },
        ],
        area: area(885.0, 615.0, 35.0),
        ..q(Q::RoastForBruno, "Ein Braten, der singt", 42, Primal, Npc::Bruno, Npc::Bruno)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], story: true, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Diese Tiere dürfte es nicht mehr geben. Der Vulkan hat sie bewahrt, wie Fliegen im Bernstein – und jetzt bewahrt er etwas anderes. Am Nistplatz der Echsenkönige, nordöstlich der Stadt, liegen Eier im warmen Sand. Manche davon leuchten von innen. Violett.\n\nBringt mir sechs. Vorsichtig – nicht wegen der Eier, die sind zäh. Wegen der Mütter.",
        summary: "Sammelt 6 Echseneier am Nistplatz nordöstlich von Kesselwacht.",
        progress: "Die warmen nehmen, nicht die heißen. Die heißen schlüpfen gleich.",
        complete: "Hört Ihr das? Sie summen. Wie Ansgars Federn, sagt Ihr? Dann ist es dasselbe Lied. Die Jungen darin wachsen zu schnell – und sie wachsen nicht zu Echsen heran, sondern zu etwas, das Hunger auf Licht hat. Jemand hat diese Gelege berührt. Und jemand will, dass sie schlüpfen.",
        objs: &[Obj::Gather { node: NodeKind::DinoEgg, count: 6, label: "Echseneier gesammelt" }],
        area: area(960.0, 640.0, 30.0),
        ..q(Q::VioletEggs, "Eier, die summen", 42, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::SnappersAtTheGate], story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Die Echsenjäger trommeln. Jede Nacht, im Südwesten, am Rand des Riesenfarnwalds bei der Straße. Und wenn sie trommeln, kommen die Bestien aus dem Farn – sie treiben sie gegen uns wie Vieh.\n\nSie waren einmal Jäger wie wir. Jetzt tragen sie Ketten aus schwarzem Glas und reden mit dem Berg. Zerschlagt ihre zwei Kriegstrommeln und schickt sieben von ihnen schlafen. Lang.",
        summary: "Zerschlagt die 2 Kriegstrommeln der Echsenjäger südwestlich von Kesselwacht und erschlagt 7 Echsenjäger.",
        progress: "Folgt dem Dröhnen. Dann hört es auf.",
        complete: "Still. Hört Ihr? Keine Trommeln. Einer der Jäger trug das hier: eine Kette mit einem violetten Splitter. Sie trommeln nicht für sich. Sie trommeln für die Glutschamanen am Krater, und die singen für den Berg.",
        objs: &[
            Obj::Use { x: 680.0, z: 805.0, verb: "Trommel zerschlagen", label: "Erste Kriegstrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Use { x: 650.0, z: 840.0, verb: "Trommel zerschlagen", label: "Zweite Kriegstrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Kill { enemies: &[LizardHunter], count: 7, label: "Echsenjäger erschlagen" },
        ],
        area: area(665.0, 822.0, 28.0),
        ..q(Q::WarDrums, "Die Trommeln im Farn", 43, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::WarDrums, Q::VioletEggs], story: true, gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Die Glutschamanen hocken südöstlich der Stadt, am Fuß des Kraters, und rufen den Berg an. Früher baten sie ihn um Wärme für den Winter. Heute bitten sie ihn, aufzubrechen.\n\nLenya sagt, ein Vulkan, der aufbricht, reißt ein Loch in die Welt, durch das die Leere hereinsieht. Ich sage: Ein Schamane, der schweigt, bittet um nichts mehr. Erschlagt fünf und nehmt ihnen ihre Fetische ab.",
        summary: "Erschlagt 5 Glutschamanen am Fuß des Kraters und erbeutet 3 Leerenfetische.",
        progress: "Sie heilen einander. Fangt bei dem an, der am lautesten singt.",
        complete: "Diese Fetische sind aus demselben schwarzen Glas wie der Splitter aus Wolkenhorst. Und auf jedem dasselbe Zeichen: ein Thron. Sie füttern Rex Magmaris mit den Eiern vom Nistplatz, damit er auf dem Krater liegt und ihn aufwühlt. Der König des Kessels ist ihr Werkzeug – und er weiß es nicht einmal.",
        objs: &[
            Obj::Kill { enemies: &[EmberShaman], count: 5, label: "Glutschamanen erschlagen" },
            Obj::Collect { key: "q_voidfetish", name: "Leerenfetisch", glyph: Glyph::Totem, count: 3, from: &[EmberShaman], chance: 0.55 },
        ],
        area: area(860.0, 880.0, 25.0),
        ..q(Q::EmberShamans, "Die Glutschamanen", 43, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Hands]),
        text: "Ich sagte doch, meine Ochsen haben keine Angst vor Echsen. Die Ochsen nicht. Aber der Wagen. Der steckt jetzt im Teer, südöstlich an der Straße zu den Teersümpfen, bis zu den Achsen.\n\nMeine Jungs graben ihn aus, aber die Teerkrokodile riechen das Salzfleisch auf der Ladefläche, und die Keulenschwänze kommen, weil die Krokodile kommen. Haltet ihnen die Viecher vom Leib, bis der Wagen frei ist.",
        summary: "Haltet Kaspars festgefahrenen Wagenzug an der Straße zu den Teersümpfen gegen 3 Wellen.",
        progress: "Teer vergisst nichts. Wer drin steht, bleibt drin.",
        complete: "Frei! Und alle Räder dran. Ihr kämpft wie jemand, der nie im Teer gesteckt hat – das ist ein Kompliment. Hier, für die Mühe. Und wenn Ihr je eine Kutsche braucht: Für Euch fahre ich auch durch den Teer.",
        objs: &[Obj::Defend { x: 880.0, z: 905.0, radius: 14.0, foes: &[TarCroc, Clubtail], waves: 3, label: "Kaspars Wagenzug gehalten", guard: Guarded::CaravanCamp }],
        area: area(880.0, 905.0, 25.0),
        ..q(Q::StuckInTar, "Festgefahren", 43, Primal, Npc::Kaspar, Npc::Kaspar)
    },
    QuestDef {
        prereq: &[Q::VioletEggs], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::OffHand]),
        text: "Plattenrücken und Keulenschwänze sind friedlich. Waren friedlich. Sie fressen Farn, sie schlafen in der Sonne, sie tun keinem etwas. Jetzt rammen sie die Bäume im Riesenfarnwald südwestlich der Stadt um und trampeln nieder, was sich bewegt.\n\nIch muss wissen, ob sie dieselbe Krankheit tragen wie die Eier. Dafür müssen sie stillhalten. Sehr still. Fünf von jeder Art.",
        summary: "Erlegt 5 Plattenrücken und 5 Keulenschwänze im Riesenfarnwald südwestlich von Kesselwacht.",
        progress: "Die Keule am Schwanz bricht Knochen. Die Platten am Rücken brechen Klingen. Wählt, was Ihr verlieren wollt.",
        complete: "In ihrem Blut ist dasselbe Summen. Leiser als in den Eiern, aber da. Es macht sie nicht stärker – es macht sie leer. Als hätte jemand ihnen das Licht hinter den Augen ausgeblasen. Das hier ist erst der Anfang.",
        objs: &[
            Obj::Kill { enemies: &[Plateback], count: 5, label: "Plattenrücken erlegt" },
            Obj::Kill { enemies: &[Clubtail], count: 5, label: "Keulenschwänze erlegt" },
        ],
        area: area(725.0, 915.0, 40.0),
        ..q(Q::ArmouredGiants, "Gepanzerte Riesen", 43, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::EmberShamans], story: true, gold: 950, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Die Schamanen sind fort, aber der Krater grollt weiter. Ich will wissen, wie heiß er ist – und wie schnell er heißer wird. Hier: zwei Glutmesser, aus Obsidian und Mondsilber. Taucht sie in zwei Schlote am Rand des Glutkraters östlich der Stadt.\n\nUnd wenn Ihr dort oben eine Schamanin seht, die immer noch singt: Das ist Zuri, ihre Hohe Ruferin. Sie wird Euch nicht vorbeilassen. Lasst Euch nicht aufhalten.",
        summary: "Taucht Lenyas Glutmesser in 2 Schlote am Glutkrater und stellt Zuri, die Hohe Glutruferin.",
        progress: "Die Messer müssen ganz hinein. Bis zum Griff. Ja, das wird warm.",
        complete: "Die Messer … sie sind nicht geschmolzen. Sie sind kalt geworden. Ein Vulkan, der Kälte ausatmet. Versteht Ihr? Im Herzen des Kessels liegt kein Feuer mehr, sondern ein Loch – und Rex Magmaris schläft darauf wie auf einem Gelege. Er wärmt es. Er hält es offen.",
        objs: &[
            Obj::Use { x: 870.0, z: 745.0, verb: "Glutmesser eintauchen", label: "Erster Schlot gemessen", look: SpotLook::AshVent },
            Obj::Use { x: 945.0, z: 790.0, verb: "Glutmesser eintauchen", label: "Zweiter Schlot gemessen", look: SpotLook::AshVent },
            Obj::Hunt { en: EmberShaman, name: "Zuri, die Hohe Glutruferin", x: 905.0, z: 760.0, label: "Zuri gestellt" },
        ],
        area: area(905.0, 765.0, 40.0),
        ..q(Q::CraterHeart, "Das Herz des Kraters", 43, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::VioletEggs], gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Am Nistplatz der Echsenkönige liegt ein Ei, das nicht summt. Grau, kalt, unberührt. Ich habe es gestern gefunden, am Südrand des Nistplatzes, und wieder hingelegt, weil die Echsenjäger kamen.\n\nWenn wir je wieder Echsenkönige im Kessel haben wollen, die nicht dem Thron gehören, dann aus diesem Ei. Holt es – und haltet die Jäger fern. Sie wollen es in den Krater werfen. Alles, was noch rein ist, wollen sie in den Krater werfen.",
        summary: "Bergt das kalte Ei am Nistplatz der Echsenkönige und haltet die Echsenjäger fern, bis es sicher ist.",
        progress: "Grau. Nicht violett, nicht rot. Grau.",
        complete: "Es ist warm geworden in Euren Händen. Nicht heiß – warm. Ich lege es in meine Bruttruhe, und wenn es schlüpft, soll das Erste, was es sieht, kein Thron sein. Danke, Jäger.",
        objs: &[
            Obj::Use { x: 940.0, z: 530.0, verb: "Ei bergen", label: "Kaltes Ei geborgen", look: SpotLook::ColdEgg },
            Obj::Defend { x: 940.0, z: 530.0, radius: 12.0, foes: &[LizardHunter, Snapper], waves: 2, label: "Die Echsenjäger ferngehalten", guard: Guarded::BroodRock },
        ],
        area: area(940.0, 530.0, 20.0),
        ..q(Q::NestOfKings, "Das letzte reine Gelege", 44, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::SnappersAtTheGate], gold: 1300, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Ganz im Süden, wo der Kessel an den Abgrund stößt, lebt der Alte Dreihorn. Ich habe ihn als Junge gejagt. Mein Vater hat ihn gejagt. Sein Vater auch. Er hat uns alle überlebt.\n\nJetzt ist er krank, sagen die Späher – das Summen ist in ihm, und er greift alles an, was sich nähert. So soll er nicht enden. Gebt ihm einen Tod, der seiner würdig ist.",
        summary: "Erlegt den Alten Dreihorn im Süden des Urglutkessels.",
        progress: "Er ist alt. Er ist nicht langsam.",
        complete: "Es ist vorbei? … Gut. Er hat genug gekämpft, für drei Leben. Ich hänge sein Horn über das Tor von Kesselwacht, damit jeder Jäger weiß, wem wir den Kessel verdanken. Und Euch, Jäger, gebührt der Anteil des Jägers.",
        objs: &[Obj::Kill { enemies: &[OldHorn], count: 1, label: "Der Alte Dreihorn erlegt" }],
        area: area(820.0, 1000.0, 18.0),
        ..q(Q::OldHorn, "Der Alte Dreihorn", 44, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::CraterHeart], story: true, gold: 4500, xp_mult: 1.2, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Rex Magmaris. Der König des Kessels. Seine Schuppen glühen wie Lava, die gerade erst hart geworden ist, und wenn er brüllt, bebt der Boden bis nach Kesselwacht. Die Schamanen haben ihn mit Eiern gemästet, bis er groß genug war, um auf dem Loch im Kessel zu liegen und es offenzuhalten.\n\nEr hat sich südöstlich des Kraters ein Lager gemacht, auf dem warmen Stein. Er ist schnell, er ist schwer, und er hört nicht auf, wenn er blutet. Ich jage seit dreißig Jahren. Diesen jage ich nicht allein. Ihr solltet es auch nicht.",
        summary: "Erlegt Rex Magmaris, den König des Kessels, südöstlich des Glutkraters.",
        progress: "Hört Ihr das? Das ist kein Gewitter.",
        complete: "Der König ist tot. Lange lebe der Kessel. … Und Lenya hat es gefunden, unter seinem Lager, im kalten Stein: den zweiten Splitter. Schwarz wie der aus Wolkenhorst – und er hat nach dem ersten gerufen, sobald Ihr ihn berührt habt. Ich habe es gehört. Wie zwei Glocken, die sich suchen.",
        objs: &[Obj::Kill { enemies: &[RexMagmaris], count: 1, label: "Rex Magmaris erlegt" }],
        area: area(960.0, 860.0, 22.0),
        ..q(Q::RexMagmaris, "Der König des Kessels", 44, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::RexMagmaris], story: true, gold: 450, xp_mult: 0.2,
        text: "Zwei Splitter. Lenya sagt, es müssen fünf sein – wie die Finger einer Hand, die etwas festhält. Oder loslässt. Der dritte liegt im Westen, hinter der Dampfwildnis: im Pilzschlund.\n\nPilzweise Morwen in Pilzheim hört die Wurzeln reden. Wenn jemand weiß, wo der Splitter steckt, dann sie. Reitet über die südliche Landbrücke zurück, an Sengmark und Dampfhain vorbei, und weiter nach Westen. Und, Jäger: Ich schulde Euch einen Braten. Kommt ihn Euch holen, wenn das hier vorbei ist.",
        summary: "Reist in den Pilzschlund und sprecht mit Pilzweise Morwen in Pilzheim.",
        progress: "",
        complete: "Ich wusste, dass Ihr kommt. Das Myzel hat es mir erzählt – es hat Euren Schritt gespürt, seit Ihr die Landbrücke betreten habt. Und es hat Angst vor dem, was Ihr bei Euch tragt. Keine Angst vor Euch. Vor den Splittern. Willkommen in Pilzheim.",
        objs: &[Obj::Talk { npc: Npc::Morwen, label: "Mit Pilzweise Morwen gesprochen" }],
        area: area(-778.0, 712.0, 12.0),
        ..q(Q::ToMyzelheim, "Was die Wurzeln wissen", 44, Primal, Npc::Okoro, Npc::Morwen)
    },
    // ==================================================================== Sporenschlund (44–46)
    QuestDef {
        prereq: &[Q::ToMyzelheim], story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Die Myzelameisen sind Gärtner. Sie tragen Sporen von Hügel zu Hügel, und das Myzel dankt es ihnen mit Pilzen, die sie fressen. So war es, seit es Pilzheim gibt.\n\nSeit einem Mond tragen sie andere Sporen: schwere, violette. Wo sie die ablegen, stirbt das Myzel. Ihre Hügel liegen nordöstlich der Stadt. Tötet acht von ihnen und schneidet sechs der geschwollenen Sporensäcke ab. Ich muss sehen, was darin wächst.",
        summary: "Tötet 8 Myzelameisen nordöstlich von Pilzheim und schneidet 6 Sporensäcke ab.",
        progress: "Atmet flach, wenn Ihr einen Sack aufschneidet. Sehr flach.",
        complete: "Diese Sporen … sie keimen nicht nach unten, in die Erde. Sie keimen nach oben, ins Nichts. Das Myzel stirbt nicht, versteht Ihr? Es wird gerufen. Und es geht.",
        objs: &[
            Obj::Kill { enemies: &[MyceliumAnt], count: 8, label: "Myzelameisen getötet" },
            Obj::Gather { node: NodeKind::SporeSac, count: 6, label: "Sporensäcke abgeschnitten" },
        ],
        area: area(-700.0, 600.0, 32.0),
        ..q(Q::AntHills, "Die Gärtner des Myzels", 44, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Käferpanzer, sieben Lagen, mit Harz verklebt. Hält einen Mantisstich. Fast. Für die achte Lage brauche ich frische Schalen, und die frischesten tragen die Panzerkäfer nordwestlich der Stadt.\n\nFünf Schalen. Die Käfer geben sie nicht freiwillig her, und sie sind schwerer umzuwerfen, als sie aussehen. Sechs sollten reichen.",
        summary: "Erlegt 6 Panzerkäfer nordwestlich von Pilzheim und bringt Varn 5 Panzerkäferschalen.",
        progress: "Von unten. Immer von unten. Oben ist nur Panzer.",
        complete: "Die glänzen ja noch! Aus denen mache ich eine Rüstung, die selbst ein Brutwächter nicht knackt. Hier – etwas, das schon fertig ist, für den Anfang.",
        objs: &[
            Obj::Kill { enemies: &[ShellBeetle], count: 6, label: "Panzerkäfer erlegt" },
            Obj::Collect { key: "q_beetleshell", name: "Panzerkäferschale", glyph: Glyph::Shield, count: 5, from: &[ShellBeetle], chance: 0.6 },
        ],
        area: area(-880.0, 620.0, 32.0),
        ..q(Q::BeetleShells, "Die achte Lage", 44, Spore, Npc::Varn, Npc::Varn)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 750, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Pilzbier leuchtet im Dunkeln. Das liegt am Leuchtschleim, den ich hineinrühre – ein Löffel pro Fass, nicht mehr, sonst leuchtet man selbst drei Tage lang.\n\nDie Leuchtschnecken kriechen östlich der Stadt über die Steine. Bringt mir sechs Portionen Schleim. Und wascht Euch danach die Hände. Gründlich.",
        summary: "Bringt Gorm 6 Portionen Leuchtschleim von den Leuchtschnecken östlich von Pilzheim.",
        progress: "Die Schnecken sind langsam. Ihr Gift nicht.",
        complete: "Schön grün! Das gibt ein Fass, das man bis Dampfhain sieht. Nehmt die hier mit – und wenn Ihr heute Nacht leuchtet, sagt einfach, das sei Absicht.",
        objs: &[Obj::Collect { key: "q_glowslime", name: "Leuchtschleim", glyph: Glyph::Drop, count: 6, from: &[GlowSlug], chance: 0.6 }],
        area: area(-640.0, 780.0, 25.0),
        ..q(Q::GlowBeer, "Bier, das leuchtet", 44, Spore, Npc::Gorm, Npc::Gorm)
    },
    QuestDef {
        prereq: &[Q::AntHills], story: true, gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Legs, Slot::Hands]),
        text: "Das Faulwasser im Südwesten war immer faul. Jetzt ist es giftig. Die Sporenkultisten haben ihr Lager an den Quellen aufgeschlagen und rühren etwas hinein, das grün leuchtet und nach Grab riecht. Unsere Brunnen bekommen ihr Wasser von dort.\n\nHier, Morwens Gegengift – drei Flaschen, eine für jede Quelle. Gießt sie hinein und vertreibt die Kultisten. Morwen sagt sechs. Ich sage: alle. Wir treffen uns in der Mitte.",
        summary: "Gießt Morwens Gegengift in die 3 Quellen im Faulwassergrund und erschlagt 6 Sporenkultisten.",
        progress: "Sie singen, wenn sie rühren. Wo Ihr Gesang hört, ist eine Quelle.",
        complete: "Die Quellen klaren auf. Und einer der Kultisten hat geredet, bevor er starb: ‚Die Mutter frisst für den Fürsten.‘ Die Mutter … Ssylla. Die Fäulnismutter, die im Schlamm im Süden liegt. Ich hatte gehofft, sie sei nur eine Geschichte, mit der man Kinder vom Sumpf fernhält.",
        objs: &[
            Obj::Use { x: -905.0, z: 955.0, verb: "Gegengift ausgießen", label: "Erste Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -925.0, z: 980.0, verb: "Gegengift ausgießen", label: "Zweite Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -960.0, z: 935.0, verb: "Gegengift ausgießen", label: "Dritte Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Kill { enemies: &[SporeCultist], count: 6, label: "Sporenkultisten erschlagen" },
        ],
        area: area(-935.0, 950.0, 30.0),
        ..q(Q::FoulWater, "Faulwasser", 45, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::OffHand, Slot::Hands]),
        text: "Durch den Schlund nur mit Laterne – und meine Laternen brennen mit Schlundkrakentinte. Die leuchtet drei Nächte lang und stinkt nur zwei.\n\nDie Kraken hausen unten im Pilzschlund südwestlich der Stadt und greifen nach allem, was über ihnen vorbeigeht. Erlegt vier und bringt mir drei Beutel Tinte. Dann fahren meine Kutschen wieder, und Ihr fahrt umsonst.",
        summary: "Erlegt 4 Schlundkraken im Pilzschlund südwestlich von Pilzheim und bringt Lupo 3 Beutel Leuchttinte.",
        progress: "Wenn ein Arm aus dem Boden kommt, ist es zu spät zum Weglaufen. Lauft vorher.",
        complete: "Drei volle Beutel! Das reicht für einen Monat Laternen. Und für Euch eine Freifahrt – sobald Ihr es wagt, Euch in meine Kutsche zu setzen.",
        objs: &[
            Obj::Kill { enemies: &[ChasmKraken], count: 4, label: "Schlundkraken erlegt" },
            Obj::Collect { key: "q_krakenink", name: "Beutel Leuchttinte", glyph: Glyph::Drop, count: 3, from: &[ChasmKraken], chance: 0.6 },
        ],
        area: area(-900.0, 805.0, 25.0),
        ..q(Q::KrakenInk, "Tinte für die Laternen", 45, Spore, Npc::Lupo, Npc::Lupo)
    },
    QuestDef {
        prereq: &[Q::AntHills], story: true, gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Shoulders]),
        text: "Sporendrachen fressen Pilze. Und wenn sie welche gefressen haben, die von der Leere gekostet haben, atmen sie Wolken, die die Gedanken lähmen. Zwei meiner Sammler sind gestern im Wald stehen geblieben und haben nicht mehr gewusst, wohin.\n\nWestlich der Stadt kreisen die Drachen. Erlegt sechs und bringt mir vier ihrer Drüsen. Wenn ich weiß, was sie atmen, weiß ich, wogegen ich ein Mittel brauche.",
        summary: "Erlegt 6 Sporendrachen westlich von Pilzheim und bringt Morwen 4 Sporendrüsen.",
        progress: "Haltet die Luft an, wenn sie den Kopf heben.",
        complete: "Das Gift in diesen Drüsen ist dasselbe wie in den Sporensäcken. Wer immer das hier sät, sät es überall. Und alles, was davon berührt wird, fließt in eine Richtung: hinab in den Schlund.",
        objs: &[
            Obj::Kill { enemies: &[SporeDrake], count: 6, label: "Sporendrachen erlegt" },
            Obj::Collect { key: "q_sporegland", name: "Sporendrüse", glyph: Glyph::Mushroom, count: 4, from: &[SporeDrake], chance: 0.55 },
        ],
        area: area(-960.0, 700.0, 30.0),
        ..q(Q::SporeDrakes, "Atem der Sporendrachen", 45, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::SporeDrakes], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Legs, Slot::Feet, Slot::Hands]),
        text: "Im Leuchtpilzwald südöstlich der Stadt liegen unsere Pilzgärten – Beete, die wir seit hundert Jahren pflegen. Daraus kommt alles: Brot, Licht, Heilmittel, das Gegengift, das Isel in die Quellen gegossen hat.\n\nDie Kultisten wissen das. Sie kommen heute Nacht, mit ihren Ameisen. Ich habe es im Myzel gehört: Ihre Schritte klingen anders als unsere. Haltet die Gärten mit unseren Gärtnern, bis sie aufgeben.",
        summary: "Haltet die Pilzgärten im Leuchtpilzwald gegen 3 Wellen aus Kultisten und Ameisen.",
        progress: "Die Beete sind älter als ich. Ich will nicht, dass sie jünger sterben als ich.",
        complete: "Die Gärten stehen. Jedes Beet, jeder Pilz. Die Gärtner sagen, Ihr habt gekämpft wie jemand, der weiß, wofür. Das Myzel sagt dasselbe – auf seine Art.",
        objs: &[Obj::Defend { x: -730.0, z: 925.0, radius: 14.0, foes: &[SporeCultist, MyceliumAnt], waves: 3, label: "Pilzgärten gehalten", guard: Guarded::SeedlingBeds }],
        area: area(-730.0, 925.0, 22.0),
        ..q(Q::MushroomGardens, "Die Pilzgärten", 45, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::FoulWater, Q::SporeDrakes], story: true, gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Am Rand des Schlunds südwestlich der Stadt hat jemand Siegel gesetzt. Drei Steine, mit violettem Licht darauf, und seitdem atmet der Schlund nicht mehr aus. Nur noch ein.\n\nDas Myzel wird hinuntergezogen wie Wasser in einen Abfluss, und mit ihm alles, was daran hängt: Pilze, Wurzeln, Pilzheim. Brecht die Siegel. Wie, ist mir gleich. Aber schnell.",
        summary: "Brecht die 3 Leerensiegel am Rand des Pilzschlunds südwestlich von Pilzheim.",
        progress: "Wenn Ihr am Rand steht, spürt Ihr es ziehen. Gebt nicht nach.",
        complete: "Der Schlund atmet wieder aus – riecht Ihr es? Erde. Nur Erde. Morwen weint, glaube ich. Sie sagt, das Myzel habe ihr einen Namen gesagt: Ssylla. Und einen Ort: den Schlamm im Süden, wo die Fäulnismutter auf dem dritten Splitter brütet wie eine Henne auf dem Ei.",
        objs: &[
            Obj::Use { x: -930.0, z: 790.0, verb: "Siegel brechen", label: "Erstes Siegel gebrochen", look: SpotLook::ShadowStone },
            Obj::Use { x: -875.0, z: 770.0, verb: "Siegel brechen", label: "Zweites Siegel gebrochen", look: SpotLook::ShadowStone },
            Obj::Use { x: -885.0, z: 835.0, verb: "Siegel brechen", label: "Drittes Siegel gebrochen", look: SpotLook::ShadowStone },
        ],
        area: area(-900.0, 800.0, 40.0),
        ..q(Q::SealsOfTheChasm, "Die Siegel am Schlund", 46, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::BeetleShells], gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Bei den Brutkammern nordwestlich der Stadt stehen Brutwächter. Käfer, so groß wie ein Fuhrwerk, und ihr Panzer ist das, wonach ich mein Leben lang gesucht habe. Die neunte Lage.\n\nZwei bewachen den Eingang. Wenn Ihr sie erlegt, schmiede ich Euch etwas, das kein Chitinschmied vor mir geschmiedet hat. Nehmt Gefährten mit. Sie stechen nicht. Sie zerquetschen.",
        summary: "Erlegt 2 Brutwächter bei den Brutkammern nordwestlich von Pilzheim.",
        progress: "Zwischen die Panzerplatten. Da, wo sie atmen.",
        complete: "Die neunte Lage. Ich habe sie. Mein Vater hätte geweint, und mein Großvater hätte mir den Hammer weggenommen, aus Neid. Nehmt, was Ihr wollt – Ihr habt es verdient.",
        objs: &[Obj::Kill { enemies: &[BroodGuard], count: 2, label: "Brutwächter erlegt" }],
        area: area(-920.0, 610.0, 20.0),
        ..q(Q::BroodGuards, "Die neunte Lage", 46, Spore, Npc::Varn, Npc::Varn)
    },
    QuestDef {
        prereq: &[Q::AntHills], gold: 1400, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Die Ameisen haben eine Königin, die nicht in ihrem Bau bleibt. Xith. Sie zieht ganz im Westen umher, mit ihrem Hofstaat, und wo sie war, tragen die Ameisen danach violette Sporen.\n\nSie ist es, die die Gärtner zu Sendboten gemacht hat. Holt sie, und die Hügel gehören wieder dem Myzel.",
        summary: "Erlegt Ameisenkönigin Xith im Westen des Pilzschlunds.",
        progress: "Sie ruft ihre Kinder, wenn sie blutet. Seid schneller als die Kinder.",
        complete: "Xith ist tot? Dann hören die Hügel heute Nacht auf zu summen. Ich habe es gerade gespürt – das Myzel unter meinen Füßen hat sich gestreckt wie jemand, der lange gekrümmt saß.",
        objs: &[Obj::Kill { enemies: &[Xith], count: 1, label: "Ameisenkönigin Xith erlegt" }],
        area: area(-1010.0, 760.0, 18.0),
        ..q(Q::Xith, "Die wandernde Königin", 46, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::SealsOfTheChasm, Q::MushroomGardens], story: true, gold: 5000, xp_mult: 1.3, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Chest]),
        text: "Ssylla. Die Fäulnismutter. Sie liegt im Schlamm im Süden, wo das Myzel zu Brei wird, und brütet auf dem dritten Splitter. Alles, was das Myzel aus dem Land zieht, fließt zu ihr, und was sie nicht frisst, schickt sie hinab ins Nichts, zu dem auf dem Thron.\n\nSie ist langsam. Sie muss nicht schnell sein. Ihre Sporen kommen zu Euch, und ihre Brut auch. Geht mit Gefährten, geht mit Gegengift – und geht, bevor das Myzel ganz verstummt.",
        summary: "Bezwingt Ssylla, die Fäulnismutter, im Schlamm südlich von Pilzheim.",
        progress: "Das Myzel ist so still. So still war es noch nie.",
        complete: "Ich höre es wieder! Das Myzel – es singt. Leise, verwirrt, wie jemand, der aus einem langen Fieber erwacht, aber es singt. Und Isel hat den dritten Splitter aus dem Schlamm gezogen. Er ist kalt wie die anderen. Und er hat Euch gerufen, nicht sie. Er weiß, wem er folgen soll.",
        objs: &[Obj::Kill { enemies: &[Ssylla], count: 1, label: "Ssylla bezwungen" }],
        area: area(-820.0, 1000.0, 22.0),
        ..q(Q::Ssylla, "Die Fäulnismutter", 46, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::Ssylla], story: true, gold: 500, xp_mult: 0.2,
        text: "Drei Splitter. Das Myzel sagt, der vierte liegt im Norden, im Glashain – dort, wo das Licht in Scherben geht. Prismenfürstin Seraphine herrscht in Glashall. Sie hört der Welt seit tausend Jahren nicht zu, sagt man.\n\nAber ihre Kristalle singen falsch, sagt das Myzel, und das hört sogar sie. Reitet nach Osten, an Dampfhain vorbei, durch die alten Länder nach Norden bis Funkenwacht, und dann nach Westen über die nördliche Landbrücke.",
        summary: "Reist in den Glashain und sprecht mit Prismenfürstin Seraphine in Glashall.",
        progress: "",
        complete: "Ihr tragt drei Splitter der Leere bei Euch – und spaziert einfach durch mein Tor? … Verzeiht. Elias sagte, Ihr würdet kommen. Er hört es in den Kristallen, seit Tagen: einen Schritt, der drei Töne trägt. Glashall heißt Euch willkommen, Glutgeweckter.",
        objs: &[Obj::Talk { npc: Npc::Seraphine, label: "Mit Prismenfürstin Seraphine gesprochen" }],
        area: area(-778.0, -716.0, 12.0),
        ..q(Q::ToPrismenhall, "Wo das Licht in Scherben geht", 46, Spore, Npc::Morwen, Npc::Seraphine)
    },
    // ==================================================================== Kristallhain (46–48)
    QuestDef {
        prereq: &[Q::ToPrismenhall], story: true, gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Prismenwölfe jagen im Licht. Man sieht sie erst, wenn sie zubeißen – dann sieht man sie sehr deutlich. Seit die Kristalle falsch singen, jagen sie in Rudeln von zehn, bis vor meine Tore im Südosten.\n\nIch habe genug Ritter an sie verloren. Erlegt acht. Und achtet auf das Glitzern im Gras. Es ist selten Tau.",
        summary: "Erlegt 8 Prismenwölfe südöstlich von Glashall.",
        progress: "Wenn das Licht sich bewegt, aber kein Wind weht – zieht die Klinge.",
        complete: "Acht? Dann wird die Straße heute Nacht ruhiger sein. Ihr kämpft gut, Glutgeweckter. Besser als meine Ritter, und das sage ich nicht gern. Elias wartet auf Euch. Er will Euch etwas vorsingen. Bitte lasst ihn.",
        objs: &[Obj::Kill { enemies: &[PrismWolf], count: 8, label: "Prismenwölfe erlegt" }],
        area: area(-700.0, -600.0, 35.0),
        ..q(Q::PrismWolves, "Wölfe aus Licht", 46, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Facettenstahl bricht das Licht – und die Klingen der anderen. Aber geschliffen wird er nur mit einem Resonanzkern, und den tragen die Kristallgolems südwestlich der Stadt in der Brust.\n\nErschlagt fünf und bringt mir vier Kerne. Sie klingen, wenn man sie anschlägt. Wenn einer nicht klingt, ist er zerbrochen, und dann ist er nichts wert. So wie die meisten Dinge.",
        summary: "Erschlagt 5 Kristallgolems südwestlich von Glashall und bringt Dorian 4 Resonanzkerne.",
        progress: "Schlagt nicht auf den Kern. Schlagt drumherum.",
        complete: "Hört nur, wie sie klingen! Rein wie ein Morgen im Winter. Mit denen schleife ich Klingen, die ein Prismenritter nicht bricht. Eine davon gehört Euch, wenn Ihr wollt.",
        objs: &[
            Obj::Kill { enemies: &[CrystalGolem], count: 5, label: "Kristallgolems erschlagen" },
            Obj::Collect { key: "q_rescore", name: "Resonanzkern", glyph: Glyph::Gem, count: 4, from: &[CrystalGolem], chance: 0.55 },
        ],
        area: area(-880.0, -640.0, 30.0),
        ..q(Q::ResonanceCores, "Resonanzkerne", 46, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 800, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Im ‚Gebrochenen Licht‘ trinkt man aus Kristall – und was man trinkt, ist Glasnektar. Die Glasflügler nordöstlich der Stadt sammeln ihn aus den Blüten der singenden Bäume. Süß wie Honig, klar wie Wasser, und er macht die Zunge leicht.\n\nIch brauche sechs Waben voll. Die Flügler stechen, natürlich. Ihre Stiche heilen nicht, sie splittern.",
        summary: "Bringt Rosalind 6 Waben Glasnektar von den Glasflüglern nordöstlich von Glashall.",
        progress: "Wenn es summt und klirrt zugleich, seid Ihr nah genug.",
        complete: "Seht nur, wie das Licht durch die Waben fällt! Heute Abend gibt es Nektar für jeden, der ein Glas hält – und für Euch das hier. Zerbrochen wird übrigens nicht extra berechnet. Für Euch nicht.",
        objs: &[Obj::Collect { key: "q_glassnectar", name: "Wabe Glasnektar", glyph: Glyph::Drop, count: 6, from: &[GlassWasp], chance: 0.6 }],
        area: area(-680.0, -820.0, 30.0),
        ..q(Q::GlassNectar, "Glasnektar", 46, Crystal, Npc::Rosalind, Npc::Rosalind)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Hört Ihr das? Nein, natürlich nicht. Die Kristalle des Hains singen seit Anbeginn dasselbe Lied – einen Ton, der das Land zusammenhält wie Mörtel die Steine. Seit einem Mond singen sie einen zweiten Ton darunter. Tief. Falsch.\n\nIch muss wissen, woher er kommt. Bringt mir sechs Splitter aus dem Splittertal nordwestlich der Stadt und stellt dort zwei meiner Klanggläser auf. Die Gläser hören, was ich nicht höre.",
        summary: "Schlagt 6 singende Splitter im Splittertal ab und stellt dort 2 Klanggläser auf.",
        progress: "Haltet die Gläser ruhig. Sie sind empfindlich. So wie ich.",
        complete: "Die Gläser haben es gehört: Der falsche Ton kommt aus dem Norden, wo der Hain am Abgrund endet. Aurelith singt ihn. Die Kristallmutter selbst. Und jemand bringt ihr das Lied bei – die Prismenweber. Seraphines eigene Magier.",
        objs: &[
            Obj::Gather { node: NodeKind::ResonantShard, count: 6, label: "Singende Splitter abgeschlagen" },
            Obj::Use { x: -940.0, z: -760.0, verb: "Klangglas aufstellen", label: "Erstes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: -870.0, z: -815.0, verb: "Klangglas aufstellen", label: "Zweites Klangglas aufgestellt", look: SpotLook::GlassPlinth },
        ],
        area: area(-905.0, -785.0, 35.0),
        ..q(Q::FalseSong, "Das falsche Lied", 47, Crystal, Npc::Elias, Npc::Elias)
    },
    QuestDef {
        prereq: &[Q::FalseSong, Q::PrismWolves], story: true, gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Meine eigenen Magier. Die Prismenweber haben Glashall tausend Jahre lang mit Licht versorgt. Jetzt sitzen sie im Splittertal und weben das Licht zu einem Faden, der nach oben führt. Ins Nichts.\n\nElias sagt, sie bringen Aurelith ein Lied bei. Ich sage: Verrat ist Verrat, gleich wie schön er klingt. Erschlagt sechs und holt mir ihre Fokussteine.",
        summary: "Erschlagt 6 Prismenweber im Splittertal und erbeutet 3 Prismenfoki.",
        progress: "Sie fliehen, wenn sie verlieren. Lasst sie nicht.",
        complete: "In jeden Fokus ist ein Thron geschliffen. Derselbe Thron wie auf Euren Splittern. Wer auch immer darauf sitzt, hat meine Weber gekauft – mit dem Versprechen, dass Licht, das in die Leere fällt, ewig leuchtet. Narren. Licht, das in die Leere fällt, wird gefressen.",
        objs: &[
            Obj::Kill { enemies: &[PrismWeaver], count: 6, label: "Prismenweber erschlagen" },
            Obj::Collect { key: "q_prismfocus", name: "Prismenfokus", glyph: Glyph::Orb, count: 3, from: &[PrismWeaver], chance: 0.5 },
        ],
        area: area(-920.0, -800.0, 30.0),
        ..q(Q::PrismWeavers, "Verrat in Licht", 47, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Hands]),
        text: "Die Glasweberinnen spannen ihre Netze zwischen die singenden Bäume der Klingenden Haine, nordöstlich der Stadt. Man sieht sie nicht – Glas eben. Mein Wagen ist gestern hineingefahren.\n\nDas Pferd lebt. Der Wagen … klingt jetzt. Sechs Weberinnen weniger, und ich fahre wieder. Mit Glocken am Geschirr, damit ich höre, wenn ich hängen bleibe.",
        summary: "Erlegt 6 Glasweberinnen in den Klingenden Hainen nordöstlich von Glashall.",
        progress: "Wenn es klingt, obwohl niemand etwas anschlägt – steht still.",
        complete: "Sechs! Und kein Faden an Euch? Ihr seid geschickter als mein Pferd. Hier – für die Mühe. Und wenn Ihr je wieder eine Kutsche braucht: Ich fahre jetzt vorsichtiger. Glaube ich.",
        objs: &[Obj::Kill { enemies: &[GlassWeaver], count: 6, label: "Glasweberinnen erlegt" }],
        area: area(-700.0, -905.0, 30.0),
        ..q(Q::WebsOnTheRoad, "Netze aus Glas", 47, Crystal, Npc::Mila, Npc::Mila)
    },
    QuestDef {
        prereq: &[Q::FalseSong], gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Zwischen den Klingenden Hainen stehen die Ruinen des ersten Chors – Mauern, die gebaut wurden, um das Lied des Hains zu halten, lange vor Glashall. Dort will ich meine Gläser einstimmen und das wahre Lied gegen das falsche singen.\n\nAber sobald ich zu singen beginne, kommen die Glasflügler und die Weberinnen. Sie hassen den reinen Ton – er schneidet durch ihre Netze. Haltet sie mir vom Leib, bis das Lied steht.",
        summary: "Haltet die Ruinen des ersten Chors nordöstlich von Glashall gegen 3 Wellen, während Elias singt.",
        progress: "Ein Ton, und noch einer. Nur nicht aufhören.",
        complete: "Hört Ihr es jetzt? Nein? Aber Ihr spürt es – der Boden zittert nicht mehr ganz so sehr. Das wahre Lied hält. Nicht lange, nicht gegen Aurelith. Aber lange genug, damit Ihr zu ihr gelangt.",
        objs: &[Obj::Defend { x: -740.0, z: -860.0, radius: 14.0, foes: &[GlassWasp, GlassWeaver], waves: 3, label: "Die Ruinen des Chors gehalten", guard: Guarded::SandmarkRuins }],
        area: area(-740.0, -860.0, 24.0),
        ..q(Q::ChoirOfRuins, "Die Ruinen des ersten Chors", 47, Crystal, Npc::Elias, Npc::Elias)
    },
    QuestDef {
        prereq: &[Q::ResonanceCores], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::OffHand]),
        text: "Im Hort der Kristallmutter, südwestlich der Stadt, brüten ihre Jungen: Kristallwyrmlinge. Klein noch, aber sie atmen Splitter, und jeder Splitter, der trifft, bleibt stecken.\n\nWenn sie groß werden, sind sie keine Wyrmlinge mehr, sondern Wyrme. Und Wyrme, die für den Thron singen, will in Glashall niemand. Erlegt sechs. Ich schmiede derweil.",
        summary: "Erlegt 6 Kristallwyrmlinge beim Hort der Kristallmutter südwestlich von Glashall.",
        progress: "Sie zielen auf die Augen. Haltet den Schild hoch, wenn Ihr einen habt.",
        complete: "Sechs Wyrmlinge, und Ihr blutet kaum? Splitter in der Rüstung, aber nicht in Euch. Gute Arbeit. Hier, etwas mit Facetten. Es steht Euch.",
        objs: &[Obj::Kill { enemies: &[CrystalWyrmling], count: 6, label: "Kristallwyrmlinge erlegt" }],
        area: area(-1000.0, -680.0, 25.0),
        ..q(Q::WyrmlingsOfTheHort, "Die Brut im Hort", 47, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::PrismWeavers], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Shoulders]),
        text: "Vor einem Mond schickte ich zwölf Ritter nach Norden, zu Aurelith, um mit ihr zu reden. Sie war einmal unsere Hüterin. Drei kamen zurück.\n\nSie stehen jetzt dort oben, aus Kristall, vor dem Abgrund, und lassen niemanden vorbei. Sie erkennen mich nicht. Es waren meine besten. Gebt ihnen Frieden, Glutgeweckter. Ich kann es nicht.",
        summary: "Erlöst 3 Prismenritter im Norden des Glashains.",
        progress: "Sie kämpfen, wie ich es ihnen beigebracht habe. Rechnet mit dem Hieb von links.",
        complete: "Sie sind zur Ruhe gekommen? … Danke. Ich werde ihre Namen in die Halle schleifen lassen, in Kristall, der richtig singt. Und jetzt ist nur noch sie übrig. Die Mutter. Ihr wisst, wohin Ihr müsst.",
        objs: &[Obj::Kill { enemies: &[PrismKnight], count: 3, label: "Prismenritter erlöst" }],
        area: area(-850.0, -960.0, 22.0),
        ..q(Q::FallenKnights, "Die gefallenen Ritter", 48, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::PrismWolves], gold: 1500, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Im Westen, wo die Prismenwölfe ihre Höhlen haben, jagt ein Löwe, dessen Mähne aus Diamant ist. Diamantmähne nennen ihn die Jäger. Er war schon immer da. Aber seit die Kristalle falsch singen, jagt er nicht mehr Wölfe – sondern Jäger.\n\nIch will seine Mähne. Ihr wollt, dass er aufhört, Jäger zu jagen. Wir wollen also dasselbe.",
        summary: "Erlegt Diamantmähne im Westen des Glashains.",
        progress: "Diamant schneidet alles. Auch Euch.",
        complete: "Seht Euch diese Mähne an – jede Strähne ein Diamant, und jeder Diamant singt richtig. Daraus schleife ich etwas, das Euch Aurelith überleben lässt. Aber zuerst: Euer Anteil.",
        objs: &[Obj::Kill { enemies: &[Diamondmane], count: 1, label: "Diamantmähne erlegt" }],
        area: area(-1010.0, -820.0, 18.0),
        ..q(Q::Diamondmane, "Diamantmähne", 48, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::FallenKnights, Q::ChoirOfRuins], story: true, gold: 5500, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Aurelith, die Kristallmutter. Sie hat den Hain gesungen, als er noch Stein war, und jeden Kristall darin hat sie gestimmt. Jetzt singt sie den falschen Ton, und der Hain löst sich von der Welt wie ein Zahn aus dem Kiefer.\n\nSie liegt im Norden, wo der Hain am Abgrund endet, und unter ihr liegt der vierte Splitter. Sie atmet Prismenlicht, das brennt wie Feuer und schneidet wie Glas. Elias' Lied hält den Boden, solange es kann. Geht, Glutgeweckter. Bringt sie zum Schweigen. Und, wenn es geht: Bringt sie dazu, wieder richtig zu singen.",
        summary: "Bezwingt Aurelith, die Kristallmutter, im Norden des Glashains.",
        progress: "Hört Ihr den Ton? Er wird lauter, je näher Ihr kommt.",
        complete: "Der falsche Ton ist fort. Der Hain singt – nur noch das eine Lied, das alte, das richtige. Elias hat geweint, als er es hörte, und ich … ich auch, beinahe. Und hier: der vierte Splitter. Er summt im selben Ton wie die drei, die Ihr tragt. Vier Finger einer Hand. Es fehlt nur noch einer.",
        objs: &[Obj::Kill { enemies: &[Aurelith], count: 1, label: "Aurelith bezwungen" }],
        area: area(-800.0, -1000.0, 22.0),
        ..q(Q::Aurelith, "Die Kristallmutter", 48, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::Aurelith], story: true, gold: 550, xp_mult: 0.2,
        text: "Vier Splitter. Elias sagt, der fünfte liegt dort, wohin alle Splitter fallen: in der Sternenöde, östlich des Rauchmoors, wo die Welt zu Inseln zerbrochen ist, die über dem Nichts hängen.\n\nAm Rand der Leere hält Sternenwächterin Aurelia den letzten Anker – den Sternensteg. Reitet nach Rauchfurt im Moor und dann nach Osten, über den Pfad aus Lichtstein. Schaut nicht nach unten. Ich sage das nicht, um Euch Angst zu machen. Ich sage es, weil dort unten etwas zurückschaut.",
        summary: "Reist in die Sternenöde und sprecht mit Sternenwächterin Aurelia am Sternensteg.",
        progress: "",
        complete: "Vier Ankersplitter. Ihr tragt sie, und sie zerren an Euch wie Kinder an der Hand ihrer Mutter, nicht wahr? Sie wollen heim. Und heim ist hier. Willkommen am Sternensteg, Glutgeweckter – dem letzten Stück Welt vor dem Nichts.",
        objs: &[Obj::Talk { npc: Npc::Aurelia, label: "Mit Sternenwächterin Aurelia gesprochen" }],
        area: area(905.0, 20.0, 12.0),
        ..q(Q::ToSternenanker, "Der letzte Anker", 48, Crystal, Npc::Seraphine, Npc::Aurelia)
    },
    // ==================================================================== Astralweite (48–50)
    QuestDef {
        prereq: &[Q::ToSternenanker], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Die Leere leckt am Rand der Welt. Am Ufer des Rauchmoors, nördlich der Stelle, wo der Lichtpfad beginnt, kriechen Leerenschemen aus dem Nichts an Land – Schatten von Dingen, die hinabgefallen sind und nicht ganz vergessen haben, wie es oben war.\n\nSie kommen jede Nacht näher an den Pfad. Treibt sie zurück. Acht von ihnen, und der Pfad bleibt offen.",
        summary: "Treibt 8 Leerenschemen am Ufer des Rauchmoors nördlich des Lichtpfads zurück.",
        progress: "Sie sehen aus wie jemand, den Ihr kennt. Lasst Euch nicht täuschen.",
        complete: "Sie waren einmal etwas. Ein Baum, ein Vogel, ein Fischer aus Rauchfurt vielleicht. Was in die Leere fällt, kommt so zurück – leer. Darum dürfen die Splitterlande nicht fallen. Keines von ihnen. Auch nicht das kleinste.",
        objs: &[Obj::Kill { enemies: &[VoidShade], count: 8, label: "Leerenschemen zurückgetrieben" }],
        area: area(708.0, -150.0, 25.0),
        ..q(Q::EdgeOfTheVoid, "Am Rand der Leere", 48, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 950, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Feet, Slot::Shoulders, Slot::Hands]),
        text: "Meine Lichtwagen gleiten über die Brücken aus Lichtstein. Und seit kurzem schweben Astralquallen über dem Moorufer südlich des Pfads und treiben auf ihn zu, wenn der Wind aus der Leere weht.\n\nEin Wagen, eine Qualle, ein Blitz – und der Wagen ist im Nichts. Ich habe schon zwei verloren. Räumt das Ufer. Sechs Stück.",
        summary: "Erlegt 6 Astralquallen am Moorufer südlich des Lichtpfads.",
        progress: "Sie sind schön, ich weiß. Schießt trotzdem.",
        complete: "Das Ufer ist frei! Meine Wagen fahren wieder, und ich muss nicht mehr nach unten schauen, um zu sehen, ob einer fehlt. Hier, für Euch. Und eine Fahrt umsonst, wann immer Ihr wollt.",
        objs: &[Obj::Kill { enemies: &[AstralJelly], count: 6, label: "Astralquallen erlegt" }],
        area: area(705.0, 120.0, 22.0),
        ..q(Q::JelliesOnThePath, "Quallen am Lichtpfad", 48, Astral, Npc::Vela, Npc::Vela)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 850, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Der letzte Ausschank vor dem Nichts braucht Licht – und Kerzen brennen hier oben nicht, die Leere trinkt die Flamme. Aber Quallenlicht hält. Ein Löffel davon in einer Glaskugel, und sie leuchtet eine Woche.\n\nAuf dem Nebelwirbel, der Insel nördlich des Ankers, schweben die Astralquallen dicht an dicht. Bringt mir fünf Portionen. Und nehmt einen Eimer mit Deckel mit.",
        summary: "Bringt Orion 5 Portionen Quallenlicht von den Astralquallen auf dem Nebelwirbel.",
        progress: "Es tropft. Es glüht. Es kribbelt ein wenig. Das ist normal.",
        complete: "Wunderbar – das reicht für den ganzen Schankraum! Heute Abend trinken wir im Licht, nicht im Dunkeln. Nehmt die hier mit. Da draußen ist es dunkler als hier drinnen.",
        objs: &[Obj::Collect { key: "q_jellylight", name: "Quallenlicht", glyph: Glyph::Orb, count: 5, from: &[AstralJelly], chance: 0.6 }],
        area: area(870.0, -170.0, 20.0),
        ..q(Q::JellyLight, "Licht für den letzten Ausschank", 48, Astral, Npc::Orion, Npc::Orion)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Shoulders]),
        text: "Sternenmetall fällt alle hundert Jahre vom Himmel – hier jede Woche. Auf dem Spiegelgarten im Südosten liegen die Brocken im Gras, noch warm vom Fall.\n\nAber die Sternenlöwen dort halten die Brocken für ihre Beute. Erlegt vier und bringt mir fünf Brocken. Daraus schmiede ich Euch etwas, das in der Leere nicht stumpf wird.",
        summary: "Sammelt 5 Sternensplitter im Spiegelgarten und erlegt 4 Sternenlöwen.",
        progress: "Die Brocken leuchten. Die Löwen auch. Verwechselt sie nicht.",
        complete: "Seht das Funkeln – das ist kein Stern mehr, das ist Stahl, der noch nicht weiß, dass er Stahl ist. Gebt mir eine Nacht. Und bis dahin: Sucht Euch etwas aus, das ich schon fertig habe.",
        objs: &[
            Obj::Gather { node: NodeKind::StarFragment, count: 5, label: "Sternensplitter aufgehoben" },
            Obj::Kill { enemies: &[StarLion], count: 4, label: "Sternenlöwen erlegt" },
        ],
        area: area(995.0, 160.0, 22.0),
        ..q(Q::StarMetal, "Sternenmetall", 49, Astral, Npc::Castor, Npc::Castor)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Faszinierend, faszinierend! Auf der Insel südwestlich des Ankers – wir nennen sie den Zeitenbruch – fällt die Zeit in Stücke. Splitter von Augenblicken liegen im Gras und glimmen. Hebt man einen auf, sieht man, was einmal war. Oder sein wird. Das ist noch nicht ganz geklärt.\n\nIch muss wissen, was hier geschah, bevor die Welt zerbrach. Bringt mir drei. Und – kleine Warnung – manchmal kommt etwas aus den Splittern heraus. Etwas, das sich an Euch erinnert, obwohl Ihr ihm nie begegnet seid.",
        summary: "Bergt 3 Zeitsplitter auf dem Zeitenbruch und bezwingt, was aus ihnen steigt.",
        progress: "Wenn Ihr Euch selbst begegnet: nicht ansprechen. Ich meine es ernst.",
        complete: "Drei Augenblicke. Im ersten: ein Thron aus Sternen, leer. Im zweiten: eine Gestalt ohne Gesicht, die sich darauf setzt, und alles Licht um sie herum stirbt. Im dritten … Ihr. Vor demselben Thron. Ich weiß nicht, ob das gut ist. Aber es ist noch nicht geschehen. Und das ist schon etwas.",
        objs: &[
            Obj::Use { x: 838.0, z: 188.0, verb: "Zeitsplitter bergen", label: "Erster Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 862.0, z: 200.0, verb: "Zeitsplitter bergen", label: "Zweiter Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 846.0, z: 218.0, verb: "Zeitsplitter bergen", label: "Dritter Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Hunt { en: VoidShade, name: "Das Echo eines Sternenwächters", x: 850.0, z: 202.0, label: "Das Echo bezwungen" },
        ],
        area: area(850.0, 202.0, 22.0),
        ..q(Q::TimeRift, "Der Zeitenbruch", 48, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::EdgeOfTheVoid, Q::TimeRift], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Im Süden, auf der Insel, die wir Seelenbrunnen nennen, steht ein Brunnen, der älter ist als der Anker. Durch ihn sieht man hinab in die Leere – und die Leere herauf.\n\nSenkt dieses Sternenlicht hinein. Es wird uns zeigen, wer dort unten wartet, und wo. Aber was hinabschaut, wird gesehen. Sobald das Licht sinkt, wird die Leere antworten. Seid bereit, den Brunnen zu halten.",
        summary: "Senkt Aurelias Sternenlicht in den Seelenbrunnen und haltet ihn gegen 3 Wellen aus der Leere.",
        progress: "Schaut nicht zu lange hinein. Es gewöhnt sich sonst an Euch.",
        complete: "Ihr habt es gesehen, nicht wahr? Den Thron, im Norden, auf der höchsten Insel. Und den, der darauf sitzt: ohne Gesicht, ohne Licht. Der Aschenfürst. Er zieht die Welt Stück für Stück zu sich hinab, und mit jedem Stück wird er satter. Die fünf Splitter waren die Anker der Splitterlande – er hat sie herausbrechen lassen, einen nach dem anderen. Den letzten hält sein Wächter: Vorathul.",
        objs: &[
            Obj::Use { x: 893.0, z: 346.0, verb: "Sternenlicht hinablassen", label: "Sternenlicht hinabgelassen", look: SpotLook::AncientWell },
            Obj::Defend { x: 915.0, z: 332.0, radius: 14.0, foes: &[VoidShade, VoidCaller], waves: 3, label: "Seelenbrunnen gehalten", guard: Guarded::SandmarkRuins },
        ],
        area: area(893.0, 346.0, 20.0),
        ..q(Q::SoulWell, "Der Seelenbrunnen", 49, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::SoulWell], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Auf dem Sternensturz im Norden – der Insel, auf die die Sterne fallen, wenn der Fürst sie vom Himmel zieht – stehen Leerenrufer. Menschen! Oder was von ihnen übrig ist. Sie rufen die Aale der Leere herauf und füttern sie mit Sternenstaub.\n\nHaltet sie auf und bringt mir drei Splitter der gefallenen Sterne. Ich will wissen, wie man einen Stern zum Fallen bringt. Damit ich weiß, wie man es verhindert.",
        summary: "Erschlagt 2 Leerenrufer und 6 Leerenaale auf dem Sternensturz und hebt 3 Sternensplitter auf.",
        progress: "Die Aale riechen Licht. Ihr riecht nach Licht. Bedenkt das.",
        complete: "Die Splitter sind kalt. Ein Stern, der kalt ist … das ist kein Stern mehr, das ist ein Loch mit Rand. Der Fürst trinkt das Licht aus ihnen, bevor sie fallen. Und die Leerenrufer haben ihm ein Tor gebaut – auf der Leeren Kanzel im Nordosten, wo Vorathul im Nichts treibt und den letzten Splitter umschlingt.",
        objs: &[
            Obj::Kill { enemies: &[VoidCaller], count: 2, label: "Leerenrufer erschlagen" },
            Obj::Kill { enemies: &[VoidEel], count: 6, label: "Leerenaale erschlagen" },
            Obj::Gather { node: NodeKind::StarFragment, count: 3, label: "Sternensplitter aufgehoben" },
        ],
        area: area(885.0, -330.0, 20.0),
        ..q(Q::StarFall, "Wo die Sterne fallen", 49, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::StarMetal], gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Östlich des Ankers ragt die Kometenklippe ins Nichts. Vor einem Jahr ist dort ein Komet eingeschlagen, und aus seinem Kern ist etwas aufgestanden: ein Koloss aus Sternenmetall. Er hält Leerenwyrmlinge wie Hunde.\n\nIch will seinen Kern. Ihr wollt seine Wyrmlinge nicht auf dem Pfad. Erlegt ihn und fünf seiner Hunde.",
        summary: "Erlegt den Kometenkoloss und 5 Leerenwyrmlinge auf der Kometenklippe östlich des Sternenstegs.",
        progress: "Er ist langsam. Seine Faust nicht.",
        complete: "Sein Kern! Er pocht noch, wie ein Herz. Daraus schmiede ich das Beste, was ich je geschmiedet habe – und das Erste davon gehört Euch.",
        objs: &[
            Obj::Kill { enemies: &[CometColossus], count: 1, label: "Kometenkoloss erlegt" },
            Obj::Kill { enemies: &[VoidWyrmling], count: 5, label: "Leerenwyrmlinge erlegt" },
        ],
        area: area(1020.0, 30.0, 16.0),
        ..q(Q::CometCliff, "Der Koloss auf der Klippe", 49, Astral, Npc::Castor, Npc::Castor)
    },
    QuestDef {
        prereq: &[Q::TimeRift], gold: 1600, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, min_level: 48, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Ylith! Die Uralte Qualle! Sie schwebt über dem Spiegelgarten im Südosten, seit es den Spiegelgarten gibt – vielleicht länger. Man sagt, sie habe die Welt zerbrechen sehen und sich gemerkt, wie es ging.\n\nWenn das stimmt, trägt sie die Erinnerung in ihrem Licht. Ich will dieses Licht. Leider will sie es behalten. Ein Jammer für die Wissenschaft – und für Ylith.",
        summary: "Erlegt Ylith, die Uralte Qualle, über dem Spiegelgarten.",
        progress: "Ihre Pulse reichen weit. Weiter als Ihr denkt.",
        complete: "Ihr Licht … es zeigt eine Welt in einem Stück. Kein Riss, keine Inseln. Nur Land, so weit man sieht. So war es einmal. Vielleicht wird es so wieder. Danke. Die Wissenschaft dankt Euch. Ich auch.",
        objs: &[Obj::Kill { enemies: &[Ylith], count: 1, label: "Ylith erlegt" }],
        area: area(1000.0, 172.0, 18.0),
        ..q(Q::Ylith, "Die Uralte Qualle", 50, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::StarFall], story: true, gold: 6000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Vorathul. Der Leerenkrake. Er treibt unter der Leeren Kanzel im Nordosten, halb in der Welt, halb im Nichts, und umschlingt den letzten Splitter mit seinen Armen. Solange er ihn hält, hält der Sternensteg nur mit Mühe – und mit ihm alle Splitterlande.\n\nSeine Arme greifen aus der Leere nach allem, was auf der Kanzel steht, und sein Griff zieht hinab. Wer sich ziehen lässt, kommt nicht zurück. Nehmt Gefährten mit. Nehmt alles mit, was Ihr habt. Und bringt mir den letzten Splitter.",
        summary: "Bezwingt Vorathul, den Leerenkraken, auf der Leeren Kanzel.",
        progress: "Die Kanzel bebt. Er weiß, dass Ihr kommt.",
        complete: "Der fünfte Splitter. … Gebt sie mir, alle fünf. Seht – sie fügen sich. Fünf Finger, eine Hand, und die Hand hält. Ich setze sie in den Anker, und der Sternensteg leuchtet wie seit tausend Jahren nicht. Spürt Ihr das? Die Inseln haben aufgehört zu sinken. Die Splitterlande halten.\n\nAber oben auf seinem Thron sitzt er noch immer. Und er hat gerade bemerkt, dass ihm jemand das Essen weggenommen hat.",
        objs: &[Obj::Kill { enemies: &[Vorathul], count: 1, label: "Vorathul bezwungen" }],
        area: area(1012.0, -112.0, 22.0),
        ..q(Q::Vorathul, "Der Leerenkrake", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::Vorathul], story: true, gold: 1200, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Hands]),
        text: "Vor dem Thron des Aschenfürsten, auf der höchsten Insel im Norden, steht seine Garde: Sternengardisten. Einst waren sie meine Wache. Sie gingen hinauf, um ihn aufzuhalten, als der erste Splitter fiel, und kamen nicht zurück.\n\nJetzt stehen sie dort und halten den Weg zu ihm. Sie tragen noch meine Farben. Brecht ihre Reihen – fünf von ihnen –, damit wir sehen, ob der Weg zum Thron offen ist.",
        summary: "Erschlagt 5 Sternengardisten vor dem Thron des Aschenfürsten.",
        progress: "Sie kämpfen in Reihe, Schild an Schild. Brecht die Reihe, dann bricht der Rest.",
        complete: "Fünf. Ich habe sie alle beim Namen gekannt. … Es ist gut so. Sie hätten es so gewollt. Der Weg ist frei – bis zum Fuß des Throns. Weiter nicht. Weiter geht niemand allein.",
        objs: &[Obj::Kill { enemies: &[StarGuard], count: 5, label: "Sternengardisten erschlagen" }],
        area: area(1005.0, -298.0, 20.0),
        ..q(Q::ThroneGuard, "Die Garde vor dem Thron", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::ThroneGuard], story: true, gold: 2000, xp_mult: 0.45, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Der Weg ist frei. Geht hinauf, bis an den Fuß des Throns, und seht ihn Euch an. Nur ansehen. Nicht berühren, nicht ansprechen, nicht hinaufsteigen.\n\nIch muss wissen, was Ihr dort seht. Denn das, was dort oben sitzt, ist kein Wesen, das man allein bezwingt – kein Drache, kein Sturm, keine Mutter im Schlamm. Er ist der Hunger hinter allen fünf. Wenn wir ihn stellen, dann mit allem, was die Splitterwacht aufbieten kann.",
        summary: "Erreicht den Fuß des Throns des Aschenfürsten und kehrt zu Aurelia zurück.",
        progress: "Ihr zittert. Das ist gut. Wer vor ihm nicht zittert, hat ihn nicht gesehen.",
        complete: "Ein Thron aus erloschenen Sternen, und darauf: nichts. Ein Nichts, das atmet. Ihr habt es gesehen – und Ihr seid zurückgekommen. Das allein ist mehr, als meine Garde geschafft hat.\n\nHört gut zu, Glutgeweckter. Die fünf Städte stehen jetzt zusammen: Wolkenhorst, Kesselwacht, Pilzheim, Glashall und der Sternensteg – die Splitterwacht. Wir sammeln die Tapfersten aus allen Ländern. Und wenn sie bereit sind, steigen wir gemeinsam hinauf, zum Thron des Aschenfürsten. Bis dahin: Haltet die Splitterlande. Jeden Tag. Sie brauchen Euch.",
        objs: &[Obj::Explore { x: 975.0, z: -292.0, radius: 14.0, label: "Fuß des Throns erreicht" }],
        area: area(975.0, -292.0, 16.0),
        ..q(Q::BeforeTheThrone, "Vor dem Thron des Aschenfürsten", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    // ==================================================================== Gezeitengrund (50–53)
    QuestDef {
        prereq: &[Q::BeforeTheThrone], story: true, gold: 600, xp_mult: 0.25,
        text: "Ihr habt den Thron gesehen und seid zurückgekehrt. Doch die Leere ist nicht das einzige, was an der Welt zehrt. Aus dem Westen, weit hinter der Brandküste, kommen seit Wochen Boten mit derselben Nachricht: Dort, wo das Meer endet, geht die Sonne nicht mehr ganz auf.\n\nMan nennt das Land die Dämmermark. Drei Inseln, durch Dämme verbunden, und am ersten Damm liegt Flutwacht. Reitet von Brandhafen nach Westen, über den Seufzerdamm, und sprecht mit Hafenmeisterin Maris. Sie hat um jeden gebeten, der eine Klinge halten kann. Ich habe ihr Euren Namen geschickt.",
        summary: "Reist über den Seufzerdamm westlich der Brandküste nach Flutwacht und sprecht mit Hafenmeisterin Maris.",
        progress: "",
        complete: "Ihr seid der Glutgeweckte? Aurelia schreibt, Ihr hättet dem Aschenfürsten ins Gesicht gesehen. Gut. Dann erschreckt Euch hier nichts mehr. Willkommen in Flutwacht – dem letzten Hafen, bevor das Licht ausgeht.",
        objs: &[Obj::Talk { npc: Npc::Maris, label: "Mit Hafenmeisterin Maris gesprochen" }],
        area: area(-878.0, -58.0, 12.0),
        ..q(Q::ToPerlwacht, "Über den Seufzerdamm", 50, Astral, Npc::Aurelia, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1100, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Am Damm, östlich der Stadt, haben sich die Einsiedlerkolosse eingenistet. Krebse, so groß wie Ochsenkarren, mit Häusern aus alten Fässern und Schiffsrümpfen auf dem Rücken. Jeder Wagen, der über den Damm will, muss an ihnen vorbei.\n\nGestern haben sie einen Fischkarren samt Esel umgeworfen. Der Esel lebt. Der Fisch nicht. Räumt den Damm – sechs von ihnen.",
        summary: "Erlegt 6 Einsiedlerkolosse am Seufzerdamm östlich von Flutwacht.",
        progress: "Schlagt auf die Beine, nicht auf das Haus. Das Haus hält mehr aus als Ihr.",
        complete: "Der Damm ist frei! Kjell wird heute Abend ein Lied auf Euch singen. Er singt schlecht, aber er meint es gut.",
        objs: &[Obj::Kill { enemies: &[HermitCrab], count: 6, label: "Einsiedlerkolosse erlegt" }],
        area: area(-820.0, -128.0, 24.0),
        ..q(Q::CausewayCrabs, "Scheren am Damm", 50, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1050, xp_mult: 0.35, reward: Reward::Potions(8),
        text: "Haifischflossensuppe! Das ist es, was die Leute hier wollen. Und Haie gibt es genug – westlich der Stadt, im flachen Wasser vor den Klippen, ziehen die Riffhaie ihre Kreise.\n\nNur fischen will sie keiner mehr, seit sie Ruderboote zum Frühstück essen. Bringt mir fünf Flossen. Die Suppe für Euch geht aufs Haus. Für immer.",
        summary: "Bringt Perla 5 Haifischflossen von den Riffhaien westlich von Flutwacht.",
        progress: "Die Flossen ragen aus dem Wasser. Der Rest des Hais leider auch.",
        complete: "Fünf Flossen! Die Suppe reicht für eine Woche – oder für einen Abend, wenn die Taucher kommen. Hier, nehmt die. Und kommt zum Essen.",
        objs: &[Obj::Collect { key: "q_sharkfin", name: "Haifischflosse", glyph: Glyph::Food, count: 5, from: &[ReefShark], chance: 0.7 }],
        area: area(-960.0, -10.0, 24.0),
        ..q(Q::SharkSoup, "Suppe mit Biss", 50, Tide, Npc::Perla, Npc::Perla)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], story: true, gold: 1200, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "In den Korallengärten nordwestlich der Stadt wachsen die Riesenmuscheln. In jeder liegt eine Perle, und jede Perle ist ein Stück Licht, das das Meer verschluckt hat. Davon lebt Flutwacht seit tausend Jahren.\n\nAber seit die Dämmerung kam, steigen Gezeitengeister aus den Gärten. Sie bewachen die Muscheln, als gehörten sie ihnen. Öffnet sechs Muscheln und vertreibt fünf Geister. Und schaut Euch die Perlen an – ich will wissen, ob sie noch leuchten.",
        summary: "Öffnet 6 Riesenmuscheln und vertreibt 5 Gezeitengeister in den Korallengärten nordwestlich von Flutwacht.",
        progress: "Die Geister singen, wenn sie angreifen. Hört nicht zu lange hin.",
        complete: "Sie leuchten nicht. Seht Ihr? Grau, alle sechs. Als hätte jemand das Licht aus ihnen getrunken. So war es nie, nicht einmal im dunkelsten Winter. Irgendetwas hier draußen frisst das Licht. Und es fängt bei den Perlen an.",
        objs: &[
            Obj::Gather { node: NodeKind::GiantClam, count: 6, label: "Riesenmuscheln geöffnet" },
            Obj::Kill { enemies: &[TideWraith], count: 5, label: "Gezeitengeister vertrieben" },
        ],
        area: area(-975.0, -116.0, 24.0),
        ..q(Q::PearlDiver, "Graue Perlen", 51, Tide, Npc::Tjalf, Npc::Tjalf)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1150, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::OffHand]),
        text: "Korallenstahl ist gut. Aber für die Schilde, die hier draußen etwas taugen sollen, brauche ich Panzerplatten. Die besten wachsen auf den Panzerschildkröten am Tanggrund, südlich der Stadt.\n\nSie sind langsam und friedlich – bis man ihnen an den Panzer will. Dann sind sie langsam und sehr unfriedlich. Fünf Platten.",
        summary: "Bringt Bosco 5 Panzerplatten von den Panzerschildkröten am Tanggrund südlich von Flutwacht.",
        progress: "Ihr Biss bricht Knochen. Haltet die Hände fern vom Kopf.",
        complete: "Seht Euch die Maserung an! Härter als Eichenholz, leichter als Eisen. Daraus wird etwas. Und das hier – das ist schon etwas. Sucht Euch aus.",
        objs: &[Obj::Collect { key: "q_turtleplate", name: "Panzerplatte", glyph: Glyph::Shield, count: 5, from: &[SeaTurtle], chance: 0.65 }],
        area: area(-930.0, 100.0, 26.0),
        ..q(Q::TurtlePlates, "Panzer für Flutwacht", 51, Tide, Npc::Bosco, Npc::Bosco)
    },
    QuestDef {
        prereq: &[Q::PearlDiver], story: true, gold: 1250, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Legs]),
        text: "Am Wrackfriedhof, südöstlich der Stadt, liegen die Schiffe, die die Flut nicht mehr hergab. Und seit die Perlen grau sind, stehen ihre Mannschaften wieder auf. Ertrunkene Ritter, in Rüstungen voller Tang, marschieren in Reihen über den Strand.\n\nAngeführt werden sie von Kapitän Ahlgren. Ich kannte ihn. Er war ein guter Mann. Jetzt ist er nur noch nass und wütend. Brecht seine Mannschaft und bringt ihn zur Ruhe.",
        summary: "Erschlagt 8 Ertrunkene Ritter am Wrackfriedhof und stellt Kapitän Ahlgren.",
        progress: "Sie marschieren im Takt der Wellen. Wartet, bis die Welle bricht – dann greift an.",
        complete: "Ahlgren hat etwas gesagt, bevor er fiel? „Sie ruft uns.“ Wer ruft sie? … Ich fürchte, ich weiß es. Draußen in der Lagune, wo die alte Hochstadt versank, betet eine Priesterin seit hundert Jahren zur Flut. Und die Flut hat angefangen zu antworten.",
        objs: &[
            Obj::Kill { enemies: &[DrownedKnight], count: 8, label: "Ertrunkene Ritter erschlagen" },
            Obj::Hunt { en: DrownedKnight, name: "Kapitän Ahlgren", x: -835.0, z: 55.0, label: "Kapitän Ahlgren zur Ruhe gebracht" },
        ],
        area: area(-848.0, 52.0, 22.0),
        ..q(Q::WreckYard, "Die Mannschaft der Toten", 51, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::WreckYard], story: true, gold: 1250, xp_mult: 0.45, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Neck]),
        text: "In den Korallengärten haben Korallenhexen Altäre errichtet – Säulen aus lebender Koralle, um die sie tanzen, wenn die Flut kommt. Sie beten zur selben Priesterin wie die Toten am Strand.\n\nZerschlagt drei ihrer Altäre und erschlagt vier Hexen. Wenn ihr Gebet verstummt, wird die Priesterin es spüren. Und vielleicht hört die Flut dann auf zu steigen.",
        summary: "Zerschlagt 3 Korallenaltäre und erschlagt 4 Korallenhexen in den Korallengärten.",
        progress: "Die Koralle wächst nach, wenn man sie nur bricht. Zerschlagt sie ganz.",
        complete: "Die Flut ist heute Nacht nicht gestiegen. Zum ersten Mal seit einem Mond. Aber Tjalf hat draußen etwas gesehen, über dem Gezeitenthron im Norden: einen Hals, so lang wie ein Mast, und zwei Augen, so grün wie die Lagune.",
        objs: &[
            Obj::Use { x: -985.0, z: -120.0, verb: "Altar zerschlagen", label: "Erster Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Use { x: -960.0, z: -112.0, verb: "Altar zerschlagen", label: "Zweiter Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Use { x: -980.0, z: -95.0, verb: "Altar zerschlagen", label: "Dritter Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Kill { enemies: &[CoralWitch], count: 4, label: "Korallenhexen erschlagen" },
        ],
        area: area(-978.0, -108.0, 22.0),
        ..q(Q::CoralCircle, "Der Korallenzirkel", 52, Tide, Npc::Tjalf, Npc::Tjalf)
    },
    QuestDef {
        prereq: &[Q::CoralCircle], story: true, gold: 1300, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Der Gezeitenthron ist ein Felsen im Nordwesten, wo die Wellen höher schlagen als irgendwo sonst. Dort liegt das Nest von Nerathis, der Gezeitenschlange. Sie war immer da – ein Schatten im Wasser, den man grüßte und mied.\n\nAber jetzt bewachen Ertrunkene und Tiefenaale den Weg zum Thron, als wäre sie ihre Königin. Schlagt einen Weg frei: sechs Aale, vier Ritter. Dann sehen wir, was sie dort oben tut.",
        summary: "Erschlagt 6 Tiefenaale und 4 Ertrunkene Ritter auf dem Weg zum Gezeitenthron.",
        progress: "Die Aale leuchten, kurz bevor sie zubeißen. Achtet auf das Licht.",
        complete: "Ihr habt sie gesehen? Sie liegt um den Thron geringelt und trinkt das Licht aus dem Wasser, wie die Perlen. Nerathis war nie böse. Sie war hungrig. Und jetzt füttert sie etwas mit Dunkelheit, bis sie platzt.",
        objs: &[
            Obj::Kill { enemies: &[DeepEel], count: 6, label: "Tiefenaale erschlagen" },
            Obj::Kill { enemies: &[DrownedKnight], count: 4, label: "Ertrunkene Ritter erschlagen" },
        ],
        area: area(-1030.0, -30.0, 24.0),
        ..q(Q::ThroneOfTides, "Der Weg zum Gezeitenthron", 52, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ThroneOfTides], story: true, gold: 6500, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Nerathis. Die Gezeitenschlange. Sie liegt auf dem Gezeitenthron und ruft die Flut, und die Flut gehorcht ihr. Wenn sie weiter so trinkt, versinkt Flutwacht wie die Hochstadt vor hundert Jahren.\n\nIhr Atem ist eine Sturmflut, und aus dem Wasser kommen ihre Aale, wenn sie ruft. Geht nicht allein. Und wenn sie fällt … sagt ihr, dass es mir leid tut. Sie hat unsere Boote hundert Jahre lang in Ruhe gelassen.",
        summary: "Bezwingt Nerathis, die Gezeitenschlange, auf dem Gezeitenthron.",
        progress: "Das Wasser zieht sich zurück. Das tut es nur, bevor es zurückkommt.",
        complete: "Die Flut fällt. Zum ersten Mal seit Wochen sehen wir den alten Hafen wieder. Und die Perlen – Tjalf sagt, die neuen leuchten wieder, schwach, aber sie leuchten.\n\nIn Nerathis' Nest lag das hier: ein Knochensplitter, so groß wie ein Arm, mit Runen bedeckt. Nicht von hier. Von Norden, aus dem Riesengrab. Dort, wo die Dämmerung herkommt, sagen die Fischer. Ihr solltet nach Riesenwacht.",
        objs: &[Obj::Kill { enemies: &[Nerathis], count: 1, label: "Nerathis bezwungen" }],
        area: area(-1030.0, -72.0, 22.0),
        ..q(Q::Nerathis, "Die Gezeitenschlange", 53, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1700, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::OffHand, Slot::Chest, Slot::Trinket]),
        text: "Am Tanggrund lebt eine Schildkröte, die älter ist als Flutwacht. Die Fischer nennen sie Altpanzer. Auf ihrem Rücken wächst ein ganzer Korallengarten, und ihr Panzer hat Harpunen aus drei Jahrhunderten abprallen lassen.\n\nIch will diesen Panzer. Nicht aus Gier – na gut, ein wenig aus Gier. Aber ein Schild daraus würde einen Drachen aufhalten.",
        summary: "Erlegt Altpanzer, die uralte Schildkröte am Tanggrund.",
        progress: "Sie bebt den Boden, wenn sie sich aufrichtet. Springt.",
        complete: "Seht Euch das an. Drei Jahrhunderte Narben, und kein einziger Riss. Gebt mir einen Monat, dann ist das der beste Schild der Mark. Bis dahin: nehmt das.",
        objs: &[Obj::Kill { enemies: &[Altpanzer], count: 1, label: "Altpanzer erlegt" }],
        area: area(-948.0, 118.0, 18.0),
        ..q(Q::Altpanzer, "Der älteste Panzer", 52, Tide, Npc::Bosco, Npc::Bosco)
    },
    QuestDef {
        prereq: &[Q::SharkSoup], gold: 1700, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::Ring, Slot::Feet]),
        text: "Am Ufer der Lagune jagt ein Hai, der keine Flossen mehr braucht, um gefürchtet zu sein. Die Fischer nennen ihn den Kiefer der Tiefe. Er hat drei Boote gefressen, einen Steg und, wie man hört, einen Anker.\n\nWenn Ihr ihn erlegt, mache ich die größte Suppe, die Flutwacht je gesehen hat. Und Ihr bekommt den ersten Teller.",
        summary: "Erlegt den Kiefer der Tiefe am Südufer der Lagune.",
        progress: "Er riecht Euch, lange bevor Ihr ihn seht.",
        complete: "Der Kiefer der Tiefe! Die ganze Stadt wird kommen. Ich brauche einen größeren Topf. Und Ihr – Ihr bekommt das hier. Und den ersten Teller, versprochen ist versprochen.",
        objs: &[Obj::Kill { enemies: &[Tiefenkiefer], count: 1, label: "Kiefer der Tiefe erlegt" }],
        area: area(-936.0, 60.0, 18.0),
        ..q(Q::Tiefenkiefer, "Der Kiefer der Tiefe", 53, Tide, Npc::Perla, Npc::Perla)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1600, xp_mult: 1.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Die „Seufzerin“ liegt östlich von hier, halb im Sand des Wrackfriedhofs. Bei jeder Flut seufzt sie, und wer nah genug geht, hört drinnen Stimmen.\n\nIhr Bootsmann Brackwasser hält das Deck, die Seufzerin selbst singt im Laderaum. Und unter dem Rumpf schwimmt etwas, das die Fischer Tiefenmaul nennen. Ich gehe nicht allein hinein. Ihr solltet es auch nicht.",
        summary: "Bezwingt Tiefenmaul im Wrack der Seufzerin.",
        progress: "Das Seufzen wird lauter, je tiefer man kommt.",
        complete: "Ihr seid zurück, und das Wrack ist still. Zum ersten Mal seit hundert Jahren. Die Fischer werden es nicht glauben. Ich glaube es kaum selbst.",
        objs: &[Obj::Kill { enemies: &[Tiefenmaul], count: 1, label: "Tiefenmaul bezwungen" }],
        ..q(Q::SighingWreck, "Das Seufzen im Rumpf", 52, Tide, Npc::Rike, Npc::Rike)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1800, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Shoulders, Slot::Hands]),
        text: "Die Hochstadt versank in einer Nacht. Ihr König, Nerath, weigerte sich, sie zu verlassen – und so sitzt er noch heute auf seinem Thron, tief unter der Lagune, und regiert über Tang und Tote.\n\nDer Korallenwächter hält das Tor, Hohepriesterin Thalassa den Tempel. Bringt mir Kunde vom König. Und wenn es geht: seine Krone.",
        summary: "Bezwingt König Nerath in der Versunkenen Hochstadt.",
        progress: "Die Hochstadt ist schön, selbst jetzt. Lasst Euch nicht davon ablenken.",
        complete: "Seine Krone … aus Perlmutt und Korallengold. Hundert Jahre unter Wasser, und sie glänzt noch. Ich werde sie studieren. Und vielleicht erfahren, warum er geblieben ist.",
        objs: &[Obj::Kill { enemies: &[Nerath], count: 1, label: "König Nerath bezwungen" }],
        ..q(Q::SunkenKing, "Der König unter der Lagune", 53, Tide, Npc::Delmar, Npc::Delmar)
    },
    QuestDef {
        prereq: &[Q::Nerathis], story: true, gold: 700, xp_mult: 0.25,
        text: "Der Runenknochen aus Nerathis' Nest stammt aus dem Riesengrab, im Norden der Mark. Dort liegt ein Titan begraben, so groß, dass seine Rippen Berge sind. Und dort hält Knochenwächter Hagen mit seinen Leuten die Stadt Riesenwacht.\n\nNehmt die Straße nach Norden, durch den Rippenpass. Zeigt Hagen den Knochen. Wenn jemand weiß, wer die Dämmerung ruft, dann er.",
        summary: "Reist nach Norden durch den Rippenpass nach Riesenwacht und sprecht mit Knochenwächter Hagen.",
        progress: "",
        complete: "Ein Runenknochen. Von hier, ja. Vom Titanen selbst. Jemand hat ihn aus seinem Leib gebrochen und ins Meer getragen. Das ist nicht nur Grabschändung, Glutgeweckter. Das ist ein Weckruf. Willkommen in Riesenwacht.",
        objs: &[Obj::Talk { npc: Npc::Hagen, label: "Mit Knochenwächter Hagen gesprochen" }],
        area: area(-895.0, -282.0, 12.0),
        ..q(Q::ToGebeinwacht, "Runen aus dem Norden", 53, Tide, Npc::Maris, Npc::Hagen)
    },
    // ==================================================================== Titanengrab (53–56)
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1250, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Shoulders]),
        text: "Der Rippenpass ist der einzige Weg zwischen Flutwacht und hier. Meine Schlitten fahren ihn jeden Tag. Fuhren, sollte ich sagen. Die Steinböcke stürzen sich von den Rippen auf alles, was sich bewegt, und die Aaskrähen picken, was übrig bleibt.\n\nSechs Böcke, fünf Krähen. Dann fahre ich wieder.",
        summary: "Erlegt 6 Klippensteinböcke und 5 Aaskrähen im Rippenpass südlich von Riesenwacht.",
        progress: "Die Böcke springen von oben. Schaut nach oben.",
        complete: "Der Pass ist frei! Meine Hunde heulen vor Freude. Oder vor Hunger. Bei Hunden weiß man das nie so genau.",
        objs: &[
            Obj::Kill { enemies: &[CliffIbex], count: 6, label: "Klippensteinböcke erlegt" },
            Obj::Kill { enemies: &[CarrionCrow], count: 5, label: "Aaskrähen erlegt" },
        ],
        area: area(-880.0, -196.0, 30.0),
        ..q(Q::RibPass, "Der Rippenpass", 53, Titan, Npc::Oskar, Npc::Oskar)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], story: true, gold: 1300, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "Westlich der Stadt liegt das Feld der Gefallenen. Dort starben die Krieger, die den Titanen einst zu Fall brachten, und dort begruben sie sich selbst, in seinen Schatten. Tausend Jahre lagen sie still.\n\nSeit die Runenknochen gestohlen werden, stehen sie auf. Titanenknechte, mit ihren Grabwölfen. Legt acht von ihnen zurück ins Grab, und fünf ihrer Wölfe. Sie haben es verdient, zu ruhen.",
        summary: "Legt 8 Titanenknechte und 5 Grabwölfe auf dem Feld der Gefallenen zur Ruhe.",
        progress: "Sie kämpfen wie Krieger. Sie waren Krieger.",
        complete: "Danke. Sie liegen wieder. Aber nicht für lange, fürchte ich. Irgendjemand ruft sie – mit den Runen, die er aus dem Titanen bricht. Thyra liest die Runen. Fragt sie.",
        objs: &[
            Obj::Kill { enemies: &[BoneWarrior], count: 8, label: "Titanenknechte zur Ruhe gelegt" },
            Obj::Kill { enemies: &[GraveWolf], count: 5, label: "Grabwölfe erlegt" },
        ],
        area: area(-968.0, -238.0, 24.0),
        ..q(Q::FallenField, "Das Feld der Gefallenen", 54, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], story: true, gold: 1300, xp_mult: 0.45, reward: Reward::Choice(&[Slot::OffHand, Slot::Neck, Slot::Trinket]),
        text: "Die Runen auf den Knochen sind keine Inschriften. Sie sind Ketten. Die Krieger, die den Titanen fällten, haben ihn nicht getötet – sie haben ihn gefesselt. Mit Runen, eingeschnitten in seine eigenen Knochen.\n\nAuf dem Feld der Gefallenen liegen noch Runenknochen verstreut. Bringt mir sechs. Und zeichnet die Rune am großen Wirbel ab, westlich der Stadt. Ich muss wissen, wie viele Ketten noch halten.",
        summary: "Sammelt 6 Runenknochen auf dem Feld der Gefallenen und zeichnet die Rune am großen Wirbel ab.",
        progress: "Die Runen glühen, wenn man sie berührt. Das sollten sie nicht.",
        complete: "Sechs Knochen, sechs gebrochene Ketten. Und am Wirbel … die Hauptkette. Sie hält noch. Aber sie ist dünn wie ein Faden. Wenn sie reißt, erwacht der Titan. Und wer ihn weckt, hat ihn an der Leine.",
        objs: &[
            Obj::Gather { node: NodeKind::RuneBone, count: 6, label: "Runenknochen gesammelt" },
            Obj::Use { x: -950.0, z: -225.0, verb: "Rune abzeichnen", label: "Rune am großen Wirbel abgezeichnet", look: SpotLook::RuneStone },
        ],
        area: area(-962.0, -240.0, 24.0),
        ..q(Q::RuneReader, "Ketten aus Knochen", 54, Titan, Npc::Thyra, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1250, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Titanenbein ist hart, aber zu schwer für eine Klinge. Mammutelfenbein dagegen – leicht, zäh, und es nimmt das Herzfeuer an wie kein anderes Material.\n\nIn der Mammutsenke im Südosten weiden die Knochenmammuts. Halb Tier, halb Skelett, und ganz schlechte Laune. Bringt mir vier Stoßzähne.",
        summary: "Bringt Brunna 4 Mammutelfenbeine aus der Mammutsenke südöstlich von Riesenwacht.",
        progress: "Sie trampeln. Steht nie vor einem Mammut. Nie.",
        complete: "Seht Ihr den Glanz? Daraus werden Klingen, die im Herzfeuer singen. Die erste gehört Euch, sobald sie fertig ist. Bis dahin – nehmt das hier.",
        objs: &[Obj::Collect { key: "q_ivory", name: "Mammutelfenbein", glyph: Glyph::Bone, count: 4, from: &[BoneMammoth], chance: 0.6 }],
        area: area(-850.0, -360.0, 26.0),
        ..q(Q::MammothIvory, "Elfenbein für die Esse", 54, Titan, Npc::Brunna, Npc::Brunna)
    },
    QuestDef {
        prereq: &[Q::RuneReader, Q::FallenField], story: true, gold: 1400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Ich weiß jetzt, wer die Ketten bricht. Auf dem Schädelberg, westlich von hier, stehen Knochenrufer – Schamanen, die die Toten rufen und mit ihnen die Runen aus dem Titanen brechen. Sie tragen Masken aus Schädeln und singen dabei.\n\nBrecht ihren Gesang: vier Rufer, fünf ihrer Knechte. Und seid schnell. Jede Rune, die sie lösen, ist eine Kette weniger.",
        summary: "Erschlagt 4 Knochenrufer und 5 Titanenknechte am Schädelberg westlich von Riesenwacht.",
        progress: "Unterbrecht ihren Gesang. Sie heilen sich, solange sie singen.",
        complete: "Sie haben gesungen, bis zum Schluss? „Die Königin will den Titan.“ … Die Königin. Hagen hat dieses Wort schon einmal gehört – von den Händlern aus dem Süden, aus dem Zwielichtreich. Aber erst muss das Herz des Titanen geschützt werden.",
        objs: &[
            Obj::Kill { enemies: &[BoneShaman], count: 4, label: "Knochenrufer erschlagen" },
            Obj::Kill { enemies: &[BoneWarrior], count: 5, label: "Titanenknechte erschlagen" },
        ],
        area: area(-1008.0, -342.0, 22.0),
        ..q(Q::BoneCallers, "Die Knochenrufer", 55, Titan, Npc::Thyra, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::BoneCallers], story: true, gold: 1400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Feet, Slot::OffHand]),
        text: "Am Titanenherz im Südwesten, wo die Rippen des Riesen sich über einer Spalte schließen, stehen die Titanenwächter. Steinerne Krieger, die die Fesselnden einst zurückließen. Sie haben nie jemanden durchgelassen.\n\nJetzt kämpfen Steinriesen gegen sie. Und die Wächter verlieren. Helft ihnen nicht – das können sie nicht verstehen. Aber erschlagt die Riesen, bevor sie das Herz erreichen. Und wenn die Wächter Euch angreifen … nun. Zwei von ihnen halten wir aus.",
        summary: "Erschlagt 2 Steinriesen und 2 Titanenwächter am Titanenherz.",
        progress: "Das Herz schlägt. Ihr hört es in den Füßen.",
        complete: "Die Riesen sind fort, das Herz schlägt weiter. Und Ihr habt es gesehen, nicht wahr? Wie hell es glüht. Heller als gestern. Der Titan träumt. Und in seinem Traum ruft er nach dem, der ihn zuerst fällte: Ymrok der Ungebrochene, sein Wächter, ist erwacht.",
        objs: &[
            Obj::Kill { enemies: &[StoneGiant], count: 2, label: "Steinriesen erschlagen" },
            Obj::Kill { enemies: &[TitanSentinel], count: 2, label: "Titanenwächter erschlagen" },
        ],
        area: area(-952.0, -382.0, 22.0),
        ..q(Q::HeartWatch, "Wacht am Titanenherz", 55, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1800, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "In der Mammutsenke zieht ein Riese seine Bahn, so alt und so groß, dass man ihn für einen Hügel hält, bis er sich bewegt. Wir nennen ihn den Alten Wanderer. Er war schon alt, als der Titan fiel.\n\nNormalerweise tut er niemandem etwas. Aber seit die Toten aufstehen, ist er wütend. Er hat zwei Schlitten zertreten und mein Schild über der Tür. Erlegt ihn, bevor er die Stadt erreicht. Es tut mir leid um ihn.",
        summary: "Erlegt den Alten Wanderer in der Mammutsenke.",
        progress: "Wenn er stampft, bebt der Boden bis hierher.",
        complete: "Er ist gefallen … Ich habe mein Leben lang zugesehen, wie er zieht. Hier, nehmt das. Und trinkt einen auf ihn, ja? Auf den Alten Wanderer.",
        objs: &[Obj::Kill { enemies: &[AlterWanderer], count: 1, label: "Alter Wanderer erlegt" }],
        area: area(-850.0, -330.0, 18.0),
        ..q(Q::AlterWanderer, "Der Alte Wanderer", 55, Titan, Npc::Grimwald, Npc::Grimwald)
    },
    QuestDef {
        prereq: &[Q::HeartWatch], story: true, gold: 7000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Ymrok der Ungebrochene. Der Wächter, den die Fesselnden aus dem Stein des Titanen selbst schlugen, damit er ihn bewache. Tausend Jahre stand er still am Feld der Gefallenen, westlich der Stadt.\n\nJetzt geht er. Er reißt Runenknochen aus dem Boden und bringt sie zum Herzen, als wollte er seinen Herrn wecken – oder als hätte ihm jemand gesagt, das sei seine Pflicht. Er ist aus Titanenstein. Er bricht nicht leicht. Aber er bricht.",
        summary: "Bezwingt Ymrok den Ungebrochenen westlich von Riesenwacht.",
        progress: "Sein Schritt ist ein Erdbeben. Steht nicht im Weg.",
        complete: "Ungebrochen – bis heute. In seiner Brust lag das hier: ein Splitter aus schwarzem Glas, kalt wie Mondlicht. Nicht aus dem Titanen. Nicht aus der Mark. Thyra sagt, er stammt aus dem Süden, aus dem Zwielichtreich. Wer immer Ymrok befohlen hat, sitzt dort. Geht nach Abendglut. Lichthüterin Elowen wartet.",
        objs: &[Obj::Kill { enemies: &[Ymrok], count: 1, label: "Ymrok bezwungen" }],
        area: area(-1005.0, -268.0, 22.0),
        ..q(Q::Ymrok, "Der Ungebrochene", 56, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1800, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Legs]),
        text: "Im Schädelberg haben die Krieger des Titanen ihre Toten bestattet, Halle um Halle. Die Grabmutter wacht dort und singt ihnen Wiegenlieder, Grabwächter Garrak hält den Eingang.\n\nAber tief unten, in der letzten Halle, liegt Rippenbrecher – ein Mammut, so groß wie ein Haus, das die Krieger mit ihren Toten begruben. Es ist aufgestanden. Bringt es zurück in sein Grab.",
        summary: "Bezwingt Rippenbrecher in den Schädelhallen.",
        progress: "Die Wiegenlieder hallen bis zum Eingang.",
        complete: "Rippenbrecher liegt wieder? Dann schlafen die Hallen. Danke. Und – Ihr habt nichts mitgenommen, oder? Gut. Fast nichts ist auch gut.",
        objs: &[Obj::Kill { enemies: &[Rippenbrecher], count: 1, label: "Rippenbrecher bezwungen" }],
        ..q(Q::SkullHalls, "Die Halle der Schädel", 55, Titan, Npc::Bjarki, Npc::Bjarki)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 2000, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Hands]),
        text: "Im Titanenherz schläft Orgrom. Er ist kein Wächter und kein Diener. Er ist das, was der Titan träumt, wenn er wütend ist. Wenn Orgrom erwacht, erwacht der Titan mit ihm.\n\nDer Herzwächter hält die Kammern, Glutader brennt in den Adern. Wir müssen hinein, bevor Orgrom ganz wach ist. Mit einer Gruppe. Mit der besten, die Ihr findet.",
        summary: "Bezwingt Orgrom, den Schlafenden Titan, im Titanenherz.",
        progress: "Spürt Ihr das Beben? Er dreht sich im Schlaf.",
        complete: "Orgrom ist gefallen, und das Herz schlägt ruhiger. Der Titan schläft wieder – tief. Ich habe nie geglaubt, dass das jemand schafft. Ich glaube es immer noch nicht ganz.",
        objs: &[Obj::Kill { enemies: &[Orgrom], count: 1, label: "Orgrom bezwungen" }],
        ..q(Q::TitanHeart, "Das schlafende Herz", 56, Titan, Npc::Ragna, Npc::Ragna)
    },
    QuestDef {
        prereq: &[Q::Ymrok], story: true, gold: 800, xp_mult: 0.25,
        text: "Der schwarze Glassplitter aus Ymroks Brust ist Dämmerglas. Es wird im Süden geschliffen, im Zwielichtreich, wo die Sonne nie ganz auf- und nie ganz untergeht. Dort, in Abendglut, hütet Elowen das letzte Licht der Mark.\n\nFolgt der Straße nach Süden, an Flutwacht vorbei, bis die Bäume silbern werden. Zeigt Elowen den Splitter. Sie wird wissen, wer ihn geschliffen hat. Ich fürchte, sie weiß es schon lange.",
        summary: "Reist nach Süden nach Abendglut und sprecht mit Lichthüterin Elowen.",
        progress: "",
        complete: "Dämmerglas. Aus der Krone. … Setzt Euch, Glutgeweckter. Es ist eine lange Geschichte, und sie endet nicht gut. Noch nicht. Willkommen in Abendglut.",
        objs: &[Obj::Talk { npc: Npc::Elowen, label: "Mit Lichthüterin Elowen gesprochen" }],
        area: area(-895.0, 272.0, 12.0),
        ..q(Q::ToLetztlicht, "Glas aus dem Süden", 56, Titan, Npc::Hagen, Npc::Elowen)
    },
    // ==================================================================== Dämmerreich (56–60)
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1350, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Die Schattenfüchse östlich der Stadt sind keine gewöhnlichen Füchse. Sie fressen Licht. Laternen, Kerzen, Glühwürmchen. Gestern einen Leuchtturmwärter – na gut, seine Laterne. Er ist noch ein wenig verwirrt.\n\nSechs Füchse. Dann haben wir hier wieder Licht am Wegrand.",
        summary: "Erlegt 6 Schattenfüchse östlich von Abendglut.",
        progress: "Sie springen aus dem Schatten. Bleibt im Licht, wo es eins gibt.",
        complete: "Die Laternen brennen wieder bis zum Hain. Danke. Und falls Ihr den Leuchtturmwärter seht: Sagt ihm, er kann jetzt aufhören, sich unter dem Bett zu verstecken.",
        objs: &[Obj::Kill { enemies: &[ShadowFox], count: 6, label: "Schattenfüchse erlegt" }],
        area: area(-860.0, 200.0, 22.0),
        ..q(Q::ShadowFoxes, "Füchse im Zwielicht", 56, Dusk, Npc::Corvin, Npc::Corvin)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1350, xp_mult: 0.4, reward: Reward::Potions(10),
        text: "Mondwein braucht Glimmstaub, sonst ist es nur Wein. Und Glimmstaub gibt es nur von den Glimmfliegen im Glimmergrund, südöstlich von hier. Riesige Dinger, mit Flügeln wie Laternenschirme.\n\nSie sind nicht böse. Nur ein wenig … elektrisch, wenn man sie anfasst. Bringt mir sechs Handvoll.",
        summary: "Bringt Liora 6 Handvoll Glimmstaub von den Glimmfliegen im Glimmergrund südöstlich von Abendglut.",
        progress: "Der Staub kribbelt. Das ist normal. Glaube ich.",
        complete: "Seht, wie er funkelt! Daraus mache ich Mondwein für den ganzen Winter. Ihr bekommt die erste Flasche – und das hier für unterwegs.",
        objs: &[Obj::Collect { key: "q_glimmer", name: "Glimmstaub", glyph: Glyph::Star, count: 6, from: &[GloomMoth], chance: 0.7 }],
        area: area(-845.0, 350.0, 24.0),
        ..q(Q::GlimmerDust, "Staub für den Mondwein", 57, Dusk, Npc::Liora, Npc::Liora)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], story: true, gold: 1400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Chest, Slot::Head, Slot::Shoulders]),
        text: "Vor hundert Jahren ging die Sonne hier noch auf. Dann kam Nyxara aus dem Osten, mit einer Krone aus Dämmerglas, und nahm den Morgen. Nicht für sich – für ihre Krone. Jeder Sonnenaufgang, den die Mark verliert, macht sie stärker.\n\nIm Silberhain, westlich der Stadt, hüteten die Dryaden das letzte Morgenlicht. Jetzt dienen sie ihr. Mit ihren Hirschen, deren Geweihe im Dunkeln leuchten. Brecht ihre Wacht: fünf Hirsche, drei Dryaden. Ich muss wissen, was sie dort bewachen.",
        summary: "Erlegt 5 Dämmerhirsche und 3 Zwielichtdryaden im Silberhain westlich von Abendglut.",
        progress: "Die Dryaden heilen ihre Hirsche. Stört ihre Lieder.",
        complete: "Sie bewachen nichts mehr. Das Licht im Hain ist fort – Nyxara hat es geholt, vor langer Zeit. Die Dryaden wussten es nicht. Sie haben einen leeren Schrein bewacht, hundert Jahre lang. … Aber im Mondsee blühen noch die Mondblüten. Wenn es irgendwo noch Licht gibt, dann dort.",
        objs: &[
            Obj::Kill { enemies: &[DuskStag], count: 5, label: "Dämmerhirsche erlegt" },
            Obj::Kill { enemies: &[TwilightDryad], count: 3, label: "Zwielichtdryaden erlegt" },
        ],
        area: area(-953.0, 207.0, 22.0),
        ..q(Q::SilverGrove, "Der leere Schrein", 57, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::SilverGrove], story: true, gold: 1450, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::OffHand]),
        text: "Die Mondblüten am Ufer des Mondsees öffnen sich nur in der Dämmerung – und seit hundert Jahren ist immer Dämmerung. Darum blühen sie so prächtig. Und darum halten sie das letzte Licht.\n\nPflückt sechs. Und legt eine an den alten Lichtstein am Ufer. Wenn das Licht noch lebt, wird der Stein es zeigen.",
        summary: "Pflückt 6 Mondblüten am Mondsee und legt eine an den Lichtstein am Ufer.",
        progress: "Pflückt sie vorsichtig. Sie verblassen, wenn man sie drückt.",
        complete: "Der Stein hat geleuchtet? Dann lebt das Licht noch. Schwach, aber es lebt. Und wo Licht ist, kann der Morgen zurückkehren. Nyxara weiß das auch. Darum hat sie ihre Wisps auf den See geschickt.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonPetal, count: 6, label: "Mondblüten gepflückt" },
            Obj::Use { x: -912.0, z: 340.0, verb: "Mondblüte anlegen", label: "Mondblüte an den Lichtstein gelegt", look: SpotLook::FallenSpark },
        ],
        area: area(-918.0, 350.0, 18.0),
        ..q(Q::MoonBlossoms, "Mondblüten", 58, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1400, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Mondsilber schmiedet man nicht mit Kohle, sondern mit Mondseide als Bindung. Und Mondseide spinnen nur die Netzweberinnen in der Netzklamm, westlich von hier.\n\nSie sind groß. Sehr groß. Und ihre Netze sind stark genug, einen Ochsen zu halten. Bringt mir sechs Spulen, und ich mache Euch eine Rüstung, durch die keine Klinge kommt.",
        summary: "Bringt Taren 6 Spulen Mondseide von den Netzweberinnen in der Netzklamm.",
        progress: "Wenn Ihr klebt, schneidet nicht. Brennt.",
        complete: "Sechs Spulen! Fein wie Mondlicht, zäh wie Stahl. Ich fange heute Nacht an. Und bis dahin – hier, das ist schon fertig.",
        objs: &[Obj::Collect { key: "q_moonsilk", name: "Mondseide", glyph: Glyph::Web, count: 6, from: &[WebWeaver], chance: 0.65 }],
        area: area(-1000.0, 290.0, 22.0),
        ..q(Q::MoonSilk, "Mondseide", 58, Dusk, Npc::Taren, Npc::Taren)
    },
    QuestDef {
        prereq: &[Q::SilverGrove], story: true, gold: 1450, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::MainHand]),
        text: "Der Dämmerturm, nordwestlich von hier, wirft keinen Schatten. Er ist selbst einer. Dort läutet Turmherrin Vesper jeden Abend die Glocke, und jeden Abend wird es ein wenig dunkler.\n\nVor seinem Tor stehen Dämmerritter und Pirscher. Ich will wissen, wie viele es sind und wer sie führt. Brecht ihre Wache: fünf Ritter, vier Pirscher. Wer fällt, erzählt mir nichts. Wer flieht, erzählt Vesper alles. Also: niemand flieht.",
        summary: "Erschlagt 5 Dämmerritter und 4 Dämmerpirscher vor dem Dämmerturm.",
        progress: "Die Pirscher kommen von hinten. Immer von hinten.",
        complete: "Neun. Und keiner ist entkommen. Gut. In der Tasche eines Ritters: ein Befehl, mit dem Siegel der Krone. „Haltet das Mondlicht fern vom See.“ Sie fürchtet das Licht im See. Das ist das Beste, was ich seit hundert Jahren gehört habe.",
        objs: &[
            Obj::Kill { enemies: &[DuskKnight], count: 5, label: "Dämmerritter erschlagen" },
            Obj::Kill { enemies: &[DuskStalker], count: 4, label: "Dämmerpirscher erschlagen" },
        ],
        area: area(-1010.0, 186.0, 20.0),
        ..q(Q::TowerWatch, "Wache vor dem Turm", 58, Dusk, Npc::Corvin, Npc::Corvin)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1900, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::Head, Slot::Trinket, Slot::Feet]),
        text: "Im Silberhain zieht ein Hirsch, dessen Geweih leuchtet wie der Vollmond. Silbergeweih. Er war der Hüter des Hains, bevor die Dämmerung kam. Jetzt führt er Nyxaras Herden.\n\nMeine Kutsche fährt nicht mehr durch den Hain, seit er zwei meiner Laternen mit dem Geweih zerschmettert hat. Er ist schön. Und er muss fallen.",
        summary: "Erlegt Silbergeweih im Silberhain.",
        progress: "Sein Geweih blendet. Schaut auf seine Hufe.",
        complete: "Das Geweih leuchtet noch. Ich hänge es an meine Kutsche. Dann brauche ich keine Laternen mehr. Danke, und nehmt das.",
        objs: &[Obj::Kill { enemies: &[Silbergeweih], count: 1, label: "Silbergeweih erlegt" }],
        area: area(-960.0, 190.0, 18.0),
        ..q(Q::Silbergeweih, "Silbergeweih", 58, Dusk, Npc::Selma, Npc::Selma)
    },
    QuestDef {
        prereq: &[Q::MoonSilk], gold: 2000, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "Die Netzweberinnen haben eine Mutter. Sie sitzt im tiefsten Teil der Netzklamm, in einem Netz, das von Wand zu Wand reicht, und sie ist größer als ein Haus.\n\nIhre Seide ist die feinste der Welt. Ihr Gift auch. Wenn Ihr sie erlegt, schmiede ich Euch eine Klinge, die Mondlicht schneidet.",
        summary: "Erlegt die Mutter der Netze in der Netzklamm.",
        progress: "Ihre Kinder kommen, wenn sie ruft. Und sie ruft oft.",
        complete: "Ihr habt sie! Und ihre Seide … seht, wie sie fällt. Wie Wasser. Daraus wird Euer Meisterstück. Und das hier – nehmt es, solange Ihr wartet.",
        objs: &[Obj::Kill { enemies: &[NetzMutter], count: 1, label: "Mutter der Netze erlegt" }],
        area: area(-1010.0, 298.0, 18.0),
        ..q(Q::NetzMutter, "Die Mutter der Netze", 59, Dusk, Npc::Taren, Npc::Taren)
    },
    QuestDef {
        prereq: &[Q::MoonBlossoms, Q::TowerWatch], story: true, gold: 1500, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Nyxara hat ihre Dämmerlichter auf den Mondsee geschickt – kleine Flammen aus Dunkelheit, die das Mondlicht aus dem Wasser trinken. Und mit ihnen eine größere: einen Schemen, der das Licht frisst, das die Mondblüten halten.\n\nWenn sie es ganz trinken, ist das letzte Licht der Mark fort. Löscht sechs Dämmerlichter und den Schemen. Und dann, Glutgeweckter, dann haben wir genug Licht, um zur Krone zu gehen.",
        summary: "Löscht 6 Dämmerlichter am Mondsee und bezwingt den Mondfresser-Schemen.",
        progress: "Sie flackern, wenn sie trinken. Dann sind sie verwundbar.",
        complete: "Das Mondlicht kehrt in den See zurück. Seht Ihr es? Silbern, bis zum Grund. Und am Südufer leuchtet die Krone der Dämmerung, als hätte sie es bemerkt. Sie hat es bemerkt. Sie wird kommen. Oder wir gehen zu ihr.",
        objs: &[
            Obj::Kill { enemies: &[DuskWisp], count: 6, label: "Dämmerlichter gelöscht" },
            Obj::Hunt { en: DuskWisp, name: "Der Mondfresser-Schemen", x: -955.0, z: 332.0, label: "Mondfresser-Schemen bezwungen" },
        ],
        area: area(-960.0, 338.0, 22.0),
        ..q(Q::LastMoonlight, "Das letzte Mondlicht", 59, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::LastMoonlight], story: true, gold: 1600, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Feet]),
        text: "Vor dem Tor der Krone stehen ihre besten Ritter und die Dryaden, die ihren Hof heilen. Und darüber, auf den Zinnen, wacht etwas, das wir seit hundert Jahren nur als Schatten am Himmel kennen: Umbrael, ihr Drache.\n\nBrecht zuerst die Wache am Tor: fünf Ritter, drei Dryaden. Dann wird Umbrael herabkommen. Das will ich. Denn solange er fliegt, kommt niemand in die Krone.",
        summary: "Erschlagt 5 Dämmerritter und 3 Zwielichtdryaden vor der Krone der Dämmerung.",
        progress: "Hört Ihr die Flügel? Er weiß, dass Ihr da seid.",
        complete: "Die Wache ist gebrochen. Und über der Krone kreist er – tiefer jetzt, wütend. Umbrael. Er wird am Mondsee landen, um zu trinken. Dort stellen wir ihn.",
        objs: &[
            Obj::Kill { enemies: &[DuskKnight], count: 5, label: "Dämmerritter erschlagen" },
            Obj::Kill { enemies: &[TwilightDryad], count: 3, label: "Zwielichtdryaden erschlagen" },
        ],
        area: area(-995.0, 345.0, 24.0),
        ..q(Q::CrownGate, "Vor dem Tor der Krone", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::CrownGate], story: true, gold: 8000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Umbrael, der Dämmerdrache. Er war einst ein Drache des Morgens – golden, sagen die Alten. Nyxara hat ihm den Morgen aus dem Herzen genommen, und jetzt ist er so dunkel wie sie.\n\nEr landet am Mondsee, um das Licht aus dem Wasser zu trinken. Dort, und nur dort, kann man ihn stellen. Sein Atem ist Dämmerung, und seine Lichter kommen, wenn er ruft. Sammelt Gefährten. Das ist der Kampf, für den die Mark Euch gerufen hat.",
        summary: "Bezwingt Umbrael, den Dämmerdrachen, am Mondsee.",
        progress: "Er trinkt. Mit jedem Schluck wird er stärker.",
        complete: "Er ist gefallen … und seht, Glutgeweckter. Seine Schuppen. Unter dem Schwarz – Gold. Er war ein Morgendrache, bis zum Schluss. Vielleicht ist er jetzt frei.\n\nDie Krone ist schutzlos. Nyxara sitzt darin, mit ihrem Hof und ihren sechs Wächtern. Das ist kein Weg für einen allein, nicht einmal für Euch. Sammelt die Stärksten. Und dann holen wir uns den Morgen zurück.",
        objs: &[Obj::Kill { enemies: &[Umbrael], count: 1, label: "Umbrael bezwungen" }],
        area: area(-965.0, 340.0, 20.0),
        ..q(Q::Umbrael, "Der Dämmerdrache", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 2200, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Im Dämmerturm läutet Turmherrin Vesper die Abendglocke. Jeder Schlag nimmt der Mark ein wenig Licht. Kastellan Morvel hält das Tor, und in den Gewölben spinnt Nyss.\n\nWenn die Glocke verstummt, bleibt das Licht. Ich bringe Euch bis zum Tor. Den Rest macht Ihr – mit einer Gruppe.",
        summary: "Bezwingt Turmherrin Vesper im Dämmerturm.",
        progress: "Die Glocke schlägt. Zählt mit. Bei dreizehn ist es zu spät.",
        complete: "Die Glocke schweigt. Und der Abend heute … war ein wenig heller. Ihr habt es auch gesehen, oder? Ich bilde mir das nicht ein.",
        objs: &[Obj::Kill { enemies: &[Vesper], count: 1, label: "Turmherrin Vesper bezwungen" }],
        ..q(Q::DuskTower, "Die Abendglocke", 58, Dusk, Npc::Ilvy, Npc::Ilvy)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 2400, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Hands]),
        text: "Im Mondgrab schläft Sorn, der Mondlose – der, der den Mond verschlang, bevor Nyxara die Sonne nahm. Die Priester von Abendglut haben ihn mit dem letzten Mondlicht begraben, das sie hatten: Lunaris.\n\nAber Lunaris wird schwächer, und Sorn wird hungriger. Die Mondwitwe hält Wache, doch sie weint mehr, als sie wacht. Legt Sorn schlafen. Für immer, wenn es geht.",
        summary: "Bezwingt Sorn, den Mondlosen, im Mondgrab.",
        progress: "Wenn Lunaris erlischt, erwacht Sorn. Beeilt Euch.",
        complete: "Sorn ist fort. Lunaris kann ruhen – und ihr Licht kehrt zum Mond zurück. Heute Nacht wird er heller sein als seit hundert Jahren. Schaut hinauf.",
        objs: &[Obj::Kill { enemies: &[Sorn], count: 1, label: "Sorn bezwungen" }],
        ..q(Q::MoonGrave, "Der Mondlose", 60, Dusk, Npc::Mondrik, Npc::Mondrik)
    },
    QuestDef {
        prereq: &[Q::Umbrael], story: true, gold: 12000, xp_mult: 1.0, tier: RewardTier::Epic, rep: 1500, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head, Slot::Trinket]),
        text: "Die Krone der Dämmerung. Torwächter Gramm, die Zwillingsschatten, der Morgenfresser, Hofmagierin Selenne, Dämmerritter Kaelith – und hinter ihnen, auf dem Thron aus Dämmerglas, Nyxara selbst.\n\nSie hat den Morgen gestohlen, und jeden Tag, den sie ihn hält, wird die Mark dunkler. Flutwacht, Riesenwacht, Abendglut: Alle drei Städte schicken ihre Besten. Aber ohne Euch geht keiner hinein. Brecht die Krone. Holt uns den Morgen zurück.",
        summary: "Bezwingt Nyxara, die Dämmerkönigin, in der Krone der Dämmerung (Schlachtzug).",
        progress: "Die Krone glüht. Sie wartet auf Euch.",
        complete: "… Seht nach Osten, Glutgeweckter.\n\nDa. Über dem Meer. Ein Rand aus Gold. Zum ersten Mal seit hundert Jahren geht über der Dämmermark die Sonne auf. Die Glocken von Abendglut läuten, in Flutwacht weinen die Fischer, und in Riesenwacht – Hagen hat es mir geschrieben – singt der Titan im Schlaf.\n\nIhr habt der Welt einen Morgen geschenkt. Es gibt nichts, womit wir das vergelten könnten. Aber nehmt das hier. Und kommt wieder. Die Mark wird Euch nie vergessen.",
        objs: &[Obj::Kill { enemies: &[Nyxara], count: 1, label: "Nyxara bezwungen" }],
        ..q(Q::DawnReturns, "Der Morgen kehrt zurück", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    // ==================================================================== Tagesquests der Splitterwacht
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40,
        text: "Die Krähen kommen jeden Tag wieder, und jeden Tag beißen sie neue Taue durch. Und die Wolkenlöwen auf der Federsteppe werden dreister, je öfter der Riss flackert.\n\nHaltet uns die Taue heil: acht Krähen westlich des Tores, vier Löwen auf der Federsteppe. Morgen wieder. Die Splitterwacht zahlt in Gold und in Glutmarken.",
        summary: "Tagesquest: Erlegt 8 Sturmkrähen westlich von Wolkenhorst und 4 Wolkenlöwen auf der Federsteppe.",
        progress: "Taue sind teuer. Krähen sind billig. Das Verhältnis gefällt mir nicht.",
        complete: "Die Harfen klingen. Für heute. Danke – und bis morgen.",
        objs: &[
            Obj::Kill { enemies: &[StormCrow], count: 8, label: "Sturmkrähen erlegt" },
            Obj::Kill { enemies: &[CloudLion], count: 4, label: "Wolkenlöwen erlegt" },
        ],
        area: area(665.0, -820.0, 60.0),
        ..dq(Q::DailySkyCrows, "Taue und Krallen", 41, Sky, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40,
        text: "Ansgar liest die Federn jeden Morgen, wie andere Leute ihr Frühstück lesen. Und jeden Morgen braucht er neue. Ohne sie wissen wir nicht, aus welcher Richtung der nächste Sturm kommt.\n\nSammelt acht Sturmfedern auf den Terrassen südöstlich der Stadt.",
        summary: "Tagesquest: Sammelt 8 Sturmfedern auf den Terrassen südöstlich von Wolkenhorst.",
        progress: "Wenn Ihr eine violette findet, bringt sie in einem Tuch.",
        complete: "Acht Federn – genug für einen Tag Wettervorhersage. Ansgar wird sich freuen. Soweit Ansgar sich freuen kann.",
        objs: &[Obj::Gather { node: NodeKind::StormFeather, count: 8, label: "Sturmfedern gesammelt" }],
        area: area(900.0, -660.0, 35.0),
        ..dq(Q::DailySkyFeathers, "Federn für den Wetterdeuter", 41, Sky, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::AnchorStones],
        text: "Die Sturmgeister östlich der Stadt sammeln sich, wenn der Riss flackert, und rütteln an den Ankerrunen. Eine Rune hält viel aus. Aber nicht jeden Tag einen Sturm.\n\nZerstreut acht von ihnen, bevor sie sich zu etwas Größerem zusammenballen.",
        summary: "Tagesquest: Zerstreut 8 Sturmgeister östlich von Wolkenhorst.",
        progress: "Sie zerfallen in Wind, wenn sie fallen. Und kommen morgen wieder.",
        complete: "Die Runen glühen ruhig. Für heute hält das Land. Morgen sehen wir weiter.",
        objs: &[Obj::Kill { enemies: &[StormSpirit], count: 8, label: "Sturmgeister zerstreut" }],
        area: area(1000.0, -760.0, 30.0),
        ..dq(Q::DailySkySpirits, "Gebundene Stürme", 42, Sky, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht],
        text: "Kesselwacht isst Fleisch. Viel Fleisch. Und das beste Fleisch läuft auf zwei Beinen durch den Farn nordwestlich der Stadt und beißt zurück.\n\nBringt mir sechs Stück Schnappechsenfleisch. Jeden Tag. So ist das hier im Kessel: Wer jagt, isst.",
        summary: "Tagesquest: Bringt Okoro 6 Stück Schnappechsenfleisch von den Schnappechsen nordwestlich von Kesselwacht.",
        progress: "Kleine Echsen, kleine Stücke. Jagt mehr.",
        complete: "Gutes Fleisch. Heute Abend ist Kesselwacht satt – und satte Jäger sind gute Jäger.",
        objs: &[Obj::Collect { key: "q_snappermeat", name: "Schnappechsenfleisch", glyph: Glyph::Food, count: 6, from: &[Snapper], chance: 0.6 }],
        area: area(700.0, 600.0, 35.0),
        ..dq(Q::DailyPrimalMeat, "Wer jagt, isst", 43, Primal, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::VioletEggs],
        text: "Jeden Tag legen die Echsen neue Eier am Nistplatz nordöstlich der Stadt, und jeden Tag summen mehr davon. Lenya sortiert sie: die reinen in die Bruttruhe, die summenden ins Feuer.\n\nBringt ihr sechs Eier. Sie entscheidet, welche leben.",
        summary: "Tagesquest: Sammelt 6 Echseneier am Nistplatz nordöstlich von Kesselwacht.",
        progress: "Vorsichtig. Sie sind zäh, aber nicht unzerbrechlich.",
        complete: "Sechs Eier. Lenya wird nachher wieder still sein – sie mag das Feuer nicht. Aber sie weiß, dass es sein muss.",
        objs: &[Obj::Gather { node: NodeKind::DinoEgg, count: 6, label: "Echseneier gesammelt" }],
        area: area(960.0, 640.0, 30.0),
        ..dq(Q::DailyPrimalEggs, "Gelege sortieren", 43, Primal, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::WarDrums],
        text: "Die Trommeln sind zerschlagen, aber die Echsenjäger schnitzen neue. Jeden Tag kommen welche aus dem Farn im Südwesten und lauern an der Straße.\n\nDrängt sie zurück. Acht von ihnen, jeden Tag, bis sie es leid sind.",
        summary: "Tagesquest: Erschlagt 8 Echsenjäger südwestlich von Kesselwacht.",
        progress: "Sie werfen Speere aus dem Farn. Geht nicht in gerader Linie.",
        complete: "Acht weniger. Die Straße ist frei, bis morgen. Gut gejagt.",
        objs: &[Obj::Kill { enemies: &[LizardHunter], count: 8, label: "Echsenjäger erschlagen" }],
        area: area(660.0, 820.0, 28.0),
        ..dq(Q::DailyPrimalHunters, "Speere im Farn", 44, Primal, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim],
        text: "Die Ameisen tragen immer noch violette Sporen, wenn auch weniger. Jede Ameise, die wir aufhalten, ist ein Stück Myzel, das bleibt.\n\nTötet zehn Myzelameisen nordöstlich der Stadt.",
        summary: "Tagesquest: Tötet 10 Myzelameisen nordöstlich von Pilzheim.",
        progress: "Das Myzel zählt mit. Es ist dankbar.",
        complete: "Zehn. Das Myzel hat jeden einzelnen gespürt. Bis morgen.",
        objs: &[Obj::Kill { enemies: &[MyceliumAnt], count: 10, label: "Myzelameisen getötet" }],
        area: area(-700.0, 600.0, 32.0),
        ..dq(Q::DailySporeAnts, "Die Ameisenstraßen", 45, Spore, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::AntHills],
        text: "Die Sporensäcke auf den Ameisenhügeln wachsen jeden Tag nach. Wenn sie platzen, fliegen die violetten Sporen bis in unsere Gärten.\n\nSchneidet acht ab, bevor sie reif sind. Ich verbrenne sie in der Glutgrube.",
        summary: "Tagesquest: Schneidet 8 Sporensäcke nordöstlich von Pilzheim ab.",
        progress: "Die prallen zuerst. Die prallen platzen zuerst.",
        complete: "Acht Säcke, und keiner geplatzt? Ihr habt ruhige Hände. Ins Feuer damit.",
        objs: &[Obj::Gather { node: NodeKind::SporeSac, count: 8, label: "Sporensäcke abgeschnitten" }],
        area: area(-700.0, 600.0, 32.0),
        ..dq(Q::DailySporeSacs, "Bevor sie platzen", 45, Spore, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::FoulWater],
        text: "Die Sporenkultisten kehren jeden Tag an die Quellen im Faulwassergrund zurück, mit neuen Flaschen und neuen Liedern. Isel sagt, man müsse sie lehren, dass es dort nichts mehr zu holen gibt.\n\nLehrt es acht von ihnen.",
        summary: "Tagesquest: Erschlagt 8 Sporenkultisten im Faulwassergrund südwestlich von Pilzheim.",
        progress: "Sie lernen langsam. Wiederholt die Lektion.",
        complete: "Die Quellen bleiben klar. Für heute. Danke – das Myzel trinkt mit.",
        objs: &[Obj::Kill { enemies: &[SporeCultist], count: 8, label: "Sporenkultisten erschlagen" }],
        area: area(-950.0, 940.0, 28.0),
        ..dq(Q::DailySporeCult, "Klare Quellen", 46, Spore, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall],
        text: "Elias stimmt die Kristalle der Stadt jeden Morgen neu – mit frischen Splittern aus dem Splittertal. Ohne sie verstimmt sich Glashall bis zum Abend, und niemand schläft in einer verstimmten Stadt.\n\nSchlagt acht singende Splitter ab und bringt sie ihm.",
        summary: "Tagesquest: Schlagt 8 singende Splitter im Splittertal nordwestlich von Glashall ab.",
        progress: "Die hellen singen am reinsten.",
        complete: "Acht reine Töne. Glashall wird heute Nacht gut schlafen.",
        objs: &[Obj::Gather { node: NodeKind::ResonantShard, count: 8, label: "Singende Splitter abgeschlagen" }],
        area: area(-900.0, -780.0, 30.0),
        ..dq(Q::DailyCrystalShards, "Die Stadt stimmen", 47, Crystal, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::PrismWolves],
        text: "Die Prismenwölfe kommen jede Nacht bis an die Straße im Südosten. Ein Rudel weniger heißt eine Nacht, in der meine Wachen nicht auf das Glitzern im Gras starren müssen.\n\nErlegt zehn.",
        summary: "Tagesquest: Erlegt 10 Prismenwölfe südöstlich von Glashall.",
        progress: "Sie glitzern. Ihr nicht. Das ist Euer Vorteil.",
        complete: "Zehn Wölfe. Meine Wachen danken Euch. Ich auch – auf meine Art.",
        objs: &[Obj::Kill { enemies: &[PrismWolf], count: 10, label: "Prismenwölfe erlegt" }],
        area: area(-700.0, -600.0, 35.0),
        ..dq(Q::DailyCrystalWolves, "Glitzern im Gras", 47, Crystal, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ResonanceCores],
        text: "Die Kristallgolems südwestlich der Stadt wachsen nach, wie Kristalle eben nachwachsen. Und jeder neue Golem singt den falschen Ton ein wenig mit.\n\nZerschlagt sechs, bevor sie zu viele werden.",
        summary: "Tagesquest: Zerschlagt 6 Kristallgolems südwestlich von Glashall.",
        progress: "Sie fallen in Scherben. Lasst die Scherben liegen, sie stechen.",
        complete: "Sechs Golems in Scherben. Dorian wird um die Kerne betteln. Lasst ihn.",
        objs: &[Obj::Kill { enemies: &[CrystalGolem], count: 6, label: "Kristallgolems zerschlagen" }],
        area: area(-880.0, -640.0, 30.0),
        ..dq(Q::DailyCrystalGolems, "Scherben vor dem Hort", 48, Crystal, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker],
        text: "Jede Nacht kriechen neue Schemen aus der Leere ans Moorufer, nördlich des Lichtpfads. Jede Nacht treiben wir sie zurück. So ist das am Rand der Welt.\n\nAcht, Glutgeweckter. Wie gestern. Wie morgen.",
        summary: "Tagesquest: Treibt 8 Leerenschemen am Moorufer nördlich des Lichtpfads zurück.",
        progress: "Sie vergessen nie, wie es oben war. Darum kommen sie wieder.",
        complete: "Der Pfad ist frei. Für heute. Die Splitterwacht dankt Euch.",
        objs: &[Obj::Kill { enemies: &[VoidShade], count: 8, label: "Leerenschemen zurückgetrieben" }],
        area: area(708.0, -150.0, 25.0),
        ..dq(Q::DailyAstralShades, "Wacht am Rand", 49, Astral, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::StarMetal],
        text: "Die Sterne fallen weiter, wenn auch seltener. Und jeder Splitter, den wir nicht aufheben, nimmt der Fürst sich zurück – er trinkt das letzte Licht aus ihm, wo er liegt.\n\nHebt sechs Sternensplitter auf, im Spiegelgarten oder auf dem Sternensturz. Castor bezahlt jeden davon.",
        summary: "Tagesquest: Hebt 6 Sternensplitter im Spiegelgarten oder auf dem Sternensturz auf.",
        progress: "Die warmen zuerst. Die kalten sind schon verloren.",
        complete: "Sechs warme Splitter. Castor wird sie in den Anker schmieden. Jeder hält ein wenig mehr.",
        objs: &[Obj::Gather { node: NodeKind::StarFragment, count: 6, label: "Sternensplitter aufgehoben" }],
        area: area(995.0, 150.0, 20.0),
        ..dq(Q::DailyAstralStars, "Gefallenes Licht", 49, Astral, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker],
        text: "Die Astralquallen auf dem Nebelwirbel vermehren sich, wenn die Leere unruhig ist – und die Leere ist immer unruhig. Wenn sie zu viele werden, treiben sie auf die Brücken.\n\nErlegt acht auf dem Nebelwirbel, nördlich des Ankers.",
        summary: "Tagesquest: Erlegt 8 Astralquallen auf dem Nebelwirbel nördlich des Sternenstegs.",
        progress: "Sie leuchten heller, kurz bevor sie zucken.",
        complete: "Acht weniger, und die Brücken sind frei. Vela wird es Euch danken – sie dankt allen, die ihr die Brücken freihalten.",
        objs: &[Obj::Kill { enemies: &[AstralJelly], count: 8, label: "Astralquallen erlegt" }],
        area: area(870.0, -170.0, 20.0),
        ..dq(Q::DailyAstralJellies, "Quallenschwärme", 50, Astral, Npc::Aurelia)
    },
    // ==================================================================== Tagesquests der Dämmerwacht
    QuestDef {
        prereq: &[Q::SharkSoup], gold: 1500,
        text: "Die Riffhaie kommen jeden Morgen zurück – na ja, was hier Morgen heißt. Und jeden Morgen fehlt ein Boot mehr.\n\nAcht Haie vor den Klippen westlich der Stadt. Wie gestern. Die Dämmerwacht zahlt in Gold und Glutmarken.",
        summary: "Tagesquest: Erlegt 8 Riffhaie westlich von Flutwacht.",
        progress: "Sie kreisen. Wartet, bis sie anbeißen.",
        complete: "Acht Haie, kein Boot verloren. Für heute. Danke.",
        objs: &[Obj::Kill { enemies: &[ReefShark], count: 8, label: "Riffhaie erlegt" }],
        area: area(-960.0, -10.0, 24.0),
        ..dq(Q::DailyTideSharks, "Haie vor den Klippen", 51, Tide, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::PearlDiver], gold: 1500,
        text: "Die neuen Perlen leuchten wieder, aber nur, wenn man sie früh genug aus den Muscheln holt. Bleiben sie zu lange drin, trinkt die Dämmerung sie leer.\n\nÖffnet sechs Riesenmuscheln in den Korallengärten. Jeden Tag.",
        summary: "Tagesquest: Öffnet 6 Riesenmuscheln in den Korallengärten.",
        progress: "Die glänzenden zuerst.",
        complete: "Sechs leuchtende Perlen. Tjalf wird lächeln. Das tut er selten.",
        objs: &[Obj::Gather { node: NodeKind::GiantClam, count: 6, label: "Riesenmuscheln geöffnet" }],
        area: area(-975.0, -116.0, 24.0),
        ..dq(Q::DailyTideClams, "Perlen vor der Dämmerung", 52, Tide, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::FallenField], gold: 1600,
        text: "Die Toten auf dem Feld der Gefallenen stehen jeden Tag wieder auf, solange Runen fehlen. Jeden Tag legen wir sie zurück.\n\nAcht Titanenknechte. So ist das in Riesenwacht.",
        summary: "Tagesquest: Legt 8 Titanenknechte auf dem Feld der Gefallenen zur Ruhe.",
        progress: "Sie waren Krieger. Gebt ihnen einen Kriegertod.",
        complete: "Sie liegen. Bis morgen. Die Dämmerwacht dankt Euch.",
        objs: &[Obj::Kill { enemies: &[BoneWarrior], count: 8, label: "Titanenknechte zur Ruhe gelegt" }],
        area: area(-972.0, -242.0, 24.0),
        ..dq(Q::DailyTitanBones, "Ruhe für die Gefallenen", 54, Titan, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::RuneReader], gold: 1600,
        text: "Jeder Runenknochen, den wir aufheben, ist einer, den die Knochenrufer nicht bekommen. Und jede Rune, die ich lese, ist eine Kette, die ich neu knüpfen kann.\n\nSechs Runenknochen vom Feld der Gefallenen. Jeden Tag.",
        summary: "Tagesquest: Sammelt 6 Runenknochen auf dem Feld der Gefallenen.",
        progress: "Die glühenden zuerst. Die sind am gefährlichsten.",
        complete: "Sechs Knochen, sechs neue Ketten. Der Titan schläft ein wenig fester.",
        objs: &[Obj::Gather { node: NodeKind::RuneBone, count: 6, label: "Runenknochen gesammelt" }],
        area: area(-965.0, -235.0, 24.0),
        ..dq(Q::DailyTitanRunes, "Neue Ketten", 55, Titan, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::GlimmerDust], gold: 1700,
        text: "Die Glimmfliegen im Glimmergrund werden jede Nacht mehr, und wenn sie zu viele werden, fliegen sie in die Stadt und fressen die Laternen.\n\nAcht, bevor sie Abendglut erreichen.",
        summary: "Tagesquest: Erlegt 8 Glimmfliegen im Glimmergrund.",
        progress: "Sie zucken, bevor sie blitzen.",
        complete: "Acht weniger, und die Laternen brennen. Für heute.",
        objs: &[Obj::Kill { enemies: &[GloomMoth], count: 8, label: "Glimmfliegen erlegt" }],
        area: area(-845.0, 350.0, 24.0),
        ..dq(Q::DailyDuskMoths, "Licht für die Laternen", 57, Dusk, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::MoonBlossoms], gold: 1800,
        text: "Jede Mondblüte, die wir pflücken, bevor die Dämmerlichter sie leertrinken, ist ein wenig Licht für Abendglut. Wir sammeln es in Glaskugeln, für den Tag, an dem der Morgen zurückkehrt.\n\nSechs Blüten vom Ufer des Mondsees. Jeden Tag.",
        summary: "Tagesquest: Pflückt 6 Mondblüten am Mondsee.",
        progress: "Vorsichtig. Sie verblassen, wenn man sie drückt.",
        complete: "Sechs Blüten, sechs Kugeln voll Licht. Eines Tages wird es reichen.",
        objs: &[Obj::Gather { node: NodeKind::MoonPetal, count: 6, label: "Mondblüten gepflückt" }],
        area: area(-918.0, 350.0, 18.0),
        ..dq(Q::DailyDuskPetals, "Licht im Glas", 58, Dusk, Npc::Elowen)
    },
    // ==================================================================== Handwerk
    QuestDef {
        gold: 15, xp_mult: 0.8, reward: Reward::Potions(3), min_level: 2,
        text: "Tränke wachsen nicht auf Bäumen, Kind. Na gut – manche schon. Aber man muss sie pflücken!\n\nIm Tal wächst Silberblatt, in den Felsen steckt Kupfer, und gefallene Eichen gibt es genug. Sammelt mir ein wenig von allem. Dann zeige ich Euch, was man daraus macht.\n\n(Sammelstellen sind auf der Minikarte als farbige Punkte zu sehen: grün Kräuter, orange Erz, braun Holz.)",
        summary: "Sammelt 3× Silberblatt, baut 2× Kupfererz ab und schlagt 2× Eichenholz.",
        progress: "Silberblatt wächst gern am Wegrand. Kupfer findet Ihr in den Felsen westlich von hier.",
        complete: "Sehr schön! Und jetzt das Wichtigste: Öffnet Euer Menü und blättert zu „Handwerk“. Dort könnt Ihr aus dem Gesammelten Tränke, Elixiere, Essen – und mit genug Übung sogar Waffen und Rüstungen herstellen. Je mehr Ihr herstellt, desto besser werdet Ihr.",
        objs: &[
            Obj::Gather { node: NodeKind::Silverleaf, count: 3, label: "Silberblatt gesammelt" },
            Obj::Gather { node: NodeKind::CopperVein, count: 2, label: "Kupfererz abgebaut" },
            Obj::Gather { node: NodeKind::OakLog, count: 2, label: "Eichenholz geschlagen" },
        ],
        // (no circle on the map: the spots show as dots of their own)
        ..q(Q::Crafting, "Die Kunst des Handwerks", 3, Meadow, Npc::Helga, Npc::Helga)
    },
    // ==================================================================== Die Abenteurergilde
    QuestDef {
        gold: 20, min_level: 3,
        text: "Man spricht von Euch, Glutgeweckter. Kaum erwacht, und schon redet das halbe Dorf von Euch. Doch unter dem Land liegen Hallen, in die niemand allein geht – nicht einmal Ihr.\n\nDie Abenteurergilde schickt Gruppen hinein: Hagen mit dem Schild, Schwester Ilvy mit ihren Heilungen, Fenn, Liora, Garrek. Sie gehen mit Euch, wenn Ihr es wollt.\n\nMeldet Euch bei Fährtenleserin Ina am Eingang der Wolfsbaue, an der Nordstraße nordwestlich des Dorfes. Sie erklärt Euch alles Weitere. Und an jedem anderen Tor im Land steht jemand von uns.",
        summary: "Sprecht mit Fährtenleserin Ina am Eingang der Wolfsbaue nordwestlich von Kohlstatt.",
        complete: "Ihr seid es also. Gut. Die Baue warten nicht ewig – und Graumähne darin auch nicht. Stellt Euch eine Gruppe zusammen, dann gehen wir hinein.",
        objs: &[Obj::Talk { npc: Npc::Ina, label: "Mit Fährtenleserin Ina gesprochen" }],
        area: area(-291.0, 52.0, 10.0),
        ..q(Q::Guild, "Die Abenteurergilde", 4, Meadow, Npc::Odila, Npc::Ina)
    },
    // ==================================================================== Die Salzgrotte
    QuestDef {
        gold: 120, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 13,
        text: "Rabenherz' Bootsmann Grollo hält die oberen Höhlen der Grotte. Er stapelt dort, was seine Leute von den Schiffen holen – und was sie von Brandhafen stehlen.\n\nEr wirft Pulverfässer und brüllt nach Verstärkung, wenn es eng wird. Haltet Abstand von dem, was er wirft.",
        summary: "Besiegt Bootsmann Grollo in der Salzgrotte.",
        progress: "Grollo sitzt noch auf seinen Kisten, nicht wahr?",
        complete: "Grollo ist erledigt? Dann bekommt Brandhafen seine Ladung zurück. Gute Arbeit – und gute Gruppe.",
        objs: &[Obj::Kill { enemies: &[Grollo], count: 1, label: "Bootsmann Grollo besiegt" }],
        ..q(Q::GrottoSalt, "Salz und Schmuggelgut", 15, Coast, Npc::Maike, Npc::Maike)
    },
    QuestDef {
        gold: 120, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 13,
        text: "Tiefer in der Grotte, wo das Wasser steht, singt eine Hexe. Nerissa nennt sie sich, die Perlenhexe. Wer ihr zuhört, geht ins Wasser und kommt als Ertrunkener zurück.\n\nIhr Frost legt sich auf den Boden. Bleibt nicht darin stehen.",
        summary: "Besiegt die Perlenhexe Nerissa in der Salzgrotte.",
        progress: "Hört Ihr sie singen? Hört nicht hin.",
        complete: "Still. Endlich still. Die Perlen, die sie trug, gehören den Ertrunkenen. Aber eine davon … nun, die hat sich jemand verdient.",
        objs: &[Obj::Kill { enemies: &[Nerissa], count: 1, label: "Perlenhexe Nerissa besiegt" }],
        ..q(Q::GrottoPearls, "Die Perlen der Hexe", 15, Coast, Npc::Maike, Npc::Maike)
    },
    QuestDef {
        gold: 200, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 14, prereq: &[Q::GrottoSalt],
        text: "Ganz unten in der Grotte, wo der Fels das Meer berührt, sitzt ein König auf einem Thron aus Muscheln. Morvath, der Ertrunkene. Er war ein Seefahrer, bevor die Flut ihn nahm – jetzt gehorcht ihm die Flut.\n\nEr wirft seinen Anker nach Euch, und um ihn steigt das Wasser. Seid schnell, und bleibt beieinander.",
        summary: "Besiegt Morvath, den Ertrunkenen König, am tiefsten Punkt der Salzgrotte.",
        progress: "Die Flut steigt jede Nacht ein wenig höher.",
        complete: "Der König ist gefallen, und das Meer zieht sich zurück. Die Gilde wird davon erzählen – und von Euch.",
        objs: &[Obj::Kill { enemies: &[Morvath], count: 1, label: "Morvath, der Ertrunkene König, besiegt" }],
        ..q(Q::GrottoKing, "Der Ertrunkene König", 16, Coast, Npc::Maike, Npc::Maike)
    },
    // ==================================================================== Die Glutschmiede
    QuestDef {
        gold: 220, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 18,
        text: "Schmiedemeister Ferrox war einer von uns. Dann hat ihn der Aschenkult gefunden – oder er den Kult. Jetzt schmiedet er Klingen für sie in der Hammerhalle.\n\nSein Hammer schlägt Wellen in den Boden. Und wenn er die Esse anheizt, brennt der Boden.",
        summary: "Besiegt Schmiedemeister Ferrox in der Glutschmiede.",
        progress: "Das Dröhnen hört nicht auf.",
        complete: "Ferrox … ein Jammer um ihn. Aber seine Klingen töten niemanden mehr.",
        objs: &[Obj::Kill { enemies: &[Ferrox], count: 1, label: "Schmiedemeister Ferrox besiegt" }],
        ..q(Q::ForgeHammer, "Der Hammer des Kults", 20, Ashen, Npc::Torvin, Npc::Torvin)
    },
    QuestDef {
        gold: 220, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 18,
        text: "Im Herz der Esse wacht Kor, ein Wächter aus lebendem Feuer, den die Zwerge einst selbst entzündet haben. Der Kult hat ihn geweckt und gegen alles gerichtet, was atmet.\n\nWenn er Feuer um sich sammelt, lauft. Wenn er Glutlinge ruft, schlagt sie nieder, bevor sie zu ihm zurückkehren.",
        summary: "Besiegt den Glutwächter Kor im Herz der Esse.",
        progress: "Kor brennt noch, ich spüre es durch die Stiefel.",
        complete: "Erloschen. Zum ersten Mal seit tausend Jahren ist das Herz der Esse kalt.",
        objs: &[Obj::Kill { enemies: &[Kor], count: 1, label: "Glutwächter Kor besiegt" }],
        ..q(Q::ForgeHeart, "Das Herz der Esse", 20, Ashen, Npc::Torvin, Npc::Torvin)
    },
    QuestDef {
        gold: 320, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]), min_level: 19, prereq: &[Q::ForgeHammer],
        text: "Ignivar. Der Erste Funke. Aus ihm wurde die Weltenglut entfacht, sagen die Zwerge – und der Kult will ihn für sich. Er ist kein Wesen mehr, nur noch Feuer, das denkt.\n\nEr lässt den Himmel brennen. Wenn er den Feuersturm ruft, sucht die Mitte – dort, wo er steht, ist es am sichersten.",
        summary: "Besiegt Ignivar, den Ersten Funken, in der Ersten Esse.",
        progress: "Ihr riecht nach Rauch. Das ist ein gutes Zeichen. Glaube ich.",
        complete: "Der Funke ist frei – und er dankt Euch, auf seine Art. Seht Ihr das Glühen an Eurer Klinge? Das war vorher nicht da.",
        objs: &[Obj::Kill { enemies: &[Ignivar], count: 1, label: "Ignivar, der Erste Funke, besiegt" }],
        ..q(Q::ForgeSpark, "Der Erste Funke", 21, Ashen, Npc::Torvin, Npc::Torvin)
    },
    // ==================================================================== Die Eisherzkaverne
    QuestDef {
        gold: 300, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 22, prereq: &[Q::Ysolde],
        text: "Hrimgar, der größte der Reiftrolle, hat sich in der Kaverne eine Höhle gegraben und sammelt dort, was er erschlägt. Er wirft Eisbrocken, so groß wie Ochsen.\n\nWenn er ausholt, aus dem Weg. Wenn er in Raserei gerät, noch weiter.",
        summary: "Besiegt Hrimgar den Reiftroll in der Eisherzkaverne.",
        progress: "Er brüllt manchmal. Man hört es bis nach Weißwacht.",
        complete: "Hrimgar ist tot? Dann schlafen die Hirten heute Nacht zum ersten Mal seit Wochen.",
        objs: &[Obj::Kill { enemies: &[Hrimgar], count: 1, label: "Hrimgar der Reiftroll besiegt" }],
        ..q(Q::FrostTrollQ, "Hrimgars Hort", 24, Frost, Npc::Eirik, Npc::Eirik)
    },
    QuestDef {
        gold: 300, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 22, prereq: &[Q::Ysolde],
        text: "Im Spiegelsaal webt Ylva die Seelen der Erfrorenen zu einem Mantel aus Eis. Sie war Ysoldes Dienerin, und sie hat nicht vergessen, wer ihre Herrin gestürzt hat.\n\nSie lässt Schneestürme auf den Boden fallen und ruft die Seelen herbei. Befreit sie, indem Ihr sie zerschlagt.",
        summary: "Besiegt die Seelenweberin Ylva im Spiegelsaal der Eisherzkaverne.",
        progress: "Die Seelen singen. Es klingt wie Wind.",
        complete: "Ihr Mantel ist zerrissen, die Seelen sind frei. Ich glaube, ich habe sie lachen gehört.",
        objs: &[Obj::Kill { enemies: &[Ylva], count: 1, label: "Seelenweberin Ylva besiegt" }],
        ..q(Q::FrostSouls, "Seelen im Eis", 24, Frost, Npc::Eirik, Npc::Eirik)
    },
    QuestDef {
        gold: 450, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 23, prereq: &[Q::FrostTrollQ],
        text: "König Skarn herrschte über die Gipfel, lange bevor es Weißwacht gab. Der Frost ließ ihn nicht sterben, und jetzt sitzt er auf dem Thron des Frosts und wartet auf ein Heer, das nie kommt.\n\nEr schlägt Kreise aus Eis um sich und ruft seine alten Krieger. Wenn er den Winter ruft, lauft in seine Nähe – nur dort ist es warm.",
        summary: "Besiegt König Skarn, den Gefrorenen, auf dem Thron des Frosts.",
        progress: "Das Eisherz schlägt langsamer. Es weiß, dass Ihr kommt.",
        complete: "Der König ist endlich gestorben. Das Herz der Kaverne schweigt. Weißwacht wird Euch ein Lied schreiben – ein langes, wie ich die Leute hier kenne.",
        objs: &[Obj::Kill { enemies: &[Skarn], count: 1, label: "König Skarn besiegt" }],
        ..q(Q::FrostKing, "Der gefrorene König", 25, Frost, Npc::Eirik, Npc::Eirik)
    },
    // ==================================================================== Die Schleierfeste
    QuestDef {
        gold: 450, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 27,
        text: "Moorhexe Grauna hält den Hexenturm der Schleierfeste. Sie verflucht den Boden, auf dem Ihr steht, und ihre Kröten fressen, was danach übrig ist.\n\nTretet aus ihren Flüchen, sobald sie aufglimmen.",
        summary: "Besiegt die Moorhexe Grauna in der Schleierfeste.",
        progress: "Riecht Ihr das? Fäulnis und Lavendel. Sie ist noch da.",
        complete: "Ihr Turm ist gefallen. Der Weg in die Feste ist frei.",
        objs: &[Obj::Kill { enemies: &[Grauna], count: 1, label: "Moorhexe Grauna besiegt" }],
        ..q(Q::VeilWitch, "Die Hexe im Turm", 29, Moor, Npc::Celia, Npc::Celia)
    },
    QuestDef {
        gold: 450, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 27,
        text: "In den Kerkern der Feste wartet Brak, der Ghulschlächter. Er war ein Mensch, einmal. Jetzt ist er Hunger mit einem Beil.\n\nEr springt auf den, der am weitesten weg steht. Und wenn er blutet, wird er schneller.",
        summary: "Besiegt Brak den Ghulschlächter in der Schleierfeste.",
        progress: "Man hört ihn kauen. Die ganze Nacht.",
        complete: "Endlich Ruhe im Schlachthaus. Die Ritter meines Ordens werden die Toten dort begraben.",
        objs: &[Obj::Kill { enemies: &[Brak], count: 1, label: "Brak der Ghulschlächter besiegt" }],
        ..q(Q::VeilButcher, "Der Ghulschlächter", 29, Moor, Npc::Celia, Npc::Celia)
    },
    QuestDef {
        gold: 700, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]), min_level: 28, prereq: &[Q::VeilWitch, Q::Vael],
        text: "Morwen, die Schleierfürstin. Vael war Malvorens Schwert – Morwen hütet seine Beute: Gold, Reliquien, die Schätze ganzer Städte, in dreihundert Jahren aus Ascharon geraubt. Alles liegt in ihrer Feste, und sie gibt nichts davon her, solange sie atmet.\n\nSie wirft Schatten, die den Boden zerreißen, und ruft die Ritter ihres Ordens. Wenn sie die Dunkelheit sammelt, sucht das Licht. Nur dort überlebt man ihren Zorn.",
        summary: "Besiegt die Schleierfürstin Morwen im Thronsaal der Schleierfeste.",
        progress: "Die Feste ist groß. Aber sie hat einen Thronsaal.",
        complete: "Ihr habt es getan. Das Herz des Schleiers ist gebrochen. Was sie geraubt hat, gehört wieder Ascharon – und ein Teil davon Euch. Die Gilde wird Euch jetzt den Glutpfad zeigen.",
        objs: &[Obj::Kill { enemies: &[Morwen], count: 1, label: "Schleierfürstin Morwen besiegt" }],
        ..q(Q::VeilHeart, "Das Herz des Schleiers", 30, Moor, Npc::Celia, Npc::Celia)
    },
    // ==================================================================== Der Glutpfad
    QuestDef {
        gold: 800, xp_mult: 1.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 30,
        text: "Ihr habt Stufe 30 erreicht, Glutgeweckter. Jenseits der Landengen warten noch Länder, die Euch das Fürchten lehren – aber die Hallen unter der Welt können mehr als das.\n\nGeht heroisch in einen Dungeon: alle Gegner mindestens auf Stufe 30, härter als alles, was Ihr kennt. Wer ihn bezwingt, dem öffnet sich der Glutpfad – Stufe um Stufe, ohne Ende, gegen die Uhr. Und mit jeder Stufe bessere Beute, über alles hinaus, was die Welt zu bieten hat.",
        summary: "Bezwingt einen beliebigen Dungeon auf Heroisch (oder auf dem Glutpfad).",
        progress: "Heroisch heißt nicht unmöglich. Nur fast.",
        complete: "Der Glutpfad ist offen. Sammelt Glutmarken, wertet Eure Ausrüstung auf, und kommt wieder, wenn Ihr mehr wollt. Das wollen sie alle.",
        objs: &[Obj::Clear { dungeon: None, heroic: true, count: 1, label: "Heroischen Dungeon bezwungen" }],
        ..q(Q::EmberPath, "Der Glutpfad", 30, Meadow, Npc::Odila, Npc::Odila)
    },
    QuestDef {
        gold: 2000, xp_mult: 1.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 30, prereq: &[Q::EmberPath],
        text: "Eine Halle ist ein Anfang. Bezwingt die vier großen – Salzgrotte, Glutschmiede, Eisherzkaverne und Schleierfeste – auf Heroisch oder auf dem Glutpfad. Dann nenne ich Euch Meister des Glutpfads, und die Gilde gibt Euch, was sie für diesen Tag aufbewahrt hat.",
        summary: "Bezwingt die vier großen Dungeons – Salzgrotte, Glutschmiede, Eisherzkaverne, Schleierfeste – auf Heroisch oder auf dem Glutpfad.",
        progress: "Vier große Hallen. Vier Herzen. Wie viele habt Ihr schon?",
        complete: "Meister des Glutpfads. Ich habe den Titel lange nicht mehr vergeben. Tragt ihn mit Stolz – und kommt wieder, wenn Euch die Stufen nicht hoch genug sind.",
        objs: &[
            Obj::Clear { dungeon: Some(DungeonId::Grotto), heroic: true, count: 1, label: "Salzgrotte (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Forge), heroic: true, count: 1, label: "Glutschmiede (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Frost), heroic: true, count: 1, label: "Eisherzkaverne (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Veil), heroic: true, count: 1, label: "Schleierfeste (heroisch)" },
        ],
        ..q(Q::EmberPathMaster, "Meister des Glutpfads", 30, Meadow, Npc::Odila, Npc::Odila)
    },
    // ==================================================================== v7: the sixteen new halls
    QuestDef {
        gold: 60, min_level: 3, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Unter dem Wolfshain hat sich eine Wölfin zur Herrin der Baue gemacht: Graumähne, so groß wie ein Pferd. Ihr Rudel jagt nicht mehr, um zu fressen, sondern weil sie es befiehlt.\n\nGeht mit Eurer Gruppe hinunter und beendet es. Sie heult, wenn sie gereizt ist – dann ruft sie ihre Wölfe.",
        summary: "Besiegt Graumähne, die Rudelmutter, in den Wolfsbauen.",
        progress: "Hört Ihr das Heulen? Sie ist noch da unten.",
        complete: "Graumähne ist tot? Dann schläft das Tal heute ruhiger. Gute Jagd – und gute Gruppe.",
        objs: &[Obj::Kill { enemies: &[Graumaehne], count: 1, label: "Graumähne, die Rudelmutter, besiegt" }],
        ..q(Q::DenMother, "Die Rudelmutter", 6, Meadow, Npc::Ina, Npc::Ina)
    },
    QuestDef {
        gold: 70, min_level: 4, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Die Toten der Müllerfamilie stehen auf, und unter ihnen geht einer, den sie im Dorf nur den Sackmann nennen. Was er in seinen Sack steckt, kommt nicht wieder.\n\nGeht in die Gruft unter der alten Mühle und macht dem ein Ende.",
        summary: "Besiegt den Sackmann in der Mühlengruft.",
        progress: "Der Sack ist noch nicht leer, oder?",
        complete: "Er ist fort? Dann können die Kinder wieder am Bach spielen. Danke Euch.",
        objs: &[Obj::Kill { enemies: &[Sackmann], count: 1, label: "Sackmann besiegt" }],
        ..q(Q::MillTerror, "Der Sackmann", 7, Meadow, Npc::Matthis, Npc::Matthis)
    },
    QuestDef {
        gold: 100, min_level: 8, prereq: &[Q::SilkMother], xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Head, Slot::Feet]),
        text: "Ixra ist tot, sagt Moosbart? Dann war sie nur eine Tochter. Jedes Jahr kommen mehr Netzspinnen aus dem Schlund, und jedes Jahr sind sie größer. Ihre Mutter, Königin Zyrra, hockt ganz unten und legt Eier, die so groß sind wie Fässer.\n\nZerschlagt ihre Herrschaft, ehe der Wald ganz eingesponnen ist.",
        summary: "Besiegt Zyrra, die Königin des Schlunds, im Netzschlund.",
        progress: "Die Netze reichen schon bis an die Straße.",
        complete: "Zyrra ist tot? Dann hat der Rußwald wieder Luft zum Flüstern.",
        objs: &[Obj::Kill { enemies: &[Zyrra], count: 1, label: "Zyrra besiegt" }],
        ..q(Q::SilkQueen, "Die Königin des Schlunds", 10, Forest, Npc::Brisa, Npc::Brisa)
    },
    QuestDef {
        gold: 110, min_level: 8, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Ottokar nennt sich Baron, seit er meine alte Grenzfeste besetzt hat. Er raubt die Nordstraße leer und verkauft Gefangene an den Rußkult.\n\nNehmt eine Gruppe mit und holt ihn von seinem Thron.",
        summary: "Besiegt Räuberbaron Ottokar in der Räuberfeste.",
        progress: "Der Baron sitzt noch auf meinem Stuhl.",
        complete: "Ottokar ist erledigt! Die Nordstraße gehört wieder den Händlern – und die Feste bald wieder der Wache.",
        objs: &[Obj::Kill { enemies: &[Ottokar], count: 1, label: "Räuberbaron Ottokar besiegt" }],
        ..q(Q::RobberBaron, "Der Räuberbaron", 11, Forest, Npc::Volker, Npc::Volker)
    },
    QuestDef {
        gold: 140, min_level: 11, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Unter dem Leuchtturm liegen die Seefahrer der Küste – und seit die Glut schwächer wird, stehen sie wieder auf. Kapitän Tangbart ruft sie an Deck, als wäre die Gruft ein Schiff.\n\nBringt die Toten zur Ruhe. Und gebt Acht, wenn er die Flut ruft.",
        summary: "Besiegt Kapitän Tangbart in den Gezeitenkatakomben.",
        progress: "Die Flut kommt bald. Beeilt Euch.",
        complete: "Er schläft wieder? Dann schläft auch mein Mann. Danke.",
        objs: &[Obj::Kill { enemies: &[Salzbart], count: 1, label: "Kapitän Tangbart besiegt" }],
        ..q(Q::SaltbeardsRest, "Tangbarts letzte Fahrt", 14, Coast, Npc::Hedda, Npc::Hedda)
    },
    QuestDef {
        gold: 180, min_level: 15, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Der Aschenkult wirft Opfer in den Magmaschlund, und etwas da unten nimmt sie an: das Vulkanherz, ein Wesen aus reiner Glut.\n\nWenn es zu viel frisst, bricht die Öde auf. Geht hinunter und löscht es.",
        summary: "Besiegt das Vulkanherz im Magmaschlund.",
        progress: "Der Boden ist heute wärmer als gestern.",
        complete: "Das Herz ist erloschen? Dann bleibt die Öde, wo sie ist. Gute Arbeit.",
        objs: &[Obj::Kill { enemies: &[Vulkanherz], count: 1, label: "Vulkanherz besiegt" }],
        ..q(Q::HeartOfTheMaw, "Das Vulkanherz", 18, Ashen, Npc::Asra, Npc::Asra)
    },
    QuestDef {
        gold: 230, min_level: 20, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "Eisjarl Thorvald hat die alte Gletscherfeste bezogen und einen Riesen geweckt, der dort im Eis schlief: Fjalar. Wenn der Riese marschiert, marschiert der Winter mit.\n\nSteigt hinauf, durch die Halle des Eisjarls, und fällt den Riesen.",
        summary: "Besiegt Fjalar den Gletscherriesen in der Gletscherfeste.",
        progress: "Hört Ihr das Knirschen? Das ist er.",
        complete: "Fjalar ist gefallen! Darüber singe ich, solange ich eine Stimme habe.",
        objs: &[Obj::Kill { enemies: &[Fjalar], count: 1, label: "Fjalar besiegt" }],
        ..q(Q::GiantInTheIce, "Der Riese im Eis", 23, Frost, Npc::Eyvind, Npc::Eyvind)
    },
    QuestDef {
        gold: 270, min_level: 24, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Trinket, Slot::Ring]),
        text: "Ich bin Novizin bei Bruder Anselm, in der Kapelle von Rauchfurt – wir beten noch heute für die Schwestern der Abtei. Vor hundert Jahren hat ihre Äbtissin Morgane den Schleier hereingebeten, und mit all ihren Schwestern ist sie daran gestorben. Jetzt läutet unten in der Gruft die Glocke, die niemand zieht, und die Schwestern steigen herauf – nicht zum Gebet, sondern zum Fressen.\n\nErlöst sie. Und erlöst die Äbtissin. Hundert Jahre Buße sind genug.",
        summary: "Besiegt Äbtissin Morgane in der Abteigruft.",
        progress: "Die Glocke läutet noch.",
        complete: "Es ist still. Die Glocke schweigt, zum ersten Mal, seit ich Novizin bin. Ich werde für Morgane beten und für ihre Schwestern – und für Euch.",
        objs: &[Obj::Kill { enemies: &[Morgane], count: 1, label: "Äbtissin Morgane besiegt" }],
        ..q(Q::TheAbbess, "Die Äbtissin", 27, Moor, Npc::Liesel, Npc::Liesel)
    },
    QuestDef {
        gold: 320, min_level: 29, prereq: &[Q::GoblinEmbers], xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Feet]),
        text: "Häuptling Krummzahn hat unter der Steppe ein Labyrinth gegraben, voller Pulver, Beute und Raptoren. Da unten frisst er die Glutsteine, die seine Goblins ihm bringen, und er will Funkenwacht noch vor dem Winter.\n\nSteigt in die Baue und bringt mir seinen Zahn. Den krummen.",
        summary: "Besiegt Häuptling Krummzahn in den Krummzahnbauen.",
        progress: "Riecht Ihr das Pulver? Er rüstet.",
        complete: "Der krumme Zahn! Das Kopfgeld gehört Euch – und Funkenwacht hat einen Winter Ruhe.",
        objs: &[Obj::Kill { enemies: &[Krummzahn], count: 1, label: "Häuptling Krummzahn besiegt" }],
        ..q(Q::ChiefOfTheWarrens, "Der Häuptling der Baue", 32, Steppe, Npc::Rask, Npc::Rask)
    },
    QuestDef {
        gold: 330, min_level: 31, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Im Hügelgrab am Hals der Steppe lagen die alten Trollkönige. Jetzt ist der größte von ihnen wieder auf den Beinen: Hrungnir, und seine Knochenwächter mit ihm.\n\nLegt ihn zurück in sein Grab.",
        summary: "Besiegt Trollkönig Hrungnir im Trollhügelgrab.",
        progress: "Der Hügel bebt, wenn er geht.",
        complete: "Er liegt wieder. Diesmal versiegeln wir den Hügel richtig.",
        objs: &[Obj::Kill { enemies: &[Hrungnir], count: 1, label: "Hrungnir besiegt" }],
        ..q(Q::TrollKing, "Der Trollkönig", 33, Steppe, Npc::Gerda, Npc::Gerda)
    },
    QuestDef {
        gold: 340, min_level: 32, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Neck]),
        text: "Im Herzen des Wurzeltempels steht der Erste Baum, den die Dryaden Vater nennen. Seit die Mutter der Dryaden krank ist, ruft der Erste Baum nach ihr – und die Wurzeln der Wildnis antworten ihm. Sie kriechen unter der Palisade von Dampfhain hindurch und sprengen die Gärten.\n\nGeht hinein und fällt ihn – oder was immer man mit einem Baum tut, der kämpft.",
        summary: "Fällt den Ersten Baum im Wurzeltempel.",
        progress: "Die Wurzeln wachsen schon unter dem Tor durch.",
        complete: "Gefällt! Die Wildnis wird sich beruhigen – langsam, wie alles, was wächst.",
        objs: &[Obj::Kill { enemies: &[ErsterBaum], count: 1, label: "Erster Baum gefällt" }],
        ..q(Q::FirstTree, "Der Erste Baum", 34, Jungle, Npc::Liv, Npc::Liv)
    },
    QuestDef {
        gold: 350, min_level: 33, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Tief in der Flattergrotte frisst sich etwas Großes durch den Fels, und die Fledermäuse fliehen vor ihm nach draußen – auf unsere Felder.\n\nFindet den Höhlenschlund und beendet das Graben.",
        summary: "Besiegt den Höhlenschlund in der Flattergrotte.",
        progress: "Der Fels knirscht bis hier herauf.",
        complete: "Still da unten. Die Flatterer kehren schon zurück in ihre Grotte.",
        objs: &[Obj::Kill { enemies: &[Hoehlenschlund], count: 1, label: "Höhlenschlund besiegt" }],
        ..q(Q::GrottoMaw, "Der Höhlenschlund", 35, Jungle, Npc::Nuno, Npc::Nuno)
    },
    QuestDef {
        gold: 360, min_level: 34, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Head, Slot::Trinket]),
        text: "Im Glaspalast regiert wieder ein Sultan – aus Scherben zusammengesetzt. Seine Prophetin ruft die Toten des Sandes zu den Waffen, und nachts marschieren sie in Reihen über die Karawanenstraße, als zöge ein Heer nach Sengmark.\n\nZerbrecht ihn. Gründlich.",
        summary: "Zerbrecht den Scherbensultan im Glaspalast.",
        progress: "Das Glas singt heute schief. Und auf der Straße klappern wieder die Knochen.",
        complete: "In Scherben. Wie es sich für ihn gehört. Und die Toten auf der Straße liegen, wo sie hingefallen sind. Die Karawanen fahren wieder bei Nacht.",
        objs: &[Obj::Kill { enemies: &[Scherbensultan], count: 1, label: "Scherbensultan zerbrochen" }],
        ..q(Q::ShardSultan, "Der Scherbensultan", 36, Desert, Npc::Selin, Npc::Selin)
    },
    QuestDef {
        gold: 370, min_level: 35, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Legs, Slot::Feet, Slot::Ring]),
        text: "Unter den Dünen liegt das Nest, aus dem alle Sandwürmer kommen. Ihre Mutter legt mehr Eier, seit der Funke in die Wüste fiel, und die Karawanen verschwinden eine nach der anderen.\n\nSteigt hinab und tötet die Mutter.",
        summary: "Tötet die Wurmmutter im Wurmnest.",
        progress: "Die Dünen beben wieder.",
        complete: "Tot? Dann reisen die Karawanen wieder. Sengmark schuldet Euch etwas.",
        objs: &[Obj::Kill { enemies: &[Wurmmutter], count: 1, label: "Wurmmutter getötet" }],
        ..q(Q::WormMother, "Die Wurmmutter", 37, Desert, Npc::Tariq, Npc::Tariq)
    },
    QuestDef {
        gold: 390, min_level: 37, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Shoulders]),
        text: "Glutschwinges Schwester Schwelgard hütet die Gelege im Bauch des Kamms, und jede Brut ist größer als die letzte. Wenn sie schlüpfen, brennt Wurmhort.\n\nGeht hinunter und beendet die Brut.",
        summary: "Besiegt Schwelgard die Brutmutter in den Brutkammern.",
        progress: "Ich höre Schalen knacken.",
        complete: "Schwelgard ist tot. Glutschwinge wird das spüren – gut so.",
        objs: &[Obj::Kill { enemies: &[Schwelgard], count: 1, label: "Schwelgard besiegt" }],
        ..q(Q::BroodMother, "Die Brutmutter", 39, Dragon, Npc::Hakon, Npc::Hakon)
    },
    QuestDef {
        gold: 400, min_level: 38, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Legs]),
        text: "Erzpriester Ashkar predigt, dass die Welt brennen muss, damit die Glut neu entfacht wird. Er nährt Glutschwinge mit Gebeten und mit Gefangenen. Kaldrak hat ihren Namen draußen am Opferstein gerufen – beigebracht hat ihn ihm Ashkar.\n\nNehmt eine Gruppe, stürmt die Kultfeste und bringt den Erzpriester zum Schweigen.",
        summary: "Besiegt Erzpriester Ashkar in der Kultfeste des Drachen.",
        progress: "Sie singen wieder. Hört Ihr?",
        complete: "Er schweigt. Endlich. Ohne seine Gebete wird Glutschwinge schwächer sein – vielleicht schwach genug.",
        objs: &[Obj::Kill { enemies: &[Ashkar], count: 1, label: "Erzpriester Ashkar besiegt" }],
        ..q(Q::SilenceTheVoice, "Der Erzpriester", 40, Dragon, Npc::Mirela, Npc::Mirela)
    },
];

pub fn def(id: Q) -> &'static QuestDef {
    &QUESTS[lookup().0[id as usize] as usize]
}

/// The quests that shut this one off when taken (the other ways of a choice that name it).
pub fn excluded_by(id: Q) -> &'static [Q] {
    &lookup().1[id as usize]
}

/// Where each quest stands in `QUESTS`, and who shuts it off, by its id: built once (looked up very often, by the
/// tracker, the marks over heads and the achievements; a search through every quest each time was a hitch).
fn lookup() -> &'static (Vec<u16>, Vec<Vec<Q>>) {
    static TABLE: std::sync::OnceLock<(Vec<u16>, Vec<Vec<Q>>)> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let n = QUESTS.iter().map(|d| d.id as usize).max().unwrap_or(0) + 1;
        let mut at = vec![u16::MAX; n];
        let mut by = vec![Vec::new(); n];
        for (i, d) in QUESTS.iter().enumerate() {
            at[d.id as usize] = i as u16;
            for x in d.excludes {
                by[*x as usize].push(d.id);
            }
        }
        (at, by)
    })
}

/// Experience needed to go from `level` to `level + 1`.
pub fn xp_to_next(level: u32) -> u32 {
    // tuned against the quest/kill content of each zone (see examples/balance.rs)
    // (v7: half as slow again as before, so that each land is lived in longer, its quests all done before the next;
    // and ten levels more in the new lands north and south)
    // (40 to 50, the Splitterlande: each level a long one, about a third of a zone's quests and its foes; 50 to 60, the
    // Dämmermark, longer still)
    const TABLE: [u32; 59] = [
        750, 1650, 3150, 5400, 6600, 6900, 7200, 7500, 7800, 8100, 9300, 9600, 9900, 10350, 10650, 13200, 13650, 14250, 14850, 15600, 16350, 17100,
        17850, 18750, 19650, 20550, 21450, 22500, 23550, 25000, 26500, 28000, 29500, 31000, 32500, 34000, 36000, 38000, 40000,
        46000, 49000, 52000, 55500, 59000, 63000, 67000, 71500, 76000, 81000,
        86000, 91000, 96500, 102000, 108000, 114000, 120500, 127000, 134000, 141000,
    ];
    TABLE.get(level.saturating_sub(1) as usize).copied().unwrap_or(141_000)
}

/// The highest level: 40 until the Splitterlande, 50 until the Dämmermark, 60 since.
pub const MAX_LEVEL: u32 = 60;
/// The highest level before the Dämmermark (the Splitterlande's end).
pub const SHATTERED_MAX_LEVEL: u32 = 50;
/// The highest level before the Splitterlande (the old tale's end; the guild's heroic halls are reckoned from it).
pub const OLD_MAX_LEVEL: u32 = 40;

/// Base XP for killing a same-level normal enemy.
pub fn mob_xp(level: u32) -> f32 {
    40.0 + 10.0 * level as f32
}

pub fn quest_xp(def: &QuestDef) -> u32 {
    let level_scale = 0.6 + 0.04 * def.level as f32;
    (mob_xp(def.level) * 11.0 * def.xp_mult * level_scale) as u32
}

/// Standing with the Splitterwacht (the five towns of the Splitterlande) a quest brings: its own, or that of its land
/// (the tale's quests more than the others).
pub fn rep_reward(def: &QuestDef) -> u32 {
    if def.rep > 0 {
        def.rep
    } else if def.zone.shattered() || def.zone.dusk_mark() {
        if def.story { 250 } else { 150 }
    } else {
        0
    }
}

/// Whose standing a quest raises: the Dämmerwacht's for the quests of the Dämmermark, else the Splitterwacht's.
pub fn rep_faction(def: &QuestDef) -> &'static str {
    if def.zone.dusk_mark() { "Dämmerwacht" } else { "Splitterwacht" }
}

/// The ranks of standing with the Splitterwacht: from how much on.
pub const REP_RANKS: [(u32, &str); 5] = [(0, "Neutral"), (3000, "Freundlich"), (9000, "Wohlwollend"), (21000, "Respektiert"), (42000, "Ehrfürchtig")];

/// The rank of a standing, how far into it, and how much the rank holds (none at the highest).
pub fn rep_rank(rep: u32) -> (&'static str, u32, Option<u32>) {
    let i = REP_RANKS.iter().rposition(|r| rep >= r.0).unwrap_or(0);
    let (from, name) = REP_RANKS[i];
    (name, rep - from, REP_RANKS.get(i + 1).map(|n| n.0 - from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::spawns::{CAMPS, NODES};
    use std::collections::{HashMap, HashSet};

    /// Every quest variant has its one definition.
    #[test]
    fn every_quest_defined_once() {
        let src = include_str!("quests.rs");
        let body = &src[src.find("pub enum Q {").unwrap() + 12..];
        let body = &body[..body.find('}').unwrap()];
        let names: Vec<&str> = body.lines().map(|l| l.trim().trim_end_matches(',')).filter(|l| !l.is_empty() && !l.starts_with("//")).collect();
        let defined: Vec<String> = QUESTS.iter().map(|d| format!("{:?}", d.id)).collect();
        let set: HashSet<&String> = defined.iter().collect();
        assert_eq!(set.len(), defined.len(), "a quest is defined twice");
        for n in &names {
            assert!(defined.iter().any(|d| d == n), "no definition for Q::{n}");
        }
        assert_eq!(names.len(), defined.len());
    }

    /// The chains have no loops, every quest can be reached, and nothing asks for a quest of a much higher level.
    #[test]
    fn chains_reachable_and_ordered() {
        let mut done: HashSet<Q> = HashSet::new();
        let mut left: Vec<&QuestDef> = QUESTS.iter().collect();
        while !left.is_empty() {
            let before = left.len();
            left.retain(|d| {
                if d.prereq.iter().all(|p| done.contains(p)) {
                    done.insert(d.id);
                    false
                } else {
                    true
                }
            });
            assert!(left.len() < before, "unreachable quests: {:?}", left.iter().map(|d| d.id).collect::<Vec<_>>());
        }
        let mut bad = Vec::new();
        for d in QUESTS {
            for p in d.prereq {
                let pl = def(*p).min_level;
                if pl > d.min_level {
                    bad.push(format!("{:?} (min {}) needs {:?} (min {})", d.id, d.min_level, p, pl));
                }
            }
            assert!(d.min_level <= d.level, "{:?}", d.id);
            assert!(d.level <= MAX_LEVEL, "{:?}", d.id);
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// What a quest asks for is there to be found, near where its map hint points.
    #[test]
    fn objectives_exist_near_their_area() {
        let near = |c: Vec2, r: f32, d: &QuestDef| d.area.is_none_or(|(a, ar)| a.distance(c) <= ar + r + 25.0);
        let mut by_enemy: HashMap<En, Vec<(Vec2, f32)>> = HashMap::new();
        for c in CAMPS {
            by_enemy.entry(c.enemy).or_default().push((c.center, c.radius));
        }
        // (and in the dungeons: their masters, and the foes of their halls)
        for d in crate::data::dungeons::DUNGEONS.iter() {
            for (b, at) in d.bosses {
                let w = d.world(*at);
                by_enemy.entry(*b).or_default().push((Vec2::new(w.x, w.z), 0.0));
            }
            for p in d.packs {
                for (en, _) in p.mobs {
                    let w = d.world(p.at);
                    by_enemy.entry(*en).or_default().push((Vec2::new(w.x, w.z), 3.0));
                }
            }
        }
        for d in QUESTS {
            let _ = crate::data::npcs::def(d.giver);
            let _ = crate::data::npcs::def(d.turnin);
            for o in d.objs {
                match o {
                    Obj::Kill { enemies, .. } | Obj::Collect { from: enemies, .. } => {
                        let spots: Vec<_> = enemies.iter().flat_map(|e| by_enemy.get(e).cloned().unwrap_or_default()).collect();
                        assert!(!spots.is_empty(), "{:?}: nobody spawns {:?}", d.id, enemies);
                        if d.zone != ZoneId::Crypt && d.zone != ZoneId::Lake {
                            assert!(spots.iter().any(|(c, r)| near(*c, *r, d)), "{:?}: {:?} spawn far from the quest area", d.id, enemies);
                        }
                    }
                    Obj::Gather { node, .. } => {
                        let spots: Vec<_> = NODES.iter().filter(|n| n.kind == *node).collect();
                        assert!(!spots.is_empty(), "{:?}: no {:?} nodes", d.id, node);
                        assert!(spots.iter().any(|n| near(n.center, n.radius, d)), "{:?}: {:?} far from the quest area", d.id, node);
                    }
                    // (talking needs no area: the map points at the person, wherever their town has put them)
                    Obj::Talk { .. } => {}
                    Obj::Use { .. } | Obj::Defend { .. } | Obj::Hunt { .. } => {
                        let (c, r) = o.place().unwrap();
                        assert!(near(c, r, d), "{:?}: {} far from the quest area", d.id, o.label());
                    }
                    Obj::Explore { .. } | Obj::Clear { .. } | Obj::Courier { .. } => {}
                }
            }
        }
    }
}
