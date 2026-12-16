mod blockers;
mod dev;
mod chibi;
mod effects;
mod gravity;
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
    mana: u32,
    step: u32,
    motes: u32,
    shown: bool,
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
    /// The level's mana purse (#1247), banked as each swap's waves are decided; and the finale's spark mana the loop has yet to credit.
    purse: coven_meta::garden::Purse,
    spark_mana: [u32; 6],
    /// The mana pouch (#1247): the purse as its dust is shown landing (each Pop credits its wave), and each orb's landing pulse.
    landed: coven_meta::garden::Purse,
    pouch_pulse: [f32; 6],
    /// Each colour's waves whose gain waits on a pouch mote landing (#1247).
    pouch_due: [VecDeque<Due>; 6],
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
    /// The leftover moves when the level was won (#869): the spare sparks the finale bursts and the Win card shows.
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
    sparked: bool,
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
        let (s, mana) = save.level_won(idx, &pl.purse, seed, pl.game.moves_left, pl.hard);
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
/// Pause emits NewPlay via Restart and via Back on the gift board (#1054): going home from the gift keeps the one free restart, on purpose.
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
            spark_mana: [0; 6],
            landed: Default::default(),
            pouch_pulse: [0.0; 6],
            pouch_due: Default::default(),
            end_t: 0.0,
            frozen: false,
            swapped: false,
            credited: false,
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
            sparked: false,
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
        let (g, purse) = (&mut pl.game, &mut pl.purse);
        let palette = &r.palette;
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
            steps.inspect(|s| bank_steps(purse, palette, board, s)).is_some() // what she had matched is back in the purse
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
/// Where each goal's stardust flies: its socket on the spell's rim, colour goals first, then blockers.
fn gauge_targets(pl: &Play, u: f32) -> Vec<Vec2> {
    let hud = Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).hud;
    let n = pouch_base(pl);
    let m = 540.0 / 390.0 * u;
    (0..n).map(|k| socket_at(hud, m, k, n)).chain((0..6).map(|c| hud + pouch_orb(c) * m)).collect() // then the pouch's six orbs
}
/// The dust goal of pouch orb 0: the pouch's orbs come after every colour and blocker socket.
fn pouch_base(pl: &Play) -> usize {
    pl.totals.len() + pl.deal.len()
}
/// Mana pouch orb `c` in HUD mockup units: two rows of three on the left, under the level label (#1247).
pub(crate) const POUCH_R: f32 = 7.0;
pub(crate) fn pouch_orb(c: usize) -> Vec2 {
    vec2(30.0 + 20.0 * (c % 3) as f32, 124.0 + 18.0 * (c / 3) as f32)
}
/// Sends dust in colour `c` from `at` to the pouch; the finale's falls pay nothing, so its dust only shows.
fn pouch_dust(pl: &mut Play, at: Vec2, r: f32, c: usize) -> u32 {
    let first = pl.dust.len();
    jewel::burst(at, r, GEMS[c], Some(pouch_base(pl) + c), &mut pl.dust);
    pl.dust[first..].iter_mut().for_each(|d| d.tally = pl.fin.is_none());
    (pl.dust.len() - first) as u32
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
            pouch_dust(pl, at, b.cs * 0.34, c); // a bigger arc for the combo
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
const FINALE_WAVES: usize = 8; // waves the whole finale may play (every clearer still fires its own): over 20 seeds the worst finale then ends at 10.3 s
const CONVERT_MOST: usize = 12;
const FINALE_MOST: f32 = 12.0; // 12 sparks, their fires and cascades at the normal pace (30 spares need 11.4 s)

/// The finale's own copy of the won board (#1138): sparks turn its gems into clearers, which then go off on it.
/// The real `pl.game`, the save and the mana never see it.
#[derive(Clone)]
struct Finale {
    game: Game,
    /// Converted cells in the order they landed, followed through the falls: the clearers still to fire.
    order: Vec<usize>,
    /// (finale second, cell) of sparks in flight.
    landing: Vec<(f32, usize)>,
    launched: u32,
    /// The colours of sparks thrown and not yet paid.
    thrown: Vec<u8>,
    /// When the next spark leaves (finale second), and the jitter's seeded source.
    next_at: f32,
    rng: Rng,
    fire_at: f32,
    rested: bool,
    /// Waves played so far, against FINALE_WAVES.
    waves: usize,
}

impl Finale {
    fn new(game: &Game) -> Self {
        Self { game: game.clone(), order: Vec::new(), landing: Vec::new(), launched: 0, thrown: Vec::new(), next_at: 0.0, rng: Rng::new(1246), fire_at: 0.0, rested: false, waves: 0 }
    }

    /// Sparks that fly: one per spare move up to CONVERT_MOST; the rest ride the last one as its burst.
    fn sparks(spare: u32) -> u32 {
        spare.min(CONVERT_MOST as u32)
    }

    /// One spark's target: a plain gem that becomes a Row or Col clearer, alternating.
    fn launch(&mut self) -> Option<usize> {
        self.launched += 1;
        self.next_at += spark_gap(self.launched - 1, self.rng.below(1000) as f32 / 1000.0);
        let plain: Vec<usize> = (0..self.game.cells.len()).filter(|&i| matches!(self.game.cells[i], Cell::Gem(_))).collect();
        if plain.is_empty() {
            return None;
        }
        let i = plain[self.rng.below(plain.len() as u32) as usize];
        let Cell::Gem(c) = self.game.cells[i] else { return None };
        self.game.cells[i] = Cell::Special(c, if self.launched % 2 == 1 { Power::Row } else { Power::Col });
        self.thrown.push(c);
        self.order.push(i);
        Some(i)
    }

    /// Pays the sparks thrown since the last call (#1247): +1 mana of the colour each lands on, the last also the burst's
    /// spares, in the purse and the pouch. The win's purse was credited already, so the loop credits `spark_mana` itself.
    fn pay(&mut self, spare: u32, purses: &mut [&mut coven_meta::garden::Purse; 2], credit: &mut [u32; 6]) {
        let thrown = std::mem::take(&mut self.thrown);
        let burst = if self.converting(spare) { 0 } else { spare - Self::sparks(spare) };
        for (k, &c) in thrown.iter().enumerate() {
            let n = 1 + if k + 1 == thrown.len() { burst } else { 0 };
            purses.iter_mut().for_each(|p| p.add_mana(c, n));
            credit[c as usize] += n;
        }
    }

    /// Sparks may still be thrown, so the clearers wait.
    fn converting(&self, spare: u32) -> bool {
        self.launched < Self::sparks(spare)
    }

    /// The skip: every spark thrown and every clearer fired at once.
    fn finish(&mut self, spare: u32) {
        while self.converting(spare) && self.launch().is_some() {}
        self.landing.clear();
        for _ in 0..200 {
            let Some(i) = self.next() else { break };
            self.fire(i);
        }
    }

    /// The next clearer to set off: the landed ones in order, then whatever cascades made, in board order.
    fn next(&mut self) -> Option<usize> {
        while !self.order.is_empty() {
            let i = self.order.remove(0);
            if matches!(self.game.cells[i], Cell::Special(..)) {
                return Some(i);
            }
        }
        self.game.cells.iter().position(|c| matches!(c, Cell::Special(..)))
    }

    fn fire(&mut self, i: usize) -> Vec<Step> {
        let steps = self.game.finale_fire(i, FINALE_WAVES.saturating_sub(self.waves).max(1));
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

/// The spare sparks (#869, #1138): the level is won with moves left, so each move throws a spark from the moves orb at a
/// plain gem of a copy of the board, which turns into a clearer. Then the clearers go off FIRE_EVERY apart, cascades and
/// all, without waiting for the board to settle. A tap skips to the settled board; FINALE_MOST cuts to it.
/// The pay is already in the save; this only shows it. `orb` and `now` come from the caller, so a test can drive it.
fn spare_sparks(pl: &mut Play, orb: Vec2, now: f32, dt: f32, tap: bool) {
    if !pl.game.won() || !pl.credited || pl.sparked {
        return;
    }
    if pl.spare == 0 || motion::reduced() {
        let c = coven_meta::garden::most(pl.game.cleared); // no sparks fly: the spares pay in her main colour
        pl.purse.add_mana(c as u8, pl.spare);
        pl.landed.add_mana(c as u8, pl.spare);
        pl.spark_mana[c] += pl.spare;
        pl.game.moves_left = 0;
        pl.sparked = true;
        return;
    }
    if pl.finale.is_none() && !pl.queue.is_empty() {
        return; // the winning swap's cascade is still playing
    }
    let t = pl.finale.map_or(0.0, |t| t + dt);
    pl.finale = Some(t);
    let f = pl.fin.get_or_insert_with(|| Finale::new(&pl.game));
    if tap || (t >= FINALE_MOST && !f.rested) {
        f.finish(pl.spare);
        f.pay(pl.spare, &mut [&mut pl.purse, &mut pl.landed], &mut pl.spark_mana);
        (pl.shown, pl.t, pl.game.moves_left) = (f.game.cells.clone(), 0.0, 0);
        pl.queue.clear();
        if tap {
            pl.sparked = true;
            return;
        }
        (f.rested, f.fire_at) = (true, t + FIRE_REST); // the cap still rests on the settled board
    }
    while f.converting(pl.spare) && t >= f.next_at {
        if let Some(i) = f.launch() {
            f.landing.push((t + SPARK_FLY, i));
            let burst = if f.converting(pl.spare) { 0 } else { pl.spare - Finale::sparks(pl.spare) };
            pl.fx.push((effects::Fx::Spark { from: orb, burst }, i, now));
        }
        // the orb counts down per spark; the burst's spares leave with the last one
        pl.game.moves_left = if f.converting(pl.spare) { pl.spare - f.launched } else { 0 };
        f.fire_at = t + SPARK_FLY + SPARK_HOLD;
    }
    f.pay(pl.spare, &mut [&mut pl.purse, &mut pl.landed], &mut pl.spark_mana);
    let (due, flying): (Vec<_>, Vec<_>) = f.landing.drain(..).partition(|l| l.0 <= t);
    f.landing = flying;
    for (_, i) in due {
        pl.shown[i] = f.game.cells[i];
    }
    if f.converting(pl.spare) || t < f.fire_at {
        return;
    }
    if let Some(i) = f.next() {
        pl.wave = 0;
        let steps = f.fire(i);
        f.fire_at = t + FIRE_EVERY;
        queue_steps(pl, steps);
    } else if f.converting(pl.spare) || !f.landing.is_empty() || !pl.queue.is_empty() {
        // the last fires are still popping and falling
    } else if !std::mem::replace(&mut f.rested, true) {
        f.fire_at = t + FIRE_REST;
    } else {
        pl.sparked = true;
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
    pl.pouch_pulse.iter_mut().for_each(|p| *p = (*p - dt * 3.0).max(0.0));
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
    spare_sparks(pl, orb, now, dt, is_mouse_button_pressed(MouseButton::Left) || FAKE.get().is_some() || TOUCHED.get());
    if let Some(phase) = pl.queue.front() {
        // impact: the moment a Pop's beams reach full length (`reach` in screens::board::draw)
        if let Phase::Pop(cleared, fired, ..) = phase {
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
        pl.t += dt;
        if pl.t >= phase.secs() {
            pl.t = 0.0;
            match pl.queue.pop_front().unwrap() {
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
                    let live = pl.fin.is_none();
                    let gain = if live { wave_gain(pl, &cleared) } else { Default::default() };
                    let mut sent = [0; 6]; // the pouch motes this wave sends, per colour
                    for &(i, _) in fired.iter().filter(|_| live) {
                        let c = pl.shown[i].color().map_or(star_colour(&pl.rec.palette, i), usize::from); // a star has no colour
                        for _ in 0..3 {
                            sent[c] += pouch_dust(pl, b.center(i), b.cs * 0.5, c); // a fountain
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
                                sent[c as usize] += pouch_dust(pl, b.center(i), b.cs * 0.34, c as usize); // not a goal's need: the pouch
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
            bank_steps(&mut pl.purse, &pl.rec.palette, swapped, &steps);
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
    bank_steps(&mut pl.purse, &pl.rec.palette, board, &steps);
    queue_steps(pl, steps);
}

/// Banks a move's waves in the purse as the core decides them (the win pays on that frame, #485): each cleared gem at its
/// cascade step (a power's popped gems pay as any gems; the power itself pays nothing, #1247). `board` is the board the first wave cleared; never the finale's falls.
fn bank_steps(purse: &mut coven_meta::garden::Purse, _palette: &[u8], mut board: Vec<Cell>, steps: &[Step]) {
    for (k, s) in steps.iter().enumerate() {
        s.cleared.iter().filter_map(|&i| board[i].color()).for_each(|c| purse.add_gems(c, 1, k as u32 + 1));
        board.clone_from(&s.after);
    }
}

/// A fired star has no colour: its cell picks one of the level's own.
fn star_colour(palette: &[u8], i: usize) -> usize {
    palette[i % palette.len()] as usize
}

/// What a wave adds to the pouch per colour, as (gems, mana): read before its cells empty.
fn wave_gain(pl: &Play, cleared: &[usize]) -> [(u32, u32); 6] {
    let mut gain = [(0, 0); 6];
    cleared.iter().filter_map(|&i| pl.shown[i].color()).for_each(|c| gain[c as usize % 6].0 += 1);
    gain
}

/// A wave popped (#1247): each colour's gain waits for the first of the `sent` pouch motes to land, weighted at cascade
/// `step` as `bank_steps` banked it; a colour that sends none (all to goals) shows at the pop.
fn land_wave(pl: &mut Play, gain: [(u32, u32); 6], sent: [u32; 6], step: u32) {
    for (c, &(gems, mana)) in gain.iter().enumerate() {
        if sent[c] > 0 {
            pl.pouch_due[c].push_back(Due { gems, mana, step, motes: sent[c], shown: false });
        } else {
            pl.landed.add_gems(c as u8, gems, step);
            pl.landed.add_mana(c as u8, mana);
        }
    }
}

/// A pouch mote of colour `c` landed: its orb pulses, and the first mote of a wave shows that wave's gain.
fn pouch_mote(pl: &mut Play, c: usize) {
    pl.pouch_pulse[c] = 1.0;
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
        pl.landed.add_gems(c as u8, d.gems, d.step);
        pl.landed.add_mana(c as u8, d.mana);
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

const CHARM_HINT: &str = "your new charm! tap it to take it into this level ✨";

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
    let dealt = |l: &Level, n: usize, seed: u64, save: &coven_meta::Save| Play { hint_after: hint_after(n, &save.progress), ..Play::dealt(l, n, seed, coven_meta::caves::palette(n - 1, l.colors, l.needs(4), save.progress.level())) };
    let mut pl = dealt(&levels[idx], idx + 1, seed, &save);
    // desktop testing (needs a numeric SIGILS_BANK): SIGILS_LEVEL=n plays level n (with SIGILS_SCREEN=play)
    if let Some(n) = dev().level.clone().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels.len()).contains(&n)).filter(|_| test_run) {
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
    if let Some(v) = dev().away.clone().filter(|_| test_run) {
        save.meet(Default::default());
        save.rewards.last_open = Some(clock.now - 4 * 86_400);
        save.open(clock.now);
        save.reunion.due = v != "seen";
    }
    // a clock set back while the app was killed: last_open is the last wall time seen, so shift the session back against it (#507)
    launch_shift(&mut save, clock.now);
    let was_open = save.rewards.last_open; // before open moves it
    save.open(clock.now); // seeds the roll, flags a return (and its reunion) after 3+ days away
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
    let mut exact = screens::focus_setup::Access::new(); // FocusSetup's exact-alarm ask (#999)
    // desktop testing: SIGILS_SCREEN opens on a screen; SIGILS_END=win|lose (needs a numeric SIGILS_BANK) opens on the board as it ends
    let mut mode = match dev().screen.as_deref() {
        Some("main") => Screen::Main,
        Some("levelstart") => Screen::LevelStart,
        Some("saveunreadable") if test_run => Screen::SaveUnreadable, // only on a test bank: its "play without saving" must never reach a real save
        Some("play") => Screen::Play,
        Some("pause") => Screen::Pause,
        Some("settings") => Screen::Settings,
        Some("bodycharms") => Screen::BodyCharms,
        Some("focussetup") => Screen::FocusSetup,
        Some("apps") => Screen::Apps { from_settings: false },
        Some("focusrun") => Screen::FocusRun,
        Some("focusdone") => Screen::FocusDone,
        Some("feed") => Screen::Feed,
        Some("herbarium") => Screen::Herbarium,
        Some("garden") => Screen::GardenPlace,
        Some("barn") => Screen::BarnPlace,
        Some("caves") => Screen::CavesPlace,
        Some("kitchen") => Screen::KitchenPlace,
        Some("house") => Screen::House,
        // SIGILS_SWISH="i@t" uses tray item i t seconds in (#851)
        Some("wardrobe") => Screen::Wardrobe,
        Some("research") => Screen::Research, // SIGILS_STUDY=n starts the coop with n focus minutes done (50 learns it), SIGILS_POUR=n adds sky
        Some("records") => Screen::Records, // SIGILS_ROLE=0|1|2 picks home, levels or focus (#852)
        Some("map") => Screen::Map,
        Some("moth") => Screen::MothCart, // SIGILS_MOTH=n gives n starshine
        Some("journal") => Screen::Journal,
        // these open bare; SIGILS_AWAY=1 shows a real return's Reunion
        Some("reunion") => Screen::Reunion,
        Some("create") if test_run => Screen::Create, // these write the save: only on a test bank
        Some("bankempty") => Screen::BankEmpty,
        Some("breakover") => Screen::BreakOver,
        Some("home") => Screen::Home, // with SIGILS_WINS=100 (#1039)
        Some("edit") if test_run => Screen::Edit,
        // a first-launch beat by name (sky, fall, hatch, name, who, breathe, cast), with a fresh SIGILS_BANK save
        Some(b) if test_run && screen::Beat::ALL.iter().any(|x| format!("{x:?}").eq_ignore_ascii_case(b)) => {
            Screen::Onboard(screen::Beat::ALL.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(b)).unwrap_or(screen::Beat::Sky))
        }
        _ => match screen::first(store.unreadable, save.bumbleina.is_some(), save.gifted, save.focus.as_ref().map(|s| s.phase(clock.now)), save.roll_due()) {
            Screen::Main if resumed => Screen::Pause, // a moment over the board before it plays on
            first => first,
        },
    };
    // SIGILS_MOVES=n leaves n moves on the board: shots of the finale, the stamps and the orb against par
    if let Some(n) = dev().moves.clone().and_then(|v| v.parse().ok()).filter(|_| test_run) {
        pl.game.moves_left = n;
    }
    match end_hook(test_run, dev().end.clone()) {
        Some(true) => {
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            pl.game.clear_blocker_goals(); // clouds, frost and the rest, so Win shots work at any level
            // SIGILS_CLEARED=a,b,c,.. the gems cleared per colour: shots of the finale and the stamps
            for (c, n) in dev().cleared.iter().flat_map(|v| v.split(',')).enumerate().take(6) {
                pl.game.cleared[c] = n.parse().unwrap_or(0);
            }
            mode = Screen::Play;
        }
        Some(false) => {
            (pl.game.moves_left, mode) = (0, Screen::Play);
        }
        None => {}
    }
    empty_bank_for_bankempty(mode, &mut save, test_run);
    // screen-local picks: the focus dial (minutes, finger on it), the herbarium [tab, row], and Bumbleina (Create's draft while it's open)
    let mut face_down = platform::FaceDown::default();
    let (mut touch0, mut drifted, mut missed_logged) = (None::<Vec2>, false, false); // a touch that drifts is a scroll, not fabric (#1030)
    let (mut focus_pick, mut herb) = (screens::focus_setup::FocusPick { minutes: screens::focus_setup::last_length(&save), ..Default::default() }, [dev().herb.as_deref().and_then(|v| v.parse().ok()).unwrap_or(0), 0]);
    let mut garden_since = 0; // when the Garden last opened, for the time to the next FocusSetup
    let mut gift_preview = screens::feed::parcel::Preview::from_env();
    let mut barn_home = screens::barn::homecoming::Homecoming::new();
    // the Feed screen's pick (FeedPick)
    let mut feed_pick = screens::feed::FeedPick::default();
    let mut life = log::Life::new(settled);
        let mut gift_restarts = 0u8; // free "start over"s this gift has used
    let mut gift = pl.rec.gift; // (a resumed run keeps it) that level is the break's welcome-back spell: free, no move drawn from the bank (#301)
    let mut me = save.bumbleina.clone().unwrap_or_default();
    // desktop testing (with SIGILS_BANK): SIGILS_THEY=1 makes Bumbleina they/them, to shoot copy that fills pronouns
    if test_run && dev().they.is_some() {
        me.pronouns = coven_meta::copy::Pronouns::they_them();
        save.bumbleina = Some(me.clone());
    }
    // SIGILS_HAND=n writes her lines in hand n (#647), to shoot each handwriting
    if let Some(n) = dev().hand.clone().and_then(|n| n.parse().ok()).filter(|_| test_run) {
        me.hand = n;
        save.bumbleina = Some(me.clone());
    }
    // SIGILS_HE=1 makes her he/him, to shoot the boy art
    if test_run && dev().he.is_some() {
        me.pronouns = coven_meta::copy::Pronouns::he_him();
        save.bumbleina = Some(me.clone());
    }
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
    // desktop testing (with SIGILS_BANK): SIGILS_XP=n grants n XP, SIGILS_WINS=n sets the furthest level won
    let num = |v: &Option<String>| v.as_deref().and_then(|v| v.parse::<u32>().ok()).filter(|_| test_run);
    if let Some(n) = num(&dev().xp) {
        coven_meta::xp::grant_xp(&mut save, n);
    }
    if num(&dev().water).is_some() {
        save.body_charms.garland.truncate(1); // desktop testing: SIGILS_WATER=1 is a water-only garland, like a new save
    }
    if num(&dev().told).is_some() {
        save.told_news(); // desktop testing: SIGILS_TOLD=1 marks the level-ups so far as told, to shoot FocusDone without one
    }
    if let Some(v) = dev().woke.clone().filter(|_| test_run) {
        save.woke = coven_meta::wake::ORDER.into_iter().filter(|w| v.split(',').any(|n| format!("{w:?}").eq_ignore_ascii_case(n.trim()))).collect(); // desktop testing: SIGILS_WOKE=moon,garden with SIGILS_LADDER=1
    }
    if num(&dev().ward).is_some() {
        save.woke.push(coven_meta::wake::Wake::Ward); // desktop testing: the Ward wake has come out (#1134)
    }
    if let Some(n) = num(&dev().wins) {
        save.progress.reached = n;
        save.satchel.unlock(n + 1); // desktop testing: SIGILS_WINS opens the satchel items those levels unlock
    }
    save.tutorial &= !(test_run && dev().tutorial.as_deref() == Some("off")); // desktop testing: the tutorial switched off
    // desktop testing (with SIGILS_BANK): SIGILS_MINT=n adds n mint mana, so a shot run can plant from a fresh save
    save.garden.mana[coven_meta::garden::GREEN as usize] += num(&dev().mint).unwrap_or(0);
    save.garden.mana[coven_meta::garden::SKY as usize] += num(&dev().pour).unwrap_or(0);
    // SIGILS_STUDY=n: the coop study is running with n focus minutes done; the whole 50 learns it (#577)
    if let Some(n) = num(&dev().study) {
        // SIGILS_STUDY_OF=stall|hive|cloudpen picks another plan than the coop
        let of = dev().study_of.clone().and_then(|v| coven_meta::research::Study::ALL.into_iter().find(|s| format!("{s:?}").to_lowercase() == v));
        save.research.tubes[0] = coven_meta::research::Tube { study: of.or(Some(coven_meta::research::Study::Coop)), done_min: 0 };
        save.research.credit(n);
    }
    // desktop testing (with SIGILS_BANK, so no real save changes): SIGILS_GARDEN=n pays n made-up wins, then pours a plant and a crystal
    if let Some(n) = dev().garden.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        (0..n).for_each(|r| _ = save.garden.win_purse(&coven_meta::garden::Purse::from_level([4, 2, 3, 6, 1, 4], 0), r, save.progress.level(), false, false));
        save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level());
        save.garden.pour(None, coven_meta::garden::PURPLE, 0, save.progress.level());
    }
    // desktop testing (with SIGILS_BANK): SIGILS_POTS=pumpkin,bok_choy plants those species in the open pots, in order
    if let Some(v) = dev().pots.clone().filter(|_| test_run) {
        let named: Vec<_> = v.split(',').filter_map(|n| coven_meta::garden::Species::from_slug(n.trim())).collect();
        save.garden.pots.resize(save.garden.pots.len().max(named.len()), None); // more names than pots: the bed grows, to shoot a bigger one
        save.garden.pots.iter_mut().zip(named).for_each(|(p, s)| *p = Some(coven_meta::garden::Bud::Plant(s)));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_DISH_WISH=kale_salad wishes for that dish, with 10 minutes grown in each pot (#866)
    save.dish_want = dev().dish_wish.clone().filter(|_| test_run).and_then(|n| coven_meta::kitchen::Dish::NAMED.into_iter().find(|d| d.name() == n.replace('_', " "))).or(save.dish_want);
    if save.dish_want.is_some() && test_run {
        save.garden.grown = vec![10; 3];
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEED=bok_choy is the seed a won level shows
    let test_seed = dev().seed.clone().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::from_slug(&n));
    if let Some(s) = test_seed {
        save.garden.seeds.insert(0, s);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KINDS=n holds the first n species as seeds and as food, to shoot the swipe shelf
    if let Some(n) = num(&dev().kinds).filter(|_| test_run) {
        let kinds = &coven_meta::garden::Species::ALL[..(n as usize).min(coven_meta::garden::Species::ALL.len())];
        (save.garden.seeds, save.garden.food) = (kinds.to_vec(), kinds.to_vec());
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_HARVEST=ms holds the Garden's harvest moment that many ms in
    if let Some(ms) = num(&dev().harvest).filter(|_| test_run) {
        screens::garden::pin_moment(&mut save.garden, ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_SCREEN=garden): SIGILS_REVEAL=ms holds the first-harvest recipe reveal that many ms in (#866)
    if let Some(ms) = num(&dev().reveal) {
        let s = coven_meta::garden::Species::Corn;
        if let Some(d) = coven_meta::kitchen::Kitchen::default().reveal_for(s, save.progress.level(), &save.barn, |_| false) {
            screens::recipe_reveal::pin(ms as f32 / 1000.0, s, d);
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BARN=n lights every awake animal's lantern (adding the sun it costs)
    // and credits n focus minutes; SIGILS_COLLECT=ms holds the Barn's collect moment that many ms in
    if let Some(n) = num(&dev().barn) {
        use coven_meta::barn::{LIGHT_COST, SUN};
        let level = save.progress.level();
        for a in save.barn.living(level).collect::<Vec<_>>() {
            save.garden.mana[SUN as usize] += LIGHT_COST;
            save.barn.light(a, &mut save.garden.mana, level);
        }
        save.barn.credit(n, level);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_ANIMALS=hen:full,cow:lit,bees homes those animals, lit and with a full basket as asked (#1263)
    if let Some(v) = dev().animals.clone().filter(|_| test_run) {
        use coven_meta::barn::{Animal, Stage, LIGHT_COST, SUN};
        let level = save.progress.level().max(Animal::Hen.arrives());
        for (name, state) in v.split(',').map(|e| e.split_once(':').unwrap_or((e, "dark"))) {
            let Some(a) = Animal::ALL.into_iter().find(|a| a.name() == name.trim()) else { continue };
            save.barn.stages[a as usize] = Stage::Home;
            save.barn.greeted[a as usize] = true;
            if state != "dark" {
                save.garden.mana[SUN as usize] += LIGHT_COST;
                save.barn.light(a, &mut save.garden.mana, level);
            }
            if state == "full" {
                save.barn.stalls[a as usize].basket = a.basket();
            }
        }
    }
    if let Some(v) = dev().barn.as_deref().filter(|_| test_run) {
        screens::barn::seed_golden(&mut save, v); // SIGILS_BARN=golden|egg|hatch|shimmer-chick
    }
    // SIGILS_BARN=build|fill|built|arrive sets the cow stall to that saved step and opens its view
    if let Some(a) = dev().barn.clone().filter(|_| test_run).and_then(|v| screens::barn::homecoming::seed(&mut save, &v)) {
        screens::barn::show_home(a);
    }
    if let Some(ms) = num(&dev().collect).filter(|_| test_run) {
        screens::barn::pin_moment(&mut save, ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_CAVES=n fills every nook (adding the violet and mushroom seeds it
    // costs), credits n focus minutes and wakes the satchel so the bench has its charms; SIGILS_MAGIC=ms holds the
    // crystal's magic moment that many ms in
    if let Some(n) = num(&dev().caves) {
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
    if let Some(ms) = num(&dev().magic) {
        screens::caves::pin_moment(ms as f32 / 1000.0);
    }
    if let Some(n) = num(&dev().moth) {
        save.starshine = n;
    }
    if let Some(ms) = num(&dev().melt) {
        save.starshine = 340;
        screens::caves::pin_moment(ms as f32 / 1000.0);
        screens::caves::pin_melt(&save);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KITCHEN=n stocks the pantry and amber, sets pumpkin soup and shortcake
    // on the first two burners and credits n focus minutes; SIGILS_KSEL=corn,milk opens setting a pot on the third with
    // those picks; SIGILS_KBOOK=1 opens the recipe book; SIGILS_KMOMENT=ms holds the dinner (or, setting a pot, the
    // cooking) moment that many ms in;
    // with SIGILS_KITCHEN the book also holds soup, shortcake, chowder, berry bowl and garden fritters
    if let Some(n) = num(&dev().kitchen) {
        use coven_meta::{garden::Species::*, kitchen::*};
        save.garden.food.extend([Pumpkin, Strawberry, Corn, Corn, Kale, Tomato, Edamame, Peach, Blueberry, Cherry]);
        save.barn.pantry = [4, 4, 2, 0];
        save.garden.mana[AMBER as usize] += 4;
        let level = save.progress.level();
        for (i, d) in [Dish::PumpkinSoup, Dish::Shortcake].into_iter().enumerate() {
            save.kitchen.set(i, d, &mut save.garden, &mut save.barn, level);
        }
        save.kitchen.credit(n);
        for d in [Dish::PumpkinSoup, Dish::Shortcake, Dish::CornChowder, Dish::BerryBowl, Dish::GardenFritters] {
            if !save.kitchen.book.contains(&d) {
                save.kitchen.book.push(d);
            }
        }
        if let Some(v) = dev().kmix.clone() {
            let all: Vec<Ingredient> = Dish::ALL.iter().flat_map(|d| d.ingredients()).copied().collect();
            let mut mix = [None; 3];
            for (slot, name) in mix.iter_mut().zip(v.split(',')) {
                *slot = all.iter().copied().find(|i| i.name() == name.trim().replace('_', " "));
            }
            let d = Dish::of(&mix.iter().flatten().copied().collect::<Vec<_>>()).unwrap_or(Dish::CozyMess);
            save.kitchen.burners[0] = Burner { dish: Some(d), done_min: d.minutes(), mix };
        } // found; corn chowder is cookable from this pantry, the other two are not
    }
    // desktop testing (with SIGILS_BANK): SIGILS_DISHES=1 puts a shortcake x2, a dragonfruit bowl and a punch in the dish store
    if num(&dev().dishes).is_some() {
        use coven_meta::kitchen::Dish;
        for (d, n) in [(Dish::Shortcake, 2), (Dish::DragonfruitBowl, 1), (Dish::Punch, 1)] {
            save.kitchen.dishes[d as usize] = n;
        }
    }
    if let Some(v) = dev().ksel.clone().filter(|_| test_run) {
        use coven_meta::kitchen::{Dish, Ingredient};
        let all: Vec<Ingredient> = Dish::ALL.iter().flat_map(|d| d.ingredients()).copied().collect();
        let mut picks = [None; 3];
        for (slot, name) in picks.iter_mut().zip(v.split(',')) {
            *slot = all.iter().copied().find(|i| i.name() == name.trim().replace('_', " "));
        }
        screens::kitchen::pin_set(2, picks);
    }
    if num(&dev().kbook).is_some() {
        screens::kitchen::pin_book();
    }
    if let Some(ms) = num(&dev().kmoment) {
        screens::kitchen::pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_GARDEN): SIGILS_BLOOM=r fills the free pots and blooms them all with roll r (0 shimmers)
    if let Some(r) = dev().bloom.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        while save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level()).is_some() {}
        save.garden.bloom(coven_meta::garden::BLOOM_MIN, || r);
        if dev().seen.is_some() {
            save.garden.blooms.iter_mut().for_each(|b| b.seen = true); // no unseen-bloom sticker, no "come and see" offer (a species' first bloom keeps its sticker)
        }
    }
    // today for the daily question. Desktop testing (both need a numeric SIGILS_BANK): SIGILS_DAY=n moves it
    // n days on (to reach a recall day), and SIGILS_JOURNAL=n writes n made-up earlier pages
    let shift = dev().day.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run).unwrap_or(0);
    let today = |now: u64| coven_meta::today::day(now, screens::focus_done::local_offset(now)) + shift;
    if let Some(n) = dev().journal.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        let said = ["soup night with friends", "grey and drizzly, cozy though", "the bakery jingle, again", "a long walk by the river with my headphones and nowhere to be"];
        for d in (1..=n).rev().map(|k| today(clock.now) - k) {
            save.journal.push(coven_meta::journal::Page { day: d, question: lines.ask(d).into(), answer: said[d as usize % said.len()].into() });
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_ANSWERED=text writes back on today's page, SIGILS_DRAFT=text leaves it as a draft
    if let Some(v) = dev().answered.clone().filter(|_| test_run) {
        save.answer(&lines, today(clock.now), &v);
    }
    if let Some(v) = dev().draft.clone().filter(|_| test_run) {
        screens::journal::set_draft(v);
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_FEED=n harvests every bloom and sets the energy to n
    if let Some(n) = num(&dev().feed) {
        (0..save.garden.pots.len()).for_each(|p| _ = save.garden.harvest(p));
        save.garden.energy = n % coven_meta::energy::FULL;
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEAL=1 starts a full session an hour ago, so its seal waits unbroken
    if test_run && dev().seal.is_some() {
        save.focus = Some(coven_meta::focus::Session::start(clock.now - 3600, coven_meta::focus::PRESETS[0]));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BREAK=cue starts a 15+3 session whose break just began (tap the circle to
    // cast); rest has it cast, so the launch wakes the nightlight; back has the break run out, for the welcome back (#301).
    // The hidden shots workspace draws in fits, which reads as the phone put down and picked up, so cue never wakes.
    let stay_awake = test_run && dev().r#break.as_deref() == Some("cue");
    if let Some(v) = dev().r#break.clone().filter(|_| test_run) {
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
    if let Some(n) = dev().focus_min.clone().filter(|_| test_run).and_then(|n| n.parse::<f64>().ok()) {
        save.focus = Some(coven_meta::focus::Session::start(clock.now - (n * 60.0) as u64, coven_meta::focus::DEFAULT_PRESET));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_GEMS=n adds n mana of every colour; SIGILS_ATTUNE=amber attunes the session
    // in play, and SIGILS_FOUND=1 gives it its find, to shoot attuned focus (#449)
    if let Some(n) = num(&dev().gems) {
        save.garden.mana.iter_mut().for_each(|m| *m += n);
    }
    if let (Some(g), Some(s)) = (dev().attune.clone().filter(|_| test_run).and_then(|v| coven_meta::garden::GEM_NAMES.iter().position(|n| *n == v)), save.focus.as_mut()) {
        s.attune = Some(g as u8);
        s.found = dev().found.is_some().then_some(if g as u8 == coven_meta::garden::SKY { coven_meta::focus::Find::Study } else { coven_meta::focus::Find::Bloom });
    }
    // desktop testing (with SIGILS_BANK): SIGILS_WANT=bok_choy makes that her wish, to shoot the wish card's steps
    if let Some(s) = dev().want.clone().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::from_slug(&n)) {
        save.want = Some(s);
    }
    // desktop testing: K (or SIGILS_PLANTS=1|2|3|4) previews every plant, then every crystal, then every mushroom, in their three stages, then the garden teacups
    let mut show_plants: usize = dev().plants.clone().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) % 5;
    let jw = Jewels::new();
    let mut bee = chibi::Art::default(); // the art the pages draw; follows `worn` below
    if let Some(n) = dev().edit.clone().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels.len()).contains(&n)).filter(|_| test_run) {
        (mode, idx) = (Screen::Edit, n - 1); // desktop testing: open the editor on level n
    }
    if dev().stats.is_some() {
        mode = Screen::Stats { from_settings: false }; // desktop testing: open on the play stats
        stats = log::summary(&log::read_all(&log::path()), log::now_ms(), save.created_ms, screens::focus_done::local_offset(clock.now));
    }
    if dev().gallery.is_some() {
        mode = Screen::Gallery; // desktop testing: open on the board-element gallery
    }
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
    // ghost player: SIGILS_GHOST=out.tsv taps a grid over the opening screen, resetting after each tap
    let mut ghost_snap = None; // the board, level, clock and the rest, restored with the save after each tap
    let mut ghost = dev().ghost.clone().filter(|_| test_run).map(|out| {
        let step = 30.0f32;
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
        tour::Ghost { out, pts, tap: 0, phase: 0, since: get_time(), mode, save: save.clone(), sfx: 0, seen: (false, None), log: String::new(), picks: tour::Picks { feed: feed_pick, focus: focus_pick, herb, me: me.clone() } }
    });
    let mut tour = tour::Tour::from_env(test_run);
    loop {
        if let Some(t) = tour.as_mut() {
            t.frame(mode, &mut flow, &mut save, clock.now);
        }
        fake_taps();
        ui::text::set_hand(me.hand as usize); // Create's picks show live; leaving Create unsaved puts it back
        ui::text::warm();
        if let Some(tour::Ghost { out, pts, tap: k, phase, since: t0, mode: m0, save: s0, sfx: sfx0, seen, log: log_, picks: locals }) = ghost.as_mut() {
            let now = get_time();
            let idle = flow.going.is_none() && !flow.busy(mode) && !SHOWN.get().1;
            if *phase == 0 && idle && now - *t0 > if *k == 0 { 2.5 } else { 0.35 } {
                if *k == 0 {
                    // the opening state is whatever settled, so SIGILS_END's Win and Lose count too
                    (*m0, *s0, *locals) = (mode, save.clone(), tour::Picks { feed: feed_pick, focus: focus_pick, herb, me: me.clone() });
                    ghost_snap = Some((pl.clone(), idx, seed, clock.clone(), nudge, paid));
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
                    let picked = (feed_pick.food, focus_pick, herb, me.clone()) != (locals.feed.food, locals.focus, locals.herb, locals.me.clone());
                    let (x, y) = pts[*k];
                    log_.push_str(&format!("{x}\t{y}\t{}\t{}\t{}\t{}\t{}\t{:?}\n", seen.0 as u8, sound as u8, seen.1.is_some() as u8, saved as u8, picked as u8, seen.1.clone().unwrap_or_default()));
                    // reset to the opening state
                    mode = *m0;
                    if mode == Screen::KitchenPlace {
                        screens::kitchen::open(s0, Some(9.0)); // its mode and picks are thread-locals the reset doesn't restore; held past the opening so lockets take taps
                    }
                    save = s0.clone();
                    tour::Picks { feed: feed_pick, focus: focus_pick, herb, me } = locals.clone();
                    if let Some(s) = ghost_snap.clone() {
                        (pl, idx, seed, clock, nudge, paid) = s;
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
        for (key, ev) in [(KeyCode::E, Event::ToggleEdit), (KeyCode::S, Event::ToggleStats), (KeyCode::A, Event::ToggleGallery)] {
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
        if coven_meta::focus::backgrounded(clock.prev, clock.now) {
            note_day(&mut save, clock.now, test_run, &mut noted_day);
        }
        // coming back after days away: the return gift and Reunion, as at launch (#488); the card line below routes `reunion.due`
        if resume_return(&mut save, clock.prev, clock.now) {
            store.write(&save);
        }
        // last_open follows the clock about once a minute, so only a real absence counts as one (#504)
        if refresh_last_open(&mut save, clock.now) {
            store.write(&save);
        }
        clock.ran_out = screen::keep_ran_out(clock.ran_out, mode);
        platform::bell_tick(get_time());
        if std::mem::take(&mut clock.break_out) {
            sfx::play("focus-complete"); // until a break-over take exists (#903)
            platform::buzz(save.sounds[2], platform::Buzz::Bell);
        }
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
            use screens::cup::Cup;
            let k = Mock::new();
            let (mint, violet) = (GEMS[GREEN as usize], GEMS[PURPLE as usize]);
            let rows = [Bud::Plant(Species::Pumpkin), Bud::Plant(Species::BokChoy), Bud::Plant(Species::Strawberry), Bud::Crystal(Crystal::Amethyst)];
            let ends = [(mint, Cup::Empty, "empty"), (mint, Cup::Seeded, "seeded"), (SILVER, Cup::Locked, "locked"), (violet, Cup::Seeded, "seeded")];
            for (r, (bud, (glow, end, word))) in rows.into_iter().zip(ends).enumerate() {
                let y = 230.0 + r as f32 * 170.0;
                let cups = [(Cup::Plant(bud, Sprout), "sprout"), (Cup::Plant(bud, Bud), "bud"), (Cup::Plant(bud, Bloom), "bloom"), (end, word)];
                for (j, (what, label)) in cups.into_iter().enumerate() {
                    let x = 50.0 + j as f32 * 96.67;
                    let glow = if j < 3 { screens::cup::bud_glow(bud) } else { glow };
                    screens::cup::cup(&jw, [&plants, &mushrooms, &crystals], k.p(x, y), 0.85 * k.m, glow, what);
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
        motion::set_reduced(save.calm);
        let shown = flow.shown(mode);
        SHOWN.set((shown, flow.busy(mode)));
        let stars = mode.motion() == motion::Motion::Stars;
        stage::begin(stars, flow.since, flow.going.is_some(), page_pin());
        if mode.motion() == motion::Motion::Popup {
            stage::popup(flow.since, flow.going.is_some(), page_pin());
        } else if mode == Screen::Win {
            stage::popup(screens::win::win_pin().filter(|_| flow.going.is_none()).unwrap_or(flow.since), flow.going.is_some(), None);
            stage::win();
        }
        if stars {
            stage::part(0, Rect::new(0.0, 0.0, screen_width(), screen_height())); // a screen that declares no parts is one
        }
        if !over_board(mode) {
            pose(shown);
        }
        // a sheet's pick is mid-edit only on the visit it was tapped, however the sheet was left (#281)
        feed_pick.tapped = screens::feed::mid_edit(&feed_pick, matches!(mode, Screen::Feed));
        // the accelerometer runs on FocusSetup (#726), and the whole session, cast or not: face down, the break counts (#301, #1030)
        let on_break = save.focus.as_ref().is_some_and(|s| s.phase(clock.now) == coven_meta::focus::Phase::OnBreak);
        let in_session = save.focus.as_ref().is_some_and(|s| s.phase(clock.now) != coven_meta::focus::Phase::Done);
        let touching = screens::sweep::finger_down();
        let p = pointer();
        let began = touching && touch0.is_none(); // a tap counts as moving even if it drifts under 12 px (#1030)
        drifted = touching && (drifted || p.distance(*touch0.get_or_insert(p)) > 12.0 * Mock::new().m);
        touch0 = touch0.filter(|_| touching);
        if in_session && mode != Screen::FocusSetup {
            clock.down = face_down.poll(true, drifted || began, get_time());
            if on_break && !missed_logged && face_down.missed(get_time()) {
                missed_logged = true; // once per break
                let cast = save.focus.as_ref().and_then(|s| s.bonus.as_ref()).is_some_and(|b| !b.roll_due);
                log::log("face_down_missed", &format!("cast={}", u8::from(cast)));
            }
        } else if mode != Screen::FocusSetup {
            (clock.down, _) = (false, face_down.stop());
            missed_logged = false;
        }
        for (ev, fields) in life.step(save.focus.as_ref(), clock.now, clock.down, coven_meta::focus::backgrounded(clock.prev, clock.now), touching, save.session_charms().len()) {
            log::log(ev, &fields);
        }
        let art = chibi::Art::worn(&me); // the wardrobe's pick, else her title's (Create's draft included)
        // the wardrobe draws its own outfits, so a change there decodes her new sprites on the way out, not mid-door (#851)
        if art != bee && !matches!(mode, Screen::Wardrobe | Screen::MothCart) {
            chibi::preload(art);
            bee = art;
        }
        match mode {
            // the phone woke mid-break: the nightlight, whatever screen is under it (#301)
            _ if screens::break_over::resting(&save, clock.now, clock.woke) => screens::break_over::rest(&mut save, clock.now, bee),
            Screen::BodyCharms => evs.extend(screens::body_charms::draw(&mut save, &store, &jw, from.last() == Some(&Screen::FocusSetup))),
            Screen::Stats { .. } => {
                evs.extend(screens::stats::draw(&stats, save.today.played_min(), dev().stats.as_deref() == Some("dev"), &jw));
            }
            Screen::Gallery => {
                fx_page ^= is_key_pressed(KeyCode::F);
                if let Some(page) = controls_page {
                    control::gallery(&jw, page);
                } else if icon_page {
                    icon::sheet(u);
                } else if spell_page {
                    screens::spell_sheet(&jw);
                } else if runes_page {
                    screens::gallery::runes(&jw);
                } else if fx_page {
                    screens::gallery::fx(&jw, u);
                } else {
                    screens::gallery::draw(&jw, u);
                }
            }
            Screen::Edit => {
                if screens::editor::draw(&mut levels, &mut idx, &mut rate, &mut save_err, u, &jw) {
                    evs.push(Event::EditorDone);
                }
            }
            Screen::Main => {
                let today = today(clock.now);
                let recall = coven_meta::journal::recall(&save.journal, today).map(|p| {
                    let short: String = if p.answer.chars().count() > 40 { p.answer.chars().take(38).chain("...".chars()).collect() } else { p.answer.clone() };
                    me.fill(lines.recall(today)).replace("{answer}", &short)
                });
                let ask = save.can_answer(today) && save.journal_declined != Some(today);
                let ev = screens::main_screen::draw(idx + 1, save.progress, save.progress.kingdom(levels.len()), save.bank.moves, store.paused(), &save.garden, &save.caves, screens::house_map::outside_ready(&save), save.next_step(), ask, recall.as_deref(), &save, [&plants, &mushrooms, &crystals], &screens::wish(&me, &lines, &save), &me.cleaned(), save.roll_due(), &jw, bee, save.doing(), fresh.filter(|f| get_time() - f.1 < WAKE_SECS).map(|f| f.0));
                screens::stop_nudge::main_line(&save.today);
                screens::reunion::bunny(save.reunion.mess);
                evs.extend(screens::focus_run::on_main(&save, clock.now).or(ev));
            }
            Screen::Settings => {
                let (on, mut teach, mut calm, mut facedown) = ((if save.deep { &save.allow } else { &save.apps }).iter().filter(|a| a.on).count(), save.tutorial, save.calm, save.facedown);
                evs.extend(screens::settings::draw(&mut save.sounds, &mut teach, &mut calm, &mut facedown, save.deep, &me.name, on, save.body_charms.garland.len(), access.check(get_time(), platform::has_usage_access), &jw, bee));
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
                let deep = save.deep;
                let granted = access.check(get_time(), platform::has_usage_access);
                let ask_exact = exact.check(get_time(), platform::exact_alarm_ask);
                let ev = screens::focus_setup::draw(&mut focus_pick, &mut save, clock.now, (granted, ask_exact), &labels, &jw, bee);
                if save.deep != deep {
                    store.write(&save); // the mode and its first allow-list survive a kill before Begin
                }
                // face-down focus (#620): starts the picked session like Begin; never pauses or stops one
                if face_down.poll(save.facedown, ev.is_some() || drifted, get_time()) {
                    face_down.stop();
                    let n = focus_pick.minutes;
                    screens::focus_setup::begin(&mut save, n, clock.now);
                    platform::buzz(save.sounds[2], platform::Buzz::Fire);
                    evs.push(Event::Begin);
                }
                evs.extend(ev);
                screens::poke::at_with(&me, { let b = screens::focus_setup::BEE; Mock::new().r(b[0], b[1], b[2], b[3]) }, &coven_meta::copy::FOCUS_POKES); // focus lines, not the garden's (#338)
            }
            Screen::Apps { .. } => {
                let (ev, changed) = screens::apps::draw(&mut save, &recent, &labels, &jw);
                if changed {
                    store.write(&save);
                }
                evs.extend(ev)
            }
            Screen::FocusRun => {
                let bell_on = bell.check(get_time(), platform::notifications_allowed);
                evs.extend(screens::focus_run::draw(&mut save, &store, clock.now, bell_on, &jw, bee))
            }
            Screen::FocusDone => {
                evs.extend(screens::focus_done::draw(&mut save, &store, clock.now, &me, &jw, bee, [&plants, &mushrooms, &crystals], fresh.is_some()));
            }
            Screen::Feed => {
                let gift = gift_preview.as_mut().and_then(|p| p.frame(get_time() as f32, &Mock::new(), |_| {}));
                // Hold Feed's controls, including bowl drags, through the dismissal press.
                let shown = SHOWN.get();
                if gift.is_some() { SHOWN.set((shown.0, true)); }
                evs.extend(control::asleep(gift.is_some(), || screens::feed::draw(
                    &mut feed_pick, &mut save, &store, &me, &lines, &jw, bee, [&plants, &mushrooms, &crystals], gift,
                )));
                SHOWN.set(shown);
                if let (Some(preview), Some(frame)) = (&gift_preview, gift) { preview.draw(frame, &jw, &me); }
            }
            Screen::GardenPlace => evs.extend(screens::garden::draw(&mut save, &store, &jw, bee, [&plants, &mushrooms, &crystals])),
            Screen::BarnPlace => {
                evs.extend(screens::barn::draw(&mut save, &store, &jw, &mut barn_home));
            }
            Screen::CavesPlace => evs.extend(screens::caves::draw(&mut save, &store, &jw, [&plants, &mushrooms, &crystals])),
            Screen::Research => evs.extend(screens::coop_study::draw(&mut save, &store, &jw)),
            Screen::House => evs.extend(screens::house_map::draw(screens::house_map::Which::House, &save, &jw, today(clock.now))),
            Screen::Map => evs.extend(screens::house_map::draw(screens::house_map::Which::Map, &save, &jw, today(clock.now))),
            Screen::MothCart => evs.extend(screens::moth::draw(&mut me, &mut save, &store, &jw, today(clock.now))),
            Screen::Wardrobe => evs.extend(screens::wardrobe::draw(&mut me, &mut save, &store, &jw)),
            Screen::Records => evs.extend(screens::records::draw(&mut save, &store, &jw)),
            Screen::KitchenPlace => evs.extend(screens::kitchen::draw(&mut save, &store, &jw, bee, [&plants, &mushrooms, &crystals])),
            Screen::Herbarium => evs.extend(screens::herbarium::draw(&mut herb, &save.garden, &save.barn, save.progress.level(), &jw, [&plants, &mushrooms, &crystals])),
            Screen::Journal => {
                let today = today(clock.now);
                evs.extend(screens::journal::draw(&me, &mut save, &store, &lines, today, &jw))
            }
            Screen::Reunion => evs.extend(screens::reunion::draw(&me, &mut save, &store, &jw, bee)),
            Screen::Create => {
                evs.extend(screens::create::draw(&mut me, &mut save, &store, &jw, bee));
                screens::poke::at(&me, Mock::new().r(103.0, 88.0, 184.0, 166.0));
            }
            Screen::Onboard(beat) => evs.extend(screens::onboard::draw(beat, &mut me, &mut save, &store, &jw, bee)),
            Screen::Home => evs.extend(screens::home::draw(&mut save, &store, &jw, bee)),
            Screen::SaveUnreadable => evs.extend(screens::save_unreadable::draw(&jw)),
            Screen::BreakOver => {
                let was = gift;
                evs.extend(screens::break_over::draw(&mut save, &store, clock.now, &mut gift, &jw, bee));
                if gift && !was {
                    gift_restarts = 0;
                }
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
                    let sparks = std::mem::take(&mut pl.spark_mana);
                    for (m, spark) in save.garden.mana.iter_mut().zip(sparks) {
                        *m = m.saturating_add(spark); // the finale's sparks pay as they are thrown (#1247)
                    }
                    if sparks.iter().any(|&s| s > 0) {
                        store.write(&save); // pay_end's write came before them, and a kill would lose them
                    }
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
                        practice_nudge(&mut pl, &mut save, idx as u32 + 1);
                        store.write(&save);
                    }
                    if gift && pl.game.won() && !pl.credited {
                        pl.game.moves_left = 0; // a gift level spent no moves, so it refunds none (#301)
                    }
                    if let Some(p) = pay_end(&mut pl, &mut save, idx, seed) {
                        paid = (test_seed.or(p.0), p.1);
                        store.write(&save);
                    }
                    if save.bank.is_empty() && !gift && pl.queue.is_empty() && !pl.over() {
                        evs.push(Event::BankRanOut);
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
                screens::board::draw(&pl, &b, &jw);
                screens::board::fx(&pl, &b, &jw);
                if screens::hud::draw(&mut pl, idx + 1, save.bank.moves, u, &jw, &b, &save.satchel, live) {
                    evs.push(Event::OpenPause);
                }
                // On the finishing move, give the last mark time to land before the end card covers the spell.
                if live && !screens::hud::finishing_goal(&pl, get_time() as f32) {
                    if let Some(first) = end_due(&mut pl) {
                        if first {
                            let left = pl.game.goal_left();
                            log::log("end", &format!("level={} won={} moves_left={} par={} goals_left={left}", idx + 1, pl.game.won() as u8, if pl.game.won() { pl.spare } else { pl.game.moves_left }, coven_meta::par::par(idx + 1)));
                            pl.end_t = 0.0;
                            if pl.game.won() {
                                platform::buzz(pl.buzz, platform::Buzz::Win);
                            }
                            gift = false;
                        }
                        evs.push(if pl.game.won() { Event::LevelWon } else { Event::LevelLost });
                    }
                }
                jewel::draw_dust(&pl.dust, u);
                if let Some(g) = pl.guide.filter(|_| live) {
                    screens::intro::guide(&b, g);
                }
                if let Some(it) = pl.intro.filter(|_| live) {
                    screens::intro::element(it, &b, &pl.game, pl.guide, &jw, bee);
                }
                if matches!(mode, Screen::Win | Screen::OutOfMoves) {
                    pl.end_t += get_frame_time();
                }
                pose(shown);
                stage::layer(shown.alpha); // the popup layer fades as one, ended by stage::end
                if nudge {
                    stage::part(screens::stop_nudge::PART, Rect::new(0.0, 0.0, screen_width(), screen_height())); // one part, so its buttons wait for it to land
                    match screens::stop_nudge::draw(&jw, bee) {
                        Some(true) => evs.push(Event::OpenFocus),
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
                            if screens::intro::item(k, &jw, bee) {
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
                            let ev = screens::level_start::draw(&mut pl, idx + 1, save.progress.home(levels.len()), levels[idx].hard, &jw, &save.satchel, screens::level_start::bank_shown(gift, save.bank.moves), coven_meta::wake::woken(&save, coven_meta::wake::Wake::Garden), &b);
                            charm_hint(&pl, idx as u32 + 1, &mut save, &store, &jw);
                            ev
                        }
                    },
                    Screen::Pause => screens::pause::draw(&mut save.sounds, gift && gift_restarts > 0, &jw),
                    Screen::Win => screens::win::draw(&pl, &b, (&save, levels.len()), paid, [&plants, &mushrooms, &crystals], &jw, bee),
                    Screen::OutOfMoves => screens::lose::draw(&pl, paid.1, &jw, bee),
                    Screen::BankEmpty => screens::bank_empty::draw(&jw, bee, &save),
                    _ => None,
                });
                if mode == Screen::BankEmpty && !nudge {
                    screens::poke::at(&me, Mock::new().r(10.0, 169.0, 166.0, 167.0)); // her in screens::bank_empty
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
        let card = screens::break_over::due(&save, clock.now).or(save.reunion.due.then_some(Screen::Reunion)).or(screens::home::due(&save, levels.len()));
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
            let to = screens::garden::back_to(&from, mode, to);
            if screen::moves(mode, to, card, &effects) {
                if !press_sounds(true, sound).contains(&"ui-tap") {
                    TICK.set(false); // one click, never a double
                }
                sound.into_iter().for_each(sfx::play);
            }
            (to, effects)
        };
        // route is Fn, so the plot is picked here; "come and see" shows the first bloom
        if let Some(pot) = evs.iter().find_map(|e| if let Event::OpenPotBloom(p) = *e { Some(p) } else { None }) {
            screens::garden::show(&save.garden, Some(pot));
        } else if evs.contains(&Event::OpenBloom) {
            screens::garden::show(&save.garden, None);
        }
        // planting opens the Garden's seed tray on an empty plot (#656): Win's won seed first, else her wish
        if evs.contains(&Event::OpenPot) {
            screens::garden::plant_next(if mode == Screen::Win { paid.0 } else { save.tray_lead() });
        }
        // the wish card's button: its Plant opens the tray with the wished seed first (#694, #656)
        if screens::marked_go() {
            let step = save.garden.wish_step(&save.caves, save.want);
            let go = format!("{step:?}").split([' ', '(']).next().unwrap_or_default().to_lowercase(); // seed, plant, focus, harvest, feed
            log::log("wish_card", &format!("go={go}"));
        }
        if is_key_pressed(KeyCode::Back) {
            evs.extend(screen::system_back(mode)); // Android's back gesture or button; after the Play block, so a level ending this frame wins
        }
        if let Some((to, effects)) = flow.step(mode, exit_dt(&flow, get_frame_time()), evs, card, route) {
            land_gift(&mut gift, &mut gift_restarts, mode, &effects); // any other new board is never the gift
            for e in effects {
                if e == Effect::NewLevel {
                    idx = (idx + 1) % levels.len();
                    // Win and LevelStart are both board screens, so drop the board track here or music_slot keeps it
                    if let Some(p) = playing.take_if(|p| save.records.stack(records::LEVELS).contains(p)) {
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
            let named = |s: &Screen| matches!(s, Screen::Apps { .. } | Screen::FocusSetup); // the screens that show app names
            let is_apps = |s: &Screen| matches!(s, Screen::Apps { .. });
            if is_apps(&to) && !is_apps(&mode) {
                let now_ms = clock.now * 1000;
                recent = coven_meta::wander::recent(&platform::foreground_log(now_ms.saturating_sub(86_400_000), now_ms)); // FocusSetup never reads `recent` (#989)
            }
            if named(&to) && (!named(&mode) || is_apps(&to) && !is_apps(&mode)) {
                for p in recent.iter().chain(save.apps.iter().map(|a| &a.pkg)) {
                    labels.entry(p.clone()).or_insert_with(|| platform::app_label(p));
                }
            }
            if named(&mode) && !named(&to) {
                (recent, labels) = (Vec::new(), Default::default()); // a day of app history needn't outlive the screen
            }
            if matches!(to, Screen::Stats { .. }) && !matches!(mode, Screen::Stats { .. }) {
                stats = log::summary(&log::read_all(&log::path()), log::now_ms(), save.created_ms, screens::focus_done::local_offset(clock.now));
            }
            if mode == Screen::Create && to != mode {
                // leaving Create drops an unsaved draft
                me = save.bumbleina.clone().unwrap_or_default();
            }
            if screen::gift_ends(mode, to, pl.touched) {
                gift = false;
            }
            if mode == Screen::Play && to != mode {
                // however Play is left (HUD pause, back gesture, level end), the hint must not wait behind it or return on Resume
                pl.idle = 0.0;
                pl.hint = None;
            }
            if mode == Screen::Journal && to != mode {
                screens::journal::leave();
            }
            if mode == Screen::BodyCharms && to != mode {
                screens::body_charms::stop_typing();
            }
            if to == Screen::GardenPlace && from.last() != Some(&Screen::GardenPlace) && mode != to {
                screens::garden::open();
                log::log("nav", &format!("garden_reached_from={mode:?}"));
                garden_since = clock.now;
            }
            if to == Screen::FocusSetup && mode == Screen::GardenPlace {
                log::log("nav", &format!("focus_from_garden_secs={}", clock.now.saturating_sub(garden_since)));
            }
            from = screens::garden::opened_from(&from, mode, to);
            if to != mode && (mode == Screen::Research || to == Screen::Research) {
                screens::coop_study::visit(&save, to == Screen::Research);
            }
            if to == Screen::BarnPlace && mode != to {
                screens::barn::open(page_pin(), { let lv = save.progress.level().max(coven_meta::barn::Animal::Hen.arrives()); save.barn.first_ready(lv).or_else(|| save.barn.first_dark(lv)) }, save.barn.due());
            }
            if to == Screen::CavesPlace && mode != to {
                screens::caves::open(page_pin());
            }
            if to == Screen::Feed && mode != to {
                log::log("feed_open", &format!("food_held={}", screens::feed::food_held(&save)));
            }
            if to == Screen::KitchenPlace && mode != to {
                screens::kitchen::open(&save, page_pin());
            }
            if to != mode {
                screens::hush();
                if to == Screen::FocusDone && clock.ran_out {
                    sfx::play("focus-complete"); // however it ran out, from any screen; End early stays quiet
                    platform::buzz(save.sounds[2], platform::Buzz::Bell);
                }
                screen_sound(mode, to);
            }
            if to == Screen::BankEmpty && mode != Screen::BankEmpty {
                log::log("bank_empty", ""); // the trial's "one more turn" pressure (#906)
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
            if to != mode && (to == Screen::Main || (to == Screen::FocusDone && save.news().is_empty())) {
                let moment = if to == Screen::Main { coven_meta::wake::Moment::Main } else { coven_meta::wake::Moment::FocusDone };
                fresh = coven_meta::wake::take(&mut save, moment, coven_meta::bonus::day(clock.now, screens::focus_done::local_offset(clock.now))).map(|w| (w, get_time()));
                if let Some((w, _)) = fresh {
                    log::log("wake", &format!("{w:?}"));
                    store.write(&save);
                }
            }
            if visits_place(to) {
                save.wins_since_place = 0; // she visited a place (#904)
            }
            if wake_ward_from_settings(&mut save, to) {
                store.write(&save);
            }
            mode = to;
        }
        let board = over_board(mode);
        let music_on = save.sounds[0] && !test_run;
        let taste = screens::moth::listening().filter(|_| mode == Screen::MothCart); // a record's 30 s taste at the moth tailor (#913)
        let want = music_on.then(|| match mode {
            Screen::Records => screens::records::platter(&save.records), // the room plays the record on its platter (#852)
            _ => taste.unwrap_or_else(|| music_slot(mode == Screen::FocusRun, board, board && levels[idx].hard, playing, &mut turns, &save.records)),
        });
        if want != playing {
            if let Some(p) = playing {
                audio::stop_sound(track(&mut music, p).await);
            }
            if let Some(w) = want {
                audio::play_sound(track(&mut music, w).await, audio::PlaySoundParams { looped: true, volume: if test_run { 0.0 } else if mode == Screen::FocusRun { 0.45 } else { 0.6 } });
            }
            let name = want.map_or(String::from("-"), |w| format!("{w} file={}", TRACK_NAMES[w]));
            log::log("music", &format!("slot={name} screen={mode:?}"));
            playing = want;
        } else if music_on && !flow.busy(mode) && (!board || mode == Screen::Win) && mode != Screen::FocusRun {
            if let Some(&next) = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, &turns, &save.records).iter().find(|&&s| music[s].is_none()) {
                track(&mut music, next).await;
            }
        }
        // keep only what plays or is next, so RSS stays near launch instead of climbing to every track decoded
        let keep = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, &turns, &save.records);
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

/// ACE-Step tracks by slot. Each role (home, board, focus, hard) rotates through its slots; hard levels rotate the boss tracks.
/// Molly picks which become defaults, shop items or unlockables later; for now everything rotates.
const TRACKS: [&[u8]; 24] = [
    include_bytes!("../audio/music-home.ogg"),
    include_bytes!("../audio/music-board.ogg"),
    include_bytes!("../audio/music-focus.ogg"),
    include_bytes!("../audio/music-home-2.ogg"),
    include_bytes!("../audio/music-hard.ogg"),
    include_bytes!("../audio/music-board-3.ogg"),
    include_bytes!("../audio/music-board-4.ogg"),
    include_bytes!("../audio/music-board-5.ogg"),
    include_bytes!("../audio/music-focus-2.ogg"),
    include_bytes!("../audio/music-focus-3.ogg"),
    include_bytes!("../audio/music-home-choir.ogg"),
    include_bytes!("../audio/music-home-storybook-1.ogg"),
    include_bytes!("../audio/music-home-storybook-2.ogg"),
    include_bytes!("../audio/music-home-cloudkingdom.ogg"),
    include_bytes!("../audio/music-home-rainyday-1.ogg"),
    include_bytes!("../audio/music-home-rainyday-2.ogg"),
    include_bytes!("../audio/music-home-starrynight-1.ogg"),
    include_bytes!("../audio/music-home-starrynight-2.ogg"),
    include_bytes!("../audio/music-board-6.ogg"),
    include_bytes!("../audio/music-board-7.ogg"),
    include_bytes!("../audio/music-board-8.ogg"),
    include_bytes!("../audio/music-board-9.ogg"),
    include_bytes!("../audio/music-hard-2.ogg"),
    include_bytes!("../audio/music-home-fairyball.ogg"),
];

/// File name per slot, for the `music` log line; tests/source_shapes.rs keeps it in step with `TRACKS`.
const TRACK_NAMES: [&str; 24] = [
    "music-home", "music-board", "music-focus", "music-home-2", "music-hard", "music-board-3", "music-board-4",
    "music-board-5", "music-focus-2", "music-focus-3", "music-home-choir", "music-home-storybook-1",
    "music-home-storybook-2", "music-home-cloudkingdom", "music-home-rainyday-1", "music-home-rainyday-2",
    "music-home-starrynight-1", "music-home-starrynight-2", "music-board-6", "music-board-7", "music-board-8",
    "music-board-9", "music-hard-2", "music-home-fairyball",
];

/// The decoded sound for a slot, decoding it on first use. Desktop decode is synchronous and blocks the frame.
async fn track(cache: &mut [Option<audio::Sound>; TRACKS.len()], slot: usize) -> &audio::Sound {
    if cache[slot].is_none() {
        cache[slot] = Some(audio::load_sound_from_bytes(TRACKS[slot]).await.expect("bundled music"));
    }
    cache[slot].as_ref().unwrap()
}

const HARD_SLOTS: [usize; 2] = [4, 22];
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
    matches!(to, Screen::GardenPlace | Screen::KitchenPlace | Screen::BarnPlace | Screen::CavesPlace | Screen::Feed)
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
        // going home from the gift board spends the one free restart, on purpose (#1054)
        let (_, home) = screen::next(Screen::Pause, Event::Back, false);
        assert!(restarts_gift(true, 0, Screen::Pause, &home));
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
        pouch_dust(&mut pl, Vec2::ZERO, 10.0, 0);
        let base = pl.totals.len() + pl.deal.len();
        assert!(!pl.dust.is_empty() && pl.dust.iter().all(|d| d.goal == Some(base)), "mana dust aims at pouch orb 0, not a blocker chip");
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
        // known gaps (#658): teach_blocker and the seed lesson don't yet land on every deal for these, so they are not asserted
        let gaps = ["element:thick_cloud", "element:storm_cloud", "element:ribbon", "element:jar", "element:stone", "element:bramble", "element:tower", "element:seeds"];
        for it in coven_meta::tutorial::INTROS.iter().filter(|it| !gaps.contains(&it.id)) {
            let level = crate::dev::level(it.level as usize);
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
        bank_steps(&mut pl.purse, &pl.rec.palette, board, &pl.game.twirl().unwrap()); // a teacup twirl, as the tap branch records it (use_item needs a window)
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
    fn the_finales_falls_pay_nothing_per_gem_only_its_sparks_pay() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut pl = Play::new(&level, 1, 1);
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        (pl.credited, pl.spare) = (true, 14);
        // the timed finale: its clearers fire and cascade through the queue, never into the purse
        let (dt, mut t) = (1.0 / 60.0, 0.0);
        while !pl.sparked && t < 12.0 {
            spare_sparks(&mut pl, Vec2::ZERO, 0.0, dt, false);
            t += dt;
            if let Some(ph) = pl.queue.front() {
                pl.t += dt;
                if pl.t >= ph.secs() {
                    (pl.t, _) = (0.0, pl.queue.pop_front());
                }
            }
        }
        assert!(pl.sparked);
        assert_eq!(pl.purse.mana().iter().sum::<u32>(), 14, "12 sparks and the burst's 2, and not a gem more");
        assert_eq!((pl.landed, pl.spark_mana.iter().sum::<u32>()), (pl.purse, 14));
    }

    #[test]
    fn reduced_motion_pays_the_spares_in_her_main_colour() {
        let _serial = crate::ui::local::serial();
        let level = crate::dev::level(1);
        let mut pl = Play::new(&level, 1, 1);
        pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
        (pl.credited, pl.spare, pl.game.cleared) = (true, 5, [0, 0, 7, 0, 3, 0]);
        motion::set_reduced(true);
        spare_sparks(&mut pl, Vec2::ZERO, 0.0, 0.0, false);
        motion::set_reduced(false);
        let mut want = [0; 6];
        want[2] = 5;
        assert_eq!((pl.purse.mana(), pl.landed.mana(), pl.spark_mana), (want, want, want));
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
        land_wave(&mut pl, [(3, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)], [2, 0, 0, 0, 0, 0], 1);
        assert_eq!(pl.landed, Default::default(), "nothing shows before a mote lands");
        pl.dust = vec![mote(0, true)]; // a blocker break's mote at its chip
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.landed, pl.pouch_pulse), (Default::default(), [0.0; 6]), "a break mote leaves the pouch alone");
        pl.dust = vec![mote(base, true), mote(base, false)]; // the finale's mote only shows
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.pouch_pulse[0], pl.pouch_due[0].len()), (1.0, 1), "the first mote lights the orb");
        let mut want = coven_meta::garden::Purse::default();
        want.add_gems(0, 3, 1);
        assert_eq!(pl.landed, want, "and shows the wave's gain, once");
        pl.dust = vec![mote(base, true)];
        land_motes(&mut pl, &targets, 0.0, 1.0);
        assert_eq!((pl.landed, pl.pouch_due[0].len()), (want, 0), "the second mote adds nothing and clears the wave");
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
        purse.add_mana(0, 2);
        purse.add_gems(0, 4, 2);
        land_wave(&mut pl, [(3, 2), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)], [2, 0, 0, 0, 0, 0], 1);
        land_wave(&mut pl, [(4, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)], [1, 0, 0, 0, 0, 0], 2);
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
    fn spare_sparks_fire_every_clearer_inside_the_cap_then_rest() {
        let _serial = crate::ui::local::serial();
        for (spare, seed) in [12, 30, 60].into_iter().flat_map(|sp| (1..=20).map(move |s| (sp, s))) { // above 12 the extras ride the last spark
            let level = crate::dev::level(1);
            let mut pl = Play::new(&level, 1, 1);
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            (pl.credited, pl.spare) = (true, spare);
            pl.fin = Some(Finale { rng: Rng::new(seed), ..Finale::new(&pl.game) }); // each seed picks other cells
            let (cells, goals) = (pl.game.cells.clone(), pl.game.goals.clone());
            let (dt, mut t, mut fires, mut last_fire) = (1.0 / 60.0, 0.0, 0, 0.0);
            while !pl.sparked && t < 14.0 {
                spare_sparks(&mut pl, Vec2::ZERO, 0.0, dt, false);
                t += dt;
                if let Some(ph) = pl.queue.front() {
                    (fires, last_fire) = (fires + 1, t);
                    pl.t += dt; // the board plays each phase for its own time
                    if pl.t >= ph.secs() {
                        (pl.t, _) = (0.0, pl.queue.pop_front());
                    }
                }
            }
            let f = pl.fin.as_ref().unwrap();
            assert_eq!(f.launched, CONVERT_MOST as u32, "twelve sparks, the rest ride the last");
            assert!(f.order.is_empty() && !f.game.cells.iter().any(|c| matches!(c, Cell::Special(..))), "all fired ({fires} fires, {t} s, spare {spare})");
            assert!(last_fire < FINALE_MOST - 0.5, "every clearer fires well inside the cap ({last_fire}, spare {spare}, seed {seed})");
            assert!(pl.sparked && t >= last_fire + FIRE_REST && t < FINALE_MOST, "then rests, without the cap ({t})");
            assert!(pl.queue.is_empty(), "the queue empties before the cap ({t}, spare {spare}, seed {seed})");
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
        assert!(!save.open(t0));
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
        assert_eq!(n(Main, true, &t(1, 1, 0, 0)), [4, 3], "a hard level opens next: its boss track");
        assert_eq!(n(Main, true, &t(1, 1, 0, 1)), [22, 3], "the second boss track after the first");
        assert_eq!(n(FocusSetup, false, &t(1, 1, 1, 0)), [8, 5, 3], "the next focus track is ready before the timer starts");
        assert_eq!(n(Win, false, &t(1, 1, 0, 0)), [5, 3], "Win's next level has its track ready");
    }

    #[test]
    fn every_slot_has_a_track_and_a_role() {
        let _serial = crate::ui::local::serial();
        use coven_meta::records::{BOARD_SLOTS, FOCUS_SLOTS, HOME_SLOTS};
        let roles: Vec<usize> = [&HARD_SLOTS[..], &FOCUS_SLOTS, &HOME_SLOTS, &BOARD_SLOTS].concat();
        let mut sorted = roles.clone();
        sorted.sort();
        assert_eq!(sorted, (0..TRACKS.len()).collect::<Vec<_>>(), "each track has exactly one role");
        assert!(TRACKS.iter().all(|t| t.starts_with(b"OggS")));
    }

    #[test]
    fn track_names_match_tracks() {
        let _serial = crate::ui::local::serial();
        assert_eq!(TRACK_NAMES.len(), TRACKS.len());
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
        assert_eq!(m(false, true, true, Some(1)), 4, "hard level boards get the first boss track");
        assert_eq!(m(false, true, true, Some(4)), 4, "a boss track already playing is kept");
        assert_eq!(m(false, false, false, Some(4)), 3);
        assert_eq!(m(false, true, true, Some(3)), 22, "the next hard level takes the second boss track");
        assert_eq!(m(false, true, true, Some(3)), 4, "boss tracks wrap");
        assert_eq!(m(true, false, false, Some(3)), 2, "first focus is the original");
        assert_eq!(m(true, false, false, Some(2)), 2);
        assert_eq!(m(false, true, false, Some(2)), 5);
        assert_eq!(m(true, false, false, Some(5)), 8, "the next focus session takes the next focus track");
        let boards: Vec<usize> = (0..8).map(|_| m(false, true, false, None)).collect();
        assert_eq!(boards, [6, 7, 18, 19, 20, 21, 1, 5], "boards walk every board track, then wrap");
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
        let mut t = super::Turns { focus: 3, ..Default::default() };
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
        empty_bank_for_bankempty(Screen::BankEmpty, &mut save, false);
        assert_eq!(save.bank.moves, 7);
        empty_bank_for_bankempty(Screen::Main, &mut save, true);
        assert_eq!(save.bank.moves, 7);
        empty_bank_for_bankempty(Screen::BankEmpty, &mut save, true);
        assert_eq!(save.bank.moves, 0);
    }

    #[test]
    fn sigils_end_does_nothing_without_a_test_bank() {
        let _serial = crate::ui::local::serial();
        assert_eq!(end_hook(false, Some("win".into())), None);
        assert_eq!(end_hook(false, Some("lose".into())), None);
        assert_eq!(end_hook(true, Some("win".into())), Some(true));
        assert_eq!(end_hook(true, Some("lose".into())), Some(false));
        assert_eq!(end_hook(true, Some("x".into())), None);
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

}
