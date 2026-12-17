//! The season's constellation path (#1380, part of #1256): seven stars lit by paid focus minutes alone, each with a
//! silver reward (free, tapped to take) and a gold one (the gold thread, bought). No starshine on either track: starshine
//! is purchase-only (#444). Assumptions: a season is a calendar quarter; a season's reached free rewards are simply
//! given when it ends; the gold thread is one purchase per season. A reward whose thing hasn't woken yet (#1131) pays
//! mint mana instead, decided when it is taken.
use crate::{barn::{Animal, Decor}, garden, satchel::CHARMS, shop, wake::{woken, Wake}, Save};
use serde::{Deserialize, Serialize};

pub const STARS: usize = 7;
/// Paid focus minutes (cumulative) at which each star lights.
pub const MINUTES: [u32; STARS] = [30, 60, 90, 150, 210, 300, 420];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reward {
    /// One more use of a satchel charm.
    Charm(usize),
    Record(usize),
    /// Dresses the hen's home.
    Decor(Decor),
    Outfit(u8),
    /// A gift parcel: one more use of each unlocked pre-level charm.
    Parcel,
    /// Mint mana: what a star pays while its planned reward sleeps (#1131). Green always has a job.
    Mana(u32),
}

use Reward::*;
pub const SILVER: [Reward; STARS] = [Charm(0), Record(10), Decor(Decor::Lantern), Charm(2), Parcel, Record(12), Charm(4)];
pub const GOLD: [Reward; STARS] = [Parcel, Decor(Decor::Bunting), Record(13), Outfit(1), Decor(Decor::Rug), Parcel, Outfit(2)];
/// Mint mana paid in place of a sleeping reward: one pour.
pub const MANA: u32 = garden::POUR;

impl Reward {
    pub fn name(self) -> String {
        match self {
            Charm(k) => crate::satchel::NAMES[k].to_string(),
            Record(_) => "a record".into(),
            Decor(d) => d.name().to_string(),
            Outfit(_) => "an outfit".into(),
            Parcel => "a gift parcel".into(),
            Mana(n) => format!("{n} {} {}", garden::name(garden::GREEN), garden::MANA),
        }
    }
}

/// The season a local day (`bonus::day`) falls in: calendar year x 4 + quarter.
pub fn season(day: u64) -> u32 {
    // civil date from days since 1970-01-01 (Hinnant), then the quarter
    let z = day as i64 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (month, year) = (if mp < 10 { mp + 3 } else { mp - 9 }, yoe + era * 400 + (mp >= 10) as i64);
    (year * 4 + (month - 1) / 3) as u32
}

/// The figure the season's stars draw.
pub fn figure(season: u32) -> &'static str {
    ["winter's hare", "spring's heron", "summer's moth", "autumn's fox"][(season % 4) as usize]
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Starlight {
    pub season: u32,
    /// Paid focus minutes this season.
    pub minutes: u32,
    /// Bit i: star i's silver / gold reward is hers.
    pub silver: u8,
    pub gold: u8,
    /// Bit i: that reward was paid as mint mana because its thing slept, so the got locket keeps showing mana.
    pub silver_mana: u8,
    pub gold_mana: u8,
    /// The gold thread is bought for this season.
    pub thread: bool,
}

impl Starlight {
    /// Never visited or lit: left out of the file, so a save that never saw the path keeps its layout.
    pub fn is_dark(&self) -> bool {
        *self == Self::default()
    }
    /// Stars lit so far.
    pub fn lit(&self) -> usize {
        MINUTES.iter().take_while(|&&m| self.minutes >= m).count()
    }
    /// Minutes to the next star; none once the last is lit.
    pub fn to_next(&self) -> Option<u32> {
        MINUTES.get(self.lit()).map(|m| m - self.minutes)
    }
    /// How far the line has filled, in stars (a fraction between the last lit star and the next; 0 before the first).
    pub fn tip(&self) -> f32 {
        let n = self.lit();
        let from = if n == 0 { 0 } else { MINUTES[n - 1] };
        n as f32 + MINUTES.get(n).map_or(0.0, |&m| (self.minutes - from) as f32 / (m - from) as f32)
    }
    /// Star `i`'s taken reward was paid as mint mana.
    pub fn paid_mana(&self, gold: bool, i: usize) -> bool {
        (if gold { self.gold_mana } else { self.silver_mana }) >> i & 1 == 1
    }
    pub fn got(&self, gold: bool, i: usize) -> bool {
        (if gold { self.gold } else { self.silver }) >> i & 1 == 1
    }
}

impl Save {
    /// What star `i`'s silver or gold pays now: its planned reward once this save has woken it, else mint mana (#1131).
    pub fn star_reward(&self, gold: bool, i: usize) -> Reward {
        let r = (if gold { GOLD } else { SILVER })[i];
        let open = match r {
            Charm(k) => self.satchel.unlocked[k],
            Parcel => CHARMS.iter().any(|&k| self.satchel.unlocked[k]),
            Record(_) => woken(self, Wake::Records),
            Outfit(_) => woken(self, Wake::Wardrobe),
            Decor(_) => self.built_barn().is_some_and(|b| b.here(Animal::Hen, self.progress.level())),
            Mana(_) => true,
        };
        if open { r } else { Mana(MANA) }
    }

    /// Opens the season of `day`: a finished one hands over what it reached (its silver, and gold if bought), then starts afresh.
    pub fn starlight_roll(&mut self, day: u64) {
        let now = season(day);
        if self.starlight.season == now {
            return;
        }
        if self.starlight != Starlight::default() {
            for i in 0..self.starlight.lit() {
                self.take_star(false, i);
                if self.starlight.thread {
                    self.take_star(true, i);
                }
            }
        }
        self.starlight = Starlight { season: now, ..Default::default() };
    }

    /// Paid focus minutes light the path; with the thread bought, each newly reached gold reward comes too.
    pub fn starlight_credit(&mut self, min: u32, day: u64) {
        self.starlight_roll(day);
        self.starlight.minutes += min;
        self.take_gold();
    }

    /// Takes star `i`'s silver reward if it is lit and not yet hers.
    pub fn claim_silver(&mut self, i: usize) -> Option<Reward> {
        self.take_star(false, i)
    }

    /// Buys the gold thread (the checkout has paid): every gold reward already reached is hers now, the rest as they come.
    pub fn light_gold(&mut self) {
        self.starlight.thread = true;
        self.take_gold();
    }

    fn take_gold(&mut self) {
        if self.starlight.thread {
            (0..self.starlight.lit()).for_each(|i| { self.take_star(true, i); });
        }
    }

    fn take_star(&mut self, gold: bool, i: usize) -> Option<Reward> {
        if i >= self.starlight.lit() || self.starlight.got(gold, i) {
            return None;
        }
        *(if gold { &mut self.starlight.gold } else { &mut self.starlight.silver }) |= 1 << i;
        let r = self.star_reward(gold, i);
        if r != (if gold { GOLD } else { SILVER })[i] {
            *(if gold { &mut self.starlight.gold_mana } else { &mut self.starlight.silver_mana }) |= 1 << i;
        }
        self.give(r);
        Some(r)
    }

    fn give(&mut self, r: Reward) {
        match r {
            Charm(k) => self.satchel.uses[k] += 1,
            Parcel => CHARMS.iter().filter(|&&k| self.satchel.unlocked[k]).for_each(|&k| self.satchel.uses[k] += 1),
            Decor(d) => self.barn.decor[Animal::Hen as usize][d as usize] = true,
            Mana(n) => self.garden.mana[garden::GREEN as usize] += n,
            Outfit(i) => {
                if !self.owns_outfit(i) {
                    self.shop.outfits.push(i);
                }
            }
            Record(t) => {
                if !self.owns_record(t) {
                    self.shop.records.push(t);
                    self.records.add(shop::place_of(t), t);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINTER: u64 = 20_800; // days since the epoch: late 2026

    /// A save with every star's planned reward awake: charms unlocked and the hen home.
    fn awake() -> Save {
        let mut s = Save::new();
        s.satchel.unlocked = [true; crate::satchel::ITEMS];
        s.progress.xp = crate::xp::xp_for(Animal::Hen.arrives());
        s.research.grant(crate::research::Study::BarnPlans);
        s
    }

    #[test]
    fn a_save_that_just_woke_the_cart_is_paid_only_woken_things() {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House, Wake::Cart];
        let before = s.clone();
        s.starlight_credit(1000, WINTER);
        s.light_gold();
        let paid: Vec<Reward> = (0..STARS).filter_map(|i| s.claim_silver(i)).collect();
        assert_eq!(paid, vec![Mana(MANA); STARS], "every silver pays mint mana while its thing sleeps");
        assert_eq!(s.garden.mana[garden::GREEN as usize], before.garden.mana[garden::GREEN as usize] + MANA * 2 * STARS as u32, "and every gold");
        assert_eq!((s.satchel.uses, s.barn.decor, s.shop.outfits.clone(), s.shop.records.clone()), (before.satchel.uses, before.barn.decor, before.shop.outfits, before.shop.records));
        assert!((0..STARS).all(|i| s.starlight.got(true, i) && s.starlight.got(false, i)));
    }

    #[test]
    fn a_parcel_fills_only_unlocked_charms() {
        let mut s = Save::new();
        s.satchel.unlocked[0] = true;
        s.starlight_credit(150, WINTER);
        assert_eq!(s.claim_silver(3), Some(Mana(MANA)), "star 4's bomb charm is still locked");
        s.starlight_credit(60, WINTER);
        assert_eq!(s.claim_silver(4), Some(Parcel));
        assert_eq!((s.satchel.uses[0], s.satchel.uses[2], s.satchel.uses[4]), (1, 0, 0));
    }
    #[test]
    fn minutes_light_the_stars_and_the_tip_runs_between_them() {
        let mut s = Save::new();
        s.starlight_credit(29, WINTER);
        assert_eq!((s.starlight.lit(), s.starlight.to_next()), (0, Some(1)));
        s.starlight_credit(2, WINTER); // 31
        assert_eq!((s.starlight.lit(), s.starlight.to_next()), (1, Some(29)));
        assert!((s.starlight.tip() - 1.033_333).abs() < 1e-4);
        s.starlight_credit(14, WINTER); // 45
        assert!((s.starlight.tip() - 1.5).abs() < 1e-6);
        s.starlight_credit(1000, WINTER);
        assert_eq!((s.starlight.lit(), s.starlight.to_next()), (STARS, None));
    }

    #[test]
    fn a_silver_reward_is_taken_once_and_never_before_its_star() {
        let mut s = awake();
        s.starlight_credit(40, WINTER);
        assert_eq!(s.claim_silver(1), None, "star 2 is dark");
        let uses = s.satchel.uses[0];
        assert_eq!(s.claim_silver(0), Some(Charm(0)));
        assert_eq!(s.satchel.uses[0], uses + 1);
        assert_eq!(s.claim_silver(0), None, "never twice");
        assert_eq!(s.starshine, 0, "no starshine on the path");
    }

    #[test]
    fn the_gold_thread_grants_what_is_reached_and_what_comes() {
        let mut s = awake();
        s.starlight_credit(65, WINTER);
        assert!(!s.starlight.got(true, 0));
        s.light_gold();
        assert!(s.starlight.got(true, 0) && s.starlight.got(true, 1) && !s.starlight.got(true, 2));
        assert!(s.barn.decor[Animal::Hen as usize][Decor::Bunting as usize]);
        s.starlight_credit(30, WINTER);
        assert!(s.starlight.got(true, 2), "the next gold comes as it is reached");
        assert!(s.owns_record(13));
    }

    #[test]
    fn a_season_ending_gives_its_reached_free_rewards() {
        let mut s = awake();
        s.starlight_credit(70, WINTER);
        let uses = s.satchel.uses[0];
        s.starlight_roll(WINTER + 91);
        assert_eq!((s.starlight.season, s.starlight.minutes), (season(WINTER + 91), 0));
        assert_eq!(s.satchel.uses[0], uses + 1, "star 1's silver was given");
        assert!(!s.starlight.thread);
    }

    #[test]
    fn a_rollover_with_the_thread_bought_hands_over_gold_once_and_a_taken_silver_is_not_repeated() {
        let mut s = awake();
        s.starlight_credit(70, WINTER);
        s.claim_silver(0);
        s.light_gold();
        let uses = s.satchel.uses[0];
        let parcels = (0..s.starlight.lit()).filter(|&i| SILVER[i] == Parcel).count() as u32;
        s.starlight_roll(WINTER + 91);
        assert_eq!(s.satchel.uses[0], uses + parcels, "silver 1 was taken before the roll, so only the untaken parcels are added");
        s.starlight_roll(WINTER + 91);
        assert_eq!(s.satchel.uses[0], uses + parcels, "the new season's roll again gives nothing");
    }

    #[test]
    fn a_mana_paid_star_remembers_it_after_the_thing_wakes() {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House, Wake::Cart];
        s.starlight_credit(1000, WINTER);
        s.claim_silver(0);
        assert!(s.starlight.paid_mana(false, 0) && !s.starlight.paid_mana(true, 0));
    }

    #[test]
    fn seasons_are_calendar_quarters_and_an_old_save_loads_empty() {
        assert_eq!(season(0), 1970 * 4); // 1 Jan 1970
        assert_eq!(season(19_723), 2024 * 4); // 1 Jan 2024
        assert_eq!(season(19_723 + 91), 2024 * 4 + 1); // 1 Apr 2024
        assert_eq!(Save::from_json(r#"{"version":1,"bank":{"moves":1}}"#).unwrap().starlight, Starlight::default());
    }
}
