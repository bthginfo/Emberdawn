//! Companions: the adventurers of the guild, who go into the dungeons with the hero. Up to three go along: a shield
//! to hold the foes (Hagen), a healer (Ilvy), and those who strike (Fenn with the crossbow, Liora with fire, Garrek
//! with the great blade). They are as strong as the hero's level and gear make them, and grow with every dungeon
//! they come through with them ("Bund").
//!
//! They fight as a good group does: the shield taunts whatever turns on the others and holds the foes with blows that
//! make much threat; the healer keeps everyone standing, the lowest first, and shields the one who is struck hard;
//! the others strike what the hero strikes. All of them step out of what is about to strike the ground under them. A
//! companion who falls gets up again once the fight is over.

use crate::assets::Anim;
use crate::combat::projectile::{spawn_projectile, GroundEffect, ProjStyle, Projectile};
use crate::combat::{Aura, AuraKind, Auras, DamageMsg, DmgKind, Faction, Player, Stats, Threat, ThreatMod, Unit};
use crate::data::abilities::Glyph;
use crate::data::enemies::Family;
use crate::data::items::{self, Slot};
use crate::data::{CharModel, Class, Rank, Rarity, ResourceKind, School};
use crate::models::{self, AnimCtl, ProcAssets, Punch};
use crate::save::Character;
use crate::states::{sim_running, AppState};
use crate::ui::theme::*;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use crate::world::props::Colliders;
use crate::world::terrain::{ground_height, Terrain};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Comp {
    Hagen,
    Ilvy,
    Fenn,
    Liora,
    Garrek,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Tank,
    Healer,
    Ranged,
    Caster,
    Melee,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Tank => "Beschützer",
            Role::Healer => "Heilerin",
            Role::Ranged => "Fernkampf",
            Role::Caster => "Magie",
            Role::Melee => "Nahkampf",
        }
    }
    pub fn glyph(self) -> Glyph {
        match self {
            Role::Tank => Glyph::Shield,
            Role::Healer => Glyph::Heart,
            Role::Ranged => Glyph::Arrow,
            Role::Caster => Glyph::Flame,
            Role::Melee => Glyph::Sword,
        }
    }
    pub fn colour(self) -> Color {
        match self {
            Role::Tank => Color::srgb(0.55, 0.7, 0.95),
            Role::Healer => Color::srgb(0.6, 1.0, 0.6),
            _ => Color::srgb(1.0, 0.55, 0.45),
        }
    }
    /// how far from what they fight they like to stand
    fn range(self) -> f32 {
        match self {
            Role::Tank | Role::Melee => 0.0,
            Role::Healer => 13.0,
            Role::Ranged | Role::Caster => 15.0,
        }
    }
}

pub struct CompDef {
    pub id: Comp,
    pub name: &'static str,
    /// what they are called among friends
    pub short: &'static str,
    pub title: &'static str,
    pub role: Role,
    pub class: Class,
    pub model: CharModel,
    /// the stem of the adjective their gear is named with (and so coloured by), and its origin
    pub adj: &'static str,
    pub suffix: &'static str,
    pub blurb: &'static str,
}

pub static COMPANIONS: [CompDef; 5] = [
    CompDef {
        id: Comp::Hagen,
        name: "Bertram Eisenwall",
        short: "Bertram",
        title: "Schildwächter der Gilde",
        role: Role::Tank,
        class: Class::Warrior,
        model: CharModel::Knight,
        adj: "Gehärtet",
        suffix: "der Wacht",
        blurb: "Hält die Gegner mit Schild und Spott bei sich. Ohne ihn muss ein Krieger selbst die Schläge nehmen.",
    },
    CompDef {
        id: Comp::Ilvy,
        name: "Schwester Meret",
        short: "Meret",
        title: "Heilerin der Glut",
        role: Role::Healer,
        class: Class::Mage,
        model: CharModel::Mage,
        adj: "Geweiht",
        suffix: "der Weisen Glut",
        blurb: "Heilt, wer am schwersten verwundet ist, legt Schilde auf den Bedrängten und heilt im Kreis, wenn alle bluten.",
    },
    CompDef {
        id: Comp::Fenn,
        name: "Fenn Rabenauge",
        short: "Fenn",
        title: "Armbrustschütze",
        role: Role::Ranged,
        class: Class::Ranger,
        model: CharModel::RogueHooded,
        adj: "Moosbedeckt",
        suffix: "des Funkenflugs",
        blurb: "Schießt aus der Ferne auf Euer Ziel, mit Salven auf viele und gezielten Schüssen auf die Starken.",
    },
    CompDef {
        id: Comp::Liora,
        name: "Runhild Funkenhand",
        short: "Runhild",
        title: "Feuermagierin",
        role: Role::Caster,
        class: Class::Mage,
        model: CharModel::Mage,
        adj: "Glühend",
        suffix: "der Flamme",
        blurb: "Feuerbälle auf einen, Flammenstöße auf alle, die beieinanderstehen.",
    },
    CompDef {
        id: Comp::Garrek,
        name: "Garrek Sturmklinge",
        short: "Garrek",
        title: "Klingenmeister",
        role: Role::Melee,
        class: Class::Warrior,
        model: CharModel::Barbarian,
        adj: "Verstärkt",
        suffix: "des Sturms",
        blurb: "Wirbelt mit dem Zweihänder durch Gruppen und richtet die Geschwächten hin.",
    },
];

pub fn def(id: Comp) -> &'static CompDef {
    COMPANIONS.iter().find(|d| d.id == id).expect("companion def")
}

/// The bond with a companion: dungeons cleared together → a level (1..10).
pub fn bond_level(c: &Character, id: Comp) -> u32 {
    let n = c.bonds.iter().find(|b| b.0 == id).map(|b| b.1).unwrap_or(0);
    // (1 at the start; then after 1, 3, 6, 10, 15 … dungeons)
    let mut lvl = 1;
    let mut need = 1;
    let mut step = 2;
    while n >= need && lvl < 10 {
        lvl += 1;
        need += step;
        step += 1;
    }
    lvl
}

pub fn add_bond(c: &mut Character, id: Comp) {
    if let Some(b) = c.bonds.iter_mut().find(|b| b.0 == id) {
        b.1 += 1;
    } else {
        c.bonds.push((id, 1));
    }
}

/// The hero's average item level (what their companions' gear is matched to).
pub fn average_ilvl(c: &Character) -> u32 {
    let v: Vec<u32> = c.equipment.iter().flatten().map(|it| it.ilvl).collect();
    if v.is_empty() {
        c.level
    } else {
        (v.iter().sum::<u32>() as f32 / v.len() as f32).round() as u32
    }
}

/// A companion as a character of their class: their level and gear (to reckon their strength and dress them).
pub fn kit(id: Comp, c: &Character) -> Character {
    let d = def(id);
    let mut k = Character::new(9, d.name.into(), d.class);
    k.level = c.level;
    let bond = bond_level(c, id);
    let rarity = if bond >= 7 { Rarity::Legendary } else if bond >= 4 { Rarity::Epic } else { Rarity::Rare };
    let bonus = match rarity {
        Rarity::Rare => 3,
        Rarity::Epic => 5,
        _ => 7,
    };
    let ilvl = average_ilvl(c).max(c.level);
    let mut rng = Rng::new(id as u64 * 7919 + 17);
    for slot in Slot::ALL {
        let mut it = items::generate_equipment(ilvl.saturating_sub(bonus).max(1), rarity, slot, d.class, &mut rng);
        it.name = rename(&it.name, d.adj, d.suffix);
        k.equipment[slot.index()] = Some(it);
    }
    k
}

/// "Robuster Brustpanzer des Bären" → "Gehärteter Brustpanzer der Wacht": their own colours.
fn rename(name: &str, adj: &str, suffix: &str) -> String {
    let mut words = name.splitn(2, ' ');
    let first = words.next().unwrap_or("");
    let rest = words.next().unwrap_or("");
    let ending = ["er", "es", "en", "e"].iter().find(|e| first.ends_with(*e)).copied().unwrap_or("e");
    let noun = rest.split(" des ").next().unwrap_or(rest).split(" der ").next().unwrap_or(rest);
    format!("{adj}{ending} {noun} {suffix}")
}

#[derive(Component)]
pub struct Companion {
    pub id: Comp,
    pub role: Role,
    /// where they walk behind the hero (0, 1, 2)
    pub slot: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Spell {
    Heal,
    GreatHeal,
    Circle,
    Bolt,
    Fireball,
    Aimed,
}

#[derive(Clone, Copy, Debug)]
struct Cast {
    spell: Spell,
    target: Entity,
    t: f32,
    time: f32,
}

#[derive(Component)]
pub struct CompAi {
    pub target: Option<Entity>,
    attack_cd: f32,
    /// cooldowns: taunt/volley/whirl, slam/flame/execute, shield wall/shield
    cd: [f32; 3],
    cast: Option<Cast>,
    yaw: f32,
    /// seconds since anyone fought (a fallen companion gets up after a while of quiet)
    quiet: f32,
    /// where they step to get out of something about to strike
    dodge: Option<(Vec3, f32)>,
    /// the multipliers of their kind: damage, healing
    dmg: f32,
    heal: f32,
    /// until they can interrupt a spell again (a blow of the shield, the pommel)
    interrupt: f32,
}

impl CompAi {
    fn slot(role: Role, button: usize) -> usize {
        match (role, button) {
            (Role::Caster, _) => 1,
            (Role::Healer, 1) => 2,
            (_, b) => b.min(2),
        }
    }
    /// Is the great blow the second player calls with X (0) or Y (1) ready?
    pub fn ready(&self, role: Role, button: usize) -> bool {
        self.cd[Self::slot(role, button)] <= 0.0
    }
    /// Seconds until it is.
    pub fn cooldown(&self, role: Role, button: usize) -> f32 {
        self.cd[Self::slot(role, button)].max(0.0)
    }
}

impl Role {
    /// The great blows the second player calls, by button (X, Y).
    pub fn blow(self, button: usize) -> &'static str {
        match (self, button) {
            (Role::Tank, 0) => "Spott",
            (Role::Tank, _) => "Donnerschlag",
            (Role::Melee, 0) => "Wirbel",
            (Role::Melee, _) => "Hinrichtung",
            (Role::Ranged, 0) => "Salve",
            (Role::Ranged, _) => "Gezielter Schuss",
            (Role::Caster, _) => "Flammenkreis",
            (Role::Healer, 0) => "Heilkreis",
            (Role::Healer, _) => "Glutschild",
        }
    }
}

/// Spawn the companions about a place (entering a dungeon).
#[allow(clippy::too_many_arguments)]
pub fn spawn_party(commands: &mut Commands, server: &AssetServer, pa: &ProcAssets, meshes: &mut Assets<Mesh>, c: &Character, at: Vec3, yaw: f32, party: &[Comp]) -> Vec<Entity> {
    let mut out = Vec::new();
    // (Emberdawn: one follower walks with the hero; the others wait in town)
    for (slot, id) in party.iter().take(1).enumerate() {
        let d = def(*id);
        let k = kit(*id, c);
        let (mut stats, mut max_hp, _) = crate::player::compute_stats(&k, &Auras::default());
        let bond = bond_level(c, *id) as f32;
        let b = 1.0 + 0.04 * (bond - 1.0);
        // (as strong as a hero of their class with gear matched to the hero's; the shield sturdier, the others a
        // little less hard-hitting than the hero, who is still the one the tale is about)
        let (hp_k, dmg_k, heal_k, threat) = match d.role {
            Role::Tank => (1.75, 0.6, 0.0, 3.2),
            Role::Healer => (1.05, 0.35, 1.0, 1.0),
            Role::Ranged | Role::Caster => (1.0, 0.8, 0.0, 1.0),
            Role::Melee => (1.15, 0.8, 0.0, 1.0),
        };
        max_hp *= hp_k * b;
        if d.role == Role::Tank {
            stats.armor *= 1.8;
            stats.taken_mult *= 0.85;
        }
        let off = slot_offset(slot);
        let rot = Quat::from_rotation_y(yaw);
        let p = at + rot * Vec3::new(off.x, 0.0, off.y);
        let e = commands
            .spawn((
                Companion { id: *id, role: d.role, slot },
                CompAi { target: None, attack_cd: 1.0, cd: [2.0, 4.0, 0.0], cast: None, yaw, quiet: 0.0, dodge: None, dmg: dmg_k * b, heal: heal_k * b, interrupt: 0.0 },
                Unit {
                    name: d.name.into(),
                    level: c.level,
                    faction: Faction::Ally,
                    hp: max_hp,
                    max_hp,
                    res: 0.0,
                    max_res: 0.0,
                    res_kind: ResourceKind::None,
                    rank: Rank::Normal,
                    family: Family::Humanoid,
                    dead: false,
                    radius: 0.6,
                    height: 2.0,
                    combat_timer: 99.0,
                    recent_damage: 0.0,
                },
                stats,
                Auras::default(),
                ThreatMod(threat),
                AnimCtl { rate: 1.0, ..default() },
                Punch::default(),
                Transform::from_translation(p).with_rotation(rot),
                Visibility::default(),
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        let gear = crate::gear::hero_gear_as(&k, d.model, meshes);
        let look = models::Look { show: gear.show.clone(), tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) };
        models::spawn_visual(commands, server, e, d.model, k.appearance().scale(), look, pa, meshes);
        out.push(e);
    }
    out
}

fn slot_offset(slot: usize) -> Vec2 {
    match slot {
        0 => Vec2::new(-2.2, -2.2),
        1 => Vec2::new(2.2, -2.2),
        _ => Vec2::new(0.0, -4.0),
    }
}

/// Where the hero has walked lately (newest last): around a corner the companions, and the foes chasing them, go
/// by it instead of into the wall.
#[derive(Resource, Default)]
pub struct Trail(pub Vec<Vec3>);

impl Trail {
    /// The newest place on the trail that can be seen from `from` (if the goal itself cannot be).
    pub fn waypoint(&self, from: Vec3, goal: Vec3) -> Option<Vec3> {
        if crate::world::in_sight(from, goal) {
            return None;
        }
        self.0.iter().rev().find(|p| p.distance(from) > 1.0 && crate::world::in_sight(from, **p)).copied()
    }
}

fn lay_trail(mut trail: ResMut<Trail>, player: Query<&Transform, With<Player>>) {
    let Ok(p) = player.single() else { return };
    let here = p.translation;
    if trail.0.last().is_none_or(|l| l.distance(here) > 1.5) {
        // (a jump far away (a portal, a coach): the old trail means nothing there)
        if trail.0.last().is_some_and(|l| l.distance(here) > 20.0) {
            trail.0.clear();
        }
        trail.0.push(here);
        if trail.0.len() > 60 {
            trail.0.remove(0);
        }
    }
}

/// Everyone in the party, standing or fallen: (entity, where, hp fraction, max hp, alive).
type Member = (Entity, Vec3, f32, f32, bool);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn companion_ai(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    colliders: Option<Res<Colliders>>,
    vfxa: Res<VfxAssets>,
    mut comps: Query<(Entity, &Companion, &mut CompAi, &mut Transform, &mut Unit, &Stats, &mut AnimCtl, &mut Auras, Has<crate::coop::CoopHero>), (Without<Player>, Without<crate::combat::ai::Enemy>)>,
    mut foe_auras: Query<&mut Auras, (With<crate::combat::ai::Enemy>, Without<Companion>, Without<Player>)>,
    // (the hero, and in a game for two the second player's hero as well)
    heroes: Query<(Entity, &Transform, &Unit, &crate::combat::Target, &crate::combat::abilities::Caster, Has<crate::combat::PlayerTwo>), (Or<(With<Player>, With<crate::combat::PlayerTwo>)>, Without<Companion>)>,
    enemies: Query<(Entity, &Transform, &Unit, &crate::combat::ai::Enemy), (Without<Player>, Without<Companion>)>,
    mut threats: Query<&mut Threat>,
    mut auras: Query<&mut Auras, (Without<Companion>, Without<crate::combat::ai::Enemy>)>,
    grounds: Query<&GroundEffect>,
    mut dmg: MessageWriter<DamageMsg>,
    mut rng: ResMut<Rng>,
    trail: Res<Trail>,
    drive: Res<crate::coop::CoopInput>,
) {
    let dt = time.delta_secs();
    let Some((pe, ptf, pu, ptarget, pcaster, _)) = heroes.iter().find(|h| !h.5) else { return };
    let ppos = ptf.translation;
    // the party, to heal and to guard
    let mut members: Vec<Member> = vec![(pe, ppos, pu.hp_frac(), pu.max_hp, !pu.dead)];
    // (the second player's hero in a game for two is one of the party: healed, guarded, their foes fought)
    for (e, tf, u, ..) in heroes.iter().filter(|h| h.5) {
        members.push((e, tf.translation, u.hp_frac(), u.max_hp, !u.dead));
    }
    for (e, _, _, tf, u, ..) in &comps {
        members.push((e, tf.translation, u.hp_frac(), u.max_hp, !u.dead));
    }
    let party: Vec<Entity> = members.iter().map(|m| m.0).collect();
    // the foes in the fight: alive, near the hero, and fighting someone of the party
    let foes: Vec<(Entity, Vec3, f32, Option<Entity>, f32)> = enemies
        .iter()
        // (a foe charmed asleep is not one: a blow would wake it)
        .filter(|(fe, tf, u, en)| {
            !u.dead
                && tf.translation.distance(ppos) < 40.0
                && (en.state == crate::combat::ai::AiState::Chase)
                && en.target.is_some_and(|t| party.contains(&t))
                && !foe_auras.get(*fe).is_ok_and(|a| a.polymorphed())
        })
        .map(|(e, tf, u, en)| (e, tf.translation, u.radius, en.target, u.hp_frac()))
        .collect();
    let fighting = !foes.is_empty();
    // what the hero fights
    let hero_target = pcaster.engaged.or(ptarget.0).filter(|t| foes.iter().any(|f| f.0 == *t));
    let tank = comps.iter().find(|c| c.1.role == Role::Tank && !c.4.dead).map(|c| c.0);
    let tank_target = tank.and_then(|t| comps.get(t).ok()).and_then(|c| c.2.target);
    let danger: Vec<&GroundEffect> = grounds.iter().filter(|g| g.faction == Faction::Hostile && g.timer < g.delay + 0.05).collect();
    // (shields and walls put up on one another, given out after all have acted)
    let mut given: Vec<(Entity, Aura)> = Vec::new();

    for (e, comp, mut ai, mut tf, mut unit, stats, mut anim, my_auras, driven) in &mut comps {
        let my_auras: &Auras = &my_auras;
        let pos = tf.translation;
        // (the second player's companion: they steer, pick the foe and call the great blows; the rest it does itself)
        let steer = if driven { drive.mv } else { Vec2::ZERO };
        let (w0, w1) = (driven && drive.x, driven && drive.y);
        // ---------------------------------------------------------------- fallen
        if unit.dead {
            anim.dead = true;
            anim.speed = 0.0;
            ai.cast = None;
            anim.hold = None;
            ai.quiet = if fighting { 0.0 } else { ai.quiet + dt };
            if ai.quiet > 6.0 || pu.dead {
                // (up again once the fight is over)
                unit.dead = false;
                unit.hp = unit.max_hp * 0.5;
                anim.dead = false;
                ai.quiet = 0.0;
                vfx::aoe_burst(&mut commands, &vfxa, pos, 1.5, School::Holy, 0.7);
            }
            continue;
        }
        ai.attack_cd -= dt;
        ai.interrupt -= dt;
        for c in ai.cd.iter_mut() {
            *c -= dt;
        }
        anim.in_combat = fighting;
        let stunned = my_auras.stunned();
        let rooted = my_auras.rooted();
        // ---------------------------------------------------------------- whom to fight
        let reach_of = |t: Entity| foes.iter().find(|f| f.0 == t).copied();
        ai.target = if driven {
            // (whom the second player chose, else whoever is nearest to them, in front first)
            drive.target.filter(|t| enemies.get(*t).is_ok_and(|f| !f.2.dead)).or_else(|| {
                // (else the nearest that fights the party, near them)
                enemies
                    .iter()
                    .filter(|(fe, ftf, fu, _)| !fu.dead && ftf.translation.distance(pos) < 26.0 && reach_of(*fe).is_some())
                    .min_by(|a, b| a.1.translation.distance(pos).partial_cmp(&b.1.translation.distance(pos)).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|f| f.0)
            })
        } else {
            match comp.role {
            // the shield: first whatever is on someone else, then the hero's target, then the nearest
            Role::Tank => foes
                .iter()
                .filter(|f| f.3 != Some(e))
                .min_by(|a, b| a.1.distance(pos).partial_cmp(&b.1.distance(pos)).unwrap_or(std::cmp::Ordering::Equal))
                .map(|f| f.0)
                .or(ai.target.filter(|t| reach_of(*t).is_some()))
                .or(hero_target)
                .or_else(|| foes.first().map(|f| f.0)),
            _ => hero_target
                .or(tank_target.filter(|t| reach_of(*t).is_some()))
                .or(ai.target.filter(|t| reach_of(*t).is_some()))
                .or_else(|| foes.iter().min_by(|a, b| a.1.distance(ppos).partial_cmp(&b.1.distance(ppos)).unwrap_or(std::cmp::Ordering::Equal)).map(|f| f.0)),
            }
        };
        // (the second player may open a fight: any living foe near them, not only those already fighting)
        let target = if driven {
            ai.target
                .and_then(|t| enemies.get(t).ok())
                .filter(|(_, ftf, fu, _)| !fu.dead && ftf.translation.distance(pos) < 30.0)
                .map(|(fe, ftf, fu, fen)| (fe, ftf.translation, fu.radius, fen.target, fu.hp_frac()))
        } else {
            ai.target.and_then(reach_of)
        };
        let mut vel = Vec3::ZERO;
        let mut face: Option<Vec3> = None;
        // ---------------------------------------------------------------- out of harm's way
        if ai.dodge.is_none() {
            if let Some(g) = danger.iter().find(|g| g.contains(pos)) {
                let c = Vec3::new(g.center.x, pos.y, g.center.z);
                let away = (pos - c).with_y(0.0);
                let dir = match g.shape {
                    // (inside a ring's safe middle there is nothing to fear; out of the ring itself, inward)
                    crate::combat::projectile::Shape::Ring(inner) => -(away.normalize_or_zero()) * (away.length() - inner * 0.5).max(1.0),
                    crate::combat::projectile::Shape::Cone(d, _) => {
                        let side = Vec3::new(-d.y, 0.0, d.x);
                        side * if side.dot(away) >= 0.0 { 1.0 } else { -1.0 } * (g.radius * 0.7)
                    }
                    _ => away.normalize_or(Vec3::X) * (g.radius - away.length() + 1.5),
                };
                ai.dodge = Some((pos + dir, 1.6));
            }
        }
        if let Some((to, left)) = ai.dodge {
            let d = (to - pos).with_y(0.0);
            if d.length() < 0.4 || left <= 0.0 {
                ai.dodge = None;
            } else {
                ai.dodge = Some((to, left - dt));
                vel = d.normalize() * 7.5;
                face = Some(d.normalize());
                if ai.cast.is_some() {
                    ai.cast = None;
                    anim.hold = None;
                }
            }
        }
        // ---------------------------------------------------------------- a spell being cast
        if let Some(mut c) = ai.cast {
            c.t += dt;
            if stunned {
                ai.cast = None;
                anim.hold = None;
            } else if c.t >= c.time {
                ai.cast = None;
                anim.hold = None;
                anim.trigger(Anim::CastRelease);
                let hand = pos + Vec3::Y * 1.5 + tf.forward() * 0.6;
                match c.spell {
                    Spell::Heal | Spell::GreatHeal => {
                        let k = if c.spell == Spell::GreatHeal { 4.2 } else { 2.3 };
                        let amount = stats.spell_base * k * ai.heal;
                        dmg.write(DamageMsg { src: Some(e), dst: c.target, amount, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: false });
                        if let Some(m) = members.iter().find(|m| m.0 == c.target) {
                            vfx::aoe_burst(&mut commands, &vfxa, m.1, 1.4, School::Holy, 0.8);
                            let at = m.1;
                            crate::magic::with(&mut commands, move |fx| fx.holy_column(at, 0.9, 0.5));
                        }
                    }
                    Spell::Circle => {
                        for m in members.iter().filter(|m| m.4 && m.1.distance(pos) < 26.0) {
                            dmg.write(DamageMsg { src: Some(e), dst: m.0, amount: stats.spell_base * 1.7 * ai.heal, school: School::Holy, kind: DmgKind::Heal, crit: false, quiet: false });
                        }
                        vfx::ground_sigil(&mut commands, &vfxa, pos, 6.0, School::Holy, 1.4);
                        vfx::aoe_burst(&mut commands, &vfxa, pos, 6.0, School::Holy, 1.0);
                    }
                    Spell::Bolt | Spell::Fireball | Spell::Aimed => {
                        let (school, k, style) = match c.spell {
                            Spell::Fireball => (School::Fire, 1.9, ProjStyle::Orb),
                            Spell::Aimed => (School::Physical, 3.2, ProjStyle::Arrow),
                            _ => (School::Holy, 1.0, ProjStyle::Bolt),
                        };
                        let base = if c.spell == Spell::Aimed { stats.weapon_avg() } else { stats.spell_base };
                        let crit = rng.chance(stats.crit / 100.0);
                        let amount = base * k * ai.dmg * if crit { crate::combat::CRIT_MULT } else { 1.0 };
                        spawn_projectile(&mut commands, &vfxa, Projectile {
                            src: e, target: c.target, speed: if style == ProjStyle::Arrow { 44.0 } else { 26.0 }, school, amount, crit, kind: DmgKind::Direct,
                            aura: None, splash: 0.0, age: 0.0, arc: if style == ProjStyle::Arrow { 0.2 } else { 0.5 }, start: hand, style,
                        });
                    }
                }
            } else {
                ai.cast = Some(c);
                // (the one cast at stays in view)
                if let Some(m) = members.iter().find(|m| m.0 == c.target) {
                    face = Some((m.1 - pos).with_y(0.0).normalize_or_zero());
                } else if let Some(f) = reach_of(c.target) {
                    face = Some((f.1 - pos).with_y(0.0).normalize_or_zero());
                }
            }
        }
        let casting = ai.cast.is_some();
        // ---------------------------------------------------------------- the healer's work comes first
        if comp.role == Role::Healer && !casting && ai.dodge.is_none() && !stunned {
            let hurt: Vec<&Member> = members.iter().filter(|m| m.4 && m.2 < 0.9 && m.1.distance(pos) < 34.0).collect();
            let low = hurt.iter().min_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)).copied();
            // a shield on whoever is struck hard (the shield first of all)
            if ai.cd[2] <= 0.0 && (!driven || w1) {
                if let Some(m) = members.iter().filter(|m| m.4 && m.2 < if driven { 1.0 } else { 0.6 } && m.1.distance(pos) < 34.0).min_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)) {
                    ai.cd[2] = 14.0;
                    let amount = stats.spell_base * 2.6 * ai.heal;
                    given.push((m.0, Aura::new("ilvy_shield", "Glutschild", AuraKind::Shield(amount), 10.0, School::Holy, Glyph::Shield, true).from(e)));
                    let at = m.1;
                    vfx::aoe_burst(&mut commands, &vfxa, at, 1.6, School::Holy, 0.6);
                }
            }
            if ai.cd[0] <= 0.0 && if driven { w0 } else { hurt.len() >= 3 } {
                ai.cd[0] = 12.0;
                ai.cast = Some(Cast { spell: Spell::Circle, target: e, t: 0.0, time: 1.6 });
            } else if let Some(m) = low {
                let great = m.2 < 0.45;
                ai.cast = Some(Cast { spell: if great { Spell::GreatHeal } else { Spell::Heal }, target: m.0, t: 0.0, time: if great { 2.4 } else { 1.5 } });
            }
            if ai.cast.is_some() {
                anim.hold = Some(Anim::CastLoop);
                vfx::hand_sigil_on(&mut commands, e, Vec3::new(0.0, 1.3, 0.7), School::Holy, 1.2, 1.6, 1.0);
            }
        }
        let casting = ai.cast.is_some();
        // ---------------------------------------------------------------- fighting
        if let (Some(t), false, None) = (target, casting, ai.dodge) {
            let to = (t.1 - pos).with_y(0.0);
            let dist = to.length();
            let dir = to.normalize_or_zero();
            face = Some(dir);
            let want = comp.role.range();
            let reach = t.2 + 1.7;
            // (a foe round a corner: by the trail toward it)
            let way = trail.waypoint(pos, t.1).map(|w| (w - pos).with_y(0.0).normalize_or_zero());
            let dir_move = way.unwrap_or(dir);
            if want <= 0.0 {
                if dist > reach {
                    vel = dir_move * 7.0;
                }
            } else if dist > want + 6.0 || way.is_some() {
                vel = dir_move * 6.5;
            } else if dist < want * 0.35 {
                // (too near: a step back)
                vel = -dir * 3.5;
            }
            // (the shield and the blade stop a foe's long spell: a blow that stuns it a moment)
            // (and the archer's shot from afar)
            let reach_int = if comp.role == Role::Ranged { 30.0 } else { 9.0 };
            if !stunned && ai.interrupt <= 0.0 && matches!(comp.role, Role::Tank | Role::Melee | Role::Ranged) {
                let casting_foe = enemies
                    .iter()
                    .filter(|(_, ftf, fu, fen)| !fu.dead && ftf.translation.distance(pos) < reach_int && fen.cast.as_ref().is_some_and(|c| c.time >= 2.4 && c.elapsed > 0.6))
                    .map(|x| x.0)
                    .next();
                if let Some(f) = casting_foe {
                    if let Ok(mut fa) = foe_auras.get_mut(f) {
                        fa.apply(Aura::new("interrupt", "Unterbrochen", AuraKind::Stun, 0.6, School::Physical, Glyph::Star, false).from(e));
                        ai.interrupt = if comp.role == Role::Tank { 18.0 } else { 24.0 };
                        anim.trigger(Anim::Block);
                        if let Ok((_, ftf, ..)) = enemies.get(f) {
                            vfx::impact(&mut commands, &vfxa, ftf.translation + Vec3::Y * 1.6, School::Physical, 1.1);
                        }
                    }
                }
            }
            if !stunned {
                match comp.role {
                    Role::Tank => {
                        // taunt whatever is on someone else
                        if ai.cd[0] <= 0.0 && dist < 25.0 && if driven { w0 } else { t.3 != Some(e) } {
                            if let Ok(mut th) = threats.get_mut(t.0) {
                                th.taunt(e, 4.0);
                                ai.cd[0] = 8.0;
                                vfx::impact(&mut commands, &vfxa, t.1 + Vec3::Y * 1.6, School::Physical, 0.9);
                                anim.trigger(Anim::Taunt);
                            }
                        }
                        // the thunderclap, when they gather about him
                        let near = foes.iter().filter(|f| f.1.distance(pos) < 6.0).count();
                        if ai.cd[1] <= 0.0 && if driven { w1 && near >= 1 } else { near >= 2 } {
                            ai.cd[1] = 7.0;
                            for f in foes.iter().filter(|f| f.1.distance(pos) < 6.0) {
                                dmg.write(DamageMsg::new(e, f.0, stats.weapon_avg() * 0.7 * ai.dmg + 8.0, School::Physical, DmgKind::Melee, false));
                                if let Ok(mut th) = threats.get_mut(f.0) {
                                    th.add(e, stats.weapon_avg() * 2.0);
                                }
                            }
                            vfx::aoe_burst(&mut commands, &vfxa, pos, 6.0, School::Physical, 1.0);
                            anim.trigger(Anim::Attack2H);
                        }
                        // the shield wall, when struck hard
                        if ai.cd[2] <= 0.0 && unit.hp_frac() < 0.4 {
                            ai.cd[2] = 40.0;
                            given.push((e, Aura::new("shield_wall", "Schildwall", AuraKind::DamageTaken(0.5), 8.0, School::Physical, Glyph::Shield, true)));
                            anim.trigger(Anim::Block);
                        }
                        melee_swing(&mut ai, &mut anim, &mut dmg, &mut rng, stats, e, t, dist, reach, 1.0);
                    }
                    Role::Melee => {
                        let near = foes.iter().filter(|f| f.1.distance(pos) < 5.0).count();
                        if ai.cd[0] <= 0.0 && if driven { w0 && near >= 1 } else { near >= 2 } {
                            ai.cd[0] = 9.0;
                            for f in foes.iter().filter(|f| f.1.distance(pos) < 5.0) {
                                dmg.write(DamageMsg::new(e, f.0, stats.weapon_avg() * 1.1 * ai.dmg, School::Physical, DmgKind::Melee, rng.chance(stats.crit / 100.0)));
                            }
                            let at = pos + Vec3::Y * 1.0;
                            crate::magic::with(&mut commands, move |m| m.slash(at, Vec3::Z, 4.5, 0.0, 1.0, 0.4, crate::magic::spells::STEEL, 0.3));
                            anim.trigger(Anim::Spin);
                        } else if ai.cd[1] <= 0.0 && dist <= reach + 0.5 && if driven { w1 } else { t.4 < 0.25 } {
                            ai.cd[1] = 6.0;
                            dmg.write(DamageMsg::new(e, t.0, stats.weapon_avg() * 3.0 * ai.dmg, School::Physical, DmgKind::Melee, true));
                            anim.trigger(Anim::Attack2H);
                            ai.attack_cd = stats.weapon_speed;
                        }
                        melee_swing(&mut ai, &mut anim, &mut dmg, &mut rng, stats, e, t, dist, reach, 1.0);
                    }
                    Role::Ranged => {
                        if dist < 34.0 {
                            if ai.cd[0] <= 0.0 && if driven { w0 } else { foes.len() >= 2 } {
                                ai.cd[0] = 10.0;
                                // a volley: a bolt for each of three
                                for f in foes.iter().take(3) {
                                    let hand = pos + Vec3::Y * 1.4 + dir * 0.6;
                                    spawn_projectile(&mut commands, &vfxa, Projectile {
                                        src: e, target: f.0, speed: 44.0, school: School::Physical, amount: stats.weapon_avg() * 0.9 * ai.dmg, crit: false, kind: DmgKind::Ranged,
                                        aura: None, splash: 0.0, age: 0.0, arc: 0.25, start: hand, style: ProjStyle::Arrow,
                                    });
                                }
                                anim.trigger(Anim::Shoot);
                            } else if ai.cd[1] <= 0.0 && if driven { w1 } else { dist > 6.0 } {
                                ai.cd[1] = 8.0;
                                ai.cast = Some(Cast { spell: Spell::Aimed, target: t.0, t: 0.0, time: 1.8 });
                                anim.hold = Some(Anim::Aim);
                            } else if ai.attack_cd <= 0.0 {
                                ai.attack_cd = stats.weapon_speed * 0.75;
                                let hand = pos + Vec3::Y * 1.4 + dir * 0.6;
                                let crit = rng.chance(stats.crit / 100.0);
                                let amount = stats.weapon_avg() * 0.85 * ai.dmg * if crit { crate::combat::CRIT_MULT } else { 1.0 };
                                spawn_projectile(&mut commands, &vfxa, Projectile {
                                    src: e, target: t.0, speed: 44.0, school: School::Physical, amount, crit, kind: DmgKind::Ranged,
                                    aura: None, splash: 0.0, age: 0.0, arc: 0.25, start: hand, style: ProjStyle::Arrow,
                                });
                                anim.trigger(Anim::Shoot);
                            }
                        }
                    }
                    Role::Caster => {
                        if dist < 34.0 {
                            let cluster = foes.iter().filter(|f| f.1.distance(t.1) < 4.5).count();
                            if ai.cd[1] <= 0.0 && if driven { w0 || w1 } else { cluster >= 2 } {
                                ai.cd[1] = 11.0;
                                let mut g = GroundEffect::new(e, Faction::Ally, t.1, 4.5, stats.spell_base * 2.2 * ai.dmg, School::Fire);
                                g.delay = 0.6;
                                g.vfx_scale = 1.2;
                                commands.spawn((g, DespawnOnExit(AppState::Playing)));
                                vfx::ground_sigil(&mut commands, &vfxa, t.1, 4.5, School::Fire, 0.8);
                                anim.trigger(Anim::Raise);
                            } else if ai.attack_cd <= 0.0 {
                                ai.attack_cd = 0.4;
                                ai.cast = Some(Cast { spell: Spell::Fireball, target: t.0, t: 0.0, time: 1.9 });
                                anim.hold = Some(Anim::CastLoop);
                                vfx::hand_sigil_on(&mut commands, e, Vec3::new(0.0, 1.3, 0.7), School::Fire, 1.5, 2.0, 1.0);
                            }
                        }
                    }
                    Role::Healer => {
                        // (with no one to heal: a bolt of light now and then)
                        if ai.attack_cd <= 0.0 && dist < 30.0 {
                            ai.attack_cd = 3.5;
                            ai.cast = Some(Cast { spell: Spell::Bolt, target: t.0, t: 0.0, time: 1.7 });
                            anim.hold = Some(Anim::CastLoop);
                        }
                    }
                }
            }
        } else if driven {
            // (the second player's companion stands where it was left; far behind, it is brought along)
            if pos.distance(ppos) > 40.0 {
                let spot = ppos + ptf.rotation * Vec3::new(2.5, 0.0, -2.5);
                tf.translation = Vec3::new(spot.x, ground_height(&terrain, spot.x, spot.z), spot.z);
            }
        } else if target.is_none() && !casting && ai.dodge.is_none() {
            // ---------------------------------------------------------------- following
            let rot = ptf.rotation;
            let off = slot_offset(comp.slot);
            let mut spot = ppos + rot * Vec3::new(off.x, 0.0, off.y);
            // (around a corner: along the hero's trail)
            if let Some(w) = trail.waypoint(pos, ppos) {
                spot = w;
            } else if !crate::world::walkable_at(&terrain, Vec2::new(spot.x, spot.z)) {
                spot = ppos;
            }
            let to = (spot - pos).with_y(0.0);
            let l = to.length();
            if l > 50.0 {
                // (left far behind: they catch up)
                tf.translation = Vec3::new(spot.x, ground_height(&terrain, spot.x, spot.z), spot.z);
            } else if l > 0.8 {
                vel = to / l * (l * 2.2).clamp(2.0, 9.0);
                face = Some(to / l);
            } else {
                face = Some(rot * Vec3::Z);
            }
            ai.attack_cd = ai.attack_cd.max(0.3);
        }
        if steer.length() > 0.2 {
            // (the stick: run that way; a spell in hand is let go)
            vel = Vec3::new(steer.x, 0.0, steer.y) * 6.6;
            if ai.target.is_none() || comp.role != Role::Healer {
                face = Some(Vec3::new(steer.x, 0.0, steer.y).normalize());
            }
            if ai.cast.is_some() {
                ai.cast = None;
                anim.hold = None;
            }
        } else if driven && drive.dodge {
            // (the roll: a leap the way they face)
            let f = Quat::from_rotation_y(ai.yaw) * Vec3::Z;
            ai.dodge = Some((pos + f * 6.0, 0.5));
        }
        let casting = ai.cast.is_some();
        if rooted || stunned || (casting && steer.length() <= 0.2) {
            vel = Vec3::ZERO;
        }
        // ---------------------------------------------------------------- moving
        let pos = tf.translation;
        let mut np = Vec2::new(pos.x + vel.x * dt, pos.z + vel.z * dt);
        if let Some(col) = &colliders {
            np = col.resolve(np, 0.4);
        }
        if crate::world::walkable_at(&terrain, np) {
            tf.translation.x = np.x;
            tf.translation.z = np.y;
        } else if crate::world::walkable_at(&terrain, Vec2::new(np.x, pos.z)) {
            tf.translation.x = np.x;
        } else if crate::world::walkable_at(&terrain, Vec2::new(pos.x, np.y)) {
            tf.translation.z = np.y;
        }
        tf.translation.y = ground_height(&terrain, tf.translation.x, tf.translation.z);
        if let Some(f) = face {
            if f.length() > 0.1 {
                let ty = f.x.atan2(f.z);
                ai.yaw += wrap_angle(ty - ai.yaw) * (10.0 * dt).min(1.0);
            }
        }
        tf.rotation = Quat::from_rotation_y(ai.yaw);
        anim.speed = Vec2::new(vel.x, vel.z).length();
        // (they rest as the hero does: back to full between fights)
        if !fighting && unit.combat_timer > 4.0 {
            unit.hp = (unit.hp + unit.max_hp * 0.12 * dt).min(unit.max_hp);
        }
    }
    for (to, a) in given {
        if let Ok(mut c) = comps.get_mut(to) {
            c.7.apply(a);
        } else if let Ok(mut pa) = auras.get_mut(to) {
            pa.apply(a);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn melee_swing(ai: &mut CompAi, anim: &mut AnimCtl, dmg: &mut MessageWriter<DamageMsg>, rng: &mut Rng, stats: &Stats, e: Entity, t: (Entity, Vec3, f32, Option<Entity>, f32), dist: f32, reach: f32, k: f32) {
    if ai.attack_cd <= 0.0 && dist <= reach + 0.6 {
        ai.attack_cd = stats.weapon_speed * stats.haste_mult();
        let crit = rng.chance(stats.crit / 100.0);
        let amount = stats.weapon_hit(rng) * k * ai.dmg * if crit { crate::combat::CRIT_MULT } else { 1.0 };
        dmg.write(DamageMsg::new(e, t.0, amount, School::Physical, DmgKind::Melee, crit));
        anim.trigger(*rng.pick(&[Anim::AttackA, Anim::AttackB, Anim::AttackC]));
    }
}

/// When the hero falls, so does the fight: the companions stand back up with them.
fn companions_with_hero(player: Query<&Unit, (With<Player>, Without<Companion>)>, mut comps: Query<(&mut Unit, &mut AnimCtl, &mut CompAi), With<Companion>>, mut was_dead: Local<bool>) {
    let Ok(pu) = player.single() else { return };
    if *was_dead && !pu.dead {
        for (mut u, mut a, mut ai) in &mut comps {
            u.dead = false;
            u.hp = u.max_hp;
            a.dead = false;
            ai.cast = None;
            ai.target = None;
        }
    }
    *was_dead = pu.dead;
}

// ---------------------------------------------------------------- the party's frames

#[derive(Component)]
struct PartyFrames;

#[derive(Component)]
struct PartyBar(usize);

#[derive(Component)]
struct PartyName(usize);

fn party_frames(
    mut commands: Commands,
    ga: Res<crate::assets::GameAssets>,
    comps: Query<(&Companion, &Unit)>,
    second: Query<&Unit, With<crate::combat::PlayerTwo>>,
    frames: Query<Entity, With<PartyFrames>>,
    mut bars: Query<(&PartyBar, &mut Node, &mut BackgroundColor)>,
    mut names: Query<(&PartyName, &mut Text, &mut TextColor)>,
    state: Option<Res<State<crate::states::PlayState>>>,
    mut shown: Local<usize>,
    mut was_visible: Local<Option<bool>>,
) {
    let mut list: Vec<(&Companion, &Unit)> = comps.iter().collect();
    list.sort_by_key(|c| c.0.slot);
    // (in a game for two the second player's hero heads the list: their name, gold for a hero)
    let mut list: Vec<(String, Color, &Unit)> = list.into_iter().map(|(c, u)| (def(c.id).name.to_string(), def(c.id).role.colour(), u)).collect();
    if let Ok(u) = second.single() {
        list.insert(0, (format!("{} (Spieler 2)", u.name), GOLD, u));
    }
    let visible = state.is_some_and(|s| !matches!(s.get(), crate::states::PlayState::Menu));
    if list.len() != *shown || (frames.is_empty() && !list.is_empty()) {
        for f in &frames {
            commands.entity(f).try_despawn();
        }
        *shown = list.len();
        *was_visible = None;
        if list.is_empty() {
            return;
        }
        let phone = crate::platform::is_phone();
        commands
            .spawn((
                // (below the place where the hints come up, so that neither hides the other)
                Node { position_type: PositionType::Absolute, left: px(14), top: px(if phone { 236 } else { 300 }), flex_direction: FlexDirection::Column, row_gap: px(5), ..default() },
                PartyFrames,
                Pickable::IGNORE,
                GlobalZIndex(5),
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|col| {
                for (i, (name, colour, _)) in list.iter().enumerate() {
                    col.spawn((
                        Node { width: px(190), flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::axes(px(8), px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(6)), ..default() },
                        BackgroundColor(INDIGO.with_alpha(0.72)),
                        BorderColor::all(colour.with_alpha(0.6)),
                    ))
                    .with_children(|f| {
                        f.spawn((text(&ga, name, FontKind::Bold, 13.0, PARCH), PartyName(i)));
                        f.spawn((Node { width: percent(100), height: px(8), border_radius: BorderRadius::all(px(4)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.05, 0.03, 0.08, 0.9))))
                            .with_children(|b| {
                                b.spawn((Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgb(0.25, 0.75, 0.3)), PartyBar(i)));
                            });
                    });
                }
            });
        return;
    }
    if *was_visible != Some(visible) {
        *was_visible = Some(visible);
        for f in &frames {
            commands.entity(f).try_insert(if visible { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    for (b, mut n, mut bg) in &mut bars {
        if let Some((_, _, u)) = list.get(b.0) {
            let f = u.hp_frac();
            n.width = percent(f * 100.0);
            bg.0 = if u.dead { Color::srgb(0.3, 0.3, 0.3) } else if f < 0.35 { Color::srgb(0.85, 0.25, 0.2) } else { Color::srgb(0.25, 0.75, 0.3) };
        }
    }
    for (pn, mut t, mut tc) in &mut names {
        if let Some((name, _, u)) = list.get(pn.0) {
            let want = if u.dead { format!("{} (gefallen)", name) } else { name.clone() };
            if t.0 != want {
                t.0 = want;
            }
            tc.0 = if u.dead { PARCH_DIM } else { PARCH };
        }
    }
}

pub struct PartyPlugin;

// ---------------------------------------------------------------- what the companions say (Emberdawn 3.0)

/// When a companion speaks up: going down, the hero in need, the hall won.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    Down,
    Hurt,
    Won,
}

/// A companion's words for a moment (two to choose from, so that it is not always the same).
/// Two lines each: for `Down` the first is for the first depth and the second for one further down; for `Won` the
/// first is for a win that cost a fall and the second for a clean one.
pub fn words(id: Comp, m: Moment) -> [&'static str; 2] {
    use Moment::*;
    match (id, m) {
        (Comp::Hagen, Down) => ["Hinter mich. Was hier unten wartet, trifft zuerst meinen Schild.", "Tiefer also. Haltet die Augen offen, die Gänge lügen."],
        (Comp::Hagen, Hurt) => ["Zurück zu mir, ich halte sie auf!", "Trinkt etwas, ich nehme ihren Zorn!"],
        (Comp::Hagen, Won) => ["Das hätte schlimmer ausgehen können. Steht auf, weiter.", "Der Schild hält. Gut gekämpft."],
        (Comp::Ilvy, Down) => ["Die Glut ist hier dünn. Bleibt in meiner Nähe, dann reicht mein Licht.", "Ich spüre Asche in der Luft. Tiefer als zuvor."],
        (Comp::Ilvy, Hurt) => ["Bleibt stehen, ich heile Euch!", "Nicht so weit vor, ich erreiche Euch kaum!"],
        (Comp::Ilvy, Won) => ["Das war knapp. Ich bringe Euch wieder auf die Beine.", "Niemand verloren. Die Glut ist mit uns."],
        (Comp::Fenn, Down) => ["Spuren, frisch. Es sind viele, und sie warten.", "Ich zähle mindestens drei Rudel. Leise jetzt."],
        (Comp::Fenn, Hurt) => ["Ich decke Euch, zieht Euch zurück!", "Weg da, ich hab sie im Visier!"],
        (Comp::Fenn, Won) => ["Das war das letzte. Ich höre nichts mehr.", "Sauberer Schuss, sauberer Sieg."],
        (Comp::Liora, Down) => ["Hier unten brennt die Luft fast von selbst. Herrlich.", "Mehr Dunkel. Gebt mir einen Grund, es anzuzünden."],
        (Comp::Liora, Hurt) => ["Weg von ihnen, ich brenne sie nieder!", "Ihr blutet! Lasst mich das regeln!"],
        (Comp::Liora, Won) => ["Nichts mehr da, was brennen könnte. Und Ihr lebt noch, gerade so.", "Asche zu Asche. Ich liebe diesen Teil."],
        (Comp::Garrek, Down) => ["Endlich. Ich dachte schon, wir gehen nur spazieren.", "Tiefer, stärker, besser. Los!"],
        (Comp::Garrek, Hurt) => ["Steht auf, das ist doch nur ein Kratzer!", "Ich hol sie von Euch runter!"],
        (Comp::Garrek, Won) => ["Ihr seid hart im Nehmen. Wer ist der Nächste?", "Zu schnell vorbei. Gehen wir tiefer?"],
    }
}

/// The first companion speaks at the moments that matter, now and then, as a line in the log.
fn chatter(
    run: Option<Res<crate::dungeon::Run>>,
    comps: Query<&Companion>,
    hero: Query<&Unit, With<Player>>,
    time: Res<Time>,
    mut seen: Local<Option<(crate::data::dungeons::DungeonId, u32, bool)>>,
    mut quiet: Local<f32>,
    mut rng: Local<Option<Rng>>,
    mut toasts: MessageWriter<crate::ui::Toast>,
) {
    *quiet -= time.delta_secs();
    let Some(run) = run else {
        *seen = None;
        *quiet = 0.0;
        return;
    };
    let Some(c) = comps.iter().min_by_key(|c| c.slot) else { return };
    let rng = rng.get_or_insert_with(|| Rng::new(0xC0_4A_77));
    // (which of the two lines fits: going down the first time or deeper; a win with or without a fallen hero)
    let (deeper, clean) = (run.depth > 1, run.deaths == 0);
    let mut say = |m: Moment, rng: &mut Rng| {
        let w = words(c.id, m);
        let i = match m {
            Moment::Down => deeper as usize,
            Moment::Won => clean as usize,
            Moment::Hurt => (rng.next_u32() % 2) as usize,
        };
        let line = w[i];
        toasts.write(crate::ui::Toast::emote(&format!("{}: „{line}“", def(c.id).name)));
    };
    let now = (run.id, run.depth, run.done);
    match *seen {
        None => {
            // (a moment after coming in, not on top of the hall's own banner)
            if *quiet < -2.5 {
                *seen = Some(now);
                *quiet = 25.0;
                say(Moment::Down, rng);
            }
            return;
        }
        Some((id, depth, done)) => {
            if (id, depth) != (now.0, now.1) {
                *seen = None;
                *quiet = 0.0;
                return;
            }
            if run.done && !done {
                *seen = Some(now);
                *quiet = 25.0;
                say(Moment::Won, rng);
                return;
            }
        }
    }
    if *quiet <= 0.0 && hero.single().is_ok_and(|u| !u.dead && u.hp_frac() < 0.3) {
        *quiet = 45.0;
        say(Moment::Hurt, rng);
    }
}

impl Plugin for PartyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Trail>().add_systems(
            Update,
            (lay_trail, companion_ai, companions_with_hero)
                .chain()
                .in_set(crate::combat::CombatSet::Act)
                .run_if(in_state(AppState::Playing).and_then(sim_running)),
        )
        .add_systems(Update, party_frames.run_if(in_state(AppState::Playing)))
        .add_systems(Update, chatter.run_if(in_state(AppState::Playing).and_then(sim_running)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_companion_has_two_lines_for_every_moment() {
        for id in [Comp::Hagen, Comp::Ilvy, Comp::Fenn, Comp::Liora, Comp::Garrek] {
            for m in [Moment::Down, Moment::Hurt, Moment::Won] {
                let w = words(id, m);
                assert!(!w[0].is_empty() && w[0] != w[1], "{id:?} {m:?}");
            }
        }
    }

    #[test]
    fn bonds_grow() {
        let mut c = Character::default();
        assert_eq!(bond_level(&c, Comp::Hagen), 1);
        add_bond(&mut c, Comp::Hagen);
        assert_eq!(bond_level(&c, Comp::Hagen), 2);
        for _ in 0..2 {
            add_bond(&mut c, Comp::Hagen);
        }
        assert_eq!(bond_level(&c, Comp::Hagen), 3);
        for _ in 0..100 {
            add_bond(&mut c, Comp::Hagen);
        }
        assert_eq!(bond_level(&c, Comp::Hagen), 10);
    }

    #[test]
    fn names_take_their_colours() {
        assert_eq!(rename("Robuster Brustpanzer des Bären", "Gehärtet", "der Wacht"), "Gehärteter Brustpanzer der Wacht");
        assert_eq!(rename("Schlichte Robe der Eule", "Geweiht", "der Eule"), "Geweihte Robe der Eule");
        let c = Character::default();
        let k = kit(Comp::Liora, &c);
        assert!(k.equipment.iter().flatten().all(|it| it.name.starts_with("Glühend")));
    }
}
