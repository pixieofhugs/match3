//! Headless screen flow: input events in, next screen plus effects out. No macroquad, no drawing.
//! Routes follow the "Screens and routing" table in `design/ui/README.md`.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    /// The hub (the garden). The start screen.
    Main,
    /// Popup over the board before a level: goals, level moves, bank.
    LevelStart,
    /// The match-3 board (the spec's "Board").
    Play,
    /// Popup over the board: resume, restart or leave.
    Pause,
    Win,
    OutOfMoves,
    Settings,
    Edit,
    /// Desktop preview of the Bumbleina rig.
    Rig,
    /// Play-log numbers for tuning (S key, three-finger tap, or Settings). Back returns to where it opened.
    Stats { from_settings: bool },
    /// Play, paused because the move bank is empty. Never a loss; the board waits.
    BankEmpty,
    /// Pick a focus session length.
    FocusSetup,
    /// The distraction-app block-list, from FocusSetup or Settings; back returns there.
    Apps { from_settings: bool },
    /// The spell circle while a session runs.
    FocusRun,
    /// Session totals, the bonus roll and what bloomed.
    FocusDone,
    /// Plant a seed in an empty pot: seed, then mana colour.
    PotSheet,
    /// A bud's bloom reveal.
    Bloom,
    /// Bottom sheet over Bumbleina: food and energy.
    Feed,
    Herbarium,
    /// Today's question and earlier answers.
    Journal,
    /// Shown once after 3+ days away.
    Reunion,
    /// Name, pronouns, title, hair and outfit: on first run, or `editing` from Settings.
    Create { editing: bool },
    /// The 60-move starter gift.
    StarterGift,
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
    /// The board settled with every goal met.
    LevelWon,
    /// The board settled with the level's moves spent.
    LevelLost,
    /// Main's Play compact.
    OpenLevel,
    /// LevelStart's Play button.
    StartLevel,
    /// The HUD pause button.
    OpenPause,
    Resume,
    Restart,
    /// "Back to garden".
    Garden,
    NextLevel,
    TryAgain,
    OpenSettings,
    OpenStats,
    /// FocusSetup's "distraction apps" link, or that Settings row.
    OpenApps,
    /// Main's focus wand, BankEmpty's "Focus together", FocusDone's "Focus again".
    OpenFocus,
    /// An empty pot on Main, or Win's "Plant your seed".
    OpenPot,
    OpenFeed,
    OpenHerbarium,
    OpenJournal,
    /// Settings' "Name, pronouns, title".
    OpenCreate,
    /// FocusSetup's Begin.
    Begin,
    /// FocusRun's End early, or its focus time running out.
    EndEarly,
    /// FocusDone's See (the buds that bloomed).
    OpenBloom,
    /// Create's Meet button, once the save has her; `gift` when it also paid the starter gift.
    Meet { gift: bool },
    /// A close or back button.
    Back,
}

#[derive(PartialEq, Debug)]
pub enum Effect {
    /// Restart the current level with a fresh board.
    NewPlay,
    /// Move to the next level with a fresh board.
    NewLevel,
}

/// Where the game opens: Create until she has been made, then the focus session's circle mid-focus,
/// its totals on the break or while its seal is unbroken, or the garden. Create is checked first; a session can't start without her.
pub fn first(created: bool, focus: Option<coven_meta::focus::Phase>, roll_due: bool) -> Screen {
    use coven_meta::focus::Phase;
    match (created, focus) {
        (false, _) => Screen::Create { editing: false },
        (true, Some(Phase::Focusing)) => Screen::FocusRun,
        (true, Some(Phase::OnBreak)) => Screen::FocusDone,
        (true, _) if roll_due => Screen::FocusDone,
        (true, _) => Screen::Main,
    }
}

/// Edit and Rig exist only on desktop; on mobile those events do nothing.
/// Leaving the board for the garden keeps it; only Restart, Try again, Next level and the editor deal a new one.
pub fn next(screen: Screen, event: Event, desktop: bool) -> (Screen, Vec<Effect>) {
    use {Effect::*, Event::*, Screen::*};
    match (screen, event, desktop) {
        (Edit, ToggleEdit | EditorDone, true) => (Play, vec![NewPlay]),
        (Main | Play | Rig, ToggleEdit, true) => (Edit, vec![]),
        (Main | Play, ToggleRig, true) => (Rig, vec![]),
        (Rig, ToggleRig, true) => (Main, vec![]),
        (Play, ToggleStats, _) => (Stats { from_settings: false }, vec![]),
        (Settings, OpenStats, _) => (Stats { from_settings: true }, vec![]),
        (Stats { from_settings }, ToggleStats | Back, _) => (if from_settings { Settings } else { Play }, vec![]),
        (Play, BankRanOut, _) => (BankEmpty, vec![]),
        (BankEmpty, BankRefilled, _) => (Play, vec![]),
        (BankEmpty | Pause, Garden, _) => (Main, vec![]),
        (Main | FocusDone | StarterGift, OpenLevel, _) => (LevelStart, vec![]),
        (Main | BankEmpty | FocusDone, OpenFocus, _) => (FocusSetup, vec![]),
        (Main, OpenPot, _) => (PotSheet, vec![]),
        // the won board is done with, so planting moves on to the next level
        (Win, OpenPot, _) => (PotSheet, vec![Effect::NewLevel]),
        (Main, OpenFeed, _) => (Feed, vec![]),
        (Main, OpenHerbarium, _) => (Herbarium, vec![]),
        (Main, OpenJournal, _) => (Journal, vec![]),
        (FocusSetup, OpenApps, _) => (Apps { from_settings: false }, vec![]),
        (Settings, OpenApps, _) => (Apps { from_settings: true }, vec![]),
        (Apps { from_settings }, Back, _) => (if from_settings { Settings } else { FocusSetup }, vec![]),
        (FocusSetup, Begin, _) => (FocusRun, vec![]),
        (FocusRun, EndEarly, _) => (FocusDone, vec![]),
        (FocusDone, OpenBloom, _) => (Bloom, vec![]),
        (Settings, OpenCreate, _) => (Create { editing: true }, vec![]),
        (Create { editing: true }, Meet { .. } | Back, _) => (Settings, vec![]),
        (Create { editing: false }, Meet { gift: true }, _) => (StarterGift, vec![]),
        // a save from before Create existed was already gifted
        (Create { editing: false }, Meet { gift: false }, _) => (Main, vec![]),
        (FocusSetup | FocusRun | FocusDone | PotSheet | Bloom | Feed | Herbarium | Journal | Reunion, Back | Garden, _) => (Main, vec![]),
        (Main, OpenSettings, _) => (Settings, vec![]),
        (Settings | LevelStart, Back, _) => (Main, vec![]),
        (LevelStart, StartLevel, _) => (Play, vec![]),
        (Play, OpenPause, _) => (Pause, vec![]),
        (Pause, Resume, _) => (Play, vec![]),
        (Pause, Restart, _) | (OutOfMoves, TryAgain, _) => (LevelStart, vec![NewPlay]),
        (Play, LevelWon, _) => (Win, vec![]),
        (Play, LevelLost, _) => (OutOfMoves, vec![]),
        (Win, NextLevel, _) => (LevelStart, vec![Effect::NewLevel]),
        // the lost board is done with, so the next visit starts fresh
        (OutOfMoves, Garden, _) => (Main, vec![NewPlay]),
        _ => (screen, vec![]),
    }
}

/// `next` while a focus session may be running: during focus the match-3 is locked, so Play
/// (Main's compact, FocusDone, StarterGift) stays put and the focus wand goes back to the running session.
/// While a finished session's seal is unbroken (`roll_due`), the wand goes to FocusDone so it can be tapped.
pub fn route(screen: Screen, event: Event, desktop: bool, play_locked: bool, roll_due: bool) -> (Screen, Vec<Effect>) {
    match (screen, event, play_locked) {
        (_, Event::OpenLevel, true) => (screen, vec![]),
        (Screen::Main, Event::OpenFocus, true) => (Screen::FocusRun, vec![]),
        (Screen::Main, Event::OpenFocus, false) if roll_due => (Screen::FocusDone, vec![]),
        _ => next(screen, event, desktop),
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect::*, Event::*, Screen::*, *};

    #[test]
    fn e_toggles_editor_and_restarts_play_on_exit() {
        assert_eq!(next(Play, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Main, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleEdit, true), (Play, vec![NewPlay]));
        assert_eq!(next(Edit, EditorDone, true), (Play, vec![NewPlay]));
    }

    #[test]
    fn b_toggles_rig_preview_back_to_main() {
        assert_eq!(next(Play, ToggleRig, true), (Rig, vec![]));
        assert_eq!(next(Main, ToggleRig, true), (Rig, vec![]));
        assert_eq!(next(Rig, ToggleRig, true), (Main, vec![]));
        assert_eq!(next(Rig, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleRig, true), (Edit, vec![]));
    }

    #[test]
    fn stats_toggle_from_play_on_any_device() {
        for desktop in [true, false] {
            assert_eq!(next(Play, ToggleStats, desktop), (Stats { from_settings: false }, vec![]));
            assert_eq!(next(Stats { from_settings: false }, ToggleStats, desktop), (Play, vec![]));
            assert_eq!(next(Stats { from_settings: false }, Back, desktop), (Play, vec![]));
        }
        assert_eq!(next(Edit, ToggleStats, true), (Edit, vec![]));
    }

    #[test]
    fn settings_opens_from_main_and_stats_returns_to_it() {
        assert_eq!(next(Main, OpenSettings, false), (Settings, vec![]));
        assert_eq!(next(Settings, OpenStats, false), (Stats { from_settings: true }, vec![]));
        assert_eq!(next(Stats { from_settings: true }, Back, false), (Settings, vec![]));
        assert_eq!(next(Stats { from_settings: true }, ToggleStats, false), (Settings, vec![]));
        assert_eq!(next(Settings, Back, false), (Main, vec![]));
    }

    #[test]
    fn play_loop_main_level_start_board_and_back() {
        assert_eq!(next(Main, OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(LevelStart, Back, false), (Main, vec![]));
        // the board on hand is played (kept from a pause or bank-empty visit to the garden)
        assert_eq!(next(LevelStart, StartLevel, false), (Play, vec![]));
    }

    #[test]
    fn pause_resumes_restarts_or_goes_to_garden_keeping_the_board() {
        assert_eq!(next(Play, OpenPause, false), (Pause, vec![]));
        assert_eq!(next(Pause, Resume, false), (Play, vec![]));
        assert_eq!(next(Pause, Restart, false), (LevelStart, vec![NewPlay]));
        assert_eq!(next(Pause, Garden, false), (Main, vec![]));
        // the pause button only works on the board itself
        assert_eq!(next(LevelStart, OpenPause, false), (LevelStart, vec![]));
    }

    #[test]
    fn level_end_routes_to_win_or_out_of_moves() {
        assert_eq!(next(Play, LevelWon, false), (Win, vec![]));
        assert_eq!(next(Win, NextLevel, false), (LevelStart, vec![Effect::NewLevel]));
        assert_eq!(next(Play, LevelLost, false), (OutOfMoves, vec![]));
        assert_eq!(next(OutOfMoves, TryAgain, false), (LevelStart, vec![NewPlay]));
        assert_eq!(next(OutOfMoves, Garden, false), (Main, vec![NewPlay]));
        // a paused board can't end
        assert_eq!(next(Pause, LevelWon, false), (Pause, vec![]));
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
        // back to garden keeps the board too
        assert_eq!(next(BankEmpty, Garden, false), (Main, vec![]));
    }

    #[test]
    fn main_opens_every_home_and_care_screen_and_each_goes_back() {
        for (ev, to) in [(OpenFocus, FocusSetup), (OpenPot, PotSheet), (OpenFeed, Feed), (OpenHerbarium, Herbarium), (OpenJournal, Journal)] {
            assert_eq!(next(Main, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (Main, vec![]));
        }
        assert_eq!(next(Bloom, Back, false), (Main, vec![]));
        assert_eq!(next(Reunion, Garden, false), (Main, vec![]));
    }

    #[test]
    fn focus_loop_setup_run_done_and_out() {
        assert_eq!(next(FocusSetup, Begin, false), (FocusRun, vec![]));
        assert_eq!(next(FocusSetup, OpenApps, false), (Apps { from_settings: false }, vec![]));
        assert_eq!(next(Apps { from_settings: false }, Back, false), (FocusSetup, vec![]));
        assert_eq!(next(Settings, OpenApps, false), (Apps { from_settings: true }, vec![]));
        assert_eq!(next(Apps { from_settings: true }, Back, false), (Settings, vec![]));
        assert_eq!(next(FocusRun, EndEarly, false), (FocusDone, vec![]));
        // peek at the garden
        assert_eq!(next(FocusRun, Back, false), (Main, vec![]));
        assert_eq!(next(FocusDone, OpenBloom, false), (Bloom, vec![]));
        assert_eq!(next(FocusDone, OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(FocusDone, Garden, false), (Main, vec![]));
        assert_eq!(next(FocusDone, OpenFocus, false), (FocusSetup, vec![]));
    }

    #[test]
    fn bank_empty_goes_to_focus_keeping_the_board() {
        assert_eq!(next(BankEmpty, OpenFocus, false), (FocusSetup, vec![]));
    }

    #[test]
    fn win_plants_a_seed_and_moves_on_a_level() {
        assert_eq!(next(Win, OpenPot, false), (PotSheet, vec![Effect::NewLevel]));
    }

    #[test]
    fn first_launch_creates_and_later_launches_open_the_garden() {
        assert_eq!(first(false, None, false), Create { editing: false });
        assert_eq!(first(true, None, false), Main);
    }

    #[test]
    fn launch_reopens_a_running_session_but_create_comes_first() {
        use coven_meta::focus::Phase::*;
        assert_eq!(first(true, Some(Focusing), false), FocusRun);
        assert_eq!(first(true, Some(OnBreak), false), FocusDone);
        assert_eq!(first(true, Some(Done), false), Main);
        // a save with a session but no Bumbleina (shouldn't exist) still makes her first
        assert_eq!(first(false, Some(Focusing), false), Create { editing: false });
    }

    #[test]
    fn an_unbroken_seal_is_reachable_from_launch_and_the_wand() {
        use coven_meta::focus::Phase::*;
        assert_eq!(first(true, Some(Done), true), FocusDone);
        assert_eq!(first(true, None, true), FocusDone);
        assert_eq!(first(true, Some(Focusing), true), FocusRun);
        assert_eq!(first(false, Some(Done), true), Create { editing: false });
        assert_eq!(route(Main, OpenFocus, false, false, true), (FocusDone, vec![]));
        // FocusDone's "Focus again" still opens setup; Begin pays the seal in meta
        assert_eq!(route(FocusDone, OpenFocus, false, false, true), (FocusSetup, vec![]));
    }

    #[test]
    fn first_run_create_gift_then_level() {
        let create = first(false, None, false);
        assert_eq!(next(create, Meet { gift: true }, false), (StarterGift, vec![]));
        assert_eq!(next(StarterGift, OpenLevel, false), (LevelStart, vec![]));
        // creation has no way out but forward
        assert_eq!(next(create, Back, false), (create, vec![]));
        // an old save meets her without a second gift
        assert_eq!(next(create, Meet { gift: false }, false), (Main, vec![]));
    }

    #[test]
    fn settings_edits_her_and_returns_without_a_gift() {
        assert_eq!(next(Settings, OpenCreate, false), (Create { editing: true }, vec![]));
        assert_eq!(next(Create { editing: true }, Meet { gift: false }, false), (Settings, vec![]));
        assert_eq!(next(Create { editing: true }, Back, false), (Settings, vec![]));
    }

    #[test]
    fn edit_and_rig_are_unreachable_off_desktop() {
        for s in [Main, Play] {
            for e in [ToggleEdit, ToggleRig, EditorDone] {
                assert_eq!(next(s, e, false), (s, vec![]));
            }
        }
    }

    #[test]
    fn play_is_locked_while_focusing_and_opens_on_the_break() {
        use coven_meta::focus::{Session, DEFAULT_PRESET};
        let t0 = 1_000_000;
        let s = Session::start(t0, DEFAULT_PRESET);
        let focusing = s.play_locked(t0 + 60);
        assert_eq!(route(Main, OpenLevel, false, focusing, false), (Main, vec![]));
        assert_eq!(route(StarterGift, OpenLevel, false, focusing, false), (StarterGift, vec![]));
        // the wand goes back to the running session; garden, herbarium and journal stay open
        assert_eq!(route(Main, OpenFocus, false, focusing, false), (FocusRun, vec![]));
        for (ev, to) in [(OpenPot, PotSheet), (OpenHerbarium, Herbarium), (OpenJournal, Journal)] {
            assert_eq!(route(Main, ev, false, focusing, false), (to, vec![]));
        }
        assert_eq!(route(FocusRun, Back, false, focusing, false), (Main, vec![]));
        // the break opens Play, from FocusDone and from Main
        let on_break = s.play_locked(t0 + 25 * 60);
        assert_eq!(route(FocusDone, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenFocus, false, on_break, false), (FocusSetup, vec![]));
    }
}
