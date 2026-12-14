//! Guard (#598): every UI word is lowercase. A string literal on a line that draws or says something (a `text` call,
//! a control's label, her cloud) may not hold a capitalised word, except proper names in `lowercase.allow`. Display
//! titles (#647: the world naming things) keep their case, so lines in a Display style are skipped.
mod scan;
use scan::{literals, rs_files};
use std::{fs, path::Path};

/// Calls whose string literals reach the screen.
const SHOWN: [&str; 20] = [
    "text(", "text_mid(", "text_box(", "wrap(", "Plate::new(", "Pill::primary(", "Pill::secondary(", "Segmented::new(", "Row::new(",
    "Tag::new(", "tags(", "why_not", "toast(", "notice(", "cloud(", "speak(", "tell(", "Toggle::new(", "Link::new(", "header(",
];
/// Display styles: their words keep their case.
const DISPLAY: [&str; 9] = [
    "Style::ScreenTitle", "Style::PopupTitle", "Style::Heading", "Style::SectionLabel", "Style::Button", "Style::Ribbon",
    "Style::Number", "Style::BigNumber", "section_head(",
];

/// The capitalised words in `s` (a capital then a lowercase letter), less `{placeholders}`.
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
        .filter(|w| w.chars().next().is_some_and(char::is_uppercase) && w.chars().skip(1).any(char::is_lowercase))
        .map(str::to_string)
        .collect()
}

#[test]
fn ui_words_are_lowercase() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let allow: Vec<String> = fs::read_to_string(root.join("tests/lowercase.allow"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.trim().to_string())
        .collect();
    let mut files = vec![];
    rs_files(&root.join("src"), &mut files);
    let mut hits = vec![];
    for f in &files {
        let src = fs::read_to_string(f).unwrap();
        let lines: Vec<&str> = src.lines().collect();
        for (n, lit) in literals(&src) {
            let line = lines[n - 1];
            if !SHOWN.iter().any(|s| line.contains(s)) || DISPLAY.iter().any(|d| line.contains(d)) {
                continue;
            }
            for w in capitals(&lit).into_iter().filter(|w| !allow.contains(w)) {
                hits.push(format!("{}:{n} {w}", f.strip_prefix(root).unwrap().display()));
            }
        }
    }
    assert!(hits.is_empty(), "UI words are lowercase (#598); proper names go in app/tests/lowercase.allow:\n{}", hits.join("\n"));
}

#[test]
fn capitals_finds_capitalised_words() {
    assert_eq!(capitals("Play stats · v{VERSION}"), vec!["Play"]);
    assert_eq!(capitals("hi, i'm {name}! OK ×3"), Vec::<String>::new());
}
