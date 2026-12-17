# Fallen

- **Desktop-Lauf im Container** braucht `libxkbcommon-x11-0`, `xvfb` und `BEVY_ASSET_ROOT=<repo>` (sonst sucht Bevy `assets/` neben der Binärdatei). Grafik über lavapipe: `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`.
- **Rust-Version:** Abhängigkeiten (wgsl-types) verlangen ein aktuelles stable (`rustup update stable`).
- **Dungeon-Kollision:** Möbel-Kollider eines Dungeons liegen im globalen `Colliders`. Weil Layouts jetzt wechseln, räumt `come_and_go` vor jedem Bau den Bereich des Dungeons ab (`Colliders::clear_box`). Sonst stünden unsichtbare Hindernisse vom letzten Besuch im Raum.
