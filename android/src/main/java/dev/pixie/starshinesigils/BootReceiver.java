package dev.pixie.starshinesigils;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;

// A reboot drops every alarm, so re-arm the bells still waiting (#77). One past due rings at once, however late the phone is unlocked (#497).
public class BootReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context c, Intent intent) {
        if (!Intent.ACTION_BOOT_COMPLETED.equals(intent.getAction())) return;
        SharedPreferences bell = c.getSharedPreferences("bell", Context.MODE_PRIVATE);
        for (int which = 0; which < 2; which++) {
            long at = bell.getLong("at" + which, 0);
            if (at > 0) BellReceiver.arm(c, at, which);
        }
    }
}
