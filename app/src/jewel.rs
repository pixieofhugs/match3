//! Constellation jewels, drawn procedurally. Motion rules (World Zero onboarding notes):
//! separate layers (lean, rise/fall, squash) each on its own uneven clock, clocks differ
//! per jewel so nothing moves in step, wind up before big moves, hold poses.
use coven_core::Power;
use crate::ui::local::Local;
use macroquad::prelude::*;
use crate::stage::{draw_line, draw_mesh, draw_poly, draw_poly_lines, draw_triangle};
use crate::ui::icon::{self, Icon, Phase};
use std::f32::consts::TAU;

/// Sides for a circle of radius `r` px whose flats stay under a quarter pixel: macroquad's own
/// draw_circle is a fixed 20-gon and draw_circle_lines a 30-gon, which show as flats on big rings.
fn sides(r: f32) -> u8 {
    (std::f32::consts::PI * (2.0 * r.abs()).sqrt()).ceil().clamp(12.0, 255.0) as u8
}
/// A smooth filled circle; replaces macroquad's 20-gon everywhere (imported by name, so it shadows the prelude's).
pub fn draw_circle(x: f32, y: f32, r: f32, color: Color) {
    draw_poly(x, y, sides(r), r, 0.0, color);
}
/// A smooth circle outline; replaces macroquad's 30-gon.
pub fn draw_circle_lines(x: f32, y: f32, r: f32, thickness: f32, color: Color) {
    draw_poly_lines(x, y, sides(r), r, 0.0, thickness, color);
}
#[cfg(test)]
mod circle_tests {
    #[test]
    fn side_count_follows_the_radius_within_bounds() {
        let _serial = crate::ui::local::serial();
        assert_eq!(super::sides(0.5), 12);
        assert_eq!(super::sides(-100.0), super::sides(100.0));
        assert_eq!(super::sides(100.0), 45); // ceil(pi * sqrt(200))
        assert_eq!(super::sides(1e6), 255);
    }
}

const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
pub const GEMS: [Color; 6] = [hex(0xff6f91), hex(0xff8a3d), hex(0xffe85c), hex(0x6fdc8c), hex(0x6cb8ff), hex(0xb98cff)];
/// The shaded body under each rune's bright strokes.
pub const GEMS_DEEP: [Color; 6] = {
    let mut shades = GEMS;
    let mut i = 0;
    while i < shades.len() {
        let g = GEMS[i];
        shades[i] = Color::new(g.r * 0.42, g.g * 0.42, g.b * 0.5, 0.92);
        i += 1;
    }
    shades
};
pub const LIGHT: [Color; 6] = [hex(0xffe1ea), hex(0xffe3d4), hex(0xfff8cf), hex(0xdcf8e4), hex(0xdcefff), hex(0xefe4ff)];
#[cfg(test)]
mod gem_colour_tests {
    use super::{Color, GEMS};
    fn lab(c: Color) -> [f32; 3] {
        let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
        let xyz = [
            (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047,
            0.2126 * r + 0.7152 * g + 0.0722 * b,
            (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883,
        ];
        let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        let [x, y, z] = xyz.map(f);
        [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
    }
    #[test]
    fn every_pair_of_gems_is_far_apart_in_colour() {
        let _serial = crate::ui::local::serial();
        for (i, &gi) in GEMS.iter().enumerate() {
            for (j, &gj) in GEMS.iter().enumerate().skip(i + 1) {
                let (a, b) = (lab(gi), lab(gj));
                let de = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                assert!(de >= 44.0, "gems {i} and {j} are only dE76 {de:.1} apart");
            }
        }
    }
}
/// The piece's body: (sides, rotation°, size). 0 sides = circle. Shape is the first cue.
pub const SHAPES: [(u8, f32, f32); 6] = [(0, 0.0, 1.0), (4, 45.0, 1.22), (3, -90.0, 1.3), (6, 0.0, 1.1), (4, 0.0, 1.25), (5, -90.0, 1.15)];

/// How a stroke ends, after Icelandic staves (galdrastafir): the "modifiers" at line ends.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Plain,
    Fork, // two short prongs, like a branch or root
    Bud,  // a little ring around the star
    Bar,  // a crossbar
}
use End::*;

/// The constellation sigil drawn inside each body (unit coords, y down); lines are (from, to, end at `to`).
/// Older outline runes: design/runes-v1.md. Design notes: design/sigils.md.
struct Rune {
    stars: &'static [(f32, f32)],
    lines: &'static [(usize, usize, End)],
    rings: &'static [usize],
    crescent: bool,
}
const RUNES: [Rune; 6] = [
    // rose: the moon cradling a seed
    Rune { stars: &[(0.65, -0.76), (-1.0, 0.0), (0.65, 0.76), (0.42, 0.0)], lines: &[], rings: &[3], crescent: true },
    // amber: Dagaz, dawn (a bowtie between two staves)
    Rune { stars: &[(-0.62, -0.62), (0.62, -0.62), (0.62, 0.62), (-0.62, 0.62), (0.0, 0.0)],
           lines: &[(0, 3, Plain), (1, 2, Plain), (4, 0, Plain), (4, 1, Plain), (4, 2, Plain), (4, 3, Plain)], rings: &[4], crescent: false },
    // sun: Algiz as a seedling (roots fork down, three budding shoots)
    Rune { stars: &[(0.0, 0.8), (0.0, 0.0), (0.0, -0.75), (-0.5, -0.5), (0.5, -0.5)],
           lines: &[(1, 0, Fork), (1, 2, Bud), (1, 3, Bud), (1, 4, Bud)], rings: &[], crescent: false },
    // mint: a six-armed bloom, arms alternately forked and budded (Vegvisir-like)
    Rune { stars: &[(0.0, 0.0), (0.8, 0.0), (0.4, 0.69), (-0.4, 0.69), (-0.8, 0.0), (-0.4, -0.69), (0.4, -0.69)],
           lines: &[(0, 1, Fork), (0, 2, Bud), (0, 3, Fork), (0, 4, Bud), (0, 5, Fork), (0, 6, Bud)], rings: &[], crescent: false },
    // sky: a compass stave, barred above and below, forked to the sides
    Rune { stars: &[(0.0, 0.0), (0.0, -0.85), (0.0, 0.85), (-0.55, 0.0), (0.55, 0.0)],
           lines: &[(0, 1, Bar), (0, 2, Bar), (0, 3, Fork), (0, 4, Fork)], rings: &[0], crescent: false },
    // violet: pentagram
    Rune { stars: &[(0.0, -0.85), (0.81, -0.26), (0.5, 0.69), (-0.5, 0.69), (-0.81, -0.26)],
           lines: &[(0, 2, Plain), (2, 4, Plain), (4, 1, Plain), (1, 3, Plain), (3, 0, Plain)], rings: &[], crescent: false },
];

/// Deterministic 0..1 noise per (jewel seed, channel).
pub fn hash(seed: u32, k: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Piecewise keyframes with smoothstep between keys; `u` in 0..1.
pub fn keys(u: f32, k: &[(f32, f32)]) -> f32 {
    let u = u.clamp(0.0, 1.0);
    for w in k.windows(2) {
        let ((a, va), (b, vb)) = (w[0], w[1]);
        if u <= b {
            let s = if b > a { ((u - a) / (b - a)).clamp(0.0, 1.0) } else { 1.0 };
            return va + (vb - va) * s * s * (3.0 - 2.0 * s);
        }
    }
    k.last().unwrap().1
}

/// A clock: phase 0..1 of a period that differs per jewel.
pub fn clock(t: f32, seed: u32, k: u32, base: f32, spread: f32) -> f32 {
    let period = base + hash(seed, k) * spread;
    ((t / period) + hash(seed, k + 100)).fract()
}

/// 0 at both ends of a looping 0..1 timer, 1 in the middle: multiply a looping size or alpha by it so the wrap can't pop.
pub fn loop_env(u: f32) -> f32 {
    (u * std::f32::consts::PI).sin().max(0.0)
}

/// How a jewel is posed this frame (multipliers on top of its idle motion).
#[derive(Clone, Copy)]
pub struct Pose {
    pub dy: f32,    // fraction of radius, negative = up
    pub sx: f32,
    pub sy: f32,
    pub lean: f32,  // degrees
    pub white: f32, // 0..1 flare towards white
    pub alpha: f32,
    pub scale: f32,
    pub halo: f32,
    pub idle: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Pose { dy: 0.0, sx: 1.0, sy: 1.0, lean: 0.0, white: 0.0, alpha: 1.0, scale: 1.0, halo: 1.0, idle: true }
    }
}

/// A glow's rings: alpha falls off as (1 - d)², sampled at a few radii and blended linearly between them.
/// Vertex colour on the plain white texture, so glows batch with the shapes around them: a glow texture
/// split every gem into several draw calls (about 1,700 a frame on the board).
fn fill_glow(m: &mut Mesh, p: Vec2, r: f32, c: Color) {
    const RINGS: [f32; 3] = [0.3, 0.62, 1.0];
    // the indices depend only on the segment count, so each is built once
    static INDICES: Local<[Vec<u16>; 25]> = Local::new([const { Vec::new() }; 25]);
    let segs = ((r / 3.0) as usize).clamp(8, 24); // a few-pixel sparkle needs no more than an octagon
    m.vertices.clear();
    m.vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c));
    for d in RINGS {
        let col = Color::new(c.r, c.g, c.b, c.a * (1.0 - d) * (1.0 - d));
        for k in 0..segs {
            let q = p + Vec2::from_angle(k as f32 * TAU / segs as f32) * (r * d);
            m.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, col));
        }
    }
    INDICES.with_borrow_mut(|all| {
        let indices = &mut all[segs];
        if indices.is_empty() {
            let at = |ring: usize, k: usize| (1 + ring * segs + k % segs) as u16;
            for k in 0..segs {
                indices.extend([0, at(0, k), at(0, k + 1)]);
                for ring in 1..RINGS.len() {
                    indices.extend([at(ring - 1, k), at(ring, k), at(ring, k + 1), at(ring - 1, k), at(ring, k + 1), at(ring - 1, k + 1)]);
                }
            }
        }
        m.indices.clear();
        m.indices.extend_from_slice(indices);
    });
}

pub struct Jewels {}

impl Jewels {
    pub fn new() -> Jewels {
        Jewels {}
    }

    pub fn glow(&self, p: Vec2, r: f32, c: Color) {
        static SCRATCH: Local<Mesh> = Local::new(Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None });
        SCRATCH.with_borrow_mut(|m| {
            fill_glow(m, p, r, c);
            draw_mesh(m);
        });
    }

    /// Draw jewel `c` centred on `p` with radius `r`. `seed` gives it its own clocks.
    pub fn draw(&self, c: u8, p: Vec2, r: f32, t: f32, seed: u32, pose: Pose) {
        let ci = c as usize;
        let (dy, sx, sy, mut lean, mut halo) = (pose.dy, pose.sx, pose.sy, pose.lean, pose.halo);
        if pose.idle {
            lean += keys(clock(t, seed, 1, 6.3, 2.6), &[(0.0, 0.0), (0.17, -2.6), (0.31, -1.0), (0.52, 2.2), (0.69, 0.4), (0.84, 1.6), (1.0, 0.0)]);
            // no idle bob or breath: bouncing is saved for hints
            halo *= keys(clock(t, seed, 6, 3.2, 1.3), &[(0.0, 0.75), (0.38, 1.1), (0.55, 1.0), (1.0, 0.75)]);
        }
        let r = r * pose.scale;
        // squash pivots near the bottom, so it sits down rather than shrinking in place
        let c0 = p + vec2(0.0, dy * r + r * (1.0 - sy) * 0.9);
        let a = pose.alpha;
        let mix = |col: Color, w: f32| Color::new(col.r + (1.0 - col.r) * w, col.g + (1.0 - col.g) * w, col.b + (1.0 - col.b) * w, col.a * a);

        let mut halo_c = GEMS[ci];
        halo_c.a = 0.5 * halo * a;
        self.glow(c0, r * 1.55 * halo.max(0.6), halo_c);

        let rune = &RUNES[ci];
        let (sn, cs) = lean.to_radians().sin_cos();
        let at = |(x, y): (f32, f32), scale: f32| c0 + vec2((x * cs - y * sn) * sx, (x * sn + y * cs) * sy) * r * scale;

        // body: a deep, mostly opaque shape with a lit centre and a glowing rim
        let (sides, rot, k) = SHAPES[ci];
        let n = if sides == 0 { 32 } else { sides as usize };
        let body: Vec<Vec2> = (0..n)
            .map(|i| {
                let ang = rot.to_radians() + i as f32 * TAU / n as f32;
                at((ang.cos(), ang.sin()), 0.82 * k)
            })
            .collect();
        let g = GEMS[ci];
        let deep = mix(GEMS_DEEP[ci], pose.white);
        for i in 0..n {
            draw_triangle(c0, body[i], body[(i + 1) % n], deep);
        }
        let mut inner = mix(g, pose.white);
        inner.a = 0.45 * a;
        self.glow(c0, r * 0.8, inner);
        // edges are a constellation: stars at the corners (and mid-edge on the long sides),
        // joined by v1's glowing star-lines
        let edge_stars: Vec<(Vec2, bool)> = if sides == 0 {
            (0..8).map(|i| (at(((i as f32 * TAU / 8.0).cos() * 0.82, (i as f32 * TAU / 8.0).sin() * 0.82), 1.0), true)).collect()
        } else {
            let mids = n <= 4; // few sides = long edges, so add a small star halfway
            (0..n)
                .flat_map(|i| {
                    let (p1, p2) = (body[i], body[(i + 1) % n]);
                    let mut v = vec![(p1, true)];
                    if mids {
                        v.push((p1.lerp(p2, 0.5), false));
                    }
                    v
                })
                .collect()
        };
        let mut wide = mix(g, pose.white);
        wide.a *= 0.26;
        // the circle keeps a round line (stars sit on it), so it never reads as an octagon
        let path: Vec<Vec2> = if sides == 0 { body.clone() } else { edge_stars.iter().map(|e| e.0).collect() };
        let m = path.len();
        for i in 0..m {
            let (p1, p2) = (path[i], path[(i + 1) % m]);
            draw_line(p1.x, p1.y, p2.x, p2.y, r * 0.18, wide);
            draw_line(p1.x, p1.y, p2.x, p2.y, r * 0.06, mix(g, pose.white));
            draw_line(p1.x, p1.y, p2.x, p2.y, r * 0.022, mix(LIGHT[ci], pose.white));
        }
        for (i, &(q, corner)) in edge_stars.iter().enumerate() {
            // edge stars twinkle rarely, so the sigil's stars stay the main sparkle
            let u = clock(t, seed, 40 + i as u32, 7.0, 6.0);
            let tw = if pose.idle { keys(u, &[(0.0, 0.0), (0.93, 0.0), (0.96, 1.0), (1.0, 0.0)]) } else { 0.0 };
            let mut gl = mix(g, 0.3 + pose.white * 0.7);
            gl.a = 0.65 * a;
            self.glow(q, r * if corner { 0.3 } else { 0.2 } * (1.0 + 0.5 * tw), gl);
            draw_circle(q.x, q.y, r * if corner { 0.07 } else { 0.045 }, Color::new(1.0, 1.0, 1.0, a));
            if tw > 0.01 {
                sparkle(q, r * 0.4 * tw, 45.0 * u, Color::new(1.0, 1.0, 1.0, tw * a));
            }
        }

        // a ring of runic dots just inside the rim, turning very slowly, like a drawn spell circle
        let ring_r = 0.82 * k * (std::f32::consts::PI / n as f32).cos() * 0.84;
        let spin = t * 0.1 + hash(seed, 7) * TAU;
        for d in 0..20 {
            let ang = spin + d as f32 * TAU / 20.0;
            let q = at((ang.cos() * ring_r, ang.sin() * ring_r), 1.0);
            let big = d % 5 == 0;
            draw_circle(q.x, q.y, r * if big { 0.035 } else { 0.02 }, Color::new(1.0, 1.0, 1.0, if big { 0.5 } else { 0.28 } * a));
        }

        // sigil inside, in bright starlight; now and then a swell of light runs from the heart outward
        let ss = 0.5;
        let ink = mix(LIGHT[ci], pose.white);
        let pulse_u = clock(t, seed, 8, 5.5, 3.0);
        let swell = |d: f32| keys(pulse_u - d * 0.06, &[(0.0, 0.0), (0.78, 0.0), (0.86, 1.0), (1.0, 0.0)]);
        if rune.crescent {
            // outer circle r=1 minus inner circle r=0.8 at (0.4, 0): a strip between the two arcs
            let m = 18;
            let arc = |s: f32| {
                let (ao, ai) = ((49.5 + s * 261.0f32).to_radians(), (71.8 + s * 216.4f32).to_radians());
                (at((ao.cos(), ao.sin()), ss), at((0.4 + 0.8 * ai.cos(), 0.8 * ai.sin()), ss))
            };
            let mut glow_c = g;
            glow_c.a = (0.5 + 0.4 * swell(0.5)) * a;
            self.glow(at((-0.5, 0.0), ss), r * 0.55, glow_c);
            for q in 0..m {
                let ((o1, i1), (o2, i2)) = (arc(q as f32 / m as f32), arc((q + 1) as f32 / m as f32));
                draw_triangle(o1, o2, i2, ink);
                draw_triangle(o1, i2, i1, ink);
            }
        }
        let stroke = |p1: Vec2, p2: Vec2, boost: f32| {
            let mut soft = mix(g, 0.4 + pose.white * 0.6);
            soft.a *= 0.5 + 0.5 * boost;
            draw_line(p1.x, p1.y, p2.x, p2.y, r * (0.11 + 0.06 * boost), soft);
            draw_line(p1.x, p1.y, p2.x, p2.y, r * 0.04, ink);
        };
        for &(x, y, end) in rune.lines {
            let (a0, b0) = (rune.stars[x], rune.stars[y]);
            let (p1, p2) = (at(a0, ss), at(b0, ss));
            let boost = swell(vec2(b0.0, b0.1).length());
            stroke(p1, p2, boost);
            let dir = (p2 - p1).normalize_or_zero();
            let len = r * 0.17;
            match end {
                Fork => {
                    for sgn in [-1.0f32, 1.0] {
                        let (s2, c2) = (sgn * 0.7f32).sin_cos();
                        let d2 = vec2(dir.x * c2 - dir.y * s2, dir.x * s2 + dir.y * c2);
                        stroke(p2, p2 + d2 * len, boost);
                    }
                }
                Bar => {
                    let perp = vec2(-dir.y, dir.x) * len * 0.85;
                    stroke(p2 - perp, p2 + perp, boost);
                }
                Bud => draw_circle_lines(p2.x, p2.y, r * 0.13, r * 0.03, ink),
                Plain => {}
            }
        }
        for &i in rune.rings {
            let q = at(rune.stars[i], ss);
            draw_circle_lines(q.x, q.y, r * 0.15, r * 0.03, ink);
        }
        // stars; now and then one twinkles
        for (j, &st) in rune.stars.iter().enumerate() {
            let q = at(st, ss);
            let u = clock(t, seed, 20 + j as u32, 4.5, 5.0);
            let tw = if pose.idle { keys(u, &[(0.0, 0.0), (0.86, 0.0), (0.91, 1.0), (1.0, 0.0)]) } else { 0.0 };
            let mut gl = mix(g, 0.3 + pose.white * 0.7);
            gl.a = (0.6 + 0.4 * swell(vec2(st.0, st.1).length())) * a;
            self.glow(q, r * (0.26 + 0.15 * tw), gl);
            draw_circle(q.x, q.y, r * 0.075, Color::new(1.0, 1.0, 1.0, a));
            if tw > 0.01 {
                sparkle(q, r * 0.42 * tw, 45.0 * u, Color::new(1.0, 1.0, 1.0, tw * a));
            }
        }
    }
}

impl Jewels {
    /// What a power piece adds, drawn *behind* its sigil (Row/Col/Bomb), or the whole Star piece.
    #[allow(clippy::too_many_arguments)]
    pub fn power(&self, p: Power, c: u8, at: Vec2, r: f32, t: f32, seed: u32, pose: Pose) {
        let a = pose.alpha;
        let pos = at + vec2(0.0, pose.dy * r);
        let r = r * pose.scale;
        let g = GEMS[c as usize % 6];
        match p {
            Power::Row | Power::Col => {
                // a comet streaking through: a beam with bright heads that lean outward
                let dir = if p == Power::Row { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
                let reach = r * (1.28 + 0.06 * (t * 3.1 + seed as f32).sin());
                let (e1, e2) = (pos - dir * reach, pos + dir * reach);
                let mut wide = g;
                wide.a = 0.35 * a;
                draw_line(e1.x, e1.y, e2.x, e2.y, r * 0.5, wide);
                let mut mid = LIGHT[c as usize % 6];
                mid.a = 0.9 * a;
                draw_line(e1.x, e1.y, e2.x, e2.y, r * 0.14, mid);
                for e in [e1, e2] {
                    let mut gl = g;
                    gl.a = 0.9 * a;
                    self.glow(e, r * 0.45, gl);
                    sparkle(e, r * 0.36, t * 90.0, Color::new(1.0, 1.0, 1.0, a));
                }
            }
            Power::Bomb => {
                // a nova: a slowly turning starburst behind the piece, breathing light
                let k = 1.0 + 0.08 * (t * 2.3 + seed as f32).sin();
                let mut gl = g;
                gl.a = 0.6 * a;
                self.glow(pos, r * 2.0 * k, gl);
                for i in 0..8 {
                    let ang = t * 0.6 + i as f32 * TAU / 8.0;
                    let len = r * if i % 2 == 0 { 1.45 } else { 1.15 } * k;
                    let tip = pos + vec2(ang.cos(), ang.sin()) * len;
                    let side = vec2(-ang.sin(), ang.cos()) * r * 0.16;
                    let mut ray = LIGHT[c as usize % 6];
                    ray.a = 0.85 * a;
                    draw_triangle(tip, pos + side, pos - side, ray);
                }
            }
            Power::Star => {
                // the wishing star: every colour circling a white star
                let mut halo = GEMS[((t * 1.5) as usize) % 6];
                halo.a = 0.55 * a;
                self.glow(pos, r * 2.0, halo);
                for (i, &gem) in GEMS.iter().enumerate() {
                    let ang = t * 1.1 + i as f32 * TAU / 6.0;
                    let q = pos + vec2(ang.cos(), ang.sin()) * r * 0.95;
                    let mut cc = gem;
                    cc.a = 0.9 * a;
                    self.glow(q, r * 0.4, cc);
                    draw_circle(q.x, q.y, r * 0.09, Color::new(1.0, 1.0, 1.0, a));
                }
                let white = Color::new(1.0, 1.0, 1.0, a);
                let spin = t * 25.0;
                let mut pale = Color::new(1.0, 0.92, 0.98, 0.8 * a);
                sparkle(pos, r * 0.85, spin + 45.0, pale);
                sparkle(pos, r * 1.1 * pose.sy.max(0.8), spin, white);
                pale.a = a;
                draw_circle(pos.x, pos.y, r * 0.2, pale);
            }
        }
    }

    /// A constellation border: glowing line round `rect`, stars on corners and every `step` px.
    /// `moons`: one per column that drops runes in, as its x and its glint (1 as a rune drops, fading to 0).
    pub fn frame(&self, rect: Rect, c: Color, t: f32, step: f32, seed: u32, moons: &[(f32, f32)]) {
        let pts = [rect.point(), vec2(rect.right(), rect.y), vec2(rect.right(), rect.bottom()), vec2(rect.x, rect.bottom())];
        let mut wide = c;
        wide.a = 0.22;
        for i in 0..4 {
            let (p1, p2) = (pts[i], pts[(i + 1) % 4]);
            draw_line(p1.x, p1.y, p2.x, p2.y, 9.0 * step / 40.0, wide);
            draw_line(p1.x, p1.y, p2.x, p2.y, 2.5 * step / 40.0, c);
            draw_line(p1.x, p1.y, p2.x, p2.y, 1.0 * step / 40.0, Color::new(1.0, 1.0, 1.0, 0.7));
            let n = ((p2 - p1).length() / step).round().max(1.0) as usize;
            for k in 0..n {
                if i == 0 && k > 0 {
                    continue; // the top edge's star dots are moons
                }
                let q = p1.lerp(p2, k as f32 / n as f32);
                let corner = k == 0;
                let u = clock(t, seed, (i * 50 + k) as u32, 5.0, 6.0);
                let tw = keys(u, &[(0.0, 0.0), (0.92, 0.0), (0.96, 1.0), (1.0, 0.0)]);
                let mut gl = c;
                gl.a = 0.7;
                let rr = step * if corner { 0.3 } else { 0.16 };
                self.glow(q, rr * (1.6 + tw), gl);
                draw_circle(q.x, q.y, rr * 0.3, WHITE);
                if corner || tw > 0.01 {
                    sparkle(q, rr * if corner { 1.1 + 0.4 * tw } else { 1.6 * tw }, 45.0 * u, WHITE);
                }
            }
            if i == 0 {
                let m = moons.len();
                for (j, &(x, glint)) in moons.iter().enumerate() {
                    moon(vec2(x, p1.y), step * 0.18, Phase { lit: moon_phase(j, m), waning: j * 2 + 1 > m }, c, glint);
                }
            }
        }
    }
}

/// Moon `i` of `m` along the border: 1 (thin crescent) at the ends up to 4 (full) in the middle.
fn moon_phase(i: usize, m: usize) -> u8 {
    let mid = (m as f32 - 1.0) / 2.0;
    let from_mid = if mid > 0.0 { (i as f32 - mid).abs() / mid } else { 0.0 };
    1 + (3.0 * (1.0 - from_mid)).round() as u8
}

/// The kit's moon in a `glow`; `glint` (1 fading to 0) brightens the glow and grows a white sparkle over it.
fn moon(at: Vec2, r: f32, phase: Phase, glow: Color, glint: f32) {
    icon::draw(Icon::Moon(phase), at, 2.0 * r, glow.with_alpha(0.45 + 0.35 * glint));
    if glint > 0.0 {
        sparkle(at, 0.6 * r * (1.0 - glint), 0.0, Color::new(1.0, 1.0, 1.0, glint));
    }
}

pub const METAL: Color = Color::new(0.80, 0.80, 0.88, 1.0);
const METAL_DARK: Color = Color::new(0.24, 0.21, 0.34, 1.0);
const METAL_HI: Color = Color::new(1.0, 0.98, 1.0, 0.9);

/// A bevelled silver stroke: dark edge, bright body, a highlight along its upper side.
pub fn silver_line(a: Vec2, b: Vec2, w: f32) {
    let d = (b - a).normalize_or_zero();
    let n = vec2(-d.y, d.x);
    let up = if n.y < 0.0 { n } else { -n };
    draw_line(a.x, a.y, b.x, b.y, w * 1.5, METAL_DARK);
    draw_line(a.x, a.y, b.x, b.y, w, METAL);
    let o = up * w * 0.22;
    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 0.3, METAL_HI);
}

pub fn silver_path(pts: &[Vec2], w: f32, closed: bool) {
    let n = pts.len();
    let segs = if closed { n } else { n - 1 };
    // three passes so later segments' dark edges never cover earlier highlights
    for pass in 0..3 {
        for i in 0..segs {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let d = (b - a).normalize_or_zero();
            let nn = vec2(-d.y, d.x);
            let up = if nn.y < 0.0 { nn } else { -nn };
            match pass {
                0 => draw_line(a.x, a.y, b.x, b.y, w * 1.5, METAL_DARK),
                1 => {
                    draw_line(a.x, a.y, b.x, b.y, w, METAL);
                    draw_circle(b.x, b.y, w * 0.5, METAL);
                }
                _ => {
                    let o = up * w * 0.22;
                    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 0.3, METAL_HI);
                }
            }
        }
    }
}

pub fn silver_ring(at: Vec2, r: f32, w: f32) {
    let pts: Vec<Vec2> = (0..40).map(|i| at + vec2((i as f32 * TAU / 40.0).cos(), (i as f32 * TAU / 40.0).sin()) * r).collect();
    silver_path(&pts, w, true);
}

/// A pearl: soft white with a lilac shadow and a bright catchlight.
pub fn pearl(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r * 1.2, METAL_DARK);
    draw_circle(p.x, p.y, r, Color::new(0.93, 0.9, 0.98, 1.0));
    draw_circle(p.x + r * 0.18, p.y + r * 0.2, r * 0.7, Color::new(0.85, 0.8, 0.95, 1.0));
    draw_circle(p.x - r * 0.12, p.y - r * 0.12, r * 0.6, Color::new(1.0, 0.97, 1.0, 1.0));
    draw_circle(p.x - r * 0.35, p.y - r * 0.35, r * 0.28, WHITE);
}

/// Design prototype (D12 mock): SIGILS_NOSPARK hides loose sparkles; frame studs set KEEP_SPARK while they draw.
pub static KEEP_SPARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn no_spark() -> bool {
    crate::dev::dev().nospark.is_some() && crate::store::test_bank().is_some()
}
/// A sparkle that means something (a lit star, a glyph): drawn even under SIGILS_NOSPARK.
pub fn sparkle_keep(p: Vec2, size: f32, rot_deg: f32, c: Color) {
    KEEP_SPARK.store(true, std::sync::atomic::Ordering::Relaxed);
    sparkle(p, size, rot_deg, c);
    KEEP_SPARK.store(false, std::sync::atomic::Ordering::Relaxed);
}
/// Four-point star.
pub fn sparkle(p: Vec2, size: f32, rot_deg: f32, c: Color) {
    if no_spark() && !KEEP_SPARK.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let rot = rot_deg.to_radians();
    for i in 0..4 {
        let a = rot + i as f32 * TAU / 4.0;
        let tip = p + vec2(a.cos(), a.sin()) * size;
        let l = p + vec2((a - 0.785).cos(), (a - 0.785).sin()) * size * 0.22;
        let rr = p + vec2((a + 0.785).cos(), (a + 0.785).sin()) * size * 0.22;
        draw_triangle(tip, l, rr, c);
    }
}

/// Stardust thrown from a matched jewel. Goal colours fly into the gauge; the rest arc and fade.
#[derive(Clone)]
pub struct Dust {
    pub pos: Vec2,
    pub vel: Vec2,
    pub color: Color,
    pub age: f32,
    /// Index of the goal this mote counts toward; None = it just sparkles out.
    pub goal: Option<usize>,
    pub spin: f32,
    /// False for a mote that only shows mana (#662): it flies to its gauge but fills nothing.
    pub tally: bool,
}

pub const MOTES_PER_GEM: u32 = 7;

pub fn burst(p: Vec2, r: f32, color: Color, goal: Option<usize>, out: &mut Vec<Dust>) {
    for _ in 0..MOTES_PER_GEM {
        let a = rand::gen_range(0.0, TAU);
        let speed = rand::gen_range(3.0, 7.5) * r;
        out.push(Dust { pos: p, vel: vec2(a.cos(), a.sin() - 0.5) * speed, color, age: 0.0, goal, spin: rand::gen_range(0.0, 90.0), tally: true });
    }
}

/// Advance dust; returns the goal index of each mote that reached `target` this frame.
pub fn step_dust(dust: &mut Vec<Dust>, targets: &[Vec2], dt: f32, u: f32) -> Vec<usize> {
    let mut arrived = Vec::new();
    dust.retain_mut(|d| {
        d.age += dt;
        d.spin += dt * 360.0;
        if let (Some(g), true) = (d.goal, d.age > 0.16) {
            // pulled harder the longer it flies, so it eases out then swoops in
            let pull = 900.0 * u + 2600.0 * u * (d.age - 0.16);
            let target = targets[g];
            let want = (target - d.pos).normalize_or_zero() * pull;
            d.vel = d.vel.lerp(want, (dt * 7.0).min(1.0));
            if d.pos.distance(target) < 14.0 * u {
                if d.tally {
                    arrived.push(g);
                }
                return false;
            }
        } else {
            d.vel.y += 1400.0 * u * dt; // thrown things fall
            d.vel *= 1.0 - dt * 1.5;
        }
        d.pos += d.vel * dt;
        d.age < if d.goal.is_some() { 2.5 } else { 0.65 }
    });
    arrived
}

pub fn draw_dust(dust: &[Dust], u: f32) {
    for d in dust {
        let fade = if d.goal.is_some() { 1.0 } else { 1.0 - d.age / 0.65 };
        let mut c = d.color;
        c.a = 0.45 * fade;
        let tail = d.pos - d.vel * 0.025;
        draw_circle(tail.x, tail.y, 2.2 * u, c);
        sparkle(d.pos, 6.0 * u, d.spin, Color::new(1.0, 0.97, 0.99, fade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_display_mote_lands_without_filling_its_goal() {
        let _serial = crate::ui::local::serial();
        let mote = |tally| Dust { pos: vec2(0.0, 0.0), vel: Vec2::ZERO, color: WHITE, age: 1.0, goal: Some(0), spin: 0.0, tally };
        let mut dust = vec![mote(false)];
        assert!(step_dust(&mut dust, &[vec2(1.0, 0.0)], 0.01, 1.0).is_empty() && dust.is_empty());
        let mut dust = vec![mote(true)];
        assert_eq!(step_dust(&mut dust, &[vec2(1.0, 0.0)], 0.01, 1.0), [0]);
    }
    #[test]
    fn keys_hold_the_first_value_before_the_first_key() {
        let _serial = crate::ui::local::serial();
        let k = [(0.3, 0.5), (1.0, 1.0)];
        assert_eq!(keys(0.0, &k), 0.5);
        assert_eq!(keys(0.1, &k), 0.5);
    }

    #[test]
    fn loop_env_is_zero_at_the_ends() {
        let _serial = crate::ui::local::serial();
        assert!(loop_env(0.0).abs() < 1e-6 && loop_env(1.0).abs() < 1e-6);
        assert!((loop_env(0.5) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_glow_is_one_soft_mesh_that_fades_to_nothing() {
        let _serial = crate::ui::local::serial();
        for r in [2.0, 30.0, 200.0] {
            let mut m = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
            fill_glow(&mut m, vec2(10.0, 20.0), r, Color::new(1.0, 0.5, 0.2, 0.8));
            let (v, i) = (m.vertices, m.indices);
            assert!(i.len() % 3 == 0 && i.iter().all(|&k| (k as usize) < v.len()), "r {r}: indices stay in the mesh");
            assert_eq!(v[0].color, [255, 127, 51, 204], "full colour at the centre");
            assert!(v[v.len() - (v.len() - 1) / 3..].iter().all(|x| x.color[3] == 0), "r {r}: clear at the rim");
            let segs = (v.len() - 1) / 3;
            // ring alphas 0.8*(1-0.3)² and 0.8*(1-0.62)² of 255 = 100 and 29, give or take one for the u8 conversion
            assert!((99..=100).contains(&v[1].color[3]) && (28..=29).contains(&v[1 + segs].color[3]), "r {r}: rings fade as (1-d)² of the alpha");
            assert!(v.iter().skip(1).all(|x| vec2(x.position.x, x.position.y).distance(vec2(10.0, 20.0)) <= r + 0.01));
        }
    }
    #[test]
    fn moons_wax_to_full_in_the_middle() {
        let _serial = crate::ui::local::serial();
        assert_eq!((0..7).map(|i| moon_phase(i, 7)).collect::<Vec<_>>(), [1, 2, 3, 4, 3, 2, 1]);
        assert_eq!(moon_phase(0, 1), 4);
        assert!((1..12).all(|m| (0..m).all(|i| (1..=4).contains(&moon_phase(i, m)))));
    }
    #[test]
    fn keys_hit_keyframes_and_clamp() {
        let _serial = crate::ui::local::serial();
        let k = [(0.0, 1.0), (0.5, 3.0), (1.0, 2.0)];
        assert_eq!(keys(0.0, &k), 1.0);
        assert_eq!(keys(0.5, &k), 3.0);
        assert_eq!(keys(2.0, &k), 2.0);
        assert!((keys(0.25, &k) - 2.0).abs() < 1e-5);
        assert!((0..500).all(|i| (0.0..=1.0).contains(&hash(i, 3))));
    }
}
