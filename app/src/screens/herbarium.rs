//! "Herbarium": every species' first bloom, logged forever, and its first shimmer. Plants keep their natural
//! colours (PRODUCT.md), so the mockup's six colour columns are two here: the bloom and the shimmer.
use super::*;
use crate::plants::{Plants, Stage};
use coven_meta::bloom::COLLECTIBLES;
use coven_meta::garden::{Bud, Category, Garden, Species};

const TABS: [(&str, Category, f32, f32); 4] =
    [("Veggies", Category::Veggies, 18.0, 82.0), ("Fruits", Category::Fruits, 108.0, 68.0), ("Mushrooms", Category::Mushrooms, 184.0, 128.0), ("Flowers", Category::Flowers, 320.0, 76.0)];

/// The player level whose seeds open category `cat`; None while no level does (its art hasn't landed).
fn opens_at(cat: Category) -> Option<u32> {
    use coven_meta::xp::{Unlock, UNLOCKS};
    UNLOCKS.iter().position(|u| matches!(u, Unlock::Seeds(_, list) if list.iter().any(|s| s.info().1 == cat))).map(|i| i as u32 + 2)
}

/// `sel` is [tab, row]: the category tab and the row within it. The caller keeps it between frames. `level` locks tabs.
pub fn draw(sel: &mut [usize; 2], g: &Garden, level: u32, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let back = header(&k, "Herbarium");
    text_a(BODY, &format!("{} / {COLLECTIBLES}", g.found()), x(374.0), y(36.0), 13.0 * m, LBL, 1.0);
    text_a(BODY, &format!("{} shimmer", g.shimmers.len()), x(374.0), y(52.0), 13.0 * m, LBL, 1.0);

    for (i, (label, cat, at, w)) in TABS.into_iter().enumerate() {
        let r = k.r(at, 80.0, w, 44.0);
        let on = i == sel[0];
        if !on {
            rrect_fill(r, r.h / 2.0, |_| Color::new(0.118, 0.078, 0.282, 0.7));
            outline(&rrect_points(r, r.h / 2.0), 1.5 * m, fade(SV, 0.5));
        }
        if coven_meta::xp::category_open(cat, level, g) {
            tab(r, label, on, m, 1.0);
            if tapped(r) {
                *sel = [i, 0];
            }
        } else {
            // the lock and a smaller label, centred together so both fit inside the pill
            let x0 = r.center().x - (20.0 * m + text_w(BODY, label, 13.0 * m)) / 2.0;
            icons::sigil_icon(jw, Icon::Locked, vec2(x0 + 7.0 * m, r.center().y), 22.0 * m);
            text_a(BODY, label, x0 + 20.0 * m, r.center().y + 5.5 * m, 13.0 * m, fade(LBL, 0.7), 0.0);
            let name = label.to_lowercase();
            blocked(r, &opens_at(cat).map_or(format!("{name} are still growing ✨"), |lv| format!("{name} open at lv {lv} ✨")));
        }
    }

    let cols = [(150.0, "bloom"), (262.0, "shimmer")];
    for (cx, label) in cols {
        text_in(BODY, label, x(cx + 50.0), y(156.0), 13.0 * m, LBL);
    }
    sv(k.r(16.0, 172.0, 358.0, 294.0), 18.0 * m, m);
    twinkle(jw, k.p(374.0, 172.0), 22.0 * m, now, 0.0);
    for row in 0..6 {
        let ry = 186.0 + 46.0 * row as f32;
        let s = Species::ALL[sel[0] * 6 + row];
        let picked = row == sel[1];
        text_a(BODY, s.name(), x(28.0), y(ry + 17.0), 14.0 * m, if picked { WHITE } else { SV }, 0.0);
        text_a(BODY, s.rarity().name(), x(28.0), y(ry + 31.0), 11.0 * m, LBL, 0.0);
        for (c, (cx, _)) in cols.into_iter().enumerate() {
            let found = if c == 0 { g.herbarium.contains(&s) } else { g.shimmers.contains(&s) };
            let cell = k.r(cx, ry, 100.0, 38.0);
            rrect_fill(cell, 10.0 * m, |_| Color::new(0.118, 0.078, 0.282, 0.85));
            if found {
                // a glowing edge: found
                jw.glow(cell.center(), 46.0 * m, Color::new(1.0, 0.95, 0.75, 0.18));
                outline(&rrect_points(cell, 10.0 * m), 2.0 * m, CREAM);
                super::pot_sheet::draw_stage(art, Bud::Plant(s), Stage::Bloom, vec2(cell.center().x, cell.bottom() - 2.0 * m), 34.0 * m);
                if c == 1 {
                    super::bloom::shimmer(jw, cell.center(), 16.0 * m, now);
                }
            } else {
                // a dim shape: not yet
                outline(&rrect_points(cell, 10.0 * m), 1.5 * m, fade(SV, 0.18));
                let gem = super::pot_sheet::RARITY_GEM[s.rarity() as usize];
                jw.draw(gem, cell.center(), 8.0 * m, now, 5100 + (row * 2 + c) as u32, Pose { alpha: 0.18, idle: false, ..Default::default() });
            }
        }
        if tapped(k.r(16.0, ry - 4.0, 358.0, 46.0)) {
            sel[1] = row;
        }
    }

    // the picked plant: its bloom once found, otherwise its sprout
    let s = Species::ALL[sel[0] * 6 + sel[1]];
    let (found, shim) = (g.herbarium.contains(&s), g.shimmers.contains(&s));
    sv(k.r(16.0, 480.0, 358.0, 82.0), 16.0 * m, m);
    let icon = k.r(32.0, 495.0, 52.0, 52.0);
    rrect_fill(icon, 12.0 * m, |_| Color::new(0.118, 0.078, 0.282, 0.85));
    dotted(&rrect_points(icon, 12.0 * m), 4.0 * m, 0.7 * m, fade(SV, 0.5));
    let stage = if found { Stage::Bloom } else { Stage::Sprout };
    super::pot_sheet::draw_stage(art, Bud::Plant(s), stage, vec2(icon.center().x, icon.bottom() - 2.0 * m), 46.0 * m);
    if shim {
        super::bloom::shimmer(jw, icon.center(), 22.0 * m, now);
    }
    let (head, line) = match (found, shim) {
        (true, true) => (format!("{} \u{b7} shimmer", s.name()), "it shimmered! logged forever"),
        (true, false) => (format!("{} \u{b7} found", s.name()), "its first bloom is logged here forever"),
        _ => (format!("{} \u{b7} not found yet", s.name()), "grow one to log its first bloom"),
    };
    text_a(BODY, &head, x(98.0), y(514.0), 16.0 * m, SV, 0.0);
    text_a(SCRIPT, line, x(98.0), y(537.0), 14.0 * m, BLUSH, 0.0);
    text_in(BODY, "glowing edge = found \u{b7} sparkle = shimmer \u{b7} dim shape = not", x(195.0), y(587.0), 13.0 * m, LBL);
    text_in(BODY, "yet", x(195.0), y(603.0), 13.0 * m, LBL);
    back.then_some(Event::Back)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_shelf_names_the_level_that_opens_it() {
        assert_eq!(opens_at(Category::Mushrooms), Some(6)); // PRODUCT.md §5: 6 brings mushrooms
        assert_eq!(opens_at(Category::Flowers), None);
    }
}
