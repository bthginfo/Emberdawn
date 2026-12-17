# Emberwake – Die Glut von Aldmere

Ein **Offline-Singleplayer-Action-RPG** im Stil klassischer MMORPGs – Questhubs, Zonen nach Stufen, Klassen mit eigener Ressource, Talente, Elite-Gegner, telegrafierte Bossmechaniken, Dungeon und Finale – entwickelt mit **Bevy 0.20 (Rust)** in zwei eigenständigen Apps:

- **Emberwake** (Tablet, z. B. Galaxy Tab S9 FE+) mit **Xbox-Controller** – `Emberwake-Tablet-*.apk`, Paket `com.emberwake.game`
- **Emberwake Mobile** (Smartphone, z. B. Galaxy S24 Ultra) mit **Touch-Steuerung** – `Emberwake-Phone-*.apk`, Paket `com.emberwake.game.phone`
- **Emberwake TV** (Google TV / Android TV, z. B. Beamer XGIMI Elfin Flip Laser) mit **Controller**, auf Wunsch **zu zweit** – `Emberwake-TV-*.apk`, Paket `com.emberwake.game.tv`
- **Emberwake Beamer** (Google TV): zeigt nur, was das Tablet überträgt – `Emberwake-Beamer-*.apk`, Paket `com.emberwake.beamer`

Beide lassen sich nebeneinander installieren; Spielstände sind getrennt.

> Die Weltenglut im Herzen Aldmeres erlischt. Als *Glutgeweckter* folgt Ihr der Spur des Schleierkults durch zehn Zonen, die fünf Splitterlande und die Dämmermark – von den Schmugglerhöhlen der Sturmküste über den Nebel des Schattenmoors bis zu Glutschwinge auf dem Drachenkamm –, sammelt die Splitter der Glutkrone, stellt Malvoren im Schleierturm und bringt die verstreuten Funken heim.

## Installation (Tablet)
1. Unter **Releases** die neueste `Emberwake-x.y.apk` herunterladen.
2. Auf dem Tablet „Installation aus unbekannten Quellen“ für den Browser/Dateimanager erlauben und das APK öffnen.
3. Xbox-Controller per Bluetooth koppeln (Xbox-Taste + Pairing-Taste), Spiel starten.

Spielstände liegen im App-Speicher (3 Charakter-Slots allein und 3 für zwei Spieler, Autosave). Updates lassen sich über ältere Versionen installieren (gleicher Signaturschlüssel).

## Touch-Steuerung (Emberwake Mobile)
- **Laufen:** Daumen auf die linke Bildschirmhälfte und ziehen (der Stick erscheint dort, wo der Daumen aufsetzt)
- **Kamera:** auf der rechten Hälfte wischen, mit zwei Fingern zoomen
- **Fähigkeiten:** großer Knopf unten rechts (Platz 1) und sieben Knöpfe im Bogen darum (Plätze 2–8, mit Abklingzeit)
- **Feder:** Ausweichrolle · **Auge:** nächstes Ziel · **Tränke** und **Reittier** unten · **Sprechen/Plündern:** Knopf unten in der Mitte
- **Menü:** drei Striche oben rechts · **Weltkarte:** Minikarte antippen
- **Menüs & Dialoge:** einmal tippen wählt aus, ein zweites Tippen benutzt/kauft; die Hinweisleisten unten sind Knöpfe
- Ein Xbox-Controller funktioniert zusätzlich; Vibration über das Handy

## Die Dämmermark – Erweiterung bis Stufe 60 (v10.2)
Weit im Westen, hinter der Sturmküste, liegt die **Dämmermark**: drei Inseln im Meer, durch Dämme verbunden, über denen seit hundert Jahren die Sonne nicht mehr ganz aufgeht. Die Höchststufe steigt von 50 auf **60**. Der Weg beginnt nach „Vor dem Thron des Leerenfürsten“ bei Aurelia, über den Seufzerdamm westlich von Sturmhafen. Im Norden und Süden führen Landbrücken weiter zum Kristallhain und zum Sporenschlund.

| Gebiet | Stufe | Stadt | Was es ausmacht |
|---|---|---|---|
| **Gezeitengrund** | 50–53 | Perlwacht | türkise Lagune, Korallengärten, Wrackfriedhof, Riffhaie, Panzerschildkröten, Einsiedlerkolosse, Ertrunkene Ritter und Korallenhexen |
| **Titanengrab** | 53–56 | Gebeinwacht | kaltes Knochenfeld zwischen den Rippen eines Titanen, Rippenpass, Mammutsenke, Knochenmammuts, Klippensteinböcke, Grabwölfe, Steinriesen und Titanenwächter |
| **Dämmerreich** | 56–60 | Letztlicht | Silberhain unter violettem Zwielicht, spiegelnder Mondsee, Netzklamm, Glimmfliegen, Schattenfüchse, Dämmerhirsche, Netzweberinnen und Dämmerritter |

- **11 neue Gegnermodelle** (Riffhai, Meeresschildkröte, Plesiosaurier, Einsiedlerkrebs, Mammut, Steinbock, Brachiosaurus, Glühwürmchen, Radnetzspinne, Fuchs, Hirsch), dazu **drei Weltbosse**: Nerathis die Gezeitenschlange, Ymrok der Ungebrochene und Umbrael der Dämmerdrache. Dazu kommen fünf seltene Gegner (Altpanzer, Kiefer der Tiefe, der Alte Wanderer, Silbergeweih, Mutter der Netze). Die Weltbosse lassen ein episches Setteil fallen, mit 20 % Chance ein legendäres.
- **Drei neue Städte** mit eigenem Grundriss, eigenen Bewohnern (Questgeber, Gasthaus, Waffenkammer, Stall), Friedhof und Kutschen. Jedes Land hat eigene Musik, eigenes Licht und eigene Pflanzen. Wasser, Gras und Himmel sind im Gezeitengrund türkis, im Titanengrab kalt-grau und im Dämmerreich violett mit Sternen.
- **Sechs neue Dungeons** mit je drei Bossen: *Das Wrack der Seufzerin* (51–52), *Die Versunkene Hochstadt* (52–53), *Die Schädelhallen* (54–55), *Das Titanenherz* (55–56), *Der Dämmerturm* (57–58) und *Das Mondgrab* (59–60).
- **Schlachtzug „Die Krone der Dämmerung“** (Stufe 60): sieben Abschnitte und sechs Meister – Torwächter Gramm, die Zwillingsschatten, der Morgenfresser, Hofmagierin Selenne, Dämmerritter Kaelith und zuletzt Nyxara, die Dämmerkönigin. Wie beim Thron des Leerenfürsten sind die Bosse zäher. Es gibt dreifache Abzeichen und Beute fünf Stufen höher.
- **Vier neue Ausrüstungssets**: Tiefenperle, Titanengebein, Mondsilber und Dämmerkrone.
- **Kampagne:** 39 neue Quests und 6 Tagesquests. Sie bringen Ruf bei der neuen **Dämmerwacht**, die neben der Splitterwacht im Charakterbogen steht. Dazu kommen neue Sammelpunkte (Riesenmuscheln, Runenknochen, Mondblüten) und 15 neue Erfolge.
- **Stufen 51–60:** Talentpunkte gibt es nur bis Stufe 50. Ab dann wächst der **Pfad des Aufstiegs** weiter: ein Punkt pro Stufe bis 60, höchstens 28. Glutstufen beginnen jetzt auf Stufe 60.

Spielstände laufen weiter. Das APK ist mit demselben Schlüssel signiert und lässt sich über die alte Version installieren.

## Pfade des Aufstiegs – die zweite Spezialisierung ab Stufe 40 (v10.1)
Ab **Stufe 40** wählt jeder Held bei **Gildenmeisterin Odila** in Herdmoor einen **Pfad des Aufstiegs**. Er kommt zum Weg der Meisterschaft von Stufe 30 hinzu und ersetzt ihn nicht. Jede Klasse hat zwei Pfade. Jeder bringt einen eigenen Talentbaum (13 Talente, fünf Reihen) und **drei neue Zauber**, die über den Baum freigeschaltet werden (Reihe 1, 3 und 5).

| Klasse | Pfad | Zauber |
|---|---|---|
| Krieger | **Sonnenklinge** | Strahlenlanze (Sprung als Lichtlanze durch alle Feinde), Richtspruch (Lichtsäule, betäubt), Supernova (heilt je Treffer) |
| Krieger | **Erdenbrecher** | Erdspitzen (Felsspitzen in einer Linie), Aufbruch (Felsschollen, betäubt), Glutspalte (aufgerissene Erde, brennt) |
| Magier | **Frostfürst** | Eislanze, Gletscherkrone (hält fest), Absoluter Nullpunkt (friert alles ein und zersplittert es) |
| Magier | **Phönixrufer** | Phönix (Feuervogel durch alle Feinde), Glutportal (Glutregen), Flammenwirbel (Feuertornado, zieht Feinde hinein) |
| Waldläufer | **Windläufer** | Windschnitt, Zyklon (jagt den nächsten Feind), Staubteufel (vier jagende Wirbel) |
| Waldläufer | **Donnerschütze** | Sturmlanze, Voltschlinge (hält fest), Donnerhall (sechs Blitzschläge) |
| Schamane | **Gezeitenrufer** | Gezeitenlanze, Krakenkrone (Krakenarme halten fest), Flutwelle (wirft weit zurück) |
| Schamane | **Vulkanrufer** | Lavageysir, Glutkrone, Aschefall (Feuerstein vom Himmel, betäubt) |
| Druide | **Polarlichthüter** | Polarlichtschleier (Heilfläche), Grünes Tor (heilt und trifft mit Dornen), Ägide (40 % weniger Schaden) |
| Druide | **Wetterwächter** | Wetterleuchten (Blitzkugel), Schneesturm (verlangsamt), Unwetter (Gewitter zieht mit Euch) |
| Totenbeschwörer | **Leerenrufer** | Leerenriss, Singularität (zieht alles zusammen und fällt in sich), Schwarze Flamme |
| Totenbeschwörer | **Säurebeschwörer** | Giftblüte, Ätzwolke (+15 % erlittener Schaden), Seuchenschwarm (jagt acht Feinde) |

- **Punkte:** einer für jede Stufe ab 40 (also 11 auf Stufe 50 und 21 auf Stufe 60) und einer für jede zweite Glutstufe, höchstens 28.
- **Talentbaum:** Menü → Talente → **X** (Spezialisierung) → **X** (Aufstieg). Auf dem Handy über den Knopf in der Hinweisleiste.
- **Wechseln** kostet 15 Gold. Die verteilten Punkte bleiben für den alten Pfad aufbewahrt.
- **Die Effekte** sind den Zaubereffekten zweier Pakete auf patch.gg nachgebaut: *Ultra Elements* (Humpalumps) und *Elemental Sandbox* (Chiro Visuals), beide MIT. Dazu gibt es neue Gebilde aus Kristall, Fels, Energie, Fleisch, Leere und Ranken mit eigenem Shader: Eiskronen, Lichtsäulen, Feuertore, Tornados, Krakenarme, Polarlicht-Vorhänge, Kuppeln und Risse. Ihre Vorschaubilder sind die neuen Zauberbilder. Siehe `CREDITS.md`.

## Reittiere wählen (v10.0.1)
- **Neuer Menü-Reiter „Reittiere“** (zwischen Handwerk und Karte): Er zeigt alle Tiere des Stalls. **A** sattelt eines der eigenen. Das gesattelte kommt, wenn Ihr ruft (L3 bzw. Pfoten-Knopf). Was noch fehlt, steht dort mit Preis und Stufe. Gekauft wird weiter im Stall der Kutscher.
- Die Ställe aus 9.10 (acht Tiere vom Wollbock bis zum Jungdrachen) sind jetzt Teil von 10.x. Version 10.0.0 kannte sie nicht und hat beim Speichern die gekauften Tiere verloren. 10.0.1 holt sie aus der vorigen Sicherung zurück, wenn diese sie noch hat. Sonst bekommt ein Held ab Stufe 40 den Jungdrachen zurück.

## Die Splitterlande – Erweiterung bis Stufe 50 (v10.0)
Hinter dem Drachenkamm ist die Welt zerbrochen. In den vier Ecken jenseits des Meeres und in der Astralweite liegen fünf neue Länder, jedes mit eigener Stadt, eigenen Gegnern, Erzen, Kräutern, Musik und Geräuschen. Die Höchststufe steigt von 40 auf **50**.

| Gebiet | Stufe | Stadt | Was es ausmacht |
|---|---|---|---|
| **Himmelsbruch** | 40–42 | Windhorst | schwebende Klippen über dem Riss, Federsteppe, Klippenflieger, Sturmkrähen, Himmelsrochen und Wolkenlöwen |
| **Urzeitkessel** | 42–44 | Farnwacht | Riesenfarne, Glutkrater, Teersümpfe, Hornbullen, Plattenrücken, Teerkrokos und Echsenkönige |
| **Sporenschlund** | 44–46 | Myzelheim | Leuchtpilzwald, Brutkammern, Faulwasser, Myzelameisen, Mantis, Leuchtschnecken und Sporendrachen |
| **Kristallhain** | 46–48 | Prismenhall | klingende Kristallhaine, Splittertal, gläserner Spiegelsee, Glaswespen und Kristallwyrmlinge |
| **Astralweite** | 48–50 | Sternenanker | Sternenstaub, Nebelwirbel, Zeitenbruch, Astralquallen, Leerenaale, Sternenlöwen und der Thron des Leerenfürsten |

- **26 neue Gegnermodelle** (Flugsaurier, Dinosaurier, Rieseninsekten, Meereswesen in der Luft, Kristall- und Leerendrachlinge u. a.), dazu fünf **Weltbosse** (Tempestor, Rex Magmaris, Ssylla, Aurelith, Vorathul) und fünf seltene Gegner. Weltbosse lassen zusätzlich ein episches Setteil fallen, mit 20 % Chance ein legendäres.
- **25 neue Bewohner** in den fünf Städten: Händler, Waffenkammer, Gasthaus, Stall und Questgeber, dazu Werber an jedem neuen Dungeon-Tor.
- **Zehn neue Dungeons** mit vier bis fünf Bossen und Seitenhallen: Wolkentempel, Sturmadlerhorst, Glutkratergruben, Echsenkönigsnest, Myzelbrut, Faulwassergrotten, Prismenminen, Klingender Dom, Sternwarte des Zeitenbruchs und Seelenbrunnen. Jede Halle hat das Licht ihres Landes.
- **Schlachtzug „Thron des Leerenfürsten“** (Stufe 50): sieben Abschnitte und sechs Meister – Kaelzor, Nox, Kometenherz, Astrael, Azhuul und zuletzt Azoth. Die Bosse sind deutlich zäher, dafür gibt es dreifache Abzeichen und Beute fünf Stufen höher.
- **Sechs neue Ausrüstungssets**: Sturmschwinge, Urzeithorn, Sporenchitin, Prismenglanz, Sternenleere und das Set des Leerenfürsten, jedes mit eigenem Aussehen.
- **Klassen:** Jede Klasse lernt auf Stufe 42 und 47 eine neue Fähigkeit und bekommt einen **dritten Weg der Meisterschaft** (Sturmbrecher, Astralweber, Fallensteller, Geistwandler, Sternenhüter, Seelenschmied) mit eigenem Talentbaum. Ab Stufe 40 gibt es jede zweite Stufe einen Talentpunkt.
- **12 Plätze und drei Leisten:** RB halten und X/Y/B/RT belegen die Plätze 9–12. **LT + Steuerkreuz links/rechts** (Tastatur: `^`) wechselt zwischen drei Leisten. Am Telefon gibt es einen dritten Knopfring und einen Leisten-Knopf. Alte Leisten werden zur ersten der drei.
- **Kampagne, Tagesquests und Ruf:** 63 neue Quests und 15 Tagesquests, die sich jeden Tag erneuern. Sie bringen Ruf bei der **Splitterwacht** (Freundlich → Wohlwollend → Respektiert → Ehrfürchtig). Dazu kommen 17 neue Erfolge.
- **Glutstufen:** Auf Stufe 50 läuft die Erfahrung weiter. Jede Glutstufe gibt +0,5 % Schaden und Gesundheit (bis zu 100 Glutstufen). Abzeichen gibt es weiterhin.
- **Handwerk Stufe 4** (bis Fertigkeit 200): Sternenblüte, Astralit und Eisenfarn, neue Sammelpunkte, Sternenheiltränke und epische Rüstung.

Spielstände aus 9.x laufen weiter. Das APK ist mit demselben Schlüssel signiert und lässt sich über die alte Version installieren.

## Vom Tablet auf den Beamer streamen (v9.8.1)
Das Tablet rechnet, der Beamer zeigt Bild und Ton. Die Controller bleiben mit dem Tablet gekoppelt. Das funktioniert allein und zu zweit.

1. Auf dem Beamer die Beamer-App installieren (Downloader-App, Adresse `emberwake-beamer.vercel.app/beamer.apk`), auf dem Tablet `Emberwake-Tablet-*.apk` (über die alte Tablet-App, die Spielstände bleiben).
2. Beide Geräte ins gleiche WLAN bringen, am besten 5 GHz. Am Beamer den Spielmodus einschalten.
3. Zuerst Emberwake auf dem Tablet öffnen, dann am Beamer „Emberwake Beamer“ starten.
4. Auf dem Tablet „Mikrofon“ erlauben (nur beim ersten Mal; das ist für den Spielton nötig) und dann „Jetzt starten“ tippen.
5. Zum Beenden die Zurück-Taste der Fernbedienung drücken oder in der Benachrichtigung des Tablets „Beenden“ tippen.

Seit 9.8.2 passt sich die Bildrate dem WLAN an, der Ton hat einen Puffer gegen Funkschwankungen und Vorrang vor dem Bild. OK auf der Fernbedienung blendet während der Übertragung Messwerte ein. Tablet-App und Beamer-App müssen dieselbe Version haben (ab 9.8.2 Protokoll 2).

Alles Weitere, auch was hilft, wenn es hakt: [`docs/BEAMER-STREAM.md`](docs/BEAMER-STREAM.md).

## Ställe: Reittiere für Gold (v9.10)
Gold hat jetzt ein Ziel. Jeder Stallmeister (die Kutscher in allen zehn Orten) zeigt unter „Zeigt mir die Reittiere in Eurem Stall“ acht Tiere zum Kauf: eigene Gestalt und Farbe, eigenes Tempo, eigene Rufzeit. Was gekauft ist, steht in jedem Stall bereit; dort wird auch umgesattelt.

| Reittier | Tempo | kommt in | ab Stufe | Preis |
|---|---|---|---|---|
| Glutross (Quest in Dornwacht) | +75 % | 1,2 s | 10 | – |
| Wollbock (Bergwidder) | +80 % | 1,0 s | 10 | 4 Gold |
| Dornkeiler | +85 % | 1,2 s | 14 | 9 Gold |
| Bernsteinbär | +90 % | 1,5 s | 18 | 18 Gold |
| Reifwolf | +100 % | 0,7 s | 22 | 30 Gold |
| Smaragdläufer (Laufechse) | +110 % | 1,0 s | 26 | 50 Gold |
| Nachtweberin (Riesenspinne) | +115 % | 1,2 s | 30 | 75 Gold |
| Aschenmähre (Ross aus Fels und Glut) | +125 % | 1,2 s | 34 | 120 Gold |
| Jungdrache | +140 % | 1,8 s | 40 | 250 Gold |

- Kaufen kann nur, wer das Glutross schon hat (die Quest bei Kutscherin Mira bleibt der Einstieg).
- Zum Vergleich: Alle Quests zusammen bringen rund 6,6 Gold, ein Umlernen kostet 5. Die teuren Tiere sind Ziele für lange Zeit.
- Zu zweit: Der Stall gehört beiden. Was Spieler 1 kauft und sattelt, reitet auch Spieler 2.
- Zwei neue Erfolge: *Stallbesitzer* (drei Reittiere) und *Drachenreiter*.
- Behoben: Gesprächsfenster wurden in jedem Bild neu aufgebaut. Lange Listen (Stall, Ausrüstung aufwerten, Gruppe) folgen jetzt der Auswahl, und Gespräche kosten weniger Leistung.
- Bilder aller Tiere: `EMBERWAKE_AUTOTEST=mounts`, der Stall-Dialog: `EMBERWAKE_AUTOTEST=stable`.

## Durchsicht: Fehler in Kampf, Quests, Speicherständen und Beamer-Stream (v9.9)
- **Kampf:**
  - Auren, die den erlittenen Schaden ändern, wirken jetzt auch auf Gegner und Gefährten. Graunas Hexenschild macht sie wirklich unverwundbar, das Todesmal bringt seine 15 %.
  - Die **Ausweichrolle schützt** in ihrer ersten Viertelsekunde vor Schlägen, Geschossen und Bodenmarkierungen. Gift und Brand laufen weiter.
  - Wer genau in der Mitte eines Kegelangriffs stand, wurde manchmal nicht getroffen. Das ist behoben.
  - Wirbelwind und Zeitfessel konnten doppelt kritisch treffen.
  - Bosse lassen sich höchstens 1,5 s festwurzeln.
  - Ein Gegner, der auf dem Rückweg an einer Ecke hängen blieb, steht nach 8 s wieder an seinem Platz. Vom Boss gerufene Helfer verschwinden, wenn der Kampf abgebrochen wird.
  - Eber und Raptoren springen ihr Ziel jetzt sichtbar an.
  - Die Große Seuche springt nur noch auf Gegner über, die schon kämpfen oder nah stehen, nicht mehr durch Wände auf den ganzen Dungeon.
  - Eine kurz vor dem Tod gedrückte Fähigkeit wird beim Aufstehen nicht mehr gewirkt. Das Beben im Dungeon wird nicht mehr von der Rüstung geschluckt.
- **Quests:**
  - Ein Absturz bei Spielständen, in denen eine später erweiterte Quest offen war, ist behoben.
  - Überzählige Questgegenstände bleiben nach der Abgabe nicht mehr in den Taschen. Vorhandene Reste räumt das Laden weg.
  - Die Abgabe scheitert nicht mehr an vollen Taschen, wenn sie selbst Platz schafft oder die Tränke auf einen Stapel passen.
  - Ab Stufe 25 gibt es Gluttränke als Belohnung, Beute und beim Händler (bisher höchstens Stufe 15).
  - Neun Questtexte nannten die falsche Himmelsrichtung (Küste, Moor, Hexenkreis, Kristallpalast).
  - „Held des Morgentau-Tals“ hängt nicht mehr an den Glutpfad-Quests ab Stufe 30.
- **Speicherstände:**
  - Geschrieben wird erst vollständig auf den Speicher, dann ersetzt. Der vorige Stand bleibt als `.bak` daneben und wird gelesen, wenn der neue nicht lesbar ist.
  - Ein unlesbarer Stand wird als `.unlesbar` aufbewahrt statt überschrieben.
  - Wer in einem Dungeon zum Titel ging und weiterspielte, fand ihn leer vor. Das ist behoben.
- **Zu zweit:**
  - Spieler 2 bekommt die Questbelohnung (Tränke oder das passendste Stück) und nach einem Dungeon Marken, Kristalle, ein Beutestück und den Fortschritt für die Spezialisierungspunkte.
  - Der Controller von Spieler 2 wird beim Erschaffen nicht mehr Spieler 1 zugeschlagen.
  - Der Todesbildschirm deckt nur die Hälfte des Gefallenen. Der Heimstein prüft den Kampf beider Helden.
- **Bedienung und Leistung:**
  - Gehaltene Richtungen blättern in Menüs, Taschen und beim Händler wieder weiter.
  - Anzeigen und Namensschilder werden nur neu gesetzt, wenn sich ihr Text ändert.
- **Anzeige und Menüs:**
  - Auf gesperrten Plätzen der Aktionsleiste steht „Stufe N“ jetzt mittig und mit Schatten über dem Zeichen, statt am Rand abgeschnitten zu werden.
  - Leere Taschenplätze sind schlichte, dunkle Kreise. Bisher sah jeder aus wie ein gerahmter Ring.
  - Die Karte zeigt „Orte“ und „Splitter“ in der Kopfzeile; das Schild, das einen Teil der Karte verdeckte, ist weg.
  - Im Questbuch steht hinter der Quest „verfolgt“ oder „abgeben“ statt eines einzelnen Punktes.
- **Landschaft:**
  - **Acht neue Baumarten**, alle gemalt wie die bisherigen: Birken (in eigenen Hainen), Bäume in Blüte, rote Ahorne, Trauerweiden im Moor und in der Wildnis, Schirmbäume auf der Steppe, Dschungelriesen, gebleichtes Totholz (im Moor und in der Wüste glüht nichts mehr) und blühende Büsche. Sie stehen an den Plätzen der bisherigen Bäume; Wege, Lager und Questorte bleiben, wo sie waren.
  - **Unterholz** zwischen Gras und Bäumen: Farne, Baumstümpfe mit Wurzeln, bemooste Stämme, Lupinen, breitblättrige Dschungelpflanzen, Fliegenpilze, Treibholz, Kiesel, Eissplitter, verkohlte Stümpfe und Gerippe. Je Gebiet eine eigene Mischung, in Flecken statt gleichmäßig verteilt. Man läuft hindurch, nichts davon versperrt den Weg.
  - Kristalle sind sechsseitige Säulen mit Spitze statt Kegel, in der Glaswüste bernstein- und grünfarben. Pilze haben gewölbte, gefleckte Hüte, Schilf hat Rohrkolben, Glutspalten sind ein aufgebrochener Felskranz mit glühenden Rissen.
  - Zum Ansehen: `EMBERWAKE_AUTOTEST=scenery` fährt alle zehn Gebiete ab, `EMBERWAKE_PROPSHEET=1 EMBERWAKE_AUTOTEST=props` legt die Kleinobjekte in Reihen aus.
- **Licht:**
  - **Wolkenschatten** ziehen langsam über das Land (Boden, Gras, Blumen, Bäume, Felsen, Figuren und Häuser), nicht in Dungeons.
  - Bernsteinsteppe, Smaragdwildnis, Glaswüste und Drachenkamm haben **eigenes Licht und eigenen Himmel**: goldener Staub, feuchtes Grün, gleißendes Weiß, roter Rauch. Bisher liehen sie sich den Himmel anderer Gebiete.
- **Modelle:** Die Spieldaten schrumpfen von 103 MB auf 71 MB. `tools/strip_anims.py` entfernt aus den Figuren und Tieren alle Bewegungen, die das Spiel nie abspielt, und dünnt überdichte Schlüsselbilder auf 30 je Sekunde aus. Das Spiel lädt schneller und die APK wird kleiner.
- **Beamer-Stream:** holt nach Funkhängern auf, statt Bilder zu verwerfen, und verliert durch Schlüsselbilder keine Bitrate mehr. Einzelheiten in [`docs/BEAMER-STREAM.md`](docs/BEAMER-STREAM.md).

## Zu zweit mit eigenen Helden (v9.8)
Auf dem Tablet, dem Beamer und dem Rechner lässt sich das ganze Abenteuer zu zweit spielen. Jede Person hat dabei einen eigenen Helden. Auf dem Handy gibt es das nicht.
- **Titel:** Oben wählt man **„Allein“** oder **„Zu zweit“**, mit LB/RB, ←/→ oder durch Antippen.
  - Zu zweit gibt es **drei eigene Speicherplätze**, getrennt von denen für allein.
  - Jeder Platz zeigt beide Helden mit Klasse, Stufe und Gebiet. Mit Y wird er gelöscht, nach Rückfrage.
- **Helden erschaffen:** Zuerst wählt Spieler 1 Klasse, Namen und Aussehen, danach Spieler 2.
  - Für Spieler 2 sind eine andere Klasse, ein anderer Name und ein anderes Aussehen vorgeschlagen.
  - Mit B kommt man von Spieler 2 zurück zu Spieler 1.
- **Im Spiel:** Der Bildschirm teilt sich, links Spieler 1, rechts Spieler 2.
  - Jeder hat eigene Anzeigen, Fähigkeiten, Talente, Taschen, Beute und Erfahrung. Beide steigen gemeinsam auf.
  - Der zweite Controller steuert Spieler 2: Laufen, Kamera, Fähigkeiten, Ziel (RB), Ausweichen (LB) und Tränke auf dem Steuerkreuz.
  - **Start** auf dem zweiten Controller öffnet das Menü von Spieler 2 mit Charakter, Taschen, Zauberbuch, Talenten und Karte. **Select** öffnet die Karte.
  - Fällt Spieler 2, steht er nach 10 Sekunden wieder auf. Fallen beide, kehren sie gemeinsam zurück.
  - Gespräche, Händler, Quests annehmen und die Wahl der Spezialisierung laufen über Spieler 1. Questgold und Erfahrung bekommen beide.
  - Ohne zweiten Controller folgt Spieler 2 von selbst, kämpft mit und trinkt Heiltränke. Sobald ein Controller verbunden ist, übernimmt er.
  - Beide Helden werden zusammen gespeichert: automatisch, im Menü und beim Beenden.
- **Schwieriger zu zweit:** Alle Gegner haben **doppelt so viel Leben** und **schlagen ein Viertel härter zu**, in der Welt wie in den Dungeons, zusätzlich zur gewählten Dungeon-Stufe.
- **Kamera:** Sie bleibt nicht mehr hinter Stadtmauern und Torhäusern stehen, sondern rückt wie bei Häusern davor.
- Die bisherige Variante bleibt im Spiel allein erhalten: Ein zweiter Controller kann mit Start einen Gildengefährten übernehmen (v8).

## Spezialisierungen, sichtbare Ausrüstung, neue Zauberbilder und automatischer Angriff (v9.7)
- **Kamera bei Bäumen:** Die Kamera rückt nicht mehr an den Helden heran, wenn ein Baum zwischen ihr und dem Helden steht. Laub vor dem Helden wird ausgeblendet. Steht die Kamera unter einer Krone, verschwindet das Laub über ihr früher.
- **Spezialisierungen ab Stufe 30:** Jede Klasse hat zwei Wege, jeder mit eigenem Talentbaum und drei neuen Fähigkeiten. Gewählt wird bei Gildenmeisterin Odila in Herdmoor.
  - Punkte gibt es ab Stufe 30 für jede Stufe, für die ersten heroischen Siege in sechs Dungeons und für die Meilensteine des Glutpfads, höchstens 22 von 28 Rängen.
  - Die erste Wahl kostet nichts, ein Wechsel 5 Gold. Die Talente des verlassenen Wegs werden aufbewahrt und kommen beim Zurückwechseln wieder.
  - Die Wahlkarten zeigen die Werte so, wie sie im jeweiligen Weg wären.
  - Die Bestätigung eines Wechsels nennt, was ruht, und lässt sich nicht durch versehentliches Doppeltippen auslösen.
- **Ausrüstung sieht verschieden aus:** Jedes Teil hat eine eigene Form, abhängig von Name, Platz, Stufenband, Seltenheit und Dungeon-Garnitur. Helme, Schulterstücke, Waffen, Schilde und Umhänge unterscheiden sich deutlich.
- **Zauberbilder:** Jede Fähigkeit hat ein eigenes gemaltes Symbol und eigene Effekte für Wirken, Flug und Einschlag: Runen-, Stern-, Uhr-, Sonnen-, Mond- und Klauensiegel, Risse im Boden, Splitter, Lichtlachen, Strahlen. Große Zauber nehmen sich zurück, wenn schon viel los ist.
- **Automatischer Angriff:** Zwischen den Fähigkeiten kämpft der Held von selbst weiter.
  - Krieger schlagen, Waldläufer schießen mit dem Bogen.
  - Magier und Nekromanten werfen ein kleines Stab-Geschoss, etwa ein Fünftel eines Hauptzaubers und ohne Mana.
  - Schamanen und Druiden schlagen aus der Nähe und schießen auf Abstand. Bär, Wolf und Geisterwolf beißen nur.
  - Er greift nur Gegner an, die schon kämpfen, schießt nicht durch Wände und weckt keine verwandelten Gegner. Gefährten und Begleittiere lassen Schafe ebenfalls in Ruhe.
  - Abschaltbar unter Optionen → „Automatischer Angriff“. Der Charakterbogen zeigt seinen Schaden pro Sekunde.
- **Bedienung:**
  - Die Controller-Knöpfe lassen in der Mitte Platz für den Helden.
  - Lange Listen zeigen am Rand eine goldene Kante, solange mehr folgt.
  - Taps auf dem Handy gehen bei einem Ruckeln nicht mehr verloren.
  - Der Zielrahmen ist besser lesbar, die Lebensanzeige zeigt nie mehr als das Maximum, die Ressourcenzahl hat Kontrast.
  - Erfolgsbanner liegen über den Namensschildern, die Gebietsnamen auf der Karte stehen auf einem dunklen Band.

## Frisuren repariert (v9.5.2)
- **Frisuren sitzen am Kopf jeder Figur** (Ritter, Barbar, Magier, Schurke, mit Kapuze), statt über dem Scheitel zu schweben oder abzustehen:
  - Die lange Mähne ist eine Haarkappe mit Strähnen den Rücken hinab, statt einer Scheibe hinter dem Kopf.
  - Haarknoten, Dutt und Irokesenkamm sitzen auf dem Scheitel.
  - Pferdeschwanz und Zöpfe hängen am Hinterkopf bzw. hinter den Ohren.
- Gemessen ist das an den echten Köpfen der Figuren. Der Testablauf `hairs` zeigt jede Frisur an jeder Figur von vorn und von hinten.

## Fähigkeiten aller Klassen geprüft (v9.6)
- **Druide, Tiergestalten:**
  - In Bären- oder Wolfsgestalt zeigt die Leiste die Fähigkeiten des Tieres. Das gilt am Controller samt zweiter Leiste und auf dem Handy für den Fähigkeitenbogen. Über den Knöpfen steht „Bärengestalt“ oder „Wolfsgestalt“.
  - **Bär:** Prankenhieb, Prankenwirbel, **Knurren** (neu, Spott), **Wilde Regeneration** (neu, 25 % Leben über 6 s), **Wilder Ansturm** (neu, Sturmangriff mit Betäubung), Baumrinde, Zerfetzen (wechselt zum Wolf), **Eigene Gestalt**. Dazu 25 % weniger Schaden, 20 % mehr Leben, mehr Bedrohung.
  - **Wolf:** Zerfetzen, Wilder Biss, Wilder Ansturm, **Spurt** (neu, +60 % Tempo), Wilde Regeneration, Baumrinde, Prankenhieb (wechselt zum Bären), Eigene Gestalt.
  - Eine Tierfähigkeit nimmt die Gestalt gleich mit an. Ein Druidenzauber verlässt sie zu Beginn des Wirkens. Gestalten enden auch beim Aufsitzen, Reisen und Tod.
- **Alle Klassen:**
  - Flächenangriffe ohne Gegner in Reichweite kosten nichts mehr („Kein Gegner in Reichweite.“).
  - Ziele hinter Dungeonwänden sind nicht anwählbar („Das Ziel ist nicht in Sicht.“).
  - Sturmangriffe, Sprünge, Blinzeln und Rückzug halten an Wänden und Wasser.
  - Wirken im Laufen meldet „Nicht während der Bewegung.“
  - Talentfähigkeiten sind ab Stufe 25 erlernbar, dann sind 21 Punkte erreichbar.
- **Einzelne Korrekturen:**
  - Brand und Blutung entsprechen jetzt dem Tooltip. Pyroschlag brannte vorher 3,6-mal so stark.
  - Verwandlung hält bei Elitegegnern die versprochenen 12 s.
  - Je Totem-Art steht nur ein Totem.
  - Gewittersturm stößt Gegner wirklich zurück.
  - Schamanen-Geisterwolf endet bei jeder anderen Fähigkeit.
  - Glutzorn setzt bei jedem Nahkampftreffer in Brand.
  - Spalten gibt es schon ab Stufe 3.
  - Fünf Talente, die nichts taten, wirken jetzt: Blutrausch, Ungezügelte Wut, Arkane Macht, Seuche und Geisterbund.
- **Selbsttest:** Er prüft jetzt, dass jede Fähigkeit wirklich etwas bewirkt. Ergebnis: 89 von 89, dazu 30 von 30 im Gestalten-Test des Druiden.

## Tablet: letzte Absturzmeldung behoben (v9.5.6)
- **Problem:** Auch mit 9.5.5 meldete die Mali-G68 bei anderen Descriptor-Pools noch `VK_ERROR_FRAGMENTED_POOL`. wgpu hielt das für unmöglich und brach ab (`descriptor.rs:208`).
- **Lösung:** Das Spiel bringt jetzt eine minimal geänderte wgpu-hal mit (`third_party/wgpu-hal`). Sie legt in diesem Fall einen neuen Pool an und versucht es erneut, wie es die Vulkan-Spezifikation vorsieht. Nur wenn auch der neue Pool versagt, gibt sie einen Fehler zurück, statt abzustürzen.

## Leeres Bild auf dem Tablet: Ursache gefunden und behoben (v9.5.5)
- **Ursache:** Der Treiber der Mali-G68 (r38p1) meldet beim Anlegen eines Descriptor-Sets für Bevys Textur-Arrays („bindless“) `VK_ERROR_FRAGMENTED_POOL`.
  - wgpu hält das für unmöglich und bricht ab (`wgpu-hal/vulkan/descriptor.rs:208`).
  - Bevy fängt den Abbruch ab, aber der Kamera fehlt dann ihr Zeichenbaustein. Die Welt bleibt leer.
- **Lösung:** Auf Android fragt das Spiel diese Funktionen gar nicht erst an. Bevy nimmt dann den einfachen Weg (eine Textur je Bindung), den jedes Gerät kann. Das Bild bleibt gleich.
- Am Rechner prüft `EMBERWAKE_ANDROID=1` diesen Weg mit. `EMBERWAKE_BINDLESS=1` schaltet die Textur-Arrays auf Android wieder ein.

## Leeres Bild auf dem Tablet: abgefangene Abstürze sichtbar (v9.5.4)
- **Abgefangene Abstürze sichtbar:** Bevy fängt den Absturz eines Systems ab und läuft ohne es weiter. Stürzt so dasjenige ab, das die Bindgruppe der Kamera baut, bleibt das Bild Bild für Bild leer. Solche Abstürze erscheinen jetzt sofort mit Datei, Zeile und Meldung in der roten Box, dazu, welches System übersprungen wird.
- **Diagnose:** Die Zeile „Teile der Bindgruppe“ nennt zusätzlich die Puffer, die Bevy beim Bauen ungeprüft voraussetzt: Cluster-Listen, Cluster-Zähler, Nebel, SSR und Kontaktschatten.
- `EMBERWAKE_TEST_PANIC=1` lässt am Rechner ein Render-System bei jedem Bild abstürzen.

## Leeres Bild auf dem Tablet: Selbstsuche (v9.5.3)
- **Das Spiel sucht die Abhilfe selbst:** Zeichnet die Kamera nichts, probiert es nacheinander drei Schritte. Was hilft, merkt es sich für alle weiteren Starts und meldet es in der roten Box.
  1. Kamera neu starten.
  2. 3D-Bild direkt auf den Bildschirm statt ins Zwischenbild.
  3. Neue Kamera anlegen.
- **Neue Diagnosezeile:** Ob alle Teile vorhanden sind, aus denen Bevy die Bindgruppe baut, und ob sie beim Zeichnen da ist. Die rote Box fasst jetzt 16 statt 6 Zeilen.
- **Am Rechner nachbilden:**
  - `EMBERWAKE_ANDROID=1` nimmt die Android-Pfade (mittlere Qualität, Grafikweg, ohne MSAA, 3D-Bild in 72 % Auflösung ins Zwischenbild).
  - `EMBERWAKE_TEST_BLIND=<Bilder>` lässt die Kamera künstlich erblinden.

## Leeres Bild auf dem Tablet (v9.5.1)
- **Selbsthilfe der Kamera:** Zeichnet die Spielkamera etwa eine Sekunde lang nichts, weil ihr Zeichenbaustein fehlt (nur Himmel und Oberfläche zu sehen, „InvalidViewQuery“), wird sie kurz ab- und wieder eingeschaltet. Bleibt das Bild leer, wird der Grafikweg für den nächsten Start umgestellt, und das Spiel bittet um einen Neustart.
- **Genauere Diagnose in zwei Zeilen:**
  - Welche Bausteine der Kamera fehlen, auch Kantenglättung, Tonwert, Nebel und Ziel.
  - Welche Puffer schon fehlten, als der Baustein gebaut werden sollte.
  - GPU, Treiber, Grafikweg und Grenzwerte.
- Am Rechner lässt sich das mit `EMBERWAKE_TEST_BLIND=<Bilder>` nachstellen.

## Nachgebessert (v9.5)
- **Trollbrücke begehbar:** Man läuft über die Planken von Rand zu Rand. Geländer halten einen auf der Brücke, und aus dem Wasser der Klamm kommt man nicht unter ihr hindurch.
- **Personen, Tiere und Wagen** an Quest-Orten sind Hindernisse, solange sie dort stehen, etwa Erntewagen, Karawanen und Wartende.
- **Kranke und geheilte Dryadenbäume** unterscheiden sich auf Augenhöhe:
  - Krank stehen abgestorbene kleine Bäume ringsum, am Stamm schwelt ein Feuer, und verkohltes Holz liegt am Fuß.
  - Geheilt wachsen grüne Büsche, und ein Ring aus grünem Licht liegt im Gras.
- **Flattergrotte:** Echte Fledermäuse fliegen in Schleifen aus dem Höhlenmund, statt dunkler Blättchen.
- **Wolfsbaue:** Der Hügel ist größer und eine zweite Fackel markiert den Weg.

## Quests, die man sieht – Tore, Fenster, Dungeon-Eingänge (v9.4)
- **Jeder Quest-Ort zeigt, wovon die Quest erzählt**, statt eines immer gleichen goldenen Siegels:
  - Orte, an denen etwas zu tun ist: eine verschleimte Quelle, die nach dem Gegenmittel klar wird; Grenzsteine, deren Rune aufglüht; Kulttrommeln, die zerschlagen daliegen; ein Signalfeuer, das erlischt; Käfige, die offen stehen; Spiegel und Klanggläser, die aufgestellt werden; Dracheneier, die zerbrechen.
  - Bei Lieferaufträgen wartet jemand am Ziel, etwa der verbrannte Späher auf seiner Decke mit seinem Kameraden oder der fiebernde Fährmann.
  - Bei Verteidigungen steht da, was verteidigt wird: Erntewagen, Karawanen, Setzlingsbeete, Vorposten.
  - Erkundungsziele ohne eigenes Wahrzeichen bekommen eines.
  - Ein kleines Funkeln zeigt, wo man etwas tun kann. Ein paar Orte, die der Beschreibung widersprachen (Brunnen auf der Stadtmauer, Bucht ohne Wasser), sind an die passende Stelle gerückt.
- **Stadttore öffnen sich**, wenn man auf sie zugeht, vom Helden weg, und schließen sich hinter ihm wieder.
- **Gesprächsfenster neu:**
  - Antworten als Karten mit Questzeichen und Symbolen.
  - Annehmen und Ablehnen als große Knöpfe.
  - Ziele mit Häkchen, Belohnungen als Karten.
  - Langer Text scrollt.
  - Auf dem Handy ein Schließen-Kreuz.
- **Händlerfenster neu:**
  - Füllt auf dem Handy den Schirm.
  - Zeigt Besitz und Preis in Münzen.
  - Großer Kaufen-Knopf, „5 Stück kaufen“ für Tränke und Essen.
  - Taschenplatz und Plunder-Verkauf am Fuß.
- **Während Gesprächen und Handel** ruhen Zauberknöpfe, Stick, Quest-Liste und Minikarte.
- **Jeder Dungeon-Eingang sieht anders aus:** Höhlenmünder mit Netzen, Knochen, Augen im Dunkel oder Fledermäusen; Grüfte im Nebel; Torhäuser mit Türmen; Lavaschlünde mit Drachenschädel; Tempel, Eis- und Zwergentore. In jeder Öffnung leuchtet ein Gang in der Farbe des Dungeons.

## Jede Stadt hat ihre eigene Gestalt (v9.3)
- **Zehn verschiedene Stadtpläne** statt einer Vorlage – auf der Minikarte, der Weltkarte und aus der Luft gut zu unterscheiden:
  - **Herdmoor** bleibt die ummauerte Kreuzstadt, jetzt mit leicht schiefen Häuserreihen, Gärten und Fahnen an den Toren.
  - **Dornwacht:** Rundlager aus Zelten und Hütten um einen Anger mit Wachturm, runde Palisade.
  - **Glutfeste:** Festung, deren Burg auf einem erhöhten Hof mit Stützmauern und Bastionen steht; davor ein Exerzierplatz.
  - **Reifwacht:** Bergstadt auf drei Terrassen, eine Zickzackstraße führt hinauf zur Kirche.
  - **Sturmhafen:** zur Bucht hin offen, mit Kai, drei Holzstegen, Kisten und Fässern.
  - **Nebelfurt:** Zwei Gassen um einen langen Anger mit Kirche, Gräbern und Teich, ovale Palisade.
  - **Bernsteinwacht:** Straßendorf ohne Mauer, Höfe an einer langen Straße, Kornfelder, Windmühlen.
  - **Drachenhort:** verfallene Hügelburg mit Ringmauer, eingestürzten Türmen, einer Bresche im Wiederaufbau und Hintertor.
  - **Smaragdhain:** drei Lichtungen an einem Pfad im Dschungel, Totempfähle an den Eingängen.
  - **Sandmark:** Marktstadt mit gut 20 Ständen unter Planen und einer Oase mit Bäumen.
- **Stadtbewohner** gehen den kürzesten Weg über die Straßen ihrer Stadt.
- **Tests** prüfen für jede Stadt: Straßen hängen zusammen, jede Landstraße endet an einem Tor, niemand steht im Haus, in einer Mauer oder im Wasser, und keine Stadt wird zu schwer für das Handy.
- **Drehfehler behoben:** Nach einem Nahkampfschlag, der den Gegner tötete, blieb die Blickrichtung des Helden hängen – er lief dann, ohne sich mitzudrehen. Jetzt hält ein Schlag die Richtung nur kurz, beim Laufen gewinnt immer die Laufrichtung.

## Jeder sieht anders aus (v9.2)
- **Helden-Baukasten:** Nach der Wahl des Pfades folgt „Euer Aussehen“: Haut, Haarfarbe, Frisur (Pferdeschwanz, Dutt, zwei Zöpfe, lange Mähne, Irokesenkamm, Haarknoten), Bart, Kleidungsfarbe und Statur – jeweils mit ◀ ▶ (Touch oder Steuerkreuz), „Zufall“ würfelt alles neu. Daneben steht der Held, wie er aussehen wird, und dreht sich langsam.
- **Bestehende Helden** bekommen ein eigenes Aussehen, das fest aus ihrem Namen folgt.
- **Questgeber, Stadtbewohner und Gefährten** haben jetzt jeder ein eigenes Gesicht: Hautton, Haarfarbe und Frisur, Bärte, Kleidungsfarbe und Größe; die Alten sind grau oder weißhaarig.
- **Questgeber nicht mehr im Haus:** Die Stadtplanung lässt die Plätze von Personen und Quest-Orten frei (Bauer Tobin stand in einem Haus); ein Test prüft das für alle Städte.
- **Glutschrein:** Die blasse Fläche am Schrein war die „Glut“ – eine große, grell leuchtende Pyramide in der Luft. Jetzt glüht sie in einer steinernen Schale vor dem Schrein, mit kleiner Flamme. Außerdem blenden Quest-Siegel aus, wenn man sie genau von der Kante sieht.

## Menüs und Weltkarte (v9.1)
- **Neues Spielmenü:** Reiter als Leiste am linken Rand, Titel und Geldbeutel (Gold, Silber, Kupfer als Münzen) oben, ein großer ✕-Knopf zum Schließen. Auf dem Handy wird das ganze Menü etwa 1,35-fach vergrößert dargestellt, auf Tablet und Beamer füllt es den Bildschirm.
- **Listen scrollen** mit dem Finger (wischen) oder folgen dem Cursor des Controllers; jede Seite merkt sich, wie weit sie gescrollt war.
- **Charakter:** Ausrüstung als Symbole mit Seltenheitsrand, daneben der gewählte Gegenstand, die Werte und eine Erfolgs-Karte (Anzahl, Fortschritt, zuletzt errungen, als Nächstes) statt der Wand aus 47 Erfolgen.
- **Weltkarte wie im MMORPG:** füllt die Seite, öffnet auf dem Helden, **zoombar** (LT/RT, Knöpfe + und −, mit zwei Fingern) und **verschiebbar** (Stick, Steuerkreuz, Finger). Zonennamen mit Stufenbereich, Städte immer, Stadtnamen ab mittlerem Zoom, Dungeonnamen, Geisterheiler und entdeckte Orte erst beim Hineinzoomen; Legende ein- und ausblendbar, ◎ springt zurück zum Helden.
- **Quest-Liste auf dem Handy:** sitzt jetzt links neben Menüknopf und Minikarte statt hinter den Zauberknöpfen; ein Tipp auf „Quests N“ klappt sie ein und aus, ein Tipp auf eine Quest verfolgt sie, ein Tipp auf die verfolgte öffnet das Questbuch.
- **Schwebendes Gras behoben:** Gras, Blumen und Schatten lasen die Höhe und Art des Bodens noch nach dem Maß der alten, halb so großen Welt – je weiter von der Mitte, desto falscher. Dadurch hing Gras als dunkler Teppich in der Luft (etwa an der Nordstraße der Aschenöde), wuchs auf Straßen, und die äußeren Länder (Bernsteinsteppe, Dschungel, Drachenkamm) hatten gar keines. Jetzt stimmt es überall; ein Test passt künftig darauf auf.
- **Baumkronen:** die Kamera hält Abstand zu den wirklich gezeichneten Kronen (vorher stand sie, vor allem beritten, mitten in den Blättern eines Herbstbaums, die dann wie eine Decke über dem Land hingen), Laubbäume wachsen nicht mehr über die Straßen, und Blätter direkt vor der Kamera blenden früher aus.
- **Schneller:** das Menü wurde bisher in jedem Bild neu aufgebaut; jetzt nur noch, wenn sich etwas ändert.
- **Helden löschen:** eigener „Löschen“-Knopf an jedem Spielstand und ein Dialog mit zwei großen Knöpfen („Abbrechen“ ist vorgewählt, „Löschen“ rot); mit dem Controller Y zum Öffnen, X oder A auf „Löschen“ zum Bestätigen, B bricht ab.

## Spieletest und Feinschliff (v9)
Drei Testrunden aus sechs Blickwinkeln (Spieleentwickler, Spieler, UX/UI-Experte, Publisher, Quest-Designer, Storytelling-Experte) haben Emberwake 8.0 geprüft; die wichtigsten Befunde sind behoben:
- **Koop zu zweit:** Spieler 2 eröffnet selbst Kämpfe, seine Siege zählen (Erfahrung, Beute, Quests), im Dungeon nimmt sein Gefährte einen Platz der Gruppe ein, seine Leiste zeigt Fähigkeitsnamen, Abklingzeit und Ziel. Ein getrennter Controller hält das Spiel an.
- **Unterbrechen für jede Klasse** (Sturmangriff auch aus der Nähe, Feuerschlag, Schneller Schuss, Erdschock, Mondglut, Knochenspeer; alle 10 s), auch die Schützin unter den Gefährten unterbricht; Bosse schütteln Betäubungen nach einer halben Sekunde ab.
- **Lesbarkeit:** Mindestschriftgrößen auf TV und Handy, dunkle Kontur für Text über der Spielwelt, größere Unterbrechen-Anzeige der Bossleiste, Meldungen unter der Bossleiste.
- **Optik:** die neuen Länder in eigenen Farben (Bernsteingras, Sanddünen, verbrannte Erde, tiefer Dschungel); Magmawurm, Glutwurm und Schlackenkönig aus schwarzem Fels mit pulsierenden Glutadern; Sandwürmer sandfarben und kräftiger; geschnitzte Totems des Schamanen.
- **Geschichte:** „Die verstreuten Funken“ beginnt nach Malvoren, eigenes Ende bei Glutschwinge; keine doppelten Gegner, keine Freunde und Feinde gleichen Namens, Entscheidungen gleich belohnt und mit Folgequests, Vorbedingungen und Überlieferung stimmig, eigene Namen für Talentbäume, Fähigkeiten und Glutpfad-Launen.
- **Kleinigkeiten:** gleichmäßige Erfahrungskurve, auf Stufe 40 werden Erfahrungspunkte zu Glutmarken, der Botenritt startet die Uhr erst beim Aufbruch, Helden löschen nur nach Rückfrage (die Datei bleibt als Sicherung), Version im Spiel aus dem Build.

## Beamer und Koop (v8)
### Auf dem Beamer installieren (XGIMI Elfin Flip Laser mit Google TV)
1. Am Beamer: **Einstellungen → System → Info**, siebenmal auf **„Android TV OS-Build“** tippen (Entwickleroptionen sind dann an).
2. **Einfachster Weg:** im Play Store die App **„Downloader“** (AFTVnews) oder **„Send Files to TV“** installieren, der App unter *Einstellungen → Apps → Sicherheit* „Unbekannte Apps installieren“ erlauben und `Emberwake-TV-8.0.apk` öffnen (aus einem Link, vom Handy gesendet oder vom USB-Stick).
3. **Alternativ per ADB:** Entwickleroptionen → *Drahtloses Debugging* an, dann am Rechner `adb pair <IP:Port>` (Kopplungscode), `adb connect <IP:Port>`, `adb install -r Emberwake-TV-8.0.apk`.
4. Emberwake erscheint in der App-Reihe des Startbildschirms (mit eigenem Banner). Controller per Bluetooth koppeln (*Einstellungen → Fernbedienung & Zubehör*).
5. Im Beamer-Bildmenü den **Spielmodus** einschalten (geringste Verzögerung); die App bittet selbst um minimale Bildnachbearbeitung.
- Die TV-Fassung startet auf der Grafikstufe **Niedrig** mit größerer Schrift (der Chip des Beamers ist deutlich schwächer als der des Tablets). Läuft es flüssig, kann die Stufe im Menü erhöht werden.
- Ist das Modell die ältere *Elfin Flip (2023)* mit XGIMI OS, lassen sich keine fremden Apps installieren. Dann das **Galaxy S24 Ultra per USB-C-zu-HDMI-Kabel** an den Beamer anschließen und die Handy-Fassung mit Controllern spielen – das ist ohnehin die stärkste Variante für den geteilten Bildschirm.

### Zu zweit spielen (geteilter Bildschirm)
- Zweiten Controller koppeln und darauf **Start** drücken: Spieler 2 ist dabei, der Bildschirm teilt sich (links Spieler 1, rechts Spieler 2).
- Spieler 2 steuert einen **Gefährten der Gilde** (Schildwächter Hagen, Heilerin Ilvy, Schütze Fenn, Magierin Liora, Klingenkämpfer Garrek): **linker Stick** laufen, **rechter Stick** Kamera, **X / Y** die großen Angriffe des Gefährten (Spott und Donnerschlag, Wirbel und Hinrichtung, Salve und gezielter Schuss, Flammenkreis, Heilkreis und Schild), **B** Rolle, **RB** nächstes Ziel, **Select** anderer Gefährte, **Start halten** aussteigen. Angriffe und Heilungen im Takt setzt der Gefährte selbst.
- Spieler 1 spielt unverändert; Quests, Beute und Gespräche laufen über Spieler 1. Läuft Spieler 2 zu weit weg, wird er nachgeholt. Die Fernbedienung des Beamers zählt nie als Spieler.
- Im Koop wird jede Bildhälfte etwas gröber berechnet, damit es flüssig bleibt.

## Die größere Welt (v7)
- **Doppelt so große Welt:** vier neue Gebiete jenseits zweier Landengen – im Norden **Bernsteinsteppe (30–33)** und **Drachenkamm (37–40)**, im Süden **Smaragdwildnis (32–35)** und **Glaswüste (34–37)** – mit den Städten Bernsteinwacht, Drachenhort, Smaragdhain und Sandmark. **Stufe 40.**
- **Echte Städte:** Hauptstraße, Querstraße, Marktplatz, Gebäude mit der Tür zur Straße, Stadtmauern mit Toren und Türmen, Palisaden; nichts mehr im Wasser. **Bewohner** gehen ihre Runden und reden, Händler und Questgeber stehen an ihrem Arbeitsplatz.
- **Drei neue Klassen:** **Schamane** (Totems aus Glut, Erde und heilendem Wasser, Kettenblitz, Lava, Feuerelementar), **Druide** (Bär- und Wolfsgestalt, Mondglut, Sternenglut, Heilung, Treants) und **Totenbeschwörer** (Skelette, Knochengolem, Verderbnis, Lebensentzug, Knochenspeer, Seuche). Je 14 Fähigkeiten und 30 Talente.
- **Zwei Dungeons in jedem Gebiet (20 statt 4):** Erdbaue, Grüfte, Lavaschlünde, Tempel, Eishallen, eine Räuberfeste und die Kultfeste des Drachen – je drei Bosse mit Mechaniken (Hieb, Kreise, Lachen, Entladung, Ring, Linie, großer Zauber zum Unterbrechen, Hilferuf, Raserei), Elite-Anführer und ein seltener Meister im Seitenraum. Gilden-Kundschafter an jedem Tor, die **Minikarte zeigt den Grundriss** der Halle.
- **Viel mehr Quests (184 statt 82)** und **neue Questarten**: *Benutzen* (Siegel setzen, Leuchtfeuer entzünden), *Verteidigen* (eine Stellung gegen Wellen halten), *Jagd* auf benannte Gegner, *Botenritt* gegen die Uhr, und **Entscheidungen**, die den anderen Weg verschließen. Nie mehr als zwei Tötungsquests hintereinander. Neue Geschichte „Die verstreuten Funken“ bis Stufe 40.
- **Langsameres Aufsteigen:** etwa anderthalbmal so viel Erfahrung je Stufe; dafür reicht jedes Gebiet mit seinen Quests bis zu seiner Höchststufe.
- **23 neue Gegnerarten** (Raptoren, Goblins, Trolle, Dryaden, Fledermäuse, Glasskorpione, Sandwürmer, Tausendfüßler, Ghule, Drachenbrut …) und **48 neue Bosse**; Magmawurm, Skorpione und Pferd mit neuen, animierten Modellen; viel mehr Waffenformen.
- **Bossleiste** mit Phasenmarken und Anzeige des großen Zaubers; **Treffer-Rückmeldung** (kritische Treffer, Todesstöße, Heilung).
- **Leistung:** Gegnerlager, Städte und Bäume werden nur in der Nähe des Helden geladen – ein Drittel der Objekte von vorher, deutlich weniger Zeichenaufrufe in den Städten.
- Behoben: *Hervorrufung* zog Leben ab; Questgebiete auf Minikarte und Karte; lange Gegenstandsnamen in Dialogen; Fehlermeldung oben auf dem Handy; Reittier-Knopf auf dem Handy.

## Fortschritt, Welt und Quests (v6)
- **Talentbäume:** drei Bäume pro Klasse (Krieger: *Klinge · Raserei · Bollwerk*, Magier: *Feuer · Frost · Arkan*, Waldläufer: *Kimme · Rudel · Wildnis*), je 5 Reihen mit 30 Talenten. Eine Reihe öffnet sich nach 5 Punkten im selben Baum, manche Talente setzen andere voraus, und jeder Baum endet in einer **Meisterfähigkeit** (z. B. *Wundhieb*, *Blutzoll*, *Schildramme*, *Frostfächer*, *Arkane Explosion*, *Durchbohrender Schuss*, *Wilder Zorn*). Ein Punkt pro Stufe ab Stufe 5, frei umverteilbar.
- **Stufe 30** statt 20; alle Zonen neu eingestuft.
- **Die Welt ist anderthalb Kilometer breit**, mit zwei neuen Zonen:
  - **Sturmküste (11–15)** im Westen: Klippen, Buchten, Wrackbucht, Leuchtturm auf den Möwenklippen, Sirenenfelsen, Schmugglerhöhle und der Hafen **Sturmhafen**. Strandkrabben, Schmuggler und Schützen, Seehexen, Ertrunkene, Kapitän Rabenherz (Elite) und die **Mutter der Brandung** (Boss).
  - **Schattenmoor (25–29)** im Osten: dunkle Tümpel, Torf und Nebel, die Versunkene Abtei, der Galgenhügel, der Schattenhain und die Furt **Nebelfurt**. Moorkröten, Moorschlurfer, Irrlichter, Moorghule, Sumpfhexen, die **Sumpfmutter** und **Schattenfürst Vael**.
- **24 neue Quests** in zusammenhängenden Geschichten: Wer löschte das Leuchtfeuer? Die Spur führt über Schmugglerbriefe zu Rabenherz und zur Mutter der Brandung; im Moor zu den Toten der Abtei, dem Hexenzirkel und zu Vael, der den Schleierschlüssel trägt. Die Hauptgeschichte führt nun Wald → Küste → Aschenöde → Frost → Moor → Schleierturm.
- **Questlog nach Zonen** geordnet, mit Zielbeschreibung; **Zonen-Erfolge** („Held der Sturmküste“ usw.) und neue Boss-Erfolge.
- **Bosse mit eigenen Mechaniken:** Kapitän Rabenherz (Breitseite, Pulverfässer, ruft seine Männer), die Mutter der Brandung (Scherenschlag, *Springflut* – sicher nur dicht an ihrem Panzer –, Brut in zwei Wellen), die Sumpfmutter (Würgewurzeln, Erdbeben, Schlickkinder), Schattenfürst Vael (Schattensplitter, Spalt durch den Boden, Leibgarde, Schattennova zum Weglaufen).
- **Handel:** Kaufen, Verkaufen, allen Plunder auf einmal verkaufen und **Rückkauf** der letzten zwölf verkauften Dinge; der Rüstungshändler hat mit jeder Stufe ein neues Sortiment.
- **Ruhigeres Bild beim Laufen:** die Kamera hängt fest am Helden (nur der Abstand wird weich angepasst), und die Spielzeit läuft in gleichmäßigen Schritten (ganze Bildschirm-Intervalle) statt mit den schwankenden Messzeiten.
- **Jede Fähigkeit hat ihr eigenes Bild:** Klingenschwünge bei jedem Hieb, Feuerball mit Flammenkern und Rauch, Frostblitz mit Eiskopf, Pfeile mit Leuchtspur; die Geschosse fliegen in einem sichtbaren Bogen aus der Hand, die Kamera schaut über die Schulter.

### 6.2.2

- Handy: Der Reittier-Knopf (Pfote, unten links neben den Tränken) ist jetzt immer da. Ohne Reittier ist er blass, und ein Tippen sagt, wo es eins gibt (ab Stufe 10 beim Stallmeister in Dornwacht). Mit Reittier leuchtet er, beim Reiten golden. Vorher erschien er nur, wenn man das Reittier schon beim Betreten der Welt hatte.

### 6.2.1

- Kein falscher Grafikfehler mehr beim Start auf dem Handy: Die Kameraprüfung hielt die 2D-Kamera des Startbildschirms für eine kaputte 3D-Kamera, wenn das Laden länger dauerte.
- Kein Absturz mehr durch die Umrisslinien, wenn ein Modell schon an die Grafikkarte übergeben war.

### 6.2 – Dungeons, Gefährten, Handwerk und der Glutpfad
- **Vier große Dungeons als eigene Instanzen** (je 18–21 Räume, 400–460 m lang), jeder mit eigenem Tor in seiner Zone:
  - **Die Salzgrotte** (Sturmküste, Stufe 13–16) – eine Meereshöhle: Wände aus aufgetürmtem Fels, Wasserbecken, Schmugglerlager. Bootsmann Grollo, Perlenhexe Nerissa, Morvath der Ertrunkene König.
  - **Die Glutschmiede** (Aschenöde, 18–21) – eine Zwergenschmiede: gemauerte Hallen, Kanäle aus geschmolzenem Eisen, Feuer. Schmiedemeister Ferrox, Glutwächter Kor, Ignivar der Erste Funke.
  - **Die Eisherzkaverne** (Frostgipfel, 22–25) – eine Eishöhle: blaue Felswände, leuchtende Eiskristalle. Hrimgar der Reiftroll, Seelenweberin Ylva, König Skarn.
  - **Die Schleierfeste** (Schattenmoor, 27–30) – eine Burg: Torhaus, Burghof, Kaserne, Waffenkammer, Rittersaal, Hexenturm, Kerker, Bibliothek, Kapelle, Thronsaal. Moorhexe Grauna, Brak der Ghulschlächter, Schleierfürstin Morwen.
  Normale Gegner, **Elite-Anführer** (heilen ihre Gruppe, schirmen sie ab, treiben sie in Raserei, wirbeln oder explodieren – tötet sie zuerst) und in jedem Dungeon ein **seltener Gegner** in einem Seitenraum (bringt einen Glutkristall). Wer stirbt, steht am Dungeoneingang innen wieder auf.
- **Bosse brauchen Taktik:** jeder hat mehrere Mechaniken – Bodeneffekte zum Ausweichen, Ringe, bei denen man dicht an den Boss muss, Novas zum Weglaufen, Adds, und einen **großen Zauber, der unterbrochen werden muss** (Betäubung; Hagen und Garrek unterbrechen auch, aber nur alle 18–24 s). Dazu Eigenheiten: Kors Glutlinge heilen ihn, wenn sie ihn erreichen; Grauna ist unverwundbar, solange ihre Fluchgeister leben; Brak nimmt einzelne Gruppenmitglieder ins Visier; Morwens Finsternis überlebt man nur in den Glutlichtern. Am Tor zeigt „Taktiken der Bosse“, wie man sie schlägt.
- **Gefährten der Abenteurergilde:** bis zu drei NPCs kommen mit: **Hagen** (Beschützer: spottet, hält die Gegner, Donnerschlag, Schildwall, unterbricht), **Schwester Ilvy** (Heilerin: heilt den am schwersten Verwundeten, Schilde, Kreis-Heilung), **Fenn** (Armbrust: Salven, gezielte Schüsse), **Liora** (Feuermagie: Feuerbälle, Flammenstoß), **Garrek** (Zweihänder: Wirbelwind, Hinrichten, unterbricht). Sie weichen Bodeneffekten aus, stehen nach dem Kampf wieder auf, tragen sichtbare Ausrüstung passend zu Eurer und werden mit jedem gemeinsamen Dungeon stärker (Bund 1–10). Gruppenrahmen links im HUD.
- **Bedrohung (Aggro):** Gegner greifen an, wer am meisten Bedrohung erzeugt – der Beschützer erzeugt mehr und kann spotten, Heilung erzeugt etwas, der Geisterwolf wenig (mit „Alphawolf“ viel).
- **Schwierigkeiten:** Normal; **Heroisch** (ab Stufe 30, alles Stufe 30 und härter, epische Beute); **Glutpfad** Stufe 1, 2, 3 … ohne Ende, gegen die Uhr: in der Zeit geschafft öffnen sich höhere Stufen (+1/+2/+3 je nach Tempo), ab Stufe 2/4/7 kommen täglich wechselnde Launen dazu (Tyrannisch, Verstärkt, Wütend, Berstend, Bebend, Vulkanisch, Verschleiert). Beute bis weit über Gegenstandsstufe 30, legendäre Teile möglich.
- **Glutmarken** für jeden bezwungenen Dungeon (der erste am Tag doppelt): bei der Gilde Ausrüstung aufwerten, +3 Gegenstandsstufen pro Schritt bis Stufe 90.
- **Handwerk:** überall in der Welt Kräuter (Silberblatt, Feuerdorn, Frostlotus), Erzadern (Kupfer, Eisen, Mondsilber) und Stämme (Eiche, Kiefer, Schattenholz) in drei Stufen, je nach Zone – auf der Minikarte als farbige Punkte (grün, orange, braun). Im Menü unter **„Handwerk“** daraus Heil- und Erfrischungstränke, Elixiere (+Schaden / −erlittener Schaden für 20 Minuten), Essen und Ausrüstung für die eigene Klasse herstellen (Waffen, Rüstung, Ringe, Amulette, Talismane; Stufe 11 ungewöhnlich, 21 selten, 31 episch mit Glutkristall aus den Dungeons). Die Fertigkeit Handwerk wächst bis 150 und schaltet bessere Rezepte frei. Einführungsquest „Die Kunst des Handwerks“ bei Heilerin Helga in Herdmoor.
- **17 neue Quests** (die Gildenkette, je drei Boss-Quests pro Dungeon bei den Werbern an den Toren, „Der Glutpfad“, „Meister des Glutpfads“, „Die Kunst des Handwerks“), **16 neue Erfolge**, Dungeon-Tore auf der Weltkarte.
- **Das Glutross ist neu gebaut:** ein richtiges Pferd (gemalter Fellstrich, langer Hals und Kopf, Beine mit Knie und Sprunggelenk), Mähne, Schweif und Fesseln aus lebender Glut, Sattel mit Decke und Steigbügeln, Zaumzeug; es geht im Schritt und galoppiert, der Rücken wiegt sich, der Kopf nickt. Der Held sitzt richtig im Sattel.
- **Fehler behoben:** das Pferd blieb nach Kutschfahrt, Gespräch oder Zauber sichtbar am Helden hängen; die Brücke zum Schleierturm endete 8 m vor dem Ufer (Malvoren war nicht erreichbar) – ein neuer Test prüft jetzt, dass alles über Land mit den Städten verbunden ist; **die Questgebiete auf der Minikarte** liefen der Karte hinterher und waren um ein paar Pixel versetzt (sie gleiten jetzt mit der Karte und sitzen genau).

### 6.1.1
- **Aufstehen nach dem Tod:** nach dem Wiederbeleben steht der Held vom Boden auf (eigene Aufsteh-Animation) und läuft dann normal weiter; wer gleich losläuft, bricht das Aufstehen ab. Vorher blieb die Todesanimation hängen.
- **Ruhigere Welt beim Laufen:** die Spielzeit läuft jetzt in ganzen Bildschirm-Intervallen (bei 60 Hz genau 1/60 s je gezeigtem Bild, zwei Intervalle für ein Bild, das seinen Moment verpasst hat); was gemessen und noch nicht verbraucht ist, wird mitgenommen, sodass die Uhr mit der echten Zeit geht. Das alte Mitteln verteilte ein verpasstes Bild auf die folgenden: die Welt fiel kurz zurück und holte dann auf, ein kleiner Ruck bei jedem verpassten Bild. Auch die Kamera (Drehen mit dem Stick, Nachführen hinter dem Helden) läuft nun mit dieser gleichmäßigen Zeit statt mit den rohen Messwerten.
- **FPS-Anzeige zeigt das Ruckeln:** Optionen → „FPS anzeigen“ zeigt jetzt auch die erkannte Bildwiederholrate, die verpassten Bilder der letzten 10 Sekunden und das längste Bild in ms.

### 6.1
- **Ausrüstung sieht man:** jeder angelegte Gegenstand verändert den Helden, abgeleitet aus seinem Namen. Der Grundtyp gibt die Form (Helm, Visierhelm mit Busch, Spitzhut, Stirnreif, Kapuze; Brustplatte, Kettenhemd mit Wappenrock, Robe mit Kragen, Wams mit Bandelier; Schulterplatten, -polster oder -kappen; Panzerhandschuhe, Armschienen, Stulpen; Beinplatten, Schärpe, Tasche; Plattenstiefel, Lederstiefel, Sandalen; Schwert, Langschwert, Stab, Zauberstab, Armbrust, Repetierarmbrust, Schild, Rundschild, Foliant, Dolch), das Material die Farbe (schattengewirkt violett-schwarz, glutgeboren verkohlt und glühend, sternengeschmiedet nachtblau, moosbedeckt grün, uralt bronzen, erhaben golden …), die Herkunft die Zierfarbe (des Sturms blau, des Tigers orange, der Flamme rot …). Ab Selten leuchten Edelsteine, Rüstung und Umhang werden prächtiger, magische Waffen versprühen ihre Magie (Feuer, Frost, Schatten, Arkan, Licht, Natur). Die gemalten Rüstungsteile hängen an den Knochen und bewegen sich mit.
- **Altgrimms Höhle** liegt wieder an Land (die größere Welt hatte die Küste verschoben); ein Test prüft jetzt, dass alle Lager, Bosse, Sammelplätze, NPCs, Quest-Gebiete und Orte erreichbar sind.

### 6.0.6
- **Absturz- und Hänger-Bericht zu jeder Zeit:** endet das Spiel ohne Fehlermeldung (vom System beendet), steht beim nächsten Start auf dem Titelbildschirm, nach welcher Spielzeit und in welchem Zustand (Welt, Menü, Dialog, Händler). Ein Wächter-Thread merkt, wenn das Spiel länger als 3 Sekunden einfriert, und schreibt das dazu.
- **Weltkarte auf dem Handy** kleiner, damit „Schließen“ nicht unter den Bildschirmrand rutscht.

### 6.0.5
- **Quest-Dialoge passen auf jeden Bildschirm:** Kopf und Fuß (Antworten und Knöpfe) sind immer zu sehen, nur der Text in der Mitte gibt nach. Der Gegenstands-Tooltip erscheint erst bei der Belohnungswahl. Das Fenster ist jetzt deckend. Auf dem Handy rutschten vorher die Knöpfe unter den Bildschirmrand, und man hing im Dialog fest.
- **Kamera-Diagnose:** fehlt einer 3D-Kamera der View-Baustein (alles bleibt leer, „InvalidViewQuery“), nennt die rote Box, was fehlt, dazu GPU, Treiber und Grenzwerte.

### 6.0.3
- **Grafikpfad wählbar** (Optionen → „Grafikpfad“, wirkt nach Neustart): *Kompatibel* (Standard auf Android: Bevy bereitet die Zeichenlisten auf der GPU vor, ohne GPU-Culling und indirektes Zeichnen), *Automatisch* (Bevys eigene Wahl für das Gerät) oder *CPU*. Bevy 0.20 bestimmt den Weg zweimal – beim Aufbau und beim ersten Bild –; die Wahl wird jetzt an beiden Stellen gesetzt (`src/renderpath.rs`), sonst arbeitet der Renderer halb so, halb so und zeichnet nichts (6.0.2 auf dem Tablet). Probierszene: `examples/cpu_path.rs` mit `EMBERWAKE_GPU_PREPROCESS=none|only|culling`.
- **Fehler live auf dem Bildschirm:** jede Fehlermeldung von Bevy, wgpu oder dem Shader-Compiler erscheint sofort oben in einer roten Box (und beim nächsten Start auf dem Titelbildschirm).

### 6.0.1
- Ein Fehler beendet das Spiel nicht mehr sofort: Was die Grafikkarte nicht kann, wird übersprungen, ein fehlgeschlagener Befehl an ein schon entferntes Objekt nur protokolliert.
- **Absturzbericht:** stürzt das Spiel doch ab (oder beendet Android es in der ersten Minute), steht beim nächsten Start auf dem Titelbildschirm, was passiert ist – als Bildschirmfoto zum Weitergeben.

## Zauber (v4)
Jeder Zauber ist aus denselben Bausteinen gemacht wie in Small Magic (MIT v2.2.1):
- **Zauberkreise**, die sich beim Wirken vom Rand nach innen schreiben – vor den Händen, unter den Füßen und dort, wo der Zauber einschlägt; Meteor fällt durch sechs Kreise am Himmel, Flammenstoß durch einen.
- **Flammen, Funken, Rauch, Lichtpunkte, Blätter, Windstreifen, Leuchten und Runen** – tausende auf einmal, in zwei Meshes pro Frame gezeichnet statt als einzelne Objekte.
- **Blitze** (Donnerschlag, Sturm der Wildnis): sie brechen sich ihren Weg aus dem Himmel, schlagen ein, flackern, schlagen nach, kriechen über die Getroffenen und laufen über den Boden aus.
- Feuer versengt das Land, Frost bereift es, große Einschläge schicken einen Ring durchs Gras.

## Gemalte Figuren und Häuser (v5)
- **Tuschelinie** um Helden, NPCs, Gegner und Häuser (die Rückseite der Form etwas größer in dunkler Tinte, auch bei animierten Figuren), wie gezeichnet
- **Fell aus Pinseltupfern** (wie die Baumkronen): Wildschwein, Wolf, Bär, Schaf, Yeti, Spinne, Schlammling; Treant mit gemalter Krone
- **Tiere neu modelliert**: Körper entlang der Wirbelsäule geformt (tiefe Brust, schmale Hüfte), Kopf mit Stirn und Schnauze, sich verjüngende Beine
- **Elementare** aus Magie: der Glutling ist ein Körper aus Flammen um ein Herz, der Eisgeist Nebel und Raureif
- **Gemalte Schattierung** an Figuren (kurze weiche Schattenkante, Farbflecken wie Farbauftrag), kleinere Köpfe, Kleidung in der Farbe des Gegners statt eingefärbter Haut
- **Häuser** als das gemalt, woraus sie sind: Steinmauern in Lagen mit Fugen, Dachziegel in Reihen, Bretter mit Maserung, Putz; warme Terrakotta-Dächer statt Kälteblau

## Flüssigkeit (v4)
- 60 Hz fest auf 90/120-Hz-Bildschirmen (gleichmäßige Bildabstände statt Ruckeln)
- die gemalten Materialien ändern sich nicht mehr jeden Frame (die laufenden Werte liegen in einer kleinen Datentextur) – Bevy muss nicht mehr tausende Bäume und Grasflächen pro Frame neu einordnen
- Autosave schreibt im Hintergrund
- die Zauber-Shader werden beim Laden vorbereitet, nicht beim ersten Zauber

## Inhalte
- **Welt:** zusammenhängende Insel mit **zehn Zonen** – Morgentau-Tal (1–6), Flüsterwald (6–11), Sturmküste (11–15), Aschenöde (15–20), Frostgipfel (20–25), Schattenmoor (25–29), jenseits der Landengen Bernsteinsteppe (30–33), Smaragdwildnis (32–35), Glaswüste (34–37) und Drachenkamm (37–40) – dazu der Spiegelsee mit dem Schleierturm (30) in der Mitte und die Hohle Gruft; zehn Questhubs. **Höchststufe 40.**
- **6 Klassen:** Krieger (Wut), Magier (Mana), Waldläufer (Fokus + Geisterwolf), Schamane, Druide und Totenbeschwörer (Mana) – je rund 14 Fähigkeiten (drei davon aus Talenten) und drei Talentbäume mit zusammen 30 Talenten.
- **186 Quests:** zwei Hauptgeschichten („Die erlöschende Glut“ bis zu Malvoren, „Die verstreuten Funken“ bis zu Glutschwinge), Sammel-, Kill-, Erkundungs-, Benutzen-, Verteidigungs-, Jagd- und Botenquests, Entscheidungen mit Folgen, Belohnungswahl.
- **20 Dungeons:** die vier großen (Salzgrotte, Glutschmiede, Eisherzkaverne, Schleierfeste) und sechzehn Hallen, zwei in jedem Gebiet – je drei Bosse, Elite-Anführer und ein seltener Meister; Heroisch und Glutpfad.
- **134 Gegnertypen**, Elite/Selten/Boss-Ränge, 70 Bosse mit Phasen, Adds und Bodenmarkierungen; 82 NPCs.
- **Beute** in 6 Seltenheiten mit Zufallswerten („… des Bären“), Vergleich im Tooltip, Händler, Tränke, Reittier ab Stufe 10, Kutschen zwischen entdeckten Hubs, Heimstein.
- **Gemalter Look (v3), portiert aus „Small Magic“ v2.2.1 (MIT):** warme Sonne, blaues Himmelslicht und dichte blaue Luft; zehntausende Grashalme und Blumen um die Kamera, die im Wind wogen und sich um Figuren biegen; Baumkronen, Kiefern und Büsche aus Pinseltupfern; gemalte Rinde und Felsen; Wasser mit Ufergischt und Eis; gemalter Wolkenhimmel und ferne Bergketten; gebackene Baum- und Hausschatten. Feuerzauber versengen das Gras, Frostzauber überziehen es mit Raureif, große Explosionen schicken eine Druckwelle hindurch. Gemalter Titelhintergrund, Small-Magic-Zaubermedaillons und Holzrahmen für die Lebensbalken.
- **Zauber im „Small Magic“-Stil:** Runensiegel, additive Partikel, Lichtblitze, Schockwellen, Kamera-Shake, Hit-Stop.
- **Grafikstufen:** *Niedrig* (kein Halmgras, gröbere Kronen), *Mittel* (Standard auf dem Tablet, 3D mit 72 % Auflösung), *Hoch* (dichtes Gras, feine Kronen, Bloom). Änderungen an Gras/Bäumen wirken nach dem Neuladen der Welt.

## Steuerung (Xbox-Controller)
| Eingabe | Aktion |
|---|---|
| Linker Stick / Rechter Stick | Bewegen / Kamera |
| RT · X · Y · B | Fähigkeiten 1–4 |
| LT halten + RT/X/Y/B | Fähigkeiten 5–8 |
| A | Interagieren / Springen |
| LB | Ausweichrolle |
| RB | Ziel wechseln (halten: Ziel löschen) |
| Steuerkreuz ↑ / ↓ | Heiltrank / Erfrischungstrank |
| Steuerkreuz ← / → | Verfolgte Quest wechseln |
| L3 / R3 | Reittier / Kamera zentrieren & Zoom |
| Menü / Ansicht | Spielmenü / Weltkarte |

Desktop-Fallback: WASD, Maus (rechte Taste) für Kamera, 1–8 Fähigkeiten, E/Leertaste, Tab, Shift, C, M, Esc.

## Bauen
```bash
# Desktop (Test)
cargo run --release
# Android (arm64)
rustup target add aarch64-linux-android && cargo install cargo-ndk
cargo ndk -t arm64-v8a -P 31 -o android/app/src/main/jniLibs build --release --lib
cd android && ./gradlew assembleTabletRelease assemblePhoneRelease assembleTvRelease :receiver:assembleRelease
# -> app/build/outputs/apk/<tablet|phone|tv>/release/app-<…>-release.apk und receiver/build/outputs/apk/release/receiver-release.apk
```
versionCode und versionName stehen in `android/gradle.properties`. Sie werden bei jedem Release erhöht. Ein Git-Tag `v*` baut alle vier APKs automatisch per GitHub Actions und hängt sie an das Release.

### Automatische Spieltests
`EMBERWAKE_AUTOTEST=<tour|ui|quest|combat> EMBERWAKE_CLASS=<warrior|mage|ranger> cargo run --features dev` – ein Bot spielt Szenarien und speichert Screenshots (`EMBERWAKE_SHOTS`). Zum Prüfen der Grafikstufen: `EMBERWAKE_QUALITY=<low|medium|high>`, `EMBERWAKE_RENDER_SCALE=0.72` (Tablet-Auflösungsskalierung), `EMBERWAKE_VISTA=ex,ez,lx,lz` (Blick des Titelbildschirms). Handy-Version am Desktop: `EMBERWAKE_PHONE=1 EMBERWAKE_WINDOW=1300x600`, Szenario `touch` tippt und wischt per simulierter Finger. Zauber: Szenario `spells` wirkt jeden Zauber der Klasse und hält ihn in drei Bildern fest (`EMBERWAKE_SPELLS=fireball,meteor` wählt aus), `EMBERWAKE_SLOWMO=0.2` lässt die Zeit langsamer laufen, um Einschläge Bild für Bild zu sehen.

## Architektur (Kurzfassung)
`src/data` (Inhalte: Fähigkeiten, Gegner, Items, Quests, NPCs, Talente, Spawns) · `src/world` (prozedurales Terrain, Vegetation, Orte, Dungeon; `build.rs` baut Welt, Flora und Schatten im Hintergrund, `vista.rs` den Titelblick) · `src/paint` + `assets/shaders/paint/*.wesl` (gemalte Materialien nach Small Magic: Boden, Gras, Blumen, Pinsel-Laub, Rinde/Fels, Wasser, Himmel, Bergketten, Maler-Licht für Modelle) · `src/render_scale.rs` (3D in reduzierter Auflösung auf dem Tablet) · `src/combat` (Schaden, Auren, Projektile, KI, Bosse) · `src/ui` (HUD, Menüs, Dialoge, Titel) · `src/platform/android.rs` (JNI-Brücke für den Controller, da gilrs auf Android nicht unterstützt wird) · `android/` (Gradle/GameActivity).

Design: [`docs/GDD.md`](docs/GDD.md) · Review: [`docs/REVIEW_v1.md`](docs/REVIEW_v1.md) · Credits: [`CREDITS.md`](CREDITS.md)
