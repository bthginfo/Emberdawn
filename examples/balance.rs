//! Balance report using the real game formulas: `cargo run --example balance`.
use emberdawn::combat::abilities::base_amount;
use emberdawn::combat::{armor_reduction, Auras};
use emberdawn::data::abilities::{class_abilities, def, Ab};
use emberdawn::data::enemies::{self, base_hit, base_hp, En};
use emberdawn::data::items::{generate_equipment, Slot};
use emberdawn::data::npcs;
use emberdawn::data::specs::Spec;
use emberdawn::data::quests::{mob_xp, quest_xp, xp_to_next, Obj, QuestDef, Q, MAX_LEVEL, QUESTS};
use emberdawn::data::{Class, Rank, Rarity};
use emberdawn::player::compute_stats;
use emberdawn::save::Character;
use emberdawn::util::Rng;
use emberdawn::world::layout::ZoneId;

fn geared(class: Class, level: u32) -> Character {
    let mut c = Character::new(0, "Sim".into(), class);
    c.level = level;
    let mut rng = Rng::new(level as u64 * 13 + class as u64);
    for s in Slot::ALL {
        let r = if level >= 12 { Rarity::Rare } else if level >= 4 { Rarity::Uncommon } else { Rarity::Common };
        let lvl = level.saturating_sub(1).max(1);
        c.equipment[s.index()] = Some(generate_equipment(lvl, r, s, class, &mut rng));
    }
    c
}

/// How many times an ability's amount lands on one foe in a use: channel ticks, stars, waves, a totem's or a summoned
/// helper's blows over its life, a lasting part after the direct one.
fn hits(ab: Ab) -> f32 {
    let d = def(ab);
    let dot = if d.coef > 0.0 { d.coef2 / d.coef } else { 0.0 };
    match ab {
        Ab::ArcaneMissiles | Ab::DrainLife => 5.0,
        Ab::Whirlwind => 3.0,
        Ab::ThornVolley => 6.0,
        Ab::Hurricane => 4.0,
        Ab::PlagueCloud => 8.0,
        Ab::SearingTotem => 15.0,
        // (helpers strike once every 1.8 seconds while they last)
        Ab::FireElemental => 30.0 / 1.8,
        Ab::ForceOfNature => 3.0 * 20.0 / 1.8,
        Ab::ArmyOfTheDead => 5.0 * 15.0 / 1.8,
        Ab::BoneGolem => 45.0 / 1.8,
        // the specialisations': two ripostes in the stance, five cuts and a sure crit, three stars, six beams, three
        // waves, the echo, a totem's ten strikes, the crown's twelve, eight seconds at the wall and in the storm
        Ab::Riposte => 2.0,
        Ab::HundredCuts => 5.0 + 1.8,
        Ab::StarShards => 3.0,
        Ab::StarBeam => 6.0,
        Ab::SpiritHerd => 3.0,
        Ab::ShadowArrow => 1.5,
        Ab::StormTotem => 10.0,
        Ab::ThunderCrown => 12.0,
        Ab::BoneWall | Ab::BoneStorm => 8.0,
        Ab::SpiritBear => 25.0 / 1.8,
        Ab::PackCall => 2.0 * 20.0 / 1.8,
        // (the wolf stays: what it bites between two of its calls; the totem and the ancestor heal every two
        // seconds, the grove from the first)
        Ab::SpiritWolf => 10.0 / 1.6,
        Ab::HealingStreamTotem | Ab::AncestorSpirit => 10.0,
        Ab::BloomGrove => 7.0,
        // (the herd strikes thrice, the plague's burst at least once)
        _ => 1.0 + dot,
    }
}

/// The class's ability a specialisation's is most like (none: it deals and heals nothing, or only a shield).
fn alike(ab: Ab) -> Option<Ab> {
    Some(match ab {
        Ab::Riposte => Ab::HeroicStrike,
        Ab::BladeRush => Ab::MortalStrike,
        Ab::HundredCuts => Ab::Whirlwind,
        Ab::ShieldThrow => Ab::ShieldSlam,
        Ab::StarShards => Ab::Flamestrike,
        Ab::StarBeam => Ab::ArcaneMissiles,
        Ab::BlackStar => Ab::Meteor,
        Ab::Stasis => Ab::FireBlast,
        Ab::TimeRift => Ab::FrostNova,
        Ab::CommandRend => Ab::AimedShot,
        Ab::SpiritBear => Ab::SpiritWolf,
        Ab::SpiritHerd => Ab::ThornVolley,
        Ab::ShadowArrow => Ab::AimedShot,
        Ab::StormTotem => Ab::SearingTotem,
        Ab::BallLightning => Ab::LavaBurst,
        Ab::ThunderCrown => Ab::FireElemental,
        Ab::AncestorSpirit => Ab::HealingStreamTotem,
        Ab::AncestralTide => Ab::HealingWave,
        Ab::BloomGrove => Ab::WildGrowth,
        Ab::Lifebloom => Ab::Regrowth,
        Ab::GroveAwakening => Ab::Hurricane,
        Ab::Pounce => Ab::Shred,
        Ab::PackCall => Ab::ForceOfNature,
        Ab::BoneWall => Ab::PlagueCloud,
        Ab::BoneStorm => Ab::SoulHarvest,
        Ab::SoulCage => Ab::CorpseExplosion,
        Ab::PlagueSeed => Ab::Corruption,
        Ab::PlagueBurst => Ab::CorpseExplosion,
        _ => return None,
    })
}

fn rotation(class: Class, level: u32) -> Vec<Ab> {
    let mut v: Vec<Ab> = class_abilities(class).filter(|a| a.level <= level && a.coef > 0.0 && a.cooldown < 20.0 && !matches!(a.id, Ab::Execute | Ab::KillShot | Ab::Whirlwind | Ab::ArcaneMissiles | Ab::ThornVolley | Ab::Charge)).map(|a| a.id).collect();
    v.sort_by(|a, b| def(*b).coef.partial_cmp(&def(*a).coef).unwrap());
    v
}

/// Kills a quest asks for (or brings: the waves of a defence, the hunted foe), as experience: the kills of its
/// objectives (drops counted by their chance; drops and kills of the same foes in one quest are the same kills).
fn quest_kill_xp(q: &QuestDef) -> (u32, f32) {
    let xp_of = |en: En, level: u32| mob_xp(level) * enemies::def(en).rank.xp_mult();
    let mut kills = 0u32;
    let mut xp = 0.0;
    for o in q.objs {
        match o {
            Obj::Kill { enemies, count, .. } => {
                kills += count;
                xp += *count as f32 * xp_of(enemies[0], q.level);
            }
            Obj::Collect { from, count, chance, .. } => {
                let n = (*count as f32 / chance) as u32;
                // (already killed for a kill objective of the same quest: only what more it takes)
                let killed: u32 = q.objs.iter().map(|k| match k {
                    Obj::Kill { enemies, count, .. } if enemies.iter().any(|e| from.contains(e)) => *count,
                    _ => 0,
                }).sum();
                let more = n.saturating_sub(killed);
                kills += more;
                xp += more as f32 * xp_of(from[0], q.level);
            }
            // (each wave one more foe than the last, five at most)
            Obj::Defend { foes, waves, .. } => {
                for w in 0..*waves {
                    let n = (2 + w).min(5);
                    kills += n;
                    xp += n as f32 * xp_of(foes[w as usize % foes.len()], q.level);
                }
            }
            // (a hunted foe is a rare of its kind, a level above the quest)
            Obj::Hunt { .. } => {
                kills += 1;
                xp += mob_xp(q.level + 1) * Rank::Rare.xp_mult();
            }
            _ => {}
        }
    }
    (kills, xp)
}

/// Quests of the adventurers' guild (its dungeons): run besides the lands, not part of their quests.
fn dungeon_quest(q: &QuestDef) -> bool {
    npcs::def(q.giver).guild
}

fn main() {
    println!("== XP curve ==");
    let mut total = 0u32;
    for l in 1..MAX_LEVEL {
        total += xp_to_next(l);
        print!("L{l}:{} ", xp_to_next(l));
        if l == 19 {
            println!("\ntotal to 20: {total}");
        }
    }
    println!("\ntotal to {MAX_LEVEL}: {total}");

    // the lands in the order they are played: by the mean level of their quests (not their order in the list)
    let mut zones: Vec<(ZoneId, f32, u32)> = Vec::new();
    for z in QUESTS.iter().map(|q| q.zone) {
        if zones.iter().any(|x| x.0 == z) {
            continue;
        }
        let lv: Vec<u32> = QUESTS.iter().filter(|q| q.zone == z && !dungeon_quest(q) && !q.daily).map(|q| q.level).collect();
        if !lv.is_empty() {
            zones.push((z, lv.iter().sum::<u32>() as f32 / lv.len() as f32, *lv.iter().max().unwrap()));
        }
    }
    zones.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    // (the dungeons' quests are run besides the lands: each counted with the first land that reaches its level)
    let dungeon_land = |q: &QuestDef| zones.iter().position(|z| z.2 >= q.level).unwrap_or(zones.len() - 1);

    println!("\n== Levels after each land (all its quests done, one side of each choice; travel kills +40%) ==");
    println!("{:>18} {:>7} {:>8} {:>6} {:>8}  {:>8}  {:>16}", "land", "quests", "quest xp", "kills", "kill xp", "-> level", "+ dungeon quests");
    let (mut lvl, mut xp) = (1u32, 0u32);
    let (mut dlvl, mut dxp) = (1u32, 0u32);
    let mut taken: Vec<Q> = Vec::new();
    let gain = |lvl: &mut u32, xp: &mut u32, amount: u32| {
        *xp += amount;
        while *lvl < MAX_LEVEL && *xp >= xp_to_next(*lvl) {
            *xp -= xp_to_next(*lvl);
            *lvl += 1;
        }
    };
    let frac = |l: u32, x: u32| l as f32 + if l < MAX_LEVEL { x as f32 / xp_to_next(l) as f32 } else { 0.0 };
    for (i, (z, _, _)) in zones.iter().enumerate() {
        let (mut n, mut qx, mut kills, mut kx) = (0, 0u32, 0u32, 0.0f32);
        let mut list: Vec<&QuestDef> = QUESTS.iter().filter(|q| q.zone == *z && !dungeon_quest(q) && !q.daily).collect();
        list.sort_by_key(|q| q.level);
        for q in list {
            // (a choice: only one of the two ways is gone)
            if q.excludes.iter().any(|x| taken.contains(x)) {
                continue;
            }
            taken.push(q.id);
            let (k, x) = quest_kill_xp(q);
            n += 1;
            qx += quest_xp(q);
            kills += k;
            kx += x;
        }
        let dungeon: u32 = QUESTS.iter().filter(|q| dungeon_quest(q) && dungeon_land(q) == i).map(|q| quest_xp(q) + quest_kill_xp(q).1 as u32).sum();
        let travel = kx * 0.4;
        let land = qx + (kx + travel) as u32;
        gain(&mut lvl, &mut xp, land);
        gain(&mut dlvl, &mut dxp, land + dungeon);
        println!("{:>18} {:>7} {:>8} {:>6} {:>8.0}  {:>8.1}  {:>16.1}", z.name(), n, qx, kills, kx + travel, frac(lvl, xp), frac(dlvl, dxp));
    }
    println!("\n== Combat (geared at level, same-level normal enemy) ==");
    println!("class    lvl  hp     dps   enemyHP  ttk   enemyDPS ttd(1)  ttd(3)  elite_ttk boss_ttk");
    for class in Class::ALL {
        for level in [1u32, 3, 5, 8, 10, 13, 16, 20] {
            let c = geared(class, level);
            let (stats, max_hp, _) = compute_stats(&c, &Auras::default());
            let rot = rotation(class, level);
            // naive dps: best ability each GCD (casts: cast time) + autos
            let mut dps = 0.0;
            if let Some(best) = rot.first() {
                let d = def(*best);
                let cycle = d.cast.max(1.2) * stats.haste_mult();
                dps += base_amount(*best, &stats, class) / cycle;
            }
            if class != Class::Mage {
                dps += stats.weapon_avg() / stats.weapon_speed * if class == Class::Ranger { 0.8 } else { 1.0 };
            }
            dps *= 1.0 + stats.crit / 100.0 * 0.8;
            let ehp = base_hp(level);
            let ttk = ehp / dps;
            let edps = base_hit(level) / 2.0 * (1.0 - armor_reduction(stats.armor, level));
            let ttd1 = max_hp / edps;
            let ttd3 = max_hp / (edps * 3.0);
            let elite_ttk = ehp * Rank::Elite.hp_mult() / dps;
            let boss_ttk = ehp * Rank::Boss.hp_mult() / dps;
            println!(
                "{:<8} {:>3} {:>6.0} {:>6.1} {:>8.0} {:>5.1} {:>8.1} {:>6.1} {:>7.1} {:>8.1} {:>8.1}",
                class.name(), level, max_hp, dps, ehp, ttk, edps, ttd1, ttd3, elite_ttk, boss_ttk
            );
        }
    }

    // the specialisations' abilities against the class's own at the highest level (geared, the trees empty: the
    // abilities' own numbers), each against the ability of the class it is most like (a channel against a channel,
    // a totem against a totem, a heal against a heal): what one use brings on one foe (or heals), and what it adds
    // per second over its cooldown (a lasting effect over its time). Stronger than the class's own is meant; twice
    // as strong per second is not.
    println!("\n== Specialisations (level 40, geared): against the class's most alike ability ==");
    println!("{:<16} {:<18} {:>7} {:>5} {:>7}   {:<26} {:>7} {:>7}   {:>5} {:>5}", "way", "ability", "use", "cd", "per s", "like", "use", "per s", "use×", "/s×");
    let mut worst: (f32, String) = (0.0, String::new());
    let mut ratios = Vec::new();
    for spec in Spec::ALL {
        let class = spec.class();
        let c = geared(class, 40);
        let (stats, max_hp, _) = compute_stats(&c, &Auras::default());
        let use_of = |ab: Ab| {
            let d = def(ab);
            let heal = if d.desc.contains("{heal}") { 2.5 } else { 1.0 };
            base_amount(ab, &stats, class) * hits(ab) * heal
        };
        let per_s = |ab: Ab| {
            let d = def(ab);
            // (a plague or a poison is laid once for its time; a helper or a field fights for its time)
            let span = match ab {
                Ab::Corruption | Ab::SerpentSting | Ab::PlagueSeed => d.duration,
                _ => d.cooldown,
            };
            use_of(ab) / span.max(d.cast + d.channel).max(1.2)
        };
        for ab in spec.def().skills {
            let d = def(ab);
            let Some(like) = alike(ab) else {
                let what = match ab {
                    Ab::AncestralWard => format!("(a shield of {:.0} life, bursting for what it caught)", max_hp * d.coef),
                    _ => "(no damage or healing: auras, taunts, control)".to_string(),
                };
                println!("{:<16} {:<18} {:>7} {:>5.0} {:>7}   {}", spec.name(), d.name, "-", d.cooldown, "-", what);
                continue;
            };
            let (ru, rs) = (use_of(ab) / use_of(like), per_s(ab) / per_s(like));
            if rs > worst.0 {
                worst = (rs, format!("{} ({})", d.name, spec.name()));
            }
            ratios.push(rs);
            println!(
                "{:<16} {:<18} {:>7.0} {:>5.0} {:>7.1}   {:<26} {:>7.0} {:>7.1}   {:>5.2} {:>5.2}",
                spec.name(), d.name, use_of(ab), d.cooldown, per_s(ab), def(like).name, use_of(like), per_s(like), ru, rs
            );
        }
    }
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("per second against the most alike: median {:.2}×, highest {:.2}× ({})", ratios[ratios.len() / 2], worst.0, worst.1);
}
