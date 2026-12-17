//! One-shot visual effects for board elements breaking and satchel items being used
//! (design/level-art.md, "Break / motion" and "Use effect"). Each effect is a pure function of its
//! progress `p` (0..1 over `Fx::secs()`), so play can fire one from a cascade `Step` and just draw
//! it every frame until done. Sizes are in `h`, half a board cell, like blockers.rs.
use crate::blockers::{arc, closed, ellipse, fan, lerp, light_path, polyline, rgba, HEX, HEX_CORE, ICE, VINE};
use crate::jewel::{draw_circle, draw_circle_lines, hash, keys, silver_ring, sparkle, Jewels, Pose, GEMS, LIGHT, METAL};
use crate::stage::draw_triangle;
use crate::ui::text::{text_mid, Style};
use coven_core::Power;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const CLOUD: Color = Color::new(0.74, 0.70, 0.90, 1.0);
/// The star dust a cloud dissolves into (its burst and its goal dust alike).
pub(crate) const CLOUD_DUST: Color = Color::new(0.844, 0.82, 0.94, 1.0); // CLOUD 40% of the way to white
const HEX_PLUM: Color = Color::new(0.38, 0.14, 0.46, 1.0);
const GLASS: Color = Color::new(0.86, 0.9, 1.0, 0.9);
const SPARK_GOLD: Color = Color::new(1.0, 0.9, 0.55, 1.0);
const TEA: Color = Color::new(1.0, 0.72, 0.45, 1.0);
const TEA_LEAF: Color = Color::new(0.8, 0.62, 0.3, 1.0);
/// Silhouette dark and orchid rim, as the tower wears them.
const DARK: Color = Color::new(0.12, 0.08, 0.22, 1.0);
const HAT: Color = Color::new(0.2, 0.1, 0.34, 1.0);
const ORCHID_RIM: Color = Color::new(0.85, 0.6, 1.0, 0.9);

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
    /// A spare spark (#869): a light thrown from `from` (screen px) at this cell, bursting in gold where it lands.
    /// `burst` > 0: the last spark carries that many spare moves past the cap, 1.6x big and labelled "+burst".
    Spark { from: Vec2, burst: u32 },
    /// Fairy swap between this cell and `other`.
    Fairy { other: Vec2 },
    /// Shooting star across a row from x `x0` to `x1`.
    Shoot { x0: f32, x1: f32 },
    /// Teacup twirl over the board rect.
    Twirl { board: Rect },
    /// A rose gem's little heart, rising off `at` while its motes fly to the colour that needs them (#1610).
    Heart { at: Vec2 },
}

impl Fx {
    pub fn secs(self) -> f32 {
        match self {
            Fx::Cloud { left: 0 } | Fx::Frost { left: 0 } | Fx::Stone | Fx::Jar { .. } => 0.8,
            Fx::Cloud { .. } | Fx::Frost { .. } | Fx::Glug { .. } | Fx::Pin | Fx::Spark { .. } => 0.45,
            Fx::Seed { .. } | Fx::Ribbon | Fx::Bramble | Fx::Grow { .. } | Fx::Charm { .. } | Fx::Fairy { .. } => 0.9,
            Fx::Shoot { .. } | Fx::Heart { .. } => 0.7,
            Fx::Twirl { .. } => 1.4,
            Fx::Tower { .. } => 1.6,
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
                let f = keys(p, &[(0.0, 0.0), (0.2, 0.0), (1.0, 1.0)]);
                // al[3]: the awake seed's size until its star pops off
                [if p > 0.12 { 1.0 - ((p - 0.12) / 0.4).min(1.0) } else { 0.0 }, seed_fade(p), if f > 0.0 && f < 1.0 { 1.0 } else { 0.0 }, keys(p, &[(0.0, 1.0), (0.2, 1.0), (0.32, 0.0)])]
            }
            Fx::Ribbon => [1.0 - keys(p, &[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)]), 0.7 * (1.0 - p), 1.0 - p, 0.0],
            Fx::Glug { .. } => [1.0 - p, 0.0, 0.0, 0.0],
            // al[3]: the rune, lit fully, then popped at 0.3
            Fx::Jar { .. } => [0.75 * (1.0 - p), shard_fade(p), 1.0 - p, 1.0 - keys(p, &[(0.0, 0.0), (0.25, 0.0), (0.32, 1.0)])],
            Fx::Stone => [1.0 - keys(p, &[(0.0, 0.0), (0.55, 0.0), (1.0, 1.0)]), shard_fade(p), 1.0 - p, 0.0],
            Fx::Bramble => [1.0 - keys(p, &[(0.0, 0.0), (0.5, 1.0)]), 1.0 - p, 0.0, 0.0],
            Fx::Grow { .. } => [1.0 - keys(p, &[(0.0, 0.0), (0.8, 0.0), (1.0, 1.0)]), after(0.55), 0.0, 0.0],
            // al[0]: rubble, al[1]: the break's flash, al[2]: the wizard shows, al[3]: his poof
            Fx::Tower { .. } => {
                let w = (p - 0.3) / 0.7;
                [
                    1.0 - keys(p, &[(0.0, 0.0), (0.9, 0.0), (1.0, 1.0)]),
                    keys(p, &[(0.0, 0.0), (0.22, 0.0), (0.3, 1.0), (0.5, 0.0)]),
                    if (0.0..0.85).contains(&w) { 1.0 } else { 0.0 },
                    if w > 0.75 { 1.0 - (w - 0.75) / 0.25 } else { 0.0 },
                ]
            }
            Fx::Charm { .. } => [if p < 0.55 { 1.0 } else { 0.0 }, if p >= 0.55 { 1.0 - (p - 0.55) / 0.45 } else { 0.0 }, 0.0, 0.0],
            Fx::Pin => [1.0 - keys(p, &[(0.0, 0.0), (0.6, 0.0), (0.75, 1.0)]), after(0.35), 0.0, 0.0],
            Fx::Spark { .. } => [1.0 - keys(p, &[(0.0, 0.0), (0.4, 0.0), (0.5, 1.0)]), after(0.35), 0.0, 0.0],
            Fx::Fairy { .. } | Fx::Twirl { .. } | Fx::Heart { .. } => [env(p), 0.0, 0.0, 0.0],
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
/// The jar's pop and the tower's boom, as fractions of the effect: the draw code and the fades below share them.
const JAR_POP: f32 = 0.3;
const TOWER_BOOM: f32 = 0.3;
// The fades the draw code computes itself, named so the end-of-effect test can check them at p=1.
fn glug_slosh(p: f32) -> f32 { keys(p, &[(0.0, 0.0), (0.3, 0.0), (0.45, 1.0), (1.0, 0.0)]) }
fn glug_pulse(p: f32) -> f32 { keys(p, &[(0.0, 0.0), (0.35, 0.0), (0.5, 1.0), (0.75, 0.0)]) }
fn jar_tail(p: f32) -> f32 { 1.0 - ((p - JAR_POP) / (1.0 - JAR_POP)).clamp(0.0, 1.0) }
fn stone_crest(p: f32) -> f32 { 1.0 - keys(p, &[(0.0, 0.0), (0.3, 0.0), (0.5, 1.0)]) }
fn charm_pendant(p: f32) -> f32 { 1.0 - keys(p, &[(0.0, 0.0), (0.58, 0.0), (0.7, 1.0)]) }
fn hat_fade(p: f32) -> f32 { 1.0 - keys(((p - TOWER_BOOM) / 0.5).clamp(0.0, 1.0), &[(0.0, 0.0), (0.7, 0.0), (1.0, 1.0)]) }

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

    /// A sliver of light `len` long tumbling along `vel` (units of h) under gravity, at alpha `a`.
    #[allow(clippy::too_many_arguments)]
    fn sliver(c: Vec2, h: f32, vel: Vec2, p: f32, a: f32, len: f32, col: Color, spin: f32) {
        let q = c + vel * h * p + vec2(0.0, 2.2 * h * p * p);
        let d = Vec2::from_angle(spin + p * 6.0) * len * h * 0.5;
        light_path(&[q - d, q + d], h * 0.035, rgba(col, a), rgba(WHITE, a));
        sparkle(q, len * h * 0.35, spin * 60.0 + p * 300.0, rgba(WHITE, a * (0.5 + 0.5 * (p * 40.0 + spin).sin())));
    }
    /// A chunk of dark rubble (a jittered pentagon) with an orchid rim, tumbling along `vel` (units of h)
    /// at progress `q`; as it fades it turns into a twinkle of the same light.
    #[allow(clippy::too_many_arguments)]
    fn chunk(&self, origin: Vec2, h: f32, vel: Vec2, q: f32, a: f32, size: (f32, f32), seed: u32, k: u32) {
        let at = origin + vel * h * q + vec2(0.0, 2.4 * h * q * q);
        let spin = (hash(seed, k + 70) - 0.5) * 5.0 * q;
        let pts: Vec<Vec2> = (0..5u32).map(|i| {
            let ang = i as f32 * TAU / 5.0 + spin;
            at + vec2(ang.cos() * size.0, ang.sin() * size.1) * h * (0.75 + 0.5 * hash(seed, k * 5 + i + 100))
        }).collect();
        fan(at, &pts, rgba(DARK, a));
        light_path(&closed(pts), h * 0.025, rgba(ORCHID_RIM, a), rgba(WHITE, 0.7 * a));
        let tw = (1.0 - a) * (1.0 - keys(q, &[(0.0, 0.0), (0.9, 0.0), (1.0, 1.0)]));
        if tw > 0.01 {
            self.glow(at, h * 0.3, rgba(HEX, 0.5 * tw));
            sparkle(at, h * 0.16, q * 200.0 + k as f32 * 40.0, rgba(WHITE, tw));
        }
    }

    /// Draw `fx` at cell centre `c` (half-cell `h`), `p` = 0..1 through it.
    pub fn effect(&self, fx: Fx, c: Vec2, h: f32, p: f32, seed: u32) {
        let p = p.clamp(0.0, 1.0);
        let al = fx.alphas(p);
        match fx {
            Fx::Cloud { left } => {
                // soft puffs drift apart and dissolve into star dust in the cloud's colour; a hit blinks
                // the cloud awake, a break gives a tiny yawn
                let dust = CLOUD_DUST;
                let n = if left == 0 { 7 } else { 4 };
                for i in 0..n {
                    let a = i as f32 * TAU / n as f32 + hash(seed, i) * 0.6;
                    let q = c + Vec2::from_angle(a) * h * (0.2 + 0.7 * out(p));
                    let r = h * (0.32 + 0.25 * p) * if left == 0 { 1.0 } else { 0.7 };
                    self.glow(q, r * 1.6, rgba(CLOUD, al[0]));
                    for k in 0..3u32 {
                        let ang = a + k as f32 * TAU / 3.0 + p * 2.0;
                        sparkle(q + Vec2::from_angle(ang) * r * 0.8, r * 0.3 * (1.0 - p), p * 200.0 + k as f32 * 30.0, rgba(WHITE, 0.9 * al[2]));
                    }
                }
                let fa = (1.0 - p * 1.6).max(0.0);
                let ink = rgba(Color::new(0.32, 0.24, 0.46, 1.0), fa);
                let face = c + vec2(0.0, 0.12 * h);
                let awake = if left == 0 { 0.0 } else { keys(p, &[(0.0, 0.0), (0.12, 1.0), (0.55, 1.0), (0.7, 0.0)]) };
                for side in [-1.0f32, 1.0] {
                    let e = face + vec2(side * 0.24 * h, 0.0);
                    if awake > 0.3 {
                        fan(e, &ellipse(e, 0.07 * h, 0.1 * h * awake, 0.0, 14), ink);
                        draw_circle(e.x - 0.02 * h, e.y - 0.03 * h, 0.025 * h, rgba(WHITE, fa));
                    } else {
                        polyline(&arc(e, 0.09 * h, 0.15 * PI, 0.85 * PI), h * 0.045, ink);
                    }
                }
                if left == 0 {
                    let yawn = keys(p, &[(0.0, 0.0), (0.18, 1.0), (0.45, 1.0), (0.65, 0.0)]);
                    let m = face + vec2(0.0, 0.22 * h);
                    fan(m, &ellipse(m, 0.08 * h, 0.13 * h * yawn + 0.02 * h, 0.0, 14), ink);
                    self.glow(c, h * 1.6 * out(p), rgba(WHITE, al[1]));
                    self.sparks(c, h * 1.3, 8, p, al[2], seed, dust);
                } else {
                    self.sparks(c, h * 0.9, 3, p, al[2], seed, dust);
                }
            }
            Fx::Frost { left } => {
                // a crack runs down each corner feather; on the last layer the feathers shatter into
                // ice-light slivers that spin out and twinkle off; deeper frost sheds its edge stars
                let crack = keys(p, &[(0.0, 0.0), (0.25, 1.0)]);
                let len = 0.55 * h;
                for (k, (sx, sy)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
                    let corner = c + vec2(sx, sy) * 0.98 * h;
                    let d = -vec2(sx, sy).normalize();
                    let k = k as u32;
                    if left == 0 {
                        light_path(&[corner, corner + d * len], h * 0.04, rgba(ICE, 0.9 * al[0]), rgba(WHITE, al[0]));
                        let q = keys(p, &[(0.0, 0.0), (0.3, 0.0), (1.0, 1.0)]);
                        for i in 0..4u32 {
                            let at = corner + d * len * (0.15 + 0.25 * i as f32);
                            let vel = (-d + d.perp() * (hash(seed, k * 4 + i) - 0.5) * 1.8) * 1.4;
                            Self::sliver(at, h, vel, q, al[1], 0.28, ICE, hash(seed, k * 4 + i + 40) * TAU);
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
                    // the edge stars let go first and twinkle away
                    let q = out(p * 1.6);
                    for (i, e) in [vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)].into_iter().enumerate() {
                        let at = c + e * h * (0.98 + 0.6 * q);
                        let tw = 0.6 + 0.4 * (p * 30.0 + i as f32).sin();
                        self.glow(at, h * 0.3, rgba(ICE, 0.7 * al[3] * tw));
                        sparkle(at, h * 0.2 * (1.0 - 0.5 * p), p * 150.0 + i as f32 * 20.0, rgba(WHITE, al[3] * tw));
                    }
                    self.glow(c, h, rgba(ICE, al[2]));
                }
            }
            Fx::Seed { to } => {
                // the awake seed gives a little hop, its star pops off and arcs to the goal chip, trailing leaves of light
                let hop = (p / 0.2).min(1.0);
                if al[3] > 0.01 {
                    self.star_seed(c - vec2(0.0, 0.45 * h * (hop * PI).sin()), h * 0.9 * al[3], 1.0, p * 0.9, seed, 1.0);
                }
                let f = keys(p, &[(0.0, 0.0), (0.2, 0.0), (1.0, 1.0)]);
                let ps = ((p - 0.12) / 0.4).clamp(0.0, 1.0);
                self.sparks(c, h * 1.0, 6, ps, al[0], seed, SPARK_GOLD);
                let fade = al[1];
                let bend = vec2(-(to.y - c.y), to.x - c.x).normalize_or_zero() * c.distance(to) * 0.25;
                let at = |f: f32| c.lerp(to, f) + bend * 4.0 * f * (1.0 - f);
                for k in 0..6 {
                    let tf = (f - k as f32 * 0.035).max(0.0);
                    let q = at(tf);
                    sparkle(q, h * 0.18 * (1.0 - k as f32 / 6.0), p * 300.0, rgba(SPARK_GOLD, (1.0 - k as f32 / 6.0) * (1.0 - f * 0.3) * fade));
                }
                for k in 1..=3u32 {
                    let tf = f - k as f32 * 0.07;
                    if tf <= 0.0 {
                        continue;
                    }
                    let (q, ahead) = (at(tf), at(tf + 0.02));
                    let ang = (ahead - q).to_angle() + k as f32 * 1.1 + p * 6.0;
                    let a = fade * (1.0 - k as f32 * 0.2);
                    light_path(&closed(ellipse(q, 0.16 * h, 0.07 * h, ang, 12)), h * 0.025, rgba(GEMS[3], a), rgba(LIGHT[3], a));
                }
                if al[2] > 0.0 {
                    let q = at(f);
                    self.glow(q, h * 0.9, rgba(SPARK_GOLD, 0.7));
                    sparkle(q, h * 0.4, p * 200.0, WHITE);
                }
            }
            Fx::Ribbon => {
                // the padlock springs open with a click-spark; the links scatter outward like beads of light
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
                    self.glow(q, h * 0.2, rgba(HEX, 0.6 * a));
                    draw_circle(q.x, q.y, h * 0.035, rgba(WHITE, a));
                }
                let spring = keys(p, &[(0.0, 0.0), (0.1, 0.0), (0.2, 1.0), (0.32, 0.0)]);
                let lock = c + vec2(0.0, 0.84 * h + 1.0 * h * p * p - 0.18 * h * spring);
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
                // the click: a quick white star where the shackle lets go
                if spring > 0.01 {
                    self.glow(hinge, h * 0.5, rgba(HEX, 0.7 * spring));
                    sparkle(hinge, h * 0.5 * spring, p * 300.0, rgba(WHITE, spring));
                }
                self.sparks(lock, h * 0.9, 5, p, al[2], seed, HEX);
            }
            Fx::Glug { ci } => {
                // a drop of light falls into the neck, the liquid sloshes, and the rune inside pulses once
                let bowl = c + vec2(0.0, 0.16 * h);
                let fall = keys(p, &[(0.0, 0.0), (0.35, 1.0)]);
                if p < 0.4 {
                    let q = vec2(c.x, c.y - 1.0 * h + 1.1 * h * fall * fall);
                    let a = 1.0 - keys(p, &[(0.0, 0.0), (0.3, 0.0), (0.4, 1.0)]);
                    self.glow(q, h * 0.4, rgba(LIGHT[ci], 0.8 * a));
                    light_path(&[q - vec2(0.0, 0.2 * h), q + vec2(0.0, 0.02 * h)], h * 0.07, rgba(GEMS[ci], a), rgba(WHITE, a));
                    draw_circle(q.x, q.y + 0.04 * h, h * 0.07, rgba(WHITE, a));
                }
                let slosh = glug_slosh(p);
                if slosh > 0.0 {
                    let sw = (p * 18.0).sin();
                    let rise = out(((p - 0.3) / 0.5).clamp(0.0, 1.0));
                    let lv = bowl + vec2(0.0, 0.1 * h);
                    let wave: Vec<Vec2> = (0..=12).map(|i| {
                        let u = i as f32 / 6.0 - 1.0;
                        lv + vec2(u * 0.5 * h, (u * 3.2 + sw * 2.0).sin() * 0.07 * h * slosh * (1.0 - u * u * 0.5))
                    }).collect();
                    light_path(&wave, h * 0.035, rgba(LIGHT[ci], slosh), rgba(WHITE, slosh));
                    light_path(&closed(ellipse(lv, (0.2 + 0.35 * rise) * h, 0.07 * h, 0.0, 20)), h * 0.025, rgba(LIGHT[ci], 0.6 * slosh), rgba(WHITE, 0.6 * slosh));
                }
                let pulse = glug_pulse(p);
                if pulse > 0.01 {
                    self.glow(bowl, h * 1.3, rgba(GEMS[ci], 0.5 * pulse));
                    self.draw(ci as u8, bowl, 0.4 * h * (1.0 + 0.2 * pulse), p, seed, Pose { alpha: pulse, halo: 1.6, white: 0.4 * pulse, idle: false, ..Default::default() });
                }
            }
            Fx::Jar { ci } => {
                // the rune lights fully inside the glass, then the glass pops into slivers and mana sparkles
                let pop = JAR_POP;
                let lit = keys(p, &[(0.0, 0.0), (pop, 1.0)]);
                if p < pop {
                    self.jar(c, h, ci, 6, p * 0.8 + 0.5, seed);
                    self.glow(c, h * 2.0 * lit, rgba(GEMS[ci], 0.7 * lit));
                    self.draw(ci as u8, c + vec2(0.0, 0.16 * h), 0.4 * h * (1.0 + 0.35 * lit), p, seed, Pose { alpha: lit, halo: 1.8, white: 0.5 * lit, idle: false, ..Default::default() });
                } else {
                    let q = (p - pop) / (1.0 - pop);
                    self.glow(c, h * 2.4 * out(q), rgba(GEMS[ci], 0.75 * jar_tail(p)));
                    self.glow(c, h * 1.2 * jar_tail(p), rgba(WHITE, 0.7 * jar_tail(p)));
                    for i in 0..7u32 {
                        let a = i as f32 * TAU / 7.0 + hash(seed, i);
                        Self::sliver(c, h, Vec2::from_angle(a) * 1.6, q, shard_fade(q), 0.22, GLASS, a);
                    }
                    self.sparks(c, h * 1.6, 12, q, 1.0 - q, seed, GEMS[ci]);
                }
            }
            Fx::Stone => {
                // the crest flares, cracks of light run out from it, then the stone splits into dark shards
                // with light pouring out between them
                const N: u32 = 6;
                let rim = Color::new(0.78, 0.72, 0.98, 1.0);
                let flare = keys(p, &[(0.0, 0.0), (0.12, 1.0), (0.3, 0.6)]);
                let crack = out(keys(p, &[(0.0, 0.0), (0.05, 0.0), (0.32, 1.0)]));
                let st = keys(p, &[(0.0, 0.0), (0.3, 0.0), (1.0, 1.0)]);
                let ps = ((p - 0.3) / 0.7).clamp(0.0, 1.0);
                let ang = |i: u32| (i % N) as f32 * 0.0 + i as f32 * TAU / N as f32 + 0.3 + (hash(seed, i % N) - 0.5) * 0.5;
                self.glow(c, h * (0.5 + 1.7 * out(st)), rgba(HEX, 0.6 * al[2] * (0.35 + 0.65 * flare.max(st))));
                let a = al[0];
                for i in 0..N {
                    let (a0, a1) = (ang(i), ang(i + 1));
                    let mid = Vec2::from_angle((a0 + a1) / 2.0);
                    let off = mid * 0.9 * h * out(st) + vec2(0.0, 1.8 * h * st * st);
                    let rot = (hash(seed, i + 20) - 0.5) * 1.6 * st;
                    let r = 0.8 * h * (0.9 + 0.1 * hash(seed, i));
                    let pivot = c + off + mid * 0.35 * h;
                    let rotp = |v: Vec2| pivot + Vec2::from_angle(rot).rotate(v - pivot);
                    let rimpts: Vec<Vec2> = (0..=4).map(|k| rotp(c + off + Vec2::from_angle(a0 + (a1 - a0) * k as f32 / 4.0) * r)).collect();
                    let mut poly = vec![rotp(c + off)];
                    poly.extend(rimpts.iter().copied());
                    fan(poly[0], &poly[1..], rgba(DARK, a));
                    light_path(&rimpts, h * 0.035, rgba(rim, a), rgba(WHITE, 0.8 * a));
                    // the cracks run along the shard's sides, orchid-lit
                    for e in [rimpts[0], rimpts[4]] {
                        light_path(&[poly[0], poly[0].lerp(e, crack)], h * 0.03, rgba(HEX, a), rgba(HEX_CORE, a));
                    }
                    if st > 0.0 {
                        let dir = Vec2::from_angle(a0);
                        light_path(&[c + dir * 0.3 * h, c + dir * (0.5 + 1.3 * out(st)) * h], h * 0.05, rgba(HEX, 0.9 * al[2]), rgba(WHITE, al[2]));
                    }
                }
                self.crest(c - vec2(0.03, 0.06) * h, 0.5 * h * (1.0 + 0.4 * flare), stone_crest(p));
                if st > 0.0 {
                    self.sparks(c, h * 1.3, 8, ps, al[2], seed, HEX);
                }
            }
            Fx::Bramble => {
                // snip: the crest bud fades out, and plum thorn bits and lit vine pieces fall away
                self.crest(c, 0.5 * h, al[0]);
                let flash = keys(p, &[(0.0, 0.0), (0.08, 1.0), (0.4, 0.0)]);
                self.glow(c, h * 1.3, rgba(HEX, 0.6 * flash));
                let (col, core) = (rgba(HEX, al[1]), rgba(HEX_CORE, al[1]));
                for i in 0..8u32 {
                    let a = i as f32 * TAU / 8.0 + hash(seed, i);
                    let q = c + Vec2::from_angle(a) * h * 1.1 * out(p) + vec2((p * 8.0 + i as f32).sin() * 0.2 * h, 1.2 * h * p * p);
                    let d = Vec2::from_angle(a + p * 8.0);
                    if i % 2 == 0 {
                        // a piece of vine: plum, lit along its back
                        let piece: Vec<Vec2> = (0..=4).map(|k| {
                            let s = k as f32 / 4.0 - 0.5;
                            q + d * s * 0.5 * h + d.perp() * (s * s * 4.0 - 0.5) * 0.08 * h
                        }).collect();
                        polyline(&piece, h * 0.08, rgba(VINE, al[1]));
                        light_path(&piece, h * 0.025, col, core);
                    } else {
                        let tip = q + d * 0.17 * h;
                        draw_triangle(q - d.perp() * 0.07 * h, q + d.perp() * 0.07 * h, tip, rgba(VINE, al[1]));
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
                polyline(&pts, h * 0.15, rgba(VINE, a));
                light_path(&pts, h * 0.04, rgba(HEX, 0.9 * a), rgba(HEX_CORE, a));
                for k in (2..pts.len()).step_by(3) {
                    let q = pts[k];
                    let d = (to - c).normalize_or_zero();
                    let tip = q + side.normalize_or_zero() * 0.17 * h;
                    draw_triangle(q - d * 0.07 * h, q + d * 0.07 * h, tip, rgba(VINE, a));
                    sparkle(tip, h * 0.12, 45.0, rgba(HEX_CORE, 0.9 * a));
                }
                if p > 0.55 {
                    let q = (p - 0.55) / 0.45;
                    let flash = keys(q, &[(0.0, 0.0), (0.2, 1.0), (0.7, 0.0)]);
                    self.glow(to, h * 1.1 * out(q), rgba(HEX, 0.7 * flash));
                    sparkle(to, h * 0.45 * flash, q * 120.0, rgba(HEX_CORE, flash));
                    self.sparks(to, h * 0.9, 5, q, al[1], seed, HEX);
                }
            }
            Fx::Tower { dir } => self.tower_fall(c, h, p, seed, dir),
            Fx::Charm { k, from } => {
                // the pendant drops onto the cell, swings once, its glyph flashes, and the power piece blooms out of it
                let k = k.min(2);
                let (col, gem, power) = [(GEMS[4], 4u8, Power::Row), (GEMS[0], 0, Power::Bomb), (GEMS[5], 5, Power::Star)][k];
                let pa = charm_pendant(p);
                if pa > 0.01 {
                    let drop = keys(p, &[(0.0, 0.0), (0.3, 1.0)]);
                    let s = keys(p, &[(0.0, 0.0), (0.28, 0.0), (0.62, 1.0)]);
                    let theta = 0.5 * (1.0 - s) * (s * TAU * 1.5).sin() * (s > 0.0) as u8 as f32;
                    let r = h * 0.6 * (0.6 + 0.4 * drop);
                    let hang = c + vec2(0.0, -0.1 * h);
                    let loop_at = hang.lerp(from, 1.0 - drop * drop) - vec2(0.0, r * 1.15);
                    let pc = loop_at + Vec2::from_angle(PI / 2.0 + theta) * r * 1.15;
                    if drop < 0.95 {
                        // a thread of light back to the garland slot it dropped from
                        light_path(&[loop_at, from], h * 0.03, rgba(col, 0.5 * pa * (1.0 - drop)), rgba(WHITE, 0.5 * pa * (1.0 - drop)));
                    }
                    let fl = keys(p, &[(0.0, 0.0), (0.45, 0.0), (0.55, 1.0), (0.72, 0.0)]);
                    self.glow(pc, r * 1.6, rgba(col, 0.45 * pa));
                    silver_ring(loop_at, r * 0.18, r * 0.07);
                    let ring: Vec<Vec2> = (0..=40).map(|i| pc + Vec2::from_angle(i as f32 * TAU / 40.0) * r).collect();
                    light_path(&ring, h * 0.07, rgba(col, pa), rgba(WHITE, pa));
                    for i in 0..4 {
                        let q = pc + Vec2::from_angle(PI / 4.0 + i as f32 * PI / 2.0) * r;
                        draw_circle(q.x, q.y, 0.07 * r, rgba(WHITE, pa));
                    }
                    let gl = h * 0.06;
                    match k {
                        0 => {
                            let (a, b) = (pc - vec2(0.6, 0.0) * r, pc + vec2(0.6, 0.0) * r);
                            light_path(&[a, b], gl * 1.3, rgba(col, pa), rgba(LIGHT[4], pa));
                            for e in [a, b] {
                                sparkle(e, 0.25 * r, p * 400.0, rgba(WHITE, pa));
                            }
                        }
                        1 => {
                            for i in 0..8 {
                                let a = p * 3.0 + i as f32 * TAU / 8.0;
                                let tip = pc + Vec2::from_angle(a) * r * if i % 2 == 0 { 0.65 } else { 0.45 };
                                light_path(&[pc, tip], gl * 0.8, rgba(col, pa), rgba(LIGHT[0], pa));
                            }
                        }
                        _ => {
                            for (i, &g) in GEMS.iter().enumerate() {
                                let q = pc + Vec2::from_angle(p * 6.0 + i as f32 * TAU / 6.0) * 0.55 * r;
                                self.glow(q, 0.22 * r, rgba(g, pa));
                                draw_circle(q.x, q.y, 0.06 * r, rgba(WHITE, pa));
                            }
                            sparkle(pc, 0.5 * r, p * 120.0, rgba(WHITE, pa));
                        }
                    }
                    if fl > 0.01 {
                        self.glow(pc, r * 2.0, rgba(WHITE, 0.8 * fl));
                        sparkle(pc, r * 1.1 * fl, 45.0, rgba(WHITE, fl));
                    }
                }
                if p > 0.55 {
                    let q = (p - 0.55) / 0.45;
                    self.glow(c, h * 2.0 * out(q), rgba(col, 0.6 * al[1]));
                    let ring: Vec<Vec2> = (0..=40).map(|i| c + Vec2::from_angle(i as f32 * TAU / 40.0) * h * 1.2 * out(q)).collect();
                    light_path(&ring, h * 0.06, rgba(col, al[1]), rgba(WHITE, al[1]));
                    let pose = Pose { alpha: al[1], scale: 0.45 + 0.55 * out(q), idle: false, ..Default::default() };
                    self.power(power, gem, c, h * 0.68, p, seed, pose);
                    if power != Power::Star {
                        self.draw(gem, c, h * 0.68, p, seed, pose);
                    }
                    self.sparks(c, h * 1.3, 8, q, al[1], seed, col);
                }
            }
            Fx::Pin => {
                // the crescent moon pin dips into the cell, then pops into gold light
                let f = keys(p, &[(0.0, 0.0), (0.35, 1.0), (0.5, 1.0), (0.7, 0.0)]);
                let head = c + vec2(-1.2, -1.2) * h * (1.0 - f) + vec2(-0.5, -0.5) * h;
                let tip = head + vec2(0.7, 0.7) * h;
                let a = al[0];
                light_path(&[head, tip], h * 0.06, rgba(METAL, a), rgba(WHITE, a));
                sparkle(tip, h * 0.12, 45.0, rgba(WHITE, a));
                self.glow(head, h * 0.6, rgba(SPARK_GOLD, 0.5 * a));
                let tilt = -0.75 * PI;
                light_path(&lune(head - vec2(0.1, 0.1) * h, 0.4 * h, tilt), h * 0.05, rgba(SPARK_GOLD, a), rgba(WHITE, a));
                if p > 0.35 {
                    let q = (p - 0.35) / 0.65;
                    self.glow(c, h * 1.8 * out(q), rgba(SPARK_GOLD, 0.8 * (1.0 - q)));
                    sparkle(c, h * 1.0 * env(q), q * 90.0, rgba(SPARK_GOLD, 1.0 - q));
                    sparkle(c, h * 0.5 * env(q), q * 90.0 + 45.0, rgba(WHITE, 1.0 - q));
                    self.sparks(c, h * 1.2, 6, q, al[1], seed, SPARK_GOLD);
                }
            }
            Fx::Spark { from, burst } => {
                // a comet of light flies in, then pops into gold where it lands
                let h = if burst > 0 { h * 1.6 } else { h };
                let f = out(keys(p, &[(0.0, 0.0), (0.4, 1.0)]));
                let head = from + (c - from) * f;
                let tail = from + (c - from) * (f - 0.3).max(0.0);
                light_path(&[tail, head], h * 0.06, rgba(SPARK_GOLD, al[0]), rgba(WHITE, al[0]));
                self.glow(head, h * 0.5, rgba(SPARK_GOLD, 0.6 * al[0]));
                if burst > 0 {
                    let pen = Style::BigNumber.px(h * 0.7).tint(rgba(WHITE, al[0]));
                    text_mid(pen, &format!("+{burst}"), head - vec2(0.0, h * 0.8), 0.5);
                }
                if p > 0.4 {
                    let q = (p - 0.4) / 0.6;
                    self.glow(c, h * 1.4 * out(q), rgba(SPARK_GOLD, 0.7 * (1.0 - q)));
                    sparkle(c, h * 0.9 * env(q), q * 90.0, rgba(WHITE, 1.0 - q));
                    self.sparks(c, h * 1.1, 6, q, al[1], seed, SPARK_GOLD);
                }
            }
            Fx::Fairy { other } => {
                // two fairies of light twirl round the pair while the pieces trade places
                let mid = (c + other) / 2.0;
                let r = c.distance(other) / 2.0 + 0.3 * h;
                let a = al[0];
                for (i, (col, wing)) in [(GEMS[0], LIGHT[0]), (GEMS[4], LIGHT[4])].into_iter().enumerate() {
                    for k in 0..6 {
                        let th = p * TAU * 1.5 - k as f32 * 0.18 + i as f32 * PI;
                        let q = mid + vec2(th.cos() * r, th.sin() * r * 0.6);
                        let fade = a * (1.0 - k as f32 / 6.0);
                        if k == 0 {
                            self.glow(q, h * 0.7, rgba(col, 0.8 * a));
                            let flap = 0.3 * (p * 40.0 + i as f32).sin();
                            for sgn in [-1.0f32, 1.0] {
                                let wc = q + vec2(sgn * 0.2 * h, -0.14 * h);
                                light_path(&closed(ellipse(wc, 0.24 * h, 0.13 * h, sgn * (-0.7 - flap), 14)), h * 0.03, rgba(wing, a), rgba(WHITE, a));
                            }
                            draw_circle(q.x, q.y, 0.1 * h, rgba(WHITE, a));
                        }
                        sparkle(q, h * 0.16 * (1.0 - k as f32 / 7.0), p * 300.0, rgba(lerp(col, WHITE, 0.6), fade));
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
                // stirred tea: ribbons of warm light swirl over the board, tea-leaf stars settle, two steam curls rise
                let ctr = board.center();
                let rmax = board.w.min(board.h) * 0.5;
                let a = al[0];
                self.glow(ctr, rmax * 0.6, rgba(TEA, 0.3 * a));
                for arm in 0..3 {
                    let pts: Vec<Vec2> = (0..=30).map(|k| {
                        let s = k as f32 / 30.0;
                        let th = arm as f32 * TAU / 3.0 + s * 3.5 + p * TAU * 1.4;
                        ctr + Vec2::from_angle(th) * rmax * s
                    }).collect();
                    light_path(&pts, h * 0.12, rgba(TEA, 0.9 * a), rgba(Color::new(1.0, 0.95, 0.85, 1.0), a));
                }
                for i in 0..14u32 {
                    let th = hash(seed, i) * TAU + p * TAU;
                    let q = ctr + Vec2::from_angle(th) * rmax * (0.15 + 0.8 * hash(seed, i + 30));
                    sparkle(q, h * 0.22 * a, p * 300.0, rgba(TEA_LEAF, a));
                    draw_circle(q.x, q.y, h * 0.03, rgba(WHITE, a));
                }
                for k in 0..2u32 {
                    let u = (p * 1.2 + k as f32 * 0.5).fract();
                    let e = keys(u, &[(0.0, 0.0), (0.2, 1.0), (0.7, 1.0), (1.0, 0.0)]) * a;
                    let base = ctr + vec2((k as f32 - 0.5) * 1.6 * h, 0.4 * h - u * 1.6 * h);
                    let curl: Vec<Vec2> = (0..=12).map(|i| base + vec2((i as f32 * 0.7 + p * 9.0 + k as f32 * 2.0).sin() * 0.2 * h, -0.17 * h * i as f32)).collect();
                    light_path(&curl, h * 0.06, rgba(WHITE, 0.6 * e), rgba(WHITE, e));
                }
            }
            Fx::Heart { at } => {
                let q = at - vec2(0.0, if crate::ui::motion::reduced() { 0.0 } else { 0.7 * h * out(p) }); // reduced motion: it fades in place
                self.glow(q, h * 0.6, rgba(LIGHT[coven_meta::garden::ROSE as usize], 0.5 * al[0]));
                text_mid(Style::Caption.px(0.7 * h).tint(rgba(Color::new(1.0, 0.86, 0.92, 1.0), al[0])), "\u{2661}", q, 0.5);
            }
        }
    }

    /// The tower's last cracks blaze, it crumbles into rubble of light, the hat pops off, and a chibi
    /// invader wizard hops out and runs off with a poof. shortcut: the wizard is a code-drawn stand-in
    /// until the anime design from design/level-art.md "Character" exists; swap in its sprites then.
    fn tower_fall(&self, c: Vec2, h: f32, p: f32, seed: u32, dir: f32) {
        let al = Fx::Tower { dir }.alphas(p);
        let (x0, x1, y0, y1) = (c.x - 0.62 * h, c.x + 0.62 * h, c.y - 0.55 * h, c.y + 1.75 * h);
        let warm = Color::new(1.0, 0.8, 0.5, 1.0);
        let boom = TOWER_BOOM;
        let blaze = keys(p, &[(0.0, 0.0), (boom - 0.02, 1.0)]);
        if p < boom {
            // the standing tower, its leak-lines blazing brighter and wider
            self.tower(c, h, 1, p * 1.6, seed);
            self.glow(c + vec2(0.0, 0.3 * h), h * (2.2 + 0.8 * blaze), rgba(HEX, 0.5 * blaze));
            for pts in [
                [vec2(x0 + 0.1 * h, y0 + 0.5 * h), vec2(x0 + 0.3 * h, y0 + 0.75 * h), vec2(x0 + 0.22 * h, y0 + 1.0 * h), vec2(x0 + 0.38 * h, y0 + 1.2 * h)].to_vec(),
                [vec2(x1 - 0.05 * h, y0 + 1.3 * h), vec2(x1 - 0.3 * h, y0 + 1.5 * h), vec2(x1 - 0.2 * h, y0 + 1.75 * h)].to_vec(),
                [vec2(c.x, y0), vec2(c.x + 0.1 * h, y0 + 0.4 * h), vec2(c.x - 0.05 * h, y0 + 0.7 * h), vec2(c.x + 0.12 * h, y0 + 0.95 * h)].to_vec(),
            ] {
                self.glow(pts[pts.len() / 2], h * (0.5 + 0.6 * blaze), rgba(warm, 0.6 * blaze));
                light_path(&pts, h * (0.04 + 0.06 * blaze), rgba(warm, blaze), rgba(WHITE, blaze));
            }
        }
        let st = ((p - boom) / (1.0 - boom)).clamp(0.0, 1.0);
        if al[1] > 0.01 {
            self.glow(c, h * 3.2 * out(st.max(0.2)), rgba(Color::new(1.0, 0.85, 1.0, 1.0), 0.9 * al[1]));
        }
        if p >= boom {
            // rubble: silhouette chunks with orchid rims fall (top first) and fade into sparkles
            for i in 0..16u32 {
                let (col, row) = (i % 4, i / 4);
                let origin = vec2(x0 + (col as f32 + 0.5) / 4.0 * (x1 - x0), y0 + (row as f32 + 0.5) / 4.0 * (y1 - y0));
                let delay = 0.04 * row as f32 + 0.04 * hash(seed, i);
                let q = ((st - delay) / 0.7).clamp(0.0, 1.0);
                let a = 1.0 - keys(q, &[(0.0, 0.0), (0.45, 0.0), (0.85, 1.0)]);
                let vel = vec2((origin.x - c.x) / h * 1.6 + (hash(seed, i + 20) - 0.5), -0.3 - 0.7 * hash(seed, i + 40));
                self.chunk(origin, h, vel, q, a * al[0], (0.18, 0.3), seed, i);
            }
            // the hat pops off, spins away, and dissolves
            let hq = ((p - boom) / 0.5).clamp(0.0, 1.0);
            let ha = hat_fade(p);
            let spin = -dir * hq * 5.0;
            let brim = vec2(c.x - dir * 1.1 * h * hq, y0 + 0.02 * h - 2.6 * h * hq + 3.2 * h * hq * hq);
            let rot = |v: Vec2| brim + Vec2::from_angle(spin).rotate(v) * h;
            let cone: Vec<Vec2> = [vec2(-0.55, 0.0), vec2(-0.27, -0.85), vec2(0.35, -1.25), vec2(0.15, -0.85), vec2(0.55, 0.0)].into_iter().map(rot).collect();
            fan(rot(vec2(0.0, -0.4)), &cone, rgba(HAT, ha));
            light_path(&cone, h * 0.035, rgba(ORCHID_RIM, ha), rgba(WHITE, 0.8 * ha));
            let brim_pts = ellipse(brim, 0.95 * h, 0.2 * h, spin * 0.5, 24);
            fan(brim, &brim_pts, rgba(HAT, ha));
            light_path(&closed(brim_pts), h * 0.035, rgba(ORCHID_RIM, ha), rgba(WHITE, 0.8 * ha));
            self.wizard_crest(rot(vec2(0.0, -0.2)), 0.32 * h, 0.9 * ha);
            if ha < 0.7 {
                self.sparks(brim, h * 1.0, 6, 1.0 - ha, 1.0 - hq * 0.5, seed + 5, HEX);
            }
            // the wizard: pops up, startled, then scurries off and vanishes in a poof
            let w = (p - boom) / (1.0 - boom);
            let hop = keys(w, &[(0.0, 0.0), (0.2, 1.0), (0.3, 0.8)]);
            let run = keys(w, &[(0.0, 0.0), (0.3, 0.0), (0.85, 1.0)]);
            let pos = c + vec2(dir * run * 4.0 * h, 0.8 * h - 1.4 * h * hop - (run * 30.0).sin().abs() * 0.2 * h * (run > 0.0) as u8 as f32);
            if al[2] > 0.0 {
                let s = h * 0.55;
                let robe = [pos + vec2(0.0, -0.6) * s, pos + vec2(0.75, 0.9) * s, pos + vec2(-0.75, 0.9) * s];
                self.glow(pos, s * 1.5, rgba(HEX, 0.3));
                draw_triangle(robe[0], robe[1], robe[2], HEX_PLUM);
                light_path(&closed(robe.to_vec()), s * 0.07, rgba(HEX, 0.9), rgba(HEX_CORE, 0.9));
                let face = pos + vec2(0.0, -0.55) * s;
                draw_circle(face.x, face.y, 0.42 * s, Color::new(1.0, 0.88, 0.8, 1.0));
                for sgn in [-1.0f32, 1.0] {
                    draw_circle(face.x + sgn * 0.16 * s, face.y, 0.07 * s, Color::new(0.32, 0.24, 0.46, 1.0)); // wide startled eyes
                }
                draw_circle_lines(face.x, face.y + 0.2 * s, 0.07 * s, 0.03 * s, Color::new(0.32, 0.24, 0.46, 1.0));
                let hb = face + vec2(0.0, -0.3) * s;
                let hat = [hb + vec2(-0.6, 0.0) * s, hb + vec2(0.6, 0.0) * s, hb + vec2(-0.45, -1.1) * s];
                draw_triangle(hat[0], hat[1], hat[2], HEX_PLUM);
                light_path(&closed(hat.to_vec()), s * 0.06, rgba(HEX, 0.9), rgba(HEX_CORE, 0.9));
                sparkle(hat[2], 0.3 * s, 45.0, WHITE);
                for k in 0..3 {
                    let q = pos + vec2(-dir * (0.9 + 0.4 * k as f32), 0.6) * s; // dust kicked up as they run
                    self.glow(q, 0.3 * s * run * (1.0 - k as f32 / 3.0), rgba(CLOUD, 0.6));
                }
            }
            if w > 0.75 {
                let q = (w - 0.75) / 0.25;
                for i in 0..6 {
                    let o = pos + Vec2::from_angle(i as f32 * TAU / 6.0) * h * 0.6 * out(q);
                    self.glow(o, h * 0.5 * (1.0 - q * 0.5), rgba(lerp(CLOUD, WHITE, 0.4), 0.8 * al[3]));
                }
                self.sparks(pos, h * 1.2, 6, q, al[3], seed, HEX);
            }
        }
    }
}

/// The crescent of the moon pin: the outer half circle, back along a squashed inner curve, tilted by `tilt`.
fn lune(head: Vec2, r: f32, tilt: f32) -> Vec<Vec2> {
    (0..=24).map(|i| (i as f32 / 24.0, 1.0))
        .chain((0..=24).map(|i| (1.0 - i as f32 / 24.0, 0.35)))
        .map(|(u, k)| {
            let a = PI / 2.0 + u * PI;
            head + Vec2::from_angle(tilt).rotate(vec2(a.cos() * k, a.sin())) * r
        }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> [Fx; 19] {
        [
            Fx::Cloud { left: 0 }, Fx::Cloud { left: 2 }, Fx::Frost { left: 0 }, Fx::Frost { left: 1 },
            Fx::Seed { to: Vec2::ZERO }, Fx::Ribbon, Fx::Glug { ci: 0 }, Fx::Jar { ci: 5 }, Fx::Stone, Fx::Bramble,
            Fx::Grow { to: Vec2::ONE }, Fx::Tower { dir: 1.0 }, Fx::Charm { k: 2, from: Vec2::ZERO }, Fx::Pin, Fx::Spark { from: Vec2::ZERO, burst: 3 }, Fx::Fairy { other: Vec2::ONE },
            Fx::Shoot { x0: 0.0, x1: 1.0 }, Fx::Twirl { board: Rect::new(0.0, 0.0, 1.0, 1.0) }, Fx::Heart { at: Vec2::ZERO },
        ]
    }

    #[test]
    fn every_effect_is_gone_at_the_end() {
        let _serial = crate::ui::local::serial();
        for fx in all() {
            assert!(fx.alphas(1.0).iter().all(|&a| a <= 0.01), "{fx:?} still shows at p=1: {:?}", fx.alphas(1.0));
        }
    }

    #[test]
    fn the_local_fades_are_gone_at_the_end() {
        let _serial = crate::ui::local::serial();
        for a in [glug_slosh(1.0), glug_pulse(1.0), jar_tail(1.0), stone_crest(1.0), charm_pendant(1.0), hat_fade(1.0)] {
            assert!(a <= 0.01, "a locally computed fade still shows at p=1: {a}");
        }
    }

    #[test]
    fn every_effect_has_a_positive_duration() {
        let _serial = crate::ui::local::serial();
        assert!(all().iter().all(|f| f.secs() > 0.0 && f.secs() <= 2.5));
    }
}
