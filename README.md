# Emberdawn – Die Aschentiefen

Ein **Offline-Action-RPG im Stil klassischer Hack-and-Slay-Spiele** – feste Schrägsicht von oben, Rudel von Gegnern, Beute, sechs eigene Klassen mit Fertigkeitsbaum, eine große offene Welt und **Dungeons, die bei jedem Betreten neu ausgewürfelt werden**. Gebaut mit **Bevy 0.20 (Rust)** auf der Grundlage von Emberwake.

- **Emberdawn** (Tablet, z. B. Galaxy Tab S9 FE+) mit **Xbox-Controller**, auch **zu zweit im geteilten Bildschirm** – `Emberdawn-Tablet-*.apk`, Paket `com.emberdawn.game`
- **Emberdawn Mobile** (Smartphone, z. B. Galaxy S24 Ultra) mit **Touch** – `Emberdawn-Phone-*.apk`, Paket `com.emberdawn.game.phone`

Beide lassen sich neben Emberwake installieren; Spielstände sind getrennt.

> In Ascharon glimmt die Weltenglut nur noch, und Ihr seid einer der wenigen Glutgeweckten, die sie noch spüren. Unter dem Land haben sich die **Aschentiefen** aufgetan: Gänge und Hallen, die sich bei jedem Abstieg neu ordnen.

## Installation
1. Unter **Releases** die neueste `Emberdawn-Tablet-x.y.z.apk` bzw. `Emberdawn-Phone-x.y.z.apk` herunterladen.
2. „Installation aus unbekannten Quellen“ für Browser/Dateimanager erlauben und das APK öffnen.
3. Tablet: Xbox-Controller per Bluetooth koppeln. Zu zweit: zweiten Controller koppeln und im Titelbildschirm RB (Zwei Spieler) wählen.

Updates lassen sich über ältere Versionen installieren (gleicher Signaturschlüssel).

## Steuerung
**Controller:** linker Stick laufen · R3 Zoomstufe (die Kamera ist fest) · RT/X/Y/B Fähigkeiten (LT halten: zweite Reihe) · LB Ausweichrolle · RB Ziel wechseln · Steuerkreuz ↑/↓ Tränke · A sprechen · über Beute laufen = aufheben · Start Menü · Select Karte.

**Touch:** linke Hälfte ziehen = laufen · zwei Finger = Zoom · Fähigkeiten im Bogen unten rechts · über Beute laufen = aufheben.

## Änderungen

### v6.2.0 – Gameplay: Launen der Tiefe, Glutrausch
- **Launen der Tiefe:** Ab Tiefe 2 hat jede Halle eigene Eigenschaften, bei jedem Besuch neu gewürfelt: in Tiefe 2 eine der milderen (Gepanzert, Todeswut, Funkenflug), in Tiefe 3 dazu eine harte (Erdstöße, Glutboden, Verschleiert), ab Tiefe 4 drei. Beim Betreten sagt ein Banner, welche es sind; sie stehen auch in der Zielliste. Bisher gab es diese Eigenschaften nur auf dem Glutpfad.
- **Glutrausch:** Wer Gegner Schlag auf Schlag besiegt (höchstens 3,5 Sekunden zwischen zwei Siegen), bekommt am Ende der Serie ab fünf Gegnern zusätzliche Erfahrung, je Gegner mehr, bis höchstens 30.

### v6.1.0 – Befunde aus dem Testpanel
- **Splitscreen, Hälfte von Spieler 1:** Banner sind dort kleiner und stehen links neben der Minikarte unter dem Zielrahmen statt darüber; die Fortschrittszeile steht darunter; das Protokoll unten links ist schmaler und endet vor den Knöpfen.
- **Weniger Schilder im Kampf:** Solange der Held kämpft, tragen nur seltene und bessere Funde ein Namensschild; Gold und einfache Funde werden beschriftet, sobald der Kampf vorbei ist. Namensschilder verwundeter einfacher Gegner erscheinen erst ab 14 m statt 30 m.
- **Zielrahmen:** verschwindet 1,5 Sekunden nach dem Tod des Ziels, statt auf „Tot“ stehen zu bleiben.
- **Boss-Rufe:** Derselbe Ruf innerhalb von drei Sekunden steht nur einmal im Protokoll.
- **Dungeon-Ziele:** Sind alle Meister besiegt, steht dort „bezwungen · N Nachzügler“ statt „N Gegner übrig“.
- **Texte:** „Rüstung 12 (1 % weniger Schaden)“ statt „(−1 %)“. Der Hinweis „Die Aschentiefen“ kommt beim ersten Betreten eines Dungeons, nicht mehr auf der Wiese.

### v6.0.0 – Grundüberholung
- **Schneller im Dungeon und draußen:** Figuren außerhalb des Bildes werden nicht mehr animiert (bisher nur ausgeblendet, ihre Knochen wurden weiter berechnet; auch die der ganzen Oberwelt, während man unten war). Im Test-Dungeon bewegen sich noch 10–20 von rund 200 Figuren.
- **Weniger Meldungen im Kampf:** „… ist noch nicht bereit“ und „Kein Gegner/Ziel in Reichweite“ erscheinen nicht mehr als Text, nur noch als leiser Ton.
- **Siegesbild aufgeräumt:** Der letzte Ruf eines Bosses verschwindet, sobald das Banner „… bezwungen“ kommt; Rufe stehen 6 statt 9 Sekunden.
- **Dungeon-Licht:** Die Hallen sind dunkler, der Held trägt einen warmen Lichtschein (im Splitscreen jeder Held seinen eigenen).
- **Zu zweit:** Spieler 2 liest in seiner Hälfte, wenn ein Aschenriss aufbricht, welche Welle läuft und wann er zu ist. Löst Spieler 1 ein Kopfgeld ein, bekommt Spieler 2 dieselben 15 Glutmarken. Im Dungeon bekommt Spieler 2 jetzt genauso viele Glutmarken wie Spieler 1 (mit Tiefe und Tagesbonus), und Beute, die nicht mehr in seine Taschen passt, wird zu Glutmarken zerlegt statt zu verfallen.
- **Testpanel:** Schnitt 5,6 von 10 (`docs/tests/v6.0.md`). Größte offene Punkte: überladene Hälfte von Spieler 1 im Splitscreen, zu viele Schilder im Kampf, wenig Abwechslung in Tiefe 2.

### v5.1.0 – Nachschliff der eigenen Geschichte
- **Eigene Namen für die einfachen Gegner:** 102 Gegner, 81 Elite und 56 Seltene in den Dungeons sowie 17 Jagdziele heißen neu (Gruftbeschwörer → Beinhausbeschwörer, Aschenkultist → Rußzelot, Glutling → Zunderling, Altgrimm → Aschenbrumm …). Gewöhnliche Namen wie Yeti, Wegelagerer oder Sandwurm bleiben.
- **Geschichte gegengelesen:** zehn Quests korrigiert, in denen sich die Länder widersprachen (falscher Bossname im Rauchmoor, Übergang von Akt IV zu V, Zeitangaben zum Himmelsriss, Zählung der Funken).
- **Abspann an der richtigen Stelle:** Das Ende kommt jetzt nach der letzten Quest von Akt V („Ascharon hat wieder einen Morgen“). Die Bildschirme nach dem Rußturm und nach Brandschwinge bleiben als Aktschluss.
- **Glutriss schwerer:** mehr Gegner je Welle, zwei Stufen über dem Helden, ab der zweiten Welle ein Champion, in der letzten zwei. Der Abschluss steht als Banner statt als graue Zeile.
- **Gildengefährten umbenannt:** Drei hießen wie Leute in den Städten; sie heißen jetzt Bertram Eisenwall, Schwester Meret und Runhild Funkenhand.
- **Wortwahl:** überall „Fertigkeit“ statt teils „Fähigkeit“; die Fertigkeit „Glutkrone“ heißt Schlackenkranz, das Set „Sternenleere“ Sternenasche.

### v5.0.0 – Eigene Geschichte
Der Rest aus Emberwake ist umgebaut:
- **Eigene Geschichte:** Die Weltenglut ist vor drei Generationen in die Tiefe gesackt; der Held ist ein Glutgeweckter mit einem Funken im Leib, der Rußkult gräbt nach den Splittern des Urfunkens für den Aschenfürsten (`docs/GESCHICHTE.md`). Alle 289 Quests sind danach neu geschrieben: Titel, Auftragstext, Zusammenfassung, Zwischen- und Abgabetext. Ziele, Orte und Belohnungen sind gleich geblieben.
- **Eigene Namen für alle Dungeons und Bosse:** aus der Mühlengruft wird die Mahlsteingruft, aus den Wolfsbauen die Heulbaue, aus dem Sackmann der Sackschlepper usw. (37 Dungeons, 137 Bosse). „Schleier“ und „Leere“ gibt es nicht mehr: Gegner, Fertigkeiten und Orte heißen nach Ruß, Asche und Tiefe.
- **Namen der Startstadt bereinigt:** Vier Namen aus 3.3 gab es doppelt. Die Älteste heißt jetzt Yrle, der Hauptmann Garrik, die Schmiedin Wilrun, die Wirtin Saskia.
- **Ausprägungen je Fertigkeit eigen:** statt überall „Wucht“ und „Takt“ jetzt nach Art der Fertigkeit: Schaden nach Schule benannt (Weißglut, Tiefer Frost, Wildwuchs, Schwarzer Ruß …), „Zustrom“ (bringt die Hälfte mehr Glut/Fokus), „Rückfluss“ (gibt 35 % der Kosten zurück), „Labsal“ und „Blutzoll“ (heilen beim Einsatz), „Takt“ nur noch bei langen Abklingzeiten.
- **Häuser verdecken den Helden nicht mehr:** Steht ein Haus oder Turm zwischen Kamera und Held, wird es ausgeblendet, statt dass die Kamera auf das Dach fährt.
- **Siegesbild aufgeräumt:** Das Banner zeigt nur noch Zeit, Gegner und Tode; Marken, Kristalle und Bund stehen im Protokoll.

### v4.0.0 – Eigenständig
Zusammen mit 3.1–3.3 das erste Emberdawn, das sich nicht mehr wie Emberwake spielt. Nach dem Testpanel:
- **Glut im Rhythmus:** Normale Hiebe bringen nur noch 3 Glut (vorher 9), erlittene Treffer höchstens 6 (vorher 20). Glut füllt sich durch die Grundfertigkeiten und wird von den Kernfertigkeiten verbraucht, statt in jedem Kampf voll zu stehen. Fokus-Gewinn profitiert jetzt auch von „Fluss“ und ähnlichen Boni.
- **Eigene Namen und Farben:** Klassenfarben neu (Glutrot, Funkengold, Aschgrün, Sturmtürkis, Moosbernstein, Knochenflieder). Fertigkeiten mit zu bekannten Namen heißen jetzt Aschenwehr, Funkenstich, Glutbalsam, Kohlenhaut, Keimglut, Windsog, Himmelsfeuer und Knochenhaken; die Passiven Glutadern und Flammenherz. Neue Beute trägt eigene Beinamen („des Ambosses“, „der Schlacke“, „des Funkenflugs“ …).
- **Hinweise passen zum neuen System:** Der Hinweis auf freie Punkte zeigt auf Fertigkeiten und Leiste. Alte Spielstände bekommen einmal die Meldung, dass ihre Punkte im neuen Baum verteilt wurden. Die Hinweise auf Spezialisierung und Aufstieg sind weg.
- **Beuteschilder** liegen nicht mehr über Lebensbalken, Minikarte, Fertigkeiten und Tränken.
- **Splitscreen:** Meldungen von Spieler 2 stehen unter seinem Rahmen statt darauf.

### v3.3.0 – Eigene Welt, eigener Anfang
- **Die Welt heißt Ascharon:** Alle Länder und Städte haben eigene Namen, etwa Glimmtal, Rußwald, Schlackenöde, Brandküste, Kohlstatt (Startstadt), Rußwacht, Schlackenfeste und Brandhafen. Die Leute der Startstadt heißen anders (Yrle, Hauptmann Garrik, Kolja, Saskia, Wilrun, Torben). Der Gegner heißt Rußkult, sein Herr Aschenfürst.
- **Das Glimmtal sieht anders aus:** Aschgraues, trockenes Gras mit Rostflecken statt sattem Grün, verbrannte kahle Bäume, Herbstlaub statt Blütenbäumen. Die Minikarte zeigt dasselbe.
- **Kampagne in fünf Akten:** I Glimmende Asche (Stufe 1–15), II Die Schlackenlande (15–30), III Funkenflug (30–40), IV Die Splitterlande (40–50), V Zwielicht (50–60). Der Akt steht beim Betreten eines Landes, auf der Karte und im Questbuch.
- **Erster Dungeon in Minuten:** Direkt nach der Meldung bei Hauptmann Garrik schickt er Euch mit „Der erste Abstieg“ in die Mühlengruft. Sie ist jetzt für Stufe 2–4 und wird wie alle Dungeons bei jedem Besuch neu ausgewürfelt.
- **Alte Spielstände:** Entdeckte Orte bleiben unter den neuen Namen entdeckt.

### v3.2.0 – Eigene Klassen, Fertigkeitsbaum
- **Sechs eigene Klassen:** Aschenbrecher, Funkenwirker, Aschenjäger, Sturmrufer, Wildwandler und Knochenbinder, jede mit eigener Beschreibung. Die Wut heißt jetzt „Glut“, das Mana „Essenz“.
- **Fertigkeitsbaum statt Talenten und Spezialisierung:** Je Stufe ein Punkt. Der Baum hat sechs Ränge (Grund ab Stufe 1, Kern 3, Taktik 6, Wehr 10, Mächte 15, Ultimativ 22), je Klasse 17 Fertigkeiten. Jede Fertigkeit lässt sich bis Rang 5 steigern (+12 % Schaden je Rang). Ab Rang 3 wählt Ihr eine von zwei Ausprägungen, etwa „Wucht“ (+30 % Schaden) oder „Takt“ (−30 % Abklingzeit). Dazu sechs passive Fähigkeiten je Klasse, ab Stufe 4.
- **Neuer Kampfrhythmus:** Grundfertigkeiten erzeugen Glut oder Essenz, Kernfertigkeiten verbrauchen sie. Keine Zauberzeit mehr: alles wirkt sofort, die globale Abklingzeit ist kürzer (0,45 s).
- **Neuer Held:** Ihr beginnt mit einer einzigen Grundfertigkeit auf der Leiste und baut Euch die Leiste selbst.
- **Menü:** Reiter „Fertigkeiten“ (A Rang lernen, X/Y Ausprägung, RT alles zurücksetzen) und „Leiste“ (Belegung).
- **Alte Spielstände:** Ein Held aus 3.1 oder früher bekommt seine Punkte einmal im neuen Baum verteilt; zurücksetzen ist jederzeit kostenlos.

### v3.1.0 – Eigener Look, Beute auf dem Boden
- **Beute fällt auf den Boden:** Besiegte Gegner verstreuen Gold und Gegenstände um sich. Über jedem Fund steht sein Name in der Farbe seiner Seltenheit, ab „Selten“ steigt eine Lichtsäule auf. Gold sammelt Ihr im Vorbeilaufen ein, Gegenstände beim Drauftreten. Leichen werden nicht mehr geplündert.
- **Feste Kamera überall:** Auch draußen dreht sich die Kamera nicht mehr. Norden ist immer oben rechts, die Karte liest sich wie die Welt. Die drei Kamera-Optionen sind weg.
- **Eigener Look:** Fenster und Menüs in Aschschwarz mit Kupferrand statt Indigo und Gold; über allen Gebieten liegt eine warme Aschetönung, das Licht ist gedämpfter.
- **Mehr Gegner:** Rudel in der offenen Welt sind um zwei Drittel größer als in Emberwake (vorher ein Drittel).

### v3.0.0 – Fertig zum Spielen
- **Kopfgelder gehen nicht mehr verloren:** Ein erfüllter, noch nicht eingelöster Auftrag bleibt über Nacht offen und lässt sich an der Tafel einlösen („Erfüllt an früheren Tagen“). Der Spieltag wechselt früh am Morgen (4 Uhr Winterzeit, 5 Uhr Sommerzeit), nicht um Mitternacht, damit ein Abend ein Tag bleibt.
- **Belohnung für alle drei sicher:** Fürs letzte Kopfgeld des Tages braucht Ihr zwei freie Taschenplätze, sonst sagt die Gilde Bescheid. Ging sie in 2.0 bei voller Tasche verloren, lässt sie sich jetzt nachholen („Belohnung für alle drei abholen“).
- **Elite-Kopfgeld ehrlich:** Es zählen nur Elite-Gegner, die Ihr wirklich besiegt; Diener, die mit ihrem Meister verschwinden, nicht.
- **Aschenriss statt Glutriss draußen:** Das Weltereignis heißt jetzt „Aschenriss“, damit es nicht mit dem Glutriss in die Tiefe verwechselt wird. Er ist fordernder: Gegner eine Stufe über Euch, mehr je Welle, der Champion der letzten Welle zäher.
- **Gildenamboss:** Zerlegen, Verhülltes kaufen und Neuschmieden in der Gilde heißen „Gildenamboss“, nicht mehr wie der Dungeon „Glutschmiede“.
- **Runen spürbar:** Das Zauberbuch zeigt den Schaden mit Rune sofort, auch bei offenem Menü. Springt die Echorune an, leuchtet ein Ring um den Helden und ein heller Ton erklingt.
- **Begleiter reden passend:** Beim ersten Abstieg andere Worte als in der Tiefe, nach einem Sieg mit Gefallenen andere als nach einem sauberen.
- **Weniger Text auf einmal:** Die Einführung „Die Aschentiefen“ kommt erst, wenn die Begrüßung weg ist. Kommen in einem Augenblick viele Meldungen, erscheinen nur die neuesten.
- **Splitscreen:** Der KI-gesteuerte zweite Held zeigt keine roten Fehlermeldungen mehr („Nicht während der Bewegung“); bei einem echten zweiten Spieler gibt es zur Meldung einen Fehlerton.
- **Behoben:** Gerufene Diener eines Bosses, der den Kampf abbricht, und übrig gebliebene Riss-Gegner verschwinden nicht mehr hart (Warnungen im Protokoll); sie fallen regulär und lassen keine Beute fallen.
- **Behoben – Dungeon ohne Weg zum letzten Boss:** Selten lag die letzte Halle abgeschnitten hinter der Wand, wenn eine Halle davor ganz am Rand lag; ebenso stand ein Boss im Fels, wenn sein Seitenraum nicht auf die Karte passte. Beides ist behoben und mit 4000 ausgewürfelten Grundrissen je Dungeon geprüft.
- **Splitscreen ohne zweiten Controller:** Der KI-geführte zweite Held bleibt in Dungeons nicht mehr an Wänden hängen; liegt er ein paar Sekunden weit zurück, kommt er an die Seite von Spieler 1.
- **Tiefe 2 machbarer:** Gegner in Tiefe 2 auf Eurer Stufe (eine mehr erst ab Tiefe 3), je Tiefe +8 % statt +10 % Schaden. Tiefe 2 war auf Normal wie auf Hart eine Wand.
- **Aschenriss bei voller Tasche:** Der Fund wird gleich am Amboss zerlegt, Ihr bekommt die Glutmarken (statt leer auszugehen). Die Hälften eines geteilten Schleims gehören zum Riss: Er schließt erst, wenn auch sie fallen.
- **Behoben:** Schleime, die mit ihrem Meister verschwinden, teilen sich nicht mehr in herrenlose Klumpen.
- **Hinweis „Kein zweiter Controller“** verschwindet nach 20 Sekunden aus der Hälfte von Spieler 2.
- **Behoben:** Warnungen beim Verlassen eines Dungeons, der noch nicht geräumt war (die Halle wird jetzt am Ende des Bildes abgebaut, Befehle an verschwundene Figuren bleiben folgenlos).
- Test-Bot: neues Szenario `leave` (verlässt einen Dungeon mitten im Kampf und betritt ihn neu).
- Test-Bot: neues Szenario `coopcrawl` (zwei Helden im Dungeon, Spieler 2 von der KI gesteuert, mit Urteil und Abstand/Halle des Partners).

### v2.0.0 – Runen, Risse und Kopfgelder
- **Runen auf Fertigkeiten (ab Stufe 8):** Im Zauberbuch legt X eine Rune auf die gewählte Fertigkeit mit Abklingzeit: **Glutrune** (+40 % Schaden, 15 % längere Abklingzeit), **Sturmrune** (ab Stufe 14: 30 % kürzere Abklingzeit, 15 % weniger Schaden), **Echorune** (ab Stufe 20: 18 % Chance, dass die Fertigkeit sofort wieder bereit ist). Alle drei sind über die Zeit gleich stark, sie fühlen sich nur anders an.
- **Glutrisse in der offenen Welt:** Etwa alle vier Minuten draußen (nicht in Städten) bricht in der Nähe ein Glutriss auf, auch als orangener Punkt auf der Minikarte. Wer hineintritt, ruft drei Wellen der Tiere der Gegend, in der letzten mit einem Champion. Geschlossen bringt er Gold, 5 Glutmarken, Erfahrung und ein seltenes oder episches Teil. Unbeachtet erlischt er nach zwei Minuten.
- **Kopfgelder des Tages in der Gilde:** Drei Aufträge, jeden Tag neue (einen bestimmten Dungeon bezwingen, eine Tiefe räumen, Elite-Gegner besiegen). Jeder bringt 15 Glutmarken und ein seltenes Teil, alle drei zusammen ein verhülltes episches oder legendäres.
- **Tiefer lohnt sich:** Jede Tiefe unter der ersten gibt 50 % mehr Glutmarken. Auf „Hart“ schlagen die Gegner etwas weniger zu (×1,5 statt ×1,6), Tiefe 2 war eine Wand.
- **Glutschmiede:** Epische und legendäre Teile werden vor dem Zerlegen noch einmal nachgefragt. Benannte Boss- und Questteile behalten beim Neuschmieden ihren Namen.
- **Glutkräfte:** Alte legendäre Teile bekommen beim Laden eine Kraft. Zornquell und Kugelsammler geben Mana und Fokus anteilig (spürbar auch für Zauberer). Funkenschlag zündet höchstens alle 0,4 Sekunden, und Funken bekommen den Elitejäger-Bonus nicht doppelt.
- **Aufgeräumtes Siegesbild:** Mit dem letzten Boss verschwinden seine gerufenen Diener und die Champion-Zeichen am Boden.
- **Weniger Text auf einmal:** Meldungen stapeln sich höchstens drei bis vier hoch; die älteste weicht zuerst, nichts läuft mehr über Leisten und Karte.
- **Die Begleiterin spricht:** Beim Abstieg, wenn Ihr in Not seid und nach dem Sieg sagt der Begleiter ein paar Worte, jeder auf seine Art.
- **Zahlen auf Deutsch:** Kritische Treffer, Tempo, Abklingzeiten und Schaden pro Sekunde mit Komma („5,8 %“).
- **Behoben:** Warnungen beim Verlassen eines Dungeons nach dem Sieg (Diener des Bosses fallen jetzt regulär, statt einfach zu verschwinden).
- Test-Bot: neue Szenarien `rift` (schließt einen Glutriss, mit Urteil) und `runes` (Runen und Kopfgeld-Tafel im Bild).

### v1.5.0 – Glut und Schmiede
- **Glutkräfte:** Jedes legendäre Teil trägt eine von acht Kräften, die das Spiel verändern: Funkenschlag (kritische Treffer bersten in Glut), Seelenzehrer (Leben pro Kill), Zornquell (Wut/Mana/Fokus pro Kill), Glutpanzer (weniger Schaden bei wenig Leben), Kettenfunke (Treffer springen als Blitz über), Elitejäger (+30 % gegen Elite und Bosse, kühlere Fertigkeiten bei deren Tod), Aschenwanderer (+15 % Lauftempo), Kugelsammler (rote Kugeln heilen doppelt und geben Wut/Mana/Fokus). Die Kraft steht orange im Tooltip.
- **Glutschmiede in der Gilde:** Ausrüstung zerlegen (zu Glutmarken, mit einem Druck alles Graue, Weiße und Blaue samt Plunder), verhüllte Teile kaufen (30 Glutmarken, immer selten oder besser, eins von zehn legendär) und ein angelegtes Teil neu schmieden (alle Werte neu, Seltenheit und Stufe bleiben).
- **Volle Taschen:** Grauer und weißer Fund wird gleich zu Gold; für ein besseres Teil macht das schlichteste in den Taschen Platz.
- **Tiefen:** Bosse ab Tiefe 2 bringen eine Champion-Kraft mit (Glut, Frost oder Schändung). Die Zielliste zeigt die Zeit und wie viele Gegner noch übrig sind.
- **Dungeon-Look:** Wasserbecken sind rund, kleiner und tiefblau statt einer hellen türkisen Fläche.
- **Tod im Dungeon:** Der Todesbildschirm sagt jetzt richtig, dass Ihr am Eingang der Tiefe wieder aufsteht (nicht am Friedhof).
- **Beute:** Seltene Funde leuchten mit einer goldenen Lichtsäule statt einer weißen.
- **Leistung:** Solange alle Helden unten sind, schläft die offene Welt ganz (Land, Städte, Wasser werden nicht mehr geprüft und vorbereitet).
- **Hart und Qual gefährlicher statt nur länger:** Gegner haben weniger Leben (×1,35 statt ×1,5), schlagen aber deutlich härter (×1,6 statt ×1,25).
- **Fertigkeiten bleiben in der Ecke:** Kommt eine fünfte Fertigkeit dazu, erscheint ihr Kreuz links neben den Tränken, das erste bleibt unten rechts.
- Test-Bot: räumt jetzt auch Tiefe 2 ganz, besteht nur, wenn beide Ebenen geräumt sind, meldet das niedrigste Leben des Helden und steht nach einem Tod wieder auf.
- Behoben: Warnungen „Entity despawned“ beim Betreten und Verlassen eines Dungeons.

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
