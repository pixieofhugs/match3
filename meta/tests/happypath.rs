//! #1633's happy path: a fresh ladder save pressing only the big button for 30 days, 3 spells a day (the walker's loop).
#![allow(dead_code)]
#[path = "../examples/happypath_bugbot.rs"]
mod walker;

use coven_meta::{next::CHORE_LIMIT, wake};

#[test]
fn pressing_only_the_big_button_meets_every_place_and_sets_pots() {
    let r = walker::walk(3, 15, 30);
    let save = r.save.as_ref().unwrap();
    assert!(r.see_gaps.iter().all(|g| g.1 <= 2), "every wake is seen within 2 spells: {:?}", r.see_gaps);
    assert!(r.cooked > 0, "pots get set");
    for w in [wake::Wake::Table, wake::Wake::Study, wake::Wake::Records, wake::Wake::Wardrobe] {
        assert!(wake::woken(save, w), "{w:?} woke");
    }
    assert!(wake::unmet(save).next().is_none(), "every woken place was met");
    assert!(r.max_chores <= CHORE_LIMIT, "{} chores in a row", r.max_chores);
    let (play, total) = (r.steps.get("Play").copied().unwrap_or(0), r.steps.values().sum::<u32>());
    // Molly 2026-12-17: 45% while Cook-before-Feed costs a press per dish; win it back in #1698
    assert!(play * 100 >= total * 45, "Play is at least 45% of presses: {play} of {total}");
}
