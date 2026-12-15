package dev.pixie.starshinesigils;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.os.Build;

public class BellReceiver extends BroadcastReceiver {
    // on screen, the game shows the finish itself
    static volatile boolean appInFront;

    static void arm(Context c, long atMillis, int which) {
        c.getSharedPreferences("bell", Context.MODE_PRIVATE).edit().putLong("at" + which, atMillis).apply();
        AlarmManager am = c.getSystemService(AlarmManager.class);
        if (Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()) {
            am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, atMillis, intent(c, which));
        } else {
            am.setWindow(AlarmManager.RTC_WAKEUP, atMillis, 60_000, intent(c, which)); // declined: a 1 min window, not the ~22 min the inexact path gets (#999)
        }
    }

    static void disarm(Context c, int which) {
        c.getSharedPreferences("bell", Context.MODE_PRIVATE).edit().remove("at" + which).apply();
        c.getSystemService(AlarmManager.class).cancel(intent(c, which));
        c.getSystemService(NotificationManager.class).cancel(1); // ending early clears a bell already posted
    }

    private static PendingIntent intent(Context c, int which) {
        return PendingIntent.getBroadcast(c, which, new Intent(c, BellReceiver.class).putExtra("brk", which == 1),
            PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }

    @Override
    public void onReceive(Context c, Intent intent) {
        boolean brk = intent.getBooleanExtra("brk", false);
        // rung: a reboot after this must not ring it again
        c.getSharedPreferences("bell", Context.MODE_PRIVATE).edit().remove("at" + (brk ? 1 : 0)).apply();
        if (appInFront) return;
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        // channels are immutable once made, so the soft three-pulse buzz lives on a new id and the old one goes (#903)
        nm.deleteNotificationChannel("bell");
        NotificationChannel ch = new NotificationChannel("bell2", "Focus bell", NotificationManager.IMPORTANCE_HIGH);
        ch.enableVibration(true);
        ch.setVibrationPattern(new long[] {0, 120, 200, 120, 200, 120});
        nm.createNotificationChannel(ch);
        PendingIntent open = PendingIntent.getActivity(c, 0, new Intent(c, MainActivity.class), PendingIntent.FLAG_IMMUTABLE);
        Notification n = new Notification.Builder(c, "bell2")
            .setSmallIcon(android.R.drawable.star_on)
            .setCategory(Notification.CATEGORY_ALARM) // a timer's bell; without it Android 17 files it under "Suggested"
            .setContentTitle(brk ? "Break's done ✨" : "Focus session finished ✨")
            .setContentText(brk ? "Ready when you are~" : "The spell circle is full! Come take your break~")
            .setContentIntent(open)
            .setAutoCancel(true)
            .build();
        n.flags |= Notification.FLAG_INSISTENT; // repeats until opened; onResume's cancel(1) stops it once she's back
        nm.notify(1, n);
    }
}
