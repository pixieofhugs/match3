//! Headless screen flow: input events in, next screen plus effects out. No macroquad, no drawing.
//! Routes follow the "Screens and routing" table in `design/ui/README.md`.

use crate::ui::motion::{busy, shown, Motion, Shown};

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
    /// "your charms" (#301): the body charm garland's editor, from Settings.
    BodyCharms,
    /// "her magic" (#1306): her week of charms and tasks, from Main's Charms locket.
    Charms,
    Edit,
    /// Play-log numbers for tuning (S key, three-finger tap, or Settings). Back returns to where it opened.
    Stats { from_settings: bool },
    /// Desktop preview of the board elements and satchel items (A key).
    Gallery,
    /// Play, paused because the move bank is empty. Never a loss; the board waits.
    BankEmpty,
    /// The save file exists but this build can't read it; opens first, before onboarding (#1005).
    SaveUnreadable,
    /// Pick a focus session length.
    FocusSetup,
    /// The distraction-app block-list, from FocusSetup or Settings; back returns there.
    Apps { from_settings: bool },
    /// The spell circle while a session runs.
    FocusRun,
    /// Session totals, the bonus roll and what bloomed.
    FocusDone,
    /// Plant a seed in an empty pot: seed, then mana colour.
    /// Bottom sheet over Bumbleina: food and energy.
    Feed,
    Herbarium,
    /// Every garden activity in one place: the plots, the seed tin, watering, harvesting (#408).
    GardenPlace,
    /// The Barn's animals, lanterns and baskets (#438).
    BarnPlace,
    /// The Caves' crystals and mushrooms, and a crystal's magic (#439).
    CavesPlace,
    /// The Kitchen's burners, setting a pot and the recipe book (#434).
    KitchenPlace,
    /// The homestead and its rooms (#1387).
    Isle,
    /// The Isle's attic study: sky starts a blueprint, focus minutes draw it (#577).
    Research,
    /// The Isle's wardrobe: change her outfit (#851).
    Wardrobe,
    /// The Isle's moth tailor: a traveling cart that sells outfits and records for starshine (#913).
    MothCart,
    /// The Isle's record player: each place's stack of records (#852).
    Records,
    /// Today's question and earlier answers.
    Journal,
    /// Shown once after 3+ days away.
    Reunion,
    /// Name and title, outfit and handwriting, from Settings.
    Create,
    /// First launch's story (#603), one beat at a time, while the save has no Bumbleina.
    Onboard(Beat),
    /// The break ran out: Bumbleina asks whether to focus again (#106). An end-of-level card (see `card`).
    BreakOver,
    /// She won the last level: the climb is done, once (#1039). An end-of-level card (see `card`).
    Home,
}

/// First launch's beats, in order (#603): a star falls, hatches a starling, who is named, says who they are, and
/// breathes a first spell that pays the starter gift.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Beat {
    Sky,
    Fall,
    Hatch,
    Name,
    Who,
    Breathe,
    Cast,
    Loop,
}

impl Beat {
    pub const ALL: [Beat; 8] = [Beat::Sky, Beat::Fall, Beat::Hatch, Beat::Name, Beat::Who, Beat::Breathe, Beat::Cast, Beat::Loop];
    /// The beat after this one; Loop is the last.
    pub fn next(self) -> Beat {
        Beat::ALL[(self as usize + 1).min(Beat::ALL.len() - 1)]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// E key.
    ToggleEdit,
    /// The editor asked to leave.
    EditorDone,
    /// S key or a three-finger tap.
    ToggleStats,
    /// A key.
    ToggleGallery,
    /// A swap was about to be drawn from an empty bank.
    BankRanOut,
    /// The bank has moves again.
    BankRefilled,
    /// The board settled with every goal met.
    LevelWon,
    /// The board settled with the level's moves spent.
    LevelLost,
    /// Main's Play locket.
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
    /// Settings' "your charms" row (#301).
    OpenBodyCharms,
    /// Main's Charms locket (#1306).
    OpenCharms,
    /// FocusSetup's ward, or the Settings "Distraction apps" row.
    OpenApps,
    /// Main's Focus locket, BankEmpty's focus plates, the stop nudge's focus plate, FocusDone's "Focus again".
    OpenFocus,
    /// The running spell's pill on any other screen (#1477): back to the circle.
    ResumeFocus,
    /// Win's "Plant your seed".
    OpenPot,
    OpenFeed,
    /// Main's Isle locket.
    OpenIsle,
    /// The Isle's Garden spot.
    OpenGarden,
    /// The Isle's Barn, once it wakes.
    OpenBarn,
    /// The Isle's Caves, once they wake; Win's plant locket for a mushroom seed.
    OpenCaves,
    /// The Isle's Kitchen, once it wakes.
    OpenKitchen,
    /// The Isle's wardrobe (#851).
    OpenWardrobe,
    /// The Isle's moth tailor's cart (#913).
    OpenMoth,
    /// The Isle's record player (#852).
    OpenRecords,
    /// The Isle's attic study (#577).
    OpenResearch,
    OpenHerbarium,
    OpenJournal,
    /// Settings' "Name and title".
    OpenCreate,
    /// FocusSetup's Begin.
    Begin,
    /// FocusRun's End early, or its focus time running out on any screen.
    EndEarly,
    /// FocusDone's See (the buds that bloomed).
    OpenBloom,
    /// The seal notify_dot on Main's Focus locket, or FocusSetup's "your spell is waiting" link: FocusDone, to cast it (#259, #651).
    OpenSeal,
    /// A pot on Main that has bloomed: its index.
    OpenPotBloom(usize),
    /// Create's Save, or first launch's Who tick, once the save has her.
    Meet,
    /// A first-launch beat is done: on to the next (#603).
    Onward,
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

/// Where the game opens: first launch's story until she has been made, then the focus session's circle mid-focus,
/// its totals on the break or while its seal is unbroken, or the garden (or Breathe, if she closed it before Cast paid the gift). She is checked first; a session can't start without her.
pub fn first(unreadable: bool, created: bool, gifted: bool, loop_pending: bool, focus: Option<coven_meta::focus::Phase>, roll_due: bool) -> Screen {
    use coven_meta::focus::Phase;
    match (created, focus) {
        _ if unreadable => Screen::SaveUnreadable,
        (false, _) => Screen::Onboard(Beat::Sky),
        (true, Some(Phase::Focusing)) => Screen::FocusRun,
        (true, Some(Phase::OnBreak)) => Screen::FocusDone,
        (true, _) if roll_due => Screen::FocusDone,
        (true, _) if !gifted => Screen::Onboard(Beat::Breathe), // closed between Who and Cast: the gift is still owed
        (true, _) if loop_pending => Screen::Onboard(Beat::Loop),
        (true, _) => Screen::Main,
    }
}

/// Edit and the gallery exist only on desktop; on mobile those events do nothing.
/// Leaving Pause or BankEmpty keeps the board; every level-end exit deals a new one.
pub fn next(screen: Screen, event: Event, desktop: bool) -> (Screen, Vec<Effect>) {
    use {Effect::*, Event::*, Screen::*};
    match (screen, event, desktop) {
        (Edit, ToggleEdit | EditorDone, true) => (Play, vec![NewPlay]),
        (Main | Play, ToggleEdit, true) => (Edit, vec![]),
        (Main | Play, ToggleGallery, true) => (Gallery, vec![]),
        (Gallery, ToggleGallery, true) => (Main, vec![]),
        (Play, ToggleStats, _) => (Stats { from_settings: false }, vec![]),
        (Settings, OpenStats, _) => (Stats { from_settings: true }, vec![]),
        (Stats { from_settings }, ToggleStats | Back, _) => (if from_settings { Settings } else { Play }, vec![]),
        (Play, BankRanOut, _) => (BankEmpty, vec![]),
        (BankEmpty, BankRefilled, _) => (Play, vec![]),
        (BankEmpty | Pause | FocusDone | Reunion, Garden, _) => (GardenPlace, vec![]),
        (Main | FocusDone | Onboard(Beat::Loop) | BreakOver | Home | GardenPlace | KitchenPlace | CavesPlace, OpenLevel, _) => (LevelStart, vec![]),
        (Main | GardenPlace | BarnPlace | KitchenPlace | BankEmpty | FocusDone | BreakOver, OpenFocus, _) => (FocusSetup, vec![]),
        (Main | FocusDone | BreakOver, OpenPot, _) => (GardenPlace, vec![]), // planting is the Garden's seed tray (#656)
        (Main | FocusSetup, OpenSeal, _) => (FocusDone, vec![]),
        // the won board is done with, so planting moves on to the next level
        (Win, OpenPot, _) => (GardenPlace, vec![Effect::NewLevel]),
        (Win, OpenCaves, _) => (CavesPlace, vec![Effect::NewLevel]),
        // the next-step plate (#904) leads Win to the other places the same way
        (Win, OpenKitchen | OpenBarn | OpenFeed | OpenPotBloom(_), _) => (match event { OpenKitchen => KitchenPlace, OpenBarn => BarnPlace, OpenFeed => Feed, _ => GardenPlace }, vec![Effect::NewLevel]),
        // an empty bank: Win's main plate is the focus (#981)
        (Win, OpenFocus, _) => (FocusSetup, vec![Effect::NewLevel]),
        (OutOfMoves, OpenFocus, _) => (FocusSetup, vec![NewPlay]), // the stop nudge's focus plate
        (Main | Isle | FocusDone | BreakOver | GardenPlace | CavesPlace | KitchenPlace, OpenFeed, _) => (Feed, vec![]), // the kitchen table (#1303) is in the Isle
        (Main | FocusDone | BreakOver | KitchenPlace, OpenIsle, _) => (Isle, vec![]), // the Kitchen's plate may say "come see" (#1633)
        // the next-step plate (#1615, #1614) leads Win to the Isle and the study the same way
        (Win, OpenIsle, _) => (Isle, vec![Effect::NewLevel]),
        (Win, OpenResearch, _) => (Research, vec![Effect::NewLevel]),
        (Isle | Feed | KitchenPlace, OpenGarden, _) => (GardenPlace, vec![]),
        (Main | FocusDone | BreakOver | Isle | Journal | Research | KitchenPlace, OpenBarn, _) => (BarnPlace, vec![]),
        (Main | FocusDone | BreakOver | Isle | Journal | KitchenPlace, OpenCaves, _) => (CavesPlace, vec![]),
        (Main | FocusDone | BreakOver | Isle | Journal | BarnPlace, OpenKitchen, _) => (KitchenPlace, vec![]),
        (Main | Isle, OpenWardrobe, _) => (Wardrobe, vec![]),
        (Main | Isle | Wardrobe, OpenMoth, _) => (MothCart, vec![]),
        (Isle, OpenRecords, _) => (Records, vec![]),
        (Isle | FocusDone | BreakOver | KitchenPlace, OpenResearch, _) => (Research, vec![]),
        (GardenPlace, OpenHerbarium, _) => (Herbarium, vec![]),
        (Main, OpenJournal, _) => (Journal, vec![]),
        (Main | Settings | FocusDone | BreakOver, OpenCharms, _) => (Charms, vec![]),
        (Win, OpenCharms, _) => (Charms, vec![Effect::NewLevel]), // the journeys' "come see" plate (#1633)
        (Main | FocusDone | BreakOver, OpenPotBloom(_), _) => (GardenPlace, vec![]),
        (FocusSetup, OpenApps, _) => (Apps { from_settings: false }, vec![]),
        (Settings, OpenApps, _) => (Apps { from_settings: true }, vec![]),
        (Settings | FocusSetup | Charms, OpenBodyCharms, _) => (BodyCharms, vec![]), // Charms' "add a charm"; its Back is garden::back_to's
        (BodyCharms, Back, _) => (Settings, vec![]),
        (Apps { from_settings }, Back, _) => (if from_settings { Settings } else { FocusSetup }, vec![]),
        (FocusSetup, Begin, _) => (FocusRun, vec![]),
        (Main | Settings | BodyCharms | Apps { .. } | FocusRun | Isle | GardenPlace | BarnPlace | CavesPlace | KitchenPlace | Wardrobe | Records | Research | MothCart | Feed | Herbarium | Journal | Charms, EndEarly, _) => (FocusDone, vec![]),
        (FocusDone, OpenBloom, _) => (GardenPlace, vec![]),
        (Settings, OpenCreate, _) => (Create, vec![]),
        (Create, Meet | Back, _) => (Settings, vec![]),
        // the story only goes forward; Who's tick is the Meet
        (SaveUnreadable, Onward, _) => (Onboard(Beat::Sky), vec![]),
        (Onboard(b), Onward | Meet, _) => (Onboard(b.next()), vec![]),
        // a place goes back to the isle that holds it (#578)
        (GardenPlace | BarnPlace | CavesPlace | MothCart, Back, _) => (Isle, vec![]),
        (KitchenPlace | Wardrobe | Records | Research, Back, _) => (Isle, vec![]),
        (Feed, Back, _) => (Isle, vec![]), // an opener (Main, a place) takes it back through `garden::back_to`
        (FocusSetup | FocusRun | FocusDone | Isle | Herbarium | Journal | Charms | Reunion | Home, Back, _) => (Main, vec![]),
        (Main, OpenSettings, _) => (Settings, vec![]),
        (Settings | LevelStart | BreakOver, Back, _) => (Main, vec![]),
        (LevelStart, StartLevel, _) => (Play, vec![]),
        (Play, OpenPause, _) => (Pause, vec![]),
        (Pause, Resume, _) => (Play, vec![]),
        (Pause, Restart, _) | (OutOfMoves, TryAgain, _) => (LevelStart, vec![NewPlay]),
        (Play, LevelWon, _) => (Win, vec![]),
        (Play, LevelLost, _) => (OutOfMoves, vec![]),
        (Win, NextLevel, _) => (LevelStart, vec![Effect::NewLevel]),
        // done for now: the next visit starts the next level
        (Win, Back, _) => (Main, vec![Effect::NewLevel]), // the castle locket goes home (#955)
        // the lost board is done with, so the next visit starts fresh
        (OutOfMoves, Garden, _) => (GardenPlace, vec![NewPlay]),
        // every screen but Main has a way home (#1031); going home never throws a live board away (#1326): only Restart gives one up
        (Pause | BankEmpty, Back, _) => (Main, vec![]),
        (OutOfMoves, Back, _) => (Main, vec![NewPlay]), // its board is already lost
        _ => (screen, vec![]),
    }
}

/// The screens whose Play plate the break after the cast keeps shut (#1360: the Caves' purple plate too).
pub fn shuts_on_break(screen: Screen) -> bool {
    matches!(screen, Screen::Main | Screen::FocusDone | Screen::KitchenPlace | Screen::CavesPlace | Screen::GardenPlace)
}

/// `next` while a focus session may be running: during focus the match-3 is locked, so Play
/// (Main's Play locket, FocusDone, first launch's Cast) stays put and the Focus locket goes back to the running session.
/// The locket always opens FocusSetup; an unbroken seal is reached by its own dot (`OpenSeal`, #259).
/// `resting` is the break after the cast (#301): the board stays shut until the welcome-back spell, never a Play tap.
pub fn route(screen: Screen, event: Event, desktop: bool, play_locked: bool, resting: bool) -> (Screen, Vec<Effect>) {
    match (screen, event, play_locked) {
        (_, Event::OpenLevel, true) => (screen, vec![]),
        (_, Event::OpenLevel, _) if resting && shuts_on_break(screen) => (screen, vec![]),
        (Screen::Edit, Event::ToggleEdit | Event::EditorDone, true) => (Screen::Main, vec![Effect::NewPlay]), // leaving the desktop editor mustn't open Play (#70); NewPlay loads the edited level
        (_, Event::ResumeFocus, true) => (Screen::FocusRun, vec![]),
        (Screen::Main | Screen::GardenPlace | Screen::BarnPlace | Screen::KitchenPlace, Event::OpenFocus, true) => (Screen::FocusRun, vec![]),
        _ => next(screen, event, desktop),
    }
}

/// Whether the welcome-back level is over: LevelStart's Back leaves the board unplayed,
/// and a new focus session starts fresh (#798). A `touched` board left from LevelStart is still the gift, kept for Resume.
pub fn gift_ends(from: Screen, to: Screen, touched: bool, openers: &[Screen]) -> bool {
    (from, to) == (Screen::FocusSetup, Screen::FocusRun)
        || (from == Screen::LevelStart && !touched && to == crate::screens::garden::back_to(openers, from, next(from, Event::Back, false).0))
}

/// What Android's system back does on `screen`: the board pauses, Pause resumes, Win goes home like its castle locket, the other level-end popups go to the garden,
/// Main does nothing, and every other screen takes its own back button. Screens with no back route ignore it.
pub fn system_back(screen: Screen) -> Option<Event> {
    use Screen::*;
    match screen {
        Main => None,
        Play => Some(Event::OpenPause),
        Pause => Some(Event::Resume),
        OutOfMoves | BankEmpty => Some(Event::Garden),
        _ => Some(Event::Back),
    }
}

/// End-of-level cards: BreakOver (#106), and any later card that must never interrupt a level. A due card waits
/// for the level to end, then takes the place of the next LevelStart, or shows over Main or the Garden (where a level's end now lands, #692), or in place of FocusDone's exit (FocusDone itself holds it, so a reveal stays on screen).
/// Only BreakOver replaces FocusDone: any other card (Reunion) must not skip a session's totals.
pub fn card(to: Screen, due: Option<Screen>) -> Screen {
    match (to, due) {
        (Screen::Main | Screen::GardenPlace | Screen::LevelStart, Some(c)) | (Screen::FocusDone, Some(c @ Screen::BreakOver)) => c,
        _ => to,
    }
}

/// Whether a route from `from` goes anywhere once a due card is applied; a locked Play tap doesn't.
/// FocusDone holds a due card until a route leaves it, so a tap that stays on FocusDone doesn't move.
pub fn moves(from: Screen, to: Screen, due: Option<Screen>, effects: &[Effect]) -> bool {
    let held = from == Screen::FocusDone && to == from;
    (!held && card(to, due) != from) || !effects.is_empty()
}

/// The focus-ran-out flag stays set until the totals or the break-over card show, so a tap-blocked transition can't drop it (#70).
pub fn keep_ran_out(ran_out: bool, mode: Screen) -> bool {
    ran_out && !matches!(mode, Screen::FocusDone | Screen::BreakOver)
}

/// The screen flow between frames: seconds since the screen came in, or since its exit began while `going` holds the route it waits on.
pub struct Flow {
    pub since: f32,
    pub going: Option<(Screen, Vec<Effect>)>,
    /// The screen came in from a page or sheet (see `shown`).
    pub from_page: bool,
    /// The Garden is mid sweep or a crop is flying; set by the frame before `step` (#719).
    pub garden_busy: bool,
    /// She tapped the held plate and the screen is leaving; `change_plate` reads it on landing (#1688).
    pub took_plate: bool,
}

impl Flow {
    pub const fn new() -> Flow {
        Flow { since: 0.0, going: None, from_page: false, garden_busy: false, took_plate: false }
    }
    pub fn shown(&self, mode: Screen) -> Shown {
        shown(mode.motion(), self.since, self.going.is_some(), self.from_page)
    }
    pub fn busy(&self, mode: Screen) -> bool {
        busy(mode, self.since, self.going.is_some())
    }
    /// The screen's entrance is still playing (parts may be taking taps already).
    pub fn arriving(&self, mode: Screen) -> bool {
        self.going.is_none() && self.since < mode.motion().enter()
    }
    /// One frame of `dt` seconds on `mode`. Unless busy, the first event that `route` changes starts the exit,
    /// or else a `due` card (see `card`); once the exit has played, that route lands and is returned, exactly once.
    pub fn step(&mut self, mode: Screen, dt: f32, evs: Vec<Event>, due: Option<Screen>, route: impl Fn(Event) -> (Screen, Vec<Effect>)) -> Option<(Screen, Vec<Effect>)> {
        let busy = self.busy(mode);
        self.since += dt;
        for ev in evs.into_iter().filter(|_| !busy) {
            let (to, effects) = route(ev);
            if moves(mode, to, due, &effects) {
                let to = card(to, due);
                (self.going, self.since) = (Some((to, effects)), 0.0);
                break;
            }
        }
        let held = mode == Screen::GardenPlace && self.garden_busy; // a harvest moment or sweep plays out first (#719)
        if self.going.is_none() && !busy && !held && !self.arriving(mode) && mode != Screen::FocusDone && card(mode, due) != mode {
            (self.going, self.since) = (Some((card(mode, due), vec![])), 0.0);
        }
        let since = self.since;
        let landed = self.going.take_if(|_| since >= mode.motion().exit())?;
        self.since = 0.0;
        self.from_page = matches!(mode.motion(), Motion::Page | Motion::Sheet | Motion::Stars);
        Some(landed)
    }
}

/// OutOfMoves' heading: "So close!" only from 80% of the goals, otherwise a kind neutral line.
pub fn lose_heading(done: u32, total: u32) -> &'static str {
    if total > 0 && done * 5 >= total * 4 { "So close!" } else { "Let's try again" }
}

/// Goal progress for `lose_heading`: colour goals plus the blocker layers cleared since the deal.
pub fn lose_progress(goals: &[(u8, u32)], totals: &[f32], blockers_start: u32, blockers_left: u32) -> (u32, u32) {
    let (d, t) = goals.iter().zip(totals).fold((0, 0), |(d, t), (&(_, left), &n)| (d + n as u32 - left.min(n as u32), t + n as u32));
    (d + blockers_start - blockers_left.min(blockers_start), t + blockers_start)
}

#[cfg(test)]
mod tests {
    use super::{Effect::*, Event::*, Screen::*, *};

    #[test]
    fn ran_out_stays_until_the_totals_or_the_card_show() {
        let _serial = crate::ui::local::serial();
        assert!(keep_ran_out(true, Main));
        assert!(keep_ran_out(true, FocusRun));
        assert!(!keep_ran_out(true, FocusDone));
        assert!(!keep_ran_out(true, BreakOver));
        assert!(!keep_ran_out(false, Main));
    }

    #[test]
    fn e_toggles_editor_and_restarts_play_on_exit() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Main, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleEdit, true), (Play, vec![NewPlay]));
        assert_eq!(next(Edit, EditorDone, true), (Play, vec![NewPlay]));
    }

    #[test]
    fn every_screen_but_main_has_a_way_out() {
        let _serial = crate::ui::local::serial();
        // Main is home, Play exits via Pause, the story (Onboard, SaveUnreadable) only goes forward, and the dev screens are desktop only
        let all = [
            LevelStart, Pause, Win, OutOfMoves, Settings, BodyCharms, Stats { from_settings: false }, Stats { from_settings: true },
            BankEmpty, FocusSetup, Apps { from_settings: false }, Apps { from_settings: true }, FocusRun, FocusDone,
            Feed, Herbarium, GardenPlace, BarnPlace, CavesPlace, KitchenPlace, Isle, Wardrobe, Records, Research, MothCart, Journal, Charms,
            Reunion, Create, BreakOver, Home,
        ];
        for s in all {
            assert_ne!(route(s, Event::Back, false, false, false).0, s, "{s:?} traps her");
        }
    }

    #[test]
    fn going_home_keeps_the_board_but_a_lost_one() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Pause, Back, false), (Main, vec![]), "#1326");
        assert_eq!(next(BankEmpty, Back, false), (Main, vec![]), "the board waits right here");
        assert_eq!(next(OutOfMoves, Back, false), (Main, vec![NewPlay]), "its board is already lost");
    }

    #[test]
    fn the_barn_homecoming_plate_and_the_find_charm_lead_somewhere() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(BarnPlace, OpenFocus, false), (FocusSetup, vec![]), "#1346");
        assert_eq!(route(BarnPlace, OpenFocus, false, true, false), (FocusRun, vec![]), "a running session");
        assert_eq!(next(FocusDone, OpenResearch, false), (Research, vec![]), "#1331");
    }

    #[test]
    fn system_back_pauses_resumes_and_leaves() {
        let _serial = crate::ui::local::serial();
        let back = |s| system_back(s).map_or(s, |e| next(s, e, false).0);
        assert_eq!(back(Play), Pause);
        assert_eq!(back(Pause), Play);
        assert_eq!(back(OutOfMoves), GardenPlace);
        assert_eq!(back(Settings), Main);
        assert_eq!(back(Apps { from_settings: true }), Settings);
        assert_eq!(back(Main), Main);
        assert_eq!(back(Onboard(Beat::Name)), Onboard(Beat::Name));
    }

    #[test]
    fn a_toggles_gallery_on_desktop_only() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, ToggleGallery, true), (Gallery, vec![]));
        assert_eq!(next(Gallery, ToggleGallery, true), (Main, vec![]));
        assert_eq!(next(Play, ToggleGallery, false), (Play, vec![]));
    }

    #[test]
    fn stats_toggle_from_play_on_any_device() {
        let _serial = crate::ui::local::serial();
        for desktop in [true, false] {
            assert_eq!(next(Play, ToggleStats, desktop), (Stats { from_settings: false }, vec![]));
            assert_eq!(next(Stats { from_settings: false }, ToggleStats, desktop), (Play, vec![]));
            assert_eq!(next(Stats { from_settings: false }, Back, desktop), (Play, vec![]));
        }
        assert_eq!(next(Edit, ToggleStats, true), (Edit, vec![]));
    }

    #[test]
    fn settings_opens_from_main_and_stats_returns_to_it() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Main, OpenSettings, false), (Settings, vec![]));
        assert_eq!(next(Settings, OpenStats, false), (Stats { from_settings: true }, vec![]));
        assert_eq!(next(Stats { from_settings: true }, Back, false), (Settings, vec![]));
        assert_eq!(next(Stats { from_settings: true }, ToggleStats, false), (Settings, vec![]));
        assert_eq!(next(Settings, Back, false), (Main, vec![]));
    }

    #[test]
    fn play_loop_main_level_start_board_and_back() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Main, OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(CavesPlace, OpenLevel, false), (LevelStart, vec![]), "the purple plate (#1360)");
        assert_eq!(route(CavesPlace, OpenLevel, false, false, true), (CavesPlace, vec![]), "shut while resting");
        assert_eq!(next(GardenPlace, OpenLevel, false), (LevelStart, vec![]), "the play plate under a sleeping seed tray (#1548)");
        assert_eq!(route(GardenPlace, OpenLevel, false, false, true), (GardenPlace, vec![]), "shut while resting");
        assert_eq!(next(KitchenPlace, OpenLevel, false), (LevelStart, vec![]), "the amber plate (#1345)");
        assert_eq!(route(KitchenPlace, OpenLevel, false, false, true), (KitchenPlace, vec![]), "shut while resting");
        assert_eq!(next(LevelStart, Back, false), (Main, vec![]));
        // the board on hand is played (kept from a pause or bank-empty visit to the garden)
        assert_eq!(next(LevelStart, StartLevel, false), (Play, vec![]));
    }

    #[test]
    fn pause_resumes_restarts_or_goes_to_garden_keeping_the_board() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, OpenPause, false), (Pause, vec![]));
        assert_eq!(next(Pause, Resume, false), (Play, vec![]));
        assert_eq!(next(Pause, Restart, false), (LevelStart, vec![NewPlay]));
        assert_eq!(next(Pause, Garden, false), (GardenPlace, vec![]));
        // the pause button only works on the board itself
        assert_eq!(next(LevelStart, OpenPause, false), (LevelStart, vec![]));
    }

    #[test]
    fn level_end_routes_to_win_or_out_of_moves() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, LevelWon, false), (Win, vec![]));
        assert_eq!(next(Win, NextLevel, false), (LevelStart, vec![Effect::NewLevel]));
        assert_eq!(system_back(Win), Some(Back), "system back is the castle locket's home (#1011)");
        assert_eq!(next(Win, OpenPot, false), (GardenPlace, vec![Effect::NewLevel]), "the stop nudge's seed-first garden plate (#1014)");
        assert_eq!(system_back(OutOfMoves), Some(Garden));
        assert_eq!(system_back(BankEmpty), Some(Garden));
        assert_eq!(next(Win, Back, false), (Main, vec![Effect::NewLevel]), "Win's castle locket goes home (#955)");
        assert_eq!(next(Win, OpenFocus, false), (FocusSetup, vec![Effect::NewLevel]), "an empty bank's focus plate (#981)");
        assert_eq!(next(OutOfMoves, OpenFocus, false), (FocusSetup, vec![NewPlay]), "the stop nudge's focus plate over a lost board");
        assert_eq!(next(Win, OpenKitchen, false), (KitchenPlace, vec![Effect::NewLevel]), "the next-step plate (#904)");
        assert_eq!(next(Win, OpenPotBloom(0), false), (GardenPlace, vec![Effect::NewLevel]));
        assert_eq!(next(FocusDone, OpenFeed, false).0, Feed);
        assert_eq!(next(Play, LevelLost, false), (OutOfMoves, vec![]));
        assert_eq!(next(OutOfMoves, TryAgain, false), (LevelStart, vec![NewPlay]));
        assert_eq!(next(OutOfMoves, Garden, false), (GardenPlace, vec![NewPlay]));
        // a paused board can't end
        assert_eq!(next(Pause, LevelWon, false), (Pause, vec![]));
    }

    #[test]
    fn empty_bank_pauses_play_and_refilling_resumes_it() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, BankRanOut, false), (BankEmpty, vec![]));
        // paused: the editor key does nothing, and a stray event doesn't leave the pause
        assert_eq!(next(BankEmpty, ToggleEdit, true), (BankEmpty, vec![]));
        assert_eq!(next(BankEmpty, ToggleStats, true), (BankEmpty, vec![]));
        assert_eq!(next(BankEmpty, BankRanOut, true), (BankEmpty, vec![]));
        // resuming keeps the same board: no NewPlay effect
        assert_eq!(next(BankEmpty, BankRefilled, true), (Play, vec![]));
        assert_eq!(next(Play, BankRefilled, true), (Play, vec![]));
        // back to garden keeps the board too
        assert_eq!(next(BankEmpty, Garden, false), (GardenPlace, vec![]));
    }

    #[test]
    fn main_opens_every_home_and_care_screen_and_each_goes_back() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Main, OpenPot, false), (GardenPlace, vec![]), "planting opens the Garden's seed tray (#656)");
        for (ev, to) in [(OpenFocus, FocusSetup), (OpenIsle, Isle), (OpenJournal, Journal), (OpenCharms, Charms)] {
            assert_eq!(next(Main, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (Main, vec![]));
        }
        assert_eq!(next(Main, OpenWardrobe, false), (Wardrobe, vec![])); // garden::back_to remembers Main
        // the places live in the isle (#578), and go back there
        for (from, ev, to) in [(Isle, OpenGarden, GardenPlace), (Isle, OpenBarn, BarnPlace), (Isle, OpenCaves, CavesPlace), (Isle, OpenMoth, MothCart), (Isle, OpenKitchen, KitchenPlace), (Isle, OpenWardrobe, Wardrobe), (Isle, OpenRecords, Records), (Isle, OpenResearch, Research)] {
            assert_eq!(next(from, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (from, vec![]));
        }
        assert_eq!(next(Research, OpenBarn, false), (BarnPlace, vec![]), "a finished blueprint opens its home; Back is garden::back_to's");
        // the Garden opens the herbarium (back to Main) and the pantry's feeding
        assert_eq!(next(GardenPlace, OpenHerbarium, false), (Herbarium, vec![]));
        assert_eq!(next(Herbarium, Back, false), (Main, vec![]));
        assert_eq!(next(GardenPlace, OpenFeed, false), (Feed, vec![]));
        // Feed lives at the Isle's kitchen table (#1303): the table opens it and Back returns to the Isle
        assert_eq!(next(Isle, OpenFeed, false), (Feed, vec![]));
        assert_eq!(next(Feed, Back, false), (Isle, vec![]));
        // harvest goes on to feed her
        assert_eq!(next(Reunion, Garden, false), (GardenPlace, vec![]));
        // the Garden opens Focus and a bloom's reveal
        assert_eq!(next(KitchenPlace, OpenFocus, false), (FocusSetup, vec![]));
        assert_eq!(route(KitchenPlace, OpenFocus, false, true, false), (FocusRun, vec![]));
        assert_eq!(next(GardenPlace, OpenFocus, false), (FocusSetup, vec![]));
    }

    #[test]
    fn focus_loop_setup_run_done_and_out() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(FocusSetup, Begin, false), (FocusRun, vec![]));
        assert_eq!(next(FocusSetup, OpenApps, false), (Apps { from_settings: false }, vec![]));
        assert_eq!(next(Apps { from_settings: false }, Back, false), (FocusSetup, vec![]));
        assert_eq!(next(Settings, OpenApps, false), (Apps { from_settings: true }, vec![]));
        assert_eq!(next(Apps { from_settings: true }, Back, false), (Settings, vec![]));
        assert_eq!(next(Settings, OpenBodyCharms, false), (BodyCharms, vec![]));
        assert_eq!(next(BodyCharms, Back, false), (Settings, vec![]));
        for from in [Settings, FocusDone] {
            assert_eq!(next(from, OpenCharms, false), (Charms, vec![]));
        }
        assert_eq!(next(Charms, OpenBodyCharms, false), (BodyCharms, vec![])); // its Back is garden::back_to's
        assert_eq!(next(FocusSetup, OpenBodyCharms, false), (BodyCharms, vec![])); // its Back to FocusSetup is the opener stack's (garden::back_to)
        assert_eq!(next(FocusRun, EndEarly, false), (FocusDone, vec![]));
        // peek at the garden
        assert_eq!(next(FocusRun, Back, false), (Main, vec![]));
        assert_eq!(next(FocusDone, OpenBloom, false), (GardenPlace, vec![]));
        assert_eq!(next(Main, OpenPotBloom(2), false), (GardenPlace, vec![]));
        assert_eq!(next(FocusDone, OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(FocusDone, Garden, false), (GardenPlace, vec![]));
        assert_eq!(next(FocusDone, OpenFocus, false), (FocusSetup, vec![]));
    }

    #[test]
    fn focus_running_out_anywhere_goes_to_its_totals() {
        let _serial = crate::ui::local::serial();
        for from in [Main, GardenPlace, Herbarium, Journal, Settings, Feed] {
            assert_eq!(next(from, EndEarly, false), (FocusDone, vec![]));
        }
        // a Create draft is never dropped
        assert_eq!(next(Create, EndEarly, false), (Create, vec![]));
    }

    #[test]
    fn the_break_over_card_waits_for_the_level_to_end() {
        let _serial = crate::ui::local::serial();
        let due = Some(BreakOver);
        for mid in [Play, Pause, BankEmpty, Win, OutOfMoves, Herbarium] {
            assert_eq!(card(mid, due), mid);
        }
        // after the level: Next level, Try again or the garden all meet the card
        for after in [LevelStart, Main, GardenPlace, FocusDone] {
            assert_eq!(card(after, due), BreakOver);
            assert_eq!(card(after, None), after);
        }
        assert_eq!(next(BreakOver, OpenFocus, false), (FocusSetup, vec![]));
        assert_eq!(next(BreakOver, OpenLevel, false), (LevelStart, vec![]));
    }

    #[test]
    fn bank_empty_goes_to_focus_keeping_the_board() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(BankEmpty, OpenFocus, false), (FocusSetup, vec![]));
    }

    #[test]
    fn win_plants_a_seed_and_moves_on_a_level() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Win, OpenPot, false), (GardenPlace, vec![Effect::NewLevel]), "Win's plant locket lands on the Garden's tray (#656)");
        assert_eq!(next(Win, OpenCaves, false), (CavesPlace, vec![Effect::NewLevel]), "a mushroom seed is planted in the Caves");
        assert_eq!(next(CavesPlace, OpenFeed, false), (Feed, vec![]));
        assert_eq!(next(KitchenPlace, OpenFeed, false), (Feed, vec![]));
    }

    #[test]
    fn first_launch_creates_and_later_launches_open_the_garden() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first(false, false, true, false, None, false), Onboard(Beat::Sky));
        assert_eq!(first(false, true, true, false, None, false), Main);
    }

    #[test]
    fn an_unreadable_save_opens_its_card_first_then_onboarding() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first(true, true, true, false, None, false), SaveUnreadable, "even over a made Bumbleina");
        assert_eq!(next(SaveUnreadable, Onward, false), (Onboard(Beat::Sky), vec![]));
    }

    #[test]
    fn closed_between_who_and_cast_reopens_at_breathe() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first(false, true, false, false, None, false), Onboard(Beat::Breathe));
        assert_eq!(first(false, true, true, false, None, false), Main);
    }

    #[test]
    fn once_she_is_created_every_launch_opens_the_garden() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        assert_eq!(first(false, save.bumbleina.is_some(), save.gifted, save.loop_pending, None, save.roll_due()), Onboard(Beat::Sky));
        save.meet(Default::default());
        assert_eq!(next(Onboard(Beat::Who), Meet, false), (Onboard(Beat::Breathe), vec![]));
        save.starter_gift();
        assert_eq!(first(false, save.bumbleina.is_some(), save.gifted, save.loop_pending, None, save.roll_due()), Main);
        save.loop_pending = true;
        let restored = coven_meta::Save::from_json(&save.to_json()).unwrap();
        assert_eq!(first(false, true, restored.gifted, restored.loop_pending, None, false), Onboard(Beat::Loop));
        // and planting goes back to it
        assert_eq!(next(Main, OpenPot, false), (GardenPlace, vec![]));
    }

    #[test]
    fn a_tap_outside_a_sheet_is_back() {
        let _serial = crate::ui::local::serial();
        // the sheets send Back for it (#281), the same as their x; the mid-edit rule is tested in each sheet
        assert_eq!(next(Feed, Back, false), (Isle, vec![]));
    }

    #[test]
    fn feed_and_the_barn_pantry_open_the_places_that_use_them() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Feed, OpenGarden, false), (GardenPlace, vec![]), "an empty pantry's grow-some plate (#969)");
        assert_eq!(next(BarnPlace, OpenKitchen, false), (KitchenPlace, vec![]), "the Barn's pantry cooks (#977)");
        assert_eq!(next(KitchenPlace, OpenGarden, false), (GardenPlace, vec![]), "a bare pantry's to-the-garden plate (#1276)");
    }

    #[test]
    fn launch_reopens_a_running_session_but_create_comes_first() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::Phase::*;
        assert_eq!(first(false, true, true, false, Some(Focusing), false), FocusRun);
        assert_eq!(first(false, true, true, false, Some(OnBreak), false), FocusDone);
        assert_eq!(first(false, true, true, false, Some(Done), false), Main);
        // a save with a session but no Bumbleina (shouldn't exist) still makes her first
        assert_eq!(first(false, false, true, false, Some(Focusing), false), Onboard(Beat::Sky));
    }

    #[test]
    fn an_unbroken_seal_is_reachable_from_launch_and_the_wand() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::Phase::*;
        assert_eq!(first(false, true, true, false, Some(Done), true), FocusDone);
        assert_eq!(first(false, true, true, false, None, true), FocusDone);
        assert_eq!(first(false, true, true, false, Some(Focusing), true), FocusRun);
        assert_eq!(first(false, false, true, false, Some(Done), true), Onboard(Beat::Sky));
        // the wand never redirects: it opens setup, and the seal has its own door (#259)
        assert_eq!(route(Main, OpenFocus, false, false, false), (FocusSetup, vec![]));
        assert_eq!(route(Main, OpenSeal, false, false, false), (FocusDone, vec![]));
        assert_eq!(route(FocusSetup, OpenSeal, false, false, false), (FocusDone, vec![]));
        // FocusDone's "Focus again" still opens setup; Begin pays the seal in meta
        assert_eq!(route(FocusDone, OpenFocus, false, false, false), (FocusSetup, vec![]));
    }

    #[test]
    fn first_run_story_then_level() {
        let _serial = crate::ui::local::serial();
        let create = first(false, false, true, false, None, false);
        // the beats in order, Sky to Loop: each beat's tap moves on one, and Who's tick is the Meet
        let mut beats = vec![create];
        while let Onboard(b) = *beats.last().unwrap() {
            if b == Beat::Loop {
                break;
            }
            beats.push(next(Onboard(b), if b == Beat::Who { Meet } else { Onward }, false).0);
        }
        assert_eq!(beats, Beat::ALL.map(Onboard));
        assert_eq!(next(Onboard(Beat::Cast), Onward, false), (Onboard(Beat::Loop), vec![]));
        assert_eq!(next(Onboard(Beat::Loop), OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(Onboard(Beat::Breathe), OpenLevel, false), (Onboard(Beat::Breathe), vec![]), "only the last beat opens the challenge");
        // the story has no way out but forward
        for b in Beat::ALL {
            assert_eq!(next(Onboard(b), Back, false), (Onboard(b), vec![]));
        }
    }

    #[test]
    fn settings_edits_her_and_returns_without_a_gift() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Settings, OpenCreate, false), (Create, vec![]));
        assert_eq!(next(Create, Meet, false), (Settings, vec![]));
        assert_eq!(next(Create, Back, false), (Settings, vec![]));
    }

    #[test]
    fn edit_is_unreachable_off_desktop() {
        let _serial = crate::ui::local::serial();
        for s in [Main, Play] {
            for e in [ToggleEdit, EditorDone] {
                assert_eq!(next(s, e, false), (s, vec![]));
            }
        }
    }

    #[test]
    fn a_popup_after_a_page_lifts_the_page_veil_instead_of_flashing_the_board() {
        let _serial = crate::ui::local::serial();
        let page_end = shown(Motion::Page, Motion::Page.exit(), true, false).veil;
        assert_eq!(shown(Motion::Popup, 0.0, false, true).veil, page_end);
        assert!(shown(Motion::Popup, 0.1, false, true).veil < page_end);
        // over the board (Play to Pause) there is no veil to lift
        assert_eq!(shown(Motion::Popup, 0.0, false, false).veil, 0.0);
        // Main to LevelStart sets it
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(f.step(Main, 0.1, vec![OpenLevel], None, |e| next(Main, e, false)), None);
        assert_eq!(f.step(Main, 0.2, vec![], None, |e| next(Main, e, false)), Some((LevelStart, vec![])));
        assert!(f.from_page && f.shown(LevelStart).veil == 1.0);
    }

    #[test]
    fn a_second_tap_during_an_exit_is_dropped() {
        let _serial = crate::ui::local::serial();
        let mut f = Flow::new();
        f.since = 1.0;
        let r = |e| next(Main, e, false);
        assert_eq!(f.step(Main, 0.05, vec![OpenFeed], None, r), None);
        assert!(f.busy(Main));
        assert_eq!(f.step(Main, 0.05, vec![OpenJournal], None, r), None);
        assert_eq!(f.step(Main, 0.2, vec![OpenHerbarium], None, r), Some((Feed, vec![])));
        // the new screen's entrance holds taps too
        assert!(f.busy(Feed));
        assert_eq!(f.step(Feed, 0.05, vec![Back], None, |e| next(Feed, e, false)), None);
        assert!(f.going.is_none());
    }

    #[test]
    fn a_stars_screen_takes_taps_while_it_arrives_but_not_while_it_leaves() {
        let _serial = crate::ui::local::serial();
        let mut f = Flow::new();
        assert_eq!(Main.motion(), Motion::Stars);
        assert!(!f.busy(Main) && f.arriving(Main));
        f.since = 1.0;
        assert_eq!(f.step(Main, 0.05, vec![OpenFeed], None, |e| next(Main, e, false)), None);
        assert!(f.busy(Main) && !f.arriving(Main));
        crate::ui::motion::set_reduced(true);
        assert_eq!(Main.motion(), Motion::Page);
        crate::ui::motion::set_reduced(false);
    }

    #[test]
    fn new_play_and_new_level_apply_exactly_once() {
        let _serial = crate::ui::local::serial();
        for (from, ev, effect) in [(Pause, Restart, NewPlay), (Win, NextLevel, NewLevel)] {
            let mut f = Flow::new();
            f.since = 1.0;
            let mut landed = vec![];
            for i in 0..20 {
                let mode = if landed.is_empty() { from } else { LevelStart };
                let evs = if i < 3 { vec![ev] } else { vec![] };
                landed.extend(f.step(mode, 0.05, evs, None, |e| next(mode, e, false)));
            }
            assert_eq!(landed, vec![(LevelStart, vec![effect])]);
        }
    }

    /// Twenty frames from `mode`, tapping `evs` on the first, following each landed screen.
    fn run(f: &mut Flow, mut mode: Screen, mut evs: Vec<Event>, due: Option<Screen>) -> Vec<(Screen, Vec<Effect>)> {
        let mut landed = vec![];
        for _ in 0..20 {
            if let Some((to, effects)) = f.step(mode, 0.05, std::mem::take(&mut evs), due, |e| next(mode, e, false)) {
                mode = to;
                landed.push((to, effects));
            }
        }
        landed
    }

    #[test]
    fn a_due_card_routes_through_flow() {
        let _serial = crate::ui::local::serial();
        let due = Some(BreakOver);
        // never mid-level: Play holds while the card is due
        let mut f = Flow::new();
        assert_eq!(f.step(Play, 0.016, vec![], due, |e| next(Play, e, false)), None);
        assert!(f.going.is_none());
        // a Win's Next takes the card in place of LevelStart
        let mut f = Flow::new();
        f.since = 1.0;
        let landed = run(&mut f, Win, vec![NextLevel], due);
        assert_eq!(landed, vec![(BreakOver, vec![NewLevel])]);
        // sitting on Main, the card shows without a tap, but not while Main is still coming in
        let mut f = Flow::new();
        assert_eq!(f.step(Main, 0.01, vec![], due, |e| next(Main, e, false)), None);
        assert!(f.going.is_none());
        f.since = 1.0;
        let landed = run(&mut f, Main, vec![], due);
        assert_eq!(landed, vec![(BreakOver, vec![])]);
    }

    #[test]
    fn a_due_card_waits_for_focus_done_to_be_left() {
        let _serial = crate::ui::local::serial();
        let due = Some(BreakOver);
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(f.step(FocusDone, 0.5, vec![], due, |e| next(FocusDone, e, false)), None);
        assert!(f.going.is_none());
        // a stay-put tap doesn't leave it either, so it makes no sound
        assert!(!moves(FocusDone, FocusDone, due, &[]));
        let landed = run(&mut f, FocusDone, vec![OpenLevel], due);
        assert_eq!(landed, vec![(BreakOver, vec![])]);
    }

    #[test]
    fn a_return_shows_the_reunion_once() {
        let _serial = crate::ui::local::serial();
        const T0: u64 = 1_700_000_000;
        let mut save = coven_meta::Save::new();
        save.meet(Default::default());
        save.open(T0, 0);
        save.open(T0 + 4 * 86_400, 0);
        // the launch lands on Main and the reunion comes in over it, as main.rs computes the card
        let due = || save.reunion.due.then_some(Reunion);
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, first(false, true, true, false, None, false), vec![], due()), vec![(Reunion, vec![])]);
        assert!(save.reunion.seen()); // the screen calls this as it draws
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, Reunion, vec![Garden], None), vec![(GardenPlace, vec![])]);
        // a relaunch an hour later stays on Main
        save.open(T0 + 4 * 86_400 + 3600, 0);
        assert_eq!(save.reunion.due.then_some(Reunion), None);
    }

    #[test]
    fn ending_a_focus_early_shows_the_totals_before_a_due_reunion() {
        let _serial = crate::ui::local::serial();
        let due = Some(Reunion);
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, FocusRun, vec![EndEarly], due), vec![(FocusDone, vec![])]);
        // leaving the totals for Main brings the reunion in
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, FocusDone, vec![Back], due), vec![(Reunion, vec![])]);
    }

    #[test]
    fn play_starts_on_the_first_tap() {
        let _serial = crate::ui::local::serial();
        // the tap stops the session, so the due card computed after the draw is gone
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, BreakOver, vec![OpenLevel], None), vec![(LevelStart, vec![])]);
    }

    #[test]
    fn play_to_pause_lands_on_the_same_frame() {
        let _serial = crate::ui::local::serial();
        let mut f = Flow::new();
        assert_eq!(f.step(Play, 0.016, vec![OpenPause], None, |e| next(Play, e, false)), Some((Pause, vec![])));
        assert!(!f.from_page && f.shown(Pause).veil == 0.0);
    }

    #[test]
    fn the_editor_cannot_open_locked_play() {
        let _serial = crate::ui::local::serial();
        for e in [ToggleEdit, EditorDone] {
            assert_eq!(route(Edit, e, true, true, false), (Main, vec![NewPlay]));
            assert_eq!(route(Edit, e, true, false, false), (Play, vec![NewPlay]));
        }
    }

    #[test]
    fn play_is_locked_while_focusing_and_opens_on_the_break() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::{Session, DEFAULT_PRESET};
        let t0 = 1_000_000;
        let s = Session::start(t0, DEFAULT_PRESET);
        let focusing = s.play_locked(t0 + 60);
        assert_eq!(route(Main, OpenLevel, false, focusing, false), (Main, vec![]));
        assert_eq!(route(Onboard(Beat::Loop), OpenLevel, false, focusing, false), (Onboard(Beat::Loop), vec![]));
        // the wand goes back to the running session; garden, herbarium and journal stay open
        assert_eq!(route(Main, OpenFocus, false, focusing, false), (FocusRun, vec![]));
        for (ev, to) in [(OpenPot, GardenPlace), (OpenJournal, Journal)] {
            assert_eq!(route(Main, ev, false, focusing, false), (to, vec![]));
        }
        assert_eq!(route(Isle, OpenGarden, false, focusing, false), (GardenPlace, vec![]));
        assert_eq!(route(FocusRun, Back, false, focusing, false), (Main, vec![]));
        // the break opens Play before the cast, from FocusDone and from Main; resting after it, only the welcome-back spell does (#798)
        let on_break = s.play_locked(t0 + 25 * 60);
        assert_eq!(route(FocusDone, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(FocusDone, OpenLevel, false, on_break, true), (FocusDone, vec![]));
        assert_eq!(route(Main, OpenLevel, false, on_break, true), (Main, vec![]));
        assert_eq!(route(BreakOver, OpenLevel, false, on_break, true), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenFocus, false, on_break, true), (FocusSetup, vec![]));
        assert!(gift_ends(FocusSetup, FocusRun, true, &[]));
        for (openers, page) in [(&[][..], Main), (&[KitchenPlace][..], KitchenPlace)] {
            assert!(gift_ends(LevelStart, page, false, openers));
            assert!(!gift_ends(LevelStart, page, true, openers), "a touched board stays free on Resume");
        }
        for kept in [LevelStart, Play, Pause, BreakOver, Reunion, Home] {
            assert!(!gift_ends(LevelStart, kept, false, &[KitchenPlace]));
        }
    }

    #[test]
    fn so_close_only_from_eighty_percent() {
        let _serial = crate::ui::local::serial();
        assert_eq!(lose_heading(10, 12), "So close!");
        assert_eq!(lose_heading(9, 12), "Let's try again");
        assert_eq!(lose_heading(0, 12), "Let's try again");
        assert_eq!(lose_heading(0, 0), "Let's try again");
        // Colour goals all met (12/12) but 10 of 10 blocker layers left: not close.
        assert_eq!(lose_heading(12, 22), "Let's try again");
        let (g, t) = ([(0u8, 0u32)], [12.0]);
        let (d, n) = lose_progress(&g, &t, 10, 10);
        assert_eq!((d, n, lose_heading(d, n)), (12, 22, "Let's try again"));
        let (d, n) = lose_progress(&g, &t, 10, 1);
        assert_eq!((d, n, lose_heading(d, n)), (21, 22, "So close!"));
    }
}
