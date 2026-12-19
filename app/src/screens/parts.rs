//! Shared drawn pieces that more than one screen places: the mana orb, rune sockets, the beaded garland and its
//! charms. Change one here and every screen that uses it follows.
use super::*;
use crate::ui::local::Local;

/// Focus mana (sky, the focus gem's colour): liquid starlight rising to `f` in a glass orb of radius `r`, with a
/// moving surface, motes drifting up through it and a gold crest near full. `surge` lifts the wave as a star lands.
/// `par` is the par line as a fraction of the glass (#1007): the mana above it is gold. `tint` fills it in that gem's colour (an attuned focus, #449).
#[allow(clippy::too_many_arguments)]
pub fn mana_orb(c: Vec2, r: f32, f: f32, t: f32, surge: f32, par: Option<f32>, tint: Option<usize>, m: f32) {
    let (deep, mid) = tint.map_or((MANA_DEEP, MANA_MID), |g| (mix(GEMS[g], BLACK, 0.45), mix(GEMS[g], WHITE, 0.1)));
    let par_y = par.map(|p| c.y + r - 2.0 * r * p);
    let blend_height = 0.12 * r;
    draw_circle(c.x, c.y, r + 10.5 * m, SILVER_DEEP); // the silver rim, light from the top
    draw_circle_lines(c.x, c.y, r + 8.0 * m, 3.0 * m, TITLE);
    draw_circle_lines(c.x, c.y, r + 1.5 * m, 1.5 * m, DIM_VIOLET);
    draw_circle(c.x, c.y, r, ORB_GLASS);
    let level = c.y + r - 2.0 * r * f;
    let amp = (2.0 + 4.0 * surge) * m;
    let wave = |x: f32, ph: f32| level + amp * ((x - c.x) / (11.0 * m) + t * 1.7 + ph).sin() + amp * 0.5 * ((x - c.x) / (19.0 * m) - t * 1.1 + ph).sin();
    let crest = mix(LIGHT[4], CREAM, ((f - 0.8) / 0.2).clamp(0.0, 1.0));
    let col = |y: f32| {
        let u = ((c.y + r - y) / (2.0 * r)).clamp(0.0, 1.0); // 0 at the bottom of the orb
        let top = ((c.y + r - level) / (2.0 * r)).max(0.01);
        let v = (u / top).min(1.0); // 0 at the bottom of the mana, 1 at its surface
        let blue = if v < 0.8 { mix(deep, mid, v / 0.8) } else { mix(mid, crest, (v - 0.8) / 0.2) };
        // above par the mana is gold: honey at the boundary, bright at the surface; a soft few px blend between
        match par_y {
            Some(py) => {
                let g = crate::ui::light::ease((py - y) / blend_height + 0.5);
                let w = ((py - y) / (py - level).max(1.0)).clamp(0.0, 1.0);
                mix(blue, mix(PAR_GOLD_DEEP, PAR_GOLD_HI, w), g)
            }
            None => blue,
        }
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
                // colour only blends linearly between a quad's corners, so the par line needs rows of its own: cut the strip there and at even steps
                let (top, bot) = (ta.min(tb), ba.max(bb));
                let mut ys: Vec<f32> = (0..=8).map(|k| top + (bot - top) * k as f32 / 8.0).collect();
                if let Some(py) = par_y {
                    ys.extend((-2..=2).map(|i| py + i as f32 * blend_height * 0.25).filter(|y| (top..bot).contains(y)));
                }
                ys.sort_by(f32::total_cmp);
                let v = |x: f32, y: f32| {
                    let (t, b) = if x == x0 { (ta, ba) } else { (tb, bb) };
                    Vertex::new(x, y.clamp(t, b), 0.0, 0.0, 0.0, fade(col(y.clamp(t, b)), a))
                };
                let vertices: Vec<Vertex> = ys.iter().flat_map(|&y| [v(x0, y), v(x1, y)]).collect();
                let indices = (0..ys.len() as u16 - 1).flat_map(|k| [2 * k, 2 * k + 1, 2 * k + 3, 2 * k, 2 * k + 3, 2 * k + 2]).collect();
                draw_mesh(&Mesh { vertices, indices, texture: None });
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
                // in the gold the motes are bigger and cream
                let gold = par_y.is_some_and(|py| y < py);
                jewel::sparkle(vec2(x, y), (2.0 + 2.0 * jewel::hash(9300, i)) * if gold { 1.5 } else { 1.0 } * m, 0.0, fade(if gold { CREAM } else { WHITE }, 0.85 * a));
            }
        }
    }
    dotted_ring(&circle_pts(c, r - 4.0 * m, 64), 5.0 * m, 0.6 * m, fade(SILVER, 0.35));
    // the glass: a curved shine top-left, tapering at both ends, a small glint and a sky bounce at the bottom
    for (w, a) in [(4.0, 0.12), (2.5, 0.25), (1.5, 0.5)] {
        draw_arc(c.x, c.y, 48, r - 10.0 * m, 200.0 + (4.0 - w) * 6.0, w * m, 60.0 - (4.0 - w) * 12.0, fade(WHITE, a));
    }
    draw_circle(c.x - 0.28 * r, c.y - 0.62 * r, 3.0 * m, fade(WHITE, 0.8));
    draw_arc(c.x, c.y, 48, r - 6.0 * m, 40.0, 2.5 * m, 100.0, fade(LIGHT[4], 0.35));
}


/// Level `level`'s par as a fraction of an orb holding `moves`, or None when it has no par (#1007).
pub fn par_frac(level: usize, moves: u32) -> Option<f32> {
    Some(coven_meta::par::par(level)).filter(|&p| p > 0 && p < moves).map(|p| p as f32 / moves as f32)
}

/// The par bonus as one more reward beside the goals: a seed in a gold ring, "bonus" under it (#1007).
pub fn par_bonus(jw: &Jewels, at: Vec2, now: f32, m: f32) {
    jw.glow(at, 26.0 * m, fade(GLOW_GOLD, 0.25 + 0.08 * (now * 2.0).sin()));
    draw_poly(at.x, at.y, 40, 19.0 * m, 0.0, OUTLINE);
    draw_arc(at.x, at.y, 48, 19.0 * m - 1.1 * m, 0.0, 2.2 * m, 360.0, GLOW_GOLD);
    icon::draw(Icon::Seeds, at, 26.0 * m, WHITE);
    text(Style::Small.px(11.0 * m).tint(GLOW_GOLD), "bonus", at + vec2(0.0, 32.0 * m), 0.5);
}

/// The soft fizz of gold motes rising out of an orb's surface as its last gold drains, `age` seconds in (#1007).
pub fn par_fizz(jw: &Jewels, c: Vec2, r: f32, f: f32, age: f32, m: f32) {
    let k = age / 1.4;
    if k >= 1.0 {
        return;
    }
    let y0 = c.y + r - 2.0 * r * f;
    let h = (r * r - (y0 - c.y).powi(2)).max(0.0).sqrt() * 0.8;
    for i in 0..7 {
        let q = vec2(c.x + (jewel::hash(9500, i) - 0.5) * 2.0 * h, y0 - (14.0 + 20.0 * jewel::hash(9600, i)) * m * k);
        jw.glow(q, (5.0 + 4.0 * jewel::hash(9700, i)) * m, fade(PAR_GOLD_HI, 0.8 * (1.0 - k)));
    }
}

/// The rune of an attuned focus (#449) at `p`: ringed in its colour and bright.
pub fn attuned_rune(jw: &Jewels, p: Vec2, gem: usize, m: f32, t: f32) {
    jw.glow(p, 46.0 * m, fade(GEMS[gem], 0.6 + 0.1 * (t * 2.4).sin()));
    outline(&circle_pts(p, 25.0 * m, 32), 2.0 * m, mix(GEMS[gem], WHITE, 0.4));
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

/// A silver garland sagging `sag` between `g0` and `g1`, with `beads` beads along it (every `sky`th a bigger sky bead).
/// Returns the curve, 0 to 1 along its length, to hang charms from.
pub fn garland(g0: Vec2, g1: Vec2, sag: f32, beads: usize, sky: usize, m: f32) -> impl Fn(f32) -> Vec2 {
    let gp = move |u: f32| g0.lerp(g1, u) + vec2(0.0, sag * 4.0 * u * (1.0 - u));
    for j in 0..40 {
        let (a, b) = (gp(j as f32 / 40.0), gp((j + 1) as f32 / 40.0));
        draw_line(a.x, a.y, b.x, b.y, 1.5 * m, fade(SILVER, 0.7));
    }
    for j in 0..=beads {
        let q = gp(j as f32 / beads as f32);
        draw_circle(q.x, q.y, if j % sky == 0 { 3.2 } else { 2.0 } * m, if j % sky == 0 { LIGHT[4] } else { SILVER });
    }
    gp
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

/// Main's journal prop (app/art/places, #578). Decoded at launch.
pub const SCENE_PNG: [&[u8]; 1] = [
    include_bytes!("../../art/places/journal.png"),
];

/// Uploads the decoded scene, in `SCENE_PNG` order.
pub fn set_scenes(imgs: &[Image]) {
    SCENE_TEX.with(|c| drop(c.set(imgs.iter().map(Texture2D::from_image).collect::<Vec<_>>().try_into().expect("one scene"))));
}

thread_local! {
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
    /// The scenes, uploaded once at launch (`set_scenes`).
    pub static SCENE_TEX: std::cell::OnceCell<[Texture2D; 1]> = const { std::cell::OnceCell::new() };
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
        let lit = (Vec2::from_angle((rot + 45.0 * i as f32 + 22.5).to_radians()).dot(crate::ui::theme::MOONLIGHT) + 1.0) / 2.0;
        draw_triangle(v(i, r), v(i + 1, r), v(i, r * 0.56), mix(PENDANT_FACET_DARK, HEART_PINK, lit));
        draw_triangle(v(i + 1, r), v(i + 1, r * 0.56), v(i, r * 0.56), mix(PENDANT_FACET, PENDANT_FACET_LIT, lit));
    }
    draw_poly(bob.x, bob.y, 8, r * 0.56, rot, PENDANT_TABLE); // the table
    draw_poly_lines(bob.x, bob.y, 8, r * 0.56, rot, r * 0.06, fade(BLUSH, 0.7));
    draw_poly_lines(bob.x, bob.y, 8, r, rot, r * 0.07, fade(BLUSH, 0.55));
    draw_circle(bob.x - r * 0.42, bob.y - r * 0.46, r * 0.13, fade(WHITE, 0.95)); // the glint
    jewel::sparkle_keep(bob + vec2(-r * 0.42, -r * 0.46), r * 0.7 * (0.6 + 0.4 * (now * 3.0).sin().max(0.0)), 0.0, fade(WHITE, 0.9));
    if !mark.is_empty() {
        text(Style::Body.px(r * 1.35).tint(WHITE).drop(Drop::Soft).drop_tint(PENDANT_MARK), mark, vec2(bob.x, bob.y + r * 0.45), 0.5);
    }
    let orbit = bob + Vec2::from_angle(now * 2.0) * vec2(r * 1.7, r * 1.15);
    jewel::sparkle_keep(orbit, r * 0.55 * (0.7 + 0.3 * (now * 5.0).sin()), now * 90.0, WHITE);
}

/// A Settings section heading at mock y: the section's `gem` with a glow, its title in Display, and a dotted line out to the edge.
pub fn section_head(jw: &Jewels, k: &Mock, y: f32, gem: usize, title: &str, now: f32) {
    let m = k.m;
    jw.glow(k.p(28.0, y + 8.0), 16.0 * m, fade(GEMS[gem], 0.6));
    jw.draw(gem as u8, k.p(28.0, y + 8.0), 6.0 * m, now, 4500 + gem as u32, Pose::default());
    text(Style::SectionLabel.px(13.0 * m).tint(SILVER), title, vec2(k.p(42.0, 0.0).x, k.p(0.0, y + 13.0).y), 0.0);
    let x = k.p(48.0, 0.0).x + measure(Style::SectionLabel.px(13.0 * m), title);
    dotted(&[vec2(x, k.p(0.0, y + 9.0).y), k.p(370.0, y + 9.0)], 5.0 * m, 0.7 * m, fade(SILVER, 0.35));
}


/// The break as `n` moons `gap` apart, centred on `at`, that wane one a minute: a full minute left is a cream full
/// moon, part of a minute a crescent, spent a dark disc. `left` is the seconds of break remaining.
pub fn waning_moons(at: Vec2, n: usize, left: u64, gap: f32, m: f32) {
    for i in 0..n {
        let p = at + vec2((i as f32 - (n as f32 - 1.0) / 2.0) * gap, 0.0);
        let full = (left as f32 / 60.0 - i as f32).clamp(0.0, 1.0);
        let (phase, glow) = if full >= 1.0 { (icon::Phase::FULL, GLOW_WARM.with_alpha(0.6)) } else if full > 0.0 { (icon::Phase::CRESCENT, MOON_GLOW) } else { (icon::Phase::NEW, BLANK) };
        icon::draw(Icon::Moon(phase), p, 14.0 * m, glow);
    }
}

/// The comet's frozen star count: the run it was frozen for, and the count. Kept a `Local`: FocusRun and Onboard both
/// draw the charging spell, so no one screen owns it.
static COMET: Local<(i64, usize)> = Local::new((-1, 0));

/// The star count the comet runs for: frozen at each wrap, so a new star never makes it jump mid-run. A shorter session (fewer stars) takes over at once, so the comet never runs over unlit stars.
fn comet_lit(t: f32, lit: usize) -> usize {
    let run = (t / 12.0) as i64;
    let (r, l) = COMET.get();
    if r != run || l < 2 || lit < l {
        COMET.set((run, lit));
    }
    COMET.get().1
}

/// What the spell circle is doing (#600). It is one piece on every screen that shows it, drawn only by `spell`.
#[derive(Clone, Copy)]
pub enum Spell<'a> {
    /// Focus setup: `n` minutes wound as a rose arc to the wand-tip handle, the first `socks` runes lit (`pop[i]`, 1
    /// down to 0, the swell and sparkle of one that just lit), and the minutes in the orb.
    Dial { socks: usize, pop: [f32; 6] },
    /// FocusRun: the `lit` stars weave as minutes pay, the newest `age` seconds ago; the orb fills, `orb` written in it.
    Charging { age: f32, orb: Option<(&'a str, &'a str)>, tint: Option<usize> },
    /// A spell not cast yet: dim runes and an empty orb, or `orb`'s number and word in it (Level start's moves).
    Unlit(Option<(&'a str, &'a str)>),
    /// The weave as far as `lit` got, the runes and orb filling with it; a whole spell closes its loop. A screen
    /// that casts it draws its burst over this.
    Lit,
    /// Main's Play: every rune lit round an empty orb holding the moon.
    Door,
}

/// Where rune `i` sits on a spell of radius `rad` about `c`.
pub fn spell_rune_at(c: Vec2, rad: f32, i: usize) -> Vec2 {
    c + Vec2::from_angle(-TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0) * rad * (116.0 / 150.0)
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// The step round the rim: the coprime one in 2..=n/2 nearest 0.45n (a spiky star). 4 and 6 have none, so they get
/// 2 and `spell_node` weaves two circuits (a cross, a hexagram); 3 is a plain triangle.
fn spell_stride(stars: usize) -> usize {
    (2..=stars / 2).filter(|&k| gcd(k, stars) == 1).min_by_key(|&k| (k * 100).abs_diff(stars * 45)).unwrap_or(if stars >= 4 { 2 } else { 1 })
}

/// Which rim slot the `i`th star sits on; the second circuit of a two-circuit weave starts one slot over.
fn spell_node(stars: usize, i: usize) -> usize {
    let k = spell_stride(stars);
    (i * k + if gcd(k, stars) == 1 { 0 } else { i * k / stars }) % stars
}

/// Stars in one circuit of the weave: all of them, or half of a cross / a third of a hexagram's two triangles.
fn spell_run(stars: usize) -> usize {
    let k = spell_stride(stars);
    if gcd(k, stars) == 1 { stars } else { stars / k }
}

/// The `i`th thread (1..=n) as star indices: from star `i-1` on to `i`, or, at the end of a circuit, back to its own start.
fn spell_thread(stars: usize, i: usize) -> Option<(usize, usize)> {
    let run = spell_run(stars);
    match (i.is_multiple_of(run), run > 2) {
        (false, _) => Some((i - 1, i)),
        (true, true) => Some((i - 1, i - run)),
        _ => None,
    }
}

/// Where star `i` of an `n`-star spell sits on the rim.
fn spell_star(c: Vec2, rad: f32, n: usize, i: usize) -> Vec2 {
    c + Vec2::from_angle(spell_node(n, i) as f32 / n as f32 * TAU - TAU / 4.0) * rad
}

/// A place's goal on the spell (#1442): the star where it completes (`at`, 1-based and may be past the last) and its look.
#[derive(Clone, Copy)]
pub struct Goal {
    pub at: usize,
    pub place: usize, // 0 garden, 1 caves, 2 kitchen
}

/// Whether a goal beyond this spell sits as a glyph just past the end star (#1442), or is left out.
const GOALS_PAST_END: bool = true;

/// The goals of a spell of `n` stars with `per` stars a minute: each place's remaining minutes (`Save::goal_minutes`;
/// growth is credited when the spell settles, so they count from its start) laid onto the stars. At most one per place, three in all.
pub fn spell_goals(left: [Option<u32>; 3], per: usize, n: usize) -> Vec<Goal> {
    (0..3).filter_map(|place| left[place].map(|l| Goal { at: l as usize * per, place })).filter(|g| g.at <= n || GOALS_PAST_END).collect()
}

/// Segments of SVG-style path data (absolute `M`, `L`, `C`, `Z`, every command spelled out); a curve becomes 8 segments.
fn glyph_segments(d: &str) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    let (mut cur, mut start) = (Vec2::ZERO, Vec2::ZERO);
    for (args, cmd) in d.split(['M', 'L', 'C', 'Z']).skip(1).zip(d.chars().filter(|c| c.is_ascii_alphabetic())) {
        let n: Vec<f32> = args.split([',', ' ']).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
        let pt = |i: usize| vec2(n[2 * i], n[2 * i + 1]);
        match cmd {
            'M' => (cur, start) = (pt(0), pt(0)),
            'L' => out.push((std::mem::replace(&mut cur, pt(0)), pt(0))),
            'Z' => out.push((std::mem::replace(&mut cur, start), start)),
            _ => {
                let p0 = cur;
                for i in 1..=8 {
                    let (u, v) = (i as f32 / 8.0, 1.0 - i as f32 / 8.0);
                    let e = p0 * (v * v * v) + pt(0) * (3.0 * v * v * u) + pt(1) * (3.0 * v * u * u) + pt(2) * (u * u * u);
                    out.push((std::mem::replace(&mut cur, e), e));
                }
            }
        }
    }
    out
}

/// Draws the goals' glyphs on the rim of the spell `spell` just drew: faint silver at rest, in the place's colour once
/// the weave (`lit` stars, the newest `age` seconds old) has reached it. Outside the rings, so never over a rune socket.
#[allow(clippy::too_many_arguments)]
pub fn spell_goal_marks(jw: &Jewels, c: Vec2, rad: f32, n: usize, lit: usize, age: f32, goals: &[Goal], t: f32, m: f32) {
    let su = (rad / 150.0).max(0.55 * m);
    for (k, g) in goals.iter().enumerate() {
        let past = g.at > n;
        let node = g.at.clamp(1, n) - 1;
        let beyond = goals[..k].iter().filter(|o| o.at.clamp(1, n) == g.at.clamp(1, n)).count() as f32;
        let a = (spell_node(n, node) as f32 / n as f32 + (past as u8 as f32 * 0.5 + beyond) / n as f32 * 0.8) * TAU - TAU / 4.0;
        let p = c + Vec2::from_angle(a) * rad * 1.17;
        let done = !past && lit >= g.at;
        let col = [GEMS[Gem::MINT], GEMS[Gem::VIOLET], GEMS[Gem::AMBER]][g.place];
        let (ink, size) = if done {
            let pop = if lit == g.at { super::focus_run::back_out((age / 0.5).min(1.0)) } else { 1.0 };
            jw.glow(p, 20.0 * su * pop, col.with_alpha(0.55));
            (col, 9.5 * su * pop.max(0.6) * (1.0 + 0.05 * (t * 2.4).sin()))
        } else {
            (fade(SILVER, if past { 0.35 } else { 0.6 }), 8.5 * su)
        };
        let q = |x: f32, y: f32| p + vec2(x, y) * size / 6.0;
        let path = |d: &str| glyph_segments(d).into_iter().for_each(|(a, b)| crate::ui::light::line(q(a.x, a.y), q(b.x, b.y), 1.5 * m, ink));
        let spark = |x: f32, y: f32| if done { jewel::sparkle_keep(q(x, y), 2.0 * size / 6.0, 0.0, col) };
        match g.place {
            0 => {
                // a sprout: stem, two leaves, ground line
                path("M0,6 C0,3 0,1 0,-1 M0,1 C-1,-2 -5,-2 -5.5,-4 C-3,-5 -0.5,-3.5 0,1 M0,-1 C1,-4 4.5,-5 5.5,-4 C5,-1.5 1.5,-1 0,-1 M-3,6 L3,6");
                spark(3.5, 3.5);
            }
            1 => {
                // a cut gem
                path("M-5,-1.5 L-3,-4.5 L3,-4.5 L5,-1.5 L0,5.5 Z M-5,-1.5 L5,-1.5 M-3,-4.5 L-1.5,-1.5 L0,-4.5 L1.5,-1.5 L3,-4.5 M-1.5,-1.5 L0,5.5 L1.5,-1.5");
                spark(4.5, -4.5);
            }
            _ => {
                // a lidded pot: body, rim, domed lid, knob, side handles
                path("M-4.5,-1 L-4.5,4 C-4.5,5.5 -3.5,5.5 -3,5.5 L3,5.5 C3.5,5.5 4.5,5.5 4.5,4 L4.5,-1 Z M-5.5,-1 L5.5,-1 M-4,-1 C-4,-3.5 4,-3.5 4,-1 M0,-3 L0,-4 M-1,-4 L1,-4 M-4.5,1 L-6,1 M4.5,1 L6,1");
                if done {
                    path("M-3,-4.5 C-4,-5.3 -2,-5.8 -3,-6.5 M3,-4.5 C2,-5.3 4,-5.8 3,-6.5"); // steam
                }
            }
        }
    }
}

/// The spell filling radius `rad` about `c`, in `state`: its rings, `n` stars in one circuit, or two for 4 (a cross) and 6
/// (a hexagram) (see `spell_stride`), with the first `lit` woven, the six runes in sockets and the focus-mana orb. Everything inside scales with `rad` (FocusRun's 150 is
/// 1:1), so it is the same circle at every size; `m` only sets the hairlines.
#[allow(clippy::too_many_arguments)]
pub fn spell(jw: &Jewels, c: Vec2, rad: f32, n: usize, lit: usize, state: Spell, t: f32, m: f32) {
    let u = rad / 150.0;
    let su = u.max(0.55 * m); // stars stay visible on a small spell
    let n = n.max(1);
    let f = if matches!(state, Spell::Unlit(_)) { 0.0 } else { lit as f32 / n as f32 };
    let age = if let Spell::Charging { age, .. } = state { age } else { 9.0 };
    let surge = (1.0 - age / 1.4).max(0.0);
    jw.glow(c, rad * (1.2 + 0.73 * f), GLOW_MANA.with_alpha(0.06 + 0.22 * f + 0.1 * surge));
    draw_circle_lines(c.x, c.y, rad * 1.08, 1.5 * m, fade(SILVER, 0.55));
    let turn = t * TAU / 240.0; // the dotted ring turns once every four minutes
    dotted_ring(&(0..160).map(|i| c + Vec2::from_angle(i as f32 * TAU / 160.0 + turn) * rad * 1.047).collect::<Vec<_>>(), 7.0 * m, 1.0 * m, fade(SILVER, 0.5));
    draw_circle_lines(c.x, c.y, rad, 10.0 * u, fade(SILVER, 0.12));
    let dial = matches!(state, Spell::Dial { .. });
    let minutes = n; // the dial winds minutes, every other spell is already stars
    let n = if dial { coven_meta::focus::stars_for(n) } else { n };
    let star = |i: usize| spell_star(c, rad, n, i);
    let charging = matches!(state, Spell::Charging { .. });
    for i in 1..lit {
        let Some((a, b)) = spell_thread(n, i) else { continue };
        let (p0, p1) = (star(a), star(b));
        if charging {
            // the newest threads glow, older ones settle back so the weave stays a constellation, not a tangle
            let a = 0.3 + 0.55 * ((i + 8) as f32 - lit as f32).clamp(0.0, 8.0) / 8.0;
            let p1 = if i + 1 == lit { p0.lerp(p1, (age / 0.6).min(1.0)) } else { p1 }; // the new thread draws itself
            draw_line(p0.x, p0.y, p1.x, p1.y, 1.3 * m, fade(SILVER, a));
        } else {
            draw_line(p0.x, p0.y, p1.x, p1.y, 1.0 * m, fade(SILVER, 0.55));
        }
    }
    if let (true, false, Some((a, b))) = (lit == n && n > 2, charging, spell_thread(n, n)) {
        draw_line(star(a).x, star(a).y, star(b).x, star(b).y, 1.0 * m, fade(SILVER, 0.55));
    }
    if charging && lit >= 2 {
        // a comet of light runs the woven path, start to newest star, every 12s
        let (s, env) = super::focus_run::comet(t, comet_lit(t, lit));
        let p = star(s as usize).lerp(star(s as usize + 1), s.fract());
        jw.glow(p, 14.0 * su, SPARK_BLUE.with_alpha(0.8 * env));
        jewel::sparkle(p, 5.0 * su, 45.0, fade(WHITE, env));
    }
    for i in 0..n {
        let p = star(i);
        if i < lit {
            let newest = charging && i + 1 == lit;
            let pop = super::focus_run::back_out((age / 0.5).min(1.0));
            let r = if newest { 13.0 * pop * (1.0 + 0.06 * (t * 2.4).sin()) } else { 8.0 } * su;
            jw.glow(p, r * 2.2, STAR_BLUE.with_alpha(0.7));
            jewel::sparkle_keep(p, r, 0.0, WHITE);
            if newest && age < 0.9 {
                draw_circle_lines(p.x, p.y, (6.0 + 44.0 * age) * su, 2.0 * m, fade(LIGHT[4], 1.0 - age / 0.9));
            }
        } else {
            draw_circle(p.x, p.y, 2.5 * su, DIM_VIOLET);
        }
    }
    for i in 0..GEMS.len() {
        // the runes light at every 4 minutes of a 25 (all six by minute 24), the dial's one per five minutes wound
        let on = match state {
            Spell::Dial { socks, .. } => i < socks,
            Spell::Charging { .. } | Spell::Lit => f * 25.0 >= (i + 1) as f32 * 4.0,
            Spell::Unlit(_) => false,
            Spell::Door => true,
        };
        let p = spell_rune_at(c, rad, i);
        rune_socket(jw, i, p, on, u, t);
        let pop = if let Spell::Dial { pop, .. } = state { pop[i] } else { 0.0 };
        if pop > 0.0 {
            jw.glow(p, 54.0 * u * (0.4 + 0.6 * pop), fade(GEMS[i], 0.7 * pop));
            jewel::sparkle(p, 20.0 * u * pop, t * 90.0, fade(WHITE, pop));
        }
    }
    if let Spell::Dial { .. } = state {
        // the wound part of the dial: a soft rose track from the top round to the handle, one waiting star a minute
        let at_turn = |f: f32| c + Vec2::from_angle(f * TAU - TAU / 4.0) * rad;
        draw_arc(c.x, c.y, 96, rad - 3.0 * m, -90.0, 6.0 * m, minutes as f32 * 6.0, fade(PINK, 0.28));
        draw_arc(c.x, c.y, 96, rad - 0.8 * m, -90.0, 1.6 * m, minutes as f32 * 6.0, fade(BLUSH, 0.7));
        for i in 0..minutes {
            let q = at_turn(i as f32 / 60.0);
            let tw = 0.7 + 0.3 * (t * 1.3 + i as f32 * 2.1).sin();
            jw.glow(q, 10.0 * m, STAR_BLUE.with_alpha(0.35 * tw));
            jewel::sparkle(q, if i % 5 == 0 { 7.0 } else { 5.0 } * m, 0.0, fade(STAR_PALE, tw));
        }
        // the wand-tip handle where the stars stop: the bit you turn
        let h = at_turn(minutes as f32 / 60.0);
        let pulse = 0.8 + 0.2 * (t * 2.4).sin();
        jw.glow(h, 26.0 * m, fade(PINK, 0.45 * pulse));
        draw_circle(h.x, h.y, 11.0 * m, OUTLINE);
        draw_circle(h.x, h.y, 9.5 * m, PINK_LO);
        jewel::sparkle(h, 15.0 * m * pulse, t * 30.0, WHITE);
    }
    jw.glow(c, rad * (0.6 + 0.47 * f + 0.2 * surge), ORB_HALO.with_alpha(0.3));
    mana_orb(c, SPELL_ORB * u, f, t, surge, None, if let Spell::Charging { tint, .. } = state { tint } else { None }, u);
    // what the orb says: white with a mana drop over light mana, cream over the empty glass
    let mins = minutes.to_string();
    let dark = |big: &str, small: &str| {
        text(Style::BigNumber.px(0.33 * rad).tint(CREAM), big, vec2(c.x, c.y + 0.08 * rad), 0.5);
        text(Style::Caption.px(0.115 * rad).tint(SILVER), small, vec2(c.x, c.y + 0.25 * rad), 0.5);
    };
    match state {
        Spell::Dial { .. } => dark(&mins, "min"),
        Spell::Unlit(Some((big, small))) => dark(big, small),
        Spell::Charging { orb: Some((big, small)), .. } => {
            text(Style::BigNumber.px(0.253 * rad).tint(WHITE).drop(Drop::Mana(2.0)), big, vec2(c.x, c.y + 0.02 * rad), 0.5);
            text(Style::Body.px(0.113 * rad).tint(WHITE).drop(Drop::Mana(1.5)), small, vec2(c.x, c.y + 0.19 * rad), 0.5);
        }
        Spell::Door => {
            jw.glow(c, 46.0 * u, GLOW_STAR.with_alpha(0.35));
            icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, 70.0 * u, MOON_GLOW);
        }
        _ => {}
    }
}

/// The spell's mana orb radius at a 150-radius circle; FocusRun's in-orb task row is sized from it.
pub const SPELL_ORB: f32 = 74.0;

/// Desktop preview (SIGILS_GALLERY=spell, #600): the spell in every state, at one size.
pub fn spell_sheet(jw: &Jewels) {
    let (k, t) = (Mock::new(), get_time() as f32);
    let m = k.m;
    text(Style::Heading.px(30.0 * m).tint(GALLERY_INK), "The spell", k.p(195.0, 52.0), 0.5);
    let states: [(&str, usize, usize, Spell); 6] = [
        ("Dial", 25, 0, Spell::Dial { socks: 5, pop: [0.0; 6] }),
        ("Charging", 25, 14, Spell::Charging { age: 0.3, orb: Some(("10:59", "+14 moves")), tint: None }),
        ("Unlit", 10, 0, Spell::Unlit(Some(("20", "moves")))),
        ("Unlit, woven", 25, 25, Spell::Unlit(None)),
        ("Lit", 10, 10, Spell::Lit),
        ("Door", 10, 0, Spell::Door),
    ];
    for (i, (name, n, lit, s)) in states.into_iter().enumerate() {
        let c = k.p(if i % 2 == 0 { 100.0 } else { 290.0 }, 180.0 + (i / 2) as f32 * 236.0);
        spell(jw, c, 74.0 * m, n, lit, s, t, m);
        text(Style::Gallery.px(15.0 * m).tint(LABEL), name, c + vec2(0.0, 102.0 * m), 0.5);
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

/// Star `i` of the heart of stars, placed by hand at `m` scale: the dip, the right lobe, the tip, the left lobe.
pub fn star_heart_at(c: Vec2, i: usize, m: f32) -> Vec2 {
    // sized by FULL, so a meter change fails to build until the heart is redrawn
    const AT: [(f32, f32); coven_meta::energy::FULL as usize] = [(0.0, -12.0), (30.0, -24.0), (0.0, 30.0), (-30.0, -24.0)];
    let (x, y) = AT[i % AT.len()];
    c + vec2(x, y) * m
}

/// Her energy: a heart of `FULL` stars about `c`, the first `lit` lit in order. `pop(i)` (0..1) swells star `i` as a meal lands.
pub fn star_heart(jw: &Jewels, c: Vec2, m: f32, lit: u32, pop: &dyn Fn(usize) -> f32, t: f32) {
    let on = |i: usize| (i as u32) < lit;
    let n = coven_meta::energy::FULL as usize;
    for i in 0..n {
        let (a, b, j) = (star_heart_at(c, i, m), star_heart_at(c, i + 1, m), (i + 1) % n);
        if on(i) && on(j) {
            draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(THREAD_PINK, 0.85));
        } else {
            dotted(&[a, b], 4.0 * m, 0.7 * m, fade(SILVER, 0.35));
        }
    }
    for i in 0..n {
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


// ---- The swipe shelf (#430): one row for seed packets and food bowls, past what fits on the screen ----

/// The shelf's own memory between frames (one shelf is on screen at a time): who asked, the scroll in px, the press
/// that started a drag (where, and the scroll then), the last frame it ran, and the page it is settling to. Owned by the
/// screen's own `Ui` that draws a shelf (the table, the kitchen, the trays' `SwishUi`, #1722).
#[derive(Clone, Copy)]
pub struct ShelfState {
    key: u8,
    off: f32,
    drag: Option<(f32, f32)>,
    seen: f64,
    page: usize,
}
impl Default for ShelfState {
    fn default() -> Self {
        Self { key: 0, off: 0.0, drag: None, seen: crate::ui::state::NEVER, page: 0 }
    }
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
pub fn shelf(s: &mut ShelfState, key: u8, area: Rect, n: usize, pitch: f32, follow: usize) -> Shelf {
    let (w, now) = (area.w, get_time());
    let pages = shelf_pages(n, w, pitch);
    if s.key != key || now - s.seen > 0.3 {
        s.page = (follow / shelf_per(w, pitch)).min(pages - 1);
        (s.key, s.off, s.drag) = (key, shelf_off(s.page, n, w, pitch), None);
        s.off -= shelf_slack(n, w, pitch);
    }
    s.seen = now;
    let (x, mut tap) = (pointer().x, None);
    // a one-page row tracks the press too, so a tap is only ever a release and a press that turns into a carry (#756) never taps
    if crate::pressed() && area.contains(pointer()) {
        s.drag = Some((x, s.off));
    }
    let down = super::sweep::finger_down();
    if let Some((x0, off0)) = s.drag {
        if down {
            if pages > 1 {
                s.off = (off0 + x0 - x).clamp(0.0, shelf_max(n, w, pitch));
            }
        } else {
            let (page, is_tap) = shelf_release(x - x0, shelf_page(off0, n, w, pitch), pages);
            s.page = page;
            if is_tap {
                tap = Some(vec2(x0, pointer().y));
            }
            s.drag = None;
        }
    }
    if s.drag.is_none() {
        let to = shelf_off(s.page, n, w, pitch) - shelf_slack(n, w, pitch);
        s.off += (to - s.off) * (get_frame_time() * 14.0).min(1.0);
    }
    Shelf { area, pitch, n, off: s.off, tap: tap.filter(|t| area.contains(*t)) }
}

/// Lets go of a swipe in progress and keeps the row on its page: a carried item (#617) or a sweep (#615) has the finger.
pub fn shelf_cancel(s: &mut ShelfState) {
    if let Some((_, off0)) = s.drag.take() {
        s.off = off0;
    }
}

impl Shelf {
    /// The item under screen point `p` in the view, if any.
    pub fn index_at(&self, p: Vec2) -> Option<usize> {
        let i = ((p.x - self.area.x + self.off) / self.pitch).floor();
        (self.area.contains(p) && i >= 0.0 && (i as usize) < self.n).then_some(i as usize)
    }
    /// Turns the row to the page holding item `i` when its centre is out of view, so a float home lands where it shows.
    pub fn turn_to(&self, s: &mut ShelfState, i: usize) {
        let x = self.x(i);
        if x < self.area.x || x > self.area.right() {
            s.page = (i / shelf_per(self.area.w, self.pitch)).min(shelf_pages(self.n, self.area.w, self.pitch) - 1);
        }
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
            crate::ui::control::landed(r);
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
        let _serial = crate::ui::local::serial();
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
        let _serial = crate::ui::local::serial();
        assert_eq!(shelf_release(5.0, 1, 3), (1, true)); // a short move taps
        assert_eq!(shelf_release(-40.0, 1, 3), (2, false)); // a long left goes on one page
        assert_eq!(shelf_release(-40.0, 2, 3), (2, false)); // clamped at the last page
        assert_eq!(shelf_release(40.0, 1, 3), (0, false));
        assert_eq!(shelf_release(40.0, 0, 3), (0, false));
        assert_eq!(shelf_release(5.0, 0, 1), (0, true)); // a one-page row taps on release too
        assert_eq!(shelf_release(-40.0, 0, 1), (0, false));
    }

    #[test]
    fn a_row_that_fits_is_centred() {
        let _serial = crate::ui::local::serial();
        assert_eq!(shelf_slack(2, 358.0, 104.0), 75.0);
        assert_eq!(shelf_slack(9, 358.0, 104.0), 0.0); // paging rows rest on their pages
    }

    #[test]
    fn a_float_home_off_view_turns_to_its_page() {
        let _serial = crate::ui::local::serial();
        let row = Shelf { area: Rect::new(0.0, 0.0, 330.0, 100.0), pitch: 78.0, n: 17, off: 0.0, tap: None };
        let mut s = ShelfState::default();
        row.turn_to(&mut s, 2); // in view: stays
        assert_eq!(s.page, 0);
        row.turn_to(&mut s, 9); // four per page: page 2
        assert_eq!(s.page, 2);
    }
}

#[cfg(test)]
mod spell_tests {
    use super::{glyph_segments, spell_node, spell_stride, spell_thread};
    use macroquad::prelude::vec2;

    #[test]
    fn glyph_paths_flatten_and_close() {
        let _serial = crate::ui::local::serial();
        assert_eq!(glyph_segments("M0,0 L1,0 Z").len(), 2);
        let c = glyph_segments("M0,0 C1,2 3,4 5,6");
        assert_eq!((c.len(), c[7].1), (8, vec2(5.0, 6.0)));
        // the lidded pot's body: its Z closes the lid line back to the start, no diagonal
        let pot = glyph_segments("M-4.5,-1 L-4.5,4 C-4.5,5.5 -3.5,5.5 -3,5.5 L3,5.5 C3.5,5.5 4.5,5.5 4.5,4 L4.5,-1 Z");
        assert_eq!(pot.last(), Some(&(vec2(4.5, -1.0), vec2(-4.5, -1.0))));
    }

    #[test]
    fn each_focus_minute_has_its_own_star() {
        let _serial = crate::ui::local::serial();
        for n in 1..=60 {
            let mut stars: Vec<_> = (0..n).map(|i| spell_node(n, i)).collect();
            stars.sort_unstable();
            assert!(stars.into_iter().eq(0..n), "{n} stars");
        }
        assert_eq!(spell_stride(25), 11);
        assert_eq!(spell_stride(8), 3);
    }

    #[test]
    fn no_spell_is_a_plain_polygon() {
        let _serial = crate::ui::local::serial();
        for n in 4..=60 {
            let k = spell_stride(n);
            assert!(![1, n - 1].contains(&(k % n)), "{n} stars walk the rim, stride {k}");
        }
    }

    #[test]
    fn short_spells_have_two_stars_a_minute_and_goals_land_on_them() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::{stars_for, stars_per_min};
        assert_eq!((stars_for(5), stars_for(14), stars_for(15), stars_for(25)), (10, 28, 15, 25));
        assert_eq!((stars_per_min(14), stars_per_min(15)), (2, 1));
        // 8 min spell (16 stars): a bloom 5 min off completes with star 10; a dish 9 min off is past the end
        let g = super::spell_goals([Some(5), None, Some(9)], 2, 16);
        assert_eq!((g[0].place, g[0].at, g[1].place, g[1].at), (0, 10, 2, 18));
    }

    #[test]
    fn six_minutes_is_two_clean_triangles() {
        let _serial = crate::ui::local::serial();
        let mut edges: Vec<_> = (1..=6)
            .filter_map(|i| spell_thread(6, i))
            .map(|(a, b)| {
                let (x, y) = (spell_node(6, a), spell_node(6, b));
                (x.min(y), x.max(y))
            })
            .collect();
        edges.sort_unstable();
        assert_eq!(edges, [(0, 2), (0, 4), (1, 3), (1, 5), (2, 4), (3, 5)]);
    }
}

#[cfg(test)]
mod comet_lit_tests {
    use super::comet_lit;

    #[test]
    fn a_new_star_waits_for_the_wrap_but_a_shorter_session_does_not() {
        let _serial = crate::ui::local::serial();
        assert_eq!(comet_lit(1.0, 5), 5);
        assert_eq!(comet_lit(2.0, 6), 5, "a new star never makes the comet jump mid-run");
        assert_eq!(comet_lit(13.0, 6), 6, "it takes the new star at the wrap");
        assert_eq!(comet_lit(14.0, 3), 3, "a shorter session started mid-run drops at once");
    }
}
