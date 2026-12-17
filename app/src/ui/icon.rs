//! The game's one icon set (#402): every sigil, close, back, tick, chevron and moon is drawn by `draw`, so changing an
//! icon here changes every screen it is on. A sigil (#218) is a gem shape in its colour with a white glyph from the
//! polish page's `GLYPH` table (a 60-unit box centred on 0,0); the line icons are 24-unit SVG paths; the moon is the
//! board border's. A guard test (`app/tests/icons_only_in_kit.rs`) keeps hand-drawn shapes from growing elsewhere.
use crate::jewel::{draw_circle, draw_circle_lines, sparkle, Jewels, GEMS, LIGHT, SHAPES};
use macroquad::prelude::*;
use crate::stage::{draw_arc, draw_mesh, draw_line, draw_rectangle, draw_triangle};
use crate::ui::text::{text, Drop, Style};
use crate::ui::theme::{fade, mana_glass, mix, MOONLIGHT, ART_OUTLINE, CREAM, CREAM_GLOW, CREAM_PALE, GLOW_LAVENDER, LAMP, NIGHT_DISC, SHARD_FACET, SHARD_RIM, SILVER};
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
            crate::screens::mana_orb(at, 14.0 * k, 0.62, get_time() as f32, 0.0, None, None, 0.42 * k);
        }
        Sparkle => sparkle(at, size / 2.0, 0.0, tint),
        Moon(p) => moon(at, size / 2.0, p, tint),
        _ => sigil(icon, at, size, tint),
    }
}

/// The four room lockets on the tailor's cart (#1376).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CartRoom {
    DressUp,
    Charms,
    Well,
    Starlight,
}

impl CartRoom {
    pub const ALL: [Self; 4] = [Self::DressUp, Self::Charms, Self::Well, Self::Starlight];

    pub fn name(self) -> &'static str {
        match self {
            Self::DressUp => "dress up",
            Self::Charms => "charms",
            Self::Well => "well",
            Self::Starlight => "starlight",
        }
    }

    pub fn draw(self, c: Vec2, m: f32, tint: Color) {
        let point = |x, y| c + vec2(x, y) * m;
        let path = |points: &[(f32, f32)]| {
            for pair in points.windows(2) {
                let (a, b) = (point(pair[0].0, pair[0].1), point(pair[1].0, pair[1].1));
                crate::ui::light::line(a, b, 1.6 * m, tint);
            }
        };
        match self {
            Self::DressUp => {
                let hook = crate::ui::light::arc(point(0.0, -8.0), 3.0 * m, 3.0 * m, -TAU / 8.0, -3.0 * TAU / 4.0, 14);
                crate::ui::light::light(&hook, 1.0, tint, 1.0, m);
                path(&[(0.0, -5.0), (0.0, -2.0), (-11.0, 6.0), (11.0, 6.0), (0.0, -2.0)]);
            }
            Self::Charms => {
                crate::ui::light::ring(point(0.0, -8.0), 3.0 * m, 1.5 * m, tint);
                path(&[(0.0, -5.0), (7.0, 1.0), (0.0, 10.0), (-7.0, 1.0), (0.0, -5.0)]);
            }
            Self::Well => {
                path(&[(-9.0, -8.0), (0.0, -12.0), (9.0, -8.0), (-9.0, -8.0)]);
                for x in [-6.0, 6.0] {
                    path(&[(x, -8.0), (x, 0.0)]);
                }
                crate::stage::draw_ellipse_lines(c.x, c.y, 9.0 * m, 3.0 * m, 0.0, 1.5 * m, tint);
                path(&[(-9.0, 0.0), (-9.0, 7.0), (-5.0, 9.0), (5.0, 9.0), (9.0, 7.0), (9.0, 0.0)]);
            }
            Self::Starlight => {
                for (x, y) in [(-6.0, 4.0), (-3.0, 1.0), (4.0, -3.0), (7.0, -5.0)] {
                    crate::ui::light::dot(point(x, y), m, tint);
                }
                for (x, y) in [(-10.0, 7.0), (0.0, -2.0), (10.0, -6.0)] {
                    path(&[
                        (x, y - 3.5),
                        (x + 1.1, y - 1.1),
                        (x + 3.5, y),
                        (x + 1.1, y + 1.1),
                        (x, y + 3.5),
                        (x - 1.1, y + 1.1),
                        (x - 3.5, y),
                        (x - 1.1, y - 1.1),
                        (x, y - 3.5),
                    ]);
                }
            }
        }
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
/// One starshine (#444): a solid gold four-point star shard, outer radius `r`, inner 0.42 of it, cut with four cream
/// facets and a thin white rim, `a` the opacity. `halo` adds the soft gold glow, only at large sizes (never in the chip
/// or on a price tag). It means starshine and nothing else; sparkles stay thin white crosses (#601).
pub fn shard(at: Vec2, r: f32, halo: bool, a: f32) {
    let pt = |i: usize| {
        let ang = i as f32 * TAU / 8.0 - TAU / 4.0;
        at + Vec2::from_angle(ang) * r * if i.is_multiple_of(2) { 1.0 } else { 0.42 }
    };
    if halo {
        Jewels::new().glow(at, r * 1.4, fade(LAMP, 0.35 * a));
    }
    for i in 0..8 {
        draw_triangle(at, pt(i), pt(i + 1), fade(LAMP, a));
    }
    for i in (0..8).step_by(2) {
        draw_triangle(at, pt(i), pt(i + 1), fade(SHARD_FACET, 0.85 * a));
    }
    for i in 0..8 {
        let (p, q) = (pt(i), pt(i + 1));
        draw_line(p.x, p.y, q.x, q.y, (r * 0.05).max(1.0), fade(SHARD_RIM, a));
    }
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
    if size <= 0.0 { return; }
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

    // The broad face under the glyph is night glass. The cut edges return the gem's colour to the rim.
    jw.glow(c, r * 1.45 * k, col.with_alpha(0.7));
    let ring: Vec<Vec2> = pts.iter().map(|&p| at(p)).collect();
    let radius = r * k;
    let moonward = MOONLIGHT;
    let table = |p: Vec2| c + (p - c) * 0.81 + moonward * (0.035 * radius);
    let face = |p: Vec2| {
        let pos = (p - c) / radius;
        let lip = (0.5 + 0.5 * pos.dot(moonward)).clamp(0.0, 1.0);
        mana_glass(g, 0.19 + 0.33 * lip, 0.32 * lip.powi(5))
    };
    let vertex = |p: Vec2, color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, color);
    let mut vertices = Vec::with_capacity(5 * n + 1);
    let mut indices = Vec::with_capacity(9 * n);
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let (ia, ib) = (table(a), table(b));
        let normal = ((a + b) * 0.5 - c).normalize_or_zero();
        let lit = (0.5 + 0.5 * normal.dot(moonward)).powi(2);
        let outer = mana_glass(g, 0.62, 0.12 + 0.58 * lit);
        let inner = mana_glass(g, 0.25 + 0.48 * lit, 0.16 * lit);
        let j = vertices.len() as u16;
        vertices.extend([vertex(a, outer), vertex(b, outer), vertex(ib, inner), vertex(ia, inner)]);
        indices.extend([j, j + 1, j + 2, j, j + 2, j + 3]);
    }
    let centre = vertices.len() as u16;
    let reflection = c + moonward * (0.34 * radius);
    vertices.push(vertex(reflection, mana_glass(g, 0.60, 0.14)));
    for (i, &p) in ring.iter().enumerate() {
        let q = table(p);
        vertices.push(vertex(q, face(q)));
        indices.extend([centre, centre + 1 + i as u16, centre + 1 + ((i + 1) % n) as u16]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });

    // A mana-coloured rim and a narrow silver core, as on the spell plate.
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
    stroke(&ring, 2.8 * k, mix(col, light, 0.60), true);
    stroke(&ring, 0.95 * k, mix(light, WHITE, 0.72), true);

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
            crate::jewel::sparkle_keep(at((r * a.cos(), r * a.sin())), 4.0 * k, 0.0, WHITE);
        }
    } else {
        for (i, &p) in pts.iter().enumerate() {
            crate::jewel::sparkle_keep(at(p), 4.2 * k, 0.0, WHITE);
            if n <= 4 {
                let q = pts[(i + 1) % n];
                let m = at(((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0));
                draw_circle(m.x, m.y, 1.8 * k, WHITE);
            }
        }
    }
}

/// A round badge on a tile's corner: a disc of `fill`, a `ring` of `(colour, width)`, and `glyph` drawn on it.
pub fn badge(c: Vec2, r: f32, fill: Color, ring: (Color, f32), glyph: impl FnOnce(Vec2)) {
    draw_circle(c.x, c.y, r, fill);
    draw_circle_lines(c.x, c.y, r, ring.1, ring.0);
    glyph(c);
}

/// The kit tick, written heel first at constant speed along its two strokes.
pub fn tick(c: Vec2, size: f32, col: Color, progress: f32) {
    let k = size / 24.0;
    let [a, b, d] = [vec2(-7.0, 1.0), vec2(-2.4, 6.0), vec2(7.0, -6.0)].map(|p| c + p * k);
    let mut left = (a.distance(b) + b.distance(d)) * progress.clamp(0.0, 1.0);
    for (from, to) in [(a, b), (b, d)] {
        if left <= 0.0 { break; }
        let len = from.distance(to);
        let tip = from.lerp(to, (left / len).min(1.0));
        draw_line(from.x, from.y, tip.x, tip.y, 3.6 * k, col);
        draw_circle(from.x, from.y, 1.8 * k, col);
        draw_circle(tip.x, tip.y, 1.8 * k, col);
        left -= len;
    }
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
        Tick => tick(c, size, col, 1.0),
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

/// A body charm's glyph (#301, #848) drawn in light, `s` px across about `c`: each path a soft halo, a line in `col`
/// and a white core, the way the runes are. Idle (`lit` false) is a plain silver line with no halo. `Initial` writes
/// `initial` in Heading.
pub fn body(g: Glyph, initial: &str, c: Vec2, s: f32, col: Color, lit: bool) {
    if g == Glyph::Initial {
        return crate::ui::text::text_mid(Style::Heading.px(0.54 * s).tint(col), initial, c, 0.5);
    }
    let k = s / 24.0;
    for path in charm_shapes::shapes(g) {
        let pts: Vec<Vec2> = path.into_iter().map(|(x, y)| c + (vec2(x, y) - 12.0) * k).collect();
        if lit {
            crate::blockers::light_path(&pts, 1.5 * k, col, fade(WHITE, 0.95));
        } else {
            for w in pts.windows(2) {
                draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.5 * k, col);
            }
        }
    }
}


/// The body charm icons (#848): every one a few paths in a 24-unit box, drawn in light by `body`.
mod charm_shapes {
    use super::Glyph;
    use macroquad::prelude::*;
    use std::f32::consts::PI;

    pub type P = (f32, f32);

    fn arc(c: P, r: f32, a0: f32, a1: f32) -> Vec<P> {
        let n = ((a1 - a0).abs() * r * 1.2).ceil().max(6.0) as usize;
        (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| (c.0 + r * a.cos(), c.1 + r * a.sin())).collect()
    }
    fn ell(c: P, rx: f32, ry: f32, tilt: f32) -> Vec<P> {
        let (ct, st) = (tilt.cos(), tilt.sin());
        (0..=32).map(|i| i as f32 * 2.0 * PI / 32.0).map(|a| (rx * a.cos(), ry * a.sin())).map(|(x, y)| (c.0 + x * ct - y * st, c.1 + x * st + y * ct)).collect()
    }
    fn deg(d: f32) -> f32 {
        d * PI / 180.0
    }
    fn cubic(a: P, b: P, c: P, d: P) -> Vec<P> {
        (0..=12).map(|i| i as f32 / 12.0).map(|t| {
            let u = 1.0 - t;
            let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
            (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
        }).collect()
    }
    /// A path of cubic segments from `s`: each is [c1, c2, end].
    fn curves(s: P, segs: &[[P; 3]]) -> Vec<P> {
        let mut out = vec![s];
        let mut at = s;
        for g in segs {
            out.extend(cubic(at, g[0], g[1], g[2]).into_iter().skip(1));
            at = g[2];
        }
        out
    }
    fn heart(c: P, k: f32) -> Vec<P> {
        let q = |x: f32, y: f32| (c.0 + x * k, c.1 + y * k);
        curves(q(0.0, 5.0), &[[q(-6.0, 1.0), q(-5.5, -5.0), q(-2.5, -4.5)], [q(-1.0, -4.2), q(0.0, -3.0), q(0.0, -2.2)],
            [q(0.0, -3.0), q(1.0, -4.2), q(2.5, -4.5)], [q(5.5, -5.0), q(6.0, 1.0), q(0.0, 5.0)]])
    }

    /// The paths of one icon in its 24-unit box, plus the centres of its little stars.
    fn parts(g: Glyph) -> (Vec<Vec<P>>, Vec<P>) {
        let l = |v: &[P]| v.to_vec();
        match g {
            // water: a drop with a shine
            Glyph::Drop => {
                let mut d = vec![(12.0, 3.0)];
                d.extend(arc((12.0, 15.0), 6.0, -0.5, PI + 0.5));
                d.push((12.0, 3.0));
                (vec![d, arc((12.0, 15.0), 3.4, 0.15, 1.0)], vec![(18.5, 5.0)])
            }
            // stretch: arms up in a V
            Glyph::Stretch => (vec![arc((12.0, 5.0), 2.5, 0.0, 2.0 * PI), l(&[(12.0, 8.2), (12.0, 15.5)]), l(&[(5.0, 2.5), (12.0, 10.0), (19.0, 2.5)]),
                l(&[(7.0, 21.5), (12.0, 15.5), (17.0, 21.5)])], vec![]),
            // breathe: three breezes, two curled
            Glyph::Breath => {
                let mut a = l(&[(3.0, 9.0), (15.0, 9.0)]);
                a.extend(arc((15.0, 6.5), 2.5, PI / 2.0, -PI));
                let mut c = l(&[(3.0, 17.0), (13.0, 17.0)]);
                c.extend(arc((13.0, 19.2), 2.2, -PI / 2.0, PI));
                (vec![a, l(&[(6.0, 13.0), (20.0, 13.0)]), c], vec![])
            }
            // walk: two footprints
            Glyph::Steps => {
                let foot = |c: P| {
                    let mut s: Vec<Vec<P>> = vec![ell((c.0, c.1 + 1.0), 2.6, 3.9, 0.0)];
                    s.extend([(-2.0, -4.6), (0.0, -5.5), (2.0, -4.6)].map(|(x, y)| arc((c.0 + x, c.1 + y), 0.7, 0.0, 2.0 * PI)));
                    s
                };
                let mut s = foot((7.5, 16.0));
                s.extend(foot((16.5, 8.5)));
                (s, vec![])
            }
            // vitamins: a capsule
            Glyph::Vitamins => {
                let (d, n) = (vec2(1.0, -1.0).normalize(), vec2(1.0, 1.0).normalize());
                let c = vec2(12.0, 12.0);
                let r = 3.6;
                let a = c - d * 5.0;
                let b = c + d * 5.0;
                let ang = n.y.atan2(n.x);
                let mut cap: Vec<P> = arc((b.x, b.y), r, ang - PI, ang);
                cap.extend(arc((a.x, a.y), r, ang, ang + PI));
                cap.push(cap[0]);
                let (m1, m2) = (c + n * r, c - n * r);
                (vec![cap, l(&[(m1.x, m1.y), (m2.x, m2.y)])], vec![(19.5, 18.0)])
            }
            // eat something: an apple with a leaf
            Glyph::Apple => (vec![curves((12.0, 8.0), &[[(15.0, 5.5), (20.0, 7.0), (19.5, 13.0)], [(19.0, 18.0), (15.5, 21.0), (12.0, 20.0)],
                    [(8.5, 21.0), (5.0, 18.0), (4.5, 13.0)], [(4.0, 7.0), (9.0, 5.5), (12.0, 8.0)]]),
                l(&[(12.0, 8.0), (13.0, 4.0)]),
                curves((13.0, 5.0), &[[(14.5, 2.5), (17.5, 2.8), (18.5, 3.8)], [(16.5, 6.0), (14.5, 6.0), (13.0, 5.0)]])], vec![]),
            // tea: a cup on a saucer, steam rising
            Glyph::Tea => {
                let steam = |x: f32| (0..=8).map(|j| (x + (j as f32 * 0.8).sin() * 0.9, 7.5 - j as f32 * 0.6)).collect::<Vec<P>>();
                (vec![l(&[(5.0, 10.0), (19.0, 10.0)]), curves((5.0, 10.0), &[[(5.0, 16.0), (8.0, 19.0), (12.0, 19.0)], [(16.0, 19.0), (19.0, 16.0), (19.0, 10.0)]]),
                    arc((19.3, 13.0), 2.4, -PI / 2.0, PI / 2.0), l(&[(4.0, 21.0), (20.0, 21.0)]), steam(10.0), steam(14.0)], vec![])
            }
            // shower: a rose and its drops
            Glyph::Shower => {
                let mut head = arc((12.0, 10.0), 6.0, PI, 2.0 * PI);
                head.push((6.0, 10.0));
                (vec![head, l(&[(12.0, 4.0), (12.0, 2.0)]), l(&[(8.0, 13.0), (7.0, 15.5)]), l(&[(12.0, 13.0), (12.0, 15.8)]), l(&[(16.0, 13.0), (17.0, 15.5)]),
                    l(&[(9.6, 18.0), (9.0, 20.5)]), l(&[(14.4, 18.0), (15.0, 20.5)])], vec![])
            }
            // teeth: a tooth with a sparkle
            Glyph::Tooth => (vec![curves((7.0, 4.0), &[[(9.0, 3.0), (10.5, 4.5), (12.0, 4.5)], [(13.5, 4.5), (15.0, 3.0), (17.0, 4.0)], [(20.0, 5.5), (19.0, 10.0), (17.5, 12.0)],
                [(16.5, 14.0), (16.5, 20.0), (15.0, 20.5)], [(13.5, 21.0), (13.0, 15.0), (12.0, 15.0)], [(11.0, 15.0), (10.5, 21.0), (9.0, 20.5)],
                [(7.5, 20.0), (7.5, 14.0), (6.5, 12.0)], [(5.0, 10.0), (4.0, 5.5), (7.0, 4.0)]])], vec![(20.0, 3.0)]),
            // rest your eyes: a closed eye, lashes down, a little z
            Glyph::RestEyes => (vec![curves((4.0, 10.0), &[[(8.0, 15.0), (16.0, 15.0), (20.0, 10.0)]]), l(&[(7.0, 12.6), (5.5, 15.0)]), l(&[(12.0, 13.8), (12.0, 16.8)]),
                l(&[(17.0, 12.6), (18.5, 15.0)]), l(&[(16.0, 3.0), (20.0, 3.0), (16.0, 7.0), (20.0, 7.0)])], vec![]),
            // sunshine
            Glyph::Sun => {
                let mut s = vec![arc((12.0, 12.0), 4.5, 0.0, 2.0 * PI)];
                for j in 0..8 {
                    let a = j as f32 * PI / 4.0;
                    s.push(l(&[(12.0 + 7.0 * a.cos(), 12.0 + 7.0 * a.sin()), (12.0 + 9.5 * a.cos(), 12.0 + 9.5 * a.sin())]));
                }
                (s, vec![])
            }
            // go outside: a round tree on the ground
            Glyph::Tree => {
                let mut c = arc((7.5, 12.0), 4.0, deg(90.0), deg(250.0));
                c.extend(arc((12.0, 7.5), 5.0, deg(195.0), deg(345.0)));
                c.extend(arc((16.5, 12.0), 4.0, deg(290.0), deg(450.0)));
                c.push((7.5, 16.0));
                (vec![c, l(&[(12.0, 16.0), (12.0, 21.0)]), l(&[(12.0, 18.5), (14.5, 16.5)]), l(&[(5.0, 21.0), (19.0, 21.0)])], vec![(21.0, 4.0)])
            }
            // text a friend: a speech bubble with a heart
            Glyph::Bubble => {
                let mut b = arc((7.0, 8.0), 4.0, PI, 1.5 * PI);
                b.extend(arc((17.0, 8.0), 4.0, 1.5 * PI, 2.0 * PI));
                b.extend(arc((17.0, 12.0), 4.0, 0.0, 0.5 * PI));
                b.extend(l(&[(12.0, 16.0), (7.5, 20.0), (8.5, 16.0)]));
                b.extend(arc((7.0, 12.0), 4.0, 0.5 * PI, PI));
                b.push(b[0]);
                (vec![b, heart((12.0, 10.3), 0.62)], vec![])
            }
            // hug someone: two arms round a heart
            Glyph::Hug => (vec![heart((12.0, 11.5), 0.85), arc((12.0, 11.5), 8.8, deg(205.0), deg(105.0)), arc((12.0, 11.5), 8.8, deg(-25.0), deg(75.0))], vec![]),
            // say hi: a smile and a wave
            Glyph::Hi => (vec![arc((10.5, 13.5), 7.0, 0.0, 2.0 * PI), arc((8.0, 12.0), 0.5, 0.0, 2.0 * PI), arc((13.0, 12.0), 0.5, 0.0, 2.0 * PI),
                arc((10.5, 14.0), 3.0, deg(30.0), deg(150.0)), arc((15.0, 9.0), 6.5, deg(-75.0), deg(-15.0)), arc((15.0, 9.0), 9.0, deg(-70.0), deg(-20.0))], vec![]),
            // pet a pet: a cat's face
            Glyph::Cat => {
                let mut h = l(&[(14.0, 6.5), (18.0, 3.0)]);
                h.push((18.06, 9.5));
                h.extend(arc((12.0, 13.0), 7.0, deg(-30.0), deg(210.0)).into_iter().skip(1));
                h.extend(l(&[(6.0, 3.0), (10.0, 6.5), (14.0, 6.5)]));
                (vec![h, arc((9.0, 12.0), 0.6, 0.0, 2.0 * PI), arc((15.0, 12.0), 0.6, 0.0, 2.0 * PI), l(&[(11.2, 14.5), (12.8, 14.5), (12.0, 15.5), (11.2, 14.5)]),
                    l(&[(2.5, 14.0), (7.0, 14.8)]), l(&[(2.8, 17.0), (7.0, 16.0)]), l(&[(21.5, 14.0), (17.0, 14.8)]), l(&[(21.2, 17.0), (17.0, 16.0)])], vec![])
            }
            // be kind to yourself: a heart with sparkles
            Glyph::Heart => (vec![heart((11.0, 13.0), 1.25)], vec![(19.0, 4.5), (21.0, 9.0)]),
            // tidy one thing: a broom and sparkles
            Glyph::Broom => (vec![l(&[(20.5, 2.5), (12.0, 11.0)]), l(&[(9.5, 9.0), (14.0, 13.5)]), l(&[(9.5, 9.0), (3.0, 13.5), (10.5, 21.0), (14.0, 13.5)]),
                l(&[(11.0, 11.5), (6.0, 16.5)]), l(&[(12.6, 12.8), (8.2, 18.8)])], vec![(17.0, 18.5), (20.5, 13.5)]),
            // water the plants: a sprout
            Glyph::Sprout => (vec![l(&[(12.0, 21.0), (12.0, 11.0)]), curves((12.0, 15.0), &[[(9.0, 15.0), (5.0, 13.0), (5.0, 9.0)], [(9.0, 9.0), (12.0, 11.0), (12.0, 15.0)]]),
                curves((12.0, 11.0), &[[(13.5, 7.0), (16.5, 5.0), (20.0, 5.0)], [(20.0, 9.0), (16.0, 12.0), (12.0, 11.0)]]), l(&[(6.0, 21.0), (18.0, 21.0)])], vec![]),
            // journal: an open book
            Glyph::Journal => (vec![curves((12.0, 7.0), &[[(9.0, 5.0), (6.0, 5.0), (3.0, 6.0)]]).into_iter().chain([(3.0, 18.0)])
                    .chain(curves((3.0, 18.0), &[[(6.0, 17.0), (9.0, 17.0), (12.0, 19.0)]]).into_iter().skip(1)).collect(),
                curves((12.0, 7.0), &[[(15.0, 5.0), (18.0, 5.0), (21.0, 6.0)]]).into_iter().chain([(21.0, 18.0)])
                    .chain(curves((21.0, 18.0), &[[(18.0, 17.0), (15.0, 17.0), (12.0, 19.0)]]).into_iter().skip(1)).collect(),
                l(&[(12.0, 7.0), (12.0, 19.0)]), l(&[(5.5, 10.0), (9.5, 10.0)]), l(&[(5.5, 13.0), (9.5, 13.0)])], vec![(16.5, 11.5)]),
            // music
            Glyph::Music => (vec![l(&[(9.0, 18.0), (9.0, 5.0), (19.0, 3.0), (19.0, 16.0)]), arc((6.6, 18.0), 2.4, 0.0, 2.0 * PI), arc((16.6, 16.0), 2.4, 0.0, 2.0 * PI)], vec![]),
            // dance: a twirling figure
            Glyph::Dance => (vec![arc((14.0, 4.5), 2.4, 0.0, 2.0 * PI), l(&[(13.6, 7.2), (12.0, 14.0)]), l(&[(19.5, 4.0), (13.2, 9.0), (8.0, 7.0)]),
                l(&[(12.0, 14.0), (16.5, 21.0)]), l(&[(12.0, 14.0), (6.5, 17.5)]), arc((12.0, 12.0), 9.0, deg(160.0), deg(205.0)), arc((12.0, 12.0), 6.8, deg(165.0), deg(200.0))], vec![(20.5, 12.5)]),
            // just rest: a crescent moon and a star
            Glyph::Moon => {
                let mut m = arc((12.0, 12.0), 8.0, deg(70.0), deg(290.0));
                m.extend(arc((17.0, 12.0), 7.85, deg(253.3), deg(106.7)).into_iter().skip(1));
                (vec![m], vec![(18.0, 6.0)])
            }
            // kitchen: a cooking pot, lid on, steam curling out
            Glyph::Kettle => {
                let steam = |x: f32| (0..=8).map(|j| (x + (j as f32 * 0.8).sin() * 0.8, 7.2 - j as f32 * 0.55)).collect::<Vec<P>>();
                (vec![curves((4.0, 12.0), &[[(4.0, 12.0), (4.5, 21.0), (8.0, 21.0)]]).into_iter().chain([(16.0, 21.0)])
                        .chain(curves((16.0, 21.0), &[[(19.5, 21.0), (20.0, 12.0), (20.0, 12.0)]]).into_iter().skip(1)).collect(),
                    l(&[(3.0, 12.0), (21.0, 12.0)]), curves((5.0, 11.0), &[[(6.0, 8.0), (18.0, 8.0), (19.0, 11.0)]]), arc((12.0, 7.3), 1.1, 0.0, 2.0 * PI),
                    l(&[(4.3, 14.0), (1.8, 14.0), (1.8, 16.0), (4.6, 16.0)]), l(&[(19.7, 14.0), (22.2, 14.0), (22.2, 16.0), (19.4, 16.0)]), steam(7.5), steam(16.5)], vec![])
            }
            // meditate: sitting cross-legged, hands on knees, a soft arc of light overhead
            Glyph::Meditate => (vec![arc((12.0, 5.2), 2.4, 0.0, 2.0 * PI), l(&[(12.0, 7.8), (12.0, 15.0)]), l(&[(12.0, 9.8), (8.0, 12.2), (6.2, 15.8)]),
                l(&[(12.0, 9.8), (16.0, 12.2), (17.8, 15.8)]),
                curves((3.5, 18.0), &[[(6.5, 14.5), (10.5, 15.5), (12.0, 17.5)], [(13.5, 15.5), (17.5, 14.5), (20.5, 18.0)], [(16.0, 21.5), (8.0, 21.5), (3.5, 18.0)]])],
                vec![(19.0, 4.5)]),
            // read: a book with a star on its cover and a ribbon bookmark
            Glyph::Book => (vec![l(&[(6.0, 3.0), (18.0, 3.0), (18.0, 20.0), (6.0, 20.0), (6.0, 3.0)]), l(&[(8.5, 3.0), (8.5, 20.0)]), l(&[(15.0, 20.0), (15.0, 23.0), (16.2, 22.0), (17.4, 23.0), (17.4, 20.0)])],
                vec![(13.3, 10.5)]),
            // bedtime: a bed, pillow and blanket, a little z
            Glyph::Bed => (vec![l(&[(3.0, 8.0), (3.0, 21.0)]), l(&[(3.0, 16.5), (21.0, 16.5), (21.0, 21.0)]), ell((6.8, 14.2), 2.4, 1.5, 0.0),
                curves((10.0, 16.5), &[[(10.0, 12.5), (13.0, 12.0), (21.0, 12.8)]]).into_iter().chain([(21.0, 16.5)]).collect(), l(&[(15.0, 3.0), (19.0, 3.0), (15.0, 7.0), (19.0, 7.0)])], vec![]),
            // call someone: a handset and its ring
            Glyph::Phone => (vec![[(8.0, 9.5), (10.0, 6.8), (6.5, 3.3)].to_vec().into_iter()
                    .chain(curves((6.5, 3.3), &[[(3.0, 5.5), (2.5, 10.0), (6.5, 14.5)], [(10.0, 18.5), (15.0, 22.0), (18.5, 20.5)]]).into_iter().skip(1))
                    .chain([(21.0, 18.0), (17.4, 14.2), (14.5, 16.0)])
                    .chain(curves((14.5, 16.0), &[[(11.5, 14.5), (9.5, 12.5), (8.0, 9.5)]]).into_iter().skip(1)).collect(),
                arc((13.0, 11.0), 4.8, deg(-80.0), deg(-10.0)), arc((13.0, 11.0), 8.0, deg(-75.0), deg(-15.0))], vec![]),
            // gratitude: a five-point star
            Glyph::Star => {
                let mut st: Vec<P> = (0..10).map(|j| {
                    let (a, r) = (deg(-90.0 + j as f32 * 36.0), if j % 2 == 0 { 9.5 } else { 4.2 });
                    (12.0 + r * a.cos(), 13.0 + r * a.sin())
                }).collect();
                st.push(st[0]);
                (vec![st], vec![])
            }
            // skincare: a pump bottle
            Glyph::Bottle => {
                let mut b = arc((9.5, 13.0), 2.5, PI, 1.5 * PI);
                b.extend(arc((14.5, 13.0), 2.5, 1.5 * PI, 2.0 * PI));
                b.extend(arc((14.5, 18.5), 2.5, 0.0, 0.5 * PI));
                b.extend(arc((9.5, 18.5), 2.5, 0.5 * PI, PI));
                b.push(b[0]);
                (vec![b, l(&[(10.0, 10.5), (10.0, 8.0), (14.0, 8.0), (14.0, 10.5)]), l(&[(12.0, 8.0), (12.0, 5.0), (17.0, 5.0)]), l(&[(9.0, 5.0), (12.0, 5.0)])], vec![(19.5, 10.0)])
            }
            // laundry: a washing machine
            Glyph::Washer => {
                let mut b = arc((7.5, 6.5), 3.0, PI, 1.5 * PI);
                b.extend(arc((16.5, 6.5), 3.0, 1.5 * PI, 2.0 * PI));
                b.extend(arc((16.5, 18.0), 3.0, 0.0, 0.5 * PI));
                b.extend(arc((7.5, 18.0), 3.0, 0.5 * PI, PI));
                b.push(b[0]);
                (vec![b, arc((12.0, 13.5), 4.8, 0.0, 2.0 * PI), arc((12.0, 13.5), 2.6, deg(200.0), deg(340.0)), arc((7.5, 6.2), 0.6, 0.0, 2.0 * PI), arc((10.0, 6.2), 0.6, 0.0, 2.0 * PI)], vec![])
            }
            // dishes: a plate and soap bubbles
            Glyph::Plate => (vec![arc((10.5, 13.5), 7.5, 0.0, 2.0 * PI), arc((10.5, 13.5), 4.5, 0.0, 2.0 * PI), arc((19.0, 6.0), 1.6, 0.0, 2.0 * PI), arc((20.5, 10.5), 1.1, 0.0, 2.0 * PI),
                arc((15.5, 3.5), 1.0, 0.0, 2.0 * PI)], vec![]),
            // make art: a palette with paint dabs
            Glyph::Palette => (vec![curves((12.0, 4.0), &[[(18.0, 4.0), (21.0, 8.0), (21.0, 12.0)], [(21.0, 16.0), (17.0, 15.0), (15.5, 16.5)], [(14.0, 18.0), (15.5, 21.0), (11.0, 21.0)],
                    [(6.0, 21.0), (3.0, 17.0), (3.0, 12.0)], [(3.0, 7.0), (7.0, 4.0), (12.0, 4.0)]]),
                arc((8.0, 9.5), 1.3, 0.0, 2.0 * PI), arc((12.5, 8.0), 1.3, 0.0, 2.0 * PI), arc((16.8, 9.5), 1.3, 0.0, 2.0 * PI), arc((7.2, 14.5), 1.3, 0.0, 2.0 * PI)], vec![]),
            // fresh air: an open arched window, a breeze coming in
            Glyph::Window => {
                let mut w = vec![(4.0, 21.0)];
                w.extend(arc((12.0, 10.0), 8.0, PI, 2.0 * PI));
                w.extend([(20.0, 21.0), (4.0, 21.0)]);
                (vec![w, l(&[(12.0, 2.0), (12.0, 21.0)]), l(&[(4.0, 13.0), (20.0, 13.0)]), curves((6.0, 17.5), &[[(8.0, 15.5), (10.0, 19.5), (12.0, 17.5)], [(14.0, 15.5), (16.0, 19.5), (18.0, 17.5)]])],
                    vec![(16.0, 7.5)])
            }
            // candle: a lit candle on its dish
            Glyph::Candle => (vec![l(&[(8.5, 20.5), (8.5, 11.0), (15.5, 11.0), (15.5, 20.5)]), l(&[(5.0, 20.5), (19.0, 20.5)]), l(&[(12.0, 11.0), (12.0, 9.2)]),
                curves((12.0, 2.5), &[[(15.0, 5.5), (14.8, 8.8), (12.0, 8.8)], [(9.2, 8.8), (9.0, 5.5), (12.0, 2.5)]]), l(&[(15.5, 11.0), (15.5, 13.5)])], vec![]),
            // pray: hands pressed together
            Glyph::Pray => {
                let hand = |sx: f32| curves((12.0, 3.5), &[[(12.0 + 2.6 * sx, 4.5), (12.0 + 4.0 * sx, 9.0), (12.0 + 4.0 * sx, 13.0)]]).into_iter()
                    .chain([(12.0 + 7.0 * sx, 17.0), (12.0 + 4.5 * sx, 20.0), (12.0, 16.0)]).collect::<Vec<P>>();
                (vec![hand(1.0), hand(-1.0), l(&[(12.0, 3.5), (12.0, 16.0)])], vec![(19.0, 4.5)])
            }
            // yoga: warrior pose, arms wide, front knee bent
            Glyph::Yoga => (vec![arc((12.0, 4.8), 2.4, 0.0, 2.0 * PI), l(&[(12.0, 7.4), (12.0, 13.5)]), l(&[(2.5, 9.5), (21.5, 9.5)]),
                l(&[(12.0, 13.5), (17.0, 15.5), (17.5, 21.5)]), l(&[(12.0, 13.5), (5.0, 21.5)]), l(&[(3.0, 21.5), (21.0, 21.5)])], vec![]),
            // learn: a pencil
            Glyph::Pencil => {
                let (n, h) = (vec2(1.0, 1.0).normalize() * 2.3, |v: Vec2| (v.x, v.y));
                let (tip, a, e, b) = (vec2(4.5, 19.5), vec2(8.0, 16.0), vec2(15.5, 8.5), vec2(18.0, 6.0));
                (vec![vec![h(tip), h(a + n), h(b + n), h(b - n), h(a - n), h(tip)], l(&[h(a + n), h(a - n)]), l(&[h(e + n), h(e - n)])], vec![(19.5, 17.0)])
            }
            // veggies: a carrot and its leaves
            Glyph::Carrot => (vec![curves((4.5, 20.5), &[[(8.0, 16.0), (11.0, 12.0), (13.0, 9.0)], [(14.5, 7.5), (17.0, 9.0), (15.5, 11.0)], [(12.0, 14.5), (8.0, 18.0), (4.5, 20.5)]]),
                l(&[(9.0, 15.0), (10.5, 16.0)]), l(&[(11.5, 11.8), (13.0, 12.8)]), l(&[(15.5, 8.0), (16.0, 2.5)]), l(&[(15.5, 8.0), (19.5, 4.0)]), l(&[(15.5, 8.0), (21.0, 7.5)])], vec![]),
            // phone down: a phone asleep, a moon on its screen
            Glyph::PhoneDown => {
                let mut b = arc((9.5, 5.5), 2.5, PI, 1.5 * PI);
                b.extend(arc((14.5, 5.5), 2.5, 1.5 * PI, 2.0 * PI));
                b.extend(arc((14.5, 18.5), 2.5, 0.0, 0.5 * PI));
                b.extend(arc((9.5, 18.5), 2.5, 0.5 * PI, PI));
                b.push(b[0]);
                let mut m = arc((12.0, 12.0), 3.6, deg(60.0), deg(300.0));
                m.extend(arc((14.2, 12.0), 3.1, deg(237.0), deg(123.0)).into_iter().skip(1));
                (vec![b, m, l(&[(10.5, 19.0), (13.5, 19.0)])], vec![(20.0, 4.0)])
            }
            // bath: a tub, a tap and bubbles
            Glyph::Bath => (vec![l(&[(3.0, 12.0), (21.0, 12.0)]), curves((4.0, 12.0), &[[(4.0, 18.0), (6.0, 19.0), (9.0, 19.0)]]).into_iter().chain([(15.0, 19.0)])
                    .chain(curves((15.0, 19.0), &[[(18.0, 19.0), (20.0, 18.0), (20.0, 12.0)]]).into_iter().skip(1)).collect(),
                l(&[(7.0, 19.0), (6.0, 21.5)]), l(&[(17.0, 19.0), (18.0, 21.5)]), l(&[(5.0, 12.0), (5.0, 5.5), (8.5, 5.5), (8.5, 7.0)]),
                arc((12.0, 9.0), 1.8, 0.0, 2.0 * PI), arc((15.8, 7.2), 1.3, 0.0, 2.0 * PI), arc((18.3, 9.8), 1.0, 0.0, 2.0 * PI)], vec![]),
            // yarn: a ball of yarn, its strand trailing off
            Glyph::Yarn => (vec![arc((11.0, 11.5), 7.5, 0.0, 2.0 * PI), curves((5.0, 7.0), &[[(9.0, 8.5), (13.0, 13.5), (13.5, 18.8)]]), curves((8.0, 4.5), &[[(12.0, 6.0), (16.5, 10.5), (17.5, 15.0)]]),
                curves((4.0, 12.5), &[[(7.0, 13.0), (9.0, 15.5), (9.0, 18.5)]]), curves((16.5, 16.5), &[[(19.5, 18.0), (22.0, 20.0), (19.0, 22.0)]])], vec![]),
            // laugh: happy closed eyes and a big open smile
            Glyph::Laugh => (vec![arc((12.0, 12.5), 8.5, 0.0, 2.0 * PI), l(&[(7.5, 11.0), (9.0, 9.3), (10.5, 11.0)]), l(&[(13.5, 11.0), (15.0, 9.3), (16.5, 11.0)]),
                l(&[(8.0, 14.0), (16.0, 14.0)]), curves((16.0, 14.0), &[[(16.0, 18.5), (8.0, 18.5), (8.0, 14.0)]])], vec![]),
            // write a letter: an envelope with a heart seal
            Glyph::Letter => (vec![l(&[(3.0, 6.0), (21.0, 6.0), (21.0, 19.0), (3.0, 19.0), (3.0, 6.0)]), l(&[(3.0, 6.0), (12.0, 13.0), (21.0, 6.0)]), heart((12.0, 14.2), 0.45)], vec![]),
            Glyph::Initial => (vec![], vec![]),
        }
    }

    /// A four-point star about `c`, drawn as a line.
    fn star(c: P) -> Vec<P> {
        (0..9).map(|j| {
            let (a, r) = (j as f32 * PI / 4.0, if j % 2 == 0 { 2.4 } else { 0.8 });
            (c.0 + r * a.sin(), c.1 - r * a.cos())
        }).collect()
    }

    /// Every path `g` is drawn with: its lines, then its little stars.
    pub fn shapes(g: Glyph) -> Vec<Vec<P>> {
        let (mut paths, stars) = parts(g);
        paths.extend(stars.into_iter().map(star));
        paths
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

/// The nightlight's waxing moon. On every horizontal chord, the illuminated width is the rested fraction.
pub fn rest_moon(c: Vec2, r: f32, f: f32, m: f32) {
    Jewels::new().glow(c, r * 2.0, fade(CREAM_GLOW, 0.18 + 0.2 * f));
    draw_circle(c.x, c.y, r, NIGHT_DISC);
    if f >= 1.0 {
        draw_circle(c.x, c.y, r, CREAM_PALE);
    } else if f > 0.0 {
        let rows = (2.0 * r).ceil() as usize;
        let height = 2.0 * r / rows as f32;
        for row in 0..rows {
            let y = -r + row as f32 * height;
            let dy = y + height * 0.5;
            let right = (r * r - dy * dy).max(0.0).sqrt();
            let lit = 2.0 * right * f;
            draw_rectangle(c.x + right - lit, c.y + y, lit, height, CREAM_PALE);
        }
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
    /// The garden (#986): a leaf in light line with its midrib, a star at its tip and one at its stem.
    Leaf,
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
            crate::dotted(&trail, 3.5 * m, 0.9 * m, fade(LIGHT[gem], 0.9));
            for (i, (q, s)) in [(trail[0], 4.5), (trail[1], 4.5), (trail[2], 9.5)].into_iter().enumerate() {
                star(q, s, gem, i);
            }
        }
        Stars::Leaf => {
            let gem = Gem::MINT;
            let (base, tip) = (p(-13.0, 15.0), p(14.0, -15.0));
            let side = (tip - base).perp().normalize();
            let edge = |s: f32| -> Vec<Vec2> { (0..=12).map(|i| i as f32 / 12.0).map(|t| base.lerp(tip, t) + side * s * 10.0 * m * (t * std::f32::consts::PI).sin()).collect() };
            for half in [edge(1.0), edge(-1.0)] {
                for w in half.windows(2) {
                    draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 2.0 * m, fade(WHITE, 0.9));
                }
            }
            draw_line(base.x, base.y, tip.x, tip.y, 1.2 * m, fade(WHITE, 0.55)); // the midrib
            let stem = p(-19.0, 20.0);
            draw_line(base.x, base.y, stem.x, stem.y, 1.6 * m, fade(LIGHT[gem], 0.8));
            for (i, (q, s)) in [(tip, 8.0), (stem, 5.0)].into_iter().enumerate() {
                star(q, s, gem, i);
            }
        }
    }
}

/// The one thing a poured colour makes likelier, as a tiny picture about `c`, `r` out (no numbers).
pub fn reward(jw: &Jewels, gem: usize, c: Vec2, r: f32, now: f32) {
    jw.glow(c, r * 2.2, fade(GEMS[gem], 0.55));
    match gem {
        0 => {
            // a gift: a box with its ribbon
            draw_rectangle(c.x - r * 0.8, c.y - r * 0.5, r * 1.6, r * 1.2, mix(GEMS[0], WHITE, 0.3));
            draw_rectangle(c.x - r * 0.12, c.y - r * 0.5, r * 0.24, r * 1.2, CREAM);
            jw.glow(c + vec2(0.0, -r * 0.6), r * 0.6, fade(CREAM, 0.7));
        }
        1 => crate::screens::kitchen::dish(coven_meta::kitchen::Dish::PumpkinSoup, c + vec2(0.0, r * 0.9), r * 2.4, 1.0),
        2 => {
            // a golden egg
            crate::stage::draw_ellipse(c.x, c.y, r * 0.7, r * 0.95, 0.0, crate::ui::theme::STAR_GOLD);
            jw.glow(c + vec2(r * 0.2, -r * 0.3), r * 0.4, fade(WHITE, 0.8));
        }
        3 => {
            // a bloom: five petals, the shimmer over it
            for j in 0..5 {
                let q = c + Vec2::from_angle(j as f32 * TAU / 5.0) * r * 0.55;
                draw_circle(q.x, q.y, r * 0.45, mix(GEMS[3], WHITE, 0.35));
            }
            draw_circle(c.x, c.y, r * 0.3, crate::ui::theme::STAR_GOLD);
            crate::screens::garden::shimmer(jw, c, r, now);
        }
        4 => {
            // a bright idea: a lamp bulb
            draw_circle(c.x, c.y - r * 0.15, r * 0.65, LAMP);
            draw_rectangle(c.x - r * 0.3, c.y + r * 0.45, r * 0.6, r * 0.3, SILVER);
            jw.glow(c, r * 0.9, fade(WHITE, 0.6));
        }
        _ => {
            // a crystal
            let pts = [c + vec2(0.0, -r), c + vec2(r * 0.6, -r * 0.1), c + vec2(0.0, r), c + vec2(-r * 0.6, -r * 0.1)];
            draw_triangle(pts[0], pts[1], pts[3], mix(GEMS[5], WHITE, 0.45));
            draw_triangle(pts[1], pts[2], pts[3], mix(GEMS[5], WHITE, 0.2));
            jw.glow(c + vec2(r * 0.2, -r * 0.3), r * 0.4, fade(WHITE, 0.8));
        }
    }
}

/// One little moon (#1472): okay is full and smiling, tired is half-lit under a nightcap, sad peeks under a rain cloud.
pub fn mood_moon(jw: &Jewels, c: Vec2, r: f32, face: coven_meta::mood::Feeling, on: bool, t: f32) {
    let ink = fade(crate::ui::theme::MOON_INK, 0.95);
    if on {
        jw.glow(c, r * (2.3 + 0.15 * (t * 2.0).sin()), fade(crate::ui::theme::PINK_HI, 0.8));
        draw_circle_lines(c.x, c.y, r * 1.45, 2.0, fade(crate::ui::theme::PINK_HI, 0.95));
    } else {
        jw.glow(c, r * 2.0, fade(MOON_GLOW, 0.5 + 0.2 * (t * 1.3).sin()));
    }
    let (eye, dy) = (r * 0.32, r * 0.1);
    let eyes = |dy: f32| [-1.0, 1.0].map(|s| draw_circle(c.x + s * eye, c.y + dy, r * 0.09, ink));
    match face {
        coven_meta::mood::Feeling::Okay => {
            draw_circle(c.x, c.y, r, crate::ui::theme::STAR_GOLD);
            eyes(-dy);
            draw_arc(c.x, c.y + r * 0.05, 14, r * 0.3, 0.0, 1.6, 180.0, ink);
        }
        coven_meta::mood::Feeling::Tired => {
            draw_circle(c.x, c.y, r, fade(crate::ui::theme::STAR_GOLD, 0.85));
            draw_circle_lines(c.x, c.y, r, 1.5, fade(WHITE, 0.5)); // a pale rim keeps the half-lit moon on the night sky
            for s in [-1.0, 1.0] {
                draw_line(c.x + s * eye - r * 0.12, c.y - dy, c.x + s * eye + r * 0.12, c.y - dy, 1.6, ink);
            }
            draw_triangle(vec2(c.x - r * 0.7, c.y - r * 0.55), vec2(c.x + r * 0.9, c.y - r * 1.5), vec2(c.x + r * 0.2, c.y - r * 0.9), crate::ui::theme::NIGHTCAP);
            draw_line(c.x - r * 0.7, c.y - r * 0.55, c.x + r * 0.2, c.y - r * 0.9, 1.5, fade(WHITE, 0.6)); // light rim on the cap
            draw_circle(c.x + r * 0.9, c.y - r * 1.5, r * 0.16, WHITE);
            text(Style::Handwriting.px(r * 0.8).tint(SILVER), "z", c + vec2(r * 1.15, -r * 0.3), 0.5);
        }
        coven_meta::mood::Feeling::Sad => {
            draw_circle(c.x, c.y + r * 0.15, r * 0.9, crate::ui::theme::STAR_GOLD);
            eyes(dy);
            draw_arc(c.x, c.y + r * 0.7, 14, r * 0.28, 180.0, 1.6, 180.0, ink);
            let cloud = crate::ui::theme::LABEL;
            draw_circle(c.x - r * 0.45, c.y - r * 0.6, r * 0.45, cloud);
            draw_circle(c.x + r * 0.35, c.y - r * 0.7, r * 0.55, cloud);
            draw_rectangle(c.x - r * 0.9, c.y - r * 0.6, r * 1.8, r * 0.38, cloud);
            let fall = (t * 1.5).fract();
            draw_line(c.x + r * 0.5, c.y - r * 0.1 + fall * r * 0.5, c.x + r * 0.5, c.y + r * 0.1 + fall * r * 0.5, 1.6, crate::ui::theme::RAIN);
        }
    }
}

#[cfg(test)]
mod body_tests {
    use super::*;

    #[test]
    fn every_offered_glyph_draws_something() {
        let _serial = crate::ui::local::serial();
        for g in coven_meta::body_charm::ALL {
            assert!(!charm_shapes::shapes(g).is_empty(), "{g:?} has no paths");
        }
    }
}
