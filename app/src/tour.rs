//! Desktop testing (numeric SIGILS_BANK only), one frame clock and one format: a TSV row per frame,
//! `screen<TAB>phase<TAB>wall ms<TAB>work ms` (wall: since the last frame; work: our own CPU time in it, with the GL submit).
//! - SIGILS_FRAMES=out.tsv walks every screen through its real transitions, then quits. `tools/perf/guard.sh` runs it
//!   and checks a budget. Vsync is off, so a frame costs what it costs.
//! - SIGILS_FRAMELOG=out.tsv only watches: every frame of a normal run is written as it happens (vsync stays on),
//!   for hunting a hitch by hand, e.g. #343's Play to Win. A wall spike with no work spike is the GPU or compositor.

use crate::screen::{Flow, Screen};
use coven_meta::focus::{Session, DEFAULT_PRESET};
use macroquad::{time::get_time, window::get_internal_gl};

/// The tour from Main, in order. Each leg is a real route: the old screen's exit, then the new one's entrance.
pub const TOUR: [Screen; 43] = {
    use Screen::*;
    [
        Journal, Main, Map, GardenPlace, Herbarium, Main, Map, BarnPlace, Map, CavesPlace, Map, Main, House, KitchenPlace, House, Wardrobe, House, Records, House, Research, House, Main, Feed, Main, Settings, Apps { from_settings: true }, Settings, BodyCharms, Settings,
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
    pub focus: (u32, bool, Option<u32>),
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
}

pub struct Tour {
    out: String,
    /// SIGILS_FRAMELOG: log each frame to `out` as it happens, walk nothing, never quit.
    passive: bool,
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
        let var = |k| std::env::var(k).ok().filter(|_| test_run);
        let (out, passive) = var("SIGILS_FRAMES").map(|o| (o, false)).or_else(|| var("SIGILS_FRAMELOG").map(|o| (o, true)))?;
        if passive {
            std::fs::write(&out, "").expect("SIGILS_FRAMELOG file");
        }
        Some(Tour { out, passive, work0: get_time(), worked: 0.0, log: String::new(), next: 0, last: get_time(), start: get_time(), settled: None, leg: None, timing: None })
    }

    /// Call once a frame, before drawing: logs the frame that just ended and starts the next leg when it's time.
    pub fn frame(&mut self, mode: Screen, flow: &mut Flow, save: &mut coven_meta::Save, clock_now: u64) {
        let now = get_time();
        if let Some((screen, phase)) = self.timing.take() {
            let row = format!("{screen}\t{phase}\t{:.3}\t{:.3}\n", (now - self.last) * 1000.0, self.worked * 1000.0);
            if self.passive {
                use std::io::Write;
                // unbuffered: shot() and the tour exit with process::exit, which would drop a buffer's tail
                let _ = std::fs::OpenOptions::new().append(true).open(&self.out).and_then(|mut f| f.write_all(row.as_bytes()));
            } else {
                self.log.push_str(&row);
            }
        }
        self.last = now;
        if now - self.start < WARM {
            return;
        }
        if !self.passive && phase(flow.going.is_some(), flow.arriving(mode)) == "idle" {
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
    const VARIANTS: usize = 34;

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
            BarnPlace => (26, true), CavesPlace => (27, true), KitchenPlace => (28, true), House => (29, true), Map => (30, true), BodyCharms => (31, true),
            Wardrobe => (32, true), Records => (17, true), Research => (33, true),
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
