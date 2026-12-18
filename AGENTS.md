# Emberdawn: Übergabe für KI-Agenten

Immer lesen: diese Datei und `docs/STATUS.md`. Vor jedem Vorschlag: `docs/ENTSCHEIDUNGEN.md`. Den Rest nur, wenn die Arbeit ihn berührt (Index unten).

## Was das Spiel ist

Emberdawn ist ein Offline-Action-RPG im Stil klassischer Hack-and-Slay-Spiele: feste Schrägsicht von oben, viele Gegner in Rudeln, Beute mit Zufallswerten, Fertigkeiten und Talente, eine große offene Welt und **prozedurale Dungeons, die bei jedem Besuch neu ausgewürfelt werden**. Es baut direkt auf Emberwake auf (Bevy 0.20, Rust; Welt, Zauber, Städte, Koop; seit 3.3 heißt die Welt Ascharon, seit 3.2 eigene Klassen und Fertigkeitsbaum), übernommen aus `bthginfo/emberwake-rpg` (Stand 10.2.3). Ausführlich: `docs/GDD.md`.

- **Geräte:** Android-Tablet (Galaxy Tab S9 FE+) mit Xbox-Controller, auch **zu zweit im geteilten Bildschirm** mit zwei Controllern; Android-Handy (Galaxy S24 Ultra) mit Touch. Desktop zum Testen.
- **Vertrieb:** privat als APK aus den GitHub-Releases (`Emberdawn-Tablet-*.apk`, `Emberdawn-Phone-*.apk`), Pakete `com.emberdawn.game` und `com.emberdawn.game.phone`.
- **Kein Nachbau:** Genre und Mechaniken klassischer ARPGs ja, aber keine Namen, Figuren, Orte, Grafik oder Musik eines bestimmten Spiels. Alles Inhaltliche ist eigene Erfindung.

## Für wen du arbeitest

- Der Nutzer designt und spielt und liest den Code nicht. Antwort zuerst, kurz, auf Deutsch. Sag, was sich **im Spiel** geändert hat.
- Zeigen statt behaupten: Bilder aus dem Bot für Sichtbares, Tests und Zahlen für den Rest. In jedem Bericht: welche Tests liefen, was herauskam, was nur auf dem Gerät prüfbar ist.
- Eigene Ideen kommen in `docs/IDEEN.md`, nicht ungefragt ins Spiel.

## Harte Regeln

- Jede Änderung am Spiel: Version in `Cargo.toml` und `android/gradle.properties` (versionName, versionCode +1), Changelog in `README.md`, Commit. Dateien einzeln stagen.
- Releases: Tag `v<version>` auf `main` pushen; `.github/workflows/android.yml` baut beide APKs und hängt sie ans Release.
- Signaturschlüssel `android/emberdawn-release.jks` nie ersetzen, sonst lassen sich Updates nicht mehr drüber installieren.
- Aller Zufall im Spielablauf über `util::Rng` mit Seed. Dungeon-Layouts: `data::dungeons::raise_seeded`, neuer Seed je Besuch (`dungeon::enter`).
- Spielstände: `save.rs`, `SAVE_VERSION`; alte Stände müssen weiter laden.
- Einen Test nie ändern, nur damit er besteht.

## Bauen und testen

- `cargo test --lib` (u. a. `rerolled_halls_hold_together`: 34 Dungeons × 40 Seeds zusammenhängend und begehbar).
- Bot: `EMBERDAWN_AUTOTEST=<szenario>` mit `EMBERDAWN_SHOTS=<ordner>`, im Container unter `xvfb-run` (Fenster 960x600, `EMBERDAWN_WINDOW=960x600`) mit `VK_ICD_FILENAMES=/opt/lavapipe/lvp_icd.json` (sonst `/usr/share/vulkan/icd.d/lvp_icd.json`), `MESA_SHADER_CACHE_DIR=<ordner>`, `BEVY_ASSET_ROOT=<repo>`, `EMBERDAWN_QUALITY=low`, `EMBERDAWN_RENDER_SCALE=0.6`; `EMBERDAWN_PERF=1` schreibt Bildzeiten ins Log. Ein Durchlauf `crawl` dauert im Container 10–15 min. Profiling: `cargo build --features profile` (Chrome-Trace). Szenario `crawl` spielt einen Dungeon ohne Hilfe durch (Wegfindung, Tränke) und schreibt `AUTOTEST crawl:` ins Log. Handy am Rechner: `EMBERDAWN_PHONE=1`, Android-Wege: `EMBERDAWN_ANDROID=1`.
- APKs nur über den Workflow (Tag oder `workflow_dispatch`). Aus Cloud-Sitzungen lassen sich keine Tags pushen: dort `gh api -X POST repos/bthginfo/emberdawn/actions/workflows/android.yml/dispatches -f ref=main` starten; die APKs liegen dann als Artefakt am Lauf.

## Aufbau des Codes

Wie Emberwake: ein Plugin pro Bereich, Inhalte als Daten in `src/data/`. Kamera: `player.rs` (`rig_camera`, `ISO_PITCH`, `ISO_YAW`). Dungeons: `data/dungeons.rs` (Pläne, Generator), `dungeon.rs` (Bau, Lauf, Beute). Beute: `loot.rs`, `data/items.rs`. Koop: `partner/` (zwei Helden, geteilter Bildschirm), `coop.rs`.

## Index

| Datei | Wann lesen |
| --- | --- |
| `docs/STATUS.md` | immer; mit jedem Commit aktualisieren |
| `docs/ENTSCHEIDUNGEN.md` | vor jedem Vorschlag |
| `docs/FALLEN.md` | bei Arbeit im betroffenen Bereich |
| `docs/GDD.md` | Spielentwurf und Fahrplan der Versionen |
| `docs/tests/` | Berichte der Testrunden (Bot und Testpersonen) je Version |
| `docs/AUSPROBIEREN.md` | was der Nutzer je Version auf dem Gerät prüfen sollte |
| `docs/emberwake/` | Erbe aus Emberwake (alter GDD, Beamer-Stream) |
