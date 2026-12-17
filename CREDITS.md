# Credits & Lizenzen

Emberwake verwendet ausschließlich frei nutzbare Inhalte Dritter (CC0, MIT, CC BY 4.0, OFL). Danke an alle Künstler!

## 3D-Modelle (CC0)
| Paket | Autor | Quelle | Lizenz |
|---|---|---|---|
| KayKit Character Pack: Adventurers | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0 | CC0 |
| KayKit Character Pack: Skeletons | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0 | CC0 |
| KayKit Dungeon Remastered | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0 | CC0 |
| KayKit Medieval Hexagon Pack | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Medieval-Hexagon-Pack-1.0 | CC0 |
| KayKit Halloween Bits | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Halloween-Bits-1.0 | CC0 |
| KayKit Fantasy Weapons Bits | Kay Lousberg | https://kaylousberg.itch.io/fantasy-weapons-bits | CC0 |

## Tiere und Monster (CC BY 4.0)
Modelle von Polyfork (https://polyfork.dev), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/. Geändert: umbenannt, im Spiel skaliert, eingefärbt, mit eigenen Angriffs- und Sturzbewegungen versehen, nicht verwendete Bewegungen entfernt und Schlüsselbilder ausgedünnt (`tools/strip_anims.py`).
- Saddled Horse (Reittier), Thorn Boar (Borstenschwein), Wolf, Bear (Altgrimm), Tarantula (Netzspinne), Earthworm (Lavawurm), Iridescent Treegolem (Dornling), Furnace Golem (Glutling), Mud Colossus (Schlammling), Ashen Troll (Reiftroll), Sheep, Shore Crab (Strandkrabbe), Beelzebufo Giant Frog (Moorkröte), Bat, Red Fire Dragon, Shambling Ghoul (Moorghul), Goblin, Velociraptor, Stone Centipede, Dryad Priest – jeweils „<Name> by Polyfork (https://polyfork.dev/asset/<id>), CC BY 4.0“.
- Erweiterung „Die Splitterlande“: Pteranodon (pteranodon-base, Klippenflieger), Crow (crow-base, Sturmkrähe), Owl (owl-base, Nachtschwinge), Common Wasp (common-wasp-base, Glaswespe), Stingray (stingray-base, Himmelsrochen), Jellyfish (jellyfish-base, Astralqualle), Moray Eel (moray-eel-base, Leerenaal), Octopus (octopus-base, Schlundkrake), Triceratops (triceratops-base, Hornbulle), Stegosaurus (stegosaurus-base, Plattenrücken), Ankylosaurus (ankylosaurus-base, Keulenschwanz), Tyrannosaurus (tyrannosaurus-base, Rex Magmaris), Parasaurolophus (parasaurolophus-base, Trompeter), Compsognathus (compsognathus-base, Schnapper), Crocodile (crocodile-base, Teerkroko), Praying Mantis (praying-mantis-base, Mantis), Ant Queen (ant-queen-base), Wood Ant (wood-ant-base, Myzelameise), Stag Beetle (stag-beetle-base, Panzerkäfer), Leopard Slug (leopard-slug-base, Leuchtschnecke), Green Gas Dragonling (green-gas-dragonling-base, Sporendrache), Alien Hive Bug (alien-hive-bug-base), Crystal Dragon (crystal-dragon-base, Aurelith), Crystal Dragonling (crystal-dragonling-base, Kristallwyrmling), Lion (lion-base, Wolkenlöwe / Sternenlöwe), Purple Flame Dragonling (purple-flame-dragonling-base, Leerenwyrmling) – jeweils „<Name> by Polyfork (https://polyfork.dev/asset/<id>), CC BY 4.0“.
- Erweiterung „Die Dämmermark“: Reef Shark (reef-shark-base, Riffhai / Tiefenmaul / Morgenfresser), Sea Turtle (sea-turtle-base, Panzerschildkröte), Plesiosaurus (plesiosaurus-base, Nerathis), Hermit Crab (hermit-crab-base, Einsiedlerkoloss), Elephant (elephant-base, Knochenmammut), Alpine Ibex (alpine-ibex-base, Klippensteinbock), Brachiosaurus (brachiosaurus-base, Der Alte Wanderer), Firefly (firefly-base, Glimmfliege), Garden Orb Weaver (garden-orb-weaver-base, Netzweberin), Fox (fox-base, Schattenfuchs), Deer (deer-base, Dämmerhirsch) – jeweils „<Name> by Polyfork (https://polyfork.dev/asset/<id>), CC BY 4.0“.

Gelände, Vegetation, Felsen, Kreaturen (Wölfe, Spinnen, Schleime, Elementare …), Zauber-Effekte, Runensiegel und die übrigen Icons werden zur Laufzeit prozedural erzeugt.

## Small Magic (MIT) – der gemalte Look
Die gemalte Darstellung der Welt ist eine Portierung von **Small Magic** von Patch (https://patch.gg/play/blendi/small-magic, Quelltext `git.patch.gg/blendi/small-magic`), **Version 2.2.1, veröffentlicht unter der MIT-Lizenz** (Volltext: [`LICENSES/small-magic-MIT.txt`](LICENSES/small-magic-MIT.txt), „Copyright (c) 2026 Patch“). Spätere Versionen von Small Magic stehen unter der Patch-Lizenz; daraus wurde nichts übernommen.

Übernommen bzw. nach Bevy/WGSL portiert (`assets/shaders/paint/*.wesl`, `src/paint/`):
- das Licht- und Luftmodell (warme Sonne, blaues Himmelslicht, dichte blaue Luft) – `src/air.js`
- Gras und Blumen, die um das Auge gekachelt werden – `src/grass.js`
- Baumkronen aus Pinseltupfern, gemalte Rinde und Felsen – `src/paint.js`
- Boden, Himmel mit gemalten Wolken, Wasser und Eis, ferne Bergketten, Bäume, Kiefern, Büsche – `src/meadow/world.js`
- Perlin-Rauschen – `src/noise.js`
- die Magie in der Luft (seit v4): das Partikelsystem mit Flammen, Funken, Rauch, Lichtpunkten, Blättern, Windstreifen, Leuchten und treibenden Runen und die Zahlen von Feuerbolzen und Feuerexplosion – `src/fx.js`, `src/flames.js`, `src/spells.js` (`assets/shaders/paint/fx.wesl`, `src/magic/`)
- die Zauberkreise, die sich vom Rand nach innen schreiben – `src/sigil.js` (`assets/shaders/paint/seal.wesl`, `src/magic/seal.rs`); die Runenschrift dazu nach den Runensteinen in `src/meadow/world.js`
- Blitze mit Einschlag, Flackern, Nachschlag, Gabelungen, Bögen über dem Getroffenen und Ausläufern am Boden – `src/stroke.js` (`assets/shaders/paint/bolt.wesl`, `src/magic/bolt.rs`); die Himmelskreise des Meteors nach `src/blast.js`
- die gemalten Zauber-Medaillons und ihr Rahmen (`assets/ui/medallions/`, aus `public/ui/*.webp`; laut Small Magic mit einem Bildmodell nach Patchs Vorgaben gemalt, Teil der MIT-lizenzierten Version 2.2.1)
  – jedes dieser Medaillons zeigt genau eine Fähigkeit (Feuerball, Frostblitz, Arkane Geschosse, Flammenstoß, Blinzeln, Eisbarriere, Erdschock, Spalten, Blitzschlag, Hurrikan, Rückzug, Nachwachsen). Die Zeichen aller übrigen Fähigkeiten und der Talente sind eigene Arbeit: sie werden zur Laufzeit in denselben Rahmen gemalt (`src/icons/spells.rs`, `src/icons/paint.rs`), ohne fremde Bilddateien.

## Musik (CC BY 4.0)
Aus der Musikauswahl von Small Magic, Lizenztext: [`LICENSES/CC-BY-4.0.txt`](LICENSES/CC-BY-4.0.txt). Geändert: lautheitsnormalisiert und neu als Ogg Vorbis kodiert.
- „Enchanted Valley“ (Titel) – Kevin MacLeod (incompetech.com), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/
- „Achaidh Cheide“ (Morgentau-Tal) – Kevin MacLeod (incompetech.com), CC BY 4.0
- „Evening Fall (Harp)“ (Städte) – Kevin MacLeod (incompetech.com), CC BY 4.0

## Schriftarten (SIL Open Font License 1.1)
- **Cinzel** – Natanael Gama · https://github.com/google/fonts/tree/main/ofl/cinzel
- **Alegreya** / **Alegreya Sans** – Huerta Tipográfica · https://github.com/google/fonts/tree/main/ofl/alegreya

## Weitere Musik, Umgebungsklänge & Soundeffekte (CC0)
Vollständige Liste pro Datei: [`assets/audio/CREDITS.md`](assets/audio/CREDITS.md). Musik u. a. von RandomMind, cynicmusic, Umplix, yd und Juhani Junkala (SubspaceAudio); Effekte u. a. von Kenney, rubberduck und artisticdude; Zauberklänge prozedural synthetisiert.

## Technik
- **wgpu-hal 30.0.2** (gfx-rs, MIT/Apache-2.0) liegt in `third_party/wgpu-hal/`, mit einer Änderung in `src/vulkan/descriptor.rs`: Verweigert ein Treiber ein Descriptor-Set mit `VK_ERROR_FRAGMENTED_POOL`, wird es aus einem neuen Pool genommen, statt abzustürzen (Mali-G68). Lizenztexte liegen dort bei.
- [Bevy Engine](https://bevy.org) 0.20 (MIT/Apache-2.0)
- Gemalter Look: Portierung von „Small Magic“ v2.2.1 (MIT), siehe oben

## Totems (v9)
- „Carved wooden totem pole“ von Scenario (https://huggingface.co/datasets/scenario-labs/3d-collection, asset_6usnnfkCU2mB2DpxgNWh6Eyv), über Patch (patch.gg), CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). KI-erzeugt (Tripo). Geändert: Texturen auf 512 px verkleinert und als PNG gespeichert; im Spiel als Totem des Schamanen mit Element-Kristall und Siegel.

## Pfade des Aufstiegs (v10.1)
Die 36 Zauber der zweiten Spezialisierung (ab Stufe 40) sind den Zaubereffekten zweier Pakete auf Patch (patch.gg) nachgebaut. Die Effekte dort sind three.js/WebGL; übernommen wurden Formen, Farben und Shader-Rezepte, neu geschrieben für Bevy (`src/magic/arcana.rs`, `src/magic/ascfx.rs`, `assets/shaders/paint/arcana.wesl`).
- **Ultra Elements** von Humpalumps, für Spiele eingerichtet von Patch („Elements“), MIT – Lizenztext: [`LICENSES/MIT-ultra-elements.txt`](LICENSES/MIT-ultra-elements.txt). Vorbilder für Strahlenlanze, Richtspruch, Supernova, Aufbruch, Glutspalte, Absoluter Nullpunkt, Phönix, Flammenwirbel, Windschnitt, Zyklon, Staubteufel, Donnerhall, Gezeitenlanze, Flutwelle, Lavageysir, Polarlichtschleier, Ägide, Schneesturm, Unwetter, Leerenriss, Singularität, Schwarze Flamme, Giftblüte, Ätzwolke und Seuchenschwarm (Farbvorgaben aus seinen Presets).
- **Elemental Sandbox** von Chiro Visuals (mohamedachrefelouafi), über Patch („Elemental abilities“), MIT – Lizenztext: [`LICENSES/MIT-elemental-sandbox.txt`](LICENSES/MIT-elemental-sandbox.txt). Vorbilder für Erdspitzen, Eislanze, Gletscherkrone (das Kristall-Rezept des Eis-Shaders), Glutportal, Sturmlanze, Voltschlinge, Krakenkrone, Glutkrone, Aschefall, Grünes Tor und Wetterleuchten, mit ihren Farben.
- Die 36 Fähigkeitsbilder (`assets/ui/medallions/asc/`) sind Ausschnitte der Vorschaubilder beider Pakete (Standbilder ihrer Demos; die von „Elements“ von Patch unter MIT, die von „Elemental abilities“ von Patch unter CC0), rund zugeschnitten, im Kontrast angehoben und in den Medaillon-Rahmen gesetzt.
