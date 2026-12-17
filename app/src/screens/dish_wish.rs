//! The dish wish card on Main (#866): her thought cloud holds the dish picture (no name), and one bubble per ingredient
//! hangs below it on a dotted thread, like charms. Each bubble shows where its ingredient is without text: held (bright, a
//! gold star on the rim), growing (faded, a mint arc filling with its focus minutes), or not planted yet (a ghost in a dotted bubble).
use super::*;
use crate::plants::Plants;
use coven_meta::kitchen::{Dish, Ingredient};
use coven_meta::want::{Spot, WishStep};
use coven_meta::Save;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The cloud at the top of Main's free strip beside her (mock px x, y, w, h).
pub(crate) const CLOUD: (f32, f32, f32, f32) = (264.0, 168.0, 124.0, 68.0);
/// A bubble's radius, and the gap from the cloud's bottom to the first bubble's centre and between centres (mock px).
const R: f32 = 15.0;
const FIRST: f32 = 24.0;
const GAP: f32 = 36.0;

/// The card with `n` bubbles, mock px: what a tap on her must not reach, and what must clear the journal.
pub(crate) fn rect(n: usize) -> Rect {
    let (x, y, w, h) = CLOUD;
    Rect::new(x, y, w, h + if n == 0 { 0.0 } else { FIRST + GAP * (n - 1) as f32 + R + 4.0 })
}

/// Where an ingredient's bubble leads: its pantry, its pot, the seed tin or the Barn.
fn go(i: Ingredient, spot: Spot) -> Event {
    match (i, spot) {
        (_, Spot::Pantry) => Event::OpenKitchen,
        (_, Spot::Growing { caves: true, .. } | Spot::Seed { caves: true }) => Event::OpenCaves,
        (_, Spot::Growing { at, .. }) => Event::OpenPotBloom(at),
        (_, Spot::Seed { .. }) => Event::OpenPot,
        (Ingredient::Barn(_), _) => Event::OpenBarn,
        _ => Event::OpenLevel, // no seed yet: a won level drops one
    }
}

/// Whether the dish has left the pantry for a burner or a plate: only the cloud shows then.
fn cooked(save: &Save, d: Dish) -> bool {
    matches!(save.dish_step(d), WishStep::Feed | WishStep::Collect) || save.kitchen.burners.iter().any(|b| b.dish == Some(d))
}

/// The card's ingredients and where each is, none once the dish is cooked.
pub(crate) fn bubbles(save: &Save, d: Dish) -> Vec<(Ingredient, Spot)> {
    if cooked(save, d) {
        return vec![];
    }
    d.ingredients().iter().map(|&i| (i, save.spot(i))).collect()
}

/// Draws the card and returns what a tap on it opens.
pub(crate) fn draw(k: &Mock, save: &Save, d: Dish, art: [&Plants; 3], face: Vec2, now: f32) -> Option<Event> {
    let m = k.m;
    let cloud_r = k.r(CLOUD.0, CLOUD.1, CLOUD.2, CLOUD.3);
    cloud(k, cloud_r, &[], 0.0, face);
    super::kitchen::dish_fit(d, vec2(cloud_r.center().x, cloud_r.center().y + 20.0 * m), 70.0 * m, 46.0 * m, 1.0);
    let list = bubbles(save, d);
    let sway = |n: usize| if motion::reduced() { 0.0 } else { (now * 1.3 + n as f32 * 0.8).sin() * 3.0 * m };
    let at = |n: usize| vec2(cloud_r.center().x + sway(n + 1), cloud_r.bottom() + (FIRST + GAP * n as f32) * m);
    let mut prev = vec2(cloud_r.center().x, cloud_r.bottom() - 6.0 * m);
    for n in 0..list.len() {
        dotted(&[prev, at(n)], 4.0 * m, 0.8 * m, fade(SILVER, 0.6));
        prev = at(n);
    }
    let mut ev = None;
    for (n, &(i, spot)) in list.iter().enumerate() {
        bubble(art, i, spot, at(n), m);
        let reach = (R + 6.0) * m;
        if control::tap(Rect::new(at(n).x - reach, at(n).y - reach, 2.0 * reach, 2.0 * reach), None).tapped {
            ev = Some(go(i, spot));
        }
    }
    // a bubble's tap wins over the cloud's
    ev.or_else(|| control::tap(cloud_r, None).tapped.then(|| cloud_event(save, d)))
}

/// What a tap on the cloud (or her line for the dish) opens: the feed, else the first ingredient still away, else the Kitchen.
pub(crate) fn cloud_event(save: &Save, d: Dish) -> Event {
    match save.dish_step(d) {
        WishStep::Feed => Event::OpenFeed,
        _ => bubbles(save, d).into_iter().find(|b| b.1 != Spot::Pantry).map_or(Event::OpenKitchen, |(i, s)| go(i, s)),
    }
}

/// One ingredient's bubble centred on `c`.
fn bubble(art: [&Plants; 3], i: Ingredient, spot: Spot, c: Vec2, m: f32) {
    let r = R * m;
    let ghost = matches!(spot, Spot::Absent | Spot::Seed { .. });
    if !ghost {
        ui::light::dot(c, r + 1.5 * m, fade(WHITE, 0.9));
    }
    ui::light::dot(c, r, if ghost { NIGHT_DISC } else { PEARL });
    super::kitchen::ingredient(art, i, c, r * 1.5);
    match spot {
        Spot::Pantry => {
            // a small gold star on the rim: held
            let rim = c + vec2(0.72, -0.72) * r;
            let star: Vec<Vec2> = (0..=10).map(|n| rim + Vec2::from_angle(-FRAC_PI_2 + n as f32 * TAU / 10.0) * if n % 2 == 0 { 5.5 } else { 2.4 } * m).collect();
            ui::light::dot(rim, 3.0 * m, STAR_GOLD);
            ui::light::light(&star, 1.0, STAR_GOLD, 1.0, m);
        }
        Spot::Growing { frac, .. } => {
            ui::light::dot(c, r, fade(PEARL, 0.62)); // the art fades, the arc says how far it is
            let track = ui::light::arc(c, r + 2.5 * m, r + 2.5 * m, 0.0, TAU, 28);
            ui::light::ink(&track, fade(TIN_MINT, 0.3), m);
            let pts = ui::light::arc(c, r + 2.5 * m, r + 2.5 * m, -FRAC_PI_2, -FRAC_PI_2 + TAU * frac.clamp(0.0, 1.0), 28);
            ui::light::light(&pts, 1.0, TIN_MINT, 1.0, m);
        }
        _ => {
            ui::light::dot(c, r, fade(NIGHT_DISC, 0.88)); // the art darkens to its shape
            let ring = ui::light::arc(c, r, r, 0.0, TAU, 20);
            dotted(&ring, 4.0 * m, 0.8 * m, fade(SILVER, 0.7));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::garden::Species;

    #[test]
    fn four_bubbles_still_clear_the_journal() {
        let _serial = crate::ui::local::serial();
        let journal_top = super::super::main_screen::MAIN_JOURNAL.1 - 45.0;
        assert!(rect(4).bottom() <= journal_top, "{} vs {journal_top}", rect(4).bottom());
        assert!(rect(4).right() <= 390.0);
    }

    #[test]
    fn each_bubble_leads_to_where_its_ingredient_is() {
        let _serial = crate::ui::local::serial();
        let corn = Ingredient::Plant(Species::Corn);
        let egg = Ingredient::Barn(coven_meta::barn::Animal::Hen);
        assert_eq!(go(corn, Spot::Pantry), Event::OpenKitchen);
        assert_eq!(go(corn, Spot::Growing { caves: false, at: 2, frac: 0.5 }), Event::OpenPotBloom(2));
        assert_eq!(go(corn, Spot::Seed { caves: false }), Event::OpenPot);
        assert_eq!(go(egg, Spot::Absent), Event::OpenBarn);
        assert_eq!(go(corn, Spot::Absent), Event::OpenLevel);
    }

    #[test]
    fn a_cooked_dish_hangs_no_bubbles() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        let d = Dish::BerryBowl;
        assert_eq!(bubbles(&s, d).len(), 2);
        s.kitchen.dishes[d as usize] = 1;
        assert!(bubbles(&s, d).is_empty());
    }
}
