//! "I'm getting sleepy" (#107): after a long play stretch, a level end offers the garden. Drawn in place of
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

/// Whether arriving at `to` raises the nudge. A due card (BreakOver) already asks her to stop, and its Main would
/// turn the nudge's "Garden" into that card, so the nudge waits until no card is due.
pub fn shows(to: Screen, card: Option<Screen>, due: bool) -> bool {
    matches!(to, Screen::Win | Screen::OutOfMoves) && card.is_none() && due
}

/// The stage part its buttons live in: one part, so they wait for it to land.
pub const PART: usize = 1;

/// Some(true) = Garden, Some(false) = one more.
pub fn draw(jw: &Jewels, bee: &bumbleina::Rig) -> Option<bool> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    backdrop(Color::new(0.06, 0.02, 0.15, 0.85));
    sv(k.r(22.0, 200.0, 346.0, 440.0), 22.0 * m, m);
    twinkle(jw, k.p(22.0, 200.0), 24.0 * m, now, 0.4);
    let cx = k.p(195.0, 0.0).x;
    text_in(SCRIPT, "I'm getting sleepy,", cx, k.p(0.0, 250.0).y, 22.0 * m, BLUSH);
    text_in(SCRIPT, "let's go look at the garden?", cx, k.p(0.0, 282.0).y, 22.0 * m, BLUSH);
    bee.draw(k.p(195.0, 520.0), 190.0 * m, now, true);
    let garden = k.r(40.0, 540.0, 310.0, 54.0);
    pill_button(garden, "Garden", true, m, now);
    let more = link("one more", cx, k.p(0.0, 622.0).y, 15.0 * m, m, 0.5);
    if tapped(garden) {
        return Some(true);
    }
    tapped(more).then_some(false)
}

/// Main's one small calm line, on the vanity top under the lockets.
pub fn main_line(t: &Today) {
    let k = Mock::new();
    text_in(BODY, &figures(t), k.p(195.0, 0.0).x, k.p(0.0, 836.0).y, 12.0 * k.m, LBL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_due_card_holds_the_nudge_back() {
        assert!(shows(Screen::Win, None, true));
        assert!(shows(Screen::OutOfMoves, None, true));
        assert!(!shows(Screen::Win, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::OutOfMoves, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::Win, None, false));
        assert!(!shows(Screen::Main, None, true));
    }
}
