//! Guard (#401): every string is drawn and measured through `ui/text.rs`, so a face swap is one `FAMILY` line there.
//! Anywhere else, a raw font call or a face name fails this test; use `text`, `text_box`, `measure` and a `Style`.
#[allow(dead_code)] // this guard needs only `rs_files`
mod scan;
use scan::rs_files;
use std::{fs, path::Path};

const BANNED: [&str; 7] = ["draw_text(", "draw_text_ex(", "measure_text(", "FONTS.with", "load_ttf_font", "Face::", "TextParams"];
/// `stage.rs` defines the layer's `draw_text_ex` wrapper that `ui/text.rs` draws through.
const EXEMPT: [&str; 2] = ["ui/text.rs", "stage.rs"];

#[test]
fn text_goes_through_the_kit() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut hits = vec![];
    for f in &files {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        if EXEMPT.contains(&name.as_str()) {
            continue;
        }
        for (n, line) in fs::read_to_string(f).unwrap().lines().enumerate() {
            if let Some(b) = BANNED.iter().find(|b| line.contains(*b)) {
                hits.push(format!("{name}:{} {b}", n + 1));
            }
        }
    }
    assert!(hits.is_empty(), "draw text through ui/text.rs (text, text_box, measure), not:\n{}", hits.join("\n"));
}
