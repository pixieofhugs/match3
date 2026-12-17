//! The daily "how did play feel today?" check-in (#906), asked at the end of a play stretch: on BankEmpty (#1453).
//! A cloud with three faces; a face logs `feel`, a tap anywhere else lets it go.
use super::*;
use crate::ui::local::Local;

/// The cloud's size in mock px; faces and their words sit inside it.
pub const SIZE: (f32, f32) = (172.0, 132.0);
/// A face's centre as a share of the width (first, then the pitch), its y below the cloud's top, its radius, and its word's baseline.
const FACE: (f32, f32, f32, f32, f32) = (0.19, 0.31, 76.0, 16.0, 112.0);
const WORDS: [&str; 3] = ["more", "just right", "too much"];

fn at(i: usize, cloud: Rect, m: f32) -> Vec2 {
    vec2(cloud.x + cloud.w * (FACE.0 + FACE.1 * i as f32), cloud.y + FACE.2 * m)
}

/// The day's check-in: `(day, Some(t))` on screen since `t`, `(day, None)` let go for this run.
type Feel = Option<(u64, Option<f32>)>;
static FEELING: Local<Feel> = Local::new(None);
/// Seconds on screen that count as seen: then the day's asking is saved even if she never answers.
const SEEN: f32 = 4.0;

/// Set when she leaves the board after spending earned moves (#1453): Main then shows the check-in, until she leaves Main.
static EXIT: Local<bool> = Local::new(false);

pub fn exiting() -> bool {
    EXIT.get()
}

/// The next value of `EXIT` for a move `from` -> `to`: armed by any way home from the board (Pause, Win's castle locket,
/// OutOfMoves) after earned play, dropped on leaving Main. Pause -> Garden doesn't ask: Main is the one place it's asked.
fn exit_after(armed: bool, from: Screen, to: Screen, spent: bool) -> bool {
    match (from, to) {
        (Screen::Pause | Screen::Win | Screen::OutOfMoves, Screen::Main) => spent,
        (Screen::Main, t) if t != Screen::Main => false,
        _ => armed,
    }
}

pub fn on_move(from: Screen, to: Screen, spent: bool) {
    EXIT.set(exit_after(EXIT.get(), from, to, spent));
}

/// Earned moves were spent today, and not as a brand-new player's starter gift before her first focus (BankEmpty's rule).
pub fn earned(save: &coven_meta::Save) -> bool {
    save.today.spent() && !super::bank_empty::first(save)
}

/// Where the exit check-in sits on Main, beside her head and clear of her (mock px x, y; `SIZE`).
const ON_MAIN: (f32, f32) = (216.0, 168.0);

/// The check-in's cloud on Main when it shows this frame, so Main's taps under it give way (#1453).
pub fn on_main(save: &coven_meta::Save, at_s: u64) -> Option<Rect> {
    shows(save, at_s).then(|| Mock::new().r(ON_MAIN.0, ON_MAIN.1, SIZE.0, SIZE.1))
}

/// Armed by the way home, and today's check-in is still to ask or on screen (once a day, shared with BankEmpty's).
fn shows(save: &coven_meta::Save, at_s: u64) -> bool {
    let day = coven_meta::bonus::day(at_s, super::focus_done::local_offset(at_s));
    exiting() && ask(FEELING.get(), save.feel_day, day, 0.0).is_some_and(|f| f.0 == day && f.1.is_some())
}

/// Asks today's check-in unless today's is saved or already asked this run.
fn ask(f: Feel, saved: Option<u64>, day: u64, now: f32) -> Feel {
    if saved != Some(day) && f.map(|f| f.0) != Some(day) { Some((day, Some(now))) } else { f }
}

/// Whether the check-in shown since `since` is used up for the day: she answered, or it has really been seen.
fn marks(since: f32, now: f32, picked: bool) -> bool {
    picked || now - since >= SEEN
}

/// One round face (#906) centred `c`: wide-eyed and smiling, calm, or squeezed-shut and wobbly.
fn face(i: usize, c: Vec2, r: f32, m: f32) {
    ui::light::dot(c, r, CREAM_PALE);
    ui::light::ring(c, r, 1.6 * m, PLUM);
    let (e, w) = (vec2(r * 0.38, -r * 0.18), r * 0.14);
    for sx in [-1.0, 1.0] {
        let eye = c + vec2(sx * e.x, e.y);
        match i {
            0 => ui::light::ink(&ui::light::arc(eye, w * 1.7, w * 1.7, std::f32::consts::PI, std::f32::consts::TAU, 8), PLUM, m),
            1 => ui::light::dot(eye, w * 1.1, PLUM),
            2 => ui::light::ink(&[eye - vec2(w * 1.6, 0.0), eye + vec2(w * 1.6, 0.0)], PLUM, m),
            _ => {}
        }
        ui::light::dot(c + vec2(sx * r * 0.62, r * 0.2), w * 1.4, BLUSH.with_alpha(0.8));
    }
    let mouth = match i {
        0 => ui::light::arc(c + vec2(0.0, r * 0.1), r * 0.42, r * 0.42, 0.2, 2.94, 12),
        1 => ui::light::arc(c + vec2(0.0, r * 0.22), r * 0.3, r * 0.2, 0.3, 2.84, 10),
        _ => (0..=8).map(|j| c + vec2((j as f32 / 8.0 - 0.5) * r * 0.8, r * 0.5 + if j % 2 == 0 { 0.0 } else { -r * 0.12 })).collect(),
    };
    ui::light::ink(&mouth, PLUM, m);
}

/// Draws today's check-in in `cloud` (SIZE) when it is due, and saves the asking once she answered or it was seen.
/// `at_s` is the clock's seconds, for the bonus day.
pub fn draw(k: &Mock, jw: &Jewels, store: &crate::store::Store, save: &mut coven_meta::Save, cloud: Rect, at_s: u64) {
    let (m, now) = (k.m, get_time() as f32);
    let day = coven_meta::bonus::day(at_s, super::focus_done::local_offset(at_s));
    let was = FEELING.get();
    FEELING.set(ask(was, save.feel_day, day, now));
    let asked = FEELING.get() != was;
    let Some(t) = FEELING.get().filter(|f| f.0 == day).and_then(|f| f.1) else { return };
    super::cloud(k, cloud, &["how did play", "feel today?"], cloud.y + 18.0 * m, vec2(cloud.x - 20.0 * m, cloud.y));
    let mut pen = Style::Small.px(9.5 * m).tint(PLUM);
    pen.size = WORDS.iter().map(|w| pen.fit(w, FACE.1 * cloud.w - 4.0 * m).size).fold(pen.size, f32::min); // one size for all three
    let mut pick = None;
    for (i, name) in WORDS.iter().enumerate() {
        let c = at(i, cloud, m);
        text(pen, name, vec2(c.x, cloud.y + FACE.4 * m), 0.5);
        if Locket::new(c, FACE.3 * m, Gem::AMBER).draw(jw, &|c| face(i, c, 12.0 * m, m)).tapped {
            pick = Some(i);
        }
    }
    if let Some(i) = pick {
        crate::log::log("feel", &format!("v={} from=play", coven_meta::trial::FEEL[i]));
    }
    // saved only once answered or really seen, so a stray tap in the first moment doesn't use up the day
    let mark = marks(t, now, pick.is_some()) && coven_meta::trial::feel_due(&mut save.feel_day, day);
    if pick.is_some() || (ui::control::any_tap() && !asked && crate::stage::live()) {
        if pick.is_some() {
            ui::control::claim_press();
        }
        FEELING.set(Some((day, None)));
    }
    if mark {
        store.write(save);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_in_is_asked_once_a_day_and_saved_only_once_seen_or_answered() {
        let _serial = crate::ui::local::serial();
        let f = ask(None, None, 7, 1.0);
        assert_eq!(f, Some((7, Some(1.0))));
        assert_eq!(ask(f, None, 7, 2.0), f, "asked once, not restarted");
        assert_eq!(ask(Some((7, None)), None, 7, 2.0), Some((7, None)), "let go stays let go this run");
        assert_eq!(ask(None, Some(7), 7, 2.0), None, "today's already saved");
        assert_eq!(ask(Some((6, None)), Some(6), 7, 2.0), Some((7, Some(2.0))), "a new day asks again");
        assert!(!marks(1.0, 1.0 + SEEN - 0.1, false) && marks(1.0, 1.0 + SEEN, false) && marks(1.0, 1.2, true));
    }

    #[test]
    fn the_exit_check_in_needs_earned_play_and_goes_with_main() {
        let _serial = crate::ui::local::serial();
        assert!(exit_after(false, Screen::Pause, Screen::Main, true));
        assert!(!exit_after(false, Screen::Pause, Screen::Main, false), "nothing earned was played");
        assert!(exit_after(false, Screen::Win, Screen::Main, true), "the castle locket home from Win asks too");
        assert!(exit_after(false, Screen::OutOfMoves, Screen::Main, true), "so does home from OutOfMoves");
        assert!(!exit_after(false, Screen::Win, Screen::Main, false));
        assert!(!exit_after(false, Screen::FocusDone, Screen::Main, true), "never from a focus");
        assert!(exit_after(true, Screen::Main, Screen::Main, true));
        assert!(!exit_after(true, Screen::Main, Screen::GardenPlace, true), "leaving Main drops it");
    }

    #[test]
    fn the_starter_gift_is_not_earned_play() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::fresh();
        s.today.spend();
        assert!(!earned(&s), "a brand-new player's first board never asks");
        s.rewards.sessions = 1;
        assert!(earned(&s), "after her first focus it does");
        s.today = Default::default();
        assert!(!earned(&s), "nothing spent today");
    }

    #[test]
    fn the_cloud_on_main_shows_only_when_armed_and_unasked() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::fresh();
        let (t, was) = (1_000_000, EXIT.get());
        EXIT.set(false);
        assert!(!shows(&s, t), "not armed");
        EXIT.set(true);
        assert!(shows(&s, t), "armed and not asked today: Main gives way under it");
        assert!(ON_MAIN.0 + SIZE.0 <= 390.0, "on the screen");
        s.feel_day = Some(coven_meta::bonus::day(t, super::super::focus_done::local_offset(t)));
        assert!(!shows(&s, t), "already asked today (BankEmpty's or here): no cloud");
        EXIT.set(was);
    }

    #[test]
    fn the_faces_and_their_words_sit_inside_the_cloud() {
        let _serial = crate::ui::local::serial();
        let cloud = Rect::new(0.0, 0.0, SIZE.0, SIZE.1);
        let hit = FACE.3 + 10.0; // a face's real tap zone half-width
        assert!(FACE.2 + FACE.3 + 4.0 < FACE.4 - 10.0 && FACE.4 + 8.0 <= SIZE.1, "the words sit between the faces and the cloud's edge");
        for i in 0..3 {
            let c = at(i, cloud, 1.0);
            assert!(c.x - hit >= 0.0 && c.x + hit <= cloud.w && c.y + hit <= cloud.h, "face {i} leaves its cloud");
            if i > 0 {
                assert!(c.x - at(i - 1, cloud, 1.0).x >= 2.0 * hit, "face {i}'s tap zone overlaps its neighbour's");
            }
        }
    }
}
