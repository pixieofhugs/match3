//! The Kitchen (#434): ingredients become dishes on paid focus minutes, the one clock (#443). A pot takes a recipe's
//! ingredients from the pantry (the garden's food and the Barn's goods) and one amber rune for the fire; a mix that
//! matches no recipe can't cook. The first time a recipe is set it is logged in the recipe book. A finished pot waits
//! with nothing lost; collecting it puts one dish in the dish store. Golden ingredients, the special dish and perfect
//! dishes wait for #447.
use crate::barn::{Animal, Barn};
use crate::garden::{Garden, Species};
use crate::xp::{unlocked, Unlock};
use serde::{Deserialize, Serialize};

/// Amber mana, the fire under a pot (GEMS order: rose, amber, ...).
pub const AMBER: u8 = 1;
/// Amber runes one pot costs.
pub const FIRE_COST: u32 = 1;
/// Focus minutes by how many ingredients go in (#453's defaults sheet): a snack is ready at once.
pub const SNACK_MIN: u32 = 0;
pub const DISH2_MIN: u32 = 10;
pub const DISH3_MIN: u32 = 25;
/// Burners when the Kitchen wakes; each `Unlock::Burner` adds one, up to `MAX_BURNERS`.
pub const START_BURNERS: usize = 2;
pub const MAX_BURNERS: usize = 3;

/// One thing a pot can take: a harvested plant or a Barn good (an egg, milk or honey).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ingredient {
    Plant(Species),
    Barn(Animal),
}

impl Ingredient {
    pub fn name(self) -> &'static str {
        match self {
            Ingredient::Plant(s) => s.name(),
            Ingredient::Barn(a) => a.makes(),
        }
    }
    /// How many the pantry holds.
    pub fn held(self, g: &Garden, b: &Barn) -> u32 {
        match self {
            Ingredient::Plant(s) => g.food.iter().filter(|&&f| f == s).count() as u32,
            Ingredient::Barn(a) => b.pantry[a as usize],
        }
    }
    fn spend(self, g: &mut Garden, b: &mut Barn) {
        match self {
            Ingredient::Plant(s) => _ = g.food.iter().position(|&f| f == s).map(|i| g.food.remove(i)),
            Ingredient::Barn(a) => b.pantry[a as usize] -= 1,
        }
    }
}

/// What stops a recipe being set: the first ingredient the pantry has none of, else the amber for the fire.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    Ingredient(Ingredient),
    Amber,
}

/// A dish's flavour; the heart gift (#436) will read it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flavour {
    Sweet,
    Hearty,
    Spicy,
    Bright,
    Cozy,
    Sparkly,
}

impl Flavour {
    pub fn name(self) -> &'static str {
        ["sweet", "hearty", "spicy", "bright", "cozy", "sparkly"][self as usize]
    }
}

/// The twelve dishes, one picture each in app/art/kitchen/ (beside the perfect-dish overlay). `Dish::ALL` is the recipe book's order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dish {
    PumpkinSoup,
    CornChowder,
    Omelette,
    Pancakes,
    Shortcake,
    PeachTart,
    KaleSalad,
    MushroomStew,
    NoodleBowl,
    GlowcapJelly,
    DragonfruitBowl,
    Punch,
}

const EGG: Ingredient = Ingredient::Barn(Animal::Hen);
const MILK: Ingredient = Ingredient::Barn(Animal::Cow);
const HONEY: Ingredient = Ingredient::Barn(Animal::Bees);

impl Dish {
    pub const ALL: [Dish; 12] = {
        use Dish::*;
        [PumpkinSoup, CornChowder, Omelette, Pancakes, Shortcake, PeachTart, KaleSalad, MushroomStew, NoodleBowl, GlowcapJelly, DragonfruitBowl, Punch]
    };

    /// (name, ingredients, flavour): the recipe table.
    #[rustfmt::skip]
    pub fn recipe(self) -> (&'static str, &'static [Ingredient], Flavour) {
        use {Dish::*, Flavour::*, Ingredient::Plant, Species::*};
        match self {
            PumpkinSoup => ("pumpkin soup", &[Plant(Pumpkin), MILK], Cozy),
            CornChowder => ("corn chowder", &[Plant(Corn), MILK], Hearty),
            Omelette => ("omelette", &[EGG, Plant(Tomato)], Hearty),
            Pancakes => ("pancakes", &[EGG, MILK, Plant(Cherry)], Sweet),
            Shortcake => ("shortcake", &[Plant(Strawberry), EGG, MILK], Sweet),
            PeachTart => ("peach tart", &[Plant(Peach), EGG, HONEY], Sweet),
            KaleSalad => ("kale salad", &[Plant(Kale), Plant(Edamame), Plant(BokChoy)], Bright),
            MushroomStew => ("mushroom stew", &[Plant(Button), Plant(Chanterelle), MILK], Cozy),
            NoodleBowl => ("noodle bowl", &[Plant(BokChoy), Plant(Enoki), EGG], Spicy),
            GlowcapJelly => ("glowcap jelly", &[Plant(Glowcap), HONEY], Sparkly),
            DragonfruitBowl => ("dragonfruit bowl", &[Plant(Strawberry), Plant(Blueberry)], Sparkly),
            Punch => ("punch", &[Plant(Watermelon)], Bright),
        }
    }
    pub fn name(self) -> &'static str {
        self.recipe().0
    }
    pub fn ingredients(self) -> &'static [Ingredient] {
        self.recipe().1
    }
    pub fn flavour(self) -> Flavour {
        self.recipe().2
    }
    /// Focus minutes it cooks for.
    pub fn minutes(self) -> u32 {
        minutes_for(self.ingredients().len())
    }
    /// Every ingredient can be had at player `level` (#855): its seed opens or its animal has arrived. The recipe
    /// book shows such a recipe's ingredients before it is found.
    pub fn open(self, level: u32) -> bool {
        self.ingredients().iter().all(|&i| match i {
            Ingredient::Plant(s) => crate::xp::seed_open(s, level),
            Ingredient::Barn(a) => level >= a.arrives(),
        })
    }
    /// The recipe `mix` makes, in any order; None when it matches none.
    pub fn of(mix: &[Ingredient]) -> Option<Dish> {
        Dish::ALL.into_iter().find(|d| {
            let r = d.ingredients();
            mix.len() == r.len() && r.iter().all(|i| mix.iter().filter(|&x| x == i).count() == 1)
        })
    }
}

const _: () = {
    let mut i = 0;
    while i < Dish::ALL.len() {
        assert!(Dish::ALL[i] as usize == i, "Dish::ALL must list every dish in declaration order");
        i += 1;
    }
};

/// Focus minutes a pot of `n` ingredients cooks for.
pub fn minutes_for(n: usize) -> u32 {
    match n {
        0 | 1 => SNACK_MIN,
        2 => DISH2_MIN,
        _ => DISH3_MIN,
    }
}

/// The level the Kitchen wakes at, from `xp::UNLOCKS`.
pub fn wakes() -> u32 {
    crate::xp::level_of(Unlock::Place("kitchen")).expect("the kitchen has an unlock row")
}

/// Burners lit at player `level`.
pub fn burners(level: u32) -> usize {
    (START_BURNERS + unlocked(level).iter().filter(|r| r.1 == Unlock::Burner).count()).min(MAX_BURNERS)
}

/// One burner's pot. A missing field reads as empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Burner {
    pub dish: Option<Dish>,
    /// Focus minutes cooked, up to the dish's `minutes`.
    pub done_min: u32,
}

/// The burners, the recipe book (found dishes, oldest first) and the dish store (by `Dish::ALL`). Old saves have none.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kitchen {
    #[serde(deserialize_with = "crate::lenient")]
    pub burners: [Burner; MAX_BURNERS],
    pub book: Vec<Dish>,
    #[serde(deserialize_with = "crate::lenient")]
    pub dishes: [u32; 12],
    /// How many recipes the book has shown her: those past it wear "new!".
    pub seen: usize,
}

impl Kitchen {
    /// The `seen` a visit to the book draws "new!" from: `shown` if this visit already began, else the old `seen`
    /// (and the whole book is marked seen, so the next visit shows nothing new).
    pub fn visit_book(&mut self, shown: Option<usize>) -> usize {
        shown.unwrap_or_else(|| std::mem::replace(&mut self.seen, self.book.len()))
    }

    /// Whether `d` was found since the `seen` of this visit.
    pub fn is_new(&self, d: Dish, seen: usize) -> bool {
        self.book.iter().position(|&b| b == d).is_some_and(|n| n >= seen)
    }

    /// Focus minutes burner `i` still needs: None when it is empty, 0 when dinner's ready.
    pub fn left(&self, i: usize) -> Option<u32> {
        let b = self.burners[i];
        b.dish.map(|d| d.minutes().saturating_sub(b.done_min))
    }

    pub fn ready(&self, i: usize) -> bool {
        self.left(i) == Some(0)
    }

    /// The first empty burner lit at `level`.
    pub fn free(&self, level: u32) -> Option<usize> {
        (0..burners(level)).find(|&i| self.burners[i].dish.is_none())
    }

    /// What `d` is still missing from the pantry and the amber: None when she can cook it now.
    pub fn lacking(d: Dish, g: &Garden, b: &Barn) -> Option<Lack> {
        match d.ingredients().iter().find(|i| i.held(g, b) == 0) {
            Some(&i) => Some(Lack::Ingredient(i)),
            None => (g.mana[AMBER as usize] < FIRE_COST).then_some(Lack::Amber),
        }
    }

    /// Whether the pantry and the amber can pay for `d`.
    pub fn can_pay(d: Dish, g: &Garden, b: &Barn) -> bool {
        Kitchen::lacking(d, g, b).is_none()
    }

    /// The recipes in her book she can cook right now, in book order.
    pub fn cookable(&self, g: &Garden, b: &Barn) -> Vec<Dish> {
        Dish::ALL.into_iter().filter(|d| self.book.contains(d) && Kitchen::can_pay(*d, g, b)).collect()
    }

    /// Sets `d` on burner `i`, spending its ingredients and `FIRE_COST` amber. Some(true) when it is a new recipe,
    /// logged in the book now. None (nothing spent) before the Kitchen wakes, on a burner not lit at `level` or already
    /// cooking, or without the ingredients or the amber.
    pub fn set(&mut self, i: usize, d: Dish, g: &mut Garden, b: &mut Barn, level: u32) -> Option<bool> {
        if level < wakes() || i >= burners(level) || self.burners[i].dish.is_some() || !Kitchen::can_pay(d, g, b) {
            return None;
        }
        g.mana[AMBER as usize] -= FIRE_COST;
        d.ingredients().iter().for_each(|x| x.spend(g, b));
        self.burners[i] = Burner { dish: Some(d), done_min: 0 };
        let new = !self.book.contains(&d);
        if new {
            self.book.push(d);
        }
        Some(new)
    }

    /// A settled session's paid minutes: every pot cooks toward its dish's minutes.
    pub fn credit(&mut self, min: u32) {
        for b in self.burners.iter_mut() {
            if let Some(d) = b.dish {
                b.done_min = b.done_min.saturating_add(min).min(d.minutes());
            }
        }
    }

    /// Puts burner `i`'s finished dish in the dish store and clears the burner. None unless dinner's ready.
    pub fn collect(&mut self, i: usize) -> Option<Dish> {
        let d = self.burners[i].dish.filter(|_| self.ready(i))?;
        self.burners[i] = Burner::default();
        self.dishes[d as usize] += 1;
        Some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::Species::*;
    use Ingredient::Plant;

    /// An awake kitchen with a pantry for pumpkin soup and shortcake, and two amber runes.
    fn stocked() -> (Kitchen, Garden, Barn) {
        let g = Garden { food: vec![Pumpkin, Strawberry, Kale], mana: [0, 2, 0, 0, 0, 0], ..Default::default() };
        let b = Barn { pantry: [1, 2, 0, 0], ..Default::default() };
        (Kitchen::default(), g, b)
    }

    /// #585: the Kitchen must not wake before any pot can work.
    #[test]
    fn a_recipe_opens_once_its_inputs_can_be_had() {
        assert!(Dish::KaleSalad.open(1) && Dish::DragonfruitBowl.open(1), "start seeds only");
        assert!(!Dish::Omelette.open(2) && Dish::Omelette.open(3), "the hen and tomato come together (#855)");
        assert!(!Dish::PumpkinSoup.open(3) && Dish::PumpkinSoup.open(4), "milk waits for the cow");
        assert!(Dish::ALL.iter().all(|d| d.open(20)));
    }

    #[test]
    fn a_recipe_is_cookable_the_level_the_kitchen_wakes() {
        let level = wakes();
        let open = |i: &Ingredient| match *i {
            Ingredient::Plant(s) => crate::xp::seed_open(s, level),
            Ingredient::Barn(a) => crate::xp::unlocked(level).iter().any(|r| r.1 == crate::xp::Unlock::Animal(a)),
        };
        assert!(Dish::ALL.iter().any(|d| d.ingredients().iter().all(open)), "no recipe is cookable at level {level}");
    }

    #[test]
    fn the_recipe_table_is_twelve_distinct_mixes_from_the_pantrys_food() {
        for d in Dish::ALL {
            assert_eq!(Dish::of(d.ingredients()), Some(d), "{} is its own recipe", d.name());
            let mut rev = d.ingredients().to_vec();
            rev.reverse();
            assert_eq!(Dish::of(&rev), Some(d), "order doesn't matter");
            assert!((1..=3).contains(&d.ingredients().len()));
            for i in d.ingredients() {
                if let Ingredient::Plant(s) = i {
                    assert!(!matches!(s.info().1, crate::garden::Category::Flowers | crate::garden::Category::Carnivorous), "{}", d.name());
                }
                assert_ne!(*i, Ingredient::Barn(Animal::Sheep), "wool isn't food");
            }
        }
        assert_eq!(Dish::of(&[Plant(Pumpkin), Plant(Pumpkin)]), None);
        assert_eq!(Dish::of(&[Plant(Pumpkin), MILK, EGG]), None, "an extra ingredient is a different mix");
        assert_eq!([Dish::Punch.minutes(), Dish::PumpkinSoup.minutes(), Dish::Shortcake.minutes()], [SNACK_MIN, DISH2_MIN, DISH3_MIN]);
        assert_eq!([SNACK_MIN, DISH2_MIN, DISH3_MIN], [0, 10, 25], "#453's sheet");
    }

    #[test]
    fn setting_a_pot_spends_its_ingredients_and_one_amber_and_cooks_on_paid_minutes() {
        let (mut k, mut g, mut b) = stocked();
        let lv = wakes();
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, lv - 1), None, "asleep");
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, lv), Some(true));
        assert_eq!((g.food.clone(), b.pantry, g.mana[AMBER as usize]), (vec![Strawberry, Kale], [1, 1, 0, 0], 1));
        assert_eq!(k.set(0, Dish::Shortcake, &mut g, &mut b, lv), None, "already cooking");
        assert_eq!(k.left(0), Some(DISH2_MIN));
        k.credit(DISH2_MIN - 1);
        assert!(!k.ready(0));
        k.credit(30);
        assert!(k.ready(0));
        assert_eq!(k.burners[0].done_min, DISH2_MIN, "nothing carries past ready");
    }

    #[test]
    fn lacking_names_the_first_missing_thing_and_cookable_lists_known_recipes_she_can_pay() {
        let (mut k, mut g, b) = stocked();
        assert_eq!(Kitchen::lacking(Dish::PumpkinSoup, &g, &b), None);
        assert_eq!(Kitchen::lacking(Dish::Omelette, &g, &b), Some(Lack::Ingredient(Plant(Tomato))));
        let dry = Barn::default();
        assert_eq!(Kitchen::lacking(Dish::PumpkinSoup, &g, &dry), Some(Lack::Ingredient(MILK)));
        g.mana[AMBER as usize] = 0;
        assert_eq!(Kitchen::lacking(Dish::PumpkinSoup, &g, &b), Some(Lack::Amber));
        g.mana[AMBER as usize] = 2;
        assert!(k.cookable(&g, &b).is_empty(), "unfound recipes aren't offered");
        k.book = vec![Dish::Omelette, Dish::Shortcake, Dish::PumpkinSoup];
        assert_eq!(k.cookable(&g, &b), [Dish::PumpkinSoup, Dish::Shortcake], "book order, and only what she can pay");
    }

    #[test]
    fn a_pot_needs_every_ingredient_the_amber_and_a_lit_burner() {
        let (mut k, mut g, mut b) = stocked();
        let lv = wakes();
        let before = (g.clone(), b.clone());
        assert_eq!(k.set(0, Dish::Omelette, &mut g, &mut b, lv), None, "no tomato");
        assert_eq!(k.set(2, Dish::PumpkinSoup, &mut g, &mut b, lv), None, "the 3rd burner sleeps");
        g.mana[AMBER as usize] = 0;
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, lv), None, "no amber");
        g.mana[AMBER as usize] = 2;
        assert_eq!((g, b), before, "nothing spent");
        assert_eq!(burners(lv), START_BURNERS);
        assert_eq!(burners(crate::xp::level_of(Unlock::Burner).unwrap()), MAX_BURNERS);
    }

    #[test]
    fn a_new_recipe_logs_when_the_pot_is_set_and_only_once() {
        let (mut k, mut g, mut b) = stocked();
        g.food.push(Pumpkin);
        b.pantry[1] += 1;
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, 99), Some(true));
        assert_eq!(k.book, [Dish::PumpkinSoup], "logged before it cooks");
        assert_eq!(k.set(1, Dish::PumpkinSoup, &mut g, &mut b, 99), Some(false), "known now");
        assert_eq!(k.book, [Dish::PumpkinSoup]);
    }

    #[test]
    fn collecting_gives_exactly_one_dish_and_frees_the_burner() {
        let (mut k, mut g, mut b) = stocked();
        k.set(1, Dish::Shortcake, &mut g, &mut b, 99);
        assert_eq!(k.collect(1), None, "still cooking");
        k.credit(DISH3_MIN);
        assert_eq!(k.collect(1), Some(Dish::Shortcake));
        assert_eq!(k.dishes.iter().sum::<u32>(), 1);
        assert_eq!(k.dishes[Dish::Shortcake as usize], 1);
        assert_eq!((k.burners[1], k.collect(1)), (Burner::default(), None), "once");
        assert_eq!(k.free(99), Some(0));
    }

    #[test]
    fn a_snack_is_ready_the_moment_it_is_set() {
        let mut k = Kitchen::default();
        let (mut g, mut b) = (Garden { food: vec![Watermelon], mana: [0, 1, 0, 0, 0, 0], ..Default::default() }, Barn::default());
        assert_eq!(k.set(0, Dish::Punch, &mut g, &mut b, 99), Some(true));
        assert_eq!(k.collect(0), Some(Dish::Punch));
    }

    #[test]
    fn the_one_tap_set_from_the_book_uses_the_next_free_burner() {
        let (mut k, mut g, mut b) = stocked();
        g.food.push(Pumpkin);
        b.pantry[1] += 1;
        k.set(0, Dish::PumpkinSoup, &mut g, &mut b, 99);
        let i = k.free(99).unwrap();
        assert_eq!(i, 1);
        assert_eq!(k.set(i, Dish::PumpkinSoup, &mut g, &mut b, 99), Some(false));
        assert_eq!(k.free(wakes()), None, "both lit burners busy");
    }

    #[test]
    fn the_book_and_the_pots_survive_a_restart() {
        let mut s = crate::Save::new();
        (s.garden.food, s.barn.pantry[1], s.garden.mana[AMBER as usize]) = (vec![Pumpkin], 1, 1);
        assert_eq!(s.kitchen.set(0, Dish::PumpkinSoup, &mut s.garden, &mut s.barn, wakes()), Some(true));
        let back = crate::Save::from_json(&s.to_json()).unwrap();
        assert_eq!((back.kitchen.book.clone(), back.kitchen.left(0)), (vec![Dish::PumpkinSoup], Some(DISH2_MIN)));
        assert_eq!(back.kitchen, s.kitchen);
    }

    #[test]
    fn new_clears_after_one_visit_to_the_book() {
        let mut k = Kitchen { book: vec![Dish::Punch], ..Default::default() };
        // enter: the punch is new this visit, and stays so while the visit lasts
        let seen = k.visit_book(None);
        assert!(k.is_new(Dish::Punch, seen));
        assert_eq!(k.visit_book(Some(seen)), seen);
        // leave, cook a second recipe, re-enter: only the new one is new
        k.book.push(Dish::NoodleBowl);
        let seen = k.visit_book(None);
        assert!(!k.is_new(Dish::Punch, seen) && k.is_new(Dish::NoodleBowl, seen));
        // and one more visit clears it
        let seen = k.visit_book(None);
        assert!(!k.is_new(Dish::NoodleBowl, seen));
        assert_eq!(serde_json::from_str::<Kitchen>("{}").unwrap().seen, 0);
    }

    #[test]
    fn old_saves_load_with_an_empty_kitchen() {
        assert_eq!(serde_json::from_str::<Kitchen>("{}").unwrap(), Kitchen::default());
        let k = Kitchen { book: vec![Dish::Punch, Dish::NoodleBowl], dishes: [1; 12], ..Default::default() };
        assert_eq!(serde_json::from_str::<Kitchen>(&serde_json::to_string(&k).unwrap()).unwrap(), k);
    }
}
