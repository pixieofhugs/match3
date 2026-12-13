mod blockers;
mod chibi;
mod bumbleina;
mod effects;
mod jewel;
mod log;
mod platform;
mod plants;
mod screen;
mod screens;
mod sfx;
mod stage;
mod store;
mod tour;
mod ui;
use coven_core::{parse, win_rate, Cell, Game, Level, Power, Rng, Step, COLOR_NAMES};
use coven_meta::satchel::{Satchel, CHARMS, IN_LEVEL, NAMES, UNLOCK_AT};
use coven_meta::tutorial;
use ui::icon::{self, Gem, Icon, MOON_GLOW};
use ui::state::{Shape, State};
use ui::control::{self, blocked, header, lockets, ribbon, round_hit, tapped, Charm, CharmKind, Link, Locket, Pill, Ribbon, RoundButton, Segmented, Switch, Tail, TextField, Tile, Toggle};
use jewel::{draw_circle, draw_circle_lines, keys, Dust, Jewels, Pose, GEMS, LIGHT};
use macroquad::audio;
use macroquad::prelude::*;
use screen::{Effect, Event, Screen};
// the page change's drawing: these shadow the prelude's, so a part's arrival applies to everything drawn in it (#357)
use stage::{draw_arc, draw_ellipse, draw_ellipse_lines, draw_line, draw_mesh, draw_poly, draw_poly_lines, draw_rectangle, draw_texture_ex, draw_triangle};
use std::collections::VecDeque;
use ui::text::{measure, text, text_box, text_mid, wrap, Drop, Pen, Style};
use ui::theme::*;
// explicit, so it wins over the macroquad prelude's PINK
use ui::theme::PINK;

const PRAISE: [&str; 5] = ["sweet", "lovely", "wonderful", "magical", "iconic"];

#[derive(Clone)]
enum Phase {
    Swap(usize, usize),
    Bounce(usize, usize),
    /// cleared, power pieces going off, power pieces created
    Pop(Vec<usize>, Vec<(usize, Power)>, Vec<(usize, Cell)>),
    Fall(Step),
    /// The blocker hits of the wave that just popped (its `Step`'s clouds, frost, seeds, ribbons, jars,
    /// stones, brambles, towers and bramble growth).
    Hit(Step),
}
impl Phase {
    fn secs(&self) -> f32 {
        match self {
            Phase::Swap(..) => 0.12,
            Phase::Bounce(..) => 0.24,
            Phase::Pop(..) => 0.42, // wind-up, stretch, flare, pop
            Phase::Fall(_) => 0.22,
            Phase::Hit(..) => 0.0,
        }
    }
}

#[derive(Clone)]
struct Play {
    game: Game,
    shown: Vec<Cell>,
    queue: VecDeque<Phase>,
    t: f32,
    press: Option<(usize, Vec2)>,
    praise: Option<(&'static str, f32)>,
    /// The gems this swap's chain cleared, per colour, shown as a mote burst once it settles (#662).
    chain_cleared: [u32; 6],
    /// Per-cell jewel id, so a jewel keeps its own clocks as it falls.
    ids: Vec<u32>,
    next_id: u32,
    /// Seconds since each cell's jewel landed (for the landing squash).
    land: Vec<f32>,
    held: f32,
    dust: Vec<Dust>,
    /// Gauge per goal: motes arrived (shown fill eases toward it), total, pulse.
    filled: Vec<f32>,
    shown_fill: Vec<f32>,
    totals: Vec<f32>,
    pulse: Vec<f32>,
    /// Seconds the level-end screen has been showing.
    end_t: f32,
    /// Set by the loop each frame: the move bank is empty, so no swaps start.
    frozen: bool,
    /// Set when a swap was legal; the loop takes it and draws a move from the bank.
    swapped: bool,
    /// The win's leftover level moves have gone to the bank.
    credited: bool,
    /// The level's end (log line, event) has run once.
    ended: bool,
    /// The loss payout ran, on the frame the board first read as lost.
    lost_paid: bool,
    /// The cells `over()` last searched for a legal move, and whether there was none: it only searches again once they change.
    dead: std::cell::RefCell<(Vec<Cell>, bool)>,
    /// Set when the board is opened; it takes no swipes until the finger that opened it lifts.
    wait_lift: bool,
    /// Frost layers as shown, and the break effects playing: (effect, cell, start time).
    frost: Vec<u8>,
    fx: Vec<(effects::Fx, usize, f32)>,
    /// Star seeds collected, as shown (each counts when its effect starts).
    seeds: u32,
    /// Ribbons, jars, stones, brambles and towers on the board at the start, for the HUD's "n / N".
    tied: [u32; 5],
    /// Cascade waves popped since the last swap; each pops a tone higher.
    wave: usize,
    /// Hit-stop seconds left, and the board shake's size in px; both start when a blast goes off.
    stop: f32,
    shake: f32,
    /// Set by the loop each frame: the buzz toggle.
    buzz: bool,
    /// The satchel item tapped ready (design/levels.md order); the next board tap, or swipe for the fairy swap, uses it.
    armed: Option<usize>,
    /// Set when an item went off; the loop takes it and spends one use.
    used: Option<usize>,
    /// The pre-level charms picked on LevelStart (`satchel::CHARMS` order).
    charms: [bool; 3],
    /// A swap or an item has changed the board, so charms no longer drop onto it.
    touched: bool,
    /// Where each picked charm will land, and the gem it stands in for (#428): chosen when picked, so Cast keeps it.
    charm_at: [Option<(usize, Cell)>; 3],
    /// The swap the tutorial points at for a charm picked on its first board: (charm, swap).
    taught: Option<(usize, (usize, usize))>,
    /// The charm whose lesson was shown and is marked seen at the first swap, so a kill before it keeps the lesson due (#746).
    lesson: Option<usize>,
    /// Each charm's garland slot on screen, set as LevelStart draws it: Cast flies from here.
    charm_slot: [Vec2; 3],
    /// The charms that went onto the board this level (spent), and the loss that gave them back (#437).
    placed: [bool; 3],
    returned: bool,
    /// Jewel ids of charm pieces not yet matched: they pulse.
    pulsing: Vec<u32>,
    /// When a card last closed onto LevelStart (Cast ignores taps for `CAST_LOCK` after), and the ItemUnlock coins in flight.
    arrived: f32,
    coins: Option<(f32, usize)>,
    /// Blocker layers at the deal, so the lose screen can count blockers cleared.
    blockers: u32,
    /// Each blocker goal's layers at the deal, for the goal row and the lose screen.
    deal: Vec<(&'static str, u32)>,
    /// The "start" log line, written when the board is first shown: boards are also dealt off-screen.
    start: Option<String>,
    /// ElementIntro's card, up until the first legal swap (#297, #427).
    intro: Option<&'static tutorial::Intro>,
    /// ElementIntro's pointed swap, drawn as the hint until any legal swap or an item use.
    guide: Option<(usize, usize)>,
    /// Seconds with no swap, tap or item in play, and the swap the idle hint pulses once that passes `hint_after`.
    idle: f32,
    hint_after: f32,
    hint: Option<(usize, usize)>,
    /// The level's moves at the deal: the spell's orb holds moves_left of these.
    moves: u32,
    /// When each column last dropped a new rune in, for its moon's glint.
    dropped: Vec<f32>,
    /// The deal and every move on it, saved as `Save::run` so a killed app resumes this board (#633).
    rec: coven_meta::Run,
}

/// `Power` in `Run::opening`'s numbering; the index `POWERS.len()` there means a plain gem.
const POWERS: [Power; 4] = [Power::Row, Power::Col, Power::Bomb, Power::Star];

/// Seconds without a swap before the board pulses a move: quick while learning (levels 1-5, 1-based), then a minute (#634).
fn hint_after(level_no: usize) -> f32 {
    if level_no <= 5 { 5.0 } else { 60.0 }
}

/// `Some(first)` on every frame the finished level has settled, `first` true only the once: the log line runs on `first`, but the end event is sent every settled frame, since `Flow::step` drops events while busy.
fn end_due(pl: &mut Play) -> Option<bool> {
    let settled = pl.queue.is_empty() && pl.dust.iter().all(|d| !d.tally) && pl.over();
    settled.then(|| !std::mem::replace(&mut pl.ended, true))
}

/// Pays the level's end once, on the frame core decides it, so a restart or a kill mid-cascade can't lose it (#485).
fn pay_end(pl: &mut Play, save: &mut coven_meta::Save, idx: usize, seed: u64) -> Option<(Option<coven_meta::garden::Species>, [u32; 6])> {
    if pl.game.won() && !pl.credited {
        (pl.credited, save.run) = (true, None);
        let (s, mana) = save.level_won(idx, pl.game.moves_left, pl.game.cleared, seed);
        return Some((Some(s), mana));
    }
    if pl.over() && !pl.game.won() && !pl.lost_paid {
        (pl.lost_paid, save.run) = (true, None);
        return_charms(pl, &mut save.satchel, false); // the charms were spent for nothing: back they come (#437)
        return Some((None, save.garden.lose(pl.game.cleared)));
    }
    None
}

/// A legal swap's cost: one move from the bank, none on the welcome-back gift (#301).
fn draw_swap(bank: &mut coven_meta::MoveBank, gift: bool) {
    if !gift {
        bank.draw();
    }
}

/// The run saved at Cast: an unplayed board keeps its opening and charms, and the gift is set now, so a kill before the first swap resumes free (#798).
fn cast_run(pl: &mut Play, level: &Level, gift: bool) -> coven_meta::Run {
    if !pl.touched {
        pl.rec.opening = opening(level, pl);
        pl.rec.charms = pl.placed;
    }
    pl.rec.gift = gift;
    pl.rec.clone()
}

/// A frame that follows a long background gap runs the return check, as at launch (#488). True when it was a return.
fn resume_return(save: &mut coven_meta::Save, last: u64, now: u64) -> bool {
    coven_meta::focus::backgrounded(last, now) && save.open(now)
}

/// The idle clock one frame on: it runs while nothing is happening and resets the moment `busy`.
fn idle_tick(idle: f32, dt: f32, busy: bool) -> f32 {
    if busy { 0.0 } else { idle + dt }
}
impl Play {
    /// `Game::over`, but the legal-move search runs once per board, not once per call (#490).
    fn over(&self) -> bool {
        let g = &self.game;
        g.won() || g.moves_left == 0 || {
            let mut d = self.dead.borrow_mut();
            if d.0 != g.cells {
                *d = (g.cells.clone(), g.legal_moves().is_empty());
            }
            d.1
        }
    }
    #[cfg(test)]
    fn new(level: &Level, level_no: usize, seed: u64) -> Play {
        Play::dealt(level, level_no, seed, (0..level.colors).collect())
    }
    /// A board of level number `level_no` dealing `palette`'s colours: violet joins some levels once the Caves wake (#561).
    fn dealt(level: &Level, level_no: usize, seed: u64, palette: Vec<u8>) -> Play {
        let start = Some(format!("level={level_no} seed={seed} moves={}", level.moves));
        let rec = coven_meta::Run { level: level_no - 1, seed, palette: palette.clone(), ..Default::default() };
        let game = Game::with_palette(level, seed, palette);
        let n = game.cells.len();
        let g = game.goals.len();
        let game_w = game.w;
        let shown = game.cells.clone();
        Play {
            hint_after: hint_after(level_no),
            tied: [0, 1, 2, 3, 4].map(|k| tied(&shown, k)),
            shown,
            frost: game.frost.clone(),
            totals: game.goals.iter().map(|x| x.1 as f32).collect(),
            blockers: game.blockers_left(),
            deal: game.blocker_goals().iter().map(|&g| (g, game.blocker_left(g))).collect(),
            game,
            queue: VecDeque::new(),
            t: 0.0,
            press: None,
            praise: None,
            chain_cleared: [0; 6],
            ids: (0..n as u32).collect(),
            next_id: n as u32,
            land: vec![9.0; n],
            held: 0.0,
            dust: Vec::new(),
            filled: vec![0.0; g],
            shown_fill: vec![0.0; g],
            pulse: vec![0.0; g],
            end_t: 0.0,
            frozen: false,
            swapped: false,
            credited: false,
            ended: false,
            lost_paid: false,
            dead: Default::default(),
            wait_lift: false,
            fx: Vec::new(),
            seeds: 0,
            wave: 0,
            stop: 0.0,
            shake: 0.0,
            buzz: false,
            armed: None,
            used: None,
            charms: [false; 3],
            touched: false,
            charm_at: [None; 3],
            taught: None,
            lesson: None,
            charm_slot: [Vec2::ZERO; 3],
            placed: [false; 3],
            returned: false,
            pulsing: Vec::new(),
            arrived: -9.0,
            coins: None,
            start,
            intro: None,
            guide: None,
            idle: 0.0,
            hint: None,
            moves: level.moves,
            dropped: vec![-9.0; game_w],
            rec,
        }
    }
    /// The saved run's board: dealt again, then its opening pieces and moves replayed, since core is deterministic.
    /// None for a run this build can't replay (a cell off the board, a bad palette); a move that no longer goes
    /// (the level was edited) ends the replay there.
    fn resume(level: &Level, r: &coven_meta::Run, save: &coven_meta::Save) -> Option<Play> {
        // 3+ distinct colours, as level files hold (core's deal loops forever on fewer); opening colours must be real gems
        let mut distinct = r.palette.clone();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() < 3 || distinct.iter().any(|&c| c as usize >= GEMS.len()) || r.opening.iter().any(|o| o.1 as usize >= GEMS.len()) {
            return None;
        }
        let mut pl = Play::dealt(level, r.level + 1, r.seed, r.palette.clone());
        let n = pl.game.cells.len() as u32;
        if r.opening.iter().any(|o| o.0 >= n || o.2 as usize > POWERS.len()) || r.moves.iter().any(|m| m.1 >= n || m.2 >= n) {
            return None;
        }
        for &(i, c, p) in &r.opening {
            pl.game.cells[i as usize] = POWERS.get(p as usize).map_or(Cell::Gem(c), |&q| Cell::Special(c, q));
        }
        let g = &mut pl.game;
        let done = r.moves.iter().take_while(|&&(k, a, b)| {
            let (a, b) = (a as usize, b as usize);
            match k {
                0 => g.swap(a, b),
                1 => g.pin(a),
                3 => g.fairy_swap(a, b),
                5 => g.shooting_star(a),
                6 => g.twirl(),
                _ => None,
            }
            .is_some()
        });
        let done = done.count();
        pl.rec = coven_meta::Run { moves: r.moves[..done].to_vec(), ..r.clone() };
        pl.shown = pl.game.cells.clone();
        pl.frost = pl.game.frost.clone();
        pl.seeds = pl.game.seeds_collected;
        pl.filled = pl.totals.iter().zip(&pl.game.goals).map(|(t, g)| t - g.1 as f32).collect();
        pl.shown_fill = pl.filled.clone();
        (pl.placed, pl.touched, pl.start) = (r.charms, done > 0, None);
        if done == 0 {
            // #730, #746: killed before the first swap, the lesson card and a charm's guide come back
            let level_no = r.level as u32 + 1;
            let intro = tutorial::intro(level_no).is_some_and(|it| tutorial::due(save, it.id));
            let lesson = (0..3).filter(|&n| !intro && r.charms[n] && tutorial::due(save, &tutorial::charm(CHARMS[n]))).find_map(|n| {
                let i = (0..pl.game.cells.len()).find(|&i| matches!(pl.game.cells[i], Cell::Special(_, q) if [Power::Row, Power::Bomb, Power::Star][n] == q || (n == 0 && q == Power::Col)))?;
                Some((n, charm_swap(&pl.game, i)?))
            });
            pl.lesson = lesson.map(|l| l.0);
            start_intro(&mut pl, save, level_no, lesson.map(|l| l.1));
        }
        log::log("resume", &format!("level={} seed={} moves={done}", r.level + 1, r.seed));
        Some(pl)
    }
}

/// The charms to drop as Play starts: the picks, cleared so they go off once, and only on a board no swap or item has touched.
fn take_charms(picked: &mut [bool; 3], touched: bool) -> [bool; 3] {
    let p = std::mem::take(picked);
    if touched { [false; 3] } else { p }
}

/// Seconds LevelStart ignores Cast after a card closes onto it, so a double-tap can't skip it (#458).
const CAST_LOCK: f32 = 0.4;

/// How awake Cast is, 0 to 1, `now` seconds after a card closed onto LevelStart at `arrived`: taps count at 1.
fn cast_lit(now: f32, arrived: f32) -> f32 {
    ((now - arrived) / CAST_LOCK).clamp(0.0, 1.0)
}

/// Puts each picked charm's power piece on its board cell, and takes an unpicked one off (#428). The cell is chosen
/// here, once: a charm's first board with the tutorial on (`teach[n]`) takes the gem where one swap fires it best.
fn sync_charms(pl: &mut Play, teach: [bool; 3]) {
    for (n, p) in [Power::Row, Power::Bomb, Power::Star].into_iter().enumerate() {
        match (pl.charms[n], pl.charm_at[n]) {
            (true, None) if !pl.touched => {
                let mut g = pl.game.clone();
                let lesson = (teach[n] && pl.taught.is_none()).then(|| g.teach_charm(p)).flatten();
                let (i, piece, swap) = match lesson {
                    Some((i, swap)) => (i, g.cells[i], Some(swap)),
                    None => match g.charm(p).map(|i| (i, g.cells[i], None)) {
                        Some(r) => r,
                        None => {
                            pl.charms[n] = false; // no plain gem left to carry it
                            continue;
                        }
                    },
                };
                pl.charm_at[n] = Some((i, pl.game.cells[i]));
                pl.game.cells[i] = piece;
                pl.shown[i] = piece;
                if let Some(swap) = swap {
                    pl.taught = Some((n, swap));
                } else if pl.taught.is_some_and(|(_, (a, b))| a == i || b == i || pl.game.clone().swap(a, b).is_none()) {
                    (pl.taught, pl.guide) = (None, None); // #729: a later charm broke the lesson's swap
                }
            }
            (false, Some((i, was))) => {
                pl.game.cells[i] = was;
                pl.shown[i] = was;
                pl.charm_at[n] = None;
                pl.taught = pl.taught.filter(|t| t.0 != n);
            }
            _ => {}
        }
    }
}

/// The swap that fires the charm piece on cell `i` and clears the most, as the guide's pointer (the swap `teach_charm` chose at Cast).
fn charm_swap(g: &Game, i: usize) -> Option<(usize, usize)> {
    let Cell::Special(_, p) = g.cells[i] else { return None };
    g.legal_moves()
        .into_iter()
        .filter(|&(a, b)| a == i || b == i)
        .filter_map(|(a, b)| {
            let steps = g.clone().swap(a, b)?;
            steps.iter().any(|s| s.fired.iter().any(|&(_, f)| f == p)).then(|| (steps.iter().map(|s| s.cleared.len()).sum::<usize>(), (a, b)))
        })
        .max_by_key(|&(n, _)| n)
        .map(|(_, swap)| swap)
}

/// ElementIntro, the first time this level starts while the tutorial has it due; the combo card's board shows a
/// clearer beside a bomb, and the hand points at swapping them.
fn start_intro(pl: &mut Play, save: &coven_meta::Save, level_no: u32, teach: Option<(usize, usize)>) {
    pl.intro = tutorial::intro(level_no).filter(|it| tutorial::due(save, it.id));
    let combo = pl.intro.filter(|it| it.id == "element:combos").and_then(|_| pl.game.teach_combo());
    if let Some((a, b)) = combo {
        (pl.shown[a], pl.shown[b]) = (pl.game.cells[a], pl.game.cells[b]);
    }
    // a blocker lesson clears one blocker, so the player can repeat it; the greedy bot would wipe several
    let blocker = pl.intro.filter(|it| it.blocker()).and_then(|_| pl.game.teach_blocker());
    // a power lesson swaps to make that very piece (#658); the greedy bot only sometimes does
    let shape = match pl.intro.map(|it| it.id) {
        Some("element:clearer") => Some(Power::Row),
        Some("element:bomb") => Some(Power::Bomb),
        Some("element:star") => Some(Power::Star),
        _ => None,
    };
    let shape = shape.and_then(|p| pl.game.teach_shape(p));
    if shape.is_some() {
        pl.shown = pl.game.cells.clone(); // a planted shape rewrote gems
    }
    pl.guide = combo.or(blocker).or(shape).or_else(|| pl.intro.and_then(|_| pl.game.bot_move())).or(teach);
}

/// Cast: each picked charm's piece is already on its cell; spend its use, start its flight and its pulse.
/// Returns the tutorial swap to point at, if a charm's first board is due (#428).
fn cast_charms(pl: &mut Play, sat: &mut Satchel, now: f32) -> Option<(usize, (usize, usize))> {
    let picked = take_charms(&mut pl.charms, pl.touched);
    for n in 0..3 {
        let Some((i, was)) = pl.charm_at[n].take() else { continue };
        if picked[n] && sat.spend(CHARMS[n]) {
            pl.placed[n] = true;
            pl.pulsing.push(pl.ids[i]);
            pl.fx.push((effects::Fx::Charm { k: n, from: pl.charm_slot[n] }, i, now));
        } else {
            pl.game.cells[i] = was; // not cast (resumed board, or no use left): the gem stays
        }
    }
    pl.shown = pl.game.cells.clone();
    pl.taught.take().filter(|&(n, _)| pl.placed[n])
}

/// The pieces put on the dealt board before its first move (cast charms' powers, a combo lesson's powers and planted plain gems), as `Run::opening`.
fn opening(level: &Level, pl: &Play) -> Vec<(u32, u8, u8)> {
    let fresh = Game::with_palette(level, pl.rec.seed, pl.rec.palette.clone());
    let placed = pl.game.cells.iter().zip(&fresh.cells).enumerate().filter(|(_, (now, was))| now != was);
    // a plain gem (a planted lesson shape, #658) is power index POWERS.len()
    placed
        .filter_map(|(i, (c, _))| match *c {
            Cell::Special(k, p) => Some((i as u32, k, POWERS.iter().position(|&q| q == p)? as u8)),
            Cell::Gem(k) => Some((i as u32, k, POWERS.len() as u8)),
            _ => None,
        })
        .collect()
}

/// A lost level hands back every pre-level charm it spent; a won one keeps them spent (#437). True when any came back.
fn return_charms(pl: &mut Play, sat: &mut Satchel, won: bool) -> bool {
    if won || pl.returned {
        return false;
    }
    pl.returned = std::mem::take(&mut pl.placed).iter().enumerate().fold(false, |any, (n, &p)| {
        if p {
            sat.give_back(CHARMS[n]);
        }
        any || p
    });
    pl.returned
}

/// Ids after a fall: fallers keep theirs, spawned jewels get fresh ones.
fn fall_ids(ids: &[u32], s: &Step, next: u32) -> Vec<u32> {
    let mut out = ids.to_vec();
    for &(from, to) in &s.falls {
        out[to] = ids[from];
    }
    for (k, &i) in s.spawned.iter().enumerate() {
        out[i] = next + k as u32;
    }
    out
}


/// The level's spell on the board's HUD (#393), in mockup px from the HUD band's top-left: centre and rim radius.
const SPELL: (f32, f32, f32) = (195.0, 82.0, 56.0);
/// Angle of goal socket `k` of `n` on the spell's rim: one at the top, two on the flanks, four on the diagonals.
fn socket_angle(k: usize, n: usize) -> f32 {
    let even = n.is_multiple_of(2);
    let n = n.max(1) as f32;
    -TAU / 4.0 + k as f32 * TAU / n + if even { TAU / (2.0 * n) } else { 0.0 }
}
/// Goal socket `k` of `n` on screen, from the layout's HUD origin.
fn socket_at(hud: Vec2, m: f32, k: usize, n: usize) -> Vec2 {
    hud + (vec2(SPELL.0, SPELL.1) + Vec2::from_angle(socket_angle(k, n)) * SPELL.2) * m
}
/// Where a collected star seed flies: the seeds goal's socket, or the spell's middle when seeds are not a goal.
fn seed_target(pl: &Play, u: f32) -> Vec2 {
    let (hud, m) = (Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).hud, 540.0 / 390.0 * u);
    let n = pl.totals.len() + pl.deal.len();
    match pl.deal.iter().position(|g| g.0 == "seeds") {
        Some(k) => socket_at(hud, m, pl.totals.len() + k, n),
        None => hud + vec2(SPELL.0, SPELL.1) * m,
    }
}
/// Where each goal's stardust flies: its socket on the spell's rim, colour goals first, then blockers.
fn gauge_targets(pl: &Play, u: f32) -> Vec<Vec2> {
    let hud = Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).hud;
    let n = pl.totals.len() + pl.deal.len();
    (0..n).map(|k| socket_at(hud, 540.0 / 390.0 * u, k, n)).collect()
}
/// A blocker break's own star dust: it flies to that blocker's goal chip, or just sparkles out when the level has no such goal (#761).
fn break_dust(pl: &mut Play, b: &Board, goal: &str, at: Vec2, color: Color) {
    let to = pl.deal.iter().position(|g| g.0 == goal).map(|k| pl.totals.len() + k);
    jewel::burst(at, b.cs * 0.34, color, to, &mut pl.dust);
}

/// A praised chain, once the board settles: motes in each colour it cleared fly to that colour's gauge (goal colours; the rest sparkle out) (#662).
fn mana_burst(pl: &mut Play, b: &Board) {
    let cleared = std::mem::take(&mut pl.chain_cleared);
    if pl.praise.is_none() {
        return;
    }
    let mid = b.o + vec2(b.cs * b.w as f32, b.cs * pl.game.h as f32) / 2.0;
    for c in (0..6).filter(|&c| cleared[c] > 0) {
        let goal = pl.game.goals.iter().position(|g| g.0 as usize == c);
        let at = mid + vec2((c as f32 - 2.5) * b.cs * 0.7, 0.0);
        let first = pl.dust.len();
        jewel::burst(at, b.cs * 0.34, GEMS[c], goal, &mut pl.dust);
        pl.dust[first..].iter_mut().for_each(|d| d.tally = false);
    }
}

struct Board {
    o: Vec2,
    cs: f32,
    w: usize,
}
/// Where the board screen's pieces go: the HUD band's top-left (mockup (0, 0)), board, satchel tray.
struct PlayLayout {
    hud: Vec2,
    board: Board,
    tray: Rect,
}
impl Board {
    fn fit(w: usize, h: usize, top: f32, bottom: f32) -> Board {
        let cs = (screen_width() * 0.94 / w as f32).min((screen_height() - top - bottom) / h as f32);
        let o = vec2((screen_width() - cs * w as f32) / 2.0, top + (screen_height() - top - bottom - cs * h as f32) / 2.0);
        Board { o, cs, w }
    }
    /// The board screen (#153, #393), from the screen size alone. The board sits Board.png's gap under the HUD
    /// band, keeps a side margin wide enough for the frame's corner sparkles, and the satchel follows the praise
    /// gap; leftover height splits evenly above the HUD and below the satchel.
    fn play(sw: f32, sh: f32, w: usize, h: usize) -> PlayLayout {
        let u = sw.min(sh * 0.5625) / 540.0;
        let m = 540.0 / 390.0 * u;
        let x0 = sw / 2.0 - 270.0 * u;
        let pad = 6.0 * u; // the frame sits this far outside the cells
        let top = 156.0 * u + 34.0 * m + 16.0 * m + pad; // the HUD band, then the gap to the board's frame
        let below = 56.0 * m + 76.0 * u + 18.0 * m; // praise gap, the satchel, the mockup's bottom padding
        let (wf, hf) = (w as f32, h as f32);
        // jewel::frame's corner sparkles reach 0.45 cells past the frame's corners
        let cs = ((540.0 * u - 2.0 * pad - 32.0 * m) / wf).min((540.0 * u - 2.0 * pad) / (wf + 0.9)).min((sh - top - pad - below) / hf);
        let tray_y = top + cs * hf + pad + 56.0 * m;
        let dy = ((sh - tray_y - 76.0 * u - 18.0 * m) / 2.0).max(0.0);
        let board = Board { o: vec2((sw - cs * wf) / 2.0, top + dy), cs, w };
        PlayLayout { hud: vec2(x0, dy), board, tray: Rect::new(x0 + 80.0 * u, tray_y + dy, 380.0 * u, 76.0 * u) }
    }
    fn center(&self, i: usize) -> Vec2 {
        self.o + vec2((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5) * self.cs
    }
    fn at(&self, p: Vec2, h: usize) -> Option<usize> {
        let q = (p - self.o) / self.cs;
        (q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.w && (q.y as usize) < h).then(|| q.y as usize * self.w + q.x as usize)
    }
}

thread_local! {
    /// The current screen transition (#90): how backdrops fade, and whether taps are held.
    static SHOWN: std::cell::Cell<(screen::Shown, bool)> = const { std::cell::Cell::new((screen::SETTLED, false)) };
    /// A button's tick waits for the end of the frame, so a bigger sound for the same press can replace it (#250).
    static TICK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// A press that counts as a tap: none while a screen is coming in or going out, or on Bumbleina's bubble.
fn pressed() -> bool {
    tap_now() && !screens::bubble_eats()
}
/// A press while no screen is moving, whatever it lands on.
fn tap_now() -> bool {
    press_edge() && stage::live()
}
/// A press while no screen is moving, before any part's liveness (the hold tracker's: a part says live as it draws).
fn press_edge() -> bool {
    (is_mouse_button_pressed(MouseButton::Left) || FAKE.get().is_some() || TOUCHED.get()) && !SHOWN.get().1
}
/// A popup's frame (#358): no card, so just the board's star border, threading out from top-centre. Part 0 of its parts.
fn popup_frame(r: Rect, m: f32) {
    stage::part(0, r);
    star_edge(r, 20.0 * m, m, true, 0.0);
}
/// A full-screen dim layer, faded with the transition and never scaled by it.
fn backdrop(c: Color) {
    push_camera_state();
    set_default_camera();
    // raw: the scrim fades by its own `scrim`, not also by the popup layer's alpha
    stage::draw_rectangle_raw(0.0, 0.0, screen_width(), screen_height(), fade(c, SHOWN.get().0.scrim));
    pop_camera_state();
}
/// Draws what follows in the transition's pose; `unpose` puts the camera back and adds the veil.
fn pose(s: screen::Shown) {
    let (w, h) = (screen_width(), screen_height());
    let z = 2.0 * s.scale;
    set_camera(&Camera2D { target: vec2(w, h) / 2.0, zoom: vec2(z / w, z / h), offset: vec2(0.0, -2.0 * s.rise), ..Default::default() });
}
fn unpose(s: screen::Shown) {
    set_default_camera();
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, fade(NIGHT, s.veil));
}
/// How far down the board `p` is: 0 on the top row, 1 on the bottom (a star seed grows as it falls).
fn fall(b: &Board, p: Vec2, cells: usize) -> f32 {
    let rows = (cells / b.w).max(2) as f32;
    (((p.y - b.o.y) / b.cs - 0.5) / (rows - 1.0)).clamp(0.0, 1.0)
}
#[allow(clippy::too_many_arguments)]
fn draw_piece(jw: &Jewels, cell: Cell, p: Vec2, r: f32, fall: f32, now: f32, id: u32, pose: Pose) {
    match cell {
        Cell::Gem(g) => jw.draw(g, p, r, now, id, pose),
        Cell::Special(_, Power::Star) => jw.power(Power::Star, 0, p, r, now, id, pose),
        Cell::Special(g, k) => {
            jw.power(k, g, p, r, now, id, pose);
            jw.draw(g, p, r, now, id, pose);
        }
        Cell::Seed => jw.star_seed(p, r * 1.3, fall, now, id),
        Cell::Ribbon(g) => {
            jw.draw(g, p, r, now, id, pose);
            jw.ribbon(p, r * 1.15, now, id);
        }
        _ => {}
    }
}

/// Ribbons (`k` 0), jars (1), stones (2), brambles (3) or towers (4) on `cells`.
fn tied(cells: &[Cell], k: usize) -> u32 {
    let kind = |c: &Cell| matches!((k, c), (0, Cell::Ribbon(_)) | (1, Cell::Jar(..)) | (2, Cell::Stone) | (3, Cell::Bramble) | (4, Cell::Tower(_, 0)));
    cells.iter().filter(|c| kind(c)).count() as u32
}

/// Drawn as a piece (so it pops with its match): pieces and tied gems.
fn drawn(c: Cell) -> bool {
    c.is_piece() || matches!(c, Cell::Ribbon(_))
}

/// An editor pill's tap: its exact rect. The kit's 44 px minimum would overlap the editor's tight rows and fire two pills.
fn pill_hit(r: Rect, p: Vec2) -> bool {
    r.contains(p)
}

/// Left-to-right button row; returns true on the frame it's tapped.
struct Row {
    x: f32,
    y: f32,
    h: f32,
}
impl Row {
    /// A pill button: secondary (dark, silver) or `primary` pink; `gem` puts that gem's sigil at its left.
    fn pill(&mut self, w: f32, label: &str, primary: bool, gem: Option<(&Jewels, u8)>) -> bool {
        let r = Rect::new(self.x, self.y, w, self.h);
        self.x += w + self.h * 0.2;
        let (m, now) = (self.h / 44.0, get_time() as f32);
        let pill = if primary { Pill::primary(r, "") } else { Pill::secondary(r, "") };
        pill.scale(m / Mock::new().m).paint(); // the editor sizes by its own unit
        let hit = pressed() && pill_hit(r, pointer());
        if hit {
            control::landed(r);
        }
        let pen = if primary { Style::Heading.tint(WHITE) } else { Style::Body.tint(SILVER) };
        let shift = if gem.is_some() { r.h * 0.3 } else { 0.0 };
        text_mid(pen.px(r.h * 0.5), label, r.center() + vec2(shift, 0.0), 0.5);
        if let Some((jw, g)) = gem {
            jw.draw(g, vec2(r.x + r.h * 0.6, r.center().y), r.h * 0.3, now, 0, Pose::default());
        }
        hit
    }
    fn btn(&mut self, w: f32, label: &str) -> bool {
        self.pill(w, label, false, None)
    }
    fn label(&mut self, w: f32, s: &str) {
        text(Style::Body.px(self.h * 0.55).tint(LABEL), s, vec2(self.x + w / 2.0, self.y + self.h * 0.68), 0.5);
        self.x += w + self.h * 0.2;
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

fn draw_tiles(b: &Board, cells: &[Cell]) {
    for (i, c) in cells.iter().enumerate() {
        if *c != Cell::Hole {
            let p = b.center(i) - Vec2::splat(b.cs * 0.48);
            draw_rectangle(p.x, p.y, b.cs * 0.96, b.cs * 0.96, TILE);
        }
    }
}

fn draw_play(pl: &Play, b: &Board, jw: &Jewels) {
    let r = b.cs * 0.34;
    let now = get_time() as f32;
    let b = &Board { o: b.o + vec2((now * 91.0).sin(), (now * 73.0).cos()) * pl.shake, cs: b.cs, w: b.w };
    draw_tiles(b, &pl.shown);
    draw_blockers(pl, b, jw, now);
    let u = (pl.t / pl.queue.front().map_or(1.0, |p| p.secs())).min(1.0);
    let t = ease(u);
    if let Some(Phase::Fall(s)) = pl.queue.front() {
        let ids = fall_ids(&pl.ids, s, pl.next_id);
        for (i, c) in s.after.iter().enumerate() {
            if drawn(*c) {
                let start = if let Some(&(from, _)) = s.falls.iter().find(|f| f.1 == i) {
                    b.center(from)
                } else if s.spawned.contains(&i) {
                    let n = s.spawned.iter().filter(|&&j| j % b.w == i % b.w).count();
                    b.center(i) - vec2(0.0, n as f32 * b.cs)
                } else {
                    b.center(i)
                };
                let moving = start != b.center(i);
                // falls accelerate (ease-in) and stretch while moving
                let pose = if moving { Pose { sx: 0.9, sy: 1.12, ..Default::default() } } else { Pose::default() };
                let at = start.lerp(b.center(i), u * u);
                draw_piece(jw, *c, at, r, fall(b, at, s.after.len()), now, ids[i], pose);
            }
        }
        return;
    }
    for (i, c) in pl.shown.iter().enumerate() {
        // a charm's pendant is still dropping onto this cell: its piece blooms out of it at 0.55 (#761)
        let blooming = pl.fx.iter().any(|&(fx, at, t0)| at == i && matches!(fx, effects::Fx::Charm { .. }) && (now - t0) / fx.secs() < 0.55);
        if !drawn(*c) || blooming {
            continue;
        }
        let mut p = b.center(i);
        let mut pose = Pose::default();
        match pl.queue.front() {
            Some(Phase::Swap(a, bb)) | Some(Phase::Bounce(a, bb)) if i == *a || i == *bb => {
                let k = if matches!(pl.queue.front(), Some(Phase::Bounce(..))) { 0.5 - (t - 0.5).abs() } else { t };
                let other = if i == *a { *bb } else { *a };
                p = p.lerp(b.center(other), k);
            }
            Some(Phase::Pop(cleared, ..)) if cleared.contains(&i) => {
                // squat (wind-up), stretch up, flare white, pop
                pose = Pose {
                    sx: keys(u, &[(0.0, 1.0), (0.35, 1.2), (0.55, 0.84), (0.7, 1.04), (1.0, 1.04)]),
                    sy: keys(u, &[(0.0, 1.0), (0.35, 0.8), (0.55, 1.2), (0.7, 1.0), (1.0, 1.0)]),
                    dy: keys(u, &[(0.0, 0.0), (0.35, 0.0), (0.55, -0.22), (1.0, -0.28)]),
                    white: keys(u, &[(0.0, 0.0), (0.5, 0.0), (0.8, 0.9), (1.0, 1.0)]),
                    scale: keys(u, &[(0.0, 1.0), (0.82, 1.25), (1.0, 0.3)]),
                    alpha: keys(u, &[(0.0, 1.0), (0.85, 1.0), (1.0, 0.0)]),
                    halo: keys(u, &[(0.0, 1.0), (0.8, 2.0), (1.0, 2.4)]),
                    lean: 0.0,
                    idle: false,
                };
            }
            _ => {
                if pl.press.is_some_and(|(j, _)| j == i) && c.is_piece() {
                    // picked up: squat, hop, settle into a hover, then a little wiggle
                    let h = pl.held;
                    pose.dy = keys(h / 0.5, &[(0.0, 0.0), (0.15, 0.06), (0.45, -0.3), (0.7, -0.16), (1.0, -0.2)]);
                    pose.sx = keys(h / 0.5, &[(0.0, 1.0), (0.15, 1.16), (0.4, 0.88), (0.65, 1.05), (1.0, 1.0)]);
                    pose.sy = keys(h / 0.5, &[(0.0, 1.0), (0.15, 0.84), (0.4, 1.14), (0.65, 0.96), (1.0, 1.0)]);
                    pose.lean = keys(h / 0.9, &[(0.0, 0.0), (0.6, 0.0), (0.72, -6.0), (0.84, 5.0), (0.94, -2.0), (1.0, 0.0)]);
                    pose.halo = 1.5;
                } else if pl.land[i] < 0.32 {
                    let v = pl.land[i] / 0.32;
                    pose.sx = keys(v, &[(0.0, 1.2), (0.35, 0.92), (0.7, 1.03), (1.0, 1.0)]);
                    pose.sy = keys(v, &[(0.0, 0.78), (0.35, 1.1), (0.7, 0.98), (1.0, 1.0)]);
                } else if pl.pulsing.contains(&pl.ids[i]) {
                    let k = 0.5 + 0.5 * (now * 4.0).sin();
                    (pose.scale, pose.halo) = (1.0 + 0.07 * k, 1.3 + 0.6 * k);
                    jw.glow(p, b.cs * (0.8 + 0.3 * k), fade(GLOW_SELECTED, 0.35 + 0.25 * k));
                }
            }
        }
        draw_piece(jw, *c, p, r, fall(b, p, pl.shown.len()), now, pl.ids[i], pose);
    }
    if let Some((a, c)) = pl.hint {
        let k = 0.5 + 0.5 * (now * 9.4).sin(); // about 1.5 pulses a second
        for i in [a, c] {
            draw_circle_lines(b.center(i).x, b.center(i).y, b.cs * 0.4, b.cs * 0.03, CHARGE_RING.with_alpha(0.3 + 0.3 * k));
        }
    }
    // power pieces going off
    if let Some(Phase::Pop(cleared, fired, _)) = pl.queue.front() {
        let fade = 1.0 - u;
        let (bw, bh) = (b.cs * b.w as f32, b.cs * pl.game.h as f32);
        for &(i, k) in fired {
            let c0 = b.center(i);
            let col = pl.shown[i].color().map_or(WHITE, |c| GEMS[c as usize]);
            let mut wide = col;
            wide.a = 0.45 * fade;
            let core = WHITE.with_alpha(fade);
            let reach = (u * 2.5).min(1.0);
            match k {
                Power::Row | Power::Col => {
                    let (a, z) = if k == Power::Row {
                        (vec2(c0.x - (c0.x - b.o.x) * reach, c0.y), vec2(c0.x + (b.o.x + bw - c0.x) * reach, c0.y))
                    } else {
                        (vec2(c0.x, c0.y - (c0.y - b.o.y) * reach), vec2(c0.x, c0.y + (b.o.y + bh - c0.y) * reach))
                    };
                    draw_line(a.x, a.y, z.x, z.y, b.cs * 0.7, wide);
                    draw_line(a.x, a.y, z.x, z.y, b.cs * 0.16, core);
                    for e in [a, z] {
                        jewel::sparkle(e, b.cs * 0.45, now * 300.0, core);
                    }
                }
                Power::Bomb => {
                    jw.glow(c0, b.cs * 2.2 * reach, wide);
                    draw_circle_lines(c0.x, c0.y, b.cs * 1.7 * ease(u), b.cs * 0.12 * fade, core);
                }
                Power::Star => {
                    for &j in cleared {
                        let q = c0.lerp(b.center(j), reach);
                        draw_line(c0.x, c0.y, q.x, q.y, b.cs * 0.06, WHITE.with_alpha(0.7 * fade));
                    }
                    jw.glow(c0, b.cs * 3.0 * reach, BOLT_GLOW.with_alpha(0.6 * fade));
                }
            }
        }
    }
}

/// Frost under the pieces, and clouds, jars, stones, brambles and towers in their cells, as currently shown.
fn draw_blockers(pl: &Play, b: &Board, jw: &Jewels, now: f32) {
    for i in 0..pl.shown.len() {
        let (c, h, seed) = (b.center(i), b.cs * 0.5, i as u32 * 7 + 3);
        if pl.frost[i] > 0 {
            jw.frost(c, h, pl.frost[i], now, seed);
        }
        if let Cell::Cloud(n) = pl.shown[i] {
            jw.cloud(c, h, n, now, seed);
        }
        match pl.shown[i] {
            Cell::Stone => jw.stone(c, h, now, seed),
            Cell::Bramble => jw.bramble(c, h, now, seed),
            // a tower is drawn once, from its top-left cell, over its 2x2 block
            Cell::Tower(n, 0) => jw.tower(c + Vec2::splat(h), h, n, now, seed),
            _ => {}
        }
        if let Cell::Jar(ci, n) = pl.shown[i] {
            jw.jar(c, h, ci as usize, n, now, seed);
            // the charge, in a corner badge (6 bursts it)
            let at = c + vec2(0.68, 0.68) * h;
            draw_circle(at.x, at.y, 0.3 * h, SOCKET_DARK.with_alpha(0.9));
            draw_circle_lines(at.x, at.y, 0.3 * h, 0.05 * h, GEMS[ci as usize]);
            text(Style::Caption.px(0.48 * h).tint(WHITE), &n.to_string(), vec2(at.x, at.y + 0.17 * h), 0.5);
        }
    }
}

fn draw_fx(pl: &Play, b: &Board, jw: &Jewels) {
    let now = get_time() as f32;
    for &(fx, i, t0) in &pl.fx {
        // a tower's effect sits on the middle of its 2x2 block, from its top-left cell
        let c = b.center(i) + if matches!(fx, effects::Fx::Tower { .. }) { Vec2::splat(b.cs * 0.5) } else { Vec2::ZERO };
        jw.effect(fx, c, b.cs * 0.5, (now - t0) / fx.secs(), i as u32);
    }
}

/// ElementIntro (#427): a legal swap is the card's okay. Marks it seen and clears the card and its pointer.
fn swipe_dismisses_intro(pl: &mut Play, save: &mut coven_meta::Save) -> bool {
    if !pl.swapped {
        return false;
    }
    let Some(it) = pl.intro.take() else { return false };
    tutorial::seen(save, it.id);
    pl.guide = None;
    true
}

/// `teach`: the tutorial is on, so arming an item says what it does.
fn step_play(pl: &mut Play, b: &Board, h: usize, u: f32, satchel: &Satchel, teach: bool) {
    dead_hook(pl);
    let dt = get_frame_time();
    let now = get_time() as f32;
    pl.fx.retain(|&(fx, _, t0)| now - t0 < fx.secs());
    pl.pulsing.retain(|id| pl.ids.contains(id)); // a charm piece pulses until it is matched away
    pl.land.iter_mut().for_each(|l| *l += dt);
    pl.pulse.iter_mut().for_each(|p| *p = (*p - dt * 3.0).max(0.0));
    pl.held = if pl.press.is_some() { pl.held + dt } else { 0.0 };
    // the idle hint (follows the tutorial switch): any touch, swap, item or settling board resets it
    let busy = !teach || !pl.queue.is_empty() || pl.press.is_some() || pl.armed.is_some() || pl.guide.is_some() || pl.over() || pl.frozen || is_mouse_button_down(MouseButton::Left);
    pl.idle = idle_tick(pl.idle, dt, busy);
    if pl.idle < pl.hint_after {
        pl.hint = None;
    } else if pl.hint.is_none() {
        pl.hint = pl.game.legal_moves().first().copied();
    }
    let targets = gauge_targets(pl, u);
    for g in jewel::step_dust(&mut pl.dust, &targets, dt, u) {
        if let Some(f) = pl.filled.get_mut(g) {
            *f += 1.0 / 7.0; // 7 motes per jewel; a blocker's chip counts from the board, so its dust only lands
            pl.pulse[g] = 1.0;
        }
    }
    for k in 0..pl.filled.len() {
        pl.shown_fill[k] += (pl.filled[k] - pl.shown_fill[k]) * (dt * 10.0).min(1.0);
    }
    pl.shake *= (1.0 - dt * 12.0).max(0.0);
    if pl.stop > 0.0 {
        pl.stop -= dt;
        return;
    }
    if let Some(phase) = pl.queue.front() {
        // impact: the moment a Pop's beams reach full length (`reach` in draw_play)
        if let Phase::Pop(cleared, fired, _) = phase {
            let hit = 0.4 * phase.secs();
            if pl.t < hit && pl.t + dt >= hit {
                let blast = !fired.is_empty();
                fire_names(fired).into_iter().for_each(sfx::play); // with the shake and buzz, not after the hit-stop
                if blast {
                    pl.stop = 0.06;
                    pl.shake = (2.0 + cleared.len() as f32 * 0.15).min(7.0) * u;
                }
                platform::buzz(pl.buzz, if blast { platform::Buzz::Blast } else { platform::Buzz::Fire });
            }
        }
        if let (Phase::Fall(s), 0.0) = (phase, pl.t) {
            s.spawned.iter().for_each(|&i| pl.dropped[i % b.w] = now); // the column's moon glints as it drops a rune in
        }
        // a dead board reshuffles: twirl's swirl, a word from Bumbleina and the sound, once as the shuffle begins
        if matches!(phase, Phase::Fall(s) if s.reshuffled) && pl.t == 0.0 {
            let (width, mid) = (b.cs * b.w as f32, b.o + vec2(b.cs * b.w as f32, b.cs * pl.game.h as f32) / 2.0);
            pl.fx.push((effects::Fx::Twirl { board: Rect::new(b.o.x, b.o.y, width, b.cs * pl.game.h as f32) }, 0, get_time() as f32));
            screens::toast("reshuffle!", mid);
            sfx::play("reshuffle");
        }
        pl.t += dt;
        if pl.t >= phase.secs() {
            pl.t = 0.0;
            match pl.queue.pop_front().unwrap() {
                Phase::Swap(a, bb) => {
                    pl.wave = 0;
                    pl.shown.swap(a, bb);
                    pl.ids.swap(a, bb);
                    platform::buzz(pl.buzz, platform::Buzz::Swap); // as the pieces land
                }
                Phase::Pop(cleared, _, created) => {
                    pop_sounds(pl.wave, &created);
                    pl.wave += 1;
                    for &i in &cleared {
                        if let Some(c) = pl.shown[i].color() {
                            // a goal colour's dust flies to its gauge (only as much as it still needs)
                            let goal = pl.game.goals.iter().position(|g| g.0 == c).filter(|&k| {
                                let owed = pl.filled[k] + pl.dust.iter().filter(|d| d.goal == Some(k) && d.tally).count() as f32 / 7.0;
                                owed < pl.totals[k]
                            });
                            jewel::burst(b.center(i), b.cs * 0.34, GEMS[c as usize], goal, &mut pl.dust);
                        }
                        pl.shown[i] = Cell::Empty;
                    }
                    for (i, cell) in created {
                        pl.shown[i] = cell;
                        pl.land[i] = 0.0;
                    }
                }
                Phase::Fall(s) => {
                    sfx::play("land"); // encoded quiet (-14 dB): it plays every wave
                    pl.ids = fall_ids(&pl.ids, &s, pl.next_id);
                    pl.next_id += s.spawned.len() as u32;
                    s.falls.iter().map(|f| f.1).chain(s.spawned.iter().copied()).for_each(|i| pl.land[i] = 0.0);
                    pl.shown = s.after;
                }
                Phase::Bounce(..) => platform::buzz(pl.buzz, platform::Buzz::Invalid), // second tick, as it lands back
                Phase::Hit(Step { clouds, frost, seeds, ribbons, jars, stones, brambles, towers, grew, .. }) => {
                    for (i, fx) in stones.into_iter().map(|i| (i, effects::Fx::Stone)).chain(brambles.into_iter().map(|i| (i, effects::Fx::Bramble))) {
                        pl.shown[i] = Cell::Empty;
                        pl.fx.push((fx, i, now));
                        break_dust(pl, b, if matches!(fx, effects::Fx::Stone) { "stones" } else { "brambles" }, b.center(i), blockers::HEX);
                    }
                    for (i, left) in towers {
                        for (k, j) in [i, i + 1, i + b.w, i + b.w + 1].into_iter().enumerate() {
                            pl.shown[j] = if left > 0 { Cell::Tower(left, k as u8) } else { Cell::Empty };
                        }
                        if left == 0 {
                            break_dust(pl, b, "towers", (b.center(i) + b.center(i + b.w + 1)) / 2.0, blockers::HEX);
                            pl.fx.push((effects::Fx::Tower { dir: if ((i % b.w) * 2 + 2) as f32 > b.w as f32 { -1.0 } else { 1.0 } }, i, now));
                        }
                    }
                    if let Some((from, to)) = grew {
                        pl.fx.push((effects::Fx::Grow { to: b.center(to) }, from, now));
                    }
                    for i in ribbons {
                        break_dust(pl, b, "ribbons", b.center(i), blockers::HEX);
                        pl.fx.push((effects::Fx::Ribbon, i, now));
                    }
                    for (i, n) in jars {
                        let Cell::Jar(ci, _) = pl.shown[i] else { continue };
                        pl.shown[i] = if n < 6 { Cell::Jar(ci, n) } else { Cell::Empty };
                        let ci = ci as usize;
                        if n >= 6 {
                            break_dust(pl, b, "jars", b.center(i), GEMS[ci]);
                        }
                        pl.fx.push((if n < 6 { effects::Fx::Glug { ci } } else { effects::Fx::Jar { ci } }, i, now));
                    }
                    for i in seeds {
                        pl.shown[i] = Cell::Empty;
                        pl.seeds += 1;
                        pl.fx.push((effects::Fx::Seed { to: seed_target(pl, u) }, i, now));
                    }
                    for (i, left) in clouds {
                        pl.shown[i] = if left > 0 { Cell::Cloud(left) } else { Cell::Empty };
                        break_dust(pl, b, "clouds", b.center(i), effects::CLOUD_DUST);
                        pl.fx.push((effects::Fx::Cloud { left }, i, now));
                    }
                    for (i, left) in frost {
                        pl.frost[i] = left;
                        break_dust(pl, b, "frost", b.center(i), blockers::ICE);
                        pl.fx.push((effects::Fx::Frost { left }, i, now));
                    }
                }
            }
            if pl.queue.is_empty() {
                mana_burst(pl, b);
                if pl.shown != pl.game.cells {
                    sfx::play("reshuffle"); // the board settled into something new: core re-dealt a dead board
                }
                pl.shown = pl.game.cells.clone(); // picks up a re-deal
            }
        }
        return;
    }
    if pl.over() || pl.frozen {
        return;
    }
    if pl.wait_lift {
        // macroquad keeps the emulated mouse down after a cancelled touch (edge swipe, shade); no touches means lifted
        pl.wait_lift = is_mouse_button_down(MouseButton::Left) && (cfg!(not(target_os = "android")) || !touches().is_empty());
        return;
    }
    let tray = Board::play(screen_width(), screen_height(), b.w, h).tray;
    let covered = pl.intro.is_some(); // the ElementIntro card is drawn over the satchel, so its pockets take no taps
    for (s, &k) in IN_LEVEL.iter().enumerate().filter(|_| !covered) {
        let r = round_hit(slot(tray, s), 30.0 * u);
        let card = format!("{}: {} ✨", NAMES[k], coven_meta::satchel::EFFECTS[k]);
        if satchel.uses[k] == 0 {
            let why = if satchel.unlocked[k] { used_up(k).to_string() } else { format!("this one is napping till level {} ✨", UNLOCK_AT[k]) };
            if control::tap_or_hold(r, Some(&why), Some(&card)).blocked {
                return;
            }
        } else if control::tap_or_hold(r, None, Some(&card)).tapped {
            pl.armed = if pl.armed == Some(k) { None } else { Some(k) }; // a second tap puts it back
            if teach {
                let line = if pl.armed.is_some() { format!("{}: {} ✨", NAMES[k], coven_meta::satchel::EFFECTS[k]) } else { "put back ✨".to_string() };
                screens::speak(&line, r.center());
            }
            return;
        }
    }
    let m = pointer(); // SIGILS_DRAG can swipe the board too
    if is_mouse_button_pressed(MouseButton::Left) || TOUCHED.get() {
        pl.press = b.at(m, h).map(|i| (i, m));
        // moon pin, shooting star and teacup twirl go off on the tap itself
        if let (Some(k @ (1 | 5 | 6)), Some((i, _))) = (pl.armed, pl.press) {
            let width = b.cs * b.w as f32;
            let (steps, fx) = match k {
                1 => (pl.game.pin(i), effects::Fx::Pin),
                5 => (pl.game.shooting_star(i), effects::Fx::Shoot { x0: b.o.x, x1: b.o.x + width }),
                _ => (pl.game.twirl(), effects::Fx::Twirl { board: Rect::new(b.o.x, b.o.y, width, b.cs * h as f32) }),
            };
            match steps {
                Some(steps) => {
                    pl.rec.moves.push((k as u8, i as u32, 0));
                    use_item(pl, k, steps, fx, i);
                }
                None => screens::why_not(&format!("oops, nothing for the {} there! try another spot ✨", NAMES[k])),
            }
            pl.press = None;
            return;
        }
    }
    if !is_mouse_button_down(MouseButton::Left) && HELD.get().is_none() {
        pl.press = None;
    }
    let Some((i, p0)) = pl.press else { return };
    let d = m - p0;
    if d.length() < b.cs * 0.3 {
        return;
    }
    pl.press = None;
    swipe(pl, b, h, i, d);
}

/// A drag of `d` from cell `i` that cleared the tap slop: an item's swap or a plain swap (a legal one sets `swapped`).
fn swipe(pl: &mut Play, b: &Board, h: usize, i: usize, d: Vec2) {
    let (x, y, w) = (i % b.w, i / b.w, b.w);
    let j = match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
        (true, true, _) if x + 1 < w => i + 1,
        (true, false, _) if x > 0 => i - 1,
        (false, _, true) if y + 1 < h => i + w,
        (false, _, false) if y > 0 => i - w,
        _ => return,
    };
    if pl.armed == Some(3) {
        match pl.game.fairy_swap(i, j) {
            Some(steps) => {
                pl.rec.moves.push((3, i as u32, j as u32));
                pl.queue.push_back(Phase::Swap(i, j));
                use_item(pl, 3, steps, effects::Fx::Fairy { other: b.center(j) }, i);
            }
            None => screens::why_not("oops, nothing for the fairy swap there! try another spot ✨"),
        }
        return;
    }
    // #642: under the tutorial's pointed pair, only that swap counts, while it still goes (#729)
    if pl.guide.is_some_and(|(a, c)| pl.game.clone().swap(a, c).is_none()) {
        pl.guide = None;
    }
    let off_guide = pl.guide.is_some_and(|(a, c)| (a, c) != (i, j) && (c, a) != (i, j));
    let before = pl.game.cleared;
    match if off_guide { None } else { pl.game.swap(i, j) } {
        Some(steps) => {
            pl.rec.moves.push((0, i as u32, j as u32));
            pl.guide = None;
            log::log("swap", &format!("i={i} j={j} cascades={}", steps.len()));
            (pl.swapped, pl.touched) = (true, true);
            pl.praise = coven_core::praise(&steps).map(|k| (PRAISE[k], 1.0));
            pl.chain_cleared = std::array::from_fn(|c| pl.game.cleared[c].saturating_sub(before[c]));
            if pl.game.moves_left == 5 {
                sfx::play("last-moves");
            }
            pl.queue.push_back(Phase::Swap(i, j));
            for s in steps {
                if !s.cleared.is_empty() {
                    pl.queue.push_back(Phase::Pop(s.cleared.clone(), s.fired.clone(), s.created.clone()));
                }
                pl.queue.push_back(Phase::Hit(s.clone()));
                pl.queue.push_back(Phase::Fall(s));
            }
        }
        None if pl.shown[i].is_piece() && pl.shown[j].is_piece() => {
            sfx::play("swap-back");
            platform::buzz(pl.buzz, platform::Buzz::Invalid);
            pl.queue.push_back(Phase::Bounce(i, j));
        }
        None => {}
    }
}

/// A satchel item went off at cell `at`: its effect, then its waves like a swap's. It costs no move;
/// the loop takes `used` and spends one of the item's uses.
fn use_item(pl: &mut Play, k: usize, steps: Vec<Step>, fx: effects::Fx, at: usize) {
    log::log("item", &format!("k={k} at={at} cascades={}", steps.len()));
    pl.fx.push((fx, at, get_time() as f32));
    (pl.armed, pl.used, pl.wave, pl.touched, pl.guide) = (None, Some(k), 0, true, None);
    for s in steps {
        if !s.cleared.is_empty() {
            pl.queue.push_back(Phase::Pop(s.cleared.clone(), s.fired.clone(), s.created.clone()));
        }
        pl.queue.push_back(Phase::Hit(s.clone()));
        pl.queue.push_back(Phase::Fall(s));
    }
}

/// Centre of satchel pocket `s` of the board's four: the pouch hangs 8 mockup px below the tray's middle.
fn slot(tray: Rect, s: usize) -> Vec2 {
    let m = tray.w / 380.0 * 540.0 / 390.0; // the tray is 380u wide
    vec2(tray.x + tray.w * (s as f32 + 0.5) / 4.0, tray.center().y + 8.0 * m)
}

/// A satchel item in its slot; dimmed when none are left. Draw its `satchel_badge` after any ring round it.
fn satchel_item(jw: &Jewels, k: usize, at: Vec2, r: f32, uses: u32, now: f32) {
    jw.item(k, at, r, now);
    if uses == 0 {
        draw_circle(at.x, at.y, r, SHADOW.with_alpha(0.6));
    }
}

/// The uses left as a small star-border token on the slot's ring, 45 degrees down-right: a dark gap, a silver ring, a panel fill, a cream digit.
fn satchel_badge(k: usize, at: Vec2, r: f32, uses: u32, now: f32) {
    let bc = at + Vec2::from_angle(0.785) * r * 1.05 + vec2(0.0, (now * 2.0 + k as f32).sin() * 1.5 * r / 26.0); // badges bob 3px
    let t = 0.4 * r;
    draw_circle(bc.x, bc.y, t + 0.08 * r, OUTLINE);
    draw_circle(bc.x, bc.y, t, PANEL);
    jewel::silver_ring(bc, t, 0.09 * r);
    text(Style::Number.px(0.62 * r).tint(CREAM), &uses.to_string(), vec2(bc.x, bc.y + 0.02 * r), 0.5);
}

/// The first LevelStart after a charm unlocks pulses that charm and says where it lives (#666), once.
/// The gold pulse (bubble up -> glow) is untested: it needs GL, and there is no GL-free `Jewels` stub; `charm_hint_say` is covered.
fn charm_hint(pl: &Play, level: u32, save: &mut coven_meta::Save, store: &crate::store::Store, jw: &Jewels) {
    let Some(n) = CHARMS.iter().position(|&c| UNLOCK_AT[c] == level) else { return };
    let (m, now, c) = (Mock::new().m, get_time() as f32, pl.charm_slot[n]);
    if screens::bubble_line().as_deref() == Some(CHARM_HINT) {
        jw.glow(c, (50.0 + 8.0 * (now * 5.0).sin()) * m, fade(GLOW_GOLD, 0.75));
    } else if charm_hint_say(level, save, c - vec2(0.0, 48.0 * m)) {
        store.write(save);
    }
}

const CHARM_HINT: &str = "your new charm! tap it to take it into this level ✨";

/// The hint's say-once half (no drawing): not while the charm's `item:<k>` card is still due, nor once seen.
fn charm_hint_say(level: u32, save: &mut coven_meta::Save, at: Vec2) -> bool {
    let Some(&k) = CHARMS.iter().find(|&&c| UNLOCK_AT[c] == level) else { return false };
    !tutorial::due(save, &tutorial::item(k)) && screens::hint_once(save, &format!("charmhint:{k}"), CHARM_HINT, at)
}

use std::f32::consts::TAU;

/// A tutorial card's title and rule as a long-press card (#619): what a blocker is and how it goes.
fn intro_card(id: &str) -> Option<String> {
    tutorial::INTROS.iter().find(|i| i.id == id).map(|i| {
        let mut r = i.rule.chars(); // the house voice is lowercase after the colon too
        format!("{}: {}{} ✨", i.title(), r.next().into_iter().flat_map(char::to_lowercase).collect::<String>(), r.as_str())
    })
}
/// What a goal's blocker is (its card), or that it is cleared.
fn blocker_goal_card(name: &str, done: bool) -> String {
    let id = match name {
        "clouds" => "element:cloud",
        "seeds" => "element:seeds",
        "ribbons" => "element:ribbon",
        "jars" => "element:jar",
        "stones" => "element:stone",
        "brambles" => "element:bramble",
        "towers" => "element:tower",
        _ => "element:frost",
    };
    let card = intro_card(id).unwrap_or_default();
    if done { format!("all {name} cleared ✨") } else { card }
}
/// The long-press card for the blocker on board cell `i`, if there is one.
fn blocker_card(pl: &Play, i: usize) -> Option<String> {
    let id = match pl.shown.get(i)? {
        Cell::Cloud(1) => "element:cloud",
        Cell::Cloud(2) => "element:thick_cloud",
        Cell::Cloud(_) => "element:storm_cloud",
        Cell::Seed => "element:seeds",
        Cell::Ribbon(_) => "element:ribbon",
        Cell::Jar(..) => "element:jar",
        Cell::Stone => "element:stone",
        Cell::Bramble => "element:bramble",
        Cell::Tower(..) => "element:tower",
        _ => match pl.frost.get(i) {
            Some(1) => "element:frost",
            Some(f) if *f > 1 => "element:deep_frost",
            _ => return None,
        },
    };
    intro_card(id)
}

/// A HUD button's tap: dead (and silent) while a popup covers the board (#467).
fn hud_tap(live: bool, r: Rect) -> bool {
    live && tapped(r)
}
/// Returns true on the frame the pause button is tapped.
#[allow(clippy::too_many_arguments)]
fn draw_hud(pl: &mut Play, level_no: usize, bank: u32, u: f32, jw: &Jewels, b: &Board, satchel: &Satchel, live: bool) -> bool {
    let now = get_time() as f32;
    let m = 540.0 / 390.0 * u;
    let PlayLayout { hud, tray, .. } = Board::play(screen_width(), screen_height(), b.w, pl.game.h);
    let mk = |x: f32, y: f32| hud + vec2(x, y) * m;

    // the level's spell (#393), its rings as on LevelStart, lighting up as she gathers its runes
    let (sc, rad) = (mk(SPELL.0, SPELL.1), SPELL.2 * m);
    jw.glow(sc, 95.0 * m, fade(LAVENDER, 0.18));
    draw_circle(sc.x, sc.y, rad, fade(SLOT_SHADE, 0.85));
    draw_circle_lines(sc.x, sc.y, 61.6 * m, 1.0 * m, fade(SILVER, 0.45));
    let turn = now * TAU / 240.0;
    for i in 0..90 {
        let p = sc + Vec2::from_angle(i as f32 * TAU / 90.0 + turn) * 48.0 * m;
        draw_circle(p.x, p.y, 0.8 * m, fade(SILVER, 0.45));
    }
    draw_circle_lines(sc.x, sc.y, rad, 1.4 * m, fade(SILVER, 0.3));
    // every goal owns the arc from its socket clockwise to the next, lit from the socket as it fills
    let goals = goal_counts(pl);
    let n = goals.len();
    let span = TAU / n.max(1) as f32;
    let arc = |a0: f32, sweep: f32, w: f32, c: Color| draw_arc(sc.x, sc.y, 96, rad - w / 2.0, a0.to_degrees(), w, sweep.to_degrees(), c);
    let mut shown = Vec::with_capacity(n);
    for (k, &(g, left, total)) in goals.iter().enumerate() {
        let (col, f, left) = match g {
            GoalIcon::Gem(c) => {
                let f = (pl.shown_fill[k] / pl.totals[k].max(1.0)).min(1.0);
                (GEMS[c as usize], f, (pl.totals[k] - pl.shown_fill[k].round()).max(0.0) as u32)
            }
            _ => (LAVENDER, 1.0 - left.min(total) as f32 / total.max(1) as f32, left),
        };
        let a0 = socket_angle(k, n);
        if f > 0.0 {
            arc(a0, span * f, 5.0 * m, fade(col, 0.35));
            arc(a0, span * f, 2.6 * m, col);
            arc(a0, span * f, 0.9 * m, WHITE);
        }
        if f > 0.0 && f < 1.0 {
            let tip = sc + Vec2::from_angle(a0 + span * f) * rad;
            jw.glow(tip, 14.0 * m, fade(col, 0.8));
            jewel::sparkle(tip, 5.0 * m, now * 90.0, WHITE);
        }
        shown.push((col, f, left));
    }
    // sockets after every arc, so no arc paints over a socket's rim or icon
    for (k, &(g, ..)) in goals.iter().enumerate() {
        let (col, f, left) = shown[k];
        let p = socket_at(hud, m, k, n);
        let done = f >= 1.0;
        if done || pl.pulse.get(k).is_some_and(|&p| p > 0.0) {
            jw.glow(p, 30.0 * m, fade(col, 0.8));
        }
        draw_circle(p.x, p.y, 17.0 * m, OUTLINE);
        jewel::silver_ring(p, 17.0 * m, 1.8 * m);
        goal_icon(jw, g, p - vec2(0.0, 2.0 * m), 9.5 * m, now, 9000 + k as u32);
        // what is left, on a cream tag over the socket's lower edge; a tick once it is done
        if live {
            let card = match g {
                GoalIcon::Gem(c) => format!("{} gems: {} ✨", coven_meta::garden::name(c), if done { "all gathered".to_string() } else { format!("match {left} more") }),
                GoalIcon::Blocker(name) => blocker_goal_card(name, done),
            };
            control::hold(round_hit(p, 20.0 * m), &card); // a tap on a goal does nothing; a hold says what it asks
        }
        let tag = if done { "\u{2713}".to_string() } else { left.to_string() };
        let tw = measure(Style::Caption.px(12.0 * m), &tag).max(14.0 * m) + 10.0 * m;
        let tr = Rect::new(p.x - tw / 2.0, p.y + 9.0 * m, tw, 15.0 * m);
        rrect_fill(tr, 7.5 * m, |_| SILVER);
        text(Style::Caption.px(12.0 * m).tint(INK), &tag, vec2(p.x, tr.y + 11.5 * m), 0.5);
    }
    // the moves: the mana in the spell's orb, draining one cast at a time; it throbs rose when they run low
    let left = pl.game.moves_left;
    let low = if left <= 5 { 0.5 + 0.5 * (now * 6.0).sin() } else { 0.0 };
    if low > 0.0 {
        jw.glow(sc, 40.0 * m, fade(PINK, 0.6 * low));
    }
    screens::mana_orb(sc, 25.0 * m, left as f32 / pl.moves.max(1) as f32, now, low, 0.55 * m);
    text(Style::Body.px(26.0 * m).tint(CREAM_PALE), &left.to_string(), vec2(sc.x, sc.y + 6.0 * m), 0.5); // Body face: Cinzel's "11" reads as "II"
    text(Style::Caption.px(9.5 * m).tint(SILVER), "moves", vec2(sc.x, sc.y + 18.0 * m), 0.5);

    // pause: the moon the board sleeps under (the Pause popup, #363)
    let pz = mk(40.0, 62.0);
    draw_circle(pz.x, pz.y, 24.0 * m, OUTLINE);
    jewel::silver_ring(pz, 24.0 * m, 1.8 * m);
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), pz, 24.0 * m, MOON_GLOW);
    let pause = hud_tap(live, round_hit(pz, 40.0 * u));
    text(Style::SectionLabel.px(14.0 * m).tint(SILVER), &format!("Level {level_no}"), vec2(pz.x, mk(0.0, 108.0).y), 0.5);
    // the bank: the little moves orb (its own sky glow is in the icon)
    let bz = mk(350.0, 62.0);
    icon::draw(Icon::Moves, bz, 34.0 * m, WHITE);
    text(Style::Number.px(18.0 * m).tint(SILVER), &bank.to_string(), vec2(bz.x, mk(0.0, 104.0).y), 0.5);
    text(Style::Small.px(11.0 * m).tint(LABEL), "in the bank", vec2(bz.x, mk(0.0, 119.0).y), 0.5);

    // a constellation border round the board; its moons are where new runes fall from, so only columns that drop runes get one
    let pad = 6.0 * u;
    let board = Rect::new(b.o.x - pad, b.o.y - pad, b.cs * b.w as f32 + 2.0 * pad, b.cs * pl.game.h as f32 + 2.0 * pad);
    let moons: Vec<(f32, f32)> = (0..b.w)
        .filter(|&x| (0..pl.game.h).any(|y| pl.shown[y * b.w + x] != Cell::Hole))
        .map(|x| (b.o.x + (x as f32 + 0.5) * b.cs, (1.0 - (now - pl.dropped[x]) / 0.35).max(0.0)))
        .collect();
    jw.frame(board, LAVENDER, now, b.cs, 4, &moons);
    // a hold on a blocker says what it is (#619); the press still swipes as before
    if let Some(i) = live.then(control::press_origin).flatten().and_then(|p| b.at(p, pl.game.h)) {
        if let Some(card) = blocker_card(pl, i) {
            let cell = Rect::new(b.center(i).x - b.cs / 2.0, b.center(i).y - b.cs / 2.0, b.cs, b.cs);
            control::hold(cell, &card);
        }
    }

    // the satchel: a velvet pouch, its flap folded back, the in-level items resting in stitched pockets
    let body = Rect::new(tray.x, tray.y + 6.0 * m, tray.w, tray.h);
    let (velvet, nap) = (VELVET, mix(VELVET, VELVET_NAP, 0.45));
    rrect_fill(body, 22.0 * m, |t| if t < 0.35 { nap } else { velvet });
    let stitch = rrect_points(grow(body, -5.0 * m), 17.0 * m);
    let mut on = true;
    for i in 0..stitch.len() {
        let (a, c) = (stitch[i], stitch[(i + 1) % stitch.len()]);
        let segs = (a.distance(c) / (3.5 * m)).ceil().max(1.0) as usize;
        for j in 0..segs {
            let (q0, q1) = (a.lerp(c, j as f32 / segs as f32), a.lerp(c, (j + 1) as f32 / segs as f32));
            if on {
                draw_line(q0.x, q0.y, q1.x, q1.y, 1.2 * m, fade(LAVENDER, 0.7));
            }
            on = !on;
        }
    }
    let fc = vec2(body.center().x, body.y);
    let flap = |t: f32| fc + vec2((t - 0.5) * 120.0 * m, -(1.0 - (2.0 * t - 1.0).powi(2)) * 16.0 * m);
    for i in 0..24 {
        let (p0, p1) = (flap(i as f32 / 24.0), flap((i + 1) as f32 / 24.0));
        draw_triangle(fc, p0, p1, VELVET_FOLD);
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.6 * m, fade(SILVER, 0.7));
    }
    let clasp = fc - vec2(0.0, 6.0 * m);
    jw.glow(clasp, 16.0 * m, fade(SILVER, 0.5));
    jewel::sparkle(clasp, 9.0 * m, 0.0, WHITE);
    for (s, &k) in IN_LEVEL.iter().enumerate() {
        let at = slot(tray, s);
        draw_circle(at.x, at.y, 25.0 * m, VELVET_HOLLOW);
        draw_circle_lines(at.x, at.y, 25.0 * m, 1.0 * m, fade(LAVENDER, 0.35));
        if satchel.unlocked[k] {
            satchel_item(jw, k, at, 19.0 * m, satchel.uses[k], now);
            if pl.armed == Some(k) {
                State::Selected.paint(Some(jw), Shape::Round(at, 22.0 * m), m); // armed: it waits for the board tap; the rose pick look
            }
            satchel_badge(k, at, 19.0 * m, satchel.uses[k], now);
            continue;
        }
        State::Locked { why: "", at_level: Some(UNLOCK_AT[k]) }.paint(Some(jw), Shape::Round(at, 25.0 * m), m); // the one Locked look, as on LevelStart
    }
    // praise waits for the chain to finish, then sits in the gap between the board and the satchel, or above the satchel's flap when there is no gap
    if let Some((word, life)) = pl.praise.as_mut().filter(|_| pl.queue.is_empty()) {
        if *life >= 1.0 {
            sfx::play(&format!("praise-{word}")); // first frame the word shows
        }
        let (top, bottom) = (board.bottom() + 4.0 * u, tray.y - 26.0 * u);
        // a board wider than 9:16 fills the height and leaves no gap, so the word sits above the satchel's flap
        let roomy = (bottom - top) * 0.75 >= 28.0 * u;
        let size = if roomy { (42.0 * u).min((bottom - top) * 0.75) } else { 28.0 * u };
        let at = vec2(screen_width() / 2.0, if roomy { (top + bottom) / 2.0 } else { tray.y - 16.0 * u - size * 0.3 });
        if matches!(*word, "magical" | "iconic") {
            jw.glow(board.center(), board.w.max(board.h), fade(PINK, 0.16 * *life)); // a soft glow over the settled board on the top two tiers (#662)
        }
        jw.glow(at, size, fade(PINK, 0.5 * *life));
        text(Style::Speech.px(size).tint(fade(BLUSH, *life)), &format!("{word}!"), vec2(at.x, at.y + size * 0.3), 0.5);
        *life -= get_frame_time() * 0.8;
        if *life <= 0.0 {
            pl.praise = None;
        }
    }
    pause
}



/// The mockups' 390×844 phone, scaled to fit the window and centred. `m` is one mockup px.
struct Mock {
    o: Vec2,
    m: f32,
}
impl Mock {
    fn new() -> Mock {
        let (w, h) = (screen_width(), screen_height());
        let m = (w / 390.0).min(h / 844.0);
        Mock { o: vec2((w - 390.0 * m) / 2.0, (h - 844.0 * m) / 2.0), m }
    }
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.o + vec2(x, y) * self.m
    }
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(self.o.x + x * self.m, self.o.y + y * self.m, w * self.m, h * self.m)
    }
}

fn circle_pts(c: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| c + Vec2::from_angle(i as f32 * TAU / n as f32) * r).collect()
}
/// Dots every `gap` along a closed outline (the spec's dotted inner lines).
fn dotted(pts: &[Vec2], gap: f32, r: f32, col: Color) {
    let mut t = 0.0;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let len = a.distance(b).max(0.001);
        while t < len {
            let p = a.lerp(b, t / len);
            draw_circle(p.x, p.y, r, col);
            t += gap;
        }
        t -= len;
    }
}
/// The spec's `.sv` panel: the dark fill inside the board's star border.
fn sv(r: Rect, rad: f32, m: f32) {
    sv_fill(r, rad);
    star_edge(r, rad, m, true, 0.0);
}
/// An `.sv` with no corner sparkles, for the lower groups on a screen of stacked groups.
fn sv_calm(r: Rect, rad: f32, m: f32) {
    sv_fill(r, rad);
    star_edge(r, rad, m, false, 0.0);
}
/// The panel's fill; while its border is still being threaded (#357) it fades in with the thread.
fn sv_fill(r: Rect, rad: f32) {
    let k = (stage::trace() * 1.6).min(1.0);
    rrect_fill(r, rad, |_| PANEL.with_alpha(0.95 * k));
}
/// The board's star border (`Jewels::frame`) along a rounded rect turned `deg` about its centre:
/// a lavender line with a halo, twinkling star dots every 40px and, if `corners`, a sparkle in each corner.
/// While the part arrives (`stage::trace`) only that much of it is drawn, from top-centre both ways, with a sparkle at each end.
fn star_edge(r: Rect, rad: f32, m: f32, corners: bool, deg: f32) {
    let (c, rot) = (r.center(), Vec2::from_angle(deg.to_radians()));
    let turn = |p: Vec2| c + rot.rotate(p - c);
    let pts: Vec<Vec2> = std::iter::once(vec2(c.x, r.y)).chain(rrect_points(r, rad)).map(turn).collect();
    let (t, seed) = (get_time() as f32, (r.x * 7.0 + r.y) as u32);
    let short = r.w.min(r.h) / m;
    let s = (short / 160.0).clamp(0.4, 1.0); // sparkles shrink with the panel
    let trace = stage::trace();
    let reach = star_path(&pts, m, 0.5 + 0.5 * s, seed, t, deg, trace);
    if !corners || short < 60.0 {
        return;
    }
    let k = rad.min(r.w / 2.0).min(r.h / 2.0) * 0.29;
    let len: f32 = (0..pts.len()).map(|i| pts[i].distance(pts[(i + 1) % pts.len()])).sum();
    for (j, p) in [vec2(r.x + k, r.y + k), vec2(r.right() - k, r.y + k), vec2(r.right() - k, r.bottom() - k), vec2(r.x + k, r.bottom() - k)].into_iter().enumerate() {
        // the loop runs top-right, bottom-right, bottom-left, top-left, 9 points each; a corner shows once the line has passed it
        let mid = corner_mid(j);
        let (u, p) = ((0..mid).map(|i| pts[i].distance(pts[i + 1])).sum::<f32>(), turn(p));
        if u > reach && len - u > reach {
            continue;
        }
        let tw = keys(jewel::clock(t, seed, 90 + j as u32, 4.0, 3.0), &[(0.0, 0.0), (0.9, 0.0), (0.95, 1.0), (1.0, 0.0)]);
        draw_circle(p.x, p.y, 9.0 * s * m, fade(LAVENDER, 0.18));
        draw_circle(p.x, p.y, 5.0 * s * m, fade(LAVENDER, 0.35));
        jewel::sparkle(p, (11.0 + 4.0 * tw) * s * m, deg, WHITE);
    }
}
/// Where corner `j` (0 = top-left, 1 = top-right, 2 = bottom-right, 3 = bottom-left) has its middle point in `star_edge`'s
/// loop: after the top-centre start, 9 points a corner in `rrect_points` order (TR, BR, BL, TL).
fn corner_mid(j: usize) -> usize {
    1 + (j + 3) % 4 * 9 + 4
}
/// The part of a closed outline `pts` between `a` and `b` along its length.
fn arc_of(pts: &[Vec2], a: f32, b: f32) -> Vec<Vec2> {
    let (mut out, mut acc) = (vec![], 0.0);
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        let l = p.distance(q).max(0.001);
        let (s0, s1) = ((a - acc).max(0.0), (b - acc).min(l));
        if s0 < s1 {
            if out.is_empty() {
                out.push(p.lerp(q, s0 / l));
            }
            out.push(p.lerp(q, s1 / l));
        }
        acc += l;
    }
    out
}
/// The board's star line along any closed outline `pts` that starts at its top-centre: lavender halo and line, a white core,
/// and star dots every 40px that twinkle on their own clocks (`g` scales the dots). `trace` (0..1) draws only that much,
/// both ways from the start; returns how far along (from either end) the line reaches.
fn star_path(pts: &[Vec2], m: f32, g: f32, seed: u32, t: f32, deg: f32, trace: f32) -> f32 {
    let seg = |i: usize| pts[i].distance(pts[(i + 1) % pts.len()]);
    let len: f32 = (0..pts.len()).map(seg).sum();
    let reach = trace * len / 2.0;
    let ends = [arc_of(pts, 0.0, reach), arc_of(pts, len - reach, len)];
    let stroke = |w: f32, col: Color| {
        if trace >= 1.0 {
            outline(pts, w, col);
        } else {
            ends.iter().for_each(|e| e.windows(2).for_each(|s| draw_line(s[0].x, s[0].y, s[1].x, s[1].y, w, col)));
        }
    };
    stroke(8.0 * m, fade(LAVENDER, 0.16));
    stroke(2.4 * m, LAVENDER);
    stroke(1.0 * m, fade(WHITE, 0.75));
    if trace < 1.0 {
        for head in [ends[0].last(), ends[1].first()].into_iter().flatten() {
            draw_circle(head.x, head.y, 10.0 * m, fade(LAVENDER, 0.35));
            jewel::sparkle(*head, 5.0 * m, t * 40.0, WHITE);
        }
    }
    let n = (len / (40.0 * m)).round().max(4.0) as usize;
    let (mut i, mut acc) = (0usize, 0.0f32);
    for k in 0..n {
        let want = k as f32 * len / n as f32;
        while acc + seg(i) < want {
            acc += seg(i);
            i += 1;
        }
        if want > reach && len - want > reach {
            continue;
        }
        let q = pts[i].lerp(pts[(i + 1) % pts.len()], (want - acc) / seg(i).max(0.001));
        let u = jewel::clock(t, seed, k as u32, 5.0, 6.0);
        let tw = keys(u, &[(0.0, 0.0), (0.92, 0.0), (0.96, 1.0), (1.0, 0.0)]);
        draw_circle(q.x, q.y, (5.0 + 3.0 * tw) * g * m, fade(LAVENDER, 0.14));
        draw_circle(q.x, q.y, 3.0 * g * m, fade(LAVENDER, 0.3));
        draw_circle(q.x, q.y, 1.7 * m, WHITE);
        if tw > 0.01 {
            jewel::sparkle(q, 8.0 * g * m * tw, 45.0 * u + deg, WHITE);
        }
    }
    reach
}
/// The spec's corner sparkle: white with a lavender glow, twinkling .45↔1 every 2.6s.
fn twinkle(jw: &Jewels, p: Vec2, size: f32, now: f32, delay: f32) {
    let k = 0.5 - 0.5 * (TAU * (now - delay) / 2.6).cos();
    jw.glow(p, size, GLOW_LAVENDER.with_alpha(0.5 * (0.45 + 0.55 * k)));
    jewel::sparkle(p, size / 2.0 * (0.85 + 0.15 * k), 0.0, WHITE.with_alpha(0.45 + 0.55 * k));
}
/// The popups' dimmed backdrop.
fn scrim(jw: &Jewels, k: &Mock) {
    backdrop(SCRIM.with_alpha(0.8));
    jw.glow(k.p(195.0, 354.0), 300.0 * k.m, GLOW_POPUP.with_alpha(0.55));
}

/// The pitch for `n` items whose centres span at most `span`, never wider than `max`.
fn fit_step(max: f32, n: usize, span: f32) -> f32 {
    max.min(span / n.saturating_sub(1).max(1) as f32)
}
/// The scale that brings a line `w` wide down to `max` (never up).
fn shrink_to(w: f32, max: f32) -> f32 {
    (max / w).min(1.0)
}
/// How wide a `gem_run` line is at `size`, given how wide `tw` says a string is.
fn run_width(tw: &dyn Fn(&str, f32) -> f32, head: &str, items: &[(GoalIcon, String)], size: f32) -> f32 {
    let gap = size * 0.9;
    let hw = if head.is_empty() { -gap } else { tw(head, size) };
    hw + items.iter().map(|(_, s)| gap + size * 1.1 + size * 0.3 + tw(s, size)).sum::<f32>()
}
/// A centred line no wider than `max_w`: `head`, then each goal as its gem sigil and a label.
fn gem_run(jw: &Jewels, at: Vec2, head: &str, items: &[(GoalIcon, String)], pen: Pen, max_w: f32) {
    let width = |size: f32| run_width(&|s, z| measure(pen.px(z), s), head, items, size);
    let size = pen.size * shrink_to(width(pen.size), max_w);
    let pen = pen.px(size);
    let (icon, gap, total) = (size * 1.1, size * 0.9, width(size));
    let hw = if head.is_empty() { -gap } else { measure(pen, head) };
    let mut x = at.x - total / 2.0;
    if !head.is_empty() {
        text(pen, head, vec2(x, at.y), 0.0);
    }
    x += hw + gap;
    for (k, (c, s)) in items.iter().enumerate() {
        goal_icon(jw, *c, vec2(x + icon / 2.0, at.y - size * 0.35), icon / 2.0, get_time() as f32, 4300 + k as u32);
        x += icon + size * 0.3;
        text(pen, s, vec2(x, at.y), 0.0);
        x += measure(pen, s) + gap;
    }
}
/// What a goal looks like: a colour's gem, or a blocker's art.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GoalIcon {
    Gem(u8),
    Blocker(&'static str),
}
/// A goal's art inside a circle of radius `r` (the blocker art is a little larger than its gem).
fn goal_icon(jw: &Jewels, g: GoalIcon, c: Vec2, r: f32, now: f32, seed: u32) {
    let h = r * 1.3;
    match g {
        GoalIcon::Gem(k) => jw.draw(k, c, r, now, seed, Pose::default()),
        GoalIcon::Blocker("clouds") => jw.cloud(c, h * 0.8, 1, now, seed),
        GoalIcon::Blocker("frost") => {
            jw.frost(c, h * 0.8, 2, now, seed);
            for a in 0..3 {
                let t = a as f32 * std::f32::consts::PI / 3.0; // three crossing strokes: a snowflake
                let d = vec2(t.cos(), t.sin()) * h * 0.5;
                blockers::light_path(&[c - d, c + d], (r * 0.09).max(1.0), blockers::ICE, WHITE);
            }
        }
        GoalIcon::Blocker("seeds") => jw.star_seed(c, h, blockers::SEED_SHOWN, now, seed),
        GoalIcon::Blocker("ribbons") => {
            jw.draw(5, c, r * 0.7, now, seed, Pose::default());
            jw.ribbon(c, h, now, seed);
        }
        GoalIcon::Blocker("jars") => jw.jar(c, h * 0.95, 3, 3, now, seed),
        GoalIcon::Blocker("stones") => jw.stone(c, h * 0.95, now, seed),
        GoalIcon::Blocker("brambles") => jw.bramble(c, h * 0.95, now, seed),
        // the tower's art hangs below its centre, so lift it
        GoalIcon::Blocker(_) => jw.tower(c - vec2(0.0, r * 0.4), h * 0.6, 8, now, seed),
    }
}
/// Every goal of the level as (art, left, total): colours first, then blockers, counted on the board as shown.
fn goal_counts(pl: &Play) -> Vec<(GoalIcon, u32, u32)> {
    let colours = pl.game.goals.iter().zip(&pl.totals).map(|(&(c, left), &total)| (GoalIcon::Gem(c), left.min(total as u32), total as u32));
    let blockers = pl.deal.iter().map(|&(g, total)| {
        // towers and jars count objects, not hits and charges; brambles grow, so their left can pass the deal's
        let (left, total) = match g {
            "seeds" => (pl.game.seed_goal.saturating_sub(pl.seeds), total),
            "ribbons" => (tied(&pl.shown, 0), total),
            "jars" => (tied(&pl.shown, 1), pl.tied[1]),
            "stones" => (tied(&pl.shown, 2), total),
            "brambles" => (tied(&pl.shown, 3), total),
            "towers" => (tied(&pl.shown, 4), pl.tied[4]),
            "clouds" => (pl.shown.iter().map(|c| if let Cell::Cloud(n) = c { *n as u32 } else { 0 }).sum(), total),
            "frost" => (pl.frost.iter().map(|&f| f as u32).sum(), total),
            _ => (pl.game.blocker_left(g), total),
        };
        (GoalIcon::Blocker(g), left, total)
    });
    colours.chain(blockers).collect()
}
/// Every goal of the level as (art, label). `start` labels each with what is left (brambles "clear all");
/// otherwise with "done/total" since the deal (brambles grow, so what is left).
fn goal_items(pl: &Play, start: bool) -> Vec<(GoalIcon, String)> {
    goal_counts(pl)
        .into_iter()
        .map(|(g, left, total)| {
            let label = match g {
                GoalIcon::Blocker("brambles") if start => "clear all".to_string(),
                GoalIcon::Blocker("brambles") => format!("{left} left"),
                _ if start => left.to_string(),
                _ => format!("{}/{total}", total - left.min(total)),
            };
            (g, label)
        })
        .collect()
}
/// "Main" from the UI spec: the hub and start screen (#398). Real state: the player level, the move bank, kingdom
/// progress (`kingdom` is levels won and levels there are) and the level to play. Her chibi (the wardrobe is not built, so
/// a tap says so), her wish, the journal on its own place, and Play in the middle of four lockets on one orbit: Focus,
/// Feed, the House and the Map (#578; the places live in those two).
/// `ask` is today's question still waiting; `recall` is an old answer brought back up. `seal`: a finished session's seal is
/// unbroken, so a gem on the Focus locket opens it (#259). `map_ready`: something waits at a place outside (#592).
#[allow(clippy::too_many_arguments)]
fn draw_main(level: usize, progress: coven_meta::xp::Progress, kingdom: (u32, usize), bank: u32, paused: bool, garden: &coven_meta::garden::Garden, caves: &coven_meta::caves::Caves, map_ready: bool, ask: bool, recall: Option<&str>, want: Option<coven_meta::garden::Species>, wish: &str, me: &coven_meta::copy::Bumbleina, seal: bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    // its parts arrive top to bottom (#357): the top bar, the sky and her, the journal, the lockets on the vanity top
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    // top bar: level locket, move bank, settings
    let lk = k.p(45.0, 45.0);
    draw_circle(lk.x, lk.y, 21.0 * m, SILVER_DEEP);
    draw_circle(lk.x - 3.0 * m, lk.y - 3.0 * m, 17.0 * m, LOCKET_FACE);
    draw_circle_lines(lk.x, lk.y, 21.0 * m, 1.5 * m, WHITE);
    let player = progress.level();
    text(Style::Number.px(18.0 * m).tint(INK), &player.to_string(), vec2(lk.x, lk.y + 7.0 * m), 0.5);
    let below = vec2(0.0, k.p(0.0, 80.0).y); // popovers hang under the bar
    if tapped(round_hit(lk, 24.0 * m)) {
        let to_go = coven_meta::xp::xp_for(player + 1) - progress.xp;
        let next = coven_meta::xp::next_unlock(player).map_or("more to discover".to_string(), |(at, _)| format!("level {at} unlocks {}", unlocks_at(at)));
        screens::popover(lk * vec2(1.0, 0.0) + below, &[format!("level {player}"), format!("{to_go} XP to go, one per focused minute"), next], None);
    }
    let x = k.p(80.0, 0.0).x;
    icon::draw(Icon::Moves, vec2(x + 11.0 * m, lk.y), 24.0 * m, WHITE);
    text(Style::Body.px(17.0 * m).tint(SILVER), &bank.to_string(), vec2(x + 28.0 * m, lk.y + 6.0 * m), 0.0);
    let chip = Rect::new(x - 6.0 * m, k.p(0.0, 22.0).y, 28.0 * m + measure(Style::Body.px(17.0 * m), &bank.to_string()) + 12.0 * m, 46.0 * m);
    if tapped(chip) {
        screens::popover(vec2(chip.center().x, below.y), &["your move bank".to_string(), "1 focused minute = 1 move".to_string()], Some(("Start a focus", Event::OpenFocus)));
    }
    let gear = k.p(344.0, 45.0);
    icon::draw(Icon::Settings, gear, 40.0 * m, WHITE);
    if tapped(round_hit(gear, 26.0 * m)) {
        ev = Some(Event::OpenSettings);
    }

    stage::part(2, k.r(8.0, 400.0, 374.0, 400.0));
    if paused {
        // under the lockets' names; the font has no sparkle glyph, so the ✨ in "saving is paused ✨ your progress won't keep" is drawn
        let note = k.r(69.0, 786.0, 252.0, 19.0);
        rrect_fill(note, 9.5 * m, |_| PILL_DARK); // the secondary pill: dark fill, silver stroke
        outline(&rrect_points(note, 9.5 * m), 1.5 * m, SILVER);
        let (a, b, gap, size) = ("saving is paused", "your progress won't keep", 22.0 * m, 11.0 * m);
        let x = note.x + (note.w - measure(Style::Body.px(size), a) - gap - measure(Style::Body.px(size), b)) / 2.0;
        let y = note.y + 13.0 * m;
        text(Style::Body.px(size).tint(LABEL), a, vec2(x, y), 0.0);
        jewel::sparkle(vec2(x + measure(Style::Body.px(size), a) + gap / 2.0, y - 4.0 * m), 11.0 * m, 0.0, SILVER);
        text(Style::Body.px(size).tint(LABEL), b, vec2(x + measure(Style::Body.px(size), a) + gap, y), 0.0);
    }

    // the way home: cloud isles climb the sky and arc over her to the castle
    stage::part(1, k.r(0.0, 84.0, 390.0, 340.0));
    screens::road::way_home(&k, jw, now, kingdom);
    let at = screens::road::road_at(|x, y| k.p(x, y));
    let on_road = (0..=10).any(|i| tapped(round_hit(at[i] + ROAD_TAP_AT[i / 10] * m, ROAD_TAP_R[i / 10] * m)));
    if on_road {
        let lines = ["the way home".to_string(), "each level you win is a step closer".to_string(), format!("{} of {}", kingdom.0, kingdom.1)];
        screens::popover(vec2(k.p(195.0, 0.0).x, k.p(0.0, 112.0).y), &lines, None);
    }

    // Bumbleina waves hello where the way home arcs over her, on a soft moonlit glow, no ground; the wardrobe opens from her once it is sewn
    jw.glow(k.p(180.0, 312.0), 150.0 * m * (0.95 + 0.05 * (now * 1.2).sin()), fade(GLOW_PINK, 0.16));
    let glass = chibi::draw(bee.art, chibi::Act::Main, k.r(MAIN_HER.0, MAIN_HER.1, MAIN_HER.2, MAIN_HER.3));
    screens::speaker(k.p(174.0, 258.0)); // her face in this pose, so her thoughts point at it
    // the journal has its own place beside her; a tap on it opens the journal, not the wardrobe line
    let jc = k.p(MAIN_JOURNAL.0, MAIN_JOURNAL.1);
    let journal = Rect::new(jc.x - 40.0 * m, jc.y - 45.0 * m, 80.0 * m, 100.0 * m);
    // her thoughts' note overlaps her wide sprite; a tap there opens the wish, not the wardrobe line
    let note = k.r(MAIN_NOTE.0, MAIN_NOTE.1, MAIN_NOTE.2, MAIN_NOTE.3);
    if !on_road && !journal.contains(pointer()) && !note.contains(pointer()) {
        blocked(glass, "my wardrobe is still being sewn ✨");
    }

    // Bumbleina's wish (#14), pointing to her face
    // her thoughts take turns (#661); a hint or why-not bubble takes over while it's up
    let next = screens::thoughts::next_place(player).map(|(at, name)| (at, unlock_text(coven_meta::xp::Unlock::Place(name))));
    let thoughts = screens::thoughts::list(wish, screens::thoughts::plant_soon(garden), ask, next);
    let tapped_thought = screens::thoughts::draw(&k, note, screens::her_face().unwrap_or(glass.center()), &thoughts, now);
    if tapped_thought == Some(0) && !wish.is_empty() {
        let step = garden.wish_step(caves, want);
        let (lines, go) = wish_card(want, step, me);
        screens::popover_marked(vec2(note.center().x, note.bottom()), &lines, go, Some(1)); // her one line, lit
    }
    // the journal: her diary, tilted; while today's question waits, a pink glow behind it and the "?" gem on its corner
    stage::part(2, journal);
    screens::SCENE_TEX.with(|tex| {
        let Some(t) = tex.get().map(|t| &t[2]) else { return };
        let h = 66.0 * m;
        let w = h * t.width() / t.height();
        if ask {
            jw.glow(jc, 52.0 * m, fade(GLOW_PINK, 0.3 + 0.06 * (now * 2.0).sin()));
        }
        draw_texture_ex(t, jc.x - w / 2.0, jc.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: -0.12, ..Default::default() });
        if ask {
            screens::notify_dot(jw, jc + vec2(w * 0.42, -h * 0.42), 9.5 * m, "?", now);
        }
        text(Style::CharmLabel.px(14.0 * m).tint(SILVER), "journal", vec2(jc.x, jc.y + h / 2.0 + 18.0 * m), 0.5);
    });
    if tapped(journal) {
        ev = Some(Event::OpenJournal);
    }
    // now and then Bumbleina brings an old answer back up, in a speech bubble by her
    if let Some(line) = recall {
        let lines = wrap(Style::Speech.px(13.0 * m), line, 196.0 * m);
        let h = 30.0 + 19.0 * lines.len() as f32;
        let mut words = vec![(Style::Small, "from the journal", 11.0, LABEL, 20.0)];
        words.extend(lines.iter().enumerate().map(|(i, l)| (Style::Speech, l.as_str(), 13.0, BLUSH, 40.0 + 19.0 * i as f32)));
        screens::note(&k, k.r(20.0, 420.0 - h, 218.0, h), 2.0, &words);
    }

    stage::part(3, k.r(8.0, 500.0, 374.0, 340.0));

    // the vanity top, and over it the Play locket with Focus, Feed, the House and the Map on one orbit round it
    let ty = 812.0;
    let (t0, t1) = (k.p(8.0, ty), k.p(382.0, ty));
    jw.glow((t0 + t1) / 2.0, 200.0 * m, GLOW_LAVENDER.with_alpha(0.1));
    draw_rectangle(t0.x, t0.y, t1.x - t0.x, 10.0 * m, TAG_INK);
    draw_rectangle(t0.x, t0.y + 10.0 * m, t1.x - t0.x, k.p(0.0, 900.0).y - t0.y, NIGHT_FACE);
    jewel::silver_line(t0, t1, 3.0 * m);
    jewel::silver_line(k.p(8.0, ty + 10.0), k.p(382.0, ty + 10.0), 1.0 * m);

    let pc = k.p(MAIN_PLAY.x, MAIN_PLAY.y);
    let orbit: Vec<Vec2> = (0..120).map(|i| pc + Vec2::from_angle(i as f32 * TAU / 120.0 + now * 0.02) * MAIN_ORBIT * m).collect();
    dotted(&orbit, 5.0 * m, 0.8 * m, fade(SILVER, 0.28));
    let [fc, hc, house, map] = MAIN_LOCKETS.map(|a| pc + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT * m);
    let lr = 35.0 * m;
    if Locket::new(fc, lr, Gem::SKY).label("focus").draw(jw, &|c| icon::stars(icon::Stars::Focus, c, m)).tapped {
        ev = Some(Event::OpenFocus);
    }
    if seal {
        // a finished session's seal waits: its gem sits on the locket, and wins the tap (#259)
        let c = fc + vec2(26.0, -26.0) * m;
        screens::notify_dot(jw, c, 9.0 * m, "", now);
        if tapped(round_hit(c, 24.0 * m)) {
            ev = Some(Event::OpenSeal);
        }
    }
    let energy = garden.energy;
    if Locket::new(hc, lr, Gem::ROSE).label("feed").draw(jw, &|c| screens::star_heart(jw, c + vec2(0.0, -1.0) * m, 0.62 * m, energy, &|_| 0.0, now)).tapped {
        ev = Some(Event::OpenFeed);
    }
    if Locket::new(house, lr, Gem::AMBER).bright().label("house").draw(jw, &|c| icon::stars(icon::Stars::House, c, m)).tapped {
        ev = Some(Event::OpenHouse);
    }
    if Locket::new(map, lr, Gem::MINT).label("map").draw(jw, &|c| icon::stars(icon::Stars::Map, c, m)).tapped {
        ev = Some(Event::OpenMap);
    }
    if map_ready {
        screens::notify_dot(jw, map + vec2(26.0, -26.0) * m, 9.0 * m, "", now); // the places outside have something ready (#592)
    }
    // Play: the same locket, bigger, holding the spell as its Door (#600); a pink halo marks it the main way in
    let pr = 62.0 * m;
    jw.glow(pc, (150.0 + 12.0 * (now * 1.4).sin()) * m, GLOW_PINK.with_alpha(0.22));
    if Locket::new(pc, pr, Gem::VIOLET).label(&format!("play · {level}")).draw(jw, &|c| {
        screens::spell(jw, c, pr / 1.08, 10, 0, screens::Spell::Door, now, m); // its outer ring on the locket's
    }).tapped {
        ev = Some(Event::OpenLevel);
    }
    ev
}

/// Only items with a crystal in `CHARM_OF` may point at the bench, or the line promises what the Caves can't make.
fn used_up(k: usize) -> &'static str {
    if coven_meta::caves::CHARM_OF.contains(&k) { "all used up! the Caves' charm bench makes more ✨" } else { "all used up! ✨" }
}

#[test]
fn used_up_names_the_bench_only_for_bench_made_items() {
    let star = NAMES.iter().position(|&n| n == "shooting star").unwrap();
    assert!(!used_up(star).contains("bench"));
    assert!(used_up(coven_meta::caves::CHARM_OF[0]).contains("bench"));
}

/// Main's way-home tap circles, in mock px about each `road_at` point: the isles (0), then the castle (1), which is
/// drawn 30,22 to its right and below. They follow the road's bend, clear of her.
const ROAD_TAP_AT: [Vec2; 2] = [Vec2::ZERO, vec2(30.0, 10.0)];
const ROAD_TAP_R: [f32; 2] = [34.0, 40.0];
/// Where she floats on Main (mock px x, y, w, h): her sprite is fitted into it, feet on its bottom, so she is 268 tall
/// about (180, 312).
const MAIN_HER: (f32, f32, f32, f32) = (80.0, 178.0, 200.0, 268.0);
/// Her thoughts' note on Main (mock px x, y, w, h); it wins taps where it overlaps her.
const MAIN_NOTE: (f32, f32, f32, f32) = (262.0, 300.0, 122.0, 72.0);
/// The journal's centre on Main, mock px: right of her under her thoughts, clear of the road and the lockets.
const MAIN_JOURNAL: (f32, f32) = (332.0, 448.0);
/// Play's centre on Main, mock px, and the orbit round it that the four small lockets sit on.
const MAIN_PLAY: Vec2 = vec2(195.0, 646.0);
const MAIN_ORBIT: f32 = 136.0;
/// Focus, Feed, the House and the Map on the orbit, degrees (y down): 30° above and below level, so every gap to Play is equal.
const MAIN_LOCKETS: [f32; 4] = [210.0, 330.0, 150.0, 30.0];

/// Her ask while the wish's seed waits on mana; the colour and resource words come in from the name table (#383).
fn plant_line(colour: &str, mana: &str) -> String {
    format!("we need {} {colour} {mana} to plant it! a level makes more ✨", coven_meta::garden::POUR)
}

/// The wish card (#236, #694): the wish, one line in her voice for the step you're on, and that step's button.
fn wish_card(want: Option<coven_meta::garden::Species>, step: coven_meta::want::WishStep, me: &coven_meta::copy::Bumbleina) -> (Vec<String>, Option<(&'static str, Event)>) {
    use coven_meta::want::WishStep::*;
    let Some(w) = want.filter(|_| step != NoWish) else { return (vec!["no wish yet".into(), me.fill("{they} will make a wish when you next open the garden ✨")], None) };
    let (n, cave) = (w.name(), w.grows_in_caves());
    let colour = screens::colour_name(if cave { coven_meta::garden::PURPLE } else { coven_meta::garden::GREEN });
    let (line, go) = match step {
        NoWish | Seed => (format!("can we win a level? I'd love a {n} seed ✨"), ("Play", Event::OpenLevel)),
        Plant { mana: false } => (plant_line(colour, screens::MANA), ("Play", Event::OpenLevel)),
        Plant { mana: true } => (format!("can we plant the {n} seed? ✨"), ("Plant it", if cave { Event::OpenCaves } else { Event::OpenPot })),
        Focus => ("it needs one more focus to bloom!".into(), ("Start a focus", Event::OpenFocus)),
        Harvest(_) if cave => (format!("the {n} bloomed! can we pick it?"), ("Harvest", Event::OpenCaves)),
        Harvest(pot) => (format!("the {n} bloomed! can we pick it?"), ("Harvest", Event::OpenPotBloom(pot))),
        Feed => (format!("can I taste the {n}? ✨"), ("Feed", Event::OpenFeed)),
    };
    (vec![format!("my wish: {n}"), line], Some(go))
}

/// The pot sheet's pick when the wish card's Plant opens it (#694): the wished seed's packet, in green.
fn wish_pot_pick(g: &coven_meta::garden::Garden, want: Option<coven_meta::garden::Species>) -> Option<(usize, u8)> {
    Some((screens::pot_sheet::held(g).iter().position(|h| Some(h.0) == want)?, coven_meta::garden::GREEN))
}

#[cfg(test)]
mod hold_card_tests {
    #[test]
    fn blocker_card_is_lowercase_after_the_colon() {
        assert_eq!(super::intro_card("element:cloud").unwrap(), "Gloom cloud: make a match right beside it and it puffs away. ✨");
    }
}

#[cfg(test)]
mod stamp_sound_tests {
    use super::stamps_crossed;

    #[test]
    fn each_stamp_rings_once_as_the_clock_passes_it() {
        let mut rang = Vec::new();
        let mut prev = 0.0;
        for f in 1..=120 {
            let t = f as f32 / 60.0;
            rang.extend(stamps_crossed(prev, t, 4));
            prev = t;
        }
        assert_eq!(rang, [0, 1, 2, 3]);
        assert!(stamps_crossed(0.5, 2.0, 4).len() == 4 && stamps_crossed(2.0, 2.1, 4).is_empty());
    }
}

#[cfg(test)]
mod wish_card_tests {
    use super::*;
    use coven_meta::{garden::Species, want::WishStep::*};

    #[test]
    fn the_plant_line_follows_the_name_table() {
        assert_eq!(plant_line("moss", "energy"), "we need 3 moss energy to plant it! a level makes more ✨");
        assert!(plant_line(screens::colour_name(coven_meta::garden::GREEN), screens::MANA).contains(&format!("3 {} {}", screens::GEM_NAMES[3], screens::MANA)));
    }

    #[test]
    fn every_wish_step_has_its_button_and_one_line() {
        let w = Some(Species::Corn);
        let me = coven_meta::copy::Bumbleina::default();
        let cases = [
            (Seed, ("Play", Event::OpenLevel), "corn seed"),
            (Plant { mana: false }, ("Play", Event::OpenLevel), "we need 3"),
            (Plant { mana: true }, ("Plant it", Event::OpenPot), "can we plant the corn seed?"),
            (Focus, ("Start a focus", Event::OpenFocus), "one more focus to bloom"),
            (Harvest(2), ("Harvest", Event::OpenPotBloom(2)), "the corn bloomed"),
            (Feed, ("Feed", Event::OpenFeed), "can I taste the corn?"),
        ];
        for (step, go, says) in cases {
            let (lines, got) = wish_card(w, step, &me);
            assert_eq!(got, Some(go), "{step:?}");
            assert_eq!((lines.len(), lines[1].contains(says)), (2, true), "{step:?}: {lines:?}");
        }
        let (lines, go) = wish_card(Some(Species::Glowcap), Plant { mana: false }, &me);
        assert_eq!((go, lines[1].contains(screens::colour_name(coven_meta::garden::PURPLE))), (Some(("Play", Event::OpenLevel)), true));
        assert_eq!(wish_card(Some(Species::Glowcap), Plant { mana: true }, &me).1, Some(("Plant it", Event::OpenCaves)));
        assert_eq!(wish_card(Some(Species::Glowcap), Harvest(3), &me).1, Some(("Harvest", Event::OpenCaves)));
        assert_eq!(wish_card(w, NoWish, &me).1, None);
        assert_eq!(wish_card(None, NoWish, &me).1, None);
    }

    #[test]
    fn plant_opens_the_pot_sheet_on_the_wished_seed() {
        use coven_meta::garden::{Garden, GREEN, POUR};
        let mut g = Garden { seeds: vec![Species::Pumpkin, Species::Glowcap, Species::Kale, Species::Pumpkin, Species::BokChoy], ..Default::default() };
        g.mana[GREEN as usize] = POUR;
        let want = Some(Species::BokChoy);
        let step = g.wish_step(&Default::default(), want);
        assert_eq!(wish_card(want, step, &coven_meta::copy::Bumbleina::default()).1, Some(("Plant it", Event::OpenPot)));
        let pick = wish_pot_pick(&g, want).expect("bok choy is held");
        assert_eq!(screens::pot_sheet::held(&g)[pick.0].0, Species::BokChoy);
        assert_eq!(pick, (2, GREEN), "pumpkin, kale, bok choy: the mushroom waits in the Caves");
    }
}

/// What an unlock is, in the locket's words.
fn unlock_text(u: coven_meta::xp::Unlock) -> String {
    use coven_meta::xp::Unlock;
    match u {
        Unlock::Pot => "a new pot".to_string(),
        Unlock::Colour(c) if c == coven_meta::garden::PURPLE => format!("{} {}, which grows crystals", screens::colour_name(c), screens::MANA),
        Unlock::Colour(_) => format!("a new {} colour", screens::MANA),
        Unlock::Seeds(name, _) => format!("{name} seeds"),
        Unlock::Place("caves") => "the caves wake".to_string(),
        Unlock::Place(name) => format!("the {name} wakes"),
        Unlock::Animal(coven_meta::barn::Animal::Bees) => "the bees come to the barn".to_string(),
        Unlock::Animal(a) => format!("the {} comes to the barn", a.name()),
        Unlock::Burner => "a 3rd burner in the kitchen".to_string(),
    }
}

/// Every row that wakes at `level`, joined: rows share levels, so the first one alone undersells it.
fn unlocks_at(level: u32) -> String {
    let rows: Vec<String> = coven_meta::xp::UNLOCKS.iter().filter(|r| r.0 == level).map(|r| unlock_text(r.1)).collect();
    rows.join(", ")
}

#[cfg(test)]
mod unlock_tests {
    #[test]
    fn a_level_lists_every_row_and_bees_come() {
        assert_eq!(super::unlocks_at(3), "pumpkin seeds, the barn wakes, the hen comes to the barn");
        assert!(super::unlocks_at(5).ends_with("the bees come to the barn"));
        assert_eq!(super::unlocks_at(4), "a new pot, the caves wake, the cow comes to the barn");
        assert!(super::unlocks_at(4).contains("the caves wake,"));
    }
}

/// "LevelStart" (#363): no card, just the spell you are about to cast, unlit, its orb holding the level's moves,
/// what it needs, the satchel's charms hung from a garland, and the Cast ribbon.
fn draw_level_start(pl: &mut Play, level: usize, hard: bool, jw: &Jewels, satchel: &Satchel, b: &Board) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    // the popup's parts arrive in turn (#358): the frame, title, spell, each goal, the garland, the button
    let items = goal_items(pl, true);
    let g0 = 3 + items.len();
    // each picked charm's piece glows on the dimmed board at the cell it will land on (#428)
    for &(i, _) in pl.charm_at.iter().flatten() {
        let (c, pulse) = (b.center(i), 0.5 + 0.5 * (now * 4.0).sin());
        // dimmer under the goal row and the garland, so a goal's "×n" stays readable
        let band = c.y + b.cs > k.p(0.0, 405.0).y && c.y - b.cs < k.p(0.0, 510.0).y;
        jw.glow(c, b.cs * (1.0 + 0.3 * pulse), fade(GLOW_SELECTED, (0.55 + 0.25 * pulse) * if band { 0.3 } else { 1.0 }));
        draw_piece(jw, pl.game.cells[i], c, b.cs * 0.34, fall(b, c, pl.game.cells.len()), now, pl.ids[i], Pose { scale: 1.0 + 0.07 * pulse, halo: 1.4, ..Default::default() });
    }
    popup_frame(k.r(14.0, 84.0, 362.0, 590.0), m);
    stage::part(1, k.r(60.0, 96.0, 270.0, 86.0));
    let close_tap = RoundButton::close(k.p(350.0, 118.0)).draw(jw).tapped;
    text(Style::PopupTitle, &format!("level {level}"), k.p(195.0, 132.0), 0.5);
    if hard {
        // "hard" is a warning, not a reward: a silver chip with the violet gem (gold means earned, #596)
        let (w, c) = (measure(Style::Label.px(13.0 * m), "hard") + 34.0 * m, k.p(195.0, 160.0));
        let r = Rect::new(c.x - w / 2.0, c.y - 12.0 * m, w, 24.0 * m);
        rrect_fill(r, 12.0 * m, |_| SILVER);
        let ink = INK;
        let t = vec2(r.x + 15.0 * m, c.y);
        draw_triangle(t + vec2(0.0, -6.0 * m), t + vec2(-6.0 * m, 5.0 * m), t + vec2(6.0 * m, 5.0 * m), GEMS[5]);
        text(Style::Label.px(13.0 * m).tint(ink), "hard", vec2(r.x + 24.0 * m + (w - 34.0 * m) / 2.0, c.y + 1.0 * m), 0.5);
    }
    let c = k.p(195.0, 290.0);
    stage::part(2, Rect::new(c.x - 100.0 * m, c.y - 100.0 * m, 200.0 * m, 200.0 * m));
    screens::spell(jw, c, 96.0 * m, 10, 0, screens::Spell::Unlit(Some((&pl.game.moves_left.to_string(), "moves"))), now, m);
    // what the spell needs: each goal's art and "×n" (brambles say "clear all" under theirs)
    let (n, step) = (items.len() as f32, fit_step(96.0, items.len(), GOAL_SPAN));
    let size = if items.len() > 5 { 15.0 } else { 20.0 };
    for (i, (icon, label)) in items.iter().enumerate() {
        let x = k.p(195.0 + (i as f32 - (n - 1.0) / 2.0) * step, 0.0).x;
        let g = vec2(x - 12.0 * m, k.p(0.0, 420.0).y);
        let at = vec2(x, k.p(0.0, 428.0).y);
        stage::goal(3 + i, Rect::new(at.x - 30.0 * m, at.y - 28.0 * m, 60.0 * m, 50.0 * m));
        goal_icon(jw, *icon, g, 15.0 * m, now, 4400 + i as u32);
        let ring = stage::ring();
        if label.parse::<u32>().is_ok() {
            text(Style::Number.px(size * m).tint(SILVER), &format!("×{label}"), vec2(x + 6.0 * m, k.p(0.0, 428.0).y), 0.0);
        } else {
            text(Style::Small.px(11.0 * m).tint(SILVER), label, vec2(g.x, k.p(0.0, 448.0).y), 0.5);
        }
        if ring > 0.0 {
            // the pop's ring, 6 to 28 canvas px and fading: outside the goal's pop scale, last since the next goal resets it
            stage::plain();
            stage::draw_poly_lines(at.x, at.y - 10.8 * m, 40, (6.0 + 22.0 * ring) * 1.8 * m, 0.0, 1.5 * m, fade(WHITE, 1.0 - ring));
        }
    }
    // the satchel's charms hang from a garland: tap one to take it in (it glows gold); it is spent when Cast starts
    stage::part(g0, k.r(60.0, 440.0, 270.0, 110.0));
    let gp = screens::garland(k.p(70.0, 462.0), k.p(320.0, 462.0), 12.0 * m, 10, 5, m);
    for (i, &ch) in CHARMS.iter().enumerate() {
        let (hook, r, phase) = (gp(0.2 + 0.3 * i as f32), 27.0 * m, i as f32 * 0.85);
        if !satchel.unlocked[ch] {
            let why = format!("this charm is napping till level {} ✨", UNLOCK_AT[ch]);
            let charm = Charm::new(CharmKind::Slot, hook, r, "").phase(phase).state(State::Locked { why: &why, at_level: Some(UNLOCK_AT[ch]) });
            pl.charm_slot[i] = charm.centre();
            charm.draw(jw);
            continue;
        }
        // a resumed board: charms only drop onto a fresh one
        let why = if pl.touched { Some("charms join at the very start! try one on your next level ✨") } else { (satchel.uses[ch] == 0).then(|| used_up(ch)) };
        // taken in: the rose pick look, the same ring and glow as every other pick (#404)
        let state = match why {
            Some(why) => State::Disabled { why },
            None if pl.charms[i] => State::Selected,
            None => State::Normal,
        };
        let charm = Charm::item(ch, hook, r).phase(phase).state(state);
        let c = charm.centre();
        pl.charm_slot[i] = c;
        let tap = charm.draw(jw);
        satchel_badge(ch, c, r, satchel.uses[ch], now);
        if tap.tapped {
            pl.charms[i] = !pl.charms[i];
        }
    }
    let cast = k.r(36.0, 588.0, 318.0, 62.0);
    stage::part(g0 + 1, cast);
    // a card that just closed onto this leaves Cast asleep for a moment, fading up, so a double-tap can't skip it (#458)
    let lit = cast_lit(now, pl.arrived);
    let cast_tap = Ribbon::new(cast, "Cast!").lit(lit).draw(jw).tapped;
    stage::plain();
    draw_coins(pl, jw, now);
    if close_tap {
        Some(Event::Back)
    } else if cast_tap {
        Some(Event::StartLevel)
    } else {
        None
    }
}

/// The three free-use coins of the ItemUnlock card that just closed, flying into the item's slot: its garland
/// charm, or its pocket in the board's satchel (#458).
fn draw_coins(pl: &mut Play, jw: &Jewels, now: f32) {
    let Some((t0, item)) = pl.coins else { return };
    let k = Mock::new();
    let to = match CHARMS.iter().position(|&c| c == item) {
        Some(n) => pl.charm_slot[n],
        None => slot(Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).tray, IN_LEVEL.iter().position(|&c| c == item).unwrap_or(0)),
    };
    for s in 0..coven_meta::satchel::FREE_USES as usize {
        let u = ((now - t0 - s as f32 * 0.08) / COIN_FLIGHT).clamp(0.0, 1.0);
        if u >= 1.0 {
            continue;
        }
        let from = screens::intro::coin(&k, s);
        let e = u * u * (3.0 - 2.0 * u);
        let at = from.lerp(to, e) - vec2(0.0, (e * std::f32::consts::PI).sin() * 40.0 * k.m);
        let r = screens::intro::COIN_R * k.m * (1.0 - 0.5 * e);
        jw.glow(at, 30.0 * k.m, fade(GLOW_GOLD, 0.35));
        draw_circle(at.x, at.y, r, TOKEN_GOLD);
        draw_circle_lines(at.x, at.y, r, 2.0 * k.m, WHITE);
        jewel::sparkle(at, 16.0 * k.m * (1.0 - 0.5 * e), 0.0, WHITE);
    }
    if now - t0 > COIN_FLIGHT + 0.3 {
        pl.coins = None;
    }
}
/// Seconds a coin takes from the card to its slot.
const COIN_FLIGHT: f32 = 0.6;
/// How wide LevelStart's goal row may spread, centre to centre, in mock px.
const GOAL_SPAN: f32 = 290.0;

/// "Pause" (#363): the board asleep under the moon, the Settings sound charms, Resume, and a garland of the rest.
fn draw_pause(sounds: &mut [bool; 3], jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    popup_frame(k.r(24.0, 104.0, 342.0, 520.0), m);
    let c = k.p(195.0, 196.0);
    stage::part(1, Rect::new(c.x - 100.0 * m, c.y - 80.0 * m, 200.0 * m, 160.0 * m));
    jw.glow(c, 130.0 * m, GLOW_WIN.with_alpha(0.3));
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, 108.0 * m, MOON_GLOW);
    // three sparkles drift off up and to the right, like z's
    for i in 0..3 {
        let u = (now * 0.35 + i as f32 / 3.0).fract();
        let p = c + vec2(46.0 + 34.0 * u, -34.0 - 56.0 * u) * m;
        jewel::sparkle(p, (5.0 + 2.0 * i as f32) * m * (1.0 - u), 0.0, WHITE.with_alpha(1.0 - u));
    }
    stage::part(2, k.r(95.0, 270.0, 200.0, 50.0));
    text(Style::PopupTitle, "paused", k.p(195.0, 296.0), 0.5);
    for (i, (g, gem, label)) in [(Icon::Music, 0, "music"), (Icon::Sound, 4, "sounds"), (Icon::Buzz, 5, "buzz")].into_iter().enumerate() {
        stage::part(3 + i, Rect::new(k.p(80.0 + i as f32 * 115.0, 0.0).x - 40.0 * m, k.p(0.0, 330.0).y, 80.0 * m, 70.0 * m));
        if Toggle::new(k.p(80.0 + i as f32 * 115.0, 360.0), g, gem, label, sounds[i]).phase(i as f32).draw(jw).tapped {
            sounds[i] = !sounds[i];
        }
    }
    let gp = screens::garland(k.p(60.0, 470.0), k.p(330.0, 470.0), 12.0 * m, 10, 5, m);
    // Resume is the biggest charm, in the middle (part 6, so it lands first); the others hang either side
    let part = |i: usize, at: f32| stage::part(i, Rect::new(gp(at).x - 44.0 * m, gp(at).y - 10.0 * m, 88.0 * m, 100.0 * m));
    part(6, 0.5);
    let resume = Charm::new(CharmKind::Pause(true), gp(0.5), 36.0 * m, "resume").draw(jw);
    part(7, 0.17);
    let restart = Charm::new(CharmKind::Wand, gp(0.17), 26.0 * m, "start over").draw(jw);
    part(8, 0.83);
    let garden = Charm::new(CharmKind::Leaf, gp(0.83), 26.0 * m, "garden").phase(1.7).draw(jw);
    [(resume, Event::Resume), (restart, Event::Restart), (garden, Event::Garden)].into_iter().find(|(r, _)| r.tapped).map(|(_, e)| e)
}

/// "OutOfMoves" (#363): the spell as far as it got under three sleepy gloom clouds, and Bumbleina saying it's okay.
/// No "+5 moves" offer: there is no continue in the personal mode.
fn draw_lose(pl: &Play, paid: [u32; 6], jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    let (done, total) = screen::lose_progress(&pl.game.goals, &pl.totals, pl.blockers, pl.game.blockers_left());
    popup_frame(k.r(14.0, 104.0, 362.0, 682.0), m);
    let c = k.p(195.0, 214.0);
    stage::part(1, Rect::new(c.x - 120.0 * m, c.y - 100.0 * m, 240.0 * m, 200.0 * m));
    let lit = (done as f32 / total.max(1) as f32 * 10.0).round() as usize;
    screens::spell(jw, c, 88.0 * m, 10, lit.min(10), screens::Spell::Lit, now, m);
    // the board's own gloom clouds, parked on the spell's rim and swaying a little
    for (i, (dx, dy, hh, layers)) in [(-80.0, -50.0, 58.0, 2u8), (86.0, 4.0, 50.0, 1), (-34.0, 70.0, 44.0, 1)].into_iter().enumerate() {
        let sway = (now * 0.4 + i as f32 * 2.1).sin() * 10.0;
        jw.cloud(c + vec2(dx + sway, dy) * m, hh * m, layers, now, 900 + i as u32);
    }
    stage::part(2, k.r(95.0, 320.0, 200.0, 40.0));
    text(Style::PopupTitle, &screen::lose_heading(done, total).to_lowercase(), k.p(195.0, 346.0), 0.5);
    stage::goal(3, k.r(45.0, 365.0, 300.0, 36.0));
    gem_run(jw, k.p(195.0, 384.0), "", &goal_items(pl, false), Style::Number.px(17.0 * m), 300.0 * m);
    stage::part(4, k.r(45.0, 398.0, 300.0, 46.0));
    let g = (0..6).find(|&g| paid[g] > 0).unwrap_or(0);
    let kept = format!("×{} kept", paid[g]);
    let kw = measure(Style::Label.px(13.0 * m), &kept);
    jw.draw(g as u8, k.p(195.0, 412.0) - vec2(kw / 2.0 + 6.0 * m, 0.0), 6.0 * m, now, 4300, Pose::default());
    text(Style::Label.px(13.0 * m).tint(LABEL), &kept, vec2(k.p(201.0, 0.0).x, k.p(0.0, 417.0).y), 0.5);
    if pl.returned {
        text(Style::Label.px(13.0 * m).tint(LABEL), "your charms are back in the satchel ✨", vec2(k.p(195.0, 0.0).x, k.p(0.0, 436.0).y), 0.5);
    }
    stage::part(5, k.r(16.0, 446.0, 116.0, 190.0));
    chibi::draw(bee.art, chibi::Act::OutOfMoves, k.r(0.0, 450.0, 150.0, 180.0));
    let say = k.r(150.0, 458.0, 210.0, 80.0);
    stage::part(6, say);
    screens::cloud(&k, say, &["that's okay!", "so cloudy today"], say.y + 22.0 * m, screens::her_face().unwrap_or(k.p(74.0, 500.0)), now);
    let gp = screens::garland(k.p(156.0, 574.0), k.p(374.0, 574.0), 12.0 * m, 10, 5, m);
    stage::part(7, Rect::new(gp(0.5).x - 40.0 * m, gp(0.5).y - 10.0 * m, 80.0 * m, 80.0 * m));
    // taps sleep for a moment so the last swipe can't skip past the popup
    let quiet = pl.end_t < 0.7;
    let garden = control::asleep(quiet, || Charm::new(CharmKind::Leaf, gp(0.5), 26.0 * m, "garden").draw(jw));
    let again = k.r(36.0, 700.0, 318.0, 62.0);
    stage::part(8, again);
    let again = control::asleep(quiet, || Ribbon::new(again, "Try again").draw(jw));
    [(again, Event::TryAgain), (garden, Event::Garden)].into_iter().find(|(r, _)| r.tapped).map(|(_, e)| e)
}

/// The moves-back reward counting up from 0 as the last stamp lands.
fn win_reward(moves_left: u32, t: f32) -> f32 {
    (moves_left as f32 * screen::win(t, 1.2, 0.22)).round()
}

#[cfg(test)]
mod win_reward_tests {
    use super::win_reward;

    #[test]
    fn counts_up_only_after_the_last_stamp() {
        assert_eq!(win_reward(7, 1.2), 0.0);
        assert_eq!(win_reward(7, 1.42), 7.0);
        assert_eq!(win_reward(7, 3.0), 7.0);
    }
}

/// "Win" (#363): the spell draws itself and goes off at `t` 0.45, what it made stamps into its socket, then the road
/// home, Next level, the plant and garden lockets and Bumbleina's wave. `kingdom` is levels won and levels there are.
fn draw_win(pl: &Play, b: &Board, kingdom: (u32, usize), paid: (Option<coven_meta::garden::Species>, [u32; 6]), art: [&plants::Plants; 3], jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // the won seed as its sprout, for the "plant <crop>" locket
    let sprout = |s: coven_meta::garden::Species, at: Vec2, h: f32| screens::pot_sheet::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Sprout, at + vec2(0.0, h * 0.12), h);
    let t = win_pin().unwrap_or(pl.end_t);
    let (w, h) = (screen_width(), screen_height());
    let fade_in = (t / 0.35).min(1.0);
    backdrop(SCRIM_DEEP.with_alpha(0.88 * screen::out(screen::win(t, 0.0, 0.3))));
    let frame = k.r(14.0, 92.0, 362.0, 664.0);
    let cast = std::env::var("SIGILS_CAST").is_ok(); // #660 prototype
    if !screen::reduced() && !cast {
        win_lights(jw, b, pl.game.h, frame, t, now, m);
    }
    popup_frame(frame, m);
    stage::part(8, Rect::new(0.0, 0.0, w, h));
    let (c, rad) = (k.p(195.0, 226.0), 96.0 * m);
    if cast {
        // one cell of each colour, spread over the board
        let from = std::array::from_fn(|i| b.center((jewel::hash(i as u32, 40) * pl.game.h as f32) as usize * b.w + (i * b.w / 6 + b.w / 12).min(b.w - 1)));
        screens::cast_takes::win_hero(jw, from, c, rad, t, now, m);
    }
    let b = if cast { -9.0 } else { t - 0.45 }; // b: time since the spell went off
    let flare = if b > 0.0 { 1.0 + 0.6 * (1.0 - b / 0.6).max(0.0) } else { 0.6 }; // short until it goes, then back to full length
    for i in 0..if cast { 0 } else { 15 } {
        let a0 = (i as f32 * 24.0).to_radians() + now * TAU / 60.0;
        let (a, a1) = (Vec2::from_angle(a0), Vec2::from_angle(a0 + 8f32.to_radians()));
        draw_triangle(c, c + a * 260.0 * m * flare, c + a1 * 260.0 * m * flare, fade(SILVER, 0.14 * fade_in));
    }
    if !cast {
        screens::spell(jw, c, rad, 10, ((t / 0.045) as usize).min(10), screens::Spell::Lit, now, m);
    }
    if b > 0.0 {
        let cream = |a: f32| CREAM_GLOW.with_alpha(a);
        jw.glow(c, rad * 2.4, cream(0.75 * (1.0 - b / 0.5).max(0.0)));
        for ring in 0..3 {
            let u = ((b - ring as f32 * 0.14) / 0.9).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                draw_circle_lines(c.x, c.y, rad * (1.0 + 1.5 * u), 4.0 * m * (1.0 - u), cream(1.0 - u));
            }
        }
        let u = (b / 1.3).min(1.0);
        for i in 0..12 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + b * 0.5) * rad * (0.9 + 1.2 * u);
            jw.glow(p, 14.0 * m, fade(GEMS[i % 6], 0.8 * (1.0 - u)));
            jewel::sparkle(p, 7.0 * m * (1.0 - u), 0.0, WHITE);
        }
        let pop = keys((b / 0.5).min(1.0), &[(0.0, 0.0), (0.55, 1.25), (0.8, 0.95), (1.0, 1.0)]);
        jewel::sparkle(c, 46.0 * m * pop * (0.92 + 0.08 * (now * 3.0).sin()), 0.0, CREAM);
    }
    stage::part(1, k.r(60.0, 340.0, 270.0, 44.0));
    text(Style::PopupTitle, "spell cast!", k.p(195.0, 372.0), 0.5);
    // what it made: the seed as a seed packet in its rarity ring, the top two mana colours, and the moves back to the bank
    let mut loot: Vec<(Option<u8>, String)> = Vec::new();
    if let Some(s) = paid.0 {
        loot.push((Some(screens::pot_sheet::RARITY_GEM[s.rarity() as usize]), format!("{} seed", s.name())));
    }
    let mut top: Vec<usize> = (0..6).filter(|&g| paid.1[g] > 0).collect();
    top.sort_by_key(|&g| std::cmp::Reverse(paid.1[g]));
    loot.extend(top.iter().take(2).map(|&g| (Some(g as u8), format!("×{}", paid.1[g]))));
    loot.push((None, format!("+{}", pl.game.moves_left)));
    let n = loot.len() as f32;
    // a species without art keeps its rarity gem and the Seeds icon
    let seeded = paid.0.filter(|&s| screens::pot_sheet::has_art(coven_meta::garden::Bud::Plant(s)));
    let rang = stamps_crossed(STAMPED.replace(t), t, loot.len());
    for (j, (gem, label)) in loot.iter().enumerate() {
        let slot = k.p(195.0 + (j as f32 - (n - 1.0) / 2.0) * 78.0, 428.0);
        let p = slot;
        stage::plain();
        if t >= 0.36 {
            draw_circle(p.x, p.y, 23.0 * m, fade(OUTLINE, 0.35));
            draw_circle_lines(p.x, p.y, 23.0 * m, 1.8 * m, fade(SILVER, 0.35));
        }
        // each stamps in (part 2 + j), then a gold ring and sparks mark its landing
        stage::part(2 + j, Rect::new(p.x - 40.0 * m, p.y - 30.0 * m, 80.0 * m, 80.0 * m));
        draw_circle(p.x, p.y, 23.0 * m, OUTLINE);
        match (j, seeded, gem) {
            (0, Some(s), Some(g)) => {
                draw_circle_lines(p.x, p.y, 23.0 * m, 2.6 * m, GEMS[*g as usize]);
                // a seed packet with the plant printed on its front, not the grown plant (#659)
                // drawn 4k up so its rounded corners stay inside the 23 px ring
                let k = 0.36 * m;
                let q = p - vec2(0.0, 4.0 * k);
                screens::bloom::packet(jw, q, k, *g, now);
                screens::pot_sheet::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Bloom, q + vec2(0.0, 46.0 * k), 45.0 * k);
            }
            _ => draw_circle_lines(p.x, p.y, 23.0 * m, 1.8 * m, SILVER),
        }
        match gem {
            Some(_) if j == 0 && seeded.is_some() => {}
            Some(g) => jw.draw(*g, p, 12.0 * m, now, 4320 + j as u32, Pose::default()),
            None => icon::draw(Icon::Moves, p, 34.0 * m, WHITE),
        }
        // the reward counts up from 0 as the last stamp lands
        let shown = if gem.is_none() { format!("+{}", win_reward(pl.game.moves_left, t)) } else { label.clone() };
        text(Style::Label.px(13.0 * m).fit(&shown, 74.0 * m).tint(if gem.is_none() { CREAM } else { LABEL }), &shown, vec2(slot.x, slot.y + 40.0 * m), 0.5);
        stage::plain();
        let st = 0.72 + 0.16 * j as f32;
        let land = screen::win(t, st + 0.2, 0.3);
        if !screen::reduced() && land > 0.0 && land < 1.0 {
            let k = 1.8 * m; // the mock's canvas px
            draw_circle_lines(p.x, p.y, (10.0 + 30.0 * land) * k, 2.0 * m, fade(GLOW_GOLD, 1.0 - land));
            for i in 0..6 {
                let q = p + Vec2::from_angle(i as f32 * TAU / 6.0) * (8.0 + 26.0 * screen::out(land)) * k;
                jewel::sparkle(q, 3.2 * (1.0 - land) * k, 0.0, fade(GLOW_GOLD, 1.0 - land));
            }
        }
        // the star sound as each stamp lands
        if !screen::reduced() && rang.contains(&j) {
            sfx::play("power-made-star");
        }
    }
    stage::part(6, k.r(56.0, 490.0, 278.0, 50.0));
    screens::cloud_road(jw, k.p(56.0, 0.0).x, k.p(286.0, 0.0).x, k.p(0.0, 512.0).y, m, kingdom, now);
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0));
    // 14 px below the spec's 560, so the road's count (baseline 543) isn't crowded by the ribbon (#366)
    let next = k.r(36.0, if cast { 566.0 } else { 574.0 }, 318.0, 62.0); // #660: room for a bigger Bumbleina
    let next = Ribbon::new(next, "Next level").draw(jw);

    // plant: the won seed's sprout, mint; garden: the castle the way home leads to, rose
    let plant = paid.0.map_or("plant".to_string(), |s| format!("plant {}", s.name()));
    let sow = if paid.0.is_some_and(|s| s.grows_in_caves()) { Event::OpenCaves } else { Event::OpenPot };
    // #660 prototype: the circles either side of Bumbleina
    let (lx, ly) = if cast { ([82.0, 310.0], 700.0) } else { ([56.0, 140.0], 690.0) };
    let lockets = [(lx[0], plant, sow), (lx[1], "garden".to_string(), Event::Garden)].map(|(x, label, ev)| {
        let c = k.p(x, ly);
        screens::locket(jw, c, 27.0 * m, m, 1.0, Some(if x < 100.0 { LIGHT[3] } else { PINK }), true);
        match (x < 100.0, seeded) {
            (true, Some(s)) => sprout(s, c, 95.0 * m),
            (true, None) => icon::draw(Icon::Seeds, c, 46.0 * m, WHITE),
            _ => screens::road::castle_icon(c, 42.0 * m),
        }
        // a long name shrinks to fit about 100 mock px
        text(Style::CharmLabel.px(13.0 * m).fit(&label, 100.0 * m), &label, vec2(c.x, c.y + 46.0 * m), 0.5);
        (Rect::new(c.x - 34.0 * m, c.y - 30.0 * m, 68.0 * m, 78.0 * m), ev)
    });

    stage::part(8, Rect::new(0.0, 0.0, w, h));
    // Bumbleina fades in where she rests, at the bottom right (inside the card, never crossing its border), waves, and says so in her cloud
    let appear = ((t - 0.25) / 0.4).clamp(0.0, 1.0);
    chibi::draw_tinted(bee.art, chibi::Act::Win, if cast { k.r(127.0, 630.0, 136.0, 124.0) } else { k.r(268.0, 640.0, 96.0, 108.0) }, fade(WHITE, appear));
    if t > 1.2 {
        let say = if cast { k.r(236.0, 628.0, 104.0, 46.0) } else { k.r(172.0, 650.0, 100.0, 50.0) };
        screens::cloud(&k, say, &["we did it!"], say.y + say.h / 2.0 - 11.0 * m, // one line, centred in the cloud
            screens::her_face().unwrap_or(k.p(318.0, 712.0)), now);
    }
    // stardust falling, each mote on its own speed and sway
    for i in 0..48u32 {
        let speed = 50.0 + jewel::hash(i, 1) * 90.0;
        let y = ((jewel::hash(i, 2) * h + (t * speed * m)) % (h + 40.0)) - 20.0;
        let x = jewel::hash(i, 3) * w + (now * (0.6 + jewel::hash(i, 4)) + i as f32).sin() * 13.0 * m;
        jw.glow(vec2(x, y), 6.5 * m, fade(GEMS[i as usize % 6], 0.6 * fade_in));
        jewel::sparkle(vec2(x, y), (2.0 + 3.0 * jewel::hash(i, 5)) * m, now * 90.0 + i as f32 * 20.0, WHITE.with_alpha(0.9 * fade_in));
    }
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0)); // taps wait for the button to land
    if next.tapped {
        return Some(Event::NextLevel);
    }
    lockets.into_iter().find(|(r, _)| tapped(*r)).map(|(_, e)| e)
}

thread_local! {
    /// Win's clock the frame before, for the stamp sounds.
    static STAMPED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}
/// The results whose stamp lands (0.92 + 0.16 s × j) between last frame's clock and this one's.
fn stamps_crossed(prev: f32, t: f32, n: usize) -> Vec<usize> {
    (0..n).filter(|&j| (prev < 0.72 + 0.16 * j as f32 + 0.2) && t >= 0.72 + 0.16 * j as f32 + 0.2).collect()
}
/// SIGILS_WIN_T pins Win's moment on a test bank, for shots.
fn win_pin() -> Option<f32> {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PIN.get_or_init(|| std::env::var("SIGILS_WIN_T").ok().and_then(|v| v.parse().ok()).filter(|_| store::test_bank().is_some()))
}
/// Win's lights (#359): 14 seeded board cells flash in turn, and each light rises on a curve to one of 14 evenly spaced
/// points on the frame's outline, `t` seconds in. Glows are `Jewels::glow` meshes, which batch with the shapes around them (#313).
fn win_lights(jw: &Jewels, b: &Board, rows: usize, frame: Rect, t: f32, now: f32, m: f32) {
    let k = 1.8 * m; // the mock's canvas px
    let pts: Vec<Vec2> = std::iter::once(vec2(frame.center().x, frame.y)).chain(rrect_points(frame, 20.0 * m)).collect();
    let seg = |i: usize| pts[i].distance(pts[(i + 1) % pts.len()]);
    let len: f32 = (0..pts.len()).map(seg).sum();
    let on_outline = |d: f32| {
        let (mut i, mut acc) = (0, 0.0);
        while acc + seg(i) < d && i + 1 < pts.len() {
            acc += seg(i);
            i += 1;
        }
        pts[i].lerp(pts[(i + 1) % pts.len()], ((d - acc) / seg(i).max(0.001)).min(1.0))
    };
    let pale = MOON_PALE;
    let win = screen::win;
    for i in 0..14u32 {
        let st = 0.04 + i as f32 * 0.022;
        let from = b.center((jewel::hash(i, 40) * rows as f32) as usize * b.w + (jewel::hash(i, 60) * b.w as f32) as usize);
        jw.glow(from, 14.0 * k, fade(pale, 0.7 * win(t, st - 0.05, 0.05) * (1.0 - win(t, st + 0.05, 0.2))));
        let a = ((t - st) * 10.0).clamp(0.0, 1.0) * (1.0 - win(t, 0.62, 0.15));
        if a <= 0.0 {
            continue;
        }
        let (e, to) = (screen::in_out(win(t, st, 0.32)), on_outline(i as f32 * len / 14.0));
        let (ctrl, u) = (from - vec2(0.0, 70.0 * k), 1.0 - e);
        let p = from * (u * u) + ctrl * (2.0 * u * e) + to * (e * e);
        jw.glow(p, 10.0 * k, fade(pale, 0.5 * a));
        jewel::sparkle(p, 4.0 * k, now * 60.0 + i as f32 * 30.0, fade(WHITE, a));
    }
}

/// What a Settings row shows on its right.
#[derive(Clone, Copy)]
enum Setting {
    /// Opens Stats.
    Stats,
    /// Opens the block-list.
    Apps,
    /// Opens "your charms", the body charm garland (#301).
    Charms,
    /// Opens Android's usage access page.
    Usage,
    /// The tutorial switch (#297).
    Tutorial,
    /// The reduced-motion page change switch (`Save::calm`).
    Calm,
    /// The face-down focus switch (`Save::facedown`).
    FaceDown,
    /// Not built yet.
    Soon,
}
/// "Settings" as Bumbleina's drawer (#335): sound charms, gem-socket rows and her own card with her bust.
/// `apps_on`: block-listed apps switched on.
#[allow(clippy::too_many_arguments)]
fn draw_settings(sounds: &mut [bool; 3], tutorial: &mut bool, calm: &mut bool, facedown: &mut bool, name: &str, apps_on: usize, charms: usize, access: bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    use Setting::*;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = header(jw, &k, "Settings", true, None).then_some(Event::Back);
    twinkle(jw, k.p(352.0, 36.0), 18.0 * m, now, 0.4);

    screens::section_head(jw, &k, 78.0, 0, "Sound", now);
    sv(k.r(16.0, 103.0, 358.0, 98.0), 18.0 * m, m); // 98, not 112: the Focus card grew a row for "your charms" (#301)
    for (i, (g, gem, label)) in [(Icon::Music, 0, "music"), (Icon::Sound, 4, "sounds"), (Icon::Buzz, 5, "buzz")].into_iter().enumerate() {
        if Toggle::new(k.p(80.0 + i as f32 * 115.0, 146.0), g, gem, label, sounds[i]).phase(i as f32).draw(jw).tapped {
            sounds[i] = !sounds[i];
        }
    }

    let rows = |top: f32, gem: usize, items: &[(&str, Setting)], ev: &mut Option<Event>, tutorial: &mut bool, calm: &mut bool, facedown: &mut bool| {
        sv_calm(k.r(16.0, top, 358.0, items.len() as f32 * 46.0), 18.0 * m, m);
        for (i, &(label, kind)) in items.iter().enumerate() {
            let ry = top + i as f32 * 46.0;
            if i > 0 {
                dotted(&[k.p(54.0, ry), k.p(360.0, ry)], 4.0 * m, 0.6 * m, fade(SILVER, 0.25));
            }
            let on_off = |on: bool| Tail::Value(if on { "on" } else { "off" }, LABEL, false);
            let apps = format!("{apps_on} apps");
            let worn = format!("{charms} on");
            let tail = match kind {
                Stats => Tail::Value("", LABEL, true),
                Apps => Tail::Value(&apps, LABEL, true),
                Charms => Tail::Value(&worn, LABEL, true),
                Usage if access => Tail::Value("allowed", OK_GREEN, false),
                Usage => Tail::Value("open", LABEL, true),
                Tutorial => on_off(*tutorial),
                Calm => on_off(*calm),
                FaceDown => on_off(*facedown),
                Soon => Tail::Soon,
            };
            if control::Row::new(ry, gem, label, tail).draw(jw, &k).tapped {

                match kind {
                    Stats => *ev = Some(Event::OpenStats),
                    Apps => *ev = Some(Event::OpenApps),
                    Charms => *ev = Some(Event::OpenBodyCharms),
                    Usage => platform::open_usage_settings(),
                    Tutorial => *tutorial = !*tutorial,
                    Calm => *calm = !*calm,
                    FaceDown => *facedown = !*facedown,
                    Soon => {}
                }
            }
        }
    };
    screens::section_head(jw, &k, 215.0, 4, "Focus", now);
    rows(240.0, 4, &[("Face-down focus", FaceDown), ("your charms", Charms), ("Distraction apps", Apps), ("Usage access", Usage)], &mut ev, tutorial, calm, facedown);

    screens::section_head(jw, &k, 438.0, 5, name, now);
    sv_calm(k.r(16.0, 463.0, 358.0, 84.0), 18.0 * m, m);
    chibi::draw(bee.art, chibi::Act::Settings, k.r(24.0, 469.0, 60.0, 72.0));
    text(Style::SpeechLarge.px(20.0 * m).tint(BLUSH), name, vec2(k.p(104.0, 0.0).x, k.p(0.0, 488.0).y), 0.0);
    for (i, label) in ["name, pronouns, title", "hair and outfit"].into_iter().enumerate() {
        let ry = 492.0 + i as f32 * 24.0;
        text(Style::Body.px(14.0 * m).tint(SILVER), label, vec2(k.p(104.0, 0.0).x, k.p(0.0, ry + 20.0).y), 0.0);
        icon::draw(Icon::Chevron, k.p(356.0, ry + 15.0), 18.0 * m, SILVER);
    }
    if tapped(k.r(96.0, 469.0, 278.0, 72.0)) {
        ev = Some(Event::OpenCreate); // both lines open Create, so one 72-px hit rect, over the 48 minimum
    }

    screens::section_head(jw, &k, 561.0, 2, "About", now);
    rows(586.0, 2, &[("Play stats", Stats), ("Credits and licences", Soon), ("Back up save", Soon), ("Tutorial", Tutorial), ("Calm pages", Calm)], &mut ev, tutorial, calm, facedown);
    let fy = k.p(0.0, 834.0).y; // the About card grew two rows, so the footer drops to clear it
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), vec2(k.p(195.0, 0.0).x - 92.0 * m, fy - 5.0 * m), 14.0 * m, MOON_GLOW);
    text(Style::Speech.px(14.0 * m).tint(LABEL), &format!("Starshine Sigils · v{}", env!("CARGO_PKG_VERSION")), vec2(k.p(195.0, 0.0).x, fy), 0.5);
    ev
}

/// Rounded-rectangle outline points (a pill when `r` is half the height), clockwise from the top-left arc.
fn rrect_points(r: Rect, rad: f32) -> Vec<Vec2> {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    let corners = [(r.right() - rad, r.y + rad, -TAU / 4.0), (r.right() - rad, r.bottom() - rad, 0.0), (r.x + rad, r.bottom() - rad, TAU / 4.0), (r.x + rad, r.y + rad, TAU / 2.0)];
    corners.iter().flat_map(|&(cx, cy, a0)| (0..=8).map(move |i| vec2(cx, cy) + Vec2::from_angle(a0 + i as f32 * TAU / 32.0) * rad)).collect()
}
/// Fills a rounded rectangle one row at a time, so `col(t)` (t = 0 top, 1 bottom) can make a vertical gradient.
fn rrect_fill(r: Rect, rad: f32, col: impl Fn(f32) -> Color) {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    let rows = (r.h / 2.0).ceil().max(1.0) as usize;
    let rh = r.h / rows as f32;
    let overlap = if stage::translucent() { 0.0 } else { 0.5 }; // the overlap hides seams, but doubles up under alpha
    for k in 0..rows {
        let y = r.y + (k as f32 + 0.5) * rh;
        let into = (rad - (y - r.y)).max(y - (r.bottom() - rad)).max(0.0);
        let inset = rad - (rad * rad - into * into).max(0.0).sqrt();
        draw_rectangle(r.x + inset, r.y + k as f32 * rh, r.w - 2.0 * inset, rh + overlap, col(k as f32 / rows as f32));
    }
}
fn outline(pts: &[Vec2], w: f32, col: Color) {
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_line(a.x, a.y, b.x, b.y, w, col);
    }
}
fn grow(r: Rect, by: f32) -> Rect {
    Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

/// "BankEmpty" (#363): the board waits under chibi Bumbleina while she asks you to focus with her. Never a fail.
/// "Focus together" goes to FocusSetup and the garden charm to Main, both keeping the board.
fn draw_bank_empty(jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    popup_frame(k.r(14.0, 136.0, 362.0, 600.0), m);
    stage::part(1, k.r(24.0, 168.0, 150.0, 250.0));
    chibi::draw(bee.art, chibi::Act::BankEmpty, k.r(10.0, 169.0, 166.0, 167.0));
    let say = k.r(186.0, 196.0, 190.0, 84.0);
    stage::part(2, say);
    screens::cloud(&k, say, &["out of moves!", "focus with me?"], say.y + 22.0 * m, screens::her_face().unwrap_or(k.p(98.0, 230.0)), now);
    stage::part(3, k.r(95.0, 455.0, 200.0, 70.0));
    text(Style::PopupTitle, "go focus", k.p(195.0, 482.0), 0.5);
    text(Style::Body.px(14.0 * m).tint(LABEL), "the board waits right here", vec2(k.p(195.0, 0.0).x, k.p(0.0, 512.0).y), 0.5);
    // "25 min · 36" and the moves sigil
    stage::part(4, k.r(95.0, 522.0, 200.0, 30.0));
    let head = "25 min · 36";
    let hw = measure(Style::Label.px(13.0 * m), head);
    let x = k.p(195.0, 0.0).x - (hw + 26.0 * m) / 2.0;
    text(Style::Label.px(13.0 * m).tint(fade(LABEL, 0.8)), head, vec2(x + hw / 2.0, k.p(0.0, 540.0).y), 0.5);
    icon::draw(Icon::Moves, vec2(x + hw + 14.0 * m, k.p(0.0, 535.5).y), 22.0 * m, WHITE);
    let focus = k.r(36.0, 580.0, 318.0, 62.0);
    stage::part(5, focus);
    let focus = Ribbon::new(focus, "Focus together").draw(jw);
    let gp = screens::garland(k.p(120.0, 674.0), k.p(270.0, 674.0), 12.0 * m, 10, 5, m);
    stage::part(6, Rect::new(gp(0.5).x - 40.0 * m, gp(0.5).y - 10.0 * m, 80.0 * m, 80.0 * m));
    let garden = Charm::new(CharmKind::Leaf, gp(0.5), 26.0 * m, "garden").draw(jw);
    if cfg!(not(target_os = "android")) {
        text(Style::Small.px(11.0 * m).tint(DEV_NOTE.with_alpha(0.5)), "dev: G gives 10 moves", vec2(k.p(195.0, 0.0).x, k.p(0.0, 822.0).y), 0.5);
    }
    [(focus, Event::OpenFocus), (garden, Event::Garden)].into_iter().find(|(r, _)| r.tapped).map(|(_, e)| e)
}

fn resize(l: &mut Level, w: usize, h: usize) {
    let inside = |i: usize| (i % w < l.w && i / w < l.h).then(|| i / w * l.w + i % w);
    let cells = (0..w * h).map(|i| inside(i).map_or(Cell::Empty, |j| l.cells[j])).collect();
    let tiles = (0..w * h).map(|i| inside(i).map_or('.', |j| l.tiles[j])).collect();
    if !l.frost.is_empty() {
        l.frost = (0..w * h).map(|i| inside(i).map_or(0, |j| l.frost[j])).collect();
    }
    (l.w, l.h, l.cells, l.tiles) = (w, h, cells, tiles);
}

/// Desktop-only level editor. Returns true when "play" is tapped.
fn editor(levels: &mut Vec<Level>, idx: &mut usize, rate: &mut Option<f64>, err: &mut Option<String>, u: f32, jw: &Jewels) -> bool {
    let rh = 34.0 * u;
    let rows = 6.0 + levels[*idx].goals.len() as f32;
    let b = Board::fit(levels[*idx].w, levels[*idx].h, 60.0 * u, rows * rh * 1.2 + 20.0 * u);
    let l = &mut levels[*idx];
    draw_tiles(&b, &l.cells);
    for (i, c) in l.cells.iter().enumerate() {
        if *c == Cell::Hole {
            text(Style::Body.px(28.0 * u).tint(TILE), "x", vec2(b.center(i).x, b.center(i).y + 8.0 * u), 0.5);
        } else {
            // blockers aren't played yet, so they're drawn only here
            draw_tile(jw, l, i, b.center(i), b.cs * 0.5, get_time() as f32);
        }
    }
    let r = rate.get_or_insert_with(|| win_rate(l, 30));
    text(Style::PopupTitle.px(22.0 * u), &format!("editing {:04}.txt", *idx + 1), vec2(screen_width() / 2.0, 32.0 * u), 0.5);
    text(Style::Body.px(16.0 * u).tint(LABEL), &format!("bot wins {:.0}%", *r * 100.0), vec2(screen_width() / 2.0, 54.0 * u), 0.5);
    if let Some(e) = err.as_deref() {
        text(Style::Label.px(13.0 * u).tint(LABEL), &format!("not saved: {e}"), vec2(screen_width() / 2.0, 76.0 * u), 0.5);
    }
    let mut changed = false;
    if is_mouse_button_pressed(MouseButton::Left) {
        if let Some(i) = b.at(mouse_position().into(), l.h) {
            l.cells[i] = if l.cells[i] == Cell::Hole { Cell::Empty } else { Cell::Hole };
            changed = true;
        }
    }
    let mut y = screen_height() - rows * rh * 1.2 - 6.0 * u;
    sv(Rect::new(8.0 * u, y - 6.0 * u, screen_width() - 16.0 * u, screen_height() - 4.0 * u - (y - 6.0 * u)), 16.0 * u, 0.77 * u);
    let row = |y: &mut f32| {
        let r = Row { x: 20.0 * u, y: *y, h: rh };
        *y += rh * 1.2;
        r
    };
    let (bw, lw) = (44.0 * u, 120.0 * u);
    let mut r = row(&mut y);
    r.label(lw, &format!("size {}x{}", l.w, l.h));
    let (w, h) = (l.w, l.h);
    if r.btn(bw, "w-") && w > 3 { resize(l, w - 1, h); changed = true; }
    if r.btn(bw, "w+") && w < 10 { resize(l, w + 1, h); changed = true; }
    if r.btn(bw, "h-") && h > 3 { resize(l, w, h - 1); changed = true; }
    if r.btn(bw, "h+") && h < 10 { resize(l, w, h + 1); changed = true; }
    let mut r = row(&mut y);
    r.label(lw, &format!("moves {}", l.moves));
    if r.btn(bw, "-") && l.moves > 1 { l.moves -= 1; changed = true; }
    if r.btn(bw, "+") { l.moves += 1; changed = true; }
    let mut r = row(&mut y);
    r.label(lw, &format!("colors {}", l.colors));
    if r.btn(bw, "-") && l.colors > 3 {
        l.colors -= 1;
        l.goals.retain(|g| g.0 < l.colors);
        if l.goals.is_empty() { l.goals.push((0, 10)); }
        changed = true;
    }
    if r.btn(bw, "+") && l.colors < 6 { l.colors += 1; changed = true; }
    let mut remove = None;
    let colors = l.colors;
    let single = l.goals.len() == 1;
    for (k, g) in l.goals.iter_mut().enumerate() {
        let mut r = row(&mut y);
        if r.pill(lw, &format!("goal {}", COLOR_NAMES[g.0 as usize]), false, Some((jw, g.0))) { g.0 = (g.0 + 1) % colors; changed = true; }
        if r.btn(bw, "-") && g.1 > 1 { g.1 -= 1; changed = true; }
        r.label(bw, &g.1.to_string());
        if r.btn(bw, "+") { g.1 += 1; changed = true; }
        if !single && r.btn(bw, "x") { remove = Some(k); }
    }
    if let Some(k) = remove { l.goals.remove(k); changed = true; }
    let mut r = row(&mut y);
    if r.btn(lw, "+ goal") { l.goals.push((0, 10)); changed = true; }
    let mut r = row(&mut y);
    if r.btn(bw, "<") && *idx > 0 { *idx -= 1; changed = true; }
    if r.btn(bw, ">") && *idx + 1 < levels.len() { *idx += 1; changed = true; }
    if r.btn(lw, "new") {
        let mut fresh = levels[*idx].clone();
        fresh.cells.iter_mut().for_each(|c| *c = Cell::Empty);
        fresh.tiles.iter_mut().for_each(|c| *c = '.');
        (fresh.frost, fresh.blocker_goals, fresh.hard) = (Vec::new(), Vec::new(), false);
        levels.push(fresh);
        *idx = levels.len() - 1;
        changed = true;
    }
    if r.pill(lw * 0.8, "save", true, None) {
        // shortcut: saving drops `//` comments from the file; keep notes elsewhere until comments matter.
        let path = format!("{}/../levels/{:04}.txt", env!("CARGO_MANIFEST_DIR"), *idx + 1);
        *err = checked_text(&levels[*idx]).and_then(|t| std::fs::write(&path, t).map_err(|e| format!("{path}: {e}"))).err();
    }
    let play = r.pill(lw * 0.8, "play", true, None);
    if changed {
        *rate = None;
        *err = None;
    }
    play
}

/// The text to save, or why the game's loader would refuse it (a cut tower, a goal with nothing left).
fn checked_text(l: &Level) -> Result<String, String> {
    let text = l.to_text();
    parse(&text).map(|_| text)
}

/// One editor cell's blocker art: frost first (it lies under everything), then the tile itself.
fn draw_tile(jw: &Jewels, l: &Level, i: usize, c: Vec2, h: f32, t: f32) {
    let seed = i as u32 * 7 + 3;
    if let Some(&f) = l.frost.get(i).filter(|&&f| f > 0) {
        jw.frost(c, h, f, t, seed);
    }
    let (x, y) = (i % l.w, i / l.w);
    let left = (1..=x).take_while(|&k| l.tiles[i - k] == 'T').count();
    let above = (1..=y).take_while(|&k| l.tiles[i - k * l.w] == 'T').count();
    match l.tiles[i] {
        '1'..='3' => jw.cloud(c, h, l.tiles[i] as u8 - b'0', t, seed),
        '*' => jw.star_seed(c, h * 0.9, blockers::SEED_SHOWN, t, seed),
        '&' => {
            jw.draw((seed % l.colors as u32) as u8, c, h * 0.68, t, seed, Pose::default());
            jw.ribbon(c, h, t, seed);
        }
        'x' => jw.stone(c, h, t, seed),
        'v' => jw.bramble(c, h, t, seed),
        // towers are 2x2; draw each from its top-left cell (even runs of T to the left and above)
        'T' if left % 2 == 0 && above % 2 == 0 => {
            jw.tower(c + Vec2::splat(h), h, 8, t, seed)
        }
        ch => {
            if let Some(ci) = "roygbp".find(ch) {
                jw.jar(c, h, ci, 0, t, seed);
            }
        }
    }
}

/// Desktop preview of every break and use effect, each looping with a short rest; elements are
/// drawn whole during the rest so each effect reads as their break.
fn gallery_fx(jw: &Jewels, u: f32) {
    use effects::Fx;
    // SIGILS_FX_T=s pins the clock, for screenshots of a given moment
    let t = std::env::var("SIGILS_FX_T").ok().and_then(|v| v.parse().ok()).unwrap_or(get_time() as f32);
    let (w, cs) = (screen_width(), 64.0 * u);
    let h = cs / 2.0;
    text(Style::Heading.px(30.0 * u).tint(GALLERY_INK), "Break & use effects", vec2(w / 2.0, 52.0 * u), 0.5);
    text(Style::Gallery.px(18.0 * u).tint(LABEL), "F: elements   A: back", vec2(w / 2.0, 80.0 * u), 0.5);
    let gap = cs + 40.0 * u;
    let at = |k: usize| vec2(w / 2.0 + (k % 4) as f32 * gap - 1.5 * gap, 140.0 * u + (k / 4) as f32 * (cs + 40.0 * u));
    let hud = vec2(w / 2.0, 100.0 * u);
    let mut fxs: Vec<(&str, Fx)> = vec![
        ("cloud hit", Fx::Cloud { left: 1 }), ("cloud break", Fx::Cloud { left: 0 }), ("frost crack", Fx::Frost { left: 1 }), ("frost break", Fx::Frost { left: 0 }),
        ("star seed", Fx::Seed { to: hud }), ("hex chain", Fx::Ribbon), ("jar glug", Fx::Glug { ci: 3 }), ("jar burst", Fx::Jar { ci: 3 }),
        ("hex stone", Fx::Stone), ("bramble snip", Fx::Bramble), ("bramble grows", Fx::Grow { to: Vec2::ZERO }), ("tower", Fx::Tower { dir: 1.0 }),
        ("comet charm", Fx::Charm { k: 0, from: hud }), ("bomb charm", Fx::Charm { k: 1, from: hud }), ("star charm", Fx::Charm { k: 2, from: hud }), ("moon pin", Fx::Pin),
    ];
    let n = fxs.len();
    fxs.push(("fairy swap", Fx::Fairy { other: Vec2::ZERO }));
    for (k, (name, fx)) in fxs.iter_mut().enumerate() {
        let c = at(k);
        let fx = match *fx {
            Fx::Grow { .. } => Fx::Grow { to: c + vec2(cs, 0.0) },
            Fx::Fairy { .. } => Fx::Fairy { other: c + vec2(cs, 0.0) },
            f => f,
        };
        let period = fx.secs() + 0.6;
        let p = ((t + k as f32 * 0.37) % period) / fx.secs();
        draw_rectangle(c.x - h * 0.96, c.y - h * 0.96, cs * 0.96, cs * 0.96, TILE);
        let before = p >= 1.0;
        let seed = k as u32;
        match fx {
            Fx::Cloud { left } if before => jw.cloud(c, h, left + 1, t, seed),
            Fx::Frost { left } if before => jw.frost(c, h, left + 1, t, seed),
            Fx::Seed { .. } if before => jw.star_seed(c, h * 0.9, 1.0, t, seed),
            Fx::Ribbon if before => {
                jw.draw(1, c, h * 0.68, t, seed, Pose::default());
                jw.ribbon(c, h, t, seed);
            }
            Fx::Glug { ci } | Fx::Jar { ci } if before || matches!(fx, Fx::Glug { .. }) => jw.jar(c, h, ci, if matches!(fx, Fx::Jar { .. }) { 6 } else { 3 }, t, seed),
            Fx::Stone if before => jw.stone(c, h, t, seed),
            Fx::Bramble | Fx::Grow { .. } if before || matches!(fx, Fx::Grow { .. }) => jw.bramble(c, h, t, seed),
            Fx::Tower { .. } if before => jw.tower(c, h * 0.5, 1, t, seed),
            _ => {}
        }
        if !before {
            let hh = if matches!(fx, Fx::Tower { .. }) { h * 0.5 } else { h };
            jw.effect(fx, c, hh, p, seed);
        }
        text(Style::Gallery.px(14.0 * u).tint(LABEL), name, vec2(c.x + if k >= n { cs / 2.0 } else { 0.0 }, c.y + h + 20.0 * u), 0.5);
    }
    // the row and board-wide items get a strip of their own
    let y = at(n).y + cs + 30.0 * u;
    let (x0, x1) = (w / 2.0 - 2.0 * gap, w / 2.0 + 2.0 * gap);
    draw_rectangle(x0, y - h, x1 - x0, cs, TILE);
    let shoot = Fx::Shoot { x0, x1 };
    jw.effect(shoot, vec2(x0, y), h, (t % (shoot.secs() + 0.6)) / shoot.secs(), 1);
    text(Style::Gallery.px(14.0 * u).tint(LABEL), "shooting star", vec2(w / 2.0, y + h + 20.0 * u), 0.5);
    let board = Rect::new(x0 + 0.5 * cs, y + h + 36.0 * u, x1 - x0 - cs, 3.2 * cs);
    draw_rectangle(board.x, board.y, board.w, board.h, TILE);
    let tw = Fx::Twirl { board };
    jw.effect(tw, board.center(), h, (t % (tw.secs() + 0.6)) / tw.secs(), 2);
    text(Style::Gallery.px(14.0 * u).tint(LABEL), "teacup twirl", vec2(w / 2.0, board.bottom() + 20.0 * u), 0.5);
}

/// Desktop preview (A key or SIGILS_GALLERY=1): every board element and satchel item, in its states.
fn gallery(jw: &Jewels, u: f32) {
    let t = get_time() as f32;
    let (w, cs) = (screen_width(), 80.0 * u);
    let h = cs / 2.0;
    text(Style::Heading.px(34.0 * u).tint(GALLERY_INK), "Board magic", vec2(w / 2.0, 52.0 * u), 0.5);
    text(Style::Gallery.px(18.0 * u).tint(LABEL), "A: back", vec2(w / 2.0, 80.0 * u), 0.5);
    let col = |k: f32, n: f32, gap: f32| w / 2.0 + (k - (n - 1.0) / 2.0) * gap;
    let tile = |c: Vec2, cells: f32| {
        let s = cs * cells * 0.96;
        draw_rectangle(c.x - s / 2.0, c.y - s / 2.0, s, s, TILE);
    };
    let label = |c: Vec2, y: f32, s: &str| text(Style::Gallery.px(15.0 * u).tint(LABEL), s, vec2(c.x, y), 0.5);
    let gap = cs + 34.0 * u;
    let mut y = 150.0 * u;
    for (k, l) in [1u8, 2, 3].into_iter().enumerate() {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        jw.cloud(c, h, l, t, k as u32);
        label(c, y + h + 22.0 * u, ["gloom cloud", "thick cloud", "storm cloud"][k]);
    }
    let c = vec2(col(3.0, 4.0, gap), y);
    tile(c, 1.0);
    jw.star_seed(c, h * 0.9, blockers::SEED_SHOWN, t, 4);
    label(c, y + h + 22.0 * u, "star seed");
    y += cs + 50.0 * u;
    for k in 0..4 {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        match k {
            3 => jw.bramble(c, h, t, 3),
            0 | 1 => {
                jw.frost(c, h, k as u8 + 1, t, k as u32);
                jw.draw(4, c, h * 0.68, t, k as u32, Pose::default());
            }
            2 => {
                jw.draw(1, c, h * 0.68, t, 9, Pose::default());
                jw.ribbon(c, h, t, 9);
            }
            _ => {}
        }
        label(c, y + h + 22.0 * u, ["frost", "deep frost", "hex chain", "hex bramble"][k]);
    }
    y += cs + 50.0 * u;
    for (k, (ci, fill)) in [(0usize, 0u8), (1, 2), (3, 4), (5, 6)].into_iter().enumerate() {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        jw.jar(c, h, ci, fill, t, k as u32);
        label(c, y + h + 22.0 * u, &format!("{} jar {fill}/6", screens::MANA));
    }
    y += cs + 50.0 * u;
    let c = vec2(col(0.0, 4.0, gap), y + h * 0.75);
    tile(c, 1.0);
    jw.stone(c, h, t, 5);
    label(c, c.y + h + 22.0 * u, "hex stone");
    // towers fill a 2x2 block; shown smaller so three fit beside the stone
    let th = h * 0.6;
    for (k, hits) in [8u8, 4, 1].into_iter().enumerate() {
        let c = vec2(col(k as f32 + 1.0, 4.0, gap), y + th);
        for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            tile(c + vec2(dx, dy) * th, 0.6);
        }
        jw.tower(c, th, hits, t, k as u32);
        label(c, c.y + th * 2.0 + 22.0 * u, &format!("tower {hits}/8"));
    }
    y += cs + 130.0 * u;
    let names = ["comet charm", "moon pin", "bomb charm", "fairy swap", "star charm", "shooting star", "teacup twirl"];
    for (k, name) in names.iter().enumerate() {
        let (row, k2, n) = if k < 4 { (0.0, k as f32, 4.0) } else { (1.0, k as f32 - 4.0, 3.0) };
        let c = vec2(col(k2, n, gap), y + row * 110.0 * u);
        jw.item(k, c, 33.0 * u, t);
        label(c, c.y + 52.0 * u, name);
    }
}

fn conf() -> Conf {
    // a SIGILS_FRAMES run turns vsync off, so a frame's time is what it costs, not the wait for the display; a SIGILS_STEP run too, since a hidden window gets few vsyncs
    let platform = miniquad::conf::Platform { swap_interval: (std::env::var("SIGILS_FRAMES").is_ok() || step().is_some()).then_some(0), ..Default::default() };
    Conf { window_title: "Starshine Sigils".into(), window_width: 540, window_height: 960, high_dpi: true, sample_count: 4, platform, ..Default::default() }
}

#[macroquad::main(conf)]
async fn main() {
    // shortcut: levels are read from this source checkout on desktop; fine while the only dev machine is this one.
    set_pc_assets_folder(concat!(env!("CARGO_MANIFEST_DIR"), "/../levels"));
    let mut levels = Vec::new();
    while let Ok(text) = load_string(&format!("{:04}.txt", levels.len() + 1)).await {
        match parse(&text) {
            Ok(l) => levels.push(l),
            Err(e) => panic!("level {:04}.txt: {e}", levels.len() + 1),
        }
    }
    assert!(!levels.is_empty(), "no levels found");
    log::install_panic_hook();
    log::log("open", "");
    if let Some(addr) = log::RECEIVER.filter(|a| cfg!(target_os = "android") && !a.is_empty()) {
        std::thread::spawn(move || loop {
            if let Err(e) = log::upload(&log::path(), addr) {
                eprintln!("upload: {e}"); // offline or receiver down: the lines wait for the next try
            }
            std::thread::sleep(std::time::Duration::from_secs(300));
        });
    }
    let (mut stats, mut fingers) = (log::Stats::default(), 0);
    let mut star_rng = Rng::new(42);
    let stars: Vec<Vec2> = (0..70).map(|_| vec2(star_rng.below(1000) as f32, star_rng.below(1000) as f32) / 1000.0).collect();
    // a night sky with a sparkle up before the art loads, so the window never sits blank
    let u = screen_width().min(screen_height() * 0.5625) / 540.0;
    clear_background(NIGHT);
    for s in &stars {
        draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, WHITE.with_alpha(0.35));
    }
    jewel::sparkle(vec2(screen_width(), screen_height()) / 2.0, 14.0 * u, 0.0, WHITE.with_alpha(0.9));
    next_frame().await;
    let mut seed = if step().is_some() { 1 } else { (miniquad::date::now() * 1000.0) as u64 }; // a SIGILS_STEP run deals the same board
    let (store, mut save) = store::Store::open();
    // the debug blocks below change the save, so they only run on a memory-only SIGILS_BANK save
    let test_run = store::test_bank().is_some();
    let (mut idx, mut rate, mut save_err) = (save.progress.start(levels.len()), None, None);
    let dealt = |l: &Level, n: usize, seed: u64, save: &coven_meta::Save| Play::dealt(l, n, seed, coven_meta::caves::palette(n - 1, l.colors, l.needs(4), save.progress.level()));
    let mut pl = dealt(&levels[idx], idx + 1, seed, &save);
    // desktop testing (needs a numeric SIGILS_BANK): SIGILS_LEVEL=n plays level n (with SIGILS_SCREEN=play)
    if let Some(n) = std::env::var("SIGILS_LEVEL").ok().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels.len()).contains(&n)).filter(|_| test_run) {
        (idx, pl) = (n - 1, dealt(&levels[n - 1], n, seed, &save));
    }
    // a level left mid-play when the app was killed comes back as it was, under Pause (#633); one that can't replay is dropped
    let resumed = match save.run.take().filter(|r| r.level < levels.len()).and_then(|r| Play::resume(&levels[r.level], &r, &save)) {
        Some(p) => {
            (idx, seed, save.run) = (p.rec.level, p.rec.seed, Some(p.rec.clone()));
            pl = p;
            true
        }
        None => false,
    };
    let mut clock = screens::focus_run::Clock::new();
    // desktop testing (with SIGILS_BANK): SIGILS_AWAY=1 makes this launch a return after 4 days; SIGILS_AWAY=seen skips its reunion, to shoot the cloud-bunny
    if let Some(v) = std::env::var("SIGILS_AWAY").ok().filter(|_| test_run) {
        save.meet(Default::default());
        save.rewards.last_open = Some(clock.now - 4 * 86_400);
        save.open(clock.now);
        save.reunion.due = v != "seen";
    }
    // a clock set back while the app was killed: last_open is the last wall time seen, so shift the session back against it (#507)
    launch_shift(&mut save, clock.now);
    save.open(clock.now); // seeds the roll, flags a return (and its reunion) after 3+ days away
    clock.tick(&mut save, false, true);
    screens::focus_done::settle(&mut save, clock.now);
    store.write(&save); // pay what the clock says since the last run (touch always changes the save)
    // desktop testing (needs a numeric SIGILS_BANK): SIGILS_PLAYED=m starts m minutes into a play stretch
    if let Some(m) = std::env::var("SIGILS_PLAYED").ok().and_then(|s| s.parse::<u64>().ok()).filter(|_| test_run) {
        (0..=m * 12).for_each(|i| _ = save.today.tick(clock.now + i * 5, screens::focus_done::local_offset(clock.now), true));
    }
    let mut from_garden = false; // PotSheet or the Herbarium was opened from the Garden, so closing returns there
    let mut nudge = false; // the stop nudge (#107) is up over Win or OutOfMoves
    let mut access = screens::focus_setup::Access::new();
    let mut recent = Vec::new(); // apps recently in front, read when the block-list opens
    let mut labels = std::collections::HashMap::new(); // their names, read with them
    let mut bell = screens::focus_setup::Access::new();
    // desktop testing: SIGILS_SCREEN opens on a screen; SIGILS_END=win|lose (needs a numeric SIGILS_BANK) opens on the board as it ends
    let mut mode = match std::env::var("SIGILS_SCREEN").as_deref() {
        Ok("main") => Screen::Main,
        Ok("levelstart") => Screen::LevelStart,
        Ok("play") => Screen::Play,
        Ok("pause") => Screen::Pause,
        Ok("settings") => Screen::Settings,
        Ok("bodycharms") => Screen::BodyCharms,
        Ok("focussetup") => Screen::FocusSetup,
        Ok("apps") => Screen::Apps { from_settings: false },
        Ok("focusrun") => Screen::FocusRun,
        Ok("focusdone") => Screen::FocusDone,
        Ok("potsheet") => Screen::PotSheet,
        Ok("bloom") => Screen::Bloom,
        Ok("feed") => Screen::Feed,
        Ok("herbarium") => Screen::Herbarium,
        Ok("garden") => Screen::GardenPlace,
        Ok("barn") => Screen::BarnPlace,
        Ok("caves") => Screen::CavesPlace,
        Ok("kitchen") => Screen::KitchenPlace,
        Ok("house") => Screen::House,
        Ok("map") => Screen::Map,
        Ok("journal") => Screen::Journal,
        // these open bare; SIGILS_AWAY=1 shows a real return's Reunion
        Ok("reunion") => Screen::Reunion,
        Ok("create") => Screen::Create,
        Ok("bankempty") => Screen::BankEmpty,
        Ok("breakover") => Screen::BreakOver,
        Ok("edit") => Screen::Edit,
        // a first-launch beat by name (sky, fall, hatch, name, who, breathe, cast), with a fresh SIGILS_BANK save
        Ok(b) if screen::Beat::ALL.iter().any(|x| format!("{x:?}").eq_ignore_ascii_case(b)) => {
            Screen::Onboard(screen::Beat::ALL.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(b)).unwrap_or(screen::Beat::Sky))
        }
        _ => match screen::first(save.bumbleina.is_some(), save.gifted, save.focus.as_ref().map(|s| s.phase(clock.now)), save.roll_due()) {
            Screen::Main if resumed => Screen::Pause, // a moment over the board before it plays on
            first => first,
        },
    };
    match end_hook(test_run, std::env::var("SIGILS_END").ok()) {
        Some(true) => {
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            mode = Screen::Play;
        }
        Some(false) => {
            (pl.game.moves_left, mode) = (0, Screen::Play);
            if std::env::var("SIGILS_HALF").is_ok() {
                pl.game.goals.iter_mut().for_each(|g| g.1 /= 2); // SIGILS_HALF=1: the goals half done, so lose shows a half-lit spell
            }
        }
        None => {}
    }
    empty_bank_for_bankempty(mode, &mut save, test_run);
    // screen-local picks: the focus dial (minutes, finger on it), the herbarium [tab, row], and Bumbleina (Create's draft while it's open)
    let mut face_down = platform::FaceDown::default();
    let (mut focus_pick, mut herb) = ((screens::focus_setup::last_length(&save), false), [0, 0]);
    // the Bloom screen's (pot tapped on Main, rare seed packet opened)
    let mut bloom_pick = (0, false);
    let mut garden_since = 0; // when the Garden last opened, for the time to the next FocusSetup
    // the Feed screen's (food card, last gift, tapped this visit)
    let mut feed_pick = (0, None, false);
    let mut one_more = false; // BreakOver's "one more level", until that level ends
    let mut gift = pl.rec.gift; // (a resumed run keeps it) that level is the break's welcome-back spell: free, no move drawn from the bank (#301)
    let mut me = save.bumbleina.clone().unwrap_or_default();
    // desktop testing (with SIGILS_BANK): SIGILS_THEY=1 makes Bumbleina they/them, to shoot copy that fills pronouns
    if test_run && std::env::var("SIGILS_THEY").is_ok() {
        me.pronouns = coven_meta::copy::Pronouns::they_them();
        save.bumbleina = Some(me.clone());
    }
    // SIGILS_HE=1 makes her he/him, to shoot the boy art
    if test_run && std::env::var("SIGILS_HE").is_ok() {
        me.pronouns = coven_meta::copy::Pronouns::he_him();
        save.bumbleina = Some(me.clone());
    }
    // SIGILS_CUSTOM=1 gives her made-up pronouns, to shoot Who's custom card
    if test_run && std::env::var("SIGILS_CUSTOM").is_ok() {
        me.pronouns = coven_meta::copy::Pronouns::custom("xe", "xem", "xyr", false);
        save.bumbleina = Some(me.clone());
    }
    // the daily questions and Bumbleina's lines; a bad line stops the build's first run, naming the line
    let lines = coven_meta::journal::Lines::parse(include_str!("../../assets/bumbleina.txt")).unwrap_or_else(|e| panic!("assets/bumbleina.txt {e}"));
    let art = std::thread::spawn(|| plants::decode_all(&screens::SCENE_PNG)); // the scenes decode beside the plants
    let her = chibi::Art::of(&me.pronouns);
    let sprites = std::thread::spawn(move || chibi::decode(her)); // and her sprites (#779)
    let plants = plants::Plants::new();
    let crystals = plants::Plants::crystals();
    let mushrooms = plants::Plants::mushrooms();
    let art = art.join().expect("art decode");
    screens::set_scenes(&art);
    chibi::warm(her, sprites.join().expect("sprite decode"));
    // the pot sheet's (seed card, mana colour), and what the last level paid into the garden
    let mut pot_pick = (0, coven_meta::garden::GREEN);
    let mut paid: (Option<coven_meta::garden::Species>, [u32; 6]) = (None, [0; 6]);
    // desktop testing (with SIGILS_BANK): SIGILS_XP=n grants n XP, SIGILS_WINS=n sets the furthest level won
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u32>().ok()).filter(|_| test_run);
    if let Some(n) = env("SIGILS_XP") {
        coven_meta::xp::grant_xp(&mut save, n);
    }
    save.progress.reached = env("SIGILS_WINS").unwrap_or(save.progress.reached);
    save.tutorial &= !(test_run && std::env::var("SIGILS_TUTORIAL").as_deref() == Ok("off")); // desktop testing: the tutorial switched off
    // desktop testing (with SIGILS_BANK): SIGILS_MINT=n adds n mint mana, so a shot run can plant from a fresh save
    save.garden.mana[coven_meta::garden::GREEN as usize] += env("SIGILS_MINT").unwrap_or(0);
    // desktop testing (with SIGILS_BANK, so no real save changes): SIGILS_GARDEN=n pays n made-up wins, then pours a plant and a crystal
    if let Some(n) = std::env::var("SIGILS_GARDEN").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        (0..n).for_each(|r| _ = save.garden.win([4, 2, 3, 6, 1, 4], r, save.progress.level()));
        save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level());
        save.garden.pour(None, coven_meta::garden::PURPLE, 0, save.progress.level());
    }
    // desktop testing (with SIGILS_BANK): SIGILS_POTS=pumpkin,bok_choy plants those species in the open pots, in order
    if let Some(v) = std::env::var("SIGILS_POTS").ok().filter(|_| test_run) {
        let named = v.split(',').filter_map(|n| coven_meta::garden::Species::ALL.into_iter().find(|s| s.name() == n.trim().replace('_', " ")));
        save.garden.pots.iter_mut().zip(named).for_each(|(p, s)| *p = Some(coven_meta::garden::Bud::Plant(s)));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEED=bok_choy puts that seed first, for PotSheet's preview
    if let Some(s) = std::env::var("SIGILS_SEED").ok().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::ALL.into_iter().find(|s| s.name() == n.replace('_', " "))) {
        save.garden.seeds.insert(0, s);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KINDS=n holds the first n species as seeds and as food, to shoot the swipe shelf
    if let Some(n) = env("SIGILS_KINDS").filter(|_| test_run) {
        let kinds = &coven_meta::garden::Species::ALL[..(n as usize).min(coven_meta::garden::Species::ALL.len())];
        (save.garden.seeds, save.garden.food) = (kinds.to_vec(), kinds.to_vec());
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_HARVEST=ms holds the Garden's harvest moment that many ms in
    if let Some(ms) = env("SIGILS_HARVEST") {
        screens::garden::pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BARN=n lights every awake animal's lantern (adding the sun it costs)
    // and credits n focus minutes; SIGILS_COLLECT=ms holds the Barn's collect moment that many ms in
    if let Some(n) = env("SIGILS_BARN") {
        use coven_meta::barn::{Barn, LIGHT_COST, SUN};
        let level = save.progress.level();
        for a in Barn::awake(level).collect::<Vec<_>>() {
            save.garden.mana[SUN as usize] += LIGHT_COST;
            save.barn.light(a, &mut save.garden.mana, level);
        }
        save.barn.credit(n, level);
    }
    if let Some(ms) = env("SIGILS_COLLECT") {
        screens::barn::pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_CAVES=n fills every nook (adding the violet and mushroom seeds it
    // costs), credits n focus minutes and wakes the satchel so the bench has its charms; SIGILS_MAGIC=ms holds the
    // crystal's magic moment that many ms in
    if let Some(n) = env("SIGILS_CAVES") {
        use coven_meta::garden::{Species, POUR, PURPLE};
        let level = save.progress.level();
        save.satchel.unlock(u32::MAX);
        for i in 0..coven_meta::caves::NOOKS {
            save.garden.mana[PURPLE as usize] += POUR;
            save.garden.seeds.push([Species::Glowcap, Species::Button, Species::Chanterelle][i % 3]);
            save.caves.plant(i, &mut save.garden, i as u64, level, &save.satchel.unlocked);
        }
        save.caves.credit(n);
    }
    if let Some(ms) = env("SIGILS_MAGIC") {
        screens::caves::pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KITCHEN=n stocks the pantry and amber, sets pumpkin soup and shortcake
    // on the first two burners and credits n focus minutes; SIGILS_KSEL=corn,milk opens setting a pot on the third with
    // those picks; SIGILS_KBOOK=1 opens the recipe book; SIGILS_KMOMENT=ms holds the dinner (or, setting a pot, the
    // cooking) moment that many ms in; SIGILS_KNEED=1 empties the milk (the milk recipes say "needs 1 milk");
    // SIGILS_KAGAIN=1 opens just after collecting corn chowder from the free burner (the ribbon says "cook ... again");
    // with SIGILS_KITCHEN the book also holds soup, shortcake and chowder
    if let Some(n) = env("SIGILS_KITCHEN") {
        use coven_meta::{garden::Species::*, kitchen::*};
        save.garden.food.extend([Pumpkin, Strawberry, Corn, Corn, Kale, Tomato, Edamame, Peach, Blueberry, Cherry]);
        save.barn.pantry = [4, 4, 2, 0];
        save.garden.mana[AMBER as usize] += 4;
        let level = save.progress.level();
        for (i, d) in [Dish::PumpkinSoup, Dish::Shortcake].into_iter().enumerate() {
            save.kitchen.set(i, d, &mut save.garden, &mut save.barn, level);
        }
        save.kitchen.credit(n);
        for d in [Dish::PumpkinSoup, Dish::Shortcake, Dish::CornChowder] {
            if !save.kitchen.book.contains(&d) {
                save.kitchen.book.push(d);
            }
        } // found; corn chowder is cookable from this pantry, the other two are not
        if std::env::var("SIGILS_KNEED").is_ok() {
            save.barn.pantry[1] = 0; // no milk: the milk recipes show "needs 1 milk"
        }
        if std::env::var("SIGILS_KAGAIN").is_ok() {
            screens::kitchen::pin_again(save.kitchen.free(level).unwrap_or(0), Dish::CornChowder);
        }
    }
    if let Some(v) = std::env::var("SIGILS_KSEL").ok().filter(|_| test_run) {
        use coven_meta::kitchen::{Dish, Ingredient};
        let all: Vec<Ingredient> = Dish::ALL.iter().flat_map(|d| d.ingredients()).copied().collect();
        let mut picks = [None; 3];
        for (slot, name) in picks.iter_mut().zip(v.split(',')) {
            *slot = all.iter().copied().find(|i| i.name() == name.trim().replace('_', " "));
        }
        screens::kitchen::pin_set(2, picks);
    }
    if env("SIGILS_KBOOK").is_some() {
        screens::kitchen::pin_book();
    }
    if let Some(ms) = env("SIGILS_KMOMENT") {
        screens::kitchen::pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_GARDEN): SIGILS_BLOOM=r fills the free pots and blooms them all with roll r (0 shimmers)
    if let Some(r) = std::env::var("SIGILS_BLOOM").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        while save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level()).is_some() {}
        save.garden.bloom(coven_meta::garden::BLOOM_MIN, || r);
        if std::env::var("SIGILS_SEEN").is_ok() {
            save.garden.blooms.iter_mut().for_each(|b| b.seen = true); // skips the rare packet, to shoot the bloom
        }
    }
    // today for the daily question. Desktop testing (both need a numeric SIGILS_BANK): SIGILS_DAY=n moves it
    // n days on (to reach a recall day), and SIGILS_JOURNAL=n writes n made-up earlier pages
    let shift = std::env::var("SIGILS_DAY").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run).unwrap_or(0);
    let today = |now: u64| coven_meta::today::day(now, screens::focus_done::local_offset(now)) + shift;
    if let Some(n) = std::env::var("SIGILS_JOURNAL").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        let said = ["soup night with friends", "grey and drizzly, cozy though", "the bakery jingle, again", "a long walk by the river with my headphones and nowhere to be"];
        for d in (1..=n).rev().map(|k| today(clock.now) - k) {
            save.journal.push(coven_meta::journal::Page { day: d, question: lines.ask(d).into(), answer: said[d as usize % said.len()].into() });
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_ANSWERED=text writes back on today's page, SIGILS_DRAFT=text leaves it as a draft
    if let Some(v) = std::env::var("SIGILS_ANSWERED").ok().filter(|_| test_run) {
        save.answer(&lines, today(clock.now), &v);
    }
    if let Some(v) = std::env::var("SIGILS_DRAFT").ok().filter(|_| test_run) {
        screens::journal::set_draft(v);
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_FEED=n harvests every bloom and sets the energy to n
    if let Some(n) = env("SIGILS_FEED") {
        (0..save.garden.pots.len()).for_each(|p| _ = save.garden.harvest(p));
        save.garden.energy = n % coven_meta::energy::FULL;
    }
    // desktop testing (with SIGILS_FEED): SIGILS_WISH=1 makes the first food her wish, to shoot Give
    if test_run && std::env::var("SIGILS_WISH").is_ok() {
        save.want = save.garden.food.first().copied().or(save.want);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEAL=1 starts a full session an hour ago, so its seal waits unbroken
    if test_run && std::env::var("SIGILS_SEAL").is_ok() {
        save.focus = Some(coven_meta::focus::Session::start(clock.now - 3600, coven_meta::focus::PRESETS[0]));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BREAK=cue starts a 15+3 session whose break just began (tap the circle to
    // cast); rest has it cast, so the launch wakes the nightlight; back has the break run out, for the welcome back (#301).
    // The hidden shots workspace draws in fits, which reads as the phone put down and picked up, so cue never wakes.
    let stay_awake = test_run && std::env::var("SIGILS_BREAK").as_deref() == Ok("cue");
    if let Some(v) = std::env::var("SIGILS_BREAK").ok().filter(|_| test_run) {
        let ago = if v == "back" { 18 * 60 + 30 } else { 15 * 60 + 60 };
        let mut s = coven_meta::focus::Session::start(clock.now - ago, coven_meta::focus::PRESETS[0]);
        s.awake.push((clock.now - 20, clock.now - 10)); // ten seconds of the break spent awake
        s.recalc(clock.now, &mut save.bank, &[]);
        save.focus = Some(s);
        screens::focus_done::settle(&mut save, clock.now);
        if v != "cue" {
            let (rewards, s) = (&mut save.rewards, save.focus.as_mut().expect("just set"));
            rewards.reveal(s, &mut save.bank, &mut save.garden.mana);
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_FOCUS_MIN=14 starts the default session 14 minutes ago, to shoot the circle part-lit (14.9 lights a star 6s in)
    if let Some(n) = std::env::var("SIGILS_FOCUS_MIN").ok().filter(|_| test_run).and_then(|n| n.parse::<f64>().ok()) {
        save.focus = Some(coven_meta::focus::Session::start(clock.now - (n * 60.0) as u64, coven_meta::focus::DEFAULT_PRESET));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_WANT=bok_choy makes that her wish, to shoot the wish card's steps
    if let Some(s) = std::env::var("SIGILS_WANT").ok().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::ALL.into_iter().find(|s| s.name() == n.replace('_', " "))) {
        save.want = Some(s);
    }
    // desktop testing: K (or SIGILS_PLANTS=1|2|3|4) previews every plant, then every crystal, then every mushroom, in their three stages, then the garden teacups
    let mut show_plants: usize = std::env::var("SIGILS_PLANTS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) % 5;
    let jw = Jewels::new();
    let mut bee = bumbleina::Rig::new();
    let mut waved = -9.0;
    let wave_hold: Option<f32> = std::env::var("SIGILS_WAVE").ok().and_then(|w| w.parse().ok()); // desktop testing: freeze the rig preview this far into a wave
    if std::env::var("SIGILS_BEE").is_ok() {
        mode = Screen::Rig;
    }
    if let Some(n) = std::env::var("SIGILS_EDIT").ok().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels.len()).contains(&n)).filter(|_| test_run) {
        (mode, idx) = (Screen::Edit, n - 1); // desktop testing: open the editor on level n
    }
    if std::env::var("SIGILS_STATS").is_ok() {
        mode = Screen::Stats { from_settings: false }; // desktop testing: open on the play stats
        stats = log::summary(&log::read_all(&log::path()), log::now_ms(), save.created_ms);
    }
    if std::env::var("SIGILS_GALLERY").is_ok() {
        mode = Screen::Gallery; // desktop testing: open on the board-element gallery
    }
    // desktop testing: F in the gallery (or SIGILS_GALLERY=fx) flips to the break and use effects
    let mut fx_page = std::env::var("SIGILS_GALLERY").as_deref() == Ok("fx");
    let controls_page = ["controls", "controls2"].iter().position(|n| std::env::var("SIGILS_GALLERY").as_deref() == Ok(*n)); // the kit's controls in every state (#404)
    let icon_page = std::env::var("SIGILS_GALLERY").as_deref() == Ok("icons"); // the UI's sigil icons (#218)
    let spell_page = std::env::var("SIGILS_GALLERY").as_deref() == Ok("spell"); // the spell in every state (#600)
    bee.outfit = std::env::var("SIGILS_BEE").ok().and_then(|o| o.parse().ok()).unwrap_or(me.outfit as usize); // desktop testing: open on the rig preview
    // desktop testing (with SIGILS_BANK): SIGILS_PACIFICO=1 loads the Body face from Pacifico, to see every Body string follow it
    ui::text::load(test_run && std::env::var("SIGILS_PACIFICO").is_ok());
    let mut music: [Option<audio::Sound>; TRACKS.len()] = Default::default(); // decoded on first need (#344)
    let mut playing = None;
    let mut home_turn = 0;
    let mut board_turn = 0;
    sfx::load().await;
    let over_board = |s: Screen| matches!(s, Screen::LevelStart | Screen::Play | Screen::Pause | Screen::Win | Screen::OutOfMoves | Screen::BankEmpty);
    // screen transitions (#90)
    let mut flow = screen::Flow::new();
    let music_decode = test_run && std::env::var("SIGILS_MUSIC_DECODE").is_ok(); // desktop FRAMELOG runs: decode and play music at volume 0
    // ghost player: SIGILS_GHOST=out.tsv taps a grid over the opening screen, resetting after each tap
    let mut ghost_snap = None; // the board, level, clock and the rest, restored with the save after each tap
    let mut ghost = std::env::var("SIGILS_GHOST").ok().filter(|_| test_run).map(|out| {
        let step = std::env::var("SIGILS_GHOST_STEP").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0f32);
        let mut pts = vec![(-1.0f32, -1.0f32)]; // a no-tap probe first: what changes on its own
        let mut y = step / 2.0;
        while y < 844.0 {
            let mut x = step / 2.0;
            while x < 390.0 {
                pts.push((x, y));
                x += step;
            }
            y += step;
        }
        (out, pts, 0usize, 0u8, get_time(), mode, save.clone(), 0usize, (false, None::<String>), String::new(), (pot_pick, bloom_pick, feed_pick, focus_pick, herb, me.clone()))
    });
    let mut tour = tour::Tour::from_env(test_run);
    loop {
        if let Some(t) = tour.as_mut() {
            t.frame(mode, &mut flow, &mut save, clock.now);
        }
        fake_taps();
        ui::text::warm();
        if let Some((out, pts, k, phase, t0, m0, s0, sfx0, seen, log_, locals)) = ghost.as_mut() {
            let now = get_time();
            let idle = flow.going.is_none() && !flow.busy(mode) && !SHOWN.get().1;
            if *phase == 0 && idle && now - *t0 > if *k == 0 { 2.5 } else { 0.35 } {
                if *k == 0 {
                    // the opening state is whatever settled, so SIGILS_END's Win and Lose count too
                    (*m0, *s0, *locals) = (mode, save.clone(), (pot_pick, bloom_pick, feed_pick, focus_pick, herb, me.clone()));
                    ghost_snap = Some((pl.clone(), idx, seed, clock.clone(), nudge, one_more, paid));
                }
                *sfx0 = sfx::PLAYED.load(std::sync::atomic::Ordering::Relaxed);
                *seen = (false, None);
                let (x, y) = pts[*k];
                if x >= 0.0 {
                    FAKE.set(Some(Mock::new().p(x, y)));
                }
                (*phase, *t0) = (1, now);
            } else if *phase == 1 {
                if mode != *m0 || flow.going.is_some() {
                    seen.0 = true;
                }
                if let Some(l) = screens::bubble_line() {
                    seen.1 = Some(l);
                }
                if now - *t0 > 0.6 {
                    let sound = sfx::PLAYED.load(std::sync::atomic::Ordering::Relaxed) > *sfx0;
                    let saved = save != *s0;
                    let picked = (pot_pick, bloom_pick, feed_pick.0, focus_pick, herb, me.clone()) != (locals.0, locals.1, locals.2.0, locals.3, locals.4, locals.5.clone());
                    let (x, y) = pts[*k];
                    log_.push_str(&format!("{x}\t{y}\t{}\t{}\t{}\t{}\t{}\t{:?}\n", seen.0 as u8, sound as u8, seen.1.is_some() as u8, saved as u8, picked as u8, seen.1.clone().unwrap_or_default()));
                    // reset to the opening state
                    mode = *m0;
                    if mode == Screen::KitchenPlace {
                        screens::kitchen::open(s0, Some(9.0)); // its mode and picks are thread-locals the reset doesn't restore; held past the opening so lockets take taps
                    }
                    save = s0.clone();
                    (pot_pick, bloom_pick, feed_pick, focus_pick, herb, me) = locals.clone();
                    if let Some(s) = ghost_snap.clone() {
                        (pl, idx, seed, clock, nudge, one_more, paid) = s;
                        clock.rebase();
                    }
                    flow = screen::Flow::new();
                    flow.since = 10.0;
                    screens::hush();
                    *k += 1;
                    (*phase, *t0) = (0, now);
                    if *k == pts.len() {
                        std::fs::write(&*out, &*log_).unwrap();
                        std::process::exit(0);
                    }
                }
            }
        }
        control::hold_frame(pointer(), press_edge() && !screens::bubble_eats(), screens::sweep::finger_down(), get_time(), Mock::new().m);
        if control::card_opened() {
            platform::buzz(save.sounds[2], platform::Buzz::LongPress);
        }
        let u = screen_width().min(screen_height() * 0.5625) / 540.0;
        clear_background(NIGHT);
        screens::plate();
        for s in &stars {
            draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, WHITE.with_alpha(0.35));
        }
        let desktop = cfg!(not(target_os = "android"));
        let three = touches().len() >= 3 && fingers < 3; // a three-finger tap, edge-triggered
        fingers = touches().len();
        // every route goes through screen::route, then screen::card; drawing only reports taps
        let mut evs = Vec::new();
        let switches = save.sounds; // music, sound, buzz from Pause and Settings
        sfx::set_on(switches[1] && !test_run); // test runs are silent (#273)
        for (key, ev) in [(KeyCode::E, Event::ToggleEdit), (KeyCode::B, Event::ToggleRig), (KeyCode::S, Event::ToggleStats), (KeyCode::A, Event::ToggleGallery)] {
            if is_key_pressed(key) || (three && ev == Event::ToggleStats) {
                evs.push(ev);
            }
        }
        // the letter test keys stay off where letters are typed
        let keys = desktop && test_run && !matches!(mode, Screen::Create | Screen::Onboard(_) | Screen::Journal);
        let played = save.today.tick(clock.now, screens::focus_done::local_offset(clock.now), mode == Screen::Play);
        if clock.tick(&mut save, keys, mode == Screen::FocusRun) | screens::focus_done::settle(&mut save, clock.now) | played {
            store.write(&save);
        }
        clock.woke &= !stay_awake;
        // coming back after days away: the return gift and Reunion, as at launch (#488); the card line below routes `reunion.due`
        if resume_return(&mut save, clock.prev, clock.now) {
            store.write(&save);
        }
        // last_open follows the clock about once a minute, so only a real absence counts as one (#504)
        if refresh_last_open(&mut save, clock.now) {
            store.write(&save);
        }
        clock.ran_out = screen::keep_ran_out(clock.ran_out, mode);
        if clock.ran_out {
            evs.push(Event::EndEarly);
        }
        if keys && is_key_pressed(KeyCode::G) {
            // desktop test key: grant 10 moves
            save.bank.credit(10);
            store.write(&save);
        }
        if keys && is_key_pressed(KeyCode::K) {
            show_plants = (show_plants + 1) % 5;
        }
        if show_plants == 4 {
            use coven_meta::garden::{Bud, Crystal, Species, GREEN, PURPLE};
            use plants::Stage::*;
            use screens::pot_sheet::Cup;
            let k = Mock::new();
            let (mint, violet) = (GEMS[GREEN as usize], GEMS[PURPLE as usize]);
            let rows = [Bud::Plant(Species::Pumpkin), Bud::Plant(Species::BokChoy), Bud::Plant(Species::Strawberry), Bud::Crystal(Crystal::Amethyst)];
            let ends = [(mint, Cup::Empty, "empty"), (mint, Cup::Seeded, "seeded"), (SILVER, Cup::Locked, "locked"), (violet, Cup::Seeded, "seeded")];
            for (r, (bud, (glow, end, word))) in rows.into_iter().zip(ends).enumerate() {
                let y = 230.0 + r as f32 * 170.0;
                let cups = [(Cup::Plant(bud, Sprout), "sprout"), (Cup::Plant(bud, Bud), "bud"), (Cup::Plant(bud, Bloom), "bloom"), (end, word)];
                for (j, (what, label)) in cups.into_iter().enumerate() {
                    let x = 50.0 + j as f32 * 96.67;
                    let glow = if j < 3 { screens::pot_sheet::bud_glow(bud) } else { glow };
                    screens::pot_sheet::cup(&jw, [&plants, &mushrooms, &crystals], k.p(x, y), 0.85 * k.m, glow, what);
                    text(Style::Caption.px(12.0 * k.m).tint(LABEL), label, vec2(k.p(x, 0.0).x, k.p(0.0, y + 16.0).y), 0.5);
                }
            }
            text(Style::Gallery.px(26.0 * u).tint(GALLERY_INK), "K: back", vec2(screen_width() / 2.0, 40.0 * u), 0.5);
            shot();
            next_frame().await;
            continue;
        }
        if show_plants > 0 {
            let (set, names) = match show_plants {
                1 => (&plants, &plants::SPECIES[..]),
                2 => (&crystals, &plants::CRYSTALS[..]),
                _ => (&mushrooms, &plants::MUSHROOMS[..]),
            };
            let (cw, ch) = (screen_width() / 3.0, (screen_height() - 80.0 * u) / 4.0);
            for (i, name) in names.iter().enumerate() {
                let o = vec2((i % 3) as f32 * cw, 80.0 * u + (i / 3) as f32 * ch);
                let bloom_h = (ch * 0.55).min(cw * 0.33 / set.bloom_aspect(i)); // a wide bloom must stay in its third of the cell
                for (j, st) in [plants::Stage::Sprout, plants::Stage::Bud, plants::Stage::Bloom].into_iter().enumerate() {
                    set.draw(i, st, o + vec2(cw * (0.17 + 0.33 * j as f32), ch * 0.8), bloom_h);
                }
                text(Style::Gallery.px(22.0 * u).tint(GALLERY_INK), name, vec2(o.x + cw / 2.0, o.y + ch * 0.95), 0.5);
            }
            text(Style::Gallery.px(26.0 * u).tint(GALLERY_INK), ["K: crystals", "K: mushrooms", "K: cups"][show_plants - 1], vec2(screen_width() / 2.0, 40.0 * u), 0.5);
            shot();
            next_frame().await;
            continue;
        }
        screen::set_reduced(save.calm);
        let shown = flow.shown(mode);
        SHOWN.set((shown, flow.busy(mode)));
        let stars = mode.motion() == screen::Motion::Stars;
        stage::begin(stars, flow.since, flow.going.is_some(), page_pin());
        if mode.motion() == screen::Motion::Popup {
            stage::popup(flow.since, flow.going.is_some(), page_pin());
        } else if mode == Screen::Win {
            stage::popup(win_pin().filter(|_| flow.going.is_none()).unwrap_or(flow.since), flow.going.is_some(), None);
            stage::win();
        }
        if stars {
            stage::part(0, Rect::new(0.0, 0.0, screen_width(), screen_height())); // a screen that declares no parts is one
        }
        if !over_board(mode) {
            pose(shown);
        }
        // a sheet's pick is mid-edit only on the visit it was tapped, however the sheet was left (#281)
        feed_pick.2 = screens::feed::mid_edit(&feed_pick, matches!(mode, Screen::Feed));
        // the accelerometer runs on FocusSetup (#726), and on the break after the cast: face down, the break counts (#301)
        let on_break = save.focus.as_ref().is_some_and(|s| s.phase(clock.now) == coven_meta::focus::Phase::OnBreak && s.bonus.as_ref().is_some_and(|b| !b.roll_due));
        if on_break && mode != Screen::FocusSetup {
            clock.down = face_down.poll(true, !screens::sweep::finger_down(), get_time());
        } else if mode != Screen::FocusSetup {
            (clock.down, _) = (false, face_down.stop());
        }
        let art = chibi::Art::of(&me.pronouns); // her pronouns pick her art, Create's draft included
        if art != bee.art {
            chibi::preload(art);
            bee.art = art;
        }
        match mode {
            // the phone woke mid-break: the nightlight, whatever screen is under it (#301)
            _ if screens::break_over::resting(&save, clock.now, clock.woke) => screens::break_over::rest(&mut save, clock.now, &bee),
            Screen::BodyCharms => evs.extend(screens::body_charms::draw(&mut save, &store, &jw)),
            Screen::Rig => {
                // desktop preview of the Bumbleina rig: hold T to talk, O changes outfit, W waves
                let t = wave_hold.unwrap_or(get_time() as f32);
                if is_key_pressed(KeyCode::O) {
                    bee.outfit += 1;
                }
                if is_key_pressed(KeyCode::W) {
                    waved = t;
                }
                bee.draw_waving(vec2(screen_width() / 2.0, screen_height() * 0.92), screen_height() * 0.8, t, is_key_down(KeyCode::T), wave_hold.unwrap_or(t - waved));
                text(Style::Gallery.px(26.0 * u).tint(GALLERY_INK), "B: back   hold T: talk   O: outfit   W: wave", vec2(screen_width() / 2.0, 40.0 * u), 0.5);
            }
            Screen::Stats { .. } => {
                evs.extend(screens::stats::draw(&stats, std::env::var("SIGILS_STATS").is_ok_and(|v| v == "dev"), &jw));
            }
            Screen::Gallery => {
                fx_page ^= is_key_pressed(KeyCode::F);
                if let Some(page) = controls_page {
                    control::gallery(&jw, page);
                } else if icon_page {
                    icon::sheet(u);
                } else if spell_page {
                    screens::spell_sheet(&jw);
                } else if fx_page {
                    gallery_fx(&jw, u);
                } else {
                    gallery(&jw, u);
                }
            }
            Screen::Edit => {
                if editor(&mut levels, &mut idx, &mut rate, &mut save_err, u, &jw) {
                    evs.push(Event::EditorDone);
                }
            }
            Screen::Main => {
                let today = today(clock.now);
                let recall = coven_meta::journal::recall(&save.journal, today).map(|p| {
                    let short: String = if p.answer.chars().count() > 40 { p.answer.chars().take(38).chain("...".chars()).collect() } else { p.answer.clone() };
                    me.fill(lines.recall(today)).replace("{answer}", &short)
                });
                let ask = save.can_answer(today);
                let ev = draw_main(idx + 1, save.progress, save.progress.kingdom(levels.len()), save.bank.moves, store.paused(), &save.garden, &save.caves, screens::house_map::outside_ready(&save), ask, recall.as_deref(), save.want, &screens::wish(&me, &lines, &save), &me.cleaned(), save.roll_due(), &jw, &bee);
                screens::stop_nudge::main_line(&save.today);
                screens::reunion::bunny(save.reunion.mess);
                evs.extend(screens::focus_run::on_main(&save, clock.now).or(ev));
            }
            Screen::Settings => {
                let (on, mut teach, mut calm, mut facedown) = (save.apps.iter().filter(|a| a.on).count(), save.tutorial, save.calm, save.facedown);
                evs.extend(draw_settings(&mut save.sounds, &mut teach, &mut calm, &mut facedown, &me.name, on, save.body_charms.garland.len(), access.check(get_time(), platform::has_usage_access), &jw, &bee));
                if teach != save.tutorial {
                    tutorial::set(&mut save, teach);
                    store.write(&save);
                }
                if calm != save.calm {
                    save.calm = calm;
                    store.write(&save);
                }
                if facedown != save.facedown {
                    save.facedown = facedown;
                    store.write(&save);
                }
            }
            Screen::FocusSetup => {
                let granted = access.check(get_time(), platform::has_usage_access);
                let ev = screens::focus_setup::draw(&mut focus_pick, &mut save, clock.now, granted, &jw, &bee);
                // face-down focus (#620): starts the picked session like Begin; never pauses or stops one
                if face_down.poll(save.facedown, ev.is_none() && !screens::sweep::finger_down(), get_time()) {
                    face_down.stop();
                    let n = focus_pick.0;
                    screens::focus_setup::begin(&mut save, n, clock.now);
                    platform::buzz(save.sounds[2], platform::Buzz::Fire);
                    evs.push(Event::Begin);
                }
                evs.extend(ev);
                screens::poke::at_with(&me, Mock::new().r(115.0, 70.0, 160.0, 176.0), &coven_meta::copy::FOCUS_POKES); // focus lines, not the garden's (#338)
            }
            Screen::Apps { .. } => {
                let (ev, changed) = screens::apps::draw(&mut save.apps, &recent, &labels, &jw);
                if changed {
                    store.write(&save);
                }
                evs.extend(ev)
            }
            Screen::FocusRun => {
                let bell_on = bell.check(get_time(), platform::notifications_allowed);
                evs.extend(screens::focus_run::draw(&mut save, &store, clock.now, bell_on, &jw, &bee))
            }
            Screen::FocusDone => {
                evs.extend(screens::focus_done::draw(&mut save, &store, clock.now, &me, &jw, &bee));
            }
            Screen::PotSheet => evs.extend(screens::pot_sheet::draw(&mut pot_pick, &mut save, &store, seed, &jw, [&plants, &mushrooms, &crystals])),
            Screen::Bloom => evs.extend(screens::bloom::draw(&mut bloom_pick, &mut save, &store, &jw, &bee, [&plants, &mushrooms, &crystals])),
            Screen::Feed => evs.extend(screens::feed::draw(&mut feed_pick, &mut save, &store, &me, &lines, &jw, &bee, [&plants, &mushrooms, &crystals])),
            Screen::GardenPlace => evs.extend(screens::garden::draw(&mut save, &store, &jw, &bee, [&plants, &mushrooms, &crystals])),
            Screen::BarnPlace => evs.extend(screens::barn::draw(&mut save, &store, &jw)),
            Screen::CavesPlace => evs.extend(screens::caves::draw(&mut save, &store, &jw, [&plants, &mushrooms, &crystals])),
            Screen::House => evs.extend(screens::house_map::draw(screens::house_map::Which::House, &save, &jw)),
            Screen::Map => evs.extend(screens::house_map::draw(screens::house_map::Which::Map, &save, &jw)),
            Screen::KitchenPlace => evs.extend(screens::kitchen::draw(&mut save, &store, &jw, &bee, [&plants, &mushrooms, &crystals])),
            Screen::Herbarium => evs.extend(screens::herbarium::draw(&mut herb, &save.garden, save.progress.level(), &jw, [&plants, &mushrooms, &crystals])),
            Screen::Journal => {
                let today = today(clock.now);
                evs.extend(screens::journal::draw(&me, &mut save, &store, &lines, today, &jw))
            }
            Screen::Reunion => evs.extend(screens::reunion::draw(&me, &mut save, &store, &jw, &bee)),
            Screen::Create => {
                evs.extend(screens::create::draw(&mut me, &mut save, &store, &jw, &bee));
                screens::poke::at(&me, Mock::new().r(103.0, 88.0, 184.0, 166.0));
                bee.outfit = me.outfit as usize;
            }
            Screen::Onboard(beat) => evs.extend(screens::onboard::draw(beat, &mut me, &mut save, &store, &jw, &bee)),
            Screen::BreakOver => {
                evs.extend(screens::break_over::draw(&mut save, &store, clock.now, &mut one_more, &mut gift, &jw, &bee));
                screens::poke::at(&me, Mock::new().r(65.0, 95.0, 260.0, 200.0));
            }
            _ => {
                // the board, under whichever popup is open; it only moves while it's the Play screen
                let live = mode == Screen::Play;
                if keys && live && is_key_pressed(KeyCode::P) && pl.queue.is_empty() {
                    // desktop test key: turn four pieces into one of each power piece
                    let pieces: Vec<usize> = (0..pl.game.cells.len()).filter(|&i| pl.game.cells[i].is_piece()).collect();
                    for (k, p) in [Power::Row, Power::Col, Power::Bomb, Power::Star].into_iter().enumerate() {
                        let i = pieces[(k * 2 + 1) * pieces.len() / 9 + k];
                        pl.game.cells[i] = Cell::Special(pl.game.cells[i].color().unwrap_or(0), p);
                    }
                    pl.shown = pl.game.cells.clone();
                }
                if keys && live && pl.queue.is_empty() {
                    // desktop test keys: W wins the level, L loses it
                    if is_key_pressed(KeyCode::W) {
                        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
                    }
                    if is_key_pressed(KeyCode::L) {
                        pl.game.moves_left = 0;
                    }
                }
                let h = pl.game.h;
                let b = Board::play(screen_width(), screen_height(), pl.game.w, h).board;
                pl.frozen = save.bank.is_empty() && !gift;
                pl.rec.gift = gift; // saved with the run, so a kill mid-gift resumes free
                pl.buzz = save.sounds[2];
                if save.satchel.unlock(idx as u32 + 1) {
                    store.write(&save); // an item's unlock level: its 3 free uses
                }
                if live {
                    step_play(&mut pl, &b, h, u, &save.satchel, save.tutorial);
                    if swipe_dismisses_intro(&mut pl, &mut save) {
                        store.write(&save); // the swap is the card's okay (#427)
                    }
                    if pl.touched {
                        if let Some(n) = pl.lesson.take() {
                            tutorial::seen(&mut save, &tutorial::charm(CHARMS[n]));
                        }
                    }
                    if let Some(k) = pl.used.take() {
                        save.satchel.spend(k);
                        save.run = Some(pl.rec.clone());
                        store.write(&save);
                    }
                    if std::mem::take(&mut pl.swapped) {
                        draw_swap(&mut save.bank, gift); // every legal swap draws one move; illegal swaps never set `swapped`
                        save.run = Some(pl.rec.clone()); // the same write, so a resumed run never draws its moves again
                        // two takes of the same kerplunk, picked at random so swaps don't sound stamped
                        sfx::play(["swap-1", "swap-2"][macroquad::rand::gen_range(0, 2)]);
                        store.write(&save);
                    }
                    if gift && pl.game.won() && !pl.credited {
                        pl.game.moves_left = 0; // a gift level spent no moves, so it refunds none (#301)
                    }
                    if let Some(p) = pay_end(&mut pl, &mut save, idx, seed) {
                        paid = p;
                        store.write(&save);
                    }
                    if save.bank.is_empty() && !gift && pl.queue.is_empty() && !pl.over() {
                        evs.push(Event::BankRanOut);
                    }
                    if let Some(first) = end_due(&mut pl) {
                        if first {
                            let left: u32 = pl.game.goals.iter().map(|g| g.1).sum::<u32>() + pl.game.blockers_left();
                            log::log("end", &format!("level={} won={} moves_left={} goals_left={left}", idx + 1, pl.game.won() as u8, pl.game.moves_left));
                            pl.end_t = 0.0;
                            if pl.game.won() {
                                platform::buzz(pl.buzz, platform::Buzz::Win);
                            }
                            (one_more, gift) = (false, false);
                        }
                        evs.push(if pl.game.won() { Event::LevelWon } else { Event::LevelLost });
                    }
                }
                if mode == Screen::BankEmpty && !save.bank.is_empty() {
                    evs.push(Event::BankRefilled);
                }
                if mode == Screen::LevelStart {
                    // a due ElementIntro owns the guide, so a charm lesson waits for a level without one
                    let intro = tutorial::intro(idx as u32 + 1).is_some_and(|it| tutorial::due(&save, it.id));
                    sync_charms(&mut pl, CHARMS.map(|c| !intro && tutorial::due(&save, &tutorial::charm(c))));
                }
                draw_play(&pl, &b, &jw);
                draw_fx(&pl, &b, &jw);
                if draw_hud(&mut pl, idx + 1, save.bank.moves, u, &jw, &b, &save.satchel, live) {
                    evs.push(Event::OpenPause);
                }
                jewel::draw_dust(&pl.dust, u);
                if let Some(g) = pl.guide.filter(|_| live) {
                    screens::intro::guide(&b, g);
                }
                if let Some(it) = pl.intro.filter(|_| live) {
                    screens::intro::element(it, &b, &pl.game, pl.guide, &jw, bee.art);
                }
                if matches!(mode, Screen::Win | Screen::OutOfMoves) {
                    pl.end_t += get_frame_time();
                }
                pose(shown);
                stage::layer(shown.alpha); // the popup layer fades as one, ended by stage::end
                if nudge {
                    stage::part(screens::stop_nudge::PART, Rect::new(0.0, 0.0, screen_width(), screen_height())); // one part, so its buttons wait for it to land
                    match screens::stop_nudge::draw(&jw, &bee) {
                        Some(true) => evs.push(Event::Garden),
                        Some(false) => nudge = false,
                        None => {}
                    }
                }
                evs.extend(match mode {
                    _ if nudge => None,
                    // ItemUnlock comes first on an item's unlock level, while the tutorial has it due
                    Screen::LevelStart => match (0..UNLOCK_AT.len()).find(|&k| UNLOCK_AT[k] == idx as u32 + 1).filter(|&k| tutorial::due(&save, &tutorial::item(k))) {
                        Some(k) => {
                            stage::part(1, Rect::new(0.0, 0.0, screen_width(), screen_height())); // one part: it fades in and out whole
                            if screens::intro::item(k, &jw, bee.art) {
                                tutorial::seen(&mut save, &tutorial::item(k));
                                (pl.arrived, pl.coins) = (get_time() as f32, Some((get_time() as f32, k)));
                                // a new charm comes already picked, so its first Cast shows what it does (#428)
                                if let Some(n) = CHARMS.iter().position(|&c| c == k) {
                                    pl.charms[n] = !pl.touched;
                                }
                                store.write(&save);
                            }
                            None
                        }
                        None => {
                            let ev = draw_level_start(&mut pl, idx + 1, levels[idx].hard, &jw, &save.satchel, &b);
                            charm_hint(&pl, idx as u32 + 1, &mut save, &store, &jw);
                            ev
                        }
                    },
                    Screen::Pause => draw_pause(&mut save.sounds, &jw),
                    Screen::Win => draw_win(&pl, &b, save.progress.kingdom(levels.len()), paid, [&plants, &mushrooms, &crystals], &jw, &bee),
                    Screen::OutOfMoves => draw_lose(&pl, paid.1, &jw, &bee),
                    Screen::BankEmpty => draw_bank_empty(&jw, &bee),
                    _ => None,
                });
                if mode == Screen::BankEmpty && !nudge {
                    screens::poke::at(&me, Mock::new().r(10.0, 169.0, 166.0, 167.0)); // her in draw_bank_empty
                }
            }
        }
        if save.sounds != switches {
            store.write(&save);
        }
        stage::end(&jw, flow.going.is_some());
        stage::layer(shown.alpha); // end reset it; the bubble fades with the popup it sits over
        evs.extend(screens::bubble()); // over the screen, in its pose and under its veil
        stage::layer(1.0); // unpose's veil must not fade with the popup, or the board flashes
        unpose(shown);
        let card = screens::break_over::due(&save, clock.now, one_more).or(save.reunion.due.then_some(Screen::Reunion)); // after the draw, which sets one_more on its tap
        let locked = clock.play_locked(&save);
        let resting = on_break && matches!(mode, Screen::Main | Screen::FocusDone);
        if evs.contains(&Event::OpenLevel) && (locked || resting) {
            // route keeps the screen; say why
            screens::why_not(if locked { "focus first, then we play on your break! ✨" } else { "rest first, then we play! ✨" });
        }
        // step calls route for each event until one routes, so only that one may sound
        let route = |ev| {
            let sound = event_sound(&ev);
            let (to, effects) = screen::route(mode, ev, desktop, locked, resting);
            let to = screens::garden::back_to(from_garden, mode, to);
            if screen::moves(mode, to, card, &effects) {
                if !press_sounds(true, sound).contains(&"ui-tap") {
                    TICK.set(false); // one click, never a double
                }
                sound.into_iter().for_each(sfx::play);
            }
            (to, effects)
        };
        // route is Fn, so the pot is picked here; only the Bloom screen reads it
        if let Some(pot) = evs.iter().find_map(|e| if let Event::OpenPotBloom(p) = *e { Some(p) } else { None }) {
            bloom_pick = (pot, false);
        } else if evs.contains(&Event::OpenBloom) {
            bloom_pick = (usize::MAX, false); // no pot asked for: the blooms still to be revealed show
        }
        // the wish card's button: its Plant opens the pot sheet on the wished seed (#694)
        if screens::marked_go() {
            let step = save.garden.wish_step(&save.caves, save.want);
            let picked = evs.contains(&Event::OpenPot).then(|| wish_pot_pick(&save.garden, save.want)).flatten();
            pot_pick = picked.unwrap_or(pot_pick);
            let go = format!("{step:?}").split([' ', '(']).next().unwrap_or_default().to_lowercase(); // seed, plant, focus, harvest, feed
            log::log("wish_card", &format!("go={go} planted_wish={}", picked.is_some() as u8));
        }
        if is_key_pressed(KeyCode::Back) {
            evs.extend(screen::system_back(mode)); // Android's back gesture or button; after the Play block, so a level ending this frame wins
        }
        if let Some((to, effects)) = flow.step(mode, exit_dt(&flow, get_frame_time()), evs, card, route) {
            for e in effects {
                gift = false; // a new board is never the gift
                if e == Effect::NewLevel {
                    idx = (idx + 1) % levels.len();
                    // Win and LevelStart are both board screens, so drop the board track here or music_slot keeps it
                    if let Some(p) = playing.take_if(|p| BOARD_SLOTS.contains(p)) {
                        audio::stop_sound(track(&mut music, p).await);
                    }
                }
                seed = seed.wrapping_add(1);
                let won = pl.game.won();
                return_charms(&mut pl, &mut save.satchel, won); // a restart is a give-up: the charms come back as on a loss (#530)
                save.run = None;
                store.write(&save);
                pl = dealt(&levels[idx], idx + 1, seed, &save);
            }
            if matches!(to, Screen::Apps { .. }) && !matches!(mode, Screen::Apps { .. }) {
                let now_ms = clock.now * 1000;
                recent = coven_meta::wander::recent(&platform::foreground_log(now_ms.saturating_sub(86_400_000), now_ms));
                labels = recent.iter().chain(save.apps.iter().map(|a| &a.pkg)).map(|p| (p.clone(), platform::app_label(p))).collect();
            }
            if matches!(mode, Screen::Apps { .. }) && !matches!(to, Screen::Apps { .. }) {
                (recent, labels) = (Vec::new(), Default::default()); // a day of app history needn't outlive the screen
            }
            if matches!(to, Screen::Stats { .. }) && !matches!(mode, Screen::Stats { .. }) {
                stats = log::summary(&log::read_all(&log::path()), log::now_ms(), save.created_ms);
            }
            if mode == Screen::Create && to != mode {
                // leaving Create drops an unsaved draft
                me = save.bumbleina.clone().unwrap_or_default();
                bee.outfit = me.outfit as usize;
            }
            if screen::gift_ends(mode, to, pl.touched) {
                (one_more, gift) = (false, false);
            }
            if mode == Screen::Play && to != mode {
                // however Play is left (HUD pause, back gesture, level end), the hint must not wait behind it or return on Resume
                pl.idle = 0.0;
                pl.hint = None;
            }
            if mode == Screen::Journal && to != mode {
                screens::journal::stop_typing(); // however it's left, the keyboard goes
            }
            if mode == Screen::BodyCharms && to != mode {
                screens::body_charms::stop_typing();
            }
            if to == Screen::GardenPlace && !from_garden && mode != to {
                screens::garden::open();
                log::log("nav", &format!("garden_reached_from={mode:?}"));
                garden_since = clock.now;
            }
            if to == Screen::FocusSetup && mode == Screen::GardenPlace {
                log::log("nav", &format!("focus_from_garden_secs={}", clock.now.saturating_sub(garden_since)));
            }
            from_garden = screens::garden::opened_from(from_garden, mode, to);
            if to == Screen::BarnPlace && mode != to {
                screens::barn::open(page_pin(), save.barn.first_ready(save.progress.level().max(coven_meta::barn::Animal::Hen.arrives())));
            }
            if to == Screen::CavesPlace && mode != to {
                screens::caves::open(page_pin());
            }
            if to == Screen::KitchenPlace && mode != to {
                screens::kitchen::open(&save, page_pin());
            }
            if to != mode {
                screens::hush();
                if to == Screen::FocusDone && clock.ran_out {
                    sfx::play("focus-complete"); // however it ran out, from any screen; End early stays quiet
                }
                screen_sound(mode, to);
            }
            if to == Screen::Play && mode != Screen::Play {
                pl.wait_lift = true;
                if let Some(start) = pl.start.take() {
                    log::log("start", &start);
                }
            }
            if to == Screen::LevelStart && mode != Screen::LevelStart {
                pl.arrived = get_time() as f32; // whatever closed onto it, a quick second tap must not Cast
            }
            if to == Screen::Play && mode == Screen::LevelStart {
                // the picked charms (already on their cells) are spent and fly in; a charm's first board
                // (tutorial on) was placed where one swap fires it best, and the guide points at that swap (#428)
                let teach = cast_charms(&mut pl, &mut save.satchel, get_time() as f32).map(|(n, swap)| {
                    pl.lesson = Some(n); // marked seen at the first swap, so a kill before it keeps the guide (#746)
                    swap
                });
                start_intro(&mut pl, &save, idx as u32 + 1, teach);
                save.run = Some(cast_run(&mut pl, &levels[idx], gift)); // the cast charms are spent: keep their board
                store.write(&save);
            }
            nudge = screens::stop_nudge::shows(to, card, save.today.nudge_due()); // the one call site
            if nudge {
                save.today.mark_nudged();
                store.write(&save);
            }
            mode = to;
        }
        let board = over_board(mode);
        let music_on = save.sounds[0] && (!test_run || music_decode);
        let want = music_on.then(|| music_slot(mode == Screen::FocusRun, board, board && levels[idx].hard, playing, &mut home_turn, &mut board_turn));
        if want != playing {
            if let Some(p) = playing {
                audio::stop_sound(track(&mut music, p).await);
            }
            if let Some(w) = want {
                audio::play_sound(track(&mut music, w).await, audio::PlaySoundParams { looped: true, volume: if test_run { 0.0 } else if w == FOCUS_SLOT { 0.45 } else { 0.6 } });
            }
            playing = want;
        } else if music_on && !flow.busy(mode) && (!board || mode == Screen::Win) && mode != Screen::FocusRun {
            if let Some(&next) = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, home_turn, board_turn).iter().find(|&&s| music[s].is_none()) {
                track(&mut music, next).await;
            }
        }
        // keep only what plays or is next, so RSS stays near launch instead of climbing to every track decoded
        let keep = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, home_turn, board_turn);
        for (s, t) in music.iter_mut().enumerate() {
            if playing != Some(s) && !keep.contains(&s) {
                *t = None;
            }
        }
        if TICK.replace(false) {
            sfx::play("ui-tap");
        }
        shot();
        if let Some(t) = tour.as_mut() {
            t.submit();
        }
        next_frame().await;
        if let Some(t) = tour.as_mut() {
            t.resume();
        }
    }
}

/// A cascade wave's gems vanishing: the pop climbs with the wave, and new power pieces form.
fn pop_sounds(wave: usize, created: &[(usize, Cell)]) {
    sfx::play(&format!("pop-{}", wave.min(4)));
    for &(_, c) in created {
        if let Cell::Special(_, p) = c {
            let clearer = ["power-made-clearer-1", "power-made-clearer-2", "power-made-clearer-4"][macroquad::rand::gen_range(0, 3)]; // three harp takes, Molly 2026-12-10
            sfx::play([clearer, "power-made-bomb", "power-made-star"][power_kind(p)]);
        }
    }
}

fn power_kind(p: Power) -> usize {
    match p {
        Power::Row | Power::Col => 0,
        Power::Bomb => 1,
        Power::Star => 2,
    }
}

/// Clip names for the power pieces that fire at a Pop's impact.
fn fire_names(fired: &[(usize, Power)]) -> Vec<&'static str> {
    let mut kinds: Vec<usize> = fired.iter().map(|f| power_kind(f.1)).collect();
    kinds.sort();
    kinds.dedup();
    // shortcut: two power pieces in one wave count as a combo, swapped together or chained; split them if Molly hears it wrong
    match (fired.len() >= 2, kinds.as_slice()) {
        (true, [.., 2]) if kinds.len() == 1 => vec!["combo-star-star"],
        (true, [.., 2]) => vec!["combo-star-any"],
        (true, [0, 1]) => vec!["combo-clearer-bomb"],
        (true, [1]) => vec!["combo-bomb-bomb"],
        (true, [0]) => vec!["combo-clearer-clearer"],
        _ => kinds.iter().map(|&k| ["clearer-fires", "bomb-fires", "star-fires"][k]).collect(),
    }
}

/// The sounds one press makes: the button's tick (if it ticked) and the route's own clip.
/// Back, open and close are click-plus-whoosh already, so they drop the tick; level start keeps it.
fn press_sounds(ticked: bool, routed: Option<&str>) -> Vec<&str> {
    let drops = matches!(routed, Some("ui-back" | "popup-open" | "popup-close"));
    ticked.then_some("ui-tap").filter(|_| !drops).into_iter().chain(routed).collect()
}

/// Sounds for taps and board moments that lead somewhere; plain buttons already tick in `tapped`.
fn event_sound(ev: &Event) -> Option<&'static str> {
    use Event::*;
    Some(match ev {
        OpenLevel | StartLevel => "level-start",
        NextLevel | TryAgain => "popup-open", // its own clip, so Play keeps level-start to itself (#91)
        Back | Garden => "ui-back",
        OpenPause | OpenSettings | OpenPot | OpenFeed | OpenHerbarium | OpenJournal | OpenGarden | OpenHouse | OpenMap => "popup-open",
        Resume => "popup-close",
        Begin => "focus-start",
        Meet => "create-confirm",
        LevelWon => "win-stinger",
        LevelLost => "out-of-moves",
        BankRanOut => "bank-empty",
        _ => return None,
    })
}

/// Sounds for arriving on a screen, whatever led there.
fn screen_sound(from: Screen, to: Screen) {
    match (from, to) {
        (_, Screen::Bloom) => sfx::play("bloom-reveal"),
        (_, Screen::Onboard(screen::Beat::Cast)) => sfx::play("starter-gift"),
        (_, Screen::Reunion) => sfx::play("reunion"),
        _ => {}
    }
}

// miniquad's Android glue calls this symbol once the Activity is up.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

/// Desktop testing (numeric SIGILS_BANK only): SIGILS_DEAD=t, t seconds in, paints the board dead (no legal move)
/// and fairy-swaps two cells, so core shuffles it and the reshuffle plays (#267). Runs once.
fn dead_hook(pl: &mut Play) {
    thread_local! {
        static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    static AT: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    let Some(t) = *AT.get_or_init(|| std::env::var("SIGILS_DEAD").ok().and_then(|v| v.parse::<f64>().ok()).filter(|_| store::test_bank().is_some())) else { return };
    if DONE.get() || get_time() < t || !pl.queue.is_empty() {
        return;
    }
    DONE.set(true);
    let w = pl.game.w;
    // five colours in a diagonal stripe: no swap makes three
    pl.game.cells.iter_mut().enumerate().filter(|(_, c)| matches!(c, Cell::Gem(_))).for_each(|(i, c)| *c = Cell::Gem(((i % w + i / w * 2) % 5) as u8));
    pl.shown = pl.game.cells.clone();
    // a dead board is already over, so recolour one gem to leave a move, then fairy-swap a pair that kills it again
    let dead = pl.game.cells.clone();
    for (c, k) in (0..dead.len()).filter(|&c| matches!(dead[c], Cell::Gem(_))).flat_map(|c| (0..5).map(move |k| (c, k))) {
        pl.game.cells[c] = Cell::Gem(k);
        if !pl.game.legal_moves().is_empty() {
            for a in (0..dead.len() - 1).filter(|&a| a % w + 1 < w && dead[a].is_piece() && dead[a + 1].is_piece()) {
                if pl.game.clone().fairy_swap(a, a + 1).is_some_and(|s| s.last().is_some_and(|s| s.reshuffled)) {
                    pl.shown = pl.game.cells.clone();
                    let steps = pl.game.fairy_swap(a, a + 1).unwrap_or_default();
                    pl.queue.push_back(Phase::Swap(a, a + 1));
                    use_item(pl, 3, steps, effects::Fx::Pin, a);
                    return;
                }
            }
        }
        pl.game.cells = dead.clone();
    }
}

thread_local! {
    static FRAMES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
/// Desktop testing: SIGILS_STEP=secs runs the clock a fixed step per frame, so two shot runs draw the same frames
/// and can be pixel-diffed (#329). These shadow the prelude's for everything that draws.
fn step() -> Option<f64> {
    static STEP: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *STEP.get_or_init(|| std::env::var("SIGILS_STEP").ok().and_then(|s| s.parse().ok()))
}
fn get_time() -> f64 {
    step().map_or_else(macroquad::time::get_time, |s| FRAMES.get() as f64 * s)
}
fn get_frame_time() -> f32 {
    step().map_or_else(macroquad::time::get_frame_time, |s| s as f32)
}
async fn next_frame() {
    FRAMES.set(FRAMES.get() + 1);
    macroquad::window::next_frame().await
}

/// Desktop testing: SIGILS_SHOT=file.png saves a screenshot SIGILS_SHOT_AT seconds in (default 2.5), then quits.
/// SIGILS_SHOT="a.png@4,b.png@9" saves each at its own time and quits after the last.
fn shot() {
    thread_local! {
        static TAKEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    static SHOTS: std::sync::OnceLock<Vec<(String, f64)>> = std::sync::OnceLock::new();
    let shots = SHOTS.get_or_init(|| {
        let Ok(v) = std::env::var("SIGILS_SHOT") else { return Vec::new() };
        let at = std::env::var("SIGILS_SHOT_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(2.5);
        v.split(',').map(|s| s.split_once('@').map_or((s.to_string(), at), |(p, t)| (p.to_string(), t.parse().unwrap_or(at)))).collect()
    });
    // #660 prototype: SIGILS_FILM=dir,start,secs dumps every frame in that window as raw RGBA (dir/size holds w h), then quits
    if let Ok(v) = std::env::var("SIGILS_FILM") {
        let f: Vec<&str> = v.split(',').collect();
        let (dir, start, secs) = (f[0], f[1].parse::<f64>().unwrap_or(3.0), f[2].parse::<f64>().unwrap_or(5.0));
        let now = get_time();
        if now >= start {
            unsafe { get_internal_gl() }.flush();
            let img = get_screen_data();
            let n = TAKEN.get();
            let _ = std::fs::write(format!("{dir}/size"), format!("{} {}", img.width, img.height)); // the window may still resize early on
            let _ = std::fs::write(format!("{dir}/f{n:05}.rgba"), &img.bytes);
            TAKEN.set(n + 1);
            if now > start + secs {
                let _ = std::fs::write(format!("{dir}/fps"), format!("{}", n as f64 / (now - start)));
                std::process::exit(0);
            }
        }
        return;
    }
    let n = TAKEN.get();
    let Some((path, t)) = shots.get(n) else { return };
    let t = *t;
    if get_time() > t {
        unsafe { get_internal_gl() }.flush(); // draws are batched; without this the read sees a stale buffer
        let mut img = get_screen_data();
        img.bytes.chunks_mut(4).for_each(|p| p[3] = 255); // translucent scrims leave alpha < 1, which viewers show grey (#26)
        img.export_png(path);
        TAKEN.set(n + 1);
        // returning from main segfaults in macroquad's teardown; a ghost run exits once its taps are done
        if n + 1 == shots.len() && std::env::var("SIGILS_GHOST").is_err() {
            std::process::exit(0);
        }
    }
}

/// A clock set back while the app was closed: a session started after the last wall time seen moves back with it (#507, #526).
fn launch_shift(save: &mut coven_meta::Save, now: u64) {
    if let (Some(s), Some(t)) = (save.focus.as_mut(), save.rewards.last_open.filter(|&t| t > now)) {
        s.shift_back(t - now);
    }
}

/// `last_open` follows the clock about once a minute, so only a real absence counts as one (#504). True when it moved.
fn refresh_last_open(save: &mut coven_meta::Save, now: u64) -> bool {
    let due = save.rewards.last_open.is_none_or(|t| now.abs_diff(t) >= 60);
    if due {
        save.rewards.last_open = Some(now);
    }
    due
}

/// Desktop testing (numeric SIGILS_BANK only): SIGILS_PAGE_T=s holds the screen that follows a page change at s seconds
/// into that change (0.2 s of the old screen's exit, then its arrival), so shots can catch the stars (#357).
fn page_pin() -> Option<f32> {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PIN.get_or_init(|| std::env::var("SIGILS_PAGE_T").ok().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()))
}

thread_local! {
    /// This frame's made-up tap, in screen px (SIGILS_TAPS).
    static FAKE: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
}
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_TAPS="x,y@t;..." taps mockup point (x, y) once, t seconds in,
/// in order, so shot runs can show what a tap does. Call once a frame.
fn fake_taps() {
    thread_local! {
        static DONE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    fake_drag();
    FAKE.set(None);
    static TAPS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(v) = TAPS.get_or_init(|| std::env::var("SIGILS_TAPS").ok().filter(|_| store::test_bank().is_some())) else { return };
    let n = DONE.get();
    let next = v.split(';').nth(n).and_then(|s| {
        let (xy, t) = s.split_once('@')?;
        let (x, y) = xy.split_once(',')?;
        Some((x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?, t.trim().parse::<f64>().ok()?))
    });
    if let Some((x, y, _)) = next.filter(|n| get_time() > n.2) {
        FAKE.set(Some(Mock::new().p(x, y)));
        DONE.set(n + 1);
    }
}
thread_local! {
    /// Where SIGILS_DRAG's finger is this frame (None when it isn't down), and whether this is the frame it touched down.
    static HELD: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
    static TOUCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_DRAG="x0,y0>x1,y1@t0,t1" presses mockup point (x0, y0) at t0 seconds
/// in, drags it in a line to (x1, y1) and lifts it at t1. Call once a frame.
fn fake_drag() {
    static DRAG: std::sync::OnceLock<Option<[f32; 6]>> = std::sync::OnceLock::new();
    let d = DRAG.get_or_init(|| {
        let v = std::env::var("SIGILS_DRAG").ok().filter(|_| store::test_bank().is_some())?;
        let n: Vec<f32> = v.split(|c| ",>@".contains(c)).map(|s| s.trim().parse().ok()).collect::<Option<_>>()?;
        n.try_into().ok()
    });
    let was = HELD.get().is_some();
    let now = get_time() as f32;
    let held = d.filter(|d| (d[4]..=d[5]).contains(&now)).map(|d| Mock::new().p(d[0], d[1]).lerp(Mock::new().p(d[2], d[3]), (now - d[4]) / (d[5] - d[4]).max(1e-3)));
    HELD.set(held);
    TOUCHED.set(held.is_some() && !was);
}
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_EXIT_T=s stops any exit at s seconds in, to shoot a popup mid-fade.
/// Returns the frame time to step by, cut short so a slow hidden window can't skip past s.
fn exit_dt(flow: &screen::Flow, dt: f32) -> f32 {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let pin = *PIN.get_or_init(|| std::env::var("SIGILS_EXIT_T").ok().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()));
    match pin {
        Some(p) if flow.going.is_some() => dt.min((p - flow.since).max(0.0)),
        _ => dt,
    }
}
/// Where the pointer is: the mouse or finger, or a SIGILS_TAPS tap or SIGILS_DRAG finger.
fn pointer() -> Vec2 {
    FAKE.get().or(HELD.get()).unwrap_or(mouse_position().into())
}

/// SIGILS_END: Some(true) win, Some(false) lose; the payout lands in the save, so only on a test bank
fn end_hook(test_run: bool, val: Option<String>) -> Option<bool> {
    match val.as_deref() {
        Some("win") if test_run => Some(true),
        Some("lose") if test_run => Some(false),
        _ => None,
    }
}

/// BankEmpty needs an empty bank, or BankRefilled leaves it at once; only a SIGILS_BANK save, never the real one
fn empty_bank_for_bankempty(mode: Screen, save: &mut coven_meta::Save, test_run: bool) {
    if mode == Screen::BankEmpty && test_run {
        save.bank.moves = 0;
    }
}

/// ACE-Step tracks by slot: [0] home (Title B), [1] board, [2] focus timer, [3] the other home track,
/// [4] hard-level boss track (HARD_SLOT), [5] board Marimba 2, [6] board Dreamy Keys 1.
const TRACKS: [&[u8]; 7] = [
    include_bytes!("../audio/music-home.ogg"),
    include_bytes!("../audio/music-board.ogg"),
    include_bytes!("../audio/music-focus.ogg"),
    include_bytes!("../audio/music-home-2.ogg"),
    include_bytes!("../audio/music-hard.ogg"),
    include_bytes!("../audio/music-board-2.ogg"),
    include_bytes!("../audio/music-board-3.ogg"),
];

/// The decoded sound for a slot, decoding it on first use. Desktop decode is synchronous and blocks the frame.
async fn track(cache: &mut [Option<audio::Sound>; TRACKS.len()], slot: usize) -> &audio::Sound {
    if cache[slot].is_none() {
        cache[slot] = Some(audio::load_sound_from_bytes(TRACKS[slot]).await.expect("bundled music"));
    }
    cache[slot].as_ref().unwrap()
}

const FOCUS_SLOT: usize = 2;
const HARD_SLOT: usize = 4;
const HOME_SLOTS: [usize; 2] = [0, 3];
const BOARD_SLOTS: [usize; 3] = [1, 5, 6];

/// Which music slot to play: focus timer, board (boss track on a hard level), or the next home track. A home or board track
/// already playing is kept; a fresh start takes the next one in turn.
fn music_slot(focus: bool, board: bool, hard: bool, playing: Option<usize>, home_turn: &mut usize, board_turn: &mut usize) -> usize {
    if focus {
        FOCUS_SLOT
    } else if board {
        if hard {
            HARD_SLOT
        } else if let Some(p) = playing.filter(|p| BOARD_SLOTS.contains(p)) {
            p
        } else {
            *board_turn += 1;
            BOARD_SLOTS[(*board_turn - 1) % BOARD_SLOTS.len()]
        }
    } else if let Some(p) = playing.filter(|p| HOME_SLOTS.contains(p)) {
        p
    } else {
        *home_turn += 1;
        HOME_SLOTS[(*home_turn - 1) % HOME_SLOTS.len()]
    }
}

/// The tracks worth holding decoded, in the order to decode them: the focus track on the focus screens, the next
/// board track (`hard` is the level that opens next: the next one, on Win) and the next home track. Anything else is
/// evicted. A board or the focus timer never decodes (a synchronous decode would freeze play), except on Win.
fn next_slots(mode: Screen, hard: bool, home_turn: usize, board_turn: usize) -> Vec<usize> {
    let next_board = if hard { HARD_SLOT } else { BOARD_SLOTS[board_turn % BOARD_SLOTS.len()] };
    let focus = matches!(mode, Screen::FocusSetup | Screen::FocusRun).then_some(FOCUS_SLOT);
    focus.into_iter().chain([next_board, HOME_SLOTS[home_turn % HOME_SLOTS.len()]]).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn fall_runs_0_at_the_top_row_to_1_at_the_bottom() {
        use super::{fall, Board};
        use macroquad::prelude::vec2;
        let b = Board { o: vec2(10.0, 100.0), cs: 40.0, w: 4 };
        assert_eq!(fall(&b, vec2(0.0, 120.0), 16), 0.0);
        assert_eq!(fall(&b, vec2(0.0, 240.0), 16), 1.0);
        assert_eq!(fall(&b, vec2(0.0, 60.0), 16), 0.0);
    }
    #[test]
    fn main_road_taps_cover_every_isle_and_miss_her() {
        use super::{ROAD_TAP_AT, ROAD_TAP_R};
        use macroquad::prelude::{vec2, Rect};
        let at = super::screens::road::road_at(|x, y| vec2(x, y));
        // each isle as drawn: (44 − 1.4i) px wide, 139/160 as tall at most, from c − (w/2, 0.62h); it must sit inside its circle
        for (i, &c) in at.iter().enumerate().take(10) {
            let (w, h) = (44.0 - 1.4 * i as f32, (44.0 - 1.4 * i as f32) * 139.0 / 160.0);
            for corner in [vec2(0.0, 0.0), vec2(w, 0.0), vec2(0.0, h), vec2(w, h)] {
                assert!((corner - vec2(w / 2.0, 0.62 * h)).length() <= ROAD_TAP_R[0], "isle {i} pokes out of its tap circle");
            }
            let _ = c;
        }
        // she (her box on Main, mock px) answers the poke line, so no road circle may reach into her: her head (the
        // box's middle 70%) and, from a quarter down, her wings and body (the whole width); the top corners are empty
        let (x, y, w, h) = MAIN_HER;
        for her in [Rect::new(x + 0.15 * w, y, 0.7 * w, h), Rect::new(x, y + 0.25 * h, w, 0.75 * h)] {
            for (i, &c) in at.iter().enumerate() {
                let p = c + ROAD_TAP_AT[i / 10];
                let nearest = vec2(p.x.clamp(her.x, her.right()), p.y.clamp(her.y, her.bottom()));
                assert!((nearest - p).length() >= ROAD_TAP_R[i / 10], "road circle {i} overlaps her");
            }
        }
        // her girl art is ~200 wide, so her tap rect reaches into the note's left edge; draw_main skips her line there
        let note = Rect::new(super::MAIN_NOTE.0, super::MAIN_NOTE.1, super::MAIN_NOTE.2, super::MAIN_NOTE.3);
        assert!(Rect::new(x, y, w, h).overlaps(&note), "she no longer overlaps the note; drop the note skip in draw_main");
        assert!(note.contains(vec2(270.0, 330.0)), "the overlap strip must be the note's");
    }

    #[test]
    fn main_journal_misses_the_road_and_the_lockets() {
        use super::{MAIN_JOURNAL, MAIN_LOCKETS, MAIN_ORBIT, MAIN_PLAY, ROAD_TAP_AT, ROAD_TAP_R};
        use macroquad::prelude::{vec2, Rect, Vec2};
        // the journal's tap rect as drawn
        let page = Rect::new(MAIN_JOURNAL.0 - 40.0, MAIN_JOURNAL.1 - 45.0, 80.0, 100.0);
        assert!(page.y >= super::MAIN_NOTE.1 + super::MAIN_NOTE.3, "the journal reaches up into her thoughts' note");
        for (i, &c) in super::screens::road::road_at(|x, y| vec2(x, y)).iter().enumerate() {
            let p = c + ROAD_TAP_AT[i / 10];
            let nearest = vec2(p.x.clamp(page.x, page.right()), p.y.clamp(page.y, page.bottom()));
            assert!((nearest - p).length() >= ROAD_TAP_R[i / 10], "road circle {i} overlaps the journal");
        }
        // each small locket answers taps 10 px past its radius of 35
        for a in MAIN_LOCKETS {
            let c = MAIN_PLAY + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT;
            let nearest = vec2(c.x.clamp(page.x, page.right()), c.y.clamp(page.y, page.bottom()));
            assert!((nearest - c).length() >= 45.0, "the journal overlaps the locket at {a}°");
        }
    }

    #[test]
    fn a_swap_with_an_intro_up_clears_it_and_marks_it_seen() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 1, 1);
        let mut save = coven_meta::Save::new();
        pl.intro = coven_meta::tutorial::intro(1);
        pl.guide = pl.game.bot_move();
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        let (i, j) = pl.guide.unwrap(); // under a guide only the pointed pair counts (#642)
        assert!(!swipe_dismisses_intro(&mut pl, &mut save) && pl.intro.is_some()); // no swap yet: the card stays
        let h = pl.game.h;
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i)); // a fake drag from i onto j
        assert!(pl.swapped);
        assert!(swipe_dismisses_intro(&mut pl, &mut save));
        assert!(pl.intro.is_none() && pl.guide.is_none());
        assert!(!coven_meta::tutorial::due(&save, "basics:match"));
        assert!(!swipe_dismisses_intro(&mut pl, &mut save));
    }

    #[test]
    fn a_swap_off_the_pointed_pair_is_refused_under_a_guide() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 1, 1);
        pl.intro = coven_meta::tutorial::intro(1);
        pl.guide = pl.game.bot_move();
        let (a, c) = pl.guide.unwrap();
        let other = pl.game.legal_moves().into_iter().find(|&(i, j)| (i, j) != (a, c) && (j, i) != (a, c));
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        sfx::set_on(false);
        let (h, moves, guide) = (pl.game.h, pl.game.moves_left, pl.guide);
        let (i, j) = other.expect("level 1 has a second legal swap");
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert!(!pl.swapped && pl.game.moves_left == moves && pl.guide == guide);
        swipe(&mut pl, &b, h, c, b.center(a) - b.center(c)); // the pointed pair, reversed, still goes
        assert!(pl.swapped);
    }

    #[test]
    fn a_guide_a_charm_broke_lets_any_legal_swap_go() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 1, 1);
        let (a, c) = pl.game.bot_move().unwrap();
        pl.guide = Some((a, c));
        // a star lands on a gem the guided match needs (#729): the pointed swap no longer goes
        let k = (0..pl.game.cells.len())
            .find(|&k| {
                let mut g = pl.game.clone();
                g.cells[k] = Cell::Special(0, Power::Star);
                k != a && k != c && g.swap(a, c).is_none()
            })
            .expect("a star can break the guided swap");
        pl.game.cells[k] = Cell::Special(0, Power::Star);
        pl.shown = pl.game.cells.clone();
        let (i, j) = pl.game.legal_moves().into_iter().next().expect("another legal swap");
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        sfx::set_on(false);
        let h = pl.game.h;
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert!(pl.swapped && pl.guide.is_none());
    }

    #[test]
    fn every_intro_guides_a_swap_that_teaches_its_lesson() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        // known gaps (#658): teach_blocker and the seed lesson don't yet land on every deal for these, so they are not asserted
        let gaps = ["element:thick_cloud", "element:storm_cloud", "element:ribbon", "element:jar", "element:stone", "element:bramble", "element:tower", "element:seeds"];
        for it in coven_meta::tutorial::INTROS.iter().filter(|it| !gaps.contains(&it.id)) {
            let level = parse(&std::fs::read_to_string(format!("{dir}/{:04}.txt", it.level)).unwrap()).unwrap();
            for seed in 0..200 {
                let mut pl = Play::new(&level, it.level as usize, seed);
                start_intro(&mut pl, &coven_meta::Save::new(), it.level, None);
                assert_eq!(pl.intro.map(|i| i.id), Some(it.id));
                let (a, b) = pl.guide.unwrap_or_else(|| panic!("{} seed {seed}: no guided swap", it.id));
                let blockers = pl.game.blockers_left();
                let steps = pl.game.swap(a, b).unwrap_or_else(|| panic!("{} seed {seed}: the guided swap is illegal", it.id));
                let made = |q: &[Power]| steps[0].created.iter().any(|&(_, c)| matches!(c, Cell::Special(_, p) if q.contains(&p)));
                let ok = match it.id {
                    "element:clearer" => made(&[Power::Row, Power::Col]),
                    "element:bomb" => made(&[Power::Bomb]),
                    "element:star" => made(&[Power::Star]),
                    "element:combos" => steps[0].fired.len() >= 2,
                    _ if it.blocker() => blockers > pl.game.blockers_left(), // teach_blocker aims for exactly one, but the refill is unknown
                    _ => !steps[0].cleared.is_empty(),
                };
                assert!(ok, "{} seed {seed}: the guided swap doesn't teach it", it.id);
            }
        }
    }

    #[test]
    fn re_entering_level_9_without_a_swap_keeps_one_combo_pair() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0009.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 9, 1);
        let save = coven_meta::Save::new();
        start_intro(&mut pl, &save, 9, None);
        let (cells, guide) = (pl.game.cells.clone(), pl.guide);
        assert!(guide.is_some());
        start_intro(&mut pl, &save, 9, None); // Pause -> Garden -> Main -> back in, no swap made
        assert_eq!((pl.game.cells.clone(), pl.guide), (cells, guide));
    }

    #[test]
    fn a_run_saved_mid_level_resumes_the_same_board() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0009.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 9, 7);
        start_intro(&mut pl, &coven_meta::Save::new(), 9, None); // the combo lesson plants two pieces before the first move
        pl.placed[1] = true; // and a bomb charm was cast
        (pl.rec.opening, pl.rec.charms) = (opening(&level, &pl), pl.placed);
        assert_eq!(pl.rec.opening.len(), 2);
        let (b, h) = (Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w }, pl.game.h);
        for _ in 0..3 {
            let (i, j) = pl.guide.or_else(|| pl.game.bot_move()).unwrap(); // the lesson refuses off-guide swaps (#642)
            swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        }
        pl.game.twirl().unwrap(); // a teacup twirl, as the tap branch records it (use_item needs a window)
        pl.rec.moves.push((6, 0, 0));
        assert_eq!(pl.rec.moves.len(), 4);
        let mut save = coven_meta::Save::new();
        save.run = Some(pl.rec.clone());
        let run = coven_meta::Save::from_json(&save.to_json()).unwrap().run.unwrap();
        let back = Play::resume(&level, &run, &coven_meta::Save::new()).unwrap();
        assert_eq!((&back.game.cells, back.game.moves_left, &back.game.goals, &back.game.frost), (&pl.game.cells, pl.game.moves_left, &pl.game.goals, &pl.game.frost));
        assert_eq!((&back.shown, back.placed, back.touched, &back.rec), (&pl.game.cells, [false, true, false], true, &pl.rec));
        // the gift is saved at Cast, so a kill before the first swap resumes free (#798)
        let mut fresh = Play::new(&level, 9, 7);
        let cast = coven_meta::Save::from_json(&coven_meta::Save { run: Some(cast_run(&mut fresh, &level, true)), ..coven_meta::Save::new() }.to_json()).unwrap().run.unwrap();
        assert!(Play::resume(&level, &cast, &coven_meta::Save::new()).unwrap().rec.gift);
        // the welcome-back gift survives a kill, and its swaps draw nothing
        let free = coven_meta::Run { gift: true, ..run.clone() };
        let back = Play::resume(&level, &free, &coven_meta::Save::new()).unwrap();
        assert!(back.rec.gift && !run.gift);
        let mut bank = coven_meta::MoveBank { moves: 5 };
        draw_swap(&mut bank, back.rec.gift);
        assert_eq!(bank.moves, 5);
        draw_swap(&mut bank, run.gift);
        assert_eq!(bank.moves, 4);
        // a hand-edited run that would hang the deal or draw a missing gem is refused
        for bad in [coven_meta::Run { palette: vec![0, 0, 0], ..run.clone() }, coven_meta::Run { palette: vec![0, 1], ..run.clone() }, coven_meta::Run { opening: vec![(0, 9, 0)], ..run.clone() }] {
            assert!(Play::resume(&level, &bad, &coven_meta::Save::new()).is_none());
        }
        // the level's end drops the run
        let mut back = back;
        back.game.moves_left = 0;
        assert!(pay_end(&mut back, &mut save, 8, 7).is_some() && save.run.is_none());
    }

    #[test]
    fn a_run_resumed_before_its_first_swap_gets_its_lesson_back() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0009.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 9, 7);
        let save = coven_meta::Save::new();
        start_intro(&mut pl, &save, 9, None);
        pl.rec.opening = opening(&level, &pl); // saved at Cast, then the app was killed under the combo card (#730)
        let back = Play::resume(&level, &pl.rec, &save).unwrap();
        assert!(back.intro.is_some() && !back.touched, "the card is back and charms may still join");
        assert_eq!((back.guide, &back.game.cells), (pl.guide, &pl.game.cells));
    }

    #[test]
    fn a_zero_move_resume_of_a_charm_lesson_keeps_its_guide() {
        let level = parse(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../levels/0010.txt")).unwrap()).unwrap();
        let (mut pl, mut sat) = (0..60)
            .find_map(|seed| {
                let mut pl = Play::new(&level, 10, seed);
                pl.charms[1] = true;
                sync_charms(&mut pl, [false, true, false]);
                pl.taught.is_some().then(|| {
                    let mut sat = Satchel::default();
                    sat.unlock(26);
                    (pl, sat)
                })
            })
            .expect("some deal has a bomb lesson");
        let teach = cast_charms(&mut pl, &mut sat, 0.0).unwrap();
        pl.rec.opening = opening(&level, &pl);
        pl.rec.charms = pl.placed;
        let back = Play::resume(&level, &pl.rec, &coven_meta::Save::new()).unwrap();
        assert_eq!((back.guide, back.lesson), (Some(teach.1), Some(1)), "the bomb lesson's guide is back, still due");
    }

    #[test]
    fn a_planted_plain_gem_survives_a_resume_and_a_bad_power_is_refused() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0007.txt")).unwrap()).unwrap();
        let plain = POWERS.len() as u8;
        // the first seed where the star lesson has to plant its shape (a plain gem among the powers)
        let (mut pl, seed) = (0..200)
            .find_map(|seed| {
                let mut pl = Play::new(&level, 7, seed);
                start_intro(&mut pl, &coven_meta::Save::new(), 7, None);
                pl.rec.opening = opening(&level, &pl);
                pl.rec.opening.iter().any(|o| o.2 == plain).then_some((pl, seed))
            })
            .expect("a seed on level 7 plants the star shape");
        let (b, h) = (Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w }, pl.game.h);
        for _ in 0..3 {
            let (i, j) = pl.guide.or_else(|| pl.game.bot_move()).unwrap();
            swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        }
        let mut save = coven_meta::Save::new();
        save.run = Some(pl.rec.clone());
        let run = coven_meta::Save::from_json(&save.to_json()).unwrap().run.unwrap();
        let back = Play::resume(&level, &run, &coven_meta::Save::new()).unwrap_or_else(|| panic!("seed {seed}: the run won't resume"));
        assert_eq!((&back.game.cells, back.game.moves_left, &back.game.goals), (&pl.game.cells, pl.game.moves_left, &pl.game.goals));
        let bad = coven_meta::Run { opening: vec![(0, 1, plain + 1)], ..run };
        assert!(Play::resume(&level, &bad, &coven_meta::Save::new()).is_none(), "power 5 is refused");
    }

    #[test]
    fn an_editor_click_fires_one_pill() {
        use macroquad::prelude::{vec2, Rect};
        let (h, w) = (34.0, 44.0); // the editor's pills, on Row's 0.2h gap and a 1.2h row pitch
        let pills = [Rect::new(0.0, 0.0, w, h), Rect::new(w + 0.2 * h, 0.0, w, h), Rect::new(0.0, 1.2 * h, w, h)];
        for p in [vec2(w + 0.1 * h, 10.0), vec2(w - 1.0, 10.0), vec2(10.0, 1.1 * h), vec2(10.0, h + 1.0)] {
            assert!(pills.iter().filter(|&&r| super::pill_hit(r, p)).count() <= 1, "{p}");
        }
    }

    #[test]
    fn hud_taps_are_dead_and_silent_under_a_popup() {
        use super::{hud_tap, FAKE, TICK};
        use macroquad::prelude::{vec2, Rect};
        FAKE.set(Some(vec2(30.0, 165.0)));
        let moon = Rect::new(0.0, 140.0, 60.0, 60.0);
        assert!(!hud_tap(false, moon));
        assert!(!TICK.get(), "a dead button must not click");
        FAKE.set(None);
    }

    #[test]
    fn the_level_end_runs_once() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut pl = Play::new(&level, 1, 1);
        assert_eq!(end_due(&mut pl), None); // still playing
        pl.game.moves_left = 0;
        assert!(pl.over());
        assert_eq!(end_due(&mut pl), Some(true));
        // a dropped event is re-sent: later frames still say "settled", but only the first pays
        assert_eq!(end_due(&mut pl), Some(false));
        // a display mote (tally false) doesn't hold the end; one that still counts does
        let mote = |tally| jewel::Dust { pos: Vec2::ZERO, vel: Vec2::ZERO, color: WHITE, age: 0.0, goal: Some(0), spin: 0.0, tally };
        for (tally, due) in [(false, Some(true)), (true, None)] {
            let mut pl = Play::new(&level, 1, 1);
            pl.game.moves_left = 0;
            pl.dust = vec![mote(tally)];
            assert_eq!(end_due(&mut pl), due);
        }
    }

    #[test]
    fn a_win_pays_mid_cascade_and_a_loss_pays_once() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut save = coven_meta::Save::new();
        let mut pl = Play::new(&level, 1, 1);
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_none());
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        pl.queue.push_back(Phase::Swap(0, 1)); // the cascade is still animating
        let wins = save.progress.wins;
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_some());
        assert_eq!((save.progress.wins, save.progress.reached), (wins + 1, 1));
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_none(), "only once");
        let mut pl = Play::new(&level, 1, 1);
        pl.game.moves_left = 0;
        pl.placed[0] = true; // a charm was cast before the level
        let (uses, mana) = (save.satchel.uses, save.garden.mana);
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_some());
        assert!(pl.returned && pl.placed == [false; 3], "the charm is handed back");
        assert_eq!(save.satchel.uses.iter().sum::<u32>(), uses.iter().sum::<u32>() + 1, "and the satchel has it again");
        assert_ne!(save.garden.mana, mana, "the loss mana is in the save");
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_none(), "a loss pays once");
    }

    #[test]
    fn a_dead_board_is_a_loss_until_it_is_playable_again() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0001.txt")).unwrap()).unwrap();
        let mut save = coven_meta::Save::new();
        let mut pl = Play::new(&level, 1, 1);
        let (playable, w) = (pl.game.cells.clone(), pl.game.w);
        assert!(pl.game.moves_left > 0 && !pl.over());
        // five colours in a diagonal stripe: no swap makes three
        pl.game.cells.iter_mut().enumerate().filter(|(_, c)| matches!(c, Cell::Gem(_))).for_each(|(i, c)| *c = Cell::Gem(((i % w + i / w * 2) % 5) as u8));
        assert!(pl.game.legal_moves().is_empty());
        assert!(pl.over(), "no legal move ends it");
        let mana = save.garden.mana;
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_some());
        assert_ne!(save.garden.mana, mana);
        pl.game.cells = playable;
        assert!(!pl.over(), "the cache follows the board");
    }

    #[test]
    fn a_long_gap_runs_the_return_check_and_a_short_one_does_not() {
        let (t0, day) = (1_700_000_000, 86_400);
        let mut save = coven_meta::Save::new();
        save.meet(Default::default());
        save.rewards.rng = 7;
        assert!(!save.open(t0));
        assert!(!resume_return(&mut save, t0, t0 + 1), "a slow frame");
        assert!(!resume_return(&mut save, t0, t0 + 10), "away, but not for days");
        assert!(!save.reunion.due);
        assert!(resume_return(&mut save, t0 + 10, t0 + 10 + 4 * day));
        assert!(save.reunion.due);
    }

    #[test]
    fn star_path_pieces_follow_the_outline() {
        let sq = [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)];
        assert!(super::arc_of(&sq, 0.0, 0.0).is_empty());
        assert_eq!(super::arc_of(&sq, 0.0, 2.0), [sq[0], sq[1], sq[2]], "half the length");
        assert_eq!(super::arc_of(&sq, 0.0, 4.0), [sq[0], sq[1], sq[2], sq[3], sq[0]], "all of it, back to the start");
        assert_eq!(super::arc_of(&sq, 3.5, 4.0), [vec2(0.0, 0.5), vec2(0.0, 0.0)], "a tail starts mid-edge");
        // each corner index lands on its corner's middle point: the point of that corner's arc nearest the rectangle corner
        let r = Rect::new(0.0, 0.0, 100.0, 60.0);
        let pts: Vec<Vec2> = std::iter::once(vec2(50.0, 0.0)).chain(super::rrect_points(r, 20.0)).collect();
        for (j, corner) in [vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 60.0), vec2(0.0, 60.0)].into_iter().enumerate() {
            let nearest = (0..pts.len()).min_by(|&a, &b| pts[a].distance(corner).total_cmp(&pts[b].distance(corner))).unwrap();
            assert_eq!(super::corner_mid(j), nearest, "corner {j}");
        }
    }

    #[test]
    fn idle_clock_runs_while_quiet_and_resets_on_any_activity() {
        use super::{hint_after, idle_tick};
        let mut t = 0.0;
        for _ in 0..61 {
            t = idle_tick(t, 0.1, false);
        }
        assert!(t >= hint_after(1));
        assert_eq!(idle_tick(t, 0.1, true), 0.0);
        assert!(idle_tick(0.0, 0.1, false) < hint_after(1));
        assert_eq!((hint_after(5), hint_after(6)), (5.0, 60.0), "level numbers are 1-based; a minute from level 6");
    }

    #[test]
    fn next_slots_are_what_comes_next() {
        use super::{next_slots as n, Screen::*};
        assert_eq!(n(Main, false, 1, 1), [5, 3], "next board track first, then the next home track");
        assert_eq!(n(Main, true, 1, 1), [super::HARD_SLOT, 3]);
        assert_eq!(n(FocusSetup, false, 1, 1), [super::FOCUS_SLOT, 5, 3], "the focus track is ready before the timer starts");
        assert_eq!(n(Win, false, 1, 1), [5, 3], "Win's next level has its track ready");
    }

    #[test]
    fn every_slot_has_a_track_and_a_role() {
        let roles: Vec<usize> = [&[FOCUS_SLOT, HARD_SLOT][..], &HOME_SLOTS, &BOARD_SLOTS].concat();
        let mut sorted = roles.clone();
        sorted.sort();
        assert_eq!(sorted, (0..TRACKS.len()).collect::<Vec<_>>(), "each of the seven tracks has exactly one role");
        assert!(TRACKS.iter().all(|t| t.starts_with(b"OggS")));
    }

    #[test]
    fn music_slot_rotates_home_and_keeps_others_single() {
        let (mut turn, mut bt) = (0, 0);
        let mut m = |f, b, h, p| super::music_slot(f, b, h, p, &mut turn, &mut bt);
        assert_eq!(m(false, false, false, None), 0);
        assert_eq!(m(false, false, false, Some(0)), 0, "keeps what plays");
        assert_eq!(m(false, true, false, Some(0)), 1, "first board is the original");
        assert_eq!(m(false, true, false, Some(1)), 1, "a board track already playing is kept");
        assert_eq!(m(false, true, true, Some(1)), 4, "hard level boards get the boss track");
        assert_eq!(m(false, false, false, Some(4)), 3);
        assert_eq!(m(true, false, false, Some(3)), 2);
        assert_eq!(m(false, true, false, Some(2)), 5, "next normal level takes Marimba 2");
        assert_eq!(m(false, false, false, Some(5)), 0, "home wraps to Title B");
        assert_eq!(m(false, true, false, Some(4)), 6, "then Dreamy Keys 1");
        assert_eq!(m(false, true, false, Some(6)), 6);
        assert_eq!(m(false, true, false, Some(0)), 1, "and wraps");
        assert_eq!(m(false, false, false, None), 3, "and on round the home pair");
        let (mut turn, mut bt) = (0, 0);
        let mut m = |p| super::music_slot(false, true, false, p, &mut turn, &mut bt);
        let mut playing = Some(m(None));
        assert_eq!(playing, Some(1));
        playing.take_if(|p| super::BOARD_SLOTS.contains(p)); // Win -> Next level, as the NewLevel effect does
        assert_eq!(m(playing), 5, "Win then Next takes the next board track");
    }
    use super::*;

    #[test]
    fn a_press_makes_one_click() {
        assert_eq!(press_sounds(true, None), ["ui-tap"]);
        assert_eq!(press_sounds(false, None), [] as [&str; 0]);
        for s in ["ui-back", "popup-open", "popup-close"] {
            assert_eq!(press_sounds(true, Some(s)), [s]);
        }
        assert_eq!(press_sounds(true, Some("level-start")), ["ui-tap", "level-start"]);
    }

    #[test]
    fn charms_go_off_once_and_only_on_a_fresh_board() {
        let mut sat = Satchel::default();
        sat.unlock(26);
        let spend = |sat: &mut Satchel, picked: [bool; 3]| (0..3).filter(|&n| picked[n]).for_each(|n| assert!(sat.spend(CHARMS[n])));
        // fresh board: applied once, one use each
        let mut picks = [true, false, true];
        let got = take_charms(&mut picks, false);
        assert_eq!(got, [true, false, true]);
        spend(&mut sat, got);
        assert_eq!((sat.uses[0], sat.uses[2], sat.uses[4]), (2, 3, 2));
        // LevelStart -> Play again after Pause -> Garden: nothing left to apply
        assert_eq!(take_charms(&mut picks, false), [false; 3]);
        // charms picked on a resumed half-played board: dropped, and cleared
        let mut picks = [true; 3];
        assert_eq!(take_charms(&mut picks, true), [false; 3]);
        assert_eq!(picks, [false; 3]);
        assert_eq!((sat.uses[0], sat.uses[2], sat.uses[4]), (2, 3, 2));
    }

    #[test]
    fn the_charm_hint_shows_once_after_the_item_card() {
        std::env::set_var("SIGILS_STEP", "0.016"); // a fixed clock, so no GL context is needed
        let mut save = coven_meta::Save::default();
        let k = CHARMS.iter().copied().find(|&c| UNLOCK_AT[c] == 10).unwrap();
        assert!(!charm_hint_say(10, &mut save, Vec2::ZERO), "the item card is still due");
        assert_eq!(screens::bubble_line(), None);
        tutorial::seen(&mut save, &tutorial::item(k)); // the card was tapped
        assert!(charm_hint_say(10, &mut save, Vec2::ZERO));
        assert!(save.hints.contains(&format!("charmhint:{k}")));
        assert_eq!(screens::bubble_line().as_deref(), Some(CHARM_HINT));
        screens::hush();
        assert!(!charm_hint_say(10, &mut save, Vec2::ZERO), "a replay doesn't say it again");
        assert_eq!(screens::bubble_line(), None);
        assert!(!charm_hint_say(11, &mut save, Vec2::ZERO), "no charm unlocks at 11");
    }

    /// A level with a charm picked on LevelStart (#428): a fresh board, the satchel unlocked.
    fn picked_board() -> (Play, Satchel) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0010.txt")).unwrap()).unwrap();
        let mut sat = Satchel::default();
        sat.unlock(10);
        (Play::new(&level, 10, 7), sat)
    }

    #[test]
    fn a_picked_charm_keeps_its_cell_from_pick_to_cast_and_unpicking_frees_it() {
        let (mut pl, mut sat) = picked_board();
        let before = pl.game.cells.clone();
        pl.charms[0] = true;
        sync_charms(&mut pl, [false; 3]);
        let (i, was) = pl.charm_at[0].expect("picking chooses a cell");
        assert_eq!(was, before[i]);
        assert!(matches!(pl.shown[i], Cell::Special(..)), "the piece shows on the board at pick");
        let picked = pl.game.cells.clone();
        sync_charms(&mut pl, [false; 3]); // later frames change nothing
        assert_eq!(pl.game.cells, picked);
        cast_charms(&mut pl, &mut sat, 0.0);
        assert_eq!(pl.game.cells, picked, "Cast puts the piece where it was shown");
        assert!(matches!(pl.fx[0].0, effects::Fx::Charm { k: 0, .. }) && pl.fx[0].1 == i);
        // unpick: the gem comes back
        let (mut pl, _) = picked_board();
        pl.charms[0] = true;
        sync_charms(&mut pl, [false; 3]);
        pl.charms[0] = false;
        sync_charms(&mut pl, [false; 3]);
        assert_eq!(pl.game.cells, before);
        assert_eq!(pl.charm_at, [None; 3]);
    }

    #[test]
    fn a_later_charm_that_breaks_the_lesson_swap_drops_the_lesson() {
        let mut broke = false;
        for seed in 0..60 {
            let (mut pl, mut sat) = picked_board();
            pl.game = Play::new(&parse(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../levels/0010.txt")).unwrap()).unwrap(), 10, seed).game;
            pl.charms[1] = true;
            sync_charms(&mut pl, [false, true, false]);
            if pl.taught.is_none() {
                continue; // no bomb lesson on this deal
            }
            pl.guide = pl.taught.map(|t| t.1);
            pl.charms[2] = true;
            sync_charms(&mut pl, [false; 3]);
            if pl.taught.is_none() {
                assert!(pl.guide.is_none(), "the guide goes with the lesson");
                assert_eq!(cast_charms(&mut pl, &mut sat, 0.0), None, "no lesson is taught, so the bomb's stays due");
                broke = true;
                break;
            }
        }
        assert!(broke, "some deal has the star land on a gem the bomb's swap needs");
    }

    #[test]
    fn a_lost_level_returns_its_charm_and_a_won_one_keeps_it_spent() {
        for (won, left) in [(false, 3), (true, 2)] {
            let (mut pl, mut sat) = picked_board();
            pl.charms[0] = true;
            sync_charms(&mut pl, [false; 3]);
            cast_charms(&mut pl, &mut sat, 0.0);
            assert_eq!(sat.uses[CHARMS[0]], 2, "Cast spends it");
            assert_eq!(return_charms(&mut pl, &mut sat, won), !won);
            assert_eq!(sat.uses[CHARMS[0]], left);
            assert!(!return_charms(&mut pl, &mut sat, won), "the payout runs once");
            assert_eq!(sat.uses[CHARMS[0]], left);
        }
    }

    #[test]
    fn restarting_a_board_gives_its_charm_back_once() {
        let (mut pl, mut sat) = picked_board();
        pl.charms[0] = true;
        sync_charms(&mut pl, [false; 3]);
        cast_charms(&mut pl, &mut sat, 0.0);
        assert_eq!(sat.uses[CHARMS[0]], 2);
        assert!(return_charms(&mut pl, &mut sat, false), "Pause, Restart");
        assert_eq!(sat.uses[CHARMS[0]], 3);
        assert!(!return_charms(&mut pl, &mut sat, false), "a second restart of the same board");
        assert_eq!(sat.uses[CHARMS[0]], 3);
    }

    #[test]
    fn a_session_survives_a_clock_set_back_while_closed() {
        use coven_meta::focus::{Phase, Session, DEFAULT_PRESET};
        let t = 1_700_000_000;
        let mut save = coven_meta::Save::new();
        save.focus = Some(Session::start(t, DEFAULT_PRESET));
        save.rewards.last_open = Some(t + 600); // seen 10 minutes in, then killed
        let now = t - 3600; // the clock was set back an hour
        super::launch_shift(&mut save, now);
        let s = save.focus.as_ref().unwrap();
        assert_eq!((s.phase(now), s.active_secs(now)), (Phase::Focusing, 600));
        assert_eq!(s.phase(now + DEFAULT_PRESET.focus_min as u64 * 60 - 600), Phase::OnBreak, "play unlocks when the time is up");
        // 300 s ahead moves start back 300 s; a past last_open leaves it alone
        let mut save = coven_meta::Save::new();
        save.focus = Some(Session::start(t, DEFAULT_PRESET));
        save.rewards.last_open = Some(t + 300);
        super::launch_shift(&mut save, t);
        assert_eq!(save.focus.as_ref().unwrap().start, t - 300);
        save.rewards.last_open = Some(t - 5);
        super::launch_shift(&mut save, t);
        assert_eq!(save.focus.as_ref().unwrap().start, t - 300);
    }

    #[test]
    fn last_open_refreshes_at_60_seconds_not_59() {
        let mut save = coven_meta::Save::new();
        save.rewards.last_open = Some(1000);
        assert!(!super::refresh_last_open(&mut save, 1059));
        assert_eq!(save.rewards.last_open, Some(1000));
        assert!(super::refresh_last_open(&mut save, 1060));
        assert_eq!(save.rewards.last_open, Some(1060));
    }

    #[test]
    fn two_taps_a_moment_apart_after_a_card_closes_leave_you_on_levelstart() {
        let closed = 12.0;
        assert!(cast_lit(closed, closed) < 1.0, "the tap that closed the card");
        assert!(cast_lit(closed + 0.2, closed) < 1.0, "a second tap 0.2 s later");
        assert_eq!(cast_lit(closed + CAST_LOCK + 0.01, closed), 1.0);
        assert_eq!(cast_lit(5.0, -9.0), 1.0, "no card, no lock");
    }

    #[test]
    fn bankempty_only_empties_a_test_bank() {
        let mut save = coven_meta::Save::new();
        save.bank.moves = 7;
        // SIGILS_BANK=yes is not a test run: the real save keeps its moves
        empty_bank_for_bankempty(Screen::BankEmpty, &mut save, false);
        assert_eq!(save.bank.moves, 7);
        empty_bank_for_bankempty(Screen::Main, &mut save, true);
        assert_eq!(save.bank.moves, 7);
        empty_bank_for_bankempty(Screen::BankEmpty, &mut save, true);
        assert_eq!(save.bank.moves, 0);
    }

    #[test]
    fn sigils_end_does_nothing_without_a_test_bank() {
        assert_eq!(end_hook(false, Some("win".into())), None);
        assert_eq!(end_hook(false, Some("lose".into())), None);
        assert_eq!(end_hook(true, Some("win".into())), Some(true));
        assert_eq!(end_hook(true, Some("lose".into())), Some(false));
        assert_eq!(end_hook(true, Some("x".into())), None);
    }

    #[test]
    fn goal_row_lists_every_goal_line_of_every_level() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        for i in 1..=coven_meta::xp::KINGDOM_LEVELS as usize {
            let level = parse(&std::fs::read_to_string(format!("{dir}/{i:04}.txt")).unwrap()).unwrap();
            let pl = Play::new(&level, i, 1);
            let want: Vec<GoalIcon> = level.goals.iter().map(|g| GoalIcon::Gem(g.0)).chain(level.blocker_goals.iter().map(|g| GoalIcon::Blocker(g.0))).collect();
            for start in [true, false] {
                let got: Vec<GoalIcon> = goal_items(&pl, start).into_iter().map(|g| g.0).collect();
                assert_eq!(got, want, "level {i}");
            }
        }
    }

    #[test]
    fn start_labels_name_what_is_left() {
        let label = |i: usize, g: &str| {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
            let level = parse(&std::fs::read_to_string(format!("{dir}/{i:04}.txt")).unwrap()).unwrap();
            let pl = Play::new(&level, i, 1);
            goal_items(&pl, true).into_iter().find(|x| x.0 == GoalIcon::Blocker(g.to_string().leak())).unwrap().1
        };
        assert_eq!(label(17, "frost"), "9");
        assert_eq!(label(64, "brambles"), "clear all");
        assert_eq!(label(31, "seeds"), "2");
        // towers and jars count objects, as the HUD does: level 49's jars, level 100's towers
        assert_eq!(label(49, "jars"), "2");
        assert_eq!(label(100, "towers"), "3");
    }

    #[test]
    fn goal_rows_fit_level_100() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0100.txt")).unwrap()).unwrap();
        let n = goal_items(&Play::new(&level, 100, 1), true).len();
        assert_eq!(n, 6);
        // LevelStart: the last "×n" (from 6 past its centre, ~28 wide in Display 15) stays 16 inside the 390 phone,
        // and each gem (15 round, 12 left of centre) clears its neighbour's "×n"
        let step = fit_step(96.0, n, GOAL_SPAN);
        assert!(step * (n - 1) as f32 / 2.0 + 6.0 + 28.0 <= 195.0 - 16.0);
        assert!(step - 12.0 - 15.0 >= 6.0 + 28.0 - 4.0);
        assert_eq!(fit_step(96.0, 1, GOAL_SPAN), 96.0);
        // Pause/Lose/HUD lines: the review's 414 px Pause line comes down to the 300 px it may use; short lines keep their size
        assert_eq!(414.0 * shrink_to(414.0, 300.0), 300.0);
        assert_eq!(shrink_to(250.0, 300.0), 1.0);
    }

    #[test]
    fn kingdom_levels_matches_the_level_files() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let n = (1..).take_while(|i| std::path::Path::new(&format!("{dir}/{i:04}.txt")).exists()).count();
        assert_eq!(n as u32, coven_meta::xp::KINGDOM_LEVELS, "raise KINGDOM_LEVELS when levels are added");
    }

    #[test]
    fn locked_play_is_silent_and_combos_name_one_clip() {
        let locked = screen::route(Screen::Main, Event::OpenLevel, true, true, false);
        assert!(!screen::moves(Screen::Main, locked.0, None, &locked.1));
        assert!(screen::moves(Screen::Main, Screen::Main, None, &[Effect::NewLevel]));
        // a due BreakOver turns "one more level" back into BreakOver: no move, so no sound
        assert!(!screen::moves(Screen::BreakOver, Screen::LevelStart, Some(Screen::BreakOver), &[]));
        assert_eq!(fire_names(&[(0, Power::Bomb), (1, Power::Bomb)]), ["combo-bomb-bomb"]);
        assert_eq!(fire_names(&[(0, Power::Star)]), ["star-fires"]);
    }

    #[test]
    fn board_keeps_its_margin_and_gap_at_every_aspect() {
        for (sw, sh) in [(432.0, 960.0), (540.0, 960.0), (720.0, 960.0), (390.0, 900.0)] {
            let PlayLayout { hud, board: b, tray } = Board::play(sw, sh, 7, 7);
            let (u, m) = (sw.min(sh * 0.5625) / 540.0, sw.min(sh * 0.5625) / 390.0);
            let pad = 6.0 * u;
            let frame = Rect::new(b.o.x - pad, b.o.y - pad, b.cs * 7.0 + 2.0 * pad, b.cs * 7.0 + 2.0 * pad);
            let sparkle = 0.45 * b.cs;
            assert!(frame.x >= 16.0 * m && frame.x - sparkle >= 0.0 && frame.right() + sparkle <= sw, "{sw}x{sh}: side margin");
            assert!((frame.y - hud.y - 162.6 * m).abs() < 0.1 * m, "{sw}x{sh}: HUD band to board gap");
            assert!(tray.bottom() <= sh - 18.0 * m + 0.01, "{sw}x{sh}: satchel on screen");
            // spare height splits evenly above the HUD and below the satchel (#393)
            assert!((hud.y - (sh - 18.0 * m - tray.bottom())).abs() < 0.01, "{sw}x{sh}: stack centred");
            let deg = |k, n| (socket_angle(k, n).to_degrees() + 360.0) % 360.0;
            assert!((deg(0, 1) - 270.0).abs() < 0.01 && (deg(0, 2) - 0.0).abs() < 0.01 && (deg(0, 4) - 315.0).abs() < 0.01, "1 goal on top, 2 on the flanks, 4 on the diagonals");
            // the spell's goal sockets and their count tags stay clear of the board and on screen, for 1 to 6 goals
            for n in 1..=6 {
                for k in 0..n {
                    let p = socket_at(hud, m, k, n);
                    assert!(p.y + 24.0 * m <= frame.y && p.y - 17.0 * m >= 0.0, "{sw}x{sh}: socket {k} of {n} clear of the board");
                    assert!(p.x - 17.0 * m >= hud.x && p.x + 17.0 * m <= hud.x + 390.0 * m, "{sw}x{sh}: socket {k} of {n} in the band");
                }
            }
            // praise (#95) gets the roomy gap between the board and the satchel's label
            assert!((tray.y - 26.0 * u - frame.bottom() - 4.0 * u) * 0.75 >= 28.0 * u, "{sw}x{sh}: praise room");
        }
    }

    #[test]
    fn save_refuses_a_cut_tower() {
        let mut l = parse("moves 5\ncolors 4\ngoal towers\ngrid\n*TT\n#TT\n").unwrap();
        assert!(checked_text(&l).is_ok());
        l.tiles[1] = '.';
        assert!(checked_text(&l).is_err());
    }
}

/// Whether a SIGILS_DRAG finger is down this frame.
pub(crate) fn drag_held() -> bool {
    HELD.get().is_some()
}
