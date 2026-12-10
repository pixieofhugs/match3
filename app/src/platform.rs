//! Phone calls into MainActivity through miniquad's JNI env; desktop gets stand-ins.
use std::path::PathBuf;

pub fn files_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    return Some(android::files_dir());
    #[cfg(not(target_os = "android"))]
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/starshinesigils"))
}

/// `at` is Unix seconds; replaces any bell already set.
pub fn schedule_bell(at: u64) {
    #[cfg(target_os = "android")]
    android::schedule_bell(at as i64 * 1000);
    #[cfg(not(target_os = "android"))]
    eprintln!("bell set for {at}");
}

pub fn cancel_bell() {
    #[cfg(target_os = "android")]
    android::cancel_bell();
    #[cfg(not(target_os = "android"))]
    eprintln!("bell cancelled");
}

/// A buzz of `ms` at `strength` 1..=255. Desktop has no motor.
pub fn vibrate(ms: i64, strength: i32) {
    #[cfg(target_os = "android")]
    android::vibrate(ms, strength);
    #[cfg(not(target_os = "android"))]
    let _ = (ms, strength);
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_utils::*, ACTIVITY};

    pub fn files_dir() -> std::path::PathBuf {
        unsafe {
            let env = attach_jni_env();
            let dir = call_object_method!(env, ACTIVITY, "getFilesDir", "()Ljava/io/File;");
            let path = call_object_method!(env, dir, "getAbsolutePath", "()Ljava/lang/String;");
            get_utf_str!(env, path).into()
        }
    }

    pub fn schedule_bell(at_ms: i64) {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "scheduleBell", "(J)V", at_ms);
        }
    }

    pub fn cancel_bell() {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "cancelBell", "()V");
        }
    }

    pub fn vibrate(ms: i64, strength: i32) {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "vibrate", "(JI)V", ms, strength);
        }
    }
}
