//! Wakes (#1131, #1132): the new-player ladder. A new save meets one new thing at a time; this answers "has X woken?"
//! (`woken`) and "what should be introduced now?" (`take`). Old saves (`ladder` false) have everything woken.
//! A screen hides what isn't `woken` and calls `take` once per visit (when the mode changes into Main or FocusDone).
use crate::{copy, research::Study, Save};
use serde::{Deserialize, Serialize};

/// Ladder rows 3 to 8 and 12, in the order they come out when several are due.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wake {
    /// The moon locket (after the first focus). Silent.
    Moon,
    /// The Map locket, her wish, seeds on Win.
    Garden,
    /// Retired (#1303): the Feed locket moved into the House. Kept so saves that list it still load; never taken.
    Feed,
    /// The journal, on a later day than the moon. Silent.
    Journal,
    /// The House locket (#1303), at the first harvest, with the kitchen in it. Its wake rolls her wish again, for a dish chance (#1488).
    House,
    /// The Caves, once the caves map is learned and the Caves built (#1545).
    Caves,
    /// The moth cart (#1441, #1516): right after the kitchen (#1441), where starshine is bought.
    Cart,
    /// The feed table, at the first dish.
    Table,
    /// The study (research), with the kitchen in the House (#1545).
    Study,
    /// The record player, once the record room is learned and built.
    Records,
    /// The wardrobe, once the pattern book is learned and the wardrobe built.
    Wardrobe,
    /// Gentle/deep and the ward row, after 3 full sessions.
    Ward,
    /// The "we're doing" task chip on FocusSetup and the Charms locket on Main (#1304, #1306), at the next Main visit after the Ward.
    Charms,
    /// The rune picker on FocusSetup (#1460), once her first lucky moment has shown what a poured colour is for.
    Runes,
}

/// Where `take` is being asked. Only these two screens introduce anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    Main,
    FocusDone,
    /// A won level (#1615): a place wake reached mid-play gets its Isle visit without a relaunch.
    Win,
}

pub const ORDER: [Wake; 13] = [
    Wake::Moon, Wake::Garden, Wake::House, Wake::Study, Wake::Cart, Wake::Table, Wake::Records, Wake::Wardrobe, Wake::Journal, Wake::Caves, Wake::Ward, Wake::Charms, Wake::Runes,
];
/// Won levels that free the next place wake when no focus spell has.
pub const WINS_PER_WAKE: u32 = 3;

impl Wake {
    /// Her one line, or None for a silent wake. Show it with a glow and the guide hand on the new thing.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Wake::Garden => Some(copy::wake::GARDEN),
            Wake::House => Some(copy::wake::HOUSE),
            Wake::Caves => Some(copy::wake::CAVES),
            Wake::Ward => Some(copy::wake::WARD),
            Wake::Charms => Some(copy::wake::CHARMS),
            _ => None,
        }
    }
    /// Her line on the place's first Isle visit (`Step::See`): its wake line, or one of its own for a silent place.
    pub fn meet_line(self) -> Option<&'static str> {
        self.line().or(match self {
            Wake::Study => Some(copy::wake::STUDY),
            Wake::Cart => Some(copy::wake::CART),
            Wake::Table => Some(copy::wake::TABLE),
            Wake::Records => Some(copy::wake::RECORDS),
            Wake::Wardrobe => Some(copy::wake::WARDROBE),
            _ => None,
        })
    }
    /// A place wake: it waits for the spacing since the last one (#1441).
    fn spaced(self) -> bool {
        matches!(self, Wake::House | Wake::Cart | Wake::Table | Wake::Study | Wake::Records | Wake::Wardrobe | Wake::Caves | Wake::Runes)
    }
    /// A place with a spot on the Isle after the Garden (#1615).
    pub fn is_place(self) -> bool {
        matches!(self, Wake::House | Wake::Cart | Wake::Table | Wake::Study | Wake::Records | Wake::Wardrobe | Wake::Caves)
    }
    /// Whether it may come out at `moment`: the Ward on FocusDone only, a place on any, the rest on Main.
    fn at(self, moment: Moment) -> bool {
        match self {
            Wake::Ward => moment == Moment::FocusDone,
            _ if self.is_place() => true,
            _ => moment == Moment::Main,
        }
    }
}

/// The places that have woken and not been entered (#1615, #1633), in wake order. None on an old save (`ladder` false).
pub fn unmet(save: &Save) -> impl Iterator<Item = Wake> + '_ {
    ORDER.into_iter().filter(|&w| save.ladder && w.is_place() && woken(save, w) && !save.met.contains(&w))
}

/// What `Step::See` can show, in order: each unmet place, then the journeys (`Wake::Charms`, met on the Charms page's journeys
/// tab) once the Charms woke and a "not now" week has passed (#1633). All are offered so a skipped one never hides the rest (#1689).
pub fn to_meet(save: &Save) -> impl Iterator<Item = Wake> + '_ {
    let day = save.today.day().unwrap_or(0);
    let charms = save.ladder && woken(save, Wake::Charms) && !save.met.contains(&Wake::Charms) && !save.body_charms.resting(day);
    unmet(save).chain(charms.then_some(Wake::Charms))
}

/// She entered `w`'s door: it is met.
pub fn meet(save: &mut Save, w: Wake) {
    if !save.met.contains(&w) {
        save.met.push(w);
    }
}

/// Has `w` woken for this save? Always true on an old save (`ladder` false).
pub fn woken(save: &Save, w: Wake) -> bool {
    !save.ladder || save.woke.contains(&w)
}

/// The row's own condition (not whether it is already woken, nor which screen it may come out on). `day` is `bonus::day(now, offset)`.
pub fn due(save: &Save, w: Wake, day: u64) -> bool {
    match w {
        Wake::Moon => save.rewards.sessions > 0 || save.progress.xp > 0 || save.focus.as_ref().is_some_and(|s| s.bonus.is_some()),
        Wake::Garden => woken(save, Wake::Moon),
        Wake::Feed => false,
        Wake::Journal => save.moon_day.is_some_and(|d| day > d),
        // The first harvest, even if it was all fed or given away since: every plant harvest leaves hay, which only the Barn
        // spends, and the Barn opens a level after the kitchen. The kitchen's level is the backstop so its level-up card never
        // lands on a House with no locket. An old ladder save that already woke Feed woke it at its first harvest.
        Wake::House => {
            let g = &save.garden;
            woken(save, Wake::Feed) || g.hay > 0 || !g.food.is_empty() || save.kitchen.dishes.iter().any(|&n| n > 0) || save.progress.level() >= crate::kitchen::wakes()
        }
        Wake::Caves => save.research.built(Study::CavesMap),
        // the first finished focus that paid a minute (#1516), so starshine is buyable from then on; replaces the House rule.
        // Journal answers pay xp with no focus, so their share doesn't count (as on the Home stats).
        Wake::Cart => save.rewards.sessions > 0 || save.progress.xp > save.journal.len() as u32 * crate::journal::DAILY_XP,
        // the book remembers the first dish even if it was fed before a spaced Main visit; a fallback dish never enters it
        Wake::Table => woken(save, Wake::House) && (!save.kitchen.book.is_empty() || save.kitchen.dishes.iter().any(|&n| n > 0)),
        Wake::Study => woken(save, Wake::House),
        Wake::Records => woken(save, Wake::Study) && save.research.built(Study::RecordRoom),
        Wake::Wardrobe => woken(save, Wake::Study) && save.research.built(Study::PatternBook),
        Wake::Ward => save.rewards.sessions >= 3,
        // after the 3rd full session, once the Ward has come out: the next Main visit
        Wake::Charms => save.rewards.sessions >= 3 && woken(save, Wake::Ward),
        Wake::Runes => save.luck.first_lucky(!save.garden.shimmers.is_empty()).is_some(),
    }
}

/// The first wake, in enum order, that is due, not yet woken and allowed at `moment`; marks it woken. At most one per call, so
/// a visit meets one new thing. `day` is `bonus::day(now, offset)`. The caller writes the save. A wake not allowed at this
/// moment waits for its own screen. On FocusDone, call it only while `save.news()` is empty (the level-up card goes first).
pub fn take(save: &mut Save, moment: Moment, day: u64) -> Option<Wake> {
    // a place off Main only after the Garden, so a first Win never sends a new player to an Isle with one cart on it
    let early = moment != Moment::Main && !woken(save, Wake::Garden);
    let w = ORDER.into_iter().find(|&w| w.at(moment) && !(early && w.is_place()) && !woken(save, w) && due(save, w, day) && (!w.spaced() || spaced(save)))?;
    mark(save, w, day);
    Some(w)
}

/// Entering the Garden can precede a Main visit. Return just the wakes reached on this entry, in reveal order.
pub fn enter_garden(save: &mut Save, day: u64) -> &[Wake] {
    let before = save.woke.len();
    for w in [Wake::Moon, Wake::Garden] {
        if !woken(save, w) {
            mark(save, w, day);
        }
    }
    &save.woke[before..]
}

pub(crate) fn is_origin(p: &(u32, u32)) -> bool {
    *p == (0, 0)
}

/// A focus spell, or 3 won levels, have passed since the last place wake. A return to Main alone never counts.
fn spaced(save: &Save) -> bool {
    let (sessions, wins) = save.wake_at;
    save.rewards.sessions > sessions || save.progress.wins >= wins + WINS_PER_WAKE
}

fn mark(save: &mut Save, w: Wake, day: u64) {
    save.woke.push(w);
    if w == Wake::Garden || w.spaced() {
        save.wake_at = (save.rewards.sessions, save.progress.wins);
    }
    if w == Wake::Moon {
        save.moon_day = Some(day);
    }
    if w == Wake::House && save.progress.level() >= crate::kitchen::wakes() {
        save.roll_wish(); // the kitchen is open: the next wish may be a dish (#1488)
    }
    if w == Wake::Charms {
        save.sync_shelf(); // her items join the break list now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after_one_session() -> Save {
        let mut s = Save::fresh();
        s.rewards.sessions = 1;
        s
    }

    #[test]
    fn a_journal_answer_alone_leaves_the_cart_asleep() {
        let l = crate::journal::Lines::parse(include_str!("../../assets/bumbleina.txt")).unwrap();
        let mut s = Save::fresh();
        s.answer(&l, 5, "rain");
        assert!(s.progress.xp > 0 && !due(&s, Wake::Cart, 6));
        s.progress.xp += 1;
        assert!(due(&s, Wake::Cart, 6), "a paid focus minute on top wakes it");
    }

    #[test]
    fn garden_entry_respects_an_existing_moon_and_a_pre_ladder_save() {
        let mut s = after_one_session();
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Moon));
        assert_eq!(enter_garden(&mut s, 6), [Wake::Garden]);
        assert_eq!(s.moon_day, Some(5));
        assert!(enter_garden(&mut Save::new(), 6).is_empty());
    }

    #[test]
    fn a_new_save_walks_one_wake_per_visit() {
        let mut s = Save::fresh();
        assert!(ORDER.iter().all(|&w| !woken(&s, w)));
        assert_eq!(take(&mut s, Moment::Main, 5), None, "nothing is due before the first focus");
        s.rewards.sessions = 1;
        assert_eq!(take(&mut s, Moment::FocusDone, 5), None, "the moon waits for Main");
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Moon));
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Garden));
        assert_eq!(take(&mut s, Moment::Main, 5), None);
        assert_eq!(take(&mut s, Moment::Main, 6), Some(Wake::Journal), "a later day");
        assert_eq!(s.moon_day, Some(5));
    }

    #[test]
    fn every_place_has_a_line_for_its_isle_visit() {
        for w in ORDER.into_iter().filter(|w| w.is_place()) {
            assert!(w.meet_line().is_some_and(|l| l.len() < 50), "{w:?}");
        }
    }

    #[test]
    fn a_place_waits_for_the_garden_before_waking_off_main() {
        let mut s = after_one_session();
        mark(&mut s, Wake::Moon, 5);
        s.progress.wins = WINS_PER_WAKE;
        assert!(due(&s, Wake::Cart, 5));
        assert_eq!(take(&mut s, Moment::Win, 5), None, "no Isle visit for a lone cart before the Garden");
        assert_eq!(take(&mut s, Moment::FocusDone, 5), None);
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Garden));
        s.progress.wins += WINS_PER_WAKE;
        assert_eq!(take(&mut s, Moment::Win, 5), Some(Wake::Cart));
    }

    #[test]
    fn an_old_save_has_everything_woken_forever() {
        let mut s = Save::new();
        s.rewards.sessions = 9;
        assert!(ORDER.iter().all(|&w| woken(&s, w)));
        assert_eq!(take(&mut s, Moment::Main, 1), None);
        assert_eq!(take(&mut s, Moment::FocusDone, 1), None);
    }

    #[test]
    fn two_due_wakes_come_out_oldest_first_on_two_calls() {
        let mut s = after_one_session();
        s.progress.xp = crate::xp::xp_for(2);
        s.garden.food.push(crate::garden::Species::Kale);
        let got: Vec<_> = (0..5).map(|_| take(&mut s, Moment::Main, 5)).collect();
        assert_eq!(got, [Some(Wake::Moon), Some(Wake::Garden), None, None, None], "the House waits for a spell or 3 wins");
        s.progress.wins = WINS_PER_WAKE;
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::House));
    }

    #[test]
    fn an_old_ladder_save_that_woke_feed_gets_the_house_with_no_food_below_level_2() {
        let mut s = after_one_session();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::Feed];
        assert!(s.progress.level() < 2 && s.garden.food.is_empty());
        assert!(due(&s, Wake::House, 5));
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::House));
    }

    #[test]
    fn the_house_stays_due_after_the_harvest_is_all_fed() {
        let mut s = after_one_session();
        s.garden.pots[0] = Some(crate::garden::Bud::Plant(crate::garden::Species::Kale));
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: true, seen: true });
        s.garden.harvest(0).unwrap();
        s.feed(crate::garden::Species::Kale);
        assert!(s.garden.food.is_empty() && s.kitchen.dishes.iter().all(|&n| n == 0));
        assert!(due(&s, Wake::House, 5));
    }

    #[test]
    fn the_house_is_due_at_the_kitchens_level_with_no_harvest() {
        let mut s = after_one_session();
        s.progress.xp = crate::xp::xp_for(2);
        assert!(s.garden.food.is_empty() && s.garden.hay == 0 && s.progress.level() == 2);
        assert!(due(&s, Wake::House, 5));
    }

    #[test]
    fn a_save_that_never_harvested_has_no_house_due() {
        let s = after_one_session();
        assert!(!due(&s, Wake::House, 5));
        assert!(!due(&Save::fresh(), Wake::House, 5));
    }

    #[test]
    fn ward_comes_out_on_focus_done_only_and_never_on_main() {
        let mut s = after_one_session();
        s.rewards.sessions = 3;
        assert_eq!((take(&mut s, Moment::Main, 5), take(&mut s, Moment::Main, 5), take(&mut s, Moment::Main, 5)), (Some(Wake::Moon), Some(Wake::Garden), None));
        assert_eq!(take(&mut s, Moment::FocusDone, 5), Some(Wake::Ward));
    }

    #[test]
    fn charms_wake_on_the_main_visit_after_the_ward() {
        let mut s = after_one_session();
        s.rewards.sessions = 3;
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::Cart];
        assert_eq!(take(&mut s, Moment::Main, 5), None, "not before the Ward");
        assert_eq!(take(&mut s, Moment::FocusDone, 5), Some(Wake::Ward));
        assert_eq!(take(&mut s, Moment::FocusDone, 5), None, "Charms waits for Main");
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Charms));
        assert_eq!(Wake::Charms.line(), Some(copy::wake::CHARMS));
    }

    #[test]
    fn her_items_join_the_break_list_only_once_charms_wakes() {
        let mut s = Save::fresh();
        s.sync_shelf();
        assert!(s.body_charms.owned.is_empty(), "the ladder's early saves keep the old tray");
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::Cart, Wake::Ward];
        s.rewards.sessions = 3;
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Charms));
        assert!(!s.body_charms.owned.is_empty());
        assert!(!Save::new().body_charms.owned.is_empty(), "an old save counts as woken");
    }

    #[test]
    fn woke_serialises_as_lowercase_strings() {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Ward];
        let back = Save::from_json(&s.to_json()).unwrap();
        assert!(s.to_json().contains("\"moon\"") && back == s);
    }

    #[test]
    fn a_fresh_save_studies_the_barn_plans_first_and_the_caves_wake_only_after_their_map() {
        use crate::research::{Lack, COST, STUDY_MIN};
        let mut s = Save::fresh();
        s.rewards.sessions = 1;
        s.garden.hay = 1; // the first harvest
        s.progress.xp = crate::xp::xp_for(99);
        s.satchel.unlocked[0] = true;
        let mut got = vec![];
        for _ in 0..4 {
            s.rewards.sessions += 1;
            got.extend(take(&mut s, Moment::Main, 5));
        }
        assert_eq!(got[..4], [Wake::Moon, Wake::Garden, Wake::House, Wake::Study], "the study wakes with the kitchen, at any level");
        let open = |s: &Save| Study::ALL.into_iter().filter(|&st| !s.research.learned(st) && s.research.locked(st, 99).is_none()).collect::<Vec<_>>();
        assert_eq!(open(&s), [Study::BarnPlans], "only the barn plans at first");
        assert_eq!(s.research.locked(Study::Coop, 99), Some(Lack::Plans));
        let learn = |s: &mut Save, st| {
            s.garden.mana[crate::garden::SKY as usize] = COST;
            s.research.start(0, st, &mut s.garden, s.progress.level()).unwrap();
            s.research.credit(STUDY_MIN);
        };
        learn(&mut s, Study::BarnPlans);
        assert_eq!(open(&s), [Study::Coop, Study::Stall, Study::CloudPen, Study::CavesMap, Study::PatternBook, Study::RecordRoom], "then the homes and the places (the hive waits for flowers)");
        assert!(!s.caves_awake() && !due(&s, Wake::Caves, 5));
        learn(&mut s, Study::CavesMap);
        assert!(s.caves_awake() && !due(&s, Wake::Caves, 5), "the map deals violet; the Caves wait to be built");
        s.garden.mana[crate::garden::PURPLE as usize] = 6;
        s.research.build(Study::CavesMap, &mut s.garden).unwrap();
        assert!(due(&s, Wake::Caves, 5));
    }

    /// Everything but the spacing is due from the start, so only the spacing can hold a wake back.
    fn eager() -> Save {
        let mut s = Save::fresh();
        s.garden.hay = 1;
        s.kitchen.dishes[0] = 1;
        s.research.grant(Study::RecordRoom);
        s.research.grant(Study::PatternBook);
        s
    }

    #[test]
    fn a_fresh_save_day_wakes_the_house_in_order_one_gap_apart() {
        // W = a won level, S = a 15-minute spell, M = back on Main (asked twice, as a double visit would)
        let day = "WWWSMWWWMWWWMMSMWWWMWWWWMWWWM";
        assert_eq!((day.matches('W').count(), day.matches('S').count()), (19, 2));
        let mut s = eager();
        let mut got = vec![];
        for c in day.chars() {
            match c {
                'W' => s.progress.wins += 1,
                'S' => s.rewards.sessions += 1,
                _ => {
                    let first = take(&mut s, Moment::Main, 5);
                    let again = take(&mut s, Moment::Main, 5);
                    assert!(again.is_none() || first == Some(Wake::Moon), "{again:?} right after {first:?}");
                    got.extend(first.map(|w| (w, s.wake_at)).into_iter().chain(again.map(|w| (w, s.wake_at))));
                }
            }
        }
        let names: Vec<_> = got.iter().map(|g| g.0).collect();
        assert_eq!(names, [Wake::Moon, Wake::Garden, Wake::House, Wake::Study, Wake::Cart, Wake::Table, Wake::Records, Wake::Wardrobe]);
        for pair in got.windows(2).skip(1) {
            let ((_, (s0, w0)), (_, (s1, w1))) = (pair[0], pair[1]);
            assert!(s1 > s0 || w1 >= w0 + WINS_PER_WAKE, "{:?} came with no spell or 3 wins since {:?}", pair[1].0, pair[0].0);
        }
        assert!(woken(&s, Wake::Cart) && crate::shop::cart_open(&s));
    }

    #[test]
    fn the_rooms_wake_in_ladder_order() {
        let mut s = eager();
        s.woke = vec![Wake::Moon, Wake::Garden];
        let mut order = vec![];
        for _ in 0..9 {
            s.rewards.sessions += 1;
            order.extend(take(&mut s, Moment::Main, 5));
        }
        assert_eq!(order, [Wake::House, Wake::Study, Wake::Cart, Wake::Table, Wake::Records, Wake::Wardrobe]);
    }

    #[test]
    fn waking_the_house_rolls_her_wish_so_a_dish_can_come() {
        let mut s = Save::fresh();
        s.progress.xp = crate::xp::xp_for(crate::kitchen::wakes());
        s.garden.hay = 1;
        let got = (0..60).filter(|_| { s.woke = vec![Wake::Moon, Wake::Garden]; s.dish_want = None; mark(&mut s, Wake::House, 5); s.dish_want.is_some() }).count();
        assert!(got > 10, "{got} of 60 rolled a dish");
    }

    #[test]
    fn a_dish_fed_before_the_next_visit_still_wakes_the_table() {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House];
        assert!(!due(&s, Wake::Table, 5));
        s.kitchen.book.push(crate::kitchen::Dish::NoodleBowl); // cooked, collected and fed: no dish left in the pantry
        assert!(due(&s, Wake::Table, 5));
    }
}
