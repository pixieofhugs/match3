//! Headless screen flow: input events in, next screen plus effects out. No macroquad, no drawing.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Play,
    Edit,
    /// Desktop preview of the Bumbleina rig.
    Rig,
    /// Play-log numbers for tuning (S key, three-finger tap).
    Stats,
    /// Play, paused because the move bank is empty. Never a loss; the board waits.
    BankEmpty,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// E key.
    ToggleEdit,
    /// B key.
    ToggleRig,
    /// The editor asked to leave.
    EditorDone,
    /// S key or a three-finger tap.
    ToggleStats,
    /// A swap was about to be drawn from an empty bank.
    BankRanOut,
    /// The bank has moves again.
    BankRefilled,
}

#[derive(PartialEq, Debug)]
pub enum Effect {
    /// Restart the current level.
    NewPlay,
}

/// Edit and Rig exist only on desktop; on mobile those events do nothing.
pub fn next(screen: Screen, event: Event, desktop: bool) -> (Screen, Vec<Effect>) {
    use {Effect::*, Event::*, Screen::*};
    match (screen, event, desktop) {
        (Edit, ToggleEdit | EditorDone, true) => (Play, vec![NewPlay]),
        (Play | Rig, ToggleEdit, true) => (Edit, vec![]),
        (Play, ToggleRig, true) => (Rig, vec![]),
        (Rig, ToggleRig, true) => (Play, vec![]),
        (Play, ToggleStats, _) => (Stats, vec![]),
        (Stats, ToggleStats, _) => (Play, vec![]),
        (Play, BankRanOut, _) => (BankEmpty, vec![]),
        (BankEmpty, BankRefilled, _) => (Play, vec![]),
        _ => (screen, vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect::*, Event::*, Screen::*, *};

    #[test]
    fn e_toggles_editor_and_restarts_play_on_exit() {
        assert_eq!(next(Play, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleEdit, true), (Play, vec![NewPlay]));
        assert_eq!(next(Edit, EditorDone, true), (Play, vec![NewPlay]));
    }

    #[test]
    fn b_toggles_rig_preview() {
        assert_eq!(next(Play, ToggleRig, true), (Rig, vec![]));
        assert_eq!(next(Rig, ToggleRig, true), (Play, vec![]));
        assert_eq!(next(Rig, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleRig, true), (Edit, vec![]));
    }

    #[test]
    fn stats_toggle_from_play_on_any_device() {
        for desktop in [true, false] {
            assert_eq!(next(Play, ToggleStats, desktop), (Stats, vec![]));
            assert_eq!(next(Stats, ToggleStats, desktop), (Play, vec![]));
        }
        assert_eq!(next(Edit, ToggleStats, true), (Edit, vec![]));
    }

    #[test]
    fn empty_bank_pauses_play_and_refilling_resumes_it() {
        assert_eq!(next(Play, BankRanOut, false), (BankEmpty, vec![]));
        // paused: the editor and rig keys do nothing, and a stray event doesn't leave the pause
        assert_eq!(next(BankEmpty, ToggleEdit, true), (BankEmpty, vec![]));
        assert_eq!(next(BankEmpty, ToggleStats, true), (BankEmpty, vec![]));
        assert_eq!(next(BankEmpty, BankRanOut, true), (BankEmpty, vec![]));
        // resuming keeps the same board: no NewPlay effect
        assert_eq!(next(BankEmpty, BankRefilled, true), (Play, vec![]));
        assert_eq!(next(Play, BankRefilled, true), (Play, vec![]));
    }

    #[test]
    fn edit_and_rig_are_unreachable_off_desktop() {
        for e in [ToggleEdit, ToggleRig, EditorDone] {
            assert_eq!(next(Play, e, false), (Play, vec![]));
        }
    }
}
