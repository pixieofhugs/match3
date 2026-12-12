//! Board elements (blockers, star seeds) and satchel item icons, drawn procedurally in the sigils'
//! language: soft glows, star sparkles, silver and pearls. Rules: design/levels.md. Art notes: design/level-art.md.
//! Sizes: `h` is half a board cell; everything is drawn in units of it.
use crate::jewel::{clock, loop_env, draw_circle, draw_circle_lines, hash, keys, pearl, silver_line, silver_path, silver_ring, sparkle, Jewels, GEMS, LIGHT, SHAPES};
use crate::stage::{draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use crate::ui::theme::ART_OUTLINE;

/// The invaders' magic: a hot orchid used only as small accents (knots, runes, thorn tips).
pub(crate) const HEX: Color = Color::new(0.96, 0.42, 0.86, 1.0);

pub(crate) fn rgba(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
pub(crate) fn lerp(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
/// Filled convex shape, fanned from `c`.
pub(crate) fn fan(c: Vec2, pts: &[Vec2], col: Color) {
    for i in 0..pts.len() {
        draw_triangle(c, pts[i], pts[(i + 1) % pts.len()], col);
    }
}
pub(crate) fn ellipse(c: Vec2, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<Vec2> {
    let (s, co) = rot.sin_cos();
    (0..n).map(|i| {
        let a = i as f32 * TAU / n as f32;
        let (x, y) = (a.cos() * rx, a.sin() * ry);
        c + vec2(x * co - y * s, x * s + y * co)
    }).collect()
}
pub(crate) fn polyline(pts: &[Vec2], w: f32, col: Color) {
    for p in pts.windows(2) {
        draw_line(p[0].x, p[0].y, p[1].x, p[1].y, w, col);
        draw_circle(p[1].x, p[1].y, w * 0.5, col);
    }
}
/// A small arc as a polyline (angles in radians, y down).
pub(crate) fn arc(c: Vec2, r: f32, a0: f32, a1: f32) -> Vec<Vec2> {
    (0..=10).map(|i| c + Vec2::from_angle(a0 + (a1 - a0) * i as f32 / 10.0) * r).collect()
}
fn twinkle(t: f32, seed: u32, k: u32) -> f32 {
    keys(clock(t, seed, k, 4.0, 5.0), &[(0.0, 0.0), (0.88, 0.0), (0.93, 1.0), (1.0, 0.0)])
}

impl Jewels {
    /// Gloom cloud with 1-3 layers. Layers read three ways: colour darkens, the cloud grows a
    /// second tier, and pips along its belly count what's left. A storm cloud (3) flickers lightning.
    pub fn cloud(&self, c: Vec2, h: f32, layers: u8, t: f32, seed: u32) {
        let l = layers.clamp(1, 3) as usize;
        let body = [Color::new(0.74, 0.70, 0.90, 1.0), Color::new(0.55, 0.49, 0.74, 1.0), Color::new(0.36, 0.30, 0.54, 1.0)][l - 1];
        let drift = vec2((t * 0.6 + hash(seed, 1) * TAU).sin(), (t * 0.43 + hash(seed, 2) * TAU).sin() * 0.5) * h * 0.03;
        let c = c + drift;
        self.glow(c, h * 1.5, rgba(body, 0.35));
        // puffs: (x, y, r) in units of h; a second, higher tier from 2 layers up
        let mut puffs = vec![(-0.5, 0.2, 0.38), (0.5, 0.2, 0.38), (-0.18, 0.3, 0.42), (0.22, 0.3, 0.42), (0.0, -0.05, 0.52)];
        if l >= 2 {
            puffs.extend([(-0.42, -0.25, 0.3), (0.42, -0.22, 0.3), (0.0, -0.48, 0.34)]);
        }
        let at = |(x, y, _): (f32, f32, f32)| c + vec2(x, y) * h;
        for &p in &puffs {
            let q = at(p);
            draw_circle(q.x, q.y, (p.2 + 0.07) * h, ART_OUTLINE);
        }
        let shade = lerp(body, ART_OUTLINE, 0.35);
        for &p in &puffs {
            let q = at(p);
            draw_circle(q.x, q.y + p.2 * h * 0.12, p.2 * h, shade);
        }
        for &p in &puffs {
            let q = at(p);
            draw_circle(q.x, q.y - p.2 * h * 0.08, p.2 * h * 0.92, body);
        }
        for &p in puffs.iter().filter(|p| p.1 < 0.25) {
            let q = at(p) - vec2(0.3, 0.38) * p.2 * h;
            draw_circle(q.x, q.y, p.2 * h * 0.32, rgba(WHITE, 0.35));
        }
        // a sleepy, grumpy face: closed eyes, a small pout; the storm frowns
        let ink = lerp(ART_OUTLINE, body, 0.15);
        let face = c + vec2(0.0, 0.12 * h);
        for side in [-1.0f32, 1.0] {
            let e = face + vec2(side * 0.24 * h, 0.0);
            polyline(&arc(e, 0.09 * h, 0.15 * PI, 0.85 * PI), h * 0.045, ink);
            if l == 3 {
                let b = e - vec2(0.0, 0.17 * h);
                draw_line(b.x - side * 0.1 * h, b.y - 0.04 * h, b.x + side * 0.08 * h, b.y + 0.03 * h, h * 0.045, ink);
            }
        }
        polyline(&arc(face + vec2(0.0, 0.2 * h), 0.07 * h, 1.15 * PI, 1.85 * PI), h * 0.04, ink);
        for side in [-1.0f32, 1.0] {
            draw_circle(face.x + side * 0.38 * h, face.y + 0.1 * h, 0.07 * h, Color::new(1.0, 0.6, 0.78, 0.35));
        }
        // layer pips: little stars along the belly
        for k in 0..l {
            let q = c + vec2((k as f32 - (l as f32 - 1.0) / 2.0) * 0.2 * h, 0.58 * h);
            sparkle(q, 0.1 * h, 45.0, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        if l == 3 {
            let u = clock(t, seed, 3, 3.5, 2.5);
            let flash = keys(u, &[(0.0, 0.0), (0.8, 0.0), (0.83, 1.0), (0.87, 0.2), (0.9, 0.9), (1.0, 0.0)]);
            let bolt = [vec2(0.08, 0.55), vec2(-0.08, 0.78), vec2(0.06, 0.78), vec2(-0.1, 1.0)].map(|p| c + p * h);
            self.glow(bolt[2], h * 0.5, Color::new(1.0, 0.95, 0.6, 0.3 + 0.5 * flash));
            polyline(&bolt, h * 0.07, Color::new(1.0, 0.96, 0.7, 0.55 + 0.45 * flash));
        }
    }

    /// Frost under a piece (1 or 2 layers), filling the cell tile so neighbours join up.
    /// A six-armed stave sits in the corner (the mint sigil's cousin, drawn as ice).
    pub fn frost(&self, c: Vec2, h: f32, layers: u8, t: f32, seed: u32) {
        let deep = layers >= 2;
        let s = h * 0.96;
        let ice = if deep { Color::new(0.62, 0.80, 1.0, 0.72) } else { Color::new(0.70, 0.86, 1.0, 0.42) };
        draw_rectangle(c.x - s, c.y - s, 2.0 * s, 2.0 * s, ice);
        let rim = Color::new(0.92, 0.97, 1.0, if deep { 0.9 } else { 0.6 });
        draw_rectangle_lines(c.x - s, c.y - s, 2.0 * s, 2.0 * s, h * 0.05, rim);
        if deep {
            let i = s * 0.8;
            draw_rectangle_lines(c.x - i, c.y - i, 2.0 * i, 2.0 * i, h * 0.03, rgba(rim, 0.6));
        }
        let flake = |at: Vec2, r: f32| {
            for k in 0..6 {
                let d = Vec2::from_angle(k as f32 * TAU / 6.0 + PI / 6.0);
                let tip = at + d * r;
                draw_line(at.x, at.y, tip.x, tip.y, h * 0.035, rgba(WHITE, 0.85));
                for sgn in [-1.0f32, 1.0] {
                    let b = at + d * r * 0.6;
                    let prong = b + Vec2::from_angle(k as f32 * TAU / 6.0 + PI / 6.0 + sgn * 0.7) * r * 0.32;
                    draw_line(b.x, b.y, prong.x, prong.y, h * 0.025, rgba(WHITE, 0.7));
                }
            }
            draw_circle(at.x, at.y, h * 0.04, WHITE);
        };
        flake(c + vec2(-0.62, -0.62) * h, 0.26 * h);
        if deep {
            flake(c + vec2(0.62, 0.62) * h, 0.26 * h);
        }
        for k in 0..5 {
            let q = c + vec2(hash(seed, 10 + k) * 1.7 - 0.85, hash(seed, 20 + k) * 1.7 - 0.85) * h;
            let tw = twinkle(t, seed, 30 + k);
            draw_circle(q.x, q.y, h * 0.03, rgba(WHITE, 0.5 + 0.5 * tw));
            if tw > 0.01 {
                sparkle(q, h * 0.18 * tw, 45.0, rgba(WHITE, tw));
            }
        }
    }

    /// Star seed: a pearly seed with a sprout and a star at its tip. Colourless on purpose
    /// (pearl and white), and seed-shaped, so it never reads as a gem.
    pub fn star_seed(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        self.glow(c, h * 1.3, Color::new(1.0, 0.95, 0.85, 0.45));
        let body_c = c + vec2(0.0, 0.18 * h);
        let tilt = 0.12 * (t * 0.9 + hash(seed, 1) * TAU).sin();
        let shape: Vec<Vec2> = (0..24).map(|i| {
            let a = i as f32 * TAU / 24.0;
            // an egg, longer and narrower above: a seed, not a circle gem
            let up = (-a.sin()).max(0.0);
            let p = vec2(a.cos() * 0.4 * (1.0 - 0.25 * up), a.sin() * if up > 0.0 { 0.56 } else { 0.4 });
            body_c + p.rotate(Vec2::from_angle(tilt)) * h
        }).collect();
        let outline: Vec<Vec2> = shape.iter().map(|&p| body_c + (p - body_c) * 1.14).collect();
        fan(body_c, &outline, ART_OUTLINE);
        fan(body_c, &shape, Color::new(0.86, 0.82, 0.96, 1.0));
        let inner: Vec<Vec2> = shape.iter().map(|&p| body_c + (p - body_c) * 0.78 - vec2(0.05, 0.07) * h).collect();
        fan(body_c - vec2(0.05, 0.07) * h, &inner, Color::new(0.97, 0.95, 1.0, 1.0));
        draw_circle(body_c.x - 0.15 * h, body_c.y - 0.12 * h, 0.08 * h, WHITE);
        // a seam down the seed, like a real seed's ridge
        polyline(&arc(body_c + vec2(0.35, 0.0) * h, 0.42 * h, 0.8 * PI, 1.2 * PI), h * 0.03, Color::new(0.7, 0.64, 0.86, 1.0));
        // the sprout sways, the star at its tip twinkles
        let sway = 0.25 * (t * 1.3 + hash(seed, 3) * TAU).sin();
        let base = body_c - vec2(0.0, 0.48 * h);
        let tip = base + Vec2::from_angle(-PI / 2.0 + sway * 0.6) * 0.36 * h;
        draw_line(base.x, base.y, tip.x, tip.y, h * 0.07, Color::new(0.85, 1.0, 0.92, 1.0));
        for sgn in [-1.0f32, 1.0] {
            let leaf = ellipse(base.lerp(tip, 0.55) + vec2(sgn * 0.14, 0.0) * h, 0.15 * h, 0.07 * h, sgn * -0.5 + sway * 0.5, 12);
            fan(base.lerp(tip, 0.55) + vec2(sgn * 0.14, 0.0) * h, &leaf, Color::new(0.82, 0.98, 0.9, 1.0));
        }
        let tw = twinkle(t, seed, 7);
        self.glow(tip, h * (0.5 + 0.3 * tw), Color::new(1.0, 0.95, 0.7, 0.8));
        sparkle(tip, h * (0.28 + 0.12 * tw), 45.0 * tw, WHITE);
    }

    /// Hex ribbon, drawn over a gem: two plum bands tied in a bow, the knot holding a hexed eye.
    pub fn ribbon(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let plum = Color::new(0.38, 0.14, 0.46, 0.95);
        let edge = Color::new(0.66, 0.36, 0.76, 1.0);
        let s = h * 0.9;
        for d in [vec2(1.0, 1.0), vec2(1.0, -1.0)] {
            let (a, b) = (c - d * s * 0.92, c + d * s * 0.92);
            draw_line(a.x, a.y, b.x, b.y, h * 0.2, ART_OUTLINE);
            draw_line(a.x, a.y, b.x, b.y, h * 0.14, plum);
            let n = vec2(-d.y, d.x).normalize() * h * 0.05;
            draw_line(a.x + n.x, a.y + n.y, b.x + n.x, b.y + n.y, h * 0.03, edge);
            // silver stitching along the band
            for k in 1..8 {
                let q = a.lerp(b, k as f32 / 8.0) - n * 0.5;
                draw_circle(q.x, q.y, h * 0.018, rgba(WHITE, 0.7));
            }
        }
        // the bow: two loops and two tails, sat at the top
        let knot = c + vec2(0.55, -0.55) * h;
        let flutter = 0.08 * (t * 2.0 + hash(seed, 1) * TAU).sin();
        for sgn in [-1.0f32, 1.0] {
            let loop_c = knot + vec2(sgn * 0.22, -0.1) * h;
            let pts = ellipse(loop_c, 0.21 * h, 0.13 * h, sgn * (0.35 + flutter), 16);
            fan(loop_c, &pts.iter().map(|&p| loop_c + (p - loop_c) * 1.22).collect::<Vec<_>>(), ART_OUTLINE);
            fan(loop_c, &pts, plum);
            let hole = ellipse(loop_c + vec2(sgn * 0.03, 0.0) * h, 0.08 * h, 0.045 * h, sgn * 0.35, 12);
            fan(loop_c + vec2(sgn * 0.04, 0.0) * h, &hole, Color::new(0.2, 0.06, 0.26, 1.0));
            let tail = [knot, knot + vec2(sgn * 0.12, 0.32) * h, knot + vec2(sgn * 0.23, 0.27) * h];
            draw_triangle(tail[0], tail[1], tail[2], plum);
        }
        draw_circle(knot.x, knot.y, 0.17 * h, ART_OUTLINE);
        draw_circle(knot.x, knot.y, 0.13 * h, plum);
        // the hex: a little glowing eye, half-lidded
        let pulse = 0.6 + 0.4 * (t * 2.4 + hash(seed, 2) * TAU).sin().abs();
        self.glow(knot, h * 0.35, rgba(HEX, 0.5 * pulse));
        let lid_top = arc(knot + vec2(0.0, 0.07) * h, 0.12 * h, 1.15 * PI, 1.85 * PI);
        polyline(&lid_top, h * 0.035, HEX);
        draw_circle(knot.x, knot.y + 0.015 * h, 0.035 * h, rgba(WHITE, pulse));
    }

    /// Mana jar of gem colour `ci`, filled `fill` of 6. The gem's shape on the glass names the
    /// colour for colour-blind players; six star ticks count the charges.
    pub fn jar(&self, c: Vec2, h: f32, ci: usize, fill: u8, t: f32, seed: u32) {
        let g = GEMS[ci];
        let bowl = c + vec2(0.0, 0.18 * h);
        let br = 0.62 * h;
        let f = fill.min(6) as f32 / 6.0;
        self.glow(bowl, h * 1.2, rgba(g, 0.18 + 0.35 * f));
        // neck behind the bowl
        draw_rectangle(c.x - 0.26 * h, c.y - 0.62 * h, 0.52 * h, 0.4 * h, ART_OUTLINE);
        draw_rectangle(c.x - 0.2 * h, c.y - 0.58 * h, 0.4 * h, 0.36 * h, Color::new(0.75, 0.8, 0.95, 0.25));
        draw_circle(bowl.x, bowl.y, br * 1.1, ART_OUTLINE);
        draw_circle(bowl.x, bowl.y, br * 1.04, lerp(ART_OUTLINE, g, 0.7));
        // empty glass still shows its colour: the gem's hue over the night plate
        draw_circle(bowl.x, bowl.y, br, lerp(Color::new(0.14, 0.09, 0.3, 1.0), g, 0.32));
        // liquid: the disc below the fill line, fanned from a point inside it
        if f > 0.0 {
            let level = bowl.y + br - 2.0 * br * f * 0.92;
            let wob = 0.03 * h * (t * 3.0 + hash(seed, 1) * TAU).sin();
            let pts: Vec<Vec2> = (0..32).map(|i| {
                let q = bowl + Vec2::from_angle(i as f32 * TAU / 32.0) * br * 0.94;
                vec2(q.x, q.y.max(level + wob * (q.x - bowl.x) / br))
            }).collect();
            let inside = vec2(bowl.x, (level + bowl.y + br) / 2.0);
            fan(inside, &pts, g);
            self.glow(inside, br * 0.9, rgba(LIGHT[ci], 0.45));
            let w = (br * br - (level - bowl.y).powi(2)).max(0.0).sqrt() * 0.94;
            draw_line(bowl.x - w, level - wob, bowl.x + w, level + wob, h * 0.04, rgba(LIGHT[ci], 0.9));
            for k in 0..3 {
                let u = (t * 0.5 + hash(seed, 10 + k)).fract();
                let q = vec2(bowl.x + (hash(seed, 20 + k) - 0.5) * br, bowl.y + br * 0.8 - u * (bowl.y + br * 0.8 - level));
                draw_circle_lines(q.x, q.y, h * 0.04, h * 0.015, rgba(WHITE, bubble_alpha(u)));
            }
        }
        // glass shine
        polyline(&arc(bowl, br * 0.8, 1.05 * PI, 1.35 * PI), h * 0.06, rgba(WHITE, 0.55));
        // the gem's shape, etched on the glass
        let (sides, rot, k) = SHAPES[ci];
        let n = if sides == 0 { 20 } else { sides as usize };
        let mark: Vec<Vec2> = (0..=n).map(|i| bowl + vec2(0.0, 0.08 * h) + Vec2::from_angle(rot.to_radians() + i as f32 * TAU / n as f32) * 0.2 * k * h).collect();
        polyline(&mark, h * 0.045, rgba(LIGHT[ci], 0.95));
        // charge ticks: six stars round the bowl's lower rim, lit as it fills
        for i in 0..6 {
            let a = PI * (0.15 + 0.7 * i as f32 / 5.0);
            let q = bowl + Vec2::from_angle(PI - a) * br * 1.22 + vec2(0.0, 0.0);
            let lit = (i as f32) < fill as f32;
            sparkle(q, h * if lit { 0.13 } else { 0.08 }, 45.0, if lit { WHITE } else { rgba(WHITE, 0.3) });
        }
        // silver lid and pearl knob
        silver_line(c + vec2(-0.3, -0.62) * h, c + vec2(0.3, -0.62) * h, h * 0.14);
        pearl(c + vec2(0.0, -0.78) * h, 0.1 * h);
    }

    /// Hex stone: a dark carved stone with a wizard's eye seal. Only power pieces crack it,
    /// so it's heavy, matte and unmatchable: no gem colour, no glassy shine.
    pub fn stone(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let pts: Vec<Vec2> = (0..9).map(|i| {
            let a = i as f32 * TAU / 9.0 + 0.2;
            c + vec2(a.cos(), a.sin() * 0.92) * h * (0.78 + 0.1 * hash(seed, i))
        }).collect();
        fan(c, &pts.iter().map(|&p| c + (p - c) * 1.1).collect::<Vec<_>>(), ART_OUTLINE);
        fan(c, &pts, Color::new(0.24, 0.22, 0.33, 1.0));
        let top: Vec<Vec2> = pts.iter().map(|&p| c - vec2(0.04, 0.1) * h + (p - c) * 0.8).collect();
        fan(c - vec2(0.04, 0.1) * h, &top, Color::new(0.36, 0.33, 0.47, 1.0));
        polyline(&[pts[5], pts[5].lerp(c, 0.35), pts[5].lerp(c, 0.35) + vec2(0.1, 0.12) * h], h * 0.035, ART_OUTLINE);
        polyline(&[pts[1], pts[1].lerp(c, 0.3) + vec2(-0.05, 0.0) * h], h * 0.03, ART_OUTLINE);
        // the seal: a ring with an almond eye; it wakes now and then
        let s = c - vec2(0.04, 0.08) * h;
        let wake = keys(clock(t, seed, 4, 4.5, 2.0), &[(0.0, 0.4), (0.7, 0.4), (0.78, 1.0), (0.9, 1.0), (1.0, 0.4)]);
        self.glow(s, h * 0.6, rgba(HEX, 0.35 * wake));
        draw_circle_lines(s.x, s.y, 0.38 * h, h * 0.04, rgba(HEX, 0.4 + 0.4 * wake));
        for k in 0..8 {
            let q = s + Vec2::from_angle(k as f32 * TAU / 8.0) * 0.38 * h;
            draw_circle(q.x, q.y, h * 0.035, rgba(HEX, 0.5 + 0.5 * wake));
        }
        let open = 0.35 + 0.65 * wake;
        let lids: Vec<Vec2> = (0..=12).map(|i| {
            let x = -1.0 + 2.0 * i as f32 / 12.0;
            s + vec2(x * 0.24, -(1.0 - x * x) * 0.13 * open) * h
        }).chain((0..=12).map(|i| {
            let x = 1.0 - 2.0 * i as f32 / 12.0;
            s + vec2(x * 0.24, (1.0 - x * x) * 0.13 * open) * h
        })).collect();
        polyline(&lids, h * 0.04, rgba(HEX, 0.6 + 0.4 * wake));
        draw_circle(s.x, s.y, 0.06 * h * open, rgba(Color::new(1.0, 0.85, 0.97, 1.0), 0.5 + 0.5 * wake));
    }

    /// Hex bramble: plum vines with thorns curling over the cell, and a sleeping hex-bud
    /// at the heart that it grows from. It writhes a little, so it reads as alive.
    pub fn bramble(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let vine = Color::new(0.34, 0.16, 0.36, 1.0);
        let lit = Color::new(0.58, 0.3, 0.56, 1.0);
        for k in 0..4 {
            let a0 = k as f32 * TAU / 4.0 + hash(seed, k) * 0.6;
            let ph = t * 0.8 + hash(seed, 10 + k) * TAU;
            let pts: Vec<Vec2> = (0..=14).map(|i| {
                let u = i as f32 / 14.0;
                let r = (0.95 - 0.85 * u) * h;
                let a = a0 + u * 2.2 + 0.08 * (ph + u * 5.0).sin();
                c + Vec2::from_angle(a) * r
            }).collect();
            polyline(&pts, h * 0.2, ART_OUTLINE);
            polyline(&pts, h * 0.13, vine);
            polyline(&pts[..10], h * 0.03, lit);
            for i in (2..13).step_by(2) {
                let d = (pts[i + 1] - pts[i - 1]).normalize_or_zero();
                let side = if i % 4 == 0 { 1.0 } else { -1.0 };
                let n = vec2(-d.y, d.x) * side;
                let tip = pts[i] + n * h * 0.17 + d * h * 0.05;
                draw_triangle(pts[i] - d * h * 0.06, pts[i] + d * h * 0.06, tip, vine);
                draw_circle(tip.x, tip.y, h * 0.025, rgba(HEX, 0.8));
            }
        }
        // the sleeping bud
        let pulse = 0.5 + 0.5 * (t * 1.6 + hash(seed, 5) * TAU).sin();
        self.glow(c, h * 0.45, rgba(HEX, 0.25 + 0.2 * pulse));
        for k in 0..5 {
            let q = c + Vec2::from_angle(k as f32 * TAU / 5.0 - PI / 2.0) * 0.12 * h;
            draw_circle(q.x, q.y, 0.13 * h, ART_OUTLINE);
        }
        for k in 0..5 {
            let q = c + Vec2::from_angle(k as f32 * TAU / 5.0 - PI / 2.0) * 0.12 * h;
            draw_circle(q.x, q.y, 0.1 * h, Color::new(0.62, 0.22, 0.56, 1.0));
        }
        for side in [-1.0f32, 1.0] {
            polyline(&arc(c + vec2(side * 0.07, 0.0) * h, 0.04 * h, 0.15 * PI, 0.85 * PI), h * 0.025, ART_OUTLINE);
        }
    }

    /// Invader tower over a 2x2 block centred on `c` (`h` is still half a cell). `hits` left of 8:
    /// cracks at 6, the hat slumps and stones fall out at 4, a broken top at 2.
    pub fn tower(&self, c: Vec2, h: f32, hits: u8, t: f32, seed: u32) {
        let dmg = 8 - hits.min(8);
        let stone = Color::new(0.42, 0.38, 0.55, 1.0);
        let stone_dk = Color::new(0.3, 0.27, 0.42, 1.0);
        let (x0, x1, y0, y1) = (c.x - 0.62 * h, c.x + 0.62 * h, c.y - 0.55 * h, c.y + 1.75 * h);
        self.glow(c + vec2(0.0, 0.3 * h), h * 2.2, Color::new(0.6, 0.35, 0.85, 0.22));
        // base mound
        let mound = ellipse(vec2(c.x, y1), 1.0 * h, 0.26 * h, 0.0, 24);
        fan(vec2(c.x, y1), &mound.iter().map(|&p| vec2(c.x, y1) + (p - vec2(c.x, y1)) * 1.08).collect::<Vec<_>>(), ART_OUTLINE);
        fan(vec2(c.x, y1), &mound, stone_dk);
        // body, slightly flared at the foot
        let body = [vec2(x0 + 0.05 * h, y0), vec2(x1 - 0.05 * h, y0), vec2(x1 + 0.08 * h, y1), vec2(x0 - 0.08 * h, y1)];
        let mid = vec2(c.x, (y0 + y1) / 2.0);
        fan(mid, &body.map(|p| mid + (p - mid) * vec2(1.1, 1.03)), ART_OUTLINE);
        fan(mid, &body, stone);
        draw_rectangle(c.x + 0.25 * h, y0, 0.32 * h, y1 - y0, rgba(stone_dk, 0.6));
        // brick courses
        for row in 0..6 {
            let y = y0 + (row as f32 + 0.7) * (y1 - y0) / 6.3;
            draw_line(x0 + 0.04 * h, y, x1 - 0.04 * h, y, h * 0.025, stone_dk);
            let off = if row % 2 == 0 { 0.0 } else { 0.3 };
            for k in 0..3 {
                let x = x0 + (0.25 + off + 0.45 * k as f32) * h;
                if x < x1 - 0.1 * h {
                    draw_line(x, y, x, y + (y1 - y0) / 6.3, h * 0.02, stone_dk);
                }
            }
        }
        // arched window with a crescent moon, lit from inside; door below
        let win = vec2(c.x, c.y + 0.25 * h);
        let flick = 0.8 + 0.2 * (t * 7.0 + hash(seed, 1) * TAU).sin() * (t * 3.1).sin();
        self.glow(win, h * 0.6, Color::new(1.0, 0.75, 0.5, 0.45 * flick));
        draw_rectangle(win.x - 0.2 * h, win.y - 0.05 * h, 0.4 * h, 0.35 * h, ART_OUTLINE);
        draw_circle(win.x, win.y - 0.05 * h, 0.2 * h, ART_OUTLINE);
        draw_rectangle(win.x - 0.15 * h, win.y - 0.05 * h, 0.3 * h, 0.3 * h, Color::new(1.0, 0.82, 0.55, flick));
        draw_circle(win.x, win.y - 0.05 * h, 0.15 * h, Color::new(1.0, 0.82, 0.55, flick));
        draw_circle(win.x - 0.02 * h, win.y + 0.02 * h, 0.09 * h, Color::new(0.55, 0.3, 0.6, 1.0));
        draw_circle(win.x + 0.03 * h, win.y - 0.01 * h, 0.08 * h, Color::new(1.0, 0.82, 0.55, flick));
        draw_rectangle(c.x - 0.18 * h, y1 - 0.5 * h, 0.36 * h, 0.5 * h, ART_OUTLINE);
        draw_circle(c.x, y1 - 0.5 * h, 0.18 * h, ART_OUTLINE);
        // damage: cracks, then missing stones (night shows through)
        if dmg >= 2 {
            polyline(&[vec2(x0 + 0.1 * h, y0 + 0.5 * h), vec2(x0 + 0.3 * h, y0 + 0.75 * h), vec2(x0 + 0.22 * h, y0 + 1.0 * h), vec2(x0 + 0.38 * h, y0 + 1.2 * h)], h * 0.04, ART_OUTLINE);
        }
        if dmg >= 4 {
            polyline(&[vec2(x1 - 0.05 * h, y0 + 1.3 * h), vec2(x1 - 0.3 * h, y0 + 1.5 * h), vec2(x1 - 0.2 * h, y0 + 1.75 * h)], h * 0.04, ART_OUTLINE);
            draw_rectangle(x1 - 0.32 * h, y0 + 0.45 * h, 0.26 * h, 0.17 * h, Color::new(0.1, 0.06, 0.2, 1.0));
            for (k, p) in [vec2(x1 + 0.25 * h, y1 - 0.05 * h), vec2(x0 - 0.3 * h, y1 + 0.05 * h)].iter().enumerate() {
                let rock = ellipse(*p, 0.12 * h, 0.08 * h, k as f32, 7);
                fan(*p, &rock, stone_dk);
            }
        }
        if dmg >= 6 {
            draw_rectangle(x0 + 0.08 * h, y0 + 1.35 * h, 0.22 * h, 0.17 * h, Color::new(0.1, 0.06, 0.2, 1.0));
            polyline(&[vec2(c.x, y0), vec2(c.x + 0.1 * h, y0 + 0.4 * h), vec2(c.x - 0.05 * h, y0 + 0.7 * h)], h * 0.05, ART_OUTLINE);
        }
        // the wizard's hat as the roof: a bent cone with a silver band and a star buckle.
        // It sways; damage tips it over.
        let slump = dmg as f32 * 0.045;
        let sway = 0.04 * (t * 0.9 + hash(seed, 2) * TAU).sin() + slump;
        let brim_c = vec2(c.x, y0 + 0.02 * h);
        let brim = ellipse(brim_c, 0.95 * h, 0.2 * h, sway * 0.5, 24);
        let up = Vec2::from_angle(-PI / 2.0 + sway);
        let tip = brim_c + up * 1.25 * h + up.perp() * 0.35 * h;
        let bend = brim_c + up * 0.85 * h + up.perp() * -0.05 * h;
        let hat = Color::new(0.34, 0.17, 0.55, 1.0);
        let cone = [brim_c - up.perp() * 0.55 * h, bend - up.perp() * 0.22 * h, tip, bend + up.perp() * 0.2 * h, brim_c + up.perp() * 0.55 * h];
        let cone_mid = brim_c + up * 0.4 * h;
        fan(cone_mid, &cone.map(|p| cone_mid + (p - cone_mid) * 1.12), ART_OUTLINE);
        fan(brim_c, &brim.iter().map(|&p| brim_c + (p - brim_c) * 1.1).collect::<Vec<_>>(), ART_OUTLINE);
        fan(brim_c, &brim, hat);
        fan(cone_mid, &cone, hat);
        draw_triangle(cone[0], cone[1], cone_mid, Color::new(0.45, 0.25, 0.68, 1.0));
        let band = [brim_c - up.perp() * 0.52 * h + up * 0.18 * h, brim_c + up.perp() * 0.52 * h + up * 0.18 * h];
        silver_line(band[0], band[1], h * 0.12);
        let buckle = band[0].lerp(band[1], 0.5);
        self.glow(buckle, h * 0.3, Color::new(1.0, 0.95, 0.7, 0.6));
        sparkle(buckle, h * 0.17, 45.0 * sway, WHITE);
        // a few stars stitched on the hat, and a pom at the tip that twinkles
        for k in 0..3 {
            let q = brim_c + up * (0.45 + 0.18 * k as f32) * h + up.perp() * ((k as f32 - 1.0) * 0.18) * h;
            sparkle(q, h * 0.07, 45.0, rgba(WHITE, 0.7));
        }
        let tw = twinkle(t, seed, 9);
        self.glow(tip, h * 0.3, rgba(HEX, 0.5 + 0.4 * tw));
        draw_circle(tip.x, tip.y, h * 0.08, Color::new(1.0, 0.85, 0.97, 1.0));
        // hits left: pearls along the mound, dim once spent
        for k in 0..8 {
            let q = vec2(c.x + (k as f32 - 3.5) * 0.2 * h, y1 + 0.02 * h);
            if (k as u8) < hits {
                pearl(q, h * 0.06);
            } else {
                draw_circle(q.x, q.y, h * 0.05, Color::new(0.18, 0.14, 0.3, 1.0));
            }
        }
    }

    /// A satchel item icon in its round slot (`r` = slot radius). Order follows design/levels.md:
    /// comet charm, moon pin, bomb charm, fairy swap, star charm, shooting star, teacup twirl.
    pub fn item(&self, k: usize, c: Vec2, r: f32, t: f32) {
        draw_circle(c.x, c.y, r, Color::new(0.12, 0.07, 0.28, 0.95));
        silver_ring(c, r, r * 0.08);
        let charm = |inner: Color| {
            // a round charm on a little silver loop
            let cc = c + vec2(0.0, 0.08 * r);
            silver_ring(cc - vec2(0.0, 0.62 * r), 0.12 * r, r * 0.04);
            draw_circle(cc.x, cc.y, 0.5 * r, ART_OUTLINE);
            draw_circle(cc.x, cc.y, 0.46 * r, Color::new(inner.r * 0.3, inner.g * 0.25, inner.b * 0.4, 1.0));
            self.glow(cc, 0.6 * r, rgba(inner, 0.55));
            silver_ring(cc, 0.47 * r, r * 0.05);
            cc
        };
        match k {
            0 => {
                let cc = charm(GEMS[4]);
                let (a, b) = (cc - vec2(0.3, 0.0) * r, cc + vec2(0.3, 0.0) * r);
                draw_line(a.x, a.y, b.x, b.y, 0.16 * r, rgba(GEMS[4], 0.6));
                draw_line(a.x, a.y, b.x, b.y, 0.05 * r, LIGHT[4]);
                for e in [a, b] {
                    sparkle(e, 0.14 * r, t * 90.0, WHITE);
                }
            }
            1 => {
                let (head, point) = (c + vec2(-0.32, -0.32) * r, c + vec2(0.42, 0.42) * r);
                silver_line(head, point, 0.09 * r);
                draw_triangle(point + vec2(0.05, 0.05) * r, point - vec2(0.05, -0.03) * r, point + vec2(-0.03, 0.05) * r, WHITE);
                self.glow(head, 0.45 * r, Color::new(1.0, 0.95, 0.75, 0.6));
                draw_circle(head.x, head.y, 0.27 * r, ART_OUTLINE);
                draw_circle(head.x, head.y, 0.24 * r, Color::new(1.0, 0.95, 0.75, 1.0));
                draw_circle(head.x + 0.11 * r, head.y - 0.07 * r, 0.21 * r, Color::new(0.12, 0.07, 0.28, 1.0));
                pearl(head + vec2(0.24, 0.24) * r, 0.07 * r);
            }
            2 => {
                let cc = charm(GEMS[0]);
                for i in 0..8 {
                    let a = t * 0.6 + i as f32 * TAU / 8.0;
                    let tip = cc + Vec2::from_angle(a) * r * if i % 2 == 0 { 0.38 } else { 0.28 };
                    let side = Vec2::from_angle(a).perp() * 0.06 * r;
                    draw_triangle(tip, cc + side, cc - side, LIGHT[0]);
                }
                draw_circle(cc.x, cc.y, 0.08 * r, WHITE);
            }
            3 => {
                // two arrows chasing round, on fairy wings
                for (i, col) in [GEMS[0], GEMS[4]].into_iter().enumerate() {
                    let a0 = i as f32 * PI + t * 0.8;
                    let pts = arc(c, 0.36 * r, a0, a0 + PI * 0.75);
                    polyline(&pts, 0.12 * r, ART_OUTLINE);
                    polyline(&pts, 0.07 * r, col);
                    let end = pts[10];
                    let d = Vec2::from_angle(a0 + PI * 0.75 + PI / 2.0);
                    draw_triangle(end + d * 0.16 * r, end + d.perp() * 0.12 * r, end - d.perp() * 0.12 * r, col);
                }
                for sgn in [-1.0f32, 1.0] {
                    let flap = 0.15 * (t * 6.0).sin();
                    let wc = c + vec2(sgn * 0.13, -0.05) * r;
                    let wing = ellipse(wc, 0.16 * r, 0.09 * r, sgn * (-0.6 - flap), 14);
                    fan(wc, &wing, Color::new(0.85, 0.95, 1.0, 0.9));
                }
                draw_circle(c.x, c.y, 0.06 * r, WHITE);
            }
            4 => {
                let cc = charm(GEMS[5]);
                for (i, &g) in GEMS.iter().enumerate() {
                    let q = cc + Vec2::from_angle(t * 1.1 + i as f32 * TAU / 6.0) * 0.3 * r;
                    self.glow(q, 0.12 * r, g);
                    draw_circle(q.x, q.y, 0.04 * r, WHITE);
                }
                sparkle(cc, 0.26 * r, t * 25.0, WHITE);
            }
            5 => {
                let head = c + vec2(0.28, -0.28) * r;
                let tail = c + vec2(-0.5, 0.5) * r;
                for (w, col) in [(0.3, Color::new(1.0, 0.6, 0.8, 0.35)), (0.16, Color::new(1.0, 0.85, 0.6, 0.7)), (0.06, WHITE)] {
                    let d = (head - tail).normalize().perp() * w * r * 0.5;
                    draw_triangle(head + d, head - d, tail, col);
                }
                self.glow(head, 0.4 * r, Color::new(1.0, 0.92, 0.7, 0.8));
                sparkle(head, 0.3 * r, 45.0 + t * 30.0, WHITE);
            }
            _ => {
                // the teacup: bowl, saucer, handle, and tea that swirls
                let cup = c + vec2(0.0, 0.0 * r);
                let saucer = ellipse(cup + vec2(0.0, 0.42) * r, 0.55 * r, 0.12 * r, 0.0, 20);
                fan(cup + vec2(0.0, 0.42) * r, &saucer, crate::jewel::METAL);
                draw_circle_lines(cup.x + 0.42 * r, cup.y + 0.02 * r, 0.14 * r, 0.06 * r, crate::jewel::METAL);
                let bowl: Vec<Vec2> = (0..=16).map(|i| cup + Vec2::from_angle(i as f32 * PI / 16.0) * vec2(0.45, 0.4) * r).collect();
                let mut b2 = bowl.clone();
                b2.push(cup);
                fan(cup + vec2(0.0, 0.15) * r, &b2, Color::new(0.96, 0.9, 1.0, 1.0));
                let rim = ellipse(cup, 0.45 * r, 0.1 * r, 0.0, 20);
                fan(cup, &rim, Color::new(0.85, 0.55, 0.35, 1.0));
                let swirl: Vec<Vec2> = (0..=20).map(|i| {
                    let th = i as f32 / 20.0 * 2.5 * PI + t * 2.0;
                    cup + vec2(th.cos() * 0.035 * i as f32 * 0.5, th.sin() * 0.008 * i as f32 * 0.5) * r
                }).collect();
                polyline(&swirl, 0.03 * r, Color::new(1.0, 0.9, 0.8, 0.9));
                silver_path(&rim, 0.03 * r, true);
                for k in 0..2 {
                    let u = (t * 0.6 + k as f32 * 0.5).fract();
                    let q = cup + vec2(-0.1 + 0.2 * k as f32, -0.15 - 0.4 * u) * r;
                    sparkle(q, 0.1 * r * steam_env(u), 45.0, rgba(WHITE, steam_env(u)));
                }
            }
        }
    }
}

/// Jar bubble alpha at loop phase `u`: fades in and out so the loop wraps unseen.
fn bubble_alpha(u: f32) -> f32 {
    0.6 * loop_env(u)
}

/// Teacup steam size and alpha factor at loop phase `u`.
fn steam_env(u: f32) -> f32 {
    loop_env(u)
}

#[cfg(test)]
mod loop_tests {
    use super::*;
    #[test]
    fn no_pop_at_the_wrap() {
        for f in [bubble_alpha, steam_env] {
            assert!((f(0.99) - f(0.0)).abs() < 0.06 && (f(0.01) - f(0.0)).abs() < 0.06);
        }
    }
}
