//! Replays a synthetic day from #1645 through `presence` and the session's spans. No real log is on disk, so this is the
//! issue's timeline, anonymised: the game, app A and the OS screen log. A flip face-down on an unplugged phone is followed
//! seconds later by the OS putting the screen to sleep, which pauses the game.
use coven_meta::focus::{self, Phase, Session, DEFAULT_PRESET};
use coven_meta::presence::{presence, Presence, Sig, Why};

const T0: u64 = 1_000_000;
const BRK: u64 = T0 + 25 * 60; // 25 + 5

/// One drawn frame: (wall second, screen interactive, game in front, held face-down).
type Frame = (u64, bool, bool, bool);

/// What the game's frame loop does with the frames and the OS screen log (`Clock::tick`): a gap over 2 s is closed at the
/// last frame and filled from the log, then the frame's presence is noted. `kills` are frame indices after which the
/// process dies: the save round-trips and the next frame is a relaunch (the screen state it last saw reads as on).
fn replay(frames: &[Frame], os: &[(u64, char)], kills: &[usize]) -> Session {
    replay_stale(frames, os, kills, 0)
}

/// As `replay`, but a relaunch's `last` is `stale` seconds behind the last frame (`last_open` saves about once a minute).
fn replay_stale(frames: &[Frame], os: &[(u64, char)], kills: &[usize], stale: u64) -> Session {
    let mut s = Session::start(T0, DEFAULT_PRESET);
    let (mut last, mut was_awake) = (frames[0].0, true);
    for (i, &(t, screen, front, down)) in frames.iter().enumerate() {
        if i > 0 && focus::backgrounded(last, t) {
            s.close_away(last);
            let (a, b) = focus::screen_window(last, t);
            let log: String = os.iter().filter(|&&(sec, _)| a <= sec * 1000 && sec * 1000 <= b).map(|(sec, c)| format!("{} {c}\n", sec * 1000)).collect();
            s.fill_gap(last, t, Some(&log), was_awake);
        }
        s.note(t, presence(Sig { screen: Some(screen), game_front: front, face_down: down }));
        (last, was_awake) = (t, screen);
        if kills.contains(&i) {
            s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            last -= stale;
            was_awake = true; // a new Clock starts believing the screen was on
        }
    }
    s
}

/// The 12:49 break: a few seconds in the game, 45 s texting in app A, then flipped face-down; the screen sleeps 6 s later.
fn flip_frames() -> Vec<Frame> {
    let mut f: Vec<Frame> = (BRK..=BRK + 10).map(|t| (t, true, true, false)).collect();
    f.extend((BRK + 55..BRK + 64).map(|t| (t, true, true, t >= BRK + 58)));
    f.push((BRK + 64, false, true, true)); // the OS sleeps the screen; this frame sees it, and then the game is paused
    f
}

const PICKUP: u64 = BRK + 700;

fn os_log() -> Vec<(u64, char)> {
    vec![(BRK + 64, '-'), (PICKUP, '+')]
}

#[test]
fn the_unplugged_face_down_break_counts_its_five_minutes() {
    let mut frames = flip_frames();
    frames.push((PICKUP, true, true, false));
    let s = replay(&frames, &os_log(), &[]);
    // 10 s in the game, 45 s in app A, 3 s in the game: 58 s of the phone in hand; the break then runs its 300 s
    assert_eq!(s.awake_secs(), 58);
    assert_eq!((s.phase(BRK + 357), s.phase(BRK + 358)), (Phase::OnBreak, Phase::Done), "the break ends 5 minutes after she put it down");
    assert_eq!(s.phase(PICKUP), Phase::Done, "not frozen until the pick-up (#1639)");
    // the why of each span survives, so face-down-only time can be counted later (#1659)
    let secs = |w: Why| s.spans.iter().filter(|x| x.2 == Presence::Off(w)).map(|x| x.1 - x.0).sum::<u64>();
    assert_eq!((secs(Why::FaceDown), secs(Why::ScreenSleep)), (6, 294));
    assert!(s.spans.iter().any(|x| x.2 == Presence::On(Why::App)));
}

#[test]
fn the_frozen_break_gives_the_same_result_when_the_process_dies_in_the_middle() {
    // the 12:04 break: an install killed the process while the screen was off; the relaunch drew a frame, then slept again
    let mut with = flip_frames();
    with.push((BRK + 400, false, true, false));
    with.push((PICKUP, true, true, false));
    let mut without = flip_frames();
    without.push((PICKUP, true, true, false));
    let killed = replay(&with, &os_log(), &[with.len() - 3]);
    let alive = replay(&without, &os_log(), &[]);
    assert_eq!((killed.spans.clone(), killed.awake_secs()), (alive.spans.clone(), alive.awake_secs()));
    assert_eq!(killed.phase(PICKUP), Phase::Done);
    // killed in the middle of the texting, too: the open span closes at the last wall time seen
    let mid = replay(&without, &os_log(), &[5]);
    assert_eq!((mid.spans.clone(), mid.awake_secs()), (alive.spans.clone(), 58));
    // and with a `last_open` up to 59 s stale, the overlap is not counted twice nor face-down time relabelled App
    let stale = replay_stale(&with, &os_log(), &[with.len() - 3], 59);
    assert_eq!((stale.spans.clone(), stale.awake_secs()), (killed.spans.clone(), killed.awake_secs()));
}

#[test]
fn no_screen_log_is_unknown_and_generous() {
    let mut s = Session::start(T0, DEFAULT_PRESET);
    s.note(BRK, presence(Sig { screen: Some(true), game_front: true, face_down: false }));
    s.close_away(BRK + 10);
    s.fill_gap(BRK + 10, BRK + 400, None, true);
    assert_eq!((s.phase(BRK + 400), s.awake_secs(), s.screen_unknown()), (Phase::Done, 10, true), "the break counts and its end is not held");
}
