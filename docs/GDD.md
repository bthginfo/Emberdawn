# Emberwake – Die Glut von Aldmere
## Game Design Document (v1-Zielbild)

> Offline-Singleplayer-Action-RPG im Geiste klassischer MMORPGs (Tab-Targeting, Questhubs, Zonen nach Stufenbereich, Klassen mit Ressourcen, Talente, Dungeons, Loot nach Seltenheit) – ohne Online-Zwang. Plattform: Android-Tablet (Samsung Galaxy Tab S9 FE+, 2560×1600) mit Xbox-Controller. Engine: Bevy 0.20 (Rust).

---

## 1. Vision & Säulen

| Säule | Bedeutung im Spiel |
|---|---|
| **„Ein Abend in Azeroth – nur für dich“** | Die vertraute MMO-Schleife (Quest annehmen → Gebiet → Kämpfen/Sammeln → Abgeben → Belohnung wählen → nächster Hub) ohne Wartezeiten, Gruppenzwang oder Grind. |
| **Zauber, die sich gut anfühlen** | Jeder Zauber hat Aufladung, Flugbahn, Einschlag, Licht, Partikel, Kamerareaktion und Sound. Elemente sind sofort unterscheidbar (Feuer orange/gelb, Frost cyan/weiß, Arkan violett/pink, Natur grün, Schatten lila/schwarz, Heilig gold). |
| **Controller first** | Alles – auch Inventar, Talente, Händler, Karte – ist mit dem Gamepad in ≤3 Eingaben erreichbar. Kein Cursor-Emulieren. |
| **Klarheit vor Dichte** | HUD zeigt nur, was im Moment relevant ist. Zielrahmen, Zauberleiste und Questtracker sind lesbar aus 60 cm Tablet-Abstand. |
| **Respekt vor der Zeit** | Autosave, sofortiges Fortsetzen, kurze Wege (Schnellreise zwischen entdeckten Hubs, Reittier ab Stufe 10), keine Strafen beim Tod außer kurzem Laufweg. |

---

## 2. Welt: Aldmere

Kontinent ca. 1 km × 1 km, eine zusammenhängende Welt ohne Ladezeiten, plus instanzierte Dungeon-Bereiche.

| Zone | Stufen | Biom | Hub | Feinde | Zonen-Höhepunkt |
|---|---|---|---|---|---|
| **Morgentau-Tal** | 1–6 | grüne Wiesen, Felder, Bach | Herdmoor (Dorf) | Wildschweine, Wölfe, Schleime, Schlammlinge | Grubbel der Schlammkönig (Elite) |
| **Flüsterwald** | 6–11 | dunkler Wald, Leuchtpilze, Nebel | Dornwacht (Waldläufer-Lager) | Spinnen, Dornlinge, Banditen, Schleier-Akolythen | Hexer Morthos (Elite), Dungeon *Die Hohle Gruft* |
| **Aschenöde** | 11–16 | Vulkanwüste, Glutspalten | Glutfeste (Zwergenfeste) | Glutlinge, Aschenskorpione, Aschenkult | Ignarok, Herzog der Asche (Boss) |
| **Frostgipfel** | 16–20 | Schnee, Eisseen, Kristalle | Reifwacht | Frostwölfe, Yetis, Eisgeister | Ysolde, die Frostkönigin (Boss) |
| **Schleierturm** | 20 | Insel im Zentralsee, Schattenmagie | – | Schleiergeborene | Malvoren der Schleiergeborene (Finale, 3 Phasen) |

**Story:** Die Weltenglut im Herzen Aldmeres erlischt, seit der Schleierkult die Glutkrone zerschlug. Die Splitter verbergen sich bei mächtigen Wächtern in vier Zonen. Der Spieler ist ein *Glutgeweckter* – am Schrein von Herdmoor erwacht – und folgt der Hauptquestreihe „Die erlöschende Glut“ von Hub zu Hub, bis er im Schleierturm Malvoren stellt.

---

## 3. Klassen

Drei Klassen in v1, jeweils mit eigener Ressource, 10 Fähigkeiten (freigeschaltet über Stufen 1–20) und einem Talentbaum (4 Reihen × 3 Talente).

### Krieger – Ressource **Wut** (baut sich durch Treffer auf, verfällt außerhalb des Kampfes)
Heldenhafter Stoß · Sturmangriff · Spalten · Donnerschlag · Kampfrausch · Wirbelwind · Schildwall · Hinrichten · Heldensprung · Glutzorn (Ultimativ)

### Magier – Ressource **Mana** (regeneriert, schneller außerhalb des Kampfes)
Feuerball · Frostblitz · Arkane Geschosse · Frostnova · Blinzeln · Flammenstoß · Eisbarriere · Feuerschlag · Verwandlung · Meteor (Ultimativ)

### Waldläufer – Ressource **Fokus** (regeneriert konstant)
Gezielter Schuss · Schneller Schuss · Giftpfeil · Rückzug · Mehrfachschuss · Wurzelfalle · Geisterwolf (Begleiter) · Verjüngung · Dornensalve · Sturm der Wildnis (Ultimativ)

**Allgemein:** Ausweichrolle (LB, i-Frames), Heil-/Ressourcentränke, Heimstein, Reittier (Stufe 10, Quest „Ein Ross aus Glut“).

### Talente
Ab Stufe 5 ein Punkt pro Stufe (16 Punkte bei Stufe 20). Reihe *n* benötigt 3·(n−1) investierte Punkte. Reihen 1–3: je 3 Talente à 3 Ränge; Reihe 4: drei Schlüsseltalente à 1 Rang. Es ist nicht möglich alles zu lernen → echte Builds (z. B. Feuer-, Frost- oder Arkanmagier). Talente sind jederzeit kostenlos neu verteilbar (Respekt vor der Zeit).

---

## 4. Kampf

* **Tab-Targeting mit Soft-Lock:** RB wählt das nächste Ziel im Sichtkegel (nach Distanz/Winkel gewichtet), ohne Ziel wählt jede Fähigkeit automatisch den besten Gegner.
* **Global Cooldown** 1,0 s (durch Tempo reduziert), Zauberzeiten mit Zauberleiste, Bewegung unterbricht Zauber (Instant-Zauber nicht).
* **Auto-Angriff** für Krieger/Waldläufer, sobald ein Ziel in Reichweite ist.
* **Schadensschulen:** Körperlich, Feuer, Frost, Arkan, Natur, Schatten, Heilig. Rüstung mindert Körperlich, Widerstände (Gegner) bestimmte Schulen.
* **Auren:** Buffs/Debuffs mit Dauer, Ticks (DoT/HoT), Verlangsamung, Wurzeln, Betäubung, Schild-Absorb, Verwandlung.
* **Gegner-KI:** Idle/Wandern → Aggro (Radius abhängig vom Stufenunterschied) → Verfolgen → Angreifen/Zaubern (unterbrechbare Zauberleiste) → Fliehen bei niedriger Gesundheit (Humanoide) → Leinen-Reset zurück zum Spawn.
* **Telegrafierte Bossmechaniken:** rote Bodenmarkierungen (Kreise, Kegel, Linien) mit sichtbarem Füllfortschritt; Phasenwechsel bei HP-Schwellen; Adds; Wutanfall.
* **Gegnerränge:** Normal · Elite (goldener Drache am Zielrahmen, ×3 HP) · Selten (silbern) · Boss (×12 HP, Mechaniken).
* **Tod:** Wiederbelebung am Friedhof des Hubs mit 50 % HP/Ressource und 30 s „Geschwächt“. Kein Gold-/Itemverlust.

---

## 5. Progression

* Stufen 1–20. Benötigte EP: `EP(L) = 150·L + 60·L²` (Summe bis 20 ≈ 177 000).
* Gegner-EP: `40 + 10·L` bei gleicher Stufe, skaliert mit Stufenunterschied (grau = 0 EP, ab 5 Stufen darunter).
* Quest-EP ≈ 12 × Gegner-EP der Queststufe. Zielverteilung: ~60 % EP aus Quests, ~40 % aus Kämpfen.
* Ca. 40 Quests (Hauptreihe + Nebenquests) + Dungeon + Finale ≈ 4–6 Stunden Spielzeit.
* **Item-Progression:** Seltenheit Schlecht (grau) · Gewöhnlich (weiß) · Ungewöhnlich (grün) · Selten (blau) · Episch (lila) · Legendär (orange). Zufallsaffixe im klassischen Stil („… des Bären“ = Stärke + Ausdauer). Questbelohnungen: Auswahl 1 aus 2–3 Gegenständen, passend zur Klasse vorgefiltert.
* **Ausrüstungsplätze:** Kopf, Schultern, Brust, Hände, Beine, Füße, Haupthand, Nebenhand, Hals, Ring, Schmuckstück.
* **Werte:** Stärke/Beweglichkeit/Intelligenz (primär je Klasse) · Ausdauer (HP) · Kritisch · Tempo · Rüstung. Tooltip-Vergleich mit angelegtem Gegenstand (grüne/rote Deltas) und Gegenstandsstufe.

---

## 6. Quests

Typen: Töten · Sammeln (Drop) · Interagieren (Kräuter, Netze verbrennen, Geister befreien) · Sprechen · Erkunden · Boss besiegen · Dungeon.
Marker: gelbes **!** (verfügbar), graues **!** (bald verfügbar), gelbes **?** (abgabebereit). Questgebiete als Kreise auf Minikarte und Weltkarte. Tracker oben rechts mit Fortschritt; verfolgte Quest per Steuerkreuz wechselbar.

---

## 7. Steuerung (Xbox-Controller)

| Eingabe | Aktion |
|---|---|
| Linker Stick | Bewegen (kamerarelativ) |
| Rechter Stick | Kamera drehen · R3: Kamera hinter Spieler zentrieren |
| RT, X, Y, B | Fähigkeiten 1–4 |
| LT halten + RT/X/Y/B | Fähigkeiten 5–8 |
| A | Interagieren (Kontext) / Springen |
| LB | Ausweichrolle |
| RB | Nächstes Ziel · RB halten: Ziel löschen |
| Steuerkreuz ↑ / ↓ | Heiltrank / Ressourcentrank |
| Steuerkreuz ← / → | Verfolgte Quest wechseln |
| L3 | Reittier auf-/absitzen |
| Menü (≡) | Spielmenü (Charakter · Taschen · Zauberbuch · Talente · Quests · Karte · Optionen) |
| Ansicht (⧉) | Weltkarte |

Menüs: Steuerkreuz/Stick = Fokus, A = Bestätigen, B = Zurück, X/Y = Kontextaktion (Anlegen, Verkaufen …), LB/RB = Reiter.
Tastatur/Maus am Desktop als Entwicklungsfallback (WASD, 1–8, Tab, E, Leertaste, Esc).

---

## 8. HUD & UI

* **Oben links:** Spielerrahmen (Emblem, Name, Stufe, HP, Ressource, Buffs).
* **Daneben:** Zielrahmen (Name in Schwierigkeitsfarbe, Rang-Rahmen, HP %, gegnerische Zauberleiste, Debuffs).
* **Oben rechts:** Minikarte (vorberechnete Geländekarte + Live-Icons) mit Zonenname; darunter Questtracker.
* **Unten Mitte:** zwei Controller-Rauten (Leiste 1 / LT-Leiste 2) mit Button-Glyphen, Cooldown-Füllung, Ressourcen-Abdunklung, Reichweiten-Rot; darüber Zauberleiste; ganz unten EP-Leiste.
* **Welt:** Namensplaketten, schwebender Kampftext (Krit größer/gelb, Heilung grün), Questmarker über NPCs, Interaktionsprompt „(A) Sprechen“.
* **Banner:** Zonenentdeckung, Stufenaufstieg, Quest abgeschlossen, Erfolge; Beute-Toasts rechts.
* **Spielmenü:** ein Fenster mit Reitern (LB/RB), konsistente Fokusführung, Tooltip-Panel rechts.

---

## 9. Technik

* Bevy 0.20, eine Codebasis für Desktop (Test) und Android (GameActivity, arm64-v8a).
* Android-Gamepad über eigene JNI-Brücke (MainActivity → Rust-Queue → Bevy-`RawGamepadEvent`), Desktop über gilrs.
* Prozedurales Terrain (Heightmap aus Noise + Zonen/Straßen-Masken, Chunk-Meshes mit Vertex-Farben), Wasser, Objektstreuung, Blob-Schatten (Android ohne Shadow-Maps), Distanznebel, Bloom (Qualitätsstufe).
* Datengetriebene Inhalte (Fähigkeiten, Gegner, Items, Quests, NPCs) in Rust-Modulen unter `src/data`.
* Speicherstand JSON im App-Datenverzeichnis, Autosave (Zonenwechsel, Quest, Stufe, alle 60 s, App-Pause).
* Prozedural synthetisierte Sounds und Musik (Python/Numpy → OGG), CC0-Modelle (siehe CREDITS.md).
