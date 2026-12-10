//! Gloom clouds (grid `1` `2` `3`) and frost (the `frost` grid). Rules: design/levels.md § The elements.
use crate::{Cell, Game, Level};

/// Blocker goals core plays; the rest are skipped until they're built.
pub const PLAYED: [&str; 2] = ["clouds", "frost"];

/// (cell, layers left) per blocker hit.
type Hits = Vec<(usize, u8)>;

impl Game {
    pub(crate) fn place_blockers(&mut self, level: &Level) {
        for (i, t) in level.tiles.iter().enumerate() {
            if let Some(n @ 1..=3) = t.to_digit(10) {
                self.cells[i] = Cell::Cloud(n as u8);
            }
        }
        self.frost = if level.frost.is_empty() { vec![0; self.cells.len()] } else { level.frost.clone() };
        self.blocker_goals = level.blocker_goals.iter().map(|g| g.0).filter(|g| PLAYED.contains(g)).collect();
    }

    /// Cloud and frost layers still to clear for the level's blocker goals.
    pub fn blockers_left(&self) -> u32 {
        let layers = |g: &str| -> u32 {
            match g {
                "clouds" => self.cells.iter().map(|c| if let Cell::Cloud(n) = c { *n as u32 } else { 0 }).sum(),
                _ => self.frost.iter().map(|&f| f as u32).sum(),
            }
        };
        self.blocker_goals.iter().map(|g| layers(g)).sum()
    }

    /// One wave's hits. Each cloud next to a `matched` cell or in a blast loses one layer, however
    /// often it's hit; frost under each `cleared` cell loses one. Returns (cell, layers left) of each.
    pub(crate) fn hit_blockers(&mut self, matched: &[usize], mut blasted: Vec<usize>, cleared: &[usize]) -> (Hits, Hits) {
        let w = self.w;
        for &i in matched {
            let (x, y) = (i % w, i / w);
            let near = [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < self.h).then(|| i + w)];
            blasted.extend(near.into_iter().flatten().filter(|&j| matches!(self.cells[j], Cell::Cloud(_))));
        }
        blasted.sort();
        blasted.dedup();
        let clouds = blasted
            .into_iter()
            .map(|i| {
                let Cell::Cloud(n) = self.cells[i] else { unreachable!() };
                self.cells[i] = if n > 1 { Cell::Cloud(n - 1) } else { Cell::Empty };
                (i, n - 1)
            })
            .collect();
        let frost = cleared
            .iter()
            .filter_map(|&i| {
                let f = self.frost[i].checked_sub(1)?;
                self.frost[i] = f;
                Some((i, f))
            })
            .collect();
        (clouds, frost)
    }
}

#[cfg(test)]
mod tests {
    use crate::{parse, Cell, Game, Power};
    const R: Cell = Cell::Gem(0);
    const ROWS: &str = ".......\n";

    /// A 7x7 level (`text` = goals, grid, frost): its pieces become a checkerboard of two colours
    /// that can't match, then `set` goes on top.
    fn board(text: &str, set: &[(usize, Cell)]) -> Game {
        let mut g = Game::new(&parse(&format!("moves 20\ncolors 5\n{text}")).unwrap(), 1);
        for (i, c) in g.cells.iter_mut().enumerate().filter(|(_, c)| c.is_piece()) {
            *c = Cell::Gem(3 + ((i % 7 + i / 7) % 2) as u8);
        }
        for &(i, c) in set {
            g.cells[i] = c;
        }
        g
    }

    #[test]
    fn several_adjacent_matches_in_one_wave_take_one_layer() {
        // matches in rows 2 and 4 both touch the cloud at (3,3)
        let mut g = board(&format!("goal red 3\ngrid\n{}", ROWS.repeat(7)), &[(16, R), (17, R), (18, R), (24, Cell::Cloud(3)), (30, R), (31, R), (32, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.clouds, vec![(24, 2)]);
        assert_eq!(g.cells[24], Cell::Cloud(2));
    }

    #[test]
    fn a_blast_takes_one_layer_even_when_its_match_touches_too() {
        // a Col clearer in a match right above the cloud: adjacent and blasted, still one layer;
        // the far cloud at the bottom of the column breaks
        let mut g = board(&format!("goal red 3\ngrid\n{}", ROWS.repeat(7)), &[(16, R), (17, Cell::Special(0, Power::Col)), (18, R), (24, Cell::Cloud(2)), (45, Cell::Cloud(1))]);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.clouds, vec![(24, 1), (45, 0)]);
        assert_eq!(g.cells[24], Cell::Cloud(1));
        assert!(g.cells[45].is_piece());
    }

    #[test]
    fn gravity_passes_clouds_like_a_hole() {
        let mut g = board(&format!("goal red 3\ngrid\n{}", ROWS.repeat(7)), &[(24, Cell::Cloud(2)), (30, R), (31, R), (32, R)]);
        let above = g.cells[17];
        let s = g.match_wave(&[]).unwrap();
        assert!(s.falls.contains(&(17, 31)));
        assert_eq!((g.cells[24], s.after[31]), (Cell::Cloud(1), above));
    }

    #[test]
    fn frost_clears_only_when_the_piece_on_top_clears() {
        // frost 2 under (3,2), frost 1 under (3,3); match row 2
        let level = format!("goal frost\ngrid\n{}frost\n{}...2...\n...1...\n{}", ROWS.repeat(7), ROWS.repeat(2), ROWS.repeat(3));
        let mut g = board(&level, &[(16, R), (17, R), (18, R)]);
        assert_eq!(g.blockers_left(), 3);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.frost, vec![(17, 1)]);
        assert_eq!((g.frost[17], g.frost[24], g.blockers_left()), (1, 1, 2));
    }

    #[test]
    fn cloud_and_frost_goals_count_down_and_win() {
        let level = format!("goal clouds\ngoal frost\ngrid\n{}..1....\nfrost\n{}...1...\n", ROWS.repeat(6), ROWS.repeat(6));
        let mut g = board(&level, &[(45, R), (46, R), (47, R)]);
        assert_eq!(g.blockers_left(), 2);
        assert!(!g.won());
        // R R R along the bottom row at 45, 46, 47: clears frost at 45, hits the cloud at 44
        g.match_wave(&[]).unwrap();
        assert_eq!(g.blockers_left(), 0);
        assert!(g.won());
    }
}
