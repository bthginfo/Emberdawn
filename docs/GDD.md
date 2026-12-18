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
Aldmere aus Emberwake (2176 × 2176 m, 20 Gebiete, 18 Städte) ist die offene Welt. Später: eine neue Region der Aschentiefen an der Oberfläche (v2).

## Dungeons (Stand 0.1)
- 34 Dungeons aus Plänen: bei jedem Betreten neuer Seed (`dungeon::enter` → `dungeons::reroll`).
- Generator `raise_seeded`: Gänge gerade oder geknickt, Hallen als Rechteck, mit Flügel oder als Kreuz, Seitenarme auf beiden Seiten, manchmal zwei Räume tief; 3–5 Rudel pro Halle, gelegentlich eines im Gang; Meister in Hallen und Seitenräumen, der letzte in der großen Endhalle.
- Test: jeder Plan mit 40 Seeds zusammenhängend, alle Rudel und Meister auf begehbarem Boden.

## Fahrplan
| Version | Schwerpunkt |
|---|---|
| 0.1 | Fork, Schrägsicht-Kamera, Schnittansicht in Dungeons, Dungeons jedes Mal neu, dichtere Rudel, Test-Bot mit Wegfindung |
| 0.2 | Beute mit Zufallsaffixen und Seltenheiten, Gesundheitskugeln, Champion-/Elite-Rudel mit Eigenschaften, schnelleres Kampftempo |
| 0.3 | Mehrere Ebenen pro Dungeon, Wegpunkte, Schwierigkeitsgrade, Splitscreen-Prüfung |
| 1.0 | Erste runde Fassung: Truhe, Laufzusammenfassung, Tiefen auf Heldenstufe, aufgeräumter HUD (auch Splitscreen), Story-Einstieg, Bot-Urteil PASS/FAIL |
| 1.5 | Glutkräfte auf legendären Teilen, Glutschmiede (Zerlegen, verhüllt kaufen, neu schmieden), Tiefen mit Uhr und Gegnerzähler, Bosse mit Champion-Kraft ab Tiefe 2, schlafende Oberwelt |
| 2.0 | Fertigkeitsrunen, Weltereignisse, Kopfgelder, neue Region |
| 3.0 | Fehlerfrei: Durchsicht aller Systeme, Leistung, Speicherstände, Koop |

## Offene Fragen
- Wie stark das Kampftempo (globale Abklingzeit 1,0 s aus Emberwake) gesenkt wird, ohne die Zauber-Balance zu brechen.
- Wie viele gleichzeitige Gegner das Tablet (Mali-G68) im Dungeon trägt.
