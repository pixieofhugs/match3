//! Headless screen flow: input events in, next screen plus effects out. No macroquad, no drawing.
//! Routes follow the "Screens and routing" table in `design/ui/README.md`.

use crate::ui::local::Local;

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
    Edit,
    /// Desktop preview of the Bumbleina rig.
    Rig,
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
    /// A bud's bloom reveal.
    Bloom,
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
    /// The places indoors: the Kitchen, and Research to come (#578).
    House,
    /// The House's wardrobe: change her outfit (#851).
    Wardrobe,
    /// The House's record player: each place's stack of records (#852).
    Records,
    /// The places outside: the Garden, the Barn and the Caves (#578).
    Map,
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
}

impl Beat {
    pub const ALL: [Beat; 7] = [Beat::Sky, Beat::Fall, Beat::Hatch, Beat::Name, Beat::Who, Beat::Breathe, Beat::Cast];
    /// The beat after this one; Cast is the last.
    pub fn next(self) -> Beat {
        Beat::ALL[(self as usize + 1).min(Beat::ALL.len() - 1)]
    }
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
    /// FocusSetup's ward, or the Settings "Distraction apps" row.
    OpenApps,
    /// Main's Focus locket, BankEmpty's "Focus together", FocusDone's "Focus again".
    OpenFocus,
    /// Win's "Plant your seed".
    OpenPot,
    OpenFeed,
    /// Main's House locket.
    OpenHouse,
    /// Main's Map locket.
    OpenMap,
    /// The Map's Garden spot.
    OpenGarden,
    /// The Map's Barn, once it wakes.
    OpenBarn,
    /// The Map's Caves, once they wake; Win's plant locket for a mushroom seed.
    OpenCaves,
    /// The House's Kitchen, once it wakes.
    OpenKitchen,
    /// The House's wardrobe (#851).
    OpenWardrobe,
    /// The House's record player (#852).
    OpenRecords,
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
pub fn first(unreadable: bool, created: bool, gifted: bool, focus: Option<coven_meta::focus::Phase>, roll_due: bool) -> Screen {
    use coven_meta::focus::Phase;
    match (created, focus) {
        _ if unreadable => Screen::SaveUnreadable,
        (false, _) => Screen::Onboard(Beat::Sky),
        (true, Some(Phase::Focusing)) => Screen::FocusRun,
        (true, Some(Phase::OnBreak)) => Screen::FocusDone,
        (true, _) if roll_due => Screen::FocusDone,
        (true, _) if !gifted => Screen::Onboard(Beat::Breathe), // closed between Who and Cast: the gift is still owed
        (true, _) => Screen::Main,
    }
}

/// Edit and Rig exist only on desktop; on mobile those events do nothing.
/// Leaving Pause or BankEmpty keeps the board; every level-end exit deals a new one.
pub fn next(screen: Screen, event: Event, desktop: bool) -> (Screen, Vec<Effect>) {
    use {Effect::*, Event::*, Screen::*};
    match (screen, event, desktop) {
        (Edit, ToggleEdit | EditorDone, true) => (Play, vec![NewPlay]),
        (Main | Play | Rig, ToggleEdit, true) => (Edit, vec![]),
        (Main | Play, ToggleRig, true) => (Rig, vec![]),
        (Rig, ToggleRig, true) => (Main, vec![]),
        (Main | Play, ToggleGallery, true) => (Gallery, vec![]),
        (Gallery, ToggleGallery, true) => (Main, vec![]),
        (Play, ToggleStats, _) => (Stats { from_settings: false }, vec![]),
        (Settings, OpenStats, _) => (Stats { from_settings: true }, vec![]),
        (Stats { from_settings }, ToggleStats | Back, _) => (if from_settings { Settings } else { Play }, vec![]),
        (Play, BankRanOut, _) => (BankEmpty, vec![]),
        (BankEmpty, BankRefilled, _) => (Play, vec![]),
        (BankEmpty | Pause | FocusDone | Reunion, Garden, _) => (GardenPlace, vec![]),
        (Main | FocusDone | Onboard(Beat::Cast) | BreakOver | Home, OpenLevel, _) => (LevelStart, vec![]),
        (Main | GardenPlace | BankEmpty | FocusDone | BreakOver, OpenFocus, _) => (FocusSetup, vec![]),
        (Main | Bloom | FocusDone, OpenPot, _) => (GardenPlace, vec![]), // planting is the Garden's seed tray (#656); Bloom's "Plant a seed" when every cup is empty (#258)
        (Main | FocusSetup, OpenSeal, _) => (FocusDone, vec![]),
        // the won board is done with, so planting moves on to the next level
        (Win, OpenPot, _) => (GardenPlace, vec![Effect::NewLevel]),
        (Win, OpenCaves, _) => (CavesPlace, vec![Effect::NewLevel]),
        // the next-step plate (#904) leads Win to the other places the same way
        (Win, OpenKitchen | OpenBarn | OpenFeed | OpenPotBloom(_), _) => (match event { OpenKitchen => KitchenPlace, OpenBarn => BarnPlace, OpenFeed => Feed, _ => Bloom }, vec![Effect::NewLevel]),
        // an empty bank: Win's main plate is the focus (#981)
        (Win, OpenFocus, _) => (FocusSetup, vec![Effect::NewLevel]),
        (Main | Bloom | FocusDone | GardenPlace | CavesPlace | KitchenPlace, OpenFeed, _) => (Feed, vec![]),
        (Main, OpenHouse, _) => (House, vec![]),
        (Main, OpenMap, _) => (Map, vec![]),
        (Map | Feed, OpenGarden, _) => (GardenPlace, vec![]),
        (Main | FocusDone | Map | Journal, OpenBarn, _) => (BarnPlace, vec![]),
        (Main | FocusDone | Map | Journal, OpenCaves, _) => (CavesPlace, vec![]),
        (Main | FocusDone | House | Journal | BarnPlace, OpenKitchen, _) => (KitchenPlace, vec![]),
        (House, OpenWardrobe, _) => (Wardrobe, vec![]),
        (House, OpenRecords, _) => (Records, vec![]),
        (GardenPlace, OpenHerbarium, _) => (Herbarium, vec![]),
        (Main, OpenJournal, _) => (Journal, vec![]),
        (Main | GardenPlace | FocusDone, OpenPotBloom(_), _) => (Bloom, vec![]),
        (FocusSetup, OpenApps, _) => (Apps { from_settings: false }, vec![]),
        (Settings, OpenApps, _) => (Apps { from_settings: true }, vec![]),
        (Settings | FocusSetup, OpenBodyCharms, _) => (BodyCharms, vec![]),
        (BodyCharms, Back, _) => (Settings, vec![]),
        (Apps { from_settings }, Back, _) => (if from_settings { Settings } else { FocusSetup }, vec![]),
        (FocusSetup, Begin, _) => (FocusRun, vec![]),
        (Main | Settings | BodyCharms | Apps { .. } | FocusRun | House | Map | GardenPlace | BarnPlace | CavesPlace | KitchenPlace | Wardrobe | Records | Bloom | Feed | Herbarium | Journal, EndEarly, _) => (FocusDone, vec![]),
        (FocusDone, OpenBloom, _) => (Bloom, vec![]),
        (Settings, OpenCreate, _) => (Create, vec![]),
        (Create, Meet | Back, _) => (Settings, vec![]),
        // the story only goes forward; Who's tick is the Meet
        (SaveUnreadable, Onward, _) => (Onboard(Beat::Sky), vec![]),
        (Onboard(b), Onward | Meet, _) => (Onboard(b.next()), vec![]),
        // a place goes back to the House or the Map that holds it (#578)
        (GardenPlace | BarnPlace | CavesPlace, Back, _) => (Map, vec![]),
        (KitchenPlace | Wardrobe | Records, Back, _) => (House, vec![]),
        (FocusSetup | FocusRun | FocusDone | House | Map | Bloom | Feed | Herbarium | Journal | Reunion | Home, Back, _) => (Main, vec![]),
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
        (Win, Garden, _) => (GardenPlace, vec![Effect::NewLevel]), // the stop nudge's garden plate (#107)
        (Win, Back, _) => (Main, vec![Effect::NewLevel]), // the castle locket goes home (#955)
        // the lost board is done with, so the next visit starts fresh
        (OutOfMoves, Garden, _) => (GardenPlace, vec![NewPlay]),
        // every screen but Main has a way home (#1031); the board is given up as Restart does
        (Pause | OutOfMoves | BankEmpty, Back, _) => (Main, vec![NewPlay]),
        _ => (screen, vec![]),
    }
}

/// `next` while a focus session may be running: during focus the match-3 is locked, so Play
/// (Main's Play locket, FocusDone, first launch's Cast) stays put and the Focus locket goes back to the running session.
/// The locket always opens FocusSetup; an unbroken seal is reached by its own dot (`OpenSeal`, #259).
/// `resting` is the break after the cast (#301): the board stays shut until the welcome-back spell, never a Play tap.
pub fn route(screen: Screen, event: Event, desktop: bool, play_locked: bool, resting: bool) -> (Screen, Vec<Effect>) {
    match (screen, event, play_locked) {
        (_, Event::OpenLevel, true) => (screen, vec![]),
        (Screen::Main | Screen::FocusDone, Event::OpenLevel, _) if resting => (screen, vec![]),
        (Screen::Edit, Event::ToggleEdit | Event::EditorDone, true) => (Screen::Main, vec![Effect::NewPlay]), // leaving the desktop editor mustn't open Play (#70); NewPlay loads the edited level
        (Screen::Main | Screen::GardenPlace, Event::OpenFocus, true) => (Screen::FocusRun, vec![]),
        _ => next(screen, event, desktop),
    }
}

/// Whether the welcome-back level and BreakOver's "one more level" are over: LevelStart's Back leaves the board unplayed,
/// and a new focus session starts fresh (#798). A `touched` board left from LevelStart is still the gift, kept for Resume.
pub fn gift_ends(from: Screen, to: Screen, touched: bool) -> bool {
    matches!((from, to), (Screen::FocusSetup, Screen::FocusRun)) || (from, to, touched) == (Screen::LevelStart, Screen::Main, false)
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

/// How a screen comes in and goes out (#90). Play is the popups' backdrop and Edit and Rig are desktop tools, so they cut.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Motion {
    Cut,
    /// Springs up with a little overshoot while its scrim fades.
    Popup,
    /// Win (#359): a popup whose frame catches the lights rising off the board, then each result stamps in (see `win_part_at`).
    Burst,
    /// Slides up from the bottom.
    Sheet,
    /// A quick fade and a slight rise: the reduced-motion page change.
    Page,
    /// The constellation (#357): parts fold into stars and bloom one by one (see `part`).
    Stars,
}

impl Screen {
    pub fn motion(self) -> Motion {
        use Screen::*;
        match self {
            Play | Edit | Rig => Motion::Cut,
            LevelStart | Pause | BankEmpty | OutOfMoves => Motion::Popup,
            Win => Motion::Burst,
            Feed => Motion::Sheet,
            _ if reduced() => Motion::Page,
            _ => Motion::Stars,
        }
    }
}

static REDUCED: Local<bool> = Local::new(false);
static ARRIVAL: Local<(f32, bool)> = Local::new((f32::INFINITY, false));
static POPUP: Local<bool> = Local::new(false);
static WIN: Local<bool> = Local::new(false);
/// The current popup is Win (#359): its parts follow `win_part_at`.
pub fn set_win(on: bool) {
    WIN.set(on);
}
pub fn win_on() -> bool {
    WIN.get()
}
/// The current screen is a popup (#358): its parts follow `pop_part_at`, not the page change's bloom.
pub fn set_popup(on: bool) {
    POPUP.set(on);
}
pub fn popup() -> bool {
    POPUP.get()
}
/// The reduced-motion setting (`Save::calm`): pages fade and rise as before instead of folding into stars.
pub fn set_reduced(on: bool) {
    REDUCED.set(on);
}
pub fn reduced() -> bool {
    REDUCED.get()
}
/// Where the current screen is in its page change: seconds since it came in (or since its exit began when leaving).
/// Infinite means settled.
pub fn set_arrival(since: f32, leaving: bool) {
    ARRIVAL.set((since, leaving));
}
pub fn arrival() -> (f32, bool) {
    ARRIVAL.get()
}

/// Seconds the old screen's parts take to fade out, and from the new screen's start to when its last star is gone.
/// The 0.6 s fits 7 parts (part 6's thread ends at 0.64 s); the Journal caps at `4 + n.min(3)`, so a screen with more would be cut off.
pub const PART_EXIT: f32 = 0.2;
pub const PART_ARRIVE: f32 = 0.6;

/// How a part is drawn mid page change: opaque 0..1, size about its own centre, a rise in mockup px, and how much of
/// its star border is threaded (0..1, from top-centre both ways).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Part {
    pub alpha: f32,
    pub scale: f32,
    pub dy: f32,
    pub trace: f32,
}
const PART_SETTLED: Part = Part { alpha: 1.0, scale: 1.0, dy: 0.0, trace: 1.0 };

pub fn win(s: f32, a: f32, d: f32) -> f32 {
    ((s - a) / d).clamp(0.0, 1.0)
}
pub fn out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}
pub fn in_out(x: f32) -> f32 {
    if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
}
/// When part `i` starts to bloom, seconds into the new screen (the change's clock less the exit): top to bottom, 0.04 s apart.
fn bloom_at(i: usize) -> f32 {
    0.28 + 0.04 * i as f32 - PART_EXIT
}
/// Part `i`'s arrival `since` seconds in. Leaving, every part fades and shrinks to 88% together; coming in,
/// parts bloom in order: alpha ease-out, a small overshoot in size, a 6 px rise, and the border thread.
pub fn part_at(since: f32, leaving: bool, i: usize) -> Part {
    if since.is_infinite() {
        return PART_SETTLED;
    }
    if leaving {
        let po = win(since, 0.0, PART_EXIT);
        return Part { alpha: 1.0 - out(po), scale: 1.0 - 0.12 * po, ..PART_SETTLED };
    }
    let (st, q) = (bloom_at(i), win(since, bloom_at(i), 0.26));
    Part { alpha: out(q), scale: 0.92 + 0.08 * back(q), dy: 6.0 * (1.0 - out(q)), trace: out(win(since, st, 0.32)) }
}
/// A popup part's start, seconds into the popup (#358): the panel (part 0) threads first, the rest come in turn.
fn pop_start(i: usize) -> f32 {
    0.3 + 0.045 * i as f32
}
/// Popup part `i` `since` seconds in. Part 0 is the panel: its border threads out from top-centre and back. The rest fade
/// and rise in turn; a `goal` pops from nothing with an overshoot instead. Lengths are mockup px (the mock's 216 px
/// canvas is 1.8x smaller).
pub fn pop_part_at(since: f32, leaving: bool, i: usize, goal: bool) -> Part {
    if since.is_infinite() {
        return PART_SETTLED;
    }
    if leaving {
        let f = out(win(since, 0.0, 0.1));
        return if i == 0 { Part { trace: 1.0 - in_out(win(since, 0.05, 0.22)), ..PART_SETTLED } } else { Part { alpha: 1.0 - f, dy: -4.0 * 1.8 * f, ..PART_SETTLED } };
    }
    if i == 0 {
        return Part { trace: in_out(win(since, 0.1, 0.28)), ..PART_SETTLED };
    }
    let q = win(since, pop_start(i), 0.22);
    if goal {
        return Part { alpha: (q * 3.0).min(1.0), scale: back(q), ..PART_SETTLED };
    }
    Part { alpha: out(q), dy: 8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED }
}
/// Win's parts (#359): 0 the frame, 1 the title, 2..=5 the loot stamping in, 6 the road, 7 the button and lockets, 8 the rest
/// (settled until it leaves). Starts in seconds, from the mock; lengths are mockup px (the mock's canvas is 1.8x smaller).
fn win_start(i: usize) -> f32 {
    match i {
        0 => 0.36,
        1 => 0.55,
        2..=5 => 0.72 + 0.16 * (i - 2) as f32,
        6 => 1.25,
        _ => 1.3,
    }
}
pub fn win_part_at(since: f32, leaving: bool, i: usize) -> Part {
    if leaving {
        return pop_part_at(since, true, i, false);
    }
    if since.is_infinite() || i > 7 {
        return PART_SETTLED;
    }
    let q = win(since, win_start(i), [0.26, 0.22, 0.2, 0.2, 0.2, 0.2, 0.22, 0.22][i]);
    match i {
        0 => Part { trace: in_out(q), ..PART_SETTLED },
        1 => Part { alpha: out(q), dy: -8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
        2..=5 => Part { alpha: out(q), scale: 1.0 + 0.9 * (1.0 - out(q)), ..PART_SETTLED },
        6 => Part { alpha: out(q), dy: 6.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
        _ => Part { alpha: out(q), dy: 8.0 * 1.8 * (1.0 - out(q)), ..PART_SETTLED },
    }
}
fn start(i: usize) -> f32 {
    if WIN.get() { win_start(i) } else { pop_start(i) }
}
/// How far a popup goal's expanding ring has gone (0..1, 0 before and after), and the button's shine sweep (0..1).
pub fn pop_ring(since: f32, leaving: bool, i: usize) -> f32 {
    if leaving {
        return 0.0;
    }
    let q = win(since, start(i), 0.22);
    if q < 1.0 { q } else { 0.0 }
}
pub fn pop_shine(since: f32, i: usize) -> f32 {
    win(since, start(i) + 0.22, 0.28)
}
/// Part `i` of the current screen (see `set_arrival`); a popup's `goal` pops instead of rising.
pub fn part_kind(i: usize, goal: bool) -> Part {
    let (since, leaving) = ARRIVAL.get();
    match (POPUP.get(), WIN.get()) {
        (true, true) => win_part_at(since, leaving, i),
        (true, false) => pop_part_at(since, leaving, i, goal),
        _ => part_at(since, leaving, i),
    }
}
/// Part `i` takes taps once it has bloomed (a popup's, once it has landed).
pub fn part_live(i: usize) -> bool {
    let (since, leaving) = ARRIVAL.get();
    let at = if POPUP.get() { start(i) + 0.22 } else { bloom_at(i) + 0.26 };
    !leaving && since >= at
}
/// Star `i`: how far along its flight from the old part to the new one (0..1), and its opacity. `fresh` stars (no old
/// part of their own) fade in where they start.
pub fn star_at(since: f32, leaving: bool, i: usize, fresh: bool) -> (f32, f32) {
    if leaving {
        return (0.0, win(since, 0.0, 0.1));
    }
    let a = 1.0 - win(since, bloom_at(i) + 0.12, 0.15);
    // the flight starts 0.08 s into the change, inside the exit, but its target is unknown until the new screen draws:
    // early stars start then and still land on the change's clock
    let land = 0.08 + 0.025 * i as f32 + 0.24 - PART_EXIT;
    let start = (land - 0.24).max(0.0);
    (in_out(win(since, start, land - start)), if fresh { a.min(win(since, 0.0, 0.1)) } else { a })
}

impl Motion {
    /// Seconds an entrance takes.
    pub fn enter(self) -> f32 {
        match self {
            Motion::Cut => 0.0,
            Motion::Page => 0.25,
            Motion::Stars => PART_ARRIVE,
            Motion::Burst if !reduced() => 1.55,
            Motion::Popup if !reduced() => 1.0,
            Motion::Popup | Motion::Burst | Motion::Sheet => 0.3,
        }
    }
    /// Seconds an exit takes: shorter than the entrance.
    pub fn exit(self) -> f32 {
        match self {
            Motion::Cut => 0.0,
            Motion::Stars => PART_EXIT,
            Motion::Popup | Motion::Burst if !reduced() => 0.4,
            _ => 0.15,
        }
    }
}

/// How a screen is drawn mid-transition.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    /// About the screen centre.
    pub scale: f32,
    /// Downward shift, in screen heights.
    pub rise: f32,
    /// How opaque the popup scrims are.
    pub scrim: f32,
    /// How much a dark veil covers the screen.
    pub veil: f32,
    /// How opaque the popup layer is (what `stage::layer` applies); 0 when an exit ends, so nothing cuts out.
    pub alpha: f32,
}

pub const SETTLED: Shown = Shown { scale: 1.0, rise: 0.0, scrim: 1.0, veil: 0.0, alpha: 1.0 };

/// Ease-out with overshoot (CSS's easeOutBack, a little springier).
fn back(x: f32) -> f32 {
    let (c, y) = (2.5, x - 1.0);
    1.0 + (c + 1.0) * y * y * y + c * y * y
}

/// The screen `t` seconds into its entrance, or into its exit when `leaving`.
/// `from_page`: the screen before left on a dark veil (a page or sheet), so a popup lifts that veil instead of flashing the bare board.
pub fn shown(m: Motion, t: f32, leaving: bool, from_page: bool) -> Shown {
    use Motion::*;
    let d = if leaving { m.exit() } else { m.enter() };
    if d == 0.0 || m == Stars {
        return SETTLED;
    }
    let x = (t / d).clamp(0.0, 1.0);
    if leaving {
        let e = x * x;
        return match m {
            // the constellation popup's parts and thread fade themselves (see `pop_part_at`); its layer fades last as a net
            Popup | Burst if !reduced() => Shown { scrim: 1.0 - win(t, 0.08, 0.3), alpha: 1.0 - win(t, 0.28, 0.12), ..SETTLED },
            Popup | Burst => Shown { scrim: 1.0 - x, alpha: 1.0 - x, ..SETTLED },
            Sheet => Shown { rise: 0.5 * e, veil: x, ..SETTLED },
            _ => Shown { rise: -0.02 * e, veil: x, ..SETTLED },
        };
    }
    let out = 1.0 - (1.0 - x).powi(3);
    match m {
        Popup | Burst => {
            let o = if reduced() { out } else { 1.0 - (1.0 - win(t, 0.0, 0.3)).powi(3) };
            Shown { scrim: o, veil: if from_page { 1.0 - o } else { 0.0 }, alpha: if reduced() { o } else { 1.0 }, ..SETTLED }
        }
        Sheet => Shown { rise: 1.0 - out, veil: 1.0 - out, ..SETTLED },
        _ => Shown { rise: 0.04 * (1.0 - out), veil: 1.0 - out, ..SETTLED },
    }
}

/// Taps are ignored while a screen is leaving or still coming in, so a fast tap can't land on the wrong one.
/// A Stars screen, or a popup that isn't reduced, takes taps while it arrives, part by part (`part_live`), so only its exit holds them.
pub fn busy(screen: Screen, since: f32, leaving: bool) -> bool {
    let parts = match screen.motion() {
        Motion::Stars => true,
        Motion::Popup | Motion::Burst => !reduced(),
        _ => false,
    };
    leaving || (since < screen.motion().enter() && !parts)
}

/// The screen flow between frames: seconds since the screen came in, or since its exit began while `going` holds the route it waits on.
pub struct Flow {
    pub since: f32,
    pub going: Option<(Screen, Vec<Effect>)>,
    /// The screen came in from a page or sheet (see `shown`).
    pub from_page: bool,
}

impl Flow {
    pub const fn new() -> Flow {
        Flow { since: 0.0, going: None, from_page: false }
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
        let held = mode == Screen::GardenPlace && crate::screens::garden::busy(); // a harvest moment or sweep plays out first (#719)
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
        // Main is home, Play exits via Pause, the story (Onboard, SaveUnreadable) only goes forward, and the dev screens are desktop only
        let all = [
            LevelStart, Pause, Win, OutOfMoves, Settings, BodyCharms, Stats { from_settings: false }, Stats { from_settings: true },
            BankEmpty, FocusSetup, Apps { from_settings: false }, Apps { from_settings: true }, FocusRun, FocusDone,
            Bloom, Feed, Herbarium, GardenPlace, BarnPlace, CavesPlace, KitchenPlace, House, Wardrobe, Records, Map, Journal,
            Reunion, Create, BreakOver, Home,
        ];
        for s in all {
            assert_ne!(route(s, Event::Back, false, false, false).0, s, "{s:?} traps her");
        }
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
    fn b_toggles_rig_preview_back_to_main() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Play, ToggleRig, true), (Rig, vec![]));
        assert_eq!(next(Main, ToggleRig, true), (Rig, vec![]));
        assert_eq!(next(Rig, ToggleRig, true), (Main, vec![]));
        assert_eq!(next(Rig, ToggleEdit, true), (Edit, vec![]));
        assert_eq!(next(Edit, ToggleRig, true), (Edit, vec![]));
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
        assert_eq!(next(Win, Garden, false), (GardenPlace, vec![Effect::NewLevel]), "the stop nudge's plain garden plate (#107)");
        assert_eq!(next(Win, OpenPot, false), (GardenPlace, vec![Effect::NewLevel]), "the stop nudge's seed-first garden plate (#1014)");
        assert_eq!(system_back(OutOfMoves), Some(Garden));
        assert_eq!(system_back(BankEmpty), Some(Garden));
        assert_eq!(next(Win, Back, false), (Main, vec![Effect::NewLevel]), "Win's castle locket goes home (#955)");
        assert_eq!(next(Win, OpenFocus, false), (FocusSetup, vec![Effect::NewLevel]), "an empty bank's focus plate (#981)");
        assert_eq!(next(Win, OpenKitchen, false), (KitchenPlace, vec![Effect::NewLevel]), "the next-step plate (#904)");
        assert_eq!(next(Win, OpenPotBloom(0), false), (Bloom, vec![Effect::NewLevel]));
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
        // paused: the editor and rig keys do nothing, and a stray event doesn't leave the pause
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
        for (ev, to) in [(OpenFocus, FocusSetup), (OpenFeed, Feed), (OpenHouse, House), (OpenMap, Map), (OpenJournal, Journal)] {
            assert_eq!(next(Main, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (Main, vec![]));
        }
        // the places live in the House and the Map (#578), and go back there
        for (from, ev, to) in [(Map, OpenGarden, GardenPlace), (Map, OpenBarn, BarnPlace), (Map, OpenCaves, CavesPlace), (House, OpenKitchen, KitchenPlace), (House, OpenWardrobe, Wardrobe), (House, OpenRecords, Records)] {
            assert_eq!(next(from, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (from, vec![]));
        }
        assert_eq!(next(Bloom, Back, false), (Main, vec![]));
        // the Garden opens the herbarium and the pantry's feeding, each back to Main
        for (ev, to) in [(OpenHerbarium, Herbarium), (OpenFeed, Feed)] {
            assert_eq!(next(GardenPlace, ev, false), (to, vec![]));
            assert_eq!(next(to, Back, false), (Main, vec![]));
        }
        // harvest goes on to feed her
        assert_eq!(next(Bloom, OpenFeed, false), (Feed, vec![]));
        assert_eq!(next(Reunion, Garden, false), (GardenPlace, vec![]));
        // the Garden opens Focus and a bloom's reveal
        assert_eq!(next(GardenPlace, OpenFocus, false), (FocusSetup, vec![]));
        assert_eq!(next(GardenPlace, OpenPotBloom(1), false), (Bloom, vec![]));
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
        assert_eq!(next(FocusSetup, OpenBodyCharms, false), (BodyCharms, vec![])); // its Back to FocusSetup is the opener stack's (garden::back_to)
        assert_eq!(next(FocusRun, EndEarly, false), (FocusDone, vec![]));
        // peek at the garden
        assert_eq!(next(FocusRun, Back, false), (Main, vec![]));
        assert_eq!(next(FocusDone, OpenBloom, false), (Bloom, vec![]));
        assert_eq!(next(Main, OpenPotBloom(2), false), (Bloom, vec![]));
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
        assert_eq!(first(false, false, true, None, false), Onboard(Beat::Sky));
        assert_eq!(first(false, true, true, None, false), Main);
    }

    #[test]
    fn an_unreadable_save_opens_its_card_first_then_onboarding() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first(true, true, true, None, false), SaveUnreadable, "even over a made Bumbleina");
        assert_eq!(next(SaveUnreadable, Onward, false), (Onboard(Beat::Sky), vec![]));
    }

    #[test]
    fn closed_between_who_and_cast_reopens_at_breathe() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first(false, true, false, None, false), Onboard(Beat::Breathe));
        assert_eq!(first(false, true, true, None, false), Main);
    }

    #[test]
    fn once_she_is_created_every_launch_opens_the_garden() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        assert_eq!(first(false, save.bumbleina.is_some(), save.gifted, None, save.roll_due()), Onboard(Beat::Sky));
        save.meet(Default::default());
        assert_eq!(next(Onboard(Beat::Who), Meet, false), (Onboard(Beat::Breathe), vec![]));
        save.starter_gift();
        assert_eq!(first(false, save.bumbleina.is_some(), save.gifted, None, save.roll_due()), Main);
        // and planting goes back to it
        assert_eq!(next(Main, OpenPot, false), (GardenPlace, vec![]));
    }

    #[test]
    fn a_tap_outside_a_sheet_is_back() {
        let _serial = crate::ui::local::serial();
        // the sheets send Back for it (#281), the same as their x; the mid-edit rule is tested in each sheet
        assert_eq!(next(Feed, Back, false), (Main, vec![]));
    }

    #[test]
    fn feed_and_the_barn_pantry_open_the_places_that_use_them() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Feed, OpenGarden, false), (GardenPlace, vec![]), "an empty pantry's grow-some plate (#969)");
        assert_eq!(next(BarnPlace, OpenKitchen, false), (KitchenPlace, vec![]), "the Barn's pantry cooks (#977)");
    }

    #[test]
    fn launch_reopens_a_running_session_but_create_comes_first() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::Phase::*;
        assert_eq!(first(false, true, true, Some(Focusing), false), FocusRun);
        assert_eq!(first(false, true, true, Some(OnBreak), false), FocusDone);
        assert_eq!(first(false, true, true, Some(Done), false), Main);
        // a save with a session but no Bumbleina (shouldn't exist) still makes her first
        assert_eq!(first(false, false, true, Some(Focusing), false), Onboard(Beat::Sky));
    }

    #[test]
    fn an_empty_bloom_can_plant() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next(Bloom, OpenPot, false), (GardenPlace, vec![]));
    }

    #[test]
    fn an_unbroken_seal_is_reachable_from_launch_and_the_wand() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::Phase::*;
        assert_eq!(first(false, true, true, Some(Done), true), FocusDone);
        assert_eq!(first(false, true, true, None, true), FocusDone);
        assert_eq!(first(false, true, true, Some(Focusing), true), FocusRun);
        assert_eq!(first(false, false, true, Some(Done), true), Onboard(Beat::Sky));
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
        let create = first(false, false, true, None, false);
        // the beats in order, Sky to Cast: each beat's tap moves on one, and Who's tick is the Meet
        let mut beats = vec![create];
        while let Onboard(b) = *beats.last().unwrap() {
            if b == Beat::Cast {
                break;
            }
            beats.push(next(Onboard(b), if b == Beat::Who { Meet } else { Onward }, false).0);
        }
        assert_eq!(beats, Beat::ALL.map(Onboard));
        assert_eq!(next(Onboard(Beat::Cast), Onward, false), (Onboard(Beat::Cast), vec![]), "Cast is the last beat");
        assert_eq!(next(Onboard(Beat::Cast), OpenLevel, false), (LevelStart, vec![]));
        assert_eq!(next(Onboard(Beat::Breathe), OpenLevel, false), (Onboard(Beat::Breathe), vec![]), "only Cast opens the level");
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
    fn edit_and_rig_are_unreachable_off_desktop() {
        let _serial = crate::ui::local::serial();
        for s in [Main, Play] {
            for e in [ToggleEdit, ToggleRig, EditorDone] {
                assert_eq!(next(s, e, false), (s, vec![]));
            }
        }
    }

    #[test]
    fn every_entrance_settles_and_every_exit_is_shorter() {
        let _serial = crate::ui::local::serial();
        for m in [Motion::Popup, Motion::Burst, Motion::Sheet, Motion::Page] {
            assert!(m.exit() < m.enter() && (m.enter() <= 0.35 || matches!(m, Motion::Popup | Motion::Burst)), "{m:?}");
            for from_page in [false, true] {
                assert_ne!(shown(m, 0.0, false, from_page), SETTLED, "{m:?} starts unsettled");
                let end = shown(m, m.enter(), false, from_page);
                assert!((end.scale - 1.0).abs() < 1e-4 && end.rise.abs() < 1e-4 && end.scrim == 1.0 && end.veil == 0.0, "{m:?}");
                assert_eq!(shown(m, 9.0, false, from_page), end);
            }
        }
        assert_eq!(shown(Motion::Cut, 0.0, false, true), SETTLED);
        assert_eq!(shown(Motion::Cut, 0.0, true, false), SETTLED);
    }

    #[test]
    fn popups_overshoot_and_exits_fade_out() {
        let _serial = crate::ui::local::serial();
        let peak = |m| (1..35).map(|i| shown(m, i as f32 * 0.01, false, false).scale).fold(0.0, f32::max);
        assert!(peak(Motion::Burst) == 1.0 && peak(Motion::Popup) == 1.0, "the popup's parts move; the card never springs");
        assert_eq!(shown(Motion::Popup, 0.4, true, false).scrim, 0.0);
        assert_eq!(shown(Motion::Page, 0.15, true, false).veil, 1.0);
        // a sheet starts a whole screen down
        assert_eq!(shown(Motion::Sheet, 0.0, false, false).rise, 1.0);
    }

    #[test]
    fn every_popup_and_burst_screen_fades_to_nothing_when_it_leaves() {
        let _serial = crate::ui::local::serial();
        for screen in [LevelStart, Pause, BankEmpty, OutOfMoves, Win] {
            for calm in [false, true] {
                set_reduced(calm);
                let m = screen.motion();
                assert!(matches!(m, Motion::Popup | Motion::Burst), "{screen:?}");
                let alpha = |t| shown(m, t, true, false).alpha;
                assert_eq!(alpha(0.0), 1.0, "{screen:?} starts opaque");
                assert_eq!(alpha(m.exit()), 0.0, "{screen:?} calm={calm} is clear at the end of its exit");
                assert!((0..=20).map(|i| alpha(m.exit() * i as f32 / 20.0)).collect::<Vec<_>>().windows(2).all(|w| w[0] >= w[1]));
                assert_eq!(shown(m, m.enter(), false, false).alpha, 1.0);
            }
        }
        set_reduced(false);
    }

    #[test]
    fn popup_parts_thread_then_arrive_in_turn_and_play_lands_by_a_second() {
        let _serial = crate::ui::local::serial();
        set_popup(true);
        let at = |s: f32, i, goal| pop_part_at(s, false, i, goal);
        // the star is the thread's start; the frame is whole by 0.38 s
        assert_eq!((at(0.0, 0, false).trace, at(0.38, 0, false).trace), (0.0, 1.0));
        assert_eq!(at(0.0, 3, false).alpha, 0.0);
        assert_eq!(at(1.0, 9, false), PART_SETTLED);
        // a goal pops from nothing with an overshoot
        assert_eq!(at(pop_start(3), 3, true).scale, 0.0);
        assert!((1..22).any(|j| at(pop_start(3) + 0.01 * j as f32, 3, true).scale > 1.0));
        // out: the contents lift and fade by 0.1 s, the frame un-threads by 0.27 s
        assert_eq!((pop_part_at(0.1, true, 4, false).alpha, pop_part_at(0.27, true, 0, false).trace), (0.0, 0.0));
        assert!(pop_ring(pop_start(3) + 0.1, false, 3) > 0.0 && pop_ring(pop_start(3) + 0.1, true, 3) == 0.0, "no ring while leaving");
        // taps: a button takes them once it has landed (~0.75 s for the 6th), never while leaving
        set_arrival(pop_start(6) + 0.22, false);
        assert!(part_live(6) && pop_start(6) + 0.22 < 0.8 && !part_live(7));
        set_arrival(0.5, true);
        assert!(!part_live(0));
        set_arrival(f32::INFINITY, false);
        set_popup(false);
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
    fn parts_bloom_top_to_bottom_and_take_taps_once_landed() {
        let _serial = crate::ui::local::serial();
        let at = |s: f32, i| {
            set_arrival(s, false);
            part_kind(i, false)
        };
        for i in 0..6 {
            assert_eq!(at(0.0, i).alpha, 0.0, "part {i} waits for its turn");
            assert_eq!(at(PART_ARRIVE, i), PART_SETTLED, "part {i} is settled when the arrival ends");
        }
        for s in [0.2, 0.3, 0.4, 0.5] {
            let a: Vec<f32> = (0..6).map(|i| at(s, i).alpha).collect();
            assert!(a.windows(2).all(|w| w[0] >= w[1]), "{s}: {a:?}");
        }
        // star i lands 0.32 + 0.025i s into the change, the exit's 0.2 s included
        for i in 0..8 {
            let land = 0.12 + 0.025 * i as f32;
            assert_eq!((star_at(0.0, false, i, false).0, star_at(land, false, i, false).0), (0.0, 1.0), "star {i}");
        }
        // a part takes taps from the end of its bloom; the next one a beat later
        set_arrival(bloom_at(0) + 0.26, false);
        assert!(part_live(0) && !part_live(1));
        set_arrival(0.0, false);
        assert!(!part_live(0));
        // leaving, every part fades out and shrinks to 88%, and holds no taps
        set_arrival(PART_EXIT, true);
        assert_eq!((part_kind(0, false).alpha, part_kind(3, false).scale), (0.0, 0.88));
        assert!(!part_live(0));
        set_arrival(f32::INFINITY, false);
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
        set_reduced(true);
        assert_eq!(Main.motion(), Motion::Page);
        set_reduced(false);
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
        save.open(T0);
        save.open(T0 + 4 * 86_400);
        // the launch lands on Main and the reunion comes in over it, as main.rs computes the card
        let due = || save.reunion.due.then_some(Reunion);
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, first(false, true, true, None, false), vec![], due()), vec![(Reunion, vec![])]);
        assert!(save.reunion.seen()); // the screen calls this as it draws
        let mut f = Flow::new();
        f.since = 1.0;
        assert_eq!(run(&mut f, Reunion, vec![Garden], None), vec![(GardenPlace, vec![])]);
        // a relaunch an hour later stays on Main
        save.open(T0 + 4 * 86_400 + 3600);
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
    fn one_more_level_starts_on_the_first_tap() {
        let _serial = crate::ui::local::serial();
        // the tap sets one_more, so the due card computed after the draw is gone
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
    fn win_lands_its_results_in_turn_and_the_button_by_1_52_s() {
        let _serial = crate::ui::local::serial();
        let at = |s: f32, i| win_part_at(s, false, i);
        assert_eq!((at(0.36, 0).trace, at(0.62, 0).trace), (0.0, 1.0));
        assert_eq!(at(0.72, 2).scale, 1.9);
        assert!(at(0.9, 3).alpha > 0.0 && at(0.9, 3).scale > 1.0 && at(0.9, 4).alpha == 0.0);
        assert_eq!(at(1.6, 7), PART_SETTLED);
        set_popup(true);
        set_win(true);
        set_arrival(1.4, false);
        assert!(!part_live(7));
        set_arrival(1.53, false);
        assert!(part_live(7));
        set_arrival(f32::INFINITY, false);
        set_win(false);
        set_popup(false);
    }

    #[test]
    fn the_stop_nudge_waits_to_land() {
        let _serial = crate::ui::local::serial();
        // OutOfMoves doesn't hold taps, so the nudge's buttons wait on its own part
        assert!(!busy(OutOfMoves, 0.1, false));
        set_popup(true);
        set_arrival(0.1, false);
        assert!(!part_live(crate::screens::stop_nudge::PART));
        set_arrival(f32::INFINITY, false);
        assert!(part_live(crate::screens::stop_nudge::PART));
        set_popup(false);
    }

    #[test]
    fn taps_wait_out_the_transition() {
        let _serial = crate::ui::local::serial();
        // Win's parts take taps as they land too (#359)
        assert!(!busy(Win, 0.1, false) && busy(Win, 0.1, true));
        // a popup's parts take taps one by one as they land (`part_live`), so only its calm version waits
        assert!(!busy(Pause, 0.1, false));
        set_reduced(true);
        assert!(busy(Pause, 0.1, false) && !busy(Pause, 0.31, false));
        set_reduced(false);
        assert!(busy(Main, 5.0, true));
        // the board under the popups takes taps at once
        assert!(!busy(Play, 0.0, false));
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
        assert_eq!(route(Onboard(Beat::Cast), OpenLevel, false, focusing, false), (Onboard(Beat::Cast), vec![]));
        // the wand goes back to the running session; garden, herbarium and journal stay open
        assert_eq!(route(Main, OpenFocus, false, focusing, false), (FocusRun, vec![]));
        for (ev, to) in [(OpenPot, GardenPlace), (OpenJournal, Journal)] {
            assert_eq!(route(Main, ev, false, focusing, false), (to, vec![]));
        }
        assert_eq!(route(Map, OpenGarden, false, focusing, false), (GardenPlace, vec![]));
        assert_eq!(route(FocusRun, Back, false, focusing, false), (Main, vec![]));
        // the break opens Play before the cast, from FocusDone and from Main; resting after it, only the welcome-back spell does (#798)
        let on_break = s.play_locked(t0 + 25 * 60);
        assert_eq!(route(FocusDone, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenLevel, false, on_break, false), (LevelStart, vec![]));
        assert_eq!(route(FocusDone, OpenLevel, false, on_break, true), (FocusDone, vec![]));
        assert_eq!(route(Main, OpenLevel, false, on_break, true), (Main, vec![]));
        assert_eq!(route(BreakOver, OpenLevel, false, on_break, true), (LevelStart, vec![]));
        assert_eq!(route(Main, OpenFocus, false, on_break, true), (FocusSetup, vec![]));
        assert!(gift_ends(LevelStart, Main, false) && gift_ends(FocusSetup, FocusRun, true) && !gift_ends(LevelStart, Play, false));
        assert!(!gift_ends(LevelStart, Main, true)); // a played gift board kept from Pause → Garden → Play stays free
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
