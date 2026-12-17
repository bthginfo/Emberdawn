//! Crafting at work: what gathering at a crafting spot gives, and making a recipe (see [`crate::data::crafting`]).

use crate::audio::Sfx;
use crate::data::crafting::{self, Make, Mat, Recipe, MAX_SKILL};
use crate::data::items::{self, Consumable};
use crate::data::Rarity;
use crate::quests::QuestEvent;
use crate::save::Character;
use crate::states::AppState;
use crate::ui::Toast;
use crate::util::Rng;
use bevy::prelude::*;

/// Can the hero make it now?
pub fn can_make(c: &Character, r: &Recipe) -> Result<(), String> {
    if c.craft < r.skill {
        return Err(format!("Benötigt Handwerk {}.", r.skill));
    }
    for (m, n) in &r.needs {
        if c.mat(*m) < *n {
            return Err(format!("Es fehlt: {} ({} von {}).", m.name(), c.mat(*m), n));
        }
    }
    if c.free_bag_slots() == 0 {
        return Err("Die Taschen sind voll.".into());
    }
    Ok(())
}

/// What a recipe makes (one batch).
pub fn product(c: &Character, r: &Recipe, rng: &mut Rng) -> Vec<items::Item> {
    match r.makes {
        Make::Potion(kind, tier, n) => {
            let mut it = items::potion(kind, tier);
            it.count = n;
            vec![it]
        }
        Make::Elixir(kind, power, n) => {
            let mut it = items::elixir(kind, power);
            it.count = n;
            vec![it]
        }
        Make::Food(n) => {
            let mut it = items::potion(Consumable::Food, 0);
            it.name = r.name.clone();
            it.key = format!("food_{}", r.name);
            it.count = n;
            vec![it]
        }
        Make::Gear(slot, tier) => {
            let (level, rarity) = crafting::gear_tier(tier);
            let rarity = [Rarity::Uncommon, Rarity::Rare, Rarity::Epic][rarity as usize];
            // (made with care: a little better than what is found at its level)
            let mut it = items::generate_equipment(level, rarity, slot, c.class, rng);
            it.req_level = it.req_level.min(c.level.max(level.saturating_sub(2)));
            it.flavor = "Selbst hergestellt.".into();
            vec![it]
        }
    }
}

/// Make a recipe: the materials are used up, the product goes into the bags, the craft grows.
pub fn make(c: &mut Character, r: &Recipe, rng: &mut Rng) -> Result<String, String> {
    can_make(c, r)?;
    for (m, n) in &r.needs {
        c.take_mat(*m, *n);
    }
    let made = product(c, r, rng);
    let mut names = Vec::new();
    for it in made {
        names.push(if it.count > 1 { format!("{}× {}", it.count, it.name) } else { it.name.clone() });
        c.add_item(it);
    }
    let gain = crafting::skill_gain(r, c.craft);
    c.craft = (c.craft + gain).min(MAX_SKILL);
    let mut msg = format!("Hergestellt: {}", names.join(", "));
    if gain > 0 {
        msg.push_str(&format!("  (Handwerk {})", c.craft));
    }
    Ok(msg)
}

/// Gathering at a crafting spot gives its material (more as the craft grows); a little craft for gathering too,
/// while it is still low for the spot's tier.
fn gather_materials(mut ev: MessageReader<QuestEvent>, mut character: ResMut<Character>, mut toasts: MessageWriter<Toast>, mut sfx: MessageWriter<Sfx>, mut rng: ResMut<Rng>) {
    for e in ev.read() {
        let QuestEvent::Gather(kind) = e else { continue };
        let Some(m) = kind.material() else { continue };
        let skilled = character.craft >= (m.tier() - 1) * 50 + 25;
        let n = rng.int(1, 2) as u32 + u32::from(skilled);
        character.add_mat(m, n);
        if character.craft < m.tier() * 50 && rng.chance(0.5) {
            character.craft = (character.craft + 1).min(MAX_SKILL);
        }
        toasts.write(Toast::progress(&format!("+{n} {}  ({} im Beutel)", m.name(), character.mat(m))));
        sfx.write(Sfx::ui("loot_item"));
    }
}

pub struct CraftPlugin;

impl Plugin for CraftPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gather_materials.run_if(in_state(AppState::Playing)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn making_uses_materials_and_grows_the_craft() {
        let mut c = Character::default();
        let r = crafting::recipes().iter().find(|r| r.name == "Heiltrank").unwrap();
        assert!(can_make(&c, r).is_err());
        c.add_mat(Mat::Silverleaf, 5);
        let mut rng = Rng::new(1);
        assert!(make(&mut c, r, &mut rng).is_ok());
        assert_eq!(c.mat(Mat::Silverleaf), 3);
        assert_eq!(c.craft, 2);
        // gear for one's own class
        let g = crafting::recipes().iter().find(|r| matches!(r.makes, Make::Gear(items::Slot::Chest, 1))).unwrap();
        c.craft = g.skill;
        c.add_mat(Mat::Copper, 10);
        assert!(make(&mut c, g, &mut rng).is_ok());
        assert!(c.bag.iter().flatten().any(|i| i.slot() == Some(items::Slot::Chest)));
    }
}
