//! A spell's cast drawn in light (#660): a star made of light, soft beams round it, and the dial of ticks it opens.
//! Win draws its burst with these.
use crate::*;

fn vert(q: Vec2, col: Color) -> macroquad::models::Vertex {
    macroquad::models::Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, col)
}

/// A star made of light, `size` px, about `c`: a cream glow, a white core, four long rays that taper and fade to
/// nothing (twinkling over 2.7 s) and a fainter diagonal four behind them.
pub fn light_star(jw: &Jewels, c: Vec2, size: f32, now: f32) {
    if size <= 0.0 {
        return;
    }
    jw.glow(c, size * 1.5, fade(CREAM_GLOW, 0.55));
    let mut mesh = Mesh { vertices: vec![], indices: vec![], texture: None };
    let mut ray = |rot: f32, len: f32, w: f32, a: f32| {
        for i in 0..4 {
            let d = Vec2::from_angle(rot + i as f32 * TAU / 4.0);
            let n = d.perp() * w;
            let o = mesh.vertices.len() as u16;
            mesh.vertices.extend([vert(c, fade(WHITE, a)), vert(c + d * w * 1.2 + n, fade(CREAM, 0.85 * a)), vert(c + d * len, fade(CREAM, 0.0)), vert(c + d * w * 1.2 - n, fade(CREAM, 0.85 * a))]);
            mesh.indices.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
        }
    };
    let tw = 0.9 + 0.1 * (now * TAU / 2.7).sin();
    ray(TAU / 8.0, size * 0.55, size * 0.07, 0.55);
    ray(0.0, size * 1.15 * tw, size * 0.11, 1.0);
    draw_mesh(&mesh);
    jw.glow(c, size * 0.45, fade(WHITE, 0.9));
    draw_circle(c.x, c.y, size * 0.09, WHITE);
}

/// Twelve soft beams about `c` at alpha `a`, turned `turn` radians: brightest at `inner` px out, fading to nothing by
/// 1100 mock px (past the screen's edge, so no beam shows its end), the centre line at a quarter.
pub fn soft_rays(c: Vec2, inner: f32, a: f32, turn: f32, m: f32) {
    let (len, half) = (1100.0 * m, 7f32.to_radians());
    let mut mesh = Mesh { vertices: vec![], indices: vec![], texture: None };
    for i in 0..12u16 {
        let a0 = (i as f32 * 30.0).to_radians() + turn;
        let v = |d: f32, r: f32, al: f32| vert(c + Vec2::from_angle(a0 + d) * r, fade(SILVER, al));
        let o = mesh.vertices.len() as u16;
        mesh.vertices.extend([v(0.0, inner, a), v(-half, len, 0.0), v(0.0, len, a * 0.25), v(half, len, 0.0)]);
        mesh.indices.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
    }
    draw_mesh(&mesh);
}

/// A dial about `c`: 36 ticks out from radius `r`, every third one long, turned `turn` radians, at alpha `a`.
pub fn dial(c: Vec2, r: f32, turn: f32, a: f32, m: f32) {
    for i in 0..36 {
        let d = Vec2::from_angle(i as f32 * TAU / 36.0 + turn);
        let long = if i % 3 == 0 { 9.0 } else { 4.0 } * m;
        let (p, q) = (c + d * r, c + d * (r + long));
        draw_line(p.x, p.y, q.x, q.y, 1.4 * m, fade(SILVER_PALE, a));
    }
    draw_circle_lines(c.x, c.y, r - 3.0 * m, 1.0 * m, fade(SILVER_PALE, a * 0.7));
}

/// A light's trail: seven dots behind `at(v)`, `col`, shrinking and fading back along its path.
pub fn trail(at: impl Fn(f32) -> Vec2, v: f32, col: Color, m: f32) {
    for j in 0..7 {
        let p = at((v - j as f32 * 0.03).max(0.0));
        draw_circle(p.x, p.y, (3.0 - j as f32 * 0.35) * m, fade(col, 0.85 - j as f32 * 0.11));
    }
}

/// A shock ring about `c` at `u` (0..1) of its way from radius `r0` to `r1`, `w` px wide at the start, fading out.
pub fn shock_ring(c: Vec2, r0: f32, r1: f32, u: f32, w: f32) {
    draw_circle_lines(c.x, c.y, r0 + (r1 - r0) * u, w * (1.0 - u), fade(CREAM_GLOW, 1.0 - u));
}
