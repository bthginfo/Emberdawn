# Status

- **Version:** 0.3.0 (versionCode 3), Zweig `main`.
- **Spielbar:** ganze Welt und Kampagne aus Emberwake; Schrägsicht-Kamera; Dungeons bei jedem Besuch neu; Beute mit Zufallswerten; Gesundheitskugeln; Champion-Rudel; Glutriss in tiefere Ebenen; ein Begleiter; Schwierigkeitsgrade Hart und Qual I–IV; Wegpunkt-Reise über die Karte; Glut in den Hallen.
- **Tests:** `cargo test --lib` (76 grün, u. a. `rerolled_halls_hold_together`); Bot `crawl` räumt die Wolfsbaue allein (Krieger Stufe 6, 0 Tode), steigt in Tiefe 2 und prüft einen zweiten Besuch mit neuem Grundriss.
- **APKs:** Tags lassen sich aus der Cloud-Sitzung nicht pushen; der Workflow wird per `workflow_dispatch` auf `main` gestartet, die APKs liegen dann als Artefakt `Emberdawn-apks` am Lauf. Releases mit Tag legt der Nutzer an (oder erlaubt das Anlegen).
- **Offen (1.0):** Leistung im Dungeon messen (Profiling-Build `--features profile`), Splitscreen-Bot `coop2` mit Schrägsicht, Truhe, HUD-Kugeln, Story-Einstieg, Befunde aus docs/tests/v0.2.md.
- **Nur auf dem Gerät prüfbar:** Bildrate mit den größeren Rudeln, Lesbarkeit der Schrägsicht auf dem Handy, Splitscreen mit zwei Xbox-Controllern.
