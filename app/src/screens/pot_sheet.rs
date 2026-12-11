//! "PotSheet": plant a seed in the first empty pot and pour mana on it; it becomes a bud at once.
//! Mint (green) mana grows the chosen seed's plant, violet (purple) a magic crystal; the other colours only stockpile.
use super::*;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Category, Species, GREEN, POUR, PURPLE};
use coven_meta::xp::colour_open;
use coven_meta::Save;

/// Each rarity's gem (common, dewy, starlit, moonkissed); common seeds wear plain silver.
pub const RARITY_GEM: [u8; 4] = [3, 3, 2, 5];

/// Draws a bud at `stage` with its soil (or rock) bottom centre at `base`; `h` is how tall its bloom would be.
/// `art` is the plants, the mushrooms and the crystals. Species without art yet draw nothing.
pub fn draw_stage(art: [&Plants; 3], bud: Bud, stage: Stage, base: Vec2, h: f32) {
    if let Some((set, i)) = art_of(art, bud) {
        set.draw(i, stage, base, h);
    }
}

/// The art set and index a bud draws from; None for species without art yet.
fn art_of(art: [&Plants; 3], bud: Bud) -> Option<(&Plants, usize)> {
    match bud {
        Bud::Plant(s) => match s.info().1 {
            Category::Veggies | Category::Fruits => Some((art[0], s as usize)),
            Category::Mushrooms => Some((art[1], s as usize - Species::Button as usize)),
            _ => None,
        },
        Bud::Crystal(c) => Some((art[2], c as usize)),
    }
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
    draw_ellipse(p(75.0, 94.0).x, p(75.0, 94.0).y, 53.25 * s, 10.25 * s, 0.0, FRAME);
    let saucer = ellipse_pts(p(75.0, 94.0), 52.0 * s, 9.0 * s);
    fan(p(75.0, 94.0), &saucer, |q| {
        let t = ((q.x - base.x) / s / 52.0).abs();
        if lock { hex(0x2e2556) } else { mix(WHITE, if q.x < base.x { hex(0xc8bff0) } else { hex(0xb3a8e2) }, t) }
    });
    draw_ellipse(p(75.0, 92.0).x, p(75.0, 92.0).y, 22.0 * s, 4.0 * s, 0.0, pick(0xd9d1f7, 0x241c47));
    // handle
    let handle = cubic(p(104.0, 50.0), p(122.0, 46.0), p(126.0, 68.0), p(106.0, 74.0));
    stroke(&handle, 8.0 * s, FRAME);
    stroke(&handle, 4.5 * s, pick(0xe8e3ff, 0x4a3f78));
    // bowl, gold band, shine
    let mut bowl = cubic(p(42.0, 40.0), p(42.0, 72.0), p(54.0, 90.0), p(75.0, 90.0));
    bowl.extend(cubic(p(75.0, 90.0), p(96.0, 90.0), p(108.0, 72.0), p(108.0, 40.0)));
    fan(p(75.0, 60.0), &bowl, |q| body_at(q.y));
    outline(&bowl, 3.0 * s, FRAME);
    stroke(&cubic(p(45.0, 52.0), p(50.0, 54.0), p(100.0, 54.0), p(105.0, 52.0)), 3.0 * s, pick(0xe9c46a, 0x5b4f8c));
    if !lock {
        stroke(&cubic(p(52.0, 50.0), p(52.0, 66.0), p(58.0, 78.0), p(66.0, 84.0)), 4.0 * s, fade(WHITE, 0.8));
    }
    // the rim you see into
    let rim = p(75.0, 40.0);
    draw_ellipse(rim.x, rim.y, 34.5 * s, 9.5 * s, 0.0, FRAME);
    draw_ellipse(rim.x, rim.y, 31.5 * s, 6.5 * s, 0.0, pick(0x3a2a74, 0x2e2556));
    draw_ellipse_lines(rim.x, rim.y, 30.0 * s, 6.0 * s, 0.0, 1.5 * s, if lock { hex(0x4a3f78) } else { fade(WHITE, 0.7) });
    if !lock {
        draw_ellipse(rim.x, rim.y + s, 27.0 * s, 5.0 * s, 0.0, fade(glow, 0.35));
    }
    let soil = || draw_ellipse(rim.x, rim.y + s, 27.0 * s, 6.0 * s, 0.0, hex(0x6b4a3a));
    match what {
        Cup::Empty => jewel::sparkle(rim, 7.0 * s, 0.0, WHITE),
        Cup::Seeded => {
            soil();
            draw_ellipse(rim.x, rim.y, 5.0 * s, 3.5 * s, 0.0, hex(0xf2d36b));
        }
        Cup::Locked => {
            icons::sigil_icon(jw, Icon::Locked, p(75.0, 60.0), 30.0 * s);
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
                quad(a[0], a[1], b[1], b[0], FRAME, FRAME);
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

/// `pick` is (seed card, mana colour, tapped this visit); the caller keeps the first two between visits. `roll` picks a crystal.
pub fn draw(pick: &mut (usize, u8, bool), save: &mut Save, store: &crate::store::Store, roll: u64, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let g = &save.garden;

    // the garden behind, faded: an arch outline
    let arc: Vec<Vec2> = (0..=24).map(|i| k.p(195.0, 155.0) + Vec2::from_angle(TAU / 2.0 + i as f32 / 24.0 * TAU / 2.0) * 115.0 * m).collect();
    let mut gate = vec![k.p(80.0, 280.0)];
    gate.extend(arc);
    gate.push(k.p(310.0, 280.0));
    for s in gate.windows(2) {
        draw_line(s[0].x, s[0].y, s[1].x, s[1].y, 2.0 * m, fade(SV, 0.45));
    }
    text_in(BODY, "the garden", x(195.0), y(162.0), 13.0 * m, fade(LBL, 0.45));

    sheet(&k, 244.0);
    twinkle(jw, k.p(34.0, 244.0), 24.0 * m, now, 0.0);
    twinkle(jw, k.p(311.0, 244.0), 18.0 * m, now, 1.1);
    heading("Plant a seed", k.p(20.0, 298.0), 23.0 * m, 0.0);
    let close = k.p(346.0, 290.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    // i: the seeds held, one card per species
    let mut held: Vec<(Species, usize)> = Vec::new();
    for &s in &g.seeds {
        match held.iter_mut().find(|h| h.0 == s) {
            Some(h) => h.1 += 1,
            None => held.push((s, 1)),
        }
    }
    // shortcut: only the first four species held get a card; add paging when players hold more kinds than that.
    held.truncate(4);
    pick.0 = pick.0.min(held.len().saturating_sub(1));
    text_a(BODY, "i · the seed chooses the plant", x(20.0), y(341.0), 13.0 * m, LBL, 0.0);
    for i in 0..4 {
        let r = k.r(18.0 + i as f32 * 90.5, 358.0, 82.5, 92.0);
        let Some(&(s, n)) = held.get(i) else {
            slot(r, 14.0 * m, m, if i == 0 { "no seeds" } else { "" });
            if i == 0 {
                blocked(r, "win a level for a seed ✨");
            }
            continue;
        };
        let rar = s.rarity() as usize;
        let edge = if rar == 0 { SV } else { GEMS[RARITY_GEM[rar] as usize] };
        sv(r, 14.0 * m, m);
        outline(&rrect_points(r, 14.0 * m), 2.0 * m, edge);
        if i == pick.0 && pick.1 == GREEN {
            outline(&rrect_points(grow(r, 4.0 * m), 18.0 * m), 2.0 * m, WHITE);
        }
        draw_ellipse(r.center().x, r.y + 26.0 * m, 4.0 * m, 7.0 * m, 0.0, edge);
        text_in(BODY, s.name(), r.center().x, r.y + 57.0 * m, 14.0 * m, TITLE);
        text_in(BODY, &format!("{} ×{n}", s.rarity().name()), r.center().x, r.y + 76.0 * m, 11.0 * m, LBL);
        if tapped(r) {
            on_card(pick, i);
        }
    }

    // ii: the mana, every colour with its count; mint has a job, violet from its unlock level (xp::UNLOCKS)
    let level = save.progress.level();
    if !colour_open(pick.1, level) {
        pick.1 = GREEN;
    }
    text_a(BODY, "ii · the mana chooses what grows", x(20.0), y(477.0), 13.0 * m, LBL, 0.0);
    for (i, name) in GEM_NAMES.iter().enumerate() {
        let c = vec2(x(47.5 + i as f32 * 59.0), y(513.0));
        let job = colour_open(i as u8, level);
        if job && pick.1 == i as u8 {
            let r = Rect::new(c.x - 27.0 * m, c.y - 22.0 * m, 54.0 * m, 44.0 * m);
            rrect_fill(r, 10.0 * m, |_| fade(SV, 0.12));
            outline(&rrect_points(r, 10.0 * m), 2.0 * m, WHITE);
        }
        jw.draw(i as u8, c, 12.0 * m, now, 4900 + i as u32, Pose { alpha: if job { 1.0 } else { 0.45 }, ..Default::default() });
        text_in(BODY, &format!("{name} {}", g.mana[i]), c.x, y(545.0), 12.0 * m, fade(LBL, if job { 1.0 } else { 0.6 }));
        let r = Rect::new(c.x - 28.0 * m, c.y - 26.0 * m, 56.0 * m, 64.0 * m);
        if !job {
            let wakes = coven_meta::xp::level_of(coven_meta::xp::Unlock::Colour(i as u8));
            blocked(r, &wakes.map_or(format!("{name} magic is still asleep ✨"), |lv| format!("{name} magic wakes at lv {lv} ✨")));
        } else if tapped(r) {
            on_colour(pick, i as u8);
        }
    }

    // what this pour makes, and why it can't yet
    let seed = held.get(pick.0).map(|h| h.0);
    let have = g.mana[pick.1 as usize];
    let (title, line) = match (pick.1, seed) {
        (PURPLE, _) => ("A crystal".to_string(), "violet mana grows a magic crystal"),
        (_, Some(s)) if !g.herbarium.contains(&s) => (s.name().to_string(), "new for your herbarium!"),
        (_, Some(s)) => (s.name().to_string(), "an old friend"),
        (_, None) => ("An empty pot".to_string(), "seeds come from winning levels"),
    };
    let why = if g.free_pot().is_none() {
        "every pot is growing".to_string()
    } else if pick.1 == GREEN && seed.is_none() {
        "win a level for a seed".to_string()
    } else if have < POUR {
        format!("needs {POUR} {} mana · you have {have}", GEM_NAMES[pick.1 as usize])
    } else {
        "a bud at once; it blooms after your next focus".to_string()
    };
    let ready = g.free_pot().is_some() && have >= POUR && (pick.1 == PURPLE || seed.is_some());
    let preview = k.r(18.0, 563.0, 354.0, 92.0);
    sv(preview, 16.0 * m, m);
    // ready, it shows what the pour makes: the seed's bud, or a crystal seed; otherwise an empty cup
    let (glow, what) = match (ready, pick.1, seed) {
        (true, GREEN, Some(s)) => (GEMS[GREEN as usize], Cup::Plant(Bud::Plant(s), Stage::Bud)),
        (true, _, _) => (GEMS[pick.1 as usize], Cup::Seeded),
        _ => (GEMS[GREEN as usize], Cup::Empty),
    };
    cup(jw, art, k.p(68.0, 648.0), 0.7 * m, glow, what);
    text_a(DECO, &title, x(116.0), y(594.0), 17.0 * m, TITLE, 0.0);
    text_a(SCRIPT, line, x(116.0), y(617.0), 14.0 * m, BLUSH, 0.0);
    text_a(BODY, &why, x(116.0), y(638.0), 12.0 * m, LBL, 0.0);

    // the first time mint mana is short, she says where it comes from (#230)
    let short = pick.1 == GREEN && seed.is_some() && g.free_pot().is_some() && have < POUR;
    if short && hint_once(save, "green", "mint mana comes from matching mint gems in a level ✨", k.p(195.0, 600.0)) {
        store.write(save);
    }
    let plant = k.r(18.0, 766.0, 354.0, 56.0);
    pill_button(plant, "Plant & Pour", true, m, now);
    if !ready {
        dim(plant, m);
        blocked(plant, &why);
    } else if pressed() && plant.contains(pointer()) && save.garden.pour(seed, pick.1, roll, level).is_some() {
        sfx::play("pour-mana"); // in place of the button tick
        store.write(save);
        return Some(Event::Poured); // not Back: pour-mana is the whole sound
    }
    // a seed or colour tapped this visit and not yet poured is mid-edit; one remembered from a past visit isn't
    (tapped(round_hit(close, 24.0 * m)) || outside_tap(&k, 244.0, mid_edit(pick, true), Rect::default())).then_some(Event::Back)
}

/// A card tap: pick the seed (green) and mark the visit mid-edit.
pub fn on_card(pick: &mut (usize, u8, bool), i: usize) {
    *pick = (i, GREEN, true);
}

/// A colour tap: pick it and mark the visit mid-edit.
pub fn on_colour(pick: &mut (usize, u8, bool), c: u8) {
    (pick.1, pick.2) = (c, true);
}

/// A seed or colour tapped this visit and not yet poured is mid-edit; `here` is whether the sheet is the screen now.
pub fn mid_edit(pick: &(usize, u8, bool), here: bool) -> bool {
    pick.2 && here
}

#[cfg(test)]
mod tests {
    use crate::screen::{next, Event, Screen};
    use coven_meta::garden::{Crystal, Species};

    #[test]
    fn a_pick_is_mid_edit_only_on_the_visit_it_was_tapped() {
        let mut pick = (0, 0, false);
        assert!(!super::mid_edit(&pick, true)); // just opened
        super::on_card(&mut pick, 1);
        assert!(super::mid_edit(&pick, true));
        pick.2 = false;
        super::on_colour(&mut pick, 2);
        assert!(super::mid_edit(&pick, true));
        let left = next(Screen::PotSheet, Event::Back, false).0; // x or outside tap
        assert!(!super::mid_edit(&pick, left == Screen::PotSheet));
        let poured = next(Screen::PotSheet, Event::Poured, false).0;
        assert!(!super::mid_edit(&pick, poured == Screen::PotSheet));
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
