//! Design prototype for #447 (branch design-par): lucky moments. Her heart gift is one parcel that always looks the same
//! (Molly: surprise on open); it opens to one charm, two, something rare, or the 1% jackpot she made you. Plus the
//! odds sheet behind a "?" on the heart, and a perfect dish in the Kitchen.
//! SIGILS_SCREEN=feed SIGILS_LUCK=parcel|one|two|rare|jackpot|odds; SIGILS_SCREEN=kitchen SIGILS_LUCK=perfect.
use super::*;
use super::place::ease;

const GOLD: Color = Color::new(1.0, 0.82, 0.4, 1.0);

pub(crate) fn state() -> Option<String> {
    std::env::var("SIGILS_LUCK").ok().filter(|v| !v.is_empty())
}

/// Her thought while the moment shows.
pub(crate) fn said() -> Option<Vec<String>> {
    let s = match state()?.as_str() {
        "parcel" => "I made you|something!",
        "one" => "for your|next level!",
        "two" => "two! I got|carried away",
        "rare" => "ooh, a|shiny one!",
        "jackpot" => "I sewed this|just for you!!",
        _ => return None,
    };
    Some(s.split('|').map(str::to_string).collect())
}

thread_local! {
    /// pancakes, the perfect glow, its sparkles, her parcel (a placeholder pick from design/art/luck/gift-picks.jpg)
    static ART: std::cell::OnceCell<[Texture2D; 4]> = const { std::cell::OnceCell::new() };
}
fn art(i: usize) -> Texture2D {
    ART.with(|a| a.get_or_init(|| [
        include_bytes!("../../art/kitchen/pancakes.png").as_slice(),
        include_bytes!("../../art/kitchen/perfect-glow.png").as_slice(),
        include_bytes!("../../art/kitchen/perfect-sparkles.png").as_slice(),
        include_bytes!("../../art/luck/gift-pink.png").as_slice(),
    ].map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png))))[i].clone())
}
fn pic(t: &Texture2D, c: Vec2, w: f32, tint: Color) {
    let h = w * t.height() / t.width();
    draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}


/// Light bursting out of the opened parcel: a ring and `n` sparkles; gold rays for a rare one.
fn burst(jw: &Jewels, c: Vec2, col: Color, rays: bool, m: f32, now: f32) {
    jw.glow(c, 130.0 * m, fade(col, 0.35));
    if rays {
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU + now * 0.25;
            let (p, q) = (c + Vec2::from_angle(a) * 50.0 * m, c + Vec2::from_angle(a) * 150.0 * m);
            draw_triangle(p, q + Vec2::from_angle(a + 1.57) * 10.0 * m, q - Vec2::from_angle(a + 1.57) * 10.0 * m, fade(col, 0.16));
        }
    }
    draw_circle_lines(c.x, c.y, 70.0 * m, 1.6 * m, fade(col, 0.6));
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU + now * 0.5;
        jewel::sparkle(c + Vec2::from_angle(a) * (88.0 + 6.0 * (now * 2.0 + i as f32).sin()) * m, 5.0 * m, now * 40.0, if i % 3 == 0 { col } else { WHITE });
    }
}


/// The odds: four lockets hanging from a garland, each with its chance under it, drawn in the house light style.
fn odds(jw: &Jewels, k: &Mock, m: f32, now: f32) {
    text(Style::Heading.px(22.0 * m).tint(WHITE), "what's in her gifts", k.p(195.0, 384.0), 0.5);
    let gp = garland(k.p(30.0, 420.0), k.p(360.0, 420.0), 22.0 * m, 18, 3, m);
    let rows: [(&str, &str, usize); 4] = [("70%", "one charm", Gem::SKY), ("22%", "two charms", Gem::SKY), ("7%", "rare", Gem::SUN), ("1%", "handmade", Gem::ROSE)];
    for (i, (p, what, gem)) in rows.iter().enumerate() {
        let hook = gp(0.13 + i as f32 * 0.247);
        let c = hook + vec2(0.0, 52.0 * m);
        draw_line(hook.x, hook.y, c.x, c.y - 28.0 * m, 1.2 * m, fade(SILVER, 0.8));
        Locket::new(c, 28.0 * m, *gem).ring(i >= 2).lit(i == 3).draw(jw, &|c| match i {
            0 => icon::draw(Icon::Sparkle, c, 22.0 * m, WHITE),
            1 => {
                icon::draw(Icon::Sparkle, c - vec2(7.0 * m, 4.0 * m), 17.0 * m, WHITE);
                icon::draw(Icon::Sparkle, c + vec2(8.0 * m, 6.0 * m), 14.0 * m, WHITE);
            }
            2 => icon::draw(Icon::Sparkle, c, 24.0 * m, GOLD),
            _ => super::feed::heart(c, 12.0 * m * (1.0 + 0.06 * (now * 2.5).sin()), WHITE),
        });
        text(Style::Heading.px(20.0 * m).tint(if i == 2 { GOLD } else if i == 3 { PINK } else { WHITE }), p, c + vec2(0.0, 52.0 * m), 0.5);
        text(Style::Caption.px(12.0 * m).fit(what, 84.0 * m).tint(LABEL), what, c + vec2(0.0, 72.0 * m), 0.5);
    }
    text(Style::Caption.px(13.0 * m).tint(SILVER_PALE), "something handmade comes within 60 gifts", k.p(195.0, 640.0), 0.5);
}

/// The Feed screen's overlay for the gift moments.
pub(crate) fn feed(jw: &Jewels) {
    let Some(st) = state() else { return };
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // the "?" beside the heart's gift: the odds, always one tap away
    let q = k.p(368.0, 410.0);
    draw_circle(q.x, q.y, 10.0 * m, OUTLINE);
    draw_circle(q.x, q.y, 8.5 * m, PARCHMENT);
    text(Style::Label.px(12.0 * m).tint(PLUM), "?", q + vec2(0.0, 4.5 * m), 0.5);
    // the moment dims the table under it
    let veil = k.r(0.0, 318.0, 390.0, 530.0);
    draw_rectangle(veil.x, veil.y, veil.w, veil.h, fade(Color::new(0.06, 0.04, 0.14, 1.0), if st == "jackpot" { 0.96 } else { 0.93 }));
    let c = k.p(195.0, 500.0);
    match st.as_str() {
        "parcel" => {
            jw.glow(c, 70.0 * m, fade(PINK, 0.35 + 0.1 * (now * 2.0).sin()));
            let wob = (now * 6.0).sin() * (((now * 0.8).fract() < 0.3) as i32 as f32);
            let t = art(3);
            let w = 130.0 * m;
            let h = w * t.height() / t.width();
            draw_texture_ex(&t, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: wob * 0.06, ..Default::default() });
            // a ghost tap on it
            let u = (now % 2.0) / 2.0;
            draw_circle_lines(c.x + 34.0 * m, c.y + 44.0 * m, (8.0 + 18.0 * u) * m, 2.0 * m, fade(WHITE, 0.7 * (1.0 - u)));
            draw_circle(c.x + 34.0 * m, c.y + 44.0 * m, 7.0 * m, fade(WHITE, 0.55));
        }
        "one" | "two" | "rare" => {
            let rare = st == "rare";
            burst(jw, c, if rare { GOLD } else { PINK }, rare, m, now);
            let items: &[(usize, f32)] = match st.as_str() { "one" => &[(0, 195.0)], "two" => &[(2, 140.0), (4, 250.0)], _ => &[(5, 195.0)] };
            for (j, &(item, x)) in items.iter().enumerate() {
                if rare {
                    jw.glow(k.p(x, 500.0), 60.0 * m, fade(GOLD, 0.6));
                }
                Charm::item(item, k.p(x, 430.0), 38.0 * m).phase(j as f32 * 1.3).draw(jw);
            }
            if rare {
                let rb = k.r(150.0, 378.0, 90.0, 26.0);
                rrect_fill(rb, 13.0 * m, |_| GOLD);
                text(Style::Speech.px(15.0 * m).tint(PLUM), "rare!", k.p(195.0, 397.0), 0.5);
            }
            text(Style::Caption.px(13.0 * m).tint(SILVER_PALE), "into your satchel", k.p(195.0, 632.0), 0.5);
        }
        "jackpot" => {
            // starlight: the table goes night-dark and fills with slow stars; the card she made rises
            for i in 0..40 {
                let p = k.p(10.0 + jewel::hash(700, i) * 370.0, 340.0 + jewel::hash(701, i) * 500.0);
                let tw = 0.5 + 0.5 * (now * 1.7 + i as f32).sin();
                draw_circle(p.x, p.y, (0.8 + 1.2 * tw) * m, fade(WHITE, 0.3 + 0.6 * tw));
            }
            burst(jw, c, PINK, true, m, now);
            // the new outfit she sewed, on a hanger drawn in light, floating in the starlight (no card)
            use crate::ui::light::{arc, light};
            let hk = k.p(195.0, 408.0);
            let mut hook = vec![hk + vec2(0.0, 14.0 * m), hk];
            hook.extend(arc(hk + vec2(5.0 * m, 0.0), 5.0 * m, 5.0 * m, std::f32::consts::PI, TAU, 8));
            light(&hook, 1.0, SILVER, 0.95, m);
            light(&[k.p(155.0, 440.0), hk + vec2(0.0, 14.0 * m), k.p(235.0, 440.0)], 1.0, SILVER, 0.95, m);
            jw.glow(k.p(195.0, 500.0), 110.0 * m, fade(PINK, 0.3));
            // shortcut: an existing outfit sprite stands in for the new one she sews (to be drawn)
            chibi::draw(chibi::Art::Neutral, chibi::Act::Create, k.r(130.0, 410.0, 130.0, 170.0));
            text(Style::Heading.px(20.0 * m).tint(WHITE), "an outfit she sewed you", k.p(195.0, 610.0), 0.5);
            text(Style::Label.px(13.0 * m).tint(OK_GREEN), "it's in the wardrobe \u{2728}", k.p(195.0, 634.0), 0.5);
        }
        "odds" => odds(jw, &k, m, now),
        _ => {}
    }
}

/// The Kitchen's overlay for a perfect dish: it rises out of the pot in a gold glow.
pub(crate) fn kitchen(jw: &Jewels) {
    if state().as_deref() != Some("perfect") {
        return;
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let c = k.p(195.0, 300.0);
    pic(&art(1), c, 260.0 * m, WHITE);
    burst(jw, c, GOLD, true, m, now);
    pic(&art(0), c + vec2(0.0, (now * 1.8).sin() * 3.0 * m), 130.0 * m, WHITE);
    pic(&art(2), c - vec2(0.0, 10.0 * m), 170.0 * m, fade(WHITE, 0.8 + 0.2 * (now * 3.0).sin()));
    let rb = k.r(140.0, 196.0, 110.0, 30.0);
    rrect_fill(Rect::new(rb.x - 2.0 * m, rb.y - 2.0 * m, rb.w + 4.0 * m, rb.h + 4.0 * m), 15.0 * m, |_| OUTLINE);
    rrect_fill(rb, 14.0 * m, |_| GOLD);
    text(Style::Speech.px(17.0 * m).tint(PLUM), "perfect!", k.p(195.0, 217.0), 0.5);
    let _ = ease(0.0);
}
