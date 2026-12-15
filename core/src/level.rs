use crate::Cell;

pub const COLOR_NAMES: [&str; 6] = ["red", "orange", "yellow", "green", "blue", "purple"];

/// Mana jar grid letters, one per colour in `COLOR_NAMES` order.
pub(crate) const JARS: &str = "roygbp";

/// Blocker goals and the grid characters each one counts (frost has its own grid, so none).
/// `seeds N` counts star seeds brought down; every other blocker goal means "clear them all".
/// Rules for each element: design/levels.md.
pub const BLOCKER_GOALS: [(&str, &str); 8] = [
    ("frost", ""),
    ("clouds", "123"),
    ("seeds", "*"),
    ("ribbons", "&"),
    ("jars", JARS),
    ("stones", "x"),
    ("brambles", "v"),
    ("towers", "T"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub w: usize,
    pub h: usize,
    /// Row-major; only `Empty` (playable) or `Hole`.
    pub cells: Vec<Cell>,
    pub moves: u32,
    pub colors: u8,
    /// (color, how many to collect)
    pub goals: Vec<(u8, u32)>,
    /// (name from `BLOCKER_GOALS`, count for `seeds`, 0 for the rest)
    pub blocker_goals: Vec<(&'static str, u32)>,
    /// Per cell: '.' or a blocker character. Holes live in `cells`.
    /// `core` plays every blocker in `BLOCKER_GOALS`.
    pub tiles: Vec<char>,
    /// Per cell frost layers (0-2); empty when the level has none.
    pub frost: Vec<u8>,
    /// Shown with the "hard" tag on the level start screen.
    pub hard: bool,
}

/// Plain-text level file; the full format is in ARCHITECTURE.md. `//` starts a comment line.
pub fn parse(text: &str) -> Result<Level, String> {
    let (mut moves, mut colors, mut goals, mut blocker_goals, mut hard) = (None, None, Vec::new(), Vec::new(), false);
    let (mut rows, mut frost_rows) = (Vec::<(usize, &str)>::new(), Vec::<(usize, &str)>::new());
    let mut section = ""; // "", "grid" or "frost"
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let err = |m: &str| format!("line {}: {m}", n + 1);
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if section == "grid" && line == "frost" {
            section = "frost";
            continue;
        }
        if !section.is_empty() {
            let ok = if section == "grid" { ".#123*&roygbpxvT" } else { ".#12" };
            if let Some(c) = line.chars().find(|c| !ok.contains(*c)) {
                return Err(err(&format!("unknown {section} character '{c}'")));
            }
            if section == "grid" { rows.push((n + 1, line)) } else { frost_rows.push((n + 1, line)) }
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let num = |s: Option<&&str>| s.and_then(|s| s.parse::<u32>().ok()).ok_or_else(|| err("expected a number"));
        match words[0] {
            "moves" => moves = Some(num(words.get(1))?),
            "colors" => colors = Some(num(words.get(1))?),
            "hard" => hard = true,
            "goal" => {
                let name = words.get(1).ok_or_else(|| err("goal needs a color or blocker"))?;
                if let Some(c) = COLOR_NAMES.iter().position(|n| n == name) {
                    if goals.iter().any(|&(g, _)| g == c as u8) {
                        return Err(err(&format!("duplicate goal '{name}'")));
                    }
                    goals.push((c as u8, num(words.get(2))?));
                } else if let Some(&(g, _)) = BLOCKER_GOALS.iter().find(|(g, _)| g == name) {
                    let count = if g == "seeds" { num(words.get(2)).ok().filter(|&n| n > 0).ok_or_else(|| err("`goal seeds` needs a count > 0"))? } else { 0 };
                    blocker_goals.push((g, count));
                } else {
                    return Err(err(&format!("unknown goal '{name}'")));
                }
            }
            "grid" => section = "grid",
            w => return Err(err(&format!("unknown keyword '{w}'"))),
        }
    }
    let moves = moves.filter(|&m| m > 0).ok_or("need `moves` > 0")?;
    let colors = colors.filter(|c| (3..=6).contains(c)).ok_or("need `colors` between 3 and 6")? as u8;
    if goals.is_empty() && blocker_goals.is_empty() {
        return Err("need at least one `goal`".into());
    }
    if goals.len() > 3 {
        return Err("at most 3 colour goals".into());
    }
    if let Some(&(c, _)) = goals.iter().find(|&&(c, n)| c >= colors || n == 0) {
        return Err(format!("goal '{}' must be one of the first {colors} colors with count > 0", COLOR_NAMES[c as usize]));
    }
    let w = rows.first().ok_or("need a `grid`")?.1.len();
    let h = rows.len();
    if rows.iter().chain(&frost_rows).any(|r| r.1.len() != w) {
        return Err("grid and frost rows must all be the same width".into());
    }
    let grid: Vec<char> = rows.iter().flat_map(|r| r.1.chars()).collect();
    if grid.iter().all(|&c| c == '#') {
        return Err(format!("line {}: the grid is all holes", rows[0].0));
    }
    let cells: Vec<Cell> = grid.iter().map(|&c| if c == '#' { Cell::Hole } else { Cell::Empty }).collect();
    let tiles: Vec<char> = grid.iter().map(|&c| if c == '#' { '.' } else { c }).collect();
    let mut frost: Vec<u8> = frost_rows.iter().flat_map(|r| r.1.chars()).map(|c| c.to_digit(10).unwrap_or(0) as u8).collect();
    if !frost.is_empty() && frost.len() != w * h {
        return Err(format!("frost needs {h} rows, like the grid"));
    }
    if frost.iter().zip(&cells).any(|(&f, &c)| f > 0 && c == Cell::Hole) {
        return Err("frost can't sit on a hole".into());
    }
    if let Some(i) = (0..frost.len()).find(|&i| frost_rows[i / w].1.as_bytes()[i % w] == b'#' && cells[i] != Cell::Hole) {
        return Err(format!("line {}: frost '#' over an open cell", frost_rows[i / w].0));
    }
    if frost.iter().all(|&f| f == 0) {
        frost.clear();
    }
    if let Some(c) = tiles.iter().find(|&&c| JARS.find(c).is_some_and(|k| k >= colors as usize)) {
        return Err(format!("jar '{c}' must be one of the first {colors} colors"));
    }
    // Towers are 2x2: each top-left 'T' claims the three cells right, below and diagonal.
    let mut claimed = vec![false; w * h];
    for i in 0..w * h {
        if tiles[i] == 'T' && !claimed[i] {
            let block = [i, i + 1, i + w, i + w + 1];
            if i % w + 1 >= w || i / w + 1 >= h || block.iter().any(|&j| tiles[j] != 'T' || claimed[j]) {
                return Err(format!("tower at column {}, row {} must be a 2x2 block of 'T'", i % w + 1, i / w + 1));
            }
            block.iter().for_each(|&j| claimed[j] = true);
        }
    }
    for &(g, _) in &blocker_goals {
        let chars = BLOCKER_GOALS.iter().find(|b| b.0 == g).unwrap().1;
        let present = if g == "frost" { !frost.is_empty() } else { tiles.iter().any(|&c| chars.contains(c)) };
        if g != "seeds" && !present {
            return Err(format!("`goal {g}` but the level has none"));
        }
    }
    Ok(Level { w, h, cells, moves, colors, goals, blocker_goals, tiles, frost, hard })
}

impl Level {
    /// Whether the level asks for gems of `colour`: a goal, or a mana jar of that colour.
    pub fn needs(&self, colour: u8) -> bool {
        self.goals.iter().any(|g| g.0 == colour) || JARS.chars().nth(colour as usize).is_some_and(|j| self.tiles.contains(&j))
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("moves {}\ncolors {}\n", self.moves, self.colors);
        if self.hard {
            s += "hard\n";
        }
        for &(c, n) in &self.goals {
            s += &format!("goal {} {n}\n", COLOR_NAMES[c as usize]);
        }
        for &(g, n) in &self.blocker_goals {
            s += &if n > 0 { format!("goal {g} {n}\n") } else { format!("goal {g}\n") };
        }
        let hole = |i: usize| self.cells[i] == Cell::Hole;
        s += "grid\n";
        for y in 0..self.h {
            s.extend((y * self.w..(y + 1) * self.w).map(|i| if hole(i) { '#' } else { self.tiles[i] }));
            s.push('\n');
        }
        if !self.frost.is_empty() {
            s += "frost\n";
            for y in 0..self.h {
                s.extend((y * self.w..(y + 1) * self.w).map(|i| if hole(i) { '#' } else { b".12"[self.frost[i] as usize] as char }));
                s.push('\n');
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    fn level(goal: &str, row: &str) -> super::Level {
        parse(&format!("moves 10\ncolors 5\ngoal {goal}\ngrid\n{row}\n")).unwrap()
    }

    #[test]
    fn needs_sees_a_goal_or_a_jar_of_the_colour() {
        assert!(level("blue 3", "...").needs(4));
        assert!(level("red 3", ".b.").needs(4));
        assert!(!level("red 3", "...").needs(4));
    }

    /// A blocker with no goal never shows in the HUD: every shipped level whose grid has one asks for its goal (#921).
    #[test]
    fn every_shipped_level_with_a_blocker_has_its_goal() {
        let mut bad = Vec::new();
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../levels")).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_none_or(|x| x != "txt") {
                continue;
            }
            let l = parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if !l.frost.is_empty() && !l.blocker_goals.iter().any(|g| g.0 == "frost") {
                bad.push(format!("{} has frost but no `goal frost`", path.file_name().unwrap().to_string_lossy()));
            }
            for (name, chars) in super::BLOCKER_GOALS.iter().filter(|b| !b.1.is_empty()) {
                if l.tiles.iter().any(|&c| chars.contains(c)) && !l.blocker_goals.iter().any(|g| g.0 == *name) {
                    bad.push(format!("{} has {name} but no `goal {name}`", path.file_name().unwrap().to_string_lossy()));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
