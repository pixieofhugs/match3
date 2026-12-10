//! "Feed": a bottom sheet over Bumbleina with harvested food and her energy pearls. Food and energy are #11,
//! so the pearls are unlit, the food slots are empty and the Feed button is inert; close goes back.
use super::*;

pub fn draw(jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;

    arch(jw, k.r(110.0, 50.0, 170.0, 320.0), m);
    bee.draw(k.p(195.0, 480.0), 390.0 * m, now, false, -1.0);
    moon(k.p(195.0, 46.0), 17.0 * m);
    note(&k, k.r(14.0, 70.0, 124.0, 62.0), -3.0, &[(SCRIPT, "nothing to eat", 16.0, BLUSH, 28.0), (SCRIPT, "yet. let's grow!", 16.0, BLUSH, 50.0)]);
    twinkle(jw, k.p(312.0, 102.0), 24.0 * m, now, 0.0);

    sheet(&k, 324.0);
    twinkle(jw, k.p(354.0, 324.0), 24.0 * m, now, 0.7);
    heading("Feed", k.p(20.0, 378.0), 24.0 * m, 0.0);
    let close = k.p(346.0, 370.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    text_a(BODY, "energy", x(20.0), y(421.0), 13.0 * m, LBL, 0.0);
    text_a(BODY, "soon · a surprise gift when full", x(370.0), y(421.0), 13.0 * m, LBL, 1.0);
    let (py, heart) = (y(441.0), x(31.0));
    draw_circle(heart - 4.5 * m, py - 2.0 * m, 5.5 * m, ROSE);
    draw_circle(heart + 4.5 * m, py - 2.0 * m, 5.5 * m, ROSE);
    draw_triangle(vec2(heart - 9.8 * m, py), vec2(heart + 9.8 * m, py), vec2(heart, py + 9.0 * m), ROSE);
    draw_line(x(52.0), py, x(370.0), py, 1.5 * m, fade(SV, 0.5));
    for i in 0..10 {
        let px = x(60.0 + i as f32 * 33.3);
        draw_circle(px, py, 9.0 * m, hex(0x2c2160));
        draw_circle_lines(px, py, 9.0 * m, 1.0 * m, fade(WHITE, 0.7));
    }

    for i in 0..3 {
        slot(k.r(18.0 + i as f32 * 122.0, 470.0, 110.0, 104.0), 16.0 * m, m, if i == 1 { "no food yet" } else { "" });
    }
    text_in(BODY, "every food gives the same energy · rarity is for the", x(195.0), y(601.0), 13.0 * m, LBL);
    text_in(BODY, "collection", x(195.0), y(617.0), 13.0 * m, LBL);

    let feed = k.r(18.0, 766.0, 354.0, 56.0);
    pill_button(feed, "Feed", true, m, now);
    dim(feed, m);
    tapped(round_hit(close, 24.0 * m)).then_some(Event::Back)
}
