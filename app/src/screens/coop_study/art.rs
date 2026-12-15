//! The approved research attic (#577), adapted from the design-par drawing.
use super::*;
use crate::ui::light::{dot, line, ring};

#[derive(Clone, Copy)]
pub(super) struct Paper {
    pub fraction: f32,
    pub previous: f32,
    pub pen: bool,
    pub pulse: f32,
}

pub(super) fn hen(c: Vec2, h: f32, alpha: f32) {
    thread_local! { static HEN: Texture2D = Texture2D::from_file_with_format(include_bytes!("../../../art/barn/hen.png"), Some(ImageFormat::Png)); }
    HEN.with(|t| {
        let w = h * t.width() / t.height();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, alpha), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The coop's blueprint, as strokes in the paper's 0..1 box: walls, roof, door, round window, the roost inside,
/// a nest box, and a dimension line with its ticks, the way a real blueprint is labelled.
pub(super) fn coop() -> &'static [(Vec2, Vec2)] {
    static STROKES: std::sync::OnceLock<Vec<(Vec2, Vec2)>> = std::sync::OnceLock::new();
    STROKES.get_or_init(coop_strokes)
}

fn coop_strokes() -> Vec<(Vec2, Vec2)> {
    let v = vec2;
    let mut s = vec![
        (v(0.22, 0.86), v(0.78, 0.86)),
        (v(0.78, 0.86), v(0.78, 0.46)),
        (v(0.78, 0.46), v(0.22, 0.46)),
        (v(0.22, 0.46), v(0.22, 0.86)),
        (v(0.16, 0.48), v(0.50, 0.18)),
        (v(0.50, 0.18), v(0.84, 0.48)),
        (v(0.44, 0.86), v(0.44, 0.66)),
        (v(0.44, 0.66), v(0.56, 0.66)),
        (v(0.56, 0.66), v(0.56, 0.86)),
        (v(0.28, 0.58), v(0.40, 0.58)),
        (v(0.62, 0.74), v(0.74, 0.74)),
        (v(0.62, 0.74), v(0.62, 0.84)),
        (v(0.74, 0.74), v(0.74, 0.84)),
    ];
    // the round window under the roof's peak, as a ring of short strokes
    let (wc, wr) = (v(0.50, 0.34), 0.06);
    for i in 0..16 {
        let (a0, a1) = (i as f32 / 16.0 * TAU, (i + 1) as f32 / 16.0 * TAU);
        s.push((wc + Vec2::from_angle(a0) * wr, wc + Vec2::from_angle(a1) * wr));
    }
    s.extend([
        (v(0.22, 0.93), v(0.78, 0.93)),
        (v(0.22, 0.90), v(0.22, 0.96)),
        (v(0.78, 0.90), v(0.78, 0.96)),
    ]);
    s
}

/// The blueprint paper `r` with its first `f` of the coop's strokes drawn in rose light, a pen of light at the tip.
pub(super) fn blueprint(jw: &Jewels, r: Rect, paper: Paper, m: f32) {
    draw_rectangle(r.x - 2.0 * m, r.y + 3.0 * m, r.w + 4.0 * m, r.h, fade(BLACK, 0.3));
    draw_rectangle(r.x, r.y, r.w, r.h, STUDY_PAPER);
    let step = r.w / 12.0;
    for i in 1..12 {
        let x = r.x + i as f32 * step;
        line(vec2(x, r.y), vec2(x, r.bottom()), 0.6 * m, STUDY_GRID);
    }
    for j in 1..((r.h / step) as usize + 1) {
        let y = r.y + j as f32 * step;
        if y < r.bottom() {
            line(vec2(r.x, y), vec2(r.right(), y), 0.6 * m, STUDY_GRID);
        }
    }
    stage::draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.4 * m, fade(SILVER, 0.6));
    let segs = coop();
    let at = |p: Vec2| vec2(r.x + p.x * r.w, r.y + p.y * r.h);
    let total: f32 = segs.iter().map(|(a, b)| (at(*b) - at(*a)).length()).sum();
    let end = total * paper.fraction.clamp(0.0, 1.0);
    let previous = total * paper.previous.clamp(0.0, 1.0);
    let mut traced = 0.0;
    if paper.fraction >= 1.0 {
        jw.glow(r.center(), r.w * 0.8, fade(STUDY_INK, 0.15 + 0.45 * paper.pulse));
    }
    let mut tip = None;
    for &(a, b) in segs {
        let (a, b) = (at(a), at(b));
        let len = (b - a).length();
        if traced >= end {
            break;
        }
        let e = a.lerp(b, ((end - traced) / len).min(1.0));
        line(a, e, (3.2 + 2.4 * paper.pulse) * m, fade(STUDY_INK, 0.25 + 0.24 * paper.pulse));
        line(a, e, (1.4 + 0.7 * paper.pulse) * m, mix(STUDY_INK, WHITE, 0.70 * paper.pulse));
        tip = Some(e);
        if paper.pen && end > previous && traced + len > previous {
            let fresh = a.lerp(b, ((previous - traced) / len).clamp(0.0, 1.0));
            line(fresh, e, 2.4 * m, mix(STUDY_INK, WHITE, 0.53));
        }
        traced += len;
    }
    if let Some(p) = tip.filter(|_| paper.pen) {
        jw.glow(p, 14.0 * m, fade(STUDY_INK, 0.9));
        dot(p, 2.8 * m, WHITE);
    }
}

/// A test tube in its rack at `c` (its centre), `h` tall, filled `f` with rose mana; bubbles rise while `busy`.
pub(super) fn tube(jw: &Jewels, c: Vec2, h: f32, f: f32, busy: bool, m: f32, now: f32) {
    let w = h * 0.26;
    let r = Rect::new(c.x - w / 2.0, c.y - h / 2.0, w, h);
    let bottom = r.bottom() - w / 2.0;
    if f > 0.0 {
        jw.glow(vec2(c.x, bottom - h * 0.2 * f), w * 1.6, fade(GEMS[Gem::ROSE], 0.45));
        let top = bottom - (h - w * 0.9) * f;
        draw_rectangle(r.x + 2.0 * m, top, w - 4.0 * m, bottom - top, fade(GEMS[Gem::ROSE], 0.85));
        dot(vec2(c.x, bottom), w / 2.0 - 2.0 * m, fade(GEMS[Gem::ROSE], 0.85));
        line(vec2(r.x + 2.0 * m, top), vec2(r.right() - 2.0 * m, top), 1.4 * m, fade(WHITE, 0.7));
        if busy {
            for i in 0..4 {
                let u = (now * 0.5 + jewel::hash(530, i)).fract();
                let y = bottom - u * (bottom - top);
                ring(vec2(c.x + (jewel::hash(531, i) - 0.5) * w * 0.5, y), 1.6 * m, 0.8 * m, fade(WHITE, 0.8 * (1.0 - u)));
            }
        }
    }
    // the glass: two sides, a round foot, a lip
    line(vec2(r.x, r.y), vec2(r.x, bottom), 1.6 * m, fade(SILVER, 0.9));
    line(vec2(r.right(), r.y), vec2(r.right(), bottom), 1.6 * m, fade(SILVER, 0.9));
    draw_arc(c.x, bottom, 24, w / 2.0, 0.0, 1.6 * m, 180.0, fade(SILVER, 0.9));
    line(vec2(r.x - 3.0 * m, r.y), vec2(r.right() + 3.0 * m, r.y), 2.0 * m, SILVER);
    line(vec2(r.x + w * 0.25, r.y + 6.0 * m), vec2(r.x + w * 0.25, bottom - 4.0 * m), 1.0 * m, fade(WHITE, 0.35));
}

/// The attic in the arch `r`: a round window with the moon, the slope of the roof, the desk, the rack and the paper.
pub(super) fn attic(jw: &Jewels, k: &Mock, r: Rect, paper: Option<Paper>, tubes: [f32; 2], busy: bool, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    place::hero_fill(r, &pts, |p| mix(STUDY_RAFTERS, STUDY_WALL, ((p.y - r.y) / r.h).clamp(0.0, 1.0)));
    // rafters
    for i in 0..5 {
        let x = r.x + r.w * (0.1 + 0.2 * i as f32);
        line(vec2(x, r.y + r.h * 0.35), vec2(x, r.bottom() - 4.0 * m), 1.0 * m, fade(SILVER, 0.08));
    }
    // the round attic window, top left, the moon in it
    let wc = vec2(r.x + 86.0 * m, r.y + r.h * 0.27);
    let night = WINDOW_NIGHT;
    dot(vec2(wc.x, wc.y), 34.0 * m, night);
    dot(vec2(wc.x + 10.0 * m, wc.y - 8.0 * m), 8.0 * m, CREAM);
    dot(vec2(wc.x + 14.0 * m, wc.y - 11.0 * m), 7.0 * m, night);
    for i in 0..5 {
        let q = wc + vec2((jewel::hash(540, i) - 0.5) * 50.0 * m, (jewel::hash(541, i) - 0.5) * 50.0 * m);
        if q.distance(wc) < 28.0 * m {
            dot(vec2(q.x, q.y), 0.9 * m, fade(WHITE, 0.7));
        }
    }
    ring(vec2(wc.x, wc.y), 34.0 * m, 3.0 * m, fade(SILVER, 0.8));
    line(vec2(wc.x - 34.0 * m, wc.y), vec2(wc.x + 34.0 * m, wc.y), 1.4 * m, fade(SILVER, 0.6));
    line(vec2(wc.x, wc.y - 34.0 * m), vec2(wc.x, wc.y + 34.0 * m), 1.4 * m, fade(SILVER, 0.6));
    jw.glow(wc, 64.0 * m, fade(MOONLIT, 0.12));
    // she studies with you, floating by the window with her book (her research pose waits for #579's art)
    chibi::draw(chibi::Art::Girl, chibi::Act::FocusSetup, Rect::new(r.x + 150.0 * m, r.y + 70.0 * m, 120.0 * m, 140.0 * m));
    // a little shelf on the left wall: three jars of dried petals and a rolled blueprint
    let sy = r.y + r.h * 0.47;
    draw_rectangle(r.x + 14.0 * m, sy, 70.0 * m, 5.0 * m, STUDY_DESK_RIM);
    for (i, col) in [GEMS[Gem::ROSE], GEMS[Gem::VIOLET], GEMS[Gem::SKY]].iter().enumerate() {
        let x = r.x + 24.0 * m + i as f32 * 18.0 * m;
        draw_rectangle(x - 6.0 * m, sy - 20.0 * m, 12.0 * m, 20.0 * m, fade(*col, 0.55));
        stage::draw_rectangle_lines(x - 6.0 * m, sy - 20.0 * m, 12.0 * m, 20.0 * m, 1.0 * m, fade(SILVER, 0.7));
        draw_rectangle(x - 7.0 * m, sy - 23.0 * m, 14.0 * m, 4.0 * m, STUDY_DESK_RIM);
    }
    // the desk: a slim top and a short front with two drawer knobs
    let top = r.bottom() - 78.0 * m;
    jw.glow(vec2(r.right() - 46.0 * m, top - 30.0 * m), 90.0 * m, fade(LAMP, 0.22));
    draw_rectangle(r.x + 10.0 * m, top, r.w - 20.0 * m, 10.0 * m, STUDY_DESK_RIM);
    draw_rectangle(r.x + 22.0 * m, top + 10.0 * m, r.w - 44.0 * m, r.bottom() - top - 14.0 * m, STUDY_DESK);
    for x in [0.33, 0.67] {
        dot(vec2(r.x + r.w * x, top + 34.0 * m), 3.0 * m, fade(LAMP, 0.8));
    }
    line(vec2(r.x + 10.0 * m, top), vec2(r.right() - 10.0 * m, top), 1.4 * m, fade(SILVER, 0.5));
    // the paper rests on the desk
    let pr = Rect::new(r.x + 84.0 * m, top - 128.0 * m, 150.0 * m, 124.0 * m);
    match paper {
        Some(paper) => blueprint(jw, pr, paper, m),
        None => {
            // no study: a blank sheet waiting, its edge dotted
            draw_rectangle(pr.x, pr.y, pr.w, pr.h, fade(STUDY_PAPER, 0.5));
            dotted(
                &[pr.point(), vec2(pr.right(), pr.y), vec2(pr.right(), pr.bottom()), vec2(pr.x, pr.bottom()), pr.point()],
                6.0 * m,
                1.0 * m,
                fade(SILVER, 0.5),
            );
        }
    }
    // the rack on the desk's left: one tube, the second waiting for level 5
    let rack = vec2(r.x + 48.0 * m, top - 44.0 * m);
    draw_rectangle(rack.x - 24.0 * m, top - 16.0 * m, 48.0 * m, 7.0 * m, STUDY_DESK_RIM);
    tube(jw, rack + vec2(-10.0 * m, 0.0), 76.0 * m, tubes[0], busy, m, now);
    tube(jw, rack + vec2(12.0 * m, 0.0), 76.0 * m, tubes[1], false, m, now);
    // the lamp on the desk's right: a brass stem and a warm glass shade
    let lp = vec2(r.right() - 40.0 * m, top);
    line(vec2(lp.x, lp.y), vec2(lp.x, lp.y - 46.0 * m), 2.0 * m, BRASS);
    draw_ellipse(lp.x, lp.y - 2.0 * m, 12.0 * m, 3.0 * m, 0.0, BRASS);
    jw.glow(lp - vec2(0.0, 50.0 * m), 30.0 * m, fade(LAMP, 0.6 + 0.08 * (now * 3.1).sin()));
    draw_triangle(lp - vec2(14.0 * m, 44.0 * m), lp - vec2(-14.0 * m, 44.0 * m), lp - vec2(0.0, 64.0 * m), fade(LAMP, 0.9));
    place::hero_frame(jw, &pts, Gem::ROSE, m, now);
}
