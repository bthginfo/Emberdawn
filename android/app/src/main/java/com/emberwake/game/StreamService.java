package com.emberwake.game;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.graphics.drawable.Icon;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.os.IBinder;

/**
 * Foreground service Android requires while the screen is captured for the beamer stream.
 * Declared only in the tablet build's manifest.
 */
public class StreamService extends Service {
    static final String EXTRA_CODE = "code";
    static final String EXTRA_DATA = "data";
    private static final String CHANNEL = "beamer_stream";
    private static final String ACTION_STOP = "com.emberwake.game.STOP_STREAM";

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent != null && ACTION_STOP.equals(intent.getAction())) {
            // "Beenden" in the notification: end the stream; the beamer then waits for OK on its remote
            StreamHost.stopStream();
            stopSelf();
            return START_NOT_STICKY;
        }
        NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm != null && nm.getNotificationChannel(CHANNEL) == null) {
            nm.createNotificationChannel(new NotificationChannel(CHANNEL, "Beamer-Stream",
                    NotificationManager.IMPORTANCE_LOW));
        }
        Notification n = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(android.R.drawable.ic_menu_upload_you_tube)
                .setContentTitle("Emberwake")
                .setContentText("Wird auf den Beamer übertragen")
                .setOngoing(true)
                .addAction(new Notification.Action.Builder(
                        Icon.createWithResource(this, android.R.drawable.ic_menu_close_clear_cancel), "Beenden",
                        PendingIntent.getService(this, 1, new Intent(this, StreamService.class).setAction(ACTION_STOP),
                                PendingIntent.FLAG_IMMUTABLE)).build())
                .build();
        try {
            startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION);
        } catch (Throwable t) {
            StreamHost.onProjection(null);
            stopSelf();
            return START_NOT_STICKY;
        }
        MediaProjection projection = null;
        try {
            int code = intent.getIntExtra(EXTRA_CODE, 0);
            Intent data = intent.getParcelableExtra(EXTRA_DATA, Intent.class);
            MediaProjectionManager mpm = (MediaProjectionManager) getSystemService(Context.MEDIA_PROJECTION_SERVICE);
            if (mpm != null && data != null) {
                projection = mpm.getMediaProjection(code, data);
            }
        } catch (Throwable ignored) {
        }
        StreamHost.onProjection(projection);
        if (projection == null) {
            stopSelf();
        }
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
