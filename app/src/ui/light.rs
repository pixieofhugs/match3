//! Drawing in light (#839): line drawings in a mana colour, a faint wide halo under a bright core, that can draw
//! themselves in. The House, the Map and the rooms inside the House (#851, #852) draw their places with these.
use crate::jewel::{draw_circle, draw_circle_lines};
use crate::stage::draw_line;
use crate::ui::theme::{fade, mix};
use macroquad::prelude::*;

/// Smoothstep of `x`, clamped to 0..1: how far a draw-in has got.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Draws up to `u` of the path length and returns the tip, in screen pixels.
pub fn light(pts: &[Vec2], u: f32, col: Color, a: f32, m: f32) -> Vec2 {
    let mut tip = pts.first().copied().unwrap_or(Vec2::ZERO);
    let mut left = pts.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() * u.clamp(0.0, 1.0);
    for w in pts.windows(2) {
        if left <= 0.0 {
            break;
        }
        let l = w[0].distance(w[1]);
        tip = if l <= left { w[1] } else { w[0].lerp(w[1], left / l) };
        draw_line(w[0].x, w[0].y, tip.x, tip.y, 7.0 * m, fade(col, 0.12 * a));
        draw_line(w[0].x, w[0].y, tip.x, tip.y, 2.0 * m, fade(mix(col, WHITE, 0.55), 0.95 * a));
        left -= l;
    }
    tip
}

/// A light drawing inked as plain lines in `col`, for a pale ground (a cloud) where light washes out.
pub fn ink(pts: &[Vec2], col: Color, m: f32) {
    pts.windows(2).for_each(|w| draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, col));
}

/// Points round an ellipse about `c` with radii (`rx`, `ry`), from angle `a0` to `a1` (radians), in `n` steps.
pub fn arc(c: Vec2, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<Vec2> {
    (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| c + vec2(a.cos() * rx, a.sin() * ry)).collect()
}

/// A hairline circle about `c`: a platter's ring, a pivot, a groove.
pub fn ring(c: Vec2, r: f32, w: f32, col: Color) {
    draw_circle_lines(c.x, c.y, r, w, col);
}

/// A filled dot about `c`: a bead, a knob, a spindle, a record.
pub fn dot(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x, c.y, r, col);
}

/// A plain hairline from `a` to `b`, no halo: a constellation's thread.
pub fn line(a: Vec2, b: Vec2, w: f32, col: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, col);
}


/// A sealed spell's orb (#868): a night disc in a silver ring with a faint inner ring, holding a four-point star in a
/// dashed `LAMP` line (each edge stops short of its corners: dashed means sealed). `r` and `m` are screen px.
pub fn sealed_orb(c: Vec2, r: f32, m: f32) {
    use crate::ui::theme::{LAMP, NIGHT_FACE, SILVER};
    draw_circle(c.x, c.y, r, NIGHT_FACE);
    draw_circle_lines(c.x, c.y, r, 1.6 * m, SILVER);
    draw_circle_lines(c.x, c.y, r - 4.0 * m, 0.8 * m, fade(SILVER, 0.3));
    let pt = |i: usize| c + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0 - std::f32::consts::FRAC_PI_2) * (if i.is_multiple_of(2) { 10.0 } else { 3.6 }) * m;
    for i in 0..8 {
        let (a, b) = (pt(i), pt(i + 1));
        let (s, e) = (a.lerp(b, 0.14), a.lerp(b, 0.86));
        draw_line(s.x, s.y, e.x, e.y, 1.4 * m, fade(LAMP, 0.75));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_and_arc_hold_their_ends() {
        let _serial = crate::ui::local::serial();
        assert_eq!((ease(-1.0), ease(0.5), ease(2.0)), (0.0, 0.5, 1.0));
        let a = arc(Vec2::ZERO, 2.0, 1.0, 0.0, std::f32::consts::PI, 4);
        assert_eq!(a.len(), 5);
        assert!(a[0].distance(vec2(2.0, 0.0)) < 1e-5 && a[4].distance(vec2(-2.0, 0.0)) < 1e-5);
    }
}
