//! "BreakOver" (#106): the break ran out, so Bumbleina asks, gently, whether to focus again. An end-of-level card
//! (`screen::card`): it never interrupts a level, and "one more level" always plays one. No mockup yet; it follows Reunion.
use super::*;
use coven_meta::Save;

/// The card is due once the break has run out, unless "one more level" is still being played or the sealed bonus is waiting to be tapped.
pub fn due(save: &Save, now: u64, one_more: bool) -> Option<Screen> {
    (!one_more && !save.roll_due() && save.focus.as_ref().is_some_and(|s| s.break_over(now))).then_some(Screen::BreakOver)
}

pub fn draw(save: &mut Save, now: u64, one_more: &mut bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading("Break's done", k.p(195.0, 74.0), 30.0 * m, 0.5);

    arch(jw, k.r(90.0, 104.0, 210.0, 300.0), m);
    bee.draw(k.p(195.0, 396.0), 270.0 * m, t, true);
    twinkle(jw, k.p(90.0, 160.0), 28.0 * m, t, 0.0);
    twinkle(jw, k.p(300.0, 280.0), 20.0 * m, t, 1.0);

    // what she says; the fonts have no ✨, so the sparkle is drawn
    sv(k.r(18.0, 424.0, 354.0, 96.0), 18.0 * m, m);
    let (said, size) = ("break's done", 20.0 * m);
    let w = text_w(SCRIPT, said, size);
    text_a(SCRIPT, said, x(195.0) - w / 2.0 - 12.0 * m, y(462.0), size, BLUSH, 0.0);
    jewel::sparkle(vec2(x(195.0) + w / 2.0 + 4.0 * m, y(455.0)), 9.0 * m * (0.85 + 0.15 * (t * 2.4).sin()), 0.0, WHITE);
    text_in(SCRIPT, "shall we focus?", x(195.0), y(495.0), size, BLUSH);

    let again = k.r(18.0, 548.0, 354.0, 58.0);
    pill_button(again, "Focus again", true, m, t);
    let more = link("one more level", x(195.0), y(650.0), 15.0 * m, m, 0.5);
    if tapped(again) {
        // ends the finished session for good, so the break bell and this card stay quiet
        if let Some(s) = save.focus.as_mut() {
            s.stop(now);
        }
        return Some(Event::OpenFocus);
    }
    if tapped(more) {
        *one_more = true;
        return Some(Event::OpenLevel);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::bonus::Bonus;
    use coven_meta::focus::{Preset, Session};

    #[test]
    fn an_unbroken_seal_keeps_the_card_away() {
        let mut save = Save::new();
        let mut s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        save.focus = Some(s.clone());
        assert_eq!(due(&save, 1000 + 120, false), Some(Screen::BreakOver));
        s.bonus = Some(Bonus { first_ever: 0, first_day: 0, comeback: 0, roll_due: true, roll: None });
        save.focus = Some(s);
        assert_eq!(due(&save, 1000 + 120, false), None);
    }

    #[test]
    fn one_more_level_hides_the_finished_break() {
        // main reads `card` after the draw, so the tap that sets one_more must clear it on the same frame
        let mut save = Save::new();
        save.focus = Some(Session::start(1000, Preset { focus_min: 1, break_min: 1 }));
        assert_eq!(due(&save, 1000 + 120, true), None);
        assert_eq!(due(&save, 1000 + 120, false), Some(Screen::BreakOver));
    }
}
