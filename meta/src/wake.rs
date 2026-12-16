//! Wakes (#1131, #1132): the new-player ladder. A new save meets one new thing at a time; this answers "has X woken?"
//! (`woken`) and "what should be introduced now?" (`take`). Old saves (`ladder` false) have everything woken.
//! A screen hides what isn't `woken` and calls `take` once per visit (when the mode changes into Main or FocusDone).
use crate::{copy, Save};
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
    /// The House locket (#1303), at the first harvest, with only the kitchen table in it.
    House,
    /// The Caves, when the moon and the board have both reached them (`Save::caves_awake`).
    Caves,
    /// Gentle/deep and the ward row, after 3 full sessions.
    Ward,
}

/// Where `take` is being asked. Only these two screens introduce anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Moment {
    Main,
    FocusDone,
}

pub const ORDER: [Wake; 6] = [Wake::Moon, Wake::Garden, Wake::House, Wake::Journal, Wake::Caves, Wake::Ward];

impl Wake {
    /// Her one line, or None for a silent wake. Show it with a glow and the guide hand on the new thing.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Wake::Garden => Some(copy::wake::GARDEN),
            Wake::House => Some(copy::wake::HOUSE),
            Wake::Caves => Some(copy::wake::CAVES),
            Wake::Ward => Some(copy::wake::WARD),
            _ => None,
        }
    }
    fn moment(self) -> Moment {
        if self == Wake::Ward { Moment::FocusDone } else { Moment::Main }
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
        Wake::House => !save.garden.food.is_empty() || save.kitchen.dishes.iter().any(|&n| n > 0), // the first harvest
        Wake::Caves => save.caves_awake(),
        Wake::Ward => save.rewards.sessions >= 3,
    }
}

/// The first wake, in enum order, that is due, not yet woken and allowed at `moment`; marks it woken. At most one per call, so
/// a visit meets one new thing. `day` is `bonus::day(now, offset)`. The caller writes the save. A wake not allowed at this
/// moment waits for its own screen. On FocusDone, call it only while `save.news()` is empty (the level-up card goes first).
pub fn take(save: &mut Save, moment: Moment, day: u64) -> Option<Wake> {
    let w = ORDER.into_iter().find(|&w| w.moment() == moment && !woken(save, w) && due(save, w, day))?;
    save.woke.push(w);
    if w == Wake::Moon {
        save.moon_day = Some(day);
    }
    Some(w)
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
        assert_eq!(got, [Some(Wake::Moon), Some(Wake::Garden), Some(Wake::House), None, None]);
    }

    #[test]
    fn ward_comes_out_on_focus_done_only_and_never_on_main() {
        let mut s = after_one_session();
        s.rewards.sessions = 3;
        assert_eq!((take(&mut s, Moment::Main, 5), take(&mut s, Moment::Main, 5), take(&mut s, Moment::Main, 5)), (Some(Wake::Moon), Some(Wake::Garden), None));
        assert_eq!(take(&mut s, Moment::FocusDone, 5), Some(Wake::Ward));
    }

    #[test]
    fn woke_serialises_as_lowercase_strings() {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Ward];
        let back = Save::from_json(&s.to_json()).unwrap();
        assert!(s.to_json().contains("\"moon\"") && back == s);
    }

    #[test]
    fn the_caves_wake_on_main_only_when_the_moon_and_the_board_both_reach_them() {
        let mut s = Save::fresh();
        s.progress.xp = crate::xp::xp_for(crate::caves::wakes());
        assert!(!s.caves_awake() && !s.caves_ready());
        assert!((0..9).all(|_| take(&mut s, Moment::Main, 5) != Some(Wake::Caves)));
        s.satchel.unlocked[0] = true;
        assert!(s.caves_awake());
        assert_eq!(take(&mut s, Moment::Main, 5), Some(Wake::Caves));
        let mut old = Save::new();
        old.progress.xp = crate::xp::xp_for(crate::caves::wakes());
        assert!(old.caves_awake(), "an old save needs no satchel item");
    }
}
