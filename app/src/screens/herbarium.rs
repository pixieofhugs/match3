//! "Herbarium": every species' first bloom, logged forever, as six taped specimens per page; a first shimmer
//! adds a sparkle on its card. Plants keep their natural colours (PRODUCT.md).
use crate::frame::Kit;
use super::*;
use crate::plants::Stage;
use coven_meta::barn::{Animal, Barn};
use coven_meta::bloom::collectibles;
use coven_meta::garden::{Bud, Category, Garden, Species};

const TABS: [(&str, Category); 4] = [("veggies", Category::Veggies), ("fruits", Category::Fruits), ("mushrooms", Category::Mushrooms), ("flowers", Category::Flowers)];

/// The player level whose seeds open category `cat`; None while no level does (its art hasn't landed).
fn opens_at(cat: Category) -> Option<u32> {
    use coven_meta::xp::{Unlock, UNLOCKS};
    UNLOCKS.iter().find(|r| matches!(r.1, Unlock::Seeds(_, list) if list.iter().any(|s| s.info().1 == cat))).map(|r| r.0)
}

/// `sel` is [tab, row]: the category tab and the row within it. The caller keeps it between frames. `level` locks tabs.
pub fn draw(kit: &Kit, sel: &mut [usize; 2], g: &Garden, barn: &Barn, level: u32) -> Option<Event> {
    let Kit { jw, art, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let back = header(jw, &k, "herbarium", true, None);
    let (ink, faint) = (DIARY_INK, DIARY_LABEL);

    // the book: one cream page; the shelves are bookmark ribbons tucked into its top edge, each in its own gem
    let page = k.r(16.0, 136.0, 358.0, 560.0);
    // the fifth ribbon is the barn's page (#448): the shimmer animals, open once the Barn wakes
    let mut left = 28.0;
    for (i, (label, cat)) in TABS.map(|(l, c)| (l, Some(c))).into_iter().chain([("barn", None)]).enumerate() {
        let on = i == sel[0];
        let open = cat.map_or_else(|| coven_meta::xp::level_of(coven_meta::xp::Unlock::Place(coven_meta::xp::Place::Barn)).is_none_or(|l| level >= l), |c| coven_meta::xp::category_open(c, level, g));
        let gem = GEMS[[Gem::MINT, Gem::ROSE, Gem::VIOLET, Gem::AMBER, Gem::SUN][i]];
        // the picked ribbon hangs longer and is lit; the rest sit shorter; a locked one is short and violet
        let top = if !open { 84.0 } else if on { 78.0 } else { 94.0 };
        // Leave room around “mushrooms” at the same type size as the shorter labels.
        let width = [64.0, 64.0, 82.0, 56.0, 54.0][i];
        let r = k.r(left, top, width, 160.0 - top);
        left += width + 4.0;
        let (hi, lo) = if !open { (DIM_VIOLET, mix(DIM_VIOLET, UNFOUND_SHADE, 0.5)) } else if on { (mix(gem, WHITE, 0.12), mix(gem, PILL_DARK, 0.1)) } else { (mix(gem, PILL_DARK, 0.2), mix(gem, PILL_DARK, 0.45)) };
        if on {
            jw.glow(vec2(r.center().x, r.y + 30.0 * m), 50.0 * m, gem.with_alpha(0.4));
        }
        // one mesh so the notched tail is clean triangles; colour runs top to bottom
        let (n, mid) = (r.w * 0.22, mix(hi, lo, 0.1));
        let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
        let vertices = vec![v(r.x, r.y, hi), v(r.center().x, r.y + n, mid), v(r.right(), r.y, hi), v(r.right(), r.bottom(), lo), v(r.x, r.bottom(), lo)];
        draw_mesh(&Mesh { vertices, indices: vec![0, 1, 4, 1, 3, 4, 1, 2, 3], texture: None });
        let edge = [vec2(r.center().x, r.y + n), vec2(r.x, r.y), vec2(r.x, r.bottom()), vec2(r.right(), r.bottom()), vec2(r.right(), r.y), vec2(r.center().x, r.y + n)];
        outline(&edge, 1.2 * m, fade(SILVER, if on { 1.0 } else { 0.5 }));
        let ty = (r.y + n + page.y) / 2.0; // the middle of the part of the ribbon you can see
        if open {
            text_mid(Style::Body.px(12.0 * m).tint(if on { WHITE } else { fade(WHITE, 0.85) }), label, vec2(r.center().x, ty), 0.5);
            if tapped(Rect::new(r.x, r.y, r.w, page.y - r.y)) {
                *sel = [i, 0];
            }
        } else {
            let at = cat.map_or(coven_meta::xp::level_of(coven_meta::xp::Unlock::Place(coven_meta::xp::Place::Barn)), opens_at);
            let face = Rect::new(r.x, r.y + n, r.w, page.y - r.y - n);
            State::Moon { at }.lock_mark(face, m);
            blocked(Rect::new(r.x, r.y, r.w, page.y - r.y), &match (at, cat) {
                (Some(lv), None) => format!("the barn wakes at level {lv} ✨"),
                (Some(lv), _) => format!("{label} are napping till level {lv} ✨"),
                _ => format!("{label} are still growing ✨"),
            });
        }
    }
    rrect_fill(Rect::new(page.x + 4.0 * m, page.y + 6.0 * m, page.w, page.h), 14.0 * m, |_| SHADOW_DEEP.with_alpha(0.6));
    rrect_fill(page, 14.0 * m, |t| mix(PAPER_TOP, BOOK_FOOT, t));
    outline(&rrect_points(page, 14.0 * m), 1.5 * m, fade(SILVER, 0.8));

    let count = |found: usize, total: usize| {
        text(Style::Body.px(14.0 * m).tint(LABEL), &format!("{found} / {total}"), k.p(374.0, 44.0), 1.0);
    };
    if sel[0] == TABS.len() {
        let entries = barn_entries(barn);
        let here = barn_animals();
        count(here.iter().filter(|&&a| entries[a as usize]).count(), here.len());
        barn_page(sel, entries, page, jw, ink, faint, now);
        return back.then_some(Event::Back);
    }
    count(g.found(), collectibles());

    // six pressed specimens, taped in; found ones are pressed in colour, the rest a pencilled outline
    for i in 0..6 {
        let s = Species::ALL[sel[0] * 6 + i];
        let (found, shim) = (g.herbarium.contains(&s), g.shimmers.contains(&s));
        let specimen = |card: Rect, _picked: bool| {
            card_of(card, i, found, s.name(), ink, faint, |frame| {
                super::cup::draw_stage(art, Bud::Plant(s), Stage::Bloom, vec2(frame.center().x, frame.bottom() - 6.0 * m), super::cup::bloom_h_fit(art, Bud::Plant(s), 92.0 * m, frame.w - 12.0 * m)); // wide art (peach) shrinks to stay in its frame
                if shim {
                    jw.glow(vec2(frame.right() - 6.0 * m, frame.y + 10.0 * m), 22.0 * m, fade(GLOW_GOLD, 0.7));
                    jewel::sparkle(vec2(frame.right() - 6.0 * m, frame.y + 10.0 * m), 11.0 * m * (0.85 + 0.15 * (now * 2.2 + i as f32).sin()), 0.0, STAR_GOLD);
                }
            });
        };
        let hint = format!("not found yet! {}; it's a {} one \u{2728}", if s.grows_in_caves() { "mushrooms grow in the caves" } else { "win challenges for seeds, then grow it in the garden" }, s.rarity().name());
        let tile = Tile::new(k.r(28.0 + (i % 3) as f32 * 114.0, 156.0 + (i / 3) as f32 * 176.0, 106.0, 160.0), i == sel[1]);
        if (if found { tile } else { tile.hold(&hint) }).draw(jw, &specimen).tapped {
            sel[1] = i;
        }
    }

    // the picked one, written on the page in her hand
    let s = Species::ALL[sel[0] * 6 + sel[1]];
    let (found, shim) = (g.herbarium.contains(&s), g.shimmers.contains(&s));
    let line = match (found, shim) {
        (true, true) => "it shimmered! logged forever",
        (true, false) => "its first bloom, logged forever",
        _ => "grow one to press it here",
    };
    caption(page, &format!("{} \u{b7} {}", s.name(), s.rarity().name()), line, ink, faint);
    if let Some((set, i)) = super::cup::art_of(art, Bud::Plant(s)) {
        // Fit the specimen being inspected. In the garden every stage shares the mature plant's scale.
        let (stage, box_size) = if found { (Stage::Bloom, vec2(160.0, 96.0)) } else { (Stage::Sprout, vec2(96.0, 62.0)) };
        let unit = set.size_of(i, stage, 1.0);
        let scale = (box_size.x / unit.x).min(box_size.y / unit.y) * m;
        set.draw(i, stage, k.p(195.0, 676.0), scale);
        if found && shim {
            super::garden::shimmer(jw, k.p(195.0, 636.0), 36.0 * m, now);
        }
    }
    back.then_some(Event::Back)
}

/// The barn's page: one taped card per animal, its shimmer pressed in once it has arrived as one (#448).
fn barn_entries(barn: &Barn) -> [bool; 4] {
    Animal::ALL.map(|a| barn.shimmered(a) || (a == Animal::Hen && barn.second_hen == Some(true)))
}

/// The animals that can ever arrive: the bees need a hive, which needs flowers no win pays yet (#1344).
fn barn_animals() -> Vec<Animal> {
    Animal::ALL.into_iter().filter(|&a| a != Animal::Bees || Category::Flowers.unlocked(u32::MAX)).collect()
}

fn barn_page(sel: &mut [usize; 2], entries: [bool; 4], page: Rect, jw: &Jewels, ink: Color, faint: Color, now: f32) {
    let k = Mock::new();
    let m = k.m;
    let found = |a: Animal| entries[a as usize];
    for (i, a) in barn_animals().into_iter().enumerate() {
        let specimen = |card: Rect, _picked: bool| {
            card_of(card, i, found(a), a.name(), ink, faint, |frame| {
                let (c, h) = (vec2(frame.center().x, frame.center().y + 2.0 * m), 92.0 * m);
                let tex = super::barn::shimmer_art(a);
                let w = h * tex.width() / tex.height();
                draw_texture_ex(&tex, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
                super::garden::shimmer(jw, c, h * 0.55, now);
            });
        };
        let tile = Tile::new(k.r(28.0 + (i % 2) as f32 * 172.0, 156.0 + (i / 2) as f32 * 176.0, 158.0, 160.0), i == sel[1]);
        let hint = format!("a shimmer {} may walk in when its home is new \u{2728}", a.name());
        if (if found(a) { tile } else { tile.hold(&hint) }).draw(jw, &specimen).tapped {
            sel[1] = i;
        }
    }
    let here = barn_animals();
    let a = here[sel[1].min(here.len() - 1)];
    caption(page, &format!("shimmer {}", a.name()), if found(a) { "it shimmered! kept forever" } else { "not found yet" }, ink, faint);
}

/// One taped specimen card: its frame, `paint` when found (else a pencilled "?"), and its name below.
fn card_of(card: Rect, i: usize, found: bool, name: &str, ink: Color, faint: Color, paint: impl FnOnce(Rect)) {
    let m = Mock::new().m;
    let tilt = (jewel::hash(700 + i as u32, 1) - 0.5) * 3.0 * m;
    let frame = Rect::new(card.x + 8.0 * m, card.y + 12.0 * m + tilt, card.w - 16.0 * m, 108.0 * m);
    rrect_fill(frame, 6.0 * m, |t| mix(SPECIMEN_TOP, SPECIMEN_FOOT, t));
    outline(&rrect_points(frame, 6.0 * m), 1.0 * m, PENCIL.with_alpha(0.45)); // the pick ring is the Tile's (State::Selected)
    tape(vec2(frame.x + 14.0 * m, frame.y + 2.0 * m), -0.5, m);
    tape(vec2(frame.right() - 14.0 * m, frame.y + 2.0 * m), 0.5, m);
    if found {
        paint(frame);
    } else {
        dotted_ring(&circle_pts(frame.center(), 28.0 * m, 48), 4.0 * m, 0.8 * m, PENCIL_DIM.with_alpha(0.5));
        text(Style::SpeechLarge.px(26.0 * m).tint(PENCIL_DIM.with_alpha(0.5)), "?", vec2(frame.center().x, frame.center().y + 9.0 * m), 0.5);
    }
    text(Style::Speech.px(16.0 * m).tint(if found { ink } else { fade(faint, 0.7) }), name, vec2(card.center().x, card.y + 146.0 * m), 0.5);
}

/// The page's foot, written in her hand: a rule, the picked one's name and one line under it.
fn caption(page: Rect, title: &str, line: &str, ink: Color, faint: Color) {
    let k = Mock::new();
    let (m, ny) = (k.m, k.p(0.0, 528.0).y);
    draw_line(page.x + 24.0 * m, ny - 18.0 * m, page.right() - 24.0 * m, ny - 18.0 * m, 0.8 * m, DIARY_LINE.with_alpha(0.4));
    text(Style::SpeechLarge.px(22.0 * m).tint(ink), title, vec2(page.center().x, ny + 14.0 * m), 0.5);
    text(Style::Label.px(13.0 * m).tint(faint), line, vec2(page.center().x, ny + 40.0 * m), 0.5);
}

/// A strip of soft-pink washi tape centred on `c`, turned `turn` radians.
fn tape(c: Vec2, turn: f32, m: f32) {
    let (a, b) = (Vec2::from_angle(turn) * 15.0 * m, Vec2::from_angle(turn + TAU / 4.0) * 5.5 * m);
    let col = TAPE.with_alpha(0.75);
    draw_triangle(c - a - b, c + a - b, c + a + b, col);
    draw_triangle(c - a - b, c + a + b, c - a + b, col);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barn_cards_count_each_discovered_shimmer_once() {
        let _serial = crate::ui::local::serial();
        let mut barn = Barn::default();
        assert_eq!(barn_entries(&barn), [false; 4]);
        barn.second_hen = Some(true);
        assert_eq!(barn_entries(&barn), [true, false, false, false]);
        barn.shimmer = [true; 4];
        barn.stages = [coven_meta::barn::Stage::Home; 4];
        assert_eq!(barn_entries(&barn), [true; 4]);
    }

    #[test]
    fn the_barn_total_counts_the_animals_that_can_arrive() {
        let _serial = crate::ui::local::serial();
        // bees need a hive, which needs a flower seed a win can pay (#1344)
        let want = Animal::ALL.len() - usize::from(!Category::Flowers.unlocked(u32::MAX));
        assert_eq!(barn_animals().len(), want);
        assert_eq!(barn_animals().len(), 3);
    }

    #[test]
    fn the_total_counts_only_what_has_a_tab() {
        let _serial = crate::ui::local::serial();
        assert_eq!(collectibles(), 36); // #1032: 18 winnable species, normal and shimmer
        for s in Species::ALL.iter().filter(|&&s| coven_meta::xp::seed_open(s, u32::MAX)) {
            assert!(TABS.iter().any(|t| t.1 == s.info().1), "{s:?} has no tab");
        }
    }

    #[test]
    fn a_locked_shelf_names_the_level_that_opens_it() {
        let _serial = crate::ui::local::serial();
        assert_eq!(opens_at(Category::Mushrooms), Some(6)); // PRODUCT.md §5: 6 brings mushrooms
        assert_eq!(opens_at(Category::Flowers), None);
    }
}
