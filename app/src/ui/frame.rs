//! The house frame (#406): the mockup phone `Mock`, the `.sv` panel and its star border, popup frames and
//! rounded-rect geometry. Moved from main.rs; `Jewels::frame` (the board's) is a separate drawing.
use crate::*;

/// A popup's frame (#358): no card, so just the board's star border, threading out from top-centre. Part 0 of its parts.
pub(crate) fn popup_frame(r: Rect, m: f32) {
    stage::part(0, r);
    star_edge(r, 20.0 * m, m, true, 0.0);
}

/// The mockups' 390×844 phone, scaled to fit the window and centred. `m` is one mockup px.
pub(crate) struct Mock {
    pub(crate) o: Vec2,
    pub(crate) m: f32,
}
impl Mock {
    pub(crate) fn new() -> Mock {
        let (w, h) = (screen_width(), screen_height());
        let m = (w / 390.0).min(h / 844.0);
        Mock { o: vec2((w - 390.0 * m) / 2.0, (h - 844.0 * m) / 2.0), m }
    }
    pub(crate) fn p(&self, x: f32, y: f32) -> Vec2 {
        self.o + vec2(x, y) * self.m
    }
    pub(crate) fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(self.o.x + x * self.m, self.o.y + y * self.m, w * self.m, h * self.m)
    }
}

pub(crate) fn circle_pts(c: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| c + Vec2::from_angle(i as f32 * TAU / n as f32) * r).collect()
}
/// Stipple a stroke in drawing order, carrying the spacing across corners.
pub(crate) fn dotted(pts: &[Vec2], gap: f32, r: f32, col: Color) {
    stroke_dots(pts.iter().copied(), gap, |p| ui::light::dot(p, r, col));
}

/// Ring samples omit the repeated first point. Include the closing edge once.
pub(crate) fn dotted_ring(pts: &[Vec2], gap: f32, r: f32, col: Color) {
    stroke_dots(pts.iter().chain(pts.first()).copied(), gap, |p| ui::light::dot(p, r, col));
}

fn stroke_dots(mut points: impl Iterator<Item = Vec2>, gap: f32, mut dot: impl FnMut(Vec2)) {
    let Some(mut a) = points.next() else { return };
    let mut t = 0.0;
    for b in points {
        let len = a.distance(b);
        while t < len {
            dot(a.lerp(b, t / len));
            t += gap;
        }
        t -= len;
        a = b;
    }
}
/// The spec's `.sv` panel: the dark fill inside the board's star border.
pub(crate) fn sv(r: Rect, rad: f32, m: f32) {
    sv_fill(r, rad);
    star_edge(r, rad, m, true, 0.0);
}
/// An `.sv` with no corner sparkles, for the lower groups on a screen of stacked groups.
pub(crate) fn sv_calm(r: Rect, rad: f32, m: f32) {
    sv_fill(r, rad);
    star_edge(r, rad, m, false, 0.0);
}
/// The panel's fill; while its border is still being threaded (#357) it fades in with the thread.
pub(crate) fn sv_fill(r: Rect, rad: f32) {
    let k = (stage::trace() * 1.6).min(1.0);
    rrect_fill(r, rad, |_| PANEL.with_alpha(0.95 * k));
}
/// The board's star border (`Jewels::frame`) along a rounded rect turned `deg` about its centre:
/// a lavender line with a halo, twinkling star dots every 40px and, if `corners`, a sparkle in each corner.
/// While the part arrives (`stage::trace`) only that much of it is drawn, from top-centre both ways, with a sparkle at each end.
pub(crate) fn star_edge(r: Rect, rad: f32, m: f32, corners: bool, deg: f32) {
    let (c, rot) = (r.center(), Vec2::from_angle(deg.to_radians()));
    let turn = |p: Vec2| c + rot.rotate(p - c);
    let pts: Vec<Vec2> = std::iter::once(vec2(c.x, r.y)).chain(rrect_points(r, rad)).map(turn).collect();
    let (t, seed) = (get_time() as f32, (r.x * 7.0 + r.y) as u32);
    let short = r.w.min(r.h) / m;
    let s = (short / 160.0).clamp(0.4, 1.0); // sparkles shrink with the panel
    let trace = stage::trace();
    let reach = star_path(&pts, m, 0.5 + 0.5 * s, seed, t, deg, trace);
    if !corners || short < 60.0 || jewel::no_spark() {
        return;
    }
    let k = rad.min(r.w / 2.0).min(r.h / 2.0) * 0.29;
    let len: f32 = (0..pts.len()).map(|i| pts[i].distance(pts[(i + 1) % pts.len()])).sum();
    for (j, p) in [vec2(r.x + k, r.y + k), vec2(r.right() - k, r.y + k), vec2(r.right() - k, r.bottom() - k), vec2(r.x + k, r.bottom() - k)].into_iter().enumerate() {
        // the loop runs top-right, bottom-right, bottom-left, top-left, 9 points each; a corner shows once the line has passed it
        let mid = corner_mid(j);
        let (u, p) = ((0..mid).map(|i| pts[i].distance(pts[i + 1])).sum::<f32>(), turn(p));
        if u > reach && len - u > reach {
            continue;
        }
        let tw = keys(jewel::clock(t, seed, 90 + j as u32, 4.0, 3.0), &[(0.0, 0.0), (0.9, 0.0), (0.95, 1.0), (1.0, 0.0)]);
        draw_circle(p.x, p.y, 9.0 * s * m, fade(LAVENDER, 0.18));
        draw_circle(p.x, p.y, 5.0 * s * m, fade(LAVENDER, 0.35));
        jewel::sparkle(p, (11.0 + 4.0 * tw) * s * m, deg, WHITE);
    }
}
/// Where corner `j` (0 = top-left, 1 = top-right, 2 = bottom-right, 3 = bottom-left) has its middle point in `star_edge`'s
/// loop: after the top-centre start, 9 points a corner in `rrect_points` order (TR, BR, BL, TL).
pub(crate) fn corner_mid(j: usize) -> usize {
    1 + (j + 3) % 4 * 9 + 4
}
/// The part of a closed outline `pts` between `a` and `b` along its length.
pub(crate) fn arc_of(pts: &[Vec2], a: f32, b: f32) -> Vec<Vec2> {
    let (mut out, mut acc) = (vec![], 0.0);
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        let l = p.distance(q).max(0.001);
        let (s0, s1) = ((a - acc).max(0.0), (b - acc).min(l));
        if s0 < s1 {
            if out.is_empty() {
                out.push(p.lerp(q, s0 / l));
            }
            out.push(p.lerp(q, s1 / l));
        }
        acc += l;
    }
    out
}
/// The board's star line along any closed outline `pts` that starts at its top-centre: lavender halo and line, a white core,
/// and star dots every 40px that twinkle on their own clocks (`g` scales the dots). `trace` (0..1) draws only that much,
/// both ways from the start; returns how far along (from either end) the line reaches.
pub(crate) fn star_path(pts: &[Vec2], m: f32, g: f32, seed: u32, t: f32, deg: f32, trace: f32) -> f32 {
    let seg = |i: usize| pts[i].distance(pts[(i + 1) % pts.len()]);
    let len: f32 = (0..pts.len()).map(seg).sum();
    let reach = trace * len / 2.0;
    let ends = [arc_of(pts, 0.0, reach), arc_of(pts, len - reach, len)];
    let stroke = |w: f32, col: Color| {
        if trace >= 1.0 {
            outline(pts, w, col);
        } else {
            ends.iter().for_each(|e| e.windows(2).for_each(|s| draw_line(s[0].x, s[0].y, s[1].x, s[1].y, w, col)));
        }
    };
    stroke(8.0 * m, fade(LAVENDER, 0.16));
    stroke(2.4 * m, LAVENDER);
    stroke(1.0 * m, fade(WHITE, 0.75));
    if trace < 1.0 {
        for head in [ends[0].last(), ends[1].first()].into_iter().flatten() {
            draw_circle(head.x, head.y, 10.0 * m, fade(LAVENDER, 0.35));
            jewel::sparkle(*head, 5.0 * m, t * 40.0, WHITE);
        }
    }
    let n = (len / (40.0 * m)).round().max(4.0) as usize;
    let (mut i, mut acc) = (0usize, 0.0f32);
    jewel::KEEP_SPARK.store(true, std::sync::atomic::Ordering::Relaxed);
    for k in 0..n {
        let want = k as f32 * len / n as f32;
        while acc + seg(i) < want {
            acc += seg(i);
            i += 1;
        }
        if want > reach && len - want > reach {
            continue;
        }
        let q = pts[i].lerp(pts[(i + 1) % pts.len()], (want - acc) / seg(i).max(0.001));
        let u = jewel::clock(t, seed, k as u32, 5.0, 6.0);
        let tw = keys(u, &[(0.0, 0.0), (0.92, 0.0), (0.96, 1.0), (1.0, 0.0)]);
        draw_circle(q.x, q.y, (5.0 + 3.0 * tw) * g * m, fade(LAVENDER, 0.14));
        draw_circle(q.x, q.y, 3.0 * g * m, fade(LAVENDER, 0.3));
        draw_circle(q.x, q.y, 1.7 * m, WHITE);
        if tw > 0.01 {
            jewel::sparkle(q, 8.0 * g * m * tw, 45.0 * u + deg, WHITE);
        }
    }
    jewel::KEEP_SPARK.store(false, std::sync::atomic::Ordering::Relaxed);
    reach
}
/// The spec's corner sparkle: white with a lavender glow, twinkling .45↔1 every 2.6s.
pub(crate) fn twinkle(jw: &Jewels, p: Vec2, size: f32, now: f32, delay: f32) {
    if jewel::no_spark() {
        return;
    }
    let k = 0.5 - 0.5 * (TAU * (now - delay) / 2.6).cos();
    jw.glow(p, size, GLOW_LAVENDER.with_alpha(0.5 * (0.45 + 0.55 * k)));
    jewel::sparkle(p, size / 2.0 * (0.85 + 0.15 * k), 0.0, WHITE.with_alpha(0.45 + 0.55 * k));
}
/// The popups' dimmed backdrop.
pub(crate) fn scrim(jw: &Jewels, k: &Mock) {
    backdrop(SCRIM.with_alpha(0.8));
    jw.glow(k.p(195.0, 354.0), 300.0 * k.m, GLOW_POPUP.with_alpha(0.55));
}

/// Rounded-rectangle outline points (a pill when `r` is half the height), clockwise from the top-left arc.
pub(crate) fn rrect_points(r: Rect, rad: f32) -> Vec<Vec2> {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    let corners = [(r.right() - rad, r.y + rad, -TAU / 4.0), (r.right() - rad, r.bottom() - rad, 0.0), (r.x + rad, r.bottom() - rad, TAU / 4.0), (r.x + rad, r.y + rad, TAU / 2.0)];
    corners.iter().flat_map(|&(cx, cy, a0)| (0..=8).map(move |i| vec2(cx, cy) + Vec2::from_angle(a0 + i as f32 * TAU / 32.0) * rad)).collect()
}
/// Fills a rounded rectangle one row at a time, so `col(t)` (t = 0 top, 1 bottom) can make a vertical gradient.
pub(crate) fn rrect_fill(r: Rect, rad: f32, col: impl Fn(f32) -> Color) {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    let rows = (r.h / 2.0).ceil().max(1.0) as usize;
    let rh = r.h / rows as f32;
    let opaque_stage = !stage::translucent();
    for k in 0..rows {
        let y = r.y + (k as f32 + 0.5) * rh;
        let into = (rad - (y - r.y)).max(y - (r.bottom() - rad)).max(0.0);
        let inset = rad - (rad * rad - into * into).max(0.0).sqrt();
        let color = col(k as f32 / rows as f32);
        // Only opaque rows can overlap without painting a darker or lighter stripe.
        let overlap = if color.a >= 1.0 && opaque_stage { 0.5 } else { 0.0 };
        draw_rectangle(r.x + inset, r.y + k as f32 * rh, r.w - 2.0 * inset, rh + overlap, color);
    }
}
/// A continuous rounded rim. Its straight bands meet the ends of the quarter circles edge to edge.
pub(crate) fn rrect_rim(r: Rect, rad: f32, width: f32, color: Color) {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    let half = width / 2.0;
    let inner = (rad - half).max(0.0);
    let (left, right) = (r.x + rad, r.right() - rad);
    let (top, bottom) = (r.y + rad, r.bottom() - rad);
    for (x, y, start) in [(right, top, -90.0), (right, bottom, 0.0), (left, bottom, 90.0), (left, top, 180.0)] {
        stage::draw_arc(x, y, 48, inner, start, rad + half - inner, 90.0, color);
    }
    for y in [r.y - half, r.bottom() - half] {
        draw_rectangle(left, y, right - left, width, color);
    }
    for x in [r.x - half, r.right() - half] {
        draw_rectangle(x, top, width, bottom - top, color);
    }
}
pub(crate) fn outline(pts: &[Vec2], w: f32, col: Color) {
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_line(a.x, a.y, b.x, b.y, w, col);
    }
}
pub(crate) fn grow(r: Rect, by: f32) -> Rect {
    Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dotted_stroke_carries_spacing_through_the_bend_and_stops() {
        let _serial = crate::ui::local::serial();
        let path = [Vec2::ZERO, vec2(5.0, 0.0), vec2(5.0, 0.0), vec2(5.0, 4.0)];
        let mut dots = vec![];
        stroke_dots(path.into_iter(), 3.0, |p| dots.push(p));
        assert_eq!(dots, [Vec2::ZERO, vec2(3.0, 0.0), vec2(5.0, 1.0)]);
    }

    #[test]
    fn star_path_pieces_follow_the_outline() {
        let _serial = crate::ui::local::serial();
        let sq = [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)];
        assert!(super::arc_of(&sq, 0.0, 0.0).is_empty());
        assert_eq!(super::arc_of(&sq, 0.0, 2.0), [sq[0], sq[1], sq[2]], "half the length");
        assert_eq!(super::arc_of(&sq, 0.0, 4.0), [sq[0], sq[1], sq[2], sq[3], sq[0]], "all of it, back to the start");
        assert_eq!(super::arc_of(&sq, 3.5, 4.0), [vec2(0.0, 0.5), vec2(0.0, 0.0)], "a tail starts mid-edge");
        // each corner index lands on its corner's middle point: the point of that corner's arc nearest the rectangle corner
        let r = Rect::new(0.0, 0.0, 100.0, 60.0);
        let pts: Vec<Vec2> = std::iter::once(vec2(50.0, 0.0)).chain(super::rrect_points(r, 20.0)).collect();
        for (j, corner) in [vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 60.0), vec2(0.0, 60.0)].into_iter().enumerate() {
            let nearest = (0..pts.len()).min_by(|&a, &b| pts[a].distance(corner).total_cmp(&pts[b].distance(corner))).unwrap();
            assert_eq!(super::corner_mid(j), nearest, "corner {j}");
        }
    }
}
