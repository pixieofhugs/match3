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
    // her mirror in the middle, her cloud floating above it
    mirror(jw, bee, k.r(120.0, 136.0, 150.0, 250.0), m, t);
    let say = k.r(100.0, 19.0, 190.0, 84.0); // 7 px up so the tail's pearl clears the mirror's heart gem
    cloud(&k, say, &["break's done!", "shall we focus?"], say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 200.0)), t);

    // a fresh spell, unlit, a soft sparkle breathing in its orb
    let c = k.p(195.0, 500.0);
    spell(jw, c, 76.0 * m, 10, 0, t, m);
    jewel::sparkle(c, 16.0 * m * (0.8 + 0.2 * (t * 2.0).sin()), 0.0, fade(WHITE, 0.8));

    let again = k.r(36.0, 614.0, 318.0, 62.0);
    crate::ribbon_btn(jw, again, "Focus again", Style::Ribbon, m, t, true);
    // "one more level" is a rose locket with the play sigil
    let lc = k.p(195.0, 734.0);
    locket(jw, lc, 27.0 * m, m, 1.0, Some(LIGHT_OF[0]), true);
    icons::sigil_icon(jw, Icon::Play, lc, 46.0 * m);
    text(Style::Label.px(13.0 * m).tint(SILVER), "one more level", vec2(lc.x, lc.y + 46.0 * m), 0.5);
    let more = Rect::new(lc.x - 50.0 * m, lc.y - 30.0 * m, 100.0 * m, 82.0 * m);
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
