//! The wardrobe (#851): a House room drawn in light where she changes clothes. A tall cabinet under a scrolled crown,
//! her inside on a cloud, and the swish tray of outfits under it: swish one up (or tap it) and the doors swing shut,
//! light leaks from the seam while she changes, and they swing open on the new outfit. The outfit is hers to change;
//! her title still sets her pronouns (#809) and the wardrobe never touches them.
use crate::frame::Kit;
use super::*;
use crate::chibi::{self, Act, Art};
use crate::ui::light::{arc, dot, ease, light, line, ring};
use coven_meta::copy::Bumbleina;
use coven_meta::{shop, Save};
use std::f32::consts::{PI, TAU};

/// The outfits: name, and the art once hers. Her title's is hers; the moth tailor sells the other two (#913), and the rest are not sewn yet (#445).
pub(super) const OUTFITS: [(&str, Option<Art>); 7] = [
    ("star dress", Some(Art::Girl)),
    ("overalls", Some(Art::Neutral)),
    ("prince coat", Some(Art::Boy)),
    ("moon gown", None),
    ("raincoat", None),
    ("crystal robe", None),
    ("first light", Some(Art::Girl)), // the founder's set (#1379): the star dress's art until the art session paints it
];

/// Which outfit she wears: her pick, or the first one in her title's art. By index, since "first light" shares the star dress's art.
pub(super) fn worn_index(b: &Bumbleina) -> Option<usize> {
    match b.worn {
        Some(w) if Art::outfit(w as usize).is_some() => Some(w as usize),
        _ => OUTFITS.iter().position(|o| o.1 == Some(Art::of(&b.pronouns))),
    }
}

/// The name of the outfit she wears (the House's wardrobe line).
pub(super) fn name_of(b: &Bumbleina) -> &'static str {
    worn_index(b).map_or("", |i| OUTFITS[i].0)
}

// the change, in seconds from the drop: the doors shut, she changes behind them, they open, the sparkles settle
const SHUT: f32 = 0.45;
const SWAP: f32 = 0.7;
const OPEN: f32 = 0.95;
const DONE: f32 = 1.45;
/// The cabinet's sides, the crown's shoulders and its foot, in mock px; and its line colour.
const L: f32 = 96.0;
const R: f32 = 294.0;
const TOP: f32 = 168.0;
const BOT: f32 = 560.0;
const LINE: usize = Gem::SKY;

/// The screen's own state, owned by main and handed in each frame (#1722).
pub struct WardrobeUi {
    /// What she wore before the last change, and when it began (for the doors).
    change: (usize, f64),
    /// A locked outfit the moth tailor's cart was offered for; the cart's next fresh entry tries it on (shortcut: an unused offer lingers until then).
    fetch: Option<usize>,
}

impl Default for WardrobeUi {
    fn default() -> Self {
        Self { change: (0, f64::NEG_INFINITY), fetch: None }
    }
}

/// The outfit offered to the cart, once.
pub fn take_fetch(ui: &mut WardrobeUi) -> Option<usize> {
    ui.fetch.take()
}

/// The stars of a constellation laid over her silhouette, in a rect's unit square, and the threads between them.
pub(super) const STARS: [(f32, f32); 9] = [(0.5, 0.12), (0.32, 0.28), (0.68, 0.27), (0.5, 0.42), (0.24, 0.55), (0.76, 0.56), (0.5, 0.66), (0.36, 0.9), (0.64, 0.9)];
pub(super) const THREADS: [(usize, usize); 10] = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5), (3, 6), (6, 7), (6, 8), (4, 1)];

/// An outfit not hers yet, as a constellation in `r`: her silhouette dark, faint threads, twinkling stars (#445).
fn constellation(jw: &Jewels, r: Rect, now: f32, m: f32) {
    let at = chibi::draw_quiet(Art::Neutral, Act::Create, r, CONSTELLATION_INK);
    let p = |i: usize| vec2(at.x + STARS[i].0 * at.w, at.y + STARS[i].1 * at.h);
    let s = at.h / 200.0;
    for &(a, b) in &THREADS {
        line(p(a), p(b), 1.0 * m, fade(SILVER, 0.18));
    }
    for i in 0..STARS.len() {
        let tw = 0.8 + 0.2 * (now * 1.7 + i as f32 * 2.3).sin();
        jw.glow(p(i), 6.0 * s * m.max(1.0) * tw, fade(GLOW_MANA, 0.35));
        dot(p(i), 1.6 * s * m.max(1.0), fade(WHITE, 0.5));
    }
}

/// A hanger in light with the outfit hanging from it (a little her in it, or a dark constellation if not hers yet).
fn hanger(jw: &Jewels, c: Vec2, s: f32, a: f32, art: Option<Art>, m: f32, now: f32) {
    if a <= 0.0 {
        // a ghost hook where it hung
        dotted(&arc(c + vec2(0.0, -26.0) * s * m, 4.0 * s * m, 4.0 * s * m, PI, TAU, 6), 3.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let p = |x: f32, y: f32| c + vec2(x, y) * s * m;
    let mut hook = vec![p(0.0, -26.0), p(0.0, -30.0)];
    hook.extend(arc(p(3.5, -30.0), 3.5 * s * m, 3.5 * s * m, PI, TAU, 6));
    light(&hook, 1.0, SILVER, 0.9 * a, m);
    light(&[p(-22.0, -16.0), p(0.0, -26.0), p(22.0, -16.0)], 1.0, SILVER, 0.9 * a, m);
    let fig = Rect::new(c.x - 24.0 * s * m, c.y - 22.0 * s * m, 48.0 * s * m, 56.0 * s * m);
    match art {
        Some(art) => {
            chibi::draw_quiet(art, Act::Create, fig, fade(WHITE, a));
        }
        None => constellation(jw, fig, now, m * 0.6),
    }
}

/// How open the doors are (degrees) `since` seconds into a change: they swing shut, wait while she changes, and open.
fn door_angle(since: f32) -> f32 {
    const OPEN_DEG: f32 = 122.0;
    if since < SHUT {
        OPEN_DEG * (1.0 - ease(since / SHUT))
    } else if since < OPEN {
        0.0
    } else {
        OPEN_DEG * ease((since - OPEN) / (DONE - OPEN))
    }
}

/// One door hinged at `edge` (`side` -1 left, 1 right), `theta` radians open. Past 90 degrees we see its inside face
/// (hinges, the door's thickness, a mirror, a hook with a necklace); short of it, the outside (a carved star, a knob
/// with its tassel); edge-on, just its outline.
fn door(jw: &Jewels, k: &Mock, side: f32, edge: f32, theta: f32, now: f32) {
    let (m, px, col, top) = (k.m, |x: f32, y: f32| k.p(x, y), GEMS[LINE], TOP);
    let skew = theta.sin() / 122f32.to_radians().sin();
    let far = edge - side * 99.0 * theta.cos();
    let (t0, t1, b0, b1) = (top + 2.0, top + 2.0 + 20.0 * skew, 516.0, 516.0 + 14.0 * skew); // the drawer stays below them
    let q = |f: f32, v: f32| {
        let (ty, by) = (t0 + (t1 - t0) * f, b0 + (b1 - b0) * f);
        px(edge + (far - edge) * f, ty + (by - ty) * v)
    };
    draw_triangle(q(0.0, 0.0), q(1.0, 0.0), q(1.0, 1.0), DOOR_FACE);
    draw_triangle(q(0.0, 0.0), q(1.0, 1.0), q(0.0, 1.0), DOOR_FACE);
    light(&[q(0.0, 0.0), q(1.0, 0.0), q(1.0, 1.0), q(0.0, 1.0), q(0.0, 0.0)], 1.0, col, 0.7, m);
    if (q(1.0, 0.0).x - q(0.0, 0.0).x).abs() < 10.0 * m {
        return;
    }
    dotted(&[q(0.16, 0.05), q(0.84, 0.05), q(0.84, 0.95), q(0.16, 0.95), q(0.16, 0.05)], 5.0 * m, 1.0 * m, fade(SILVER_PALE, 0.4));
    if theta.cos() < 0.0 {
        let th = vec2(side * 5.0 * m, 2.0 * m);
        light(&[q(1.0, 0.0), q(1.0, 0.0) + th, q(1.0, 1.0) + th, q(1.0, 1.0)], 1.0, col, 0.4, m);
        for v in [0.12, 0.88] {
            let h = q(0.0, v);
            draw_rectangle(h.x - 3.0 * m, h.y - 7.0 * m, 6.0 * m, 14.0 * m, fade(SILVER_PALE, 0.8));
        }
        // a tall arched mirror, its shine, a heart at its crown
        let (a, b) = (q(0.3, 0.22), q(0.72, 0.22));
        let (lo, hi) = if a.x < b.x { (0.3, 0.72) } else { (0.72, 0.3) };
        let crown = (a + b) / 2.0;
        let rw = (b.x - a.x).abs() / 2.0;
        let mut mirror = vec![q(lo, 0.62), q(lo, 0.22)];
        mirror.extend(arc(crown, rw, rw * 1.1, PI, TAU, 12));
        mirror.extend([q(hi, 0.22), q(hi, 0.62), q(lo, 0.62)]);
        jw.glow(q(0.5, 0.4), 22.0 * m, fade(MOON_PALE, 0.14 + 0.05 * (now * 1.3 + side).sin()));
        light(&mirror, 1.0, SILVER, 0.75, m);
        let (sx0, sx1, y0) = (q(lo, 0.5).x, q(hi, 0.5).x, q(0.5, 0.5).y);
        for (k0, k1, al) in [(0.15, 0.45, 0.35), (0.35, 0.7, 0.22)] {
            light(&[vec2(sx0 + (sx1 - sx0) * k0, y0 + 10.0 * m), vec2(sx0 + (sx1 - sx0) * k1, y0 - 18.0 * m)], 1.0, WHITE, al, m);
        }
        let hc = crown - vec2(0.0, rw * 1.1 + 6.0 * m);
        let heart: Vec<Vec2> = (0..=24)
            .map(|j| {
                let t = j as f32 / 24.0 * TAU;
                hc + vec2(16.0 * t.sin().powi(3) * 0.28, -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos()) * 0.28) * m
            })
            .collect();
        light(&heart, 1.0, PINK, 0.8, m);
        // a hook below it, a bead necklace swaying from it, with a gold bead
        let hook = q(0.5, 0.74);
        light(&arc(hook + vec2(0.0, 3.0 * m), 3.0 * m, 3.0 * m, PI, TAU * 0.98, 8), 1.0, SILVER, 0.85, m);
        let sway = (now * 1.2 + side).sin() * 2.0 * m;
        let neck: Vec<Vec2> = (0..=10)
            .map(|j| {
                let t = j as f32 / 10.0 * PI;
                hook + vec2(t.cos() * 8.0 * m + sway * t.sin(), t.sin() * 16.0 * m + 2.0 * m)
            })
            .collect();
        dotted_ring(&neck, 3.6 * m, 1.4 * m, fade(PINK, 0.9));
        dot(neck[5] + vec2(0.0, 4.0 * m), 2.4 * m, STAR_GOLD);
    } else {
        // outside: a carved four-point star, and a knob by the meeting edge with its tassel
        let sc = q(0.5, 0.32);
        let w = (q(0.6, 0.32).x - sc.x).abs().max(1.0 * m);
        let h = vec2(0.0, 20.0 * m);
        light(&[sc - h, sc + vec2(w * 0.4, -w * 0.4), sc + vec2(w, 0.0), sc + vec2(w * 0.4, w * 0.4), sc + h, sc - vec2(w * 0.4, -w * 0.4), sc - vec2(w, 0.0), sc - vec2(w * 0.4, w * 0.4), sc - h], 1.0, SILVER, 0.7, m);
        let knob = q(0.88, 0.5);
        dot(knob, 3.5 * m, fade(SILVER_PALE, 0.95));
        let sway = (now * 1.4 + side).sin() * 2.0 * m;
        light(&[knob, knob + vec2(sway, 14.0 * m)], 1.0, PINK, 0.8, m);
        let tc = knob + vec2(sway, 20.0 * m);
        light(&[tc - vec2(0.0, 6.0 * m), tc + vec2(4.0 * m, 4.0 * m), tc - vec2(4.0 * m, -4.0 * m), tc - vec2(0.0, 6.0 * m)], 1.0, PINK, 0.8, m);
    }
}

/// The cabinet in light: the body under a concave crown with scroll curls and orb finials, the moon medallion and
/// star at the peak, the beading, the pink valance, the rail and its spare hangers, the drawer and the curled feet.
fn cabinet(jw: &Jewels, k: &Mock, now: f32) {
    let (m, px, col) = (k.m, |x: f32, y: f32| k.p(x, y), GEMS[LINE]);
    let (l, r, top, bot) = (L, R, TOP, BOT);
    let bez = |a: Vec2, c: Vec2, b: Vec2, n: usize| -> Vec<Vec2> { (0..=n).map(|i| i as f32 / n as f32).map(|f| a.lerp(c, f).lerp(c.lerp(b, f), f)).collect() };
    // Start each scroll on the cabinet shoulder, then curl toward its centre.
    let curl = |shoulder: Vec2, side: f32, rr: f32| -> Vec<Vec2> {
        (0..=14)
            .map(|i| {
                let t = i as f32 / 14.0 * 1.6 * PI;
                let rad = rr * (1.0 - 0.45 * i as f32 / 14.0);
                shoulder + vec2(side * t.sin() * rad, t.cos() * rad - rr)
            })
            .collect()
    };
    // The feet keep the old centred curl, which stays below the base line.
    let foot = |c: Vec2, side: f32, rr: f32| -> Vec<Vec2> {
        (0..=14)
            .map(|i| {
                let t = i as f32 / 14.0 * 1.6 * PI;
                let rad = rr * (1.0 - 0.45 * i as f32 / 14.0);
                c + vec2(side * t.cos() * rad, -t.sin() * rad)
            })
            .collect()
    };
    jw.glow(px(195.0, 360.0), 210.0 * m, fade(col, 0.12));
    let mut body = vec![px(l, bot), px(l, top)];
    body.extend(bez(px(l, top), px(150.0, top - 4.0), px(195.0, 104.0), 16));
    body.extend(bez(px(195.0, 104.0), px(240.0, top - 4.0), px(r, top), 16));
    body.extend([px(r, bot), px(l, bot)]);
    light(&body, 1.0, col, 0.9, m);
    for (side, x) in [(-1.0f32, l), (1.0, r)] {
        light(&curl(px(x, top), side, 10.0 * m), 1.0, col, 0.8, m);
        ring(px(x, top - 26.0), 4.0 * m, 1.3 * m, fade(SILVER_PALE, 0.9));
    }
    let mut inlay = vec![px(l + 8.0, bot - 46.0), px(l + 8.0, top + 4.0)];
    inlay.extend(bez(px(l + 8.0, top + 4.0), px(152.0, top), px(195.0, 116.0), 14));
    inlay.extend(bez(px(195.0, 116.0), px(238.0, top), px(r - 8.0, top + 4.0), 14));
    inlay.push(px(r - 8.0, bot - 46.0));
    dotted_ring(&inlay, 6.0 * m, 1.0 * m, fade(SILVER_PALE, 0.45));
    let crest = px(195.0, 140.0);
    light(&arc(crest, 15.0 * m, 15.0 * m, 0.0, TAU, 24), 1.0, SILVER, 0.8, m);
    dotted(&arc(crest, 20.0 * m, 20.0 * m, 0.0, TAU, 30), 4.0 * m, 1.1 * m, fade(SILVER_PALE, 0.6));
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), crest, 18.0 * m, fade(MOON_GLOW, 0.95));
    ring(px(195.0, 96.0), 4.0 * m, 1.3 * m, fade(SILVER_PALE, 0.9));
    jw.glow(px(195.0, 82.0), 18.0 * m, fade(STAR_GOLD, 0.35));
    icon::draw(Icon::Sparkle, px(195.0, 82.0), 20.0 * m * (0.85 + 0.15 * (now * 2.0).sin()), STAR_GOLD);
    let (v0, v1, vy) = (l + 10.0, r - 10.0, top + 14.0);
    let w = (v1 - v0) / 6.0;
    for j in 0..6 {
        let x0 = v0 + w * j as f32;
        light(&arc(px(x0 + w / 2.0, vy), w / 2.0 * m, 9.0 * m, 0.0, PI, 10), 1.0, PINK, 0.75, m);
        dot(px(x0, vy), 2.0 * m, fade(PINK, 0.9));
    }
    dot(px(v1, vy), 2.0 * m, fade(PINK, 0.9));
    light(&[px(v0, vy), px(v1, vy)], 1.0, PINK, 0.4, m);
    light(&[px(l + 12.0, 206.0), px(r - 12.0, 206.0)], 1.0, SILVER, 0.75, m);
    for x in [120.0, 270.0] {
        light(&[px(x - 12.0, 222.0), px(x, 214.0), px(x + 12.0, 222.0)], 1.0, SILVER, 0.4, m);
        light(&[px(x, 214.0), px(x, 206.0)], 1.0, SILVER, 0.4, m);
    }
    light(&[px(l, 516.0), px(r, 516.0)], 1.0, col, 0.55, m);
    for x in [140.0, 250.0] {
        dot(px(x, 538.0), 3.0 * m, fade(SILVER_PALE, 0.9));
    }
    let kh = px(195.0, 535.0);
    ring(kh, 3.2 * m, 1.1 * m, fade(STAR_GOLD, 0.9));
    light(&[kh + vec2(0.0, 3.0 * m), kh + vec2(0.0, 9.0 * m)], 1.0, STAR_GOLD, 0.8, m);
    for (side, x) in [(-1.0f32, l + 6.0), (1.0, r - 6.0)] {
        light(&foot(px(x, bot + 10.0), -side, 7.0 * m), 1.0, col, 0.75, m);
    }
}

/// The wardrobe. A change saves at once; the doors show it.
pub fn draw(kit: &Kit, ui: &mut WardrobeUi, me: &mut Bumbleina, swish: &mut super::swish::SwishUi, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    let wear = worn_index(me).unwrap_or(0);
    let (prev, changed) = ui.change;
    let since = (get_time() - changed) as f32;
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the wardrobe", true, None);

    stage::part(1, k.r(20.0, 70.0, 350.0, 540.0));
    cabinet(jw, &k, now);
    // her, inside, on a dotted cloud: the old outfit until the doors hide the swap
    let fig = k.r(108.0, 214.0, 174.0, 300.0);
    for (dx, rx) in [(-34.0, 26.0), (0.0, 34.0), (34.0, 26.0)] {
        dotted(&arc(px(195.0 + dx, 506.0), rx * m, 8.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    let shown = if since < SWAP { prev } else { wear };
    chibi::draw(Art::outfit(shown).unwrap_or_default(), Act::Create, fig);
    let theta = door_angle(since).to_radians();
    for (side, edge) in [(-1.0f32, L), (1.0, R)] {
        door(jw, &k, side, edge, theta, now);
    }
    // while they're shut: a cream line of light down the seam, a glow swelling, sparkles slipping out of the crack
    if since > SHUT * 0.8 && since < OPEN + 0.15 {
        let u = ((since - SHUT * 0.8) / (OPEN + 0.15 - SHUT * 0.8)).clamp(0.0, 1.0);
        let glow = (u * PI).sin();
        jw.glow(px(195.0, 360.0), 120.0 * m, fade(CREAM_GLOW, 0.5 * glow));
        light(&[px(195.0, TOP + 4.0), px(195.0, 514.0)], 1.0, CREAM, glow, m);
        for j in 0..8 {
            let v = (u * 1.6 + j as f32 * 0.13) % 1.0;
            let q = px(195.0 + (j as f32 * 2.4).sin() * 30.0 * v, 200.0 + j as f32 * 40.0 - 20.0 * v);
            icon::draw(Icon::Sparkle, q, 10.0 * m * glow * (1.0 - v), if j % 3 == 0 { STAR_GOLD } else { SILVER_PALE });
        }
    }
    // as they open, a ring of twelve sparkles bursts out round her
    if since > OPEN && since < DONE + 0.4 {
        let u = ((since - OPEN) / (DONE + 0.4 - OPEN)).min(1.0);
        for j in 0..12 {
            let a = j as f32 / 12.0 * TAU + u;
            let q = fig.center() + vec2(a.cos() * 0.8, a.sin() * 1.1) * (40.0 + 90.0 * ease(u)) * m;
            icon::draw(Icon::Sparkle, q, 12.0 * m * (1.0 - u), if j % 3 == 0 { STAR_GOLD } else { SILVER_PALE });
        }
    }
    text(Style::Heading.px(22.0 * m).tint(WHITE), OUTFITS[shown].0, px(195.0, 598.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(OK_GREEN), "wearing \u{2728}", px(195.0, 620.0), 0.5);

    // the tray: every outfit on its hanger; one not hers yet is a constellation and stays put (not sewn yet, #913/#445)
    let target = k.r(96.0, 120.0, 198.0, 450.0);
    let owns = |i: usize| OUTFITS[i].1.is_some() && save.owns_outfit(i as u8);
    let used = swish::tray(swish, jw, &k, 21, OUTFITS.len(), target, &owns, &|i, c, a, held| {
        if wear == i && !held {
            jw.glow(c, 40.0 * m, fade(OK_GREEN, 0.25));
        }
        hanger(jw, c, if held { a } else { 1.0 }, if held { 1.0 } else { a }, OUTFITS[i].1.filter(|_| owns(i)), m, now);
        if !held && a > 0.0 {
            let tint = if owns(i) { CREAM } else { LABEL };
            text(Style::Small.px(11.0 * m).fit(OUTFITS[i].0, 70.0 * m).tint(tint), OUTFITS[i].0, c + vec2(0.0, 50.0 * m), 0.5);
            if !owns(i) {
                icon::draw(Icon::Sparkle, c + vec2(18.0, -20.0) * m, 10.0 * m, STAR_GOLD);
                text(Style::Caption.px(12.0f32.max(12.0 * m)).tint(WHITE), if i == shop::FIRST_LIGHT as usize { "sets" } else if OUTFITS[i].1.is_some() { "moth tailor" } else { "soon" }, c + vec2(0.0, 63.0 * m), 0.5);
            }
        }
    });
    match used {
        Some(i) if OUTFITS[i].1.is_none() => why_not("still being sewn \u{2728} coming later"),
        Some(i) if !save.owns_outfit(i as u8) => {
            let go = super::moth::outfit_go(save, i);
            if go.is_some() {
                ui.fetch = Some(i);
            }
            why_not_go(super::moth::outfit_hint_for(save, i), go, "swap-back")
        }
        // a new drop waits until the doors have opened
        Some(i) if i != wear && since > DONE => {
            ui.change = (wear, get_time());
            (me.worn, me.outfit) = (Some(i as u8), i as u8); // the chibi art comes from `chibi::Art::worn(&me)`
            save.meet(me.clone());
            store.write(save);
        }
        _ => {}
    }
    back.then_some(Event::Back)
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::copy::Pronouns;

    #[test]
    fn the_doors_shut_hide_the_swap_and_open() {
        assert_eq!(door_angle(0.0), 122.0, "open when the outfit drops");
        assert_eq!(door_angle(SHUT), 0.0);
        const { assert!(SHUT < SWAP && SWAP < OPEN, "she changes while they're shut") };
        assert_eq!(door_angle(SWAP), 0.0);
        assert_eq!(door_angle(DONE), 122.0, "open again on the new outfit");
        assert!(OUTFITS.iter().zip(Art::OUTFITS).all(|(o, a)| o.1 == Some(a)), "the tray's starters are the outfits she can wear");
    }

    #[test]
    fn first_light_is_named_by_index_and_unsewn_picks_fall_back_to_the_title() {
        let b = |worn, pronouns| Bumbleina { worn, pronouns, ..Bumbleina::default() };
        let first = b(Some(coven_meta::shop::FIRST_LIGHT), Pronouns::she_her());
        assert_eq!((name_of(&first), worn_index(&first)), ("first light", Some(6)));
        assert_eq!(name_of(&b(None, Pronouns::she_her())), "star dress");
        assert_eq!(name_of(&b(None, Pronouns::he_him())), "prince coat");
        for w in [3, 9] {
            assert_eq!(name_of(&b(Some(w), Pronouns::he_him())), "prince coat", "{w}");
        }
    }
}
