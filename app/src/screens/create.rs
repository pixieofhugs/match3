//! "Create": first run. Name, pronouns, title and outfit. The full flow (typing a name, custom pronouns,
//! saving) is #8; here the choices change this session's Bumbleina and her preview, and Meet goes on to the gift.
use super::*;
use coven_meta::copy::{Bumbleina, Pronouns, Title};

pub fn draw(me: &mut Bumbleina, jw: &Jewels, bee: &mut bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;

    // step 1 of 3: full moon, half, new
    let my = y(22.0);
    for (i, lit) in [1.0, 0.5, 0.0].into_iter().enumerate() {
        let c = vec2(x(139.0 + 56.0 * i as f32), my);
        if lit == 1.0 {
            jw.glow(c, 14.0 * m, fade(LAVENDER, 0.8));
            draw_circle(c.x, c.y, 7.0 * m, TITLE);
        } else if lit == 0.5 {
            draw_rectangle(c.x - 6.0 * m, c.y - 4.0 * m, 6.0 * m, 8.0 * m, TITLE);
            draw_circle(c.x - 2.0 * m, c.y, 5.0 * m, TITLE);
        }
        draw_circle_lines(c.x, c.y, 6.25 * m, 1.5 * m, SV);
        if i < 2 {
            draw_line(c.x + 17.0 * m, my, c.x + 39.0 * m, my, 1.5 * m, fade(SV, 0.5));
        }
    }
    heading("a star child appears", k.p(195.0, 60.0), 22.0 * m, 0.5);
    arch(jw, k.r(133.0, 78.0, 124.0, 180.0), m);
    bee.draw(k.p(195.0, 254.0), 166.0 * m, now, false);
    twinkle(jw, k.p(132.0, 110.0), 24.0 * m, now, 0.0);
    twinkle(jw, k.p(266.0, 206.0), 16.0 * m, now, 1.0);

    text_a(BODY, "their name", x(16.0), y(282.0), 13.0 * m, LBL, 0.0);
    sv(k.r(16.0, 294.0, 358.0, 48.0), 14.0 * m, m);
    text_a(SCRIPT, &me.name, x(34.0), y(328.0), 19.0 * m, WHITE, 0.0);

    // pronouns and title: segmented pills; custom pronouns need typing, so they wait for #8
    let segs: [(&str, f32, [&str; 4]); 2] = [("pronouns", 366.0, ["she", "he", "they", "custom"]), ("title", 454.0, ["Princess", "Prince", "Royal", "none"])];
    for (si, (label, ly, opts)) in segs.into_iter().enumerate() {
        text_a(BODY, label, x(16.0), y(ly), 13.0 * m, LBL, 0.0);
        sv(k.r(16.0, ly + 10.0, 358.0, 56.0), 28.0 * m, m);
        let on = if si == 0 {
            [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them()].iter().position(|p| *p == me.pronouns).unwrap_or(3)
        } else {
            [Title::Princess, Title::Prince, Title::Royal, Title::None].iter().position(|t| *t == me.title).unwrap_or(3)
        };
        for (i, opt) in opts.into_iter().enumerate() {
            let r = k.r(20.0 + i as f32 * 88.5, ly + 18.0, 84.5, 40.0);
            let locked = si == 0 && i == 3;
            tab(r, opt, i == on, m, if locked { 0.45 } else { 1.0 });
            if !locked && tapped(r) {
                if si == 0 {
                    me.pronouns = [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them()][i].clone();
                } else {
                    me.title = [Title::Princess, Title::Prince, Title::Royal, Title::None][i];
                }
            }
        }
    }

    text_a(BODY, "outfit", x(16.0), y(542.0), 13.0 * m, LBL, 0.0);
    for (i, (gem, label)) in [(0u8, "star dress"), (3, "overalls"), (4, "prince coat")].into_iter().enumerate() {
        let r = k.r(16.0 + i as f32 * 123.3, 552.0, 111.3, 70.0);
        let on = me.outfit as usize == i;
        if on {
            jw.glow(r.center(), 80.0 * m, fade(hex(0xf2d36b), 0.35));
        }
        sv(r, 16.0 * m, m);
        if on {
            outline(&rrect_points(grow(r, 4.5 * m), 20.5 * m), 1.5 * m, hex(0xf2d36b));
        }
        jw.draw(gem, vec2(r.center().x, r.y + 24.0 * m), 9.0 * m, now, 5500 + i as u32, Pose::default());
        text_in(BODY, label, r.center().x, r.y + 52.0 * m, 13.0 * m, SV);
        if tapped(r) {
            me.outfit = i as u8;
            bee.outfit = i;
        }
    }

    let meet = k.r(16.0, 766.0, 358.0, 58.0);
    pill_button(meet, &me.fill("Meet {title} {name}"), true, m, now);
    tapped(meet).then_some(Event::Meet)
}
