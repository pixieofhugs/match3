//! "FocusRun": the spell circle. A shell until #5 runs the session: no star is lit, the timer
//! shows the picked length and nothing is paid. Pause is inert; End early and peek route.
use super::*;

pub fn draw(focus_min: u32, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    text_a(BODY, &format!("focus · {focus_min} min"), k.p(16.0, 0.0).x, k.p(0.0, 41.0).y, 13.0 * m, LBL, 0.0);
    let pill = k.r(196.0, 21.0, 176.0, 32.0);
    sv(pill, 16.0 * m, m);
    moon(vec2(pill.x + 18.0 * m, pill.center().y), 6.0 * m);
    text_a(BODY, "Play opens on the break", pill.x + 28.0 * m, pill.center().y + 4.5 * m, 13.0 * m, SV, 0.0);
    text_in(BODY, "T H E   M A G I C   I S", k.p(195.0, 0.0).x, k.p(0.0, 77.0).y, 11.0 * m, LBL);
    let stage = "a tiny spark";
    jw.glow(k.p(195.0, 96.0), 70.0 * m, Color::new(0.95, 0.83, 0.42, 0.25));
    text_in(DECO, stage, k.p(195.0, 0.0).x, k.p(0.0, 105.0).y, 24.0 * m, CREAM);

    // the circle: rings, 25 star nodes in {25/7} order (none lit), the six gems, the mana orb
    let c = k.p(195.0, 296.0);
    jw.glow(c, 250.0 * m, Color::new(0.95, 0.83, 0.42, 0.06));
    draw_circle_lines(c.x, c.y, 162.0 * m, 1.5 * m, fade(SV, 0.55));
    dotted(&circle_pts(c, 157.0 * m, 160), 7.0 * m, 1.0 * m, fade(SV, 0.5));
    draw_circle_lines(c.x, c.y, 150.0 * m, 10.0 * m, fade(SV, 0.12));
    for i in 0..25 {
        let a = (i * 7 % 25) as f32 / 25.0 * TAU - TAU / 4.0;
        let p = c + Vec2::from_angle(a) * 150.0 * m;
        draw_circle(p.x, p.y, 2.5 * m, hex(0x6b5fa8));
    }
    for i in 0..6 {
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        jw.draw(i as u8, c + Vec2::from_angle(a) * 166.0 * m, 9.0 * m, now, 4700 + i, Pose { alpha: 0.3, ..Default::default() });
    }
    jw.glow(c, 90.0 * m, Color::new(1.0, 0.96, 0.78, 0.35));
    draw_circle(c.x, c.y, 84.5 * m, hex(0xa99fd6));
    draw_circle_lines(c.x, c.y, 82.0 * m, 3.0 * m, hex(0xf4f1ff));
    draw_circle(c.x, c.y, 75.5 * m, hex(0x1a1040));
    dotted(&circle_pts(c, 74.0 * m, 64), 5.0 * m, 0.6 * m, fade(SV, 0.6));
    draw_arc(c.x - 2.0 * m, c.y + 4.0 * m, 24, 52.0 * m, 215.0, 4.0 * m, 60.0, fade(WHITE, 0.55));
    text_in(DECO, &format!("{focus_min:02}:00"), c.x, c.y + 6.0 * m, 38.0 * m, WHITE);
    text_in(BODY, "+0 moves", c.x, c.y + 34.0 * m, 17.0 * m, CREAM);

    // Bumbleina channelling, and what she says
    let frame = k.r(16.0, 476.0, 96.0, 132.0);
    arch(jw, frame, m);
    bee.draw(k.p(64.0, 604.0), 120.0 * m, now, false);
    let say = "ready when you are!";
    let bubble = k.r(124.0, 522.0, 250.0, 46.0);
    sv(bubble, 16.0 * m, m);
    text_a(SCRIPT, say, bubble.x + 14.0 * m, bubble.y + 30.0 * m, 15.0 * m, BLUSH, 0.0);

    let (pause, end) = (k.r(16.0, 618.0, 172.0, 48.0), k.r(202.0, 618.0, 172.0, 48.0));
    pill_button(pause, "Pause", false, m, now);
    dim(pause, m);
    pill_button(end, "End early", false, m, now);
    if tapped(end) {
        ev = Some(Event::EndEarly);
    }
    let (head, tail) = ("every star you've lit is yours to keep · ", "peek at the garden");
    let (hw, tw) = (text_w(BODY, head, 13.0 * m), text_w(BODY, tail, 13.0 * m));
    let x0 = k.p(195.0, 0.0).x - (hw + tw) / 2.0;
    let y = k.p(0.0, 690.0).y;
    text_a(BODY, head, x0, y, 13.0 * m, LBL, 0.0);
    if tapped(link(tail, x0 + hw, y, 13.0 * m, m, 0.0)) {
        ev = Some(Event::Back);
    }
    ev
}
