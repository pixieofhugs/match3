//! Reads the focus/break lifecycle lines of `events.log` into one row per day, for the #906 trial. Never shown in the game.
//! Read gently: a long `back` gap may just be life.
use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq)]
pub struct Day {
    pub sessions: u32,
    pub focus_min: u32,
    /// Seconds face down, and the seconds of session (focus plus break) set that day: their ratio is the share.
    pub down_secs: u64,
    pub set_secs: u64,
    /// Break minutes set, and each `back` gap in seconds (how long she was away once the break ran out).
    pub break_min: u32,
    pub back_gaps: Vec<u64>,
    /// `body_charm` lines inside a session's focus plus break.
    pub charms: u32,
}

fn field(f: &[&str], key: &str) -> Option<u64> {
    f.iter().find_map(|w| w.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

/// `offset` is the local UTC offset in seconds; days run midnight to midnight.
pub fn readout(log: &str, offset: i64) -> BTreeMap<u64, Day> {
    let mut days: BTreeMap<u64, Day> = BTreeMap::new();
    let (mut on, mut window) = (None, 0..0); // face-down since, and the latest session's span
    for l in log.lines() {
        let w: Vec<&str> = l.split(' ').collect();
        let (Some(t), Some(ev)) = (w.first().and_then(|t| t.parse::<u64>().ok()), w.get(1)) else { continue };
        let (t, f) = (t / 1000, &w[2..]);
        let d = days.entry((t as i64 + offset).max(0) as u64 / 86400).or_default();
        match *ev {
            "focus_start" => {
                let (min, brk) = (field(f, "min").unwrap_or(0), field(f, "brk").unwrap_or(0));
                d.sessions += 1;
                d.break_min += brk as u32;
                d.set_secs += (min + brk) * 60;
                window = t..t + (min + brk) * 60;
                on = None;
            }
            "focus_end" => d.focus_min += field(f, "paid").unwrap_or(0) as u32,
            "face_down" => match (f.first(), on) {
                (Some(&"on"), _) => on = Some(t),
                (Some(&"off"), Some(from)) => (d.down_secs, on) = (d.down_secs + t.saturating_sub(from), None),
                _ => {}
            },
            "back" => d.back_gaps.extend(field(f, "gap_s")),
            "body_charm" if window.contains(&t) => d.charms += 1,
            _ => {}
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scripted_day_counts_sessions_face_down_and_the_back_gap() {
        let log = "\
1000000 open
1001000 focus_start min=25 brk=5 charms=4
1002000 body_charm name=water gem=1
1100000 face_down on s=1500
1160000 face_down off s=1560
1300000 focus_end paid=25 wandered=0 early=0
1301000 break_end ran_out=1
1641000 back gap_s=340
9000000 focus_start min=15 brk=3 charms=4
9500000 focus_end paid=10 wandered=2 early=1
";
        let d = &readout(log, 0)[&0];
        assert_eq!((d.sessions, d.focus_min, d.down_secs, d.set_secs), (2, 35, 60, 30 * 60 + 18 * 60));
        assert_eq!((d.break_min, d.back_gaps.as_slice(), d.charms), (8, &[340][..], 1));
    }
}
