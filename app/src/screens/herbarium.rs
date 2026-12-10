//! "Herbarium": the collection grid, a category tab × six mana colours. Nothing can bloom until #10,
//! so every cell is a dim "not yet" shape. Veggies and Fruits switch; tapping a row shows that plant.
use super::*;
use crate::plants::{Plants, Stage, SPECIES};

/// Rarity per row, the same split in every category (design/plants.md).
const TIERS: [&str; 6] = ["common", "common", "dewy", "dewy", "starlit", "moonkissed"];

/// `sel` is [tab, row]: tab 0 veggies or 1 fruits, row 0..6 within it. The caller keeps it between frames.
pub fn draw(sel: &mut [usize; 2], jw: &Jewels, plants: &Plants) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let back = header(&k, "Herbarium");
    text_a(BODY, "0 / 144", x(374.0), y(36.0), 13.0 * m, LBL, 1.0);
    text_a(BODY, "0 shimmer", x(374.0), y(52.0), 13.0 * m, LBL, 1.0);

    // tabs: v1 has veggies and fruits; mushrooms and flowers unlock later
    for (i, (label, at, w)) in [("Veggies", 18.0, 82.0), ("Fruits", 108.0, 68.0), ("Mushrooms", 184.0, 128.0), ("Flowers", 320.0, 76.0)].into_iter().enumerate() {
        let r = k.r(at, 80.0, w, 44.0);
        let on = i == sel[0];
        if !on {
            rrect_fill(r, r.h / 2.0, |_| Color::new(0.118, 0.078, 0.282, 0.7));
            outline(&rrect_points(r, r.h / 2.0), 1.5 * m, fade(SV, 0.5));
        }
        if i == 2 {
            glyph(Glyph::Lock, vec2(r.x + 22.0 * m, r.center().y), 14.0 * m, fade(LBL, 0.7));
            text_a(BODY, label, r.x + 34.0 * m, r.center().y + 6.5 * m, 15.0 * m, fade(LBL, 0.7), 0.0);
        } else {
            tab(r, label, on, m, if i < 2 { 1.0 } else { 0.7 });
        }
        if i < 2 && tapped(r) {
            *sel = [i, 0];
        }
    }

    for i in 0..6 {
        jw.draw(i as u8, k.p(123.0 + 44.0 * i as f32, 150.0), 8.0 * m, now, 5000 + i as u32, Pose::default());
    }
    sv(k.r(16.0, 172.0, 358.0, 294.0), 18.0 * m, m);
    twinkle(jw, k.p(374.0, 172.0), 22.0 * m, now, 0.0);
    for (row, tier) in TIERS.into_iter().enumerate() {
        let ry = 186.0 + 46.0 * row as f32;
        let species = sel[0] * 6 + row;
        let picked = row == sel[1];
        text_a(BODY, SPECIES[species], x(28.0), y(ry + 17.0), 14.0 * m, if picked { WHITE } else { SV }, 0.0);
        text_a(BODY, tier, x(28.0), y(ry + 31.0), 11.0 * m, LBL, 0.0);
        for col in 0..6 {
            let cell = k.r(104.0 + 44.0 * col as f32, ry, 38.0, 38.0);
            rrect_fill(cell, 10.0 * m, |_| Color::new(0.118, 0.078, 0.282, 0.85));
            outline(&rrect_points(cell, 10.0 * m), 1.5 * m, fade(SV, 0.18));
            jw.draw(col as u8, cell.center(), 8.0 * m, now, 5100 + (row * 6 + col) as u32, Pose { alpha: 0.18, idle: false, ..Default::default() });
        }
        if tapped(k.r(16.0, ry - 4.0, 358.0, 46.0)) {
            sel[1] = row;
        }
    }

    // the picked plant: its sprout, since nothing has bloomed yet
    let species = sel[0] * 6 + sel[1];
    sv(k.r(16.0, 480.0, 358.0, 82.0), 16.0 * m, m);
    let icon = k.r(32.0, 495.0, 52.0, 52.0);
    rrect_fill(icon, 12.0 * m, |_| Color::new(0.118, 0.078, 0.282, 0.85));
    dotted(&rrect_points(icon, 12.0 * m), 4.0 * m, 0.7 * m, fade(SV, 0.5));
    plants.draw(species, Stage::Sprout, k.p(58.0, 545.0), 120.0 * m);
    text_a(BODY, &format!("{} · not found yet", SPECIES[species]), x(98.0), y(514.0), 16.0 * m, SV, 0.0);
    text_a(SCRIPT, "its first bloom is logged here forever", x(98.0), y(537.0), 14.0 * m, BLUSH, 0.0);
    text_in(BODY, "glowing edge = found · sparkle = shimmer · dim shape = not", x(195.0), y(587.0), 13.0 * m, LBL);
    text_in(BODY, "yet", x(195.0), y(603.0), 13.0 * m, LBL);
    back.then_some(Event::Back)
}
