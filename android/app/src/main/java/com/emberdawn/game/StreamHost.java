package com.emberdawn.game;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Rect;
import android.hardware.display.DisplayManager;
import android.hardware.display.VirtualDisplay;
import android.media.AudioFormat;
import android.media.AudioPlaybackCaptureConfiguration;
import android.media.AudioRecord;
import android.media.MediaCodec;
import android.media.MediaCodecInfo;
import android.media.MediaFormat;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.net.nsd.NsdManager;
import android.net.nsd.NsdServiceInfo;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.Process;
import android.view.Surface;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.DataInputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Streams the tablet's game picture and sound to the "Emberdawn Beamer" receiver app on a Google TV projector.
 *
 * The tablet keeps doing all the work (rendering, controllers stay paired with the tablet); the projector only
 * decodes. Flow: the tablet announces itself on the Wi-Fi (NSD, port 47800). When the receiver connects, the
 * tablet asks for permission to capture its screen, then sends hardware-encoded H.264 (MediaCodec, no
 * B-frames, 60 fps, height up to 1080) and the game's own sound as PCM over one TCP connection.
 * Sound goes first and pictures go in 16 KB parts, so sound never waits behind a large frame. The bitrate follows
 * the Wi-Fi (2 to 14 Mbit/s): it drops as soon as pictures wait and climbs back slowly; only when far behind are
 * old pictures dropped for a fresh key frame, so a Wi-Fi hiccup never turns into a growing delay.
 *
 * Active only in the tablet build (com.emberdawn.game).
 */
final class StreamHost {
    static final int REQ_CAPTURE = 0x5E71;
    static final int REQ_AUDIO = 0x5E72;
    private static final String TABLET_PACKAGE = "com.emberdawn.game";
    private static final int SAMPLE_RATE = 48000;

    private static StreamHost instance;

    private final Activity activity;
    private final Handler main = new Handler(Looper.getMainLooper());
    private ServerSocket server;
    private NsdManager nsd;
    private NsdManager.RegistrationListener registration;
    private volatile boolean running;
    private volatile Socket pending;
    private volatile Session session;
    private boolean askedAudio;

    private StreamHost(Activity activity) {
        this.activity = activity;
    }

    /** Starts listening for a receiver, in the tablet build only. */
    static StreamHost maybeStart(Activity activity) {
        if (!TABLET_PACKAGE.equals(activity.getPackageName())) {
            return null;
        }
        StreamHost h = new StreamHost(activity);
        instance = h;
        h.start();
        return h;
    }

    private void start() {
        running = true;
        Thread t = new Thread(this::acceptLoop, "stream-accept");
        t.setDaemon(true);
        t.start();
    }

    void stop() {
        running = false;
        closeQuietly(server);
        closeQuietly(pending);
        pending = null;
        Session s = session;
        if (s != null) {
            s.stop();
        }
        unregisterNsd();
        if (instance == this) {
            instance = null;
        }
    }

    private void acceptLoop() {
        try {
            ServerSocket ss = new ServerSocket();
            ss.setReuseAddress(true);
            ss.bind(new InetSocketAddress(StreamProtocol.PORT));
            server = ss;
        } catch (IOException e) {
            return;
        }
        main.post(this::registerNsd);
        while (running) {
            Socket s;
            try {
                s = server.accept();
            } catch (IOException e) {
                break;
            }
            if (session != null || pending != null) {
                // one beamer at a time
                closeQuietly(s);
                continue;
            }
            pending = s;
            main.post(this::askForCapture);
        }
    }

    private void registerNsd() {
        if (!running) {
            return;
        }
        try {
            nsd = (NsdManager) activity.getSystemService(Context.NSD_SERVICE);
            NsdServiceInfo info = new NsdServiceInfo();
            info.setServiceName("Emberdawn Tablet");
            info.setServiceType(StreamProtocol.SERVICE_TYPE);
            info.setPort(StreamProtocol.PORT);
            registration = new NsdManager.RegistrationListener() {
                @Override
                public void onRegistrationFailed(NsdServiceInfo i, int err) {
                }

                @Override
                public void onUnregistrationFailed(NsdServiceInfo i, int err) {
                }

                @Override
                public void onServiceRegistered(NsdServiceInfo i) {
                }

                @Override
                public void onServiceUnregistered(NsdServiceInfo i) {
                }
            };
            nsd.registerService(info, NsdManager.PROTOCOL_DNS_SD, registration);
        } catch (Throwable ignored) {
            registration = null;
        }
    }

    private void unregisterNsd() {
        try {
            if (nsd != null && registration != null) {
                nsd.unregisterService(registration);
            }
        } catch (Throwable ignored) {
        }
        registration = null;
    }

    // ---- permission flow (main thread) ----

    private void askForCapture() {
        if (pending == null) {
            return;
        }
        // sound needs RECORD_AUDIO (Android only lets the app record its own playback with it); asked once
        if (!askedAudio && activity.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                != PackageManager.PERMISSION_GRANTED) {
            askedAudio = true;
            activity.requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO}, REQ_AUDIO);
            return;
        }
        launchCaptureIntent();
    }

    private void launchCaptureIntent() {
        try {
            MediaProjectionManager mpm = (MediaProjectionManager) activity.getSystemService(Context.MEDIA_PROJECTION_SERVICE);
            activity.startActivityForResult(mpm.createScreenCaptureIntent(), REQ_CAPTURE);
        } catch (Throwable t) {
            dropPending();
        }
    }

    void onRequestPermissionsResult(int requestCode) {
        if (requestCode == REQ_AUDIO) {
            launchCaptureIntent();
        }
    }

    void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode != REQ_CAPTURE) {
            return;
        }
        if (resultCode != Activity.RESULT_OK || data == null || pending == null) {
            dropPending();
            return;
        }
        Intent svc = new Intent(activity, StreamService.class);
        svc.putExtra(StreamService.EXTRA_CODE, resultCode);
        svc.putExtra(StreamService.EXTRA_DATA, data);
        try {
            activity.startForegroundService(svc);
        } catch (Throwable t) {
            dropPending();
        }
    }

    /** "Beenden" in the stream notification on the tablet. */
    static void stopStream() {
        StreamHost h = instance;
        if (h == null) {
            return;
        }
        h.main.post(() -> {
            Session s = h.session;
            if (s != null) {
                s.stop();
            }
            h.stopService();
        });
    }

    /** Called by StreamService once it runs in the foreground. */
    static void onProjection(MediaProjection projection) {
        StreamHost h = instance;
        if (h == null) {
            if (projection != null) {
                projection.stop();
            }
            return;
        }
        h.main.post(() -> h.begin(projection));
    }

    private void begin(MediaProjection projection) {
        Socket s = pending;
        pending = null;
        if (projection == null || s == null || !running) {
            closeQuietly(s);
            if (projection != null) {
                projection.stop();
            }
            stopService();
            return;
        }
        boolean audio = activity.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                == PackageManager.PERMISSION_GRANTED;
        Session ses = new Session(s, projection, audio);
        session = ses;
        try {
            ses.start();
        } catch (Throwable t) {
            ses.failAtStart(t);
        }
    }

    /** Short reason for the beamer's screen, e.g. "IllegalStateException: Codec failed". */
    static String describe(Throwable t) {
        String m = t.getMessage();
        String d = t.getClass().getSimpleName() + (m != null ? ": " + m : "");
        return d.length() > 160 ? d.substring(0, 160) + " …" : d;
    }

    private String appVersion() {
        try {
            return activity.getPackageManager().getPackageInfo(activity.getPackageName(), 0).versionName;
        } catch (Throwable t) {
            return "?";
        }
    }

    private void dropPending() {
        closeQuietly(pending);
        pending = null;
    }

    private void stopService() {
        try {
            activity.stopService(new Intent(activity, StreamService.class));
        } catch (Throwable ignored) {
        }
    }

    private void onSessionEnded(Session s) {
        main.post(() -> {
            if (session == s) {
                session = null;
            }
            stopService();
        });
    }

    private static void closeQuietly(java.io.Closeable c) {
        if (c == null) {
            return;
        }
        try {
            c.close();
        } catch (Throwable ignored) {
        }
    }

    // ---- one connected beamer ----

    /** One encoded picture (or the codec config) waiting to be sent. */
    private static final class VideoFrame {
        final byte type;
        final byte[] data;
        final long ptsUs;
        final long queuedAt = System.nanoTime();

        VideoFrame(byte type, byte[] data, long ptsUs) {
            this.type = type;
            this.data = data;
            this.ptsUs = ptsUs;
        }
    }

    private final class Session {
        /** Pictures go out in parts of this size, so sound never waits behind a whole (key) frame. */
        private static final int SLICE = 16 * 1024;
        private static final int START_BITRATE = 8_000_000;
        private static final int MIN_BITRATE = 2_000_000;
        private static final int MAX_BITRATE = 14_000_000;
        private static final long MS = 1_000_000L;
        /** More pictures than this waiting (half a second): the link is stuck, start again from a key frame. */
        private static final int MAX_WAITING = 30;
        /** Nothing got out for this long: the beamer is gone (switched off, out of the Wi-Fi). */
        private static final long STUCK_NS = 8000 * MS;

        private final Socket socket;
        private final MediaProjection projection;
        private final boolean wantAudio;
        private final AtomicBoolean stopped = new AtomicBoolean();
        private final LinkedBlockingQueue<byte[]> audioQueue = new LinkedBlockingQueue<>();
        private final LinkedBlockingQueue<VideoFrame> videoQueue = new LinkedBlockingQueue<>();
        private final Semaphore wake = new Semaphore(0);
        private volatile boolean waitForKey;
        private volatile boolean receiverBehind;
        private volatile long lastKeyRequest;
        private MediaCodec encoder;
        private Surface inputSurface;
        private VirtualDisplay display;
        private AudioRecord recorder;
        private byte[] hello;
        private volatile String encoderInfo = "?";
        private volatile String audioInfo = "";
        private volatile String failReason;
        private volatile boolean infoDirty = true;
        /** Guards dropping the waiting pictures against a new one being queued in between. */
        private final Object queueLock = new Object();
        /** The encoder thread threw the waiting pictures away (the send thread was stuck in a write). */
        private volatile boolean overflowed;
        /** When the send thread last got something out; the encoder thread ends a session that is stuck. */
        private volatile long lastProgress = System.nanoTime();
        // bitrate control (send thread only)
        private int bitrate = START_BITRATE;
        private long windowStart;
        private long worstWaitNs;
        private long calmSince;
        /** A key frame is large: pictures waiting behind one say nothing about the Wi-Fi until this time. */
        private long keyGraceUntil;
        private long lastWrite;

        Session(Socket socket, MediaProjection projection, boolean wantAudio) {
            this.socket = socket;
            this.projection = projection;
            this.wantAudio = wantAudio;
        }

        void start() throws IOException {
            socket.setTcpNoDelay(true);
            // a small send buffer, so a slow Wi-Fi shows up here at once (and the bitrate drops) instead of
            // hiding a quarter of a second of pictures in the kernel
            socket.setSendBufferSize(32 * 1024);

            // Android 14+: a callback must be registered before the virtual display is made
            projection.registerCallback(new MediaProjection.Callback() {
                @Override
                public void onStop() {
                    stop();
                }
            }, main);

            // size: the tablet's aspect, at most 1080 lines (the projector's own resolution)
            Rect b = activity.getWindowManager().getMaximumWindowMetrics().getBounds();
            int sw = Math.max(b.width(), b.height());
            int sh = Math.min(b.width(), b.height());
            int h = Math.min(1080, sh) & ~1;
            int w = Math.round(sw * (float) h / sh / 16f) * 16;

            startEncoder(w, h);
            display = projection.createVirtualDisplay("emberdawn-beamer", w, h,
                    activity.getResources().getDisplayMetrics().densityDpi,
                    DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, inputSurface, null, null);

            if (wantAudio) {
                try {
                    AudioPlaybackCaptureConfiguration cfg = new AudioPlaybackCaptureConfiguration.Builder(projection)
                            .addMatchingUid(Process.myUid())
                            .build();
                    int min = AudioRecord.getMinBufferSize(SAMPLE_RATE, AudioFormat.CHANNEL_IN_STEREO,
                            AudioFormat.ENCODING_PCM_16BIT);
                    recorder = new AudioRecord.Builder()
                            .setAudioFormat(new AudioFormat.Builder()
                                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                                    .setSampleRate(SAMPLE_RATE)
                                    .setChannelMask(AudioFormat.CHANNEL_IN_STEREO)
                                    .build())
                            .setBufferSizeInBytes(Math.max(min * 2, 16384))
                            .setAudioPlaybackCaptureConfig(cfg)
                            .build();
                } catch (Throwable t) {
                    recorder = null;
                }
            }

            byte[] version = appVersion().getBytes(StandardCharsets.UTF_8);
            ByteBuffer hello = ByteBuffer.allocate(20 + version.length);
            hello.putInt(StreamProtocol.MAGIC).putInt(StreamProtocol.VERSION).putInt(w).putInt(h)
                    .putInt(recorder != null ? SAMPLE_RATE : 0).put(version); // the version after the five ints
            this.hello = hello.array(); // sent first by the send thread (no network on the main thread)
            if (wantAudio && recorder == null) {
                audioInfo = " · ohne Ton (Aufnahme nicht möglich)";
            } else if (!wantAudio) {
                audioInfo = " · ohne Ton (Mikrofon nicht erlaubt)";
            }

            thread(this::sendLoop, "stream-send");
            thread(this::encodeLoop, "stream-video");
            thread(this::readLoop, "stream-read");
            if (recorder != null) {
                // sound on its own: if recording fails, the picture goes on
                Thread t = new Thread(() -> {
                    try {
                        audioLoop();
                    } catch (Throwable e) {
                        if (!stopped.get()) {
                            audioInfo = " · Ton ausgefallen: " + describe(e);
                            infoDirty = true;
                            wake.release();
                        }
                    }
                }, "stream-audio");
                t.setDaemon(true);
                t.start();
            }
        }

        /**
         * The encoder as in 9.8.1 (VBR, which worked on the tablet), with the latency keys; without them if the
         * encoder refuses. Configure, input surface and start count as one step, each try on a fresh encoder.
         */
        private void startEncoder(int w, int h) throws IOException {
            Throwable last = null;
            for (int attempt = 0; attempt < 2; attempt++) {
                MediaCodec c = null;
                try {
                    c = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_AVC);
                    MediaFormat f = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, w, h);
                    f.setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface);
                    f.setInteger(MediaFormat.KEY_BIT_RATE, bitrate);
                    f.setInteger(MediaFormat.KEY_BITRATE_MODE, MediaCodecInfo.EncoderCapabilities.BITRATE_MODE_VBR);
                    f.setInteger(MediaFormat.KEY_FRAME_RATE, 60);
                    // key frames are large and each one holds the pictures behind it up for a moment: only once a
                    // minute, and when the beamer asks for one (nothing is lost on the way, so none is needed between)
                    f.setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 60);
                    f.setInteger(MediaFormat.KEY_MAX_B_FRAMES, 0);
                    f.setLong(MediaFormat.KEY_REPEAT_PREVIOUS_FRAME_AFTER, 100_000); // still picture: keep frames coming
                    if (attempt == 0) {
                        f.setInteger(MediaFormat.KEY_PRIORITY, 0); // realtime
                        f.setInteger(MediaFormat.KEY_LATENCY, 1);
                    }
                    c.configure(f, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE);
                    Surface surface = c.createInputSurface();
                    c.start();
                    encoder = c;
                    inputSurface = surface;
                    encoderInfo = c.getName() + (attempt == 0 ? " · VBR, wenig Verzögerung" : " · VBR");
                    return;
                } catch (Throwable t) {
                    last = t;
                    if (c != null) {
                        try {
                            c.release();
                        } catch (Throwable ignored) {
                        }
                    }
                }
            }
            throw new IOException("Encoder: " + describe(last), last);
        }

        /** Start failed: tell the beamer why (off the main thread), then end the session. */
        void failAtStart(Throwable t) {
            String why = "Tablet " + appVersion() + ": " + describe(t);
            Thread th = new Thread(() -> {
                try {
                    OutputStream out = socket.getOutputStream();
                    byte[] text = why.getBytes(StandardCharsets.UTF_8);
                    writeHeader(out, StreamProtocol.ERROR, text.length);
                    out.write(text);
                    out.flush();
                } catch (Throwable ignored) {
                }
                stop();
            }, "stream-fail");
            th.setDaemon(true);
            th.start();
        }

        private void thread(Runnable r, String name) {
            Thread t = new Thread(() -> {
                try {
                    r.run();
                } catch (Throwable e) {
                    if (!stopped.get() && failReason == null) {
                        failReason = "Tablet (" + name + "): " + describe(e);
                    }
                }
                if (failReason != null && !"stream-send".equals(name)) {
                    // the send thread passes the reason on to the beamer, then the session ends
                    wake.release();
                    try {
                        Thread.sleep(300);
                    } catch (InterruptedException ignored) {
                    }
                }
                stop();
            }, name);
            t.setDaemon(true);
            t.start();
        }

        private void writeHeader(OutputStream out, byte type, int len) throws IOException {
            out.write(type);
            out.write(len >>> 24);
            out.write(len >>> 16);
            out.write(len >>> 8);
            out.write(len);
        }

        private void offerVideo(VideoFrame fr) {
            synchronized (queueLock) {
                if (fr.type == StreamProtocol.VIDEO_FRAME && waitForKey) {
                    return; // the pictures before it were dropped: it cannot be shown without them
                }
                if (fr.type == StreamProtocol.VIDEO_FRAME && videoQueue.size() >= MAX_WAITING) {
                    // the send thread is stuck in a write and cannot drop them itself: without this the waiting
                    // pictures would pile up in memory for as long as the Wi-Fi stalls
                    dropWaiting();
                    overflowed = true;
                    wake.release();
                    return;
                }
                if (fr.type == StreamProtocol.VIDEO_KEY) {
                    waitForKey = false;
                }
                videoQueue.offer(fr);
            }
            wake.release();
        }

        /** Throws the waiting pictures away; the next one sent is a fresh key frame. Call with queueLock held. */
        private void dropWaiting() {
            waitForKey = true;
            videoQueue.removeIf(fr -> fr.type != StreamProtocol.VIDEO_CONFIG);
            requestKeyFrame(true);
        }

        /** Sound first, then the next part of the current picture; one write per round. */
        private void sendLoop() {
            try {
                OutputStream out = new BufferedOutputStream(socket.getOutputStream(), SLICE + 16 * 1024);
                writeHeader(out, StreamProtocol.HELLO, hello.length);
                out.write(hello);
                out.flush();
                VideoFrame cur = null;
                int curOff = 0;
                windowStart = System.nanoTime();
                calmSince = windowStart;
                lastWrite = windowStart;
                lastProgress = windowStart;
                while (!stopped.get()) {
                    String why = failReason;
                    if (why != null) {
                        byte[] text = why.getBytes(StandardCharsets.UTF_8);
                        writeHeader(out, StreamProtocol.ERROR, text.length);
                        out.write(text);
                        out.flush();
                        return;
                    }
                    boolean wrote = false;
                    if (infoDirty) {
                        infoDirty = false;
                        byte[] text = String.format(Locale.GERMANY, "%s · Ziel %.1f Mbit/s%s",
                                encoderInfo, bitrate / 1e6, audioInfo).getBytes(StandardCharsets.UTF_8);
                        writeHeader(out, StreamProtocol.INFO, text.length);
                        out.write(text);
                        wrote = true;
                    }
                    byte[] a;
                    while ((a = audioQueue.poll()) != null) {
                        writeHeader(out, StreamProtocol.AUDIO, a.length);
                        out.write(a);
                        wrote = true;
                    }
                    if (cur == null) {
                        cur = videoQueue.poll();
                        curOff = 0;
                        long t = System.nanoTime();
                        if (cur != null && cur.type == StreamProtocol.VIDEO_KEY) {
                            // a key frame is many times a picture's size: what waits behind it, waits for it and
                            // not for the Wi-Fi. Until it is out (and a moment longer, to catch up) those pictures
                            // neither lower the bitrate nor count as too late.
                            keyGraceUntil = t + 2000 * MS;
                        } else if (cur != null && cur.type == StreamProtocol.VIDEO_FRAME && t > keyGraceUntil) {
                            worstWaitNs = Math.max(worstWaitNs, t - cur.queuedAt);
                        }
                    }
                    if (cur != null) {
                        if (cur.type == StreamProtocol.VIDEO_CONFIG) {
                            writeHeader(out, StreamProtocol.VIDEO_CONFIG, cur.data.length);
                            out.write(cur.data);
                            cur = null;
                        } else {
                            int n = Math.min(SLICE, cur.data.length - curOff);
                            if (curOff == 0) {
                                // first part: ptsUs, the whole frame's length, then the first bytes
                                writeHeader(out, cur.type, 12 + n);
                                long pts = cur.ptsUs;
                                for (int i = 0; i < 8; i++) {
                                    out.write((int) (pts >>> (56 - 8 * i)));
                                }
                                int total = cur.data.length;
                                out.write(total >>> 24);
                                out.write(total >>> 16);
                                out.write(total >>> 8);
                                out.write(total);
                            } else {
                                writeHeader(out, StreamProtocol.VIDEO_MORE, n);
                            }
                            out.write(cur.data, curOff, n);
                            curOff += n;
                            if (curOff >= cur.data.length) {
                                if (cur.type == StreamProtocol.VIDEO_KEY) {
                                    keyGraceUntil = System.nanoTime() + 250 * MS;
                                }
                                cur = null;
                            }
                        }
                        wrote = true;
                    }
                    long t = System.nanoTime();
                    if (!wrote && t - lastWrite > 1000 * MS) {
                        infoDirty = true; // nothing to send for a second: a sign of life, so the beamer keeps waiting
                    }
                    if (wrote) {
                        out.flush(); // blocks while the Wi-Fi is behind: that is what adapt() measures
                        lastWrite = System.nanoTime();
                    }
                    lastProgress = System.nanoTime();
                    adapt();
                    if (!wrote) {
                        wake.tryAcquire(20, TimeUnit.MILLISECONDS);
                        wake.drainPermits();
                    }
                }
            } catch (Throwable ignored) {
            }
        }

        /**
         * Keeps the picture flowing over a changing Wi-Fi: lowers the bitrate as soon as pictures wait, raises it
         * slowly while all is calm, and only when far behind starts again from a fresh key frame.
         */
        private void adapt() {
            long now = System.nanoTime();
            boolean dropped = overflowed;
            overflowed = false;
            if (!dropped) {
                synchronized (queueLock) {
                    VideoFrame head = videoQueue.peek();
                    // (a key frame at the head is the fresh start itself: never thrown away for being late)
                    if (head != null && head.type == StreamProtocol.VIDEO_FRAME && now > keyGraceUntil
                            && now - head.queuedAt > 250 * MS) {
                        dropWaiting();
                        dropped = true;
                    }
                }
            }
            if (dropped) {
                setBitrate(bitrate / 2);
                calmSince = now;
                windowStart = now;
                worstWaitNs = 0;
                return;
            }
            if (receiverBehind) {
                receiverBehind = false;
                setBitrate(bitrate * 4 / 5);
                calmSince = now;
            }
            if (now - windowStart < 500 * MS) {
                return;
            }
            long worst = worstWaitNs;
            worstWaitNs = 0;
            windowStart = now;
            if (worst > 40 * MS || (now > keyGraceUntil && videoQueue.size() > 2)) {
                setBitrate(bitrate * 3 / 4);
                calmSince = now;
            } else if (now - calmSince > 2000 * MS) {
                setBitrate(bitrate + bitrate / 10);
                calmSince = now;
            }
        }

        private void setBitrate(int b) {
            b = Math.max(MIN_BITRATE, Math.min(MAX_BITRATE, b));
            if (b == bitrate) {
                return;
            }
            bitrate = b;
            infoDirty = true;
            try {
                Bundle p = new Bundle();
                p.putInt(MediaCodec.PARAMETER_KEY_VIDEO_BITRATE, b);
                encoder.setParameters(p);
            } catch (Throwable ignored) {
            }
        }

        private void requestKeyFrame(boolean force) {
            long now = System.nanoTime();
            if (!force && now - lastKeyRequest < 500 * MS) {
                return;
            }
            lastKeyRequest = now;
            try {
                Bundle p = new Bundle();
                p.putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0);
                encoder.setParameters(p);
            } catch (Throwable ignored) {
            }
        }

        private void encodeLoop() {
            MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
            while (!stopped.get()) {
                int idx = encoder.dequeueOutputBuffer(info, 20_000);
                if (System.nanoTime() - lastProgress > STUCK_NS) {
                    // the send thread has been stuck in one write all this time: nobody is reading any more.
                    // End the session, so the tablet stops recording its screen for a beamer that is gone.
                    return;
                }
                if (idx < 0) {
                    continue;
                }
                ByteBuffer ob = encoder.getOutputBuffer(idx);
                boolean config = (info.flags & MediaCodec.BUFFER_FLAG_CODEC_CONFIG) != 0;
                boolean key = (info.flags & MediaCodec.BUFFER_FLAG_KEY_FRAME) != 0;
                if (ob != null && info.size > 0) {
                    byte[] data = new byte[info.size];
                    ob.position(info.offset);
                    ob.get(data, 0, info.size);
                    if (config) {
                        offerVideo(new VideoFrame(StreamProtocol.VIDEO_CONFIG, data, 0));
                    } else {
                        // (after a drop, offerVideo leaves out pictures until the requested key frame comes)
                        offerVideo(new VideoFrame(key ? StreamProtocol.VIDEO_KEY : StreamProtocol.VIDEO_FRAME, data,
                                info.presentationTimeUs));
                    }
                }
                encoder.releaseOutputBuffer(idx, false);
            }
        }

        private void audioLoop() {
            recorder.startRecording();
            byte[] buf = new byte[SAMPLE_RATE / 50 * 4]; // 20 ms, 16 bit stereo
            while (!stopped.get()) {
                int n = recorder.read(buf, 0, buf.length);
                if (n < 0) {
                    throw new IllegalStateException("Tonaufnahme meldet " + n);
                }
                if (n == 0) {
                    continue;
                }
                audioQueue.offer(Arrays.copyOf(buf, n));
                while (audioQueue.size() > 25) {
                    audioQueue.poll(); // half a second behind: the link is stuck, keep only the newest sound
                }
                wake.release();
            }
        }

        private void readLoop() {
            try {
                DataInputStream in = new DataInputStream(new BufferedInputStream(socket.getInputStream()));
                while (!stopped.get()) {
                    byte type = in.readByte();
                    int len = in.readInt();
                    if (len < 0 || len > 1 << 20) {
                        return;
                    }
                    in.skipBytes(len);
                    if (type == StreamProtocol.REQUEST_KEY_FRAME) {
                        // the beamer lost pictures (its decoder or the Wi-Fi fell behind)
                        receiverBehind = true;
                        requestKeyFrame(false);
                        wake.release();
                    }
                }
            } catch (Throwable ignored) {
            }
        }

        void stop() {
            if (!stopped.compareAndSet(false, true)) {
                return;
            }
            closeQuietly(socket);
            try {
                if (recorder != null) {
                    recorder.stop();
                    recorder.release();
                }
            } catch (Throwable ignored) {
            }
            try {
                if (display != null) {
                    display.release();
                }
            } catch (Throwable ignored) {
            }
            try {
                encoder.stop();
            } catch (Throwable ignored) {
            }
            try {
                encoder.release();
            } catch (Throwable ignored) {
            }
            try {
                if (inputSurface != null) {
                    inputSurface.release();
                }
            } catch (Throwable ignored) {
            }
            try {
                projection.stop();
            } catch (Throwable ignored) {
            }
            onSessionEnded(this);
        }
    }
}
