//! Harvest, keep, feed and energy (#11, PRODUCT.md sections 4 and 5). A bloom is harvested into food (freeing its pot)
//! or, if it shimmers, kept as a decoration. Food fills Bumbleina's energy; a full meter pays a gift and starts again.
//! Energy has no clock: it never drains, never resets daily and never gates play.
use crate::bloom::Bloom;
use crate::garden::{Bud, Garden, Rarity, Species};
use crate::kitchen::Dish;
use crate::Save;

/// Pearls in the meter (the Feed mockup's ten).
pub const FULL: u32 = 10;
/// Energy one food gives. Every food plant gives the same.
pub const PER_FOOD: u32 = 1;

/// What feeding did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fed {
    /// No such food to give.
    NoFood,
    Ate,
    /// The meter filled: this seed was gifted and the meter starts again.
    Gift(Species),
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
    /// Feeds Bumbleina one `food`. When that fills the meter she gifts a starlit-or-better seed and the meter starts again.
    pub fn feed(&mut self, food: Species) -> Fed {
        let g = &mut self.garden;
        let Some(at) = g.food.iter().position(|&f| f == food) else { return Fed::NoFood };
        g.food.remove(at);
        g.energy += PER_FOOD;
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
        self.garden.energy += dish_stars(d) + self.luck.feed_perfect();
        if self.garden.energy < FULL {
            return Fed::Ate;
        }
        self.gifted()
    }

    /// The meter is full: it starts again (keeping any overflow) and she gifts a seed.
    fn gifted(&mut self) -> Fed {
        self.garden.energy -= FULL;
        let seed = gift(self.rewards.next(), self.progress.level());
        self.garden.seeds.push(seed);
        Fed::Gift(seed)
    }
}

/// Stars a dish lights, by size (#435): one per ingredient, up to three. A fallback (its mix is unknown here) lights one, the
/// least a dish can: a 3-ingredient feast lights 3.
pub fn dish_stars(d: Dish) -> u32 {
    d.ingredients().len().clamp(1, 3) as u32
}

/// A starlit-or-better seed at any level; starlit is three times likelier than moonkissed. Mushrooms wait for the
/// Caves, so every gift shows up where the player can plant it.
fn gift(roll: u64, level: u32) -> Species {
    let pool: Vec<(Species, u64)> = Species::ALL
        .into_iter()
        // species some level pays out are the ones with art; flowers and carnivorous plants have none yet
        .filter(|&s| crate::xp::seed_open(s, u32::MAX) && (!s.grows_in_caves() || level >= crate::caves::mushrooms_wake()))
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
        let Fed::Gift(seed) = s.feed(Species::Kale) else { panic!("a full meter gifts") };
        assert!(rare(seed), "{seed:?}");
        assert_eq!((s.garden.energy, s.garden.seeds.clone(), s.garden.food.len()), (0, vec![seed], 2));
        assert_eq!(s.feed(Species::Kale), Fed::Ate);
        assert_eq!(s.garden.energy, PER_FOOD);
    }

    #[test]
    fn a_dish_lights_stars_by_size_and_overflow_carries_into_the_next_heart() {
        let mut s = Save::new();
        assert_eq!(s.feed_dish(Dish::Shortcake), Fed::NoFood);
        s.kitchen.dishes[Dish::Shortcake as usize] = 2;
        s.kitchen.dishes[Dish::Punch as usize] = 1;
        assert_eq!((dish_stars(Dish::Punch), dish_stars(Dish::BerryBowl), dish_stars(Dish::Shortcake)), (1, 2, 3));
        assert_eq!(Dish::ALL.iter().filter(|d| d.is_fallback()).map(|&d| dish_stars(d)).collect::<Vec<_>>(), [1; 4], "she loves a fallback least");
        s.garden.energy = 8;
        let Fed::Gift(seed) = s.feed_dish(Dish::Shortcake) else { panic!("8 + 3 fills the heart") };
        assert_eq!((s.garden.energy, s.garden.seeds.clone(), s.kitchen.dishes[Dish::Shortcake as usize]), (1, vec![seed], 1));
        assert_eq!(s.feed_dish(Dish::Punch), Fed::Ate);
        assert_eq!(s.garden.energy, 2);
    }

    #[test]
    fn every_gift_is_starlit_or_better_and_both_tiers_turn_up() {
        // every gift has art: screens::cup::draw_stage draws veggies, fruits and mushrooms, not flowers or carnivorous plants
        let drawn = |s: Species| matches!(s.info().1, Category::Veggies | Category::Fruits | Category::Mushrooms);
        let gifts: Vec<Species> = (0..400).map(|r| gift(r, u32::MAX)).collect();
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
            let Fed::Gift(seed) = s.feed(Species::Kale) else { panic!("a full meter gifts") };
            assert!(rare(seed) && drawn(seed), "{seed:?}");
        }
    }

    #[test]
    fn no_gift_is_a_mushroom_before_the_caves_wake() {
        let w = crate::caves::mushrooms_wake();
        assert!((0..400).all(|r| !gift(r, w - 1).grows_in_caves()));
        assert!((0..400).any(|r| gift(r, w).grows_in_caves()));
        assert!((0..400).all(|r| !gift(r, 5).grows_in_caves()), "no cave species at level 5");
    }

    #[test]
    fn time_away_leaves_energy_unchanged() {
        let mut s = Save::new();
        s.garden.food = vec![Species::Corn; 4];
        (0..4).for_each(|_| assert_eq!(s.feed(Species::Corn), Fed::Ate));
        let t0 = 1_700_000_000;
        s.rewards.touch(t0);
        // a month away, a launch, a settle and a reload
        s.rewards.touch(t0 + 30 * 86_400);
        s.settle(t0 + 30 * 86_400, 0);
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.garden.energy, 4 * PER_FOOD);
    }

    #[test]
    fn old_saves_load_with_no_food_and_an_empty_meter() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"garden\":{\"pots\":[null],\"seeds\":[],\"mana\":[0,0,0,0,0,0]}}").unwrap();
        assert_eq!((s.garden.food.len(), s.garden.decorations.len(), s.garden.crystals.len(), s.garden.energy), (0, 0, 0, 0));
    }
}
