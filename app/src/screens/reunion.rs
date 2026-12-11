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
    let _ = x;
    // her mirror in the middle, her cloud above it saying hello, her diary below
    super::focus_run::mirror(jw, bee, &k, now, k.r(125.0, 112.0, 140.0, 232.0));
    let say = k.r(105.0, 20.0, 180.0, 72.0);
    cloud(&k, say, &[&r::HEADING.to_lowercase()], say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 170.0)), now);
    twinkle(jw, k.p(300.0, 300.0), 18.0 * m, now, 1.0);

    // her diary page: cream paper, ink in her hand, a star sticker at its corner
    let (line, trinket) = save.reunion.entry();
    let lines = journal::wrap(SCRIPT, &me.fill(line), 15.0 * m, 280.0 * m);
    let page = k.r(40.0, 364.0, 310.0, 52.0 + 22.0 * lines.len() as f32);
    rrect_fill(Rect::new(page.x + 3.0 * m, page.y + 5.0 * m, page.w, page.h), 10.0 * m, |_| Color::new(0.05, 0.02, 0.12, 0.5));
    rrect_fill(page, 10.0 * m, |t| mix(hex(0xfffaf0), hex(0xf6e8f4), t));
    for i in 0..lines.len() {
        let ly = page.y + 52.0 * m + 22.0 * i as f32 * m;
        draw_line(page.x + 14.0 * m, ly + 5.0 * m, page.right() - 14.0 * m, ly + 5.0 * m, 0.8 * m, Color::new(0.75, 0.6, 0.85, 0.35)); // ruled lines
    }
    text_a(BODY, &me.fill(r::FROM), page.x + 16.0 * m, page.y + 24.0 * m, 12.0 * m, hex(0x9a6fb0), 0.0);
    for (i, l) in lines.iter().enumerate() {
        text_a(SCRIPT, l, page.x + 16.0 * m, page.y + 52.0 * m + 22.0 * i as f32 * m, 15.0 * m, hex(0x7a2e62), 0.0);
    }
    let st = vec2(page.right() - 8.0 * m, page.y + 6.0 * m);
    jw.glow(st, 22.0 * m, fade(GOLD, 0.5));
    jewel::sparkle(st, 13.0 * m, 0.3, hex(0xffe39a));

    // what she kept for you hangs from a garland
    let gy = (page.bottom() - k.p(0.0, 0.0).y) / m + 30.0; // mockup px under the page
    let gp = crate::garland(k.p(60.0, gy), k.p(330.0, gy), m);
    let paid = if save.rewards.return_due { r::GIFT_WAITS } else { r::GIFT_PAID };
    for (i, (u, big, small)) in [(0.22, format!("+{GIFT} moves"), paid), (0.78, trinket.to_string(), "a trinket")].into_iter().enumerate() {
        let hook = gp(u);
        let cc = hook + vec2((now * 1.3 + i as f32).sin() * 2.0 * m, 50.0 * m);
        draw_line(hook.x, hook.y, cc.x, cc.y - 26.0 * m, 1.5 * m, fade(SV, 0.8));
        jw.glow(cc, 40.0 * m, fade(if i == 0 { GOLD } else { ROSE }, 0.35));
        draw_circle(cc.x, cc.y, 25.0 * m, FRAME);
        draw_circle_lines(cc.x, cc.y, 25.0 * m, 2.0 * m, SV);
        if i == 0 {
            icons::sigil_icon(jw, Icon::Gift, cc, 34.0 * m);
        } else {
            jw.draw(0, cc, 12.0 * m, now, 5411, Pose::default());
        }
        text_in(DECO, &big, cc.x, cc.y + 46.0 * m, 13.0 * m, CREAM);
        text_in(BODY, small, cc.x, cc.y + 64.0 * m, 11.0 * m, fade(LBL, 0.75));
    }

    let go = k.r(36.0, gy + 156.0, 318.0, 62.0);
    jw.glow(go.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    crate::ribbon_btn(go, r::GO, m, now);
    let _ = y;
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
    text_a(BODY, "z", p(16.0, -18.0).x, p(0.0, -18.0 - (t * 0.8).fract() * 6.0).y, 11.0 * m, fade(LBL, 1.0 - (t * 0.8).fract()), 0.0);
}
