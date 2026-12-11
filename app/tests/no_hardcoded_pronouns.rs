//! Guard (#348): Bumbleina's pronouns are the player's choice, so no string literal in the game may say
//! she/her/hers/herself. Route them through `Bumbleina::fill` ({they} {them} {their}) instead.
use std::{fs, path::Path};

const BANNED: [&str; 4] = ["she", "her", "hers", "herself"];
/// (file suffix, literal contains): hits that are not about Bumbleina, each with its reason.
const ALLOWED: [(&str, &str); 0] = [];

/// Every string literal outside `#[cfg(test)]` items and comments, as (line, text).
fn literals(src: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut depth) = (0, 1, 0i32);
    let (mut out, mut skip_from, mut armed, mut nest) = (vec![], None::<i32>, false, 0i32);
    while i < c.len() {
        match c[i] {
            '\n' => line += 1,
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                    line += (c[i] == '\n') as usize;
                    i += 1;
                }
                i += 2;
                continue;
            }
            // a char literal such as '"' or '\'' must not open a string
            '\'' if c.get(i + 2) == Some(&'\'') || (c.get(i + 1) == Some(&'\\') && c.get(i + 3) == Some(&'\'')) => {
                i += if c[i + 1] == '\\' { 4 } else { 3 };
                continue;
            }
            // a raw string r"..", r#".."# ends only at a quote with as many #s, so a `"` inside it doesn't flip quote tracking
            'r' if (i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_')) && c.get(i + 1 + hashes_at(&c, i + 1)) == Some(&'"') => {
                let hashes = hashes_at(&c, i + 1);
                let (start, mut s) = (line, String::new());
                i += hashes + 2;
                while !(c[i] == '"' && hashes_at(&c, i + 1) >= hashes) {
                    line += (c[i] == '\n') as usize;
                    s.push(c[i]);
                    i += 1;
                }
                i += hashes;
                if skip_from.is_none() && !armed {
                    out.push((start, s));
                }
            }
            '#' if c[i..].iter().take(12).collect::<String>() == "#[cfg(test)]" => armed = true,
            // an attribute on an item with no braces (`use`, `const`) ends at its `;`, outside any brackets
            '(' | '[' if armed => nest += 1,
            ')' | ']' if armed => nest -= 1,
            ';' if armed && nest == 0 => armed = false,
            '{' => {
                if armed {
                    skip_from = Some(depth);
                    armed = false;
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if skip_from == Some(depth) {
                    skip_from = None;
                }
            }
            '"' => {
                let (start, mut s) = (line, String::new());
                i += 1;
                while c[i] != '"' {
                    if c[i] == '\\' {
                        s.push(c[i]);
                        i += 1;
                    }
                    line += (c[i] == '\n') as usize;
                    s.push(c[i]);
                    i += 1;
                }
                if skip_from.is_none() && !armed {
                    out.push((start, s));
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// How many `#`s start at `i`.
fn hashes_at(c: &[char], i: usize) -> usize {
    c[i..].iter().take_while(|&&h| h == '#').count()
}

/// The words Bumbleina speaks in assets/bumbleina.txt: every line that isn't blank or a `#` comment.
fn script_lines(src: &str) -> Vec<(usize, String)> {
    src.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')).map(|(n, l)| (n + 1, l.to_string())).collect()
}

fn says_she(text: &str) -> bool {
    text.split(|ch: char| !ch.is_alphabetic()).any(|w| BANNED.contains(&w.to_lowercase().as_str()))
}

fn rs_files(dir: &Path, into: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, into)
        } else if p.extension().is_some_and(|x| x == "rs") {
            into.push(p)
        }
    }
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
    assert_eq!(script_lines("# she\n\nask: hi\n").len(), 1);
}
