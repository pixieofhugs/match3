//! The focus-done screen leaves the minutes to Stats and Main's dawn (#597, #845).
use std::{fs, path::Path};

fn src(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name)).unwrap()
}

#[test]
fn the_focus_done_screen_leaves_the_minutes_elsewhere() {
    let done = src("screens/focus_done.rs");
    assert!(!done.contains(concat!("stop_nudge", "::figures")), "the minutes live on Stats and Main's dawn (#597, #845)");
}
