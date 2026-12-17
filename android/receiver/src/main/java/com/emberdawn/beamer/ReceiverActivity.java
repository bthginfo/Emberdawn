package com.emberdawn.beamer;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.media.MediaCodec;
import android.media.MediaFormat;
import android.net.nsd.NsdManager;
import android.net.nsd.NsdServiceInfo;
import android.net.wifi.WifiManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.SurfaceHolder;
import android.view.Surface;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.TextView;

import java.io.BufferedInputStream;
import java.io.DataInputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;

/**
 * "Emberdawn Beamer": shows what the Emberdawn tablet streams. Finds the tablet on the Wi-Fi by itself,
 * decodes the H.264 picture in hardware with the decoder's low-latency mode, plays the sound, and reconnects
 * when the link drops. Controllers stay paired with the tablet; the remote's Back button closes the app.
 */
public class ReceiverActivity extends Activity implements SurfaceHolder.Callback {
    private static final String PREFS = "beamer";
    private static final String LAST_HOST = "lastHost";

    private final Handler main = new Handler(Looper.getMainLooper());
    private FrameLayout root;
    private SurfaceView surfaceView;
    private TextView status;
    private volatile SurfaceHolder holder;
    private volatile boolean active;
    private volatile Thread worker;
    private volatile Socket socket;

    private NsdManager nsd;
    private NsdManager.DiscoveryListener discovery;
    private WifiManager.MulticastLock multicastLock;
    private volatile InetAddress found;
    private boolean resolving;
    /** After a connection ended: wait for OK on the remote, so a stop or "Cancel" on the tablet is not asked again. */
    private volatile boolean waitForOk;
    /** Sound waits this long before it plays (bridges Wi-Fi hiccups); more than SOUND_MAX_MS is skipped. */
    private static final int SOUND_TARGET_MS = 80;
    private static final int SOUND_MAX_MS = 200;
    private volatile boolean streaming;
    private TextView stats;
    private boolean showStats;
    private final AtomicLong statBytes = new AtomicLong();
    private final AtomicInteger statFrames = new AtomicInteger();
    private final AtomicInteger statDropped = new AtomicInteger();
    private final AtomicInteger statGaps = new AtomicInteger();
    private final AtomicInteger statSkipped = new AtomicInteger();
    /** Nothing at all from the tablet for this long (it sends a sign of life every second): the link is gone. */
    private static final int SILENCE_MS = 8000;
    /** This many pictures waiting for the decoder: it cannot catch up any more, jump to a key frame. */
    private static final int BEHIND_MAX = 30;
    private volatile int statSoundMs;
    /** Why the last connection ended, shown on the screen (so a photo of it tells what went wrong). */
    private volatile String endReason;
    private volatile boolean gotHello;
    private volatile String tabletVersion = "?";
    private volatile String hostInfo = "";
    private volatile String decoderInfo = "?";
    private long lastStatBytes;
    private int lastStatFrames;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        root = new FrameLayout(this);
        root.setBackgroundColor(Color.BLACK);
        surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);
        root.addView(surfaceView, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT, Gravity.CENTER));
        status = new TextView(this);
        status.setTextColor(0xFFF2C14E);
        status.setTextSize(26);
        status.setGravity(Gravity.CENTER);
        status.setPadding(60, 60, 60, 60);
        root.addView(status, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT, Gravity.CENTER));
        stats = new TextView(this);
        stats.setTextColor(0xFFF2E6CF);
        stats.setBackgroundColor(0xB0000000);
        stats.setTextSize(16);
        stats.setPadding(24, 12, 24, 12);
        stats.setVisibility(View.GONE);
        root.addView(stats, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.TOP | Gravity.START));
        setContentView(root);
        nsd = (NsdManager) getSystemService(Context.NSD_SERVICE);
    }

    @Override
    protected void onResume() {
        super.onResume();
        hideSystemUi();
        active = true;
        waitForOk = false;
        startDiscovery();
        Thread t = new Thread(this::connectLoop, "beamer-connect");
        worker = t;
        t.start();
    }

    @Override
    protected void onPause() {
        active = false;
        stopDiscovery();
        closeSocket();
        Thread t = worker;
        if (t != null) {
            t.interrupt();
        }
        super.onPause();
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() == KeyEvent.KEYCODE_BACK && event.getAction() == KeyEvent.ACTION_UP) {
            finish();
            return true;
        }
        if (waitForOk && event.getAction() == KeyEvent.ACTION_UP && isOk(event.getKeyCode())) {
            waitForOk = false;
            return true;
        }
        if (streaming && isOk(event.getKeyCode())) {
            if (event.getAction() == KeyEvent.ACTION_UP) {
                toggleStats(); // OK while streaming: show or hide the numbers (bitrate, pictures, sound buffer)
            }
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    private static boolean isOk(int code) {
        return code == KeyEvent.KEYCODE_DPAD_CENTER || code == KeyEvent.KEYCODE_ENTER
                || code == KeyEvent.KEYCODE_NUMPAD_ENTER || code == KeyEvent.KEYCODE_BUTTON_A;
    }

    private void hideSystemUi() {
        WindowInsetsController c = getWindow().getInsetsController();
        if (c != null) {
            c.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
            c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        }
    }

    private void setStatus(String text) {
        main.post(() -> {
            status.setText(text);
            status.setVisibility(text == null ? View.GONE : View.VISIBLE);
        });
    }

    // ---- surface ----

    @Override
    public void surfaceCreated(SurfaceHolder h) {
        holder = h;
    }

    @Override
    public void surfaceChanged(SurfaceHolder h, int format, int width, int height) {
        holder = h;
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder h) {
        holder = null;
        closeSocket();
    }

    /** Fit the picture into the screen with its own aspect (black bars if they differ). */
    private void fitVideo(int w, int h) {
        main.post(() -> {
            int sw = root.getWidth();
            int sh = root.getHeight();
            if (sw <= 0 || sh <= 0) {
                return;
            }
            float scale = Math.min(sw / (float) w, sh / (float) h);
            FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                    Math.round(w * scale), Math.round(h * scale), Gravity.CENTER);
            surfaceView.setLayoutParams(lp);
        });
    }

    // ---- finding the tablet ----

    private void startDiscovery() {
        found = null;
        resolving = false;
        try {
            WifiManager wm = (WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE);
            if (wm != null) {
                multicastLock = wm.createMulticastLock("emberdawn-beamer");
                multicastLock.setReferenceCounted(false);
                multicastLock.acquire();
            }
        } catch (Throwable ignored) {
        }
        discovery = new NsdManager.DiscoveryListener() {
            @Override
            public void onStartDiscoveryFailed(String type, int err) {
            }

            @Override
            public void onStopDiscoveryFailed(String type, int err) {
            }

            @Override
            public void onDiscoveryStarted(String type) {
            }

            @Override
            public void onDiscoveryStopped(String type) {
            }

            @Override
            public void onServiceFound(NsdServiceInfo info) {
                main.post(() -> resolve(info));
            }

            @Override
            public void onServiceLost(NsdServiceInfo info) {
            }
        };
        try {
            nsd.discoverServices(StreamProtocol.SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, discovery);
        } catch (Throwable t) {
            discovery = null;
        }
    }

    @SuppressWarnings("deprecation")
    private void resolve(NsdServiceInfo info) {
        if (resolving || !active) {
            return;
        }
        resolving = true;
        try {
            nsd.resolveService(info, new NsdManager.ResolveListener() {
                @Override
                public void onResolveFailed(NsdServiceInfo i, int err) {
                    main.post(() -> resolving = false);
                }

                @Override
                public void onServiceResolved(NsdServiceInfo i) {
                    found = i.getHost();
                    main.post(() -> resolving = false);
                }
            });
        } catch (Throwable t) {
            resolving = false;
        }
    }

    private void stopDiscovery() {
        try {
            if (discovery != null) {
                nsd.stopServiceDiscovery(discovery);
            }
        } catch (Throwable ignored) {
        }
        discovery = null;
        try {
            if (multicastLock != null) {
                multicastLock.release();
            }
        } catch (Throwable ignored) {
        }
    }

    // ---- connection ----

    private void connectLoop() {
        SharedPreferences prefs = getSharedPreferences(PREFS, MODE_PRIVATE);
        long lastTry = 0;
        while (active) {
            boolean connected = false;
            setStatus("Suche Emberdawn auf dem Tablet …\n\nTablet und Beamer im selben WLAN,\nEmberdawn auf dem Tablet geöffnet.\n\nEmberdawn Beamer " + appVersion());
            InetAddress target = found;
            String last = prefs.getString(LAST_HOST, null);
            try {
                if (target == null && last != null && System.currentTimeMillis() - lastTry > 4000) {
                    lastTry = System.currentTimeMillis();
                    target = InetAddress.getByName(last);
                }
                if (target == null || holder == null) {
                    Thread.sleep(300);
                    continue;
                }
                found = null;
                Socket s = new Socket();
                s.connect(new InetSocketAddress(target, StreamProtocol.PORT), 2500);
                socket = s;
                connected = true;
                prefs.edit().putString(LAST_HOST, target.getHostAddress()).apply();
                setStatus("Verbunden.\n\nAuf dem Tablet „Jetzt starten“ tippen.");
                endReason = null;
                gotHello = false;
                play(s);
            } catch (InterruptedException e) {
                return;
            } catch (Throwable t) {
                // not connected: tablet not there (yet), keep looking; connected: say why it ended
                if (connected && endReason == null) {
                    if (t instanceof java.net.SocketTimeoutException) {
                        endReason = "Seit " + SILENCE_MS / 1000 + " s kommt nichts mehr vom Tablet\n"
                                + "(WLAN unterbrochen, Tablet gesperrt oder ausgeschaltet).";
                    } else if (t instanceof java.io.EOFException || t instanceof java.net.SocketException) {
                        endReason = gotHello ? "Das Tablet hat die Übertragung beendet."
                                : "Das Tablet hat die Verbindung geschlossen, bevor ein Bild kam\n(Aufnahme abgebrochen oder Fehler auf dem Tablet).";
                    } else {
                        endReason = "Beamer " + appVersion() + ": " + describe(t);
                    }
                }
            } finally {
                closeSocket();
            }
            try {
                if (connected) {
                    // the stream ended (stopped or refused on the tablet, or the Wi-Fi dropped): the tablet asks
                    // for the screen capture on every connection, so only ask again when someone wants it
                    waitForOk = true;
                    String why = endReason;
                    setStatus("Verbindung beendet." + (why != null ? "\n" + why : "")
                            + "\n\nOK auf der Fernbedienung: neu verbinden\nZurück: Beamer-App schließen");
                    while (active && waitForOk) {
                        Thread.sleep(200);
                    }
                } else {
                    Thread.sleep(800);
                }
            } catch (InterruptedException e) {
                return;
            }
        }
    }

    private void closeSocket() {
        Socket s = socket;
        socket = null;
        if (s != null) {
            try {
                s.close();
            } catch (IOException ignored) {
            }
        }
    }

    private static void send(OutputStream out, byte type) {
        try {
            synchronized (out) {
                out.write(new byte[]{type, 0, 0, 0, 0});
                out.flush();
            }
        } catch (IOException ignored) {
        }
    }

    /** One received picture (or the codec config), whole. */
    private static final class Frame {
        final byte type;
        final long pts;
        final byte[] data;

        Frame(byte type, long pts, byte[] data) {
            this.type = type;
            this.pts = pts;
            this.data = data;
        }
    }

    /**
     * Reads the stream until it ends. This thread only reads the network; decoding, showing pictures and playing
     * sound each have their own thread, so a slow decoder never holds up the sound (or the other way round).
     */
    private void play(Socket s) throws IOException {
        s.setTcpNoDelay(true);
        s.setReceiveBufferSize(1024 * 1024);
        DataInputStream in = new DataInputStream(new BufferedInputStream(s.getInputStream(), 256 * 1024));
        OutputStream out = s.getOutputStream();

        // the HELLO arrives once the tablet has allowed the capture
        s.setSoTimeout(0);
        byte type = in.readByte();
        int len = in.readInt();
        if (type == StreamProtocol.ERROR && len >= 0 && len <= 4096) {
            byte[] text = new byte[len];
            in.readFully(text);
            endReason = new String(text, StandardCharsets.UTF_8);
            return;
        }
        if (type != StreamProtocol.HELLO || len < 20 || len > 4096) {
            endReason = "Unerwartete Antwort vom Tablet (Typ " + type + ").";
            return;
        }
        byte[] hb = new byte[len];
        in.readFully(hb);
        gotHello = true;
        ByteBuffer hello = ByteBuffer.wrap(hb);
        int magic = hello.getInt();
        int version = hello.getInt();
        if (magic != StreamProtocol.MAGIC || version != StreamProtocol.VERSION) {
            endReason = "Versionen passen nicht zusammen (Tablet Protokoll " + version + ", Beamer Protokoll "
                    + StreamProtocol.VERSION + ").\nBitte Tablet-App und Beamer-App aus derselben Version installieren.";
            return;
        }
        int w = hello.getInt();
        int h = hello.getInt();
        int rate = hello.getInt();
        // from here on the tablet sends without a pause; without this a tablet that drops out of the Wi-Fi would
        // leave the last picture standing for ever
        s.setSoTimeout(SILENCE_MS);
        tabletVersion = len > 20 ? new String(hb, 20, len - 20, StandardCharsets.UTF_8) : "?";
        hostInfo = "";
        fitVideo(w, h);

        SurfaceHolder sh = holder;
        if (sh == null) {
            return;
        }
        MediaCodec decoder;
        try {
            Surface surface = sh.getSurface();
            try {
                // tell the projector the stream has 60 pictures a second, so it picks a matching display mode
                surface.setFrameRate(60f, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE);
            } catch (Throwable ignored) {
            }
            decoder = createDecoder(w, h, surface);
        } catch (Throwable t) {
            endReason = "Beamer " + appVersion() + ": Decoder startet nicht – " + describe(t);
            return;
        }
        AudioTrack track = rate > 0 ? createTrack(rate) : null;

        LinkedBlockingQueue<Frame> frames = new LinkedBlockingQueue<>();
        LinkedBlockingQueue<byte[]> sound = new LinkedBlockingQueue<>();
        AtomicInteger soundBytes = new AtomicInteger();
        AtomicBoolean done = new AtomicBoolean();
        resetStats();
        Thread feed = new Thread(() -> feedLoop(decoder, frames, out, done), "beamer-feed");
        Thread drain = new Thread(() -> drainLoop(decoder, done), "beamer-drain");
        Thread voice = track == null ? null
                : new Thread(() -> soundLoop(track, rate, sound, soundBytes, done), "beamer-sound");
        feed.start();
        drain.start();
        if (voice != null) {
            voice.start();
        }
        streaming = true;
        setStatus(null);

        byte[] part = null;
        int partFill = 0;
        byte partType = 0;
        long partPts = 0;
        try {
            while (active) {
                type = in.readByte();
                len = in.readInt();
                if (len < 0 || len > 16 << 20) {
                    return;
                }
                statBytes.addAndGet(len + 5);
                switch (type) {
                    case StreamProtocol.AUDIO: {
                        byte[] a = new byte[len];
                        in.readFully(a);
                        if (track != null) {
                            sound.offer(a);
                            soundBytes.addAndGet(len);
                        }
                        break;
                    }
                    case StreamProtocol.VIDEO_CONFIG: {
                        byte[] c = new byte[len];
                        in.readFully(c);
                        frames.offer(new Frame(type, 0, c));
                        break;
                    }
                    case StreamProtocol.VIDEO_KEY:
                    case StreamProtocol.VIDEO_FRAME: {
                        if (len < 12) {
                            return;
                        }
                        long pts = in.readLong();
                        int total = in.readInt();
                        int n = len - 12;
                        if (total <= 0 || total > 16 << 20 || n > total) {
                            return;
                        }
                        part = new byte[total];
                        in.readFully(part, 0, n);
                        partFill = n;
                        partType = type;
                        partPts = pts;
                        break;
                    }
                    case StreamProtocol.ERROR: {
                        byte[] text = new byte[len];
                        in.readFully(text);
                        endReason = new String(text, StandardCharsets.UTF_8);
                        return;
                    }
                    case StreamProtocol.INFO: {
                        byte[] text = new byte[len];
                        in.readFully(text);
                        hostInfo = new String(text, StandardCharsets.UTF_8);
                        break;
                    }
                    case StreamProtocol.VIDEO_MORE: {
                        if (part == null || len > part.length - partFill) {
                            skipFully(in, len);
                            part = null;
                            break;
                        }
                        in.readFully(part, partFill, len);
                        partFill += len;
                        break;
                    }
                    default:
                        skipFully(in, len);
                        break;
                }
                if (part != null && partFill == part.length) {
                    frames.offer(new Frame(partType, partPts, part));
                    part = null;
                }
            }
        } finally {
            streaming = false;
            done.set(true);
            joinQuietly(feed);
            joinQuietly(drain);
            if (track != null) {
                try {
                    track.pause(); // frees a blocked write
                    track.flush();
                } catch (Throwable ignored) {
                }
                joinQuietly(voice);
                try {
                    track.stop();
                } catch (Throwable ignored) {
                }
                track.release();
            }
            try {
                decoder.stop();
            } catch (Throwable ignored) {
            }
            decoder.release();
            main.post(() -> {
                if (showStats) {
                    toggleStats();
                }
            });
            setStatus("Verbindung beendet.");
        }
    }

    /**
     * Hardware decoder in its low-latency mode. First with the vendor switches some TV chips need for it, then as in
     * 9.8.1 (worked on the projector), then plain. Configure and start count as one step, each try on a fresh decoder.
     */
    private MediaCodec createDecoder(int w, int h, Surface surface) throws IOException {
        Throwable last = null;
        for (int attempt = 0; attempt < 3; attempt++) {
            MediaCodec dec = null;
            try {
                dec = MediaCodec.createDecoderByType(MediaFormat.MIMETYPE_VIDEO_AVC);
                String name = dec.getName();
                String lower = name.toLowerCase(Locale.ROOT);
                MediaFormat f = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, w, h);
                String how = "einfach";
                if (attempt < 2) {
                    f.setInteger(MediaFormat.KEY_LOW_LATENCY, 1);
                    f.setInteger(MediaFormat.KEY_PRIORITY, 0);
                    how = "Low-Latency";
                }
                if (attempt == 0) {
                    boolean vendor = true;
                    if (lower.startsWith("omx.qcom") || lower.startsWith("c2.qti")) {
                        f.setInteger("vendor.qti-ext-dec-picture-order.enable", 1);
                        f.setInteger("vendor.qti-ext-dec-low-latency.enable", 1);
                    } else if (lower.startsWith("omx.amlogic") || lower.startsWith("c2.amlogic")) {
                        f.setInteger("vendor.low-latency.enable", 1);
                    } else if (lower.startsWith("omx.exynos") || lower.startsWith("c2.exynos")) {
                        f.setInteger("vendor.rtc-ext-dec-low-latency.enable", 1);
                    } else if (lower.startsWith("omx.hisi") || lower.startsWith("c2.hisi")) {
                        f.setInteger("vendor.hisi-ext-low-latency-video-dec.video-scene-for-low-latency-req", 1);
                        f.setInteger("vendor.hisi-ext-low-latency-video-dec.video-scene-for-low-latency-rdy", -1);
                    } else {
                        vendor = false;
                    }
                    if (!vendor) {
                        dec.release();
                        dec = null;
                        continue; // nothing extra for this chip: the next try is the same without switches
                    }
                    how = "Low-Latency + Herstellerschalter";
                }
                dec.configure(f, surface, null, 0);
                dec.start();
                decoderInfo = name + " · " + how;
                return dec;
            } catch (Throwable t) {
                last = t;
                if (dec != null) {
                    try {
                        dec.release();
                    } catch (Throwable ignored) {
                    }
                }
            }
        }
        throw new IOException(describe(last), last);
    }

    private static AudioTrack createTrack(int rate) {
        try {
            int min = AudioTrack.getMinBufferSize(rate, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT);
            AudioTrack track = new AudioTrack.Builder()
                    .setAudioAttributes(new AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_GAME)
                            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                            .build())
                    .setAudioFormat(new AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(rate)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                            .build())
                    .setBufferSizeInBytes(Math.max(min, rate / 25 * 4)) // about 40 ms; the jitter buffer is in front
                    .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
                    .setTransferMode(AudioTrack.MODE_STREAM)
                    .build();
            track.play();
            return track;
        } catch (Throwable t) {
            return null;
        }
    }

    /** Hands whole pictures to the decoder; jumps ahead to a key frame when it falls behind. */
    private void feedLoop(MediaCodec dec, LinkedBlockingQueue<Frame> frames, OutputStream out, AtomicBoolean done) {
        boolean haveKey = false;
        long lastAsk = 0;
        long behindSince = 0;
        try {
            while (!done.get()) {
                Frame fr = frames.poll(50, TimeUnit.MILLISECONDS);
                if (fr == null) {
                    behindSince = 0;
                    continue;
                }
                if (fr.type == StreamProtocol.VIDEO_CONFIG) {
                    queue(dec, fr.data, 0, MediaCodec.BUFFER_FLAG_CODEC_CONFIG, done);
                    continue;
                }
                boolean key = fr.type == StreamProtocol.VIDEO_KEY;
                // After a Wi-Fi hiccup the pictures held up on the way arrive all at once. The decoder works through
                // them far faster than they were made and drainLoop shows only the newest, so the picture catches
                // up within a few frames, with nothing lost and no key frame needed. Only when the decoder stays
                // behind (too slow for the stream) are pictures skipped, as before.
                int waiting = frames.size();
                long nowMs = SystemClock.uptimeMillis();
                if (waiting <= 4) {
                    behindSince = 0;
                } else if (behindSince == 0) {
                    behindSince = nowMs;
                }
                if (waiting > BEHIND_MAX || (waiting > 4 && behindSince != 0 && nowMs - behindSince > 700)) {
                    behindSince = 0;
                    // the decoder is behind: jump to the newest key frame waiting, or ask the tablet for one
                    Frame newestKey = key ? fr : null;
                    for (Frame x : frames) {
                        if (x.type == StreamProtocol.VIDEO_KEY) {
                            newestKey = x;
                        }
                    }
                    if (newestKey == null) {
                        statDropped.addAndGet(frames.size() + 1);
                        frames.removeIf(x -> x.type != StreamProtocol.VIDEO_CONFIG);
                        haveKey = false;
                        lastAsk = askForKey(out, lastAsk);
                        continue;
                    }
                    while (fr != newestKey) {
                        statDropped.incrementAndGet();
                        fr = frames.poll();
                    }
                    key = true;
                }
                if (!key && !haveKey) {
                    statDropped.incrementAndGet();
                    continue;
                }
                if (queue(dec, fr.data, fr.pts, key ? MediaCodec.BUFFER_FLAG_KEY_FRAME : 0, done)) {
                    haveKey = haveKey || key;
                } else if (!done.get()) {
                    haveKey = false;
                    lastAsk = askForKey(out, lastAsk);
                }
            }
        } catch (Throwable t) {
            decoderFailed(t, done);
        }
    }

    private void decoderFailed(Throwable t, AtomicBoolean done) {
        if (!done.get() && !(t instanceof InterruptedException)) {
            endReason = "Beamer " + appVersion() + ": Decoder-Fehler – " + describe(t);
            closeSocket(); // ends the reading loop, and with it this connection
        }
    }

    private static long askForKey(OutputStream out, long lastAsk) {
        long now = SystemClock.uptimeMillis();
        if (now - lastAsk < 1000) {
            return lastAsk;
        }
        send(out, StreamProtocol.REQUEST_KEY_FRAME);
        return now;
    }

    /** Shows every decoded picture at once; of several ready together, the newest. */
    private void drainLoop(MediaCodec dec, AtomicBoolean done) {
        MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
        try {
            while (!done.get()) {
                int idx = dec.dequeueOutputBuffer(info, 20_000);
                if (idx >= 0) {
                    // several pictures ready at once (catching up after a hiccup): show only the newest
                    int next;
                    while ((next = dec.dequeueOutputBuffer(info, 0)) >= 0) {
                        dec.releaseOutputBuffer(idx, false);
                        statSkipped.incrementAndGet();
                        idx = next;
                    }
                    dec.releaseOutputBuffer(idx, true);
                    statFrames.incrementAndGet();
                }
            }
        } catch (Throwable t) {
            decoderFailed(t, done);
        }
    }

    /**
     * Plays the sound behind a small jitter buffer: starts once SOUND_TARGET_MS are waiting, so a Wi-Fi hiccup is
     * bridged instead of heard; after a long stall it skips ahead, so the sound never drifts behind the picture.
     */
    private void soundLoop(AudioTrack track, int rate, LinkedBlockingQueue<byte[]> sound, AtomicInteger soundBytes,
                           AtomicBoolean done) {
        int perMs = rate * 4 / 1000;
        int target = SOUND_TARGET_MS * perMs;
        int max = SOUND_MAX_MS * perMs;
        boolean running = false;
        try {
            while (!done.get()) {
                if (!running) {
                    if (soundBytes.get() < target) {
                        Thread.sleep(5);
                        continue;
                    }
                    running = true;
                }
                byte[] c = sound.poll(30, TimeUnit.MILLISECONDS);
                if (c == null) {
                    running = false; // ran dry: wait until the buffer is filled again
                    statGaps.incrementAndGet();
                    continue;
                }
                if (soundBytes.addAndGet(-c.length) > max) {
                    while (soundBytes.get() > target) {
                        byte[] d = sound.poll();
                        if (d == null) {
                            break;
                        }
                        soundBytes.addAndGet(-d.length);
                    }
                }
                statSoundMs = soundBytes.get() / perMs;
                track.write(c, 0, c.length, AudioTrack.WRITE_BLOCKING);
            }
        } catch (Throwable ignored) {
        }
    }

    private static boolean queue(MediaCodec dec, byte[] data, long pts, int flags, AtomicBoolean done) {
        int idx;
        do {
            idx = dec.dequeueInputBuffer(20_000);
        } while (idx < 0 && !done.get());
        if (idx < 0) {
            return false;
        }
        ByteBuffer ib = dec.getInputBuffer(idx);
        if (ib == null || ib.capacity() < data.length) {
            dec.queueInputBuffer(idx, 0, 0, pts, 0);
            return false;
        }
        ib.clear();
        ib.put(data);
        dec.queueInputBuffer(idx, 0, data.length, pts, flags);
        return true;
    }

    static String describe(Throwable t) {
        if (t == null) {
            return "unbekannt";
        }
        String m = t.getMessage();
        String d = t.getClass().getSimpleName() + (m != null ? ": " + m : "");
        return d.length() > 160 ? d.substring(0, 160) + " …" : d;
    }

    private String appVersion() {
        try {
            return getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
        } catch (Throwable t) {
            return "?";
        }
    }

    private static void skipFully(DataInputStream in, int len) throws IOException {
        while (len > 0) {
            int k = in.skipBytes(len);
            if (k <= 0) {
                in.readByte();
                k = 1;
            }
            len -= k;
        }
    }

    private static void joinQuietly(Thread t) {
        if (t == null) {
            return;
        }
        try {
            t.join(500);
        } catch (InterruptedException ignored) {
        }
    }

    // ---- numbers on screen (OK while streaming) ----

    private void resetStats() {
        statBytes.set(0);
        statFrames.set(0);
        statDropped.set(0);
        statGaps.set(0);
        statSkipped.set(0);
        statSoundMs = 0;
        lastStatBytes = 0;
        lastStatFrames = 0;
    }

    private final Runnable statsTick = new Runnable() {
        @Override
        public void run() {
            if (!showStats) {
                return;
            }
            long bytes = statBytes.get();
            int shown = statFrames.get();
            double mbit = (bytes - lastStatBytes) * 8 / 1e6;
            int fps = shown - lastStatFrames;
            lastStatBytes = bytes;
            lastStatFrames = shown;
            stats.setText(String.format(Locale.GERMANY,
                    "%.1f Mbit/s · %d Bilder/s · Ton-Puffer %d ms · Tonaussetzer %d · verworfene Bilder %d"
                            + " · aufgeholt %d\nTablet %s: %s\nBeamer %s: %s",
                    mbit, fps, statSoundMs, statGaps.get(), statDropped.get(), statSkipped.get(),
                    tabletVersion, hostInfo, appVersion(), decoderInfo));
            main.postDelayed(this, 1000);
        }
    };

    private void toggleStats() {
        showStats = !showStats;
        stats.setVisibility(showStats ? View.VISIBLE : View.GONE);
        main.removeCallbacks(statsTick);
        if (showStats) {
            stats.setText("Messe …");
            main.postDelayed(statsTick, 1000);
        }
    }

    private static void sleepQuietly(long ms) {
        try {
            Thread.sleep(ms);
        } catch (InterruptedException ignored) {
        }
    }
}
