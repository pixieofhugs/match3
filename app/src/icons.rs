//! The UI's sigil icons (#218, the polish page's round 1): a gem shape in its colour with a white glyph.
//! Shapes and colours come from `jewel::SHAPES`/`GEMS`/`LIGHT`; glyph paths are the page's `GLYPH` table,
//! in a 60-unit box centred on 0,0.
use crate::jewel::{draw_circle, sparkle, Jewels, GEMS, LIGHT, SHAPES};
use macroquad::prelude::*;
use crate::stage::{draw_ellipse, draw_line, draw_text, draw_triangle};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Moves,
    Seeds,
    Energy,
    Focus,
    Locked,
    Herbarium,
    Journal,
    Wardrobe,
    Gift,
    Feed,
    Settings,
    Pause,
    Play,
}
use Icon::*;
pub const ALL: [Icon; 13] = [Moves, Seeds, Energy, Focus, Locked, Herbarium, Journal, Wardrobe, Gift, Feed, Settings, Pause, Play];

const INK: Color = Color::new(0.086, 0.051, 0.2, 1.0); // the frame outline #160d33

/// The gem (index into `GEMS`) each icon wears: moves sun, seeds mint, energy rose, focus sky, locked violet.
fn gem(i: Icon) -> usize {
    match i {
        Energy | Gift | Play => 0,
        Journal | Feed => 1,
        Moves => 2,
        Seeds | Herbarium => 3,
        Focus | Settings | Pause => 4,
        Locked | Wardrobe => 5,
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
    }
}

/// Draws `icon` centred on `c`, `size` px across (the page's 60-unit box).
pub fn sigil_icon(jw: &Jewels, icon: Icon, c: Vec2, size: f32) {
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
    jw.glow(c, r * 1.45 * k, Color::new(col.r, col.g, col.b, 0.7));
    let focal = (-0.2 * r, -0.3 * r);
    let grad = |t: f32| {
        let mixc = |a: Color, b: Color, u: f32| Color::new(a.r + (b.r - a.r) * u, a.g + (b.g - a.g) * u, a.b + (b.b - a.b) * u, 1.0);
        if t < 0.45 { mixc(light, col, t / 0.45) } else { mixc(col, mixc(col, INK, 0.25), (t - 0.45) / 0.55) }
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
    stroke(&ring, 4.0 * k, INK, true);
    stroke(&ring, 1.6 * k, Color::new(1.0, 1.0, 1.0, 0.9), true);

    // the glyph, bold white over a faint dark drop shadow
    let (lines, fills) = glyph(icon);
    for (dy, colr) in [(1.0, Color::new(INK.r, INK.g, INK.b, 0.55)), (0.0, WHITE)] {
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
    draw_ellipse(sp.x, sp.y, 6.0 * k, 3.0 * k, -25.0, Color::new(1.0, 1.0, 1.0, 0.35));
}

/// Desktop preview (SIGILS_GALLERY=icons): all 13 large, then at chip size (24 mockup px).
pub fn sheet(jw: &Jewels, u: f32) {
    let m = 540.0 / 390.0 * u;
    let w = screen_width();
    for (i, &icon) in ALL.iter().enumerate() {
        let (row, col) = (i / 5, i % 5);
        let c = vec2(w / 2.0 + (col as f32 - 2.0) * 72.0 * m, 140.0 * m + row as f32 * 90.0 * m);
        sigil_icon(jw, icon, c, 64.0 * m);
        draw_text(format!("{icon:?}"), c.x - 24.0 * m, c.y + 46.0 * m, 14.0 * m, LIGHT[5]);
        sigil_icon(jw, icon, vec2(w / 2.0 + (i as f32 - 6.0) * 27.0 * m, 470.0 * m), 24.0 * m);
    }
}
