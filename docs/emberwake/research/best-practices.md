# Emberwake vNext: best-practices digest

## 0. In-house baseline (docs/praxis, stack-bevy)
**Keep:**
- Content as data, with balance worked out in `balance.rs`.
- On Android: no shadow maps or MSAA, render scale 0.72, 60 Hz whole-vsync pacing, "Compatible" render path.
- Merged chunk meshes, distance tiers, glow halos, one shared skeleton, tested procedural buildings.
- Controller-first UI readable at 60 cm, autotest and reachability bots.

**Still missing:** pathfinding, camera collision, colour-blind mode.

**Repo today:** 11–15 quests per zone, 4 dungeons, 52 % Kill objectives. `xp_to_next` is almost flat at about 40–55 kills per level, which is why levelling is too fast.

## 1. Progression pacing
- WoW Classic costs about 8×level same-level kills per level ([wiki](https://warcraft.wiki.gg/wiki/Experience_to_level)).
- Level 30 is only 12 % of the XP to 60 ([Warcraft Tavern](https://www.warcrafttavern.com/news/how-long-does-it-take-to-get-to-level-60-in-wow-classic-an-objective-look/)).
- Rested XP stores 10 % of a level per 16 h, caps at 150 % and doubles kill XP only ([wiki](https://warcraft.wiki.gg/wiki/Rested_bonus)).
- Kaplan: quests must be "the smart way to play", and a fight should take about 1 min ([GDC](https://www.gamedeveloper.com/game-platforms/gdc-learning-from-i-world-of-warcraft-i-s-quest-design-mistakes)).
- GW2 scales players down ([wiki](https://wiki.guildwars2.com/wiki/Sidekick)). Lost Ark gates by item level ([Maxroll](https://maxroll.gg/lost-ark/resources/gear-progression-guide)).

1. `xp_to_next(L) = mob_xp(L) × (30 + 6L)`: 60, 90 and 204 kills at levels 5, 10 and 29.
2. About 35 h to level 30. Zone hours: 3, 4.5, 5.5, 6.5, 7.5, 8.5. Level 10 at about 7 h.
3. XP share: 60 % quests, 25–30 % kills, the rest dungeons and exploration.
4. Kill XP −20 % per level above the mob. Quest XP −25 % per level beyond quest level +3.
5. Hearth bonus: 10 % of a level per 8 h offline in town, cap 1.5 levels, kill XP only.
6. Story gates on the previous zone's finale. Heroic dungeons need a gear score.

## 2. Quest variety
- 750+ MMO quests reduce to 9 NPC motivations with 2–7 strategies each ([Doran & Parberry](https://ianparberry.com/pubs/pcg2011.pdf)).
- Kaplan: no four kill quests in a row, no "Christmas-tree" hubs, text ≤ 511 characters.
- Escorts keep moving during fights. Defence waves end on a mini-boss ([Game Developer](https://gamedeveloper.com/design/7-mmo-quest-types-and-how-to-use-them)).

New `Obj` variants: Escort, Defend, Rescue, TimedDelivery, Investigate, Disguise, UseItemOn, Vehicle, Puzzle, Choice, Track, Stealth, Elite, WorldEvent.

1. At least 22 quests per zone (3 hubs × 6–8), handed out in batches of 2–4.
2. At most 2 consecutive quests of the same type. Kill at most 35 %.
3. At least 7 archetypes per zone, 2 of them new.
4. Each zone ends with a 3–5 quest set-piece chain.
5. Quest items always drop or have a rising chance. Collect ≤ 8. Objectives ≤ 90 s from the hub.

## 3. Believable towns
- Medieval plots were narrow strips with the house at the street front ([Burgage](https://en.wikipedia.org/wiki/Burgage)).
- Procedural cities lay roads first, then lots, then buildings ([Parish & Müller](https://history.siggraph.org/?p=116923), [Chen et al.](https://web.engr.oregonstate.edu/~zhange/images/street_sig08.pdf)).
- Watabou marks water first and spawns no wards in it. Docks are seafront blocks with piers ([devlog](https://watabou.itch.io/medieval-fantasy-city-generator/devlog/4923/040-coastal-cities)).

1. Build order: water mask, gates, main street (gate to market to gate), lanes, lots, buildings, props.
2. Lots have 6–10 m frontage and are 2–4× as deep. Doors face the street.
3. Tests: footprints ≥ 0.5 m above water on slopes under 15°, piers only on coastal lots, every door reachable.
4. Each hub gets a palisade with 2–3 gates, a market with a well, a landmark, an inn and 2–3 districts.
5. At least 3 props per building, icon signs, a lantern halo every 12 m.

## 4. NPC life
- Witcher 3: action points with animation jobs, assigned by a timetable ([REDkit](https://redkitwiki.cdprojektred.com/actionpoints.htm)).
- Skyrim schedules are ordered time packages ([CK](https://ck.uesp.net/wiki/Bethesda_Tutorial_Packages)).
- 300+ idle markers made cities feel alive ([Nexus](https://www.nexusmods.com/skyrim/mods/50978)).
- Smart objects advertise actions ([paper](https://arxiv.org/pdf/1508.00377v1.pdf)).

1. The town generator places action points (anvil, stall, well, bench, dock). Each NPC has a timetable of 4–5 blocks.
2. At least 1.5 action points per resident. At least 40 % of residents active at any time.
3. Quest givers keep their spot 06:00–22:00, and markers follow them.
4. Barks: 2–4 per role, triggered within 6 m, 45 s cooldown.
5. Beyond 40 m, NPCs tick at 1 Hz. At most 25 animated NPCs per town on the phone.

## 5. Monsters and spell effects
Players read silhouettes first, and matching outlines get confused ([Bugnet](https://bugnet.io/blog/readable-game-art-why-clarity-beats-detail)). Rim light helps ([Unity](https://unity.com/blog/half-past-yellow-creating-enemy-visuals-tempest-tower)).

1. At least 6 families per zone (3 new), each with normal, caster and elite variants that differ in scale and one feature.
2. A silhouette sight check for every zone.
3. Wind-up pose at least 0.4 s before impact.
4. Spells play glow, then trail, then impact plus decal. At most 64 particles per effect and 1,500 on screen on the phone.

## 6. New classes
- Legion: totems placed by reticle, one per element ([Blizzard](https://worldofwarcraft.blizzard.com/en-us/news/19955664)).
- Path of Exile: a new totem replaces the oldest ([wiki](https://www.poe2wiki.net/wiki/Totem)).
- The D4 druid's Spirit does not regenerate ([Icy Veins](https://www.icy-veins.com/d4/druid-class-talents)).
- D4 necromancer: Essence plus corpses, minions can be sacrificed ([Blizzard](https://news.blizzard.com/en-us/article/23816542/diablo-iv-quarterly-updatejune-2022)).

1. **Shaman:** "Sturmfluss" resource. Specs Elementar, Sturmklinge, Quellhüter. At most 4 totems, one per element, plus a bonus with all four.
2. **Druid:** "Wildgeist" resource, built by basic attacks. Specs Bärenhüter (tank), Wolfsläufer, Hainrufer. Instant shapeshift swaps the action bar.
3. **Necromancer:** Essenz and Leichen (corpses last 20 s). Specs Knochen, Seuche, Beschwörer. At most 6 minions plus a golem, and a "Totenpakt" sacrifice.
4. Every spec gets a builder, spender, signature, defensive and ultimate.
5. Minions and totems use the cheap AI tier.

## 7. Mobile performance
- Transparents back-to-front without depth writes, no alpha-test ([Arm](https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/hidden-surface-graphics-removal-methods-in-mali-gpus)).
- Texture reads ≤ 1 GB/s on average ([AGI](https://developer.android.com/agi/sys-trace/texture-memory-bw)). Thermal API and Swappy ([ADPF](https://developer.android.com/games/optimize/adpf)).
- About 100–150 draw calls on mid-range ([GameDev.net](https://gamedev.net/tutorials/programming/why-your-unity-game-starts-lagging-on-mobile-and-how-to-fix-it-1-r6169)).
- Bevy:
  - Denylisted Android drivers fall back to CPU rendering. Custom materials need `#[bindless]` ([0.16](https://bevy.org/news/bevy-0-16/)).
  - `VisibilityRange` provides HLOD ([0.14](https://bevy.org/news/bevy-0-14/)), checked on the GPU since [0.19](https://bevy.org/news/bevy-0-19/).
  - In [0.20](https://bevy.org/news/bevy-0-20/), `compressed_image_saver` writes ASTC.

1. Phone / tablet: ≤ 150 / 250 draw calls, ≤ 300k / 500k triangles (verify on device), 20 % headroom at 16.6 ms.
2. Double the map with chunk streaming and HLOD: full detail under 60 m, a proxy under 200 m.
3. ASTC with mips (4×4 for characters, 6×6–8×8 for terrain), one atlas material per zone.
4. Share material handles. No alpha-tested foliage on the phone. Budget for the CPU-driven path.
5. Above 0.85 thermal headroom, drop a tier (render scale 0.6, half the particles).
6. The 12 dungeons are separate scenes, ≤ 40 active enemies.

## 8. HUD and UI
- 44 pt targets, text ≥ 18 pt, 5–6 visible controls, adaptive HUD, auto-targeting ([Epic](https://dev.epicgames.com/documentation/fortnite/designing-for-mobile-in-fortnite)).
- TV: body text ≥ 26 px at 1080p ([XAG 101](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101)) inside a 5 % safe area ([Android TV](https://developer.android.com/design/ui/tv/guides/styles/layouts)).
- Juice means layering particles, shake and sound ([GDC](https://gdcvault.com/play/1016789/Juice-It-or-Lose)).

1. Phone: at most 6 action buttons, targets ≥ 44 pt, text ≥ 18 pt.
2. Projector profile: text ≥ 26 px at 1080p, 5 % margins, a 4 px focus ring.
3. Centre for combat feedback only. Tracker ≤ 3 quests. Idle elements fade after 5 s.
4. Every hit gets a number, flash and sound. Crits get 60–80 ms hit-stop. Shake ≤ 0.3 s, switchable.
5. Colour-blind mode: telegraphs and rarity coded by shape.
