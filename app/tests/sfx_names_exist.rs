//! Guard (#1109): `sfx::play` looks a clip up by name, and a typo only trips a `debug_assert!`, so a release build
//! would go silent. Every literal name (`sfx::play("x")` or `sfx::play(["x", "y"][..])`) must be in sfx.rs's `clips!` list.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{fs, path::Path};

/// The quoted strings in `s`.
fn quoted(s: &str) -> Vec<&str> {
    s.split('"').skip(1).step_by(2).collect()
}

#[test]
fn every_sfx_play_name_is_a_clip() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let sfx = fs::read_to_string(src.join("sfx.rs")).unwrap();
    let list = &sfx[sfx.find("clips!(").unwrap()..];
    let clips = quoted(&list[..list.find(");").unwrap()]);
    let mut files = vec![];
    rs_files(&src, &mut files);
    let (mut bad, mut seen) = (vec![], 0);
    for f in &files {
        for call in fs::read_to_string(f).unwrap().split("sfx::play(").skip(1) {
            let arg = if let Some(rest) = call.strip_prefix('"') {
                &call[..rest.find('"').unwrap() + 2]
            } else if call.starts_with('[') {
                &call[..call.find(']').unwrap()]
            } else {
                continue; // a name built at run time (format!, a variable)
            };
            for n in quoted(arg) {
                seen += 1;
                if !clips.contains(&n) {
                    bad.push(format!("{}: sfx::play({n:?})", f.display()));
                }
            }
        }
    }
    assert!(seen > 20, "found only {seen} sfx names; the scan is broken");
    assert!(bad.is_empty(), "these names are not in sfx.rs's clips! list:\n{}", bad.join("\n"));
}
