# Status

- **Version:** 1.0.0 (versionCode 4), Zweig `main`.
- **Spielbar:** ganze Welt und Kampagne aus Emberwake; Schrägsicht-Kamera; Dungeons bei jedem Besuch neu; Beute mit Zufallswerten; Gesundheitskugeln; Champion-Rudel; Glutriss in tiefere Ebenen (ab Tiefe 2 auf Heldenstufe, Gegner „der Tiefe“); ein Begleiter; Schwierigkeitsgrade Hart und Qual I–IV; Wegpunkt-Reise über die Karte; Truhe beim Wirt (70 Plätze); Laufzusammenfassung beim Abschluss; Splitscreen mit aufgeräumtem HUD für beide.
- **Tests:** `cargo test --lib` (76 grün, u. a. `rerolled_halls_hold_together`); Bot `crawl` gibt jetzt ein Urteil aus (`AUTOTEST verdict: PASS/FAIL`: Halle geräumt, Tiefe 2 erreicht, kein Stillstand, keine einzige Fehlermeldung); Bot `coop2` prüft den Splitscreen (Laufen, Zauber, Treffer, Erfahrung, Beute, Menüs, Ausweichen des zweiten Spielers).
- **Profil (0.3 → 1.0):** Chrome-Trace eines ganzen Dungeons. Die Simulation selbst ist klein (Animation ~7 ms, Transforms ~2 ms, alles andere < 1 ms); fast die ganze Bildzeit im Container ist der Software-Renderer (Lavapipe). Auf dem Tablet zählt daher die GPU: Zahl der Meshes und transparente Flächen.
- **APKs:** Tags lassen sich aus der Cloud-Sitzung nicht pushen; der Workflow wird per `workflow_dispatch` auf `main` gestartet, die APKs liegen dann als Artefakt `Emberdawn-apks` am Lauf. Releases mit Tag legt der Nutzer an (oder erlaubt das Anlegen).
- **Offen (1.5):** legendäre Kräfte (`data/powers.rs` liegt bereit, noch nicht eingebunden), Zerlegen/Verzaubern, Glücksspiel, endlose Tiefen mit Zeit; Boss-Pool je Dungeon; Dungeon-Geometrie zusammenführen (Draw Calls).
- **Bekannt:** Im Bot-Test `coop2` wählt RB des zweiten Spielers manchmal einen anderen Gegner als die Zielpuppe (draußen stehen Wildschweine daneben) – kein Spielfehler, aber der Test meldet FAIL.
- **Nur auf dem Gerät prüfbar:** Bildrate mit den größeren Rudeln, Lesbarkeit der Schrägsicht auf dem Handy, Splitscreen mit zwei Xbox-Controllern.
