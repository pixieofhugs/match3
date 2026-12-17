//! Harvest, keep, feed and energy (#11, PRODUCT.md sections 4 and 5). A bloom is harvested into food (freeing its pot)
//! or, if it shimmers, kept as a decoration. Food fills Bumbleina's energy; a full meter pays a gift and starts again.
//! Energy has no clock: it never drains, never resets daily and never gates play.
use crate::bloom::Bloom;
use crate::garden::{Bud, Category, Garden, Rarity, Species};
use crate::luck::Tier;
use crate::kitchen::{Dish, Flavour};
use crate::Save;

/// Stars in the meter: four, so the sim's default month gives about a heart a day (#1231).
pub const FULL: u32 = 4;
/// Energy one food gives. Every food plant gives the same.
pub const PER_FOOD: u32 = 1;

/// What feeding did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fed {
    /// No such food to give.
    NoFood,
    Ate,
    /// The meter filled: she made this and the meter starts again.
    Gift(Pack),
}

/// What her full heart made (#436): a satchel charm (two for a bigger tier), already added to the satchel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    /// The tier rolled, the charm (`satchel::NAMES` index), and a second one in a bigger tier.
    Charms(Tier, usize, Option<usize>),
    /// A rare gift: one grown crystal, set in a Caves nook to melt into mana or set into a charm (#1223).
    Crystal(crate::garden::Crystal),
    /// Nothing is unlocked in the satchel yet (before level 10), so the gift is a starlit-or-better seed.
    Seed(Species),
}

/// The flavour a plant counts as when she is fed it raw, by category.
fn tastes(s: Species) -> Flavour {
    match s.info().1 {
        Category::Veggies => Flavour::Hearty,
        Category::Fruits => Flavour::Sweet,
        Category::Mushrooms => Flavour::Cozy,
        Category::Flowers => Flavour::Sparkly,
        Category::Carnivorous => Flavour::Spicy,
    }
}

impl Garden {
    /// Harvests the bloom in `pot`: a plant becomes food, a crystal joins the crystals, and either way the pot empties
    /// (a seed grows into one thing and is used up, #532). None (nothing changes) if that pot hasn't bloomed.
    pub fn harvest(&mut self, pot: usize) -> Option<Bud> {
        let bud = self.take(pot, |_, _| true)?;
        match bud {
            // shortcut: flowers and carnivorous plants also become food; they can't be grown yet, so revisit when they can
            Bud::Plant(s) => {
                self.food.push(s);
                self.hay += 1;
            }
            Bud::Crystal(c) => self.crystals.push(c),
        }
        Some(bud)
    }

    /// Keeps the shimmer bloom in `pot` as a garden decoration, emptying the pot. None (nothing changes) unless it is one.
    pub fn keep(&mut self, pot: usize) -> Option<Species> {
        let Bud::Plant(s) = self.take(pot, |b, bud| b.shimmer && matches!(bud, Bud::Plant(_)))? else { return None };
        self.decorations.push(s);
        Some(s)
    }

    fn take(&mut self, pot: usize, ok: impl Fn(Bloom, Bud) -> bool) -> Option<Bud> {
        let at = self.blooms.iter().position(|b| b.pot == pot)?;
        let bud = (*self.pots.get(pot)?)?;
        if !ok(self.blooms[at], bud) {
            return None;
        }
        self.blooms.remove(at);
        self.pots[pot] = None;
        self.grown.get_mut(pot).into_iter().for_each(|g| *g = 0);
        self.watered.get_mut(pot).into_iter().for_each(|w| *w = false);
        Some(bud)
    }

    /// Food grouped by kind, in the order each was first harvested: (species, how many).
    pub fn pantry(&self) -> Vec<(Species, usize)> {
        let mut out: Vec<(Species, usize)> = vec![];
        for &s in &self.food {
            match out.iter_mut().find(|p| p.0 == s) {
                Some(p) => p.1 += 1,
                None => out.push((s, 1)),
            }
        }
        out
    }
}

impl Save {
    /// Feeds Bumbleina one `food`. When that fills the meter she hands over a charm (a seed before any charm unlocks) and the meter starts again.
    pub fn feed(&mut self, food: Species) -> Fed {
        let g = &mut self.garden;
        let Some(at) = g.food.iter().position(|&f| f == food) else { return Fed::NoFood };
        g.food.remove(at);
        g.energy += PER_FOOD;
        self.luck.tasted(tastes(food));
        if g.energy < FULL {
            return Fed::Ate;
        }
        self.gifted()
    }

    /// Feeds Bumbleina one cooked `d` (#872): it lights `dish_stars(d)` stars, and what runs past a full meter carries
    /// into the next heart, so nothing is wasted.
    pub fn feed_dish(&mut self, d: Dish) -> Fed {
        let Some(n) = self.kitchen.dishes.get_mut(d as usize).filter(|n| **n > 0) else { return Fed::NoFood };
        *n -= 1;
        self.luck.tasted(d.flavour());
        self.garden.energy += dish_stars(d) + self.luck.feed_perfect();
        if self.garden.energy < FULL {
            return Fed::Ate;
        }
        self.gifted()
    }

    /// The meter is full: it starts again (keeping any overflow) and she hands over what she made: a tier rolled on the
    /// save's RNG, then charms leaning toward the last flavour fed (#436, tiers #447).
    fn gifted(&mut self) -> Fed {
        self.garden.energy -= FULL;
        // no charm unlocked yet: a seed, without spending a pending wish/perfect lift or the pity count on a tier
        if !self.satchel.unlocked.iter().any(|&u| u) {
            let seed = gift(self.rewards.next(), self.progress.level(), self.caves_built());
            self.garden.seeds.push(seed);
            return Fed::Gift(Pack::Seed(seed));
        }
        let tier = self.luck.roll_tier(self.rewards.next());
        // shortcut: handmade gives the rare crystal until cosmetics exist (#445); give it its own when they do
        if tier >= Tier::Rare && self.research.built(crate::research::Study::CavesMap) {
            let c = crate::garden::Crystal::ALL[(self.rewards.next() % 6) as usize];
            if self.caves.receive(c) {
                return Fed::Gift(Pack::Crystal(c));
            }
        }
        let (a, b) = (self.make_charm(), if tier == Tier::One { None } else { self.make_charm() });
        Fed::Gift(match a {
            Some(k) => Pack::Charms(tier, k, b),
            None => {
                let seed = gift(self.rewards.next(), self.progress.level(), self.caves_built());
                self.garden.seeds.push(seed);
                Pack::Seed(seed)
            }
        })
    }

    /// One use of an unlocked charm, chosen by flavour, added to the satchel.
    fn make_charm(&mut self) -> Option<usize> {
        let k = self.luck.charm(&self.satchel.unlocked, self.rewards.next())?;
        self.satchel.give_back(k);
        Some(k)
    }
}

/// Stars a dish lights, by size (#435): one per ingredient, up to three. A fallback (its mix is unknown here) lights one, the
/// least a dish can: a 3-ingredient feast lights 3.
pub fn dish_stars(d: Dish) -> u32 {
    d.ingredients().len().clamp(1, 3) as u32
}

/// A starlit-or-better seed at any level; starlit is three times likelier than moonkissed. Mushrooms wait for the
/// Caves, so every gift shows up where the player can plant it.
pub(crate) fn gift(roll: u64, level: u32, caves: bool) -> Species {
    let pool: Vec<(Species, u64)> = Species::ALL
        .into_iter()
        // species some level pays out are the ones with art; flowers and carnivorous plants have none yet
        .filter(|&s| crate::xp::seed_open(s, u32::MAX, caves) && (!s.grows_in_caves() || level >= crate::caves::mushrooms_wake()))
        .filter_map(|s| match s.rarity() {
            Rarity::Starlit => Some((s, 3)),
            Rarity::Moonkissed => Some((s, 1)),
            _ => None,
        })
        .collect();
    crate::garden::pick(roll, &pool).unwrap_or(Species::Kale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::{Category, Crystal};

    fn bloomed(pots: Vec<Option<Bud>>, shimmer: bool) -> Garden {
        let mut g = Garden { pots, ..Default::default() };
        g.bloom(crate::garden::BLOOM_MIN, || if shimmer { 0 } else { 1 });
        g
    }

    fn rare(s: Species) -> bool {
        matches!(s.rarity(), Rarity::Starlit | Rarity::Moonkissed)
    }

    #[test]
    fn harvest_empties_the_pot_of_a_plant_and_of_a_crystal() {
        let mut g = bloomed(vec![Some(Bud::Plant(Species::Peach)), Some(Bud::Crystal(Crystal::Opal)), None], false);
        g.pots[2] = Some(Bud::Plant(Species::Kale)); // a bud, not bloomed
        assert_eq!(g.harvest(2), None);
        assert_eq!(g.harvest(0), Some(Bud::Plant(Species::Peach)));
        // a plant becomes food and its pot is empty again
        assert_eq!((g.pots[0], g.food.clone(), g.free_pot(), g.minutes_left(0)), (None, vec![Species::Peach], Some(0), None));
        assert_eq!(g.bloom_in(0), None);
        // twice does nothing; a crystal frees its pot into the crystals
        assert_eq!(g.harvest(0), None);
        assert_eq!(g.harvest(1), Some(Bud::Crystal(Crystal::Opal)));
        assert_eq!((g.pots[1], g.crystals.clone(), g.food.len()), (None, vec![Crystal::Opal], 1));
        assert_eq!(g.hay, 1, "a plant leaves a bundle of hay for the cow's stall (#448); a crystal doesn't");
        assert!(g.blooms.is_empty());
    }

    #[test]
    fn keep_places_a_shimmer_as_a_decoration() {
        let mut plain = bloomed(vec![Some(Bud::Plant(Species::Kale))], false);
        assert_eq!(plain.keep(0), None, "only a shimmer can be kept");
        assert_eq!(plain.pots[0], Some(Bud::Plant(Species::Kale)));
        let mut g = bloomed(vec![Some(Bud::Plant(Species::Kale))], true);
        assert_eq!(g.keep(0), Some(Species::Kale));
        assert_eq!((g.pots[0], g.decorations.clone(), g.food.len(), g.blooms.len()), (None, vec![Species::Kale], 0, 0));
    }

    #[test]
    fn feeding_fills_the_meter_and_a_full_meter_gifts_and_restarts() {
        let mut s = Save::new();
        assert_eq!(s.feed(Species::Kale), Fed::NoFood);
        s.garden.food = vec![Species::Kale; FULL as usize + 2];
        for i in 1..FULL {
            assert_eq!(s.feed(Species::Kale), Fed::Ate);
            assert_eq!(s.garden.energy, i * PER_FOOD);
        }
        let Fed::Gift(Pack::Seed(seed)) = s.feed(Species::Kale) else { panic!("a full meter gifts, and a fresh satchel has no charm") };
        assert!(rare(seed), "{seed:?}");
        assert_eq!((s.garden.energy, s.garden.seeds.clone(), s.garden.food.len()), (0, vec![seed], 2));
        assert_eq!(s.feed(Species::Kale), Fed::Ate);
        assert_eq!(s.garden.energy, PER_FOOD);
    }

    #[test]
    fn a_full_meter_adds_uses_to_an_unlocked_charm_and_never_a_locked_one() {
        let mut s = Save::new();
        s.satchel.unlock(12); // comet charm and moon pin
        let before: u32 = s.satchel.uses.iter().sum();
        for _ in 0..60 {
            s.garden.food = vec![Species::Kale; 10];
            s.garden.energy = 0;
            let mut got = None;
            for _ in 0..FULL {
                if let Fed::Gift(p) = s.feed(Species::Kale) { got = Some(p) }
            }
            let Some(Pack::Charms(tier, k, second)) = got else { panic!("{got:?}") };
            assert!(k < 2 && second.is_none_or(|k| k < 2), "only unlocked items: {k} {second:?}");
            assert_eq!(second.is_some(), tier != Tier::One);
        }
        assert!(s.satchel.uses.iter().sum::<u32>() >= before + 60);
        assert_eq!(s.satchel.uses[2..], [0; 5], "nothing locked gained a use");
        assert!(s.garden.seeds.is_empty(), "the seed gift is gone");
    }

    #[test]
    fn the_last_flavour_fed_leans_the_charm_by_weight() {
        let all = [true; crate::satchel::ITEMS];
        // (flavour, items it leans toward): sweet star charm, hearty comet, spicy bomb, bright moon pin, cozy teacup, sparkly shooting star or fairy swap
        let table: [(Flavour, &[usize]); 6] = [
            (Flavour::Sweet, &[4]), (Flavour::Hearty, &[0]), (Flavour::Spicy, &[2]),
            (Flavour::Bright, &[1]), (Flavour::Cozy, &[6]), (Flavour::Sparkly, &[5, 3]),
        ];
        for (f, likes) in table {
            let mut l = crate::luck::Luck::default();
            l.tasted(f);
            // one full cycle of rolls: 6 weight for each liked item, 1 for each of the others
            let mut n = [0u32; crate::satchel::ITEMS];
            (0..(6 * likes.len() + 7 - likes.len()) as u64).for_each(|r| n[l.charm(&all, r).unwrap()] += 1);
            for (k, &c) in n.iter().enumerate() {
                assert_eq!(c, if likes.contains(&k) { 6 } else { 1 }, "{f:?} item {k}");
            }
        }
        // before any dish nothing leans; a locked item is never picked; nothing unlocked is None
        let l = crate::luck::Luck::default();
        assert!((0..28).all(|r| l.charm(&all, r).is_some()));
        let mut only = [false; crate::satchel::ITEMS];
        only[3] = true;
        assert!((0..28).all(|r| l.charm(&only, r) == Some(3)));
        assert_eq!(l.charm(&[false; crate::satchel::ITEMS], 5), None);
    }

    #[test]
    fn plants_and_wish_dishes_set_the_flavour_and_the_wish_lifts_the_gift() {
        let mut s = Save::new();
        s.garden.food = vec![Species::Pumpkin];
        s.feed(Species::Pumpkin);
        assert_eq!(tastes(Species::Peach), Flavour::Sweet);
        s.kitchen.dishes[Dish::Shortcake as usize] = 1;
        s.dish_want = Some(Dish::Shortcake);
        s.grant_dish(Dish::Shortcake).unwrap();
        assert_eq!(s.luck.clone().roll_tier(0), Tier::Two, "her wish dish moves her next gift up a tier");
    }

    #[test]
    fn a_dish_lights_stars_by_size_and_overflow_carries_into_the_next_heart() {
        let mut s = Save::new();
        assert_eq!(s.feed_dish(Dish::Shortcake), Fed::NoFood);
        s.kitchen.dishes[Dish::Shortcake as usize] = 2;
        s.kitchen.dishes[Dish::Punch as usize] = 1;
        assert_eq!((dish_stars(Dish::Punch), dish_stars(Dish::BerryBowl), dish_stars(Dish::Shortcake)), (1, 2, 3));
        assert_eq!(Dish::ALL.iter().filter(|d| d.is_fallback()).map(|&d| dish_stars(d)).collect::<Vec<_>>(), [1; 4], "she loves a fallback least");
        s.garden.energy = FULL - 2;
        let Fed::Gift(Pack::Seed(seed)) = s.feed_dish(Dish::Shortcake) else { panic!("two short + 3 fills the heart") };
        assert_eq!((s.garden.energy, s.garden.seeds.clone(), s.kitchen.dishes[Dish::Shortcake as usize]), (1, vec![seed], 1));
        assert_eq!(s.feed_dish(Dish::Punch), Fed::Ate);
        assert_eq!(s.garden.energy, 2);
    }

    #[test]
    fn a_heart_with_no_charm_unlocked_gives_a_seed_and_keeps_the_lift_and_the_pity_count() {
        let mut s = Save::new();
        s.luck.lift_gift();
        let before = s.luck.clone();
        s.garden.energy = FULL;
        assert!(matches!(s.gifted(), Fed::Gift(Pack::Seed(_))));
        assert_eq!((s.garden.energy, s.luck), (0, before));
    }

    #[test]
    fn every_gift_is_starlit_or_better_and_both_tiers_turn_up() {
        // every gift has art: screens::cup::draw_stage draws veggies, fruits and mushrooms, not flowers or carnivorous plants
        let drawn = |s: Species| matches!(s.info().1, Category::Veggies | Category::Fruits | Category::Mushrooms);
        let gifts: Vec<Species> = (0..400).map(|r| gift(r, u32::MAX, true)).collect();
        assert!(gifts.iter().all(|&s| rare(s) && drawn(s)), "{gifts:?}");
        assert!(gifts.contains(&Species::Pumpkin) && gifts.contains(&Species::Glowcap));
        let starlit = gifts.iter().filter(|s| s.rarity() == Rarity::Starlit).count();
        assert!(starlit > 2 * (400 - starlit), "starlit {starlit} of 400");
        // a level-1 save is gifted starlit or better too
        let mut s = Save::new();
        assert_eq!(s.progress.level(), 1);
        for _ in 0..40 {
            s.garden.food = vec![Species::Kale; 20];
            s.garden.energy = FULL - PER_FOOD;
            let Fed::Gift(Pack::Seed(seed)) = s.feed(Species::Kale) else { panic!("a full meter gifts a seed before charms unlock") };
            assert!(rare(seed) && drawn(seed), "{seed:?}");
        }
    }

    /// Gifts until a rare one (two charms) comes back; the nooks must not have moved.
    fn rare_gift_leaves_the_nooks(mut s: Save) {
        s.satchel.unlock(12);
        let before = s.caves.clone();
        let got = (0..400).find_map(|_| {
            s.garden.energy = FULL;
            match s.gifted() { Fed::Gift(Pack::Charms(t, a, Some(b))) if t >= Tier::Rare => Some((a, b)), _ => None }
        });
        assert!(got.is_some(), "a rare or handmade gift turns up in 400, as two charms");
        assert_eq!(s.caves, before);
    }

    #[test]
    fn a_rare_gift_is_two_charms_while_the_caves_sleep() {
        let s = Save::new();
        assert!(!s.research.built(crate::research::Study::CavesMap));
        rare_gift_leaves_the_nooks(s);
    }

    #[test]
    fn a_rare_gift_is_two_charms_when_every_crystal_nook_is_planted() {
        let mut s = Save::new();
        s.progress.xp = 1_000_000;
        s.research.grant(crate::research::Study::CavesMap);
        for c in crate::garden::Crystal::ALL.into_iter().take(crate::caves::CRYSTAL_NOOKS) {
            assert!(s.caves.receive(c));
        }
        rare_gift_leaves_the_nooks(s);
    }

    #[test]
    fn a_rare_gift_is_one_grown_crystal_in_a_nook_that_melts() {
        let mut s = Save::new();
        s.progress.xp = 1_000_000;
        s.research.grant(crate::research::Study::CavesMap);
        s.satchel.unlock(12);
        let got = (0..200).find_map(|_| {
            s.garden.energy = FULL;
            match s.gifted() { Fed::Gift(Pack::Crystal(c)) => Some(c), _ => None }
        });
        let c = got.expect("a rare or handmade gift turns up in 200");
        let i = (0..crate::caves::CRYSTAL_NOOKS).find(|&i| s.caves.ready(i)).expect("the crystal sits grown in a nook");
        assert_eq!(s.caves.nooks[i].bud, Some(Bud::Crystal(c)));
        let colour = crate::caves::forge_colour(c).unwrap_or(crate::garden::SUN);
        let melt = s.melt_crystal(i, colour).unwrap();
        assert_eq!(s.garden.mana[colour as usize], melt.before + melt.paid);
        assert_eq!(s.starshine, 0);
    }

    #[test]
    fn no_gift_is_a_mushroom_before_the_caves_wake() {
        let w = crate::caves::mushrooms_wake();
        assert!((0..400).all(|r| !gift(r, w - 1, true).grows_in_caves()));
        assert!((0..400).any(|r| gift(r, w, true).grows_in_caves()));
        assert!((0..400).all(|r| !gift(r, 5, true).grows_in_caves()), "no cave species at level 5");
    }

    #[test]
    fn time_away_leaves_energy_unchanged() {
        let mut s = Save::new();
        s.garden.food = vec![Species::Corn; 4];
        (0..FULL - 1).for_each(|_| assert_eq!(s.feed(Species::Corn), Fed::Ate));
        let t0 = 1_700_000_000;
        s.rewards.touch(t0);
        // a month away, a launch, a settle and a reload
        s.rewards.touch(t0 + 30 * 86_400);
        s.settle(t0 + 30 * 86_400, 0);
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.garden.energy, (FULL - 1) * PER_FOOD);
    }

    #[test]
    fn old_saves_load_with_no_food_and_an_empty_meter() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"garden\":{\"pots\":[null],\"seeds\":[],\"mana\":[0,0,0,0,0,0]}}").unwrap();
        assert_eq!((s.garden.food.len(), s.garden.decorations.len(), s.garden.crystals.len(), s.garden.energy), (0, 0, 0, 0));
    }
}
