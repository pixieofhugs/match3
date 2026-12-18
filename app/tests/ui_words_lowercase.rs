//! Guard (#598): every UI word is lowercase. A string literal on a line that draws or says something (a `text` call,
//! a control's label, her cloud) may not hold a capitalised word, except proper names in `lowercase.allow`. Display
//! titles (#647: the world naming things) keep their case, so lines in a Display style are skipped, except `format!` literals on them (#870: the HUD's "level N").
mod scan;
use scan::{literals, rs_files};
use std::{fs, path::Path};

/// Calls whose string literals reach the screen.
const SHOWN: [&str; 21] = [
    "text(", "text_mid(", "text_box(", "wrap(", "Plate::new(", "Pill::primary(", "Pill::secondary(", "Segmented::new(", "Row::new(",
    "Tag::new(", "tags(", "why_not", "toast(", "notice(", "cloud(", "speak(", "tell(", "Toggle::new(", "Link::new(", "header(", "spell_pill(",
];
/// Display styles: their words keep their case.
const DISPLAY: [&str; 9] = [
    "Style::ScreenTitle", "Style::PopupTitle", "Style::Heading", "Style::SectionLabel", "Style::Button", "Style::Ribbon",
    "Style::Number", "Style::BigNumber", "section_head(",
];

/// The capitalised words in `s` (a capital then a lowercase letter, or her lone `I`, `I'm`, `I'll`), less `{placeholders}`.
fn capitals(s: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut depth = 0;
    for ch in s.chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ if depth == 0 => plain.push(ch),
            _ => {}
        }
    }
    plain
        .split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
        .filter(|w| *w == "I" || w.starts_with("I'") || (w.chars().next().is_some_and(char::is_uppercase) && w.chars().skip(1).any(char::is_lowercase)))
        .map(str::to_string)
        .collect()
}

/// Whether line `i` sits in a `&str` const or static, or a fn returning `&'static str` (a label handed to a draw call later).
/// It is judged by the nearest `fn`, `const` or `static` line at or above it: an item's body ends before the next item.
fn in_static_str_fn(lines: &[&str], i: usize) -> bool {
    item(lines, i).is_some_and(|(k, l)| if k == "fn " { l.contains("&'static str") } else { l.contains("&str") || l.contains("&'static str") })
}

/// The nearest `fn`, `const` or `static` line at or above line `i`, with its keyword.
fn item<'a>(lines: &[&'a str], i: usize) -> Option<(&'static str, &'a str)> {
    lines[..=i].iter().rev().find_map(|l| {
        let t = l.trim_start();
        // `pub`, `pub(crate)`, `pub(super)`: drop the visibility word
        let t = if t.starts_with("pub") { t.split_once(' ').map_or(t, |(_, r)| r) } else { t };
        ["fn ", "const ", "static "].into_iter().find(|k| t.starts_with(k)).map(|k| (k, *l))
    })
}

/// Settings' `CREDITS` (#1580): product names and licence titles keep their own case.
fn in_credits(lines: &[&str], i: usize) -> bool {
    item(lines, i).is_some_and(|(_, l)| l.contains("const CREDITS"))
}

/// The proper names in `lowercase.allow`.
fn allow(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join("tests/lowercase.allow"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn ui_words_are_lowercase() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let allow = allow(root);
    let mut files = vec![];
    rs_files(&root.join("src"), &mut files);
    let mut hits = vec![];
    for f in &files {
        let src = fs::read_to_string(f).unwrap();
        let lines: Vec<&str> = src.lines().collect();
        for (n, lit) in literals(&src) {
            let line = lines[n - 1];
            if !(SHOWN.iter().any(|s| line.contains(s)) || (f.starts_with(root.join("src/screens")) && in_static_str_fn(&lines, n - 1))) || (DISPLAY.iter().any(|d| line.contains(d)) && !line.contains("format!(")) || in_credits(&lines, n - 1) {
                continue;
            }
            for w in capitals(&lit).into_iter().filter(|w| !allow.contains(w)) {
                hits.push(format!("{}:{n} {w}", f.strip_prefix(root).unwrap().display()));
            }
        }
    }
    assert!(hits.is_empty(), "UI words are lowercase (#598); proper names go in app/tests/lowercase.allow:\n{}", hits.join("\n"));
}

/// Her speech lives in files whose literals are drawn elsewhere (#982): every literal there, and every line of her script, is spoken.
#[test]
fn her_speech_files_are_lowercase() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let allow = allow(root);
    let mut hits = vec![];
    for f in ["src/screens/thoughts.rs", "../meta/src/copy.rs"] {
        let src = fs::read_to_string(root.join(f)).unwrap();
        let lines: Vec<&str> = src.lines().collect();
        // tests (a `#[cfg(test)]` module closes the file) and the title words are not her speech
        let end = lines.iter().position(|l| l.contains("#[cfg(test)]")).unwrap_or(lines.len());
        for (n, lit) in literals(&src).into_iter().filter(|(n, _)| *n <= end && !lines[n - 1].contains("Title::")) {
            hits.extend(capitals(&lit).into_iter().filter(|w| !allow.contains(w)).map(|w| format!("{f}:{n} {w}")));
        }
    }
    // her script: every non-blank, non-`#` line is spoken
    let f = "../assets/bumbleina.txt";
    for (n, line) in fs::read_to_string(root.join(f)).unwrap().lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        hits.extend(capitals(line).into_iter().filter(|w| !allow.contains(w)).map(|w| format!("{f}:{} {w}", n + 1)));
    }
    assert!(hits.is_empty(), "her speech is lowercase (#982):\n{}", hits.join("\n"));
}

#[test]
fn capitals_finds_capitalised_words() {
    assert_eq!(capitals("Play stats · v{VERSION}"), vec!["Play"]);
    assert_eq!(capitals("I'm sure I can, I'll try"), vec!["I'm", "I", "I'll"]);
    assert_eq!(capitals("hi, i'm {name}! OK ×3"), Vec::<String>::new());
}

#[test]
fn in_static_str_fn_judges_by_the_enclosing_item() {
    let src = [
        "fn label() -> &'static str {", // 0
        "    \"Shown\"",                    // 1
        "}",
        "fn plain() -> u32 {", // 3
        "    \"Key\".len() as u32",          // 4
        "}",
        "pub(super) const X: &str = \"Shown\";", // 6
        "const CARE: [&str; 2] = [",             // 7
        "    \"Shown\",",                          // 8
        "];",
    ];
    assert!(in_static_str_fn(&src, 1));
    assert!(!in_static_str_fn(&src, 4));
    assert!(in_static_str_fn(&src, 6));
    assert!(in_static_str_fn(&src, 8));
}

#[test]
fn in_credits_covers_only_the_credits_const() {
    let src = ["const CREDITS: &[(&str, &str)] = &[", "    (\"Hi Melody\", \"MIT\"),", "];", "const OTHER: &str = \"Hi\";"];
    assert!(in_credits(&src, 1));
    assert!(!in_credits(&src, 3));
}
