//! "StarterGift": the 60-move gift after Create. The bank already holds it from a fresh save
//! (`Save::new`), so this screen only shows it; Defend the garden opens the first level.
use super::*;
use coven_meta::STARTER_GIFT;

pub fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    rays(k.p(195.0, 360.0), 30.0 * m, 330.0 * m, now);
    ribbon(k.r(60.0, 44.0, 270.0, 46.0), "a gift for you", 19.0 * m, m);
    text_in(SCRIPT, "the invaders are at the garden gate! I saved up", x(195.0), y(124.0), 16.0 * m, BLUSH);
    text_in(SCRIPT, "some magic so you can help right away.", x(195.0), y(149.0), 16.0 * m, BLUSH);

    // the medallion: a silver rim (as on the Play compact), the six gems in a ring, the gift in the middle
    let (c, r) = (k.p(195.0, 298.0), 105.0 * m);
    jw.glow(c, r * 1.6, Color::new(0.75, 0.67, 1.0, 0.5));
    draw_circle(c.x, c.y + 7.0 * m, r, hex(0x5c4f94));
    draw_circle(c.x, c.y, r + 4.5 * m, fade(SV, 0.6));
    draw_circle(c.x, c.y, r + 3.0 * m, FRAME);
    let stops = [hex(0xf4f1ff), hex(0xa99fd6), WHITE, hex(0xb9b0e0), hex(0xf4f1ff)];
    let n = 64;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let s = t * 4.0;
        let a0 = TAU * t + TAU / 12.0 - TAU / 4.0;
        draw_triangle(c, c + Vec2::from_angle(a0) * r, c + Vec2::from_angle(a0 + TAU / n as f32 * 1.1) * r, mix(stops[s as usize], stops[s as usize + 1], s.fract()));
    }
    let ir = r - 11.0 * m;
    draw_circle(c.x, c.y, ir, hex(0x1a1040));
    jw.glow(c + vec2(-0.2, -0.4) * ir, ir * 1.1, Color::new(0.235, 0.157, 0.5, 0.9));
    dotted(&circle_pts(c, ir, 72), 4.0 * m, 0.75 * m, fade(SV, 0.7));
    for i in 0..6 {
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        jw.draw(i as u8, c + Vec2::from_angle(a) * 76.0 * m, 9.5 * m, now, 5600 + i, Pose::default());
    }
    moon(c - vec2(0.0, 36.0 * m), 10.0 * m);
    jw.glow(c, 50.0 * m, Color::new(0.95, 0.83, 0.42, 0.35));
    text_in(DECO, &STARTER_GIFT.to_string(), c.x, c.y + 18.0 * m, 52.0 * m, CREAM);
    text_in(BODY, "moves", c.x, c.y + 46.0 * m, 17.0 * m, SV);
    twinkle(jw, k.p(75.0, 313.0), 26.0 * m, now, 0.0);
    twinkle(jw, k.p(325.0, 389.0), 18.0 * m, now, 0.8);
    twinkle(jw, k.p(300.0, 236.0), 12.0 * m, now, 1.5);

    let cy = y(440.0);
    draw_line(x(85.0), cy, x(305.0), cy, 1.5 * m, fade(SV, 0.6));
    for (i, &g) in GEMS.iter().enumerate() {
        let px = x(92.0 + i as f32 * 41.2);
        jw.glow(vec2(px, cy), 14.0 * m, fade(g, 0.7));
        draw_circle(px, cy, 7.5 * m, g);
        draw_circle_lines(px, cy, 7.5 * m, 1.0 * m, fade(WHITE, 0.7));
    }
    text_in(BODY, "more moves come from focusing. 1 minute of", x(195.0), y(476.0), 13.0 * m, LBL);
    text_in(BODY, "focus = 1 move.", x(195.0), y(492.0), 13.0 * m, LBL);

    let go = k.r(20.0, 756.0, 350.0, 60.0);
    pill_button(go, "Defend the garden", true, m, now);
    tapped(go).then_some(Event::OpenLevel)
}
