//! Achievements – long-term goals shown in the character screen.

use crate::audio::Sfx;
use crate::data::quests::{Q, QUESTS};
use crate::data::dungeons::DungeonId;
use crate::data::Rarity;
use crate::save::Character;
use crate::states::AppState;
use crate::ui::Toast;
use crate::world::layout::{ZoneId, LANDMARKS};
use bevy::prelude::*;

pub struct AchievementDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub check: fn(&Character) -> bool,
}

/// For every quest (by its id): no longer to be had, because the other way of a choice was taken (or a quest it needs
/// was so closed). Worked out once for all quests, each looked at once.
fn closed_all(c: &Character) -> Vec<bool> {
    fn walk(c: &Character, q: Q, memo: &mut [Option<bool>]) -> bool {
        if let Some(v) = memo[q as usize] {
            return v;
        }
        // (a quest done is not closed, and the walk back along a chain ends there)
        memo[q as usize] = Some(false);
        let v = !c.quest_done(q) && (crate::quests::chosen_otherwise(c, q) || crate::data::quests::def(q).prereq.iter().any(|p| walk(c, *p, memo)));
        memo[q as usize] = Some(v);
        v
    }
    let n = QUESTS.iter().map(|d| d.id as usize).max().unwrap_or(0) + 1;
    let mut memo = vec![None; n];
    for d in QUESTS {
        walk(c, d.id, &mut memo);
    }
    memo.into_iter().map(|v| v.unwrap_or(false)).collect()
}

/// Every quest of this zone is done ("loremaster" of a zone).
fn zone_done(c: &Character, z: ZoneId) -> bool {
    // (the Glutpfad's quests are listed under the first valley but are won in heroic dungeons from level 30 on: not
    // part of any land's own tale)
    // (nor are the daily quests: they are done again every day, never for good)
    let mine = |d: &&crate::data::quests::QuestDef| d.zone == z && !d.daily && !matches!(d.id, Q::EmberPath | Q::EmberPathMaster);
    if QUESTS.iter().filter(mine).all(|d| c.quest_done(d.id)) {
        return true;
    }
    let closed = closed_all(c);
    QUESTS.iter().filter(mine).all(|d| c.quest_done(d.id) || closed[d.id as usize])
}

/// Standing with the Splitterwacht reached at least this much (Ruf).
fn rep_at(c: &Character, rank: &str) -> bool {
    crate::data::quests::REP_RANKS.iter().find(|r| r.1 == rank).is_some_and(|r| c.rep >= r.0)
}

/// Standing with the Dämmerwacht reached at least this much (Ruf).
fn mark_rep_at(c: &Character, rank: &str) -> bool {
    crate::data::quests::REP_RANKS.iter().find(|r| r.1 == rank).is_some_and(|r| c.rep_mark >= r.0)
}

fn cleared(c: &Character, id: DungeonId) -> bool {
    c.dungeons.iter().any(|r| r.id == id && (r.normal > 0 || r.heroic > 0 || r.best > 0))
}

fn halls_cleared(c: &Character) -> usize {
    crate::data::dungeons::DUNGEONS.iter().filter(|d| cleared(c, d.id)).count()
}

fn best_path(c: &Character) -> u32 {
    c.dungeons.iter().map(|r| r.best).max().unwrap_or(0)
}

fn has_rarity(c: &Character, r: Rarity) -> bool {
    c.equipment.iter().chain(c.bag.iter()).flatten().any(|i| i.rarity >= r)
}

pub static ACHIEVEMENTS: &[AchievementDef] = &[
    AchievementDef { id: "first_quest", name: "Der erste Funke", desc: "Schließt Eure erste Quest ab.", check: |c| !c.done.is_empty() },
    // (Emberdawn: the depths below the halls)
    AchievementDef { id: "depth3", name: "Durch den Glutriss", desc: "Bezwingt einen Dungeon in Tiefe 3.", check: |c| c.dungeons.iter().any(|r| r.deepest >= 3) },
    AchievementDef { id: "depth7", name: "Wo die Asche glüht", desc: "Bezwingt einen Dungeon in Tiefe 7.", check: |c| c.dungeons.iter().any(|r| r.deepest >= 7) },
    AchievementDef { id: "depth12", name: "Herz der Aschentiefen", desc: "Bezwingt einen Dungeon in Tiefe 12.", check: |c| c.dungeons.iter().any(|r| r.deepest >= 12) },
    AchievementDef { id: "lvl10", name: "Halber Weg", desc: "Erreicht Stufe 10.", check: |c| c.level >= 10 },
    AchievementDef { id: "lvl20", name: "Glutgeweiht", desc: "Erreicht Stufe 20.", check: |c| c.level >= 20 },
    AchievementDef { id: "lvl30", name: "Meister der Glut", desc: "Erreicht Stufe 30.", check: |c| c.level >= 30 },
    AchievementDef { id: "lvl40", name: "Legende von Aldmere", desc: "Erreicht Stufe 40.", check: |c| c.level >= 40 },
    AchievementDef { id: "lvl50", name: "Held der Splitterlande", desc: "Erreicht Stufe 50.", check: |c| c.level >= 50 },
    AchievementDef { id: "lvl55", name: "Wanderer der Dämmermark", desc: "Erreicht Stufe 55.", check: |c| c.level >= 55 },
    AchievementDef { id: "lvl60", name: "Bezwinger der Dämmerung", desc: "Erreicht Stufe 60.", check: |c| c.level >= 60 },
    AchievementDef { id: "newlands", name: "Jenseits der Hälse", desc: "Betretet die Bernsteinsteppe und die Smaragdwildnis.", check: |c| c.hubs.contains(&crate::world::layout::HubId::Bernsteinwacht) && c.hubs.contains(&crate::world::layout::HubId::Smaragdhain) },
    AchievementDef { id: "kills100", name: "Wächter des Tals", desc: "Besiegt 100 Gegner.", check: |c| c.kills >= 100 },
    AchievementDef { id: "kills500", name: "Schrecken der Wildnis", desc: "Besiegt 500 Gegner.", check: |c| c.kills >= 500 },
    AchievementDef { id: "grubbel", name: "Schlammkönig gestürzt", desc: "Besiegt Grubbel.", check: |c| c.quest_done(Q::Grubbel) },
    AchievementDef { id: "altgrimm", name: "Legende von Herdmoor", desc: "Erlegt Altgrimm.", check: |c| c.quest_done(Q::Altgrimm) },
    AchievementDef { id: "crypt", name: "Die Gruft ist still", desc: "Besiegt alle drei Wächter der Hohlen Gruft.", check: |c| c.quest_done(Q::HollowCrypt) },
    AchievementDef { id: "mount", name: "Glutreiter", desc: "Erhaltet das Glutross.", check: |c| c.has_mount },
    AchievementDef { id: "stable3", name: "Stallbesitzer", desc: "Besitzt drei Reittiere.", check: |c| crate::data::mounts::count(c) >= 3 },
    AchievementDef { id: "dragonrider", name: "Drachenreiter", desc: "Sattelt den Jungdrachen.", check: |c| c.mounts.iter().any(|m| m == "glutdrache") },
    AchievementDef { id: "shards", name: "Splitter der Krone", desc: "Sammelt alle drei Splitter der Glutkrone.", check: |c| c.shards() >= 3 },
    AchievementDef { id: "victory", name: "Die Glut brennt wieder", desc: "Besiegt Malvoren den Schleiergeborenen.", check: |c| c.quest_done(Q::Malvoren) },
    AchievementDef { id: "explorer", name: "Kartograf von Aldmere", desc: "Entdeckt alle Orte.", check: |c| c.landmarks.len() >= LANDMARKS.len() },
    AchievementDef { id: "rare", name: "Blauer Schimmer", desc: "Besitzt einen seltenen Gegenstand.", check: |c| has_rarity(c, Rarity::Rare) },
    AchievementDef { id: "epic", name: "Violettes Wunder", desc: "Besitzt einen epischen Gegenstand.", check: |c| has_rarity(c, Rarity::Epic) },
    AchievementDef { id: "ravenheart", name: "Ende eines Freibeuters", desc: "Besiegt Kapitän Rabenherz.", check: |c| c.quest_done(Q::Ravenheart) },
    AchievementDef { id: "surfmother", name: "Die Brandung schweigt", desc: "Besiegt die Mutter der Brandung.", check: |c| c.quest_done(Q::SurfMother) },
    AchievementDef { id: "bogmother", name: "Holzfäller des Moores", desc: "Fällt die Sumpfmutter.", check: |c| c.quest_done(Q::BogMother) },
    AchievementDef { id: "vael", name: "Schattenbrecher", desc: "Besiegt Schattenfürst Vael.", check: |c| c.quest_done(Q::Vael) },
    AchievementDef { id: "lore_meadow", name: "Held des Morgentau-Tals", desc: "Schließt jede Quest im Morgentau-Tal ab.", check: |c| zone_done(c, ZoneId::Meadow) },
    AchievementDef { id: "lore_forest", name: "Held des Flüsterwalds", desc: "Schließt jede Quest im Flüsterwald ab.", check: |c| zone_done(c, ZoneId::Forest) },
    AchievementDef { id: "lore_coast", name: "Held der Sturmküste", desc: "Schließt jede Quest an der Sturmküste ab.", check: |c| zone_done(c, ZoneId::Coast) },
    AchievementDef { id: "lore_ashen", name: "Held der Aschenöde", desc: "Schließt jede Quest in der Aschenöde ab.", check: |c| zone_done(c, ZoneId::Ashen) },
    AchievementDef { id: "lore_frost", name: "Held der Frostgipfel", desc: "Schließt jede Quest in den Frostgipfeln ab.", check: |c| zone_done(c, ZoneId::Frost) },
    AchievementDef { id: "lore_moor", name: "Held des Schattenmoors", desc: "Schließt jede Quest im Schattenmoor ab.", check: |c| zone_done(c, ZoneId::Moor) },
    AchievementDef { id: "all_quests", name: "Freund aller", desc: "Schließt jede Quest ab.", check: |c| {
        let closed = closed_all(c);
        QUESTS.iter().filter(|d| !d.daily).all(|d| c.quest_done(d.id) || closed[d.id as usize])
    } },
    AchievementDef { id: "rich", name: "Prall gefüllt", desc: "Besitzt 1 Gold.", check: |c| c.gold >= 10_000 },
    // ---------------------------------------------------------------- the dungeons and the ember path
    AchievementDef { id: "guild", name: "Gildenmitglied", desc: "Tretet der Abenteurergilde bei.", check: |c| c.quest_done(Q::Guild) },
    AchievementDef { id: "dg_grotto", name: "Salzbezwinger", desc: "Bezwingt die Salzgrotte.", check: |c| cleared(c, DungeonId::Grotto) },
    AchievementDef { id: "dg_forge", name: "Hüter des Funkens", desc: "Bezwingt die Glutschmiede.", check: |c| cleared(c, DungeonId::Forge) },
    AchievementDef { id: "dg_frost", name: "Eisbrecher", desc: "Bezwingt die Eisherzkaverne.", check: |c| cleared(c, DungeonId::Frost) },
    AchievementDef { id: "dg_veil", name: "Schleierzerreißer", desc: "Bezwingt die Schleierfeste.", check: |c| cleared(c, DungeonId::Veil) },
    AchievementDef { id: "dg_ten", name: "Hallenwanderer", desc: "Bezwingt zehn verschiedene Dungeons.", check: |c| halls_cleared(c) >= 10 },
    AchievementDef { id: "dg_all", name: "Herr der Tiefen", desc: "Bezwingt alle Dungeons der Welt.", check: |c| halls_cleared(c) >= crate::data::dungeons::DUNGEONS.len() },
    AchievementDef { id: "heroic", name: "Heroisch", desc: "Bezwingt einen Dungeon auf Heroisch.", check: |c| c.dungeons.iter().any(|r| r.heroic > 0) },
    AchievementDef { id: "heroic_all", name: "Meister des Glutpfads", desc: "Bezwingt alle vier Dungeons heroisch.", check: |c| c.quest_done(Q::EmberPathMaster) },
    AchievementDef { id: "path5", name: "Glutpfadläufer", desc: "Bezwingt Glutpfad 5 in der Zeit.", check: |c| best_path(c) >= 5 },
    AchievementDef { id: "path10", name: "Glutpfadstürmer", desc: "Bezwingt Glutpfad 10 in der Zeit.", check: |c| best_path(c) >= 10 },
    AchievementDef { id: "path15", name: "Funkenträger", desc: "Bezwingt Glutpfad 15 in der Zeit.", check: |c| best_path(c) >= 15 },
    AchievementDef { id: "path20", name: "Glutlegende", desc: "Bezwingt Glutpfad 20 in der Zeit.", check: |c| best_path(c) >= 20 },
    AchievementDef { id: "bond5", name: "Waffenbrüder", desc: "Erreicht Bund 5 mit einem Gefährten.", check: |c| crate::party::COMPANIONS.iter().any(|p| crate::party::bond_level(c, p.id) >= 5) },
    AchievementDef { id: "bond10", name: "Unzertrennlich", desc: "Erreicht Bund 10 mit einem Gefährten.", check: |c| crate::party::COMPANIONS.iter().any(|p| crate::party::bond_level(c, p.id) >= 10) },
    AchievementDef { id: "ilvl45", name: "In Glut geschmiedet", desc: "Tragt ein Teil mit Gegenstandsstufe 45 oder mehr.", check: |c| c.equipment.iter().flatten().any(|i| i.ilvl >= 45) },
    AchievementDef { id: "ilvl60", name: "Unvergleichlich", desc: "Tragt ein Teil mit Gegenstandsstufe 60 oder mehr.", check: |c| c.equipment.iter().flatten().any(|i| i.ilvl >= 60) },
    AchievementDef { id: "legendary", name: "Orangenes Leuchten", desc: "Besitzt einen legendären Gegenstand.", check: |c| has_rarity(c, Rarity::Legendary) },
    // ---- die Splitterlande
    AchievementDef { id: "shattered_hubs", name: "Wanderer der Splitter", desc: "Erreicht Windhorst, Farnwacht, Myzelheim, Prismenhall und den Sternenanker.", check: |c| {
        use crate::world::layout::HubId::*;
        [Windhorst, Farnwacht, Myzelheim, Prismenhall, Sternenanker].iter().all(|h| c.hubs.contains(h))
    } },
    AchievementDef { id: "lore_sky", name: "Held des Himmelsbruchs", desc: "Schließt jede Quest im Himmelsbruch ab.", check: |c| zone_done(c, ZoneId::Sky) },
    AchievementDef { id: "lore_primal", name: "Held des Urzeitkessels", desc: "Schließt jede Quest im Urzeitkessel ab.", check: |c| zone_done(c, ZoneId::Primal) },
    AchievementDef { id: "lore_spore", name: "Held des Sporenschlunds", desc: "Schließt jede Quest im Sporenschlund ab.", check: |c| zone_done(c, ZoneId::Spore) },
    AchievementDef { id: "lore_crystal", name: "Held des Kristallhains", desc: "Schließt jede Quest im Kristallhain ab.", check: |c| zone_done(c, ZoneId::Crystal) },
    AchievementDef { id: "lore_astral", name: "Held der Astralweite", desc: "Schließt jede Quest in der Astralweite ab.", check: |c| zone_done(c, ZoneId::Astral) },
    AchievementDef { id: "tempestor", name: "Der Sturm legt sich", desc: "Bezwingt Tempestor, den Wolkenfürsten.", check: |c| c.quest_done(Q::Tempestor) },
    AchievementDef { id: "rexmagmaris", name: "König ohne Krone", desc: "Bezwingt Rex Magmaris.", check: |c| c.quest_done(Q::RexMagmaris) },
    AchievementDef { id: "ssylla", name: "Die Fäulnis weicht", desc: "Bezwingt die Fäulnismutter Ssylla.", check: |c| c.quest_done(Q::Ssylla) },
    AchievementDef { id: "aurelith", name: "Der falsche Ton verstummt", desc: "Bezwingt die Kristallmutter Aurelith.", check: |c| c.quest_done(Q::Aurelith) },
    AchievementDef { id: "vorathul", name: "Der Anker hält", desc: "Bezwingt Vorathul, den Leerenkraken, und bringt den fünften Ankersplitter heim.", check: |c| c.quest_done(Q::Vorathul) },
    AchievementDef { id: "shattered_rares", name: "Jäger der Splitterlande", desc: "Erlegt Aeris, den Alten Dreihorn, Xith, Diamantmähne und Ylith.", check: |c| {
        [Q::Aeris, Q::OldHorn, Q::Xith, Q::Diamondmane, Q::Ylith].iter().all(|q| c.quest_done(*q))
    } },
    AchievementDef { id: "throne", name: "Vor dem Thron", desc: "Steht am Fuß des Throns des Leerenfürsten.", check: |c| c.quest_done(Q::BeforeTheThrone) },
    AchievementDef { id: "dailies10", name: "Jeden Tag ein Splitter", desc: "Schließt 10 Tagesquests der Splitterwacht ab.", check: |c| c.dailies_done >= 10 },
    AchievementDef { id: "rep_friendly", name: "Freund der Splitterwacht", desc: "Erreicht bei der Splitterwacht den Ruf „Freundlich“.", check: |c| rep_at(c, "Freundlich") },
    AchievementDef { id: "rep_respected", name: "Respektiert in den Splitterlanden", desc: "Erreicht bei der Splitterwacht den Ruf „Respektiert“.", check: |c| rep_at(c, "Respektiert") },
    AchievementDef { id: "rep_exalted", name: "Ehrfürchtig verehrt", desc: "Erreicht bei der Splitterwacht den Ruf „Ehrfürchtig“.", check: |c| rep_at(c, "Ehrfürchtig") },
    // ---- die Dämmermark
    AchievementDef { id: "mark_hubs", name: "Pilger der Dämmermark", desc: "Erreicht Perlwacht, Gebeinwacht und Letztlicht.", check: |c| {
        use crate::world::layout::HubId::*;
        [Perlwacht, Gebeinwacht, Letztlicht].iter().all(|h| c.hubs.contains(h))
    } },
    AchievementDef { id: "lore_tide", name: "Held des Gezeitengrunds", desc: "Schließt jede Quest im Gezeitengrund ab.", check: |c| zone_done(c, ZoneId::Tide) },
    AchievementDef { id: "lore_titan", name: "Held des Titanengrabs", desc: "Schließt jede Quest im Titanengrab ab.", check: |c| zone_done(c, ZoneId::Titan) },
    AchievementDef { id: "lore_dusk", name: "Held des Dämmerreichs", desc: "Schließt jede Quest im Dämmerreich ab.", check: |c| zone_done(c, ZoneId::Dusk) },
    AchievementDef { id: "nerathis", name: "Ebbe", desc: "Bezwingt Nerathis, die Gezeitenschlange.", check: |c| c.quest_done(Q::Nerathis) },
    AchievementDef { id: "ymrok", name: "Gebrochen", desc: "Bezwingt Ymrok den Ungebrochenen.", check: |c| c.quest_done(Q::Ymrok) },
    AchievementDef { id: "umbrael", name: "Gold unter Schwarz", desc: "Bezwingt Umbrael, den Dämmerdrachen.", check: |c| c.quest_done(Q::Umbrael) },
    AchievementDef { id: "mark_rares", name: "Jäger der Dämmermark", desc: "Erlegt Altpanzer, den Kiefer der Tiefe, den Alten Wanderer, Silbergeweih und die Mutter der Netze.", check: |c| {
        [Q::Altpanzer, Q::Tiefenkiefer, Q::AlterWanderer, Q::Silbergeweih, Q::NetzMutter].iter().all(|q| c.quest_done(*q))
    } },
    AchievementDef { id: "mark_halls", name: "Hallen der Dämmerung", desc: "Bezwingt alle sechs Dungeons der Dämmermark.", check: |c| {
        [DungeonId::SighingWreck, DungeonId::SunkenCity, DungeonId::SkullHalls, DungeonId::TitanHeart, DungeonId::DuskTower, DungeonId::MoonGrave].iter().all(|d| cleared(c, *d))
    } },
    AchievementDef { id: "dawn", name: "Der Morgen kehrt zurück", desc: "Bezwingt Nyxara, die Dämmerkönigin, in der Krone der Dämmerung.", check: |c| cleared(c, DungeonId::DuskCrown) || c.quest_done(Q::DawnReturns) },
    AchievementDef { id: "mark_friendly", name: "Freund der Dämmerwacht", desc: "Erreicht bei der Dämmerwacht den Ruf „Freundlich“.", check: |c| mark_rep_at(c, "Freundlich") },
    AchievementDef { id: "mark_respected", name: "Respektiert in der Dämmermark", desc: "Erreicht bei der Dämmerwacht den Ruf „Respektiert“.", check: |c| mark_rep_at(c, "Respektiert") },
    AchievementDef { id: "mark_exalted", name: "Licht der Dämmermark", desc: "Erreicht bei der Dämmerwacht den Ruf „Ehrfürchtig“.", check: |c| mark_rep_at(c, "Ehrfürchtig") },
];

fn check_achievements(
    mut character: ResMut<Character>,
    time: Res<Time<Real>>,
    mut acc: Local<f32>,
    mut toasts: MessageWriter<Toast>,
    mut sfx: MessageWriter<Sfx>,
) {
    *acc += time.delta_secs();
    if *acc < 2.0 {
        return;
    }
    *acc = 0.0;
    let new: Vec<&AchievementDef> = ACHIEVEMENTS
        .iter()
        .filter(|a| !character.achievements.iter().any(|x| x == a.id) && (a.check)(&character))
        .collect();
    for a in new {
        character.achievements.push(a.id.to_string());
        toasts.write(Toast::banner(&format!("Erfolg: {}", a.name), a.desc));
        sfx.write(Sfx::ui("talent"));
    }
}

pub struct AchievementsPlugin;

impl Plugin for AchievementsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, check_achievements.run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All checks together must stay cheap: they run every two seconds, and a slow one is a hitch each time (with many
    /// quests and long chains, walking every chain back for every unfinished quest took hundreds of milliseconds).
    #[test]
    fn checks_stay_cheap() {
        let story: Vec<Q> = QUESTS.iter().filter(|d| !d.daily).map(|d| d.id).collect();
        // a hero just begun, one midway (the first half of the tale done) and one near the end
        for part in [0, 2, 10] {
            let mut c = Character::new(0, "Probe".into(), crate::data::Class::Mage);
            c.done = if part == 0 { Vec::new() } else { story[..story.len() * (part - 1) / part].to_vec() };
            let t = std::time::Instant::now();
            let mut met = 0;
            for _ in 0..5 {
                met = ACHIEVEMENTS.iter().filter(|a| (a.check)(&c)).count();
            }
            let ms = t.elapsed().as_secs_f32() * 1000.0 / 5.0;
            println!("achievement checks with {} quests done: {ms:.2} ms ({met} met)", c.done.len());
            assert!(ms < 4.0, "the achievement checks take {ms:.1} ms a pass");
        }
    }
}
