//! Wandered minutes (PRODUCT §6): focused minutes with a distraction app in front don't pay.
//! The phone's usage log comes in as text (`platform::foreground_log`); everything here is pure.
use serde::{Deserialize, Serialize};

/// Starshine Sigils itself: never counts as wandering, even if someone lists it.
pub const SELF_PKG: &str = "dev.pixie.starshinesigils";

/// Finch Bridge's TV and Games list (`FinchScreen.BLOCKED`), the block-list a new save starts with.
pub const SEED: [&str; 6] = [
    "com.google.android.youtube",
    "tv.standard.nebula",
    "dev.jdtech.jellyfin",
    "org.jellyfin.mobile",
    "com.playrix.township",
    "com.reddit.frontpage",
];

/// One block-list entry; `on` false keeps it listed without counting it.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct App {
    pub pkg: String,
    pub on: bool,
}

pub fn seed() -> Vec<App> {
    SEED.iter().map(|p| App { pkg: p.to_string(), on: true }).collect()
}

/// Lines of `<epoch_ms> <+|-> <package>/<activity>` (+ resumed, - paused or stopped) → (package, from_ms, to_ms) in front.
/// Ported from Finch Bridge's `usedMs`: keyed per activity, so one activity stopping doesn't end another on screen;
/// an activity whose first event is a pause was already open at `start`; one still open runs to `now`. Bad lines are skipped.
pub fn spans(log: &str, start: u64, now: u64) -> Vec<(String, u64, u64)> {
    let mut open: Vec<(&str, u64)> = vec![];
    let mut seen: Vec<&str> = vec![];
    let mut out = vec![];
    for line in log.lines() {
        let mut w = line.split_whitespace();
        let (Some(Ok(t)), Some(dir), Some(key)) = (w.next().map(str::parse::<u64>), w.next(), w.next()) else { continue };
        let first = !seen.contains(&key);
        if first {
            seen.push(key);
        }
        match dir {
            "+" if !open.iter().any(|o| o.0 == key) => open.push((key, t)),
            "-" => match open.iter().position(|o| o.0 == key) {
                Some(i) => out.push((pkg(key), open.remove(i).1, t)),
                None if first => out.push((pkg(key), start, t)),
                None => {}
            },
            _ => {}
        }
    }
    out.extend(open.into_iter().map(|(k, t)| (pkg(k), t, now)));
    out
}

fn pkg(key: &str) -> String {
    key.split('/').next().unwrap_or(key).to_string()
}

/// Which apps cost a minute (#899): gentle lists the ones that wander, deep lists the only ones that don't.
#[derive(Clone, Copy, Debug)]
pub enum Mode<'a> {
    Block(&'a [App]),
    Allow(&'a [App]),
}

impl Mode<'_> {
    /// Whether `p` in front is wandering. This game never is.
    fn wanders(&self, p: &str) -> bool {
        let listed = |l: &[App]| l.iter().any(|a| a.on && a.pkg == p);
        p != SELF_PKG
            && match self {
                Mode::Block(l) => listed(l),
                Mode::Allow(l) => !listed(l),
            }
    }
}

/// The spans when a wandering app (see `Mode`) was in front.
pub fn blocked(log: &str, mode: Mode, start: u64, now: u64) -> Vec<(u64, u64)> {
    spans(log, start, now).into_iter().filter(|s| mode.wanders(&s.0)).map(|s| (s.1, s.2)).collect()
}

/// Packages that came to the front in the log, most recent first, without this game: what Apps offers to add.
pub fn recent(log: &str) -> Vec<String> {
    let mut all = spans(log, 0, u64::MAX);
    all.sort_by_key(|s| std::cmp::Reverse(s.1));
    let mut out: Vec<String> = vec![];
    for (p, ..) in all {
        if p != SELF_PKG && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
1000 + com.google.android.youtube/.HomeActivity
5000 - com.google.android.youtube/.HomeActivity
6000 + dev.pixie.starshinesigils/.MainActivity
garbage line
7000 - com.reddit.frontpage/.Main
9000 + org.jellyfin.mobile/.Main
";

    #[test]
    fn parses_spans_from_the_usage_log() {
        let s = spans(LOG, 500, 20_000);
        assert!(s.contains(&("com.google.android.youtube".into(), 1000, 5000)));
        // open before the window: counts from its start
        assert!(s.contains(&("com.reddit.frontpage".into(), 500, 7000)));
        // still open: counts to now
        assert!(s.contains(&("org.jellyfin.mobile".into(), 9000, 20_000)));
        assert!(s.contains(&("dev.pixie.starshinesigils".into(), 6000, 20_000)));
        assert_eq!(s.len(), 4);
    }

    #[test]
    fn one_activity_stopping_leaves_another_open() {
        let log = "100 + a.b/.One\n200 + a.b/.Two\n300 - a.b/.One\n";
        assert_eq!(spans(log, 0, 1000), vec![("a.b".into(), 100, 300), ("a.b".into(), 200, 1000)]);
    }

    #[test]
    fn blocked_keeps_only_enabled_listed_apps_and_never_the_game() {
        let mut list = seed();
        list.push(App { pkg: SELF_PKG.into(), on: true });
        list.iter_mut().find(|a| a.pkg == "org.jellyfin.mobile").unwrap().on = false;
        assert_eq!(blocked(LOG, Mode::Block(&list), 500, 20_000), vec![(1000, 5000), (500, 7000)]);
    }

    #[test]
    fn deep_pays_maps_and_not_chrome_and_gentle_is_the_reverse() {
        let log = "1000 + com.google.android.apps.maps/.A\n2000 - com.google.android.apps.maps/.A\n3000 + com.android.chrome/.B\n4000 - com.android.chrome/.B\n";
        let allow = [App { pkg: "com.google.android.apps.maps".into(), on: true }];
        assert_eq!(blocked(log, Mode::Allow(&allow), 0, 5000), vec![(3000, 4000)]);
        let mut block = vec![App { pkg: "com.android.chrome".into(), on: false }];
        assert_eq!(blocked(log, Mode::Block(&block), 0, 5000), vec![]);
        block[0].on = true;
        assert_eq!(blocked(log, Mode::Block(&block), 0, 5000), vec![(3000, 4000)]);
        let own = format!("1000 + {SELF_PKG}/.M\n");
        assert_eq!(blocked(&own, Mode::Allow(&[]), 0, 5000), vec![]);
    }

    #[test]
    fn recent_lists_each_app_once_newest_first() {
        assert_eq!(recent(LOG), ["org.jellyfin.mobile", "com.google.android.youtube", "com.reddit.frontpage"]);
    }
}
