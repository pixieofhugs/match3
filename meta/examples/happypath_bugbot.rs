//! Bug Bot (2026-12-17): the happy path. A fresh ladder save follows only the biggest button for 30 days: Main/FocusDone/
//! BreakOver use `next_step`, Win uses `win_step`, a place's own big button does its obvious job (harvest+plant, collect+cook
//! again, feed, collect), then the place's plate goes to focus. Wakes are taken where the app takes them (Main visit, FocusDone).
//! Main is visited only on a launch: no big button leads back to it. 3 launches a day, each ends after one focus spell.
//! The start steps (#1614) do their obvious job: Cook sets pots, Light lights lanterns, Sow plants nooks, Study starts studies and builds
//! what is learned (no big button leads to building). See (#1615) opens the Isle, which meets every woken place, then Back lands on Main.
//! `cargo run -q --release -p coven-meta --example happypath_bugbot`
use coven_meta::focus::Preset;
use coven_meta::garden::{Purse, GREEN};
use coven_meta::kitchen::{Dish, Kitchen};
use coven_meta::level_pay::LEVEL_PAY;
use coven_meta::next::Step;
use coven_meta::wake::{self, Moment};
use coven_meta::{copy::Bumbleina, Save};
use std::collections::BTreeMap;

const DAY: u64 = 86_400;
const T0: u64 = 19_675 * DAY;

fn main() {
    let launches: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    let focus_min: u32 = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(15);
    let mut save = Save::fresh();
    save.meet(Bumbleina::default());
    let mut play: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut steps: BTreeMap<String, u32> = BTreeMap::new();
    let mut woke: Vec<(u32, String)> = vec![];
    let (mut levels, mut sessions, mut cooked, mut stuck_play) = (0u32, 0u32, 0u32, 0u32);
    let (mut isle_opens, mut lit, mut sown, mut studies, mut built) = (0u32, 0u32, 0u32, 0u32, 0u32);
    let take = |save: &mut Save, m: Moment, d: u32, woke: &mut Vec<(u32, String)>| {
        if let Some(w) = wake::take(save, m, d as u64) {
            woke.push((d + 1, format!("{w:?}")));
        }
    };
    for d in 0..30u32 {
        for l in 0..launches {
            let mut at = T0 + d as u64 * DAY + (9 + 4 * l as u64) * 3600;
            save.rewards.touch(at);
            take(&mut save, Moment::Main, d, &mut woke); // a launch lands on Main
            let mut step = save.next_step();
            let mut focused = false;
            for _guard in 0..60 {
                *steps.entry(format!("{step:?}").split('(').next().unwrap().to_string()).or_default() += 1;
                let level = save.progress.level();
                #[allow(clippy::needless_late_init)] // each arm either sets it or `continue`s
                let to_focus;
                match step {
                    Step::Play if save.bank.is_empty() => to_focus = true, // BankEmpty: "focus together"
                    Step::Play => {
                        let idx = (save.progress.reached as usize).min(LEVEL_PAY.len() - 1);
                        let pay = &LEVEL_PAY[idx];
                        save.satchel.unlock(idx as u32 + 1); // LevelStart unlocks the board's satchel item
                        play ^= play << 13; play ^= play >> 7; play ^= play << 17;
                        let won = (play % 100) < pay.win_pct as u64;
                        let used = if won { pay.moves - pay.left } else { pay.moves };
                        let cost = used.min(save.bank.moves);
                        (0..cost).for_each(|_| assert!(save.bank.draw()));
                        levels += 1;
                        if cost == used && won {
                            save.level_won(idx, &Purse::from_pay(pay.weighted), play, pay.left, false);
                            if save.news().is_empty() { take(&mut save, Moment::Win, d, &mut woke); }
                            step = save.win_step();
                            step = if matches!(step, Step::Plant) { Step::Play } else { step };
                        } else {
                            let f = cost as f32 / pay.moves as f32;
                            save.garden.lose_purse(&Purse::from_pay(pay.weighted.map(|w| w * f)));
                            step = Step::Play; // Lose: try again / BankEmpty
                        }
                        continue;
                    }
                    Step::Harvest(p) => {
                        if let Some(coven_meta::garden::Bud::Plant(sp)) = save.garden.harvest(p) {
                            if save.reveal_harvest(sp).is_some() { *steps.entry("(recipe reveal)".into()).or_default() += 1 }
                        }
                        plant(&mut save, d); // Garden: plant the free pot, then "grow it with a focus"
                        to_focus = true;
                    }
                    Step::Plant => {
                        plant(&mut save, d);
                        to_focus = true;
                    }
                    Step::Kitchen | Step::Cook => {
                        for i in 0..coven_meta::kitchen::burners(level) {
                            if save.kitchen.ready(i) { save.collect_dish(i); }
                            let best = Dish::NAMED.into_iter().filter(|x| Kitchen::can_pay(*x, &save.garden, &save.barn)).max_by_key(|x| x.ingredients().len());
                            if let Some(x) = best {
                                let Save { kitchen, garden, barn, .. } = &mut save;
                                if kitchen.set(i, x, garden, barn, level).is_some() { cooked += 1 }
                            }
                        }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::See(_) => {
                        isle_opens += 1;
                        wake::meet_all(&mut save);
                        take(&mut save, Moment::Main, d, &mut woke); // Back from the Isle lands on Main
                        step = Step::Play;
                        continue;
                    }
                    Step::Light => {
                        while let Some(a) = save.barn.first_dark(level) {
                            if !save.barn.light(a, &mut save.garden.mana, level) { break }
                            lit += 1;
                        }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::Sow => {
                        for i in 0..coven_meta::caves::NOOKS {
                            let Save { caves, garden, satchel, .. } = &mut save;
                            if caves.plant(i, garden, play, level, &satchel.unlocked).is_some() { sown += 1 }
                        }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::Study => {
                        for i in 0..coven_meta::research::TUBES {
                            let Save { research, garden, .. } = &mut save;
                            if let Some(s) = coven_meta::research::Study::ALL.into_iter().find(|&s| research.why_not(i, s, garden, level).is_none()) {
                                if research.start(i, s, garden, level).is_ok() { studies += 1 }
                            }
                        }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::Feed => {
                        for x in Dish::ALL { while save.kitchen.dishes[x as usize] > 0 { save.feed_dish(x); } }
                        while let Some(&f) = save.garden.food.first() { save.feed(f); }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::Barn => {
                        while let Some(a) = save.barn.first_ready(level) { save.collect_barn(a, 0); }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                    Step::Caves => {
                        for i in 0..coven_meta::caves::NOOKS { if save.caves.ready(i) { save.bench_crystal(i); } }
                        save.wins_since_place = 0;
                        step = Step::Play;
                        continue;
                    }
                }
                if to_focus {
                    // each focus spell learns studies; the research desk builds what is learned and affordable (any visit would)
                    let Save { research, garden, .. } = &mut save;
                    for st in coven_meta::research::Study::ALL { if research.build(st, garden).is_ok() { built += 1 } }
                    if focused { break }
                    save.begin(at, Preset { focus_min, break_min: 5 });
                    let end = at + (focus_min as u64 + 5) * 60;
                    save.focus.as_mut().unwrap().recalc(end, &mut save.bank, &[]);
                    save.settle(end, 0);
                    let Save { focus, rewards, bank, garden, .. } = &mut save;
                    rewards.reveal(focus.as_mut().unwrap(), bank, &mut garden.mana);
                    sessions += 1;
                    focused = true;
                    at = end;
                    if save.news().is_empty() { take(&mut save, Moment::FocusDone, d, &mut woke); } else { save.told_news() } // the level-up card goes first
                    step = save.next_step(); // FocusDone's plate, then BreakOver's: the same next_step
                    if step == Step::Play && save.bank.is_empty() { stuck_play += 1; break }
                    continue;
                }
            }
        }
    }
    let g = &save.garden;
    println!("{launches} launches/day, {focus_min}-min spells: level {} board {} | {sessions} spells, {levels} boards, {cooked} pots set", save.progress.level(), save.progress.reached + 1);
    let places = woke.iter().filter(|w| ["House", "Cart", "Table", "Study", "Records", "Wardrobe", "Caves"].contains(&w.1.as_str())).count();
    println!("place wakes {places}, isle opens {isle_opens}, unmet at end {:?} | spells ending on Play with an empty bank {stuck_play}, lanterns lit {lit}, nooks sown {sown}, studies started {studies}, places built {built}", wake::unmet(&save).collect::<Vec<_>>());
    println!("big-button steps taken: {steps:?}");
    println!("wakes (day, wake): {woke:?}");
    println!("never woke: {:?}", wake::ORDER.iter().filter(|w| !wake::woken(&save, **w)).collect::<Vec<_>>());
    println!("end: mana {:?} food held {} hay {} seeds {} pots {:?} dishes {:?} book {} studies {} barn lit {:?} caves nooks {:?}",
        g.mana, g.food.len(), g.hay, g.seeds.len(), g.pots.iter().map(|p| p.is_some()).collect::<Vec<_>>(), save.kitchen.dishes.iter().sum::<u32>(), save.kitchen.book.len(), save.research.learned.len(),
        save.barn.stalls.iter().map(|s| s.lit).collect::<Vec<_>>(), save.caves.nooks.iter().map(|n| n.bud.is_some()).collect::<Vec<_>>());
}

fn plant(save: &mut Save, d: u32) -> bool {
    let level = save.progress.level();
    let mut any = false;
    while save.garden.free_pot().is_some() && save.garden.mana[GREEN as usize] >= coven_meta::garden::POUR {
        let Some(&seed) = save.garden.seeds.iter().find(|x| !x.grows_in_caves()) else { break };
        let roll = (d as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ save.garden.seeds.len() as u64;
        if save.garden.pour(Some(seed), GREEN, roll, level).is_none() { break }
        any = true;
    }
    any
}
