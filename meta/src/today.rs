//! Play time (#107): minutes played and focused today, and the play stretch that earns one gentle stop nudge.
//! Pure like the rest of meta: `now` and the local UTC offset come in. A stretch is the play since the last focus session, 6am rollover or 30-min break.
pub use crate::bonus::day;
use serde::{Deserialize, Serialize};

/// Play this long in one stretch and the next level end offers a cheerful exit. Later a for-me vs commercial dial.
pub const NUDGE_SECS: u64 = 20 * 60;
/// A gap between ticks longer than this (app suspended, killed) isn't play.
const MAX_GAP: u64 = 5;
/// A gap this long (30 min) is a real break: the stretch starts over.
const BREAK_GAP: u64 = 30 * 60;
/// Times she may leave a screen without taking its big-button step before that kind rests for the day (#1633).
const SKIPS: u8 = 2;

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Today {
    #[serde(default)]
    day: Option<u64>,
    #[serde(default)]
    played_secs: u64,
    #[serde(default)]
    focused_min: u32,
    #[serde(default)]
    stretch_secs: u64,
    #[serde(default)]
    nudged: bool,
    /// An earned move was drawn from the bank today (#1453), so the board was really played; `roll` clears it daily.
    #[serde(default)]
    spent: bool,
    /// Big-button step kinds she left a screen without taking, and how often today (#1633): two drops a kind below Play.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    skipped: Vec<(u8, u8)>,
    /// Not saved: the last tick this run.
    #[serde(skip)]
    last: Option<u64>,
    /// Saved on the minute saves, so a relaunch after a long break still starts a new stretch.
    #[serde(default)]
    last_seen: Option<u64>,
}

impl Today {
    fn roll(&mut self, now: u64, off: i32) {
        let d = day(now, off);
        if self.day != Some(d) {
            (self.day, self.played_secs, self.focused_min, self.spent) = (Some(d), 0, 0, false);
            self.skipped.clear();
            self.new_stretch();
        }
    }

    /// Call every frame. Counts the time since the last call when `playing`; true when a whole minute passed (worth saving).
    pub fn tick(&mut self, now: u64, off: i32, playing: bool) -> bool {
        self.roll(now, off);
        let past = self.last.replace(now).or(self.last_seen); // last_seen only matters on the first tick after a load
        let gap = past.map_or(0, |t| now.saturating_sub(t));
        if gap >= BREAK_GAP {
            self.new_stretch();
        }
        if !playing || gap > MAX_GAP {
            return false;
        }
        let before = self.played_secs / 60;
        self.played_secs += gap;
        self.stretch_secs += gap;
        let minute = self.played_secs / 60 != before;
        if minute {
            self.last_seen = Some(now);
        }
        minute
    }

    /// Focused minutes paid just now.
    pub fn focused(&mut self, now: u64, off: i32, mins: u32) {
        self.roll(now, off);
        self.focused_min += mins;
    }

    /// The bonus day the last tick or focus rolled to; None before the first.
    pub fn day(&self) -> Option<u64> {
        self.day
    }

    /// She left a screen without taking its big-button step of `kind` (`next::Step::kind`).
    pub fn skip(&mut self, kind: u8) {
        match self.skipped.iter_mut().find(|s| s.0 == kind) {
            Some(s) => s.1 = s.1.saturating_add(1),
            None => self.skipped.push((kind, 1)),
        }
    }

    /// Whether `kind` was skipped twice today.
    pub fn skipped(&self, kind: u8) -> bool {
        self.skipped.iter().any(|&(k, n)| k == kind && n >= SKIPS)
    }

    pub fn spend(&mut self) {
        self.spent = true;
    }
    pub fn spent(&self) -> bool {
        self.spent
    }

    pub fn played_min(&self) -> u32 {
        (self.played_secs / 60) as u32
    }
    pub fn focused_min(&self) -> u32 {
        self.focused_min
    }

    pub fn nudge_due(&self) -> bool {
        !self.nudged && self.stretch_secs >= NUDGE_SECS
    }
    /// The card was shown: no second one this stretch.
    pub fn mark_nudged(&mut self) {
        self.nudged = true;
    }
    /// A fresh stretch: a focus session began, the day rolled at 6am, or she took a 30-min break.
    pub fn new_stretch(&mut self) {
        (self.stretch_secs, self.nudged) = (0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{focus::DEFAULT_PRESET, Save};

    const T0: u64 = 1_700_000_000;

    /// Plays `secs` seconds, a tick a second.
    fn play(t: &mut Today, from: u64, secs: u64) -> u64 {
        (from..=from + secs).for_each(|n| _ = t.tick(n, 0, true));
        from + secs
    }

    #[test]
    fn nudge_comes_after_the_threshold_once_per_stretch() {
        let mut t = Today::default();
        let n = play(&mut t, T0, NUDGE_SECS - 1);
        assert!(!t.nudge_due());
        let n = play(&mut t, n, 1);
        assert!(t.nudge_due());
        t.mark_nudged();
        play(&mut t, n, 3600);
        assert!(!t.nudge_due(), "never repeats in a stretch");
    }

    #[test]
    fn a_new_focus_session_starts_a_new_stretch() {
        let mut s = Save::new();
        play(&mut s.today, T0, NUDGE_SECS);
        s.today.mark_nudged();
        s.begin(T0 + 5000, DEFAULT_PRESET);
        assert!(!s.today.nudge_due());
        play(&mut s.today, T0 + 5000, NUDGE_SECS);
        assert!(s.today.nudge_due());
    }

    #[test]
    fn it_survives_a_relaunch_and_a_long_gap_is_not_play() {
        let mut s = Save::new();
        let n = play(&mut s.today, T0, 600);
        s.today.focused(n, 0, 25);
        let mut back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!((back.today.played_min(), back.today.focused_min()), (10, 25));
        back.today.tick(n + 7200, 0, true); // relaunched two hours later
        back.today.tick(n + 7201, 0, true);
        assert_eq!(back.today.played_min(), 10);
        play(&mut back.today, n + 7201, NUDGE_SECS - 600);
        assert!(!back.today.nudge_due(), "two hours away is a break, even across a relaunch");
    }

    #[test]
    fn a_long_break_starts_a_new_stretch() {
        let mut t = Today::default();
        let n = play(&mut t, T0, NUDGE_SECS);
        t.mark_nudged();
        t.tick(n + BREAK_GAP, 0, false); // she put the phone down
        assert!(!t.nudge_due());
        let n = play(&mut t, n + BREAK_GAP, NUDGE_SECS);
        assert!(t.nudge_due(), "a second nudge after the break");
        let _ = n;
    }

    #[test]
    fn paused_or_away_time_is_not_counted() {
        let mut t = Today::default();
        (T0..T0 + 600).for_each(|n| _ = t.tick(n, 0, false));
        assert_eq!(t.played_min(), 0);
    }

    #[test]
    fn the_figures_and_the_stretch_reset_at_6am_local() {
        let off = -8 * 3600;
        let six_am_local = (T0 / 86_400 + 1) * 86_400 + 6 * 3600 + 8 * 3600;
        assert_eq!(day(six_am_local, off), day(six_am_local - 1, off) + 1);
        let mut t = Today::default();
        t.focused(six_am_local - 600, off, 25);
        (six_am_local - 600..six_am_local - 1).for_each(|n| _ = t.tick(n, off, true));
        assert_eq!((t.played_min(), t.focused_min()), (9, 25));
        t.tick(six_am_local, off, true);
        assert_eq!((t.played_min(), t.focused_min()), (0, 0));
        assert!(t.stretch_secs < 60, "the new day starts a new stretch");
    }

    #[test]
    fn old_saves_load() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":12}}").unwrap();
        assert_eq!(s.today, Today::default());
    }
}
