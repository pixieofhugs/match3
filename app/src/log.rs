//! Play log: one line per event, `unix_ms event key=value ...`, appended to a file on the device.
//! Pull it from the phone with `adb exec-out run-as dev.pixie.starshinesigils cat files/events.log.1 files/events.log`.
use crate::screen::{Event, Screen};
use crate::ui::local::Local;
use std::io::{Read, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// shortcut: plain HTTP to the homeserver over Tailscale, which encrypts the link; production moves to PostHog over HTTPS (docs/adr/0002).
/// Compiled in only when the build sets SIGILS_RECEIVER (build-android.sh does), so other builds never upload until the opt-in exists.
pub const RECEIVER: Option<&str> = option_env!("SIGILS_RECEIVER");

/// Computed once: on Android `files_dir` is a JNI call that leaks local refs each time.
pub fn path() -> String {
    static PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let dir = crate::platform::files_dir().unwrap_or_else(|| ".".into());
        dir.join("events.log").to_string_lossy().into_owned()
    })
    .clone()
}

/// Resident memory in MB from `/proc/self/statm` (field 2, in system-size pages: 4 or 16 KiB); works on Linux and Android.
pub fn rss_mb() -> Option<u64> {
    let pages = std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok());
    pages.map(|p| p * unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64 / (1 << 20))
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// A panic becomes one `panic` line in the play log (so the upload carries it), then the default hook runs.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let at = info.location().map_or(String::new(), |l| format!(" at {}:{}", l.file(), l.line()));
        log("panic", &format!("{msg}{at}").replace('\n', " "));
        default(info);
    }));
}

pub fn log(event: &str, fields: &str) {
    log_to(crate::store::test_bank().is_some(), &path(), event, fields);
}

// The bubble handler runs inside screen drawing and has no route argument.
static SCREEN: Local<Option<Screen>> = Local::new(None);

/// Keep only the enum variant on the wire, even when a route carries an index or other payload.
fn variant_name(value: impl std::fmt::Debug) -> String {
    let mut name = format!("{value:?}");
    if let Some(fields) = name.find(['(', ' ', '{']) {
        name.truncate(fields);
    }
    name
}

fn screen_name(screen: Screen) -> String {
    match screen {
        Screen::Onboard(beat) => format!("Onboard({})", variant_name(beat)),
        _ => variant_name(screen),
    }
}

pub(crate) struct Visit {
    screen: Screen,
    since: f64,
    last_dead: Option<f64>,
}

impl Visit {
    pub(crate) fn new(screen: Screen, now: f64) -> Self {
        SCREEN.set(Some(screen));
        Self { screen, since: now, last_dead: None }
    }

    pub(crate) fn enter(&mut self, to: Screen, now: f64) -> Option<String> {
        if to == self.screen { return None; }
        let fields = format!("from={} to={} secs={} rss_mb={}", screen_name(self.screen), screen_name(to), (now - self.since) as u64, rss_mb().map_or("?".into(), |m| m.to_string()));
        self.screen = to;
        self.since = now;
        SCREEN.set(Some(to));
        Some(fields)
    }

    pub(crate) fn dead_tap(&mut self, at: macroquad::prelude::Vec2, now: f64) -> Option<String> {
        if self.screen == Screen::Play || self.screen.motion() == crate::ui::motion::Motion::Sheet || self.last_dead.is_some_and(|last| now - last < 1.0) {
            return None;
        }
        self.last_dead = Some(now);
        Some(format!("screen={} x={:.0} y={:.0}", screen_name(self.screen), at.x, at.y))
    }
}

fn why_fields(reason: &str, screen: Screen, go: Option<Event>) -> String {
    let action = go.map_or_else(|| "-".into(), variant_name);
    format!("text={reason:?} screen={} go={action}", screen_name(screen))
}

pub(crate) fn why_not(reason: &str, go: Option<Event>) {
    if let Some(screen) = SCREEN.get() {
        log("why_not", &why_fields(reason, screen, go));
    }
}

#[test]
fn navigation_explanations_and_dead_taps_describe_the_visit() {
    let _serial = crate::ui::local::serial();
    use crate::screen::{next, Beat};
    use macroquad::prelude::vec2;
    assert_eq!(screen_name(Screen::Stats { from_settings: true }), "Stats");
    assert_eq!(screen_name(Screen::Onboard(Beat::Name)), "Onboard(Name)");
    let mut visit = Visit::new(Screen::Main, 3.0);
    let same = next(Screen::Main, Event::Resume, false).0;
    assert_eq!(visit.enter(same, 4.0), None);
    let to = next(Screen::Main, Event::OpenSettings, false).0;
    let line = visit.enter(to, 8.5).unwrap();
    assert!(line.starts_with("from=Main to=Settings secs=5 rss_mb="), "{line}");
    assert!(rss_mb().is_some_and(|m| m > 0) || !cfg!(target_os = "linux"));
    let at = vec2(12.2, 45.7);
    assert_eq!(visit.dead_tap(at, 10.0).as_deref(), Some("screen=Settings x=12 y=46"));
    assert_eq!(visit.dead_tap(at, 10.99), None);
    assert!(visit.dead_tap(at, 11.0).is_some());
    assert!(visit.enter(Screen::Play, 13.0).unwrap().starts_with("from=Settings to=Play secs=4 "));
    assert_eq!(visit.dead_tap(at, 15.0), None);
    visit.enter(Screen::Feed, 16.0);
    assert_eq!(visit.dead_tap(at, 17.0), None);
    assert_eq!(why_fields("needs \"sky\"\nfirst", to, None), r#"text="needs \"sky\"\nfirst" screen=Settings go=-"#);
    assert_eq!(why_fields("plant one", to, Some(Event::OpenPotBloom(4))), r#"text="plant one" screen=Settings go=OpenPotBloom"#);
    SCREEN.set(None);
}

static LAST_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// ApplicationExitInfo.REASON_* as the name logged on an `exit` line (#1047).
fn exit_name(reason: i64) -> String {
    let name = match reason {
        4 => "crash",
        5 => "crash_native",
        6 => "anr",
        3 => "low_memory",
        10 => "user_requested",
        9 => "excessive_resource_usage",
        1 => "exit_self",
        2 => "signaled",
        7 => "init_failure",
        8 => "permission_change",
        11 => "user_stopped",
        12 => "dependency_died",
        13 => "other",
        14 => "freezer",
        15 => "package_state_change",
        16 => "package_updated",
        n => return format!("reason_{n}"),
    };
    name.into()
}

/// The `exit` field strings for each `<reason> <status> <ms> <importance>` line of `platform::new_exits`; malformed lines are skipped.
/// `fg=1` marks an exit whose importance was foreground or visible (<= 200), so an update that hit mid-play is one line (#1339).
fn exit_fields(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let p: Vec<i64> = l.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let [r, status, at, importance] = p[..] else { return None };
            let fg = if importance <= 200 { " fg=1" } else { "" };
            Some(format!("reason={} status={status} at={at}{fg}", exit_name(r)))
        })
        .collect()
}

/// Log one `exit` line per `<reason> <status> <ms> <importance>` line from `platform::new_exits`.
pub fn log_exits(text: &str) {
    exit_fields(text).iter().for_each(|f| log("exit", f));
}

#[test]
fn log_exits_formats_one_line_per_good_row() {
    let _serial = crate::ui::local::serial();
    assert_eq!(
        exit_fields("5 6 123 400\nbad\n16 0 9 100\n99 0 8 200\n"),
        ["reason=crash_native status=6 at=123", "reason=package_updated status=0 at=9 fg=1", "reason=reason_99 status=0 at=8 fg=1"]
    );
}

/// Strictly increasing per run, so the receiver's (ms, event, fields) dedupe never merges two real lines (#1038).
fn stamp() -> u64 {
    let now = now_ms();
    let prev = LAST_MS.try_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |p| Some(now.max(p + 1))).unwrap_or(0);
    now.max(prev + 1)
}

/// A test run (an agent's SIGILS_BANK run) keeps out of the real play log.
fn log_to(test_run: bool, p: &str, event: &str, fields: &str) {
    if !test_run {
        append(p, &format!("{} {event} {fields}\n", stamp()));
    }
}

/// One `write_all` on an O_APPEND file, so lines from concurrent writers never interleave.
fn append(p: &str, line: &str) {
    let res = std::fs::create_dir_all(std::path::Path::new(p).parent().unwrap())
        .and_then(|_| std::fs::OpenOptions::new().create(true).append(true).open(p))
        .and_then(|mut f| f.write_all(line.as_bytes()));
    if let Err(e) = res {
        eprintln!("log {p}: {e}"); // never let logging break play
    }
}

#[test]
fn test_bank_runs_skip_the_log_and_concurrent_lines_stay_whole() {
    let _serial = crate::ui::local::serial();
    let dir = std::env::temp_dir().join(format!("sigils-log-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let f = dir.join("events.log").to_string_lossy().into_owned();
    log_to(true, &f, "open", "");
    assert!(!dir.exists(), "a test run writes nothing");
    log_to(false, &f, "open", "");
    assert!(std::fs::read_to_string(&f).unwrap().contains(" open "));
    std::fs::remove_file(&f).unwrap();
    let ts: Vec<_> = (0..2)
        .map(|t| {
            let f = f.clone();
            std::thread::spawn(move || (0..1000).for_each(|i| append(&f, &format!("{} swap t={t} i={i}\n", now_ms()))))
        })
        .collect();
    ts.into_iter().for_each(|t| t.join().unwrap());
    let text = std::fs::read_to_string(&f).unwrap();
    assert_eq!(text.lines().count(), 2000);
    assert!(text.lines().all(|l| l.split(' ').count() == 4 && l.contains(" swap t=")), "torn line");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stamps_never_repeat() {
    let _serial = crate::ui::local::serial();
    let (a, b) = (stamp(), stamp());
    assert!(b > a);
}

/// Watches the focus session frame by frame and says which lifecycle lines are due (#930); `coven_meta::readout` reads them back.
#[derive(Default)]
pub struct Life {
    seen: bool,
    key: Option<u64>,
    prev: Option<coven_meta::focus::Phase>,
    el: u64,
    settled: bool,
    down: bool,
    slept: bool,
    /// The last `presence` line said (#1645), so each transition logs once.
    pres: Option<coven_meta::presence::Presence>,
    ended: bool,
    brk: bool,
    backed: bool,
    set_brk: u64,
}

/// The break's screen-on seconds for the `back` line; nothing when the last background gap had no screen log (#1019).
fn awake_s(s: &coven_meta::focus::Session) -> String {
    if s.screen_unknown() {
        return String::new();
    }
    format!(" awake_s={}", s.awake_secs())
}

impl Life {
    /// The `presence` line's fields when `p` differs from the last one said (#1645); call after `step`, which resets it with a new session.
    pub fn presence(&mut self, p: coven_meta::presence::Presence) -> Option<String> {
        (self.pres.replace(p) != Some(p)).then(|| p.line())
    }

    /// `settled`: `focus_done::settle` closed a session at launch, so its `focus_end` was never logged and is due on the first frame (#967).
    pub fn new(settled: bool) -> Self {
        Life { settled, ..Life::default() }
    }

    /// `returned`: the app just came back to the front (the first frame counts). `awake`: the screen is interactive this frame (read once per frame by `Clock`). `touched`: a finger is down this frame; the first one after a break ends is her return too, when the screen never slept (#993). A session already there on the first frame is not announced again.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, s: Option<&coven_meta::focus::Session>, now: u64, down: bool, returned: bool, touched: bool, charms: usize, awake: bool) -> Vec<(&'static str, String)> {
        use coven_meta::focus::Phase;
        let mut out = vec![];
        let first = !std::mem::replace(&mut self.seen, true);
        if s.map(|s| s.start) != self.key {
            let settled = self.settled;
            if self.down {
                out.push(("face_down", format!("off s={}", self.el)));
            }
            if self.prev == Some(Phase::OnBreak) {
                out.push(("break_end", "ran_out=0".into())); // she left it
            }
            let key = s.map(|s| s.start);
            *self = Life { seen: true, key, ended: first && !settled && s.is_some_and(|s| s.bonus.is_some()), brk: first && s.is_some_and(|s| s.phase(now) == Phase::Done), set_brk: s.map_or(0, |s| s.break_secs), ..Life::default() };
            if let (Some(s), false) = (s, first) {
                out.push(("focus_start", format!("min={} brk={} charms={charms} rate={}", s.focus_secs / 60, s.break_secs / 60, s.rate)));
            }
        }
        let Some(s) = s else { return out };
        self.el = s.active_secs(now);
        let was_down = self.down;
        if down != self.down {
            // a sleeping screen is not a pick-up: `sleep` lets readouts tell the two apart (#1639)
            out.push(("face_down", format!("{} s={}", if down { "on" } else if awake { "off" } else { "sleep" }, self.el)));
            self.down = down;
        } else if down && !awake && !self.slept {
            out.push(("face_down", format!("sleep s={}", self.el)));
            self.slept = true;
        }
        self.slept &= !awake;
        let phase = s.phase(now);
        if !self.ended && s.bonus.is_some() {
            out.push(("focus_end", format!("paid={} wandered={} early={} rate={}", s.paid_min, s.wandered_min, s.ended.is_some() as u8, s.rate)));
            self.ended = true;
        }
        let ran_out = self.prev == Some(Phase::OnBreak) || self.prev == Some(Phase::Focusing) && s.ended.is_none();
        if !self.brk && phase == Phase::Done && ran_out {
            out.push(("break_end", format!("ran_out={}", (s.ended.is_none() && s.break_secs >= self.set_brk) as u8))); // "i'm back early" shortens break_secs
            self.brk = true;
            if !(returned || first || was_down) && s.ended.is_none() {
                out.push(("back", format!("gap_s=0{}", awake_s(s)))); // it ended in front, so she is already back (#945); face-down she is not (#966)
                self.backed = true;
            }
        }
        // no one-hour cap like break_over's: a long drift off into life is the number #930 wants; a day bounds the relaunch repeats
        let end = s.focus_secs + s.break_secs;
        if (returned || first || touched) && !self.backed && s.ended.is_none() && (end..end + 86400).contains(&self.el) {
            out.push(("back", format!("gap_s={}{}", self.el.saturating_sub(end), awake_s(s))));
            self.backed = true;
        }
        self.prev = Some(phase);
        out
    }
}

#[cfg(test)]
mod life_tests {
    use super::*;
    use coven_meta::focus::{Preset, Session};

    #[test]
    fn a_session_logs_start_face_down_break_end_and_the_back_gap() {
        let _serial = crate::ui::local::serial();
        let mut l = Life::default();
        assert!(l.step(None, 1000, false, true, false, 4, true).is_empty());
        let s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        assert_eq!(names(l.step(Some(&s), 1000, false, false, false, 4, true)), ["focus_start min=1 brk=1 charms=4 rate=10"]);
        assert_eq!(names(l.step(Some(&s), 1070, true, false, false, 4, true)), ["face_down on s=70"]);
        // as main.rs does it: down is forced false off the break, but the screen slept, so the edge only shows on her return
        assert_eq!(names(l.step(Some(&s), 1460, false, true, false, 4, true)), ["face_down off s=460", "break_end ran_out=1", "back gap_s=340 awake_s=0"]);
        assert!(l.step(Some(&s), 1470, false, true, false, 4, true).is_empty(), "once per session");
        assert!(Life::default().step(Some(&s), 1000, false, true, false, 4, true).is_empty(), "a session found at launch is not announced");
    }

    #[test]
    fn back_carries_the_breaks_screen_on_seconds_normal_and_relaunch() {
        let _serial = crate::ui::local::serial();
        let mut s = Session::start(1000, Preset { focus_min: 25, break_min: 5 });
        let brk = 1000 + 25 * 60;
        s.awake = vec![(brk + 60, brk + 100)];
        let back = |v: Vec<(&str, String)>| v.into_iter().filter(|(e, _)| *e == "back").map(|(_, f)| f).collect::<Vec<_>>();
        let mut l = Life::default();
        l.step(Some(&s), 1000, false, false, false, 4, true);
        l.step(Some(&s), brk + 200, false, false, false, 4, true);
        assert_eq!(back(l.step(Some(&s), brk + 400, false, true, false, 4, true)), ["gap_s=60 awake_s=40"]);
        // relaunched after the break ran out an hour ago: no break_end, still the back line
        assert_eq!(back(Life::new(false).step(Some(&s), brk + 300 + 3600, false, true, false, 4, true)), ["gap_s=3560 awake_s=40"]);
    }

    #[test]
    fn a_return_after_hours_is_logged() {
        let _serial = crate::ui::local::serial();
        let s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        assert_eq!(names(Life::default().step(Some(&s), 1120 + 3 * 3600, false, true, false, 4, true)), ["back gap_s=10800 awake_s=0"]);
    }

    #[test]
    fn a_launch_mid_break_still_logs_break_end_and_back_early_is_not_ran_out() {
        let _serial = crate::ui::local::serial();
        let mut s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        let mut l = Life::default();
        assert!(l.step(Some(&s), 1070, false, true, false, 4, true).is_empty());
        s.end_break(1080);
        assert_eq!(l.step(Some(&s), 1080, false, false, false, 4, true), [("break_end", "ran_out=0".to_string()), ("back", "gap_s=0 awake_s=0".to_string())]);
    }

    #[test]
    fn a_face_down_screen_that_sleeps_logs_sleep_once() {
        let _serial = crate::ui::local::serial();
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        let s = Session::start(1000, Preset { focus_min: 1, break_min: 5 });
        let mut l = Life::default();
        l.step(None, 990, false, true, false, 4, true);
        l.step(Some(&s), 1000, false, false, false, 4, true);
        assert_eq!(names(l.step(Some(&s), 1070, true, false, false, 4, true)), ["face_down on s=70"]);
        assert_eq!(names(l.step(Some(&s), 1075, true, false, false, 4, false)), ["face_down sleep s=75"]);
        assert!(l.step(Some(&s), 1080, true, false, false, 4, false).is_empty(), "once per sleep");
        assert!(l.step(Some(&s), 1085, true, false, false, 4, true).is_empty(), "awake again, still down");
    }

    #[test]
    fn a_break_that_ends_in_front_logs_back_with_a_zero_gap_and_no_second_back() {
        let _serial = crate::ui::local::serial();
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        // back early at 80 s into a 5 min break, in the app
        let mut s = Session::start(1000, Preset { focus_min: 1, break_min: 5 });
        let mut l = Life::default();
        assert!(l.step(None, 990, false, true, false, 4, true).is_empty());
        l.step(Some(&s), 1000, false, false, false, 4, true);
        s.end_break(1140);
        assert_eq!(names(l.step(Some(&s), 1140, false, false, false, 4, true)), ["break_end ran_out=0", "back gap_s=0 awake_s=0"]);
        assert!(l.step(Some(&s), 2300, false, true, false, 4, true).is_empty(), "leaving later is not a second back");
        // the break runs out while she watches
        let s = Session::start(5000, Preset { focus_min: 1, break_min: 1 });
        let mut l = Life::default();
        assert!(l.step(None, 4990, false, true, false, 4, true).is_empty());
        l.step(Some(&s), 5000, false, false, false, 4, true);
        l.step(Some(&s), 5100, false, false, false, 4, true);
        assert_eq!(names(l.step(Some(&s), 5120, false, false, false, 4, true)), ["break_end ran_out=1", "back gap_s=0 awake_s=0"]);
        assert!(l.step(Some(&s), 9000, false, true, false, 4, true).is_empty());
    }

    #[test]
    fn a_face_down_break_that_ends_with_the_screen_on_logs_her_real_return() {
        let _serial = crate::ui::local::serial();
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        let s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        let mut l = Life::default();
        l.step(None, 990, false, true, false, 4, true);
        l.step(Some(&s), 1000, false, false, false, 4, true);
        l.step(Some(&s), 1065, true, false, false, 4, true);
        // main.rs forces down off once the break is over, with the screen still on
        assert_eq!(names(l.step(Some(&s), 1120, false, false, false, 4, true)), ["face_down off s=120", "break_end ran_out=1"]);
        assert_eq!(names(l.step(Some(&s), 2000, false, true, false, 4, true)), ["back gap_s=880 awake_s=0"]);
    }

    #[test]
    fn a_touch_after_a_face_down_break_ends_logs_back_once() {
        let _serial = crate::ui::local::serial();
        let s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        let mut l = Life::default();
        l.step(None, 990, false, true, false, 4, true);
        l.step(Some(&s), 1000, false, false, false, 4, true);
        l.step(Some(&s), 1065, true, false, false, 4, true);
        l.step(Some(&s), 1120, false, false, false, 4, true);
        assert!(l.step(Some(&s), 1300, false, false, false, 4, true).is_empty(), "no touch, no back");
        assert_eq!(l.step(Some(&s), 1400, false, false, true, 4, true), [("back", "gap_s=280 awake_s=0".to_string())]);
        assert!(l.step(Some(&s), 1410, false, false, true, 4, true).is_empty());
    }

    #[test]
    fn a_session_settled_at_launch_logs_its_focus_end_once() {
        let _serial = crate::ui::local::serial();
        let names = |v: Vec<(&str, String)>| v.into_iter().map(|(e, f)| format!("{e} {f}")).collect::<Vec<_>>();
        let mut s = Session::start(1000, Preset { focus_min: 25, break_min: 5 });
        s.bonus = Some(Default::default());
        s.paid_min = 25;
        assert_eq!(names(Life::new(true).step(Some(&s), 2600, false, true, false, 4, true)), ["focus_end paid=25 wandered=0 early=0 rate=10"]);
        assert!(Life::new(false).step(Some(&s), 2600, false, true, false, 4, true).is_empty(), "settled on an earlier run");
    }
}

/// Most bytes in one POST; under the receiver's 4 MiB limit.
const MAX_POST: usize = 1 << 20;

/// Length of the whole lines in the first `max` bytes of `data` (0 if the first line is longer than that).
fn complete_lines(data: &[u8], max: usize) -> usize {
    let data = &data[..data.len().min(max)];
    data.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1) // a line still being written waits
}

/// Sends log lines added since the last upload; `<log>.sent` holds how many bytes the receiver has taken.
pub fn upload(log: &str, addr: &str) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom};
    let sent_path = format!("{log}.sent");
    let mut f = std::fs::File::open(log)?;
    let len = f.metadata()?.len();
    let sent = std::fs::read_to_string(&sent_path).ok().and_then(|s| s.trim().parse::<u64>().ok()).filter(|&n| n <= len).unwrap_or(0);
    f.seek(SeekFrom::Start(sent))?;
    let mut data = Vec::new();
    f.take(MAX_POST as u64).read_to_end(&mut data)?;
    let n = complete_lines(&data, MAX_POST);
    if n == 0 {
        return rotate_if_caught_up(log, &sent_path, sent, len);
    }
    let mut s = std::net::TcpStream::connect_timeout(&addr.parse().map_err(std::io::Error::other)?, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_secs(15)))?;
    s.set_write_timeout(Some(Duration::from_secs(15)))?;
    let mut req = format!("POST /events HTTP/1.0\r\nX-Install: {}\r\nContent-Length: {n}\r\n\r\n", install_id(log)?).into_bytes();
    req.extend_from_slice(&data[..n]);
    s.write_all(&req)?;
    let mut resp = String::new();
    s.read_to_string(&mut resp)?;
    if resp.split_whitespace().nth(1) != Some("200") {
        return Err(std::io::Error::other(format!("receiver said: {}", resp.lines().next().unwrap_or(""))));
    }
    let sent = sent + n as u64;
    let tmp = format!("{sent_path}.tmp"); // a kill mid-write must not leave .sent empty (it would reset to 0)
    std::fs::write(&tmp, sent.to_string())?;
    std::fs::rename(&tmp, &sent_path)?;
    rotate_if_caught_up(log, &sent_path, sent, std::fs::metadata(log)?.len())
}

/// Everything is uploaded and the log is big: keep it as `<log>.1` and start over, so the stats read stays small.
/// Rotating a small log would throw away the stats history; this way `.1` plus the log hold at least MAX_POST.
fn rotate_if_caught_up(log: &str, sent_path: &str, sent: u64, len: u64) -> std::io::Result<()> {
    if len < MAX_POST as u64 || sent != len {
        return Ok(());
    }
    std::fs::write(sent_path, "0")?; // first: a crash between the two steps re-sends, the receiver drops duplicates
    let old = format!("{log}.1");
    std::fs::rename(log, &old)?;
    // a line appended after the `sent == len` check landed in `.1` past `sent`: carry it onto the new log so it is uploaded
    let all = std::fs::read(&old)?;
    match all.get(len as usize..).filter(|t| !t.is_empty()) {
        Some(t) => {
            std::fs::OpenOptions::new().create(true).append(true).open(log)?.write_all(t)?;
            // the tail now lives in the new log; leaving it in `.1` too would make read_all count it twice
            std::fs::OpenOptions::new().write(true).open(&old)?.set_len(len)
        }
        None => Ok(()),
    }
}

/// The old log plus the current one, for the stats screen.
pub fn read_all(p: &str) -> String {
    std::fs::read_to_string(format!("{p}.1")).unwrap_or_default() + &std::fs::read_to_string(p).unwrap_or_default()
}

#[test]
fn post_is_capped_at_a_line_end() {
    let _serial = crate::ui::local::serial();
    assert_eq!(complete_lines(b"aa\nbb\ncc", 100), 6); // unfinished tail waits
    assert_eq!(complete_lines(b"aa\nbb\ncc\n", 7), 6); // cap lands mid-line: cut at the last \n before it
    assert_eq!(complete_lines(b"aa\nbb\ncc\n", 6), 6);
    assert_eq!(complete_lines(b"aaaaaaaa\n", 4), 0);
}

/// A random id made on first upload, so the receiver can tell installs apart without knowing who anyone is.
fn install_id(log: &str) -> std::io::Result<String> {
    use std::hash::{BuildHasher, Hasher};
    let p = format!("{log}.id");
    if let Ok(id) = std::fs::read_to_string(&p) {
        return Ok(id.trim().to_string());
    }
    let id = format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish());
    std::fs::write(&p, &id)?;
    Ok(id)
}

fn field(parts: &[&str], key: &str) -> Option<u64> {
    parts.iter().find_map(|p| p.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

/// What the stats screen shows: the player's numbers, and the dev text dump behind `SIGILS_STATS=dev`.
#[derive(Default)]
pub struct Stats {
    /// Today's levels won and best cascade (minutes played comes from `Today`, as on Main).
    pub won: u32,
    pub best_today: u32,
    /// (level, attempts, wins) for every level played, in level order.
    pub levels: Vec<(u64, u32, u32)>,
    pub dev: Vec<String>,
}

/// The stats screen's numbers, from the log lines at or after `since` (the save's `created_ms`, so a fresh save starts at zero).
/// `offset`: local UTC offset in seconds. "Today" is the 6am bonus day, as on Main.
pub fn summary(text: &str, now: u64, since: u64, offset: i32) -> Stats {
    let day = |ms: u64| coven_meta::bonus::day(ms / 1000, offset);
    let (mut play_ms, mut last, mut opens) = (0, 0, 0);
    let (mut starts, mut wins, mut losses, mut near, mut given_up, mut updates) = (0, 0, 0, 0, 0, 0);
    let (mut best_cascade, mut best_today, mut panics, mut killed) = (0, 0u32, 0, 0);
    let mut levels: Vec<(u64, u32, u32)> = Vec::new(); // level, attempts, wins
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (Some(ms), Some(&ev)) = (parts.first().and_then(|s| s.parse::<u64>().ok()), parts.get(1)) else { continue };
        if ms < since {
            continue;
        }
        let today = day(ms) == day(now);
        let gap = ms.saturating_sub(last);
        if today && last > 0 && gap < 120_000 {
            play_ms += gap; // gaps over 2 minutes count as away
        }
        last = ms;
        let lvl = field(&parts, "level").unwrap_or(0);
        match ev {
            "open" if today => opens += 1,
            "start" => {
                starts += today as u32;
                match levels.iter_mut().find(|l| l.0 == lvl) {
                    Some(l) => l.1 += 1,
                    None => levels.push((lvl, 1, 0)),
                }
            }
            "panic" => panics += 1,
            "exit" => match parts.iter().find_map(|p| p.strip_prefix("reason=")) {
                Some("crash" | "crash_native" | "anr") => panics += 1,
                Some("excessive_resource_usage" | "low_memory") => killed += 1,
                Some("package_updated") => updates += 1,
                _ => {}
            },
            "swap" => {
                let c = field(&parts, "cascades").unwrap_or(0);
                best_cascade = best_cascade.max(c);
                if today {
                    best_today = best_today.max(c as u32);
                }
            }
            "end" if parts.iter().any(|p| p.starts_with("gave_up=")) => given_up += today as u32,
            "end" if field(&parts, "won") == Some(1) => {
                wins += today as u32;
                if let Some(l) = levels.iter_mut().find(|l| l.0 == lvl) {
                    l.2 += 1;
                }
            }
            "end" => {
                losses += today as u32;
                near += (field(&parts, "goals_left").unwrap_or(99) <= 3) as u32;
            }
            _ => {}
        }
    }
    levels.sort();
    let mut out = vec![
        "last 24 hours".to_string(),
        format!("{} min played · {opens} opens", play_ms / 60_000),
        format!("{starts} challenges started · {wins} won · {losses} lost · {given_up} given up"),
        String::new(),
        "all time".to_string(),
        format!("near-miss losses (3 or fewer goals left): {near}"),
        format!("biggest cascade: {best_cascade}"),
        format!("crashes: {panics}"),
        format!("killed by Android: {killed}"),
        format!("app updates: {updates}"),
        "challenge: wins / attempts".to_string(),
    ];
    out.extend(levels.iter().map(|(l, a, w)| format!("{l}: {w} / {a}  ({}%)", w * 100 / a)));
    Stats { won: wins, best_today, levels, dev: out }
}

#[test]
fn summary_counts() {
    let _serial = crate::ui::local::serial();
    let day = 24 * 3600 * 1000;
    let now = 10 * day;
    let t = |back: u64| now - back;
    let log = format!(
        "{} start level=1 seed=5 moves=20\n\
         {} open \n\
         {} start level=1 seed=6 moves=20\n\
         {} swap i=1 j=2 cascades=4\n\
         {} end level=1 won=0 moves_left=0 goals_left=2\n\
         {} start level=1 seed=7 moves=20\n\
         {} end level=1 won=1 moves_left=3 goals_left=0\n\
         {} panic boom at x.rs:1\n\
         garbage line\n",
        t(2 * day), t(600_000), t(590_000), t(560_000), t(500_000), t(440_000), t(380_000), t(370_000),
    );
    let s = summary(&log, now, 0, 0);
    assert_eq!((s.won, s.best_today), (1, 4));
    let s = s.dev;
    assert_eq!(s[1], "3 min played · 1 opens");
    assert_eq!(s[2], "2 challenges started · 1 won · 1 lost · 0 given up");
    assert_eq!(s[5], "near-miss losses (3 or fewer goals left): 1");
    assert_eq!(s[6], "biggest cascade: 4");
    assert_eq!(s[7], "crashes: 1");
    assert_eq!(s[8], "killed by Android: 0");
    assert_eq!(s[11], "1: 1 / 3  (33%)");
}

#[test]
fn exits_count_as_crashes_or_kills() {
    let _serial = crate::ui::local::serial();
    let log = "5 panic boom\n6 exit reason=crash_native status=6 at=1\n7 exit reason=crash_native status=6 at=2\n\
               8 exit reason=low_memory status=0 at=3\n9 exit reason=user_requested status=0 at=4\n\
               9 exit reason=package_updated status=0 at=5 fg=1\n10 end level=2 won=0 moves_left=4 par=9 goals_left=2 gave_up=restart\n";
    let s = summary(log, 10, 0, 0).dev;
    assert_eq!((s[2].as_str(), s[7].as_str(), s[8].as_str(), s[9].as_str()), ("0 challenges started · 0 won · 0 lost · 1 given up", "crashes: 3", "killed by Android: 1", "app updates: 1"));
    let names: Vec<_> = [4, 5, 6, 3, 10, 9, 2, 16, 99].map(exit_name).to_vec();
    assert_eq!(names, ["crash", "crash_native", "anr", "low_memory", "user_requested", "excessive_resource_usage", "signaled", "package_updated", "reason_99"]);
}

#[test]
fn upload_sends_only_new_lines() {
    let _serial = crate::ui::local::serial();
    let dir = std::env::temp_dir().join(format!("sigils-upload-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("events.log").to_string_lossy().into_owned();
    let srv = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = srv.local_addr().unwrap().to_string();
    let got = std::thread::spawn(move || {
        let (mut c, _) = srv.accept().unwrap();
        let (mut req, mut buf) = (Vec::new(), [0; 4096]);
        while !req.ends_with(b"level=1\n") {
            let n = c.read(&mut buf).unwrap();
            assert!(n > 0, "client closed early");
            req.extend_from_slice(&buf[..n]);
        }
        c.write_all(b"HTTP/1.0 200 OK\r\n\r\n2\n").unwrap();
        String::from_utf8_lossy(&req).into_owned()
    });
    std::fs::write(&log, "1 open \n2 start level=1\n3 swap i=1").unwrap(); // last line unfinished
    upload(&log, &addr).unwrap();
    let req = got.join().unwrap();
    assert!(req.ends_with("\r\n\r\n1 open \n2 start level=1\n"), "{req}");
    assert_eq!(std::fs::read_to_string(format!("{log}.sent")).unwrap(), "24");
    upload(&log, &addr).unwrap(); // nothing new: no connection, so no hang
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn caught_up_log_rotates_and_stats_read_both() {
    let _serial = crate::ui::local::serial();
    let dir = std::env::temp_dir().join(format!("sigils-rotate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("events.log").to_string_lossy().into_owned();
    let sent = format!("{log}.sent");
    std::fs::write(&log, "1 open \n").unwrap();
    rotate_if_caught_up(&log, &sent, 8, 8).unwrap(); // caught up but small: untouched
    assert!(std::path::Path::new(&log).exists() && !std::path::Path::new(&format!("{log}.1")).exists());
    let big = "1 open \n".repeat(MAX_POST / 8);
    std::fs::write(&log, &big).unwrap();
    let len = big.len() as u64;
    rotate_if_caught_up(&log, &sent, 3, len).unwrap(); // behind: untouched
    assert!(std::path::Path::new(&log).exists());
    rotate_if_caught_up(&log, &sent, len, len).unwrap();
    assert!(!std::path::Path::new(&log).exists());
    assert_eq!(std::fs::read_to_string(&sent).unwrap(), "0");
    std::fs::write(&log, "2 start level=1\n").unwrap();
    assert_eq!(read_all(&log), big + "2 start level=1\n");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_line_appended_during_rotation_is_carried_to_the_new_log() {
    let _serial = crate::ui::local::serial();
    let dir = std::env::temp_dir().join(format!("sigils-rotate-race-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("events.log").to_string_lossy().into_owned();
    let big = "1 open \n".repeat(MAX_POST / 8);
    let len = big.len() as u64;
    std::fs::write(&log, big.clone() + "3 late\n").unwrap(); // landed after the caught-up check
    rotate_if_caught_up(&log, &format!("{log}.sent"), len, len).unwrap();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "3 late\n");
    assert_eq!(std::fs::metadata(format!("{log}.1")).unwrap().len(), len);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn summary_counts_the_6am_day_not_a_rolling_24_hours() {
    let _serial = crate::ui::local::serial();
    let h = 3600 * 1000;
    let now = 20 * 24 * h + 10 * h; // 10am
    let log = format!("{} start level=1\n{} end level=1 won=1\n{} start level=2\n{} end level=2 won=1\n", now - 11 * h, now - 11 * h + 1000, now - h, now - h + 1000);
    let s = summary(&log, now, 0, 0);
    assert_eq!((s.won, s.levels.len()), (1, 2), "last night's 11pm win is not today's");
}

#[test]
fn summary_ignores_lines_before_the_save_was_made() {
    let _serial = crate::ui::local::serial();
    let log = "100 start level=1\n110 swap i=1 j=2 cascades=9\n120 end level=1 won=1\n5000 start level=2\n5010 end level=2 won=1\n";
    let s = summary(log, 6000, 1000, 0);
    assert_eq!((s.won, s.best_today, s.levels.clone()), (1, 0, vec![(2, 1, 1)]));
    assert!(summary(log, 6000, 6000, 0).levels.is_empty(), "a brand-new save shows zeros");
}
