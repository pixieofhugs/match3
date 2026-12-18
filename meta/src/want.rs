//! Wants (#14, PRODUCT.md section 4): Bumbleina wishes for one plant at a time. A wish still at the Seed step (no seed won
//! yet) rerolls on open after 2 unmet bonus days; once she is working on it, it waits through days and restarts.
//! Giving her that harvested food grants it for a bonus, and she picks a new wish from what can grow now.
//! Plants keep their natural colours (PRODUCT.md section 5), so a want names a species, not a colour.
use crate::garden::{pick, Bud, Species};
use crate::kitchen::{Dish, Ingredient};
use crate::Save;

/// Moves granting a want pays: more than the day's-first bonus (+10), less than a return (+20).
pub const WANT_MOVES: u32 = 15;
/// A dish wish takes grow, cook and feed (#866), so it pays more.
pub const WANT_MOVES_DISH: u32 = 25;

/// What she wishes for: a crop, or (once the Kitchen wakes) a dish.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    Crop(Species),
    Dish(Dish),
}

/// Where one ingredient of a wished dish is: held, growing (`caves`: in a nook, else a pot; `frac` of its minutes grown),
/// a seed in the tin, or nowhere yet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Pantry,
    Growing { caves: bool, at: usize, frac: f32 },
    Seed { caves: bool },
    Absent,
}

/// Where the player is on the wished-for plant's loop (#236). The card shows one line, for the current step (#694).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WishStep {
    NoWish,
    /// No seed of the species: win a level.
    Seed,
    /// Holds the seed; `mana` is whether its pour of the wish's colour is ready (its rarity's green, or `POUR` violet for a mushroom).
    Plant { mana: bool },
    /// Planted (or cooking), waiting for `left` more focused minutes.
    Focus { left: u32 },
    /// Bloomed in this pot.
    Harvest(usize),
    /// Harvested food held: feed her.
    Feed,
    /// A wished dish has every ingredient in the pantry: cook it.
    Cook,
    /// A wished dish is done on its burner: collect it.
    Collect,
}

impl crate::garden::Garden {
    /// The furthest step the garden has reached towards `want`.
    /// `caves` is where a mushroom wish grows.
    pub fn wish_step(&self, caves: &crate::caves::Caves, want: Option<Species>) -> WishStep {
        let Some(w) = want else { return WishStep::NoWish };
        if self.food.contains(&w) {
            return WishStep::Feed;
        }
        if w.grows_in_caves() {
            if let Some(i) = (0..caves.nooks.len()).find(|&i| caves.nooks[i].bud == Some(crate::garden::Bud::Plant(w))) {
                return if caves.ready(i) { WishStep::Harvest(i) } else { WishStep::Focus { left: caves.left(i).unwrap_or(0) } };
            }
            if self.seeds.contains(&w) {
                return WishStep::Plant { mana: self.mana[crate::garden::PURPLE as usize] >= crate::garden::POUR };
            }
            return WishStep::Seed;
        }
        // two pots of the species: a bloomed one wins over a bud
        match (0..self.pots.len()).filter(|&i| self.pots[i] == Some(crate::garden::Bud::Plant(w))).max_by_key(|&i| self.bloom_in(i).is_some()) {
            Some(i) if self.bloom_in(i).is_some() => WishStep::Harvest(i),
            Some(_) => WishStep::Focus { left: (0..self.pots.len()).filter(|&i| self.pots[i] == Some(crate::garden::Bud::Plant(w))).filter_map(|i| self.minutes_left(i)).min().unwrap_or(0) },
            None if self.seeds.contains(&w) => WishStep::Plant { mana: self.mana[crate::garden::GREEN as usize] >= w.rarity().pour() },
            None => WishStep::Seed,
        }
    }
}

impl Save {
    /// Her wish now: the dish if she has one, else the crop.
    pub fn wish(&self) -> Option<Want> {
        self.dish_want.map(Want::Dish).or(self.want.map(Want::Crop))
    }

    /// Her wish is still short of its seed. Reads progress, not the card: held food shows Seed before the House/Table wakes (#1640, #1684).
    pub fn wish_at_seed(&self) -> bool {
        match self.wish() {
            Some(Want::Dish(d)) => self.kitchen.dishes[d as usize] == 0 && self.dish_step(d) == WishStep::Seed,
            Some(Want::Crop(_)) => self.garden.wish_step(&self.caves, self.want) == WishStep::Seed,
            None => false,
        }
    }

    /// The seed a win must be while her wish is at its Seed step (#1488): the crop, or the first plant a dish still lacks.
    pub fn wish_seed(&self) -> Option<Species> {
        if !self.wish_at_seed() {
            return None;
        }
        match self.wish()? {
            Want::Crop(s) => Some(s),
            Want::Dish(d) => d.ingredients().iter().find(|i| self.spot(**i) != Spot::Pantry).and_then(|i| match i {
                Ingredient::Plant(s) => Some(*s),
                _ => None,
            }),
        }
    }

    /// Gives Bumbleina one `food` she wished for: pays `WANT_MOVES`, uses up the food and picks her next want.
    /// None, and nothing changes, if `food` isn't her want or there's none to give.
    pub fn grant(&mut self, food: Species) -> Option<u32> {
        let at = self.garden.food.iter().position(|&f| f == food).filter(|_| self.wish() == Some(Want::Crop(food)))?;
        self.garden.food.remove(at);
        self.bank.credit(WANT_MOVES);
        self.roll_wish();
        Some(WANT_MOVES)
    }

    /// `grant` for a cooked dish: pays `WANT_MOVES_DISH`.
    pub fn grant_dish(&mut self, d: Dish) -> Option<u32> {
        let n = self.kitchen.dishes.get_mut(d as usize).filter(|n| **n > 0 && self.dish_want == Some(d))?;
        *n -= 1;
        self.luck.tasted(d.flavour());
        self.luck.lift_gift(); // her wish dish pays double: her next gift is a tier up (#436)
        self.bank.credit(WANT_MOVES_DISH);
        self.roll_wish();
        Some(WANT_MOVES_DISH)
    }

    /// Her next wish: always a fresh crop in `want`, which a dish wish points at its first plant so the garden still leads her there;
    /// once the Kitchen wakes, 2 times in 3 it is a dish she could make from what is open.
    pub(crate) fn roll_wish(&mut self) {
        let roll = self.rewards.next();
        self.roll_wish_with(roll);
    }

    fn roll_wish_with(&mut self, roll: u64) {
        self.wish_day = None; // `open` stamps it. shortcut: the clock starts at the next open, not the roll
        self.want = Some(self.next_want(roll));
        let level = self.progress.level();
        let pool: Vec<Dish> = Dish::NAMED.into_iter().filter(|d| d.open(level, self.built_barn(), self.caves_built()) && Some(*d) != self.dish_want).collect();
        let dish = pool.get(roll.rotate_left(29) as usize % pool.len().max(1)).copied();
        self.dish_want = dish.filter(|_| level >= crate::kitchen::wakes() && roll.rotate_left(13) % 3 < 2);
        let first_plant = self.dish_want.and_then(|d| d.ingredients().iter().find_map(|i| if let Ingredient::Plant(s) = i { Some(*s) } else { None }));
        self.want = first_plant.or(self.want);
    }

    /// The first harvest of `s` (#866): the recipe it reveals, now saved as taught. None once `s` has taught one, or when nothing fits yet.
    pub fn reveal_harvest(&mut self, s: Species) -> Option<Dish> {
        let held = |i: Ingredient| i.held(&self.garden, &self.barn) > 0;
        let d = self.kitchen.reveal_for(s, self.progress.level(), self.built_barn(), self.caves_built(), held)?;
        self.kitchen.revealed_crops.push(s);
        self.kitchen.revealed.push(d);
        Some(d)
    }

    /// Where `i` is, for the dish wish's bubbles.
    pub fn spot(&self, i: Ingredient) -> Spot {
        if i.held(&self.garden, &self.barn) > 0 {
            return Spot::Pantry;
        }
        let Ingredient::Plant(s) = i else { return Spot::Absent };
        let g = &self.garden;
        if s.grows_in_caves() {
            let n = (0..self.caves.nooks.len()).find(|&n| self.caves.nooks[n].bud == Some(Bud::Plant(s)));
            return match n {
                Some(n) => Spot::Growing { caves: true, at: n, frac: (crate::caves::need(Bud::Plant(s)) - self.caves.left(n).unwrap_or(0)) as f32 / crate::caves::need(Bud::Plant(s)) as f32 },
                None if g.seeds.contains(&s) => Spot::Seed { caves: true },
                None => Spot::Absent,
            };
        }
        match (0..g.pots.len()).filter(|&p| g.pots[p] == Some(Bud::Plant(s))).max_by_key(|&p| g.bloom_in(p).is_some()) {
            Some(p) => Spot::Growing { caves: false, at: p, frac: (crate::garden::BLOOM_MIN - g.minutes_left(p).unwrap_or(0)) as f32 / crate::garden::BLOOM_MIN as f32 },
            None if g.seeds.contains(&s) => Spot::Seed { caves: false },
            None => Spot::Absent,
        }
    }

    /// The seed the planting tray leads with: a dish wish's first plant waiting in the seed tin, else her wish.
    pub fn tray_lead(&self) -> Option<Species> {
        let waiting = |i: &Ingredient| match (i, self.spot(*i)) { (Ingredient::Plant(s), Spot::Seed { caves: false }) => Some(*s), _ => None };
        self.dish_want.and_then(|d| d.ingredients().iter().find_map(waiting)).or(self.want)
    }

    /// The crop wish's step. Feeding happens at the tea table: before `Wake::Table` held food leads to the kitchen, and before
    /// `Wake::House` there is no kitchen either, so the card says to play (#1538).
    pub fn crop_step(&self) -> WishStep {
        use crate::wake::{woken, Wake};
        match self.garden.wish_step(&self.caves, self.want) {
            WishStep::Feed if !woken(self, Wake::House) => WishStep::Seed,
            WishStep::Feed if !woken(self, Wake::Table) => WishStep::Cook,
            step => step,
        }
    }

    /// The step towards a wished dish: feed it, collect it, wait for its pot, cook it, or (the plant it lacks) grow it.
    /// Before `Wake::Table` a held dish leads to play (the wins wake the Table), not to a kitchen with nothing to do (#1538).
    pub fn dish_step(&self, d: Dish) -> WishStep {
        let k = &self.kitchen;
        if k.dishes[d as usize] > 0 {
            return if crate::wake::woken(self, crate::wake::Wake::Table) { WishStep::Feed } else { WishStep::Seed };
        }
        if let Some(b) = k.burners.iter().position(|b| b.dish == Some(d)) {
            return if k.ready(b) { WishStep::Collect } else { WishStep::Focus { left: k.left(b).unwrap_or(0) } };
        }
        match d.ingredients().iter().find(|i| self.spot(**i) != Spot::Pantry) {
            None => WishStep::Cook,
            Some(&Ingredient::Plant(s)) => self.garden.wish_step(&self.caves, Some(s)),
            Some(_) => WishStep::Seed,
        }
    }

    /// A new want, drawn by `roll`: any species open at the player level (a mushroom weighs a third of a garden species, #561), never the one just wished for while another is.
    pub(crate) fn next_want(&self, roll: u64) -> Species {
        let level = self.progress.level();
        let pool: Vec<(Species, u64)> = Species::ALL.into_iter().filter(|&s| crate::xp::seed_open(s, level, self.caves_built()) && Some(s) != self.want).map(|s| (s, if s.grows_in_caves() { 1 } else { 3 })).collect();
        pick(roll, &pool).or(self.want).unwrap_or(Species::Kale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::DEFAULT_PRESET;

    const T0: u64 = 1_700_000_000;

    #[test]
    fn a_win_at_the_seed_step_is_the_wished_seed_with_or_without_the_par_bonus() {
        let mut s = Save::new();
        s.want = Some(Species::Kale);
        s.garden.herbarium = Species::ALL.to_vec(); // kale is the least likely draw (#1488)
        for (i, bonus) in [false, true].into_iter().cycle().take(40).enumerate() {
            s.garden.seeds.clear();
            let (seed, _) = s.level_won_par(0, &crate::garden::Purse::default(), i as u64 * 7919, i % 2 == 0, bonus);
            assert_eq!(seed, Species::Kale);
        }
    }

    #[test]
    fn a_dish_wish_wins_the_plant_it_still_lacks() {
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(20);
        s.dish_want = Some(Dish::CornMuffins); // corn + blueberry (#1604)
        s.garden.food = vec![Species::Corn];
        s.garden.herbarium = Species::ALL.to_vec();
        for i in 0..40u64 {
            s.garden.seeds.clear();
            let (seed, _) = s.level_won_par(0, &crate::garden::Purse::default(), i * 7919, i % 2 == 0, i % 3 == 0);
            assert_eq!(seed, Species::Blueberry);
        }
    }

    #[test]
    fn a_full_focus_that_rolls_a_seed_rolls_the_wished_one() {
        let mut s = Save::new();
        s.want = Some(Species::Kale);
        s.garden.herbarium = Species::ALL.to_vec();
        let mut rolled = 0;
        for rng in 1..60u64 {
            s.garden.seeds.clear();
            s.rewards.rng = rng;
            let at = T0 + rng * 86_400;
            s.begin(at, DEFAULT_PRESET);
            s.focus.as_mut().unwrap().recalc(at + 25 * 60, &mut s.bank, &[]);
            s.settle(at + 25 * 60, 0);
            assert!(s.garden.seeds.iter().all(|&x| x == Species::Kale), "{:?}", s.garden.seeds);
            rolled += s.garden.seeds.len();
        }
        assert!(rolled > 5, "about a third of sessions roll a seed");
    }

    #[test]
    fn a_wish_unmet_for_two_bonus_days_rerolls_on_open_and_an_old_save_waits() {
        let mut s = Save::new();
        s.open(T0, 0);
        let wish = s.want;
        s.open(T0 + 86_400, 0);
        assert_eq!(s.want, wish, "one day on is still within the wish's time");
        s.open(T0 + 3 * 86_400, 0);
        assert_ne!(s.want, wish);
        assert_eq!(s.wish_day, Some(crate::bonus::day(T0 + 3 * 86_400, 0)));
        let mut old: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        old.as_object_mut().unwrap().remove("wish_day");
        let mut old = Save::from_json(&old.to_string()).unwrap();
        let kept = old.want;
        old.open(T0 + 30 * 86_400, 0);
        assert_eq!(old.want, kept, "no wish_day counts as today");
    }

    #[test]
    fn a_new_save_wants_something_it_can_grow() {
        let s = Save::new();
        assert!(s.want.is_some_and(|w| crate::xp::seed_open(w, 1, true)));
    }

    #[test]
    fn a_want_survives_a_day_roll_and_a_restart() {
        let mut s = Save::new();
        s.want = Some(Species::Peach);
        // a session a day later settles, then the app restarts
        let later = T0 + 86_400;
        s.begin(later, DEFAULT_PRESET);
        s.focus.as_mut().unwrap().recalc(later + 25 * 60, &mut s.bank, &[]);
        s.settle(later + 25 * 60, 0);
        s.rewards.touch(later + 30 * 86_400);
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.want, Some(Species::Peach));
    }

    #[test]
    fn a_first_harvest_marks_its_crop_and_dish_once_and_a_crop_with_no_recipe_stays_unmarked() {
        let mut s = Save::new();
        assert_eq!(s.reveal_harvest(Species::Pumpkin), None, "nothing with pumpkin is open at level 1");
        assert!(s.kitchen.revealed_crops.is_empty(), "so it can teach at a later level");
        let d = s.reveal_harvest(Species::Corn).unwrap();
        assert_eq!((s.kitchen.revealed_crops.clone(), s.kitchen.revealed.clone()), (vec![Species::Corn], vec![d]));
        assert_eq!(s.reveal_harvest(Species::Corn), None);
    }

    #[test]
    fn old_saves_load_with_a_want() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert!(s.want.is_some());
    }

    #[test]
    fn granting_the_match_pays_and_clears() {
        let mut s = Save::new();
        s.want = Some(Species::Corn);
        s.garden.food = vec![Species::Kale, Species::Corn, Species::Corn];
        assert_eq!(s.grant(Species::Corn), Some(WANT_MOVES));
        assert_eq!((s.bank.moves, s.garden.food.clone()), (WANT_MOVES, vec![Species::Kale, Species::Corn]));
        assert!(s.want.is_some_and(|w| w != Species::Corn), "a new, different want");
    }

    #[test]
    fn the_wish_step_follows_the_garden() {
        use crate::bloom::Bloom;
        use crate::garden::{Bud, Garden, GREEN};
        let w = Some(Species::Corn);
        let mut g = Garden::default();
        assert_eq!(g.wish_step(&Default::default(), None), WishStep::NoWish);
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Seed);
        g.seeds = vec![Species::Kale, Species::Corn];
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Plant { mana: false });
        g.mana[GREEN as usize] = 3;
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Plant { mana: true });
        g.seeds.pop();
        g.pots[1] = Some(Bud::Plant(Species::Corn));
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Focus { left: crate::garden::BLOOM_MIN });
        g.blooms.push(Bloom { pot: 1, shimmer: false, new: false, seen: true });
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Harvest(1));
        g.pots[0] = Some(Bud::Plant(Species::Corn)); // a bud in the higher pot must not hide the bloom below
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Harvest(1));
        g.pots[0] = None;
        g.food.push(Species::Corn);
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Feed);
    }

    #[test]
    fn a_mushroom_wish_follows_the_nook() {
        use crate::caves::{Caves, Nook, MUSHROOM_MIN};
        use crate::garden::{Bud, Garden, PURPLE};
        let w = Some(Species::Glowcap);
        let (mut g, mut c) = (Garden::default(), Caves::default());
        g.seeds = vec![Species::Glowcap];
        assert_eq!(g.wish_step(&c, w), WishStep::Plant { mana: false });
        g.mana[PURPLE as usize] = 3;
        assert_eq!(g.wish_step(&c, w), WishStep::Plant { mana: true });
        g.seeds.clear();
        c.nooks[3] = Nook { bud: Some(Bud::Plant(Species::Glowcap)), ..Default::default() };
        assert_eq!(g.wish_step(&c, w), WishStep::Focus { left: MUSHROOM_MIN });
        c.nooks[3].grown = MUSHROOM_MIN;
        assert_eq!(g.wish_step(&c, w), WishStep::Harvest(3));
    }

    #[test]
    fn a_new_save_wishes_for_no_dish_from_a_home_not_built() {
        use crate::barn::{Animal, Stage};
        let honey = |d: Dish| d.ingredients().contains(&Ingredient::Barn(Animal::Bees));
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(Animal::Bees.arrives().max(5));
        let rolls = |s: &mut Save| (0..2_000u64).filter_map(|roll| { s.dish_want = None; s.roll_wish_with(roll * 7_919); s.dish_want }).collect::<Vec<_>>();
        assert!(!rolls(&mut s).into_iter().any(honey), "no hive, no honey wish");
        s.barn.stages[Animal::Bees as usize] = Stage::Home;
        s.research.grant(crate::research::Study::BarnPlans);
        assert!(rolls(&mut s).into_iter().any(honey), "the bees moved in: honey dishes come back");
    }

    #[test]
    fn a_level_6_save_without_the_caves_built_gets_no_mushroom_seed_gift_wish_or_dish() {
        use crate::garden::Purse;
        let mush = |d: Dish| d.ingredients().iter().any(|i| matches!(i, Ingredient::Plant(s) if s.grows_in_caves()));
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(crate::caves::mushrooms_wake());
        let seeds = |s: &Save| (0..2_000u64).map(|r| s.garden.clone().win_purse(&Purse::default(), r, s.progress.level(), s.caves_built(), r % 2 == 0, r % 3 == 0).0).collect::<Vec<_>>();
        let gifts = |s: &Save| (0..2_000u64).map(|r| crate::energy::gift(r, s.progress.level(), s.caves_built())).collect::<Vec<_>>();
        let wants = |s: &Save| (0..2_000u64).map(|r| s.next_want(r * 7_919)).collect::<Vec<_>>();
        let dishes = |s: &mut Save| (0..2_000u64).filter_map(|roll| { s.dish_want = None; s.roll_wish_with(roll * 7_919); s.dish_want }).collect::<Vec<_>>();
        assert!(!seeds(&s).iter().chain(&gifts(&s)).chain(&wants(&s)).any(|m| m.grows_in_caves()), "no Caves, no mushroom seed, gift or crop wish (#1131)");
        assert!(!dishes(&mut s).into_iter().any(mush), "no Caves, no mushroom dish wish");
        s.research.learned.push(crate::research::Study::CavesMap);
        assert!(!wants(&s).iter().any(|m| m.grows_in_caves()), "learned is not built");
        s.research.grant(crate::research::Study::CavesMap);
        for (what, got) in [("seed", seeds(&s)), ("gift", gifts(&s)), ("crop wish", wants(&s))] {
            assert!(got.iter().any(|m| m.grows_in_caves()), "the Caves are built: a mushroom {what} comes");
        }
        assert!(dishes(&mut s).into_iter().any(mush), "and a mushroom dish wish");
    }

    #[test]
    fn a_level_3_save_without_the_barn_built_has_no_hen_and_no_egg_wish() {
        use crate::barn::Animal;
        let egg = |d: Dish| d.ingredients().contains(&Ingredient::Barn(Animal::Hen));
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(Animal::Hen.arrives());
        let rolls = |s: &mut Save| (0..2_000u64).filter_map(|roll| { s.dish_want = None; s.roll_wish_with(roll * 7_919); s.dish_want }).collect::<Vec<_>>();
        assert!(s.built_barn().is_none() && !Dish::Omelette.open(s.progress.level(), s.built_barn(), s.caves_built()), "no Barn, no hen");
        assert!(!rolls(&mut s).into_iter().any(egg), "no Barn, no egg-dish wish (#1131)");
        s.research.learned.push(crate::research::Study::BarnPlans);
        assert!(!rolls(&mut s).into_iter().any(egg), "studied is not built");
        s.research.grant(crate::research::Study::BarnPlans);
        assert!(rolls(&mut s).into_iter().any(egg), "the Barn is built: the hen lays and egg dishes are wished");
    }

    #[test]
    fn dish_wishes_wait_for_the_kitchen_and_come_about_two_in_three() {
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(crate::kitchen::wakes() - 1);
        for roll in 0..200 {
            s.garden.food = vec![Species::Corn];
            s.want = Some(Species::Corn);
            s.dish_want = None;
            s.roll_wish_with(roll * 7_919);
            assert_eq!(s.dish_want, None, "no dish wish before the Kitchen wakes");
        }
        s.progress.xp = crate::xp::xp_for(crate::kitchen::wakes());
        let dishes = (0..3_000u64).filter(|&roll| { s.dish_want = None; s.roll_wish_with(roll * 7_919); s.dish_want.is_some_and(|d| d.open(s.progress.level(), s.built_barn(), s.caves_built())) }).count();
        assert!((1_800..2_200).contains(&dishes), "{dishes} of 3000");
        assert!(s.want.is_some_and(|w| crate::xp::seed_open(w, s.progress.level(), s.caves_built())));
    }

    #[test]
    fn feeding_a_wished_dish_pays_more_and_a_crop_wish_ignores_dishes() {
        let mut s = Save::new();
        s.dish_want = Some(Dish::BerryBowl);
        s.kitchen.dishes[Dish::BerryBowl as usize] = 2;
        s.garden.food = vec![Species::Corn];
        s.want = Some(Species::Corn);
        assert_eq!(s.grant(Species::Corn), None, "a dish wish is not a crop wish");
        assert_eq!(s.grant_dish(Dish::Omelette), None);
        assert_eq!(s.grant_dish(Dish::BerryBowl), Some(WANT_MOVES_DISH));
        assert_eq!((s.bank.moves, s.kitchen.dishes[Dish::BerryBowl as usize]), (WANT_MOVES_DISH, 1));
    }

    #[test]
    fn a_dish_wish_walks_grow_cook_collect_feed() {
        use crate::kitchen::Burner;
        let mut s = Save::new();
        let d = Dish::BerryBowl; // strawberry + blueberry
        assert_eq!(s.dish_step(d), WishStep::Seed);
        assert_eq!(s.spot(Ingredient::Plant(Species::Strawberry)), Spot::Absent);
        s.garden.seeds = vec![Species::Strawberry];
        assert_eq!(s.spot(Ingredient::Plant(Species::Strawberry)), Spot::Seed { caves: false });
        s.garden.seeds.clear();
        s.garden.pots[0] = Some(Bud::Plant(Species::Strawberry));
        s.garden.grown = vec![10];
        assert_eq!(s.spot(Ingredient::Plant(Species::Strawberry)), Spot::Growing { caves: false, at: 0, frac: 0.4 });
        assert_eq!(s.dish_step(d), WishStep::Focus { left: crate::garden::BLOOM_MIN - 10 });
        s.garden.pots[0] = None;
        s.garden.food = vec![Species::Strawberry, Species::Blueberry];
        assert_eq!(s.dish_step(d), WishStep::Cook);
        s.garden.food.clear();
        s.kitchen.burners[0] = Burner { dish: Some(d), done_min: 3, ..Default::default() };
        assert_eq!(s.dish_step(d), WishStep::Focus { left: d.minutes() - 3 });
        s.kitchen.burners[0].done_min = d.minutes();
        assert_eq!(s.dish_step(d), WishStep::Collect);
        s.kitchen.burners[0] = Burner::default();
        s.kitchen.dishes[d as usize] = 1;
        assert_eq!(s.dish_step(d), WishStep::Feed);
        s.ladder = true;
        assert_eq!(s.dish_step(d), WishStep::Seed, "a ladder save before the table wakes is sent to play, which wakes it (#1538)");
    }

    #[test]
    fn a_non_match_does_nothing() {
        let mut s = Save::new();
        s.want = Some(Species::Corn);
        s.garden.food = vec![Species::Kale];
        let before = s.clone();
        assert_eq!(s.grant(Species::Kale), None, "not her want");
        assert_eq!(s.grant(Species::Corn), None, "her want, but no corn harvested");
        assert_eq!(s, before);
    }

    #[test]
    fn mushrooms_are_a_small_share_of_wishes() {
        let mut s = Save::new();
        s.progress.xp = crate::xp::xp_for(10);
        assert_eq!(s.progress.level(), 10);
        s.research.grant(crate::research::Study::CavesMap);
        let mushrooms = (0..3_000).filter(|&roll| s.next_want(roll * 7_919).grows_in_caves()).count();
        assert!(0 < mushrooms && mushrooms < 600, "{mushrooms} of 3000 wishes are mushrooms");
    }

    #[test]
    fn new_wants_come_only_from_unlocked_species() {
        for xp in [0, 200, 2_000, 100_000] {
            let mut s = Save::new();
            s.progress.xp = xp;
            let level = s.progress.level();
            for roll in 0..300 {
                let w = s.next_want(roll);
                assert!(crate::xp::seed_open(w, level, true), "{w:?} at level {level}");
                s.want = Some(w);
            }
        }
    }

    #[test]
    fn the_tray_leads_with_the_dish_plant_in_the_seed_tin() {
        let mut s = Save::new();
        s.dish_want = Some(Dish::BerryBowl); // strawberry + blueberry
        s.want = Some(Species::Strawberry);
        s.garden.seeds = vec![Species::Strawberry, Species::Blueberry];
        assert_eq!(s.tray_lead(), Some(Species::Strawberry));
        s.garden.food = vec![Species::Strawberry];
        assert_eq!(s.tray_lead(), Some(Species::Blueberry), "the held one does not lead");
        s.dish_want = None;
        assert_eq!(s.tray_lead(), Some(Species::Strawberry), "a crop wish leads as before");
    }

    #[test]
    fn a_held_wish_crop_stops_forcing_the_seed_before_the_house_wakes() {
        let mut s = Save::new();
        s.ladder = true;
        s.dish_want = None;
        s.want = Some(Species::Kale);
        assert_eq!(s.wish_seed(), Some(Species::Kale));
        s.garden.food.push(Species::Kale);
        assert_eq!(s.crop_step(), WishStep::Seed, "the card still says play (#1538)");
        assert_eq!(s.wish_seed(), None, "but she holds the crop, so wins draw freely (#1684)");
    }
}
