//! Guard (#348): Bumbleina's pronouns are the player's choice, so no string literal in the game may say
//! she/her/hers/herself. Route them through `Bumbleina::fill` ({they} {them} {their}) instead.
mod scan;
use scan::{literals, rs_files};
use std::{fs, path::Path};

const BANNED: [&str; 4] = ["she", "her", "hers", "herself"];
/// (file suffix, literal contains): hits that are not about Bumbleina, each with its reason.
const ALLOWED: [(&str, &str); 0] = [];

/// The words Bumbleina speaks in assets/bumbleina.txt: every line that isn't blank or a `#` comment.
fn script_lines(src: &str) -> Vec<(usize, String)> {
    src.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')).map(|(n, l)| (n + 1, l.to_string())).collect()
}

fn says_she(text: &str) -> bool {
    text.split(|ch: char| !ch.is_alphabetic()).any(|w| BANNED.contains(&w.to_lowercase().as_str()))
}

#[test]
fn no_string_says_she_or_her() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = vec![];
    for d in ["app/src", "meta/src"] {
        rs_files(&root.join(d), &mut files);
    }
    let mut hits = vec![];
    // copy.rs holds the she/her pronoun table itself
    for f in files.iter().filter(|f| !f.ends_with("meta/src/copy.rs")) {
        let name = f.strip_prefix(&root).unwrap().display().to_string();
        for (line, lit) in literals(&fs::read_to_string(f).unwrap()) {
            if says_she(&lit) && !ALLOWED.iter().any(|(file, part)| name.ends_with(file) && lit.contains(part)) {
                hits.push(format!("{name}:{line}: \"{lit}\""));
            }
        }
    }
    assert!(hits.is_empty(), "hard-coded she/her; use Bumbleina::fill ({{they}} {{them}} {{their}}):\n{}", hits.join("\n"));
}

#[test]
fn bumbleinas_script_says_they_not_she() {
    let src = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/bumbleina.txt")).unwrap();
    let hits: Vec<String> = script_lines(&src).into_iter().filter(|(_, l)| says_she(l)).map(|(n, l)| format!("assets/bumbleina.txt:{n}: {l}")).collect();
    assert!(hits.is_empty(), "hard-coded she/her; use {{they}} {{them}} {{their}}:\n{}", hits.join("\n"));
}

#[test]
fn the_scanner_survives_raw_strings_and_braceless_cfg_test() {
    // a raw string holding a quote must not flip quote tracking, or the next literal is read as code and skipped
    let found = literals("let a = r#\"say \"hi\"\"#;\nlet b = \"she\";");
    assert_eq!(found, [(1, "say \"hi\"".to_string()), (2, "she".to_string())]);
    // `#[cfg(test)]` on an item with no braces must not swallow the next real item
    let found = literals("#[cfg(test)]\nuse x::Y;\n#[cfg(test)]\nconst T: [&str; 1] = [\"her\"];\nfn f() { let s = \"she\"; }");
    assert_eq!(found, [(5, "she".to_string())]);
    // and a test module is still skipped whole
    assert!(literals("#[cfg(test)]\nmod t { fn f() { let s = \"she\"; } }").is_empty());
    // a bare `#[test]` fn is skipped too
    assert!(literals("#[test]\nfn t() { let s = \"she\"; }\nfn f() {}").is_empty());
    assert_eq!(script_lines("# she\n\nask: hi\n").len(), 1);
}
