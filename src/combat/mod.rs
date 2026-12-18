//! Combat core: units, stats, damage pipeline, death, experience.

pub mod abilities;
pub mod ai;
pub mod auras;
pub mod classes;
pub mod bosskit;
pub mod feedback;
pub mod ascension;
pub mod mastery;
pub mod projectile;
pub mod specs;
pub mod threat;

use crate::data::enemies::Family;
use crate::data::{Rank, ResourceKind, School};
use crate::states::{sim_running, AppState};
use bevy::prelude::*;

pub use auras::{Aura, AuraKind, Auras};
pub use threat::{Threat, ThreatMod};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Faction {
    Player,
    Ally,
    Hostile,
    Friendly,
}

impl Faction {
    pub fn hostile_to(self, other: Faction) -> bool {
        match self {
            Faction::Player | Faction::Ally => other == Faction::Hostile,
            Faction::Hostile => matches!(other, Faction::Player | Faction::Ally),
            Faction::Friendly => false,
        }
    }
}

#[derive(Component, Clone)]
pub struct Unit {
    pub name: String,
    pub level: u32,
    pub faction: Faction,
    pub hp: f32,
    pub max_hp: f32,
    pub res: f32,
    pub max_res: f32,
    pub res_kind: ResourceKind,
    pub rank: Rank,
    pub family: Family,
    pub dead: bool,
    /// body radius for collisions & targeting
    pub radius: f32,
    /// height of the head (nameplates, impact points)
    pub height: f32,
    /// seconds since last combat action (damage dealt/taken)
    pub combat_timer: f32,
    /// last damage received (for lagging health bars)
    pub recent_damage: f32,
}

impl Unit {
    pub fn alive(&self) -> bool {
        !self.dead
    }
    pub fn hp_frac(&self) -> f32 {
        if self.max_hp <= 0.0 { 0.0 } else { (self.hp / self.max_hp).clamp(0.0, 1.0) }
    }
    pub fn in_combat(&self) -> bool {
        self.combat_timer < 5.0
    }
}

/// Derived combat stats (recomputed every frame for the player; fixed for enemies).
#[derive(Component, Clone, Debug)]
pub struct Stats {
    pub power: f32,
    pub crit: f32,
    pub haste: f32,
    pub armor: f32,
    pub dmg_mult: f32,
    pub taken_mult: f32,
    pub speed_mult: f32,
    pub school_mult: [f32; 7],
    pub weapon_min: f32,
    pub weapon_max: f32,
    pub weapon_speed: f32,
    pub spell_base: f32,
    pub regen_mult: f32,
    /// talents that make one ability stronger: (ability, +fraction)
    pub ab_bonus: Vec<(crate::data::abilities::Ab, f32)>,
    /// (Emberdawn 4.1) what using an ability does besides: (share of the cost given back, share more gained, share of life healed)
    pub ab_use: Vec<(crate::data::abilities::Ab, [f32; 3])>,
    /// Emberdawn, from gear: % more damage on a critical hit
    pub crit_dmg: f32,
    /// life gained with every hit that lands
    pub life_hit: f32,
    /// life gained each second
    pub regen_flat: f32,
    /// % more damage against elites, champions and masters
    pub elite_dmg: f32,
    /// the Glutkräfte of the legendary pieces worn (bits of `data::powers::Power`)
    pub powers: u32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            power: 0.0,
            crit: 5.0,
            haste: 0.0,
            armor: 0.0,
            dmg_mult: 1.0,
            taken_mult: 1.0,
            speed_mult: 1.0,
            school_mult: [1.0; 7],
            weapon_min: 5.0,
            weapon_max: 8.0,
            weapon_speed: 2.0,
            spell_base: 10.0,
            regen_mult: 1.0,
            ab_bonus: Vec::new(),
            ab_use: Vec::new(),
            crit_dmg: 0.0,
            life_hit: 0.0,
            regen_flat: 0.0,
            elite_dmg: 0.0,
            powers: 0,
        }
    }
}

pub fn school_index(s: School) -> usize {
    match s {
        School::Physical => 0,
        School::Fire => 1,
        School::Frost => 2,
        School::Arcane => 3,
        School::Nature => 4,
        School::Shadow => 5,
        School::Holy => 6,
    }
}

impl Stats {
    /// A typical weapon swing including attack power.
    pub fn weapon_hit(&self, rng: &mut crate::util::Rng) -> f32 {
        let w = rng.range(self.weapon_min, self.weapon_max);
        w + self.power / 14.0 * self.weapon_speed
    }
    pub fn weapon_avg(&self) -> f32 {
        (self.weapon_min + self.weapon_max) * 0.5 + self.power / 14.0 * self.weapon_speed
    }
    pub fn haste_mult(&self) -> f32 {
        1.0 / (1.0 + self.haste / 100.0)
    }
    pub fn out_mult(&self, school: School) -> f32 {
        self.dmg_mult * self.school_mult[school_index(school)]
    }
}

#[derive(Component)]
pub struct Player;

/// The second player's hero in a game for two (see `partner`): a hero of their own class, an ally to the first
/// player's, but not the `Player` (whose queries expect one alone).
#[derive(Component)]
pub struct PlayerTwo;

/// Marks the spirit wolf (or any friendly combat pet).
#[derive(Component)]
pub struct Pet {
    pub owner: Entity,
}

/// Selected target (player only).
#[derive(Component, Default)]
pub struct Target(pub Option<Entity>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DmgKind {
    Direct,
    Melee,
    Ranged,
    Periodic,
    Heal,
}

/// A request to deal damage or heal.
#[derive(Message, Clone, Copy, Debug)]
pub struct DamageMsg {
    pub src: Option<Entity>,
    pub dst: Entity,
    pub amount: f32,
    pub school: School,
    pub kind: DmgKind,
    pub crit: bool,
    /// suppress floating text (e.g. tiny ticks)
    pub quiet: bool,
}

impl DamageMsg {
    pub fn new(src: Entity, dst: Entity, amount: f32, school: School, kind: DmgKind, crit: bool) -> Self {
        Self { src: Some(src), dst, amount, school, kind, crit, quiet: false }
    }
}

/// Emitted after damage was applied (for VFX, sounds, quest & threat hooks).
#[derive(Message, Clone, Copy, Debug)]
pub struct DamageDone {
    pub src: Option<Entity>,
    pub dst: Entity,
    pub amount: f32,
    pub absorbed: f32,
    pub school: School,
    pub kind: DmgKind,
    pub crit: bool,
    pub quiet: bool,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct Died {
    pub entity: Entity,
    pub killer: Option<Entity>,
}

/// Roll a crit.
pub fn roll_crit(stats: &Stats, bonus: f32, rng: &mut crate::util::Rng) -> bool {
    rng.chance((stats.crit + bonus) / 100.0)
}

pub const CRIT_MULT: f32 = 1.8;

/// Armor mitigation for physical damage.
pub fn armor_reduction(armor: f32, attacker_level: u32) -> f32 {
    let a = armor.max(0.0);
    a / (a + 400.0 + 85.0 * attacker_level as f32)
}

/// A once-in-a-while reprieve from a killing blow (the talents "Letztes Gefecht" and "Phönixherz"): seconds until it
/// is ready again (0: ready).
#[derive(Component, Default)]
pub struct Reprieve(pub f32);

fn apply_damage(
    mut msgs: MessageReader<DamageMsg>,
    mut units: Query<(&mut Unit, &Stats, Option<&mut Auras>)>,
    mut reprieve: Query<&mut Reprieve>,
    mut commands: Commands,
    mut done: MessageWriter<DamageDone>,
    mut died: MessageWriter<Died>,
    heroes: Query<(), Or<(With<Player>, With<PlayerTwo>)>>,
    rolling: Query<&crate::player::Mover>,
) {
    let list: Vec<DamageMsg> = msgs.read().copied().collect();
    let mut life_back: Vec<(Entity, f32)> = Vec::new();
    for m in list {
        let src_info = m.src.and_then(|s| units.get(s).ok()).map(|(u, _, a)| (u.level, u.alive(), a.map(|a| a.dmg_mult()).unwrap_or(1.0)));
        // (Emberdawn: what a hero's gear adds to their blows: harder crits, more against the strong, life drawn back)
        let hero_src = m.src.filter(|s| heroes.contains(*s)).and_then(|s| units.get(s).ok()).map(|(_, st, _)| (st.crit_dmg, st.elite_dmg, st.life_hit, st.powers));
        let src_level = src_info.map(|x| x.0).unwrap_or(1);
        let src_alive = src_info.map(|x| x.1).unwrap_or(true);
        // (what weakens or strengthens whoever strikes: a roar that cows the foes, a pet's frenzy; the hero's own is in
        // their stats already)
        let src_mult = if m.src.is_some_and(|s| heroes.contains(s)) { 1.0 } else { src_info.map(|x| x.2).unwrap_or(1.0) };
        let Ok((mut unit, stats, auras)) = units.get_mut(m.dst) else { continue };
        if unit.dead {
            continue;
        }
        if m.kind == DmgKind::Heal {
            // (a negative "heal" is a gain of mana, as Evocation's: handled by its own system, never taken from life)
            if m.amount < 0.0 {
                continue;
            }
            let before = unit.hp;
            unit.hp = (unit.hp + m.amount).min(unit.max_hp);
            done.write(DamageDone { src: m.src, dst: m.dst, amount: unit.hp - before, absorbed: 0.0, school: m.school, kind: m.kind, crit: m.crit, quiet: m.quiet });
            continue;
        }
        if !src_alive && m.kind != DmgKind::Periodic {
            continue;
        }
        // (the dodge roll: for its first quarter of a second no blow, bolt or marking on the ground lands; what
        // already burns or poisons goes on)
        if m.kind != DmgKind::Periodic && rolling.get(m.dst).is_ok_and(|mv| mv.dodge_t > 0.13) {
            continue;
        }
        // (what is laid on whoever is struck: a mark that makes a foe take more, a master's ward that lets nothing
        // through, a companion's shield wall; the hero's own is in their stats already)
        let aura_taken = if heroes.contains(m.dst) { 1.0 } else { auras.as_ref().map(|a| a.taken_mult()).unwrap_or(1.0) };
        let mut amount = m.amount * stats.taken_mult * src_mult * aura_taken;
        if let Some((cd, ed, lh, pw)) = hero_src.filter(|_| m.kind != DmgKind::Heal) {
            if m.crit {
                amount *= 1.0 + cd / 100.0;
            }
            if unit.rank >= Rank::Elite {
                amount *= 1.0 + ed / 100.0;
                if crate::data::powers::has(pw, crate::data::powers::Power::EliteHunter) {
                    amount *= 1.3;
                }
            }
            if lh > 0.0 && m.kind != DmgKind::Periodic {
                if let Some(s) = m.src {
                    life_back.push((s, lh));
                }
            }
        }
        if m.school == School::Physical {
            amount *= 1.0 - armor_reduction(stats.armor, src_level);
        }
        // (Glutpanzer: a hero low on life takes a quarter less)
        if crate::data::powers::has(stats.powers, crate::data::powers::Power::EmberMail) && heroes.contains(m.dst) && unit.hp_frac() < 0.35 {
            amount *= 0.75;
        }
        let mut absorbed = 0.0;
        if let Some(mut auras) = auras {
            // absorb shields
            for a in auras.0.iter_mut() {
                if let AuraKind::Shield(ref mut left) = a.kind {
                    let take = left.min(amount);
                    *left -= take;
                    amount -= take;
                    absorbed += take;
                }
            }
            auras.0.retain(|a| !matches!(a.kind, AuraKind::Shield(l) if l <= 0.01));
            // damage breaks polymorph
            if m.kind != DmgKind::Periodic || amount > 0.0 {
                auras.0.retain(|a| !matches!(a.kind, AuraKind::Polymorph));
            }
        }
        let amount = amount.max(0.0);
        unit.hp -= amount;
        unit.combat_timer = 0.0;
        unit.recent_damage += amount;
        done.write(DamageDone { src: m.src, dst: m.dst, amount, absorbed, school: m.school, kind: m.kind, crit: m.crit, quiet: m.quiet });
        if unit.hp <= 0.0 {
            if let Ok(mut r) = reprieve.get_mut(m.dst) {
                if r.0 <= 0.0 {
                    // (rising from it, in fire and light)
                    r.0 = 180.0;
                    unit.hp = unit.max_hp * 0.3;
                    let dst = m.dst;
                    commands.queue(move |w: &mut World| {
                        let at = w.get::<GlobalTransform>(dst).map(|t| t.translation());
                        if let (Some(at), Some(mut fx)) = (at, w.get_resource_mut::<crate::magic::MagicFx>()) {
                            fx.fire_aura(at, 0.6);
                            fx.holy_column(at, 1.2, 0.6);
                        }
                    });
                    continue;
                }
            }
            unit.hp = 0.0;
            unit.dead = true;
            died.write(Died { entity: m.dst, killer: m.src });
        }
    }
    // (Emberdawn: life drawn back by the blows that landed, quietly, without a number for each)
    for (e, lh) in life_back {
        if let Ok((mut u, _, _)) = units.get_mut(e) {
            if !u.dead {
                u.hp = (u.hp + lh).min(u.max_hp);
            }
        }
    }
}

/// Damage dealt also puts the attacker in combat.
fn attacker_combat(mut done: MessageReader<DamageDone>, mut units: Query<&mut Unit>) {
    for d in done.read() {
        if d.kind == DmgKind::Heal {
            continue;
        }
        if let Some(src) = d.src {
            if let Ok(mut u) = units.get_mut(src) {
                u.combat_timer = 0.0;
            }
        }
    }
}

fn tick_combat_timers(time: Res<Time>, mut units: Query<&mut Unit>) {
    let dt = time.delta_secs();
    for mut u in &mut units {
        u.combat_timer += dt;
        u.recent_damage = (u.recent_damage - u.max_hp * 0.6 * dt).max(0.0);
    }
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageMsg>()
            .add_message::<DamageDone>()
            .add_message::<Died>()
            .add_plugins((abilities::AbilitiesPlugin, auras::AurasPlugin, projectile::ProjectilePlugin, ai::AiPlugin, specs::SpecsPlugin, mastery::MasteryPlugin, ascension::AscensionPlugin))
            .add_systems(
                Update,
                (tick_combat_timers, apply_damage, attacker_combat, threat::threat_from_damage, threat::threat_tick)
                    .chain()
                    .in_set(CombatSet::Resolve)
                    .run_if(in_state(AppState::Playing).and_then(sim_running)),
            )
            .add_systems(Update, feedback::hit_feedback.in_set(CombatSet::React).run_if(in_state(AppState::Playing)))
            .configure_sets(Update, (CombatSet::Act, CombatSet::Resolve, CombatSet::React).chain());
    }
}

/// Ordering: units act (abilities, AI) → damage resolves → reactions (VFX, loot, quests).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    Act,
    Resolve,
    React,
}
