//! Automated play-testing: `EMBERDAWN_AUTOTEST=<scenario>` creates a character, drives virtual
//! controller input and writes screenshots to `EMBERDAWN_SHOTS` (desktop only, for CI/headless).

use crate::combat::{Player, Unit};
use crate::data::{CharModel, Class};
use crate::input::{Btn, Controls};
use crate::states::{AppState, PlayState};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

#[derive(Resource)]
pub struct AutoTest {
    /// (crawl: where the hero stood when last checked, how long ago, and how long to take the plain next cell)
    pub stuck_at: Vec2,
    pub stuck_t: f32,
    pub unstick: f32,
    /// (crawl: foes left when last one fell, and seconds since: a minute without one is a failure)
    pub left_seen: usize,
    pub stall: f32,
    /// what the crawl reached, for its verdict: halls cleared, the deepest depth, deaths, stalls
    pub verdict: (u32, u32, u32, u32),
    /// the lowest share of life the hero fell to in a crawl (how much pressure the halls put on)
    pub min_hp: f32,
    /// the rift scenario (Emberdawn 2.0): a rift seen open, gold and marks before it, the highest wave seen
    pub rift: Option<(u64, u32, u32)>,
    pub scenario: String,
    pub class: Class,
    pub t: f32,
    pub step: usize,
    pub shots: String,
    pub hold: Vec<(Btn, f32)>,
    pub move_axis: Vec2,
    /// keep moving this way (world xz, its length the stick's push), whichever way the camera looks
    pub run_dir: Option<Vec2>,
    pub look_axis: Vec2,
    pub log: Vec<String>,
    pub step_t: f32,
    pub fight_t: f32,
    pub fight_i: usize,
    /// simulated fingers: (id, position, frames until lifted)
    pub touch_up: Vec<(u64, Vec2, u32)>,
    /// a simulated drag: (id, from, to, seconds, elapsed)
    pub drag: Option<(u64, Vec2, Vec2, f32, f32)>,
    pub drag_step: Option<usize>,
    /// a place of the action bar to press, once
    pub slot: Option<usize>,
    /// a row of figures to set up before the camera (testing the look)
    pub lineup: Option<u8>,
    /// a target to set up so far before the camera (testing spells in flight)
    pub dummy: Option<f32>,
    /// the camera held high over a place: (where it looks, how high, how far back along -z)
    pub aerial: Option<(Vec2, f32, f32)>,
}

fn setup(mut commands: Commands, mut settings: ResMut<crate::settings::Settings>) {
    match std::env::var("EMBERDAWN_TEST_ERROR").as_deref() {
        Ok("path") => error!("Dynamic uniform batch sets shouldn't be used here (Test)"),
        Ok(_) => error!("Testfehler: so sähe eine Meldung des Grafiktreibers aus (Pipeline 'fx' konnte nicht erstellt werden)"),
        _ => {}
    }
    let Ok(s) = std::env::var("EMBERDAWN_AUTOTEST") else { return };
    let class = match std::env::var("EMBERDAWN_CLASS").unwrap_or_default().as_str() {
        "mage" => Class::Mage,
        "ranger" => Class::Ranger,
        "shaman" => Class::Shaman,
        "druid" => Class::Druid,
        "necromancer" => Class::Necromancer,
        _ => Class::Warrior,
    };
    let shots = std::env::var("EMBERDAWN_SHOTS").unwrap_or_else(|_| "/tmp/emberdawn-shots".into());
    let _ = std::fs::create_dir_all(&shots);
    info!("AUTOTEST scenario={s} class={class:?} shots={shots}");
    // (the blows and bolts between spells would be taken for what a tested spell did, and cloud its pictures)
    settings.auto_attack = !matches!(s.as_str(), "selfcheck" | "forms" | "fxsheet" | "specs" | "spells");
    commands.insert_resource(AutoTest { stuck_at: Vec2::ZERO, stuck_t: 0.0, unstick: 0.0, left_seen: 0, stall: 0.0, verdict: (0, 0, 0, 0), min_hp: 1.0, rift: None, scenario: s, class, t: 0.0, step: 0, shots, hold: vec![], move_axis: Vec2::ZERO, run_dir: None, look_axis: Vec2::ZERO, log: vec![], step_t: 0.0, fight_t: 0.0, fight_i: 0, touch_up: vec![], drag: None, drag_step: None, slot: None, lineup: None, dummy: None, aerial: None });
}

/// Inject virtual input after real input was gathered.
fn inject(mut at: Option<ResMut<AutoTest>>, mut c: ResMut<Controls>, time: Res<Time<Real>>) {
    let Some(at) = at.as_mut() else { return };
    let dt = time.delta_secs();
    c.move_axis = at.move_axis;
    c.look_axis = at.look_axis;
    if let Some(i) = at.slot.take() {
        c.key_slot = Some(i);
    }
    for (b, t) in at.hold.clone() {
        c.force(b);
        // (a fresh press of the d-pad also steps through menus, as the real one does)
        if t >= 0.1199 {
            use crate::input::Nav;
            let nav = match b {
                Btn::Up => Some(Nav::Up),
                Btn::Down => Some(Nav::Down),
                Btn::Left => Some(Nav::Left),
                Btn::Right => Some(Nav::Right),
                _ => None,
            };
            if nav.is_some() {
                c.nav = nav;
            }
        }
    }
    at.hold.retain_mut(|(_, t)| {
        *t -= dt;
        *t > 0.0
    });
}

/// The way through a hall's rooms from one place to another (world xz), over its cells: how long it is, and the
/// farthest point along it that can be walked to straight from here (for the bot, which has no other way-finding).
/// The centre of the next cell on the way (for a hero who got stuck going straight).
pub fn crawl_step(d: &crate::data::dungeons::DungeonDef, from: Vec2, to: Vec2) -> Option<Vec2> {
    let o = Vec2::new(d.origin.x, d.origin.z);
    let cell = |p: Vec2| (((p.x - o.x) / 4.0).floor() as i32, ((p.y - o.y) / 4.0).floor() as i32);
    let (s, g) = (cell(from), cell(to));
    let mut prev: std::collections::HashMap<(i32, i32), (i32, i32)> = std::collections::HashMap::from([(g, g)]);
    let mut q = std::collections::VecDeque::from([g]);
    while let Some(c) = q.pop_front() {
        if c == s {
            let n = prev[&s];
            return Some(o + Vec2::new(n.0 as f32 * 4.0 + 2.0, n.1 as f32 * 4.0 + 2.0));
        }
        for n in [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)] {
            if d.floor(n.0, n.1) && !prev.contains_key(&n) && prev.len() < 20000 {
                prev.insert(n, c);
                q.push_back(n);
            }
        }
    }
    None
}

pub fn crawl_path(d: &crate::data::dungeons::DungeonDef, from: Vec2, to: Vec2) -> Option<(f32, Vec2)> {
    let o = Vec2::new(d.origin.x, d.origin.z);
    let cell = |p: Vec2| (((p.x - o.x) / 4.0).floor() as i32, ((p.y - o.y) / 4.0).floor() as i32);
    let centre = |c: (i32, i32)| o + Vec2::new(c.0 as f32 * 4.0 + 2.0, c.1 as f32 * 4.0 + 2.0);
    let (s, g) = (cell(from), cell(to));
    if !d.floor(g.0, g.1) {
        return None;
    }
    let mut prev: std::collections::HashMap<(i32, i32), (i32, i32)> = std::collections::HashMap::new();
    let mut q = std::collections::VecDeque::from([s]);
    prev.insert(s, s);
    while let Some(c) = q.pop_front() {
        if c == g {
            break;
        }
        for n in [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)] {
            if d.floor(n.0, n.1) && !prev.contains_key(&n) && prev.len() < 20000 {
                prev.insert(n, c);
                q.push_back(n);
            }
        }
    }
    prev.get(&g)?;
    let mut path = vec![g];
    let mut c = g;
    while c != s {
        c = prev[&c];
        path.push(c);
    }
    path.reverse();
    let len = path.len() as f32 * 4.0;
    // (the farthest cell along the way that a hero can walk straight to, with room to the walls on both sides; the
    // goal itself when it is)
    let hall = d;
    let clear = |a: Vec2, b: Vec2| {
        let d = b - a;
        let l = d.length();
        if l < 0.01 {
            return true;
        }
        let side = Vec2::new(-d.y, d.x) / l * 0.55;
        let n = (l / 0.8).ceil() as i32;
        (1..=n).all(|i| {
            let p = a.lerp(b, i as f32 / n as f32);
            hall.walkable(p) && hall.walkable(p + side) && hall.walkable(p - side)
        })
    };
    let mut next = to;
    if !clear(from, to) {
        next = centre(path[path.len().min(2) - 1]);
        for c in path.iter().skip(1) {
            let p = centre(*c);
            if clear(from, p) {
                next = p;
            } else {
                break;
            }
        }
    }
    Some((len, next))
}

/// "coopnew": the title switched to two players, then both heroes made one after the other (Title and CharCreate share one clock here).
fn coop_new_plan(at: &mut AutoTest, commands: &mut Commands) {
    let plan: [(f32, Option<Btn>, Option<&str>); 12] = [
        (7.5, Some(Btn::RB), None),
        (9.0, None, Some("c1_title_coop")),
        (9.5, Some(Btn::A), None),
        (12.5, None, Some("c2_p1_class")),
        (13.0, Some(Btn::A), None),
        (15.5, None, Some("c3_p1_look")),
        (16.0, Some(Btn::A), None),
        (18.5, None, Some("c4_p2_class")),
        (19.0, Some(Btn::A), None),
        (21.5, None, Some("c5_p2_look")),
        (22.0, Some(Btn::A), None),
        (23.0, None, None),
    ];
    let i = at.step - 1;
    if i < plan.len() && at.t > plan[i].0 {
        if let Some(b) = plan[i].1 {
            press(at, b);
        }
        if let Some(n) = plan[i].2 {
            shot(commands, at, n);
        }
        at.step += 1;
    }
}

pub fn shot(commands: &mut Commands, at: &AutoTest, name: &str) {
    let path = format!("{}/{}.png", at.shots, name);
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
}

fn press(at: &mut AutoTest, b: Btn) {
    at.hold.push((b, 0.12));
}

/// More of what the test bot works with (Bevy takes only so many parameters per system).
#[derive(bevy::ecs::system::SystemParam)]
struct DevExtra<'w, 's> {
    look: MessageWriter<'w, crate::player::RefreshPlayerLook>,
    died: MessageWriter<'w, crate::combat::Died>,
    player_e: Query<'w, 's, Entity, With<Player>>,
    next_play: ResMut<'w, NextState<crate::states::PlayState>>,
    run: Option<Res<'w, crate::dungeon::Run>>,
    rifts: Query<'w, 's, &'static Transform, (With<crate::dungeon::Descent>, Without<Player>)>,
    ui_roots: Query<'w, 's, &'static mut Visibility, (With<Node>, Without<ChildOf>, Without<crate::crashlog::LiveBox>)>,
    /// (the abilities' self-check: what the hero and the foes bear, what fights for the hero, whom the foes are held to)
    probe: ResMut<'w, SkillProbe>,
    hero: Query<'w, 's, (&'static crate::combat::Auras, &'static mut crate::combat::abilities::Caster), With<Player>>,
    foes: Query<'w, 's, (Entity, &'static Transform, &'static Unit), (With<crate::combat::ai::Enemy>, Without<Player>)>,
    foe_auras: Query<'w, 's, &'static crate::combat::Auras, (With<crate::combat::ai::Enemy>, Without<Player>)>,
    helpers: Query<'w, 's, (Option<&'static crate::combat::Pet>, Option<&'static crate::combat::classes::Totem>)>,
    threats: Query<'w, 's, &'static crate::combat::Threat>,
    ember_rifts: Option<ResMut<'w, crate::events::Rifts>>,
    second: Query<'w, 's, (&'static Transform, &'static Unit), (With<crate::combat::PlayerTwo>, Without<Player>)>,
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    at: Option<ResMut<AutoTest>>,
    time: Res<Time<Real>>,
    vtime: Res<Time<Virtual>>,
    state: Res<State<AppState>>,
    mut create: ResMut<crate::ui::title::CreateState>,
    mut next_app: ResMut<NextState<AppState>>,
    play: Option<Res<State<PlayState>>>,
    mut player: Query<(&mut Transform, &mut Unit), With<Player>>,
    mut character: Option<ResMut<crate::save::Character>>,
    terrain: Option<Res<crate::world::terrain::Terrain>>,
    enemies: Query<(&Transform, &Unit), (With<crate::combat::ai::Enemy>, Without<Player>)>,
    mut exit: MessageWriter<AppExit>,
    mut cams: Query<&mut crate::player::GameCamera>,
    ui: UiFinder,
    mut extra: DevExtra,
) {
    let Some(mut at) = at else { return };
    // (spells are watched by the game's own clock, which a slow software renderer holds back)
    let dt = if at.scenario == "spells" && *state.get() == AppState::Playing { vtime.delta_secs() } else { time.delta_secs() };
    match state.get() {
        AppState::Title => {
            at.t += dt;
            // (the painted view behind the title takes a moment to appear on a software renderer)
            if at.t > 6.0 && at.step == 0 {
                shot(&mut commands, &at, "00_title");
                at.step = 1;
            }
            // ("continue": play on with the character already in the first slot, as a player coming back does)
            if at.t > 7.5 && at.step == 1 && at.scenario == "continue" {
                press(&mut at, Btn::A);
                at.step = 4;
                at.t = 0.0;
            }
            // (the dialog that asks before a hero is deleted: opened with Y, ← → choose, B cancels)
            if at.scenario == "deldialog" && at.step >= 1 {
                let plan: [(f32, Option<Btn>, Option<&str>); 6] =
                    [(7.5, Some(Btn::Y), None), (9.0, None, Some("d1_dialog")), (10.5, Some(Btn::Right), None), (11.5, None, Some("d2_choice")), (13.0, Some(Btn::B), None), (14.5, None, Some("d3_after"))];
                let i = at.step as usize - 1;
                if i < plan.len() && at.t > plan[i].0 {
                    if let Some(b) = plan[i].1 {
                        press(&mut at, b);
                    }
                    if let Some(n) = plan[i].2 {
                        shot(&mut commands, &at, n);
                    }
                    at.step += 1;
                } else if i >= plan.len() && at.t > 18.0 {
                    exit.write(AppExit::Success);
                }
                return;
            }
            if at.scenario == "coopnew" && at.step >= 1 {
                coop_new_plan(&mut at, &mut commands);
                return;
            }
            // ("coop2": a game for two begun at once, the class asked for and beside it a mage, or a warrior beside a
            // mage)
            if matches!(at.scenario.as_str(), "coop2" | "coop2ai" | "coopcrawl") && at.t > 7.5 && at.step == 1 {
                let other = if at.class == Class::Mage { Class::Warrior } else { Class::Mage };
                commands.insert_resource(crate::save::Character::new(crate::save::COOP_A + 2, "Testheld".into(), at.class));
                commands.insert_resource(crate::save::Partner(crate::save::Character::new(crate::save::COOP_B + 2, "Mitstreiterin".into(), other)));
                next_app.set(AppState::Loading);
                at.step = 4;
                at.t = 0.0;
                return;
            }
            if at.t > 7.5 && at.step == 1 {
                crate::save::delete_character(2);
                create.slot = 2;
                create.class_idx = Class::ALL.iter().position(|c| *c == at.class).unwrap();
                create.name = "Testheld".into();
                create.dirty = true;
                next_app.set(AppState::CharCreate);
                at.step = 2;
                at.t = 0.0;
            }
        }
        AppState::CharCreate => {
            at.t += dt;
            if at.scenario == "coopnew" {
                coop_new_plan(&mut at, &mut commands);
                return;
            }
            if at.t > 2.5 && at.step == 2 {
                shot(&mut commands, &at, "01_create");
                at.step = 3;
            }
            // (the path chosen: on to the looks, and from them off on the adventure)
            if at.t > 3.5 && at.step == 3 {
                press(&mut at, Btn::A);
                at.step = 30;
                at.t = 0.0;
            }
            if at.scenario == "builder" && at.step >= 30 && at.step < 40 {
                let plan: [(f32, Option<Btn>, Option<&str>); 8] = [
                    (4.0, None, Some("02_look")),
                    (4.5, Some(Btn::Down), None),
                    (5.0, Some(Btn::Right), None),
                    (5.5, Some(Btn::Down), None),
                    (6.0, Some(Btn::Right), None),
                    (9.0, None, Some("03_look_changed")),
                    (9.5, Some(Btn::X), None),
                    (13.0, None, Some("04_look_random")),
                ];
                let i = at.step - 30;
                if i < plan.len() && at.t > plan[i].0 {
                    if let Some(b) = plan[i].1 {
                        press(&mut at, b);
                    }
                    if let Some(n) = plan[i].2 {
                        shot(&mut commands, &at, n);
                    }
                    at.step += 1;
                    if at.step - 30 == plan.len() {
                        at.step = 40;
                        at.t = 0.0;
                    }
                }
                return;
            }
            if at.t > 2.5 && (at.step == 30 || at.step == 40) {
                press(&mut at, Btn::A);
                at.step = 4;
                at.t = 0.0;
            }
        }
        AppState::Loading => {
            at.t = 0.0;
            at.step = 0;
            at.step_t = 0.0;
        }
        AppState::Playing => {
            at.t += dt;
            at.step_t += dt;
            let sc = at.scenario.clone();
            if sc == "tour" || sc == "ui" {
                if let Ok((_, mut u)) = player.single_mut() {
                    u.hp = u.max_hp;
                    u.dead = false;
                }
            }
            let script = scenario(&sc);
            let Some(step) = script.get(at.step).cloned() else { return };
            let ppos = player.single().map(|(t, _)| t.translation).unwrap_or(Vec3::ZERO);
            let cam_yaw = cams.single().map(|c| c.yaw).unwrap_or(0.0);
            let walk_to = |at: &mut AutoTest, target: Vec2, stop: f32| -> bool {
                let d = target - Vec2::new(ppos.x, ppos.z);
                if d.length() < stop {
                    at.move_axis = Vec2::ZERO;
                    return true;
                }
                let dir = Vec3::new(d.x, 0.0, d.y).normalize();
                let fwd = Vec3::new(-cam_yaw.sin(), 0.0, -cam_yaw.cos());
                let right = Vec3::new(cam_yaw.cos(), 0.0, -cam_yaw.sin());
                at.move_axis = Vec2::new(dir.dot(right), dir.dot(fwd)).clamp_length_max(1.0);
                false
            };
            if let Some(d) = at.run_dir {
                let dir = Vec3::new(d.x, 0.0, d.y);
                let fwd = Vec3::new(-cam_yaw.sin(), 0.0, -cam_yaw.cos());
                let right = Vec3::new(cam_yaw.cos(), 0.0, -cam_yaw.sin());
                at.move_axis = Vec2::new(dir.dot(right), dir.dot(fwd)).clamp_length_max(1.0);
            }
            let mut done = false;
            match step {
                Step::Gate(id) => {
                    let d = crate::data::dungeons::def(id);
                    let npc = crate::data::npcs::NPCS.iter().find(|n| n.dungeon == Some(id)).map(|n| n.id).unwrap_or(crate::data::npcs::Npc::Maike);
                    if let (Ok((mut tf, _)), Some(ter)) = (player.single_mut(), terrain.as_ref()) {
                        let p = Vec2::new(d.entrance.x + 2.0, d.entrance.y - 4.0);
                        tf.translation = Vec3::new(p.x, crate::world::terrain::ground_height(ter, p.x, p.y), p.y);
                    }
                    // (EMBERDAWN_CRAWL_DIFF: which of the ways in, 0 Normal, 1 Hart, 2 on the torments)
                    let sel = std::env::var("EMBERDAWN_CRAWL_DIFF").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                    commands.insert_resource(crate::npc::DialogueState { npc, view: crate::npc::DView::Dungeon(id, sel), cursor: 2 });
                    extra.next_play.set(crate::states::PlayState::Dialogue);
                    done = true;
                }
                Step::Clear(secs) => {
                    // (to the nearest living foe of the hall, and fight)
                    // (only those in sight: the bot cannot find its way through the halls as a player does)
                    let alive = enemies.iter().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation).filter(|p| p.x > 2200.0 && crate::world::in_sight(ppos, *p)).min_by(|a, b| a.distance(ppos).partial_cmp(&b.distance(ppos)).unwrap());
                    let cleared = extra.run.as_ref().is_some_and(|r| r.done);
                    if let Some(e) = alive.filter(|_| !cleared) {
                        let reach = if at.class == Class::Warrior { 2.6 } else { 16.0 };
                        if e.distance(ppos) > reach {
                            walk_to(&mut at, Vec2::new(e.x, e.z), 2.0);
                        } else {
                            at.move_axis = Vec2::ZERO;
                            at.fight_t -= dt;
                            if at.fight_t <= 0.0 {
                                at.fight_t = 0.45;
                                let order = [Btn::RT, Btn::X, Btn::RT, Btn::Y, Btn::RT, Btn::B];
                                let b = order[at.fight_i % order.len()];
                                at.fight_i += 1;
                                press(&mut at, b);
                            }
                        }
                        if let Ok((_, mut u)) = player.single_mut() {
                            // (the bot is no player: kept alive, to see the fight through)
                            if u.hp_frac() < 0.3 {
                                u.hp = u.max_hp * 0.6;
                            }
                        }
                    }
                    if at.step_t > secs || cleared || alive.is_none() {
                        at.move_axis = Vec2::ZERO;
                        if let Some(r) = extra.run.as_ref() {
                            info!("AUTOTEST dungeon: {:?} {} killed {:?} t {:.0}s deaths {}", r.id, r.diff.name(), r.killed, r.t, r.deaths);
                        }
                        done = true;
                    }
                }
                Step::Crawl(secs) => {
                    // (points of levels gained on the way are spent, as a player would between two halls)
                    if let Some(c) = character.as_mut() {
                        if c.skill_points_left() > 0 {
                            crate::data::skilltree::auto_spend(c);
                        }
                    }
                    if let Ok((_, u)) = player.single() {
                        if !u.dead {
                            at.min_hp = at.min_hp.min(u.hp_frac());
                        }
                    }
                    let cleared = extra.run.as_ref().is_some_and(|r| r.done);
                    let hall = crate::data::dungeons::at(Vec2::new(ppos.x, ppos.z));
                    let alive: Vec<Vec3> = enemies.iter().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation).filter(|p| hall.is_some_and(|d| d.contains(Vec2::new(p.x, p.z)))).collect();
                    // (the nearest by the way there, not as the crow flies)
                    let target = hall.and_then(|d| {
                        alive
                            .iter()
                            .filter_map(|e| crawl_path(d, Vec2::new(ppos.x, ppos.z), Vec2::new(e.x, e.z)).map(|(len, next)| (len, *e, next)))
                            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
                    });
                    let dead = player.single().map(|(_, u)| u.dead).unwrap_or(false);
                    if let Some((_, e, next)) = target.filter(|_| !cleared && !dead) {
                        let reach = if matches!(at.class, Class::Warrior) { 2.6 } else { 14.0 };
                        let sees = crate::world::in_sight(ppos, e);
                        if e.distance(ppos) > reach || !sees {
                            // (stuck for two seconds: take the plain next cell of the way for a while)
                            let here = Vec2::new(ppos.x, ppos.z);
                            at.stuck_t += dt;
                            at.unstick -= dt;
                            if here.distance(at.stuck_at) > 0.6 {
                                at.stuck_at = here;
                                at.stuck_t = 0.0;
                            } else if at.stuck_t > 2.0 {
                                at.unstick = 1.5;
                                at.stuck_t = 0.0;
                                info!("AUTOTEST crawl stuck at {:.1},{:.1}", here.x, here.y);
                            }
                            let step = if at.unstick > 0.0 { hall.and_then(|d| crawl_step(d, here, Vec2::new(e.x, e.z))).unwrap_or(next) } else { next };
                            walk_to(&mut at, step, 0.5);
                        } else {
                            at.move_axis = Vec2::ZERO;
                        }
                        if e.distance(ppos) < reach + 6.0 && sees {
                            at.fight_t -= dt;
                            if at.fight_t <= 0.0 {
                                at.fight_t = 0.35;
                                let order = [Btn::RT, Btn::X, Btn::RT, Btn::Y, Btn::RT, Btn::B];
                                at.fight_i = (at.fight_i + 1) % order.len();
                                let b = order[at.fight_i];
                                press(&mut at, b);
                            }
                        }
                        if let Ok((_, u)) = player.single() {
                            if u.hp_frac() < 0.4 {
                                press(&mut at, Btn::Up);
                            }
                        }
                    } else if dead {
                        at.move_axis = Vec2::ZERO;
                        // (up again at the start of the hall: tapped, not held, or the screen never sees a new press)
                        at.fight_t -= dt;
                        if at.fight_t <= 0.0 && !at.hold.iter().any(|(b, _)| *b == Btn::A) {
                            at.fight_t = 0.5;
                            press(&mut at, Btn::A);
                        }
                    }
                    if alive.len() != at.left_seen {
                        at.left_seen = alive.len();
                        at.stall = 0.0;
                    } else {
                        at.stall += dt;
                    }
                    let stalled = at.stall > 60.0 && !cleared;
                    if stalled {
                        at.verdict.3 += 1;
                        error!("AUTOTEST crawl STALL: no foe fell for 60 s at {:.1},{:.1}", ppos.x, ppos.z);
                    }
                    if at.step_t > secs || cleared || stalled || (alive.is_empty() && hall.is_some()) {
                        at.stall = 0.0;
                        at.move_axis = Vec2::ZERO;
                        if let Some(r) = extra.run.as_ref() {
                            let lvl = character.as_ref().map(|c| c.level).unwrap_or(0);
                            info!("AUTOTEST crawl: {:?} {} seed {} masters {:?} left {} t {:.0}s deaths {} level {}", r.id, r.diff.name(), hall.map(|d| d.seed).unwrap_or(0), r.killed, alive.len(), r.t, r.deaths, lvl);
                            if r.done {
                                // (each depth counted once, however many steps saw it done)
                                at.verdict.0 |= 1 << r.depth.min(31);
                            }
                            at.verdict.1 = at.verdict.1.max(r.depth);
                            at.verdict.2 = at.verdict.2.max(r.deaths);
                        }
                        done = true;
                    }
                }
                Step::Rift(secs) => {
                    let (ppos, dead, hp) = player.single().map(|(t, u)| (t.translation, u.dead, u.hp_frac())).unwrap_or((Vec3::ZERO, false, 1.0));
                    if !dead {
                        at.min_hp = at.min_hp.min(hp);
                    }
                    let (gold, marks) = character.as_ref().map(|c| (c.gold, c.marks)).unwrap_or((0, 0));
                    let open = extra.ember_rifts.as_ref().and_then(|r| r.open.as_ref().map(|o| (o.pos, o.wave)));
                    if at.rift.is_none() {
                        if let Some(r) = extra.ember_rifts.as_mut() {
                            if open.is_none() && r.timer < crate::events::RIFT_EVERY - 1.0 {
                                r.timer = crate::events::RIFT_EVERY;
                            }
                        }
                        if open.is_some() {
                            at.rift = Some((gold, marks, 0));
                            info!("AUTOTEST rift opened at {:.0} m", open.map(|o| o.0.distance(ppos)).unwrap_or(0.0));
                        }
                    }
                    if let (Some((pos, wave)), Some(r)) = (open, at.rift.as_mut()) {
                        r.2 = r.2.max(wave);
                        let near: Vec<Vec3> = extra.foes.iter().filter(|(_, t, u)| !u.dead && t.translation.distance(pos) < 30.0).map(|(_, t, _)| t.translation).collect();
                        let foe = near.iter().min_by(|a, b| a.distance(ppos).total_cmp(&b.distance(ppos))).copied();
                        if dead {
                            at.move_axis = Vec2::ZERO;
                            at.fight_t -= dt;
                            if at.fight_t <= 0.0 && !at.hold.iter().any(|(b, _)| *b == Btn::A) {
                                at.fight_t = 0.5;
                                press(&mut at, Btn::A);
                            }
                        } else if let Some(e) = foe.filter(|_| wave > 0) {
                            let reach = if matches!(at.class, Class::Warrior) { 2.6 } else { 14.0 };
                            if e.distance(ppos) > reach {
                                walk_to(&mut at, Vec2::new(e.x, e.z), 0.5);
                            } else {
                                at.move_axis = Vec2::ZERO;
                            }
                            if e.distance(ppos) < reach + 6.0 {
                                at.fight_t -= dt;
                                if at.fight_t <= 0.0 {
                                    at.fight_t = 0.35;
                                    let order = [Btn::RT, Btn::X, Btn::RT, Btn::Y, Btn::RT, Btn::B];
                                    at.fight_i = (at.fight_i + 1) % order.len();
                                    let b = order[at.fight_i];
                                    press(&mut at, b);
                                }
                            }
                            if hp < 0.4 {
                                press(&mut at, Btn::Up);
                            }
                        } else {
                            // (into the rift, or back to it between the waves)
                            walk_to(&mut at, Vec2::new(pos.x, pos.z), 1.0);
                        }
                    }
                    let closed = at.rift.is_some() && open.is_none();
                    // (told once: a later step after the rift closed has nothing more to say)
                    if closed && at.verdict.0 == 1 {
                        done = true;
                    } else if closed || (at.step_t > secs && secs >= 100.0) {
                        at.verdict.0 = 1;
                        at.move_axis = Vec2::ZERO;
                        let (g0, m0, waves) = at.rift.unwrap_or((gold, marks, 0));
                        let paid = closed && gold > g0 && marks > m0;
                        let deaths = character.as_ref().map(|c| c.deaths).unwrap_or(0);
                        info!("AUTOTEST rift: opened {} closed {} waves {} gold +{} marks +{} lowest life {:.0} %", at.rift.is_some(), paid, waves, gold.saturating_sub(g0), marks.saturating_sub(m0), at.min_hp * 100.0);
                        let errors = crate::crashlog::LIVE.lock().map(|l| l.len()).unwrap_or(0);
                        let pass = paid && waves > crate::events::WAVES && errors == 0;
                        info!("AUTOTEST verdict: {} (rift closed {paid}, waves {waves}, errors {errors}, deaths {deaths})", if pass { "PASS" } else { "FAIL" });
                        done = true;
                    } else if at.step_t > secs {
                        at.move_axis = Vec2::ZERO;
                        info!("AUTOTEST rift: still open, wave {}", open.map(|o| o.1).unwrap_or(0));
                        done = true;
                    }
                }
                Step::Descend(secs) => {
                    let deeper = extra.run.as_ref().is_some_and(|r| r.depth >= 2);
                    if let Some(r) = extra.rifts.iter().next() {
                        walk_to(&mut at, Vec2::new(r.translation.x, r.translation.z), 0.2);
                    }
                    if deeper || at.step_t > secs {
                        at.move_axis = Vec2::ZERO;
                        info!("AUTOTEST descend: depth {} rifts {}", extra.run.as_ref().map(|r| r.depth).unwrap_or(0), extra.rifts.iter().count());
                        done = true;
                    }
                }
                Step::Mats(skill) => {
                    if let Some(c) = character.as_mut() {
                        for m in crate::data::crafting::Mat::ALL {
                            c.add_mat(m, 30);
                        }
                        c.craft = skill;
                    }
                    done = true;
                }
                Step::Mount => {
                    if let Some(c) = character.as_mut() {
                        c.has_mount = true;
                    }
                    press(&mut at, Btn::L3);
                    done = true;
                }
                Step::Steed(id) => {
                    if let Some(c) = character.as_mut() {
                        c.has_mount = true;
                        if !id.is_empty() && !c.mounts.iter().any(|m| m == id) {
                            c.mounts.push(id.into());
                        }
                        c.mount = id.into();
                    }
                    done = true;
                }
                Step::RunDir(x, z) => {
                    at.run_dir = if x == 0.0 && z == 0.0 { None } else { Some(Vec2::new(x, z)) };
                    if at.run_dir.is_none() {
                        at.move_axis = Vec2::ZERO;
                    }
                    done = true;
                }
                Step::Shot(name) => {
                    shot(&mut commands, &at, name);
                    done = true;
                }
                Step::Coop(on) => {
                    commands.queue(move |w: &mut World| {
                        let mut c = w.resource_mut::<crate::coop::Coop>();
                        c.active = on;
                        c.scripted = on;
                    });
                    done = true;
                }
                Step::P2Move(x, z) => {
                    commands.queue(move |w: &mut World| {
                        w.resource_mut::<crate::coop::CoopInput>().mv = Vec2::new(x, z);
                    });
                    done = true;
                }
                Step::P2Btn(b) => {
                    commands.queue(move |w: &mut World| {
                        if b < 4 {
                            w.resource_mut::<crate::coop::CoopInput>().queued[b] = true;
                        } else {
                            w.resource_mut::<crate::coop::Coop>().cycle_companion();
                        }
                    });
                    done = true;
                }
                Step::ToBoss(i) => {
                    // (before the master of the hall under way, a few steps toward the way in)
                    if let (Some(r), Ok((mut tf, _))) = (extra.run.as_ref(), player.single_mut()) {
                        let d = crate::data::dungeons::def(r.id);
                        let b = d.bosses[i].1;
                        let w = d.world(b + Vec2::new(0.0, 14.0));
                        tf.translation = w;
                    }
                    done = true;
                }
                Step::Tp(x, z) => {
                    if let (Ok((mut tf, _)), Some(ter)) = (player.single_mut(), terrain.as_ref()) {
                        let y = crate::world::terrain::ground_height(ter, x, z);
                        tf.translation = Vec3::new(x, y, z);
                    }
                    done = true;
                }
                Step::Goto(x, z) => {
                    done = walk_to(&mut at, Vec2::new(x, z), 0.9) || at.step_t > 45.0;
                }
                Step::GotoNpc(n) => {
                    done = walk_to(&mut at, crate::data::npcs::pos(n), 2.6) || at.step_t > 60.0;
                }
                Step::TapUi(target) => {
                    if let Some(p) = ui.find(target) {
                        ui_touch(&mut at, p);
                        done = true;
                    } else {
                        // (a page built anew takes a while on a slow software renderer)
                        done = at.step_t > 8.0;
                        if done {
                            warn!("AUTOTEST: no UI element for {target:?}");
                        }
                    }
                }
                Step::TapAt(fx, fy) => {
                    if let Some(sz) = ui.window_size() {
                        ui_touch(&mut at, Vec2::new(fx, fy) * sz);
                    }
                    done = true;
                }
                Step::Drag(id, x0, y0, x1, y1, secs) => {
                    if at.drag.is_none() && at.drag_step != Some(at.step) {
                        at.drag_step = Some(at.step);
                        if let Some(sz) = ui.window_size() {
                            at.drag = Some((id, Vec2::new(x0, y0) * sz, Vec2::new(x1, y1) * sz, secs, -1.0));
                        }
                    }
                    done = at.step_t > secs + 0.2;
                }
                Step::Press(b) => {
                    press(&mut at, b);
                    done = true;
                }
                Step::Wait(s) => done = at.step_t >= s,
                Step::Cast(ab) => {
                    // (lay the spell on the first place of the bar, fill the caster up, and cast it)
                    if let Some(c) = character.as_mut() {
                        c.set_slot(0, Some(ab));
                        // (a talent's ability: learn the talent for the test)
                        if let Some(t) = crate::data::talents::granted_by(ab) {
                            c.level = c.level.max(crate::data::abilities::def(ab).level);
                            c.talents.insert(t.id.to_string(), 1);
                        }
                    }
                    if let Ok((_, mut u)) = player.single_mut() {
                        u.res = u.max_res;
                        u.hp = u.max_hp;
                    }
                    // (and turn the camera to look past the caster at whatever is nearest, to see the spell land)
                    let near = enemies.iter().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation).min_by(|a, b| a.distance(ppos).partial_cmp(&b.distance(ppos)).unwrap());
                    if let (Some(e), Ok(mut cam)) = (near, cams.single_mut()) {
                        let d = e - ppos;
                        if d.length() > 0.5 {
                            cam.yaw = (-d.x).atan2(-d.z);
                        }
                    }
                    at.slot = Some(0);
                    done = true;
                }
                Step::Look(deg) => {
                    if let Ok(mut cam) = cams.single_mut() {
                        cam.yaw = deg.to_radians();
                    }
                    done = true;
                }
                Step::Lineup(g) => {
                    at.lineup = Some(g);
                    done = true;
                }
                Step::Dummy(d) => {
                    at.dummy = Some(d);
                    done = true;
                }
                Step::Aerial(x, z, h, back) => {
                    at.aerial = if h > 0.0 { Some((Vec2::new(x, z), h, back)) } else { None };
                    done = true;
                }
                Step::Verify(ab) => {
                    if let Ok((_, u)) = player.single() {
                        let lost = 1.0 - u.hp / u.max_hp.max(1.0);
                        // (the blood nova costs its 8 % on purpose)
                        let allowed = if ab == crate::data::abilities::Ab::BloodNova { 0.09 } else { 0.01 };
                        let verdict = if lost > allowed || u.dead { "FAIL" } else { "ok" };
                        info!("SELFCHECK {verdict} {ab:?}: life lost {:.0} %, resource {:.0}/{:.0}", lost * 100.0, u.res, u.max_res);
                    }
                    done = true;
                }
                Step::Level(l) => {
                    if let Some(c) = character.as_mut() {
                        c.level = l;
                        spend_talents(c);
                    }
                    // (in a game for two, the second hero as well)
                    commands.queue(move |w: &mut World| {
                        if let Some(mut p) = w.get_resource_mut::<crate::save::Partner>() {
                            p.0.level = l;
                            spend_talents(&mut p.0);
                        }
                    });
                    done = true;
                }
                Step::Purse(copper) => {
                    if let Some(c) = character.as_mut() {
                        c.gold = copper;
                    }
                    done = true;
                }
                Step::Outfit(row, i) => {
                    if let Some(c) = character.as_mut() {
                        if let Some((o, _)) = crate::gear::sample_outfits(at.class, row).into_iter().nth(i as usize) {
                            c.equipment = o.equipment;
                            let names: Vec<String> = c.equipment.iter().flatten().map(|i| i.name.clone()).collect();
                            info!("OUTFIT {row}.{i}: {}", names.join(" | "));
                        }
                    }
                    extra.look.write(crate::player::RefreshPlayerLook);
                    done = true;
                }
                Step::Dress(r, seed) => {
                    if let Some(c) = character.as_mut() {
                        let rarity = match r {
                            0 => crate::data::Rarity::Common,
                            1 => crate::data::Rarity::Uncommon,
                            2 => crate::data::Rarity::Rare,
                            3 => crate::data::Rarity::Epic,
                            _ => crate::data::Rarity::Legendary,
                        };
                        let mut rng = crate::util::Rng::new(seed);
                        for s in crate::data::items::Slot::ALL {
                            c.equipment[s.index()] = Some(crate::data::items::generate_equipment(c.level, rarity, s, c.class, &mut rng));
                        }
                        let names: Vec<String> = c.equipment.iter().flatten().map(|i| i.name.clone()).collect();
                        info!("DRESS {r}: {}", names.join(" | "));
                    }
                    extra.look.write(crate::player::RefreshPlayerLook);
                    done = true;
                }
                Step::Die => {
                    if let Ok((_, mut u)) = player.single_mut() {
                        u.hp = 0.0;
                        u.dead = true;
                    }
                    if let Some(e) = extra.player_e.iter().next() {
                        extra.died.write(crate::combat::Died { entity: e, killer: None });
                    }
                    done = true;
                }
                Step::Hud(on) => {
                    for mut v in &mut extra.ui_roots {
                        *v = if on { Visibility::Inherited } else { Visibility::Hidden };
                    }
                    done = true;
                }
                Step::Front(deg) => {
                    if let (Ok((tf, _)), Ok(mut cam)) = (player.single(), cams.single_mut()) {
                        let f = tf.rotation * Vec3::Z;
                        cam.yaw = f.x.atan2(f.z) + deg.to_radians();
                        cam.pitch = -0.2;
                        cam.target_dist = 5.2;
                        cam.dist = 5.2;
                        cam.held = 5.2;
                    }
                    done = true;
                }
                Step::Finish(q) => {
                    if let Some(c) = character.as_mut() {
                        let d = crate::data::quests::def(q);
                        if let Some(a) = c.quests.iter_mut().find(|a| a.id == q) {
                            for (i, o) in d.objs.iter().enumerate() {
                                if let Some(p) = a.progress.get_mut(i) {
                                    *p = o.count();
                                }
                            }
                        }
                    }
                    done = true;
                }
                Step::Accept(q) => {
                    if let Some(c) = character.as_mut() {
                        crate::quests::accept(c, q);
                    }
                    done = true;
                }
                Step::Gear(r) => {
                    if let Some(c) = character.as_mut() {
                        let rarity = match r {
                            0 => crate::data::Rarity::Common,
                            1 => crate::data::Rarity::Uncommon,
                            2 => crate::data::Rarity::Rare,
                            _ => crate::data::Rarity::Epic,
                        };
                        let mut rng = crate::util::Rng::new(c.level as u64 + 99);
                        let lvl = c.level.saturating_sub(1).max(1);
                        for s in crate::data::items::Slot::ALL {
                            c.equipment[s.index()] = Some(crate::data::items::generate_equipment(lvl, rarity, s, c.class, &mut rng));
                        }
                        spend_talents(c);
                        let mut hp = crate::data::items::potion(crate::data::items::Consumable::HealthPotion, if c.level >= 8 { 1 } else { 0 });
                        hp.count = 5;
                        c.add_item(hp);
                    }
                    done = true;
                }
                Step::Fight(secs) => {
                    // approach the nearest living enemy and use abilities in rotation
                    let near = enemies
                        .iter()
                        .filter(|(_, u)| !u.dead)
                        .map(|(t, _)| t.translation)
                        .min_by(|a, b| a.distance(ppos).partial_cmp(&b.distance(ppos)).unwrap());
                    if let Some(e) = near {
                        let dist = e.distance(ppos);
                        let reach = if at.class == Class::Warrior { 2.6 } else { 18.0 };
                        if dist > reach {
                            walk_to(&mut at, Vec2::new(e.x, e.z), 2.0);
                        } else {
                            at.move_axis = Vec2::ZERO;
                            at.fight_t -= dt;
                            if at.fight_t <= 0.0 {
                                at.fight_t = 0.45;
                                let order = [Btn::RT, Btn::X, Btn::RT, Btn::Y, Btn::RT, Btn::B];
                                let b = order[at.fight_i % order.len()];
                                at.fight_i += 1;
                                press(&mut at, b);
                            }
                        }
                        if let Ok((_, u)) = player.single() {
                            if u.hp_frac() < 0.4 {
                                press(&mut at, Btn::Up);
                            }
                        }
                    }
                    if at.step_t > secs {
                        at.move_axis = Vec2::ZERO;
                        done = true;
                    }
                }
                Step::Where(what) => {
                    if let Ok((tf, _)) = player.single_mut() {
                        info!("AUTOTEST [{what}] at x={:.2} y={:.2} z={:.2}", tf.translation.x, tf.translation.y, tf.translation.z);
                    }
                    done = true;
                }
                Step::Log(what) => {
                    if let Some(c) = character.as_ref() {
                        let msg = format!(
                            "[{what}] lvl={} xp={} gold={} quests={:?} done={:?} kills={} hp={:.0}",
                            c.level,
                            c.xp,
                            c.gold,
                            c.quests.iter().map(|q| (q.id, q.progress.clone())).collect::<Vec<_>>(),
                            c.done,
                            c.kills,
                            player.single().map(|(_, u)| u.hp).unwrap_or(0.0)
                        );
                        info!("AUTOTEST {msg}");
                        at.log.push(msg);
                    }
                    done = true;
                }
                Step::Near(d) => {
                    extra.probe.near = Some(d);
                    done = true;
                }
                Step::Use(ab) => {
                    use crate::data::abilities::{def, Ab, Form};
                    // (a target to use it on: a new one when the last has fallen)
                    let foe_alive = enemies.iter().any(|(t, u)| !u.dead && t.translation.distance(ppos) < 45.0);
                    if !foe_alive {
                        if at.dummy.is_none() && at.step_t > 0.5 {
                            at.dummy = Some(12.0);
                        }
                    } else if let Some(c) = character.as_mut() {
                        // (a talent's ability: learn the talent for the test)
                        c.level = c.level.max(def(ab).level);
                        if let Some(t) = crate::data::talents::granted_by(ab) {
                            c.talents.insert(t.id.to_string(), 1);
                        }
                        let pe = extra.player_e.iter().next();
                        let (form, bar) = match extra.hero.single() {
                            Ok((a, _)) => (crate::combat::classes::form_of(a), crate::combat::abilities::current_bar(c, Some(a))),
                            Err(_) => (Form::Own, c.slots()),
                        };
                        let slot = bar.iter().position(|x| *x == Some(ab));
                        // (real seconds: a slow renderer at a phone's size takes several for one frame)
                        if at.step_t > 25.0 {
                            info!("SELFCHECK FAIL {ab:?}: not reached on the bar in {form:?}");
                            extra.probe.leaving = false;
                            done = true;
                        } else if slot.is_none() && form != Form::Own {
                            // (not on the animal's bar: back to one's own shape first, as a player would, by its last place)
                            if !extra.probe.leaving {
                                extra.probe.leaving = true;
                                at.slot = Some(7);
                            }
                        } else {
                            extra.probe.leaving = false;
                            let slot = slot.unwrap_or_else(|| {
                                c.set_slot(0, Some(ab));
                                0
                            });
                            // (full of rage, mana or focus; half alive for a heal to show; the foe weak where it must be)
                            let heals = def(ab).desc.contains("{heal}") || matches!(ab, Ab::FrenziedRegeneration | Ab::DrainLife | Ab::DeathPact | Ab::SoulHarvest | Ab::Bloodthirst);
                            if let Ok((_, mut u)) = player.single_mut() {
                                u.res = if ab == Ab::Evocation { u.max_res * 0.2 } else { u.max_res };
                                u.hp = u.max_hp * if heals { 0.5 } else { 1.0 };
                            }
                            extra.probe.foe_life = Some(if matches!(ab, Ab::Execute | Ab::KillShot | Ab::FerociousBite) { 0.18 } else { 1.0 });
                            if let Ok((_, mut cs)) = extra.hero.single_mut() {
                                cs.cooldowns.clear();
                            }
                            // (life as a share: the bear's shape adds to the most, and leaving it takes that back)
                            let (hp, res) = player.single().map(|(_, u)| (u.hp_frac(), u.res)).unwrap_or_default();
                            let helpers = extra.helpers.iter().filter(|(p, t)| p.is_some_and(|p| Some(p.owner) == pe) || t.is_some_and(|t| Some(t.owner) == pe)).count();
                            let taunts = extra.threats.iter().filter(|t| t.taunt.is_some_and(|x| Some(x.0) == pe)).count();
                            extra.probe.before = Some(SkillSnap { t: vtime.elapsed_secs(), hp, res, pos: ppos, helpers, taunts, form });
                            extra.probe.dealt = 0.0;
                            extra.probe.healed = 0.0;
                            at.slot = Some(slot);
                            done = true;
                        }
                    }
                }
                Step::Effect(ab) => {
                    use crate::data::abilities::Ab;
                    let pe = extra.player_e.iter().next();
                    // (judged by the game's clock, which a slow software renderer holds back: once the cast or the
                    // channel is over, and a second more for bolts in flight and fire falling, or it is left hanging)
                    let now = vtime.elapsed_secs();
                    let casting_now = extra.hero.single().is_ok_and(|(_, cs)| cs.casting.is_some());
                    let settled = extra.probe.settle.is_some_and(|t| now - t >= 1.2);
                    // (a long channel, as Hervorrufung's, can take far more than its seconds of real time there)
                    if casting_now && at.step_t < 24.0 {
                        extra.probe.settle = None;
                    } else if !settled && at.step_t < 26.0 {
                        if extra.probe.settle.is_none() {
                            extra.probe.settle = Some(now);
                        }
                    } else if let Some(b) = extra.probe.before.take() {
                        let since = vtime.elapsed_secs() - b.t + 0.15;
                        let mut did: Vec<String> = Vec::new();
                        if extra.probe.dealt > 0.5 {
                            did.push(format!("Schaden {:.0}", extra.probe.dealt));
                        }
                        if extra.probe.healed > 0.5 {
                            did.push(format!("Heilung {:.0}", extra.probe.healed));
                        }
                        let (form, casting, fresh) = match extra.hero.single() {
                            Ok((a, cs)) => (crate::combat::classes::form_of(a), cs.casting.as_ref().map(|c| c.ab), a.0.iter().filter(|x| x.duration - x.remaining <= since).map(|x| x.name).collect::<Vec<_>>()),
                            Err(_) => (b.form, None, vec![]),
                        };
                        if !fresh.is_empty() {
                            did.push(format!("an sich: {}", fresh.join(", ")));
                        }
                        let mut debuffs: Vec<&str> = extra.foe_auras.iter().flat_map(|a| a.0.iter()).filter(|x| x.src == pe && x.src.is_some() && x.duration - x.remaining <= since).map(|x| x.name).collect();
                        debuffs.dedup();
                        if !debuffs.is_empty() {
                            did.push(format!("am Gegner: {}", debuffs.join(", ")));
                        }
                        let helpers = extra.helpers.iter().filter(|(p, t)| p.is_some_and(|p| Some(p.owner) == pe) || t.is_some_and(|t| Some(t.owner) == pe)).count();
                        if helpers != b.helpers {
                            did.push(format!("Helfer {} -> {}", b.helpers, helpers));
                        }
                        let taunts = extra.threats.iter().filter(|t| t.taunt.is_some_and(|x| Some(x.0) == pe)).count();
                        if taunts > b.taunts {
                            did.push("Spott".into());
                        }
                        if ppos.distance(b.pos) > 2.0 {
                            did.push(format!("bewegt {:.0} m", ppos.distance(b.pos)));
                        }
                        if form != b.form {
                            did.push(format!("Gestalt {:?} -> {:?}", b.form, form));
                        }
                        let (hp, res, max_res, dead) = player.single().map(|(_, u)| (u.hp_frac(), u.res, u.max_res, u.dead)).unwrap_or_default();
                        if ab == Ab::Evocation && res - b.res > max_res * 0.45 {
                            did.push("Mana".into());
                        }
                        let lost = b.hp - hp;
                        // (the blood nova costs its 8 % on purpose)
                        let allowed = if ab == Ab::BloodNova { 0.09 } else { 0.01 };
                        let mut why = Vec::new();
                        if did.is_empty() {
                            why.push("tat nichts".to_string());
                        }
                        if lost > allowed || dead {
                            why.push(format!("eigenes Leben −{:.0} %", lost * 100.0));
                        }
                        if casting.is_some() {
                            why.push(format!("hängt im Zauber {casting:?}"));
                        }
                        let verdict = if why.is_empty() { "ok" } else { "FAIL" };
                        info!("SELFCHECK {verdict} {ab:?}: {}{}{}", did.join("; "), if why.is_empty() { "" } else { " | " }, why.join(", "));
                    } else {
                        info!("SELFCHECK FAIL {ab:?}: never pressed (no target, or not on the bar)");
                    }
                    if extra.probe.before.is_none() && (settled || at.step_t >= 26.0 || !casting_now && at.step_t >= 24.0) {
                        extra.probe.settle = None;
                        done = true;
                    }
                }
                Step::Engage => {
                    let best = extra
                        .foes
                        .iter()
                        .filter(|(_, _, u)| !u.dead)
                        .min_by(|a, b| a.1.translation.distance(ppos).total_cmp(&b.1.translation.distance(ppos)))
                        .map(|(e, ..)| e);
                    if let (Some(e), Ok((_, mut cs))) = (best, extra.hero.single_mut()) {
                        cs.engaged = Some(e);
                        cs.engaged_t = 10.0;
                        // (the first blow or bolt at once, as the pictures after this step expect)
                        cs.swing = 0.0;
                    }
                    if let Ok((_, mut u)) = player.single_mut() {
                        u.res = 0.0;
                    }
                    extra.probe.dealt = 0.0;
                    extra.probe.engaged_at = Some(vtime.elapsed_secs());
                    // (the foe in the fight, as after a spell that struck it)
                    extra.probe.rouse = true;
                    done = true;
                }
                Step::AutoDealt(label) => {
                    // (six seconds of the game's clock, which a slow software renderer holds back, since `Engage`)
                    let since = extra.probe.engaged_at.map(|t| vtime.elapsed_secs() - t).unwrap_or(0.0);
                    if since >= 6.0 || at.step_t > 90.0 {
                        let (res, max) = player.single().map(|(_, u)| (u.res, u.max_res)).unwrap_or_default();
                        let way = extra.hero.single().ok().map(|(a, _)| crate::combat::classes::form_of(a));
                        info!("AUTOTEST autoattack {label}: Schaden {:.0} in {since:.1} s, Ressource {res:.0}/{max:.0}, Gestalt {way:?}", extra.probe.dealt);
                        extra.probe.engaged_at = None;
                        done = true;
                    }
                }
                Step::Released => {
                    done = extra.hero.single().is_ok_and(|(_, cs)| cs.casting.is_none()) || at.step_t > 12.0;
                }
                Step::Calm => {
                    done = player.single().is_ok_and(|(_, u)| !u.in_combat()) || at.step_t > 40.0;
                }
                Step::Endgame => {
                    // (every hall cleared on heroic, the Glutpfad done to its tenth level: all the endgame's points)
                    if let Some(c) = character.as_mut() {
                        c.dungeons = crate::data::dungeons::DUNGEONS.iter().map(|d| crate::dungeon::DungeonRecord { id: d.id, normal: 1, heroic: 1, key: 11, best: 10, best_time: 600.0, deepest: 1 }).collect();
                        info!("AUTOTEST endgame: {} specialisation points", c.spec_points());
                    }
                    done = true;
                }
                Step::Spec(i) => {
                    if let Some(c) = character.as_mut() {
                        c.level = c.level.max(crate::data::specs::UNLOCK_LEVEL);
                        let way = crate::data::specs::of_class(c.class)[(i as usize).min(crate::data::specs::WAYS - 1)];
                        c.choose_spec(way);
                        info!("AUTOTEST spec {way:?}: {} points", c.spec_points());
                    }
                    done = true;
                }
                Step::SpecLearn => {
                    // (the way's points spent as a player might: its abilities and what leads to them first, then the
                    // lowest tier, the middle first)
                    if let Some(c) = character.as_mut() {
                        if let Some(way) = c.spec {
                            loop {
                                let left = c.spec_points_left();
                                let spent = c.spec_points_spent();
                                let mut list: Vec<&crate::data::talents::TalentDef> = crate::data::specs::spec_talents(way).collect();
                                let leads = |t: &crate::data::talents::TalentDef| crate::data::specs::spec_talents(way).any(|o| o.req == Some(t.id));
                                list.sort_by_key(|t| (if matches!(t.effect, crate::data::talents::TalentEffect::Grants(_)) { 0 } else if leads(t) { 1 } else { 2 }, t.row, t.col != 1, t.col));
                                let Some(t) = list.into_iter().find(|t| crate::data::specs::blocked(t, |id| c.talent_rank(id), spent, left).is_none()) else { break };
                                *c.talents.entry(t.id.to_string()).or_insert(0) += 1;
                            }
                            let known: Vec<&str> = way.def().skills.iter().filter(|a| c.knows(**a)).map(|a| crate::data::abilities::def(*a).name).collect();
                            info!("AUTOTEST spec talents {way:?}: {} of {} spent, abilities known: {}", c.spec_points_spent(), c.spec_points(), known.join(", "));
                        }
                    }
                    done = true;
                }
                Step::SpecScreen(i) => {
                    let i = i as usize;
                    commands.queue(move |w: &mut World| {
                        if let Some(mut s) = w.get_resource_mut::<crate::ui::specs::SpecScreen>() {
                            s.sel = i;
                            s.confirm = false;
                            s.dirty = true;
                        }
                    });
                    extra.next_play.set(crate::states::PlayState::Specs);
                    done = true;
                }
                Step::Ascent(i) => {
                    if let Some(c) = character.as_mut() {
                        c.level = c.level.max(crate::data::ascents::UNLOCK_LEVEL);
                        let way = crate::data::ascents::of_class(c.class)[(i as usize).min(crate::data::ascents::WAYS - 1)];
                        c.choose_ascent(way);
                        loop {
                            let left = c.ascent_points_left();
                            let spent = c.ascent_points_spent();
                            let mut list: Vec<&crate::data::talents::TalentDef> = crate::data::ascents::asc_talents(way).collect();
                            let leads = |t: &crate::data::talents::TalentDef| crate::data::ascents::asc_talents(way).any(|o| o.req == Some(t.id));
                            list.sort_by_key(|t| (if matches!(t.effect, crate::data::talents::TalentEffect::Grants(_)) { 0 } else if leads(t) { 1 } else { 2 }, t.row, t.col != 1, t.col));
                            let Some(t) = list.into_iter().find(|t| crate::data::specs::blocked(t, |id| c.talent_rank(id), spent, left).is_none()) else { break };
                            *c.talents.entry(t.id.to_string()).or_insert(0) += 1;
                        }
                        for ab in way.def().skills {
                            if c.knows(ab) && !c.on_bar(ab) {
                                c.place_on_bar(ab);
                            }
                        }
                        let known: Vec<&str> = way.def().skills.iter().filter(|a| c.knows(**a)).map(|a| crate::data::abilities::def(*a).name).collect();
                        info!("AUTOTEST ascent {way:?}: {} of {} spent, abilities known: {}", c.ascent_points_spent(), c.ascent_points(), known.join(", "));
                    }
                    done = true;
                }
                Step::AscScreen(i) => {
                    let i = i as usize;
                    commands.queue(move |w: &mut World| {
                        let c = w.get_resource::<crate::save::Character>().cloned();
                        if let (Some(c), Some(mut s)) = (c, w.get_resource_mut::<crate::ui::specs::SpecScreen>()) {
                            s.open_ascent(&c);
                            s.sel = i;
                        }
                    });
                    extra.next_play.set(crate::states::PlayState::Specs);
                    done = true;
                }
                Step::TalentAsc => {
                    commands.queue(|w: &mut World| {
                        if let Some(mut ms) = w.get_resource_mut::<crate::ui::menu::MenuState>() {
                            ms.open(crate::ui::menu::Tab::Talents);
                            ms.spec_view = true;
                            ms.asc_view = true;
                            ms.spec_cursor = 0;
                        }
                    });
                    extra.next_play.set(crate::states::PlayState::Menu);
                    done = true;
                }
                Step::Partner => {
                    let p1 = player.single().map(|(t, _)| t.translation).unwrap_or(Vec3::ZERO);
                    if let Ok((t, u)) = extra.second.single() {
                        let d = t.translation.distance(p1);
                        let same = crate::data::dungeons::at(Vec2::new(t.translation.x, t.translation.z)).map(|d| d.id) == crate::data::dungeons::at(Vec2::new(p1.x, p1.z)).map(|d| d.id);
                        let ok = same && (d < 30.0 || u.dead);
                        info!("AUTOTEST partner: {:.1} m from Spieler 1, same dungeon {same}, life {:.0} %, dead {} ({})", d, u.hp_frac() * 100.0, u.dead, if ok { "ok" } else { "FAIL" });
                        if !ok {
                            at.verdict.3 += 1;
                        }
                    } else {
                        info!("AUTOTEST partner: none (FAIL)");
                        at.verdict.3 += 1;
                    }
                    done = true;
                }
                Step::Spellbook => {
                    commands.queue(|w: &mut World| {
                        if let Some(mut ms) = w.get_resource_mut::<crate::ui::menu::MenuState>() {
                            ms.open(crate::ui::menu::Tab::Spells);
                        }
                    });
                    extra.next_play.set(crate::states::PlayState::Menu);
                    done = true;
                }
                Step::DialogueView(v) => {
                    commands.queue(move |w: &mut World| {
                        if let Some(mut st) = w.get_resource_mut::<crate::npc::DialogueState>() {
                            st.view = v;
                            st.cursor = 0;
                        }
                    });
                    done = true;
                }
                Step::TalentSpec => {
                    commands.queue(|w: &mut World| {
                        if let Some(mut ms) = w.get_resource_mut::<crate::ui::menu::MenuState>() {
                            ms.open(crate::ui::menu::Tab::Talents);
                            ms.spec_view = true;
                            ms.spec_cursor = 0;
                        }
                    });
                    extra.next_play.set(crate::states::PlayState::Menu);
                    done = true;
                }
                Step::FormIs(want) => {
                    use crate::data::abilities::Form;
                    let want = [Form::Own, Form::Bear, Form::Wolf][want as usize];
                    if let (Ok((a, _)), Some(c)) = (extra.hero.single(), character.as_ref()) {
                        let form = crate::combat::classes::form_of(a);
                        let bar = crate::combat::abilities::current_bar(c, Some(a));
                        let names: Vec<&str> = bar.iter().map(|x| x.map(|a| crate::data::abilities::def(a).name).unwrap_or("—")).collect();
                        // (in an animal's shape every button is that animal's, or takes the other animal's shape)
                        let fits = bar.iter().flatten().all(|ab| {
                            use crate::data::abilities::FormUse;
                            let u = crate::data::abilities::form_use(*ab);
                            form == Form::Own || u.fits(form) || matches!(u, FormUse::Bear | FormUse::Wolf)
                        });
                        let verdict = if form == want && fits { "ok" } else { "FAIL" };
                        info!("SELFCHECK {verdict} form: want {want:?}, is {form:?}; bar [{}]", names.join(" | "));
                    }
                    done = true;
                }
                Step::Exit => {
                    let alive = enemies.iter().filter(|(_, u)| !u.dead).count();
                    info!("AUTOTEST done: enemies alive {alive}, playstate {:?}", play.as_ref().map(|p| *p.get()));
                    // (Emberdawn: a verdict for the crawl: a hall cleared, the second depth reached, no stall and not
                    // one error or warning caught on the way (those the game would show in its red box))
                    if matches!(at.scenario.as_str(), "crawl" | "coopcrawl") {
                        let errors = crate::crashlog::LIVE.lock().map(|l| l.len()).unwrap_or(0);
                        let (cleared, depth, deaths, stalls) = at.verdict;
                        let cleared = cleared.count_ones();
                        // (Emberdawn 1.5: both levels cleared, the first and the second depth)
                        let pass = cleared >= 2 && depth >= 2 && stalls == 0 && errors == 0;
                        info!("AUTOTEST verdict: {} (halls cleared {cleared}, deepest {depth}, deaths {deaths}, stalls {stalls}, errors {errors}, lowest life {:.0} %)", if pass { "PASS" } else { "FAIL" }, at.min_hp * 100.0);
                    }
                    exit.write(AppExit::Success);
                    done = true;
                }
            }
            if done {
                at.step += 1;
                at.step_t = 0.0;
                at.look_axis = Vec2::ZERO;
            }
        }
        _ => {}
    }
}

/// (EMBERDAWN_STATS=1: what the world holds, written to the log every ten seconds)
fn world_stats(time: Res<Time<Real>>, mut last: Local<f32>, meshes: Res<Assets<Mesh>>, images: Res<Assets<Image>>, all: Query<Entity>, enemies: Query<(), With<crate::combat::ai::Enemy>>) {
    if std::env::var("EMBERDAWN_STATS").is_err() || time.elapsed_secs() - *last < 10.0 {
        return;
    }
    *last = time.elapsed_secs();
    let img: usize = images.iter().map(|(_, i)| i.data.as_ref().map(|d| d.len()).unwrap_or(0)).sum();
    info!("STATS entities={} enemies={} meshes={} images={} image_mb_cpu={}", all.iter().count(), enemies.iter().count(), meshes.len(), images.len(), img >> 20);
}

/// The main schedule's own time per frame (the simulation, without drawing), for `EMBERDAWN_PERF`.
#[derive(Resource, Default)]
struct Probe {
    start: Option<std::time::Instant>,
    ms: Vec<f32>,
    since: f32,
}

fn probe_start(mut p: ResMut<Probe>) {
    p.start = Some(std::time::Instant::now());
}

#[allow(clippy::type_complexity)]
fn probe_end(
    mut p: ResMut<Probe>,
    time: Res<Time<Real>>,
    all: Query<Entity>,
    vis: Query<&ViewVisibility, With<Mesh3d>>,
    awake: Query<&crate::models::Far, With<crate::combat::ai::Enemy>>,
    player: Query<&Transform, With<crate::combat::Player>>,
    kinds: Query<(Has<Mesh3d>, Has<bevy::camera::visibility::VisibilityRange>, Has<bevy::mesh::skinning::SkinnedMesh>, Has<bevy::animation::AnimationTargetId>, Has<crate::world::towns::WorldModel>, Has<ChildOf>, Has<crate::combat::ai::Enemy>)>,
    rigs: Query<Has<AnimationGraphHandle>, With<AnimationPlayer>>,
    mut once: Local<u32>,
) {
    if let Some(t) = p.start.take() {
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        if ms > 8.0 {
            info!("HITCH at {:.2}s: sim {:.1} ms", time.elapsed_secs(), ms);
        }
        p.ms.push(ms);
    }
    p.since += time.delta_secs();
    if p.since < 3.0 || p.ms.is_empty() {
        return;
    }
    p.since = 0.0;
    *once += 1;
    if *once % 4 == 2 {
        let mut c = [0usize; 8];
        for (m, r, sk, at, wm, ch, en) in &kinds {
            c[0] += m as usize;
            c[1] += r as usize;
            c[2] += sk as usize;
            c[3] += at as usize;
            c[4] += wm as usize;
            c[5] += ch as usize;
            c[6] += en as usize;
            c[7] += (!m && !at && ch) as usize;
        }
        info!("PERF rigs: {} of {} animated", rigs.iter().filter(|g| *g).count(), rigs.iter().count());
        info!("PERF kinds: meshes {} ranged {} skinned {} bones {} world-model roots {} children {} enemies {} other children {}", c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]);
    }
    let mut v = std::mem::take(&mut p.ms);
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg = v.iter().sum::<f32>() / v.len() as f32;
    let p95 = v[(v.len() as f32 * 0.95) as usize % v.len()];
    let pos = player.single().map(|t| t.translation).unwrap_or_default();
    info!(
        "PERF at ({:.0}, {:.0}): sim {:.2} ms avg, {:.2} p95, {:.2} max over {} frames; entities {}, visible meshes {}, foes awake {}/{}",
        pos.x,
        pos.z,
        avg,
        p95,
        v[v.len() - 1],
        v.len(),
        all.iter().count(),
        vis.iter().filter(|v| v.get()).count(),
        awake.iter().filter(|f| !f.0).count(),
        awake.iter().count()
    );
}

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(PreUpdate, inject.after(crate::input::gather_input).before(crate::touch::touch_input))
            .add_systems(Update, (drive, sim_touches, lineup).chain())
            .add_systems(Update, coop2.after(crate::combat::CombatSet::React))
            .init_resource::<SkillProbe>()
            .add_systems(Update, skill_probe.after(crate::combat::CombatSet::React))
            .add_systems(PostUpdate, aerial_camera.after(crate::player::update_camera).before(bevy::transform::TransformSystems::Propagate))
            .add_systems(Update, world_stats)
            .add_systems(Update, fx_clock);
        if std::env::var("EMBERDAWN_PERF").is_ok() {
            app.init_resource::<Probe>().add_systems(First, probe_start).add_systems(Last, probe_end);
        }
    }
}

/// The spells' sheets (`fxsheet`): in the world, every frame the game goes on by the same twentieth of a second, however
/// slowly it is drawn, so that the same moment of a spell is caught every time (with EMBERDAWN_RAW_TIME, which leaves the
/// clock to this). Before the world, the clock runs as it is.
/// In the world, nothing of the HUD is laid out either (it would cover the spells; it shows itself again each frame, so
/// it is not hidden but left out).
///
/// It also logs the most marks in the air while each ability's frames were taken (`FXCOUNT`), light and smoke apart.
#[allow(clippy::type_complexity)]
fn fx_clock(
    at: Option<Res<AutoTest>>,
    state: Res<State<AppState>>,
    mut strategy: ResMut<bevy::time::TimeUpdateStrategy>,
    mut ui: Query<&mut Node, Without<ChildOf>>,
    fx: Res<crate::magic::MagicFx>,
    mut peak: Local<(Option<crate::data::abilities::Ab>, usize, usize)>,
) {
    use bevy::time::TimeUpdateStrategy;
    let Some(at) = at else { return };
    // (the blows and bolts between spells as well, a frame of 50 ms at a time, for pictures of a bolt in flight)
    if at.scenario != "fxsheet" && at.scenario != "autoattack" {
        return;
    }
    let (light, soft) = fx.counts();
    peak.1 = peak.1.max(light);
    peak.2 = peak.2.max(soft);
    let now = match scenario(&at.scenario).get(at.step) {
        Some(Step::Use(ab)) => Some(*ab),
        Some(Step::Exit) => None,
        _ => peak.0,
    };
    if now != peak.0 {
        if let Some(ab) = peak.0 {
            info!("FXCOUNT {ab:?}: light {} soft {}", peak.1, peak.2);
        }
        *peak = (now, light, soft);
    }
    let fixed = *state.get() == AppState::Playing;
    if fixed {
        for mut n in &mut ui {
            if n.display != Display::None {
                n.display = Display::None;
            }
        }
    }
    if fixed != matches!(*strategy, TimeUpdateStrategy::ManualDuration(_)) {
        *strategy = if fixed { TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(50)) } else { TimeUpdateStrategy::Automatic };
    }
}

/// Finds touch controls and tappable elements on screen, for the bot's fingers.
#[derive(bevy::ecs::system::SystemParam)]
pub struct UiFinder<'w, 's> {
    nodes: Query<'w, 's, (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform, &'static InheritedVisibility, Option<&'static crate::touch::TouchBtn>, Option<&'static crate::touch::Tappable>)>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
}

impl UiFinder<'_, '_> {
    fn window_size(&self) -> Option<Vec2> {
        self.windows.single().ok().map(|w| Vec2::new(w.width(), w.height()))
    }
    /// The centre of the element, in logical window pixels.
    fn find(&self, target: UiTarget) -> Option<Vec2> {
        use crate::touch::{Tappable, TouchBtn};
        let sf = self.windows.single().ok()?.scale_factor();
        for (node, tf, vis, tb, tap) in &self.nodes {
            if !vis.get() || node.size().min_element() <= 0.0 {
                continue;
            }
            let hit = match target {
                UiTarget::Btn(b) => tb == Some(&TouchBtn::Press(b)) || tap == Some(&Tappable::Press(b)),
                UiTarget::Slot(i) => tb == Some(&TouchBtn::Ability(i)),
                UiTarget::Item(scope, i) => matches!(tap, Some(Tappable::Select(s, j)) | Some(Tappable::Choose(s, j)) if *s == scope && *j == i),
            };
            if hit {
                return Some(tf.translation / sf);
            }
        }
        None
    }
}

static NEXT_FINGER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(100);

fn ui_touch(at: &mut AutoTest, p: Vec2) {
    let id = NEXT_FINGER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // (put down now, lifted a few frames later)
    at.touch_up.push((id, p, 0));
    at.touch_up.push((id, p, 2));
}

/// Plays the bot's fingers into Bevy's touch input.
fn sim_touches(at: Option<ResMut<AutoTest>>, time: Res<Time<Real>>, windows: Query<Entity, With<bevy::window::PrimaryWindow>>, mut out: MessageWriter<bevy::input::touch::TouchInput>) {
    use bevy::input::touch::{TouchInput, TouchPhase};
    let Some(mut at) = at else { return };
    let Ok(window) = windows.single() else { return };
    let mut send = |id: u64, p: Vec2, phase: TouchPhase| {
        out.write(TouchInput { phase, position: p, window, force: None, id });
    };
    let mut keep = Vec::new();
    let mut started: Vec<u64> = Vec::new();
    for (id, p, frames) in std::mem::take(&mut at.touch_up) {
        if frames == 0 && !started.contains(&id) {
            send(id, p, TouchPhase::Started);
            started.push(id);
        } else if frames == 0 {
            keep.push((id, p, 0));
        } else if frames == 1 {
            send(id, p, TouchPhase::Ended);
        } else {
            keep.push((id, p, frames - 1));
        }
    }
    at.touch_up = keep;
    if let Some((id, from, to, secs, mut t)) = at.drag {
        if t < 0.0 {
            send(id, from, TouchPhase::Started);
            t = 0.0;
        } else {
            t += time.delta_secs();
            let k = (t / secs).min(1.0);
            let p = from.lerp(to, k);
            if t >= secs {
                send(id, p, TouchPhase::Ended);
                at.drag = None;
                return;
            }
            send(id, p, TouchPhase::Moved);
        }
        at.drag = Some((id, from, to, secs, t));
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Step {
    Shot(&'static str),
    Tp(f32, f32),
    Goto(f32, f32),
    GotoNpc(crate::data::npcs::Npc),
    Press(Btn),
    Wait(f32),
    Level(u32),
    /// set the hero's money (copper)
    Purse(u64),
    /// take a quest (as if offered)
    Accept(crate::data::quests::Q),
    /// fulfil a taken quest's objectives
    Finish(crate::data::quests::Q),
    /// put on a whole set of gear of a rarity (0 common .. 4 legendary), and show it
    Dress(u8, u64),
    /// put on the gear of one of the heroes of `gear::sample_outfits` (row, place in the row), and show it
    Outfit(u8, u8),
    /// the camera close before the hero, turned this many degrees round them
    Front(f32),
    /// to the master of the hall under way (0, 1, 2)
    ToBoss(usize),
    /// a second player joins (true) or leaves (false), played by the bot
    Coop(bool),
    /// the second player's stick (world x, z)
    P2Move(f32, f32),
    /// the second player presses X (0), Y (1), B (2), RB (3), or changes companion (4)
    P2Btn(usize),
    /// show or hide the whole interface (for pictures of the world alone)
    Hud(bool),
    /// the hero falls (to try out dying and getting up again)
    Die,
    /// get the steed and mount it
    Mount,
    /// have this beast of the stables, and saddle it
    Steed(&'static str),
    /// a pouch full of every material, and the craft at this
    Mats(u32),
    /// stand before a dungeon's gate, its recruiter's dialogue open at the way in
    Gate(crate::data::dungeons::DungeonId),
    /// fight on in a dungeon until its masters are dead or the seconds are up
    Clear(f32),
    /// play a hall through as a player would (Emberdawn): find the way through its rooms to the nearest foe, fight with
    /// the whole bar, drink a potion when low, no help from the bot; logs kills, deaths and time (AUTOTEST crawl)
    Crawl(f32),
    /// walk into the rift to the next depth (done when the visit below has begun, or after the seconds)
    Descend(f32),
    /// out in the world (Emberdawn 2.0): an ember rift is called up near the hero, who walks into it and fights its
    /// waves as a player would; logs whether it closed and what it paid (AUTOTEST rift, with a verdict)
    Rift(f32),
    /// open the spell book (Emberdawn 2.0: for its runes)
    Spellbook,
    /// log where the second player's hero is and how it fares (Emberdawn 3.0: a game for two in a hall)
    Partner,
    /// with a dialogue open: show this view of it (Emberdawn 2.0: the guild's board of bounties)
    DialogueView(crate::npc::DView),
    /// keep running this way (world x, z; the length is how hard the stick is pushed; 0, 0 stops)
    RunDir(f32, f32),
    /// equip generated gear of a rarity for the current level
    Gear(u8),
    Fight(f32),
    /// cast this spell (from the first place of the bar)
    Cast(crate::data::abilities::Ab),
    /// set a row of figures before the camera (0 beasts, 1 folk and the undead, 2 the rest)
    Lineup(u8),
    /// turn the camera to look this way (degrees)
    Look(f32),
    /// set a sturdy target so far before the camera
    Dummy(f32),
    /// hold the camera high over a place (x, z, height, back), or let it go (height 0)
    Aerial(f32, f32, f32, f32),
    /// after a spell: the hero must not have lost life to it, nor be stuck casting (logged as SELFCHECK)
    Verify(crate::data::abilities::Ab),
    /// put the hero this far from the nearest foe, facing it
    Near(f32),
    /// use an ability as a player would: from the bar the HUD shows (a druid's animal's in its shape), leaving an
    /// animal's shape first by its last place if the ability is not there, else laid on the first place
    Use(crate::data::abilities::Ab),
    /// after `Use`: what the ability did (damage, healing, auras, helpers, a taunt, a move, a shape); nothing at all,
    /// life lost to it or a cast left hanging is a FAIL (logged as SELFCHECK)
    Effect(crate::data::abilities::Ab),
    /// the druid must be in this shape (0 own, 1 bear, 2 wolf), and every button of the bar shown must work in it
    FormIs(u8),
    /// wait until the hero's cast or channel is over (at most 12 seconds)
    Released,
    /// wait until the hero is out of the fight (by the game's clock; at most 40 real seconds)
    Calm,
    /// every hall cleared on heroic and the Glutpfad to its tenth level (all of the endgame's specialisation points)
    Endgame,
    /// take the class's first (0) or second (1) way of mastery
    Spec(u8),
    /// spend the way's points down its tree
    SpecLearn,
    /// open the choice of the ways, on the first (0) or second (1)
    SpecScreen(u8),
    /// open the talents page on the specialisation's tree
    TalentSpec,
    /// take the class's first (0) or second (1) path of ascent, and spend its points down its tree
    Ascent(u8),
    /// open the choice of the paths of ascent, on the first (0) or second (1)
    AscScreen(u8),
    /// open the talents page on the ascent's tree
    TalentAsc,
    /// fight the nearest foe between spells (as after a spell at it), with no mana, rage or focus left
    Engage,
    /// log what the blows and bolts between spells did since `Engage` (AUTOTEST autoattack)
    AutoDealt(&'static str),
    Log(&'static str),
    /// log where the hero stands (x, height, z)
    Where(&'static str),
    /// tap a touch control or tappable UI element
    TapUi(UiTarget),
    /// tap at a point (fractions of the window)
    TapAt(f32, f32),
    /// drag a finger: id, from (fractions), to (fractions), seconds
    Drag(u64, f32, f32, f32, f32, f32),
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub enum UiTarget {
    Btn(Btn),
    Slot(usize),
    Item(crate::touch::TapScope, usize),
}

/// The camera held high over a place, to see a whole town at once.
fn aerial_camera(at: Option<Res<AutoTest>>, mut cams: Query<&mut Transform, With<crate::player::GameCamera>>, terrain: Option<Res<crate::world::terrain::Terrain>>) {
    let (Some(at), Some(terrain)) = (at, terrain) else { return };
    let Some((c, h, back)) = at.aerial else { return };
    let ground = terrain.height(c.x, c.y);
    for mut tf in &mut cams {
        *tf = Transform::from_xyz(c.x, ground + h, c.y + back).looking_at(Vec3::new(c.x, ground, c.y), Vec3::Y);
    }
}

/// The spells of the test's class (base abilities and those of the talents), in the order a player learns them.
fn class_spells() -> Vec<crate::data::abilities::Ab> {
    use crate::data::abilities::{self, Ab};
    let class = match std::env::var("EMBERDAWN_CLASS").unwrap_or_default().as_str() {
        "mage" => Class::Mage,
        "ranger" => Class::Ranger,
        "shaman" => Class::Shaman,
        "druid" => Class::Druid,
        "necromancer" => Class::Necromancer,
        _ => Class::Warrior,
    };
    let mut v: Vec<Ab> = abilities::ABILITIES.iter().filter(|d| d.class == class).map(|d| d.id).collect();
    v.sort_by_key(|a| abilities::def(*a).level);
    v
}

/// Spend a character's skill points as a player might (Emberdawn 3.2: `skilltree::auto_spend`).
fn spend_talents(c: &mut crate::save::Character) {
    c.talents.clear();
    crate::data::skilltree::auto_spend(c);
}

fn scenario(name: &str) -> Vec<Step> {
    use crate::data::npcs::Npc;
    use Step::*;
    match name {
        "tour" => vec![
            Wait(3.0), Shot("10_start"), Wait(1.0), Shot("11_herdmoor"),
            Tp(-210.0, 300.0), Wait(2.0), Shot("12_fields"),
            Tp(-215.0, -150.0), Wait(2.5), Shot("13_forest_hub"),
            Tp(-140.0, -80.0), Wait(2.5), Shot("14_forest"),
            Tp(200.0, 180.0), Wait(2.5), Shot("15_ashen_hub"),
            Tp(150.0, 100.0), Wait(2.5), Shot("16_ashen"),
            Tp(215.0, -195.0), Wait(2.5), Shot("17_frost_hub"),
            Tp(300.0, -300.0), Wait(2.5), Shot("18_frost"),
            Tp(0.0, 112.0), Wait(2.5), Shot("19_bridge"),
            Tp(2000.0, 100.0), Wait(2.5), Shot("20_crypt"),
            Tp(-330.0, -280.0), Wait(2.5), Shot("21_crypt_entrance"),
            Exit,
        ],
        // the small things of the land, laid out in rows (with `EMBERDAWN_PROPSHEET=1`)
        "props" => {
            let mut v = vec![Wait(3.0), Level(40), Tp(-210.0, 300.0), Wait(2.0)];
            for i in 0..4 {
                let x = -236.0 + 5.25 + i as f32 * 14.0;
                v.extend([Aerial(x, 295.5, 7.0, 9.0), Wait(1.2)]);
                v.push(Shot(Box::leak(format!("p_{i}").into_boxed_str())));
            }
            v.extend([Wait(1.5), Exit]);
            v
        }
        // the look of each land: two views in every one of them
        "scenery" => {
            let mut v = vec![Wait(3.0), Level(40), Gear(3)];
            for (name, x, z) in [("meadow", -290.0f32, 300.0f32), ("forest", -150.0, -120.0), ("ashen", 160.0, 110.0), ("frost", 320.0, -330.0), ("coast", -520.0, 90.0), ("moor", 520.0, -80.0), ("steppe", -340.0, -930.0), ("dragon", 360.0, -940.0), ("jungle", -350.0, 930.0), ("desert", 360.0, 930.0)] {
                v.extend([Tp(x, z), Wait(3.0), Look(40.0), Wait(0.8)]);
                v.push(Shot(Box::leak(format!("s_{name}_a").into_boxed_str())));
                v.extend([Look(220.0), Wait(0.8)]);
                v.push(Shot(Box::leak(format!("s_{name}_b").into_boxed_str())));
            }
            v.push(Exit);
            v
        }
        // every page of the menu, as it is on this screen
        "menus" => vec![
            Wait(3.0), Level(22), Gear(3), Wait(1.0), GotoNpc(Npc::Maren), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.8), Press(Btn::B), Wait(0.6),
            Press(Btn::Start), Wait(1.5), Shot("m1_char"),
            Press(Btn::RB), Wait(1.2), Shot("m2_bags"), Press(Btn::RB), Wait(1.2), Shot("m3_spells"), Press(Btn::RB), Wait(1.2), Shot("m4_talents"),
            Press(Btn::RB), Wait(1.2), Shot("m5_quests"), Press(Btn::RB), Wait(1.2), Shot("m6_craft"), Press(Btn::RB), Wait(1.2), Shot("m7_map"),
            Press(Btn::LT), Wait(0.3), Press(Btn::LT), Wait(0.3), Press(Btn::LT), Wait(1.0), Shot("m7b_map_out"),
            Press(Btn::RT), Wait(0.3), Press(Btn::RT), Wait(0.3), Press(Btn::RT), Wait(0.3), Press(Btn::RT), Wait(1.0), Shot("m7c_map_in"),
            Press(Btn::RB), Wait(1.2), Shot("m8_options"), Press(Btn::B), Wait(1.0), GotoNpc(Npc::Maren), Press(Btn::A), Wait(1.5), Shot("m9_dialogue"), Wait(3.0), Exit,
        ],
        "ui" => vec![
            Wait(3.0), Shot("30_hud"), Press(Btn::Start), Wait(1.0), Shot("31_menu_char"),
            Press(Btn::RB), Wait(1.0), Shot("32_menu_bags"),
            Press(Btn::RB), Wait(1.0), Shot("33_menu_spells"),
            Press(Btn::RB), Wait(1.0), Shot("34_menu_talents"),
            Press(Btn::RB), Wait(1.0), Shot("35_menu_quests"),
            Press(Btn::RB), Wait(1.0), Shot("36_menu_map"),
            Press(Btn::RB), Wait(1.0), Shot("37_menu_options"),
            Press(Btn::B), Wait(1.0), GotoNpc(Npc::Maren), Press(Btn::A), Wait(1.0), Shot("38_dialogue"),
            Press(Btn::A), Wait(1.0), Shot("39_quest_offer"), Press(Btn::A), Wait(1.0), Shot("40_after_accept"),
            Exit,
        ],
        // full early-game quest chain played by the bot
        "quest" => vec![
            Wait(2.0), Log("start"),
            GotoNpc(Npc::Maren), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.6), Shot("60_offer"), Press(Btn::A), Wait(0.6), Log("accepted awakening"),
            Goto(-248.0, 297.5), Wait(0.5), Press(Btn::A), Wait(2.8), Shot("61_shrine"), Log("shrine"),
            GotoNpc(Npc::Maren), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.6), Shot("62_complete"), Press(Btn::A), Wait(0.8), Log("completed awakening"),
            Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.8), Log("accepted report"),
            GotoNpc(Npc::Roderick), Press(Btn::A), Wait(0.8), Shot("63_roderick"), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.8), Log("report done"),
            Press(Btn::A), Wait(0.6), Shot("63b_offer_boars"), Press(Btn::A), Wait(0.8), Log("accepted boars"),
            Goto(-175.0, 298.0), Fight(70.0), Shot("64_after_boars"), Log("after boars"),
            GotoNpc(Npc::Roderick), Press(Btn::A), Wait(0.6), Press(Btn::A), Wait(0.6), Shot("65_reward_choice"), Press(Btn::A), Wait(0.8), Log("boars done"),
            Press(Btn::B), Wait(0.5), Press(Btn::Start), Wait(0.8), Press(Btn::RB), Wait(0.8), Shot("66_bags_after_reward"), Press(Btn::B), Wait(0.5),
            Exit,
        ],
        "boss" => vec![
            Wait(2.0), Level(6), Gear(1), Wait(0.5), Tp(-95.0, 112.0), Wait(1.0), Log("before grubbel"), Shot("70_boss_start"),
            Fight(15.0), Log("boss 15s"), Shot("71_boss_mid"), Fight(15.0), Log("boss 30s"), Shot("72_boss_late"), Fight(30.0), Log("boss 60s"), Shot("73_boss_end"), Fight(30.0), Log("after grubbel"),
            Exit,
        ],
        // the new bosses of the coast and the moor, fought for a while each
        "newbosses" => vec![
            Wait(2.0), Level(17), Gear(3), Wait(0.5), Tp(-704.0, -154.0), Wait(1.0), Log("surf mother"),
            Fight(12.0), Shot("b_surf_1"), Fight(12.0), Shot("b_surf_2"), Fight(16.0), Shot("b_surf_3"), Log("surf mother 40s"),
            Level(30), Gear(3), Tp(611.0, 247.0), Wait(1.0), Log("vael"),
            Fight(12.0), Shot("b_vael_1"), Fight(12.0), Shot("b_vael_2"), Fight(16.0), Shot("b_vael_3"), Log("vael 40s"), Wait(1.0),
            Exit,
        ],
        "vael" => vec![
            Wait(2.0), Level(30), Gear(3), Wait(0.5), Tp(611.0, 249.0), Wait(1.0), Log("vael"),
            Fight(8.0), Shot("v_1"), Fight(8.0), Shot("v_2"), Fight(10.0), Shot("v_3"), Log("vael 26s"), Wait(1.0),
            Exit,
        ],
        "crypt" => vec![
            Wait(2.0), Level(11), Gear(2), Wait(0.5), Tp(2000.0, 100.0), Wait(1.0), Shot("80_crypt_in"), Log("crypt start"),
            Fight(40.0), Shot("81_crypt_fight"), Log("crypt trash"), Tp(2000.0, 30.0), Fight(60.0), Shot("82_vardok"), Log("after vardok"),
            Exit,
        ],
        "mage1" => vec![
            Wait(2.0), Tp(-165.0, 300.0), Wait(1.0), Fight(25.0), Log("mage1"), Shot("95_mage1"), Exit,
        ],
        "combat" => vec![
            Wait(2.0), Level(6), Tp(-165.0, 300.0), Wait(1.5), Shot("50_near_boars"),
            Fight(14.0), Shot("51_fight"), Fight(10.0), Shot("52_fight2"), Log("boars"),
            Tp(-112.0, 140.0), Wait(1.0), Fight(6.0), Shot("53_mudlings"), Fight(10.0), Shot("54_mudlings2"), Log("mudlings"),
            Exit,
        ],
        // the phone's quest tracker with many quests: fold, track another, open the quest log (run as a phone); and
        // the land around Holm in the Ashen Waste
        "hudquests" => vec![
            Wait(3.0), Level(24), Gear(3), Accept(crate::data::quests::Q::Firethorn), Accept(crate::data::quests::Q::PoisonedSpring), Accept(crate::data::quests::Q::RamCaravan), Accept(crate::data::quests::Q::Scarhewer), Wait(0.5),
            Tp(214.0, 224.0), Wait(4.0), Shot("h1_quests"),
            TapUi(UiTarget::Item(crate::touch::TapScope::Tracker, 0)), Wait(1.0), Shot("h2_folded"),
            TapUi(UiTarget::Item(crate::touch::TapScope::Tracker, 0)), Wait(1.0), TapUi(UiTarget::Item(crate::touch::TapScope::Tracker, 3)), Wait(1.0), Shot("h3_tracked"),
            TapUi(UiTarget::Item(crate::touch::TapScope::Tracker, 1)), Wait(1.5), Shot("h4_questlog"), Press(Btn::B), Wait(1.0),
            Tp(250.0, 160.0), Wait(4.0), Shot("h5_land1"), Tp(285.0, 110.0), Wait(4.0), Shot("h6_land2"), Tp(180.0, 150.0), Wait(4.0), Shot("h7_land3"), Wait(3.0), Exit,
        ],
        // the menu under a finger: scroll a list, drag the map, zoom it with its buttons, close with ✕ (run as a phone)
        "touchmenu" => vec![
            Wait(3.0), Level(22), Gear(3), Wait(1.0),
            TapUi(UiTarget::Btn(Btn::Start)), Wait(1.2),
            TapUi(UiTarget::Item(crate::touch::TapScope::MenuTab, 2)), Wait(1.0), Shot("t1_spells"),
            Drag(1, 0.38, 0.78, 0.38, 0.30, 4.0), Wait(0.6), Shot("t2_spells_scrolled"),
            TapUi(UiTarget::Item(crate::touch::TapScope::MenuTab, 6)), Wait(1.0), Shot("t3_map"),
            Drag(1, 0.62, 0.55, 0.40, 0.40, 4.0), Wait(0.6), Shot("t4_map_dragged"),
            TapUi(UiTarget::Btn(Btn::RT)), Wait(0.4), TapUi(UiTarget::Btn(Btn::RT)), Wait(0.8), Shot("t5_map_zoomed"),
            TapUi(UiTarget::Btn(Btn::Y)), Wait(0.8), Shot("t6_map_me"),
            TapUi(UiTarget::Btn(Btn::B)), Wait(1.0), Shot("t7_closed"), Wait(3.0), Exit,
        ],
        // the phone's touch controls (run with EMBERDAWN_PHONE=1 EMBERDAWN_WINDOW=1300x600)
        "touch" => vec![
            Wait(3.0), Shot("70_phone_hud"),
            Drag(1, 0.16, 0.72, 0.16, 0.42, 1.6), Shot("71_walk"),
            Drag(2, 0.62, 0.45, 0.82, 0.45, 0.7), Wait(0.3), Shot("72_turned"),
            Tp(-165.0, 300.0), Wait(1.0), TapUi(UiTarget::Slot(0)), Wait(1.2), TapUi(UiTarget::Slot(1)), Wait(0.6), Shot("73_cast"),
            TapUi(UiTarget::Btn(Btn::LB)), Wait(0.8),
            TapUi(UiTarget::Btn(Btn::Start)), Wait(1.0), Shot("74_menu"),
            TapUi(UiTarget::Item(crate::touch::TapScope::MenuTab, 1)), Wait(0.8), Shot("75_bags"),
            TapUi(UiTarget::Item(crate::touch::TapScope::Menu, 0)), Wait(0.6), Shot("76_bag_select"),
            TapUi(UiTarget::Item(crate::touch::TapScope::MenuTab, 2)), Wait(0.8), Shot("77_spells"),
            TapUi(UiTarget::Btn(Btn::B)), Wait(0.8),
            TapUi(UiTarget::Btn(Btn::Select)), Wait(1.0), Shot("78_map"), TapUi(UiTarget::Btn(Btn::B)), Wait(0.6),
            Tp(-236.0, 284.0), Wait(1.0), GotoNpc(Npc::Maren), Wait(0.5), Shot("79_prompt"), TapUi(UiTarget::Btn(Btn::A)), Wait(1.0), Shot("80_dialogue"),
            TapUi(UiTarget::Item(crate::touch::TapScope::Dialogue, 0)), Wait(1.0), Shot("81_offer"),
            Exit,
        ],
        // every spell of the class, one after another, each seen as it is cast, as it flies and as it lands
        // a dungeon with the party: the gate's dialogue, in, the hall, a fight, a master
        "dungeon" => vec![
            Wait(2.0), Level(16), Gear(3), Wait(0.5), Gate(crate::data::dungeons::DungeonId::Grotto), Wait(1.0), Shot("90_gate"),
            Press(Btn::A), Wait(6.0), Hud(true), Shot("91_inside"), Front(160.0), Wait(0.5), Shot("92_party"),
            Clear(30.0), Shot("93_fight"), Clear(30.0), Shot("94_fight"), Tp(2400.0, 62.0), Wait(3.0), Front(170.0), Wait(0.4), Shot("95_pool"),
            Clear(60.0), Shot("96_boss"), Tp(2342.0, -60.0), Wait(3.0), Front(170.0), Wait(0.4), Shot("97_nerissa_room"), Clear(60.0), Shot("98_nerissa"), Exit,
        ],
        // where the frames are spent: town squares old and new, open land old and new, a hall (with EMBERDAWN_PERF)
        // standing about in the open, fighting a little, to catch hitches that come back every few seconds (EMBERDAWN_PERF)
        "hitch" => vec![
            Wait(4.0), Level(45), Gear(3), Hud(true), Tp(815.0, -985.0), Wait(40.0), Shot("hi_1"), Fight(20.0), Wait(20.0), Tp(-900.0, 300.0), Wait(40.0), Shot("hi_2"), Exit,
        ],
        "perf" => vec![
            Wait(4.0), Level(40), Gear(3), Tp(-248.0, 260.0), Wait(7.0), Shot("pf_1"), Tp(-160.0, 320.0), Wait(7.0), Shot("pf_2"), Tp(-250.0, -800.0), Wait(7.0), Shot("pf_3"),
            Tp(-330.0, -880.0), Wait(7.0), Shot("pf_4"), Tp(250.0, 830.0), Wait(7.0), Shot("pf_5"), Tp(300.0, -900.0), Wait(7.0), Shot("pf_6"), Tp(560.0, 0.0), Wait(7.0), Shot("pf_7"),
            Gate(crate::data::dungeons::DungeonId::CultKeep), Wait(1.0), Press(Btn::A), Wait(10.0), Exit,
        ],
        // the new kinds of quests: a deed at a place, a place held against waves, a named foe hunted, a ride against the
        // clock
        "questkinds" => {
            use crate::data::quests::Q;
            vec![
                Wait(2.0), Level(9), Gear(2), Accept(Q::BorderStones), Accept(Q::Harvest), Accept(Q::IronBristle), Hud(true),
                Tp(-202.0, 174.0), Wait(2.5), Shot("qk1_spot"), Tp(-202.0, 164.0), Wait(1.0), Press(Btn::A), Wait(8.0), Shot("qk2_used"), Log("after use"),
                Tp(-88.0, 276.0), Wait(2.5), Shot("qk6_hunt"), Fight(60.0), Shot("qk7_hunted"), Log("after hunt"),
                Accept(Q::Antidote), Wait(3.0), Shot("qk8_clock"), Tp(-238.0, -3.0), Wait(1.5), Shot("qk9_arrived"), Log("after courier"), Wait(1.0), Exit,
            ]
        }
        // the master's bar, and the masters' tricks: the den mother (her howl, her wolves), the sack man (his great spell)
        "bossbar" => {
            use crate::data::dungeons::DungeonId::*;
            vec![
                Wait(2.0), Level(9), Gear(3), Hud(true), Gate(WolfDen), Wait(1.0), Press(Btn::A), Wait(6.0), ToBoss(2), Wait(1.0),
                Fight(10.0), Shot("bb1"), Fight(12.0), Shot("bb2"), Fight(14.0), Shot("bb3"), Log("den mother"),
                Gate(MillCrypt), Wait(1.0), Press(Btn::A), Wait(6.0), ToBoss(2), Wait(1.0), Fight(12.0), Shot("bb4"), Fight(14.0), Shot("bb5"), Fight(14.0), Shot("bb6"), Log("sack man"), Exit,
            ]
        }
        // two at one screen: the second player joins, steers their companion into the fight, calls its blows, changes it,
        // and leaves
        "coop" => vec![
            Wait(2.0), Level(10), Gear(2), Hud(true), Tp(-150.0, 312.0), Wait(2.0), Coop(true), Wait(3.0), Shot("co1_join"),
            P2Move(0.0, -1.0), Wait(1.5), P2Move(0.0, 0.0), P2Btn(3), Fight(8.0), P2Btn(0), Fight(6.0), Shot("co2_fight"), P2Btn(1), Fight(8.0), Shot("co3_fight"),
            P2Btn(4), Wait(3.0), Shot("co4_swap"), P2Btn(4), Wait(3.0), Shot("co5_swap"), Coop(false), Wait(2.0), Shot("co6_left"), Wait(1.0), Exit,
        ],
        // the new halls: in, a look about, the first master's room and the last's
        "halls" => {
            use crate::data::dungeons::DungeonId::*;
            let mut v = vec![Wait(2.0), Level(30), Gear(3), Wait(0.5), Hud(true)];
            for (k, id) in [WolfDen, MillCrypt, MagmaMaw, GlassPalace, GlacierKeep, CultKeep].into_iter().enumerate() {
                if k == 3 {
                    v.push(Level(40));
                }
                let n = [["h_wolf1", "h_wolf2", "h_wolf3"], ["h_mill1", "h_mill2", "h_mill3"], ["h_magma1", "h_magma2", "h_magma3"], ["h_glass1", "h_glass2", "h_glass3"], ["h_glacier1", "h_glacier2", "h_glacier3"], ["h_cult1", "h_cult2", "h_cult3"]][k];
                v.extend([Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Front(160.0), Wait(0.4), Shot(n[0]), ToBoss(0), Wait(2.5), Front(170.0), Wait(0.4), Shot(n[1]), ToBoss(2), Wait(2.5), Front(170.0), Wait(0.4), Shot(n[2])]);
            }
            v.extend([Wait(1.0), Exit]);
            v
        }
        // the phone's mount button: faint without a steed (a tap says where to get one), then calling it and off again
        "phonemount" => vec![
            Wait(3.0), Shot("m1_faint"), TapUi(UiTarget::Btn(Btn::L3)), Wait(0.4), Shot("m2_hint"),
            Mount, Wait(4.0), Shot("m3_mounted"), Wait(0.5), TapUi(UiTarget::Btn(Btn::L3)), Wait(1.5), Shot("m4_off"), Wait(1.0), Exit,
        ],
        // the minimap inside a dungeon: halls, the way out, the masters
        // Emberdawn: a hall laid out anew, played through twice by the bot without help (EMBERDAWN_CRAWL_LEVEL, _GEAR)
        "crawl" => {
            let lvl: u32 = std::env::var("EMBERDAWN_CRAWL_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
            let gear: u8 = std::env::var("EMBERDAWN_CRAWL_GEAR").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
            // (EMBERDAWN_CRAWL_DUNGEON=mill: the Mühlengruft, the first dungeon of the campaign)
            let id = match std::env::var("EMBERDAWN_CRAWL_DUNGEON").as_deref() {
                Ok("mill") => crate::data::dungeons::DungeonId::MillCrypt,
                _ => crate::data::dungeons::DungeonId::WolfDen,
            };
            vec![
                Wait(2.0), Level(lvl), Gear(gear), Wait(0.5), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Shot("c1_inside"),
                Crawl(25.0), Shot("c2_fight"), Crawl(90.0), Shot("c3_deeper"), Crawl(400.0), Shot("c4_end"), Wait(4.0), Descend(20.0), Wait(5.0), Shot("c4b_depth2"), Crawl(60.0), Shot("c4c_depth2_fight"), Crawl(500.0), Shot("c4d_depth2_end"), Wait(4.0), Gate(crate::data::dungeons::DungeonId::WolfDen), Wait(3.0),
                Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Shot("c5_second_visit"), Crawl(40.0), Shot("c6_second_fight"), Exit,
            ]
        }
        // Emberdawn 2.0: an ember rift out on the meadows, called up and closed by the bot as a player would
        "rift" => {
            let lvl: u32 = std::env::var("EMBERDAWN_CRAWL_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
            vec![
                Wait(2.0), Level(lvl), Gear(2), Wait(0.5), Tp(-200.0, 335.0), Wait(3.0), Shot("r0_meadow"), Rift(25.0), Shot("r1_open"), Rift(30.0), Shot("r2_wave"),
                Rift(300.0), Shot("r3_closed"), Wait(1.0), Exit,
            ]
        }
        // Emberdawn 3.0: a game for two down in a hall: the first player played by the bot, the second left to itself
        // (it follows and fights), both through the first level and into the second
        "coopcrawl" => {
            let id = crate::data::dungeons::DungeonId::WolfDen;
            vec![
                Wait(3.0), Level(8), Gear(2), Wait(0.5), Shot("cc0_two"), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Shot("cc1_inside"), Partner, Crawl(30.0), Shot("cc2_fight"),
                Crawl(500.0), Shot("cc3_end"), Partner, Wait(4.0), Descend(20.0), Wait(5.0), Shot("cc4_depth2"), Partner, Crawl(500.0), Shot("cc5_depth2_end"), Partner, Wait(2.0), Exit,
            ]
        }
        // out of a hall in the middle of a fight, twice (Emberdawn 3.0: leaving a hall not yet cleared must not trip
        // over its foes)
        "leave" => {
            let id = crate::data::dungeons::DungeonId::WolfDen;
            vec![
                Wait(2.0), Level(8), Gear(2), Wait(0.5), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Crawl(50.0), Shot("lv1_fight"),
                Gate(id), Wait(5.0), Shot("lv2_out"), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Crawl(40.0), Gate(id), Wait(5.0), Exit,
            ]
        }
        // in and straight out again (Emberdawn 2.0: the world waking up after a hall must not trip over anything)
        "inout" => {
            let id = crate::data::dungeons::DungeonId::WolfDen;
            vec![
                Wait(2.0), Level(6), Gear(1), Wait(0.5), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Shot("io1_in"), Crawl(20.0),
                Gate(id), Wait(5.0), Shot("io2_out"), Gate(id), Wait(1.0), Press(Btn::A), Wait(6.0), Gate(id), Wait(5.0), Exit,
            ]
        }
        // Emberdawn 2.0: runes turned in the spell book, the day's bounties at the guild
        "runes" => vec![
            Wait(2.0), Level(22), Gear(3), Wait(0.5), Spellbook, Wait(1.2), Press(Btn::Down), Wait(0.6), Shot("ru0_book"),
            Press(Btn::X), Wait(0.6), Shot("ru1_ember"), Press(Btn::X), Wait(0.6), Shot("ru2_storm"), Press(Btn::X), Wait(0.6), Shot("ru3_echo"), Press(Btn::B), Wait(1.0),
            GotoNpc(Npc::Odila), Press(Btn::A), Wait(1.0), Shot("ru4_guild"), DialogueView(crate::npc::DView::Bounties), Wait(1.0), Shot("ru5_bounties"), Wait(0.5), Exit,
        ],
        "dungeonmap" => vec![
            Wait(2.0), Level(16), Gear(3), Wait(0.5), Gate(crate::data::dungeons::DungeonId::Veil), Wait(1.0), Press(Btn::A), Wait(6.0), Shot("dm1"),
            Tp(3600.0, 44.0), Wait(3.0), Shot("dm2"), Wait(1.0), Exit,
        ],
        // the town alive: townsfolk on their rounds, the people at their work, a word in passing
        "townlife" => vec![
            Wait(2.0), Tp(-238.0, 238.0), Wait(3.0), Look(30.0), Wait(0.5), Shot("tl_1"), Wait(4.0), Shot("tl_2"), Look(200.0), Wait(4.0), Shot("tl_3"),
            Goto(-270.0, 246.0), Wait(1.0), Shot("tl_4"), Goto(-248.0, 225.0), Wait(1.0), Shot("tl_5"), Wait(1.0), Exit,
        ],
        // the shaman's totems: ember, earth and healing water, side by side
        "totems" => {
            use crate::data::abilities::Ab;
            vec![
                Wait(2.0), Level(30), Tp(-150.0, 160.0), Wait(1.5), Look(200.0), Wait(0.5), Cast(Ab::SearingTotem), Wait(1.6), Tp(-147.0, 160.0), Wait(0.5),
                Cast(Ab::EarthbindTotem), Wait(1.6), Tp(-144.0, 160.0), Wait(0.5), Cast(Ab::HealingStreamTotem), Wait(1.6), Tp(-147.0, 166.0), Wait(1.5), Front(60.0), Wait(0.8), Shot("t_1"), Wait(4.0), Exit,
            ]
        }
        // the druid's shapes: the bear, the wolf, and back again
        "shapes" => {
            use crate::data::abilities::Ab;
            vec![
                Wait(2.0), Level(30), Tp(-150.0, 160.0), Wait(1.5), Look(200.0), Wait(0.5), Dummy(2.4), Wait(1.5),
                // (by the bar shown: in an animal's shape that animal's, as a player presses it)
                Use(Ab::Maul), Wait(2.0), Front(60.0), Wait(0.5), Shot("f_bear"), Use(Ab::Shred), Wait(2.0), Front(60.0), Wait(0.5), Shot("f_wolf"),
                Use(Ab::Regrowth), Wait(3.0), Front(60.0), Wait(0.5), Shot("f_back"), Wait(1.0), Exit,
            ]
        }
        // the new lands: each new town from above and from its square, a camp of each, and the map
        "newlands" => {
            let mut v = vec![Wait(2.0), Level(35)];
            for (i, (tx, tz, cx, cz)) in [(-250.0f32, -820.0f32, -380.0f32, -860.0f32), (250.0, -800.0, 420.0, -890.0), (-250.0, 810.0, -410.0, 870.0), (250.0, 820.0, 410.0, 890.0)].into_iter().enumerate() {
                v.extend([Tp(tx + 4.0, tz + 4.0), Wait(3.0), Aerial(tx, tz, 110.0, 90.0), Wait(1.0)]);
                v.push(Shot(Box::leak(format!("n_{i}_air").into_boxed_str())));
                v.extend([Aerial(0.0, 0.0, 0.0, 0.0), Wait(0.3), Look(30.0), Wait(0.8)]);
                v.push(Shot(Box::leak(format!("n_{i}_town").into_boxed_str())));
                v.extend([Tp(cx + 20.0, cz + 20.0), Wait(3.0), Look(225.0), Wait(0.8)]);
                v.push(Shot(Box::leak(format!("n_{i}_camp").into_boxed_str())));
            }
            v.extend([Press(Btn::Select), Wait(1.5), Shot("n_map"), Wait(1.0), Exit]);
            v
        }
        // the circles of the quest areas: on the minimap near the town, and on the map
        "questareas" => vec![
            Wait(2.0), Level(5), Accept(crate::data::quests::Q::BristlePlague), Accept(crate::data::quests::Q::SunBlooms), Accept(crate::data::quests::Q::WolfPlague),
            Accept(crate::data::quests::Q::Mudlings), Accept(crate::data::quests::Q::StolenSeed), Tp(-215.0, 225.0), Wait(2.0), Shot("qa1_minimap"),
            Tp(-160.0, 170.0), Wait(2.0), Shot("qa2_minimap"), Press(Btn::Select), Wait(1.2), Shot("qa3_map"), Wait(1.0), Exit,
        ],
        // crafting: the spots in the world, the crafting page, making something
        "craft" => vec![
            Wait(3.0), Tp(-150.0, 232.0), Wait(2.5), Front(20.0), Wait(0.4), Shot("k1_herbs"), Tp(-320.0, 224.0), Wait(2.5), Front(20.0), Wait(0.4), Shot("k2_ore"),
            Tp(-200.0, 154.0), Wait(2.5), Front(20.0), Wait(0.4), Shot("k3_wood"),
            Mats(60), Press(Btn::Start), Wait(1.0), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(1.0),
            Shot("k4_menu"), Press(Btn::A), Wait(1.0), Shot("k5_made"), Exit,
        ],
        // the castle: the courtyard, the knights' hall, the library, the throne room
        "castle" => vec![
            Wait(2.0), Level(28), Gear(3), Wait(0.5), Gate(crate::data::dungeons::DungeonId::Veil), Wait(1.0),
            Press(Btn::A), Wait(6.0), Shot("c1_gate"), Tp(3600.0, 110.0), Wait(3.0), Front(160.0), Wait(0.4), Shot("c2_courtyard"),
            Tp(3600.0, 44.0), Wait(3.0), Front(150.0), Wait(0.4), Shot("c3_hall"), Tp(3684.0, -66.0), Wait(3.0), Front(160.0), Wait(0.4), Shot("c4_library"),
            Tp(3680.0, -214.0), Wait(3.0), Front(170.0), Wait(0.4), Shot("c5_throne"), Exit,
        ],
        // every beast of the stables under the rider: standing, and at a run
        "mounts" => {
            let mut v = vec![Wait(3.0), Level(40), Gear(3), Tp(-226.0, 246.0), Wait(1.0), Mount, Wait(3.0)];
            for m in crate::data::mounts::MOUNTS {
                let n = if m.id.is_empty() { "glutross" } else { m.id };
                v.extend([Steed(m.id), Wait(1.6), Front(90.0), Wait(0.5), Shot(Box::leak(format!("mt_{n}_side").into_boxed_str())), Front(35.0), Wait(0.4), Shot(Box::leak(format!("mt_{n}_front").into_boxed_str()))]);
            }
            v.extend([Steed("glutdrache"), RunDir(1.0, 0.0), Wait(1.5), Front(90.0), Wait(0.1), Shot("mt_run_dragon"), Steed("nachtweberin"), Wait(1.2), Front(90.0), Wait(0.1), Shot("mt_run_spider"), Steed("reifwolf"), Wait(1.2), Front(90.0), Wait(0.1), Shot("mt_run_wolf"), RunDir(0.0, 0.0), Wait(0.5), Exit]);
            v
        }
        // the stable's page in the menu: the Jungdrache saddled there, and called
        "mountmenu" => vec![
            Wait(3.0), Level(45), Steed("reifwolf"), Steed("glutdrache"), Steed(""), Tp(-226.0, 246.0), Wait(1.0),
            Press(Btn::Start), Wait(0.8), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.3), Press(Btn::RB), Wait(0.8), Shot("mm1_page"),
            Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.5),
            Press(Btn::A), Wait(0.8), Shot("mm2_saddled"), Press(Btn::B), Wait(0.8), Press(Btn::L3), Wait(3.0), Front(70.0), Wait(0.5), Shot("mm3_riding"), Exit,
        ],
        // the coachman's stable: the list, a beast too dear, one bought, one saddled
        "stable" => vec![
            Wait(3.0), Level(24), Purse(350_000), Mount, Wait(0.3), Press(Btn::L3), Wait(1.0), GotoNpc(Npc::JorinHerdmoor), Press(Btn::A), Wait(1.0), Shot("st1_root"),
            Press(Btn::Down), Wait(0.3), Press(Btn::Down), Wait(0.3), Press(Btn::A), Wait(0.8), Shot("st2_stable"),
            Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.6), Shot("st3_wolf"),
            Press(Btn::A), Wait(0.8), Shot("st4_bought"), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.2), Press(Btn::Down), Wait(0.6), Shot("st5a_dragon"), Press(Btn::A), Wait(0.6), Shot("st5_dear"),
            Press(Btn::B), Wait(0.3), Press(Btn::B), Wait(0.8), Press(Btn::L3), Wait(2.5), Front(60.0), Wait(0.5), Shot("st6_riding"), Wait(0.5), Exit,
        ],
        // the steed: standing, from the side, before and behind; at a gallop and at a walk
        "horse" => vec![
            Wait(3.0), Tp(-226.0, 246.0), Wait(1.0), Mount, Wait(2.4), Hud(false),
            Front(90.0), Wait(0.6), Shot("80_side"), Front(35.0), Wait(0.3), Shot("81_front"), Front(200.0), Wait(0.3), Shot("82_back"),
            Front(-30.0), Wait(0.3), Shot("83_rider"),
            RunDir(1.0, 0.0), Wait(1.6), Front(90.0), Wait(0.1), Shot("84_gallop_a"), Wait(0.12), Shot("85_gallop_b"), Wait(0.12), Shot("86_gallop_c"),
            RunDir(0.3, 0.0), Wait(1.2), Front(90.0), Wait(0.1), Shot("87_walk_a"), Wait(0.25), Shot("88_walk_b"),
            RunDir(0.0, 0.0), Wait(1.0), Exit,
        ],
        // dying, and getting up again at the graveyard
        "revive" => vec![
            Wait(3.0), Front(30.0), Wait(0.5), Die, Wait(3.0), Shot("70_fallen"), Press(Btn::A), Wait(1.4), Front(30.0), Shot("71_rising"),
            Wait(1.2), Shot("72_rising_more"), Wait(3.0), Front(30.0), Wait(0.3), Shot("73_standing"), Exit,
        ],
        // every spell of the class cast once at a still target in town: none may cost the hero life
        "selfcheck" => {
            use crate::data::abilities::{Ab, TargetMode, MELEE_RANGE};
            let mut v = vec![Wait(2.0), Level(30), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5), Dummy(12.0), Wait(1.5)];
            for ab in class_spells() {
                let d = crate::data::abilities::def(ab);
                // (from where a player would use it: in reach of a blow or a burst, past a charge's least distance, or
                // at a spell's distance; then what it did, besides costing the hero no life and leaving no cast hanging)
                let near = match (ab, d.target) {
                    (Ab::Charge | Ab::FeralCharge, _) => 14.0,
                    (_, TargetMode::AroundSelf) => 2.5,
                    (_, TargetMode::Enemy) if d.range <= MELEE_RANGE + 0.01 => 2.5,
                    _ => 12.0,
                };
                v.extend([Near(near), Wait(0.4), Use(ab), Wait(d.cast.max(d.channel) + 1.8), Effect(ab), Wait(0.3)]);
            }
            v.push(Exit);
            v
        }
        // the druid's shapes, as a player goes through them: into the bear and all of its bar, the way back, a heal,
        // the wolf and its bar, the bear again from the wolf, a spell from the bear's shape (back to one's own
        // first), then a steed and death, both of which end a shape
        "forms" => {
            use crate::data::abilities::Ab::*;
            let mut v = vec![Wait(2.0), Level(30), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5), Dummy(12.0), Wait(1.5), FormIs(0), Shot("fo_own")];
            let test = |v: &mut Vec<Step>, ab, wait: f32| v.extend([Use(ab), Wait(wait), Effect(ab)]);
            v.extend([Near(2.5), Wait(0.4)]);
            test(&mut v, Maul, 1.8);
            v.extend([FormIs(1), Wait(0.3), Shot("fo_bear")]);
            test(&mut v, Swipe, 1.6);
            test(&mut v, Growl, 1.0);
            test(&mut v, FrenziedRegeneration, 2.0);
            test(&mut v, Barkskin, 1.0);
            v.extend([FormIs(1), Near(14.0), Wait(0.4)]);
            test(&mut v, FeralCharge, 1.8);
            v.push(FormIs(1));
            test(&mut v, LeaveForm, 1.0);
            v.push(FormIs(0));
            test(&mut v, Regrowth, 3.0);
            v.extend([FormIs(0), Near(2.5), Wait(0.4)]);
            test(&mut v, Shred, 1.8);
            v.extend([FormIs(2), Wait(0.3), Shot("fo_wolf")]);
            test(&mut v, Dash, 1.0);
            test(&mut v, FerociousBite, 1.6);
            test(&mut v, FrenziedRegeneration, 1.6);
            v.push(FormIs(2));
            test(&mut v, Maul, 1.6);
            v.extend([FormIs(1), Near(12.0), Wait(0.4)]);
            test(&mut v, Wrath, 3.2);
            v.extend([FormIs(0), Near(2.5), Wait(0.4)]);
            test(&mut v, Maul, 1.8);
            // (away from the foe, out of the fight, and up on the steed: the bear is left)
            // (once the fight is over, by the game's clock: no steed is called in a fight)
            v.extend([FormIs(1), Near(24.0), Calm, Mount, Wait(4.0), FormIs(0), Shot("fo_mounted")]);
            v.extend([Press(Btn::L3), Wait(1.0), Near(2.5), Wait(0.4)]);
            test(&mut v, Shred, 1.8);
            v.extend([FormIs(2), Die, Wait(1.5), FormIs(0), Shot("fo_dead"), Exit]);
            v
        }
        "spells" => {
            use crate::data::abilities::Ab;
            let class = std::env::var("EMBERDAWN_CLASS").unwrap_or_default();
            let only = std::env::var("EMBERDAWN_SPELLS").ok();
            let list: Vec<Ab> = match class.as_str() {
                "mage" => vec![Ab::Fireball, Ab::Frostbolt, Ab::FireBlast, Ab::Polymorph, Ab::ArcaneMissiles, Ab::Evocation, Ab::FrostNova, Ab::Blink, Ab::Flamestrike, Ab::Meteor, Ab::IceBarrier, Ab::Pyroblast, Ab::ConeOfCold, Ab::ArcaneExplosion],
                "ranger" => vec![Ab::AimedShot, Ab::QuickShot, Ab::SerpentSting, Ab::KillShot, Ab::EntanglingRoots, Ab::MultiShot, Ab::Disengage, Ab::SpiritWolf, Ab::Rejuvenation, Ab::WildStorm, Ab::ThornVolley, Ab::PiercingShot, Ab::BestialWrath, Ab::ExplosiveTrap],
                "warrior" | "" => vec![Ab::HeroicStrike, Ab::Charge, Ab::Cleave, Ab::ThunderClap, Ab::Enrage, Ab::Whirlwind, Ab::ShieldWall, Ab::Execute, Ab::HeroicLeap, Ab::EmberWrath, Ab::MortalStrike, Ab::Bloodthirst, Ab::ShieldSlam],
                _ => class_spells(),
            };
            let far = std::env::var("EMBERDAWN_FAR").is_ok();
            let mut v = if far { vec![Wait(2.0), Level(20), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5), Dummy(17.0), Wait(1.5)] } else { vec![Wait(2.0), Level(20), Tp(-172.0, 300.0), Wait(2.0)] };
            for ab in list {
                let name = format!("{ab:?}").to_lowercase();
                if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) {
                    continue;
                }
                let n = |k: u32| -> &'static str { Box::leak(format!("s_{name}_{k}").into_boxed_str()) };
                let ct = crate::data::abilities::def(ab).cast.max(crate::data::abilities::def(ab).channel);
                if far {
                    v.extend([Cast(ab), Wait(0.3 + ct * 0.6), Shot(n(1)), Wait(ct * 0.4 + 0.12), Shot(n(2)), Wait(0.2), Shot(n(3)), Wait(0.35), Shot(n(4)), Wait(1.4)]);
                } else {
                    v.extend([Cast(ab), Wait(0.3 + ct * 0.6), Shot(n(1)), Wait(ct * 0.4 + 0.25), Shot(n(2)), Wait(0.45), Shot(n(3)), Wait(1.4)]);
                }
            }
            v.push(Exit);
            v
        }
        // every ability of the class (EMBERDAWN_CLASS; EMBERDAWN_SPELLS narrows it), the way it looks: used as a player
        // would, on a still target in an open meadow, seen from behind the hero; six frames each, by a clock that goes
        // on by the same step every frame (see `setup`), so that a sheet of them can be laid beside an earlier one
        // the blows, shots and staff's bolts between spells, with no mana left: from afar and up close
        "autoattack" => vec![
            Wait(2.0), Level(20), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5), Dummy(12.0), Wait(1.5),
            Near(12.0), Wait(0.6), Engage, Shot("aa_f1"), Shot("aa_f2"), Shot("aa_f3"), Shot("aa_f4"), Shot("aa_f5"), Shot("aa_f6"),
            Wait(0.5), Shot("aa_far"), AutoDealt("aus 12 m"),
            Near(2.5), Wait(0.6), Engage, Wait(1.0), Shot("aa_near"), AutoDealt("aus 2,5 m"),
            Exit,
        ],
        "fxsheet" => {
            use crate::data::abilities::{Ab, TargetMode, MELEE_RANGE};
            let only = std::env::var("EMBERDAWN_SPELLS").ok();
            let mut v = vec![Wait(1.0), Level(40), Tp(-210.0, 300.0), Wait(1.5), Look(200.0), Wait(0.3), Dummy(12.0), Wait(0.8)];
            for (i, ab) in class_spells().into_iter().enumerate() {
                let name = format!("{ab:?}").to_lowercase();
                if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) {
                    continue;
                }
                let d = crate::data::abilities::def(ab);
                let near = match (ab, d.target) {
                    (Ab::Charge | Ab::FeralCharge | Ab::Pounce | Ab::BladeRush, _) => 13.0,
                    (_, TargetMode::AroundSelf) => 2.5,
                    (_, TargetMode::Enemy) if d.range <= MELEE_RANGE + 0.01 => 2.5,
                    _ => 12.0,
                };
                let ct = d.cast.max(d.channel);
                let n = move |k: u32| -> &'static str { Box::leak(format!("f{i:02}_{name}_{k}").into_boxed_str()) };
                // (one frame in the middle of its cast or channel, or just after it went out; the rest from when it was let go)
                v.extend([Near(near), Wait(0.3), Use(ab), Wait(ct * 0.5 + 0.1), Shot(n(1)), Released, Wait(0.1), Shot(n(2)), Wait(0.2), Shot(n(3))]);
                v.extend([Wait(0.3), Shot(n(4)), Wait(0.45), Shot(n(5)), Wait(0.9), Shot(n(6)), Wait(0.3)]);
            }
            v.push(Exit);
            v
        }
        // the fixes of 9.5: over the troll bridge, into a harvest wagon (it must stop the hero), the dryads, and
        // moving things caught frame by frame (a town gate swinging open, bats leaving their grotto, eyes in a den)
        "fixes95" => {
            use crate::data::dungeons::{def, DungeonId};
            use crate::data::quests::Q;
            let (a, b, _) = crate::world::layout::TROLL_DECK;
            let dir = (b - a).normalize();
            let (s0, s1) = (a - dir * 6.0, b + dir * 6.0);
            let along = (-dir.x).atan2(-dir.y).to_degrees();
            let mut v = vec![Wait(2.0), Level(38), Gear(2)];
            v.extend([Tp(s0.x, s0.y), Wait(5.0), Look(along), Wait(0.8), Shot("b1_bridge_start"), Where("before the bridge")]);
            let mid = (a + b) * 0.5;
            v.extend([Goto(mid.x, mid.y), Look(along), Wait(0.5), Shot("b2_bridge_mid"), Where("middle of the bridge")]);
            v.extend([Goto(s1.x, s1.y), Wait(0.5), Where("past the bridge")]);
            // (down in the gully, walking along the stream into the bridge: the rail must stop the hero)
            let g = mid + dir.perp() * 7.0;
            v.extend([Tp(g.x, g.y), Wait(1.5), Where("in the gully"), Goto(mid.x, mid.y), Where("gully toward the bridge"), Shot("b3_gully")]);
            // (the harvest wagon of Erntezeit stands while its quest is open)
            v.extend([Accept(Q::Harvest), Tp(-132.0, 310.0), Wait(4.0), Look(180.0), Wait(0.5), Shot("w1_wagon"), Goto(-132.0, 334.0), Where("walked at the wagon"), Shot("w2_after")]);
            // (a town gate opening, frame by frame, seen from the side by a camera that stands still)
            let plans = crate::world::town_plan::plans();
            // (a gate that faces north or south: the still camera stands out before it and looks at its face)
            let gt = plans[0].gates.iter().find(|g| g.out.y.abs() > 0.9).unwrap_or(&plans[0].gates[0]);
            let (p0, o) = (gt.pos + gt.out * 12.0 + gt.out.perp() * 2.5, gt.out);
            v.extend([Tp(p0.x, p0.y), Wait(5.0), Aerial(gt.pos.x, gt.pos.y, 4.0, o.y.signum() * 13.0), Wait(1.0), Shot("m_gate_0"), RunDir(-o.x, -o.y)]);
            for k in 1..8 {
                v.extend([Wait(0.3), Shot(Box::leak(format!("m_gate_{k}").into_boxed_str()))]);
            }
            v.extend([RunDir(0.0, 0.0), Aerial(0.0, 0.0, 0.0, 0.0)]);
            for (id, tag, h, back) in [(DungeonId::BatGrotto, "bats", 4.0, -15.0), (DungeonId::WolfDen, "wolf", 1.8, -7.5), (DungeonId::WebMaw, "web", 3.4, -10.0)] {
                let e = def(id).entrance;
                v.extend([Tp(e.x - 6.0, e.y - 9.0), Wait(5.0), Aerial(e.x, e.y + 1.5, h, back), Wait(1.0)]);
                for k in 0..6 {
                    v.extend([Wait(0.35), Shot(Box::leak(format!("m_{tag}_{k}").into_boxed_str()))]);
                }
                v.push(Aerial(0.0, 0.0, 0.0, 0.0));
            }
            v.push(Exit);
            v
        }
        // standing still a few minutes (with EMBERDAWN_TEST_BLIND: the camera going blind and being started afresh)
        // the ways of mastery (EMBERDAWN_CLASS): at the highest level, the endgame done, the choice at the guild with
        // both ways shown; the first way taken, its tree spent and shown, its three abilities used on a target (judged
        // as in the self-check: SELFCHECK lines); then a change to the other way (paid for) and the same again
        "specs" => {
            use crate::data::abilities::{TargetMode, MELEE_RANGE};
            let class = match std::env::var("EMBERDAWN_CLASS").unwrap_or_default().as_str() {
                "mage" => Class::Mage,
                "ranger" => Class::Ranger,
                "shaman" => Class::Shaman,
                "druid" => Class::Druid,
                "necromancer" => Class::Necromancer,
                _ => Class::Warrior,
            };
            let mut v = vec![Wait(2.0), Level(40), Endgame, Purse(200_000), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5), TalentSpec, Wait(2.0), Shot("sp_preview"), Press(Btn::B), Wait(1.0)];
            for (i, way) in crate::data::specs::of_class(class).into_iter().enumerate() {
                let tag = |s: String| -> &'static str { Box::leak(format!("sp{i}_{s}").into_boxed_str()) };
                v.extend([SpecScreen(i as u8), Wait(2.5), Shot(tag("choice".into())), Press(Btn::A), Wait(1.2)]);
                if i == 1 {
                    // (a change asks first, and costs)
                    v.extend([Shot(tag("confirm".into())), Press(Btn::A), Wait(1.2)]);
                }
                v.extend([Shot(tag("chosen".into())), Press(Btn::B), Wait(1.0), SpecLearn, TalentSpec, Wait(2.0), Shot(tag("tree".into())), Press(Btn::Down), Wait(0.4), Press(Btn::Down), Wait(0.4), Press(Btn::Right), Wait(1.0), Shot(tag("tree_sel".into())), Press(Btn::B), Wait(1.0), Dummy(12.0), Wait(1.5)]);
                for ab in way.def().skills {
                    let d = crate::data::abilities::def(ab);
                    let near = match d.target {
                        TargetMode::AroundSelf => 2.5,
                        TargetMode::Enemy if d.range <= MELEE_RANGE + 0.01 => 2.5,
                        _ => 12.0,
                    };
                    v.extend([Near(near), Wait(0.4), Use(ab), Wait(d.cast.max(d.channel) + 0.6), Shot(tag(format!("{ab:?}"))), Wait(1.4), Effect(ab), Wait(0.3)]);
                }
            }
            v.push(Exit);
            v
        }
        // the paths of ascent (EMBERDAWN_CLASS; EMBERDAWN_ASCENT=1: only the second): at the highest level with a way of
        // mastery taken, the choice at the guild, the path taken and its tree spent and shown, its three spells cast
        // at a pack of foes (judged as in the self-check)
        "ascents" => {
            use crate::data::abilities::{TargetMode, MELEE_RANGE};
            let class = match std::env::var("EMBERDAWN_CLASS").unwrap_or_default().as_str() {
                "mage" => Class::Mage,
                "ranger" => Class::Ranger,
                "shaman" => Class::Shaman,
                "druid" => Class::Druid,
                "necromancer" => Class::Necromancer,
                _ => Class::Warrior,
            };
            let only = std::env::var("EMBERDAWN_ASCENT").ok().and_then(|s| s.parse::<usize>().ok());
            let mut v = vec![Wait(2.0), Level(50), Endgame, Spec(0), SpecLearn, Purse(400_000), Tp(-262.0, 236.0), Wait(1.5), Look(200.0), Wait(0.5)];
            for (i, way) in crate::data::ascents::of_class(class).into_iter().enumerate() {
                if only.is_some_and(|o| o != i) {
                    continue;
                }
                let tag = |s: String| -> &'static str { Box::leak(format!("as{i}_{s}").into_boxed_str()) };
                v.extend([AscScreen(i as u8), Wait(2.5), Shot(tag("choice".into())), Press(Btn::B), Wait(1.0), Ascent(i as u8), TalentAsc, Wait(2.0), Shot(tag("tree".into())), Press(Btn::B), Wait(1.0), Dummy(12.0), Wait(1.5)]);
                for ab in way.def().skills {
                    let d = crate::data::abilities::def(ab);
                    let near = match d.target {
                        TargetMode::AroundSelf => 3.0,
                        TargetMode::Enemy if d.range <= MELEE_RANGE + 0.01 => 2.5,
                        TargetMode::Caster => 7.0,
                        _ => 12.0,
                    };
                    v.extend([Near(near), Wait(0.4), Use(ab), Wait(d.cast.max(d.channel) + 0.7), Shot(tag(format!("{ab:?}"))), Wait(0.9), Shot(tag(format!("{ab:?}_b"))), Wait(1.0), Effect(ab), Wait(0.3)]);
                }
            }
            v.push(Exit);
            v
        }
        "idle" => vec![Wait(3.0), Shot("i0"), Wait(70.0), Shot("i1"), Wait(70.0), Shot("i2"), Wait(90.0), Shot("i3"), Exit],
        // the camera among trees: the hero by a crown, looked at from eight sides (the camera should stay back, the
        // leaves between it and the hero drawn away)
        "treecam" => {
            let mut v = vec![Wait(2.0), Level(10)];
            for (x, z) in [(-60.0f32, -230.0f32), (-150.0, -300.0)] {
                v.extend([Tp(x, z), Wait(5.0)]);
                for k in 0..8 {
                    v.extend([Look(k as f32 * 45.0), Wait(1.2), Shot(Box::leak(format!("tc_{}_{k}", x.abs() as i32).into_boxed_str()))]);
                }
            }
            v.push(Exit);
            v
        }
        // the gates: seen shut from the road, opening as the hero walks up, open as they pass, shut again behind
        "gates" => {
            let mut v = vec![Wait(2.0)];
            let plans = crate::world::town_plan::plans();
            for (n, (ti, gi)) in [(0usize, 0usize), (0, 1), (2, 0), (9, 0)].into_iter().enumerate() {
                let Some(g) = plans[ti].gates.get(gi) else { continue };
                let (p, o) = (g.pos, g.out);
                // (the camera stands at +(sin yaw, cos yaw) from the hero: to look along `d`, yaw = atan2(-d.x, -d.y))
                let into = o.x.atan2(o.y).to_degrees();
                let out = (-o.x).atan2(-o.y).to_degrees();
                let a = p + o * 18.0;
                let b = p + o * 3.0;
                let c = p - o * 6.0;
                let d = p - o * 20.0;
                let name = |k: &str| -> &'static str { Box::leak(format!("g{n}_{k}").into_boxed_str()) };
                v.extend([Tp(a.x, a.y), Wait(6.0), Look(into), Wait(1.0), Shot(name("a_shut"))]);
                v.extend([Goto(b.x, b.y), Look(into), Wait(0.6), Shot(name("b_opening")), Wait(1.5), Shot(name("c_open"))]);
                v.extend([Goto(c.x, c.y), Look(out), Wait(0.8), Shot(name("d_through"))]);
                v.extend([Goto(d.x, d.y), Look(out), Wait(4.0), Shot(name("e_shut_behind"))]);
            }
            v.push(Exit);
            v
        }
        // the dungeons' gates: each from the road before it (16 m out, at the hero's eye), from further off (its
        // outline against the land), from a little above the land before it (over any rise between), and from above;
        // `EMBERDAWN_GATES=3,7` picks some by their place in the list
        "dgates" => {
            let pick: Vec<usize> = std::env::var("EMBERDAWN_GATES").unwrap_or_default().split(',').filter_map(|s| s.trim().parse().ok()).collect();
            let mut v = vec![Wait(2.0), Level(40)];
            for (i, d) in crate::data::dungeons::DUNGEONS.iter().enumerate() {
                if !pick.is_empty() && !pick.contains(&i) {
                    continue;
                }
                let e = d.entrance;
                let name = |k: &str| -> &'static str { Box::leak(format!("dg{i:02}_{k}").into_boxed_str()) };
                // (the gates face -z: the camera, behind the hero at +(sin yaw, cos yaw), looks along +z at yaw 180°)
                let near = e + Vec2::new(0.0, -16.0);
                v.extend([Tp(near.x, near.y), Wait(5.5), Look(180.0), Wait(1.0), Shot(name("a_near"))]);
                v.extend([Aerial(e.x, e.y, 9.0, -42.0), Wait(1.0), Shot(name("b_far"))]);
                v.extend([Aerial(e.x, e.y + 5.0, 6.0, -25.0), Wait(1.0), Shot(name("d_close"))]);
                v.extend([Aerial(e.x, e.y, 26.0, -30.0), Wait(1.0), Shot(name("c_air")), Aerial(0.0, 0.0, 0.0, 0.0), Wait(0.2)]);
            }
            v.extend([Wait(1.0), Exit]);
            v
        }
        // the houses of each town, looked at from the middle of it four ways
        "towns" => {
            let mut v = vec![Wait(2.0)];
            for (i, plan) in crate::world::town_plan::plans().iter().enumerate() {
                let c = plan.centre;
                v.extend([Tp(c.x + 4.0, c.y + 4.0), Wait(7.0), Aerial(c.x, c.y, 120.0, 95.0), Wait(1.0)]);
                v.push(Shot(Box::leak(format!("t_{i}_air").into_boxed_str())));
                v.extend([Aerial(0.0, 0.0, 0.0, 0.0), Wait(0.3)]);
                for (k, yaw) in [0.0f32, 120.0, 240.0].into_iter().enumerate() {
                    let name: &'static str = Box::leak(format!("t_{i}_{k}").into_boxed_str());
                    v.extend([Look(yaw), Wait(0.8), Shot(name)]);
                }
            }
            v.extend([Wait(1.0), Exit]);
            v
        }
        // the Splitterlande: each land from the air over its town, then on the ground at its landmarks
        "splitter" => {
            let mut v = vec![Wait(2.0), Level(50)];
            let lands: [(&str, Vec2, &[(f32, f32, f32)]); 8] = [
                ("sky", Vec2::new(778.0, -716.0), &[(900.0, -660.0, 30.0), (866.0, -846.0, 160.0), (940.0, -600.0, 60.0), (840.0, -980.0, 200.0)]),
                ("primal", Vec2::new(778.0, 712.0), &[(860.0, 700.0, 60.0), (700.0, 880.0, 200.0), (900.0, 935.0, 30.0), (950.0, 600.0, 120.0)]),
                ("spore", Vec2::new(-778.0, 712.0), &[(-840.0, 760.0, 240.0), (-700.0, 880.0, 30.0), (-950.0, 940.0, 90.0), (-700.0, 600.0, 160.0)]),
                ("crystal", Vec2::new(-778.0, -716.0), &[(-880.0, -800.0, 260.0), (-700.0, -905.0, 30.0), (-870.0, -900.0, 220.0), (-700.0, -600.0, 0.0)]),
                ("astral", Vec2::new(905.0, 20.0), &[(870.0, -170.0, 100.0), (850.0, 195.0, 30.0), (1010.0, -290.0, 200.0), (720.0, -10.0, 90.0)]),
                ("tide", Vec2::new(-878.0, -58.0), &[(-950.0, -110.0, 250.0), (-830.0, 40.0, 240.0), (-960.0, 90.0, 290.0), (-780.0, -146.0, 270.0)]),
                ("titan", Vec2::new(-895.0, -282.0), &[(-940.0, -230.0, 260.0), (-860.0, -330.0, 180.0), (-945.0, -360.0, 240.0), (-905.0, -180.0, 0.0)]),
                ("dusk", Vec2::new(-895.0, 272.0), &[(-930.0, 205.0, 270.0), (-900.0, 345.0, 250.0), (-985.0, 200.0, 300.0), (-850.0, 330.0, 160.0)]),
            ];
            // `EMBERDAWN_LANDS=sky,astral` for only some of them
            let only = std::env::var("EMBERDAWN_LANDS").ok();
            for (name, hub, spots) in lands {
                if only.as_deref().is_some_and(|o| !o.split(',').any(|x| x.trim() == name)) {
                    continue;
                }
                v.extend([Tp(hub.x + 4.0, hub.y + 4.0), Wait(6.0), Aerial(hub.x, hub.y, 160.0, 110.0), Wait(1.5)]);
                v.push(Shot(Box::leak(format!("s_{name}_air").into_boxed_str())));
                v.extend([Aerial(0.0, 0.0, 0.0, 0.0), Wait(0.3), Look(45.0), Wait(1.0)]);
                v.push(Shot(Box::leak(format!("s_{name}_town").into_boxed_str())));
                for (k, (x, z, yaw)) in spots.iter().enumerate() {
                    v.extend([Tp(*x, *z), Wait(4.0), Look(*yaw), Wait(1.0)]);
                    v.push(Shot(Box::leak(format!("s_{name}_{k}").into_boxed_str())));
                }
            }
            v.extend([Press(Btn::Select), Wait(1.5), Shot("s_map"), Wait(1.0), Exit]);
            v
        }
        // the storm coast and the shadow moor
        "newzones" => vec![
            Wait(2.0), Tp(-560.0, 40.0), Wait(3.0), Look(90.0), Wait(0.8), Shot("n_coast_hub"), Look(270.0), Wait(0.8), Shot("n_coast_hub2"),
            Tp(-600.0, 190.0), Wait(2.5), Look(120.0), Wait(0.8), Shot("n_coast_cliffs"),
            Tp(-560.0, -190.0), Wait(2.5), Look(60.0), Wait(0.8), Shot("n_coast_beach"),
            Tp(-430.0, 30.0), Wait(2.5), Look(90.0), Wait(0.8), Shot("n_coast_road"),
            Tp(560.0, -30.0), Wait(3.0), Look(270.0), Wait(0.8), Shot("n_moor_hub"), Look(90.0), Wait(0.8), Shot("n_moor_hub2"),
            Tp(620.0, 110.0), Wait(2.5), Look(0.0), Wait(0.8), Shot("n_moor_pools"),
            Tp(520.0, 170.0), Wait(2.5), Look(200.0), Wait(0.8), Shot("n_moor_wisps"),
            Tp(640.0, -170.0), Wait(2.5), Look(150.0), Wait(0.8), Shot("n_moor_abbey"),
            Press(Btn::Select), Wait(1.5), Shot("n_map"), Wait(1.5),
            Exit,
        ],
        // the quest log with quests of several zones
        // Emberdawn's opening: the Glimmtal from above, Kohlstatt, the first quest with its act, the way into the Mühlengruft
        "opening" => {
            use crate::data::quests::Q;
            use crate::data::dungeons::DungeonId::MillCrypt;
            vec![
                Wait(3.0), Shot("op_start"), Tp(-250.0, 250.0), Wait(3.0), Shot("op_town"), Tp(-120.0, 260.0), Wait(3.0), Shot("op_valley"),
                Level(2), Accept(Q::FirstDescent), Wait(0.5), Press(Btn::Start), Wait(1.0), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(1.0), Shot("op_log"),
                Press(Btn::B), Wait(1.0), Gate(MillCrypt), Wait(1.0), Shot("op_gate"), Press(Btn::A), Wait(6.0), Shot("op_inside"), Wait(1.5), Exit,
            ]
        }
        "questlog" => {
            use crate::data::quests::Q;
            vec![
                Wait(2.0), Level(28), Accept(Q::Vael), Accept(Q::ShellsOnTheShore), Accept(Q::SmugglerLetters), Accept(Q::BogMother), Accept(Q::Beacons), Accept(Q::Coven),
                Wait(0.5), Shot("q_hud"), Press(Btn::Start), Wait(1.0), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(0.5), Press(Btn::RB), Wait(1.0), Shot("q_log"),
                Press(Btn::Down), Wait(0.6), Press(Btn::Down), Wait(0.6), Press(Btn::Down), Wait(0.6), Shot("q_log2"), Wait(1.0),
                Exit,
            ]
        }
        "continue" => vec![Wait(4.0), Shot("c_1"), Wait(12.0), Shot("c_2"), Press(Btn::Start), Wait(1.0), Shot("c_menu"), Wait(1.0), Exit],
        // a quest giver's panel on this screen: the offer, then handing in and choosing the reward
        "dialog" => {
            use crate::data::npcs::Npc;
            use crate::data::quests::Q;
            vec![
                Wait(2.0), Level(3), Tp(-196.0, 262.0), Wait(1.5), GotoNpc(Npc::Tobin), Wait(0.5), Press(Btn::A), Wait(1.2), Shot("d_root"),
                Press(Btn::A), Wait(1.2), Shot("d_offer"), Press(Btn::A), Wait(1.0), Shot("d_after_accept"),
                Finish(Q::WellTrouble), Press(Btn::B), Wait(1.0), Press(Btn::A), Wait(1.2), Shot("d_root2"), Press(Btn::A), Wait(1.2), Shot("d_complete"),
                Press(Btn::Right), Wait(0.6), Shot("d_complete2"), Wait(1.0),
                Exit,
            ]
        }
        // the talking and trading windows: a greeting, a quest offered, a quest handed in with a reward to choose,
        // a vendor's wares, selling, and the coach
        "talkui" => {
            use crate::data::npcs::Npc;
            use crate::data::quests::Q;
            let mut v = vec![Wait(2.0), Level(6), Purse(2_345), Tp(-262.0, 242.0), Wait(1.5), GotoNpc(Npc::Helga), Wait(0.5), Press(Btn::A), Wait(1.2), Shot("t1_root")];
            for _ in 0..8 {
                v.push(Press(Btn::Down));
            }
            v.extend([Press(Btn::Up), Wait(0.6), Shot("t1b_root_sel"), Press(Btn::A), Wait(1.5), Shot("t2_buy"), Press(Btn::Down), Wait(0.5), Shot("t2b_buy_sel")]);
            v.extend([Press(Btn::X), Wait(0.8), Shot("t2c_bought5")]);
            v.extend([Press(Btn::RB), Wait(1.0), Shot("t3_sell"), Press(Btn::RB), Wait(1.0), Shot("t3b_buyback"), Press(Btn::B), Wait(0.8), Press(Btn::B), Wait(0.8)]);
            // (the smith: a longer list, of gear, scrolled to its end)
            v.extend([GotoNpc(Npc::Brunhild), Wait(0.5), Press(Btn::A), Wait(1.2)]);
            for _ in 0..8 {
                v.push(Press(Btn::Down));
            }
            v.extend([Press(Btn::Up), Wait(0.4), Press(Btn::A), Wait(1.5), Shot("t8_armory")]);
            for _ in 0..7 {
                v.push(Press(Btn::Down));
            }
            v.extend([Wait(1.0), Shot("t8b_armory_end"), Press(Btn::B), Wait(0.8), Press(Btn::B), Wait(0.8)]);
            v.extend([
                Tp(-196.0, 262.0), Wait(1.5), GotoNpc(Npc::Tobin), Wait(0.5), Press(Btn::A), Wait(1.2), Shot("t4_root"),
                Press(Btn::A), Wait(1.2), Shot("t5_offer"), Press(Btn::A), Wait(1.0),
                Finish(Q::WellTrouble), Press(Btn::B), Wait(1.0), Press(Btn::A), Wait(1.2), Press(Btn::A), Wait(1.2), Shot("t6_complete"),
                Press(Btn::Right), Wait(0.6), Shot("t6b_complete2"), Press(Btn::B), Wait(0.6), Press(Btn::B), Wait(0.6),
            ]);
            v.extend([Tp(-250.0, 250.0), Wait(1.0), GotoNpc(Npc::JorinHerdmoor), Wait(0.5), Press(Btn::A), Wait(1.2), Shot("t7_stable_root")]);
            v.push(Exit);
            v
        }
        // making an inn one's home, then the world map (both crashed on the phone)
        "inn" => {
            use crate::data::npcs::Npc;
            vec![
                Wait(2.0), Level(3), Tp(-256.0, 256.0), Wait(1.5), GotoNpc(Npc::Wenzel), Wait(0.5), Press(Btn::A), Wait(1.2), Shot("i_root"),
                Press(Btn::Down), Wait(0.4), Shot("i_sel"), Press(Btn::A), Wait(1.5), Shot("i_home"),
                Press(Btn::B), Wait(1.0), TapUi(UiTarget::Btn(Btn::Select)), Wait(2.0), Shot("i_map"), Wait(1.5),
                Exit,
            ]
        }
        // what the class wears as it grows, in the sets of the dungeons and the finest of every class, close up: rows
        // of heroes (`gear::sample_outfits`, Lineup 200 + 6 × row + view) from the front, the side and behind, the
        // first row also running, striking and casting; then the hero in the finest set on their steed. (A still
        // camera 4.4 m before the row at the height of the belts, looking along it to the ground far behind; the hero
        // sent off behind it.)
        "outfits" => {
            // (on the east road out of Herdmoor, where it runs straight along x: firm ground, no one passing)
            let (x, z) = (50.0, 237.0);
            let mut v = vec![Wait(2.0), Level(40), Tp(x, z), Wait(1.5), Look(0.0), Hud(false)];
            for row in 0..6u8 {
                let views: &[u8] = if row == 0 { &[0, 1, 2, 3, 4, 5] } else { &[0, 1, 2] };
                for &view in views {
                    let name: &'static str = Box::leak(format!("o{row}_{}", ["front", "side", "back", "run", "strike", "cast"][view as usize]).into_boxed_str());
                    v.extend([Tp(x, z), Wait(0.5), Look(0.0), Wait(0.3), Lineup(200 + row * 6 + view), Wait(0.5), Tp(x, z + 30.0), Aerial(x, z - 3.0 - 30.8, 1.2, 35.2), Wait(3.2)]);
                    v.extend([Hud(false), Wait(0.2), Shot(name), Aerial(0.0, 0.0, 0.0, 0.0)]);
                }
            }
            v.extend([Lineup(255), Tp(x, z), Wait(1.0), Outfit(0, 4), Wait(2.5), Mount, Wait(4.0), Front(35.0), Wait(1.5), Hud(false), Shot("o_mounted_a"), Front(200.0), Wait(1.2), Shot("o_mounted_b")]);
            v.extend([Outfit(2, 2), Wait(2.5), Front(320.0), Wait(1.5), Hud(false), Shot("o_mounted_c"), Wait(2.5), Exit]);
            v
        }
        // a whole set of gear of every rarity, seen from the front and the side
        "gear" => {
            let mut v = vec![Wait(2.0), Level(20), Tp(-226.0, 246.0), Wait(1.5), Hud(false)];
            for r in 0..5u8 {
                let a: &'static str = Box::leak(format!("g_{r}_a").into_boxed_str());
                let b: &'static str = Box::leak(format!("g_{r}_b").into_boxed_str());
                v.extend([Dress(r, 7 + r as u64 * 13), Wait(2.5), Front(25.0), Wait(1.2), Shot(a), Front(150.0), Wait(1.0), Shot(b)]);
            }
            v.extend([Wait(1.0), Exit]);
            v
        }
        "moor" => vec![
            Wait(2.0), Tp(560.0, -30.0), Wait(3.0), Look(90.0), Wait(0.8), Shot("m_hub"),
            Tp(620.0, 110.0), Wait(2.5), Look(0.0), Wait(0.8), Shot("m_pools"),
            Tp(648.0, -176.0), Wait(2.5), Look(315.0), Wait(0.8), Shot("m_abbey"),
            Press(Btn::Select), Wait(1.5), Shot("m_map"), Wait(1.5),
            Exit,
        ],
        // the abilities' icons where a player sees them (EMBERDAWN_CLASS): the bar with a buff over it, the spellbook,
        // the talent trees and the specialisation's tree, at the highest level with a way taken and learned
        "icons" => {
            let buff = match std::env::var("EMBERDAWN_CLASS").unwrap_or_default().as_str() {
                "mage" => crate::data::abilities::Ab::IceBarrier,
                "ranger" => crate::data::abilities::Ab::Rejuvenation,
                "shaman" => crate::data::abilities::Ab::HealingWave,
                "druid" => crate::data::abilities::Ab::Barkskin,
                "necromancer" => crate::data::abilities::Ab::BoneArmor,
                _ => crate::data::abilities::Ab::Enrage,
            };
            vec![
                Wait(2.0), Level(40), Endgame, Spec(0), SpecLearn, Tp(-210.0, 300.0), Wait(2.5), Cast(buff), Wait(1.2), Shot("ic_hud"),
                Press(Btn::Start), Wait(1.0), Press(Btn::RB), Wait(0.6), Press(Btn::RB), Wait(1.2), Shot("ic_spells"),
                Press(Btn::RB), Wait(1.2), Shot("ic_talents"), Press(Btn::B), Wait(1.0),
                TalentSpec, Wait(2.0), Shot("ic_spec_tree"), Press(Btn::B), Wait(1.0),
                SpecScreen(0), Wait(2.5), Shot("ic_spec_choice"), Press(Btn::B), Wait(1.0),
                Exit,
            ]
        }
        // the talent trees and the spellbook at the highest level
        "talents" => vec![
            Wait(2.0), Level(30), Wait(0.5), Press(Btn::Start), Wait(1.0), Press(Btn::RB), Wait(0.6), Press(Btn::RB), Wait(1.0), Shot("t_spells"),
            Press(Btn::RB), Wait(1.0), Shot("t_talents"), Press(Btn::Right), Wait(0.3), Press(Btn::Right), Wait(0.3), Press(Btn::Right), Wait(0.3), Press(Btn::Down), Wait(0.6), Shot("t_talents2"),
            Exit,
        ],
        // the town's models, unturned (their +z side toward the camera) and turned half round
        "models" => vec![
            Wait(2.0), Tp(-120.0, 200.0), Wait(1.5), Look(0.0), Lineup(10), Wait(3.0), Shot("mo_10"), Lineup(20), Wait(3.0), Shot("mo_20"),
            Lineup(11), Wait(3.0), Shot("mo_11"), Lineup(21), Wait(3.0), Shot("mo_21"), Lineup(12), Wait(3.0), Shot("mo_12"), Lineup(22), Wait(3.0), Shot("mo_22"), Wait(1.0), Exit,
        ],
        // the beasts close up: the new scorpion and the creatures that are models now
        "beasts" => vec![
            Wait(2.0), Tp(8.0, 150.0), Wait(1.5), Look(20.0), Lineup(5), Wait(3.0), Shot("b_5"), Lineup(0), Wait(3.0), Shot("b_0"),
            Lineup(6), Wait(3.0), Shot("b_6"), Lineup(7), Wait(3.0), Shot("b_7"), Wait(1.0), Exit,
        ],
        // every kind of figure, in rows before the camera
        "lands" => vec![
            Wait(3.0), Tp(-330.0, -880.0), Wait(5.0), Shot("ln_steppe"), Tp(300.0, -900.0), Wait(5.0), Shot("ln_ridge"), Tp(-300.0, 880.0), Wait(5.0), Shot("ln_jungle"),
            Tp(320.0, 900.0), Wait(5.0), Shot("ln_desert"), Tp(250.0, 840.0), Wait(5.0), Shot("ln_sandmark"), Wait(1.0), Exit,
        ],
        // the seals over the shrine, seen from several sides (they must not turn into pale plates seen edge on)
        "shrine" => vec![
            Wait(3.0), Accept(crate::data::quests::Q::Awakening), Tp(-236.0, 286.0), Wait(4.0), Shot("sh1"), Tp(-256.0, 286.0), Wait(3.0), Shot("sh2"),
            Tp(-248.0, 282.0), Wait(3.0), Shot("sh3"), Wait(2.0), Exit,
        ],
        "shrine0" => vec![Wait(3.0), Tp(-252.0, 296.0), Wait(4.0), Front(200.0), Wait(2.0), Shot("s0a"), Accept(crate::data::quests::Q::Awakening), Wait(3.0), Shot("s0b"), Wait(2.0), Exit],
        // every place a quest sends the hero to, before and after its deed (see `quest_sites::tour`)
        "sites" => crate::quest_sites::tour(),
        // the hero builder (see the CharCreate steps), then the hero made, face to face
        "builder" => vec![Wait(3.0), Front(0.0), Wait(2.5), Shot("05_ingame"), Wait(3.0), Exit],
        "coopnew" => vec![Wait(5.0), Shot("c6_ingame"), Wait(5.0), Exit],
        // a game for two: played by `coop2` (the second player's own controller, scripted)
        "coop2" | "coop2ai" => vec![],
        // many looks side by side, the hero's face, and a town's people
        "faces" => vec![
            Wait(3.0), Tp(-150.0, 262.0), Wait(2.0), Lineup(30), Wait(4.0), Shot("f1"), Lineup(31), Wait(4.0), Shot("f2"), Lineup(32), Wait(4.0), Shot("f3"),
            Lineup(33), Wait(4.0), Shot("f4"), Front(0.0), Wait(2.0), Shot("f5_hero"), Tp(-246.0, 256.0), Wait(5.0), Shot("f6_town"), Wait(3.0), Exit,
        ],
        // every cut of hair on every hero figure, from the front and from behind (Lineup 100 + 2 × cut + back)
        "hairs" => {
            // (the row stands 3 m before the hero, across; a still camera close before it at the height of the heads,
            // the hero sent out of sight)
            let mut v = vec![Wait(2.0), Tp(-150.0, 260.0), Wait(1.5), Look(0.0), Hud(false)];
            for cut in 0..7u8 {
                for back in 0..2u8 {
                    v.extend([Tp(-150.0, 260.0), Wait(0.5), Look(0.0), Wait(0.3), Lineup(100 + cut * 2 + back), Wait(0.5), Tp(-150.0, 290.0), Aerial(-150.0, 251.0, 2.0, 8.6), Wait(3.5)]);
                    v.extend([Shot(Box::leak(format!("h{cut}_{}", if back == 1 { "back" } else { "front" }).into_boxed_str())), Aerial(0.0, 0.0, 0.0, 0.0)]);
                }
            }
            v.push(Exit);
            v
        }
        "skins" => vec![Wait(2.0), Tp(-150.0, 260.0), Wait(1.5), Lineup(4), Wait(3.0), Shot("s_1"), Wait(0.7), Shot("s_2"), Wait(1.0), Exit],
        "audit" => vec![
            Wait(2.0), Tp(-150.0, 260.0), Wait(1.5), Lineup(8), Wait(3.0), Shot("a_8"), Lineup(9), Wait(3.0), Shot("a_9"), Lineup(0), Wait(3.0), Shot("a_0"), Lineup(7), Wait(3.0), Shot("a_7"), Wait(1.5), Exit,
        ],
        "lineup" => vec![
            Wait(2.0), Tp(-150.0, 260.0), Wait(1.5), Lineup(0), Wait(2.5), Shot("l_0"), Lineup(1), Wait(2.5), Shot("l_1"), Lineup(2), Wait(2.5), Shot("l_2"), Lineup(3), Wait(2.5), Shot("l_3"), Lineup(4), Wait(2.5), Shot("l_4"), Wait(1.5),
            Exit,
        ],
        _ => vec![Wait(3.0), Shot("90_default"), Exit],
    }
}

#[derive(Component)]
struct LineupFigure;

/// Set a row of figures before the camera, each as it is in the game (testing the look).
#[allow(clippy::too_many_arguments)]
fn lineup(
    mut commands: Commands,
    at: Option<ResMut<AutoTest>>,
    server: Res<AssetServer>,
    pa: Option<Res<crate::models::ProcAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    player: Query<&Transform, With<Player>>,
    cams: Query<&crate::player::GameCamera>,
    old: Query<Entity, With<LineupFigure>>,
    terrain: Option<Res<crate::world::terrain::Terrain>>,
) {
    use crate::data::enemies::{def, En};
    let Some(mut at) = at else { return };
    if let Some(d) = at.dummy.take() {
        if let (Ok(ptf), Ok(cam), Some(terrain)) = (player.single(), cams.single(), terrain.as_ref()) {
            let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
            let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
            let mut p = ptf.translation + fwd * d + right * d * 0.55;
            p.y = terrain.height(p.x, p.z);
            if let Some(pa) = pa.as_ref() {
                let e = crate::combat::ai::spawn_enemy(&mut commands, &server, pa, &mut meshes, En::Boar, 30, p, 0);
                commands.entity(e).try_insert(LineupFigure);
                // (it stands still to be shot at)
                commands.queue(move |w: &mut World| {
                    if let Some(mut a) = w.get_mut::<crate::combat::Auras>(e) {
                        a.apply(crate::combat::Aura::new("stun", "Zielpuppe", crate::combat::AuraKind::Stun, 9999.0, crate::data::School::Physical, crate::data::abilities::Glyph::Star, false));
                    }
                });
            }
        }
        return;
    }
    let Some(group) = at.lineup.take() else { return };
    let (Some(pa), Ok(ptf), Ok(cam), Some(terrain)) = (pa.as_ref(), player.single(), cams.single(), terrain.as_ref()) else { return };
    for e in &old {
        commands.entity(e).try_despawn();
    }
    // (200 + 6 × row + view: a row of heroes in the gear of `gear::sample_outfits`, seen from the front (0), the
    // side (1), behind (2), running (3), striking (4) and casting (5); 255 clears the row)
    if group >= 200 {
        if group == 255 {
            return;
        }
        let (row, view) = ((group - 200) / 6, (group - 200) % 6);
        let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
        let turn = match view {
            1 => std::f32::consts::FRAC_PI_2,
            2 => std::f32::consts::PI,
            3 => -1.1,
            4 | 5 => 0.45,
            _ => 0.0,
        };
        let face = Quat::from_rotation_y((-fwd.x).atan2(-fwd.z) + turn);
        let heroes = crate::gear::sample_outfits(at.class, row);
        let n = heroes.len() as f32;
        let gap = if heroes.len() > 5 { 1.35 } else { 1.6 };
        for (i, (c, model)) in heroes.iter().enumerate() {
            let mut p = ptf.translation + fwd * 3.0 + right * ((i as f32 - (n - 1.0) * 0.5) * gap);
            p.y = terrain.height(p.x, p.z);
            let ctl = match view {
                3 => crate::models::AnimCtl { speed: 6.5, rate: 1.0, ..default() },
                4 => crate::models::AnimCtl { hold: Some(crate::assets::Anim::AttackA), in_combat: true, rate: 1.0, ..default() },
                5 => crate::models::AnimCtl { hold: Some(crate::assets::Anim::CastLoop), in_combat: true, rate: 1.0, ..default() },
                _ => crate::models::AnimCtl::default(),
            };
            let root = commands.spawn((Transform::from_translation(p).with_rotation(face), Visibility::default(), ctl, LineupFigure, DespawnOnExit(AppState::Playing))).id();
            let gear = crate::gear::hero_gear_as(c, *model, &mut meshes);
            let look = crate::models::Look { show: gear.show.clone(), tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) };
            crate::models::spawn_visual(&mut commands, &server, root, *model, c.appearance().scale(), look, pa, &mut meshes);
            if view == 0 {
                let names: Vec<&str> = c.equipment.iter().flatten().map(|it| it.name.as_str()).collect();
                info!("OUTFIT {row}.{i} {:?} on {:?}: {}", c.class, model, names.join(" | "));
            }
        }
        return;
    }
    // (100 + 2 × cut + back: every hero figure with one cut of hair, from the front, or from behind)
    if group >= 100 {
        let (cut, back) = ((group - 100) / 2, (group - 100) % 2 == 1);
        let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
        let face = Quat::from_rotation_y((-fwd.x).atan2(-fwd.z)) * Quat::from_rotation_y(if back { std::f32::consts::PI } else { 0.0 });
        let models = [CharModel::Knight, CharModel::Barbarian, CharModel::Mage, CharModel::Rogue, CharModel::RogueHooded];
        for (i, model) in models.iter().enumerate() {
            let mut p = ptf.translation + fwd * 3.0 + right * ((i as f32 - 2.0) * 1.3);
            p.y = terrain.height(p.x, p.z);
            let app = crate::appearance::Appearance { skin: 0, hair_col: 3, hair: cut as u8, beard: if cut == 0 { 3 } else { 0 }, cloth: 2, size: 1 };
            let root = commands.spawn((Transform::from_translation(p).with_rotation(face), Visibility::default(), crate::models::AnimCtl::default(), LineupFigure, DespawnOnExit(AppState::Playing))).id();
            let gear = crate::gear::npc_gear(&app, *model, vec![], None, &mut meshes);
            let look = crate::models::Look { show: vec![], tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) };
            crate::models::spawn_visual(&mut commands, &server, root, *model, 1.0, look, pa, &mut meshes);
        }
        return;
    }
    // (30..: heroes and townsfolk of many looks in a row, facing the eye)
    if group >= 30 {
        let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
        let face = Quat::from_rotation_y((-fwd.x).atan2(-fwd.z));
        let models = [CharModel::Knight, CharModel::Mage, CharModel::Rogue, CharModel::Barbarian, CharModel::RogueHooded, CharModel::Mage];
        for (i, model) in models.iter().enumerate() {
            let mut p = ptf.translation + fwd * 3.2 + right * ((i as f32 - 2.5) * 1.45);
            p.y = terrain.height(p.x, p.z);
            let app = crate::appearance::Appearance::from_seed((group as u64 - 30) * 1000 + i as u64 * 7 + 1);
            let root = commands.spawn((Transform::from_translation(p).with_rotation(face), Visibility::default(), crate::models::AnimCtl::default(), LineupFigure, DespawnOnExit(AppState::Playing))).id();
            let gear = crate::gear::npc_gear(&app, *model, vec![], None, &mut meshes);
            let look = crate::models::Look { show: vec![], tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) };
            crate::models::spawn_visual(&mut commands, &server, root, *model, app.scale(), look, pa, &mut meshes);
            info!("FACE {i}: {:?} {} {} {} {} {} {}", model, app.label(0), app.label(1), app.label(2), app.label(3), app.label(4), app.label(5));
        }
        return;
    }
    // (10.., 20..: the town's models in a row, as they stand unturned, and turned half round)
    if group >= 10 {
        let lists: [&[&str]; 3] = [
            &["building_tavern_blue", "building_blacksmith_blue", "building_home_A_blue", "building_home_B_blue", "building_church_blue", "building_market_blue"],
            &["building_barracks_blue", "building_tower_A_blue", "building_lumbermill_blue", "building_mine_blue", "building_watermill_blue", "building_windmill_blue"],
            &["wall_straight", "wall_straight_gate", "wall_corner_A_outside", "wall_corner_A_gate", "fence_stone_straight", "fence_wood_straight"],
        ];
        let yaw = if group >= 20 { std::f32::consts::PI } else { 0.0 };
        let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
        for (i, name) in lists[(group % 10) as usize % 3].iter().enumerate() {
            let mut p = ptf.translation + fwd * 34.0 + right * (i as f32 - 2.5) * 15.0;
            p.y = terrain.height(p.x, p.z);
            let scene: Handle<bevy::world_serialization::WorldAsset> = server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/town/{name}.gltf")));
            commands.spawn((
                bevy::world_serialization::WorldAssetRoot(scene),
                Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(6.5)),
                LineupFigure,
            ));
        }
        return;
    }
    let list: &[En] = match group {
        0 => &[En::Boar, En::Wolf, En::Spider, En::Scorpion, En::FrostWolf],
        1 => &[En::Bandit, En::Acolyte, En::SkelWarrior, En::SkelMage, En::AshCultist, En::VeilKnight],
        2 => &[En::Slime, En::Mudling, En::Treant, En::Glutling, En::IceWraith, En::Grubbel],
        3 => &[En::Crab, En::Smuggler, En::SeaWitch, En::Drowned, En::Ravenheart],
        5 => &[En::Scorpion, En::Spider, En::Crab, En::BogToad],
        6 => &[En::Yeti, En::FrostTroll, En::Ghoul, En::Glutling],
        7 => &[En::Magmar, En::Altgrimm, En::Treant],
        4 => &[En::Magmar, En::SandWorm, En::Brosk],
        8 => &[En::Slime, En::Scorpion, En::Yeti, En::MoorWisp, En::IceWraith, En::Mudling],
        9 => &[En::Raptor, En::Goblin, En::HillTroll, En::Dryad, En::GrottoBat, En::Centipede, En::DesertGhoul, En::DragonWhelp],
        _ => &[En::BogToad, En::BogLurker, En::MoorWisp, En::Ghoul, En::BogWitch, En::Vael],
    };
    let fwd = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
    let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
    let face = Quat::from_rotation_y((-fwd.x).atan2(-fwd.z));
    let n = list.len() as f32;
    for (i, id) in list.iter().enumerate() {
        let d = def(*id);
        let (dist, gap) = match group {
            0 | 5 => (3.5, 2.2),
            6 | 8 => (6.0, 2.8),
            9 => (7.0, 2.6),
            7 => (9.0, 5.0),
            3 => (6.5, 2.3),
            4 => (8.0, 6.0),
            _ => (5.5, 2.3),
        };
        let mut p = ptf.translation + fwd * dist + right * ((i as f32 - (n - 1.0) * 0.5) * gap);
        p.y = terrain.height(p.x, p.z);
        // (beasts are seen from the side, to see their shape)
        let rot = if group == 0 || group == 5 { face * Quat::from_rotation_y(1.2) } else { face };
        let root = commands.spawn((Transform::from_translation(p).with_rotation(rot), Visibility::default(), crate::models::AnimCtl::default(), LineupFigure, DespawnOnExit(AppState::Playing))).id();
        let look = crate::models::Look {
            show: d.weapons.iter().map(|s| s.to_string()).collect(),
            tint: d.tint.map(crate::util::srgb_hex),
            glow: d.glow.map(|g| crate::util::lin_hex(g) * 1.5),
            ghost: matches!(id, En::Widow | En::IceWraith),
            skin: crate::data::enemies::skin(*id),
            gear: None,
        };
        crate::models::spawn_visual(&mut commands, &server, root, d.model, d.scale.min(1.6), look, pa, &mut meshes);
    }
}

// ---------------------------------------------------------------- the abilities' self-check

/// What the hero's abilities have done since the last `Use` (their damage, their healing, and the world as it was
/// before), and what the bot asks of the world for the next one (where the hero stands, how hale the foe is).
#[derive(Resource, Default)]
pub struct SkillProbe {
    dealt: f32,
    healed: f32,
    before: Option<SkillSnap>,
    /// the foes' life to set (a fraction of their most), once
    foe_life: Option<f32>,
    /// the hero to be put this far from the nearest foe, once
    near: Option<f32>,
    /// the way back to one's own shape is pressed (to reach an ability not on an animal's bar)
    leaving: bool,
    /// when the ability's cast was seen over (game seconds)
    settle: Option<f32>,
    /// when the hero was set to fight on between spells (game seconds)
    engaged_at: Option<f32>,
    /// the foes near to be put in the fight, once
    rouse: bool,
}

#[derive(Clone)]
struct SkillSnap {
    t: f32,
    hp: f32,
    res: f32,
    pos: Vec3,
    helpers: usize,
    taunts: usize,
    form: crate::data::abilities::Form,
}

/// Counts what the hero (and what fights for them: their pets, minions and totems) deals and heals, and does what the
/// self-check's steps asked of the world.
#[allow(clippy::type_complexity)]
fn skill_probe(
    at: Option<Res<AutoTest>>,
    mut probe: ResMut<SkillProbe>,
    mut done: MessageReader<crate::combat::DamageDone>,
    mut hero: Query<(Entity, &mut Transform, &mut crate::player::Mover), With<Player>>,
    pets: Query<&crate::combat::Pet>,
    mut foes: Query<(&Transform, &mut Unit), (With<crate::combat::ai::Enemy>, Without<Player>)>,
    mut cams: Query<&mut crate::player::GameCamera>,
    terrain: Option<Res<crate::world::terrain::Terrain>>,
) {
    if at.is_none() {
        return;
    }
    let Ok((pe, mut tf, mut mv)) = hero.single_mut() else { return };
    let mine = |e: Option<Entity>| e.is_some_and(|e| e == pe || pets.get(e).is_ok_and(|p| p.owner == pe));
    for d in done.read() {
        if !mine(d.src) {
            continue;
        }
        if d.kind == crate::combat::DmgKind::Heal {
            probe.healed += d.amount.max(0.0);
        } else if d.dst != pe && !pets.contains(d.dst) {
            probe.dealt += d.amount + d.absorbed;
        }
    }
    let here = tf.translation;
    if std::mem::take(&mut probe.rouse) {
        for (ft, mut u) in &mut foes {
            if !u.dead && ft.translation.distance(here) < 45.0 {
                u.combat_timer = 0.0;
            }
        }
    }
    if let Some(f) = probe.foe_life.take() {
        for (ft, mut u) in &mut foes {
            if !u.dead && ft.translation.distance(here) < 45.0 {
                u.hp = u.max_hp * f;
            }
        }
    }
    if let Some(d) = probe.near.take() {
        let near = foes.iter().filter(|(_, u)| !u.dead).map(|(t, _)| t.translation).min_by(|a, b| a.distance(here).partial_cmp(&b.distance(here)).unwrap());
        if let (Some(f), Some(terrain)) = (near, terrain.as_ref()) {
            let away = (here - f).with_y(0.0).normalize_or(Vec3::Z);
            let mut p = f + away * d;
            p.y = crate::world::terrain::ground_height(terrain, p.x, p.z);
            tf.translation = p;
            let to = (f - p).with_y(0.0).normalize_or(Vec3::Z);
            mv.yaw = to.x.atan2(to.z);
            mv.dash = None;
            if let Ok(mut cam) = cams.single_mut() {
                cam.yaw = (-to.x).atan2(-to.z);
            }
        }
    }
}

// ---------------------------------------------------------------- a game for two ("coop2")

/// What the test of a game for two has done and measured.
#[derive(Default)]
struct Coop2Run {
    step: usize,
    t: f32,
    foe: Option<Entity>,
    /// whose damage is counted now: the first spell (0), the second (1), the blows between spells (2)
    phase: Option<usize>,
    dealt: [f32; 3],
    taken: f32,
    walk_from: Option<Vec3>,
    /// (first player's level and experience, the second's, the second's experience gained so far, their bags, gold)
    before: Option<(u32, u32, u32, u32, u64, usize, u64)>,
    shot: bool,
    /// frames drawn in this step, and the game's seconds gone in it (under a software renderer a frame can take most
    /// of a second, and the game's clock then goes slower than the real one)
    frames: u32,
    gt: f32,
    /// the game's seconds walked, and how long the whole test has taken, in frames and real seconds
    walk_gt: f32,
    all: (u32, f32),
    /// frames the foe has lain dead
    dead_frames: u32,
    /// the second player's healing potions as the fight left to itself began
    potions: u32,
}

#[derive(bevy::ecs::system::SystemParam)]
struct Coop2Ctx<'w, 's> {
    server: Res<'w, AssetServer>,
    pa: Option<Res<'w, crate::models::ProcAssets>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    terrain: Option<Res<'w, crate::world::terrain::Terrain>>,
    coop: Res<'w, crate::coop::Coop>,
    st: Res<'w, crate::partner::PartnerState>,
    cams: Query<'w, 's, &'static crate::player::PartnerCamera>,
    ms: Option<Res<'w, crate::ui::menu::MenuState>>,
    play: Option<Res<'w, State<PlayState>>>,
    settings: ResMut<'w, crate::settings::Settings>,
    exit: MessageWriter<'w, AppExit>,
    game: Res<'w, Time>,
}

/// The healing potions in a hero's bags.
fn heal_potions(c: &crate::save::Character) -> u32 {
    use crate::data::items::{Consumable, ItemKind};
    c.bag.iter().flatten().filter(|it| it.kind == ItemKind::Use(Consumable::HealthPotion)).map(|it| it.count).sum()
}

/// "coop2": a game for two, the second player played on their own (scripted) controller: they follow the first on a
/// journey, walk, choose a foe with RB, cast two spells of their bar at it, fight it between spells, take its blows,
/// kill it (experience for both, spoils for each), open their menus (character, bags, talents) and dodge. Each
/// measurement is logged as AUTOTEST, the split screen photographed on the way. (Every step waits a few frames as well
/// as its seconds, and what happens in the world is timed by the game's clock: under a software renderer the frames
/// come slowly, and a press would otherwise run into the next.)
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn coop2(
    mut commands: Commands,
    at: Option<ResMut<AutoTest>>,
    time: Res<Time<Real>>,
    state: Res<State<AppState>>,
    mut run: Local<Coop2Run>,
    mut partner: Option<ResMut<crate::save::Partner>>,
    mut character: Option<ResMut<crate::save::Character>>,
    mut pc: ResMut<crate::input::PartnerControls>,
    mut heroes: Query<(Entity, &mut Transform, &mut Unit, &mut crate::combat::abilities::Caster, &crate::player::Mover, Has<crate::combat::PlayerTwo>), Or<(With<Player>, With<crate::combat::PlayerTwo>)>>,
    mut targets: Query<&mut crate::combat::Target, With<crate::combat::PlayerTwo>>,
    mut foes: Query<(Entity, &Transform, &mut Unit, &mut crate::combat::Auras, &crate::combat::ai::Enemy), (Without<Player>, Without<crate::combat::PlayerTwo>)>,
    mut done: MessageReader<crate::combat::DamageDone>,
    mut cx: Coop2Ctx,
) {
    use crate::combat::DmgKind;
    use crate::data::abilities::{class_abilities, def, TargetMode};
    let Some(mut at) = at else { return };
    if !matches!(at.scenario.as_str(), "coop2" | "coop2ai") || *state.get() != AppState::Playing {
        *run = Coop2Run::default();
        return;
    }
    let (Some(partner), Some(character)) = (partner.as_mut(), character.as_mut()) else { return };
    let dt = time.delta_secs();
    run.t += dt;
    run.frames += 1;
    run.gt += cx.game.delta_secs();
    run.all.0 += 1;
    run.all.1 += dt;
    let Some((p1e, p1pos)) = heroes.iter().find(|h| !h.5).map(|h| (h.0, h.1.translation)) else { return };
    let Some((p2e, p2pos)) = heroes.iter().find(|h| h.5).map(|h| (h.0, h.1.translation)) else { return };
    for d in done.read() {
        if d.kind == DmgKind::Heal {
            continue;
        }
        if d.dst == p2e && d.amount > 0.0 {
            run.taken += d.amount;
        }
        if d.src == Some(p2e) && Some(d.dst) == run.foe {
            if let Some(i) = run.phase {
                run.dealt[i] += d.amount;
            }
        }
    }
    let step = run.step;
    let (t, gt, frames) = (run.t, run.gt, run.frames);
    // (the seconds asked, and a few frames: a press let go in between)
    let ready = |secs: f32| t > secs && frames >= 3;
    // ("coop2ai": no second controller; the hero left to itself follows and fights the first player's foe)
    if at.scenario == "coop2ai" {
        pc.script = None;
        let mut next = false;
        match step {
            0 if ready(3.0) => {
                character.level = 10;
                partner.0.level = 10;
                // (the points of ten levels spent, as the game does for a second hero led by itself)
                spend_talents(character);
                spend_talents(&mut partner.0);
                cx.settings.auto_attack = true;
                if let (Some((_, mut tf, ..)), Some(ter)) = (heroes.iter_mut().find(|h| !h.5), cx.terrain.as_ref()) {
                    tf.translation = Vec3::new(-150.0, crate::world::terrain::ground_height(ter, -150.0, 262.0), 262.0);
                }
                info!("AUTOTEST coop2ai: Spieler 1 {:?}, Spieler 2 {:?} without a controller", character.class, partner.0.class);
                next = true;
            }
            // the hint, then a foe that goes for the first player
            1 if frames >= 3 && gt > 3.5 => {
                info!("AUTOTEST p2 ai: left to itself {}, hint shown {} ({})", cx.st.ai, cx.st.told(), if cx.st.ai && cx.st.told() { "ok" } else { "FAIL" });
                shot(&mut commands, &at, "p2_ai_00_hint");
                let yaw = heroes.get(p1e).map(|h| h.4.yaw).unwrap_or(0.0);
                if let (Some(pa), Some(ter)) = (cx.pa.as_ref(), cx.terrain.as_ref()) {
                    let mut p = p1pos + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 9.0;
                    p.y = crate::world::terrain::ground_height(ter, p.x, p.z);
                    let e = crate::combat::ai::spawn_enemy(&mut commands, &cx.server, pa, &mut cx.meshes, crate::data::enemies::En::Boar, 10, p, 0);
                    commands.queue(move |w: &mut World| {
                        if let Some(mut en) = w.get_mut::<crate::combat::ai::Enemy>(e) {
                            en.state = crate::combat::ai::AiState::Chase;
                            en.target = Some(p1e);
                        }
                        if let Some(mut th) = w.get_mut::<crate::combat::Threat>(e) {
                            th.add(p1e, 50.0);
                        }
                        if let Some(mut tg) = w.get_mut::<crate::combat::Target>(p1e) {
                            tg.0 = Some(e);
                        }
                    });
                    run.foe = Some(e);
                }
                run.phase = Some(0);
                run.potions = heal_potions(&partner.0);
                next = true;
            }
            2 => {
                if gt > 4.0 && !run.shot {
                    run.shot = true;
                    shot(&mut commands, &at, "p2_ai_01_fight");
                }
                let foe = run.foe.and_then(|f| foes.get(f).ok());
                let dead = foe.as_ref().is_none_or(|f| f.2.dead);
                if frames >= 3 && (dead && gt > 2.0 || gt > 12.0) {
                    let d = foe.map(|f| f.1.translation.distance(p2pos)).unwrap_or(0.0);
                    let tg = targets.single().ok().and_then(|t| t.0);
                    let hp = heroes.get(p2e).map(|h| (h.2.hp, h.2.max_hp)).unwrap_or_default();
                    info!(
                        "AUTOTEST p2 ai fight: Schaden {:.0} in {:.1} s game time, Ziel {}, {:.1} m vom Gegner, Leben {:.0}/{:.0}, Heiltränke {} -> {}, Gegner tot {} ({})",
                        run.dealt[0],
                        gt,
                        tg == run.foe,
                        d,
                        hp.0,
                        hp.1,
                        run.potions,
                        heal_potions(&partner.0),
                        dead,
                        if run.dealt[0] > 0.0 { "ok" } else { "FAIL" }
                    );
                    next = true;
                }
            }
            // and after the fight, beside the first player again
            3 if frames >= 3 && gt > 5.0 => {
                let d = p2pos.distance(heroes.get(p1e).map(|h| h.1.translation).unwrap_or(p1pos));
                info!("AUTOTEST p2 ai follow: {:.1} m from Spieler 1 ({})", d, if d < 6.0 { "ok" } else { "FAIL" });
                shot(&mut commands, &at, "p2_ai_02_follow");
                next = true;
            }
            4 if ready(1.5) => {
                info!("AUTOTEST done: coop2ai");
                cx.exit.write(AppExit::Success);
                next = true;
            }
            _ => {}
        }
        if next {
            run.step += 1;
            run.t = 0.0;
            run.gt = 0.0;
            run.frames = 0;
        }
        return;
    }
    let script = pc.script.get_or_insert_with(Default::default);
    let in_menu = cx.play.as_ref().is_some_and(|p| *p.get() == PlayState::Menu);
    let mut next = false;
    let p2_class = partner.0.class;
    match step {
        // the heroes at level 10, two spells of the second player's class on their first places, then off on a journey
        0 if ready(3.0) => {
            character.level = 10;
            partner.0.level = 10;
            // (Emberdawn 3.2: every skill is learned in the tree; ten levels' points spent, two learned ones cast)
            spend_talents(character);
            spend_talents(&mut partner.0);
            let spells: Vec<&crate::data::abilities::AbilityDef> = class_abilities(p2_class)
                .filter(|a| a.target == TargetMode::Enemy && partner.0.knows(a.id) && a.range >= 4.0 && a.cooldown < 20.0)
                .take(2)
                .collect();
            for (i, a) in spells.iter().enumerate() {
                partner.0.set_slot(i, Some(a.id));
            }
            cx.settings.auto_attack = false;
            if let (Some((_, mut tf, mut u, ..)), Some(ter)) = (heroes.iter_mut().find(|h| !h.5), cx.terrain.as_ref()) {
                tf.translation = Vec3::new(-150.0, crate::world::terrain::ground_height(ter, -150.0, 262.0), 262.0);
                u.hp = u.max_hp;
            }
            info!(
                "AUTOTEST coop2: Spieler 1 {:?}, Spieler 2 {:?} ({}), Zauber: {}",
                character.class,
                p2_class,
                partner.0.name,
                spells.iter().map(|a| a.name).collect::<Vec<_>>().join(", ")
            );
            next = true;
        }
        // the second player went along on the journey
        1 if ready(2.5) => {
            let d = p2pos.distance(heroes.get(p1e).map(|h| h.1.translation).unwrap_or(p1pos));
            info!("AUTOTEST p2 journey: {:.1} m from Spieler 1 after the jump ({})", d, if d < 6.0 { "ok" } else { "FAIL" });
            shot(&mut commands, &at, "p2_00_start");
            run.walk_from = Some(p2pos);
            run.walk_gt = 0.0;
            script.mv = Vec2::new(0.0, 1.0);
            next = true;
        }
        2 => {
            run.walk_gt += cx.game.delta_secs();
            if gt > 1.0 && frames >= 3 {
                shot(&mut commands, &at, "p2_01_walk");
                next = true;
            }
        }
        3 => {
            run.walk_gt += cx.game.delta_secs();
            if gt > 1.5 && frames >= 3 {
                script.mv = Vec2::ZERO;
                let d = run.walk_from.map(|w| (p2pos - w).with_y(0.0).length()).unwrap_or(0.0);
                let speed = d / run.walk_gt.max(0.01);
                info!(
                    "AUTOTEST p2 walk: {:.1} m in {:.1} s game time, {:.1} m/s (run speed {:.1}) ({})",
                    d,
                    run.walk_gt,
                    speed,
                    crate::player::RUN_SPEED,
                    if speed > crate::player::RUN_SPEED * 0.6 { "ok" } else { "FAIL" }
                );
                info!("AUTOTEST coop2 frames: {} in {:.1} s real ({:.1} per second)", run.all.0, run.all.1, run.all.0 as f32 / run.all.1.max(0.01));
                next = true;
            }
        }
        // a foe before the second player's camera (it stands still to be cast at)
        4 if ready(0.5) => {
            if let (Some(pa), Some(ter), Ok(cam)) = (cx.pa.as_ref(), cx.terrain.as_ref(), cx.cams.single()) {
                let fwd = Vec3::new(-cam.0.yaw.sin(), 0.0, -cam.0.yaw.cos());
                let mut p = p2pos + fwd * 10.0;
                p.y = crate::world::terrain::ground_height(ter, p.x, p.z);
                // (the open land's own beasts near the place are sent away first, so that RB has only the dummy to
                // choose: one of them standing nearer made the measure fail now and then)
                for (fe, ft, _, _, _) in foes.iter() {
                    if ft.translation.distance(p2pos) < 30.0 {
                        commands.entity(fe).try_despawn();
                    }
                }
                let e = crate::combat::ai::spawn_enemy(&mut commands, &cx.server, pa, &mut cx.meshes, crate::data::enemies::En::Boar, 10, p, 0);
                commands.queue(move |w: &mut World| {
                    if let Some(mut a) = w.get_mut::<crate::combat::Auras>(e) {
                        a.apply(crate::combat::Aura::new("stun", "Zielpuppe", crate::combat::AuraKind::Stun, 9999.0, crate::data::School::Physical, crate::data::abilities::Glyph::Star, false));
                    }
                });
                run.foe = Some(e);
            }
            next = true;
        }
        // RB on the second player's controller: the foe in front of them
        5 if ready(1.5) => {
            script.hold.push((Btn::RB, 0.12));
            next = true;
        }
        6 if ready(0.8) => {
            let got = targets.single().ok().and_then(|tg| tg.0);
            info!("AUTOTEST p2 target (RB): {:?} ({})", got, if got.is_some() && got == run.foe { "ok" } else { "FAIL" });
            // (a foe in a game for two: twice the life it has against one hero)
            if let Some(foe) = run.foe {
                commands.queue(move |w: &mut World| {
                    if let Some(u) = w.get::<crate::combat::Unit>(foe) {
                        let d = crate::data::enemies::def(crate::data::enemies::En::Boar);
                        let alone = crate::data::enemies::base_hp(10) * d.hp * d.rank.hp_mult();
                        let k = u.max_hp / alone;
                        info!("AUTOTEST foe life for two: {:.0} (alone {:.0}, x{:.2}) ({})", u.max_hp, alone, k, if (k - crate::dungeon::TWO_HP).abs() < 0.01 { "ok" } else { "FAIL" });
                    }
                });
            }
            if got != run.foe {
                if let Ok(mut tg) = targets.single_mut() {
                    tg.0 = run.foe;
                }
            }
            run.phase = Some(0);
            script.hold.push((Btn::RT, 0.15));
            next = true;
        }
        // (each spell: cast, and its bolt flown; timed by the game's clock)
        7 | 8 => {
            let i = step - 7;
            if gt > 0.9 && !run.shot {
                run.shot = true;
                shot(&mut commands, &at, if i == 0 { "p2_02_spell1" } else { "p2_03_spell2" });
            }
            let casting = heroes.get(p2e).is_ok_and(|h| h.3.casting.is_some());
            if frames >= 3 && gt > 1.0 && !casting && (run.dealt[i] > 0.0 && gt > 2.5 || gt > 7.0) {
                let ab = partner.0.slot(i).map(|a| def(a).name).unwrap_or("-");
                info!("AUTOTEST p2 spell {} {ab}: Schaden {:.0} ({})", i + 1, run.dealt[i], if run.dealt[i] > 0.0 { "ok" } else { "FAIL" });
                run.shot = false;
                if i == 0 {
                    run.phase = Some(1);
                    script.hold.push((Btn::X, 0.15));
                }
                next = true;
            }
        }
        // the blows (or bolts) between spells
        9 => {
            cx.settings.auto_attack = true;
            run.phase = Some(2);
            if let Ok(mut h) = heroes.get_mut(p2e) {
                h.3.engaged = run.foe;
                h.3.engaged_t = 10.0;
                h.3.swing = 0.0;
            }
            next = true;
        }
        10 => {
            // (a blade has to go up to the foe first)
            let foe_at = run.foe.and_then(|f| foes.get(f).ok()).map(|f| f.1.translation);
            script.mv = Vec2::ZERO;
            if let (Some(f), Ok(cam), true) = (foe_at, cx.cams.single(), p2_class == Class::Warrior) {
                let d = (f - p2pos).with_y(0.0);
                if d.length() > 2.2 {
                    script.mv = crate::partner::stick_for(d.normalize(), cam.0.yaw);
                }
            }
            if gt > 2.0 && !run.shot {
                run.shot = true;
                shot(&mut commands, &at, "p2_04_auto");
            }
            if gt > 5.0 && frames >= 3 {
                script.mv = Vec2::ZERO;
                info!("AUTOTEST p2 autoattack: Schaden {:.0} in {:.1} s game time ({})", run.dealt[2], gt, if run.dealt[2] > 0.0 { "ok" } else { "FAIL" });
                run.shot = false;
                run.phase = None;
                next = true;
            }
        }
        // the foe let loose: it goes for the second player
        11 => {
            if let Some((_, _, mut u, mut a, _)) = run.foe.and_then(|f| foes.get_mut(f).ok()) {
                a.remove("stun");
                u.hp = u.hp.max(u.max_hp * 0.6);
            }
            run.taken = 0.0;
            next = true;
        }
        12 if frames >= 3 && (run.taken > 0.0 || gt > 8.0) => {
            let hp = heroes.get(p2e).map(|h| (h.2.hp, h.2.max_hp)).unwrap_or_default();
            let foe = run.foe.and_then(|f| foes.get(f).ok()).map(|f| (format!("{:?}", f.4.state), f.4.target == Some(p2e), f.1.translation.distance(p2pos), f.2.hp / f.2.max_hp.max(1.0)));
            info!("AUTOTEST p2 hit taken: {:.0} Schaden in {:.1} s game time, Leben {:.0}/{:.0}; Gegner {:?} ({})", run.taken, gt, hp.0, hp.1, foe, if run.taken > 0.0 { "ok" } else { "FAIL" });
            shot(&mut commands, &at, "p2_05_hit");
            let bag = partner.0.bag.iter().flatten().count();
            run.before = Some((character.level, character.xp, partner.0.level, partner.0.xp, cx.st.xp_gained, bag, partner.0.gold));
            if let Some((_, _, mut u, ..)) = run.foe.and_then(|f| foes.get_mut(f).ok()) {
                u.hp = u.hp.min(1.0);
            }
            if let Ok(mut h) = heroes.get_mut(p2e) {
                h.2.hp = h.2.max_hp;
            }
            run.dead_frames = 0;
            next = true;
        }
        // the foe falls to the second player: experience for both, spoils for each
        13 => {
            let dead = run.foe.and_then(|f| foes.get(f).ok()).is_none_or(|f| f.2.dead);
            if dead {
                run.dead_frames += 1;
            } else if gt > 1.0 && script.hold.is_empty() && frames % 4 == 0 {
                script.hold.push((Btn::RT, 0.12));
            }
            // (the experience reaches each hero a frame or two after the fall)
            if dead && run.dead_frames >= 4 && t > 1.0 || gt > 12.0 {
                if let Some((l1, x1, l2, x2, g0, bag0, gold0)) = run.before {
                    let bag = partner.0.bag.iter().flatten().count();
                    let gained = cx.st.xp_gained - g0;
                    info!(
                        "AUTOTEST xp: Spieler 1 Stufe {l1} EP {x1} -> Stufe {} EP {}; Spieler 2 Stufe {l2} EP {x2} -> Stufe {} EP {} (+{gained}); Spieler 2 Tötungen {}, Taschen {bag0} -> {bag}, Gold {gold0} -> {} ({})",
                        character.level,
                        character.xp,
                        partner.0.level,
                        partner.0.xp,
                        partner.0.kills,
                        partner.0.gold,
                        if gained > 0 && (character.xp != x1 || character.level != l1) { "ok" } else { "FAIL" }
                    );
                }
                next = true;
            }
        }
        // Start on the second player's controller: their menus, worked with their controller
        14 if ready(1.5) => {
            script.hold.push((Btn::Start, 0.12));
            next = true;
        }
        15 if (in_menu && frames >= 3 && t > 0.8) || t > 10.0 => {
            info!("AUTOTEST p2 menu open: {} p2_menu={} after {} frames ({})", in_menu, cx.coop.p2_menu, frames, if in_menu && cx.coop.p2_menu { "ok" } else { "FAIL" });
            shot(&mut commands, &at, "p2_06_menu_character");
            press(&mut at, Btn::RB);
            next = true;
        }
        16 if ready(1.5) => {
            shot(&mut commands, &at, "p2_07_menu_bags");
            press(&mut at, Btn::RB);
            next = true;
        }
        17 if ready(0.8) => {
            press(&mut at, Btn::RB);
            next = true;
        }
        18 if ready(1.5) => {
            let tab = cx.ms.as_ref().map(|m| m.tab);
            info!("AUTOTEST p2 menu page: {:?}, talents to spend {} ({})", tab, partner.0.skill_points_left(), if tab == Some(crate::ui::menu::Tab::Talents) { "ok" } else { "FAIL" });
            shot(&mut commands, &at, "p2_08_menu_talents");
            press(&mut at, Btn::B);
            next = true;
        }
        19 if (!in_menu && frames >= 3 && t > 0.8) || t > 8.0 => {
            let back = cx.play.as_ref().is_some_and(|p| *p.get() == PlayState::World) && !cx.coop.p2_menu;
            info!("AUTOTEST p2 menu closed: ({})", if back { "ok" } else { "FAIL" });
            script.hold.push((Btn::LB, 0.12));
            next = true;
        }
        20 if frames >= 2 => {
            let dodging = heroes.get(p2e).is_ok_and(|h| h.4.dodge_t > 0.0 || h.4.dodge_cd > 0.0);
            info!("AUTOTEST p2 dodge (LB): ({})", if dodging { "ok" } else { "FAIL" });
            next = true;
        }
        21 if ready(2.0) => {
            shot(&mut commands, &at, "p2_09_end");
            next = true;
        }
        22 if ready(1.5) => {
            info!("AUTOTEST done: coop2");
            cx.exit.write(AppExit::Success);
            next = true;
        }
        _ => {}
    }
    if next {
        run.step += 1;
        run.t = 0.0;
        run.gt = 0.0;
        run.frames = 0;
    }
}
