//! Headless month simulation: drives `Save` through its public API to see what the economy pays and costs.
//! Pure: time is passed in and every seed is fixed. Levels are not played (that is `core`): the player works through
//! them in order and each pays what the Fair bot got there, from the generated `level_pay` table (#568).
//! A win's seed is planted and poured at once; a bloom is harvested at once, which empties its pot (#532).
use crate::focus::{Preset, DEFAULT_PRESET};
use crate::garden::{Bud, GREEN};
use crate::level_pay::LEVEL_PAY;
use crate::satchel::{Satchel, CHARMS, IN_LEVEL};

/// The levels (1-based) whose file says `hard` (levels/*.txt), which pay a rarer seed (#885).
const HARD: [usize; 13] = [20, 29, 36, 45, 54, 60, 69, 77, 84, 88, 93, 97, 100];
use crate::{copy::Bumbleina, research::Study, Save};
use std::ops::Range;

const DAY: u64 = 86_400;
/// Day 0 starts here (00:00, local offset 0). Sessions start at 09:00.
const T0: u64 = 19_675 * DAY;

#[derive(Clone, Debug)]
pub struct Scenario {
    pub days: u32,
    pub per_day: u32,
    pub preset: Preset,
    /// Days with no launch at all, e.g. `10..17` is a week away.
    pub away: Range<u32>,
    /// Most levels played in a day.
    pub levels_per_day: u32,
    pub seed: u64,
    /// Charm-use policy (#441): pre-level charms cast on a hard level, and in-level items used on a close level (a loss, or a
    /// win with `CLOSE_LEFT` moves or fewer left). The sim spends them but doesn't model how much they help.
    pub pre_hard: u32,
    pub in_close: u32,
    /// Crystal nooks (from the first) that melt into mana; the rest of the three go to the charm bench.
    pub melt_nooks: usize,
}

/// A win with this many moves left or fewer counts as close.
pub const CLOSE_LEFT: u32 = 3;

impl Default for Scenario {
    fn default() -> Self {
        Scenario { days: 30, per_day: 3, preset: DEFAULT_PRESET, away: 10..17, levels_per_day: 6, seed: 1, pre_hard: 1, in_close: 1, melt_nooks: 1 }
    }
}

/// Moves earned by source. Everything is a credit; nothing in meta ever subtracts except a draw.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Earned {
    pub gift: u32,
    pub per_minute: u32,
    pub roll: u32,
    pub first_day: u32,
    pub first_ever: u32,
    pub comeback: u32,
}

impl Earned {
    pub fn total(&self) -> u32 {
        self.gift + self.per_minute + self.roll + self.first_day + self.first_ever + self.comeback
    }
    fn add(&mut self, o: &Earned) {
        self.gift += o.gift;
        self.per_minute += o.per_minute;
        self.roll += o.roll;
        self.first_day += o.first_day;
        self.first_ever += o.first_ever;
        self.comeback += o.comeback;
    }
}

/// One day of the circle (#441), every number from the real `Save` calls.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Circle {
    /// Full hearts, and the charms they gave.
    pub gifts: u32,
    pub gift_charms: u32,
    /// Charms from the Caves' bench, and the free uses an item's unlock gives.
    pub bench: u32,
    pub free: u32,
    /// Charms spent (pre-level ones that a loss did not hand back) and in-level items used.
    pub spent_pre: u32,
    pub spent_in: u32,
    /// Charms held at the end of the day.
    pub held: u32,
    pub dishes: u32,
    pub perfect: u32,
    pub golden: u32,
    pub forged_mana: u32,
}

impl Circle {
    fn add(&mut self, o: &Circle) {
        *self = Circle { gifts: self.gifts + o.gifts, gift_charms: self.gift_charms + o.gift_charms, bench: self.bench + o.bench, free: self.free + o.free, spent_pre: self.spent_pre + o.spent_pre, spent_in: self.spent_in + o.spent_in, held: o.held, dishes: self.dishes + o.dishes, perfect: self.perfect + o.perfect, golden: self.golden + o.golden, forged_mana: self.forged_mana + o.forged_mana };
    }
}

#[derive(Clone, Debug)]
pub struct Day {
    pub circle: Circle,
    pub day: u32,
    pub away: bool,
    pub bank_start: u32,
    pub earned: Earned,
    pub spent: u32,
    pub bank_end: u32,
    pub levels: u32,
    pub wins: u32,
    /// XP and player level at the end of the day, and what the day's level-ups unlocked.
    pub xp: u32,
    pub level: u32,
    pub unlocked: Vec<crate::xp::Row>,
    /// Focused minutes paid today.
    pub paid_min: u32,
    /// Plant blooms, and how many of them shimmered (#10).
    pub blooms: u32,
    pub shimmers: u32,
    /// Mana held at the end of the day, by colour.
    pub mana: [u32; 6],
}

pub struct Report {
    pub days: Vec<Day>,
    pub totals: Earned,
    /// The month's circle totals; `held` is the last day's.
    pub circle: Circle,
    pub spent: u32,
}

/// Counts the plant blooms and harvests them: each pot empties for the next seed.
fn harvest(save: &mut Save, day: &mut Day) {
    for b in save.garden.blooms.clone() {
        if let Some(Bud::Plant(_)) = save.garden.harvest(b.pot) {
            day.blooms += 1;
            day.shimmers += b.shimmer as u32;
        }
    }
}

/// Charms (uses) held across the satchel.
fn held(s: &Satchel) -> u32 {
    s.uses.iter().sum()
}

/// Spends one use of the item in `from` with the most left; None when all are empty.
fn take_best(s: &mut Satchel, from: &[usize]) -> Option<usize> {
    let k = from.iter().copied().filter(|&k| s.uses[k] > 0).max_by_key(|&k| s.uses[k])?;
    s.spend(k);
    Some(k)
}

/// What the player does with the study, barn, Caves, kitchen and heart after a session: the real calls, in the order the app offers them.
/// She studies the barn plans, then the caves map, building each once she can pay (#1545).
/// Left out: animal homes past the hen (they need research and materials) and mushrooms (no seed reaches the Caves here).
fn tend(save: &mut Save, sc: &Scenario, c: &mut Circle) {
    let level = save.progress.level();
    for st in [Study::BarnPlans, Study::CavesMap] {
        _ = save.research.build(st, &mut save.garden);
        if !save.research.learned(st) {
            _ = save.research.start(0, st, &mut save.garden, level);
            break;
        }
    }
    let barn = save.research.built(Study::BarnPlans);
    for a in save.barn.living(level).filter(|_| barn).collect::<Vec<_>>() {
        save.barn.light(a, &mut save.garden.mana, level);
        if save.barn.stall(a).basket > 0 {
            save.collect_barn(a, 0);
            if save.barn.offer {
                c.golden += 1;
                save.barn.decide(false); // sent to the pantry; keeping it would hatch a second hen, which the sim doesn't follow
            }
        }
    }
    if save.research.built(Study::CavesMap) {
        for i in 0..crate::caves::CRYSTAL_NOOKS {
            if save.caves.ready(i) {
                if i < sc.melt_nooks {
                    if let Some(crate::garden::Bud::Crystal(crystal)) = save.caves.nooks[i].bud {
                        let colour = crate::caves::forge_colour(crystal).unwrap_or(crate::garden::SUN);
                        if let Some(melt) = save.melt_crystal(i, colour) {
                            c.forged_mana += melt.paid;
                        }
                    }
                } else if let Some((_, shimmer)) = save.bench_crystal(i) {
                    c.bench += 1 + 2 * shimmer as u32;
                }
            }
            let roll = save.rewards.next();
            save.caves.plant(i, &mut save.garden, roll, level, &save.satchel.unlocked);
        }
    }
    for i in 0..crate::kitchen::burners(level) {
        if save.kitchen.ready(i) {
            if let Some((_, perfect)) = save.collect_dish(i) {
                c.dishes += 1;
                c.perfect += perfect as u32;
            }
        }
        let best = crate::kitchen::Dish::NAMED.into_iter().filter(|d| d.ingredients().len() > 1 && d.open(level, save.built_barn(), save.caves_built()) && crate::kitchen::Kitchen::can_pay(*d, &save.garden, &save.barn)).max_by_key(|d| d.ingredients().len());
        if let Some(d) = best {
            save.kitchen.set(i, d, &mut save.garden, &mut save.barn, level);
        }
    }
    let mut fed = vec![];
    for d in crate::kitchen::Dish::ALL {
        while save.kitchen.dishes[d as usize] > 0 {
            fed.push(save.feed_dish(d));
        }
    }
    while let Some(&f) = save.garden.food.first() {
        fed.push(save.feed(f));
    }
    for f in fed {
        if let crate::energy::Fed::Gift(p) = f {
            c.gifts += 1;
            c.gift_charms += match p {
                crate::energy::Pack::Charms(_, _, b) => 1 + b.is_some() as u32,
                crate::energy::Pack::Seed(_) | crate::energy::Pack::Crystal(_) => 0,
            };
        }
    }
}

pub fn run(sc: &Scenario) -> Report {
    let mut save = Save::new();
    save.rewards.rng = sc.seed.wrapping_mul(2).wrapping_add(1); // `touch` only seeds from the clock when this is 0
    let mut play = sc.seed.wrapping_mul(2).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15); // odd x odd stays odd, and every seed stays distinct
    let (mut days, mut totals, mut spent_all, mut circle) = (vec![], Earned::default(), 0, Circle::default());
    for d in 0..sc.days {
        let day0 = T0 + d as u64 * DAY;
        let away = sc.away.contains(&d);
        let mut day = Day { day: d, away, bank_start: save.bank.moves, earned: Earned::default(), spent: 0, bank_end: 0, levels: 0, wins: 0, xp: 0, level: 0, unlocked: vec![], paid_min: 0, blooms: 0, shimmers: 0, mana: [0; 6], circle: Circle::default() };
        let before = save.progress.level();
        if !away {
            save.rewards.touch(day0 + 9 * 3600);
            if d == 0 {
                save.meet(Bumbleina::default());
                save.starter_gift();
                day.earned.gift = crate::STARTER_GIFT;
            }
            let step = sc.preset.focus_min as u64 * 60 + sc.preset.break_min as u64 * 60 + 600;
            for k in 0..sc.per_day {
                let start = day0 + 9 * 3600 + k as u64 * step;
                save.begin(start, sc.preset);
                let end = start + step;
                day.earned.per_minute += save.focus.as_mut().unwrap().recalc(end, &mut save.bank, &[]);
                save.settle(end, 0); // bonuses, blooms and XP
                day.paid_min += save.focus.as_ref().unwrap().paid_min;
                harvest(&mut save, &mut day);
                tend(&mut save, sc, &mut day.circle);
                let s = save.focus.as_mut().unwrap();
                if let Some(r) = save.rewards.reveal(s, &mut save.bank, &mut save.garden.mana) {
                    day.earned.roll += r;
                }
                let b = s.bonus.clone().unwrap_or_default();
                day.earned.first_day += b.first_day;
                day.earned.first_ever += b.first_ever;
                day.earned.comeback += b.comeback;
            }
            for _ in 0..sc.levels_per_day {
                if save.bank.is_empty() {
                    break;
                }
                let at = (save.progress.reached as usize).min(LEVEL_PAY.len() - 1);
                let had = held(&save.satchel);
                save.satchel.unlock(at as u32 + 1); // an item's unlock level: its 3 free uses
                day.circle.free += held(&save.satchel) - had;
                let hard = HARD.contains(&(at + 1));
                let placed: Vec<usize> = (0..if hard { sc.pre_hard } else { 0 }).filter_map(|_| take_best(&mut save.satchel, &CHARMS)).collect();
                let pay = &LEVEL_PAY[at];
                let (mut weighted, mut finale) = (pay.weighted, pay.finale);
                // five colours = sky seen, violet not; sky-goal levels aren't in the table, so the sim swaps a few too many
                if crate::caves::swaps_sky(at, if pay.cleared[4] > 0 && pay.cleared[5] == 0 { 5 } else { 0 }, false, save.caves_awake()) {
                    (weighted[4], weighted[5]) = (0.0, weighted[4]);
                    (finale[4], finale[5]) = (0.0, finale[4]);
                }
                play ^= play << 13;
                play ^= play >> 7;
                play ^= play << 17;
                // a win spends the swaps it used (its leftovers never left the bank, #853); a loss spends them all
                let won = (play % 100) < pay.win_pct as u64;
                let used = if won { pay.moves - pay.left } else { pay.moves };
                let cost = used.min(save.bank.moves);
                (0..cost).for_each(|_| assert!(save.bank.draw()));
                day.spent += cost;
                day.levels += 1;
                // a level cut short by an empty bank pauses, so it can't be won
                let win = cost == used && won;
                if win {
                    day.circle.spent_pre += placed.len() as u32;
                } else {
                    placed.iter().for_each(|&k| save.satchel.give_back(k)); // a lost level hands its charms back (#437)
                }
                if !win || pay.left <= CLOSE_LEFT {
                    day.circle.spent_in += (0..sc.in_close).filter_map(|_| take_best(&mut save.satchel, &IN_LEVEL)).count() as u32;
                }
                if win {
                    day.wins += 1;
                    let (seed, _) = save.level_won_par(save.progress.reached as usize, &crate::garden::Purse::from_pay(weighted, finale), play, HARD.contains(&(at + 1)), false);
                    save.garden.pour(Some(seed), GREEN, 0, save.progress.level());
                }
            }
        }
        if !away {
            tend(&mut save, sc, &mut day.circle);
        }
        day.circle.held = held(&save.satchel);
        circle.add(&day.circle);
        day.bank_end = save.bank.moves;
        day.mana = save.garden.mana;
        (day.xp, day.level) = (save.progress.xp, save.progress.level());
        day.unlocked = crate::xp::unlocked(day.level)[crate::xp::unlocked(before).len()..].to_vec();
        totals.add(&day.earned);
        spent_all += day.spent;
        days.push(day);
    }
    Report { days, totals, circle, spent: spent_all }
}

/// The 1-based day each level-woken place (the Kitchen), animal and burner wakes for a player who never misses a day, at `per_day` sessions a day.
pub fn days_to_unlock(per_day: u32) -> Vec<(crate::xp::Unlock, Option<u32>)> {
    let r = run(&Scenario { days: 90, per_day, away: 0..0, ..Default::default() });
    crate::xp::UNLOCKS
        .iter()
        .filter(|row| matches!(row.1, crate::xp::Unlock::Place(_) | crate::xp::Unlock::Animal(_) | crate::xp::Unlock::Burner))
        .map(|row| (row.1, r.days.iter().find(|d| d.level >= row.0).map(|d| d.day + 1)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_economy_only_ever_adds_and_the_one_offs_pay_once() {
        for seed in [1, 2, 3, 99, 12345] {
            let r = run(&Scenario { seed, ..Default::default() });
            for d in &r.days {
                // the bank moves by exactly what was earned and spent: no penalty, no expiry
                assert_eq!(d.bank_end, d.bank_start + d.earned.total() - d.spent, "seed {seed} day {}", d.day);
                if d.away {
                    assert_eq!((d.earned.total(), d.spent, d.bank_end), (0, 0, d.bank_start));
                }
            }
            assert_eq!(r.totals.gift, crate::STARTER_GIFT);
            let ever: Vec<_> = r.days.iter().filter(|d| d.earned.first_ever > 0).map(|d| d.day).collect();
            assert_eq!(ever, [0], "first-ever pays once, on day 0");
            let back: Vec<_> = r.days.iter().filter(|d| d.earned.comeback > 0).map(|d| d.day).collect();
            assert_eq!(back, [17], "return pays once, on the first day back");
            assert_eq!(r.totals.comeback, 20);
            assert_eq!(r.days.iter().filter(|d| d.earned.first_day > 0).count(), 23, "one per played day");
            assert_eq!(r.totals.total() - r.spent, r.days.last().unwrap().bank_end);
        }
    }

    #[test]
    fn xp_comes_from_focused_minutes_and_unlocks_in_order() {
        let r = run(&Scenario::default());
        let last = r.days.last().unwrap();
        assert_eq!(last.xp, r.days.iter().map(|d| d.paid_min).sum::<u32>(), "1 XP per paid minute");
        let got: Vec<_> = r.days.iter().flat_map(|d| d.unlocked.clone()).collect();
        assert_eq!(got, crate::xp::unlocked(last.level));
        assert!(last.level >= 5, "a month of 3 pomodoros a day reaches level 5, got {}", last.level);
    }

    #[test]
    fn places_and_animals_wake_by_453s_pacing_days_at_three_sessions_a_day() {
        use crate::{barn::Animal::*, xp::Unlock::*};
        let want = [(Place(crate::xp::Place::Kitchen), 2), (Animal(Hen), 4), (Animal(Cow), 9), (Burner, 12), (Animal(Bees), 14), (Animal(Sheep), 18)];
        let got = days_to_unlock(3);
        for (u, day) in want {
            let at = got.iter().find(|g| g.0 == u).and_then(|g| g.1);
            assert!(at.is_some_and(|d| d <= day), "{u:?} wakes on day {at:?}, want on or before {day}");
        }
    }

    #[test]
    fn blooms_happen_and_a_shimmer_appears_within_the_expected_range() {
        let (mut blooms, mut shimmers) = (0, 0);
        for seed in 1..=100 {
            let r = run(&Scenario { seed, ..Default::default() });
            let b: u32 = r.days.iter().map(|d| d.blooms).sum();
            let s: u32 = r.days.iter().map(|d| d.shimmers).sum();
            assert!(b >= 41, "seed {seed}: {b} blooms");
            // the hidden pity means 41 blooms always hold a shimmer
            assert!(s >= 1, "seed {seed}: no shimmer in {b} blooms");
            assert!(r.days.iter().filter(|d| d.away).all(|d| d.blooms == 0), "nothing blooms while away");
            (blooms, shimmers) = (blooms + b, shimmers + s);
        }
        // 1 in 30 with a pity at 40 is about 1 in 22.5
        let rate = shimmers as f64 / blooms as f64;
        assert!((0.035..0.056).contains(&rate), "{rate}");
    }

    #[test]
    fn every_places_fuel_is_earnable_within_two_days_of_waking_at_three_sessions_a_day() {
        use crate::{barn::LIGHT_COST, garden::POUR, kitchen::fire_cost, xp::Unlock::*};
        let r = run(&Scenario { days: 30, away: 0..0, ..Default::default() });
        for &(level, u) in &crate::xp::UNLOCKS {
            let (colour, need) = match u {
                Place(crate::xp::Place::Kitchen) => (crate::kitchen::AMBER, fire_cost(2)),
                Animal(crate::barn::Animal::Hen) => (crate::barn::SUN, LIGHT_COST),
                Colour(c) => (c, POUR),
                _ => continue,
            };
            let wake = r.days.iter().find(|d| d.level >= level).unwrap_or_else(|| panic!("{u:?} never wakes")).day;
            let held = r.days[(wake + 2) as usize].mana[colour as usize];
            assert!(held >= need, "{u:?} wakes on day {wake} but {} mana is {held} two days on, want {need}", crate::garden::name(colour));
        }
        // the garden and the coop are open from the start: the cheapest seed and a study are paid for by day 3 (#1548)
        for (colour, need) in [(crate::garden::GREEN, crate::garden::Rarity::Common.pour()), (crate::garden::SKY, crate::research::COST)] {
            let held = r.days[2].mana[colour as usize];
            assert!(held >= need, "{} mana is {held} on day 2, want {need}", crate::garden::name(colour));
        }
    }

    #[test]
    fn the_level_pay_table_matches_the_level_files() {
        let regen = "cargo run --release -q -p coven-core --example levelpay > meta/src/level_pay.rs";
        let pay = crate::level_pay::LEVEL_PAY;
        assert_eq!(pay.len() as u32, crate::xp::KINGDOM_LEVELS, "level count changed; regenerate: {regen}");
        for (i, p) in pay.iter().enumerate() {
            let text = std::fs::read_to_string(format!("{}/../levels/{:04}.txt", env!("CARGO_MANIFEST_DIR"), i + 1)).unwrap();
            let level = coven_core::parse(&text).unwrap();
            assert_eq!(p.moves, level.moves, "level {} moves changed; regenerate: {regen}", i + 1);
        }
    }

    #[test]
    fn the_default_month_of_the_circle_is_pinned() {
        let c = run(&Scenario::default()).circle;
        // seeded: any change to gifts, luck, the Caves, the kitchen or the charm policy moves these, so look at `--example month` before re-pinning (#441)
        let want = Circle { gifts: 20, gift_charms: 25, bench: 9, free: 21, spent_pre: 28, spent_in: 17, held: 10, dishes: 22, perfect: 1, golden: 1, forged_mana: 90 };
        assert_eq!(c, want);
        // every charm held or used came from a gift, the bench or an item's free uses
        assert_eq!(c.held, c.gift_charms + c.bench + c.free - c.spent_pre - c.spent_in);
    }

    #[test]
    fn a_short_gap_pays_no_return() {
        let r = run(&Scenario { away: 10..11, ..Default::default() });
        assert_eq!(r.totals.comeback, 0);
    }
}
