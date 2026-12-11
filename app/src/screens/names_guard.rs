//! #383: colour names and the word for mana live in `coven_meta::garden` and nowhere else in the app's strings.
use std::path::Path;

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
    }
}

/// String literals on non-comment lines, minus test modules, sfx ids and the saved hint id.
fn literals(src: &str) -> Vec<String> {
    let src = src.split("#[cfg(test)]").next().unwrap();
    let mut v = vec![];
    for line in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
        let line = line.replace("hint_once(save, \"green\",", "hint_once(save, ID,").replace("sfx::play(\"pour-mana\")", "");
        for (i, s) in line.split('"').enumerate() {
            if i % 2 == 1 { v.push(s.to_lowercase()) }
        }
    }
    v
}

#[test]
fn no_colour_or_mana_word_in_a_string_outside_the_table() {
    let mut files = vec![];
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut banned: Vec<&str> = super::GEM_NAMES.to_vec();
    banned.extend([super::MANA, "purple", "green"]);
    let mut bad = vec![];
    for f in files.iter().filter(|f| !f.ends_with("sfx.rs") && !f.ends_with("names_guard.rs")) {
        for lit in literals(&std::fs::read_to_string(f).unwrap()) {
            // {name} placeholders are variables, not words
            let mut text = String::new();
            let mut depth = 0;
            for c in lit.chars() {
                match c { '{' => depth += 1, '}' => depth -= 1, _ if depth == 0 => text.push(c), _ => {} }
            }
            let words: Vec<&str> = text.split(|c: char| !c.is_alphabetic()).collect();
            if let Some(w) = banned.iter().find(|b| words.contains(b)) { bad.push(format!("{}: \"{lit}\" has \"{w}\"", f.display())) }
        }
    }
    assert!(bad.is_empty(), "build these from coven_meta::garden::{{GEM_NAMES, MANA}}:\n{}", bad.join("\n"));
}
