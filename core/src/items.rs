//! Satchel items (design/levels.md § Satchel). In-level items are actions next to `swap`: each returns
//! the cascade's `Step`s and never touches `moves_left`. Pre-level charms turn a dealt gem into a power piece.
use crate::{Cell, Game, Power, Step};

/// `Game::plant`'s two colours.
pub(crate) const C: Cell = Cell::Gem(0);
pub(crate) const D: Cell = Cell::Gem(1);

impl Game {
    /// Moon pin: clears the piece or ribbon at `i` (a power piece goes off), or hits the blocker there like a
    /// one-cell blast: a cloud or tower loses one layer, a stone breaks, a bramble is cut.
    /// None on a hole, a star seed or a jar, or once the level is over.
    pub fn pin(&mut self, i: usize) -> Option<Vec<Step>> {
        let target = |c: &Cell| matches!(c, Cell::Gem(_) | Cell::Special(..) | Cell::Cloud(_) | Cell::Ribbon(_) | Cell::Stone | Cell::Bramble | Cell::Tower(..));
        if self.over() || !target(self.cells.get(i)?) {
            return None;
        }
        let first = self.wave(vec![i], Vec::new(), false);
        Some(self.settle(vec![first]))
    }

    /// The spare-sparks finale (#1138): sets off the piece at `i` on a won board, with no `over()` check and no unstick.
    /// The cascade stops after `depth` waves, so a long chain cannot run the finale out of time; the finale's copy is only shown.
    pub fn finale_fire(&mut self, i: usize, depth: usize) -> Vec<Step> {
        let mut steps = vec![self.wave(vec![i], Vec::new(), false)];
        while steps.len() < depth {
            let Some(step) = self.match_wave(&[]) else { break };
            steps.push(step);
        }
        steps
    }

    /// Fairy swap: swaps two adjacent pieces even when that makes no match. Combos go off as in `swap`.
    pub fn fairy_swap(&mut self, a: usize, b: usize) -> Option<Vec<Step>> {
        if self.over() || a.max(b) >= self.cells.len() || !self.adjacent(a, b) || !self.cells[a].is_piece() || !self.cells[b].is_piece() {
            return None;
        }
        self.cells.swap(a, b);
        let seed = self.power_swap(a, b);
        let first = self.first_wave(a, b, seed);
        Some(self.settle(first.into_iter().collect()))
    }

    /// Shooting star: clears the whole row of cell `i`, like a Row clearer that is not on the board.
    pub fn shooting_star(&mut self, i: usize) -> Option<Vec<Step>> {
        if self.over() || i >= self.cells.len() {
            return None;
        }
        let row = self.area(i, Power::Row);
        if row.is_empty() {
            return None;
        }
        let first = self.wave(row, Vec::new(), false);
        Some(self.settle(vec![first]))
    }

    /// Teacup twirl: shuffles every gem and power piece among their cells (seeds and blockers stay),
    /// retrying for a board with no ready match and a legal move. The first step's `falls` is the shuffle.
    pub fn twirl(&mut self) -> Option<Vec<Step>> {
        if self.over() {
            return None;
        }
        let first = self.shuffle();
        Some(self.settle(vec![first]))
    }

    /// Shuffles every gem and power piece among their cells (seeds and blockers stay), retrying for a
    /// board with no ready match and a legal move. The step's `falls` carry each moved piece.
    fn shuffle(&mut self) -> Step {
        let at: Vec<usize> = (0..self.cells.len()).filter(|&i| matches!(self.cells[i], Cell::Gem(_) | Cell::Special(..))).collect();
        let before = self.cells.clone();
        let mut order = at.clone();
        for _ in 0..100 {
            for k in (1..order.len()).rev() {
                order.swap(k, self.rng.below(k as u32 + 1) as usize);
            }
            for (&to, &from) in at.iter().zip(&order) {
                self.cells[to] = before[from];
            }
            if self.matches().is_empty() && !self.legal_moves().is_empty() {
                break;
            }
        }
        let falls = at.iter().zip(&order).map(|(&to, &from)| (from, to)).filter(|(f, t)| f != t).collect();
        Step { falls, after: self.cells.clone(), ..Default::default() }
    }

    /// A pre-level charm: turns a random plain gem into power `p` (a Row asks for a comet, which comes
    /// out as a Row or Col clearer at random). Returns the cell, or None when no plain gem is left.
    pub fn charm(&mut self, p: Power) -> Option<usize> {
        let plain: Vec<usize> = (0..self.cells.len()).filter(|&i| matches!(self.cells[i], Cell::Gem(_))).collect();
        if plain.is_empty() {
            return None;
        }
        let i = plain[self.rng.below(plain.len() as u32) as usize];
        let p = if p == Power::Row && self.rng.below(2) == 1 { Power::Col } else { p };
        let c = self.cells[i].color().unwrap_or(0);
        self.cells[i] = Cell::Special(if p == Power::Star { 0 } else { c }, p);
        Some(i)
    }

    /// The tutorial's charm (#428): puts power `p` on the plain gem where it teaches best and returns
    /// (that cell, the swap that fires it), the swap whose cascade clears the most. None when no swap can fire it.
    pub fn teach_charm(&mut self, p: Power) -> Option<(usize, (usize, usize))> {
        let powers: &[Power] = if p == Power::Row { &[Power::Row, Power::Col] } else { &[p] };
        let mut best: Option<(usize, usize, Cell, (usize, usize))> = None; // (cleared, cell, piece, swap)
        for i in (0..self.cells.len()).filter(|&i| matches!(self.cells[i], Cell::Gem(_))) {
            for &q in powers {
                let mut g = self.clone();
                let piece = Cell::Special(if q == Power::Star { 0 } else { self.cells[i].color().unwrap_or(0) }, q);
                g.cells[i] = piece;
                for (a, b) in g.legal_moves().into_iter().filter(|&(a, b)| a == i || b == i) {
                    let Some(steps) = g.clone().swap(a, b) else { continue };
                    if !steps.iter().any(|s| s.fired.iter().any(|&(_, f)| f == q)) {
                        continue;
                    }
                    let cleared = steps.iter().map(|s| s.cleared.len()).sum();
                    if best.is_none_or(|(c, ..)| cleared > c) {
                        best = Some((cleared, i, piece, (a, b)));
                    }
                }
            }
        }
        let (_, i, piece, swap) = best?;
        self.cells[i] = piece;
        Some((i, swap))
    }

    /// Level 9's combo lesson: turns the two side-by-side plain gems nearest the middle into a Row clearer and a
    /// Bomb, so the swap that combines them is the obvious move. Returns that swap, or None when no pair is left.
    pub fn teach_combo(&mut self) -> Option<(usize, usize)> {
        let (w, h) = (self.w as i32, (self.cells.len() / self.w) as i32);
        let off = |i: usize| (2 * (i % self.w) as i32 - w + 1).abs() + (2 * (i / self.w) as i32 - h + 1).abs();
        let plain = |i: usize| matches!(self.cells[i], Cell::Gem(_));
        let pairs = || {
            (0..self.cells.len())
                .flat_map(|a| [(a % self.w + 1 < self.w).then(|| a + 1), Some(a + self.w)].into_iter().flatten().map(move |b| (a, b)))
                .filter(|&(_, b)| b < self.cells.len())
        };
        // re-entering the level before a swap must reuse the planted pair, not plant another
        let planted = pairs().find(|&(a, b)| matches!((self.cells[a], self.cells[b]), (Cell::Special(_, Power::Row), Cell::Special(_, Power::Bomb))));
        if planted.is_some() {
            return planted;
        }
        let (a, b) = pairs().filter(|&(a, b)| plain(a) && plain(b)).min_by_key(|&(a, b)| off(a) + off(b))?;
        let (ca, cb) = (self.cells[a].color()?, self.cells[b].color()?);
        self.cells[a] = Cell::Special(ca, Power::Row);
        self.cells[b] = Cell::Special(cb, Power::Bomb);
        Some((a, b))
    }

    /// A shape lesson's swap (#658): a legal swap whose first match creates power `p` (a Row asks for a clearer, Row or
    /// Col). None on the board: plants the shape in plain gems nearest the middle, so one swap makes it and
    /// nothing else matches before it.
    pub fn teach_shape(&mut self, p: Power) -> Option<(usize, usize)> {
        let made = |g: &Game, a, b| {
            let steps = g.clone().swap(a, b)?;
            steps[0].created.iter().any(|&(_, c)| matches!(c, Cell::Special(_, q) if q == p || (p == Power::Row && q == Power::Col))).then_some(())
        };
        if let Some(m) = self.legal_moves().into_iter().find(|&(a, b)| made(self, a, b).is_some()) {
            return Some(m);
        }
        // (dx, dy, C for the shape's colour) and the swap's two cells: a clearer's 4, a bomb's T, a star's 5
        type Plan = (&'static [(i32, i32, Cell)], [(i32, i32); 2]);
        let (cells, swap): Plan = match p {
            Power::Bomb => (&[(1, 0, C), (1, 1, C), (0, 2, C), (1, 2, D), (2, 2, C), (1, 3, C)], [(1, 2), (1, 3)]),
            Power::Star => (&[(0, 0, C), (1, 0, C), (2, 0, D), (3, 0, C), (4, 0, C), (2, 1, C)], [(2, 0), (2, 1)]),
            _ => (&[(0, 0, C), (1, 0, C), (2, 0, D), (3, 0, C), (2, 1, C)], [(2, 0), (2, 1)]),
        };
        self.plant(cells, swap, |g, a, b| made(g, a, b).is_some())
    }

    /// Paints `plan` ((dx, dy, piece): `C` and `D` stand for two colours, a power takes `C`'s) on plain gems at the
    /// spot nearest the middle (else turned on its diagonal) where the board stays match-free and `ok` accepts the
    /// plan's `swap`, and returns that swap. A `C` cell may also be an unswapped piece already of that colour (a ribbon
    /// matched where it sits).
    pub(crate) fn plant(&mut self, plan: &[(i32, i32, Cell)], swap: [(i32, i32); 2], ok: impl Fn(&Game, usize, usize) -> bool) -> Option<(usize, usize)> {
        let (w, h) = (self.w as i32, (self.cells.len() / self.w) as i32);
        let off = |x: i32, y: i32| (2 * x - w + 1).abs() + (2 * y - h + 1).abs();
        let mut spots: Vec<(i32, i32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).collect();
        spots.sort_by_key(|&(x, y)| off(x, y));
        let at = |x: i32, y: i32| ((0..w).contains(&x) && (0..h).contains(&y)).then(|| (y * w + x) as usize);
        // the plan as given at every spot, then turned on its diagonal (a row of chains leaves only columns free)
        for (flip, (x, y)) in [false, true].into_iter().flat_map(|f| spots.iter().map(move |&s| (f, s))) {
            let at = |dx: i32, dy: i32| if flip { at(x + dy, y + dx) } else { at(x + dx, y + dy) };
            let (Some(a), Some(b)) = (at(swap[0].0, swap[0].1), at(swap[1].0, swap[1].1)) else { continue };
            for &c in &self.palette {
                for &d in self.palette.iter().filter(|&&d| d != c) {
                    let paint = |t: Cell| match t {
                        Cell::Special(_, q) => Cell::Special(if q == Power::Star { 0 } else { c }, q),
                        _ => Cell::Gem(if t == C { c } else { d }),
                    };
                    let kept = |i: usize, t: Cell| t == C && i != a && i != b && self.cells[i].color() == Some(c);
                    let fits = |i: usize, t: Cell| matches!(self.cells[i], Cell::Gem(_)) || kept(i, t);
                    let put = plan.iter().map(|&(dx, dy, t)| at(dx, dy).filter(|&i| fits(i, t)).map(|i| (i, t))).collect::<Option<Vec<_>>>();
                    let Some(put) = put else { continue };
                    let mut g = self.clone();
                    put.iter().filter(|&&(i, t)| !kept(i, t)).for_each(|&(i, t)| g.cells[i] = paint(t));
                    if g.matches().is_empty() && ok(&g, a, b) {
                        self.cells = g.cells;
                        return Some((a, b));
                    }
                }
            }
        }
        None
    }

    /// The rest of the cascade after an item's first wave, then a dead board re-deals.
    pub(crate) fn settle(&mut self, steps: Vec<Step>) -> Vec<Step> {
        let mut steps = self.cascade(steps);
        self.unstick(&mut steps);
        steps
    }

    /// The rest of the cascade after a first wave.
    pub(crate) fn cascade(&mut self, mut steps: Vec<Step>) -> Vec<Step> {
        while let Some(step) = self.match_wave(&[]) {
            steps.push(step);
        }
        steps
    }

    /// A dead board shuffles as its own step, or re-deals when the shuffle can't make a move.
    pub(crate) fn unstick(&mut self, steps: &mut Vec<Step>) {
        if !self.won() && self.moves_left > 0 && self.legal_moves().is_empty() {
            let step = self.shuffle();
            if self.matches().is_empty() && !self.legal_moves().is_empty() {
                steps.push(Step { reshuffled: true, ..step });
            } else {
                self.redeal(); // these gems have no playable order; a fresh deal snaps in
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{parse, Cell, Game, Power};

    #[test]
    fn a_taught_charm_lands_where_one_swap_fires_it() {
        let level = parse("moves 20\ncolors 5\ngoal red 99\ngrid\n.......\n.......\n.......\n.......\n.......\n.......\n.......\n").unwrap();
        for seed in 0..20 {
            for p in [Power::Row, Power::Bomb, Power::Star] {
                let mut g = Game::new(&level, seed);
                let (i, (a, b)) = g.teach_charm(p).expect("a fresh board has a swap that fires it");
                assert!(matches!(g.cells[i], Cell::Special(_, q) if q == p || (p == Power::Row && q == Power::Col)));
                assert!(a == i || b == i);
                let steps = g.swap(a, b).expect("the taught swap is legal");
                assert!(steps.iter().any(|s| s.fired.iter().any(|&(_, f)| f == p || (p == Power::Row && f == Power::Col))));
            }
        }
    }

    #[test]
    fn the_combo_lesson_puts_a_clearer_beside_a_bomb_mid_board() {
        let level = parse("moves 20\ncolors 4\ngoal red 18\ngrid\n.......\n.......\n.......\n.......\n.......\n.......\n.......\n").unwrap();
        for seed in 0..20 {
            let mut g = Game::new(&level, seed);
            let (a, b) = g.teach_combo().expect("a fresh board has two plain gems side by side");
            assert!(matches!((g.cells[a], g.cells[b]), (Cell::Special(_, Power::Row), Cell::Special(_, Power::Bomb))));
            assert!([a, b].iter().all(|&i| (2..5).contains(&(i % 7)) && (2..5).contains(&(i / 7))), "near the middle: {a},{b}");
            assert!(g.matches().is_empty() && g.legal_moves().contains(&(a, b)));
            let steps = g.swap(a, b).expect("the combo swap is legal");
            assert!(steps[0].cleared.len() >= 30, "three rows and three columns go");
        }
    }

    #[test]
    fn the_combo_lesson_swap_alone_never_wins_level_9() {
        let level = parse(include_str!("../../levels/0009.txt")).unwrap();
        for seed in 0..500 {
            let mut g = Game::new(&level, seed);
            let (a, b) = g.teach_combo().unwrap();
            g.swap(a, b).unwrap();
            assert!(!g.won(), "seed {seed}: the lesson blast alone won the level");
        }
    }

    #[test]
    fn a_dead_board_shuffles_its_gems_into_a_playable_one() {
        let mut g = Game::new(&parse("moves 20\ncolors 5\ngoal red 99\ngrid\n.....\n.....\n.....\n.....\n.....\n").unwrap(), 3);
        // every row and column holds five different colours and no swap makes three: dead
        g.cells.iter_mut().enumerate().for_each(|(i, c)| *c = Cell::Gem(((i % 5 + i / 5 * 2) % 5) as u8));
        assert!(g.legal_moves().is_empty());
        let before = g.cells.clone();
        let steps = g.settle(Vec::new());
        assert_eq!(steps.len(), 1);
        assert!(steps[0].reshuffled);
        assert!(!g.legal_moves().is_empty());
        let mut now = before.clone();
        for &(from, to) in &steps[0].falls {
            now[to] = before[from];
        }
        assert_eq!(now, g.cells);
        assert_eq!(steps[0].after, g.cells);
    }

    fn game() -> Game {
        let rows = ".......\n".repeat(7);
        Game::new(&parse(&format!("moves 20\ncolors 5\ngoal red 99\ngoal clouds\ngrid\n{rows}...2...\n")).unwrap(), 3)
    }

    #[test]
    fn no_item_costs_a_move() {
        let mut g = game();
        assert!(g.pin(0).is_some());
        assert!(g.fairy_swap(7, 8).is_some());
        assert!(g.shooting_star(14).is_some());
        assert!(!g.twirl().unwrap()[0].falls.is_empty());
        assert!(g.charm(Power::Bomb).is_some());
        assert_eq!(g.moves_left, 20);
    }

    #[test]
    fn the_moon_pin_takes_one_cloud_layer() {
        let mut g = game();
        let at = g.cells.iter().position(|c| *c == Cell::Cloud(2)).unwrap();
        let steps = g.pin(at).unwrap();
        assert_eq!(steps[0].clouds, vec![(at, 1)]);
        assert_eq!((g.cells[at], g.blockers_left()), (Cell::Cloud(1), 1));
        g.pin(at).unwrap();
        assert!(g.cells[at].is_piece() && g.blockers_left() == 0);
    }

    #[test]
    fn a_fairy_swap_needs_no_match_and_charms_land_on_plain_gems() {
        let mut g = game();
        let (a, b) = (0..48).map(|i| (i, i + 1)).find(|&(a, b)| a % 7 < 6 && !g.legal_moves().contains(&(a, b)) && g.cells[a] != g.cells[b]).unwrap();
        let (ca, cb) = (g.cells[a], g.cells[b]);
        assert!(g.swap(a, b).is_none());
        assert!(g.fairy_swap(a, b).unwrap().is_empty());
        assert_eq!((g.cells[a], g.cells[b]), (cb, ca));
        let i = g.charm(Power::Star).unwrap();
        assert_eq!(g.cells[i], Cell::Special(0, Power::Star));
    }

    #[test]
    fn a_shooting_star_clears_its_row_past_seeds_and_hits_a_cloud_once() {
        let mut g = game();
        g.cells[24] = Cell::Seed;
        let steps = g.shooting_star(22).unwrap();
        assert_eq!(steps[0].cleared, vec![21, 22, 23, 25, 26, 27]);
        assert_eq!(steps[0].after[24], Cell::Seed);
        let steps = g.shooting_star(50).unwrap();
        assert_eq!(steps[0].clouds, vec![(52, 1)]);
        assert_eq!(steps[0].cleared, vec![49, 50, 51, 53, 54, 55]);
        // a row of holes and a seed has nothing to clear, so no use is spent
        (0..7).for_each(|i| g.cells[i] = Cell::Hole);
        g.cells[3] = Cell::Seed;
        assert!(g.shooting_star(0).is_none());
    }

    #[test]
    fn a_twirl_keeps_the_pieces_and_leaves_a_move_but_no_match() {
        let mut g = game();
        (g.cells[10], g.cells[0]) = (Cell::Seed, Cell::Hole);
        let pieces = |g: &Game| {
            let mut v: Vec<String> = g.cells.iter().filter(|c| matches!(c, Cell::Gem(_) | Cell::Special(..))).map(|c| format!("{c:?}")).collect();
            v.sort();
            v
        };
        let before = pieces(&g);
        let steps = g.twirl().unwrap();
        assert_eq!(steps.len(), 1);
        assert!(g.matches().is_empty() && !g.legal_moves().is_empty());
        assert_eq!(pieces(&g), before);
        assert_eq!((g.cells[10], g.cells[0], g.cells[52]), (Cell::Seed, Cell::Hole, Cell::Cloud(2)));
    }

    #[test]
    fn a_pin_skips_seeds_and_holes_and_no_item_works_once_over() {
        let mut g = game();
        (g.cells[10], g.cells[0]) = (Cell::Seed, Cell::Hole);
        assert!(g.pin(10).is_none() && g.pin(0).is_none());
        g.moves_left = 0;
        assert!(g.over());
        assert!(g.pin(20).is_none() && g.fairy_swap(20, 21).is_none() && g.shooting_star(20).is_none() && g.twirl().is_none());
    }

    #[test]
    fn the_star_and_the_pin_leave_a_jar_uncharged() {
        let rows = ".......\n";
        let level = parse(&format!("moves 20\ncolors 5\ngoal jars\ngrid\n{}...r...\n{}", rows.repeat(3), rows.repeat(3))).unwrap();
        for item in 0..2 {
            let mut g = Game::new(&level, 3);
            g.cells[31] = Cell::Gem(0); // red, right under the red jar
            let steps = if item == 0 { g.shooting_star(31) } else { g.pin(31) }.unwrap();
            assert!(steps[0].cleared.contains(&31) && steps[0].jars.is_empty());
            assert_eq!(steps[0].after[24], Cell::Jar(0, 0)); // the item's own wave; later cascades depend on the deal
        }
    }

    #[test]
    fn the_finale_fires_a_clearer_on_a_won_board_and_leaves_the_original() {
        let level = parse("moves 20\ncolors 5\ngoal red 1\ngrid\n.......\n.......\n.......\n.......\n.......\n.......\n.......\n").unwrap();
        let mut won = Game::new(&level, 4);
        won.goals.iter_mut().for_each(|g| g.1 = 0);
        assert!(won.over() && won.pin(24).is_none(), "a won board takes no pin");
        let (cells, cleared, moves) = (won.cells.clone(), won.cleared, won.moves_left);
        let mut fin = won.clone();
        let Cell::Gem(c) = fin.cells[24] else { panic!("a plain gem") };
        fin.cells[24] = Cell::Special(c, Power::Row);
        let steps = fin.finale_fire(24, usize::MAX);
        assert!(steps[0].cleared.contains(&24) && steps[0].fired == vec![(24, Power::Row)]);
        assert!((21..28).all(|i| steps[0].cleared.contains(&i)), "the whole row goes");
        assert_eq!((won.cells, won.cleared, won.moves_left), (cells, cleared, moves));
    }

    #[test]
    fn a_finale_fire_of_depth_one_stops_at_its_own_wave_though_the_fall_matches() {
        let level = parse("moves 20\ncolors 5\ngoal red 1\ngrid\n.......\n.......\n.......\n.......\n.......\n.......\n.......\n").unwrap();
        let mut g = Game::new(&level, 4);
        g.goals.iter_mut().for_each(|goal| goal.1 = 0);
        // a diagonal stripe makes no three; column 0 reads 0,2,3,1,3,3,2 down, so clearing row 3 drops a 3 onto two more
        g.cells = (0..49).map(|i| Cell::Gem(((i % 7 + i / 7 * 2) % 5) as u8)).collect();
        (g.cells[14], g.cells[35]) = (Cell::Gem(3), Cell::Gem(3));
        g.cells[24] = Cell::Special(1, Power::Row);
        assert!(g.matches().is_empty());
        assert_eq!(g.clone().finale_fire(24, 2).len(), 2, "the fall makes a match");
        assert_eq!(g.finale_fire(24, 1).len(), 1);
    }
}
