//! "FocusDone": session totals, the sealed bonus and the buds that bloomed. The totals and the break are
//! real; the seal (#6), the first-session bonus and blooms (#10) are still shells.
use super::*;
use coven_meta::focus::{Phase, Session};

pub fn draw(bank: u32, session: Option<&Session>, at: u64, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading("all done!", vec2(cx, y(62.0)), 32.0 * m, 0.5);
    let mins = session.map_or(0, |s| s.paid_min);
    let s_ = if mins == 1 { "" } else { "s" };
    let sub = match session.filter(|s| s.phase(at) == Phase::OnBreak) {
        Some(s) => {
            let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at));
            format!("break · {}:{:02} left · {mins} star{s_} lit", left / 60, left % 60)
        }
        None => format!("{mins} minute{s_} of focus · {mins} star{s_} lit"),
    };
    text_in(BODY, &sub, cx, y(92.0), 13.0 * m, LBL);

    let card = k.r(16.0, 108.0, 358.0, 186.0);
    sv(card, 20.0 * m, m);
    twinkle(jw, k.p(17.0, 109.0), 22.0 * m, now, 0.0);
    let (left, right) = (k.p(34.0, 0.0).x, k.p(356.0, 0.0).x);
    text_a(BODY, &format!("{mins} focused minute{s_}"), left, y(146.0), 16.0 * m, SV, 0.0);
    text_a(BODY, &format!("+{mins}"), right, y(146.0), 16.0 * m, CREAM, 1.0);
    text_a(BODY, "first session today", left, y(176.0), 16.0 * m, SV, 0.0);
    text_a(BODY, "soon", right, y(176.0), 14.0 * m, fade(LBL, 0.6), 1.0);
    text_a(BODY, "bonus roll", left, y(217.0), 16.0 * m, SV, 0.0);
    let seal = k.r(186.0, 192.0, 168.0, 42.0);
    pill_button(seal, "Break the seal", true, m * 0.8, now);
    dim(seal, m);
    jewel::silver_line(k.p(34.0, 245.0), k.p(356.0, 245.0), 1.5 * m);
    text_a(BODY, "move bank", left, y(275.0), 16.0 * m, SV, 0.0);
    text_a(DECO, &bank.to_string(), right, y(276.0), 20.0 * m, CREAM, 1.0);

    // buds: none bloom until #10
    let buds = k.r(16.0, 310.0, 358.0, 80.0);
    sv(buds, 18.0 * m, m);
    outline(&rrect_points(buds, 18.0 * m), 2.0 * m, CREAM);
    teacup(jw, k.p(60.0, 372.0), 0.75 * m, None);
    teacup(jw, k.p(112.0, 372.0), 0.75 * m, None);
    text_a(BODY, "no buds this time", k.p(148.0, 0.0).x, y(342.0), 16.0 * m, SV, 0.0);
    text_a(BODY, "pour mana in a pot to grow one", k.p(148.0, 0.0).x, y(361.0), 12.0 * m, LBL, 0.0);
    let see = k.r(298.0, 328.0, 60.0, 44.0);
    pill_button(see, "See", false, m * 0.9, now);
    if tapped(see) {
        ev = Some(Event::OpenBloom);
    }

    arch(jw, k.r(120.0, 408.0, 150.0, 280.0), m);
    bee.draw(k.p(195.0, 682.0), 260.0 * m, now, true);
    note(&k, k.r(16.0, 420.0, 118.0, 62.0), -3.0, &[(SCRIPT, "break time!", 15.0, BLUSH, 27.0), (SCRIPT, "play with me?", 15.0, BLUSH, 48.0)]);
    twinkle(jw, k.p(332.0, 444.0), 24.0 * m, now, 0.4);
    twinkle(jw, k.p(307.0, 517.0), 14.0 * m, now, 0.9);

    let (play, garden, again) = (k.r(16.0, 698.0, 358.0, 60.0), k.r(16.0, 772.0, 172.0, 48.0), k.r(202.0, 772.0, 172.0, 48.0));
    pill_button(play, "Play", true, m, now);
    pill_button(garden, "Garden", false, m, now);
    pill_button(again, "Focus again", false, m, now);
    for (r, e) in [(play, Event::OpenLevel), (garden, Event::Garden), (again, Event::OpenFocus)] {
        if tapped(r) {
            ev = Some(e);
        }
    }
    ev
}
