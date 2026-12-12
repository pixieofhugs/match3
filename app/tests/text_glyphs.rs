//! Guard (#584): the fonts have few symbols beyond ASCII, and `ui/text.rs` draws ✨ and ✓ itself. Any other
//! non-ASCII character in a string literal would draw a missing-glyph box, so it fails here. To use a new
//! one, check all three faces have it (or draw it in `ui/text.rs`), then add it to `OK`.
#[allow(dead_code)] // this guard needs only `literals` and `rs_files`
mod scan;
use scan::{literals, rs_files};
use std::{fs, path::Path};

/// In every face (· × “ ”) or drawn by the kit (✨ ✓).
const OK: [char; 6] = ['·', '×', '\u{201c}', '\u{201d}', '\u{2728}', '\u{2713}'];

/// `lit` with each `\u{hex}` escape turned into its char, so escapes are checked like typed chars.
fn unescape(lit: &str) -> String {
    let mut out = String::new();
    let mut rest = lit;
    while let Some(at) = rest.find("\\u{") {
        out.push_str(&rest[..at]);
        let end = rest[at..].find('}').map_or(rest.len(), |e| at + e);
        match u32::from_str_radix(&rest[at + 3..end], 16).ok().and_then(char::from_u32) {
            Some(c) => out.push(c),
            None => out.push_str(&rest[at..end]),
        }
        rest = &rest[(end + 1).min(rest.len())..];
    }
    out + rest
}

#[test]
fn an_escaped_symbol_is_checked_too() {
    assert_eq!(unescape("a \\u{266a} b \\u{b7}"), "a \u{266a} b \u{b7}");
    assert!(unescape("\\u{266a}").chars().any(|c| !c.is_ascii() && !OK.contains(&c)));
}

#[test]
fn string_literals_hold_only_glyphs_the_fonts_have() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut hits = vec![];
    for f in &files {
        for (n, lit) in literals(&fs::read_to_string(f).unwrap()) {
            let emoji_test = f.ends_with("screens/create.rs") && lit.starts_with('a'); // the backspace test feeds it emoji
            if let Some(c) = unescape(&lit).chars().find(|c| !c.is_ascii() && !OK.contains(c)).filter(|_| !emoji_test) {
                hits.push(format!("{}:{n} {c:?} in {lit:?}", f.strip_prefix(&src).unwrap().display()));
            }
        }
    }
    assert!(hits.is_empty(), "no glyph in the fonts (draws a box):\n{}", hits.join("\n"));
}
