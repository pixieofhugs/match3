//! "I'm getting sleepy" (#107): after a long play stretch, a level end asks whether to focus together. Drawn in place of
//! Win's or OutOfMoves' popup, so it never interrupts a level. Also the played/focused-today line.
use super::*;
use coven_meta::today::Today;

fn mins(n: u32) -> String {
    if n < 60 { format!("{n} min") } else { format!("{} h {} min", n / 60, n % 60) }
}

/// Said plainly, never as a score.
pub fn figures(t: &Today) -> String {
    format!("focused today {} · played today {}", mins(t.focused_min()), mins(t.played_min()))
}

/// Whether arriving at `to` raises the nudge. A due card (BreakOver) already asks her to stop, and its Garden
/// (`card` maps the GardenPlace a level end lands on) would turn the nudge's "Garden" into that card, so the nudge waits until no card is due.
pub fn shows(to: Screen, card: Option<Screen>, due: bool) -> bool {
    matches!(to, Screen::Win | Screen::OutOfMoves) && card.is_none() && due
}

/// The stage part its buttons live in: one part, so they wait for it to land.
pub const PART: usize = 1;

/// Some(true) = focus, Some(false) = one more.
pub fn draw(jw: &Jewels, bee: crate::chibi::Art) -> Option<bool> {
    let k = Mock::new();
    let m = k.m;
    backdrop(SCRIM_DEEP.with_alpha(0.85));
    sv(k.r(22.0, 200.0, 346.0, 440.0), 22.0 * m, m);
    let cx = k.p(195.0, 0.0).x;
    chibi::draw(bee, chibi::Act::OutOfMoves, k.r(110.0, 330.0, 170.0, 190.0)); // sleepy, hand to her cheek
    let say = k.r(70.0, 220.0, 250.0, 96.0);
    cloud(&k, say, &["we played a lot!", "focus together?"], say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 383.0)));
    let focus = Plate::new(k.r(40.0, 540.0, 310.0, 54.0), "focus", Gem::VIOLET).draw(jw);
    let more = Link::new("one more", vec2(cx, k.p(0.0, 622.0).y), 15.0 * m, 0.5).draw();
    if focus.tapped {
        return Some(true);
    }
    more.tapped.then_some(false)
}

/// Main's one small calm line, on the vanity top under the lockets.
pub fn main_line(t: &Today) {
    let k = Mock::new();
    text(Style::Caption.px(12.0 * k.m).tint(LABEL), &figures(t), vec2(k.p(195.0, 0.0).x, k.p(0.0, 836.0).y), 0.5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_due_card_holds_the_nudge_back() {
        let _serial = crate::ui::local::serial();
        assert!(shows(Screen::Win, None, true));
        assert!(shows(Screen::OutOfMoves, None, true));
        assert!(!shows(Screen::Win, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::OutOfMoves, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::Win, None, false));
        assert!(!shows(Screen::Main, None, true));
    }

    #[test]
    fn twenty_minutes_of_play_raises_it_on_a_ladder_save() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        save.ladder = true;
        let t0 = 1_700_000_000;
        (t0..=t0 + coven_meta::today::NUDGE_SECS).for_each(|n| _ = save.today.tick(n, 0, true));
        assert!(shows(Screen::Win, None, save.today.nudge_due()));
    }
}
