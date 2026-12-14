//! Planting's shapes (#656): a seed packet's count badge and the soil puff where a seed goes in.
use crate::*;

/// A silver ×n badge centred on `c` for a packet of `n` seeds; one seed wears none.
pub fn count_badge(c: Vec2, n: usize, m: f32) {
    if n < 2 {
        return;
    }
    draw_circle(c.x, c.y, 9.0 * m, OUTLINE);
    draw_circle(c.x, c.y, 8.0 * m, SILVER);
    text(Style::Small.px(11.0 * m).tint(INK), &n.to_string(), vec2(c.x, c.y + 4.0 * m), 0.5);
}

/// The puff `u` (0..1) after a seed lands in the soil at `c`, at scale `s`: a cream ring, 7 crumbs thrown up, a mint
/// glow and a sparkle.
pub fn soil_puff(jw: &Jewels, c: Vec2, u: f32, s: f32, m: f32) {
    let e = crate::ui::light::ease(u);
    draw_ellipse_lines(c.x, c.y, (20.0 + 60.0 * e) * m * s, (6.0 + 18.0 * e) * m * s, 0.0, 2.0 * m, fade(CREAM, 1.0 - u));
    for i in 0..7u32 {
        let a = -std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 6.0);
        let p = c + Vec2::from_angle(a) * (10.0 + 46.0 * e) * m * s + vec2(0.0, 40.0 * u * u * m * s);
        draw_circle(p.x, p.y, 3.0 * m * s * (1.0 - u), fade(SOIL_HI, 1.0 - u));
    }
    jw.glow(c - vec2(0.0, 10.0 * m * s), 40.0 * m * s, fade(GEMS[coven_meta::garden::GREEN as usize], 0.6 * (1.0 - u)));
    jewel::sparkle(c - vec2(0.0, (14.0 + 30.0 * u) * m * s), 12.0 * m * s * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
}
