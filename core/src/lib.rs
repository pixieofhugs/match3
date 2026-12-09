//! Board rules: pure, deterministic (same level + seed + moves = same game), no rendering.
mod level;
pub use level::{parse, Level, COLOR_NAMES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Hole,
    Empty,
    Gem(u8),
}

/// splitmix64: tiny, seedable, identical on every platform.
#[derive(Clone)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }
    pub fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as u32
    }
}

/// One cascade wave, for the renderer to animate: pop `cleared`, slide `falls` (from, to), drop in `spawned`.
/// `after` is the board once the wave settles.
#[derive(Debug, Default)]
pub struct Step {
    pub cleared: Vec<usize>,
    pub falls: Vec<(usize, usize)>,
    pub spawned: Vec<usize>,
    pub after: Vec<Cell>,
}

#[derive(Clone)]
pub struct Game {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    pub moves_left: u32,
    /// (color, still to collect)
    pub goals: Vec<(u8, u32)>,
    colors: u8,
    rng: Rng,
}

impl Game {
    pub fn new(level: &Level, seed: u64) -> Game {
        let mut g = Game {
            w: level.w,
            h: level.h,
            cells: level.cells.clone(),
            moves_left: level.moves,
            goals: level.goals.clone(),
            colors: level.colors,
            rng: Rng::new(seed),
        };
        g.deal();
        g
    }

    pub fn won(&self) -> bool {
        self.goals.iter().all(|&(_, n)| n == 0)
    }

    /// Won, out of moves, or a layout that can't produce any legal move (counts as a loss).
    pub fn over(&self) -> bool {
        self.won() || self.moves_left == 0 || self.legal_moves().is_empty()
    }

    /// Fill every playable cell with no ready-made matches and, if the layout allows, a legal move.
    fn deal(&mut self) {
        for _ in 0..100 {
            for i in 0..self.cells.len() {
                if self.cells[i] == Cell::Hole {
                    continue;
                }
                let (x, y) = (i % self.w, i / self.w);
                let gem = |c: &Cell| if let Cell::Gem(g) = c { Some(*g) } else { None };
                let left = (x >= 2 && gem(&self.cells[i - 1]) == gem(&self.cells[i - 2])).then(|| gem(&self.cells[i - 1])).flatten();
                let up = (y >= 2 && gem(&self.cells[i - self.w]) == gem(&self.cells[i - 2 * self.w])).then(|| gem(&self.cells[i - self.w])).flatten();
                self.cells[i] = loop {
                    let c = self.rng.below(self.colors as u32) as u8;
                    if Some(c) != left && Some(c) != up {
                        break Cell::Gem(c);
                    }
                };
            }
            if !self.legal_moves().is_empty() {
                return;
            }
        }
    }

    /// Every cell that is part of a horizontal or vertical run of 3+.
    fn matches(&self) -> Vec<usize> {
        let mut hit = vec![false; self.cells.len()];
        for (len, step, starts) in [
            (self.w, 1, (0..self.h).map(|y| y * self.w).collect::<Vec<_>>()),
            (self.h, self.w, (0..self.w).collect()),
        ] {
            for s in starts {
                let mut run = 1;
                for k in 1..=len {
                    let same = k < len && matches!(self.cells[s + k * step], Cell::Gem(_)) && self.cells[s + k * step] == self.cells[s + (k - 1) * step];
                    if same {
                        run += 1;
                    } else {
                        if run >= 3 {
                            (k - run..k).for_each(|j| hit[s + j * step] = true);
                        }
                        run = 1;
                    }
                }
            }
        }
        (0..hit.len()).filter(|&i| hit[i]).collect()
    }

    /// Swaps (a, b) with b right of or below a that would make a match.
    pub fn legal_moves(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut probe = self.clone();
        for a in 0..self.cells.len() {
            for b in [(a % self.w + 1 < self.w).then(|| a + 1), (a + self.w < self.cells.len()).then(|| a + self.w)].into_iter().flatten() {
                if !matches!((self.cells[a], self.cells[b]), (Cell::Gem(_), Cell::Gem(_))) || self.cells[a] == self.cells[b] {
                    continue;
                }
                probe.cells.swap(a, b);
                if !probe.matches().is_empty() {
                    out.push((a, b));
                }
                probe.cells.swap(a, b);
            }
        }
        out
    }

    /// Try a swap. Returns None (and costs nothing) if it isn't legal; otherwise the cascade waves.
    pub fn swap(&mut self, a: usize, b: usize) -> Option<Vec<Step>> {
        let adjacent = a.max(b) - a.min(b) == self.w || (a.max(b) - a.min(b) == 1 && a.min(b) % self.w + 1 < self.w);
        if self.over() || a.max(b) >= self.cells.len() || !adjacent {
            return None;
        }
        self.cells.swap(a, b);
        if self.matches().is_empty() || !matches!((self.cells[a], self.cells[b]), (Cell::Gem(_), Cell::Gem(_))) {
            self.cells.swap(a, b);
            return None;
        }
        self.moves_left -= 1;
        let mut steps = Vec::new();
        loop {
            let cleared = self.matches();
            if cleared.is_empty() {
                break;
            }
            for &i in &cleared {
                if let Cell::Gem(c) = self.cells[i] {
                    self.goals.iter_mut().filter(|g| g.0 == c).for_each(|g| g.1 = g.1.saturating_sub(1));
                }
                self.cells[i] = Cell::Empty;
            }
            let (falls, spawned) = self.gravity();
            steps.push(Step { cleared, falls, spawned, after: self.cells.clone() });
        }
        if !self.won() && self.moves_left > 0 && self.legal_moves().is_empty() {
            // shortcut: dead board re-deals instantly with no animation step; add a shuffle Step when the renderer wants one.
            self.cells.iter_mut().filter(|c| **c != Cell::Hole).for_each(|c| *c = Cell::Empty);
            self.deal();
        }
        Some(steps)
    }

    /// Gems drop straight down, passing through holes; new gems fill from the top.
    fn gravity(&mut self) -> (Vec<(usize, usize)>, Vec<usize>) {
        let (mut falls, mut spawned) = (Vec::new(), Vec::new());
        for x in 0..self.w {
            let slots: Vec<usize> = (0..self.h).rev().map(|y| y * self.w + x).filter(|&i| self.cells[i] != Cell::Hole).collect();
            let gems: Vec<usize> = slots.iter().copied().filter(|&i| matches!(self.cells[i], Cell::Gem(_))).collect();
            for (k, &from) in gems.iter().enumerate() {
                let to = slots[k];
                if from != to {
                    self.cells[to] = self.cells[from];
                    self.cells[from] = Cell::Empty;
                    falls.push((from, to));
                }
            }
            for &i in &slots[gems.len()..] {
                self.cells[i] = Cell::Gem(self.rng.below(self.colors as u32) as u8);
                spawned.push(i);
            }
        }
        (falls, spawned)
    }
}

/// Greedy bot: each turn takes the move that collects the most goal gems (ties: first found).
/// Returns the fraction of `runs` seeded games it wins. A rough difficulty number, not a human.
pub fn win_rate(level: &Level, runs: u64) -> f64 {
    let wins = (0..runs)
        .filter(|&seed| {
            let mut g = Game::new(level, seed);
            while !g.over() {
                let left = |g: &Game| g.goals.iter().map(|x| x.1).sum::<u32>();
                let best = g.legal_moves().into_iter().max_by_key(|&(a, b)| {
                    let mut t = g.clone();
                    t.swap(a, b);
                    std::cmp::Reverse(left(&t))
                });
                let (a, b) = best.expect("deal guarantees a legal move");
                g.swap(a, b);
            }
            g.won()
        })
        .count();
    wins as f64 / runs as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lvl(name: &str) -> Level {
        parse(&std::fs::read_to_string(format!("{}/../levels/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
    }

    #[test]
    fn level_files_round_trip() {
        for name in ["0001.txt", "0002.txt"] {
            let l = lvl(name);
            assert_eq!(parse(&l.to_text()).unwrap(), l);
        }
    }

    #[test]
    fn bad_levels_are_rejected() {
        assert!(parse("moves 5\ncolors 4\ngoal red 3\ngrid\n...\n..\n").unwrap_err().contains("same width"));
        assert!(parse("moves 5\ncolors 4\ngoal pink 3\ngrid\n...\n").unwrap_err().contains("unknown color"));
        assert!(parse("moves 5\ncolors 4\ngoal purple 3\ngrid\n...\n").is_err()); // purple is color 6
        assert!(parse("moves 5\ncolors 4\ngrid\n...\n").is_err());
    }

    #[test]
    fn deal_is_full_matchless_playable_and_deterministic() {
        let l = lvl("0002.txt");
        for seed in 0..50 {
            let g = Game::new(&l, seed);
            assert!(g.cells.iter().all(|c| *c != Cell::Empty));
            assert!(g.matches().is_empty());
            assert!(!g.legal_moves().is_empty());
            assert_eq!(g.cells, Game::new(&l, seed).cells);
        }
    }

    #[test]
    fn illegal_swap_costs_nothing() {
        let mut g = Game::new(&lvl("0001.txt"), 7);
        let before = g.cells.clone();
        let legal = g.legal_moves();
        let bad = (0..g.cells.len() - 1).map(|a| (a, a + 1)).find(|m| !legal.contains(m) && m.0 % g.w + 1 < g.w).unwrap();
        assert!(g.swap(bad.0, bad.1).is_none());
        assert!(g.swap(6, 7).is_none()); // wraps rows on a 7-wide board
        assert_eq!((g.cells, g.moves_left), (before, 20));
    }

    #[test]
    fn legal_swap_cascades_to_a_settled_board_and_keeps_holes() {
        let l = lvl("0002.txt");
        let mut g = Game::new(&l, 3);
        for _ in 0..10 {
            let (a, b) = g.legal_moves()[0];
            let steps = g.swap(a, b).unwrap();
            assert!(!steps.is_empty() && !steps[0].cleared.is_empty());
            assert!(g.matches().is_empty());
            for (i, c) in g.cells.iter().enumerate() {
                assert_eq!(*c == Cell::Hole, l.cells[i] == Cell::Hole);
                assert_ne!(*c, Cell::Empty);
            }
        }
        assert_eq!(g.moves_left, 8);
    }

    #[test]
    fn bot_gives_a_difficulty_number() {
        let easy = lvl("0001.txt");
        let mut hard = easy.clone();
        hard.moves = 3;
        let (e, h) = (win_rate(&easy, 40), win_rate(&hard, 40));
        assert!(e > 0.5 && h < 0.2, "easy {e}, hard {h}"); // lucky cascades can still win in 3 moves
    }

    #[test]
    fn unplayable_layout_is_a_loss_not_a_hang() {
        let l = parse("moves 5\ncolors 3\ngoal red 3\ngrid\n.#.\n#.#\n").unwrap(); // no two cells adjacent
        assert!(Game::new(&l, 1).over());
        assert_eq!(win_rate(&l, 5), 0.0);
    }
}
