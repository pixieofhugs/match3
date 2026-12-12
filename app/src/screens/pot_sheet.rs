//! "PotSheet": plant a seed in the first empty pot and pour mana on it; it becomes a bud at once.
//! Mint (green) mana grows the chosen seed's plant, violet (purple) a magic crystal; the other colours only stockpile.
use super::*;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Category, Species, GREEN, POUR, PURPLE};
use coven_meta::xp::colour_open;
use coven_meta::Save;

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
            icon::draw(Icon::Locked, p(75.0, 60.0), 30.0 * s, WHITE);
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

/// The seed packets on the sheet, in order: one per species held, with how many; mushroom seeds wait in the Caves (#439).
pub fn held(g: &coven_meta::garden::Garden) -> Vec<(Species, usize)> {
    let mut held: Vec<(Species, usize)> = Vec::new();
    for &s in g.seeds.iter().filter(|s| !s.grows_in_caves()) {
        match held.iter_mut().find(|h| h.0 == s) {
            Some(h) => h.1 += 1,
            None => held.push((s, 1)),
        }
    }
    held
}

/// `pick` is (seed card, mana colour); the caller keeps it between visits. `roll` picks a crystal.
pub fn draw(pick: &mut (usize, u8), save: &mut Save, store: &crate::store::Store, roll: u64, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let g = &save.garden;

    text(Style::ScreenTitle, "plant a seed", k.p(195.0, 62.0), 0.5);
    let close = k.p(350.0, 52.0);
    let close_tap = corner_btn(jw, close, 20.0 * m, Icon::Close, m);

    let held = held(g);
    pick.0 = pick.0.min(held.len().saturating_sub(1));
    let level = save.progress.level();
    if !colour_open(pick.1, level) {
        pick.1 = GREEN;
    }
    let seed = held.get(pick.0).map(|h| h.0);
    let have = g.mana[pick.1 as usize];
    let ready = g.free_pot().is_some() && have >= POUR && (pick.1 == PURPLE || seed.is_some());

    // the hero: her teacup, and over it a happy little cloud that rains the picked mana in (planting's sound is droplets)
    let cup_base = k.p(195.0, 426.0);
    let (glow, what) = match (ready, pick.1, seed) {
        (true, GREEN, Some(s)) => (GEMS[GREEN as usize], Cup::Plant(Bud::Plant(s), Stage::Bud)),
        (true, _, _) => (GEMS[pick.1 as usize], Cup::Seeded),
        _ => (GEMS[GREEN as usize], Cup::Empty),
    };
    let tint = LIGHT[pick.1 as usize];
    let cl = k.p(195.0, 168.0);
    if ready {
        // rain: drops of the picked colour falling from the cloud into the cup
        for j in 0..12 {
            let u = (now * 1.1 + jewel::hash(j, 7)).fract();
            let x = cl.x + (jewel::hash(j, 8) - 0.5) * 88.0 * m;
            let p = vec2(x * 0.7 + cl.x * 0.3 * u + x * 0.3 * (1.0 - u), cl.y + 30.0 * m + u * 140.0 * m); // down to the rim, narrowing a little into the cup
            jw.glow(p, 9.0 * m, fade(tint, 0.5));
            drop(p, 5.0 * m, fade(mix(GEMS[pick.1 as usize], WHITE, 0.2), 1.0 - u * 0.3));
        }
    }
    cup(jw, art, cup_base, 1.35 * m, glow, what);
    rain_cloud(jw, cl, 1.0 * m, tint, ready, now);

    // the mana: six drops in a row under the cup; tap one to choose the rain
    for (i, name) in GEM_NAMES.iter().enumerate() {
        let c = k.p(60.0 + i as f32 * 54.0, 474.0);
        let job = colour_open(i as u8, level);
        let on = job && pick.1 == i as u8;
        if on {
            jw.glow(c, 40.0 * m, fade(LIGHT[i], 0.75));
        }
        drop(c + vec2(0.0, 2.0 * m), 19.0 * m, if on { mix(OUTLINE, GEMS[i], 0.45) } else { SOCKET_OFF });
        drop_line(c + vec2(0.0, 2.0 * m), 19.0 * m, 1.8 * m, fade(SILVER, if on { 1.0 } else if job { 0.6 } else { 0.25 }));
        jw.draw(i as u8, c + vec2(0.0, 6.0 * m), 9.0 * m, now, 4900 + i as u32, Pose { alpha: if job { 1.0 } else { 0.3 }, ..Default::default() });
        text(Style::Caption.px(12.0 * m).tint(fade(LABEL, if job { 1.0 } else { 0.5 })), &g.mana[i].to_string(), vec2(c.x, c.y + 36.0 * m), 0.5);
        let r = Rect::new(c.x - 26.0 * m, c.y - 30.0 * m, 52.0 * m, 72.0 * m);
        if !job {
            let wakes = coven_meta::xp::level_of(coven_meta::xp::Unlock::Colour(i as u8));
            blocked(r, &wakes.map_or(format!("{name} magic is still asleep ✨"), |lv| format!("{name} magic is napping till lv {lv} ✨")));
        } else if tapped(r) {
            pick.1 = i as u8;
        }
    }

    // what this pour makes, in one line; why not, only when it can't
    let title = match (pick.1, seed) {
        (PURPLE, _) => "a magic crystal".to_string(),
        (_, Some(s)) if !g.herbarium.contains(&s) => format!("{} · new!", s.name()),
        (_, Some(s)) => s.name().to_string(),
        (_, None) => "an empty cup".to_string(),
    };
    text(Style::SpeechLarge.px(20.0 * m).tint(BLUSH), &title, vec2(k.p(195.0, 0.0).x, k.p(0.0, 548.0).y), 0.5);
    let why = if g.free_pot().is_none() {
        "every cup is busy growing!".to_string()
    } else if pick.1 == GREEN && seed.is_none() {
        "no seeds yet! a win finds one".to_string()
    } else if have < POUR {
        format!("we need {POUR} {} {MANA}, we have {have}!", GEM_NAMES[pick.1 as usize])
    } else {
        String::new()
    };
    text(Style::Caption.px(12.0 * m).tint(LABEL), &why, vec2(k.p(195.0, 0.0).x, k.p(0.0, 570.0).y), 0.5);

    // the seeds stand in her seed tin; the picked packet lifts out
    let tin = k.r(30.0, 646.0, 330.0, 52.0);
    let back = Rect::new(tin.x + 8.0 * m, tin.y - 10.0 * m, tin.w - 16.0 * m, 16.0 * m);
    if !held.is_empty() {
        rrect_fill(back, 8.0 * m, |_| TIN_MINT_DEEP); // the tin's inside back wall
    }
    // one shelf for every kind held: 3.4 packets in view, the next peeking over the tin's edge
    let shelf = parts::shelf(1, Rect::new(tin.x, tin.y - 80.0 * m, tin.w, 140.0 * m), held.len(), 96.0 * m, pick.0);
    shelf.clip();
    for (i, &(s, n)) in held.iter().enumerate() {
        if !shelf.shown(i) {
            continue;
        }
        let x = shelf.x(i);
        let gem = RARITY_GEM[s.rarity() as usize];
        let on = i == pick.0 && pick.1 == GREEN;
        let c = vec2(x, tin.y - if on { 44.0 } else { 28.0 } * m); // most of the packet shows above the tin's rim
        if on {
            jw.glow(c, 50.0 * m, fade(LIGHT[gem as usize], 0.7));
        }
        super::bloom::packet(jw, c, 0.5 * m, gem, now);
        if n > 1 {
            text(Style::Small.px(11.0 * m).tint(CREAM), &format!("×{n}"), vec2(c.x + 22.0 * m, c.y - 20.0 * m), 0.5);
        }
        if shelf.tapped(Rect::new(x - 36.0 * m, tin.y - 76.0 * m, 72.0 * m, 136.0 * m)) {
            *pick = (i, GREEN);
        }
    }
    shelf.unclip();
    // the tin's front: mint metal, a gold rim, and a label for each packet in it
    if !held.is_empty() {
        rrect_fill(tin, 10.0 * m, |t| mix(TIN_MINT, TIN_MINT_DEEP, t));
        draw_rectangle(tin.x, tin.y, tin.w, 6.0 * m, TIN_LID);
        outline(&rrect_points(tin, 10.0 * m), 1.5 * m, OUTLINE);
    }
    let ink = SHEET_INK;
    if held.is_empty() {
        super::garden::seed_tin(jw, tin.center() - vec2(0.0, 24.0 * m), 56.0 * m, m, now, 0);
    }
    for (i, &(s, _)) in held.iter().enumerate().filter(|&(i, _)| (shelf.x(i) - tin.center().x).abs() < tin.w / 2.0 - 34.0 * m) { // a label never spills off the tin
        text(Style::Speech.px(15.0 * m).tint(ink), s.name(), vec2(shelf.x(i), tin.center().y + 10.0 * m), 0.5);
    }
    shelf.dots(jw, tin.center().x, tin.bottom() + 9.0 * m, m, now);
    let plant = k.r(36.0, 716.0, 318.0, 62.0);
    if ready {
        crate::ribbon_btn(jw, plant, "Water it!", Style::Ribbon, m, now, true); // hidden, not dimmed, when it can't act (#595 pending)
    }
    // the first time mint mana is short, she says where it comes from (#230)
    let short = pick.1 == GREEN && seed.is_some() && g.free_pot().is_some() && have < POUR;
    if short && hint_once(save, "green", &format!("we need more {0} {MANA}! matching {0} gems in a level makes it ✨", colour_name(GREEN)), k.p(195.0, 600.0)) {
        store.write(save);
    }
    if ready && pressed() && plant.contains(pointer()) && save.garden.pour(seed, pick.1, roll, level).is_some() {
        sfx::play("pour-mana"); // in place of the button tick
        store.write(save);
        return Some(Event::Poured); // not Back: pour-mana is the whole sound
    }
    close_tap.then_some(Event::Back)
}

/// A raindrop centred a little below `c`: a round belly and a pointed top, `r` its belly radius.
fn drop(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x, c.y, r, col);
    draw_triangle(c + vec2(-r * 0.92, -r * 0.38), c + vec2(r * 0.92, -r * 0.38), c + vec2(0.0, -r * 2.0), col);
}

/// A raindrop's outline, as `drop`.
fn drop_line(c: Vec2, r: f32, w: f32, col: Color) {
    let mut pts: Vec<Vec2> = (0..=40).map(|i| c + Vec2::from_angle((-24.0 + i as f32 * 228.0 / 40.0).to_radians()) * r).collect();
    pts.push(c + vec2(0.0, -r * 2.0));
    pts.push(pts[0]);
    for a in pts.windows(2) {
        draw_line(a[0].x, a[0].y, a[1].x, a[1].y, w, col);
    }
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
        for s in Species::ALL {
            let drawn = matches!(s.info().1, Category::Veggies | Category::Fruits | Category::Mushrooms);
            assert_eq!(art_slot(Bud::Plant(s)).is_some(), drawn, "{}", s.name());
        }
        assert!(Crystal::ALL.iter().all(|&c| art_slot(Bud::Crystal(c)).is_some()));
    }

    #[test]
    fn art_lists_match_the_plant_table() {
        let names: Vec<&str> = Species::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(crate::plants::SPECIES[..], names[..12]);
        assert_eq!(crate::plants::MUSHROOMS[..], names[12..18]);
        let crystals: Vec<String> = Crystal::ALL.iter().map(|c| format!("{c:?}").to_lowercase()).collect();
        assert_eq!(crate::plants::CRYSTALS[..], crystals[..]);
    }
}
