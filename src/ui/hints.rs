//! Contextual onboarding hints – each shown once per character, right when it matters.

use super::theme::*;
use crate::assets::GameAssets;
use crate::combat::ai::Enemy;
use crate::combat::{Player, Unit};
use crate::input::{Btn, Controls};
use crate::loot::Loot;
use crate::npc::NpcTag;
use crate::save::Character;
use crate::states::{AppState, PlayState};
use bevy::prelude::*;

#[derive(Component)]
struct HintRoot;

#[derive(Resource, Default)]
struct HintState {
    current: Option<(&'static str, f32)>,
    elapsed: f32,
}

struct HintDef {
    id: &'static str,
    title: &'static str,
    lines: &'static [(Btn, &'static str)],
    /// the same, told for the phone's touch controls
    touch: &'static [&'static str],
}

const HINTS: &[HintDef] = &[
    HintDef {
        id: "move",
        title: "Willkommen in Ascharon",
        lines: &[(Btn::L3, "Linker Stick: Bewegen"), (Btn::R3, "R3: Kamera näher oder weiter")],
        touch: &["Linke Bildschirmhälfte: Daumen ziehen zum Laufen", "Zwei Finger: Kamera näher oder weiter"],
    },
    HintDef {
        id: "talk",
        title: "Ein Auftrag wartet",
        lines: &[(Btn::A, "Gelbes ! über dem Kopf = neue Quest. Hingehen und A drücken.")],
        touch: &["Gelbes ! über dem Kopf = neue Quest. Hingehen und den Sprechen-Knopf antippen."],
    },
    HintDef {
        id: "target",
        title: "Kampf",
        lines: &[(Btn::RB, "Ziel wählen (Fertigkeiten wählen auch automatisch)"), (Btn::RT, "RT · X · Y · B: Fertigkeiten, dazwischen greift Ihr von selbst an")],
        touch: &["Großer Knopf unten rechts: Fertigkeit 1", "Runde Knöpfe daneben: weitere Fertigkeiten · Knopf „1/3“: andere Leiste", "Dazwischen greift Ihr von selbst an (abschaltbar in den Optionen)", "Auge-Knopf: nächstes Ziel"],
    },
    HintDef { id: "loot", title: "Beute!", lines: &[(Btn::A, "Über die Beute laufen: aufheben")], touch: &["Über leuchtende Beute laufen, Gold sammelt sich von selbst"] },
    HintDef {
        id: "potion",
        title: "Gefahr!",
        lines: &[(Btn::Up, "Heiltrank trinken"), (Btn::LB, "Ausweichrolle aus roten Markierungen")],
        touch: &["Grüner Trank unten: heilen", "Feder-Knopf: Ausweichrolle"],
    },
    HintDef {
        id: "dodge",
        title: "Rote Markierung!",
        lines: &[(Btn::LB, "Ausweichen! Rote Flächen kündigen starke Angriffe an.")],
        touch: &["Feder-Knopf: Ausweichen! Rote Flächen kündigen starke Angriffe an."],
    },
    HintDef { id: "quest_ready", title: "Quest erfüllt", lines: &[(Btn::Select, "Gelbes ? = abgeben. Die Karte zeigt, wo.")], touch: &["Gelbes ? = abgeben. Minikarte antippen: Karte"] },
    HintDef { id: "menu", title: "Ausrüstung & Fertigkeiten", lines: &[(Btn::Start, "Menü: Taschen, Leiste, Fertigkeiten, Quests")], touch: &["Menü-Knopf oben rechts (drei Striche): Taschen, Leiste, Fertigkeiten, Quests"] },
    HintDef { id: "talent", title: "Fertigkeitspunkt frei", lines: &[(Btn::Start, "Menü → Fertigkeiten: eine neue Fertigkeit lernen, dann unter Leiste auf einen Platz legen")], touch: &["Menü → Fertigkeiten: eine neue Fertigkeit lernen, dann unter Leiste auf einen Platz legen"] },
    HintDef { id: "skilltree_told", title: "Neuer Fertigkeitsbaum", lines: &[(Btn::Start, "Eure Punkte wurden im neuen Baum verteilt. Menü → Fertigkeiten: frei neu setzen (RT setzt alles zurück, kostenlos)")], touch: &["Eure Punkte wurden im neuen Baum verteilt. Menü → Fertigkeiten: frei neu setzen, kostenlos"] },
    HintDef { id: "mount", title: "Glutross", lines: &[(Btn::L3, "Reittier rufen (außerhalb des Kampfes)")], touch: &["Pfoten-Knopf unten: Reittier rufen (außerhalb des Kampfes)"] },
    HintDef {
        id: "spec",
        title: "Spezialisierung verfügbar",
        lines: &[(Btn::A, "Gildenmeisterin Odila in Kohlstatt lehrt die Wege der Meisterschaft"), (Btn::Start, "Menü → Talente → X: die drei Wege ansehen")],
        touch: &["Gildenmeisterin Odila in Kohlstatt lehrt die Wege der Meisterschaft", "Menü → Talente → „Spezialisierung“: die drei Wege ansehen"],
    },
    HintDef {
        id: "ascent",
        title: "Aufstieg verfügbar",
        lines: &[(Btn::A, "Gildenmeisterin Odila in Kohlstatt zeigt die Pfade des Aufstiegs"), (Btn::Start, "Menü → Talente → X → X: zweite Spezialisierung")],
        touch: &["Gildenmeisterin Odila in Kohlstatt zeigt die Pfade des Aufstiegs", "Menü → Talente → „Aufstieg“: zweite Spezialisierung"],
    },
    HintDef {
        id: "spec_points",
        title: "Spezialisierungspunkte",
        lines: &[(Btn::Start, "Menü → Talente → X: Euer Spezialisierungsbaum")],
        touch: &["Menü → Talente → „Spezialisierung“: Euer Spezialisierungsbaum"],
    },
];

fn def(id: &str) -> &'static HintDef {
    HINTS.iter().find(|h| h.id == id).unwrap()
}

#[allow(clippy::too_many_arguments)]
fn trigger_hints(
    mut st: ResMut<HintState>,
    mut character: ResMut<Character>,
    time: Res<Time<Real>>,
    player: Query<(&Transform, &Unit), With<Player>>,
    enemies: Query<(&Transform, &Unit), (With<Enemy>, Without<Player>)>,
    npcs: Query<(&Transform, &NpcTag), Without<Player>>,
    corpses: Query<(&Transform, &Loot), Without<Player>>,
    telegraphs: Query<&crate::vfx::TeleFill>,
    state: Res<State<PlayState>>,
    mut toasts: MessageWriter<crate::ui::Toast>,
    run: Option<Res<crate::dungeon::Run>>,
) {
    st.elapsed += time.delta_secs();
    // (Emberdawn: a new hero hears once what lies under the land)
    // (Emberdawn 3.0: only once the greeting has gone, so the two do not lie over each other)
    let greeted = character.tutorial_done.iter().any(|x| x == "move") && st.current.is_none();
    // (6.1: said below, the first time a hall is entered, not on the meadow before it)
    let _ = greeted;
    if st.elapsed > 2.5 && run.is_some() && *state.get() == PlayState::World && !character.tutorial_done.iter().any(|x| x == "intro_depths") {
        let c = character.bypass_change_detection();
        c.tutorial_done.push("intro_depths".into());
        toasts.write(crate::ui::Toast::banner(
            "Die Aschentiefen",
            "Unter Ascharon glimmt es. Die alten Gewölbe ordnen sich bei jedem Besuch neu, und hinter ihren Meistern öffnet sich ein Glutriss – tiefer, immer tiefer.",
        ));
    }
    // (the greeting out in the land ends as one goes down into a dungeon)
    if run.is_some() && st.current.is_some_and(|c| c.0 == "move") {
        st.current = None;
    }
    if let Some((_, t)) = st.current.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            st.current = None;
        }
        return;
    }
    if *state.get() != PlayState::World || st.elapsed < 1.5 {
        return;
    }
    let Ok((ptf, pu)) = player.single() else { return };
    let done = |c: &Character, id: &str| c.tutorial_done.iter().any(|x| x == id);
    let c = character.bypass_change_detection();
    let p = ptf.translation;
    let mut want: Option<&'static str> = None;
    if !done(c, "move") {
        // (Emberdawn: the greeting and the camera stick belong to the open land, not to a dungeon)
        if run.is_none() {
            want = Some("move");
        }
    } else if !done(c, "talk") && c.quests.is_empty() && c.done.is_empty() && st.elapsed > 9.0 && crate::data::dungeons::at(Vec2::new(p.x, p.z)).is_none() {
        if npcs.iter().any(|(t, tag)| t.translation.distance(p) < 25.0 && !crate::quests::offers(c, tag.0).is_empty()) {
            want = Some("talk");
        }
    } else if !done(c, "target") && enemies.iter().any(|(t, u)| !u.dead && t.translation.distance(p) < 26.0) {
        want = Some("target");
    } else if !done(c, "loot") && corpses.iter().any(|(t, l)| !l.is_empty() && t.translation.distance(p) < 14.0) {
        want = Some("loot");
    } else if !done(c, "potion") && pu.hp_frac() < 0.45 && pu.in_combat() {
        want = Some("potion");
    } else if !done(c, "dodge") && !telegraphs.is_empty() {
        want = Some("dodge");
    } else if !done(c, "quest_ready") && c.quests.iter().any(|q| crate::quests::objectives_done(c, q.id)) {
        want = Some("quest_ready");
    } else if !done(c, "menu") && c.done.len() >= 2 {
        want = Some("menu");
    } else if c.tutorial_done.iter().any(|x| x == "skilltree_regiven") && !done(c, "skilltree_told") {
        // (an old save given the skill tree: said once; `skilltree_told` marks it as said)
        want = Some("skilltree_told");
    } else if !done(c, "talent") && c.level >= 3 && c.skill_points_left() > 0 {
        want = Some("talent");
    } else if !done(c, "mount") && c.has_mount {
        want = Some("mount");
    }
    // (Emberdawn 3.2: specialisations and ascents are gone, and so are their hints)
    if let Some(id) = want {
        c.tutorial_done.push(id.to_string());
        st.current = Some((id, if id == "move" { 9.0 } else { 7.5 }));
    }
}

fn draw_hint(
    mut commands: Commands,
    st: Res<HintState>,
    roots: Query<Entity, With<HintRoot>>,
    ga: Res<GameAssets>,
    controls: Res<Controls>,
    mut last: Local<Option<&'static str>>,
    state: Res<State<PlayState>>,
) {
    let cur = if *state.get() == PlayState::World { st.current.map(|c| c.0) } else { None };
    if cur == *last {
        return;
    }
    *last = cur;
    for r in &roots {
        commands.entity(r).try_despawn();
    }
    let Some(id) = cur else { return };
    let h = def(id);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(16),
                top: px(if crate::platform::is_phone() { 118 } else { 150 }),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(12)),
                border: UiRect::left(px(3)),
                border_radius: BorderRadius::all(px(8)),
                max_width: px(380),
                ..default()
            },
            BackgroundColor(INDIGO_SOFT),
            BorderColor::all(GOLD_HI),
            GlobalZIndex(30),
            HintRoot,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|p| {
            p.spawn(text(&ga, h.title, FontKind::Title, 17.0, GOLD_HI));
            if crate::platform::is_phone() {
                for line in h.touch {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn((Node { width: px(8), height: px(8), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(GOLD_HI)));
                        r.spawn(text(&ga, *line, FontKind::Ui, 15.0, PARCH));
                    });
                }
            } else {
                for (b, line) in h.lines {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        badge(r, &ga, *b, controls.device, 22.0);
                        r.spawn(text(&ga, *line, FontKind::Ui, 15.0, PARCH));
                    });
                }
            }
        });
}

pub struct HintsPlugin;

impl Plugin for HintsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HintState>()
            .add_systems(OnEnter(AppState::Playing), |mut st: ResMut<HintState>| *st = HintState::default())
            .add_systems(Update, (trigger_hints, draw_hint).chain().run_if(in_state(AppState::Playing)));
    }
}
