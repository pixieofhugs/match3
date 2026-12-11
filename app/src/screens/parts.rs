//! Shared drawn pieces that more than one screen places: the mana orb, rune sockets, the beaded garland and its
//! charms, and Bumbleina's chapel-window mirror. Change one here and every screen that uses it follows.
use super::*;

/// Focus mana (sky, the focus gem's colour): liquid starlight rising to `f` in a glass orb of radius `r`, with a
/// moving surface, motes drifting up through it and a gold crest near full. `surge` lifts the wave as a star lands.
pub fn mana_orb(c: Vec2, r: f32, f: f32, t: f32, surge: f32, m: f32) {
    draw_circle(c.x, c.y, r + 10.5 * m, SILVER_DEEP); // the silver rim, light from the top
    draw_circle_lines(c.x, c.y, r + 8.0 * m, 3.0 * m, TITLE);
    draw_circle_lines(c.x, c.y, r + 1.5 * m, 1.5 * m, DIM_VIOLET);
    draw_circle(c.x, c.y, r, ORB_GLASS);
    let level = c.y + r - 2.0 * r * f;
    let amp = (2.0 + 4.0 * surge) * m;
    let wave = |x: f32, ph: f32| level + amp * ((x - c.x) / (11.0 * m) + t * 1.7 + ph).sin() + amp * 0.5 * ((x - c.x) / (19.0 * m) - t * 1.1 + ph).sin();
    let crest = mix(LIGHT_OF[4], CREAM, ((f - 0.8) / 0.2).clamp(0.0, 1.0));
    let col = |y: f32| {
        let u = ((c.y + r - y) / (2.0 * r)).clamp(0.0, 1.0); // 0 at the bottom of the orb
        let top = ((c.y + r - level) / (2.0 * r)).max(0.01);
        let v = (u / top).min(1.0); // 0 at the bottom of the mana, 1 at its surface
        if v < 0.8 { mix(MANA_DEEP, MANA_MID, v / 0.8) } else { mix(MANA_MID, crest, (v - 0.8) / 0.2) }
    };
    if f > 0.0 {
        let cols = 72;
        let x = |i: usize| c.x - r + 2.0 * r * i as f32 / cols as f32;
        for (ph, a) in [(2.1, 0.45), (0.0, 0.95)] {
            // the back wave, then the front one: two layers give the surface depth; vertical strips, so no scanlines
            for i in 0..cols {
                let span = |x: f32| {
                    let h = (r * r - (x - c.x).powi(2)).max(0.0).sqrt();
                    (wave(x, ph).clamp(c.y - h, c.y + h), c.y + h)
                };
                let (x0, x1) = (x(i), x(i + 1));
                let ((ta, ba), (tb, bb)) = (span(x0), span(x1));
                let v = |x: f32, y: f32| Vertex::new(x, y, 0.0, 0.0, 0.0, fade(col(y), a));
                draw_mesh(&Mesh { vertices: vec![v(x0, ta), v(x1, tb), v(x1, bb), v(x0, ba)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
            }
        }
        for i in 0..cols {
            let (x0, x1) = (x(i), x(i + 1));
            let (y0, y1) = (wave(x0, 0.0), wave(x1, 0.0));
            if (vec2(x0, y0) - c).length() < r - 1.0 && (vec2(x1, y1) - c).length() < r - 1.0 {
                draw_line(x0, y0, x1, y1, 1.6 * m, fade(WHITE, 0.75)); // the bright meniscus
            }
        }
        // motes of starlight drift up through the mana and wink out at the surface
        for i in 0..12 {
            let h = jewel::hash(9100, i);
            let x = c.x + (h - 0.5) * 1.5 * r;
            let y = c.y + r - ((t * (0.05 + 0.05 * jewel::hash(9200, i)) + h).fract()) * (c.y + r - level);
            if y > wave(x, 0.0) + 3.0 * m && (vec2(x, y) - c).length() < r - 3.0 * m {
                let a = ((y - level) / (14.0 * m)).clamp(0.0, 1.0);
                jewel::sparkle(vec2(x, y), (2.0 + 2.0 * jewel::hash(9300, i)) * m, 0.0, fade(WHITE, 0.85 * a));
            }
        }
    }
    dotted(&circle_pts(c, r - 4.0 * m, 64), 5.0 * m, 0.6 * m, fade(SV, 0.35));
    // the glass: a curved shine top-left, tapering at both ends, a small glint and a sky bounce at the bottom
    for (w, a) in [(4.0, 0.12), (2.5, 0.25), (1.5, 0.5)] {
        draw_arc(c.x, c.y, 48, r - 10.0 * m, 200.0 + (4.0 - w) * 6.0, w * m, 60.0 - (4.0 - w) * 12.0, fade(WHITE, a));
    }
    draw_circle(c.x - 0.28 * r, c.y - 0.62 * r, 3.0 * m, fade(WHITE, 0.8));
    draw_arc(c.x, c.y, 48, r - 6.0 * m, 40.0, 2.5 * m, 100.0, fade(LIGHT_OF[4], 0.35));
}

/// Gem `i`'s rune set in a dark socket at `p`, like a jewel in a web: bright and glowing when `on`, dimmed when not.
pub fn rune_socket(jw: &Jewels, i: usize, p: Vec2, on: bool, m: f32, t: f32) {
    draw_circle(p.x, p.y, 21.0 * m, fade(FRAME, 0.92));
    draw_circle_lines(p.x, p.y, 21.0 * m, 1.5 * m, fade(SV, if on { 0.9 } else { 0.45 }));
    if on {
        jw.glow(p, 36.0 * m, fade(GEMS[i], 0.85));
    }
    jw.draw(i as u8, p, 15.0 * m, t, 4700 + i as u32, Pose { alpha: if on { 1.0 } else { 0.35 }, ..Default::default() });
}

/// A silver garland sagging `sag` between `g0` and `g1`, with `beads` beads along it (every 4th a bigger sky bead)
/// and a sparkle at each end. Returns the curve, 0 to 1 along its length, to hang charms from.
pub fn garland(g0: Vec2, g1: Vec2, sag: f32, beads: usize, m: f32) -> impl Fn(f32) -> Vec2 {
    let gp = move |u: f32| g0.lerp(g1, u) + vec2(0.0, sag * 4.0 * u * (1.0 - u));
    for j in 0..40 {
        let (a, b) = (gp(j as f32 / 40.0), gp((j + 1) as f32 / 40.0));
        draw_line(a.x, a.y, b.x, b.y, 1.5 * m, fade(SV, 0.7));
    }
    for j in 0..=beads {
        let q = gp(j as f32 / beads as f32);
        draw_circle(q.x, q.y, if j % 4 == 0 { 3.2 } else { 2.0 } * m, if j % 4 == 0 { LIGHT_OF[4] } else { SV });
    }
    for q in [g0, g1] {
        jewel::sparkle(q, 9.0 * m, 0.0, WHITE);
    }
    gp
}

/// What a charm's face shows. Add a kind here for a new charm; its gem tint and glyph live in `charm`.
pub enum Charm {
    /// Sky, with pause bars, or a play triangle while paused.
    Pause(bool),
    /// Violet, with a sealed sparkle.
    End,
}

/// A round silver charm hanging from a garland at `hook` on a short thread, swaying a little, with `label` under it.
/// Returns its tap rect (charm plus caption).
#[allow(clippy::too_many_arguments)]
pub fn charm(jw: &Jewels, hook: Vec2, r: f32, label: &str, kind: Charm, m: f32, t: f32, phase: f32) -> Rect {
    let c = hook + vec2((t * 1.3 + phase).sin() * 2.0 * m, 14.0 * m + r);
    draw_line(hook.x, hook.y, c.x, c.y - r - 6.0 * m, 1.5 * m, fade(SV, 0.8));
    draw_circle_lines(c.x, c.y - r - 3.5 * m, 3.5 * m, 1.5 * m, SV); // the jump ring
    let face = match kind {
        Charm::Pause(_) => GEMS[4],
        Charm::End => GEMS[5],
    };
    jw.glow(c, r * 1.6, fade(face, 0.35));
    draw_circle(c.x, c.y, r + 4.5 * m, FRAME);
    draw_circle(c.x, c.y, r + 2.5 * m, SILVER_PALE);
    draw_circle(c.x, c.y, r, NIGHT_FACE);
    draw_circle(c.x - 0.18 * r, c.y - 0.22 * r, r * 0.7, fade(mix(NIGHT_FACE, face, 0.35), 0.9));
    draw_circle_lines(c.x, c.y, r - 3.0 * m, 1.0 * m, fade(face, 0.6));
    match kind {
        Charm::Pause(false) => {
            for dx in [-6.0, 6.0] {
                let x = c.x + dx * m;
                draw_line(x, c.y - 9.0 * m, x, c.y + 9.0 * m, 5.0 * m, WHITE);
                draw_circle(x, c.y - 9.0 * m, 2.5 * m, WHITE);
                draw_circle(x, c.y + 9.0 * m, 2.5 * m, WHITE);
            }
        }
        Charm::Pause(true) => draw_triangle(c + vec2(-6.0, -10.0) * m, c + vec2(-6.0, 10.0) * m, c + vec2(11.0, 0.0) * m, WHITE),
        Charm::End => {
            jewel::sparkle(c, 13.0 * m, 0.0, WHITE);
            draw_circle(c.x, c.y, 2.5 * m, face);
        }
    }
    draw_arc(c.x, c.y, 32, r - 5.0 * m, 205.0, 2.5 * m, 50.0, fade(WHITE, 0.6)); // its shine
    jewel::sparkle(c + vec2(0.72, -0.72) * r, 6.0 * m, 0.0, fade(WHITE, 0.6 + 0.4 * (t * 2.4 + phase).sin()));
    text_in(BODY, label, c.x, c.y + r + 22.0 * m, 14.0 * m, SV);
    Rect::new(c.x - r - 12.0 * m, c.y - r - 10.0 * m, 2.0 * r + 24.0 * m, 2.0 * r + 40.0 * m)
}

/// A pointed (lancet) arch filling `r`: two curves meeting at a tip at the top centre, like a little chapel window.
/// Points 0..=16 run up the left curve to the tip (16), 16..=32 down the right, then the two bottom corners.
pub fn lancet_pts(r: Rect) -> Vec<Vec2> {
    let (x0, x1, tip, sh, top) = (r.x, r.right(), vec2(r.center().x, r.y), r.y + r.w * 0.62, r.y + r.w * 0.07);
    let bez = |a: Vec2, b: Vec2, c: Vec2, d: Vec2, u: f32| a * (1.0 - u).powi(3) + b * 3.0 * u * (1.0 - u).powi(2) + c * 3.0 * u * u * (1.0 - u) + d * u.powi(3);
    let mut v: Vec<Vec2> = (0..=16).map(|i| bez(vec2(x0, sh), vec2(x0, r.y + r.w * 0.2), vec2(tip.x - r.w * 0.18, top), tip, i as f32 / 16.0)).collect();
    v.extend((1..=16).map(|i| bez(tip, vec2(tip.x + r.w * 0.18, top), vec2(x1, r.y + r.w * 0.2), vec2(x1, sh), i as f32 / 16.0)));
    v.extend([vec2(x1, r.bottom()), vec2(x0, r.bottom())]);
    v
}

/// Bumbleina's magic mirror filling `r` (screen px, drawn for 116×190 mock px): a chapel-window glass lit from the
/// middle with two reflection streaks, her, then a silver rim wearing the board's star line, the six runes set round
/// its arch like a tiara and a star on its tip.
pub fn mirror(jw: &Jewels, bee: &bumbleina::Rig, r: Rect, m: f32, t: f32) {
    let pts = lancet_pts(r);
    let c = pts.iter().fold(Vec2::ZERO, |a, &p| a + p) / pts.len() as f32;
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    let mut vertices = vec![v(c, MIRROR_LIT)];
    vertices.extend(pts.iter().map(|&p| v(p, MIRROR_DARK)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    for (off, wd, a) in [(0.0, 9.0, 0.07), (0.16, 4.0, 0.1)] {
        let (p0, p1) = (r.point() + vec2(r.w * (0.2 + off), r.h * 0.62), r.point() + vec2(r.w * (0.62 + off), r.h * 0.22));
        draw_line(p0.x, p0.y, p1.x, p1.y, wd * m, fade(WHITE, a));
    }
    bee.draw(vec2(r.center().x, r.bottom() - r.h * 12.0 / 190.0), r.h * 140.0 / 190.0, t, false); // her feet just above the sill
    outline(&pts, 8.0 * m, FRAME);
    outline(&pts, 5.0 * m, SILVER_MID);
    outline(&pts, 2.0 * m, TITLE);
    star_path(&pts, m, 0.9, 7300, t, 0.0);
    // the rune tiara: three up each side of the arch, in gem order
    for (i, at) in [4usize, 8, 12, 20, 24, 28].into_iter().enumerate() {
        jw.glow(pts[at], 14.0 * m, fade(GEMS[i], 0.6));
        jw.draw(i as u8, pts[at], 7.5 * m, t, 7600 + i as u32, Pose::default());
    }
    let tip = pts[16];
    jw.glow(tip, 26.0 * m, Color::new(0.75, 0.85, 1.0, 0.8));
    jewel::sparkle(tip, 19.0 * m * (0.8 + 0.2 * (t * 2.4).sin()), 0.0, WHITE); // twinkles 0.6↔1
}

const ROAD_GOLD: Color = hex(0xffe39a);
const ROAD_CREAM: Color = hex(0xfff6dc);
const ROAD_NIGHT: Color = hex(0x241a55);

/// A little cloud: three circles about `c`, `r` the isle's radius.
fn puff(c: Vec2, r: f32, col: Color) {
    for (dx, dy, k) in [(-0.55, 0.2, 0.6), (0.55, 0.2, 0.6), (0.0, -0.1, 0.8)] {
        draw_circle(c.x + dx * r, c.y + dy * r, k * r, col);
    }
}

/// The way home: a road of ten cloud isles from `x0` to `x1` at height `y` (screen px), one lit per tenth of the
/// levels won, ending 36 mock px on at a castle that is warm and waiting even before the road is whole. The count
/// ("{wins}/{total}") sits under the castle, 29 mock px below `y`.
pub fn cloud_road(jw: &Jewels, x0: f32, x1: f32, y: f32, m: f32, (wins, total): (u32, usize), now: f32) {
    let lit = (wins as usize * 10 / total.max(1)).min(10);
    let at = |i: usize| vec2(x0 + (x1 - x0) * i as f32 / 9.0, y + 3.0 * m * (i as f32 * 1.3).sin());
    for i in 0..9 {
        dotted(&[at(i), at(i + 1)], 4.0 * m, 0.9 * m, if i + 1 < lit { fade(ROAD_GOLD, 0.9) } else { fade(SV, 0.35) });
    }
    for i in 0..10 {
        let (c, on) = (at(i), i < lit);
        if on {
            jw.glow(c, 18.0 * m, fade(ROAD_GOLD, 0.45));
        }
        puff(c, 8.0 * m, if on { WHITE } else { fade(SV, 0.55) }); // the rim
        puff(c, 6.8 * m, if on { ROAD_CREAM } else { ROAD_NIGHT });
        if on && i + 1 == lit {
            jewel::sparkle(c + vec2(0.0, -10.0 * m), 7.0 * m * (0.8 + 0.2 * (now * 2.0).sin()), 0.0, ROAD_GOLD); // where she is
        }
    }
    // the castle: cream with a gold glow always, stronger once the road is whole
    let c = vec2(x1 + 36.0 * m, y + 2.0 * m);
    jw.glow(c, 30.0 * m, fade(ROAD_GOLD, if lit == 10 { 0.7 } else { 0.4 }));
    puff(c + vec2(0.0, 8.0 * m), 11.0 * m, fade(SV, 0.5));
    for (dx, w, h) in [(-8.0, 6.0, 16.0), (8.0, 6.0, 16.0), (0.0, 9.0, 22.0)] {
        let (x, top) = (c.x + dx * m, c.y + 6.0 * m - h * m);
        draw_rectangle(x - w * m / 2.0, top, w * m, h * m, ROAD_CREAM);
        draw_triangle(vec2(x - w * m * 0.7, top), vec2(x + w * m * 0.7, top), vec2(x, top - 8.0 * m), ROAD_CREAM);
    }
    draw_line(c.x, c.y - 24.0 * m, c.x, c.y - 30.0 * m, 1.0 * m, ROAD_CREAM);
    draw_triangle(vec2(c.x, c.y - 30.0 * m), vec2(c.x + 6.0 * m, c.y - 28.0 * m), vec2(c.x, c.y - 26.0 * m), ROSE);
    text_in(BODY, &format!("{wins}/{total}"), c.x, c.y + 29.0 * m, 10.0 * m, LBL);
}

/// A round silver locket centred on `c` (radius `r`): a night disc in a silver ring and a fainter inner ring, for an
/// icon to sit in. `studs` gives the big trinket style (a gem-light `glow` behind, four studs at the compass points,
/// a heavier ring); without it, the small clasp style. `a` dims all of it.
pub fn locket(jw: &Jewels, c: Vec2, r: f32, m: f32, a: f32, glow: Option<Color>, studs: bool) {
    if let Some(g) = glow {
        jw.glow(c, r * 1.7, fade(g, 0.35 * a));
    }
    draw_circle(c.x, c.y, r, FRAME);
    draw_circle_lines(c.x, c.y, r, if studs { 2.2 } else { 2.0 } * m, fade(SV, a));
    draw_circle_lines(c.x, c.y, r - if studs { 4.5 } else { 3.5 } * m, if studs { 0.9 } else { 0.8 } * m, fade(SV, 0.5 * a));
    if studs {
        for j in 0..4 {
            let p = c + Vec2::from_angle(j as f32 * TAU / 4.0) * r;
            draw_circle(p.x, p.y, 2.4 * m, fade(SV, a));
        }
    }
}
