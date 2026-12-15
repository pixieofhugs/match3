//! Guard (#383, #444): colour names, the word for mana and for starshine live in `coven_meta::garden` and nowhere else in the app's strings.
mod scan;
use coven_meta::garden::{GEM_NAMES, MANA, STARSHINE_NAME};
use scan::{literals, rs_files};
use std::{fs, path::Path};

/// (file suffix, exact literal): ids, not words the player reads.
const ALLOWED: [(&str, &str); 7] = [
    ("wrapping.rs", "../../../../art/luck/gift-mint.png"), // names of the selected art assets
    ("wrapping.rs", "../../../../art/luck/gift-mint-plain.png"),
    ("garden.rs", "pour-mana"),    // sfx id (watering)
    ("caves.rs", "pour-mana"),     // sfx id (a nook started or helped)
    ("dev.rs", "SIGILS_MINT"),     // desktop-testing env var
    ("settings.rs", "starshine sigils · v{}"), // the game's title, not the currency
    ("main.rs", "Starshine Sigils"), // the game's title
];

/// The banned word in `lit`, ignoring `{name}` placeholders, which are variables.
fn banned_word(lit: &str) -> Option<&'static str> {
    let (mut text, mut depth) = (String::new(), 0);
    for c in lit.to_lowercase().chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ if depth == 0 => text.push(c),
            _ => {}
        }
    }
    let words: Vec<&str> = text.split(|c: char| !c.is_alphabetic()).collect();
    GEM_NAMES.iter().copied().chain([MANA, STARSHINE_NAME, "purple", "green"]).find(|b| words.contains(b))
}

/// Every hit in `src` as "line: literal has word".
fn hits(src: &str) -> Vec<(usize, String, &'static str)> {
    literals(src).into_iter().filter_map(|(n, l)| banned_word(&l).map(|w| (n, l, w))).collect()
}

#[test]
fn no_colour_or_mana_word_in_a_string_outside_the_table() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    rs_files(&src, &mut files);
    let mut bad = vec![];
    // sfx.rs is the table of sound ids
    for f in files.iter().filter(|f| !f.ends_with("sfx.rs")) {
        let name = f.strip_prefix(&src).unwrap().display().to_string();
        for (line, lit, w) in hits(&fs::read_to_string(f).unwrap()) {
            if !ALLOWED.iter().any(|(file, l)| name.ends_with(file) && lit == *l) {
                bad.push(format!("{name}:{line}: \"{lit}\" has \"{w}\""));
            }
        }
    }
    assert!(bad.is_empty(), "build these from coven_meta::garden::{{GEM_NAMES, MANA, name}}:\n{}", bad.join("\n"));
}

#[test]
fn the_guard_scans_past_a_test_module() {
    let src = "fn a() {}\n#[cfg(test)]\nmod t { fn f() { let s = \"rose\"; } }\nfn b() { let s = \"purple mana\"; }";
    assert_eq!(hits(src), [(4, "purple mana".to_string(), "mana")]);
    assert!(hits("let s = \"{MANA} from {colour}\";").is_empty());
}
