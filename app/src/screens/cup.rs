//! The teacup and plant art the Garden, Bloom, Herbarium, Feed and Win share, and the happy rain cloud.
use super::*;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Category, Species, GREEN, PURPLE};

/// Each rarity's gem (common, dewy, starlit, moonkissed); common seeds wear plain silver.
pub const RARITY_GEM: [u8; 4] = [3, 3, 2, 5];

/// The bloom height that keeps `bud`'s bloom no wider than `max_w`, for a `h` tall one.
pub fn bloom_h_fit(art: [&Plants; 3], bud: Bud, h: f32, max_w: f32) -> f32 {
    art_of(art, bud).map_or(h, |(set, i)| set.bloom_h_fit(i, h, max_w))
}

/// Draws a bud at `stage` with its soil (or rock) bottom centre at `base`; `h` is how tall its bloom would be.
/// `art` is the plants, the mushrooms and the crystals. Species without art yet draw nothing.
pub fn draw_stage(art: [&Plants; 3], bud: Bud, stage: Stage, base: Vec2, h: f32) {
    if let Some((set, i)) = art_of(art, bud) {
        set.draw(i, stage, base, h);
    }
}

/// Whether `bud` has art to draw (`draw_stage` draws nothing without).
pub fn has_art(bud: Bud) -> bool {
    art_slot(bud).is_some()
}

/// Which art set (0 plants, 1 mushrooms, 2 crystals) and index a bud draws from; None without art yet.
fn art_slot(bud: Bud) -> Option<(usize, usize)> {
    match bud {
        Bud::Plant(s) => match s.info().1 {
            Category::Veggies | Category::Fruits => Some((0, s as usize)),
            Category::Mushrooms => Some((1, s as usize - Species::Button as usize)),
            _ => None,
        },
        Bud::Crystal(c) => Some((2, c as usize)),
    }
}

pub fn art_of(art: [&Plants; 3], bud: Bud) -> Option<(&Plants, usize)> {
    art_slot(bud).map(|(set, i)| (art[set], i))
}

/// What a garden teacup holds.
#[derive(Clone, Copy)]
pub enum Cup {
    Locked,
    Empty,
    Seeded,
    /// A plant or crystal at a stage; a bloom gets two sparkles.
    Plant(Bud, Stage),
}

/// Its mana glow: mint for plants (green mana), violet for crystals.
pub fn bud_glow(bud: Bud) -> Color {
    GEMS[if matches!(bud, Bud::Crystal(_)) { PURPLE } else { GREEN } as usize]
}

/// A garden teacup (`.cup`), drawn like the polish page's "Teacups, not mugs" `cup()`: a rim you see into, a gold band,
/// a shine, a handle, a saucer and a `glow` behind (none when locked). Coordinates are that page's 150×110 box,
/// `s` screen px per unit, with the saucer's bottom centre at `base`. A plant's mound sits inside the rim.
pub fn cup(jw: &Jewels, art: [&Plants; 3], base: Vec2, s: f32, glow: Color, what: Cup) {
    let p = |x: f32, y: f32| base + vec2(x - 75.0, y - 103.0) * s;
    let lock = matches!(what, Cup::Locked);
    let pick = |lit: u32, dim: u32| hex(if lock { dim } else { lit });
    let (top, bot) = (pick(0xf4f1ff, 0x4a3f78), pick(0xbdb2ea, 0x2e2556));
    let body_at = |y: f32| mix(top, bot, ((y - base.y) / s + 63.0) / 50.0);
    if !lock {
        jw.glow(p(75.0, 60.0), 62.0 * s, fade(glow, 0.75));
    }
    // saucer
    draw_ellipse(p(75.0, 94.0).x, p(75.0, 94.0).y, 53.25 * s, 10.25 * s, 0.0, OUTLINE);
    let saucer = ellipse_pts(p(75.0, 94.0), 52.0 * s, 9.0 * s);
    fan(p(75.0, 94.0), &saucer, |q| {
        let t = ((q.x - base.x) / s / 52.0).abs();
        if lock { CUP_LOCKED } else { mix(WHITE, if q.x < base.x { CUP_LIT } else { CUP_SHADE }, t) }
    });
    draw_ellipse(p(75.0, 92.0).x, p(75.0, 92.0).y, 22.0 * s, 4.0 * s, 0.0, pick(0xd9d1f7, 0x241c47));
    // handle
    let handle = cubic(p(104.0, 50.0), p(122.0, 46.0), p(126.0, 68.0), p(106.0, 74.0));
    stroke(&handle, 8.0 * s, OUTLINE);
    stroke(&handle, 4.5 * s, pick(0xe8e3ff, 0x4a3f78));
    // bowl, gold band, shine
    let mut bowl = cubic(p(42.0, 40.0), p(42.0, 72.0), p(54.0, 90.0), p(75.0, 90.0));
    bowl.extend(cubic(p(75.0, 90.0), p(96.0, 90.0), p(108.0, 72.0), p(108.0, 40.0)));
    fan(p(75.0, 60.0), &bowl, |q| body_at(q.y));
    outline(&bowl, 3.0 * s, OUTLINE);
    stroke(&cubic(p(45.0, 52.0), p(50.0, 54.0), p(100.0, 54.0), p(105.0, 52.0)), 3.0 * s, pick(0xe9c46a, 0x5b4f8c));
    if !lock {
        stroke(&cubic(p(52.0, 50.0), p(52.0, 66.0), p(58.0, 78.0), p(66.0, 84.0)), 4.0 * s, fade(WHITE, 0.8));
    }
    // the rim you see into
    let rim = p(75.0, 40.0);
    draw_ellipse(rim.x, rim.y, 34.5 * s, 9.5 * s, 0.0, OUTLINE);
    draw_ellipse(rim.x, rim.y, 31.5 * s, 6.5 * s, 0.0, pick(0x3a2a74, 0x2e2556));
    draw_ellipse_lines(rim.x, rim.y, 30.0 * s, 6.0 * s, 0.0, 1.5 * s, if lock { CUP_RIM_LOCKED } else { fade(WHITE, 0.7) });
    if !lock {
        draw_ellipse(rim.x, rim.y + s, 27.0 * s, 5.0 * s, 0.0, fade(glow, 0.35));
    }
    let soil = || draw_ellipse(rim.x, rim.y + s, 27.0 * s, 6.0 * s, 0.0, CUP_SOIL);
    match what {
        Cup::Empty => jewel::sparkle(rim, 7.0 * s, 0.0, WHITE),
        Cup::Seeded => {
            soil();
            draw_ellipse(rim.x, rim.y, 5.0 * s, 3.5 * s, 0.0, SUN_GOLD);
        }
        Cup::Locked => {
            State::Locked { why: "", at_level: None }.paint(None, Shape::Round(p(75.0, 56.0), 24.0 * s), s);
        }
        Cup::Plant(bud, stage) => {
            soil();
            if let Some((set, i)) = art_of(art, bud) {
                // the sprite shows above the rim, and inside its front half; a sprout is at least 60% of the rim wide
                let (at, h, w) = (p(75.0, 46.0), 58.0 * s, 40.0 * s);
                set.draw_in(i, stage, at, h, w, Rect::new(-1e6, -1e6, 2e6, rim.y + 1e6));
                set.draw_in(i, stage, at, h, w, Rect::new(rim.x - 31.5 * s, rim.y, 63.0 * s, 1e6));
            }
            // the front lip over the mound: bowl down to below the mound, then the rim's front stroke
            let front = |rx: f32, ry: f32| -> Vec<Vec2> { (0..=24).map(|i| rim + Vec2::from_angle(i as f32 / 24.0 * TAU / 2.0) * vec2(rx, ry) * s).collect() };
            let (inner, outer) = (front(31.5, 6.5), front(34.5, 9.5));
            for a in inner.windows(2) {
                let (lo0, lo1) = (vec2(a[0].x, p(0.0, 50.0).y), vec2(a[1].x, p(0.0, 50.0).y));
                quad(a[0], a[1], lo1, lo0, body_at(a[0].y), body_at(lo0.y));
            }
            for (a, b) in inner.windows(2).zip(outer.windows(2)) {
                quad(a[0], a[1], b[1], b[0], OUTLINE, OUTLINE);
            }
            if let Cup::Plant(_, Stage::Bloom) = what {
                let hu = 58.0;
                jewel::sparkle(p(118.0, 6.0 - hu * 0.5), 7.0 * s, 0.0, WHITE);
                jewel::sparkle(p(30.0, 14.0 - hu * 0.3), 5.0 * s, 0.0, WHITE);
            }
        }
    }
}

/// A closed ellipse outline, clockwise from the right.
fn ellipse_pts(c: Vec2, rx: f32, ry: f32) -> Vec<Vec2> {
    (0..64).map(|i| c + Vec2::from_angle(i as f32 * TAU / 64.0) * vec2(rx, ry)).collect()
}

/// An SVG cubic Bézier as 16 segments.
fn cubic(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Vec<Vec2> {
    (0..=16).map(|i| i as f32 / 16.0).map(|t| a * (1.0 - t).powi(3) + b * 3.0 * t * (1.0 - t).powi(2) + c * 3.0 * t * t * (1.0 - t) + d * t.powi(3)).collect()
}

/// An open line with round joins and caps.
fn stroke(pts: &[Vec2], w: f32, col: Color) {
    for q in pts.windows(2) {
        draw_line(q[0].x, q[0].y, q[1].x, q[1].y, w, col);
    }
    for q in pts {
        draw_circle(q.x, q.y, w / 2.0, col);
    }
}

/// Fills the star-shaped outline `pts` from `c`, coloured per point (so gradients come free).
fn fan(c: Vec2, pts: &[Vec2], col: impl Fn(Vec2) -> Color) {
    let v = |q: Vec2| Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, col(q));
    let n = pts.len() as u16;
    let vertices = std::iter::once(v(c)).chain(pts.iter().map(|&q| v(q))).collect();
    let indices = (0..n).flat_map(|i| [0, 1 + i, 1 + (i + 1) % n]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// A happy rain cloud, tinted by the mana it rains: puffs, a smile and blushes. Sleepy and grey when there's nothing to pour.
pub fn rain_cloud(jw: &Jewels, c: Vec2, s: f32, tint: Color, raining: bool, now: f32) {
    let c = c + vec2(0.0, (now * 1.6).sin() * 3.0 * s);
    let body = if raining { mix(WHITE, tint, 0.3) } else { CLOUD_DRY };
    jw.glow(c, 110.0 * s, fade(if raining { tint } else { SILVER }, 0.35));
    let puffs = [(-48.0, 8.0, 26.0), (48.0, 8.0, 26.0), (-22.0, -6.0, 34.0), (22.0, -4.0, 32.0), (0.0, 10.0, 30.0)];
    for (dx, dy, r) in puffs {
        draw_circle(c.x + dx * s, c.y + dy * s, (r + 2.5) * s, fade(SILVER, 0.9));
    }
    for (dx, dy, r) in puffs {
        draw_circle(c.x + dx * s, c.y + dy * s, r * s, body);
    }
    let ink = SHEET_INK;
    for ex in [-15.0, 15.0] {
        let e = c + vec2(ex, 2.0) * s;
        if raining {
            // happy closed eyes: little upside-down arcs
            let pts: Vec<Vec2> = (0..=10).map(|i| e + Vec2::from_angle(TAU / 2.0 + i as f32 / 10.0 * TAU / 2.0) * 5.0 * s).collect();
            for a in pts.windows(2) {
                draw_line(a[0].x, a[0].y, a[1].x, a[1].y, 1.8 * s, ink);
            }
        } else {
            draw_line(e.x - 5.0 * s, e.y, e.x + 5.0 * s, e.y, 1.6 * s, ink); // asleep
        }
        draw_circle(e.x + ex * 0.5 * s, e.y + 8.0 * s, 4.5 * s, CHEEK.with_alpha(0.6));
    }
    if raining {
        let pts: Vec<Vec2> = (0..=10).map(|i| c + vec2(0.0, 6.0 * s) + Vec2::from_angle(i as f32 / 10.0 * TAU / 2.0) * 6.0 * s).collect();
        for a in pts.windows(2) {
            draw_line(a[0].x, a[0].y, a[1].x, a[1].y, 1.8 * s, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use coven_meta::garden::{Crystal, Species};
    use super::*;

    #[test]
    fn has_art_matches_the_categories_art_of_draws() {
        let _serial = crate::ui::local::serial();
        for s in Species::ALL {
            let drawn = matches!(s.info().1, Category::Veggies | Category::Fruits | Category::Mushrooms);
            assert_eq!(art_slot(Bud::Plant(s)).is_some(), drawn, "{}", s.name());
        }
        assert!(Crystal::ALL.iter().all(|&c| art_slot(Bud::Crystal(c)).is_some()));
    }

    #[test]
    fn art_lists_match_the_plant_table() {
        let _serial = crate::ui::local::serial();
        let names: Vec<&str> = Species::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(crate::plants::SPECIES[..], names[..12]);
        assert_eq!(crate::plants::MUSHROOMS[..], names[12..18]);
        let crystals: Vec<String> = Crystal::ALL.iter().map(|c| format!("{c:?}").to_lowercase()).collect();
        assert_eq!(crate::plants::CRYSTALS[..], crystals[..]);
    }
}
