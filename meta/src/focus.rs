//! Focus sessions: a pomodoro stored as timestamps, so killing the app loses nothing.
//! No clock here: every call takes `now` (plain seconds), so the app can scale it for the 60x dev clock.
//! Time that counts is "active" time: wall time minus paused spans. Focus runs first, then the break.
use crate::MoveBank;
use serde::{Deserialize, Serialize};

/// Focus/break lengths in minutes. "Own" is just a `Preset` the player typed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub focus_min: u32,
    pub break_min: u32,
}

/// The FocusSetup charms: 15 / 25 / 50 (own is the player's own `Preset`).
pub const PRESETS: [Preset; 3] =
    [Preset { focus_min: 15, break_min: 3 }, Preset { focus_min: 25, break_min: 5 }, Preset { focus_min: 50, break_min: 10 }];
pub const DEFAULT_PRESET: Preset = PRESETS[1];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Focusing,
    OnBreak,
    Done,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Session {
    pub start: u64,
    pub focus_secs: u64,
    pub break_secs: u64,
    /// Closed paused spans, (from, to).
    pub paused: Vec<(u64, u64)>,
    /// Start of the pause in progress, if any.
    pub paused_since: Option<u64>,
    /// Set when the player stops early; time freezes here.
    pub ended: Option<u64>,
    /// Minutes already credited to the bank, so a recalc pays only the difference.
    pub paid_min: u32,
    /// The bonuses this session earned, set once when it finishes (see `bonus`).
    #[serde(default)]
    pub bonus: Option<crate::bonus::Bonus>,
}

impl Session {
    pub fn start(now: u64, p: Preset) -> Session {
        Session {
            start: now,
            focus_secs: p.focus_min as u64 * 60,
            break_secs: p.break_min as u64 * 60,
            paused: vec![],
            paused_since: None,
            ended: None,
            paid_min: 0,
            bonus: None,
        }
    }

    /// Seconds of unpaused time since the start, frozen once stopped.
    pub fn active_secs(&self, now: u64) -> u64 {
        let now = self.ended.map_or(now, |e| now.min(e));
        let mut paused: u64 = self.paused.iter().map(|&(a, b)| b.min(now).saturating_sub(a.min(now))).sum();
        if let Some(a) = self.paused_since {
            paused += now.saturating_sub(a);
        }
        now.saturating_sub(self.start).saturating_sub(paused)
    }

    pub fn phase(&self, now: u64) -> Phase {
        let a = self.active_secs(now);
        if self.ended.is_some() || a >= self.focus_secs + self.break_secs {
            Phase::Done
        } else if a >= self.focus_secs {
            Phase::OnBreak
        } else {
            Phase::Focusing
        }
    }

    /// The match-3 is locked while focusing; the break and the end open it.
    pub fn play_locked(&self, now: u64) -> bool {
        self.phase(now) == Phase::Focusing
    }

    pub fn is_paused(&self) -> bool {
        self.paused_since.is_some() && self.ended.is_none()
    }

    /// Whole focused minutes so far (breaks add nothing).
    pub fn earned_min(&self, now: u64) -> u32 {
        (self.active_secs(now).min(self.focus_secs) / 60) as u32
    }

    /// Credits minutes earned since the last call; call every frame, at launch and on resume. Returns what it paid.
    pub fn recalc(&mut self, now: u64, bank: &mut MoveBank) -> u32 {
        let due = self.earned_min(now).saturating_sub(self.paid_min);
        bank.credit(due);
        self.paid_min += due;
        due
    }

    pub fn pause(&mut self, now: u64) {
        if self.paused_since.is_none() && self.ended.is_none() {
            self.paused_since = Some(now.max(self.start));
        }
    }

    pub fn resume(&mut self, now: u64) {
        if let Some(a) = self.paused_since.take() {
            self.paused.push((a, now.max(a)));
        }
    }

    /// Stop early: pays what was earned, then freezes. Returns what it paid.
    pub fn stop(&mut self, now: u64, bank: &mut MoveBank) -> u32 {
        let paid = self.recalc(now, bank);
        self.ended.get_or_insert(now);
        paid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Save;

    const T0: u64 = 1_000_000;
    const P: Preset = DEFAULT_PRESET;

    fn bank() -> MoveBank {
        MoveBank { moves: 0 }
    }

    #[test]
    fn each_minute_pays_one_move_never_twice() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 59, &mut b), 0);
        assert_eq!(s.recalc(T0 + 60, &mut b), 1);
        assert_eq!(s.recalc(T0 + 60, &mut b), 0);
        assert_eq!(s.recalc(T0 + 5 * 60 + 30, &mut b), 4);
        assert_eq!(b.moves, 5);
    }

    #[test]
    fn stopping_early_pays_what_was_earned() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.stop(T0 + 7 * 60 + 40, &mut b), 7);
        assert_eq!(s.phase(T0 + 7 * 60 + 40), Phase::Done);
        assert_eq!(s.recalc(T0 + 3600, &mut b), 0);
        assert_eq!(b.moves, 7);
    }

    #[test]
    fn kill_and_relaunch_pays_the_right_minutes_once() {
        let mut save = Save::new();
        let start_bank = save.bank.moves;
        let mut s = Session::start(T0, P);
        s.recalc(T0 + 3 * 60, &mut save.bank); // 3 paid, then the app is killed
        save.focus = Some(s);
        let json = save.to_json();

        let mut back = Save::from_json(&json).unwrap();
        let mut s = back.focus.take().unwrap();
        assert_eq!(s.recalc(T0 + 10 * 60 + 5, &mut back.bank), 7); // only the difference
        assert_eq!(back.bank.moves, start_bank + 10);
        // relaunching again at the same moment pays nothing
        let mut again = Save::from_json(&{ back.focus = Some(s); back.to_json() }).unwrap();
        assert_eq!(again.focus.as_mut().unwrap().recalc(T0 + 10 * 60 + 5, &mut again.bank), 0);
    }

    #[test]
    fn relaunch_after_the_whole_session_pays_focus_only() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 24 * 3600, &mut b), 25);
        assert_eq!(s.phase(T0 + 24 * 3600), Phase::Done);
    }

    #[test]
    fn paused_spans_pay_nothing() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.recalc(T0 + 120, &mut b); // 2 paid
        s.pause(T0 + 120);
        assert!(s.is_paused());
        assert_eq!(s.recalc(T0 + 120 + 1800, &mut b), 0); // 30 min paused
        s.resume(T0 + 120 + 1800);
        assert_eq!(s.recalc(T0 + 120 + 1800 + 60, &mut b), 1);
        assert_eq!(s.phase(T0 + 120 + 1800 + 60), Phase::Focusing);
        assert_eq!(b.moves, 3);
    }

    #[test]
    fn the_break_pays_nothing() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 25 * 60, &mut b), 25);
        assert_eq!(s.phase(T0 + 25 * 60), Phase::OnBreak);
        assert_eq!(s.recalc(T0 + 29 * 60, &mut b), 0);
        assert_eq!(b.moves, 25);
    }

    #[test]
    fn pausing_the_break_freezes_it_and_keeps_play_open() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.recalc(T0 + 26 * 60, &mut b); // 25 paid, a minute into the break
        s.pause(T0 + 26 * 60);
        let later = T0 + 26 * 60 + 3600;
        assert_eq!(s.recalc(later, &mut b), 0);
        assert_eq!(s.phase(later), Phase::OnBreak); // the break clock froze
        assert!(!s.play_locked(later));
        s.resume(later);
        assert_eq!(s.phase(later + 3 * 60), Phase::OnBreak);
        assert_eq!(s.phase(later + 4 * 60), Phase::Done); // 4 break minutes were left
        assert_eq!(b.moves, 25);
    }

    #[test]
    fn stopping_while_paused_pays_what_was_earned() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.pause(T0 + 3 * 60);
        assert_eq!(s.stop(T0 + 3600, &mut b), 3);
        assert!(!s.is_paused());
        assert_eq!(s.phase(T0 + 3600), Phase::Done);
        assert_eq!(b.moves, 3);
    }

    #[test]
    fn play_is_locked_only_while_focusing() {
        let s = Session::start(T0, P);
        assert!(s.play_locked(T0));
        assert!(s.play_locked(T0 + 25 * 60 - 1));
        assert!(!s.play_locked(T0 + 25 * 60));
        assert_eq!(s.phase(T0 + 29 * 60 + 59), Phase::OnBreak);
        assert!(!s.play_locked(T0 + 30 * 60));
        assert_eq!(s.phase(T0 + 30 * 60), Phase::Done);
    }

    #[test]
    fn old_saves_without_a_session_still_load() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert_eq!(s.focus, None);
    }
}
