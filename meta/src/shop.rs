//! The moth tailor (#913, part of #445): a traveling cart on the Map that sells the outfits and records that already
//! exist, for starshine (#444). Once open, his lanterns rotate every three nights, and every item comes back.
//! What she buys is kept in `Shop`; a save from before the shop owns everything it already had.
use crate::barn::{Animal, Decor};
use crate::{copy::Pronouns, garden::mix, records, Save};
use serde::{Deserialize, Serialize};

/// The outfits (the wardrobe's: star dress, overalls, prince coat) and the records he sells, in starshine.
pub const OUTFITS: usize = 3;
pub const OUTFIT_PRICE: u32 = 120;
pub const RECORD_PRICE: u32 = 60;
/// All available non-starter keepers rotate through the cart and can also be found after a win.
pub const RECORDS: [usize; 14] = [10, 12, 13, 8, 5, 11, 3, 19, 14, 15, 6, 16, 17, 23];
/// Records that cost starshine before the one-per-place starter library.
const OLD_CART: [usize; 6] = [12, 13, 19, 20, 8, 9];
/// The founder's outfit (#1379): sold nowhere but in its set, once. Art is the star dress's for now (placeholder, art session).
pub const FIRST_LIGHT: u8 = 6;

/// A set (#1379): an outfit, its record and a decor piece, sold together for pretend money. Each piece also sells alone
/// (starshine), except the founder's outfit.
pub struct Set {
    pub name: &'static str,
    pub outfit: u8,
    pub records: &'static [usize],
    pub decor: Decor,
    /// The founder's set: a one-time exclusive outfit.
    pub once: bool,
}
pub const SETS: [Set; 3] = [
    Set { name: "first light", outfit: FIRST_LIGHT, records: &[10, 5, 8], // home, board, focus: one of each type (Molly, #1379)
    decor: Decor::Lantern, once: true },
    Set { name: "rainy day", outfit: 1, records: &[6], decor: Decor::Paint, once: false },
    Set { name: "tea party", outfit: 2, records: &[14], decor: Decor::Bunting, once: false },
];

/// Lanterns on his cart at once.
pub const LANTERNS: usize = 4;

/// The charms room (#1382): three hooks a week, each a bundle of one satchel item, (count, price in starshine) per item.
/// Placeholder prices: the comet and star charms are the mock's, the rest 3 for 60.
pub const HOOKS: usize = 3;
pub const BUNDLES: [(u32, u32); crate::satchel::ITEMS] = [(2, 40), (3, 60), (3, 60), (3, 60), (3, 50), (3, 60), (3, 60)];

/// Which week (Monday to Sunday) holds this local day; day 0 was a Thursday.
pub fn week_no(day: u64) -> u64 {
    (day + 3) / 7
}

/// The satchel items on this week's hooks: up to three in a row of the unlocked ones, each week starting three along.
/// Locked charms are never sold (#1131), so an early save gets fewer hooks, or none.
pub fn week_stock(week: u64, unlocked: &[bool; crate::satchel::ITEMS]) -> Vec<usize> {
    let open: Vec<usize> = (0..crate::satchel::ITEMS).filter(|&k| unlocked[k]).collect();
    (0..HOOKS.min(open.len())).map(|i| open[(week as usize * HOOKS + i) % open.len()]).collect()
}

/// Which three-night stock rotation contains this local day.
pub fn visit_no(day: u64) -> u64 {
    day / 3
}

/// Legacy players retain the shop. New-player doors wait for the jars and the Kitchen wake (#1378, #1441).
pub fn cart_open(save: &Save) -> bool {
    !save.ladder || crate::wake::woken(save, crate::wake::Wake::Cart)
}

/// Why a cart tab sleeps (#1601): its room isn't learned yet, so she has nowhere to use what it sells. None when it sells.
/// Tabs are outfits, records, decor, sets (a set bundles all three, so it waits for all three studies). Legacy saves keep every tab.
pub fn tab_sleeps(save: &Save, tab: usize) -> Option<&'static str> {
    use crate::research::Study::{BarnPlans, PatternBook, RecordRoom};
    let (study, line) = match tab {
        0 => (PatternBook, "once we've found the wardrobe ✨"),
        1 => (RecordRoom, "once we've found the record room ✨"),
        2 => (BarnPlans, "once we've found the barn plans ✨"),
        3 => return (save.ladder && ![PatternBook, RecordRoom, BarnPlans].iter().all(|&st| save.research.learned(st)))
            .then_some("once we've found all three rooms ✨"),
        _ => return None,
    };
    (save.ladder && !save.research.learned(study)).then_some(line)
}

/// The outfits on his lanterns this visit: all three he has, each visit starting one along.
pub fn outfit_stock(visit_no: u64) -> [usize; OUTFITS] {
    std::array::from_fn(|i| (i + (visit_no % OUTFITS as u64) as usize) % OUTFITS)
}

/// The records on his lanterns this visit: four at a time, advancing each visit.
pub fn record_stock(visit_no: u64) -> [usize; LANTERNS] {
    std::array::from_fn(|i| RECORDS[(i + LANTERNS * (visit_no % RECORDS.len() as u64) as usize) % RECORDS.len()])
}

/// The outfit her title wears until the wardrobe changes it (she/her star dress, he/him prince coat, else overalls).
pub fn title_outfit(p: &Pronouns) -> u8 {
    if *p == Pronouns::she_her() { 0 } else if *p == Pronouns::he_him() { 2 } else { 1 }
}

/// Which place's stack a record plays in (`records::PLACES` order).
pub fn place_of(track: usize) -> usize {
    [&records::HOME_SLOTS[..], &records::BOARD_SLOTS, &records::FOCUS_SLOTS].iter().position(|s| s.contains(&track)).unwrap_or(0)
}

/// What she has bought from him.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Shop {
    /// True only for a save made after the shop: it starts with its title's outfit and without his records. A save from
    /// before (the flag absent) owns every outfit and record it could use, so it never loses one.
    pub fresh: bool,
    /// New players start with one recording per place. Older players keep their previously free library.
    #[serde(default)]
    pub starter_library: bool,
    pub outfits: Vec<u8>,
    pub records: Vec<usize>,
    /// Wishes made since the last outfit or better: the well's hidden pity (#1381, #453).
    #[serde(default)]
    pub dry: u32,
    /// The charms room: the week number and which satchel items (bit `1 << item`) were bought in it. An older week's bits
    /// mean nothing. Keyed by item, since a mid-week unlock re-slots the hooks.
    #[serde(default)]
    pub hooks: (u64, u8),
    /// Sets bought (#1379), by `SETS` index: each only once.
    #[serde(default)]
    pub sets: Vec<u8>,
}

impl Shop {
    /// Nothing bought: left out of the file, so a save that never shopped keeps its old layout.
    pub fn is_empty(&self) -> bool {
        !self.fresh && !self.bought() && self.hooks == (0, 0) && self.dry == 0 && self.sets.is_empty()
    }

    /// Has bought anything.
    pub fn bought(&self) -> bool {
        !self.outfits.is_empty() || !self.records.is_empty()
    }
}

/// The wishing well (#1381, part of #1256): what a wish can be, the odds shown before every wish (percent, summing to 100),
/// its price, what a duplicate melts back into, and the pity (an outfit or better is certain after this many dry wishes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Record,
    Decor,
    Outfit,
    Rarest,
}
pub const ODDS: [(Tier, u32); 4] = [(Tier::Record, 70), (Tier::Decor, 22), (Tier::Outfit, 7), (Tier::Rarest, 1)];
pub const WISH_PRICE: u32 = 100;
pub const MELT: u32 = 50;
pub const PITY: u32 = 20;

/// The thing a wish holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prize {
    Record(usize),
    Decor(Animal, Decor),
    Outfit(u8),
}

/// A wish's outcome: its tier, its prize, and whether she already had it (so it melted into `MELT` starshine).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wished {
    pub tier: Tier,
    pub prize: Prize,
    pub melted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    /// Not enough starshine; the gap.
    Short(u32),
    Owned,
    /// Not on his cart at all.
    NotSold,
}

impl Save {
    /// Hers to wear: her starter (kept at first meet) or bought; an old save owns all three.
    pub fn owns_outfit(&self, i: u8) -> bool {
        (!self.shop.fresh && i != FIRST_LIGHT) || self.shop.outfits.contains(&i)
    }

    /// Hers to play: not one of his, or bought; an old save owns them all.
    pub fn owns_record(&self, track: usize) -> bool {
        records::playable_record(track) && (records::STARTERS.contains(&track)
            || self.shop.records.contains(&track) || self.records.found.contains(&track)
            || !self.shop.fresh || (!self.shop.starter_library && !OLD_CART.contains(&track)))
    }

    /// A 1-in-32 win reward, uniformly selected from the remaining eligible recordings.
    pub(crate) fn find_record(&mut self, roll: u64) {
        if !roll.is_multiple_of(32) { return; }
        let missing: Vec<_> = RECORDS.into_iter().filter(|&track| !self.owns_record(track)).collect();
        if !missing.is_empty() {
            let track = missing[((roll / 32) % missing.len() as u64) as usize];
            self.records.found.push(track);
            self.records.add(place_of(track), track);
        }
    }

    /// Buys outfit `i` with starshine; the wardrobe has it from now on.
    pub fn buy_outfit(&mut self, i: u8) -> Result<(), Lack> {
        if i as usize >= OUTFITS {
            return Err(Lack::NotSold);
        }
        if self.owns_outfit(i) {
            return Err(Lack::Owned);
        }
        self.pay(OUTFIT_PRICE)?;
        self.shop.outfits.push(i);
        Ok(())
    }

    /// Buys record `track` with starshine; it joins the end of its place's stack and replaces nothing.
    pub fn buy_record(&mut self, track: usize) -> Result<(), Lack> {
        if !RECORDS.contains(&track) {
            return Err(Lack::NotSold);
        }
        if self.owns_record(track) {
            return Err(Lack::Owned);
        }
        self.pay(RECORD_PRICE)?;
        self.shop.records.push(track);
        self.records.add(place_of(track), track);
        Ok(())
    }

    /// Grants set `i`'s three pieces (the caller took the pretend payment): the outfit, the record in its stack, and the
    /// decor in every stall. A set is bought once.
    pub fn buy_set(&mut self, i: usize) -> Result<(), Lack> {
        let s = SETS.get(i).ok_or(Lack::NotSold)?;
        if self.shop.sets.contains(&(i as u8)) {
            return Err(Lack::Owned);
        }
        if !self.owns_outfit(s.outfit) {
            self.shop.outfits.push(s.outfit);
        }
        for &r in s.records.iter().filter(|&&r| !self.owns_record(r)).collect::<Vec<_>>() {
            self.shop.records.push(r);
            self.records.add(place_of(r), r);
        }
        self.barn.decor.iter_mut().for_each(|d| d[s.decor as usize] = true);
        self.shop.sets.push(i as u8);
        Ok(())
    }

    /// `ODDS` as they really are: with no animal living in the barn (#1131) a decor wish pays a record, so its weight
    /// folds into Record's. Shown before every wish, so it must be the true rate.
    pub fn well_odds(&self) -> [(Tier, u32); 4] {
        let mut odds = ODDS;
        if self.built_barn().is_none_or(|b| b.living(self.progress.level()).next().is_none()) {
            odds[0].1 += odds[1].1;
            odds[1].1 = 0;
        }
        odds
    }

    /// A wish on the save's own RNG.
    pub fn make_wish(&mut self) -> Result<Wished, Lack> {
        let roll = self.rewards.next();
        self.well_wish(roll)
    }

    /// One wish for `WISH_PRICE` starshine, drawn from `roll`. Cosmetics only: a prize she already owns melts back into
    /// `MELT` starshine. The tier is `ODDS`, except that the `PITY`th wish since an outfit is an outfit or better.
    /// Outfits and her rarest share the outfit catalogue until there is a rarer one to hold.
    pub fn well_wish(&mut self, roll: u64) -> Result<Wished, Lack> {
        self.pay(WISH_PRICE)?;
        let (r, pick) = (mix(roll) % 100, mix(roll ^ 0x5749_5348) as usize);
        let tier = if self.shop.dry + 1 >= PITY {
            if r % 8 == 0 { Tier::Rarest } else { Tier::Outfit }
        } else {
            let mut left = r as u32;
            self.well_odds().iter().find(|o| left < o.1 || { left -= o.1; false }).map_or(Tier::Record, |o| o.0)
        };
        // decor only for an animal living in the barn (#1131); with none, the wish pays a record
        let living: Vec<Animal> = self.built_barn().map_or(vec![], |b| b.living(self.progress.level()).collect());
        let tier = if tier == Tier::Decor && living.is_empty() { Tier::Record } else { tier };
        let prize = match tier {
            Tier::Record => Prize::Record(RECORDS[pick % RECORDS.len()]),
            Tier::Decor => Prize::Decor(living[pick / 4 % living.len()], Decor::ALL[pick % 4]),
            Tier::Outfit | Tier::Rarest => Prize::Outfit((pick % OUTFITS) as u8),
        };
        let melted = match prize {
            Prize::Record(t) => self.owns_record(t),
            Prize::Decor(a, d) => self.barn.decor[a as usize][d as usize],
            Prize::Outfit(i) => self.owns_outfit(i),
        };
        if melted {
            self.credit_starshine(MELT);
        } else {
            match prize {
                Prize::Record(t) => {
                    self.shop.records.push(t);
                    self.records.add(place_of(t), t);
                }
                Prize::Decor(a, d) => self.barn.decor[a as usize][d as usize] = true,
                Prize::Outfit(i) => self.shop.outfits.push(i),
            }
        }
        self.shop.dry = if matches!(tier, Tier::Outfit | Tier::Rarest) { 0 } else { self.shop.dry + 1 };
        Ok(Wished { tier, prize, melted })
    }

    /// Whether hook `hook` of the week holding `day` is bought: it stays empty until Monday. A clock set back to an
    /// earlier week than the last purchase counts as bought, so the weekly cap cannot be dodged. Once three are bought
    /// every hook reads bought, even one a newly unlocked charm moved onto.
    pub fn hook_bought(&self, day: u64, hook: usize) -> bool {
        let week = week_no(day);
        week < self.shop.hooks.0
            || self.hook_bits(day).count_ones() as usize >= HOOKS
            || week_stock(week, &self.satchel.unlocked).get(hook).is_some_and(|&item| self.hook_bits(day) >> item & 1 == 1)
    }

    /// The items bought this week.
    fn hook_bits(&self, day: u64) -> u8 {
        if self.shop.hooks.0 == week_no(day) { self.shop.hooks.1 } else { 0 }
    }

    /// Buys hook `hook`'s bundle with starshine and adds its charms to the satchel; gives the item bought.
    pub fn buy_hook(&mut self, day: u64, hook: usize) -> Result<usize, Lack> {
        let Some(&item) = week_stock(week_no(day), &self.satchel.unlocked).get(hook) else {
            return Err(Lack::NotSold);
        };
        let bits = self.hook_bits(day);
        if self.hook_bought(day, hook) {
            return Err(Lack::Owned);
        }
        let (count, price) = BUNDLES[item];
        self.pay(price)?;
        self.shop.hooks = (week_no(day), bits | 1 << item);
        self.satchel.uses[item] += count;
        Ok(item)
    }

    fn pay(&mut self, price: u32) -> Result<(), Lack> {
        let short = price.saturating_sub(self.starshine);
        if self.spend_starshine(price) { Ok(()) } else { Err(Lack::Short(short)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_well_odds_sum_to_a_hundred_and_the_tiers_follow_them() {
        assert_eq!(ODDS.iter().map(|o| o.1).sum::<u32>(), 100);
        let mut save = Save::new();
        save.barn.stages[Animal::Bees as usize] = crate::barn::Stage::Home;
        save.research.grant(crate::research::Study::BarnPlans);
        save.credit_starshine(WISH_PRICE * 1000);
        let mut seen = [0u32; 4];
        for roll in 0..1000 {
            save.shop.dry = 0; // no pity, so the raw table shows
            let t = save.well_wish(roll).unwrap().tier;
            seen[ODDS.iter().position(|o| o.0 == t).unwrap()] += 1;
        }
        assert!(seen[0] > 600 && seen[0] < 800 && seen[1] > 150 && seen[1] < 300, "{seen:?}");
    }

    #[test]
    fn decor_goes_only_to_living_animals_and_none_living_pays_a_record() {
        let mut save = Save::new();
        assert_eq!(save.barn.living(save.progress.level()).count(), 0, "a new save's barn is empty");
        save.credit_starshine(WISH_PRICE * 400);
        for roll in 0..200 {
            assert!(!matches!(save.well_wish(roll).unwrap().prize, Prize::Decor(..)));
        }
        save.barn.stages[Animal::Bees as usize] = crate::barn::Stage::Home;
        assert!(!matches!(save.well_wish(199).unwrap().prize, Prize::Decor(..)), "an unbuilt Barn houses no one");
        save.research.grant(crate::research::Study::BarnPlans);
        let won = (200..400).find_map(|roll| match save.well_wish(roll).unwrap() {
            Wished { prize: Prize::Decor(a, d), melted: false, .. } => Some((a, d)),
            _ => None,
        });
        let (a, d) = won.expect("some wish wins decor");
        assert!(a == Animal::Bees && save.barn.decor[a as usize][d as usize]);
    }

    #[test]
    fn a_wish_you_own_melts_back_and_a_short_wish_costs_nothing() {
        let mut save = Save::new();
        assert_eq!(save.well_wish(1), Err(Lack::Short(WISH_PRICE)));
        save.credit_starshine(WISH_PRICE * 2);
        let first = save.well_wish(7).unwrap();
        let before = save.starshine;
        let again = save.well_wish(7).unwrap();
        assert_eq!((again.prize, again.melted, save.starshine), (first.prize, true, before - WISH_PRICE + MELT));
    }

    #[test]
    fn the_twentieth_dry_wish_is_an_outfit_or_better() {
        let mut save = Save::new();
        save.credit_starshine(WISH_PRICE);
        save.shop.dry = PITY - 1;
        let w = save.well_wish(0).unwrap();
        assert!(matches!(w.tier, Tier::Outfit | Tier::Rarest) && save.shop.dry == 0);
    }

    #[test]
    fn the_shown_odds_are_the_real_ones_and_decor_folds_into_record_with_no_barn_animal() {
        let mut save = Save::new();
        assert_eq!(save.well_odds().map(|o| o.1), [92, 0, 7, 1]);
        save.barn.stages[Animal::Bees as usize] = crate::barn::Stage::Home;
        assert_eq!(save.well_odds().map(|o| o.1), [92, 0, 7, 1], "an unbuilt Barn houses no one");
        save.research.grant(crate::research::Study::BarnPlans);
        assert_eq!(save.well_odds(), ODDS);
    }

    #[test]
    fn a_record_or_decor_wish_adds_to_the_dry_count_and_a_natural_outfit_resets_it() {
        let mut save = Save::new();
        save.credit_starshine(WISH_PRICE * 1000);
        let mut seen = [false; 2]; // [a record wish (decor downgraded, the barn is empty), an outfit]
        for roll in 0..300 {
            save.shop.dry = 3; // well short of pity, so the tier is the natural roll
            let tier = save.well_wish(roll).unwrap().tier;
            let outfit = matches!(tier, Tier::Outfit | Tier::Rarest);
            assert_eq!(save.shop.dry, if outfit { 0 } else { 4 }, "roll {roll}: {tier:?}");
            seen[outfit as usize] = true;
        }
        assert_eq!(seen, [true, true]);
        save.barn.stages[Animal::Bees as usize] = crate::barn::Stage::Home;
        save.research.grant(crate::research::Study::BarnPlans);
        let decor = (300..2000).any(|r| {
            save.shop.dry = 3;
            let w = save.well_wish(r).unwrap();
            w.tier == Tier::Decor && save.shop.dry == 4
        });
        assert!(decor, "a real decor wish also adds one");
    }

    #[test]
    fn the_cart_wakes_at_the_first_paid_focus_and_its_tabs_wait_for_their_studies() {
        use crate::{research::Study, wake::{due, Wake}};
        let mut s = Save::fresh();
        assert!(!cart_open(&s) && !due(&s, Wake::Cart, 5), "no cart, so no starshine price, before the first focus");
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House];
        assert!(!due(&s, Wake::Cart, 5), "the House alone no longer wakes it");
        s.progress.xp = 1; // settle grants xp for paid minutes
        assert!(due(&s, Wake::Cart, 5));
        assert_eq!([0, 1, 2, 3].map(|t| tab_sleeps(&s, t).is_some()), [true, true, true, true]);
        s.research.grant(Study::PatternBook);
        s.research.grant(Study::RecordRoom);
        assert_eq!([0, 1, 2, 3].map(|t| tab_sleeps(&s, t).is_some()), [false, false, true, true], "sets wait for every study");
        s.research.grant(Study::BarnPlans);
        assert_eq!([0, 1, 2, 3].map(|t| tab_sleeps(&s, t)), [None; 4]);
        assert_eq!(tab_sleeps(&Save::new(), 0), None, "a legacy save keeps every tab");
    }

    #[test]
    fn the_cart_comes_out_on_the_visit_after_the_moon_and_garden_have_spaced_out() {
        use crate::wake::{take, Moment, Wake};
        let mut s = Save::fresh();
        s.rewards.sessions = 1;
        s.progress.xp = 1;
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Moon));
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Garden));
        assert_eq!(take(&mut s, Moment::Main, 5), None, "due, but not spaced out from the Garden");
        s.rewards.sessions += 1; // the next focus spell spaces it
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Cart));
        assert!(cart_open(&s));
    }

    #[test]
    fn the_cart_stays_open_and_stock_rotates_every_three_nights() {
        assert!(cart_open(&Save::new()));
        assert!(!cart_open(&Save::fresh()));
        assert_eq!([0, 1, 2, 3, 4, 5, 6].map(visit_no), [0, 0, 0, 1, 1, 1, 2]);
        assert_ne!(record_stock(0), record_stock(1), "the records change each visit");
        assert_ne!(outfit_stock(0), outfit_stock(1));
        let mut seen: Vec<usize> = (0..RECORDS.len() as u64).flat_map(record_stock).collect();
        seen.sort_unstable();
        seen.dedup();
        let mut all = RECORDS.to_vec();
        all.sort_unstable();
        assert_eq!(seen, all, "every record comes back");
        assert_eq!(record_stock(0), record_stock(RECORDS.len() as u64));
    }

    #[test]
    fn new_and_legacy_record_libraries_keep_their_entitlements() {
        use records::{BOARD_8, FOCUS, HOME, LEVELS, RETIRED};
        let mut fresh = Save::new();
        assert_eq!(fresh.records.stacks, [vec![0], vec![1], vec![2]]);
        assert!(RECORDS.iter().all(|&r| !fresh.owns_record(r)));
        for track in RETIRED.into_iter().chain([BOARD_8]) {
            assert!(!fresh.owns_record(track));
            assert_eq!(fresh.buy_record(track), Err(Lack::NotSold));
        }

        // A save from before the changed cart, including two purchases and a hand-picked levels stack.
        let json = r#"{"version":1,"bank":{"moves":1},"shop":{"fresh":true,"outfits":[],"records":[9,20]},"records":{"stacks":[[],[7,5,20,18,19,21],[9,4,999]]}}"#;
        let mut old = Save::from_json(json).unwrap();
        assert!(old.owns_record(10), "the previously free choir stays owned even off every stack");
        assert!(old.owns_record(BOARD_8));
        assert_eq!(old.records.stack(LEVELS).as_ref(), [5, 20, 19]);
        assert_eq!(old.records.stack(FOCUS).as_ref(), [2]);
        assert_eq!(old.records.stack(HOME), fresh.records.stack(HOME));
        for track in RETIRED {
            assert!(!old.owns_record(track));
            old.records.add(LEVELS, track);
        }
        assert_eq!(old.records.stack(LEVELS).as_ref(), [5, 20, 19]);
        assert_eq!(Save::from_json(&old.to_json()).unwrap().shop.records, [9, 20], "purchase history survives");
    }

    #[test]
    fn a_rare_win_finds_an_unowned_record_and_keeps_it_after_removal() {
        let mut s = Save::new();
        let purse = crate::garden::Purse::default();
        let win = |s: &mut Save, roll: u64| s.level_won(0, &purse, roll, 0, false);
        let miss = (0..100).find(|&r| !crate::drop_roll(r).is_multiple_of(32)).unwrap();
        let hit = (0..1000).find(|&r| crate::drop_roll(r).is_multiple_of(32)).unwrap();
        win(&mut s, miss);
        assert!(s.records.found.is_empty());
        s.credit_starshine(RECORD_PRICE);
        s.buy_record(RECORDS[0]).unwrap();
        for _ in 1..RECORDS.len() { win(&mut s, hit); }
        assert_eq!(s.records.found.len(), RECORDS.len() - 1);
        assert!(RECORDS.iter().all(|&slot| s.owns_record(slot) && s.records.stack(place_of(slot)).contains(&slot)));
        win(&mut s, hit);
        assert_eq!(s.records.found.len(), RECORDS.len() - 1, "no duplicate or exhausted-pool reward");
        let found = s.records.found[0];
        let place = place_of(found);
        let at = s.records.stack(place).iter().position(|&r| r == found).unwrap();
        assert!(s.records.remove(place, at));
        assert!(Save::from_json(&s.to_json()).unwrap().owns_record(found));
        assert_eq!(s.shop.records, [RECORDS[0]], "only a purchase creates a receipt");
    }

    #[test]
    fn buying_an_outfit_spends_starshine_and_hers_it_stays() {
        let mut s = Save::new();
        s.meet(Default::default()); // she/her: the star dress is hers; overalls are for sale
        assert!(s.owns_outfit(0) && !s.owns_outfit(1));
        assert_eq!(s.buy_outfit(1), Err(Lack::Short(OUTFIT_PRICE)), "no starshine");
        s.credit_starshine(OUTFIT_PRICE + 5);
        assert_eq!(s.buy_outfit(0), Err(Lack::Owned));
        assert_eq!(s.buy_outfit(1), Ok(()));
        assert_eq!((s.starshine, s.owns_outfit(1)), (5, true));
        assert_eq!(s.buy_outfit(1), Err(Lack::Owned), "never twice");
        assert_eq!(s.buy_outfit(2), Err(Lack::Short(OUTFIT_PRICE - 5)));
        assert_eq!(s.starshine, 5, "a short buy spends nothing");
        assert_eq!(s.buy_outfit(9), Err(Lack::NotSold));
    }

    #[test]
    fn an_old_save_owns_all_three_outfits_after_load_even_wearing_one() {
        let mut s = Save::new();
        s.bumbleina = Some(crate::copy::Bumbleina { worn: Some(0), ..Default::default() });
        let mut json: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        json.as_object_mut().unwrap().remove("shop"); // a file from before the shop
        let old: Save = serde_json::from_value(json).unwrap();
        assert!((0..3).all(|i| old.owns_outfit(i)), "nothing it could wear is lost");
        assert!(RECORDS.iter().all(|&t| old.owns_record(t)));
        assert!(!Save::new().owns_outfit(1), "only a new save starts with its title's outfit");
    }

    #[test]
    fn a_new_save_owns_only_its_first_pick_whatever_her_title_becomes() {
        let mut s = Save::new();
        assert!((0..3).all(|i| !s.owns_outfit(i)), "nothing before she is met");
        s.meet(crate::copy::Bumbleina { worn: Some(1), ..Default::default() });
        assert_eq!((s.owns_outfit(0), s.owns_outfit(1), s.owns_outfit(2)), (false, true, false));
        s.meet(crate::copy::Bumbleina { worn: Some(2), pronouns: Pronouns::he_him(), ..Default::default() });
        assert_eq!((s.owns_outfit(1), s.owns_outfit(2)), (true, false), "a later meet grants nothing and keeps the first");
        let mut t = Save::new();
        t.meet(Default::default()); // she/her, nothing worn: the star dress
        assert_eq!(t.bumbleina.as_ref().and_then(|b| b.worn), Some(0), "the first meet puts the starter on her");
        t.meet(crate::copy::Bumbleina { pronouns: Pronouns::he_him(), ..Default::default() });
        assert_eq!((t.owns_outfit(0), t.owns_outfit(2)), (true, false), "a new title keeps the starter, adds no coat");
        assert_eq!(t.bumbleina.as_ref().and_then(|b| b.worn), Some(0), "and she still wears it, not the coat");
    }

    #[test]
    fn a_set_grants_all_three_once_and_the_founders_outfit_is_sold_nowhere_else() {
        let mut s = Save::new();
        s.credit_starshine(1000);
        assert_eq!(s.buy_outfit(FIRST_LIGHT), Err(Lack::NotSold));
        assert!(!Save { shop: Shop { fresh: false, ..Default::default() }, ..Save::new() }.owns_outfit(FIRST_LIGHT), "not even an old save");
        for (i, set) in SETS.iter().enumerate() {
            assert!(set.records.iter().all(|&r| !s.owns_record(r)));
            assert_eq!(s.buy_set(i), Ok(()));
            assert!(s.owns_outfit(set.outfit) && set.records.iter().all(|&r| s.owns_record(r)));
            assert!(s.barn.decor.iter().all(|d| d[set.decor as usize]));
            assert_eq!(s.buy_set(i), Err(Lack::Owned), "{} only once", set.name);
        }
        let mut places: Vec<_> = SETS[0].records.iter().map(|&r| place_of(r)).collect();
        places.sort();
        assert_eq!(places, [0, 1, 2], "the founder's set has a home, a board and a focus record");
        assert_eq!(s.starshine, 1000, "a set costs no starshine");
        assert_eq!(s.buy_set(SETS.len()), Err(Lack::NotSold));
    }

    #[test]
    fn a_bought_set_survives_a_save_round_trip() {
        let mut s = Save::new();
        s.buy_set(0).unwrap();
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.shop.sets, [0]);
        let mut back = back;
        assert_eq!(back.buy_set(0), Err(Lack::Owned), "a reload does not re-sell the founder set");
    }

    #[test]
    fn every_piece_but_the_founders_outfit_sells_alone() {
        for set in SETS.iter().filter(|s| !s.once) {
            let mut s = Save::new();
            s.credit_starshine(OUTFIT_PRICE + RECORD_PRICE * 3);
            assert!(s.buy_outfit(set.outfit).is_ok() && set.records.iter().all(|&r| s.buy_record(r).is_ok()));
        }
        for set in &SETS {
            assert!(set.records.iter().all(|r| RECORDS.contains(r)));
        }
        assert!(SETS.iter().filter(|s| s.once).all(|s| s.outfit as usize >= OUTFITS));
    }

    #[test]
    fn a_bought_record_joins_its_stack_and_replaces_nothing() {
        let mut s = Save::new();
        let (track, place) = (RECORDS[0], place_of(RECORDS[0]));
        assert!(!s.owns_record(track), "a new save starts without his records");
        let before = s.records.stack(place).to_vec();
        assert_eq!(s.buy_record(track), Err(Lack::Short(RECORD_PRICE)));
        s.credit_starshine(RECORD_PRICE);
        assert_eq!(s.buy_record(track), Ok(()));
        assert_eq!(s.starshine, 0);
        assert!(s.owns_record(track));
        assert_eq!(s.records.stack(place).to_vec(), [before, vec![track]].concat(), "at the end of the stack, the others kept");
        assert_eq!(s.buy_record(track), Err(Lack::Owned));
        assert_eq!(s.buy_record(0), Err(Lack::NotSold), "only his records are sold");
        let old = Save { shop: Shop::default(), ..Save::new() };
        assert!(RECORDS.iter().all(|&t| old.owns_record(t)), "an old save already has them all");
    }

    #[test]
    fn the_weeks_three_charms_are_stable_a_bought_hook_sleeps_till_monday_and_buying_fills_the_satchel() {
        // days 4..=10 are the week of Monday 1970-01-05
        assert_eq!([3, 4, 10, 11].map(week_no), [0, 1, 1, 2]);
        let all = [true; crate::satchel::ITEMS];
        assert_eq!(week_stock(week_no(4), &all), week_stock(week_no(10), &all));
        assert_ne!(week_stock(1, &all), week_stock(2, &all));
        assert!(week_stock(1, &all).iter().all(|&k| week_stock(1, &all).iter().filter(|&&j| j == k).count() == 1));
        let mut s = Save::new();
        s.satchel.unlocked = all;
        assert_eq!(s.buy_hook(5, 0), Err(Lack::Short(BUNDLES[week_stock(1, &all)[0]].1)));
        s.credit_starshine(500);
        let item = week_stock(1, &all)[0];
        assert_eq!(s.buy_hook(5, 0), Ok(item));
        assert_eq!((s.starshine, s.satchel.uses[item]), (500 - BUNDLES[item].1, BUNDLES[item].0));
        assert!(s.hook_bought(10, 0) && !s.hook_bought(10, 1));
        assert_eq!(s.buy_hook(10, 0), Err(Lack::Owned));
        assert!(!s.hook_bought(11, 0), "Monday refills it");
        assert!(s.buy_hook(11, 0).is_ok());
        assert_eq!(Save::from_json(&s.to_json()).unwrap().shop.hooks, (2, 1 << week_stock(2, &all)[0]));
    }

    #[test]
    fn a_charm_unlocking_mid_week_does_not_reopen_a_bought_hook_or_let_the_cap_slip() {
        let mut s = Save::new();
        s.credit_starshine(1000);
        s.satchel.unlocked[0] = true;
        assert_eq!(week_stock(1, &s.satchel.unlocked), [0]);
        assert_eq!(s.buy_hook(5, 0), Ok(0));
        s.satchel.unlocked[1] = true; // the stock becomes [1, 0]
        assert_eq!(week_stock(1, &s.satchel.unlocked), [1, 0]);
        assert!(!s.hook_bought(5, 0) && s.hook_bought(5, 1), "the bought bit follows item 0 to hook 1");
        assert_eq!(s.buy_hook(5, 1), Err(Lack::Owned), "item 0 is not sold twice");
        assert_eq!(s.buy_hook(5, 0), Ok(1));
        s.satchel.unlocked[2] = true;
        let left: Vec<_> = (0..HOOKS).filter_map(|h| s.buy_hook(5, h).ok()).collect();
        assert_eq!(s.shop.hooks.1.count_ones() as usize, HOOKS.min(2 + left.len()));
        assert!(s.shop.hooks.1.count_ones() as usize <= HOOKS, "never more than three a week");
    }

    #[test]
    fn after_three_buys_a_newly_unlocked_charm_leaves_no_hook_open() {
        let mut s = Save::new();
        s.credit_starshine(1000);
        s.satchel.unlocked[..3].copy_from_slice(&[true; 3]);
        for h in 0..HOOKS {
            s.buy_hook(5, h).unwrap();
        }
        s.satchel.unlocked[3] = true;
        assert_eq!(week_stock(1, &s.satchel.unlocked), [3, 0, 1]);
        assert!((0..HOOKS).all(|h| s.hook_bought(5, h)), "item 3's hook reads bought, no plate to light");
        let before = s.starshine;
        assert_eq!(s.buy_hook(5, 0), Err(Lack::Owned));
        assert_eq!((s.starshine, s.satchel.uses[3]), (before, 0));
    }

    #[test]
    fn setting_the_clock_back_a_week_does_not_refill_the_hooks() {
        let mut s = Save::new();
        s.credit_starshine(500);
        s.satchel.unlocked = [true; crate::satchel::ITEMS];
        s.buy_hook(11, 0).unwrap(); // week 2
        assert!(s.hook_bought(5, 0) && s.hook_bought(5, 1), "week 1 reads as bought");
        let before = s.starshine;
        assert_eq!(s.buy_hook(5, 1), Err(Lack::Owned));
        assert_eq!(s.starshine, before);
    }

    #[test]
    fn locked_charms_are_never_stocked_or_sold() {
        let mut s = Save::new();
        s.credit_starshine(500);
        assert!(week_stock(1, &s.satchel.unlocked).is_empty(), "nothing unlocked, no stock");
        assert_eq!(s.buy_hook(5, 0), Err(Lack::NotSold));
        s.satchel.unlocked[4] = true;
        assert_eq!(week_stock(1, &s.satchel.unlocked), [4], "one unlocked, one hook");
        assert_eq!(s.buy_hook(5, 1), Err(Lack::NotSold), "no second hook to buy");
        assert_eq!(s.buy_hook(5, 0), Ok(4));
        assert_eq!(s.starshine, 500 - BUNDLES[4].1);
    }
}
