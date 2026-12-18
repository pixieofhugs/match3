//! Bug Bot (2026-12-17): the happy path. A fresh ladder save follows only the biggest button for 30 days: Main/FocusDone/
//! BreakOver use `next_step`, Win uses `win_step`, a place's own big button does its obvious job (harvest+plant, collect+cook
//! again, feed, collect), then the place's plate goes to focus. Wakes are taken where the app takes them (Main visit, FocusDone).
//! Main is visited only on a launch: no big button leads back to it. 3 launches a day, each ends after one focus spell.
//! The start steps (#1614) do their obvious job: Cook sets pots, Light lights lanterns, Sow plants nooks, Study starts studies, Build (#1635)
//! builds what is learned and paid for. See (#1615, #1633) opens the hub and enters the one place (that meets it), and
//! the place's plate becomes `next_step(Some(hub))` once its job is done, so chores chain inside the Isle until the chore limit.
//! `cargo run -q --release -p coven-meta --example happypath_bugbot [launches] [focus_min] [days]`
//! `meta/tests/happypath.rs` runs `walk` as the #1633 happy-path test.
use coven_meta::focus::Preset;
use coven_meta::garden::{Purse, GREEN};
use coven_meta::kitchen::{Dish, Kitchen};
use coven_meta::level_pay::LEVEL_PAY;
use coven_meta::next::{Step, CHORE_LIMIT};
use coven_meta::wake::{self, Moment, Wake};
use coven_meta::{copy::Bumbleina, Save};
use std::collections::BTreeMap;

const DAY: u64 = 86_400;
const T0: u64 = 19_675 * DAY;

/// What a walk saw.
#[derive(Default)]
pub struct Report {
    pub save: Option<Save>,
    pub steps: BTreeMap<String, u32>,
    pub woke: Vec<(u32, String)>,
    pub levels: u32,
    pub sessions: u32,
    pub cooked: u32,
    pub stuck_play: u32,
    pub isle_opens: u32,
    pub lit: u32,
    pub sown: u32,
    pub studies: u32,
    pub built: u32,
    /// The most chore steps pressed with no win, spell or Play between.
    pub max_chores: u32,
    /// Spells between each place wake (or the Charms) and its See.
    pub see_gaps: Vec<(String, u32)>,
}

fn main() {
    let launches: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    let focus_min: u32 = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(15);
    let days: u32 = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(30);
    let r = walk(launches, focus_min, days);
    let save = r.save.as_ref().unwrap();
    let Report { steps, woke, levels, sessions, cooked, stuck_play, isle_opens, lit, sown, studies, built, max_chores, see_gaps, .. } = &r;
    let g = &save.garden;
    println!("{launches} launches/day, {focus_min}-min spells, {days} days: level {} board {} | {sessions} spells, {levels} boards, {cooked} pots set", save.progress.level(), save.progress.reached + 1);
    let places = woke.iter().filter(|w| ["House", "Cart", "Table", "Study", "Records", "Wardrobe", "Caves"].contains(&w.1.as_str())).count();
    println!("place wakes {places}, isle opens {isle_opens}, unmet at end {:?} | spells ending on Play with an empty bank {stuck_play}, lanterns lit {lit}, nooks sown {sown}, studies started {studies}, places built {built}", wake::unmet(save).collect::<Vec<_>>());
    println!("longest chore run {max_chores} (limit {CHORE_LIMIT}); spells from a wake to its see: {see_gaps:?}");
    let (play, total) = (steps.get("Play").copied().unwrap_or(0), steps.values().sum::<u32>());
    println!("big-button steps taken: {steps:?} (Play {play} of {total})");
    println!("wakes (day, wake): {woke:?}");
    println!("learned {:?} built {:?}", save.research.learned, save.research.built);
    println!("never woke: {:?}", wake::ORDER.iter().filter(|w| !wake::woken(save, **w)).collect::<Vec<_>>());
    println!("end: mana {:?} food held {} hay {} seeds {} pots {:?} dishes {:?} book {} studies {} barn lit {:?} caves nooks {:?}",
        g.mana, g.food.len(), g.hay, g.seeds.len(), g.pots.iter().map(|p| p.is_some()).collect::<Vec<_>>(), save.kitchen.dishes.iter().sum::<u32>(), save.kitchen.book.len(), save.research.learned.len(),
        save.barn.stalls.iter().map(|s| s.lit).collect::<Vec<_>>(), save.caves.nooks.iter().map(|n| n.bud.is_some()).collect::<Vec<_>>());
}

/// A fresh ladder save pressing only the big button for `days` days, `launches` launches a day, one spell per launch.
pub fn walk(launches: u32, focus_min: u32, days: u32) -> Report {
    let mut save = Save::fresh();
    save.meet(Bumbleina::default());
    let mut play: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut r = Report::default();
    let (mut wake_at, mut run) = (vec![], 0u32);
    let take = |save: &mut Save, m: Moment, d: u32, r: &mut Report, wake_at: &mut Vec<(Wake, u32)>| {
        if let Some(w) = wake::take(save, m, d as u64) {
            r.woke.push((d + 1, format!("{w:?}")));
            if w.is_place() || w == Wake::Charms { wake_at.push((w, r.sessions)); }
        }
    };
    for d in 0..days {
        for l in 0..launches {
            let mut at = T0 + d as u64 * DAY + (9 + 4 * l as u64) * 3600;
            save.rewards.touch(at);
            save.today.tick(at, 0, false); // the day, for the journeys' rest
            take(&mut save, Moment::Main, d, &mut r, &mut wake_at); // a launch lands on Main
            let mut step = save.next_step(None);
            let mut focused = false;
            for _guard in 0..60 {
                *r.steps.entry(format!("{step:?}").split('(').next().unwrap().to_string()).or_default() += 1;
                if step.is_chore() { run += 1; save.chore_taken(step); r.max_chores = r.max_chores.max(run); }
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
                        r.levels += 1;
                        if cost == used && won {
                            save.level_won(idx, &Purse::from_pay(pay.weighted), play, pay.left, false);
                            run = 0;
                            if save.news().is_empty() { take(&mut save, Moment::Win, d, &mut r, &mut wake_at); }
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
                            if save.reveal_harvest(sp).is_some() { *r.steps.entry("(recipe reveal)".into()).or_default() += 1 }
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
                                if kitchen.set(i, x, garden, barn, level).is_some() { r.cooked += 1 }
                            }
                        }
                        to_focus = false;
                    }
                    Step::See(w) => {
                        // the hub's door and the one room: entering it meets it (the journeys: the Charms page)
                        r.isle_opens += (w != Wake::Charms) as u32;
                        wake::meet(&mut save, w);
                        if let Some(i) = wake_at.iter().position(|a| a.0 == w) {
                            r.see_gaps.push((format!("{w:?}"), r.sessions - wake_at.remove(i).1));
                        }
                        take(&mut save, Moment::Main, d, &mut r, &mut wake_at); // Back lands on Main
                        step = save.next_step(step.hub()); // the room's plate: another step in the same hub, else back to play
                        continue;
                    }
                    Step::Light => {
                        while let Some(a) = save.barn.first_dark(level) {
                            if !save.barn.light(a, &mut save.garden.mana, level) { break }
                            r.lit += 1;
                        }
                        to_focus = false;
                    }
                    Step::Sow => {
                        for i in 0..coven_meta::caves::NOOKS {
                            let Save { caves, garden, satchel, .. } = &mut save;
                            if caves.plant(i, garden, play, level, &satchel.unlocked).is_some() { r.sown += 1 }
                        }
                        to_focus = false;
                    }
                    Step::Study => {
                        for i in 0..coven_meta::research::TUBES {
                            let study = save.study_to_start(); // the plate names it: the place she is after, else any
                            let Save { research, garden, .. } = &mut save;
                            if let Some(s) = study {
                                if research.start(i, s, garden, level).is_ok() { r.studies += 1 }
                            }
                        }
                        to_focus = false;
                    }
                    Step::Build => {
                        while let Some(st) = save.build_place() {
                            let Save { research, garden, .. } = &mut save;
                            research.build(st, garden).unwrap();
                            r.built += 1;
                        }
                        to_focus = false;
                    }
                    Step::Feed => {
                        for x in Dish::ALL { while save.kitchen.dishes[x as usize] > 0 { save.feed_dish(x); } }
                        while let Some(&f) = save.garden.food.first() { save.feed(f); }
                        to_focus = false;
                    }
                    Step::Barn => {
                        while let Some(a) = save.barn.first_ready(level) { save.collect_barn(a, 0); }
                        to_focus = false;
                    }
                    Step::Caves => {
                        for i in 0..coven_meta::caves::NOOKS { if save.caves.ready(i) { save.bench_crystal(i); } }
                        to_focus = false;
                    }
                }
                if !to_focus {
                    save.wins_since_place = 0;
                    step = save.next_step(step.hub()); // the place's job is done: its plate is the next step in this hub, else back to play
                    continue;
                }
                if focused { break }
                save.begin(at, Preset { focus_min, break_min: 5 });
                let end = at + (focus_min as u64 + 5) * 60;
                save.focus.as_mut().unwrap().recalc(end, &mut save.bank, &[]);
                save.settle(end, 0);
                let Save { focus, rewards, bank, garden, .. } = &mut save;
                rewards.reveal(focus.as_mut().unwrap(), bank, &mut garden.mana);
                r.sessions += 1;
                run = 0;
                focused = true;
                at = end;
                if save.news().is_empty() { take(&mut save, Moment::FocusDone, d, &mut r, &mut wake_at); } else { save.told_news() } // the level-up card goes first
                step = save.next_step(None); // FocusDone's plate, then BreakOver's: the same next_step
                if step == Step::Play && save.bank.is_empty() { r.stuck_play += 1; break }
            }
        }
    }
    r.save = Some(save);
    r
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
