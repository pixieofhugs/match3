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
            let len = (vec2(x, y) - c).length();
            if y > wave(x, 0.0) + 3.0 * m && len < r - 3.0 * m {
                let a = ((y - level) / (14.0 * m)).clamp(0.0, 1.0) * ((r - 3.0 * m - len) / (6.0 * m)).clamp(0.0, 1.0); // fade in over the last 6 m inside the glass edge
                jewel::sparkle(vec2(x, y), (2.0 + 2.0 * jewel::hash(9300, i)) * m, 0.0, fade(WHITE, 0.85 * a));
            }
        }
    }
    dotted(&circle_pts(c, r - 4.0 * m, 64), 5.0 * m, 0.6 * m, fade(SILVER, 0.35));
    // the glass: a curved shine top-left, tapering at both ends, a small glint and a sky bounce at the bottom
    for (w, a) in [(4.0, 0.12), (2.5, 0.25), (1.5, 0.5)] {
        draw_arc(c.x, c.y, 48, r - 10.0 * m, 200.0 + (4.0 - w) * 6.0, w * m, 60.0 - (4.0 - w) * 12.0, fade(WHITE, a));
    }
    draw_circle(c.x - 0.28 * r, c.y - 0.62 * r, 3.0 * m, fade(WHITE, 0.8));
    draw_arc(c.x, c.y, 48, r - 6.0 * m, 40.0, 2.5 * m, 100.0, fade(LIGHT_OF[4], 0.35));
}

/// Gem `i`'s rune set in a dark socket at `p`, like a jewel in a web: bright and glowing when `on`, dimmed when not.
pub fn rune_socket(jw: &Jewels, i: usize, p: Vec2, on: bool, m: f32, t: f32) {
    draw_circle(p.x, p.y, 21.0 * m, fade(OUTLINE, 0.92));
    draw_circle_lines(p.x, p.y, 21.0 * m, 1.5 * m, fade(SILVER, if on { 0.9 } else { 0.45 }));
    if on {
        jw.glow(p, 36.0 * m, fade(GEMS[i], 0.85));
    }
    jw.draw(i as u8, p, 15.0 * m, t, 4700 + i as u32, Pose { alpha: if on { 1.0 } else { 0.35 }, ..Default::default() });
}

/// A silver garland sagging `sag` between `g0` and `g1`, with `beads` beads along it (every `sky`th a bigger sky bead)
/// and a sparkle at each end. Returns the curve, 0 to 1 along its length, to hang charms from.
pub fn garland(g0: Vec2, g1: Vec2, sag: f32, beads: usize, sky: usize, m: f32) -> impl Fn(f32) -> Vec2 {
    let gp = move |u: f32| g0.lerp(g1, u) + vec2(0.0, sag * 4.0 * u * (1.0 - u));
    for j in 0..40 {
        let (a, b) = (gp(j as f32 / 40.0), gp((j + 1) as f32 / 40.0));
        draw_line(a.x, a.y, b.x, b.y, 1.5 * m, fade(SILVER, 0.7));
    }
    for j in 0..=beads {
        let q = gp(j as f32 / beads as f32);
        draw_circle(q.x, q.y, if j % sky == 0 { 3.2 } else { 2.0 } * m, if j % sky == 0 { LIGHT_OF[4] } else { SILVER });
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
    /// Mint, with a white leaf.
    Leaf,
    /// Sky, with a star wand.
    Wand,
    /// Moon-silver, with a back arrow: a screen's way out, hung like FocusRun's charms.
    Back,
}

/// A round silver charm hanging from a garland at `hook` on a short thread, swaying a little, with `label` under it.
/// Returns its tap rect (charm plus caption).
#[allow(clippy::too_many_arguments)]
pub fn charm(jw: &Jewels, hook: Vec2, r: f32, label: &str, kind: Charm, m: f32, t: f32, phase: f32) -> Rect {
    let c = hook + vec2((t * 1.3 + phase).sin() * 2.0 * m, 14.0 * m + r);
    draw_line(hook.x, hook.y, c.x, c.y - r - 6.0 * m, 1.5 * m, fade(SILVER, 0.8));
    draw_circle_lines(c.x, c.y - r - 3.5 * m, 3.5 * m, 1.5 * m, SILVER); // the jump ring
    let face = match kind {
        Charm::Pause(_) => GEMS[4],
        Charm::End => GEMS[5],
        Charm::Leaf => GEMS[3],
        Charm::Wand => GEMS[4],
        Charm::Back => SILVER,
    };
    jw.glow(c, r * 1.6, fade(face, 0.35));
    draw_circle(c.x, c.y, r + 4.5 * m, OUTLINE);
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
        Charm::Leaf => {
            // a leaf: two arcs from the stem to the tip, with a midrib
            let (base, tip) = (c + vec2(-8.0, 10.0) * m, c + vec2(9.0, -11.0) * m);
            let (mid, n) = ((base + tip) / 2.0, vec2(0.7, 0.7) * 7.0 * m);
            let side = |sgn: f32, u: f32| base.lerp(tip, u) + n * sgn * (u * std::f32::consts::PI).sin();
            for sgn in [-1.0, 1.0] {
                for j in 0..8 {
                    let (a, b) = (side(sgn, j as f32 / 8.0), side(sgn, (j + 1) as f32 / 8.0));
                    draw_triangle(mid, a, b, WHITE);
                }
            }
            draw_line(base.x - 3.0 * m, base.y + 3.0 * m, tip.x, tip.y, 1.5 * m, face);
        }
        Charm::Wand => {
            let (a, b) = (c + vec2(-9.0, 10.0) * m, c + vec2(4.0, -3.0) * m);
            draw_line(a.x, a.y, b.x, b.y, 3.0 * m, WHITE);
            jewel::sparkle(c + vec2(6.0, -6.0) * m, 13.0 * m, 0.0, WHITE);
        }
        Charm::Back => glyph(Glyph::Back, c, r * 0.9, WHITE),
    }
    draw_arc(c.x, c.y, 32, r - 5.0 * m, 205.0, 2.5 * m, 50.0, fade(WHITE, 0.6)); // its shine
    jewel::sparkle(c + vec2(0.72, -0.72) * r, 6.0 * m, 0.0, fade(WHITE, 0.6 + 0.4 * (t * 2.4 + phase).sin()));
    text(Style::CharmLabel.px(14.0 * m).tint(SILVER), label, vec2(c.x, c.y + r + 22.0 * m), 0.5);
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

/// The mirror frame's PNG, for the launch batch to decode on a worker thread (CPU only).
pub const FRAME_PNG: &[u8] = include_bytes!("../../art/mirror/frame.png");

/// Uploads the decoded frame (GL, so on the main thread).
pub fn set_frame(img: &Image) {
    FRAME_TEX.with(|c| drop(c.set(Texture2D::from_image(img))));
}

/// Main's four places (app/art/places): garden, kitchen, caves, barn. Decoded with the frame at launch.
pub const PLACE_PNG: [&[u8]; 4] = [
    include_bytes!("../../art/places/garden.png"),
    include_bytes!("../../art/places/kitchen.png"),
    include_bytes!("../../art/places/caves.png"),
    include_bytes!("../../art/places/barn.png"),
];

/// Uploads the decoded places, in `PLACE_PNG` order.
pub fn set_places(imgs: &[Image]) {
    PLACE_TEX.with(|c| drop(c.set(imgs.iter().map(Texture2D::from_image).collect::<Vec<_>>().try_into().expect("four places"))));
}

thread_local! {
    /// The one stained-crystal mirror frame, uploaded once at launch (`set_frame`) for every screen.
    static FRAME_TEX: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() };
    /// The way home's art (app/art/road): the four isles in their cycle order, then the castle.
    pub(super) static ROAD_TEX: [Texture2D; 5] = [
        include_bytes!("../../art/road/isle-lantern.png").as_slice(),
        include_bytes!("../../art/road/isle-flowers.png").as_slice(),
        include_bytes!("../../art/road/isle-moon.png").as_slice(),
        include_bytes!("../../art/road/isle-sign.png").as_slice(),
        include_bytes!("../../art/road/castle.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}
thread_local! {
    /// The four places, uploaded once at launch (`set_places`).
    pub static PLACE_TEX: std::cell::OnceCell<[Texture2D; 4]> = const { std::cell::OnceCell::new() };
}
/// Where the glass sits inside the frame picture, as fractions of it (measured from the cut).
const HOLE: (f32, f32, f32, f32) = (0.1119, 0.0932, 0.7761, 0.8682);

/// The glass inside a mirror's footprint `r`, and the frame picture fitted round that glass.
fn mirror_rects(r: Rect) -> (Rect, Rect) {
    let g = Rect::new(r.center().x - 0.43 * r.w, r.y + 0.10 * r.h, 0.86 * r.w, 0.86 * r.h);
    let (fw, fh) = (g.w / HOLE.2, g.h / HOLE.3);
    (g, Rect::new(g.x - HOLE.0 * fw, g.y - HOLE.1 * fh, fw, fh))
}

/// Bumbleina's looking glass, the one mirror every screen shares: a stained-crystal frame round night glass with
/// twinkling stars, drifting cloud wisps, her, and a glint that sweeps across now and then. `r` is its footprint.
pub fn mirror(jw: &Jewels, bee: &bumbleina::Rig, r: Rect, m: f32, t: f32) {
    if std::env::var("SIGILS_NOMIRROR").is_ok() {
        return; // design prototype (#599): her chibi is composited in where the moment needs her
    }
    let (r, f) = mirror_rects(r);
    jw.glow(r.center(), r.w, GLOW_LAVENDER.with_alpha(0.28));
    // the glass: lit from the middle, a touch bigger than the hole so no edge shows
    let pts = lancet_pts(Rect::new(r.x - 4.0 * m, r.y - 6.0 * m, r.w + 8.0 * m, r.h + 8.0 * m));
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
            draw_circle(p.x + dx * r.w, p.y, rr * r.w, PUFF.with_alpha(a));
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
    // the glint: a soft diagonal band sweeping across the glass every 7 s, drawn only while it's wholly on the glass
    let a = r.point() + vec2(r.w * ((t / 7.0).fract() * 1.6 - 0.5), 0.0);
    for (off, wd, al) in [(0.0, 16.0, 0.08), (0.12, 6.0, 0.1)] {
        let p0 = a + vec2(r.w * off, r.h * 0.05);
        let p1 = p0 + vec2(r.w * 0.5, r.h * 0.6);
        if p0.x > r.x + 8.0 * m && p1.x < r.right() - 8.0 * m {
            draw_line(p0.x, p0.y, p1.x, p1.y, wd * m, fade(WHITE, al));
        }
    }
    FRAME_TEX.with(|tx| tx.get().map(|tx| draw_texture_ex(tx, f.x, f.y, WHITE, DrawTextureParams { dest_size: Some(vec2(f.w, f.h)), ..Default::default() })));
    // the heart at the tip glows, and light catches the crystals in turn
    jw.glow(vec2(f.center().x, f.y + f.h * 0.025), 24.0 * m, GLOW_CHARM.with_alpha(0.3 + 0.12 * (t * 1.6).sin()));
    for (i, (fx, fy)) in [(0.16, 0.3), (0.84, 0.3), (0.06, 0.62), (0.94, 0.62), (0.5, 0.05)].into_iter().enumerate() {
        let a = (t * 0.9 + i as f32 * 1.37).sin().max(0.0).powi(6);
        if a > 0.05 {
            jewel::sparkle(vec2(f.x + f.w * fx, f.y + f.h * fy), 9.0 * m * a, 0.0, fade(WHITE, a));
        }
    }
}


/// A little cloud: three circles about `c`, `r` the isle's radius.
fn puff(c: Vec2, r: f32, col: Color) {
    for (dx, dy, k) in [(-0.55, 0.2, 0.6), (0.55, 0.2, 0.6), (0.0, -0.1, 0.8)] {
        draw_circle(c.x + dx * r, c.y + dy * r, k * r, col);
    }
}

/// One isle of a road at `c`: a cloud, lit gold when `on`, with a sparkle where she is when `here`.
fn isle(jw: &Jewels, c: Vec2, m: f32, on: bool, here: bool, t: f32) {
    if on {
        jw.glow(c, 18.0 * m, fade(STAR_GOLD, 0.45));
    }
    puff(c, 8.0 * m, if on { WHITE } else { fade(SILVER, 0.55) }); // the rim
    puff(c, 6.8 * m, if on { CREAM_PALE } else { NIGHT_DISC });
    if on && here {
        jewel::sparkle(c + vec2(0.0, -10.0 * m), 7.0 * m * (0.8 + 0.2 * (t * 2.0).sin()), 0.0, STAR_GOLD);
    }
}

/// The way home: a road of ten cloud isles from `x0` to `x1` at height `y` (screen px), one lit per tenth of the
/// levels won, ending 36 mock px on at a castle that is warm and waiting even before the road is whole. The count
/// ("{wins}/{total}") sits under the castle, 29 mock px below `y`.
pub fn cloud_road(jw: &Jewels, x0: f32, x1: f32, y: f32, m: f32, (wins, total): (u32, usize), now: f32) {
    let lit = (wins as usize * 10 / total.max(1)).min(10);
    let at = |i: usize| vec2(x0 + (x1 - x0) * i as f32 / 9.0, y + 3.0 * m * (i as f32 * 1.3).sin());
    for i in 0..9 {
        dotted(&[at(i), at(i + 1)], 4.0 * m, 0.9 * m, if i + 1 < lit { fade(STAR_GOLD, 0.9) } else { fade(SILVER, 0.35) });
    }
    for i in 0..10 {
        isle(jw, at(i), m, i < lit, i + 1 == lit, now);
    }
    // the castle is the shared `home`, with a gold glow that is stronger once the road is whole
    let c = vec2(x1 + 36.0 * m, y + 2.0 * m);
    jw.glow(c, 44.0 * m, fade(STAR_GOLD, if lit == 10 { 0.8 } else { 0.55 }));
    home(c, 32.0 * m, 1.0, now);
    text(Style::Caption.px(10.0 * m).tint(LABEL), &format!("{wins}/{total}"), vec2(c.x, c.y + 29.0 * m), 0.5);
}

/// A round silver locket centred on `c` (radius `r`): a night disc in a silver ring and a fainter inner ring, for an
/// icon to sit in. `studs` gives the big trinket style (a gem-light `glow` behind, four studs at the compass points,
/// a heavier ring); without it, the small clasp style. `a` dims all of it.
pub fn locket(jw: &Jewels, c: Vec2, r: f32, m: f32, a: f32, glow: Option<Color>, studs: bool) {
    if let Some(g) = glow {
        jw.glow(c, r * 1.7, fade(g, 0.35 * a));
    }
    draw_circle(c.x, c.y, r, OUTLINE);
    draw_circle_lines(c.x, c.y, r, if studs { 2.2 } else { 2.0 } * m, fade(SILVER, a));
    draw_circle_lines(c.x, c.y, r - if studs { 4.5 } else { 3.5 } * m, if studs { 0.9 } else { 0.8 } * m, fade(SILVER, 0.5 * a));
    if studs {
        for j in 0..4 {
            let p = c + Vec2::from_angle(j as f32 * TAU / 4.0) * r;
            draw_circle(p.x, p.y, 2.4 * m, fade(SILVER, a));
        }
    }
}

/// The house notification dot: a faceted rose gem bead with a lit facet and a glint, a ripple that rings out
/// from it every 2.4 s like a drop landing, and one tiny star orbiting it. `mark` is drawn on it ("?", "1"...).
pub fn notify_dot(jw: &Jewels, c: Vec2, r: f32, mark: &str, now: f32) {
    let bob = c + vec2(0.0, (now * 2.2).sin() * r * 0.08);
    let u = (now / 2.4).fract();
    draw_circle_lines(bob.x, bob.y, r * (1.0 + 1.3 * u), r * 0.12 * (1.0 - u), fade(PETAL_PINK, 0.8 * (1.0 - u)));
    jw.glow(bob, r * 2.6, fade(PINK, 0.55));
    // a brilliant cut seen from above: an octagonal girdle in a dark bezel, its crown facets, a bright table
    let rot = 22.5 + (now * 0.5).sin() * 4.0; // it tilts a hair, so the light moves over the facets
    draw_poly(bob.x, bob.y, 8, r * 1.16, rot, PENDANT_RIM);
    draw_poly(bob.x, bob.y, 8, r, rot, PENDANT);
    let v = |i: usize, rr: f32| bob + Vec2::from_angle((rot + 45.0 * i as f32).to_radians()) * rr;
    for i in 0..8 {
        // each crown facet: lit from the top left, darker round the bottom right
        let lit = (Vec2::from_angle((rot + 45.0 * i as f32 + 22.5).to_radians()).dot(vec2(-0.6, -0.8)) + 1.0) / 2.0;
        draw_triangle(v(i, r), v(i + 1, r), v(i, r * 0.56), mix(PENDANT_FACET_DARK, HEART_PINK, lit));
        draw_triangle(v(i + 1, r), v(i + 1, r * 0.56), v(i, r * 0.56), mix(PENDANT_FACET, PENDANT_FACET_LIT, lit));
    }
    draw_poly(bob.x, bob.y, 8, r * 0.56, rot, PENDANT_TABLE); // the table
    draw_poly_lines(bob.x, bob.y, 8, r * 0.56, rot, r * 0.06, fade(BLUSH, 0.7));
    draw_poly_lines(bob.x, bob.y, 8, r, rot, r * 0.07, fade(BLUSH, 0.55));
    draw_circle(bob.x - r * 0.42, bob.y - r * 0.46, r * 0.13, fade(WHITE, 0.95)); // the glint
    jewel::sparkle(bob + vec2(-r * 0.42, -r * 0.46), r * 0.7 * (0.6 + 0.4 * (now * 3.0).sin().max(0.0)), 0.0, fade(WHITE, 0.9));
    if !mark.is_empty() {
        text(Style::Body.px(r * 1.35).tint(WHITE).drop(Drop::Soft).drop_tint(PENDANT_MARK), mark, vec2(bob.x, bob.y + r * 0.45), 0.5);
    }
    let orbit = bob + Vec2::from_angle(now * 2.0) * vec2(r * 1.7, r * 1.15);
    jewel::sparkle(orbit, r * 0.55 * (0.7 + 0.3 * (now * 5.0).sin()), now * 90.0, WHITE);
}

/// A round action locket of radius `r` at `c`, lit in `GEMS[gem]`: a breathing glow, a ring of tiny stars turning
/// round it, a silver rim, the gem-tinted face with `inside` drawn on it, a shine, and `label` under. True when tapped.
#[allow(clippy::too_many_arguments)]
pub fn locket_btn(jw: &Jewels, c: Vec2, r: f32, gem: usize, label: &str, m: f32, now: f32, inside: &dyn Fn(Vec2)) -> bool {
    gem_locket(jw, c, r, gem, true, label, m, now, inside)
}

/// `locket_btn` that wears its turning star ring only while `ring` (the picked one in a picker row).
#[allow(clippy::too_many_arguments)]
pub fn gem_locket(jw: &Jewels, c: Vec2, r: f32, gem: usize, ring: bool, label: &str, m: f32, now: f32, inside: &dyn Fn(Vec2)) -> bool {
    let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
    jw.glow(c, r * if ring { 2.2 } else { 1.8 } * breathe, fade(LIGHT_OF[gem], if ring { 0.5 } else { 0.3 }));
    for i in 0..if ring { 8 } else { 0 } {
        let q = c + Vec2::from_angle(i as f32 * TAU / 8.0 + now * 0.35) * (r + if r < 30.0 * m { 6.0 } else { 9.0 } * m);
        draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
    }
    draw_circle(c.x, c.y, r + 3.0 * m, OUTLINE);
    draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
    draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.28));
    draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.45), 0.9));
    draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT_OF[gem], 0.6));
    inside(c);
    draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55)); // its shine
    if !label.is_empty() {
        text(Style::CharmLabel.px(if r > 50.0 * m { 16.0 } else { 14.0 } * m).tint(SILVER), label, vec2(c.x, c.y + r + 24.0 * m), 0.5);
    }
    tapped(round_hit(c, r + 10.0 * m))
}

/// A Settings section heading at mock y: the section's `gem` with a glow, its title in Cinzel, and a dotted line out to the edge.
pub fn section_head(jw: &Jewels, k: &Mock, y: f32, gem: usize, title: &str, now: f32) {
    let m = k.m;
    jw.glow(k.p(28.0, y + 8.0), 16.0 * m, fade(GEMS[gem], 0.6));
    jw.draw(gem as u8, k.p(28.0, y + 8.0), 6.0 * m, now, 4500 + gem as u32, Pose::default());
    text(Style::SectionLabel.px(13.0 * m).tint(SILVER), title, vec2(k.p(42.0, 0.0).x, k.p(0.0, y + 13.0).y), 0.0);
    let x = k.p(48.0, 0.0).x + measure(Style::SectionLabel.px(13.0 * m), title);
    dotted(&[vec2(x, k.p(0.0, y + 9.0).y), k.p(370.0, y + 9.0)], 5.0 * m, 0.7 * m, fade(SILVER, 0.35));
}

/// A round sound charm of radius 25 mock px at `c`, lit in `gem`'s colour when `on` and dark and glowless when off.
/// Returns true when tapped (anywhere within 34 mock px).
#[allow(clippy::too_many_arguments)]
pub fn sound_charm(jw: &Jewels, c: Vec2, g: Glyph, gem: usize, label: &str, on: bool, m: f32, t: f32, phase: f32) -> bool {
    if on {
        jw.glow(c, (52.0 + 4.0 * (t * 2.0 + phase).sin()) * m, fade(LIGHT_OF[gem], 0.7));
    }
    draw_circle(c.x, c.y, 25.0 * m, if on { mix(OUTLINE, GEMS[gem], 0.45) } else { SOCKET_OFF });
    draw_circle_lines(c.x, c.y, 25.0 * m, 2.0 * m, fade(SILVER, if on { 1.0 } else { 0.45 }));
    draw_circle_lines(c.x, c.y, 20.5 * m, 0.8 * m, fade(SILVER, if on { 0.6 } else { 0.25 }));
    glyph(g, c, 24.0 * m, if on { WHITE } else { fade(SILVER, 0.4) });
    if on {
        jewel::sparkle(c + vec2(18.0, -18.0) * m, 8.0 * m * (0.8 + 0.2 * (t * 3.0 + phase).sin()), 0.0, WHITE);
    }
    text(Style::CharmLabel.px(14.0 * m).tint(if on { SILVER } else { fade(LABEL, 0.6) }), label, vec2(c.x, c.y + 44.0 * m), 0.5);
    tapped(round_hit(c, 34.0 * m))
}

/// The start of a Settings row (46 mock px tall, top at mock `ry`): its section's `gem` in a glow, then the label.
/// `soon` rows show the gem asleep (30%, no glow) and the label at 55%.
pub fn gem_row(jw: &Jewels, k: &Mock, ry: f32, gem: usize, label: &str, soon: bool, now: f32) {
    let (m, dot) = (k.m, k.p(36.0, ry + 23.0));
    if !soon {
        jw.glow(dot, 14.0 * m, fade(GEMS[gem], 0.45));
    }
    jw.draw(gem as u8, dot, 5.0 * m, now, 4600 + ry as u32, Pose { alpha: if soon { 0.3 } else { 1.0 }, ..Default::default() });
    text(Style::Body.px(16.0 * m).tint(fade(SILVER, if soon { 0.55 } else { 1.0 })), label, vec2(k.p(52.0, 0.0).x, k.p(0.0, ry + 29.0).y), 0.0);
}


/// The break as `n` moons `gap` apart, centred on `at`, that wane one a minute: a full minute left is a cream full
/// moon, part of a minute a crescent, spent a dark disc. `left` is the seconds of break remaining.
pub fn waning_moons(jw: &Jewels, at: Vec2, n: usize, left: u64, gap: f32, m: f32) {
    for i in 0..n {
        let p = at + vec2((i as f32 - (n as f32 - 1.0) / 2.0) * gap, 0.0);
        let full = (left as f32 / 60.0 - i as f32).clamp(0.0, 1.0);
        draw_circle(p.x, p.y, 7.0 * m, NIGHT_DISC);
        draw_circle_lines(p.x, p.y, 7.0 * m, 1.2 * m, fade(SILVER, 0.8));
        if full >= 1.0 {
            jw.glow(p, 14.0 * m, GLOW_WARM.with_alpha(0.6));
            draw_circle(p.x, p.y, 6.0 * m, CREAM);
        } else if full > 0.0 {
            moon(p, 6.0 * m);
        }
    }
}

/// The finished spell filling radius `rad` about `c`: its rings, the {n/7} weave of the `lit` stars (a whole spell
/// closes its loop), the six runes in small sockets, and the focus-mana orb filled to lit/n.
pub fn spell(jw: &Jewels, c: Vec2, rad: f32, n: usize, lit: usize, t: f32, m: f32) {
    let f = lit as f32 / n as f32;
    let socks = std::array::from_fn(|i| f * 25.0 >= (i + 1) as f32 * 4.0);
    spell_sockets(jw, c, rad, n, lit, socks, [0.0; 6], t, m);
}

/// `spell` with the six rune sockets set by hand: `socks[i]` lit, and `pop[i]` (1 down to 0) the swell and sparkle of
/// a socket that just lit.
#[allow(clippy::too_many_arguments)]
pub fn spell_sockets(jw: &Jewels, c: Vec2, rad: f32, n: usize, lit: usize, socks: [bool; 6], pop: [f32; 6], t: f32, m: f32) {
    let f = lit as f32 / n as f32;
    jw.glow(c, rad * 1.6, GLOW_MANA.with_alpha(0.1 + 0.25 * f));
    draw_circle_lines(c.x, c.y, rad * 1.08, 1.2 * m, fade(SILVER, 0.55));
    let turn = t * TAU / 240.0;
    dotted(&(0..120).map(|i| c + Vec2::from_angle(i as f32 * TAU / 120.0 + turn) * rad * 1.04).collect::<Vec<_>>(), 6.0 * m, 0.9 * m, fade(SILVER, 0.5));
    let star = |i: usize| c + Vec2::from_angle((i * 7 % n) as f32 / n as f32 * TAU - TAU / 4.0) * rad;
    let link = |a: usize, b: usize| draw_line(star(a).x, star(a).y, star(b).x, star(b).y, 1.0 * m, fade(SILVER, 0.55));
    for i in 1..lit {
        link(i - 1, i);
    }
    if lit == n && n > 2 {
        link(n - 1, 0);
    }
    for i in 0..n {
        let p = star(i);
        if i < lit {
            jw.glow(p, 12.0 * m, STAR_BLUE.with_alpha(0.6));
            jewel::sparkle(p, 6.0 * m, 0.0, WHITE);
        } else {
            draw_circle(p.x, p.y, 2.0 * m, DIM_VIOLET);
        }
    }
    for i in 0..GEMS.len() {
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        let p = c + Vec2::from_angle(a) * rad * 0.72;
        rune_socket(jw, i, p, socks[i], m * 14.0 / 21.0, t);
        if pop[i] > 0.0 {
            jw.glow(p, 54.0 * m * (0.4 + 0.6 * pop[i]), fade(GEMS[i], 0.7 * pop[i]));
            jewel::sparkle(p, 20.0 * m * pop[i], t * 90.0, fade(WHITE, pop[i]));
        }
    }
    mana_orb(c, rad * 0.36, f, t, 0.0, m * 0.6);
}

/// The sealed bonus as a rose wax seal of radius `r`, its edge dripped, a sparkle pressed in. Unbroken (`roll` None)
/// it breathes and asks to be tapped; broken, its halves tip apart with "+N" between them. True when tapped.
pub fn wax_seal(jw: &Jewels, at: Vec2, r: f32, roll: Option<u32>, t: f32, m: f32) -> bool {
    match roll {
        None => {
            let breathe = 1.0 + 0.04 * (t * 2.2).sin();
            let r = r * breathe;
            jw.glow(at, r * 2.4, GLOW_SEAL.with_alpha(0.45 + 0.2 * (t * 2.2).sin()));
            for i in 0..9 {
                let p = at + Vec2::from_angle(i as f32 * TAU / 9.0 + 0.3) * r * 0.86;
                draw_circle(p.x, p.y, r * 0.3, WAX_DARK);
            }
            draw_circle(at.x, at.y, r, WAX);
            draw_circle_lines(at.x, at.y, r * 0.72, 1.6 * m, fade(WAX_DARK, 0.9));
            jewel::sparkle(at, r * 0.55, 0.0, BLUSH);
            draw_arc(at.x, at.y, 24, r * 0.82, 200.0, 2.0 * m, 60.0, fade(WHITE, 0.5));
            text(Style::Caption.px(12.0 * m).tint(BLUSH), "tap to break the seal", vec2(at.x, at.y + r + 15.0 * m), 0.5);
            tapped(Rect::new(at.x - r * 1.6, at.y - r * 1.6, r * 3.2, r * 3.2 + 20.0 * m))
        }
        Some(n) => {
            for sx in [-1.0f32, 1.0] {
                let p = at + vec2(sx * r * 1.5, 6.0 * m);
                draw_arc(p.x, p.y, 24, r * 0.22, if sx < 0.0 { 100.0 } else { 280.0 }, r * 0.44, 160.0, WAX);
                jewel::sparkle(p + vec2(sx * r * 0.5, -r * 0.5), 5.0 * m, 0.0, fade(WHITE, 0.8));
            }
            jw.glow(at, r * 2.0, GLOW_CANDLE.with_alpha(0.7));
            text(Style::BigNumber.px(24.0 * m).tint(CREAM), &format!("+{n}"), vec2(at.x, at.y + 8.0 * m), 0.5);
            text(Style::Caption.px(12.0 * m).tint(BLUSH), "from your seal", vec2(at.x, at.y + r + 15.0 * m), 0.5);
            false
        }
    }
}

/// The Cloud Kingdom far away: a castle of three spires on a bank of cloud, its windows lit, `s` wide, at `alpha`.
pub fn home(c: Vec2, s: f32, alpha: f32, t: f32) {
    let u = s / 40.0;
    let cream = fade(SILVER, alpha);
    for (dx, dy, r) in [(-14.0, 8.0, 9.0), (0.0, 6.0, 12.0), (14.0, 8.0, 9.0), (-6.0, 11.0, 8.0), (8.0, 11.0, 8.0)] {
        draw_circle(c.x + dx * u, c.y + dy * u, r * u, fade(SILVER_MID, alpha * 0.8)); // its cloud bank
    }
    for (dx, wd, ht) in [(-9.0, 6.0, 16.0), (9.0, 6.0, 16.0), (0.0, 9.0, 24.0)] {
        let (x, top) = (c.x + dx * u, c.y + 2.0 * u - ht * u);
        draw_rectangle(x - wd * u / 2.0, top, wd * u, ht * u, cream);
        draw_triangle(vec2(x - wd * u * 0.7, top), vec2(x + wd * u * 0.7, top), vec2(x, top - 9.0 * u), cream);
        let glow = 0.6 + 0.4 * (t * 1.3 + dx).sin();
        draw_circle(x, top + 5.0 * u, 1.3 * u, fade(STAR_GOLD, alpha * glow)); // a lit window
    }
    draw_line(c.x, c.y - 31.0 * u, c.x, c.y - 37.0 * u, 0.8 * u, cream);
    draw_triangle(vec2(c.x, c.y - 37.0 * u), vec2(c.x + 5.0 * u, c.y - 35.5 * u), vec2(c.x, c.y - 34.0 * u), fade(PINK, alpha));
}

/// Star `i` of the heart of stars, placed by hand at `m` scale: from the dip, round the right lobe, the tip, the left lobe.
pub fn star_heart_at(c: Vec2, i: usize, m: f32) -> Vec2 {
    const AT: [(f32, f32); 10] = [(0.0, -14.0), (14.0, -29.0), (31.0, -25.0), (37.0, -7.0), (22.0, 13.0), (0.0, 32.0), (-22.0, 13.0), (-37.0, -7.0), (-31.0, -25.0), (-14.0, -29.0)];
    let (x, y) = AT[i % 10];
    c + vec2(x, y) * m
}

/// Her energy: a heart of ten stars about `c`, the first `lit` lit in order. `pop(i)` (0..1) swells star `i` as a meal lands.
pub fn star_heart(jw: &Jewels, c: Vec2, m: f32, lit: u32, pop: &dyn Fn(usize) -> f32, t: f32) {
    let on = |i: usize| (i as u32) < lit;
    for i in 0..10 {
        let (a, b, j) = (star_heart_at(c, i, m), star_heart_at(c, i + 1, m), (i + 1) % 10);
        if on(i) && on(j) {
            draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(THREAD_PINK, 0.85));
        } else {
            dotted(&[a, b], 4.0 * m, 0.7 * m, fade(SILVER, 0.35));
        }
    }
    for i in 0..10 {
        let (p, pp) = (star_heart_at(c, i, m), pop(i));
        if on(i) {
            jw.glow(p, (16.0 + 14.0 * pp) * m, fade(PINK, 0.7));
            jewel::sparkle(p, (9.0 + 5.0 * pp) * m * (0.85 + 0.15 * (t * 2.0 + i as f32).sin()), 0.0, mix(THREAD_PINK, WHITE, pp));
        } else {
            draw_circle(p.x, p.y, 2.6 * m, SOCKET);
            draw_circle_lines(p.x, p.y, 2.6 * m, 0.8 * m, fade(SILVER, 0.5));
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_fit_round_trips() {
        let r = Rect::new(20.0, 50.0, 116.0, 190.0);
        let (g, f) = mirror_rects(r);
        assert!((g.x - (r.center().x - 0.43 * r.w)).abs() < 1e-3 && (g.w - 0.86 * r.w).abs() < 1e-3);
        assert!((g.y - (r.y + 0.10 * r.h)).abs() < 1e-3 && (g.h - 0.86 * r.h).abs() < 1e-3);
        // the hole read back out of the fitted frame is the glass
        let (hx, hy, hw, hh) = ((g.x - f.x) / f.w, (g.y - f.y) / f.h, g.w / f.w, g.h / f.h);
        for (got, want) in [(hx, HOLE.0), (hy, HOLE.1), (hw, HOLE.2), (hh, HOLE.3)] {
            assert!((got - want).abs() < 1e-4);
        }
    }
}

// ---- The swipe shelf (#430): one row for seed packets and food bowls, past what fits on the screen ----

/// The shelf's own memory between frames (one shelf is on screen at a time): who asked, the scroll in px, the press
/// that started a drag (where, and the scroll then), the last frame it ran, and the page it is settling to.
#[derive(Clone, Copy)]
struct ShelfState {
    key: u8,
    off: f32,
    drag: Option<(f32, f32)>,
    seen: f64,
    page: usize,
}
thread_local! {
    static SHELF: std::cell::Cell<ShelfState> = const { std::cell::Cell::new(ShelfState { key: 0, off: 0.0, drag: None, seen: -9.0, page: 0 }) };
}

/// A row of `n` items `pitch` px apart that swipes by whole pages, so the next item peeks at the edge.
pub struct Shelf {
    area: Rect,
    pitch: f32,
    n: usize,
    off: f32,
    tap: Option<Vec2>,
}

/// How many whole items fit in a view `w` wide at `pitch`; the page size.
fn shelf_per(w: f32, pitch: f32) -> usize {
    ((w / pitch) as usize).max(1)
}
/// The farthest the row scrolls: its last item's edge meets the view's.
fn shelf_max(n: usize, w: f32, pitch: f32) -> f32 {
    (n as f32 * pitch - w).max(0.0)
}
/// How many pages the row has; one means it all fits and there is nothing to swipe.
pub fn shelf_pages(n: usize, w: f32, pitch: f32) -> usize {
    if shelf_max(n, w, pitch) == 0.0 { 1 } else { n.div_ceil(shelf_per(w, pitch)) }
}
/// The scroll that shows page `p` (the last page rests against the end, so no blank space trails the items).
pub fn shelf_off(p: usize, n: usize, w: f32, pitch: f32) -> f32 {
    ((p * shelf_per(w, pitch)) as f32 * pitch).min(shelf_max(n, w, pitch))
}
/// When everything fits: how far right of the view's left edge the row rests so it sits centred (else 0).
fn shelf_slack(n: usize, w: f32, pitch: f32) -> f32 {
    if shelf_max(n, w, pitch) == 0.0 { (w - n as f32 * pitch) / 2.0 } else { 0.0 }
}
/// A drag's release: the page it settles on and whether it was a tap. A move past 12 px turns one page, clamped.
fn shelf_release(moved: f32, cur: usize, pages: usize) -> (usize, bool) {
    if moved < -12.0 { ((cur + 1).min(pages - 1), false) } else if moved > 12.0 { (cur.saturating_sub(1), false) } else { (cur, true) }
}
/// The page whose resting scroll is nearest `off`.
pub fn shelf_page(off: f32, n: usize, w: f32, pitch: f32) -> usize {
    let d = |p: usize| (shelf_off(p, n, w, pitch) - off).abs();
    (0..shelf_pages(n, w, pitch)).min_by(|&a, &b| d(a).total_cmp(&d(b))).unwrap_or(0)
}

/// Runs the shelf for this frame. `key` tells shelves apart; when it changes, or the screen was away, the row opens on
/// the page holding item `follow`. A drag inside `area` scrolls it and lets go on a page; a tap is a press and release
/// that barely moved, so a swipe never picks what it started on.
pub fn shelf(key: u8, area: Rect, n: usize, pitch: f32, follow: usize) -> Shelf {
    let (w, now) = (area.w, get_time());
    let pages = shelf_pages(n, w, pitch);
    let mut s = SHELF.get();
    if s.key != key || now - s.seen > 0.3 {
        s.page = (follow / shelf_per(w, pitch)).min(pages - 1);
        (s.key, s.off, s.drag) = (key, shelf_off(s.page, n, w, pitch), None);
        s.off -= shelf_slack(n, w, pitch);
    }
    s.seen = now;
    let (x, mut tap) = (pointer().x, None);
    if pages > 1 && crate::pressed() && area.contains(pointer()) {
        s.drag = Some((x, s.off));
    }
    let down = super::sweep::finger_down();
    if let Some((x0, off0)) = s.drag {
        if down {
            s.off = (off0 + x0 - x).clamp(0.0, shelf_max(n, w, pitch));
        } else {
            let (page, is_tap) = shelf_release(x - x0, shelf_page(off0, n, w, pitch), pages);
            s.page = page;
            if is_tap {
                tap = Some(vec2(x0, pointer().y));
            }
            s.drag = None;
        }
    } else if crate::pressed() {
        tap = Some(pointer()); // all fits, so a press is a tap
    }
    if s.drag.is_none() {
        let to = shelf_off(s.page, n, w, pitch) - shelf_slack(n, w, pitch);
        s.off += (to - s.off) * (get_frame_time() * 14.0).min(1.0);
    }
    SHELF.set(s);
    Shelf { area, pitch, n, off: s.off, tap: tap.filter(|t| area.contains(*t)) }
}

/// Lets go of a swipe in progress and keeps the row on its page: a carried item (#617) or a sweep (#615) has the finger.
pub fn shelf_cancel() {
    let mut s = SHELF.get();
    if let Some((_, off0)) = s.drag.take() {
        s.off = off0;
        SHELF.set(s);
    }
}

impl Shelf {
    /// The item under screen point `p` in the view, if any.
    pub fn index_at(&self, p: Vec2) -> Option<usize> {
        let i = ((p.x - self.area.x + self.off) / self.pitch).floor();
        (self.area.contains(p) && i >= 0.0 && (i as usize) < self.n).then_some(i as usize)
    }
    /// How far apart the items are.
    pub fn pitch(&self) -> f32 {
        self.pitch
    }
    /// Item `i`'s centre x.
    pub fn x(&self, i: usize) -> f32 {
        self.area.x + (i as f32 + 0.5) * self.pitch - self.off
    }
    /// Whether item `i` is worth drawing: its centre is within reach of the view, so the peeking one shows.
    pub fn shown(&self, i: usize) -> bool {
        (self.x(i) - self.area.center().x).abs() < self.area.w / 2.0 + 0.6 * self.pitch
    }
    /// Cuts drawing to the view's width (full height) until `unclip`, so the peeking item is sliced at the edge.
    /// A one-page row has nothing peeking, so it is not cut and the picked bowl's glow keeps its room.
    pub fn clip(&self) {
        if shelf_pages(self.n, self.area.w, self.pitch) < 2 {
            return;
        }
        let (d, h) = (screen_dpi_scale(), screen_height());
        unsafe { get_internal_gl() }.quad_gl.scissor(Some(((self.area.x * d) as i32, 0, (self.area.w * d) as i32, (h * d) as i32)));
    }
    /// Ends `clip`.
    pub fn unclip(&self) {
        unsafe { get_internal_gl() }.quad_gl.scissor(None);
    }
    /// A tap this frame on `r`, an item's hit box, that landed in the view.
    pub fn tapped(&self, r: Rect) -> bool {
        let hit = self.tap.is_some_and(|t| r.contains(t));
        if hit {
            TICK.set(true);
        }
        hit
    }
    /// Page beads centred on `(cx, y)`: the current page a lit blush bead, the rest dim; none when all fits.
    pub fn dots(&self, jw: &Jewels, cx: f32, y: f32, m: f32, now: f32) {
        let pages = shelf_pages(self.n, self.area.w, self.pitch);
        if pages < 2 {
            return;
        }
        let here = shelf_page(self.off, self.n, self.area.w, self.pitch);
        for p in 0..pages {
            let c = vec2(cx + (p as f32 - (pages - 1) as f32 / 2.0) * 14.0 * m, y);
            if p == here {
                jw.glow(c, 9.0 * m, fade(BLUSH, 0.5 + 0.2 * (now * 2.0).sin()));
                draw_circle(c.x, c.y, 4.2 * m, BLUSH);
                draw_circle_lines(c.x, c.y, 4.2 * m, 1.0 * m, WHITE);
            } else {
                draw_circle(c.x, c.y, 3.2 * m, SOCKET);
                draw_circle_lines(c.x, c.y, 3.2 * m, 0.9 * m, fade(SILVER, 0.55));
            }
        }
    }
}

#[cfg(test)]
mod shelf_tests {
    use super::*;

    #[test]
    fn the_ninth_item_is_reachable_and_the_next_one_peeks() {
        let (w, pitch, n) = (330.0, 96.0, 9); // 3.4 items in view: three per page, a fourth peeking
        assert_eq!(shelf_pages(n, w, pitch), 3);
        assert!(shelf_per(w, pitch) == 3 && w / pitch > 3.3); // item 4 is 40% in view
        let last = shelf_off(2, n, w, pitch);
        assert!(n as f32 * pitch - last <= w + 1e-3); // item 9's far edge is in view
        assert_eq!(shelf_page(last, n, w, pitch), 2);
        assert_eq!(shelf_pages(3, w, pitch), 1); // all fit: nothing to swipe
    }

    #[test]
    fn a_release_taps_or_turns_one_page() {
        assert_eq!(shelf_release(5.0, 1, 3), (1, true)); // a short move taps
        assert_eq!(shelf_release(-40.0, 1, 3), (2, false)); // a long left goes on one page
        assert_eq!(shelf_release(-40.0, 2, 3), (2, false)); // clamped at the last page
        assert_eq!(shelf_release(40.0, 1, 3), (0, false));
        assert_eq!(shelf_release(40.0, 0, 3), (0, false));
    }

    #[test]
    fn a_row_that_fits_is_centred() {
        assert_eq!(shelf_slack(2, 358.0, 104.0), 75.0);
        assert_eq!(shelf_slack(9, 358.0, 104.0), 0.0); // paging rows rest on their pages
    }
}
