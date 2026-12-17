//! The Caves (#439): crystals and mushrooms grow in the dark on paid focus minutes, the one clock (#443). Violet mana
//! starts a nook. A picked mushroom goes to the pantry (`Garden::food`); a grown crystal's magic sets into one satchel
//! charm at the charm bench, and the crystal goes back to a baby and grows again. Nothing wilts and nothing is lost.
use crate::garden::{Bud, Crystal, Garden, Species, POUR, PURPLE, WATER_COST, WATER_MIN};
use crate::satchel::{Satchel, ITEMS, UNLOCK_AT};
use serde::{Deserialize, Serialize};

/// Focus minutes a crystal takes to grow, and to grow again after its magic is used (#453 tunes it).
pub const CRYSTAL_MIN: u32 = 40;
/// Focus minutes a mushroom takes, the same as a garden bloom.
pub const MUSHROOM_MIN: u32 = crate::garden::BLOOM_MIN;
/// The charm bench stops setting crystals into charms while the satchel holds this many (#1231); the crystal waits, grown.
pub const BENCH_CAP: u32 = 10;
/// The first nooks grow crystals, the rest mushrooms.
pub const CRYSTAL_NOOKS: usize = 3;
pub const NOOKS: usize = 6;
/// The charm bench: the satchel item (`satchel::NAMES`) each crystal's magic sets into, in `Crystal::ALL` order:
/// amethyst star charm, ruby bomb charm, sapphire moon pin, diamond comet charm, opal teacup twirl, emerald fairy swap.
pub const CHARM_OF: [usize; 6] = [4, 2, 1, 0, 6, 3];

/// The forge returns one planting pour. Diamond lets the player choose any mana colour.
pub fn forge_colour(c: Crystal) -> Option<u8> {
    use crate::garden::{AMBER, GREEN, ROSE, SKY};
    match c {
        Crystal::Amethyst => Some(PURPLE),
        Crystal::Ruby => Some(ROSE),
        Crystal::Sapphire => Some(SKY),
        Crystal::Emerald => Some(GREEN),
        Crystal::Opal => Some(AMBER),
        Crystal::Diamond => None,
    }
}

/// The mana actually deposited by a forge use. The counter animates from the previous balance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Melt {
    pub colour: u8,
    pub before: u32,
    pub paid: u32,
    pub shimmer: bool,
}

/// Whether the satchel holds enough charms that the bench rests.
pub fn satchel_full(s: &Satchel) -> bool {
    s.uses.iter().sum::<u32>() >= BENCH_CAP
}

/// The satchel item `c`'s magic sets into.
pub fn charm_of(c: Crystal) -> usize {
    CHARM_OF[Crystal::ALL.iter().position(|&x| x == c).unwrap_or(0)]
}

/// The player level mushroom seeds start to drop at (`xp::UNLOCKS`).
pub fn mushrooms_wake() -> u32 {
    let row = crate::xp::UNLOCKS.iter().find(|r| matches!(r.1, crate::xp::Unlock::Seeds(_, l) if l.iter().any(|s| s.grows_in_caves())));
    row.map_or(0, |r| r.0)
}

/// The board level the first charm wakes at.
pub fn charms_wake() -> u32 {
    UNLOCK_AT.into_iter().min().unwrap_or(0)
}

/// The charm crystal `c`'s magic sets into: its own when unlocked, else any unlocked charm on the bench (a crystal grown
/// before its charm woke must not be stuck). None when no charm is unlocked yet.
pub fn charm_for(c: Crystal, unlocked: &[bool; ITEMS]) -> Option<usize> {
    Some(charm_of(c)).filter(|&k| unlocked[k]).or_else(|| (0..ITEMS).find(|&k| unlocked[k]))
}

/// Whether level `idx` (0-based) deals violet in place of sky (#561): a five-colour level, every second, once the Caves
/// are woken (`Save::caves_awake`, #1512). By level number, so a replay deals the same colours. `needs_sky`: the level's goals or jars name sky.
pub fn swaps_sky(idx: usize, colors: u8, needs_sky: bool, caves: bool) -> bool {
    caves && colors == 5 && idx.is_multiple_of(2) && !needs_sky
}

/// The gem colours level `idx` deals, with the Caves woken or not, for `Game::with_palette`.
pub fn palette(idx: usize, colors: u8, needs_sky: bool, caves: bool) -> Vec<u8> {
    let swap = swaps_sky(idx, colors, needs_sky, caves);
    (0..colors).map(|c| if swap && c == crate::garden::SKY { crate::garden::PURPLE } else { c }).collect()
}

/// Focus minutes `bud` takes to grow.
pub fn need(bud: Bud) -> u32 {
    if matches!(bud, Bud::Crystal(_)) { CRYSTAL_MIN } else { MUSHROOM_MIN }
}

/// One nook. A missing field reads as empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Nook {
    pub bud: Option<Bud>,
    /// Focus minutes grown, up to `need`.
    pub grown: u32,
    /// Violet already helped this growth along (once a growth).
    pub helped: bool,
    /// Picked or used and growing back.
    pub regrowing: bool,
}

/// Every nook, crystals first. Old saves have empty ones.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Caves {
    #[serde(deserialize_with = "crate::lenient")]
    pub nooks: [Nook; NOOKS],
}

impl Caves {
    /// Focus minutes nook `i` still needs: None when it is empty, 0 when it has grown.
    pub fn left(&self, i: usize) -> Option<u32> {
        let n = self.nooks[i];
        n.bud.map(|b| need(b).saturating_sub(n.grown))
    }

    pub fn ready(&self, i: usize) -> bool {
        self.left(i) == Some(0)
    }

    /// The level empty nook `i` wakes at, or None when it is awake (or growing): crystal nooks nap until some charm is
    /// unlocked (`unlocked`, the satchel's), mushroom nooks until mushroom seeds can drop.
    pub fn sleeps_till(&self, i: usize, level: u32, unlocked: &[bool; ITEMS]) -> Option<u32> {
        if self.nooks[i].bud.is_some() {
            None
        } else if i < CRYSTAL_NOOKS {
            (!unlocked.contains(&true)).then(charms_wake)
        } else {
            Some(mushrooms_wake()).filter(|&w| level < w)
        }
    }

    /// Starts empty nook `i` with `POUR` violet from `g`: a crystal nook grows a crystal picked by `roll` among those
    /// whose charm is unlocked, a mushroom nook the first mushroom seed held. None (nothing spent) while the nook sleeps
    /// at `level` (`sleeps_till`), when it is full, or without the violet, an unlocked charm or a mushroom seed.
    pub fn plant(&mut self, i: usize, g: &mut Garden, roll: u64, level: u32, unlocked: &[bool; ITEMS]) -> Option<Bud> {
        self.plant_with(i, None, g, roll, level, unlocked)
    }

    /// Whether `plant` would start empty nook `i` (nothing spent): awake, a pour of violet, and an unlocked charm or a mushroom seed.
    pub fn can_plant(&self, i: usize, g: &Garden, level: u32, unlocked: &[bool; ITEMS]) -> bool {
        g.mana[PURPLE as usize] >= POUR && self.could_plant(i, g, level, unlocked)
    }

    /// `can_plant` but for the violet: only the pour is missing (#1633's EARN step names it).
    pub fn could_plant(&self, i: usize, g: &Garden, level: u32, unlocked: &[bool; ITEMS]) -> bool {
        self.nooks[i].bud.is_none() && self.sleeps_till(i, level, unlocked).is_none()
            && if i < CRYSTAL_NOOKS { Crystal::ALL.into_iter().any(|c| unlocked[charm_of(c)]) } else { g.seeds.iter().any(|s| s.grows_in_caves()) }
    }

    /// Starts a nook with the selected packet. With no packet the legacy callers use the first mushroom seed held.
    pub fn plant_with(&mut self, i: usize, spore: Option<Species>, g: &mut Garden, roll: u64, level: u32, unlocked: &[bool; ITEMS]) -> Option<Bud> {
        if self.nooks.get(i)?.bud.is_some() || self.sleeps_till(i, level, unlocked).is_some() || g.mana[PURPLE as usize] < POUR || (i < CRYSTAL_NOOKS && spore.is_some()) {
            return None;
        }
        let bud = if i < CRYSTAL_NOOKS {
            let open: Vec<Crystal> = Crystal::ALL.into_iter().filter(|&c| unlocked[charm_of(c)]).collect();
            if open.is_empty() {
                return None;
            }
            Bud::Crystal(open[(crate::garden::mix(roll.wrapping_add(i as u64)) % open.len() as u64) as usize])
        } else {
            let at = g.seeds.iter().position(|s| s.grows_in_caves() && spore.is_none_or(|wanted| *s == wanted))?;
            Bud::Plant(g.seeds.remove(at))
        };
        g.mana[PURPLE as usize] -= POUR;
        self.nooks[i] = Nook { bud: Some(bud), ..Default::default() };
        Some(bud)
    }

    /// A settled session's paid minutes: every nook grows toward its `need`.
    pub fn credit(&mut self, min: u32) {
        for n in self.nooks.iter_mut() {
            if let Some(b) = n.bud {
                n.grown = n.grown.saturating_add(min).min(need(b));
            }
        }
    }

    /// Whether `help` would work: growing, not helped this growth, with violet to spend.
    pub fn can_help(&self, i: usize, g: &Garden) -> bool {
        self.left(i).is_some_and(|l| l > 0) && !self.nooks[i].helped && g.mana[PURPLE as usize] >= WATER_COST
    }

    /// Helps nook `i` along with violet, as watering does in the garden: `WATER_MIN` minutes, once a growth, never the
    /// last minute (focus does that). False (nothing spent) unless `can_help`.
    pub fn help(&mut self, i: usize, g: &mut Garden) -> bool {
        if !self.can_help(i, g) {
            return false;
        }
        g.mana[PURPLE as usize] -= WATER_COST;
        let n = &mut self.nooks[i];
        n.grown = (n.grown + WATER_MIN).min(need(n.bud.expect("growing")) - 1);
        n.helped = true;
        true
    }

    /// Picks the grown mushroom in nook `i` into the pantry, logging its first in the herbarium; the nook grows it
    /// again. None (nothing changes) unless it is a grown mushroom.
    pub fn pick(&mut self, i: usize, g: &mut Garden) -> Option<Species> {
        let Some(Bud::Plant(s)) = self.nooks[i].bud.filter(|_| self.ready(i)) else { return None };
        g.food.push(s);
        if !g.herbarium.contains(&s) {
            g.herbarium.push(s);
        }
        self.regrow(i);
        Some(s)
    }

    /// The charm bench: sets the magic of the grown crystal in nook `i` into one use of its charm (`charm_of`), and the
    /// crystal goes back to a baby. Returns the satchel item (`charm_for`), or None (nothing changes) unless it is a
    /// grown crystal, some charm is unlocked and the satchel is not full (`satchel_full`).
    pub fn bench(&mut self, i: usize, s: &mut Satchel) -> Option<usize> {
        if satchel_full(s) {
            return None;
        }
        let Some(Bud::Crystal(c)) = self.nooks[i].bud.filter(|_| self.ready(i)) else { return None };
        let k = charm_for(c, &s.unlocked)?;
        s.give_back(k);
        self.regrow(i);
        Some(k)
    }

    /// Melts the grown crystal in nook `i` (the moon forge, #444): the crystal goes back to a baby and its kind is
    /// returned. None (nothing changes) unless it is a grown crystal.
    pub fn melt(&mut self, i: usize) -> Option<Crystal> {
        let Some(Bud::Crystal(c)) = self.nooks[i].bud.filter(|_| self.ready(i)) else { return None };
        self.regrow(i);
        Some(c)
    }

    /// Sets a fully grown `c` into an empty crystal nook, for a gift (#1223). Never replaces one she planted.
    /// False (nothing changes) when no crystal nook is empty, so the gift falls back to charms.
    pub fn receive(&mut self, c: Crystal) -> bool {
        let Some(i) = (0..CRYSTAL_NOOKS).find(|&i| self.nooks[i].bud.is_none()) else { return false };
        self.nooks[i] = Nook { bud: Some(Bud::Crystal(c)), grown: CRYSTAL_MIN, ..Default::default() };
        true
    }

    fn regrow(&mut self, i: usize) {
        let n = &mut self.nooks[i];
        (n.grown, n.helped, n.regrowing) = (0, false, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gift_crystal_takes_an_empty_nook_and_never_a_planted_one() {
        let mut c = Caves::default();
        c.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::ALL[0])), grown: 0, ..Default::default() };
        assert!(c.receive(Crystal::ALL[1]));
        assert_eq!(c.nooks[0].bud, Some(Bud::Crystal(Crystal::ALL[0])), "her planted crystal stays");
        assert_eq!(c.nooks[1].bud, Some(Bud::Crystal(Crystal::ALL[1])));
        for n in &mut c.nooks[..CRYSTAL_NOOKS] {
            *n = Nook { bud: Some(Bud::Crystal(Crystal::ALL[0])), grown: 1, ..Default::default() };
        }
        let before = c.nooks;
        assert!(!c.receive(Crystal::ALL[1]), "no empty nook: the gift falls back to charms");
        assert_eq!(c.nooks, before);
    }
    use crate::garden::Category;

    /// Every board of every level, dealt over a few seeds: which gem colours show up, per level.
    fn dealt(caves: bool) -> Vec<(coven_core::Level, [bool; 6])> {
        (0..).map_while(|n| std::fs::read_to_string(format!("{}/../levels/{:04}.txt", env!("CARGO_MANIFEST_DIR"), n + 1)).ok()).enumerate().map(|(idx, text)| {
            let level = coven_core::parse(&text).unwrap();
            let mut seen = [false; 6];
            for seed in 0..5 {
                let g = coven_core::Game::with_palette(&level, seed, palette(idx, level.colors, level.needs(4), caves));
                g.cells.iter().filter_map(|c| c.color()).for_each(|c| seen[c as usize] = true);
            }
            (level, seen)
        }).collect()
    }

    #[test]
    fn a_level_deals_violet_only_once_the_caves_wake() {
        let before = dealt(false);
        let after = dealt(true);
        let (mut swapped, mut six) = (0, 0);
        for (idx, ((lv, was), (_, now))) in before.iter().zip(&after).enumerate() {
            assert_eq!(was[5], lv.colors == 6, "level {}: before the Caves wake only six-colour levels deal violet", idx + 1);
            assert_eq!(was[..4], now[..4], "level {}", idx + 1);
            if lv.colors == 6 { six += 1; assert_eq!(was, now, "level {} keeps its six colours", idx + 1); }
            if lv.colors == 4 { assert_eq!(was, now, "level {}: four colours stay", idx + 1); }
            if lv.colors == 5 && now[5] {
                swapped += 1;
                assert!(idx % 2 == 0 && !lv.needs(4) && !now[4], "level {} swapped sky out wrongly", idx + 1);
            }
            if lv.colors == 5 && idx % 2 != 0 { assert_eq!(was, now); }
        }
        assert_eq!(six, 3);
        assert!(swapped >= 10, "{swapped} levels deal violet in place of sky");
    }

    const ALL: [bool; ITEMS] = [true; ITEMS];

    fn awake() -> (Caves, Garden) {
        (Caves::default(), Garden { mana: [0, 0, 0, 0, 0, POUR * 4], seeds: vec![Species::Kale, Species::Glowcap], ..Default::default() })
    }

    #[test]
    fn planting_a_packet_spends_only_that_species_and_only_on_success() {
        let (mut c, mut g) = awake();
        g.seeds = vec![Species::Enoki, Species::Glowcap];
        let before = g.clone();
        assert!(c.plant_with(3, Some(Species::Morel), &mut g, 0, mushrooms_wake(), &ALL).is_none());
        assert_eq!(g, before);
        assert_eq!(c.plant_with(4, Some(Species::Glowcap), &mut g, 0, mushrooms_wake(), &ALL), Some(Bud::Plant(Species::Glowcap)));
        assert_eq!(g.seeds, [Species::Enoki]);
        assert_eq!(g.mana[PURPLE as usize], before.mana[PURPLE as usize] - POUR);
    }

    #[test]
    fn violet_starts_a_crystal_and_a_mushroom_that_grow_on_paid_minutes() {
        let (mut c, mut g) = awake();
        assert_eq!(c.plant(0, &mut g, 7, 1, &[false; ITEMS]), None, "asleep: no charm yet");
        assert!(matches!(c.plant(0, &mut g, 7, mushrooms_wake(), &ALL), Some(Bud::Crystal(_))));
        assert_eq!(c.plant(0, &mut g, 7, mushrooms_wake(), &ALL), None, "already growing");
        assert_eq!(c.plant(3, &mut g, 7, mushrooms_wake(), &ALL), Some(Bud::Plant(Species::Glowcap)), "the mushroom seed, not the kale");
        assert_eq!(c.plant(4, &mut g, 7, mushrooms_wake(), &ALL), None, "no mushroom seed left");
        assert_eq!((g.mana[PURPLE as usize], g.seeds.clone()), (POUR * 2, vec![Species::Kale]));
        c.credit(MUSHROOM_MIN - 1);
        assert_eq!((c.left(0), c.left(3), c.left(1)), (Some(CRYSTAL_MIN - MUSHROOM_MIN + 1), Some(1), None));
        c.credit(CRYSTAL_MIN);
        assert!(c.ready(0) && c.ready(3));
        assert_eq!(c.nooks[0].grown, CRYSTAL_MIN, "nothing carries past grown");
    }

    #[test]
    fn helping_spends_violet_once_a_growth_and_never_finishes_it() {
        let (mut c, mut g) = awake();
        c.plant(3, &mut g, 0, mushrooms_wake(), &ALL);
        c.credit(MUSHROOM_MIN - 2);
        assert!(c.help(3, &mut g));
        assert_eq!((c.left(3), g.mana[PURPLE as usize]), (Some(1), POUR * 3 - WATER_COST));
        assert!(!c.help(3, &mut g), "once a growth");
        assert!(!c.help(0, &mut g), "an empty nook");
    }

    #[test]
    fn a_picked_mushroom_lands_in_the_pantry_and_regrows() {
        let (mut c, mut g) = awake();
        c.plant(3, &mut g, 0, mushrooms_wake(), &ALL);
        assert_eq!(c.pick(3, &mut g), None, "not grown yet");
        c.credit(MUSHROOM_MIN);
        assert_eq!(c.pick(3, &mut g), Some(Species::Glowcap));
        assert_eq!((g.food.clone(), g.herbarium.clone()), (vec![Species::Glowcap], vec![Species::Glowcap]));
        assert_eq!((c.left(3), c.nooks[3].regrowing), (Some(MUSHROOM_MIN), true));
        assert_eq!(c.pick(3, &mut g), None, "once");
    }

    #[test]
    fn the_bench_gives_one_use_of_the_unlocked_charm_and_the_crystal_returns_to_a_baby() {
        let mut c = Caves::default();
        c.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: CRYSTAL_MIN, ..Default::default() };
        let mut s = Satchel::default();
        assert_eq!(c.bench(0, &mut s), None, "the bomb charm is still locked");
        assert!(c.ready(0));
        s.unlock(16);
        let before = s.uses;
        assert_eq!(c.bench(0, &mut s), Some(2));
        assert_eq!(crate::satchel::NAMES[2], "bomb charm");
        assert_eq!(s.uses[2], before[2] + 1);
        assert_eq!(s.uses.iter().sum::<u32>(), before.iter().sum::<u32>() + 1, "only that one");
        assert_eq!((c.nooks[0].bud, c.left(0), c.nooks[0].regrowing), (Some(Bud::Crystal(Crystal::Ruby)), Some(CRYSTAL_MIN), true));
        assert_eq!(c.bench(0, &mut s), None, "a baby has no magic yet");
        c.credit(CRYSTAL_MIN);
        s.uses = [0; ITEMS]; // the free uses would fill the bench's cap
        assert_eq!(c.bench(0, &mut s), Some(2), "grown again");
        assert_eq!(charm_of(Crystal::Amethyst), 4);
        assert_eq!(crate::satchel::NAMES[4], "star charm");
    }

    #[test]
    fn the_bench_rests_while_the_satchel_holds_ten_charms_and_the_crystal_waits_grown() {
        let mut c = Caves::default();
        c.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: CRYSTAL_MIN, ..Default::default() };
        let mut s = Satchel::default();
        s.unlock(16);
        s.uses = [0; ITEMS];
        s.uses[2] = BENCH_CAP;
        assert_eq!(c.bench(0, &mut s), None, "full");
        assert!(c.ready(0) && !c.nooks[0].regrowing, "the crystal waits, grown");
        assert!(s.spend(2));
        assert_eq!(c.bench(0, &mut s), Some(2), "a use below the cap wakes the bench");
    }

    #[test]
    fn a_crystal_only_grows_for_an_unlocked_charm() {
        let mut only0 = [false; ITEMS];
        only0[0] = true;
        for roll in 0..200 {
            let (mut c, mut g) = awake();
            let Some(Bud::Crystal(x)) = c.plant(0, &mut g, roll, mushrooms_wake(), &only0) else { panic!("a crystal") };
            assert_eq!(charm_of(x), 0);
        }
        let (mut c, mut g) = awake();
        assert_eq!((c.plant(0, &mut g, 1, mushrooms_wake(), &[false; ITEMS]), g.mana[PURPLE as usize]), (None, POUR * 4), "no charm, nothing spent");
        assert_eq!(c.sleeps_till(0, mushrooms_wake(), &[false; ITEMS]), Some(10));
        assert_eq!(c.sleeps_till(0, mushrooms_wake(), &only0), None);
    }

    #[test]
    fn a_stuck_crystal_goes_into_any_unlocked_charm() {
        let mut c = Caves::default();
        c.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: CRYSTAL_MIN, ..Default::default() };
        let mut s = Satchel::default();
        s.unlock(10);
        assert_eq!(c.bench(0, &mut s), Some(0), "the comet charm, the only one awake");
    }

    #[test]
    fn mushroom_nooks_sleep_until_mushroom_seeds_can_drop() {
        let c = Caves::default();
        let w = mushrooms_wake();
        assert!(!crate::xp::seed_open(Species::Button, w - 1, true) && crate::xp::seed_open(Species::Button, w, true));
        assert_eq!((c.sleeps_till(3, w - 1, &ALL), c.sleeps_till(3, w, &ALL)), (Some(w), None));
    }

    #[test]
    fn every_charm_on_the_bench_is_a_different_item() {
        let mut v = CHARM_OF.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), 6);
        assert!(CHARM_OF.iter().all(|&k| k < crate::satchel::ITEMS));
        assert!(Species::ALL.iter().all(|s| s.grows_in_caves() == (s.info().1 == Category::Mushrooms)));
    }

    #[test]
    fn old_saves_load_with_empty_caves() {
        assert_eq!(serde_json::from_str::<Caves>("{}").unwrap(), Caves::default());
    }
}
