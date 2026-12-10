package dev.pixie.starshinesigils;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;

// A reboot drops every alarm, so re-arm the bells still waiting (#77). One past due rings at once; one over 10 min stale is dropped.
public class BootReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context c, Intent intent) {
        if (!Intent.ACTION_BOOT_COMPLETED.equals(intent.getAction())) return;
        SharedPreferences bell = c.getSharedPreferences("bell", Context.MODE_PRIVATE);
        SharedPreferences.Editor stale = bell.edit();
        for (int which = 0; which < 2; which++) {
            long at = bell.getLong("at" + which, 0);
            if (at > System.currentTimeMillis() - 600_000) BellReceiver.arm(c, at, which);
            else stale.remove("at" + which);
        }
        stale.apply();
    }
}
