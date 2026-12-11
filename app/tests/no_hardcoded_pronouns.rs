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
    let (mut out, mut skip_from, mut armed) = (vec![], None::<i32>, false);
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
            '#' if c[i..].iter().take(12).collect::<String>() == "#[cfg(test)]" => armed = true,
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
            let bad = lit.split(|ch: char| !ch.is_alphabetic()).any(|w| BANNED.contains(&w.to_lowercase().as_str()));
            if bad && !ALLOWED.iter().any(|(file, part)| name.ends_with(file) && lit.contains(part)) {
                hits.push(format!("{name}:{line}: \"{lit}\""));
            }
        }
    }
    assert!(hits.is_empty(), "hard-coded she/her; use Bumbleina::fill ({{they}} {{them}} {{their}}):\n{}", hits.join("\n"));
}
