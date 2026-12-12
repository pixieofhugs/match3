//! The Barn (#438): animals that make eggs, milk, honey and cloud-wool on paid focus minutes, the one clock (#443).
//! Sun mana lights an animal's lantern for a basket's worth; nothing fills while it's dark. A full basket waits: the
//! animal rests, nothing is lost, and nothing extra is credited. No hunger, no chores.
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

/// The level each animal arrives at (#438): the hen when the Barn wakes, the rest 2, 4 and 6 levels later.
/// shortcut: Main's `PLACES` still has its own copy of 25; #452 moves both into one unlock table.
pub const BARN_WAKES: u32 = 25;
pub const COW_ARRIVES: u32 = BARN_WAKES + 2;
pub const BEES_ARRIVE: u32 = BARN_WAKES + 4;
pub const SHEEP_ARRIVES: u32 = BARN_WAKES + 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Hen,
    Cow,
    Bees,
    Sheep,
}

impl Animal {
    pub const ALL: [Animal; 4] = [Animal::Hen, Animal::Cow, Animal::Bees, Animal::Sheep];

    /// (focus minutes per item, basket, arrival level).
    fn row(self) -> (u32, u32, u32) {
        match self {
            Animal::Hen => (EGG_MIN, EGG_BASKET, BARN_WAKES),
            Animal::Cow => (MILK_MIN, MILK_BASKET, COW_ARRIVES),
            Animal::Bees => (HONEY_MIN, HONEY_BASKET, BEES_ARRIVE),
            Animal::Sheep => (WOOL_MIN, WOOL_BASKET, SHEEP_ARRIVES),
        }
    }
    pub fn minutes(self) -> u32 {
        self.row().0
    }
    pub fn basket(self) -> u32 {
        self.row().1
    }
    pub fn arrives(self) -> u32 {
        self.row().2
    }
    /// What it makes, as the player reads it.
    pub fn makes(self) -> &'static str {
        ["egg", "milk", "honey", "wool"][self as usize]
    }
}

/// One animal's stall. A missing field reads as 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stall {
    /// Items the lantern still has light for; 0 is dark.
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
    pub stalls: [Stall; 4],
    pub pantry: [u32; 4],
}

impl Barn {
    pub fn stall(&self, a: Animal) -> Stall {
        self.stalls[a as usize]
    }

    /// The animals living here at player `level`.
    pub fn awake(level: u32) -> impl Iterator<Item = Animal> {
        Animal::ALL.into_iter().filter(move |a| level >= a.arrives())
    }

    /// Lights `a`'s dark lantern for a basket's worth, paying `LIGHT_COST` sun mana from `mana`. False (nothing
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

    /// A settled session's paid minutes: every lit animal with room in its basket fills toward its next items.
    pub fn credit(&mut self, min: u32) {
        for (a, s) in Animal::ALL.into_iter().zip(&mut self.stalls) {
            if s.lit == 0 || s.basket >= a.basket() {
                continue; // dark or resting: the minutes go by
            }
            s.done_min = s.done_min.saturating_add(min);
            while s.done_min >= a.minutes() && s.lit > 0 && s.basket < a.basket() {
                (s.done_min, s.lit, s.basket) = (s.done_min - a.minutes(), s.lit - 1, s.basket + 1);
            }
            if s.lit == 0 || s.basket >= a.basket() {
                s.done_min = 0; // nothing carries past a dark lantern or a full basket
            }
        }
    }

    /// Moves one item from `a`'s basket into the pantry. False when the basket is empty.
    pub fn collect(&mut self, a: Animal) -> bool {
        let s = &mut self.stalls[a as usize];
        if s.basket == 0 {
            return false;
        }
        s.basket -= 1;
        self.pantry[a as usize] += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit_hen() -> (Barn, [u32; 6]) {
        let mut b = Barn::default();
        let mut mana = [0, 0, LIGHT_COST, 0, 0, 0];
        assert!(b.light(Animal::Hen, &mut mana, BARN_WAKES));
        (b, mana)
    }

    #[test]
    fn a_lit_hen_lays_one_egg_per_25_paid_minutes() {
        let (mut b, _) = lit_hen();
        b.credit(24);
        assert_eq!(b.stall(Animal::Hen).basket, 0);
        b.credit(1);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: 2, done_min: 0, basket: 1 });
        b.credit(60); // a long session lays two and keeps the rest toward the third
        assert_eq!(b.stall(Animal::Hen), Stall { lit: 0, done_min: 0, basket: 3 });
    }

    #[test]
    fn a_dark_lantern_fills_nothing_and_lighting_costs_sun_mana() {
        let mut b = Barn::default();
        b.credit(100);
        assert_eq!(b, Barn::default());
        let mut mana = [9, 9, LIGHT_COST - 1, 9, 9, 9];
        assert!(!b.light(Animal::Hen, &mut mana, BARN_WAKES), "not enough sun");
        mana[SUN as usize] = LIGHT_COST + 1;
        assert!(!b.light(Animal::Cow, &mut mana, BARN_WAKES), "the cow hasn't arrived");
        assert!(b.light(Animal::Hen, &mut mana, BARN_WAKES));
        assert_eq!(mana, [9, 9, 1, 9, 9, 9], "only sun is spent");
        assert!(!b.light(Animal::Hen, &mut mana, BARN_WAKES), "already lit");
        assert_eq!(b.stall(Animal::Hen).lit, EGG_BASKET);
    }

    #[test]
    fn a_full_basket_waits_with_no_loss_and_credits_nothing_extra() {
        let (mut b, mut mana) = lit_hen();
        b.credit(EGG_MIN * 3);
        assert_eq!(b.stall(Animal::Hen).basket, EGG_BASKET);
        // relit while full, it rests: minutes go by and nothing is made or lost
        mana[SUN as usize] = LIGHT_COST;
        assert!(b.light(Animal::Hen, &mut mana, BARN_WAKES));
        b.credit(500);
        assert_eq!(b.stall(Animal::Hen), Stall { lit: EGG_BASKET, done_min: 0, basket: EGG_BASKET });
        // one collect, one item
        assert!(b.collect(Animal::Hen));
        assert_eq!((b.stall(Animal::Hen).basket, b.pantry), (EGG_BASKET - 1, [1, 0, 0, 0]));
        b.credit(EGG_MIN);
        assert_eq!(b.stall(Animal::Hen).basket, EGG_BASKET, "room again, so it lays again");
    }

    #[test]
    fn animals_arrive_with_the_levels() {
        assert_eq!(Barn::awake(BARN_WAKES - 1).count(), 0);
        assert_eq!(Barn::awake(BARN_WAKES).collect::<Vec<_>>(), [Animal::Hen]);
        assert_eq!(Barn::awake(SHEEP_ARRIVES).count(), 4);
    }

    #[test]
    fn old_saves_load_with_an_empty_barn() {
        assert_eq!(serde_json::from_str::<Barn>("{}").unwrap(), Barn::default());
    }
}
