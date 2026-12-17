//! The garden (PRODUCT.md section 5): pots, the seed and mana inventory, and what a level pays into it.
//! The plant table is `Species`, transcribed from design/plants.md. Pure: rolls come in from the caller.
use serde::{Deserialize, Serialize};

/// Mana colours are the gem colours, in core's `COLOR_NAMES` order. Green grows plants, purple grows crystals.
pub const ROSE: u8 = 0;
pub const AMBER: u8 = 1;
pub const SUN: u8 = 2;
pub const GREEN: u8 = 3;
pub const SKY: u8 = 4;
pub const PURPLE: u8 = 5;
/// What the player calls each mana colour (GEMS order) and the resource itself. Every line that
/// names one is built from these (#383); app/tests/no_hardcoded_colour_names.rs enforces it.
pub const GEM_NAMES: [&str; 6] = ["rose", "amber", "sun", "mint", "sky", "violet"];
pub const MANA: &str = "mana";
/// What the player calls the cosmetic currency (#444), a placeholder: copy is built from this, never the literal word.
pub const STARSHINE_NAME: &str = "starshine";
pub fn name(colour: u8) -> &'static str {
    GEM_NAMES[colour as usize]
}
/// Mana one pour costs.
pub const POUR: u32 = 3;
/// Focused minutes a bud needs to bloom (the default session is this long).
pub const BLOOM_MIN: u32 = 25;
/// Green mana a watering costs, and the focused minutes it counts for (once per growth).
pub const WATER_COST: u32 = 1;
pub const WATER_MIN: u32 = 5;
/// Step-weighted gems of one colour that make one whole mana in the per-gem purse (#1247). Gems carry the pay: powers pay
/// only through their popped gems. Measured over levels 1-60 of `level_pay`: the purse alone averages 9.8 mana a win at 28
/// (17.4 at 17); the aimed finale (#1513) pays the leftover moves on top.
pub const GEMS_PER_MANA: u32 = 28;
/// The finale's clears (#1513) keep the rate the purse paid before #1611: only board matches pay at `GEMS_PER_MANA`.
pub const FINALE_GEMS_PER_MANA: u32 = 17;
/// A cascade step's gems count this much more per step after the first, up to `MAX_COMBO`.
const COMBO_STEP: f32 = 0.25;
const MAX_COMBO: f32 = 2.0;
/// A species missing from the herbarium is this many times likelier as a win's seed.
const NEW_WEIGHT: u64 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Veggies,
    Fruits,
    Mushrooms,
    Flowers,
    Carnivorous,
}

impl Category {
    /// Whether wins can pay any of this category's seeds at player `level` (`xp::UNLOCKS`).
    pub fn unlocked(self, level: u32) -> bool {
        Species::ALL.iter().any(|&s| s.info().1 == self && crate::xp::seed_open(s, level, true))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rarity {
    Common,
    Dewy,
    Starlit,
    Moonkissed,
}

impl Rarity {
    /// One tier up; moonkissed stays moonkissed.
    pub fn up(self) -> Rarity {
        [Rarity::Dewy, Rarity::Starlit, Rarity::Moonkissed, Rarity::Moonkissed][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["common", "dewy", "starlit", "moonkissed"][self as usize]
    }
    /// Green mana a seed of this rarity costs to plant (#1548): rarer costs more. Every other pour stays `POUR`.
    pub fn pour(self) -> u32 {
        [3, 3, 4, 5][self as usize]
    }
}

/// Every species, in design/plants.md table order. `info` matches on all of them, so a species without a
/// table row doesn't compile, and the check under `ALL` fails the build if `ALL` skips or reorders one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Kale, Corn, Edamame, BokChoy, Pumpkin, Tomato,
    Strawberry, Blueberry, Cherry, Peach, Watermelon, Dragonfruit,
    Button, Enoki, Chanterelle, Morel, Toadstool, Glowcap,
    Daisy, Tulip, Sunflower, Lavender, Rose, Moonflower,
    Sundew, Butterwort, PitcherPlant, Bladderwort, CobraLily, VenusFlytrap,
}

impl Species {
    #[rustfmt::skip]
    pub const ALL: [Species; 30] = {
        use Species::*;
        [
            Kale, Corn, Edamame, BokChoy, Pumpkin, Tomato,
            Strawberry, Blueberry, Cherry, Peach, Watermelon, Dragonfruit,
            Button, Enoki, Chanterelle, Morel, Toadstool, Glowcap,
            Daisy, Tulip, Sunflower, Lavender, Rose, Moonflower,
            Sundew, Butterwort, PitcherPlant, Bladderwort, CobraLily, VenusFlytrap,
        ]
    };

    /// (name, category, rarity): the design/plants.md table.
    #[rustfmt::skip]
    pub fn info(self) -> (&'static str, Category, Rarity) {
        use {Category::*, Rarity::*, Species::*};
        match self {
            Kale => ("kale", Veggies, Common), Corn => ("corn", Veggies, Common),
            Edamame => ("edamame", Veggies, Dewy), BokChoy => ("bok choy", Veggies, Dewy),
            Pumpkin => ("pumpkin", Veggies, Starlit), Tomato => ("tomato", Veggies, Moonkissed),
            Strawberry => ("strawberry", Fruits, Common), Blueberry => ("blueberry", Fruits, Common),
            Cherry => ("cherry", Fruits, Dewy), Peach => ("peach", Fruits, Dewy),
            Watermelon => ("watermelon", Fruits, Starlit), Dragonfruit => ("dragonfruit", Fruits, Moonkissed),
            Button => ("button", Mushrooms, Common), Enoki => ("enoki", Mushrooms, Common),
            Chanterelle => ("chanterelle", Mushrooms, Dewy), Morel => ("morel", Mushrooms, Dewy),
            Toadstool => ("toadstool", Mushrooms, Starlit), Glowcap => ("glowcap", Mushrooms, Moonkissed),
            Daisy => ("daisy", Flowers, Common), Tulip => ("tulip", Flowers, Common),
            Sunflower => ("sunflower", Flowers, Dewy), Lavender => ("lavender", Flowers, Dewy),
            Rose => ("rose", Flowers, Starlit), Moonflower => ("moonflower", Flowers, Moonkissed),
            Sundew => ("sundew", Carnivorous, Common), Butterwort => ("butterwort", Carnivorous, Common),
            PitcherPlant => ("pitcher plant", Carnivorous, Dewy), Bladderwort => ("bladderwort", Carnivorous, Dewy),
            CobraLily => ("cobra lily", Carnivorous, Starlit), VenusFlytrap => ("venus flytrap", Carnivorous, Moonkissed),
        }
    }
    pub fn name(self) -> &'static str {
        self.info().0
    }
    /// The plural a want line reads: "strawberries". Mass nouns (corn, kale) keep their name.
    pub fn many(self) -> &'static str {
        use Species::*;
        match self {
            Edamame | Kale | Corn | BokChoy | Lavender => self.name(),
            Moonflower => "moonflowers", Sundew => "sundews", Butterwort => "butterworts", Bladderwort => "bladderworts",
            Strawberry => "strawberries", Blueberry => "blueberries", Cherry => "cherries", Daisy => "daisies",
            Peach => "peaches", Tomato => "tomatoes", Pumpkin => "pumpkins", Watermelon => "watermelons",
            Dragonfruit => "dragonfruits", Button => "button mushrooms", Enoki => "enoki mushrooms",
            Chanterelle => "chanterelles", Morel => "morels", Toadstool => "toadstools", Glowcap => "glowcaps",
            Tulip => "tulips", Sunflower => "sunflowers", Rose => "roses", PitcherPlant => "pitcher plants",
            CobraLily => "cobra lilies", VenusFlytrap => "venus flytraps",
        }
    }
    /// The species a test env var names: its name with `_` for spaces ("bok_choy").
    pub fn from_slug(slug: &str) -> Option<Species> {
        let name = slug.replace('_', " ");
        Species::ALL.into_iter().find(|s| s.name() == name)
    }
    pub fn rarity(self) -> Rarity {
        self.info().2
    }
    /// Mushrooms grow in the Caves' nooks, never in garden pots (Molly, #439).
    pub fn grows_in_caves(self) -> bool {
        self.info().1 == Category::Mushrooms
    }
}

const _: () = {
    let mut i = 0;
    while i < Species::ALL.len() {
        assert!(Species::ALL[i] as usize == i, "Species::ALL must list every species in declaration order");
        i += 1;
    }
    assert!(Species::VenusFlytrap as usize + 1 == Species::ALL.len(), "Species::ALL is missing a species");
};

/// The magic crystals purple mana grows. In the Caves their magic sets into satchel charms (`caves`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Crystal {
    Amethyst,
    Ruby,
    Sapphire,
    Diamond,
    Opal,
    Emerald,
}

impl Crystal {
    pub const ALL: [Crystal; 6] = [Crystal::Amethyst, Crystal::Ruby, Crystal::Sapphire, Crystal::Diamond, Crystal::Opal, Crystal::Emerald];
}

/// What a pot holds once mana is poured. It waits to bloom; it never wilts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bud {
    Plant(Species),
    Crystal(Crystal),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Garden {
    /// The player has opened the Garden at least once.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub visited: bool,
    /// None is an empty pot.
    pub pots: Vec<Option<Bud>>,
    /// Unplanted seeds, in the order they were won.
    pub seeds: Vec<Species>,
    /// Mana by gem colour. Colours with no job yet just stockpile.
    #[serde(deserialize_with = "crate::lenient")]
    pub mana: [u32; 6],
    /// The herbarium: species that have bloomed at least once, in the order they first did (`bloom`).
    pub herbarium: Vec<Species>,
    /// Species that have bloomed as a shimmer at least once.
    pub shimmers: Vec<Species>,
    /// Pots that have bloomed and wait to be harvested or kept (#11).
    pub blooms: Vec<crate::bloom::Bloom>,
    /// Plant blooms since the last shimmer, for the hidden pity. Never shown.
    pub since_shimmer: u32,
    /// Harvested food waiting to be fed, in the order it was harvested (#11).
    pub food: Vec<Species>,
    /// Shimmers kept as garden decorations (#11).
    pub decorations: Vec<Species>,
    /// Harvested crystals. What they do is not decided yet.
    pub crystals: Vec<Crystal>,
    /// Bumbleina's energy, 0 to `energy::FULL - 1`. Never drains (#11).
    pub energy: u32,
    /// Focused minutes each pot has grown toward its bloom (`bloom`); a missing entry is 0.
    pub grown: Vec<u32>,
    /// Pots watered since they last bloomed or emptied: one watering a growth.
    pub watered: Vec<bool>,
    /// Hay, one bundle per plant harvested: the cow's stall is built from it (#448). A hay plant of its own comes with its art.
    pub hay: u32,
    /// The bonus day each pot's current plant was last petted (#1250); a missing entry or 0 is never.
    pub loved_day: Vec<u64>,
    /// The bonus day each pot's loved boost was spent on a shimmer roll: one boost a day.
    pub boosted_day: Vec<u64>,
}

impl Default for Garden {
    fn default() -> Garden {
        Garden { visited: false, pots: vec![None; 3], seeds: vec![], mana: [0; 6], herbarium: vec![], shimmers: vec![], blooms: vec![], since_shimmer: 0, food: vec![], decorations: vec![], crystals: vec![], energy: 0, grown: vec![], watered: vec![], hay: 0, loved_day: vec![], boosted_day: vec![] }
    }
}

/// splitmix64 of the caller's roll, so neighbouring rolls (seed + 1) don't give neighbouring picks.
pub(crate) fn mix(roll: u64) -> u64 {
    let mut z = roll.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A weighted draw from `pool` (species, weight). None if the pool is empty or weighs nothing.
pub(crate) fn pick(roll: u64, pool: &[(Species, u64)]) -> Option<Species> {
    let total = pool.iter().map(|p| p.1).sum::<u64>();
    let mut r = mix(roll) % total.max(1);
    pool.iter().find(|p| r < p.1 || { r -= p.1; false }).map(|p| p.0)
}

/// The in-level mana purse (#1247): cleared gems per colour as fractions, plus whole mana.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Purse {
    gems: [f32; 6],
    whole: [u32; 6],
}

impl Purse {
    /// `n` cleared gems of `colour` at cascade step `step` (1 = the move itself): each counts `1 + 0.25 * (step - 1)`, at most 2.
    pub fn add_gems(&mut self, colour: u8, n: u32, step: u32) {
        let bonus = (1.0 + COMBO_STEP * step.saturating_sub(1) as f32).min(MAX_COMBO);
        self.gems[colour as usize % 6] += n as f32 * bonus;
    }

    /// Banks what a finale clear made in `from` at `FINALE_GEMS_PER_MANA` instead of `GEMS_PER_MANA`.
    pub fn add_finale(&mut self, from: &Purse) {
        let k = GEMS_PER_MANA as f32 / FINALE_GEMS_PER_MANA as f32;
        (0..6).for_each(|c| {
            self.gems[c] += from.gems[c] * k;
            self.whole[c] += from.whole[c];
        });
    }

    /// `n` whole mana of `colour`. Powers pay only through their popped gems.
    pub fn add_mana(&mut self, colour: u8, n: u32) {
        self.whole[colour as usize % 6] += n;
    }

    /// The purse a level of `cleared` gems all matched singly makes (the sims; they have no finale, #1513).
    /// Rose is wild: its gems pay `low`, the save's lowest working colour (#1610).
    pub fn from_level(cleared: [u32; 6], low: u8) -> Self {
        let mut p = Self::default();
        cleared.iter().enumerate().for_each(|(c, &n)| p.add_gems(if c as u8 == ROSE { low } else { c as u8 }, n, 1));
        p
    }

    /// The purse a level's mean win makes from `level_pay`: step-weighted gems per colour, the finale's clears already in `weighted` (#1513).
    pub fn from_pay(weighted: [f32; 6]) -> Self {
        Self { gems: weighted, whole: [0; 6] }
    }

    /// How full this colour is on its way to the next whole mana.
    pub fn fraction(&self, colour: usize) -> f32 {
        (self.gems[colour] % GEMS_PER_MANA as f32) / GEMS_PER_MANA as f32
    }

    /// Whole mana per colour, the fractions rounded down.
    pub fn mana(&self) -> [u32; 6] {
        std::array::from_fn(|c| self.whole[c] + (self.gems[c] / GEMS_PER_MANA as f32 + 1e-4) as u32)
    }
}

pub fn most(cleared: [u32; 6]) -> usize {
    (0..6).rev().max_by_key(|&c| cleared[c]).unwrap_or(0)
}

impl Garden {
    /// A planted pot or herbarium entry also establishes a visit for saves predating the flag.
    pub fn has_visited(&self) -> bool {
        self.visited || self.pots.iter().any(Option::is_some) || !self.herbarium.is_empty()
    }

    /// One seed from a species open at `level`, missing ones weighted up. A `hard` draw also weights the rarer ones up
    /// (dewy x2, starlit and moonkissed x5, #885), unless none is open yet, which draws as an easy one does.
    /// A `wish` (the crop she is waiting on, #1488) is the seed outright.
    pub fn seed_for(&self, roll: u64, level: u32, caves: bool, hard: bool, wish: Option<Species>) -> Species {
        if let Some(w) = wish {
            return w;
        }
        let open: Vec<Species> = Species::ALL.into_iter().filter(|&s| crate::xp::seed_open(s, level, caves)).collect();
        let boost = hard && open.iter().any(|s| s.rarity() != Rarity::Common);
        let pool: Vec<(Species, u64)> = open
            .into_iter()
            .map(|s| {
                let new = if self.herbarium.contains(&s) { 1 } else { NEW_WEIGHT };
                (s, if boost { new * [1, 2, 5, 5][s.rarity() as usize] } else { new })
            })
            .collect();
        pick(roll, &pool).unwrap_or(Species::Kale)
    }

    /// Draws the win's seed (see `win_purse`) and adds it to the seeds.
    fn draw_seed(&mut self, roll: u64, level: u32, caves: bool, hard: bool, bonus: bool, wish: Option<Species>) -> Species {
        let mut seed = self.seed_for(roll, level, caves, hard, wish);
        if bonus && wish.is_none() {
            let up: Vec<(Species, u64)> = Species::ALL
                .into_iter()
                .filter(|&s| crate::xp::seed_open(s, level, caves) && s.rarity() == seed.rarity().up())
                .map(|s| (s, if self.herbarium.contains(&s) { 1 } else { NEW_WEIGHT }))
                .collect();
            seed = pick(roll, &up).unwrap_or(seed);
        }
        self.seeds.push(seed);
        seed
    }

    /// A win under the purse model (#1247): the seed `draw_seed` draws, one rarity tier up with `bonus` (par beaten, #1007), and the purse's whole mana. Returns what it paid.
    pub fn win_purse(&mut self, purse: &Purse, roll: u64, level: u32, caves: bool, hard: bool, bonus: bool) -> (Species, [u32; 6]) {
        self.win_purse_for(purse, roll, level, caves, hard, bonus, None)
    }

    /// `win_purse` for a player whose `wish` crop is at its Seed step: that crop is the seed, and the par bonus doesn't tier it up (#1488).
    #[allow(clippy::too_many_arguments)]
    pub fn win_purse_for(&mut self, purse: &Purse, roll: u64, level: u32, caves: bool, hard: bool, bonus: bool, wish: Option<Species>) -> (Species, [u32; 6]) {
        let seed = self.draw_seed(roll, level, caves, hard, bonus, wish);
        let pay = purse.mana();
        self.credit(pay);
        (seed, pay)
    }

    /// A loss under the purse model: everything she matched, no bonus. Returns what it paid.
    pub fn lose_purse(&mut self, purse: &Purse) -> [u32; 6] {
        let pay = purse.mana();
        self.credit(pay);
        pay
    }

    fn credit(&mut self, pay: [u32; 6]) {
        for (m, p) in self.mana.iter_mut().zip(pay) {
            *m = m.saturating_add(p);
        }
    }

    /// The first empty pot.
    pub fn free_pot(&self) -> Option<usize> {
        self.pots.iter().position(Option::is_none)
    }

    /// Plants and pours into the first empty pot, which becomes a bud at once. Green mana grows `seed`
    /// (spending it; a mushroom seed belongs in the Caves); purple grows a crystal picked by `roll` (plus the pots already filled, so two pours on one roll can differ) and needs no seed. Other colours have no job yet.
    /// A seed costs its `Rarity::pour` of green; a crystal costs `POUR`.
    /// Returns the bud, or None (nothing spent) without a free pot, enough mana, the seed, or the colour open at `level`.
    pub fn pour(&mut self, seed: Option<Species>, colour: u8, roll: u64, level: u32) -> Option<Bud> {
        self.pour_at(self.free_pot()?, seed, colour, roll, level)
    }

    /// `pour` into pot `pot` (a sweep plants the plots the finger crosses), which must be empty.
    pub fn pour_at(&mut self, pot: usize, seed: Option<Species>, colour: u8, roll: u64, level: u32) -> Option<Bud> {
        if self.pots.get(pot)?.is_some() {
            return None;
        }
        let cost = if colour == GREEN { seed?.rarity().pour() } else { POUR };
        if !crate::xp::colour_open(colour, level) || self.mana.get(colour as usize).is_none_or(|&m| m < cost) {
            return None;
        }
        let bud = match colour {
            GREEN => {
                let at = self.seeds.iter().position(|&s| Some(s) == seed && !s.grows_in_caves())?;
                Bud::Plant(self.seeds.remove(at))
            }
            PURPLE => Bud::Crystal(Crystal::ALL[(mix(roll.wrapping_add(self.pots.iter().flatten().count() as u64)) % 6) as usize]),
            _ => return None,
        };
        self.mana[colour as usize] -= cost;
        self.pots[pot] = Some(bud);
        if let Some(day) = self.loved_day.get_mut(pot) {
            *day = 0; // a new plant can be loved, even when this pot's daily boost was already spent
        }
        self.grown.get_mut(pot).into_iter().for_each(|g| *g = 0);
        self.watered.get_mut(pot).into_iter().for_each(|w| *w = false);
        Some(bud)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_garden_visit_survives_reload_and_recognises_older_planted_beds() {
        let mut g = Garden::default();
        assert!(!g.has_visited());
        assert!(!serde_json::to_string(&g).unwrap().contains("visited"), "a fresh garden writes no visited flag");
        g.visited = true;
        let saved = serde_json::to_string(&g).unwrap();
        assert!(serde_json::from_str::<Garden>(&saved).unwrap().has_visited());
        let mut older: serde_json::Value = serde_json::from_str(&saved).unwrap();
        older.as_object_mut().unwrap().remove("visited");
        let mut planted: Garden = serde_json::from_value(older).unwrap();
        planted.pots[0] = Some(Bud::Crystal(Crystal::Ruby));
        assert!(planted.has_visited());
    }

    #[test]
    fn countable_wish_plants_take_a_plural_and_mass_nouns_keep_their_name() {
        use Species::*;
        assert_eq!([Moonflower, Sundew, Butterwort, Bladderwort].map(Species::many), ["moonflowers", "sundews", "butterworts", "bladderworts"]);
        let mass = [Edamame, Kale, Corn, BokChoy, Lavender];
        assert_eq!(mass.map(Species::many), mass.map(Species::name));
    }

    #[test]
    fn the_purse_rounds_down_per_colour_and_credits_on_win_and_loss() {
        let mut p = Purse::default();
        p.add_gems(ROSE, GEMS_PER_MANA * 2 - 1, 1);
        p.add_gems(SKY, GEMS_PER_MANA, 1);
        p.add_mana(SKY, 1);
        assert_eq!(p.mana(), [1, 0, 0, 0, 2, 0]);
        let mut g = Garden::default();
        assert_eq!(g.lose_purse(&p), [1, 0, 0, 0, 2, 0], "a loss keeps what she matched");
        let (_, pay) = g.win_purse(&p, 7, 1, true, false, false);
        assert_eq!(pay, [1, 0, 0, 0, 2, 0]);
        assert_eq!(g.mana, [2, 0, 0, 0, 4, 0]);
        assert_eq!(g.seeds.len(), 1);
    }

    #[test]
    fn the_cascade_step_bonus_is_capped_at_double() {
        let n = GEMS_PER_MANA * 10;
        let step = |k| {
            let mut p = Purse::default();
            p.add_gems(GREEN, n, k);
            p.mana()[GREEN as usize]
        };
        assert_eq!((step(1), step(2), step(3)), (10, 12, 15));
        assert_eq!((step(5), step(9)), (20, 20));
    }

    #[test]
    fn purse_pay_stays_within_ten_percent_of_its_mean() {
        const WIN_MANA: f32 = 9.8; // levels 1-60 at 28 gems a mana (#1611): the board pays about 60% of the 17.4 it paid at 17 gems (#1513)
        let rows = &crate::level_pay::LEVEL_PAY[..60];
        let new = rows.iter().map(|r| Purse::from_pay(r.weighted).mana().iter().sum::<u32>() as f32).sum::<f32>() / 60.0;
        println!("mean win pay per level 1-60: {new:.1}");
        assert!((new / WIN_MANA - 1.0).abs() < 0.10, "want about {WIN_MANA}, got {new}");
    }

    #[test]
    fn a_finale_clear_pays_at_17_gems_a_mana_and_a_board_clear_at_28() {
        let (mut board, mut fin, mut via) = (Purse::default(), Purse::default(), Purse::default());
        board.add_gems(SKY, GEMS_PER_MANA, 1);
        fin.add_gems(SKY, FINALE_GEMS_PER_MANA, 1);
        via.add_finale(&fin);
        assert_eq!(board.mana()[SKY as usize], 1);
        assert_eq!(via.mana()[SKY as usize], 1, "17 finale gems make a mana");
        let mut short = Purse::default();
        short.add_gems(SKY, FINALE_GEMS_PER_MANA, 1);
        assert_eq!(short.mana()[SKY as usize], 0, "17 board gems do not");
    }

    #[test]
    fn from_slug_swaps_underscores_for_spaces() {
        assert_eq!(Species::from_slug("bok_choy"), Some(Species::BokChoy));
        assert_eq!(Species::from_slug("pitcher_plant"), Some(Species::PitcherPlant));
        assert_eq!(Species::from_slug("nope"), None);
    }

    #[test]
    fn pour_at_fills_the_named_empty_pot_only() {
        let mut g = Garden { mana: [POUR * 2; 6], seeds: vec![Species::Daisy, Species::Daisy], ..Garden::default() };
        g.pots = vec![None, None, None];
        assert!(g.pour_at(2, Some(Species::Daisy), GREEN, 0, 2).is_some());
        assert!(g.pour_at(2, Some(Species::Daisy), GREEN, 0, 2).is_none(), "already growing");
        assert_eq!((g.pots[0], g.pots[2].is_some()), (None, true));
    }

    #[test]
    fn beating_par_rolls_the_seed_one_tier_rarer() {
        for roll in 0..200 {
            let (plain, _) = Garden::default().win_purse(&Purse::default(), roll, 99, true, false, false);
            let (bonus, _) = Garden::default().win_purse(&Purse::default(), roll, 99, true, false, true);
            assert_eq!(bonus.rarity(), plain.rarity().up(), "roll {roll}");
        }
        // none open of the next tier at level 1: the seed stays what it was
        let (plain, _) = Garden::default().win_purse(&Purse::default(), 3, 1, true, false, false);
        assert_eq!(Garden::default().win_purse(&Purse::default(), 3, 1, true, false, true).0, plain);
    }

    #[test]
    fn seeds_favour_species_missing_from_the_herbarium() {
        let mut g = Garden { herbarium: Species::ALL.into_iter().filter(|s| *s != Species::Tomato).collect(), ..Default::default() };
        let tomatoes = (0..1000).filter(|&r| g.win_purse(&Purse::default(), r, 99, true, false, false).0 == Species::Tomato).count();
        // 18 unlocked species, 17 of them logged at weight 1 and tomato at 3: 3/20 of draws
        assert!((110..190).contains(&tomatoes), "{tomatoes}");
        assert!(g.seeds.iter().all(|s| s.info().1.unlocked(99)));
    }

    #[test]
    fn green_pour_turns_the_chosen_seed_into_its_bud_and_purple_grows_a_crystal() {
        let mut g = Garden { seeds: vec![Species::Kale, Species::Peach], mana: [5, 0, 0, 7, 0, 3], ..Default::default() };
        assert_eq!(g.pots.len(), 3);
        // no job for rose yet, and green needs a seed the player holds
        assert_eq!(g.pour(Some(Species::Kale), 0, 0, 2), None);
        assert_eq!(g.pour(Some(Species::Tomato), GREEN, 0, 2), None);
        assert_eq!(g.pour(None, GREEN, 0, 2), None);
        assert_eq!(g.pour(Some(Species::Peach), GREEN, 0, 2), Some(Bud::Plant(Species::Peach)));
        assert_eq!((g.pots[0], g.seeds.clone(), g.mana[3]), (Some(Bud::Plant(Species::Peach)), vec![Species::Kale], 4));
        assert_eq!(g.pour(None, PURPLE, 1, 99), None, "no level opens violet in a pot: crystals grow in the Caves (#1545)");
        assert_eq!(g.mana[5], 3);
        // the last pots fill and the garden is full
        g.mana[3] = 2 * POUR;
        g.seeds.push(Species::Kale);
        assert_eq!(g.pour(Some(Species::Kale), GREEN, 0, 2), Some(Bud::Plant(Species::Kale)));
        assert_eq!(g.pour(Some(Species::Kale), GREEN, 0, 2), Some(Bud::Plant(Species::Kale)));
        assert_eq!(g.free_pot(), None);
        g.seeds.push(Species::Corn);
        assert_eq!(g.pour(Some(Species::Corn), GREEN, 0, 2), None);
        assert_eq!(g.mana[3], 0);
    }

    #[test]
    fn a_seed_costs_mint_by_its_rarity() {
        let ladder = [Rarity::Common, Rarity::Dewy, Rarity::Starlit, Rarity::Moonkissed].map(Rarity::pour);
        assert_eq!(ladder, [3, 3, 4, 5], "#1548");
        let moon = *Species::ALL.iter().find(|s| s.rarity() == Rarity::Moonkissed && !s.grows_in_caves()).unwrap();
        let mut g = Garden { seeds: vec![moon], mana: [0, 0, 0, 4, 0, 0], ..Default::default() };
        assert_eq!(g.pour(Some(moon), GREEN, 0, 99), None, "4 mint is short of a moonkissed seed");
        assert_eq!(g.mana[GREEN as usize], 4, "nothing spent");
        g.mana[GREEN as usize] = 6;
        assert_eq!(g.pour(Some(moon), GREEN, 0, 99), Some(Bud::Plant(moon)));
        assert_eq!(g.mana[GREEN as usize], 1);
    }

    #[test]
    fn mushroom_seeds_no_longer_go_to_garden_pots() {
        let mut g = Garden { seeds: vec![Species::Button], mana: [0, 0, 0, POUR, 0, 0], ..Default::default() };
        assert_eq!(g.pour(Some(Species::Button), GREEN, 0, 99), None);
        assert_eq!((g.seeds.clone(), g.mana[GREEN as usize], g.free_pot()), (vec![Species::Button], POUR, Some(0)), "nothing spent");
    }

    #[test]
    fn table_matches_design_plants_md() {
        assert_eq!(Species::ALL.len(), 30);
        for cat in [Category::Veggies, Category::Fruits, Category::Mushrooms, Category::Flowers, Category::Carnivorous] {
            let rar: Vec<Rarity> = Species::ALL.iter().filter(|s| s.info().1 == cat).map(|s| s.rarity()).collect();
            assert_eq!(rar, [Rarity::Common, Rarity::Common, Rarity::Dewy, Rarity::Dewy, Rarity::Starlit, Rarity::Moonkissed]);
        }
        assert_eq!(Species::BokChoy.name(), "bok choy");
    }

    /// Starlit-or-rarer seeds among `n` draws, as a share of the seeds drawn.
    fn rare_share(seeds: impl Iterator<Item = Species>) -> f64 {
        let all: Vec<Species> = seeds.collect();
        all.iter().filter(|s| s.rarity() as usize >= 2).count() as f64 / all.len() as f64
    }

    /// A garden that has already logged every species (so the new-species boost, which both draws share, is out of the way).
    fn seen() -> Garden {
        Garden { herbarium: Species::ALL.to_vec(), ..Garden::default() }
    }

    #[test]
    fn hard_wins_pay_rarer_seeds_at_level_six() {
        let plain = rare_share((0..1000).map(|r| seen().win_purse(&Purse::default(), r, 6, true, false, false).0));
        let hard = rare_share((0..1000).map(|r| seen().win_purse(&Purse::default(), r, 6, true, true, false).0));
        assert!(plain > 0.0 && hard >= 2.0 * plain, "plain {plain}, hard {hard}");
    }

    #[test]
    fn a_full_session_seed_draws_like_a_hard_win() {
        use crate::focus::DEFAULT_PRESET;
        let plain = rare_share((0..1000).map(|r| seen().seed_for(r, 6, true, false, None)));
        let hard = rare_share((0..1000).map(|r| seen().seed_for(r, 6, true, true, None)));
        assert!(plain > 0.0 && hard >= 2.0 * plain, "plain {plain}, hard {hard}");
        let session = (0..1000u64).filter_map(|i| {
            let mut s = crate::Save { progress: crate::xp::Progress { xp: crate::xp::xp_for(6), ..Default::default() }, ..crate::Save::new() };
            s.garden = seen();
            s.rewards.rng = i + 1;
            s.begin(1_700_000_000, DEFAULT_PRESET);
            s.focus.as_mut().unwrap().recalc(1_700_000_000 + 25 * 60, &mut s.bank, &[]);
            assert!(s.settle(1_700_000_000 + 25 * 60, 0));
            let seed = s.focus.as_ref()?.bonus.as_ref()?.seed;
            assert_eq!(seed.is_some(), s.garden.seeds.len() == 1, "a rolled seed is in the garden");
            seed
        });
        let n = session.count();
        assert!((250..420).contains(&n), "about 1 in 3 full sessions: {n}");
    }

    #[test]
    fn garden_round_trips() {
        let g = Garden { pots: vec![Some(Bud::Plant(Species::BokChoy)), Some(Bud::Crystal(Crystal::Opal)), None], seeds: vec![Species::Kale], mana: [1, 2, 3, 4, 5, 6], ..Default::default() };
        assert_eq!(serde_json::from_str::<Garden>(&serde_json::to_string(&g).unwrap()).unwrap(), g);
    }
}
