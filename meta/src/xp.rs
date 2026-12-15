//! XP, player levels and kingdom progress (PRODUCT.md section 5). XP measures you: one per focused minute
//! (and daily questions, #13, through `grant_xp`). Reaching a player level unlocks its rows of `UNLOCKS`.
//! Kingdom progress measures the puzzle: one step per level win.
use crate::barn::Animal;
use crate::garden::Species::{self, *};
use crate::garden::{Bud, Category, Garden, PURPLE};
use crate::Save;
use serde::{Deserialize, Serialize};

/// XP per focused (paid) minute.
pub const XP_PER_MINUTE: u32 = 1;
/// Total XP for levels 1 to 7, front-loaded (#855): the first session, even the short 10-minute one (#1254), reaches level 2 (the Kitchen), the
/// Barn comes about day 3 and the Caves about day 5 at one session a day (with the daily question).
pub const CURVE: [u32; 7] = [0, 10, 75, 150, 275, 450, 700];
/// Past `CURVE`, going from level n to n + 1 costs `STEP * n` XP: level 8 at 1225, level 10 at 2500.
pub const STEP: u32 = 75;
/// Pots the garden starts with; each `Unlock::Pot` adds one. Main draws four.
pub const START_POTS: usize = 3;
/// Seeds a level-1 player can win: four commons, and every pair of them is a dish (#866).
pub const START_SEEDS: [Species; 4] = [Strawberry, Blueberry, Corn, Kale];

/// The places that wake as an unlock; the Garden is always awake, so it is not one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Kitchen,
    Caves,
    Barn,
}

impl Place {
    pub const ALL: [Place; 3] = [Place::Kitchen, Place::Caves, Place::Barn];

    /// Its name in copy and on the Main spots.
    pub fn name(self) -> &'static str {
        ["kitchen", "caves", "barn"][self as usize]
    }

    /// The place a spot's name stands for; none for the Garden, which never wakes.
    pub fn by_name(name: &str) -> Option<Place> {
        Place::ALL.into_iter().find(|p| p.name() == name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unlock {
    /// Another pot.
    Pot,
    /// A mana colour gets its job (purple grows crystals).
    Colour(u8),
    /// Wins can pay these seeds; the name is what the player is told.
    Seeds(&'static str, &'static [Species]),
    /// A place on Main wakes.
    Place(Place),
    /// An animal arrives in the Barn.
    Animal(Animal),
    /// The Kitchen lights another burner.
    Burner,
}

/// One row of `UNLOCKS`: the player level and what it wakes.
pub type Row = (u32, Unlock);

/// Everything that wakes, by the level it wakes at: sorted by level, rows may share one, and a playtest change is a
/// one-line edit. On #855's curve at one session a day (`examples/month.rs`): kitchen day 1, barn, hen and tomato
/// day 3, caves, violet and cow day 6, the 3rd burner and bees day 11, cloud-sheep day 18. Inputs wake before the
/// places that use them: tomato with the hen (the omelette), violet with the Caves (its gems deal there). Flowers and carnivorous plants get rows once their art lands (design/plants.md);
/// past the table a level unlocks nothing yet.
pub const UNLOCKS: [Row; 21] = [
    (2, Unlock::Place(Place::Kitchen)),
    (2, Unlock::Seeds("edamame", &[Edamame])),
    (2, Unlock::Seeds("bok choy", &[BokChoy])),
    (3, Unlock::Seeds("pumpkin", &[Pumpkin])),
    (3, Unlock::Seeds("tomato", &[Tomato])),
    (3, Unlock::Place(Place::Barn)),
    (3, Unlock::Animal(Animal::Hen)),
    (4, Unlock::Colour(PURPLE)),
    (4, Unlock::Pot),
    (4, Unlock::Place(Place::Caves)),
    (4, Unlock::Animal(Animal::Cow)),
    (4, Unlock::Seeds("cherry", &[Cherry])),
    (4, Unlock::Seeds("peach", &[Peach])),
    (5, Unlock::Seeds("watermelon", &[Watermelon])),
    (5, Unlock::Burner),
    (5, Unlock::Animal(Animal::Bees)),
    (6, Unlock::Seeds("mushrooms", &[Button, Enoki, Chanterelle, Morel])),
    (6, Unlock::Animal(Animal::Sheep)),
    (8, Unlock::Seeds("dragonfruit", &[Dragonfruit])),
    (9, Unlock::Seeds("toadstool", &[Toadstool])),
    (10, Unlock::Seeds("glowcap", &[Glowcap])),
];

/// The player's XP and the kingdom's progress. Old saves load with both at 0 (level 1).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub xp: u32,
    /// Levels won, ever, replays included.
    pub wins: u32,
    /// The furthest level won (1-based): the kingdom's progress, and where play resumes on launch.
    pub reached: u32,
    /// The homecoming card (#1039) has shown: it shows once, the first time `reached` hits the last level.
    pub home_seen: bool,
    /// The level (1-based) last lost and not won since, 0 for none: its retry's hint comes sooner (#1255).
    #[serde(skip_serializing_if = "is_zero")]
    pub lost: u32,
    /// Wins in a row that beat par (#1007), capped at 3: three makes the idle hint patient (#1255).
    #[serde(skip_serializing_if = "is_zero")]
    pub par_run: u8,
}

fn is_zero<T: Default + PartialEq>(n: &T) -> bool {
    *n == T::default() // keeps a fresh save's JSON as it was before these fields
}

/// The kingdom's level count; `from_json` clamps an old save's `wins` to it.
// shortcut: hard-coded 100 (levels/0001..0100), because meta can't see the level files; an app test fails until it is raised.
pub const KINGDOM_LEVELS: u32 = 100;

/// Total XP needed to reach `level`.
pub fn xp_for(level: u32) -> u32 {
    let top = CURVE.len() as u32;
    match CURVE.get(level.max(1) as usize - 1) {
        Some(&xp) => xp,
        None => CURVE[top as usize - 1] + STEP * (level * (level - 1) - top * (top - 1)) / 2,
    }
}

/// The player level `xp` reached on #12's old curve (75 × n a level), for saves from before #855.
pub fn old_level(xp: u32) -> u32 {
    (1..).find(|&n| STEP * n * (n + 1) / 2 > xp).unwrap_or(1)
}

impl Progress {
    /// The player level, from 1.
    pub fn level(&self) -> u32 {
        (1..).find(|&n| xp_for(n + 1) > self.xp).unwrap_or(1)
    }
    /// Records a win of the level at index `idx`.
    pub fn won(&mut self, idx: usize) {
        self.wins += 1;
        self.reached = self.reached.max(idx as u32 + 1);
        if self.lost == idx as u32 + 1 {
            self.lost = 0;
        }
    }
    /// A win's par result (#1255): extends the streak of par-beaten wins, or breaks it.
    pub fn par(&mut self, beaten: bool) {
        self.par_run = if beaten { (self.par_run + 1).min(3) } else { 0 };
    }
    /// The level index to start on, of `n`: the one after the furthest won, wrapping after the last.
    pub fn start(&self, n: usize) -> usize {
        self.reached as usize % n.max(1)
    }
    /// She has walked all `n` levels: the wrap now replays them (#1039).
    pub fn home(&self, n: usize) -> bool {
        self.reached as usize >= n && n > 0
    }
    /// The homecoming card is due: home, and it has not shown yet.
    pub fn home_due(&self, n: usize) -> bool {
        self.home(n) && !self.home_seen
    }
    /// The kingdom as (levels reached, levels there are), never past the end.
    pub fn kingdom(&self, n: usize) -> (u32, usize) {
        (self.reached.min(n as u32), n)
    }
}

/// The level whose row in `UNLOCKS` is `u`, for "unlocks at level N".
pub fn level_of(u: Unlock) -> Option<u32> {
    UNLOCKS.iter().find(|r| r.1 == u).map(|r| r.0)
}

/// Every row unlocked at `level`, in table order.
pub fn unlocked(level: u32) -> &'static [Row] {
    &UNLOCKS[..UNLOCKS.partition_point(|r| r.0 <= level)]
}

/// Whether `cat` shows at `level`: unlocked, or the garden already holds one as a seed, in a pot or in the
/// herbarium (old saves start at level 1), so nothing the player owns hides behind a lock.
pub fn category_open(cat: Category, level: u32, g: &Garden) -> bool {
    let potted = g.pots.iter().filter_map(|p| match p {
        Some(Bud::Plant(s)) => Some(*s),
        _ => None,
    });
    cat.unlocked(level) || g.seeds.iter().chain(&g.herbarium).copied().chain(potted).any(|s| s.info().1 == cat)
}

/// Whether a win can pay `s` at `level`. Mushroom seeds wait for the Caves, where they grow (#439).
pub fn seed_open(s: Species, level: u32) -> bool {
    let row = START_SEEDS.contains(&s) || unlocked(level).iter().any(|r| matches!(r.1, Unlock::Seeds(_, l) if l.contains(&s)));
    row && (!s.grows_in_caves() || level >= crate::caves::wakes())
}

/// Whether mana `colour` has a job yet at `level`. Green always does; the rest need an `Unlock::Colour`.
pub fn colour_open(colour: u8, level: u32) -> bool {
    colour == crate::garden::GREEN || unlocked(level).iter().any(|r| r.1 == Unlock::Colour(colour))
}

/// Pots the garden has at `level`.
pub fn pots(level: u32) -> usize {
    START_POTS + unlocked(level).iter().filter(|r| r.1 == Unlock::Pot).count()
}

/// The level that wakes the next sleeping plot after `level`, if the table has one.
pub fn next_pot_level(level: u32) -> Option<u32> {
    UNLOCKS.iter().find(|r| r.1 == Unlock::Pot && r.0 > level).map(|r| r.0)
}

/// Adds `n` XP (focused minutes, or #13's daily question) and applies any level-ups: new pots appear empty.
/// Returns what the new levels unlocked, in order, so the caller can show it.
pub fn grant_xp(save: &mut Save, n: u32) -> &'static [Row] {
    let before = save.progress.level();
    save.progress.xp = save.progress.xp.saturating_add(n);
    let level = save.progress.level();
    let pots = pots(level);
    if save.garden.pots.len() < pots {
        save.garden.pots.resize(pots, None);
    }
    &unlocked(level)[unlocked(before).len()..]
}

impl Save {
    /// What the player levels since `told` unlocked (#856), in table order: the level-up card's rows.
    pub fn news(&self) -> &'static [Row] {
        let all = unlocked(self.progress.level());
        &all[unlocked(self.told).len().min(all.len())..]
    }
    /// The level-up card was shown: its rows are no longer news.
    pub fn told_news(&mut self) {
        self.told = self.progress.level();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::{Session, DEFAULT_PRESET};
    use crate::garden::GREEN;

    #[test]
    fn the_curve_starts_at_level_one() {
        let at = |xp| Progress { xp, ..Default::default() }.level();
        assert_eq!([at(0), at(9), at(10), at(74), at(75), at(150), at(275), at(450), at(699), at(700), at(1225), at(2500)], [1, 1, 2, 2, 3, 4, 5, 6, 6, 7, 8, 10]);
        assert!((1..40).all(|n| xp_for(n + 1) > xp_for(n)), "every level costs something");
        assert_eq!([old_level(74), old_level(75), old_level(224), old_level(225)], [1, 2, 2, 3], "#12's curve, for old saves");
    }

    #[test]
    fn level_ups_unlock_in_table_order() {
        let mut s = Save::new();
        assert_eq!(s.garden.pots.len(), START_POTS);
        assert!(!colour_open(PURPLE, 1) && colour_open(GREEN, 1));
        let mut got = vec![];
        for _ in 0..200 {
            got.extend_from_slice(grant_xp(&mut s, 25));
        }
        assert_eq!(got, UNLOCKS, "each unlock once, in order");
        let got: Vec<_> = got.iter().map(|r| r.0).collect();
        assert!(got.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(s.garden.pots.len(), 4);
        // one level at a time: level 2 is the kitchen, level 4 violet and the fourth pot
        let mut s = Save::new();
        assert_eq!(grant_xp(&mut s, 9), []);
        assert_eq!(grant_xp(&mut s, 1), &UNLOCKS[..3], "the Kitchen and its two seeds");
        let got = grant_xp(&mut s, 150 - 10);
        assert!(got.contains(&(3, Unlock::Seeds("pumpkin", &[Pumpkin]))) && got.contains(&(4, Unlock::Pot)));
        assert_eq!((s.progress.level(), s.garden.pots.len()), (4, 4));
        assert_eq!(level_of(Unlock::Pot), Some(4));
    }

    #[test]
    fn level_ups_stay_news_until_told_and_old_saves_hear_the_new_curve() {
        let mut s = Save::new();
        assert!(s.news().is_empty());
        grant_xp(&mut s, 10);
        assert_eq!(s.news(), &UNLOCKS[..3]);
        grant_xp(&mut s, 65); // a second level before the card showed: both levels' rows, in order
        assert_eq!(s.news().len(), 7);
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.news(), s.news(), "kept through an app kill");
        s.told_news();
        assert!(s.news().is_empty());
        // her phone: level 1 on #12's curve at 60 XP, which #855's curve makes level 2
        let mut v: serde_json::Value = serde_json::from_str(&Save::new().to_json()).unwrap();
        v["progress"]["xp"] = 60.into();
        v.as_object_mut().unwrap().remove("told");
        let old = Save::from_json(&v.to_string()).unwrap();
        assert_eq!((old.told, old.news()), (1, &UNLOCKS[..3]));
        v["progress"]["xp"] = 230.into(); // level 3 on the old curve, 5 on the new: only levels 4 and 5 are news
        let old = Save::from_json(&v.to_string()).unwrap();
        assert!(old.told == 3 && old.news().iter().all(|r| r.0 > 3) && !old.news().is_empty());
    }

    #[test]
    fn categories_and_species_open_with_the_level() {
        assert!(Category::Veggies.unlocked(1) && Category::Fruits.unlocked(1));
        assert!(!Category::Mushrooms.unlocked(5) && Category::Mushrooms.unlocked(6));
        assert!(!Category::Flowers.unlocked(99) && !Category::Carnivorous.unlocked(99));
        assert!(!seed_open(Tomato, 2) && seed_open(Tomato, 3));
        // pins the ordering that keeps the caves clause in `seed_open` from ever deciding alone
        let caves = crate::caves::wakes();
        assert!(UNLOCKS.iter().filter(|r| matches!(r.1, Unlock::Seeds(_, l) if l.iter().any(|s| s.grows_in_caves()))).all(|r| caves <= r.0), "mushroom seeds wait for the Caves");
        let mut g = crate::garden::Garden::default();
        for r in 0..300 {
            assert!(START_SEEDS.contains(&g.win_purse(&crate::garden::Purse::default(), [1; 6], r, 1, false, false).0));
        }
        g.mana[PURPLE as usize] = 10;
        assert_eq!(g.pour(None, PURPLE, 0, 3), None, "no crystals before the Caves");
        assert!(g.pour(None, PURPLE, 0, 4).is_some());
        assert_eq!(level_of(Unlock::Colour(PURPLE)), Some(crate::caves::wakes()), "violet opens with the Caves");
    }

    #[test]
    fn a_level_one_save_still_sees_mushrooms_it_holds() {
        let mut g = Garden::default();
        assert!(!category_open(Category::Mushrooms, 1, &g));
        g.herbarium.push(Enoki);
        assert!(category_open(Category::Mushrooms, 1, &g), "logged in the herbarium");
        let g = Garden { seeds: vec![Morel], ..Default::default() };
        assert!(category_open(Category::Mushrooms, 1, &g), "a held seed");
        let g = Garden { pots: vec![Some(Bud::Plant(Button)), None, None], ..Default::default() };
        assert!(category_open(Category::Mushrooms, 1, &g), "growing in a pot");
        assert!(!category_open(Category::Flowers, 1, &g));
    }

    #[test]
    fn a_fresh_save_that_takes_the_short_first_focus_reaches_the_kitchen() {
        let mut s = Save::new();
        s.bank.moves = 0;
        let t = 1_000_000;
        s.begin(t, crate::focus::Preset { focus_min: 10, break_min: 2 });
        let end = t + 10 * 60;
        let mut f: Session = s.focus.take().unwrap();
        f.recalc(end, &mut s.bank, &[]);
        s.focus = Some(f);
        assert!(s.settle(end, 0));
        assert_eq!(s.progress.level(), 2);
        assert!(s.news().iter().any(|r| r.1 == Unlock::Place(Place::Kitchen)), "the Kitchen is news");
    }

    #[test]
    fn focused_minutes_pay_xp_when_the_session_settles() {
        let mut s = Save::new();
        s.begin(1_000_000, DEFAULT_PRESET);
        let end = 1_000_000 + 30 * 60;
        let mut f: Session = s.focus.take().unwrap();
        f.recalc(end, &mut s.bank, &[]);
        s.focus = Some(f);
        assert!(s.settle(end, 0));
        assert_eq!(s.progress.xp, 25 * XP_PER_MINUTE);
        assert!(!s.settle(end + 60, 0), "settles once");
        assert_eq!(s.progress.xp, 25);
        // stopping early pays the minutes it had
        s.begin(end, DEFAULT_PRESET);
        let f = s.focus.as_mut().unwrap();
        f.stop(end + 7 * 60 + 30);
        f.recalc(end + 600, &mut s.bank, &[]);
        assert!(s.settle(end + 600, 0));
        assert_eq!(s.progress.xp, 32);
        // a session spent wandering (#136) earns nothing
        let start = end + 3600;
        s.begin(start, DEFAULT_PRESET);
        let stop = start + 25 * 60;
        s.focus.as_mut().unwrap().recalc(stop, &mut s.bank, &[(start * 1000, stop * 1000)]);
        assert!(s.settle(stop, 0));
        assert_eq!(s.progress.xp, 32);
    }

    #[test]
    fn old_saves_load_at_level_one_with_no_wins() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert_eq!((s.progress, s.progress.level()), (Progress::default(), 1));
        let mut s = Save::new();
        grant_xp(&mut s, 500);
        s.progress.wins = 3;
        assert_eq!(Save::from_json(&s.to_json()).unwrap().progress, Progress { xp: 500, wins: 3, reached: 0, home_seen: false, lost: 0, par_run: 0 });
        (s.progress.lost, s.progress.par_run) = (8, 3);
        let back = Save::from_json(&s.to_json()).unwrap().progress;
        assert_eq!((back.lost, back.par_run), (8, 3), "a lost level and a par streak survive the save");
    }

    #[test]
    fn par_wins_build_the_streak_and_a_win_clears_the_loss() {
        let mut s = Save::new();
        s.progress.lost = 8;
        (0..3).for_each(|_| _ = s.level_won_par(3, &Default::default(), [0; 6], 1, false, true));
        assert_eq!((s.progress.par_run, s.progress.lost), (3, 8), "a win elsewhere leaves the loss");
        s.level_won_par(3, &Default::default(), [0; 6], 1, false, false);
        assert_eq!(s.progress.par_run, 0, "a win above par breaks the streak");
        s.progress.won(7);
        assert_eq!(s.progress.lost, 0, "winning the lost level clears it");
    }

    #[test]
    fn home_is_due_once_the_last_level_is_reached() {
        let at = |reached, home_seen| Progress { reached, home_seen, ..Default::default() };
        assert_eq!([at(99, false).home_due(100), at(100, false).home_due(100), at(100, true).home_due(100)], [false, true, false]);
        assert!(at(100, true).home(100) && !at(99, true).home(100));
    }

    #[test]
    fn a_save_without_reached_seeds_it_from_wins_once() {
        let old = |w: u32| Save::from_json(&format!("{{\"version\":1,\"bank\":{{\"moves\":5}},\"progress\":{{\"xp\":9,\"wins\":{w}}}}}")).unwrap().progress;
        assert_eq!((old(7).reached, old(250).reached), (7, KINGDOM_LEVELS));
        let mut s = Save::new();
        s.progress.wins = 9;
        assert_eq!(Save::from_json(&s.to_json()).unwrap().progress.reached, 0, "a written `reached` is left alone");
    }

    #[test]
    fn the_kingdom_counts_the_furthest_level_won_not_replays() {
        let mut p = Progress::default();
        assert_eq!((p.start(100), p.kingdom(100)), (0, (0, 100)));
        p.won(4);
        p.won(0); // a replay of level 1 after a relaunch
        assert_eq!((p.wins, p.reached, p.start(100), p.kingdom(100)), (2, 5, 5, (5, 100)));
        p.won(99);
        assert_eq!((p.start(100), p.kingdom(100)), (0, (100, 100)), "wraps after the last level");
        assert_eq!(p.kingdom(80), (80, 80), "capped if levels are removed");
    }

    #[test]
    fn old_saves_with_crystals_or_purple_mana_keep_violet() {
        use crate::garden::{Bud, Crystal, PURPLE};
        let mut s = Save::new();
        s.garden.pots[1] = Some(Bud::Crystal(Crystal::Opal));
        let old = |s: &Save| {
            let mut v: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
            v.as_object_mut().unwrap().remove("progress");
            Save::from_json(&v.to_string()).unwrap()
        };
        let violet = xp_for(level_of(Unlock::Colour(PURPLE)).unwrap());
        assert_eq!(old(&s).progress.xp, violet);
        assert!(colour_open(PURPLE, old(&s).progress.level()));
        let mut s = Save::new();
        s.garden.mana[PURPLE as usize] = 1;
        assert_eq!(old(&s).progress.xp, violet);
        assert_eq!(old(&Save::new()).progress.xp, 0, "nothing purple: level 1");
        // a save that has progress keeps it, even at 0 XP
        s.progress = Progress::default();
        assert_eq!(Save::from_json(&s.to_json()).unwrap().progress.xp, 0);
    }
}
