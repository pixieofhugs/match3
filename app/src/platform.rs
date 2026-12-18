//! Phone calls into MainActivity through miniquad's JNI env; desktop gets stand-ins.
use crate::dev::dev;
use macroquad::time::get_time;
use crate::ui::local::Local;
use std::path::PathBuf;

pub fn files_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    return android::files_dir();
    #[cfg(not(target_os = "android"))]
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/starshinesigils"))
}

/// `at` is Unix seconds; replaces that bell (the focus's end, or the break's end when `brk`) if already set.
pub fn schedule_bell(at: u64, brk: bool) {
    #[cfg(target_os = "android")]
    android::schedule_bell(at as i64 * 1000, brk as i32);
    #[cfg(not(target_os = "android"))]
    eprintln!("bell (break: {brk}) set for {at}");
}

pub fn cancel_bell(brk: bool) {
    #[cfg(target_os = "android")]
    android::cancel_bell(brk as i32);
    #[cfg(not(target_os = "android"))]
    eprintln!("bell (break: {brk}) cancelled");
}

/// A buzz of `ms` at `strength` 1..=255. Desktop has no motor.
pub fn vibrate(ms: i64, strength: i32) {
    #[cfg(target_os = "android")]
    android::vibrate(ms, strength);
    #[cfg(not(target_os = "android"))]
    let _ = (ms, strength);
}

/// Named buzzes as (ms, strength); tune a feel by editing its line. Pixel motors vary: tune on the phone.
#[derive(Clone, Copy)]
pub enum Buzz {
    Swap,
    Invalid,
    Pick,
    Star,
    LongPress,
    Win,
    Blast,
    Fire,
    /// One heart of a pet (#1250): the lightest tick there is.
    Pet,
    /// The focus or break running out (#903): three soft pulses, see `bell_due`.
    Bell,
}

impl Buzz {
    fn pattern(self) -> (i64, i32) {
        match self {
            Buzz::Swap => (8, 40),
            Buzz::Invalid => (6, 30), // fired twice: now, and as the bounce lands
            Buzz::Pick => (10, 50),
            Buzz::Star => (25, 110),
            Buzz::LongPress => (10, 50),
            Buzz::Win => (40, 140),
            Buzz::Blast => (60, 255),
            Buzz::Fire => (12, 80),
            Buzz::Pet => (5, 25),
            Buzz::Bell => (120, 70),
        }
    }
}

/// Buzz `b` when `on` (the buzz toggle, `save.sounds[2]`); call it on the frame of its visible or audible cue.
pub fn buzz(on: bool, b: Buzz) {
    if on && matches!(b, Buzz::Bell) {
        BELL.set(Some((get_time(), 0)));
    } else if on {
        let (ms, strength) = b.pattern();
        vibrate(ms, strength);
    }
}

/// The bell in progress: when it began and how many pulses have fired.
static BELL: Local<Option<(f64, u8)>> = Local::new(None);

/// Whether the bell's next pulse is due `t` seconds in: three, one every 320 ms (120 ms on, 200 off).
pub fn bell_due(t: f64, fired: u8) -> bool {
    fired < 3 && t >= f64::from(fired) * 0.32
}

/// Fires the bell's pulses as they fall due; call once a frame.
pub fn bell_tick(now: f64) {
    if let Some((start, fired)) = BELL.get() {
        if bell_due(now - start, fired) {
            let (ms, strength) = Buzz::Bell.pattern();
            vibrate(ms, strength);
            BELL.set(Some((start, fired + 1)).filter(|b| b.1 < 3));
        }
    }
}

/// The accelerometer's z in m/s^2 (about -9.8 face down, +9.8 face up), or None without a reading. Desktop never has one.
pub fn accel_z() -> Option<f32> {
    #[cfg(target_os = "android")]
    return android::accel_z();
    #[cfg(not(target_os = "android"))]
    None
}

/// Whether the screen is on (true on desktop): a sleeping screen is never "on the phone" (#1639).
pub fn screen_interactive() -> bool {
    #[cfg(target_os = "android")]
    return android::screen_interactive();
    #[cfg(not(target_os = "android"))]
    true
}

/// Stops the accelerometer `accel_z` started.
pub fn accel_stop() {
    #[cfg(target_os = "android")]
    android::accel_stop();
}

/// Face-down focus (#620): z below this for `HOLD` seconds counts as face down.
const FACE_DOWN_Z: f32 = -8.0;
const HOLD: f64 = 1.5;

/// The debounce: when z first went below the line, and whether the sensor is on.
#[derive(Default)]
pub struct FaceDown {
    since: Option<f64>,
    /// When z went below the line, touch or not: `missed` reads it (#1030).
    low: Option<f64>,
    live: bool,
}

impl FaceDown {
    /// Reads the sensor while `on` (and turns it off otherwise); true once face down for `HOLD`, see `update`.
    pub fn poll(&mut self, on: bool, moved: bool, now: f64) -> bool {
        if !on {
            self.stop();
            return false;
        }
        self.live = true;
        self.update(accel_z(), moved, now)
    }

    /// Turns the sensor off and starts the hold over; cheap to call every frame.
    pub fn stop(&mut self) {
        if self.live {
            accel_stop();
        }
        *self = Self::default();
    }

    /// True once `z` has stayed below the line for `HOLD` seconds with no touch `moved` (a scroll or a tap: a phone
    /// held over your face in bed also reads face down, #726; a still contact, fabric on the glass, doesn't count).
    /// Anything else, or no reading, starts it over.
    pub fn update(&mut self, z: Option<f32>, moved: bool, now: f64) -> bool {
        let low = z.filter(|&z| z < FACE_DOWN_Z);
        self.low = low.and(Some(self.low.unwrap_or(now)));
        match low.filter(|_| !moved) {
            Some(_) => now - *self.since.get_or_insert(now) >= HOLD,
            None => {
                self.since = None;
                false
            }
        }
    }

    /// z has been below the line for `HOLD` seconds yet `update` still says no: a touch kept resetting it (#1030).
    pub fn missed(&self, now: f64) -> bool {
        self.since.is_none() && self.low.is_some_and(|l| now - l >= HOLD)
    }
}

/// Which apps were in front between two Unix ms, as `wander::spans` reads it. Desktop (and the phone
/// without usage access) has no log, so every minute pays.
pub fn foreground_log(from: u64, to: u64) -> String {
    #[cfg(target_os = "android")]
    return android::foreground_log(from as i64, to as i64);
    #[cfg(not(target_os = "android"))]
    {
        let _ = (from, to);
        String::new()
    }
}

/// How earlier processes ended since the last call, one `<reason> <status> <ms>` line each (#1047); empty on desktop.
pub fn new_exits() -> String {
    #[cfg(target_os = "android")]
    return android::new_exits();
    #[cfg(not(target_os = "android"))]
    String::new()
}

/// When the phone's screen went on and off between two Unix ms, as `focus::screen_on` reads it; None when unknown.
/// Desktop has no screen signal, so a minimized window's break counts as rest.
pub fn screen_log(from: u64, to: u64) -> Option<String> {
    #[cfg(target_os = "android")]
    return android::screen_log(from as i64, to as i64);
    #[cfg(not(target_os = "android"))]
    {
        let _ = (from, to);
        None
    }
}

/// Desktop counts as granted: there's nothing to ask for (SIGILS_NO_ACCESS set says not, to shoot the card).
pub fn has_usage_access() -> bool {
    #[cfg(target_os = "android")]
    return android::has_usage_access();
    #[cfg(not(target_os = "android"))]
    dev().no_access.is_none()
}

pub fn open_usage_settings() {
    #[cfg(target_os = "android")]
    android::open_usage_settings();
    #[cfg(not(target_os = "android"))]
    eprintln!("usage settings opened");
}

/// Whether the focus bell can ring. Desktop counts as allowed.
pub fn notifications_allowed() -> bool {
    #[cfg(target_os = "android")]
    return android::notifications_allowed();
    #[cfg(not(target_os = "android"))]
    true
}

/// Whether Android has a missing bell permission that Begin can request.
pub fn bell_permissions_missing() -> bool {
    #[cfg(target_os = "android")]
    return android::bell_permissions_missing();
    #[cfg(not(target_os = "android"))]
    { crate::store::test_bank().is_some() && dev().no_bell.is_some() }
}

pub fn request_bell_permissions() {
    #[cfg(target_os = "android")]
    android::request_bell_permissions();
}

/// Both system screens have returned, even if permission was declined.
pub fn bell_permissions_returned() -> bool {
    #[cfg(target_os = "android")]
    return android::bell_permissions_returned();
    #[cfg(not(target_os = "android"))]
    true
}

/// The app is in front and a bell permission screen is still owed (#1457); not while paused under a system dialog.
pub fn bell_pending() -> bool {
    #[cfg(target_os = "android")]
    return android::bell_pending();
    #[cfg(not(target_os = "android"))]
    false
}

/// Coarse location is granted (#1473). Desktop has none to give: it always "has" the fake forecast.
pub fn location_granted() -> bool {
    #[cfg(target_os = "android")]
    return android::location_granted();
    #[cfg(not(target_os = "android"))]
    return FAKE_LOCATION.get() != Some(false);
}

/// The OS location prompt is up.
pub fn location_asking() -> bool {
    #[cfg(target_os = "android")]
    return android::location_asking();
    #[cfg(not(target_os = "android"))]
    return FAKE_ASKING.get();
}

/// Test fakes: `Some(false)` is a refusal. Desktop otherwise always grants.
#[cfg(not(target_os = "android"))]
pub(crate) static FAKE_LOCATION: Local<Option<bool>> = Local::new(None);
#[cfg(not(target_os = "android"))]
pub(crate) static FAKE_ASKING: Local<bool> = Local::new(false);

pub fn request_location() {
    #[cfg(target_os = "android")]
    android::request_location();
}

/// Starts today's forecast off the main thread; `weather_poll` hands it back. Desktop never goes online: the
/// `SIGILS_WEATHER` env var (`nice` or `rain`) stands in, else the fetch fails quietly.
pub fn weather_fetch() {
    #[cfg(target_os = "android")]
    android::weather_fetch();
    #[cfg(not(target_os = "android"))]
    FAKE_WEATHER.with_borrow_mut(|w| *w = Some(match dev().weather.as_deref() {
        Some("nice") => "21.0,0.0".into(),
        Some("rain") => "14.0,6.0".into(),
        _ => "none".to_string(),
    }));
}

/// The forecast once it is in: "high,rain_mm", or "none" when it failed.
pub fn weather_poll() -> Option<String> {
    #[cfg(target_os = "android")]
    return android::weather_poll();
    #[cfg(not(target_os = "android"))]
    FAKE_WEATHER.with_borrow_mut(Option::take)
}

#[cfg(not(target_os = "android"))]
static FAKE_WEATHER: Local<Option<String>> = Local::new(None);

pub fn open_notification_settings() {
    #[cfg(target_os = "android")]
    android::open_notification_settings();
    #[cfg(not(target_os = "android"))]
    eprintln!("notification settings opened");
}

/// The app's name as the launcher shows it; the package name when there isn't one.
pub fn app_label(pkg: &str) -> String {
    #[cfg(target_os = "android")]
    return android::app_label(pkg);
    #[cfg(not(target_os = "android"))]
    pkg.to_string()
}

/// The deep-focus allow-list a new phone starts with (#899): its dialer, SMS, clock, calculator, camera,
/// maps, audio and productivity apps. Desktop has no roles, so it gets a small fixed list.
pub fn default_allow() -> Vec<String> {
    #[cfg(target_os = "android")]
    return android::default_allow();
    #[cfg(not(target_os = "android"))]
    ["com.google.android.dialer", "com.google.android.apps.messaging", "com.google.android.deskclock", "com.google.android.apps.maps"].map(String::from).to_vec()
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_utils::*, ndk_sys::JNIEnv, ACTIVITY};

    /// Runs `$body` with a JNI env inside a local-reference frame: miniquad's `call_*_method!` leak a class ref per call, and the game thread stays attached, so popping the frame frees those and every returned object.
    /// Any Java exception left pending is cleared, else the next JNI call aborts the process (#77).
    macro_rules! framed {
        ($env:ident, $body:block) => {
            unsafe {
                let $env = attach_jni_env();
                ((**$env).PushLocalFrame.unwrap())($env, 16);
                let r = $body;
                threw($env);
                ((**$env).PopLocalFrame.unwrap())($env, std::ptr::null_mut());
                r
            }
        };
    }

    unsafe fn threw(env: *mut JNIEnv) -> bool {
        let pending = ((**env).ExceptionCheck.unwrap())(env) != 0;
        if pending {
            ((**env).ExceptionClear.unwrap())(env);
        }
        pending
    }

    pub fn files_dir() -> Option<std::path::PathBuf> {
        framed!(env, {
            let dir = call_object_method!(env, ACTIVITY, "getFilesDir", "()Ljava/io/File;");
            if threw(env) || dir.is_null() {
                None
            } else {
                let path = call_object_method!(env, dir, "getAbsolutePath", "()Ljava/lang/String;");
                (!threw(env) && !path.is_null()).then(|| get_utf_str!(env, path).into())
            }
        })
    }

    pub fn schedule_bell(at_ms: i64, which: i32) {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "scheduleBell", "(JI)V", at_ms, which);
        })
    }

    pub fn cancel_bell(which: i32) {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "cancelBell", "(I)V", which);
        })
    }

    pub fn vibrate(ms: i64, strength: i32) {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "vibrate", "(JI)V", ms, strength);
        })
    }

    pub fn accel_z() -> Option<f32> {
        let cm = framed!(env, { call_int_method!(env, ACTIVITY, "accelZ", "()I") });
        (cm != i32::MIN).then(|| cm as f32 / 100.0)
    }

    pub fn screen_interactive() -> bool {
        framed!(env, { call_bool_method!(env, ACTIVITY, "isInteractive", "()Z") != 0 })
    }

    pub fn accel_stop() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "accelStop", "()V");
        })
    }

    pub fn foreground_log(from: i64, to: i64) -> String {
        framed!(env, {
            let log = call_object_method!(env, ACTIVITY, "foregroundLog", "(JJ)Ljava/lang/String;", from, to);
            if threw(env) || log.is_null() {
                String::new()
            } else {
                get_utf_str!(env, log)
            }
        })
    }

    pub fn new_exits() -> String {
        framed!(env, {
            let log = call_object_method!(env, ACTIVITY, "newExits", "()Ljava/lang/String;");
            if threw(env) || log.is_null() {
                String::new()
            } else {
                get_utf_str!(env, log)
            }
        })
    }

    pub fn screen_log(from: i64, to: i64) -> Option<String> {
        framed!(env, {
            let log = call_object_method!(env, ACTIVITY, "screenLog", "(JJ)Ljava/lang/String;", from, to);
            (!threw(env) && !log.is_null()).then(|| get_utf_str!(env, log))
        })
    }

    pub fn has_usage_access() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "hasUsageAccess", "()Z") != 0
        })
    }

    pub fn open_usage_settings() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "openUsageSettings", "()V");
        })
    }

    pub fn notifications_allowed() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "notificationsAllowed", "()Z") != 0
        })
    }

    pub fn bell_permissions_missing() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "bellPermissionsMissing", "()Z") != 0
        })
    }

    pub fn request_bell_permissions() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "requestBellPermissions", "()V");
        })
    }

    pub fn bell_permissions_returned() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "bellPermissionsReturned", "()Z") != 0
        })
    }

    pub fn bell_pending() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "bellPending", "()Z") != 0
        })
    }

    pub fn location_granted() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "locationGranted", "()Z") != 0
        })
    }

    pub fn location_asking() -> bool {
        framed!(env, {
            call_bool_method!(env, ACTIVITY, "locationAsking", "()Z") != 0
        })
    }

    pub fn request_location() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "requestLocation", "()V");
        })
    }

    pub fn weather_fetch() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "weatherFetch", "()V");
        })
    }

    pub fn weather_poll() -> Option<String> {
        framed!(env, {
            let r = call_object_method!(env, ACTIVITY, "weatherPoll", "()Ljava/lang/String;");
            (!threw(env) && !r.is_null()).then(|| get_utf_str!(env, r)).filter(|s| !s.is_empty())
        })
    }

    pub fn open_notification_settings() {
        framed!(env, {
            call_void_method!(env, ACTIVITY, "openNotificationSettings", "()V");
        })
    }

    pub fn default_allow() -> Vec<String> {
        framed!(env, {
            let list = call_object_method!(env, ACTIVITY, "defaultAllowList", "()Ljava/lang/String;");
            if threw(env) || list.is_null() {
                vec![]
            } else {
                get_utf_str!(env, list).lines().filter(|l| !l.is_empty()).map(String::from).collect()
            }
        })
    }

    pub fn app_label(pkg: &str) -> String {
        framed!(env, {
            let s = std::ffi::CString::new(pkg).unwrap_or_default();
            let jpkg = ((**env).NewStringUTF.unwrap())(env, s.as_ptr());
            let label = call_object_method!(env, ACTIVITY, "appLabel", "(Ljava/lang/String;)Ljava/lang/String;", jpkg);
            ((**env).DeleteLocalRef.unwrap())(env, jpkg);
            // UTF-16, not get_utf_str!: that unwraps JNI's modified UTF-8, which panics on an emoji
            let len = ((**env).GetStringLength.unwrap())(env, label) as usize;
            let chars = ((**env).GetStringChars.unwrap())(env, label, std::ptr::null_mut());
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(chars, len));
            ((**env).ReleaseStringChars.unwrap())(env, label, chars);
            name
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bell_is_three_pulses_320_ms_apart() {
        let _serial = crate::ui::local::serial();
        assert!(bell_due(0.0, 0) && !bell_due(0.0, 1));
        assert!(!bell_due(0.31, 1) && bell_due(0.32, 1));
        assert!(!bell_due(0.63, 2) && bell_due(0.64, 2));
        assert!(!bell_due(5.0, 3), "no fourth");
    }

    #[test]
    fn face_down_needs_a_steady_one_and_a_half_seconds() {
        let _serial = crate::ui::local::serial();
        let mut f = FaceDown::default();
        assert!(!f.update(Some(-9.5), false, 10.0));
        assert!(!f.update(Some(-9.5), false, 11.4));
        assert!(f.update(Some(-9.5), false, 11.5));
        assert!(!f.update(Some(-3.0), false, 12.0), "lifting resets");
        assert!(!f.update(Some(-9.5), false, 12.1), "and the clock starts over");
        assert!(!f.update(None, false, 13.9));
        assert!(!f.update(Some(-9.5), false, 14.0), "no reading resets too");
        assert!(!f.update(Some(-7.9), false, 20.0), "face up enough is not down");
        assert!(!f.update(Some(-9.5), false, 30.0));
        assert!(!f.update(Some(-9.5), true, 30.1), "a moving touch (or a tap) resets");
        assert!(!f.update(Some(-9.5), false, 31.6), "so the hold restarts at 31.6 at the earliest");
        assert!(f.update(Some(-9.5), false, 33.1));
    }

    #[test]
    fn a_still_touch_is_face_down_and_a_moving_one_is_not() {
        let _serial = crate::ui::local::serial();
        let mut f = FaceDown::default();
        assert!(!f.update(Some(-9.5), false, 10.0), "fabric on the glass: no drift");
        assert!(f.update(Some(-9.5), false, 11.5));
        let mut g = FaceDown::default();
        for t in 0..20 {
            assert!(!g.update(Some(-9.5), true, 10.0 + t as f64 * 0.1), "a scroll over your face never counts");
        }
        assert!(g.missed(12.0), "but the log says a touch kept it from counting");
        assert!(!f.missed(11.5), "a hold that counted isn't a miss");
    }

    #[test]
    fn face_down_restarts_after_a_gap_frame() {
        let _serial = crate::ui::local::serial();
        let mut f = FaceDown::default();
        assert!(!f.update(Some(-9.5), false, 10.0));
        assert!(!f.update(None, false, 10.5), "the gap: no reading");
        assert!(!f.update(Some(-9.5), false, 11.6), "1.6 s after the first reading, but the gap reset it");
        f.stop();
        assert!(!f.update(Some(-9.5), false, 20.0), "stop (leaving FocusSetup) starts it over too");
    }
}
