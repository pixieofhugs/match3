//! The tutorial (#297): every teaching moment is a named step, shown once while the switch is on.
//! Step ids: `element:<name>` (ElementIntro, one per "intro:" level; level 1's is `basics:match`), `item:<name>` (ItemUnlock), `charm:<name>` (a charm's first board),
//! `satchel:arm` (the arm line; never marked seen, so it shows on every arm) and #230's `bud`, `bloom`, `green`.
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

/// An ElementIntro card: the level that brings the element in, its step id, name, the rule (what clears it),
/// the goal line under it and Bumbleina's line. The jar's `name` is empty; read `title()`.
pub struct Intro {
    pub level: u32,
    pub id: &'static str,
    pub name: &'static str,
    pub rule: &'static str,
    pub goal: &'static str,
    pub line: &'static str,
}

impl Intro {
    /// The card's title: the jar's is built from the shared resource word, so a rename of "mana" reaches it.
    pub fn title(&self) -> String {
        if self.id != "element:jar" {
            return self.name.to_string();
        }
        let mut w = crate::garden::MANA.chars();
        w.next().map_or(String::new(), |f| f.to_uppercase().chain(w).collect::<String>() + " jar")
    }
}

pub const BLOCKERS: &str = "clear them all to push back the invaders";

/// One per "intro:" level in `levels/` (design/levels.md § Schedule).
pub const INTROS: [Intro; 16] = [
    Intro { level: 1, id: "basics:match", name: "Matching", rule: "Swap two gems side by side to line up 3 of the same.", goal: "collect the gems the goal asks for", line: "Slide one over and line up three. Sparkle time!" },
    Intro { level: 3, id: "element:clearer", name: "Row clearer", rule: "Match 4 in a line to make one. It clears its whole row or column.", goal: "", line: "Four in a row? Whoosh!" },
    Intro { level: 5, id: "element:bomb", name: "Bomb", rule: "Match in an L or a T to make one. It clears everything around it.", goal: "", line: "Ooh, this one goes boom!" },
    Intro { level: 7, id: "element:star", name: "Star", rule: "Match 5 in a line to make one. Swap it with a gem to clear that colour.", goal: "", line: "Five! Make a wish on it." },
    Intro { level: 9, id: "element:combos", name: "Combos", rule: "Swap two power pieces together for one giant blast.", goal: "", line: "Two together? Even bigger!" },
    Intro { level: 11, id: "element:cloud", name: "Gloom cloud", rule: "Make a match right beside it and it puffs away.", goal: BLOCKERS, line: "They hid our sunshine! Let's blow it back." },
    Intro { level: 17, id: "element:frost", name: "Frost", rule: "Clear the gem sitting on it and the frost melts.", goal: BLOCKERS, line: "Brr! Let's warm the garden up." },
    Intro { level: 24, id: "element:thick_cloud", name: "Thick cloud", rule: "Each match beside it blows one layer away.", goal: BLOCKERS, line: "A puffier one! Keep blowing." },
    Intro { level: 25, id: "element:storm_cloud", name: "Storm cloud", rule: "Three layers deep: each match beside it blows one away.", goal: BLOCKERS, line: "A real storm! Keep blowing." },
    Intro { level: 30, id: "element:seeds", name: "Star seed", rule: "Bring it down to the bottom of the board to collect it.", goal: "collect them all to plant later", line: "My seeds! Help them home." },
    Intro { level: 37, id: "element:ribbon", name: "Hex ribbon", rule: "Its gem can't move, but match it where it sits to untie it.", goal: BLOCKERS, line: "Tied up in hexes! Let's untie it." },
    Intro { level: 43, id: "element:deep_frost", name: "Deep frost", rule: "Two layers: clear the gem on it twice to melt it.", goal: BLOCKERS, line: "Extra chilly! Twice as warm, then." },
    Intro { level: 49, id: "element:jar", name: "", rule: "Clear 6 gems of its colour beside it and it bursts.", goal: BLOCKERS, line: "Fill it up with its own colour!" },
    Intro { level: 56, id: "element:stone", name: "Hex stone", rule: "Matches can't touch it. Only a power piece's blast breaks it.", goal: BLOCKERS, line: "Too hard to match. Make a blast!" },
    Intro { level: 64, id: "element:bramble", name: "Hex bramble", rule: "One match beside it clears it. Leave it alone and it spreads.", goal: BLOCKERS, line: "Snip it before it grows!" },
    Intro { level: 73, id: "element:tower", name: "Invader tower", rule: "Each match beside it is one hit. After 8, the invader flees.", goal: BLOCKERS, line: "Their tower! Let's chase them off." },
];

/// The ElementIntro for board level `level` (1-based), if it brings an element in.
pub fn intro(level: u32) -> Option<&'static Intro> {
    INTROS.iter().find(|i| i.level == level)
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
