//! Reads the focus/break lifecycle lines of `events.log` into one row per day, for the #906 trial. Never shown in the game.
//! Read gently: a long `back` gap may just be life.
use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq)]
pub struct Day {
    pub sessions: u32,
    pub focus_min: u32,
    /// Seconds face down, and the breaks with any: face-down is measured for the whole session, counted only on the break, so the share is of break minutes set.
    pub down_secs: u64,
    pub face_down_breaks: u32,
    /// Break minutes of sessions that reached their break (`early=0`), and each session's first `back` gap in seconds (how long she was away once the break ran out).
    pub break_min: u32,
    pub back_gaps: Vec<u64>,
    /// Seconds of screen-on time on each break (`awake_s` of the first `back`), and the breaks with at most 20% of the break set: she wasn't on the phone (#1019).
    pub awake_secs: Vec<u64>,
    pub off_phone_breaks: u32,
    /// `body_charm` lines between a session's `focus_end` and `break_end` (or the first `back` when none was logged), plus those within 600 s of a reached break's first `back` with no `focus_start` since (#1046), and those breaks: their ratio is charms per break.
    pub charms: u32,
    pub breaks: u32,
    /// The pay rate (x10) its sessions ran at (`rate=` on `focus_start`; None for lines from before the trial, which carry none), and the breaks she left before they ran out (`break_end ran_out=0`).
    pub rate: Option<u16>,
    pub left: u32,
    /// Some `focus_start` that day carried no `rate=` (a build from before the trial, or a mid-day launch of the new one).
    pub mixed: bool,
}

fn field(f: &[&str], key: &str) -> Option<u64> {
    f.iter().find_map(|w| w.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

/// `offset` is the local UTC offset in seconds; days run 6am to 6am like the game's (`bonus::day`), and a session's
/// lines all land on the day its `focus_start` did, even past midnight.
pub fn readout(log: &str, offset: i64) -> BTreeMap<u64, Day> {
    let mut days: BTreeMap<u64, Day> = BTreeMap::new();
    let mut sday = None;
    // the latest session's: face-down since (its `s=`), focus plus break set in seconds, any face-down yet, `back` seen, on the break
    let (mut on, mut cap, mut downed, mut backed, mut on_break) = (None, 0, false, false, false);
    // the latest session's break minutes set: they count as a break only once an `early=0` end gets her there
    let (mut brk_min, mut reached) = (0, false);
    // the latest session's focus seconds, and a focus-time face-down still open: it carries into the break (#1030)
    let (mut focus_s, mut down_in_focus) = (0, false);
    // when she came back from a break she reached: charms she reports on that return visit (within 10 min) count for it (#1046)
    let mut returned_at: Option<u64> = None;
    for l in log.lines() {
        let w: Vec<&str> = l.split(' ').collect();
        let (Some(t), Some(ev)) = (w.first().and_then(|t| t.parse::<u64>().ok()), w.get(1)) else { continue };
        let (t, f) = (t / 1000, &w[2..]);
        let own = crate::bonus::day(t, offset as i32);
        if *ev == "focus_start" {
            sday = Some(own);
        }
        let d = days.entry(sday.unwrap_or(own)).or_default();
        match *ev {
            "focus_start" => {
                let (min, brk) = (field(f, "min").unwrap_or(0), field(f, "brk").unwrap_or(0));
                d.sessions += 1;
                d.rate = field(f, "rate").map(|r| r as u16);
                d.mixed |= d.rate.is_none();
                brk_min = brk as u32;
                reached = false;
                (focus_s, down_in_focus) = (min * 60, false);
                (on, cap, downed, backed, on_break) = (None, (min + brk) * 60, false, false, false);
                returned_at = None;
            }
            "focus_end" => {
                d.focus_min += field(f, "paid").unwrap_or(0) as u32;
                on_break = field(f, "early") == Some(0);
                reached = on_break;
                if on_break {
                    d.break_min += brk_min;
                    // `face_down` logs only on change: a phone turned over in the focus and left down is down from the break's start
                    if std::mem::take(&mut down_in_focus) {
                        on = Some(focus_s);
                        d.face_down_breaks += !std::mem::replace(&mut downed, true) as u32;
                    }
                }
            }
            "break_end" => {
                d.left += (field(f, "ran_out") == Some(0)) as u32;
                d.breaks += on_break as u32; // only a break that added break_min, so the share can't pass 100% (#967)
                on_break = false;
            }
            // `s=` is active session time; `off` often lands on her return frame, so cap it at the session's end
            "face_down" => match (f.first(), on, field(f, "s")) {
                (Some(&"on"), _, Some(s)) if on_break => { // face-down in a focus is not rest (#1030)
                    on = Some(s);
                    d.face_down_breaks += !std::mem::replace(&mut downed, true) as u32;
                }
                (Some(&"on"), ..) => down_in_focus = true,
                (Some(&"off"), None, _) => down_in_focus = false,
                (Some(&"off"), Some(from), Some(s)) => (d.down_secs, on) = (d.down_secs + s.min(cap).saturating_sub(from), None),
                _ => {}
            },
            // a relaunch logs `back` again while the old session sits in the save: the first one is the return
            "back" if !std::mem::replace(&mut backed, true) => {
                d.back_gaps.extend(field(f, "gap_s"));
                returned_at = reached.then_some(t);
                if let (true, Some(a)) = (reached, field(f, "awake_s")) {
                    d.awake_secs.push(a);
                    d.off_phone_breaks += (a * 5 <= brk_min as u64 * 60) as u32;
                }
                // no `break_end` was logged (the app was killed on the break): coming back still ends it
                if std::mem::replace(&mut on_break, false) {
                    d.breaks += 1;
                }
            }
            "body_charm" if on_break || returned_at.is_some_and(|r| t.saturating_sub(r) <= 600) => d.charms += 1,
            _ => {}
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charms_reported_on_return_count_for_that_break() {
        let head = "1000000 focus_start min=25 brk=5 charms=6\n2500000 focus_end paid=18 wandered=7 early=0\n2500000 break_end ran_out=1\n2500000 back gap_s=125\n";
        let on_return = format!("{head}2512000 body_charm name=Reach_out gem=1\n2515000 body_charm name=water gem=4\n");
        let r = readout(&on_return, 0);
        assert_eq!((r[&0].charms, r[&0].breaks), (2, 1));
        let late = format!("{head}3700000 body_charm name=water gem=4\n");
        assert_eq!(readout(&late, 0)[&0].charms, 0, "20 min after back is not the return visit");
    }

    #[test]
    fn a_day_from_before_the_trial_has_no_rate() {
        let log = "1000000 focus_start min=25 brk=5 charms=4\n2501000 focus_end paid=25 wandered=0 early=0\n\
                   200000000 focus_start min=25 brk=5 charms=4 rate=15\n201500000 focus_end paid=25 wandered=0 early=0 rate=15\n";
        let r = readout(log, 0);
        assert_eq!((r[&0].rate, r[&0].sessions), (None, 1), "baseline history stays out of every arm");
        assert_eq!((r[&2].rate, r[&2].sessions), (Some(15), 1));
    }

    #[test]
    fn a_scripted_day_counts_sessions_face_down_and_the_back_gap() {
        let log = "\
1000000 open
1001000 focus_start min=25 brk=5 charms=4
1002000 body_charm name=water gem=1
2501000 focus_end paid=25 wandered=0 early=0
2600000 face_down on s=1600
5000000 body_charm name=stretch gem=1
6000000 face_down off s=2140
6000000 break_end ran_out=1
6000000 back gap_s=340
7000000 back gap_s=1340
9000000 focus_start min=15 brk=3 charms=4
9500000 focus_end paid=10 wandered=2 early=1
9600000 body_charm name=walk gem=1
";
        let d = &readout(log, 0)[&0];
        // face-down from s=1600 to the break's end at 1800, not to the return at 2140: the share can't pass 100%
        assert_eq!((d.sessions, d.focus_min, d.down_secs, d.face_down_breaks), (2, 35, 200, 1));
        // the stretch lands past the nominal 30 min window (the break paused in hand) and still counts; the focus and post-early charms don't
        assert_eq!((d.break_min, d.back_gaps.as_slice(), d.charms, d.breaks), (5, &[340][..], 1, 1));
        // the early-ended 15/3 session never reached a break, so its 3 minutes stay out of the 5
        assert_eq!(d.break_min, 5);
    }

    #[test]
    fn a_break_with_little_screen_time_is_off_the_phone() {
        let log = "\
1000 focus_start min=25 brk=5 charms=4
1500000 focus_end paid=25 wandered=0 early=0
2000000 back gap_s=900 awake_s=40
2100000 back gap_s=1000 awake_s=0
9000000 focus_start min=25 brk=5 charms=4
9500000 focus_end paid=25 wandered=0 early=0
9900000 back gap_s=900 awake_s=200
10000000 focus_start min=25 brk=5 charms=4
10500000 focus_end paid=25 wandered=0 early=0
10900000 back gap_s=900
";
        let d = &readout(log, 0)[&0];
        assert_eq!((d.awake_secs.as_slice(), d.off_phone_breaks), (&[40, 200][..], 1), "an unknown break is not off-phone");
    }

    #[test]
    fn a_phone_turned_over_in_the_focus_and_left_down_counts_from_the_break() {
        let log = "\
1000 focus_start min=25 brk=5 charms=4
600000 face_down on s=600
1501000 focus_end paid=25 wandered=0 early=0
1700000 face_down off s=1700
1801000 break_end ran_out=1
";
        let d = &readout(log, 0)[&0];
        assert_eq!((d.down_secs, d.face_down_breaks), (1700 - 25 * 60, 1));
    }

    #[test]
    fn a_session_past_midnight_stays_on_its_start_day() {
        let log = "\
86100000 focus_start min=25 brk=5 charms=4
87600000 focus_end paid=25 wandered=0 early=0
87700000 face_down on s=1600
87900000 body_charm name=water gem=1
88000000 face_down off s=1800
88000000 break_end ran_out=1
";
        let r = readout(log, 0);
        assert_eq!(r.len(), 1);
        let d = &r[&0];
        assert_eq!((d.sessions, d.focus_min, d.breaks, d.charms, d.break_min), (1, 25, 1, 1, 5));
        // lines after the 06:00 rollover (108000 s) still belong to the session's start day
        let r = readout("107000000 focus_start min=25 brk=5 charms=4\n108100000 focus_end paid=25 wandered=0 early=0\n108200000 body_charm name=water gem=1\n108300000 break_end ran_out=1\n", 0);
        assert_eq!(r.keys().collect::<Vec<_>>(), [&0]);
        assert_eq!((r[&0].sessions, r[&0].charms, r[&0].breaks), (1, 1, 1));
    }

    #[test]
    fn a_back_with_no_break_end_still_closes_the_break() {
        let log = "\
1000 focus_start min=25 brk=5 charms=4
1500000 focus_end paid=25 wandered=0 early=0
2000000 back gap_s=900
2100000 body_charm name=water gem=1 # 100 s after back: the return visit (#1046)
";
        let d = &readout(log, 0)[&0];
        assert_eq!((d.breaks, d.charms, d.break_min), (1, 1, 5));
    }

    #[test]
    fn a_session_with_no_focus_end_does_not_reuse_the_last_ones_reach() {
        let log = "\
1000 focus_start min=25 brk=5 charms=4
1500000 focus_end paid=25 wandered=0 early=0
2000000 focus_start min=25 brk=5 charms=4
2100000 back gap_s=0 awake_s=0
";
        assert!(readout(log, 0)[&0].awake_secs.is_empty());
    }
}
