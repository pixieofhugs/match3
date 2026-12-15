//! The Barn (#438): animals that make eggs, milk, honey and cloud-wool on paid focus minutes, the one clock (#443).
//! Sun mana lights an animal's lantern once; a lit lantern stays lit and nothing fills while it's dark. A full basket
//! waits: the animal rests, and its minutes carry (capped at one item) so nothing resets. No hunger, no chores.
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

    /// The animals living here at player `level`.
    pub fn awake(level: u32) -> impl Iterator<Item = Animal> {
        Animal::ALL.into_iter().filter(move |a| level >= a.arrives())
    }

    /// The first animal awake at `level` with something in its basket (#690): where the Barn opens.
    pub fn first_ready(&self, level: u32) -> Option<Animal> {
        Self::awake(level).find(|&a| self.stall(a).basket > 0)
    }

    /// The first animal awake at `level` whose lantern is dark: where the Barn opens when nothing waits (#1026).
    pub fn first_dark(&self, level: u32) -> Option<Animal> {
        Self::awake(level).find(|&a| self.stall(a).lit == 0)
    }

    /// Lights `a`'s dark lantern for good, paying `LIGHT_COST` sun mana from `mana`. False (nothing
    /// spent) when it hasn't arrived at `level`, its lantern is already lit, or there isn't enough sun.
    pub fn light(&mut self, a: Animal, mana: &mut [u32; 6], level: u32) -> bool {
        let s = &mut self.stalls[a as usize];
        if level < a.arrives() || s.lit > 0 || mana[SUN as usize] < LIGHT_COST {
            return false;
        }
        mana[SUN as usize] -= LIGHT_COST;
        s.lit = a.basket();
        true
    }

    /// A settled session's paid minutes: every lit animal fills toward its next items. Once its basket is full the
    /// minutes carry, capped at one item, so the next is ready right after collecting. Returns the minutes lost to
    /// a dark lantern (on an animal that has arrived at `level`) or past the cap.
    pub fn credit(&mut self, min: u32, level: u32) -> u32 {
        let mut lost = 0;
        for (a, s) in Animal::ALL.into_iter().zip(&mut self.stalls) {
            let cut = s.fill(a, min);
            lost += if level >= a.arrives() { cut } else { 0 };
        }
        lost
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
        assert_eq!(b.first_ready(LEVEL), Some(Animal::Bees));
        assert_eq!(b.first_ready(Animal::Hen.arrives()), None, "an animal not here yet doesn't count");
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
