//! Focus sessions: a pomodoro stored as timestamps, so killing the app loses nothing.
//! No clock here: every call takes `now` (plain seconds), so the dev clock (F) can speed a session up by moving its start back.
//! Time that counts is "active" time: wall time minus paused spans. Focus runs first, then the break.
use crate::MoveBank;
use crate::presence::{Presence, Why};
use serde::{Deserialize, Serialize};

/// The focus running out by itself between two frames: it was focusing and now isn't, and the player didn't stop it (#70).
pub fn ran_out(prev: Option<Phase>, now: Phase, ended: bool) -> bool {
    prev == Some(Phase::Focusing) && now != Phase::Focusing && !ended
}

/// Stars a `mins`-minute spell weaves per focused minute (#1525): a short spell lights one every 30 s so its star
/// still looks good, from 15 minutes up one a minute. Visual only: pay stays per minute.
pub fn stars_per_min(mins: usize) -> usize {
    if mins < 15 { 2 } else { 1 }
}

/// Stars in a `mins`-minute spell: the fewest any spell has is 10.
pub fn stars_for(mins: usize) -> usize {
    mins.max(1) * stars_per_min(mins)
}

/// A frame gap long enough that the app was backgrounded, not just slow (#105).
pub fn backgrounded(last: u64, now: u64) -> bool {
    now.saturating_sub(last) > 2
}

/// The Unix ms to read the screen log over for a gap [from, to]: a minute early, since frames run on after the
/// screen sleeps and `screen_on` needs the state at `from` (#1639).
pub fn screen_window(from: u64, to: u64) -> (u64, u64) {
    (from.saturating_sub(60) * 1000, to * 1000)
}

/// The screen-on spans, in seconds, within a background gap [from, to] (#301). `log` is the phone's screen log, one
/// "<unix ms> +" (on) or "<unix ms> -" (off) per line (`platform::screen_log`). The game drew a frame at `from` and
/// draws again at `to`, so the screen starts on, and a gap with no lines was screen-on throughout; lines before `from`
/// (`screen_window`) set the state it starts in. `awake`: the last frame's screen state; when it was off and the window
/// holds no line before `from` (the screen slept over a minute before it), the gap starts off.
pub fn screen_on(log: &str, from: u64, to: u64, awake: bool) -> Vec<(u64, u64)> {
    let (mut on, mut out) = (awake.then_some(from), vec![]);
    for (ms, sign) in log.lines().filter_map(|l| l.split_once(' ')) {
        let Ok(ms) = ms.parse::<u64>() else { continue };
        let t = ((ms + 500) / 1000).clamp(from, to);
        match (sign.trim(), on) {
            ("+", None) => on = Some(t),
            ("-", Some(a)) => {
                out.push((a, t));
                on = None;
            }
            _ => {}
        }
    }
    out.extend(on.map(|a| (a, to)));
    out.retain(|&(a, b)| b > a);
    out
}

/// Moves `min` paid focus minutes pay at `rate` (x10 fixed point, `trial::DEFAULT_RATE` = 1 a minute), bonuses aside.
/// The one pay function: `recalc` credits through it and BankEmpty promises with it (#992).
pub fn moves_for(min: u32, rate: u16) -> u32 {
    (min as u64 * rate as u64 / 10) as u32
}

/// Focus/break lengths in minutes. "Own" is just a `Preset` the player typed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub focus_min: u32,
    pub break_min: u32,
}

/// Reference lengths 15 / 25 / 50 for the month and bloom (FocusSetup winds its own, 5 to 60).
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
    /// Original length when “back early” shortened the break; the welcome moon keeps the fraction rested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    planned_break_secs: Option<u64>,
    /// Closed paused spans, (from, to).
    pub paused: Vec<(u64, u64)>,
    /// Start of the pause in progress, if any.
    pub paused_since: Option<u64>,
    /// Set when the player stops early; time freezes here.
    pub ended: Option<u64>,
    /// Minutes already credited to the bank, so a recalc pays only the difference.
    pub paid_min: u32,
    /// Focused minutes a distraction app (`wander`) or another game screen (`away`) had most of; judged once, like `paid_min`, and never paid.
    #[serde(default)]
    pub wandered_min: u32,
    /// Base pay per paid minute, x10 (`Save::pay_rate` when it began, so a day rolling over mid-session never changes it).
    #[serde(default = "crate::trial::default_rate")]
    pub rate: u16,
    /// The bonuses this session earned, set once when it finishes (see `bonus`).
    #[serde(default)]
    pub bonus: Option<crate::bonus::Bonus>,
    /// Closed spans, (from, to), with the game in front on a screen other than the circle (#105); judged like `wander`.
    #[serde(default)]
    pub away: Vec<(u64, u64)>,
    /// Start of the away span in progress. Saved, so a relaunch's tick closes it at the last wall time seen (#1022).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away_since: Option<u64>,
    /// Saves from before #1645 only: closed break spans with the phone awake. Read as `On` spans, never written now.
    #[serde(default)]
    pub awake: Vec<(u64, u64)>,
    /// Saves from before #1645 only: the awake span in progress, closed by `close_away`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awake_since: Option<u64>,
    /// Closed presence spans of the break, (from, to, presence) (#1645): the break counts only while she is not `On` the phone.
    /// Written on each transition, on pause and from the OS log after a gap, so a kill or an install can't change the result.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<(u64, u64, Presence)>,
    /// The presence span in progress, from when it began. Saved, so a relaunch closes it at the last wall time seen (#1022).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<(u64, Presence)>,
    /// The break's welcome-back spell was cast (#301): one per break.
    #[serde(default)]
    pub welcomed: bool,
    /// This session's break list (#898), by body charm name, at most 4; empty on a save from before it (the last picks then).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charms: Vec<String>,
    /// The shelf item this session is for (#1302); None is "just focus".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<u32>,
    /// This session is the journey's setting-up spell (#1468); the bits are the setup jobs she has ticked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell: Option<u8>,
    /// Deep mode (an allow-list) when it began, so flipping the pill mid-session never changes the rule (#1068); gentle by default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deep: bool,
    /// The mana colour poured in at Begin (#449), `garden::POUR` of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attune: Option<u8>,
    /// What its attuned moment found when it settled, for FocusDone's third charm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<Find>,
    /// The face she picked for this session (#1472): it lifts people or rest charms to the top of its break list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mood: Option<crate::mood::Feeling>,
}

/// A find an attuned session settled with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Find {
    /// A shimmer bloom (mint).
    Bloom,
    /// A finished study's bonus blueprint, or extra study time when none was left (sky).
    Study,
}

impl Session {
    pub fn start(now: u64, p: Preset) -> Session {
        Session {
            start: now,
            focus_secs: p.focus_min as u64 * 60,
            break_secs: p.break_min as u64 * 60,
            planned_break_secs: None,
            paused: vec![],
            paused_since: None,
            ended: None,
            paid_min: 0,
            wandered_min: 0,
            rate: crate::trial::DEFAULT_RATE,
            bonus: None,
            away: vec![],
            away_since: None,
            awake: vec![],
            awake_since: None,
            spans: vec![],
            since: None,
            welcomed: false,
            charms: vec![],
            task: None,
            spell: None,
            deep: false,
            attune: None,
            found: None,
            mood: None,
        }
    }

    /// Seconds of unpaused time since the start, frozen once stopped.
    pub fn active_secs(&self, now: u64) -> u64 {
        let now = self.ended.map_or(now, |e| now.min(e));
        let mut paused: u64 = self.paused.iter().map(|&(a, b)| b.min(now).saturating_sub(a.min(now))).sum();
        if let Some(a) = self.paused_since {
            paused += now.saturating_sub(a);
        }
        let open = self.since.filter(|(_, p)| p.is_on()).map(|(a, _)| (a, now));
        let old = self.awake_since.map(|a| (a, now));
        paused += self.on_spans().chain(open).chain(old).map(|(a, b)| b.min(now).saturating_sub(a.min(now))).sum::<u64>();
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

    /// The spell's star count (`stars_for` its minutes).
    pub fn stars(&self) -> usize {
        stars_for((self.focus_secs / 60) as usize)
    }

    /// Stars lit so far: one per 30 s of focus on a short spell, one per minute on a longer one.
    pub fn lit_stars(&self, now: u64) -> usize {
        let step = 60 / stars_per_min((self.focus_secs / 60) as usize) as u64;
        ((self.active_secs(now).min(self.focus_secs) / step) as usize).min(self.stars())
    }

    /// Whole focused minutes so far (breaks add nothing).
    pub fn earned_min(&self, now: u64) -> u32 {
        (self.active_secs(now).min(self.focus_secs) / 60) as u32
    }

    /// Focused minutes not yet judged paid or wandered; when there are some, `recalc` wants the usage log.
    pub fn unjudged(&self, now: u64) -> u32 {
        self.earned_min(now).saturating_sub(self.paid_min + self.wandered_min)
    }

    /// Judges each focused minute finished since the last call and credits the ones that pay; call every frame,
    /// at launch and on resume. `blocked` is when a distraction app was in front, in ms (`wander::blocked`);
    /// a minute is wandered when one was in front for more than 30 of its 60 seconds. Returns what it paid.
    pub fn recalc(&mut self, now: u64, bank: &mut MoveBank, blocked: &[(u64, u64)]) -> u32 {
        let open = self.away_since.map(|a| (a, now));
        let mut blocked = blocked.to_vec();
        blocked.extend(self.away.iter().chain(&open).map(|&(a, b)| (a * 1000, b * 1000)));
        let (mut due, before) = (0, self.paid_min);
        for _ in 0..self.unjudged(now) {
            let min = (self.paid_min + self.wandered_min) as u64;
            // each second's middle, in wall time
            let away = (0..60).filter(|i| {
                let ms = self.wall(min * 60 + i) * 1000 + 500;
                blocked.iter().any(|&(a, b)| a <= ms && ms < b)
            });
            if away.count() > 30 {
                self.wandered_min += 1;
            } else {
                self.paid_min += 1;
                due += 1;
            }
        }
        // cumulative, so a fractional rate never drifts from moves_for(paid_min)
        bank.credit(moves_for(self.paid_min, self.rate) - moves_for(before, self.rate));
        due
    }

    /// Call every frame (#105): `away` is the game in front on any screen but the circle. While focusing, those
    /// spans wander; time in the background never does, so it pays.
    pub fn look(&mut self, now: u64, away: bool) {
        match (away && self.phase(now) == Phase::Focusing, self.away_since) {
            (true, None) => self.away_since = Some(now),
            (false, Some(a)) => {
                self.away.push((a, now));
                self.away_since = None;
            }
            _ => {}
        }
    }

    /// The closed spans with the phone in hand: the break doesn't run through them.
    fn on_spans(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.spans.iter().filter(|s| s.2.is_on()).map(|&(a, b, _)| (a, b)).chain(self.awake.iter().copied())
    }

    /// Call every frame (#301, #1645) with `presence` of the signals. Only the break is tracked, and not while paused: a
    /// transition closes the span in progress and opens the next. Off and Unknown let the break run, On holds it (nothing resets).
    /// True when the phone just came on.
    pub fn note(&mut self, now: u64, p: Presence) -> bool {
        let want = (self.phase(now) == Phase::OnBreak && !self.is_paused()).then_some(p);
        let was = self.since;
        if was.map(|(_, q)| q) == want {
            return false;
        }
        self.close_presence(now);
        self.since = want.map(|p| (now, p));
        want.is_some_and(Presence::is_on) && !was.is_some_and(|(_, q)| q.is_on())
    }

    /// Writes the span in progress as closed at `at`.
    fn close_presence(&mut self, at: u64) {
        if let Some((a, p)) = self.since.take() {
            self.store(a, at.max(a), p);
        }
    }

    /// Stores a closed span, cut to the break: before it, or once the break has run out, nothing counts (focus time in the
    /// background still counts, #105; screen-on after the break ended is never held). An off-phone span ends where the break does.
    fn store(&mut self, a: u64, b: u64, p: Presence) {
        // a relaunch's gap starts at a stale `last_open`: what is already stored stands, never counted twice or relabelled
        let a = a.max(self.wall(self.focus_secs)).max(self.spans.iter().map(|s| s.1).max().unwrap_or(0));
        if b <= a || self.phase(a) != Phase::OnBreak {
            return;
        }
        let b = if p.is_on() { b } else { b.min(a + (self.focus_secs + self.break_secs).saturating_sub(self.active_secs(a))) };
        self.spans.push((a, b, p));
    }

    /// Fills the gap [last, now] while the process was away or dead from the OS screen log (#1645): screen-on is another app
    /// (On), screen-off is asleep (Off), and no log at all is Unknown (generous). Call after `close_away(last)`, before the frame logic.
    pub fn fill_gap(&mut self, last: u64, now: u64, log: Option<&str>, was_awake: bool) {
        if self.is_paused() {
            return;
        }
        let Some(log) = log else { return self.store(last, now, Presence::Unknown) };
        let mut at = last;
        for (a, b) in screen_on(log, last, now, was_awake) {
            self.store(at, a, Presence::Off(Why::ScreenSleep));
            self.store(a, b, Presence::On(Why::App));
            at = b;
        }
        self.store(at, now, Presence::Off(Why::ScreenSleep));
    }

    /// Seconds of the break spent with the phone awake (#1019).
    pub fn awake_secs(&self) -> u64 {
        self.on_spans().map(|(a, b)| b.saturating_sub(a)).sum()
    }

    /// Some gap of the break had no screen log, so `awake_secs` is a floor (#1019).
    pub fn screen_unknown(&self) -> bool {
        self.spans.iter().any(|s| s.2 == Presence::Unknown)
    }

    /// Fraction of the planned break actually spent resting, frozen at return.
    pub fn rested_fraction(&self, now: u64) -> f32 {
        let rested = self.active_secs(now).saturating_sub(self.focus_secs).min(self.break_secs);
        rested as f32 / self.planned_break_secs.unwrap_or(self.break_secs).max(1) as f32
    }

    /// "i'm back early" (#301): the break ends where it is, as if it had run out.
    pub fn end_break(&mut self, now: u64) {
        self.close_presence(now);
        self.planned_break_secs.get_or_insert(self.break_secs);
        self.break_secs = self.active_secs(now).saturating_sub(self.focus_secs).min(self.break_secs);
    }

    /// Closes the open spans at `at`, the last frame before the app was backgrounded (#105).
    pub fn close_away(&mut self, at: u64) {
        if let Some(a) = self.away_since.take() {
            self.away.push((a, at.max(a)));
        }
        if let Some(a) = self.awake_since.take() {
            self.store(a, at.max(a), Presence::On(Why::Game));
        }
        self.close_presence(at);
    }

    /// When the phone's two bells should ring (#106): (focus end, break end). A pause, stop or finish cancels them.
    pub fn bells(&self, now: u64) -> (Option<u64>, Option<u64>) {
        let at = |secs: u64| (!self.is_paused() && self.ended.is_none() && self.active_secs(now) < secs).then(|| now + secs - self.active_secs(now));
        (at(self.focus_secs), at(self.focus_secs + self.break_secs))
    }

    /// The break ran out on its own (not stopped) within the last hour: time for the BreakOver card (#106).
    /// The hour keeps tomorrow's launch from asking about yesterday's break.
    pub fn break_over(&self, now: u64) -> bool {
        let end = self.focus_secs + self.break_secs;
        self.ended.is_none() && (end..end + 3600).contains(&self.active_secs(now))
    }

    /// The wall-clock second of `active` seconds of unpaused time.
    pub(crate) fn wall(&self, active: u64) -> u64 {
        let mut t = self.start + active;
        for &(a, b) in &self.paused {
            if a <= t {
                t += b - a;
            }
        }
        t
    }

    /// The wall clock was set back by `d` seconds: move every timestamp with it, so earned time isn't lost (#496).
    pub fn shift_back(&mut self, d: u64) {
        let back = |t: &mut u64| *t = t.saturating_sub(d);
        back(&mut self.start);
        for (a, b) in self.paused.iter_mut().chain(&mut self.away).chain(&mut self.awake) {
            back(a);
            back(b);
        }
        for (a, b, _) in &mut self.spans {
            back(a);
            back(b);
        }
        if let Some((a, _)) = &mut self.since {
            back(a);
        }
        for t in [&mut self.paused_since, &mut self.ended, &mut self.away_since, &mut self.awake_since].into_iter().flatten() {
            back(t);
        }
    }

    pub fn pause(&mut self, now: u64) {
        self.close_presence(now);
        if self.paused_since.is_none() && self.ended.is_none() {
            self.paused_since = Some(now.max(self.start));
        }
    }

    pub fn resume(&mut self, now: u64) {
        if let Some(a) = self.paused_since.take() {
            self.paused.push((a, now.max(a)));
        }
    }

    /// Stop early: time freezes here; the next `recalc` pays whatever is still unjudged.
    pub fn stop(&mut self, now: u64) {
        self.ended.get_or_insert(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{wander, Save};
    use crate::presence::{Presence, Why};

    const ON: Presence = Presence::On(Why::Game);
    const OFF: Presence = Presence::Off(Why::FaceDown);

    const T0: u64 = 1_000_000;
    const P: Preset = DEFAULT_PRESET;

    #[test]
    fn a_30s_tick_lights_the_next_star_on_a_short_spell() {
        let mut s = Session::start(T0, Preset { focus_min: 5, break_min: 1 });
        assert_eq!((s.stars(), s.lit_stars(T0 + 29), s.lit_stars(T0 + 30), s.lit_stars(T0 + 60)), (10, 0, 1, 2));
        s.focus_secs = 15 * 60;
        assert_eq!((s.stars(), s.lit_stars(T0 + 59), s.lit_stars(T0 + 60), s.lit_stars(T0 + 99_999)), (15, 0, 1, 15));
    }

    #[test]
    fn setting_the_clock_back_keeps_the_earned_minutes() {
        let mut s = Session::start(T0, P);
        s.pause(T0 + 120);
        s.resume(T0 + 180);
        s.pause(T0 + 400);
        s.stop(T0 + 500);
        let before = s.active_secs(T0 + 600);
        s.shift_back(3600);
        assert_eq!(s.active_secs(T0 + 600 - 3600), before);
        assert_eq!((s.start, s.paused[0], s.paused_since, s.ended), (T0 - 3600, (T0 - 3480, T0 - 3420), Some(T0 - 3200), Some(T0 - 3100)));
    }

    #[test]
    fn ran_out_is_the_focusing_edge_the_player_did_not_make() {
        use Phase::*;
        assert!(ran_out(Some(Focusing), Done, false)); // skipped OnBreak entirely
        assert!(ran_out(Some(Focusing), OnBreak, false));
        assert!(!ran_out(Some(Focusing), Done, true)); // End early
        assert!(!ran_out(Some(OnBreak), Done, false));
        assert!(!ran_out(None, Done, false));
    }

    #[test]
    fn a_long_frame_gap_closes_the_away_span_at_the_last_frame() {
        assert!(!backgrounded(100, 102));
        assert!(backgrounded(100, 103));
        let mut s = Session::start(T0, P);
        s.look(T0 + 10, true);
        s.close_away(T0 + 12);
        assert_eq!((s.away.clone(), s.away_since), (vec![(T0 + 10, T0 + 12)], None));
        s.close_away(T0 + 99); // none open: nothing to close
        assert_eq!(s.away.len(), 1);
    }

    fn bank() -> MoveBank {
        MoveBank { moves: 0 }
    }

    #[test]
    fn each_minute_pays_one_move_never_twice() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 59, &mut b, &[]), 0);
        assert_eq!(s.recalc(T0 + 60, &mut b, &[]), 1);
        assert_eq!(s.recalc(T0 + 60, &mut b, &[]), 0);
        assert_eq!(s.recalc(T0 + 5 * 60 + 30, &mut b, &[]), 4);
        assert_eq!(b.moves, 5);
    }

    #[test]
    fn stopping_early_pays_what_was_earned() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.stop(T0 + 7 * 60 + 40);
        assert_eq!(s.recalc(T0 + 7 * 60 + 50, &mut b, &[]), 7);
        assert_eq!(s.phase(T0 + 7 * 60 + 40), Phase::Done);
        assert_eq!(s.recalc(T0 + 3600, &mut b, &[]), 0);
        assert_eq!(b.moves, 7);
    }

    #[test]
    fn kill_and_relaunch_pays_the_right_minutes_once() {
        let mut save = Save::new();
        let start_bank = save.bank.moves;
        let mut s = Session::start(T0, P);
        s.recalc(T0 + 3 * 60, &mut save.bank, &[]); // 3 paid, then the app is killed
        save.focus = Some(s);
        let json = save.to_json();

        let mut back = Save::from_json(&json).unwrap();
        let mut s = back.focus.take().unwrap();
        assert_eq!(s.recalc(T0 + 10 * 60 + 5, &mut back.bank, &[]), 7); // only the difference
        assert_eq!(back.bank.moves, start_bank + 10);
        // relaunching again at the same moment pays nothing
        let mut again = Save::from_json(&{ back.focus = Some(s); back.to_json() }).unwrap();
        assert_eq!(again.focus.as_mut().unwrap().recalc(T0 + 10 * 60 + 5, &mut again.bank, &[]), 0);
    }

    #[test]
    fn relaunch_after_the_whole_session_pays_focus_only() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 24 * 3600, &mut b, &[]), 25);
        assert_eq!(s.phase(T0 + 24 * 3600), Phase::Done);
    }

    #[test]
    fn paused_spans_pay_nothing() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.recalc(T0 + 120, &mut b, &[]); // 2 paid
        s.pause(T0 + 120);
        assert!(s.is_paused());
        assert_eq!(s.recalc(T0 + 120 + 1800, &mut b, &[]), 0); // 30 min paused
        s.resume(T0 + 120 + 1800);
        assert_eq!(s.recalc(T0 + 120 + 1800 + 60, &mut b, &[]), 1);
        assert_eq!(s.phase(T0 + 120 + 1800 + 60), Phase::Focusing);
        assert_eq!(b.moves, 3);
    }

    #[test]
    fn a_full_session_settles_to_moves_for_at_every_rate() {
        for rate in [10, 15, 22] {
            let (mut s, mut b) = (Session::start(T0, P), bank());
            s.rate = rate;
            for m in 1..=25 {
                s.recalc(T0 + m * 60, &mut b, &[]); // minute by minute, as the frames pay it
            }
            assert_eq!(b.moves, moves_for(25, rate), "rate {rate}");
        }
        assert_eq!(moves_for(25, 22), 55);
    }

    #[test]
    fn the_break_pays_nothing() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 25 * 60, &mut b, &[]), 25);
        assert_eq!(s.phase(T0 + 25 * 60), Phase::OnBreak);
        assert_eq!(s.recalc(T0 + 29 * 60, &mut b, &[]), 0);
        assert_eq!(b.moves, 25);
    }

    #[test]
    fn pausing_the_break_freezes_it_and_keeps_play_open() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.recalc(T0 + 26 * 60, &mut b, &[]); // 25 paid, a minute into the break
        s.pause(T0 + 26 * 60);
        let later = T0 + 26 * 60 + 3600;
        assert_eq!(s.recalc(later, &mut b, &[]), 0);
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
        s.stop(T0 + 3600);
        assert_eq!(s.recalc(T0 + 3600, &mut b, &[]), 3); // stop freezes; the next recalc pays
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

    fn youtube(from: u64, to: u64) -> String {
        format!("{} + com.google.android.youtube/.Home\n{} - com.google.android.youtube/.Home\n", from * 1000, to * 1000)
    }

    #[test]
    fn wandered_minutes_dont_pay_other_apps_do_and_a_relaunch_pays_nothing_twice() {
        let mut save = Save::new();
        save.focus = Some(Session::start(T0, P));
        // YouTube from 2:00 to 4:20 (minute 4 has it only 20 s), then Chrome, which isn't listed
        let log = youtube(T0 + 120, T0 + 260) + &format!("{} + com.android.chrome/.Main\n", (T0 + 260) * 1000);
        let blocked = |now: u64| wander::blocked(&log, wander::Mode::Block(&wander::seed()), T0 * 1000, now * 1000);
        let s = save.focus.as_mut().unwrap();
        assert_eq!(s.recalc(T0 + 6 * 60, &mut save.bank, &blocked(T0 + 6 * 60)), 4);
        assert_eq!((s.paid_min, s.wandered_min), (4, 2));

        let mut back = Save::from_json(&save.to_json()).unwrap();
        let s = back.focus.as_mut().unwrap();
        assert_eq!(s.recalc(T0 + 6 * 60, &mut back.bank, &blocked(T0 + 6 * 60)), 0);
        // without the log (access revoked) judged minutes stay judged; only the new one pays
        assert_eq!(s.recalc(T0 + 7 * 60, &mut back.bank, &[]), 1);
        assert_eq!((s.paid_min, s.wandered_min, back.bank.moves), (5, 2, 5));
    }

    #[test]
    fn a_minute_wanders_only_past_half() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        let blocked = [((T0 + 30) * 1000, (T0 + 60) * 1000), ((T0 + 60) * 1000, (T0 + 91) * 1000)];
        assert_eq!(s.recalc(T0 + 120, &mut b, &blocked), 1); // 30 s pays, 31 s wanders
        assert_eq!((s.paid_min, s.wandered_min), (1, 1));
    }

    #[test]
    fn the_game_itself_never_wanders() {
        let mut apps = wander::seed();
        apps.push(wander::App { pkg: wander::SELF_PKG.into(), on: true });
        let log = format!("{} + {}/.MainActivity\n", T0 * 1000, wander::SELF_PKG);
        let (mut s, mut b) = (Session::start(T0, P), bank());
        assert_eq!(s.recalc(T0 + 300, &mut b, &wander::blocked(&log, wander::Mode::Block(&apps), T0 * 1000, (T0 + 300) * 1000)), 5);
    }

    #[test]
    fn a_pause_shifts_which_wall_time_a_minute_covers() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.pause(T0 + 30);
        s.resume(T0 + 600);
        // YouTube during the pause doesn't count; minute 0 is 0:00-0:30 then 10:00-10:30
        assert_eq!(s.recalc(T0 + 630, &mut b, &[((T0 + 60) * 1000, (T0 + 590) * 1000)]), 1);
        assert_eq!(s.recalc(T0 + 690, &mut b, &[((T0 + 600) * 1000, (T0 + 700) * 1000)]), 0);
        assert_eq!(s.wandered_min, 1);
    }

    #[test]
    fn only_the_circle_pays_while_the_game_is_in_front() {
        let mut save = Save::new();
        let mut s = Session::start(T0, P);
        s.look(T0, true); // 10 minutes on the Herbarium
        assert_eq!(s.recalc(T0 + 600, &mut save.bank, &[]), 0);
        s.look(T0 + 600, false); // back to the circle
        assert_eq!(s.recalc(T0 + 720, &mut save.bank, &[]), 2);
        assert_eq!((s.paid_min, s.wandered_min, s.away.clone()), (2, 10, vec![(T0, T0 + 600)]));
        // kill and relaunch: the span is kept, so a recalc of the same minutes changes nothing
        save.focus = Some(s);
        let mut back = Save::from_json(&save.to_json()).unwrap();
        let s = back.focus.as_mut().unwrap();
        assert_eq!(s.away, vec![(T0, T0 + 600)]);
        assert_eq!(s.recalc(T0 + 720, &mut back.bank, &[]), 0);
    }

    #[test]
    fn the_background_pays() {
        let (mut s, mut b) = (Session::start(T0, P), bank());
        s.look(T0, true);
        s.look(T0 + 60, false); // a minute on Main, then the app goes to the background for 9
        assert_eq!(s.recalc(T0 + 600, &mut b, &[]), 9);
        assert_eq!(s.wandered_min, 1);
        // away only counts while focusing
        s.look(T0 + 26 * 60, true);
        assert_eq!(s.away_since, None);
    }

    #[test]
    fn bells_ring_at_the_focus_end_and_the_break_end() {
        let mut s = Session::start(T0, P);
        assert_eq!(s.bells(T0 + 60), (Some(T0 + 25 * 60), Some(T0 + 30 * 60)));
        assert_eq!(s.bells(T0 + 26 * 60), (None, Some(T0 + 30 * 60)));
        assert_eq!(s.bells(T0 + 30 * 60), (None, None));
        s.pause(T0 + 60);
        assert_eq!(s.bells(T0 + 120), (None, None));
        s.resume(T0 + 120); // a minute paused moves both bells a minute later
        assert_eq!(s.bells(T0 + 120), (Some(T0 + 26 * 60), Some(T0 + 31 * 60)));
        s.stop(T0 + 26 * 60 + 30); // stop (or Focus again on the break) cancels the break bell
        assert_eq!(s.bells(T0 + 26 * 60 + 30), (None, None));
    }

    #[test]
    fn the_break_is_over_only_when_it_ran_out() {
        let mut s = Session::start(T0, P);
        assert!(!s.break_over(T0 + 29 * 60));
        assert!(s.break_over(T0 + 30 * 60));
        assert!(!s.break_over(T0 + 90 * 60)); // an hour later it's not asked any more
        s.stop(T0 + 31 * 60);
        assert!(!s.break_over(T0 + 31 * 60));
    }

    #[test]
    fn old_saves_without_a_session_still_load() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert_eq!(s.focus, None);
    }

    #[test]
    fn the_break_counts_only_off_the_phone_and_back_early_ends_it() {
        let mut s = Session::start(T0, P); // 25 + 5
        let brk = T0 + 25 * 60;
        assert!(!s.note(brk - 10, ON), "focus time is never held");
        assert!(s.note(brk, ON), "the phone is in hand as the break begins");
        assert_eq!(s.active_secs(brk + 600), 25 * 60, "ten minutes looking at the phone: the break waits");
        assert_eq!(s.phase(brk + 600), Phase::OnBreak);
        s.close_away(brk + 600); // she put it down
        assert_eq!(s.active_secs(brk + 720), 25 * 60 + 120, "two minutes off the phone count");
        assert!(s.note(brk + 720, ON), "woken mid-break");
        assert_eq!(s.bells(brk + 730).1, Some(brk + 730 + 180), "the break bell still rings three minutes after she lays it down");
        s.end_break(brk + 730);
        assert_eq!(s.phase(brk + 730), Phase::Done);
        assert!(s.break_over(brk + 730), "back early is a finished break");
        assert!(!s.note(brk + 740, ON), "nothing held after the break");
    }

    #[test]
    fn a_screen_that_slept_before_the_last_frame_starts_the_gap_off() {
        // her 12:49 flip (#1639): the screen slept 2 s before the last frame, then 11.5 min face down, then the pick-up
        let brk = T0 + 25 * 60;
        let (last, pickup, to) = (brk + 10, brk + 700, brk + 710);
        let (a, b) = screen_window(last, to);
        let phone = [((last - 2) * 1000, '-'), (pickup * 1000, '+')];
        let log: String = phone.iter().filter(|&&(ms, _)| a <= ms && ms <= b).map(|(ms, c)| format!("{ms} {c}\n")).collect();
        assert_eq!(screen_on(&log, last, to, true), vec![(pickup, to)], "only the pick-up is in hand");
        let mut s = Session::start(T0, P); // 25 + 5
        s.close_away(last);
        s.fill_gap(last, to, Some(&log), true);
        assert_eq!((s.phase(to), s.awake_secs()), (Phase::Done, 0), "the face-down sleep ran the break out");
        // on, off, on again before the last frame: it starts on
        assert_eq!(screen_on(&format!("{} -\n{} +\n", (last - 5) * 1000, (last - 1) * 1000), last, to, true), vec![(last, to)]);
        // the screen slept over a minute before the last frame: the window is empty, and the last frame was off
        let (pickup, to) = (last + 600, last + 610);
        assert_eq!(screen_on(&format!("{} +\n", pickup * 1000), last, to, false), vec![(pickup, to)]);
        assert_eq!(screen_on("", last, to, true), vec![(last, to)]);
    }

    #[test]
    fn the_moon_keeps_the_rested_fraction_through_pickup_and_return() {
        let mut s = Session::start(T0, PRESETS[0]);
        let start = T0 + s.focus_secs;
        let half = start + s.break_secs / 2;
        assert_eq!(s.rested_fraction(start), 0.0);
        assert!(s.note(half, ON));
        assert_eq!(s.rested_fraction(half + 20), 0.5);

        let mut early = s.clone();
        early.end_break(half + 20);
        let loaded: Session = serde_json::from_str(&serde_json::to_string(&early).unwrap()).unwrap();
        assert_eq!(loaded.rested_fraction(half + 500), 0.5);

        s.note(half + 20, OFF);
        let end = start + s.break_secs + 20;
        assert!(s.rested_fraction(end - 1) < 1.0);
        assert_eq!((s.phase(end), s.rested_fraction(end)), (Phase::Done, 1.0));
    }

    #[test]
    fn a_face_down_phone_in_front_opens_no_away_span_while_focusing() {
        let mut s = Session::start(T0, P);
        s.look(T0 + 60, false); // tick passes `front && !circle && !down`: false when face down
        assert_eq!(s.away_since, None);
        s.look(T0 + 120, true); // up on Main: a wandering span
        assert_eq!(s.away_since, Some(T0 + 120));
    }

    #[test]
    fn face_down_before_the_cast_still_runs_the_break() {
        let mut s = Session::start(T0, P);
        s.bonus = Some(crate::bonus::Bonus { roll_due: true, ..Default::default() });
        let brk = T0 + 25 * 60;
        s.note(brk, OFF); // face down, seal unbroken
        assert_eq!(s.active_secs(brk + 120), 25 * 60 + 120, "the break counts");
    }

    #[test]
    fn a_background_break_counts_only_with_the_screen_off() {
        let brk = T0 + 25 * 60;
        let (from, to) = (brk - 60, brk + 300);
        let log = format!("{} -\n{} +\n{} -\n", (brk - 30) * 1000, (brk + 60) * 1000, (brk + 180) * 1000);
        assert_eq!(screen_on(&log, from, to, true), vec![(from, brk - 30), (brk + 60, brk + 180)]);
        let mut s = Session::start(T0, P);
        s.fill_gap(from, to, Some(&log), true);
        assert_eq!(s.active_secs(to), 25 * 60 + 300 - 120, "two minutes of Shorts on the break don't count; the screen-off ones do");
        let mut s = Session::start(T0, P);
        s.fill_gap(brk + 10, brk + 100, Some(""), true);
        assert_eq!(s.active_secs(brk + 100), 25 * 60 + 10, "a gap with no screen-off was screen-on throughout");
        let mut s = Session::start(T0, P);
        s.fill_gap(brk - 100, brk - 10, Some(""), true);
        assert_eq!(s.active_secs(brk - 10), 25 * 60 - 10, "screen-on focus time in the background still counts (#105)");
        // screen-on after the break ran out is never counted: the break is Done and awake_s stays 0
        let end = brk + 5 * 60;
        let mut s = Session::start(T0, P);
        s.fill_gap(brk, end + 600, Some(&format!("{} -\n{} +\n", brk * 1000, (end + 300) * 1000)), true);
        assert_eq!((s.awake_secs(), s.phase(end + 600)), (0, Phase::Done));
    }

    #[test]
    fn a_relaunch_judges_the_dead_processs_gap_and_keeps_open_spans() {
        let brk = T0 + 25 * 60;
        // launched 500 s into the break (it would be Done without the 4 min), the last wall time seen at its start; 4 min of that screen-on
        let mut s = Session::start(T0, P);
        s.close_away(brk);
        s.fill_gap(brk, brk + 500, Some(&format!("{} +\n{} -\n", brk * 1000, (brk + 240) * 1000)), true);
        assert_eq!((s.phase(brk + 500), s.awake_secs()), (Phase::OnBreak, 240));
        // open spans survive a save and close at the last wall time seen
        let mut s = Session::start(T0, P);
        s.since = Some((brk, ON));
        let mut s: Session = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s.since, Some((brk, ON)));
        s.close_away(brk + 30);
        assert_eq!((s.spans, s.since), (vec![(brk, brk + 30, ON)], None));
    }

    #[test]
    fn a_save_from_before_presence_spans_still_loads_and_counts() {
        // #1645: `awake` / `awake_since` were the spans; they still hold the break, and a relaunch closes the open one
        let brk = T0 + 25 * 60;
        let mut s = Session::start(T0, P);
        let mut v = serde_json::to_value(&s).unwrap();
        v["awake"] = serde_json::json!([[brk, brk + 60]]);
        v["awake_since"] = serde_json::json!(brk + 100);
        v.as_object_mut().unwrap().remove("spans");
        v.as_object_mut().unwrap().remove("since");
        s = serde_json::from_value(v).unwrap();
        assert_eq!((s.spans.len(), s.since), (0, None));
        assert_eq!(s.active_secs(brk + 160), 25 * 60 + 40, "160 s of break, 60 closed and 60 open awake");
        s.close_away(brk + 130);
        assert_eq!((s.awake_secs(), s.spans.len(), s.awake_since), (90, 1, None));
    }

    #[test]
    fn unknown_counts_as_off_the_phone_and_marks_the_floor() {
        let brk = T0 + 25 * 60;
        let mut s = Session::start(T0, P);
        s.fill_gap(brk, brk + 120, None, true);
        assert_eq!((s.active_secs(brk + 120), s.awake_secs(), s.screen_unknown()), (25 * 60 + 120, 0, true));
    }

    #[test]
    fn pausing_closes_the_presence_span() {
        let brk = T0 + 25 * 60;
        let mut s = Session::start(T0, P);
        s.note(brk, ON);
        s.pause(brk + 30);
        assert_eq!((s.spans.clone(), s.since), (vec![(brk, brk + 30, ON)], None));
        assert!(!s.note(brk + 40, ON), "nothing is tracked while paused");
    }

    #[test]
    fn a_focus_pays_a_move_a_minute() {
        assert_eq!(moves_for(25, 10), 25);
    }
}
