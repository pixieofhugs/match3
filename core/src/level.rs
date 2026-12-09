use crate::Cell;

pub const COLOR_NAMES: [&str; 6] = ["red", "orange", "yellow", "green", "blue", "purple"];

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
}

/// Plain-text level file: `moves N`, `colors N` (3-6), one or more `goal <color> N`,
/// then `grid` followed by rows of `.` (cell) and `#` (hole). `//` starts a comment line.
pub fn parse(text: &str) -> Result<Level, String> {
    let (mut moves, mut colors, mut goals, mut rows) = (None, None, Vec::new(), Vec::<&str>::new());
    let mut in_grid = false;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let err = |m: &str| format!("line {}: {m}", n + 1);
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if in_grid {
            if let Some(c) = line.chars().find(|c| !matches!(c, '.' | '#')) {
                return Err(err(&format!("unknown grid character '{c}'")));
            }
            rows.push(line);
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let num = |s: Option<&&str>| s.and_then(|s| s.parse::<u32>().ok()).ok_or_else(|| err("expected a number"));
        match words[0] {
            "moves" => moves = Some(num(words.get(1))?),
            "colors" => colors = Some(num(words.get(1))?),
            "goal" => {
                let name = words.get(1).ok_or_else(|| err("goal needs a color"))?;
                let c = COLOR_NAMES.iter().position(|n| n == name).ok_or_else(|| err(&format!("unknown color '{name}'")))?;
                goals.push((c as u8, num(words.get(2))?));
            }
            "grid" => in_grid = true,
            w => return Err(err(&format!("unknown keyword '{w}'"))),
        }
    }
    let moves = moves.filter(|&m| m > 0).ok_or("need `moves` > 0")?;
    let colors = colors.filter(|c| (3..=6).contains(c)).ok_or("need `colors` between 3 and 6")? as u8;
    if goals.is_empty() {
        return Err("need at least one `goal`".into());
    }
    if let Some(&(c, _)) = goals.iter().find(|&&(c, n)| c >= colors || n == 0) {
        return Err(format!("goal '{}' must be one of the first {colors} colors with count > 0", COLOR_NAMES[c as usize]));
    }
    let w = rows.first().ok_or("need a `grid`")?.len();
    if rows.iter().any(|r| r.len() != w) {
        return Err("grid rows must all be the same width".into());
    }
    let cells = rows.concat().chars().map(|c| if c == '#' { Cell::Hole } else { Cell::Empty }).collect();
    Ok(Level { w, h: rows.len(), cells, moves, colors, goals })
}

impl Level {
    pub fn to_text(&self) -> String {
        let mut s = format!("moves {}\ncolors {}\n", self.moves, self.colors);
        for &(c, n) in &self.goals {
            s += &format!("goal {} {n}\n", COLOR_NAMES[c as usize]);
        }
        s += "grid\n";
        for row in self.cells.chunks(self.w) {
            s.extend(row.iter().map(|c| if *c == Cell::Hole { '#' } else { '.' }));
            s.push('\n');
        }
        s
    }
}
