//! Lucky moments (#447, odds from #453): each rolls on the save's seeded RNG and keeps a hidden pity, like shimmer
//! blooms (`bloom::PITY`) and the sealed roll (`bonus`). Pity counters are never shown, luck never touches moves, and a
//! rare result is always better, never worse: pity and lifts only ever turn a result up.
use crate::kitchen::Dish;
use crate::Save;
use serde::{Deserialize, Serialize};

/// Golden produce: about 1 in 25, and the next after this many without one.
pub const GOLDEN_ODDS: u64 = 25;
pub const GOLDEN_PITY: u32 = 40;
/// A perfect dish: about 1 in 12 (1 in 6 after a long session), and the next after this many without one.
pub const PERFECT_ODDS: u64 = 12;
pub const PERFECT_LONG_ODDS: u64 = 6;
pub const PERFECT_PITY: u32 = 25;
/// A shimmer animal on arrival: about 1 in 20, no pity (arrivals are few).
pub const ANIMAL_ODDS: u64 = 20;
/// Per thousand: one charm 70%, two 22%, rare 7%; handmade 1%, widening 6% a gift from the 46th, certain on the 60th.
const ONE: u64 = 700;
const TWO: u64 = 920;
const HANDMADE: u64 = 10;
const SOFT_STEP: u64 = 60;
pub const SOFT_FROM: u32 = 45;
pub const HARD_PITY: u32 = 60;

/// What a heart gift holds, worst to best.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tier {
    One,
    Two,
    Rare,
    Handmade,
}

impl Tier {
    fn up(self) -> Tier {
        match self {
            Tier::One => Tier::Two,
            Tier::Two => Tier::Rare,
            _ => Tier::Handmade,
        }
    }
}

/// The hidden pity counters (rolls since each last hit) and the perfect dish's pay. Old saves start at zero.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Luck {
    since_golden: u32,
    since_perfect: u32,
    since_handmade: u32,
    since_crystal: u32,
    /// Perfect dishes collected and not yet fed: each lights one more star and lifts her next gift a tier.
    perfect_held: u32,
    lift: bool,
}

/// A shimmer animal on arrival. No pity, so no state: `roll` is the save's RNG.
pub fn roll_animal(roll: u64) -> bool {
    roll.is_multiple_of(ANIMAL_ODDS)
}

fn hit(since: &mut u32, pity: u32, odds: u64, roll: u64) -> bool {
    let won = *since >= pity || roll.is_multiple_of(odds);
    *since = if won { 0 } else { *since + 1 };
    won
}

impl Luck {
    /// Golden produce (an egg, cream, honey or wool) as the Barn makes it.
    pub fn roll_golden(&mut self, roll: u64) -> bool {
        hit(&mut self.since_golden, GOLDEN_PITY, GOLDEN_ODDS, roll)
    }

    /// A perfect dish as it comes off the stove; `long` is a session of `bloom::LONG_MIN` or more.
    pub fn roll_perfect(&mut self, roll: u64, long: bool) -> bool {
        hit(&mut self.since_perfect, PERFECT_PITY, if long { PERFECT_LONG_ODDS } else { PERFECT_ODDS }, roll)
    }

    /// A shimmer crystal, as blooms shimmer (`bloom::SHIMMER_ODDS`, `bloom::PITY`).
    pub fn roll_crystal(&mut self, roll: u64) -> bool {
        hit(&mut self.since_crystal, crate::bloom::PITY, crate::bloom::SHIMMER_ODDS, roll)
    }

    /// What her next heart gift holds. A perfect dish's lift moves it up one tier; the 60th gift is handmade at the latest.
    pub fn roll_tier(&mut self, roll: u64) -> Tier {
        let r = roll % 1000;
        let widen = HANDMADE + SOFT_STEP * u64::from(self.since_handmade.saturating_sub(SOFT_FROM - 1));
        let mut t = if self.since_handmade >= HARD_PITY - 1 || r >= 1000u64.saturating_sub(widen) {
            Tier::Handmade
        } else if r < ONE {
            Tier::One
        } else if r < TWO {
            Tier::Two
        } else {
            Tier::Rare
        };
        if std::mem::take(&mut self.lift) {
            t = t.up();
        }
        self.since_handmade = if t == Tier::Handmade { 0 } else { self.since_handmade + 1 };
        t
    }

    /// A dish is fed: a held perfect one lights one more star and lifts the next gift.
    pub(crate) fn feed_perfect(&mut self) -> u32 {
        let perfect = self.perfect_held > 0;
        self.perfect_held -= perfect as u32;
        self.lift |= perfect;
        perfect as u32
    }
}

impl Save {
    /// Collects burner `i`'s dish and rolls it for perfect (`Luck::feed_perfect` pays it when fed). The bool is whether it was.
    pub fn collect_dish(&mut self, i: usize) -> Option<(Dish, bool)> {
        let d = self.kitchen.collect(i)?;
        let perfect = self.luck.roll_perfect(self.rewards.next(), false);
        self.luck.perfect_held += perfect as u32;
        Some((d, perfect))
    }

    /// `Caves::bench` with the crystal rolled for a shimmer, which melts into triple the charm. Returns (charm, shimmer).
    pub fn bench_crystal(&mut self, i: usize) -> Option<(usize, bool)> {
        let k = self.caves.bench(i, &mut self.satchel)?;
        let shimmer = self.luck.roll_crystal(self.rewards.next());
        if shimmer {
            self.satchel.give_back(k);
            self.satchel.give_back(k);
        }
        Some((k, shimmer))
    }
}

/// The odds sheet's lines (the first is its title), in plain words, from the constants the rolls use.
pub fn odds_lines() -> Vec<String> {
    vec![
        "what luck can bring".into(),
        format!("golden eggs, cream, honey and wool: about 1 in {GOLDEN_ODDS}"),
        format!("a perfect dish: about 1 in {PERFECT_ODDS}, 1 in {PERFECT_LONG_ODDS} after a long session"),
        format!("{}% of gifts are one charm, {}% two, {}% a rare one, {}% something {{they}} made", ONE / 10, (TWO - ONE) / 10, (1000 - HANDMADE - TWO) / 10, HANDMADE / 10),
        format!("a shimmer animal arriving: about 1 in {ANIMAL_ODDS}"),
        format!("a shimmer crystal: about 1 in {}", crate::bloom::SHIMMER_ODDS),
        format!("something {{they}} made always comes within {HARD_PITY} gifts"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The save's RNG from a fixed seed, as every caller draws it.
    fn rng(seed: u64) -> impl FnMut() -> u64 {
        let mut r = crate::bonus::Rewards { rng: seed, ..Default::default() };
        move || r.next()
    }

    /// A roll no 1-in-N odds hit.
    const MISS: u64 = 1;

    #[test]
    fn pity_guarantees_each_moment_within_its_count() {
        type Roll = Box<dyn FnMut(&mut Luck) -> bool>;
        let rolls: [(u32, Roll); 3] = [
            (GOLDEN_PITY, Box::new(|l| l.roll_golden(MISS))),
            (PERFECT_PITY, Box::new(|l| l.roll_perfect(MISS, false))),
            (crate::bloom::PITY, Box::new(|l| l.roll_crystal(MISS))),
        ];
        for (pity, mut f) in rolls {
            let mut l = Luck::default();
            assert!((0..pity).all(|_| !f(&mut l)), "misses before the pity roll");
            assert!(f(&mut l), "the roll after {pity} misses always hits");
            assert!(!f(&mut l), "and the count starts over");
        }
        // handmade: the 60th gift at the latest, on fixed seeds and on the worst luck
        for seed in [1, 2, 3, 99] {
            let (mut l, mut next, mut since) = (Luck::default(), rng(seed), 0);
            for _ in 0..5000 {
                since = if l.roll_tier(next()) == Tier::Handmade { 0 } else { since + 1 };
                assert!(since < HARD_PITY, "seed {seed}: {since} gifts without a handmade one");
            }
        }
        let mut l = Luck::default();
        let run: Vec<Tier> = (0..HARD_PITY).map(|_| l.roll_tier(0)).collect();
        assert_eq!(run.iter().filter(|&&t| t == Tier::Handmade).count(), 1, "worst luck still gets one in 60");
        assert_eq!(run[(HARD_PITY - 1) as usize], Tier::Handmade);
    }

    #[test]
    fn the_odds_are_about_what_the_sheet_says() {
        let mut next = rng(11);
        let n = 20_000;
        let mut l = Luck::default();
        let tiers: Vec<Tier> = (0..n).map(|_| l.roll_tier(next())).collect();
        let pct = |t: Tier| tiers.iter().filter(|&&x| x == t).count() * 100 / n;
        let got = [pct(Tier::One), pct(Tier::Two), pct(Tier::Rare)];
        assert!((66..=72).contains(&got[0]) && (20..=24).contains(&got[1]) && (6..=9).contains(&got[2]), "{got:?}");
        assert!(roll_animal(0) && !roll_animal(1));
        assert!((0..n).filter(|_| roll_animal(next())).count() * 100 / n < 7);
    }

    #[test]
    fn a_rare_result_is_always_better_never_worse() {
        let mut next = rng(5);
        for _ in 0..2000 {
            let (roll, since) = (next(), (next() % 60) as u32);
            let plain = Luck { since_handmade: since, ..Default::default() }.roll_tier(roll);
            let lifted = Luck { since_handmade: since, lift: true, ..Default::default() }.roll_tier(roll);
            assert!(lifted >= plain, "a lift never lowers {plain:?}");
            assert!(plain >= Luck::default().roll_tier(roll), "pity never lowers a result");
        }
        assert_eq!(Luck { lift: true, ..Default::default() }.roll_tier(0), Tier::Two);
        assert_eq!(Luck { lift: true, ..Default::default() }.roll_tier(999), Tier::Handmade);
    }

    #[test]
    fn a_perfect_dish_lights_one_more_star_and_lifts_the_next_gift_once() {
        use crate::energy::dish_stars;
        let mut s = Save::new();
        s.kitchen.dishes[Dish::FruitCup as usize] = 2;
        s.luck.perfect_held = 1;
        s.feed_dish(Dish::FruitCup);
        assert_eq!(s.garden.energy, dish_stars(Dish::FruitCup) + 1);
        assert_eq!(s.luck.clone().roll_tier(0), Tier::Two, "her next gift moves up a tier");
        s.luck.roll_tier(0); // the gift is rolled; the lift is spent
        s.feed_dish(Dish::FruitCup);
        assert_eq!(s.garden.energy, 2 * dish_stars(Dish::FruitCup) + 1, "a plain dish lights its own stars");
        assert_eq!(s.luck.clone().roll_tier(0), Tier::One);
    }

    #[test]
    fn collecting_rolls_perfect_on_the_save_rng_and_holds_it_until_fed() {
        let mut s = Save::new();
        s.rewards.rng = 3;
        s.luck.since_perfect = PERFECT_PITY;
        s.kitchen.burners[0] = crate::kitchen::Burner { dish: Some(Dish::FruitCup), done_min: Dish::FruitCup.minutes() };
        assert_eq!(s.collect_dish(0), Some((Dish::FruitCup, true)), "pity makes it perfect");
        assert_eq!(s.collect_dish(0), None);
        assert_eq!(s.luck.perfect_held, 1);
    }

    #[test]
    fn old_saves_load_with_fresh_luck() {
        assert_eq!(serde_json::from_str::<Luck>("{}").unwrap(), Luck::default());
    }

    #[test]
    fn the_sheet_is_lowercase_and_reads_the_gift_odds() {
        let lines = odds_lines();
        assert!(lines.iter().all(|l| *l == l.to_lowercase()));
        assert!(lines.concat().contains("70% of gifts are one charm, 22% two, 7% a rare one, 1% something {they} made"));
    }
}
