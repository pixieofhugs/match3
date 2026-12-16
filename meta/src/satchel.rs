//! The satchel's magic items (design/levels.md § Satchel): each unlocks on its level with 3 free uses.
//! Where more come from is undecided (#68), so nothing here adds uses after the free ones.
use serde::{Deserialize, Serialize};

/// The items in design/levels.md order: comet charm, moon pin, bomb charm, fairy swap, star charm, shooting star, teacup twirl.
pub const ITEMS: usize = 7;
/// The board level (1-based) each item unlocks on.
pub const UNLOCK_AT: [u32; ITEMS] = [10, 12, 16, 21, 26, 32, 42];
/// Pre-level charms, chosen on LevelStart; the other four are used on the board.
pub const CHARMS: [usize; 3] = [0, 2, 4];
pub const IN_LEVEL: [usize; 4] = [1, 3, 5, 6];
pub const FREE_USES: u32 = 3;
/// Each item's name and what it does (design/levels.md § Satchel), for ItemUnlock and the arm line.
pub const NAMES: [&str; ITEMS] = ["comet charm", "moon pin", "bomb charm", "fairy swap", "star charm", "shooting star", "teacup twirl"];
pub const EFFECTS: [&str; ITEMS] = [
    "start the challenge with a row clearer on the board",
    "tap a piece to clear it, or one layer of a blocker",
    "start the challenge with a bomb on the board",
    "swipe any two pieces to swap them, match or not",
    "start the challenge with a star on the board",
    "tap a row to clear all of it",
    "tap the board to shuffle it",
];
/// What each item does in Bumbleina's short words, under its name on ItemUnlock (#192).
pub const DOES: [&str; ITEMS] = [
    "starts a challenge with a row clearer",
    "tap a piece to clear it, or a layer",
    "starts a challenge with a bomb",
    "swap any two pieces, match or not",
    "starts a challenge with a star",
    "tap a row to clear it",
    "tap the board to shuffle it",
];

/// Uses left of each item, and which have been given their free uses. Old saves start empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Satchel {
    #[serde(deserialize_with = "crate::lenient")]
    pub uses: [u32; ITEMS],
    #[serde(deserialize_with = "crate::lenient")]
    pub unlocked: [bool; ITEMS],
}

impl Satchel {
    /// Gives the free uses of every item unlocked by board level `level`, once each. True when it changed.
    pub fn unlock(&mut self, level: u32) -> bool {
        let mut changed = false;
        for k in 0..ITEMS {
            if level >= UNLOCK_AT[k] && !self.unlocked[k] {
                (self.unlocked[k], self.uses[k], changed) = (true, self.uses[k] + FREE_USES, true);
            }
        }
        changed
    }
    /// Hands one use of item `k` back (a lost level returns the charms it spent, #437).
    pub fn give_back(&mut self, k: usize) {
        self.uses[k] += 1;
    }
    /// Uses one of item `k`; false (and nothing spent) when none are left.
    pub fn spend(&mut self, k: usize) -> bool {
        let ok = self.uses[k] > 0;
        self.uses[k] -= ok as u32;
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Save;

    #[test]
    fn free_uses_unlock_once_spend_down_and_survive_a_save() {
        let mut s = Save::new();
        assert!(!s.satchel.unlock(9) && !s.satchel.spend(0));
        assert!(s.satchel.unlock(12));
        assert_eq!(s.satchel.uses, [3, 3, 0, 0, 0, 0, 0]);
        assert!(!s.satchel.unlock(12), "replaying never refills");
        assert!(s.satchel.spend(1));
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.satchel.uses, [3, 2, 0, 0, 0, 0, 0]);
        let old = Save::from_json("{\"version\":1,\"bank\":{\"moves\":1}}").unwrap();
        assert_eq!(old.satchel, Satchel::default());
    }
}
