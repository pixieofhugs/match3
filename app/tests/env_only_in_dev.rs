//! Guard (#1105): every `SIGILS_*` knob is read in `dev.rs`, once, and only on a test run.
//! Anywhere else, add the knob to `Dev` and read `dev().knob`.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{fs, path::Path};

const BANNED: [&str; 2] = ["env::var(\"SIGILS_", "env::var_os(\"SIGILS_"];

#[test]
fn sigils_knobs_are_read_in_dev() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut hits = vec![];
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        if name == "dev.rs" {
            continue;
        }
        for (n, line) in fs::read_to_string(f).unwrap().lines().enumerate() {
            if let Some(b) = BANNED.iter().find(|b| line.contains(*b)) {
                hits.push(format!("{name}:{} {b}", n + 1));
            }
        }
    }
    assert!(hits.is_empty(), "read SIGILS_ knobs through dev() (src/dev.rs), not:\n{}", hits.join("\n"));
}
