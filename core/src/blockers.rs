//! Gloom clouds (grid `1` `2` `3`), frost (the `frost` grid), star seeds (grid `*`), hex ribbons
//! (grid `&`), mana jars (grid `r o y g b p`), hex stones (`x`), hex brambles (`v`) and invader towers (2x2 `T`).
//! Rules: design/levels.md § The elements.
use crate::items::{C, D};
use crate::{Cell, Game, Level, Power, Step};

/// Star seeds on the board at once.
const LIVE_SEEDS: usize = 2;

/// Charges that burst a mana jar.
const JAR_FULL: u8 = 6;

/// Hits that topple an invader tower.
const TOWER_HITS: u8 = 8;

/// (cell, layers left) per blocker hit.
type Hits = Vec<(usize, u8)>;

/// A wave that hits any blocker.
pub fn first_hit(s: &Step) -> bool {
    [s.clouds.len(), s.frost.len(), s.ribbons.len(), s.jars.len(), s.stones.len(), s.brambles.len(), s.towers.len()].iter().any(|&n| n > 0)
}

impl Game {
    pub(crate) fn place_blockers(&mut self, level: &Level) {
        for (i, t) in level.tiles.iter().enumerate() {
            if let Some(n @ 1..=3) = t.to_digit(10) {
                self.cells[i] = Cell::Cloud(n as u8);
            } else if *t == '&' {
                self.cells[i] = Cell::Ribbon(0); // the deal picks its colour
            } else if let Some(c) = crate::level::JARS.find(*t) {
                self.cells[i] = Cell::Jar(c as u8, 0);
            } else if *t == 'x' {
                self.cells[i] = Cell::Stone;
            } else if *t == 'v' {
                self.cells[i] = Cell::Bramble;
            } else if *t == 'T' && self.cells[i] == Cell::Empty {
                // an unclaimed 'T' is a tower's top-left; the parser checked its 2x2 block
                for (k, j) in self.tower_cells(i).enumerate() {
                    self.cells[j] = Cell::Tower(TOWER_HITS, k as u8);
                }
            }
        }
        self.frost = if level.frost.is_empty() { vec![0; self.cells.len()] } else { level.frost.clone() };
        self.blocker_goals = level.blocker_goals.iter().map(|g| g.0).collect();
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

    /// The level's blocker goals, in level-file order.
    pub fn blocker_goals(&self) -> &[&'static str] {
        &self.blocker_goals
    }

    /// Layers (seeds, ribbons, jar charges, stones, brambles, tower hits) still to clear for one blocker goal.
    pub fn blocker_left(&self, g: &str) -> u32 {
        match g {
            "clouds" => self.cells.iter().map(|c| if let Cell::Cloud(n) = c { *n as u32 } else { 0 }).sum(),
            "seeds" => self.seed_goal.saturating_sub(self.seeds_collected),
            "ribbons" => self.cells.iter().filter(|c| matches!(c, Cell::Ribbon(_))).count() as u32,
            "jars" => self.cells.iter().map(|c| if let Cell::Jar(_, n) = c { (JAR_FULL - n) as u32 } else { 0 }).sum(),
            "stones" => self.cells.iter().filter(|&&c| c == Cell::Stone).count() as u32,
            "brambles" => self.cells.iter().filter(|&&c| c == Cell::Bramble).count() as u32,
            "towers" => self.cells.iter().map(|c| if let Cell::Tower(n, 0) = c { *n as u32 } else { 0 }).sum(),
            _ => self.frost.iter().map(|&f| f as u32).sum(),
        }
    }

    /// Drops every blocker goal, so a level is won on its colour goals alone (the SIGILS_END=win shot hook).
    pub fn clear_blocker_goals(&mut self) {
        self.blocker_goals.clear();
    }

    /// Cloud and frost layers, star seeds, ribbons, jar charges, stones, brambles and tower hits still to
    /// clear for the level's blocker goals.
    pub fn blockers_left(&self) -> u32 {
        self.blocker_goals.iter().map(|g| self.blocker_left(g)).sum()
    }

    /// A blocker lesson's swap (`sure_blocker_swap`). When the deal has none, plants one (#699): a 3-in-a-row one swap
    /// makes beside a blocker, and for a stone, which only a blast breaks, with a bomb in it. Plants only plain gems
    /// and that power, so the goals stay as dealt. None when nothing fits.
    pub fn teach_blocker(&mut self) -> Option<(usize, usize)> {
        if let Some(m) = self.sure_blocker_swap() {
            return Some(m); // also a lesson re-entered before its swap, which finds the planted one
        }
        let first = if self.blocker_goals.contains(&"stones") { Cell::Special(0, Power::Bomb) } else { C };
        let hits = |g: &Game, a: usize, b: usize| g.clone().swap(a, b).is_some_and(|s| first_hit(&s[0]));
        let m = self.plant(&[(0, 0, first), (1, 0, C), (2, 0, D), (2, 1, C)], [(2, 0), (2, 1)], hits)?;
        self.sure_blocker_swap().or(Some(m))
    }

    /// The star seed lesson's swap (#699): one whose first match drops a seed toward the bottom. None on the board:
    /// plants a 3-in-a-row one swap makes under one. None when nothing fits.
    pub fn teach_seed(&mut self) -> Option<(usize, usize)> {
        let drops = |g: &Game, a: usize, b: usize| {
            // the seed stays put in the swap, so a first-wave fall from its cell is the seed falling
            let still = g.cells[a] != Cell::Seed && g.cells[b] != Cell::Seed;
            still && g.clone().swap(a, b).is_some_and(|steps| steps[0].falls.iter().any(|&(f, _)| g.cells[f] == Cell::Seed))
        };
        let found = self.legal_moves().into_iter().find(|&(a, b)| drops(self, a, b));
        found.or_else(|| self.plant(&[(0, 0, C), (1, 0, C), (2, 0, D), (2, 1, C)], [(2, 0), (2, 1)], drops))
    }

    /// A swap that clears exactly one layer, so the rule can be repeated and copied. Its own match must hit a blocker
    /// (a cascade's hit is refill luck, #699); the refill is unknown, so each swap is judged on 8 peeks and must clear
    /// at least one layer on every peek; then fewest peeks that clear other than one, the smallest clear, fewest
    /// cascades and nearest mid-board. None when no swap reliably clears.
    fn sure_blocker_swap(&self) -> Option<(usize, usize)> {
        let (w, h) = (self.w as i32, (self.cells.len() / self.w) as i32);
        let off = |i: usize| (2 * (i % self.w) as i32 - w + 1).abs() + (2 * (i / self.w) as i32 - h + 1).abs();
        let before = self.blockers_left();
        self.legal_moves()
            .into_iter()
            .filter_map(|(a, b)| {
                let hits: Vec<(u32, bool)> = (0..8)
                    .map(|k| {
                        let mut t = self.peek(k);
                        let steps = t.swap(a, b)?;
                        first_hit(&steps[0]).then_some((before.saturating_sub(t.blockers_left()), steps.len() > 1))
                    })
                    .collect::<Option<_>>()?;
                let most = hits.iter().map(|h| h.0).max()?;
                let misses = hits.iter().filter(|h| h.0 != 1).count();
                hits.iter().all(|h| h.0 >= 1).then_some(((misses, most, hits.iter().filter(|h| h.1).count(), off(a) + off(b)), (a, b)))
            })
            .min_by_key(|&(k, _)| k)
            .map(|(_, m)| m)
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

    /// One wave's hits on stones, brambles and towers, which it takes out of `blasted` (clouds stay).
    /// A stone breaks only in a blast; a bramble is cut by an adjacent match or a blast; a tower loses one
    /// hit per wave however many of its cells are touched. Returns stones broken, brambles cut and
    /// (tower's top-left, hits left) of each tower hit.
    pub(crate) fn hit_hexes(&mut self, matched: &[usize], blasted: &mut Vec<usize>) -> (Vec<usize>, Vec<usize>, Hits) {
        let mut hit: Vec<usize> = matched.iter().flat_map(|&i| self.near(i)).filter(|&j| matches!(self.cells[j], Cell::Bramble | Cell::Tower(..))).collect();
        hit.extend(blasted.iter().copied().filter(|&i| !matches!(self.cells[i], Cell::Cloud(_))));
        blasted.retain(|&i| matches!(self.cells[i], Cell::Cloud(_)));
        for i in hit.iter_mut() {
            if let Cell::Tower(_, k) = self.cells[*i] {
                *i -= (k % 2) as usize + (k / 2) as usize * self.w;
            }
        }
        hit.sort();
        hit.dedup();
        let (mut stones, mut brambles, mut towers) = (Vec::new(), Vec::new(), Vec::new());
        for i in hit {
            match self.cells[i] {
                Cell::Stone => stones.push(i),
                Cell::Bramble => brambles.push(i),
                Cell::Tower(n, _) => {
                    for (k, j) in self.tower_cells(i).enumerate() {
                        self.cells[j] = if n > 1 { Cell::Tower(n - 1, k as u8) } else { Cell::Empty };
                    }
                    towers.push((i, n - 1));
                    continue;
                }
                _ => unreachable!(),
            }
            self.cells[i] = Cell::Empty;
        }
        (stones, brambles, towers)
    }

    /// After a move that cut no bramble, one bramble grows into a random adjacent plain gem (never a
    /// power piece, seed, ribbon or blocker). It shows on the move's last wave.
    pub(crate) fn grow_bramble(&mut self, steps: &mut [Step]) {
        if steps.iter().any(|s| !s.brambles.is_empty()) {
            return;
        }
        let spots: Vec<(usize, usize)> = (0..self.cells.len())
            .filter(|&i| self.cells[i] == Cell::Bramble)
            .flat_map(|i| self.near(i).filter(|&j| matches!(self.cells[j], Cell::Gem(_))).map(move |j| (i, j)))
            .collect();
        let Some(last) = steps.last_mut().filter(|_| !spots.is_empty()) else { return };
        let (from, to) = spots[self.rng.below(spots.len() as u32) as usize];
        self.cells[to] = Cell::Bramble;
        (last.after[to], last.grew) = (Cell::Bramble, Some((from, to)));
    }

    /// The tower's 4 cells from its top-left `i`, in corner order.
    fn tower_cells(&self, i: usize) -> impl Iterator<Item = usize> {
        [i, i + 1, i + self.w, i + self.w + 1].into_iter()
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
    fn a_stone_ignores_matches_and_a_blast_breaks_it() {
        let level = format!("goal stones\ngrid\n{}...x...\n{}", ROWS.repeat(3), ROWS.repeat(3));
        let mut g = board(&level, &[(16, R), (17, R), (18, R)]);
        let s = g.match_wave(&[]).unwrap();
        assert!(s.stones.is_empty() && g.cells[24] == Cell::Stone);
        // a Row clearer matched down column 6 sweeps row 3
        for (i, c) in [(27, Cell::Special(0, Power::Row)), (34, R), (41, R)] {
            g.cells[i] = c;
        }
        let s = g.match_wave(&[]).unwrap();
        assert_eq!((s.stones, g.blockers_left()), (vec![24], 0));
        assert!(g.cells[24].is_piece());
    }

    /// A bramble at (3,6) and R R _ / _ _ R on rows 0-1: swapping (2,1) up matches far from it.
    fn bramble_board(seed: u64, set: &[(usize, Cell)]) -> Game {
        let mut g = board(&format!("goal brambles\ngrid\n{}...v...\n", ROWS.repeat(6)), &[(0, R), (1, R), (9, R)]);
        set.iter().for_each(|&(i, c)| g.cells[i] = c);
        g.rng = crate::Rng::new(seed);
        g
    }

    #[test]
    fn bramble_growth_is_deterministic_per_seed() {
        let grew = |seed| bramble_board(seed, &[]).swap(9, 2).unwrap().last().unwrap().grew;
        let spots: Vec<_> = (0..20).map(|seed| grew(seed).expect("no bramble was cut, so one grows")).collect();
        assert!(spots.iter().all(|&(from, to)| from == 45 && [38, 44, 46].contains(&to)));
        assert!(spots.iter().any(|s| *s != spots[0]), "the seeded RNG picks the cell");
        assert_eq!(spots, (0..20).map(|seed| grew(seed).unwrap()).collect::<Vec<_>>());
        let mut g = bramble_board(3, &[]);
        g.swap(9, 2).unwrap();
        assert_eq!((g.cells[spots[3].1], g.blockers_left()), (Cell::Bramble, 2));
    }

    #[test]
    fn a_cut_bramble_does_not_grow_and_none_grows_over_blockers() {
        // R R R on row 5 lands over the bramble
        let mut g = bramble_board(1, &[(37, R), (31, R), (39, R)]);
        let steps = g.swap(31, 38).unwrap();
        assert_eq!((steps[0].brambles.clone(), steps.last().unwrap().grew), (vec![45], None));
        // walled in by a seed, a stone and a jar, it has nowhere to grow
        let mut g = bramble_board(1, &[(38, Cell::Seed), (44, Cell::Stone), (46, Cell::Jar(0, 0))]);
        assert_eq!(g.swap(9, 2).unwrap().last().unwrap().grew, None);
    }

    #[test]
    fn growth_that_leaves_no_legal_move_shuffles() {
        // bramble (0), stone below it, so it can only grow onto the R at 1; R _ R R on row 0 is the one move: swap 1,2
        let mut g = board(&format!("goal brambles\ngrid\nv......\nx......\n{}", ROWS.repeat(5)), &[(1, R), (3, R), (4, R)]);
        g.cells.iter_mut().enumerate().filter(|(i, c)| *i > 4 && c.is_piece()).for_each(|(i, c)| *c = Cell::Gem(1 + ((i % 7 + 2 * (i / 7)) % 3) as u8));
        assert_eq!(g.legal_moves(), vec![(1, 2)]);
        let mut steps = vec![crate::Step { after: g.cells.clone(), ..Default::default() }];
        g.grow_bramble(&mut steps);
        g.unstick(&mut steps);
        assert_eq!((steps[0].grew, g.cells[0], g.cells[1], g.cells[7]), (Some((0, 1)), Cell::Bramble, Cell::Bramble, Cell::Stone));
        assert_eq!(steps.len(), 2);
        assert!(steps[1].reshuffled && steps[1].grew.is_none());
        assert!(!g.legal_moves().is_empty());
    }

    #[test]
    fn a_cascade_that_leaves_a_dead_board_grows_on_the_wave_then_shuffles_once() {
        // open cells: 0..=3 on row 0 and 7 below 0; the bramble at 4 can only take 3. Swap 0,7 matches 0..=2.
        let text = format!("goal brambles
grid
....v##
.######
{}", "#######
".repeat(5));
        let mut hit = false;
        for seed in 0..500 {
            let mut g = board(&text, &[(0, Cell::Gem(1)), (1, R), (2, R), (3, Cell::Gem(2)), (7, R)]);
            g.rng = crate::Rng::new(seed);
            // only seeds whose refill leaves a dead board before the bramble grows
            let mut probe = g.clone();
            probe.cells.swap(0, 7);
            let first = probe.match_wave(&[7, 0]);
            probe.cascade(first.into_iter().collect());
            if !probe.legal_moves().is_empty() || probe.cells[3] != Cell::Gem(2) {
                continue;
            }
            let steps = g.swap(0, 7).unwrap();
            let n = steps.len();
            if !steps[n - 1].reshuffled {
                continue; // the shuffle couldn't make a move, so it re-dealt
            }
            assert_eq!(steps[n - 2].grew, Some((4, 3)));
            assert!(steps[n - 1].grew.is_none());
            assert_eq!(steps.iter().filter(|s| s.reshuffled).count(), 1);
            hit = true;
        }
        assert!(hit);
    }

    #[test]
    fn a_tower_takes_one_hit_per_wave() {
        // a 2x2 tower on rows 2-3, columns 2-3, with a match touching it above and another below
        let level = format!("goal towers\ngrid\n{}..TT...\n..TT...\n{}", ROWS.repeat(2), ROWS.repeat(3));
        let mut g = board(&level, &[(8, R), (9, R), (10, R), (29, R), (30, R), (31, R)]);
        assert_eq!((g.cells[16], g.cells[24], g.blockers_left()), (Cell::Tower(8, 0), Cell::Tower(8, 3), 8));
        let s = g.match_wave(&[]).unwrap();
        assert_eq!(s.towers, vec![(16, 7)]);
        assert_eq!((g.cells[17], g.cells[23], g.blockers_left()), (Cell::Tower(7, 1), Cell::Tower(7, 2), 7));
        // a Col clearer down column 2 blasts two of its cells while its match on row 1 touches the tower: still one hit
        for (i, c) in [(8, R), (9, Cell::Special(0, Power::Col)), (10, R)] {
            g.cells[i] = c;
        }
        assert_eq!(g.match_wave(&[]).unwrap().towers, vec![(16, 6)]);
        // the last hit topples it and frees its cells
        (16..18).chain(23..25).for_each(|i| if let Cell::Tower(_, k) = g.cells[i] { g.cells[i] = Cell::Tower(1, k) });
        assert_eq!(g.pin(24).unwrap()[0].towers, vec![(16, 0)]);
        assert!([16, 17, 23, 24].iter().all(|&i| g.cells[i].is_piece()) && g.won());
    }

    #[test]
    fn items_hit_stones_brambles_and_towers_like_a_blast() {
        // on the top row, so nothing falls into a cascade
        let level = format!("goal stones\ngoal brambles\ngoal towers\ngrid\nx.v....\n{}....TT.\n....TT.\n{}", ROWS, ROWS.repeat(3));
        let mut g = board(&level, &[]);
        assert_eq!(g.pin(0).unwrap()[0].stones, vec![0]);
        assert_eq!(g.pin(2).unwrap()[0].brambles, vec![2]);
        assert_eq!(g.pin(25).unwrap()[0].towers, vec![(18, 7)]);
        // the shooting star sweeps row 2 through the tower's top: one hit
        let s = g.shooting_star(14).unwrap();
        assert_eq!(s[0].towers, vec![(18, 6)]);
        assert_eq!(g.moves_left, 20);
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

    #[test]
    fn a_blocker_lesson_skips_a_swap_that_clears_only_by_refill_luck() {
        // left: R R R in row 5 clears nothing itself, but a red refill at the top can cascade into the cloud at 8;
        // right: R R R in row 4 always clears the two clouds above it
        let level = format!("goal clouds\ngrid\n{ROWS}.1.....\n{ROWS}....11.\n{}", ROWS.repeat(3));
        let mut g = board(&level, &[]);
        for (i, c) in g.cells.iter_mut().enumerate().filter(|(_, c)| c.is_piece()) {
            *c = Cell::Gem(1 + ((i % 7 + 2 * (i / 7)) % 4) as u8); // no swap matches
        }
        for i in [0, 7, 36, 37, 42, 32, 33, 41] {
            g.cells[i] = R;
        }
        assert_eq!(g.teach_blocker(), Some((34, 41)));
    }

    #[test]
    fn a_blocker_lesson_swap_clears_exactly_one_layer() {
        let cleared = |g: &Game, (a, b): (usize, usize)| {
            let mut t = g.clone();
            t.swap(a, b).unwrap();
            g.blockers_left().saturating_sub(t.blockers_left())
        };
        let one = |g: &Game, p| cleared(g, p) == 1;
        for n in [11, 17, 24, 25, 37, 43, 49, 56, 64, 73] {
            let level = parse(&std::fs::read_to_string(format!("{}/../levels/{n:04}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            let (mut possible, mut hit) = (0, 0);
            for seed in 0..20 {
                let mut g = Game::new(&level, seed);
                let dealt = g.clone();
                let pick = g.teach_blocker();
                // a swap on the deal that clears exactly one on every peek; the real refill is another deal, so a hit is likely, not certain
                let exists = dealt.legal_moves().into_iter().any(|(a, b)| {
                    (0..8).all(|k| {
                        let mut t = dealt.peek(k);
                        t.swap(a, b).is_some() && dealt.blockers_left().saturating_sub(t.blockers_left()) == 1
                    })
                });
                possible += exists as u32;
                hit += pick.is_some_and(|p| exists && one(&g, p)) as u32;
                // no sure swap on the deal: it plants one (#699), which really clears a layer
                let pick = pick.unwrap_or_else(|| panic!("level {n} seed {seed}: no lesson swap"));
                assert!(cleared(&g, pick) >= 1, "level {n} seed {seed}: {pick:?} clears none");
            }
            eprintln!("level {n}: exactly one on {hit}/{possible} seeds");
            assert!(hit * 5 >= possible * 4, "level {n}: {hit}/{possible}");
        }
    }
}
