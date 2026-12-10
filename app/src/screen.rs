//! Headless screen flow: input events in, next screen plus effects out. No macroquad, no drawing.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Play,
    Edit,
    /// Desktop preview of the Bumbleina rig.
    Rig,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// E key.
    ToggleEdit,
    /// B key.
    ToggleRig,
    /// The editor asked to leave.
    EditorDone,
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
    fn edit_and_rig_are_unreachable_off_desktop() {
        for e in [ToggleEdit, ToggleRig, EditorDone] {
            assert_eq!(next(Play, e, false), (Play, vec![]));
        }
    }
}
