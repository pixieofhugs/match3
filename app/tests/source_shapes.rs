//! Guards on how two files are written, not what they do: main.rs's `TRACK_NAMES` lists the `TRACKS` files in order, and
//! the focus-done screen leaves the stop-nudge footer to Main (#597, #845).
use std::{fs, path::Path};

fn src(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name)).unwrap()
}

#[test]
fn track_names_match_tracks() {
    let main = src("main.rs");
    let files: Vec<&str> = main.lines().filter_map(|l| l.strip_prefix("    include_bytes!(\"../audio/")).collect();
    let names = main.split("const TRACK_NAMES").nth(1).unwrap().split("];").next().unwrap();
    let names: Vec<&str> = names.split('"').skip(1).step_by(2).collect();
    assert_eq!(names.len(), files.len());
    for (i, n) in names.iter().enumerate() {
        assert_eq!(files[i], format!("{n}.ogg\"),"), "slot {i}");
    }
}

#[test]
fn the_focus_done_footer_lives_on_main() {
    let done = src("screens/focus_done.rs");
    assert!(!done.contains(concat!("stop_nudge", "::figures")), "the footer lives on Main (#597, #845)");
}
