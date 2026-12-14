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
        "jackpot" => "I knitted this|just for you!!",
        _ => return None,
    };
    Some(s.split('|').map(str::to_string).collect())
}

thread_local! {
    /// pancakes, the perfect glow, its sparkles
    static ART: std::cell::OnceCell<[Texture2D; 3]> = const { std::cell::OnceCell::new() };
}
fn art(i: usize) -> Texture2D {
    ART.with(|a| a.get_or_init(|| [
        include_bytes!("../../art/kitchen/pancakes.png").as_slice(),
        include_bytes!("../../art/kitchen/perfect-glow.png").as_slice(),
        include_bytes!("../../art/kitchen/perfect-sparkles.png").as_slice(),
    ].map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png))))[i].clone())
}
fn pic(t: &Texture2D, c: Vec2, w: f32, tint: Color) {
    let h = w * t.height() / t.width();
    draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}

/// Her parcel: cream paper, a pink ribbon and bow. Every gift looks like this until it opens.
fn parcel(c: Vec2, s: f32, tilt: f32) {
    let m = s / 52.0;
    let b = Rect::new(c.x - 26.0 * m, c.y - 22.0 * m, 52.0 * m, 44.0 * m);
    let lid = Rect::new(b.x - 3.0 * m, b.y - 2.0 * m, b.w + 6.0 * m, 12.0 * m);
    let off = vec2(tilt * 10.0 * m, 0.0);
    rrect_fill(Rect::new(b.x - 2.0 * m, b.y - 2.0 * m, b.w + 4.0 * m, b.h + 4.0 * m), 7.0 * m, |_| OUTLINE);
    rrect_fill(b, 6.0 * m, |_| CREAM_PALE);
    rrect_fill(Rect::new(lid.x + off.x, lid.y, lid.w, lid.h), 4.0 * m, |_| mix(CREAM_PALE, PINK, 0.15));
    draw_rectangle(c.x - 5.0 * m, b.y, 10.0 * m, b.h, PINK);
    draw_rectangle(b.x, c.y - 2.0 * m, b.w, 10.0 * m, PINK);
    for dx in [-10.0, 10.0] {
        draw_circle(c.x + dx * m + off.x, b.y - 6.0 * m, 9.0 * m, PINK);
        draw_circle(c.x + dx * m + off.x, b.y - 6.0 * m, 4.0 * m, mix(PINK, WHITE, 0.4));
    }
    draw_circle(c.x + off.x, b.y - 4.0 * m, 4.5 * m, mix(PINK, BLACK, 0.1));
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

/// A knitted scarf, code-drawn: a striped band in a soft S with fringe at both ends.
fn scarf(c: Vec2, m: f32, now: f32) {
    let cols = [Color::new(0.98, 0.72, 0.82, 1.0), Color::new(0.80, 0.72, 0.98, 1.0), CREAM_PALE];
    let path: Vec<Vec2> = (0..=24).map(|i| {
        let u = i as f32 / 24.0;
        c + vec2((u - 0.5) * 196.0, (u * TAU).sin() * 20.0 + (now * 1.5 + u * 3.0).sin() * 2.0) * m
    }).collect();
    for (i, w) in path.windows(2).enumerate() {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 36.0 * m, OUTLINE);
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 32.0 * m, cols[(i / 3) % 3]);
        // little knit stitches across each stripe
        let d = (w[1] - w[0]).normalize_or_zero().perp() * 8.0 * m;
        let mid = (w[0] + w[1]) / 2.0;
        draw_line(mid.x - d.x, mid.y - d.y, mid.x + d.x, mid.y + d.y, 1.0 * m, fade(WHITE, 0.45));
    }
    for (end, dir) in [(path[0], -1.0f32), (path[24], 1.0)] {
        for j in 0..6 {
            let y = end.y - 13.0 * m + j as f32 * 5.0 * m;
            draw_line(end.x, y, end.x + dir * 10.0 * m, y + 3.0 * m, 1.6 * m, cols[0]);
        }
    }
}

/// The odds sheet, a parchment card over the sheet.
fn odds(jw: &Jewels, k: &Mock, m: f32, now: f32) {
    let card = k.r(22.0, 300.0, 346.0, 380.0);
    rrect_fill(Rect::new(card.x - 2.5 * m, card.y - 2.5 * m, card.w + 5.0 * m, card.h + 5.0 * m), 20.0 * m, |_| OUTLINE);
    rrect_fill(card, 18.0 * m, |u| mix(PARCHMENT, SIGN_FOOT, u * 0.6));
    outline(&rrect_points(card, 18.0 * m), 1.6 * m, COIN_GOLD);
    text(Style::Speech.px(20.0 * m).tint(PLUM), "what's in her gifts", k.p(195.0, 340.0), 0.5);
    let rows: [(&str, &str); 4] = [("70%", "one charm"), ("22%", "two charms"), ("7%", "something rare"), ("1%", "something she made you")];
    for (i, (p, what)) in rows.iter().enumerate() {
        let y = 392.0 + i as f32 * 56.0;
        let c = k.p(66.0, y);
        match i {
            0 | 1 => {
                for j in 0..=i {
                    let q = c + vec2(j as f32 * 12.0 - i as f32 * 6.0, 0.0) * m;
                    draw_circle(q.x, q.y, 13.0 * m, OUTLINE);
                    draw_circle(q.x, q.y, 11.0 * m, SILVER_PALE);
                    icon::draw(Icon::Sparkle, q, 11.0 * m, GEMS[Gem::SKY]);
                }
            }
            2 => {
                jw.glow(c, 22.0 * m, fade(GOLD, 0.5));
                draw_circle(c.x, c.y, 13.0 * m, OUTLINE);
                draw_circle(c.x, c.y, 11.0 * m, GOLD);
                icon::draw(Icon::Sparkle, c, 11.0 * m, WHITE);
            }
            _ => {
                jw.glow(c, 22.0 * m, fade(PINK, 0.5 + 0.1 * (now * 2.0).sin()));
                super::feed::heart(c, 11.0 * m, PINK);
            }
        }
        text(Style::Label.px(16.0 * m).tint(PLUM), p, k.p(98.0, y + 5.0), 0.0);
        text(Style::Label.px(14.0 * m).tint(TAG_INK), what, k.p(146.0, y + 5.0), 0.0);
    }
    text(Style::Caption.px(12.0 * m).tint(TAG_INK), "something she made comes at least", k.p(195.0, 628.0), 0.5);
    text(Style::Caption.px(12.0 * m).tint(TAG_INK), "once every 60 gifts \u{2728}", k.p(195.0, 646.0), 0.5);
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
            parcel(c, 92.0 * m, wob * 0.3);
            // a ghost tap on it
            let u = (now % 2.0) / 2.0;
            draw_circle_lines(c.x + 22.0 * m, c.y + 18.0 * m, (8.0 + 18.0 * u) * m, 2.0 * m, fade(WHITE, 0.7 * (1.0 - u)));
            draw_circle(c.x + 22.0 * m, c.y + 18.0 * m, 7.0 * m, fade(WHITE, 0.55));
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
            let card = k.r(50.0, 400.0, 290.0, 210.0);
            rrect_fill(card, 20.0 * m, |_| CREAM_PALE);
            outline(&rrect_points(card, 20.0 * m), 2.4 * m, COIN_GOLD);
            text(Style::Speech.px(14.0 * m).tint(PINK), "made with love", k.p(195.0, 426.0), 0.5);
            scarf(k.p(195.0, 505.0), m, now);
            text(Style::Label.px(15.0 * m).tint(TAG_INK), "a scarf she knitted you", k.p(195.0, 584.0), 0.5);
            text(Style::Caption.px(13.0 * m).tint(OK_GREEN), "wear it in the wardrobe \u{2728}", k.p(195.0, 646.0), 0.5);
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
