//! The Kitchen (#434): ingredients become dishes on paid focus minutes, the one clock (#443). A pot takes a recipe's
//! ingredients from the pantry (the garden's food and the Barn's goods) and amber runes for the fire (by dish size); a mix of 2 or
//! more that matches no recipe still cooks, as a fallback dish (#866). The first time a named recipe is set it is logged
//! in the recipe book. A finished pot waits
//! with nothing lost; collecting it puts one dish in the dish store. Golden ingredients, the special dish and perfect
//! dishes wait for #447.
use crate::barn::{Animal, Barn};
use crate::garden::{Category, Garden, Species};
use crate::xp::{unlocked, Unlock};
use serde::{Deserialize, Serialize};

pub use crate::garden::AMBER;
/// Amber runes a pot of `n` ingredients costs to light (#1548): a simple dish 2, a pair 3, a big one (3+) 4.
/// A perfect dish's +2 waits for #447.
pub fn fire_cost(n: usize) -> u32 {
    match n {
        0 | 1 => 2,
        2 => 3,
        _ => 4,
    }
}
/// Focus minutes by how many ingredients go in (#453's defaults sheet): a snack is ready at once.
pub const SNACK_MIN: u32 = 0;
pub const DISH2_MIN: u32 = 10;
pub const DISH3_MIN: u32 = 25;
/// Burners when the Kitchen wakes; each `Unlock::Burner` adds one, up to `MAX_BURNERS`.
pub const START_BURNERS: usize = 2;
pub const MAX_BURNERS: usize = 3;

/// One thing a pot can take: a harvested plant or a Barn good (an egg, milk or honey).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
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
    /// The amber the pot costs.
    Amber(u32),
}

/// A dish's flavour; it leans which charm the heart gift is (#436).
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

/// The 42 named dishes, then the 4 fallbacks. The first twelve keep their order, as a save's `dishes` is by index. Those
/// twelve have a picture each in app/art/kitchen/; the rest draw as their ingredients on a plate until #442's art lands.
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
    KaleChips,
    SweetCorn,
    BerryBowl,
    CornMuffins,
    StrawberryKaleSalad,
    GardenFritters,
    SaltedEdamame,
    StirFry,
    Succotash,
    GreenSoup,
    CornPudding,
    RoastedPumpkin,
    PumpkinBread,
    TomatoSalad,
    EggFriedGreens,
    BerryMilkshake,
    CherryCrumble,
    PeachYogurt,
    PeachCrumble,
    HoneyCornbread,
    MelonBerryCup,
    MushroomOmelette,
    SpicyEnoki,
    CreamyMorels,
    ChanterelleScramble,
    AutumnRoast,
    DragonSmoothie,
    ToadstoolCandy,
    ToadstoolTart,
    StarlightPie,
    FruitCup,
    VeggieSoup,
    MushroomSkewer,
    CozyMess,
}

const EGG: Ingredient = Ingredient::Barn(Animal::Hen);
const MILK: Ingredient = Ingredient::Barn(Animal::Cow);
const HONEY: Ingredient = Ingredient::Barn(Animal::Bees);

impl Dish {
    /// The dish store's order: the named recipes, then the fallbacks.
    pub const ALL: [Dish; 46] = {
        use Dish::*;
        [
            PumpkinSoup, CornChowder, Omelette, Pancakes, Shortcake, PeachTart, KaleSalad, MushroomStew, NoodleBowl, GlowcapJelly, DragonfruitBowl, Punch, KaleChips, SweetCorn, BerryBowl, CornMuffins, StrawberryKaleSalad, GardenFritters, SaltedEdamame, StirFry, Succotash, GreenSoup, CornPudding, RoastedPumpkin, PumpkinBread, TomatoSalad, EggFriedGreens, BerryMilkshake, CherryCrumble, PeachYogurt, PeachCrumble, HoneyCornbread, MelonBerryCup, MushroomOmelette, SpicyEnoki, CreamyMorels, ChanterelleScramble, AutumnRoast, DragonSmoothie, ToadstoolCandy, ToadstoolTart, StarlightPie,
            FruitCup, VeggieSoup, MushroomSkewer, CozyMess,
        ]
    };
    /// The 42 recipes the book lists: `ALL` without the fallbacks.
    pub const NAMED: [Dish; 42] = {
        let mut n = [Dish::PumpkinSoup; 42];
        let mut i = 0;
        while i < 42 {
            n[i] = Dish::ALL[i];
            i += 1;
        }
        n
    };

    /// (name, ingredients, flavour): the recipe table. A fallback has no fixed ingredients: its pot takes the mix that made it.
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
            DragonfruitBowl => ("dragonfruit bowl", &[Plant(Dragonfruit), Plant(Strawberry), Plant(Blueberry)], Sparkly),
            Punch => ("punch", &[Plant(Watermelon)], Bright),
            KaleChips => ("kale chips", &[Plant(Kale)], Bright),
            SweetCorn => ("sweet corn", &[Plant(Corn)], Sweet),
            BerryBowl => ("berry bowl", &[Plant(Strawberry), Plant(Blueberry)], Sweet),
            CornMuffins => ("corn muffins", &[Plant(Corn), Plant(Blueberry)], Sweet),
            StrawberryKaleSalad => ("strawberry kale salad", &[Plant(Kale), Plant(Strawberry)], Bright),
            GardenFritters => ("garden fritters", &[Plant(Corn), Plant(Kale)], Hearty),
            SaltedEdamame => ("salted edamame", &[Plant(Edamame)], Bright),
            StirFry => ("stir-fry", &[Plant(BokChoy), Plant(Corn)], Spicy),
            Succotash => ("succotash", &[Plant(Edamame), Plant(Corn)], Hearty),
            GreenSoup => ("green soup", &[Plant(BokChoy), Plant(Kale)], Cozy),
            CornPudding => ("corn pudding", &[Plant(Corn), EGG], Cozy),
            RoastedPumpkin => ("roasted pumpkin", &[Plant(Pumpkin)], Cozy),
            PumpkinBread => ("pumpkin bread", &[Plant(Pumpkin), EGG], Cozy),
            TomatoSalad => ("tomato salad", &[Plant(Tomato), Plant(Kale)], Bright),
            EggFriedGreens => ("egg fried greens", &[EGG, Plant(BokChoy)], Hearty),
            BerryMilkshake => ("berry milkshake", &[Plant(Blueberry), MILK], Sweet),
            CherryCrumble => ("cherry crumble", &[Plant(Cherry), Plant(Corn)], Sweet),
            PeachYogurt => ("peach yogurt", &[Plant(Peach), MILK], Sweet),
            PeachCrumble => ("peach crumble", &[Plant(Peach), Plant(Corn)], Sweet),
            HoneyCornbread => ("honey cornbread", &[Plant(Corn), HONEY], Sweet),
            MelonBerryCup => ("melon berry cup", &[Plant(Watermelon), Plant(Blueberry)], Bright),
            MushroomOmelette => ("mushroom omelette", &[Plant(Button), EGG], Hearty),
            SpicyEnoki => ("spicy enoki", &[Plant(Enoki), Plant(Tomato)], Spicy),
            CreamyMorels => ("creamy morels", &[Plant(Morel), MILK], Cozy),
            ChanterelleScramble => ("chanterelle scramble", &[Plant(Chanterelle), EGG], Hearty),
            AutumnRoast => ("autumn roast", &[Plant(Morel), Plant(Pumpkin)], Hearty),
            DragonSmoothie => ("dragon smoothie", &[Plant(Dragonfruit), MILK], Sparkly),
            ToadstoolCandy => ("toadstool candy", &[Plant(Toadstool), HONEY], Sparkly),
            ToadstoolTart => ("toadstool tart", &[Plant(Toadstool), EGG, MILK], Sparkly),
            StarlightPie => ("starlight pie", &[Plant(Glowcap), Plant(Blueberry), EGG], Sparkly),
            FruitCup => ("fruit cup", &[], Sweet),
            VeggieSoup => ("veggie soup", &[], Cozy),
            MushroomSkewer => ("sautéed mushrooms", &[], Hearty),
            CozyMess => ("a confounding concoction", &[], Cozy),
        }
    }
    /// A fallback: what a mix of 2 or more that is no recipe cooks as.
    pub fn is_fallback(self) -> bool {
        self as usize >= Dish::NAMED.len()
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
        // a fallback's pot doesn't remember its size, so every one takes a pair's time
        if self.is_fallback() { DISH2_MIN } else { minutes_for(self.ingredients().len()) }
    }
    /// Every ingredient can be had at player `level` (#855): its seed opens (a mushroom once the `caves` are built) or its
    /// animal lives in `barn` (#448), None while the Barn is unbuilt (`Save::built_barn`). The recipe book shows such a
    /// recipe's ingredients before it is found.
    pub fn open(self, level: u32, barn: Option<&Barn>, caves: bool) -> bool {
        self.ingredients().iter().all(|&i| match i {
            Ingredient::Plant(s) => crate::xp::seed_open(s, level, caves),
            Ingredient::Barn(a) => barn.is_some_and(|b| b.here(a, level)),
        })
    }
    /// What `mix` cooks, in any order: its recipe, else (for 2 or more) a fallback by what most of it is: fruit, veggies,
    /// mushrooms, or a confounding concoction. A named recipe always wins. None for an empty mix or a lone ingredient that is no snack.
    pub fn of(mix: &[Ingredient]) -> Option<Dish> {
        let named = Dish::NAMED.into_iter().find(|d| {
            let r = d.ingredients();
            mix.len() == r.len() && r.iter().all(|i| mix.iter().filter(|&x| x == i).count() == 1)
        });
        named.or_else(|| {
            let most = |c: Category| mix.iter().filter(|i| matches!(i, Ingredient::Plant(s) if s.info().1 == c)).count() * 2 > mix.len();
            (mix.len() >= 2).then(|| match () {
                _ if most(Category::Fruits) => Dish::FruitCup,
                _ if most(Category::Veggies) => Dish::VeggieSoup,
                _ if most(Category::Mushrooms) => Dish::MushroomSkewer,
                _ => Dish::CozyMess,
            })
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
    crate::xp::level_of(Unlock::Place(crate::xp::Place::Kitchen)).expect("the kitchen has an unlock row")
}

/// Burners lit at player `level`.
pub fn burners(level: u32) -> usize {
    (START_BURNERS + unlocked(level).iter().filter(|r| r.1 == Unlock::Burner).count()).min(MAX_BURNERS)
}

fn is_bare(m: &[Option<Ingredient>; 3]) -> bool {
    m.iter().all(Option::is_none)
}

/// One burner's pot. A missing field reads as empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Burner {
    pub dish: Option<Dish>,
    /// Focus minutes cooked, up to the dish's `minutes`.
    pub done_min: u32,
    /// What went in a fallback pot (#1285), so its dinner shows the real ingredients; empty for a named recipe.
    #[serde(skip_serializing_if = "is_bare")]
    pub mix: [Option<Ingredient>; 3],
}

/// How many of each dish she holds, by `Dish::ALL`. An old save's shorter list (12 dishes then) pads with zeros; a longer one
/// is an error, as `lenient` does. (A newtype as serde has no `Default` or `Serialize` for arrays this long.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Dishes(pub [u32; Dish::ALL.len()]);

impl Default for Dishes {
    fn default() -> Self {
        Dishes([0; Dish::ALL.len()])
    }
}

impl std::ops::Deref for Dishes {
    type Target = [u32; Dish::ALL.len()];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Dishes {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Serialize for Dishes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(s)
    }
}

impl<'de> Deserialize<'de> for Dishes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        crate::lenient::<D, u32, { Dish::ALL.len() }>(d).map(Dishes)
    }
}

/// The burners, the recipe book (found dishes, oldest first) and the dish store (by `Dish::ALL`). Old saves have none.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kitchen {
    #[serde(deserialize_with = "crate::lenient")]
    pub burners: [Burner; MAX_BURNERS],
    pub book: Vec<Dish>,
    pub dishes: Dishes,
    /// How many recipes the book has shown her: those past it wear "new!".
    pub seen: usize,
    /// Crops whose first harvest has taught a recipe, and the recipes taught (#866): the book shows these recipes' ingredients.
    pub revealed_crops: Vec<Species>,
    pub revealed: Vec<Dish>,
    /// Whether she has ever collected a dish: the first one rolls her wish (#1488). Old saves count as not yet.
    pub collected: bool,
}

impl Kitchen {
    /// The recipe the first harvest of `s` reveals (#866): none once `s` has taught one. Else a recipe with `s` in it that is open
    /// at `level` and neither found nor already revealed; one whose other ingredients are all `held` comes first, a snack last.
    pub fn reveal_for(&self, s: Species, level: u32, barn: Option<&Barn>, caves: bool, held: impl Fn(Ingredient) -> bool) -> Option<Dish> {
        let uses = |d: &Dish| d.ingredients().contains(&Ingredient::Plant(s));
        let fresh = |d: &Dish| !self.book.contains(d) && !self.revealed.contains(d) && d.open(level, barn, caves);
        let rank = |d: &Dish| (d.ingredients().len() < 2, !d.ingredients().iter().all(|&i| i == Ingredient::Plant(s) || held(i)));
        if self.revealed_crops.contains(&s) {
            return None;
        }
        Dish::NAMED.into_iter().filter(|d| uses(d) && fresh(d)).min_by_key(rank)
    }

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
        Kitchen::lacking_mix(d.ingredients(), g, b)
    }

    /// `lacking` for a `mix`, which may hold one ingredient twice (a fallback's).
    pub fn lacking_mix(mix: &[Ingredient], g: &Garden, b: &Barn) -> Option<Lack> {
        match mix.iter().find(|&&i| i.held(g, b) < mix.iter().filter(|&&x| x == i).count() as u32) {
            Some(&i) => Some(Lack::Ingredient(i)),
            None => (g.mana[AMBER as usize] < fire_cost(mix.len())).then_some(Lack::Amber(fire_cost(mix.len()))),
        }
    }

    /// Whether the pantry and the amber can pay for `d`.
    pub fn can_pay(d: Dish, g: &Garden, b: &Barn) -> bool {
        Kitchen::lacking(d, g, b).is_none()
    }

    /// The recipes in her book she can cook right now, in book order.
    pub fn cookable(&self, g: &Garden, b: &Barn) -> Vec<Dish> {
        Dish::NAMED.into_iter().filter(|d| self.book.contains(d) && Kitchen::can_pay(*d, g, b)).collect()
    }

    /// Sets `d` on burner `i`, spending its ingredients and its `fire_cost` in amber. Some(true) when it is a new recipe,
    /// logged in the book now. None (nothing spent) before the Kitchen wakes, on a burner not lit at `level` or already
    /// cooking, or without the ingredients or the amber.
    pub fn set(&mut self, i: usize, d: Dish, g: &mut Garden, b: &mut Barn, level: u32) -> Option<bool> {
        self.set_mix(i, d, d.ingredients(), g, b, level)
    }

    /// `set` for what `mix` makes, `d`: it spends `mix` itself, so a fallback pot works. None unless `Dish::of(mix)` is `d`.
    /// A fallback is never logged in the book.
    pub fn set_mix(&mut self, i: usize, d: Dish, mix: &[Ingredient], g: &mut Garden, b: &mut Barn, level: u32) -> Option<bool> {
        let lit = level >= wakes() && i < burners(level) && self.burners[i].dish.is_none();
        if !lit || Dish::of(mix) != Some(d) || Kitchen::lacking_mix(mix, g, b).is_some() {
            return None;
        }
        g.mana[AMBER as usize] -= fire_cost(mix.len());
        mix.iter().for_each(|x| x.spend(g, b));
        let mut kept = [None; 3];
        if d.is_fallback() {
            mix.iter().take(3).enumerate().for_each(|(n, &x)| kept[n] = Some(x));
        }
        self.burners[i] = Burner { dish: Some(d), done_min: 0, mix: kept };
        let new = !d.is_fallback() && !self.book.contains(&d);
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
    /// A Barn whose every animal moved in the level it arrived.
    fn grown(l: u32) -> Barn {
        Barn { stages: Animal::ALL.map(|a| if l >= a.arrives() { crate::barn::Stage::Home } else { Default::default() }), ..Default::default() }
    }

    fn stocked() -> (Kitchen, Garden, Barn) {
        let g = Garden { food: vec![Pumpkin, Strawberry, Kale], mana: [0, 10, 0, 0, 0, 0], ..Default::default() };
        let b = Barn { pantry: [1, 2, 0, 0], ..Default::default() };
        (Kitchen::default(), g, b)
    }

    /// #585: the Kitchen must not wake before any pot can work.
    #[test]
    fn a_recipe_opens_once_its_inputs_can_be_had() {
        let open = |d: Dish, l: u32| d.open(l, Some(&grown(l)), true);
        assert!(open(Dish::BerryBowl, 1) && open(Dish::GardenFritters, 1), "start seeds only");
        assert!(!open(Dish::KaleSalad, 1) && open(Dish::KaleSalad, 2), "edamame and bok choy open with the Kitchen");
        assert!(!open(Dish::Omelette, 2) && open(Dish::Omelette, 3), "the hen and tomato come together (#855)");
        assert!(!open(Dish::PumpkinSoup, 3) && open(Dish::PumpkinSoup, 4), "milk waits for the cow");
        assert!(Dish::NAMED.iter().all(|d| open(*d, 20)));
        assert!(Dish::Omelette.open(20, Some(&Barn::default()), true), "the hen comes with the Barn");
        assert!(!Dish::PumpkinSoup.open(20, Some(&Barn::default()), true), "milk waits for the cow's stall to be built and moved into (#448)");
    }

    #[test]
    fn a_recipe_is_cookable_the_level_the_kitchen_wakes() {
        let level = wakes();
        let open = |i: &Ingredient| match *i {
            Ingredient::Plant(s) => crate::xp::seed_open(s, level, true),
            Ingredient::Barn(a) => crate::xp::unlocked(level).iter().any(|r| r.1 == crate::xp::Unlock::Animal(a)),
        };
        assert!(Dish::ALL.iter().any(|d| d.ingredients().iter().all(open)), "no recipe is cookable at level {level}");
    }

    #[test]
    fn the_recipe_table_is_42_distinct_mixes_from_the_pantrys_food() {
        for d in Dish::NAMED {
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
        assert_eq!(Dish::of(&[Plant(Pumpkin), MILK, EGG]), Some(Dish::CozyMess), "an extra ingredient is a different mix");
        assert_eq!([Dish::Punch.minutes(), Dish::PumpkinSoup.minutes(), Dish::Shortcake.minutes()], [SNACK_MIN, DISH2_MIN, DISH3_MIN]);
        assert_eq!([SNACK_MIN, DISH2_MIN, DISH3_MIN], [0, 10, 25], "#453's sheet");
    }

    #[test]
    fn a_mix_that_is_no_recipe_cooks_as_a_fallback_and_a_named_recipe_wins() {
        let (strawberry, cherry, button, enoki) = (Plant(Strawberry), Plant(Cherry), Plant(Button), Plant(Enoki));
        assert_eq!(Dish::of(&[strawberry, cherry]), Some(Dish::FruitCup));
        assert_eq!(Dish::of(&[Plant(Corn), Plant(BokChoy), Plant(Kale)]), Some(Dish::VeggieSoup));
        assert_eq!(Dish::of(&[Plant(Pumpkin), Plant(Pumpkin)]), Some(Dish::VeggieSoup), "a doubled crop is no recipe");
        assert_eq!(Dish::of(&[button, enoki]), Some(Dish::MushroomSkewer));
        assert_eq!(Dish::of(&[strawberry, Plant(Corn)]), Some(Dish::CozyMess), "half and half is no majority");
        assert_eq!(Dish::of(&[strawberry, cherry, MILK, EGG]), Some(Dish::CozyMess));
        assert_eq!(Dish::of(&[strawberry, Plant(Blueberry)]), Some(Dish::BerryBowl), "a recipe beats a fruit cup");
        assert_eq!((Dish::of(&[]), Dish::of(&[strawberry])), (None, None), "one ingredient is a snack or nothing");
        let fb = [Dish::FruitCup, Dish::VeggieSoup, Dish::MushroomSkewer, Dish::CozyMess];
        assert!(fb.iter().all(|d| d.is_fallback() && d.ingredients().is_empty() && !Dish::NAMED.contains(d)));
        assert!(Dish::NAMED.iter().all(|d| !d.is_fallback()));
    }

    #[test]
    fn an_old_save_with_a_mushroom_skewer_loads_as_sauteed_mushrooms() {
        let old: Burner = serde_json::from_str(r#"{"dish":"mushroom_skewer","done_min":2}"#).unwrap();
        assert_eq!(old.dish, Some(Dish::MushroomSkewer));
        assert_eq!(Dish::MushroomSkewer.name(), "sautéed mushrooms");
        assert!(serde_json::to_string(&Dish::MushroomSkewer).unwrap().contains("mushroom_skewer"));
    }

    #[test]
    fn an_old_save_with_a_cozy_mess_still_loads_and_a_pot_keeps_its_mix() {
        let old: Burner = serde_json::from_str(r#"{"dish":"cozy_mess","done_min":2}"#).unwrap();
        assert_eq!((old.dish, old.mix), (Some(Dish::CozyMess), [None; 3]));
        let b = Burner { dish: Some(Dish::CozyMess), done_min: 0, mix: [Some(MILK), Some(Ingredient::Plant(Pumpkin)), None] };
        assert_eq!(serde_json::from_str::<Burner>(&serde_json::to_string(&b).unwrap()).unwrap(), b);
    }

    #[test]
    fn a_fallback_pot_spends_the_mix_and_stays_out_of_the_book() {
        let mut k = Kitchen::default();
        let mut g = Garden { food: vec![Strawberry, Cherry, Kale], mana: [0, 3, 0, 0, 0, 0], ..Default::default() };
        let mut b = Barn::default();
        let mix = [Plant(Strawberry), Plant(Cherry)];
        assert_eq!(k.set(0, Dish::FruitCup, &mut g, &mut b, 99), None, "no mix, no pot: it can't be set for free");
        assert_eq!(k.set_mix(0, Dish::CozyMess, &mix, &mut g, &mut b, 99), None, "the mix is a fruit cup");
        assert_eq!(k.set_mix(0, Dish::FruitCup, &[Plant(Cherry), Plant(Cherry)], &mut g, &mut b, 99), None, "only one cherry");
        assert_eq!(k.set_mix(0, Dish::FruitCup, &mix, &mut g, &mut b, 99), Some(false));
        assert_eq!((g.food.clone(), g.mana[AMBER as usize], k.book.is_empty()), (vec![Kale], 0, true));
        assert_eq!(k.left(0), Some(DISH2_MIN));
        k.credit(DISH2_MIN);
        assert_eq!(k.collect(0), Some(Dish::FruitCup));
        assert_eq!(k.dishes[Dish::FruitCup as usize], 1);
    }

    /// The checker's rule (design/research/recipe-web-check-2026-12-13.py): from the level an ingredient opens, at least 2
    /// dishes that use it are cookable then, so no new crop or animal arrives without something to cook it in.
    #[test]
    fn every_ingredient_sits_in_two_dishes_cookable_at_the_level_it_opens() {
        let level_of = |i: Ingredient| (1..=20).find(|&l| match i {
            Ingredient::Plant(s) => crate::xp::seed_open(s, l, true),
            Ingredient::Barn(a) => l >= a.arrives(),
        });
        let dish_level = |d: Dish| (1..=20).find(|&l| d.open(l, Some(&grown(l)), true)).unwrap();
        let mut ingredients: Vec<Ingredient> = Dish::NAMED.iter().flat_map(|d| d.ingredients()).copied().collect();
        ingredients.dedup_by_key(|i| i.name());
        for i in ingredients {
            let at = level_of(i).unwrap_or_else(|| panic!("{} never opens", i.name()));
            let uses: Vec<_> = Dish::NAMED.iter().filter(|d| d.ingredients().contains(&i) && dish_level(**d) == at).map(|d| d.name()).collect();
            assert!(uses.len() >= 2, "{} (level {at}) is weak: {uses:?}", i.name());
        }
        let at = |l| Dish::NAMED.iter().filter(|&&d| dish_level(d) <= l).count();
        assert_eq!((at(1), at(2)), (6, 11), "#866's table: every pair of the four commons is a dish");
    }

    #[test]
    fn setting_a_pot_spends_its_ingredients_and_one_amber_and_cooks_on_paid_minutes() {
        let (mut k, mut g, mut b) = stocked();
        let lv = wakes();
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, lv - 1), None, "asleep");
        assert_eq!(k.set(0, Dish::PumpkinSoup, &mut g, &mut b, lv), Some(true));
        assert_eq!((g.food.clone(), b.pantry, g.mana[AMBER as usize]), (vec![Strawberry, Kale], [1, 1, 0, 0], 7));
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
        assert_eq!(Kitchen::lacking(Dish::PumpkinSoup, &g, &b), Some(Lack::Amber(3)));
        g.mana[AMBER as usize] = 4;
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
        g.mana[AMBER as usize] = 10;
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
        let (mut g, mut b) = (Garden { food: vec![Watermelon], mana: [0, 2, 0, 0, 0, 0], ..Default::default() }, Barn::default());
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
        (s.garden.food, s.barn.pantry[1], s.garden.mana[AMBER as usize]) = (vec![Pumpkin], 1, 3);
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

    /// #866 grew the dish store from 12 to 46: a 12-long list from before it keeps each count on the same dish.
    #[test]
    fn a_save_from_when_there_were_twelve_dishes_keeps_its_counts() {
        let k: Kitchen = serde_json::from_str(r#"{"book":["pumpkin_soup","punch"],"dishes":[2,0,0,0,0,0,0,0,0,0,0,3]}"#).unwrap();
        assert_eq!((k.dishes[Dish::PumpkinSoup as usize], k.dishes[Dish::Punch as usize], k.dishes.iter().sum::<u32>()), (2, 3, 5));
        assert_eq!(k.book, [Dish::PumpkinSoup, Dish::Punch]);
        assert!(serde_json::from_str::<Kitchen>(&format!("{{\"dishes\":{:?}}}", [0; 47])).is_err(), "a newer build's longer list is left alone");
    }

    #[test]
    fn a_first_harvest_reveals_one_open_recipe_per_crop_and_never_twice() {
        let mut k = Kitchen::default();
        let none = |_: Ingredient| false;
        assert_eq!(k.reveal_for(Corn, 1, Some(&Barn::default()), true, none), Some(Dish::CornMuffins), "book order among equals");
        k.revealed_crops.push(Corn);
        assert_eq!(k.reveal_for(Corn, 1, Some(&Barn::default()), true, none), None, "a crop teaches once");
        k.revealed.push(Dish::CornMuffins);
        assert_eq!(k.reveal_for(Blueberry, 1, Some(&Barn::default()), true, none), Some(Dish::BerryBowl), "a taught recipe is not taught again");
        assert_eq!(k.reveal_for(Pumpkin, 1, Some(&Barn::default()), true, none), None, "nothing with pumpkin is open at level 1");
        k.book.push(Dish::BerryBowl);
        assert_eq!(k.reveal_for(Blueberry, 1, Some(&Barn::default()), true, none), None, "a found recipe is not taught");
    }

    #[test]
    fn the_reveal_prefers_a_partner_already_in_the_pantry() {
        let k = Kitchen::default();
        let held = |i: Ingredient| i == Plant(Kale);
        assert_eq!(k.reveal_for(Corn, 1, Some(&Barn::default()), true, held), Some(Dish::GardenFritters), "kale is in the pantry");
        assert_eq!(k.reveal_for(Corn, 1, Some(&Barn::default()), true, |_| false), Some(Dish::CornMuffins));
        assert_eq!(k.reveal_for(Watermelon, 5, Some(&Barn::default()), true, |_| false), Some(Dish::MelonBerryCup), "a partner beats the lone punch");
    }

    #[test]
    fn old_saves_load_with_an_empty_kitchen() {
        assert_eq!(serde_json::from_str::<Kitchen>("{}").unwrap(), Kitchen::default());
        let k = Kitchen { book: vec![Dish::Punch, Dish::NoodleBowl], dishes: Dishes([1; Dish::ALL.len()]), ..Default::default() };
        assert_eq!(serde_json::from_str::<Kitchen>(&serde_json::to_string(&k).unwrap()).unwrap(), k);
    }
}
