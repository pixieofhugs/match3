//! Animation timing: how a screen comes in and goes out (`Motion`, `shown`), and the part and star curves of a page change.
//! Split from `screen.rs`, which keeps the router.

use crate::screen::Screen;
use crate::ui::local::Local;

/// How a screen comes in and goes out (#90). Play is the popups' backdrop and Edit is a desktop tool, so they cut.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Motion {
    Cut,
    /// Springs up with a little overshoot while its scrim fades.
    Popup,
    /// Win (#359): a popup whose frame catches the lights rising off the board, then each result stamps in (see `win_part_at`).
    Burst,
    /// Slides up from the bottom.
    Sheet,
    /// A quick fade and a slight rise: the reduced-motion page change.
    Page,
    /// The constellation (#357): parts fold into stars and bloom one by one (see `part`).
    Stars,
}

impl Screen {
    pub fn motion(self) -> Motion {
        use Screen::*;
        match self {
            Play | Edit => Motion::Cut,
            LevelStart | Pause | BankEmpty | OutOfMoves => Motion::Popup,
            Win => Motion::Burst,
            Feed => Motion::Sheet,
            _ if reduced() => Motion::Page,
            _ => Motion::Stars,
        }
    }
}

static REDUCED: Local<bool> = Local::new(false);
static ARRIVAL: Local<(f32, bool)> = Local::new((f32::INFINITY, false));
static POPUP: Local<bool> = Local::new(false);
static WIN: Local<bool> = Local::new(false);
/// The current popup is Win (#359): its parts follow `win_part_at`.
pub fn set_win(on: bool) {
    WIN.set(on);
}
pub fn win_on() -> bool {
    WIN.get()
}
/// The current screen is a popup (#358): its parts follow `pop_part_at`, not the page change's bloom.
pub fn set_popup(on: bool) {
    POPUP.set(on);
}
pub fn popup() -> bool {
    POPUP.get()
}
/// The reduced-motion setting (`Save::calm`): pages fade and rise as before instead of folding into stars.
pub fn set_reduced(on: bool) {
    REDUCED.set(on);
}
pub fn reduced() -> bool {
    REDUCED.get()
}
/// Where the current screen is in its page change: seconds since it came in (or since its exit began when leaving).
/// Infinite means settled.
pub fn set_arrival(since: f32, leaving: bool) {
    ARRIVAL.set((since, leaving));
}
pub fn arrival() -> (f32, bool) {
    ARRIVAL.get()
}

/// Seconds the old screen's parts take to fade out, and from the new screen's start to when its last star is gone.
/// The 0.6 s fits 7 parts (part 6's thread ends at 0.64 s); the Journal caps at `4 + n.min(3)`, so a screen with more would be cut off.
pub const PART_EXIT: f32 = 0.2;
pub const PART_ARRIVE: f32 = 0.6;
/// Seconds what a wake brings out (the Ward's toggle, ward and card, #1134) takes to fade in on its first visit.
pub const WAKE_FADE: f32 = 0.8;

/// How a part is drawn mid page change: opaque 0..1, size about its own centre, a rise in mockup px, and how much of
/// its star border is threaded (0..1, from top-centre both ways).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Part {
    pub alpha: f32,
    pub scale: f32,
    pub dy: f32,
    pub trace: f32,
}
const PART_SETTLED: Part = Part { alpha: 1.0, scale: 1.0, dy: 0.0, trace: 1.0 };

pub fn win(s: f32, a: f32, d: f32) -> f32 {
    ((s - a) / d).clamp(0.0, 1.0)
}
pub fn out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}
pub fn in_out(x: f32) -> f32 {
    if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
}
/// When part `i` starts to bloom, seconds into the new screen (the change's clock less the exit): top to bottom, 0.04 s apart.
fn bloom_at(i: usize) -> f32 {
    0.28 + 0.04 * i as f32 - PART_EXIT
}
/// Part `i`'s arrival `since` seconds in. Leaving, every part fades and shrinks to 88% together; coming in,
/// parts bloom in order: alpha ease-out, a small overshoot in size, a 6 px rise, and the border thread.
pub fn part_at(since: f32, leaving: bool, i: usize) -> Part {
    if since.is_infinite() {
        return PART_SETTLED;
    }
    if leaving {
        let po = win(since, 0.0, PART_EXIT);
        return Part { alpha: 1.0 - out(po), scale: 1.0 - 0.12 * po, ..PART_SETTLED };
    }
    let (st, q) = (bloom_at(i), win(since, bloom_at(i), 0.26));
    Part { alpha: out(q), scale: 0.92 + 0.08 * back(q), dy: 6.0 * (1.0 - out(q)), trace: out(win(since, st, 0.32)) }
}
/// A popup part's start, seconds into the popup (#358): the panel (part 0) threads first, the rest come in turn.
fn pop_start(i: usize) -> f32 {
    0.3 + 0.045 * i as f32
}
/// Popup part `i` `since` seconds in. Part 0 is the panel: its border threads out from top-centre and back. The rest fade
/// and rise in turn; a `goal` pops from nothing with an overshoot instead. Lengths are mockup px (the mock's 216 px
/// canvas is 1.8x smaller).
pub fn pop_part_at(since: f32, leaving: bool, i: usize, goal: bool) -> Part {
    if since.is_infinite() {
        return PART_SETTLED;
    }
    if leaving {
        let f = out(win(since, 0.0, 0.1));
        return if i == 0 { Part { trace: 1.0 - in_out(win(since, 0.05, 0.22)), ..PART_SETTLED } } else { Part { alpha: 1.0 - f, dy: -4.0 * 1.8 * f, ..PART_SETTLED } };
    }
    if i == 0 {
        return Part { trace: in_out(win(since, 0.1, 0.28)), ..PART_SETTLED };
    }
    let q = win(since, pop_start(i), 0.22);
    if goal {
        return Part { alpha: (q * 3.0).min(1.0), scale: back(q), ..PART_SETTLED };
    }
    Part { alpha: out(q), dy: 8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED }
}
/// Win's parts (#359): 0 the frame, 1 the title, 2..=5 the loot stamping in, 6 the road, 7 the button and lockets, 8 the rest
/// (settled until it leaves). Starts in seconds, from the mock; lengths are mockup px (the mock's canvas is 1.8x smaller).
fn win_start(i: usize) -> f32 {
    match i {
        0 => 0.36,
        1 => 0.55,
        2..=5 => 0.72 + 0.16 * (i - 2) as f32,
        6 => 1.25,
        _ => 1.3,
    }
}
pub fn win_part_at(since: f32, leaving: bool, i: usize) -> Part {
    if leaving {
        return pop_part_at(since, true, i, false);
    }
    if since.is_infinite() || i > 7 {
        return PART_SETTLED;
    }
    let q = win(since, win_start(i), [0.26, 0.22, 0.2, 0.2, 0.2, 0.2, 0.22, 0.22][i]);
    match i {
        0 => Part { trace: in_out(q), ..PART_SETTLED },
        1 => Part { alpha: out(q), dy: -8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
        2..=5 => Part { alpha: out(q), scale: 1.0 + 0.9 * (1.0 - out(q)), ..PART_SETTLED },
        6 => Part { alpha: out(q), dy: 6.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
        _ => Part { alpha: out(q), dy: 8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
    }
}
fn start(i: usize) -> f32 {
    if WIN.get() { win_start(i) } else { pop_start(i) }
}
/// How far a popup goal's expanding ring has gone (0..1, 0 before and after), and the button's shine sweep (0..1).
pub fn pop_ring(since: f32, leaving: bool, i: usize) -> f32 {
    if leaving {
        return 0.0;
    }
    let q = win(since, start(i), 0.22);
    if q < 1.0 { q } else { 0.0 }
}
pub fn pop_shine(since: f32, i: usize) -> f32 {
    win(since, start(i) + 0.22, 0.28)
}
/// Part `i` of the current screen (see `set_arrival`); a popup's `goal` pops instead of rising.
pub fn part_kind(i: usize, goal: bool) -> Part {
    let (since, leaving) = ARRIVAL.get();
    match (POPUP.get(), WIN.get()) {
        (true, true) => win_part_at(since, leaving, i),
        (true, false) => pop_part_at(since, leaving, i, goal),
        _ => part_at(since, leaving, i),
    }
}
/// Part `i` takes taps once it has bloomed (a popup's, once it has landed).
pub fn part_live(i: usize) -> bool {
    let (since, leaving) = ARRIVAL.get();
    let at = if POPUP.get() { start(i) + 0.22 } else { bloom_at(i) + 0.26 };
    !leaving && since >= at
}
/// Star `i`: how far along its flight from the old part to the new one (0..1), and its opacity. `fresh` stars (no old
/// part of their own) fade in where they start.
pub fn star_at(since: f32, leaving: bool, i: usize, fresh: bool) -> (f32, f32) {
    if leaving {
        return (0.0, win(since, 0.0, 0.1));
    }
    let a = 1.0 - win(since, bloom_at(i) + 0.12, 0.15);
    // the flight starts 0.08 s into the change, inside the exit, but its target is unknown until the new screen draws:
    // early stars start then and still land on the change's clock
    let land = 0.08 + 0.025 * i as f32 + 0.24 - PART_EXIT;
    let start = (land - 0.24).max(0.0);
    (in_out(win(since, start, land - start)), if fresh { a.min(win(since, 0.0, 0.1)) } else { a })
}

impl Motion {
    /// Seconds an entrance takes.
    pub fn enter(self) -> f32 {
        match self {
            Motion::Cut => 0.0,
            Motion::Page => 0.25,
            Motion::Stars => PART_ARRIVE,
            Motion::Burst if !reduced() => 1.55,
            Motion::Popup if !reduced() => 1.0,
            Motion::Popup | Motion::Burst | Motion::Sheet => 0.3,
        }
    }
    /// Seconds an exit takes: shorter than the entrance.
    pub fn exit(self) -> f32 {
        match self {
            Motion::Cut => 0.0,
            Motion::Stars => PART_EXIT,
            Motion::Popup | Motion::Burst if !reduced() => 0.4,
            _ => 0.15,
        }
    }
}

/// How a screen is drawn mid-transition.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    /// About the screen centre.
    pub scale: f32,
    /// Downward shift, in screen heights.
    pub rise: f32,
    /// How opaque the popup scrims are.
    pub scrim: f32,
    /// How much a dark veil covers the screen.
    pub veil: f32,
    /// How opaque the popup layer is (what `stage::layer` applies); 0 when an exit ends, so nothing cuts out.
    pub alpha: f32,
}

pub const SETTLED: Shown = Shown { scale: 1.0, rise: 0.0, scrim: 1.0, veil: 0.0, alpha: 1.0 };

/// Ease-out with overshoot (CSS's easeOutBack, a little springier).
fn back(x: f32) -> f32 {
    let (c, y) = (2.5, x - 1.0);
    1.0 + (c + 1.0) * y * y * y + c * y * y
}

/// The screen `t` seconds into its entrance, or into its exit when `leaving`.
/// `from_page`: the screen before left on a dark veil (a page or sheet), so a popup lifts that veil instead of flashing the bare board.
pub fn shown(m: Motion, t: f32, leaving: bool, from_page: bool) -> Shown {
    use Motion::*;
    let d = if leaving { m.exit() } else { m.enter() };
    if d == 0.0 || m == Stars {
        return SETTLED;
    }
    let x = (t / d).clamp(0.0, 1.0);
    if leaving {
        let e = x * x;
        return match m {
            // the constellation popup's parts and thread fade themselves (see `pop_part_at`); its layer fades last as a net
            Popup | Burst if !reduced() => Shown { scrim: 1.0 - win(t, 0.08, 0.3), alpha: 1.0 - win(t, 0.28, 0.12), ..SETTLED },
            Popup | Burst => Shown { scrim: 1.0 - x, alpha: 1.0 - x, ..SETTLED },
            Sheet => Shown { rise: 0.5 * e, veil: x, ..SETTLED },
            _ => Shown { rise: -0.02 * e, veil: x, ..SETTLED },
        };
    }
    let out = 1.0 - (1.0 - x).powi(3);
    match m {
        Popup | Burst => {
            let o = if reduced() { out } else { 1.0 - (1.0 - win(t, 0.0, 0.3)).powi(3) };
            Shown { scrim: o, veil: if from_page { 1.0 - o } else { 0.0 }, alpha: if reduced() { o } else { 1.0 }, ..SETTLED }
        }
        Sheet => Shown { rise: 1.0 - out, veil: 1.0 - out, ..SETTLED },
        _ => Shown { rise: 0.04 * (1.0 - out), veil: 1.0 - out, ..SETTLED },
    }
}

/// Taps are ignored while a screen is leaving or still coming in, so a fast tap can't land on the wrong one.
/// A Stars screen, or a popup that isn't reduced, takes taps while it arrives, part by part (`part_live`), so only its exit holds them.
pub fn busy(screen: Screen, since: f32, leaving: bool) -> bool {
    let parts = match screen.motion() {
        Motion::Stars => true,
        Motion::Popup | Motion::Burst => !reduced(),
        _ => false,
    };
    leaving || (since < screen.motion().enter() && !parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Screen::*;

    #[test]
    fn every_entrance_settles_and_every_exit_is_shorter() {
        let _serial = crate::ui::local::serial();
        for m in [Motion::Popup, Motion::Burst, Motion::Sheet, Motion::Page] {
            assert!(m.exit() < m.enter() && (m.enter() <= 0.35 || matches!(m, Motion::Popup | Motion::Burst)), "{m:?}");
            for from_page in [false, true] {
                assert_ne!(shown(m, 0.0, false, from_page), SETTLED, "{m:?} starts unsettled");
                let end = shown(m, m.enter(), false, from_page);
                assert!((end.scale - 1.0).abs() < 1e-4 && end.rise.abs() < 1e-4 && end.scrim == 1.0 && end.veil == 0.0, "{m:?}");
                assert_eq!(shown(m, 9.0, false, from_page), end);
            }
        }
        assert_eq!(shown(Motion::Cut, 0.0, false, true), SETTLED);
        assert_eq!(shown(Motion::Cut, 0.0, true, false), SETTLED);
    }

    #[test]
    fn popups_overshoot_and_exits_fade_out() {
        let _serial = crate::ui::local::serial();
        let peak = |m| (1..35).map(|i| shown(m, i as f32 * 0.01, false, false).scale).fold(0.0, f32::max);
        assert!(peak(Motion::Burst) == 1.0 && peak(Motion::Popup) == 1.0, "the popup's parts move; the card never springs");
        assert_eq!(shown(Motion::Popup, 0.4, true, false).scrim, 0.0);
        assert_eq!(shown(Motion::Page, 0.15, true, false).veil, 1.0);
        // a sheet starts a whole screen down
        assert_eq!(shown(Motion::Sheet, 0.0, false, false).rise, 1.0);
    }

    #[test]
    fn every_popup_and_burst_screen_fades_to_nothing_when_it_leaves() {
        let _serial = crate::ui::local::serial();
        for screen in [LevelStart, Pause, BankEmpty, OutOfMoves, Win] {
            for calm in [false, true] {
                set_reduced(calm);
                let m = screen.motion();
                assert!(matches!(m, Motion::Popup | Motion::Burst), "{screen:?}");
                let alpha = |t| shown(m, t, true, false).alpha;
                assert_eq!(alpha(0.0), 1.0, "{screen:?} starts opaque");
                assert_eq!(alpha(m.exit()), 0.0, "{screen:?} calm={calm} is clear at the end of its exit");
                assert!((0..=20).map(|i| alpha(m.exit() * i as f32 / 20.0)).collect::<Vec<_>>().windows(2).all(|w| w[0] >= w[1]));
                assert_eq!(shown(m, m.enter(), false, false).alpha, 1.0);
            }
        }
        set_reduced(false);
    }

    #[test]
    fn popup_parts_thread_then_arrive_in_turn_and_play_lands_by_a_second() {
        let _serial = crate::ui::local::serial();
        set_popup(true);
        let at = |s: f32, i, goal| pop_part_at(s, false, i, goal);
        // the star is the thread's start; the frame is whole by 0.38 s
        assert_eq!((at(0.0, 0, false).trace, at(0.38, 0, false).trace), (0.0, 1.0));
        assert_eq!(at(0.0, 3, false).alpha, 0.0);
        assert_eq!(at(1.0, 9, false), PART_SETTLED);
        // a goal pops from nothing with an overshoot
        assert_eq!(at(pop_start(3), 3, true).scale, 0.0);
        assert!((1..22).any(|j| at(pop_start(3) + 0.01 * j as f32, 3, true).scale > 1.0));
        // out: the contents lift and fade by 0.1 s, the frame un-threads by 0.27 s
        assert_eq!((pop_part_at(0.1, true, 4, false).alpha, pop_part_at(0.27, true, 0, false).trace), (0.0, 0.0));
        assert!(pop_ring(pop_start(3) + 0.1, false, 3) > 0.0 && pop_ring(pop_start(3) + 0.1, true, 3) == 0.0, "no ring while leaving");
        // taps: a button takes them once it has landed (~0.75 s for the 6th), never while leaving
        set_arrival(pop_start(6) + 0.22, false);
        assert!(part_live(6) && pop_start(6) + 0.22 < 0.8 && !part_live(7));
        set_arrival(0.5, true);
        assert!(!part_live(0));
        set_arrival(f32::INFINITY, false);
        set_popup(false);
    }

    #[test]
    fn parts_bloom_top_to_bottom_and_take_taps_once_landed() {
        let _serial = crate::ui::local::serial();
        let at = |s: f32, i| {
            set_arrival(s, false);
            part_kind(i, false)
        };
        for i in 0..6 {
            assert_eq!(at(0.0, i).alpha, 0.0, "part {i} waits for its turn");
            assert_eq!(at(PART_ARRIVE, i), PART_SETTLED, "part {i} is settled when the arrival ends");
        }
        for s in [0.2, 0.3, 0.4, 0.5] {
            let a: Vec<f32> = (0..6).map(|i| at(s, i).alpha).collect();
            assert!(a.windows(2).all(|w| w[0] >= w[1]), "{s}: {a:?}");
        }
        // star i lands 0.32 + 0.025i s into the change, the exit's 0.2 s included
        for i in 0..8 {
            let land = 0.12 + 0.025 * i as f32;
            assert_eq!((star_at(0.0, false, i, false).0, star_at(land, false, i, false).0), (0.0, 1.0), "star {i}");
        }
        // a part takes taps from the end of its bloom; the next one a beat later
        set_arrival(bloom_at(0) + 0.26, false);
        assert!(part_live(0) && !part_live(1));
        set_arrival(0.0, false);
        assert!(!part_live(0));
        // leaving, every part fades out and shrinks to 88%, and holds no taps
        set_arrival(PART_EXIT, true);
        assert_eq!((part_kind(0, false).alpha, part_kind(3, false).scale), (0.0, 0.88));
        assert!(!part_live(0));
        set_arrival(f32::INFINITY, false);
    }

    #[test]
    fn win_lands_its_results_in_turn_and_the_button_by_1_52_s() {
        let _serial = crate::ui::local::serial();
        let at = |s: f32, i| win_part_at(s, false, i);
        assert_eq!((at(0.36, 0).trace, at(0.62, 0).trace), (0.0, 1.0));
        assert_eq!(at(0.72, 2).scale, 1.9);
        assert!(at(0.9, 3).alpha > 0.0 && at(0.9, 3).scale > 1.0 && at(0.9, 4).alpha == 0.0);
        assert_eq!(at(1.6, 7), PART_SETTLED);
        set_popup(true);
        set_win(true);
        set_arrival(1.4, false);
        assert!(!part_live(7));
        set_arrival(1.53, false);
        assert!(part_live(7));
        set_arrival(f32::INFINITY, false);
        set_win(false);
        set_popup(false);
    }

    #[test]
    fn the_stop_nudge_waits_to_land() {
        let _serial = crate::ui::local::serial();
        // OutOfMoves doesn't hold taps, so the nudge's buttons wait on its own part
        assert!(!busy(OutOfMoves, 0.1, false));
        set_popup(true);
        set_arrival(0.1, false);
        assert!(!part_live(crate::screens::stop_nudge::PART));
        set_arrival(f32::INFINITY, false);
        assert!(part_live(crate::screens::stop_nudge::PART));
        set_popup(false);
    }

    #[test]
    fn taps_wait_out_the_transition() {
        let _serial = crate::ui::local::serial();
        // Win's parts take taps as they land too (#359)
        assert!(!busy(Win, 0.1, false) && busy(Win, 0.1, true));
        // a popup's parts take taps one by one as they land (`part_live`), so only its calm version waits
        assert!(!busy(Pause, 0.1, false));
        set_reduced(true);
        assert!(busy(Pause, 0.1, false) && !busy(Pause, 0.31, false));
        set_reduced(false);
        assert!(busy(Main, 5.0, true));
        // the board under the popups takes taps at once
        assert!(!busy(Play, 0.0, false));
    }
}
