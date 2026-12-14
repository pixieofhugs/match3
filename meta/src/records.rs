//! The record player's stacks (#852): per place, the music tracks that take turns there, like an old record changer.
//! Picks rotate, never replace: adding a record puts it at the end of the stack, and a stack never empties.
//! Tracks are the game's music slots (`TRACKS` in the app); the boss tracks on hard levels stay fixed, so they are
//! in no stack.
use serde::{Deserialize, Serialize};

/// The places a stack plays: home (Main, the House, the Map and the places), levels (the board), focus (the timer).
pub const PLACES: [&str; 3] = ["home", "levels", "focus"];
pub const HOME: usize = 0;
pub const LEVELS: usize = 1;
pub const FOCUS: usize = 2;

/// Each place's rotation before the record player: what a save that never opens the room keeps playing.
pub const HOME_SLOTS: [usize; 11] = [0, 3, 10, 11, 12, 13, 14, 15, 16, 17, 23];
pub const BOARD_SLOTS: [usize; 8] = [1, 5, 6, 7, 18, 19, 20, 21];
pub const FOCUS_SLOTS: [usize; 3] = [2, 8, 9];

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
    /// The place's stack; a hand-edited or damaged empty one plays the place's old rotation instead of nothing.
    pub fn stack(&self, place: usize) -> &[usize] {
        match &self.stacks[place] {
            s if s.is_empty() => Records::DEFAULT[place],
            s => s,
        }
    }
    const DEFAULT: [&'static [usize]; 3] = [&HOME_SLOTS, &BOARD_SLOTS, &FOCUS_SLOTS];

    /// Puts `track` on top of the place's stack (moving it there if it was already in), so it plays next.
    pub fn add(&mut self, place: usize, track: usize) {
        let s = &mut self.stacks[place];
        s.retain(|&t| t != track);
        s.push(track);
    }

    /// Takes the `i`th record off the place's stack, unless it is the last one left. True when it came off.
    pub fn remove(&mut self, place: usize, i: usize) -> bool {
        let s = &mut self.stacks[place];
        let off = s.len() > 1 && i < s.len();
        if off {
            s.remove(i);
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
        assert_eq!(r.stack(FOCUS), FOCUS_SLOTS);
        r.add(FOCUS, 13);
        assert_eq!(r.stack(FOCUS), [2, 8, 9, 13], "a pick joins the turns, replacing nothing");
        r.add(FOCUS, 2);
        assert_eq!(r.stack(FOCUS), [8, 9, 13, 2], "one already in moves to the top, never twice");
        while r.remove(FOCUS, 0) {}
        assert_eq!(r.stack(FOCUS), [2], "the last record stays");
        assert!(!r.remove(FOCUS, 5));
        r.stacks[HOME].clear();
        assert_eq!(r.stack(HOME), HOME_SLOTS, "an empty stack plays the old rotation");
        assert_eq!(r.stack(LEVELS), BOARD_SLOTS, "other places are untouched");
    }
}
