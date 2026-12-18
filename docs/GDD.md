# Emberdawn – Die Aschentiefen
## Spielentwurf (wächst mit dem Spiel)

> Hundert Jahre nach dem Glutgeweckten brennt die Weltenglut von Aldmere wieder – aber ihr Licht wirft Schatten nach unten. Unter dem Land haben sich die **Aschentiefen** aufgetan: Gänge und Hallen, die sich bei jedem Abstieg neu ordnen, voller Brut, die nach oben drängt. Ihr seid ein **Dämmerträger**, einer der wenigen, die die Asche nicht verbrennt. Steigt hinab, immer wieder, und kommt mit Beute zurück.

Offline-Action-RPG für Android-Tablet (Xbox-Controller, zu zweit im geteilten Bild) und Handy (Touch). Bevy 0.20. Fork von Emberwake 10.2.3.

## Säulen

| Säule | heißt | schließt aus |
|---|---|---|
| **Jeder Abstieg ist anders** | Dungeons werden bei jedem Betreten neu ausgewürfelt: Grundriss, Rudel, Elite-Positionen, Beute. | handgebaute Einweg-Dungeons als Hauptinhalt |
| **Viele Gegner, schnelle Treffer** | Rudel von 4–7 Gegnern, Flächenschaden lohnt, Kämpfe dauern Sekunden, nicht Minuten. | lange Einzelkämpfe gegen normale Gegner, Tab-Target-Zähigkeit |
| **Beute, die man lesen will** | Zufallswerte, Seltenheitsfarben, Vergleich auf einen Blick, legendäre Kräfte, die Builds verändern. | Gegenstände nur mit festen Werten |
| **Ein Held, der wächst** | Fertigkeiten, Talentbäume, Spezialisierungen (aus Emberwake), dazu Runen, Schwierigkeitsgrade, endlose Tiefen. | Stufenende ohne Ziel |
| **Couch und unterwegs** | Tablet + 2 Controller im geteilten Bild; Handy mit Touch, alles in ≤3 Eingaben. | Maus-Cursor-Emulation |

## Kamera und Steuerung
- Feste Schrägsicht ca. 54° von oben aus Südost (`player.rs`: `ISO_PITCH`, `ISO_YAW`, `ISO_FOV`), Abstand 11–27 m (Zoom: R3 / Pinch / Mausrad).
- Offene Welt: rechter Stick dreht um den Helden. Dungeons: feste Richtung, Wände zur Kamera hin nur als niedrige Kante.
- Controller wie Emberwake: RT/X/Y/B Fähigkeiten (LT für die zweite Reihe), LB Ausweichrolle, RB Ziel, Steuerkreuz ↑/↓ Tränke, Start Menü, Select Karte.

## Welt
Aldmere aus Emberwake (2176 × 2176 m, 20 Gebiete, 18 Städte) ist die offene Welt. Draußen brechen seit 2.0 Aschenrisse auf (bis 2.0 „Glutrisse“) (Wellen der Tiere des Landes, Lohn in Gold, Marken und Ausrüstung). Eine neue Region ist auf später verschoben.

## Dungeons
- 34 Dungeons aus Plänen: bei jedem Betreten neuer Seed (`dungeon::enter` → `dungeons::reroll`).
- Generator `raise_seeded`: Gänge gerade oder geknickt, Hallen als Rechteck, mit Flügel oder als Kreuz, Seitenarme auf beiden Seiten, manchmal zwei Räume tief; 3–5 Rudel pro Halle, gelegentlich eines im Gang; Meister in Hallen und Seitenräumen, der letzte in der großen Endhalle.
- Test: jeder Plan mit 40 Seeds zusammenhängend, alle Rudel und Meister auf begehbarem Boden.
- Tiefen: Nach dem letzten Meister führt ein Glutriss eine Ebene tiefer (neuer Grundriss, Gegner auf Heldenstufe, ab Tiefe 3 eine Stufe mehr je Tiefe, je Tiefe +16 % Leben, +8 % Schaden, +50 % Glutmarken; bis 2.0 +10 % und eine Stufe schon ab Tiefe 2). Bosse ab Tiefe 2 tragen eine Champion-Kraft.
- Schwierigkeit: Normal, Hart (Leben ×1,35, Schaden ×1,5), Qual I–IV ab Stufe 20/30/40/50; Heldenhaft und Glutpfad ab Stufe 30.

## Beute und Fortschritt
- Seltenheiten grau bis legendär mit Zufallsaffixen; legendäre Teile tragen eine von acht Glutkräften (`data/powers.rs`).
- Glutschmiede in der Gilde: zerlegen (Glutmarken), verhüllt kaufen, neu schmieden. Truhe beim Wirt (70 Plätze).
- Runen (ab Stufe 8/14/20) auf Fertigkeiten mit Abklingzeit; über die Zeit gleich stark (Test `no_rune_outweighs_the_others_over_time`).
- Kopfgelder des Tages (drei Aufträge je Tag, Unerfülltes verfällt, Erfülltes bleibt einlösbar) und Aschenrisse in der offenen Welt.

## Fahrplan
| Version | Schwerpunkt |
|---|---|
| 0.1 | Fork, Schrägsicht-Kamera, Schnittansicht in Dungeons, Dungeons jedes Mal neu, dichtere Rudel, Test-Bot mit Wegfindung |
| 0.2 | Beute mit Zufallsaffixen und Seltenheiten, Gesundheitskugeln, Champion-/Elite-Rudel mit Eigenschaften, schnelleres Kampftempo |
| 0.3 | Mehrere Ebenen pro Dungeon, Wegpunkte, Schwierigkeitsgrade, Splitscreen-Prüfung |
| 1.0 | Erste runde Fassung: Truhe, Laufzusammenfassung, Tiefen auf Heldenstufe, aufgeräumter HUD (auch Splitscreen), Story-Einstieg, Bot-Urteil PASS/FAIL |
| 1.5 | Glutkräfte auf legendären Teilen, Glutschmiede (Zerlegen, verhüllt kaufen, neu schmieden), Tiefen mit Uhr und Gegnerzähler, Bosse mit Champion-Kraft ab Tiefe 2, schlafende Oberwelt |
| 2.0 | Fertigkeitsrunen (Glut/Sturm/Echo), Glutrisse als Weltereignisse, tägliche Kopfgelder in der Gilde, Tiefen-Bonus auf Glutmarken, Rückfrage beim Zerlegen, aufgeräumtes Siegesbild, begrenzte Meldungsspalten. Die neue Region ist verschoben (Welt bleibt Emberwakes 2176 × 2176 m) |
| 3.0 | Fehlerfrei: Befunde des 2.0-Panels (Kopfgelder über Nacht, Kronenbelohnung, Aschenriss fordernder und umbenannt, Gildenamboss, Runen-Rückmeldung, passende Begleiter-Worte, Meldungen je Bild begrenzt), Koop-Dungeon-Bot, keine harten Despawns mehr |

## Offene Fragen
- Ob die globale Abklingzeit (0,8 s seit 0.2, Emberwake 1,0 s) auf dem Tablet schnell genug wirkt.
- Wie viele gleichzeitige Gegner das Tablet (Mali-G68) im Dungeon trägt.
