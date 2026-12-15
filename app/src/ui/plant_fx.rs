//! Planting's shapes (#656): a seed packet's count badge and the soil puff where a seed goes in.
use crate::ui::motion;
use crate::*;

/// Dyed paper, a foil frame and a pearl-ground cartouche for the specimen illustration.
pub fn packet_paper(c: Vec2, s: f32, dye: Color, foil: Color, open: f32) {
    let p = |x, y| c + vec2(x, y) * s;
    let body = Rect::new(c.x - 40.0 * s, c.y - 46.0 * s, 80.0 * s, 100.0 * s);
    let ink = mix(SHEET_INK, dye, 0.30);
    rrect_fill(grow(body, 2.0 * s), 6.0 * s, |_| OUTLINE);
    rrect_fill(body, 5.0 * s, |t| mix(mix(dye, ink, 0.38), ink, t));
    outline(&rrect_points(body, 5.0 * s), 2.0 * s, foil);
    let frame = grow(body, -4.0 * s);
    outline(&rrect_points(frame, 3.0 * s), 1.2 * s, fade(foil, 0.78));
    let portrait = p(0.0, 9.0);
    draw_ellipse(portrait.x, portrait.y, 28.5 * s, 32.0 * s, 0.0, ink);
    draw_ellipse(portrait.x, portrait.y, 27.0 * s, 30.5 * s, 0.0, foil);
    draw_ellipse(portrait.x, portrait.y, 24.5 * s, 28.0 * s, 0.0, mix(JAR_TOP, dye, 0.14));
    // A pair of printed leaf sprigs cups the illustration from below.
    for side in [-1.0, 1.0] {
        let branch = [p(side * 6.0, 46.0), p(side * 21.0, 40.0), p(side * 31.0, 27.0), p(side * 33.0, 10.0)];
        for pair in branch.windows(2) {
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 1.6 * s, foil);
        }
        for (x, y, angle) in [(15.0, 42.0, -8.0), (27.0, 35.0, -38.0), (32.0, 22.0, -67.0)] {
            let leaf = p(side * x, y);
            draw_ellipse(leaf.x, leaf.y, 4.8 * s, 1.9 * s, side * angle, foil);
        }
    }
    if open > 0.0 {
        let lip = p(0.0, -46.0);
        draw_ellipse(lip.x, lip.y, 39.0 * s, 5.5 * s * open, 0.0, INK);
    }
}

/// The pointed fold lifts on its top crease and takes the foil seal with it.
pub fn packet_flap(jw: &Jewels, c: Vec2, s: f32, dye: Color, foil: Color, open: f32) {
    let lip = c - vec2(0.0, 46.0 * s);
    let left = lip - vec2(39.0 * s, 0.0);
    let right = lip + vec2(39.0 * s, 0.0);
    let fold = 1.0 - 1.85 * open;
    let tip = lip + vec2(0.0, 28.0 * fold * s);
    draw_triangle(left, right, tip, mix(mix(SHEET_INK, dye, 0.48), JAR_FOOT, 0.54 * open));
    for corner in [left, right] {
        draw_line(corner.x, corner.y, tip.x, tip.y, 2.2 * s, foil);
    }
    let seal = lip + vec2(0.0, 19.0 * fold * s);
    let h = (6.5 * fold.abs()).max(1.0) * s;
    draw_ellipse(seal.x, seal.y, 7.6 * s, h, 0.0, foil);
    draw_ellipse(seal.x, seal.y, 4.6 * s, h * 0.72, 0.0, mix(dye, INK, 0.65));
    draw_ellipse(seal.x, seal.y, 1.6 * s, h * 0.48, 28.0, foil);
    // Moonlight slips across the opening seam and leads the eye to the kernel.
    let pulse = (std::f32::consts::PI * open).sin().max(0.0);
    if pulse > 0.0 {
        let glint = lip + vec2((-34.0 + 45.0 * open) * s, 0.0);
        jw.glow(glint, 27.0 * s, fade(BUTTER, pulse * 0.8));
        draw_ellipse(glint.x, glint.y, (3.0 + 10.0 * pulse) * s, 1.9 * s, 0.0, fade(WHITE, pulse));
    }
}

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

/// A bead gathers on the cloud, falls under gravity, then flattens into a ripple in the soil.
const BEAD: f32 = 0.16;
const FALL: f32 = 0.34;
pub const IMPACT: f32 = BEAD + FALL;
pub const WATER_END: f32 = IMPACT + 0.40;

/// The kernel rises from the open packet, hangs at the crest, then tips into the soil.
pub fn release_seed(jw: &Jewels, seam: Vec2, soil: Vec2, u: f32, buried: f32, m: f32) {
    let ease = crate::ui::light::ease;
    let path = |u: f32| {
        let crest = seam + vec2(21.0, -28.0) * m;
        let rise = 1.0 - (1.0 - (u / 0.42).clamp(0.0, 1.0)).powi(2);
        let fall = ((u - 0.47) / 0.53).clamp(0.0, 1.0);
        let lift = seam.lerp(crest, rise);
        vec2(lift.x + (soil.x - crest.x) * ease(fall), lift.y + (soil.y - crest.y) * fall * fall)
    };
    let mut at = path(u);
    let light = ease(u / 0.18) * (1.0 - ease((u - 0.56) / 0.44));
    if light > 0.0 {
        jw.glow(at, 18.0 * m, fade(BUTTER, light * 0.78));
    }
    if !motion::reduced() && u < 1.0 {
        // Three flecks lift off the seam and orbit the seed once while it hangs in the air.
        for i in 0..3 {
            let angle = (i as f32 / 3.0 + 0.68 * u) * TAU;
            let radius = 18.0 * m * light;
            let fleck = at + vec2(angle.cos() * radius, angle.sin() * radius * 0.66);
            let col = if i == 1 { LIGHT[3] } else { BUTTER };
            jw.glow(fleck, 7.0 * m * light, fade(col, 0.62 * light));
            let length = (2.8 + 1.5 * angle.sin()) * m * light;
            draw_ellipse(fleck.x, fleck.y, length, 1.2 * m, angle.to_degrees() + 52.0, fade(col, light));
            draw_circle(fleck.x, fleck.y, 1.1 * m, fade(WHITE, light));
        }
        // Two fine threads of pollen unwind from the kernel. Their tails follow its actual flight path.
        for side in [-1.0, 1.0] {
            let mut last = at;
            for i in 1..=10 {
                let f = i as f32 / 10.0;
                let past = (u - f * 0.28).max(0.0);
                let width = 13.0 * m * (std::f32::consts::PI * f).sin() * ease(past / 0.20);
                let point = path(past) + vec2(side * width, -width * 0.32);
                let alpha = light * (1.0 - 0.7 * f);
                draw_line(last.x, last.y, point.x, point.y, (2.4 - f) * m, fade(if side < 0.0 { BUTTER } else { TIN_MINT }, alpha));
                if i % 3 == 0 {
                    draw_circle(point.x, point.y, (2.1 - 0.7 * f) * m, fade(WHITE, alpha));
                }
                last = point;
            }
        }
    }
    at.y += 4.0 * m * buried;
    kernel(at, m * (1.0 - buried), -52.0 + 70.0 * ease(u));
}

/// An ochre seed with a dark hull and a pale seam, drawn the same way in flight and at rest.
fn kernel(at: Vec2, m: f32, angle: f32) {
    draw_ellipse(at.x, at.y, 8.4 * m, 5.4 * m, angle, SOIL_DEEP);
    draw_ellipse(at.x, at.y, 7.3 * m, 4.3 * m, angle, SUN_GOLD);
    draw_ellipse(at.x, at.y, 5.2 * m, 1.0 * m, angle, SOIL_HI);
}

pub fn watering_drop(cloud: Vec2, soil: Vec2, t: f32, m: f32) {
    let tint = jewel::LIGHT[4]; // sky-blue water against the gold seed
    if !motion::reduced() {
        for (offset, delay) in [(0.0, 0.0), (-10.0, 0.07), (9.0, 0.13)] {
            let u = (t - BEAD - delay) / FALL;
            if !(0.0..1.0).contains(&u) { continue; }
            let aim = soil + vec2(offset * 0.6, 0.0) * m;
            let p = (cloud + vec2(offset * m, 0.0)).lerp(aim, u * u);
            let tail = p - vec2(0.0, (4.0 + 10.0 * u) * m);
            draw_line(tail.x, tail.y, p.x, p.y, 2.2 * m, tint);
            draw_ellipse(p.x, p.y, 1.7 * m, 3.0 * m, 0.0, mix(tint, WHITE, 0.55));
        }
    }
    if t >= IMPACT {
        let u = (t - IMPACT) / (WATER_END - IMPACT);
        let w = if motion::reduced() { 16.0 } else { 6.0 + 30.0 * (1.0 - (1.0 - u).powi(2)) } * m;
        draw_ellipse_lines(soil.x, soil.y, w, w * 0.24, 0.0, 2.2 * m, fade(tint, 1.0 - u));
        if !motion::reduced() {
            for (dx, height) in [(-20.0, 13.0), (16.0, 19.0), (26.0, 9.0)] {
                let q = soil + vec2(dx * u, -4.0 * height * u * (1.0 - u)) * m;
                draw_circle(q.x, q.y, (2.8 - 1.6 * u) * m, fade(tint, 1.0 - u));
            }
        }
    }
}
