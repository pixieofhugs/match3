//! Guard (#1071): every `#[test]` in an app/src file with a `Local` static starts by taking `ui::local::serial()`, since tests share every `Local`.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{fs, path::Path};

const LOCK: &str = "let _serial = crate::ui::local::serial();";

#[test]
fn every_test_holds_the_serial_lock() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut hits = vec![];
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        let text = fs::read_to_string(f).unwrap();
        // exempt files with no `Local` static of their own (#1699); a test there that calls into another file's Locals still takes the lock by hand
        if !text.lines().any(|l| l.contains(": Local<") && l.trim_start().split_once("static ").is_some_and(|(vis, _)| vis.is_empty() || vis.starts_with("pub"))) {
            continue;
        }
        let lines: Vec<&str> = text.lines().collect();
        for (i, _) in lines.iter().enumerate().filter(|(_, l)| l.trim() == "#[test]") {
            let mut rest = lines[i + 1..].iter().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with("#["));
            let head = rest.next().unwrap_or("");
            if rest.next() != Some(LOCK) {
                hits.push(format!("{name}:{} {head}", i + 1));
            }
        }
    }
    assert!(hits.is_empty(), "start each of these tests with `{LOCK}`:\n{}", hits.join("\n"));
}
