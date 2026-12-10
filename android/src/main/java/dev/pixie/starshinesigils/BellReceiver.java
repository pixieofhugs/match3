package dev.pixie.starshinesigils;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

public class BellReceiver extends BroadcastReceiver {
    // on screen, the game shows the finish itself
    static volatile boolean appInFront;

    @Override
    public void onReceive(Context c, Intent intent) {
        if (appInFront) return;
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel("bell", "Focus bell", NotificationManager.IMPORTANCE_HIGH));
        PendingIntent open = PendingIntent.getActivity(c, 0, new Intent(c, MainActivity.class), PendingIntent.FLAG_IMMUTABLE);
        boolean brk = intent.getBooleanExtra("brk", false);
        nm.notify(1, new Notification.Builder(c, "bell")
            .setSmallIcon(android.R.drawable.star_on)
            .setCategory(Notification.CATEGORY_ALARM) // a timer's bell; without it Android 17 files it under "Suggested"
            .setContentTitle(brk ? "Break's done ✨" : "Focus session finished ✨")
            .setContentText(brk ? "Ready when you are~" : "The spell circle is full! Come take your break~")
            .setContentIntent(open)
            .setAutoCancel(true)
            .build());
    }
}
