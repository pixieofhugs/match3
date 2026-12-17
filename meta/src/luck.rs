//! Lucky moments (#447, odds from #453): each rolls on the save's seeded RNG and keeps a hidden pity, like shimmer
//! blooms (`bloom::PITY`) and the sealed roll (`bonus`). Pity counters are never shown, luck never touches moves, and a
//! rare result is always better, never worse: pity and lifts only ever turn a result up.
use crate::garden::{AMBER, GREEN, PURPLE, ROSE, SUN};
use crate::kitchen::{Dish, Flavour};
use crate::satchel::ITEMS;
use crate::Save;
use serde::{Deserialize, Serialize};

/// Golden produce: about 1 in 25, and the next after this many without one.
pub const GOLDEN_ODDS: u64 = 25;
pub const GOLDEN_PITY: u32 = 40;
/// A perfect dish: about 1 in 12, and the next after this many without one.
pub const PERFECT_ODDS: u64 = 12;
pub const PERFECT_PITY: u32 = 25;
/// A shimmer animal on arrival: about 1 in 20, no pity (arrivals are few).
pub const ANIMAL_ODDS: u64 = 20;
/// Per thousand: one charm 70%, two 22%, rare 7%; handmade 1%, widening 6% a gift from the 46th, certain on the 60th.
const ONE: u64 = 700;
const TWO: u64 = 920;
const HANDMADE: u64 = 10;
const SOFT_STEP: u64 = 60;
pub const SOFT_FROM: u32 = 45;
pub const HARD_PITY: u32 = 60;
/// An attuned focus (#449, odds from #453) doubles its colour's moment: the odds, and how fast pity counts up.
pub const ATTUNE_BOOST: u64 = 2;

/// The satchel items (`satchel::NAMES` order) each flavour leans toward, in `Flavour` order (#436): sweet star charm, hearty comet,
/// spicy bomb, bright moon pin, cozy teacup twirl, sparkly shooting star or fairy swap.
const LIKES: [&[usize]; 6] = [&[4], &[0], &[2], &[1], &[6], &[5, 3]];
/// An item her last dish leans toward is this many times likelier than any other unlocked one: weighted, never fixed.
const LEAN: u64 = 6;

/// What a heart gift holds, worst to best.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tier {
    One,
    Two,
    Rare,
    Handmade,
}

impl Tier {
    fn up(self) -> Tier {
        match self {
            Tier::One => Tier::Two,
            Tier::Two => Tier::Rare,
            _ => Tier::Handmade,
        }
    }
}

/// A heart gift's shares in thousandths at `boost`: one charm, two, rare, handmade. The doubled tiers come out of the one-charm share.
fn shares(boost: u64) -> [u64; 4] {
    let (two, rare, handmade) = ((TWO - ONE) * boost, (1000 - TWO - HANDMADE) * boost, HANDMADE * boost);
    [1000 - two - rare - handmade, two, rare, handmade]
}

/// The hidden pity counters (rolls since each last hit) and the perfect dish's pay. Old saves start at zero.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Luck {
    since_golden: u32,
    since_perfect: u32,
    since_handmade: u32,
    since_crystal: u32,
    /// Perfect dishes collected and not yet fed: each lights one more star and lifts her next gift a tier.
    perfect_held: u32,
    lift: bool,
    /// The last thing she was fed, as a `Flavour` index: it leans which charm her next gift is (#436).
    #[serde(skip_serializing_if = "Option::is_none")]
    flavour: Option<u8>,
    /// The mana colour of the last settled session's attuned focus (#449): its moment rolls at `ATTUNE_BOOST` until the next settles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attuned: Option<u8>,
    /// The colour of the first lucky moment she met here (golden produce, perfect dish, crystal): it wakes the rune picker (#1460).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<u8>,
}

/// A shimmer animal on arrival. No pity, so no state: `roll` is the save's RNG.
pub fn roll_animal(roll: u64) -> bool {
    roll.is_multiple_of(ANIMAL_ODDS)
}

/// One 1-in-`odds` roll: `boost` of the `odds` faces win, and every miss counts `boost` toward the pity.
fn hit(since: &mut u32, pity: u32, odds: u64, roll: u64, boost: u64) -> bool {
    let won = *since >= pity || roll % odds < boost;
    *since = if won { 0 } else { *since + boost as u32 };
    won
}

impl Luck {
    /// The boost the colour `gem`'s moment rolls at: `ATTUNE_BOOST` when the last settled session was attuned to it, else 1.
    pub fn boost(&self, gem: u8) -> u64 {
        if self.attuned == Some(gem) { ATTUNE_BOOST } else { 1 }
    }

    /// The reveal when colour `gem`'s moment hits (`hit`) under a focus attuned to it: "your amber focus made a perfect dish ✨".
    pub fn reveal(&self, gem: u8, hit: bool, what: &str) -> Option<String> {
        (hit && self.attuned == Some(gem)).then(|| format!("your {} focus made {what} \u{2728}", crate::garden::name(gem)))
    }

    /// Remembers the first lucky moment's colour; passes `won` through.
    fn met(&mut self, gem: u8, won: bool) -> bool {
        if won {
            self.first.get_or_insert(gem);
        }
        won
    }

    /// The colour of the first lucky moment she has met (a shimmer bloom counts as mint), if any.
    pub fn first_lucky(&self, shimmers: bool) -> Option<u8> {
        self.first.or(shimmers.then_some(GREEN))
    }

    /// Golden produce (an egg, cream, honey or wool) as the Barn makes it.
    pub fn roll_golden(&mut self, roll: u64) -> bool {
        self.roll_golden_loved(roll, false)
    }

    /// `roll_golden` for an animal she petted today (#1250): it rolls at least at `ATTUNE_BOOST`, never stacked on an attuned focus.
    pub fn roll_golden_loved(&mut self, roll: u64, loved: bool) -> bool {
        let b = self.boost(SUN).max(if loved { ATTUNE_BOOST } else { 1 });
        let won = hit(&mut self.since_golden, GOLDEN_PITY, GOLDEN_ODDS, roll, b);
        self.met(SUN, won)
    }

    /// A perfect dish as it comes off the stove.
    pub fn roll_perfect(&mut self, roll: u64) -> bool {
        let b = self.boost(AMBER);
        let won = hit(&mut self.since_perfect, PERFECT_PITY, PERFECT_ODDS, roll, b);
        self.met(AMBER, won)
    }

    /// A shimmer crystal, as blooms shimmer (`bloom::SHIMMER_ODDS`, `bloom::PITY`).
    pub fn roll_crystal(&mut self, roll: u64) -> bool {
        let b = self.boost(PURPLE);
        let won = hit(&mut self.since_crystal, crate::bloom::PITY, crate::bloom::SHIMMER_ODDS, roll, b);
        self.met(PURPLE, won)
    }

    /// What her next heart gift holds. A perfect dish's lift moves it up one tier; the 60th gift is handmade at the latest.
    pub fn roll_tier(&mut self, roll: u64) -> Tier {
        let (r, b) = (roll % 1000, self.boost(ROSE));
        let [one, two, ..] = shares(b);
        let widen = HANDMADE * b + SOFT_STEP * u64::from(self.since_handmade.saturating_sub(SOFT_FROM - 1));
        let mut t = if self.since_handmade >= HARD_PITY - 1 || r >= 1000u64.saturating_sub(widen) {
            Tier::Handmade
        } else if r < one {
            Tier::One
        } else if r < one + two {
            Tier::Two
        } else {
            Tier::Rare
        };
        if std::mem::take(&mut self.lift) {
            t = t.up();
        }
        self.since_handmade = if t == Tier::Handmade { 0 } else { self.since_handmade + b as u32 };
        t
    }

    /// She was fed something of flavour `f`.
    pub(crate) fn tasted(&mut self, f: Flavour) {
        self.flavour = Some(f as u8);
    }

    /// Her next gift moves up a tier (her wish dish, #436).
    pub(crate) fn lift_gift(&mut self) {
        self.lift = true;
    }

    /// Which unlocked satchel item her gift is: weighted by the last flavour fed, so the liked ones are `LEAN` times
    /// likelier, never certain. None when nothing is unlocked yet.
    pub(crate) fn charm(&self, unlocked: &[bool; ITEMS], roll: u64) -> Option<usize> {
        let likes = self.flavour.and_then(|f| LIKES.get(f as usize)).copied().unwrap_or(&[]);
        let w = |k: usize| if likes.contains(&k) { LEAN } else { 1 };
        let mut r = roll % (0..ITEMS).filter(|&k| unlocked[k]).map(w).sum::<u64>().max(1);
        (0..ITEMS).filter(|&k| unlocked[k]).find(|&k| r < w(k) || { r -= w(k); false })
    }

    /// A dish is fed: a held perfect one lights one more star and lifts the next gift.
    pub(crate) fn feed_perfect(&mut self) -> u32 {
        let perfect = self.perfect_held > 0;
        self.perfect_held -= perfect as u32;
        self.lift |= perfect;
        perfect as u32
    }
}

impl Save {
    /// Collects burner `i`'s dish and rolls it for perfect (`Luck::feed_perfect` pays it when fed). The bool is whether it was.
    pub fn collect_dish(&mut self, i: usize) -> Option<(Dish, bool)> {
        let d = self.kitchen.collect(i)?;
        let perfect = self.luck.roll_perfect(self.rewards.next());
        self.luck.perfect_held += perfect as u32;
        if !std::mem::replace(&mut self.kitchen.collected, true) && self.dish_want.is_none() {
            self.roll_wish(); // her first dish: the next wish may be one (#1488)
        }
        Some((d, perfect))
    }

    /// `Caves::bench` with the crystal rolled for a shimmer, which melts into triple the charm. Returns (charm, shimmer).
    pub fn bench_crystal(&mut self, i: usize) -> Option<(usize, bool)> {
        let k = self.caves.bench(i, &mut self.satchel)?;
        let shimmer = self.luck.roll_crystal(self.rewards.next());
        if shimmer {
            self.satchel.give_back(k);
            self.satchel.give_back(k);
        }
        Some((k, shimmer))
    }

    /// Forges a ripe crystal into the chosen mana and starts regrowth. An invalid choice leaves the crystal and RNG untouched.
    pub fn melt_crystal(&mut self, i: usize, colour: u8) -> Option<crate::caves::Melt> {
        let crate::garden::Bud::Crystal(c) = self.caves.nooks.get(i)?.bud? else { return None };
        if colour as usize >= self.garden.mana.len() || crate::caves::forge_colour(c).is_some_and(|fixed| fixed != colour) {
            return None;
        }
        self.caves.melt(i)?;
        let shimmer = self.luck.roll_crystal(self.rewards.next());
        let balance = &mut self.garden.mana[colour as usize];
        let before = *balance;
        *balance = before.saturating_add(crate::garden::POUR * if shimmer { 3 } else { 1 });
        Some(crate::caves::Melt { colour, before, paid: *balance - before, shimmer })
    }
}

/// The odds sheet's lines (the first is its title), in plain words, from the constants the rolls use, at the odds an
/// attuned focus of colour `attuned` gives its own moment.
pub fn odds_lines(attuned: Option<u8>) -> Vec<String> {
    let l = Luck { attuned, ..Default::default() };
    let one_in = |odds: u64, gem: u8| odds as f64 / l.boost(gem) as f64;
    // handmade pays what rare does (energy.rs `gifted`) until #445, so the sheet folds it in
    let [one, two, rare, handmade] = shares(l.boost(ROSE)).map(|x| x / 10);
    let rare = rare + handmade;
    vec![
        "what luck can bring".into(),
        format!("golden eggs, cream, honey and wool: about 1 in {}", one_in(GOLDEN_ODDS, SUN)),
        format!("a perfect dish: about 1 in {}", one_in(PERFECT_ODDS, AMBER)),
        format!("{one}% of gifts are one charm, {two}% two, {rare}% a grown crystal (two charms if the caves are full or still asleep)"),
        format!("a shimmer animal arriving: about 1 in {ANIMAL_ODDS}"),
        format!("a shimmer bloom: about 1 in {}", one_in(crate::bloom::SHIMMER_ODDS, GREEN)),
        format!("a shimmer crystal: about 1 in {}", one_in(crate::bloom::SHIMMER_ODDS, PURPLE)),
        format!("something special always comes within {HARD_PITY} gifts"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::SKY;

    /// The save's RNG from a fixed seed, as every caller draws it.
    fn rng(seed: u64) -> impl FnMut() -> u64 {
        let mut r = crate::bonus::Rewards { rng: seed, ..Default::default() };
        move || r.next()
    }

    /// A roll no 1-in-N odds hit.
    const MISS: u64 = 1;

    #[test]
    fn pity_guarantees_each_moment_within_its_count() {
        type Roll = Box<dyn FnMut(&mut Luck) -> bool>;
        let rolls: [(u32, Roll); 3] = [
            (GOLDEN_PITY, Box::new(|l| l.roll_golden(MISS))),
            (PERFECT_PITY, Box::new(|l| l.roll_perfect(MISS))),
            (crate::bloom::PITY, Box::new(|l| l.roll_crystal(MISS))),
        ];
        for (pity, mut f) in rolls {
            let mut l = Luck::default();
            assert!((0..pity).all(|_| !f(&mut l)), "misses before the pity roll");
            assert!(f(&mut l), "the roll after {pity} misses always hits");
            assert!(!f(&mut l), "and the count starts over");
        }
        // handmade: the 60th gift at the latest, on fixed seeds and on the worst luck
        for seed in [1, 2, 3, 99] {
            let (mut l, mut next, mut since) = (Luck::default(), rng(seed), 0);
            for _ in 0..5000 {
                since = if l.roll_tier(next()) == Tier::Handmade { 0 } else { since + 1 };
                assert!(since < HARD_PITY, "seed {seed}: {since} gifts without a handmade one");
            }
        }
        let mut l = Luck::default();
        let run: Vec<Tier> = (0..HARD_PITY).map(|_| l.roll_tier(0)).collect();
        assert_eq!(run.iter().filter(|&&t| t == Tier::Handmade).count(), 1, "worst luck still gets one in 60");
        assert_eq!(run[(HARD_PITY - 1) as usize], Tier::Handmade);
    }

    #[test]
    fn the_odds_are_about_what_the_sheet_says() {
        let mut next = rng(11);
        let n = 20_000;
        let mut l = Luck::default();
        let tiers: Vec<Tier> = (0..n).map(|_| l.roll_tier(next())).collect();
        let pct = |t: Tier| tiers.iter().filter(|&&x| x == t).count() * 100 / n;
        let got = [pct(Tier::One), pct(Tier::Two), pct(Tier::Rare)];
        assert!((66..=72).contains(&got[0]) && (20..=24).contains(&got[1]) && (6..=9).contains(&got[2]), "{got:?}");
        assert!(roll_animal(0) && !roll_animal(1));
        assert!((0..n).filter(|_| roll_animal(next())).count() * 100 / n < 7);
    }

    #[test]
    fn a_rare_result_is_always_better_never_worse() {
        let mut next = rng(5);
        for _ in 0..2000 {
            let (roll, since) = (next(), (next() % 60) as u32);
            let plain = Luck { since_handmade: since, ..Default::default() }.roll_tier(roll);
            let lifted = Luck { since_handmade: since, lift: true, ..Default::default() }.roll_tier(roll);
            assert!(lifted >= plain, "a lift never lowers {plain:?}");
            assert!(plain >= Luck::default().roll_tier(roll), "pity never lowers a result");
        }
        assert_eq!(Luck { lift: true, ..Default::default() }.roll_tier(0), Tier::Two);
        assert_eq!(Luck { lift: true, ..Default::default() }.roll_tier(999), Tier::Handmade);
    }

    #[test]
    fn a_perfect_dish_lights_one_more_star_and_lifts_the_next_gift_once() {
        use crate::energy::dish_stars;
        let mut s = Save::new();
        s.kitchen.dishes[Dish::FruitCup as usize] = 2;
        s.luck.perfect_held = 1;
        s.feed_dish(Dish::FruitCup);
        assert_eq!(s.garden.energy, dish_stars(Dish::FruitCup) + 1);
        assert_eq!(s.luck.clone().roll_tier(0), Tier::Two, "her next gift moves up a tier");
        s.luck.roll_tier(0); // the gift is rolled; the lift is spent
        s.feed_dish(Dish::FruitCup);
        assert_eq!(s.garden.energy, 2 * dish_stars(Dish::FruitCup) + 1, "a plain dish lights its own stars");
        assert_eq!(s.luck.clone().roll_tier(0), Tier::One);
    }

    #[test]
    fn collecting_rolls_perfect_on_the_save_rng_and_holds_it_until_fed() {
        let mut s = Save::new();
        s.rewards.rng = 3;
        s.luck.since_perfect = PERFECT_PITY;
        s.kitchen.burners[0] = crate::kitchen::Burner { dish: Some(Dish::FruitCup), done_min: Dish::FruitCup.minutes(), ..Default::default() };
        assert_eq!(s.collect_dish(0), Some((Dish::FruitCup, true)), "pity makes it perfect");
        assert_eq!(s.collect_dish(0), None);
        assert_eq!(s.luck.perfect_held, 1);
    }

    #[test]
    fn her_first_collected_dish_rolls_her_wish() {
        let level = crate::kitchen::wakes();
        let ready = crate::kitchen::Burner { dish: Some(Dish::FruitCup), done_min: Dish::FruitCup.minutes(), ..Default::default() };
        let dished = (0..20u64).any(|rng| {
            let mut s = Save::new();
            s.progress.xp = crate::xp::xp_for(level);
            s.rewards.rng = rng;
            s.kitchen.burners[0] = ready;
            s.collect_dish(0);
            assert!(s.kitchen.collected);
            let wish = (s.want, s.dish_want);
            s.kitchen.burners[0] = ready;
            s.collect_dish(0);
            assert_eq!((s.want, s.dish_want), wish, "only the first dish rolls");
            wish.1.is_some()
        });
        assert!(dished, "the first dish's roll can bring a dish wish");
    }

    #[test]
    fn only_an_attuned_hit_is_revealed() {
        let l = Luck { attuned: Some(AMBER), ..Default::default() };
        assert_eq!(l.reveal(AMBER, true, "a perfect dish").as_deref(), Some("your amber focus made a perfect dish \u{2728}"));
        assert_eq!(l.reveal(AMBER, false, "a perfect dish"), None);
        assert_eq!(l.reveal(PURPLE, true, "a shimmer crystal"), None);
        assert_eq!(Luck::default().reveal(AMBER, true, "a perfect dish"), None);
    }

    /// A roll no 1-in-N odds hit, even doubled.
    const MISS2: u64 = 7;

    #[test]
    fn an_attuned_focus_doubles_its_moment_and_leaves_the_others() {
        let at = |g| Luck { attuned: Some(g), ..Default::default() };
        // odds: of the `odds` faces a roll can land on, a plain one wins 1 and an attuned one 2
        type Roll = fn(&mut Luck, u64) -> bool;
        let moments: [(u8, u64, Roll); 3] = [
            (SUN, GOLDEN_ODDS, Luck::roll_golden),
            (AMBER, PERFECT_ODDS, Luck::roll_perfect),
            (PURPLE, crate::bloom::SHIMMER_ODDS, Luck::roll_crystal),
        ];
        for (gem, odds, f) in moments {
            let wins = |l: Luck| (0..odds).filter(|&r| f(&mut l.clone(), r)).count();
            assert_eq!((wins(Luck::default()), wins(at(gem))), (1, 2), "gem {gem} doubles");
            for other in (0..6).filter(|&o| o != gem) {
                assert_eq!(wins(at(other)), 1, "gem {other} leaves gem {gem} alone");
            }
            // pity: the misses before the sure hit are halved
            let misses = |mut l: Luck| (0..).take_while(|_| !f(&mut l, MISS2)).count() as u32;
            let pity = match gem { SUN => GOLDEN_PITY, AMBER => PERFECT_PITY, _ => crate::bloom::PITY };
            assert_eq!((misses(Luck::default()), misses(at(gem)), misses(at((gem + 1) % 6))), (pity, pity.div_ceil(2), pity));
        }
        // heart gifts (rose): per thousand, 700/220/70/10 become 400/440/140/20
        let split = |l: Luck| {
            let mut n = [0; 4];
            (0..1000).for_each(|r| n[l.clone().roll_tier(r) as usize] += 1);
            n
        };
        assert_eq!(split(Luck::default()), [700, 220, 70, 10]);
        assert_eq!(split(at(ROSE)), [400, 440, 140, 20]);
        assert_eq!(split(at(AMBER)), [700, 220, 70, 10]);
        // and the gift pity counts twice as fast: the sure handmade gift comes at the 31st, not the 60th
        let first = |mut l: Luck| (1..).find(|_| l.roll_tier(0) == Tier::Handmade).unwrap();
        assert_eq!((first(Luck::default()), first(at(ROSE))), (60, 31));
    }

    #[test]
    fn pouring_costs_three_and_a_first_minute_cancel_gives_it_back() {
        const T0: u64 = 1_000_000;
        let mut s = Save::new();
        s.garden.mana[AMBER as usize] = 4;
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        assert!(s.attune(AMBER));
        assert_eq!((s.garden.mana[AMBER as usize], s.focus.as_ref().unwrap().attune), (1, Some(AMBER)));
        assert!(!s.attune(AMBER), "short of 3: nothing spent");
        assert_eq!(s.garden.mana[AMBER as usize], 1);
        s.end_early(T0 + 59);
        assert_eq!((s.garden.mana[AMBER as usize], s.focus.as_ref().unwrap().attune), (4, None));
        s.begin(T0 + 100, crate::focus::DEFAULT_PRESET);
        s.attune(AMBER);
        s.end_early(T0 + 100 + 61);
        assert_eq!((s.garden.mana[AMBER as usize], s.focus.as_ref().unwrap().attune), (1, Some(AMBER)), "a later stop keeps the pour");
    }

    #[test]
    fn a_settled_attuned_session_sets_the_luck_and_a_finished_study_brings_a_bonus_blueprint() {
        use crate::research::{Study, Tube, STUDY_MIN};
        const T0: u64 = 1_000_000;
        let mut s = Save::new();
        s.garden.mana[SKY as usize] = 3;
        s.research.learned.push(Study::BarnPlans);
        s.research.tubes[0] = Tube { study: Some(Study::Coop), done_min: STUDY_MIN - 25 };
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        assert!(s.attune(SKY));
        let f = s.focus.as_mut().unwrap();
        f.recalc(T0 + 25 * 60, &mut s.bank, &[]);
        assert!(s.settle(T0 + 25 * 60, 0));
        assert_eq!(s.luck.attuned, Some(SKY));
        assert_eq!(s.research.learned, vec![Study::BarnPlans, Study::Coop, Study::Stall]);
        assert_eq!(s.focus.as_ref().unwrap().found, Some(crate::focus::Find::Study));
        // none left to give: the other tube's study gets half a study's minutes
        let mut r = crate::research::Research { learned: Study::ALL.into_iter().filter(|&st| st != Study::CloudPen).collect(), ..Default::default() };
        r.tubes[1] = Tube { study: Some(Study::CloudPen), done_min: 0 };
        assert!(r.bonus() && r.tubes[1].done_min == STUDY_MIN / 2);
        r.tubes = Default::default();
        r.learned = Study::ALL.to_vec();
        assert!(!r.bonus(), "nothing left to give");
    }

    #[test]
    fn the_odds_sheet_shows_the_attuned_odds() {
        let sheet = |g| odds_lines(g).join("\n");
        assert!(sheet(Some(ROSE)).contains("40% of gifts are one charm, 44% two, 16% a grown crystal (two charms if the caves are full or still asleep)"));
        assert!(sheet(Some(AMBER)).contains("a perfect dish: about 1 in 6\n"));
        assert!(sheet(Some(SUN)).contains("about 1 in 12.5"));
        assert!(sheet(Some(GREEN)).contains("a shimmer bloom: about 1 in 15"));
        assert!(sheet(Some(PURPLE)).contains("a shimmer crystal: about 1 in 15"));
        assert!(sheet(Some(AMBER)).contains("golden eggs, cream, honey and wool: about 1 in 25") && sheet(None).contains("a perfect dish: about 1 in 12\n"));
    }

    #[test]
    fn old_saves_load_with_fresh_luck() {
        assert_eq!(serde_json::from_str::<Luck>("{}").unwrap(), Luck::default());
    }

    #[test]
    fn the_sheet_is_lowercase_and_reads_the_gift_odds() {
        let lines = odds_lines(None);
        assert!(lines.iter().all(|l| *l == l.to_lowercase()));
        assert!(lines.concat().contains("70% of gifts are one charm, 22% two, 8% a grown crystal (two charms if the caves are full or still asleep)"));
    }

    #[test]
    fn a_shimmer_crystal_pays_triple_and_the_next_bench_pays_one() {
        use crate::caves::{Nook, CRYSTAL_MIN};
        use crate::garden::{Bud, Crystal};
        let mut s = Save::new();
        s.satchel.unlocked = [true; crate::satchel::ITEMS];
        s.rewards.rng = 3;
        let ripe = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[0] = ripe;
        s.luck.since_crystal = crate::bloom::PITY;
        let (k, shimmer) = s.bench_crystal(0).unwrap();
        assert!(shimmer);
        assert_eq!(s.satchel.uses[k], 3);
        s.caves.nooks[0] = ripe;
        assert_eq!(s.bench_crystal(0), Some((k, false)));
        assert_eq!(s.satchel.uses[k], 4);
    }

    #[test]
    fn the_forge_pays_only_mana_and_commits_a_diamond_only_with_a_valid_choice() {
        use crate::caves::{forge_colour, Nook, CRYSTAL_MIN};
        use crate::garden::{Bud, Crystal, POUR, PURPLE};
        for c in Crystal::ALL {
            for colour in 0..=6 {
                let mut s = Save::new();
                s.starshine = 43;
                s.rewards.rng = 3;
                s.caves.nooks[0] = Nook { bud: Some(Bud::Crystal(c)), grown: CRYSTAL_MIN, ..Default::default() };
                s.luck.since_crystal = crate::bloom::PITY;
                let before = s.to_json();
                let result = s.melt_crystal(0, colour);
                if colour > PURPLE || forge_colour(c).is_some_and(|fixed| colour != fixed) {
                    assert!(result.is_none());
                    assert_eq!(s.to_json(), before);
                    continue;
                }
                let melt = result.unwrap();
                assert!(melt.shimmer);
                assert_eq!((melt.colour, melt.paid), (colour, 3 * POUR));
                assert_eq!(s.garden.mana, std::array::from_fn(|i| if i == colour as usize { 3 * POUR } else { 0 }));
                assert_eq!(s.starshine, 43);
                assert!(s.caves.nooks[0].regrowing && s.melt_crystal(0, colour).is_none());
                s.caves.credit(CRYSTAL_MIN);
                assert_eq!(s.melt_crystal(0, colour).unwrap().paid, POUR);
            }
        }
    }
}
