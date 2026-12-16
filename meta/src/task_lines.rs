//! What Bumbleina says about the session's task (#1305): a start line, an end line and, in about 1 session in 3, one
//! mid-session care line. Only the starters have their own; everything else gets the generic set. Every line is
//! written here, so nothing the player typed (a custom task's name, or a renamed starter's) can ever reach her bubble.
use crate::shelf::Item;

type Set = [&'static str; 3]; // start, end, care

/// By starter id (see `shelf::STARTERS`).
const PRESET: [(u32, Set); 11] = [
    (2, ["time to unfold~ i'll stretch too", "mmm, your shoulders thank you", "roll your neck, nice and slow"]),
    (4, ["off we go, i'll fly beside you", "what a lovely wander", "look up, look far. the sky's there"]),
    (5, ["a tidy spell, one corner at a time", "ooh, so fresh and clear in here", "just one small spot, no rush"]),
    (6, ["fresh and fluffy, here we go~", "everything smells like clouds now", "a stretch between folds?"]),
    (7, ["something yummy's coming, i can tell", "it smells so good in here!", "take a little taste? i trust you"]),
    (8, ["a story! i'll sit right here with you", "what a good chapter", "rest your eyes a moment, then back in"]),
    (9, ["let's make something sweet~", "look what your hands made!", "shake out your fingers, they're working hard"]),
    (10, ["one thing at a time, i'm with you", "you did it, i'm proud of you", "water? shoulders? small kindnesses count"]),
    (11, ["let's sit still together~", "mmm, so quiet and soft now", "let your shoulders drop, i'm here"]),
    (12, ["ooh, learning! i'll keep you company", "look how much you took in", "a tiny stretch, then back to it"]),
    (13, ["a friend's voice, how lovely~", "your heart's a little fuller now", "take your time, i'm cheering quietly"]),
];
const GENERIC: Set = ["i'm right here with you", "you did it, i'm proud of you", "how's your body? a little sip, a little stretch"];

/// Her lines for this task: the starter's own while it keeps its name (a renamed one is her own task), else the generic set.
fn set(item: &Item) -> &'static Set {
    PRESET.iter().find(|p| p.0 == item.id && crate::shelf::is_starter_named(item)).map_or(&GENERIC, |p| &p.1)
}

/// Every line she can say, for the tests that fit them to the cloud.
pub fn all() -> impl Iterator<Item = &'static str> {
    PRESET.iter().map(|p| &p.1).chain([&GENERIC]).flatten().copied()
}

/// Her end line for FocusDone (#1324), where she comes back to; custom tasks get the generic one.
pub fn end(item: &Item) -> &'static str {
    set(item)[1]
}

/// The seconds each line stays up.
const START_SECS: u64 = 20;
const END_SECS: u64 = 45;
const CARE_SECS: u64 = 40;

/// What she says now about the task, if it's the moment for it. `start` seeds it, so a session's lines never change
/// between frames: the care line shows in every third session (by `start`), halfway through.
pub fn say(item: &Item, start: u64, focus_secs: u64, active_secs: u64) -> Option<&'static str> {
    let s = set(item);
    let half = focus_secs / 2;
    if active_secs < START_SECS {
        Some(s[0])
    } else if active_secs >= focus_secs.saturating_sub(END_SECS) {
        Some(s[1])
    } else if (start / 60).is_multiple_of(3) && (half..half + CARE_SECS).contains(&active_secs) {
        Some(s[2])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shelf::Shelf;

    #[test]
    fn each_starter_has_its_own_start_end_and_care_lines() {
        let shelf = Shelf::default();
        let mut seen = std::collections::HashSet::new();
        for it in shelf.items.iter().filter(|i| i.starter) {
            let s = set(it);
            assert!(s.iter().all(|l| !l.is_empty()), "{}", it.name);
            assert!(seen.insert(s[0]) && s[0] != GENERIC[0], "{} has no start line of its own", it.name);
            assert_eq!(say(it, 0, 1500, 0), Some(s[0]));
            assert_eq!(say(it, 0, 1500, 1499), Some(s[1]));
            assert_eq!(say(it, 0, 1500, 750), Some(s[2]), "start 0 is a care session");
            assert_eq!(say(it, 60, 1500, 750), None, "start 60 is not");
        }
        assert_eq!(seen.len(), 11);
    }

    #[test]
    fn a_third_of_sessions_get_the_care_line() {
        let it = &Shelf::default().items[0];
        let n = (0..30).filter(|m| say(it, m * 60, 1500, 760).is_some()).count();
        assert_eq!(n, 10);
    }

    #[test]
    fn she_never_says_what_the_player_typed() {
        let mut shelf = Shelf::default();
        assert!(shelf.add("SECRET", crate::body_charm::Glyph::Initial, 0, false));
        let custom = shelf.items.last().unwrap().clone();
        let id = shelf.items[0].id;
        assert!(shelf.rename(id, "SECRET2"));
        let renamed = shelf.items[0].clone();
        for it in [custom, renamed] {
            assert_eq!(set(&it), &GENERIC, "a renamed starter is her own task, so generic lines");
            assert!(!end(&it).contains("SECRET"));
            for t in [0, 5, 100, 750, 770, 1480] {
                for start in [0, 60, 120] {
                    if let Some(l) = say(&it, start, 1500, t) {
                        assert!(!l.contains("SECRET"), "{l}");
                    }
                }
            }
            assert!(set(&it).iter().all(|l| !l.contains("SECRET")));
        }
        assert_eq!(set(&shelf.items.last().unwrap().clone()), &GENERIC, "a custom task gets the generic set");
    }
}
