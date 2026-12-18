//! Guard (#1071): every `#[test]` in an app/src file with a `Local` static starts by taking `ui::local::serial()`, since tests share every `Local`.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{fs, path::Path};

const LOCK: &str = "let _serial = crate::ui::local::serial();";
/// The one test that touches no `Local`: it only reads source files.
const ALLOWED: (&str, &str) = ("ui/local.rs", "few_thread_locals");

#[test]
fn every_test_holds_the_serial_lock() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut hits = vec![];
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        let text = fs::read_to_string(f).unwrap();
        // a file with no `Local` static has nothing its tests could race on (#1699)
        if !text.lines().any(|l| l.trim_start().trim_start_matches("pub ").starts_with("static ") && l.contains(": Local<")) {
            continue;
        }
        let lines: Vec<&str> = text.lines().collect();
        for (i, _) in lines.iter().enumerate().filter(|(_, l)| l.trim() == "#[test]") {
            let mut rest = lines[i + 1..].iter().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with("#["));
            let head = rest.next().unwrap_or("");
            if name == ALLOWED.0 && head.contains(ALLOWED.1) {
                continue;
            }
            if rest.next() != Some(LOCK) {
                hits.push(format!("{name}:{} {head}", i + 1));
            }
        }
    }
    assert!(hits.is_empty(), "start each of these tests with `{LOCK}`:\n{}", hits.join("\n"));
}
