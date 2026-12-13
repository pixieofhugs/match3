#![allow(clippy::too_many_arguments)] // prototype only; the spec moves the cue glyphs into ui::icon
//! Design prototype for #301 (never lands): the break spent off the phone. `SIGILS_SCREEN=breakover SIGILS_BRK=cue|rest|back|back2`.
//! cue = the break begins (after the cast): a body cue, lay me face-down. rest = the phone woke mid-break: a nightlight, no board.
//! back = break done, she picks the phone up: "what did you do?". back2 = answered; the welcome-back spell is a gift.
use super::*;

thread_local! {
    static CHIBI: [Texture2D; 3] = [
        include_bytes!("../../art/bumbleina/chibi/focus-done-girl.png").as_slice(),
        include_bytes!("../../art/bumbleina/chibi/break-over-girl.png").as_slice(),
        include_bytes!("../../art/bumbleina/chibi/reunion-girl.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

/// Bumbleina's pose `i` standing on `foot`, `h` tall.
fn chibi(i: usize, foot: Vec2, h: f32, a: f32) {
    CHIBI.with(|t| {
        let tx = &t[i];
        let w = h * tx.width() / tx.height();
        draw_texture_ex(tx, foot.x - w / 2.0, foot.y - h, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The body cues, drawn in light line: 0 water, 1 stretch, 2 say hi, 3 kitchen, 4 just rested.
const CUES: [&str; 5] = ["water", "stretch", "say hi", "kitchen", "just rest"];
const SAID: [&str; 5] = ["water", "stretched", "said hi", "kitchen", "rested"];
const CUE_GEM: [usize; 5] = [4, 3, 0, 1, 5];

fn glyph(i: usize, c: Vec2, s: f32, col: Color, m: f32) {
    let w = 2.2 * m;
    match i {
        0 => {
            // a drop
            let b = c + vec2(0.0, 0.14 * s);
            draw_circle(b.x, b.y, 0.3 * s, fade(col, 0.25));
            draw_circle_lines(b.x, b.y, 0.3 * s, w, col);
            let tip = c - vec2(0.0, 0.42 * s);
            for sx in [-1.0, 1.0] {
                let side = b + vec2(sx * 0.29 * s, -0.08 * s);
                draw_line(tip.x, tip.y, side.x, side.y, w, col);
            }
            draw_line(b.x + 0.12 * s, b.y + 0.02 * s, b.x + 0.06 * s, b.y + 0.16 * s, w * 0.8, fade(WHITE, 0.8));
        }
        1 => {
            // a figure, arms up, stretching
            let head = c - vec2(0.0, 0.26 * s);
            draw_circle_lines(head.x, head.y, 0.1 * s, w, col);
            let (neck, hip) = (c - vec2(0.0, 0.14 * s), c + vec2(0.0, 0.14 * s));
            draw_line(neck.x, neck.y, hip.x, hip.y, w, col);
            for sx in [-1.0, 1.0] {
                let hand = c + vec2(sx * 0.22 * s, -0.44 * s);
                draw_line(neck.x, neck.y + 0.03 * s, hand.x, hand.y, w, col);
                let foot = c + vec2(sx * 0.14 * s, 0.44 * s);
                draw_line(hip.x, hip.y, foot.x, foot.y, w, col);
            }
        }
        2 => {
            // a heart
            let r = 0.17 * s;
            for sx in [-1.0, 1.0] {
                draw_circle(c.x + sx * r * 0.95, c.y - 0.08 * s, r, col);
            }
            draw_triangle(c + vec2(-0.33 * s, -0.02 * s), c + vec2(0.33 * s, -0.02 * s), c + vec2(0.0, 0.36 * s), col);
        }
        3 => {
            // a kettle with steam
            let b = c + vec2(0.0, 0.12 * s);
            draw_circle_lines(b.x, b.y, 0.24 * s, w, col);
            draw_line(b.x - 0.3 * s, b.y + 0.24 * s, b.x + 0.3 * s, b.y + 0.24 * s, w, col);
            draw_line(b.x + 0.2 * s, b.y - 0.06 * s, b.x + 0.4 * s, b.y - 0.2 * s, w, col);
            draw_circle(b.x, b.y - 0.27 * s, 0.04 * s, col);
            for (k, dx) in [-0.08f32, 0.1].into_iter().enumerate() {
                for j in 0..6 {
                    let (y0, y1) = (b.y - 0.34 * s - j as f32 * 0.04 * s, b.y - 0.34 * s - (j + 1) as f32 * 0.04 * s);
                    let x = |y: f32| c.x + dx * s + ((y - b.y) / s * 18.0 + k as f32).sin() * 0.04 * s;
                    draw_line(x(y0), y0, x(y1), y1, w * 0.7, fade(col, 0.7));
                }
            }
        }
        _ => icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, s * 0.8, col),
    }
}

/// A cue locket hanging at `c`: lit in its gem's light when `on`, gold when `done`.
fn cue(jw: &Jewels, i: usize, c: Vec2, r: f32, m: f32, on: bool, done: bool, label: &str, t: f32) {
    let glow = if done { Some(STAR_GOLD) } else if on { Some(LIGHT[CUE_GEM[i]]) } else { None };
    locket(jw, c, r, m, if on || done { 1.0 } else { 0.7 }, glow, false);
    let col = if done { STAR_GOLD } else if on { LIGHT[CUE_GEM[i]] } else { fade(SILVER, 0.75) };
    glyph(i, c, r * 1.15, col, m);
    if done {
        jewel::sparkle(c + vec2(r * 0.7, -r * 0.7), 8.0 * m * (0.8 + 0.2 * (t * 3.0 + i as f32).sin()), 0.0, STAR_GOLD);
    }
    text(Style::Label.px(12.5 * m).tint(if done { STAR_GOLD } else { SILVER }), label, vec2(c.x, c.y + r + 17.0 * m), 0.5);
}

/// A row of cue lockets hung from a garland across the screen at mock y `y`.
fn cue_row(jw: &Jewels, k: &Mock, y: f32, which: &[usize], labels: &[&str], on: &dyn Fn(usize) -> bool, done: &dyn Fn(usize) -> bool, t: f32) {
    let m = k.m;
    let gp = garland(k.p(30.0, y), k.p(360.0, y), 22.0 * m, 24, 4, m);
    let n = which.len();
    for (j, &i) in which.iter().enumerate() {
        let u = (j as f32 + 0.5) / n as f32;
        let hook = gp(u);
        let sway = (t * 1.1 + j as f32).sin() * 1.5 * m;
        let c = hook + vec2(sway, 46.0 * m);
        draw_line(hook.x, hook.y, c.x, c.y - 24.0 * m, 1.0 * m, fade(SILVER, 0.6));
        cue(jw, i, c, 24.0 * m, m, on(i), done(i), labels[j], t);
    }
}

/// The phone laid face-down on a moon cushion: an outline tipping over, with an arc showing the turn.
fn lay_down(c: Vec2, m: f32, t: f32) {
    let u = ((t * 0.5).fract() * 1.4).min(1.0); // tips over, rests, again
    let e = 1.0 - (1.0 - u).powi(3);
    let (w, h) = (26.0 * m, 44.0 * m);
    let rot = Vec2::from_angle(-e * std::f32::consts::FRAC_PI_2);
    let pivot = c + vec2(w * 0.5 + 2.0 * m, 12.0 * m);
    let pts = [vec2(-w, -h), vec2(0.0, -h), vec2(0.0, 0.0), vec2(-w, 0.0)].map(|p| pivot + rot.rotate(p));
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, 2.2 * m, SILVER);
    }
    // the cushion: a crescent lying on its back
    let cu = c + vec2(0.0, 22.0 * m);
    for j in 0..24 {
        let (a0, a1) = (j as f32 / 24.0 * std::f32::consts::PI, (j + 1) as f32 / 24.0 * std::f32::consts::PI);
        let p = |a: f32| cu + vec2(a.cos() * 40.0 * m, a.sin() * 9.0 * m);
        let (p0, p1) = (p(a0), p(a1));
        draw_line(p0.x, p0.y, p1.x, p1.y, 3.0 * m, fade(CREAM, 0.85));
    }
    // the turn: a dotted arc above
    for j in 0..7 {
        let a = -std::f32::consts::PI * (0.15 + 0.1 * j as f32);
        let p = pivot + Vec2::from_angle(a) * 52.0 * m;
        draw_circle(p.x, p.y, 1.3 * m, fade(SILVER, 0.6));
    }
}

/// A big crescent moon, `f` (0..1) of the break rested: the lit part grows from a thin sliver to full.
fn rest_moon(jw: &Jewels, c: Vec2, r: f32, f: f32, m: f32) {
    jw.glow(c, r * 2.0, fade(CREAM_GLOW, 0.18 + 0.2 * f));
    // the lit part = the disc minus a shadow disc that slides off as the break fills, drawn as scanlines
    let off = r * (0.35 + 1.5 * f);
    let sc = c + vec2(off, -off * 0.25);
    let mut y = c.y - r;
    while y < c.y + r {
        let w = (r * r - (y - c.y).powi(2)).max(0.0).sqrt();
        let ws = (r * r - (y - sc.y).powi(2)).max(0.0).sqrt();
        let (x0, x1, s0, s1) = (c.x - w, c.x + w, sc.x - ws, sc.x + ws);
        for (a, b) in [(x0, x1.min(s0)), (x0.max(s1), x1)] {
            if b > a {
                draw_rectangle(a, y, b - a, 1.0, fade(CREAM_PALE, 0.95));
            }
        }
        y += 1.0;
    }
    draw_circle_lines(c.x, c.y, r + 6.0 * m, 1.0 * m, fade(SILVER, 0.35));
}

pub fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let take = std::env::var("SIGILS_BRK").unwrap_or_default();
    match take.as_str() {
        "cue" => {
            // the cast just closed: a small lit spell and its moves, then Bumbleina sends her off
            let c = k.p(195.0, 128.0);
            spell(jw, c, 54.0 * m, 25, 25, t, m);
            text(Style::BigNumber.px(26.0 * m).tint(STAR_GOLD), "+25 moves", k.p(195.0, 222.0), 0.5);
            chibi(0, k.p(112.0, 470.0), 210.0 * m, 1.0);
            let say = k.r(186.0, 262.0, 188.0, 92.0);
            cloud(&k, say, &["come back to", "your body!"], say.y + 20.0 * m, k.p(150.0, 300.0), t);
            text(Style::Speech.px(15.0 * m).tint(SILVER), "what sounds good?", k.p(280.0, 400.0), 0.5);
            cue_row(jw, &k, 486.0, &[0, 1, 2, 3], &CUES[..4], &|i| i == 0, &|_| false, t);
            lay_down(k.p(195.0, 672.0), m, t);
            text(Style::Label.px(14.0 * m).tint(SILVER), "lay me face-down", k.p(195.0, 736.0), 0.5);
            waning_moons(k.p(195.0, 770.0), 5, 300, 26.0 * m, m);
            text(Style::Small.px(11.0 * m).tint(LABEL), "your break · 5 min", k.p(195.0, 800.0), 0.5);
        }
        "rest" => {
            // the phone woke mid-break: a dim nightlight. The moon holds; no board, no buttons but one quiet way out
            let c = k.p(195.0, 330.0);
            rest_moon(jw, c, 118.0 * m, 0.45, m);
            chibi(1, k.p(150.0, 440.0), 170.0 * m, 1.0);
            for (j, s) in ["z", "z", "z"].into_iter().enumerate() {
                let u = (t * 0.35 + j as f32 / 3.0).fract();
                let p = k.p(232.0 + 18.0 * u + 8.0 * j as f32, 240.0 - 50.0 * u - 6.0 * j as f32);
                text(Style::Speech.px((11.0 + 4.0 * j as f32) * m).tint(fade(SILVER, 1.0 - u)), s, p, 0.5);
            }
            let say = k.r(100.0, 46.0, 190.0, 86.0);
            cloud(&k, say, &["shh... still resting", "lay me back down"], say.y + 20.0 * m, k.p(180.0, 260.0), t);
            waning_moons(k.p(195.0, 520.0), 5, 170, 30.0 * m, m);
            text(Style::Label.px(13.0 * m).tint(LABEL), "the moons wait while i'm awake", k.p(195.0, 556.0), 0.5);
            lay_down(k.p(195.0, 650.0), m, t);
            text(Style::Small.px(12.0 * m).tint(DIM_VIOLET), "i'm back early", k.p(195.0, 790.0), 0.5);
            // dim the whole screen a touch: it's a nightlight
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(SCRIM, 0.28));
        }
        _ => {
            let answered = take == "back2";
            chibi(2, k.p(118.0, 330.0), 230.0 * m, 1.0);
            let say = k.r(190.0, 70.0, 186.0, 92.0);
            let lines: &[&str] = if answered { &["yay, water!", "and you said hi!"] } else { &["welcome back!", "did you get water?"] };
            cloud(&k, say, lines, say.y + 20.0 * m, k.p(150.0, 160.0), t);
            // today's body stars: one per thing she did on her breaks today
            let lit = if answered { 4 } else { 2 };
            text(Style::Small.px(11.0 * m).tint(LABEL), "today", k.p(290.0, 214.0), 0.5);
            for i in 0..6 {
                let p = k.p(240.0 + 20.0 * i as f32, 240.0 + 6.0 * (i as f32 * 1.7).sin());
                if i < lit {
                    jw.glow(p, 12.0 * m, fade(STAR_GOLD, 0.5));
                    jewel::sparkle(p, 9.0 * m * (0.85 + 0.15 * (t * 2.0 + i as f32).sin()), 0.0, STAR_GOLD);
                } else {
                    draw_circle(p.x, p.y, 1.6 * m, fade(SILVER, 0.4));
                }
            }
            for i in 0..5 {
                let (a, b) = (k.p(240.0 + 20.0 * i as f32, 240.0 + 6.0 * (i as f32 * 1.7).sin()), k.p(260.0 + 20.0 * i as f32, 240.0 + 6.0 * ((i + 1) as f32 * 1.7).sin()));
                draw_line(a.x, a.y, b.x, b.y, 0.8 * m, fade(if i + 1 < lit { STAR_GOLD } else { SILVER }, 0.35));
            }
            if answered {
                // the stars just earned fly up to today's row
                for (j, from) in [k.p(70.0, 420.0), k.p(196.0, 420.0)].into_iter().enumerate() {
                    let to = k.p(280.0 + 20.0 * j as f32, 240.0);
                    let u = ((t * 0.6 + j as f32 * 0.2).fract() * 1.5).min(1.0);
                    let p = from.lerp(to, u) + vec2(0.0, -60.0 * m * (u * std::f32::consts::PI).sin());
                    if u < 1.0 {
                        jewel::sparkle(p, 7.0 * m, t * 90.0, fade(STAR_GOLD, 1.0 - u * 0.5));
                    }
                }
            }
            text(Style::Speech.px(15.0 * m).tint(SILVER), "what did you do?", k.p(195.0, 372.0), 0.5);
            cue_row(jw, &k, 398.0, &[0, 1, 2, 3, 4], &SAID, &|_| false, &|i| answered && (i == 0 || i == 2), t);
            // the welcome-back spell: a gift, not from the bank. Silver until she's answered, then gold (earned)
            let pc = k.p(195.0, 640.0);
            let r = 46.0 * m;
            locket(jw, pc, r, m, 1.0, Some(if answered { STAR_GOLD } else { LIGHT[0] }), true);
            if answered {
                let u = (t / 2.4).fract();
                draw_circle_lines(pc.x, pc.y, r * (1.0 + 0.4 * u), 2.0 * m * (1.0 - u), fade(STAR_GOLD, 0.8 * (1.0 - u)));
            }
            icon::draw(Icon::Play, pc, 64.0 * m, WHITE);
            text(Style::Label.px(15.0 * m).tint(if answered { STAR_GOLD } else { SILVER }), "welcome-back spell", k.p(195.0, 716.0), 0.5);
            text(Style::Small.px(11.5 * m).tint(LABEL), "a gift · no moves spent", k.p(195.0, 738.0), 0.5);
        }
    }
    None
}
