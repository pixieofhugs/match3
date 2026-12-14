//! Design prototype for #858 (branch design-par): par, the kinder sky on retry, the short first focus.
//! SIGILS_PAR=a|b picks the par take, SIGILS_PARWIN=1 shows Win with par beaten, SIGILS_KIND=1 shows a retry
//! with the kinder sky, SIGILS_FIRSTBANK=1 shows the first-ever BankEmpty.
use super::*;

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty() && v != "0")
}
pub(crate) fn take() -> Option<char> {
    if kind() { return None; } // a kinder sky has no par: the easier board can't earn the brighter seed
    env("SIGILS_PAR").and_then(|v| v.chars().next())
}
pub(crate) fn par_won() -> bool { env("SIGILS_PARWIN").is_some() }
/// SIGILS_KIND=on: this try is a kinder sky. SIGILS_KIND=offer: Lose offers one.
pub(crate) fn kind() -> bool { env("SIGILS_KIND").is_some_and(|v| v != "offer") }
/// SIGILS_KIND=clouds: the kinder sky blows a third of the gloom clouds away instead of tucking in gifts.
pub(crate) fn kind_clouds() -> bool { env("SIGILS_KIND").is_some_and(|v| v == "clouds") }

/// A kinder sky, take 2: she blows every third gloom cloud away (the topmost first), leaving a fresh gem, so the
/// level's cloud goal really is smaller. The cleared cells go in GIFTS for LevelStart's puff.
pub(crate) fn clear(cells: &mut [coven_core::Cell]) {
    use coven_core::Cell;
    let clouds: Vec<usize> = (0..cells.len()).filter(|&i| matches!(cells[i], Cell::Cloud(_))).collect();
    let mut got = Vec::new();
    for (k, &i) in clouds.iter().enumerate() {
        if k % 3 == 0 {
            cells[i] = Cell::Gem((jewel::hash(i as u32, 77) * 5.0) as u8 % 5);
            got.push(i);
        }
    }
    GIFTS.with(|g| *g.borrow_mut() = got);
}
pub(crate) fn kind_offer() -> bool { env("SIGILS_KIND").is_some_and(|v| v == "offer") }

thread_local! {
    /// The cells her gifts were tucked into, for LevelStart's glow.
    pub static GIFTS: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A kinder sky: she tucks three power pieces (row, column, bomb) into the dealt board, spread out, each keeping
/// its gem's colour. Visible, announced, never a refill bias.
pub(crate) fn tuck(cells: &mut [coven_core::Cell], w: usize) {
    use coven_core::{Cell, Power};
    let h = cells.len() / w;
    let spots = [(1, h / 3), (w - 2, h / 2), (w / 2, 2 * h / 3)];
    let mut got = Vec::new();
    for (k, (x, y)) in spots.into_iter().enumerate() {
        // the nearest plain gem to the spot
        let Some(i) = (0..cells.len()).filter(|&i| matches!(cells[i], Cell::Gem(_))).min_by_key(|&i| (i % w).abs_diff(x) + (i / w).abs_diff(y)) else { continue };
        if let Cell::Gem(c) = cells[i] {
            cells[i] = Cell::Special(c, [Power::Row, Power::Col, Power::Bomb][k]);
            got.push(i);
        }
    }
    GIFTS.with(|g| *g.borrow_mut() = got);
}

/// The kinder sky's dawn: a warm rose-peach light rising from the bottom of the screen, behind everything.
pub(crate) fn dawn() {
    let (w, h) = (screen_width(), screen_height());
    let warm = Color::new(1.0, 0.68, 0.62, 0.30);
    let clear = Color::new(0.85, 0.6, 0.85, 0.0);
    // one soft gradient quad, bottom edge warm, fading out by 55% up
    super::quad(vec2(0.0, h), vec2(w, h), vec2(w, h * 0.45), vec2(0.0, h * 0.45), warm, clear);
}

/// The offer's charm face: a little sun rising out of a cloud.
pub(crate) fn kind_face(jw: &Jewels, c: Vec2, r: f32, now: f32) {
    let sun = c + vec2(0.18 * r, -0.2 * r);
    jw.glow(sun, 0.9 * r, fade(GLOW_GOLD, 0.45));
    draw_circle(sun.x, sun.y, 0.3 * r, Color::new(1.0, 0.82, 0.5, 1.0));
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + now * 0.3;
        let (p0, p1) = (sun + Vec2::from_angle(a) * 0.4 * r, sun + Vec2::from_angle(a) * 0.55 * r);
        draw_line(p0.x, p0.y, p1.x, p1.y, 0.06 * r, fade(CREAM, 0.8));
    }
    jw.cloud(c + vec2(-0.08 * r, 0.22 * r), 0.55 * r, 1, now, 81);
}
pub(crate) fn first_bank() -> bool { env("SIGILS_FIRSTBANK").is_some() }

/// The level's par: the Fair bot's mean moves left.
pub(crate) fn par(level: usize) -> u32 {
    coven_meta::level_pay::LEVEL_PAY.get(level.wrapping_sub(1)).map_or(0, |p| p.left)
}

/// A seed drawn in light: a teardrop outline with a sparkle, gold when it is still yours.
pub(crate) fn seed(jw: &Jewels, at: Vec2, s: f32, lit: bool, now: f32, m: f32) {
    let col = if lit { GLOW_GOLD } else { fade(SILVER, 0.45) };
    if lit {
        jw.glow(at, s * 2.2, fade(GLOW_GOLD, 0.35 + 0.1 * (now * 2.2).sin()));
    }
    let pts: Vec<Vec2> = (0..=24).map(|i| {
        let a = i as f32 / 24.0 * TAU;
        // a teardrop: round at the bottom, pointed at the top
        let w = 0.62 * (1.0 - 0.45 * (a.cos() * 0.5 + 0.5).powi(2));
        at + vec2(a.sin() * w * s, -a.cos() * s)
    }).collect();
    for w in pts.windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, col);
    }
    draw_line(at.x, at.y + 0.55 * s, at.x, at.y - 0.35 * s, 1.0 * m, fade(col, 0.7));
    if lit {
        jewel::sparkle(at + vec2(0.55 * s, -0.75 * s), 0.45 * s * (0.8 + 0.2 * (now * 3.0).sin()), 0.0, WHITE);
    }
}

/// Take A: the tide mark. Gold ticks through the moves orb's rim (radius `r` about `c`) at par height, like a
/// measuring line on glass, and the seed hanging under the orb. Keep the mana above the ticks to keep it bright.
pub(crate) fn tide(jw: &Jewels, c: Vec2, r: f32, frac: f32, lit: bool, now: f32, m: f32) {
    let y = c.y + r - 2.0 * r * frac.clamp(0.0, 1.0);
    let h = (r * r - (y - c.y).powi(2)).max(0.0).sqrt();
    let col = if lit { GLOW_GOLD } else { fade(SILVER, 0.5) };
    let (inn, out) = (0.16 * r, 0.24 * r + 6.0 * m);
    for sx in [-1.0f32, 1.0] {
        let edge = vec2(c.x + sx * h, y);
        let dir = (edge - c).normalize_or_zero();
        let (p0, p1) = (edge - dir * inn, edge + dir * out);
        if lit {
            jw.glow(edge, 8.0 * m, fade(GLOW_GOLD, 0.35));
        }
        draw_line(p0.x, p0.y, p1.x, p1.y, 2.2 * m, col);
    }
    // the seed hangs on a short thread under the orb
    let top = c.y + r + 0.24 * r + 6.0 * m;
    let ss = (0.2 * r).max(7.0 * m);
    draw_line(c.x, top, c.x, top + 4.0 * m, 1.0 * m, fade(col, 0.7));
    seed(jw, vec2(c.x, top + 4.0 * m + ss), ss, lit, now, m);
}

/// Take B: a cream chip under the title, the seed and how many to keep.
pub(crate) fn chip(jw: &Jewels, c: Vec2, par: u32, now: f32, m: f32) {
    let label = format!("keep {par}");
    let w = measure(Style::Label.px(13.0 * m), &label) + 40.0 * m;
    let r = Rect::new(c.x - w / 2.0, c.y - 12.0 * m, w, 24.0 * m);
    rrect_fill(r, 12.0 * m, |_| fade(GLOW_GOLD, 0.16));
    seed(jw, vec2(r.x + 16.0 * m, c.y), 8.0 * m, true, now, m);
    text(Style::Label.px(13.0 * m).tint(CREAM), &label, vec2(r.x + 28.0 * m + (w - 40.0 * m) / 2.0, c.y + 1.0 * m), 0.5);
}


/// Take R: the par ring. A gold ring round the whole spell circle (radius `r` about `c`), outside its silver
/// rings. It holds the moves you can spend before dropping under par: full at the start, draining clockwise from
/// the top as you cast, gone (a faint silver track) once you're under par. `f` is (left − par) / (moves − par).
pub(crate) fn ring(jw: &Jewels, c: Vec2, r: f32, f: f32, now: f32, m: f32) {
    let f = f.clamp(0.0, 1.0);
    let arc = |sweep: f32, w: f32, col: Color| draw_arc(c.x, c.y, 128, r - w / 2.0, -90.0, w, sweep.to_degrees(), col);
    // the track it drains along
    arc(TAU, 1.0 * m, if f > 0.0 { fade(GLOW_GOLD, 0.22) } else { fade(SILVER, 0.18) });
    if f <= 0.0 {
        return;
    }
    let breathe = 0.85 + 0.15 * (now * 1.6).sin();
    jw.glow(c, r * 1.12, fade(GLOW_GOLD, 0.07 * breathe));
    let sweep = TAU * f;
    arc(sweep, 6.0 * m, fade(GLOW_GOLD, 0.3 * breathe));
    arc(sweep, 2.6 * m, GLOW_GOLD);
    arc(sweep, 0.9 * m, WHITE);
    // a star at the draining end, as the goal arcs have at their filling ends
    let tip = c + Vec2::from_angle(-TAU / 4.0 + sweep) * (r - 1.3 * m);
    jw.glow(tip, 12.0 * m, fade(GLOW_GOLD, 0.8));
    jewel::sparkle(tip, 5.0 * m, now * 90.0, WHITE);
}

/// The bonus the par ring pays, as one more reward beside the goals: a seed in a gold ring, "bonus" under it.
pub(crate) fn bonus(jw: &Jewels, at: Vec2, now: f32, m: f32) {
    jw.glow(at, 26.0 * m, fade(GLOW_GOLD, 0.25 + 0.08 * (now * 2.0).sin()));
    draw_circle(at.x, at.y, 19.0 * m, OUTLINE);
    draw_circle_lines(at.x, at.y, 19.0 * m, 2.2 * m, GLOW_GOLD);
    icon::draw(Icon::Seeds, at, 26.0 * m, WHITE);
    jewel::sparkle(at + vec2(14.0 * m, -14.0 * m), 4.5 * m * (0.8 + 0.2 * (now * 3.0).sin()), 0.0, WHITE);
    text(Style::Small.px(11.0 * m).tint(GLOW_GOLD), "bonus", at + vec2(0.0, 32.0 * m), 0.5);
}
