//! Wants (#14, PRODUCT.md section 4): Bumbleina wishes for one plant at a time. The wish waits forever, through days and
//! restarts; giving her that harvested food grants it for a bonus, and she picks a new wish from what can grow now.
//! Plants keep their natural colours (PRODUCT.md section 5), so a want names a species, not a colour.
use crate::garden::{pick, Species};
use crate::Save;

/// Moves granting a want pays: more than the day's-first bonus (+10), less than a return (+20).
pub const WANT_MOVES: u32 = 15;

/// Where the player is on the wished-for plant's loop (#236). Steps 1 to 5 are the card's lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WishStep {
    NoWish,
    /// No seed of the species: win a level.
    Seed,
    /// Holds the seed; `mana` is whether POUR mana of the wish's colour is ready (green, or violet for a mushroom).
    Plant { mana: bool },
    /// Planted, waiting for a focus to bloom it.
    Focus,
    /// Bloomed in this pot.
    Harvest(usize),
    /// Harvested food held: feed her.
    Feed,
}

impl WishStep {
    /// The card line this step marks (1 to 5), none without a wish.
    pub fn line(self) -> Option<usize> {
        match self {
            WishStep::NoWish => None,
            WishStep::Seed => Some(1),
            WishStep::Plant { .. } => Some(2),
            WishStep::Focus => Some(3),
            WishStep::Harvest(_) => Some(4),
            WishStep::Feed => Some(5),
        }
    }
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
                return if caves.ready(i) { WishStep::Harvest(i) } else { WishStep::Focus };
            }
            if self.seeds.contains(&w) {
                return WishStep::Plant { mana: self.mana[crate::garden::PURPLE as usize] >= crate::garden::POUR };
            }
            return WishStep::Seed;
        }
        // two pots of the species: a bloomed one wins over a bud
        match (0..self.pots.len()).filter(|&i| self.pots[i] == Some(crate::garden::Bud::Plant(w))).max_by_key(|&i| self.bloom_in(i).is_some()) {
            Some(i) if self.bloom_in(i).is_some() => WishStep::Harvest(i),
            Some(_) => WishStep::Focus,
            None if self.seeds.contains(&w) => WishStep::Plant { mana: self.mana[crate::garden::GREEN as usize] >= crate::garden::POUR },
            None => WishStep::Seed,
        }
    }
}

impl Save {
    /// Gives Bumbleina one `food` she wished for: pays `WANT_MOVES`, uses up the food and picks her next want.
    /// None, and nothing changes, if `food` isn't her want or there's none to give.
    pub fn grant(&mut self, food: Species) -> Option<u32> {
        let at = self.garden.food.iter().position(|&f| f == food).filter(|_| self.want == Some(food))?;
        self.garden.food.remove(at);
        self.bank.credit(WANT_MOVES);
        let roll = self.rewards.next();
        self.want = Some(self.next_want(roll));
        Some(WANT_MOVES)
    }

    /// A new want, drawn by `roll`: any species open at the player level (a mushroom weighs a third of a garden species, #561), never the one just wished for while another is.
    pub(crate) fn next_want(&self, roll: u64) -> Species {
        let level = self.progress.level();
        let pool: Vec<(Species, u64)> = Species::ALL.into_iter().filter(|&s| crate::xp::seed_open(s, level) && Some(s) != self.want).map(|s| (s, if s.grows_in_caves() { 1 } else { 3 })).collect();
        pick(roll, &pool).or(self.want).unwrap_or(Species::Kale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::DEFAULT_PRESET;

    const T0: u64 = 1_700_000_000;

    #[test]
    fn a_new_save_wants_something_it_can_grow() {
        let s = Save::new();
        assert!(s.want.is_some_and(|w| crate::xp::seed_open(w, 1)));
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
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Focus);
        g.blooms.push(Bloom { pot: 1, shimmer: false, new: false, seen: true });
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Harvest(1));
        g.pots[0] = Some(Bud::Plant(Species::Corn)); // a bud in the higher pot must not hide the bloom below
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Harvest(1));
        g.pots[0] = None;
        g.food.push(Species::Corn);
        assert_eq!(g.wish_step(&Default::default(), w), WishStep::Feed);
        assert_eq!(WishStep::Feed.line(), Some(5));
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
        assert_eq!(g.wish_step(&c, w), WishStep::Focus);
        c.nooks[3].grown = MUSHROOM_MIN;
        assert_eq!(g.wish_step(&c, w), WishStep::Harvest(3));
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
        let mushrooms = (0..3_000).filter(|&roll| s.next_want(roll * 7_919).grows_in_caves()).count();
        assert!(mushrooms < 600, "{mushrooms} of 3000 wishes are mushrooms");
    }

    #[test]
    fn new_wants_come_only_from_unlocked_species() {
        for xp in [0, 200, 2_000, 100_000] {
            let mut s = Save::new();
            s.progress.xp = xp;
            let level = s.progress.level();
            for roll in 0..300 {
                let w = s.next_want(roll);
                assert!(crate::xp::seed_open(w, level), "{w:?} at level {level}");
                s.want = Some(w);
            }
        }
    }
}
