//! Design prototype for #448 (branch design-par): the Barn grows. A learned blueprint wakes a rose locket; its home
//! shows as a ghost in rose lines in the hero and is built in place by swishing the materials up; the animal walks in
//! through the meadow door after the next focus and is named. Also: a golden egg kept to hatch, a shimmer arrival,
//! and starshine decor. SIGILS_SCREEN=barn SIGILS_BARN=build|fill|built|arrive|name|shimmer|golden|egg|hatch|decor
//! [SIGILS_BARN_F=0..1 for fill, arrive and egg].
use super::barn::{self, NAMES};
use super::place::{self, ease};
use super::*;
use coven_meta::barn::{Animal, Stall, SUN};

const ROSE_LINE: Color = Color::new(1.0, 0.62, 0.80, 1.0);
const PAPER: Color = Color::new(0.11, 0.13, 0.30, 1.0);
const PAPER_GRID: Color = Color::new(0.30, 0.34, 0.62, 0.35);
const GOLD: Color = Color::new(1.0, 0.82, 0.4, 1.0);

pub(crate) fn state() -> Option<String> {
    std::env::var("SIGILS_BARN").ok().filter(|v| !v.is_empty())
}
fn f() -> f32 {
    std::env::var("SIGILS_BARN_F").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5)
}

thread_local! {
    /// shimmer cow, golden egg, chick, shimmer chick, cow
    static ART: std::cell::OnceCell<[Texture2D; 5]> = const { std::cell::OnceCell::new() };
}
fn art(i: usize) -> Texture2D {
    ART.with(|a| a.get_or_init(|| [
        include_bytes!("../../art/barn/shimmer-cow.png").as_slice(),
        include_bytes!("../../art/barn/golden-egg.png").as_slice(),
        include_bytes!("../../art/barn/chick.png").as_slice(),
        include_bytes!("../../art/barn/shimmer-chick.png").as_slice(),
        include_bytes!("../../art/barn/cow.png").as_slice(),
    ].map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png))))[i].clone())
}
/// A picture `w` wide, its bottom centre at `foot`, cropped at `keep` of its height (to trim a painted ground).
fn pic(t: &Texture2D, foot: Vec2, w: f32, keep: f32, tint: Color) {
    let h = w * t.height() * keep / t.width();
    let source = Some(Rect::new(0.0, 0.0, t.width(), t.height() * keep));
    draw_texture_ex(t, foot.x - w / 2.0, foot.y - h, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source, ..Default::default() });
}

/// The stall's own animal, swapped for the prototype: nobody (not built yet / empty), walking in, or shimmer.
/// True when it drew (or hid) the animal itself.
pub(crate) fn beast(jw: &Jewels, who: Animal, foot: Vec2, w: f32, now: f32) -> bool {
    let Some(st) = state() else { return false };
    let m = w / 190.0;
    match (st.as_str(), who) {
        ("build" | "fill" | "built", Animal::Cow) => true,
        ("arrive" | "name", Animal::Cow) => {
            // walking in from the right edge, a little bob in each step
            let u = if st == "arrive" { f() } else { 1.0 };
            let at = foot + vec2((1.0 - ease(u)) * 150.0 * m, -((now * 7.0).sin().abs() * 6.0 * m) * (1.0 - u.powi(4)));
            for j in 0..4 {
                let q = vec2(at.x + 30.0 * m + j as f32 * 30.0 * m, foot.y - 2.0 * m + (j % 2) as f32 * 6.0 * m);
                if q.x < foot.x + 150.0 * m {
                    draw_ellipse(q.x, q.y, 4.0 * m, 2.0 * m, 0.0, fade(BALE_BAND, 0.35 * (1.0 - u * 0.8)));
                }
            }
            draw_ellipse(at.x, at.y - 4.0 * m, 82.0 * m, 12.0 * m, 0.0, fade(BLACK, 0.22));
            barn::beast(who, at, w, 0.0, 0.0, 1.0);
            true
        }
        ("shimmer", Animal::Cow) => {
            jw.glow(foot - vec2(0.0, 80.0 * m), 130.0 * m, fade(Color::new(0.85, 0.75, 1.0, 1.0), 0.35 + 0.1 * (now * 2.0).sin()));
            draw_ellipse(foot.x, foot.y - 4.0 * m, 82.0 * m, 12.0 * m, 0.0, fade(BLACK, 0.22));
            pic(&art(0), foot, w, 0.78, WHITE);
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU + now * 0.4;
                let q = foot - vec2(0.0, 80.0 * m) + vec2(a.cos() * 1.1, a.sin() * 0.8) * (95.0 + 10.0 * (now * 2.0 + i as f32).sin()) * m;
                jewel::sparkle(q, (5.0 + 3.0 * (now * 3.0 + i as f32).sin()) * m, now * 40.0, if i % 3 == 0 { GOLD } else { WHITE });
            }
            true
        }
        _ => false,
    }
}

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
fn rose(a: Vec2, b: Vec2, cut: f32, m: f32) {
    if a.y > cut && b.y > cut {
        return;
    }
    let (a, b) = if a.y > cut { (a.lerp(b, (a.y - cut) / (a.y - b.y)), b) } else if b.y > cut { (a, b.lerp(a, (b.y - cut) / (b.y - a.y))) } else { (a, b) };
    draw_line(a.x, a.y, b.x, b.y, 5.0 * m, fade(ROSE_LINE, 0.15));
    draw_line(a.x, a.y, b.x, b.y, 1.6 * m, ROSE_LINE);
}
fn rose_poly(p: &[Vec2], cut: f32, m: f32) {
    p.windows(2).for_each(|w| rose(w[0], w[1], cut, m));
}

/// The ghost of the cow's stall in rose blueprint lines over navy paper, above `cut` (the part still unbuilt).
fn ghost(jw: &Jewels, r: Rect, cut: f32, m: f32, now: f32) {
    let pts = lancet_pts(r);
    let part = above(&pts, cut);
    if part.len() >= 3 {
        let c = part.iter().copied().sum::<Vec2>() / part.len() as f32;
        let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, PAPER);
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
                draw_line(x, shoulder, x, y1, 0.6 * m, PAPER_GRID);
            }
        }
        let mut y = shoulder;
        while y < r.bottom().min(cut) {
            draw_line(r.x + 2.0 * m, y, r.right() - 2.0 * m, y, 0.6 * m, PAPER_GRID);
            y += step;
        }
    }
    let shoulder = r.y + r.w * 0.62;
    let floor = r.bottom() - 84.0 * m;
    // planks, the round window, the bale, the lantern on its chain, the basket, the floor: the real stall's layout
    for i in 1..7 {
        let x = r.x + r.w * i as f32 / 7.0;
        rose(vec2(x, shoulder - 30.0 * m * (1.0 - ((i as f32 - 3.5).abs() / 3.5))), vec2(x, floor), cut, m * 0.6);
    }
    let wc = vec2(r.x + r.w * 0.24, shoulder - 6.0 * m);
    let circle: Vec<Vec2> = (0..=28).map(|i| wc + Vec2::from_angle(i as f32 / 28.0 * TAU) * 27.0 * m).collect();
    rose_poly(&circle, cut, m);
    rose(wc - vec2(27.0 * m, 0.0), wc + vec2(27.0 * m, 0.0), cut, m);
    rose(wc - vec2(0.0, 27.0 * m), wc + vec2(0.0, 27.0 * m), cut, m);
    let hb = Rect::new(r.right() - 96.0 * m, floor - 40.0 * m, 76.0 * m, 46.0 * m);
    rose_poly(&[hb.point(), vec2(hb.right(), hb.y), vec2(hb.right(), hb.bottom()), vec2(hb.x, hb.bottom()), hb.point()], cut, m);
    for x in [0.3, 0.7] {
        rose(vec2(hb.x + hb.w * x, hb.y), vec2(hb.x + hb.w * x, hb.bottom()), cut, m);
    }
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    rose(vec2(lc.x, r.y + 20.0 * m), vec2(lc.x, lc.y - 25.0 * m), cut, m);
    rose_poly(&[lc + vec2(-12.0, -15.0) * m, lc + vec2(12.0, -15.0) * m, lc + vec2(12.0, 15.0) * m, lc + vec2(-12.0, 15.0) * m, lc + vec2(-12.0, -15.0) * m], cut, m);
    rose_poly(&[lc + vec2(-17.0, -15.0) * m, lc + vec2(0.0, -27.0) * m, lc + vec2(17.0, -15.0) * m], cut, m);
    rose(vec2(r.x + 4.0 * m, floor), vec2(r.right() - 4.0 * m, floor), cut, m);
    let bc = vec2(r.right() - 64.0 * m, r.bottom() - 22.0 * m - 16.0 * m);
    rose_poly(&[bc + vec2(-30.0, 0.0) * m, bc + vec2(30.0, 0.0) * m, bc + vec2(23.0, 34.0) * m, bc + vec2(-23.0, 34.0) * m, bc + vec2(-30.0, 0.0) * m], cut, m);
    // a dimension line under it all, as on the study's sheet
    let dy = r.bottom() - 12.0 * m;
    rose(vec2(r.x + 30.0 * m, dy), vec2(r.right() - 30.0 * m, dy), cut, m);
    for x in [r.x + 30.0 * m, r.right() - 30.0 * m] {
        rose(vec2(x, dy - 5.0 * m), vec2(x, dy + 5.0 * m), cut, m);
    }
    // whoever it's for, a faint rose ghost where they'll stand
    let foot = vec2(r.center().x - 22.0 * m, floor + 30.0 * m);
    let _ = (jw, foot, now); // no ghost of the animal: who moves in stays a little surprise
}

/// One material the home still needs, hanging in a bubble: its picture, and `have` of `need` as a ring.
fn need(jw: &Jewels, c: Vec2, what: usize, have: u32, need: u32, m: f32, now: f32) {
    let full = have >= need;
    jw.glow(c, 34.0 * m, fade(if full { GOLD } else { ROSE_LINE }, 0.25));
    draw_circle(c.x, c.y, 24.0 * m, fade(OUTLINE, 0.9));
    draw_circle_lines(c.x, c.y, 24.0 * m, 1.4 * m, fade(SILVER_PALE, 0.7));
    item(jw, what, c, 26.0 * m, now);
    draw_arc(c.x, c.y, 40, 27.0 * m, -90.0, 2.4 * m, 360.0 * (have as f32 / need as f32).min(1.0), if full { GOLD } else { ROSE_LINE });
    let label = if full { "\u{2713}".to_string() } else { format!("{have}/{need}") };
    text(Style::Small.px(11.0 * m).tint(if full { GOLD } else { CREAM }), &label, c + vec2(0.0, 40.0 * m), 0.5);
}

/// The materials: 0 hay (a little bale), 1 sun mana, 2 a starshine lantern, 3 bunting, 4 a star rug, 5 wall paint.
fn item(jw: &Jewels, what: usize, c: Vec2, s: f32, now: f32) {
    let m = s / 26.0;
    match what {
        0 => {
            let hb = Rect::new(c.x - 16.0 * m, c.y - 10.0 * m, 32.0 * m, 20.0 * m);
            rrect_fill(Rect::new(hb.x - 1.5 * m, hb.y - 1.5 * m, hb.w + 3.0 * m, hb.h + 3.0 * m), 5.0 * m, |_| OUTLINE);
            rrect_fill(hb, 4.0 * m, |u| mix(BALE_TOP, BRASS, u));
            for x in [0.3, 0.7] {
                draw_line(hb.x + hb.w * x, hb.y, hb.x + hb.w * x, hb.bottom(), 1.6 * m, BALE_BAND);
            }
        }
        1 => {
            jw.glow(c, 18.0 * m, fade(LIGHT[SUN as usize], 0.4));
            jw.draw(SUN, c, 11.0 * m, now, 0, Pose::default());
        }
        2 => {
            jw.glow(c, 16.0 * m, fade(ROSE_LINE, 0.6));
            rrect_fill(Rect::new(c.x - 7.0 * m, c.y - 8.0 * m, 14.0 * m, 17.0 * m), 3.0 * m, |_| mix(ROSE_LINE, WHITE, 0.3));
            draw_triangle(c + vec2(-10.0, -8.0) * m, c + vec2(10.0, -8.0) * m, c + vec2(0.0, -16.0) * m, SILVER);
        }
        3 => {
            for j in 0..4 {
                let x = c.x - 15.0 * m + j as f32 * 10.0 * m;
                draw_triangle(vec2(x - 4.5 * m, c.y - 6.0 * m), vec2(x + 4.5 * m, c.y - 6.0 * m), vec2(x, c.y + 6.0 * m), GEMS[[0, 2, 4, 5][j]]);
            }
            draw_line(c.x - 20.0 * m, c.y - 7.0 * m, c.x + 20.0 * m, c.y - 7.0 * m, 1.2 * m, CREAM);
        }
        4 => {
            draw_ellipse(c.x, c.y + 2.0 * m, 18.0 * m, 8.0 * m, 0.0, Color::new(0.45, 0.35, 0.75, 1.0));
            icon::draw(Icon::Sparkle, c + vec2(0.0, 1.0 * m), 10.0 * m, GOLD);
        }
        _ => {
            for (j, col) in [Color::new(0.55, 0.75, 0.95, 1.0), Color::new(0.95, 0.7, 0.8, 1.0), Color::new(0.75, 0.9, 0.7, 1.0)].iter().enumerate() {
                draw_circle(c.x - 10.0 * m + j as f32 * 10.0 * m, c.y + (j % 2) as f32 * 4.0 * m, 7.0 * m, *col);
            }
        }
    }
}

/// The picker's lockets: Pip, then the cow's slot (a rose blueprint, then her own), then the meadow door.
fn row(jw: &Jewels, k: &Mock, st: &str, now: f32) {
    let m = k.m;
    let hen_pick = matches!(st, "golden" | "egg" | "hatch" | "decor" | "quicken" | "rain" | "capped");
    let c = lockets(k, 0);
    let r = if hen_pick { 29.0 } else { 25.0 } * m;
    Locket::new(c, r, SUN as usize).ring(hen_pick).draw(jw, &|c| barn::beast(Animal::Hen, c + vec2(0.0, r * 0.45), r * 1.2, 0.0, 0.0, 1.0));
    place::caption(c, r, NAMES[0], hen_pick, 1.0, m);
    let c = lockets(k, 1);
    let r = if hen_pick { 25.0 } else { 29.0 } * m;
    match st {
        "build" | "fill" => {
            Locket::new(c, r, Gem::ROSE).ring(true).draw(jw, &|c| {
                draw_rectangle(c.x - r * 0.62, c.y + r * 0.18, r * 1.24, r * 0.34, PAPER);
                for x in [c.x - r * 0.62, c.x + r * 0.62] {
                    draw_circle(x, c.y + r * 0.35, r * 0.18, GEMS[Gem::ROSE]);
                }
                barn::beast(Animal::Cow, c + vec2(0.0, r * 0.2), r * 1.15, 0.0, 0.0, 0.9);
            });
            place::progress_ring(c, r, Gem::ROSE, if st == "fill" { f() } else { 0.0 }, m);
            place::caption(c, r, "stall", true, 1.0, m);
        }
        "built" => {
            Locket::new(c, r, SUN as usize).ring(true).draw(jw, &|c| icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, 18.0 * m, CREAM));
            place::caption(c, r, "after focus", true, 1.0, m);
        }
        _ => {
            let shimmer = st == "shimmer";
            Locket::new(c, r, if shimmer { Gem::VIOLET } else { SUN as usize }).ring(!hen_pick).lit(!hen_pick).draw(jw, &|c| {
                if shimmer {
                    pic(&art(0), c + vec2(0.0, r * 0.45), r * 1.2, 0.83, WHITE);
                } else {
                    barn::beast(Animal::Cow, c + vec2(0.0, r * 0.45), r * 1.2, 0.0, 0.0, 1.0);
                }
            });
            let name = if st == "arrive" || st == "name" { "?" } else { NAMES[1] };
            place::caption(c, r, name, !hen_pick, 1.0, m);
        }
    }
    // the meadow door: it glows gold the evening someone is on their way, and while they walk in
    let c = lockets(k, 2);
    let warm = matches!(st, "built" | "arrive" | "shimmer");
    if warm {
        jw.glow(c, 52.0 * m, fade(GOLD, 0.35 + 0.12 * (now * 2.2).sin()));
    }
    barn::door(jw, k, c, 25.0 * m, now);
}

pub(crate) fn draw(jw: &Jewels) -> Option<Event> {
    let st = state()?;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let back = header(jw, &k, "the barn", true, Some((SUN, 12)));
    barn::lights(&k, now);
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    let hen = matches!(st.as_str(), "golden" | "egg" | "hatch" | "decor" | "quicken" | "rain" | "capped");
    let who = if hen { Animal::Hen } else { Animal::Cow };
    let quick = matches!(st.as_str(), "quicken" | "rain" | "capped");
    let lit = Stall { lit: if st == "build" || st == "fill" || st == "built" { 0 } else { 1 }, done_min: if quick { 5 } else { 20 }, basket: if st == "golden" { 1 } else { 0 } };
    let fv = f();
    match st.as_str() {
        "build" => {
            // the stall's ghost: rose lines on navy blueprint paper, the shape of the stall that will be
            let pts = lancet_pts(big);
            jw.glow(big.center(), big.w, fade(ROSE_LINE, 0.18));
            ghost(jw, big, big.bottom() + 1.0, m, now);
            place::hero_frame(jw, &pts, Gem::ROSE, m, now);
        }
        "fill" => {
            // built from the floor up: real wood and straw below the line of light, blueprint above it
            barn::stall(jw, &k, big, who, lit, 0, None, 9.0, now);
            let cut = big.bottom() - (big.h - 10.0 * m) * fv;
            ghost(jw, big, cut, m, now);
            let pts = lancet_pts(big);
            let edge: Vec<f32> = pts.windows(2).filter(|w| (w[0].y - cut) * (w[1].y - cut) <= 0.0 && w[0].y != w[1].y).map(|w| w[0].x + (w[1].x - w[0].x) * (cut - w[0].y) / (w[1].y - w[0].y)).collect();
            let (x0, x1) = (edge.iter().cloned().fold(f32::MAX, f32::min), edge.iter().cloned().fold(f32::MIN, f32::max));
            if x0 < x1 {
                jw.glow(vec2((x0 + x1) / 2.0, cut), (x1 - x0) * 0.6, fade(GOLD, 0.35));
                draw_line(x0, cut, x1, cut, 3.0 * m, fade(CREAM, 0.95));
                for i in 0..9 {
                    let x = x0 + (x1 - x0) * jewel::hash(901, i);
                    let rise = (now * 0.8 + jewel::hash(902, i)).fract();
                    jewel::sparkle(vec2(x, cut - rise * 26.0 * m), 5.0 * m * (1.0 - rise), 0.0, if i % 3 == 0 { GOLD } else { WHITE });
                }
            }
            place::hero_frame(jw, &pts, Gem::ROSE, m, now);
        }
        _ => {
            barn::stall(jw, &k, big, who, lit, 0, None, 9.0, now);
        }
    }
    // what each state adds over the hero
    let floor = big.bottom() - 84.0 * m;
    match st.as_str() {
        "build" | "fill" => {
            let (hay, sun) = if st == "fill" { (5, 2) } else { (0, 0) };
            need(jw, vec2(big.center().x - 40.0 * m, floor + 10.0 * m), 0, hay, 5, m, now);
            need(jw, vec2(big.center().x + 40.0 * m, floor + 10.0 * m), 1, sun, 6, m, now);
        }
        "golden" => {
            // a golden egg in the basket: it rises out, glowing, and waits for where it goes
            let c = vec2(big.right() - 64.0 * m, big.y + big.h * 0.62);
            jw.glow(c, 50.0 * m, fade(GOLD, 0.5 + 0.1 * (now * 2.5).sin()));
            pic(&art(1), c + vec2(0.0, 26.0 * m), 46.0 * m, 0.8, WHITE);
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU + now;
                jewel::sparkle(c + Vec2::from_angle(a) * 40.0 * m, 4.0 * m, 0.0, GOLD);
            }
        }
        "egg" | "hatch" => {
            // the kept egg in a straw nest at the front left, with its own ring of focus minutes
            let c = vec2(big.x + 52.0 * m, floor + 44.0 * m);
            draw_ellipse(c.x, c.y + 10.0 * m, 30.0 * m, 9.0 * m, 0.0, OUTLINE);
            draw_ellipse(c.x, c.y + 9.0 * m, 28.0 * m, 7.5 * m, 0.0, BALE_TOP);
            for j in 0..10 {
                let a = j as f32 / 10.0 * TAU;
                let p = c + vec2(a.cos() * 24.0, 9.0 + a.sin() * 6.0) * m;
                draw_line(p.x - 4.0 * m, p.y, p.x + 4.0 * m, p.y - 2.0 * m, 1.2 * m, BALE_BAND);
            }
            if st == "egg" {
                jw.glow(c - vec2(0.0, 10.0 * m), 34.0 * m, fade(GOLD, 0.45));
                pic(&art(1), c + vec2(0.0, 10.0 * m), 44.0 * m, 0.8, WHITE);
                let ring = c - vec2(0.0, 16.0 * m);
                for i in 0..20 {
                    let p = ring + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 20.0) * 40.0 * m;
                    let on = (i as f32 + 0.5) / 20.0 <= fv;
                    draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, if on { GOLD } else { fade(DIM_VIOLET, 0.8) });
                }
            } else {
                // hatched: two shell halves, the chick between them, sparkles
                jw.glow(c - vec2(0.0, 16.0 * m), 46.0 * m, fade(GOLD, 0.4));
                pic(&art(2), c + vec2(0.0, 10.0 * m), 66.0 * m, 0.86, WHITE);
                for i in 0..8 {
                    let a = i as f32 / 8.0 * TAU + now * 0.5;
                    jewel::sparkle(c - vec2(0.0, 16.0 * m) + Vec2::from_angle(a) * 40.0 * m, 4.5 * m, 0.0, if i % 2 == 0 { GOLD } else { WHITE });
                }
            }
        }
        "decor" => {
            // bunting along the shoulder and a rose lantern glow: what the tray's starshine buys
            let y = big.y + big.w * 0.40;
            for j in 0..9 {
                let x = big.x + 34.0 * m + j as f32 * (big.w - 68.0 * m) / 8.0;
                let sag = 8.0 * m * ((j as f32 / 8.0) * std::f32::consts::PI).sin();
                draw_triangle(vec2(x - 9.0 * m, y + sag), vec2(x + 9.0 * m, y + sag), vec2(x, y + sag + 16.0 * m), GEMS[[0, 2, 4, 5][j % 4]]);
            }
            let pts: Vec<Vec2> = (0..=16).map(|i| vec2(big.x + 26.0 * m + i as f32 * (big.w - 52.0 * m) / 16.0, y + 8.0 * m * ((i as f32 / 16.0) * std::f32::consts::PI).sin())).collect();
            pts.windows(2).for_each(|w| draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.4 * m, CREAM));
            jw.glow(vec2(big.center().x, big.y + 92.0 * m), 60.0 * m, fade(ROSE_LINE, 0.45));
        }
        _ => {}
    }
    // #450 quicken: the rain cloud by the lantern; hold it and sky rain knocks minutes off, never past half
    let rain_min = match st.as_str() { "rain" => 8.0, "capped" => 12.5, _ => 0.0 };
    if quick {
        let lc = vec2(big.center().x, big.y + 92.0 * m);
        let total = Animal::Hen.minutes() as f32;
        for i in 0..24 {
            let u = (i as f32 + 0.5) / 24.0;
            if u > 5.0 / total && u <= (5.0 + rain_min) / total {
                let p = lc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 24.0) * 34.0 * m;
                draw_circle(p.x, p.y, 4.2 * m, fade(GEMS[Gem::SKY], 0.3));
                draw_circle(p.x, p.y, 2.4 * m, mix(GEMS[Gem::SKY], WHITE, 0.3));
            }
        }
        let cc = lc + vec2(84.0 * m, 18.0 * m);
        let raining = st == "rain";
        if raining {
            for j in 0..10 {
                let u = (now * 1.8 + jewel::hash(960, j)).fract();
                let x = cc.x - 30.0 * m + jewel::hash(961, j) * 50.0 * m;
                let q = vec2(x, cc.y + 14.0 * m).lerp(vec2(lc.x + 30.0 * m + (x - cc.x) * 0.3, lc.y + 10.0 * m), u);
                draw_line(q.x, q.y, q.x - 2.0 * m, q.y + 7.0 * m, 1.6 * m, fade(mix(GEMS[Gem::SKY], WHITE, 0.4), 0.9 * (1.0 - u * 0.4)));
            }
        }
        super::pot_sheet::rain_cloud(jw, cc, 0.42 * m, GEMS[Gem::SKY], raining, now);
        // what she has to pour, under the cloud: the sky rune and a count
        let n = match st.as_str() { "rain" => 8, "capped" => 6, _ => 12 };
        let tag = cc + vec2(0.0, 34.0 * m);
        jw.draw(Gem::SKY as u8, tag - vec2(10.0 * m, 0.0), 8.0 * m, now, 0, Pose::default());
        text(Style::Label.px(13.0 * m).tint(WHITE), &n.to_string(), tag + vec2(8.0 * m, 5.0 * m), 0.5);
        if st == "quicken" {
            // a ghost hold on the cloud: a finger resting, rings swelling out of it
            let u = (now % 1.6) / 1.6;
            draw_circle_lines(cc.x, cc.y, (10.0 + 26.0 * u) * m, 2.0 * m, fade(WHITE, 0.7 * (1.0 - u)));
            draw_circle(cc.x, cc.y, 7.0 * m, fade(WHITE, 0.5));
        }
    }
    // a thought bubble for the arrival and the naming
    let bubble = match st.as_str() {
        "arrive" => Some("someone found the stall!"),
        "shimmer" => Some("oh! they shimmer!"),
        "name" => Some("what's their name?"),
        "hatch" => Some("a chick!!"),
        "capped" => Some("half is the most rain can do \u{2728}"),
        _ => None,
    };
    if let Some(b) = bubble {
        if !bubble_up() {
            tell(b, vec2(big.center().x, big.y + big.h * 0.5)); // the Barn's own thought bubble
        }
    }
    // the plaque, or the naming chips
    if st == "name" {
        let names = ["Clover", "Biscuit", "Moonmilk"];
        for (i, n) in names.iter().enumerate() {
            let c = k.p(80.0 + i as f32 * 98.0, 566.0);
            let w = measure(Style::Speech.px(16.0 * m), n) + 26.0 * m;
            let r = Rect::new(c.x - w / 2.0, c.y - 15.0 * m, w, 30.0 * m);
            rrect_fill(Rect::new(r.x - 2.0 * m, r.y - 2.0 * m, r.w + 4.0 * m, r.h + 4.0 * m), 16.0 * m, |_| if i == 0 { GOLD } else { OUTLINE });
            rrect_fill(r, 14.0 * m, |u| mix(PARCHMENT, SIGN_FOOT, u));
            text(Style::Speech.px(16.0 * m).tint(PLUM), n, c + vec2(0.0, 6.0 * m), 0.5);
        }
        text(Style::Caption.px(12.0 * m).tint(LABEL), "or write your own \u{270e}", k.p(195.0, 604.0), 0.5);
    } else {
        let (name, line) = match st.as_str() {
            "build" => ("cow stall", "5 hay \u{b7} 6 sun".to_string()),
            "fill" => ("cow stall", "building\u{2026}".to_string()),
            "built" => ("cow stall", "someone comes after your next focus".to_string()),
            "arrive" => ("new friend!", "they walked in from the meadow".to_string()),
            "shimmer" => ("shimmer cow!", "kept in your herbarium".to_string()),
            "golden" => ("golden egg!", "hatch it, or cook it".to_string()),
            "egg" => ("golden egg", format!("{} focused min to hatch", (100.0 * (1.0 - fv)).round())),
            "hatch" => ("Pip's chick", "grows into a second hen".to_string()),
            "quicken" | "rain" | "capped" => ("Pip", format!("egg in {} min", (20.0 - rain_min).ceil())),
            _ => ("Pip's coop", "make it yours".to_string()),
        };
        place::plaque(big, name, &line, m);
    }
    row(jw, &k, &st, now);
    // the bottom: a tray of materials to swish up, a choice for the golden egg, the decor tray, or nothing
    match st.as_str() {
        "build" | "fill" => {
            let target = k.r(52.0, 100.0, 286.0, 430.0);
            let counts = ["hay \u{b7} 7", "sun \u{b7} 12"];
            swish::tray(jw, &k, 41, 2, target, &|_| true, &|i, c, a, held| {
                item(jw, i, c, 30.0 * m * if held { 1.0 } else { a.max(0.01) }, now);
                if !held && a > 0.0 {
                    text(Style::Small.px(11.0 * m).tint(CREAM), counts[i], c + vec2(0.0, 50.0 * m), 0.5);
                }
            });
            if st == "build" {
                // the ghost finger: from the hay up into the stall
                let u = ((now % 3.0) / 1.4).min(1.0);
                let p = k.p(90.0, 752.0).lerp(k.p(155.0, 440.0), ease(u));
                if u < 1.0 {
                    jw.glow(p, 18.0 * m, fade(LAMP, 0.5 * (1.0 - u)));
                    draw_circle(p.x, p.y, 7.0 * m, fade(WHITE, 0.6 * (1.0 - u)));
                }
            }
        }
        "built" => {
            place::plate(jw, &k, "start a focus", Gem::VIOLET, 9.0);
        }
        "golden" => {
            // two plates: the nest (hatch) and the pantry (cook)
            let w = 168.0;
            Plate::new(k.r(20.0, 736.0, w, 52.0), "hatch it", SUN as usize).draw(jw);
            Plate::new(k.r(202.0, 736.0, w, 52.0), "to the pantry", Gem::MINT).draw(jw);
        }
        "decor" => {
            let names = ["rose lantern", "bunting", "star rug", "wall paint"];
            let target = k.r(52.0, 100.0, 286.0, 430.0);
            swish::tray(jw, &k, 42, names.len(), target, &|_| true, &|i, c, a, held| {
                item(jw, i + 2, c, 30.0 * m * if held { 1.0 } else { a.max(0.01) }, now);
                if !held && a > 0.0 {
                    text(Style::Small.px(11.0 * m).tint(CREAM), names[i], c + vec2(0.0, 50.0 * m), 0.5);
                    icon::draw(Icon::Sparkle, c + vec2(-12.0 * m, 64.0 * m), 9.0 * m, GOLD);
                    text(Style::Small.px(10.0 * m).tint(GOLD), "20", c + vec2(4.0 * m, 68.0 * m), 0.5);
                }
            });
        }
        _ => {}
    }
    back.then_some(Event::Back)
}
