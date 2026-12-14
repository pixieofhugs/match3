#![allow(clippy::too_many_arguments)]
//! Design prototype for the shop (never lands), `SIGILS_SHOP=1` on Stats. Starshine buys cosmetics, so what she
//! doesn't own yet is drawn as a constellation: her silhouette with stars and thread. "Light it" pours starshine in,
//! the stars bloom one by one, the threads draw, and it becomes the real thing. Every item shows its non-money path.
//! `SIGILS_SHOP_PICK=i` picks card i; `SIGILS_SHOP_BUY=t` lights the picked card t seconds in, for filming.
use super::*;
use crate::chibi::{self, Act, Art};

/// Starshine's display name lives in one place (#444: a placeholder, a rename is one line).
const STARSHINE: &str = "starshine";

/// One outfit card: its name, the art when owned (or the stand-in shown once lit), its price, and its other path.
struct Item {
    name: &'static str,
    art: Option<Art>,
    price: u32,
    path: &'static str,
}

const OUTFITS: [Item; 6] = [
    Item { name: "star dress", art: Some(Art::Girl), price: 0, path: "" },
    Item { name: "overalls", art: Some(Art::Neutral), price: 0, path: "" },
    Item { name: "prince coat", art: Some(Art::Boy), price: 0, path: "" },
    Item { name: "moon gown", art: None, price: 120, path: "or 10 herbarium blooms" },
    Item { name: "raincoat", art: None, price: 90, path: "or reach lv 8" },
    Item { name: "crystal robe", art: None, price: 240, path: "or melt 12 crystals" },
];

/// The stars of a constellation laid over her silhouette, in a rect's unit square, and the threads between them.
const STARS: [(f32, f32); 9] = [(0.5, 0.12), (0.32, 0.28), (0.68, 0.27), (0.5, 0.42), (0.24, 0.55), (0.76, 0.56), (0.5, 0.66), (0.36, 0.9), (0.64, 0.9)];
const THREADS: [(usize, usize); 10] = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5), (3, 6), (6, 7), (6, 8), (4, 1)];

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A small four-point starshine mark, gold.
fn star_mark(jw: &Jewels, c: Vec2, s: f32) {
    jw.glow(c, s * 1.6, fade(GLOW_GOLD, 0.45));
    jewel::sparkle(c, s, 0.0, STAR_GOLD);
}

/// Her silhouette as a constellation in `r`: the sprite drawn dark, then stars and threads. `lit` (0..1) is how far
/// the lighting has run: stars bloom in order over the first 60%, threads draw over the rest.
pub(super) fn constellation(jw: &Jewels, r: Rect, lit: f32, now: f32, m: f32) {
    let at = chibi::draw_tinted(Art::Neutral, Act::Create, r, Color::new(0.09, 0.07, 0.26, 0.92));
    let p = |i: usize| vec2(at.x + STARS[i].0 * at.w, at.y + STARS[i].1 * at.h);
    let s = at.h / 200.0;
    for (j, &(a, b)) in THREADS.iter().enumerate() {
        let u = ease((lit - 0.6 - j as f32 * 0.03) / 0.12);
        let (pa, pb) = (p(a), p(b));
        let e = pa.lerp(pb, u.max(0.0));
        draw_line(pa.x, pa.y, pb.x, pb.y, 1.0 * m, fade(SILVER, 0.18));
        if u > 0.0 {
            draw_line(pa.x, pa.y, e.x, e.y, 1.4 * m, fade(SILVER_PALE, 0.9));
        }
    }
    for i in 0..STARS.len() {
        let b = ease((lit - i as f32 * 0.06) / 0.12);
        let tw = 0.8 + 0.2 * (now * 1.7 + i as f32 * 2.3).sin();
        jw.glow(p(i), (6.0 + 14.0 * b) * s * m.max(1.0) * tw, fade(GLOW_MANA, 0.35 + 0.5 * b));
        draw_circle(p(i).x, p(i).y, (1.6 + 1.6 * b) * s * m.max(1.0), fade(WHITE, 0.5 + 0.5 * b));
    }
}

/// The shop. Returns true on back.
pub fn draw(jw: &Jewels, bee_art: Art) -> bool {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let pick = std::env::var("SIGILS_SHOP_PICK").ok().and_then(|v| v.parse().ok()).unwrap_or(3usize).min(OUTFITS.len() - 1);
    let buy_at = std::env::var("SIGILS_SHOP_BUY").ok().and_then(|v| v.parse::<f32>().ok());
    let since = buy_at.map(|t| now - t).filter(|&b| b >= 0.0);
    let item = &OUTFITS[pick];
    let owned = |i: usize| OUTFITS[i].art.is_some() || (i == pick && since.is_some_and(|b| b > 2.2));
    let bank = 160u32 - if since.is_some_and(|b| b > 0.4) { item.price.min(160) } else { 0 };

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the shop", true, None);
    // the starshine purse, top right: what she has to light things with
    let purse = k.p(330.0, 46.0);
    star_mark(jw, purse - vec2(22.0 * m, 0.0), 10.0 * m);
    text(Style::BigNumber.px(20.0 * m).tint(CREAM), &bank.to_string(), purse + vec2(8.0 * m, 7.0 * m), 0.5);

    // the stage: her on a moon dais, wearing the picked outfit, or its constellation waiting to be lit
    stage::part(1, k.r(20.0, 84.0, 350.0, 360.0));
    let dais = k.p(195.0, 384.0);
    jw.glow(dais - vec2(0.0, 120.0 * m), 190.0 * m, fade(GLOW_MANA, 0.18));
    draw_ellipse(dais.x, dais.y, 118.0 * m, 24.0 * m, 0.0, fade(MOON_PALE, 0.22));
    draw_ellipse_lines(dais.x, dais.y, 118.0 * m, 24.0 * m, 0.0, 1.6 * m, fade(SILVER_PALE, 0.7));
    draw_ellipse_lines(dais.x, dais.y - 4.0 * m, 96.0 * m, 18.0 * m, 0.0, 1.0 * m, fade(SILVER, 0.4));
    let fig = k.r(95.0, 92.0, 200.0, 290.0);
    let lit = since.map_or(0.0, |b| ((b - 0.5) / 1.5).clamp(0.0, 1.0));
    match (item.art, since) {
        (Some(a), _) => {
            chibi::draw(a, Act::Create, fig);
        }
        (None, Some(b)) if b > 2.2 => {
            // lit: the outfit bursts onto her (#446), shown with a stand-in sprite until its art lands (#240)
            let u = ease((b - 2.2) / 0.5);
            chibi::draw_tinted(bee_art, Act::Win, fig, fade(WHITE, u));
            constellation(jw, fig, 1.0 - u, now, m);
        }
        _ => constellation(jw, fig, lit, now, m),
    }
    if let Some(b) = since {
        // the cast: starshine motes stream from the purse into her, then one burst as it lights
        for i in 0..10 {
            let u = (b - 0.1 - i as f32 * 0.05) / 0.6;
            if (0.0..1.0).contains(&u) {
                let ctrl = vec2(purse.x - 40.0 * m, (purse.y + fig.center().y) / 2.0 - 60.0 * m);
                let e = ease(u);
                let q = purse.lerp(ctrl, e).lerp(ctrl.lerp(fig.center(), e), e);
                star_mark(jw, q, 7.0 * m * (1.0 - 0.4 * u));
            }
        }
        let f = b - 2.2;
        if f > 0.0 && f < 1.2 {
            let u = ease(f / 1.2);
            jw.glow(fig.center(), 200.0 * m * (0.6 + 0.6 * u), fade(CREAM_GLOW, 0.7 * (1.0 - u)));
            draw_circle_lines(fig.center().x, fig.center().y, (80.0 + 140.0 * u) * m, 2.5 * m * (1.0 - u), fade(STAR_GOLD, 1.0 - u));
        }
    }
    // the name and its path, under the dais
    let name_y = k.p(0.0, 422.0).y;
    text(Style::Heading.px(22.0 * m).tint(WHITE), item.name, vec2(dais.x, name_y), 0.5);
    let line = if owned(pick) { "yours \u{2728}".to_string() } else { format!("{} {STARSHINE} \u{b7} {}", item.price, item.path) };
    text(Style::Label.px(13.0 * m).tint(LABEL), &line, vec2(dais.x, name_y + 22.0 * m), 0.5);

    // the tabs: what kind of thing
    stage::part(2, k.r(8.0, 452.0, 374.0, 56.0));
    for (i, (ic, label)) in [(Icon::Wardrobe, "outfits"), (Icon::Sparkle, "hair"), (Icon::Music, "music"), (Icon::Moon(icon::Phase::CRESCENT), "decor")].into_iter().enumerate() {
        let c = k.p(72.0 + i as f32 * 82.0, 472.0);
        let on = i == 0;
        let r = if on { 20.0 } else { 17.0 } * m;
        locket(jw, c, r, m, 1.0, on.then_some(LIGHT[5]), false);
        icon::draw(ic, c, r * 1.2, if on { WHITE } else { fade(WHITE, 0.6) });
        place::caption(c, r, label, on, 1.0, m);
    }

    // the cards: owned ones show her in it; the rest are constellations with their price
    stage::part(3, k.r(14.0, 520.0, 362.0, 190.0));
    for (i, it) in OUTFITS.iter().enumerate() {
        let (col, row) = ((i % 3) as f32, (i / 3) as f32);
        let r = k.r(20.0 + col * 118.0, 522.0 + row * 98.0, 112.0, 90.0);
        let chosen = i == pick;
        sv(r, 14.0 * m, m);
        if chosen {
            jw.glow(r.center(), 70.0 * m, fade(GLOW_MANA, 0.3));
            outline(&rrect_points(r, 14.0 * m), 2.2 * m, SILVER_PALE);
        }
        let fig = Rect::new(r.x + 8.0 * m, r.y + 6.0 * m, 50.0 * m, 76.0 * m);
        if owned(i) {
            chibi::draw(it.art.unwrap_or(bee_art), if it.art.is_some() { Act::Create } else { Act::Win }, fig);
        } else {
            constellation(jw, fig, if i == pick { lit } else { 0.0 }, now, m);
        }
        let tx = r.x + 84.0 * m;
        text(Style::Label.px(12.0 * m).fit(it.name, 50.0 * m).tint(CREAM), it.name, vec2(tx, r.y + 34.0 * m), 0.5);
        if owned(i) {
            if it.art == Some(bee_art) {
                text(Style::Small.px(11.0 * m).tint(OK_GREEN), "wearing", vec2(tx, r.y + 56.0 * m), 0.5);
            } else {
                text(Style::Small.px(11.0 * m).tint(LABEL), "yours", vec2(tx, r.y + 56.0 * m), 0.5);
            }
        } else {
            let short = it.price > bank;
            star_mark(jw, vec2(tx - 16.0 * m, r.y + 52.0 * m), 6.0 * m);
            text(Style::Label.px(13.0 * m).tint(if short { fade(LABEL, 0.7) } else { STAR_GOLD }), &it.price.to_string(), vec2(tx + 6.0 * m, r.y + 57.0 * m), 0.5);
        }
    }

    // the plate: light it, wear it, or nothing to do
    stage::part(4, k.r(8.0, 736.0, 374.0, 80.0));
    let label = match (owned(pick), item.art == Some(bee_art)) {
        (true, true) => None,
        (true, false) => Some("wear it".to_string()),
        (false, _) => Some(format!("light it \u{b7} {}", item.price)),
    };
    if let Some(l) = label {
        place::plate_w(jw, &k, &l, 5, 9.0, 350.0);
    }
    back
}
