package com.emberdawn.beamer;

/**
 * Wire format of the beamer stream (tablet = host, "Emberdawn Beamer" app on the TV = receiver).
 * Must match android/app/src/main/java/com/emberdawn/game/StreamProtocol.java.
 *
 * Every message: [type: 1 byte][length: 4 bytes, big endian][payload].
 */
final class StreamProtocol {
    static final String SERVICE_TYPE = "_emberdawn._tcp.";
    static final int PORT = 47800;
    static final int MAGIC = 0x454D4257; // "EMBW"
    /** 2: pictures in parts (VIDEO_MORE), so sound can go in between; tablet and beamer app must match. */
    static final int VERSION = 2;

    // host -> receiver
    /** int magic, int version, int width, int height, int audioSampleRate (0 = no sound) */
    static final byte HELLO = 1;
    /** codec config (SPS/PPS) */
    static final byte VIDEO_CONFIG = 2;
    /** long ptsUs + int frameLength + the first part (at most 16 KB) of a key frame */
    static final byte VIDEO_KEY = 3;
    /** long ptsUs + int frameLength + the first part (at most 16 KB) of a frame */
    static final byte VIDEO_FRAME = 4;
    /** PCM 16 bit, stereo, interleaved */
    static final byte AUDIO = 5;
    /** the next part of the current frame, until frameLength bytes have come; AUDIO may arrive in between */
    static final byte VIDEO_MORE = 6;
    /** UTF-8 text: why the tablet ends the stream (sent instead of HELLO when it cannot start) */
    static final byte ERROR = 7;
    /** UTF-8 text about the tablet side (encoder, target bitrate, sound), for the beamer's numbers on screen */
    static final byte INFO = 8;

    // receiver -> host
    static final byte REQUEST_KEY_FRAME = 16;

    private StreamProtocol() {
    }
}
