//! "Feed": a tea table under Bumbleina's mirror. Her harvested food sits in porcelain bowls on lace runners; tap one,
//! then the ribbon: each food lights one star of her heart, and a full heart brings a seed she made and starts again.
//! The sheet stays open to feed more. Her wish (#14) hangs under her cloud as a tag; picking that food turns Feed
//! into Give, which grants it.
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::energy::{Fed, FULL};
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::WANT_MOVES;
use coven_meta::Save;

const INK: Color = hex(0x2a1d5e);
const GOLD: Color = hex(0xf2c96b);

/// What the last tap on Feed got back.
#[derive(Clone, Copy)]
pub enum Said {
    Gift(Species),
    Wish(Species),
}

/// The energy explainer popover shared by Main and Feed; `button` adds the "Feed" action (Main only).
pub fn energy_popover(garden: &coven_meta::garden::Garden, me: &Bumbleina, at: Vec2, button: bool) {
    let full = FULL;
    let fed = if garden.food.is_empty() { "harvest a bloom first".to_string() } else { format!("{} food held", garden.food.len()) };
    let lines = [me.fill("{their} energy"), me.fill("feed {them} harvested food to light a star; a full heart brings a gift"), format!("{}/{full} stars \u{b7} {fed}", garden.energy)];
    popover(at, &lines, (button && !garden.food.is_empty()).then_some(("Feed", Event::OpenFeed)));
}

/// `pick` is (the food chosen, what the last give got back, tapped this visit), kept by the caller.
#[allow(clippy::too_many_arguments)]
pub fn draw(pick: &mut (usize, Option<Said>, bool), save: &mut Save, store: &Store, me: &Bumbleina, lines: &Lines, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    // shortcut: only the first six kinds of food get a bowl; add paging when players hold more kinds than that.
    let pantry = shown(save.garden.pantry(), save.want);
    pick.0 = pick.0.min(pantry.len().saturating_sub(1));
    let chosen = pantry.get(pick.0).map(|p| p.0);

    // Bumbleina in her chapel mirror, saying one thing in her cloud; her wish hangs under it as a tag
    jw.glow(k.p(195.0, 190.0), 150.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    let her = k.r(150.0, 60.0, 150.0, 262.0);
    mirror(jw, bee, her, m, now);
    let wished = chosen.is_some() && chosen == save.want;
    let said = match (pick.1, chosen) {
        (Some(Said::Gift(s)), _) => vec!["I made you".to_string(), "something!".to_string(), format!("a {} {} seed", s.rarity().name(), s.name())],
        (Some(Said::Wish(s)), _) => {
            let mut l = super::journal::wrap(SCRIPT, &me.fill(&lines.granted(s)), 14.0 * m, 112.0 * m);
            l.push(format!("+{WANT_MOVES} moves"));
            l
        }
        (None, Some(s)) if wished => vec!["my wish! is that".to_string(), format!("{}?", s.name())],
        (None, Some(s)) => vec!["ooh, is that".to_string(), format!("{}?", s.name())],
        (None, None) => vec!["nothing to eat".to_string(), "yet. let's grow!".to_string()],
    };
    let words: Vec<&str> = said.iter().map(String::as_str).collect();
    let bubble = k.r(6.0, 96.0, 140.0, 46.0 + 19.0 * said.len() as f32);
    if !bubble_up() {
        cloud(&k, bubble, &words, bubble.y + 14.0 * m, her_face().unwrap_or(k.p(225.0, 130.0)), now);
    }
    if let Some(w) = save.want.filter(|_| pick.1.is_none()) {
        let top = vec2(x(76.0), bubble.bottom() + 2.0 * m);
        let tag = Rect::new(x(22.0), top.y + 18.0 * m, 108.0 * m, 42.0 * m);
        dotted(&[top, vec2(top.x, tag.y)], 4.0 * m, 0.8 * m, fade(SV, 0.6));
        rrect_fill(tag, 10.0 * m, |_| INK);
        outline(&rrect_points(tag, 10.0 * m), 1.5 * m, BLUSH);
        text_in(BODY, "she's wishing for", tag.center().x, tag.y + 16.0 * m, 11.0 * m, LBL);
        text_in(SCRIPT, w.name(), tag.center().x, tag.y + 34.0 * m, 15.0 * m, BLUSH);
        jewel::sparkle(vec2(tag.right() - 4.0 * m, tag.y + 3.0 * m), 9.0 * m, 0.0, BLUSH);
    }
    twinkle(jw, k.p(334.0, 110.0), 24.0 * m, now, 0.0);

    sheet(&k, 324.0);
    twinkle(jw, k.p(354.0, 324.0), 24.0 * m, now, 0.7);
    heading("Feed", k.p(20.0, 378.0), 24.0 * m, 0.0);
    let close = k.p(346.0, 370.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    // her energy: a heart of ten stars, one lit per meal
    let energy = save.garden.energy;
    star_heart(jw, k.p(78.0, 434.0), m, energy, &|_| 0.0, now);
    let left = FULL - energy;
    text_a(SCRIPT, &format!("{left} more meal{}", if left == 1 { "" } else { "s" }), x(138.0), y(432.0), 18.0 * m, BLUSH, 0.0);
    text_a(BODY, "until she makes you a gift", x(138.0), y(452.0), 12.0 * m, LBL, 0.0);
    let gift = k.p(344.0, 434.0);
    jw.glow(gift, (30.0 + 4.0 * (now * 2.0).sin()) * m, fade(ROSE, 0.4));
    icons::sigil_icon(jw, Icon::Gift, gift, 34.0 * m);
    if tapped(k.r(14.0, 404.0, 370.0, 60.0)) {
        energy_popover(&save.garden, me, vec2(x(195.0), y(448.0)), false);
    }

    // the pantry: each food in a porcelain bowl on a lace runner; the chosen one lifts and shines
    let rows = pantry.len().div_ceil(3).max(1);
    let top = if rows == 1 { 626.0 } else { 552.0 }; // one row sits low, near the ribbon; two fill the sheet
    for row in 0..rows {
        let (r0, r1) = (k.p(16.0, top + row as f32 * 118.0), k.p(374.0, top + row as f32 * 118.0));
        jewel::silver_line(r0, r1, 2.0 * m);
        for i in 0..30 {
            let lx = r0.x + (i as f32 + 0.5) * (r1.x - r0.x) / 30.0;
            draw_arc(lx, r0.y + 1.0 * m, 16, 6.0 * m, 0.0, 1.0 * m, 180.0, fade(SV, 0.35));
        }
    }
    for i in 0..rows * 3 {
        let c = x(73.0 + (i % 3) as f32 * 122.0);
        let floor = y(top + (i / 3) as f32 * 118.0);
        let Some(&(s, n)) = pantry.get(i) else {
            if pantry.is_empty() {
                bowl_back(vec2(c, floor - 30.0 * m), floor, m);
                bowl_front(vec2(c, floor - 30.0 * m), m);
            }
            if i == 1 && pantry.is_empty() {
                text_in(BODY, "no food yet", c, floor + 22.0 * m, 14.0 * m, LBL);
                blocked(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m), "food comes from harvesting a bloom ✨");
            }
            continue;
        };
        let on = i == pick.0;
        let b = vec2(c, floor - 30.0 * m - if on { 6.0 * m + 2.0 * m * (now * 2.5).sin() } else { 0.0 });
        if on {
            jw.glow(b, 90.0 * m, Color::new(1.0, 0.8, 0.92, 0.6));
        }
        bowl_back(b, floor, m);
        super::pot_sheet::draw_stage(art, Bud::Plant(s), Stage::Bloom, b + vec2(0.0, 12.0 * m), 74.0 * m);
        bowl_front(b, m);
        let badge = b + vec2(40.0, 16.0) * m; // how many, on the bowl's foot, clear of the food's face
        draw_circle(badge.x, badge.y, 10.0 * m, if on { BLUSH } else { INK });
        draw_circle_lines(badge.x, badge.y, 10.0 * m, 1.2 * m, SV);
        text_in(BODY, &format!("\u{d7}{n}"), badge.x, badge.y + 4.0 * m, 11.0 * m, if on { INK } else { SV });
        text_in(BODY, s.name(), c, floor + 22.0 * m, 14.0 * m, if on { WHITE } else { LBL });
        if on {
            jewel::sparkle(b + vec2(-30.0, -48.0) * m, 9.0 * m * (0.7 + 0.3 * (now * 3.0).sin()), 0.0, WHITE);
        }
        if tapped(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m)) {
            on_card(pick, i);
        }
    }
    let ly = top + (rows - 1) as f32 * 118.0 + 50.0;
    text_in(BODY, "every food lights one star", x(195.0), y(ly), 12.0 * m, fade(LBL, 0.75));

    let feed = k.r(30.0, 754.0, 330.0, 60.0);
    match chosen {
        Some(s) => ribbon_btn(jw, feed, &format!("{} {}", if wished { "Give" } else { "Feed" }, s.name()), m, now),
        None => {
            ribbon(feed, "Feed", 22.0 * m, m);
            veil(feed, 0.55); // the ribbon at about 45%: nothing to feed yet
        }
    }
    if wished {
        let coin = vec2(feed.right() - 34.0 * m, feed.y - 4.0 * m); // the wish pays moves
        draw_circle(coin.x, coin.y, 17.0 * m, GOLD);
        draw_circle_lines(coin.x, coin.y, 17.0 * m, 1.5 * m, WHITE);
        text_in(BODY, &format!("+{WANT_MOVES}"), coin.x, coin.y + 4.0 * m, 12.0 * m, INK);
    }
    match chosen {
        Some(s) if tapped(feed) => {
            on_fed(pick);
            pick.1 = if wished {
                save.grant(s).map(|_| Said::Wish(s))
            } else if let Fed::Gift(seed) = save.feed(s) {
                Some(Said::Gift(seed))
            } else {
                None
            };
            if pick.1.is_some() {
                sfx::play("starter-gift");
                TICK.set(false); // in place of the button tick
            }
            store.write(save);
        }
        Some(_) => {}
        None => {
            blocked(feed, "harvest a bloom first ✨");
        }
    }
    poke::at(me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (tapped(round_hit(close, 24.0 * m)) || outside_tap(&k, 324.0, mid_edit(pick, true), her)).then(|| {
        pick.1 = None;
        Event::Back
    })
}

/// A bowl's shadow on the runner at `floor` and its far rim, centred on `b`: drawn before the food sitting in it.
fn bowl_back(b: Vec2, floor: f32, m: f32) {
    draw_ellipse(b.x, floor - 4.0 * m, 34.0 * m, 5.0 * m, 0.0, fade(BLACK, 0.25));
    draw_ellipse(b.x, b.y, 46.0 * m, 10.0 * m, 0.0, hex(0xb9b0e0));
}

/// A bowl's porcelain front over its food: a half-ellipse with a white rim, a gold band and the royal star crest,
/// the one fancy thing she brought from the castle.
fn bowl_front(b: Vec2, m: f32) {
    let half = |w: f32, h: f32, from: usize, to: usize| -> Vec<Vec2> { (from..=to).map(|j| b + Vec2::from_angle(j as f32 / 24.0 * std::f32::consts::PI) * vec2(w, h) * m).collect() };
    for w in half(46.0, 28.0, 0, 24).windows(2) {
        draw_triangle(b, w[0], w[1], hex(0xf4f1ff));
    }
    draw_line(b.x - 46.0 * m, b.y, b.x + 46.0 * m, b.y, 2.0 * m, WHITE);
    for w in half(41.0, 15.0, 2, 22).windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, GOLD);
    }
    let crest = b + vec2(0.0, 15.0 * m);
    draw_circle(crest.x, crest.y, 4.0 * m, hex(0xfff6dc));
    jewel::sparkle(crest, 6.0 * m, 0.0, GOLD);
}

/// `ribbon`'s notched banner over `r` in the sheet's own colour at `a`: the ribbon fades without a dark box.
fn veil(r: Rect, a: f32) {
    let (n, y, col) = (r.w * 0.07, r.center().y, Color::new(0.118, 0.078, 0.282, a));
    draw_triangle(vec2(r.x, r.y), vec2(r.right(), r.y), vec2(r.right() - n, y), col);
    draw_triangle(vec2(r.x, r.y), vec2(r.right() - n, y), vec2(r.x + n, y), col);
    draw_triangle(vec2(r.x + n, y), vec2(r.right() - n, y), vec2(r.right(), r.bottom()), col);
    draw_triangle(vec2(r.x + n, y), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom()), col);
}

/// A card tap: pick it, drop the last answer, and mark the visit mid-edit.
pub fn on_card(pick: &mut (usize, Option<Said>, bool), i: usize) {
    *pick = (i, None, true);
}

/// The Feed press used the pick, so nothing is mid-edit.
pub fn on_fed(pick: &mut (usize, Option<Said>, bool)) {
    pick.2 = false;
}

/// A food tapped this visit and not yet fed is mid-edit; `here` is whether the sheet is the screen now.
pub fn mid_edit(pick: &(usize, Option<Said>, bool), here: bool) -> bool {
    pick.2 && here
}

/// The pantry bowls to show: the wished-for food first, then the rest in order, at most six.
fn shown(mut pantry: Vec<(Species, usize)>, want: Option<Species>) -> Vec<(Species, usize)> {
    if let Some(at) = pantry.iter().position(|p| Some(p.0) == want) {
        let w = pantry.remove(at);
        pantry.insert(0, w);
    }
    pantry.truncate(6);
    pantry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{next, Event, Screen};

    #[test]
    fn a_food_is_mid_edit_only_on_the_visit_it_was_tapped() {
        let mut pick = (0, None, false);
        assert!(!mid_edit(&pick, true)); // just opened
        on_card(&mut pick, 2);
        assert!(mid_edit(&pick, true));
        on_fed(&mut pick); // the Feed press
        assert!(!mid_edit(&pick, true));
        on_card(&mut pick, 2);
        let left = next(Screen::Feed, Event::Back, false).0; // x or outside tap
        assert!(!mid_edit(&pick, left == Screen::Feed));
    }

    #[test]
    fn the_wished_food_is_shown_even_as_the_eighth_kind() {
        let p: Vec<_> = Species::ALL.into_iter().take(8).map(|s| (s, 1)).collect();
        let want = p[7].0;
        let out = shown(p, Some(want));
        assert_eq!(out.len(), 6);
        assert_eq!(out[0].0, want);
    }
}
