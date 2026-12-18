# Status

- **Version:** 0.2.0 (versionCode 2), Zweig `main`.
- **Spielbar:** ganze Welt und Kampagne aus Emberwake; Schrägsicht-Kamera; Dungeons bei jedem Besuch neu; Beute mit Zufallswerten; Gesundheitskugeln; Champion-Rudel; Glutriss in tiefere Ebenen; ein Begleiter.
- **Tests:** `cargo test --lib` (76 grün, u. a. `rerolled_halls_hold_together`); Bot `crawl` räumt die Wolfsbaue allein (Krieger Stufe 6, 0 Tode), steigt in Tiefe 2 und prüft einen zweiten Besuch mit neuem Grundriss.
- **APKs:** Tags lassen sich aus der Cloud-Sitzung nicht pushen; der Workflow wird per `workflow_dispatch` auf `main` gestartet, die APKs liegen dann als Artefakt `Emberdawn-apks` am Lauf. Releases mit Tag legt der Nutzer an (oder erlaubt das Anlegen).
- **Offen (0.3):** Leistung im Dungeon (≈1300 Bauteil-Modelle, 20k Unterknoten, 11k Knochen; Animation schlafender Gegner pausieren, Bauteile zusammenfassen), Splitscreen im Bot prüfen, Wegpunkte, eigene Optik der Aschentiefen, HUD-Leisten verschlanken.
- **Nur auf dem Gerät prüfbar:** Bildrate mit den größeren Rudeln, Lesbarkeit der Schrägsicht auf dem Handy, Splitscreen mit zwei Xbox-Controllern.
