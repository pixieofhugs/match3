//! Blooming (#10, PRODUCT.md section 5): every bud blooms when a focus session settles, never on a wall clock.
//! Each plant bloom rolls for a shimmer; the herbarium logs each species' first bloom and its first shimmer.
use crate::garden::{Bud, Garden, BLOOM_MIN, GREEN, WATER_COST, WATER_MIN};
use serde::{Deserialize, Serialize};

/// About 1 in 30 blooms shimmer.
pub const SHIMMER_ODDS: u64 = 30;
/// About 1 in 10 after a long session.
pub const LONG_ODDS: u64 = 10;
/// Focused minutes that make a session long.
pub const LONG_MIN: u32 = 50;
/// After this many plant blooms without a shimmer the next one shimmers. Hidden: never shown as a counter.
pub const PITY: u32 = 40;
/// Collectibles a player can win today (#1032): every species a win can pay, normal and shimmer.
pub fn collectibles() -> usize {
    2 * crate::garden::Species::ALL.iter().filter(|&&s| crate::xp::seed_open(s, u32::MAX, true)).count()
}

/// A pot that has bloomed. It stays in its pot until it is harvested or kept (#11).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bloom {
    pub pot: usize,
    pub shimmer: bool,
    /// This was the species' first bloom, so the herbarium just logged it.
    pub new: bool,
    /// The Garden has shown its plot.
    pub seen: bool,
}

impl Garden {
    /// Grows every bud not yet bloomed by the session's `min` paid minutes and blooms those that reach `BLOOM_MIN`.
    /// Only `Save::settle` calls it, when a focus session settles. A session of `LONG_MIN` or more is long;
    /// `roll` is the save's seeded RNG. Returns the new blooms.
    pub fn bloom(&mut self, min: u32, roll: impl FnMut() -> u64) -> Vec<Bloom> {
        self.bloom_with(min, 1, 0, roll)
    }

    /// `bloom` at `boost` (an attuned focus, #449): the shimmer odds and the pity count both run that many times faster.
    /// A pot petted on bonus day `today` (#1250) runs its first roll that day at least at `ATTUNE_BOOST`, never stacked on `boost`.
    pub fn bloom_with(&mut self, min: u32, boost: u64, today: u64, mut roll: impl FnMut() -> u64) -> Vec<Bloom> {
        let long = min >= LONG_MIN;
        let mut out = vec![];
        self.grown.resize(self.pots.len().max(self.grown.len()), 0);
        for (pot, bud) in self.pots.iter().enumerate() {
            let Some(bud) = *bud else { continue };
            if self.blooms.iter().any(|b| b.pot == pot) {
                continue;
            }
            self.grown[pot] = (self.grown[pot] + min).min(BLOOM_MIN);
            if self.grown[pot] < BLOOM_MIN {
                continue;
            }
            let mut b = Bloom { pot, shimmer: false, new: false, seen: false };
            // crystals bloom too, but they aren't collectibles
            if let Bud::Plant(s) = bud {
                let loved = today != 0 && self.loved_day.get(pot) == Some(&today) && self.boosted_day.get(pot) != Some(&today);
                if loved {
                    self.boosted_day.resize(self.pots.len().max(self.boosted_day.len()), 0);
                    self.boosted_day[pot] = today; // spent: one boost a day
                }
                let boost = if loved { boost.max(crate::luck::ATTUNE_BOOST) } else { boost };
                b.shimmer = self.since_shimmer >= PITY || roll() % if long { LONG_ODDS } else { SHIMMER_ODDS } < boost;
                self.since_shimmer = if b.shimmer { 0 } else { self.since_shimmer + boost as u32 };
                b.new = !self.herbarium.contains(&s);
                if b.new {
                    self.herbarium.push(s);
                }
                if b.shimmer && !self.shimmers.contains(&s) {
                    self.shimmers.push(s);
                }
            }
            out.push(b);
        }
        self.blooms.extend(&out);
        out
    }

    /// Focused minutes `pot` still needs to bloom: None when it is empty or has bloomed.
    pub fn minutes_left(&self, pot: usize) -> Option<u32> {
        let bloomed = self.bloom_in(pot).is_some();
        self.pots.get(pot).copied().flatten().filter(|_| !bloomed).map(|_| BLOOM_MIN.saturating_sub(self.grown.get(pot).copied().unwrap_or(0)))
    }

    /// Whether `water` would work on `pot`: a growing plant (not a crystal) not yet watered this growth, with green mana to spend.
    pub fn can_water(&self, pot: usize) -> bool {
        self.minutes_left(pot).is_some() && matches!(self.pots[pot], Some(Bud::Plant(_))) && !self.watered.get(pot).copied().unwrap_or(false) && self.mana[GREEN as usize] >= WATER_COST
    }

    /// Pets `pot` on bonus day `today`: true the first time that day, false when it was already loved (no second boost).
    /// Only a growing plant can be loved: petting an empty plot, a crystal or a bloom boosts nothing (#1332).
    pub fn pet(&mut self, pot: usize, today: u64) -> bool {
        if !matches!(self.pots.get(pot), Some(Some(Bud::Plant(_)))) || self.minutes_left(pot).is_none() {
            return false;
        }
        self.loved_day.resize(self.pots.len().max(self.loved_day.len()), 0);
        std::mem::replace(&mut self.loved_day[pot], today) != today
    }

    /// Waters the plant in `pot` with green mana: `WATER_MIN` minutes of growth, once a growth. False (nothing
    /// spent) unless `can_water`.
    pub fn water(&mut self, pot: usize) -> bool {
        if !self.can_water(pot) {
            return false;
        }
        self.mana[GREEN as usize] -= WATER_COST;
        self.grown.resize(self.pots.len().max(self.grown.len()), 0);
        self.watered.resize(self.pots.len().max(self.watered.len()), false);
        self.grown[pot] = (self.grown[pot] + WATER_MIN).min(BLOOM_MIN - 1); // a watering never blooms it; focus does
        self.watered[pot] = true;
        true
    }

    /// The first pot whose bud has bloomed and waits to be picked.
    pub fn ready_pot(&self) -> Option<usize> {
        (0..self.pots.len()).find(|&i| self.pots[i].is_some() && self.bloom_in(i).is_some())
    }

    /// The bloom in `pot`, if it has bloomed.
    pub fn bloom_in(&self, pot: usize) -> Option<Bloom> {
        self.blooms.iter().copied().find(|b| b.pot == pot)
    }

    /// Collectibles found: species logged plus species with a shimmer logged.
    pub fn found(&self) -> usize {
        self.herbarium.len() + self.shimmers.len()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn collectibles_count_what_a_win_can_pay_today() {
        assert_eq!(super::collectibles(), 36); // no flower or carnivorous seed row yet (#1032)
    }

    use super::*;
    use crate::focus::{Preset, DEFAULT_PRESET, PRESETS};
    use crate::garden::{Crystal, Species};
    use crate::Save;

    const T0: u64 = 1_700_000_000;

    fn rng(seed: u64) -> impl FnMut() -> u64 {
        let mut r = crate::bonus::Rewards { rng: seed, ..Default::default() };
        move || r.next()
    }

    fn planted(pots: Vec<Option<Bud>>) -> Save {
        let mut s = Save::new();
        s.rewards.rng = 3;
        s.garden.pots = pots;
        s
    }

    fn run(save: &mut Save, p: Preset, start: u64, end: u64) {
        save.begin(start, p);
        save.focus.as_mut().unwrap().recalc(end, &mut save.bank, &[]);
    }

    #[test]
    fn buds_bloom_only_when_a_session_settles() {
        let mut save = planted(vec![Some(Bud::Plant(Species::Kale)), Some(Bud::Crystal(Crystal::Opal)), None]);
        // no session: a day passing, a launch, a settle call bloom nothing
        save.rewards.touch(T0 + 86_400);
        assert!(!save.settle(T0 + 2 * 86_400, 0));
        assert!(save.garden.blooms.is_empty());
        // mid-session: still nothing
        run(&mut save, DEFAULT_PRESET, T0, T0 + 10 * 60);
        assert!(!save.settle(T0 + 10 * 60, 0));
        assert!(save.garden.blooms.is_empty());
        // the focus finishes: both buds bloom, the kale is logged
        save.focus.as_mut().unwrap().recalc(T0 + 25 * 60, &mut save.bank, &[]);
        assert!(save.settle(T0 + 25 * 60, 0));
        assert_eq!(save.garden.blooms.iter().map(|b| b.pot).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(save.garden.herbarium, [Species::Kale]);
        // settling the same session again, even after a reload, blooms nothing new
        let mut back = Save::from_json(&save.to_json()).unwrap();
        back.garden.pots[2] = Some(Bud::Plant(Species::Corn));
        assert!(!back.settle(T0 + 40 * 60, 0));
        assert_eq!(back.garden.blooms.len(), 2);
        // the next session blooms the new bud, and only it
        run(&mut back, DEFAULT_PRESET, T0 + 3600, T0 + 3600 + 25 * 60);
        assert!(back.settle(T0 + 3600 + 25 * 60, 0));
        assert_eq!(back.garden.blooms.len(), 3);
    }

    #[test]
    fn a_session_stopped_before_a_focused_minute_blooms_nothing() {
        let mut save = planted(vec![Some(Bud::Plant(Species::Kale))]);
        save.begin(T0, DEFAULT_PRESET);
        save.focus.as_mut().unwrap().stop(T0 + 30);
        assert!(save.settle(T0 + 30, 0));
        assert!(save.garden.blooms.is_empty());
        // stopped after a few minutes: it has grown by them, and blooms once they add up to BLOOM_MIN
        run(&mut save, DEFAULT_PRESET, T0 + 100, T0 + 100 + 4 * 60);
        save.focus.as_mut().unwrap().stop(T0 + 100 + 4 * 60);
        assert!(save.settle(T0 + 100 + 4 * 60, 0));
        assert_eq!((save.garden.blooms.len(), save.garden.grown[0], save.garden.minutes_left(0)), (0, 4, Some(BLOOM_MIN - 4)));
        run(&mut save, DEFAULT_PRESET, T0 + 1000, T0 + 1000 + 21 * 60);
        save.focus.as_mut().unwrap().stop(T0 + 1000 + 21 * 60);
        assert!(save.settle(T0 + 1000 + 21 * 60, 0));
        assert_eq!((save.garden.blooms.len(), save.garden.minutes_left(0)), (1, None));
    }

    #[test]
    fn watering_spends_green_mana_once_a_growth_and_never_blooms() {
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)), Some(Bud::Crystal(Crystal::Opal)), None], ..Default::default() };
        assert!(!g.water(0), "no green mana");
        g.mana[GREEN as usize] = 2;
        assert!(!g.water(1) && !g.water(2), "a crystal and an empty plot take no water");
        assert!(g.water(0));
        assert_eq!((g.minutes_left(0), g.mana[GREEN as usize]), (Some(BLOOM_MIN - WATER_MIN), 2 - WATER_COST));
        assert!(!g.water(0), "once a growth");
        g.bloom(BLOOM_MIN - WATER_MIN, || 1);
        assert!(g.bloom_in(0).is_some());
        g.harvest(0);
        assert_eq!((g.pots[0], g.minutes_left(0)), (None, None));
        assert!(!g.water(0), "the harvested pot is empty, nothing to water");
    }

    #[test]
    fn the_next_sleeping_plot_wakes_at_the_pot_level() {
        assert_eq!(crate::xp::next_pot_level(1), Some(4));
        assert_eq!(crate::xp::next_pot_level(4), None);
    }

    #[test]
    fn a_session_spent_wandering_blooms_nothing() {
        let mut save = planted(vec![Some(Bud::Plant(Species::Kale))]);
        let end = T0 + 25 * 60;
        save.begin(T0, DEFAULT_PRESET);
        save.focus.as_mut().unwrap().recalc(end, &mut save.bank, &[(T0 * 1000, end * 1000)]);
        assert!(save.settle(end, 0));
        assert!(save.garden.blooms.is_empty());
    }

    /// Blooms `n` plants one at a time; returns which shimmered.
    fn shimmers(seed: u64, long: bool, n: usize) -> Vec<bool> {
        let (mut g, mut r) = (Garden { pots: vec![None], ..Default::default() }, rng(seed));
        (0..n)
            .map(|_| {
                g.pots[0] = Some(Bud::Plant(Species::Kale));
                let b = g.bloom(if long { LONG_MIN } else { BLOOM_MIN }, &mut r)[0];
                g.blooms.clear(); // stands in for harvest (#11)
                b.shimmer
            })
            .collect()
    }

    #[test]
    fn shimmer_rates_hold_over_many_seeds() {
        // with the pity at 40 misses the mean rate rises a little: 1/30 lands near 1/22.5, 1/10 near 1/10
        for (long, lo, hi) in [(false, 0.040, 0.049), (true, 0.095, 0.105)] {
            let hits: usize = (1..=200).map(|seed| shimmers(seed, long, 1000).iter().filter(|&&s| s).count()).sum();
            let rate = hits as f64 / 200_000.0;
            assert!((lo..hi).contains(&rate), "long {long}: {rate}");
        }
    }

    #[test]
    fn the_hidden_pity_never_lets_40_misses_pass() {
        for seed in 1..=300 {
            let mut gap = 0;
            for s in shimmers(seed, false, 500) {
                gap = if s { 0 } else { gap + 1 };
                assert!(gap <= PITY, "seed {seed}");
            }
        }
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale))], since_shimmer: PITY, ..Default::default() };
        assert!(g.bloom(BLOOM_MIN, || 1)[0].shimmer, "a roll that would miss still shimmers");
        assert_eq!(g.since_shimmer, 0);
    }

    #[test]
    fn a_loved_plot_rolls_boosted_once_a_day_and_old_saves_start_unloved() {
        let kale = || Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 2], ..Default::default() };
        let mut g = kale();
        assert!(g.pet(0, 7) && !g.pet(0, 7), "the second pet the same day is not a new love");
        let blooms = g.bloom_with(BLOOM_MIN, 1, 7, || 1);
        assert!(blooms[0].shimmer && !blooms[1].shimmer, "1 hits at the loved plot's doubled odds, and misses at the plain one");
        assert_eq!(g.harvest(0), Some(Bud::Plant(Species::Kale)));
        g.mana[crate::garden::GREEN as usize] = crate::garden::POUR;
        g.seeds.push(Species::Corn);
        assert_eq!(g.pour_at(0, Some(Species::Corn), crate::garden::GREEN, 0, 1), Some(Bud::Plant(Species::Corn)));
        assert_eq!(g.loved_day[0], 0, "the new seed's card starts unloved");
        assert!(g.pet(0, 7) && !g.pet(0, 7), "the new plant can be loved today");
        assert!(!g.bloom_with(BLOOM_MIN, 1, 7, || 1)[0].shimmer, "the second roll that day is not boosted, petted again or not");
        let mut g = kale();
        g.pet(0, 7);
        assert!(!g.bloom_with(BLOOM_MIN, 1, 8, || 1)[0].shimmer, "a day later the love is spent");
        let mut g = kale();
        g.pet(0, 7);
        g.bloom_with(BLOOM_MIN, 2, 7, || 5);
        assert_eq!(g.since_shimmer, 4, "loved and attuned do not stack: two misses at boost 2");
        assert!(serde_json::from_str::<Garden>("{}").unwrap().loved_day.is_empty());
        let mut g = Garden { pots: vec![None, Some(Bud::Plant(Species::Kale))], ..Default::default() };
        assert!(!g.pet(0, 7) && g.loved_day.iter().all(|&d| d == 0), "petting an empty plot is not a love");
        g.bloom(BLOOM_MIN, || 1);
        assert!(!g.pet(1, 7) && g.loved_day.iter().all(|&d| d == 0), "nor is petting a bloom");
    }

    #[test]
    fn a_mint_attuned_session_doubles_the_odds_and_the_pity_and_finds_a_bloom() {
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale))], ..Default::default() };
        assert!(g.bloom_with(BLOOM_MIN, 2, 0, || 1)[0].shimmer, "1 hits at boost 2, where it misses at boost 1");
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale))], ..Default::default() };
        assert!(!g.bloom_with(BLOOM_MIN, 2, 0, || 5)[0].shimmer);
        assert_eq!(g.since_shimmer, 2, "a miss counts twice toward the pity");
        // through the save: an attuned session that shimmers is a Bloom find
        let mut save = planted(vec![Some(Bud::Plant(Species::Kale))]);
        save.garden.since_shimmer = PITY;
        let end = T0 + 25 * 60;
        run(&mut save, DEFAULT_PRESET, T0, end);
        save.focus.as_mut().unwrap().attune = Some(GREEN);
        assert!(save.settle(end, 0));
        assert!(save.garden.blooms[0].shimmer);
        assert_eq!(save.focus.as_ref().unwrap().found, Some(crate::focus::Find::Bloom));
        // the same shimmer with no attunement finds nothing
        let mut save = planted(vec![Some(Bud::Plant(Species::Kale))]);
        save.garden.since_shimmer = PITY;
        run(&mut save, DEFAULT_PRESET, T0, end);
        assert!(save.settle(end, 0));
        assert!(save.garden.blooms[0].shimmer);
        assert_eq!(save.focus.as_ref().unwrap().found, None);
    }

    #[test]
    fn a_long_session_shimmers_more() {
        // one bloom per seed, settled through the save: 50 focused minutes is long, 25 is not
        let rate = |p: Preset| {
            let end = T0 + p.focus_min as u64 * 60;
            let hits = (1..=3000u64)
                .filter(|&seed| {
                    let mut save = planted(vec![Some(Bud::Plant(Species::Kale))]);
                    save.rewards.rng = seed;
                    run(&mut save, p, T0, end);
                    save.settle(end, 0);
                    save.garden.blooms[0].shimmer
                })
                .count();
            hits as f64 / 3000.0
        };
        let (long, short) = (rate(PRESETS[2]), rate(DEFAULT_PRESET));
        assert!((0.08..0.12).contains(&long), "{long}");
        assert!((0.02..0.047).contains(&short), "{short}");
    }

    #[test]
    fn the_herbarium_logs_only_first_blooms_and_marks_a_later_shimmer() {
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)), Some(Bud::Plant(Species::Kale))], ..Default::default() };
        let b = g.bloom(BLOOM_MIN, || 1); // both miss
        assert_eq!((b[0].new, b[1].new), (true, false));
        assert_eq!((g.herbarium.clone(), g.found()), (vec![Species::Kale], 1));
        g.blooms.clear();
        let b = g.bloom(BLOOM_MIN, || 0); // both shimmer: logged once
        assert!(b.iter().all(|b| b.shimmer && !b.new));
        assert_eq!((g.herbarium.clone(), g.shimmers.clone(), g.found()), (vec![Species::Kale], vec![Species::Kale], 2));
        assert_eq!(g.bloom_in(1).map(|b| b.shimmer), Some(true));
        // rarity comes with the species
        assert_eq!(g.herbarium[0].rarity(), crate::garden::Rarity::Common);
    }

    #[test]
    fn seeds_favour_species_the_herbarium_is_still_missing() {
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Tomato))], ..Default::default() };
        let before = (0..1000).filter(|&r| g.clone().win_purse(&crate::garden::Purse::default(), r, 99, true, false, false).0 == Species::Tomato).count();
        g.bloom(BLOOM_MIN, || 1);
        let after = (0..1000).filter(|&r| g.clone().win_purse(&crate::garden::Purse::default(), r, 99, true, false, false).0 == Species::Tomato).count();
        assert!(after * 2 < before, "{before} -> {after}");
    }

    #[test]
    fn old_saves_load_with_an_empty_herbarium() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"garden\":{\"pots\":[null],\"seeds\":[],\"mana\":[0,0,0,0,0,0],\"herbarium\":[\"kale\"]}}").unwrap();
        assert_eq!((s.garden.herbarium.clone(), s.garden.shimmers.len(), s.garden.blooms.len(), s.garden.since_shimmer), (vec![Species::Kale], 0, 0, 0));
    }
}
