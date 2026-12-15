//! The Barn (#438): animals that make eggs, milk, honey and cloud-wool on paid focus minutes, the one clock (#443).
//! Sun mana lights an animal's lantern once; a lit lantern stays lit and nothing fills while it's dark. A full basket
//! waits: the animal rests, and its minutes carry (capped at one item) so nothing resets. No hunger, no chores.
use crate::garden::{Category, Garden, SKY};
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

/// What a home costs to build (#448, Molly's note): the cow stall, the hive (a flower bed) and the cloud pen. The coop is free.
pub const COW_HAY: u32 = 5;
pub const COW_SUN: u32 = 6;
pub const HIVE_FLOWERS: u32 = 3;
pub const PEN_SKY: u32 = 8;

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
    /// Not saved: the last settle's `credit` result, for the app's `barn_idle_minutes` log.
    #[serde(skip)]
    pub idle_min: u32,
}

impl Barn {
    /// `a`'s first-arrival line the first time it is asked for, then never again.
    pub fn greet(&mut self, a: Animal) -> Option<&'static str> {
        (!std::mem::replace(&mut self.greeted[a as usize], true)).then(|| a.hello())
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
        for ((a, s), here) in Animal::ALL.into_iter().zip(&mut self.stalls).zip(here) {
            let cut = s.fill(a, min);
            lost += if here { cut } else { 0 };
        }
        if min > 0 {
            self.stages.iter_mut().filter(|s| **s == Stage::Built).for_each(|s| *s = Stage::Due);
        }
        lost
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

    /// The animal whose focus has come moves in under `name` (blank keeps the app's default). False when it isn't due.
    pub fn move_in(&mut self, a: Animal, name: &str) -> bool {
        let due = self.stages[a as usize] == Stage::Due;
        if due {
            self.stages[a as usize] = Stage::Home;
            self.names[a as usize] = name.trim().chars().take(12).collect();
        }
        due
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
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 0, basket: 1 });
        b.credit(60, LEVEL); // a long session lays two and keeps the rest toward the third
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 10, basket: 3 }, "still lit, the spare minutes kept");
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
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 0, basket: EGG_BASKET });
        assert!(!b.light(Animal::Hen, &mut mana, Animal::Hen.arrives()), "a lit lantern stays lit: nothing to pay");
        // resting: nothing extra is made, the minutes carry up to one item and the rest are lost (only the hen is here)
        assert_eq!(b.credit(500, Animal::Hen.arrives()), 500 - EGG_MIN);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: EGG_MIN, basket: EGG_BASKET });
        assert_eq!(b.collect(Animal::Hen), EGG_BASKET);
        assert_eq!((b.stall(Animal::Hen), b.pantry), (Stall { lit: EGG_BASKET, done_min: 0, basket: 1 }, [3, 0, 0, 0]), "the carried minutes laid the next egg");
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
