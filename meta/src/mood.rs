//! The mood check-in (#1472): opt-in, saved locally, never shown back. It only steers one session's break list and
//! Bumbleina's line, plus one gentle FocusDone line at most once a week. Never a store route, play offer or pay change.
use crate::body_charm::{BodyCharm, Journey, PICKS};
use serde::{Deserialize, Serialize};

const KEPT: usize = 30;
const WEEK: u64 = 7;
const SAD_DAYS: usize = 3;
/// Charms before Bumbleina asks.
pub const ASKS_AT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feeling {
    Okay,
    Tired,
    Sad,
}

impl Feeling {
    /// The two charms this face lifts to the top of a break list: people for sad, rest for tired.
    fn lifts(self) -> Vec<BodyCharm> {
        match self {
            Feeling::Okay => vec![],
            Feeling::Sad => Journey::People.charms().into_iter().take(2).collect(),
            Feeling::Tired => Journey::Rest.charms().into_iter().skip(1).collect(),
        }
    }
    /// Bumbleina's softer line on FocusSetup.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Feeling::Okay => None,
            Feeling::Sad => Some("aw. i'm right here with you"),
            Feeling::Tired => Some("let's go gently today"),
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Mood {
    /// None until she answers Bumbleina's one question.
    #[serde(default)]
    pub on: Option<bool>,
    /// (day, face), the last 30 days.
    #[serde(default)]
    pub log: Vec<(u64, Feeling)>,
    /// The face picked for the session to come: (day, face), taken by Begin.
    #[serde(default)]
    pub lean: Option<(u64, Feeling)>,
    /// The day the "someone you trust" line last showed.
    #[serde(default)]
    pub said: Option<u64>,
    /// The day the ask was last shown: it comes at most once a day (#1575).
    #[serde(default)]
    pub asked: Option<u64>,
}

impl Mood {
    pub fn is_default(&self) -> bool {
        *self == Mood::default()
    }
    /// Bumbleina asks when she has 3+ charms and hasn't been answered, at most once a day (`here`: this visit's own ask).
    pub fn asks(&self, charms: usize, day: u64, here: bool) -> bool {
        self.on.is_none() && charms >= ASKS_AT && (here || self.asked != Some(day))
    }
    /// The ask was shown today.
    pub fn asked_on(&mut self, day: u64) {
        self.asked = Some(day);
    }
    pub fn answer(&mut self, on: bool) {
        self.on = Some(on);
        if !on {
            // off is off: nothing she said is kept (#1575)
            self.log.clear();
            self.said = None;
            self.lean = None;
        }
    }
    /// The face leaning on this session, if the check-in is on.
    pub fn leaning(&self, day: u64) -> Option<Feeling> {
        self.lean.filter(|l| l.0 == day && self.on == Some(true)).map(|l| l.1)
    }
    /// She picks a face (the same one again takes it back).
    pub fn pick(&mut self, day: u64, face: Feeling) {
        let again = self.leaning(day) == Some(face);
        self.log.retain(|l| l.0 != day);
        if again {
            self.lean = None;
            return;
        }
        self.log.push((day, face));
        self.log.sort_by_key(|l| l.0);
        self.log.drain(..self.log.len().saturating_sub(KEPT));
        self.lean = Some((day, face));
    }
    /// Begin takes the face: it steers that session only.
    pub fn take(&mut self) -> Option<Feeling> {
        let on = self.on == Some(true);
        self.lean.take().filter(|_| on).map(|l| l.1)
    }
    /// A pick left from an earlier day is dropped.
    pub fn stale(&mut self, day: u64) {
        self.lean = self.lean.filter(|l| l.0 == day);
    }
    /// The gentle line, when sad was picked on 3 days within the last 7 and it hasn't shown this week. Marks it said.
    pub fn trust_line(&mut self, day: u64) -> Option<[&'static str; 2]> {
        let sad = self.log.iter().filter(|l| l.1 == Feeling::Sad && l.0 + WEEK > day && l.0 <= day).count();
        let due = self.on == Some(true) && sad >= SAD_DAYS && self.said.is_none_or(|d| d + WEEK <= day);
        due.then(|| {
            self.said = Some(day);
            ["want to tell someone", "you trust?"]
        })
    }
}

/// `list` with `face`'s charms first (ones she already has move up), at most `PICKS`. Session-only: nothing is saved.
pub fn lift(list: Vec<BodyCharm>, face: Feeling) -> Vec<BodyCharm> {
    let mut out: Vec<BodyCharm> = face.lifts().iter().map(|l| list.iter().find(|c| c.name == l.name || c.glyph == l.glyph).unwrap_or(l).clone()).collect();
    let rest: Vec<BodyCharm> = list.into_iter().filter(|c| out.iter().all(|o| o.name != c.name)).collect();
    out.extend(rest);
    out.truncate(PICKS);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body_charm::{defaults, Glyph};

    fn names(v: &[BodyCharm]) -> Vec<&str> {
        v.iter().map(|c| c.name.as_str()).collect()
    }

    #[test]
    fn sad_lifts_people_and_tired_lifts_rest_for_the_session_only() {
        let garland = defaults();
        assert_eq!(names(&lift(garland.clone(), Feeling::Sad)), ["text a friend", "say hi", "water", "stretch"]);
        assert_eq!(names(&lift(garland.clone(), Feeling::Tired)), ["rest eyes", "tea", "water", "stretch"]);
        assert_eq!(names(&lift(garland.clone(), Feeling::Okay)), names(&garland[..4]));
        // a charm she already hangs moves up instead of doubling
        let mut with = garland;
        with.push(BodyCharm::new("say hi", Glyph::Hi, 1));
        assert_eq!(names(&lift(with, Feeling::Sad)).iter().filter(|n| **n == "say hi").count(), 1);
    }

    #[test]
    fn she_is_asked_once_and_no_is_for_good() {
        let mut m = Mood::default();
        assert!(!m.asks(2, 5, false) && m.asks(3, 5, false));
        m.answer(false);
        assert!(!m.asks(6, 6, false));
        m.pick(5, Feeling::Sad);
        assert_eq!(m.leaning(5), None, "off: a pick steers nothing");
    }

    #[test]
    fn the_ask_comes_once_a_day_and_stays_for_the_visit() {
        let mut m = Mood::default();
        m.asked_on(5);
        assert!(m.asks(3, 5, true), "still there while she is on the screen");
        assert!(!m.asks(3, 5, false), "not again today");
        assert!(m.asks(3, 6, false), "tomorrow");
    }

    #[test]
    fn turning_it_off_forgets_the_log_and_the_line() {
        let mut m = Mood { on: Some(true), said: Some(9), ..Default::default() };
        m.pick(8, Feeling::Sad);
        m.answer(false);
        assert!(m.log.is_empty() && m.said.is_none() && m.lean.is_none());
    }

    #[test]
    fn three_sad_days_in_a_week_say_the_gentle_line_once_a_week() {
        let mut m = Mood { on: Some(true), ..Default::default() };
        for d in [10, 12] {
            m.pick(d, Feeling::Sad);
        }
        assert_eq!(m.trust_line(12), None);
        m.pick(14, Feeling::Sad);
        assert_eq!(m.trust_line(14), Some(["want to tell someone", "you trust?"]));
        assert_eq!(m.trust_line(15), None, "not again this week");
        for d in [16, 18, 20] {
            m.pick(d, Feeling::Sad);
        }
        assert_eq!(m.trust_line(21), Some(["want to tell someone", "you trust?"]), "a week on");
    }

    #[test]
    fn the_log_keeps_30_days_and_begin_takes_the_pick() {
        let mut m = Mood { on: Some(true), ..Default::default() };
        for d in 0..40 {
            m.pick(d, Feeling::Okay);
        }
        assert_eq!(m.log.len(), KEPT);
        assert_eq!(m.take(), Some(Feeling::Okay));
        assert_eq!(m.take(), None);
    }
}
