//! Asset loading: fonts, character glTFs + animation graphs, sounds. Boot state waits here.

use crate::data::CharModel;
use crate::states::AppState;
use bevy::asset::UntypedAssetId;
use bevy::gltf::Gltf;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Anim {
    Idle,
    CombatIdle,
    Walk,
    Run,
    AttackA,
    AttackB,
    AttackC,
    Attack2H,
    Stab,
    Spin,
    CastLoop,
    CastRelease,
    CastLong,
    Raise,
    Shoot,
    Aim,
    Hit,
    Death,
    Jump,
    Dodge,
    Block,
    Cheer,
    Interact,
    Awaken,
    Taunt,
    Sit,
    Use,
    Kick,
    /// in the saddle
    Ride,
}

impl Anim {
    pub const ALL: [Anim; 29] = [
        Anim::Idle,
        Anim::CombatIdle,
        Anim::Walk,
        Anim::Run,
        Anim::AttackA,
        Anim::AttackB,
        Anim::AttackC,
        Anim::Attack2H,
        Anim::Stab,
        Anim::Spin,
        Anim::CastLoop,
        Anim::CastRelease,
        Anim::CastLong,
        Anim::Raise,
        Anim::Shoot,
        Anim::Aim,
        Anim::Hit,
        Anim::Death,
        Anim::Jump,
        Anim::Dodge,
        Anim::Block,
        Anim::Cheer,
        Anim::Interact,
        Anim::Awaken,
        Anim::Taunt,
        Anim::Sit,
        Anim::Use,
        Anim::Kick,
        Anim::Ride,
    ];
    /// Candidate clip names in priority order.
    pub fn clips(self) -> &'static [&'static str] {
        match self {
            Anim::Idle => &["Idle"],
            Anim::CombatIdle => &["Idle_Combat", "2H_Melee_Idle", "Idle"],
            Anim::Walk => &["Walking_A", "Walk", "Crawl"],
            Anim::Run => &["Running_A", "Run", "Crawl"],
            Anim::AttackA => &["1H_Melee_Attack_Chop"],
            Anim::AttackB => &["1H_Melee_Attack_Slice_Diagonal"],
            Anim::AttackC => &["1H_Melee_Attack_Slice_Horizontal"],
            Anim::Attack2H => &["2H_Melee_Attack_Chop"],
            Anim::Stab => &["1H_Melee_Attack_Stab"],
            Anim::Spin => &["2H_Melee_Attack_Spinning", "2H_Melee_Attack_Spin"],
            Anim::CastLoop => &["Spellcasting"],
            Anim::CastRelease => &["Spellcast_Shoot"],
            Anim::CastLong => &["Spellcast_Long"],
            Anim::Raise => &["Spellcast_Raise"],
            Anim::Shoot => &["2H_Ranged_Shoot", "1H_Ranged_Shoot"],
            Anim::Aim => &["2H_Ranged_Aiming", "1H_Ranged_Aiming"],
            Anim::Hit => &["Hit_A"],
            Anim::Death => &["Death_A"],
            Anim::Jump => &["Jump_Full_Short"],
            Anim::Dodge => &["Dodge_Forward"],
            Anim::Block => &["Block"],
            Anim::Cheer => &["Cheer"],
            Anim::Interact => &["Interact"],
            Anim::Awaken => &["Skeletons_Awaken_Floor", "Lie_StandUp"],
            Anim::Taunt => &["Taunt", "Cheer"],
            Anim::Sit => &["Sit_Floor_Idle"],
            Anim::Use => &["Use_Item"],
            Anim::Kick => &["Unarmed_Melee_Attack_Kick"],
            Anim::Ride => &["Sit_Chair_Idle"],
        }
    }
    pub fn looping(self) -> bool {
        matches!(
            self,
            Anim::Idle | Anim::CombatIdle | Anim::Walk | Anim::Run | Anim::CastLoop | Anim::Spin | Anim::Aim | Anim::Block | Anim::Sit | Anim::Ride
        )
    }
}

pub struct ModelAnims {
    pub graph: Handle<AnimationGraph>,
    pub nodes: HashMap<Anim, AnimationNodeIndex>,
    pub durations: HashMap<Anim, f32>,
}

#[derive(Resource, Default)]
pub struct GameAssets {
    pub font_title: Handle<Font>,
    pub font_body: Handle<Font>,
    pub font_ui: Handle<Font>,
    pub font_bold: Handle<Font>,
    /// the wooden frame of a life bar (Small Magic, MIT)
    pub life_frame: Handle<Image>,
    pub gltfs: HashMap<CharModel, Handle<Gltf>>,
    pub anims: HashMap<CharModel, ModelAnims>,
    pub pending: Vec<UntypedAssetId>,
}

pub const HUMANOIDS: [CharModel; 9] = [
    CharModel::Knight,
    CharModel::Mage,
    CharModel::Rogue,
    CharModel::RogueHooded,
    CharModel::Barbarian,
    CharModel::SkeletonWarrior,
    CharModel::SkeletonMage,
    CharModel::SkeletonRogue,
    CharModel::SkeletonMinion,
];

/// The creatures' models (each with its own clips).
pub const CREATURES: [CharModel; 57] = [
    CharModel::Horse,
    CharModel::Boar,
    CharModel::Wolf,
    CharModel::Bear,
    CharModel::Spider,
    CharModel::Treant,
    CharModel::Elemental,
    CharModel::Troll,
    CharModel::Worm,
    CharModel::Sheep,
    CharModel::Crab,
    CharModel::Toad,
    CharModel::Colossus,
    CharModel::Bat,
    CharModel::Dragon,
    CharModel::Ghoul,
    CharModel::Goblin,
    CharModel::Raptor,
    CharModel::Centipede,
    CharModel::Dryad,
    CharModel::Pteranodon,
    CharModel::Crow,
    CharModel::Owl,
    CharModel::Wasp,
    CharModel::Stingray,
    CharModel::Jellyfish,
    CharModel::Eel,
    CharModel::Octopus,
    CharModel::Triceratops,
    CharModel::Stegosaurus,
    CharModel::Ankylosaurus,
    CharModel::Trex,
    CharModel::Parasaur,
    CharModel::Compy,
    CharModel::Crocodile,
    CharModel::Mantis,
    CharModel::AntQueen,
    CharModel::Ant,
    CharModel::Beetle,
    CharModel::Slug,
    CharModel::GasDragonling,
    CharModel::HiveBug,
    CharModel::CrystalDragon,
    CharModel::CrystalDragonling,
    CharModel::Lion,
    CharModel::VoidDragonling,
    CharModel::Shark,
    CharModel::SeaTurtle,
    CharModel::Plesiosaur,
    CharModel::HermitCrab,
    CharModel::Mammoth,
    CharModel::Ibex,
    CharModel::Brachiosaur,
    CharModel::Firefly,
    CharModel::OrbWeaver,
    CharModel::Fox,
    CharModel::Deer,
];

fn start_loading(mut ga: ResMut<GameAssets>, server: Res<AssetServer>) {
    ga.font_title = server.load("fonts/Cinzel.ttf");
    ga.font_body = server.load("fonts/Alegreya.ttf");
    ga.font_ui = server.load("fonts/AlegreyaSans-Medium.ttf");
    ga.font_bold = server.load("fonts/AlegreyaSans-Bold.ttf");
    ga.life_frame = server.load("ui/frames/life-bar.png");
    let fonts = [ga.font_title.id().untyped(), ga.font_body.id().untyped(), ga.font_ui.id().untyped(), ga.font_bold.id().untyped()];
    ga.pending.extend(fonts);
    for m in HUMANOIDS.into_iter().chain(CREATURES) {
        let h: Handle<Gltf> = server.load(m.gltf_path().unwrap());
        ga.pending.push(h.id().untyped());
        ga.gltfs.insert(m, h);
    }
    // (the models that share another's file share its clips too)
    for (m, like) in [(CharModel::Mudling, CharModel::Colossus)] {
        if let Some(h) = ga.gltfs.get(&like).cloned() {
            ga.gltfs.insert(m, h);
        }
    }
}

fn build_anim_graphs(
    mut ga: ResMut<GameAssets>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let models: Vec<CharModel> = ga.gltfs.keys().copied().filter(|m| !ga.anims.contains_key(m)).collect();
    for m in models {
        let Some(g) = ga.gltfs.get(&m).and_then(|h| gltfs.get(h)) else { continue };
        let mut graph = AnimationGraph::new();
        let mut nodes = HashMap::default();
        let mut durations = HashMap::default();
        for a in Anim::ALL {
            // (a bat is always on the wing)
            let fly: &[&str] = &["Fly"];
            let names = if m == CharModel::Bat && matches!(a, Anim::Idle | Anim::Walk | Anim::Run | Anim::CombatIdle) { fly } else { a.clips() };
            for name in names {
                if let Some(clip) = g.named_animations.get(*name) {
                    let idx = graph.add_clip(clip.clone(), 1.0, graph.root);
                    nodes.insert(a, idx);
                    if let Some(c) = clips.get(clip) {
                        durations.insert(a, c.duration());
                    }
                    break;
                }
            }
        }
        let graph = graphs.add(graph);
        ga.anims.insert(m, ModelAnims { graph, nodes, durations });
    }
}

fn check_boot_done(
    ga: Res<GameAssets>,
    server: Res<AssetServer>,
    mut next: ResMut<NextState<AppState>>,
    terrain: Option<Res<crate::world::terrain::Terrain>>,
) {
    let loaded = ga.pending.iter().all(|id| server.is_loaded_with_dependencies(*id));
    let anims_ready = ga.anims.len() == HUMANOIDS.len() + CREATURES.len() + 1;
    if loaded && anims_ready && terrain.is_some() {
        next.set(AppState::Title);
    }
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>()
            .init_resource::<crate::icons::Icons>()
            .add_systems(Startup, start_loading)
            .add_systems(Update, (build_anim_graphs, check_boot_done).run_if(in_state(AppState::Boot)));
    }
}
