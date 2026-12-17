# Emberwake v1 – Review aus vier Perspektiven

Grundlage:
- **Automatisierte Spieltests** (`src/devtools.rs`), alle drei Klassen. Ein Bot spielt Szenarien und fertigt Screenshots an:
  - `tour`: alle Zonen, Dungeon und Brücke
  - `ui`: alle Menüs und Dialoge
  - `quest`: die ersten drei Quests komplett durchgespielt
  - `boss`: Grubbel mit seinem Lager, ohne Unverwundbarkeit
  - `combat`
- **Balance-Rechner** (`examples/balance.rs`): wertet die echten Spielformeln aus (EP-Kurve, Zeit bis zum Sieg, Überlebenszeit).
- **Code- und Architektur-Durchsicht.**
- **Android-Build:** Signatur, exportierte JNI-Symbole und Inhalt des APK geprüft.

---

## 1. Spieler

**Was Spaß macht**
- Der Einstieg geht sofort los: Man startet neben Älteste Maren, sieht das gelbe „!“ und bekommt Hinweise erst dann, wenn sie gebraucht werden. Nach drei Minuten ist die erste Questkette (Schrein → Nordtor → Wildschweine) abgeschlossen.
- Die Zauber fühlen sich gut an:
  - Runensiegel unter den Füßen und an den Händen
  - Feuerbälle mit Funkenschweif
  - Einschlag mit Lichtblitz und Ring
  - Kamera-Wackeln und Hit-Stop bei kritischen Treffern
- Die Controller-Belegung ist schnell verinnerlicht. Die zwei Rauten (normal / LT) zeigen die Tasten direkt an.
- Respekt vor der Zeit: schnelle Regeneration außerhalb des Kampfes, kein Haltbarkeitsverlust, Kutschen, Heimstein und Talente kostenlos umverteilbar.
- Bei der Questbelohnung wählt man aus drei Gegenständen, und der Tooltip vergleicht sie mit der aktuellen Ausrüstung. Dieses MMO-Gefühl funktioniert.

**Was stört**

| # | Befund | Schwere |
|---|---|---|
| S1 | Kämpfe waren in v1 viel zu leicht: normale Gegner lagen nach rund 2 s, Bosse nach etwa 20 s, und der Spieler überlebte 1–3 Minuten. Bis zum Ende gab es keine Spannung. | hoch |
| S2 | Die EP-Kurve passte nicht zu den Zonen. Am Ende des Morgentau-Tals war man Stufe 8 (die Zone ist auf Stufe 6 ausgelegt), beim Finale erst Stufe 17 (ausgelegt auf 20). | hoch |
| S3 | Nahkampffähigkeiten schlagen kurz außer Reichweite einfach fehl („Ziel ist außer Reichweite“). Mit dem Controller wirkt das frustrierend. | mittel |
| S4 | Im Wald und Schnee steckt die Kamera in Baumkronen, und an Gebäuden fehlt ein Kollisionsschutz. | mittel (Baumkronen in v1 behoben) |
| S5 | Normale Gegner schlagen ohne Ausholbewegung zu. Man kann nicht reagieren, Ausweichen lohnt sich nur bei Bossen. | mittel |
| S6 | Das Plündern ist mühsam: Man muss zu jeder Leiche laufen und A drücken. Ein seltener Fund fühlt sich nicht besonders an. | mittel |
| S7 | Die Orientierung fehlt: Der Questtracker sagt nicht, wo das Questgebiet liegt. Nur Minikarte und Karte zeigen die Kreise. | mittel |
| S8 | Nach einem Tod in der Wildnis ist der Weg zum Hub-Friedhof oft weit. | niedrig |
| S9 | Eingaben während der globalen Abklingzeit gehen verloren. Dadurch wirkt das Spiel träge („Taste gedrückt, nichts passiert“). | mittel |

## 2. Kritiker

**Stärken**
- **Eigenständige Optik:**
  - KayKit-Figuren und -Gebäude, kombiniert mit prozedural „gemalter“ Vegetation im Small-Magic-Farbschema
  - zonenabhängiger Nebel und eigene Lichtstimmung
  - ein Interface aus Indigo, Gold und Pergament mit Cinzel- und Alegreya-Schrift, das in sich stimmig ist
- **Die Texte haben Persönlichkeit**, etwa Pips Explosionswitze oder Bauer Tobins Brunnen. Die Hauptgeschichte führt mit den Splittern sauber von Hub zu Hub bis zum Turm.
- Die **Bossmechaniken sind lesbar**:
  - rote Kreise, Kegel und Ringe
  - ein Sicherheitsring bei der Witwe
  - Malvorens Glutlichter als finale Mechanik, bei der man im Licht stehen muss

**Schwächen**
- Die **prozeduralen Tiere** (Eber, Wolf, Bär) wirken neben den KayKit-Figuren grob. Der Eber ist ein brauner Klumpen. Das ist ein Stilbruch.
- Die **Zonengrenzen** verlaufen als fast gerade Gebirgslinien entlang der Achsen. Das sieht man auf der Weltkarte deutlich.
- Die **Siedlungen** sind Häuser auf Gras: ohne Zäune, Lagerfeuer, Laternen oder Leben.
- Die **Geschichte** wird nur über Textfenster erzählt. Es gibt keine Inszenierung beim Questabschluss oder Bosseintritt (abgesehen vom Banner).
- Es gibt **keinen Tag-Nacht-Wechsel und kein Wetter**. Jede Zone hat genau eine Stimmung.

## 3. Game-Dev

**Positiv**
- **Inhalte sind datengetrieben:** Fähigkeiten, Gegner, Items, Quests, NPCs, Talente und Spawns liegen in `src/data`. Klare Plugins (world/combat/ui/…), Messages statt fester Kopplung.
- **Testinfrastruktur:** Ein Autotest-Bot mit Szenarien und ein Balance-Rechner. Beide haben S1 und S2 objektiv aufgedeckt.
- **Mobile-Grundlagen:**
  - Vegetation wird pro Chunk zu je einem Mesh zusammengefasst (256 Draw-Batches statt Tausender Entities).
  - Distanz-LOD: Entfernte Einheiten werden ausgeblendet, ihre Animation pausiert und ihre KI gedrosselt.
  - Auf Android keine Shadow Maps und kein MSAA (laut Bevy-Hinweisen für Mali), Bloom nur auf Qualität „Hoch“.
- **Android-Controller:** Eine eigene JNI-Brücke (`MainActivity` → `nativeKey`/`nativeMotion` → `RawGamepadEvent`), weil gilrs auf Android nicht unterstützt wird. Dazu Rumble über einen VibratorManager-Poller und die System-Zurück-Geste.

**Risiken und Schulden**

| # | Befund | Folge |
|---|---|---|
| D1 | Nicht auf echter Hardware getestet: Mali-G68-Treiber und Leistung bei 2560×1600 sind unbekannt. | Startabsturz oder schlechte FPS möglich. Gegenmaßnahmen: Qualitätsstufen, LOD, keine Schatten, kein MSAA. |
| D2 | Die KI hat keine Wegfindung: Gegner laufen gerade auf ihr Ziel zu, und die Kollision schiebt sie nur zur Seite. | Sie können sich an Felsen verhaken (selten, weil Lager freigeräumt sind). |
| D3 | Telegrafen werden additiv gerendert. | Auf hellem Schnee sind sie schwer zu sehen. |
| D4 | Viele Systeme haben über 15 Parameter. Die SystemParam-Gruppierung ist nur teilweise umgesetzt. | Wartbarkeit leidet. |
| D5 | Kein Kamerakollisionsschutz an Gebäuden. | Kamera clippt durch Häuser. |
| D6 | Die Option `auto_loot` existiert, wird aber nicht ausgewertet. | Totes Setting. |
| D7 | Das APK ist 98 MB groß, die Native-Lib 87 MB. | Akzeptabel für Sideloading; für einen Store wären Feature-Diät und LTO=fat sinnvoll. |

## 4. Publisher

**Pitch:** „Ein komplettes Classic-MMO-Abenteuer offline auf dem Tablet, 4–6 Stunden, mit Controller.“ Dieser Pitch hebt sich klar vom Mobile-Markt ab, der fast nur Free-to-play-Online-Spiele bietet.

**Was für einen Release noch fehlt (Bewertung)**

| # | Thema | Einschätzung |
|---|---|---|
| P1 | Touch-Steuerung | Zielgruppe hier: Spieler mit Controller. Für einen Store wäre ein Touch-Modus Pflicht. Kommt in v3. |
| P2 | Lokalisierung | Nur Deutsch. Englisch würde die Reichweite vervielfachen. Kommt in v3. |
| P3 | Langzeitmotivation | Nach dem Finale fehlt ein Endgame (heroische Gruft, Rufsystem, Sammelziele). Erfolge und Sammelziele kommen in v2. |
| P4 | Barrierefreiheit | UI-Skalierung ist vorhanden. Es fehlen ein Modus für Farbfehlsichtigkeit und eine Abschaltung des Bildschirmwackelns: Das Wackeln ist über die Intensität vorhanden, ein Farbmodus fehlt. |
| P5 | Erster Eindruck | Startbildschirm und Charaktererstellung sind stark. Das App-Icon ist noch schlicht. |
| P6 | Recht | Alles ist CC0 oder OFL und dokumentiert (`CREDITS.md`). Small Magic diente nur als Stilinspiration. |

---

## Priorisierter Plan für v2

| Prio | Maßnahme | adressiert |
|---|---|---|
| ✅ | Neue Balance: Gegner-HP ≈ 3×, Schaden angepasst, Rüstungsformel im WoW-Stil, Boss-HP ×10 und Schaden ×1,25, Elite-Schaden ×1,35. Neue EP-Tabelle mit levelabhängiger Quest-EP. | S1, S2 |
| A | Nahkampf-Assistent: kurzer Ausfallschritt zum Ziel, wenn es bis zu 7 m entfernt ist | S3 |
| A | Eingabepuffer (0,4 s) für Fähigkeiten während GCD und Zauber | S9 |
| A | Ausholbewegung normaler Gegner (0,35 s) mit sichtbarem Schlag-Timing | S5 |
| A | Auto-Plündern (Option, standardmäßig an), Lichtsäule bei seltener Beute | S6, D6 |
| A | Quest-Wegweiser: Richtungspfeil am Minikartenrand und Distanzanzeige im Tracker | S7 |
| A | Kamerakollision mit Gebäuden | S4, D5 |
| B | Überarbeitete Tiermodelle (Eber, Wolf, Bär): Proportionen, Silhouetten, Beinanimation | Kritik |
| B | Natürlichere Zonengrenzen (stärkere Verzerrung) | Kritik |
| B | Belebtere Siedlungen: Lagerfeuer mit Funken, Laternen, Kisten | Kritik |
| B | Zusätzliche Friedhöfe in der Wildnis | S8 |
| B | Telegrafen mit dunklem Unterlegring für hohen Kontrast auf Schnee | D3 |
| B | Erfolge und Sammelziele im Charaktermenü (Statistik) | P3 |

---

## Umsetzung in v2 (Status)

| Maßnahme | Umsetzung | Verifikation |
|---|---|---|
| Balance (S1, S2) | Gegner-HP `120 + 45·L + 2,2·L²`, Schaden `6 + 3,6·L`, sanfterer Einstieg (Faktor 0,62 auf Stufe 1, ab Stufe 6 normal), Rüstung `a/(a+400+85·L)`, Boss ×10 HP / ×1,25 Schaden, Elite ×1,35 Schaden, EP-Tabelle pro Stufe, Quest-EP steigt mit der Stufe | `examples/balance.rs`: Stufe 6 / 10 / 11 / 16 / 20 am Ende der jeweiligen Zone. Normale Gegner fallen nach 5–6 s, man überlebt einen Gegner 30–75 s, drei Gegner gleichzeitig 9–25 s. Bot-Test: Magier Stufe 1 schafft die Wildschwein-Quest (9 Kills). |
| Nahkampf-Assistent (S3) | Ausfallschritt bis 7,5 m vor Nahkampffähigkeiten | Autotest Krieger |
| Eingabepuffer (S9) | 0,45 s Puffer während GCD und Zauber | Autotest |
| Ausholbewegung (S5) | Normale Gegner holen 0,38 s aus, Elite und Boss 0,5 s. Der Treffer landet nur, wenn man noch in Reichweite ist. | Code und Autotest |
| Auto-Plündern (S6, D6) | Option aktiv, Beute „fliegt“ nach 0,7 s zum Spieler, Lichtsäule bei seltener oder epischer Beute | Screenshot Gruft: Toasts „Verrosteter Ring“, „+1 Silber 80 Kupfer“ |
| Quest-Wegweiser (S7) | ◆-Markierung auf bzw. am Rand der Minikarte, Distanz (m) im Tracker | Screenshot: „Borstige Plage · 9 m“ |
| Kamera (S4, D5) | Baumkronen und Gebäude ziehen die Kamera heran | Tour-Screenshots Wald und Schnee |
| Tiermodelle | Eber, Wolf und Bär neu: Brust und Hüfte, Schnauze, Hauer, Ohren, gegliederte Beine, Borstenkamm | Screenshot Wildschwein |
| Zonengrenzen | Stärkere, niederfrequente Verzerrung, keine geraden Linien mehr | Weltkarte |
| Siedlungen | Lagerfeuer mit flackerndem Licht, Funken und Rauch in allen Hubs und Lagern | Tour |
| Friedhöfe (S8) | 10 Geisterheiler-Schreine in der Wildnis, auf der Karte markiert | Code |
| Telegrafen (D3) | Dunkler Unterlegkreis für Kontrast | Bosstest |
| Erfolge (P3) | 16 Erfolge mit Banner, Übersicht im Charaktermenü | Screenshot Menü |
| Gruft-Atmosphäre | Himmel, Wolken und Wasser in der Gruft ausgeblendet, dunkler Hintergrund | Screenshot Gruft |

**Offen für v3:**
- Touch-Steuerung
- Englische Lokalisierung
- Wegfindung (Navmesh)
- Tag-Nacht-Wechsel und Wetter
- Heroischer Gruft-Modus
- Test auf echter Hardware mit Performance-Messung auf dem Mali-G68
