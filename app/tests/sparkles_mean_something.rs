//! Guard (#601): a sparkle means magic is happening, something was just earned, or you are here.
//! In `screens/`, `ui/`, `main.rs` and `play.rs`, `sparkle(`/`twinkle(`/`sparkle_keep(` calls may not grow: `sparkles.allow` holds each file's count today,
//! as "file count" lines, and may only shrink.
//! The starshine shard (`icon::shard`) is a different shape, solid gold, and means "starshine" only; it never stands in for a sparkle.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

const CALLS: [&str; 3] = ["sparkle(", "twinkle(", "sparkle_keep("];

#[test]
fn sparkles_mean_something() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    for dir in ["screens", "ui"] {
        rs_files(&src.join(dir), &mut files);
    }
    files.extend(["main.rs", "play.rs"].map(|f| src.join(f)));
    let mut found = BTreeMap::new();
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        let text = fs::read_to_string(f).unwrap();
        let n: usize = CALLS.iter().map(|s| text.matches(s).count()).sum();
        if n > 0 {
            found.insert(name, n);
        }
    }
    let allow: BTreeMap<String, usize> = fs::read_to_string(root.join("tests/sparkles.allow"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (f, n) = l.rsplit_once(' ').expect("\"file count\"");
            (f.to_string(), n.parse().expect("a count"))
        })
        .collect();
    let grew: Vec<_> = found.iter().filter(|(f, n)| allow.get(*f).is_none_or(|a| a < n)).map(|(f, n)| format!("{f} {n}")).collect();
    let shrank: Vec<_> = allow.iter().filter(|(f, a)| found.get(*f).is_none_or(|n| n < a)).map(|(f, _)| format!("{f} {}", found.get(f).unwrap_or(&0))).collect();
    assert!(grew.is_empty(), "a sparkle means magic, an earning or \"you are here\" (#601); these files gained one:\n{}", grew.join("\n"));
    assert!(shrank.is_empty(), "fewer sparkles now, so lower app/tests/sparkles.allow to:\n{}", shrank.join("\n"));
}
