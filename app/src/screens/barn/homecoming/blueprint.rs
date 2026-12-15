//! Rose drafting lines registered to the built stall, from the approved #448 design.
use super::*;
use crate::ui::light;

/// `pts` cut to the part above `y` (one edge of Sutherland–Hodgman).
fn above(pts: &[Vec2], y: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ia, ib) = (a.y <= y, b.y <= y);
        if ia {
            out.push(a);
        }
        if ia != ib {
            out.push(a.lerp(b, (y - a.y) / (b.y - a.y)));
        }
    }
    out
}

/// A line drawn in rose blueprint light, only above `cut`.
fn rose(a: Vec2, b: Vec2, cut: f32, m: f32, alpha: f32) {
    if a.y > cut && b.y > cut {
        return;
    }
    let (a, b) = if a.y > cut {
        (a.lerp(b, (a.y - cut) / (a.y - b.y)), b)
    } else if b.y > cut {
        (a, b.lerp(a, (b.y - cut) / (b.y - a.y)))
    } else {
        (a, b)
    };
    light::line(a, b, 5.0 * m, fade(BLUSH, alpha * 0.15));
    light::line(a, b, 1.6 * m, fade(BLUSH, alpha));
}
fn rose_poly(p: &[Vec2], cut: f32, m: f32, alpha: f32) {
    p.windows(2).for_each(|w| rose(w[0], w[1], cut, m, alpha));
}

/// The ghost of the cow's stall in rose blueprint lines over navy paper, above `cut` (the part still unbuilt).
fn ghost(r: Rect, pts: &[Vec2], cut: f32, m: f32, alpha: f32) {
    if alpha <= 0.0 || cut <= r.y {
        return;
    }
    let part = above(pts, cut);
    if part.len() >= 3 {
        let c = part.iter().copied().sum::<Vec2>() / part.len() as f32;
        let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, fade(BLUEPRINT_PAPER, alpha));
        let mut vertices = vec![v(c)];
        vertices.extend(part.iter().map(|&p| v(p)));
        let n = part.len() as u16;
        let indices = (0..n).flat_map(|i| [0, i + 1, (i + 1) % n + 1]).collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
        // the grid, below the arch's shoulder
        let (shoulder, step) = (r.y + r.w * 0.5, r.w / 12.0);
        for i in 1..12 {
            let x = r.x + i as f32 * step;
            let y1 = r.bottom().min(cut);
            if y1 > shoulder {
                light::line(vec2(x, shoulder), vec2(x, y1), 0.6 * m, fade(MOONLIT, 0.19 * alpha));
            }
        }
        let mut y = shoulder;
        while y < r.bottom().min(cut) {
            light::line(vec2(r.x + 2.0 * m, y), vec2(r.right() - 2.0 * m, y), 0.6 * m, fade(MOONLIT, 0.19 * alpha));
            y += step;
        }
    }
    let shoulder = r.y + r.w * 0.62;
    let floor = r.bottom() - 84.0 * m;
    // planks, the round window, the bale, the lantern on its chain, the basket, the floor: the real stall's layout
    for i in 1..7 {
        let x = r.x + r.w * i as f32 / 7.0;
        rose(
            vec2(x, shoulder - 30.0 * m * (1.0 - ((i as f32 - 3.5).abs() / 3.5))),
            vec2(x, floor),
            cut,
            m * 0.6,
            alpha,
        );
    }
    let wc = vec2(r.x + r.w * 0.24, shoulder - 6.0 * m);
    let circle: Vec<Vec2> = (0..=28).map(|i| wc + Vec2::from_angle(i as f32 / 28.0 * TAU) * 27.0 * m).collect();
    rose_poly(&circle, cut, m, alpha);
    rose(wc - vec2(27.0 * m, 0.0), wc + vec2(27.0 * m, 0.0), cut, m, alpha);
    rose(wc - vec2(0.0, 27.0 * m), wc + vec2(0.0, 27.0 * m), cut, m, alpha);
    let hb = Rect::new(r.right() - 96.0 * m, floor - 40.0 * m, 76.0 * m, 46.0 * m);
    rose_poly(
        &[hb.point(), vec2(hb.right(), hb.y), vec2(hb.right(), hb.bottom()), vec2(hb.x, hb.bottom()), hb.point()],
        cut,
        m,
        alpha,
    );
    for x in [0.3, 0.7] {
        rose(vec2(hb.x + hb.w * x, hb.y), vec2(hb.x + hb.w * x, hb.bottom()), cut, m, alpha);
    }
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    rose(vec2(lc.x, r.y + 20.0 * m), vec2(lc.x, lc.y - 25.0 * m), cut, m, alpha);
    rose_poly(
        &[
            lc + vec2(-12.0, -15.0) * m,
            lc + vec2(12.0, -15.0) * m,
            lc + vec2(12.0, 15.0) * m,
            lc + vec2(-12.0, 15.0) * m,
            lc + vec2(-12.0, -15.0) * m,
        ],
        cut,
        m,
        alpha,
    );
    rose_poly(&[lc + vec2(-17.0, -15.0) * m, lc + vec2(0.0, -27.0) * m, lc + vec2(17.0, -15.0) * m], cut, m, alpha);
    rose(vec2(r.x + 4.0 * m, floor), vec2(r.right() - 4.0 * m, floor), cut, m, alpha);
    let bc = vec2(r.right() - 64.0 * m, r.bottom() - 22.0 * m - 16.0 * m);
    rose_poly(
        &[
            bc + vec2(-30.0, 0.0) * m,
            bc + vec2(30.0, 0.0) * m,
            bc + vec2(23.0, 34.0) * m,
            bc + vec2(-23.0, 34.0) * m,
            bc + vec2(-30.0, 0.0) * m,
        ],
        cut,
        m,
        alpha,
    );
    // a dimension line under it all, as on the study's sheet
    let dy = r.bottom() - 12.0 * m;
    rose(vec2(r.x + 30.0 * m, dy), vec2(r.right() - 30.0 * m, dy), cut, m, alpha);
    for x in [r.x + 30.0 * m, r.right() - 30.0 * m] {
        rose(vec2(x, dy - 5.0 * m), vec2(x, dy + 5.0 * m), cut, m, alpha);
    }
}

// Where a horizontal slice intersects the closed lancet, including its left wall.
fn span(pts: &[Vec2], y: f32) -> Option<(f32, f32)> {
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    for (a, b) in pts.iter().zip(pts.iter().cycle().skip(1)) {
        if (a.y <= y) != (b.y <= y) {
            let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
            left = left.min(x);
            right = right.max(x);
        }
    }
    (left < right).then_some((left, right))
}

pub(super) fn draw(jw: &Jewels, r: Rect, pts: &[Vec2], build: &Build, now: f32, m: f32, calm: bool) {
    let cut = |fraction: f32| r.bottom() - r.h * fraction;
    let progress = build.progress(now);
    if calm {
        ghost(r, pts, cut(build.target()), m, 1.);
        ghost(r, pts, cut(build.from), m, 1. - ease((now - build.at) / SURGE));
        return;
    }
    let y = cut(progress);
    ghost(r, pts, y, m, 1.);
    let age = now - build.at;
    if build.paid != [false; 2] && (0.0..SURGE + 0.25).contains(&age) {
        let strength = ease(age / 0.09) * (1. - ease((age - SURGE + 0.08) / 0.30));
        if let Some((l, h)) = span(pts, y) {
            let (a, b) = (vec2(l, y), vec2(h, y));
            light::line(a, b, 9. * m, fade(STAR_GOLD, 0.18 * strength));
            light::line(a, b, 2.5 * m, fade(CREAM, strength));
            for i in 0..13 {
                let u = (age * 1.6 + jewel::hash(77, i)).fract();
                let p = a.lerp(b, 0.08 + 0.84 * jewel::hash(78, i)) - vec2(0., (4. + 23. * u) * m);
                icon::draw(Icon::Sparkle, p, (2. + 4. * (1. - u)) * m, fade(CREAM, strength * (1. - u)));
            }
        }
    }
    if build.target() == 1. {
        let flash = (1. - ((age - SURGE) / 0.25).abs()).max(0.);
        if flash > 0. {
            let apex = pts[16];
            jw.glow(apex, 60. * m, fade(STAR_GOLD, flash * 0.85));
            icon::draw(Icon::Sparkle, apex, (9. + 19. * flash) * m, fade(CREAM, flash));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_light_reaches_both_walls_below_the_arch_shoulders() {
        let _serial = crate::ui::local::serial();
        let arch = lancet_pts(Rect::new(52., 100., 286., 430.));
        assert_eq!(span(&arch, 420.), Some((52., 338.)));
    }
}
