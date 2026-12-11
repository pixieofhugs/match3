//! "Feed": a bottom sheet over Bumbleina with harvested food and her energy pearls. Tap a food, then Feed: each food
//! lights one pearl, and a full meter brings a surprise seed and starts again. The sheet stays open to feed more.
//! Her wish (#14) shows under her note; picking the food she wished for turns Feed into Give, which grants it.
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::energy::{Fed, FULL};
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::WANT_MOVES;
use coven_meta::Save;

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
    let lines = [me.fill("{their} energy"), me.fill("feed {them} harvested food to fill a pearl; a full row brings a gift"), format!("{}/{full} pearls \u{b7} {fed}", garden.energy)];
    popover(at, &lines, (button && !garden.food.is_empty()).then_some(("Feed", Event::OpenFeed)));
}

/// `pick` is (the food card chosen, what the last give got back, tapped this visit), kept by the caller.
#[allow(clippy::too_many_arguments)]
pub fn draw(pick: &mut (usize, Option<Said>, bool), save: &mut Save, store: &Store, me: &Bumbleina, lines: &Lines, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    // shortcut: only the first six kinds of food get a card; add paging when players hold more kinds than that.
    let pantry = shown(save.garden.pantry(), save.want);
    pick.0 = pick.0.min(pantry.len().saturating_sub(1));
    let chosen = pantry.get(pick.0).map(|p| p.0);

    arch(jw, k.r(110.0, 50.0, 170.0, 320.0), m);
    bee.draw(k.p(195.0, 466.0), 320.0 * m, now, false); // her open arms fit inside the 170-wide arch (#57)
    moon(k.p(195.0, 46.0), 17.0 * m);
    let wished = chosen.is_some() && chosen == save.want;
    let said = match (pick.1, chosen) {
        (Some(Said::Gift(s)), _) => vec!["a gift for you!".to_string(), format!("a {} {} seed", s.rarity().name(), s.name())],
        (Some(Said::Wish(s)), _) => {
            let mut l = super::journal::wrap(SCRIPT, &me.fill(&lines.granted(s)), 16.0 * m, 102.0 * m);
            l.push(format!("+{WANT_MOVES} moves"));
            l
        }
        (None, Some(s)) if wished => vec!["my wish! is that".to_string(), format!("{}?", s.name())],
        (None, Some(s)) => vec!["ooh, is that".to_string(), format!("{}?", s.name())],
        (None, None) => vec!["nothing to eat".to_string(), "yet. let's grow!".to_string()],
    };
    let words: Vec<_> = said.iter().enumerate().map(|(i, l)| (SCRIPT, l.as_str(), 16.0, BLUSH, 28.0 + 22.0 * i as f32)).collect();
    let h = 18.0 + 22.0 * said.len() as f32;
    note(&k, k.r(14.0, 70.0, 124.0, h), -3.0, &words);
    super::wish_note(&k, 70.0 + h + 16.0, 112.0, &super::wish(me, lines, save));
    twinkle(jw, k.p(312.0, 102.0), 24.0 * m, now, 0.0);

    sheet(&k, 324.0);
    twinkle(jw, k.p(354.0, 324.0), 24.0 * m, now, 0.7);
    heading("Feed", k.p(20.0, 378.0), 24.0 * m, 0.0);
    let close = k.p(346.0, 370.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    let energy = save.garden.energy;
    text_a(BODY, "energy", x(20.0), y(421.0), 13.0 * m, LBL, 0.0);
    text_a(BODY, &format!("{energy} / {FULL} \u{b7} a surprise gift when full"), x(370.0), y(421.0), 13.0 * m, LBL, 1.0);
    let (py, heart) = (y(441.0), x(31.0));
    icons::sigil_icon(jw, Icon::Energy, vec2(heart, py), 28.0 * m);
    draw_line(x(52.0), py, x(370.0), py, 1.5 * m, fade(SV, 0.5));
    for i in 0..FULL {
        let px = x(60.0 + i as f32 * 33.3);
        if i < energy {
            draw_circle(px, py, 9.0 * m, ROSE);
            draw_circle(px - 2.5 * m, py - 2.5 * m, 4.0 * m, fade(WHITE, 0.6));
        } else {
            draw_circle(px, py, 9.0 * m, hex(0x2c2160));
        }
        draw_circle_lines(px, py, 9.0 * m, 1.0 * m, fade(WHITE, 0.7));
    }

    if tapped(k.r(14.0, 417.0, 370.0, 48.0)) {
        energy_popover(&save.garden, me, vec2(x(195.0), y(448.0)), false);
    }

    let rows = pantry.len().div_ceil(3).max(1);
    for i in 0..rows * 3 {
        let r = k.r(18.0 + (i % 3) as f32 * 122.0, 470.0 + (i / 3) as f32 * 116.0, 110.0, 104.0);
        let Some(&(s, n)) = pantry.get(i) else {
            slot(r, 16.0 * m, m, if i == 1 && pantry.is_empty() { "no food yet" } else { "" });
            if i == 1 && pantry.is_empty() {
                blocked(r, "food comes from harvesting a bloom ✨");
            }
            continue;
        };
        sv(r, 16.0 * m, m);
        if i == pick.0 {
            outline(&rrect_points(grow(r, 4.0 * m), 20.0 * m), 2.0 * m, WHITE);
        }
        super::pot_sheet::draw_stage(art, Bud::Plant(s), Stage::Bloom, vec2(r.center().x, r.y + 70.0 * m), 56.0 * m);
        text_a(BODY, &format!("\u{d7}{n}"), r.right() - 10.0 * m, r.y + 18.0 * m, 12.0 * m, TITLE, 1.0);
        text_in(BODY, s.name(), r.center().x, r.y + 92.0 * m, 14.0 * m, TITLE);
        if tapped(r) {
            on_card(pick, i);
        }
    }
    let ly = 601.0 + (rows - 1) as f32 * 116.0;
    text_in(BODY, "every food gives the same energy · rarity is for the", x(195.0), y(ly), 13.0 * m, LBL);
    text_in(BODY, "collection", x(195.0), y(ly + 16.0), 13.0 * m, LBL);

    let feed = k.r(18.0, 766.0, 354.0, 56.0);
    let label = match chosen {
        Some(s) if wished => format!("Give {} \u{b7} +{WANT_MOVES} moves", s.name()),
        Some(s) => format!("Feed {}", s.name()),
        None => "Feed".to_string(),
    };
    pill_button(feed, &label, true, m, now);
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
            dim(feed, m);
            blocked(feed, "harvest a bloom first ✨");
        }
    }
    let her = k.r(135.0, 146.0, 120.0, 178.0); // above the sheet
    poke::at(me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (tapped(round_hit(close, 24.0 * m)) || outside_tap(&k, 324.0, mid_edit(pick, true), her)).then(|| {
        pick.1 = None;
        Event::Back
    })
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

/// The pantry cards to show: the wished-for food first, then the rest in order, at most six.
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
