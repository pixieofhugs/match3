//! Board elements (blockers, star seeds) and satchel item icons, drawn procedurally in the sigils'
//! language: soft glows, star sparkles, silver and pearls. Rules: design/levels.md. Art notes: design/level-art.md.
//! Sizes: `h` is half a board cell; everything is drawn in units of it.
use crate::jewel::{clock, loop_env, draw_circle, draw_circle_lines, hash, keys, pearl, silver_line, silver_ring, sparkle, Jewels, Pose, GEMS, LIGHT};
use crate::stage::{draw_line, draw_rectangle, draw_triangle};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use crate::ui::theme::ART_OUTLINE;

/// Stray wild magic: a hot orchid used only as small accents (knots, runes, thorn tips).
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

/// Origin and time of a hit that leaves the tower standing.
#[derive(Clone, Copy)]
pub(crate) struct TowerHit {
    pub at: f32,
    /// Source relative to the tower centre, in board cells.
    pub source: Vec2,
}

impl TowerHit {
    pub const SECS: f32 = 0.56;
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

    /// Hex stone: dark obsidian with a silver rim of moonlight and the crest carved in glowing.
    /// Heavy and matte enough to read as unmatchable; the glow is only in the carving.
    pub fn stone(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let pts: Vec<Vec2> = (0..9).map(|i| {
            let a = i as f32 * TAU / 9.0 + 0.2;
            c + vec2(a.cos(), a.sin() * 0.92) * h * (0.8 + 0.1 * hash(seed, i))
        }).collect();
        fan(c, &pts, Color::new(0.11, 0.08, 0.19, 1.0));
        let top: Vec<Vec2> = pts.iter().map(|&p| c - vec2(0.05, 0.1) * h + (p - c) * 0.78).collect();
        fan(c - vec2(0.05, 0.1) * h, &top, Color::new(0.19, 0.15, 0.3, 1.0));
        light_path(&closed(pts.clone()), h * 0.035, Color::new(0.78, 0.72, 0.98, 0.85), rgba(WHITE, 0.8));
        // one cool sheen along the upper left, like moonlight on a wet stone
        polyline(&arc(c, 0.68 * h, 1.1 * PI, 1.4 * PI), h * 0.045, rgba(WHITE, 0.35));
        let wake = keys(clock(t, seed, 4, 4.5, 2.0), &[(0.0, 0.55), (0.7, 0.55), (0.78, 1.0), (0.9, 1.0), (1.0, 0.55)]);
        let s = c - vec2(0.03, 0.06) * h;
        // carved ring of rune dots round the crest
        for k in 0..8 {
            let q = s + Vec2::from_angle(k as f32 * TAU / 8.0 + PI / 8.0) * 0.42 * h;
            draw_circle(q.x, q.y, h * 0.035, rgba(HEX, 0.4 + 0.5 * wake));
        }
        self.crest(s, 0.5 * h, wake);
    }

    /// Invader tower over a 2x2 block: a dark silhouette rimmed in orchid light with warm windows.
    /// Each hit opens cracks that leak light, so damage reads as glow.
    pub fn tower(&self, c: Vec2, h: f32, hits: u8, t: f32, seed: u32) {
        self.struck_tower(c, h, hits, t, seed, None);
    }

    pub fn struck_tower(&self, c: Vec2, h: f32, hits: u8, t: f32, seed: u32, hit: Option<TowerHit>) {
        let dmg = 8 - hits.min(8);
        let dark = Color::new(0.12, 0.08, 0.22, 1.0);
        let course = Color::new(0.22, 0.17, 0.36, 1.0);
        let warm = Color::new(1.0, 0.8, 0.5, 1.0);
        let rim = Color::new(0.85, 0.6, 1.0, 0.9);
        let (x0, x1, y0, y1) = (c.x - 0.62 * h, c.x + 0.62 * h, c.y - 0.55 * h, c.y + 1.75 * h);
        self.glow(c + vec2(0.0, 0.3 * h), h * 2.2, Color::new(0.6, 0.35, 0.85, 0.22 + 0.04 * dmg as f32));
        let mound = ellipse(vec2(c.x, y1), 1.0 * h, 0.24 * h, 0.0, 24);
        fan(vec2(c.x, y1), &mound, dark);
        light_path(&arc(vec2(c.x, y1), 1.0 * h, PI, TAU).iter().map(|&p| vec2(p.x, y1 + (p.y - y1) * 0.24)).collect::<Vec<_>>(), h * 0.03, rim, rgba(WHITE, 0.7));
        let body = vec![vec2(x0 + 0.05 * h, y0), vec2(x1 - 0.05 * h, y0), vec2(x1 + 0.08 * h, y1), vec2(x0 - 0.08 * h, y1)];
        let mid = vec2(c.x, (y0 + y1) / 2.0);
        fan(mid, &body, dark);
        for row in 0..6 {
            let y = y0 + (row as f32 + 0.7) * (y1 - y0) / 6.3;
            draw_line(x0 + 0.06 * h, y, x1 - 0.06 * h, y, h * 0.02, course);
        }
        light_path(&[body[3], body[0], body[1], body[2]], h * 0.035, rim, rgba(WHITE, 0.8));
        // Amber light climbs the intact wall from the impact, then rings the hat like a bell.
        let mut window_light = 0.0;
        let mut brim_tilt = 0.0;
        let mut tip_bend = 0.0;
        if let Some(hit) = hit {
            let u = ((t - hit.at) / TowerHit::SECS).clamp(0.0, 1.0);
            let side = if hit.source.x < 0.0 { -1.0 } else { 1.0 };
            let start_y = (0.95 + 0.50 * hit.source.y).clamp(0.28, 1.48);
            let path = [(0.61, 0.0), (0.29, 0.24), (0.37, 0.42), (0.16, 0.59), (0.23, 0.77), (0.05, 1.0)]
                .map(|(x, along)| c + vec2(side * x, start_y + (-0.55 - start_y) * along) * h);
            let calm = crate::ui::motion::reduced();
            let reveal = if calm { 1.0 } else { crate::ui::light::ease(u / 0.29) };
            let light = keys(u, &[(0.0, 0.0), (0.13, 1.0), (0.34, 0.92), (0.78, 0.0)]);
            crate::ui::light::light(&path, reveal, warm, light, h * 0.054);
            window_light = keys(u, &[(0.05, 0.0), (0.29, 1.0), (0.64, 0.0)]);
            if !calm {
                brim_tilt = -side * keys(u, &[(0.12, 0.0), (0.35, 0.18), (0.57, -0.085), (0.78, 0.03), (1.0, 0.0)]);
                tip_bend = -side * keys(u, &[(0.19, 0.0), (0.42, 0.34), (0.64, -0.16), (0.84, 0.055), (1.0, 0.0)]);
            }
        }
        // windows and door, lit warm from inside
        let flick = 0.8 + 0.2 * (t * 7.0 + hash(seed, 1) * TAU).sin() * (t * 3.1).sin();
        for (p, r) in [(vec2(c.x, c.y + 0.25 * h), 0.17), (vec2(c.x - 0.3 * h, c.y - 0.2 * h), 0.09), (vec2(c.x + 0.32 * h, c.y + 0.7 * h), 0.08)] {
            let lit = lerp(warm, WHITE, 0.72 * window_light);
            self.glow(p, h * r * (3.5 + window_light), rgba(warm, 0.45 * flick + 0.40 * window_light));
            draw_rectangle(p.x - r * h, p.y, 2.0 * r * h, 1.6 * r * h, rgba(lit, flick + (1.0 - flick) * window_light));
            draw_circle(p.x, p.y, r * h, rgba(lit, flick + (1.0 - flick) * window_light));
        }
        let door = vec2(c.x, y1 - 0.45 * h);
        draw_rectangle(door.x - 0.17 * h, door.y, 0.34 * h, 0.45 * h, Color::new(0.06, 0.03, 0.12, 1.0));
        draw_circle(door.x, door.y, 0.17 * h, Color::new(0.06, 0.03, 0.12, 1.0));
        light_path(&[vec2(door.x - 0.17 * h, y1), vec2(door.x - 0.17 * h, door.y)].into_iter().chain(arc(door, 0.17 * h, PI, TAU)).chain([vec2(door.x + 0.17 * h, y1)]).collect::<Vec<_>>(), h * 0.025, rgba(warm, 0.8), rgba(WHITE, 0.8));
        // damage: cracks leak the light trapped inside
        let leak = |pts: &[Vec2]| {
            self.glow(pts[pts.len() / 2], h * 0.45, rgba(warm, 0.4));
            light_path(pts, h * 0.04, warm, WHITE);
        };
        if dmg >= 2 {
            leak(&[vec2(x0 + 0.1 * h, y0 + 0.5 * h), vec2(x0 + 0.3 * h, y0 + 0.75 * h), vec2(x0 + 0.22 * h, y0 + 1.0 * h), vec2(x0 + 0.38 * h, y0 + 1.2 * h)]);
        }
        if dmg >= 4 {
            leak(&[vec2(x1 - 0.05 * h, y0 + 1.3 * h), vec2(x1 - 0.3 * h, y0 + 1.5 * h), vec2(x1 - 0.2 * h, y0 + 1.75 * h)]);
            for (k, p) in [vec2(x1 + 0.25 * h, y1 - 0.05 * h), vec2(x0 - 0.3 * h, y1 + 0.05 * h)].iter().enumerate() {
                let rock = ellipse(*p, 0.12 * h, 0.08 * h, k as f32, 7);
                fan(*p, &rock, dark);
                light_path(&closed(rock), h * 0.02, rim, rgba(WHITE, 0.6));
            }
        }
        if dmg >= 6 {
            leak(&[vec2(c.x, y0), vec2(c.x + 0.1 * h, y0 + 0.4 * h), vec2(c.x - 0.05 * h, y0 + 0.7 * h), vec2(c.x + 0.12 * h, y0 + 0.95 * h)]);
        }
        // the hat roof: silhouette with an orchid rim, the crest on its band
        let slump = dmg as f32 * 0.045;
        let sway = 0.04 * (t * 0.9 + hash(seed, 2) * TAU).sin() + slump + brim_tilt;
        let brim_c = vec2(c.x, y0 + 0.02 * h);
        let up = Vec2::from_angle(-PI / 2.0 + sway);
        let tip = brim_c + up * 1.25 * h + up.perp() * (0.35 + tip_bend) * h;
        let bend = brim_c + up * 0.85 * h + up.perp() * -0.05 * h;
        let hat = Color::new(0.2, 0.1, 0.34, 1.0);
        let cone = vec![brim_c - up.perp() * 0.55 * h, bend - up.perp() * 0.22 * h, tip, bend + up.perp() * 0.2 * h, brim_c + up.perp() * 0.55 * h];
        let cone_mid = brim_c + up * 0.4 * h;
        fan(cone_mid, &cone, hat);
        light_path(&cone, h * 0.035, rim, rgba(WHITE, 0.8));
        let brim = ellipse(brim_c, 0.95 * h, 0.2 * h, sway * 0.5, 32);
        fan(brim_c, &brim, hat);
        light_path(&closed(brim), h * 0.035, rim, rgba(WHITE, 0.8));
        for k in 0..3 {
            let q = brim_c + up * (0.5 + 0.17 * k as f32) * h + up.perp() * ((k as f32 - 1.0) * 0.16) * h;
            sparkle(q, h * 0.07, 45.0, rgba(WHITE, 0.7));
        }
        let band_c = brim_c + up * 0.2 * h;
        self.wizard_crest(band_c, 0.32 * h, 0.9);
        let tw = twinkle(t, seed, 9);
        self.glow(tip, h * 0.3, rgba(HEX, 0.5 + 0.4 * tw));
        draw_circle(tip.x, tip.y, h * 0.08, HEX_CORE);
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
    /// comet charm, moon pin, bomb charm, fairy swap, star charm, shooting star, teacup twirl. Each is drawn in light, one accent colour (#722).
    pub fn item(&self, k: usize, c: Vec2, r: f32, t: f32) {
        draw_circle(c.x, c.y, r, Color::new(0.12, 0.07, 0.28, 0.95));
        silver_ring(c, r, r * 0.08);
        let w = 0.06 * r;
        let pendant = |col: Color| {
            let cc = c + vec2(0.0, 0.1 * r);
            silver_ring(cc - vec2(0.0, 0.6 * r), 0.11 * r, r * 0.04);
            self.glow(cc, 0.62 * r, rgba(col, 0.4));
            let ring: Vec<Vec2> = (0..=40).map(|i| cc + Vec2::from_angle(i as f32 * TAU / 40.0) * 0.46 * r).collect();
            light_path(&ring, w, col, WHITE);
            for i in 0..4 {
                let q = cc + Vec2::from_angle(PI / 4.0 + i as f32 * PI / 2.0) * 0.46 * r;
                draw_circle(q.x, q.y, 0.045 * r, WHITE);
            }
            cc
        };
        match k {
            0 => {
                // comet charm: the row clearer's beam with two bright heads
                let cc = pendant(GEMS[4]);
                let (a, b) = (cc - vec2(0.3, 0.0) * r, cc + vec2(0.3, 0.0) * r);
                light_path(&[a, b], w * 1.2, GEMS[4], LIGHT[4]);
                for e in [a, b] {
                    sparkle(e, 0.15 * r, t * 90.0, WHITE);
                }
            }
            1 => {
                // moon pin: a silver needle with a crescent of gold light at its head
                let gold = Color::new(1.0, 0.86, 0.5, 1.0);
                let head = c + vec2(-0.2, -0.2) * r;
                let point = c + vec2(0.45, 0.45) * r;
                silver_line(head, point, 0.07 * r);
                sparkle(point, 0.1 * r, 45.0, WHITE);
                self.glow(head, 0.5 * r, rgba(gold, 0.5));
                // a lune: the outer half circle, back along a squashed inner curve, tilted
                // its back rests on the needle, its horns open away from it
                let tilt = Vec2::from_angle(-0.75 * PI);
                let moon: Vec<Vec2> = (0..=24).map(|i| (i as f32 / 24.0, 1.0))
                    .chain((0..=24).map(|i| (1.0 - i as f32 / 24.0, 0.35)))
                    .map(|(u, k)| {
                        let a = PI / 2.0 + u * PI;
                        head - vec2(0.08, 0.08) * r + vec2(a.cos() * k, a.sin()).rotate(tilt) * 0.34 * r
                    }).collect();
                light_path(&moon, w, gold, WHITE);
                sparkle(head + vec2(-0.3, -0.3) * r, 0.12 * r, 45.0 + t * 20.0, WHITE);
            }
            2 => {
                // bomb charm: the nova, eight rays of light that turn slowly
                let cc = pendant(GEMS[0]);
                for i in 0..8 {
                    let a = t * 0.6 + i as f32 * TAU / 8.0;
                    let tip = cc + Vec2::from_angle(a) * r * if i % 2 == 0 { 0.32 } else { 0.22 };
                    light_path(&[cc, tip], w * 0.8, GEMS[0], LIGHT[0]);
                }
                draw_circle(cc.x, cc.y, 0.07 * r, WHITE);
            }
            3 => {
                // fairy swap: two little fairies of light, pink and blue, chasing round a loop
                let path: Vec<Vec2> = (0..=48).map(|i| {
                    let a = i as f32 * TAU / 48.0;
                    c + vec2(a.sin() * 0.36, (2.0 * a).sin() * 0.2) * r
                }).collect();
                for q in path.iter().step_by(3) {
                    draw_circle(q.x, q.y, 0.03 * r, rgba(WHITE, 0.6));
                }
                for (i, col) in [GEMS[0], GEMS[4]].into_iter().enumerate() {
                    let a = t * 1.2 + i as f32 * PI;
                    let q = c + vec2(a.sin() * 0.36, (2.0 * a).sin() * 0.2) * r;
                    self.glow(q, 0.4 * r, rgba(col, 0.9));
                    let flap = 0.25 * (t * 9.0 + i as f32).sin();
                    for sgn in [-1.0f32, 1.0] {
                        let wc = q + vec2(sgn * 0.17, -0.12) * r;
                        light_path(&closed(ellipse(wc, 0.2 * r, 0.12 * r, sgn * (-0.7 - flap), 14)), w * 0.6, LIGHT[if i == 0 { 0 } else { 4 }], WHITE);
                    }
                    draw_circle(q.x, q.y, 0.08 * r, WHITE);
                }
            }
            4 => {
                // star charm: the wishing star, every colour circling a white star
                let cc = pendant(GEMS[5]);
                for (i, &g) in GEMS.iter().enumerate() {
                    let q = cc + Vec2::from_angle(t * 1.1 + i as f32 * TAU / 6.0) * 0.28 * r;
                    self.glow(q, 0.12 * r, g);
                    draw_circle(q.x, q.y, 0.04 * r, WHITE);
                }
                sparkle(cc, 0.24 * r, t * 25.0, WHITE);
            }
            5 => {
                // shooting star: a five-point star outlined in gold light, three trails behind it
                let gold = Color::new(1.0, 0.86, 0.5, 1.0);
                let head = c + vec2(0.2, -0.2) * r;
                let d = vec2(-1.0, 1.0).normalize();
                for (j, off) in [-0.1f32, 0.0, 0.1].into_iter().enumerate() {
                    let n = d.perp() * off * r;
                    let len = [0.45, 0.65, 0.45][j];
                    let a = head + d * 0.2 * r + n;
                    light_path(&[a, a + d * len * r], w * 0.7, rgba(Color::new(1.0, 0.7, 0.85, 1.0), 0.8), rgba(WHITE, 0.8));
                }
                let spin = t * 0.8;
                let star: Vec<Vec2> = (0..=10).map(|i| {
                    let a = -PI / 2.0 + spin + i as f32 * PI / 5.0;
                    head + Vec2::from_angle(a) * if i % 2 == 0 { 0.3 } else { 0.13 } * r
                }).collect();
                self.glow(head, 0.45 * r, rgba(gold, 0.6));
                light_path(&star, w, gold, WHITE);
                for q in star.iter().step_by(2) {
                    draw_circle(q.x, q.y, 0.035 * r, WHITE);
                }
            }
            _ => {
                // teacup twirl: a teacup drawn in light, the tea swirling, steam curling up
                let warm = Color::new(1.0, 0.78, 0.6, 1.0);
                let cup = c + vec2(-0.04, 0.02) * r;
                let bowl: Vec<Vec2> = (0..=20).map(|i| cup + Vec2::from_angle(i as f32 * PI / 20.0) * vec2(0.42, 0.36) * r).collect();
                light_path(&bowl, w, warm, WHITE);
                light_path(&closed(ellipse(cup, 0.42 * r, 0.09 * r, 0.0, 28)), w * 0.8, warm, WHITE);
                light_path(&arc(cup + vec2(0.46, 0.1) * r, 0.12 * r, -0.5 * PI, 0.5 * PI), w * 0.8, warm, WHITE);
                light_path(&[cup + vec2(-0.5, 0.42) * r, cup + vec2(0.55, 0.42) * r], w * 0.8, warm, WHITE);
                let swirl: Vec<Vec2> = (0..=24).map(|i| {
                    let u = i as f32 / 24.0;
                    let th = u * 3.0 * PI + t * 2.5;
                    cup + vec2(th.cos() * 0.32 * u, th.sin() * 0.07 * u) * r
                }).collect();
                polyline(&swirl, 0.03 * r, rgba(Color::new(1.0, 0.9, 0.75, 1.0), 0.95));
                for k in 0..2 {
                    let u = (t * 0.5 + k as f32 * 0.5).fract();
                    let e = steam_env(u);
                    let base = cup + vec2(-0.12 + 0.24 * k as f32, -0.18 - 0.3 * u) * r;
                    let curl: Vec<Vec2> = (0..=8).map(|i| base + vec2((i as f32 * 0.8 + t * 3.0).sin() * 0.05, -0.03 * i as f32) * r).collect();
                    light_path(&curl, w * 0.5, rgba(WHITE, 0.6 * e), rgba(WHITE, e));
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


// ---- Elements drawn in light, like the runes (#718). ----

/// The rune grammar: a soft halo, a coloured line, a bright core.
pub(crate) fn light_path(pts: &[Vec2], w: f32, col: Color, core: Color) {
    stroke(pts, w * 2.8, rgba(col, 0.16));
    stroke(pts, w, col);
    stroke(pts, w * 0.38, core);
}
/// `polyline` that rounds only the sharp bends: a smooth curve's joins don't show, and skipping
/// their circles keeps a board full of light paths inside the frame budget (#718).
fn stroke(pts: &[Vec2], w: f32, col: Color) {
    for (i, s) in pts.windows(2).enumerate() {
        draw_line(s[0].x, s[0].y, s[1].x, s[1].y, w, col);
        if pts.get(i + 2).is_some_and(|&n| (s[1] - s[0]).normalize_or_zero().dot((n - s[1]).normalize_or_zero()) < 0.9) {
            draw_circle(s[1].x, s[1].y, w * 0.5, col);
        }
    }
}
pub(crate) fn closed(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    pts.push(pts[0]);
    pts
}
/// The bramble's dark vine, lit along its back by `HEX`.
pub(crate) const VINE: Color = Color::new(0.3, 0.1, 0.34, 1.0);
pub(crate) const ICE: Color = Color::new(0.72, 0.92, 1.0, 1.0);
pub(crate) const HEX_CORE: Color = Color::new(1.0, 0.86, 0.97, 1.0);
/// How far a star seed has fallen where there is no board (HUD chip, intro card, editor, gallery).
pub const SEED_SHOWN: f32 = 0.6;

impl Jewels {
    /// The wild-magic crest: one unbroken five-point star drawn in orchid light, its line crossing
    /// itself like a knot. Every hex thing wears it.
    pub fn crest(&self, p: Vec2, s: f32, a: f32) {
        self.glow(p, s * 1.1, rgba(HEX, 0.35 * a));
        let pts: Vec<Vec2> = [0, 2, 4, 1, 3, 0]
            .iter()
            .map(|&k| p + Vec2::from_angle(-PI / 2.0 + k as f32 * TAU / 5.0) * 0.48 * s)
            .collect();
        light_path(&pts, s * 0.11, rgba(HEX, a), rgba(HEX_CORE, a));
    }

    /// The tower's crest: a little bent wizard hat, drawn in orchid light (part 2, with the tower).
    pub fn wizard_crest(&self, p: Vec2, s: f32, a: f32) {
        self.glow(p, s * 1.1, rgba(HEX, 0.35 * a));
        let w = s * 0.11;
        let col = rgba(HEX, a);
        let core = rgba(HEX_CORE, a);
        light_path(&[p + vec2(-0.5, 0.32) * s, p + vec2(0.5, 0.32) * s], w, col, core);
        light_path(&[p + vec2(-0.3, 0.32) * s, p + vec2(-0.02, -0.42) * s, p + vec2(0.36, -0.52) * s], w, col, core);
        light_path(&[p + vec2(0.1, -0.24) * s, p + vec2(0.3, 0.32) * s], w, col, core);
        sparkle(p + vec2(0.36, -0.52) * s, s * 0.32, 45.0, rgba(WHITE, a));
    }

    /// Frost: rime feathers of light grow in from each corner, so frozen neighbours meet in a star.
    /// A faint glaze marks the region; the rune underneath stays bright.
    pub fn frost(&self, c: Vec2, h: f32, layers: u8, t: f32, seed: u32) {
        let deep = layers >= 2;
        let s = h * 0.98;
        draw_rectangle(c.x - s, c.y - s, 2.0 * s, 2.0 * s, rgba(ICE, if deep { 0.2 } else { 0.08 }));
        let w = h * if deep { 0.045 } else { 0.035 };
        let core = rgba(WHITE, 0.95);
        let len = h * if deep { 0.62 } else { 0.48 };
        for (k, (sx, sy)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
            let corner = c + vec2(sx, sy) * s;
            let d = -vec2(sx, sy).normalize();
            let tip = corner + d * len;
            light_path(&[corner, tip], w, rgba(ICE, 0.9), core);
            for u in [0.3f32, 0.55, 0.78] {
                let b = corner + d * len * u;
                for sgn in [-1.0f32, 1.0] {
                    let barb = b + d.rotate(Vec2::from_angle(sgn * 0.8)) * len * (1.0 - u) * 0.5;
                    light_path(&[b, barb], w * 0.7, rgba(ICE, 0.75), core);
                }
            }
            // short whiskers along both edges, so a frozen row reads as one sheet
            for e in [vec2(-sx, 0.0), vec2(0.0, -sy)] {
                light_path(&[corner, corner + e * len * 0.45], w * 0.7, rgba(ICE, 0.7), core);
            }
            let tw = twinkle(t, seed, 30 + k as u32);
            draw_circle(tip.x, tip.y, w * 0.9, WHITE);
            if tw > 0.01 {
                sparkle(tip, h * 0.2 * tw, 45.0, rgba(WHITE, tw));
            }
        }
        if deep {
            // a second skin: ice stars on each edge's midpoint, shared with the neighbour
            for e in [vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)] {
                let m = c + e * s;
                for k in 0..6 {
                    let tip = m + Vec2::from_angle(k as f32 * TAU / 6.0) * h * 0.14;
                    light_path(&[m, tip], w * 0.6, rgba(ICE, 0.8), core);
                }
            }
        }
    }

    /// Hex bramble: two thorny vines braided round the cell like a wreath, lit along their backs
    /// with orchid light, curling in to a hex bud at the heart.
    pub fn bramble(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let plum = VINE;
        let ph = t * 0.9 + hash(seed, 1) * TAU;
        let ring = |a: f32| {
            let (co, si) = (a.cos(), a.sin());
            let r = 0.74 / (co.abs().powi(4) + si.abs().powi(4)).powf(0.25);
            vec2(co, si) * r
        };
        for strand in 0..2 {
            let sgn = if strand == 0 { 1.0 } else { -1.0 };
            let pts: Vec<Vec2> = (0..=64).map(|j| {
                let a = j as f32 * TAU / 64.0;
                let p = ring(a);
                c + (p + p.normalize() * sgn * 0.07 * (a * 6.0 + ph * 0.5).sin()) * h
            }).collect();
            stroke(&pts, h * 0.15, plum);
            light_path(&pts, h * 0.04, rgba(HEX, 0.9), HEX_CORE);
            // thorns point out, tipped with a star of light
            for j in (strand * 4..64).step_by(8) {
                let d = (pts[j + 1] - pts[j]).normalize_or_zero();
                let out = (pts[j] - c).normalize_or_zero();
                let tip = pts[j] + out * h * 0.17;
                draw_triangle(pts[j] - d * h * 0.07, pts[j] + d * h * 0.07, tip, plum);
                sparkle(tip, h * 0.12, 45.0, rgba(HEX_CORE, 0.9));
            }
        }
        // tendrils from the corners curl in to the bud
        for k in 0..4 {
            let a0 = PI / 4.0 + k as f32 * PI / 2.0;
            let pts: Vec<Vec2> = (0..=10).map(|i| {
                let u = i as f32 / 10.0;
                let a = a0 + u * 1.2 + 0.08 * (ph + u * 4.0).sin();
                c + Vec2::from_angle(a) * (0.9 - 0.6 * u) * h
            }).collect();
            stroke(&pts, h * 0.09, plum);
            light_path(&pts, h * 0.025, rgba(HEX, 0.8), HEX_CORE);
        }
        let pulse = 0.6 + 0.4 * (t * 1.6 + hash(seed, 5) * TAU).sin();
        let bud = ellipse(c, 0.2 * h, 0.27 * h, 0.0, 20);
        fan(c, &bud, plum);
        light_path(&closed(bud), h * 0.035, HEX, HEX_CORE);
        self.crest(c + vec2(0.0, 0.02) * h, 0.26 * h, pulse);
    }

    /// The hex ribbon, drawn as a hex chain (Molly picked this take, 2026-12-12): a ring of orchid light links
    /// round the rune, locked with a crest padlock at the bottom, and a glint running round it.
    pub fn ribbon(&self, c: Vec2, h: f32, t: f32, seed: u32) {
        let n = 14;
        let glint = (t * 0.35 + hash(seed, 1)).fract() * n as f32;
        for i in 0..n {
            let a = i as f32 * TAU / n as f32 + PI / 2.0;
            let p = c + Vec2::from_angle(a) * 0.84 * h;
            // links alternate: face-on ovals and edge-on bars, like a real chain
            let along = a + PI / 2.0;
            let lit = 1.0 - ((i as f32 - glint).abs().min(n as f32 - (i as f32 - glint).abs()) / 2.0).min(1.0);
            let col = lerp(HEX, HEX_CORE, lit * 0.7);
            if i % 2 == 0 {
                light_path(&closed(ellipse(p, 0.2 * h, 0.1 * h, along, 16)), h * 0.04, col, HEX_CORE);
            } else {
                let d = Vec2::from_angle(along) * 0.17 * h;
                light_path(&[p - d, p + d], h * 0.06, col, HEX_CORE);
            }
        }
        // the padlock hangs at the bottom
        let lock = c + vec2(0.0, 0.84) * h;
        light_path(&arc(lock - vec2(0.0, 0.12) * h, 0.13 * h, PI, TAU), h * 0.04, HEX, HEX_CORE);
        let body = [vec2(-0.21, -0.12), vec2(0.21, -0.12), vec2(0.21, 0.2), vec2(-0.21, 0.2)].map(|p| lock + p * h);
        fan(lock + vec2(0.0, 0.04) * h, &body, Color::new(0.2, 0.08, 0.26, 0.95));
        light_path(&closed(body.to_vec()), h * 0.035, HEX, HEX_CORE);
        let pulse = 0.75 + 0.25 * (t * 2.4 + hash(seed, 2) * TAU).sin();
        self.crest(lock + vec2(0.0, 0.04) * h, 0.24 * h, pulse);
    }

    /// Mana jar: clear glass drawn in light, the colour's own rune floating inside. The liquid
    /// glows as it fills and the rune wakes with it; six star nodes on the glass count the charges.
    pub fn jar(&self, c: Vec2, h: f32, ci: usize, fill: u8, t: f32, seed: u32) {
        let g = GEMS[ci];
        let glass = Color::new(0.86, 0.9, 1.0, 0.9);
        let bowl = c + vec2(0.0, 0.16 * h);
        let br = 0.66 * h;
        let f = fill.min(6) as f32 / 6.0;
        let full = fill >= 6;
        let pulse = if full { 0.5 + 0.5 * (t * 3.0 + hash(seed, 3) * TAU).sin() } else { 0.0 };
        self.glow(bowl, h * (1.1 + 0.2 * pulse), rgba(g, 0.12 + 0.35 * f + 0.15 * pulse));
        // neck: two short light lines up to a lip, and the silver stopper
        let (nl, nr, top) = (c.x - 0.2 * h, c.x + 0.2 * h, c.y - 0.66 * h);
        draw_rectangle(nl, top, nr - nl, 0.3 * h, Color::new(0.1, 0.07, 0.22, 0.85));
        // see-through glass: the night shows through, faintly tinted
        draw_circle(bowl.x, bowl.y, br, Color::new(0.1, 0.07, 0.22, 0.85));
        draw_circle(bowl.x, bowl.y, br, rgba(g, 0.2));
        if f > 0.0 {
            let level = bowl.y + br - 2.0 * br * f * 0.92;
            let wob = 0.03 * h * (t * 3.0 + hash(seed, 1) * TAU).sin();
            let pts: Vec<Vec2> = (0..40).map(|i| {
                let q = bowl + Vec2::from_angle(i as f32 * TAU / 40.0) * br * 0.95;
                vec2(q.x, q.y.max(level + wob * (q.x - bowl.x) / br))
            }).collect();
            let inside = vec2(bowl.x, (level + bowl.y + br) / 2.0);
            fan(inside, &pts, rgba(g, 0.6));
            self.glow(inside, br * 0.9, rgba(LIGHT[ci], 0.3));
            let w = (br * br - (level - bowl.y).powi(2)).max(0.0).sqrt() * 0.95;
            light_path(&[vec2(bowl.x - w, level - wob), vec2(bowl.x + w, level + wob)], h * 0.03, LIGHT[ci], WHITE);
            for k in 0..3 {
                let u = (t * 0.5 + hash(seed, 10 + k)).fract();
                let q = vec2(bowl.x + (hash(seed, 20 + k) - 0.5) * br, bowl.y + br * 0.8 - u * (bowl.y + br * 0.8 - level));
                draw_circle_lines(q.x, q.y, h * 0.035, h * 0.014, rgba(WHITE, bubble_alpha(u)));
            }
        }
        // the colour's rune sleeps in the jar and wakes as it fills
        self.draw(ci as u8, bowl, 0.4 * h, t, seed, Pose { alpha: 0.5 + 0.5 * f, halo: 0.4 + 0.6 * f, idle: false, ..Default::default() });
        // the glass itself, drawn in light
        let mut rim: Vec<Vec2> = (0..=48).map(|i| bowl + Vec2::from_angle(-PI / 2.0 + 0.32 + (TAU - 0.64) * i as f32 / 48.0) * br).collect();
        rim.splice(0..0, [vec2(nr, top + 0.02 * h)]);
        rim.push(vec2(nl, top + 0.02 * h));
        light_path(&rim, h * 0.035, glass, WHITE);
        polyline(&arc(bowl, br * 0.8, 1.08 * PI, 1.36 * PI), h * 0.05, rgba(WHITE, 0.45));
        // six star nodes along the lower glass: the charges
        for i in 0..6 {
            let a = PI * (0.18 + 0.64 * i as f32 / 5.0);
            let q = bowl + Vec2::from_angle(PI - a) * br;
            if (i as u8) < fill {
                self.glow(q, h * 0.2, rgba(g, 0.8));
                sparkle(q, h * 0.14, 45.0, WHITE);
            } else {
                draw_circle(q.x, q.y, h * 0.04, Color::new(0.1, 0.07, 0.22, 1.0));
                draw_circle_lines(q.x, q.y, h * 0.04, h * 0.015, rgba(glass, 0.7));
            }
        }
        silver_line(vec2(nl - 0.08 * h, top), vec2(nr + 0.08 * h, top), h * 0.12);
        pearl(c + vec2(0.0, -0.8) * h, 0.1 * h);
        if full {
            sparkle(bowl + vec2(0.45, -0.5) * h, h * 0.2 * pulse, 45.0, rgba(WHITE, pulse));
        }
    }

    /// Star seed: the pearly seed now has a sleepy face (the clouds' family) that wakes near the
    /// bottom, and its sprout grows a leaf for each row it falls. `fall` is 0 on the top row, 1 on the
    /// bottom row; places with no board pass `SEED_SHOWN`.
    pub fn star_seed(&self, c: Vec2, h: f32, fall: f32, t: f32, seed: u32, alpha: f32) {
        let awake = ((fall - 0.7) / 0.2).clamp(0.0, 1.0);
        self.glow(c, h * (1.2 + 0.3 * awake), Color::new(1.0, 0.95, 0.85, (0.4 + 0.2 * awake) * alpha));
        let body_c = c + vec2(0.0, 0.2 * h);
        let tilt = 0.1 * (t * 0.9 + hash(seed, 1) * TAU).sin();
        let shape: Vec<Vec2> = (0..28).map(|i| {
            let a = i as f32 * TAU / 28.0;
            let up = (-a.sin()).max(0.0);
            let p = vec2(a.cos() * 0.44 * (1.0 - 0.22 * up), a.sin() * if up > 0.0 { 0.56 } else { 0.42 });
            body_c + p.rotate(Vec2::from_angle(tilt)) * h
        }).collect();
        let outline: Vec<Vec2> = shape.iter().map(|&p| body_c + (p - body_c) * 1.12).collect();
        fan(body_c, &outline, rgba(ART_OUTLINE, alpha));
        fan(body_c, &shape, Color::new(0.88, 0.84, 0.97, alpha));
        let inner: Vec<Vec2> = shape.iter().map(|&p| body_c + (p - body_c) * 0.8 - vec2(0.04, 0.06) * h).collect();
        fan(body_c - vec2(0.04, 0.06) * h, &inner, Color::new(0.98, 0.96, 1.0, alpha));
        draw_circle(body_c.x - 0.2 * h, body_c.y - 0.2 * h, 0.06 * h, rgba(WHITE, alpha));
        // the face, in the clouds' ink: asleep up top, waking and smiling near the bottom
        let ink = Color::new(0.32, 0.24, 0.46, alpha);
        let face = body_c + vec2(0.0, 0.06 * h);
        for side in [-1.0f32, 1.0] {
            let e = face + vec2(side * 0.16 * h, 0.0);
            if awake < 0.5 {
                polyline(&arc(e, 0.065 * h, 0.15 * PI, 0.85 * PI), h * 0.04, ink);
            } else {
                // open, with a blink now and then
                let blink = keys(clock(t, seed, 5, 3.5, 2.0), &[(0.0, 1.0), (0.92, 1.0), (0.95, 0.15), (1.0, 1.0)]);
                fan(e, &ellipse(e, 0.07 * h, 0.09 * h * blink, 0.0, 14), ink);
                draw_circle(e.x - 0.022 * h, e.y - 0.03 * h * blink, 0.028 * h, rgba(WHITE, alpha));
            }
            draw_circle(face.x + side * 0.27 * h, face.y + 0.09 * h, 0.055 * h, Color::new(1.0, 0.6, 0.78, 0.45 * alpha));
        }
        let smile = 0.05 * h + 0.03 * h * awake;
        polyline(&arc(face + vec2(0.0, 0.08 * h), smile, 0.2 * PI, 0.8 * PI), h * 0.035, ink);
        // the sprout: longer the further it has fallen, one more leaf per stretch of rows
        let sway = 0.2 * (t * 1.3 + hash(seed, 3) * TAU).sin();
        let base = body_c - vec2(0.0, 0.52 * h);
        let len = (0.22 + 0.3 * fall) * h;
        let dir = Vec2::from_angle(-PI / 2.0 + sway * 0.5);
        let tip = base + dir * len;
        draw_line(base.x, base.y, tip.x, tip.y, h * 0.065, Color::new(0.8, 1.0, 0.9, alpha));
        let leaves = 1 + (fall * 4.0).round() as usize;
        for k in 0..leaves {
            let sgn = if k % 2 == 0 { -1.0 } else { 1.0 };
            let at = base + dir * len * (0.3 + 0.6 * k as f32 / leaves.max(2) as f32);
            let lc = at + vec2(sgn * 0.12, -0.02) * h;
            let size = 1.0 - 0.12 * k as f32;
            fan(lc, &ellipse(lc, 0.14 * h * size, 0.065 * h * size, sgn * -0.5 + sway * 0.5, 12), Color::new(0.78, 0.98, 0.88, alpha));
        }
        let tw = twinkle(t, seed, 7);
        self.glow(tip, h * (0.45 + 0.3 * tw + 0.2 * awake), Color::new(1.0, 0.95, 0.7, 0.8 * alpha));
        sparkle(tip, h * (0.26 + 0.12 * tw + 0.08 * awake), 45.0 * tw, rgba(WHITE, alpha));
    }
}

#[cfg(test)]
mod loop_tests {
    use super::*;
    #[test]
    fn no_pop_at_the_wrap() {
        let _serial = crate::ui::local::serial();
        for f in [bubble_alpha, steam_env] {
            assert!((f(0.99) - f(0.0)).abs() < 0.06 && (f(0.01) - f(0.0)).abs() < 0.06);
        }
    }
}
