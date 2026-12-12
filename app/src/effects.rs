//! One-shot visual effects for board elements breaking and satchel items being used
//! (design/level-art.md, "Break / motion" and "Use effect"). Each effect is a pure function of its
//! progress `p` (0..1 over `Fx::secs()`), so play can fire one from a cascade `Step` and just draw
//! it every frame until done. Sizes are in `h`, half a board cell, like blockers.rs.
use crate::blockers::{closed, ellipse, fan, lerp, light_path, polyline, rgba, HEX, HEX_CORE, ICE, PLUM};
use crate::ui::theme::ART_OUTLINE;
use crate::jewel::{draw_circle, draw_circle_lines, hash, keys, sparkle, Jewels, Pose, GEMS, LIGHT, METAL};
use crate::stage::{draw_line, draw_triangle};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const CLOUD: Color = Color::new(0.74, 0.70, 0.90, 1.0);
const HEX_PLUM: Color = Color::new(0.38, 0.14, 0.46, 1.0);
const STONE: Color = Color::new(0.48, 0.44, 0.62, 1.0);
const GLASS: Color = Color::new(0.86, 0.9, 1.0, 0.9);
const SPARK_GOLD: Color = Color::new(1.0, 0.9, 0.55, 1.0);
const TEA: Color = Color::new(0.85, 0.55, 0.35, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    /// A hit on a cloud; `left` = layers left after it (0 = it breaks).
    Cloud { left: u8 },
    /// A clear above frost; `left` = frost layers left after it.
    Frost { left: u8 },
    /// A star seed reached the bottom and flies to its goal in the HUD.
    Seed { to: Vec2 },
    Ribbon,
    /// A charge going into a jar of gem colour `ci`.
    Glug { ci: usize },
    /// A jar at 6 charges bursting into mana of colour `ci`.
    Jar { ci: usize },
    Stone,
    Bramble,
    /// The bramble grows into the cell at `to`.
    Grow { to: Vec2 },
    /// The tower falls (centre of its 2×2) and its invader wizard runs off.
    Tower { dir: f32 },
    /// A pre-level charm flies from its garland slot `from` (screen px) onto its cell: 0 comet (row/col clearer), 1 bomb, 2 star.
    Charm { k: usize, from: Vec2 },
    Pin,
    /// Fairy swap between this cell and `other`.
    Fairy { other: Vec2 },
    /// Shooting star across a row from x `x0` to `x1`.
    Shoot { x0: f32, x1: f32 },
    /// Teacup twirl over the board rect.
    Twirl { board: Rect },
}

impl Fx {
    pub fn secs(self) -> f32 {
        match self {
            Fx::Cloud { left: 0 } | Fx::Frost { left: 0 } | Fx::Stone | Fx::Jar { .. } => 0.8,
            Fx::Cloud { .. } | Fx::Frost { .. } | Fx::Glug { .. } | Fx::Pin => 0.45,
            Fx::Seed { .. } | Fx::Ribbon | Fx::Bramble | Fx::Grow { .. } | Fx::Charm { .. } | Fx::Fairy { .. } => 0.9,
            Fx::Shoot { .. } => 0.7,
            Fx::Twirl { .. } => 1.4,
            Fx::Tower { .. } => 2.2,
        }
    }

    /// The peak alpha of each layer `effect` draws at `p` (0 for a layer not drawn); the draw code
    /// reads every layer alpha from here (sparks and shards included).
    pub fn alphas(self, p: f32) -> [f32; 4] {
        let p = p.clamp(0.0, 1.0);
        let after = |t: f32| if p > t { 1.0 - (p - t) / (1.0 - t) } else { 0.0 };
        match self {
            Fx::Cloud { .. } => [0.55 * (1.0 - p), 0.5 * (1.0 - p), 1.0 - p, 0.0],
            // the feathers hold, then shatter into slivers at 0.3
            Fx::Frost { left: 0 } => [1.0 - keys(p, &[(0.0, 0.0), (0.28, 0.0), (0.36, 1.0)]), shard_fade(keys(p, &[(0.0, 0.0), (0.3, 0.0), (1.0, 1.0)])), 0.0, 1.0 - p],
            Fx::Frost { .. } => [
                1.0 - keys(p, &[(0.0, 0.0), (0.45, 0.0), (0.8, 1.0)]),
                shard_fade(keys(p, &[(0.0, 0.0), (0.3, 0.0), (1.0, 1.0)])),
                0.4 * env(p),
                1.0 - p,
            ],
            Fx::Seed { .. } => {
                let f = keys(p, &[(0.0, 0.0), (0.15, 0.0), (1.0, 1.0)]);
                // al[3]: the awake seed's size as it pops
                [1.0 - (p * 2.5).min(1.0), seed_fade(p), if f > 0.0 && f < 1.0 { 1.0 } else { 0.0 }, keys(p, &[(0.0, 1.0), (0.06, 1.15), (0.16, 0.0)])]
            }
            Fx::Ribbon => [1.0 - keys(p, &[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)]), 0.7 * (1.0 - p), 1.0 - p, 0.0],
            Fx::Glug { .. } => [1.0 - p, 0.0, 0.0, 0.0],
            // al[3]: the rune, lit fully, then popped at 0.3
            Fx::Jar { .. } => [0.75 * (1.0 - p), shard_fade(p), 1.0 - p, 1.0 - keys(p, &[(0.0, 0.0), (0.25, 0.0), (0.32, 1.0)])],
            Fx::Stone => [1.0 - keys(p, &[(0.0, 0.0), (0.55, 0.0), (1.0, 1.0)]), shard_fade(p), 1.0 - p, 0.0],
            Fx::Bramble => [env((p * 3.0).min(1.0)), 1.0 - p, 0.0, 0.0],
            Fx::Grow { .. } => [1.0 - keys(p, &[(0.0, 0.0), (0.8, 0.0), (1.0, 1.0)]), after(0.55), 0.0, 0.0],
            Fx::Tower { .. } => {
                let w = (p - 0.4) / 0.6;
                // All 10 blocks fade together on al[0], timed to the last block to start falling.
                [
                    shard_fade(keys(p, &[(0.0, 0.0), (0.15, 0.0), (0.6, 1.0)])),
                    0.5 * (1.0 - keys(p, &[(0.0, 0.0), (0.4, 0.0), (0.75, 1.0)])),
                    if (0.0..0.85).contains(&w) { 1.0 } else { 0.0 },
                    if w > 0.75 { 1.0 - (w - 0.75) / 0.25 } else { 0.0 },
                ]
            }
            Fx::Charm { .. } => [if p < 0.55 { 1.0 } else { 0.0 }, if p >= 0.55 { 1.0 - (p - 0.55) / 0.45 } else { 0.0 }, 0.0, 0.0],
            Fx::Pin => [1.0 - keys(p, &[(0.0, 0.0), (0.6, 0.0), (0.75, 1.0)]), after(0.35), 0.0, 0.0],
            Fx::Fairy { .. } | Fx::Twirl { .. } => [env(p), 0.0, 0.0, 0.0],
            Fx::Shoot { .. } => [1.0 - keys(p, &[(0.0, 0.0), (0.75, 0.0), (1.0, 1.0)]), seed_fade(p), 0.0, 0.0],
        }
    }
}

/// Fade in fast, hold, fade out: the default envelope.
fn env(p: f32) -> f32 {
    keys(p, &[(0.0, 0.0), (0.08, 1.0), (0.65, 1.0), (1.0, 0.0)])
}
/// The seed trail's own fade: it holds, then thins to nothing by the end.
fn seed_fade(p: f32) -> f32 {
    1.0 - keys(p, &[(0.0, 0.0), (0.85, 0.0), (1.0, 1.0)])
}
/// A shard holds, then fades out over the back of its flight.
fn shard_fade(p: f32) -> f32 {
    1.0 - keys(p, &[(0.0, 0.0), (0.6, 0.0), (1.0, 1.0)])
}
fn out(p: f32) -> f32 {
    1.0 - (1.0 - p.clamp(0.0, 1.0)).powi(3)
}

impl Jewels {
    /// `n` star sparkles thrown out from `c` to radius `r`, falling a little, drawn at alpha `a`.
    #[allow(clippy::too_many_arguments)]
    fn sparks(&self, c: Vec2, r: f32, n: u32, p: f32, a: f32, seed: u32, col: Color) {
        for i in 0..n {
            let ang = (i as f32 + hash(seed, i) * 0.8) * TAU / n as f32;
            let d = r * (0.55 + 0.45 * hash(seed, i + 50)) * out(p);
            let q = c + Vec2::from_angle(ang) * d + vec2(0.0, r * 0.35 * p * p);
            let s = r * 0.22 * (1.0 - p) * (0.7 + 0.6 * hash(seed, i + 90));
            self.glow(q, s * 1.8, rgba(col, 0.6 * a));
            sparkle(q, s, p * 220.0 + i as f32 * 40.0, rgba(WHITE, a));
        }
    }

    /// A small hexagonal-ish shard tumbling along `vel` (units of h) under gravity, at alpha `a`.
    #[allow(clippy::too_many_arguments)]
    fn shard(c: Vec2, h: f32, vel: Vec2, p: f32, a: f32, size: f32, col: Color, spin: f32) {
        let q = c + vel * h * p + vec2(0.0, 2.2 * h * p * p);
        let pts = ellipse(q, size * h, size * h * 0.6, spin + p * 6.0, 5);
        fan(q, &pts, rgba(ART_OUTLINE, a));
        fan(q, &ellipse(q, size * h * 0.8, size * h * 0.45, spin + p * 6.0, 5), rgba(col, a));
    }

    /// A sliver of light `len` long tumbling along `vel` (units of h) under gravity, at alpha `a`.
    #[allow(clippy::too_many_arguments)]
    fn sliver(c: Vec2, h: f32, vel: Vec2, p: f32, a: f32, len: f32, col: Color, spin: f32) {
        let q = c + vel * h * p + vec2(0.0, 2.2 * h * p * p);
        let d = Vec2::from_angle(spin + p * 6.0) * len * h * 0.5;
        light_path(&[q - d, q + d], h * 0.035, rgba(col, a), rgba(WHITE, a));
    }

    /// Draw `fx` at cell centre `c` (half-cell `h`), `p` = 0..1 through it.
    pub fn effect(&self, fx: Fx, c: Vec2, h: f32, p: f32, seed: u32) {
        let p = p.clamp(0.0, 1.0);
        let al = fx.alphas(p);
        match fx {
            Fx::Cloud { left } => {
                // puffs balloon out and thin away; a break adds star sparkles
                let n = if left == 0 { 7 } else { 4 };
                for i in 0..n {
                    let a = i as f32 * TAU / n as f32 + hash(seed, i) * 0.6;
                    let q = c + Vec2::from_angle(a) * h * (0.2 + 0.7 * out(p));
                    let r = h * (0.32 + 0.25 * p) * if left == 0 { 1.0 } else { 0.7 };
                    draw_circle(q.x, q.y, r, rgba(CLOUD, al[0]));
                }
                if left == 0 {
                    self.glow(c, h * 1.6 * out(p), rgba(WHITE, al[1]));
                    self.sparks(c, h * 1.3, 8, p, al[2], seed, LIGHT[4]);
                } else {
                    self.sparks(c, h * 0.9, 3, p, al[2], seed, CLOUD);
                }
            }
            Fx::Frost { left } => {
                // a crack runs down each corner feather; on the last layer the feathers shatter into rime slivers
                let crack = keys(p, &[(0.0, 0.0), (0.25, 1.0)]);
                let len = 0.55 * h;
                for (k, (sx, sy)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
                    let corner = c + vec2(sx, sy) * 0.98 * h;
                    let d = -vec2(sx, sy).normalize();
                    let k = k as u32;
                    if left == 0 {
                        light_path(&[corner, corner + d * len], h * 0.04, rgba(ICE, 0.9 * al[0]), rgba(WHITE, al[0]));
                        let q = keys(p, &[(0.0, 0.0), (0.3, 0.0), (1.0, 1.0)]);
                        for i in 0..3u32 {
                            let at = corner + d * len * (0.2 + 0.3 * i as f32);
                            let vel = (-d + d.perp() * (hash(seed, k * 3 + i) - 0.5) * 1.6) * 1.2;
                            Self::sliver(at, h, vel, q, al[1], 0.24, ICE, hash(seed, k * 3 + i + 40) * TAU);
                        }
                    }
                    let pts: Vec<Vec2> = (0..=4u32).map(|i| {
                        let f = i as f32 / 4.0 * crack;
                        let jag = if i % 4 == 0 { 0.0 } else { hash(seed, k * 5 + i) - 0.5 };
                        corner + d * len * (1.0 - f) + d.perp() * jag * 0.16 * h
                    }).collect();
                    polyline(&pts, h * 0.035, rgba(WHITE, al[0]));
                }
                if left == 0 {
                    self.sparks(c, h * 1.1, 6, p, al[3], seed, ICE);
                } else {
                    self.glow(c, h, rgba(ICE, al[2]));
                }
            }
            Fx::Seed { to } => {
                // the awake seed pops where it was collected, then a gold star arcs up to the goal with a trail
                if al[3] > 0.01 {
                    self.star_seed(c, h * 0.9 * al[3], 1.0, p, seed);
                }
                self.sparks(c, h * 1.0, 6, (p * 2.5).min(1.0), al[0], seed, SPARK_GOLD);
                let f = keys(p, &[(0.0, 0.0), (0.15, 0.0), (1.0, 1.0)]);
                let fade = al[1];
                let bend = vec2(-(to.y - c.y), to.x - c.x).normalize_or_zero() * c.distance(to) * 0.25;
                let at = |f: f32| c.lerp(to, f) + bend * 4.0 * f * (1.0 - f);
                for k in 0..6 {
                    let tf = (f - k as f32 * 0.035).max(0.0);
                    let q = at(tf);
                    sparkle(q, h * 0.18 * (1.0 - k as f32 / 6.0), p * 300.0, rgba(SPARK_GOLD, (1.0 - k as f32 / 6.0) * (1.0 - f * 0.3) * fade));
                }
                if al[2] > 0.0 {
                    let q = at(f);
                    self.glow(q, h * 0.9, rgba(SPARK_GOLD, 0.7));
                    sparkle(q, h * 0.4, p * 200.0, WHITE);
                }
            }
            Fx::Ribbon => {
                // the padlock springs open and drops; the chain's links scatter outward and fade
                let a = al[0];
                let (col, core) = (rgba(HEX, a), rgba(HEX_CORE, a));
                for i in 0..14u32 {
                    let ang = i as f32 * TAU / 14.0 + PI / 2.0;
                    let q = c + Vec2::from_angle(ang) * (0.84 + 0.9 * out(p) * (0.5 + 0.5 * hash(seed, i))) * h + vec2(0.0, 1.2 * h * p * p);
                    let along = ang + PI / 2.0 + p * 5.0 * (hash(seed, i + 20) - 0.5);
                    if i % 2 == 0 {
                        light_path(&closed(ellipse(q, 0.2 * h, 0.1 * h, along, 16)), h * 0.04, col, core);
                    } else {
                        let d = Vec2::from_angle(along) * 0.17 * h;
                        light_path(&[q - d, q + d], h * 0.06, col, core);
                    }
                }
                let lock = c + vec2(0.0, 0.84 * h + 1.0 * h * p * p);
                let open = out(keys(p, &[(0.0, 0.0), (0.2, 1.0)]));
                let hinge = lock + vec2(0.13, -0.12) * h;
                let shackle: Vec<Vec2> = (0..=10).map(|k| {
                    let v = lock - vec2(0.0, 0.12 * h + 0.1 * h * open) + Vec2::from_angle(PI + PI * k as f32 / 10.0) * 0.13 * h;
                    hinge + Vec2::from_angle(-1.1 * open).rotate(v - hinge)
                }).collect();
                light_path(&shackle, h * 0.04, col, core);
                let body = [vec2(-0.21, -0.12), vec2(0.21, -0.12), vec2(0.21, 0.2), vec2(-0.21, 0.2)].map(|v| lock + v * h);
                light_path(&closed(body.to_vec()), h * 0.035, col, core);
                self.crest(lock + vec2(0.0, 0.04) * h, 0.24 * h, a);
                self.glow(lock, h * 0.9 * out(p), rgba(HEX, al[1]));
                self.sparks(lock, h * 0.9, 5, p, al[2], seed, HEX);
            }
            Fx::Glug { ci } => {
                // a ripple ring and a bubble rising inside the jar
                let r = h * (0.3 + 0.5 * out(p));
                draw_circle_lines(c.x, c.y + 0.16 * h, r, h * 0.06, rgba(GEMS[ci], al[0]));
                let b = c + vec2(0.1 * h * (p * 9.0).sin(), 0.4 * h - 0.9 * h * p);
                draw_circle(b.x, b.y, h * 0.1 * (1.0 - p * 0.5), rgba(LIGHT[ci], al[0]));
            }
            Fx::Jar { ci } => {
                // the rune lights fully and pops; a flash, slivers of glass, and mana sparkles in the jar's colour
                self.glow(c, h * 2.2 * out(p), rgba(GEMS[ci], al[0]));
                if al[3] > 0.01 {
                    let grow = out(p / 0.32);
                    self.draw(ci as u8, c + vec2(0.0, 0.16 * h), 0.4 * h * (1.0 + 0.35 * grow), p, seed, Pose { alpha: al[3], halo: 1.8, white: 0.3 * grow, idle: false, ..Default::default() });
                }
                for i in 0..7u32 {
                    let a = i as f32 * TAU / 7.0 + hash(seed, i);
                    Self::sliver(c, h, Vec2::from_angle(a) * 1.6, p, al[1], 0.22, GLASS, a);
                }
                self.sparks(c, h * 1.6, 12, p, al[2], seed, GEMS[ci]);
            }
            Fx::Stone => {
                // splits down the middle; the halves fall apart into rubble and sparkles
                let s = keys(p, &[(0.0, 0.0), (0.15, 0.0), (1.0, 1.0)]);
                let a = al[0];
                for sgn in [-1.0f32, 1.0] {
                    let q = c + vec2(sgn * 0.7 * h * s, 1.8 * h * s * s);
                    let half: Vec<Vec2> = ellipse(q, 0.75 * h, 0.7 * h, 0.0, 16)
                        .into_iter().filter(|v| (v.x - q.x) * sgn >= -0.01).collect();
                    let rot = |v: Vec2| q + Vec2::from_angle(sgn * s * 0.6).rotate(v - q);
                    let pts: Vec<Vec2> = half.iter().map(|&v| rot(v)).collect();
                    fan(rot(q), &pts, rgba(ART_OUTLINE, a));
                    let inner: Vec<Vec2> = pts.iter().map(|&v| rot(q) + (v - rot(q)) * 0.88).collect();
                    fan(rot(q), &inner, rgba(STONE, a));
                }
                for i in 0..5u32 {
                    Self::shard(c, h, vec2(hash(seed, i) * 2.0 - 1.0, -0.8 - hash(seed, i + 9)), p, al[1], 0.1, STONE, i as f32);
                }
                self.sparks(c, h * 1.2, 6, p, al[2], seed, HEX);
            }
            Fx::Bramble => {
                // snip: a silver flash, then leaves spin off and drift down
                let x = al[0];
                for d in [vec2(1.0, 1.0), vec2(1.0, -1.0)] {
                    let (a, b) = (c - d * 0.5 * h, c + d * 0.5 * h);
                    draw_line(a.x, a.y, b.x, b.y, h * 0.08, rgba(METAL, x));
                }
                // leaf and thorn bits in plum, edged in orchid light
                let (col, core) = (rgba(HEX, al[1]), rgba(HEX_CORE, al[1]));
                for i in 0..6u32 {
                    let a = i as f32 * TAU / 6.0 + hash(seed, i);
                    let q = c + Vec2::from_angle(a) * h * 1.1 * out(p) + vec2((p * 8.0 + i as f32).sin() * 0.2 * h, 1.2 * h * p * p);
                    if i % 2 == 0 {
                        let leaf = ellipse(q, 0.2 * h, 0.09 * h, a + p * 8.0, 12);
                        fan(q, &leaf, rgba(PLUM, al[1]));
                        light_path(&closed(leaf), h * 0.025, col, core);
                    } else {
                        let d = Vec2::from_angle(a + p * 8.0);
                        let tip = q + d * 0.17 * h;
                        draw_triangle(q - d.perp() * 0.07 * h, q + d.perp() * 0.07 * h, tip, rgba(PLUM, al[1]));
                        light_path(&[q, tip], h * 0.02, col, core);
                        sparkle(tip, h * 0.12, 45.0, core);
                    }
                }
            }
            Fx::Grow { to } => {
                // a thorny vine whips from the bramble into the next cell and sprouts there
                let f = out(keys(p, &[(0.0, 0.0), (0.6, 1.0)]));
                let a = al[0];
                let side = (to - c).perp().normalize_or_zero() * 0.25 * h;
                let pts: Vec<Vec2> = (0..=12).map(|k| {
                    let s = k as f32 / 12.0 * f;
                    c.lerp(to, s) + side * (s * PI * 2.0).sin()
                }).collect();
                // like Jewels::bramble: a plum vine lit along its back, thorns tipped with a star
                polyline(&pts, h * 0.15, rgba(PLUM, a));
                light_path(&pts, h * 0.04, rgba(HEX, 0.9 * a), rgba(HEX_CORE, a));
                for k in (2..pts.len()).step_by(3) {
                    let q = pts[k];
                    let d = (to - c).normalize_or_zero();
                    let tip = q + side.normalize_or_zero() * 0.17 * h;
                    draw_triangle(q - d * 0.07 * h, q + d * 0.07 * h, tip, rgba(PLUM, a));
                    sparkle(tip, h * 0.12, 45.0, rgba(HEX_CORE, 0.9 * a));
                }
                if p > 0.55 {
                    self.sparks(to, h * 0.9, 5, (p - 0.55) / 0.45, al[1], seed, HEX);
                }
            }
            Fx::Tower { dir } => self.tower_fall(c, h, p, seed, dir),
            Fx::Charm { k, from } => {
                // the charm streaks from its garland slot to its cell and flashes as it lands
                let col = [GEMS[4], GEMS[0], GEMS[5]][k.min(2)];
                let f = keys(p, &[(0.0, 0.0), (0.55, 1.0)]);
                let head = from.lerp(c, f * f);
                let dir = (c - from).normalize_or_zero();
                if al[0] > 0.0 {
                    for (w, a) in [(0.5, 0.25), (0.25, 0.6)] {
                        let d = vec2(-dir.y, dir.x) * w * h;
                        draw_triangle(head + d, head - d, head - dir * 2.5 * h * f, rgba(col, a));
                    }
                    self.glow(head, h * 0.9, rgba(col, 0.8));
                    sparkle(head, h * 0.45, p * 400.0, WHITE);
                } else {
                    let q = (p - 0.55) / 0.45;
                    self.glow(c, h * 2.0 * out(q), rgba(col, 0.8 * al[1]));
                    draw_circle_lines(c.x, c.y, h * 1.2 * out(q), h * 0.08, rgba(WHITE, al[1]));
                    self.sparks(c, h * 1.3, 8, q, al[1], seed, col);
                }
            }
            Fx::Pin => {
                // the moon pin dips into the cell, then a ✨ pop
                let f = keys(p, &[(0.0, 0.0), (0.35, 1.0), (0.5, 1.0), (0.7, 0.0)]);
                let head = c + vec2(-1.2, -1.2) * h * (1.0 - f) + vec2(-0.5, -0.5) * h;
                let tip = head + vec2(0.7, 0.7) * h;
                let a = al[0];
                draw_line(head.x, head.y, tip.x, tip.y, h * 0.09, rgba(METAL, a));
                draw_circle(head.x, head.y, h * 0.26, rgba(ART_OUTLINE, a));
                draw_circle(head.x, head.y, h * 0.22, rgba(Color::new(1.0, 0.95, 0.75, 1.0), a));
                if p > 0.35 {
                    let q = (p - 0.35) / 0.65;
                    self.glow(c, h * 1.6 * out(q), rgba(SPARK_GOLD, 0.7 * (1.0 - q)));
                    sparkle(c, h * 0.9 * env(q), q * 90.0, rgba(WHITE, 1.0 - q));
                    self.sparks(c, h * 1.2, 6, q, al[1], seed, SPARK_GOLD);
                }
            }
            Fx::Fairy { other } => {
                // two fairy lights twirl round the pair while the pieces trade places
                let mid = (c + other) / 2.0;
                let r = c.distance(other) / 2.0 + 0.3 * h;
                let a = al[0];
                for (i, col) in [GEMS[0], GEMS[4]].into_iter().enumerate() {
                    for k in 0..6 {
                        let th = p * TAU * 1.5 - k as f32 * 0.18 + i as f32 * PI;
                        let q = mid + vec2(th.cos() * r, th.sin() * r * 0.6);
                        let fade = a * (1.0 - k as f32 / 6.0);
                        if k == 0 {
                            self.glow(q, h * 0.6, rgba(col, 0.8 * a));
                            for sgn in [-1.0f32, 1.0] {
                                let w = ellipse(q + vec2(sgn * 0.12 * h, -0.08 * h), 0.14 * h, 0.07 * h, sgn * (-0.6 - 0.3 * (p * 40.0).sin()), 10);
                                fan(q, &w, rgba(Color::new(0.85, 0.95, 1.0, 1.0), 0.9 * a));
                            }
                        }
                        sparkle(q, h * 0.16 * (1.0 - k as f32 / 7.0), p * 300.0, rgba(WHITE, fade));
                    }
                }
            }
            Fx::Shoot { x0, x1 } => {
                // the star streaks along the row, dropping sparkles that fall behind it
                let f = out(keys(p, &[(0.0, 0.0), (0.7, 1.0)]));
                let head = vec2(x0 + (x1 - x0) * f, c.y);
                let fade = al[0];
                let tail = vec2((head.x - 4.0 * h).max(x0), c.y);
                for (w, col) in [(0.9, Color::new(1.0, 0.6, 0.8, 0.3)), (0.5, Color::new(1.0, 0.85, 0.6, 0.6)), (0.18, WHITE)] {
                    draw_triangle(head + vec2(0.0, w * h * 0.5), head - vec2(0.0, w * h * 0.5), tail, rgba(col, fade));
                }
                self.glow(head, h * 1.4, rgba(SPARK_GOLD, 0.8 * fade));
                sparkle(head, h * 0.6, p * 500.0, rgba(WHITE, fade));
                for i in 0..10u32 {
                    let born = i as f32 / 10.0 * 0.7;
                    if p < born {
                        continue;
                    }
                    let age = ((p - born) / 0.4).min(1.0);
                    let q = vec2(x0 + (x1 - x0) * out(keys(born, &[(0.0, 0.0), (0.7, 1.0)])), c.y + h * 0.9 * age * age + (hash(seed, i) - 0.5) * 0.5 * h);
                    sparkle(q, h * 0.2 * (1.0 - age), age * 200.0, rgba(SPARK_GOLD, (1.0 - age) * al[1])); // the last-dropped sparkles would still show at the end
                }
            }
            Fx::Twirl { board } => {
                // stirred tea: spiral arms sweep round the board, then sparkles settle
                let ctr = board.center();
                let rmax = board.w.min(board.h) * 0.5;
                let a = al[0];
                for arm in 0..3 {
                    let pts: Vec<Vec2> = (0..=30).map(|k| {
                        let s = k as f32 / 30.0;
                        let th = arm as f32 * TAU / 3.0 + s * 3.5 + p * TAU * 1.4;
                        ctr + Vec2::from_angle(th) * rmax * s
                    }).collect();
                    polyline(&pts, h * 0.5, rgba(TEA, 0.22 * a));
                    polyline(&pts, h * 0.14, rgba(Color::new(1.0, 0.9, 0.8, 1.0), 0.6 * a));
                }
                self.glow(ctr, rmax * 0.5, rgba(TEA, 0.25 * a));
                for i in 0..14u32 {
                    let th = hash(seed, i) * TAU + p * TAU;
                    let q = ctr + Vec2::from_angle(th) * rmax * (0.15 + 0.8 * hash(seed, i + 30));
                    sparkle(q, h * 0.22 * a, p * 300.0, rgba(WHITE, a));
                }
            }
        }
    }

    /// The tower crumbles (blocks tumble, dust billows), then a chibi invader wizard hops out and
    /// runs off with a poof. shortcut: the wizard is a code-drawn stand-in until the anime design
    /// from design/level-art.md "Character" exists; swap in its sprites then.
    fn tower_fall(&self, c: Vec2, h: f32, p: f32, seed: u32, dir: f32) {
        let fall = keys(p, &[(0.0, 0.0), (0.45, 1.0)]);
        let al = Fx::Tower { dir }.alphas(p);
        for i in 0..10u32 {
            let x = (hash(seed, i) - 0.5) * 1.6;
            let y0 = -0.5 + 2.2 * hash(seed, i + 20);
            let q = keys(p, &[(0.0, 0.0), (0.05 * (i % 4) as f32, 0.0), (0.6, 1.0)]);
            Self::shard(c + vec2(x, y0) * h, h, vec2(x * 1.5, -0.6 - hash(seed, i + 40)), q, al[0], 0.22, Color::new(0.42, 0.38, 0.55, 1.0), i as f32);
        }
        for i in 0..6u32 {
            let q = c + vec2((i as f32 - 2.5) * 0.45 * h, 1.6 * h - 0.6 * h * fall);
            draw_circle(q.x, q.y, h * (0.4 + 0.5 * fall), rgba(CLOUD, al[1]));
        }
        if p < 0.4 {
            return;
        }
        // the wizard: pops up, startled, then scurries off (towards the board's middle) and vanishes in a poof
        let w = (p - 0.4) / 0.6;
        let hop = keys(w, &[(0.0, 0.0), (0.2, 1.0), (0.3, 0.8)]);
        let run = keys(w, &[(0.0, 0.0), (0.3, 0.0), (0.85, 1.0)]);
        let pos = c + vec2(dir * run * 4.0 * h, 0.8 * h - 1.4 * h * hop - (run * 30.0).sin().abs() * 0.2 * h * (run > 0.0) as u8 as f32);
        if al[2] > 0.0 {
            let s = h * 0.55;
            let robe = [pos + vec2(0.0, -0.6) * s, pos + vec2(0.75, 0.9) * s, pos + vec2(-0.75, 0.9) * s];
            draw_triangle(robe[0] + vec2(0.0, -0.08 * s), robe[1] + vec2(0.1, 0.06) * s, robe[2] + vec2(-0.1, 0.06) * s, ART_OUTLINE);
            draw_triangle(robe[0], robe[1], robe[2], Color::new(0.35, 0.2, 0.5, 1.0));
            let face = pos + vec2(0.0, -0.55) * s;
            draw_circle(face.x, face.y, 0.48 * s, ART_OUTLINE);
            draw_circle(face.x, face.y, 0.42 * s, Color::new(1.0, 0.88, 0.8, 1.0));
            for sgn in [-1.0f32, 1.0] {
                draw_circle(face.x + sgn * 0.16 * s, face.y, 0.07 * s, ART_OUTLINE); // wide startled eyes
            }
            draw_circle_lines(face.x, face.y + 0.2 * s, 0.07 * s, 0.03 * s, ART_OUTLINE);
            let brim = face + vec2(0.0, -0.3) * s;
            let hat = [brim + vec2(-0.6, 0.0) * s, brim + vec2(0.6, 0.0) * s, brim + vec2(-0.45, -1.1) * s];
            draw_triangle(hat[0] + vec2(-0.08, 0.05) * s, hat[1] + vec2(0.08, 0.05) * s, hat[2] + vec2(0.0, -0.1) * s, ART_OUTLINE);
            draw_triangle(hat[0], hat[1], hat[2], HEX_PLUM);
            draw_circle(hat[2].x, hat[2].y, 0.1 * s, HEX);
            for k in 0..3 {
                let q = pos + vec2(-dir * (0.9 + 0.4 * k as f32), 0.6) * s; // dust kicked up as they run
                draw_circle(q.x, q.y, 0.15 * s * run * (1.0 - k as f32 / 3.0), rgba(CLOUD, 0.6));
            }
        }
        if w > 0.75 {
            let q = (w - 0.75) / 0.25;
            for i in 0..6 {
                let o = pos + Vec2::from_angle(i as f32 * TAU / 6.0) * h * 0.6 * out(q);
                draw_circle(o.x, o.y, h * 0.35 * (1.0 - q * 0.5), rgba(lerp(CLOUD, WHITE, 0.4), 0.8 * al[3]));
            }
            self.sparks(pos, h * 1.2, 6, q, al[3], seed, HEX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> [Fx; 17] {
        [
            Fx::Cloud { left: 0 }, Fx::Cloud { left: 2 }, Fx::Frost { left: 0 }, Fx::Frost { left: 1 },
            Fx::Seed { to: Vec2::ZERO }, Fx::Ribbon, Fx::Glug { ci: 0 }, Fx::Jar { ci: 5 }, Fx::Stone, Fx::Bramble,
            Fx::Grow { to: Vec2::ONE }, Fx::Tower { dir: 1.0 }, Fx::Charm { k: 2, from: Vec2::ZERO }, Fx::Pin, Fx::Fairy { other: Vec2::ONE },
            Fx::Shoot { x0: 0.0, x1: 1.0 }, Fx::Twirl { board: Rect::new(0.0, 0.0, 1.0, 1.0) },
        ]
    }

    #[test]
    fn every_effect_is_gone_at_the_end() {
        for fx in all() {
            assert!(fx.alphas(1.0).iter().all(|&a| a <= 0.01), "{fx:?} still shows at p=1: {:?}", fx.alphas(1.0));
        }
    }

    #[test]
    fn every_effect_has_a_positive_duration() {
        assert!(all().iter().all(|f| f.secs() > 0.0 && f.secs() <= 2.5));
    }
}
