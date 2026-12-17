# Beamer (XGIMI Elfin Flip Laser) und Koop mit geteiltem Bildschirm

Recherche vom 30.11.2026 (Quellen in Klammern).

## Gerät
- Die **Elfin Flip Laser (2026)** läuft mit **Google TV / Android TV 14 (API 34)**, MediaTek MT9660, 2 GB RAM, 64 GB, ein HDMI-Eingang, USB 2.0, Bluetooth 5.1, 20 ms Eingabeverzögerung im Spielmodus ohne Trapezkorrektur (us.xgimi.com/pages/elfin-flip-laser, androidauthority.com, smartworld.it).
- Die ältere **Elfin Flip (2023, LED)** hat XGIMI OS ohne Installation fremder APKs. Welches Modell es ist, steht unter Einstellungen → System → Info.
- Grafikchip nicht veröffentlicht; vergleichbare MediaTek-TV-Chips haben eine Mali-G52 MC1, also deutlich schwächer als der Tablet-Chip (Mali-G68 MP5). Bevy braucht auf Android **Vulkan** (`adb shell pm list features | grep vulkan`).

## Installation auf dem Beamer
1. Einstellungen → System → Info → 7× auf „Android TV OS-Build“ tippen (Entwickleroptionen).
2. Drahtloses Debugging an, `adb pair`, `adb connect`, `adb install -r Emberwake-TV.apk`.
3. Alternativ „Send Files to TV“ oder die App „Downloader“ mit Erlaubnis für unbekannte Quellen.

## Alternativen
1. **Galaxy S24 Ultra per USB-C-zu-HDMI-Kabel** (DeX/HDMI offiziell unterstützt, Adreno 750, mehrfach stärker): beste Wahl für geteilten Bildschirm; beide Controller am Handy koppeln.
2. Galaxy Tab S9 FE+ hat keinen Bildausgang über USB-C.
3. TV-Sticks helfen nicht: Google TV Streamer etwa gleich schwach; Fire TV Stick 4K Max und Nvidia Shield haben API 30 (unsere APK braucht 31).
4. Drahtloses Spiegeln: zu viel Verzögerung.

## TV-Variante der APK
- `LEANBACK_LAUNCHER` im Intent-Filter, `android:banner` (320×180), `uses-feature android.software.leanback required=false`, `preferMinimalPostProcessing=true`.
- 10-Fuß-Oberfläche: Ränder 5 % (48 dp seitlich, 27 dp oben/unten), Schrift ≥ 26 px bei 1080p, alles mit D-Pad bedienbar, Zurück führt schrittweise zurück, Pause und Hinweis bei getrenntem Controller.

## Controller unter Android
- gilrs hat kein Android-Backend; unsere Java-Brücke (`MainActivity.dispatchKey/GenericMotionEvent` → `src/platform/android.rs`) unterscheidet Controller schon nach `deviceId`.
- Für Koop: `Controls` je Spieler statt zusammengeführt; Fernbedienung (SOURCE_DPAD) nicht als Spieler zählen („A drücken zum Beitreten“); Vibration je Gerät; `getControllerNumber()` für stabile Spieler 1/2.

## Geteilter Bildschirm in Bevy 0.20
- Muster aus `examples/3d/split_screen.rs`: eine `Camera3d` je Spieler mit eigenem `Viewport` (bei Größenänderung neu), eine UI-Wurzel je Spieler über `UiTargetCamera`.
- Kosten: Culling, Zeichenaufrufe, Bloom und Schattenkaskaden je Ansicht doppelt; Pixelkosten ähnlich.
- Fallstricke: viele `.single()`-Abfragen auf Spieler/Kamera (rund 99 Stellen), nur ein `SpatialListener` (Mitte zwischen den Spielern), SMAA/TAA auf Nebenansichten fehlerhaft, `UiScale` global, keine Menünavigation für mehrere Spieler.
- Schnell halten: Render-Skalierung ≈ 0,5 im Koop, engere Sichtweiten und Nebel, kein Bloom, 30 Bilder/s, eine gemeinsame Kamera solange beide nah beieinander sind, Teilung erst bei Abstand.
