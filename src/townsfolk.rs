//! Life in the towns: townsfolk walking their rounds (the well, the stalls, the doors, the gates) along the streets and
//! stopping there a while; the people with a place of their own busy at it and turning to the hero who comes near; and
//! a word now and then to someone passing by.

use crate::assets::Anim;
use crate::combat::Player;
use crate::data::CharModel;
use crate::models::{self, AnimCtl, Look, ProcAssets};
use crate::npc::NpcTag;
use crate::states::{AppState, PlayState};
use crate::util::srgb_hex;
use crate::world::terrain::Terrain;
use crate::world::town_plan::{plans, TownPlan};
use bevy::prelude::*;

/// Someone of a town without a quest: they walk from place to place and stay a while.
#[derive(Component)]
pub struct Townsperson {
    pub town: usize,
    path: Vec<Vec2>,
    wait: f32,
    speed: f32,
    seed: u32,
}

/// A word said, over someone's head, for a little while.
#[derive(Component)]
struct Bubble {
    over: Entity,
    life: f32,
}

/// When each named person may next speak (and turn), so that they do not chatter.
#[derive(Component, Default)]
pub struct Chatter {
    cd: f32,
    work: f32,
}

#[derive(Resource, Default)]
struct BubbleClock(f32);

fn rnd(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed % 10_000) as f32 / 10_000.0
}

impl TownPlan {
    /// The way from one place in town to another along its streets: onto the nearest street, the shortest way along
    /// the streets (through where they meet) to the street nearest the place, and up to it.
    pub fn route(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let near = |p: Vec2| -> Option<(usize, Vec2)> {
            self.edges
                .iter()
                .enumerate()
                .map(|(i, (a, b))| (i, crate::world::town_plan::foot(p, self.nodes[*a], self.nodes[*b])))
                .min_by(|x, y| x.1.distance(p).partial_cmp(&y.1.distance(p)).unwrap())
        };
        let (Some((ef, pf)), Some((et, pt))) = (near(from), near(to)) else { return vec![to] };
        if ef == et {
            return vec![pf, pt, to];
        }
        // (the shortest ways from where it comes onto the streets to every meeting of them)
        let n = self.nodes.len();
        let mut dist = vec![f32::MAX; n];
        let mut prev = vec![usize::MAX; n];
        let mut done = vec![false; n];
        let (a, b) = self.edges[ef];
        dist[a] = pf.distance(self.nodes[a]);
        dist[b] = pf.distance(self.nodes[b]);
        while let Some(k) = (0..n).filter(|k| !done[*k] && dist[*k] < f32::MAX).min_by(|x, y| dist[*x].partial_cmp(&dist[*y]).unwrap()) {
            done[k] = true;
            for (x, y) in &self.edges {
                let o = if *x == k {
                    *y
                } else if *y == k {
                    *x
                } else {
                    continue;
                };
                let d = dist[k] + self.nodes[k].distance(self.nodes[o]);
                if d < dist[o] {
                    dist[o] = d;
                    prev[o] = k;
                }
            }
        }
        let (c, d) = self.edges[et];
        let Some(mut k) = [c, d].into_iter().filter(|k| dist[*k] < f32::MAX).min_by(|x, y| {
            (dist[*x] + self.nodes[*x].distance(pt)).partial_cmp(&(dist[*y] + self.nodes[*y].distance(pt))).unwrap()
        }) else {
            return vec![pf, pt, to];
        };
        let mut way = Vec::new();
        while k != usize::MAX {
            way.push(self.nodes[k]);
            k = prev[k];
        }
        way.reverse();
        let mut out = vec![pf];
        out.extend(way);
        out.extend([pt, to]);
        out.dedup_by(|a, b| a.distance(*b) < 0.01);
        out
    }
}

const FOLK_MODELS: [CharModel; 5] = [CharModel::Rogue, CharModel::Barbarian, CharModel::Knight, CharModel::Mage, CharModel::RogueHooded];
const FOLK_TINTS: [u32; 10] = [0x8a5a3c, 0x4f6d8f, 0x7a8a4a, 0x9a4a3a, 0x6a5a8a, 0xb08a4a, 0x5a7a7a, 0x8a6a6a, 0x4a5a3a, 0xa07a5a];

/// The townsfolk of one town (when the town is raised: see `world::towns::stream_towns`).
pub fn spawn_folk_of(commands: &mut Commands, server: &AssetServer, pa: &ProcAssets, meshes: &mut Assets<Mesh>, terrain: &Terrain, ti: usize) {
    let Some(plan) = plans().get(ti) else { return };
    if plan.pois.is_empty() {
        return;
    }
    let n = (4 + plan.buildings.len() / 4).min(10);
    let mut seed = 977 * (ti as u32 + 3);
    for k in 0..n {
        let at = plan.pois[(rnd(&mut seed) * plan.pois.len() as f32) as usize % plan.pois.len()];
        let at = at + Vec2::new(rnd(&mut seed) - 0.5, rnd(&mut seed) - 0.5) * 3.0;
        let y = terrain.height(at.x, at.y);
        let e = commands
            .spawn((
                Townsperson { town: ti, path: vec![], wait: rnd(&mut seed) * 6.0, speed: 1.2 + rnd(&mut seed) * 0.5, seed: seed ^ (k as u32 * 7919) },
                Chatter::default(),
                AnimCtl { rate: 1.0, ..default() },
                Transform::from_xyz(at.x, y, at.y).with_rotation(Quat::from_rotation_y(rnd(&mut seed) * 6.28)),
                Visibility::default(),
                DespawnOnExit(AppState::Playing),
            ))
            .id();
        let model = FOLK_MODELS[(rnd(&mut seed) * 5.0) as usize % 5];
        let tint = FOLK_TINTS[(rnd(&mut seed) * 10.0) as usize % 10];
        let size = 0.9 + rnd(&mut seed) * 0.12;
        // (each of their own: skin, hair, a beard, their clothes)
        let app = crate::appearance::Appearance::from_seed(seed as u64 * 40503 + k as u64);
        let gear = crate::gear::npc_gear(&app, model, vec![], Some(srgb_hex(tint).to_linear()), meshes);
        models::spawn_visual(commands, server, e, model, size, Look { show: vec![], tint: None, glow: None, ghost: false, skin: 0, gear: Some(std::sync::Arc::new(gear)) }, pa, meshes);
    }
}

/// They walk their rounds: to a place, a while there, and on to the next. Far from the hero they rest (nobody sees).
fn walk_rounds(time: Res<Time>, terrain: Res<Terrain>, player: Query<&Transform, (With<Player>, Without<Townsperson>)>, mut q: Query<(&mut Townsperson, &mut Transform, &mut AnimCtl)>) {
    let dt = time.delta_secs();
    let Ok(ptf) = player.single() else { return };
    let pp = Vec2::new(ptf.translation.x, ptf.translation.z);
    let all = plans();
    for (mut tp, mut tf, mut anim) in &mut q {
        let here = Vec2::new(tf.translation.x, tf.translation.z);
        if here.distance(pp) > 140.0 {
            anim.speed = 0.0;
            continue;
        }
        let plan = &all[tp.town];
        if tp.path.is_empty() {
            anim.speed = 0.0;
            tp.wait -= dt;
            if tp.wait <= 0.0 {
                let mut seed = tp.seed;
                let to = plan.pois[(rnd(&mut seed) * plan.pois.len() as f32) as usize % plan.pois.len()];
                let to = to + Vec2::new(rnd(&mut seed) - 0.5, rnd(&mut seed) - 0.5) * 2.5;
                tp.path = plan.route(here, to);
                tp.wait = 4.0 + rnd(&mut seed) * 9.0;
                tp.seed = seed;
            }
            continue;
        }
        let goal = tp.path[0];
        let d = goal - here;
        let step = tp.speed * dt;
        if d.length() <= step.max(0.15) {
            tp.path.remove(0);
            if tp.path.is_empty() {
                // (arrived: a moment's work or a look round)
                let mut seed = tp.seed;
                anim.play = Some(if rnd(&mut seed) < 0.5 { Anim::Interact } else { Anim::Use });
                tp.seed = seed;
            }
            continue;
        }
        let dir = d / d.length();
        let next = here + dir * step;
        tf.translation = Vec3::new(next.x, terrain.height(next.x, next.y), next.y);
        let want = Quat::from_rotation_y(dir.x.atan2(dir.y));
        tf.rotation = tf.rotation.slerp(want, (dt * 8.0).min(1.0));
        anim.speed = tp.speed;
    }
}

/// The people with a place of their own: they turn to the hero who comes near, and back to their work after; now and
/// then they do something with their hands.
fn named_at_work(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<NpcTag>)>,
    mut q: Query<(&NpcTag, &mut Transform, &mut AnimCtl, Option<&mut Chatter>, Entity)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let Ok(ptf) = player.single() else { return };
    for (tag, mut tf, mut anim, chatter, e) in &mut q {
        let Some(mut ch) = chatter else {
            commands.entity(e).try_insert(Chatter { cd: 0.0, work: 3.0 + (tag.0 as u32 % 7) as f32 });
            continue;
        };
        let d = Vec2::new(ptf.translation.x - tf.translation.x, ptf.translation.z - tf.translation.z);
        let home = crate::data::npcs::yaw(tag.0);
        let want = if d.length() < 7.0 { d.x.atan2(d.y) } else { home };
        tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(want), (dt * 3.0).min(1.0));
        ch.work -= dt;
        if ch.work <= 0.0 && d.length() > 4.0 {
            ch.work = 7.0 + (tag.0 as u32 % 5) as f32 * 1.7;
            anim.play = Some(if (tag.0 as u32).is_multiple_of(2) { Anim::Use } else { Anim::Interact });
        }
    }
}

// (lines that fit every town; what only fits one town goes in its own list below)
const LINES: &[&str] = &[
    "Kommt gut durch die Asche, Fremder!",
    "Heute Nacht hat der Boden wieder geglimmt.",
    "Ein Nagel kostet bald so viel wie ein Huhn.",
    "Bleibt draußen auf dem Weg, hört Ihr?",
    "Keine Zeit! Die Asche fegt sich nicht selbst.",
    "Ein Glutgeweckter? Bei uns? Sieh an.",
    "Auf den Straßen holt man sich jetzt mehr als Staub.",
    "Mein Vetter zog fort, als die Ernte grau wurde. Kein Wort seither.",
    "Ordentlicher Stahl an Eurer Seite.",
    "Morgen ist Markt. Viel gibt es nicht.",
];

fn town_line(town: usize, k: usize) -> &'static str {
    let own: &[&str] = match plans().get(town).map(|p| p.hub) {
        Some(crate::world::layout::HubId::Glutfeste) => &["Bei Schlacke und Amboss!", "Die Esse kocht heute wieder.", "Bier muss sein. Wasser kocht hier oder stinkt."],
        Some(crate::world::layout::HubId::Reifwacht) => &["Kalt. Wie immer.", "Der Boden wärmt nicht mehr. Met schon.", "Der Gletscher ist wieder ein Stück näher."],
        Some(crate::world::layout::HubId::Sturmhafen) => &["Salz in der Luft und Ruß im Netz.", "Der Fang kam wieder grau herauf.", "Seit das Feuer am Kap aus ist, schlaf ich schlecht."],
        Some(crate::world::layout::HubId::Nebelfurt) => &["Nicht von den Bohlen treten, Fremder.", "Im Qualm sieht man Lichter. Geht ihnen nicht nach.", "Die Glocke der Abtei läutet wieder. Keiner zieht sie."],
        Some(crate::world::layout::HubId::Dornwacht) => &["Leiser. Der Wald hat Ohren.", "Die Knorrlinge schlagen jetzt zu.", "Nachts glimmt es bei der Rußgruft. Ich schau nicht hin."],
        Some(crate::world::layout::HubId::Bernsteinwacht) => &["Die Raptoren laufen jetzt durchs Feuer. Durchs Feuer!", "Die Herden bleiben im Pferch. Das Futter nicht lange.", "Wieder ein Funke im Gras heute früh. Faustgroß."],
        Some(crate::world::layout::HubId::Drachenhort) => &["Schaut nachts nicht zu lang nach oben.", "Brandschwinge hat wieder einen Hof geholt.", "Hier steht neben jedem Bett ein Eimer Wasser. Neben meinem zwei."],
        Some(crate::world::layout::HubId::Smaragdhain) => &["Der Hain grüßt Euch, Fremder.", "Fasst nichts an, was glimmt.", "Gestern war der Pfad noch frei. Heute Ranken."],
        Some(crate::world::layout::HubId::Sandmark) => &["Wasser? Dalia hat nur noch Schnaps.", "Der Sand backt zu Glas. Hört Ihr es?", "Glitzert's im Becher: weg damit."],
        Some(crate::world::layout::HubId::Windhorst) => &["Haltet den Hut fest, hier zieht es.", "Der Wind hat wieder einen Stein geholt. Samt Ziege.", "Glimmt der Riss, bleibt man im Haus.", "Asche auf der Saat, Asche auf dem Dörrfisch. Was isst man da?"],
        Some(crate::world::layout::HubId::Farnwacht) => &["Hört Ihr sie trompeten? Die Herde sucht Wärme.", "Die Steine werden kalt.", "Geht nie zwischen eine Hornbullenkuh und ihr Kalb!", "Die Palisade hält. Bisher."],
        Some(crate::world::layout::HubId::Myzelheim) => &["Atmet flach. Die Sporen fliegen heute schwarz.", "Mein Brot schimmelt schwarz statt grün.", "Schaut nicht zu lang in den Schlund. Er zieht.", "Die Ameisen graben jetzt bis unter die Stadt."],
        Some(crate::world::layout::HubId::Prismenhall) => &["Das Summen? Das sind die Wände. Die Glut brummt.", "Seit die Reben erfroren, gibt es nur Nektar.", "Der Dom klingt schief. Seit einem Mond.", "Fasst keine Scherben an. Die schneiden durch jeden Handschuh."],
        Some(crate::world::layout::HubId::Sternenanker) => &["Nicht nach unten sehen.", "Nachts fallen kalte Funken. Castor sammelt sie ein.", "Gestern stieg etwas aus der Tiefe. Nur ein Umriss.", "Wer von der Brücke tritt, fällt bis zur Glut."],
        _ => &[
            "Kohlstatt grüßt Euch!",
            "Garrik nimmt jeden, der sich hinabtraut.",
            "Koljas Großvater grub den Brunnen. Der schmeckte nur nach Stein.",
            "Im Rußwald sollen nachts die Stämme glimmen.",
            "Mein Vetter ging zur Küste. Dort ist das Feuer aus, heißt es.",
        ],
    };
    if k % 3 == 0 {
        own[k / 3 % own.len()]
    } else {
        LINES[k % LINES.len()]
    }
}

/// A townsperson the hero walks past says a word (not too often, and only one at a time).
#[allow(clippy::type_complexity)]
fn barks(
    mut commands: Commands,
    time: Res<Time>,
    mut clock: ResMut<BubbleClock>,
    ga: Res<crate::assets::GameAssets>,
    player: Query<&Transform, (With<Player>, Without<Townsperson>)>,
    mut folk: Query<(Entity, &Transform, &Townsperson, &mut Chatter)>,
) {
    let dt = time.delta_secs();
    clock.0 -= dt;
    let Ok(ptf) = player.single() else { return };
    for (_, _, _, mut ch) in &mut folk {
        ch.cd -= dt;
    }
    if clock.0 > 0.0 {
        return;
    }
    for (e, tf, tp, mut ch) in &mut folk {
        if ch.cd > 0.0 || tf.translation.distance(ptf.translation) > 5.5 {
            continue;
        }
        ch.cd = 45.0;
        clock.0 = 9.0;
        let k = (tp.seed % 97) as usize + (time.elapsed_secs() as usize % 13);
        commands.spawn((
            Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(10), px(5)), border_radius: BorderRadius::all(px(10)), max_width: px(260), ..default() },
            BackgroundColor(Color::srgba(0.98, 0.95, 0.86, 0.92)),
            GlobalZIndex(20),
            Bubble { over: e, life: 3.6 },
            DespawnOnExit(AppState::Playing),
            Pickable::IGNORE,
        ))
        .with_children(|b| {
            b.spawn(crate::ui::theme::text(&ga, town_line(tp.town, k), crate::ui::theme::FontKind::Ui, 14.0, Color::srgb(0.18, 0.12, 0.08)));
        });
        break;
    }
}

fn bubbles(
    mut commands: Commands,
    time: Res<Time>,
    cam: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    over: Query<&GlobalTransform>,
    mut q: Query<(Entity, &mut Bubble, &mut Node, &mut Visibility)>,
    ui_scale: Res<UiScale>,
    state: Res<State<PlayState>>,
) {
    let Ok((cam, ctf)) = cam.single() else { return };
    for (e, mut b, mut n, mut vis) in &mut q {
        b.life -= time.delta_secs();
        let Ok(gt) = over.get(b.over) else {
            commands.entity(e).try_despawn();
            continue;
        };
        if b.life <= 0.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        *vis = if *state.get() == PlayState::World { Visibility::Inherited } else { Visibility::Hidden };
        if let Ok(v) = cam.world_to_viewport(ctf, gt.translation() + Vec3::Y * 2.5) {
            let v = v / ui_scale.0;
            n.left = px(v.x - 60.0);
            n.top = px(v.y - 30.0);
        }
    }
}

pub struct TownsfolkPlugin;

impl Plugin for TownsfolkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BubbleClock>()
            .add_systems(Update, (walk_rounds, named_at_work, barks, bubbles).run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A way through town ends where it was asked to, and keeps to the streets on the way.
    #[test]
    fn routes_reach() {
        for plan in plans() {
            for (i, a) in plan.pois.iter().enumerate() {
                let b = plan.pois[(i * 7 + 3) % plan.pois.len()];
                let r = plan.route(*a, b);
                assert!(r.last().unwrap().distance(b) < 0.01);
                for p in &r[..r.len() - 1] {
                    let off = plan.streets.iter().map(|(s0, s1)| p.distance(crate::world::town_plan::foot(*p, *s0, *s1))).fold(f32::MAX, f32::min);
                    assert!(off < 1.5, "{:?}: a way from {a:?} to {b:?} leaves the streets at {p:?}", plan.hub);
                }
            }
        }
    }
}
