//! Guard (#404): every tap goes through the kit's tap path (`ui/control.rs`: `tap`, `landed`), so it ticks and squashes
//! the same everywhere. Outside the kit nothing sets TICK, and `pressed()` (the raw press) may not spread: the board's
//! swap input and the drags (sweeps, carries, shelves) still read it, and `pressed.allow` holds each file's count today
//! as "file count" lines. It may only shrink.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

/// Bare `pressed()` calls in `text`'s code lines: not `is_key_pressed(`, not `.pressed()`, not in a comment.
fn raw_presses(text: &str) -> usize {
    text.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .map(|l| l.match_indices("pressed()").filter(|&(i, _)| !l[..i].ends_with(|c: char| c == '.' || c == '_' || c.is_alphanumeric())).count())
        .sum()
}

#[test]
fn taps_go_through_the_kit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let (mut ticks, mut found) = (vec![], BTreeMap::new());
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        if name == "ui/control.rs" {
            continue;
        }
        let text = fs::read_to_string(f).unwrap();
        for (n, line) in text.lines().enumerate().filter(|(_, l)| l.contains("TICK.set(true)")) {
            ticks.push(format!("{name}:{} {}", n + 1, line.trim()));
        }
        let n = raw_presses(&text);
        if n > 0 {
            found.insert(name, n);
        }
    }
    assert!(ticks.is_empty(), "set no TICK by hand: tap with control::tapped / blocked / landed:\n{}", ticks.join("\n"));
    let allow: BTreeMap<String, usize> = fs::read_to_string(root.join("tests/pressed.allow"))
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
    assert!(grew.is_empty(), "tap with control::tapped (or a kit control), not a raw pressed():\n{}", grew.join("\n"));
    assert!(shrank.is_empty(), "fewer raw presses now, so lower app/tests/pressed.allow to:\n{}", shrank.join("\n"));
}

#[test]
fn raw_presses_skip_keys_methods_and_comments() {
    assert_eq!(raw_presses("if pressed() && a { crate::pressed() } is_key_pressed() x.pressed() // pressed()\n// pressed()"), 2);
}
