//! The string-literal scanner the hard-coded-word guards share.
use std::{fs, path::Path};

/// Every string literal outside `#[cfg(test)]` and `#[test]` items and comments, as (line, text).
pub fn literals(src: &str) -> Vec<(usize, String)> {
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
            '#' if matches!(c[i..].iter().take(12).collect::<String>().as_str(), "#[cfg(test)]") || c[i..].iter().take(7).collect::<String>() == "#[test]" => armed = true,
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

pub fn rs_files(dir: &Path, into: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, into)
        } else if p.extension().is_some_and(|x| x == "rs") {
            into.push(p)
        }
    }
}
