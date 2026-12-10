//! The meta layer: what persists between levels. Pure and deterministic like `core`: no I/O, no clock,
//! no global RNG (time and seeds, once something needs them, are passed in). `serde` lives here, never in `core`.
pub mod bonus;
pub mod copy;

use serde::{Deserialize, Serialize};

pub mod focus;

/// Bump when the save layout changes in a way old files can't be read as.
pub const SAVE_VERSION: u32 = 1;
/// A fresh save's gift, until creation (#8) exists. PRODUCT.md section 6.
pub const STARTER_GIFT: u32 = 60;

/// The saved-up moves: filled by focus, drawn down by every legal swap. No cap.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct MoveBank {
    pub moves: u32,
}

impl MoveBank {
    pub fn is_empty(&self) -> bool {
        self.moves == 0
    }
    /// Spends one move; false (and nothing spent) when the bank is empty.
    pub fn draw(&mut self) -> bool {
        if self.moves == 0 {
            return false;
        }
        self.moves -= 1;
        true
    }
    pub fn credit(&mut self, n: u32) {
        self.moves = self.moves.saturating_add(n);
    }
}

/// The one save file. `version` is first so it stays at the top of the JSON.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Save {
    pub version: u32,
    pub bank: MoveBank,
    /// The running focus session, if any. Added after v1 shipped: old files lack it and load as `None`, so no version bump.
    #[serde(default)]
    pub focus: Option<focus::Session>,
    /// Bonus state (#6). Defaults for old files, so no version bump.
    #[serde(default)]
    pub rewards: bonus::Rewards,
}

impl Save {
    pub fn new() -> Save {
        Save { version: SAVE_VERSION, bank: MoveBank { moves: STARTER_GIFT }, focus: None, rewards: Default::default() }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("plain data serialises")
    }
    /// Rejects bad JSON and any version this build doesn't know, rather than guessing at it.
    pub fn from_json(s: &str) -> Result<Save, String> {
        let save: Save = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if save.version != SAVE_VERSION {
            return Err(format!("save version {} (this build reads {SAVE_VERSION})", save.version));
        }
        Ok(save)
    }
}

impl Default for Save {
    fn default() -> Save {
        Save::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_core::{parse, Game};

    #[test]
    fn fresh_save_has_the_starter_gift() {
        assert_eq!(Save::new().bank.moves, 60);
    }

    #[test]
    fn draw_spends_one_and_stops_at_empty() {
        let mut b = MoveBank { moves: 1 };
        assert!(b.draw());
        assert!(b.is_empty());
        assert!(!b.draw());
        assert_eq!(b.moves, 0);
    }

    #[test]
    fn credit_refills_so_play_can_resume() {
        let mut b = MoveBank { moves: 0 };
        b.credit(10);
        assert!(!b.is_empty());
        assert_eq!(b.moves, 10);
    }

    /// The rule the app applies: legal swap draws one, illegal swap costs nothing, a win credits the leftovers.
    #[test]
    fn real_swaps_cost_only_when_legal_and_a_win_credits_leftovers() {
        let level = parse("moves 20\ncolors 4\ngoal red 3\ngrid\n......\n......\n......\n......\n......\n......\n").unwrap();
        let mut g = Game::new(&level, 7);
        let mut bank = Save::new().bank;
        let (mut legal, mut illegal) = (0, 0);
        for (a, b) in (0..g.cells.len() - 1).map(|i| (i, i + 1)) {
            if g.over() {
                break;
            }
            let moves_before = g.moves_left;
            if g.swap(a, b).is_some() {
                assert!(bank.draw());
                legal += 1;
                assert_eq!(g.moves_left, moves_before - 1);
            } else {
                illegal += 1;
                assert_eq!(g.moves_left, moves_before);
            }
        }
        assert!(legal > 0 && illegal > 0, "seed 7 should give both kinds of swap");
        assert_eq!(bank.moves, STARTER_GIFT - legal);
        if g.won() {
            bank.credit(g.moves_left);
            assert_eq!(bank.moves, STARTER_GIFT - legal + g.moves_left);
        }
    }

    #[test]
    fn save_round_trips_with_version_first() {
        let mut s = Save::new();
        s.bank.moves = 37;
        let json = s.to_json();
        assert!(json.trim_start_matches("{\n").trim_start().starts_with("\"version\": 1"), "{json}");
        assert_eq!(Save::from_json(&json), Ok(s));
    }

    #[test]
    fn unknown_version_and_junk_are_rejected() {
        assert!(Save::from_json("{\"version\":2,\"bank\":{\"moves\":5}}").unwrap_err().contains("version 2"));
        assert!(Save::from_json("not json").is_err());
    }
}
