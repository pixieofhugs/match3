//! "PotSheet": plant a seed in the first empty pot and pour mana on it; it becomes a bud at once.
//! Mint (green) mana grows the chosen seed's plant, violet (purple) a magic crystal; the other colours only stockpile.
use super::*;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Category, Species, GREEN, POUR, PURPLE};
use coven_meta::xp::colour_open;
use coven_meta::Save;

/// Each rarity's gem (common, dewy, starlit, moonkissed); common seeds wear plain silver.
pub const RARITY_GEM: [u8; 4] = [3, 3, 2, 5];

/// Draws a bud with its soil (or rock) bottom centre at `base`; `h` is how tall its bloom would be.
/// `art` is the plants, the mushrooms and the crystals. Species without art yet draw nothing.
pub fn draw_bud(art: [&Plants; 3], bud: Bud, base: Vec2, h: f32) {
    draw_stage(art, bud, Stage::Bud, base, h);
}

/// `draw_bud` at any stage.
pub fn draw_stage(art: [&Plants; 3], bud: Bud, stage: Stage, base: Vec2, h: f32) {
    let (set, i) = match bud {
        Bud::Plant(s) => match s.info().1 {
            Category::Veggies | Category::Fruits => (art[0], s as usize),
            Category::Mushrooms => (art[1], s as usize - Species::Button as usize),
            _ => return,
        },
        Bud::Crystal(c) => (art[2], c as usize),
    };
    set.draw(i, stage, base, h);
}

/// `pick` is (seed card, mana colour), kept by the caller between visits. `roll` picks a crystal.
pub fn draw(pick: &mut (usize, u8), save: &mut Save, store: &crate::store::Store, roll: u64, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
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
            *pick = (i, GREEN);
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
        if job && tapped(Rect::new(c.x - 28.0 * m, c.y - 26.0 * m, 56.0 * m, 64.0 * m)) {
            pick.1 = i as u8;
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
    let cup = k.p(68.0, 636.0);
    teacup(jw, cup, m, ready.then_some(GEMS[pick.1 as usize]));
    if let (true, GREEN, Some(s)) = (ready, pick.1, seed) {
        draw_bud(art, Bud::Plant(s), cup - vec2(0.0, 34.0 * m), 46.0 * m);
    }
    text_a(DECO, &title, x(116.0), y(594.0), 17.0 * m, TITLE, 0.0);
    text_a(SCRIPT, line, x(116.0), y(617.0), 14.0 * m, BLUSH, 0.0);
    text_a(BODY, &why, x(116.0), y(638.0), 12.0 * m, LBL, 0.0);

    let plant = k.r(18.0, 766.0, 354.0, 56.0);
    pill_button(plant, "Plant & Pour", true, m, now);
    if !ready {
        dim(plant, m);
    } else if tapped(plant) && save.garden.pour(seed, pick.1, roll, level).is_some() {
        store.write(save);
        return Some(Event::Back);
    }
    tapped(round_hit(close, 24.0 * m)).then_some(Event::Back)
}

#[cfg(test)]
mod tests {
    use coven_meta::garden::{Crystal, Species};

    #[test]
    fn art_lists_match_the_plant_table() {
        let names: Vec<&str> = Species::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(crate::plants::SPECIES[..], names[..12]);
        assert_eq!(crate::plants::MUSHROOMS[..], names[12..18]);
        let crystals: Vec<String> = Crystal::ALL.iter().map(|c| format!("{c:?}").to_lowercase()).collect();
        assert_eq!(crate::plants::CRYSTALS[..], crystals[..]);
    }
}
