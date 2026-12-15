//! The tutorial (#297): every teaching moment is a named step, shown once while the switch is on.
//! Step ids: `element:<name>` (ElementIntro, one per "intro:" level; level 1's is `basics:match`), `item:<name>` (ItemUnlock), `charm:<name>` (a charm's first board),
//! `focus:<name>` (FocusDone: `seal` the guide hand on the uncast seal, `break` the first-break cue and hand, `buzz` the face-down buzz line), `satchel:arm` (the arm line; never marked seen, so it shows on every arm) and #230's `bud`, `bloom`, `green`.
use crate::Save;

/// Whether step `id` should show: the tutorial is on and the step hasn't been seen.
pub fn due(save: &Save, id: &str) -> bool {
    save.tutorial && !save.hints.iter().any(|h| h == id)
}

/// Marks step `id` seen, so it never shows again until the tutorial is switched back on.
pub fn seen(save: &mut Save, id: &str) {
    if !save.hints.iter().any(|h| h == id) {
        save.hints.push(id.to_string());
    }
}

/// The Settings switch. Turning it back on forgets every seen step, so they all show again.
pub fn set(save: &mut Save, on: bool) {
    if on && !save.tutorial {
        save.hints.clear();
    }
    save.tutorial = on;
}

/// The ItemUnlock step for satchel item `k`, e.g. `item:moon_pin`.
pub fn item(k: usize) -> String {
    format!("item:{}", crate::satchel::NAMES[k].replace(' ', "_"))
}

/// The first board a pre-level charm `k` lands on, placed and pointed at (#428), e.g. `charm:comet_charm`.
pub fn charm(k: usize) -> String {
    format!("charm:{}", crate::satchel::NAMES[k].replace(' ', "_"))
}

/// An ElementIntro: the level that brings the element in, its step id, name (its name tag), the rule (what clears
/// it: the long-press card's, #619), and Bumbleina's one line, only where the rule can't be seen (#192).
/// The jar's `name` is empty; read `title()`.
pub struct Intro {
    pub level: u32,
    pub id: &'static str,
    pub name: &'static str,
    pub rule: &'static str,
    pub line: Option<&'static str>,
}

impl Intro {
    /// A blocker lesson: one cleared blocker is the swap it points at.
    pub fn blocker(&self) -> bool {
        self.level >= 11 && self.id != "element:seeds"
    }
    /// The card's title: the jar's is built from the shared resource word, so a rename of "mana" reaches it.
    pub fn title(&self) -> String {
        if self.id != "element:jar" {
            return self.name.to_string();
        }
        let mut w = crate::garden::MANA.chars();
        w.next().map_or(String::new(), |f| f.to_uppercase().chain(w).collect::<String>() + " jar")
    }
}

/// One per "intro:" level in `levels/` (design/levels.md § Schedule).
pub const INTROS: [Intro; 15] = [
    Intro { level: 1, id: "basics:match", name: "Matching", rule: "Swap two gems side by side to line up 3 of the same.", line: None },
    Intro { level: 3, id: "element:clearer", name: "Row clearer", rule: "Match 4 in a line to make one. It clears its whole row or column.", line: None },
    Intro { level: 5, id: "element:bomb", name: "Bomb", rule: "Match in an L or a T to make one. It clears everything around it.", line: None },
    Intro { level: 7, id: "element:star", name: "Star", rule: "Match 5 in a line to make one. Swap it with a gem to clear that colour.", line: None },
    Intro { level: 9, id: "element:combos", name: "Combos", rule: "Swap two power pieces together for one giant blast.", line: None },
    Intro { level: 11, id: "element:cloud", name: "Gloom cloud", rule: "Make a match right beside it and it puffs away.", line: None },
    Intro { level: 17, id: "element:frost", name: "Frost", rule: "Clear the gem sitting on it and the frost melts.", line: None },
    Intro { level: 24, id: "element:thick_cloud", name: "Thick cloud", rule: "Each match beside it blows one layer away.", line: None },
    Intro { level: 25, id: "element:storm_cloud", name: "Storm cloud", rule: "Three layers deep: each match beside it blows one away.", line: None },
    Intro { level: 30, id: "element:seeds", name: "Star seed", rule: "Bring it down to the bottom of the board to collect it.", line: Some("bring it down to the ground!") },
    Intro { level: 37, id: "element:ribbon", name: "Hex chain", rule: "Its gem can't move, but match it where it sits to break it free.", line: None },
    Intro { level: 43, id: "element:deep_frost", name: "Deep frost", rule: "Two layers: clear the gem on it twice to melt it.", line: None },
    Intro { level: 49, id: "element:jar", name: "", rule: "Clear 6 gems of its colour beside it and it bursts.", line: Some("6 of its colour and it pops") },
    Intro { level: 56, id: "element:stone", name: "Hex stone", rule: "Matches can't touch it. Only a power piece's blast breaks it.", line: Some("only a blast can crack it") },
    Intro { level: 64, id: "element:bramble", name: "Hex bramble", rule: "One match beside it clears it. Leave it alone and it spreads.", line: Some("it spreads if we leave it!") },
];

/// Intros for part 2 (101+, the robo-wizards): the invader tower left part 1 in #863. No level file carries it yet.
pub const PART2_INTROS: [Intro; 1] = [
    Intro { level: 101, id: "element:tower", name: "Invader tower", rule: "Each match beside it is one hit. After 8, the invader flees.", line: Some("8 hits and it flees!") },
];

/// The ElementIntro for board level `level` (1-based), if it brings an element in.
pub fn intro(level: u32) -> Option<&'static Intro> {
    INTROS.iter().chain(&PART2_INTROS).find(|i| i.level == level)
}

/// An intro by its id, part 1 or 2 (the long-press card).
pub fn by_id(id: &str) -> Option<&'static Intro> {
    INTROS.iter().chain(&PART2_INTROS).find(|i| i.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jars_title_is_built_not_named() {
        assert_eq!(INTROS.iter().find(|i| i.id == "element:jar").unwrap().title(), "Mana jar");
    }

    #[test]
    fn due_follows_the_switch_and_what_was_seen() {
        let mut s = Save::new();
        assert!(s.tutorial && due(&s, "element:frost"));
        seen(&mut s, "element:frost");
        assert!(!due(&s, "element:frost") && due(&s, "bud"));
        // seen steps survive a restart
        let back = Save::from_json(&s.to_json()).unwrap();
        assert!(!due(&back, "element:frost"));
        // off: nothing is due
        set(&mut s, false);
        assert!(!due(&s, "bud") && !due(&s, "element:frost"));
        // back on: every step shows again
        set(&mut s, true);
        assert!(due(&s, "element:frost") && due(&s, "bud"));
        // a file from before the switch and hints has the tutorial on and nothing seen
        let mut v: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        v.as_object_mut().unwrap().remove("hints");
        v.as_object_mut().unwrap().remove("tutorial");
        assert!(due(&Save::from_json(&v.to_string()).unwrap(), "bud"));
    }

    #[test]
    fn level_one_teaches_the_swap_once() {
        let mut s = Save::new();
        assert!(intro(1).is_some_and(|i| i.id == "basics:match" && due(&s, i.id)));
        seen(&mut s, "basics:match");
        assert!(!due(&s, "basics:match"));
    }

    #[test]
    fn every_intro_level_has_a_card() {
        let dir = format!("{}/../levels", env!("CARGO_MANIFEST_DIR"));
        let mut levels: Vec<u32> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .filter_map(|t| t.lines().next()?.strip_prefix("// ")?.split_once(": intro:").and_then(|(n, _)| n.parse().ok()))
            .collect();
        levels.sort();
        assert_eq!(levels, INTROS.iter().map(|i| i.level).collect::<Vec<_>>());
        assert_eq!(item(1), "item:moon_pin");
    }
}
