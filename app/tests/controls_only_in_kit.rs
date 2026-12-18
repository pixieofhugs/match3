//! Guard (#403, #594): buttons and headers come from `ui/control.rs`, so a back button, a pill or a title looks and
//! answers the same on every screen. Outside the kit the old hand-made pieces may not come back at all, and raw tap
//! rects (`tapped(`, `blocked(`, `round_hit(`) may not grow: `raw_taps.allow` holds each file's count today, as
//! "file count" lines, and may only shrink.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

/// Hand copies the kit replaced, and the header's title and back icon: none of these outside the kit.
const GONE: [&str; 13] =
    ["Style::ScreenTitle", "Icon::Back", "mix(PINK_HI", "corner_btn", "pill_button", "go_pill", "ribbon_btn", "Ribbon::new", "ribbon_lit", "locket_btn", "gem_locket", "sound_charm", "icon_btn"];
/// The kit, and the icon set and text kit that define `Icon::Back` and `Style::ScreenTitle`.
const EXEMPT: [&str; 3] = ["ui/control.rs", "ui/icon.rs", "ui/text.rs"];

/// Raw tap rects in `text`: `tapped(` (not a `.tapped(` method), a bare `blocked(` and `round_hit(`.
fn raw_taps(text: &str) -> usize {
    let bare = |word: &str| text.match_indices(word).filter(|&(i, _)| !text[..i].ends_with(|c: char| c == '.' || c == '_' || c.is_alphanumeric()) && (!text[..i].ends_with("::") || text[..i].ends_with("control::"))).count();
    bare("tapped(") + bare("blocked(") + bare("round_hit(") + bare("hotspot(")
}

#[test]
fn controls_stay_in_the_kit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let (mut gone, mut found) = (vec![], BTreeMap::new());
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        if EXEMPT.contains(&name.as_str()) {
            continue;
        }
        let text = fs::read_to_string(f).unwrap();
        for (n, line) in text.lines().enumerate() {
            if let Some(g) = GONE.iter().find(|g| line.contains(*g)) {
                gone.push(format!("{name}:{} {g}", n + 1));
            }
        }
        let n = raw_taps(&text);
        if n > 0 && (name == "main.rs" || name == "play.rs" || name.starts_with("screens/")) {
            found.insert(name, n);
        }
    }
    assert!(gone.is_empty(), "use ui/control.rs (header, RoundButton, Pill, Plate, Locket, Toggle), not:\n{}", gone.join("\n"));
    let allow: BTreeMap<String, usize> = fs::read_to_string(root.join("tests/raw_taps.allow"))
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
    assert!(grew.is_empty(), "draw a control from ui/control.rs, not a new raw tap rect:\n{}", grew.join("\n"));
    assert!(shrank.is_empty(), "fewer raw taps now, so lower app/tests/raw_taps.allow to:\n{}", shrank.join("\n"));
}

#[test]
fn raw_taps_skip_methods_and_longer_names() {
    assert_eq!(raw_taps("tapped(r) || shelf.tapped(r) || x.blocked(w) || blocked(r, w) || round_hit(c, r) || is_tapped(r) || hotspot(r) || wander::blocked(l, g, 0, 1) || control::tapped(r)"), 5);
}
