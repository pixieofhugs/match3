//! Board rules: pure, deterministic (same level + seed + moves = same game), no rendering.
mod blockers;
pub use blockers::first_hit;
mod items;
mod level;
pub use level::{parse, Level, COLOR_NAMES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Hole,
    Empty,
    Gem(u8),
    /// A power piece. Row/Col/Bomb keep their colour and still match; Star has no colour.
    Special(u8, Power),
    /// A gloom cloud with 1-3 layers: fixed, never matches (core/src/blockers.rs).
    Cloud(u8),
    /// A star seed: swaps and falls, never matches, never blasted (core/src/blockers.rs).
    Seed,
    /// A hex ribbon tied round a gem of this colour: matches, never swaps or falls (core/src/blockers.rs).
    Ribbon(u8),
    /// A mana jar: (colour, charges 0-5). Fixed; its colour matched next to it fills it (core/src/blockers.rs).
    Jar(u8, u8),
    /// A hex stone: fixed; only a blast breaks it (core/src/blockers.rs).
    Stone,
    /// A hex bramble: fixed; one hit cuts it, and it grows after a move that cuts none (core/src/blockers.rs).
    Bramble,
    /// One cell of a 2x2 invader tower: (hits left, corner 0-3 in reading order). Fixed (core/src/blockers.rs).
    Tower(u8, u8),
}

/// Power pieces, after the genre standard (Candy Crush and successors):
/// 4 in a line -> Row/Col clearer (perpendicular to the match), L or T -> Bomb (3x3),
/// 5 in a line -> Star (swap with any piece: clears every piece of that colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Row,
    Col,
    Bomb,
    Star,
}

impl Cell {
    /// Colour for matching and goals; None for holes, empties and Stars.
    pub fn color(self) -> Option<u8> {
        match self {
            Cell::Gem(c) | Cell::Ribbon(c) => Some(c),
            Cell::Special(c, p) if p != Power::Star => Some(c),
            _ => None,
        }
    }
    pub fn is_piece(self) -> bool {
        matches!(self, Cell::Gem(_) | Cell::Special(..) | Cell::Seed)
    }
    /// Never moves or gets dealt into; gravity passes it.
    pub fn is_fixed(self) -> bool {
        matches!(self, Cell::Hole | Cell::Cloud(_) | Cell::Ribbon(_) | Cell::Jar(..) | Cell::Stone | Cell::Bramble | Cell::Tower(..))
    }
}

/// A connected set of matched cells, and the power piece it earns.
struct Group {
    cells: Vec<usize>,
    color: u8,
    power: Option<Power>,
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

/// One cascade wave, for the renderer to animate: pop `cleared` (power pieces in `fired` go off),
/// place `created` power pieces, slide `falls` (from, to), drop in `spawned`.
/// `clouds` and `frost` are the blocker hits: (cell, layers left), 0 = gone.
/// `seeds` are star seeds collected from the bottom of their column as the wave starts.
/// `ribbons` are the ribbons (also in `cleared`) that came untied; `jars` are jar charges: (cell, charges), 6 = burst.
/// `stones` broke and `brambles` were cut; `towers` are (top-left cell, hits left), 0 = gone.
/// `grew` is a bramble growing (from, into), on a move's last wave.
/// `after` is the board once the wave settles.
#[derive(Clone, Debug, Default)]
pub struct Step {
    pub cleared: Vec<usize>,
    pub fired: Vec<(usize, Power)>,
    pub created: Vec<(usize, Cell)>,
    pub falls: Vec<(usize, usize)>,
    pub spawned: Vec<usize>,
    pub after: Vec<Cell>,
    pub clouds: Vec<(usize, u8)>,
    pub frost: Vec<(usize, u8)>,
    pub seeds: Vec<usize>,
    pub ribbons: Vec<usize>,
    pub jars: Vec<(usize, u8)>,
    pub stones: Vec<usize>,
    pub brambles: Vec<usize>,
    pub towers: Vec<(usize, u8)>,
    pub grew: Option<(usize, usize)>,
    /// A dead board was shuffled into a playable one (`falls` is the shuffle).
    pub reshuffled: bool,
}

/// Power pieces going off, and where.
type Fired = Vec<(usize, Power)>;

#[derive(Clone)]
pub struct Game {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    pub moves_left: u32,
    /// (color, still to collect)
    pub goals: Vec<(u8, u32)>,
    /// Frost layers per cell.
    pub frost: Vec<u8>,
    /// The level's blocker goals that core plays (`level::BLOCKER_GOALS`).
    blocker_goals: Vec<&'static str>,
    /// `goal seeds N`'s N (0 = none), and how many have been brought down so far.
    pub seed_goal: u32,
    pub seeds_collected: u32,
    /// Seeds put on the board so far, from the grid or dropped in.
    seeds_dropped: u32,
    /// Gems of each colour cleared so far this level (what the garden pays mana by).
    pub cleared: [u32; 6],
    /// The Star a swap just used, standing as a Gem(0) placeholder until its wave clears it; earns no colour credit.
    spent_star: Option<usize>,
    /// The colours dealt, as gem colour numbers (`0..colors` unless the meta layer swaps one, #561).
    palette: Vec<u8>,
    rng: Rng,
}

impl Game {
    pub fn new(level: &Level, seed: u64) -> Game {
        Game::with_palette(level, seed, (0..level.colors).collect())
    }

    /// `new`, dealing only `palette`'s colours (its length is the colour count).
    pub fn with_palette(level: &Level, seed: u64, palette: Vec<u8>) -> Game {
        let mut g = Game {
            w: level.w,
            h: level.h,
            cells: level.cells.clone(),
            moves_left: level.moves,
            goals: level.goals.clone(),
            cleared: [0; 6],
            spent_star: None,
            palette,
            rng: Rng::new(seed),
            frost: Vec::new(),
            blocker_goals: Vec::new(),
            seed_goal: 0,
            seeds_collected: 0,
            seeds_dropped: 0,
        };
        g.place_blockers(level);
        g.deal();
        g
    }

    /// Goal units still to clear: colour goals plus blocker layers (the level is won at 0).
    pub fn goal_left(&self) -> u32 {
        self.goals.iter().map(|x| x.1).sum::<u32>() + self.blockers_left()
    }

    pub fn won(&self) -> bool {
        self.goals.iter().all(|&(_, n)| n == 0) && self.blockers_left() == 0
    }

    /// Won, out of moves, or a layout that can't produce any legal move (counts as a loss).
    pub fn over(&self) -> bool {
        self.won() || self.moves_left == 0 || self.legal_moves().is_empty()
    }

    /// Fill every playable cell with no ready-made matches and, if the layout allows, a legal move.
    fn deal(&mut self) {
        for _ in 0..100 {
            for i in 0..self.cells.len() {
                // a ribbon is fixed but its gem is dealt a colour like any other
                let tied = matches!(self.cells[i], Cell::Ribbon(_));
                if (self.cells[i].is_fixed() && !tied) || self.cells[i] == Cell::Seed {
                    continue;
                }
                let (x, y) = (i % self.w, i / self.w);
                let gem = |c: &Cell| c.color();
                let left = (x >= 2 && gem(&self.cells[i - 1]) == gem(&self.cells[i - 2])).then(|| gem(&self.cells[i - 1])).flatten();
                let up = (y >= 2 && gem(&self.cells[i - self.w]) == gem(&self.cells[i - 2 * self.w])).then(|| gem(&self.cells[i - self.w])).flatten();
                // the third corner of a 2x2 of one colour: its fourth would make a square
                let corner = (x >= 1 && y >= 1 && gem(&self.cells[i - 1]) == gem(&self.cells[i - self.w]) && gem(&self.cells[i - 1]) == gem(&self.cells[i - self.w - 1])).then(|| gem(&self.cells[i - 1])).flatten();
                self.cells[i] = loop {
                    let c = self.palette[self.rng.below(self.palette.len() as u32) as usize];
                    if Some(c) != left && Some(c) != up && Some(c) != corner {
                        break if tied { Cell::Ribbon(c) } else { Cell::Gem(c) };
                    }
                };
            }
            if !self.legal_moves().is_empty() {
                return;
            }
        }
    }

    /// Every run of 3+ same-coloured pieces: (cells, horizontal).
    fn runs(&self) -> Vec<(Vec<usize>, bool)> {
        let mut out = Vec::new();
        for (len, step, starts, horiz) in [
            (self.w, 1, (0..self.h).map(|y| y * self.w).collect::<Vec<_>>(), true),
            (self.h, self.w, (0..self.w).collect(), false),
        ] {
            for s in starts {
                let mut run = 1;
                for k in 1..=len {
                    let col = |k: usize| self.cells[s + k * step].color();
                    if k < len && col(k).is_some() && col(k) == col(k - 1) {
                        run += 1;
                    } else {
                        if run >= 3 {
                            out.push(((k - run..k).map(|j| s + j * step).collect(), horiz));
                        }
                        run = 1;
                    }
                }
            }
        }
        out
    }

    /// Every 2x2 block of one colour, as its four cells.
    fn squares(&self) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        for i in 0..self.cells.len().saturating_sub(self.w + 1) {
            let q = [i, i + 1, i + self.w, i + self.w + 1];
            if i % self.w + 1 < self.w && self.cells[i].color().is_some() && q.iter().all(|&j| self.cells[j].color() == self.cells[i].color()) {
                out.push(q.to_vec());
            }
        }
        out
    }

    /// Runs and squares that share a cell merge into one group; the lines' shape decides the power piece
    /// (a square only adds cells).
    fn groups(&self) -> Vec<Group> {
        let mut runs = self.runs();
        let lines = runs.len();
        runs.extend(self.squares().into_iter().map(|q| (q, false)));
        let mut owner: Vec<usize> = (0..runs.len()).collect();
        fn root(o: &mut Vec<usize>, i: usize) -> usize {
            if o[i] != i {
                let r = root(o, o[i]);
                o[i] = r;
            }
            o[i]
        }
        for a in 0..runs.len() {
            for b in a + 1..runs.len() {
                if runs[a].0.iter().any(|c| runs[b].0.contains(c)) {
                    let (ra, rb) = (root(&mut owner, a), root(&mut owner, b));
                    owner[ra] = rb;
                }
            }
        }
        let mut out = Vec::new();
        for r in 0..runs.len() {
            let members: Vec<usize> = (0..runs.len()).filter(|&k| root(&mut owner, k) == r).collect();
            if members.is_empty() {
                continue;
            }
            let mut cells: Vec<usize> = members.iter().flat_map(|&k| runs[k].0.clone()).collect();
            cells.sort();
            cells.dedup();
            let line: Vec<usize> = members.iter().copied().filter(|&k| k < lines).collect();
            let longest = line.iter().map(|&k| runs[k].0.len()).max().unwrap_or(0);
            let both = line.iter().any(|&k| runs[k].1) && line.iter().any(|&k| !runs[k].1);
            let power = if longest >= 5 {
                Some(Power::Star)
            } else if both {
                Some(Power::Bomb)
            } else if longest == 4 {
                Some(if runs[line[0]].1 { Power::Col } else { Power::Row })
            } else {
                None
            };
            out.push(Group { color: self.cells[cells[0]].color().unwrap(), cells, power });
        }
        out
    }

    /// Every cell that is part of a horizontal or vertical run of 3+, or a 2x2 square.
    fn matches(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.runs().into_iter().map(|r| r.0).chain(self.squares()).flatten().collect();
        v.sort();
        v.dedup();
        v
    }

    /// Cells a blast reaches: pieces, ribbons, clouds, stones, brambles and towers, never seeds or jars.
    fn pieces(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.cells.len()).filter(|&i| matches!(self.cells[i], Cell::Gem(_) | Cell::Special(..) | Cell::Cloud(_) | Cell::Ribbon(_) | Cell::Stone | Cell::Bramble | Cell::Tower(..)))
    }

    /// Cells a power piece clears when it goes off at `i`.
    fn area(&self, i: usize, p: Power) -> Vec<usize> {
        let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
        match p {
            Power::Row => self.pieces().filter(|&j| (j / self.w) as i32 == y).collect(),
            Power::Col => self.pieces().filter(|&j| (j % self.w) as i32 == x).collect(),
            Power::Bomb => self.square(i, 1),
            Power::Star => {
                // set off indirectly: takes the most common colour
                let mut count = [0u32; 6];
                self.pieces().filter_map(|j| self.cells[j].color()).for_each(|c| count[c as usize] += 1);
                let best = (0..6).max_by_key(|&c| count[c]).unwrap() as u8;
                self.pieces().filter(|&j| self.cells[j].color() == Some(best)).collect()
            }
        }
    }

    /// Pieces within `r` steps of `i` (a (2r+1)^2 square).
    fn square(&self, i: usize, r: i32) -> Vec<usize> {
        let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
        self.pieces()
            .filter(|&j| ((j % self.w) as i32 - x).abs() <= r && ((j / self.w) as i32 - y).abs() <= r)
            .collect()
    }

    /// Clear `seed` (power pieces hit along the way go off too), place `created`, then fall.
    /// `matched`: `seed` is ordinary matches (they hit adjacent clouds), not a blast.
    fn wave(&mut self, seed: Vec<usize>, created: Vec<(usize, Cell)>, matched: bool) -> Step {
        let seeds = self.collect_seeds();
        let spent = self.spent_star.take();
        let matched = if matched { seed.clone() } else { Vec::new() };
        let mut blasted = Vec::new();
        let mut hit = vec![false; self.cells.len()];
        let mut cleared = Vec::new();
        let mut fired = Vec::new();
        let mut todo = seed;
        while let Some(i) = todo.pop() {
            if matches!(self.cells[i], Cell::Cloud(_) | Cell::Stone | Cell::Bramble | Cell::Tower(..)) {
                blasted.push(i);
            }
            if hit[i] || !matches!(self.cells[i], Cell::Gem(_) | Cell::Special(..) | Cell::Ribbon(_)) {
                continue;
            }
            hit[i] = true;
            cleared.push(i);
            if let Cell::Special(_, p) = self.cells[i] {
                fired.push((i, p));
                todo.extend(self.area(i, p));
            }
        }
        cleared.sort();
        let (stones, brambles, towers) = self.hit_hexes(&matched, &mut blasted);
        let (clouds, frost) = self.hit_blockers(&matched, blasted, &cleared);
        let jars = self.fill_jars(&matched);
        let ribbons = cleared.iter().copied().filter(|&i| matches!(self.cells[i], Cell::Ribbon(_))).collect();
        for &i in &cleared {
            if let Some(c) = self.cells[i].color().filter(|_| Some(i) != spent) {
                self.cleared[c as usize] += 1;
                self.goals.iter_mut().filter(|g| g.0 == c).for_each(|g| g.1 = g.1.saturating_sub(1));
            }
            self.cells[i] = Cell::Empty;
        }
        for &(i, c) in &created {
            self.cells[i] = c;
        }
        let (falls, spawned) = self.gravity();
        Step { cleared, fired, created, falls, spawned, after: self.cells.clone(), clouds, frost, seeds, ribbons, jars, stones, brambles, towers, grew: None, reshuffled: false }
    }

    /// The next wave from ordinary matches, if any. Power pieces land on a `prefer` cell
    /// (the swapped piece) when it is in the group, else mid-group.
    fn match_wave(&mut self, prefer: &[usize]) -> Option<Step> {
        let groups = self.groups();
        if groups.is_empty() && self.bottom_seeds().is_empty() {
            return None;
        }
        let mut created = Vec::new();
        for g in &groups {
            if let Some(p) = g.power {
                let at = prefer.iter().copied().find(|i| g.cells.contains(i)).unwrap_or(g.cells[g.cells.len() / 2]);
                created.push((at, Cell::Special(if p == Power::Star { 0 } else { g.color }, p)));
            }
        }
        let seed = groups.into_iter().flat_map(|g| g.cells).collect();
        Some(self.wave(seed, created, true))
    }

    /// If swapping these two pieces (already swapped, `b` = where the mover landed) sets off
    /// power pieces directly, the first cells to clear and the effects to show for them.
    /// Specials are disarmed first where the combo replaces their own effect.
    fn power_swap(&mut self, a: usize, b: usize) -> Option<(Vec<usize>, Fired)> {
        use Power::*;
        let (ca, cb) = (self.cells[a], self.cells[b]);
        let star = |c: Cell| matches!(c, Cell::Special(_, Star));
        if (star(ca) || star(cb)) && ca != Cell::Seed && cb != Cell::Seed {
            let (s, o) = if star(ca) { (a, b) } else { (b, a) };
            let other = self.cells[o];
            self.cells[s] = Cell::Gem(0); // spent; must not go off again as a stray Star
            self.spent_star = Some(s);
            let mut seed = vec![s, o];
            match other {
                Cell::Special(_, Star) => seed = self.pieces().collect(), // two Stars: the whole board
                Cell::Special(c, p) => {
                    // every piece of that colour becomes that power and goes off
                    let mut flip = false;
                    for j in self.pieces().filter(|&j| j != s && self.cells[j].color() == Some(c)).collect::<Vec<_>>() {
                        let p = if p == Bomb { Bomb } else { flip = !flip; if flip { Row } else { Col } };
                        self.cells[j] = Cell::Special(c, p);
                        seed.push(j);
                    }
                }
                Cell::Gem(c) => seed.extend(self.pieces().filter(|&j| self.cells[j].color() == Some(c))),
                _ => {}
            }
            return Some((seed, vec![(s, Star)]));
        }
        if let (Cell::Special(c1, p1), Cell::Special(c2, p2)) = (ca, cb) {
            let lines = |p| p == Row || p == Col;
            let (x, y) = (b % self.w, b / self.w);
            let (seed, shown): (Vec<usize>, _) = match (lines(p1), lines(p2)) {
                // line + line: a cross
                (true, true) => (self.pieces().filter(|&j| j % self.w == x || j / self.w == y).collect(), vec![(b, Row), (b, Col)]),
                // bomb + bomb: a 5x5 blast
                (false, false) => (self.square(b, 2), vec![(a, Bomb), (b, Bomb)]),
                // line + bomb: three rows and three columns
                _ => (
                    self.pieces()
                        .filter(|&j| ((j % self.w) as i32 - x as i32).abs() <= 1 || ((j / self.w) as i32 - y as i32).abs() <= 1)
                        .collect(),
                    vec![(b, Bomb), (b, Row), (b, Col)],
                ),
            };
            self.cells[a] = Cell::Gem(c1);
            self.cells[b] = Cell::Gem(c2);
            return Some((seed, shown));
        }
        None
    }

    /// Swaps (a, b) with b right of or below a that would make a match.
    pub fn legal_moves(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut probe = self.clone();
        for a in 0..self.cells.len() {
            for b in [(a % self.w + 1 < self.w).then(|| a + 1), (a + self.w < self.cells.len()).then(|| a + self.w)].into_iter().flatten() {
                let (ca, cb) = (self.cells[a], self.cells[b]);
                if !ca.is_piece() || !cb.is_piece() {
                    continue;
                }
                let special = |c: Cell| matches!(c, Cell::Special(..));
                let star = matches!(ca, Cell::Special(_, Power::Star)) || matches!(cb, Cell::Special(_, Power::Star));
                if (star && ca != Cell::Seed && cb != Cell::Seed) || (special(ca) && special(cb)) {
                    out.push((a, b));
                    continue;
                }
                if ca.color() == cb.color() {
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

    /// Whether cells `a` and `b` are neighbours on one row or one column.
    fn adjacent(&self, a: usize, b: usize) -> bool {
        a.max(b) - a.min(b) == self.w || (a.max(b) - a.min(b) == 1 && a.min(b) % self.w + 1 < self.w)
    }

    /// A swap's first wave: the combo's if `seed` is one, else the match's.
    fn first_wave(&mut self, a: usize, b: usize, seed: Option<(Vec<usize>, Fired)>) -> Option<Step> {
        match seed {
            Some((seed, shown)) => {
                let mut step = self.wave(seed, Vec::new(), false);
                step.fired.splice(0..0, shown); // disarmed combo pieces still show their effect
                Some(step)
            }
            None => self.match_wave(&[b, a]),
        }
    }

    /// Try a swap. Returns None (and costs nothing) if it isn't legal; otherwise the cascade waves.
    pub fn swap(&mut self, a: usize, b: usize) -> Option<Vec<Step>> {
        if self.won() || self.moves_left == 0 || a.max(b) >= self.cells.len() || !self.adjacent(a, b) {
            return None;
        }
        if !self.cells[a].is_piece() || !self.cells[b].is_piece() {
            return None;
        }
        self.cells.swap(a, b);
        let saved = self.cells.clone();
        let seed = self.power_swap(a, b);
        if seed.is_none() && self.matches().is_empty() {
            self.cells = saved;
            self.cells.swap(a, b);
            return None;
        }
        self.moves_left -= 1;
        let first = self.first_wave(a, b, seed);
        // growth before the dead-board check, so `grew` stays on a real wave and one move shuffles once
        let mut steps = self.cascade(first.into_iter().collect());
        self.grow_bramble(&mut steps);
        self.unstick(&mut steps);
        Some(steps)
    }

    /// Deal the gems afresh; holes, clouds and star seeds keep their cells.
    fn redeal(&mut self) {
        self.cells.iter_mut().filter(|c| !c.is_fixed() && **c != Cell::Seed).for_each(|c| *c = Cell::Empty);
        self.deal();
    }

    /// Gems drop straight down, passing through holes and clouds; new gems fill from the top,
    /// and a star seed drops in at the top of a column when one is due.
    fn gravity(&mut self) -> (Vec<(usize, usize)>, Vec<usize>) {
        let (mut falls, mut spawned, mut tops) = (Vec::new(), Vec::new(), Vec::new());
        for x in 0..self.w {
            let slots: Vec<usize> = (0..self.h).rev().map(|y| y * self.w + x).filter(|&i| !self.cells[i].is_fixed()).collect();
            let gems: Vec<usize> = slots.iter().copied().filter(|&i| self.cells[i].is_piece()).collect();
            for (k, &from) in gems.iter().enumerate() {
                let to = slots[k];
                if from != to {
                    self.cells[to] = self.cells[from];
                    self.cells[from] = Cell::Empty;
                    falls.push((from, to));
                }
            }
            for &i in &slots[gems.len()..] {
                self.cells[i] = Cell::Gem(self.palette[self.rng.below(self.palette.len() as u32) as usize]);
                spawned.push(i);
            }
            tops.extend(slots[gems.len()..].last());
        }
        self.drop_seeds(tops);
        (falls, spawned)
    }
}

/// How much a whole swap deserves praise, 0 (least) to 4, from the gems it cleared, the power
/// pieces it set off and its waves; a first wave that fires a Star or two pieces at once (a combo)
/// earns a bonus. None for a plain match.
pub fn praise(steps: &[Step]) -> Option<usize> {
    let gems: usize = steps.iter().map(|s| s.cleared.len()).sum();
    let fired: usize = steps.iter().map(|s| s.fired.len()).sum();
    let combo = steps.first().is_some_and(|s| s.fired.len() >= 2 || s.fired.iter().any(|f| f.1 == Power::Star));
    let score = gems / 5 + 2 * fired + 3 * combo as usize + 2 * steps.len().saturating_sub(1);
    [2, 4, 6, 9, 13].iter().rposition(|&t| score >= t)
}

/// Peeks averaged per candidate move by the bot (a human can't see the refills either).
const PEEKS: u64 = 3;

impl Game {
    /// A copy to look ahead with: same board, but a fresh RNG seeded from `salt` and the turn, so
    /// it deals *a* plausible refill, never the one that will really fall in.
    pub fn peek(&self, salt: u64) -> Game {
        let mut g = self.clone();
        let mut r = Rng::new(salt ^ (self.moves_left as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        g.rng = Rng::new(r.below(u32::MAX) as u64 | (r.below(u32::MAX) as u64) << 32);
        g
    }

    /// The greedy bot's move (also the ElementIntro's pointed swap, except level 9's combo intro (`teach_combo`), blocker intros (`teach_blocker`), the seed intro (`teach_seed`) and the power intros (`teach_shape`)): the one that collects the most goal gems; ties go to the move that
    /// brings star seeds nearest the bottom. Judged on `PEEKS` peeks, never the real refills.
    pub fn bot_move(&self) -> Option<(usize, usize)> {
        let left = Game::goal_left;
        // open cells under each seed
        let drop = |g: &Game| -> usize {
            let below = |i: usize| (i + g.w..g.cells.len()).step_by(g.w).filter(|&j| !g.cells[j].is_fixed()).count();
            (0..g.cells.len()).filter(|&i| g.cells[i] == Cell::Seed).map(below).sum()
        };
        self.legal_moves().into_iter().max_by_key(|&(a, b)| {
            let (mut l, mut d) = (0, 0);
            for k in 0..PEEKS {
                let mut t = self.peek(((a * self.cells.len() + b) as u64) << 8 | k);
                t.swap(a, b);
                (l, d) = (l + left(&t), d + drop(&t));
            }
            std::cmp::Reverse((l, d))
        })
    }

    /// A legal swap that makes a 2x2 square and no line (#1514): what the guide hand shows to teach squares.
    pub fn teach_square(&self) -> Option<(usize, usize)> {
        self.legal_moves().into_iter().find(|&(a, b)| {
            let mut t = self.clone();
            t.cells.swap(a, b);
            t.runs().is_empty() && !t.squares().is_empty()
        })
    }

    /// The Fair bot's move: like `bot_move` but without peeking. It judges a move by its first wave only (goal gems
    /// plus blocker hits, then power pieces made, then gems cleared), which never depends on the refill. Plays closest to a person.
    pub fn fair_move(&self) -> Option<(usize, usize)> {
        let goal_cols: Vec<u8> = self.goals.iter().filter(|x| x.1 > 0).map(|x| x.0).collect();
        self.legal_moves().into_iter().max_by_key(|&(a, b)| {
            let mut t = self.clone();
            let steps = t.swap(a, b).unwrap_or_default();
            let Some(s) = steps.first() else { return (0, 0, 0) };
            let mut pre = self.cells.clone(); // `s.cleared` indexes the board after the swap
            pre.swap(a, b);
            let goal = s.cleared.iter().filter(|&&i| pre[i].color().is_some_and(|c| goal_cols.contains(&c))).count();
            let hits = s.clouds.len() + s.frost.len() + s.ribbons.len() + s.jars.len() + s.stones.len() + s.brambles.len() + s.towers.len() + s.seeds.len();
            (goal + 2 * hits, s.created.len(), s.cleared.len())
        })
    }
}

/// Greedy bot (see `Game::bot_move`).
/// Returns the fraction of `runs` seeded games it wins. A rough difficulty number, not a human.
pub fn win_rate(level: &Level, runs: u64) -> f64 {
    let wins = (0..runs)
        .filter(|&seed| {
            let mut g = Game::new(level, seed);
            while !g.over() {
                let (a, b) = g.bot_move().expect("deal guarantees a legal move");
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
        let dir = format!("{}/../levels", env!("CARGO_MANIFEST_DIR"));
        let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        for (k, name) in names.iter().enumerate() {
            assert_eq!(*name, format!("{:04}.txt", k + 1), "the app stops loading at the first missing number");
            let l = lvl(name);
            assert_eq!(parse(&l.to_text()).unwrap(), l, "{name}");
        }
    }

    #[test]
    fn no_two_levels_share_a_body() {
        let dir = format!("{}/../levels", env!("CARGO_MANIFEST_DIR"));
        let mut seen = std::collections::HashMap::new();
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let body: String = std::fs::read_to_string(&p).unwrap().lines().skip(1).collect::<Vec<_>>().join("\n"); // line 1 is the header comment
            if let Some(o) = seen.insert(body, p.clone()) {
                panic!("{p:?} is a copy of {o:?}");
            }
        }
    }

    #[test]
    fn bad_levels_are_rejected() {
        assert!(parse("moves 5\ncolors 4\ngoal red 3\ngrid\n...\n..\n").unwrap_err().contains("same width"));
        assert!(parse("moves 5\ncolors 4\ngoal pink 3\ngrid\n...\n").unwrap_err().contains("unknown goal"));
        assert!(parse("moves 5\ncolors 4\ngoal red 3\ngoal orange 3\ngoal yellow 3\ngoal green 3\ngrid\n...\n").unwrap_err().contains("at most 3"));
        assert!(parse("moves 5\ncolors 4\ngoal clouds\ngrid\n...\n").unwrap_err().contains("has none"));
        assert!(parse("moves 5\ncolors 4\ngoal seeds\ngrid\n...\n").unwrap_err().contains("count"));
        assert!(parse("moves 5\ncolors 4\ngoal towers\ngrid\nTT.\nT..\n").unwrap_err().contains("2x2"));
        assert!(parse("moves 5\ncolors 4\ngoal jars\ngrid\n.p.\n").unwrap_err().contains("jar"));
        assert!(parse("moves 5\ncolors 4\ngoal frost\ngrid\n.#.\nfrost\n.1.\n").unwrap_err().contains("hole"));
        let l = parse("moves 5\ncolors 4\nhard\ngoal frost\ngoal seeds 2\ngoal towers\ngrid\n*TT\n#TT\nfrost\n2..\n#1.\n").unwrap();
        assert_eq!(parse(&l.to_text()).unwrap(), l);
        assert!(l.hard && l.frost == [2, 0, 0, 0, 1, 0] && l.tiles[0] == '*');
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
    fn bot_ignores_the_hidden_rng() {
        for n in ["0001.txt", "0049.txt", "0080.txt"] {
            let g = Game::new(&lvl(n), 7);
            let mut h = g.clone();
            h.rng = Rng::new(123_456);
            assert_eq!(g.bot_move(), h.bot_move(), "{n}");
        }
    }

    #[test]
    fn bot_gives_a_difficulty_number() {
        let easy = lvl("0001.txt");
        let mut hard = easy.clone();
        hard.moves = 3;
        let (e, h) = (win_rate(&easy, 40), win_rate(&hard, 40));
        assert!(e > 0.5 && h < 0.2, "easy {e}, hard {h}"); // lucky cascades can still win in 3 moves
    }

    /// A 7x7 board of level 1 with a hand-set pattern; everything else a checkerboard of two colours
    /// that can't match on its own.
    fn board(set: &[(usize, Cell)]) -> Game {
        let mut g = Game::new(&lvl("0001.txt"), 1);
        for i in 0..g.cells.len() {
            g.cells[i] = Cell::Gem(3 + ((i % 7 + i / 7) % 2) as u8);
        }
        for &(i, c) in set {
            g.cells[i] = c;
        }
        g
    }
    const R: Cell = Cell::Gem(0);

    #[test]
    fn a_swap_that_only_makes_a_square_is_legal_and_clears_those_four() {
        let mut g = board(&[(0, R), (1, R), (8, R), (14, R)]);
        assert!(g.legal_moves().contains(&(7, 14)));
        let steps = g.swap(14, 7).unwrap();
        assert_eq!(steps[0].cleared, vec![0, 1, 7, 8]);
        assert!(steps[0].created.is_empty());
        assert_eq!(g.moves_left, 19);
    }

    #[test]
    fn teach_square_finds_the_swap_that_only_makes_a_square() {
        let g = board(&[(0, R), (1, R), (8, R), (14, R)]);
        assert_eq!(g.teach_square(), Some((7, 14)));
        assert_eq!(board(&[]).teach_square(), None);
    }

    #[test]
    fn a_square_touching_a_line_clears_the_union_with_no_power() {
        let mut g = board(&[(0, R), (1, R), (7, R), (8, R), (15, Cell::Gem(5)), (16, R)]);
        let steps = g.swap(16, 9).unwrap(); // row 1 becomes R R R under the square
        assert_eq!(steps[0].cleared, vec![0, 1, 7, 8, 9]);
        assert!(steps[0].created.is_empty());
    }

    #[test]
    fn lines_still_decide_the_power_of_a_group_with_a_square() {
        // row 1 (7,8,9) and column 0 (0,7,14) meet at 7, and 0,1,7,8 is also a square
        let mut g = board(&[(0, R), (1, R), (7, R), (8, R), (14, R), (15, Cell::Gem(5)), (16, R)]);
        assert_eq!(g.swap(16, 9).unwrap()[0].created, vec![(9, Cell::Special(0, Power::Bomb))]);
    }

    #[test]
    fn mixed_colours_and_blockers_make_no_square() {
        assert!(board(&[(0, R), (1, R), (7, R), (8, Cell::Gem(1))]).matches().is_empty());
        assert!(board(&[(0, R), (1, R), (7, R), (8, Cell::Stone)]).matches().is_empty());
        assert!(board(&[(0, R), (1, R), (7, R), (8, R)]).matches().len() == 4);
        assert!(board(&[(5, R), (6, R), (12, R), (13, R)]).matches().len() == 4); // the right edge
        assert!(board(&[(6, R), (7, R), (13, R), (14, R)]).matches().is_empty()); // wraps rows
    }

    #[test]
    fn a_square_formed_by_falling_pieces_cascades() {
        // clearing column 1 rows 4-6 drops R R from rows 2-3 beside column 0's R R: a square
        let g1 = Cell::Gem(2);
        let mut g = board(&[(35, R), (42, R), (15, R), (22, R), (29, g1), (36, g1), (44, g1)]);
        let steps = g.swap(44, 43).unwrap();
        assert!(steps.len() >= 2);
        assert!([35, 36, 42, 43].iter().all(|i| steps[1].cleared.contains(i)), "{:?}", steps[1].cleared);
    }

    #[test]
    fn four_in_a_row_makes_a_line_clearer_where_the_swap_landed() {
        // row 0: R R _ R, with an R below the gap at (2,1); swap it up
        let mut g = board(&[(0, R), (1, R), (3, R), (9, R)]);
        let steps = g.swap(9, 2).unwrap();
        assert_eq!(steps[0].created, vec![(2, Cell::Special(0, Power::Col))]);
        assert!((0..4).all(|i| steps[0].cleared.contains(&i))); // (row 1 also happens to match)
    }

    #[test]
    fn five_in_a_row_makes_a_star_and_an_l_makes_a_bomb() {
        let mut g = board(&[(0, R), (1, R), (3, R), (4, R), (9, R)]);
        assert_eq!(g.swap(9, 2).unwrap()[0].created, vec![(2, Cell::Special(0, Power::Star))]);
        // L: row 0 cells 0,1,(2) and column 2 cells 7*1+2, 7*2+2; mover lands on 2
        let mut g = board(&[(0, R), (1, R), (9, R), (16, R), (3, R)]);
        // swap (3) left into (2): row 0 becomes R R R, column 2 has R at 2, 9, 16
        assert_eq!(g.swap(3, 2).unwrap()[0].created, vec![(2, Cell::Special(0, Power::Bomb))]);
    }

    #[test]
    fn line_clearer_goes_off_when_matched_and_star_clears_a_colour() {
        let mut g = board(&[(14, Cell::Special(0, Power::Row)), (15, R), (23, R)]);
        let steps = g.swap(23, 16).unwrap(); // R R R on row 2 includes the Row piece
        assert_eq!(steps[0].fired, vec![(14, Power::Row)]);
        assert!((14..21).all(|i| steps[0].cleared.contains(&i)));

        let mut g = board(&[(24, Cell::Special(0, Power::Star))]);
        let blue = g.cells[25].color();
        let n = g.cells.iter().filter(|c| c.color() == blue).count();
        let steps = g.swap(24, 25).unwrap(); // no match needed
        assert_eq!(steps[0].cleared.len(), n + 1);
        assert_eq!(g.moves_left, 19);
    }

    #[test]
    fn star_with_a_red_row_does_not_fire_a_phantom_red_row() {
        let mut g = board(&[(24, Cell::Special(0, Power::Star)), (25, Cell::Special(0, Power::Row))]);
        assert_eq!(g.swap(24, 25).unwrap()[0].fired, vec![(25, Power::Star), (24, Power::Row)]);
    }

    #[test]
    fn two_line_clearers_make_a_cross() {
        let mut g = board(&[(24, Cell::Special(3, Power::Row)), (25, Cell::Special(4, Power::Row))]);
        let steps = g.swap(24, 25).unwrap();
        let c = &steps[0].cleared;
        assert!((21..28).all(|i| c.contains(&i)) && (0..7).all(|y| c.contains(&(y * 7 + 4))));
        assert_eq!(c.len(), 13);
    }

    #[test]
    fn combo_swaps_report_what_fired() {
        let mut g = board(&[(24, Cell::Special(0, Power::Star))]);
        assert_eq!(g.swap(24, 25).unwrap()[0].fired[0], (25, Power::Star)); // the Star moved to 25
        let mut g = board(&[(24, Cell::Special(3, Power::Row)), (25, Cell::Special(4, Power::Row))]);
        assert_eq!(g.swap(24, 25).unwrap()[0].fired, vec![(25, Power::Row), (25, Power::Col)]);
    }

    #[test]
    fn praise_scores_the_blast_not_just_the_waves() {
        let wave = |cleared: usize, fired: Vec<(usize, Power)>| Step { cleared: (0..cleared).collect(), fired, ..Default::default() };
        assert_eq!(praise(&[wave(3, vec![])]), None); // plain 3-match
        let mut g = board(&[(24, Cell::Special(3, Power::Bomb)), (25, Cell::Special(4, Power::Bomb))]);
        let steps = g.swap(24, 25).unwrap();
        let single = &steps[..1]; // one wave alone must already be wonderful
        assert!(praise(single) >= Some(2), "{:?}", praise(single));
        assert!(praise(&[wave(3, vec![]), wave(3, vec![]), wave(3, vec![])]) < praise(single));
    }

    #[test]
    fn parser_rejects_odd_files_with_a_line_number() {
        let head = "moves 5\ncolors 3\ngoal red 3\n";
        let e = |t: &str| parse(&format!("{head}{t}")).unwrap_err();
        assert_eq!(e("grid\n...\n...\nfrost\n...\n#..\n"), "line 9: frost '#' over an open cell");
        assert_eq!(e("grid\n##\n##\n"), "line 5: the grid is all holes");
        assert_eq!(parse("moves 5\ncolors 3\ngoal red 3\ngoal red 4\ngrid\n..\n").unwrap_err(), "line 4: duplicate goal 'red'");
    }

    #[test]
    fn unplayable_layout_is_a_loss_not_a_hang() {
        let l = parse("moves 5\ncolors 3\ngoal red 3\ngrid\n.#.\n#.#\n").unwrap(); // no two cells adjacent
        assert!(Game::new(&l, 1).over());
        assert_eq!(win_rate(&l, 5), 0.0);
    }

    #[test]
    fn a_spent_star_earns_no_rose_credit() {
        let l = parse("moves 5\ncolors 3\ngoal red 9\ngrid\n...\n...\n...\n").unwrap();
        let mut g = Game::new(&l, 2);
        g.cells = vec![Cell::Special(0, Power::Star), Cell::Gem(1), Cell::Gem(2), Cell::Gem(2), Cell::Gem(1), Cell::Gem(1), Cell::Gem(1), Cell::Gem(2), Cell::Gem(2)];
        g.swap(0, 1).unwrap();
        assert_eq!((g.cleared[0], g.goals[0].1), (0, 9));
    }

    #[test]
    fn cleared_counts_every_coloured_gem_by_colour() {
        let l = parse("moves 30\ncolors 5\ngoal red 999\ngoal blue 999\ngrid\n.......\n.......\n.......\n.......\n.......\n.......\n.......\n").unwrap();
        let mut g = Game::new(&l, 3);
        let mut popped = 0;
        for _ in 0..10 {
            let (a, b) = g.legal_moves()[0];
            for st in g.swap(a, b).unwrap() {
                popped += st.cleared.len() - st.fired.iter().filter(|f| f.1 == Power::Star).count();
            }
        }
        assert_eq!(g.cleared.iter().sum::<u32>() as usize, popped);
        assert_eq!((999 - g.goals[0].1, 999 - g.goals[1].1), (g.cleared[0], g.cleared[4]));
        assert_eq!(g.cleared[5], 0, "a 5-colour level never deals purple");
    }

    #[test]
    fn fair_move_prefers_a_goal_four_match_over_a_plain_three() {
        let l = parse("moves 5\ncolors 5\ngoal red 9\ngrid\n.........\n.........\n").unwrap();
        let mut g = Game::new(&l, 1);
        let r = |c: &[u8]| c.iter().map(|&c| Cell::Gem(c)).collect::<Vec<_>>();
        g.cells = [r(&[2, 4, 3, 3, 2, 0, 1, 0, 0]), r(&[4, 3, 2, 1, 4, 2, 0, 4, 3])].concat();
        assert!(g.legal_moves().first() == Some(&(1, 10)), "the plain 3-match comes first in scan order");
        assert_eq!(g.fair_move(), Some((6, 15)), "the red 4-match wins");
    }

    #[test]
    fn fair_move_counts_goal_gems_on_the_swapped_board() {
        // a non-goal 3-match swaps the only red out (it must score 0 goal); the 4-match elsewhere is better
        let l = parse("moves 5\ncolors 5\ngoal red 9\ngrid\n.........\n.........\n").unwrap();
        let mut g = Game::new(&l, 1);
        let r = |c: &[u8]| c.iter().map(|&c| Cell::Gem(c)).collect::<Vec<_>>();
        g.cells = [r(&[4, 2, 3, 2, 4, 2, 4, 1, 2]), r(&[3, 3, 0, 4, 2, 1, 1, 2, 1])].concat();
        assert!(g.legal_moves().contains(&(2, 11)));
        assert_eq!(g.fair_move(), Some((7, 16)), "the red-out 3-match earns no goal credit");
    }

    #[test]
    fn level_12_fair_move_makes_goal_progress() {
        let l = lvl("0012.txt");
        for seed in 0..10 {
            let g = Game::new(&l, seed);
            let left = Game::goal_left;
            let (a, b) = g.fair_move().unwrap();
            let mut t = g.clone();
            t.swap(a, b).unwrap();
            assert!(left(&t) < left(&g), "seed {seed}");
        }
    }
}
