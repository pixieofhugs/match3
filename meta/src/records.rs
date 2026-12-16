//! The record player's stacks (#852): per place, the music tracks that take turns there, like an old record changer.
//! Picks rotate, never replace: adding a record puts it at the end of the stack, and a stack never empties.
//! Tracks are the game's music slots (`TRACKS` in the app); the boss tracks on hard levels stay fixed, so they are
//! in no stack.
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// The places a stack plays: home (Main, the House, the Map and the places), challenges (the board), focus (the timer).
pub const PLACES: [&str; 3] = ["home", "challenges", "focus"];
pub const HOME: usize = 0;
pub const LEVELS: usize = 1;
pub const FOCUS: usize = 2;

/// Each place's rotation before the record player: what a save that never opens the room keeps playing.
pub const HOME_SLOTS: [usize; 11] = [0, 3, 10, 11, 12, 13, 14, 15, 16, 17, 23];
pub const BOARD_SLOTS: [usize; 8] = [1, 5, 6, 7, 18, 19, 20, 21];
pub const FOCUS_SLOTS: [usize; 3] = [2, 8, 9];
/// How many music slots the app bundles, and which are boss tracks (in no stack); the app tests both against `TRACKS`.
pub const TRACK_COUNT: usize = 24;
pub const BOSS_SLOTS: [usize; 2] = [4, 22];

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Records {
    /// A stack per place, in `PLACES` order; the last one is the record on the platter.
    pub stacks: [Vec<usize>; 3],
}

impl Default for Records {
    fn default() -> Records {
        Records { stacks: [HOME_SLOTS.to_vec(), BOARD_SLOTS.to_vec(), FOCUS_SLOTS.to_vec()] }
    }
}

impl Records {
    /// A new save's stacks: the old rotations, less the records only the moth tailor sells (#913).
    pub fn start() -> Records {
        let mut r = Records::default();
        r.stacks.iter_mut().for_each(|s| s.retain(|t| !crate::shop::RECORDS.contains(t)));
        r
    }

    /// The place's stack, minus any slot that is not a playable track (out of range, or a boss track); a hand-edited
    /// or damaged stack with nothing left plays the place's old rotation instead of nothing or a crash.
    pub fn stack(&self, place: usize) -> Cow<'_, [usize]> {
        let ok = |t: &usize| *t < TRACK_COUNT && !BOSS_SLOTS.contains(t);
        let s = &self.stacks[place];
        if s.iter().all(ok) && !s.is_empty() {
            Cow::Borrowed(s)
        } else {
            match s.iter().copied().filter(ok).collect::<Vec<_>>() {
                v if v.is_empty() => Cow::Borrowed(Records::DEFAULT[place]),
                v => Cow::Owned(v),
            }
        }
    }
    const DEFAULT: [&'static [usize]; 3] = [&HOME_SLOTS, &BOARD_SLOTS, &FOCUS_SLOTS];

    /// Puts `track` at the end of the place's stack (moving it there if it was already in); it takes its turn when it
    /// comes round, and only the record player room plays it now.
    pub fn add(&mut self, place: usize, track: usize) {
        let s = &mut self.stacks[place];
        s.retain(|&t| t != track);
        s.push(track);
    }

    /// Takes the `i`th record shown (see `stack`) off the place's stack, unless it is the last one left. True when it
    /// came off. A damaged stack is replaced by the shown one, so the screen and the save agree from then on.
    pub fn remove(&mut self, place: usize, i: usize) -> bool {
        let mut shown = self.stack(place).into_owned();
        let off = shown.len() > 1 && i < shown.len();
        if off {
            shown.remove(i);
            self.stacks[place] = shown;
        }
        off
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_rotate_and_a_stack_never_empties() {
        let mut r = Records::default();
        assert_eq!(r.stack(FOCUS).to_vec(), FOCUS_SLOTS);
        r.add(FOCUS, 13);
        assert_eq!(r.stack(FOCUS).to_vec(), [2, 8, 9, 13], "a pick joins the turns, replacing nothing");
        r.add(FOCUS, 2);
        assert_eq!(r.stack(FOCUS).to_vec(), [8, 9, 13, 2], "one already in moves to the top, never twice");
        while r.remove(FOCUS, 0) {}
        assert_eq!(r.stack(FOCUS).to_vec(), [2], "the last record stays");
        assert!(!r.remove(FOCUS, 5));
        r.stacks[HOME].clear();
        assert_eq!(r.stack(HOME).to_vec(), HOME_SLOTS, "an empty stack plays the old rotation");
        assert_eq!(r.stack(LEVELS).to_vec(), BOARD_SLOTS, "other places are untouched");
        r.stacks[HOME] = vec![99, 3, 4];
        assert_eq!(r.stack(HOME).to_vec(), [3], "out-of-range and boss slots drop out");
        r.stacks[HOME] = vec![99, 22];
        assert_eq!(r.stack(HOME).to_vec(), HOME_SLOTS, "nothing left plays the old rotation");
        r.stacks[HOME] = vec![99, 3, 5];
        assert!(r.remove(HOME, 0));
        assert_eq!(r.stacks[HOME], [5], "the shown first record (track 3) came off, not the junk slot");
    }
}
