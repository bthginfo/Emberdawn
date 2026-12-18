# Emberdawn – Die Aschentiefen

Ein **Offline-Action-RPG im Stil klassischer Hack-and-Slay-Spiele** – feste Schrägsicht von oben, Rudel von Gegnern, Beute, Fertigkeiten und Talente, eine große offene Welt und **Dungeons, die bei jedem Betreten neu ausgewürfelt werden**. Gebaut mit **Bevy 0.20 (Rust)** auf der Grundlage von Emberwake.

- **Emberdawn** (Tablet, z. B. Galaxy Tab S9 FE+) mit **Xbox-Controller**, auch **zu zweit im geteilten Bildschirm** – `Emberdawn-Tablet-*.apk`, Paket `com.emberdawn.game`
- **Emberdawn Mobile** (Smartphone, z. B. Galaxy S24 Ultra) mit **Touch** – `Emberdawn-Phone-*.apk`, Paket `com.emberdawn.game.phone`

Beide lassen sich neben Emberwake installieren; Spielstände sind getrennt.

> Hundert Jahre nach dem Glutgeweckten brennt die Weltenglut von Aldmere wieder – doch ihr Licht wirft Schatten nach unten. Unter dem Land haben sich die **Aschentiefen** aufgetan: Gänge und Hallen, die sich bei jedem Abstieg neu ordnen.

## Installation
1. Unter **Releases** die neueste `Emberdawn-Tablet-x.y.z.apk` bzw. `Emberdawn-Phone-x.y.z.apk` herunterladen.
2. „Installation aus unbekannten Quellen“ für Browser/Dateimanager erlauben und das APK öffnen.
3. Tablet: Xbox-Controller per Bluetooth koppeln. Zu zweit: zweiten Controller koppeln und im Titelbildschirm RB (Zwei Spieler) wählen.

Updates lassen sich über ältere Versionen installieren (gleicher Signaturschlüssel).

## Steuerung
**Controller:** linker Stick laufen · rechter Stick Kamera drehen (nur draußen) · R3 Kamera zurück und Zoomstufe · RT/X/Y/B Fähigkeiten (LT halten: zweite Reihe) · LB Ausweichrolle · RB Ziel wechseln · Steuerkreuz ↑/↓ Tränke · A sprechen/plündern · Start Menü · Select Karte.

**Touch:** linke Hälfte ziehen = laufen · rechte Hälfte wischen = Kamera drehen, zwei Finger = Zoom · Fähigkeiten im Bogen unten rechts.

## Änderungen

### v1.0.0 – Die erste runde Fassung
- **Truhe beim Wirt:** Jeder Wirt bewahrt bis zu 70 Ausrüstungsteile für Euch auf („Meine Truhe: einlagern / herausnehmen“), in allen Städten dieselbe Truhe.
- **Abschluss mit Zusammenfassung:** Das Siegesbanner zeigt Zeit, besiegte Gegner und Tode des Laufs. Beim ersten Mal wird erklärt, wofür Glutmarken und Glutkristalle gut sind.
- **Tiefen wachsen mit:** Ab Tiefe 2 kämpfen die Gegner auch auf „Normal“ auf Eurer Stufe (plus eine je Tiefe), je Tiefe +16 % Leben und +10 % Schaden. Ihre Namen tragen den Zusatz „der Tiefe“.
- **Weniger Müll:** Deutlich weniger graue Plunderteile, etwas öfter blau und gelb.
- **Sturmangriff aus der Nähe:** Wird nicht mehr verweigert, sondern wird zum kurzen Stoß mit Betäubung.
- **Wut klingt ab:** Außerhalb des Kampfes fällt die Wut jetzt schnell (8 statt 3 pro Sekunde).
- **Aufgeräumter Bildschirm:** Fertigkeiten unten rechts statt unter dem Helden, „Leiste 1/3“ nur noch, wenn eine andere Leiste belegt ist, „Plündern“ erst nach dem Kampf. Im Splitscreen gilt das auch für den zweiten Spieler. Der Bewegungshinweis erscheint nicht mehr im Dungeon, dafür beim ersten Start ein kurzer Einstieg in die Aschentiefen.
- **Weniger Effekt-Teppich:** Glut-Champions legen nur noch halb so oft Feuerpfützen, Schild-Champions zeichnen ein kleines Zeichen statt eines Kreises über den halben Bildschirm. Mit dem letzten Boss verlöschen Feuer und Warnkreise der Gegner sofort, und ein Boss, der mit einem Schlag fällt, ruft nicht mehr nach Verstärkung.
- **Portale flach am Boden:** Eingang, Ausgang und Glutriss liegen als Siegel auf dem Boden statt als lila Schliere in der Luft.
- **Fehlertafel:** verschwindet nach 12 Sekunden von selbst (bleibt für den nächsten Start gespeichert).
- **Fehler behoben:** „Entity despawned“ beim Ausblenden von Meldungen.
- **Leistung:** Teile außerhalb des Bildausschnitts werden im Dungeon jetzt passend zur Schrägsicht ausgeblendet.

### v0.3.0 – Wege und Qualen
- **Schwierigkeitsgrade:** Am Dungeontor jetzt „Hart“ (für alle) und ab Stufe 20/30/40/50 „Qual I–IV“. Gegner kämpfen auf Eurer Stufe und sind deutlich stärker; dafür mehr Erfahrung, mehr magisches Finden (bis +240 %), öfter episch und legendär, mehr Glutmarken und Glutkristalle.
- **Wegpunkte:** Jede erreichte Stadt ist ein Wegpunkt. In der Karte eine Stadt unter das goldene Fadenkreuz schieben und A drücken: Ihr reist hin (nicht im Kampf).
- **Tiefen:** Die tiefste bezwungene Ebene steht am Dungeontor; drei neue Erfolge für Tiefe 3, 7 und 12. Je Tiefe +10 % Erfahrung und magisches Finden.
- **Aschentiefen:** In großen Hallen steigt Glut aus dem Boden; das Titelbild blickt über die Aschenöde.
- **Splitscreen:** Jede Bildschirmhälfte bekommt automatisch ein breiteres Sichtfeld, damit seitlich genug zu sehen ist.
- **Kampf lesbarer:** Namensleisten nur noch über dem Ziel, verwundeten Gegnern und Elite/Champions, nie unter der oberen Leiste. Frost-Champions zeichnen blaue Frostkreise.
- **Mehr Druck:** Normale Dungeon-Gegner treffen etwa ein Drittel härter.
- **Fehler behoben:** Champion-Rudel lösten beim Betreten die Meldung „Entity despawned“ aus. Wer über den Torwächter direkt wieder hineinging, landete im alten Lauf statt in einem neu ausgewürfelten Dungeon.

### v0.2.0 – Beute und Tiefe
- **Beute mit Zufallswerten:** Ausrüstung würfelt Zusatzwerte aus (kritischer Schaden, Leben pro Treffer, Lebensregeneration, Laufgeschwindigkeit, Schaden gegen Elite, Abklingzeit, magisches Finden, Schaden in Prozent). Magisch (blau) 1–2, selten (gelb) 3–4, episch 4–5, legendär 5–6 Werte; seltene Stücke bekommen eigene Namen. Lichtsäulen zeigen legendäre (Glut) und epische (Arkan) Funde schon von weitem.
- **Gesundheitskugeln:** Besiegte Gegner lassen manchmal rote Kugeln fallen, Elite und Bosse immer. Drüberlaufen heilt 20 % – auch den zweiten Helden in der Nähe.
- **Champion-Rudel:** Jedes fünfte Rudel ist ein Champion-Rudel (3–4 Gegner mit Titel und Kraft): „der Glut“ (Feuerpfützen), „des Frosts“ (Frostkreise), „der Schändung“ (Schattenboden), „der Raserei“ (schnell) und mehr. Auch draußen in der Welt treffen sich Champions.
- **Glutriss – Tiefen:** Nach dem letzten Boss öffnet sich neben dem Ausgang ein Glutriss. Hinein geht es in denselben Dungeon, neu ausgewürfelt, eine Tiefe weiter: Gegner +1 Stufe und stärker je Tiefe, die Truhe voller (ab Tiefe 3 episch).
- **Schnelleres Kampftempo:** globale Abklingzeit 0,8 s (vorher 1,2), Zauber 40 % schneller gewirkt, mehr Mana im Kampf.
- **Freie Sicht:** Hohe Wände und Felsen, die zwischen Kamera und Held stehen, werden ausgeblendet; Höhlenfelsen sind niedriger.
- **Ein Begleiter statt drei:** Im Dungeon geht ein Gefährte mit, zu zweit im Splitscreen keiner. Gegner sind darauf abgestimmt.
- **Lesbarer HUD:** Fertigkeitsplätze ohne nutzbare Fertigkeit und leere Ringe verschwinden. Ein goldener Ring (zweiter Held: blau) zeigt, wo der eigene Held steht.
- **Splitscreen:** Kamera etwas weiter weg, weil jede Hälfte nur halb so breit ist.
- **Leistung:** Gegner und Bauteile außerhalb des Bildes werden im Dungeon früher ausgeblendet und angehalten (48 m statt 85 m).

### v0.1.0 – Die erste Tiefe
- **Neue Kamera:** feste Schrägsicht von oben (ca. 54°), Blick aus Südost, Zoom 11–27 m. Draußen dreht der rechte Stick um den Helden, in Dungeons bleibt die Richtung fest.
- **Schnittansicht in Dungeons:** Die Wände zur Kamera hin sind nur eine niedrige Kante, so verdeckt nichts den Helden.
- **Dungeons jedes Mal anders:** Alle 34 aus Plänen gebauten Dungeons werden bei jedem Betreten neu ausgewürfelt – geknickte Gänge, Hallen mit Flügeln oder als Kreuz, Seitenarme auf beiden Seiten, Sackgassen mit eigenen Rudeln. Die vier Story-Dungeons bleiben handgebaut.
- **Mehr Gegner:** 3–5 Rudel pro Halle mit je 4–7 Gegnern (vorher 2–3), dafür hat jeder einzelne weniger Leben.
- **Neuer Name, neue Pakete, neuer Schlüssel:** Emberdawn installiert sich neben Emberwake.
- Test-Bot: spielt einen Dungeon ohne Hilfe mit Wegfindung durch (`EMBERDAWN_AUTOTEST=crawl`).

## Credits
Alle Inhalte Dritter: [`CREDITS.md`](CREDITS.md). Erbe aus Emberwake: [`docs/emberwake/`](docs/emberwake/).
