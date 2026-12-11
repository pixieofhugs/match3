//! Constellation jewels, drawn procedurally. Motion rules (World Zero onboarding notes):
//! separate layers (lean, rise/fall, squash) each on its own uneven clock, clocks differ
//! per jewel so nothing moves in step, wind up before big moves, hold poses.
use coven_core::Power;
use macroquad::prelude::*;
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
        assert_eq!(super::sides(0.5), 12);
        assert_eq!(super::sides(-100.0), super::sides(100.0));
        assert_eq!(super::sides(100.0), 45); // ceil(pi * sqrt(200))
        assert_eq!(super::sides(1e6), 255);
    }
}

const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
pub const GEMS: [Color; 6] = [hex(0xff6f91), hex(0xffa45c), hex(0xffd85c), hex(0x6fdc8c), hex(0x6cb8ff), hex(0xb98cff)];
pub const LIGHT: [Color; 6] = [hex(0xffe1ea), hex(0xffe9d4), hex(0xfff6cf), hex(0xdcf8e4), hex(0xdcefff), hex(0xefe4ff)];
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
            let s = if b > a { (u - a) / (b - a) } else { 1.0 };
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
fn glow_mesh(p: Vec2, r: f32, c: Color) -> (Vec<Vertex>, Vec<u16>) {
    const RINGS: [f32; 3] = [0.3, 0.62, 1.0];
    let segs = ((r / 3.0) as usize).clamp(8, 24); // a few-pixel sparkle needs no more than an octagon
    let mut vertices = Vec::with_capacity(1 + segs * RINGS.len());
    let mut indices = Vec::with_capacity(3 * segs * (2 * RINGS.len() - 1));
    vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c));
    for d in RINGS {
        let col = Color::new(c.r, c.g, c.b, c.a * (1.0 - d) * (1.0 - d));
        for k in 0..segs {
            let q = p + Vec2::from_angle(k as f32 * TAU / segs as f32) * (r * d);
            vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, col));
        }
    }
    let at = |ring: usize, k: usize| (1 + ring * segs + k % segs) as u16;
    for k in 0..segs {
        indices.extend([0, at(0, k), at(0, k + 1)]);
        for ring in 1..RINGS.len() {
            indices.extend([at(ring - 1, k), at(ring, k), at(ring, k + 1), at(ring - 1, k), at(ring, k + 1), at(ring - 1, k + 1)]);
        }
    }
    (vertices, indices)
}

pub struct Jewels {}

impl Jewels {
    pub fn new() -> Jewels {
        Jewels {}
    }

    pub fn glow(&self, p: Vec2, r: f32, c: Color) {
        let (vertices, indices) = glow_mesh(p, r, c);
        draw_mesh(&Mesh { vertices, indices, texture: None });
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
        let deep = mix(Color::new(g.r * 0.42, g.g * 0.42, g.b * 0.5, 0.92), pose.white);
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
    pub fn frame(&self, rect: Rect, c: Color, t: f32, step: f32, seed: u32) {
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
                let m = ((p2 - p1).length() / step).round().max(1.0) as usize;
                for j in 0..m {
                    let q = p1.lerp(p2, (j + 1) as f32 / (m + 1) as f32);
                    moon(self, q, step * 0.18, moon_phase(j, m), j * 2 + 1 > m, c);
                }
            }
        }
    }

    /// A round medallion in polished silver: double rim, a ring of pearls (a few twinkle),
    /// little curls at its shoulders, and a soft glow of `c` inside.
    pub fn medallion(&self, at: Vec2, r: f32, c: Color, t: f32, seed: u32, lit: f32) {
        let mut gl = c;
        gl.a = 0.25 + 0.4 * lit;
        self.glow(at, r * 1.8, gl);
        for side in [-1.0f32, 1.0] {
            curl(at + vec2(side * r * 0.78, r * 0.72), r * 0.34, side, r * 0.07);
        }
        draw_circle(at.x, at.y, r, Color::new(c.r * 0.2, c.g * 0.16, c.b * 0.3, 0.97));
        let mut inner = c;
        inner.a = 0.35;
        self.glow(at, r * 1.05, inner);
        silver_ring(at, r, r * 0.11);
        silver_ring(at, r * 0.8, r * 0.04);
        for i in 0..12 {
            let ang = i as f32 * TAU / 12.0 - TAU / 4.0;
            let q = at + vec2(ang.cos(), ang.sin()) * r * 1.0;
            pearl(q, r * if i % 3 == 0 { 0.11 } else { 0.075 });
            let u = clock(t, seed, 60 + i as u32, 4.0, 6.0);
            let tw = keys(u, &[(0.0, 0.0), (0.92, 0.0), (0.96, 1.0), (1.0, 0.0)]);
            if tw > 0.01 {
                sparkle(q, r * 0.32 * tw, 45.0 * u, WHITE);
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

/// A dark disc with a white rim and a lavender glow; `phase` 4 is full, less is a crescent lit on its right (or left if `waning`).
fn moon(jw: &Jewels, at: Vec2, r: f32, phase: u8, waning: bool, glow: Color) {
    let mut g = glow;
    g.a = 0.45;
    jw.glow(at, r * 1.9, g);
    draw_circle(at.x, at.y, r, Color::new(0.14, 0.10, 0.33, 1.0));
    let lit = Color::new(1.0, 0.965, 0.784, 1.0);
    if phase >= 4 {
        draw_circle(at.x, at.y, r, lit);
    } else {
        // thin strips between the limb and the terminator ellipse (rx shrinks as the phase grows)
        let (side, e) = (if waning { -1.0 } else { 1.0 }, 1.0 - phase as f32 / 2.2);
        let n = 24;
        let h = 2.0 * r / n as f32;
        for s in 0..n {
            let dy = -r + (s as f32 + 0.5) * h;
            let w = (r * r - dy * dy).sqrt();
            let (a, b) = (w * e * side, w * side);
            draw_rectangle(at.x + a.min(b), at.y + dy - h * 0.5, (b - a).abs(), h + 0.3, lit);
        }
    }
    draw_circle_lines(at.x, at.y, r, (r * 0.18).max(1.0), WHITE);
}

pub const SILVER: Color = Color::new(0.80, 0.80, 0.88, 1.0);
const SILVER_DARK: Color = Color::new(0.24, 0.21, 0.34, 1.0);
const SILVER_HI: Color = Color::new(1.0, 0.98, 1.0, 0.9);

/// A bevelled silver stroke: dark edge, bright body, a highlight along its upper side.
pub fn silver_line(a: Vec2, b: Vec2, w: f32) {
    let d = (b - a).normalize_or_zero();
    let n = vec2(-d.y, d.x);
    let up = if n.y < 0.0 { n } else { -n };
    draw_line(a.x, a.y, b.x, b.y, w * 1.5, SILVER_DARK);
    draw_line(a.x, a.y, b.x, b.y, w, SILVER);
    let o = up * w * 0.22;
    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 0.3, SILVER_HI);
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
                0 => draw_line(a.x, a.y, b.x, b.y, w * 1.5, SILVER_DARK),
                1 => {
                    draw_line(a.x, a.y, b.x, b.y, w, SILVER);
                    draw_circle(b.x, b.y, w * 0.5, SILVER);
                }
                _ => {
                    let o = up * w * 0.22;
                    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 0.3, SILVER_HI);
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
    draw_circle(p.x, p.y, r * 1.2, SILVER_DARK);
    draw_circle(p.x, p.y, r, Color::new(0.93, 0.9, 0.98, 1.0));
    draw_circle(p.x + r * 0.18, p.y + r * 0.2, r * 0.7, Color::new(0.85, 0.8, 0.95, 1.0));
    draw_circle(p.x - r * 0.12, p.y - r * 0.12, r * 0.6, Color::new(1.0, 0.97, 1.0, 1.0));
    draw_circle(p.x - r * 0.35, p.y - r * 0.35, r * 0.28, WHITE);
}

/// An ornate silver frame: bevelled double border, pearls along it (some twinkle),
/// big pearls and curls at the corners.
pub fn silver_frame(rect: Rect, t: f32, seed: u32, step: f32) {
    let w = step * 0.08;
    let corners = |inset: f32| {
        vec![
            vec2(rect.x + inset, rect.y + inset),
            vec2(rect.right() - inset, rect.y + inset),
            vec2(rect.right() - inset, rect.bottom() - inset),
            vec2(rect.x + inset, rect.bottom() - inset),
        ]
    };
    silver_path(&corners(0.0), w, true);
    silver_path(&corners(step * 0.16), w * 0.45, true);
    for (i, side) in [(0usize, 1usize), (3, 2)].iter().enumerate() {
        let (a, b) = (corners(0.0)[side.0], corners(0.0)[side.1]);
        let n = ((b - a).length() / step).round().max(2.0) as usize;
        for k in 1..n {
            let q = a.lerp(b, k as f32 / n as f32);
            pearl(q, w * 0.9);
            let u = clock(t, seed, (i * 40 + k) as u32, 5.0, 7.0);
            let tw = keys(u, &[(0.0, 0.0), (0.93, 0.0), (0.965, 1.0), (1.0, 0.0)]);
            if tw > 0.01 {
                sparkle(q, step * 0.3 * tw, 45.0 * u, WHITE);
            }
        }
    }
    for (k, c) in corners(0.0).into_iter().enumerate() {
        let inward = vec2(if k == 0 || k == 3 { 1.0 } else { -1.0 }, if k < 2 { 1.0 } else { -1.0 });
        curl(c + inward * step * 0.42, step * 0.2, -inward.x, w * 0.6);
        pearl(c, w * 1.9);
    }
}

/// A silver filigree curl (a tightening spiral ending in a pearl). `dir` = 1 curls one way, -1 the other.
pub fn curl(at: Vec2, size: f32, dir: f32, w: f32) {
    let pts: Vec<Vec2> = (0..=22)
        .map(|k| {
            let th = k as f32 / 22.0 * 1.6 * TAU;
            let rr = size * (1.0 - th / (1.9 * TAU));
            at + vec2(dir * th.cos() * rr, th.sin() * rr) - vec2(dir * size, 0.0)
        })
        .collect();
    silver_path(&pts, w, false);
    pearl(*pts.last().unwrap(), w * 1.1);
}

/// Four-point star.
pub fn sparkle(p: Vec2, size: f32, rot_deg: f32, c: Color) {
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
}

pub fn burst(p: Vec2, r: f32, color: Color, goal: Option<usize>, out: &mut Vec<Dust>) {
    for _ in 0..7 {
        let a = rand::gen_range(0.0, TAU);
        let speed = rand::gen_range(3.0, 7.5) * r;
        out.push(Dust { pos: p, vel: vec2(a.cos(), a.sin() - 0.5) * speed, color, age: 0.0, goal, spin: rand::gen_range(0.0, 90.0) });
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
                arrived.push(g);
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
    fn loop_env_is_zero_at_the_ends() {
        assert!(loop_env(0.0).abs() < 1e-6 && loop_env(1.0).abs() < 1e-6);
        assert!((loop_env(0.5) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_glow_is_one_soft_mesh_that_fades_to_nothing() {
        for r in [2.0, 30.0, 200.0] {
            let (v, i) = glow_mesh(vec2(10.0, 20.0), r, Color::new(1.0, 0.5, 0.2, 0.8));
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
        assert_eq!((0..7).map(|i| moon_phase(i, 7)).collect::<Vec<_>>(), [1, 2, 3, 4, 3, 2, 1]);
        assert_eq!(moon_phase(0, 1), 4);
        assert!((1..12).all(|m| (0..m).all(|i| (1..=4).contains(&moon_phase(i, m)))));
    }
    #[test]
    fn keys_hit_keyframes_and_clamp() {
        let k = [(0.0, 1.0), (0.5, 3.0), (1.0, 2.0)];
        assert_eq!(keys(0.0, &k), 1.0);
        assert_eq!(keys(0.5, &k), 3.0);
        assert_eq!(keys(2.0, &k), 2.0);
        assert!((keys(0.25, &k) - 2.0).abs() < 1e-5);
        assert!((0..500).all(|i| (0.0..=1.0).contains(&hash(i, 3))));
    }
}
