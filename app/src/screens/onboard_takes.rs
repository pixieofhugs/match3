//! Design prototype for #603 (never lands): first launch as a story. `SIGILS_SCREEN=create SIGILS_OB=sky|fall|hatch|name|who|breathe|cast`.
//! sky: a star slips from the far castle. fall: it lands on a cloud, cracked with light. hatch: a starling unfolds.
//! name: her name tag. who: pronoun and title tags on garlands, her look changing with them. breathe: her first spell,
//! hold to breathe in. cast: the circle full, +60 moves, on to the first level.
#![allow(clippy::too_many_arguments)]
use super::*;
use crate::chibi::{self, Act, Art};

thread_local! {
    static ART: [Texture2D; 2] = [
        include_bytes!("../../art/road/castle.png").as_slice(),
        include_bytes!("../../art/road/isle-lantern.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

fn pic(i: usize, c: Vec2, w: f32, a: f32) {
    ART.with(|t| {
        let tx = &t[i];
        let h = w * tx.height() / tx.width();
        draw_texture_ex(tx, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// Her sprite for `act` in `art`, fitted into `r`, tinted `tint` (a light-form before she's fully here).
fn her(art: Art, act: Act, r: Rect, tint: Color) -> Rect {
    let tx = chibi::tex(act, art);
    let s = (r.w / tx.width()).min(r.h / tx.height());
    let (w, h) = (tx.width() * s, tx.height() * s);
    let at = Rect::new(r.center().x - w / 2.0, r.bottom() - h, w, h);
    draw_texture_ex(&tx, at.x, at.y, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    at
}

/// A falling-star: a bright core, a soft glow, four long glints.
fn star(jw: &Jewels, c: Vec2, r: f32, t: f32) {
    jw.glow(c, r * 4.0, fade(CREAM_GLOW, 0.55));
    jw.glow(c, r * 2.0, fade(WHITE, 0.6));
    jewel::sparkle(c, r * 1.6 * (0.9 + 0.1 * (t * 4.0).sin()), t * 20.0, WHITE);
    jewel::sparkle(c, r * 0.9, 45.0 + t * 20.0, fade(STAR_GOLD, 0.9));
    draw_circle(c.x, c.y, r * 0.3, WHITE);
}

/// A soft ring breathing out from `c`: "tap here".
fn beckon(c: Vec2, r: f32, t: f32) {
    for k in 0..2 {
        let u = (t / 1.6 + k as f32 * 0.5).fract();
        draw_circle_lines(c.x, c.y, r * (1.0 + 0.8 * u), 2.0 * (1.0 - u), fade(WHITE, 0.7 * (1.0 - u)));
    }
}

/// Rays of light out from `c`.
fn rays(c: Vec2, len: f32, n: usize, a: f32, t: f32) {
    for i in 0..n {
        let ang = i as f32 * TAU / n as f32 + t * 0.08;
        let (d, side) = (Vec2::from_angle(ang), Vec2::from_angle(ang + TAU / 4.0));
        let w = len * 0.06;
        let tip = c + d * len * (0.8 + 0.2 * (t * 1.3 + i as f32).sin());
        draw_triangle(c + side * w, c - side * w, tip, fade(CREAM_GLOW, a * 0.22));
    }
}

/// A cream paper tag hanging from `hook` with `word` on it; rose ring and glow when `on`.
fn tag(jw: &Jewels, hook: Vec2, word: &str, on: bool, m: f32, t: f32, i: usize) -> Rect {
    let pen = Style::Speech.px(15.0 * m);
    let w = measure(pen, word) + 30.0 * m;
    let sway = (t * 1.1 + i as f32).sin() * 1.2 * m;
    let top = hook + vec2(sway, if on { 14.0 } else { 22.0 } * m);
    let r = Rect::new(top.x - w / 2.0, top.y, w, 30.0 * m);
    draw_line(hook.x, hook.y, top.x, top.y + 5.0 * m, 1.0 * m, fade(SILVER, 0.7));
    if on {
        jw.glow(r.center(), w * 0.9, fade(GLOW_SELECTED, 0.55));
    }
    let col = if on { CREAM_PALE } else { mix(CREAM_PALE, DIM_VIOLET, 0.35) };
    rrect_fill(r, 8.0 * m, |_| col);
    outline(&rrect_points(r, 8.0 * m), 1.6 * m, if on { PINK } else { fade(PLUM, 0.5) });
    draw_circle(top.x, top.y + 6.0 * m, 2.4 * m, if on { PINK } else { fade(PLUM, 0.6) }); // the eyelet
    text(pen.tint(if on { PLUM } else { fade(PLUM, 0.75) }), word, vec2(r.center().x, r.y + 22.0 * m), 0.5);
    if on {
        jewel::sparkle(vec2(r.right() - 2.0 * m, r.y + 2.0 * m), 7.0 * m * (0.8 + 0.2 * (t * 3.0).sin()), 0.0, WHITE);
    }
    r
}

/// A row of tags on a garland at mock y `y`; the one at `pick` is chosen.
fn tag_row(jw: &Jewels, k: &Mock, y: f32, words: &[&str], pick: usize, t: f32) {
    let m = k.m;
    let gp = garland(k.p(22.0, y), k.p(368.0, y), 16.0 * m, 20, 4, m);
    for (j, w) in words.iter().enumerate() {
        tag(jw, gp((j as f32 + 0.5) / words.len() as f32), w, j == pick, m, t, j);
    }
}

/// A small step-of-the-story line under the screen's top, in the house's lowercase Label.
fn whisper(k: &Mock, y: f32, s: &str) {
    text(Style::Label.px(14.0 * k.m).tint(LABEL), s, k.p(195.0, y), 0.5);
}

pub fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let step = std::env::var("SIGILS_OB").unwrap_or_default();
    let art = match std::env::var("SIGILS_ART").as_deref() {
        Ok("boy") => Art::Boy,
        Ok("neutral") => Art::Neutral,
        _ => Art::Girl,
    };
    match step.as_str() {
        "sky" => {
            // the Cloud Kingdom far up, the title, and one star slipping loose
            pic(1, k.p(300.0, 150.0), 90.0 * m, 0.55);
            pic(0, k.p(306.0, 104.0), 96.0 * m, 0.75);
            pic(1, k.p(70.0, 212.0), 70.0 * m, 0.35);
            text(Style::Small.px(12.0 * m).tint(LABEL), "t h e   c l o u d   k i n g d o m", k.p(290.0, 210.0), 0.5);
            jw.glow(k.p(195.0, 380.0), 150.0 * m, fade(GLOW_LAVENDER, 0.25));
            text(Style::ScreenTitle.px(40.0 * m).tint(TITLE), "starshine", k.p(195.0, 372.0), 0.5);
            text(Style::ScreenTitle.px(40.0 * m).tint(TITLE), "sigils", k.p(195.0, 418.0), 0.5);
            // the star's path: a dotted arc down from the castle, and the star partway along it
            let path = |u: f32| k.p(300.0 - 150.0 * u, 140.0 + 470.0 * u * u);
            for j in 0..18 {
                let u = j as f32 / 18.0 * 0.9;
                let p = path(u);
                jw.glow(p, 8.0 * m * u, fade(STAR_GOLD, 0.5 * u));
                draw_circle(p.x, p.y, (0.8 + 1.8 * u) * m, fade(STAR_GOLD, 0.45 + 0.5 * u));
            }
            let s = path(0.9);
            star(jw, s, 11.0 * m, t);
            beckon(s, 22.0 * m, t);
            whisper(&k, 760.0, "a star is falling...");
            text(Style::Small.px(12.0 * m).tint(DIM_VIOLET), "catch it", k.p(195.0, 786.0), 0.5);
        }
        "fall" => {
            // it landed on a little cloud, cracked with light
            pic(0, k.p(306.0, 90.0), 70.0 * m, 0.4);
            let c = k.p(195.0, 450.0);
            pic(1, c + vec2(0.0, 60.0 * m), 230.0 * m, 1.0);
            rays(c, 170.0 * m, 14, 0.8, t);
            star(jw, c, 30.0 * m, t);
            for (a, l) in [(-0.5f32, 26.0f32), (0.9, 20.0), (2.4, 24.0), (3.8, 18.0)] {
                let d = Vec2::from_angle(a);
                let (p0, p1) = (c + d * 8.0 * m, c + d * l * m);
                draw_line(p0.x, p0.y, p1.x, p1.y, 2.0 * m, fade(STAR_GOLD, 0.9));
            }
            beckon(c, 46.0 * m, t);
            whisper(&k, 700.0, "it's warm... something's inside");
            text(Style::Small.px(12.0 * m).tint(DIM_VIOLET), "tap to help it out", k.p(195.0, 726.0), 0.5);
        }
        "hatch" => {
            // a starling unfolds out of the light, still half light herself
            let c = k.p(195.0, 470.0);
            rays(c, 260.0 * m, 18, 1.0, t);
            jw.glow(c, 220.0 * m, fade(CREAM_GLOW, 0.45));
            pic(1, k.p(195.0, 600.0), 260.0 * m, 1.0);
            her(art, Act::Create, k.r(95.0, 300.0, 200.0, 290.0), Color::new(1.0, 0.97, 1.0, 0.92));
            for i in 0..10 {
                let a = i as f32 * TAU / 10.0 + t * 0.4;
                let p = c + Vec2::from_angle(a) * (150.0 + 12.0 * (t * 2.0 + i as f32).sin()) * m;
                jewel::sparkle(p, 6.0 * m, 0.0, fade(WHITE, 0.8));
            }
            let say = k.r(110.0, 120.0, 190.0, 88.0);
            cloud(&k, say, &["oh! hello...", "where am i?"], say.y + 20.0 * m, k.p(195.0, 330.0), t);
        }
        "name" => {
            her(art, Act::Create, k.r(20.0, 70.0, 160.0, 230.0), WHITE);
            let say = k.r(180.0, 96.0, 190.0, 92.0);
            cloud(&k, say, &["i fell from so far...", "what's my name?"], say.y + 20.0 * m, k.p(130.0, 150.0), t);
            // her name tag: cream paper, her name in handwriting, a ribbon loop at the top
            let card = k.r(55.0, 340.0, 280.0, 120.0);
            jw.glow(card.center(), 200.0 * m, fade(GLOW_LAVENDER, 0.3));
            rrect_fill(card, 14.0 * m, |_| CREAM_PALE);
            outline(&rrect_points(Rect::new(card.x + 6.0 * m, card.y + 6.0 * m, card.w - 12.0 * m, card.h - 12.0 * m), 10.0 * m), 1.0 * m, fade(PLUM, 0.35));
            draw_circle_lines(card.center().x, card.y - 2.0 * m, 9.0 * m, 3.0 * m, PINK);
            text(Style::Small.px(11.0 * m).tint(fade(PLUM, 0.7)), "my name is", k.p(195.0, 372.0), 0.5);
            let pen = Style::Speech.px(30.0 * m).tint(INK);
            text(pen, "Bumbleina", k.p(195.0, 424.0), 0.5);
            let cur = k.p(195.0, 0.0).x + measure(Style::Speech.px(30.0 * m), "Bumbleina") / 2.0 + 4.0 * m;
            if (t * 2.0).fract() < 0.6 {
                draw_line(cur, k.p(0.0, 396.0).y, cur, k.p(0.0, 430.0).y, 1.6 * m, INK);
            }
            for x in (75..315).step_by(6) {
                let p = k.p(x as f32, 436.0);
                draw_circle(p.x, p.y, 0.6 * m, fade(PLUM, 0.4));
            }
            whisper(&k, 500.0, "keep it, or write your own");
            let ok = Locket::new(k.p(195.0, 600.0), 34.0 * m, 0).label("that's me!");
            let _ = ok.draw(jw, &|c| icon::draw(Icon::Tick, c, 28.0 * m, WHITE));
            text(Style::Small.px(11.0 * m).tint(DIM_VIOLET), "the keyboard rises here", k.p(195.0, 760.0), 0.5);
        }
        "who" => {
            // who they are: tags she holds up. Picking pronouns changes her look (girl / neutral / boy art) with a sparkle burst
            let (pick, title, art) = match art {
                Art::Boy => (1, 1, Art::Boy),
                Art::Neutral => (2, 2, Art::Neutral),
                Art::Girl => (0, 0, Art::Girl),
            };
            let c = k.p(195.0, 250.0);
            jw.glow(c, 180.0 * m, fade(GLOW_LAVENDER, 0.35));
            let u = (t / 2.5).fract();
            if u < 0.4 {
                // the change: a ring of sparkles spinning out
                for i in 0..12 {
                    let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + u * 4.0) * (60.0 + 220.0 * u) * m;
                    jewel::sparkle(p, 8.0 * m * (1.0 - u / 0.4), u * 200.0, fade(WHITE, 1.0 - u / 0.4));
                }
            }
            her(art, Act::Create, k.r(105.0, 110.0, 180.0, 260.0), WHITE);
            let name = ["Princess", "Prince", "Royal", ""][title];
            let line = if name.is_empty() { "Bumbleina!".to_string() } else { format!("{name} Bumbleina!") };
            let say = k.r(196.0, 46.0, 182.0, 70.0);
            cloud(&k, say, &[&line], say.y + 22.0 * m, k.p(220.0, 150.0), t);
            whisper(&k, 420.0, "how should i be called?");
            tag_row(jw, &k, 446.0, &["she/her", "he/him", "they/them", "custom"], pick, t);
            whisper(&k, 556.0, "and my title?");
            tag_row(jw, &k, 582.0, &["princess", "prince", "royal", "none"], title, t);
            text(Style::Small.px(11.0 * m).tint(LABEL), "my clothes follow my pronouns for now", k.p(195.0, 700.0), 0.5);
            let ok = Locket::new(k.p(195.0, 760.0), 30.0 * m, 0).ring(false);
            let _ = ok.draw(jw, &|c| icon::draw(Icon::Tick, c, 24.0 * m, WHITE));
        }
        "breathe" | "cast" => {
            // her first spell: her star magic is nearly out; three breaths fill the circle. "cast" is the full circle and the gift
            let full = step == "cast";
            let c = k.p(195.0, 470.0);
            let lit = if full { 25 } else { 15 };
            spell(jw, c, 130.0 * m, 25, lit, t, m);
            mana_orb(c, 64.0 * m, lit as f32 / 25.0, t, if full { 1.0 } else { 0.0 }, m);
            her(art, if full { Act::StarterGift } else { Act::FocusRun }, k.r(8.0, 70.0, 140.0, 200.0), WHITE);
            let say = k.r(160.0, 80.0, 212.0, 92.0);
            if full {
                cloud(&k, say, &["we did it! when you", "focus, i gather starlight"], say.y + 20.0 * m, k.p(90.0, 150.0), t);
                rays(c, 230.0 * m, 16, 0.7, t);
                text(Style::BigNumber.px(36.0 * m).tint(WHITE).drop(Drop::Mana(2.0)), "60", c + vec2(0.0, 8.0 * m), 0.5);
                text(Style::Body.px(15.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), "moves", c + vec2(0.0, 30.0 * m), 0.5);
                whisper(&k, 640.0, "1 minute of focus = 1 move");
                let go = Locket::new(k.p(195.0, 730.0), 36.0 * m, 0).label("cast our first spell");
                let _ = go.draw(jw, &|c| icon::draw(Icon::Play, c, 30.0 * m, WHITE));
            } else {
                cloud(&k, say, &["my star magic is so low...", "help me gather some?"], say.y + 20.0 * m, k.p(90.0, 150.0), t);
                // the held breath: a ring filling round the orb, and three breath beads under it
                let u = ((t + 3.0) / 4.0).fract().min(0.999);
                let fill = if u < 0.5 { u * 2.0 } else { 1.0 };
                draw_arc(c.x, c.y, 64, 74.0 * m, -90.0, 4.0 * m, 360.0 * fill, fade(STAR_GOLD, 0.9));
                jw.glow(c, (90.0 + 40.0 * fill) * m, fade(GLOW_SUN, 0.25 * fill));
                text(Style::Speech.px(17.0 * m).tint(SILVER), if u < 0.5 { "breathe in..." } else { "and out" }, k.p(195.0, 650.0), 0.5);
                for i in 0..3 {
                    let p = k.p(175.0 + 20.0 * i as f32, 676.0);
                    if i < 2 {
                        jewel::sparkle(p, 7.0 * m, 0.0, STAR_GOLD);
                    } else {
                        draw_circle_lines(p.x, p.y, 4.0 * m, 1.2 * m, fade(SILVER, 0.6));
                    }
                }
                whisper(&k, 740.0, "hold the orb while you breathe in");
                hand_hint(c + vec2(18.0 * m, 26.0 * m), 34.0 * m);
            }
        }
        _ => {}
    }
    None
}

/// The tutorial's pointing hand, from intro.rs's look, small.
fn hand_hint(tip: Vec2, s: f32) {
    let fw = s * 0.26;
    let palm = Rect::new(tip.x - s * 0.2, tip.y + s * 0.45, s * 0.62, s * 0.55);
    for (grow, col) in [(s * 0.06, INK), (0.0, WHITE)] {
        draw_circle(tip.x, tip.y + fw / 2.0, fw / 2.0 + grow, col);
        draw_rectangle(tip.x - fw / 2.0 - grow, tip.y + fw / 2.0, fw + 2.0 * grow, s * 0.6, col);
        rrect_fill(Rect::new(palm.x - grow, palm.y - grow, palm.w + 2.0 * grow, palm.h + 2.0 * grow), s * 0.18, |_| col);
    }
}
