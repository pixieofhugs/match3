//! Guard (#402): icons are drawn by `ui/icon.rs`, so a close, tick, chevron or moon looks the same on every screen.
//! Outside the kit and the art modules, `draw_circle`/`draw_line` calls may not grow: `icon_shapes.allow` holds each
//! file's count today, as "file count" lines, and may only shrink.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{collections::BTreeMap, fs, path::Path};

const SHAPES: [&str; 3] = ["draw_circle(", "draw_circle_lines(", "draw_line("];
/// The kits (`ui/icon.rs`, `ui/light.rs` and `ui/cast.rs` for drawing in light, `ui/plant_fx.rs` for planting, and `ui/control.rs` and `ui/state.rs` for the controls' own shapes), the art modules, and `stage.rs` (it defines the layer's `draw_line`).
const EXEMPT: [&str; 12] = ["ui/icon.rs", "ui/light.rs", "ui/cast.rs", "ui/plant_fx.rs", "ui/control.rs", "ui/state.rs", "jewel.rs", "blockers.rs", "plants.rs", "bumbleina.rs", "effects.rs", "stage.rs"];

#[test]
fn icon_shapes_stay_in_the_kit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut found = BTreeMap::new();
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        let text = fs::read_to_string(f).unwrap();
        let n: usize = SHAPES.iter().map(|s| text.matches(s).count()).sum();
        if !EXEMPT.contains(&name.as_str()) && n > 0 {
            found.insert(name, n);
        }
    }
    let allow: BTreeMap<String, usize> = fs::read_to_string(root.join("tests/icon_shapes.allow"))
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
    assert!(grew.is_empty(), "draw icons with ui::icon::draw, not new draw_circle/draw_line calls:\n{}", grew.join("\n"));
    assert!(shrank.is_empty(), "fewer shapes now, so lower app/tests/icon_shapes.allow to:\n{}", shrank.join("\n"));
}
