mod blockers;
mod dev;
mod chibi;
mod effects;
mod frame;
mod gravity;
mod jewel;
mod log;
mod platform;
mod plants;
mod screen;
mod screens;
mod sky;
mod sfx;
mod stage;
mod store;
mod tour;
mod ui;
use dev::{dev, step};
use ui::motion;
use coven_core::{parse, win_rate, Cell, Game, Level, Power, Rng, Step, COLOR_NAMES};
use crate::ui::local::Local;
use coven_meta::satchel::{Satchel, CHARMS, IN_LEVEL, NAMES, UNLOCK_AT};
use coven_meta::records::{self, Records};
use coven_meta::tutorial;
use ui::icon::{self, Gem, Icon, MOON_GLOW};
use ui::state::{Shape, State};
use ui::control::{self, blocked, header, lockets, round_hit, tapped, Charm, CharmKind, Link, Locket, Pill, Plate, RoundButton, Segmented, Tail, TextField, Tile, Toggle};
use jewel::{draw_circle, draw_circle_lines, keys, Dust, Jewels, Pose, GEMS, LIGHT};
use macroquad::audio;
use macroquad::prelude::*;
use screen::{Effect, Event, Screen};
// the page change's drawing: these shadow the prelude's, so a part's arrival applies to everything drawn in it (#357)
use stage::{draw_arc, draw_ellipse, draw_ellipse_lines, draw_line, draw_mesh, draw_poly, draw_poly_lines, draw_rectangle, draw_texture_ex, draw_triangle};
use std::collections::VecDeque;
use ui::text::{measure, text, text_box, text_mid, wrap, Drop, Pen, Style};
use ui::theme::*;
use ui::frame::*;
use ui::goal::*;
// explicit, so it wins over the macroquad prelude's PINK
use ui::theme::PINK;

/// How long Main shows a newly woken thing's line (#1132).
const WAKE_SECS: f64 = 3.0;
const PRAISE: [&str; 5] = ["sweet", "lovely", "wonderful", "magical", "iconic"];

#[derive(Clone)]
enum Phase {
    Swap(usize, usize),
    Bounce(usize, usize),
    /// cleared, power pieces going off, power pieces created, and the wave's cascade step (1 = the move itself)
    Pop(Vec<usize>, Vec<(usize, Power)>, Vec<(usize, Cell)>, u32),
    Fall(Step, gravity::Paths),
    /// The blocker hits of the wave that just popped (its `Step`'s clouds, frost, seeds, ribbons, jars,
    /// stones, brambles, towers and bramble growth).
    Hit(Step),
}
impl Phase {
    fn fall(step: Step, width: usize) -> Self {
        let paths = gravity::paths(&step, width);
        Self::Fall(step, paths)
    }

    fn secs(&self) -> f32 {
        match self {
            Phase::Swap(..) => 0.12,
            Phase::Bounce(..) => 0.24,
            Phase::Pop(..) => 0.42, // wind-up, stretch, flare, pop
            Phase::Fall(..) => gravity::WAVE,
            Phase::Hit(..) => 0.0,
        }
    }
}

/// Local feedback for a rune meeting a wall. A new press can interrupt the recoil.
#[derive(Clone, Copy)]
struct BlockedSwipe {
    cell: usize,
    axis: Vec2,
    elapsed: f32,
}

impl BlockedSwipe {
    const DURATION: f32 = 0.23;
}

/// One wave's pouch gain in a colour, shown when the first of its `motes` lands.
#[derive(Clone)]
struct Due {
    gems: u32,
    step: u32,
    motes: u32,
    shown: bool,
    fin: bool, // a finale clear: it shows at the finale's gem rate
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
    /// Contact time and fall height for the jewel in each cell.
    land: Vec<gravity::Landing>,
    held: f32,
    blocked_swipe: Option<BlockedSwipe>,
    dust: Vec<Dust>,
    /// Motes that have landed per goal (the shown fill eases toward it); `jewel::MOTES_PER_GEM` motes make one jewel.
    arrived_motes: Vec<u32>,
    /// When each goal's socket sealed, for the 0.34 s tick and the end-card hold.
    goal_finished_at: Vec<Option<f32>>,
    shown_fill: Vec<f32>,
    totals: Vec<f32>,
    pulse: Vec<f32>,
    /// The level's mana purse (#1247), banked as each swap's waves are decided. After the win the finale's clears bank into it as they fire.
    purse: coven_meta::garden::Purse,
    /// The mana pouch (#1247): the purse as its dust is shown landing (each Pop credits its wave), and each orb's landing pulse.
    landed: coven_meta::garden::Purse,
    pouch_pulse: [f32; 6],
    /// Each colour's waves whose gain waits on a pouch mote landing (#1247).
    pouch_due: [VecDeque<Due>; 6],
    /// The working colour with the least mana, where cleared rose gems pay (#1610). Garden mana can't change mid-level, so it is read once at the deal.
    low: u8,
    /// A rose gem paid `low` this level and the one-time teaching line has not been said yet.
    wilded: bool,
    /// Seconds the level-end screen has been showing.
    end_t: f32,
    /// Set by the loop each frame: the move bank is empty, so no swaps start.
    frozen: bool,
    /// Set when a swap was legal; the loop takes it and draws a move from the bank.
    swapped: bool,
    /// The win's leftover level moves have gone to the bank.
    credited: bool,
    found_record: Option<usize>,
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
    tower_hits: Vec<(usize, blockers::TowerHit)>,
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
    /// The guide is the practice nudge's (#883): it points, but refuses no swap.
    soft: bool,
    /// The leftover moves when the level was won (#869): the spare sparks the finale throws.
    spare: u32,
    /// Par beaten on this win (#1007): the seed came one tier rarer and Win says so.
    bonus: bool,
    /// When the last gold drained from the HUD orb, for its fizz (#1007).
    par_lost: Option<f32>,
    /// The moves count the HUD drew last frame, so the fizz fires on the drop to par, not on a resume at par.
    hud_left: Option<u32>,
    /// The level is a hard one: a win pays a rarer seed (#885).
    hard: bool,
    /// Seconds into the finale once it has begun (a loss has none).
    finale: Option<f32>,
    /// The finale's own copy of the board (#1138), Some once the finale has begun.
    fin: Option<Finale>,
    /// The colours the finale's sparks aim at, set when the win is paid.
    aim: Vec<u8>,
    sparked: bool,
    /// The finale's speed: 1.0, or the fast-forward a tap set once (#1454) instead of cutting it.
    fast: f32,
    /// Swaps so far that made no goal progress (#883); `u8::MAX` once one did, so the practice nudge never fires.
    dry: u8,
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
/// Stuck (this level was lost last) comes at 20 s, and three par-beaten wins in a row wait 120 s; stuck wins (#1255).
fn hint_after(level_no: usize, p: &coven_meta::xp::Progress) -> f32 {
    if level_no <= 5 {
        5.0
    } else if p.lost == level_no as u32 {
        20.0
    } else if p.par_run >= 3 {
        120.0
    } else {
        60.0
    }
}

/// `Some(first)` on every frame the finished level has settled, `first` true only the once: the log line runs on `first`, but the end event is sent every settled frame, since `Flow::step` drops events while busy.
fn end_due(pl: &mut Play) -> Option<bool> {
    let settled = pl.queue.is_empty() && pl.dust.iter().all(|d| !d.tally) && pl.over() && (pl.sparked || !pl.game.won());
    settled.then(|| !std::mem::replace(&mut pl.ended, true))
}

/// Pays the level's end once, on the frame core decides it, so a restart or a kill mid-cascade can't lose it (#485).
fn pay_end(pl: &mut Play, save: &mut coven_meta::Save, idx: usize, seed: u64) -> Option<(Option<coven_meta::garden::Species>, [u32; 6])> {
    if pl.game.won() && !pl.credited {
        (pl.credited, save.run, pl.spare) = (true, None, pl.game.moves_left);
        pl.bonus = coven_meta::par::beaten(idx + 1, pl.spare);
        let previously_found = save.records.found.len();
        let mut payout = pl.purse;
        pl.aim = save.colours_by_need(); // read before the pay moves it, so the replay aims where the settled run did
        Finale::new(&pl.game, &pl.aim).finish(pl.spare, &mut payout); // the finale's settled run: the animation replays it (#1513)
        let (s, mana) = save.level_won(idx, &payout, seed, pl.spare, pl.hard);
        pl.found_record = save.records.found.get(previously_found).copied();
        return Some((Some(s), mana));
    }
    if pl.over() && !pl.game.won() && !pl.lost_paid {
        (pl.lost_paid, save.run) = (true, None);
        save.progress.lost = idx as u32 + 1;
        return_charms(pl, &mut save.satchel, false); // the charms were spent for nothing: back they come (#437)
        return Some((None, save.garden.lose_purse(&pl.purse)));
    }
    None
}

/// "Start over" from Pause on the gift board is still the gift; any other new board is not (#1010).
/// Only the first: a second would be an endless free retry (#1027).
/// Judged from the landing's effects, not the tap: Flow lands after Pause's exit, frames later.
/// Pause emits NewPlay via Restart only: going home keeps the board, gift or not (#1326).
fn restarts_gift(gift: bool, restarts: u8, from: Screen, effects: &[Effect]) -> bool {
    gift && restarts == 0 && from == Screen::Pause && effects.contains(&Effect::NewPlay)
}

/// A landing that deals a new board keeps the gift only for that first free start over.
fn land_gift(gift: &mut bool, restarts: &mut u8, from: Screen, effects: &[Effect]) {
    if !effects.is_empty() {
        *gift = restarts_gift(*gift, *restarts, from, effects);
        *restarts += *gift as u8;
    }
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

/// Today's pay arm and, once per bonus day, yesterday's numbers (#906): at launch and on every return from the background (#1066).
fn note_day(save: &mut coven_meta::Save, now: u64, test_run: bool, noted_day: &mut u64) {
    let today = coven_meta::bonus::day(now, screens::focus_done::local_offset(now));
    save.set_day(today);
    // the `day` line is due once a bonus day: read the log only when the day has changed since the last look
    if !test_run && std::mem::replace(noted_day, today) != today {
        if let Some(line) = coven_meta::trial::day_line(&log::read_all(&log::path()), today, screens::focus_done::local_offset(now), save.trial.as_ref()) {
            log::log("day", &line);
        }
    }
}

/// A frame that follows a long background gap runs the return check, as at launch (#488). True when it was a return.
fn resume_return(save: &mut coven_meta::Save, last: u64, now: u64) -> bool {
    coven_meta::focus::backgrounded(last, now) && save.open(now, screens::focus_done::local_offset(now))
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
            hint_after: hint_after(level_no, &Default::default()),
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
            land: vec![gravity::Landing::pop(9.0); n],
            held: 0.0,
            blocked_swipe: None,
            dust: Vec::new(),
            arrived_motes: vec![0; g],
            goal_finished_at: Vec::new(),
            shown_fill: vec![0.0; g],
            pulse: vec![0.0; g],
            purse: Default::default(),
            landed: Default::default(),
            pouch_pulse: [0.0; 6],
            pouch_due: Default::default(),
            low: coven_meta::garden::GREEN,
            wilded: false,
            end_t: 0.0,
            frozen: false,
            swapped: false,
            credited: false,
            found_record: None,
            ended: false,
            lost_paid: false,
            dead: Default::default(),
            wait_lift: false,
            fx: Vec::new(),
            tower_hits: Vec::new(),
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
            soft: false,
            spare: 0,
            bonus: false,
            par_lost: None,
            hud_left: None,
            hard: level.hard,
            finale: None,
            fin: None,
            aim: Vec::new(),
            sparked: false,
            fast: 1.0,
            dry: 0,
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
        pl.hint_after = hint_after(r.level + 1, &save.progress);
        let n = pl.game.cells.len() as u32;
        if r.opening.iter().any(|o| o.0 >= n || o.2 as usize > POWERS.len()) || r.moves.iter().any(|m| m.1 >= n || m.2 >= n) {
            return None;
        }
        for &(i, c, p) in &r.opening {
            pl.game.cells[i as usize] = POWERS.get(p as usize).map_or(Cell::Gem(c), |&q| Cell::Special(c, q));
        }
        pl.low = save.lowest_colour();
        let (g, purse, low) = (&mut pl.game, &mut pl.purse, pl.low);
        let done = r.moves.iter().take_while(|&&(k, a, b)| {
            let (a, b) = (a as usize, b as usize);
            let mut board = g.cells.clone();
            if k == 0 || k == 3 {
                board.swap(a, b);
            }
            let steps = match k {
                0 => g.swap(a, b),
                1 => g.pin(a),
                3 => g.fairy_swap(a, b),
                5 => g.shooting_star(a),
                6 => g.twirl(),
                _ => None,
            };
            steps.inspect(|s| bank_steps(purse, board, s, low)).is_some() // what she had matched is back in the purse
        });
        let done = done.count();
        pl.landed = pl.purse;
        pl.rec = coven_meta::Run { moves: r.moves[..done].to_vec(), ..r.clone() };
        pl.shown = pl.game.cells.clone();
        pl.frost = pl.game.frost.clone();
        pl.seeds = pl.game.seeds_collected;
        pl.shown_fill = pl.totals.iter().zip(&pl.game.goals).map(|(t, g)| t - g.1 as f32).collect();
        pl.arrived_motes = pl.shown_fill.iter().map(|&n| n as u32 * jewel::MOTES_PER_GEM).collect();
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
    // a blocker lesson clears one blocker, so the player can repeat it; the greedy bot would wipe several.
    // It and the seed lesson plant their setup on a deal that lacks one (#699)
    let blocker = match pl.intro {
        Some(it) if it.blocker() => pl.game.teach_blocker(),
        Some(it) if it.id == "element:seeds" => pl.game.teach_seed(),
        _ => None,
    };
    // a power lesson swaps to make that very piece (#658); the greedy bot only sometimes does
    let shape = match pl.intro.map(|it| it.id) {
        Some("element:clearer") => Some(Power::Row),
        Some("element:bomb") => Some(Power::Bomb),
        Some("element:star") => Some(Power::Star),
        _ => None,
    };
    let shape = shape.and_then(|p| pl.game.teach_shape(p));
    if shape.is_some() || blocker.is_some() {
        pl.shown = pl.game.cells.clone(); // a planted shape or setup rewrote gems
    }
    (pl.guide, pl.soft) = (combo.or(blocker).or(shape).or_else(|| pl.intro.and_then(|_| pl.game.bot_move())).or(teach), false);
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
const SPELL: (f32, f32, f32) = (195.0, 42.0, 56.0);
/// Angle of goal socket `k` of `n` on the spell's rim: one at the top, two on the flanks, four on the diagonals.
fn socket_angle(k: usize, n: usize) -> f32 {
    let even = n.is_multiple_of(2);
    let n = n.max(1) as f32;
    -TAU / 4.0 + k as f32 * TAU / n + if even { TAU / (2.0 * n) } else { 0.0 }
}
/// In a crowded spell, pull the goals in so the lower count tags clear the mana sockets.
fn goal_radius(n: usize) -> f32 {
    if n >= 5 { 50.0 } else { SPELL.2 }
}

/// Goal socket `k` of `n` on screen, from the layout's HUD origin.
fn socket_at(hud: Vec2, m: f32, k: usize, n: usize) -> Vec2 {
    hud + (vec2(SPELL.0, SPELL.1) + Vec2::from_angle(socket_angle(k, n)) * goal_radius(n)) * m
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
/// Advances the dust and credits what lands: a goal's motes fill its gauge, a pouch mote lights its orb.
fn land_motes(pl: &mut Play, targets: &[Vec2], dt: f32, u: f32) {
    for g in jewel::step_dust(&mut pl.dust, targets, dt, u) {
        if let Some(c) = g.checked_sub(pouch_base(pl)) {
            pouch_mote(pl, c);
        } else if let Some(f) = pl.arrived_motes.get_mut(g) {
            *f += 1; // jewel::MOTES_PER_GEM motes per jewel; a blocker's chip counts from the board, so its dust only lands
            pl.pulse[g] = 1.0;
        }
    }
    // a mote step_dust timed out never reports, so once the board settles show what is still due (as hud's goal_arrived)
    let base = pouch_base(pl);
    if pl.queue.is_empty() && !pl.dust.iter().any(|d| d.tally && d.goal.is_some_and(|g| g >= base)) {
        for c in 0..6 {
            while let Some(d) = pl.pouch_due[c].pop_front() {
                show_due(pl, c, &d);
            }
        }
    }
}
/// Stardust targets in order: the spell's colour and blocker goal sockets, then the six mana crown sockets.
fn gauge_targets(pl: &Play, u: f32) -> Vec<Vec2> {
    let hud = Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).hud;
    let n = pouch_base(pl);
    let m = 540.0 / 390.0 * u;
    (0..n).map(|k| socket_at(hud, m, k, n)).chain((0..6).map(|c| crown_socket(hud, m, c))).collect()
}
/// Index of the first mana crown socket in the stardust targets.
fn pouch_base(pl: &Play) -> usize {
    pl.totals.len() + pl.deal.len()
}
const CROWN_RADIUS: f32 = 96.0;
const CROWN_SOCKET: f32 = 15.0;

fn crown_angle(colour: usize) -> f32 {
    (colour as f32 - 1.0) * TAU / 6.0
}

fn crown_socket(hud: Vec2, m: f32, colour: usize) -> Vec2 {
    hud + (vec2(SPELL.0, SPELL.1) + Vec2::from_angle(crown_angle(colour)) * CROWN_RADIUS) * m
}

/// A cleared gem's mana flies to the pouch, the finale's as any match's (#1513).
fn pouch_dust(pl: &mut Play, at: Vec2, r: f32, c: usize) -> u32 {
    let (to, from) = (wild(c, pl.low), c); // rose's heart flies in rose, to the colour that needs it (#1610)
    if to != from {
        pl.wilded = true;
        pl.fx.push((effects::Fx::Heart { at }, 0, get_time() as f32));
    }
    let target = Some(pouch_base(pl) + to);
    jewel::burst(at, r, GEMS[from], target, &mut pl.dust);
    jewel::MOTES_PER_GEM
}
/// A blocker break's own star dust: it flies to that blocker's goal chip, or just sparkles out when the level has no such goal (#761).
fn break_dust(pl: &mut Play, b: &Board, goal: &str, at: Vec2, color: Color) {
    let to = pl.deal.iter().position(|g| g.0 == goal).map(|k| pl.totals.len() + k);
    let first = pl.dust.len();
    jewel::burst(at, b.cs * 0.34, color, to, &mut pl.dust);
    pl.dust[first..].iter_mut().for_each(|d| d.tally &= pl.fin.is_none()); // a finale clearer's break has nothing left to tally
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
        if goal.is_none() {
            let motes = pouch_dust(pl, at, b.cs * 0.34, c); // a bigger arc for the combo
            if motes > 0 {
                pl.pouch_due[wild(c, pl.low)].push_back(Due { gems: 0, step: 0, motes, shown: true, fin: false }); // decorative combo motes carry no gain
            }
            continue;
        }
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
    /// gap. Leftover height splits evenly above the HUD and below the satchel until the crown needs more headroom.
    fn play(sw: f32, sh: f32, w: usize, h: usize) -> PlayLayout {
        let u = sw.min(sh * 0.5625) / 540.0;
        let m = 540.0 / 390.0 * u;
        let x0 = sw / 2.0 - 270.0 * u;
        let pad = 6.0 * u; // the frame sits this far outside the cells
        let top = 156.0 * u + 34.0 * m + 16.0 * m + pad; // the HUD band, then the gap to the board's frame
        let below = 56.0 * m + 76.0 * u + 18.0 * m; // praise gap, the satchel, the mockup's bottom padding
        let (wf, hf) = (w as f32, h as f32);
        // jewel::frame's corner sparkles reach 0.45 cells past the frame's corners
        // On short screens reserve enough sky for the crown before sizing the board.
        let crown_headroom = (CROWN_RADIUS + 8.0 - SPELL.1) * m;
        let cs = ((540.0 * u - 2.0 * pad - 32.0 * m) / wf).min((540.0 * u - 2.0 * pad) / (wf + 0.9)).min((sh - top - pad - below - crown_headroom) / hf);
        let tray_y = top + cs * hf + pad + 56.0 * m;
        let dy = ((sh - tray_y - 76.0 * u - 18.0 * m) / 2.0).max(crown_headroom);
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

/// The current screen transition (#90): how backdrops fade, and whether taps are held.
static SHOWN: Local<(motion::Shown, bool)> = Local::new((motion::SETTLED, false));
/// A button's tick waits for the end of the frame, so a bigger sound for the same press can replace it (#250).
static TICK: Local<bool> = Local::new(false);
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
/// A full-screen dim layer, faded with the transition and never scaled by it.
fn backdrop(c: Color) {
    crate::ui::text::lint_new_frame(); // what was drawn so far is hidden under it, so the text lint drops it
    push_camera_state();
    set_default_camera();
    // raw: the scrim fades by its own `scrim`, not also by the popup layer's alpha
    stage::draw_rectangle_raw(0.0, 0.0, screen_width(), screen_height(), fade(c, SHOWN.get().0.scrim));
    pop_camera_state();
}
/// Draws what follows in the transition's pose; `unpose` puts the camera back and adds the veil.
fn pose(s: motion::Shown) {
    let (w, h) = (screen_width(), screen_height());
    let z = 2.0 * s.scale;
    set_camera(&Camera2D { target: vec2(w, h) / 2.0, zoom: vec2(z / w, z / h), offset: vec2(0.0, -2.0 * s.rise), ..Default::default() });
}
fn unpose(s: motion::Shown) {
    set_default_camera();
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, fade(NIGHT, s.veil));
}
/// How far down the board `p` is: 0 on the top row, 1 on the bottom (a star seed grows as it falls).
fn fall(b: &Board, p: Vec2, cells: usize) -> f32 {
    let rows = (cells / b.w).max(2) as f32;
    (((p.y - b.o.y) / b.cs - 0.5) / (rows - 1.0)).clamp(0.0, 1.0)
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


/// #883: on a blocker level's first try, three swaps with no goal progress make the guide hand show `fair_move`, once per level ever.
/// Gated on `idx + 1 > reached` (the issue says `>=`, which would also nudge a replay of the level just won).
fn practice_nudge(pl: &mut Play, save: &mut coven_meta::Save, level_no: u32) -> bool {
    let due = pl.dry == 3 && save.tutorial && !pl.deal.is_empty() && level_no > save.progress.reached && !save.practice_nudged.contains(&level_no);
    if due {
        save.practice_nudged.push(level_no);
        (pl.guide, pl.soft) = (pl.game.fair_move(), true);
    }
    due
}

/// #1514: squares are never explained; once ever, on a Chapter 2 level (11-20) with no lesson card, the guide hand shows a swap that makes one.
fn square_guide(pl: &mut Play, save: &mut coven_meta::Save, level_no: u32) -> bool {
    let due = (11..=20).contains(&level_no) && pl.intro.is_none() && pl.guide.is_none() && tutorial::due(save, "hint:squares");
    let Some(swap) = pl.game.teach_square().filter(|_| due) else { return false };
    tutorial::seen(save, "hint:squares");
    (pl.guide, pl.soft) = (Some(swap), true);
    true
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

const SPARK_EVERY: f32 = 0.14; // a steady beat, however many spare moves (#1246)
const SPARK_WINDUP: f32 = 0.25; // the first WINDUP_SPARKS leave slower
const WINDUP_SPARKS: u32 = 3;

/// Seconds after spark number `k` (0-based) before the next: the wind-up, then the beat with +-25% from `u` (0..1).
fn spark_gap(k: u32, u: f32) -> f32 {
    if k < WINDUP_SPARKS { SPARK_WINDUP } else { SPARK_EVERY * (0.75 + 0.5 * u) }
}
const SPARK_FLY: f32 = 0.45; // Fx::Spark's length: the gem turns when the spark lands
const SPARK_HOLD: f32 = 0.35;
const FIRE_EVERY: f32 = 0.22; // clearer to clearer: they overlap their own pops and falls
const FIRE_REST: f32 = 0.5; // the settled board, before the Win card
const FINALE_WAVES: usize = 8; // waves the whole finale may play (every clearer still fires its own)
const CONVERT_MOST: usize = 12;
const FINALE_FAST: f32 = 8.0; // a tapped finale's speed (Molly, 2026-12-17)
const FINALE_TAP: f32 = 0.2; // and the seconds it plays fast before the crossfade: 0.5 s from tap to Win (#1454)
const FINALE_FADE: f32 = 0.3; // the cut to the settled board crossfades this long
const FINALE_MOST: f32 = 6.0; // the finale's longest run before that cut (Molly, 2026-12-17)

/// The finale's own copy of the won board (#1138): sparks turn its gems into clearers, which then go off on it.
/// The real board and save never see its falls; its clears are the leftover moves' pay (#1513).
#[derive(Clone)]
struct Finale {
    game: Game,
    /// Colours the sparks aim at, first choice first (`Save::colours_by_need` at the win); then any plain gem.
    aim: Vec<u8>,
    /// Converted cells in the order they landed, followed through the falls: the clearers still to fire.
    order: Vec<usize>,
    /// Landing time, convertible cell (if any), and whether this spark carries the final burst.
    landing: Vec<(f32, Option<usize>, bool)>,
    launched: u32,
    /// When the next spark leaves (finale second), and the jitter's seeded source.
    next_at: f32,
    rng: Rng,
    fire_at: f32,
    rested: bool,
    /// Waves played so far, against FINALE_WAVES.
    waves: usize,
    /// The finale second it cuts to its settled board: FINALE_MOST, or sooner after a tap.
    cut: f32,
    /// The board as the cut found it and when (wall clock), for the crossfade.
    faded: Option<(Vec<Cell>, f32)>,
}

impl Finale {
    /// Seeded from the run, so each win throws at its own cells, and pay_end's settled copy throws at the same ones.
    fn new(game: &Game, aim: &[u8]) -> Self {
        let seed = game.cleared.iter().fold(u64::from(game.moves_left), |h, &n| h.wrapping_mul(31).wrapping_add(u64::from(n)));
        Self { game: game.clone(), aim: aim.to_vec(), order: Vec::new(), landing: Vec::new(), launched: 0, next_at: 0.0, rng: Rng::new(seed), fire_at: 0.0, rested: false, waves: 0, cut: FINALE_MOST, faded: None }
    }

    /// Sparks that fly: one per spare move up to CONVERT_MOST. Spares past it only show in the last one's burst (#1513 item 7).
    fn sparks(spare: u32) -> u32 {
        spare.min(CONVERT_MOST as u32)
    }

    /// One spark's target: a plain gem of the first `aim` colour the board has, else any plain gem (#1513 item 6),
    /// which becomes a Row or Col clearer, alternating.
    fn launch(&mut self) -> Option<usize> {
        self.launched += 1;
        self.next_at += spark_gap(self.launched - 1, self.rng.below(1000) as f32 / 1000.0);
        let cells = &self.game.cells;
        let plain = |want: Option<u8>| -> Vec<usize> { (0..cells.len()).filter(|&i| matches!(cells[i], Cell::Gem(c) if want.is_none_or(|w| w == c))).collect() };
        let pool = self.aim.iter().map(|&c| plain(Some(c))).chain([plain(None)]).find(|p| !p.is_empty())?;
        let i = pool[self.rng.below(pool.len() as u32) as usize];
        let Cell::Gem(c) = self.game.cells[i] else { return None };
        self.game.cells[i] = Cell::Special(c, if self.order.len().is_multiple_of(2) { Power::Row } else { Power::Col });
        self.order.push(i);
        Some(i)
    }

    /// Sparks may still be thrown, so the clearers wait.
    fn converting(&self, spare: u32) -> bool {
        self.launched < Self::sparks(spare)
    }

    /// The settled run: every spark thrown and every clearer fired at once, their clears banked in `purse`. No spare, no finale.
    fn finish(&mut self, spare: u32, purse: &mut coven_meta::garden::Purse) {
        if spare == 0 {
            return;
        }
        while self.converting(spare) {
            self.launch();
        }
        self.landing.clear();
        while let Some(i) = self.next() {
            self.fire(i, purse);
        }
    }

    /// The next clearer to set off: the landed ones in order, then whatever cascades made, in board order.
    fn next(&mut self) -> Option<usize> {
        if self.waves >= 200 {
            return None; // a backstop the settled run and the shown one share
        }
        while !self.order.is_empty() {
            let i = self.order.remove(0);
            if matches!(self.game.cells[i], Cell::Special(..)) {
                return Some(i);
            }
        }
        self.game.cells.iter().position(|c| matches!(c, Cell::Special(..)))
    }

    /// Sets off the clearer at `i`, banking what it clears in `purse` at the finale's gem rate.
    fn fire(&mut self, i: usize, purse: &mut coven_meta::garden::Purse) -> Vec<Step> {
        let board = self.game.cells.clone();
        let steps = self.game.finale_fire(i, FINALE_WAVES.saturating_sub(self.waves).max(1));
        let mut made = coven_meta::garden::Purse::default();
        bank_steps(&mut made, board, &steps, self.aim.first().copied().unwrap_or(coven_meta::garden::GREEN));
        purse.add_finale(&made); // the finale keeps the old 17 gems a mana (#1611)
        self.waves += steps.len();
        for s in &steps {
            self.order.retain(|o| !s.cleared.contains(o));
            for o in &mut self.order {
                *o = s.falls.iter().find(|f| f.0 == *o).map_or(*o, |f| f.1);
            }
        }
        steps
    }
}

/// How fast the finale plays: 1.0 until a tap, then the speed that tap set.
fn finale_speed(pl: &Play) -> f32 {
    if pl.sparked { 1.0 } else { pl.fast }
}

/// The spare sparks (#869, #1138): the level is won with moves left, so each move throws a spark from the moves orb at a
/// plain gem of a copy of the board, which turns into a clearer. Then the clearers go off FIRE_EVERY apart, cascades and
/// all, without waiting for the board to settle. A tap fast-forwards it (`finale_speed`); the cut (FINALE_MOST, or soon
/// after a tap) crossfades to the settled board. pay_end paid the settled run; this replays it, banking each clear into
/// `pl.purse` as it fires, so the purse ends at what was paid (#1513). `orb` and `now` come from the caller, so a test can drive it.
fn spare_sparks(pl: &mut Play, orb: Vec2, now: f32, dt: f32, tap: bool) {
    if !pl.game.won() || !pl.credited || pl.sparked {
        return;
    }
    if pl.spare == 0 {
        pl.sparked = true;
        return;
    }
    if pl.finale.is_none() && !pl.queue.is_empty() {
        return; // the winning swap's cascade is still playing
    }
    let t = pl.finale.map_or(0.0, |t| t + dt);
    pl.finale = Some(t);
    let base = pouch_base(pl);
    let f = pl.fin.get_or_insert_with(|| Finale::new(&pl.game, &pl.aim));
    if tap && pl.fast == 1.0 {
        // set once, so it cannot decay; the cut comes FINALE_TAP seconds on
        pl.fast = FINALE_FAST;
        f.cut = f.cut.min(t + FINALE_TAP * FINALE_FAST);
        for fx in pl.fx.iter_mut().filter(|fx| matches!(fx.0, effects::Fx::Spark { .. })) {
            fx.2 = now - SPARK_FLY + (SPARK_FLY - (now - fx.2)) / FINALE_FAST; // a spark in flight lands on the new clock
        }
    }
    if motion::reduced() || (t >= f.cut && !f.rested) {
        f.finish(pl.spare, &mut pl.purse);
        pl.landed = pl.purse;
        for due in &mut pl.pouch_due {
            due.clear();
        }
        for mote in &mut pl.dust {
            mote.tally &= mote.goal.is_none_or(|g| g < base);
        }
        f.faded = Some((std::mem::replace(&mut pl.shown, f.game.cells.clone()), now));
        (pl.t, pl.game.moves_left) = (0.0, 0);
        pl.queue.clear();
        if motion::reduced() {
            pl.sparked = true;
            return;
        }
        (f.rested, f.fire_at) = (true, t + FIRE_REST.max(FINALE_FADE * pl.fast)); // the settled board rests through the crossfade
    }
    while f.converting(pl.spare) && t >= f.next_at {
        let cell = f.launch();
        f.landing.push((t + SPARK_FLY, cell, !f.converting(pl.spare)));
        if let Some(i) = cell {
            let burst = if f.converting(pl.spare) { 0 } else { pl.spare - Finale::sparks(pl.spare) };
            // a fast-forward's spark leaves part-flown, so it lands as its gem turns
            pl.fx.push((effects::Fx::Spark { from: orb, burst }, i, now - SPARK_FLY * (1.0 - 1.0 / pl.fast)));
        }
        // the orb counts down per spark; the burst's spares leave with the last one
        pl.game.moves_left = if f.converting(pl.spare) { pl.spare - f.launched } else { 0 };
        f.fire_at = t + SPARK_FLY + SPARK_HOLD;
    }
    let (due, flying): (Vec<_>, Vec<_>) = f.landing.drain(..).partition(|l| l.0 <= t);
    f.landing = flying;
    for (_, cell, last) in due {
        match cell {
            _ if last => pl.shown.clone_from(&f.game.cells), // the burst's clearers turn with the last spark
            Some(i) => pl.shown[i] = f.game.cells[i],
            None => {}
        }
    }
    if f.converting(pl.spare) {
        return;
    }
    let mut fired = Vec::new();
    while t >= f.fire_at {
        // a fast frame fires every clearer that came due in it, keeping the beat
        let Some(i) = f.next() else { break };
        fired.push(f.fire(i, &mut pl.purse));
        f.fire_at += FIRE_EVERY;
    }
    if fired.is_empty() && t >= f.fire_at && f.landing.is_empty() && pl.queue.is_empty() {
        if !std::mem::replace(&mut f.rested, true) {
            f.fire_at = t + FIRE_REST;
        } else {
            pl.sparked = true;
        }
    }
    for steps in fired {
        pl.wave = 0;
        queue_steps(pl, steps);
    }
}

/// Plays `left` seconds of the queue's front phase. Once it is done it is popped and returned, and a fast-forward
/// carries the rest of the frame in `left` into the next phase (#1454); step_play and the finale tests share this.
fn queue_tick(pl: &mut Play, left: &mut f32, speed: f32) -> Option<Phase> {
    let secs = pl.queue.front()?.secs();
    pl.t += std::mem::take(left);
    if pl.t < secs {
        return None;
    }
    if speed > 1.0 {
        *left = pl.t - secs;
    }
    pl.t = 0.0;
    pl.queue.pop_front()
}

/// A queue phase done: its pieces land, pop, fall or break on the shown board, and a settled queue picks up the truth.
fn land_phase(pl: &mut Play, b: &Board, phase: Phase, now: f32, u: f32) {
    match phase {
        Phase::Swap(a, bb) => {
            pl.wave = 0;
            pl.shown.swap(a, bb);
            pl.ids.swap(a, bb);
            pl.land.swap(a, bb);
            platform::buzz(pl.buzz, platform::Buzz::Swap); // as the pieces land
        }
        Phase::Pop(cleared, fired, created, step) => {
            pop_sounds(pl.wave, &created);
            pl.wave += 1;
            let gain = wave_gain(pl, &cleared);
            let mut sent = [0; 6]; // the pouch motes this wave sends, per colour
            for &(i, _) in &fired {
                let c = pl.shown[i].color().map_or(star_colour(&pl.rec.palette, i), usize::from); // a star has no colour
                for _ in 0..3 {
                    sent[wild(c, pl.low)] += pouch_dust(pl, b.center(i), b.cs * 0.5, c); // a fountain
                }
            }
            for &i in &cleared {
                if let Some(c) = pl.shown[i].color() {
                    // a goal colour's dust flies to its gauge (only as much as it still needs)
                    let goal = pl.game.goals.iter().position(|g| g.0 == c).filter(|_| pl.fin.is_none()).filter(|&k| { // the finale's dust only shows
                        let sent = pl.arrived_motes[k] + pl.dust.iter().filter(|d| d.goal == Some(k) && d.tally).count() as u32;
                        sent < pl.totals[k] as u32 * jewel::MOTES_PER_GEM
                    });
                    if goal.is_none() {
                        sent[wild(c as usize, pl.low)] += pouch_dust(pl, b.center(i), b.cs * 0.34, c as usize); // not a goal's need: the pouch
                    } else {
                        let first = pl.dust.len();
                        jewel::burst(b.center(i), b.cs * 0.34, GEMS[c as usize], goal, &mut pl.dust);
                        pl.dust[first..].iter_mut().for_each(|d| d.tally &= pl.fin.is_none());
                    }
                }
                pl.shown[i] = Cell::Empty;
            }
            land_wave(pl, gain, sent, step);
            for (i, cell) in created {
                pl.shown[i] = cell;
                pl.land[i] = gravity::Landing::pop(0.0);
            }
        }
        Phase::Fall(s, paths) => {
            sfx::play("land"); // encoded quiet (-14 dB): it plays every wave
            pl.ids = fall_ids(&pl.ids, &s, pl.next_id);
            pl.next_id += s.spawned.len() as u32;
            for i in s.falls.iter().map(|f| f.1).chain(s.spawned.iter().copied()) {
                pl.land[i] = if paths.shuffle { gravity::Landing::pop(0.0) } else { gravity::Landing::on_contact(-paths.offsets[i].y, gravity::WAVE) };
            }
            pl.shown = s.after;
        }
        Phase::Bounce(..) => platform::buzz(pl.buzz, platform::Buzz::Invalid), // second tick, as it lands back
        Phase::Hit(Step { cleared, clouds, frost, seeds, ribbons, jars, stones, brambles, towers, grew, .. }) => {
            for (i, fx) in stones.into_iter().map(|i| (i, effects::Fx::Stone)).chain(brambles.into_iter().map(|i| (i, effects::Fx::Bramble))) {
                pl.shown[i] = Cell::Empty;
                pl.fx.push((fx, i, now));
                break_dust(pl, b, if matches!(fx, effects::Fx::Stone) { "stones" } else { "brambles" }, b.center(i), blockers::HEX);
            }
            for (i, left) in towers {
                for (k, j) in [i, i + 1, i + b.w, i + b.w + 1].into_iter().enumerate() {
                    pl.shown[j] = if left > 0 { Cell::Tower(left, k as u8) } else { Cell::Empty };
                }
                pl.tower_hits.retain(|(at, _)| *at != i);
                if left > 0 {
                    let center = b.center(i) + Vec2::splat(b.cs * 0.5);
                    let source = cleared.iter().map(|&j| (b.center(j) - center) / b.cs)
                        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap_or(Vec2::ZERO);
                    pl.tower_hits.push((i, blockers::TowerHit { at: now, source }));
                } else {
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
                pl.seeds += pl.fin.is_none() as u32; // the finale's falls are not the level's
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
        let truth = pl.fin.as_ref().map_or(&pl.game.cells, |f| &f.game.cells).clone(); // the finale plays on its own copy
        if pl.shown != truth {
            sfx::play("reshuffle"); // the board settled into something new: core re-dealt a dead board
        }
        pl.shown = truth; // picks up a re-deal
    }
}

/// `teach`: the tutorial is on, so arming an item says what it does.
fn step_play(pl: &mut Play, b: &Board, h: usize, u: f32, satchel: &Satchel, teach: bool) {
    let dt = get_frame_time();
    let now = get_time() as f32;
    pl.tower_hits.retain(|(_, hit)| now - hit.at < blockers::TowerHit::SECS);
    pl.fx.retain(|&(fx, _, t0)| now - t0 < fx.secs());
    pl.pulsing.retain(|id| pl.ids.contains(id)); // a charm piece pulses until it is matched away
    pl.land.iter_mut().for_each(|l| l.age += dt);
    pl.pulse.iter_mut().for_each(|p| *p = (*p - dt * 3.0).max(0.0));
    if let Some(bump) = &mut pl.blocked_swipe {
        bump.elapsed += dt;
        if bump.elapsed >= BlockedSwipe::DURATION {
            pl.blocked_swipe = None;
        }
    }
    pl.held = if pl.press.is_some() { pl.held + dt } else { 0.0 };
    // the idle hint (follows the tutorial switch): any touch, swap, item or settling board resets it
    let busy = !teach || !pl.queue.is_empty() || pl.press.is_some() || pl.armed.is_some() || pl.guide.is_some() || pl.over() || pl.frozen || is_mouse_button_down(MouseButton::Left);
    pl.idle = idle_tick(pl.idle, dt, busy);
    if pl.idle < pl.hint_after {
        pl.hint = None;
    } else if pl.hint.is_none() {
        // fair_move simulates every legal swap; this arm runs once per idle spell (the hint stays Some until a reset)
        pl.hint = pl.game.fair_move().or_else(|| pl.game.legal_moves().first().copied());
    }
    let targets = gauge_targets(pl, u);
    land_motes(pl, &targets, dt, u);
    for (k, &motes) in pl.arrived_motes.iter().enumerate() {
        let arrived = motes as f32 / jewel::MOTES_PER_GEM as f32;
        pl.shown_fill[k] += (arrived - pl.shown_fill[k]) * (dt * 10.0).min(1.0);
    }
    pl.shake *= (1.0 - dt * 12.0).max(0.0);
    if pl.stop > 0.0 {
        pl.stop -= dt;
        return;
    }
    let orb = Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).hud + vec2(SPELL.0, SPELL.1) * 540.0 / 390.0 * u;
    let speed = finale_speed(pl);
    let fdt = dt * speed; // the finale and the cascades it queues; the rest of the screen keeps real time
    spare_sparks(pl, orb, now, fdt, is_mouse_button_pressed(MouseButton::Left) || FAKE.get().is_some() || TOUCHED.get());
    let (mut left, queued) = (fdt, !pl.queue.is_empty());
    while let Some(phase) = pl.queue.front() {
        // impact: the moment a Pop's beams reach full length (`reach` in screens::board::draw)
        if let Phase::Pop(cleared, fired, ..) = phase {
            let hit = 0.4 * phase.secs();
            if pl.t < hit && pl.t + left >= hit {
                let blast = !fired.is_empty();
                fire_names(fired).into_iter().for_each(sfx::play); // with the shake and buzz, not after the hit-stop
                if blast {
                    pl.stop = if speed > 1.0 { 0.0 } else { 0.06 }; // a fast-forward has no still frames
                    pl.shake = (2.0 + cleared.len() as f32 * 0.15).min(7.0) * u;
                }
                platform::buzz(pl.buzz, if blast { platform::Buzz::Blast } else { platform::Buzz::Fire });
            }
        }
        if let (Phase::Fall(s, _), 0.0) = (phase, pl.t) {
            s.spawned.iter().for_each(|&i| pl.dropped[i % b.w] = now); // the column's moon glints as it drops a rune in
        }
        // a dead board reshuffles: twirl's swirl, a word from Bumbleina and the sound, once as the shuffle begins
        if matches!(phase, Phase::Fall(s, _) if s.reshuffled) && pl.t == 0.0 {
            let (width, mid) = (b.cs * b.w as f32, b.o + vec2(b.cs * b.w as f32, b.cs * pl.game.h as f32) / 2.0);
            pl.fx.push((effects::Fx::Twirl { board: Rect::new(b.o.x, b.o.y, width, b.cs * pl.game.h as f32) }, 0, get_time() as f32));
            screens::toast("reshuffle!", mid);
            sfx::play("reshuffle");
        }
        if let Some(phase) = queue_tick(pl, &mut left, speed) {
            land_phase(pl, b, phase, now, u);
        }
        if left <= 0.0 {
            break;
        }
    }
    if queued {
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
    let shown = pockets(satchel);
    for (s, &k) in shown.iter().enumerate().filter(|_| !covered) {
        let r = round_hit(slot(tray, s, shown.len()), 30.0 * u);
        let card = format!("{}: {} ✨", NAMES[k], coven_meta::satchel::EFFECTS[k]);
        if satchel.uses[k] == 0 {
            let why = screens::level_start::used_up(k);
            if control::tap_or_hold(r, Some(why), Some(&card)).blocked {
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
        pl.blocked_swipe = None;
        pl.press = b.at(m, h).map(|i| (i, m));
        // moon pin, shooting star and teacup twirl go off on the tap itself
        if let (Some(k @ (1 | 5 | 6)), Some((i, _))) = (pl.armed, pl.press) {
            control::claim_press();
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
    let axis = if d.x.abs() > d.y.abs() { ivec2(d.x.signum() as i32, 0) } else { ivec2(0, d.y.signum() as i32) };
    let target = ivec2((i % b.w) as i32, (i / b.w) as i32) + axis;
    let inside = target.x >= 0 && target.x < b.w as i32 && target.y >= 0 && target.y < h as i32;
    let neighbour = inside.then(|| target.y as usize * b.w + target.x as usize);
    if pl.shown[i].is_piece() && neighbour.is_none_or(|j| pl.shown[j].is_fixed()) {
        pl.blocked_swipe = Some(BlockedSwipe { cell: i, axis: axis.as_vec2(), elapsed: 0.0 });
    }
    let Some(j) = neighbour else { return };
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
    let off_guide = !pl.soft && pl.guide.is_some_and(|(a, c)| (a, c) != (i, j) && (c, a) != (i, j));
    let before = pl.game.cleared;
    let left = pl.game.goal_left();
    let mut swapped = pl.game.cells.clone();
    swapped.swap(i, j);
    match if off_guide { None } else { pl.game.swap(i, j) } {
        Some(steps) => {
            pl.rec.moves.push((0, i as u32, j as u32));
            pl.guide = None;
            let progress = pl.game.goal_left() < left;
            pl.dry = if progress { u8::MAX } else { pl.dry.saturating_add(1) };
            log::log("swap", &format!("i={i} j={j} cascades={}", steps.len()));
            (pl.swapped, pl.touched) = (true, true);
            pl.praise = coven_core::praise(&steps).map(|k| (PRAISE[k], 1.0));
            pl.chain_cleared = std::array::from_fn(|c| pl.game.cleared[c].saturating_sub(before[c]));
            if pl.game.moves_left == 5 {
                sfx::play("last-moves");
            }
            pl.queue.push_back(Phase::Swap(i, j));
            bank_steps(&mut pl.purse, swapped, &steps, pl.low);
            for (k, s) in steps.into_iter().enumerate() {
                if !s.cleared.is_empty() {
                    pl.queue.push_back(Phase::Pop(s.cleared.clone(), s.fired.clone(), s.created.clone(), k as u32 + 1));
                }
                pl.queue.push_back(Phase::Hit(s.clone()));
                pl.queue.push_back(Phase::fall(s, pl.game.w));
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
    let mut board = pl.shown.clone();
    if let Some(&Phase::Swap(a, b)) = pl.queue.back() {
        board.swap(a, b); // the fairy's swap: its first wave clears the swapped cells
    }
    bank_steps(&mut pl.purse, board, &steps, pl.low);
    queue_steps(pl, steps);
}

/// Banks a move's waves in the purse as the core decides them (the win pays on that frame, #485): each cleared gem at its
/// cascade step (a power's popped gems pay as any gems; the power itself pays nothing, #1247). `board` is the board the first wave cleared.
/// A cleared rose gem is wild: it pays the colour `low` instead (#1610).
fn bank_steps(purse: &mut coven_meta::garden::Purse, mut board: Vec<Cell>, steps: &[Step], low: u8) {
    for (k, s) in steps.iter().enumerate() {
        s.cleared.iter().filter_map(|&i| board[i].color()).for_each(|c| purse.add_gems(wild(c as usize, low) as u8, 1, k as u32 + 1));
        board.clone_from(&s.after);
    }
}

/// The pouch colour a cleared gem of colour `c` pays: rose is wild and pays `low` (#1610).
fn wild(c: usize, low: u8) -> usize {
    if c == coven_meta::garden::ROSE as usize { low as usize } else { c }
}

/// A fired star has no colour: its cell picks one of the level's own.
fn star_colour(palette: &[u8], i: usize) -> usize {
    palette[i % palette.len()] as usize
}

/// The gems a wave adds to the pouch per colour: read before its cells empty.
fn wave_gain(pl: &Play, cleared: &[usize]) -> [u32; 6] {
    let mut gain = [0; 6];
    cleared.iter().filter_map(|&i| pl.shown[i].color()).for_each(|c| gain[wild(c as usize, pl.low) % 6] += 1);
    gain
}

/// A wave popped (#1247): each colour's gain waits for the first of the `sent` pouch motes to land, weighted at cascade
/// `step` as `bank_steps` banked it; a colour that sends none (all to goals) shows at the pop.
fn land_wave(pl: &mut Play, gain: [u32; 6], sent: [u32; 6], step: u32) {
    let fin = pl.fin.is_some();
    for (c, &gems) in gain.iter().enumerate() {
        if sent[c] > 0 {
            pl.pouch_due[c].push_back(Due { gems, step, motes: sent[c], shown: false, fin });
        } else {
            show_gems(pl, c, gems, step, fin);
        }
    }
}

/// Adds `gems` of colour `c` to the shown pouch as `bank_steps` and `Finale::fire` bank them: a finale clear at its own rate.
fn show_gems(pl: &mut Play, c: usize, gems: u32, step: u32, fin: bool) {
    if fin {
        let mut made = coven_meta::garden::Purse::default();
        made.add_gems(c as u8, gems, step);
        pl.landed.add_finale(&made);
    } else {
        pl.landed.add_gems(c as u8, gems, step);
    }
}

/// A whole mana landing lights the rune once.
fn crown_pulses(pulses: &mut [f32; 6], before: [u32; 6], after: [u32; 6], dt: f32) {
    for (c, pulse) in pulses.iter_mut().enumerate() {
        *pulse = if after[c] > before[c] { 1.0 } else { (*pulse - dt * 3.0).max(0.0) };
    }
}

/// The first mote of a wave shows that wave's gain.
fn pouch_mote(pl: &mut Play, c: usize) {
    if let Some(mut d) = pl.pouch_due[c].pop_front() {
        show_due(pl, c, &d);
        d.shown = true;
        d.motes -= 1;
        if d.motes > 0 {
            pl.pouch_due[c].push_front(d);
        }
    }
}

/// Adds a wave's colour-`c` gain to the shown pouch, unless a mote already showed it.
fn show_due(pl: &mut Play, c: usize, d: &Due) {
    if !d.shown {
        show_gems(pl, c, d.gems, d.step, d.fin);
    }
}

/// The waves of an item's or a finale clearer's cascade, as phases.
fn queue_steps(pl: &mut Play, steps: Vec<Step>) {
    for (k, s) in steps.into_iter().enumerate() {
        if !s.cleared.is_empty() {
            pl.queue.push_back(Phase::Pop(s.cleared.clone(), s.fired.clone(), s.created.clone(), k as u32 + 1));
        }
        pl.queue.push_back(Phase::Hit(s.clone()));
        pl.queue.push_back(Phase::fall(s, pl.game.w));
    }
}

/// The in-level items she has unlocked, in tray order: only these are drawn or tappable (#1136).
pub(crate) fn pockets(satchel: &Satchel) -> Vec<usize> {
    IN_LEVEL.iter().copied().filter(|&k| satchel.unlocked[k]).collect()
}

/// Centre of satchel pocket `s` of the `n` shown, centred in the tray (a quarter of its width apart): the pouch hangs 8 mockup px below the tray's middle.
pub(crate) fn slot(tray: Rect, s: usize, n: usize) -> Vec2 {
    let m = tray.w / 380.0 * 540.0 / 390.0; // the tray is 380u wide
    vec2(tray.center().x + tray.w * (s as f32 - (n as f32 - 1.0) / 2.0) / 4.0, tray.center().y + 8.0 * m)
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

const CHARM_HINT: &str = "your new charm! tap it to take it into this challenge ✨";

/// The hint's say-once half (no drawing): not while the charm's `item:<k>` card is still due, nor once seen.
fn charm_hint_say(level: u32, save: &mut coven_meta::Save, at: Vec2) -> bool {
    let Some(&k) = CHARMS.iter().find(|&&c| UNLOCK_AT[c] == level) else { return false };
    !tutorial::due(save, &tutorial::item(k)) && screens::hint_once(save, &format!("charmhint:{k}"), CHARM_HINT, at)
}

use std::f32::consts::TAU;


fn conf() -> Conf {
    // a SIGILS_FRAMES run turns vsync off, so a frame's time is what it costs, not the wait for the display; a SIGILS_STEP run too, since a hidden window gets few vsyncs
    // Android sleeps the loop until a frame is asked for, so a backgrounded game idles at 0% CPU (#997)
    let platform = miniquad::conf::Platform { swap_interval: (dev().frames.is_some() || step().is_some()).then_some(0), blocking_event_loop: cfg!(target_os = "android"), ..Default::default() };
    Conf { window_title: "Starshine Sigils".into(), window_width: 540, window_height: 960, high_dpi: true, sample_count: 4, platform, ..Default::default() }
}

fn dealt(l: &Level, n: usize, seed: u64, save: &coven_meta::Save) -> Play {
    Play { hint_after: hint_after(n, &save.progress), low: save.lowest_colour(), ..Play::dealt(l, n, seed, coven_meta::caves::palette(n - 1, l.colors, l.needs(4), save.caves_awake())) }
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
    log::log_exits(&platform::new_exits());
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
    let mut seed = if step().is_some() { dev().deal.clone().and_then(|n| n.parse().ok()).unwrap_or(1) } else { (miniquad::date::now() * 1000.0) as u64 }; // a SIGILS_STEP run deals the same board (SIGILS_DEAL=n picks which)
    let (store, mut save) = store::Store::open();
    // the debug blocks below change the save, so they only run on a memory-only SIGILS_BANK save
    let test_run = store::test_bank().is_some();
    let (mut idx, mut rate, mut save_err) = (save.progress.start(levels.len()), None, None);
    let mut pl = dealt(&levels[idx], idx + 1, seed, &save);
    if let Some(n) = dev::pick_level(levels.len(), test_run) {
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
    dev::away(&mut save, clock.now, test_run);
    // a clock set back while the app was killed: last_open is the last wall time seen, so shift the session back against it (#507)
    launch_shift(&mut save, clock.now);
    let was_open = save.rewards.last_open; // before open moves it
    save.open(clock.now, screens::focus_done::local_offset(clock.now)); // seeds the roll, flags a return (and its reunion) after 3+ days away
    // the hidden pay-rate trial (#906): today's arm, and yesterday's numbers once per bonus day, kept out of desktop test runs
    let mut noted_day = 0;
    note_day(&mut save, clock.now, test_run, &mut noted_day);
    if let (Some(t), true) = (was_open, save.focus.as_ref().is_some_and(|s| s.ended.is_none())) {
        clock.resume_from(t); // the dead process's gap gets close_away + the screen log (#1022)
    }
    clock.tick(&mut save, false, true);
    let settled = screens::focus_done::settle(&mut save, clock.now);
    store.write(&save); // pay what the clock says since the last run (touch always changes the save)
    let mut from: Vec<Screen> = vec![]; // the screens that opened this one, nearest last (a place, Pause, BankEmpty), so closing returns there
    let mut fresh: Option<(coven_meta::wake::Wake, f64)> = None; // the wake this visit introduced (#1132) and when; Main shows its line for WAKE_SECS
    let mut nudge = false; // the stop nudge (#107) is up over Win or OutOfMoves
    let mut access = screens::focus_setup::Access::new();
    let mut recent = Vec::new(); // apps recently in front, read when the block-list opens
    let mut labels = std::collections::HashMap::new(); // their names, read with them
    let mut bell = screens::focus_setup::Access::new();
    // SIGILS_SCREEN opens on a screen (dev.rs); a real launch opens where she left off
    let first = match screen::first(store.unreadable, save.bumbleina.is_some(), save.gifted, save.loop_pending, save.focus.as_ref().map(|s| s.phase(clock.now)), save.roll_due()) {
        _ if !store.unreadable && screens::focus_setup::waiting_is_fresh(&mut save, coven_meta::bonus::day(clock.now, screens::focus_done::local_offset(clock.now))) => Screen::FocusSetup,
        Screen::Main if resumed => Screen::Pause, // a moment over the board before it plays on
        first => first,
    };
    let mut mode = dev::pick_mode(test_run, first);
    dev::end_board(&mut pl, &mut mode, test_run);
    dev::empty_bank_for_bankempty(mode, &mut save, test_run);
    // screen-local picks: the focus dial (minutes, finger on it), the herbarium [tab, row], and Bumbleina (Create's draft while it's open)
    let mut face_down = platform::FaceDown::default();
    let (mut touch0, mut drifted, mut missed_logged) = (None::<Vec2>, false, false); // a touch that drifts is a scroll, not fabric (#1030)
    let (mut focus_pick, mut herb) = (screens::focus_setup::FocusPick::from_save(&save), [dev().herb.as_deref().and_then(|v| v.parse().ok()).unwrap_or(0), 0]);
    let mut garden_since = 0; // when the Garden last opened, for the time to the next FocusSetup
    let mut gift_preview = screens::feed::parcel::Preview::from_env();
    let mut barn = screens::barn::BarnUi::default();
    let mut barn_home = screens::barn::homecoming::Homecoming::new();
    // the Feed screen's pick (FeedPick)
    let mut feed_pick = screens::feed::FeedPick::default();
    let mut kitchen = screens::kitchen::KitchenUi::default();
    let mut garden = screens::garden::GardenUi::default();
    let mut caves = screens::caves::CavesUi::default();
    let mut moth = screens::moth::MothUi::default();
    let mut life = log::Life::new(settled);
        let mut gift_restarts = 0u8; // free "start over"s this gift has used
    let mut gift = pl.rec.gift; // (a resumed run keeps it) that level is the break's welcome-back spell: free, no move drawn from the bank (#301)
    let mut me = save.bumbleina.clone().unwrap_or_default();
    dev::tweak_me(&mut me, &mut save, test_run);
    // the daily questions and Bumbleina's lines; a bad line stops the build's first run, naming the line
    let lines = coven_meta::journal::Lines::parse(include_str!("../../assets/bumbleina.txt")).unwrap_or_else(|e| panic!("assets/bumbleina.txt {e}"));
    let art = std::thread::spawn(|| plants::decode_all(&screens::SCENE_PNG)); // the scenes decode beside the plants
    let her = chibi::Art::worn(&me);
    let sprites = std::thread::spawn(move || chibi::decode(her)); // and her sprites (#779)
    let plants = plants::Plants::new();
    let crystals = plants::Plants::crystals();
    let mushrooms = plants::Plants::mushrooms();
    let art = art.join().expect("art decode");
    screens::set_scenes(&art);
    chibi::warm(her, sprites.join().expect("sprite decode"));
    // what the last level paid into the garden
    let mut paid: (Option<coven_meta::garden::Species>, [u32; 6]) = (None, [0; 6]);
    let shift = dev().day.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run).unwrap_or(0);
    let today = |now: u64| coven_meta::today::day(now, screens::focus_done::local_offset(now)) + shift;
    let test_seed = dev::seed_save(&mut save, test_run, clock.now, &lines, &today, &mut kitchen, &mut garden, &mut caves, &mut barn);
    let stay_awake = test_run && dev().r#break.as_deref() == Some("cue");
    // desktop testing: K (or SIGILS_PLANTS=1|2|3|4) previews every plant, then every crystal, then every mushroom, in their three stages, then the garden teacups
    let mut show_plants: usize = dev().plants.clone().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) % 5;
    let plant_art = [&plants, &mushrooms, &crystals];
    let jw = Jewels::new();
    let mut bee = chibi::Art::default(); // the art the pages draw; follows `worn` below
    dev::open_on(levels.len(), test_run, &mut mode, &mut idx, &mut stats, &save, clock.now);
    // desktop testing: F in the gallery (or SIGILS_GALLERY=fx) flips to the break and use effects
    let mut fx_page = dev().gallery.as_deref() == Some("fx");
    let controls_page = ["controls", "controls2"].iter().position(|n| dev().gallery.as_deref() == Some(*n)); // the kit's controls in every state (#404)
    let icon_page = dev().gallery.as_deref() == Some("icons"); // the UI's sigil icons (#218)
    let spell_page = dev().gallery.as_deref() == Some("spell"); // the spell in every state (#600)
    let runes_page = dev().gallery.as_deref() == Some("runes"); // the twenty record runes (#922)
    // desktop testing (with SIGILS_BANK): SIGILS_BODY_SWAP=1 loads the Body face from the first hand, to see every Body string follow it
    ui::text::load(test_run && dev().body_swap.is_some());
    let mut music: [Option<audio::Sound>; TRACKS.len()] = Default::default(); // decoded on first need (#344)
    let mut playing = None;
    let mut turns = Turns::default();
    sfx::load().await;
    let over_board = |s: Screen| matches!(s, Screen::LevelStart | Screen::Play | Screen::Pause | Screen::Win | Screen::OutOfMoves | Screen::BankEmpty);
    // screen transitions (#90)
    let mut flow = screen::Flow::new();
    let mut visit = log::Visit::new(mode, get_time());
    // ghost player: SIGILS_GHOST=out.tsv taps a grid over the opening screen, resetting after each tap
    let mut ghost = tour::Ghost::from_env(test_run, mode, &save, tour::Picks { feed: feed_pick, focus: focus_pick, herb, me: me.clone() });
    let mut tour = tour::Tour::from_env(test_run);
    loop {
        if let Some(t) = tour.as_mut() {
            t.frame(mode, &mut flow, &mut save, clock.now);
        }
        fake_taps();
        ui::text::set_hand(me.hand as usize); // Create's picks show live; leaving Create unsaved puts it back
        ui::text::warm();
        if let Some(g) = ghost.as_mut() {
            g.tick(tour::GhostFrame { mode: &mut mode, flow: &mut flow, save: &mut save, pl: &mut pl, idx: &mut idx, seed: &mut seed, clock: &mut clock, nudge: &mut nudge, paid: &mut paid, feed: &mut feed_pick, kitchen: &mut kitchen, focus: &mut focus_pick, herb: &mut herb, me: &mut me });
        }
        control::hold_frame(pointer(), press_edge() && !screens::bubble_eats(), screens::sweep::finger_down(), get_time(), Mock::new().m);
        if control::card_opened() {
            platform::buzz(save.sounds[2], platform::Buzz::LongPress);
        }
        let u = screen_width().min(screen_height() * 0.5625) / 540.0;
        draw_sky(&stars, u);
        let desktop = cfg!(not(target_os = "android"));
        let three = touches().len() >= 3 && fingers < 3; // a three-finger tap, edge-triggered
        fingers = touches().len();
        // every route goes through screen::route, then screen::card; drawing only reports taps
        let mut evs = Vec::new();
        let switches = save.sounds; // music, sound, buzz from Pause and Settings
        sfx::set_on(switches[1] && !test_run); // test runs are silent (#273)
        for (key, ev) in [(KeyCode::E, Event::ToggleEdit), (KeyCode::S, Event::ToggleStats), (KeyCode::A, Event::ToggleGallery)] {
            if is_key_pressed(key) || (three && ev == Event::ToggleStats) {
                evs.push(ev);
            }
        }
        // the letter test keys stay off where letters are typed
        let keys = desktop && test_run && !matches!(mode, Screen::Create | Screen::Onboard(_) | Screen::Journal);
        if frame::tick_clock(frame::Tick { mode, keys, test_run, stay_awake, noted_day: &mut noted_day, save: &mut save, store: &store, clock: &mut clock }) {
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
        if show_plants > 0 {
            dev::plant_preview(show_plants, u, &jw, plant_art);
            shot();
            next_frame().await;
            continue;
        }
        let shown = frame::begin_stage(mode, &flow, save.calm, over_board(mode));
        // a sheet's pick is mid-edit only on the visit it was tapped, however the sheet was left (#281)
        feed_pick.tapped = screens::feed::mid_edit(&feed_pick, matches!(mode, Screen::Feed));
        let on_break = frame::watch_face_down(frame::Watch { mode, save: &save, clock: &mut clock, face_down: &mut face_down, life: &mut life, touch0: &mut touch0, drifted: &mut drifted, missed_logged: &mut missed_logged });
        sky::tick(&mut save, &store, clock.now, screens::focus_done::local_offset(clock.now));
        ui::control::set_glow(save.body_charms.glow_names()); // the journey's charms light wherever a locket hangs (#1470)
        let art = chibi::Art::worn(&me); // the wardrobe's pick, else her title's (Create's draft included)
        // the wardrobe draws its own outfits, so a change there decodes her new sprites on the way out, not mid-door (#851)
        if art != bee && !matches!(mode, Screen::Wardrobe | Screen::MothCart) {
            chibi::preload(art);
            bee = art;
        }
        let kit = frame::Kit { jw: &jw, store: &store, art: plant_art, bee };
        evs = frame::draw_screen(
            frame::Draw {
                mode, u, keys, shown, switches, seed, test_seed, drifted, fresh, today: &today, flow: &flow,
                levels: &mut levels, idx: &mut idx, rate: &mut rate, save_err: &mut save_err,
                save: &mut save, kit: &kit, clock: &mut clock, me: &mut me, lines: &lines, from: &from, stats: &stats,
                fx_page: &mut fx_page, controls_page, icon_page, spell_page, runes_page,
                access: &mut access, bell: &mut bell, recent: &recent, labels: &labels,
                focus_pick: &mut focus_pick, face_down: &mut face_down, gift_preview: &mut gift_preview,
                feed_pick: &mut feed_pick, kitchen: &mut kitchen, garden: &mut garden, caves: &mut caves, barn: &mut barn, moth: &mut moth, barn_home: &mut barn_home, herb: &mut herb,
                gift: &mut gift, gift_restarts: &mut gift_restarts, nudge: &mut nudge, paid: &mut paid, pl: &mut pl,
            },
            evs,
        );
        frame::apply_effects(
            frame::Apply { desktop, on_break, paid_seed: paid.0, mode: &mut mode, idx: &mut idx, seed: &mut seed, gift: &mut gift, gift_restarts: &mut gift_restarts, nudge: &mut nudge, garden_since: &mut garden_since, fresh: &mut fresh, flow: &mut flow, from: &mut from, recent: &mut recent, labels: &mut labels, stats: &mut stats, me: &mut me, focus_pick: &mut focus_pick, kitchen: &mut kitchen, garden: &mut garden, caves: &mut caves, barn: &mut barn, moth: &mut moth, pl: &mut pl, save: &mut save, store: &store, clock: &clock, levels: &levels, playing: &mut playing, music: &mut music },
            evs,
        )
        .await;
        if let Some(fields) = visit.enter(mode, get_time()) {
            control::claim_press();
            log::log("screen", &fields);
        }
        if flow.busy(mode) {
            control::claim_press();
        }
        if let Some(at) = control::unclaimed_tap() {
            let k = Mock::new();
            if let Some(fields) = visit.dead_tap((at - k.o) / k.m, get_time()) {
                log::log("dead_tap", &fields);
            }
        }
        frame::music(frame::Music { mode, board: over_board(mode), test_run, idx, save: &save, flow: &flow, levels: &levels, playing: &mut playing, music: &mut music, turns: &mut turns, moth: &moth }).await;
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

fn draw_sky(stars: &[Vec2], u: f32) {
    clear_background(NIGHT);
    screens::plate();
    for s in stars {
        draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, WHITE.with_alpha(0.35));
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
        OpenPause | OpenSettings | OpenPot | OpenFeed | OpenHerbarium | OpenJournal | OpenCharms | OpenGarden | OpenIsle => "popup-open",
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

static FRAMES: Local<u64> = Local::new(0);
/// SIGILS_STEP (dev.rs) runs the clock a fixed step per frame, so two shot runs can be pixel-diffed (#329). These shadow the prelude's for everything that draws.
fn get_time() -> f64 {
    step().map_or_else(macroquad::time::get_time, |s| FRAMES.get() as f64 * s)
}
fn get_frame_time() -> f32 {
    step().map_or_else(macroquad::time::get_frame_time, |s| s as f32)
}
async fn next_frame() {
    FRAMES.set(FRAMES.get() + 1);
    ui::text::lint_new_frame();
    miniquad::window::schedule_update(); // blocking_event_loop: keep frames flowing while visible
    macroquad::window::next_frame().await
}

/// Desktop testing: SIGILS_SHOT=file.png saves a screenshot SIGILS_SHOT_AT seconds in (default 2.5), then quits.
/// SIGILS_SHOT="a.png@4,b.png@9" saves each at its own time and quits after the last.
fn shot() {
    static TAKEN: Local<usize> = Local::new(0);
    static SHOTS: std::sync::OnceLock<Vec<(String, f64)>> = std::sync::OnceLock::new();
    let shots = SHOTS.get_or_init(|| {
        let Some(v) = dev().shot.clone() else { return Vec::new() };
        let at = dev().shot_at.clone().and_then(|s| s.parse().ok()).unwrap_or(2.5);
        v.split(',').map(|s| s.split_once('@').map_or((s.to_string(), at), |(p, t)| (p.to_string(), t.parse().unwrap_or(at)))).collect()
    });
    let n = TAKEN.get();
    let Some((path, t)) = shots.get(n) else { return };
    let t = *t;
    if get_time() > t {
        unsafe { get_internal_gl() }.flush(); // draws are batched; without this the read sees a stale buffer
        let mut img = get_screen_data();
        img.bytes.chunks_mut(4).for_each(|p| p[3] = 255); // translucent scrims leave alpha < 1, which viewers show grey (#26)
        img.export_png(path);
        ui::text::lint_report(path);
        TAKEN.set(n + 1);
        // returning from main segfaults in macroquad's teardown; a ghost run exits once its taps are done
        if n + 1 == shots.len() && dev().ghost.is_none() {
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
    *PIN.get_or_init(|| dev().page_t.clone().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()))
}

/// This frame's made-up tap, in screen px (SIGILS_TAPS).
static FAKE: Local<Option<Vec2>> = Local::new(None);
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_TAPS="x,y@t;..." taps mockup point (x, y) once, t seconds in,
/// in order, so shot runs can show what a tap does. Call once a frame.
fn fake_taps() {
    static DONE: Local<usize> = Local::new(0);
    fake_drag();
    FAKE.set(None);
    static TAPS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(v) = TAPS.get_or_init(|| dev().taps.clone().filter(|_| store::test_bank().is_some())) else { return };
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
/// Where SIGILS_DRAG's finger is this frame (None when it isn't down), and whether this is the frame it touched down.
static HELD: Local<Option<Vec2>> = Local::new(None);
static TOUCHED: Local<bool> = Local::new(false);
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_DRAG="x0,y0>x1,y1@t0,t1" presses mockup point (x0, y0) at t0 seconds
/// in, drags it in a line to (x1, y1) and lifts it at t1; `/` joins several drags. Call once a frame.
fn fake_drag() {
    static DRAG: std::sync::OnceLock<Vec<[f32; 6]>> = std::sync::OnceLock::new();
    let drags = DRAG.get_or_init(|| {
        let v = dev().drag.clone().filter(|_| store::test_bank().is_some()).unwrap_or_default();
        let one = |d: &str| -> Option<[f32; 6]> { d.split(|c| ",>@".contains(c)).map(|s| s.trim().parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok() };
        v.split('/').filter_map(one).collect()
    });
    let was = HELD.get().is_some();
    let now = get_time() as f32;
    let held = drags.iter().find(|d| (d[4]..=d[5]).contains(&now)).map(|d| Mock::new().p(d[0], d[1]).lerp(Mock::new().p(d[2], d[3]), (now - d[4]) / (d[5] - d[4]).max(1e-3)));
    HELD.set(held);
    TOUCHED.set(held.is_some() && !was);
}
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_EXIT_T=s stops any exit at s seconds in, to shoot a popup mid-fade.
/// Returns the frame time to step by, cut short so a slow hidden window can't skip past s.
fn exit_dt(flow: &screen::Flow, dt: f32) -> f32 {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let pin = *PIN.get_or_init(|| dev().exit_t.clone().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()));
    match pin {
        Some(p) if flow.going.is_some() => dt.min((p - flow.since).max(0.0)),
        _ => dt,
    }
}
/// Where the pointer is: the mouse or finger, or a SIGILS_TAPS tap or SIGILS_DRAG finger.
fn pointer() -> Vec2 {
    FAKE.get().or(HELD.get()).unwrap_or(mouse_position().into())
}

/// The log name and bundled bytes come from the same filename. Indices are persisted in saves.
macro_rules! recording {
    ($name:literal) => { Some(($name, include_bytes!(concat!("../audio/", $name, ".ogg")))) };
}

const TRACKS: [Option<(&str, &[u8])>; 24] = [
    recording!("music-home"),
    recording!("music-board"),
    recording!("music-focus"),
    recording!("music-home-2"),
    None, // slot 4 was removed; later save IDs stay stable
    recording!("music-board-3"),
    recording!("music-board-4"),
    None, // slot 7 was removed; later save IDs stay stable
    recording!("music-focus-2"),
    None, // slot 9 was removed; later save IDs stay stable
    recording!("music-home-choir"),
    recording!("music-home-storybook-1"),
    recording!("music-home-storybook-2"),
    recording!("music-home-cloudkingdom"),
    recording!("music-home-rainyday-1"),
    recording!("music-home-rainyday-2"),
    recording!("music-home-starrynight-1"),
    recording!("music-home-starrynight-2"),
    None, // slot 18 was removed; later save IDs stay stable
    recording!("music-board-7"),
    recording!("music-board-8"),
    None, // slot 21 was removed; later save IDs stay stable
    recording!("music-hard-2"),
    recording!("music-home-fairyball"),
];

/// The decoded sound for a slot, decoding it on first use. Desktop decode is synchronous and blocks the frame.
async fn track(cache: &mut [Option<audio::Sound>; TRACKS.len()], slot: usize) -> &audio::Sound {
    if cache[slot].is_none() {
        cache[slot] = Some(audio::load_sound_from_bytes(TRACKS[slot].expect("active recording").1).await.expect("bundled music"));
    }
    cache[slot].as_ref().unwrap()
}

use coven_meta::records::BOSS_SLOTS as HARD_SLOTS;
// home, board and focus play each place's record stack (#852, `coven_meta::records`); the boss tracks stay fixed

/// How many tracks each role has started, so the next start takes the next one.
#[derive(Default)]
struct Turns {
    home: usize,
    board: usize,
    focus: usize,
    hard: usize,
}

/// The track a role's next fresh start takes.
fn up_next(slots: &[usize], turn: usize) -> usize {
    slots[turn % slots.len()]
}

/// Keeps a track of this role already playing; a fresh start takes the next one in turn.
fn rotate(slots: &[usize], playing: Option<usize>, turn: &mut usize) -> usize {
    if let Some(p) = playing.filter(|p| slots.contains(p)) {
        p
    } else {
        *turn += 1;
        up_next(slots, *turn - 1)
    }
}

/// Which music slot to play: the next focus track on the focus timer, the next board track (a boss track on a
/// hard level), or the next home track, each from its place's stack in `r`.
fn music_slot(focus: bool, board: bool, hard: bool, playing: Option<usize>, t: &mut Turns, r: &Records) -> usize {
    if focus {
        rotate(&r.stack(records::FOCUS), playing, &mut t.focus)
    } else if board && hard {
        rotate(&HARD_SLOTS, playing, &mut t.hard)
    } else if board {
        rotate(&r.stack(records::LEVELS), playing, &mut t.board)
    } else {
        rotate(&r.stack(records::HOME), playing, &mut t.home)
    }
}

/// The tracks worth holding decoded, in the order to decode them: the next focus track on the focus screens, the next
/// board track (`hard` is the level that opens next: the next one, on Win) and the next home track. Anything else is
/// evicted. A board or the focus timer never decodes (a synchronous decode would freeze play), except on Win.
fn next_slots(mode: Screen, hard: bool, t: &Turns, r: &Records) -> Vec<usize> {
    let next_board = if hard { up_next(&HARD_SLOTS, t.hard) } else { up_next(&r.stack(records::LEVELS), t.board) };
    let focus = matches!(mode, Screen::FocusSetup | Screen::FocusRun).then_some(up_next(&r.stack(records::FOCUS), t.focus));
    focus.into_iter().chain([next_board, up_next(&r.stack(records::HOME), t.home)]).collect()
}

/// Opening the ward from Settings wakes it (#1134). True when that woke it, so the save needs writing.
fn wake_ward_from_settings(save: &mut coven_meta::Save, to: Screen) -> bool {
    let wakes = matches!(to, Screen::Apps { from_settings: true }) && !coven_meta::wake::woken(save, coven_meta::wake::Wake::Ward);
    if wakes {
        save.woke.push(coven_meta::wake::Wake::Ward);
    }
    wakes
}

/// Screens that reset the Win plate's place counter: the places, and Win's harvest/feed plates (#904).
fn visits_place(to: Screen) -> bool {
    matches!(to, Screen::GardenPlace | Screen::KitchenPlace | Screen::BarnPlace | Screen::CavesPlace | Screen::Feed | Screen::Isle | Screen::Research)
}


/// Whether a SIGILS_DRAG finger is down this frame.
pub(crate) fn drag_held() -> bool {
    HELD.get().is_some()
}

#[cfg(test)]
mod tests {
    #[test]
    fn tray_pockets_are_the_unlocked_ones_and_sit_centred() {
        let _serial = crate::ui::local::serial();
        let tray = macroquad::prelude::Rect::new(80.0, 600.0, 380.0, 76.0);
        assert_eq!(super::slot(tray, 0, 1).x, tray.center().x, "one item sits in the middle");
        assert_eq!(super::slot(tray, 0, 4).x, tray.x + tray.w * 0.125, "a full tray keeps its old spacing");
        assert!(((super::slot(tray, 0, 2).x + super::slot(tray, 1, 2).x) / 2.0 - tray.center().x).abs() < 0.01);
        let mut s = coven_meta::satchel::Satchel { unlocked: [false; coven_meta::satchel::ITEMS], ..Default::default() };
        assert!(super::pockets(&s).is_empty());
        s.unlocked[coven_meta::satchel::IN_LEVEL[1]] = true;
        assert_eq!(super::pockets(&s), [coven_meta::satchel::IN_LEVEL[1]]);
    }
    #[test]
    fn settings_apps_wakes_the_ward_once_and_the_garland_path_does_not() {
        let _serial = crate::ui::local::serial();
        use super::{wake_ward_from_settings as wake, Screen};
        use coven_meta::wake::{woken, Wake};
        let mut s = coven_meta::Save::fresh();
        assert!(!woken(&s, Wake::Ward));
        assert!(!wake(&mut s, Screen::Apps { from_settings: false }) && !woken(&s, Wake::Ward));
        assert!(wake(&mut s, Screen::Apps { from_settings: true }) && woken(&s, Wake::Ward));
        assert!(!wake(&mut s, Screen::Apps { from_settings: true }), "already woken: nothing to save");
        assert_eq!(s.woke.iter().filter(|&&w| w == Wake::Ward).count(), 1);
    }
    #[test]
    fn harvest_and_feed_count_as_a_place_visit() {
        let _serial = crate::ui::local::serial();
        use super::{visits_place, Screen};
        assert!(visits_place(Screen::Feed) && visits_place(Screen::GardenPlace));
        assert!(!visits_place(Screen::Main) && !visits_place(Screen::Play));
    }
    #[test]
    fn fall_runs_0_at_the_top_row_to_1_at_the_bottom() {
        let _serial = crate::ui::local::serial();
        use super::{fall, Board};
        use macroquad::prelude::vec2;
        let b = Board { o: vec2(10.0, 100.0), cs: 40.0, w: 4 };
        assert_eq!(fall(&b, vec2(0.0, 120.0), 16), 0.0);
        assert_eq!(fall(&b, vec2(0.0, 240.0), 16), 1.0);
        assert_eq!(fall(&b, vec2(0.0, 60.0), 16), 0.0);
    }
    #[test]
    fn a_swipe_into_a_stone_or_off_the_board_only_moves_the_held_rune() {
        let _serial = crate::ui::local::serial();
        let level = parse(include_str!("../../levels/0056.txt")).unwrap();
        let mut pl = Play::new(&level, 56, 1);
        let b = Board { o: Vec2::ZERO, cs: 40.0, w: pl.game.w };
        let h = pl.game.h;
        let stone = pl.shown.iter().position(|&c| c == Cell::Stone).unwrap();
        let cells = pl.game.cells.clone();
        let moves = pl.game.moves_left;
        for (i, axis) in [(stone - 1, Vec2::X), (0, -Vec2::X), (0, -Vec2::Y)] {
            swipe(&mut pl, &b, h, i, axis * b.cs);
            let bump = pl.blocked_swipe.take().unwrap();
            assert_eq!((bump.cell, bump.axis), (i, axis));
            assert!(pl.queue.is_empty() && !pl.swapped);
            assert_eq!(pl.game.moves_left, moves);
            assert_eq!(pl.game.cells, cells);
        }
        swipe(&mut pl, &b, h, stone, Vec2::X * b.cs);
        assert!(pl.blocked_swipe.is_none());
    }

    #[test]
    fn a_swap_with_an_intro_up_clears_it_and_marks_it_seen() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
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
    fn start_over_keeps_the_gift_but_try_again_ends_it() {
        let _serial = crate::ui::local::serial();
        assert_eq!(screen::next(Screen::Pause, Event::Restart, false), (Screen::LevelStart, vec![Effect::NewPlay]));
        assert!(restarts_gift(true, 0, Screen::Pause, &[Effect::NewPlay]));
        assert!(!restarts_gift(true, 1, Screen::Pause, &[Effect::NewPlay]), "one free restart per gift");
        assert!(!restarts_gift(false, 0, Screen::Pause, &[Effect::NewPlay]), "a paid board stays paid");
        let (_, try_again) = screen::next(Screen::OutOfMoves, Event::TryAgain, false);
        assert!(!restarts_gift(true, 0, Screen::OutOfMoves, &try_again), "the gift was one go");
        // going home keeps the gift board, so it spends no restart (#1326)
        let (_, home) = screen::next(Screen::Pause, Event::Back, false);
        assert!(home.is_empty());
    }

    #[test]
    fn the_free_start_over_lands_free_once_through_flow() {
        let _serial = crate::ui::local::serial();
        let (mut gift, mut restarts, mut bank) = (true, 0u8, coven_meta::MoveBank { moves: 5 });
        for (round, free) in [(1, true), (2, false)] {
            // Pause → start over: the tap is on frame one, the landing comes frames later with no events (#1027)
            let mut f = screen::Flow::new();
            f.since = 1.0;
            let mut landed = vec![];
            for i in 0..20 {
                let mode = if landed.is_empty() { Screen::Pause } else { Screen::LevelStart };
                let evs = if i < 3 { vec![Event::Restart] } else { vec![] };
                if let Some((to, effects)) = f.step(mode, 0.05, evs, None, |e| screen::next(mode, e, false)) {
                    land_gift(&mut gift, &mut restarts, mode, &effects);
                    landed.push(to);
                }
            }
            assert_eq!(landed, vec![Screen::LevelStart]);
            assert_eq!(gift, free, "start over #{round}");
            draw_swap(&mut bank, gift); // a swap on the free restarted board draws nothing (#1010)
            assert_eq!(bank.moves, if free { 5 } else { 4 }, "start over #{round}");
        }
    }

    #[test]
    fn mana_dust_flies_past_the_blocker_chips_to_the_pouch() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        assert!(!pl.deal.is_empty(), "level 12 has a blocker goal");
        pouch_dust(&mut pl, Vec2::ZERO, 10.0, 2);
        let base = pl.totals.len() + pl.deal.len() + 2;
        assert!(!pl.dust.is_empty() && pl.dust.iter().all(|d| d.goal == Some(base)), "mana dust aims at pouch orb 2, not a blocker chip");
    }

    #[test]
    fn the_practice_nudge_fires_once_on_a_fresh_blocker_level() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        let mut save = coven_meta::Save::new();
        save.progress.reached = 11;
        assert!(!practice_nudge(&mut pl, &mut save, 12), "not before three dry swaps");
        pl.dry = 3;
        assert!(practice_nudge(&mut pl, &mut save, 12) && pl.guide.is_some() && save.practice_nudged == [12]);
        assert!(!practice_nudge(&mut pl, &mut save, 12), "once per level, ever");
        (save.practice_nudged, save.progress.reached) = (vec![], 12);
        assert!(!practice_nudge(&mut pl, &mut save, 12), "never on a level already won");
    }

    #[test]
    fn the_square_guide_shows_once_ever_on_chapter_two() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        let w = pl.game.w;
        for i in 0..pl.game.cells.len() {
            pl.game.cells[i] = Cell::Gem(3 + ((i % w + i / w) % 2) as u8);
        }
        for i in [0, 1, w + 1, 2 * w] {
            pl.game.cells[i] = Cell::Gem(0);
        }
        let mut save = coven_meta::Save::new();
        assert!(!square_guide(&mut pl, &mut save, 21), "not past Chapter 2");
        assert!(square_guide(&mut pl, &mut save, 12) && pl.guide == Some((w, 2 * w)) && pl.soft);
        pl.guide = None;
        assert!(!square_guide(&mut pl, &mut save, 12), "once, ever");
    }

    #[test]
    fn a_swap_off_the_nudged_pair_still_goes() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        let mut save = coven_meta::Save::new();
        (save.progress.reached, pl.dry) = (11, 3);
        assert!(practice_nudge(&mut pl, &mut save, 12));
        let (a, c) = pl.guide.unwrap();
        let (i, j) = pl.game.legal_moves().into_iter().find(|&(i, j)| (i, j) != (a, c) && (j, i) != (a, c)).expect("level 12 has a second legal swap");
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        sfx::set_on(false);
        let h = pl.game.h;
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert!(pl.swapped && pl.guide.is_none(), "the nudge's hand never blocks another swap");
    }

    #[test]
    fn dry_counts_swaps_without_goal_progress_until_one_makes_it() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let dryest = |pl: &Play| pl.game.legal_moves().into_iter().find(|&(i, j)| { let mut g = pl.game.clone(); g.swap(i, j).is_some() && g.goal_left() == pl.game.goal_left() });
        let mut pl = (1..60).map(|seed| Play::new(&level, 12, seed)).find(|pl| dryest(pl).is_some()).expect("some deal has a swap that makes no goal progress");
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        sfx::set_on(false);
        let h = pl.game.h;
        let dry = dryest(&pl).unwrap();
        swipe(&mut pl, &b, h, dry.0, b.center(dry.1) - b.center(dry.0));
        assert_eq!(pl.dry, 1);
        let (i, j) = pl.game.fair_move().expect("a fair move");
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert_eq!(pl.dry, u8::MAX);
    }

    #[test]
    fn a_new_intro_clears_the_nudges_soft_guide() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut pl = Play::new(&level, 1, 1);
        pl.soft = true;
        start_intro(&mut pl, &coven_meta::Save::new(), 1, None);
        let (a, c) = pl.guide.expect("level 1's lesson points");
        let (i, j) = pl.game.legal_moves().into_iter().find(|&(i, j)| (i, j) != (a, c) && (j, i) != (a, c)).expect("a second legal swap");
        let b = Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w };
        sfx::set_on(false);
        let h = pl.game.h;
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert!(!pl.soft && !pl.swapped, "the lesson's hand locks again");
    }

    #[test]
    fn a_swap_off_the_pointed_pair_is_refused_under_a_guide() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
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
    fn every_intro_from_level_11_has_a_cell_it_holds() {
        let _serial = crate::ui::local::serial();
        for it in coven_meta::tutorial::INTROS.iter().filter(|it| it.level >= 11) {
            let level = crate::dev::level(it.level as usize);
            let pl = Play::new(&level, it.level as usize, 1);
            assert!((0..pl.game.cells.len()).any(|i| screens::intro::holds(&pl.game, it.id, i)), "{} holds no cell on level {}", it.id, it.level);
        }
    }

    #[test]
    fn a_guide_a_charm_broke_lets_any_legal_swap_go() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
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
        let _serial = crate::ui::local::serial();
        // a deal without the lesson's setup gets one planted (#699); the tower (part 2) has no level file yet
        for it in &coven_meta::tutorial::INTROS {
            let level = crate::dev::level(it.level as usize);
            for seed in 0..200 {
                let mut pl = Play::new(&level, it.level as usize, seed);
                start_intro(&mut pl, &coven_meta::Save::new(), it.level, None);
                assert_eq!(pl.intro.map(|i| i.id), Some(it.id));
                let cells = pl.game.cells.clone();
                start_intro(&mut pl, &coven_meta::Save::new(), it.level, None); // re-entered before the swap: nothing more planted
                assert_eq!(pl.game.cells, cells, "{} seed {seed}: re-entry planted again", it.id);
                let (a, b) = pl.guide.unwrap_or_else(|| panic!("{} seed {seed}: no guided swap", it.id));
                let blockers = pl.game.blockers_left();
                // seed depth: rows of live seeds, a collected one counting as a full board below
                let depth = |g: &Game| g.cells.iter().enumerate().filter(|(_, c)| **c == Cell::Seed).map(|(i, _)| i / g.w).sum::<usize>() + g.h * (2 - g.blocker_left("seeds") as usize);
                let deep = depth(&pl.game);
                let before = pl.game.cells.clone();
                let steps = pl.game.swap(a, b).unwrap_or_else(|| panic!("{} seed {seed}: the guided swap is illegal", it.id));
                let made = |q: &[Power]| steps[0].created.iter().any(|&(_, c)| matches!(c, Cell::Special(_, p) if q.contains(&p)));
                let ok = match it.id {
                    "element:clearer" => made(&[Power::Row, Power::Col]),
                    "element:bomb" => made(&[Power::Bomb]),
                    "element:star" => made(&[Power::Star]),
                    "element:combos" => steps[0].fired.len() >= 2,
                    "element:stone" => !steps[0].fired.is_empty() && !steps[0].stones.is_empty(), // the planted power's blast cracks it
                    "element:seeds" => depth(&pl.game) > deep && steps[0].falls.iter().any(|&(from, _)| before[from] == Cell::Seed), // a seed falls in the first wave
                    _ if it.blocker() => blockers > pl.game.blockers_left() && coven_core::first_hit(&steps[0]), // teach_blocker aims for exactly one, but the refill is unknown
                    _ => !steps[0].cleared.is_empty(),
                };
                assert!(ok, "{} seed {seed}: the guided swap doesn't teach it", it.id);
            }
        }
    }

    #[test]
    fn re_entering_level_9_without_a_swap_keeps_one_combo_pair() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(9);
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
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(9);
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
        let board = pl.game.cells.clone();
        bank_steps(&mut pl.purse, board, &pl.game.twirl().unwrap(), pl.low); // a teacup twirl, as the tap branch records it (use_item needs a window)
        pl.rec.moves.push((6, 0, 0));
        assert_eq!(pl.rec.moves.len(), 4);
        let mut save = coven_meta::Save::new();
        save.run = Some(pl.rec.clone());
        let run = coven_meta::Save::from_json(&save.to_json()).unwrap().run.unwrap();
        let back = Play::resume(&level, &run, &coven_meta::Save::new()).unwrap();
        assert_eq!((&back.game.cells, back.game.moves_left, &back.game.goals, &back.game.frost), (&pl.game.cells, pl.game.moves_left, &pl.game.goals, &pl.game.frost));
        assert_eq!((&back.shown, back.placed, back.touched, &back.rec), (&pl.game.cells, [false, true, false], true, &pl.rec));
        assert!(pl.purse.mana().iter().sum::<u32>() > 0);
        assert_eq!((back.purse, back.landed), (pl.purse, pl.purse), "her matched mana comes back, and the pouch shows it at once");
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
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(9);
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
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(10);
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
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(7);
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
        let _serial = crate::ui::local::serial();
        use macroquad::prelude::{vec2, Rect};
        let (h, w) = (34.0, 44.0); // the editor's pills, on Row's 0.2h gap and a 1.2h row pitch
        let pills = [Rect::new(0.0, 0.0, w, h), Rect::new(w + 0.2 * h, 0.0, w, h), Rect::new(0.0, 1.2 * h, w, h)];
        for p in [vec2(w + 0.1 * h, 10.0), vec2(w - 1.0, 10.0), vec2(10.0, 1.1 * h), vec2(10.0, h + 1.0)] {
            assert!(pills.iter().filter(|&&r| super::pill_hit(r, p)).count() <= 1, "{p}");
        }
    }

    #[test]
    fn the_level_end_runs_once() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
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

    /// One frame of the finale as step_play runs it: the speed, the sparks, then the queue through its own `queue_tick` and `land_phase`.
    fn finale_frame(pl: &mut Play, b: &Board, now: f32, dt: f32, tap: bool) {
        crate::sfx::set_on(false);
        let speed = finale_speed(pl);
        spare_sparks(pl, Vec2::ZERO, now, dt * speed, tap);
        let mut left = dt * speed;
        while let Some(phase) = queue_tick(pl, &mut left, speed) {
            land_phase(pl, b, phase, now, 1.0);
            if left <= 0.0 {
                break;
            }
        }
    }

    #[test]
    fn a_finale_tapped_as_it_starts_ends_after_its_crossfade() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let b = Board::play(390., 844., level.w, level.h).board;
        for spare in [1, 12, 30] {
            let mut save = coven_meta::Save::new();
            let mut pl = Play::new(&level, 1, 1);
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            pl.game.moves_left = spare;
            let (_, shown) = pay_end(&mut pl, &mut save, 0, 1).unwrap();
            let dt = 1.0 / 60.0;
            let mut ticks = 0;
            while !pl.sparked && ticks < 600 {
                finale_frame(&mut pl, &b, ticks as f32 * dt, dt, ticks == 0);
                ticks += 1;
            }
            assert_eq!(pl.fast, FINALE_FAST, "the tap set the speed once");
            assert!(pl.sparked && ticks as f32 * dt <= FINALE_TAP + FINALE_FADE + 2.0 * dt, "spare {spare}: {ticks} frames");
            assert_eq!(pl.purse.mana(), shown, "the fast finale pays what pay_end paid");
        }
    }

    #[test]
    fn the_spare_sparks_hold_the_end_until_they_have_burst() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut pl = Play::new(&level, 1, 1);
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        (pl.credited, pl.spare) = (true, 3);
        assert_eq!(end_due(&mut pl), None, "the finale has not run");
        motion::set_reduced(true);
        spare_sparks(&mut pl, Vec2::ZERO, 0.0, 0.0, false);
        motion::set_reduced(false);
        assert!(pl.game.moves_left == 0 && pl.sparked);
        assert_eq!(end_due(&mut pl), Some(true));
    }

    #[test]
    fn the_pouch_fills_as_each_wave_pops_not_at_the_swipe() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(9);
        let mut pl = Play::new(&level, 9, 7);
        let (b, h) = (Board { o: vec2(0.0, 0.0), cs: 40.0, w: pl.game.w }, pl.game.h);
        let (i, j) = pl.guide.or_else(|| pl.game.bot_move()).unwrap();
        swipe(&mut pl, &b, h, i, b.center(j) - b.center(i));
        assert_ne!(pl.purse, Default::default(), "the swap is banked at once");
        assert_eq!(pl.landed, Default::default(), "but nothing has landed yet");
        // the loop's phases, as step_play plays them
        while let Some(phase) = pl.queue.pop_front() {
            match phase {
                Phase::Swap(a, c) => (pl.wave, _) = (0, pl.shown.swap(a, c)),
                Phase::Pop(cleared, _, created, step) => {
                    pl.wave += 1;
                    let gain = wave_gain(&pl, &cleared);
                    land_wave(&mut pl, gain, [0; 6], step);
                    cleared.iter().for_each(|&i| pl.shown[i] = Cell::Empty);
                    created.into_iter().for_each(|(i, cell)| pl.shown[i] = cell);
                }
                Phase::Fall(s, _) => pl.shown = s.after,
                _ => {}
            }
        }
        assert_eq!(pl.landed.mana(), pl.purse.mana(), "every wave popped: the pouch shows the whole purse");
    }

    #[test]
    fn reduced_motion_pays_the_settled_finale_and_shows_its_board() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut save = coven_meta::Save::new();
        let mut pl = Play::new(&level, 1, 1);
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        pl.game.moves_left = 5;
        let mut settled = Finale::new(&pl.game, &save.colours_by_need());
        settled.finish(5, &mut coven_meta::garden::Purse::default());
        let (_, shown) = pay_end(&mut pl, &mut save, 0, 1).unwrap();
        motion::set_reduced(true);
        spare_sparks(&mut pl, Vec2::ZERO, 0.0, 0.0, false);
        motion::set_reduced(false);
        assert!(pl.sparked && pl.game.moves_left == 0);
        assert_eq!((pl.purse.mana(), pl.landed.mana()), (shown, shown));
        assert_eq!(pl.shown, settled.game.cells, "the board it paid for");
    }

    #[test]
    fn a_win_pays_its_matches_plus_the_settled_finales_clears_and_the_finale_replays_them() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let b = Board::play(390., 844., level.w, level.h).board;
        for spare in [0, 1, 9, 12, 14, 30] {
            for skip in [false, true] {
                let mut save = coven_meta::Save::new();
                let mut pl = Play::new(&level, 1, 1);
                pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
                (pl.game.moves_left, pl.game.cleared) = (spare, [0, 0, 7, 0, 3, 0]);
                pl.purse.add_gems(4, coven_meta::garden::GEMS_PER_MANA + 1, 1);
                pl.landed = pl.purse;
                // the settled run by hand: each clearer's cleared gems at their cascade step, on top of the matched purse
                let (matched, mut settled) = (pl.purse, Finale::new(&pl.game, &save.colours_by_need()));
                let mut want = matched;
                if spare > 0 {
                    while settled.converting(spare) {
                        settled.launch();
                    }
                    while let Some(i) = settled.next() {
                        let board = settled.game.cells.clone();
                        let mut made = coven_meta::garden::Purse::default();
                        bank_steps(&mut made, board, &settled.fire(i, &mut Default::default()), save.lowest_colour());
                        want.add_finale(&made);
                    }
                }
                let (_, shown) = pay_end(&mut pl, &mut save, 0, 1).unwrap();
                let wallet = save.garden.mana;
                assert_eq!(wallet, shown);
                assert_eq!(shown, want.mana(), "matched mana plus the finale board's settled clears, spare={spare}");
                assert_eq!(spare > 0, want != matched, "the finale's pieces cleared gems, spare={spare}");
                let targets = vec![Vec2::ZERO; pouch_base(&pl) + 6];
                let mut saw_arrival = false;
                for tick in 0..1100 {
                    let dt = 1.0 / 60.0;
                    let before = pl.landed.mana();
                    land_motes(&mut pl, &targets, dt, 1.);
                    saw_arrival |= before != pl.landed.mana();
                    finale_frame(&mut pl, &b, tick as f32 * dt, dt, skip && tick == 92);
                    if end_due(&mut pl).is_some() { break; }
                }
                assert!(pl.sparked);
                let capped = pl.fin.as_ref().is_some_and(|f| f.faded.is_some());
                assert!(skip || capped || shown == matched.mana() || saw_arrival, "a finale that adds whole mana adds it on a dust arrival (spare {spare})");
                assert_eq!(pl.landed.mana(), shown, "spare={spare}, skip={skip}");
                assert_eq!((pl.purse, pl.landed.fraction(4)), (want, want.fraction(4)), "the shown run banked the same clears");
                if spare > 0 {
                    assert_eq!(pl.shown, settled.game.cells, "the animation played the settled run");
                }
                assert!(pay_end(&mut pl, &mut save, 0, 1).is_none());
                assert_eq!(save.garden.mana, wallet);
            }
        }
    }

    #[test]
    fn a_board_with_no_plain_gem_pays_no_spares_and_still_ends() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut save = coven_meta::Save::new();
        let mut pl = Play::new(&level, 1, 1);
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        pl.game.cells.iter_mut().for_each(|c| *c = Cell::Empty);
        (pl.game.moves_left, pl.game.cleared) = (6, [6, 0, 0, 0, 0, 0]);
        let (_, shown) = pay_end(&mut pl, &mut save, 0, 1).unwrap();
        assert_eq!(shown, [0; 6], "no piece to place, nothing cleared");
        assert_eq!(save.garden.mana, shown);
        let targets = vec![Vec2::ZERO; pouch_base(&pl) + 6];
        for tick in 0..600 {
            let dt = 1.0 / 60.0;
            spare_sparks(&mut pl, Vec2::ZERO, tick as f32 * dt, dt, false);
            land_motes(&mut pl, &targets, dt, 1.0);
            if end_due(&mut pl).is_some() { break; }
        }
        assert!(pl.sparked);
        assert_eq!(pl.landed.mana(), shown);
    }

    #[test]
    fn pouch_motes_show_their_wave_and_a_break_mote_shows_nothing() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        pl.queue.push_back(Phase::Pop(Vec::new(), Vec::new(), Vec::new(), 2)); // mid-cascade, so the settle flush waits
        let base = pouch_base(&pl);
        let targets = vec![Vec2::ZERO; base + 6];
        let mote = |goal, tally| jewel::Dust { pos: Vec2::ZERO, vel: Vec2::ZERO, color: WHITE, age: 1.0, goal: Some(goal), spin: 0.0, tally };
        // a wave of one gem in colour 0, sending two pouch motes: the first to land shows the gain
        land_wave(&mut pl, [3, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0], 1);
        assert_eq!(pl.landed, Default::default(), "nothing shows before a mote lands");
        pl.dust = vec![mote(0, true)]; // a blocker break's mote at its chip
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.landed, pl.pouch_pulse), (Default::default(), [0.0; 6]), "a break mote leaves the pouch alone");
        pl.dust = vec![mote(base, true), mote(base, false)]; // the finale's mote only shows
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.pouch_pulse[0], pl.pouch_due[0].len()), (0.0, 1), "a partial mana does not flare");
        let mut want = coven_meta::garden::Purse::default();
        want.add_gems(0, 3, 1);
        assert_eq!(pl.landed, want, "and shows the wave's gain, once");
        pl.dust = vec![mote(base, true)];
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.landed, pl.pouch_due[0].len()), (want, 0), "the second mote adds nothing and clears the wave");
    }

    #[test]
    fn a_combo_burst_ahead_of_a_wave_leaves_the_waves_gain_for_its_own_mote() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        pl.queue.push_back(Phase::Pop(Vec::new(), Vec::new(), Vec::new(), 2)); // mid-cascade, so the settle flush waits
        let c = (1..6).find(|&c| !pl.game.goals.iter().any(|g| g.0 as usize == c)).unwrap(); // not rose: it is wild (#1610)
        let (base, mut cleared) = (pouch_base(&pl), [0; 6]);
        cleared[c] = 3;
        (pl.praise, pl.chain_cleared) = (Some(("nice!", 1.0)), cleared);
        let b = Board { o: Vec2::ZERO, cs: 40.0, w: pl.game.w };
        mana_burst(&mut pl, &b);
        let burst = pl.pouch_due[c][0].motes;
        assert!(burst > 0 && pl.pouch_due[c][0].shown);
        let mut gain = [0; 6];
        (gain[c], pl.pouch_pulse) = (3, [0.0; 6]);
        land_wave(&mut pl, gain, gain.map(|g| g.min(1)), 1);
        let targets = vec![Vec2::ZERO; base + 6];
        let mote = jewel::Dust { pos: Vec2::ZERO, vel: Vec2::ZERO, color: WHITE, age: 1.0, goal: Some(base + c), spin: 0.0, tally: true };
        pl.dust = vec![mote.clone(); burst as usize];
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!(pl.landed, Default::default(), "the burst's motes show no one's gain");
        pl.dust = vec![mote];
        land_motes(&mut pl, &targets, 0.0, 1.0);
        let mut want = coven_meta::garden::Purse::default();
        want.add_gems(c as u8, 3, 1);
        assert_eq!(pl.landed, want, "the wave's own mote shows it");
    }

    #[test]
    fn timed_out_pouch_motes_still_show_once_the_board_settles() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(12);
        let mut pl = Play::new(&level, 12, 1);
        pl.queue.clear();
        let base = pouch_base(&pl);
        let targets = vec![Vec2::ZERO; base + 6];
        let mote = |goal, age| jewel::Dust { pos: Vec2::ZERO, vel: Vec2::ZERO, color: WHITE, age, goal: Some(goal), spin: 0.0, tally: true };
        let mut purse = coven_meta::garden::Purse::default();
        purse.add_gems(0, 3, 1);
        purse.add_gems(0, 4, 2);
        land_wave(&mut pl, [3, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0], 1);
        land_wave(&mut pl, [4, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0], 2);
        // one mote lands; the other two are far off and time out (a slow frame) without reporting
        pl.dust = vec![mote(base, 1.0), jewel::Dust { pos: vec2(9e3, 9e3), ..mote(base, 2.4) }, jewel::Dust { pos: vec2(9e3, 9e3), ..mote(base, 2.4) }];
        pl.queue.push_back(Phase::Pop(Vec::new(), Vec::new(), Vec::new(), 3)); // still cascading: nothing is flushed
        land_motes(&mut pl, &targets, 0.2, 1.0);
        assert!(pl.dust.is_empty() && pl.landed != purse, "the dropped motes leave the pouch short while the board moves");
        pl.queue.clear();
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.landed, pl.pouch_due[0].len()), (purse, 0), "the settled board shows the whole purse");
    }

    #[test]
    fn spark_beat_ignores_how_many_spares_there_are() {
        let _serial = crate::ui::local::serial();
        let launches = |spare: u32| {
            let level = crate::dev::level(1);
            let mut pl = Play::new(&level, 1, 1);
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            (pl.credited, pl.spare) = (true, spare);
            let (mut times, mut bursts, mut t) = (vec![], vec![], 0.0);
            while t < 4.0 {
                let before = pl.fin.as_ref().map_or(0, |f| f.launched);
                spare_sparks(&mut pl, Vec2::ZERO, 0.0, 1.0 / 240.0, false);
                t += 1.0 / 240.0;
                times.extend((before..pl.fin.as_ref().map_or(0, |f| f.launched)).map(|_| t));
                pl.queue.clear();
            }
            bursts.extend(pl.fx.iter().filter_map(|f| matches!(f.0, effects::Fx::Spark { burst, .. } if burst > 0).then_some(f.0)));
            (times, bursts)
        };
        let (few, none) = launches(12);
        let (many, burst) = launches(30);
        assert_eq!(few.len(), 12);
        assert_eq!(many, few, "the same beat at 30 spares as at 12");
        assert!(none.is_empty() && matches!(burst[..], [effects::Fx::Spark { burst: 18, .. }]), "the 18 extra ride one spark");
        let gaps: Vec<f32> = few.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps[..2].iter().all(|g| (g - SPARK_WINDUP).abs() < 0.02), "wind-up {gaps:?}");
        assert!(gaps[3..].iter().all(|g| (SPARK_EVERY * 0.75 - 0.02..=SPARK_EVERY * 1.25 + 0.02).contains(g)), "beat {gaps:?}");
        assert!((0..4).map(|k| spark_gap(3 + k, k as f32 / 3.0)).all(|g| g >= SPARK_EVERY * 0.75 - 1e-6));
    }

    #[test]
    fn a_cleared_rose_gem_pays_the_lowest_colour_not_rose() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::{Purse, GREEN, ROSE};
        let low = coven_meta::Save::new().lowest_colour(); // a fresh garden: mint only
        assert_eq!(low, GREEN);
        let step = Step { cleared: vec![0, 1, 2], ..Default::default() };
        let board = vec![Cell::Gem(ROSE), Cell::Gem(ROSE), Cell::Gem(coven_meta::garden::SKY)];
        let mut purse = Purse::default();
        bank_steps(&mut purse, board, &[step], low);
        let mut want = Purse::default();
        want.add_gems(low, 2, 1);
        want.add_gems(coven_meta::garden::SKY, 1, 1);
        assert_eq!(purse, want, "two rose gems pay the lowest colour; rose gets nothing");
        assert_eq!(purse.fraction(ROSE as usize), 0.0, "so the crown's rose socket never fills");
        assert_eq!(wild(ROSE as usize, low), low as usize);
        assert_eq!(wild(GREEN as usize, low), GREEN as usize);
    }

    #[test]
    fn a_fired_star_takes_a_colour_the_level_deals() {
        let _serial = crate::ui::local::serial();
        let palette = [1u8, 3, 4];
        assert!((0..40).all(|i| palette.contains(&(star_colour(&palette, i) as u8))));
    }

    #[test]
    fn a_fired_power_banks_nothing_beyond_its_popped_gems() {
        let _serial = crate::ui::local::serial();
        let mut purse = coven_meta::garden::Purse::default();
        let step = Step { fired: vec![(0, Power::Row)], ..Default::default() };
        bank_steps(&mut purse, vec![Cell::Special(0, Power::Row)], &[step], 1);
        assert_eq!(purse, Default::default());
    }

    #[test]
    fn sparks_aim_at_the_lowest_colour_then_the_next_then_any_and_stop_at_the_cap() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::{AMBER, GREEN, SKY};
        let mut g = Play::new(&crate::dev::level(1), 1, 1).game;
        let plain: Vec<usize> = (0..g.cells.len()).filter(|&i| matches!(g.cells[i], Cell::Gem(_))).collect();
        for (k, &i) in plain.iter().enumerate() {
            g.cells[i] = Cell::Gem(match k { 0 | 1 => SKY, 2 => AMBER, _ => GREEN });
        }
        let before = g.cells.iter().filter(|c| matches!(c, Cell::Special(..))).count();
        let mut f = Finale::new(&g, &[SKY, AMBER]);
        let mut hit = vec![];
        while f.converting(30) {
            let Some(Cell::Special(c, _)) = f.launch().map(|i| f.game.cells[i]) else { panic!("a plain gem is left") };
            hit.push(c);
        }
        assert_eq!(hit[..4], [SKY, SKY, AMBER, GREEN], "the lowest colour, then the next, then any plain gem");
        let after = f.game.cells.iter().filter(|c| matches!(c, Cell::Special(..))).count();
        assert_eq!(after - before, CONVERT_MOST, "30 moves left turn only 12 gems: past the cap pays nothing extra");
    }

    #[test]
    fn a_finale_fires_every_clearer_then_rests_or_crossfades_at_the_cap() {
        let _serial = crate::ui::local::serial();
        // level 1 deals five colours; level 9 deals four, where cascades make more clearers
        for (no, spare, seed) in [1, 9].into_iter().flat_map(|no| [2, 12, 30].into_iter().flat_map(move |sp| (1..=20).map(move |s| (no, sp, s)))) {
            let level = crate::dev::level(no);
            let mut pl = Play::new(&level, no, 1);
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            (pl.credited, pl.spare) = (true, spare);
            pl.fin = Some(Finale { rng: Rng::new(seed), ..Finale::new(&pl.game, &[]) }); // each seed picks other cells
            let (cells, goals) = (pl.game.cells.clone(), pl.game.goals.clone());
            let b = Board::play(390., 844., level.w, level.h).board;
            let (dt, mut t, mut busy) = (1.0 / 60.0, 0.0, 0.0);
            while !pl.sparked && t < 14.0 {
                finale_frame(&mut pl, &b, 0.0, dt, false);
                t += dt;
                if !pl.queue.is_empty() {
                    busy = t;
                }
            }
            let f = pl.fin.as_ref().unwrap();
            let at = format!("level {no}, spare {spare}, seed {seed}, {t} s");
            assert_eq!(f.launched, spare.min(CONVERT_MOST as u32), "{at}");
            assert!(f.order.is_empty() && !f.game.cells.iter().any(|c| matches!(c, Cell::Special(..))), "every clearer fired: {at}");
            assert!(pl.sparked && pl.queue.is_empty() && t <= FINALE_MOST + FIRE_REST + 2.0 * dt, "it ends by the cap and its rest: {at}");
            assert!(t >= busy + FIRE_REST - dt, "the settled board rests: {at}");
            assert!(f.faded.is_some() || busy < FINALE_MOST, "a finale still playing at the cap crossfades: {at}");
            assert_eq!((pl.game.cells.clone(), pl.game.goals.clone(), pl.game.moves_left), (cells, goals, 0), "the real board is untouched");
        }
    }

    #[test]
    fn a_win_pays_mid_cascade_and_a_loss_pays_once() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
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
        pl.purse.add_mana(1, 2); // what she matched before the board ran dry
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_some());
        assert!(pl.returned && pl.placed == [false; 3], "the charm is handed back");
        assert_eq!(save.satchel.uses.iter().sum::<u32>(), uses.iter().sum::<u32>() + 1, "and the satchel has it again");
        assert_eq!(save.garden.mana[1], mana[1] + 2, "she keeps what she matched");
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_none(), "a loss pays once");
    }

    #[test]
    fn a_dead_board_is_a_loss_until_it_is_playable_again() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut save = coven_meta::Save::new();
        let mut pl = Play::new(&level, 1, 1);
        let (playable, w) = (pl.game.cells.clone(), pl.game.w);
        assert!(pl.game.moves_left > 0 && !pl.over());
        // five colours in a diagonal stripe: no swap makes three
        pl.game.cells.iter_mut().enumerate().filter(|(_, c)| matches!(c, Cell::Gem(_))).for_each(|(i, c)| *c = Cell::Gem(((i % w + i / w * 2) % 5) as u8));
        assert!(pl.game.legal_moves().is_empty());
        assert!(pl.over(), "no legal move ends it");
        let mana = save.garden.mana;
        pl.purse.add_mana(0, 2);
        assert!(pay_end(&mut pl, &mut save, 0, 1).is_some());
        assert_ne!(save.garden.mana, mana);
        pl.game.cells = playable;
        assert!(!pl.over(), "the cache follows the board");
    }

    #[test]
    fn a_long_gap_runs_the_return_check_and_a_short_one_does_not() {
        let _serial = crate::ui::local::serial();
        let (t0, day) = (1_700_000_000, 86_400);
        let mut save = coven_meta::Save::new();
        save.meet(Default::default());
        save.rewards.rng = 7;
        assert!(!save.open(t0, 0));
        assert!(!resume_return(&mut save, t0, t0 + 1), "a slow frame");
        assert!(!resume_return(&mut save, t0, t0 + 10), "away, but not for days");
        assert!(!save.reunion.due);
        assert!(resume_return(&mut save, t0 + 10, t0 + 10 + 4 * day));
        assert!(save.reunion.due);
    }

    #[test]
    fn idle_clock_runs_while_quiet_and_resets_on_any_activity() {
        let _serial = crate::ui::local::serial();
        use super::{hint_after, idle_tick};
        let mut t = 0.0;
        for _ in 0..61 {
            t = idle_tick(t, 0.1, false);
        }
        assert!(t >= hint_after(1, &Default::default()));
        assert_eq!(idle_tick(t, 0.1, true), 0.0);
        assert!(idle_tick(0.0, 0.1, false) < hint_after(1, &Default::default()));
        let d = &coven_meta::xp::Progress::default();
        assert_eq!((hint_after(5, d), hint_after(6, d)), (5.0, 60.0), "level numbers are 1-based; a minute from level 6");
    }

    #[test]
    fn a_lost_level_hints_at_20s_on_its_retry_only() {
        let _serial = crate::ui::local::serial();
        let p = coven_meta::xp::Progress { lost: 8, ..Default::default() };
        assert_eq!((hint_after(8, &p), hint_after(9, &p)), (20.0, 60.0));
        assert_eq!(hint_after(3, &coven_meta::xp::Progress { lost: 3, ..Default::default() }), 5.0, "learning levels keep 5 s");
    }

    #[test]
    fn three_par_wins_in_a_row_wait_two_minutes_and_stuck_beats_fast() {
        let _serial = crate::ui::local::serial();
        let mut p = coven_meta::xp::Progress::default();
        for _ in 0..2 {
            p.par(true);
        }
        assert_eq!(hint_after(9, &p), 60.0);
        p.par(true);
        assert_eq!(hint_after(9, &p), 120.0);
        assert_eq!(hint_after(3, &p), 5.0);
        p.lost = 9;
        assert_eq!(hint_after(9, &p), 20.0, "stuck wins");
        p.lost = 0;
        p.par(false);
        assert_eq!(hint_after(9, &p), 60.0, "a win above par breaks the streak");
    }

    #[test]
    fn next_slots_are_what_comes_next() {
        let _serial = crate::ui::local::serial();
        use super::{Screen::*, Turns};
        let n = |mode, hard, t: &Turns| super::next_slots(mode, hard, t, &Default::default());
        let t = |home, board, focus, hard| Turns { home, board, focus, hard };
        assert_eq!(n(Main, false, &t(1, 1, 0, 0)), [5, 3], "next board track first, then the next home track");
        assert_eq!(n(Main, true, &t(1, 1, 0, 0)), [22, 3], "a hard level opens next: its boss track");
        assert_eq!(n(Main, true, &t(1, 1, 0, 1)), [22, 3], "every hard challenge uses the keeper");
        assert_eq!(n(FocusSetup, false, &t(1, 1, 1, 0)), [8, 5, 3], "the next focus track is ready before the timer starts");
        assert_eq!(n(Win, false, &t(1, 1, 0, 0)), [5, 3], "Win's next level has its track ready");
    }

    #[test]
    fn active_roles_have_bundled_audio_and_the_removed_slot_stays_reserved() {
        let _serial = crate::ui::local::serial();
        use coven_meta::records::{BOARD_SLOTS, FOCUS_SLOTS, HOME_SLOTS};
        let roles: Vec<usize> = [&HARD_SLOTS[..], &FOCUS_SLOTS, &HOME_SLOTS, &BOARD_SLOTS].concat();
        let mut sorted = roles.clone();
        sorted.sort();
        assert_eq!(sorted, (0..TRACKS.len()).filter(|s| !records::RETIRED.contains(s) && *s != records::BOARD_8).collect::<Vec<_>>());
        let gone: Vec<usize> = (0..TRACKS.len()).filter(|&s| TRACKS[s].is_none()).collect();
        assert_eq!(gone, records::RETIRED, "a retired slot has no bytes, and only a retired slot has none");
        assert!(TRACKS.iter().flatten().all(|(_, bytes)| bytes.starts_with(b"OggS")));
    }

    #[test]
    fn save_slot_count_matches_bundled_music() {
        let _serial = crate::ui::local::serial();
        assert_eq!(coven_meta::records::TRACK_COUNT, TRACKS.len());
        assert_eq!(coven_meta::records::BOSS_SLOTS, HARD_SLOTS);
    }

    #[test]
    fn a_playing_board_track_survives_every_call() {
        let _serial = crate::ui::local::serial();
        let (mut turn, slots) = (0, [1, 5, 6]);
        for _ in 0..5 {
            assert_eq!(rotate(&slots, Some(5), &mut turn), 5);
        }
        assert_eq!(turn, 0, "keeping a track takes no turn");
    }

    #[test]
    fn every_role_rotates_and_keeps_what_plays() {
        let _serial = crate::ui::local::serial();
        let mut t = super::Turns::default();
        let mut m = |focus, board, hard, p| super::music_slot(focus, board, hard, p, &mut t, &Default::default());
        assert_eq!(m(false, false, false, None), 0);
        assert_eq!(m(false, false, false, Some(0)), 0, "keeps what plays");
        assert_eq!(m(false, true, false, Some(0)), 1, "first board is the original");
        assert_eq!(m(false, true, false, Some(1)), 1, "a board track already playing is kept");
        assert_eq!(m(false, true, true, Some(1)), 22, "hard level boards get the first boss track");
        assert_eq!(m(false, true, true, Some(22)), 22, "a boss track already playing is kept");
        assert_eq!(m(false, false, false, Some(4)), 3);
        assert_eq!(m(false, true, true, Some(3)), 22, "each hard level uses the keeper");
        assert_eq!(m(false, true, true, Some(3)), 22, "boss tracks wrap");
        assert_eq!(m(true, false, false, Some(3)), 2, "first focus is the original");
        assert_eq!(m(true, false, false, Some(2)), 2);
        assert_eq!(m(false, true, false, Some(2)), 5);
        assert_eq!(m(true, false, false, Some(5)), 8, "the next focus session takes the next focus track");
        let boards: Vec<usize> = (0..8).map(|_| m(false, true, false, None)).collect();
        assert_eq!(boards, [6, 19, 1, 5, 6, 19, 1, 5], "boards walk every board track, then wrap");
        let homes: Vec<usize> = (0..10).map(|_| m(false, false, false, None)).collect();
        assert_eq!(homes, [10, 11, 12, 13, 14, 15, 16, 17, 23, 0], "home walks every home track, then wraps");
        let mut t = super::Turns::default();
        let mut m = |p| super::music_slot(false, true, false, p, &mut t, &Default::default());
        let mut playing = Some(m(None));
        assert_eq!(playing, Some(1));
        playing.take_if(|p| coven_meta::records::BOARD_SLOTS.contains(p)); // Win -> Next level, as the NewLevel effect does
        assert_eq!(m(playing), 5, "Win then Next takes the next board track");
        let mut r = coven_meta::records::Records::default();
        r.add(coven_meta::records::FOCUS, 13);
        let mut t = super::Turns { focus: 2, ..Default::default() };
        assert_eq!(super::music_slot(true, false, false, None, &mut t, &r), 13, "a record added to focus takes its turn (#852)");
    }
    use super::*;

    #[test]
    fn a_press_makes_one_click() {
        let _serial = crate::ui::local::serial();
        assert_eq!(press_sounds(true, None), ["ui-tap"]);
        assert_eq!(press_sounds(false, None), [] as [&str; 0]);
        for s in ["ui-back", "popup-open", "popup-close"] {
            assert_eq!(press_sounds(true, Some(s)), [s]);
        }
        assert_eq!(press_sounds(true, Some("level-start")), ["ui-tap", "level-start"]);
    }

    #[test]
    fn charms_go_off_once_and_only_on_a_fresh_board() {
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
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
        let level = crate::dev::level(10);
        let mut sat = Satchel::default();
        sat.unlock(10);
        (Play::new(&level, 10, 7), sat)
    }

    #[test]
    fn a_picked_charm_keeps_its_cell_from_pick_to_cast_and_unpicking_frees_it() {
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
        let mut broke = false;
        for seed in 0..60 {
            let (mut pl, mut sat) = picked_board();
            pl.game = Play::new(&crate::dev::level(10), 10, seed).game;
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
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        save.rewards.last_open = Some(1000);
        assert!(!super::refresh_last_open(&mut save, 1059));
        assert_eq!(save.rewards.last_open, Some(1000));
        assert!(super::refresh_last_open(&mut save, 1060));
        assert_eq!(save.rewards.last_open, Some(1060));
    }

    #[test]
    fn two_taps_a_moment_apart_after_a_card_closes_leave_you_on_levelstart() {
        let _serial = crate::ui::local::serial();
        let closed = 12.0;
        assert!(cast_lit(closed, closed) < 1.0, "the tap that closed the card");
        assert!(cast_lit(closed + 0.2, closed) < 1.0, "a second tap 0.2 s later");
        assert_eq!(cast_lit(closed + CAST_LOCK + 0.01, closed), 1.0);
        assert_eq!(cast_lit(5.0, -9.0), 1.0, "no card, no lock");
    }

    #[test]
    fn bankempty_only_empties_a_test_bank() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        save.bank.moves = 7;
        // SIGILS_BANK=yes is not a test run: the real save keeps its moves
        dev::empty_bank_for_bankempty(Screen::BankEmpty, &mut save, false);
        assert_eq!(save.bank.moves, 7);
        dev::empty_bank_for_bankempty(Screen::Main, &mut save, true);
        assert_eq!(save.bank.moves, 7);
        dev::empty_bank_for_bankempty(Screen::BankEmpty, &mut save, true);
        assert_eq!(save.bank.moves, 0);
    }

    #[test]
    fn sigils_end_does_nothing_without_a_test_bank() {
        let _serial = crate::ui::local::serial();
        assert_eq!(dev::end_hook(false, Some("win".into())), None);
        assert_eq!(dev::end_hook(false, Some("lose".into())), None);
        assert_eq!(dev::end_hook(true, Some("win".into())), Some(true));
        assert_eq!(dev::end_hook(true, Some("lose".into())), Some(false));
        assert_eq!(dev::end_hook(true, Some("x".into())), None);
    }

    #[test]
    fn kingdom_levels_matches_the_level_files() {
        let _serial = crate::ui::local::serial();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let n = (1..).take_while(|i| std::path::Path::new(&format!("{dir}/{i:04}.txt")).exists()).count();
        assert_eq!(n as u32, coven_meta::xp::KINGDOM_LEVELS, "raise KINGDOM_LEVELS when levels are added");
    }

    #[test]
    fn locked_play_is_silent_and_combos_name_one_clip() {
        let _serial = crate::ui::local::serial();
        let locked = screen::route(Screen::Main, Event::OpenLevel, true, true, false);
        assert!(!screen::moves(Screen::Main, locked.0, None, &locked.1));
        assert!(screen::moves(Screen::Main, Screen::Main, None, &[Effect::NewLevel]));
        // a due BreakOver turns "play" back into BreakOver: no move, so no sound
        assert!(!screen::moves(Screen::BreakOver, Screen::LevelStart, Some(Screen::BreakOver), &[]));
        assert_eq!(fire_names(&[(0, Power::Bomb), (1, Power::Bomb)]), ["combo-bomb-bomb"]);
        assert_eq!(fire_names(&[(0, Power::Star)]), ["star-fires"]);
    }

    #[test]
    fn board_keeps_its_margin_and_gap_at_every_aspect() {
        let _serial = crate::ui::local::serial();
        for (sw, sh) in [(432.0, 960.0), (540.0, 960.0), (720.0, 960.0), (390.0, 900.0)] {
            let PlayLayout { hud, board: b, tray } = Board::play(sw, sh, 7, 7);
            let (u, m) = (sw.min(sh * 0.5625) / 540.0, sw.min(sh * 0.5625) / 390.0);
            let pad = 6.0 * u;
            let frame = Rect::new(b.o.x - pad, b.o.y - pad, b.cs * 7.0 + 2.0 * pad, b.cs * 7.0 + 2.0 * pad);
            let sparkle = 0.45 * b.cs;
            assert!(frame.x >= 16.0 * m && frame.x - sparkle >= 0.0 && frame.right() + sparkle <= sw, "{sw}x{sh}: side margin");
            assert!((frame.y - hud.y - 162.6 * m).abs() < 0.1 * m, "{sw}x{sh}: HUD band to board gap");
            assert!(tray.bottom() <= sh - 18.0 * m + 0.01, "{sw}x{sh}: satchel on screen");
            // Spare height centres the board until the crown needs that space.
            assert!((hud.y - (sh - 18.0 * m - tray.bottom()).max((CROWN_RADIUS + 8.0 - SPELL.1) * m)).abs() < 0.01, "{sw}x{sh}: stack centred");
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

}
