//! Design prototype for #577 (branch design-par): the study in the House attic. Pink mana fills a test tube to start
//! a study, then the blueprint on the desk draws itself in rose light as focus minutes pass.
//! SIGILS_SCREEN=house SIGILS_RES=pick|pour|draw|done [SIGILS_RES_F=0..1 for draw].
use super::*;
use super::place;
use std::f32::consts::PI;

const ROSE_LINE: Color = Color::new(1.0, 0.62, 0.80, 1.0);
const PAPER: Color = Color::new(0.11, 0.13, 0.30, 1.0);
const PAPER_GRID: Color = Color::new(0.30, 0.34, 0.62, 0.35);
const ATTIC_TOP: Color = Color::new(0.16, 0.10, 0.26, 1.0);
const ATTIC_LOW: Color = Color::new(0.24, 0.14, 0.30, 1.0);
const DESK: Color = Color::new(0.36, 0.22, 0.24, 1.0);
const DESK_TOP: Color = Color::new(0.50, 0.32, 0.30, 1.0);

pub(crate) fn state() -> Option<String> {
    std::env::var("SIGILS_RES").ok().filter(|v| !v.is_empty())
}

thread_local! {
    static ART: std::cell::OnceCell<[Texture2D; 4]> = const { std::cell::OnceCell::new() };
}
/// The four homes' animals, for the blueprint scrolls: hen, cow, bees, cloud sheep.
fn animal(i: usize) -> Texture2D {
    ART.with(|a| a.get_or_init(|| [
        include_bytes!("../../art/barn/hen.png").as_slice(),
        include_bytes!("../../art/barn/cow.png").as_slice(),
        include_bytes!("../../art/barn/hive.png").as_slice(),
        include_bytes!("../../art/barn/sheep.png").as_slice(),
    ].map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png))))[i].clone())
}
fn pic(t: &Texture2D, c: Vec2, h: f32, a: f32) {
    let w = h * t.width() / t.height();
    draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}

/// The coop's blueprint, as strokes in the paper's 0..1 box: walls, roof, door, round window, the roost inside,
/// a nest box, and a dimension line with its ticks, the way a real blueprint is labelled.
fn coop() -> Vec<(Vec2, Vec2)> {
    let v = vec2;
    let mut s = vec![
        (v(0.22, 0.86), v(0.78, 0.86)), (v(0.78, 0.86), v(0.78, 0.46)), (v(0.78, 0.46), v(0.22, 0.46)), (v(0.22, 0.46), v(0.22, 0.86)),
        (v(0.16, 0.48), v(0.50, 0.18)), (v(0.50, 0.18), v(0.84, 0.48)),
        (v(0.44, 0.86), v(0.44, 0.66)), (v(0.44, 0.66), v(0.56, 0.66)), (v(0.56, 0.66), v(0.56, 0.86)),
        (v(0.28, 0.58), v(0.40, 0.58)), (v(0.62, 0.74), v(0.74, 0.74)), (v(0.62, 0.74), v(0.62, 0.84)), (v(0.74, 0.74), v(0.74, 0.84)),
        (v(0.22, 0.93), v(0.78, 0.93)), (v(0.22, 0.90), v(0.22, 0.96)), (v(0.78, 0.90), v(0.78, 0.96)),
    ];
    // the round window under the roof's peak, as a ring of short strokes
    let (wc, wr) = (v(0.50, 0.34), 0.06);
    for i in 0..16 {
        let (a0, a1) = (i as f32 / 16.0 * TAU, (i + 1) as f32 / 16.0 * TAU);
        s.push((wc + Vec2::from_angle(a0) * wr, wc + Vec2::from_angle(a1) * wr));
    }
    s
}

/// The blueprint paper `r` with its first `f` of the coop's strokes drawn in rose light, a pen of light at the tip.
fn blueprint(jw: &Jewels, r: Rect, f: f32, done: bool, m: f32, now: f32) {
    draw_rectangle(r.x - 2.0 * m, r.y + 3.0 * m, r.w + 4.0 * m, r.h, fade(BLACK, 0.3));
    draw_rectangle(r.x, r.y, r.w, r.h, PAPER);
    let step = r.w / 12.0;
    for i in 1..12 {
        let x = r.x + i as f32 * step;
        draw_line(x, r.y, x, r.bottom(), 0.6 * m, PAPER_GRID);
    }
    for j in 1..((r.h / step) as usize + 1) {
        let y = r.y + j as f32 * step;
        if y < r.bottom() {
            draw_line(r.x, y, r.right(), y, 0.6 * m, PAPER_GRID);
        }
    }
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.4 * m, fade(SILVER, 0.6));
    let segs = coop();
    let at = |p: Vec2| vec2(r.x + p.x * r.w, r.y + p.y * r.h);
    let total: f32 = segs.iter().map(|(a, b)| (at(*b) - at(*a)).length()).sum();
    let mut left = total * f.clamp(0.0, 1.0);
    if done {
        jw.glow(r.center(), r.w * 0.8, fade(ROSE_LINE, 0.18 + 0.05 * (now * 2.0).sin()));
    }
    let mut tip = None;
    for (a, b) in segs {
        let (a, b) = (at(a), at(b));
        let len = (b - a).length();
        if left <= 0.0 {
            break;
        }
        let e = if left >= len { b } else { a + (b - a) * (left / len) };
        draw_line(a.x, a.y, e.x, e.y, 3.2 * m, fade(ROSE_LINE, 0.25));
        draw_line(a.x, a.y, e.x, e.y, 1.4 * m, ROSE_LINE);
        tip = Some(e);
        left -= len;
    }
    if let (Some(p), false) = (tip, done) {
        jw.glow(p, 14.0 * m, fade(ROSE_LINE, 0.9));
        jewel::sparkle(p, 6.0 * m, now * 90.0, WHITE);
    }
}

/// A test tube in its rack at `c` (its centre), `h` tall, filled `f` with rose mana; bubbles rise while `busy`.
fn tube(jw: &Jewels, c: Vec2, h: f32, f: f32, busy: bool, m: f32, now: f32) {
    let w = h * 0.26;
    let r = Rect::new(c.x - w / 2.0, c.y - h / 2.0, w, h);
    let bottom = r.bottom() - w / 2.0;
    if f > 0.0 {
        jw.glow(vec2(c.x, bottom - h * 0.2 * f), w * 1.6, fade(GEMS[Gem::ROSE], 0.45));
        let top = bottom - (h - w * 0.9) * f;
        draw_rectangle(r.x + 2.0 * m, top, w - 4.0 * m, bottom - top, fade(GEMS[Gem::ROSE], 0.85));
        draw_circle(c.x, bottom, w / 2.0 - 2.0 * m, fade(GEMS[Gem::ROSE], 0.85));
        draw_line(r.x + 2.0 * m, top, r.right() - 2.0 * m, top, 1.4 * m, fade(WHITE, 0.7));
        if busy {
            for i in 0..4 {
                let u = (now * 0.5 + jewel::hash(530, i)).fract();
                let y = bottom - u * (bottom - top);
                draw_circle_lines(c.x + (jewel::hash(531, i) - 0.5) * w * 0.5, y, 1.6 * m, 0.8 * m, fade(WHITE, 0.8 * (1.0 - u)));
            }
        }
    }
    // the glass: two sides, a round foot, a lip
    draw_line(r.x, r.y, r.x, bottom, 1.6 * m, fade(SILVER, 0.9));
    draw_line(r.right(), r.y, r.right(), bottom, 1.6 * m, fade(SILVER, 0.9));
    draw_arc(c.x, bottom, 24, w / 2.0, 0.0, 1.6 * m, 180.0, fade(SILVER, 0.9));
    draw_line(r.x - 3.0 * m, r.y, r.right() + 3.0 * m, r.y, 2.0 * m, SILVER);
    draw_line(r.x + w * 0.25, r.y + 6.0 * m, r.x + w * 0.25, bottom - 4.0 * m, 1.0 * m, fade(WHITE, 0.35));
}

/// The attic in the arch `r`: a round window with the moon, the slope of the roof, the desk, the rack and the paper.
fn attic(jw: &Jewels, k: &Mock, r: Rect, paper: Option<(f32, bool)>, tubes: [f32; 2], busy: bool, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    place::hero_fill(r, &pts, |p| mix(ATTIC_TOP, ATTIC_LOW, ((p.y - r.y) / r.h).clamp(0.0, 1.0)));
    // rafters
    for i in 0..5 {
        let x = r.x + r.w * (0.1 + 0.2 * i as f32);
        draw_line(x, r.y + r.h * 0.35, x, r.bottom() - 4.0 * m, 1.0 * m, fade(SILVER, 0.08));
    }
    // the round attic window, top left, the moon in it
    let wc = vec2(r.x + 86.0 * m, r.y + r.h * 0.27);
    let night = Color::new(0.07, 0.07, 0.22, 1.0);
    draw_circle(wc.x, wc.y, 34.0 * m, night);
    draw_circle(wc.x + 10.0 * m, wc.y - 8.0 * m, 8.0 * m, Color::new(1.0, 0.95, 0.8, 1.0));
    draw_circle(wc.x + 14.0 * m, wc.y - 11.0 * m, 7.0 * m, night);
    for i in 0..5 {
        let q = wc + vec2((jewel::hash(540, i) - 0.5) * 50.0 * m, (jewel::hash(541, i) - 0.5) * 50.0 * m);
        if q.distance(wc) < 28.0 * m {
            draw_circle(q.x, q.y, 0.9 * m, fade(WHITE, 0.7));
        }
    }
    draw_circle_lines(wc.x, wc.y, 34.0 * m, 3.0 * m, fade(SILVER, 0.8));
    draw_line(wc.x - 34.0 * m, wc.y, wc.x + 34.0 * m, wc.y, 1.4 * m, fade(SILVER, 0.6));
    draw_line(wc.x, wc.y - 34.0 * m, wc.x, wc.y + 34.0 * m, 1.4 * m, fade(SILVER, 0.6));
    jw.glow(wc, 64.0 * m, fade(Color::new(0.6, 0.7, 1.0, 1.0), 0.12));
    // she studies with you, floating by the window with her book (her research pose waits for #579's art)
    chibi::draw(chibi::Art::Girl, chibi::Act::FocusSetup, Rect::new(r.x + 150.0 * m, r.y + 70.0 * m, 120.0 * m, 140.0 * m));
    // a little shelf on the left wall: three jars of dried petals and a rolled blueprint
    let sy = r.y + r.h * 0.47;
    draw_rectangle(r.x + 14.0 * m, sy, 70.0 * m, 5.0 * m, DESK_TOP);
    for (i, col) in [GEMS[Gem::ROSE], GEMS[Gem::VIOLET], GEMS[Gem::SKY]].iter().enumerate() {
        let x = r.x + 24.0 * m + i as f32 * 18.0 * m;
        draw_rectangle(x - 6.0 * m, sy - 20.0 * m, 12.0 * m, 20.0 * m, fade(*col, 0.55));
        draw_rectangle_lines(x - 6.0 * m, sy - 20.0 * m, 12.0 * m, 20.0 * m, 1.0 * m, fade(SILVER, 0.7));
        draw_rectangle(x - 7.0 * m, sy - 23.0 * m, 14.0 * m, 4.0 * m, DESK_TOP);
    }
    // the desk: a slim top and a short front with two drawer knobs
    let top = r.bottom() - 78.0 * m;
    jw.glow(vec2(r.right() - 46.0 * m, top - 30.0 * m), 90.0 * m, fade(LAMP, 0.22));
    draw_rectangle(r.x + 10.0 * m, top, r.w - 20.0 * m, 10.0 * m, DESK_TOP);
    draw_rectangle(r.x + 22.0 * m, top + 10.0 * m, r.w - 44.0 * m, r.bottom() - top - 14.0 * m, DESK);
    for x in [0.33, 0.67] {
        draw_circle(r.x + r.w * x, top + 34.0 * m, 3.0 * m, fade(LAMP, 0.8));
    }
    draw_line(r.x + 10.0 * m, top, r.right() - 10.0 * m, top, 1.4 * m, fade(SILVER, 0.5));
    // the paper rests on the desk
    let pr = Rect::new(r.x + 84.0 * m, top - 128.0 * m, 150.0 * m, 124.0 * m);
    match paper {
        Some((f, done)) => blueprint(jw, pr, f, done, m, now),
        None => {
            // no study: a blank sheet waiting, its edge dotted
            draw_rectangle(pr.x, pr.y, pr.w, pr.h, fade(PAPER, 0.5));
            dotted(&[pr.point(), vec2(pr.right(), pr.y), vec2(pr.right(), pr.bottom()), vec2(pr.x, pr.bottom()), pr.point()], 6.0 * m, 1.0 * m, fade(SILVER, 0.5));
        }
    }
    // the rack on the desk's left: one tube, the second waiting for level 5
    let rack = vec2(r.x + 48.0 * m, top - 44.0 * m);
    draw_rectangle(rack.x - 24.0 * m, top - 16.0 * m, 48.0 * m, 7.0 * m, DESK_TOP);
    tube(jw, rack + vec2(-10.0 * m, 0.0), 76.0 * m, tubes[0], busy, m, now);
    tube(jw, rack + vec2(12.0 * m, 0.0), 76.0 * m, tubes[1], false, m, now);
    // the lamp on the desk's right: a brass stem and a warm glass shade
    let lp = vec2(r.right() - 40.0 * m, top);
    draw_line(lp.x, lp.y, lp.x, lp.y - 46.0 * m, 2.0 * m, Color::new(0.85, 0.66, 0.36, 1.0));
    draw_ellipse(lp.x, lp.y - 2.0 * m, 12.0 * m, 3.0 * m, 0.0, Color::new(0.85, 0.66, 0.36, 1.0));
    jw.glow(lp - vec2(0.0, 50.0 * m), 30.0 * m, fade(LAMP, 0.6 + 0.08 * (now * 3.1).sin()));
    draw_triangle(lp - vec2(14.0 * m, 44.0 * m), lp - vec2(-14.0 * m, 44.0 * m), lp - vec2(0.0, 64.0 * m), fade(LAMP, 0.9));
    place::hero_frame(jw, &pts, Gem::ROSE, m, now);
}

pub(crate) fn draw(jw: &Jewels) -> Option<Event> {
    let st = state()?;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let f: f32 = std::env::var("SIGILS_RES_F").ok().and_then(|v| v.parse().ok()).unwrap_or(0.45);
    let back = header(jw, &k, "the study", true, Some((Gem::ROSE as u8, 14)));
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    let (paper, tubes, busy) = match st.as_str() {
        "pick" => (None, [0.0, 0.0], false),
        "pour" => (Some((0.0, false)), [0.7, 0.0], false),
        "draw" => (Some((f, false)), [1.0 - 0.6 * f, 0.0], true),
        _ => (Some((1.0, true)), [0.0, 0.0], false),
    };
    attic(jw, &k, big, paper, tubes, busy, now);
    match st.as_str() {
        "pick" => place::plaque(big, "the study", "pick a blueprint", m),
        "pour" => place::plaque(big, "coop", "pour rose to begin", m),
        "draw" => place::plaque(big, "coop", &format!("{} focused min to go", (50.0 * (1.0 - f)).round()), m),
        _ => place::plaque(big, "coop", "blueprint learned!", m),
    }
    let row = |i: usize| k.p(64.0 + i as f32 * 87.0, 652.0);
    if st == "pick" {
        // the tray (#656): rolled blueprints for the four homes; swish one up onto the desk
        for (i, name) in ["coop", "stall", "hive", "cloud pen"].iter().enumerate() {
            let c = row(i);
            let r = 28.0 * m;
            Locket::new(c, r, Gem::ROSE).draw(jw, &|c| {
                // a rolled scroll behind the animal
                draw_rectangle(c.x - r * 0.75, c.y + r * 0.2, r * 1.5, r * 0.32, PAPER);
                draw_circle(c.x - r * 0.75, c.y + r * 0.36, r * 0.16, Color::new(0.2, 0.22, 0.45, 1.0));
                draw_circle(c.x + r * 0.75, c.y + r * 0.36, r * 0.16, Color::new(0.2, 0.22, 0.45, 1.0));
                pic(&animal(i), c - vec2(0.0, r * 0.12), r * 1.15, 1.0);
            });
            place::caption(c, r, name, i == 0, 1.0, m);
        }
        // the ghost finger shows the swish: from the coop scroll up to the paper
        let u = ((now % 3.0) / 1.4).min(1.0);
        let p = row(0).lerp(k.p(195.0, 380.0), place::ease(u));
        if u < 1.0 {
            jw.glow(p, 18.0 * m, fade(LAMP, 0.5 * (1.0 - u)));
            draw_circle(p.x, p.y, 7.0 * m, fade(WHITE, 0.6 * (1.0 - u)));
        }
    } else {
        // the picker: tube 1, tube 2 asleep, the blueprint book
        let c = row(0);
        Locket::new(c, 29.0 * m, Gem::ROSE).ring(true).lit(st == "done").draw(jw, &|c| tube(jw, c, 40.0 * m, tubes[0], false, m, now));
        place::progress_ring(c, 29.0 * m, Gem::ROSE, if st == "draw" { f } else if st == "done" { 1.0 } else { 0.0 }, m);
        place::caption(c, 29.0 * m, "tube 1", true, 1.0, m);
        place::sleeping(jw, row(1), 25.0 * m, "lv 5", "a second tube at lv 5 ✨", m);
        let bc = row(2);
        Locket::new(bc, 25.0 * m, Gem::ROSE).draw(jw, &|c| {
            draw_rectangle(c.x - 14.0 * m, c.y - 11.0 * m, 28.0 * m, 22.0 * m, PAPER);
            draw_rectangle_lines(c.x - 14.0 * m, c.y - 11.0 * m, 28.0 * m, 22.0 * m, 1.0 * m, ROSE_LINE);
            draw_line(c.x - 8.0 * m, c.y + 4.0 * m, c.x, c.y - 5.0 * m, 1.0 * m, ROSE_LINE);
            draw_line(c.x, c.y - 5.0 * m, c.x + 8.0 * m, c.y + 4.0 * m, 1.0 * m, ROSE_LINE);
        });
        place::caption(bc, 25.0 * m, &format!("blueprints · {}", (st == "done") as u32), false, 1.0, m);
    }
    let e = 2.0;
    match st.as_str() {
        "pour" => {
            place::plate(jw, &k, "study · 6", Gem::ROSE, e);
        }
        "done" => {
            place::plate(jw, &k, "build it in the barn", Gem::SUN, e);
        }
        _ => {}
    }
    back.then_some(Event::Back)
}

/// Take B (SIGILS_RES_T=line): the study as one object drawn in light, like the wardrobe and the record player.
/// A drafting easel holds the blueprint, a test-tube stand beside it, her on a dotted cloud reading; the name under
/// it; the tray of rolled blueprints. Swishing a scroll onto the easel pours the rose and starts the study.
pub(crate) fn line_take() -> bool {
    std::env::var("SIGILS_RES_T").is_ok_and(|v| v == "line")
}

pub(crate) fn draw_line_take(jw: &Jewels) -> Option<Event> {
    use crate::ui::light::{arc, dot, light, ring};
    let st = state()?;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    let f: f32 = std::env::var("SIGILS_RES_F").ok().and_then(|v| v.parse().ok()).unwrap_or(0.45);
    let back = header(jw, &k, "the study", true, Some((Gem::ROSE as u8, 14)));
    let col = GEMS[Gem::SKY];
    jw.glow(px(210.0, 340.0), 210.0 * m, fade(col, 0.12));
    // the easel: an A-frame, a ledge, the board on it
    let (bl, br, bt, bb) = (150.0, 320.0, 150.0, 392.0);
    // the legs show only above and below the board, so they read as behind it
    let leg = |x1: f32, y: f32| 235.0 + (x1 - 235.0) * (y - 118.0) / (560.0 - 118.0);
    for x1 in [160.0, 310.0] {
        light(&[px(235.0, 118.0), px(leg(x1, 150.0), 150.0)], 1.0, col, 0.9, m);
        light(&[px(leg(x1, 404.0), 404.0), px(x1, 560.0)], 1.0, col, 0.9, m);
    }
    dotted(&[px(235.0, 404.0), px(235.0, 548.0)], 6.0 * m, 1.0 * m, fade(SILVER_PALE, 0.4));
    ring(px(235.0, 112.0), 4.0 * m, 1.3 * m, fade(SILVER_PALE, 0.9));
    light(&[px(bl - 12.0, bb + 12.0), px(br + 12.0, bb + 12.0)], 1.0, col, 0.9, m);
    light(&[px(bl - 12.0, bb + 12.0), px(bl - 12.0, bb + 2.0)], 1.0, col, 0.7, m);
    light(&[px(br + 12.0, bb + 12.0), px(br + 12.0, bb + 2.0)], 1.0, col, 0.7, m);
    // the paper, its grid, and the coop drawing itself in rose
    let pr = Rect::new(px(bl, bt).x, px(bl, bt).y, (br - bl) * m, (bb - bt) * m);
    let busy = st == "draw";
    let df = match st.as_str() { "pick" => -1.0, "pour" => 0.0, "draw" => f, _ => 1.0 };
    if df >= 0.0 {
        draw_rectangle(pr.x, pr.y, pr.w, pr.h, fade(PAPER, 0.85));
        let step = pr.w / 10.0;
        for i in 1..10 {
            let x = pr.x + i as f32 * step;
            draw_line(x, pr.y, x, pr.bottom(), 0.6 * m, PAPER_GRID);
        }
        let mut y = pr.y + step;
        while y < pr.bottom() {
            draw_line(pr.x, y, pr.right(), y, 0.6 * m, PAPER_GRID);
            y += step;
        }
        let segs = coop();
        let at = |p: Vec2| vec2(pr.x + p.x * pr.w, pr.y + p.y * pr.h);
        let total: f32 = segs.iter().map(|(a, b)| a.distance(*b)).sum();
        let mut left = total * df;
        let mut tip = None;
        for (a, b) in segs {
            if left <= 0.0 {
                break;
            }
            let u = (left / a.distance(b)).min(1.0);
            light(&[at(a), at(b)], u, PINK, 1.0, m);
            tip = Some(at(a).lerp(at(b), u));
            left -= a.distance(b);
        }
        if let (Some(p), true) = (tip, busy) {
            jw.glow(p, 14.0 * m, fade(ROSE_LINE, 0.9));
            jewel::sparkle(p, 6.0 * m, now * 90.0, WHITE);
        }
        if df >= 1.0 {
            jw.glow(pr.center(), pr.w * 0.7, fade(ROSE_LINE, 0.15 + 0.05 * (now * 2.0).sin()));
        }
    } else {
        // nothing pinned yet: the board waits, dotted
        dotted(&[pr.point(), vec2(pr.right(), pr.y), vec2(pr.right(), pr.bottom()), vec2(pr.x, pr.bottom()), pr.point()], 6.0 * m, 1.1 * m, fade(SILVER_PALE, 0.55));
    }
    light(&[pr.point(), vec2(pr.right(), pr.y), vec2(pr.right(), pr.bottom()), vec2(pr.x, pr.bottom()), pr.point()], 1.0, col, 0.9, m);
    for x in [pr.x + 14.0 * m, pr.right() - 14.0 * m] {
        dot(vec2(x, pr.y + 10.0 * m), 3.0 * m, fade(STAR_GOLD, 0.9)); // two pins
    }
    // the test-tube stand at the easel's foot, left: two tubes in light, the first holding the rose
    let sx = 92.0;
    light(&[px(sx - 34.0, 548.0), px(sx + 34.0, 548.0)], 1.0, col, 0.9, m);
    light(&[px(sx - 30.0, 548.0), px(sx - 30.0, 500.0), px(sx + 30.0, 500.0), px(sx + 30.0, 548.0)], 1.0, col, 0.7, m);
    let fills = match st.as_str() { "pick" => [0.0, 0.0], "pour" => [0.75, 0.0], "draw" => [0.75 * (1.0 - f), 0.0], _ => [0.0, 0.0] };
    for (j, x) in [sx - 13.0, sx + 13.0].into_iter().enumerate() {
        let (top, bot, w) = (px(x, 440.0), px(x, 530.0), 18.0 * m);
        if fills[j] > 0.0 {
            let y = bot.y - (bot.y - top.y - 6.0 * m) * fills[j];
            jw.glow(vec2(top.x, (y + bot.y) / 2.0), 22.0 * m, fade(GEMS[Gem::ROSE], 0.5));
            draw_rectangle(top.x - w / 2.0 + 2.0 * m, y, w - 4.0 * m, bot.y - y - w / 2.0, fade(GEMS[Gem::ROSE], 0.85));
            draw_circle(top.x, bot.y - w / 2.0, w / 2.0 - 2.0 * m, fade(GEMS[Gem::ROSE], 0.85));
            if busy {
                for i in 0..4 {
                    let u = (now * 0.5 + jewel::hash(530, i)).fract();
                    draw_circle_lines(top.x, bot.y - w / 2.0 - u * (bot.y - w / 2.0 - y), 1.6 * m, 0.8 * m, fade(WHITE, 0.8 * (1.0 - u)));
                }
            }
        }
        let mut glass = vec![top + vec2(-w / 2.0, 0.0), vec2(top.x - w / 2.0, bot.y - w / 2.0)];
        glass.extend(arc(vec2(top.x, bot.y - w / 2.0), w / 2.0, w / 2.0, PI, 0.0, 12));
        glass.push(top + vec2(w / 2.0, 0.0));
        light(&glass, 1.0, if j == 0 { col } else { SILVER }, if j == 0 { 0.95 } else { 0.4 }, m);
    }
    // her on a dotted cloud, top left, reading along
    for (dx, rx) in [(-26.0, 20.0), (0.0, 26.0), (26.0, 20.0)] {
        dotted(&arc(px(80.0 + dx, 330.0), rx * m, 7.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    chibi::draw(chibi::Art::Girl, chibi::Act::FocusSetup, k.r(20.0, 196.0, 120.0, 140.0));
    // the name and one line
    let (name, line, tint) = match st.as_str() {
        "pick" => ("", "swish a blueprint onto the easel".to_string(), LABEL),
        "pour" => ("coop", "pouring rose…".to_string(), LABEL),
        "draw" => ("coop", format!("{} focused min to go", (50.0 * (1.0 - f)).round()), LABEL),
        _ => ("coop", "blueprint learned \u{2728}".to_string(), OK_GREEN),
    };
    text(Style::Heading.px(22.0 * m).tint(WHITE), name, px(195.0, 598.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(tint), &line, px(195.0, 620.0), 0.5);
    // the tray: rolled blueprints, each with its animal and its price in rose
    let names = ["coop", "stall", "hive", "cloud pen", "decor", "pots"];
    let target = k.r(140.0, 140.0, 190.0, 270.0);
    swish::tray(jw, &k, 31, names.len(), target, &|i| i < 4, &|i, c, a, held| {
        let s = 26.0 * m * if held { 1.0 } else { a.max(0.01) };
        let open = i < 4;
        // the scroll: a dark paper roll with rose end caps
        draw_rectangle(c.x - s * 0.75, c.y + s * 0.38, s * 1.5, s * 0.36, fade(PAPER, if open { 1.0 } else { 0.5 }));
        draw_rectangle_lines(c.x - s * 0.75, c.y + s * 0.38, s * 1.5, s * 0.36, 1.0 * m, fade(col, if open { 0.7 } else { 0.3 }));
        for x in [c.x - s * 0.75, c.x + s * 0.75] {
            draw_circle(x, c.y + s * 0.56, s * 0.2, fade(GEMS[Gem::ROSE], if open { 0.9 } else { 0.3 }));
        }
        if open {
            pic(&animal(i), c - vec2(0.0, s * 0.3), s * 1.4, 1.0);
        } else {
            icon::draw(Icon::Locked, c - vec2(0.0, s * 0.2), s, fade(SILVER, 0.5));
        }
        if !held && a > 0.0 {
            text(Style::Small.px(11.0 * m).tint(if open { CREAM } else { LABEL }), names[i], c + vec2(0.0, 50.0 * m), 0.5);
            if open && st == "pick" {
                text(Style::Small.px(10.0 * m).tint(GEMS[Gem::ROSE]), "6 rose", c + vec2(0.0, 64.0 * m), 0.5);
            }
        }
    });
    back.then_some(Event::Back)
}
