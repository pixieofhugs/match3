//! Gloom clouds (grid `1` `2` `3`), frost (the `frost` grid), star seeds (grid `*`), hex ribbons
//! (grid `&`) and mana jars (grid `r o y g b p`).
//! Rules: design/levels.md § The elements.
use crate::{Cell, Game, Level};

/// Blocker goals core plays; the rest are skipped until they're built.
pub const PLAYED: [&str; 5] = ["clouds", "frost", "seeds", "ribbons", "jars"];

/// Star seeds on the board at once.
const LIVE_SEEDS: usize = 2;

/// Charges that burst a mana jar.
const JAR_FULL: u8 = 6;

/// (cell, layers left) per blocker hit.
type Hits = Vec<(usize, u8)>;

impl Game {
    pub(crate) fn place_blockers(&mut self, level: &Level) {
        for (i, t) in level.tiles.iter().enumerate() {
            if let Some(n @ 1..=3) = t.to_digit(10) {
                self.cells[i] = Cell::Cloud(n as u8);
            } else if *t == '&' {
                self.cells[i] = Cell::Ribbon(0); // the deal picks its colour
            } else if let Some(c) = "roygbp".find(*t) {
                self.cells[i] = Cell::Jar(c as u8, 0);
            }
        }
        self.frost = if level.frost.is_empty() { vec![0; self.cells.len()] } else { level.frost.clone() };
        self.blocker_goals = level.blocker_goals.iter().map(|g| g.0).filter(|g| PLAYED.contains(g)).collect();
        self.seed_goal = level.blocker_goals.iter().find(|g| g.0 == "seeds").map_or(0, |g| g.1);
        // grid seeds past the cap (or the goal) stay plain cells; the rest drop in later
        let cap = LIVE_SEEDS.min(self.seed_goal as usize);
        for i in (0..self.cells.len()).filter(|&i| level.tiles[i] == '*').take(cap) {
            self.cells[i] = Cell::Seed;
            self.seeds_dropped += 1;
        }
    }

    /// Star seeds sitting on the lowest open cell of their column.
    pub(crate) fn bottom_seeds(&self) -> Vec<usize> {
        (0..self.w)
            .filter_map(|x| (0..self.h).rev().map(|y| y * self.w + x).find(|&i| !self.cells[i].is_fixed()))
            .filter(|&i| self.cells[i] == Cell::Seed)
            .collect()
    }

    /// Take the bottom seeds off the board (gravity refills their cells) and count them.
    pub(crate) fn collect_seeds(&mut self) -> Vec<usize> {
        let seeds = self.bottom_seeds();
        for &i in &seeds {
            self.cells[i] = Cell::Empty;
        }
        self.seeds_collected += seeds.len() as u32;
        seeds
    }

    /// Turn freshly spawned `tops` (one per column) into seeds while fewer than the cap are live
    /// and the goal hasn't spawned them all.
    pub(crate) fn drop_seeds(&mut self, mut tops: Vec<usize>) {
        let mut live = self.cells.iter().filter(|&&c| c == Cell::Seed).count();
        while live < LIVE_SEEDS && self.seeds_dropped < self.seed_goal && !tops.is_empty() {
            let i = tops.swap_remove(self.rng.below(tops.len() as u32) as usize);
            self.cells[i] = Cell::Seed;
            self.seeds_dropped += 1;
            live += 1;
        }
    }

    /// Cloud and frost layers, star seeds, ribbons and jar charges still to clear for the level's blocker goals.
    pub fn blockers_left(&self) -> u32 {
        let layers = |g: &str| -> u32 {
            match g {
                "clouds" => self.cells.iter().map(|c| if let Cell::Cloud(n) = c { *n as u32 } else { 0 }).sum(),
                "seeds" => self.seed_goal.saturating_sub(self.seeds_collected),
                "ribbons" => self.cells.iter().filter(|c| matches!(c, Cell::Ribbon(_))).count() as u32,
                "jars" => self.cells.iter().map(|c| if let Cell::Jar(_, n) = c { (JAR_FULL - n) as u32 } else { 0 }).sum(),
                _ => self.frost.iter().map(|&f| f as u32).sum(),
            }
        };
        self.blocker_goals.iter().map(|g| layers(g)).sum()
    }

    /// One wave's hits. Each cloud next to a `matched` cell or in a blast loses one layer, however
    /// often it's hit; frost under each `cleared` cell loses one. Returns (cell, layers left) of each.
    pub(crate) fn hit_blockers(&mut self, matched: &[usize], mut blasted: Vec<usize>, cleared: &[usize]) -> (Hits, Hits) {
        for &i in matched {
            blasted.extend(self.near(i).filter(|&j| matches!(self.cells[j], Cell::Cloud(_))));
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

    /// Each `matched` piece of a jar's colour next to it adds one charge; a full jar bursts.
    /// Blasts never fill jars. Returns (cell, charges) of each jar filled, `JAR_FULL` = burst.
    pub(crate) fn fill_jars(&mut self, matched: &[usize]) -> Hits {
        let mut out = Vec::new();
        for j in 0..self.cells.len() {
            let Cell::Jar(c, n) = self.cells[j] else { continue };
            let add = self.near(j).filter(|i| matched.contains(i) && self.cells[*i].color() == Some(c)).count() as u8;
            if add > 0 {
                let n = (n + add).min(JAR_FULL);
                self.cells[j] = if n == JAR_FULL { Cell::Empty } else { Cell::Jar(c, n) };
                out.push((j, n));
            }
        }
        out
    }

    /// The up to 4 orthogonal neighbours of `i`.
    fn near(&self, i: usize) -> impl Iterator<Item = usize> {
        let (w, x, y) = (self.w, i % self.w, i / self.w);
        [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < self.h).then(|| i + w)].into_iter().flatten()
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

    const S: Cell = Cell::Seed;

    #[test]
    fn a_seed_is_collected_on_reaching_the_bottom() {
        // R R R along the bottom row under a seed: it falls to (3,6), then the next wave collects it
        let mut g = board(&format!("goal seeds 1
grid
{}", ROWS.repeat(7)), &[(38, S), (44, R), (45, R), (46, R)]);
        g.seeds_dropped = 1; // the hand-placed one, so no more drop in
        assert_eq!(g.blockers_left(), 1);
        let s = g.match_wave(&[]).unwrap();
        assert!(s.falls.contains(&(38, 45)) && s.seeds.is_empty());
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.seeds, g.seeds_collected, g.blockers_left()), (vec![45], 1, 0));
        assert!(g.cells.iter().all(|&c| c != S));
    }

    #[test]
    fn a_seed_above_a_hole_is_collected_there() {
        // column 3 ends in a hole, so the seed one cell above it sits on the lowest open cell
        let mut g = board(&format!("goal seeds 1\ngrid\n{}...#...\n", ROWS.repeat(6)), &[(38, S)]);
        g.seeds_dropped = 1;
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.seeds, g.seeds_collected, g.cells[45]), (vec![38], 1, Cell::Hole));
    }

    #[test]
    fn a_re_deal_keeps_the_seeds_in_place() {
        let mut g = board(&format!("goal seeds 2\ngrid\n{}", ROWS.repeat(7)), &[(3, S), (24, S)]);
        g.redeal();
        let seeds: Vec<usize> = (0..49).filter(|&i| g.cells[i] == S).collect();
        assert_eq!(seeds, vec![3, 24]);
        assert!(g.cells.iter().all(|c| c.is_piece()));
    }

    #[test]
    fn seeds_are_never_blasted() {
        // a Row clearer matched on row 3 sweeps past the seed at (6,3)
        let mut g = board(&format!("goal seeds 1
grid
{}", ROWS.repeat(7)), &[(21, Cell::Special(0, Power::Row)), (22, R), (23, R), (27, S)]);
        let s = g.match_wave(&[]).unwrap();
        assert!(!s.cleared.contains(&27) && s.after[27] == S);
    }

    #[test]
    fn at_most_two_seeds_drop_in_until_the_goal_has_spawned() {
        let mut g = board(&format!("goal seeds 3
grid
{}", ROWS.repeat(7)), &[]);
        let live = |g: &Game| g.cells.iter().filter(|&&c| c == S).count();
        g.drop_seeds((0..7).collect());
        assert_eq!((live(&g), g.seeds_dropped), (2, 2)); // capped at 2 live
        g.cells.iter_mut().filter(|c| **c == S).for_each(|c| *c = R);
        g.drop_seeds((0..7).collect());
        assert_eq!((live(&g), g.seeds_dropped), (1, 3)); // the goal's last one
        g.cells.iter_mut().filter(|c| **c == S).for_each(|c| *c = R);
        g.drop_seeds((0..7).collect());
        assert_eq!(live(&g), 0); // all 3 have spawned
    }

    #[test]
    fn a_ribbon_matches_and_unties_but_never_swaps() {
        let mut g = board(&format!("goal ribbons\ngrid\n{}...&...\n{}", ROWS.repeat(2), ROWS.repeat(4)), &[(16, R), (17, Cell::Ribbon(0)), (18, R)]);
        assert_eq!(g.blockers_left(), 1);
        assert!(g.swap(17, 10).is_none() && g.swap(17, 24).is_none());
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.ribbons, vec![17]);
        assert!(s.cleared.contains(&17) && g.cells[17].is_piece());
        assert_eq!((g.blockers_left(), g.cleared[0]), (0, 3)); // the tied gem counts for its colour
    }

    #[test]
    fn a_ribbon_holds_while_gems_fall_past_and_a_blast_unties_it() {
        let mut g = board(&format!("goal ribbons\ngrid\n{}...&...\n{}", ROWS.repeat(3), ROWS.repeat(3)), &[(24, Cell::Ribbon(1)), (30, R), (31, R), (32, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert!(s.falls.contains(&(17, 31)) && s.ribbons.is_empty());
        assert_eq!(g.cells[24], Cell::Ribbon(1));
        // a Row clearer matched down column 6 sweeps row 3
        for (i, c) in [(27, Cell::Special(0, Power::Row)), (34, R), (41, R)] {
            g.cells[i] = c;
        }
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.ribbons, g.blockers_left()), (vec![24], 0));
    }

    #[test]
    fn the_moon_pin_unties_a_ribbon_but_skips_a_jar() {
        let level = format!("goal ribbons\ngoal jars\ngrid\n{}..&r...\n{}", ROWS.repeat(3), ROWS.repeat(3));
        let mut g = board(&level, &[]);
        assert!(g.pin(24).is_none());
        assert_eq!(g.pin(23).unwrap()[0].ribbons, vec![23]);
    }

    #[test]
    fn ribbons_are_dealt_without_ready_made_matches() {
        let level = parse(&format!("moves 20\ncolors 3\ngoal ribbons\ngrid\n&&&&&&&\n{}&&&&&&&\n", ROWS.repeat(3))).unwrap();
        for seed in 0..30 {
            let g = Game::new(&level, seed);
            assert!(g.matches().is_empty());
            assert_eq!(g.blockers_left(), 14);
        }
    }

    #[test]
    fn a_jar_fills_only_from_its_colour_matched_next_to_it() {
        // a red jar above and an orange jar below the middle of R R R on row 4
        let level = format!("goal jars\ngrid\n{}...r...\n{}...o...\n{}", ROWS.repeat(3), ROWS, ROWS);
        let mut g = board(&level, &[(30, R), (31, R), (32, R)]);
        assert_eq!(g.blockers_left(), 12);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.jars, vec![(24, 1)]);
        assert_eq!((g.cells[24], g.cells[38]), (Cell::Jar(0, 1), Cell::Jar(1, 0)));
        assert!(s.falls.contains(&(17, 31))); // gravity passes jars like a hole
    }

    #[test]
    fn blasts_never_fill_a_jar() {
        // a Row clearer matched down column 6 sweeps row 3, clearing the red gem beside the jar
        let level = format!("goal jars\ngrid\n{}...r...\n{}", ROWS.repeat(3), ROWS.repeat(3));
        let mut g = board(&level, &[(25, R), (27, Cell::Special(0, Power::Row)), (34, R), (41, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert!(s.cleared.contains(&25) && s.jars.is_empty());
        assert_eq!(g.cells[24], Cell::Jar(0, 0));
    }

    #[test]
    fn a_jar_bursts_at_six() {
        let level = format!("goal jars\ngrid\n{}...r...\n{}", ROWS.repeat(3), ROWS.repeat(3));
        let mut g = board(&level, &[(24, Cell::Jar(0, 5)), (30, R), (31, R), (32, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.jars, g.blockers_left()), (vec![(24, 6)], 0));
        assert!(g.cells[24].is_piece() && g.won());
    }

    #[test]
    fn a_seed_level_plays_out_within_the_rules() {
        let level = parse(&format!("moves 60
colors 4
goal seeds 5
grid
.*.*.*.
{}", ROWS.repeat(6))).unwrap();
        let mut g = Game::new(&level, 4);
        assert_eq!(g.cells.iter().filter(|&&c| c == S).count(), 2); // the grid's third seed waits
        while !g.over() {
            let (a, b) = g.legal_moves()[0];
            for s in g.swap(a, b).unwrap() {
                assert!(s.after.iter().filter(|&&c| c == S).count() <= 2);
            }
            let live = g.cells.iter().filter(|&&c| c == S).count() as u32;
            assert_eq!(live + g.seeds_collected, g.seeds_dropped);
            assert!(g.seeds_dropped <= 5);
        }
    }

    #[test]
    fn two_same_colour_jars_beside_one_match_both_charge() {
        // red jars above and below the middle of R R R on row 4
        let level = format!("goal jars\ngrid\n{}...r...\n{}...r...\n{}", ROWS.repeat(3), ROWS, ROWS);
        let mut g = board(&level, &[(30, R), (31, R), (32, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.jars, vec![(24, 1), (38, 1)]);
        assert_eq!((g.cells[24], g.cells[38]), (Cell::Jar(0, 1), Cell::Jar(0, 1)));
    }

    #[test]
    fn a_matched_ribbon_charges_a_jar_of_its_colour() {
        let level = format!("goal jars\ngrid\n{}...r...\n{}", ROWS.repeat(3), ROWS.repeat(3));
        let mut g = board(&level, &[(30, R), (31, Cell::Ribbon(0)), (32, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.ribbons, s.jars), (vec![31], vec![(24, 1)]));
    }
}
