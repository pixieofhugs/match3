//! The game's one icon set (#402): every sigil, close, back, tick, chevron and moon is drawn by `draw`, so changing an
//! icon here changes every screen it is on. A sigil (#218) is a gem shape in its colour with a white glyph from the
//! polish page's `GLYPH` table (a 60-unit box centred on 0,0); the line icons are 24-unit SVG paths; the moon is the
//! board border's. A guard test (`app/tests/icons_only_in_kit.rs`) keeps hand-drawn shapes from growing elsewhere.
use crate::jewel::{draw_circle, draw_circle_lines, sparkle, Jewels, GEMS, LIGHT, SHAPES};
use macroquad::prelude::*;
use crate::stage::{draw_ellipse, draw_line, draw_rectangle, draw_triangle};
use crate::ui::text::{text, Drop, Style};
use crate::ui::theme::{fade, mix, ART_OUTLINE, CREAM, CREAM_GLOW, CREAM_PALE, GLOW_LAVENDER, LAMP, NIGHT_DISC, SILVER};
pub use coven_meta::body_charm::Glyph;
use std::f32::consts::TAU;

/// What each gem means, as an index into `GEMS`/`LIGHT`/`SHAPES` (design/ui/README.md, "What the gems mean").
pub struct Gem;
impl Gem {
    pub const ROSE: usize = 0;
    pub const AMBER: usize = 1;
    pub const SUN: usize = 2;
    pub const MINT: usize = 3;
    pub const SKY: usize = 4;
    pub const VIOLET: usize = 5;
    /// Seeds are always the mint hexagon.
    pub const SEEDS: usize = Gem::MINT;
    /// Energy and love are rose.
    pub const ENERGY: usize = Gem::ROSE;
    pub const FOCUS: usize = Gem::SKY;
    /// Locked or "soon".
    pub const LOCKED: usize = Gem::VIOLET;
}

/// How much of a moon is lit: `lit` 0 is new (a dark disc) up to 4, full; the lit side is the right, or the left if `waning`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Phase {
    pub lit: u8,
    pub waning: bool,
}
impl Phase {
    pub const NEW: Phase = Phase { lit: 0, waning: false };
    /// Lit on the left, as the menus' crescent always was.
    pub const CRESCENT: Phase = Phase { lit: 1, waning: true };
    pub const HALF: Phase = Phase { lit: 2, waning: true };
    pub const FULL: Phase = Phase { lit: 4, waning: false };
}
/// The glow the menus' moons wear (a moon's `tint`).
pub const MOON_GLOW: Color = GLOW_LAVENDER.with_alpha(0.45);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Moves,
    Seeds,
    Energy,
    Focus,
    Locked,
    Herbarium,
    Journal,
    Cascade,
    PlayTime,
    Wardrobe,
    Gift,
    Feed,
    Settings,
    Pause,
    Play,
    Close,
    Back,
    Tick,
    Chevron,
    Music,
    Sound,
    Buzz,
    Sparkle,
    Moon(Phase),
}
use Icon::*;
pub const ALL: [Icon; 27] = [
    Moves, Seeds, Energy, Focus, Locked, Herbarium, Journal, Cascade, PlayTime, Wardrobe, Gift, Feed, Settings, Pause, Play, Close, Back, Tick, Chevron, Music, Sound, Buzz, Sparkle,
    Moon(Phase::NEW), Moon(Phase::CRESCENT), Moon(Phase::HALF), Moon(Phase::FULL),
];

/// Draws `icon` centred on `at`, `size` px across. `tint` colours a line icon and a sigil's glyph (white in the set);
/// on a moon it is the glow round it, alpha included.
pub fn draw(icon: Icon, at: Vec2, size: f32, tint: Color) {
    match icon {
        Close | Back | Tick | Chevron | Music | Sound | Buzz => line_icon(icon, at, size, tint),
        // moves are the board's own moon-blue mana orb, small; the bank has no cap, so it sits at 0.62
        Moves => {
            let k = size / 34.0;
            Jewels::new().glow(at, 16.0 * k, fade(LIGHT[Gem::SKY], 0.45));
            crate::screens::mana_orb(at, 14.0 * k, 0.62, get_time() as f32, 0.0, 0.42 * k);
        }
        Sparkle => sparkle(at, size / 2.0, 0.0, tint),
        Moon(p) => moon(at, size / 2.0, p, tint),
        _ => sigil(icon, at, size, tint),
    }
}

/// The gem a sigil wears.
fn gem(i: Icon) -> usize {
    match i {
        Energy | Gift | Play => Gem::ENERGY,
        Journal | Feed | Cascade => Gem::AMBER,
        Seeds | Herbarium => Gem::SEEDS,
        Focus | Settings | Pause | PlayTime => Gem::FOCUS,
        _ => Gem::LOCKED, // locked, wardrobe
    }
}

/// A cubic Bézier from `a` to `d`, as points after `a`.
fn cubic(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> impl Iterator<Item = (f32, f32)> {
    (1..=8).map(move |i| {
        let t = i as f32 / 8.0;
        let u = 1.0 - t;
        let f = |p: f32, q: f32, r: f32, s: f32| u * u * u * p + 3.0 * u * u * t * q + 3.0 * u * t * t * r + t * t * t * s;
        (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
    })
}
/// A path from `start` through cubic segments (control, control, end).
fn curves(start: (f32, f32), segs: &[[(f32, f32); 3]]) -> Vec<(f32, f32)> {
    let mut pts = vec![start];
    for s in segs {
        let a = *pts.last().unwrap();
        pts.extend(cubic(a, s[0], s[1], s[2]));
    }
    pts
}
fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let cs = [(x + w - r, y + r, -0.25), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 0.25), (x + r, y + r, 0.5)];
    cs.iter().flat_map(|&(cx, cy, a0)| (0..=4).map(move |i| (a0 + i as f32 / 16.0) * TAU).map(move |a| (cx + r * a.cos(), cy + r * a.sin()))).collect()
}

type Path = Vec<(f32, f32)>;
/// The glyph as (stroked polylines with widths, filled polygons), in the 60-unit box.
fn glyph(i: Icon) -> (Vec<(Path, f32)>, Vec<Path>) {
    let line = |p: &[(f32, f32)], w: f32| (p.to_vec(), w);
    match i {
        Seeds => (
            vec![(curves((0.0, 10.0), &[[(-8.0, 4.0), (-8.0, -6.0), (0.0, -10.0)], [(8.0, -6.0), (8.0, 4.0), (0.0, 10.0)]]), 3.0), line(&[(0.0, -10.0), (0.0, 4.0)], 2.4)],
            vec![],
        ),
        Energy => (
            vec![],
            vec![curves(
                (0.0, 9.0),
                &[[(-12.0, 0.0), (-10.0, -10.0), (-4.0, -10.0)], [(-1.0, -10.0), (0.0, -7.0), (0.0, -6.0)], [(0.0, -7.0), (1.0, -10.0), (4.0, -10.0)], [(10.0, -10.0), (12.0, 0.0), (0.0, 9.0)]],
            )],
        ),
        Focus => (
            vec![
                line(&[(-7.0, -9.0), (7.0, -9.0)], 2.8),
                line(&[(-7.0, 9.0), (7.0, 9.0)], 2.8),
                (curves((-6.0, -9.0), &[[(-6.0, -2.0), (6.0, 2.0), (6.0, 9.0)]]), 2.8),
                (curves((6.0, -9.0), &[[(6.0, -2.0), (-6.0, 2.0), (-6.0, 9.0)]]), 2.8),
            ],
            vec![],
        ),
        Locked => {
            let mut shackle = vec![(-5.0, -2.0)];
            shackle.extend((0..=8).map(|k| TAU / 2.0 + TAU / 2.0 * k as f32 / 8.0).map(|a| (5.0 * a.cos(), -6.0 + 5.0 * a.sin())));
            shackle.push((5.0, -2.0));
            (vec![(shackle, 2.8)], vec![rounded_rect(-7.5, -2.0, 15.0, 11.0, 3.0)])
        }
        Herbarium => (vec![(curves((-8.0, 8.0), &[[(-8.0, -4.0), (0.0, -10.0), (9.0, -9.0)], [(10.0, 0.0), (4.0, 8.0), (-8.0, 8.0)]]), 2.8), line(&[(-8.0, 8.0), (4.0, -4.0)], 2.2)], vec![]),
        Journal => {
            let mut book = curves((0.0, -6.0), &[[(-4.0, -9.0), (-9.0, -9.0), (-11.0, -8.0)]]);
            book.extend(curves((-11.0, 7.0), &[[(-9.0, 6.0), (-4.0, 6.0), (0.0, 9.0)], [(4.0, 6.0), (9.0, 6.0), (11.0, 7.0)]]));
            book.extend(curves((11.0, -8.0), &[[(9.0, -9.0), (4.0, -9.0), (0.0, -6.0)]]));
            (vec![(book, 2.6), line(&[(0.0, -6.0), (0.0, 9.0)], 2.6)], vec![])
        }
        // three chevrons falling, one after another
        Cascade => (vec![line(&[(-7.0, -10.0), (0.0, -4.0), (7.0, -10.0)], 2.8), line(&[(-7.0, -3.0), (0.0, 3.0), (7.0, -3.0)], 2.8), line(&[(-7.0, 4.0), (0.0, 10.0), (7.0, 4.0)], 2.8)], vec![]),
        // a moon-dial: a ring with clock hands
        PlayTime => {
            let ring: Vec<(f32, f32)> = (0..=24).map(|k| k as f32 * TAU / 24.0).map(|a| (10.0 * a.cos(), 10.0 * a.sin())).collect();
            (vec![(ring, 2.6), line(&[(0.0, -6.0), (0.0, 0.0), (4.5, 3.0)], 2.6)], vec![])
        }
        Wardrobe => (
            vec![line(&[(-4.0, -10.0), (-3.0, -4.0), (-10.0, 9.0), (10.0, 9.0), (3.0, -4.0), (4.0, -10.0)], 2.6), line(&[(-3.0, -4.0), (3.0, -4.0)], 2.6)],
            vec![],
        ),
        Gift => {
            let mut bx = rounded_rect(-9.0, -3.0, 18.0, 12.0, 2.0);
            bx.push(bx[0]);
            (
                vec![
                    (bx, 2.6),
                    line(&[(0.0, -3.0), (0.0, 9.0)], 2.4),
                    line(&[(-9.0, 2.0), (9.0, 2.0)], 2.4),
                    (curves((0.0, -3.0), &[[(-6.0, -11.0), (-10.0, -5.0), (0.0, -3.0)], [(10.0, -5.0), (6.0, -11.0), (0.0, -3.0)]]), 2.4),
                ],
                vec![],
            )
        }
        Feed => {
            let mut bowl = vec![(-9.0, -2.0)];
            bowl.extend(curves((9.0, -2.0), &[[(9.0, 6.0), (4.0, 10.0), (0.0, 10.0)], [(-4.0, 10.0), (-9.0, 6.0), (-9.0, -2.0)]]));
            (
                vec![
                    (bowl, 2.6),
                    (curves((-3.0, -6.0), &[[(-5.0, -8.0), (-1.0, -10.0), (-3.0, -12.0)]]), 2.0),
                    (curves((3.0, -6.0), &[[(1.0, -8.0), (5.0, -10.0), (3.0, -12.0)]]), 2.0),
                ],
                vec![],
            )
        }
        Settings => {
            let ring: Vec<(f32, f32)> = (0..=24).map(|k| k as f32 * TAU / 24.0).map(|a| (6.0 * a.cos(), 6.0 * a.sin())).collect();
            let mut v = vec![(ring, 3.4)];
            v.extend((0..8).map(|k| (k as f32 * 45.0 + 22.5).to_radians()).map(|a| (vec![(7.5 * a.sin(), -7.5 * a.cos()), (10.5 * a.sin(), -10.5 * a.cos())], 3.6)));
            (v, vec![])
        }
        Pause => (vec![line(&[(-4.0, -8.0), (-4.0, 8.0)], 3.6), line(&[(4.0, -8.0), (4.0, 8.0)], 3.6)], vec![]),
        Play => (vec![], vec![vec![(-5.0, -9.0), (9.0, 0.0), (-5.0, 9.0)]]),
        _ => (vec![], vec![]),
    }
}

/// A sigil centred on `c`, `size` px across (the page's 60-unit box), its glyph in `tint`.
fn sigil(icon: Icon, c: Vec2, size: f32, tint: Color) {
    let jw = Jewels::new();
    let k = size / 60.0;
    let at = |(x, y): (f32, f32)| c + vec2(x, y) * k;
    let g = gem(icon);
    let (col, light) = (GEMS[g], LIGHT[g]);
    let (sides, rot, scale) = SHAPES[g];
    let r = 20.0 * scale;
    let n = if sides == 0 { 40 } else { sides as usize };
    let pts: Vec<(f32, f32)> = (0..n).map(|i| (rot.to_radians() + i as f32 * TAU / n as f32).sin_cos()).map(|(s, co)| (co * r, s * r)).collect();
    let fan = |poly: &[Vec2], centre: Vec2, colr: Color| {
        for i in 0..poly.len() {
            draw_triangle(centre, poly[i], poly[(i + 1) % poly.len()], colr);
        }
    };

    // the soft glow, then the body: a radial gradient from a light tint at the top-left out to the full colour
    jw.glow(c, r * 1.45 * k, col.with_alpha(0.7));
    let focal = (-0.2 * r, -0.3 * r);
    let grad = |t: f32| {
        if t < 0.45 { mix(light, col, t / 0.45) } else { mix(col, mix(col, ART_OUTLINE, 0.25), (t - 0.45) / 0.55) }
    };
    const LAYERS: usize = 14;
    for j in 0..LAYERS {
        let s = 1.0 - j as f32 / LAYERS as f32;
        let layer: Vec<Vec2> = pts.iter().map(|&(x, y)| at((focal.0 + (x - focal.0) * s, focal.1 + (y - focal.1) * s))).collect();
        fan(&layer, at(focal), grad(s * 0.75));
    }

    // the dark outline with a thin white rim inside it (round joins)
    let ring: Vec<Vec2> = pts.iter().map(|&p| at(p)).collect();
    let stroke = |poly: &[Vec2], w: f32, colr: Color, closed: bool| {
        let segs = if closed { poly.len() } else { poly.len() - 1 };
        for i in 0..segs {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            draw_line(a.x, a.y, b.x, b.y, w, colr);
        }
        for p in poly {
            draw_circle(p.x, p.y, w / 2.0, colr);
        }
    };
    stroke(&ring, 4.0 * k, ART_OUTLINE, true);
    stroke(&ring, 1.6 * k, WHITE.with_alpha(0.9), true);

    // the glyph, bold white over a faint dark drop shadow
    let (lines, fills) = glyph(icon);
    for (dy, colr) in [(1.0, ART_OUTLINE.with_alpha(0.55)), (0.0, tint)] {
        for (p, w) in &lines {
            let poly: Vec<Vec2> = p.iter().map(|&(x, y)| at((x, y + dy))).collect();
            stroke(&poly, w * k, colr, false);
        }
        for p in &fills {
            let poly: Vec<Vec2> = p.iter().map(|&(x, y)| at((x, y + dy))).collect();
            let mid = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
            fan(&poly, mid, colr);
        }
    }

    // white four-point stars on the corners (four round the circle), small dots mid-edge on 3–4 sides
    if sides == 0 {
        for a in 0..4 {
            let a = a as f32 * TAU / 4.0;
            sparkle(at((r * a.cos(), r * a.sin())), 4.0 * k, 0.0, WHITE);
        }
    } else {
        for (i, &p) in pts.iter().enumerate() {
            sparkle(at(p), 4.2 * k, 0.0, WHITE);
            if n <= 4 {
                let q = pts[(i + 1) % n];
                let m = at(((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0));
                draw_circle(m.x, m.y, 1.8 * k, WHITE);
            }
        }
    }
    // the shine, top-left
    let sh = Vec2::from_angle(-25f32.to_radians()).rotate(vec2(-6.0, -9.0));
    let sp = at((sh.x, sh.y));
    draw_ellipse(sp.x, sp.y, 6.0 * k, 3.0 * k, -25.0, WHITE.with_alpha(0.35));
}

/// A line icon from its 24-unit SVG path, `size` px across, with round caps and joins.
fn line_icon(icon: Icon, c: Vec2, size: f32, col: Color) {
    let k = size / 24.0;
    let p = |x: f32, y: f32| c + (vec2(x, y) - 12.0) * k;
    let path = |pts: &[(f32, f32)], w: f32| {
        for s in pts.windows(2) {
            let (a, b) = (p(s[0].0, s[0].1), p(s[1].0, s[1].1));
            draw_line(a.x, a.y, b.x, b.y, w * k, col);
            draw_circle(b.x, b.y, w * k / 2.0, col);
        }
        let a = p(pts[0].0, pts[0].1);
        draw_circle(a.x, a.y, w * k / 2.0, col);
    };
    match icon {
        Close => {
            path(&[(6.0, 6.0), (18.0, 18.0)], 2.6);
            path(&[(18.0, 6.0), (6.0, 18.0)], 2.6);
        }
        Back => path(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)], 2.4),
        Chevron => path(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)], 2.4),
        Tick => path(&[(5.0, 13.0), (9.6, 18.0), (19.0, 6.0)], 3.6),
        Music => {
            path(&[(9.0, 18.0), (9.0, 5.0), (20.0, 3.0), (20.0, 16.0)], 2.0);
            for (x, y) in [(6.0, 18.0), (17.0, 16.0)] {
                draw_circle_lines(p(x, y).x, p(x, y).y, 3.0 * k, 2.0 * k, col);
            }
        }
        Sound => {
            path(&[(4.0, 9.0), (8.0, 9.0), (13.0, 5.0), (13.0, 19.0), (8.0, 15.0), (4.0, 15.0), (4.0, 9.0)], 2.0);
            let arc: Vec<(f32, f32)> = (0..=6).map(|i| -0.9 + 1.8 * i as f32 / 6.0).map(|a| (14.0 + 4.0 * a.cos(), 12.0 + 4.0 * a.sin())).collect();
            path(&arc, 2.0);
        }
        Buzz => {
            path(&[(7.0, 3.0), (17.0, 3.0), (17.0, 21.0), (7.0, 21.0), (7.0, 3.0)], 2.0);
            path(&[(3.0, 9.0), (3.0, 15.0)], 2.0);
            path(&[(21.0, 9.0), (21.0, 15.0)], 2.0);
        }
        _ => {}
    }
}

/// The board border's moon (#393): a dark disc with a white rim in a `glow`; `phase` lights a crescent up to full.
fn moon(at: Vec2, r: f32, phase: Phase, glow: Color) {
    Jewels::new().glow(at, r * 1.9, glow);
    draw_circle(at.x, at.y, r, NIGHT_DISC);
    if phase.lit >= 4 {
        draw_circle(at.x, at.y, r, CREAM);
    } else if phase.lit > 0 {
        // thin strips between the limb and the terminator ellipse (rx shrinks as the phase grows)
        let (side, e) = (if phase.waning { -1.0 } else { 1.0 }, 1.0 - phase.lit as f32 / 2.2);
        let n = (r as usize).max(24); // 24 on the board border; more on a big moon, so its edge stays smooth
        let h = 2.0 * r / n as f32;
        for s in 0..n {
            let dy = -r + (s as f32 + 0.5) * h;
            let w = (r * r - dy * dy).sqrt();
            let (a, b) = (w * e * side, w * side);
            draw_rectangle(at.x + a.min(b), at.y + dy - h * 0.5, (b - a).abs(), h + 0.3, CREAM);
        }
    }
    draw_circle_lines(at.x, at.y, r, (r * 0.18).clamp(1.0, 4.0), WHITE);
}

/// A body charm's glyph (#301) in light line, `s` px across about `c`; `Initial` writes `initial` in Heading.
pub fn body(g: Glyph, initial: &str, c: Vec2, s: f32, col: Color, m: f32) {
    let w = 2.2 * m;
    let line = |a: Vec2, b: Vec2, w: f32, col: Color| draw_line(a.x, a.y, b.x, b.y, w, col);
    match g {
        Glyph::Drop => {
            let b = c + vec2(0.0, 0.14 * s);
            draw_circle(b.x, b.y, 0.3 * s, fade(col, 0.25));
            draw_circle_lines(b.x, b.y, 0.3 * s, w, col);
            for sx in [-1.0, 1.0] {
                line(c - vec2(0.0, 0.42 * s), b + vec2(sx * 0.29 * s, -0.08 * s), w, col);
            }
            line(b + vec2(0.12, 0.02) * s, b + vec2(0.06, 0.16) * s, w * 0.8, fade(WHITE, 0.8));
        }
        Glyph::Stretch => {
            let head = c - vec2(0.0, 0.26 * s);
            draw_circle_lines(head.x, head.y, 0.1 * s, w, col);
            let (neck, hip) = (c - vec2(0.0, 0.14 * s), c + vec2(0.0, 0.14 * s));
            line(neck, hip, w, col);
            for sx in [-1.0, 1.0] {
                line(neck + vec2(0.0, 0.03 * s), c + vec2(sx * 0.22, -0.44) * s, w, col);
                line(hip, c + vec2(sx * 0.14, 0.44) * s, w, col);
            }
        }
        Glyph::Heart => {
            let r = 0.17 * s;
            for sx in [-1.0, 1.0] {
                draw_circle(c.x + sx * r * 0.95, c.y - 0.08 * s, r, col);
            }
            draw_triangle(c + vec2(-0.33, -0.02) * s, c + vec2(0.33, -0.02) * s, c + vec2(0.0, 0.36) * s, col);
        }
        Glyph::Kettle => {
            let b = c + vec2(0.0, 0.12 * s);
            draw_circle_lines(b.x, b.y, 0.24 * s, w, col);
            line(b + vec2(-0.3, 0.24) * s, b + vec2(0.3, 0.24) * s, w, col);
            line(b + vec2(0.2, -0.06) * s, b + vec2(0.4, -0.2) * s, w, col);
            draw_circle(b.x, b.y - 0.27 * s, 0.04 * s, col);
            for (k, dx) in [-0.08f32, 0.1].into_iter().enumerate() {
                let at = |j: usize| {
                    let y = b.y - 0.34 * s - j as f32 * 0.04 * s;
                    vec2(c.x + dx * s + ((y - b.y) / s * 18.0 + k as f32).sin() * 0.04 * s, y)
                };
                for j in 0..6 {
                    line(at(j), at(j + 1), w * 0.7, fade(col, 0.7)); // the steam
                }
            }
        }
        Glyph::Moon => draw(Moon(Phase::CRESCENT), c, s * 0.8, col),
        Glyph::Breath => {
            for j in 0..3 {
                let (y, x0) = (c.y + (j as f32 - 1.0) * 0.16 * s, c.x - 0.32 * s + j as f32 * 0.04 * s);
                let wave = |q: usize| vec2(x0 + q as f32 / 10.0 * 0.56 * s, y + (q as f32 / 10.0 * TAU).sin() * 0.05 * s);
                for q in 0..10 {
                    line(wave(q), wave(q + 1), w, fade(col, 1.0 - 0.25 * j as f32));
                }
            }
        }
        Glyph::Steps => {
            for (dx, dy) in [(-0.13f32, 0.12f32), (0.13, -0.12)] {
                let f = c + vec2(dx, dy) * s;
                draw_ellipse(f.x, f.y + 0.04 * s, 0.08 * s, 0.13 * s, 0.0, col);
                for t in 0..3 {
                    draw_circle(f.x - 0.06 * s + t as f32 * 0.06 * s, f.y - 0.15 * s - if t == 1 { 0.02 * s } else { 0.0 }, 0.025 * s, col);
                }
            }
        }
        Glyph::Sun => {
            draw_circle(c.x, c.y, 0.16 * s, col);
            for j in 0..8 {
                let d = Vec2::from_angle(j as f32 * TAU / 8.0);
                line(c + d * 0.24 * s, c + d * 0.36 * s, w, col);
            }
        }
        Glyph::Initial => crate::ui::text::text_mid(Style::Heading.px(0.62 * s / 1.15).tint(col), initial, c, 0.5),
    }
}

/// "lay me face-down" (#301): a phone outline tipping onto a crescent cushion at `c` on a 2 s loop, a dotted arc above.
pub fn lay_down(c: Vec2, m: f32, t: f32) {
    let e = 1.0 - (1.0 - ((t * 0.5).fract() * 1.4).min(1.0)).powi(3); // tips over with an ease-out, rests, again
    let (w, h) = (26.0 * m, 44.0 * m);
    let (rot, pivot) = (Vec2::from_angle(-e * TAU / 4.0), c + vec2(w * 0.5 + 2.0 * m, 12.0 * m));
    let pts = [vec2(-w, -h), vec2(0.0, -h), vec2(0.0, 0.0), vec2(-w, 0.0)].map(|p| pivot + rot.rotate(p));
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, 2.2 * m, SILVER);
    }
    let cu = c + vec2(0.0, 22.0 * m);
    let arc = |j: usize| cu + Vec2::from_angle(j as f32 / 24.0 * TAU / 2.0) * vec2(40.0, 9.0) * m;
    for j in 0..24 {
        draw_line(arc(j).x, arc(j).y, arc(j + 1).x, arc(j + 1).y, 3.0 * m, fade(CREAM, 0.85));
    }
    let dots: Vec<Vec2> = (0..7).map(|j| pivot + Vec2::from_angle(-TAU / 2.0 * (0.15 + 0.1 * j as f32)) * 52.0 * m).collect();
    for p in dots {
        draw_circle(p.x, p.y, 1.3 * m, fade(SILVER, 0.6));
    }
}

/// The nightlight's moon (#301): a cream disc of radius `r` minus a shadow disc that slides off as the break fills
/// (`f`, 0..1), drawn as scanlines.
pub fn rest_moon(c: Vec2, r: f32, f: f32, m: f32) {
    Jewels::new().glow(c, r * 2.0, fade(CREAM_GLOW, 0.18 + 0.2 * f));
    let off = r * (0.35 + 1.5 * f);
    let sc = c + vec2(off, -off * 0.25);
    let mut y = c.y - r;
    while y < c.y + r {
        let w = (r * r - (y - c.y).powi(2)).max(0.0).sqrt();
        let ws = (r * r - (y - sc.y).powi(2)).max(0.0).sqrt();
        for (a, b) in [(c.x - w, (c.x + w).min(sc.x - ws)), ((c.x - w).max(sc.x + ws), c.x + w)] {
            if b > a {
                draw_rectangle(a, y, b - a, 1.0, fade(CREAM_PALE, 0.95));
            }
        }
        y += 1.0;
    }
    draw_circle_lines(c.x, c.y, r + 6.0 * m, 1.0 * m, fade(SILVER, 0.35));
}

/// Desktop preview (SIGILS_GALLERY=icons): the whole set large and named, then at chip size (24 mockup px).
pub fn sheet(u: f32) {
    let m = 540.0 / 390.0 * u;
    let w = screen_width();
    for (i, &icon) in ALL.iter().enumerate() {
        let (row, col) = (i / 5, i % 5);
        let c = vec2(w / 2.0 + (col as f32 - 2.0) * 72.0 * m, 140.0 * m + row as f32 * 80.0 * m);
        let tint = if matches!(icon, Moon(_)) { MOON_GLOW } else { WHITE };
        // a moon's disc fills its whole size, so it takes 48 to sit in the 64 px cell like the other glyphs
        draw(icon, c, if matches!(icon, Moon(_)) { 48.0 } else { 64.0 } * m, tint);
        let name = if let Moon(p) = icon { format!("Moon {}", p.lit) } else { format!("{icon:?}") };
        text(Style::Gallery.px(14.0 * m).tint(LIGHT[5]).drop(Drop::None), &name, c + vec2(-24.0, 42.0) * m, 0.0);
        let (row, col) = (i / 14, i % 14);
        draw(icon, vec2(w / 2.0 + (col as f32 - 6.5) * 27.0 * m, 600.0 * m + row as f32 * 30.0 * m), 24.0 * m, tint);
    }
}

/// The small Main lockets' faces (#578): constellations of stars and threads, as Feed's heart of stars.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stars {
    /// An hourglass, a lamp grain of sand falling at its waist.
    Focus,
    /// A little house: roof peak, eaves, straight walls, the hearth's lamp star in its window.
    House,
    /// A folded map in light line, a dotted trail of stars to a bright one.
    Map,
}

/// Draws `which` about `c`, `m` px to a mock px (the offsets are mock px from the locket centre).
pub fn stars(which: Stars, c: Vec2, m: f32) {
    let (jw, now) = (Jewels::new(), get_time() as f32);
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    let star = |q: Vec2, size: f32, gem: usize, i: usize| {
        jw.glow(q, size * 1.8 * m, fade(GEMS[gem], 0.7));
        sparkle(q, size * m * (0.85 + 0.15 * (now * 2.0 + i as f32 * 1.3).sin()), 0.0, mix(LIGHT[gem], WHITE, 0.4));
    };
    let thread = |a: Vec2, b: Vec2, gem: usize| draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(LIGHT[gem], 0.8));
    match which {
        Stars::Focus => {
            let gem = Gem::SKY;
            let (tl, tr, bl, br, waist) = (p(-13.0, -18.0), p(13.0, -18.0), p(-13.0, 18.0), p(13.0, 18.0), p(0.0, 0.0));
            for (a, b) in [(tl, tr), (bl, br), (tl, waist), (tr, waist), (waist, bl), (waist, br)] {
                thread(a, b, gem);
            }
            let fall = (now / 1.6).fract();
            let grain = p(0.0, 2.0 + 11.0 * fall);
            jw.glow(grain, 9.0 * m, fade(LAMP, 0.5 * (1.0 - fall)));
            draw_circle(grain.x, grain.y, 1.3 * m, fade(LAMP, 1.0 - fall));
            jw.glow(p(0.0, 13.0), 12.0 * m, fade(LAMP, 0.45)); // the sand gathered below
            sparkle(p(0.0, 13.0), 6.0 * m, 0.0, LAMP);
            for (i, (q, s)) in [(tl, 7.0), (tr, 7.0), (bl, 7.0), (br, 7.0), (waist, 5.0)].into_iter().enumerate() {
                star(q, s, gem, i);
            }
        }
        Stars::House => {
            let gem = Gem::AMBER;
            // a roof that overhangs straight walls, so it reads as a house and not a pentagon
            let (top, el, er) = (p(0.0, -20.0), p(-21.0, -2.0), p(21.0, -2.0));
            let (wl, wr, bl, br) = (p(-14.0, -2.0), p(14.0, -2.0), p(-14.0, 18.0), p(14.0, 18.0));
            for (a, b) in [(top, el), (top, er), (el, er), (wl, bl), (wr, br), (bl, br)] {
                thread(a, b, gem);
            }
            let win = p(0.0, 8.0);
            jw.glow(win, 14.0 * m * (0.9 + 0.1 * (now * 1.7).sin()), fade(LAMP, 0.55)); // the hearth, lit inside
            sparkle(win, 7.0 * m, 0.0, LAMP);
            for (i, (q, s)) in [(top, 10.0), (el, 6.5), (er, 6.5), (bl, 6.0), (br, 6.0)].into_iter().enumerate() {
                star(q, s, gem, i);
            }
        }
        Stars::Map => {
            let gem = Gem::MINT;
            let edge = [p(-20.0, -13.0), p(-7.0, -17.0), p(7.0, -13.0), p(20.0, -17.0), p(20.0, 15.0), p(7.0, 19.0), p(-7.0, 15.0), p(-20.0, 19.0), p(-20.0, -13.0)];
            for w in edge.windows(2) {
                draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 2.0 * m, fade(WHITE, 0.9));
            }
            for (a, b) in [(edge[1], edge[6]), (edge[2], edge[5])] {
                draw_line(a.x, a.y, b.x, b.y, 1.2 * m, fade(WHITE, 0.55)); // the folds
            }
            // the trail runs between the folds: two small stars and the bright one it leads to
            let trail = [p(-14.0, 10.0), p(0.0, 4.0), p(13.0, -7.0)];
            for leg in trail.windows(2) {
                crate::dotted(leg, 3.5 * m, 0.9 * m, fade(LIGHT[gem], 0.9));
            }
            for (i, (q, s)) in [(trail[0], 4.5), (trail[1], 4.5), (trail[2], 9.5)].into_iter().enumerate() {
                star(q, s, gem, i);
            }
        }
    }
}
