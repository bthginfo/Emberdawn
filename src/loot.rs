//! Loot tables, corpses, picking up items, consumables.

use crate::audio::Sfx;
use crate::combat::ai::Enemy;
use crate::combat::{Died, Pet, Player, Unit};
use crate::data::enemies::{def, Family};
use crate::data::items::{self, Consumable, Item, ItemKind};
use crate::data::quests::{self, Obj};
use crate::data::{Rank, Rarity};
use crate::progression::GainXp;
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use bevy::prelude::*;

#[derive(Component, Default, Clone)]
pub struct Loot {
    pub gold: u64,
    pub items: Vec<Item>,
}

impl Loot {
    pub fn is_empty(&self) -> bool {
        self.gold == 0 && self.items.is_empty()
    }
}

/// Sparkle marker child on lootable corpses.
#[derive(Component)]
pub struct LootSparkle;

/// Corpse will be looted automatically after a short delay (auto-loot option).
#[derive(Component)]
pub struct AutoLoot(pub f32);

pub fn roll_loot(c: &Character, enemy: crate::data::enemies::En, level: u32, rng: &mut Rng) -> Loot {
    roll_loot_ranked(c, enemy, level, def(enemy).rank, rng)
}

/// The spoils of a foe, as of its rank (an elite of a dungeon is of a kind that is normal in the open).
pub fn roll_loot_ranked(c: &Character, enemy: crate::data::enemies::En, level: u32, rank: Rank, rng: &mut Rng) -> Loot {
    let d = def(enemy);
    let rank = rank.max(rank);
    let mut loot = Loot::default();
    let gold_chance = match d.family {
        Family::Humanoid | Family::Undead => 0.8,
        Family::Elemental => 0.3,
        _ => 0.2,
    };
    let rank_mult = match rank {
        Rank::Normal => 1.0,
        Rank::Elite => 4.0,
        Rank::Rare => 6.0,
        Rank::Boss => 15.0,
    };
    if rng.chance(gold_chance) || rank != Rank::Normal {
        loot.gold = ((level as f32).powf(1.35) * rng.range(6.0, 14.0) * rank_mult) as u64;
    }
    // junk (Emberdawn: far less grey rubbish in the bags)
    if rng.chance(match d.family {
        Family::Beast | Family::Slime => 0.2,
        _ => 0.12,
    }) {
        loot.items.push(items::junk(d.family, level, rng));
    }
    // equipment
    let class = c.class;
    let mut drop = |rarity: Rarity, loot: &mut Loot, rng: &mut Rng| {
        let slot = items::random_slot(rng);
        // 75% smart loot for own class, else random class flavour (still usable armour)
        let flavour = if rng.chance(0.75) { class } else { *rng.pick(&crate::data::Class::ALL) };
        let mut it = items::generate_equipment(level, rarity, slot, flavour, rng);
        if it.class.is_some() && flavour != class {
            it.class = Some(flavour);
        }
        // (a dungeon's masters give pieces of its set)
        if rank == Rank::Boss {
            if let Some((d, _)) = crate::data::dungeons::of_boss(enemy) {
                it.look = items::set_of(d.id);
                it.flavor = items::set_line(it.look).unwrap_or_default();
            }
        }
        loot.items.push(it);
    };
    // (Emberdawn: more and better spoils, the rarer kinds the more likely with magic find; a legendary piece now and
    // then from anyone, more often from the strong)
    let find = (1.0 + c.equipment.iter().flatten().map(|it| it.stats.find).sum::<f32>().min(300.0) / 100.0) * crate::dungeon::bonus().1;
    let legendary = |rng: &mut Rng, p: f32| rng.chance(p * find);
    match rank {
        Rank::Normal => {
            let r = rng.f();
            if legendary(rng, 0.0015) {
                drop(Rarity::Legendary, &mut loot, rng);
            } else if r < 0.04 * find {
                drop(Rarity::Rare, &mut loot, rng);
            } else if r < 0.16 * find.sqrt() + 0.04 * find {
                drop(Rarity::Uncommon, &mut loot, rng);
            } else if r < 0.22 {
                drop(Rarity::Common, &mut loot, rng);
            }
        }
        Rank::Elite => {
            drop(if rng.chance((0.45 * find).min(0.9)) { Rarity::Rare } else { Rarity::Uncommon }, &mut loot, rng);
            if rng.chance(0.5) {
                drop(Rarity::Uncommon, &mut loot, rng);
            }
            if legendary(rng, 0.012) {
                drop(Rarity::Legendary, &mut loot, rng);
            }
        }
        Rank::Rare => {
            drop(Rarity::Rare, &mut loot, rng);
            drop(Rarity::Rare, &mut loot, rng);
            drop(Rarity::Uncommon, &mut loot, rng);
            if legendary(rng, 0.04) {
                drop(Rarity::Legendary, &mut loot, rng);
            }
        }
        Rank::Boss => {
            drop(if rng.chance(0.5) { Rarity::Epic } else { Rarity::Rare }, &mut loot, rng);
            drop(Rarity::Rare, &mut loot, rng);
            drop(Rarity::Rare, &mut loot, rng);
            drop(Rarity::Uncommon, &mut loot, rng);
            if legendary(rng, 0.12) {
                drop(Rarity::Legendary, &mut loot, rng);
            }
        }
    }
    // (the great beasts of the Splitterlande, out in the open: a piece of the finest, now and then a legendary one,
    // in the colours of their land)
    use crate::data::enemies::En;
    let world_boss = match enemy {
        En::Tempestor => Some(13),
        En::RexMagmaris => Some(14),
        En::Ssylla => Some(15),
        En::Aurelith => Some(16),
        En::Vorathul => Some(17),
        En::Nerathis => Some(19),
        En::Ymrok => Some(20),
        En::Umbrael => Some(21),
        _ => None,
    };
    if let Some(set) = world_boss {
        let rarity = if rng.chance(0.2) { Rarity::Legendary } else { Rarity::Epic };
        let mut it = items::generate_equipment(level + 3, rarity, items::random_slot(rng), class, rng);
        it.req_level = it.req_level.min(quests::MAX_LEVEL);
        it.look = set;
        it.flavor = format!("Beute von {}. {}", d.name, items::set_line(set).unwrap_or_default());
        loot.items.push(it);
    }
    if rng.chance(0.05) {
        let tier = if level >= 42 { 4 } else if level >= 25 { 3 } else if level >= 15 { 2 } else if level >= 8 { 1 } else { 0 };
        loot.items.push(items::potion(if rng.chance(0.6) { Consumable::HealthPotion } else { Consumable::ResourcePotion }, tier));
    }
    // quest items
    for aq in &c.quests {
        let qd = quests::def(aq.id);
        for (i, o) in qd.objs.iter().enumerate() {
            if let Obj::Collect { key, name, glyph, count, from, chance } = o {
                if from.contains(&enemy) && c.count_item(key) < *count && rng.chance(*chance) {
                    let _ = i;
                    loot.items.push(items::quest_item(key, name, *glyph));
                }
            }
        }
    }
    loot
}

/// Enemy died: award XP, create loot on the corpse.
#[allow(clippy::too_many_arguments)]
fn on_enemy_died(
    mut commands: Commands,
    mut died: MessageReader<Died>,
    enemies: Query<(&Enemy, &Unit, &Transform)>,
    player: Query<Entity, With<Player>>,
    pets: Query<Entity, Or<(With<Pet>, With<crate::party::Companion>)>>,
    mut character: ResMut<Character>,
    mut rng: ResMut<Rng>,
    mut xp: MessageWriter<GainXp>,
    vfxa: Res<VfxAssets>,
    mut quest_ev: MessageWriter<crate::quests::QuestEvent>,
    settings: Res<crate::settings::Settings>,
    ptf: Query<&Transform, With<Player>>,
    second: Query<(), With<crate::combat::PlayerTwo>>,
    mut partner: Option<ResMut<crate::save::Partner>>,
    mut notes: MessageWriter<crate::partner::P2Note>,
    orb_assets: Option<Res<OrbAssets>>,
) {
    let Ok(pe) = player.single() else { return };
    let ppos = ptf.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    for d in died.read() {
        let Ok((en, u, tf)) = enemies.get(d.entity) else { continue };
        // (in a game for two the second player's kill is the party's as well)
        let by_player = d.killer == Some(pe) || d.killer.is_some_and(|k| pets.get(k).is_ok() || second.contains(k)) || (en.tagged && d.killer.is_some());
        if !by_player {
            continue;
        }
        character.kills += 1;
        // xp with level difference
        let diff = u.level as i32 - character.level as i32;
        let mult = if diff <= -5 {
            0.0
        } else if diff < 0 {
            1.0 + diff as f32 * 0.18
        } else {
            1.0 + diff as f32 * 0.06
        };
        let amount = quests::mob_xp(u.level) * u.rank.xp_mult() * mult * crate::dungeon::bonus().0;
        if amount > 0.0 {
            xp.write(GainXp { amount: amount as u32, at: Some(tf.translation + Vec3::Y * u.height) });
        }
        quest_ev.write(crate::quests::QuestEvent::Kill(en.id));
        // (Emberdawn: globes of life, now and then from the common, always from the strong)
        if let Some(oa) = orb_assets.as_ref() {
            let n = match u.rank {
                Rank::Normal => rng.chance(0.13) as u32,
                Rank::Elite => 1 + rng.chance(0.4) as u32,
                Rank::Rare => 2,
                Rank::Boss => 3,
            };
            for _ in 0..n {
                let off = rng.in_circle(1.6);
                let at = tf.translation + Vec3::new(off.x, 0.5, off.y);
                commands.spawn((
                    Mesh3d(oa.mesh.clone()),
                    MeshMaterial3d(oa.mat.clone()),
                    Transform::from_translation(at).with_scale(Vec3::splat(0.32)),
                    HealthOrb { t: 0.0, base: at.y },
                    bevy::light::NotShadowCaster,
                    DespawnOnExit(AppState::Playing),
                ));
            }
        }
        // (the second player's spoils are rolled for their own hero, and go straight into their bags: the corpse
        // keeps the first player's)
        if let Some(p) = partner.as_deref_mut() {
            p.0.kills += 1;
            let theirs = roll_loot_ranked(&p.0, en.id, u.level, u.rank, &mut rng);
            for line in give_partner(&mut p.0, theirs) {
                notes.write(line);
            }
        }
        let loot = roll_loot_ranked(&character, en.id, u.level, u.rank, &mut rng);
        if !loot.is_empty() {
            let best = loot.items.iter().map(|i| i.rarity).max().unwrap_or(Rarity::Common);
            commands.entity(d.entity).try_insert(loot);
            let sparkle = vfx::fx_quad(&mut commands, &vfxa, vfxa.sparkle.clone(), tf.translation + Vec3::Y * 0.6, Quat::IDENTITY, 999.0, 1.0, 1.0, 1.5, true);
            commands.entity(sparkle).try_insert((LootSparkle, crate::vfx::Bob { base: tf.translation.y + 0.9, amp: 0.15, speed: 3.0 }));
            commands.entity(d.entity).add_child(sparkle);
            commands.entity(sparkle).try_insert(Transform::from_xyz(0.0, 0.9, 0.0).with_scale(Vec3::splat(if best >= Rarity::Rare { 1.6 } else { 1.0 })));
            if best >= Rarity::Rare {
                // light pillar in rarity colour
                let col = best.color().to_linear();
                let school = match best {
                    Rarity::Legendary => crate::data::School::Fire,
                    Rarity::Epic => crate::data::School::Arcane,
                    _ => crate::data::School::Holy,
                };
                // (a rare find's column gold, not the near-white of holy light's brightest step)
                let mat = vfxa.glow[crate::combat::school_index(school)][if best == Rarity::Rare { 2 } else { 1 }].clone();
                let beam = commands
                    .spawn((
                        Mesh3d(vfxa.quad.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(0.0, 3.0, 0.0).with_scale(Vec3::new(0.9, 7.0, 1.0)),
                        crate::vfx::Billboard,
                        LootSparkle,
                        bevy::light::NotShadowCaster,
                    ))
                    .id();
                commands.entity(d.entity).add_child(beam);
                let _ = col;
            }
            if settings.auto_loot && tf.translation.distance(ppos) < 40.0 {
                commands.entity(d.entity).try_insert(AutoLoot(0.7));
            }
        }
    }
}

/// The second player's spoils into their bags at once (there is no corpse of theirs to open): what came, as lines for
/// their half of the screen.
pub fn give_partner(c: &mut Character, loot: Loot) -> Vec<crate::partner::P2Note> {
    let mut lines = Vec::new();
    if loot.gold > 0 {
        c.gold += loot.gold;
        lines.push(crate::partner::P2Note::new(format!("+{}", crate::util::money_str(loot.gold)), crate::ui::theme::GOLD_HI));
    }
    let mut full = false;
    for it in loot.items {
        let line = if it.count > 1 { format!("{} ×{}", it.name, it.count) } else { it.name.clone() };
        let colour = it.rarity.color();
        if c.add_item(it) {
            lines.push(crate::partner::P2Note::new(line, colour));
        } else {
            full = true;
        }
    }
    if full {
        lines.push(crate::partner::P2Note::new("Eure Taschen sind voll.".into(), Color::srgb(1.0, 0.45, 0.4)));
    }
    lines
}

/// Transfer loot from a corpse to the character. Returns true if anything was taken.
pub fn take_loot(loot: &mut Loot, c: &mut Character, toasts: &mut MessageWriter<Toast>, sfx: &mut MessageWriter<Sfx>) -> bool {
    let mut any = false;
    if loot.gold > 0 {
        c.gold += loot.gold;
        toasts.write(Toast::loot_gold(loot.gold));
        sfx.write(Sfx::ui("loot_coin"));
        loot.gold = 0;
        any = true;
    }
    let mut left = Vec::new();
    for it in loot.items.drain(..) {
        let name = it.name.clone();
        let rarity = it.rarity;
        let count = it.count;
        let quest = it.kind == ItemKind::Quest;
        if c.add_item(it.clone()) {
            toasts.write(Toast::loot_item(&name, rarity, count, it.glyph));
            sfx.write(Sfx::ui(if rarity >= Rarity::Rare { "loot_rare" } else if quest { "quest_progress" } else { "loot_item" }));
            any = true;
            continue;
        }
        // (Emberdawn: full bags no longer stop the hunt: plain things are turned to gold at once, and for a better
        // piece the plainest thing in the bags makes room)
        let plain = |x: &Item| x.kind == ItemKind::Junk || (matches!(x.kind, ItemKind::Equip(_)) && x.rarity <= Rarity::Common);
        if plain(&it) {
            let g = it.value as u64 * it.count.max(1) as u64;
            c.gold += g;
            toasts.write(Toast::loot_gold(g));
            any = true;
            continue;
        }
        let room = c.bag.iter().position(|s| s.as_ref().is_some_and(plain));
        if let Some(i) = room {
            if let Some(old) = c.bag[i].take() {
                c.gold += old.value as u64 * old.count.max(1) as u64;
            }
            if c.add_item(it.clone()) {
                toasts.write(Toast::loot_item(&name, rarity, count, it.glyph));
                sfx.write(Sfx::ui(if rarity >= Rarity::Rare { "loot_rare" } else { "loot_item" }));
                any = true;
                continue;
            }
        }
        left.push(it);
    }
    if !left.is_empty() {
        toasts.write(Toast::error("Eure Taschen sind voll – in der Gilde zerlegen oder beim Wirt einlagern."));
    }
    loot.items = left;
    any
}

/// Use a consumable from the bag (index). Returns a message for the UI.
pub fn use_item(
    c: &mut Character,
    bag_index: usize,
    unit: &mut Unit,
    auras: &mut crate::combat::Auras,
    cooldown: &mut f32,
) -> Result<String, String> {
    let Some(it) = c.bag.get(bag_index).cloned().flatten() else { return Err("Leer.".into()) };
    match it.kind {
        ItemKind::Use(kind) => {
            if it.req_level > c.level {
                return Err(format!("Benötigt Stufe {}.", it.req_level));
            }
            if *cooldown > 0.0 && matches!(kind, Consumable::HealthPotion | Consumable::ResourcePotion) {
                return Err("Tränke sind noch nicht bereit.".into());
            }
            if unit.dead {
                return Err("Ihr seid tot.".into());
            }
            match kind {
                Consumable::HealthPotion => {
                    unit.hp = (unit.hp + unit.max_hp * it.power).min(unit.max_hp);
                    *cooldown = 20.0;
                }
                Consumable::ResourcePotion => {
                    unit.res = (unit.res + unit.max_res * it.power).min(unit.max_res);
                    *cooldown = 20.0;
                }
                Consumable::Food => {
                    auras.apply(crate::combat::Aura::new("well_fed", "Wohlgenährt", crate::combat::AuraKind::Marker, 900.0, crate::data::School::Holy, crate::data::abilities::Glyph::Food, true));
                }
                Consumable::ElixirMight => {
                    auras.apply(crate::combat::Aura::new("elixir_might", "Elixier der Wucht", crate::combat::AuraKind::DamageDone(1.0 + it.power), 1200.0, crate::data::School::Fire, crate::data::abilities::Glyph::Potion, true));
                }
                Consumable::ElixirStone => {
                    auras.apply(crate::combat::Aura::new("elixir_stone", "Elixier des Steins", crate::combat::AuraKind::DamageTaken(1.0 - it.power), 1200.0, crate::data::School::Physical, crate::data::abilities::Glyph::Shield, true));
                }
            }
            c.remove_item_key(&it.key, 1);
            Ok(it.name)
        }
        _ => Err("Dieser Gegenstand kann nicht benutzt werden.".into()),
    }
}

/// Potion quick-use with the d-pad.
#[derive(Resource, Default)]
pub struct PotionCooldown(pub f32);

#[allow(clippy::too_many_arguments)]
fn quick_potions(
    time: Res<Time>,
    mut controls: ResMut<crate::input::Controls>,
    mut character: ResMut<Character>,
    mut player: Query<(&mut Unit, &mut crate::combat::Auras, &Transform), With<Player>>,
    mut cd: ResMut<PotionCooldown>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    vfxa: Res<VfxAssets>,
    mut commands: Commands,
) {
    cd.0 = (cd.0 - time.delta_secs()).max(0.0);
    let kind = if controls.take(crate::input::Btn::Up) {
        Consumable::HealthPotion
    } else if controls.take(crate::input::Btn::Down) {
        Consumable::ResourcePotion
    } else {
        return;
    };
    let Ok((mut unit, mut auras, tf)) = player.single_mut() else { return };
    // best usable potion of that kind
    let lvl = character.level;
    let idx = character
        .bag
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|it| (i, it)))
        .filter(|(_, it)| it.kind == ItemKind::Use(kind) && it.req_level <= lvl)
        .max_by(|a, b| a.1.power.partial_cmp(&b.1.power).unwrap())
        .map(|(i, _)| i);
    let Some(i) = idx else {
        toasts.write(Toast::error(if kind == Consumable::HealthPotion { "Keine Heiltränke mehr." } else { "Keine Erfrischungstränke mehr." }));
        sfx.write(Sfx::ui("ui_error"));
        return;
    };
    match use_item(&mut character, i, &mut unit, &mut auras, &mut cd.0) {
        Ok(_) => {
            sfx.write(Sfx::ui("potion"));
            vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 1.2, if kind == Consumable::HealthPotion { crate::data::School::Nature } else { crate::data::School::Arcane }, 0.5);
        }
        Err(e) => {
            toasts.write(Toast::error(&e));
            sfx.write(Sfx::ui("ui_error"));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn auto_loot(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut AutoLoot, &mut Loot, &Children, &Transform)>,
    sparkles: Query<Entity, With<LootSparkle>>,
    mut character: ResMut<Character>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
    vfxa: Res<VfxAssets>,
    player: Query<&Transform, With<Player>>,
) {
    let ppos = player.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    for (e, mut al, mut loot, children, tf) in &mut q {
        al.0 -= time.delta_secs();
        if al.0 > 0.0 {
            continue;
        }
        commands.entity(e).try_remove::<AutoLoot>();
        take_loot(&mut loot, &mut character, &mut toasts, &mut sfx);
        if loot.is_empty() {
            for c in children.iter() {
                if sparkles.get(c).is_ok() {
                    commands.entity(c).try_despawn();
                }
            }
        }
        // a few motes fly from the corpse to the player
        let dir = (ppos - tf.translation).normalize_or_zero();
        for i in 0..6 {
            vfx::particle(&mut commands, &vfxa, tf.translation + Vec3::Y * (0.6 + i as f32 * 0.1), dir * 9.0 + Vec3::Y * 2.0, crate::data::School::Holy, 0.55, 0.22, 2.0, i % 2 == 0);
        }
    }
}

// ---------------------------------------------------------------- globes of life (Emberdawn)

/// A red globe of life on the ground: whoever of the heroes runs over it heals a fifth of their life, and so does the
/// other hero if near. It floats a little, is drawn in by a hero close by, and fades after a minute.
#[derive(Component)]
pub struct HealthOrb {
    pub t: f32,
    pub base: f32,
}

#[derive(Resource)]
pub struct OrbAssets {
    pub mesh: Handle<Mesh>,
    pub mat: Handle<StandardMaterial>,
}

fn orb_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(OrbAssets {
        mesh: meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap()),
        mat: mats.add(StandardMaterial { base_color: Color::srgb(0.9, 0.08, 0.06), emissive: LinearRgba::rgb(3.2, 0.25, 0.15), ..default() }),
    });
}

/// How much of their life a globe gives back.
pub const ORB_HEAL: f32 = 0.2;

fn health_orbs(
    mut commands: Commands,
    time: Res<Time>,
    mut orbs: Query<(Entity, &mut HealthOrb, &mut Transform)>,
    mut heroes: Query<(&Transform, &mut Unit, &crate::combat::Stats), (Or<(With<Player>, With<crate::combat::PlayerTwo>)>, Without<HealthOrb>)>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = time.delta_secs();
    for (e, mut o, mut tf) in &mut orbs {
        o.t += dt;
        if o.t > 60.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        // (the nearest living hero draws it in from a few steps away)
        let near = heroes.iter().filter(|(_, u, _)| !u.dead).map(|(h, _, _)| h.translation).min_by(|a, b| a.distance(tf.translation).partial_cmp(&b.distance(tf.translation)).unwrap());
        let mut taken = false;
        if let Some(h) = near {
            let flat = Vec3::new(h.x, tf.translation.y, h.z);
            let d = flat.distance(tf.translation);
            if d < 1.3 {
                taken = true;
            } else if d < 4.5 {
                let step = (flat - tf.translation).normalize_or_zero() * (14.0 * dt).min(d);
                tf.translation += step;
            }
        }
        if taken {
            let at = tf.translation;
            for (h, mut u, st) in &mut heroes {
                if !u.dead && h.translation.distance(at) < 18.0 {
                    // (Kugelsammler: twice the life, and fury, mana or focus besides)
                    let gather = crate::data::powers::has(st.powers, crate::data::powers::Power::OrbGatherer);
                    u.hp = (u.hp + u.max_hp * ORB_HEAL * if gather { 2.0 } else { 1.0 }).min(u.max_hp);
                    if gather {
                        u.res = (u.res + (u.max_res * 0.06).max(10.0)).min(u.max_res);
                    }
                }
            }
            sfx.write(Sfx::at("heal", at));
            commands.entity(e).try_despawn();
            continue;
        }
        tf.translation.y = o.base + (o.t * 3.0).sin() * 0.12;
        let pulse = 0.3 + (o.t * 6.0).sin() * 0.03;
        tf.scale = Vec3::splat(pulse * (1.0 - ((o.t - 57.0) / 3.0).clamp(0.0, 1.0)));
    }
}

pub struct LootPlugin;

impl Plugin for LootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PotionCooldown>()
            .add_systems(Startup, orb_assets)
            .add_systems(Update, health_orbs.run_if(in_state(AppState::Playing).and_then(sim_running)))
            .add_systems(
                Update,
                (on_enemy_died, auto_loot).in_set(crate::combat::CombatSet::React).run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(
                Update,
                quick_potions
                    .in_set(crate::combat::CombatSet::Act)
                    .run_if(in_state(AppState::Playing).and_then(crate::states::in_world)),
            );
    }
}
