# Vom Tablet auf den Beamer streamen

Das Tablet rechnet das Spiel wie gewohnt, und die Controller bleiben mit dem Tablet gekoppelt. Der Beamer zeigt nur
Bild und Ton an. Dafür läuft dort die kleine App **Emberwake Beamer** (`com.emberwake.beamer`, etwa 90 KB, ohne
Spielcode). Das Spiel zu zweit (v9.8) läuft genauso: Das geteilte Bild des Tablets erscheint auf dem Beamer.

Seit 9.8.1 ist der Stream fest in der normalen Tablet-App eingebaut. Eine eigene Stream-Fassung gibt es nicht mehr.

## Einrichten (einmal)
1. **Beamer:** `Emberwake-Beamer-<Version>.apk` installieren, genauso wie die TV-Fassung (README, Abschnitt v8), zum
   Beispiel mit der App „Downloader“. Die TV-Fassung darf daneben installiert bleiben.
2. **Tablet:** `Emberwake-Tablet-<Version>.apk` über die bisherige Tablet-App installieren. Die Spielstände bleiben
   erhalten.
3. Tablet und Beamer ins **gleiche WLAN** bringen, am besten 5 GHz. Ein Gäste-WLAN geht meist nicht, weil es die
   Geräte voneinander trennt.
4. Am Beamer im Bildmenü den **Spielmodus** einschalten.
5. Beide Xbox-Controller mit dem **Tablet** koppeln, nicht mit dem Beamer.

## Spielen
1. Emberwake auf dem **Tablet** öffnen.
2. Am Beamer **Emberwake Beamer** starten. Die App findet das Tablet von selbst.
3. Auf dem Tablet beim ersten Mal **„Mikrofon“ erlauben**. Android nimmt damit nur den Ton des Spiels auf, nicht das
   Mikrofon. Ohne die Erlaubnis kommt nur das Bild an.
4. Auf dem Tablet **„Jetzt starten“** tippen. Android fragt bei jeder Verbindung danach. Bietet Android „Eine App“
   oder „Gesamter Bildschirm“ an, gehen beide (bei „Eine App“ Emberwake wählen).
5. Das Tablet-Display muss **an bleiben**. Gesperrt hört die Aufnahme auf. Die Helligkeit darf ganz herunter.
6. **Beenden:** an der Fernbedienung des Beamers **Zurück** drücken, oder auf dem Tablet in der Benachrichtigung
   „Emberwake · Wird auf den Beamer übertragen“ auf **Beenden** tippen.
7. Nach dem Ende wartet der Beamer: **OK** auf der Fernbedienung verbindet neu, und auf dem Tablet erscheint wieder
   „Jetzt starten“. So fragt das Tablet nicht ständig nach, wenn dort abgebrochen wurde.
8. **Messwerte:** **OK** während der Übertragung blendet oben links Zahlen ein oder aus: Mbit/s, Bilder pro
   Sekunde, Ton-Puffer, Tonaussetzer, verworfene und aufgeholte Bilder. Damit lässt sich sehen, ob das WLAN reicht.
   „Aufgeholt“ zählt Bilder, die nach einem kurzen Funkhänger nur gerechnet und nicht gezeigt wurden. Das ist
   harmlos. „Verworfen“ heißt, dass der Beamer ein neues Schlüsselbild brauchte.

## Wenn es hakt
- **„Verbindung beendet“ mit einer Zeile darunter:** Dort steht der Grund, zum Beispiel ein Fehler des Encoders
  auf dem Tablet oder des Decoders am Beamer. Ein Foto davon zeigt, was zu tun ist.
- **„Seit 8 s kommt nichts mehr vom Tablet“:** Das WLAN ist abgerissen, oder das Tablet wurde gesperrt oder
  ausgeschaltet. Tablet wecken, dann am Beamer OK drücken.
- **„Suche Emberwake auf dem Tablet …“ bleibt stehen:** Ist Emberwake auf dem Tablet geöffnet? Sind beide im selben
  WLAN (kein Gäste-WLAN)? Die Beamer-App mit Zurück schließen und neu starten.
- **„Versionen passen nicht zusammen“:** Tablet-App und Beamer-App aus derselben Version installieren.
- **Ruckeln oder Aussetzer:** Liegt das Tablet im 2,4-GHz-WLAN, auf 5 GHz wechseln oder näher an den Router gehen.
  Mit OK die Messwerte einblenden. Steigen die Tonaussetzer oder die verworfenen Bilder ständig, reicht das WLAN
  nicht. Bleibt die Datenrate bei 2 bis 3 Mbit/s, ist die Leitung schwach, und das Bild wird dann weicher statt
  ruckelig.
- **Kein Ton am Beamer:** In den Android-Einstellungen des Tablets für Emberwake „Mikrofon“ erlauben, dann neu
  verbinden.
- **Ton kommt doppelt:** Das Tablet spielt den Ton weiter selbst ab. Das Tablet leiser stellen. Wird dadurch auch der
  Beamer leiser, die Tablet-Lautstärke wieder anheben und den Tablet-Lautsprecher zum Beispiel abdecken.
- **Notlösung ohne Stream:** Die TV-Fassung direkt auf dem Beamer spielen und die Controller mit dem Beamer koppeln.
  Zu zweit geht dort auch. Der Beamer rechnet dann selbst und läuft auf niedrigerer Grafikstufe.

## Technik
- **Tablet** (`StreamHost.java`, `StreamService.java`):
  - Die Bildschirmaufnahme (MediaProjection) geht direkt in den Hardware-Encoder. H.264, 60 fps, höchstens 1080
    Zeilen im Seitenverhältnis des Tablets, ohne B-Frames, VBR. Die konstante Bitrate aus 9.8.2 ist wieder
    entfernt: Mit ihr brach die Verbindung am Beamer sofort ab.
    Schlüsselbilder kommen einmal pro Minute oder auf Anfrage (bis 9.8.3 alle 10 s). Sie sind groß und halten
    die Bilder dahinter kurz auf. Unterwegs geht nichts verloren, deshalb braucht es dazwischen keine.
  - **Die Bitrate folgt dem WLAN** (2 bis 14 Mbit/s, Start bei 8):
    - Warten Bilder mehr als 40 ms oder stauen sich mehr als zwei, sinkt sie um ein Viertel.
    - Nach 2 s Ruhe steigt sie um ein Zehntel.
    - Erst wenn ein Bild 250 ms wartet, wirft das Tablet die alten Bilder weg und beginnt mit einem frischen
      Schlüsselbild bei halber Rate.
    - Bilder, die hinter einem Schlüsselbild warten, zählen dabei nicht (seit 9.9). Vorher senkte jedes
      Schlüsselbild die Bitrate um ein Viertel, obwohl das WLAN in Ordnung war.
    - Hängt das Senden selbst, wirft die Encoder-Seite ab 30 wartenden Bildern weg. So wächst der Speicher bei
      einem langen Funkloch nicht mehr.
  - Geht 8 s lang nichts mehr hinaus, beendet das Tablet die Aufnahme: Der Beamer ist dann aus oder nicht mehr im
    WLAN. Ohne Bild und Ton schickt das Tablet jede Sekunde ein Lebenszeichen (`INFO`).
  - Der kleine Sendepuffer (32 KB) macht einen Stau sofort sichtbar, statt ihn im Kernel zu verstecken.
  - Ton: nur die eigene Wiedergabe (AudioPlaybackCapture), PCM 48 kHz Stereo in 20-ms-Stücken.
  - **Ton hat Vorrang:** Bilder gehen in Teilen zu 16 KB raus, dazwischen jeweils der wartende Ton (Protokoll
    Version 2, `VIDEO_MORE`).
  - Eine TCP-Verbindung auf Port 47800, gefunden per NSD (`_emberwake._tcp`).
  - Die Benachrichtigung hat den Knopf „Beenden“.
  - Encoder-Start: erst mit den Latenz-Schlüsseln, sonst ohne. Konfigurieren, Eingabefläche und Start zählen als ein
    Schritt, jeder Versuch auf einem frischen Encoder. Scheitert der Start, schickt das Tablet den Grund
    (`ERROR`). Fällt nur die Tonaufnahme aus, läuft das Bild weiter.
  - `INFO` meldet dem Beamer Encoder, Zielrate und Tonzustand für die Messwerte. HELLO trägt hinter den fünf Zahlen
    die App-Version.
- **Beamer** (`android/receiver`):
  - Netz, Decoder, Bildausgabe und Ton laufen in eigenen Threads. Ein langsamer Decoder hält den Ton nicht mehr auf.
  - Der Hardware-Decoder läuft im Low-Latency-Modus. Er startet in drei Stufen, jede auf einem frischen Decoder:
    erst mit den Herstellerschaltern (Qualcomm, Amlogic, Exynos, HiSilicon), dann wie in 9.8.1, dann ganz einfach.
    Jedes Bild wird sofort angezeigt.
  - Endet eine Verbindung, zeigt der Beamer den Grund. Ein Decoder-Fehler während der Übertragung beendet sie mit
    Grund, statt das Bild einzufrieren.
  - Nach einem Funkhänger kommen die aufgehaltenen Bilder auf einmal an. Der Decoder rechnet sie alle, gezeigt
    wird nur das neueste. Das Bild holt so in wenigen Bildern auf, ohne Schlüsselbild und ohne dass das Tablet die
    Bitrate senkt (seit 9.9; vorher wurden ab fünf wartenden Bildern alle verworfen).
  - Erst wenn der Decoder 0,7 s lang hinterher bleibt oder 30 Bilder warten, springt er zum neuesten wartenden
    Schlüsselbild oder fordert eins an (höchstens einmal pro Sekunde). Das Tablet senkt dann die Bitrate.
  - Kommt 8 s lang nichts vom Tablet, endet die Verbindung mit einem Hinweis, statt das letzte Bild stehen zu
    lassen.
  - Die Bildfläche meldet dem Beamer 60 Bilder pro Sekunde, damit er einen passenden Anzeigemodus wählt.
  - **Ton-Puffer:** Die Wiedergabe startet erst, wenn 80 ms bereitliegen. Läuft der Puffer leer, wartet sie wieder
    auf 80 ms. Über 200 ms springt sie vor, damit der Ton nicht hinter dem Bild zurückfällt.
  - Die App merkt sich die letzte Tablet-Adresse, falls die Suche im WLAN (Multicast) nicht klappt.
  - Nach einer beendeten Verbindung wartet die App auf OK.
- Der Stream ist nur in der Tablet-Fassung aktiv (`com.emberwake.game`). Handy- und TV-Fassung bleiben unverändert.
- **Gebaut wird alles von `.github/workflows/android.yml`** (Tag `v*`): Tablet, Handy, TV und Beamer. versionCode und
  versionName stehen in `android/gradle.properties`.
  - Von Hand: `./gradlew assembleTabletRelease :receiver:assembleRelease`, dann
    `receiver/build/outputs/apk/release/receiver-release.apk`.
