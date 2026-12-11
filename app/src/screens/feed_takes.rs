//! DESIGN PROTOTYPE (design-feed): three takes on feeding her, `SIGILS_TAKE=a|b|c` on Feed. `SIGILS_FT=s` pins
//! the feeding moment `s` seconds after giving. Not for landing: the chosen take gets specced into #399.
use super::*;

thread_local! {
    static ART: [Texture2D; 11] = [
        include_bytes!("../../art/feed/stand.png").as_slice(),
        include_bytes!("../../art/feed/blanket.png").as_slice(),
        include_bytes!("../../art/feed/basket.png").as_slice(),
        include_bytes!("../../art/feed/cherry.png").as_slice(),
        include_bytes!("../../art/feed/pumpkin.png").as_slice(),
        include_bytes!("../../art/feed/strawberry.png").as_slice(),
        include_bytes!("../../art/feed/blueberry.png").as_slice(),
        include_bytes!("../../art/feed/peach.png").as_slice(),
        include_bytes!("../../art/feed/tomato.png").as_slice(),
        include_bytes!("../../art/feed/teapot.png").as_slice(),
        include_bytes!("../../art/feed/cups.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
    static PICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GAVE: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}
/// The demo pantry: (art index, name, count). Cherry is her wish. Six kinds: the stand's six spots.
const FOOD: [(usize, &str, u32); 6] = [(3, "cherry", 1), (4, "pumpkin", 2), (5, "strawberry", 1), (6, "blueberry", 3), (7, "peach", 1), (8, "tomato", 2)];
const WISH: usize = 0;
const ENERGY: u32 = 6;
const GOLD: Color = hex(0xffe39a);

fn art(i: usize, c: Vec2, w: f32, tint: Color) -> f32 {
    ART.with(|a| {
        let t = &a[i];
        let h = w * t.height() / t.width();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        h
    })
}

/// Seconds since the last give (pinned by SIGILS_FT), while the moment runs.
fn moment_t() -> Option<f32> {
    if let Some(t) = std::env::var("SIGILS_FT").ok().and_then(|v| v.parse::<f32>().ok()) {
        return Some(t);
    }
    GAVE.get().map(|g| (get_time() - g) as f32).filter(|&t| t < 3.4)
}

/// What she says: the wish while you choose, "mm!" while she eats.
fn said(pick: usize, t: Option<f32>) -> Vec<String> {
    match t {
        Some(t) if t > 0.8 => vec!["mm! you grew".into(), "this for me?".into()],
        Some(_) => vec!["for me?".into()],
        None if pick == WISH => vec!["my wish! is".into(), "that cherry?".into()],
        None => vec!["I'm wishing".into(), "for cherry!".into()],
    }
}

fn her(k: &Mock, jw: &Jewels, bee: &bumbleina::Rig, glass: Rect, say: Rect, words: &[String], now: f32) {
    looking_glass(jw, bee, glass, k.m, now);
    let w: Vec<&str> = words.iter().map(String::as_str).collect();
    cloud(k, say, &w, say.y + (say.h - 19.0 * k.m * w.len() as f32) / 2.0 + 8.0 * k.m, her_face().unwrap_or(glass.center()), now);
}

/// Close as the round gem locket (#431), not the moon X.
fn back(k: &Mock, jw: &Jewels, now: f32) -> Option<Event> {
    let c = k.p(40.0, 45.0);
    action(jw, c, 20.0 * k.m, 4, "", k.m, now, &|c| glyph(Glyph::Close, c, 17.0 * k.m, SV)).then_some(Event::Back)
}

/// The heart, its next star lighting once the meal's light lands (at 2.2 s).
fn heart(jw: &Jewels, c: Vec2, m: f32, t: Option<f32>, now: f32) -> Vec2 {
    let lit = ENERGY + t.is_some_and(|t| t >= 2.2) as u32;
    let pop = move |i: usize| if i == ENERGY as usize { t.map_or(0.0, |t| ((t - 2.2) / 0.45).clamp(0.0, 1.0)) } else { 0.0 };
    star_heart(jw, c, m, lit, &pop, now);
    star_heart_at(c, ENERGY as usize, m)
}

/// A spark of light carried from `a` to the star at `b` between 1.4 s and 2.2 s.
fn light(jw: &Jewels, a: Vec2, b: Vec2, t: Option<f32>, m: f32) {
    let Some(t) = t else { return };
    let u = ((t - 1.4) / 0.8).clamp(0.0, 1.0);
    if t < 1.4 || t > 2.3 {
        return;
    }
    let e = u * u * (3.0 - 2.0 * u);
    let p = a.lerp(b, e) + vec2(0.0, -(e * std::f32::consts::PI).sin() * 40.0 * m);
    for j in 0..6 {
        let q = a.lerp(b, (e - j as f32 * 0.04).max(0.0)) + vec2(0.0, -((e - j as f32 * 0.04).max(0.0) * std::f32::consts::PI).sin() * 40.0 * m);
        jewel::sparkle(q, (6.0 - j as f32) * m, 0.0, fade(GOLD, 1.0 - j as f32 * 0.15));
    }
    jw.glow(p, 26.0 * m, fade(GOLD, 0.8));
}

/// The chosen food flying from `from` into `to` over 0.8 s, shrinking as it goes; little hearts pop at `to` after.
fn fly(jw: &Jewels, i: usize, from: Vec2, to: Vec2, w: f32, t: Option<f32>, m: f32) {
    let Some(t) = t else { return };
    if t < 0.8 {
        let u = t / 0.8;
        let e = u * u * (3.0 - 2.0 * u);
        let p = from.lerp(to, e) + vec2(0.0, -(u * std::f32::consts::PI).sin() * 70.0 * m);
        jw.glow(p, w * 0.8, fade(GOLD, 0.4));
        art(FOOD[i].0, p + vec2(0.0, w * 0.4 * (1.0 - 0.6 * e)), w * (1.0 - 0.6 * e), WHITE);
    } else if t < 1.8 {
        let u = (t - 0.8) / 1.0;
        for j in 0..5 {
            let a = -1.9 + j as f32 * 0.45;
            let q = to + Vec2::from_angle(a) * (10.0 + 34.0 * u) * m;
            love(q, 6.0 * m * (1.0 - 0.4 * u), fade(hex(0xff8fbb), 1.0 - u));
        }
    }
}

/// A little heart, `r` across each lobe.
fn love(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_circle(c.x + r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_triangle(c + vec2(-r * 1.12, 0.0), c + vec2(r * 1.12, 0.0), c + vec2(0.0, r * 1.15), col);
}

fn draw_text_centered(c: Vec2, s: &str, size: f32, col: Color) {
    text_in(BODY, s, c.x, c.y + size * 0.35, size, col);
}

/// A food on its spot: lifted and glowing when picked, a rose heart on her wish, its count as a tiny pearl.
fn food(jw: &Jewels, i: usize, foot: Vec2, w: f32, picked: bool, gone: bool, m: f32, now: f32) -> Rect {
    let lift = if picked { (6.0 + 2.0 * (now * 2.5).sin()) * m } else { 0.0 };
    let base = foot - vec2(0.0, lift);
    if picked {
        jw.glow(base - vec2(0.0, w * 0.45), w * 1.1, fade(GOLD, 0.45));
        draw_ellipse(foot.x, foot.y, w * 0.34, w * 0.08, 0.0, fade(BLACK, 0.25));
    }
    if !gone {
        art(FOOD[i].0, base, w, WHITE);
    }
    if i == WISH && !gone {
        let hc = base + vec2(w * 0.42, -w * 0.85);
        jw.glow(hc, 14.0 * m, fade(ROSE, 0.7));
        love(hc, 6.5 * m, hex(0xff8fbb));
    }
    let n = FOOD[i].2;
    if n > 1 {
        let pc = base + vec2(-w * 0.42, -w * 0.2);
        draw_circle(pc.x, pc.y, 8.0 * m, fade(NIGHT_FACE, 0.9));
        draw_circle_lines(pc.x, pc.y, 8.0 * m, 1.0 * m, SILVER_PALE);
        draw_text_centered(pc, &format!("{n}"), 10.0 * m, CREAM);
    }
    Rect::new(foot.x - w * 0.55, foot.y - w * 1.15, w * 1.1, w * 1.25)
}

fn give(jw: &Jewels, c: Vec2, r: f32, pick: usize, m: f32, now: f32) -> bool {
    let name = FOOD[pick].1;
    let label = if pick == WISH { format!("give {name}") } else { format!("feed {name}") };
    action(jw, c, r, 0, &label, m, now, &|c| {
        art(FOOD[pick].0, c + vec2(0.0, r * 0.55), r * 1.15, WHITE);
    })
}

pub fn draw(_take: &str, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    picnic_tea(&k, jw, bee, PICK.get(), moment_t(), m, now);
    back(&k, jw, now)
}

fn choose(hits: &[Rect]) {
    if GAVE.get().is_some_and(|g| get_time() - g < 3.4) {
        return;
    }
    if let Some(i) = hits.iter().position(|r| tapped(*r)) {
        PICK.set(i);
    }
}

fn size(i: usize, w: f32) -> f32 {
    ART.with(|a| w * a[i].height() / a[i].width())
}

/// Tea for two at a midnight picnic: her heart of stars is a constellation over the hill, her mirror stands in the
/// grass at the blanket's edge, and what you grew is set out on the tea stand between the basket and the teapot.
fn picnic_tea(k: &Mock, jw: &Jewels, bee: &bumbleina::Rig, pick: usize, t: Option<f32>, m: f32, now: f32) {
    let star = heart(jw, k.p(112.0, 214.0), 1.45 * m, t, now);
    text_in(SCRIPT, "4 more meals, then a gift", k.p(112.0, 300.0).x, k.p(0.0, 300.0).y, 15.0 * m, BLUSH);
    // the hill, a soft rise with a moonlit rim
    let hill = |x: f32| 440.0 + 22.0 * ((x - 195.0) / 220.0).powi(2) - 8.0 * (x * 0.013).sin();
    let pts: Vec<Vec2> = (0..=40).map(|j| k.p(j as f32 * 390.0 / 40.0, hill(j as f32 * 390.0 / 40.0))).collect();
    let bot = k.p(0.0, 900.0).y;
    for w in pts.windows(2) {
        draw_triangle(w[0], w[1], vec2(w[1].x, bot), hex(0x1b2f45));
        draw_triangle(w[0], vec2(w[1].x, bot), vec2(w[0].x, bot), hex(0x1b2f45));
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 2.0 * m, fade(hex(0xb9b0e0), 0.35));
    }
    for j in 0..14 {
        // a few grass tufts and flower dots in the dark
        let x = 14.0 + 27.0 * j as f32 + 9.0 * jewel::hash(9300, j);
        let p = k.p(x, hill(x) + 10.0 + 30.0 * jewel::hash(9301, j));
        draw_circle(p.x, p.y, 1.4 * m, fade(if j % 3 == 0 { hex(0xffd0e3) } else { hex(0x9fe3c0) }, 0.35));
    }
    // her mirror stands in the grass at the edge
    let glass = k.r(242.0, 240.0, 112.0, 188.0);
    jw.glow(glass.center(), 140.0 * m, Color::new(0.79, 0.72, 1.0, 0.22));
    her(k, jw, bee, glass, k.r(200.0, 74.0, 182.0, 64.0), &said(pick, t), now);
    // the lantern-warm pool the picnic sits in
    jw.glow(k.p(190.0, 600.0), 210.0 * m, Color::new(1.0, 0.85, 0.55, 0.13));
    // the blanket (dimmed a touch to the night), the basket at the back, the teapot and cups at the front
    let bw = 404.0 * m;
    ART.with(|a| draw_texture_ex(&a[1], k.p(195.0, 0.0).x - bw / 2.0, k.p(0.0, 474.0).y, Color::new(0.86, 0.82, 0.96, 1.0), DrawTextureParams { dest_size: Some(vec2(bw, size(1, bw))), ..Default::default() }));
    art(2, k.p(62.0, 544.0), 74.0 * m, WHITE);
    art(9, k.p(322.0, 594.0), 92.0 * m, WHITE);
    art(10, k.p(318.0, 666.0), 104.0 * m, WHITE);
    // a curl of steam from the pot
    for j in 0..6 {
        let u = ((now * 0.4 + j as f32 / 6.0) % 1.0) as f32;
        let q = k.p(300.0, 554.0) + vec2((u * 7.0 + now).sin() * 5.0 * m, -u * 40.0 * m);
        draw_circle(q.x, q.y, (3.0 + 2.0 * u) * m, fade(WHITE, 0.18 * (1.0 - u)));
    }
    // the stand: one, two and three plates, six spots
    let sw = 196.0 * m;
    let sh = size(0, sw);
    let foot = k.p(176.0, 682.0);
    let top = foot.y - sh;
    jw.glow(vec2(foot.x, top + sh * 0.5), 130.0 * m, Color::new(1.0, 0.9, 0.7, 0.12));
    art(0, foot, sw, WHITE);
    let rows: [(f32, &[f32]); 3] = [(0.305, &[0.0]), (0.565, &[-0.17, 0.17]), (0.875, &[-0.33, 0.0, 0.33])];
    let spots: Vec<Vec2> = rows.iter().flat_map(|&(fy, xs)| xs.iter().map(move |&fx| vec2(foot.x + sw * fx, top + sh * fy))).collect();
    let mut hits = vec![];
    for (i, &s) in spots.iter().enumerate() {
        let gone = i == pick && t.is_some() && FOOD[i].2 == 1;
        hits.push(food(jw, i, s, 40.0 * m, i == pick && t.is_none(), gone, m, now));
    }
    choose(&hits);
    let face = her_face().unwrap_or(glass.center());
    fly(jw, pick, spots[pick], face, 40.0 * m, t, m);
    light(jw, face, star, t, m);
    if t.is_none() && give(jw, k.p(195.0, 770.0), 30.0 * m, pick, m, now) {
        GAVE.set(Some(get_time()));
    }
}

/// A round action locket: a gem-lit silver locket of radius `r` with its sigil and a ring of tiny stars turning
/// round it, `label` under. Returns whether it was tapped.
fn action(jw: &Jewels, c: Vec2, r: f32, gem: usize, label: &str, m: f32, now: f32, inside: &dyn Fn(Vec2)) -> bool {
    let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
    jw.glow(c, r * 2.2 * breathe, fade(LIGHT_OF[gem], 0.5));
    for i in 0..8 {
        let q = c + Vec2::from_angle(i as f32 * TAU / 8.0 + now * 0.35) * (r + 9.0 * m);
        draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
    }
    draw_circle(c.x, c.y, r + 3.0 * m, FRAME);
    draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
    draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.28));
    draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.45), 0.9));
    draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT_OF[gem], 0.6));
    inside(c);
    draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55)); // its shine
    text_in(BODY, label, c.x, c.y + r + 24.0 * m, if r > 50.0 * m { 16.0 } else { 14.0 } * m, SV);
    tapped(round_hit(c, r + 10.0 * m))
}

// The looking glass, copied from design-board's main_takes.rs (#417 makes it the one shared mirror).
thread_local! {
    static FRAME_TEX: Texture2D = Texture2D::from_file_with_format(include_bytes!("../../art/feed/mirror-frame.png"), Some(ImageFormat::Png));
}
/// Where the glass sits inside the frame picture, as fractions of it (measured from the cut).
const HOLE: (f32, f32, f32, f32) = (0.1119, 0.0932, 0.7761, 0.8682);

/// Her mirror with `r` the glass: the frame is fitted round it, so `r` stays what her rig and her face hang off.
pub fn looking_glass(jw: &Jewels, bee: &bumbleina::Rig, r: Rect, m: f32, t: f32) {
    let fw = r.w / HOLE.2;
    let fh = r.h / HOLE.3;
    let f = Rect::new(r.x - HOLE.0 * fw, r.y - HOLE.1 * fh, fw, fh);
    jw.glow(r.center(), r.w * 1.0, Color::new(0.79, 0.72, 1.0, 0.28));
    // the glass: lit from the middle, a touch bigger than the hole so no edge shows
    let g = Rect::new(r.x - 4.0 * m, r.y - 6.0 * m, r.w + 8.0 * m, r.h + 8.0 * m);
    let pts = lancet_pts(g);
    let c = pts.iter().fold(Vec2::ZERO, |a, &p| a + p) / pts.len() as f32;
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    let mut vertices = vec![v(c, MIRROR_LIT)];
    vertices.extend(pts.iter().map(|&p| v(p, MIRROR_DARK)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    // cloud wisps drifting slowly across behind her, fading in and out so they never cross the frame
    for i in 0..3 {
        let u = (t * 0.012 * (1.0 + i as f32 * 0.4) + jewel::hash(7800, i)) % 1.0;
        let a = (u * std::f32::consts::PI).sin().powi(2) * 0.09;
        let p = r.point() + vec2(r.w * (0.25 + 0.5 * u), r.h * (0.3 + 0.22 * i as f32));
        for (dx, rr) in [(-0.1, 0.07), (0.0, 0.1), (0.1, 0.07)] {
            draw_circle(p.x + dx * r.w, p.y, rr * r.w, Color::new(0.86, 0.82, 1.0, a));
        }
    }
    for i in 0..12 {
        let p = r.point() + vec2(r.w * (0.1 + 0.8 * jewel::hash(7700, i)), r.h * (0.08 + 0.6 * jewel::hash(7701, i)));
        let tw = 0.5 + 0.5 * (t * 1.7 + i as f32 * 2.1).sin();
        draw_circle(p.x, p.y, (0.7 + 0.8 * tw) * m, fade(WHITE, 0.3 + 0.45 * tw));
        if i % 4 == 0 {
            jewel::sparkle(p, 4.0 * m * tw, 0.0, fade(WHITE, 0.6 * tw));
        }
    }
    bee.draw(vec2(r.center().x, r.bottom() - r.h * 10.0 / 190.0), r.h * 140.0 / 190.0, t, false);
    // the glint: a soft diagonal band sweeping across the glass every 7 s
    let u = (t / 7.0).fract() * 1.6 - 0.5;
    {
        let a = r.point() + vec2(r.w * u, 0.0);
        for (off, wd, al) in [(0.0, 16.0, 0.08), (0.12, 6.0, 0.1)] {
            let p0 = a + vec2(r.w * off, r.h * 0.05);
            let p1 = p0 + vec2(r.w * 0.5, r.h * 0.6);
            if p0.x > r.x + 8.0 * m && p1.x < r.right() - 8.0 * m {
                draw_line(p0.x, p0.y, p1.x, p1.y, wd * m, fade(WHITE, al)); // only while it's wholly on the glass
            }
        }
    }
    FRAME_TEX.with(|tx| draw_texture_ex(tx, f.x, f.y, WHITE, DrawTextureParams { dest_size: Some(vec2(f.w, f.h)), ..Default::default() }));
    // the heart at the tip glows, and light catches the crystals now and then
    let tip = vec2(f.center().x, f.y + f.h * 0.025);
    jw.glow(tip, 24.0 * m, Color::new(1.0, 0.55, 0.75, 0.3 + 0.12 * (t * 1.6).sin()));
    for (i, (fx, fy)) in [(0.16, 0.3), (0.84, 0.3), (0.06, 0.62), (0.94, 0.62), (0.5, 0.05)].into_iter().enumerate() {
        let a = (t * 0.9 + i as f32 * 1.37).sin().max(0.0).powi(6);
        if a > 0.05 {
            jewel::sparkle(vec2(f.x + f.w * fx, f.y + f.h * fy), 9.0 * m * a, 0.0, fade(WHITE, a));
        }
    }
}
