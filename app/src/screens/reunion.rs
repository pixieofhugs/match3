//! "Reunion" (#15): shown once after 3+ days away, as a card over Main (`screen::card`). The words live in
//! `coven_meta::reunion`; this paints them, the return gift and the trinket, plus the cloud-bunny's nap on Main.
use super::*;
use coven_meta::copy::Bumbleina;
use coven_meta::reunion::{self as r, GIFT};
use coven_meta::Save;

pub fn draw(me: &Bumbleina, save: &mut Save, store: &crate::store::Store, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    if save.reunion.seen() {
        store.write(save);
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading(r::HEADING, k.p(195.0, 74.0), 30.0 * m, 0.5);

    arch(jw, k.r(90.0, 98.0, 210.0, 260.0), m);
    bee.draw_waving(k.p(195.0, 350.0), 236.0 * m, now, true, now % 6.0 - 1.0); // waves hello every 6 s
    twinkle(jw, k.p(90.0, 152.0), 28.0 * m, now, 0.0);
    twinkle(jw, k.p(300.0, 258.0), 20.0 * m, now, 1.0);

    let (line, trinket) = save.reunion.entry();
    let lines = journal::wrap(SCRIPT, &me.fill(line), 16.0 * m, 316.0 * m);
    sv(k.r(18.0, 372.0, 354.0, 56.0 + 24.0 * lines.len() as f32), 18.0 * m, m);
    jw.draw(5, k.p(42.0, 396.0), 5.5 * m, now, 5400, Pose::default());
    text_a(BODY, &me.fill(r::FROM), x(56.0), y(401.0), 13.0 * m, LBL, 0.0);
    for (i, l) in lines.iter().enumerate() {
        text_a(SCRIPT, l, x(36.0), y(429.0 + 24.0 * i as f32), 16.0 * m, BLUSH, 0.0);
    }

    let top = 440.0 + 24.0 * lines.len() as f32;
    let paid = if save.rewards.return_due { r::GIFT_WAITS } else { r::GIFT_PAID };
    for (i, (big, label, small)) in [(format!("+{GIFT}"), r::GIFT_LABEL, paid), ("1".into(), "trinket", trinket)].into_iter().enumerate() {
        let rc = k.r(18.0 + 183.0 * i as f32, top, 171.0, 124.0);
        sv(rc, 16.0 * m, m);
        let at = vec2(rc.center().x, y(top + 28.0));
        if i == 0 {
            icons::sigil_icon(jw, Icon::Gift, at, 32.0 * m);
        } else {
            jw.draw(0, at, 11.0 * m, now, 5411, Pose::default());
        }
        text_in(DECO, &big, rc.center().x, y(top + 65.0), 18.0 * m, CREAM);
        text_in(BODY, label, rc.center().x, y(top + 90.0), 13.0 * m, LBL);
        text_in(BODY, small, rc.center().x, y(top + 108.0), 11.0 * m, fade(LBL, 0.7));
    }

    let go = k.r(18.0, 730.0, 354.0, 58.0);
    pill_button(go, r::GO, true, m, now);
    tapped(go).then_some(Event::Garden)
}

/// The comic mess: a cloud-bunny napping on pot `mess`'s rim on Main (pot centres as in `draw_main`). Drawn, not art.
pub fn bunny(mess: Option<usize>) {
    let Some(i) = mess.filter(|&i| i < 4) else { return };
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let c = k.p(50.0 + i as f32 * 96.67, 450.0 + (t * 1.6).sin() * 0.8); // slow sleepy breathing
    let p = |dx: f32, dy: f32| vec2(c.x + dx * m, c.y + dy * m);
    let (fluff, pink, ink) = (hex(0xfbf8ff), hex(0xf6b8d2), hex(0x3b2a5c));
    for (dx, dy, w, h) in [(-5.0, -24.0, 4.5, 11.0), (5.0, -24.0, 4.5, 11.0)] {
        draw_ellipse(p(dx, dy).x, p(dx, dy).y, w * m, h * m, dx * 2.0, fluff);
        draw_ellipse(p(dx, dy + 1.0).x, p(dx, dy + 1.0).y, w * 0.45 * m, h * 0.65 * m, dx * 2.0, pink);
    }
    for (dx, dy, r) in [(-12.0, 2.0, 9.0), (12.0, 2.0, 9.0), (-6.0, -6.0, 10.0), (6.0, -6.0, 10.0), (0.0, 0.0, 12.0)] {
        draw_circle(p(dx, dy).x, p(dx, dy).y, r * m, fluff);
    }
    for dx in [-5.0, 5.0] {
        draw_line(p(dx - 2.5, -4.0).x, p(0.0, -4.0).y, p(dx + 2.5, -4.0).x, p(0.0, -4.0).y, 1.4 * m, ink); // shut eyes
        draw_circle(p(dx * 1.6, 0.0).x, p(0.0, 0.0).y, 2.2 * m, fade(pink, 0.8));
    }
    text_a(BODY, "z", p(16.0, -18.0).x, p(0.0, -18.0 - (t * 0.8).fract() * 6.0).y, 11.0 * m, fade(LBL, jewel::loop_env((t * 0.8).fract())), 0.0);
}
