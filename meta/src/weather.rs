//! The weather nudge (#1473): on a nice day "go outside" glows and rises one slot on the break list.
//! The phone's coarse location goes out once a day, rounded, only while the nudge is on; only the day's verdict is kept.
//! Paid candidate for commercial mode: Open-Meteo's free API is non-commercial only.
use serde::{Deserialize, Serialize};

/// Nice = no rain (under half a millimetre) and a high of 12 to 30 degrees.
pub fn is_nice(high_c: f32, rain_mm: f32) -> bool {
    rain_mm < 0.5 && (12.0..=30.0).contains(&high_c)
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Weather {
    /// Bumbleina has asked once (yes or not now); she never asks again.
    pub asked: bool,
    /// She may peek at the sky: location is asked for and the forecast fetched.
    pub on: bool,
    /// The day the verdict is for (`bonus::day`), and the verdict.
    day: Option<u64>,
    nice: bool,
}

impl Weather {
    pub fn is_default(&self) -> bool {
        *self == Weather::default()
    }
    pub fn nice_today(&self, day: u64) -> bool {
        self.on && self.day == Some(day) && self.nice
    }
    /// A forecast is wanted: on, and today's isn't in yet (a failed fetch is recorded too, so it is one call a day).
    pub fn fetch_due(&self, day: u64) -> bool {
        self.on && self.day != Some(day)
    }
    pub fn record(&mut self, day: u64, nice: bool) {
        (self.day, self.nice) = (Some(day), nice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_is_dry_and_mild() {
        assert!(is_nice(21.0, 0.0) && is_nice(12.0, 0.0) && is_nice(30.0, 0.2));
        assert!(!is_nice(11.9, 0.0) && !is_nice(30.1, 0.0) && !is_nice(20.0, 2.0));
    }

    #[test]
    fn one_forecast_a_day() {
        let mut w = Weather::default();
        assert!(!w.fetch_due(5), "off: no call");
        w.on = true;
        assert!(w.fetch_due(5));
        w.record(5, true);
        assert!(!w.fetch_due(5) && w.nice_today(5));
        assert!(w.fetch_due(6) && !w.nice_today(6), "tomorrow asks again");
        w.on = false;
        assert!(!w.nice_today(5));
    }
}
