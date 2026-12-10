//! "Journal": today's question, the answer box and earlier pages. Questions are #13, so there is no
//! question, the box is empty and Answer is inert; back and skip go to the garden.
use super::*;
use coven_meta::copy::Bumbleina;

pub fn draw(me: &Bumbleina, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let mut ev = header(&k, "Journal").then_some(Event::Back);

    sv(k.r(16.0, 78.0, 358.0, 296.0), 22.0 * m, m);
    twinkle(jw, k.p(374.0, 78.0), 24.0 * m, now, 0.0);
    let spine = k.r(22.0, 88.0, 10.0, 276.0);
    rrect_fill(spine, 5.0 * m, |_| hex(0xd9d2f5));
    draw_rectangle(spine.center().x - 1.5 * m, spine.y + 5.0 * m, 3.0 * m, spine.h - 10.0 * m, WHITE);
    jw.draw(5, k.p(54.0, 102.0), 5.5 * m, now, 5300, Pose::default());
    text_a(BODY, &me.fill("today {name} asks"), x(68.0), y(107.0), 13.0 * m, LBL, 0.0);
    text_a(SCRIPT, "questions come soon.", x(46.0), y(144.0), 20.0 * m, BLUSH, 0.0);
    text_a(SCRIPT, "until then, the pages wait", x(46.0), y(172.0), 20.0 * m, BLUSH, 0.0);
    text_a(BODY, "your answer", x(48.0), y(201.0), 13.0 * m, LBL, 0.0);
    let field = k.r(46.0, 214.0, 310.0, 78.0);
    rrect_fill(field, 12.0 * m, |_| Color::new(0.043, 0.027, 0.125, 0.8));
    outline(&rrect_points(field, 12.0 * m), 1.5 * m, fade(SV, 0.5));
    let answer = k.r(48.0, 310.0, 262.0, 46.0);
    pill_button(answer, "Answer · +1 seed", true, m * 0.85, now);
    dim(answer, m);
    if tapped(link("skip", x(326.0), y(338.0), 15.0 * m, m, 0.0)) {
        ev = Some(Event::Back);
    }

    let (cx, dy) = (x(195.0), y(398.0));
    let lw = text_w(DECO, "earlier pages", 14.0 * m);
    text_in(DECO, "earlier pages", cx, dy + 5.0 * m, 14.0 * m, LBL);
    draw_line(x(16.0), dy, cx - lw / 2.0 - 10.0 * m, dy, 1.0 * m, fade(SV, 0.5));
    draw_line(cx + lw / 2.0 + 10.0 * m, dy, x(374.0), dy, 1.0 * m, fade(SV, 0.5));
    text_in(BODY, "no pages yet", cx, y(440.0), 13.0 * m, fade(LBL, 0.7));
    ev
}
