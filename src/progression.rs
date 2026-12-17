//! Experience & levels, death & resurrection, discovery, travel/hearth, autosave, victory.

use crate::audio::Sfx;
use crate::combat::{Aura, AuraKind, Auras, Died, Player, Unit};
use crate::data::abilities::{class_abilities, Glyph};
use crate::data::quests::{xp_to_next, MAX_LEVEL, Q};
use crate::data::School;
use crate::player::Mover;
use crate::save::{self, Character};
use crate::states::{AppState, PlayState};
use crate::ui::Toast;
use crate::util::*;
use crate::vfx::{self, VfxAssets};
use crate::world::layout::*;
use crate::world::terrain::{ground_height, Terrain};
use crate::world::CurrentZone;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

#[derive(Message, Clone, Copy)]
pub struct GainXp {
    pub amount: u32,
    pub at: Option<Vec3>,
}

/// Request to save now (autosave triggers).
#[derive(Message, Clone, Copy)]
pub struct SaveNow;

/// The experience a Glutstufe takes (beyond the highest level), the more the more there are.
pub fn paragon_need(p: u32) -> u32 {
    45_000 + 1_500 * p.min(100)
}

/// What the Glutstufen give: half a percent more damage and health each, up to a hundred of them.
pub fn paragon_bonus(p: u32) -> f32 {
    p.min(100) as f32 * 0.005
}

/// Request a teleport with a fade (hearth, coach, resurrection).
#[derive(Resource, Default)]
pub struct PendingTravel(pub Option<(Vec3, f32, &'static str)>);

fn gain_xp(
    mut ev: MessageReader<GainXp>,
    mut character: ResMut<Character>,
    mut player: Query<(&mut Unit, &Transform), With<Player>>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut commands: Commands,
    vfxa: Res<VfxAssets>,
    mut save: MessageWriter<SaveNow>,
    mut fct: MessageWriter<crate::ui::FloatText>,
) {
    for e in ev.read() {
        if e.amount == 0 {
            continue;
        }
        // (at the highest level, experience goes on: into Glutstufen, a little more strength each, and into marks of
        // ember, one for every 2 500)
        if character.level >= MAX_LEVEL {
            let before = character.xp;
            character.xp += e.amount;
            let n = (character.xp / 2500).saturating_sub(before / 2500);
            if n > 0 {
                character.marks += n;
                toasts.write(Toast::progress(&format!("+{n} Glutmarke{}", if n > 1 { "n" } else { "" })));
            }
            if let Some(at) = e.at {
                fct.write(crate::ui::FloatText::xp(at, e.amount));
            }
            while character.xp >= paragon_need(character.paragon) {
                character.xp -= paragon_need(character.paragon);
                character.paragon += 1;
                let p = character.paragon;
                let bonus = paragon_bonus(p) * 100.0;
                toasts.write(Toast::banner(&format!("Glutstufe {p}"), &format!("+{bonus:.1} % Schaden und Gesundheit")));
                sfx.write(Sfx::ui("level_up"));
                if let Ok((_, tf)) = player.single_mut() {
                    vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 3.0, School::Fire, 1.4);
                    vfx::ground_sigil(&mut commands, &vfxa, tf.translation, 3.0, School::Fire, 2.0);
                }
                save.write(SaveNow);
            }
            continue;
        }
        character.xp += e.amount;
        if let Some(at) = e.at {
            fct.write(crate::ui::FloatText::xp(at, e.amount));
        }
        while character.level < MAX_LEVEL && character.xp >= xp_to_next(character.level) {
            character.xp -= xp_to_next(character.level);
            character.level += 1;
            let lvl = character.level;
            if lvl >= MAX_LEVEL {
                character.xp = 0;
            }
            let mut lines = vec![format!("Ihr habt Stufe {lvl} erreicht!")];
            // (the specialisations' abilities come with their talents, not with a level)
            for a in class_abilities(character.class) {
                if a.level == lvl && crate::data::specs::spec_of_ability(a.id).is_none() && crate::data::ascents::ascent_of_ability(a.id).is_none() {
                    lines.push(format!("Neue Fähigkeit: {}", a.name));
                }
            }
            if lvl >= 5 {
                lines.push("+1 Talentpunkt".into());
            }
            if lvl == crate::data::specs::UNLOCK_LEVEL {
                lines.push("Spezialisierung wählbar (Gildenmeisterin Odila, Herdmoor)".into());
            } else if lvl > crate::data::specs::UNLOCK_LEVEL && (lvl <= 40 || (lvl <= 50 && lvl % 2 == 0)) {
                lines.push("+1 Spezialisierungspunkt".into());
            }
            if lvl == crate::data::ascents::UNLOCK_LEVEL {
                lines.push("Pfad des Aufstiegs wählbar (Gildenmeisterin Odila)".into());
            } else if lvl > crate::data::ascents::UNLOCK_LEVEL {
                lines.push("+1 Aufstiegspunkt".into());
            }
            toasts.write(Toast::banner(&format!("Stufe {lvl}"), &lines[1..].join(" · ")));
            sfx.write(Sfx::ui("level_up"));
            if let Ok((mut u, tf)) = player.single_mut() {
                u.hp = u.max_hp;
                if u.res_kind == crate::data::ResourceKind::Mana {
                    u.res = u.max_res;
                }
                vfx::aoe_burst(&mut commands, &vfxa, tf.translation, 3.0, School::Holy, 1.4);
                vfx::ground_sigil(&mut commands, &vfxa, tf.translation, 3.0, School::Holy, 2.0);
                for i in 0..24 {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    vfx::particle(&mut commands, &vfxa, tf.translation + Vec3::new(a.cos() * 1.2, 0.2, a.sin() * 1.2), Vec3::new(0.0, 5.0 + (i % 3) as f32, 0.0), School::Holy, 1.2, 0.35, -0.5, i % 2 == 0);
                }
            }
            save.write(SaveNow);
        }
    }
}

/// Player death → Dead state.
fn player_death(
    mut died: MessageReader<Died>,
    player: Query<Entity, With<Player>>,
    mut next: ResMut<NextState<PlayState>>,
    mut character: ResMut<Character>,
    mut sfx: MessageWriter<Sfx>,
    mut anim: Query<&mut crate::models::AnimCtl, With<Player>>,
) {
    let Ok(pe) = player.single() else { return };
    for d in died.read() {
        if d.entity == pe {
            character.deaths += 1;
            next.set(PlayState::Dead);
            sfx.write(Sfx::ui("death"));
            if let Ok(mut a) = anim.single_mut() {
                a.dead = true;
            }
        }
    }
}

pub fn nearest_graveyard(pos: Vec3) -> Vec3 {
    // (in a dungeon: back at its start, inside, with the party)
    if let Some(d) = crate::data::dungeons::at(Vec2::new(pos.x, pos.z)) {
        return d.world(d.start);
    }
    if pos.x > 1200.0 {
        // crypt: respawn at the entrance outside
        return Vec3::new(CRYPT_ENTRANCE.x + 6.0, 0.0, CRYPT_ENTRANCE.y + 6.0);
    }
    if Vec2::new(pos.x, pos.z).length() < LAKE_RADIUS + 20.0 {
        return Vec3::new(BRIDGE_START.x + 4.0, 0.0, BRIDGE_START.y + 8.0);
    }
    let p = Vec2::new(pos.x, pos.z);
    let best = HUBS
        .iter()
        .map(|h| h.graveyard)
        .chain(SPIRIT_HEALERS.iter().copied())
        .min_by(|a, b| a.distance(p).partial_cmp(&b.distance(p)).unwrap())
        .unwrap();
    Vec3::new(best.x, 0.0, best.y)
}

/// Called by the death screen.
pub fn resurrect(
    player: &mut Query<(&mut Unit, &mut Transform, &mut Auras, &mut Mover, &mut crate::models::AnimCtl), With<Player>>,
    terrain: &Terrain,
) -> Option<Vec3> {
    let Ok((mut u, mut tf, mut auras, mut mv, mut anim)) = player.single_mut() else { return None };
    let mut to = nearest_graveyard(tf.translation);
    to.y = ground_height(terrain, to.x, to.z);
    tf.translation = to;
    mv.last_safe = to;
    mv.dash = None;
    u.dead = false;
    u.hp = u.max_hp * 0.6;
    if u.res_kind == crate::data::ResourceKind::Mana {
        u.res = u.max_res * 0.6;
    }
    u.combat_timer = 99.0;
    auras.0.clear();
    auras.apply(Aura::new("weakened", "Geschwächt", AuraKind::DamageDone(0.75), 30.0, School::Shadow, Glyph::Skull, false));
    anim.dead = false;
    Some(to)
}

/// Zone banners, landmark discovery, hub discovery.
#[allow(clippy::too_many_arguments)]
fn discovery(
    player: Query<&Transform, With<Player>>,
    terrain: Res<Terrain>,
    mut zone: ResMut<CurrentZone>,
    mut character: ResMut<Character>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
    mut xp: MessageWriter<GainXp>,
    mut timer: Local<f32>,
    time: Res<Time>,
    mut save: MessageWriter<SaveNow>,
) {
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = 0.4;
    let Ok(tf) = player.single() else { return };
    let p = tf.translation;
    let z = terrain.zone(p.x, p.z);
    if z != zone.0 {
        zone.0 = z;
        // (a dungeon names itself as the hero comes in)
        if crate::data::dungeons::at(Vec2::new(p.x, p.z)).is_none() {
            toasts.write(Toast::zone(z.name(), z.levels()));
        }
        save.write(SaveNow);
    }
    let p2 = Vec2::new(p.x, p.z);
    for lm in LANDMARKS {
        if p2.distance(lm.pos) < lm.radius && !character.landmarks.iter().any(|l| l == lm.name) {
            character.landmarks.push(lm.name.to_string());
            let lvl = character.level;
            xp.write(GainXp { amount: (20 + lvl * 8) as u32, at: None });
            toasts.write(Toast::discover(lm.name));
            sfx.write(Sfx::ui("discover"));
        }
    }
    for h in &HUBS {
        if p2.distance(h.pos) < h.radius + 6.0 && !character.hubs.contains(&h.id) {
            character.hubs.push(h.id);
            toasts.write(Toast::info(&format!("Kutschstation entdeckt: {}", h.name)));
        }
    }
}

/// Fade-out → teleport → fade-in.
fn do_travel(
    mut pending: ResMut<PendingTravel>,
    mut fade: ResMut<crate::ui::ScreenFade>,
    mut player: Query<(&mut Transform, &mut Mover), With<Player>>,
    terrain: Res<Terrain>,
    mut next: ResMut<NextState<PlayState>>,
    state: Res<State<PlayState>>,
    mut sfx: MessageWriter<Sfx>,
    mut cams: Query<&mut Transform, (With<Camera3d>, Without<Player>, Without<crate::coop::CoopCam>)>,
) {
    let Some((to, yaw, snd)) = pending.0 else { return };
    if *state.get() != PlayState::Travel {
        next.set(PlayState::Travel);
        fade.start(0.9);
        sfx.write(Sfx::ui(snd));
        return;
    }
    if fade.t < fade.max * 0.5 {
        return;
    }
    if let Ok((mut tf, mut mv)) = player.single_mut() {
        let y = ground_height(&terrain, to.x, to.z);
        tf.translation = Vec3::new(to.x, y, to.z);
        mv.yaw = yaw;
        mv.last_safe = tf.translation;
        mv.mounted = false;
        for mut c in &mut cams {
            c.translation = tf.translation + Vec3::new(0.0, 6.0, 9.0);
        }
    }
    pending.0 = None;
    next.set(PlayState::World);
}

/// Sync live state into the save and write it.
pub fn sync_character(character: &mut Character, player: &Query<(&Transform, &Unit, &Mover), With<Player>>) {
    if let Ok((tf, u, mv)) = player.single() {
        sync_from(character, tf, u, mv);
    }
}

pub fn sync_from(character: &mut Character, tf: &Transform, u: &Unit, mv: &Mover) {
    if !u.dead {
        character.pos = [tf.translation.x, tf.translation.y, tf.translation.z];
        character.yaw = mv.yaw;
        character.hp_frac = u.hp_frac();
    }
}

#[allow(clippy::too_many_arguments)]
fn autosave(
    time: Res<Time<Real>>,
    mut timer: Local<f32>,
    mut req: MessageReader<SaveNow>,
    mut character: ResMut<Character>,
    player: Query<(&Transform, &Unit, &Mover), With<Player>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut indicator: ResMut<crate::ui::SaveIndicator>,
    vtime: Res<Time>,
    mut partner: Option<ResMut<save::Partner>>,
    second: Query<(&Transform, &Unit, &Mover), With<crate::combat::PlayerTwo>>,
) {
    character.bypass_change_detection().playtime += vtime.delta_secs();
    if let Some(p) = partner.as_mut() {
        p.bypass_change_detection().0.playtime += vtime.delta_secs();
    }
    *timer += time.delta_secs();
    let mut want = req.read().count() > 0;
    let mut suspend = false;
    for e in lifecycle.read() {
        if matches!(e, AppLifecycle::WillSuspend | AppLifecycle::Suspended) {
            want = true;
            suspend = true;
        }
    }
    if *timer > 60.0 {
        want = true;
    }
    if want {
        *timer = 0.0;
        let c = character.bypass_change_detection();
        sync_character(c, &player);
        c.last_saved = save::now_secs();
        // (when the app is going away, write at once; otherwise off the frame)
        let res = if suspend { save::save_character(c) } else { save::save_character_async(c) };
        match res {
            Ok(()) => indicator.t = 1.6,
            Err(e) => warn!("save failed: {e}"),
        }
        // (in a game for two the second player's hero is written with the first, where they stand)
        if let Some(p) = partner.as_mut() {
            let p = &mut p.bypass_change_detection().0;
            if let Ok((tf, u, mv)) = second.single() {
                sync_from(p, tf, u, mv);
            }
            p.last_saved = c.last_saved;
            let res = if suspend { save::save_character(p) } else { save::save_character_async(p) };
            if let Err(e) = res {
                warn!("save failed (second player): {e}");
            }
        }
    }
}

fn victory_check(character: Res<Character>, mut next: ResMut<NextState<PlayState>>, state: Res<State<PlayState>>, mut ms: ResMut<crate::audio::MusicState>) {
    // (Malvoren's fall, and at the very end Glutschwinge's: each seen once by each hero. What was seen is kept on
    // the hero; kept here instead, a second hero played in the same sitting never got their ending.)
    if *state.get() != PlayState::World {
        return;
    }
    let first = character.quest_done(Q::Malvoren) && !character.victory;
    let last = character.quest_done(Q::Glutschwinge) && !character.ending;
    if first || last {
        ms.forced = Some("finale");
        next.set(PlayState::Victory);
    }
}

pub struct ProgressionPlugin;

impl Plugin for ProgressionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GainXp>()
            .add_message::<SaveNow>()
            .init_resource::<PendingTravel>()
            .add_systems(
                Update,
                (gain_xp, player_death, discovery, do_travel, autosave, victory_check).run_if(in_state(AppState::Playing)),
            );
    }
}
