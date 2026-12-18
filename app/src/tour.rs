//! Desktop testing (numeric SIGILS_BANK only), one frame clock and one format: a TSV row per frame,
//! `screen<TAB>phase<TAB>wall ms<TAB>work ms` (wall: since the last frame; work: our own CPU time in it, with the GL submit).
//! - SIGILS_FRAMES=out.tsv walks every screen through its real transitions, then quits. `tools/perf/guard.sh` runs it
//!   and checks a budget. Vsync is off, so a frame costs what it costs.
//!   A wall spike with no work spike is the GPU or compositor.

use crate::dev::dev;
use crate::screen::{Flow, Screen};
use coven_meta::focus::{Session, DEFAULT_PRESET};
use macroquad::{time::get_time, window::get_internal_gl};

/// The tour from Main, in order. Each leg is a real route: the old screen's exit, then the new one's entrance.
pub const TOUR: [Screen; 47] = {
    use Screen::*;
    [
        Journal, Main, Isle, GardenPlace, Herbarium, Main, Isle, BarnPlace, Isle, CavesPlace, Isle, MothCart, Isle, Main, Isle, KitchenPlace, Isle, Wardrobe, Isle, Records, Isle, Research, Isle, Feed, Isle, Main, Charms, Main, Settings, Apps { from_settings: true }, Settings, BodyCharms, Settings,
        Create, Main, FocusSetup, FocusRun, FocusDone, BreakOver, Reunion, Onboard(crate::screen::Beat::Cast), LevelStart,
        Play, Pause, Win, OutOfMoves, BankEmpty,
    ]
};
/// Seconds a screen sits settled before the next leg, so idle animation counts too.
const DWELL: f64 = 1.2;
/// Seconds after the first frame that aren't logged: shaders and fonts warm up on the launch screen's first frames.
const WARM: f64 = 2.0;
/// Seconds a leg may take to settle before the tour gives up, so the game always exits itself.
const LEG_DEADLINE: f64 = 30.0;

/// The screen-local picks the ghost puts back after each tap.
#[derive(Clone)]
pub struct Picks {
    pub feed: crate::screens::feed::FeedPick,
    /// The focus dial (minutes, finger on it, ...).
    pub focus: crate::screens::focus_setup::FocusPick,
    pub herb: [usize; 2],
    pub me: coven_meta::copy::Bumbleina,
}

/// The ghost player (SIGILS_GHOST): taps a grid over the opening screen, resetting after each tap.
pub struct Ghost {
    pub out: String,
    pub pts: Vec<(f32, f32)>,
    /// Index into `pts`.
    pub tap: usize,
    /// 0 waiting to tap, 1 watching the tap.
    pub phase: u8,
    pub since: f64,
    /// The opening state each tap resets to.
    pub mode: Screen,
    pub save: coven_meta::Save,
    pub picks: Picks,
    /// Sounds played before the tap.
    pub sfx: usize,
    /// (screen changed, bubble line) seen since the tap.
    pub seen: (bool, Option<String>),
    pub log: String,
    /// The board, level, clock and the rest, restored with the save after each tap.
    snap: Option<(crate::Play, usize, u64, crate::screens::focus_run::Clock, bool, Paid)>,
}

/// What the last level paid into the garden.
type Paid = (Option<coven_meta::garden::Species>, [u32; 6]);

/// The loop's state the ghost reads and resets, borrowed from `main()` for one frame.
pub struct GhostFrame<'a> {
    pub mode: &'a mut Screen,
    pub flow: &'a mut Flow,
    pub save: &'a mut coven_meta::Save,
    pub pl: &'a mut crate::Play,
    pub idx: &'a mut usize,
    pub seed: &'a mut u64,
    pub clock: &'a mut crate::screens::focus_run::Clock,
    pub nudge: &'a mut bool,
    pub paid: &'a mut Paid,
    pub feed: &'a mut crate::screens::feed::FeedPick,
    pub kitchen: &'a mut crate::screens::kitchen::KitchenUi,
    pub focus: &'a mut crate::screens::focus_setup::FocusPick,
    pub herb: &'a mut [usize; 2],
    pub me: &'a mut coven_meta::copy::Bumbleina,
}

impl Ghost {
    /// SIGILS_GHOST=out.tsv on a test run: a 30 px grid of taps, after a no-tap probe of what changes on its own.
    pub fn from_env(test_run: bool, mode: Screen, save: &coven_meta::Save, picks: Picks) -> Option<Ghost> {
        dev().ghost.clone().filter(|_| test_run).map(|out| {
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
            Ghost { out, pts, tap: 0, phase: 0, since: crate::get_time(), mode, save: save.clone(), sfx: 0, seen: (false, None), log: String::new(), picks, snap: None }
        })
    }

    /// One frame of the ghost: taps the next point when the screen is idle, then logs what the tap did and resets to the opening state.
    pub fn tick(&mut self, f: GhostFrame) {
        let GhostFrame { mode, flow, save, pl, idx, seed, clock, nudge, paid, feed, kitchen, focus, herb, me } = f;
        let Ghost { out, pts, tap: k, phase, since: t0, mode: m0, save: s0, sfx: sfx0, seen, log: log_, picks: locals, snap } = self;
        let now = crate::get_time();
        let idle = flow.going.is_none() && !flow.busy(*mode) && !crate::SHOWN.get().1;
        if *phase == 0 && idle && now - *t0 > if *k == 0 { 2.5 } else { 0.35 } {
            if *k == 0 {
                // the opening state is whatever settled, so SIGILS_END's Win and Lose count too
                (*m0, *s0, *locals) = (*mode, save.clone(), Picks { feed: *feed, focus: *focus, herb: *herb, me: me.clone() });
                *snap = Some((pl.clone(), *idx, *seed, clock.clone(), *nudge, *paid));
            }
            *sfx0 = crate::sfx::PLAYED.load(std::sync::atomic::Ordering::Relaxed);
            *seen = (false, None);
            let (x, y) = pts[*k];
            if x >= 0.0 {
                crate::FAKE.set(Some(crate::ui::frame::Mock::new().p(x, y)));
            }
            (*phase, *t0) = (1, now);
        } else if *phase == 1 {
            if *mode != *m0 || flow.going.is_some() {
                seen.0 = true;
            }
            if let Some(l) = crate::screens::bubble_line() {
                seen.1 = Some(l);
            }
            if now - *t0 > 0.6 {
                let sound = crate::sfx::PLAYED.load(std::sync::atomic::Ordering::Relaxed) > *sfx0;
                let saved = *save != *s0;
                let picked = (feed.food, *focus, *herb, me.clone()) != (locals.feed.food, locals.focus, locals.herb, locals.me.clone());
                let (x, y) = pts[*k];
                log_.push_str(&format!("{x}\t{y}\t{}\t{}\t{}\t{}\t{}\t{:?}\n", seen.0 as u8, sound as u8, seen.1.is_some() as u8, saved as u8, picked as u8, seen.1.clone().unwrap_or_default()));
                // reset to the opening state
                *mode = *m0;
                if *mode == Screen::KitchenPlace {
                    kitchen.open(s0, Some(9.0)); // its mode and picks live outside the save the reset restores; held past the opening so lockets take taps
                }
                *save = s0.clone();
                Picks { feed: *feed, focus: *focus, herb: *herb, me: *me } = locals.clone();
                if let Some(s) = snap.clone() {
                    (*pl, *idx, *seed, *clock, *nudge, *paid) = s;
                    clock.rebase();
                }
                *flow = Flow::new();
                flow.since = 10.0;
                crate::screens::hush();
                *k += 1;
                (*phase, *t0) = (0, now);
                if *k == pts.len() {
                    std::fs::write(&*out, &*log_).unwrap();
                    std::process::exit(0);
                }
            }
        }
    }
}

pub struct Tour {
    out: String,
    /// The start of this frame's own work, and what it came to by the submit.
    work0: f64,
    worked: f64,
    log: String,
    next: usize,
    last: f64,
    /// The first frame's time: loading takes seconds before it, so the warm-up counts from here.
    start: f64,
    settled: Option<f64>,
    /// The leg in flight: (target, time it started).
    leg: Option<(Screen, f64)>,
    /// The frame being timed: (screen, phase).
    timing: Option<(String, &'static str)>,
}

impl Tour {
    pub fn from_env(test_run: bool) -> Option<Tour> {
        let out = dev().frames.clone().filter(|_| test_run)?;
        Some(Tour { out, work0: get_time(), worked: 0.0, log: String::new(), next: 0, last: get_time(), start: get_time(), settled: None, leg: None, timing: None })
    }

    /// Call once a frame, before drawing: logs the frame that just ended and starts the next leg when it's time.
    pub fn frame(&mut self, mode: Screen, flow: &mut Flow, save: &mut coven_meta::Save, clock_now: u64) {
        let now = get_time();
        if let Some((screen, phase)) = self.timing.take() {
            let row = format!("{screen}\t{phase}\t{:.3}\t{:.3}\n", (now - self.last) * 1000.0, self.worked * 1000.0);
            self.log.push_str(&row);
        }
        self.last = now;
        if now - self.start < WARM {
            return;
        }
        if phase(flow.going.is_some(), flow.arriving(mode)) == "idle" {
            self.leg = None;
            let since = *self.settled.get_or_insert(now);
            if now - since > DWELL {
                let Some(&to) = TOUR.get(self.next) else {
                    std::fs::write(&self.out, &self.log).expect("SIGILS_FRAMES file");
                    std::process::exit(0); // returning from main segfaults in macroquad's teardown
                };
                // FocusRun and BankEmpty bounce without their state (#397): start a session as SIGILS_FOCUS_MIN does, empty the bank
                match to {
                    Screen::FocusRun => save.focus = Some(Session::start(clock_now, DEFAULT_PRESET)),
                    Screen::FocusDone => save.focus = None,
                    Screen::BankEmpty => save.bank.moves = 0, // else BankRefilled bounces it to Play at once
                    _ => {}
                }
                (flow.going, flow.since, self.next, self.settled) = (Some((to, vec![])), 0.0, self.next + 1, None);
                self.leg = Some((to, now));
            }
        } else {
            self.settled = None;
            if let Some((to, t0)) = self.leg.filter(|&(_, t0)| now - t0 > LEG_DEADLINE) {
                self.log.push_str(&format!("leg {} to {to:?}\tstall\t{:.3}\t0\n", self.next, (now - t0) * 1000.0));
                std::fs::write(&self.out, &self.log).expect("SIGILS_FRAMES file");
                std::process::exit(1);
            }
        }
        let name = format!("{mode:?}"); // "Apps { from_settings: true }" logs as Apps
        self.timing = Some((name.split(' ').next().unwrap_or_default().to_string(), phase(flow.going.is_some(), flow.arriving(mode))));
    }

    /// Call right before `next_frame`: the draws are batched, so flush them to count the submit as our work.
    pub fn submit(&mut self) {
        unsafe { get_internal_gl() }.flush();
        self.worked = get_time() - self.work0;
    }

    /// Call right after `next_frame` returns.
    pub fn resume(&mut self) {
        self.work0 = get_time();
    }
}

fn phase(leaving: bool, entering: bool) -> &'static str {
    if leaving {
        "out"
    } else if entering {
        "in"
    } else {
        "idle"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Screens the tour leaves out on purpose (desktop-only tools, or reached only from another screen's state).
    const SKIPPED: [Screen; 5] = {
        use Screen::*;
        [Edit, Stats { from_settings: false }, Gallery, SaveUnreadable, Home]
    };
    const VARIANTS: usize = 35;

    /// (a unique index, whether TOUR visits it). No `_` arm: a new Screen variant won't compile until it's placed here.
    fn slot(s: Screen) -> (usize, bool) {
        use Screen::*;
        match s {
            Main => (0, true), LevelStart => (1, true), Play => (2, true), Pause => (3, true), Win => (4, true),
            OutOfMoves => (5, true), Settings => (6, true), Edit => (7, false), Home => (8, false),
            Stats { .. } => (9, false), Gallery => (10, false), BankEmpty => (11, true), FocusSetup => (12, true),
            Apps { .. } => (13, true), FocusRun => (14, true), FocusDone => (15, true), SaveUnreadable => (16, false),
            Feed => (18, true), Herbarium => (19, true), Journal => (20, true),
            Reunion => (21, true), Create => (22, true), Onboard(_) => (23, true), BreakOver => (24, true), GardenPlace => (25, true),
            BarnPlace => (26, true), CavesPlace => (27, true), KitchenPlace => (28, true), Isle => (29, true), BodyCharms => (31, true),
            Wardrobe => (32, true), Records => (17, true), Research => (33, true), MothCart => (30, true), Charms => (34, true),
        }
    }

    #[test]
    fn every_screen_is_toured_or_skipped_by_name() {
        let _serial = crate::ui::local::serial();
        assert!(TOUR.iter().all(|&s| slot(s).1));
        assert!(SKIPPED.iter().all(|&s| !slot(s).1));
        let mut seen: Vec<usize> = TOUR.iter().chain(&SKIPPED).map(|&s| slot(s).0).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, (0..VARIANTS).collect::<Vec<_>>(), "a Screen variant is in neither TOUR nor SKIPPED");
    }

    #[test]
    fn a_frame_is_out_while_leaving_even_if_also_entering() {
        let _serial = crate::ui::local::serial();
        assert_eq!(phase(true, true), "out");
        assert_eq!(phase(false, true), "in");
        assert_eq!(phase(false, false), "idle");
    }
}
