//! Guard (#405): Bumbleina speaks one way, the cloud in `ui/voice.rs`. Outside it (and `ui/text.rs`, which defines the
//! style), `Style::Speech` text may not grow: `speech.allow` holds each file's count today, as "file count" lines, and
//! may only shrink. Her lines go through `cloud`, `speak` or `why_not`; the font's other uses (names, handwriting) stay.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

const EXEMPT: [&str; 2] = ["ui/voice.rs", "ui/text.rs"];

#[test]
fn speech_only_in_voice() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut found = BTreeMap::new();
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        let n = fs::read_to_string(f).unwrap().matches("Style::Speech").count();
        if n > 0 && !EXEMPT.contains(&name.as_str()) {
            found.insert(name, n);
        }
    }
    let allow: BTreeMap<String, usize> = fs::read_to_string(root.join("tests/speech.allow"))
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
    assert!(grew.is_empty(), "Bumbleina speaks in her cloud (ui/voice.rs, #405); these files gained Style::Speech text:\n{}", grew.join("\n"));
    assert!(shrank.is_empty(), "less Style::Speech now, so lower app/tests/speech.allow to:\n{}", shrank.join("\n"));
}
