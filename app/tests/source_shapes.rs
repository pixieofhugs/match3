//! The focus-done screen leaves the stop-nudge footer to Main (#597, #845).
use std::{fs, path::Path};

fn src(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name)).unwrap()
}

#[test]
fn the_focus_done_footer_lives_on_main() {
    let done = src("screens/focus_done.rs");
    assert!(!done.contains(concat!("stop_nudge", "::figures")), "the footer lives on Main (#597, #845)");
}
