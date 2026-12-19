//! "BankEmpty" (#363, #406, from main.rs).
use crate::frame::Kit;
use super::*;

/// The first ever BankEmpty's two lengths (#1254): a short win, and the normal session.
const SHORT_MINS: u32 = 10;
const LONG_MINS: u32 = 25;

/// The screen's own state, owned by main and handed in each frame (#1722).
#[derive(Default)]
pub struct BankEmptyUi {
    /// A length the short/normal plates ask FocusSetup's dial to open on (#1254); its next frame takes it (`take_want`).
    want: Option<u32>,
}

fn want(ui: &mut BankEmptyUi, n: u32) {
    ui.want = Some(n);
}

pub(crate) fn take_want(ui: &mut BankEmptyUi) -> Option<u32> {
    ui.want.take()
}

/// No focus yet, ever (#1254). Moon wakes only on Main, but FocusDone's "play" skips Main, so a done focus is `due` before it is `woken`.
pub(crate) fn first(save: &coven_meta::Save) -> bool {
    use coven_meta::wake::{due, woken, Wake};
    !woken(save, Wake::Moon) && !due(save, Wake::Moon, 0)
}

/// The line under "go focus": `m` minutes and what they pay.
fn head_line(m: u32, rate: u16) -> String {
    format!("{m} min · {}", coven_meta::focus::moves_for(m, rate))
}

/// "BankEmpty" (#363): the board waits under chibi Bumbleina while she asks you to focus with her. Never a fail.
/// "Focus together" goes to FocusSetup and the garden charm to Main, both keeping the board.
pub(crate) fn draw(kit: &Kit, ui: &mut BankEmptyUi, feel_ui: &mut super::feel::FeelUi, save: &mut coven_meta::Save, at: u64) -> Option<Event> {
    let Kit { jw, bee, store, .. } = *kit;
    let k = Mock::new();
    let m = k.m;
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    popup_frame(k.r(14.0, 136.0, 362.0, 600.0), m);
    stage::part(1, k.r(24.0, 168.0, 150.0, 250.0));
    chibi::draw(bee, chibi::Act::BankEmpty, k.r(10.0, 169.0, 166.0, 167.0));
    let say = k.r(186.0, 196.0, 190.0, 84.0);
    stage::part(2, say);
    let first = first(save);
    let words: &[&str] = if first { &["let's gather starlight!"] } else { &["out of moves!", "focus with me?"] };
    screens::cloud(&k, say, words, say.y + 22.0 * m, screens::her_face().unwrap_or(k.p(98.0, 230.0)));
    if !first {
        // the day's "how did play feel?" (#1453): at the end of a play stretch, never before her first earned play
        let feel = k.r(187.0, 282.0, screens::feel::SIZE.0, screens::feel::SIZE.1);
        stage::part(7, feel);
        screens::feel::draw(feel_ui, &k, jw, store, save, feel, at);
    }
    stage::part(3, k.r(95.0, 455.0, 200.0, 70.0));
    text(Style::PopupTitle, "go focus", k.p(195.0, 482.0), 0.5);
    text(Style::Body.px(14.0 * m).tint(LABEL), "the board waits right here", vec2(k.p(195.0, 0.0).x, k.p(0.0, 512.0).y), 0.5);
    let focus = k.r(36.0, 580.0, 318.0, 62.0);
    stage::part(5, focus);
    let (mut tapped, mut at) = (false, focus.center());
    if first {
        // #1254: the first ever focus is a short 10 beside the normal 25; each plate opens FocusSetup wound to its length
        let (short, long) = (k.r(36.0, 580.0, 153.0, 62.0), k.r(201.0, 580.0, 153.0, 62.0));
        for (r, n, gem) in [(short, SHORT_MINS, Gem::VIOLET), (long, LONG_MINS, Gem::SKY)] {
            if Plate::new(r, &format!("{n} min"), gem).draw(jw).tapped {
                want(ui, n);
                tapped = true;
            }
        }
        at = short.center();
    } else {
        // "25 min · 25" and the moves sigil: the length FocusSetup opens on and what it pays, no bonuses
        stage::part(4, k.r(95.0, 522.0, 200.0, 30.0));
        let head = &head_line(super::focus_setup::last_length(save), save.pay_rate);
        let hw = measure(Style::Label.px(13.0 * m), head);
        let x = k.p(195.0, 0.0).x - (hw + 26.0 * m) / 2.0;
        text(Style::Label.px(13.0 * m).tint(fade(LABEL, 0.8)), head, vec2(x + hw / 2.0, k.p(0.0, 540.0).y), 0.5);
        icon::draw(Icon::Moves, vec2(x + hw + 14.0 * m, k.p(0.0, 535.5).y), 22.0 * m, WHITE);
        tapped = Plate::new(focus, "focus together", Gem::VIOLET).draw(jw).tapped;
    }
    if first && save.tutorial {
        ui::control::hand(at + vec2(50.0, 6.0) * m, 34.0 * m);
    }
    let mut garden = false;
    if coven_meta::wake::woken(save, coven_meta::wake::Wake::Garden) {
        let gp = screens::garland(k.p(120.0, 674.0), k.p(270.0, 674.0), 12.0 * m, 10, 5, m);
        stage::part(6, Rect::new(gp(0.5).x - 40.0 * m, gp(0.5).y - 10.0 * m, 80.0 * m, 80.0 * m));
        garden = Charm::new(CharmKind::Leaf, gp(0.5), 26.0 * m, "garden").draw(jw).tapped;
    }
    if cfg!(not(target_os = "android")) {
        text(Style::Small.px(11.0 * m).tint(DEV_NOTE.with_alpha(0.5)), "dev: G gives 10 moves", vec2(k.p(195.0, 0.0).x, k.p(0.0, 822.0).y), 0.5);
    }
    let home = RoundButton::back(k.p(44.0, 166.0)).draw(jw);
    [(tapped, Event::OpenFocus), (garden, Event::Garden), (home.tapped, Event::Back)].into_iter().find(|&(t, _)| t).map(|(_, e)| e)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_short_plate_winds_the_next_focus_dial_to_ten() {
        let mut ui = super::BankEmptyUi::default();
        super::want(&mut ui, super::SHORT_MINS);
        assert_eq!(super::take_want(&mut ui), Some(super::SHORT_MINS));
        assert_eq!(super::take_want(&mut ui), None, "taken once");
    }

    #[test]
    fn the_line_says_what_a_focus_pays() {
        assert_eq!(super::head_line(25, 10), "25 min · 25");
    }

    #[test]
    fn only_a_save_that_never_focused_gets_the_short_offer() {
        let mut s = coven_meta::Save::fresh();
        assert!(super::first(&s));
        s.rewards.sessions = 1; // one focus done, then "play" from FocusDone: Moon due, not yet woken
        assert!(!coven_meta::wake::woken(&s, coven_meta::wake::Wake::Moon));
        assert!(!super::first(&s));
        assert!(!super::first(&coven_meta::Save::new()), "old saves never see it");
    }
}
