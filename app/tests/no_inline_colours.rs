//! Guard (#329): colour literals live in `ui/theme.rs` and the art modules, nowhere else.
//! `inline_colours.allow` lists the sites still waiting to move, as "file literal" lines; it may only shrink.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

const EXEMPT: [&str; 6] = ["ui/theme.rs", "jewel.rs", "blockers.rs", "plants.rs", "bumbleina.rs", "effects.rs"];

/// Each `hex(0x…)`, `Color::new(…)`, `Color::from_rgba(…)`, `color_u8!(…)` or `Color { r: … }` literal (any spacing) in `src`,
/// as its text up to the closing bracket, whitespace squeezed. Brackets count `{}` too, so struct literals end at `}`.
fn sites(src: &str) -> Vec<String> {
    let starts = src
        .match_indices("hex(0x")
        .chain(src.match_indices("Color::new("))
        .chain(src.match_indices("Color::from_rgba("))
        .chain(src.match_indices("color_u8!("))
        .chain(src.match_indices("Color {").chain(src.match_indices("Color{")).filter(|&(i, m)| src[i + m.len()..].trim_start().starts_with("r:")));
    let mut out: Vec<(usize, String)> = starts
        .map(|(i, _)| {
            let mut depth = 0;
            let end = src[i..]
                .char_indices()
                .find(|&(_, c)| {
                    depth += matches!(c, '(' | '{') as i32 - matches!(c, ')' | '}') as i32;
                    matches!(c, ')' | '}') && depth == 0
                })
                .map_or(src.len(), |(j, _)| i + j + 1);
            (i, src[i..end].split_whitespace().collect::<Vec<_>>().join(" "))
        })
        .collect();
    out.sort();
    out.into_iter().map(|(_, s)| s).collect()
}

/// How often each "file literal" appears.
fn tally<I: IntoIterator<Item = String>>(lines: I) -> BTreeMap<String, usize> {
    let mut t = BTreeMap::new();
    for l in lines {
        *t.entry(l).or_insert(0) += 1;
    }
    t
}

#[test]
fn colour_literals_live_in_the_theme() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut found = vec![];
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        if !EXEMPT.contains(&name.as_str()) {
            found.extend(sites(&fs::read_to_string(f).unwrap()).into_iter().map(|s| format!("{name} {s}")));
        }
    }
    let allow = fs::read_to_string(root.join("tests/inline_colours.allow")).unwrap();
    let (found, allow) = (tally(found), tally(allow.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(String::from)));
    let new: Vec<_> = found.iter().filter(|(k, n)| allow.get(*k).is_none_or(|a| a < n)).map(|(k, _)| k.as_str()).collect();
    let gone: Vec<_> = allow.iter().filter(|(k, n)| found.get(*k).is_none_or(|f| f < n)).map(|(k, _)| k.as_str()).collect();
    assert!(new.is_empty(), "name these in app/src/ui/theme.rs:\n{}", new.join("\n"));
    assert!(gone.is_empty(), "these moved, so take them off app/tests/inline_colours.allow:\n{}", gone.join("\n"));
}

#[test]
fn a_site_runs_to_its_closing_bracket() {
    let src = "a(hex(0xffffff)); b(Color::new(0.1, 0.2,\n   0.3, f(x)));";
    assert_eq!(sites(src), ["hex(0xffffff)", "Color::new(0.1, 0.2, 0.3, f(x))"]);
    assert_eq!(sites("c(Color::from_rgba(1, 2, 3, 4));"), ["Color::from_rgba(1, 2, 3, 4)"]);
    assert_eq!(sites("d(color_u8!(1, 2, 3));"), ["color_u8!(1, 2, 3)"]);
    assert_eq!(sites("e(Color { r: 0.1, g: f(x), b: 0.3, a: 1.0 });"), ["Color { r: 0.1, g: f(x), b: 0.3, a: 1.0 }"]);
    assert_eq!(sites("f(Color {\n    r: 0.1, g: 0.2, b: 0.3, a: 1.0,\n});"), ["Color { r: 0.1, g: 0.2, b: 0.3, a: 1.0, }"]);
    assert_eq!(sites("g(Color{r: 1.0, g: 0.0, b: 0.0, a: 1.0}); fn h() -> Color { Color::BLACK }"), ["Color{r: 1.0, g: 0.0, b: 0.0, a: 1.0}"]);
    assert_eq!(tally(["a".to_string(), "a".to_string()])["a"], 2);
}
