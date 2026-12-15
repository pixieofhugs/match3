//! Her moon (#879): the player level drawn as a moon that waxes toward the next one. Lit from the right, the lit part
//! glows #fffbe8 → `LAMP` → lilac at the edge over a night disc with a faint rim, and a gold halo grows with the fill.
//! Warm gold and filling, so it never reads as the white crescent on Play or the Caves nooks.
use crate::stage::draw_mesh;
use crate::ui::theme::{fade, mix, LAMP, MOON_CORE, MOON_EDGE, MOON_NIGHT, MOON_RIM};
use macroquad::prelude::*;

/// Her moon about `c`, radius `r` px, `fill` from 0 (a new crescent) to 1 (full: the next moon).
pub fn draw(c: Vec2, r: f32, fill: f32) {
    let f = fill.clamp(0.0, 1.0);
    let halo = r * (1.4 + 0.6 * f);
    let a = 0.5 * (0.3 + 0.7 * f);
    fan(c, halo, &|p| fade(LAMP, a * (1.0 - p.distance(c) / halo)));
    fan(c, r, &|_| MOON_NIGHT);
    crate::ui::light::ring(c, r, (r * 0.055).max(1.0), fade(MOON_RIM, 0.35));
    // the lit part, row by row from pole to pole, between the terminator and the right limb
    let focus = c + vec2(-0.1, -0.2) * r;
    let glow = |p: Vec2| {
        let t = p.distance(focus) / (1.2 * r);
        if t < 0.55 { mix(MOON_CORE, LAMP, t / 0.55) } else { mix(LAMP, MOON_EDGE, ((t - 0.55) / 0.45).min(1.0)) }
    };
    const ROWS: usize = 24;
    const COLS: usize = 8;
    let mut vertices = Vec::with_capacity((ROWS + 1) * (COLS + 1));
    for j in 0..=ROWS {
        let y = -(std::f32::consts::PI * j as f32 / ROWS as f32).cos();
        let (x0, x1) = limbs(y, f);
        for i in 0..=COLS {
            let p = c + vec2(x0 + (x1 - x0) * i as f32 / COLS as f32, y) * r;
            vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, glow(p)));
        }
    }
    let at = |j: usize, i: usize| (j * (COLS + 1) + i) as u16;
    let indices = (0..ROWS).flat_map(|j| (0..COLS).flat_map(move |i| [at(j, i), at(j, i + 1), at(j + 1, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)])).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The lit span at height `y` (−1..1 of the radius), as x from the terminator to the right limb: the terminator is an
/// ellipse with rx = |1 − 2f|·r, on the right of centre before half and on the left after (`moon()` in moon-sketch.py).
fn limbs(y: f32, f: f32) -> (f32, f32) {
    let w = (1.0 - y * y).max(0.0).sqrt();
    ((1.0 - 2.0 * f) * w, w)
}

/// A filled disc as a triangle fan, each vertex coloured by `col`.
fn fan(c: Vec2, r: f32, col: &dyn Fn(Vec2) -> Color) {
    const N: usize = 40;
    let mut vertices = vec![Vertex::new(c.x, c.y, 0.0, 0.0, 0.0, col(c))];
    vertices.extend((0..N).map(|i| c + Vec2::from_angle(i as f32 * std::f32::consts::TAU / N as f32) * r).map(|p| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col(p))));
    let indices = (0..N as u16).flat_map(|i| [0, 1 + i, 1 + (i + 1) % N as u16]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

#[cfg(test)]
mod tests {
    use super::limbs;

    #[test]
    fn the_moon_waxes_from_the_right() {
        let _serial = crate::ui::local::serial();
        assert_eq!(limbs(0.0, 0.0), (1.0, 1.0), "new: nothing lit");
        assert_eq!(limbs(0.0, 0.5), (0.0, 1.0), "half: the right half");
        assert_eq!(limbs(0.0, 1.0), (-1.0, 1.0), "full: the whole disc");
        let (a, b) = limbs(0.6, 0.25);
        assert!((a - 0.4).abs() < 1e-6 && (b - 0.8).abs() < 1e-6, "a crescent: rx = |1 − 2f|·r");
    }
}
