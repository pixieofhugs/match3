//! Desktop testing (numeric SIGILS_BANK only): SIGILS_FRAMES=out.tsv walks every screen through its real
//! transitions, logging how long each frame took, then quits. `tools/perf/guard.sh` runs it and checks a budget.

use crate::screen::{Flow, Screen};
use macroquad::time::get_time;

/// The tour from Main, in order. Each leg is a real route: the old screen's exit, then the new one's entrance.
pub const TOUR: [Screen; 25] = {
    use Screen::*;
    [
        Journal, Main, Herbarium, Main, Feed, Main, PotSheet, Main, Settings, Apps { from_settings: true }, Settings,
        Create { editing: true }, Main, FocusSetup, FocusRun, FocusDone, BreakOver, Reunion, StarterGift, LevelStart,
        Play, Pause, Win, OutOfMoves, BankEmpty,
    ]
};
/// Seconds a screen sits settled before the next leg, so idle animation counts too.
const DWELL: f64 = 1.2;
/// Seconds after the first frame that aren't logged: shaders and fonts warm up on the launch screen's first frames.
const WARM: f64 = 2.0;
/// Seconds a leg may take to settle before the tour gives up, so the game always exits itself.
const LEG_DEADLINE: f64 = 30.0;

pub struct Tour {
    out: String,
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
        let out = std::env::var("SIGILS_FRAMES").ok().filter(|_| test_run)?;
        Some(Tour { out, log: String::new(), next: 0, last: get_time(), start: get_time(), settled: None, leg: None, timing: None })
    }

    /// Call once a frame, before drawing: logs the frame that just ended and starts the next leg when it's time.
    pub fn frame(&mut self, mode: Screen, flow: &mut Flow) {
        let now = get_time();
        if let Some((screen, phase)) = self.timing.take() {
            self.log.push_str(&format!("{screen}\t{phase}\t{:.3}\n", (now - self.last) * 1000.0));
        }
        self.last = now;
        if now - self.start < WARM {
            return;
        }
        if phase(flow.going.is_some(), flow.busy(mode)) == "idle" {
            self.leg = None;
            let since = *self.settled.get_or_insert(now);
            if now - since > DWELL {
                let Some(&to) = TOUR.get(self.next) else {
                    std::fs::write(&self.out, &self.log).expect("SIGILS_FRAMES file");
                    std::process::exit(0); // returning from main segfaults in macroquad's teardown
                };
                (flow.going, flow.since, self.next, self.settled) = (Some((to, vec![])), 0.0, self.next + 1, None);
                self.leg = Some((to, now));
            }
        } else {
            self.settled = None;
            if let Some((to, t0)) = self.leg.filter(|&(_, t0)| now - t0 > LEG_DEADLINE) {
                self.log.push_str(&format!("leg {} to {to:?}\tstall\t{:.3}\n", self.next, (now - t0) * 1000.0));
                std::fs::write(&self.out, &self.log).expect("SIGILS_FRAMES file");
                std::process::exit(1);
            }
        }
        let name = format!("{mode:?}"); // "Apps { from_settings: true }" logs as Apps
        self.timing = Some((name.split(' ').next().unwrap_or_default().to_string(), phase(flow.going.is_some(), flow.busy(mode))));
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
        [Edit, Rig, Stats { from_settings: false }, Gallery, Bloom]
    };
    const VARIANTS: usize = 25;

    /// (a unique index, whether TOUR visits it). No `_` arm: a new Screen variant won't compile until it's placed here.
    fn slot(s: Screen) -> (usize, bool) {
        use Screen::*;
        match s {
            Main => (0, true), LevelStart => (1, true), Play => (2, true), Pause => (3, true), Win => (4, true),
            OutOfMoves => (5, true), Settings => (6, true), Edit => (7, false), Rig => (8, false),
            Stats { .. } => (9, false), Gallery => (10, false), BankEmpty => (11, true), FocusSetup => (12, true),
            Apps { .. } => (13, true), FocusRun => (14, true), FocusDone => (15, true), PotSheet => (16, true),
            Bloom => (17, false), Feed => (18, true), Herbarium => (19, true), Journal => (20, true),
            Reunion => (21, true), Create { .. } => (22, true), StarterGift => (23, true), BreakOver => (24, true),
        }
    }

    #[test]
    fn every_screen_is_toured_or_skipped_by_name() {
        assert!(TOUR.iter().all(|&s| slot(s).1));
        assert!(SKIPPED.iter().all(|&s| !slot(s).1));
        let mut seen: Vec<usize> = TOUR.iter().chain(&SKIPPED).map(|&s| slot(s).0).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, (0..VARIANTS).collect::<Vec<_>>(), "a Screen variant is in neither TOUR nor SKIPPED");
    }

    #[test]
    fn a_frame_is_out_while_leaving_even_if_also_entering() {
        assert_eq!(phase(true, true), "out");
        assert_eq!(phase(false, true), "in");
        assert_eq!(phase(false, false), "idle");
    }
}
