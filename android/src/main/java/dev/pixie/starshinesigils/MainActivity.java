package dev.pixie.starshinesigils;

import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

import android.Manifest;
import android.app.Activity;
import android.app.ActivityManager;
import android.app.AppOpsManager;
import android.app.NotificationManager;
import android.app.usage.UsageEvents;
import android.app.usage.UsageStatsManager;
import android.net.Uri;
import android.os.Process;
import android.provider.Settings;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.Build;
import android.util.Log;

import android.view.View;
import android.view.Surface;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager.LayoutParams;
import android.view.SurfaceView;
import android.view.SurfaceHolder;
import android.view.MotionEvent;
import android.view.KeyEvent;
import android.view.inputmethod.InputMethodManager;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.IntentFilter;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.content.ClipData;
import android.content.ClipboardManager;

import android.graphics.Color;
import android.graphics.Insets;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.EditorInfo;
import android.widget.LinearLayout;

import quad_native.QuadNative;

// note: //% is a special miniquad's pre-processor for plugins
// when there are no plugins - //% whatever will be replaced to an empty string
// before compiling

//% IMPORTS

class QuadSurface
    extends
        SurfaceView
    implements
        View.OnTouchListener,
        View.OnKeyListener,
        SurfaceHolder.Callback {

    public QuadSurface(Context context){
        super(context);
        getHolder().addCallback(this);

        setFocusable(true);
        setFocusableInTouchMode(true);
        requestFocus();
        setOnTouchListener(this);
        setOnKeyListener(this);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceCreated");
        Surface surface = holder.getSurface();
        QuadNative.surfaceOnSurfaceCreated(surface);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        Log.i("SAPP", "surfaceDestroyed");
        Surface surface = holder.getSurface();
        QuadNative.surfaceOnSurfaceDestroyed(surface);
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder,
                               int format,
                               int width,
                               int height) {
        Log.i("SAPP", "surfaceChanged");
        Surface surface = holder.getSurface();
        QuadNative.surfaceOnSurfaceChanged(surface, width, height);

    }

    @Override
    public boolean onTouch(View v, MotionEvent event) {
        int pointerCount = event.getPointerCount();
        int action = event.getActionMasked();

        switch(action) {
        case MotionEvent.ACTION_MOVE: {
            for (int i = 0; i < pointerCount; i++) {
                final int id = event.getPointerId(i);
                final float x = event.getX(i);
                final float y = event.getY(i);
                QuadNative.surfaceOnTouch(id, 0, x, y);
            }
            break;
        }
        case MotionEvent.ACTION_UP: {
            final int id = event.getPointerId(0);
            final float x = event.getX(0);
            final float y = event.getY(0);
            QuadNative.surfaceOnTouch(id, 1, x, y);
            break;
        }
        case MotionEvent.ACTION_DOWN: {
            final int id = event.getPointerId(0);
            final float x = event.getX(0);
            final float y = event.getY(0);
            QuadNative.surfaceOnTouch(id, 2, x, y);
            break;
        }
        case MotionEvent.ACTION_POINTER_UP: {
            final int pointerIndex = event.getActionIndex();
            final int id = event.getPointerId(pointerIndex);
            final float x = event.getX(pointerIndex);
            final float y = event.getY(pointerIndex);
            QuadNative.surfaceOnTouch(id, 1, x, y);
            break;
        }
        case MotionEvent.ACTION_POINTER_DOWN: {
            final int pointerIndex = event.getActionIndex();
            final int id = event.getPointerId(pointerIndex);
            final float x = event.getX(pointerIndex);
            final float y = event.getY(pointerIndex);
            QuadNative.surfaceOnTouch(id, 2, x, y);
            break;
        }
        case MotionEvent.ACTION_CANCEL: {
            for (int i = 0; i < pointerCount; i++) {
                final int id = event.getPointerId(i);
                final float x = event.getX(i);
                final float y = event.getY(i);
                QuadNative.surfaceOnTouch(id, 3, x, y);
            }
            break;
        }
        default:
            break;
        }

        return true;
    }

    // docs says getCharacters are deprecated
    // but somehow on non-latyn input all keyCode and all the relevant fields in the KeyEvent are zeros
    // and only getCharacters has some usefull data
    @SuppressWarnings("deprecation")
    @Override
    public boolean onKey(View v, int keyCode, KeyEvent event) {
        // Starshine Sigils: let Android handle the volume buttons (miniquad's glue swallowed every key)
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN || keyCode == KeyEvent.KEYCODE_VOLUME_MUTE) {
            return false;
        }
        if (event.getAction() == KeyEvent.ACTION_DOWN && keyCode != 0) {
            QuadNative.surfaceOnKeyDown(keyCode);
        }

        if (event.getAction() == KeyEvent.ACTION_UP && keyCode != 0) {
            QuadNative.surfaceOnKeyUp(keyCode);
        }

        if (event.getAction() == KeyEvent.ACTION_UP || event.getAction() == KeyEvent.ACTION_MULTIPLE) {
            int character = event.getUnicodeChar();
            if (character == 0) {
                String characters = event.getCharacters();
                if (characters != null && !characters.isEmpty()) {
                    character = characters.charAt(0);
                }
            }

            if (character != 0) {
                QuadNative.surfaceOnCharacter(character);
            }
        }

        return true;
    }

    // There is an Android bug when screen is in landscape,
    // the keyboard inset height is reported as 0.
    // This code is a workaround which fixes the bug.
    // See https://groups.google.com/g/android-developers/c/50XcWooqk7I
    // For some reason it only works if placed here and not in the parent layout.
    @Override
    public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
        //% QUAD_SURFACE_ON_CREATE_INPUT_CONNECTION

        InputConnection connection = super.onCreateInputConnection(outAttrs);
        outAttrs.imeOptions |= EditorInfo.IME_FLAG_NO_FULLSCREEN;
        return connection;
    }

    public Surface getNativeSurface() {
        return getHolder().getSurface();
    }
}

class ResizingLayout
    extends
        LinearLayout
    implements
        View.OnApplyWindowInsetsListener {
    //% RESIZING_LAYOUT_BODY

    public ResizingLayout(MainActivity activity){
        super(activity);
        // When viewing in landscape mode with keyboard shown, there are
        // gaps on both sides so we fill the negative space with black.
        setBackgroundColor(Color.BLACK);
        setOnApplyWindowInsetsListener(this);

        //% RESIZING_LAYOUT_CONSTRUCTOR
    }

    @Override
    public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
        // This handler provides a default impl which resizes content when the
        // IME is shown or hidden.
        //
        // However this will lead to flickers in your app as the content is
        // resized before you have a chance to redraw it.
        //
        // The workaround for now is:
        // * Get IME and system insets and send them to your app.
        // * Notify your app to draw and apply the insets to fit.
        // * Disable this function by returning early.

        //% RESIZING_LAYOUT_ON_APPLY_WINDOW_INSETS

        if (Build.VERSION.SDK_INT >= 30) {
            Insets sysInsets = insets.getInsets(WindowInsets.Type.systemBars());

            // Ignore the IME (#640): resizing for the keyboard shrank the whole GL page.
            int bottomPadding = sysInsets.bottom;

            // The sys insets change when orientation changes and sys bars
            // change position.
            v.setPadding(
                sysInsets.left,
                sysInsets.top,
                sysInsets.right,
                bottomPadding
            );
        }
        return insets;
    }
}

public class MainActivity extends Activity {
    //% MAIN_ACTIVITY_BODY

    private QuadSurface view;

    // #301: screen on/off times for screenLog when usage access is off; lost with the process, and then unknown
    private static final java.util.ArrayDeque<long[]> screenTimes = new java.util.ArrayDeque<>();
    private static long screenSince = Long.MAX_VALUE;
    // Android 14+ queues and merges broadcasts to a cached (backgrounded) process, so the stamps would be late or missing
    private static final boolean SCREEN_BROADCASTS = Build.VERSION.SDK_INT < 34;
    private final BroadcastReceiver screenReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context c, Intent i) {
            synchronized (screenTimes) {
                screenTimes.add(new long[] { System.currentTimeMillis(), Intent.ACTION_SCREEN_ON.equals(i.getAction()) ? 1 : 0 });
                if (screenTimes.size() > 256) screenSince = screenTimes.poll()[0];
            }
        }
    };

    static {
        System.loadLibrary("starshinesigils");
    }

    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setVolumeControlStream(android.media.AudioManager.STREAM_MUSIC); // volume buttons set game volume, not the ringer

        if (savedInstanceState != null) {
            bellStep = savedInstanceState.getInt("bellStep", BELL_IDLE);
        }
        this.requestWindowFeature(Window.FEATURE_NO_TITLE);

        view = new QuadSurface(this);
        // Put it inside a parent layout which can resize it using padding
        ResizingLayout layout = new ResizingLayout(this);
        layout.addView(view);
        setContentView(layout);

        QuadNative.activityOnCreate(this);

        if (SCREEN_BROADCASTS) {
            IntentFilter screen = new IntentFilter(Intent.ACTION_SCREEN_ON);
            screen.addAction(Intent.ACTION_SCREEN_OFF);
            registerReceiver(screenReceiver, screen);
            synchronized (screenTimes) {
                screenSince = Math.min(screenSince, System.currentTimeMillis());
            }
        }

        //% MAIN_ACTIVITY_ON_CREATE
    }

    @Override
    protected void onResume() {
        super.onResume();
        resumed = true;
        QuadNative.activityOnResume();
        BellReceiver.appInFront = true;
        getSystemService(NotificationManager.class).cancel(1); // back in the game: the stale bell goes

        //% MAIN_ACTIVITY_ON_RESUME
    }

    @Override
    public void onBackPressed() {
        Log.w("SAPP", "onBackPressed");

        // TODO: here is the place to handle request_quit/order_quit/cancel_quit

        super.onBackPressed();
    }

    @Override
    protected void onStop() {
        super.onStop();
    }

    @Override
    protected void onDestroy() {
        // a second game thread in this process corrupts macroquad's static GL context (#1003); the save writes through on every change (store.rs)
        android.os.Process.killProcess(android.os.Process.myPid());
        // unreachable: killProcess SIGKILLs this process; kept so the usual teardown reads in order
        super.onDestroy();
        if (SCREEN_BROADCASTS) unregisterReceiver(screenReceiver);

        QuadNative.activityOnDestroy();
    }

    @Override
    protected void onPause() {
        super.onPause();
        resumed = false; // frames still run until the surface goes: accelZ() must not re-register
        QuadNative.activityOnPause();
        BellReceiver.appInFront = false;
        pauseStopped = true; // keep the last z: no reading is not "face up" (#1639)
        accelStop();

        //% MAIN_ACTIVITY_ON_PAUSE
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putInt("bellStep", bellStep);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == EXACT_BELL_REQUEST && bellStep == EXACT_BELL_REQUEST) bellStep = BELL_IDLE;
        //% MAIN_ACTIVITY_ON_ACTIVITY_RESULT
    }

    public void setFullScreen(final boolean fullscreen) {
        runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    View decorView = getWindow().getDecorView();

                    if (fullscreen) {
                        getWindow().setFlags(LayoutParams.FLAG_LAYOUT_NO_LIMITS, LayoutParams.FLAG_LAYOUT_NO_LIMITS);
                        if (Build.VERSION.SDK_INT >= 28) {
                            getWindow().getAttributes().layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
                        }
                        if (Build.VERSION.SDK_INT >= 30) {
                            getWindow().setDecorFitsSystemWindows(false);
                        } else {
                            int uiOptions = View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY;
                            decorView.setSystemUiVisibility(uiOptions);
                        }
                    }
                    else {
                        if (Build.VERSION.SDK_INT >= 30) {
                            getWindow().setDecorFitsSystemWindows(true);
                        } else {
                          decorView.setSystemUiVisibility(0);
                        }

                    }
                }
            });
    }

    public void showKeyboard(final boolean show) {
        runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    if (show) {
                        InputMethodManager imm = (InputMethodManager)getSystemService(Context.INPUT_METHOD_SERVICE);
                        imm.showSoftInput(view, 0);
                    } else {
                        InputMethodManager imm = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
                        imm.hideSoftInputFromWindow(view.getWindowToken(),0);
                    }
                }
            });
    }

    public String getClipboardText() {
        ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);

        if (!clipboard.hasPrimaryClip())
            return null;

        ClipData primaryClip = clipboard.getPrimaryClip();
        if (primaryClip == null || primaryClip.getItemCount() < 1)
            return null;

        CharSequence clipData = clipboard.getPrimaryClip().getItemAt(0).getText();
        if (clipData == null) {
            return null;
        }

        return clipData.toString();
    }
    // ours, not miniquad's: keep across a re-copy
    // which: 0 the focus's end, 1 the break's end (#106); each its own alarm
    public void scheduleBell(long atMillis, int which) {
        BellReceiver.arm(this, atMillis, which);
    }

    public void cancelBell(int which) {
        BellReceiver.disarm(this, which);
    }

    private boolean buzzLogged;

    public void vibrate(long ms, int strength) {
        android.os.Vibrator v = getSystemService(android.os.Vibrator.class);
        if (!buzzLogged) {
            // once, so "buzz does nothing" can be told apart from "too weak to feel"
            buzzLogged = true;
            String line = System.currentTimeMillis() + " buzz vibrator=" + (v != null && v.hasVibrator() ? 1 : 0)
                + " amplitude=" + (v != null && v.hasAmplitudeControl() ? 1 : 0) + "\n";
            try (java.io.FileOutputStream f = new java.io.FileOutputStream(new java.io.File(getFilesDir(), "events.log"), true)) {
                f.write(line.getBytes());
            } catch (java.io.IOException e) {
                Log.w("SAPP", line, e);
            }
        }
        if (v == null) return;
        if (v.hasAmplitudeControl()) {
            // honour the Buzz table's duration and strength (hasAmplitudeControl is API 26 = minSdk)
            v.vibrate(android.os.VibrationEffect.createOneShot(ms, Math.max(1, Math.min(255, strength))));
        } else if (Build.VERSION.SDK_INT >= 29) {
            // fallback, no amplitude control: the phone's own effects (a blast is a heavy click, a wave a tick)
            v.vibrate(android.os.VibrationEffect.createPredefined(strength > 128 ? android.os.VibrationEffect.EFFECT_HEAVY_CLICK : android.os.VibrationEffect.EFFECT_TICK));
        } else {
            v.vibrate(android.os.VibrationEffect.createOneShot(ms, android.os.VibrationEffect.DEFAULT_AMPLITUDE));
        }
    }

    // ours: face-down focus (#620). Latest accelerometer z in cm/s^2, or MIN_VALUE before the first reading.
    // The listener starts on the first call (only while FocusSetup asks) and stops in accelStop() or onPause.
    private volatile int accelZ = Integer.MIN_VALUE;
    private volatile boolean accelOn;
    private volatile boolean resumed;
    private volatile boolean pauseStopped;
    private final android.hardware.SensorEventListener accelListener = new android.hardware.SensorEventListener() {
        public void onSensorChanged(android.hardware.SensorEvent e) { accelZ = (int) (e.values[2] * 100); }
        public void onAccuracyChanged(android.hardware.Sensor s, int a) {}
    };

    public int accelZ() {
        if (!accelOn) {
            if (!resumed) return pauseStopped ? accelZ : Integer.MIN_VALUE;
            android.hardware.SensorManager sm = getSystemService(android.hardware.SensorManager.class);
            android.hardware.Sensor s = sm == null ? null : sm.getDefaultSensor(android.hardware.Sensor.TYPE_ACCELEROMETER);
            if (s == null) return Integer.MIN_VALUE;
            accelOn = sm.registerListener(accelListener, s, android.hardware.SensorManager.SENSOR_DELAY_UI);
            if (accelOn) { pauseStopped = false; accelZ = Integer.MIN_VALUE; }
            // onPause may have run mid-register and seen accelOn false (#713): with both volatile, one side unregisters
            if (accelOn && !resumed) accelStop();
        }
        return accelZ;
    }

    public void accelStop() {
        if (!accelOn) return;
        getSystemService(android.hardware.SensorManager.class).unregisterListener(accelListener);
        accelOn = false;
        if (!pauseStopped) accelZ = Integer.MIN_VALUE;
    }

    // ours: a sleeping screen is never "on the phone" (#1639).
    public boolean isInteractive() {
        android.os.PowerManager pm = getSystemService(android.os.PowerManager.class);
        return pm == null || pm.isInteractive();
    }

    // ours: wandered minutes (#17), ported from Finch Bridge's BridgeService.usageEvents.
    // One line per foreground change: "<epoch_ms> <+|-> <package>/<activity>"; empty without usage access.
    public String foregroundLog(long from, long to) {
        if (!hasUsageAccess()) return "";
        UsageEvents it = getSystemService(UsageStatsManager.class).queryEvents(from, to);
        UsageEvents.Event e = new UsageEvents.Event();
        StringBuilder out = new StringBuilder();
        while (it.getNextEvent(e)) {
            int t = e.getEventType();
            // leaving via Recents can log STOPPED with no PAUSED, so STOPPED also ends a span
            if (t != UsageEvents.Event.ACTIVITY_RESUMED && t != UsageEvents.Event.ACTIVITY_PAUSED && t != UsageEvents.Event.ACTIVITY_STOPPED) continue;
            out.append(e.getTimeStamp()).append(t == UsageEvents.Event.ACTIVITY_RESUMED ? " + " : " - ")
                .append(e.getPackageName()).append('/').append(e.getClassName()).append('\n');
        }
        return out.toString();
    }

    // #1047: how the last few processes ended, newer than the last call: "<reason> <status> <epoch_ms> <importance>" per line.
    // Pulled by Rust at launch (no early-call ordering problem); the newest timestamp is stored so each exit shows once.
    public String newExits() {
        if (Build.VERSION.SDK_INT < 30) return "";
        SharedPreferences prefs = getPreferences(MODE_PRIVATE);
        long seen = prefs.getLong("lastExitSeen", 0), newest = seen;
        StringBuilder out = new StringBuilder();
        for (android.app.ApplicationExitInfo e : getSystemService(ActivityManager.class).getHistoricalProcessExitReasons(getPackageName(), 0, 5)) {
            if (e.getTimestamp() <= seen) continue;
            out.append(e.getReason()).append(' ').append(e.getStatus()).append(' ').append(e.getTimestamp()).append(' ').append(e.getImportance()).append('\n');
            newest = Math.max(newest, e.getTimestamp());
        }
        prefs.edit().putLong("lastExitSeen", newest).apply();
        return out.toString();
    }

    // #301: when the screen went on (" +") and off (" -") between two Unix ms; null when that isn't known
    public String screenLog(long from, long to) {
        StringBuilder out = new StringBuilder();
        if (Build.VERSION.SDK_INT >= 28 && hasUsageAccess()) {
            UsageEvents it = getSystemService(UsageStatsManager.class).queryEvents(from, to);
            UsageEvents.Event e = new UsageEvents.Event();
            while (it.getNextEvent(e)) {
                int t = e.getEventType();
                if (t == UsageEvents.Event.SCREEN_INTERACTIVE || t == UsageEvents.Event.SCREEN_NON_INTERACTIVE)
                    out.append(e.getTimeStamp()).append(t == UsageEvents.Event.SCREEN_INTERACTIVE ? " +\n" : " -\n");
            }
            return out.toString();
        }
        if (!SCREEN_BROADCASTS) return null;
        synchronized (screenTimes) {
            if (from < screenSince) return null;
            for (long[] e : screenTimes)
                if (e[0] >= from && e[0] <= to) out.append(e[0]).append(e[1] == 1 ? " +\n" : " -\n");
        }
        return out.toString();
    }

    @SuppressWarnings("deprecation")
    public boolean hasUsageAccess() {
        AppOpsManager ops = getSystemService(AppOpsManager.class);
        return ops.checkOpNoThrow(AppOpsManager.OPSTR_GET_USAGE_STATS, Process.myUid(), getPackageName()) == AppOpsManager.MODE_ALLOWED;
    }

    // a pending Java exception would abort the next JNI call (#77), so a phone without the page just does nothing
    public void openUsageSettings() {
        try {
            startActivity(new Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS, Uri.parse("package:" + getPackageName())));
        } catch (Exception e) {
            Log.w("SAPP", "no usage access page", e);
        }
    }

    // ours (#113): the bell is off when notifications are denied or the prompt never showed
    public boolean notificationsAllowed() {
        try {
            return getSystemService(NotificationManager.class).areNotificationsEnabled();
        } catch (Exception e) {
            Log.w("SAPP", "no notification state", e);
            return true;
        }
    }

    private static final int NOTIFY_BELL_REQUEST = 14170;
    private static final int EXACT_BELL_REQUEST = 14171;
    private static final int BELL_IDLE = 0;
    private volatile int bellStep = BELL_IDLE;

    private boolean needsNotificationGrant() {
        return Build.VERSION.SDK_INT >= 33
            && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED;
    }

    private boolean needsExactGrant() {
        return Build.VERSION.SDK_INT >= 31 && !getSystemService(android.app.AlarmManager.class).canScheduleExactAlarms();
    }

    public boolean bellPermissionsMissing() {
        return needsNotificationGrant() || needsExactGrant();
    }

    // Called from the render thread. Mark pending before queueing UI work so the next frame must wait.
    public void requestBellPermissions() {
        if (bellStep != BELL_IDLE) return;
        bellStep = NOTIFY_BELL_REQUEST;
        runOnUiThread(() -> {
            if (needsNotificationGrant()) {
                try {
                    requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS}, NOTIFY_BELL_REQUEST);
                    return;
                } catch (RuntimeException e) {
                    Log.w("SAPP", "no notification permission dialog", e);
                }
            }
            requestExactBellIfNeeded();
        });
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(requestCode, permissions, results);
        if (requestCode == NOTIFY_BELL_REQUEST && bellStep == NOTIFY_BELL_REQUEST) requestExactBellIfNeeded();
        if (requestCode == LOCATION_REQUEST) {
            locationAsking = false;
            // A dismissed dialog returns empty results and is not a deny; only a real deny may send the next ask to Settings.
            if (results.length > 0 && results[0] == PackageManager.PERMISSION_DENIED)
                getPreferences(MODE_PRIVATE).edit().putBoolean("locationAsked", true).apply();
        }
    }

    private void requestExactBellIfNeeded() {
        if (needsExactGrant()) {
            try {
                bellStep = EXACT_BELL_REQUEST;
                startActivityForResult(new Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM,
                    Uri.parse("package:" + getPackageName())), EXACT_BELL_REQUEST);
                return;
            } catch (RuntimeException e) {
                Log.w("SAPP", "no exact alarm page", e);
            }
        }
        bellStep = BELL_IDLE;
    }

    public boolean bellPermissionsReturned() {
        return bellStep == BELL_IDLE && resumed;
    }

    // In front with a permission screen still owed (#1457): only this time counts toward FocusSetup's lost-callback timeout.
    public boolean bellPending() {
        return bellStep != BELL_IDLE && resumed;
    }

    // #1473 weather nudge: coarse location only, asked when Bumbleina's "can i peek at the sky?" gets a yes.
    private static final int LOCATION_REQUEST = 14172;
    private volatile boolean locationAsking = false;
    private final java.util.concurrent.atomic.AtomicReference<String> weatherResult = new java.util.concurrent.atomic.AtomicReference<>("");

    public boolean locationGranted() {
        return checkSelfPermission(Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED;
    }

    public boolean locationAsking() {
        return locationAsking;
    }

    // Called from the render thread; marked pending first so the next frame waits for the answer.
    public void requestLocation() {
        if (locationAsking) return;
        locationAsking = true;
        runOnUiThread(() -> {
            try {
                // Asked before, still denied, no rationale = permanent deny: the OS shows no dialog, so open the app's settings (#1580).
                if (getPreferences(MODE_PRIVATE).getBoolean("locationAsked", false)
                    && !shouldShowRequestPermissionRationale(Manifest.permission.ACCESS_COARSE_LOCATION)) {
                    locationAsking = false;
                    startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + getPackageName())));
                    return;
                }
                requestPermissions(new String[]{Manifest.permission.ACCESS_COARSE_LOCATION}, LOCATION_REQUEST);
            } catch (RuntimeException e) {
                Log.w("SAPP", "no location dialog", e);
                locationAsking = false;
            }
        });
    }

    // One forecast, off the render thread, failure-silent: "high,rain_mm" in weatherResult, or "none".
    // Open-Meteo, keyless; coordinates rounded to 2 decimals, never kept.
    public void weatherFetch() {
        new Thread(() -> {
            String out = "none";
            try {
                android.location.LocationManager lm = getSystemService(android.location.LocationManager.class);
                android.location.Location loc = null;
                for (String p : lm.getProviders(true)) {
                    android.location.Location l = lm.getLastKnownLocation(p);
                    if (l != null && (loc == null || l.getTime() > loc.getTime())) loc = l;
                }
                if (loc == null && android.os.Build.VERSION.SDK_INT >= 30 && lm.isProviderEnabled(android.location.LocationManager.NETWORK_PROVIDER)) {
                    // Nothing cached: ask for one fix, up to 10 s, rather than spend the day's one call on "none" (#1580).
                    java.util.concurrent.CompletableFuture<android.location.Location> fix = new java.util.concurrent.CompletableFuture<>();
                    android.os.CancellationSignal cancel = new android.os.CancellationSignal();
                    lm.getCurrentLocation(android.location.LocationManager.NETWORK_PROVIDER, cancel, getMainExecutor(), fix::complete);
                    try {
                        loc = fix.get(10, java.util.concurrent.TimeUnit.SECONDS);
                    } catch (java.util.concurrent.TimeoutException e) {
                        cancel.cancel();
                    }
                }
                if (loc != null) {
                    String url = String.format(java.util.Locale.US,
                        "https://api.open-meteo.com/v1/forecast?latitude=%.2f&longitude=%.2f&daily=temperature_2m_max,precipitation_sum&timezone=auto&forecast_days=1",
                        loc.getLatitude(), loc.getLongitude());
                    java.net.HttpURLConnection c = (java.net.HttpURLConnection) new java.net.URL(url).openConnection();
                    c.setConnectTimeout(8000);
                    c.setReadTimeout(8000);
                    try (java.io.InputStream in = c.getInputStream()) {
                        java.io.ByteArrayOutputStream b = new java.io.ByteArrayOutputStream();
                        byte[] buf = new byte[4096];
                        for (int n; (n = in.read(buf)) > 0; ) b.write(buf, 0, n);
                        org.json.JSONObject d = new org.json.JSONObject(b.toString("UTF-8")).getJSONObject("daily");
                        out = d.getJSONArray("temperature_2m_max").getDouble(0) + "," + d.getJSONArray("precipitation_sum").getDouble(0);
                    } finally {
                        c.disconnect();
                    }
                }
            } catch (Exception e) {
                Log.w("SAPP", "no forecast", e);
            }
            weatherResult.set(out);
        }).start();
    }

    public String weatherPoll() {
        return weatherResult.getAndSet("");
    }

    public void openNotificationSettings() {
        try {
            startActivity(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, getPackageName()));
        } catch (Exception e) {
            Log.w("SAPP", "no notification settings page", e);
        }
    }

    // ours (#126): the launcher name, or the package name. Surrogates and NULs are dropped:
    // JNI hands Rust modified UTF-8, which would not parse with them.
    public String appLabel(String pkg) {
        try {
            PackageManager pm = getPackageManager();
            String label = pm.getApplicationLabel(pm.getApplicationInfo(pkg, 0)).toString().replaceAll("[\\uD800-\\uDFFF\\u0000]", "").trim();
            return label.isEmpty() ? pkg : label;
        } catch (Exception e) {
            return pkg;
        }
    }

    // #899: the deep-focus allow-list, one package per line, built from this phone's roles and categories:
    // default dialer and SMS app, clock, calculator, camera, and launcher apps filed as maps, audio or productivity.
    public String defaultAllowList() {
        java.util.LinkedHashSet<String> out = new java.util.LinkedHashSet<>();
        try {
            PackageManager pm = getPackageManager();
            android.telecom.TelecomManager tm = (android.telecom.TelecomManager) getSystemService(Context.TELECOM_SERVICE);
            if (tm != null) out.add(tm.getDefaultDialerPackage());
            out.add(android.provider.Telephony.Sms.getDefaultSmsPackage(this));
            Intent[] intents = {
                new Intent(android.provider.AlarmClock.ACTION_SHOW_ALARMS),
                new Intent(android.provider.MediaStore.ACTION_IMAGE_CAPTURE),
                Intent.makeMainSelectorActivity(Intent.ACTION_MAIN, Intent.CATEGORY_APP_CALCULATOR),
            };
            for (Intent i : intents) {
                android.content.pm.ResolveInfo r = pm.resolveActivity(i, PackageManager.MATCH_DEFAULT_ONLY);
                if (r != null && r.activityInfo != null) out.add(r.activityInfo.packageName);
            }
            Intent main = new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER);
            for (android.content.pm.ResolveInfo r : pm.queryIntentActivities(main, 0)) {
                int c = r.activityInfo.applicationInfo.category;
                if (c == android.content.pm.ApplicationInfo.CATEGORY_MAPS || c == android.content.pm.ApplicationInfo.CATEGORY_AUDIO
                        || c == android.content.pm.ApplicationInfo.CATEGORY_PRODUCTIVITY) {
                    out.add(r.activityInfo.packageName);
                }
            }
        } catch (Exception e) {
            Log.w("SAPP", "default allow-list", e);
        }
        out.remove(null);
        out.remove("android");
        return android.text.TextUtils.join("\n", out);
    }

    public void setClipboardText(String text) {
        ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        ClipData clip = ClipData.newPlainText("label", text);
        clipboard.setPrimaryClip(clip);
    }
}

