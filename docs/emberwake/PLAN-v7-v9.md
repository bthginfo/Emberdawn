# Umsetzungsplan v7 → v8 → v9

Stand: 30.11.2026, ausgehend von 6.2.2. Reihenfolge so gewählt, dass zuerst Fehler verschwinden, dann die Systeme entstehen, auf denen der neue Inhalt aufbaut (Städte, Assets, Klassen), dann der Inhalt selbst (Welt, Dungeons, Quests), zuletzt Feinschliff und Leistung. Jeder Schritt endet mit Tests, Screenshots und einem Commit.

## v7 – „Die größere Welt“

### 0. Fehler zuerst
- [x] Hervorrufung zog Leben statt Mana ab (negative Heilung wurde vom Leben abgezogen).
- [x] Automatischer Zauber-Selbsttest: jede Fähigkeit jeder Klasse einmal wirken, prüfen, dass der Held kein Leben verliert, Mana/Wut/Fokus stimmen, nichts hängen bleibt.
- [x] Questgebiete (Kreise) auf Minimap und Weltkarte: richtige Lage, Größe, Sichtbarkeit.
- [x] Minimap in Dungeons: eigener Grundriss der Instanz statt schwarzer Fläche.
- [x] Dialoge: lange Gegenstandsnamen umbrechen statt abschneiden.
- [ ] Prüftest: kein Gebäude, keine Requisite im Wasser oder am Steilhang.

### 1. Echte Städte und lebende NPCs
Stand: Stadtplaner (`src/world/town_plan.rs`) für alle zehn Städte, jede mit eigenem Grundriss: Herdmoor Kreuzungsstadt mit Mauer, Dornwacht Ringlager um den Anger, Glutfeste Festung mit erhöhtem Burghof und Exerzierplatz, Reifwacht drei Terrassen mit Rampen, Sturmhafen Kai mit Stegen zur Bucht, Nebelfurt Angerdorf mit Kirche, Gräbern und Teich, Bernsteinwacht Straßendorf mit Feldern und Mühlen, Drachenhort halb zerstörte Ringburg mit Burghügel, Smaragdhain Lichtungen im Dschungel, Sandmark Basar mit Oase. Straßen enden an Toren, Bewohner gehen auf den Straßen ihre Runden (`src/townsfolk.rs`), NPCs an ihren Arbeitsplätzen. Offen: Tag-/Nachtablauf.
- Stadtplaner statt Handplatzierung: Hauptstraße und Querstraßen (als gemalte Wege im Gelände), Marktplatz mit Brunnen, Grundstücke entlang der Straßen, Gebäude mit der Tür zur Straße, Stadtmauer mit Tor und Türmen (Hauptstädte), Zäune und Palisaden (Dörfer), Laternen, Marktstände, Kisten, Bänke.
- Jede Stadt bekommt eine Art: Hauptstadt (Mauer), Hafenstadt (Kai nur am Ufer), Grenzposten (Palisade), Moordorf (Stege).
- Prüfung gegen Gelände: Wasser, Hangneigung, Überschneidungen.
- NPCs mit Tagesablauf: Wege zwischen Orten (Markt, Brunnen, Schmiede, Taverne), Arbeitsanimationen, Stadtbewohner ohne Quest, kurze Sprüche beim Vorbeigehen. Questgeber bleiben an ihrem Platz erreichbar.

### 2. Bessere Assets
- Pferd durch ein animiertes Modell ersetzen (CC0, Lizenz geprüft), Reitpose angepasst.
- Monster: Magmawurm, Skorpione und weitere Blob-Gegner durch animierte Modelle ersetzen; mehr Arten (Ziel: mindestens 3 neue Arten je Gebiet).
- Ausrüstung: viel mehr Waffen-, Schild-, Helm- und Rüstungsformen, Farben und Leuchten je Seltenheit.
- Quellen: eigener Game Starter (Asset-Bibliothek, Patch-Katalog), KayKit, Quaternius, Kenney. Nur CC0, CC-BY (mit Nennung), MIT/OFL. Alles in `assets/` mit Nachweis in den Credits.

### 3. Drei neue Klassen
Stand: umgesetzt (`src/combat/classes.rs`, Daten in `abilities.rs`/`talents.rs`): je 11 Grundfähigkeiten + 3 Talentfähigkeiten, 30 Talente, Totems, Knechte, Bär-/Wolfsgestalt, Geisterwolf; Zauber-Selbsttest für alle sechs Klassen grün.
- **Schamane:** Naturelemente und Totems (Feuer-, Erd-, Wasser-, Lufttotem), Blitz und Lava; Talentbäume Elementar, Verstärkung, Wiederherstellung.
- **Druide:** Gestaltwandel (Bär, Raubkatze, Sturmkrähe), Mondfeuer, Heilung über Zeit; Talentbäume Gleichgewicht, Wildheit, Wiederherstellung.
- **Totenbeschwörer:** Knechte aus Gefallenen (Skelette, Knochengolem), Seuche und Lebensentzug; Talentbäume Knochen, Seuche, Blut.
- Je Klasse 11 Grundfähigkeiten plus Talentfähigkeiten, eigene Zaubereffekte, eigene Startausrüstung, Auswahl im Charakterbildschirm.

### 4. Doppelt so große Welt, längere Reise
- Fläche verdoppeln: neue Gebiete um die heutige Insel, Stufenobergrenze 40.
- Je Gebiet zwei Dungeons (Dungeon-Baukasten: Höhle, Burg, Schmiede, Gruft, Tempel; Bosse mit Taktik aus einem Baukasten von Mechaniken).
- Langsameres Aufsteigen: neue Erfahrungskurve, Ziel etwa 2–3 Stunden je Gebiet; dafür je Gebiet deutlich mehr Quests (Ziel ≥ 15) und mehr Gegnerarten.
- Mehr Questarten: Geleitschutz, Verteidigung, Rettung, Botengang mit Zeit, Spurensuche, Gegenstand an etwas benutzen, Rätsel, Entscheidung mit Folgen, Elite-Jagd, Weltereignis, Reitaufträge; nie mehr als zwei Tötungsquests hintereinander.

### 5. Feinschliff und Leistung
- HUD und Menüs: klarere Rahmen, Animationen, Trefferfeedback, Questverfolgung, schönere Minimap.
- Mehr Zaubereffekte (auch für die alten Klassen).
- Leistung: Zeichenaufrufe bündeln, Sichtweiten je Gerät, Schatten, Überzeichnung, Speicher; Messung auf Desktop mit Mali-ähnlichen Grenzen, Ziel 60 Bilder/s auf Tablet und Handy.
- Release v7: Tests, Screenshots aller Neuerungen, beide APKs.

## v8 – Beamer und Koop

- Beamer (XGIMI Elfin Flip): Weg zum Installieren klären (eigenes Android-/Google-TV-Gerät am HDMI oder direkt, je nach Gerät), eigene TV-Variante der APK (Leanback-Start, Banner, kein Touch nötig), 10-Fuß-Oberfläche (große Schrift, sichere Ränder).
- Koop mit geteiltem Bildschirm: zwei Controller, zwei Kameras, eigene Leisten und Menüs je Spieler, gemeinsame Welt und Quests.
- Kompletter Testlauf, Optimierung, Release v8.

## v9 – Spieletest mit Personas

- Gründliche Tests aus sechs Blickwinkeln: Spieleentwickler, UX/UI-Experte, Quest-Designer, Storytelling-Experte, Publisher, Spieler.
- Befunde ordnen, beheben, Release v9.
