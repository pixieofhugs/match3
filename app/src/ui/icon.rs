//! The game's one icon set (#402): every sigil, close, back, tick, chevron and moon is drawn by `draw`, so changing an
//! icon here changes every screen it is on. A sigil (#218) is a gem shape in its colour with a white glyph from the
//! polish page's `GLYPH` table (a 60-unit box centred on 0,0); the line icons are 24-unit SVG paths; the moon is the
//! board border's. A guard test (`app/tests/icons_only_in_kit.rs`) keeps hand-drawn shapes from growing elsewhere.
use crate::jewel::{draw_circle, draw_circle_lines, sparkle, Jewels, GEMS, LIGHT, SHAPES};
use macroquad::prelude::*;
use crate::stage::{draw_ellipse, draw_line, draw_rectangle, draw_triangle};
use crate::ui::text::{text, Drop, Style};
use crate::ui::theme::{fade, mix, ART_OUTLINE, CREAM, GLOW_LAVENDER, LAMP, NIGHT_DISC};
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
    /// Moves are always the sun triangle.
    pub const MOVES: usize = Gem::SUN;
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
        Sparkle => sparkle(at, size / 2.0, 0.0, tint),
        Moon(p) => moon(at, size / 2.0, p, tint),
        Moves if std::env::var("SIGILS_BANKICON").is_ok() => bank_take(at, size),
        _ => sigil(icon, at, size, tint),
    }
}

/// The gem a sigil wears.
fn gem(i: Icon) -> usize {
    match i {
        Energy | Gift | Play => Gem::ENERGY,
        Journal | Feed | Cascade => Gem::AMBER,
        Moves => Gem::MOVES,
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
        Moves => (vec![line(&[(-9.0, -4.0), (5.0, -4.0), (1.0, -9.0)], 3.4), line(&[(9.0, 4.0), (-5.0, 4.0), (-1.0, 9.0)], 3.4)], vec![]),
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

/// Design prototype for #648 (never lands): the move bank's icon, `SIGILS_BANKICON=a|b|c`.
/// a: a little moves orb (the board's own "22 moves" orb, small). b: a starlight jar focus fills. c: a sun on a silver coin.
fn bank_take(c: Vec2, size: f32) {
    use crate::*;
    let jw = Jewels::new();
    let (t, k) = (get_time() as f32, size / 34.0);
    match std::env::var("SIGILS_BANKICON").as_deref() {
        Ok("a") => {
            // the same orb as the board's moves: moon-blue mana in a silver ring
            jw.glow(c, 16.0 * k, fade(LIGHT[4], 0.45));
            crate::screens::mana_orb(c, 14.0 * k, 0.62, t, 0.0, 0.42 * k);
        }
        Ok("d") | Ok("e") => {
            // the source she refills the level's bottle from: a glass still of the same moon-blue mana, its spout
            // reaching left (toward the board's orb), a drop forming at the tip. d: a retort. e: an alembic (pot + domed head).
            let alembic = std::env::var("SIGILS_BANKICON").as_deref() == Ok("e");
            let k = k * 1.2;
            jw.glow(c, 17.0 * k, fade(LIGHT[4], 0.4));
            let bulb = c + vec2(4.5 * k, 4.5 * k);
            let pts: &[(f32, f32)] = if alembic {
                &[(4.5, -9.0), (-1.0, -9.5), (-7.0, -6.5), (-12.0, -2.0), (-14.5, 2.5)]
            } else {
                &[(2.0, -3.0), (-1.0, -9.0), (-6.5, -10.5), (-11.5, -7.0), (-14.0, -1.0)]
            };
            let neck: Vec<Vec2> = pts.iter().map(|&(x, y)| c + vec2(x, y) * k).collect();
            // glass: silver outside, night inside, a thread of mana running down it
            for (w, col) in [(7.0, OUTLINE), (5.8, SILVER_PALE), (3.6, NIGHT_DISC), (1.6, LIGHT[4])] {
                for i in 0..neck.len() - 1 {
                    let (a, b) = (neck[i], neck[i + 1]);
                    draw_line(a.x, a.y, b.x, b.y, w * k, col);
                    draw_circle(b.x, b.y, w * 0.5 * k, col);
                }
            }
            crate::screens::mana_orb(bulb, 9.5 * k, 0.6, t, 0.0, 0.34 * k);
            if alembic {
                // the domed head sitting on the pot, drawn over it
                let h = c + vec2(4.5, -7.5) * k;
                draw_circle(h.x, h.y, 5.2 * k, OUTLINE);
                draw_circle(h.x, h.y, 4.3 * k, SILVER_PALE);
                draw_circle(h.x, h.y, 2.9 * k, NIGHT_DISC);
                draw_circle(h.x - 1.0 * k, h.y - 1.0 * k, 0.9 * k, fade(WHITE, 0.8));
            }
            // a drop of mana gathering at the spout and falling
            let tip = *neck.last().unwrap();
            let u = (t / 1.8).fract();
            let (dr, dy) = if u < 0.7 { (2.2 * k * (u / 0.7).sqrt(), 0.0) } else { (2.2 * k, (u - 0.7) / 0.3 * 8.0 * k) };
            jw.glow(tip + vec2(0.0, 2.0 * k + dy), 5.0 * k, fade(LIGHT[4], 0.6));
            draw_circle(tip.x, tip.y + 2.0 * k + dy, dr, fade(LIGHT[4], if u < 0.7 { 1.0 } else { 1.0 - (u - 0.7) / 0.3 }));
        }
        Ok("b") => {
            // a little glass jar of starlight with a cork: focus pours stars in
            let (w, h) = (20.0 * k, 22.0 * k);
            let body = Rect::new(c.x - w / 2.0, c.y - h / 2.0 + 3.0 * k, w, h);
            jw.glow(c, 18.0 * k, fade(STAR_GOLD, 0.35));
            crate::rrect_fill(body, 6.0 * k, |_| fade(NIGHT_DISC, 0.9));
            let fill = Rect::new(body.x + 2.0 * k, body.y + h * 0.38, w - 4.0 * k, h * 0.62 - 2.0 * k);
            crate::rrect_fill(fill, 4.5 * k, |_| fade(STAR_GOLD, 0.85));
            for (i, (fx, fy)) in [(0.3, 0.62), (0.68, 0.72), (0.5, 0.85), (0.42, 0.25)].into_iter().enumerate() {
                let p = vec2(body.x + w * fx, body.y + h * fy);
                sparkle(p, (2.2 + 0.8 * (t * 2.5 + i as f32).sin()) * k, 0.0, if fy < 0.35 { fade(STAR_GOLD, 0.9) } else { WHITE });
            }
            crate::outline(&crate::rrect_points(body, 6.0 * k), 1.6 * k, SILVER);
            draw_rectangle(c.x - 6.0 * k, body.y - 3.5 * k, 12.0 * k, 4.0 * k, SILVER_DEEP); // the neck
            draw_rectangle(c.x - 4.5 * k, body.y - 8.0 * k, 9.0 * k, 5.0 * k, hex(0xc08a5a)); // the cork
            draw_line(body.x + 4.0 * k, body.y + 4.0 * k, body.x + 4.0 * k, body.y + 10.0 * k, 1.4 * k, fade(WHITE, 0.6)); // glint
        }
        _ => {
            // a round silver coin, rim and inner ring, a gold sun struck into it (rays, no gem facets)
            let r = 14.5 * k;
            jw.glow(c, 18.0 * k, fade(GLOW_GOLD, 0.3));
            draw_circle(c.x, c.y, r + 1.2 * k, OUTLINE);
            draw_circle(c.x, c.y, r, SILVER_DEEP);
            draw_circle(c.x - 1.2 * k, c.y - 1.2 * k, r - 1.6 * k, SILVER_PALE);
            draw_circle_lines(c.x, c.y, r - 3.2 * k, 0.9 * k, fade(SILVER_DEEP, 0.9));
            draw_circle(c.x, c.y, 4.2 * k, STAR_GOLD);
            draw_circle_lines(c.x, c.y, 4.2 * k, 0.9 * k, hex(0xc9952f));
            for j in 0..8 {
                let d = Vec2::from_angle(j as f32 * TAU / 8.0);
                let (a, b) = (c + d * 6.0 * k, c + d * if j % 2 == 0 { 9.5 } else { 8.0 } * k);
                draw_line(a.x, a.y, b.x, b.y, 1.6 * k, hex(0xd9a83a));
            }
            draw_arc(c.x, c.y, 24, r - 1.5 * k, 200.0, 1.2 * k, 60.0, fade(WHITE, 0.8)); // its shine
        }
    }
}
