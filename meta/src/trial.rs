//! The pay-rate trial (#906): three base pay rates, a week each, picked by the bonus day and never shown to her.
//! Pure like the rest of meta: the day and the seed come in as arguments.
use crate::{bonus, readout, Save};
use serde::{Deserialize, Serialize};

/// One move per paid focus minute, x10 fixed point.
pub const DEFAULT_RATE: u16 = 10;
pub fn default_rate() -> u16 {
    DEFAULT_RATE
}
/// About 3.5, 5 and 7.5 minutes of play per 25 focused.
const ARMS: [u16; 3] = [10, 15, 22];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Trial {
    /// The rates in the order they run.
    pub arms: [u16; 3],
    pub start_day: u64,
    pub days_per_arm: u64,
}

impl Trial {
    /// Shuffles the arms from `seed` (the save's `created_ms`), so the order is stable per save.
    pub fn new(seed: u64, start_day: u64) -> Trial {
        let (mut arms, mut z) = (ARMS, seed);
        for i in (1..3).rev() {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            arms.swap(i, ((x ^ (x >> 31)) % (i as u64 + 1)) as usize);
        }
        Trial { arms, start_day, days_per_arm: 7 }
    }

    /// The rate on bonus day `day`; None before the trial starts or after its three arms are done.
    pub fn rate(&self, day: u64) -> Option<u16> {
        let i = day.checked_sub(self.start_day)? / self.days_per_arm;
        self.arms.get(i as usize).copied()
    }
}

impl Save {
    /// Call at launch and before a session begins, with `bonus::day(now, offset)`: starts the trial on the first call
    /// (old saves included), then sets `pay_rate` for the day. Outside the trial she is paid the plain rate.
    pub fn set_day(&mut self, day: u64) {
        let t = *self.trial.get_or_insert_with(|| Trial::new(self.created_ms, day));
        self.pay_rate = t.rate(day).unwrap_or(DEFAULT_RATE);
    }
}

/// The three answers to "how did play feel today?" (#906), as the `feel` line's `v=` names them.
pub const FEEL: [&str; 3] = ["more", "right", "too_much"];

/// True the first time it is asked on bonus day `day`, and remembers it: the check-in shows once a day, however many sessions.
pub fn feel_due(slot: &mut Option<u64>, day: u64) -> bool {
    slot.replace(day) != Some(day)
}

/// The `day` summary line for the bonus day before `today`, due on the first launch of `today`: None when the log
/// has no history yet or already holds it. Fields: yesterday's focus minutes, sessions, play minutes (gaps over
/// 2 minutes count as away), levels started, launches, and the arm's rate.
pub fn day_line(log: &str, today: u64, offset: i32, trial: Option<&Trial>) -> Option<String> {
    let y = today.checked_sub(1)?;
    let key = format!("d={y}");
    if log.is_empty() || log.lines().any(|l| l.split(' ').nth(1) == Some("day") && l.split(' ').any(|w| w == key)) {
        return None;
    }
    let (d, r) = (day_stats(log, y, offset), readout::readout(log, offset as i64).remove(&y).unwrap_or_default());
    let rate = trial.and_then(|t| t.rate(y)).unwrap_or(DEFAULT_RATE);
    Some(format!("d={y} focus_min={} sessions={} play_min={} levels={} launches={} rate={rate}", r.focus_min, r.sessions, d.play_min, d.levels, d.launches))
}

/// What the log says about one bonus day beyond `readout`'s focus lines.
#[derive(Debug, Default, PartialEq)]
pub struct DayStats {
    /// Minutes of whole-app active time (menus and garden too, as `log::summary`'s "min played"): the gaps between that day's lines, each under 2 minutes (longer is away).
    pub play_min: u64,
    pub levels: u32,
    pub launches: u32,
    /// BankEmpty views, and levels started after the day's first `bank_empty` view: the "one more turn" pressure is their sum.
    pub empty: u32,
    pub after_empty: u32,
    /// `feel` answers that day: wanted more, just right, too much (`FEEL` order).
    pub feel: [u32; 3],
}

/// The bonus days that count toward an arm: from the first `focus_start` carrying `rate=` for 21 days, skipping days
/// where any `focus_start` lacks it (a build from before the trial, or a mid-day launch of the new one).
pub fn arm_days(log: &str, offset: i32) -> std::collections::BTreeSet<u64> {
    let starts: Vec<(u64, bool)> = log
        .lines()
        .filter_map(|l| {
            let mut w = l.split(' ');
            let ms = w.next()?.parse::<u64>().ok()?;
            (w.next()? == "focus_start").then(|| (bonus::day(ms / 1000, offset), w.any(|f| f.starts_with("rate="))))
        })
        .collect();
    let Some(first) = starts.iter().find(|s| s.1).map(|s| s.0) else { return Default::default() };
    let days = |ok: bool| starts.iter().filter(move |s| s.1 == ok).map(|s| s.0);
    let bad: std::collections::BTreeSet<u64> = days(false).collect();
    days(true).filter(|d| (first..first + 21).contains(d) && !bad.contains(d)).collect()
}

pub fn day_stats(log: &str, day: u64, offset: i32) -> DayStats {
    let (mut d, mut last, mut play_ms) = (DayStats::default(), 0u64, 0u64);
    for l in log.lines() {
        let mut w = l.split(' ');
        let (Some(ms), Some(ev)) = (w.next().and_then(|t| t.parse::<u64>().ok()), w.next()) else { continue };
        if bonus::day(ms / 1000, offset) == day {
            if last > 0 && ms.saturating_sub(last) < 120_000 {
                play_ms += ms - last;
            }
            match ev {
                "start" => {
                    d.levels += 1;
                    d.after_empty += (d.empty > 0) as u32;
                }
                "open" => d.launches += 1,
                "bank_empty" => d.empty += 1,
                "feel" => {
                    if let Some(i) = w.find_map(|f| f.strip_prefix("v=")).and_then(|v| FEEL.iter().position(|n| *n == v)) {
                        d.feel[i] += 1;
                    }
                }
                _ => {}
            }
        }
        last = ms;
    }
    d.play_min = play_ms / 60_000;
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arm_follows_the_bonus_day_and_never_changes_inside_one() {
        let t = Trial { arms: [10, 15, 22], start_day: 100, days_per_arm: 7 };
        assert_eq!([99, 100, 106, 107, 113, 114, 120, 121].map(|d| t.rate(d)), [None, Some(10), Some(10), Some(15), Some(15), Some(22), Some(22), None]);
        // the day turns at 6am: the last second of the 7th day is still the first arm
        let day = |s: u64| bonus::day(s, 0);
        let d0 = 100 * 86_400 + 6 * 3600;
        assert_eq!(t.rate(day(d0 + 7 * 86_400 - 1)), Some(10));
        assert_eq!(t.rate(day(d0 + 7 * 86_400)), Some(15));
        let mut s = Save::new();
        s.set_day(100);
        let arms = s.trial.unwrap().arms;
        assert_eq!((s.pay_rate, s.trial.unwrap().start_day), (arms[0], 100));
        s.set_day(110);
        assert_eq!(s.pay_rate, arms[1]);
        s.set_day(130);
        assert_eq!(s.pay_rate, DEFAULT_RATE, "after the trial she is paid the plain rate");
    }

    #[test]
    fn arm_days_stop_with_the_trial_and_skip_mixed_days() {
        let day = |d: u64| (d * 86_400 + 7 * 3600) * 1000;
        let log = format!(
            "{} focus_start min=25\n{} focus_start min=25 rate=10\n{} focus_start min=25 rate=10\n{} focus_start min=25 rate=10\n{} focus_start min=25 rate=10\n{} focus_start min=25 rate=10\n",
            day(99), day(100), day(100), day(101), day(120), day(121)
        );
        assert_eq!(arm_days(&log, 0), [100, 101, 120].into());
        let mixed = format!("{} focus_start min=25\n{} focus_start min=25 rate=10\n{} focus_start min=25 rate=10\n", day(100), day(100), day(101));
        assert_eq!(arm_days(&mixed, 0), [101].into(), "the launch day's older sessions keep it out");
    }

    #[test]
    fn the_shuffle_is_stable_per_save_and_uses_every_arm() {
        let seeds = [1_700_000_000_000u64, 1_700_000_000_001, 5, 0, 42, 7, 99, 123];
        let orders: Vec<_> = seeds.iter().map(|&s| Trial::new(s, 0).arms).collect();
        assert!(orders.iter().all(|a| {
            let mut b = *a;
            b.sort();
            b == ARMS
        }));
        assert_eq!(orders[0], Trial::new(seeds[0], 50).arms);
        assert!(orders.iter().any(|a| *a != orders[0]), "different saves get different orders");
    }

    #[test]
    fn an_old_save_loads_with_the_default_rate_and_no_trial() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert_eq!((s.pay_rate, s.trial), (DEFAULT_RATE, None));
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"focus\":{\"start\":1,\"focus_secs\":60,\"break_secs\":60,\"paused\":[],\"paused_since\":null,\"ended\":null,\"paid_min\":0}}").unwrap();
        assert_eq!(s.focus.unwrap().rate, DEFAULT_RATE);
    }

    #[test]
    fn a_session_keeps_the_rate_it_began_with() {
        let mut s = Save::new();
        s.pay_rate = 22;
        s.begin(1000, crate::focus::DEFAULT_PRESET);
        s.pay_rate = 10;
        assert_eq!(s.focus.unwrap().rate, 22);
    }

    #[test]
    fn pressure_counts_empty_views_and_levels_started_after_the_first() {
        let log = "1000 start level=1\n2000 bank_empty \n3000 start level=2\n4000 start level=3\n5000 bank_empty \n";
        let d = day_stats(log, 0, 0);
        assert_eq!((d.levels, d.empty, d.after_empty), (3, 2, 2));
    }

    #[test]
    fn the_check_in_is_asked_once_a_bonus_day() {
        let mut slot = None;
        assert!(feel_due(&mut slot, 20));
        assert!(!feel_due(&mut slot, 20), "a second session the same day: no");
        assert!(feel_due(&mut slot, 21));
        assert_eq!(Save::new().feel_day, None);
        assert!(!Save::new().to_json().contains("feel_day"), "unasked saves keep the old layout");
    }

    #[test]
    fn a_feel_line_counts_on_its_days_arm() {
        let h = 3_600_000u64;
        let y = 20 * 24 * h + 8 * h;
        let log = format!("{} focus_start min=25 brk=5 charms=4 rate=15\n{} feel v=too_much\n{} feel v=nonsense\n{} feel v=more\n", y, y + 1000, y + 2000, y + 24 * h);
        assert_eq!(day_stats(&log, 20, 0).feel, [0, 0, 1]);
        assert_eq!(day_stats(&log, 21, 0).feel, [1, 0, 0]);
    }

    #[test]
    fn the_day_line_sums_yesterday_once() {
        let h = 3_600_000u64;
        let y = 20 * 24 * h + 8 * h; // 8am on bonus day 20
        let log = format!(
            "{} open \n{} focus_start min=25 brk=5 charms=4 rate=15\n{} start level=1\n{} focus_end paid=25 wandered=0 early=0\n{} open \n",
            y,
            y + 1000,
            y + 61_000,
            y + 1_501_000,
            y + 5 * h
        );
        let line = day_line(&log, 21, 0, None).unwrap();
        assert_eq!(line, "d=20 focus_min=25 sessions=1 play_min=1 levels=1 launches=2 rate=10");
        assert_eq!(day_line(&(log + &format!("{} day {line}\n", y + 24 * h)), 21, 0, None), None);
        assert_eq!(day_line("", 21, 0, None), None);
    }
}
