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

pub struct Tour {
    out: String,
    log: String,
    next: usize,
    last: f64,
    /// The first frame's time: loading takes seconds before it, so the warm-up counts from here.
    start: f64,
    settled: Option<f64>,
    /// The frame being timed: (screen, phase).
    timing: Option<(String, &'static str)>,
}

impl Tour {
    pub fn from_env(test_run: bool) -> Option<Tour> {
        let out = std::env::var("SIGILS_FRAMES").ok().filter(|_| test_run)?;
        Some(Tour { out, log: String::new(), next: 0, last: get_time(), start: get_time(), settled: None, timing: None })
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
            let since = *self.settled.get_or_insert(now);
            if now - since > DWELL {
                let Some(&to) = TOUR.get(self.next) else {
                    std::fs::write(&self.out, &self.log).expect("SIGILS_FRAMES file");
                    std::process::exit(0); // returning from main segfaults in macroquad's teardown
                };
                (flow.going, flow.since, self.next, self.settled) = (Some((to, vec![])), 0.0, self.next + 1, None);
            }
        } else {
            self.settled = None;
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

    #[test]
    fn every_leg_goes_somewhere_new() {
        // a leg to the screen already showing never starts an exit, so the tour would stall
        assert_ne!(TOUR[0], Screen::Main);
        assert!(TOUR.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn a_frame_is_out_while_leaving_even_if_also_entering() {
        assert_eq!(phase(true, true), "out");
        assert_eq!(phase(false, true), "in");
        assert_eq!(phase(false, false), "idle");
    }
}
