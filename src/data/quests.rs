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
        text: "Ruhig. Der Aschenriss hat gestern das halbe Feld verschluckt und Euch dazu – wir zogen Euch für tot heraus. Nun atmet Ihr, und unter Eurer Haut glimmt es. Die Weltenglut ist vor drei Generationen in die Tiefe gesackt; ein Funke von ihr steckt jetzt in Euch.\n\nDer Glutschrein hinter mir zeigt, ob ich recht habe. Legt die Hand darauf.",
        summary: "Legt die Hand auf den Glutschrein in Kohlstatt.",
        progress: "Er beißt nicht. Er ist das Letzte hier, das noch warm ist.",
        complete: "Er hat geantwortet. Dann seid Ihr ein Glutgeweckter, der erste im Glimmtal seit drei Generationen. Manche hier werden hoffen, andere die Tür verriegeln – beide haben ihre Gründe.",
        objs: &[Obj::Gather { node: NodeKind::EmberShrine, count: 1, label: "Hand auf Glutschrein gelegt" }],
        area: area(-240.0, 294.0, 8.0),
        ..q(Q::Awakening, "Funke im Leib", 1, Meadow, Npc::Maren, Npc::Maren)
    },
    QuestDef {
        story: true, xp_mult: 0.5, gold: 10, prereq: &[Q::Awakening],
        text: "Müßig lässt Kohlstatt keinen, auch Euch nicht. Seit die Asche fällt, wird das Getier wild, und Hauptmann Garrik fehlen die Leute.\n\nEr steht am Nordtor. Nennt ihm meinen Namen, dann hört er zu.",
        summary: "Meldet Euch bei Hauptmann Garrik am Nordtor von Kohlstatt.",
        progress: "",
        complete: "Der aus dem Riss, ja? Die Älteste bürgt für Euch, das reicht mir fürs Erste. Verrußt mir nicht, dann kommen wir miteinander aus.",
        objs: &[Obj::Talk { npc: Npc::Roderick, label: "Bei Hauptmann Garrik gemeldet" }],
        area: area(-240.0, 222.0, 8.0),
        ..q(Q::ReportNorthGate, "Ein Funke für die Wache", 1, Meadow, Npc::Maren, Npc::Roderick)
    },
    QuestDef {
        story: true, prereq: &[Q::ReportNorthGate], gold: 50, xp_mult: 1.2, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Gut, dass Ihr da seid. Unter der alten Mühle im Osten ist der Boden aufgebrochen. Seit drei Nächten quillt Asche aus der Gruft darunter, und die Toten der Müllersleute liegen nicht mehr still.\n\nSteigt hinab, ehe es mehr werden. Die Glut knetet dort unten den Fels: Die Gänge ordnen sich bei jedem Abstieg neu, also traut keiner Karte. Kommt wieder, wenn die Gruft geräumt ist.",
        summary: "Räumt die Mahlsteingruft unter der alten Mühle östlich von Kohlstatt.",
        progress: "Qualmt die Mühle noch?",
        complete: "Ihr lebt, und aus der Mühle steigt keine Asche mehr. Dann taugt der Funke in Euch zu etwas. Nehmt Euch, was Ihr braucht.",
        objs: &[Obj::Clear { dungeon: Some(super::dungeons::DungeonId::MillCrypt), heroic: false, count: 1, label: "Mahlsteingruft geräumt" }],
        area: area(-24.0, 256.0, 10.0),
        min_level: 1,
        ..q(Q::FirstDescent, "Der erste Abstieg", 3, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::ReportNorthGate], gold: 40, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Auf den Goldähren-Feldern östlich des Dorfes wühlen Krustenschweine das Korn um. Früher lief so ein Tier vor jedem Hütejungen davon. Jetzt haben sie Ruß im Fell und keine Furcht mehr.\n\nSechs davon müssen weg. Zeigt mir, was der Funke in Euch taugt.",
        summary: "Erlegt 6 Krustenschweine auf den Goldähren-Feldern östlich von Kohlstatt.",
        progress: "Kolja zählt seine Ähren. Zählt Ihr die Schweine.",
        complete: "Sechs weniger. Kolja wird trotzdem jammern, nur leiser. Nehmt Euch, was Ihr brauchen könnt.",
        objs: &[Obj::Kill { enemies: &[Boar], count: 6, label: "Krustenschweine erlegt" }],
        area: area(-165.0, 300.0, 40.0),
        ..q(Q::BristlePlague, "Ruß im Borstenkleid", 2, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 1, gold: 35, reward: Reward::Potions(3),
        text: "Wo noch ein Rest Wärme im Boden sitzt, wachsen Sonnenblüten, gelb wie Glut. Jedes Jahr werden es weniger, und ohne sie koche ich nur bitteres Wasser.\n\nDie Wache schleppt mir täglich Gebissene herein, und mein Regal ist leer. Sechs Blüten aus dem Tal, mehr verlange ich nicht.",
        summary: "Pflückt 6 Sonnenblüten im Glimmtal.",
        progress: "Haltet nach Gelb Ausschau. Viel anderes Gelb gibt es im Tal nicht mehr.",
        complete: "Sechs, und keine zerdrückt. Das gibt einen vollen Kessel. Nehmt mit, was Ihr braucht – Ihr seht mir aus wie jemand, der bald gebissen wird.",
        objs: &[Obj::Gather { node: NodeKind::SunBloom, count: 6, label: "Sonnenblüten gepflückt" }],
        area: area(-205.0, 205.0, 50.0),
        ..q(Q::SunBlooms, "Gelb im Grau", 2, Meadow, Npc::Helga, Npc::Helga)
    },
    QuestDef {
        prereq: &[Q::BristlePlague], gold: 60, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::MainHand]),
        text: "Westlich des Dorfes liegt der Wolfshain, und die Graupelzwölfe darin kommen inzwischen bei Tag bis an die Zäune. Hunger ist das nicht. Sie fürchten kein Feuer mehr.\n\nErlegt acht von ihnen und bringt mir fünf Wolfspelze. Ich will sehen, wie tief der Ruß im Fell sitzt.",
        summary: "Tötet 8 Graupelzwölfe im Wolfshain westlich von Kohlstatt und bringt 5 Wolfspelze.",
        progress: "Heute Nacht standen sie wieder am Zaun.",
        complete: "Grau bis auf die Haut. Also ist es der Ruß und kein harter Winter. Und Ihr habt noch alle Finger – das merke ich mir.",
        objs: &[
            Obj::Kill { enemies: &[Wolf], count: 8, label: "Graupelzwölfe getötet" },
            Obj::Collect { key: "q_wolfpelt", name: "Wolfspelz", glyph: Glyph::Paw, count: 5, from: &[Wolf], chance: 0.6 },
        ],
        area: area(-330.0, 170.0, 42.0),
        ..q(Q::WolfPlague, "Zähne am Zaun", 3, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 2, gold: 45, reward: Reward::Choice(&[Slot::Head, Slot::Ring, Slot::Neck]),
        text: "Der Brunnen am Feldrand, oben an der Schlammsenke – mein Großvater hat ihn gegraben, und das Wasser hat nie nach etwas anderem geschmeckt als nach Stein. Jetzt kommt der Eimer grün herauf. Tümpelschleime kriechen aus der Senke, seit der Boden dort kalt ist, und der Schacht ist voll von ihrem Zeug.\n\nAcht müssen weg, sonst ist er morgen wieder zu. Danach räumt mir den Brunnen frei. Und gebt acht: Aus einem werden zwei, wenn man ihn zerhaut.",
        summary: "Erschlagt 8 Tümpelschleime in der Schlammsenke und macht Koljas Brunnen oben am Feldrand frei.",
        progress: "Ich zieh den Eimer gar nicht erst hoch.",
        complete: "So seht Ihr also aus, wenn Ihr gearbeitet habt. Der Eimer kommt klar herauf – das vergess ich Euch nicht.",
        objs: &[
            Obj::Kill { enemies: &[Slime], count: 8, label: "Tümpelschleime erschlagen" },
            Obj::Use { x: -188.0, z: 193.0, verb: "Brunnen freiräumen", label: "Brunnen freigeräumt", look: SpotLook::SlimedWell },
        ],
        area: area(-160.0, 175.0, 40.0),
        ..q(Q::WellTrouble, "Was im Schacht sitzt", 3, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        prereq: &[Q::BorderStones], gold: 80, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::OffHand]),
        text: "Hinter der Schlammsenke lagern Schlammlinge. Die haben früher Reusen geplündert und sind vor jedem Hofhund gerannt. Jetzt stehen Schamanen bei ihnen, die sich Ruß ins Gesicht schmieren, und das Pack rennt nicht mehr.\n\nVon selbst kommt so etwas nicht. Räumt das Lager auf: acht Schlammlinge, drei Schlammling-Schamanen.",
        summary: "Tötet 8 Schlammlinge und 3 Schlammling-Schamanen im Lager hinter der Schlammsenke.",
        progress: "Ihr Lager qualmt noch. Also seid Ihr nicht fertig.",
        complete: "Keiner ist gerannt, sagt Ihr? Das haben sie sich nicht selbst beigebracht. Irgendwer steht über ihnen.",
        objs: &[
            Obj::Kill { enemies: &[Mudling], count: 8, label: "Schlammlinge erschlagen" },
            Obj::Kill { enemies: &[MudShaman], count: 3, label: "Schamanen erschlagen" },
        ],
        area: area(-128.0, 150.0, 38.0),
        ..q(Q::Mudlings, "Ruß im Gesicht", 4, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::WellTrouble], gold: 70, reward: Reward::Choice(&[Slot::Feet, Slot::Trinket, Slot::Shoulders]),
        text: "Der Boden gibt jedes Jahr weniger her, also heb ich das beste Korn für die Aussaat auf. Sechs Saatbeutel, und die Schlammlinge haben sie mir nachts aus der Scheune getragen. Alle sechs!\n\nNehmt sie ihnen wieder ab, sonst steht im Frühjahr nur Asche auf dem Acker.",
        summary: "Nehmt den Schlammlingen 6 Saatbeutel wieder ab.",
        progress: "Ich zähl jeden Abend nach. Es bleiben null Beutel.",
        complete: "Lasst sehen … trocken, nichts angefressen. Dann wird gesät, Asche hin oder her. Habt Dank, ehrlich.",
        objs: &[Obj::Collect { key: "q_seed", name: "Saatbeutel", glyph: Glyph::Bag, count: 6, from: &[Mudling, MudShaman], chance: 0.55 }],
        area: area(-128.0, 150.0, 38.0),
        ..q(Q::StolenSeed, "Wintersaat", 4, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        prereq: &[Q::Mudlings], story: true, gold: 150, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Meine Späher haben den gefunden, der über den Schlammlingen steht: Suhlbart, doppelt so groß wie sie und selbsternannter Schlammkönig. Um den Hals trägt er ein Amulett, schwarz, mit einem Glimmen in der Mitte.\n\nEr sitzt in Suhlbarts Pfuhl, östlich der Senke. Er schleudert Schlamm: Wo der Boden rot aufglüht, steht Ihr besser nicht mehr.",
        summary: "Besiegt Suhlbart den Schlammkönig in Suhlbarts Pfuhl östlich der Schlammsenke.",
        progress: "Solange er in seinem Pfuhl sitzt, kommen neue nach.",
        complete: "Eine schwarze Hand mit glühendem Handteller. Das hat kein Schlammling geschnitzt, das ist das Zeichen der Rußigen. Die Älteste muss das sehen.",
        objs: &[Obj::Kill { enemies: &[Grubbel], count: 1, label: "Suhlbart besiegt" }],
        area: area(-110.0, 120.0, 22.0),
        ..q(Q::Grubbel, "Die Hand im Schlamm", 5, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        min_level: 4, gold: 140, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Setzt Euch, die Geschichte kostet nichts. Im Südwesten haust ein Bär in seiner Höhle, Aschenbrumm. Er soll schon gebrummt haben, als die Glut noch oben war, und mit jedem Aschewinter wird sein Pelz grauer und er selbst größer. Sagt man. Ich sage es auch, es verkauft Bier.\n\nNur kommen die Köhler von dort nicht mehr alle heim. Wenn er sich auf die Hinterbeine stellt, dann steht nicht davor.",
        summary: "Erlegt den alten Bären Aschenbrumm in seiner Höhle im Südwesten des Glimmtals.",
        progress: "Ihr seid noch in einem Stück. Dann wart Ihr noch nicht bei ihm.",
        complete: "Aschenbrumm, tot? Dreißig Jahre erzähle ich von ihm und habe ihn nie gesehen. Ab heute erzähle ich von Euch – das Ende ist besser.",
        objs: &[Obj::Kill { enemies: &[Altgrimm], count: 1, label: "Aschenbrumm erlegt" }],
        area: area(-342.0, 300.0, 22.0),
        ..q(Q::Altgrimm, "Aschgrauer Pelz", 6, Meadow, Npc::Wenzel, Npc::Wenzel)
    },
    QuestDef {
        prereq: &[Q::Grubbel], story: true, gold: 60, min_level: 5, xp_mult: 0.8,
        text: "Die schwarze Hand. So zeichnet sich der Rußkult – Leute, die glauben, die Glut sei gerufen worden, und die ihr in die Tiefe folgen wollen. Dass Schlammlinge für sie laufen, ist neu.\n\nWaldhüterin Sylva schreibt mir von Rissen im Rußwald, die sich nachts auftun. Das passt zusammen. Nehmt die Straße nach Norden bis Rußwacht und erzählt ihr alles.",
        summary: "Folgt der Straße nach Norden bis Rußwacht und sprecht mit Waldhüterin Sylva.",
        progress: "",
        complete: "Die Hand kenne ich. Sie ist in die Stämme gebrannt, überall, wo hier der Boden aufreißt. Ihr seid also der aus dem Riss – gut. Einen wie Euch können wir brauchen.",
        objs: &[Obj::Talk { npc: Npc::Sylva, label: "Mit Waldhüterin Sylva gesprochen" }],
        area: area(-212.0, -186.0, 10.0),
        ..q(Q::CallOfTheForest, "Das Zeichen der Rußigen", 6, Meadow, Npc::Maren, Npc::Sylva)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::WolfPlague], gold: 60, xp_mult: 1.3, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Feet]),
        text: "Um die Schlammsenke stehen drei Grenzsteine, einer im Westen, einer im Norden, einer im Osten. Die Ältesten vor Yrle haben Glutrunen hineingeschlagen, und solange die warm waren, blieb im Schlamm, was in den Schlamm gehört.\n\nMit der Glut sind auch die Runen erkaltet. Meine Leute können die Hand darauflegen, bis sie blau wird, es rührt sich nichts. Bei Euch sollte das anders sein. Erneuert alle drei, ehe wir uns die Schlammlinge vornehmen.",
        summary: "Erneuert die Runen an den 3 Grenzsteinen rund um die Schlammsenke.",
        progress: "Westen, Norden, Osten. Hand drauf und warten, bis der Stein antwortet.",
        complete: "Drei Lichter am Rand der Senke, die Torwache hat mitgezählt. Das hat hier seit meinem Großvater keiner gesehen. Jetzt zu denen, die dahinter hausen.",
        objs: &[
            Obj::Use { x: -202.0, z: 162.0, verb: "Rune erneuern", label: "Rune im Westen erneuert", look: SpotLook::RuneStone },
            Obj::Use { x: -162.0, z: 128.0, verb: "Rune erneuern", label: "Rune im Norden erneuert", look: SpotLook::RuneStone },
            Obj::Use { x: -110.0, z: 182.0, verb: "Rune erneuern", label: "Rune im Osten erneuert", look: SpotLook::RuneStone },
        ],
        area: area(-158.0, 160.0, 44.0),
        ..q(Q::BorderStones, "Kalte Runen", 4, Meadow, Npc::Roderick, Npc::Roderick)
    },
    QuestDef {
        prereq: &[Q::BristlePlague], gold: 50, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Hands, Slot::Legs, Slot::Chest]),
        text: "Seit Ihr unter den Schweinen aufgeräumt habt, gehen die Knechte wieder hinaus. Viel steht nicht auf dem Halm, die Ähren werden jedes Jahr kürzer, aber was da ist, muss heute auf den Wagen. Es riecht nach Aschefall.\n\nDie Krustenschweine kommen, sobald geschnitten wird. Stellt Euch auf den Goldähren-Feldern an den Erntewagen und haltet sie ab, bis geladen ist. Mit drei Rotten rechne ich.",
        summary: "Haltet am Erntewagen auf den Goldähren-Feldern 3 Rotten Krustenschweine ab.",
        progress: "Geschnitten wird erst, wenn Ihr am Wagen steht.",
        complete: "Alles drauf, nichts zertrampelt. Kürzere Ähren als letztes Jahr, aber es sind unsere. Nehmt, verdient habt Ihr's.",
        objs: &[Obj::Defend { x: -132.0, z: 322.0, radius: 12.0, foes: &[Boar], waves: 3, label: "Rotten abgewehrt", guard: Guarded::HarvestWagon }],
        area: area(-132.0, 322.0, 18.0),
        ..q(Q::Harvest, "Ein Wagen voll Korn", 3, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        min_level: 3, gold: 80, xp_mult: 1.2, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]),
        text: "Die Bauern erzählen von einem Keiler an der Oststraße, hinter den Goldähren-Feldern. Drahtborste heißt er bei ihnen, weil an seinem Rücken schon eine Sense und zwei Spieße stumpf geworden sind. Ruß härtet Eisen, das weiß jede Schmiedin. Dass er auch Borsten härtet, will ich sehen.\n\nErlegt ihn. Scharrt er und senkt den Schädel, dann kommt er geradeaus – ein Schritt zur Seite, kein Zurückweichen.",
        summary: "Spürt an der Oststraße hinter den Goldähren-Feldern den Keiler Drahtborste auf und erlegt ihn.",
        progress: "Keine Scharte in der Klinge? Dann wart Ihr noch nicht bei ihm.",
        complete: "Zeigt her. Tatsächlich, die Feile greift kaum. Ruß im Tier, wer hätte das gedacht. Dafür bekommt Ihr von mir etwas Ordentliches.",
        objs: &[Obj::Hunt { en: Boar, name: "Drahtborste", x: -88.0, z: 262.0, label: "Drahtborste erlegt" }],
        area: area(-90.0, 260.0, 26.0),
        ..q(Q::IronBristle, "Wilruns Neugier", 5, Meadow, Npc::Brunhild, Npc::Brunhild)
    },
    QuestDef {
        prereq: &[Q::StolenSeed], excludes: &[Q::PunishSlickfinger], gold: 55, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Hands, Slot::Neck, Slot::Head]),
        text: "Am Ostrand der Schlammsenke hockt ein Schlammling im Schilf, nicht größer als ein Wassereimer. Die Kinder rufen ihn Glitschfinger. Er hat Koljas Saat mitgetragen, das streite ich nicht ab. Aber er trägt keinen Ruß im Gesicht, und dafür haben ihn die eigenen Leute aus dem Lager geprügelt.\n\nKolja will ihn tot sehen. Ich sehe einen, der noch Angst hat, und das ist in diesen Jahren beinahe ein gutes Zeichen. Legt ihm ein Brot hin und geht wieder.",
        summary: "Legt am Ostrand der Schlammsenke ein Brot für Glitschfinger hin und verschont ihn.",
        progress: "Tretet sacht auf. Der rennt schon, wenn ein Frosch hustet.",
        complete: "Er hat es geholt, während Ihr noch hinsaht? Dann traut er Euch mehr als seinesgleichen. Kolja wird brummen und es überleben. Das hier liegt seit Jahren bei mir herum – Ihr könnt mehr damit anfangen.",
        objs: &[Obj::Use { x: -95.0, z: 180.0, verb: "Brot hinlegen", label: "Brot für Glitschfinger abgelegt", look: SpotLook::OfferingStump }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::SpareSlickfinger, "Ein Laib im Schilf", 5, Meadow, Npc::Helga, Npc::Helga)
    },
    QuestDef {
        prereq: &[Q::StolenSeed], excludes: &[Q::SpareSlickfinger], gold: 55, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Feet, Slot::Ring, Slot::Legs]),
        text: "Einer fehlt mir noch. Glitschfinger rufen ihn die Kinder, als wär er ein Hofhund. Im Schilf am Ostrand der Senke sitzt er, und ich hab ihn in jener Nacht gesehen, meinen Beutel auf dem Buckel.\n\nSaskia meint, der Kleine sei harmlos. Meine Saat war auch harmlos! Wer einmal stiehlt, kommt wieder. Stellt ihn, und zwar so, dass er nicht wiederkommt.",
        summary: "Stellt den Schlammling Glitschfinger im Schilf am Ostrand der Schlammsenke.",
        progress: "Lasst Euch von seiner Größe nicht einwickeln. Der beißt.",
        complete: "Vorbei? Gut. Schön ist das nicht, aber von schönen Dingen wird kein Hof satt. Saskia zeigt mir jetzt tagelang den Rücken. Nehmt das, ich hatte es für Notzeiten weggelegt – die sind ja nun da.",
        objs: &[Obj::Hunt { en: Mudling, name: "Glitschfinger", x: -95.0, z: 180.0, label: "Glitschfinger gestellt" }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::PunishSlickfinger, "Einer läuft noch frei", 5, Meadow, Npc::Tobin, Npc::Tobin)
    },
    QuestDef {
        min_level: 3, gold: 60, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Neck]),
        text: "Meine Kutsche nach Rußwacht ist überfällig, und heute früh kam eins der Pferde allein zurück, grau von Asche bis zum Widerrist. Ein Köhler sagt, der Wagen liegt auf der Seite an der Nordstraße, ein Stück vor dem Wolfshain. Den Kutscher hat er oben aus einer Eiche rufen hören.\n\nUnten warten Graupelzwölfe. Fünf müsst Ihr wohl vertreiben, ehe einer an den Wagen kommt. Dann holt den Postsack heraus – die Briefe der Ältesten sollen in keinem Wolfsmagen enden.",
        summary: "Vertreibt 5 Graupelzwölfe an der Nordstraße beim Wolfshain und bergt den Postsack aus der Kutsche.",
        progress: "Der Kutscher hält es da oben schon aus. Die Briefe nicht.",
        complete: "Angenagt, aber verschnürt, und die Siegel sind ganz. Der Kutscher läuft zu Fuß heim? Geschieht ihm recht. Habt Dank, Glutgeweckter.",
        objs: &[
            Obj::Kill { enemies: &[Wolf], count: 5, label: "Graupelzwölfe vertrieben" },
            Obj::Use { x: -266.0, z: 126.0, verb: "Postsack bergen", label: "Postsack geborgen", look: SpotLook::OverturnedCoach },
        ],
        area: area(-274.0, 120.0, 28.0),
        ..q(Q::OverturnedCoach, "Post für Rußwacht", 5, Meadow, Npc::JorinHerdmoor, Npc::JorinHerdmoor)
    },
    QuestDef {
        prereq: &[Q::SpareSlickfinger], gold: 45, xp_mult: 0.7, reward: Reward::Potions(3),
        text: "Er war da, im Morgengrauen! Glitschfinger, am Ostrand der Senke, an dem Stumpf im Schilf, auf den Ihr das Brot gelegt habt. Er hat etwas abgestellt, ganz behutsam, und war fort, ehe ich rufen konnte.\n\nVon weitem sah es aus wie einer von Koljas Saatbeuteln. Hebt den Beutel auf und tragt ihn zu Kolja. Von mir nimmt der Sturkopf so etwas nicht an.",
        summary: "Hebt Glitschfingers Beutel am Ostrand der Schlammsenke auf und bringt ihn Bauer Kolja.",
        progress: "Nun lauft schon, ehe ihn sich ein anderer holt!",
        complete: "Mein Knoten. Mein Sack. Und voll bis zum Rand … Hm. Dann hat der Kleine mehr Anstand als mancher im Dorf. Soll er sein Brot kriegen. Aber von mir habt Ihr das nicht gehört, und Saskia schon gar nicht.",
        objs: &[Obj::Use { x: -95.0, z: 180.0, verb: "Beutel aufheben", label: "Glitschfingers Beutel aufgehoben", look: SpotLook::SeedBag }],
        area: area(-95.0, 180.0, 14.0),
        ..q(Q::SlickfingersGift, "Was der Kleine brachte", 6, Meadow, Npc::Helga, Npc::Tobin)
    },
    // ==================================================================== Flüsterwald
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 120, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Head]),
        text: "Der Ruß hält die Gelege der Rußfadenspinnen warm, kein Frost dünnt sie mehr aus. Dreimal so viele Schlüpflinge wie im Vorjahr, ich habe gezählt! Zwei Waldläufer fehlen seither auch.\n\nGeht nach Osten in den Netzgrund: acht Spinnen weniger, und fünf ihrer Eiernetze ins Feuer, ehe sie aufplatzen.",
        summary: "Erlegt 8 Rußfadenspinnen im Netzgrund östlich von Rußwacht und verbrennt 5 Eiernetze.",
        progress: "Zählt mit, ja? Ich führe Buch.",
        complete: "Acht und fünf, ich trage es ein. Schade um die Gelege, rein vom Forschen her – aber die Waldläufer sind mir dann doch lieber.",
        objs: &[
            Obj::Kill { enemies: &[Spider], count: 8, label: "Rußfadenspinnen erlegt" },
            Obj::Gather { node: NodeKind::WebSac, count: 5, label: "Eiernetze verbrannt" },
        ],
        area: area(-140.0, -100.0, 42.0),
        ..q(Q::WebHollow, "Was im Netzgrund schlüpft", 7, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 120, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Die Knorrlinge im Moosgrund haben den Wald gehegt, ehe es Rußwacht gab. Ihre Wurzeln reichen zu tief: Sie haben von der abgesackten Glut getrunken. Nun ist ihr Kernholz schwarz, und sie schlagen nach allem, was atmet.\n\nAcht sind verloren. Fällt sie – ich bringe es nicht über mich.",
        summary: "Fällt 8 Knorrlinge im Moosgrund westlich von Rußwacht.",
        progress: "Ich höre sie bis hierher knarren.",
        complete: "Dann stehen sie jetzt still. Ich setze Schösslinge an ihre Stelle und hoffe, dass deren Wurzeln flacher bleiben.",
        objs: &[Obj::Kill { enemies: &[Treant], count: 8, label: "Knorrlinge gefällt" }],
        area: area(-320.0, -110.0, 42.0),
        ..q(Q::Thornlings, "Verrußtes Kernholz", 7, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], gold: 100, reward: Reward::Potions(4),
        text: "Leuchtpilze wachsen nur, wo Glutdunst aus der Erde steigt. Früher fand ich drei Stück im Jahr. Heute stolpere ich über sie! Entweder wird der Wald wärmer, oder jemand reißt ihn von unten auf.\n\nHolt mir acht davon. Blauviolett, sie schimmern noch am hellen Tag – Ihr findet sie.",
        summary: "Pflückt 8 Leuchtpilze, die überall im Rußwald aus dem Boden schimmern.",
        progress: "Nicht quetschen, sonst stäuben sie.",
        complete: "Hm. Ruß in den Lamellen, bei jedem einzelnen! Die stehen nicht über Glutdunst, die stehen über frischen Rissen – da gräbt jemand unter unserem Wald. Nehmt Euch von meinen Tränken, was Ihr braucht.",
        objs: &[Obj::Gather { node: NodeKind::GlowShroom, count: 8, label: "Leuchtpilze gesammelt" }],
        area: area(-280.0, -60.0, 60.0),
        ..q(Q::GlowShrooms, "Was aus dem Boden leuchtet", 8, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], min_level: 7, gold: 140, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "Seit die Äcker grau sind, holt sich mancher sein Brot mit der Axt. Am Banditenpass im Osten halten sie jeden Wagen nach Rußwacht an. Das letzte Mehl kam vor vierzehn Tagen.\n\nZehn müssen fallen. Zuerst ihre Schützen, die verfehlen selten.",
        summary: "Erschlagt 10 Wegelagerer am Banditenpass im Osten des Rußwalds.",
        progress: "Noch rollt kein Wagen.",
        complete: "Zehn. Ich hab vom Kamm aus mitgezählt. Der Rest überlegt sich das mit dem Wegzoll, und die Fuhrleute spannen wieder an.",
        objs: &[Obj::Kill { enemies: &[Bandit, BanditArcher], count: 10, label: "Wegelagerer erschlagen" }],
        area: area(-92.0, -250.0, 36.0),
        ..q(Q::Highwaymen, "Wegzoll am Banditenpass", 8, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::CallOfTheForest], min_level: 7, gold: 130, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Neck]),
        text: "Was sie am Pass abgefangen haben, steht in ihrem Lager: sechs Kisten mit unserem Brandzeichen. Lampenöl, Bogensehnen, Leinen für die Verwundeten.\n\nTragt sie heraus, ehe das Zeug verschachert ist.",
        summary: "Holt die 6 Vorratskisten der Rußwacht aus dem Banditenlager zurück.",
        progress: "Edda zählt schon die Kerzenstummel.",
        complete: "Alle sechs, das Brandzeichen noch drauf. Edda wird zum ersten Mal seit Wochen nicht fluchen.",
        objs: &[Obj::Gather { node: NodeKind::SupplyCrate, count: 6, label: "Vorratskisten geborgen" }],
        area: area(-92.0, -250.0, 36.0),
        ..q(Q::StolenSupplies, "Der Brand von Rußwacht", 8, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::Highwaymen], story: true, gold: 90, xp_mult: 0.8,
        text: "Wendel und ich kundschaften seit elf Wintern zusammen. Vor drei Nächten ging er zum Hexenkreis im Norden: alte Steine, um die der Boden neuerdings warm ist. Er wollte nur zählen, wer dort aus und ein geht.\n\nSeht für mich nach. Und stehen Kutten zwischen den Steinen, dann bleibt am Rand.",
        summary: "Seht im Hexenkreis, dem Steinkreis im Norden des Rußwalds, nach Wendel.",
        progress: "",
        complete: "Sein Bogen, die Sehne durchgeschmort. Und auf den Steinen eine schwarze Hand mit glühendem Handteller … Die Rußigen. Wendel kommt nicht wieder. Sylva muss das hören.",
        objs: &[Obj::Explore { x: -130.0, z: -330.0, radius: 18.0, label: "Hexenkreis ausgekundschaftet" }],
        area: area(-130.0, -330.0, 18.0),
        ..q(Q::WitchCircle, "Wendels letzte Fährte", 9, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        prereq: &[Q::WitchCircle], story: true, gold: 160, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Ruß-Akolythen heißen sie bei uns, nach den Rußtüchern vor ihren Gesichtern. Im Hexenkreis reißen sie den Boden auf, damit die Glut noch tiefer sackt – daher die schwarzen Knorrlinge, daher die Pilze.\n\nAcht müssen fallen. Sie schleudern Schattenblitze: Fallt ihnen ins Wort, oder bringt einen Stamm zwischen Euch und sie.",
        summary: "Besiegt 8 Ruß-Akolythen am Hexenkreis im Norden des Rußwalds.",
        progress: "Jede Nacht stehen mehr Kutten zwischen den Steinen.",
        complete: "Acht weniger, und der Boden dort zittert trotzdem weiter. Einer hält den Riss offen. Einer, der mehr weiß als sie alle zusammen.",
        objs: &[Obj::Kill { enemies: &[Acolyte], count: 8, label: "Akolythen besiegt" }],
        area: area(-130.0, -330.0, 32.0),
        ..q(Q::VeilCult, "Schwarze Hände im Steinkreis", 9, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::RitualStones], story: true, gold: 260, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Trinket]),
        text: "Ich kenne Kelbrand. In Kohlstatt hat er die versiegten Brunnen vermessen und irgendwann nicht mehr gefragt, wie man die Glut hält, sondern wohin sie will. Nun hält er den Riss im Hexenkreis offen.\n\nStellt ihn in der Mitte der Steine. Aus seinen Schattenkreisen tretet sofort heraus. Geht es mit ihm zu Ende, schreit er nach seinen Jüngern.",
        summary: "Besiegt Kelbrand den Hexer in der Mitte des Hexenkreises.",
        progress: "Der Riss steht offen. Also atmet er noch.",
        complete: "Der Riss im Hexenkreis fällt zu. Und das hier trug Kelbrand bei sich: Grabpläne. Die Rußigen suchen nach Splittern des Urfunkens, und einen vermuten sie unter der Rußgruft.\n\nAm Rand jeder Seite steht derselbe Name, hingekritzelt wie ein Stoßgebet: Tharvold. Das ist kein Hexer aus unserem Wald. Das ist der Mann, dem all diese Kutten gehorchen.",
        objs: &[Obj::Kill { enemies: &[Morthos], count: 1, label: "Kelbrand besiegt" }],
        area: area(-130.0, -335.0, 15.0),
        ..q(Q::Morthos, "Kelbrand der Hexer", 10, Forest, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        prereq: &[Q::WebHollow], min_level: 8, gold: 220, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Ich habe die Eiernetze nachgemessen. So viele legt kein gewöhnliches Tier! Die Waldläufer reden von einer Kokonmutter Zirrha, ganz hinten im Netzgrund, im Südosten, wo durch die Fäden kein Licht mehr fällt.\n\nSolange sie legt, verbrennen wir Netze bis ans Ende unserer Tage. Macht Schluss mit ihr. Und bleibt in Bewegung – wen sie einspinnt, der steht.",
        summary: "Erlegt Kokonmutter Zirrha tief im Netzgrund, im Südosten.",
        progress: "Legt sie noch? Dann lebt sie noch.",
        complete: "Tot! Und ich darf sie nicht einmal aufschneiden … Halt, ihr Hinterleib: viel zu schmal für solche Gelege. Zirrha war eine Tochter, nicht die Stammmutter. Die Alte hockt im Gespinstschlund. Waldläuferin Brisa, die an seinem Eingang wacht, predigt das seit Jahren, und ich habe gelacht. Erzählt ihr das nicht.",
        objs: &[Obj::Kill { enemies: &[WebQueen], count: 1, label: "Kokonmutter Zirrha erlegt" }],
        area: area(-110.0, -55.0, 20.0),
        ..q(Q::SilkMother, "Die Mutter der Gelege", 10, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::Morthos], story: true, gold: 500, xp_mult: 3.0, min_level: 9, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Im Nordwesten des Waldes, hinter dem alten Mausoleum, liegt die Rußgruft. Der Kult gräbt sich dorthin vor, und nun weiß ich, wonach: nach einem Splitter des Urfunkens, dem Kern der Weltenglut.\n\nDrei Tote halten ihn: Gebeinwächter Hordrik, die Schluchzende Witwe und Gruftherr Ozmund. Besiegt alle drei, ehe der Kult bei ihnen ist. Und nehmt Tränke mit.",
        summary: "Steigt in die Rußgruft im Nordwesten des Rußwalds und besiegt Hordrik, die Witwe und Ozmund.",
        progress: "Jede Nacht gräbt der Kult ein Stück weiter.",
        complete: "Ihr seid zurück, und ich spüre die Wärme bis hierher. Ein Splitter des Urfunkens. Jetzt wissen wir, wonach der Kult gräbt – und dass dies nicht der einzige sein wird.",
        objs: &[
            Obj::Kill { enemies: &[Vardok], count: 1, label: "Gebeinwächter Hordrik besiegt" },
            Obj::Kill { enemies: &[Widow], count: 1, label: "Die Schluchzende Witwe besiegt" },
            Obj::Kill { enemies: &[Azrhan], count: 1, label: "Gruftherr Ozmund besiegt" },
        ],
        area: area(-338.0, -300.0, 14.0),
        ..q(Q::HollowCrypt, "Der erste Splitter", 11, Crypt, Npc::Sylva, Npc::Sylva)
    },
    QuestDef {
        min_level: 10, gold: 0, reward: Reward::Mount, xp_mult: 0.8,
        text: "Wer so viel läuft wie Ihr, läuft sich die Sohlen durch. In meinem Stall steht ein Glutross ohne Reiter, gefohlt in der Nacht, als unter der Koppel der Riss aufging. Es scheut vor jedem. Vor Euch nicht, wette ich.\n\nEs frisst nur Sternenhafer vom Waldrand. Bringt fünf Büschel, und es geht mit Euch.",
        summary: "Schneidet am Waldrand 5 Büschel Sternenhafer für das Glutross.",
        progress: "Die Rispen glimmen blass. Im Aschefall sieht man sie am besten.",
        complete: "Da, es frisst Euch aus der Hand! Bei mir hat es das nie getan. Ruft es, wann immer Ihr es braucht – es kommt.",
        objs: &[Obj::Gather { node: NodeKind::StarOat, count: 5, label: "Sternenhafer gesammelt" }],
        area: area(-235.0, 20.0, 60.0),
        ..q(Q::EmberSteed, "Hafer für ein Glutross", 10, Forest, Npc::JorinDornwacht, Npc::JorinDornwacht)
    },
    QuestDef {
        prereq: &[Q::HollowCrypt], story: true, gold: 100, xp_mult: 0.8, min_level: 10,
        text: "Der Hexenkreis war nicht ihr einziges Grabloch. In den Plänen des Hexers stehen Frachtlisten: Hacken, Winden, Ketten – und Menschen, nach Köpfen gezählt. All das kommt übers Meer, an die Brandküste im Westen.\n\nDort ist seit dem Neumond das große Leuchtfeuer aus. Wo kein Licht brennt, sieht niemand, welche Schiffe anlegen. Hafenmeisterin Brina von Brandhafen hat um Hilfe geschickt. Nehmt die Weststraße, bis Ihr Salz riecht.",
        summary: "Reist auf der Weststraße nach Brandhafen und sprecht mit Hafenmeisterin Brina.",
        progress: "",
        complete: "Die Rußwacht schickt einen Glutgeweckten? Dann nimmt man uns dort ernster als im eigenen Rat. Schaut Euch den Hafen an: Boote auf dem Trockenen, die Hälfte der Leute fort, und am Kap ist es nachts schwarz wie in einem Kohlensack.",
        objs: &[Obj::Talk { npc: Npc::Brina, label: "Mit Hafenmeisterin Brina gesprochen" }],
        area: area(-664.0, 48.0, 10.0),
        ..q(Q::ToCinderhold, "Wo kein Licht mehr brennt", 11, Forest, Npc::Sylva, Npc::Brina)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::VeilCult], story: true, gold: 140, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Neck]),
        text: "In Wendels Köcher steckte ein Stück Birkenrinde, vollgekritzelt. Drei Steine im Hexenkreis tragen das Siegel der schwarzen Hand. Durch sie saugt ihr Hexer, ein gewisser Kelbrand, Glut aus dem Riss in den eigenen Leib.\n\nSolange die Steine ihn nähren, steht er nach jedem Hieb wieder auf. Brecht alle drei Siegel. Wendel hat teuer bezahlt, damit wir das wissen.",
        summary: "Brecht die 3 Siegel am Moosstein, Blutstein und Schattenstein im Hexenkreis.",
        progress: "Die Steine brummen wie ein Wespennest. Brecht sie trotzdem.",
        complete: "Alle drei. Ich hab vom Kamm aus gesehen, wie der Schein über den Steinen in sich zusammenfiel. Jetzt muss Kelbrand mit dem auskommen, was er im Leib hat. Meldet es Sylva – den Rest bestimmt sie.",
        objs: &[
            Obj::Use { x: -154.0, z: -326.0, verb: "Siegel brechen", label: "Siegel am Moosstein gebrochen", look: SpotLook::MossStone },
            Obj::Use { x: -106.0, z: -336.0, verb: "Siegel brechen", label: "Siegel am Blutstein gebrochen", look: SpotLook::BloodStone },
            Obj::Use { x: -128.0, z: -306.0, verb: "Siegel brechen", label: "Siegel am Schattenstein gebrochen", look: SpotLook::ShadowStone },
        ],
        area: area(-130.0, -325.0, 30.0),
        ..q(Q::RitualStones, "Drei Steine, drei Siegel", 9, Forest, Npc::Kael, Npc::Kael)
    },
    QuestDef {
        min_level: 10, gold: 120, xp_mult: 0.8, reward: Reward::Potions(5),
        text: "Gut, dass Ihr da seid! Eben kam ein Bote gerannt: Bren, die Waldläuferin, die den Sternenhafer schneidet, liegt gebissen am Waldrand. Eine Rußfadenspinne, groß wie ein Jagdhund. Verrußtes Gift kriecht gemächlich, aber es kommt an.\n\nDas Fläschchen hier hilft, solange es warm ist – danach ist es Brühe. Zum Waldrand bei den Sternenhaferwiesen, im Galopp, und haltet es gerade!",
        summary: "Bringt das Gegengift rechtzeitig zu Waldläuferin Bren am Waldrand bei den Sternenhaferwiesen.",
        progress: "Was steht Ihr noch hier? Aufs Ross!",
        complete: "Sie atmet? Sie flucht sogar? Vorzüglich, Fluchen ist ein gutes Zeichen! Ihr Bote war vor Euch wieder hier: Bren lässt ausrichten, sie stehe in Eurer Schuld. Ich auch – nun weiß ich, dass die Mischung wirkt.",
        objs: &[Obj::Courier { x: -238.0, z: -5.0, radius: 10.0, secs: 66.0, label: "Gegengift überbracht", to: Waiting::BittenRanger }],
        area: area(-238.0, -5.0, 12.0),
        ..q(Q::Antidote, "Ehe das Gift das Herz findet", 10, Forest, Npc::Moosbart, Npc::Moosbart)
    },
    QuestDef {
        prereq: &[Q::StolenSupplies], gold: 150, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::OffHand]),
        text: "Die Wagen aus Kohlstatt sind fast da: Lampenöl, Pfeilschäfte, Graupen – das Letzte, was das Glimmtal entbehren kann. Nur ist den Ochsen an der Waldstraße die Luft ausgegangen, kurz vor unserem Tor. Zu viel Asche im Futter.\n\nDie Wegelagerer riechen so etwas. Stellt Euch ins Lager, bis die Wagen drin sind. Ich tippe auf drei Anläufe: Die Ersten wollen Beute, die Zweiten Rache, die Dritten wissen es nicht besser.",
        summary: "Verteidigt das Karawanenlager an der Waldstraße vor Rußwacht gegen 3 Angriffe der Wegelagerer.",
        progress: "Ich hab nachgezählt. Ohne diese Wagen reicht es bis zum ersten Frost.",
        complete: "Alles drin, bis auf einen Sack Graupen, und den hat ein Ochse gefressen. Die Fuhrfrau wollte Euch gleich für den Rückweg anheuern. Ich hab gesagt, Ihr seid vergeben. Das hier ist für Euch.",
        objs: &[Obj::Defend { x: -236.0, z: -102.0, radius: 14.0, foes: &[Bandit, BanditArcher], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::CaravanCamp }],
        area: area(-236.0, -102.0, 20.0),
        ..q(Q::ForestCaravan, "Einen Steinwurf vor dem Tor", 9, Forest, Npc::Edda, Npc::Edda)
    },
    QuestDef {
        min_level: 7, gold: 130, xp_mult: 0.9, reward: Reward::Choice(&[Slot::Ring, Slot::Trinket, Slot::Shoulders]),
        text: "Wölfe scheuen das Feuer, darauf war immer Verlass. Auf einen nicht. Die Waldläufer rufen ihn Kohlenfang: Pelz wie Holzkohle, Augen wie zwei Funken, und wenn er heult, drücken sich meine Hunde an den Boden. Der hat Ruß geschluckt und die Angst verloren.\n\nSein Rudel jagt an der Straße zur Rußgruft. Zwei Köhler sind nicht heimgekommen. Bringt ihn zur Strecke, dann lege ich nachts wieder ruhig Holz nach.",
        summary: "Bringt Kohlenfang zur Strecke, den schwarzen Leitwolf an der Straße zur Rußgruft.",
        progress: "Still … Da. Das war er.",
        complete: "Der Schwarze ist tot? Dann setzt Euch, heute rückt jeder für Euch zur Seite. Die Köhler haben zusammengelegt für den, der es schafft – viel ist es nicht, aber es kommt von Herzen.",
        objs: &[Obj::Hunt { en: Wolf, name: "Kohlenfang", x: -305.0, z: -240.0, label: "Kohlenfang erlegt" }],
        area: area(-300.0, -238.0, 26.0),
        ..q(Q::Nightfang, "Kohlenaugen", 9, Forest, Npc::Ulf, Npc::Ulf)
    },
    QuestDef {
        min_level: 6, gold: 100, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Head]),
        text: "Zwei Kutschen stehen bei mir auf Böcken, die Speichen durch. Die Asche macht die Waldstraße glatt wie Seife, und darunter lauern Wurzeln. Radholz bekäme ich aus Kohlstatt, säßen am Pass nicht die Wegelagerer.\n\nAm Weg zum Banditenpass hat es Eichen umgelegt: die Wurzeln verrußt, die Stämme gesund. Schlagt mir sechs Stücke Eichenholz heraus. Eiche verzeiht viel, sogar diese Straße.",
        summary: "Schlagt 6 Stücke Eichenholz aus den gefallenen Eichen am Weg zum Banditenpass.",
        progress: "Klopft drauf. Klingt es dumpf, lasst es liegen.",
        complete: "Das klingt hell, das taugt. In drei Tagen rollen beide Kutschen wieder. Und Ihr geht mir nicht mit leeren Händen vom Hof.",
        objs: &[Obj::Gather { node: NodeKind::OakLog, count: 6, label: "Eichenholz geschlagen" }],
        area: area(-150.0, -260.0, 30.0),
        ..q(Q::WheelSpokes, "Radholz", 8, Forest, Npc::JorinDornwacht, Npc::JorinDornwacht)
    },
    // ==================================================================== Aschenöde
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 200, reward: Reward::Choice(&[Slot::Hands, Slot::Legs, Slot::Head]),
        text: "Wo die Glut zu dicht unter dem Fels liegt, schwitzt der Boden sie aus. In den Glutspalten westlich der Feste kriechen Zunderlinge hervor. Mein Großvater sah in seinem Leben drei. Ich zähle sie vor dem Frühstück.\n\nTretet zehn von ihnen aus. Und wird einer plötzlich hell, dann macht Platz – er platzt gleich.",
        summary: "Löscht 10 Zunderlinge in den Glutspalten westlich von Schlackenfeste.",
        progress: "Zehn, hab ich gesagt. Die Spalten qualmen noch.",
        complete: "Zehn weniger. Heute Nacht schlafen die Wachen an der Westmauer vielleicht mal durch. Nehmt, was Euch zusteht.",
        objs: &[Obj::Kill { enemies: &[Glutling], count: 10, label: "Zunderlinge gelöscht" }],
        area: area(150.0, 120.0, 45.0),
        ..q(Q::FireVsFire, "Kehraus an den Spalten", 16, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 190, reward: Reward::Potions(5),
        text: "Wisst Ihr, was in dieser Öde noch gedeiht? Die Schlackenskorpione! Drei Tropfen ihres Gifts im Krug ziehen den Ruß aus jeder Wunde. Bei vier Tropfen erübrigt sich die Wunde.\n\nIn der Skorpionsenke im Südosten wimmelt es von ihnen. Schneidet mir sechs Giftdrüsen heraus – am Stachel anfassen, nicht am anderen Ende. Oder umgekehrt?",
        summary: "Sammelt 6 Giftdrüsen von Schlackenskorpionen in der Skorpionsenke im Südosten.",
        progress: "Sechs Drüsen! Und möglichst wenig Löcher in Euch.",
        complete: "Oh, die sind ja noch prall! Wunderbar. Greift ruhig ins Regal – die Fläschchen links sind erprobt. Die rechts erprobe ich noch.",
        objs: &[Obj::Collect { key: "q_venom", name: "Giftdrüse", glyph: Glyph::Drop, count: 6, from: &[Scorpion], chance: 0.6 }],
        area: area(330.0, 300.0, 45.0),
        ..q(Q::ScorpionVenom, "Stich und Segen", 16, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 210, reward: Reward::Choice(&[Slot::OffHand, Slot::Shoulders, Slot::Feet]),
        text: "Draußen in den Glutspalten stehen unsere alten Außenessen. Die Glut drückt von unten nach, bis der Stein singt, und meine Kühlrunen daran sind ausgebrannt. Birst eine Esse, nimmt sie die nächste mit.\n\nFünf stehen kurz davor. Legt die Hand auf die Rune: Der Funke in Euch zieht die Hitze ab, und die Rune fasst wieder.",
        summary: "Kühlt 5 überhitzte Essen in den Glutspalten.",
        progress: "Wenn der Stein zu singen aufhört, rennt.",
        complete: "Alle fünf kalt genug zum Anfassen? Dann stimmt, was man über Glutgeweckte sagt. Sucht Euch etwas von meiner Werkbank aus.",
        objs: &[Obj::Gather { node: NodeKind::EmberForge, count: 5, label: "Essen gekühlt" }],
        area: area(150.0, 120.0, 45.0),
        ..q(Q::CoolTheForges, "Fünf Essen vor dem Bersten", 17, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::FireVsFire], story: true, gold: 260, reward: Reward::Choice(&[Slot::Chest, Slot::MainHand, Slot::Ring]),
        text: "Eure Karte lügt nicht. Im Osten lagern die Rußigen – hier draußen nennen wir sie Rußzeloten, weil Asche das Einzige ist, was sie hinterlassen. Sie glauben, die Glut sei hinabgerufen worden, und wollen hinterher. Hier liegt sie dicht unter dem Fels, also graben sie hier. Zwei große Trommeln rufen ihnen jede Nacht neue Verzweifelte aus der Öde zu.\n\nSchlagt zu, ehe ihr Lager eine Stadt wird. Zehn von ihnen, Kultisten oder Rußschinder, und beide Trommeln in Stücke. Vor den Schlägern nehmt Euch in Acht: Holt einer aus, steht woanders.",
        summary: "Tötet 10 Rußzeloten oder Rußschinder im Lager im Osten und zerschlagt die 2 Kulttrommeln.",
        progress: "Ich höre sie noch bis auf die Mauer.",
        complete: "Stille im Osten. Das erste Mal seit dem Sommer. Aber Gräber graben nicht für sich selbst – irgendwer sagt ihnen, wo. Den will ich kennen.",
        objs: &[
            Obj::Kill { enemies: &[AshCultist, AshBrute], count: 10, label: "Kultanhänger getötet" },
            Obj::Use { x: 332.0, z: 140.0, verb: "Kulttrommel zerschlagen", label: "Erste Kulttrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Use { x: 342.0, z: 165.0, verb: "Kulttrommel zerschlagen", label: "Zweite Kulttrommel zerschlagen", look: SpotLook::CultDrum },
        ],
        area: area(340.0, 150.0, 38.0),
        ..q(Q::AshCult, "Trommeln im Osten", 18, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::CoolTheForges], gold: 230, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::Trinket]),
        text: "Mein Stahl für Weißwacht kam nicht weit. Der Zug wurde auf der Nordstraße überfallen, und die Kisten liegen östlich der Straße im Geröll.\n\nHolt mir sechs davon zurück. Die Rußigen schmelzen sonst Hacken daraus, und gegraben wird hier schon genug.",
        summary: "Bergt 6 Frachtkisten im Geröll östlich der Nordstraße.",
        progress: "In jeder Kiste steckt ein Monat an der Esse.",
        complete: "Sechs Kisten, die Siegel noch heil. Ihr habt mir einen Winter Arbeit gerettet – nehmt Euch dafür etwas Ordentliches.",
        objs: &[Obj::Gather { node: NodeKind::CargoCrate, count: 6, label: "Frachtkisten geborgen" }],
        area: area(300.0, 50.0, 45.0),
        ..q(Q::LostCargo, "Runenstahl im Geröll", 18, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::ScorpionVenom], min_level: 17, gold: 320, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Head]),
        text: "Darf ich um etwas … Größeres bitten? Im Süden, in den Lavafeldern, wühlt Brodul, ein Lavawurm, lang wie die Festungsmauer. Jeder seiner Gänge lässt mehr Glut nach oben, und die Späher brechen dort bis zur Hüfte ein.\n\nEr muss weg. Er ist auch gar nicht so schlimm! Solange er unten bleibt. Und nicht speit. Und Ihr leise auftretet.",
        summary: "Erlegt Brodul den Lavawurm in den Lavafeldern im Süden der Schlackenöde.",
        progress: "Lebt er noch? Ihr lebt noch, das ist schon mal die Hälfte!",
        complete: "Er rührt sich nicht mehr? Wirklich? Dann sacken die Gänge zu und die Felder kühlen aus. Ihr seid sehr tapfer. Oder sehr schlecht im Zuhören. Beides nützt mir.",
        objs: &[Obj::Kill { enemies: &[Magmar], count: 1, label: "Brodul erlegt" }],
        area: area(70.0, 340.0, 25.0),
        ..q(Q::Magmar, "Brodul der Lavawurm", 19, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::AshCult], story: true, gold: 150, xp_mult: 0.8,
        text: "Im Kultlager fiel ein Name: Glostrak, Herzog der Schlacke. Er war der Hüter des Lavasees und hielt einen Splitter des Urfunkens, damit die Öde warm blieb und nicht schmolz. Der Splitter hat ihn zerbrochen. Jetzt brennt er selbst, und die Rußigen graben auf sein Wort.\n\nSein Thron steht im Süden über dem Lavasee. Seht ihn Euch an, mehr nicht – noch nicht.",
        summary: "Erkundet den Thron des Glostrak über dem Lavasee im Süden.",
        progress: "",
        complete: "Ihr wart dort und steht noch. So groß also … Ruht Euch aus und schärft, was Ihr habt, Glutgeweckter. Das wird kein Kehraus.",
        objs: &[Obj::Explore { x: 150.0, z: 330.0, radius: 22.0, label: "Thron des Glostrak erkundet" }],
        area: area(150.0, 340.0, 22.0),
        ..q(Q::HeartOfFire, "Der Hüter am Lavasee", 19, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::HeartOfFire], story: true, gold: 600, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Shoulders]),
        text: "Länger warten heißt nur, dass der See steigt. Geht zu seinem Thron. Er wirft Glut in den Himmel, und sie kommt wieder herunter: Färbt sich der Fels unter Euch rot, dann weg da. Und gerät er in Zorn, stellt Euch ihm nicht vor die Brust.\n\nNehmt ihm den Splitter ab, Glutgeweckter. Er hat ihn lange genug getragen.",
        summary: "Besiegt Glostrak, Herzog der Schlacke, auf seinem Thron und bergt den Splitter.",
        progress: "Der Himmel im Süden ist noch rot.",
        complete: "Der See sinkt, man sieht es von der Mauer! Und Ihr haltet den Splitter in der Hand, ohne zu brennen … Meine Feste trinkt heute auf Euch, und ich zuerst.",
        objs: &[Obj::Kill { enemies: &[Ignarok], count: 1, label: "Glostrak besiegt" }],
        area: area(150.0, 345.0, 18.0),
        ..q(Q::Ignarok, "Glostrak, Herzog der Schlacke", 20, Ashen, Npc::Brakk, Npc::Brakk)
    },
    QuestDef {
        prereq: &[Q::Ignarok], story: true, gold: 150, xp_mult: 0.8,
        text: "Hier lag die Glut zu nah. Im Norden, in den Eiszacken, fehlt sie ganz, und das Land friert. Jarl Hrodgar von Weißwacht hat einen Boten geschickt: Seine Stadt erfriert.\n\nFolgt der Nordstraße. Und nehmt einen Pelz mit, Euer Funke heizt nicht für zwei.",
        summary: "Reist über die Nordstraße nach Weißwacht und sprecht mit Jarl Hrodgar.",
        progress: "",
        complete: "Von Brakk? Dann seid Ihr der mit dem Funken im Leib. Kommt ans Feuer, solange wir noch eines haben.",
        objs: &[Obj::Talk { npc: Npc::Hrodgar, label: "Mit Jarl Hrodgar gesprochen" }],
        area: area(220.0, -226.0, 10.0),
        ..q(Q::ToRimeguard, "Wo die Glut fehlt", 20, Ashen, Npc::Brakk, Npc::Hrodgar)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToGlutfeste], gold: 180, xp_mult: 0.7, reward: Reward::Potions(5),
        text: "Mein Salbentiegel ist leer! Gestern kamen vier Späher von den Lavafeldern, die Arme voller Blasen, und der Fünfte hat den Rest bekommen. Für neue Salbe brauche ich Feuerdorn. Das Kraut wächst nur auf Boden, über den die Glut schon einmal gegangen ist – also neuerdings fast überall.\n\nZwischen der Feste und den Lavafeldern steht es dicht. Sechs Zweige genügen. Fasst sie am Holz an, nicht an den Dornen. Die brennen. Daher der Name, nehme ich an.",
        summary: "Sammelt 6 Zweige Feuerdorn zwischen Schlackenfeste und den Lavafeldern.",
        progress: "Wenn es sticht und qualmt, ist es das richtige Kraut.",
        complete: "Sechs Zweige, und Ihr habt noch alle Finger! Der Kessel steht schon auf dem Feuer. Nehmt Euch derweil ein paar Fläschchen – die sind von letzter Woche, die hat schon jemand überlebt.",
        objs: &[Obj::Gather { node: NodeKind::Firethorn, count: 6, label: "Feuerdorn gesammelt" }],
        area: area(180.0, 260.0, 30.0),
        ..q(Q::Firethorn, "Dornen gegen Blasen", 16, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::Firethorn], gold: 200, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Neck]),
        text: "Die Salbe ist geraten! Und sie wird gleich gebraucht: Am Rand der Lavafelder liegt einer von Brakks Spähern, durch die Kruste gebrochen, verbrannt bis unter die Achseln. Tragen kann man ihn so nicht.\n\nNun der Haken. Die Salbe hilft nur kalt, und kalt bleibt hier draußen gar nichts. Hier ist der Tiegel. Lauft, reitet, fliegt meinetwegen – ist sie erst flüssig, kann er sich damit bloß noch die Stiefel fetten.",
        summary: "Bringt Pips Brandsalbe zum verwundeten Späher am Rand der Lavafelder, bevor sie zerläuft.",
        progress: "Was steht Ihr noch hier? Der Tiegel schwitzt schon!",
        complete: "Er hat geflucht, als Ihr sie aufgetragen habt? Dann wirkt sie! Wer flucht, der bleibt. Greift zu, das habt Ihr Euch erlaufen.",
        objs: &[Obj::Courier { x: 200.0, z: 315.0, radius: 10.0, secs: 57.0, label: "Brandsalbe überbracht", to: Waiting::BurntScout }],
        area: area(200.0, 315.0, 12.0),
        ..q(Q::BurnSalve, "Solange sie kühl ist", 17, Ashen, Npc::Pip, Npc::Pip)
    },
    QuestDef {
        prereq: &[Q::ScorpionVenom], gold: 190, xp_mult: 0.7, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Shoulders]),
        text: "Wasser gibt es in der Öde genug – nur kocht es, oder es schmeckt nach Schwefel. Eine einzige Quelle taugt zum Trinken und zum Brauen, draußen auf halbem Weg zur Skorpionsenke. Die Rußigen haben etwas hineingekippt, damit wir die Feste aufgeben. Seit drei Wochen schenke ich Pfützen aus. Die Leute werden davon nicht freundlicher.\n\nPip hat aus Euren Giftdrüsen ein Gegenmittel gekocht. Kippt es in die Quelle, die ganze Flasche. Danach steht mein Keller Euch offen.",
        summary: "Gießt Pips Gegenmittel in die vergiftete Quelle auf halbem Weg zur Skorpionsenke.",
        progress: "Ich könnte Euch etwas anbieten. Ich rate ab.",
        complete: "Sie läuft wieder klar? Dann wird heute Abend gemaischt, und in einem Mond gibt es Glutbier. So lange lasse ich Euch nicht warten – das hier ist aus dem alten Vorrat.",
        objs: &[Obj::Use { x: 280.0, z: 280.0, verb: "Gegenmittel eingießen", label: "Gegenmittel in die Quelle gegossen", look: SpotLook::FoulSpring }],
        area: area(280.0, 280.0, 14.0),
        ..q(Q::PoisonedSpring, "Ein Brunnen für die Feste", 17, Ashen, Npc::Dorrin, Npc::Dorrin)
    },
    QuestDef {
        prereq: &[Q::LostCargo], gold: 240, xp_mult: 0.8, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::MainHand]),
        text: "Karas Kisten sind wieder beisammen, und ich soll sie nach Weißwacht schaffen. Auf Widdern, die Nordstraße hinauf, an genau der Stelle vorbei, wo die Rußigen uns letztes Mal aufgelauert haben. Die kommen wieder. Stahl graben sie nicht selbst aus.\n\nBei den Felsen an der Straße steht der Zug und tränkt, vorher bringe ich die Tiere keinen Schritt weiter. Stellt Euch dazu, bis der letzte Widder gesoffen hat. Und kommen die Kutten, dann sollen sie merken, dass diesmal keiner rennt.",
        summary: "Verteidigt Holms Widderkarawane bei den Felsen an der Nordstraße gegen 3 Angriffe des Kults.",
        progress: "Widder saufen langsam. Kutten laufen schnell. Rechnet selbst.",
        complete: "Dreimal sind sie gekommen, dreimal gelaufen. Der Zug ist über die Kuppe, und kein Tier fehlt. Hier, das ist beim Umladen von einer Kiste gefallen. Sagt Kara nichts.",
        objs: &[Obj::Defend { x: 285.0, z: 95.0, radius: 14.0, foes: &[AshCultist, AshBrute], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::RamTrain }],
        area: area(285.0, 95.0, 20.0),
        ..q(Q::RamCaravan, "Rast an der Nordstraße", 18, Ashen, Npc::JorinGlutfeste, Npc::JorinGlutfeste)
    },
    QuestDef {
        prereq: &[Q::AshCult], gold: 260, xp_mult: 0.9, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Bei den Schlägern im Kultlager ist einer, der an meinem Amboss gelernt hat. Brandolf. Hände wie kein Zweiter. Dann ist ihm eine Esse übergekocht, wie sie es jetzt alle tun, und hat ihm den Arm bis zur Schulter verbrannt. Die Rußigen sagten ihm, wer der Glut folgt, den beißt sie nicht mehr. Das hat ihm gereicht.\n\nKerbenhauer heißt er dort. Er geht am Rand ihres Lagers um, mit einem Hammer aus meiner Esse. Ihn kann mir keiner wiederbringen. Den Hammer schon.",
        summary: "Stellt Kerbenhauer Brandolf am Rand des Kultlagers im Osten.",
        progress: "Er führt rechts. Und er täuscht vorher links an.",
        complete: "Ja. Das ist er. Am Stiel steht noch sein Zeichen, er hat es am ersten Tag hineingebrannt und war so stolz. … Lasst mich einen Augenblick. Und nehmt das mit – es soll einer tragen, der bei sich geblieben ist.",
        objs: &[Obj::Hunt { en: AshBrute, name: "Kerbenhauer Brandolf", x: 368.0, z: 172.0, label: "Kerbenhauer Brandolf gestellt" }],
        area: area(360.0, 165.0, 22.0),
        ..q(Q::Scarhewer, "Karas Lehrling", 18, Ashen, Npc::Kara, Npc::Kara)
    },
    QuestDef {
        prereq: &[Q::FireVsFire], gold: 250, xp_mult: 0.8, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Legs]),
        text: "An der Straße nach Weißwacht, nördlich der Feste, hat mein Großvater einst einen Stollen getrieben. Als die Glut absackte, gab die Ader nichts mehr her, und er hat ihn aufgegeben. Seit vorgestern qualmt das Mundloch. Die Späher sagen: Zunderlinge, und nicht wenige.\n\nSo weit im Norden hatten wir die noch nie. Geht hin und seht Euch an, was dort unten nachdrückt. Und was um den Stollen herumkriecht, das löscht – acht Stück, dann überlegt sich der Rest den Weg zur Nordstraße.",
        summary: "Erkundet die alte Mine an der Nordstraße und löscht 8 Zunderlinge darum herum.",
        progress: "Qualmt es noch? Dann seid Ihr nicht fertig.",
        complete: "Die Glut steigt also auch dort. Das gefällt mir nicht, aber besser, ich weiß es. Ich lasse das Mundloch vermauern. Den Schlussstein dürft Ihr Euch aussuchen – und das hier auch.",
        objs: &[
            Obj::Explore { x: 305.0, z: 52.0, radius: 12.0, label: "Alte Mine erkundet" },
            Obj::Kill { enemies: &[Glutling], count: 8, label: "Zunderlinge gelöscht" },
        ],
        area: area(312.0, 46.0, 30.0),
        ..q(Q::OldMine, "Rauch aus Großvaters Stollen", 19, Ashen, Npc::Brakk, Npc::Brakk)
    },
    // ==================================================================== Frostgipfel
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 300, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Head]),
        text: "Unter dem Schnee wächst nichts mehr, also hungert das Wild, also hungern die Frostwölfe. Jetzt holen sie sich an den Heulenden Hängen meine Fallensteller.\n\nZehn Wölfe weniger, und das Rudel zieht weiter.",
        summary: "Dünnt das Rudel an den Heulenden Hängen um 10 Frostwölfe aus.",
        progress: "Solange sie heulen, sind sie nicht satt.",
        complete: "Zehn weniger, und meine Leute stellen wieder Fallen. Die Wölfe können nichts dafür – der Boden ist es, der sie hungern lässt.",
        objs: &[Obj::Kill { enemies: &[FrostWolf], count: 10, label: "Frostwölfe erlegt" }],
        area: area(130.0, -130.0, 45.0),
        ..q(Q::HowlingSlopes, "Hunger am Hang", 21, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 300, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Früher lagen in Weißwacht die Böden warm, da reichte eine Wolldecke. Heute erfriert, wer ohne Yetifell schläft. Die Yetis in den Höhlen im Osten haben Fell genug – und wenig Verstand.\n\nSechs Yetifelle brauche ich. Heben sie beide Fäuste, springt weg.",
        summary: "Holt 6 Yetifelle von den Yetis in den Yetihöhlen im Osten.",
        progress: "Die Nächte werden nicht kürzer.",
        complete: "Dick wie mein Daumen, dieses Fell. Die gehen zuerst an die Häuser mit Kindern.",
        objs: &[Obj::Collect { key: "q_yetipelt", name: "Yetifell", glyph: Glyph::Paw, count: 6, from: &[Yeti], chance: 0.65 }],
        area: area(330.0, -150.0, 40.0),
        ..q(Q::YetiPelts, "Fell gegen Frost", 21, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 310, reward: Reward::Potions(5),
        text: "Die Glut ließ einst die Toten ruhen. Hier oben ist sie fort, und wen der Gefrorene See verschluckt, der findet keinen Schlaf: Fischer, Jäger, Kinder. Nachts klopfen sie von unten ans Eis.\n\nIhr tragt einen Funken im Leib, Glutgeweckter. Legt die Hand aufs Eis, wo sie liegen, und wärmt sie frei. Sechs Seelen.",
        summary: "Wärmt am Gefrorenen See 6 gefrorene Seelen aus dem Eis frei.",
        progress: "Heute Nacht klopfen sie wieder.",
        complete: "Still. Kein Klopfen mehr … nur ein Seufzen, wie von jemandem, der sich endlich hinlegen darf.",
        objs: &[Obj::Gather { node: NodeKind::FrozenSoul, count: 6, label: "Seelen befreit" }],
        area: area(300.0, -320.0, 45.0),
        ..q(Q::FrozenSouls, "Stimmen unter dem Eis", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::FrozenSouls], gold: 330, reward: Reward::Choice(&[Slot::Ring, Slot::OffHand, Slot::Neck]),
        text: "Firngeister sind Kälte, die laufen gelernt hat. Die Firnkönigin schickt sie zum See; dort nehmen sie den Ertrunkenen das letzte bisschen Wärme und tragen es zu ihr.\n\nZerschlagt acht. Feuer mögen sie so wenig wie ich kalte Füße.",
        summary: "Zerschlagt am Gefrorenen See 8 Firngeister der Firnkönigin.",
        progress: "Mein Atem gefriert schon in der Stube.",
        complete: "Der See liegt ruhig. Sie wird merken, dass ihr niemand mehr Wärme zuträgt.",
        objs: &[Obj::Kill { enemies: &[IceWraith], count: 8, label: "Firngeister zerschlagen" }],
        area: area(300.0, -320.0, 45.0),
        ..q(Q::IceWraiths, "Wärmediebe", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::HowlingSlopes], gold: 340, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Trinket]),
        text: "Reiftrolle hocken im Westen am Pass, seit der Frost sie aus den hohen Klüften getrieben hat. Dumm wie Geröll, doppelt so schwer – und genau auf dem Weg zum Kristallpalast.\n\nSechs müssen fallen. Vorher kommt dort keiner von uns durch.",
        summary: "Räumt den Westpass: Tötet dort 6 Reiftrolle.",
        progress: "Am Pass sitzen noch Trolle.",
        complete: "Der Pass ist offen. Nun liegt zwischen uns und dem Palast nichts mehr als Schnee.",
        objs: &[Obj::Kill { enemies: &[FrostTroll], count: 6, label: "Reiftrolle getötet" }],
        area: area(95.0, -290.0, 40.0),
        ..q(Q::FrostTrolls, "Der versperrte Pass", 22, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::FrostTrolls, Q::IceWraiths], story: true, gold: 200, xp_mult: 0.8,
        text: "Im Nordwesten steht der Kristallpalast. Als die letzte Wärme uns verließ, trug Hjelva einen Splitter des Urfunkens hinauf, um Weißwacht warm zu halten. Nun zieht der Splitter alle Wärme zu ihr, und das Land ringsum erfriert.\n\nSeht Euch den Palast an und kommt wieder. Ich schicke niemanden blind hinein.",
        summary: "Erkundet den Kristallpalast im Nordwesten.",
        progress: "",
        complete: "Dann habt Ihr das Leuchten gesehen. Das ist unsere Wärme, die dort oben im Eis steckt. Wir holen sie zurück.",
        objs: &[Obj::Explore { x: 150.0, z: -345.0, radius: 22.0, label: "Kristallpalast erkundet" }],
        area: area(150.0, -350.0, 22.0),
        ..q(Q::CrystalPalace, "Wo die Wärme hinging", 23, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::CrystalPalace], story: true, gold: 800, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Chest, Slot::OffHand, Slot::Trinket]),
        text: "Hjelva ist Runas Schwester, eine Seherin wie sie. Sie wollte den Splitter für uns hüten, und er hat sie ausgehöhlt: Je mehr Wärme sie rafft, desto kälter wird sie. Firnkönigin nennen wir sie, aus Furcht.\n\nBesiegt sie im Kristallpalast und nehmt ihr den Splitter. Meidet ihre Eisstürme, und sammelt sie Kälte: rennt.",
        summary: "Bezwingt im Kristallpalast Hjelva, die Firnkönigin.",
        progress: "Das Leuchten im Nordwesten wird heller.",
        complete: "Der dritte Splitter, und er liegt warm in Eurer Hand. Vom Dach tropft es, zum ersten Mal seit Jahren. Runa sagt kein Wort – lasst ihr die Zeit.",
        objs: &[Obj::Kill { enemies: &[Ysolde], count: 1, label: "Hjelva besiegt" }],
        area: area(150.0, -355.0, 18.0),
        ..q(Q::Ysolde, "Die Hüterin, die zerbrach", 23, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::Ysolde, Q::Ignarok, Q::HollowCrypt, Q::Vael], story: true, gold: 300, min_level: 28, xp_mult: 1.0,
        text: "Drei Splitter tragt Ihr, und Sevriks Schlüssel dazu. Ich spüre sie durch Euren Mantel wie Kohlen durch einen Sack. Sie drängen zueinander.\n\nBringt sie zum Schwelsee, in die Mitte des Landes. An der Brücke zum Rußturm wacht Glutwächterin Amalie über das Gefäß, in das sie gehören. Erst damit kommt Ihr durch die Sperre vor dem Turm.",
        summary: "Bringt die 3 Splitter zu Glutwächterin Amalie an der Brücke am Schwelsee.",
        progress: "",
        complete: "Gebt her … nein, haltet sie selbst. Seht: Sie setzen sich ins Gefäß, einer neben den anderen, als hätten sie den Platz nie verlassen. Die Sperre vor dem Turm bricht – und Tharvold weiß nun, dass Ihr kommt.",
        objs: &[Obj::Talk { npc: Npc::EmberWarden, label: "Mit Glutwächterin Amalie gesprochen" }],
        area: area(6.0, 108.0, 10.0),
        ..q(Q::TheEmberCrown, "Das Urfunken-Gefäß", 30, Lake, Npc::Sela, Npc::EmberWarden)
    },
    QuestDef {
        prereq: &[Q::TheEmberCrown], story: true, gold: 2000, xp_mult: 4.0, min_level: 29, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Rußturm heißt er, weil der Rauch aus dem Riss ihn verhängt. Darin sitzt Tharvold, den sie den Rußgeborenen nennen: zur Welt gekommen im ersten Aschefall. Jede schwarze Hand im Land hebt sich für ihn.\n\nEr wirft Rußschatten und ruft Echos seiner selbst. Zuletzt löscht er jedes Licht. Dann lauft zu den Glutlichtern und bleibt in ihrem Schein.\n\nGeht. Ich halte die Brücke.",
        summary: "Besiegt Tharvold den Rußgeborenen im Rußturm am Schwelsee.",
        progress: "Der Rauch über dem Turm wird dichter.",
        complete: "Er ist gefallen, ich habe es bis in die Brücke gespürt. Und dann hat etwas aus dem Riss geantwortet. Tharvold hat die Glut nicht gerufen, Glutgeweckter – er wurde gerufen. Dort unten sitzt der Aschenfürst, und sein Diener war nur die Hand.\n\nSeht hinauf: Aus dem Turm stieben Funken und treiben nach Norden. Kommt zu mir, sobald Eure Hände wieder ruhig sind.",
        objs: &[Obj::Kill { enemies: &[Malvoren], count: 1, label: "Tharvold besiegt" }],
        area: area(0.0, 0.0, 20.0),
        ..q(Q::Malvoren, "Über dem tiefsten Riss", 30, Lake, Npc::EmberWarden, Npc::EmberWarden)
    },
    QuestDef {
        prereq: &[Q::Malvoren], min_level: 29, gold: 200, xp_mult: 0.3,
        text: "Ehe Ihr den Funken nachzieht: In Kohlstatt sitzt eine alte Frau am Glutschrein und zählt die Tage, seit Ihr dort aufgewacht seid. Älteste Yrle und ich schreiben einander, wie Hüterinnen es tun. Sie hat die schwarze Hand erkannt, als Ihr ihr brachtet, was Suhlbart am Leib trug – und Euch dennoch in den Rußwald geschickt.\n\nGeht nach Kohlstatt. Ein Bote wäre schneller, aber diese Nachricht will sie von Euch hören.",
        summary: "Kehrt nach Kohlstatt zurück und berichtet Ältester Yrle von Tharvolds Fall.",
        progress: "",
        complete: "Ihr steht in der Tür, und Ihr steht aufrecht. Kommt ans Feuer. Es wird Zeit, dass ich Euch etwas beichte.\n\nIch war ein Kind, als die schwarze Hand zum ersten Mal nach Kohlstatt kam. Kein Überfall: ein freundlicher Mann mit einem Geschenk für meine Lehrmeisterin. Sie trug es ein Jahr. Dann war der Schrein kalt bis auf einen Funken, und sie wusste meinen Namen nicht mehr. Ich habe den Funken mit meinem Atem großgezogen und mir versprochen, dieses Zeichen käme nie wieder durch unser Tor.\n\nDann lagt Ihr vor meinem Schrein, und bald darauf lag das Zeichen in meiner Hand. Ich habe Euch losgeschickt, weil ich zu alt war, selbst zu gehen. Vergebt mir das. Und habt Dank.",
        objs: &[Obj::Talk { npc: Npc::Maren, label: "Mit Ältester Yrle gesprochen" }],
        ..q(Q::HomeToHerdmoor, "Ein Platz am Glutschrein", 30, Lake, Npc::EmberWarden, Npc::Maren)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 280, reward: Reward::Potions(6),
        text: "Am Westpass stehen Hrodgars Wachen im Schnee und zählen Trolle. Feuer dürfen sie keins machen, das lockt die Brocken an. Also koche ich ihnen Met mit Honig und Glutpfeffer, der wärmt von innen.\n\nNur muss er heiß ankommen. Der Boden gibt hier oben keine Wärme mehr her, und ein Kessel ist kalt, ehe man zweimal flucht. Tragt ihn zum Wachposten am Pass – und trödelt nicht.",
        summary: "Tragt Sigruns heißen Met zum Wachposten am Westpass, ehe er kalt wird.",
        progress: "Was steht Ihr noch hier? Der Kessel wird nicht wärmer!",
        complete: "Er hat noch gedampft? Gut. Dann behalten die Burschen heute Nacht ihre Zehen. Setzt Euch ans Feuer, Euer Becher steht schon da.",
        objs: &[Obj::Courier { x: 140.0, z: -278.0, radius: 10.0, secs: 52.0, label: "Met überbracht", to: Waiting::PassWatch }],
        area: area(140.0, -278.0, 12.0),
        ..q(Q::HotMead, "Ein Kessel für den Pass", 21, Frost, Npc::Sigrun, Npc::Sigrun)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 280, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::OffHand]),
        text: "Früher fuhr man hier mit Rädern. Seit der Boden durchgefroren ist, fährt man auf Kufen oder gar nicht, und meine Kiefernkufen springen in dieser Kälte wie Glas. Schattenholz muss her: rußschwarz, zäh, und der Frost macht es nur härter.\n\nAn der Straße nach Schlackenfeste stehen noch alte Stämme. Schlagt mir fünf davon.",
        summary: "Schlagt 5 Stämme Schattenholz an der Straße nach Schlackenfeste.",
        progress: "Ihr erkennt es an der Rinde: schwarz, als hätte es gebrannt.",
        complete: "Schwer wie Stein, das Zeug. Gut so. Mit solchen Kufen fahre ich Kranke und Korn, wenn sonst nichts mehr fährt. Nehmt das für die Schlepperei.",
        objs: &[Obj::Gather { node: NodeKind::ShadowLog, count: 5, label: "Schattenholz geschlagen" }],
        area: area(260.0, -120.0, 28.0),
        ..q(Q::SledRunners, "Holz, das Frost verträgt", 21, Frost, Npc::JorinReifwacht, Npc::JorinReifwacht)
    },
    QuestDef {
        prereq: &[Q::HowlingSlopes], gold: 320, reward: Reward::Choice(&[Slot::Legs, Slot::Chest, Slot::Feet]),
        text: "In meiner Hütte an den Heulenden Hängen hängt das Dörrfleisch für halb Weißwacht. Seit auf den Feldern nichts mehr reift, ist das unser Winter. Die Frostwölfe riechen es bis ins Tal.\n\nHeute Nacht zieht ein Schneesturm auf, und im Sturm traut sich das Rudel bis an die Tür. Steht mit mir an der Hütte. Viermal werden sie anrennen, dann ist der Sturm durch.",
        summary: "Haltet Skadis Jagdhütte an den Heulenden Hängen gegen 4 Angriffe der Frostwölfe.",
        progress: "Fällt die Hütte, essen wir im Frühjahr Schnee.",
        complete: "Der Wind legt sich, die Tür hält, das Fleisch hängt noch. Mit Euch gehe ich jederzeit wieder auf den Hang, Glutgeweckter.",
        objs: &[Obj::Defend { x: 140.0, z: -170.0, radius: 14.0, foes: &[FrostWolf], waves: 4, label: "Angriffe abgewehrt", guard: Guarded::HuntingLodge }],
        area: area(140.0, -170.0, 20.0),
        ..q(Q::HuntersLodge, "Wintervorrat", 22, Frost, Npc::Skadi, Npc::Skadi)
    },
    QuestDef {
        prereq: &[Q::ToRimeguard], gold: 330, xp_mult: 1.2, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Shoulders]),
        text: "Die Yetis finden oben nichts mehr zu fressen, also kommen sie zu uns herunter. Einer besonders: Schneemähne, der Alte aus den Yetihöhlen. Letzte Nacht hat er das Tor des Vorratshauses eingedrückt, unser Räucherfleisch für einen Monat verschlungen und meinen Wachmann aufs Dach geworfen. Aufs Dach!\n\nDer Mann kommt wieder auf die Beine, das Fleisch nicht. Und wer einmal satt wurde, kommt wieder. Geht zu den Höhlen und erlegt ihn, ehe er uns den Winter wegfrisst.",
        summary: "Spürt bei den Yetihöhlen den alten Yeti Schneemähne auf und erlegt ihn.",
        progress: "Ein Monat Räucherfleisch. In einer Nacht!",
        complete: "Erlegt? Gut. Der Wachmann will das Fell als Decke, und ich finde, er hat es sich verdient. Euch steht meine Halle offen, wann immer Ihr friert.",
        objs: &[Obj::Hunt { en: Yeti, name: "Schneemähne", x: 345.0, z: -165.0, label: "Schneemähne erlegt" }],
        area: area(340.0, -160.0, 24.0),
        ..q(Q::Whitemane, "Der Dieb im Vorratshaus", 22, Frost, Npc::Hrodgar, Npc::Hrodgar)
    },
    QuestDef {
        prereq: &[Q::FrozenSouls], gold: 300, xp_mult: 1.1, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Trinket]),
        text: "Dreimal habe ich die Runen geworfen, dreimal fielen sie gleich: ein Opferstein, an dem der Wind pfeift wie durch Zähne, das Hügelgrab der Jarle und ein Eistor, das auf keiner Karte steht.\n\nAn allen dreien stimmt etwas mit der Wärme nicht, mehr sagen die Steine nicht. Hjelva hätte es mir deuten können … früher. Geht für mich hin, zu jedem der drei, und seht nach, was der Schnee dort tut.",
        summary: "Seht am Opferstein, am Hügelgrab der Jarle und am Eistor nach, was Runas Runen meinen.",
        progress: "Runen reden wie alte Leute: viel, und nie zur Sache.",
        complete: "Getauter Fels, in Streifen, und jeder Streifen weist zum Palast? Dann saugt der Splitter die letzte Wärme aus dem ganzen Land dorthin. Viel Zeit bleibt uns nicht.",
        objs: &[
            Obj::Explore { x: 260.0, z: -95.0, radius: 14.0, label: "Opferstein erkundet" },
            Obj::Explore { x: 110.0, z: -215.0, radius: 14.0, label: "Hügelgrab der Jarle erkundet" },
            Obj::Explore { x: 360.0, z: -260.0, radius: 14.0, label: "Eistor erkundet" },
        ],
        ..q(Q::RuneVisions, "Drei Zeichen im Schnee", 22, Frost, Npc::Runa, Npc::Runa)
    },
    QuestDef {
        prereq: &[Q::Ysolde], gold: 260, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Über dem Palast liegt ein Steinhügel. Der Fels dort war früher handwarm, selbst im Winter. Hjelva und ich haben als Mädchen darauf gesessen, unsere Namen hineingekratzt und uns versprochen, gemeinsam zu hüten, was das Land warm hält.\n\nSie hat es versucht, auf ihre Art. Ich bringe es nicht über mich, hinaufzugehen. Nehmt diese Frostlotusblüte und legt sie für mich auf den Stein. Worte braucht es keine.",
        summary: "Legt Runas Frostlotusblüte auf dem Steinhügel über dem Kristallpalast nieder.",
        progress: "Frostlotus blüht nur, wo es friert. Sie fand das immer tröstlich.",
        complete: "Ihr wart oben, ich weiß es. Mir war einen Atemzug lang warm, wie damals auf dem Fels. Das hier trug sie, bevor der Splitter sie nahm. Bei Euch ist es besser aufgehoben als in meiner Truhe.",
        objs: &[Obj::Use { x: 182.0, z: -318.0, verb: "Blüte niederlegen", label: "Frostlotus niedergelegt", look: SpotLook::NameCairn }],
        area: area(182.0, -318.0, 14.0),
        ..q(Q::YsoldeGrave, "Zwei Namen im Fels", 24, Frost, Npc::Runa, Npc::Runa)
    },
    // ==================================================================== Sturmküste
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 10, gold: 180, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Solange das Leuchtfeuer brannte, blieb das Krabbenvolk im tiefen Wasser. Jetzt ist es dunkel auf den Klippen, und sie kommen an Land – gierig auf alles, was nach Fisch riecht. Drei Netze diese Woche, und einem Fischer haben sie den Stiefel vom Fuß geschnitten.\n\nAm Krabbenstrand nordöstlich der Stadt sieht man vor Scheren den Sand nicht mehr. Schlagt dort eine Schneise hinein, ehe die Flut Nachschub bringt.",
        summary: "Erschlagt 10 Strandkrabben am Krabbenstrand nordöstlich von Brandhafen.",
        progress: "Die Fischer flicken schneller, als sie fangen. So geht das nicht weiter.",
        complete: "Zehn weniger, und der Rest hat sich ins Wasser verzogen. Die Boote fahren morgen wieder aus. Nehmt das, vom Hafen.",
        objs: &[Obj::Kill { enemies: &[Crab], count: 10, label: "Strandkrabben erschlagen" }],
        area: area(-560.0, -210.0, 50.0),
        ..q(Q::ShellsOnTheShore, "Geklapper unter den Stegen", 11, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 10, gold: 140, xp_mult: 0.55, reward: Reward::Potions(4),
        text: "In der Wrackbucht ist wieder ein Händler zerschellt. Ohne Leuchtfeuer findet keiner die Einfahrt. Aber seine Ladung schwimmt, und im Hinterland wächst nur noch Asche statt Korn.\n\nFischt heraus, was antreibt, bevor das Wasser es zurücknimmt. Und, hm, wenn sich in der Brandung etwas aufrichtet, das kein Fass ist: weitergehen.",
        summary: "Bergt 8 Stück Treibgut in der Wrackbucht.",
        progress: "Ich habe heute Fischsuppe. Gestern auch. Morgen auch.",
        complete: "Zwieback, Graupen, ein halbes Fass Salz! Davon wird die halbe Gasse satt. Sucht Euch etwas aus dem Korb, Ihr habt es herangeschleppt.",
        objs: &[Obj::Gather { node: NodeKind::Flotsam, count: 8, label: "Treibgut geborgen" }],
        area: area(-688.0, -100.0, 34.0),
        ..q(Q::Flotsam, "Was die See hergibt", 11, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::Flotsam], gold: 190, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Wovon die Krabben so fett werden? Ich hab eine ausgenommen. Im Magen lag eine Perle, schwarz wie Lampenruß und warm in der Hand. Der Grund vor der Küste muss voll davon sein, und die Biester schlucken sie wie Kiesel.\n\nHolt mir sechs heraus. Ein Händler aus Kohlstatt nimmt sie, ohne zu fragen, und wir teilen. Mein Wort als Fischweib.",
        summary: "Sammelt 6 Schwarze Perlen aus Strandkrabben.",
        progress: "Nicht jede hat eine im Bauch. Knackt einfach weiter.",
        complete: "Sechs! Und noch warm, alle miteinander. Merkwürdiges Zeug … aber Geld ist Geld. Da, Eure Hälfte, bis auf den Heller.",
        objs: &[Obj::Collect { key: "q_pearl", name: "Schwarze Perle", glyph: Glyph::Gem, count: 6, from: &[Crab], chance: 0.45 }],
        area: area(-560.0, -210.0, 50.0),
        ..q(Q::BlackPearls, "Rußperlen", 12, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::ShellsOnTheShore], story: true, gold: 120, xp_mult: 0.55,
        text: "Vor drei Wochen ging das Leuchtfeuer auf den Möwenklippen aus. Seither liegen zwei Schiffe auf den Felsen, und andere laufen nachts ohne Licht die Küste entlang.\n\nFenno, der Wärter, kommt nicht mehr herunter und redet nicht mit mir. Vielleicht redet er mit einem, der Glut im Leib hat. Steigt hinauf und fragt ihn, was war.",
        summary: "Sucht Leuchtturmwärter Fenno auf den Möwenklippen auf.",
        progress: "",
        complete: "Brina schickt Euch? Dann hört zu, mir glaubt sonst keiner. Dieses Feuer ist nicht verloschen. Vier waren es, mit rußschwarzen Händen, und sie haben es ersäuft.",
        objs: &[Obj::Talk { npc: Npc::Fenno, label: "Mit Leuchtturmwärter Fenno gesprochen" }],
        area: area(-660.0, 190.0, 12.0),
        ..q(Q::DarkLighthouse, "Dunkel auf den Möwenklippen", 12, Coast, Npc::Brina, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::DarkLighthouse], gold: 200, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Head]),
        text: "Die große Schale haben sie mir gespalten, die brennt so bald nicht wieder. Aber auf den Klippen stehen noch die alten Signalfeuer, vier Stück. Brennen die, sieht ein Steuermann wenigstens, wo der Fels anfängt.\n\nAuch die haben sie ertränkt, eimerweise. Das Holz ist nass bis ins Mark, mit Zunder kriege ich da nichts an. Ihr schon. Eurem Funken ist nass gleich.",
        summary: "Entzündet 4 Signalfeuer auf den Möwenklippen.",
        progress: "Ich zähle von hier oben. Noch sind es keine vier.",
        complete: "Eins, zwei, drei, vier. Ich hatte vergessen, wie die Klippen bei Licht aussehen. Heute Nacht läuft keiner auf – dafür gebe ich Euch gern, was ich habe.",
        objs: &[Obj::Gather { node: NodeKind::SignalFire, count: 4, label: "Signalfeuer entzündet" }],
        area: area(-660.0, 210.0, 36.0),
        ..q(Q::Beacons, "Vier Lichter für die Einfahrt", 12, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::Beacons], story: true, gold: 220, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::OffHand]),
        text: "Die vier, die mein Feuer ersäuft haben, kamen mit dem Boot und kannten die Stiege. Leute von hier. Und wer an dieser Küste braucht dunkle Nächte? Die Schmuggler.\n\nIhr Nest ist die Höhle nördlich der Wrackbucht. So einer tut nichts ohne Order, und Order trägt man am Leib. Nehmt ihnen die Briefe ab und tragt sie zu Brina. Die kann Siegel lesen, ich nur Wetter.",
        summary: "Erbeutet 5 Schmugglerbriefe und bringt sie Hafenmeisterin Brina in Brandhafen.",
        progress: "Solange Ihr sucht, halte ich hier oben die Augen offen.",
        complete: "Eine schwarze Hand mit glühendem Teller, auf jedem Brief. Der Rußkult. Die Schmuggler löschen ihm die Lichter, damit keiner sieht, was nachts anlandet: Hacken, Winden – und Leute in Ketten. Unterschrieben hat immer derselbe. Dornhals.",
        objs: &[Obj::Collect { key: "q_letter", name: "Schmugglerbrief", glyph: Glyph::Scroll, count: 5, from: &[Smuggler, SmugglerArcher], chance: 0.5 }],
        area: area(-612.0, -248.0, 30.0),
        ..q(Q::SmugglerLetters, "Hände voll Ruß", 13, Coast, Npc::Fenno, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], gold: 240, xp_mult: 0.55, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "In der Höhle nördlich der Wrackbucht sitzt Dornhals' Mannschaft: Messerleute vorn, Armbrüste dahinter, und alle wissen, was ihnen am Hafen blüht.\n\nGeht hinein und macht ihrer weniger. Acht von den Messern, fünf von den Schützen. Jeder, der dort liegen bleibt, rudert kein Kultboot mehr an meine Küste.",
        summary: "Besiegt 8 Schmuggler und 5 Schmugglerschützen bei der Schmugglerhöhle nördlich der Wrackbucht.",
        progress: "Noch brennt dort drüben nachts Licht. Das falsche.",
        complete: "Dreizehn Ruder weniger. Was sie gehortet haben, lasse ich zurück in die Speicher tragen. Dornhals kann sein Schiff jetzt allein bemannen.",
        objs: &[Obj::Kill { enemies: &[Smuggler], count: 8, label: "Schmuggler besiegt" }, Obj::Kill { enemies: &[SmugglerArcher], count: 5, label: "Schmugglerschützen besiegt" }],
        area: area(-612.0, -248.0, 30.0),
        ..q(Q::SmugglersCove, "Ausräuchern", 13, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::NoEscape], story: true, gold: 320, xp_mult: 0.8, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Dornhals und ich gingen einst dieselbe Wache. Ein guter Steuermann, bis ihm zweimal der Fang im Netz verrußte und er alles verlor. Da kamen die mit den schwarzen Händen und zahlten in Gold. Seither fährt er Menschen wie Ballast.\n\nIhr findet ihn hinten in der Höhle, bei den Kisten. Er haut wie ein Brecher, der übers Deck geht: Holt er aus, dann steht nicht mehr dort. Macht ein Ende. Die in seinen Laderäumen hatten auch Namen.",
        summary: "Besiegt Kapitän Dornhals hinten in der Schmugglerhöhle.",
        progress: "Ergeben wird er sich nicht. Dazu ist er zu stolz und zu tief drin.",
        complete: "So. Dann ist das auch vorbei. Zeigt her, was er bei sich hatte … eine Karte. Kein Kurs auf See – ein Weg über Land, vom Strand bis Schlackenfeste. Dorthin schaffen sie also ihr Grabzeug. Bringt das Brina. Nur fürchte ich, die Bucht ist noch nicht fertig mit uns …",
        objs: &[Obj::Kill { enemies: &[Ravenheart], count: 1, label: "Kapitän Dornhals besiegt" }],
        area: area(-627.0, -266.0, 16.0),
        ..q(Q::Ravenheart, "Kapitän Dornhals", 14, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::ToCinderhold], min_level: 12, gold: 230, xp_mult: 0.55, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Neck]),
        text: "Auf den Sirenenfelsen im Südosten hocken die Gischthexen. Seit die Küste dunkel ist, singen sie anders. Vorige Woche stieg ein Junge vom Boot, mitten im Wasser, und lächelte dabei.\n\nJede trägt ein Korallenamulett, damit ziehen sie die Flut. Sechs von ihnen müssen verstummen, und fünf Amulette will ich auf diesem Tisch sehen. Ich versenke sie, wo kein Lot Grund findet.",
        summary: "Besiegt 6 Gischthexen bei den Sirenenfelsen im Südosten und sammelt 5 Korallenamulette.",
        progress: "Wenn Ihr mitsummt, kehrt um und fangt von vorn an.",
        complete: "Fünf Amulette. Kalt wie Fischaugen. Und draußen nur Wind, kein Ton darin … Das habt Ihr gut gemacht. Nehmt, was ein alter Kapitän entbehren kann.",
        objs: &[Obj::Kill { enemies: &[SeaWitch], count: 6, label: "Gischthexen besiegt" }, Obj::Collect { key: "q_coral", name: "Korallenamulett", glyph: Glyph::Amulet, count: 5, from: &[SeaWitch], chance: 0.6 }],
        area: area(-520.0, 250.0, 40.0),
        ..q(Q::SeaWitches, "Wachs in den Ohren", 13, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::Beacons], gold: 210, xp_mult: 0.55, reward: Reward::Potions(5),
        text: "Die von den beiden Schiffen liegen nicht still. Bei Dunkelheit steigen sie in der Wrackbucht aus der Brandung und gehen den Strand ab, als suchten sie die Einfahrt.\n\nIch hätte ihnen leuchten müssen. Das mache ich nicht mehr gut. Aber Ihr könnt sie hinlegen, zehn von ihnen, damit sie liegen bleiben.",
        summary: "Bringt 10 Ertrunkene in der Wrackbucht zur Ruhe.",
        progress: "Ich höre sie bis hier herauf. Einer fragt nach dem Licht.",
        complete: "Keiner ruft mehr. Zehn Kerzen stelle ich heute ins Fenster, eine für jeden. Und für Euch habe ich das hier beiseitegelegt.",
        objs: &[Obj::Kill { enemies: &[Drowned], count: 10, label: "Ertrunkene zur Ruhe gelegt" }],
        area: area(-680.0, -105.0, 34.0),
        ..q(Q::Drowned, "Namen aus der Brandung", 14, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        prereq: &[Q::Ravenheart, Q::SeaWitches], story: true, gold: 420, xp_mult: 0.9, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::MainHand]),
        text: "Jetzt weiß ich, warum es in der Wrackbucht nie ruhig wird. Was der Kult dort nachts über Bord kippte, Schlacke, Ruß, Abraum aus seinen Gruben, hat etwas im Sand gemästet.\n\nDie Fischer sagen Mutter der Dünung dazu: eine Krabbe, breit wie ein Kutter. Hebt sie sich aus dem Sand, wackelt der Strand, und mit jeder Flut kriecht sie näher an den Hafen. Erschlagt sie in der Bucht. Am Kai hält sie keine Mauer auf.",
        summary: "Besiegt die Mutter der Dünung in der Wrackbucht.",
        progress: "Die Becher auf meinem Tisch klirren schon wieder.",
        complete: "Ich stand auf der Mole und habe sie fallen sehen. Hinter mir stand die halbe Stadt. Brandhafen vergisst so etwas nicht, Glutgeweckter – und ich schon gar nicht.",
        objs: &[Obj::Kill { enemies: &[SurfMother], count: 1, label: "Mutter der Dünung besiegt" }],
        area: area(-712.0, -162.0, 20.0),
        ..q(Q::SurfMother, "Die Mutter der Dünung", 15, Coast, Npc::Brina, Npc::Brina)
    },
    QuestDef {
        prereq: &[Q::SurfMother], story: true, gold: 160, xp_mult: 0.55,
        text: "Dornhals' Karte sagt mehr als alle Briefe. Was an unserem Strand anlandete, Gerät und Gefangene, ging nach Osten in die Schlackenöde. Der Kult gräbt nicht blind – er gräbt nach den Splittern des Urfunkens.\n\nIn Schlackenfeste sitzt Thane Brakk Glutbart. Er muss diese Karte sehen. Die Kutsche fährt bis Kohlstatt, von dort führt die Oststraße weiter – oder Ihr sattelt selbst.",
        summary: "Bringt Dornhals' Karte zu Thane Brakk Glutbart nach Schlackenfeste.",
        progress: "",
        complete: "Von der Brandküste, zu Fuß durch die halbe Welt? Zeigt her. … Daher kommen sie also, und ich habe die Straße im Westen nie bewacht. Setzt Euch, Glutgeweckter. Einen wie Euch schicke ich nicht wieder fort.",
        objs: &[Obj::Talk { npc: Npc::Brakk, label: "Mit Thane Brakk gesprochen" }],
        area: area(232.0, 212.0, 10.0),
        ..q(Q::ToGlutfeste, "Der Weg des Grabgeräts", 15, Coast, Npc::Brina, Npc::Brakk)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::SmugglersCove], story: true, gold: 200, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Hands, Slot::Shoulders, Slot::Neck]),
        text: "Dornhals hat noch nie einen Kampf angenommen, den er umgehen konnte. Wird es in der Höhle eng, steigt er aus. Oben auf der Klippe unterhält er ein Signalfeuer, das holt ihm sein Schiff unter die Wand. Und an der Wand hängt eine Strickleiter bis aufs Wasser.\n\nErst das Feuer aus, dann die Leiter ab. Ein Steuermann ohne Schiff und ohne Weg dorthin muss stehen bleiben – und dann redet Ihr mit ihm.",
        summary: "Löscht das Signalfeuer der Schmuggler und kappt die Strickleiter an den Klippen der Schmugglerhöhle.",
        progress: "Beides, hört Ihr? Lasst Ihr ihm eins, nimmt er es.",
        complete: "Sein Schiff lag vor der Klippe und hat gewartet. Kein Zeichen, da hat es die Segel gesetzt. Jetzt hockt er da drin und hat nur noch die Wände.",
        objs: &[
            Obj::Use { x: -600.0, z: -293.0, verb: "Feuer löschen", label: "Signalfeuer gelöscht", look: SpotLook::SignalFire },
            Obj::Use { x: -667.0, z: -239.0, verb: "Leiter kappen", label: "Strickleiter gekappt", look: SpotLook::RopeLadder },
        ],
        area: area(-628.0, -262.0, 34.0),
        ..q(Q::NoEscape, "Zwei Löcher im Bau", 13, Coast, Npc::Orm, Npc::Orm)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], excludes: &[Q::JonteSeized], gold: 175, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Feet]),
        text: "Ihr sollt es von mir hören und nicht vom Kai. Jonte, mein Bruder, bringt nachts Ware an Land, am Zoll vorbei. Aber nichts für die Rußigen, bei meinem Leben! Seit im Hinterland nichts mehr wächst, kostet ein Bund Heilkraut so viel wie früher ein Schaf. Jonte holt es billig von weiter her, dazu Lampenöl und Salz für die, denen der Mann auf See geblieben ist.\n\nGunnar hat Dornhals' Briefe gesehen und unterscheidet jetzt nicht mehr. Noch heute ziehen seine Leute zu Jontes Versteck in der kleinen Bucht vor den Sirenenfelsen. Seid vor ihnen dort. Sagt ihm, er soll ablegen.",
        summary: "Warnt Jonte in seinem Versteck vor den Sirenenfelsen, bevor Gunnars Leute dort sind.",
        progress: "Steht nicht bei mir herum! Sie sind schon unterwegs.",
        complete: "Abgelegt, sagt Ihr, mit vollem Boot? Dann atme ich wieder. Soll Gunnar toben. Das hier hat Jonte bei mir versteckt, für den Fall, dass es eng wird – es war eng. Es gehört Euch.",
        objs: &[Obj::Courier { x: -469.0, z: 223.0, radius: 10.0, secs: 58.0, label: "Jonte gewarnt", to: Waiting::Jonte }],
        area: area(-469.0, 223.0, 12.0),
        ..q(Q::JonteWarned, "Lampenöl und Witwensalz", 13, Coast, Npc::Merle, Npc::Merle)
    },
    QuestDef {
        prereq: &[Q::SmugglerLetters], excludes: &[Q::JonteWarned], gold: 175, xp_mult: 0.5, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Seit ich diese Briefe in der Hand hatte, schlafe ich schlecht. Ich habe Ketten für diesen Hafen geschmiedet und nicht gemerkt, wem sie umgelegt werden. Jedes Boot, das nachts ohne Marke fährt, kann dem Kult gehören. Ich prüfe das nicht mehr von Fall zu Fall.\n\nEins liegt in der kleinen Bucht vor den Sirenenfelsen. Der Mann heißt Jonte und ist Merles Bruder, spart Euch den Blick. Was er dort stapelt, wird eingezogen, heute, ehe er es verschwinden lässt. Brina hat es gebilligt.",
        summary: "Beschlagnahmt Jontes Schmuggelgut in der kleinen Bucht vor den Sirenenfelsen.",
        progress: "Zögert Ihr? Dornhals hat auch klein angefangen.",
        complete: "Kräuter. Öl. Salz. Keine schwarze Hand, kein Kettenglied. … Es bleibt eingezogen, sonst gilt morgen keine Marke mehr. Merle wird an meiner Esse vorbeigehen, ohne zu grüßen. Damit muss ich leben.",
        objs: &[Obj::Use { x: -469.0, z: 223.0, verb: "Beschlagnahmen", label: "Schmuggelgut beschlagnahmt", look: SpotLook::Contraband }],
        area: area(-469.0, 223.0, 12.0),
        ..q(Q::JonteSeized, "Kein Boot ohne Zollmarke", 13, Coast, Npc::Gunnar, Npc::Gunnar)
    },
    QuestDef {
        prereq: &[Q::Beacons], gold: 180, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Legs]),
        text: "Seit die Klippen wieder leuchten, lässt mich das Wasser nicht in Frieden. Gestern Nacht krochen sie den Hang herauf, Ertrunkene und Krabben durcheinander, und wollten das Signalfeuer am Turm auseinanderscharren. Was verrußt ist, erträgt kein ehrliches Feuer.\n\nSie kommen heute wieder, das Knie sagt es mir. Stellt Euch mit mir an den Fuß des Turms und lasst keinen an die Flammen, bis es hell wird.",
        summary: "Verteidigt das Signalfeuer am Fuß des Leuchtturms gegen 3 Wellen aus der Brandung.",
        progress: "Sie kommen in Schüben, wie die Flut. Zählt mit.",
        complete: "Es dämmert, und es brennt. Drei Schübe, und nicht ein Scheit haben sie erwischt. Ich habe viele Kapitäne gekannt, Glutgeweckter. Keiner von denen wäre geblieben.",
        objs: &[Obj::Defend { x: -636.0, z: 192.0, radius: 12.0, foes: &[Drowned, Crab], waves: 3, label: "Wellen zurückgeschlagen", guard: Guarded::LighthouseFire }],
        area: area(-636.0, 192.0, 18.0),
        ..q(Q::BeaconNight, "Wache am Feuer", 13, Coast, Npc::Fenno, Npc::Fenno)
    },
    QuestDef {
        min_level: 10, gold: 150, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Trinket]),
        text: "Drei meiner Gäule stehen im Stall und können nicht auftreten. An der Weststraße lauert ein Rußnackenwolf, groß wie ein Kalb, das Fell weiß verkrustet vom Salz. Salzrücken sagen die Fuhrleute. Im Hinterland findet er nichts mehr, da liegt nur Asche, also hat er die Kutsche für sich entdeckt. Schießt aus dem Ginster, schnappt nach den Fesseln und ist weg.\n\nSein Rudel liegt auf dem Hügel über der Straße. Holt ihn Euch dort oben, bevor er herausfindet, dass Kutscher langsamer sind als Pferde.",
        summary: "Erlegt den Wolf Salzrücken auf dem Hügel über der Weststraße.",
        progress: "Ich fahre nur noch bei Tag. Und ungern.",
        complete: "Erledigt? Dann spanne ich morgen wieder vierspännig an. Die Fuhrleute haben für sein Fell zusammengelegt, das steht Euch zu. Und der Krug hier geht auf mich.",
        objs: &[Obj::Hunt { en: Wolf, name: "Salzrücken", x: -478.0, z: 90.0, label: "Salzrücken erlegt" }],
        area: area(-480.0, 100.0, 26.0),
        ..q(Q::Saltpelt, "Der Graue im Ginster", 12, Coast, Npc::JorinSturmhafen, Npc::JorinSturmhafen)
    },
    QuestDef {
        min_level: 12, gold: 160, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Orm war eben hier, grau im Gesicht. Die Springflut kommt heute lange vor ihrer Zeit, höher als je. Seit die Glut abgesackt ist, hält sich das Meer an keine Tafel mehr.\n\nBei der Gezeitenhöhle sind die Muschelsammler im Watt, Alte und Kinder zumeist. Die sehen das Wasser erst, wenn es ihnen um die Knie steht. Lauft, reitet, schreit sie vom Watt – Ihr müsst vor der Flut dort sein.",
        summary: "Warnt die Muschelsammler bei der Gezeitenhöhle vor der Springflut, bevor das Wasser kommt.",
        progress: "Ihr seid ja noch da! Die Flut ist es nicht.",
        complete: "Ich habe die Körbe gezählt, als sie über den Deich kamen. Es fehlt keiner. Hinter ihnen war das Watt schon weg. Nehmt das, und meinen Dank dazu.",
        objs: &[Obj::Courier { x: -451.0, z: -164.0, radius: 10.0, secs: 79.0, label: "Muschelsammler gewarnt", to: Waiting::ShellGatherers }],
        area: area(-451.0, -164.0, 12.0),
        ..q(Q::SpringTide, "Vor dem Wasser am Watt", 14, Coast, Npc::Brina, Npc::Brina)
    },
    // ==================================================================== Schattenmoor
    QuestDef {
        prereq: &[Q::Ysolde], story: true, gold: 300,
        text: "Die Splitter allein bringen Euch nicht in den Turm am Schwelsee. Als Hjelva fiel, sah ich durch ihre Augen: Tharvold, der den Rußkult führt, hält sein Tor verschlossen, und den Schlüssel trägt sein Diener. Sevrik, den sie Rauchfürst nennen.\n\nEr sitzt im Rauchmoor, östlich von hier, wo die Glut unter dem Wasser schwelt und der Qualm nie abzieht. In Rauchfurt hält Wächterin Sela die letzte Furt. Sucht sie auf – und bleibt auf den Bohlen.",
        summary: "Geht nach Rauchfurt im Rauchmoor und meldet Euch bei Wächterin Sela.",
        progress: "",
        complete: "Von Runa, sagt Ihr? Dann hat sie es also gesehen. Tretet ein, Glutgeweckter. Rauchfurt ist ein Steg, ein paar Dächer und eine Laterne im Qualm – aber es steht noch.",
        objs: &[Obj::Talk { npc: Npc::Sela, label: "Mit Wächterin Sela gesprochen" }],
        area: area(606.0, -24.0, 10.0),
        ..q(Q::ToMoor, "Der Weg nach Rauchfurt", 25, Frost, Npc::Runa, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 360, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Unter den Krötenteichen südlich der Furt schwelt die Glut, und das Wasser ist lau wie Suppe. Den Qualmkröten gefällt das: Sie laichen das ganze Jahr, werden fett und giftig und kommen nachts bis an die Stege.\n\nErschlagt zehn davon. Meine Wachen sollen auf Kultleute achten, nicht auf ihre Knöchel.",
        summary: "Erschlagt 10 Qualmkröten an den Krötenteichen südlich der Furt.",
        progress: "Gestern saß eine im Wachhaus. Im Wachhaus!",
        complete: "Zehn weniger. Die Stege sind wieder Stege und keine Krötenweide. Habt Dank.",
        objs: &[Obj::Kill { enemies: &[BogToad], count: 10, label: "Qualmkröten erschlagen" }],
        area: area(650.0, 110.0, 50.0),
        ..q(Q::ToadPlague, "Laich im lauen Wasser", 25, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 300, xp_mult: 0.6, reward: Reward::Potions(6),
        text: "Wer hier lebt, atmet Qualm, Tag und Nacht, und irgendwann hustet er schwarz. Dagegen hilft nur die Moorlilie, und die wächst allein in den dunklen Tümpeln bei den Krötenteichen.\n\nAcht Blüten brauche ich. Tretet nur auf, wo Gras steht – alles andere ist Schlamm ohne Boden.",
        summary: "Pflückt 8 Moorlilien in den Tümpeln bei den Krötenteichen.",
        progress: "Helle Blüten auf schwarzem Wasser. Selbst im Qualm sieht man sie.",
        complete: "Acht Stück, und keine geknickt. Das reicht für einen Kessel Sud und eine ruhige Nacht in der Furt. Greift ins Regal, nehmt Euch Tränke mit.",
        objs: &[Obj::Gather { node: NodeKind::BogLily, count: 8, label: "Moorlilien gepflückt" }],
        area: area(640.0, 100.0, 50.0),
        ..q(Q::BogLilies, "Gegen den Rauchhusten", 25, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 380, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Im Sumpf westlich von hier tanzen Irrlichter. Das sind Ertrunkene, Glutgeweckter. Die Glut unter dem Wasser lässt sie nicht ruhen; sie hat jedem einen Funken eingebrannt, und nun locken sie Lebende vom Steg.\n\nErlöst acht von ihnen. Und bringt mir fünfmal ihre Irrlichtglut, damit ich sie in meiner Laterne ausbrennen lasse, wie es sich gehört.",
        summary: "Erlöst 8 Irrlichter im Irrlichtsumpf und bringt Bruder Anselm 5 Irrlichtglut.",
        progress: "Bleibt auf dem Steg, wenn sie winken.",
        complete: "Fünf Funken. Seht, wie ruhig sie brennen, sobald niemand mehr an ihnen zerrt. Die Toten haben ihren Schlaf, und Ihr habt meinen Dank.",
        objs: &[Obj::Kill { enemies: &[MoorWisp], count: 8, label: "Irrlichter erlöst" }, Obj::Collect { key: "q_wispglow", name: "Irrlichtglut", glyph: Glyph::Star, count: 5, from: &[MoorWisp], chance: 0.6 }],
        area: area(520.0, 170.0, 50.0),
        ..q(Q::Wisps, "Geliehene Funken", 26, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 390, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Head]),
        text: "Westlich der Furt liegt der Mutterschlick. Dort kocht die Glut den Schlamm von unten, und manches davon steht auf: Moderschleicher. Sie haben zwei Torfstecher geholt, ein Zugpferd und letzte Woche das halbe Fuhrwerk dazu.\n\nHaut acht von ihnen zusammen. Hebt einer den Arm, geht ihm aus der Reichweite.",
        summary: "Besiegt 8 Moderschleicher im Mutterschlick westlich der Furt.",
        progress: "Der Wind steht von Westen. Man riecht sie bis hier.",
        complete: "Acht, gut. Aber meine Leute sagen, der Schlick hebt und senkt sich, als atme darunter etwas. Das gefällt mir nicht.",
        objs: &[Obj::Kill { enemies: &[BogLurker], count: 8, label: "Moderschleicher besiegt" }],
        area: area(470.0, 80.0, 34.0),
        ..q(Q::Lurkers, "Schlick mit Hunger", 26, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::ToMoor], story: true, gold: 260, xp_mult: 0.6,
        text: "Im Norden steckt die alte Abtei bis zu den Fenstern im Moor. Die Schwestern hüteten dort eine Flamme, an der Weltenglut entzündet. Die ist lange aus. Geblieben ist nur Wenna, eine Einsiedlerin, sturer als der Schlamm.\n\nGestern kam ein Zettel von ihr: Auf dem Friedhof wühlt es in den Gräbern. Geht zu ihr und lasst Euch alles berichten.",
        summary: "Geht zur Versunkenen Abtei im Norden und sprecht mit Einsiedlerin Wenna.",
        progress: "",
        complete: "Von Sela? Das wurde Zeit. Schaut Euch um: Hier hat hundert Jahre niemand die Toten gestört. Jetzt scharren sie sich selbst heraus – und von allein tun sie das nicht.",
        objs: &[Obj::Talk { npc: Npc::Wenna, label: "Mit Einsiedlerin Wenna gesprochen" }],
        area: area(640.0, -168.0, 12.0),
        ..q(Q::SunkenAbbey, "Nachricht aus der Abtei", 26, Moor, Npc::Sela, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::Wisps], gold: 420, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::OffHand]),
        text: "Auf dem Galgenhügel hängen sechs Geisterlaternen. Man zündete sie an, damit die Gehenkten hinabfanden, zur Glut, zur Ruhe. Im Qualm sind sie erstickt, und seither stehen die Gehenkten nachts unter ihren Balken und warten.\n\nEin Funke von Euch genügt. Zündet alle sechs wieder an.",
        summary: "Entzündet die 6 Geisterlaternen auf dem Galgenhügel neu.",
        progress: "Meine Zunderbüchse schafft das nicht. Euer Funke schon.",
        complete: "Sechs Flammen im Qualm, ich sehe sie vom Kapellenfenster. Heute wartet dort oben keiner mehr.",
        objs: &[Obj::Gather { node: NodeKind::SpiritLantern, count: 6, label: "Geisterlaternen entzündet" }],
        area: area(520.0, -220.0, 30.0),
        ..q(Q::SpiritLanterns, "Lichter am Galgen", 27, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::SunkenAbbey], gold: 440, xp_mult: 0.6, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Feet]),
        text: "Meine Schwestern liegen seit hundert Jahren hier, und solange die Glut sie von unten wärmte, schliefen sie. Jetzt schwelt sie falsch, zu nah, und der Ruß kriecht in die Särge. Sie kommen als Torfghule herauf, grau und gefräßig.\n\nIch kann nicht jede neu begraben. Legt zehn von ihnen wieder hin. Dann geht zum großen Grab auf dem Friedhof, dort brach die Erde zuerst. Das Weihwasser habe ich hingestellt – segnet das Grab neu.",
        summary: "Besiegt 10 Torfghule bei der Versunkenen Abtei und segnet das große Grab auf dem Friedhof neu.",
        progress: "Ich kenne jede beim Namen. Das macht es nicht leichter.",
        complete: "Zehn liegen wieder, und über dem großen Grab ist die Erde still. Aber Ruß kommt nicht von allein in Särge, Glutgeweckter. Draußen im Sumpf singt ihn jemand hinein.",
        objs: &[
            Obj::Kill { enemies: &[Ghoul], count: 10, label: "Torfghule besiegt" },
            Obj::Use { x: 672.0, z: -198.0, verb: "Grab neu segnen", label: "Grab neu gesegnet", look: SpotLook::OpenGrave },
        ],
        area: area(680.0, -206.0, 30.0),
        ..q(Q::Ghouls, "Die nicht liegen bleiben", 27, Moor, Npc::Wenna, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::Ghouls], gold: 460, xp_mult: 0.6, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Ring]),
        text: "Östlich der Furt hausen Binsenhexen. Sie halten es mit dem Rußkult: Die Toten sollen graben helfen, hinab zur Glut. Jede flicht eine Puppe aus Moorgras und Knochen und singt damit eine Tote aus dem Grab.\n\nBesiegt sechs Hexen und bringt mir vier Hexenpuppen. Die kommen in den Herd.",
        summary: "Besiegt 6 Binsenhexen östlich der Furt und bringt Wenna 4 Hexenpuppen.",
        progress: "Hört Ihr Gesang im Qualm, dann seid Ihr richtig.",
        complete: "Vier Stück. Seht, wie sie brennen – schwarz, ohne Flamme. Horcht: Auf dem Friedhof scharrt nichts mehr. Ich hatte vergessen, wie Stille klingt.",
        objs: &[Obj::Kill { enemies: &[BogWitch], count: 6, label: "Binsenhexen besiegt" }, Obj::Collect { key: "q_doll", name: "Hexenpuppe", glyph: Glyph::Skull, count: 4, from: &[BogWitch], chance: 0.55 }],
        area: area(700.0, -60.0, 30.0),
        ..q(Q::Coven, "Puppen aus Moorgras", 28, Moor, Npc::Wenna, Npc::Wenna)
    },
    QuestDef {
        prereq: &[Q::BogLilies, Q::Lurkers], gold: 520, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Chest]),
        text: "Sela meint, der Mutterschlick atme. Er atmet nicht, er wurzelt. Dort steht ein ertrunkener Baum, älter als die Furt, und seine Wurzeln reichen bis an die schwelende Glut. Die Alten heißen ihn die Torfmutter. Aus ihrem Schlamm kriechen die Schlurfer, ihr Saft macht mir die Lilien bitter.\n\nFällt sie, erholt sich das Moor. Hebt sie die Äste, lauft – wo die niedergehen, bleibt kein Boden.",
        summary: "Geht in den Mutterschlick und fällt die Torfmutter.",
        progress: "Ein Baum hat Geduld. Meine Kranken nicht.",
        complete: "Gefällt, wirklich? Dann wird das Wasser klarer, und meine Lilien mit ihm. Hier, das hebe ich seit Jahren auf, für jemanden, der es verdient.",
        objs: &[Obj::Kill { enemies: &[BogMother], count: 1, label: "Torfmutter gefällt" }],
        area: area(452.0, 92.0, 20.0),
        ..q(Q::BogMother, "Was im Schlick wurzelt", 28, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::BlessedStakes], story: true, gold: 480, xp_mult: 0.6, reward: Reward::Potions(6),
        text: "Ganz im Süden liegt der Schattenhain. Dort lagert Sevriks Garde, Ritter und Weber des Rußkults. Rußritter und Rußweber heißen sie bei uns, weil sie sich Rußtücher vors Gesicht binden. Solange die stehen, kommt keiner an ihren Herrn.\n\nSchlagt eine Bresche: vier Ritter, vier Weber.",
        summary: "Besiegt 4 Rußritter und 4 Rußweber im Schattenhain im Süden.",
        progress: "Im Hain fällt der Ruß so dicht, dass es mittags dämmert.",
        complete: "Acht Tücher weniger im Hain. Sevrik hat niemanden mehr vor sich als Euch. Lasst ihm keine Zeit, neue zu rufen.",
        objs: &[Obj::Kill { enemies: &[VeilKnight], count: 4, label: "Rußritter besiegt" }, Obj::Kill { enemies: &[VeilCaster], count: 4, label: "Rußweber besiegt" }],
        area: area(605.0, 240.0, 30.0),
        ..q(Q::VeilBrood, "Die Garde im Hain", 28, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::VeilBrood], story: true, gold: 900, xp_mult: 1.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Sevrik stammt aus dem Moor wie wir. Dann nahm er die schwarze Hand; heute nennt er sich Rauchfürst und trägt für Tharvold den Schlüssel zum Turm am Schwelsee. Ohne den steht Ihr dort vor verschlossenem Tor.\n\nIhr findet ihn im Steinkreis des Schattenhains. Er schleudert Rußschatten und reißt die Erde auf – holt er aus, springt beiseite. Bringt mir den Schlüssel.",
        summary: "Besiegt Rauchfürst Sevrik im Steinkreis des Schattenhains und nehmt ihm den Turmschlüssel ab.",
        progress: "Über dem Hain steht der Qualm still. Kein gutes Zeichen.",
        complete: "Das ist er also, der Schlüssel. Schwarz von Ruß und doch warm … Sevrik ist gefallen, und Rauchfurt atmet auf, so gut man hier atmen kann. Aber er war nur der Pförtner. Geht zum Schwelsee, Glutgeweckter – der Turm lässt sich jetzt öffnen.",
        objs: &[Obj::Kill { enemies: &[Vael], count: 1, label: "Rauchfürst Sevrik besiegt" }],
        area: area(611.0, 258.0, 18.0),
        ..q(Q::Vael, "Der Schlüsselträger", 29, Moor, Npc::Sela, Npc::Sela)
    },
    // ---- (v7: more quests, and more kinds of them)
    QuestDef {
        prereq: &[Q::ToMoor], gold: 340, xp_mult: 0.5, reward: Reward::Potions(6),
        text: "Otts Junge stand im Morgengrauen vor meiner Tür, nass bis zur Brust. Sein Vater, der Fährmann am Schwarzwasser, hat das Schwelfieber: Das holt sich, wer zu lange im warmen Moorwasser stakt. Er brennt und redet mit seiner toten Frau.\n\nDer Fiebertrank ist fertig, aber er wirkt nur heiß; abgekühlt ist er bloß bittere Brühe. Bringt ihn zur Fähre bei den Krötenteichen, so schnell Euch Pferd oder Beine tragen. Ott hat keine Stunde zu verschenken.",
        summary: "Bringt Moras Fiebertrank heiß zu Fährmann Ott an der Fähre bei den Krötenteichen.",
        progress: "Nicht reden, laufen! Der Trank kühlt mit jedem Wort.",
        complete: "Er schimpft schon wieder über das Fährgeld? Dann ist er über den Berg. Ein Fährmann, der nicht schimpft, ist tot oder nah dran. Nehmt Euch Tränke mit, Ihr habt sie verdient.",
        objs: &[Obj::Courier { x: 714.0, z: 41.0, radius: 10.0, secs: 56.0, label: "Fiebertrank überbracht", to: Waiting::FeveredFerryman }],
        area: area(714.0, 41.0, 12.0),
        ..q(Q::Ferryman, "Ott glüht", 26, Moor, Npc::Mora, Npc::Mora)
    },
    QuestDef {
        prereq: &[Q::ToMoor], gold: 360, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Legs, Slot::Hands, Slot::Chest]),
        text: "Wo die Bohlenwege im Schlamm versinken, fahren meine Kähne: Torf zum Heizen, Mehl, wer zu krank zum Laufen ist. Umgeladen wird an der Anlegestelle vor der Stadt. Nur wird das Wasser dort jede Woche wärmer, und nachts steigt heraus, was Wärme mag: Kröten und Schlurfer. Zwei Kähne haben sie mir schon leck geschlagen.\n\nHeute kommt eine Ladung, auf die halb Rauchfurt wartet. Stellt Euch an die Anlegestelle, bis sie gelöscht ist. Dreimal werden sie kommen, mehr schafft das Moor in einer Nacht nicht.",
        summary: "Verteidigt Ivos Kahnanlegestelle vor Rauchfurt gegen 3 Angriffe aus dem Moor.",
        progress: "Ein Kahn mit Loch ist ein Floß mit schlechter Laune.",
        complete: "Alles an Land, alles trocken, und der Kahn schwimmt noch. Bei mir fahrt Ihr mit, wann Ihr wollt. Und das hier lag obenauf in der Ladung – nehmt es.",
        objs: &[Obj::Defend { x: 494.0, z: -9.0, radius: 14.0, foes: &[BogLurker, BogToad], waves: 3, label: "Angriffe abgewehrt", guard: Guarded::BargeLanding }],
        area: area(494.0, -9.0, 20.0),
        ..q(Q::BargeLanding, "Der Torfkahn", 26, Moor, Npc::JorinNebelfurt, Npc::JorinNebelfurt)
    },
    QuestDef {
        prereq: &[Q::Lurkers], gold: 400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Erz kommt keins mehr über die Bohlen, also schmiede ich mit Torfeisen: Klumpen, die man aus dem Schlick sticht. Nur sticht keiner mehr. Am Mutterschlick ist meinen Leuten ein Schlurfer aufgestanden, hoch wie ein Torfstapel. Torfbuckel heißen sie ihn. Dem Vorarbeiter hat er den Spaten abgenommen und verschluckt. Mit Stiel!\n\nOhne Eisen keine Nägel, ohne Nägel keine Stege. Und meine Stecher gehen erst wieder raus, wenn das Vieh liegt. Macht ihm den Garaus.",
        summary: "Stellt am Mutterschlick den riesigen Moderschleicher Torfbuckel und erlegt ihn.",
        progress: "Erst der Spaten, dann der Stecher. So fängt das an.",
        complete: "Er liegt? Und der Spaten steckt noch drin, sagt Ihr? Den hole ich mir. Gutes Eisen wirft man nicht weg, bloß weil es einmal gefressen wurde. Für Euch habe ich etwas zurückgelegt.",
        objs: &[Obj::Hunt { en: BogLurker, name: "Torfbuckel", x: 485.0, z: 48.0, label: "Torfbuckel erlegt" }],
        area: area(480.0, 55.0, 24.0),
        ..q(Q::Peatmaw, "Der Spatenfresser", 27, Moor, Npc::Tarek, Npc::Tarek)
    },
    QuestDef {
        prereq: &[Q::Coven], excludes: &[Q::IlsePunished], gold: 430, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Almut ist ein Mädchen aus der Furt. Im letzten Winter nahm der Rauchhusten ihr die Mutter, und die Binsenhexen versprachen, die Tote zurückzusingen. Sie ging mit. Nun ist der Zirkel gebrochen, und gestern lag ein Zettel in meiner Kapelle: Sie möchte nach Hause.\n\nSela will sie richten. Ich meine, wer umkehrt, soll einen Steg vorfinden. Nur lassen die Hexen keine der Ihren ziehen. Heute Nacht holen sie Almut aus ihrer Hütte am Rand des Irrlichtsumpfs – es sei denn, Ihr steht davor. Dreimal werden sie es versuchen.",
        summary: "Schützt Almuts Hütte am Rand des Irrlichtsumpfs vor 3 Angriffen der Hexen.",
        progress: "Meine Laterne brennt für Euch beide, bis Ihr zurück seid.",
        complete: "Sie sitzt in der Kapelle, hat eine Schüssel Brei vor sich und bringt vor Weinen keinen Löffel hinunter. Lasst sie. Wer weint, ist wieder da. Sela wird mir die Tür einrennen – dabei stand ich selbst einmal vor ihrer, mit Ruß an den Händen, und sie hat aufgemacht.",
        objs: &[Obj::Defend { x: 565.0, z: 125.0, radius: 12.0, foes: &[BogWitch, Ghoul], waves: 3, label: "Hexen vertrieben", guard: Guarded::IlseHut }],
        area: area(565.0, 125.0, 18.0),
        ..q(Q::IlseSpared, "Eine offene Tür", 28, Moor, Npc::Anselm, Npc::Anselm)
    },
    QuestDef {
        prereq: &[Q::Coven], excludes: &[Q::IlseSpared], gold: 430, xp_mult: 0.5, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Head]),
        text: "Bruder Anselm hat ein weiches Herz und ein kurzes Gedächtnis. Fragt ihn nach Almut, und Ihr hört von einem trauernden Kind. Fragt mich: Sie stand auf dem Friedhof der Abtei und sang die Schwestern aus der Erde, mit eigener Stimme. Und sie wies zwei meiner Wachen einen sicheren Pfad durch den Sumpf. Wir fanden nicht einmal die Stiefel.\n\nSie hockt in ihrer Hütte am Rand des Irrlichtsumpfs. Stellt sie. Legt sie den Ruß ab und kommt mit, soll es mir recht sein. Ich rechne nicht damit.",
        summary: "Stellt Almut die Abtrünnige an ihrer Hütte am Rand des Irrlichtsumpfs.",
        progress: "Ich fälle so ein Urteil nicht gern. Aber einer muss es fällen.",
        complete: "Also hat sie die Hand gehoben statt gesenkt. … Dann ist es entschieden. Anselm wird eine Woche nicht mit mir reden, und er darf das. Ich gehe jetzt zu zwei Familien und sage ihnen, dass es vorbei ist.",
        objs: &[Obj::Hunt { en: BogWitch, name: "Almut die Abtrünnige", x: 565.0, z: 125.0, label: "Almut gestellt" }],
        area: area(565.0, 125.0, 18.0),
        ..q(Q::IlsePunished, "Zwei Wachen ohne Grab", 28, Moor, Npc::Sela, Npc::Sela)
    },
    QuestDef {
        prereq: &[Q::Coven], story: true, gold: 420, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Die Hexen schweigen, doch Sevriks Garde bleibt, und die kämpft nicht offen. Im Schattenhain hängt der Qualm so dicht, dass die Ritter darin verschwinden und hinter Euch wieder heraustreten. So haben sie Selas Leute dreimal geschlagen.\n\nHier sind drei Pfähle, aus dem Dachstuhl der Abtei gesägt. Das Holz hing hundert Jahre über der Flamme der Schwestern, und ich habe jeden gesegnet. Setzt sie rings um den Hain: am Moorweg, am Schwarzwasser, am Steinkreis. Wo sie stehen, zieht der Qualm ab.",
        summary: "Setzt Wennas 3 gesegnete Pfähle um den Schattenhain: Moorweg, Schwarzwasser, Steinkreis.",
        progress: "Mehr als drei gab der Balken nicht her. Setzt sie gut.",
        complete: "Seht nach Süden: Über dem Hain steht zum ersten Mal ein Stück Himmel. Jetzt müssen sie sich zeigen, wenn sie kämpfen wollen. Sela wartet auf Euch – lasst sie nicht warten.",
        objs: &[
            Obj::Use { x: 572.0, z: 212.0, verb: "Pfahl setzen", label: "Pfahl am Moorweg gesetzt", look: SpotLook::StakePlace },
            Obj::Use { x: 648.0, z: 214.0, verb: "Pfahl setzen", label: "Pfahl am Schwarzwasser gesetzt", look: SpotLook::StakePlace },
            Obj::Use { x: 612.0, z: 284.0, verb: "Pfahl setzen", label: "Pfahl am Steinkreis gesetzt", look: SpotLook::StakePlace },
        ],
        area: area(610.0, 240.0, 42.0),
        ..q(Q::BlessedStakes, "Drei Pfähle gegen den Qualm", 28, Moor, Npc::Wenna, Npc::Wenna)
    },
    // ==================================================================== Die verstreuten Funken: über die Landenge
    QuestDef {
        prereq: &[Q::Malvoren], story: true, gold: 300, xp_mult: 0.5, min_level: 29,
        text: "Der Turm ist still, der Riss darunter nicht. Als Tharvold fiel, griff der Aschenfürst nach allem, was sein Diener gehortet hatte, und dabei ist es ihm durch die Finger gestoben: Funken der Weltenglut, hinauf in den Rauch und fort nach Norden, über die Landenge. Wo so einer landet, wärmt er nichts. Er zündet.\n\nJenseits der Landenge liegt Funkenwacht, die Feste von Hauptfrau Yrsa. Folgt der Nordstraße, die zwischen Rußwald und Eiszacken hindurchführt. Die Rußigen werden die Funken auflesen wollen. Seid vor ihnen dort.",
        summary: "Reist auf der Nordstraße über die Landenge nach Funkenwacht und sprecht mit Hauptfrau Yrsa.",
        progress: "",
        complete: "Vom Schwelsee, sagt Ihr? Dann erklärt mir, was seit Nächten auf meine Steppe fällt. Die Hirten haben sich etwas dabei gewünscht, bis die ersten Weiden brannten und die Herden durchgingen. Ich habe Boten geschickt, in jede Richtung, und Ihr seid die erste Antwort. Tretet ein, Glutgeweckter. Platz am Feuer haben wir wenig, Arbeit für zehn.",
        objs: &[Obj::Talk { npc: Npc::Yrsa, label: "Mit Hauptfrau Yrsa gesprochen" }],
        area: area(-250.0, -820.0, 12.0),
        ..q(Q::BeyondTheNeck, "Den Funken nach", 30, Lake, Npc::EmberWarden, Npc::Yrsa)
    },
    // ==================================================================== Bernsteinsteppe (30–33)
    QuestDef {
        prereq: &[Q::BeyondTheNeck], story: true, gold: 380, xp_mult: 0.5, min_level: 29, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Als am Schwelsee der Turm fiel, stand hier der halbe Himmel in Flammen, und am Morgen lag die Glut im Gras. Funken, jeder so groß wie eine Faust. Sie wärmen nichts. Sie liegen nur da und glimmen, und rundherum wird das Vieh bissig und die Raptoren dreist.\n\nMit bloßen Händen fasst sie keiner zweimal an. Nehmt diese Glutpfanne – darin trugen die Hirten früher das Herdfeuer von Lager zu Lager, sie hält dicht. In der Goldgrasebene westlich der Wacht liegen drei Funken. Holt sie herein, ehe etwas mit Zähnen sie findet.",
        summary: "Fangt mit Yrsas Glutpfanne drei Funken in der Goldgrasebene westlich von Funkenwacht ein.",
        progress: "Sucht nach Stellen, an denen das Gras flimmert wie Luft über einer Esse. Und dann Deckel drauf, sofort.",
        complete: "Drei Stück, und der Deckel ist kalt geblieben. Die kommen in den Keller der Wacht, hinter Eisen. Nur hat Bram von der Palisade aus aufgehört zu zählen, wie viele heruntergekommen sind – und an manchen Stellen ist das Gras schon wieder dunkel. Jemand war schneller als wir.",
        objs: &[
            Obj::Use { x: -460.0, z: -855.0, verb: "Funken einfangen", label: "Erster Funke eingefangen", look: SpotLook::FallenSpark },
            Obj::Use { x: -470.0, z: -893.0, verb: "Funken einfangen", label: "Zweiter Funke eingefangen", look: SpotLook::FallenSpark },
            Obj::Use { x: -432.0, z: -938.0, verb: "Funken einfangen", label: "Dritter Funke eingefangen", look: SpotLook::FallenSpark },
        ],
        area: area(-465.0, -900.0, 40.0),
        ..q(Q::SparksInTheGrass, "Was vom Turm herüberflog", 30, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::BeyondTheNeck], gold: 360, xp_mult: 0.4, min_level: 29, reward: Reward::Potions(6),
        text: "Die Hirten treiben ihre Herden nicht mehr hinaus, seit die Funken im Gras liegen, und was im Pferch steht, frisst sich gegenseitig das Futter weg. Mit hungrigen Wachleuten hält man keine Palisade.\n\nAlso holen wir uns das Fleisch, das noch frei herumläuft: sechs Keulen von den Funkenhauern auf den Weiden südlich der Wacht. Gleich daneben steht Sternenhafer, sechs Bund davon reichen mir fürs Brot. Schneidet ihn, solange er noch gelb ist und nicht grau.",
        summary: "Holt 6 Funkenhauerkeulen und schneidet 6 Bund Sternenhafer auf den Weiden südlich von Funkenwacht.",
        progress: "Der Kessel ist heiß, nur liegt noch nichts drin. Keulen und Hafer, bitte.",
        complete: "Das reicht für die ganze Wacht und für die Hirten obendrein. Heute Abend flucht hier keiner über leere Schüsseln. Greift zu, Ihr habt es schließlich herangeschleppt.",
        objs: &[
            Obj::Collect { key: "q_tuskham", name: "Funkenhauerkeule", glyph: Glyph::Food, count: 6, from: &[SteppeBoar], chance: 0.6 },
            Obj::Gather { node: NodeKind::StarOat, count: 6, label: "Sternenhafer geschnitten" },
        ],
        area: area(-275.0, -725.0, 35.0),
        ..q(Q::SteppeFeast, "Schlachttag in Funkenwacht", 30, Steppe, Npc::Talla, Npc::Talla)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], story: true, gold: 400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Legs, Slot::Head, Slot::Hands]),
        text: "Ich kenne die Funkenraptoren, seit ich laufen kann: kleine Trupps, und vor Feuer machen sie kehrt. Jetzt finde ich Fährten von vierzig Tieren nebeneinander, und sie führen mitten durch die Feuerstellen der Hirten. Verrußt, wenn Ihr mich fragt. Die Angst ist weg.\n\nJede Spur läuft nach Osten, in die Raptorenklamm. Seht Euch an, was am Eingang los ist, und erlegt acht von ihnen, damit die Hirten wenigstens bis zum Brunnen kommen.",
        summary: "Erkundet den Eingang der Raptorenklamm im Osten und erlegt 8 Funkenraptoren.",
        progress: "Bleibt gegen den Wind. Sie riechen Euch sonst, lange bevor Ihr sie seht.",
        complete: "Eines, das die anderen um zwei Köpfe überragt und dem es rot aus dem Rachen scheint? Dann stimmt, was die Hirten abends flüstern: Hakensporn hat einen Funken verschluckt und lebt noch. Ich habe sie dafür ausgelacht. Das nehme ich zurück.",
        objs: &[
            Obj::Explore { x: -130.0, z: -895.0, radius: 18.0, label: "Eingang der Raptorenklamm erkundet" },
            Obj::Kill { enemies: &[Raptor], count: 8, label: "Funkenraptoren erlegt" },
        ],
        area: area(-145.0, -905.0, 30.0),
        ..q(Q::RaptorTracks, "Wohin die Rudel ziehen", 31, Steppe, Npc::Bram, Npc::Bram)
    },
    QuestDef {
        prereq: &[Q::BeyondTheNeck], gold: 420, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Feet]),
        text: "Alles, was die Wacht nicht selbst hat, kommt auf meinen Wagen aus dem Süden herauf: Salz, Lampenöl, Nägel. Der letzte Zug ist westlich der Wacht liegen geblieben. Er liegt auf der Seite, ohne Ochsen, die Ladung ringsum verstreut, Goblinpfeile in den Planken.\n\nSammelt die Kisten ein, die noch ganz sind. Und rechnet mit Besuch: Die Krummzähne holen sich den Rest, sobald dort jemand räumt. Bleibt beim Wagen, bis ihnen die Lust vergeht.",
        summary: "Bergt 5 Frachtkisten am umgestürzten Wagen westlich der Wacht und haltet ihn gegen 3 Wellen Goblins.",
        progress: "In den Kisten steckt der Winter von halb Funkenwacht. Lasst keine liegen.",
        complete: "Alle fünf, und die Goblins haben das Weite gesucht? Meine bezahlten Wachen sind beim ersten Pfeil gerannt. Nehmt Euch, was Ihr brauchen könnt.",
        objs: &[
            Obj::Gather { node: NodeKind::CargoCrate, count: 5, label: "Frachtkisten geborgen" },
            Obj::Defend { x: -360.0, z: -760.0, radius: 14.0, foes: &[Goblin, GoblinShaman], waves: 3, label: "Die Karawane gehalten", guard: Guarded::PlunderedCaravan },
        ],
        area: area(-360.0, -760.0, 25.0),
        ..q(Q::Caravan, "Fracht im Gras", 31, Steppe, Npc::Jasper, Npc::Jasper)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], story: true, gold: 400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::OffHand]),
        text: "Ich weiß jetzt, wer uns die Funken aus dem Gras wegholt: die Scharthauer-Goblins im Westen. Sie stopfen sie in Lederbeutel, und nach ein paar Tagen ist aus dem Funken ein Glutstein geworden, schwarz und fest.\n\nEin Goblin hebt nur auf, was er fressen oder eintauschen kann. Das hier tauschen sie. Nehmt ihnen sechs Glutsteine ab und bringt sie her. Ich will sehen, wem das etwas wert ist.",
        summary: "Nehmt den Scharthauer-Goblins westlich von Funkenwacht 6 Glutsteine ab.",
        progress: "Die mit den dicksten Beuteln rennen zuerst. Schneidet ihnen den Weg ab.",
        complete: "Dreht ihn um. Da, eingebrannt: eine schwarze Hand mit hellem Handteller. Auf jedem Stein. Das ist kein Goblinzeichen, das ist der Rußkult. Die Krummzähne sammeln für ihn – und ein Goblin arbeitet nur für jemanden, der ihm mehr Angst macht als sein eigener Häuptling.",
        objs: &[Obj::Collect { key: "q_emberstone", name: "Glutstein", glyph: Glyph::Gem, count: 6, from: &[Goblin, GoblinShaman], chance: 0.55 }],
        area: area(-425.0, -787.0, 30.0),
        ..q(Q::GoblinEmbers, "Kalte Kohlen", 31, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::RaptorTracks], gold: 300, xp_mult: 0.3,
        text: "Eben kam ein Hirtenjunge herein, weiß wie Kalk: ein Trupp Steppentrolle, und sie stapfen nach Norden auf die Hünengräber zu. Da oben sitzt Grabhüter Haldor bei seinen Toten, mutterseelenallein, und der Alte ist noch vor keinem davongelaufen. Leider.\n\nNehmt ein Pferd und reitet, was es hergibt. Ein Troll macht lange Schritte, aber er bleibt bei jedem Stein stehen und überlegt, ob man ihn essen kann. Das ist Euer Vorsprung.",
        summary: "Reitet zu Grabhüter Haldor bei den Hünengräbern im Norden, bevor die Steppentrolle ankommen.",
        progress: "",
        complete: "Bram schickt Euch? Dann hat es der Junge also bis zur Wacht geschafft. Ja, ich spüre sie schon in den Fußsohlen, der Boden zittert. Bleibt bei mir – weglaufen kann ich mit diesen Beinen ohnehin nicht mehr.",
        objs: &[Obj::Courier { x: -345.0, z: -945.0, radius: 10.0, secs: 62.0, label: "Rechtzeitig bei Haldor", to: Waiting::Haldor }],
        area: area(-345.0, -945.0, 12.0),
        ..q(Q::RideToBarrows, "Schneller als Trolle", 31, Steppe, Npc::Bram, Npc::Haldor)
    },
    QuestDef {
        prereq: &[Q::RideToBarrows], gold: 440, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Head]),
        text: "Wisst Ihr, warum die Toten hier liegen bleiben und anderswo aufstehen? Als die Glut absackte, gab man jedem, der in diese Hügel kam, einen Glutstein mit ins Grab. Ein wenig Wärme für unten. Die Steppentrolle riechen das. Sie brechen die Kammern auf und klauben die Steine heraus, und was sie zurücklassen, wird kalt.\n\nErschlagt fünf dieser Wühler. Und sie haben mir die Grablichter umgetreten – vier brennen nicht mehr. Zündet sie wieder an. Ein Toter, der Licht sieht, bleibt, wo er ist.",
        summary: "Erschlagt 5 Steppentrolle bei den Hünengräbern und entzündet 4 umgestoßene Grablichter.",
        progress: "Jedes Mal, wenn es poltert, ist wieder eine Kammer offen. Eilt Euch.",
        complete: "Die vier brennen, ich sehe sie von der Hütte aus, und in den Hügeln rührt sich nichts mehr. Eines noch, und das tragt zu Hauptfrau Yrsa: Vor drei Nächten ging einer im roten Mantel zwischen den Gräbern um, und die Goblins kamen zu ihm wie Hunde zum Napf.",
        objs: &[
            Obj::Kill { enemies: &[HillTroll], count: 5, label: "Steppentrolle erschlagen" },
            Obj::Gather { node: NodeKind::SpiritLantern, count: 4, label: "Grablichter entzündet" },
        ],
        area: area(-275.0, -990.0, 30.0),
        ..q(Q::BarrowTrolls, "Damit die Alten nicht frieren", 32, Steppe, Npc::Haldor, Npc::Haldor)
    },
    QuestDef {
        prereq: &[Q::GoblinEmbers], gold: 500, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]), excludes: &[Q::Krummzahn],
        text: "Halt, halt, Messer weg! Knirz beißt nicht. Knirz hat bloß Hühner geholt, und nur nachts.\n\nDer Häuptling sitzt unten in den Bauen und schluckt die schwarzen Glutsteine, einen nach dem anderen. Davon wächst er und wird dunkel im Kopf. Alle sollen mitschlucken. Knirz' Brüder wollten nicht – jetzt hocken sie oben im Lager in drei Käfigen, und Schiefmaul, der Vogt, zählt jeden Abend nach, ob noch alle drin sind. Macht die Käfige auf, Glühmensch! Dann sind wir fort, weit hinter die Berge, und holen keine Hühner mehr. Wenige.",
        summary: "Öffnet die drei Käfige im Goblinlager Scharthauer und lasst Knirz' Brüder frei.",
        progress: "Pst! Die Schamanen haben Ohren wie Fledermäuse. Und Stöcke.",
        complete: "Eins, zwei, drei – alle Brüder da, alle Ohren dran! Knirz merkt sich Euer Gesicht, für immer, mindestens bis zum Frühling. Da, nehmt. Das lag herum. In einer Tasche. Die auch herumlag.",
        objs: &[
            Obj::Use { x: -432.0, z: -800.0, verb: "Käfig öffnen", label: "Erster Käfig geöffnet", look: SpotLook::GoblinCage },
            Obj::Use { x: -408.0, z: -778.0, verb: "Käfig öffnen", label: "Zweiter Käfig geöffnet", look: SpotLook::GoblinCage },
            Obj::Use { x: -450.0, z: -772.0, verb: "Käfig öffnen", label: "Dritter Käfig geöffnet", look: SpotLook::GoblinCage },
        ],
        area: area(-430.0, -785.0, 28.0),
        ..q(Q::Outcasts, "Wer keine Kohle frisst", 32, Steppe, Npc::Knirz, Npc::Knirz)
    },
    QuestDef {
        prereq: &[Q::Outcasts], gold: 320, xp_mult: 0.3, reward: Reward::Potions(6),
        text: "Zum Häuptling will der Glühmensch? Dann nicht vorn hinein! Vorn ist das große Tor, und davor steht der Mann, der Goblinköpfe zählt. Hinten gibt es einen Schacht, da zieht die schlechte Luft ab. Keiner passt auf. Da ist Knirz hinausgekrochen, jedes Mal, wenn Schiefmaul den Stock holte.\n\nEin weißer Stein liegt davor. Findet den Schacht und erzählt dem Köpfezähler davon. Wenn Knirz es ihm sagt, zählt er bloß Knirz.",
        summary: "Findet Knirz' Luftloch bei den Scharthauerbauen und meldet es Kopfgeldjäger Rask am Eingang.",
        progress: "",
        complete: "Ein Abzug, hinter einem weißen Stein? Seit Wochen laufe ich um diesen Hügel und finde nur das eine Tor. Und ausgerechnet ein Goblin verrät es Euch … Soll mir recht sein. Wenn dem Häuptling die eigenen Leute davonlaufen, wird die Arbeit leichter. Die Stelle merke ich mir für den Tag, an dem wir hinuntersteigen.",
        objs: &[Obj::Explore { x: -158.0, z: -792.0, radius: 10.0, label: "Knirz' Luftloch gefunden" }],
        area: area(-150.0, -786.0, 16.0),
        ..q(Q::KnirzKnowsTheWay, "Hintenherum", 32, Steppe, Npc::Knirz, Npc::Rask)
    },
    QuestDef {
        prereq: &[Q::Caravan], gold: 500, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]), excludes: &[Q::Outcasts],
        text: "Ich habe mich umgehört, wer meine Wagen ausnimmt. Der Häuptling ist es nicht – der kommt aus seinen Bauen nicht mehr heraus, seit er Glutsteine schluckt. Die Überfälle rechnet ein anderer aus: Schiefmaul, sein Vogt, oben im Lager westlich der Wacht. Breit wie ein Fass, und er weiß auf den Tag, wann ich fahre.\n\nSolange der atmet, schicke ich keinen Fuhrmann mehr hinaus. Erschlagt ihn, und sechs seiner Goblins dazu, damit die übrigen es begreifen. Von Käfigen und armen Ausgestoßenen will ich nichts hören. Wer mir die Ochsen stiehlt, ist mir nicht arm genug.",
        summary: "Erschlagt Schiefmaul, Scharthauers Vogt, und 6 Scharthauer-Goblins im Lager westlich der Wacht.",
        progress: "Sucht den, der beim Laufen schnauft. Das ist er.",
        complete: "Schiefmaul liegt? Gut. Dann rollen morgen wieder Räder, zumindest bis der Häuptling sich einen neuen Rechner sucht. An den selbst kommt Ihr allein nicht heran – Kopfgeldjäger Rask am Eingang der Baue wirbt Leute dafür an. Und die in den Käfigen … das macht mit Euch selbst aus, nicht mit mir. Hier, was Euch zusteht.",
        objs: &[
            Obj::Hunt { en: Goblin, name: "Schiefmaul, Scharthauers Vogt", x: -455.0, z: -765.0, label: "Schiefmaul erschlagen" },
            Obj::Kill { enemies: &[Goblin, GoblinShaman], count: 6, label: "Scharthauer-Goblins erschlagen" },
        ],
        area: area(-435.0, -780.0, 30.0),
        ..q(Q::Krummzahn, "Schiefmauls Rechnung", 32, Steppe, Npc::Jasper, Npc::Jasper)
    },
    QuestDef {
        prereq: &[Q::SparksInTheGrass], gold: 420, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Früher hat ein Feuer auf dem Wall gereicht, und kein Raptor kam näher. Die verrußten Biester laufen durch Flammen, als wäre es Nebel. Also müssen die Pfähle selber beißen. Mein Großvater goss Spitzen aus Mondsilber und schmolz Raptorenkrallen mit ein – was sich daran einmal reißt, kommt nicht wieder, und der Rest des Rudels riecht es.\n\nNordöstlich der Wacht tritt Mondsilber aus dem Fels, vier Brocken brauche ich. Die Raptoren streifen gleich nebenan. Fünf Krallen.",
        summary: "Baut 4 Brocken Mondsilber nordöstlich von Funkenwacht ab und bringt Ortwin 5 Raptorenkrallen.",
        progress: "Die Esse brennt. Sie wartet nur noch auf Erz und Krallen.",
        complete: "Sauberes Silber, kaum Schlacke, und die Krallen sind lang genug. Bis morgen früh steckt das alles auf den Pfählen. Seht Euch an der Werkbank um und nehmt, was Euch taugt.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonsilverVein, count: 4, label: "Mondsilber abgebaut" },
            Obj::Collect { key: "q_raptorclaw", name: "Raptorenkralle", glyph: Glyph::Paw, count: 5, from: &[Raptor], chance: 0.6 },
        ],
        area: area(-190.0, -920.0, 35.0),
        ..q(Q::AmberSteel, "Krallen im Pfahl", 32, Steppe, Npc::Ortwin, Npc::Ortwin)
    },
    QuestDef {
        prereq: &[Q::GoblinEmbers, Q::RaptorTracks, Q::BarrowTrolls], story: true, gold: 600, xp_mult: 0.65, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Grabhüter Haldor schwört darauf, und zwei Hirten erzählen dasselbe: Bei den Hünengräbern im Norden wartet nachts einer in rotem Mantel. Ihm liefern die Goblins ihre Glutsteine ab, und sie kuschen vor ihm. Ich wette meinen Helm, dass er die schwarze Hand unter dem Mantel trägt.\n\nEr kommt heute wieder. Östlich von Haldors Hütte liegt ein umgekippter Grabstein, dort soll er die Goblins empfangen. Findet zuerst die Stelle, dann nehmt ihn Euch vor. Ich hätte ihn gern zum Reden hier – aber Rußige lassen sich selten greifen, solange sie noch stehen.",
        summary: "Findet den Treffpunkt bei den Hünengräbern östlich von Haldors Hütte und stellt Funkensammler Hartrad.",
        progress: "Er rechnet mit Goblins, nicht mit Euch. Nutzt das.",
        complete: "Hartrad hieß er, und das trug er auf der Brust? Hört zu: ‚Die Funken gehen zum Grat. Der Rudelführer bekommt, was übrig ist, bis er voll ist.‘ Voll! Sie stopfen Hakensporn mit Glut wie einen Sack und schneiden ihn auf, wenn es sich lohnt. Und alles andere schleppen sie zum Lindwurmgrat.",
        objs: &[
            Obj::Explore { x: -232.0, z: -994.0, radius: 10.0, label: "Hartrads Treffpunkt gefunden" },
            Obj::Hunt { en: DragonCultist, name: "Funkensammler Hartrad", x: -205.0, z: -1000.0, label: "Funkensammler Hartrad gestellt" },
        ],
        area: area(-218.0, -997.0, 26.0),
        ..q(Q::RedCloak, "Ein Käufer für Glutsteine", 32, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::RedCloak], story: true, gold: 1100, xp_mult: 1.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Ich lasse das Tier nicht für den Rußkult fett werden. Und ich will auch nicht erleben, was aus einem Raptor wird, in dem ein ganzer Sack Funken zu Ende brennt.\n\nHakensporn hat sein Lager am hinteren Ende der Raptorenklamm, auf einer Felsplatte, die von unten warm ist. Sein Rudel weicht nicht von ihm. Rechnet damit, dass er aus dem Stand springt, und wenn Ihr ihn verwundet, schreit er die anderen herbei. Macht Schluss mit ihm, Glutgeweckter, ehe es andere auf ihre Art tun.",
        summary: "Erlegt Hakensporn den Rudelführer am hinteren Ende der Raptorenklamm.",
        progress: "Kein Laut aus der Klamm seit heute früh. Das gefällt mir nicht – er lauert.",
        complete: "Es ist vorbei, und Ihr leuchtet durch das Hemd. Was in ihm steckte, ist zu Euch übergesprungen, stimmt es? Vom Wall sah es aus wie ein Funke, der bergauf fliegt. Besser bei Euch als beim Kult, auch wenn mancher hier das anders sieht. Die Steppe kann wieder atmen. Habt Dank.",
        objs: &[Obj::Kill { enemies: &[Scharfzahn], count: 1, label: "Hakensporn erlegt" }],
        area: area(-90.0, -960.0, 18.0),
        ..q(Q::Scharfzahn, "Bevor der Kult ihn holt", 33, Steppe, Npc::Yrsa, Npc::Yrsa)
    },
    QuestDef {
        prereq: &[Q::Scharfzahn], story: true, gold: 240, xp_mult: 0.3,
        text: "Ich habe Hartrads Zettel noch einmal gelesen. Hakensporn war nicht der Einzige, den sie füllen. Da steht eine ‚Mutter im Grün‘ und eine ‚Königin im Glas‘ – das eine klingt nach der Dampfwildnis, das andere nach der Sengwüste. Beides liegt im Süden, hinter der zweiten Landenge.\n\nIch weiß, der Lindwurmgrat beginnt gleich östlich von uns, und Vaska in Wurmhort nähme Euch sofort. Aber was nützen ihre Speere, wenn der Kult vorher zwei volle Säcke Glut dort abliefert? Nehmt ihm erst die weg. Jaspers Wagen setzen Euch in Kohlstatt ab, von da folgt der Straße südwärts über die Landenge. In Dampfhain fragt nach Hainhüterin Nayla.",
        summary: "Reist nach Süden in die Dampfwildnis und sprecht mit Hainhüterin Nayla in Dampfhain.",
        progress: "",
        complete: "Von der Steppe herunter, den ganzen Weg? Ihr tragt Glut in Euch, das merkt hier jedes Blatt – seht nur, wie sich die Ranken am Tor nach Euch drehen. Seit dem Funkenflug wächst die Wildnis in einer Nacht so viel wie sonst im Jahr. Kommt herein, Dampfhain kann Euch brauchen.",
        objs: &[Obj::Talk { npc: Npc::Nayla, label: "Mit Hainhüterin Nayla gesprochen" }],
        area: area(-250.0, 810.0, 12.0),
        ..q(Q::ToSmaragdhain, "Dem Funkenflug nach", 33, Steppe, Npc::Yrsa, Npc::Nayla)
    },
    // ==================================================================== Smaragdwildnis (32–35)
    QuestDef {
        prereq: &[Q::ToSmaragdhain], story: true, gold: 440, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Nordwestlich der Palisade ziehen wir die Setzlinge, aus denen einmal der Hain wird – jeder Stamm, den Ihr hier seht, hat dort angefangen. Seit die Funken gefallen sind, schieben sich Drosselranken aus dem Unterholz in die Beete und zerren die jungen Bäume aus der Erde. Hinter ihnen kommen die Farnspinnen.\n\nSolange ich lebe, hat die Wildnis nie die Hand gegen uns erhoben. Stellt Euch in die Gärten und bleibt, bis es aufhört. Warum sie es tut, finden wir danach heraus.",
        summary: "Haltet die Setzlingsgärten nordwestlich von Dampfhain gegen 3 Wellen Drosselranken und Farnspinnen.",
        progress: "Wenn die Blätter zittern und kein Lüftchen geht, dann kommen sie.",
        complete: "Es wird still im Unterholz. Die Beete stehen noch, und in ihnen der Hain, den unsere Enkel einmal sehen sollen. Das vergesse ich Euch nicht.",
        objs: &[Obj::Defend { x: -320.0, z: 755.0, radius: 14.0, foes: &[Strangler, JungleSpider], waves: 3, label: "Setzlingsgärten gehalten", guard: Guarded::SeedlingBeds }],
        area: area(-320.0, 755.0, 20.0),
        ..q(Q::Seedlings, "Hundert Jahre in einem Beet", 33, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], story: true, gold: 420, xp_mult: 0.35, reward: Reward::Potions(6),
        text: "Das halbe Dorf liegt, und den Kleinen laufen die Lippen grün an. Es kommt aus den Krügen. Unser Wasser stammt aus dem Froschgrund, und dort sitzen seit dem Funkenflug die Dampfkröten an den Quellen und speien hinein. Das Zeug schimmert im Dunkeln.\n\nDieser Sud bindet das Gift. Westlich von Dampfhain, im Froschgrund, entspringen drei Quellen – in jede einen guten Schuss. Und wenn eine Kröte den Hals bläht, dreht das Gesicht weg.",
        summary: "Gießt Sajas Gegengift in die drei leuchtenden Quellen im Froschgrund westlich von Dampfhain.",
        progress: "Sucht den Schimmer zwischen den Wurzeln. Gesundes Wasser macht kein Licht.",
        complete: "Der Bodensatz in meinen Krügen setzt sich schon, bald kann man wieder daraus trinken. Nur eines geht mir nicht aus dem Kopf: Von allein fängt keine Kröte an zu glimmen. Die haben etwas gefressen, das nicht in diesen Wald gehört.",
        objs: &[
            Obj::Use { x: -455.0, z: 850.0, verb: "Gegengift eingießen", label: "Nördliche Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -470.0, z: 905.0, verb: "Gegengift eingießen", label: "Westliche Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -400.0, z: 915.0, verb: "Gegengift eingießen", label: "Südliche Quelle gereinigt", look: SpotLook::FoulSpring },
        ],
        area: area(-440.0, 885.0, 35.0),
        ..q(Q::PoisonedSprings, "Wasser, das leuchtet", 33, Jungle, Npc::Saja, Npc::Saja)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 380, xp_mult: 0.25, reward: Reward::Potions(6),
        text: "Seit hier alles wuchert, schmeckt die Hälfte davon nach Ruß, und die Fische aus dem Fluss setze ich keinem Gast mehr vor. Was noch geht, sind Krötenschenkel, knusprig, mit grünem Pfeffer.\n\nBloß sind die Dampfkröten am Südrand, bei den Fledermausgrotten, inzwischen dicker als mein Kescher. Sechs Schenkel brauche ich. Hinten abschneiden, hört Ihr? Vorn sitzt das Gift. Soweit ich weiß.",
        summary: "Bringt Pemm 6 Krötenschenkel von den Dampfkröten am Südrand, bei den Fledermausgrotten.",
        progress: "Hinten, nicht vorn! Bisher hat sich jedenfalls keiner beschwert.",
        complete: "Na, das sind Keulen! Heute Abend ist die Stube voll. Ihr kriegt den ersten Teller, noch heiß … nicht? Ihr schaut wie einer, der die Kröte lebend gesehen hat. Dann nehmt eben das hier.",
        objs: &[Obj::Collect { key: "q_toadleg", name: "Krötenschenkel", glyph: Glyph::Food, count: 6, from: &[JungleToad], chance: 0.7 }],
        area: area(-200.0, 940.0, 30.0),
        ..q(Q::ToadLegs, "Was noch in den Topf darf", 33, Jungle, Npc::Pemm, Npc::Pemm)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 420, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::Head]),
        text: "Über den Westpfad ziehen meine Flößer die Stämme zum Wasser. Zogen. Seit dem Funkenflug weben die Farnspinnen dort in einer Nacht mehr zu, als wir am Tag freihacken, und groß wie Jagdhunde sind sie geworden. Vorgestern haben wir einen Tuchhändler aus den Fäden geholt. Er atmet. Mehr will ich dazu nicht sagen.\n\nFünf Spinnen müssen weg, und fünf Eiernetze müssen brennen, ehe sich darin etwas regt. Ihr habt doch Glut in den Fingern – hier wäre sie einmal zu etwas gut.",
        summary: "Räumt den Westpfad: Erschlagt 5 Farnspinnen und verbrennt 5 Eiernetze.",
        progress: "Schaut nach oben, bevor Ihr unter einem Ast durchgeht. Jedes Mal.",
        complete: "Pfad frei, Brut verkohlt? Dann schleppen wir morgen wieder Holz. Ihr seid der Zweitbeste, den ich diese Woche hätte brauchen können – der Beste wäre Tamo, und der fehlt mir. Womit wir beim nächsten Ärger wären …",
        objs: &[
            Obj::Kill { enemies: &[JungleSpider], count: 5, label: "Farnspinnen erschlagen" },
            Obj::Gather { node: NodeKind::WebSac, count: 5, label: "Eiernetze verbrannt" },
        ],
        area: area(-400.0, 780.0, 30.0),
        ..q(Q::EmeraldWebs, "Fäden über dem Schleppweg", 33, Jungle, Npc::Ari, Npc::Ari)
    },
    QuestDef {
        prereq: &[Q::EmeraldWebs], gold: 260, xp_mult: 0.2,
        text: "Tamo ist mein bester Flößer und der verfressenste dazu. Vor vier Tagen ist er los, Harz zapfen bei den Fledermausgrotten im Südosten. „Stell mir den Teller warm“, hat er gerufen. Viermal habe ich ihn abends wieder weggeräumt.\n\nSeht nach ihm. Und falls er bloß trödelt, richtet ihm aus: Den nächsten Stamm zieht er allein.",
        summary: "Sucht Flößer Tamo bei den Fledermausgrotten im Südosten der Wildnis.",
        progress: "",
        complete: "Der Alte hat jemanden losgeschickt? Dann hat er sich gesorgt, auch wenn er es als Gebrüll verpackt. Allein Stämme ziehen, ja? Gern – wenn ich hier je wieder herauskomme. Die Flatterer lassen mich nicht.",
        objs: &[Obj::Talk { npc: Npc::Tamo, label: "Flößer Tamo gefunden" }],
        area: area(-60.0, 965.0, 12.0),
        ..q(Q::LostRafter, "Vier leere Teller", 33, Jungle, Npc::Ari, Npc::Tamo)
    },
    QuestDef {
        prereq: &[Q::LostRafter], gold: 460, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Feet]),
        text: "Ein Schwarm Dunstflatterer, ein Flügel ins Gesicht, und meine Fackel lag im Wasser. Mit dem vollen Harzfass auf dem Buckel finde ich im Finstern nicht hinaus. Also hocke ich seit vier Tagen hier und führe Buch über Fledermäuse.\n\nWeiter drinnen in den Grotten stehen Leuchtpilze. Sechs davon an einem Stock, und ich sehe genug bis zum Fluss. Und wenn dabei fünf von den Flatterern auf der Strecke bleiben, kann ich vielleicht wieder schlafen, ohne mitzuzählen.",
        summary: "Bringt Tamo 6 Leuchtpilze aus den Fledermausgrotten und erschlagt dort 5 Dunstflatterer.",
        progress: "… zweihundertvier, zweihundertfünf – ach, Ihr. Habt Ihr die Pilze?",
        complete: "Das schimmert ja wie ein Krötenbauch – und riecht auch so. Herrlich! Damit bin ich vor der Nacht am Fluss. Richtet Ari aus, er soll den Teller warm stellen. Und das hier ist für Euch, vom Harzgeld.",
        objs: &[
            Obj::Gather { node: NodeKind::GlowShroom, count: 6, label: "Leuchtpilze gepflückt" },
            Obj::Kill { enemies: &[GrottoBat], count: 5, label: "Dunstflatterer erschlagen" },
        ],
        area: area(-105.0, 930.0, 30.0),
        ..q(Q::Glowlight, "Heimweg im grünen Schein", 34, Jungle, Npc::Tamo, Npc::Tamo)
    },
    QuestDef {
        prereq: &[Q::ToSmaragdhain], gold: 460, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Shoulders]),
        text: "Südöstlich der Palisade steht Schattenholz, kein härteres wächst in der Wildnis. Dort hatte ich meinen Holzplatz. Jetzt sitzt mittendrin eine Drosselranke, dick wie ein Stamm und älter als ich. Die Jungs sagen Borkendrossler zu ihr. Zwei Äxte hat das Ding samt Stiel verschluckt, und einen meiner Leute hätte es um ein Haar hinterhergezogen.\n\nLegt ihn um. Danach schlagt mir vier Stämme Schattenholz – die Palisade braucht Balken, und zwar gestern.",
        summary: "Fällt den Borkendrossler an Holts Holzplatz südöstlich von Dampfhain und schlagt 4 Stämme Schattenholz.",
        progress: "Hält still wie ein Stamm, bis einer nah genug ist. Dann nicht mehr.",
        complete: "Er liegt, und die Stämme sind gerade gewachsen. Dann wird auf meinem Platz wieder gesägt statt gebetet. Das hier habe ich aus dem ersten Abschnitt gemacht – nehmt es mit.",
        objs: &[
            Obj::Hunt { en: Strangler, name: "Der Borkendrossler", x: -160.0, z: 900.0, label: "Borkendrossler gefällt" },
            Obj::Gather { node: NodeKind::ShadowLog, count: 4, label: "Schattenholz geschlagen" },
        ],
        area: area(-175.0, 890.0, 25.0),
        ..q(Q::Gnarlstrangler, "Zwei Äxte hat er schon", 34, Jungle, Npc::Holt, Npc::Holt)
    },
    QuestDef {
        prereq: &[Q::Seedlings, Q::PoisonedSprings], story: true, gold: 520, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Ranken, die Beete überfallen, Kröten, die Licht speien – das sind nicht zwei Übel, das ist eines. Und es kommt von Süden, aus dem Hain der Dryaden. Dort steht die Hainmutter der Dryaden, und die Alten sagen, jeder Baum der Wildnis sei ihr Kind und höre auf sie.\n\nSeit dem Funkenflug sitzt den Lianendryaden und Drosselranken dort etwas unter der Rinde, klein und heiß wie ein Kohlestück. Schneidet fünf dieser Glutsamen heraus und bringt sie mir. Seht Euch auch im Hain um – aber haltet Abstand zur Mutter.",
        summary: "Sammelt 5 Glutsamen von Lianendryaden und Drosselranken und erkundet den Hain der Dryaden im Süden.",
        progress: "Sie sind warm in der Hand. Ihr mit Eurem Funken merkt es früher als jeder von uns.",
        complete: "So etwas trägt kein Baum. Da hat jemand einen Funken in eine Hülse gedrückt und sie unter die Rinde geschoben, Stamm für Stamm. Und die Mutter – Ihr habt das Glimmen in ihrer Brust gesehen, nicht wahr? Die ‚Mutter im Grün‘, von der Ihr spracht. Der Rußkult hat sie gefüllt wie ein Gefäß.",
        objs: &[
            Obj::Collect { key: "q_emberseed", name: "Glutsamen", glyph: Glyph::Flame, count: 5, from: &[Dryad, Strangler], chance: 0.6 },
            Obj::Explore { x: -330.0, z: 935.0, radius: 16.0, label: "Hain der Dryaden erkundet" },
        ],
        area: area(-315.0, 940.0, 30.0),
        ..q(Q::EmberSeeds, "Was in der Rinde glimmt", 34, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::PoisonedSprings], gold: 540, xp_mult: 0.35, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), excludes: &[Q::BurnTheThorns],
        text: "Holt kennt für alles dasselbe Mittel, und es hat einen Stiel. Aber ich habe die Dryaden gesehen: Sie rasen nicht aus Bosheit. Sie haben Fieber, dasselbe, das unseren Kindern die Lippen gefärbt hat, nur sitzt es bei ihnen im Stamm. Ein Funke, der nichts wärmt und alles reizt.\n\nAus Lotus und Harz habe ich eine Salbe gerührt, die kühlt. Am Rand des Hains stehen drei welke Dryadenbäume – streicht sie dort auf die Rinde. Kommen ihre Geister zur Ruhe, dann folgen ihnen vielleicht die übrigen.",
        summary: "Tragt Sajas Heilsalbe auf drei welke Dryadenbäume am Rand des Hains der Dryaden auf.",
        progress: "Mit der flachen Hand, langsam. Ein Baum vergisst keine grobe Berührung.",
        complete: "Der Wind von Süden riecht anders, merkt Ihr es? Weniger nach Rauch. Holt wird brummen, ich hätte ihm das Holz verdorben. Das halte ich aus. Dies hier habe ich aus altem Dryadenharz gekocht – es gehört Euch, und mein Dank dazu.",
        objs: &[
            Obj::Use { x: -260.0, z: 975.0, verb: "Heilsalbe auftragen", label: "Erster Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
            Obj::Use { x: -375.0, z: 925.0, verb: "Heilsalbe auftragen", label: "Zweiter Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
            Obj::Use { x: -300.0, z: 905.0, verb: "Heilsalbe auftragen", label: "Dritter Dryadenbaum geheilt", look: SpotLook::SickDryadTree },
        ],
        area: area(-310.0, 935.0, 40.0),
        ..q(Q::HealTheGrove, "Fieber im Holz", 34, Jungle, Npc::Saja, Npc::Saja)
    },
    QuestDef {
        prereq: &[Q::Gnarlstrangler], gold: 540, xp_mult: 0.35, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]), excludes: &[Q::HealTheGrove],
        text: "Fieber, sagt Saja. Schön. Ein Keiler mit Fieber rennt einen genauso um, und dem legt auch keiner Umschläge auf. Letzte Woche hingen drei meiner Leute am Stamm, festgespießt mit Dornen, so lang wie mein Arm bis zum Ellbogen. Zwei davon holzen nie wieder.\n\nSechs Lianendryaden müssen fallen. Und aus ihnen will ich vier Stücke Dryadenherzholz. Kein Holz federt besser – daraus baue ich Bögen für die Palisade, und die haben wir bald nötig.",
        summary: "Fällt 6 Lianendryaden im Hain der Dryaden und bringt Holt 4 Stücke Dryadenherzholz.",
        progress: "Manche flicken die anderen wieder zusammen. Die nehmt Euch zuerst vor.",
        complete: "Sechs, und das Holz ist dicht und ohne Riss. Saja schaut durch mich hindurch, seit sie davon weiß. Soll sie – ihre Kranken liegen hinter meiner Palisade. Nehmt, was ich daraus schon gefertigt habe.",
        objs: &[
            Obj::Kill { enemies: &[Dryad], count: 6, label: "Lianendryaden gefällt" },
            Obj::Collect { key: "q_heartwood", name: "Dryadenherzholz", glyph: Glyph::Leaf, count: 4, from: &[Dryad], chance: 0.55 },
        ],
        area: area(-320.0, 950.0, 28.0),
        ..q(Q::BurnTheThorns, "Holts Antwort", 34, Jungle, Npc::Holt, Npc::Holt)
    },
    QuestDef {
        prereq: &[Q::EmberSeeds], story: true, gold: 1300, xp_mult: 1.3, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Legs]),
        text: "Als ich klein war, lief ich in den Hain, wenn ich Kummer hatte, und die Hainmutter der Dryaden senkte ihre Zweige über mich, bis ich schlief. Das dort unten trägt noch ihre Gestalt. Mehr nicht. In ihr brennt die Glut des Kults, und durch sie hetzt er die ganze Wildnis auf uns.\n\nNehmt ihr den Funken, auch wenn sie daran vergeht. Sie lässt Ranken aus der Erde schießen, schleudert Dornen und schließt ihre Wunden, sobald Ihr nachlasst – also lasst nicht nach. Tragt es ihr nicht nach. Ich tue es auch nicht.",
        summary: "Befreit die Hainmutter der Dryaden im Hain der Dryaden von dem Funken, der in ihr brennt.",
        progress: "Kein Vogel singt mehr im Süden. Die Wildnis wartet auf Euch.",
        complete: "Alle Wipfel haben sich auf einmal geneigt, ich habe es vom Tor aus gesehen. Sie ruht. Und ihre Glut ist zu Euch gegangen statt zum Kult – nun tragt Ihr zwei davon. Ihr müsst nicht sagen, wie es sich anfühlt. Gebt nur acht, dass es Euch nicht ergeht wie ihr.",
        objs: &[Obj::Kill { enemies: &[DryadMother], count: 1, label: "Hainmutter der Dryaden befreit" }],
        area: area(-345.0, 962.0, 18.0),
        ..q(Q::DryadMother, "Was von ihr übrig ist", 35, Jungle, Npc::Nayla, Npc::Nayla)
    },
    QuestDef {
        prereq: &[Q::DryadMother], story: true, gold: 300, xp_mult: 0.2,
        text: "Heute früh lag ein Reiter aus Sengmark vor unserem Tor, halb tot vor Durst. In der Sengwüste ist ein Funke gefallen, sagt er, und wo in den Brunnen Wasser stand, steht jetzt Glas. Karawanenmeisterin Zahra gibt die Stadt auf, wenn niemand kommt. Der letzte Zug zieht ab, bevor es dunkel wird.\n\nSengmark liegt östlich von hier, hinter der Wildnis, mitten im Sand. Reitet und schont Euer Tier nicht. Zieht Zahra ab, dann holt sich der Kult dort ungestört, was er will.",
        summary: "Reitet nach Osten und erreicht Karawanenmeisterin Zahra in Sengmark, bevor ihre Karawane aufbricht.",
        progress: "",
        complete: "Von Dampfhain, in einem Ritt? Euer Tier dampft ja. Und Ihr seid einer von denen mit der Glut im Leib … Gut. Abladen, Leute, wir bleiben! Für einen, der so reitet, überlasse ich Sengmark nicht dem Sand.",
        objs: &[Obj::Courier { x: 250.0, z: 820.0, radius: 14.0, secs: 145.0, label: "Rechtzeitig in Sengmark", to: Waiting::Town }],
        area: area(250.0, 820.0, 14.0),
        ..q(Q::ToSandmark, "Glas in den Brunnen", 35, Jungle, Npc::Nayla, Npc::Zahra)
    },
    // ==================================================================== Glaswüste (34–37)
    QuestDef {
        prereq: &[Q::ToSandmark], story: true, gold: 480, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Haltet den Becher ins Licht, ehe Ihr trinkt. Seht Ihr den Schimmer am Grund? Seit der Funke in die Wüste fiel, backt der Sand zu Glas, und jetzt ist das Glas im Wasser angekommen. Im Ostbrunnen zuerst. Zwei meiner Treiber haben daraus getrunken; sie reden seither, als hätten sie Kiesel im Mund.\n\nNachts steigen Dünentausendfüßler in den Schacht, den Leib voll Glasgift. Schneidet fünfen die Glasgiftblase heraus, Imrik soll sich ansehen, was darin kocht. Und legt den Deckel auf den Ostbrunnen, ehe noch mehr hineinkriecht.",
        summary: "Nehmt Dünentausendfüßlern 5 Glasgiftblasen ab und verschließt den Ostbrunnen östlich von Sengmark.",
        progress: "Wer Durst hat, fragt erst mich, aus welchem Fass.",
        complete: "Fünf Blasen, und der Deckel liegt. Das verschafft uns ein paar Tage. Nur begreife ich eines nicht: Tausendfüßler suchen Schatten, kein Wasser. Etwas unter dem Sand treibt sie in unsere Schächte.",
        objs: &[
            Obj::Collect { key: "q_glassvenom", name: "Glasgiftblase", glyph: Glyph::Drop, count: 5, from: &[Centipede], chance: 0.55 },
            Obj::Use { x: 440.0, z: 760.0, verb: "Brunnen abdecken", label: "Ostbrunnen abgedeckt", look: SpotLook::OpenWell },
        ],
        area: area(430.0, 780.0, 30.0),
        ..q(Q::BitterWater, "Glas im Becher", 35, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 320, xp_mult: 0.25,
        text: "Seht Ihr den Jungen dort im Schatten meines Wagens? Nadirs Sohn. Zwei Tage ist er gelaufen, von den Gläsernen Dünen im Osten bis hierher. Seinem Vater ist dort die Achse gebrochen, und die Fässer hatte er am Ostbrunnen gefüllt. Sie mussten alles weggießen.\n\nHier sind Schläuche aus meinem eigenen Vorrat, sauberes Wasser. Bringt sie hin, und trödelt nicht – auf verglastem Sand kocht ein Schlauch schneller leer, als man denkt.",
        summary: "Tragt Rasuls Wasserschläuche rechtzeitig zu Händler Nadir bei den Gläsernen Dünen im Osten.",
        progress: "",
        complete: "Schläuche! Volle! Erst die Kinder, dann die Ochsen, dann ich – nein, erst ich, nur einen Schluck. Ihr habt bei Nadir etwas gut, Fremder. Das sage ich nicht oft, und ungern.",
        objs: &[Obj::Courier { x: 470.0, z: 855.0, radius: 10.0, secs: 90.0, label: "Wasser rechtzeitig gebracht", to: Waiting::StrandedCaravan }],
        area: area(470.0, 855.0, 12.0),
        ..q(Q::WaterRun, "Zwei Tage ohne Fass", 35, Desert, Npc::Rasul, Npc::Nadir)
    },
    QuestDef {
        prereq: &[Q::WaterRun], gold: 500, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Head]),
        text: "Jetzt, da mir die Zunge nicht mehr am Gaumen klebt, zum Geschäft. Als die Achse brach, rutschte die halbe Ladung den Dünenkamm hinunter. Der Sand dort unten ist Glas geworden, und im Glas wohnen Scherbenskorpione. Sie setzen sich auf alles, was Schatten wirft, und meine Kisten werfen guten Schatten.\n\nHolt mir fünf Frachtkisten herauf. Und erschlagt fünf von den Biestern, sonst sitzen sie morgen auf dem Wagen statt auf der Ware.",
        summary: "Holt 5 Frachtkisten aus den Gläsernen Dünen zurück und tötet dort 5 Scherbenskorpione.",
        progress: "Hebt die Kisten gerade an. In zweien ist Glas, und davon liegt hier schon genug herum.",
        complete: "Fünf Kisten, und nichts klirrt, was nicht klirren soll! Die Achse flicke ich bis zum Abend. Greift zu, sucht Euch etwas aus – aber nur ein Stück. Ich bin dankbar, nicht verrückt.",
        objs: &[
            Obj::Gather { node: NodeKind::CargoCrate, count: 5, label: "Frachtkisten geborgen" },
            Obj::Kill { enemies: &[GlassScorpion], count: 5, label: "Scherbenskorpione erschlagen" },
        ],
        area: area(440.0, 885.0, 30.0),
        ..q(Q::StrandedCaravan, "Was vom Wagen fiel", 35, Desert, Npc::Nadir, Npc::Nadir)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 400, xp_mult: 0.25, reward: Reward::Potions(6),
        text: "Wasser schenke ich keines mehr aus, seit es glitzert. Bleibt Feuerdornschnaps: Der brennt so scharf, dass sich kein Glas darin hält, sagt Imrik, und der muss es wissen. Seither trinkt halb Sengmark bei mir, und mein letztes Fass klingt hohl.\n\nFeuerdorn steht auf den Felsen nordöstlich der Stadt, zwischen den Dünen. Schneidet mir sechs Zweige, mit den Beeren dran. Und zieht Handschuhe an. Der Strauch heißt nicht so, weil er hübsch leuchtet.",
        summary: "Schneidet 6 Zweige Feuerdorn auf den Felsen nordöstlich von Sengmark, zwischen den Dünen.",
        progress: "Zweige mit Beeren, hört Ihr? Kahle Dornen habe ich selbst genug – fragt meine Gäste.",
        complete: "Sechs Zweige, und die Beeren sind prall. Das gibt ein Fass, und ein Fass reicht für eine Woche ohne Brunnen. Setzt Euch, der erste Becher gehört Euch. Atmet vorher aus.",
        objs: &[Obj::Gather { node: NodeKind::Firethorn, count: 6, label: "Feuerdorn geschnitten" }],
        area: area(350.0, 745.0, 28.0),
        ..q(Q::FireSpice, "Was man hier noch trinken kann", 35, Desert, Npc::Dalia, Npc::Dalia)
    },
    QuestDef {
        prereq: &[Q::BitterWater], story: true, gold: 520, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Ich blase Glas, seit ich einen Halm halten kann, und ich sage Euch: Was in diesen Blasen schwappt, hat kein Ofen geschmolzen. Das ist Sand, den ein Funke der Weltenglut verflüssigt hat, und er ist noch immer warm. Irgendwo da draußen liegt die Stelle, von der er ausgeht.\n\nNehmt meine drei Spiegel. Setzt sie auf die Sockel auf den Kämmen der Gläsernen Dünen und dreht jeden, bis er aufleuchtet. Wo sich die drei Strahlen treffen, müssen wir suchen.",
        summary: "Richtet 3 Spiegel auf den Sockeln der Gläsernen Dünen aus, um die Quelle des Glases zu finden.",
        progress: "Dreht langsam. Wenn der Spiegel aufleuchtet, lasst ihn los und rührt ihn nicht mehr an.",
        complete: "Drei Strahlen, ein Punkt: Südwesten, die Skorpionsgrube. Dort ist der Funke eingeschlagen. Und dort haust nach den alten Fuhrmannsgeschichten die Scherbenkönigin, die Mutter aller Skorpione. Ich fürchte, sie hat ihn lange vor uns gefunden.",
        objs: &[
            Obj::Use { x: 370.0, z: 870.0, verb: "Spiegel ausrichten", label: "Erster Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
            Obj::Use { x: 450.0, z: 920.0, verb: "Spiegel ausrichten", label: "Zweiter Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
            Obj::Use { x: 400.0, z: 945.0, verb: "Spiegel ausrichten", label: "Dritter Spiegel ausgerichtet", look: SpotLook::MirrorPlinth },
        ],
        area: area(410.0, 910.0, 40.0),
        ..q(Q::GlassMirrors, "Wohin das Glas schaut", 36, Desert, Npc::Imrik, Npc::Imrik)
    },
    QuestDef {
        prereq: &[Q::ToSandmark], gold: 560, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]),
        text: "Mein Lehrling wollte Glas holen, draußen in den Dünen nördlich der Stadt. Gutes Glas, sagte er, liegt dort jetzt einfach herum. Zurück kam sein Esel, mit einem halben Sattel. Die Fuhrleute kennen das Tier, das dort jagt: ein Scherbenskorpion, hoch wie ein beladener Karren. Karrenknacker nennen sie ihn. Zwei Karawanen hat er aufgebrochen wie Nüsse.\n\nErlegt ihn. Die Scheren bringt mit, wenn Ihr sie tragen könnt; aus solchem Glas lässt sich eine Schneide ziehen.",
        summary: "Tötet Karrenknacker, den riesigen Scherbenskorpion in den Dünen nördlich von Sengmark.",
        progress: "Zielt auf die Gelenke. Glas bricht dort, wo es dünn ist.",
        complete: "Das sind sie also. Schwerer, als ich dachte. Der Junge hätte sie gern gesehen. Nehmt Euch aus meiner Werkstatt, was Euch taugt – heute feilsche ich nicht.",
        objs: &[Obj::Hunt { en: GlassScorpion, name: "Karrenknacker", x: 300.0, z: 700.0, label: "Karrenknacker erlegt" }],
        area: area(300.0, 700.0, 20.0),
        ..q(Q::Shardclaw, "Ein Lehrling, zwei Karawanen", 36, Desert, Npc::Kasim, Npc::Kasim)
    },
    QuestDef {
        prereq: &[Q::GlassMirrors], story: true, gold: 560, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "Die Skorpionsgrube also, im Südwesten. In der Nacht, als der Funke fiel, stand über ihr eine Flamme, höher als unser Torturm. Wir haben gehofft, dass er dort unten erlischt. Er ist nicht erloschen.\n\nIch schicke keinen Treiber dorthin, solange ich nicht weiß, was ihn erwartet. Erschlagt sieben Scherbenskorpione am Rand, dann steigt in die Tiefe der Grube und seht Euch an, was aus dem Funken geworden ist. Nur ansehen. Sterben könnt Ihr später.",
        summary: "Tötet 7 Scherbenskorpione an der Skorpionsgrube im Südwesten und erkundet die Tiefe der Grube.",
        progress: "Wenn Euch der Sand durch die Sohlen brennt, seid Ihr richtig.",
        complete: "Ein Kessel aus schwarzem Glas, und mittendrin ein Leib, der sich hebt und senkt. Sie liegt auf dem Funken wie eine Glucke. Und an der Kraterwand Körbe und Hacken mit einer schwarzen Hand darauf? Dann wartet der Rußkult nur, bis sie ihn ausgebrütet hat. Wir müssen schneller sein als beide.",
        objs: &[
            Obj::Kill { enemies: &[GlassScorpion], count: 7, label: "Scherbenskorpione erschlagen" },
            Obj::Explore { x: 150.0, z: 960.0, radius: 12.0, label: "Tiefe der Grube erkundet" },
        ],
        area: area(150.0, 945.0, 30.0),
        ..q(Q::ScorpionPit, "Wo der Funke fiel", 36, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GlassMirrors], gold: 570, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Ring]), excludes: &[Q::WormHunt],
        text: "Kasim schleift schon die Harpunen. Für ihn ist alles Beute, was sich bewegt. Aber die Sandwürmer haben hier gegraben, lange bevor jemand Sengmark einen Namen gab, und nie eine Karawane angerührt. Erst seit der Sand verglast, sind sie von Sinnen: Das Glas klirrt bei jedem Schritt, und für ein Tier, das mit dem Bauch hört, ist das ein Hammer auf dem Schädel.\n\nIch habe drei Klanggläser geblasen, dickwandig, mit tiefem Ton. Stellt sie rund um die Wurmsenke auf. Der Ton überdeckt das Klirren und lockt die Würmer in weichen Sand, weg von der Karawanenstraße.",
        summary: "Stellt 3 Klanggläser auf den Sockeln rund um die Wurmsenke auf.",
        progress: "Tretet leise auf. Ihr seid dort draußen der lauteste Stein im Schuh.",
        complete: "Ich spüre es bis hierher in den Fußsohlen: Sie ziehen ab, nach Süden, in den weichen Sand. Kein Tropfen Blut, und die Straße ist frei. Kasim wird sagen, ich hätte ihm das Geschäft verdorben. Da hat er sogar recht.",
        objs: &[
            Obj::Use { x: 310.0, z: 995.0, verb: "Klangglas aufstellen", label: "Erstes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: 375.0, z: 955.0, verb: "Klangglas aufstellen", label: "Zweites Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: 335.0, z: 925.0, verb: "Klangglas aufstellen", label: "Drittes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
        ],
        area: area(340.0, 960.0, 40.0),
        ..q(Q::LureWorms, "Ein tieferer Ton", 36, Desert, Npc::Imrik, Npc::Imrik)
    },
    QuestDef {
        prereq: &[Q::Shardclaw], gold: 570, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Shoulders]), excludes: &[Q::LureWorms],
        text: "Imrik will den Sandwürmern etwas vorklimpern. Schön. Währenddessen fehlt seit dem Neumond der dritte Wagenzug, und von den Fuhrleuten hat man nur die Stiefel gefunden. Ein Tier, das einmal Ochsen gefressen hat, geht nicht zurück zu Käfern.\n\nGeht in die Wurmsenke und erlegt fünf Sandwürmer. Und bringt mir drei Wurmzähne mit: Die ritzen sogar das neue Wüstenglas, und ich brauche Werkzeug, das daran nicht stumpf wird.",
        summary: "Tötet 5 Sandwürmer in der Wurmsenke und nehmt ihnen 3 Wurmzähne für Kasim ab.",
        progress: "Bleibt in Bewegung. Wer stehen bleibt, steht bald im Maul.",
        complete: "Drei Zähne, sauber aus dem Kiefer. Damit schneide ich Wüstenglas wie Käse. Imrik schaut mich an, als hätte ich seine Katze erschlagen. Das gibt sich, sobald er das erste Werkzeug von mir braucht.",
        objs: &[
            Obj::Kill { enemies: &[SandWorm], count: 5, label: "Sandwürmer erlegt" },
            Obj::Collect { key: "q_wormtooth", name: "Wurmzahn", glyph: Glyph::Bone, count: 3, from: &[SandWorm], chance: 0.6 },
        ],
        area: area(340.0, 965.0, 28.0),
        ..q(Q::WormHunt, "Harpunen statt Glockenspiel", 36, Desert, Npc::Kasim, Npc::Kasim)
    },
    QuestDef {
        prereq: &[Q::ScorpionPit], story: true, gold: 600, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Hands, Slot::Feet]),
        text: "Imrik hat die halbe Nacht über den Giftblasen gesessen. Die Scherbenkönigin säuft die Wasseradern leer und gibt ihr Glas zurück; daher das Glitzern in unseren Bechern. Aus dem Gift hat er ein Gegenglas geschmolzen, einen Klumpen, der ihr das Wasser vergällt.\n\nAlle Adern laufen südlich der Stadt zusammen, unter dem alten Brunnen in den Ruinen von Alt-Sengmark. Die Toten dort liegen schlecht, seit die Glut absackte. Versenkt das Gegenglas im Brunnen und bleibt, bis es am Grund ist. Die Dörrghule kommen, sobald sie Eure Wärme spüren.",
        summary: "Versenkt das Gegenglas im alten Brunnen von Alt-Sengmark im Süden und wehrt 3 Wellen Dörrghule ab.",
        progress: "Der Klumpen braucht seine Zeit bis zum Grund. Die Ghule lassen Euch keine.",
        complete: "Imrik hat am Stadtbrunnen gekostet und das Gesicht verzogen: sein Gift, nicht mehr ihr Glas. Jetzt sitzt sie da unten auf ihrem Funken und hat nichts zu trinken. Ein durstiges Tier bleibt nicht in seinem Loch.",
        objs: &[
            Obj::Use { x: 260.0, z: 940.0, verb: "Gegenglas versenken", label: "Gegenglas versenkt", look: SpotLook::AncientWell },
            Obj::Defend { x: 260.0, z: 940.0, radius: 14.0, foes: &[DesertGhoul], waves: 3, label: "Alter Brunnen gehalten", guard: Guarded::SandmarkRuins },
        ],
        area: area(260.0, 940.0, 20.0),
        ..q(Q::GhoulWell, "Die Adern unter Alt-Sengmark", 37, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GhoulWell], story: true, gold: 1500, xp_mult: 1.3, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Chest, Slot::MainHand, Slot::Trinket]),
        text: "Die Späher sind im Laufschritt zurückgekommen. Über der Skorpionsgrube steht wieder eine Flamme, und der Krater wirft Blasen. Sie gräbt sich nach oben. Erreicht sie Sengmark, bleibt davon kein Zelt stehen.\n\nGeht hinunter in ihren Krater, ehe sie heraus ist. Ihr Stachel trägt das Gift, das wir getrunken haben. Verschwindet sie im Boden, dann schaut auf den Sand unter Euren Füßen. Und lasst den Funken nicht liegen, Glutgeweckter – die Rußigen halten ihre Körbe schon bereit.",
        summary: "Tötet die Scherbenkönigin in ihrem Krater in der Skorpionsgrube.",
        progress: "Die Becher auf meinem Tisch klirren. Sie gräbt.",
        complete: "Der Krater ist dunkel, und Imrik hat Brunnenwasser getrunken, ohne zu fluchen. Der Funke sitzt jetzt in Euch, ich sehe es an Euren Händen. Besser dort als in einem Korb der Rußigen. Aber gebt acht: Mehr Glut, als ein Leib tragen sollte, hat schon Bessere verrußt.",
        objs: &[Obj::Kill { enemies: &[GlassQueen], count: 1, label: "Scherbenkönigin erschlagen" }],
        area: area(140.0, 1000.0, 18.0),
        ..q(Q::GlassQueen, "Durst", 37, Desert, Npc::Zahra, Npc::Zahra)
    },
    QuestDef {
        prereq: &[Q::GlassQueen], story: true, gold: 320, xp_mult: 0.2,
        text: "Meine Treiber haben die Körbe aus dem Krater durchgesehen. Leer, aber innen verglast: Darin wurde schon Glut getragen. Und auf jedem dieselbe Marke neben der schwarzen Hand, ein eingebrannter Flügel. Der Rußkult sammelt die Funken ein, die über das Land geflogen sind, und er bringt sie alle an einen Ort.\n\nIch kenne nur einen, zu dem ein Flügel passt: den Lindwurmgrat, gleich östlich der Funkensteppe. In Wurmhort wacht Drachenjägerin Vaska seit zwanzig Jahren über den Kamm. Rasuls Wagen nehmen Euch bis Funkenwacht mit, von dort ist es ein kurzer Ritt nach Osten. Sengmark hat wieder Wasser. Das vergessen wir Euch nicht.",
        summary: "Reist zum Lindwurmgrat östlich der Funkensteppe und sucht Drachenjägerin Vaska in Wurmhort auf.",
        progress: "",
        complete: "Aus Sengmark, mit einem Funken im Leib? Dann seid Ihr der Erste, der Glut hier heraufträgt und kein Korbträger des Kults ist. Ihre Körbe gehen alle zum Gipfel, zu Brandschwinge. Sie hat geschlafen, seit die Glut jung war. Jetzt füttern sie sie wach.",
        objs: &[Obj::Talk { npc: Npc::Vaska, label: "Mit Drachenjägerin Vaska gesprochen" }],
        area: area(250.0, -800.0, 12.0),
        ..q(Q::ToDrachenhort, "Körbe nach Norden", 37, Desert, Npc::Zahra, Npc::Vaska)
    },
    // ==================================================================== Drachenkamm (37–40)
    QuestDef {
        prereq: &[Q::ToDrachenhort], story: true, gold: 540, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Seit die Rußigen sie füttern, fliegt Brandschwinge wieder. Nur nachts, nur kurz. Aber wo sie landet, steht am Morgen kein Hof mehr. Dafür haben wir die Wachfeuer auf dem Kamm südwestlich der Feste: Brennen sie, sieht man ihren Umriss davor, und die Dörfer haben Zeit für die Keller.\n\nVorgestern haben ihre Leute alle vier gelöscht. Zündet sie wieder an. Ich habe niemanden mehr, den ich dort hinaufschicken kann.",
        summary: "Entfacht die 4 erloschenen Wachfeuer auf dem Kamm südwestlich von Wurmhort neu.",
        progress: "Solange der Kamm dunkel ist, schläft in Wurmhort keiner im Bett.",
        complete: "Alle vier, ich habe sie von der Mauer aus gezählt. Die Dörfer wissen jetzt wieder, wann sie rennen müssen. Wenig genug, aber mehr als gestern.",
        objs: &[Obj::Gather { node: NodeKind::SignalFire, count: 4, label: "Wachfeuer entzündet" }],
        area: area(170.0, -740.0, 35.0),
        ..q(Q::RidgeBeacons, "Vier Feuer gegen die Nacht", 37, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 340, xp_mult: 0.25,
        text: "Kennt Ihr Ruriks Hund? Grau, ein Ohr, bissig. Er stand heute früh vor meinem Stall, allein, und am Halsband hing ein Fetzen Leder, mit Kohle beschrieben: ‚Grattrolle am Hang. Pech. Seile. Gleich.‘ Wachtmeister Rurik bittet sonst nie um etwas.\n\nEr hält die Trollbrücke im Westen, mit vier Mann. Meine Gespanne brauchen dafür den halben Tag, so viel Zeit hat er nicht. Das Bündel ist verschnürt. Nehmt es und eilt, so schnell Ihr könnt.",
        summary: "Bringt Pech und Seile rechtzeitig zu Wachtmeister Rurik an der Trollbrücke im Westen.",
        progress: "",
        complete: "Elin schickt mir einen Glutgeweckten als Packesel. Soll mir recht sein. Das Pech dorthin, die Seile zu den Pfeilern. Und bleibt gleich hier – was da den Hang herunterpoltert, ist kein Steinschlag.",
        objs: &[Obj::Courier { x: 75.0, z: -870.0, radius: 10.0, secs: 65.0, label: "Rechtzeitig an der Trollbrücke", to: Waiting::BridgeWatch }],
        area: area(75.0, -870.0, 12.0),
        ..q(Q::RideToBridge, "Der Hund kam allein", 37, Dragon, Npc::Elin, Npc::Rurik)
    },
    QuestDef {
        prereq: &[Q::RideToBridge], gold: 560, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Legs]),
        text: "Zwanzig Jahre stehe ich an dieser Brücke, und nie hat ein Grattroll sie auch nur angesehen. Die hocken oben in ihren Löchern und fressen Schlacke. Jetzt kommen sie jede Nacht herunter und rütteln an den Pfeilern, immer an denselben zwei. Ein Troll hat keinen Plan. Also hat ihn ein anderer: Fällt die Brücke, kommt von Westen keine Hilfe mehr nach Wurmhort.\n\nStützt die beiden Pfeiler ab, den westlichen und den östlichen. Und erschlagt sechs Grattrolle, damit der Rest sich an die Schlacke erinnert.",
        summary: "Stützt die 2 angeschlagenen Pfeiler der Trollbrücke ab und tötet 6 Grattrolle.",
        progress: "Ein Troll holt lange aus. Nutzt die Zeit.",
        complete: "Die Pfeiler halten, ich bin selbst darauf herumgesprungen. Einer der Trolle hatte einen Beutel am Gürtel, voll Glutbrocken. Lohn, schätze ich. Jemand bezahlt sie in Wärme. Sagt das Vaska.",
        objs: &[
            Obj::Use { x: 110.0, z: -890.0, verb: "Pfeiler abstützen", label: "Westpfeiler abgestützt", look: SpotLook::BridgePillar },
            Obj::Use { x: 130.0, z: -910.0, verb: "Pfeiler abstützen", label: "Ostpfeiler abgestützt", look: SpotLook::BridgePillar },
            Obj::Kill { enemies: &[AshTroll], count: 6, label: "Grattrolle erschlagen" },
        ],
        area: area(120.0, -900.0, 30.0),
        ..q(Q::AshTrolls, "Was Trolle nicht von selbst tun", 38, Dragon, Npc::Rurik, Npc::Rurik)
    },
    QuestDef {
        prereq: &[Q::RidgeBeacons], story: true, gold: 640, xp_mult: 0.55, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Shoulders]),
        text: "Anderswo gräbt der Rußkult heimlich. Hier schlägt er sein Lager östlich der Feste auf, keine Meile vor meiner Mauer. Rußadepten nennen wir sie, weil sie Brandschwinge anbeten wie andere den Herd. Jeder Funke, den sie im Land auflesen, geht durch dieses Lager hinauf zum Gipfel.\n\nGeht hinein und erschlagt sechs von ihnen. Manche tragen Schriftrollen am Gürtel; drei Kultbefehle will ich auf meinem Tisch sehen.",
        summary: "Tötet 6 Rußadepten im Lager östlich von Wurmhort und erbeutet 3 Kultbefehle.",
        progress: "Sie schleudern Flammen aus der bloßen Hand. Steht nie lange still.",
        complete: "Hört zu, das steht in allen dreien: ‚Der Glutgeweckte trägt den Funken aus der Wüste. Haltet ihn nicht auf. Er bringt ihn selbst zum Gipfel.‘ Sie sparen sich den Korb, versteht Ihr? Der Träger seid Ihr.",
        objs: &[
            Obj::Kill { enemies: &[DragonCultist], count: 6, label: "Rußadepten erschlagen" },
            Obj::Collect { key: "q_cultorder", name: "Kultbefehl", glyph: Glyph::Scroll, count: 3, from: &[DragonCultist], chance: 0.5 },
        ],
        area: area(430.0, -790.0, 30.0),
        ..q(Q::CultCamp, "Eine Meile vor der Mauer", 38, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 480, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Auf dem Lindwurmgrat verbrennt sich jeder früher oder später: am Fels, am Wind, an dem, was fliegt. Dagegen hat schon meine Mutter Frostbier gebraut. Die halbe Besatzung hat Blasen an den Händen, seit die Brut ausschwärmt, und mein Keller ist leer.\n\nIch brauche Frostlotus. Er wächst am Hang östlich der Feste, wo das Schmelzwasser herabläuft; der letzte Fleck am Kamm, der noch nicht warm geworden ist. Fünf Blüten reichen für einen Sud.",
        summary: "Pflückt 5 Blüten Frostlotus am Hang östlich von Wurmhort, wo das Schmelzwasser herabläuft.",
        progress: "Tragt sie im Schatten. Eure Hände sind wärmer als die anderer Leute.",
        complete: "Fünf Stück, und noch Reif an den Blättern. Bis morgen ist der Sud so weit: der halbe Krug in den Mann, die andere Hälfte auf die Blasen. Setzt Euch, Ihr seht aus, als könntet Ihr beides brauchen.",
        objs: &[Obj::Gather { node: NodeKind::Frostlotus, count: 5, label: "Frostlotus gepflückt" }],
        area: area(380.0, -840.0, 30.0),
        ..q(Q::FrostAle, "Kalt im Krug", 38, Dragon, Npc::Bolgar, Npc::Bolgar)
    },
    QuestDef {
        prereq: &[Q::ToDrachenhort], gold: 560, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::OffHand]),
        text: "Am Aschenschlot im Osten kommt die Glut dem Kamm so nah wie sonst nirgends. Seit die Funken geflogen sind, steht dort die Schlacke auf und läuft herum. Essengolems.\n\nIn jedem steckt ein Glutkern, ein Brocken, der von selbst heiß bleibt. Meine Esse frisst seit Wochen Holz, das wir nicht mehr haben. Erschlagt fünf Essengolems und bringt mir vier Glutkerne.",
        summary: "Tötet 5 Essengolems am Aschenschlot im Osten und bringt Darvo 4 Glutkerne.",
        progress: "Nehmt die Zange mit. Ach so. Ihr braucht ja keine.",
        complete: "Vier Kerne, und keiner ist erloschen. Hört Ihr die Esse? So hat sie seit dem Winter nicht gezogen. Seht Euch an, was auf dem Amboss liegt, und nehmt, was Euch passt.",
        objs: &[
            Obj::Kill { enemies: &[FireGolem], count: 5, label: "Essengolems erschlagen" },
            Obj::Collect { key: "q_golemcore", name: "Glutkern", glyph: Glyph::Flame, count: 4, from: &[FireGolem], chance: 0.55 },
        ],
        area: area(420.0, -900.0, 32.0),
        ..q(Q::GolemCores, "Was im Schlot aufsteht", 38, Dragon, Npc::Darvo, Npc::Darvo)
    },
    QuestDef {
        prereq: &[Q::RidgeBeacons], story: true, gold: 600, xp_mult: 0.5, reward: Reward::Choice(&[Slot::Head, Slot::OffHand, Slot::Neck]),
        text: "Dreißig Jahre lese ich alles, was über Brandschwinge geschrieben steht, und es ist wenig: Sie lag schon unter dem Gipfel, als die Weltenglut jung war, und sie schlief, weil nichts sie nährte. Nun bringt ihr der Kult Funken, und ich muss wissen, was sie damit anfängt.\n\nIhre Brut aber trägt in sich, was die Alte abgibt. Die großen Gelege hütet ihre Schwester Sengrid tief in den Brutkammern, das ist kein Ort für einen allein. Doch am Brutfelsen im Nordwesten, oberhalb der Trollbrücke, sonnt sich Lindwurmbrut im Freien. Bringt mir von dort fünf Brutschuppen.",
        summary: "Erbeutet 5 Brutschuppen von Lindwurmbrut am Brutfelsen im Nordwesten, oberhalb der Trollbrücke.",
        progress: "Auch die Kleinsten speien schon. Haltet Euch von dem Ende fern, an dem das Maul sitzt.",
        complete: "Seht, wie sie im Dunkeln nachglimmen. Das ist keine Drachenhitze, das ist Weltenglut, bis in die Brut hinein. Sie verwahrt die Funken nicht, sie verzehrt sie, und jeder macht sie wacher. Ist sie satt, brennt über dem Kamm ein Feuer, das nichts wärmt und alles holt.",
        objs: &[Obj::Collect { key: "q_broodscale", name: "Brutschuppe", glyph: Glyph::Shield, count: 5, from: &[DragonWhelp], chance: 0.6 }],
        area: area(70.0, -990.0, 25.0),
        ..q(Q::DragonScales, "Was sie mit der Glut anfängt", 38, Dragon, Npc::Sirion, Npc::Sirion)
    },
    QuestDef {
        prereq: &[Q::DragonScales], gold: 680, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Neck, Slot::Ring]), excludes: &[Q::BurnTheBrood],
        text: "Vaska lässt die Gelege am Brutfelsen zerschlagen, und ich widerspreche ihr nicht; ich habe die verbrannten Höfe auch gesehen. Aber zwischen den Gelegen liegt ein einzelnes Ei, das kalt geblieben ist. Kein Funke hat es berührt. Was daraus schlüpft, wäre ein Drache, wie es sie vor dem Kult gab: einer, der schläft und den Berg hütet.\n\nBergt dieses Ei für mich. Sobald Ihr es anhebt, kommt die Lindwurmbrut; haltet sie fern, bis es im Glutmoos liegt und sicher ist. Ich verlange viel, und ich kann nicht versprechen, dass ich recht behalte.",
        summary: "Bergt das kalte Drachenei am Brutfelsen und wehrt dort 2 Wellen Lindwurmbrut ab.",
        progress: "Grau wie Asche, ohne Schimmer. Ihr erkennt es daran, dass es als einziges nicht dampft.",
        complete: "Gebt her, vorsichtig. Lauwarm, nicht mehr – das ist Eure Hand, nicht ihr Feuer. Vaska wird toben, und vielleicht zu Recht. Aber ein Kamm ganz ohne Drachen ist auch nur ein Haufen Stein.",
        objs: &[
            Obj::Use { x: 62.0, z: -1000.0, verb: "Ei bergen", label: "Kaltes Drachenei geborgen", look: SpotLook::ColdEgg },
            Obj::Defend { x: 62.0, z: -1000.0, radius: 12.0, foes: &[DragonWhelp], waves: 2, label: "Die Brut ferngehalten", guard: Guarded::BroodRock },
        ],
        area: area(65.0, -995.0, 20.0),
        ..q(Q::LastEgg, "Das graue unter den roten", 39, Dragon, Npc::Sirion, Npc::Sirion)
    },
    QuestDef {
        prereq: &[Q::DragonScales], gold: 680, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Hands]), excludes: &[Q::LastEgg],
        text: "Sirion hat Euch von seinem kalten Ei erzählt, ich sehe es Euch an. Er hat sein Leben hinter einer Mauer gelesen. Ich habe ein Dorf am Westhang ausgegraben, nachdem ein einziger Wurf Jungtiere darüber hergefallen war. Vierzig Leute.\n\nAm Brutfelsen liegen drei Gelege. Zerschlagt sie, alle drei, und erschlagt fünf von der Lindwurmbrut, die darüber wacht. Was nicht schlüpft, brennt keinem das Dach ab.",
        summary: "Zerschlagt die 3 Gelege am Brutfelsen und tötet 5 der Lindwurmbrut, die sie bewacht.",
        progress: "Denkt beim Zuschlagen an Dächer, nicht an Schalen.",
        complete: "Drei Gelege weniger. Sirion grüßt mich seit heute nicht mehr, und ich nehme es ihm nicht übel. Einer muss der sein, der es tut, damit der andere es bedauern kann.",
        objs: &[
            Obj::Use { x: 52.0, z: -985.0, verb: "Gelege zerschlagen", label: "Erstes Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Use { x: 80.0, z: -1002.0, verb: "Gelege zerschlagen", label: "Zweites Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Use { x: 85.0, z: -980.0, verb: "Gelege zerschlagen", label: "Drittes Gelege zerschlagen", look: SpotLook::DragonClutch },
            Obj::Kill { enemies: &[DragonWhelp], count: 5, label: "Lindwurmbruten erschlagen" },
        ],
        area: area(70.0, -990.0, 25.0),
        ..q(Q::BurnTheBrood, "Ein Dach je Ei", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::DragonScales], story: true, gold: 700, xp_mult: 0.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Sirion war hier, mit Euren Schuppen. Weltenglut im Panzer, sagt er. Dann könnt Ihr Stahl an ihr zerschlagen, bis Euch der Arm abfällt. Mein Großvater wusste noch, was die alten Jäger wussten: Durch Glut schneidet nur, was in Glut gehärtet ist. Und meine Esse ist dafür ein Kerzenstummel.\n\nIm Felsen nördlich der Feste stehen Mondsilberadern. Brecht mir vier Brocken heraus, dann schmiede ich die Klinge. Härten müsst Ihr sie selbst, im Aschenschlot, wo der Kamm offen glüht. Ein gewöhnlicher Mann lässt dabei die Hand im Schlot.",
        summary: "Baut 4 Brocken Mondsilber im Felsen nördlich von Wurmhort ab und härtet die Klinge im Aschenschlot.",
        progress: "Mondsilber ist das Helle im Fels. Das Graue ist nur Fels.",
        complete: "Zeigt her. Die Schneide hat die Farbe angenommen, seht Ihr, wie Abendglut. So ist seit drei Generationen keine Klinge mehr gehärtet worden. Tragt sie, oder nehmt etwas, das Euch besser liegt; die Härtung gebe ich Euch so oder so mit.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonsilverVein, count: 4, label: "Mondsilber abgebaut" },
            Obj::Use { x: 430.0, z: -905.0, verb: "Klinge härten", label: "Klinge im Aschenschlot gehärtet", look: SpotLook::AshVent },
        ],
        area: area(345.0, -910.0, 60.0),
        ..q(Q::SlayerBlade, "In ihrem eigenen Feuer", 39, Dragon, Npc::Darvo, Npc::Darvo)
    },
    QuestDef {
        prereq: &[Q::CultCamp], story: true, gold: 720, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Legs, Slot::Feet]),
        text: "Unter jedem der Befehle steht derselbe Name: Vorgast, Stimme der Schwinge. Früher war er Steiger in einer Grube, die kalt wurde; heute führt er die Rußadepten im Feld. Oben in der Brandfeste am Hang predigt Erzpriester Orvash, aber der kommt nicht vor die Tür. Vorgast schon. Jede Nacht steht er am Opferstein bei ihrem zweiten Lager, westlich des Horts, und ruft Brandschwinge, damit sie weiß, dass neues Futter kommt.\n\nSorgt dafür, dass er nicht mehr ruft. Ohne ihn erfährt sie nicht, wann Ihr den Berg betretet.",
        summary: "Tötet Vorgast, Stimme der Schwinge, am Opferstein westlich von Brandschwinges Hort.",
        progress: "Wo er hinzeigt, schlägt Feuer ein. Achtet auf seine Hand, nicht auf sein Gerede.",
        complete: "Vorgast ruft nicht mehr. Gut. Aber schaut zum Gipfel: Der Rauch steht dort dicker als je zuvor. Sie hat gemerkt, dass ihre Stimme fehlt. Ein Tier, dem man den Napf wegnimmt, steht auf und sucht selbst.",
        objs: &[Obj::Hunt { en: DragonCultist, name: "Vorgast, Stimme der Schwinge", x: 165.0, z: -985.0, label: "Vorgast zum Schweigen gebracht" }],
        area: area(170.0, -975.0, 22.0),
        ..q(Q::VoiceOfTheWing, "Der sie beim Namen ruft", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::VoiceOfTheWing, Q::SlayerBlade], story: true, gold: 760, xp_mult: 0.8, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::Hands]),
        text: "Die Wachfeuer flackern, alle vier, und vor ihnen ziehen Umrisse vorbei. Von Norden kommen sie, vom Hort herab: Lindwurmbrut in der Luft, Rußadepten zu Fuß. Brandschwinge wirft uns entgegen, was ihr gehört, bevor sie selbst die Schwingen hebt.\n\nIch brauche Euch am Vorposten am Nordhang. Meine Späher zählen vier Wellen. Bricht der Vorposten, stehen sie an der Mauer, und die ist für Trolle gebaut, nicht für Flügel. Haltet ihn.",
        summary: "Verteidigt den Vorposten am Nordhang von Wurmhort gegen 4 Wellen Lindwurmbrut und Rußadepten.",
        progress: "Das Rauschen über Euch ist die Brut. Wäre es die Alte, würdet Ihr nichts mehr hören.",
        complete: "Vier Wellen, und der Vorposten steht noch. Am Hang liegt, was sie hatte. Jetzt sitzt sie allein auf ihrem Gipfel, halb wach und ganz hungrig, und das Einzige, was sie noch satt macht, steht vor mir.",
        objs: &[Obj::Defend { x: 320.0, z: -885.0, radius: 16.0, foes: &[DragonWhelp, DragonCultist], waves: 4, label: "Vorposten gehalten", guard: Guarded::Outpost }],
        area: area(320.0, -885.0, 22.0),
        ..q(Q::NightOfWings, "Alles, was sie hat", 39, Dragon, Npc::Vaska, Npc::Vaska)
    },
    QuestDef {
        prereq: &[Q::NightOfWings], story: true, gold: 3000, xp_mult: 1.8, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Mein Vater ist zu ihr hinaufgestiegen, als sie noch schlief, mit zwölf Jägern und einer Speerschleuder. Zurück kam die Speerschleuder, den Hang heruntergerollt. Damals hat sie sich nur im Schlaf gewälzt. Heute ist sie wach, voll von den Funken, die der Kult aus drei Ländern zusammengetragen hat, und ihr fehlen nur noch die, die Ihr tragt.\n\nIhr Hort liegt auf dem Gipfel nördlich der Feste. Sie speit, sie ruft ihre Brut, und wo ihre Schwingen schlagen, fängt der Fels Feuer. Nehmt Darvos Klinge mit. Ich gebe niemandem Befehle, der dort hinaufgeht. Ich bitte Euch nur: Kommt wieder herunter.",
        summary: "Tötet Brandschwinge, Herrin des Kamms, in ihrem Hort auf dem Gipfel nördlich von Wurmhort.",
        progress: "Der Gipfel glüht bis in die Nacht. Sie weiß, dass Ihr kommt.",
        complete: "Sie liegt. Zwanzig Jahre habe ich auf diesen Satz gewartet. Aber habt Ihr gesehen, was aus ihr aufstieg, als sie fiel? Alle Funken auf einmal, eine Säule bis in die Wolken – und im Osten ist der Himmel aufgegangen wie eine Naht. Der Kult wollte nie, dass sie die Glut behält. Sie war nur der Ofen. Was dort oben jetzt offen steht, das haben sie gewollt.",
        objs: &[Obj::Kill { enemies: &[Glutschwinge], count: 1, label: "Brandschwinge erschlagen" }],
        area: area(320.0, -980.0, 20.0),
        ..q(Q::Glutschwinge, "Die seit der ersten Glut schläft", 40, Dragon, Npc::Vaska, Npc::Vaska)
    },
    // ==================================================================== Die Splitterlande: der Weg dorthin
    QuestDef {
        prereq: &[Q::Glutschwinge], story: true, gold: 400, xp_mult: 0.3, min_level: 40,
        text: "Der Kamm ist still, zum ersten Mal, seit ich denken kann. Und trotzdem steht halb Wurmhort nachts auf der Mauer und starrt nach Osten. Der Riss über dem Meer schließt sich nicht. Er glimmt wie der Spalt einer Ofentür, und die Asche, die aus ihm fällt, ist warm.\n\nGestern kam ein Bote aus Wolkenhorst, halb tot. Zwei hatte Windmeisterin Solveig losgeschickt. Ihr Land jenseits der östlichen Landbrücke hängt abgebrochen über dem Wasser, seit die Glut absackte, und jetzt, sagt er, zieht etwas daran.\n\nFolgt der Straße nach Osten über die Landbrücke und sprecht mit ihr. Hier ist getan, was zu tun war. Dort fängt es wohl erst an.",
        summary: "Folgt der Straße nach Osten über die Landbrücke und meldet Euch bei Windmeisterin Solveig in Wolkenhorst.",
        progress: "",
        complete: "Vom Lindwurmgrat? Dann wart Ihr dabei, als der Himmel aufging. Wir stehen genau darunter. Die Splitterlande hängen über dem Meer, seit die Glut absackte, und drei Generationen lang haben sie gehalten. Seit dem Riss bröckelt jeden Tag ein Stück ab. Willkommen in Wolkenhorst, Glutgeweckter. Bindet fest, was Euch lieb ist.",
        objs: &[Obj::Talk { npc: Npc::Solveig, label: "Mit Windmeisterin Solveig gesprochen" }],
        area: area(778.0, -716.0, 12.0),
        ..q(Q::RiftInTheSky, "Die Naht über dem Meer", 40, Dragon, Npc::Vaska, Npc::Solveig)
    },
    // ==================================================================== Himmelsbruch (40–42)
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, story: true, gold: 700, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Seit der Himmel über uns gerissen ist, fällt Asche auf Wolkenhorst, und mit der Asche kommen die Gewitterkrähen. Erst schnappten sie nur nach den Flocken. Jetzt fressen sie das Saatgut von den Terrassen, den Dörrfisch von den Leinen und gestern einem Kind die Mütze vom Kopf, samt einem Büschel Haar.\n\nDie Schwärme hocken westlich des Tores, vor der Landbrücke. Schießt, schlagt oder werft acht von ihnen herunter. Danach reden wir darüber, weshalb Ihr wirklich hier seid.",
        summary: "Erlegt 8 Gewitterkrähen westlich von Wolkenhorst, vor der Landbrücke.",
        progress: "Solange sie über dem Tor kreisen, traut sich hier keiner mit einem Brotkorb vor die Tür.",
        complete: "Acht weniger, und auf den Terrassen hängt zum ersten Mal seit Tagen wieder Wäsche. Ihr seid über die Landbrücke gekommen, also wisst Ihr, an welch dünnem Faden wir hängen. Wolkendeuter Ansgar will Euch sprechen – er glaubt, die Vögel fressen die Asche nicht aus Hunger.",
        objs: &[Obj::Kill { enemies: &[StormCrow], count: 8, label: "Gewitterkrähen erlegt" }],
        area: area(640.0, -760.0, 30.0),
        ..q(Q::CrowsOverWindhorst, "Aschefresser", 40, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, story: true, gold: 700, xp_mult: 0.3, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Ich kann nicht in den Riss hinaufsteigen. Aber ich kann lesen, was herunterfällt. Eine Gewitterkrähe, die durch die Aschefahne dort oben fliegt, verliert Federn, und der Wind legt sie auf den Terrassen südöstlich der Stadt ab. An jedem Kiel klebt, was in der Luft war.\n\nSammelt mir sechs Sturmfedern. Über den Terrassen ziehen Böenrochen ihre Kreise und stoßen auf alles herab, was sich bückt. Bückt Euch also zügig.",
        summary: "Lest 6 Sturmfedern von den Terrassen südöstlich von Wolkenhorst auf.",
        progress: "Hebt nur auf, was am Boden liegt. Einer lebenden Krähe rupft man nichts ungestraft aus.",
        complete: "Reibt den Kiel zwischen den Fingern. Schwarz, und er wird warm dabei, nicht wahr? Das ist kein Herdruß. Das ist Weltenglut, die durch den Riss nach außen entweicht. Und sie verweht nicht, wie der Wind will: Sie zieht in eine einzige Richtung, als hole jemand ein Netz ein.",
        objs: &[Obj::Gather { node: NodeKind::StormFeather, count: 6, label: "Sturmfedern gesammelt" }],
        area: area(900.0, -660.0, 35.0),
        ..q(Q::StormFeathers, "Ruß im Kiel", 40, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 750, xp_mult: 0.35, reward: Reward::Choice(&[Slot::MainHand, Slot::Shoulders, Slot::Chest]),
        text: "Meine Gesellen husten schwarz. Die Asche aus dem Riss kriecht in die Esse, in den Balg und in die Lunge, und ein Schmied ohne Luft schlägt daneben. Nur Donnerlöwenmähne fängt den Staub ab: Ich flechte Siebe für den Balg daraus und Tücher für den Mund.\n\nDie Donnerlöwen jagen nordöstlich der Stadt, am Rand des Risses. Sechs müsst Ihr erlegen, damit fünf brauchbare Mähnen zusammenkommen. Schneidet sie im Ganzen ab, nicht in Fetzen.",
        summary: "Erlegt 6 Donnerlöwen am Riss nordöstlich von Wolkenhorst und bringt Ragnar 5 Donnerlöwenmähnen.",
        progress: "Der Balg pfeift schon wieder. Wo bleiben die Mähnen?",
        complete: "Dicht, lang und kaum Asche drin. Bis morgen früh hat jeder Geselle ein Tuch vor dem Mund, und die Esse zieht wieder sauber. Seht Euch am Ständer um und nehmt, was Euch taugt.",
        objs: &[
            Obj::Kill { enemies: &[CloudLion], count: 6, label: "Donnerlöwen erlegt" },
            Obj::Collect { key: "q_lionmane", name: "Donnerlöwenmähne", glyph: Glyph::Paw, count: 5, from: &[CloudLion], chance: 0.6 },
        ],
        area: area(880.0, -790.0, 30.0),
        ..q(Q::LionManes, "Haar gegen die Asche", 40, Sky, Npc::Ragnar, Npc::Ragnar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 600, xp_mult: 0.25, reward: Reward::Potions(8),
        text: "Lampenöl? Seit die Wagen ausbleiben, ist das letzte Fass leer. Und im Aschefall sieht man hier keine drei Stufen weit. Neben der Stufe ist es in Wolkenhorst sehr lange sehr tief.\n\nSternblüten leuchten noch drei Nächte nach dem Pflücken. Ich hänge sie in die Fenster und an die Treppen. Sie wachsen auf der Federsteppe nordwestlich der Stadt – bringt mir sechs. Im hohen Gras liegen Donnerlöwen, also tretet auf nichts Weiches.",
        summary: "Pflückt 6 Sternblüten auf der Federsteppe nordwestlich von Wolkenhorst.",
        progress: "Nehmt die offenen Blüten. Die geschlossenen leuchten nicht, die schmollen nur.",
        complete: "Na also, die scheinen ja bis in die Küche! Heute Nacht findet jeder Gast sein Bett und keiner den Abgrund. Die hier sind für Euch – wer für mich über die Steppe läuft, geht nicht mit leeren Taschen.",
        objs: &[Obj::Gather { node: NodeKind::Starbloom, count: 6, label: "Sternblüten gesammelt" }],
        area: area(700.0, -880.0, 35.0),
        ..q(Q::StarbloomTea, "Licht für die Treppen", 40, Sky, Npc::Fenja, Npc::Fenja)
    },
    QuestDef {
        prereq: &[Q::CrowsOverWindhorst, Q::StormFeathers], min_level: 40, story: true, gold: 850, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Ansgar hat mir die Federn gezeigt. Ich kann ihm sagen, wer das Netz einholt, von dem er spricht – oder wenigstens, wer ihm dabei hilft.\n\nAls die Glut absackte und dieses Land vom Festland abbrach, haben die Windrufer versprochen, der Wind werde uns tragen. Drei Generationen lang sangen sie die Stürme an Wolkenhorst vorbei. Jetzt stehen sie südlich der Stadt an den Hängen unter den Klippen, die Hände mit Ruß geschwärzt, und singen jeden Sturm auf den Riss zu.\n\nErschlagt sechs von ihnen und bringt mir drei der Rufsteine, in die sie ihre Gesänge sprechen.",
        summary: "Erschlagt 6 Windrufer an den Hängen südlich von Wolkenhorst und erbeutet 3 Rufsteine.",
        progress: "Wer mitten im Lied unterbrochen wird, ruft keinen Blitz. Unterbrecht sie gründlich.",
        complete: "Auf jedem Stein eine schwarze Hand mit glühendem Handteller. Der Rußkult, hier oben, in den Kutten meiner eigenen Priester. Und haltet einen ans Ohr: ‚Die Glut ist gerufen. Macht ihr den Weg frei.‘ Sie reißen den Himmel mit Absicht weiter auf.",
        objs: &[
            Obj::Kill { enemies: &[WindCaller], count: 6, label: "Windrufer erschlagen" },
            Obj::Collect { key: "q_callstone", name: "Rufstein", glyph: Glyph::Rune, count: 3, from: &[WindCaller], chance: 0.5 },
        ],
        area: area(805.0, -555.0, 28.0),
        ..q(Q::WindCallers, "Schwarze Hände im Wind", 41, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::StormFeathers], min_level: 40, story: true, gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Stellt ein volles Glas auf meinen Tisch, und es läuft an der Ostseite über. Vor einem Monat tat es das nicht. Wolkenhorst neigt sich.\n\nUnsere Urgroßeltern haben Ankerrunen in die Schwebenden Klippen südöstlich der Stadt gehauen und mit dem letzten Rest Glut gefüllt, den der Fels noch hergab. Drei davon sind ausgegangen. Ihr tragt einen Funken im Leib – Euch gehorchen sie vielleicht. Entzündet alle drei.\n\nZwischen den Steinen brüten Sturzflugechsen. Sechs müssen weg, sonst hackt Euch eine den Rücken auf, während Eure Hand auf der Rune liegt.",
        summary: "Entzündet die 3 Ankerrunen an den Schwebenden Klippen südöstlich und erschlagt 6 Sturzflugechsen.",
        progress: "Das Glas läuft immer noch über. Ich wische inzwischen nicht mehr auf.",
        complete: "Das Wasser steht gerade. Ich habe dreimal nachgegossen, um sicher zu sein. Aber Runen sind Flickwerk: Was dieses Land wirklich trug, war ein Splitter des Urfunkens, so steht es in den Büchern der Bauhütte. Er muss noch hier oben sein. Ich fürchte nur, jemand hat ihn vor uns gefunden.",
        objs: &[
            Obj::Use { x: 935.0, z: -650.0, verb: "Ankerrune entzünden", label: "Erste Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Use { x: 960.0, z: -610.0, verb: "Ankerrune entzünden", label: "Zweite Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Use { x: 900.0, z: -585.0, verb: "Ankerrune entzünden", label: "Dritte Ankerrune entzündet", look: SpotLook::RuneStone },
            Obj::Kill { enemies: &[CliffFlyer], count: 6, label: "Sturzflugechsen erschlagen" },
        ],
        area: area(930.0, -615.0, 40.0),
        ..q(Q::AnchorStones, "Das schiefe Wasserglas", 41, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Shoulders]),
        text: "Unter der Asche wächst auf den Terrassen kein Halm mehr. Was Wolkenhorst isst, rollt auf meinen Wagen über die Landbrücke herauf: Mehl, Bohnen, Lampenöl. Rollte. Der Zug dieser Woche steht westlich der Stadt, ein Stück abseits der Straße vor der Landbrücke, und kommt nicht vom Fleck.\n\nDie Zugtiere gehen keinen Schritt, solange Sturzflugechsen und Gewitterkrähen über ihnen kreisen. Meine Knechte binden ihnen gerade die Augen zu, eins nach dem anderen. Stellt Euch dazu und haltet das Flugvieh ab, bis sie fertig sind.",
        summary: "Verteidigt Tjarks Wagenzug westlich von Wolkenhorst gegen 3 Wellen Flugechsen und Krähen.",
        progress: "In den Säcken ist das Brot für einen halben Monat. Geht hin, bevor es die Krähen holen.",
        complete: "Sie rollen! Kein Sack aufgerissen, kein Tier durchgegangen. Heute Abend riecht es in Wolkenhorst nach frischem Brot, und das habt Ihr zu verantworten. Nehmt das hier – Fuhrlohn, ehrlich verdient.",
        objs: &[Obj::Defend { x: 700.0, z: -790.0, radius: 14.0, foes: &[CliffFlyer, StormCrow], waves: 3, label: "Tjarks Wagenzug gehalten", guard: Guarded::CaravanCamp }],
        area: area(700.0, -790.0, 25.0),
        ..q(Q::CoachUnderWings, "Mehl für Wolkenhorst", 41, Sky, Npc::Tjark, Npc::Tjark)
    },
    QuestDef {
        prereq: &[Q::AnchorStones], gold: 900, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Mein Geselle holt das Erz von den Ankerklippen im Osten. Vorgestern kam er ohne Erz zurück und hat seither kein Wort gesprochen. Ich war selbst dort und weiß jetzt, warum.\n\nFinsterschwingen. Eulen, groß wie ein Fuhrwerk, das Gefieder schwarz vor Ruß, und sie fliegen ohne einen Laut. Sie sind mit der Asche aus dem Riss gekommen. Was sie schlagen, lassen sie liegen. Zwei nisten zwischen den Klippen. Nehmt jemanden mit – das rate ich nicht jedem.",
        summary: "Erlegt 2 Finsterschwingen an ihren Nestern zwischen den Klippen östlich von Wolkenhorst.",
        progress: "Auf den Flügelschlag braucht Ihr nicht zu horchen. Es gibt keinen.",
        complete: "Beide? Dann spricht der Junge vielleicht wieder. Ich habe eine ihrer Federn ins Feuer gehalten: Der Ruß sitzt bis ins Mark, der brennt nicht heraus. Verrußtes Zeug kommt mir nicht auf den Amboss. Sucht Euch dafür etwas Sauberes aus.",
        objs: &[Obj::Kill { enemies: &[NightWing], count: 2, label: "Finsterschwingen erlegt" }],
        area: area(960.0, -715.0, 20.0),
        ..q(Q::NightWings, "Erz von den Ankerklippen", 42, Sky, Npc::Ragnar, Npc::Ragnar)
    },
    QuestDef {
        prereq: &[Q::AnchorStones], gold: 1300, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Sturmmutter – als meine Großeltern Kjarra so nannten, war das ein Ehrenname. Sie hielt ihre Flugechsen draußen über dem Meer, und die Fischer warfen ihr den Beifang hin.\n\nSeit dem Riss haust sie ganz im Osten, wo die Klippen über das Meer hinausragen, und treibt ihre Brut auf unsere Terrassen. Letzte Woche hob sie das Dach vom Kornspeicher. Asche im Gefieder, Glut in den Augen: Sie ist verrußt, und es wird nicht besser. Ich habe sie als Kind bewundert. Macht dem ein Ende.",
        summary: "Erlegt Kjarra, die Sturmmutter, über den Klippen ganz im Osten des Himmelsrisses.",
        progress: "Wenn sie die Schwingen anlegt, kommt sie herunter. Dann steht besser nicht an der Kante.",
        complete: "Dann ist es geschehen. Die Fischer werden trotzdem noch eine Weile Beifang über Bord werfen, aus Gewohnheit. Ich lasse sie. Nehmt das, mit dem Dank von Wolkenhorst – das Dach des Speichers decken wir morgen neu.",
        objs: &[Obj::Kill { enemies: &[Aeris], count: 1, label: "Kjarra erlegt" }],
        area: area(1012.0, -692.0, 18.0),
        ..q(Q::Aeris, "Ein Ehrenname", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::AnchorStones, Q::WindCallers], min_level: 40, story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Head, Slot::OffHand]),
        text: "Wo der Himmel gerissen ist, riss darunter auch der Fels: die Schlucht nordöstlich der Stadt. Aus ihr steigt Glut auf, und was sie mitreißt, bleibt am Nordrand hängen – Brocken, die glimmen, ohne zu wärmen.\n\nBergt mir drei davon. Wickelt sie in dieses nasse Leder und tragt sie nicht am Leib. Was glimmt und nicht wärmt, verrußt den, der es lange hält, und Euresgleichen schneller als uns andere.",
        summary: "Bergt 3 glimmende Brocken am Nordrand des Risses nordöstlich von Wolkenhorst.",
        progress: "Das Leder muss nass bleiben. Wenn es dampft, legt den Brocken ab und wartet.",
        complete: "Legt sie auf den Tisch. Seht Ihr es? Sie rutschen, alle drei zur selben Kante: nach Südosten, hinaus zur Sternenöde. Dorthin zieht jemand die Glut. Und die Windrufer halten ihm den Weg offen – ihr Sturmprediger steht im Dunsttempel jenseits des Risses. Sagt es Solveig.",
        objs: &[
            Obj::Use { x: 840.0, z: -865.0, verb: "Splitter bergen", label: "Erster Splitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 900.0, z: -830.0, verb: "Splitter bergen", label: "Zweiter Splitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 960.0, z: -800.0, verb: "Splitter bergen", label: "Dritter Splitter geborgen", look: SpotLook::FallenSpark },
        ],
        area: area(900.0, -830.0, 45.0),
        ..q(Q::EdgeOfTheRift, "Was glimmt und nicht wärmt", 41, Sky, Npc::Ansgar, Npc::Ansgar)
    },
    QuestDef {
        prereq: &[Q::EdgeOfTheRift], story: true, gold: 1000, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Sturmprediger Torvid hat meine Eltern getraut und mir die Kette der Windmeisterin umgelegt. Als der Himmel riss, stieg er in die Schlucht hinab, um zu sehen, woher die Asche kommt. Er kam mit schwarzen Händen zurück und sagte, er habe die Glut rufen hören. Seitdem predigt er im Dunsttempel, im Norden jenseits des Risses.\n\nNehmt die Straße über den Riss nach Norden. Windrufer und Wirbelgeister bewachen den Tempel; sechs von ihnen müssen fallen, ehe Ihr vor ihm steht. Fragt ihn, wem er den Himmel öffnet. Antwortet er nicht, dann tut, was nötig ist.",
        summary: "Erschlagt 6 Wächter am Dunsttempel nördlich des Risses und stellt Sturmprediger Torvid.",
        progress: "Er wird Euch segnen wollen. Lasst seine Hände nicht an Euch heran.",
        complete: "Kein Wort also. Ich hatte auf eines gehofft. Aber er trug diese Schiefertafel bei sich: die schwarze Hand, und darunter eingeritzt ein Name – Orkavel. Der Böenfürst. Wir hielten den Sturm unter dem Tempel für Wetter. Sie haben ihn mit Glut gefüttert, bis er einen Willen hatte, und er ist es, der den Riss aufhält.",
        objs: &[
            Obj::Kill { enemies: &[WindCaller, StormSpirit], count: 6, label: "Wächter des Tempels erschlagen" },
            Obj::Hunt { en: WindCaller, name: "Sturmprediger Torvid", x: 935.0, z: -955.0, label: "Sturmprediger Torvid gestellt" },
        ],
        area: area(900.0, -975.0, 45.0),
        ..q(Q::CloudTemple, "Der Mann, der die Glut rufen hörte", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::CloudTemple], story: true, gold: 4000, xp_mult: 1.2, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Trinket]),
        text: "Ansgar hat die Bücher der Bauhütte noch einmal gelesen. Der Splitter des Urfunkens, der dieses Land trug, lag unter dem Dunsttempel. Dort liegt er nicht mehr. Torvids Leute haben ihn dem Sturm zu fressen gegeben, und aus dem Sturm ist Orkavel geworden.\n\nEr steht unterhalb des Tempels, dort, wo der Fels aufhört und nur noch Luft kommt. Er wirft Blitze, und seine Böen schieben einen Ochsen über die Kante. Allein geht da keiner hin, der bei Verstand ist; sucht Euch Gefährten. Holt den Splitter aus ihm heraus, bevor Wolkenhorst kippt.",
        summary: "Bezwingt Orkavel, den Böenfürsten, am Felsrand unterhalb des Dunsttempels.",
        progress: "Ansgars Glas läuft wieder über. Diesmal an allen Seiten.",
        complete: "Der Wind hat sich gelegt. Ich habe vergessen, wie leise es hier sein kann. Und Ansgar hat im Geröll gefunden, was der Sturm im Leib trug: den Splitter. In seiner Zange war er schwarz wie Schlacke – in Eurer Hand glimmt er. Tragt ihn. Bei Euch ist er besser aufgehoben als unter einem Tempel.",
        objs: &[Obj::Kill { enemies: &[Tempestor], count: 1, label: "Orkavel bezwungen" }],
        area: area(842.0, -1012.0, 22.0),
        ..q(Q::Tempestor, "Wetter mit einem Willen", 42, Sky, Npc::Solveig, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::Tempestor], story: true, gold: 400, xp_mult: 0.2,
        text: "Ansgar sagt, der Splitter zieht in Eurer Tasche nach Süden. Dort, jenseits der Sengwüste, hängt der Urglutkessel über dem Meer wie wir, und in Kesselwacht führt Jagdmeister Okoro das Wort.\n\nEr hat uns im Frühjahr geschrieben: Sein Berg werde kalt, und die Tiere drängten gegen seine Palisade. Wir hatten eigene Sorgen und haben nie geantwortet. Seid Ihr die Antwort.\n\nDer Weg führt zurück über die Landbrücke, quer durch die alten Länder bis Sengmark und von dort nach Osten über die südliche Landbrücke. Tjark fährt Euch, so weit seine Achsen halten. Die Runen tragen uns, bis Ihr wiederkommt.",
        summary: "Reist nach Süden in den Urglutkessel und sprecht in Kesselwacht mit Jagdmeister Okoro.",
        progress: "",
        complete: "Wolkenhorst antwortet also doch. Spät, aber mit einem, der einen Funken im Leib trägt – das ist mehr wert als ein Brief. Setzt Euch ans Feuer, solange wir eines haben. Der Kessel war immer heiß; neuerdings ist er launisch, und alles, was Zähne hat, steht vor meiner Palisade.",
        objs: &[Obj::Talk { npc: Npc::Okoro, label: "Mit Jagdmeister Okoro gesprochen" }],
        area: area(778.0, 712.0, 12.0),
        ..q(Q::ToFarnwacht, "Ein Brief ohne Antwort", 42, Sky, Npc::Solveig, Npc::Okoro)
    },
    // ==================================================================== Urzeitkessel (42–44)
    QuestDef {
        prereq: &[Q::ToFarnwacht], story: true, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Letzte Nacht haben die Zwickechsen den Räucherschuppen ausgeräumt und zwei meiner Hunde gerissen. Früher lagen sie den ganzen Tag unten im Farn auf den warmen Steinen und rührten keine Kralle. Die Steine sind kalt geworden. Jetzt suchen sie Wärme, und die nächste Wärme sind unsere Herdfeuer.\n\nDas Rudel sitzt nordwestlich der Stadt, dicht vor der Palisade. Erlegt zehn. Ruhm bringt das keinen, ich weiß. Aber wer im Kessel bestehen will, zeigt erst, dass er auf seine Knöchel achten kann.",
        summary: "Erlegt 10 Zwickechsen nordwestlich von Kesselwacht, vor der Palisade.",
        progress: "Eine seht Ihr. Die anderen neun sehen Euch.",
        complete: "Zehn, und Ihr steht noch auf beiden Beinen. Habt Ihr ihre Bäuche gesehen? Leer. Die jagen uns nicht, die frieren – in einem Kessel, der seit Menschengedenken nie kalt war. Etwas zieht uns die Hitze unter den Füßen weg.",
        objs: &[Obj::Kill { enemies: &[Snapper], count: 10, label: "Zwickechsen erlegt" }],
        area: area(700.0, 600.0, 35.0),
        ..q(Q::SnappersAtTheGate, "Kalte Steine", 42, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Eisen? Die Schmelzöfen von Kesselwacht sind kalt, seit meine Großmutter ein Mädchen war – so hoch reicht die Glut nicht mehr. Seither tragen wir, was die Tiere tragen. Und Okoros Wachen brauchen Schilde, die mehr aushalten als geflochtenen Farn.\n\nDie Nackenplatte eines Dreihornbullen ist so ein Schild. Die Herde steht auf der Weide nördlich der Stadt. Erlegt sechs Bullen und bringt mir fünf Platten. Kommt ihnen von der Seite; von vorn hat es noch keiner zweimal versucht.",
        summary: "Erlegt 6 Dreihornbullen auf der Weide nördlich von Kesselwacht und bringt Hilde 5 Dreihornplatten.",
        progress: "Scharrt er mit dem Vorderhuf, habt Ihr noch zwei Atemzüge. Nutzt beide.",
        complete: "Fünf Platten, keine gesprungen. Bis zum Abend hängen sie an Riemen, und fünf Wachen stehen ruhiger an der Palisade. Auf dem Brett dort liegt, was schon fertig ist – greift zu.",
        objs: &[
            Obj::Kill { enemies: &[Hornbull], count: 6, label: "Dreihornbullen erlegt" },
            Obj::Collect { key: "q_hornplate", name: "Dreihornplatte", glyph: Glyph::Horn, count: 5, from: &[Hornbull], chance: 0.6 },
        ],
        area: area(800.0, 580.0, 32.0),
        ..q(Q::HornbullHides, "Schilde für die Palisade", 42, Primal, Npc::Hilde, Npc::Hilde)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 700, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Zwanzig Jahre lang habe ich auf dem Bratstein hinterm Haus gebraten, ohne ein Scheit – die Hitze kam von unten. Seit dem Winter ist der Stein lau, und auf lauem Stein wird Fleisch grau, nicht gar.\n\nAlso brauche ich Feuer, und Farnholz verpufft wie Stroh. Nur Eisenfarn hält die Glut: vier Scheite aus dem Hain nordöstlich der Stadt. Gleich daneben grasen Fanfarenechsen. Sechs Keulen, und die Wachen bekommen heute etwas Warmes.",
        summary: "Bringt Bruno 6 Fanfarenechsenkeulen und 4 Scheite Eisenfarn aus dem Nordosten von Kesselwacht.",
        progress: "Die Wachen fragen schon, was es gibt. Ich sage: Geduld. Das schmeckt keinem.",
        complete: "Das Holz brennt, die Keulen zischen, und zum ersten Mal seit dem Winter riecht meine Küche wieder nach Küche. Den Stein hebe ich trotzdem auf – vielleicht wird er ja eines Tages wieder heiß. Hier, Wegzehrung für Euch.",
        objs: &[
            Obj::Collect { key: "q_trumpham", name: "Fanfarenechsenkeule", glyph: Glyph::Food, count: 6, from: &[Trumpeter], chance: 0.6 },
            Obj::Gather { node: NodeKind::IronfernLog, count: 4, label: "Eisenfarn geschlagen" },
        ],
        area: area(885.0, 615.0, 35.0),
        ..q(Q::RoastForBruno, "Der laue Bratstein", 42, Primal, Npc::Bruno, Npc::Bruno)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], story: true, gold: 800, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Die Echsenkönige legen ihre Eier in den Sand am Nistplatz nordöstlich der Stadt und überlassen das Brüten dem Kessel. So steht es in jeder Aufzeichnung, die ich habe. Dieses Jahr sind manche Schalen schwarz gefleckt, und nachts glimmt es dahinter wie in einem Kohlenbecken.\n\nIch brauche sechs Echseneier, gefleckte wie saubere. Die Mütter liegen nicht weit. Zählen können sie nicht, aber sie riechen fremde Hände.",
        summary: "Sammelt 6 Echseneier am Nistplatz der Echsenkönige nordöstlich von Kesselwacht.",
        progress: "Tragt sie mit dem stumpfen Ende nach oben. Und rennt nicht, außer Ihr müsst.",
        complete: "Ich habe eines geöffnet. Das Junge darin hat schwarze Zähne und schnappte nach meiner Lampe, nicht nach meiner Hand – verrußt, noch ehe es geschlüpft ist. Und der Sand an den Schalen ist kein Sand: Das ist Asche aus einem Riss, mit der Schaufel zwischen die Nester gestreut. Jemand zieht sich dort Bestien heran.",
        objs: &[Obj::Gather { node: NodeKind::DinoEgg, count: 6, label: "Echseneier gesammelt" }],
        area: area(960.0, 640.0, 30.0),
        ..q(Q::VioletEggs, "Glimmen unter der Schale", 42, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::SnappersAtTheGate], story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Die Schuppenjäger waren einmal die Sippe vom Südhang. Wir haben Häute mit ihnen getauscht. Als ihr Brunnen aufhörte zu dampfen, zogen sie zum Krater hinauf – und kamen mit geschwärzten Händen wieder herunter.\n\nJetzt schlagen sie jede Nacht ihre Kriegstrommeln, südwestlich der Stadt, am Rand des Riesenfarnwalds bei der Straße. Das Dröhnen macht die Herden toll und treibt sie auf meine Palisade. Zerschlagt beide Trommeln und erschlagt sieben der Jäger.",
        summary: "Zerschlagt 2 Kriegstrommeln am Riesenfarnwald südwestlich von Kesselwacht und erschlagt 7 Schuppenjäger.",
        progress: "Sie trommeln noch. Meine Wachen haben seit drei Nächten kein Auge zugetan.",
        complete: "Ruhe. Endlich. Einer von ihnen trug diesen Lederfetzen am Gürtel: eine schwarze Hand, der Handteller rot bemalt. Der Rußkult. Sie trommeln die Herden auf uns, damit wir hinter der Palisade bleiben – und ihre Kesselschamanen am Krater ungestört sind.",
        objs: &[
            Obj::Use { x: 680.0, z: 805.0, verb: "Trommel zerschlagen", label: "Erste Kriegstrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Use { x: 650.0, z: 840.0, verb: "Trommel zerschlagen", label: "Zweite Kriegstrommel zerschlagen", look: SpotLook::CultDrum },
            Obj::Kill { enemies: &[LizardHunter], count: 7, label: "Schuppenjäger erschlagen" },
        ],
        area: area(665.0, 822.0, 28.0),
        ..q(Q::WarDrums, "Die Sippe vom Südhang", 43, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::WarDrums, Q::VioletEggs], story: true, gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Die Kesselschamanen sitzen am Fuß des Kraters, südöstlich der Stadt. Zu meines Vaters Zeit haben sie dem Berg geopfert, damit er warm bleibt, und wir gaben ihnen Fleisch dafür. Heute opfern sie, damit er erkaltet. Die Glut sei hinabgerufen worden, sagen sie, und wer sie oben festhält, versündige sich.\n\nLenya nennt das Wahnsinn mit Liturgie. Ich nenne es Brandstiftung, nur andersherum. Erschlagt fünf von ihnen und bringt mir drei der Fetische, die sie um den Hals tragen.",
        summary: "Erschlagt 5 Kesselschamanen am Fuß des Kraters südöstlich von Kesselwacht und erbeutet 3 Aschenfetische.",
        progress: "Fällt einer, richtet ihn der Nächste wieder auf. Seht zu, dass keiner zum Aufrichten übrig bleibt.",
        complete: "Hohl, alle drei. Aschenfetische heißen die Dinger bei ihnen: leere Gefäße, in denen sie Glut aus dem Krater schöpfen und in die Tiefe tragen. Und was sie nicht tragen können, soll Rex Kalderas erledigen. Sie mästen ihn mit den verrußten Eiern vom Nistplatz. Ein Echsenkönig als Werkzeug – und vor Hunger zu blind, es zu merken.",
        objs: &[
            Obj::Kill { enemies: &[EmberShaman], count: 5, label: "Kesselschamanen erschlagen" },
            Obj::Collect { key: "q_voidfetish", name: "Aschenfetisch", glyph: Glyph::Totem, count: 3, from: &[EmberShaman], chance: 0.55 },
        ],
        area: area(860.0, 880.0, 25.0),
        ..q(Q::EmberShamans, "Brandstifter, nur andersherum", 43, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht], gold: 850, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Hands]),
        text: "Die Straße zu den Teersümpfen im Südosten war fest wie gebrannter Ton, solange der Kessel sie von unten gebacken hat. Jetzt kühlt der Boden aus, und der Teer schwitzt durch. Mein Wagen ist bis zur Nabe eingesunken – beladen mit Teerfässern, mit denen Kesselwacht die Dächer gegen den Aschefall abdichten will.\n\nMeine Leute schaufeln, und die Ochsen brüllen, dass man es bis zum Sumpf hört. Das lockt Pechkrokodile an und hinter ihnen die Keulenschwänze. Stellt Euch an den Wagen, bis er freikommt.",
        summary: "Haltet Kaspars Wagenzug an der Straße zu den Teersümpfen im Südosten gegen 3 Wellen.",
        progress: "Jede Stunde sinkt er eine Speiche tiefer. Viele Speichen hat so ein Rad nicht.",
        complete: "Er rollt! Die Fässer sind heil, die Ochsen auch, und meine Leute haben noch alle Beine. Heute Nacht wird in Kesselwacht das erste Dach geteert. Nehmt das, und wenn Ihr einmal gefahren werden wollt: Ich kenne jetzt jede weiche Stelle auf dieser Straße.",
        objs: &[Obj::Defend { x: 880.0, z: 905.0, radius: 14.0, foes: &[TarCroc, Clubtail], waves: 3, label: "Kaspars Wagenzug gehalten", guard: Guarded::CaravanCamp }],
        area: area(880.0, 905.0, 25.0),
        ..q(Q::StuckInTar, "Bis zur Nabe", 43, Primal, Npc::Kaspar, Npc::Kaspar)
    },
    QuestDef {
        prereq: &[Q::VioletEggs], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::OffHand]),
        text: "Der Farn im Riesenfarnwald südwestlich der Stadt ist grau gepudert: Asche vom Krater. Schindelrücken und Keulenschwänze fressen ihn trotzdem, sie kennen nichts anderes. Seit zwei Wochen walzen sie durch den Wald und gehen auf alles los – gestern auf einen Holzfäller, der nur vorbeiging.\n\nIch muss in ihre Mägen sehen, und dafür hält keines lebend still. Fünf Schindelrücken, fünf Keulenschwänze. Es tut mir leid um sie; es waren die sanftesten Tiere im ganzen Kessel.",
        summary: "Erlegt je 5 Schindelrücken und 5 Keulenschwänze im Riesenfarnwald südwestlich von Kesselwacht.",
        progress: "Bleibt dem Schwanzende fern und dem Rücken auch. Viel bleibt nicht übrig, ich weiß.",
        complete: "Die Mägen sind schwarz ausgekleidet wie ein Kamin. Mit jedem Bissen Farn ein Bissen Ruß, wochenlang. Sie sind nicht wütend geworden – sie haben nur verlernt, sich zu fürchten. Genau so fängt es bei Menschen an.",
        objs: &[
            Obj::Kill { enemies: &[Plateback], count: 5, label: "Schindelrücken erlegt" },
            Obj::Kill { enemies: &[Clubtail], count: 5, label: "Keulenschwänze erlegt" },
        ],
        area: area(725.0, 915.0, 40.0),
        ..q(Q::ArmouredGiants, "Grauer Farn", 43, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::EmberShamans], story: true, gold: 950, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Okoros Fetische verraten, was die Schamanen wollen. Sie verraten nicht, wie weit sie schon sind. Dafür habe ich das hier gebaut: ein Glutmesser, ein Eisenstab mit sieben Ringen aus Wachs. Je mehr Ringe schmelzen, desto näher steht die Glut.\n\nTaucht es in zwei Schlote am Rand des Glutkraters östlich der Stadt. Zwischen den Schloten wacht Ukena, die Hohe Kesselruferin. Sie hat die Schamanen zum Kult geführt und wird Euch für einen Dieb an ihrem Opfer halten. Stellt sie – an ihr vorbei gibt es keinen Weg.",
        summary: "Taucht das Glutmesser in 2 Schlote am Glutkrater im Osten und stellt Ukena, die Hohe Kesselruferin.",
        progress: "Zählt die Ringe erst, wenn Ihr den Stab wieder herausgezogen habt. Nicht vorher hineinspähen.",
        complete: "Sieben Ringe, beide Male. Kein einziger geschmolzen. Der Krater raucht, aber er heizt nicht mehr: Die Glut steht tief und sinkt weiter. Was den Kessel überhaupt noch warm hält, ist ein Splitter des Urfunkens im Fels – und genau darauf hat sich Rex Kalderas gelegt. Solange ein verrußtes Tier ihn hütet, verdirbt der Splitter das Land, statt es zu wärmen.",
        objs: &[
            Obj::Use { x: 870.0, z: 745.0, verb: "Glutmesser eintauchen", label: "Erster Schlot gemessen", look: SpotLook::AshVent },
            Obj::Use { x: 945.0, z: 790.0, verb: "Glutmesser eintauchen", label: "Zweiter Schlot gemessen", look: SpotLook::AshVent },
            Obj::Hunt { en: EmberShaman, name: "Ukena, die Hohe Kesselruferin", x: 905.0, z: 760.0, label: "Ukena gestellt" },
        ],
        area: area(905.0, 765.0, 40.0),
        ..q(Q::CraterHeart, "Sieben Ringe Wachs", 43, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::VioletEggs], gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Unter all den glimmenden Eiern am Nistplatz der Echsenkönige liegt eines, das nicht glimmt: am Südrand, halb im Sand, die Schale kalt und sauber. Die Asche hat es nicht erreicht. Mitnehmen konnte ich es nicht – Schuppenjäger streifen dort umher und streuen nach.\n\nBergt das kalte Ei und bleibt am Brutfelsen, bis sie von ihm ablassen. Sie kommen, sobald Ihr es anhebt, und die Zwickechsen laufen ihnen nach wie Hunde. Aus diesem einen Ei kann ein Echsenkönig schlüpfen, der keinem Kult gehört.",
        summary: "Bergt das kalte Ei am Südrand des Nistplatzes der Echsenkönige und haltet 2 Wellen Schuppenjäger fern.",
        progress: "Es ist das einzige ohne Flecken. Ihr erkennt es daran, dass es nach nichts aussieht.",
        complete: "Ihr habt es am Leib getragen, nicht wahr? Die Schale ist handwarm. Mehr braucht es nicht: Wärme, die von jemandem kommt und nicht aus einem Riss. Ich bette es in meine Truhe und wache selbst darüber. Habt Dank, von mir und von dem, was da schlüpfen wird.",
        objs: &[
            Obj::Use { x: 940.0, z: 530.0, verb: "Ei bergen", label: "Kaltes Ei geborgen", look: SpotLook::ColdEgg },
            Obj::Defend { x: 940.0, z: 530.0, radius: 12.0, foes: &[LizardHunter, Snapper], waves: 2, label: "Die Schuppenjäger ferngehalten", guard: Guarded::BroodRock },
        ],
        area: area(940.0, 530.0, 20.0),
        ..q(Q::NestOfKings, "Eines, das nicht glimmt", 44, Primal, Npc::Lenya, Npc::Lenya)
    },
    QuestDef {
        prereq: &[Q::SnappersAtTheGate], gold: 1300, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Der Narbige Dreihorn steht ganz im Süden, wo der Kessel am Abgrund endet. Wer hier Jäger werden will, geht einmal hin, sieht ihn an und geht wieder. Jagen darf ihn keiner; das Gesetz ist älter als die Palisade.\n\nMeine Späher sagen, seine Hörner seien schwarz bis zur Wurzel, und er habe drei seiner eigenen Kühe über die Kante gestoßen. Verrußt. Ich breche das Gesetz nicht gern, und selbst bringe ich es nicht fertig. Tut Ihr es für mich.",
        summary: "Erlegt den Narbigen Dreihorn ganz im Süden des Urglutkessels, am Abgrund.",
        progress: "Seht ihn Euch erst an, wie es Brauch ist. Dann tut, worum ich Euch gebeten habe.",
        complete: "Dann ist es getan, und ich muss es den Jägern sagen. Wir verbrennen ihn auf Eisenfarn, wie einen von uns. Euch steht zu, was dem zusteht, der eine schwere Jagd zu Ende bringt – nehmt es ohne Scham.",
        objs: &[Obj::Kill { enemies: &[OldHorn], count: 1, label: "Der Narbige Dreihorn erlegt" }],
        area: area(820.0, 1000.0, 18.0),
        ..q(Q::OldHorn, "Älter als die Palisade", 44, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::CraterHeart], story: true, gold: 4500, xp_mult: 1.2, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Chest]),
        text: "Rex Kalderas war schon immer der größte Echsenkönig im Kessel. Die Schamanen haben einen Koloss aus ihm gemacht: Seine Schuppen sind rußschwarz, in den Fugen glüht es, und sein Brüllen wirft bei Bruno die Krüge vom Bord. Er liegt südöstlich des Kraters auf dem letzten warmen Stein weit und breit – auf dem Splitter, sagt Lenya.\n\nEr rennt schneller, als so viel Fleisch rennen dürfte, und Wunden kümmern ihn nicht mehr. Ich bin dreißig Jahre Jäger und gehe da nicht allein hin. Geht Ihr auch nicht allein. Aber geht.",
        summary: "Erlegt Rex Kalderas südöstlich des Glutkraters.",
        progress: "Die Krüge klirren wieder. Er ist wach, und er hat Hunger.",
        complete: "Ich habe ihn fallen hören, bis hierher. Lenya hat unter seinem Lager gegraben und den Splitter des Kessels gefunden, schwarz verkrustet. Als Ihr ihn aufgehoben habt, wurde der Stein unter meinen Stiefeln warm. Zum ersten Mal seit dem Winter.",
        objs: &[Obj::Kill { enemies: &[RexMagmaris], count: 1, label: "Rex Kalderas erlegt" }],
        area: area(960.0, 860.0, 22.0),
        ..q(Q::RexMagmaris, "Rex Kalderas", 44, Primal, Npc::Okoro, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::RexMagmaris], story: true, gold: 450, xp_mult: 0.2,
        text: "Lenya hat den Splitter die ganze Nacht beobachtet. Er dreht sich auf ihrem Tisch, sagt sie, und bleibt immer mit derselben Spitze nach Westen liegen. Dort, hinter der Dampfwildnis, hängt der Pilzschlund.\n\nIn Pilzheim sitzt Pilzweise Morwen. Händler erzählen, ihr Pilzgeflecht reiche unter dem ganzen Land hindurch und sie spüre darin jeden Riss. Fragt sie, wohin es den Splitter zieht. Reitet zurück über die südliche Landbrücke, an Sengmark und Dampfhain vorbei und dann immer weiter nach Westen. Und lasst Euch wieder blicken: Bruno hebt Euch eine Keule auf.",
        summary: "Reist nach Westen in den Pilzschlund und sprecht in Pilzheim mit Pilzweise Morwen.",
        progress: "",
        complete: "Setzt Euch, Ihr seid lange geritten. Das Myzel hat Euch angekündigt – nicht mit Worten: Es wird warm, wo Ihr geht, und das war es lange nicht mehr. Ihr tragt Splitter des Urfunkens bei Euch, und unter Pilzheim liegt etwas, das nach ihnen hungert. Gut, dass Ihr da seid.",
        objs: &[Obj::Talk { npc: Npc::Morwen, label: "Mit Pilzweise Morwen gesprochen" }],
        area: area(-778.0, 712.0, 12.0),
        ..q(Q::ToMyzelheim, "Die Spitze zeigt nach Westen", 44, Primal, Npc::Okoro, Npc::Morwen)
    },
    // ==================================================================== Sporenschlund (44–46)
    QuestDef {
        prereq: &[Q::ToMyzelheim], story: true, gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Das Myzel ist ein Geflecht unter dem ganzen Pilzschlund, und es lebte von der Wärme der Weltenglut wie ein Acker vom Regen. Als sie absackte, haben die Moderameisen es durchgebracht: Sie schleppten Sporen in jede Spalte, die noch warm war.\n\nSeit einem Mond schleppen sie etwas anderes. Die Sporensäcke an ihren Hügeln nordöstlich der Stadt sind schwarz und prall, und wo einer platzt, zerfällt das Geflecht zu Asche. Tötet acht Ameisen, sonst lassen sie Euch nicht heran, und schneidet sechs Säcke ab.",
        summary: "Tötet 8 Moderameisen an den Hügeln nordöstlich von Pilzheim und schneidet 6 Sporensäcke ab.",
        progress: "Bindet Euch ein Tuch vor den Mund, ehe Ihr schneidet. Was da herausstäubt, gehört in keine Lunge.",
        complete: "Ruß. Kein Schimmel, keine Fäule – feiner Ruß, mit Sporen vermengt, damit das Myzel ihn schluckt. Und es stirbt daran nicht einfach. Die befallenen Fäden wachsen weiter, aber nur noch abwärts, dem Schlund zu, der Glut hinterher. Jemand hat meinen Ameisen beigebracht, Gift zu säen.",
        objs: &[
            Obj::Kill { enemies: &[MyceliumAnt], count: 8, label: "Moderameisen getötet" },
            Obj::Gather { node: NodeKind::SporeSac, count: 6, label: "Sporensäcke abgeschnitten" },
        ],
        area: area(-700.0, 600.0, 32.0),
        ..q(Q::AntHills, "Schwarze Saat", 44, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Erz gibt es im Pilzschlund keines, und Kohle längst nicht mehr. Wir schmieden kalt: Chitin, in Pilzharz gekocht und gepresst. Nur frisst der Rußstaub aus dem Schlund neuerdings das Harz. Die Brustplatten der Sporenjäger sind mürbe wie altes Brot.\n\nIch brauche fünf frische Schalen von den Panzerkäfern nordwestlich der Stadt. Nicht jede übersteht den Kampf – rechnet mit sechs Käfern.",
        summary: "Erlegt 6 Panzerkäfer nordwestlich von Pilzheim und liefert Varn 5 Panzerkäferschalen.",
        progress: "Dreht sie auf den Rücken. Am Bauch sind sie weich, der Rest ist mein Rohstoff.",
        complete: "Keine Risse, kein Rußfraß. Damit bekommt Isels Trupp Platten, die den nächsten Mond überstehen. Dort drüben hängt Fertiges – nehmt Euch ein Stück, ehe ich es mir anders überlege.",
        objs: &[
            Obj::Kill { enemies: &[ShellBeetle], count: 6, label: "Panzerkäfer erlegt" },
            Obj::Collect { key: "q_beetleshell", name: "Panzerkäferschale", glyph: Glyph::Shield, count: 5, from: &[ShellBeetle], chance: 0.6 },
        ],
        area: area(-880.0, 620.0, 32.0),
        ..q(Q::BeetleShells, "Mürbe wie altes Brot", 44, Spore, Npc::Varn, Npc::Varn)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 750, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Seit das Myzel kränkelt, schimmelt mir das Pilzbrot über Nacht. Nicht grün, wie es sich gehört. Schwarz. Vierzig Laibe habe ich diese Woche weggeworfen.\n\nDagegen hilft nur Leuchtschleim, dünn auf die Kruste gestrichen. Östlich der Stadt sitzen die Glimmschnecken auf den Felsen. Holt mir sechs Portionen – mit dem Lappen, der Schleim brennt auf der Haut.",
        summary: "Holt für Gorm 6 Portionen Leuchtschleim von den Glimmschnecken östlich von Pilzheim.",
        progress: "Heute früh waren es wieder elf schwarze Laibe. Beeilt Euch ein wenig.",
        complete: "Das reicht für die Backstube bis zum nächsten Mond. Das Brot schimmert dann grünlich, ja. Daran gewöhnt man sich; an den Hunger nicht. Steckt Euch das hier ein – frisch von heute, garantiert ohne Ruß.",
        objs: &[Obj::Collect { key: "q_glowslime", name: "Leuchtschleim", glyph: Glyph::Drop, count: 6, from: &[GlowSlug], chance: 0.6 }],
        area: area(-640.0, 780.0, 25.0),
        ..q(Q::GlowBeer, "Brot, das nicht schwarz wird", 44, Spore, Npc::Gorm, Npc::Gorm)
    },
    QuestDef {
        prereq: &[Q::AntHills], story: true, gold: 950, xp_mult: 0.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Legs, Slot::Hands]),
        text: "Der Faulwassergrund im Südwesten heißt so, weil er stinkt, nicht weil er schadet. Drei Quellen kommen dort hoch, und über das Myzel speisen sie jeden Brunnen in Pilzheim. Seit vier Tagen schmeckt das Brunnenwasser nach kaltem Rauch.\n\nIch war dort. Schimmelnovizen lagern an den Quellen und kippen säckeweise Rußsporen hinein. Morwen hat ein Gegengift angesetzt, drei Flaschen. Gießt in jede Quelle eine und erschlagt sechs der Kultisten, damit keiner gleich nachschüttet. Ich komme von der anderen Seite.",
        summary: "Gießt das Gegengift in die 3 Quellen im Faulwassergrund im Südwesten und erschlagt 6 Schimmelnovizen.",
        progress: "Die Quellen liegen dort, wo das Wasser schwarz schäumt. Zu übersehen ist das nicht.",
        complete: "Das Wasser läuft wieder braun und trüb, wie es soll. Einer von ihnen trug die schwarze Hand auf der Stirn und schrie bis zuletzt: ‚Mulsa trinkt, und der Fürst wird satt!‘ Mulsa, die Modermutter. Mit der hat mir meine Großmutter gedroht, wenn ich zu nah an den Schlamm ging. Ich hielt sie für ein Märchen.",
        objs: &[
            Obj::Use { x: -905.0, z: 955.0, verb: "Gegengift ausgießen", label: "Erste Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -925.0, z: 980.0, verb: "Gegengift ausgießen", label: "Zweite Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Use { x: -960.0, z: 935.0, verb: "Gegengift ausgießen", label: "Dritte Quelle gereinigt", look: SpotLook::FoulSpring },
            Obj::Kill { enemies: &[SporeCultist], count: 6, label: "Schimmelnovizen erschlagen" },
        ],
        area: area(-935.0, 950.0, 30.0),
        ..q(Q::FoulWater, "Kalter Rauch im Brunnen", 45, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::OffHand, Slot::Hands]),
        text: "Die Straße führt dicht am Schlund entlang, und seit der Aschefall alles zudeckt, sehen meine Pferde den Rand nicht mehr. Vorige Woche hing ein Hinterrad schon in der Luft. Ich will die Wegsteine neu bemalen, mit etwas, das unter Asche durchscheint.\n\nLeuchttinte vom Sickerkraken. Die Biester sitzen unten im Pilzschlund südwestlich der Stadt und langen nach jedem, der vorbeigeht. Vier müsst Ihr erlegen; drei Beutel Tinte brauche ich.",
        summary: "Erlegt 4 Sickerkraken im Pilzschlund südwestlich von Pilzheim und liefert Lupo 3 Beutel Leuchttinte.",
        progress: "Achtet auf Löcher im Boden, um die kein Pilz wächst. Da wohnt einer.",
        complete: "Drei Beutel, prall bis oben! Das langt für jeden Wegstein bis zur Brücke. Heute Nacht male ich, morgen fahre ich. Hier, das habt Ihr Euch verdient – und meine Pferde lassen ebenfalls danken.",
        objs: &[
            Obj::Kill { enemies: &[ChasmKraken], count: 4, label: "Sickerkraken erlegt" },
            Obj::Collect { key: "q_krakenink", name: "Beutel Leuchttinte", glyph: Glyph::Drop, count: 3, from: &[ChasmKraken], chance: 0.6 },
        ],
        area: area(-900.0, 805.0, 25.0),
        ..q(Q::KrakenInk, "Wegsteine", 45, Spore, Npc::Lupo, Npc::Lupo)
    },
    QuestDef {
        prereq: &[Q::AntHills], story: true, gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Shoulders]),
        text: "Bovistdrachen weiden die Pilzhüte ab und husten die Sporen andernorts wieder aus; so wandert der Wald. Jetzt weiden sie Hüte ab, die auf verrußtem Geflecht stehen. Was sie aushusten, ist eine graue Wolke, und wer sie einatmet, verliert die Angst. Das klingt harmlos. Vorgestern ist einer meiner Sammler lachend in ein Krakenloch gestiegen.\n\nDie Drachen kreisen westlich der Stadt. Erlegt sechs und bringt mir vier ihrer Sporendrüsen, damit ich weiß, wogegen ich koche.",
        summary: "Erlegt 6 Bovistdrachen westlich von Pilzheim und liefert Morwen 4 Sporendrüsen.",
        progress: "Bläht einer den Hals, dann tretet aus dem Wind. Sofort.",
        complete: "Derselbe Ruß wie in den Ameisensäcken, nur feiner gemahlen – durch einen Drachenmagen. Erst geht die Angst, dann der Mensch: So verrußt man, und hier rieselt es einfach vom Himmel. Aus den Drüsen koche ich ein Mittel für die Sammler. Die Ursache aber sitzt tiefer. Alles Verdorbene wächst dem Schlund zu.",
        objs: &[
            Obj::Kill { enemies: &[SporeDrake], count: 6, label: "Bovistdrachen erlegt" },
            Obj::Collect { key: "q_sporegland", name: "Sporendrüse", glyph: Glyph::Mushroom, count: 4, from: &[SporeDrake], chance: 0.55 },
        ],
        area: area(-960.0, 700.0, 30.0),
        ..q(Q::SporeDrakes, "Wer die Angst verliert", 45, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::SporeDrakes], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Legs, Slot::Feet, Slot::Hands]),
        text: "Das Gegengift für die Quellen, das Mittel für die Sammler, Gorms Brot – alles wächst in den Pilzgärten im Leuchtpilzwald südöstlich der Stadt. Wichtiger noch: Die Beete sind das letzte Stück Myzel, das kein Ruß berührt hat. Von dort aus kann ich den ganzen Schlund neu besiedeln, wenn es so weit kommt.\n\nIsel hat Spuren gefunden. Kultisten mit Säcken auf dem Rücken, Ameisen im Gefolge, auf geradem Weg zu den Gärten. Stellt Euch zu meinen Gärtnern und weicht nicht, bis keiner mehr kommt.",
        summary: "Haltet die Pilzgärten im Leuchtpilzwald südöstlich gegen 3 Wellen aus Kultisten und Ameisen.",
        progress: "Meine Gärtner haben Harken und guten Willen. Sie brauchen jemanden mit mehr als das.",
        complete: "Kein Sack ist aufgegangen, kein Beet zertreten. Die Gärtner erzählen es schon weiter, jeder ein wenig größer als der vor ihm. Solange diese Gärten sauber sind, ist der Pilzschlund nicht verloren. Das habt Ihr heute gehalten, nicht bloß ein paar Beete.",
        objs: &[Obj::Defend { x: -730.0, z: 925.0, radius: 14.0, foes: &[SporeCultist, MyceliumAnt], waves: 3, label: "Pilzgärten gehalten", guard: Guarded::SeedlingBeds }],
        area: area(-730.0, 925.0, 22.0),
        ..q(Q::MushroomGardens, "Sauberes Geflecht", 45, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::FoulWater, Q::SporeDrakes], story: true, gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Ich bin dem verdorbenen Geflecht gefolgt, bis an den Rand des Schlunds südwestlich der Stadt. Dort stehen drei Steine, die vor einem Mond nicht da waren: schwarz, darauf die Hand des Kults mit glühendem Handteller. Rußsiegel.\n\nUm jeden liegt das Myzel dick wie ein Schiffstau und läuft über die Kante in die Tiefe. Die Siegel ziehen es hinab – und Pilzheim steht auf diesem Geflecht. Brecht alle drei. Mein Beil hat es nicht geschafft.",
        summary: "Brecht die 3 Rußsiegel am Rand des Pilzschlunds südwestlich von Pilzheim.",
        progress: "Mein Beil hat eine Scharte, das Siegel nicht einmal einen Kratzer. Jetzt seid Ihr an der Reihe.",
        complete: "Die Taue sind gerissen, ich habe es bis hierher knallen hören. Morwen hat die Hand auf den Boden gelegt und war lange still. Das Geflecht lief nicht ins Bodenlose, sagt sie. Es lief nach Süden, in den Schlamm, zu Mulsa. Die Modermutter liegt dort auf einem Splitter des Urfunkens und mästet sich an allem, was die Siegel ihr zugeführt haben.",
        objs: &[
            Obj::Use { x: -930.0, z: 790.0, verb: "Siegel brechen", label: "Erstes Siegel gebrochen", look: SpotLook::ShadowStone },
            Obj::Use { x: -875.0, z: 770.0, verb: "Siegel brechen", label: "Zweites Siegel gebrochen", look: SpotLook::ShadowStone },
            Obj::Use { x: -885.0, z: 835.0, verb: "Siegel brechen", label: "Drittes Siegel gebrochen", look: SpotLook::ShadowStone },
        ],
        area: area(-900.0, 800.0, 40.0),
        ..q(Q::SealsOfTheChasm, "Taue in die Tiefe", 46, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::BeetleShells], gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Das Tor von Pilzheim ist aus Pilzholz, und Pilzholz fault, seit das Myzel krank ist. Gestern habe ich den Daumen hineingedrückt. Bis zum Knöchel. Ich will es mit Chitin beschlagen, aber dafür brauche ich Platten, groß wie ein Tisch.\n\nSolche trägt nur ein Brutwächter. Zwei stehen bei den Brutkammern nordwestlich der Stadt, jeder so lang wie ein Fuhrwerk. Sie beißen nicht und sie stechen nicht. Sie legen sich auf einen drauf. Geht nicht allein hin.",
        summary: "Erlegt die 2 Brutwächter vor den Brutkammern nordwestlich von Pilzheim.",
        progress: "Bleibt in Bewegung. Wer bei denen stehen bleibt, liegt gleich darunter.",
        complete: "Seht Euch diese Platten an – da passt das halbe Tor unter eine einzige. Bis zum nächsten Mond steht Pilzheim hinter Chitin statt hinter Mulm. Und Ihr geht mir nicht ohne etwas Ordentliches aus der Werkstatt.",
        objs: &[Obj::Kill { enemies: &[BroodGuard], count: 2, label: "Brutwächter erlegt" }],
        area: area(-920.0, 610.0, 20.0),
        ..q(Q::BroodGuards, "Ein Tor aus Pilzholz", 46, Spore, Npc::Varn, Npc::Varn)
    },
    QuestDef {
        prereq: &[Q::AntHills], gold: 1400, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Wer füllt den Ameisen die schwarzen Säcke? Arbeiterinnen denken nicht. Sie tun, wonach ihre Königin riecht.\n\nTkirr kroch aus ihrem Bau, als das Geflecht darunter verdarb, und zieht seither ganz im Westen umher, den Leib schwarz gebläht, ihre Garde um sich. Wo sie rastet, säen die Hügel am nächsten Morgen Ruß. Erlegt sie, dann befiehlt es ihnen keiner mehr.",
        summary: "Erlegt Ameisenkönigin Tkirr ganz im Westen des Pilzschlunds.",
        progress: "Ihre Garde weicht ihr nicht von der Seite. Rechnet mit mehr Beinen, als Ihr zählen wollt.",
        complete: "Ich war bei den Hügeln, als es geschah. Die Arbeiterinnen blieben stehen, mitten im Lauf, und ließen die schwarzen Säcke einfach fallen. Ohne ihren Geruch wissen sie nicht mehr, wozu das Zeug gut sein soll. Gebt ihnen ein paar Tage, dann tragen sie wieder Sporen, aus denen etwas wächst.",
        objs: &[Obj::Kill { enemies: &[Xith], count: 1, label: "Ameisenkönigin Tkirr erlegt" }],
        area: area(-1010.0, 760.0, 18.0),
        ..q(Q::Xith, "Wonach die Hügel riechen", 46, Spore, Npc::Isel, Npc::Isel)
    },
    QuestDef {
        prereq: &[Q::SealsOfTheChasm, Q::MushroomGardens], story: true, gold: 5000, xp_mult: 1.3, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Chest]),
        text: "Der Splitter des Urfunkens im Schlamm hat den Pilzschlund warm gehalten, drei Generationen lang, ohne dass wir es wussten. Dann hat der Kult Mulsa darauf gesetzt. Jetzt verdirbt er, was er nährte. Sie frisst, was das Myzel ihr zuträgt, und was sie nicht verdaut, sickert durch den Schlund hinab – zu dem Fürsten, von dem die Kultisten schreien.\n\nSie liegt im Süden, wo der Boden zu Brei wird. Fliehen kann sie nicht; sie hat es nicht nötig. Ihre Brut und ihre Sporen kommen zu Euch. Nehmt Gefährten und mein Gegengift mit, und wartet nicht bis morgen.",
        summary: "Bezwingt Modermutter Mulsa im Schlamm südlich von Pilzheim.",
        progress: "Ich lege die Hand auf den Boden und spüre fast nichts mehr. Geht jetzt.",
        complete: "Der Boden ist warm. Fühlt selbst – nein, Ihr braucht es nicht, Ihr tragt den Grund dafür in der Hand. Isel hat den Splitter aus dem Schlamm gegraben; er lag unter ihr wie ein Ei, das nie schlüpfen durfte. Behaltet ihn. Das Myzel will ihn nicht zurück. Es will nur, dass er nie wieder in solche Obhut gerät.",
        objs: &[Obj::Kill { enemies: &[Ssylla], count: 1, label: "Mulsa bezwungen" }],
        area: area(-820.0, 1000.0, 22.0),
        ..q(Q::Ssylla, "Was unter ihr liegt", 46, Spore, Npc::Morwen, Npc::Morwen)
    },
    QuestDef {
        prereq: &[Q::Ssylla], story: true, gold: 500, xp_mult: 0.2,
        text: "Das Myzel reicht weiter, als man in Pilzheim ahnt. Seine feinsten Fäden enden im Norden unter dem Glashain, und von dort kommt seit Tagen ein Klirren zurück, als spränge etwas Großes ganz langsam entzwei. Der nächste Splitter liegt dort, da bin ich sicher.\n\nIn Glashall herrscht Prismenfürstin Seraphine. Sie empfängt keine Boten und schickt keine; Euch wird sie anhören müssen. Reitet nach Osten an Dampfhain vorbei, dann durch die alten Länder nordwärts bis Funkenwacht und von dort nach Westen über die nördliche Landbrücke.",
        summary: "Reist nach Norden in den Glashain und sprecht in Glashall mit Prismenfürstin Seraphine.",
        progress: "",
        complete: "Halt. Bleibt im Licht stehen, damit ich Euch sehe. … Ein Glutgeweckter also, und er trägt Splitter des Urfunkens am Gürtel wie andere ihr Messer. Kristallsänger Elias hat Euch angekündigt: Unsere Kristalle summen, seit Ihr Euch nähert. Glashall hat lange niemanden eingelassen. Für Euch steht das Tor offen.",
        objs: &[Obj::Talk { npc: Npc::Seraphine, label: "Mit Prismenfürstin Seraphine gesprochen" }],
        area: area(-778.0, -716.0, 12.0),
        ..q(Q::ToPrismenhall, "Ein Klirren im Geflecht", 46, Spore, Npc::Morwen, Npc::Seraphine)
    },
    // ==================================================================== Kristallhain (46–48)
    QuestDef {
        prereq: &[Q::ToPrismenhall], story: true, gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Mit der Glut im Leib seht Ihr vielleicht, was meinen Wachen entgeht: Prismenwölfe. Ihr Fell bricht das Licht, und im Gegenlicht ist so ein Tier bloß ein Flimmern über dem Boden.\n\nFrüher hielten sie sich an die Herden. Seit der Hain unruhig klingt, ziehen sie im Südosten bis an die Straße und reißen, was auf zwei Beinen geht. Acht will ich tot wissen, bevor der nächste Wagen fährt.",
        summary: "Tötet 8 Prismenwölfe an der Straße südöstlich von Glashall.",
        progress: "Traut keinem Flimmern, das gegen den Wind läuft.",
        complete: "Acht Felle, und die Straße im Südosten gehört wieder uns. Ich lobe selten, also merkt es Euch. Geht zu Elias, dem Kristallsänger – er hört seit Wochen etwas im Hain, das ihm den Schlaf nimmt, und ich fange an, ihm zu glauben.",
        objs: &[Obj::Kill { enemies: &[PrismWolf], count: 8, label: "Prismenwölfe erlegt" }],
        area: area(-700.0, -600.0, 35.0),
        ..q(Q::PrismWolves, "Zähne im Gegenlicht", 46, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Chest]),
        text: "Seit die Glut abgesackt ist, zieht meine Esse schlecht. Für Facettenstahl reicht bloße Hitze ohnehin nicht – der will beim Schleifen einen Ton hören, sonst reißt er. Den Ton gibt ein Resonanzkern, und den haben nur die Facettengolems südwestlich der Stadt, mitten im Brustkasten.\n\nFünf Golems müsst Ihr fällen, vier heile Kerne brauche ich. Klopft dagegen: Summt er, taugt er. Schweigt er, lasst ihn liegen.",
        summary: "Fällt 5 Facettengolems südwestlich von Glashall und holt Dorian 4 Resonanzkerne.",
        progress: "Haut auf die Glieder, nicht auf die Brust. Ein gesprungener Kern ist bloß ein Stein.",
        complete: "Vier Stück, und jeder summt, dass mir die Zähne mitschwingen. Damit bekommt die Esse wieder Arbeit, die den Namen verdient. Seht Euch an der Werkbank um und nehmt, was Euch passt.",
        objs: &[
            Obj::Kill { enemies: &[CrystalGolem], count: 5, label: "Facettengolems gefällt" },
            Obj::Collect { key: "q_rescore", name: "Resonanzkern", glyph: Glyph::Gem, count: 4, from: &[CrystalGolem], chance: 0.55 },
        ],
        area: area(-880.0, -640.0, 30.0),
        ..q(Q::ResonanceCores, "Was im Golem summt", 46, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 800, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Früher wuchs Wein an unseren Südhängen. Dann sackte die Glut ab, die Reben erfroren, und seither schenkt das ‚Gebrochene Licht‘ aus, was der Hain noch hergibt: Glasnektar. Die Schrillflügler nordöstlich der Stadt tragen ihn in ihre Waben, süß genug, dass man einen Abend lang die Asche vergisst.\n\nSechs Waben brauche ich, sonst sitzt mir die Stube auf dem Trockenen. Wo ein Flügler sticht, bleibt Glas in der Haut.",
        summary: "Holt Rosalind 6 Waben Glasnektar von den Schrillflüglern nordöstlich von Glashall.",
        progress: "Folgt dem Sirren. Wo es am lautesten ist, hängen die Waben.",
        complete: "Sechs Waben, und keine angebrochen! Heute Abend wird ausgeschenkt, bis der Letzte singt. Greift zu, Glutgeweckter – wer mir die Stube füllt, geht nicht mit leeren Händen.",
        objs: &[Obj::Collect { key: "q_glassnectar", name: "Wabe Glasnektar", glyph: Glyph::Drop, count: 6, from: &[GlassWasp], chance: 0.6 }],
        area: area(-680.0, -820.0, 30.0),
        ..q(Q::GlassNectar, "Süßes gegen die Asche", 46, Crystal, Npc::Rosalind, Npc::Rosalind)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Leiser, bitte. Ich horche. Der Hain summt, seit es ihn gibt, denn tief im Fels brummt die Weltenglut, und jeder Kristall hier oben trägt ihren Ton weiter. An diesem Ton hängt unser Land; ohne ihn lägen wir längst im Meer.\n\nSeit dem letzten Vollmond liegt etwas darunter. Ein Zug nach unten, als sänge jemand die Glut zu sich. Brecht mir im Splittertal nordwestlich der Stadt sechs singende Splitter ab und stellt dort an zwei Stellen meine Klanggläser auf. Was mein Ohr nicht fasst, fangen sie.",
        summary: "Brecht im Splittertal nordwestlich von Glashall 6 singende Splitter ab und stellt 2 Klanggläser auf.",
        progress: "Tragt die Gläser wie rohe Eier. Sie verzeihen weniger als ich.",
        complete: "Da steht es, in Glas geritzt: Der Unterton kommt von Norden, vom Rand des Hains – aus Sirilith selbst, der Kristallmutter, die uns immer gestimmt hat. Und in Euren Splittern sitzt Ruß. Jemand hat ihr das beigebracht. Die Strahlenweber, fürchte ich. Sagt es der Fürstin schonend.",
        objs: &[
            Obj::Gather { node: NodeKind::ResonantShard, count: 6, label: "Singende Splitter abgeschlagen" },
            Obj::Use { x: -940.0, z: -760.0, verb: "Klangglas aufstellen", label: "Erstes Klangglas aufgestellt", look: SpotLook::GlassPlinth },
            Obj::Use { x: -870.0, z: -815.0, verb: "Klangglas aufstellen", label: "Zweites Klangglas aufgestellt", look: SpotLook::GlassPlinth },
        ],
        area: area(-905.0, -785.0, 35.0),
        ..q(Q::FalseSong, "Der Unterton", 47, Crystal, Npc::Elias, Npc::Elias)
    },
    QuestDef {
        prereq: &[Q::FalseSong, Q::PrismWolves], story: true, gold: 1000, xp_mult: 0.45, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Die Strahlenweber also. Seit Glashall steht, lenken sie das Licht in unsere Gärten, damit überhaupt etwas wächst. Ich habe ihnen vertraut wie meinem Schwertarm.\n\nNun hocken sie im Splittertal und bündeln das Licht nach unten, in den Fels, der Glut hinterher. Elias nennt es ein Lied. Ich nenne es Eidbruch. Sechs von ihnen sollen fallen, und drei ihrer Prismenfoki will ich in der Hand halten. Ich will sehen, wem sie dienen.",
        summary: "Tötet 6 Strahlenweber im Splittertal und nehmt ihnen 3 Prismenfoki ab.",
        progress: "Lasst Euch auf kein Gespräch ein. Reden konnten sie schon immer.",
        complete: "Seht her: in jeden Fokus eingeschliffen eine Hand, schwarz, mit glühendem Teller. Der Rußkult, in meiner Stadt, in meinem Licht. Man hat ihnen wohl versprochen, die Glut kehre heim, wenn man ihr nur folgt. Wer ihr folgt, verrußt. Mehr ist da nicht.",
        objs: &[
            Obj::Kill { enemies: &[PrismWeaver], count: 6, label: "Strahlenweber getötet" },
            Obj::Collect { key: "q_prismfocus", name: "Prismenfokus", glyph: Glyph::Orb, count: 3, from: &[PrismWeaver], chance: 0.5 },
        ],
        area: area(-920.0, -800.0, 30.0),
        ..q(Q::PrismWeavers, "Eidbruch im Splittertal", 47, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToPrismenhall], gold: 900, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Legs, Slot::Hands]),
        text: "Seit unsere Hänge kahl sind, hole ich das Korn für Glashall von weit her, und der Weg führt durch die Klingenden Haine nordöstlich der Stadt. Dort haben Lüsterweberinnen ihre Fäden quer über die Fahrspur gezogen. Dünn wie Haar, hart wie Draht.\n\nVorgestern hat mir einer ein Rad zerschnitten, sauber wie ein Brotmesser. Holt sechs von den Biestern aus den Bäumen, dann wage ich die Fuhre wieder.",
        summary: "Tötet 6 Lüsterweberinnen in den Klingenden Hainen nordöstlich von Glashall.",
        progress: "Werft Asche vor Euch in die Luft. Wo sie hängen bleibt, ist ein Faden.",
        complete: "Sechs weniger! Dann spanne ich morgen früh an, und Glashall bekommt sein Korn. Nehmt das für Eure Mühe – und falls Ihr einmal fahren wollt statt laufen, wisst Ihr, wo mein Wagen steht.",
        objs: &[Obj::Kill { enemies: &[GlassWeaver], count: 6, label: "Lüsterweberinnen erlegt" }],
        area: area(-700.0, -905.0, 30.0),
        ..q(Q::WebsOnTheRoad, "Fäden über der Fahrspur", 47, Crystal, Npc::Mila, Npc::Mila)
    },
    QuestDef {
        prereq: &[Q::FalseSong], gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "In den Klingenden Hainen stehen die Ruinen des ersten Chors. Die Alten haben dort Mauern gesetzt, die den Ton der Glut sammeln, lange bevor jemand an Glashall dachte. Stimme ich meine Gläser an diesem Ort, kann ich den alten Ton gegen den Unterton halten – eine Weile.\n\nNur lockt reiner Klang alles an, was im Hain Flügel oder Fäden hat. Schrillflügler, Lüsterweberinnen, sie kommen, sobald ich ansetze. Ich singe, und Ihr sorgt dafür, dass mich dabei nichts sticht.",
        summary: "Verteidigt die Ruinen des ersten Chors nordöstlich von Glashall über 3 Wellen, solange Elias singt.",
        progress: "Nicht unterbrechen. Wenn ich absetze, fange ich von vorn an.",
        complete: "Er trägt. Spürt Ihr es in den Sohlen? Der Boden hat aufgehört zu ziehen. Gegen Sirilith reicht meine Stimme nicht lange, aber sie verschafft Euch den Weg nach Norden – nutzt ihn.",
        objs: &[Obj::Defend { x: -740.0, z: -860.0, radius: 14.0, foes: &[GlassWasp, GlassWeaver], waves: 3, label: "Die Ruinen des Chors gehalten", guard: Guarded::SandmarkRuins }],
        area: area(-740.0, -860.0, 24.0),
        ..q(Q::ChoirOfRuins, "Gegenstimme", 47, Crystal, Npc::Elias, Npc::Elias)
    },
    QuestDef {
        prereq: &[Q::ResonanceCores], gold: 950, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Shoulders, Slot::Chest, Slot::OffHand]),
        text: "Beim Hort der Kristallmutter, südwestlich der Stadt, schlüpft dieses Jahr mehr als sonst. Glaswyrmlinge, kaum länger als mein Arm, und sie speien Scherben. Einer meiner Gesellen sieht seither nur noch auf dem linken Auge.\n\nFrüher hielt die Mutter ihre Brut selbst kurz. Jetzt hört sie auf anderes. Wachsen die Kleinen mit dem Unterton im Ohr heran, haben wir bald ein Dutzend von ihrer Sorte. Sechs müssen weg.",
        summary: "Tötet 6 Glaswyrmlinge am Hort der Kristallmutter südwestlich von Glashall.",
        progress: "Kopf runter, wenn sie Luft holen. Danach kommt der Scherbenregen.",
        complete: "Sechs, und beide Augen noch im Kopf – mehr kann man nicht verlangen. Die Scherben klopfe ich Euch aus dem Harnisch. Sucht Euch derweil etwas vom Brett aus.",
        objs: &[Obj::Kill { enemies: &[CrystalWyrmling], count: 6, label: "Glaswyrmlinge erlegt" }],
        area: area(-1000.0, -680.0, 25.0),
        ..q(Q::WyrmlingsOfTheHort, "Scherbenatem", 47, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::PrismWeavers], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Shoulders]),
        text: "Bevor Ihr kamt, habe ich es auf meine Art versucht. Ein Trupp Ritter zog nach Norden, um Sirilith zur Vernunft zu rufen. Heimgekehrt ist keiner.\n\nDrei stehen noch am Weg zum Abgrund. Der Unterton ist durch sie hindurchgegangen; sie sind Glas bis ins Mark und schlagen nach jedem, der vorbei will. Ich habe sie ausgebildet, Glutgeweckter. Verlangt nicht, dass ich sie auch fälle. Tut Ihr es, und tut es rasch.",
        summary: "Gebt 3 Schliffrittern im Norden des Glashains, am Weg zum Abgrund, ihre Ruhe.",
        progress: "Ihre rechte Seite decken sie schlecht. Das habe ich ihnen nie austreiben können.",
        complete: "Alle drei. … Gut. Ihre Schilde kommen in die Halle, und wer fragt, hört, dass sie auf Wache gefallen sind. Das ist nicht einmal gelogen. Zwischen Euch und der Kristallmutter steht jetzt niemand mehr.",
        objs: &[Obj::Kill { enemies: &[PrismKnight], count: 3, label: "Schliffritter erlöst" }],
        area: area(-850.0, -960.0, 22.0),
        ..q(Q::FallenKnights, "Wache am Abgrund", 48, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::PrismWolves], gold: 1500, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Im Westen, bei den Höhlen der Prismenwölfe, lebt ein alter Löwe mit einer Mähne aus blankem Diamant. Die Fallensteller nennen ihn Funkelmähne und haben ihm stets ein Stück Beute liegen lassen.\n\nSeit der Hain schief klingt, lässt er die Wölfe in Frieden und holt sich die Fallensteller. Wer bringt uns dann noch Fleisch? Legt ihn um. Die Mähne nehme ich – so etwas lässt man nicht im Dreck liegen.",
        summary: "Tötet Funkelmähne im Westen des Glashains, bei den Höhlen der Prismenwölfe.",
        progress: "Lasst ihn nicht an Euch entlangstreifen. Die Mähne geht durch Kettenzeug.",
        complete: "Bei meiner Esse, was für ein Stück. Jede Strähne härter als alles, was je auf meinem Amboss lag. Die Fallensteller können wieder hinaus, und Ihr bekommt Euren Teil, wie es sich gehört.",
        objs: &[Obj::Kill { enemies: &[Diamondmane], count: 1, label: "Funkelmähne erlegt" }],
        area: area(-1010.0, -820.0, 18.0),
        ..q(Q::Diamondmane, "Funkelmähne", 48, Crystal, Npc::Dorian, Npc::Dorian)
    },
    QuestDef {
        prereq: &[Q::FallenKnights, Q::ChoirOfRuins], story: true, gold: 5500, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Sirilith ist älter als Glashall. Als dieses Land beim Absacken der Glut abbrach, hielt ihr Summen es in der Schwebe, und jeder Kristall im Hain ist nach ihr gestimmt. Unter ihr liegt einer der großen Splitter des Urfunkens. Er hat sie gewärmt. Jetzt verdirbt er sie, weil andere ihr vorsingen.\n\nSie ruht im Norden, am Rand, wo der Hain abbricht. Ihr Atem ist gebündeltes Licht; er sengt und schneidet zugleich. Elias hält den Boden, solange seine Stimme reicht. Macht dem Unterton ein Ende, Glutgeweckter – und holt den Splitter, ehe der Kult ihn holt.",
        summary: "Besiegt Kristallmutter Sirilith im Norden des Glashains, wo der Hain am Abgrund abbricht.",
        progress: "Je weiter nördlich, desto stärker zieht es in den Zähnen. Dann seid Ihr richtig.",
        complete: "Still. … Und jetzt: ein einziger Ton, der alte. Elias steht auf der Mauer und heult wie ein Kind, und ich lasse ihn. Der Splitter gehört in Eure Hände, nicht in meine Schatzkammer – der vierte der großen, die Ihr aus den Splitterlanden tragt. Einer fehlt noch.",
        objs: &[Obj::Kill { enemies: &[Aurelith], count: 1, label: "Sirilith besiegt" }],
        area: area(-800.0, -1000.0, 22.0),
        ..q(Q::Aurelith, "Das Ende des Untertons", 48, Crystal, Npc::Seraphine, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::Aurelith], story: true, gold: 550, xp_mult: 0.2,
        text: "Den letzten der großen Splitter findet Ihr nicht bei uns. Elias hat den Unterton verfolgt: Er endet in der Sternenöde, östlich des Rauchmoors. Dort ist das Land in lauter kleine Inseln zerfallen, und nachts fällt auf sie herab, was die Glut durch den gerissenen Himmel verloren hat.\n\nEine hält dort noch Wacht: Sternenwächterin Aurelia am Sternensteg. Reitet nach Rauchfurt im Moor und von dort ostwärts über den Pfad aus Lichtstein. Bleibt in seiner Mitte. Was da in der Tiefe glimmt, ist keine Laterne, und es zieht.",
        summary: "Reist über Rauchfurt ostwärts in die Sternenöde und meldet Euch am Sternensteg bei Aurelia.",
        progress: "",
        complete: "Seraphine hat einen Boten vorausgeschickt, ihren ersten seit Jahren, aber ich hätte Euch auch so erkannt: Die Splitter, die Ihr tragt, lassen meine Lampen flackern. Sie spüren den letzten. Tretet ein, Glutgeweckter. Der Sternensteg ist das letzte feste Stück Land vor dem Thron.",
        objs: &[Obj::Talk { npc: Npc::Aurelia, label: "Mit Sternenwächterin Aurelia gesprochen" }],
        area: area(905.0, 20.0, 12.0),
        ..q(Q::ToSternenanker, "Das letzte der Splitterlande", 48, Crystal, Npc::Seraphine, Npc::Aurelia)
    },
    // ==================================================================== Astralweite (48–50)
    QuestDef {
        prereq: &[Q::ToSternenanker], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Unter unseren Inseln geht es hinab bis dorthin, wo jetzt die Glut liegt. Was hier über den Rand stürzt, fällt lange – und manches kommt wieder herauf. Wir nennen sie Aschenschemen: Rußschatten von Tieren und Menschen, ausgebrannt bis auf den Umriss.\n\nAm Ufer des Rauchmoors, nördlich vom Anfang des Lichtpfads, steigen sie Nacht für Nacht an Land und tasten sich auf den Pfad zu. Vertreibt acht von ihnen, ehe sie ihn erreichen.",
        summary: "Vertreibt 8 Aschenschemen am Ufer des Rauchmoors, nördlich vom Anfang des Lichtpfads.",
        progress: "Manche tragen noch ein Gesicht. Seht nicht zu genau hin.",
        complete: "Acht Umrisse weniger am Ufer. Meine Späher sagen, einer trug noch die Mütze eines Fährmanns aus Rauchfurt. So endet, was der Glut nachfällt: Sie nimmt die Wärme und schickt den Rest zurück. Darum halten wir jede Insel, auch die kleinste.",
        objs: &[Obj::Kill { enemies: &[VoidShade], count: 8, label: "Aschenschemen vertrieben" }],
        area: area(708.0, -150.0, 25.0),
        ..q(Q::EdgeOfTheVoid, "Was wieder heraufkommt", 48, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 950, xp_mult: 0.35, reward: Reward::Choice(&[Slot::Feet, Slot::Shoulders, Slot::Hands]),
        text: "Alles, was der Sternensteg isst, kommt mit meinen Lichtwagen über die Brücken aus Lichtstein. Seit ein paar Wochen hängen Schweifquallen über dem Moorufer südlich des Pfads, und dreht der Wind, treiben sie mitten in die Fahrbahn.\n\nStreift ein Wagen so ein Ding, gibt es einen Schlag, und das war es. Zwei Fuhren liegen schon unten. Holt sechs Quallen herunter, bevor ich die dritte verliere.",
        summary: "Tötet 6 Schweifquallen über dem Moorufer südlich des Lichtpfads.",
        progress: "Nicht anfassen, auch die toten nicht. Fragt meinen Beifahrer.",
        complete: "Sechs weniger, und über dem Ufer ist die Luft wieder rein! Heute Abend rollt die Mehlfuhre. Nehmt das hier – und wenn Ihr einmal schnell wohin müsst, steigt bei mir auf.",
        objs: &[Obj::Kill { enemies: &[AstralJelly], count: 6, label: "Schweifquallen erlegt" }],
        area: area(705.0, 120.0, 22.0),
        ..q(Q::JelliesOnThePath, "Freie Fahrbahn", 48, Astral, Npc::Vela, Npc::Vela)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 850, xp_mult: 0.3, reward: Reward::Potions(8),
        text: "Hier draußen will kein Docht brennen. Die Glut liegt zu tief, sagt Quill, da fehlt der Flamme der Zug. Also sitzen meine Gäste im Finstern und starren in ihre Becher, und davon wird keiner fröhlicher.\n\nWas hält, ist Quallenlicht. Ein Klecks in einem Glas, zugestöpselt, leuchtet sieben Tage. Die Schweifquallen stehen dicht über dem Nebelwirbel, der Insel nördlich von hier. Fünf Portionen brauche ich. Nehmt etwas mit, das dicht schließt.",
        summary: "Holt Orion 5 Portionen Quallenlicht von den Schweifquallen auf dem Nebelwirbel im Norden.",
        progress: "Wenn Eure Finger leuchten, habt Ihr gekleckert. Das vergeht in ein paar Tagen.",
        complete: "Fünf Portionen! Das gibt eine Lampe für jeden Tisch und eine über der Tür. Wer sein Gegenüber sieht, redet auch wieder. Nehmt Euch etwas mit auf den Weg – draußen leuchtet Euch keiner.",
        objs: &[Obj::Collect { key: "q_jellylight", name: "Quallenlicht", glyph: Glyph::Orb, count: 5, from: &[AstralJelly], chance: 0.6 }],
        area: area(870.0, -170.0, 20.0),
        ..q(Q::JellyLight, "Lampen für die Schankstube", 48, Astral, Npc::Orion, Npc::Orion)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Shoulders]),
        text: "Wisst Ihr, was hier nachts herunterkommt? Funken der Weltenglut, die durch den gerissenen Himmel hinaus sind und draußen erkalten. Für mich ist es das beste Erz, das je auf einem Amboss lag, und im Spiegelgarten im Südosten liegt es einfach im Gras.\n\nNur wärmen sich dort Gestirnlöwen an den Brocken. Hebt mir fünf Sternensplitter auf und erlegt vier Löwen, sonst komme ich nie wieder an Nachschub.",
        summary: "Hebt im Spiegelgarten im Südosten 5 Sternensplitter auf und erlegt 4 Gestirnlöwen.",
        progress: "Was still liegt und glimmt, ist Erz. Was glimmt und knurrt, nicht.",
        complete: "Fünf Brocken, innen noch handwarm. Hört Ihr, wie das unter dem Hammer klingt? Das will Klinge werden. Bis ich so weit bin, nehmt etwas von der Wand – ist alles aus demselben Zeug.",
        objs: &[
            Obj::Gather { node: NodeKind::StarFragment, count: 5, label: "Sternensplitter aufgehoben" },
            Obj::Kill { enemies: &[StarLion], count: 4, label: "Gestirnlöwen erlegt" },
        ],
        area: area(995.0, 160.0, 22.0),
        ..q(Q::StarMetal, "Erkaltete Funken", 49, Astral, Npc::Castor, Npc::Castor)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker], story: true, gold: 1000, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Head, Slot::Neck, Slot::OffHand]),
        text: "Ah, der Glutgeweckte! Ihr kommt wie gerufen. Südwestlich von hier liegt eine Insel, der Zeitenbruch. Die Glut knetet dort den Fels so heftig, dass selbst die Stunden nicht heil bleiben: Im Gras liegen Zeitsplitter, glimmende Bröckchen von Augenblicken. Wer einen aufhebt, sieht, was hier geschehen ist. Oder noch geschieht, da streite ich mit mir selbst.\n\nBergt mir drei davon. Ein Hinweis am Rande: Aus den Splittern steigt mitunter ein Echo. Es wird Euch für einen alten Bekannten halten. Es irrt sich, und es ist nicht freundlich.",
        summary: "Bergt auf dem Zeitenbruch im Südwesten 3 Zeitsplitter und besiegt das Echo, das ihnen entsteigt.",
        progress: "Was Ihr in den Splittern seht, sieht manchmal zurück. Nicht winken.",
        complete: "Drei Augenblicke, sehr schön. Erstens: ein König, der mit bloßen Händen in die Glut greift. Zweitens: derselbe König, brennend, und das Land bricht unter ihm weg. Drittens … Ihr, vor einem Thron. Das Dritte ist noch nicht geschehen. Ich schreibe trotzdem schon einmal mit.",
        objs: &[
            Obj::Use { x: 838.0, z: 188.0, verb: "Zeitsplitter bergen", label: "Erster Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 862.0, z: 200.0, verb: "Zeitsplitter bergen", label: "Zweiter Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Use { x: 846.0, z: 218.0, verb: "Zeitsplitter bergen", label: "Dritter Zeitsplitter geborgen", look: SpotLook::FallenSpark },
            Obj::Hunt { en: VoidShade, name: "Das Echo eines Stegwächters", x: 850.0, z: 202.0, label: "Das Echo bezwungen" },
        ],
        area: area(850.0, 202.0, 22.0),
        ..q(Q::TimeRift, "Gestern im Gras", 48, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::EdgeOfTheVoid, Q::TimeRift], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Auf der Insel im Süden steht der Totenbrunnen. Er ist älter als jede Mauer hier. Früher ließ man die Toten darin hinab, damit die Glut sie zur Ruhe bettet. Heute sieht man durch seinen Schacht bis auf den Grund der Welt.\n\nNehmt dieses Sternenlicht und lasst es hinab. In seinem Schein erkennen wir, was sich dort unten zusammenzieht. Aber ein Licht in der Tiefe bleibt nicht unbemerkt. Es wird etwas heraufkommen, und dann müsst Ihr den Brunnen halten.",
        summary: "Lasst das Sternenlicht in den Totenbrunnen im Süden hinab und verteidigt ihn über 3 Wellen.",
        progress: "Beugt Euch nicht über den Rand. Der Schacht hat einen Sog.",
        complete: "Ich habe es im Schein gesehen, so wie Ihr. Die Glut fließt nach Norden, zur höchsten Insel, und dort sitzt auf einem Thron ein halbfertiger Leib: der Aschenfürst, der sich aus ihr neu schmiedet. Den letzten der großen Splitter hat er seinem Wächter gegeben – Quorbul. Solange der ihn hält, wächst der Leib.",
        objs: &[
            Obj::Use { x: 893.0, z: 346.0, verb: "Sternenlicht hinablassen", label: "Sternenlicht hinabgelassen", look: SpotLook::AncientWell },
            Obj::Defend { x: 915.0, z: 332.0, radius: 14.0, foes: &[VoidShade, VoidCaller], waves: 3, label: "Totenbrunnen gehalten", guard: Guarded::SandmarkRuins },
        ],
        area: area(893.0, 346.0, 20.0),
        ..q(Q::SoulWell, "Ein Licht am Seil", 49, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::SoulWell], story: true, gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Ring, Slot::Neck, Slot::Trinket]),
        text: "Hochinteressant und sehr unerfreulich: Auf dem Sternensturz im Norden – der Insel, auf die das meiste herabfällt – stehen Tiefenrufer. Leute vom Rußkult, so verrußt, dass kaum noch jemand in ihnen wohnt. Sie locken Aschenaale aus der Tiefe und werfen ihnen Sternenstaub hin wie Hühnern das Korn.\n\nMacht dem ein Ende und hebt mir dort drei Sternensplitter auf. Der Fürst lässt die Funken nicht zufällig auf diese Insel fallen. Ich will wissen, wozu er sie braucht, bevor er fertig ist.",
        summary: "Tötet auf dem Sternensturz im Norden 2 Tiefenrufer und 6 Aschenaale und hebt 3 Sternensplitter auf.",
        progress: "Die Aale gehen auf alles Warme. Ihr seid derzeit das Wärmste auf der Insel.",
        complete: "Kalt bis ins Innere, alle drei. Jemand hat die Glut herausgezogen, ehe sie aufschlugen, und was bleibt, ist Metall für einen Leib. Er schmiedet sich aus Sternen, versteht Ihr? Die Rufer haben ihm dafür eine Esse gerichtet: auf der Tiefen Kanzel im Nordosten, wo Quorbul den letzten Splitter umklammert.",
        objs: &[
            Obj::Kill { enemies: &[VoidCaller], count: 2, label: "Tiefenrufer getötet" },
            Obj::Kill { enemies: &[VoidEel], count: 6, label: "Aschenaale getötet" },
            Obj::Gather { node: NodeKind::StarFragment, count: 3, label: "Sternensplitter aufgehoben" },
        ],
        area: area(885.0, -330.0, 20.0),
        ..q(Q::StarFall, "Kalte Ernte", 49, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::StarMetal], gold: 1100, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Head, Slot::Trinket]),
        text: "Östlich vom Steg steht die Kometenklippe über dem Abgrund. Vor einigen Wochen kam dort ein Brocken herunter und er blieb nicht liegen. Was aufstand, nennen wir den Meteorkoloss, und um seine Beine streichen Aschenwyrmlinge wie eine Meute.\n\nDie Meute reißt mir die Erzsucher vom Pfad, und in dem Koloss steckt ein Kern, für den ich meinen Amboss hergäbe. Fällt ihn und fünf seiner Wyrmlinge.",
        summary: "Fällt auf der Kometenklippe östlich des Sternenstegs den Meteorkoloss und 5 Aschenwyrmlinge.",
        progress: "Bleibt in Bewegung. Wo seine Faust landet, wächst lange kein Gras.",
        complete: "Da ist er, der Kern – schwer wie ein Mühlstein und warm wie frisches Brot. So etwas schmiedet man einmal im Leben. Die Erzsucher können wieder hinaus, und Ihr sucht Euch aus, was Ihr brauchen könnt.",
        objs: &[
            Obj::Kill { enemies: &[CometColossus], count: 1, label: "Meteorkoloss gefällt" },
            Obj::Kill { enemies: &[VoidWyrmling], count: 5, label: "Aschenwyrmlinge gefällt" },
        ],
        area: area(1020.0, 30.0, 16.0),
        ..q(Q::CometCliff, "Der Kern des Kolosses", 49, Astral, Npc::Castor, Npc::Castor)
    },
    QuestDef {
        prereq: &[Q::TimeRift], gold: 1600, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, min_level: 48, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Trinket]),
        text: "Über dem Spiegelgarten im Südosten treibt Syluun, die Uralte Qualle. Stimmen die Bücher, hing sie schon dort, als das Land noch ganz war – und sah zu, wie es vor drei Generationen abbrach.\n\nQuallen behalten, was sie sehen, im eigenen Leuchten. Ich brauche dieses Leuchten, denn wer weiß, wie etwas zerbrach, weiß vielleicht, wie man es flickt. Freiwillig gibt sie es nicht her. Ich habe höflich gefragt. Mein Hut hat jetzt ein Loch.",
        summary: "Besiegt Syluun, die Uralte Qualle, über dem Spiegelgarten im Südosten.",
        progress: "Ihr Leuchten schlägt in Ringen aus. Seht Ihr einen kommen, ist es fast zu spät.",
        complete: "Seht in das Glas. Ein Land ohne Kante, Felder bis an den Horizont, Rauch aus hundert Schornsteinen. So lag Ascharon da, als die Glut noch an ihrem Platz war. Ich zeichne es ab, Strich für Strich. Habt Dank – das war einen Hut wert.",
        objs: &[Obj::Kill { enemies: &[Ylith], count: 1, label: "Syluun besiegt" }],
        area: area(1000.0, 172.0, 18.0),
        ..q(Q::Ylith, "Was Syluun gesehen hat", 50, Astral, Npc::Quill, Npc::Quill)
    },
    QuestDef {
        prereq: &[Q::StarFall], story: true, gold: 6000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Quorbul, der Nachtkrake, hängt unter der Tiefen Kanzel im Nordosten. Sein halber Leib steckt im Fels der Insel, der Rest baumelt über der Tiefe, und in seinen Armen liegt der letzte der großen Splitter. Durch ihn zieht der Fürst die Wärme aus unseren Inseln. Der Steg sackt jede Woche um eine Handbreit.\n\nDie Arme langen über den Rand der Kanzel und holen, was dort steht. Wen sie hinabnehmen, den sehen wir nur als Schemen wieder. Geht nicht allein, und spart Euch nichts auf. Bringt mir den Splitter.",
        summary: "Besiegt Quorbul, den Nachtkraken, auf der Tiefen Kanzel im Nordosten.",
        progress: "Er hat die Arme schon über den Rand gelegt. Er rechnet mit Euch.",
        complete: "Das ist er. Legt die anderen dazu – seht, wie sie zueinander rücken, als hätten sie sich vermisst. Der Steg steht still, zum ersten Mal, seit ich hier Wache halte. Die Inseln sinken nicht mehr.\n\nNur wird man es am Thron gemerkt haben. Einem Schmied, dem man das Feuer nimmt, bleibt immer noch der Hammer.",
        objs: &[Obj::Kill { enemies: &[Vorathul], count: 1, label: "Quorbul besiegt" }],
        area: area(1012.0, -112.0, 22.0),
        ..q(Q::Vorathul, "Der Griff um den letzten Splitter", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::Vorathul], story: true, gold: 1200, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Hands]),
        text: "Auf der höchsten Insel im Norden, vor dem Thron des Aschenfürsten, stehen Aschengardisten. Es sind meine Leute. Als die ersten Funken auf jene Insel fielen, stiegen sie hinauf, um nachzusehen, und der Fürst hat sie behalten. Nun stehen sie in meinem Blau dort oben, Ruß bis unter die Helme, und bewachen ihn so treu wie einst den Steg.\n\nSolange sie den Aufgang sperren, weiß ich nicht, wie nah man ihm kommt. Schlagt fünf von ihnen nieder. Fragt nicht, ob es mir leichtfällt.",
        summary: "Tötet 5 Aschengardisten vor dem Thron des Aschenfürsten auf der höchsten Insel im Norden.",
        progress: "Sie halten die Linie, wie ich es sie gelehrt habe. Kommt von der Flanke.",
        complete: "Fünf Namen, und zu jedem könnte ich Euch sagen, wie er seinen Tee trank. … Lassen wir das. Der Aufgang ist offen bis an den Fuß des Throns. Was dahinter kommt, geht keiner mehr allein an.",
        objs: &[Obj::Kill { enemies: &[StarGuard], count: 5, label: "Aschengardisten getötet" }],
        area: area(1005.0, -298.0, 20.0),
        ..q(Q::ThroneGuard, "In meinen Farben", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    QuestDef {
        prereq: &[Q::ThroneGuard], story: true, gold: 2000, xp_mult: 0.45, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "Der Aufgang ist offen. Steigt hinauf bis an den Fuß des Throns und seht nach, wie weit er ist. Mehr nicht. Kein Schritt auf die Stufen, kein Wort, kein Schwertstreich.\n\nIch muss wissen, wie viel von dem Leib schon steht. Dort oben sitzt kein Hüter, der an einem Splitter zerbrochen ist wie die anderen. Es ist der Mann, der die Glut zum Absacken brachte, und er schmiedet seit drei Generationen an sich. Den stellt man nicht allein, sondern mit allem, was die Splitterwacht aufbringt.",
        summary: "Steigt bis zum Fuß des Throns des Aschenfürsten hinauf und berichtet Aurelia.",
        progress: "Eure Hände sind nicht ruhig. Meine wären es auch nicht.",
        complete: "Sternenmetall bis zur Brust, und darin glimmt es schon? Dann ist er fast fertig. Aber Ihr habt hingesehen und seid wieder heruntergekommen – das hat vor Euch keiner getan.\n\nHört zu. Wolkenhorst, Kesselwacht, Pilzheim, Glashall und der Sternensteg stehen jetzt als Splitterwacht zusammen und schicken ihre Besten. Sind sie da, gehen wir hinauf und zerschlagen diesen Leib, ehe er aufsteht. Bis dahin braucht jede Insel Euch, Tag für Tag.",
        objs: &[Obj::Explore { x: 975.0, z: -292.0, radius: 14.0, label: "Fuß des Throns erreicht" }],
        area: area(975.0, -292.0, 16.0),
        ..q(Q::BeforeTheThrone, "Der Leib auf dem Thron", 50, Astral, Npc::Aurelia, Npc::Aurelia)
    },
    // ==================================================================== Gezeitengrund (50–53)
    QuestDef {
        prereq: &[Q::BeforeTheThrone], story: true, gold: 600, xp_mult: 0.25,
        text: "Die großen Splitter sind beisammen, und der Leib auf dem Thron ist zerschlagen. Seither regt sich die Glut. Zum ersten Mal seit drei Generationen steigt sie – und im Westen, weit hinter der Brandküste, hebt sich mit ihr der Meeresgrund. Dort liegt die Dämmermark: drei Inseln, durch Dämme verbunden, und über ihnen wird es nie ganz Tag.\n\nIch fürchte, ich kenne das Land, das zwischen ihnen auftaucht. Es ist einst mit dem Fürsten versunken. Am ersten Damm liegt Flutwacht. Reitet von Brandhafen westwärts über den Seufzerdamm zu Hafenmeisterin Maris. Sie sucht jeden, der eine Waffe führt, und Euren Namen kennt sie bereits.",
        summary: "Reitet von Brandhafen westwärts über den Seufzerdamm nach Flutwacht zu Hafenmeisterin Maris.",
        progress: "",
        complete: "Der Glutgeweckte, von dem Aurelia schreibt? Ihr sollt am Fuß seines Throns gestanden haben. Dann wisst Ihr, wessen Land hier aus dem Wasser steigt – samt denen, die darin ertrunken sind. Flutwacht kann Euch brauchen. Kommt herein, solange die Flut es zulässt.",
        objs: &[Obj::Talk { npc: Npc::Maris, label: "Mit Hafenmeisterin Maris gesprochen" }],
        area: area(-878.0, -58.0, 12.0),
        ..q(Q::ToPerlwacht, "Land, das wieder auftaucht", 50, Astral, Npc::Aurelia, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1100, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Seit der Meeresgrund sich hebt, kriecht herauf, was in der Tiefe gut aufgehoben war. Am Seufzerdamm, östlich der Stadt, sitzen jetzt Gehäusekolosse – Krebse, die sich halbe Schiffsrümpfe als Haus auf den Buckel geladen haben.\n\nDer Damm ist unsere einzige Straße ins Hinterland. Mehl, Lampenöl, Brennholz, alles kommt darüber, und die Kolosse kippen jeden Karren um, der ihnen zu nahe kommt. Schafft mir sechs davon vom Damm, Glutgeweckter.",
        summary: "Räumt den Seufzerdamm östlich von Flutwacht: 6 Gehäusekolosse erlegen.",
        progress: "Unter dem Rumpf sind sie weich. Nur kommt man da schlecht hin.",
        complete: "Die ersten Karren rollen schon. Ich habe dem Fuhrvolk gesagt, wem sie das verdanken – ein paar haben trotzdem das Zeichen gegen Ruß geschlagen. Nehmt es ihnen nicht übel.",
        objs: &[Obj::Kill { enemies: &[HermitCrab], count: 6, label: "Gehäusekolosse erlegt" }],
        area: area(-820.0, -128.0, 24.0),
        ..q(Q::CausewayCrabs, "Zoll am Seufzerdamm", 50, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1050, xp_mult: 0.35, reward: Reward::Potions(8),
        text: "Früher kam der Fisch zu uns. Jetzt liegt der halbe Grund trocken, die Schwärme sind fort, und was geblieben ist, hat Zähne: Riffhaie, westlich der Stadt, in den flachen Becken vor den Klippen. Die sitzen dort fest wie Karpfen im Teich und sind entsprechend gelaunt.\n\nMeine Gäste müssen trotzdem essen. Bringt mir fünf Haifischflossen, dann koche ich etwas, das nicht nach Asche schmeckt.",
        summary: "Holt für Perla 5 Haifischflossen von den Riffhaien westlich von Flutwacht.",
        progress: "Wer im Becken steht, steht im Teller. Bleibt am Rand.",
        complete: "Fünf Stück, und keine davon grau angelaufen. Das gibt Brühe für die halbe Stadt. Setzt Euch, wenn Ihr Zeit habt – und nehmt Euch, was Ihr brauchen könnt.",
        objs: &[Obj::Collect { key: "q_sharkfin", name: "Haifischflosse", glyph: Glyph::Food, count: 5, from: &[ReefShark], chance: 0.7 }],
        area: area(-960.0, -10.0, 24.0),
        ..q(Q::SharkSoup, "Was der Topf hergibt", 50, Tide, Npc::Perla, Npc::Perla)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], story: true, gold: 1200, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "Wisst Ihr, warum Flutwacht hier steht? Wegen der Riesenmuscheln in den Korallengärten, nordwestlich der Stadt. Ihre Perlen sind warm. Die Alten sagen, das Meer habe ein wenig Weltenglut geschluckt, als sie absackte, und die Muscheln hätten es eingeschlossen. Eine Perle im Bett, und man friert den Winter nicht.\n\nJetzt heben sich die Gärten aus dem Wasser, und Ebbgeister gehen darin um. Brecht sechs Muscheln auf und vertreibt fünf der Geister. Und fasst die Perlen an – ich will wissen, ob sie noch warm sind.",
        summary: "Öffnet 6 Riesenmuscheln und vertreibt 5 Ebbgeister in den Korallengärten nordwestlich der Stadt.",
        progress: "Die Geister kommen mit dem Nebel. Wenn Euch die Füße kalt werden, dreht Euch um.",
        complete: "Kalt. Alle sechs, kalt wie Kiesel, und rußig bis in den Kern. Dabei steigt die Glut doch wieder, sagt man – es müsste wärmer werden hier draußen, nicht kälter. Jemand zieht die Wärme aus dem Grund, Glutgeweckter. Und bei den Perlen fängt er an.",
        objs: &[
            Obj::Gather { node: NodeKind::GiantClam, count: 6, label: "Riesenmuscheln geöffnet" },
            Obj::Kill { enemies: &[TideWraith], count: 5, label: "Ebbgeister vertrieben" },
        ],
        area: area(-975.0, -116.0, 24.0),
        ..q(Q::PearlDiver, "Kalte Perlen", 51, Tide, Npc::Tjalf, Npc::Tjalf)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1150, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::OffHand]),
        text: "Eisen taugt hier nichts mehr. Die Luft, die aus dem gehobenen Grund steigt, frisst es in einem Mond durch – Salz und Ruß zusammen. Horn hält. Am Tanggrund, südlich der Stadt, liegen die Panzerschildkröten im trockenen Tang und warten auf ein Meer, das nicht wiederkommt.\n\nSie tun mir leid. Ihre Panzerplatten brauche ich trotzdem. Fünf Stück, dann hat die Dammwache wieder Schilde.",
        summary: "Besorgt Bosco 5 Panzerplatten von den Panzerschildkröten am Tanggrund südlich von Flutwacht.",
        progress: "Sie sehen träge aus. Der Schnabel ist es nicht.",
        complete: "Dicht gewachsen, kein Rußfleck drin. Das gibt fünf Schilde, die länger halten als ihre Träger – so war das nicht gemeint. Seht Euch um, was Ihr von meiner Bank gebrauchen könnt.",
        objs: &[Obj::Collect { key: "q_turtleplate", name: "Panzerplatte", glyph: Glyph::Shield, count: 5, from: &[SeaTurtle], chance: 0.65 }],
        area: area(-930.0, 100.0, 26.0),
        ..q(Q::TurtlePlates, "Schilde, die nicht rosten", 51, Tide, Npc::Bosco, Npc::Bosco)
    },
    QuestDef {
        prereq: &[Q::PearlDiver], story: true, gold: 1250, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Legs]),
        text: "Am Wrackfriedhof, südöstlich der Stadt, liegen Schiffe, die keiner von uns hat sinken sehen. Kriegsschiffe aus dem alten Königreich, untergegangen in der Nacht, als die Glut absackte. Jetzt liegen sie im Trockenen, und ihre Besatzung steigt aus: Ertrunkene Ritter, Tang im Visier, in Reih und Glied.\n\nIhr Kapitän heißt Tjarksen. Der Name steht in unseren Hafenbüchern, drei Generationen zurück – er fuhr für den König. Zerschlagt seine Reihen, acht Ritter mindestens, und bringt ihn selbst zur Ruhe.",
        summary: "Erschlagt 8 Ertrunkene Ritter am Wrackfriedhof südöstlich der Stadt und bringt Kapitän Tjarksen zur Ruhe.",
        progress: "Sie halten die Reihe, bis der Vordermann fällt. Also sorgt dafür, dass er fällt.",
        complete: "„Die Königin ruft zum Appell“ – das hat er gesagt? Der König ist verbrannt, sein Thron liegt in Scherben, das wisst Ihr besser als ich. Aber von einer Königin hat seit drei Generationen niemand gesprochen. Tjalf sagt, in den Korallengärten wird neuerdings gebetet. Fangt dort an.",
        objs: &[
            Obj::Kill { enemies: &[DrownedKnight], count: 8, label: "Ertrunkene Ritter erschlagen" },
            Obj::Hunt { en: DrownedKnight, name: "Kapitän Tjarksen", x: -835.0, z: 55.0, label: "Kapitän Tjarksen zur Ruhe gebracht" },
        ],
        area: area(-848.0, 52.0, 22.0),
        ..q(Q::WreckYard, "Die Wache des alten Königs", 51, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::WreckYard], story: true, gold: 1250, xp_mult: 0.45, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Neck]),
        text: "In den Korallengärten stehen jetzt Altäre, drei Säulen aus lebender Koralle, und darum herum Riffhexen. Das sind keine Rußigen vom Festland – die tragen Hofkleider, so alt, dass sie am Leib festgewachsen sind. Sie bitten die Flut, zurückzukommen und alles wieder zuzudecken.\n\nUnd die Flut hört zu, jeden Abend steht das Wasser höher an der Mole. Zerschlagt die drei Altäre und erschlagt vier Hexen, bevor sie uns den Hafen wegbeten.",
        summary: "Zerstört in den Korallengärten nordwestlich der Stadt 3 Korallenaltäre und erschlagt dort 4 Riffhexen.",
        progress: "Ein angeschlagener Altar wächst über Nacht wieder zu. Macht Kleinholz daraus.",
        complete: "Das Wasser steht heute eine Handbreit tiefer, ich habe es an der Mole nachgemessen. Aber erhört hat sie schon jemand: Über dem Gezeitenthron im Nordwesten hat sich etwas aus der Brandung gehoben, lang wie ein Mast. Sagt es Maris.",
        objs: &[
            Obj::Use { x: -985.0, z: -120.0, verb: "Altar zerschlagen", label: "Erster Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Use { x: -960.0, z: -112.0, verb: "Altar zerschlagen", label: "Zweiter Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Use { x: -980.0, z: -95.0, verb: "Altar zerschlagen", label: "Dritter Korallenaltar zerschlagen", look: SpotLook::RuneStone },
            Obj::Kill { enemies: &[CoralWitch], count: 4, label: "Riffhexen erschlagen" },
        ],
        area: area(-978.0, -108.0, 22.0),
        ..q(Q::CoralCircle, "Gebete an die Flut", 52, Tide, Npc::Tjalf, Npc::Tjalf)
    },
    QuestDef {
        prereq: &[Q::CoralCircle], story: true, gold: 1300, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Der Gezeitenthron ist ein Fels im Nordwesten, an dem sich die See bricht, seit es Flutwacht gibt. Darunter wohnt Sildris, die Gezeitenschlange. Wir haben ihr bei jeder Ausfahrt den ersten Fang über Bord geworfen, und sie hat uns dafür die Netze gelassen. So war das abgemacht.\n\nJetzt stehen Ertrunkene auf dem Weg dorthin Posten, und in den Prielen wimmelt es von Grundaalen. Macht den Weg frei – sechs Aale, vier Ritter –, und seht nach, was mit ihr ist.",
        summary: "Tötet 6 Grundaale und 4 Ertrunkene Ritter auf dem Weg zum Gezeitenthron im Nordwesten.",
        progress: "Die Aale stehen im trüben Wasser. Wo es klar ist, seid Ihr sicherer.",
        complete: "Um den Fels geringelt, sagt Ihr, und schwarz angelaufen bis zum Kamm. Dann ist sie verrußt wie alles, was zu lange an kalter Glut gelegen hat. Ihr Meer läuft ihr davon, weil der Grund sich hebt – und jemand hat ihr eingeredet, sie könne es zurückholen.",
        objs: &[
            Obj::Kill { enemies: &[DeepEel], count: 6, label: "Grundaale erschlagen" },
            Obj::Kill { enemies: &[DrownedKnight], count: 4, label: "Ertrunkene Ritter erschlagen" },
        ],
        area: area(-1030.0, -30.0, 24.0),
        ..q(Q::ThroneOfTides, "Der Weg durch die Brandung", 52, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ThroneOfTides], story: true, gold: 6500, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]),
        text: "Sildris ruft die Flut, und die Flut kommt. Noch drei solche Nächte, und Flutwacht liegt da, wo die Hochstadt lag. Ich habe den Rat gefragt, ob jemand einen anderen Weg weiß. Es weiß keiner.\n\nSie liegt auf dem Gezeitenthron. Ihr Atem ist eine Sturzsee, und wenn sie ruft, kommen die Aale aus den Prielen. Geht nicht allein hinauf. Und wenn es getan ist, werft etwas für sie ins Wasser. Sie hat ihre Seite der Abmachung drei Generationen lang gehalten.",
        summary: "Steigt auf den Gezeitenthron im Nordwesten und bezwingt Sildris, die Gezeitenschlange.",
        progress: "Wenn der Strand plötzlich breit wird, lauft. Das Wasser holt nur Anlauf.",
        complete: "Das Wasser fällt, und es bleibt unten. Tjalf hat heute früh eine Muschel aufgemacht: Die Perle war lauwarm. Lauwarm! Er hat geheult wie ein Schiffsjunge.\n\nWas Ihr da aus ihrem Nest mitgebracht habt, ist kein Fischbein. Ein Knochen, armlang, voller eingeschnittener Zeichen, und er lag ihr quer im Schlund wie eine Trense. So etwas wächst nur an einem Ort: im Riesengrab, im Norden.",
        objs: &[Obj::Kill { enemies: &[Nerathis], count: 1, label: "Sildris bezwungen" }],
        area: area(-1030.0, -72.0, 22.0),
        ..q(Q::Nerathis, "Das Ende der Abmachung", 53, Tide, Npc::Maris, Npc::Maris)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1700, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::OffHand, Slot::Chest, Slot::Trinket]),
        text: "Am Tanggrund liegt eine Schildkröte, die schon alt war, als die Glut noch oben brannte. Moosbuckel nennen wir sie. Auf ihrem Rücken wuchs ein ganzer Korallenstock – der ist jetzt schwarz, und sie selbst ist es auch bald. Verrußt, sagt Tjalf. Sie rammt alles, was sich am Grund bewegt, Taucher, Karren, andere Schildkröten.\n\nIch mache Euch nichts vor: Ich will den Panzer. Aber liegen lassen kann man sie so auch nicht.",
        summary: "Erlegt die uralte Schildkröte Moosbuckel am Tanggrund südlich von Flutwacht.",
        progress: "Wenn sie sich aufbäumt, kommt sie mit dem ganzen Gewicht herunter. Steht dann woanders.",
        complete: "Unter dem Ruß ist das Horn heil, seht her, Ring an Ring wie bei einem Baum. Daraus mache ich einen Schild, der einen Rammbock aushält. Das dauert. Solange nehmt Euch etwas von dem, was fertig ist.",
        objs: &[Obj::Kill { enemies: &[Altpanzer], count: 1, label: "Moosbuckel erlegt" }],
        area: area(-948.0, 118.0, 18.0),
        ..q(Q::Altpanzer, "Dreihundert Jahre Horn", 52, Tide, Npc::Bosco, Npc::Bosco)
    },
    QuestDef {
        prereq: &[Q::SharkSoup], gold: 1700, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::Ring, Slot::Feet]),
        text: "Am Südufer der Lagune ist ein Hai zurückgeblieben, als das Wasser fiel, der größte, den hier je einer gesehen hat. Rachen der Tiefsee heißt er bei den Fischern. Die Lagune ist ihm zu eng geworden, also frisst er sie leer: Fische, Reusen, Stege, zuletzt das Boot vom alten Henrik.\n\nSolange er lebt, fängt dort niemand etwas. Erlegt ihn, und meine Küche hat einen Mond lang ausgesorgt.",
        summary: "Tötet den Hai, den die Fischer Rachen der Tiefsee nennen, am Südufer der Lagune.",
        progress: "Er kommt im Flachen von unten. Fragt mich nicht, wie.",
        complete: "Den bringen vier Mann nicht vom Fleck! Ich schicke den Karren und koche, bis der Kessel durch ist. Heute isst Flutwacht satt, zum ersten Mal, seit der Grund sich hebt. Und Ihr geht mir nicht ohne das hier.",
        objs: &[Obj::Kill { enemies: &[Tiefenkiefer], count: 1, label: "Rachen der Tiefsee erlegt" }],
        area: area(-936.0, 60.0, 18.0),
        ..q(Q::Tiefenkiefer, "Der letzte große Fisch", 53, Tide, Npc::Perla, Npc::Perla)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1600, xp_mult: 1.4, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Seht Ihr den Rumpf dort, ein Stück östlich von hier, halb im Sand? Das ist die Raunerin. Sie sank in der Nacht, als die Glut absackte, mit einer Fracht, die in keinem Hafenbuch steht. Bei jeder Flut drückt das Wasser durch ihre Planken, und es klingt, als hole jemand Luft.\n\nAn Deck geht Bootsmann Kielschwein um, im Laderaum singt die Raunerin selbst. Und unter dem Kiel haust das Abgrundmaul. Das muss weg. Nehmt Leute mit.",
        summary: "Betretet das Wrack der Raunerin am Wrackfriedhof und bezwingt Abgrundmaul.",
        progress: "Hört Ihr? Sie holt wieder Luft. Wartet nicht, bis sie ausatmet.",
        complete: "Still. Kein Seufzen, kein Singen, nur Wind in den Spanten. Ich sammle seit zwanzig Jahren, was das Meer hergibt, aber das hier gibt es nur her, weil Ihr drin wart.",
        objs: &[Obj::Kill { enemies: &[Tiefenmaul], count: 1, label: "Abgrundmaul bezwungen" }],
        ..q(Q::SighingWreck, "Fracht ohne Frachtbrief", 52, Tide, Npc::Rike, Npc::Rike)
    },
    QuestDef {
        prereq: &[Q::ToPerlwacht], gold: 1800, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Shoulders, Slot::Hands]),
        text: "Als der alte König in der Glut verbrannte und das Land absackte, setzte sich Aldemar, sein Statthalter in der Hochstadt, noch in derselben Nacht die Krone auf. Am Morgen stand das Meer über den Dächern. König Aldemar ist sitzen geblieben.\n\nNun hebt sich die Stadt. Am Tor steht der Riffwächter, im Tempel Hohepriesterin Merune. Bezwingt den König – und seht Euch an, was er auf dem Kopf trägt.",
        summary: "Bezwingt König Aldemar in der Gesunkenen Hochstadt westlich des Tanggrunds.",
        progress: "Lasst Euch von den Säulengängen nicht aufhalten. Sie sind schön, und sie sind voller Toter.",
        complete: "Perlmutt und Korallengold … und innen im Reif ein Name eingeschlagen, der nicht Aldemar lautet. Er hat sich eine fremde Krone aufgesetzt. Eine Nacht lang König, drei Generationen lang ertrunken – ich wüsste gern, ob es ihm das wert war.",
        objs: &[Obj::Kill { enemies: &[Nerath], count: 1, label: "König Aldemar bezwungen" }],
        ..q(Q::SunkenKing, "König für eine Nacht", 53, Tide, Npc::Delmar, Npc::Delmar)
    },
    QuestDef {
        prereq: &[Q::Nerathis], story: true, gold: 700, xp_mult: 0.25,
        text: "Tjalf hat den Knochen gewaschen und die Zeichen gezählt. Lesen kann sie hier keiner. Aber das Bein selbst kennt jedes Kind: So groß wächst nur, was im Riesengrab liegt, im Norden. Dort ist ein Titan begraben, dessen Rippen man von See aus für Berge hält, und in seinem Schatten hält Knochenwächter Hagen die Stadt Riesenwacht.\n\nNehmt die Straße nach Norden durch den Rippenpass und zeigt ihm, was der Schlange im Hals steckte.",
        summary: "Geht nach Norden durch den Rippenpass nach Riesenwacht und sprecht mit Knochenwächter Hagen.",
        progress: "",
        complete: "Zeigt her. … Das ist ein Fesselknochen. Aus dem Titanen geschnitten, mit einer Rune, die bindet. Wer den einer Schlange ins Maul legt, führt sie am Zügel. Und wer ihn aus dem Grab gebrochen hat, hat hier eine Kette gelöst. Kommt herein, Glutgeweckter. Riesenwacht hat Arbeit für Euch.",
        objs: &[Obj::Talk { npc: Npc::Hagen, label: "Mit Knochenwächter Hagen gesprochen" }],
        area: area(-895.0, -282.0, 12.0),
        ..q(Q::ToGebeinwacht, "Der Knochen im Schlund", 53, Tide, Npc::Maris, Npc::Hagen)
    },
    // ==================================================================== Titanengrab (53–56)
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1250, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Shoulders]),
        text: "Meine Schlitten laufen auf Asche wie auf Schnee, und der Rippenpass südlich der Stadt ist der einzige Weg nach Flutwacht hinunter. Nur bebt neuerdings der Boden, weil das Land sich hebt, und das macht die Tiere toll: Klippensteinböcke springen auf alles, was fährt, Aaskrähen räumen hinterher auf.\n\nSechs Böcke und fünf Krähen weniger, und ich spanne wieder an.",
        summary: "Erlegt im Rippenpass südlich von Riesenwacht 6 Klippensteinböcke und 5 Aaskrähen.",
        progress: "Die Böcke kommen von oben. Wenn Steinchen rieseln, ist es so weit.",
        complete: "Heute früh ist der erste Schlitten durch, ohne einen Kratzer. Die Hunde wollten gar nicht mehr stehen bleiben. Ich übrigens auch nicht.",
        objs: &[
            Obj::Kill { enemies: &[CliffIbex], count: 6, label: "Klippensteinböcke erlegt" },
            Obj::Kill { enemies: &[CarrionCrow], count: 5, label: "Aaskrähen erlegt" },
        ],
        area: area(-880.0, -196.0, 30.0),
        ..q(Q::RibPass, "Freie Fahrt für Schlitten", 53, Titan, Npc::Oskar, Npc::Oskar)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], story: true, gold: 1300, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "Das Feld der Gefallenen liegt westlich der Stadt. Dort ruhen die Krieger, die den Titanen niederwarfen, lange bevor es einen König in Ascharon gab. Sie ließen sich in seinem Schatten begraben, um ihn auch im Tod zu bewachen, und selbst als die Glut absackte, blieben sie liegen.\n\nSeit Knochen aus dem Grab gebrochen werden, stehen sie auf: Hünenknechte, und ihre Grabwölfe mit ihnen. Legt acht Knechte und fünf Wölfe wieder hin. Mit Achtung, wenn es geht.",
        summary: "Bringt auf dem Feld der Gefallenen westlich von Riesenwacht 8 Hünenknechte und 5 Grabwölfe zur Ruhe.",
        progress: "Sie schlagen sauber und halten den Schild hoch. Das hat ihnen kein Ruß beigebracht.",
        complete: "Sie liegen. Ich habe ihnen Asche auf die Brust gestreut, wie es Brauch ist, aber ich mache mir nichts vor: Wer sie einmal geweckt hat, weckt sie wieder. Geht zu Thyra. Sie liest, was auf den Knochen steht.",
        objs: &[
            Obj::Kill { enemies: &[BoneWarrior], count: 8, label: "Hünenknechte zur Ruhe gelegt" },
            Obj::Kill { enemies: &[GraveWolf], count: 5, label: "Grabwölfe erlegt" },
        ],
        area: area(-968.0, -238.0, 24.0),
        ..q(Q::FallenField, "Die den Riesen banden", 54, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], story: true, gold: 1300, xp_mult: 0.45, reward: Reward::Choice(&[Slot::OffHand, Slot::Neck, Slot::Trinket]),
        text: "Ich habe Euren Knochen aus Flutwacht gelesen. Jede Rune ist ein Kettenglied. Die Krieger vom Feld haben den Titanen nie getötet, das konnten sie nicht – in seiner Brust brennt eine eigene Glut. Sie haben ihn gebunden, mit Zeichen, die sie in seine eigenen Knochen schnitten.\n\nAuf dem Feld der Gefallenen liegen herausgebrochene Runenknochen. Sammelt sechs für mich. Am großen Wirbel, westlich der Stadt, steht die größte Rune: Zeichnet sie ab. Ich muss wissen, was noch hält.",
        summary: "Lest auf dem Feld der Gefallenen 6 Runenknochen auf und zeichnet die Rune am großen Wirbel ab.",
        progress: "Wenn ein Knochen in Eurer Hand warm wird, liegt das an Euch, nicht an ihm. Bringt ihn trotzdem.",
        complete: "Sechs Knochen, sechs gelöste Glieder. Und Eure Zeichnung vom Wirbel … das ist die Rune, an der alle anderen hängen. Sie hält, aber jemand hat schon an ihr gefeilt. Reißt sie, steht der Titan auf – und er gehorcht dem, der die Knochen hat.",
        objs: &[
            Obj::Gather { node: NodeKind::RuneBone, count: 6, label: "Runenknochen gesammelt" },
            Obj::Use { x: -950.0, z: -225.0, verb: "Rune abzeichnen", label: "Rune am großen Wirbel abgezeichnet", look: SpotLook::RuneStone },
        ],
        area: area(-962.0, -240.0, 24.0),
        ..q(Q::RuneReader, "Was auf den Knochen steht", 54, Titan, Npc::Thyra, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1250, xp_mult: 0.4, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Seit die Glut wieder steigt, zieht meine Esse zum ersten Mal richtig. Nur der Stoff fehlt: Titanenbein ist zu schwer für eine Klinge, Eisen wird hier oben spröde. Mammutelfenbein nicht.\n\nIn der Mammutsenke, südöstlich der Stadt, ziehen Gerippemammuts – mehr Gerippe als Tier, aber die Stoßzähne sind gut. Vier Stück brauche ich.",
        summary: "Holt für Brunna 4 Mammutelfenbein von den Gerippemammuts in der Mammutsenke südöstlich der Stadt.",
        progress: "Geht ihnen in die Flanke. Vorn ist alles Zahn und Stirn.",
        complete: "Dicht, hell, kein Riss. Das nimmt die Hitze an, ohne zu springen. Gebt mir ein paar Nächte an der Esse – und sucht Euch solange etwas von der Wand aus.",
        objs: &[Obj::Collect { key: "q_ivory", name: "Mammutelfenbein", glyph: Glyph::Bone, count: 4, from: &[BoneMammoth], chance: 0.6 }],
        area: area(-850.0, -360.0, 26.0),
        ..q(Q::MammothIvory, "Zähne für die Esse", 54, Titan, Npc::Brunna, Npc::Brunna)
    },
    QuestDef {
        prereq: &[Q::RuneReader, Q::FallenField], story: true, gold: 1400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Chest, Slot::Legs]),
        text: "Ich weiß, wer die Knochen bricht. Am Schädelberg, westlich von hier, stehen Schädelrufer. Unter ihren Schädelmasken tragen sie die schwarze Hand mit dem glühenden Teller – die letzten Rußigen, die nach dem Fall des Throns noch singen. Ihr Gesang stellt die Toten auf, und die Toten brechen für sie die Runen aus dem Titanen.\n\nBringt sie zum Schweigen: vier Rufer und fünf ihrer Hünenknechte. Jede Strophe kostet uns ein Kettenglied.",
        summary: "Erschlagt am Schädelberg westlich von Riesenwacht 4 Schädelrufer und 5 Hünenknechte.",
        progress: "Solange einer singt, wachsen den anderen die Wunden zu. Nehmt zuerst den Sänger.",
        complete: "„Die Königin gibt ihm den Riesen“? So haben sie es gesungen? Dann verstehe ich es endlich. Ihr habt dem Aschenfürsten den Leib zerschlagen. Er braucht einen neuen, und hier liegt der größte, den die Welt je getragen hat – mit eigener Glut in der Brust. Lauft zu Hagen. Das Herz muss bewacht werden.",
        objs: &[
            Obj::Kill { enemies: &[BoneShaman], count: 4, label: "Schädelrufer erschlagen" },
            Obj::Kill { enemies: &[BoneWarrior], count: 5, label: "Hünenknechte erschlagen" },
        ],
        area: area(-1008.0, -342.0, 22.0),
        ..q(Q::BoneCallers, "Gesang am Schädelberg", 55, Titan, Npc::Thyra, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::BoneCallers], story: true, gold: 1400, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Shoulders, Slot::Feet, Slot::OffHand]),
        text: "Im Südwesten, wo sich die Rippen über einer Spalte schließen, liegt das Hünenherz. Davor stehen die Hünenwächter, steinerne Posten, die die alten Krieger zurückließen. Sie lassen niemanden durch, auch uns nicht, und das war immer gut so.\n\nNun treiben die Rufer Geröllriesen gegen sie, und die Wächter weichen. Erschlagt zwei der Riesen, ehe sie durchbrechen. Die Wächter werden es Euch nicht danken – sie kennen nur Eindringlinge. Zwei von ihnen werdet Ihr fällen müssen, um wieder herauszukommen. Zwei können wir verschmerzen.",
        summary: "Erschlagt am Hünenherz im Südwesten 2 Geröllriesen und 2 Hünenwächter.",
        progress: "Legt die Hand auf den Fels. Was Ihr da spürt, ist kein Erdbeben.",
        complete: "Dann hält die Spalte fürs Erste. Aber Ihr habt es gespürt, mit dem Funken, den Ihr tragt: Das Herz schlägt schneller. Und auf dem Feld der Gefallenen ist heute Nacht einer losgegangen, der tausend Jahre keinen Schritt getan hat. Hargund der Ungebrochene geht um.",
        objs: &[
            Obj::Kill { enemies: &[StoneGiant], count: 2, label: "Geröllriesen erschlagen" },
            Obj::Kill { enemies: &[TitanSentinel], count: 2, label: "Hünenwächter erschlagen" },
        ],
        area: area(-952.0, -382.0, 22.0),
        ..q(Q::HeartWatch, "Posten, die keinen Freund kennen", 55, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1800, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::Trinket, Slot::Ring, Slot::Neck]),
        text: "In der Mammutsenke zieht ein uraltes Tier seine Runde, hoch wie ein Wachturm. Der Graue Rundgänger. Mein Großvater hat nach ihm die Aussaat bestimmt: Kam er an der Nordkante vorbei, war es Zeit. Getan hat er nie einem etwas.\n\nSeit der Boden sich hebt und die Toten umgehen, findet er seinen Weg nicht mehr. Er läuft im Kreis, immer näher an die Stadt, und tritt platt, was im Weg steht – gestern zwei Schlitten und meinen Vorratsschuppen. Erlegt ihn, ehe er an die Mauer kommt. Gern sage ich das nicht.",
        summary: "Erlegt den Grauen Rundgänger in der Mammutsenke südöstlich von Riesenwacht.",
        progress: "Die Krüge auf dem Bord klirren wieder. Er ist noch unterwegs.",
        complete: "Jetzt ist es still in der Senke. Ich schenke heute Abend eine Runde auf ihn aus, und wer fragt, bekommt die Geschichte von der Aussaat zu hören. Das hier ist für Euch.",
        objs: &[Obj::Kill { enemies: &[AlterWanderer], count: 1, label: "Alter Wanderer erlegt" }],
        area: area(-850.0, -330.0, 18.0),
        ..q(Q::AlterWanderer, "Ein Hügel, der geht", 55, Titan, Npc::Grimwald, Npc::Grimwald)
    },
    QuestDef {
        prereq: &[Q::HeartWatch], story: true, gold: 7000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 750, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Die alten Krieger schlugen Hargund den Ungebrochenen aus dem Gestein, auf dem der Titan liegt, und stellten ihn als letzten Posten auf das Feld der Gefallenen, westlich der Stadt. Er hat sich tausend Jahre nicht gerührt. Kinder haben auf seinen Füßen gesessen.\n\nJetzt geht er über das Feld, reißt Runenknochen aus der Erde und trägt sie zum Herzen. Kein Schädelrufer hat so viel Macht über ihn. Irgendwer hat ihm einen neuen Befehl gegeben. Haltet ihn auf, ehe er die letzte Rune bricht. Er heißt ungebrochen, nicht unzerbrechlich.",
        summary: "Bezwingt Hargund den Ungebrochenen auf dem Feld der Gefallenen westlich von Riesenwacht.",
        progress: "Wo er auftritt, springt der Boden. Bleibt in Bewegung.",
        complete: "Er liegt, und der Wirbel hält. In seiner Brust steckte das hier wie ein Nagel: eine Scherbe aus dunklem Glas, und sie ist weder warm noch kalt. Thyra kennt das Zeug. Dämmerglas, sagt sie, und es kommt aus dem Süden, aus dem Zwielichtreich. Wer das einem Wächter ins Herz treibt, sitzt dort.",
        objs: &[Obj::Kill { enemies: &[Ymrok], count: 1, label: "Hargund bezwungen" }],
        area: area(-1005.0, -268.0, 22.0),
        ..q(Q::Ymrok, "Tausend Jahre Wache", 56, Titan, Npc::Hagen, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 1800, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Legs]),
        text: "Grabräuber, sagen sie in der Stadt. Ich sage: Ich sehe nach dem Rechten. Im Schädelberg liegen die Toten der alten Krieger, Halle um Halle, und es war dort immer ruhig genug für einen ehrlichen Mann mit Brecheisen.\n\nDamit ist es vorbei. Grabwächter Thurgol steht wieder am Eingang, die Grabamme singt Wiegenlieder, und in der untersten Halle ist Knochenstampfer aufgestanden – ein Mammut, das sie damals mit begraben haben. Legt es wieder hin. Nicht allein.",
        summary: "Steigt in die Kieferhallen im Schädelberg hinab und bezwingt Knochenstampfer.",
        progress: "Hört Ihr das Summen aus dem Eingang? Das ist die Grabamme. Sie kommt nie bis zur letzten Strophe.",
        complete: "Kein Stampfen mehr von unten. Dann schlafen die Hallen wieder, und ich – ich lasse sie eine Weile schlafen, Ehrenwort. Was Ihr da in der Tasche habt, habe ich nicht gesehen.",
        objs: &[Obj::Kill { enemies: &[Rippenbrecher], count: 1, label: "Knochenstampfer bezwungen" }],
        ..q(Q::SkullHalls, "Schlaflied für ein Mammut", 55, Titan, Npc::Bjarki, Npc::Bjarki)
    },
    QuestDef {
        prereq: &[Q::ToGebeinwacht], gold: 2000, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Hands]),
        text: "Hagen bewacht das Herz von außen. Ich jage, was innen wächst. In den Kammern liegt Haldrum, und er ist kein Wächter und kein Toter. Er ist der Zorn des Titanen, der sich in der Glut seiner Brust einen eigenen Leib gebacken hat.\n\nDer Pulswächter hält die Vorkammern, Glutader brennt in den Gängen dahinter. Sucht Euch die Besten, die Ihr kennt, und geht hinein, solange Haldrum noch die Augen zu hat.",
        summary: "Bezwingt Haldrum, den Schlafenden Titan, im Hünenherz südwestlich von Riesenwacht.",
        progress: "Der Fels ist heute wärmer als gestern. Wartet nicht auf morgen.",
        complete: "Der Schlag geht wieder langsam. So langsam, dass man dazwischen Luft holen kann. Ich jage das Herz seit zwölf Wintern und habe nie geglaubt, dass es einer leiser dreht. Ihr habt es getan.",
        objs: &[Obj::Kill { enemies: &[Orgrom], count: 1, label: "Haldrum bezwungen" }],
        ..q(Q::TitanHeart, "Was der Riese träumt", 56, Titan, Npc::Ragna, Npc::Ragna)
    },
    QuestDef {
        prereq: &[Q::Ymrok], story: true, gold: 800, xp_mult: 0.25,
        text: "Thyra hat die Scherbe gegen das Feuer gehalten. Es geht kein Schein hindurch, aber es kommt einer heraus, grau wie die Stunde vor Sonnenaufgang. Dämmerglas. Das schleift man nur im Zwielichtreich, im Süden, wo es seit drei Generationen weder Tag noch Nacht wird. In Abendglut hält Lichthüterin Elowen die letzten Feuer am Brennen.\n\nNehmt die Straße nach Süden, an Flutwacht vorbei, bis die Bäume silbern werden. Zeigt ihr die Scherbe. Ich wette meinen Helm, dass sie die Hand kennt, die sie schliff.",
        summary: "Reist auf der Straße nach Süden, an Flutwacht vorbei, nach Abendglut und sprecht mit Lichthüterin Elowen.",
        progress: "",
        complete: "Dämmerglas, und zwar aus ihrem Reif gebrochen. Ich hatte gehofft, das nie in der Hand zu halten. … Setzt Euch ans Feuer, Glutgeweckter. Ihr habt einem König den Leib zerschlagen. Jetzt müsst Ihr von seiner Königin hören.",
        objs: &[Obj::Talk { npc: Npc::Elowen, label: "Mit Lichthüterin Elowen gesprochen" }],
        area: area(-895.0, 272.0, 12.0),
        ..q(Q::ToLetztlicht, "Die Scherbe aus Hargunds Brust", 56, Titan, Npc::Hagen, Npc::Elowen)
    },
    // ==================================================================== Dämmerreich (56–60)
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1350, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Feet, Slot::Hands, Slot::Legs]),
        text: "Wir halten die Straße mit Wegfeuern offen, alle hundert Schritt eine Schale Glutkohle. Östlich der Stadt gehen sie aus, eine nach der anderen.\n\nSchattenfüchse. Rußschwarz, flink, und sie fressen die Kohle aus den Schalen, als wäre es Speck. Den Feuerwart haben sie gleich mit verjagt. Erlegt sechs davon, dann zünde ich wieder an.",
        summary: "Erlegt östlich von Abendglut 6 Schattenfüchse, die die Wegfeuer löschen.",
        progress: "Sie sitzen im Dunkeln zwischen den Schalen. Wo keine Glut mehr ist, seid Ihr der hellste Fleck.",
        complete: "Die Schalen brennen wieder bis hinaus zur letzten Biegung. Der Feuerwart sitzt seit drei Tagen im Wirtshaus und redet mit keinem. Ich sage ihm Bescheid – ob er Liora vorher noch die Zeche zahlt, ist seine Sache.",
        objs: &[Obj::Kill { enemies: &[ShadowFox], count: 6, label: "Schattenfüchse erlegt" }],
        area: area(-860.0, 200.0, 22.0),
        ..q(Q::ShadowFoxes, "Diebe an den Wegfeuern", 56, Dusk, Npc::Corvin, Npc::Corvin)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1350, xp_mult: 0.4, reward: Reward::Potions(10),
        text: "Wer drei Generationen im Halbdunkel sitzt, braucht etwas, das von innen wärmt. Bei uns ist das der Mondwein, und ohne Glimmstaub ist der bloß saurer Most.\n\nDen Staub tragen die Schummerfliegen auf den Flügeln, im Glimmergrund, südöstlich von hier. Groß wie Fensterläden, und wer sie anfasst, dem stehen die Haare zu Berge. Sechs Handvoll brauche ich.",
        summary: "Sammelt für Liora 6 Handvoll Glimmstaub von den Schummerfliegen im Glimmergrund südöstlich von Abendglut.",
        progress: "Wenn es in den Fingern zwickt, habt Ihr den richtigen Staub.",
        complete: "Seht nur, er glimmt noch in der Schürze. Das reicht für ein ganzes Fass. Den ersten Becher stelle ich Euch zurück – und das hier nehmt gleich mit.",
        objs: &[Obj::Collect { key: "q_glimmer", name: "Glimmstaub", glyph: Glyph::Star, count: 6, from: &[GloomMoth], chance: 0.7 }],
        area: area(-845.0, 350.0, 24.0),
        ..q(Q::GlimmerDust, "Ein Schluck gegen das Grau", 57, Dusk, Npc::Liora, Npc::Liora)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], story: true, gold: 1400, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Chest, Slot::Head, Slot::Shoulders]),
        text: "Als der König in der Glut verbrannte, versank sein Hof hier im Süden – und mit ihm Thymera, seine Königin. Sie ist nicht ertrunken. Sie hat aus dem letzten Schein der sinkenden Glut eine Krone aus Dämmerglas geschliffen und hält ihn seither darin fest. Darum wird es bei uns nicht Tag. Und nun, da die Glut sich wieder hebt, hält sie auch die auf halber Höhe: Sie spart den Morgen auf, für ihn.\n\nIm Silberhain, westlich der Stadt, wachten Dryaden über eine warme Quelle. Heute dienen sie ihr. Erlegt fünf ihrer Nebelhirsche und drei Halblichtdryaden, und seht nach, was sie dort hüten.",
        summary: "Erlegt im Silberhain westlich von Abendglut 5 Nebelhirsche und 3 Halblichtdryaden.",
        progress: "Solange eine Dryade singt, steht jeder Hirsch wieder auf. Bringt zuerst das Lied zum Schweigen.",
        complete: "Kalt und trocken, sagt Ihr. Dann hat Thymera die Wärme längst aus dem Hain gezogen, und die Dryaden haben drei Generationen lang ein leeres Becken bewacht. Aber am Mondsee blühen die Mondblüten noch, und die wurzeln nur, wo der Grund warm ist.",
        objs: &[
            Obj::Kill { enemies: &[DuskStag], count: 5, label: "Nebelhirsche erlegt" },
            Obj::Kill { enemies: &[TwilightDryad], count: 3, label: "Halblichtdryaden erlegt" },
        ],
        area: area(-953.0, 207.0, 22.0),
        ..q(Q::SilverGrove, "Die Hüterinnen des Hains", 57, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::SilverGrove], story: true, gold: 1450, xp_mult: 0.45, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::OffHand]),
        text: "Mondblüten wurzeln nur in warmem Grund. Dass am Ufer des Mondsees alles voll davon steht, heißt: Dort unten liegt Glut, näher als irgendwo sonst im Reich. Die Krone hält sie fest, aber gelöscht hat sie sie nicht.\n\nPflückt sechs Blüten. Eine davon legt Ihr an den alten Lichtstein am Ufer. An ihm lasen meine Vorgängerinnen ab, wie hoch die Glut steht.",
        summary: "Pflückt am Mondsee südlich von Abendglut 6 Mondblüten und legt eine an den Lichtstein am Ufer.",
        progress: "Fasst sie am Stiel. In der warmen Hand welken sie sofort, und Eure ist wärmer als die meisten.",
        complete: "Er hat geglommen? Rot, nicht grau? Dann steht die Glut unter dem See so hoch, dass ein einziger Stoß sie freisetzt. Das weiß Thymera auch, und sie wird es nicht beim Zusehen lassen. Corvin meldet schon Ritter vor dem Abendturm.",
        objs: &[
            Obj::Gather { node: NodeKind::MoonPetal, count: 6, label: "Mondblüten gepflückt" },
            Obj::Use { x: -912.0, z: 340.0, verb: "Mondblüte anlegen", label: "Mondblüte an den Lichtstein gelegt", look: SpotLook::FallenSpark },
        ],
        area: area(-918.0, 350.0, 18.0),
        ..q(Q::MoonBlossoms, "Wo der Grund noch warm ist", 58, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1400, xp_mult: 0.4, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Seit die Glut wegsackte, treibt man Mondsilber hier kalt, Schuppe für Schuppe, und gehalten wird es nicht von Nieten, sondern von Mondseide. Die spinnen nur die Dunkelspinnerinnen in der Netzklamm, westlich von hier.\n\nEs sind Spinnen, groß wie Kälber, und ihr Faden hält ein Fuhrwerk. Genau deshalb will ich ihn. Sechs Spulen, und Abendglut hat wieder brauchbares Rüstzeug.",
        summary: "Besorgt Taren 6 Spulen Mondseide von den Dunkelspinnerinnen in der Netzklamm westlich von Abendglut.",
        progress: "Hängt Ihr fest, zerrt nicht. Der Faden gibt nach, wenn man ihn ansengt.",
        complete: "Sechs Spulen, und kein Faden gerissen. Fühlt mal: dünner als Haar, und ich bekomme es mit der Zange nicht durch. Ich setze mich gleich daran. Greift solange in die Auslage.",
        objs: &[Obj::Collect { key: "q_moonsilk", name: "Mondseide", glyph: Glyph::Web, count: 6, from: &[WebWeaver], chance: 0.65 }],
        area: area(-1000.0, 290.0, 22.0),
        ..q(Q::MoonSilk, "Faden statt Feuer", 58, Dusk, Npc::Taren, Npc::Taren)
    },
    QuestDef {
        prereq: &[Q::SilverGrove], story: true, gold: 1450, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::MainHand]),
        text: "Nordwestlich von hier steht der Abendturm. Jeden Abend läutet Turmherrin Serane dort die Glocke, und nach jedem Läuten brennen unsere Feuer ein Stück niedriger. Sie läutet der Königin die Glut zu.\n\nVor dem Tor ziehen Dämmerritter und Zwielichtpirscher auf, mehr als je zuvor. Ich will wissen, wozu. Reden werden sie nicht, also nehmt Ihr ihnen ab, was sie bei sich tragen: fünf Ritter, vier Pirscher. Und lasst keinen laufen. Was einer von denen sieht, weiß am Abend der ganze Turm.",
        summary: "Erschlagt vor dem Abendturm nordwestlich von Abendglut 5 Dämmerritter und 4 Zwielichtpirscher.",
        progress: "Den Ritter seht Ihr kommen. Den Pirscher merkt Ihr erst im Rücken.",
        complete: "Neun, sauber gezählt. Und das hier steckte im Handschuh eines Ritters, gesiegelt mit ihrer Krone: „Der See wird gelöscht, ehe der Geweckte ihn erreicht.“ Sie hat Angst um ihren See, Glutgeweckter. Ich bin lange genug Späher, um zu wissen, wie gut diese Nachricht ist. Bringt sie Elowen.",
        objs: &[
            Obj::Kill { enemies: &[DuskKnight], count: 5, label: "Dämmerritter erschlagen" },
            Obj::Kill { enemies: &[DuskStalker], count: 4, label: "Zwielichtpirscher erschlagen" },
        ],
        area: area(-1010.0, 186.0, 20.0),
        ..q(Q::TowerWatch, "Neun vor dem Tor", 58, Dusk, Npc::Corvin, Npc::Corvin)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 1900, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::Head, Slot::Trinket, Slot::Feet]),
        text: "Durch den Silberhain führt meine kürzeste Strecke, und ich fahre sie nicht mehr. Dort geht ein Hirsch um, dem das Geweih glimmt wie blankes Mondsilber. Mondgeweih. Meine Mutter hat ihm noch Salz an den Weg gelegt.\n\nJetzt führt er die Nebelhirsche an und geht auf alles los, was ein Licht trägt. Zwei Kutschlaternen hat er mir zerschlagen. Ein Jammer um das Tier. Aber er muss weg.",
        summary: "Erlegt den Hirsch Mondgeweih im Silberhain westlich von Abendglut.",
        progress: "Seht ihm nicht ins Geweih, sonst seht Ihr danach gar nichts mehr.",
        complete: "Es glimmt immer noch, seht Ihr? Ich binde es vorn an den Kutschbock. Dann fährt er weiter durch seinen Hain, und ich sehe endlich die Schlaglöcher. Habt Dank – das ist für Euch.",
        objs: &[Obj::Kill { enemies: &[Silbergeweih], count: 1, label: "Mondgeweih erlegt" }],
        area: area(-960.0, 190.0, 18.0),
        ..q(Q::Silbergeweih, "Der Herr des Hains", 58, Dusk, Npc::Selma, Npc::Selma)
    },
    QuestDef {
        prereq: &[Q::MoonSilk], gold: 2000, xp_mult: 0.6, tier: RewardTier::Rare, rep: 500, reward: Reward::Choice(&[Slot::MainHand, Slot::OffHand, Slot::Ring]),
        text: "Ganz hinten in der Netzklamm, wo die Wände zusammenrücken, hängt die Mutter der Fäden. Ihr Netz spannt die Schlucht von einer Seite zur anderen zu, und alle Dunkelspinnerinnen stammen aus ihrem Gelege. Seit der Grund sich wärmt, wächst sie wieder.\n\nIhr Faden ist der feinste, den es gibt, ihr Gift das schnellste. Erlegt sie, ehe die Klamm ganz zu ist.",
        summary: "Erlegt die Mutter der Fäden im hintersten Teil der Netzklamm westlich von Abendglut.",
        progress: "Zupft sie am Netz, kommt die ganze Brut. Zählt nicht nach, schlagt zu.",
        complete: "Die Klamm ist offen, und Ihr steht noch. Gebt her … seht, wie das fällt. Wie Rauch. Daran arbeite ich bis zum Frühjahr, falls es hier je wieder eines gibt. Bis dahin tut es das hier.",
        objs: &[Obj::Kill { enemies: &[NetzMutter], count: 1, label: "Mutter der Fäden erlegt" }],
        area: area(-1010.0, 298.0, 18.0),
        ..q(Q::NetzMutter, "Das Netz von Wand zu Wand", 59, Dusk, Npc::Taren, Npc::Taren)
    },
    QuestDef {
        prereq: &[Q::MoonBlossoms, Q::TowerWatch], story: true, gold: 1500, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Shoulders]),
        text: "Sie hat getan, was in dem Befehl stand. Über dem Mondsee treiben Trüblichter, kleine graue Flammen, die nichts wärmen. Sie saugen die Glut aus dem Seegrund und tragen sie zur Krone. Und mitten unter ihnen geht ein größerer um, der Lichtschlucker-Schemen, der die Mondblüten am Ufer kahl frisst.\n\nIst der See erst kalt, bleibt uns kein Ort mehr, an dem die Glut zu fassen wäre. Löscht sechs Trüblichter und bezwingt den Schemen. Danach, Glutgeweckter, reden wir über das Tor.",
        summary: "Vernichtet am Mondsee 6 Trüblichter und stellt den Lichtschlucker-Schemen am Westufer.",
        progress: "Wenn sie saugen, flackern sie. Das ist der Augenblick.",
        complete: "Der Lichtstein glimmt wieder, ich sehe es von hier. Und im Westen, hinter dem See, ist die Krone des Zwielichts heller geworden – sie zieht jetzt mit aller Kraft, weil sie weiß, dass sie verliert. Sie kommt nicht zu uns heraus. Also gehen wir zu ihr.",
        objs: &[
            Obj::Kill { enemies: &[DuskWisp], count: 6, label: "Trüblichter gelöscht" },
            Obj::Hunt { en: DuskWisp, name: "Der Lichtschlucker-Schemen", x: -955.0, z: 332.0, label: "Lichtschlucker-Schemen bezwungen" },
        ],
        area: area(-960.0, 338.0, 22.0),
        ..q(Q::LastMoonlight, "Wärme unter dem Wasser", 59, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::LastMoonlight], story: true, gold: 1600, xp_mult: 0.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Hands, Slot::Feet]),
        text: "Die Krone des Zwielichts ist ihr Palast, westlich des Mondsees. Vor dem Tor stehen die Dämmerritter ihrer Leibwache, und Halblichtdryaden flicken jeden wieder zusammen, den man nicht gründlich fällt. Über den Zinnen kreist Nuvarok, ihr Drache, seit drei Generationen ein Fleck am Himmel, der nie näher kommt.\n\nErschlagt fünf Ritter und drei Dryaden vor dem Tor. Sieht er seine Wache fallen, kommt er herunter. Und nur am Boden ist ihm beizukommen.",
        summary: "Erschlagt vor dem Tor der Krone des Zwielichts 5 Dämmerritter und 3 Halblichtdryaden.",
        progress: "Der Wind kommt in Stößen. Das sind Flügel, kein Wetter.",
        complete: "Die Leibwache liegt, und er hat es gesehen. Er zieht seine Kreise enger und tiefer. Ein Drache, der so lange wütet, bekommt Durst – und es gibt nur noch ein Wasser, das warm ist. Am Mondsee erwarten wir ihn.",
        objs: &[
            Obj::Kill { enemies: &[DuskKnight], count: 5, label: "Dämmerritter erschlagen" },
            Obj::Kill { enemies: &[TwilightDryad], count: 3, label: "Halblichtdryaden erschlagen" },
        ],
        area: area(-995.0, 345.0, 24.0),
        ..q(Q::CrownGate, "Die Wache unter den Zinnen", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::CrownGate], story: true, gold: 8000, xp_mult: 1.35, tier: RewardTier::Epic, rep: 1000, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Nuvarok war ein Glutdrache, sagen die ältesten Schriften im Hüterhaus: geschlüpft, als die Weltenglut noch oben brannte, und so hell, dass man ihn am Mittag sah. Als sie absackte, wäre er erfroren. Thymera gab ihm Dämmerglas zu fressen. Seither lebt er, schwarz und kalt, und gehört ihr.\n\nEr landet am Mondsee, um die Wärme aus dem Wasser zu saufen. Dort stellt Ihr ihn. Sein Atem ist graues Feuer, und wenn er ruft, kommen die Trüblichter. Nehmt Gefährten mit. Solange er fliegt, betritt niemand die Krone.",
        summary: "Stellt Nuvarok, den Dämmerdrachen, am Mondsee und bezwingt ihn.",
        progress: "Er säuft. Mit jedem Zug wird der See kälter und er wärmer.",
        complete: "Er liegt still … Seht hin, Glutgeweckter. Wo die Schuppen gesprungen sind, glimmt es rot darunter. Die Glut war die ganze Zeit in ihm, sie hat sie nur zugedeckt. Ich hoffe, er hat es am Ende noch gespürt.\n\nDer Himmel über der Krone ist leer. Drinnen sitzt Thymera mit ihrem Hof, und ihre Wächter stehen vor dem Thron. Das schafft keiner allein, auch Ihr nicht. Ruft zusammen, wer in Ascharon noch eine Klinge führt.",
        objs: &[Obj::Kill { enemies: &[Umbrael], count: 1, label: "Nuvarok bezwungen" }],
        area: area(-965.0, 340.0, 20.0),
        ..q(Q::Umbrael, "Der Drache am See", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 2200, xp_mult: 1.5, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Ich zähle mit. Jeden Abend läutet Turmherrin Serane im Abendturm die Glocke, und mit jedem Schlag zieht sie Glut unter Abendglut weg, hinüber zur Krone. Früher waren es sieben Schläge. Gestern zwölf.\n\nKastellan Durvain hält das Tor, in den Gewölben sitzt Vhess, die Spinnerin. Bis zum Tor bringe ich Euch. Hinein geht Ihr mit Gefährten.",
        summary: "Bezwingt Turmherrin Serane im Abendturm nordwestlich von Abendglut.",
        progress: "Zwölf waren es gestern. Ich will nicht wissen, was beim nächsten geschieht.",
        complete: "Heute Abend kam kein einziger Schlag. Ich habe trotzdem gezählt, aus Gewohnheit, und bin bei null geblieben. Das Herdfeuer bei Liora brennt höher, sagen sie. Ich glaube es ihnen.",
        objs: &[Obj::Kill { enemies: &[Vesper], count: 1, label: "Turmherrin Serane bezwungen" }],
        ..q(Q::DuskTower, "Zwölf Schläge", 58, Dusk, Npc::Ilvy, Npc::Ilvy)
    },
    QuestDef {
        prereq: &[Q::ToLetztlicht], gold: 2400, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Legs, Slot::Hands]),
        text: "Als die Glut absackte, kam aus dem versunkenen Hof einer herauf, der nichts Helles neben sich ertrug: Orlak, der Mondlose. Er fraß Lampen, Herdfeuer, zuletzt den Schein vom Himmel. Meine Vorgänger schlossen ihn im Mondlichtgrab ein und legten Albaris zu ihm, das letzte Mondlicht, damit es ihn bannt.\n\nAlbaris verblasst. Die Silberwitwe, die über beide wachen soll, weint nur noch. Geht hinein, mit Gefährten, und macht Orlak ein Ende, ehe er herauskommt.",
        summary: "Bezwingt Orlak, den Mondlosen, im Mondlichtgrab südlich des Mondsees.",
        progress: "Der Schein aus dem Grab wird fahler. Viel Zeit lässt Albaris uns nicht mehr.",
        complete: "Orlak ist nicht mehr, und Albaris ist frei. Ich habe den Schein aus dem Grab aufsteigen sehen wie Rauch, nur heller. Schaut heute Nacht hinauf – ich glaube, da oben fehlt ein Stück weniger.",
        objs: &[Obj::Kill { enemies: &[Sorn], count: 1, label: "Orlak bezwungen" }],
        ..q(Q::MoonGrave, "Hunger im Mondlichtgrab", 60, Dusk, Npc::Mondrik, Npc::Mondrik)
    },
    QuestDef {
        prereq: &[Q::Umbrael], story: true, gold: 12000, xp_mult: 1.0, tier: RewardTier::Epic, rep: 1500, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head, Slot::Trinket]),
        text: "Die Krone des Zwielichts steht offen. Vor Euch liegen Torwächter Harm, die Schattenzwillinge, der Frührotfresser, Hofmagierin Calwen und Dämmerritter Hadrec. Dahinter, auf dem Thron aus Dämmerglas, sitzt Thymera und hält die Glut für einen König fest, der keinen Leib mehr hat.\n\nUnter ihrem Thron liegt der Schacht, durch den er die Glut einst heraufzwingen wollte. Dort muss der Urfunke hinab. Alle drei Städte schicken ihre Besten mit. Und, Glutgeweckter – der Schacht wird etwas von Euch verlangen. Ihr wisst, was.",
        summary: "Bezwingt Thymera, die Dämmerkönigin, im Schlachtzug Die Krone des Zwielichts.",
        progress: "Der Thron glimmt bis hierher. Sie weiß, dass Ihr kommt, und sie geht nicht fort.",
        complete: "… Dreht Euch um, Glutgeweckter. Nach Osten.\n\nEin roter Rand über dem Meer, und er wird breiter. Der Urfunke liegt wieder im Schacht, die Glut steht, wo sie hingehört, und der Aschenfürst hat nichts mehr, woran er ziehen könnte. Es fällt keine Asche mehr. In Flutwacht sind die Perlen warm, schreibt Maris, und Hagen meldet, dass der Titan ruhig atmet.\n\nIhr habt den Funken aus dem eigenen Leib dazugelegt, ich habe es gesehen. Was Euch jetzt wärmt, ist dieselbe Glut, die uns alle wärmt. Nehmt das hier. Ascharon hat wieder einen Morgen, und er ist Euer Werk.",
        objs: &[Obj::Kill { enemies: &[Nyxara], count: 1, label: "Thymera bezwungen" }],
        ..q(Q::DawnReturns, "Der Funke kehrt heim", 60, Dusk, Npc::Elowen, Npc::Elowen)
    },
    // ==================================================================== Tagesquests der Splitterwacht
    QuestDef {
        prereq: &[Q::RiftInTheSky], min_level: 40,
        text: "Die Krähen kommen jeden Tag wieder, und jeden Tag beißen sie neue Taue durch. Und die Donnerlöwen auf der Federsteppe werden dreister, je öfter der Riss flackert.\n\nHaltet uns die Taue heil: acht Krähen westlich des Tores, vier Löwen auf der Federsteppe. Morgen wieder. Die Splitterwacht zahlt in Gold und in Glutmarken.",
        summary: "Tagesquest: Erlegt 8 Gewitterkrähen westlich von Wolkenhorst und 4 Donnerlöwen auf der Federsteppe.",
        progress: "Taue sind teuer. Krähen sind billig. Das Verhältnis gefällt mir nicht.",
        complete: "Die Harfen klingen. Für heute. Danke – und bis morgen.",
        objs: &[
            Obj::Kill { enemies: &[StormCrow], count: 8, label: "Gewitterkrähen erlegt" },
            Obj::Kill { enemies: &[CloudLion], count: 4, label: "Donnerlöwen erlegt" },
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
        text: "Die Wirbelgeister östlich der Stadt sammeln sich, wenn der Riss flackert, und rütteln an den Ankerrunen. Eine Rune hält viel aus. Aber nicht jeden Tag einen Sturm.\n\nZerstreut acht von ihnen, bevor sie sich zu etwas Größerem zusammenballen.",
        summary: "Tagesquest: Zerstreut 8 Wirbelgeister östlich von Wolkenhorst.",
        progress: "Sie zerfallen in Wind, wenn sie fallen. Und kommen morgen wieder.",
        complete: "Die Runen glühen ruhig. Für heute hält das Land. Morgen sehen wir weiter.",
        objs: &[Obj::Kill { enemies: &[StormSpirit], count: 8, label: "Wirbelgeister zerstreut" }],
        area: area(1000.0, -760.0, 30.0),
        ..dq(Q::DailySkySpirits, "Gebundene Stürme", 42, Sky, Npc::Solveig)
    },
    QuestDef {
        prereq: &[Q::ToFarnwacht],
        text: "Kesselwacht isst Fleisch. Viel Fleisch. Und das beste Fleisch läuft auf zwei Beinen durch den Farn nordwestlich der Stadt und beißt zurück.\n\nBringt mir sechs Stück Zwickechsenfleisch. Jeden Tag. So ist das hier im Kessel: Wer jagt, isst.",
        summary: "Tagesquest: Bringt Okoro 6 Stück Zwickechsenfleisch von den Zwickechsen nordwestlich von Kesselwacht.",
        progress: "Kleine Echsen, kleine Stücke. Jagt mehr.",
        complete: "Gutes Fleisch. Heute Abend ist Kesselwacht satt – und satte Jäger sind gute Jäger.",
        objs: &[Obj::Collect { key: "q_snappermeat", name: "Zwickechsenfleisch", glyph: Glyph::Food, count: 6, from: &[Snapper], chance: 0.6 }],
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
        text: "Die Trommeln sind zerschlagen, aber die Schuppenjäger schnitzen neue. Jeden Tag kommen welche aus dem Farn im Südwesten und lauern an der Straße.\n\nDrängt sie zurück. Acht von ihnen, jeden Tag, bis sie es leid sind.",
        summary: "Tagesquest: Erschlagt 8 Schuppenjäger südwestlich von Kesselwacht.",
        progress: "Sie werfen Speere aus dem Farn. Geht nicht in gerader Linie.",
        complete: "Acht weniger. Die Straße ist frei, bis morgen. Gut gejagt.",
        objs: &[Obj::Kill { enemies: &[LizardHunter], count: 8, label: "Schuppenjäger erschlagen" }],
        area: area(660.0, 820.0, 28.0),
        ..dq(Q::DailyPrimalHunters, "Speere im Farn", 44, Primal, Npc::Okoro)
    },
    QuestDef {
        prereq: &[Q::ToMyzelheim],
        text: "Die Ameisen tragen immer noch violette Sporen, wenn auch weniger. Jede Ameise, die wir aufhalten, ist ein Stück Myzel, das bleibt.\n\nTötet zehn Moderameisen nordöstlich der Stadt.",
        summary: "Tagesquest: Tötet 10 Moderameisen nordöstlich von Pilzheim.",
        progress: "Das Myzel zählt mit. Es ist dankbar.",
        complete: "Zehn. Das Myzel hat jeden einzelnen gespürt. Bis morgen.",
        objs: &[Obj::Kill { enemies: &[MyceliumAnt], count: 10, label: "Moderameisen getötet" }],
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
        text: "Die Schimmelnovizen kehren jeden Tag an die Quellen im Faulwassergrund zurück, mit neuen Flaschen und neuen Liedern. Isel sagt, man müsse sie lehren, dass es dort nichts mehr zu holen gibt.\n\nLehrt es acht von ihnen.",
        summary: "Tagesquest: Erschlagt 8 Schimmelnovizen im Faulwassergrund südwestlich von Pilzheim.",
        progress: "Sie lernen langsam. Wiederholt die Lektion.",
        complete: "Die Quellen bleiben klar. Für heute. Danke – das Myzel trinkt mit.",
        objs: &[Obj::Kill { enemies: &[SporeCultist], count: 8, label: "Schimmelnovizen erschlagen" }],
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
        text: "Die Facettengolems südwestlich der Stadt wachsen nach, wie Kristalle eben nachwachsen. Und jeder neue Golem singt den falschen Ton ein wenig mit.\n\nZerschlagt sechs, bevor sie zu viele werden.",
        summary: "Tagesquest: Zerschlagt 6 Facettengolems südwestlich von Glashall.",
        progress: "Sie fallen in Scherben. Lasst die Scherben liegen, sie stechen.",
        complete: "Sechs Golems in Scherben. Dorian wird um die Kerne betteln. Lasst ihn.",
        objs: &[Obj::Kill { enemies: &[CrystalGolem], count: 6, label: "Facettengolems zerschlagen" }],
        area: area(-880.0, -640.0, 30.0),
        ..dq(Q::DailyCrystalGolems, "Scherben vor dem Hort", 48, Crystal, Npc::Seraphine)
    },
    QuestDef {
        prereq: &[Q::ToSternenanker],
        text: "Jede Nacht kriechen neue Schemen aus der Tiefe ans Moorufer, nördlich des Lichtpfads. Jede Nacht treiben wir sie zurück. So ist das am Rand der Welt.\n\nAcht, Glutgeweckter. Wie gestern. Wie morgen.",
        summary: "Tagesquest: Treibt 8 Aschenschemen am Moorufer nördlich des Lichtpfads zurück.",
        progress: "Sie vergessen nie, wie es oben war. Darum kommen sie wieder.",
        complete: "Der Pfad ist frei. Für heute. Die Splitterwacht dankt Euch.",
        objs: &[Obj::Kill { enemies: &[VoidShade], count: 8, label: "Aschenschemen zurückgetrieben" }],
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
        text: "Die Schweifquallen auf dem Nebelwirbel vermehren sich, wenn die Tiefe unruhig ist – und die Tiefe ist immer unruhig. Wenn sie zu viele werden, treiben sie auf die Brücken.\n\nErlegt acht auf dem Nebelwirbel, nördlich des Ankers.",
        summary: "Tagesquest: Erlegt 8 Schweifquallen auf dem Nebelwirbel nördlich des Sternenstegs.",
        progress: "Sie leuchten heller, kurz bevor sie zucken.",
        complete: "Acht weniger, und die Brücken sind frei. Vela wird es Euch danken – sie dankt allen, die ihr die Brücken freihalten.",
        objs: &[Obj::Kill { enemies: &[AstralJelly], count: 8, label: "Schweifquallen erlegt" }],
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
        text: "Die Toten auf dem Feld der Gefallenen stehen jeden Tag wieder auf, solange Runen fehlen. Jeden Tag legen wir sie zurück.\n\nAcht Hünenknechte. So ist das in Riesenwacht.",
        summary: "Tagesquest: Legt 8 Hünenknechte auf dem Feld der Gefallenen zur Ruhe.",
        progress: "Sie waren Krieger. Gebt ihnen einen Kriegertod.",
        complete: "Sie liegen. Bis morgen. Die Dämmerwacht dankt Euch.",
        objs: &[Obj::Kill { enemies: &[BoneWarrior], count: 8, label: "Hünenknechte zur Ruhe gelegt" }],
        area: area(-972.0, -242.0, 24.0),
        ..dq(Q::DailyTitanBones, "Ruhe für die Gefallenen", 54, Titan, Npc::Hagen)
    },
    QuestDef {
        prereq: &[Q::RuneReader], gold: 1600,
        text: "Jeder Runenknochen, den wir aufheben, ist einer, den die Schädelrufer nicht bekommen. Und jede Rune, die ich lese, ist eine Kette, die ich neu knüpfen kann.\n\nSechs Runenknochen vom Feld der Gefallenen. Jeden Tag.",
        summary: "Tagesquest: Sammelt 6 Runenknochen auf dem Feld der Gefallenen.",
        progress: "Die glühenden zuerst. Die sind am gefährlichsten.",
        complete: "Sechs Knochen, sechs neue Ketten. Der Titan schläft ein wenig fester.",
        objs: &[Obj::Gather { node: NodeKind::RuneBone, count: 6, label: "Runenknochen gesammelt" }],
        area: area(-965.0, -235.0, 24.0),
        ..dq(Q::DailyTitanRunes, "Neue Ketten", 55, Titan, Npc::Thyra)
    },
    QuestDef {
        prereq: &[Q::GlimmerDust], gold: 1700,
        text: "Die Schummerfliegen im Glimmergrund werden jede Nacht mehr, und wenn sie zu viele werden, fliegen sie in die Stadt und fressen die Laternen.\n\nAcht, bevor sie Abendglut erreichen.",
        summary: "Tagesquest: Erlegt 8 Schummerfliegen im Glimmergrund.",
        progress: "Sie zucken, bevor sie blitzen.",
        complete: "Acht weniger, und die Laternen brennen. Für heute.",
        objs: &[Obj::Kill { enemies: &[GloomMoth], count: 8, label: "Schummerfliegen erlegt" }],
        area: area(-845.0, 350.0, 24.0),
        ..dq(Q::DailyDuskMoths, "Licht für die Laternen", 57, Dusk, Npc::Elowen)
    },
    QuestDef {
        prereq: &[Q::MoonBlossoms], gold: 1800,
        text: "Jede Mondblüte, die wir pflücken, bevor die Trüblichter sie leertrinken, ist ein wenig Licht für Abendglut. Wir sammeln es in Glaskugeln, für den Tag, an dem der Morgen zurückkehrt.\n\nSechs Blüten vom Ufer des Mondsees. Jeden Tag.",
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
        text: "Kaufen könnt Ihr in Kohlstatt bald nichts mehr, die Händler meiden die Aschestraßen. Wer hier etwas braucht, macht es selbst.\n\nDas Tal gibt noch her: Silberblatt, Kupfer, Eichen, die der Aschefall gefällt hat. Holt mir drei Büschel Silberblatt, zwei Brocken Kupfererz und zwei Scheite Eichenholz, dann zeige ich Euch den Rest.\n\n(Sammelstellen erscheinen auf der Minikarte als farbige Punkte: Kräuter grün, Erz orange, Holz braun.)",
        summary: "Holt aus dem Glimmtal 3× Silberblatt, 2× Kupfererz und 2× Eichenholz.",
        progress: "Silberblatt steht an den Wegrändern, Kupfer steckt in den Felsen westlich von hier.",
        complete: "Das reicht für den Anfang. Nun schlagt Euer Menü auf und geht zu „Handwerk“: Dort macht Ihr aus dem Gesammelten Tränke, Elixiere und Essen, mit Übung auch Waffen und Rüstungen. Mit jedem Stück, das Ihr fertigt, werdet Ihr besser darin.",
        objs: &[
            Obj::Gather { node: NodeKind::Silverleaf, count: 3, label: "Silberblatt gesammelt" },
            Obj::Gather { node: NodeKind::CopperVein, count: 2, label: "Kupfererz abgebaut" },
            Obj::Gather { node: NodeKind::OakLog, count: 2, label: "Eichenholz geschlagen" },
        ],
        // (no circle on the map: the spots show as dots of their own)
        ..q(Q::Crafting, "Was das Tal noch hergibt", 3, Meadow, Npc::Helga, Npc::Helga)
    },
    // ==================================================================== Die Abenteurergilde
    QuestDef {
        gold: 20, min_level: 3,
        text: "Der aus dem Riss – ich hatte Euch größer erwartet. Hört zu: Unter dem Land liegen die Aschentiefen, und manche Halle dort verschluckt jeden, der allein kommt. Ein Funke im Leib ändert daran nichts.\n\nDarum gibt es die Abenteurergilde. Hagen hält den Schild, Schwester Ilvy flickt, was er nicht abfängt, und Fenn, Liora und Garrek teilen aus. Sie gehen mit, wenn Ihr sie ruft.\n\nFährtenleserin Ina steht für uns am Eingang der Heulbaue, an der Nordstraße nordwestlich des Dorfes. Meldet Euch bei ihr. Vor jeder anderen Halle im Land findet Ihr ebenfalls einen von uns.",
        summary: "Meldet Euch bei Fährtenleserin Ina am Eingang der Heulbaue nordwestlich von Kohlstatt.",
        complete: "Odila schickt Euch, das sehe ich an Eurem Gesicht – sie sagt jedem, er sei zu klein. Unter uns liegen die Heulbaue, und was darin heult, wird nicht leiser. Sucht Euch Eure Gruppe aus, dann steigen wir ab.",
        objs: &[Obj::Talk { npc: Npc::Ina, label: "Mit Fährtenleserin Ina gesprochen" }],
        area: area(-291.0, 52.0, 10.0),
        ..q(Q::Guild, "Niemand steigt allein", 4, Meadow, Npc::Odila, Npc::Ina)
    },
    // ==================================================================== Die Salzgrotte
    QuestDef {
        gold: 120, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 13,
        text: "Die oberen Kammern der Gischtgrotte hält Murrik, der Bootsmann von Dornhals. Dort lagert, was sie von den Wracks und aus unseren Speichern geholt haben, zwischen Kisten mit der schwarzen Hand.\n\nKommt Ihr ihm nah, wirft er Pulverfässer, und wird es knapp, schreit er seine Leute herbei. Bleibt weg von allem, was zischt.",
        summary: "Besiegt Bootsmann Murrik in der Gischtgrotte.",
        progress: "Solange er dort oben hockt, kommt keiner tiefer hinein.",
        complete: "Murrik wirft nichts mehr? Dann lasse ich die Speicherware heraustragen und die Kultkisten versenken. Saubere Arbeit, von Euch allen.",
        objs: &[Obj::Kill { enemies: &[Grollo], count: 1, label: "Bootsmann Murrik besiegt" }],
        ..q(Q::GrottoSalt, "Murriks Stapelplatz", 15, Coast, Npc::Maike, Npc::Maike)
    },
    QuestDef {
        gold: 120, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 13,
        text: "Weiter unten, wo die Grotte halb vollgelaufen ist, haust Ondara, die Perlmutthexe. Zwei meiner Kundschafter haben ihr zugehört. Sie gehen jetzt mit den Ertrunkenen.\n\nWo sie hinzeigt, überfriert der Boden. Wer darauf stehen bleibt, bleibt stehen.",
        summary: "Besiegt die Perlmutthexe Ondara in der Gischtgrotte.",
        progress: "Zählt beim Kämpfen laut, das hilft gegen ihr Lied.",
        complete: "Kein Ton mehr von unten. Ihre Perlen lasse ich bei den Toten, denen hat sie sie abgenommen. Bis auf eine. Die habt Ihr Euch redlich geholt.",
        objs: &[Obj::Kill { enemies: &[Nerissa], count: 1, label: "Perlmutthexe Ondara besiegt" }],
        ..q(Q::GrottoPearls, "Gesang im stehenden Wasser", 15, Coast, Npc::Maike, Npc::Maike)
    },
    QuestDef {
        gold: 200, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 14, prereq: &[Q::GrottoSalt],
        text: "Am Grund der Gischtgrotte, wo Fels und Meer sich treffen, hat sich einer einen Thron aus Muscheln gebaut. Ulmgar. Er ging vor langer Zeit mit seinem Schiff unter, und die Glut hielt ihn unten. Nun hält ihn nichts mehr, und das Wasser tut, was er will.\n\nEr schleudert seinen Anker, und rings um ihn steigt die Flut. Trödelt nicht, und lasst Euch nicht auseinandertreiben.",
        summary: "Besiegt Ulmgar, den Ertrunkenen König, am tiefsten Punkt der Gischtgrotte.",
        progress: "Der Wasserstand am Eingang ist wieder eine Handbreit höher.",
        complete: "Das Wasser läuft ab, ich sehe Stufen, die ich nie gesehen habe. Die Gilde schreibt das auf – mit Euren Namen obenan.",
        objs: &[Obj::Kill { enemies: &[Morvath], count: 1, label: "Ulmgar, der Ertrunkene König, besiegt" }],
        ..q(Q::GrottoKing, "Thron aus Muscheln", 16, Coast, Npc::Maike, Npc::Maike)
    },
    // ==================================================================== Die Glutschmiede
    QuestDef {
        gold: 220, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 18,
        text: "Gorwin hat die halbe Feste das Schmieden gelehrt. Als die Essen überkochten, sagte er, die Glut rufe ihn, und ging zu den Rußigen. Jetzt macht er ihnen in der Hammerhalle Hacken und Klingen.\n\nSchlägt er auf, läuft der Stoß durch den Boden. Und facht er die Esse an, steht der Boden in Flammen.",
        summary: "Besiegt Essenmeister Gorwin in der Schlackenesse.",
        progress: "Ich höre ihn bis hierher. Drei Schläge, Pause, drei Schläge.",
        complete: "Still. Er war ein guter Meister, ehe er hinhörte. Aus seiner Halle kommt jetzt wenigstens kein Kultstahl mehr.",
        objs: &[Obj::Kill { enemies: &[Ferrox], count: 1, label: "Essenmeister Gorwin besiegt" }],
        ..q(Q::ForgeHammer, "Schläge aus der Hammerhalle", 20, Ashen, Npc::Torvin, Npc::Torvin)
    },
    QuestDef {
        gold: 220, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 18,
        text: "Im Herz der Esse steht Zunn. Unsere Vorväter zogen ihn aus der Glut, damit das Feuer der Schmiede nie ausgeht. Seit die Rußigen an ihm gepfuscht haben, hält er jeden, der Luft holt, für Brennholz.\n\nZieht er Feuer um sich zusammen, dann rennt. Ruft er Zunderlinge, erschlagt sie, ehe sie wieder bei ihm sind – sie füttern ihn.",
        summary: "Besiegt den Glutwächter Zunn im Herz der Esse.",
        progress: "Der Boden hier ist warm bis durch die Sohlen. Er steht noch.",
        complete: "Aus. Das Herz der Esse war nie kalt, solange einer von uns zurückdenken kann. Besser kalt als in ihren Händen.",
        objs: &[Obj::Kill { enemies: &[Kor], count: 1, label: "Glutwächter Zunn besiegt" }],
        ..q(Q::ForgeHeart, "Der Wächter, der sich umdrehte", 20, Ashen, Npc::Torvin, Npc::Torvin)
    },
    QuestDef {
        gold: 320, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]), min_level: 19, prereq: &[Q::ForgeHammer],
        text: "Ganz unten, in der Ersten Esse, brennt Lohvar. Der Erste Funke, sagen die Alten: das Feuer, an dem die Feste ihre erste Glut entzündet hat. Nur noch Flamme und Wille. Die Rußigen wollen ihn mit hinabnehmen.\n\nEr setzt die Luft über Euch in Brand. Ruft er den Feuersturm, lauft zu ihm hin, nicht fort – in der Mitte, wo er steht, bleibt es ruhig.",
        summary: "Besiegt Lohvar, den Ersten Funken, in der Ersten Esse.",
        progress: "Eure Brauen sind angesengt. Dann wart Ihr schon nah dran.",
        complete: "Er ist niedergebrannt und doch nicht fort. Seht auf Eure Waffe, die Schneide glimmt. Ich glaube, er hat sich ausgesucht, bei wem er bleibt.",
        objs: &[Obj::Kill { enemies: &[Ignivar], count: 1, label: "Lohvar, der Erste Funke, besiegt" }],
        ..q(Q::ForgeSpark, "Was in der Ersten Esse brennt", 21, Ashen, Npc::Torvin, Npc::Torvin)
    },
    // ==================================================================== Die Eisherzkaverne
    QuestDef {
        gold: 300, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 22, prereq: &[Q::Ysolde],
        text: "In der Frostkernkaverne hat sich Bjargul eingenistet, der mächtigste Reiftroll der Zacken. Er schleppt hinein, was er draußen erschlägt, und stapelt es wie Brennholz. Seine Eisbrocken sind groß wie Scheunentore.\n\nHolt er aus, weg da. Fängt er an zu toben, noch weiter weg.",
        summary: "Steigt in die Frostkernkaverne und besiegt Bjargul den Reiftroll.",
        progress: "Bei Westwind hört man ihn in der Kaverne poltern.",
        complete: "Bjargul liegt? Dann treiben die Hirten morgen wieder aus, und ich muss keine Stiefel mehr aus dem Schnee lesen.",
        objs: &[Obj::Kill { enemies: &[Hrimgar], count: 1, label: "Bjargul der Reiftroll besiegt" }],
        ..q(Q::FrostTrollQ, "Der Sammler in der Kaverne", 24, Frost, Npc::Eirik, Npc::Eirik)
    },
    QuestDef {
        gold: 300, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 22, prereq: &[Q::Ysolde],
        text: "Im Spiegelsaal der Kaverne sitzt Eirunn. Sie diente Hjelva und sammelte für sie, was den Erfrorenen an Wärme blieb. Ihre Herrin ist gefallen, doch Eirunn sammelt weiter – und näht sich aus den Seelen einen Mantel.\n\nSie lässt Schnee vom Gewölbe stürzen und hetzt die Seelen auf Euch. Zerschlagt sie, anders kommen sie nicht frei.",
        summary: "Besiegt im Spiegelsaal der Frostkernkaverne die Geistweberin Eirunn.",
        progress: "Es summt aus dem Saal. Wie ein Wiegenlied, nur falsch.",
        complete: "Der Mantel ist aufgetrennt, Faden für Faden. Eben zog ein warmer Hauch aus der Kaverne. Das waren sie, glaube ich.",
        objs: &[Obj::Kill { enemies: &[Ylva], count: 1, label: "Geistweberin Eirunn besiegt" }],
        ..q(Q::FrostSouls, "Ein Mantel aus Erfrorenen", 24, Frost, Npc::Eirik, Npc::Eirik)
    },
    QuestDef {
        gold: 450, xp_mult: 2.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 23, prereq: &[Q::FrostTrollQ],
        text: "König Hrodvar saß über diesen Gipfeln, als noch niemand von Weißwacht sprach. Er erfror auf seinem Thron, und weil hier oben nichts mehr die Toten ruhen lässt, sitzt er noch immer dort und hält Hof für ein Heer aus Knochen.\n\nEr zieht Ringe aus Eis um sich und ruft seine Krieger aus dem Boden. Ruft er aber den Winter selbst, lauft zu ihm hin, nicht fort: Nur dicht bei ihm gefriert nichts.",
        summary: "Besiegt König Hrodvar, den Erstarrten, auf dem Thron des Frosts in der Frostkernkaverne.",
        progress: "Das Eisherz pocht. Legt die Hand an die Wand, dann spürt Ihr es.",
        complete: "Er ist vom Thron gefallen und liegen geblieben, wie es sich für Tote gehört. Das Pochen hat aufgehört. In Weißwacht dichten sie schon – macht Euch auf viele Strophen gefasst.",
        objs: &[Obj::Kill { enemies: &[Skarn], count: 1, label: "König Hrodvar besiegt" }],
        ..q(Q::FrostKing, "Der König, der nicht auftaut", 25, Frost, Npc::Eirik, Npc::Eirik)
    },
    // ==================================================================== Die Schleierfeste
    QuestDef {
        gold: 450, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]), min_level: 27,
        text: "Den Hexenturm der Qualmfeste hält Moorhexe Murga. Wo sie hinzeigt, fängt der Boden an zu schwelen, und was dann noch steht, überlässt sie ihren Kröten.\n\nGlimmt es unter Euren Stiefeln, tretet sofort heraus.",
        summary: "Besiegt die Moorhexe Murga im Hexenturm der Qualmfeste.",
        progress: "Aus dem Turm quakt es noch. Also lebt sie.",
        complete: "Der Turm schweigt. Damit steht uns das Innere der Feste offen.",
        objs: &[Obj::Kill { enemies: &[Grauna], count: 1, label: "Moorhexe Murga besiegt" }],
        ..q(Q::VeilWitch, "Der Turm der Kröten", 29, Moor, Npc::Celia, Npc::Celia)
    },
    QuestDef {
        gold: 450, xp_mult: 1.6, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 27,
        text: "Unten im Kerker der Feste haust Dorrak, den sie Ghulschlächter nennen. Der Kult ließ ihn die Gefangenen bewachen, bis der Ruß ihn fraß. Geblieben sind Magen und Beil.\n\nEr springt den an, der am weitesten von ihm steht. Und jede Wunde macht ihn flinker.",
        summary: "Besiegt Dorrak den Ghulschlächter im Kerker der Qualmfeste.",
        progress: "Nachts hört man unten das Beil. Tack. Tack.",
        complete: "Das Beil ist still. Mein Orden holt die Toten aus dem Kerker und gibt ihnen ein Grab, das hält.",
        objs: &[Obj::Kill { enemies: &[Brak], count: 1, label: "Dorrak der Ghulschlächter besiegt" }],
        ..q(Q::VeilButcher, "Hunger im Kerker", 29, Moor, Npc::Celia, Npc::Celia)
    },
    QuestDef {
        gold: 700, xp_mult: 2.5, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Head]), min_level: 28, prereq: &[Q::VeilWitch, Q::Vael],
        text: "Rußfürstin Mirvane. Sevrik trug Tharvolds Schlüssel, sie verwahrt, was der Rußkult dem Land genommen hat: Saatgut, Glocken, Schmiedeeisen, das Silber ganzer Dörfer, alles in dieser Feste gestapelt, um es eines Tages der Glut hinterherzuwerfen. Freiwillig rückt sie keinen Nagel heraus.\n\nSie wirft Rußschatten, unter denen der Boden aufplatzt, und ruft ihre Ritter. Zieht sie aber das Dunkel um sich zusammen, rennt dorthin, wo noch Licht ist. Wer im Finstern steht, steht nicht lange.",
        summary: "Dringt in den Thronsaal der Qualmfeste vor und besiegt Rußfürstin Mirvane.",
        progress: "Verlauft Euch nicht. Der Thronsaal liegt ganz hinten.",
        complete: "Mirvane ist gefallen, und die Feste hat kein Herz mehr. Mein Orden bringt alles zurück in die Dörfer, Wagen für Wagen – Euer Anteil liegt schon bereit. Und fragt bei der Gilde nach dem Glutpfad: Wer das hier geschafft hat, dem zeigt man ihn.",
        objs: &[Obj::Kill { enemies: &[Morwen], count: 1, label: "Rußfürstin Mirvane besiegt" }],
        ..q(Q::VeilHeart, "Was der Kult gehortet hat", 30, Moor, Npc::Celia, Npc::Celia)
    },
    // ==================================================================== Der Glutpfad
    QuestDef {
        gold: 800, xp_mult: 1.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]), min_level: 30,
        text: "Stufe 30. Damit seid Ihr weiter gekommen als die meisten, die bei mir angefangen haben. Oben im Land wartet noch genug, das Euch umbringen will, aber die Aschentiefen haben eine zweite Seite, die ich Anfängern verschweige.\n\nBetretet einen Dungeon heroisch: Jeder Gegner steht dann mindestens auf Stufe 30 und schlägt härter zu, als Ihr es gewohnt seid. Wer das übersteht, dem öffne ich den Glutpfad. Dort steigt Ihr Stufe um Stufe tiefer, gegen die Uhr und ohne Ende, und je tiefer, desto besser die Beute.",
        summary: "Schließt einen Dungeon Eurer Wahl heroisch ab (der Glutpfad zählt auch).",
        progress: "Heroisch verzeiht wenig. Nehmt Leute mit, die Ihr leiden könnt.",
        complete: "Ihr steht noch, also steht Euch der Glutpfad offen. Für Glutmarken werten wir Eure Ausrüstung auf. Und Ihr kommt wieder, das sehe ich Euch an.",
        objs: &[Obj::Clear { dungeon: None, heroic: true, count: 1, label: "Dungeon heroisch bezwungen" }],
        ..q(Q::EmberPath, "Wo die Hallen härter werden", 30, Meadow, Npc::Odila, Npc::Odila)
    },
    QuestDef {
        gold: 2000, xp_mult: 1.0, tier: RewardTier::Epic, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]), min_level: 30, prereq: &[Q::EmberPath],
        text: "Eine bezwungene Halle beweist Mut, mehr nicht. Vier gelten bei uns als die großen: die Gischtgrotte, die Schlackenesse, die Frostkernkaverne und die Qualmfeste. Nehmt Euch jede davon heroisch oder auf dem Glutpfad vor.\n\nWer alle vier schafft, den führt die Gilde als Meister des Glutpfads.",
        summary: "Bezwingt Gischtgrotte, Schlackenesse, Frostkernkaverne und Qualmfeste heroisch oder auf dem Glutpfad.",
        progress: "Vier Namen stehen auf meiner Liste. Hinter wie vielen darf ich einen Strich machen?",
        complete: "Alle vier. Den letzten Meister des Glutpfads habe ich eingetragen, als mein Haar noch dunkel war. Der Name gehört Euch – und der Pfad führt weiter hinab, wenn Ihr noch nicht genug habt.",
        objs: &[
            Obj::Clear { dungeon: Some(DungeonId::Grotto), heroic: true, count: 1, label: "Gischtgrotte (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Forge), heroic: true, count: 1, label: "Schlackenesse (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Frost), heroic: true, count: 1, label: "Frostkernkaverne (heroisch)" },
            Obj::Clear { dungeon: Some(DungeonId::Veil), heroic: true, count: 1, label: "Qualmfeste (heroisch)" },
        ],
        ..q(Q::EmberPathMaster, "Vier Hallen, vier Siege", 30, Meadow, Npc::Odila, Npc::Odila)
    },
    // ==================================================================== v7: the sixteen new halls
    QuestDef {
        gold: 60, min_level: 3, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Legs]),
        text: "Diese Fährten gefallen mir nicht. Die Wölfe des Hains tragen ihre Beute hinunter in die Baue und rühren sie selbst nicht an. Dort unten liegt Rußmähne, die Rudelmutter, hoch wie ein Kalb und grau von Ruß.\n\nSteigt mit Eurer Gruppe hinab und besiegt sie. Hebt sie den Kopf zum Heulen, dann macht Euch bereit: Darauf kommt das Rudel.",
        summary: "Steigt in die Heulbaue hinab und besiegt Rußmähne, die Rudelmutter.",
        progress: "Die Fährten führen noch immer nur hinein.",
        complete: "Kein Heulen mehr von unten. Morgen sind die Wölfe im Hain wieder Wölfe, hungrig und feige, wie es sich gehört. Saubere Arbeit, von Euch allen.",
        objs: &[Obj::Kill { enemies: &[Graumaehne], count: 1, label: "Rußmähne, die Rudelmutter, besiegt" }],
        ..q(Q::DenMother, "Das Heulen unter dem Hain", 6, Meadow, Npc::Ina, Npc::Ina)
    },
    QuestDef {
        gold: 70, min_level: 4, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Head, Slot::Shoulders, Slot::Chest]),
        text: "Die Müllersleute habe ich selbst begraben, und jeder lag, wie er sollte. Seit Asche aus der Gruft quillt, liegt keiner mehr. Zwischen ihnen geht einer um, den ich nie begraben habe: der Sackschlepper.\n\nSteigt in die Mahlsteingruft und besiegt ihn. Eher ruht da unten keiner.",
        summary: "Steigt in die Mahlsteingruft und besiegt den Sackschlepper.",
        progress: "Die Mühle klappert noch. Er ist also noch unterwegs.",
        complete: "Dann ist er fort. Ich schaufle die Gräber wieder zu und hoffe, diesmal halten sie. Habt Dank – von mir und von denen da unten.",
        objs: &[Obj::Kill { enemies: &[Sackmann], count: 1, label: "Sackschlepper besiegt" }],
        ..q(Q::MillTerror, "Den ich nie begraben habe", 7, Meadow, Npc::Matthis, Npc::Matthis)
    },
    QuestDef {
        gold: 100, min_level: 8, prereq: &[Q::SilkMother], xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Head, Slot::Feet]),
        text: "Moosbart schickt Euch, und Zirrha ist tot? Gut. Vielleicht hört er mir jetzt zu. Ich wache seit sechs Jahren an diesem Loch, und jedes Jahr kriecht mehr heraus, und Größeres. Unten ist es warm vom Ruß, und im Warmen hockt Nesska, die Königin des Schlunds, auf Eiern so dick wie Mostfässer.\n\nSteigt hinab und erschlagt sie, sonst spinnt sie uns den Wald zu.",
        summary: "Besiegt Nesska, Königin des Schlunds, tief im Gespinstschlund.",
        progress: "Gestern hing ein Faden quer über die Straße. Dick wie mein Daumen.",
        complete: "Kein Scharren mehr von unten. Sechs Jahre habe ich darauf gewartet, dass es in diesem Loch still wird.",
        objs: &[Obj::Kill { enemies: &[Zyrra], count: 1, label: "Nesska besiegt" }],
        ..q(Q::SilkQueen, "Was im Gespinstschlund brütet", 10, Forest, Npc::Brisa, Npc::Brisa)
    },
    QuestDef {
        gold: 110, min_level: 8, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Legs]),
        text: "Kaum war meine Wache aus der Grenzfeste abgezogen, saß Radbod darin und hieß sich Baron. Er plündert die Nordstraße, und wen er lebend fängt, verkauft er den Rußigen für ihre Gruben.\n\nGeht nicht allein. Holt ihn aus meiner Halle.",
        summary: "Dringt mit einer Gruppe in die Raubritterfeste ein und besiegt Räuberbaron Radbod.",
        progress: "Aus meinem Kamin steigt immer noch sein Rauch.",
        complete: "Radbod liegt? Dann ist die Nordstraße wieder eine Straße und kein Hinterhalt. Die Feste holt sich die Wache zurück, sobald ich genug Leute beisammen habe.",
        objs: &[Obj::Kill { enemies: &[Ottokar], count: 1, label: "Räuberbaron Radbod besiegt" }],
        ..q(Q::RobberBaron, "Ein Stuhl in fremder Halle", 11, Forest, Npc::Volker, Npc::Volker)
    },
    QuestDef {
        gold: 140, min_level: 11, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Ring, Slot::Trinket]),
        text: "In den Tidenkatakomben unter dem Leuchtturm liegen unsere Seeleute, meiner auch. Seit die Glut zu tief liegt, pfeift Kapitän Krustenbart sie Nacht für Nacht aus den Nischen wie zur Ausfahrt.\n\nLegt ihn hin, dann legen sich die anderen auch. Und passt auf, wenn er das Wasser hereinruft.",
        summary: "Besiegt Kapitän Krustenbart in den Tidenkatakomben.",
        progress: "Geht, ehe die Flut die unteren Gänge füllt.",
        complete: "Kein Pfeifen mehr. Dann liegt meiner wieder, wo ich ihn hingebettet habe. Habt Dank.",
        objs: &[Obj::Kill { enemies: &[Salzbart], count: 1, label: "Kapitän Krustenbart besiegt" }],
        ..q(Q::SaltbeardsRest, "Alle Mann an Deck", 14, Coast, Npc::Hedda, Npc::Hedda)
    },
    QuestDef {
        gold: 180, min_level: 15, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Shoulders]),
        text: "Die Rußigen stoßen Menschen in den Schmelzschlund, und unten schluckt sie das Schlotherz, ein Klumpen Glut, der zu schlagen begonnen hat.\n\nNoch ein paar Opfer, und die Öde reißt bis zur Feste auf. Steigt hinab und bringt es zum Erlöschen.",
        summary: "Besiegt das Schlotherz im Schmelzschlund.",
        progress: "Ich bin über den Rand gegangen. Die Sohlen kleben.",
        complete: "Es schlägt nicht mehr? Dann hält der Fels. Die Gilde merkt sich, wer dort unten war.",
        objs: &[Obj::Kill { enemies: &[Vulkanherz], count: 1, label: "Schlotherz besiegt" }],
        ..q(Q::HeartOfTheMaw, "Schlotherz", 18, Ashen, Npc::Asra, Npc::Asra)
    },
    QuestDef {
        gold: 230, min_level: 20, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Legs, Slot::Head]),
        text: "In der alten Firnfeste hat sich Eisjarl Isbrand breitgemacht. Schlimmer: Er hat Skjeldur aus dem Eis gehauen, einen Riesen, der dort schlief. Mit jedem Schritt, den der tut, kriecht der Gletscher talwärts.\n\nGeht hinauf, durch die Halle des Eisjarls, und bringt den Riesen zu Fall.",
        summary: "Steigt durch die Firnfeste hinauf und besiegt Skjeldur den Gletscherriesen.",
        progress: "Das Eis knackt im Takt. So geht nur einer.",
        complete: "Der Riese liegt! Das gibt ein Lied mit mindestens zwölf Strophen, und in jeder kommt Ihr vor.",
        objs: &[Obj::Kill { enemies: &[Fjalar], count: 1, label: "Skjeldur besiegt" }],
        ..q(Q::GiantInTheIce, "Wenn der Gletscher geht", 23, Frost, Npc::Eyvind, Npc::Eyvind)
    },
    QuestDef {
        gold: 270, min_level: 24, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Neck, Slot::Trinket, Slot::Ring]),
        text: "Ich bin Novizin bei Bruder Anselm in Rauchfurt, und jeden Abend sprechen wir die Namen der Schwestern von der Abtei. Als vor drei Generationen ihre Flamme kleiner wurde, ließ Äbtissin Hildrun in der Gruft graben, der Glut hinterher, tiefer und tiefer. Was sie fand, war Ruß. Nun schlägt unten die Glocke, obwohl kein Seil mehr daran hängt, und die Schwestern folgen ihr herauf, hungrig wie Ghule.\n\nBringt sie zur Ruhe, und die Äbtissin mit ihnen. Sie hat lange genug gegraben.",
        summary: "Steigt in die Stiftsgruft hinab und besiegt Äbtissin Hildrun.",
        progress: "Hört Ihr? Sie schlägt wieder.",
        complete: "Sie schweigt. Seit ich das Novizenkleid trage, habe ich diese Glocke gehört, jede Nacht. Heute Abend sprechen wir Hildruns Namen mit den anderen, und Euren hänge ich an.",
        objs: &[Obj::Kill { enemies: &[Morgane], count: 1, label: "Äbtissin Hildrun besiegt" }],
        ..q(Q::TheAbbess, "Die Glocke in der Gruft", 27, Moor, Npc::Liesel, Npc::Liesel)
    },
    QuestDef {
        gold: 320, min_level: 29, prereq: &[Q::GoblinEmbers], xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Hands, Slot::Feet]),
        text: "Unter diesem Hügel hat Häuptling Scharthauer die halbe Steppe ausgehöhlt: Gänge, Pulverfässer, Raubgut, Raptoren. Ganz unten sitzt er selbst und schluckt jeden Glutstein, den seine Leute heranschleppen. Sobald der erste Schnee fällt, will er über Funkenwacht herfallen.\n\nSteigt hinab. Als Beweis genügt mir der Zahn, nach dem er heißt.",
        summary: "Steigt in die Scharthauerbaue hinab und besiegt Häuptling Scharthauer.",
        progress: "Schwefel in der Luft. Die mischen da unten schon wieder.",
        complete: "Krumm wie eine Sichel – das ist er. Das Kopfgeld habt Ihr Euch verdient, und die Wacht kann über den Winter ruhig schlafen.",
        objs: &[Obj::Kill { enemies: &[Krummzahn], count: 1, label: "Häuptling Scharthauer besiegt" }],
        ..q(Q::ChiefOfTheWarrens, "Kopfgeld auf einen Zahn", 32, Steppe, Npc::Rask, Npc::Rask)
    },
    QuestDef {
        gold: 330, min_level: 31, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Shoulders, Slot::Legs]),
        text: "Ohne die Glut bleibt kein Toter liegen, auch kein Trollkönig. Im Hügelgrab am Hals der Steppe geht Dolgrund wieder um, der mächtigste von ihnen, und seine Knochenwächter folgen ihm.\n\nSchickt ihn zurück, wo er hingehört.",
        summary: "Steigt ins Trollkönigsgrab und besiegt Trollkönig Dolgrund.",
        progress: "Spürt Ihr den Boden? So klingt es, wenn er einen Schritt tut.",
        complete: "Ruhe im Hügel. Diesmal mauern wir den Eingang zu und stellen ein Licht davor.",
        objs: &[Obj::Kill { enemies: &[Hrungnir], count: 1, label: "Dolgrund besiegt" }],
        ..q(Q::TrollKing, "Ein König steht auf", 33, Steppe, Npc::Gerda, Npc::Gerda)
    },
    QuestDef {
        gold: 340, min_level: 32, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Neck]),
        text: "Mitten im Lianentempel wächst der Ahnenbaum. Die Dryaden nennen ihn Vater. Seit in der Hainmutter der Dryaden ein Funke brennt, ruft er nach ihr, tief im Boden, und jede Wurzel der Wildnis drängt zu ihm hin. In Dampfhain heben sich schon die Beete, und die Pfähle der Palisade stehen schief.\n\nSteigt hinab und fällt ihn. Ich forsche seit Jahren an diesem Baum und hätte nie gedacht, dass ich das einmal sage.",
        summary: "Dringt in den Lianentempel vor und fällt den Ahnenbaum.",
        progress: "Heute früh kam eine Wurzel durch meinen Zeltboden. Wartet nicht zu lange.",
        complete: "Er ist gefallen. Die Wurzeln ziehen sich zurück, nicht heute, aber Jahr um Jahr – Bäume haben es nie eilig.",
        objs: &[Obj::Kill { enemies: &[ErsterBaum], count: 1, label: "Erster Baum gefällt" }],
        ..q(Q::FirstTree, "Wurzeln unter der Palisade", 34, Jungle, Npc::Liv, Npc::Liv)
    },
    QuestDef {
        gold: 350, min_level: 33, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Hands, Slot::Feet, Slot::Shoulders]),
        text: "Unten in der Schwirrgrotte wühlt sich etwas durch das Gestein, dass mir die Fackel wackelt. Die Fledermäuse schwärmen davor ins Freie und fallen über unsere Felder her.\n\nSucht den Grottenrachen und sorgt dafür, dass er aufhört zu wühlen.",
        summary: "Steigt in die Schwirrgrotte hinab und besiegt den Grottenrachen.",
        progress: "Legt die Hand an die Wand. Merkt Ihr, wie es mahlt?",
        complete: "Nichts mehr zu hören. Und seht, die ersten Flatterer ziehen wieder hinein, wo sie hingehören.",
        objs: &[Obj::Kill { enemies: &[Hoehlenschlund], count: 1, label: "Grottenrachen besiegt" }],
        ..q(Q::GrottoMaw, "Was die Flatterer vertreibt", 35, Jungle, Npc::Nuno, Npc::Nuno)
    },
    QuestDef {
        gold: 360, min_level: 34, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Chest, Slot::Head, Slot::Trinket]),
        text: "Im Scherbenpalast lagen die alten Sultane begraben. Seit dem Funkenflug hält einer dort wieder Hof, aus Scherben gefügt. Seine Prophetin holt die Toten aus dem Sand, und nachts ziehen sie in Reihen die Karawanenstraße herauf.\n\nSchlagt den Bruchglassultan in Stücke. Kleine. Er setzt sich sonst wieder zusammen.",
        summary: "Schlagt den Bruchglassultan im Scherbenpalast in Stücke.",
        progress: "Heute Nacht standen sie wieder auf der Straße, Reihe um Reihe. Im Palast wird Hof gehalten.",
        complete: "So klein? Gut. Die Toten auf der Straße sind umgefallen, wo sie standen. Eine Weile gibt das Glas Ruhe – bis es sich wieder an ihn erinnert.",
        objs: &[Obj::Kill { enemies: &[Scherbensultan], count: 1, label: "Bruchglassultan zerbrochen" }],
        ..q(Q::ShardSultan, "Ein Hof aus Scherben", 36, Desert, Npc::Selin, Npc::Selin)
    },
    QuestDef {
        gold: 370, min_level: 35, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::Legs, Slot::Feet, Slot::Ring]),
        text: "Seit der Funke fiel, ist das Nest unter den Dünen warm wie ein Backofen, und die Mutter legt und legt. Jeder Wurf braucht Futter, und Futter fährt hier auf Rädern.\n\nSteigt ins Wühlernest und erlegt die Wühlermutter.",
        summary: "Steigt ins Wühlernest hinab und erlegt die Wühlermutter.",
        progress: "Legt die Hand auf den Sand. Spürt Ihr das Pochen? Sie legt wieder.",
        complete: "Der Sand liegt still. Heute kommt ein Wagenzug an, der gestern noch gefehlt hätte. Die Fuhrleute erfahren nie, wem sie das verdanken. Ich schon.",
        objs: &[Obj::Kill { enemies: &[Wurmmutter], count: 1, label: "Wühlermutter getötet" }],
        ..q(Q::WormMother, "Futter auf Rädern", 37, Desert, Npc::Tariq, Npc::Tariq)
    },
    QuestDef {
        gold: 390, min_level: 37, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Chest, Slot::Shoulders]),
        text: "Tief im Kamm hütet Sengrid die Gelege, Brandschwinges Schwester. Seit der Kult ihr Glut zuträgt, schlüpft jeder Wurf größer, und eines Morgens fliegt er über Wurmhort.\n\nSteigt hinab und macht Sengrid ein Ende.",
        summary: "Tötet Sengrid die Brutmutter in den Gelegekammern.",
        progress: "Legt das Ohr an den Fels. Dieses Knistern sind keine Steine.",
        complete: "Sengrid liegt bei ihren Schalen. Das merkt man bis zum Gipfel hinauf. Soll man dort oben ruhig wissen, dass hier noch gejagt wird.",
        objs: &[Obj::Kill { enemies: &[Schwelgard], count: 1, label: "Sengrid besiegt" }],
        ..q(Q::BroodMother, "Schalen im Fels", 39, Dragon, Npc::Hakon, Npc::Hakon)
    },
    QuestDef {
        gold: 400, min_level: 38, xp_mult: 0.7, tier: RewardTier::Rare, reward: Reward::Choice(&[Slot::MainHand, Slot::Head, Slot::Legs]),
        text: "Ich habe selbst vor Orvashs Kanzel gekniet, also glaubt mir: Der Erzpriester meint, was er sagt. Die Glut sei gerufen worden, und wer ihr den Weg bereite, verbrenne als Erster und Seligster. Dafür füttert er Brandschwinge, mit Funken und mit Gefangenen.\n\nGeht nicht allein. Stürmt die Brandfeste und sorgt dafür, dass er aufhört zu predigen.",
        summary: "Tötet Erzpriester Orvash in der Brandfeste des Lindwurms.",
        progress: "Hört Ihr den Gesang vom Hang? Das Lied kenne ich. Danach wird geopfert.",
        complete: "Still. Zum ersten Mal, seit ich über ihre Mauer geklettert bin. Die anderen dort drinnen glauben ihm noch immer – aber jetzt sagt ihnen keiner mehr, was als Nächstes brennen soll.",
        objs: &[Obj::Kill { enemies: &[Ashkar], count: 1, label: "Erzpriester Orvash besiegt" }],
        ..q(Q::SilenceTheVoice, "Der Mann auf der Kanzel", 40, Dragon, Npc::Mirela, Npc::Mirela)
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
