//! The Barn (#438): animals that make eggs, milk, honey and cloud-wool on paid focus minutes, the one clock (#443).
//! Sun mana lights an animal's lantern once; a lit lantern stays lit and nothing fills while it's dark. A full basket
//! waits: the animal rests, and its minutes carry (capped at one item) so nothing resets. No hunger, no chores.
use crate::garden::{Category, Garden, SKY};
use crate::luck::Luck;
use crate::research::{Research, Study};
use serde::{Deserialize, Serialize};

/// Sun mana, the colour that lights the lanterns (GEMS order: rose, amber, sun, ...).
pub const SUN: u8 = 2;
/// Sun mana one lighting costs: the same as a pot's pour (`garden::POUR`).
pub const LIGHT_COST: u32 = crate::garden::POUR;

/// Focus minutes per item and basket size (#453's defaults sheet).
pub const EGG_MIN: u32 = 25;
pub const EGG_BASKET: u32 = 3;
pub const MILK_MIN: u32 = 50;
pub const MILK_BASKET: u32 = 3;
pub const HONEY_MIN: u32 = 75;
pub const HONEY_BASKET: u32 = 2;
pub const WOOL_MIN: u32 = 150;
pub const WOOL_BASKET: u32 = 2;

/// Paid focus minutes a kept golden egg takes to hatch (#448).
pub const HATCH_MIN: u32 = 100;
/// A second hen adds this share of every paid minute to the hen's clock, so her eggs come half as fast again.
const SECOND_HEN_EXTRA: (u32, u32) = (1, 2);

/// What a home costs to build (#448, Molly's note): the cow stall, the hive (a flower bed) and the cloud pen. The coop is free.
pub const COW_HAY: u32 = 5;
pub const COW_SUN: u32 = 6;
pub const HIVE_FLOWERS: u32 = 3;
pub const PEN_SKY: u32 = 7;

/// One material a home is built from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need {
    Hay(u32),
    Mana(u8, u32),
    Flowers(u32),
}

impl Need {
    pub fn count(self) -> u32 {
        match self {
            Need::Hay(n) | Need::Mana(_, n) | Need::Flowers(n) => n,
        }
    }
    /// How many of it she has.
    pub fn have(self, g: &Garden) -> u32 {
        match self {
            Need::Hay(_) => g.hay,
            Need::Mana(c, _) => g.mana[c as usize],
            Need::Flowers(_) => g.food.iter().filter(|s| s.info().1 == Category::Flowers).count() as u32,
        }
    }
    fn take(self, g: &mut Garden) {
        match self {
            Need::Hay(n) => g.hay -= n,
            Need::Mana(c, n) => g.mana[c as usize] -= n,
            Need::Flowers(n) => {
                for _ in 0..n {
                    let at = g.food.iter().position(|s| s.info().1 == Category::Flowers).expect("have() was checked");
                    g.food.remove(at);
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Hen,
    Cow,
    Bees,
    Sheep,
}

impl Animal {
    pub const ALL: [Animal; 4] = [Animal::Hen, Animal::Cow, Animal::Bees, Animal::Sheep];

    /// (focus minutes per item, basket).
    fn row(self) -> (u32, u32) {
        match self {
            Animal::Hen => (EGG_MIN, EGG_BASKET),
            Animal::Cow => (MILK_MIN, MILK_BASKET),
            Animal::Bees => (HONEY_MIN, HONEY_BASKET),
            Animal::Sheep => (WOOL_MIN, WOOL_BASKET),
        }
    }
    pub fn minutes(self) -> u32 {
        self.row().0
    }
    pub fn basket(self) -> u32 {
        self.row().1
    }
    /// The level it arrives at, from `xp::UNLOCKS`; the hen's is when the Barn wakes.
    pub fn arrives(self) -> u32 {
        crate::xp::level_of(crate::xp::Unlock::Animal(self)).expect("every animal has an unlock row")
    }
    pub fn name(self) -> &'static str {
        ["hen", "cow", "bees", "cloud-sheep"][self as usize]
    }
    /// The blueprint its home is built from (`research`).
    pub fn study(self) -> Study {
        Study::ALL[self as usize]
    }
    /// The materials its home costs. The hen is free: Pip comes with the Barn (#866).
    pub fn needs(self) -> &'static [Need] {
        match self {
            Animal::Hen => &[],
            Animal::Cow => &[Need::Hay(COW_HAY), Need::Mana(SUN, COW_SUN)],
            Animal::Bees => &[Need::Flowers(HIVE_FLOWERS)],
            Animal::Sheep => &[Need::Mana(SKY, PEN_SKY)],
        }
    }
    /// What it makes, as the player reads it.
    pub fn makes(self) -> &'static str {
        ["egg", "milk", "honey", "wool"][self as usize]
    }
    /// What Bumbleina says the first time they meet it (#338), a newcomer to Earth's animals.
    pub fn hello(self) -> &'static str {
        [
            "the hen gave me a warm stone?? oh. OH. breakfast!",
            "the cow makes milk out of grass?? Earth is so clever!",
            "the bees turn flowers into honey! i'm learning so much",
            "a sheep made of cloud! it's like a tiny bit of home",
        ][self as usize]
    }
}

/// How far a home has come. The hen's is never used: she lives here from the Barn's level.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Not built (some of its materials may be paid).
    #[default]
    Empty,
    /// Built, empty: its animal comes after the next paid focus.
    Built,
    /// A focus has been paid: the animal walks in on the next Barn visit, then is named.
    Due,
    /// Moved in and named.
    Home,
}

/// What each decor costs in starshine (placeholder, #448).
pub const DECOR_PRICE: u32 = 20;

/// A cosmetic touch for a home, bought with starshine. It never changes what an animal makes (#433 rule 8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decor {
    Lantern,
    Bunting,
    Rug,
    Paint,
}

impl Decor {
    pub const ALL: [Decor; 4] = [Decor::Lantern, Decor::Bunting, Decor::Rug, Decor::Paint];
    pub fn name(self) -> &'static str {
        ["rose lantern", "bunting", "star rug", "wall paint"][self as usize]
    }
}

/// Why a home can't be paid for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    Blueprint,
    Nothing,
    Short,
}

/// One animal's stall. A missing field reads as 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stall {
    /// Non-zero once lit, and it stays lit (older saves counted down the items left); 0 is dark.
    pub lit: u32,
    /// Focus minutes toward the next item.
    pub done_min: u32,
    /// Made and not yet collected.
    pub basket: u32,
    /// The bonus day she last petted it (#1250); 0 is never. A loved animal's next golden roll that day is at `ATTUNE_BOOST`.
    pub loved_day: u64,
    /// The bonus day that boost was spent on a roll, so a day has one boost however many eggs roll.
    pub boosted_day: u64,
}

/// Every stall (in `Animal::ALL` order) and the pantry's goods by animal. Old saves have neither.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Barn {
    #[serde(deserialize_with = "crate::lenient")]
    pub stalls: [Stall; 4],
    #[serde(deserialize_with = "crate::lenient")]
    pub pantry: [u32; 4],
    /// Whether Bumbleina has said each animal's `hello` yet.
    #[serde(deserialize_with = "crate::lenient")]
    pub greeted: [bool; 4],
    /// Each home's stage (in `Animal::ALL` order). Old saves have none; `Save::from_json` moves the animals they had in.
    #[serde(deserialize_with = "crate::lenient")]
    pub stages: [Stage; 4],
    /// Which of each home's materials (`Animal::needs` order) are paid.
    #[serde(deserialize_with = "crate::lenient")]
    pub paid: [[bool; 2]; 4],
    /// What she named each animal; empty means the app's default name.
    pub names: [String; 4],
    /// Which animals arrived as a shimmer one (#447's odds, rolled once when the focus made them due).
    #[serde(skip_serializing_if = "is_plain")]
    pub shimmer: [bool; 4],
    /// A golden egg that has risen from the hen's basket and waits to be kept or sent to the pantry.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub offer: bool,
    /// The kept golden egg's paid minutes toward `HATCH_MIN`; None when the nest is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub egg_min: Option<u32>,
    /// The chick that hatched and grows into the coop's second hen: Some(shimmer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_hen: Option<bool>,
    /// Which decor each home (in `Animal::ALL` order) has bought, in `Decor::ALL` order.
    #[serde(skip_serializing_if = "is_bare", deserialize_with = "crate::lenient")]
    pub decor: [[bool; 4]; 4],
    /// Not saved: the last settle's `credit` result, for the app's `barn_idle_minutes` log.
    #[serde(skip)]
    pub idle_min: u32,
}

fn is_bare(d: &[[bool; 4]; 4]) -> bool {
    !d.iter().flatten().any(|&b| b)
}

/// Whether no animal is a shimmer one, so the field stays out of an ordinary save.
fn is_plain(s: &[bool; 4]) -> bool {
    !s.contains(&true)
}

impl Barn {
    /// `a`'s first-arrival line the first time it is asked for, then never again.
    pub fn greet(&mut self, a: Animal) -> Option<&'static str> {
        (!std::mem::replace(&mut self.greeted[a as usize], true)).then(|| a.hello())
    }

    /// Pets `a` on bonus day `today`: true the first time that day, false when it was already loved (no second boost).
    pub fn pet(&mut self, a: Animal, today: u64) -> bool {
        std::mem::replace(&mut self.stalls[a as usize].loved_day, today) != today
    }

    pub fn stall(&self, a: Animal) -> Stall {
        self.stalls[a as usize]
    }

    /// The animals whose level has come: their blueprint can be studied (`research`). Only the hen lives here by level.
    pub fn awake(level: u32) -> impl Iterator<Item = Animal> {
        Animal::ALL.into_iter().filter(move |a| level >= a.arrives())
    }

    /// Whether `a` lives here: the hen from the Barn's level, the rest once built, arrived and named.
    pub fn here(&self, a: Animal, level: u32) -> bool {
        if a == Animal::Hen {
            level >= a.arrives()
        } else {
            self.stages[a as usize] == Stage::Home
        }
    }

    /// The animals living here at player `level`.
    pub fn living(&self, level: u32) -> impl Iterator<Item = Animal> + '_ {
        Animal::ALL.into_iter().filter(move |&a| self.here(a, level))
    }

    /// The first animal living here with something in its basket (#690): where the Barn opens.
    pub fn first_ready(&self, level: u32) -> Option<Animal> {
        self.living(level).find(|&a| self.stall(a).basket > 0)
    }

    /// The first animal living here whose lantern is dark: where the Barn opens when nothing waits (#1026).
    pub fn first_dark(&self, level: u32) -> Option<Animal> {
        self.living(level).find(|&a| self.stall(a).lit == 0)
    }

    /// Lights `a`'s dark lantern for good, paying `LIGHT_COST` sun mana from `mana`. False (nothing
    /// spent) when it doesn't live here yet, its lantern is already lit, or there isn't enough sun.
    pub fn light(&mut self, a: Animal, mana: &mut [u32; 6], level: u32) -> bool {
        if !self.here(a, level) || self.stalls[a as usize].lit > 0 || mana[SUN as usize] < LIGHT_COST {
            return false;
        }
        mana[SUN as usize] -= LIGHT_COST;
        self.stalls[a as usize].lit = a.basket();
        true
    }

    /// A settled session's paid minutes: every lit animal fills toward its next items, and a home built before it
    /// now has its animal due. Once its basket is full the minutes carry, capped at one item, so the next is ready
    /// right after collecting. Returns the minutes lost to a dark lantern (on an animal living here) or past the cap.
    pub fn credit(&mut self, min: u32, level: u32) -> u32 {
        let here = Animal::ALL.map(|a| self.here(a, level));
        let mut lost = 0;
        if let Some(m) = &mut self.egg_min {
            *m = m.saturating_add(min);
        }
        for ((a, s), here) in Animal::ALL.into_iter().zip(&mut self.stalls).zip(here) {
            let min = if a == Animal::Hen && self.second_hen.is_some() { min + min * SECOND_HEN_EXTRA.0 / SECOND_HEN_EXTRA.1 } else { min };
            let cut = s.fill(a, min);
            lost += if here { cut } else { 0 };
        }
        if min > 0 {
            self.stages.iter_mut().filter(|s| **s == Stage::Built).for_each(|s| *s = Stage::Due);
        }
        lost
    }

    /// Rolls the shimmer for every animal that went from built (`was`, taken before `credit`) to due: once, at arrival.
    pub fn roll_arrivals(&mut self, was: [Stage; 4], mut rng: impl FnMut() -> u64) {
        for (i, &w) in was.iter().enumerate() {
            if w == Stage::Built && self.stages[i] == Stage::Due {
                self.shimmer[i] = crate::luck::roll_animal(rng());
            }
        }
    }

    /// Whether `a` arrived as a shimmer animal and has moved in.
    pub fn shimmered(&self, a: Animal) -> bool {
        self.shimmer[a as usize] && self.stages[a as usize] == Stage::Home
    }

    /// The home on her mind: one whose animal is due, else one built, else one whose blueprint is learned. It takes
    /// the picker's next slot. The hen has none: Pip comes with the Barn.
    pub fn project(&self, r: &Research) -> Option<Animal> {
        let open = |a: &Animal| !a.needs().is_empty() && match self.stages[*a as usize] {
            Stage::Home => false,
            Stage::Empty => r.learned(a.study()),
            _ => true,
        };
        Animal::ALL.into_iter().filter(open).max_by_key(|&a| (self.stages[a as usize], std::cmp::Reverse(a as usize)))
    }

    /// The animal whose focus has come and who has yet to walk in.
    pub fn due(&self) -> Option<Animal> {
        Animal::ALL.into_iter().find(|&a| self.stages[a as usize] == Stage::Due)
    }

    /// Pays `a`'s `i`th material from `g` toward its home; the last one builds it. Nothing is spent when the
    /// blueprint isn't learned, there is no such material or it is paid, or she has too little.
    pub fn pay(&mut self, a: Animal, i: usize, g: &mut Garden, r: &Research) -> Result<(), Lack> {
        let Some(&need) = a.needs().get(i) else { return Err(Lack::Nothing) };
        if !r.learned(a.study()) {
            return Err(Lack::Blueprint);
        }
        if self.stages[a as usize] != Stage::Empty || self.paid[a as usize][i] {
            return Err(Lack::Nothing);
        }
        if need.have(g) < need.count() {
            return Err(Lack::Short);
        }
        need.take(g);
        self.paid[a as usize][i] = true;
        if (0..a.needs().len()).all(|j| self.paid[a as usize][j]) {
            self.stages[a as usize] = Stage::Built;
        }
        Ok(())
    }

    /// Buys and places `d` in `a`'s home for `DECOR_PRICE` starshine from `save`. Nothing is spent when it is
    /// owned already (`Nothing`) or she has too little (`Short`).
    pub fn buy_decor(save: &mut crate::Save, a: Animal, d: Decor) -> Result<(), Lack> {
        if save.barn.decor[a as usize][d as usize] {
            return Err(Lack::Nothing);
        }
        if !save.spend_starshine(DECOR_PRICE) {
            return Err(Lack::Short);
        }
        save.barn.decor[a as usize][d as usize] = true;
        Ok(())
    }

    /// The animal whose focus has come moves in under `name` (blank keeps the app's default). False when it isn't due.
    pub fn move_in(&mut self, a: Animal, name: &str) -> bool {
        let due = self.stages[a as usize] == Stage::Due;
        if due {
            self.stages[a as usize] = Stage::Home;
            self.names[a as usize] = name.trim().chars().take(12).collect();
        }
        due
    }

    /// After `n` eggs were collected from the hen: one may be golden (#447's odds), pulled out of the count and
    /// offered. Nothing rolls while an egg is offered or kept, or once a second hen is here: the rest are ordinary. Returns the eggs
    /// left for the pantry's tally.
    pub fn find_golden(&mut self, a: Animal, n: u32, today: u64, luck: &mut Luck, mut rng: impl FnMut() -> u64) -> u32 {
        if a != Animal::Hen || self.offer || self.egg_min.is_some() || self.second_hen.is_some() {
            return n;
        }
        let st = &mut self.stalls[a as usize];
        let mut loved = n > 0 && today != 0 && st.loved_day == today && st.boosted_day != today;
        if loved {
            st.boosted_day = today; // only the first egg's roll is boosted
        }
        for _ in 0..n {
            if luck.roll_golden_loved(rng(), std::mem::take(&mut loved)) {
                self.offer = true;
                self.pantry[a as usize] -= 1;
                return n - 1;
            }
        }
        n
    }

    /// The offered golden egg: kept in the nest to hatch (true), or sent to the pantry (false). False when none is offered.
    pub fn decide(&mut self, keep: bool) -> bool {
        if !std::mem::take(&mut self.offer) {
            return false;
        }
        if keep {
            self.egg_min = Some(0);
        } else {
            self.pantry[Animal::Hen as usize] += 1;
        }
        true
    }

    /// Whether the kept egg has had its minutes.
    pub fn hatching(&self) -> bool {
        self.egg_min.is_some_and(|m| m >= HATCH_MIN)
    }

    /// Hatches the egg whose minutes are in: the chick, shimmer by `roll` (#447's odds), becomes the second hen.
    pub fn hatch(&mut self, roll: u64) -> bool {
        let ready = self.hatching();
        if ready {
            self.egg_min = None;
            self.second_hen = Some(crate::luck::roll_animal(roll));
        }
        ready
    }

    /// Moves everything in `a`'s basket into the pantry; how many. 0 when the basket is empty.
    pub fn collect(&mut self, a: Animal) -> u32 {
        let s = &mut self.stalls[a as usize];
        let n = std::mem::take(&mut s.basket);
        self.pantry[a as usize] += n;
        s.fill(a, 0); // minutes carried while it was full make the next item now
        n
    }
}

impl Stall {
    /// Returns the minutes that went by unused.
    fn fill(&mut self, a: Animal, min: u32) -> u32 {
        if self.lit == 0 {
            return min; // dark: the minutes go by
        }
        self.done_min = self.done_min.saturating_add(min);
        while self.done_min >= a.minutes() && self.basket < a.basket() {
            (self.done_min, self.basket) = (self.done_min - a.minutes(), self.basket + 1);
        }
        let cut = self.done_min.saturating_sub(a.minutes()); // only a full basket leaves a whole item's worth over
        self.done_min -= cut;
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::Species;

    const LEVEL: u32 = 1_000; // every animal here

    fn lit_hen() -> (Barn, [u32; 6]) {
        let mut b = Barn::default();
        let mut mana = [0, 0, LIGHT_COST, 0, 0, 0];
        assert!(b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()));
        (b, mana)
    }

    #[test]
    fn a_lit_hen_lays_one_egg_per_25_paid_minutes() {
        let (mut b, _) = lit_hen();
        b.credit(24, LEVEL);
        assert_eq!(b.stall(Animal::Hen).basket, 0);
        b.credit(1, LEVEL);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 0, basket: 1, ..Default::default() });
        b.credit(60, LEVEL); // a long session lays two and keeps the rest toward the third
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 10, basket: 3, ..Default::default() }, "still lit, the spare minutes kept");
    }

    #[test]
    fn a_dark_lantern_fills_nothing_and_lighting_costs_sun_mana() {
        let mut b = Barn::default();
        assert_eq!(b.credit(100, Animal::Hen.arrives()), 100, "the hen's dark lantern loses them all");
        assert_eq!(b.credit(100, Animal::Hen.arrives() - 1), 0, "no animal here yet, nothing lost");
        assert_eq!(b, Barn::default());
        let mut mana = [9, 9, LIGHT_COST - 1, 9, 9, 9];
        assert!(!b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()), "not enough sun");
        mana[SUN as usize] = LIGHT_COST + 1;
        assert!(!b.light(Animal::Cow, &mut mana, Animal::Hen.arrives()), "the cow hasn't arrived");
        assert!(b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()));
        assert_eq!(mana, [9, 9, 1, 9, 9, 9], "only sun is spent");
        assert!(!b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()), "already lit");
        assert_eq!(b.stall(Animal::Hen).lit, EGG_BASKET);
    }

    #[test]
    fn a_full_basket_carries_minutes_up_to_one_item_and_collecting_takes_it_all() {
        let (mut b, mut mana) = lit_hen();
        b.credit(EGG_MIN * 3, LEVEL);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 0, basket: EGG_BASKET, ..Default::default() });
        assert!(!b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()), "a lit lantern stays lit: nothing to pay");
        // resting: nothing extra is made, the minutes carry up to one item and the rest are lost (only the hen is here)
        assert_eq!(b.credit(500, Animal::Hen.arrives()), 500 - EGG_MIN);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: EGG_MIN, basket: EGG_BASKET, ..Default::default() });
        assert_eq!(b.collect(Animal::Hen), EGG_BASKET);
        assert_eq!((b.stall(Animal::Hen), b.pantry), (Stall { lit: EGG_BASKET, done_min: 0, basket: 1, ..Default::default() }, [3, 0, 0, 0]), "the carried minutes laid the next egg");
        assert_eq!(Barn::default().collect(Animal::Hen), 0);
    }

    #[test]
    fn animals_arrive_with_the_levels() {
        assert_eq!(Barn::awake(Animal::Hen.arrives() - 1).count(), 0);
        assert_eq!(Barn::awake(Animal::Hen.arrives()).collect::<Vec<_>>(), [Animal::Hen]);
        assert_eq!(Barn::awake(Animal::Sheep.arrives()).count(), 4);
    }

    #[test]
    fn the_first_animal_with_a_basket_is_the_one_to_open_on() {
        let mut b = Barn::default();
        assert_eq!(b.first_ready(LEVEL), None);
        b.stalls[Animal::Bees as usize].basket = 1;
        b.stalls[Animal::Sheep as usize].basket = 1;
        assert_eq!(b.first_ready(LEVEL), None, "no home built: nobody lives here");
        b.stages[Animal::Bees as usize] = Stage::Home;
        b.stages[Animal::Sheep as usize] = Stage::Home;
        assert_eq!(b.first_ready(LEVEL), Some(Animal::Bees));
        b.stalls[Animal::Hen as usize].basket = 1;
        assert_eq!(b.first_ready(Animal::Hen.arrives()), Some(Animal::Hen), "the hen lives here from the Barn's level");
        assert_eq!(Barn { stalls: [Stall { basket: 1, ..Default::default() }; 4], ..Default::default() }.first_ready(Animal::Hen.arrives() - 1), None, "an animal not here yet doesn't count");
    }

    fn learned(a: Animal) -> Research {
        Research { learned: vec![a.study()], ..Default::default() }
    }

    fn stocked() -> Garden {
        Garden { hay: COW_HAY + 1, mana: [0, 0, COW_SUN, 0, PEN_SKY, 0], food: vec![Species::Daisy; 3], ..Default::default() }
    }

    #[test]
    fn a_home_is_built_only_from_a_learned_blueprint_and_each_material_is_paid_once() {
        let (mut b, mut g) = (Barn::default(), stocked());
        assert_eq!(b.pay(Animal::Cow, 0, &mut g, &Research::default()), Err(Lack::Blueprint));
        assert_eq!((b.paid, g.hay), (Default::default(), COW_HAY + 1), "nothing spent without the blueprint");
        let r = learned(Animal::Cow);
        assert_eq!(b.pay(Animal::Cow, 0, &mut g, &r), Ok(()));
        assert_eq!((g.hay, b.stages[1]), (1, Stage::Empty), "one material down, the stall isn't built");
        assert_eq!(b.pay(Animal::Cow, 0, &mut g, &r), Err(Lack::Nothing), "paid once");
        assert_eq!(b.pay(Animal::Cow, 2, &mut g, &r), Err(Lack::Nothing), "the cow has two materials");
        assert_eq!(b.pay(Animal::Cow, 1, &mut g, &r), Ok(()));
        assert_eq!((g.mana[SUN as usize], b.stages[1]), (0, Stage::Built));
        assert_eq!(b.pay(Animal::Cow, 1, &mut g, &r), Err(Lack::Nothing), "built already");
    }

    #[test]
    fn a_home_she_cannot_afford_spends_nothing() {
        let (mut b, mut g) = (Barn::default(), Garden { hay: COW_HAY - 1, ..stocked() });
        assert_eq!(b.pay(Animal::Cow, 0, &mut g, &learned(Animal::Cow)), Err(Lack::Short));
        assert_eq!((g.hay, b.paid[1]), (COW_HAY - 1, [false; 2]));
        let mut g = Garden { food: vec![Species::Daisy; HIVE_FLOWERS as usize - 1], ..stocked() };
        assert_eq!(b.pay(Animal::Bees, 0, &mut g, &learned(Animal::Bees)), Err(Lack::Short), "a flower bed needs flowers grown");
        g.food = vec![Species::Kale, Species::Daisy, Species::Tulip, Species::Rose];
        assert_eq!(b.pay(Animal::Bees, 0, &mut g, &learned(Animal::Bees)), Ok(()));
        assert_eq!(g.food, [Species::Kale], "only flowers are spent, three of them");
    }

    #[test]
    fn the_cloud_pen_costs_eight_sky_and_the_hen_costs_nothing_to_have() {
        let (mut b, mut g) = (Barn::default(), stocked());
        assert_eq!(b.pay(Animal::Sheep, 0, &mut g, &learned(Animal::Sheep)), Ok(()));
        assert_eq!((g.mana[SKY as usize], b.stages[3]), (0, Stage::Built));
        assert_eq!(b.pay(Animal::Hen, 0, &mut g, &learned(Animal::Hen)), Err(Lack::Nothing), "Pip's coop has nothing to pay");
        assert!(b.here(Animal::Hen, Animal::Hen.arrives()));
    }

    #[test]
    fn the_animal_comes_after_the_next_paid_focus_never_by_level_and_the_player_names_it() {
        let (mut b, mut g) = (Barn::default(), stocked());
        for a in [Animal::Cow, Animal::Bees, Animal::Sheep] {
            assert!(!b.here(a, LEVEL), "{a:?} doesn't come with a level");
        }
        let r = learned(Animal::Cow);
        b.pay(Animal::Cow, 0, &mut g, &r).unwrap();
        b.pay(Animal::Cow, 1, &mut g, &r).unwrap();
        assert!(!b.here(Animal::Cow, LEVEL) && !b.move_in(Animal::Cow, "Clover"), "built, but no focus yet");
        b.credit(0, LEVEL);
        assert_eq!(b.stages[1], Stage::Built, "no paid minutes, no arrival");
        b.credit(1, LEVEL);
        assert_eq!(b.stages[1], Stage::Due);
        assert!(!b.here(Animal::Cow, LEVEL), "due, still to be named");
        assert!(b.move_in(Animal::Cow, "  Biscuit "));
        assert!(b.here(Animal::Cow, LEVEL) && b.names[1] == "Biscuit");
        assert!(!b.move_in(Animal::Cow, "Again"), "once");
        assert_eq!(b.names[1], "Biscuit");
        assert!(b.light(Animal::Cow, &mut [0, 0, LIGHT_COST, 0, 0, 0], LEVEL), "once here, its lantern lights");
    }

    #[test]
    fn the_project_is_the_home_furthest_along() {
        let mut b = Barn::default();
        let mut r = Research::default();
        assert_eq!(b.project(&r), None);
        r.learned = vec![Study::Coop, Study::Hive, Study::CloudPen];
        assert_eq!(b.project(&r), Some(Animal::Bees), "the coop has no home to build; the first learned one leads");
        b.stages[3] = Stage::Built;
        assert_eq!(b.project(&r), Some(Animal::Sheep), "built beats only learned");
        b.stages[2] = Stage::Due;
        assert_eq!(b.project(&r), Some(Animal::Bees), "due beats built");
        b.stages[2] = Stage::Home;
        b.stages[3] = Stage::Home;
        assert_eq!(b.project(&r), None);
    }

    #[test]
    fn old_saves_load_with_an_empty_barn() {
        assert_eq!(serde_json::from_str::<Barn>("{}").unwrap(), Barn::default());
        let old: Barn = serde_json::from_str(r#"{"stalls":[{"lit":1},{},{},{}],"pantry":[2,0,0,0]}"#).unwrap();
        assert_eq!(old.greeted, [false; 4], "a save from before the hellos still greets each animal once");
        assert_eq!(old.shimmer, [false; 4], "a save from before shimmer animals has none");
    }

    #[test]
    fn a_shimmer_rolls_once_when_the_animal_comes_due_and_shows_once_she_moves_in() {
        let mut b = Barn::default();
        b.stages[Animal::Cow as usize] = Stage::Built;
        let was = b.stages;
        b.credit(25, LEVEL);
        let mut calls = 0;
        b.roll_arrivals(was, || { calls += 1; HIT });
        assert_eq!((calls, b.shimmer), (1, [false, true, false, false]));
        b.roll_arrivals(b.stages, || { calls += 1; HIT });
        assert_eq!(calls, 1, "only the built to due step rolls: a later settle sees due, not built");
        assert!(!b.shimmered(Animal::Cow));
        assert!(b.move_in(Animal::Cow, "Clover") && b.shimmered(Animal::Cow));
        let mut plain = Barn::default();
        plain.stages[Animal::Cow as usize] = Stage::Due;
        plain.roll_arrivals([Stage::Built; 4], || MISS);
        assert_eq!(plain.shimmer, [false; 4]);
    }

    const HIT: u64 = 0; // a roll every 1-in-N odds win
    const MISS: u64 = 1; // and one they all miss, at the plain boost

    #[test]
    fn a_loved_hen_rolls_golden_at_double_odds_once_a_day_and_old_saves_start_unloved() {
        let mut b = Barn { pantry: [3, 0, 0, 0], ..Default::default() };
        assert!(b.pet(Animal::Hen, 7) && !b.pet(Animal::Hen, 7), "the second pet the same day is not a new love");
        assert_eq!(b.find_golden(Animal::Hen, 1, 7, &mut Luck::default(), || 1), 0, "1 wins at the loved odds");
        b.decide(false);
        b.pet(Animal::Hen, 7);
        assert_eq!(b.find_golden(Animal::Hen, 1, 7, &mut Luck::default(), || 1), 1, "the second roll that day is not boosted, petted again or not");
        let mut b = Barn::default();
        b.pet(Animal::Hen, 7);
        let mut rolls = [5, 1].into_iter();
        assert_eq!(b.find_golden(Animal::Hen, 2, 7, &mut Luck::default(), || rolls.next().unwrap()), 2, "one basket: its first egg spends the boost, so 1 misses on the second");
        assert_eq!(b.stall(Animal::Hen).boosted_day, 7);
        let mut b = Barn::default();
        b.pet(Animal::Hen, 7);
        assert_eq!(b.find_golden(Animal::Hen, 1, 8, &mut Luck::default(), || 1), 1, "a day later it misses again");
        assert_eq!(serde_json::from_str::<Stall>("{}").unwrap().loved_day, 0);
    }

    #[test]
    fn a_golden_egg_is_offered_once_then_kept_or_cooked() {
        let (mut b, mut luck) = (Barn::default(), Luck::default());
        b.pantry[0] = 3;
        assert_eq!(b.find_golden(Animal::Cow, 3, 0, &mut luck, || HIT), 3, "only the hen lays golden eggs");
        assert_eq!(b.find_golden(Animal::Hen, 3, 0, &mut luck, || MISS), 3);
        assert!(!b.offer);
        assert_eq!(b.find_golden(Animal::Hen, 3, 0, &mut luck, || HIT), 2, "the golden egg leaves the ordinary count");
        assert!((b.offer, b.pantry[0]) == (true, 2));
        assert_eq!(b.find_golden(Animal::Hen, 3, 0, &mut luck, || HIT), 3, "one offer at a time");
        assert!(b.decide(true) && !b.offer && b.egg_min == Some(0));
        assert!(!b.decide(true), "nothing left to decide");
        assert_eq!(b.find_golden(Animal::Hen, 3, 0, &mut luck, || HIT), 3, "one egg in the nest: the next goes to the pantry");
        assert!(!b.offer);
        let mut c = Barn { offer: true, ..Default::default() };
        assert!(c.decide(false) && c.egg_min.is_none() && c.pantry[0] == 1, "to the pantry");
    }

    #[test]
    fn a_kept_egg_hatches_on_100_paid_minutes_into_a_second_hen_that_lays_faster() {
        let (mut b, _) = lit_hen();
        b.credit(60, LEVEL);
        assert_eq!(b.egg_min, None, "no egg kept, nothing counts");
        b.egg_min = Some(0);
        b.credit(60, LEVEL);
        assert!(!b.hatching() && !b.hatch(HIT));
        b.credit(40, LEVEL);
        assert_eq!(b.egg_min, Some(HATCH_MIN));
        assert!(b.hatch(MISS) && b.egg_min.is_none() && b.second_hen == Some(false));
        assert!(!b.hatch(HIT), "once");
        let (mut one, _) = lit_hen();
        let (mut two, _) = lit_hen();
        two.second_hen = Some(false);
        one.credit(50, LEVEL);
        two.credit(50, LEVEL);
        assert_eq!((one.stall(Animal::Hen).basket, two.stall(Animal::Hen).basket), (2, 3), "75 minutes' worth in 50");
        let mut s = Barn { egg_min: Some(HATCH_MIN), ..Default::default() };
        assert!(s.hatch(crate::luck::ANIMAL_ODDS) && s.second_hen == Some(true), "rarely a shimmer chick");
    }

    #[test]
    fn saves_from_before_golden_eggs_load_with_no_egg_and_no_second_hen() {
        let old: Barn = serde_json::from_str(r#"{"stalls":[{"lit":3,"basket":1},{},{},{}],"pantry":[2,0,0,0]}"#).unwrap();
        assert_eq!((old.offer, old.egg_min, old.second_hen), (false, None, None));
        let kept: Barn = serde_json::from_str(r#"{"offer":false,"egg_min":40,"second_hen":true}"#).unwrap();
        assert_eq!((kept.egg_min, kept.second_hen), (Some(40), Some(true)));
    }

    #[test]
    fn decor_costs_starshine_refuses_when_short_and_is_never_bought_twice() {
        let mut s = crate::Save::new();
        let (a, d) = (Animal::Cow, Decor::Bunting);
        assert_eq!(Barn::buy_decor(&mut s, a, d), Err(Lack::Short));
        assert!(!s.barn.decor[a as usize][d as usize]);
        s.credit_starshine(DECOR_PRICE + 5);
        assert_eq!(Barn::buy_decor(&mut s, a, d), Ok(()));
        assert_eq!((s.starshine, s.barn.decor[a as usize][d as usize], s.barn.decor[0][d as usize]), (5, true, false));
        s.credit_starshine(99);
        assert_eq!(Barn::buy_decor(&mut s, a, d), Err(Lack::Nothing));
        assert_eq!(s.starshine, 104);
    }

    #[test]
    fn saves_from_before_decor_load_bare_and_a_bare_barn_saves_no_decor() {
        let old: Barn = serde_json::from_str(r#"{"stalls":[{"lit":3},{},{},{}]}"#).unwrap();
        assert_eq!(old.decor, [[false; 4]; 4]);
        assert!(!serde_json::to_string(&old).unwrap().contains("decor"));
    }

    #[test]
    fn owned_decor_survives_a_save() {
        let mut b = Barn::default();
        b.decor[Animal::Hen as usize][Decor::Rug as usize] = true;
        let back: Barn = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(back, b);
    }

    #[test]
    fn each_animal_says_hello_once() {
        let mut b = Barn::default();
        for a in Animal::ALL {
            assert_eq!(b.greet(a), Some(a.hello()));
            assert_eq!(b.greet(a), None);
            assert!(crate::copy::fixed_words(a.hello()).is_empty() && a.hello().chars().count() <= 60, "{}", a.hello());
        }
    }
}
