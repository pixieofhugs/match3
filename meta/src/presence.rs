//! One answer to "is she on the phone?" (#1645), from every signal at once. Pure: the app reads the signals (screen state,
//! which app is in front, the accelerometer) and `Session::note` stores the answer as spans, so a sleep, a kill or an
//! install can't change the outcome. The `Why` stays on every span so face-down-only time can be counted later (#1659).
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The game is in front and she isn't holding it face-down.
    Game,
    /// The screen is on in another app.
    App,
    /// The game is in front, held face-down.
    FaceDown,
    /// The OS says the screen is off.
    ScreenSleep,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Presence {
    On(Why),
    Off(Why),
    /// No record (the process was dead, no usage access, no log). Counts as off the phone: the break counts and focus pays.
    Unknown,
}

/// A snapshot of the signals.
#[derive(Clone, Copy, Debug)]
pub struct Sig {
    /// Is the screen interactive; None when nothing says.
    pub screen: Option<bool>,
    /// The game is in front.
    pub game_front: bool,
    /// Held face-down (the accelerometer's 1.5 s hold, with no touch).
    pub face_down: bool,
}

/// The five-row table of #1645: the OS screen state wins, then another app in front, then the sensor.
pub fn presence(s: Sig) -> Presence {
    match s.screen {
        None => Presence::Unknown,
        Some(false) => Presence::Off(Why::ScreenSleep),
        Some(true) if !s.game_front => Presence::On(Why::App),
        Some(true) if s.face_down => Presence::Off(Why::FaceDown),
        Some(true) => Presence::On(Why::Game),
    }
}

impl Presence {
    pub fn is_on(self) -> bool {
        matches!(self, Presence::On(_))
    }

    /// The log line's fields, e.g. `on why=game`.
    pub fn line(self) -> String {
        let why = |w: Why| match w {
            Why::Game => "game",
            Why::App => "app",
            Why::FaceDown => "face_down",
            Why::ScreenSleep => "screen_sleep",
        };
        match self {
            Presence::On(w) => format!("on why={}", why(w)),
            Presence::Off(w) => format!("off why={}", why(w)),
            Presence::Unknown => "unknown why=no_log".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(screen: Option<bool>, game_front: bool, face_down: bool) -> Presence {
        presence(Sig { screen, game_front, face_down })
    }

    #[test]
    fn the_five_rows() {
        assert_eq!(sig(Some(false), true, true), Presence::Off(Why::ScreenSleep), "1: the OS wins over the sensor (#1639)");
        assert_eq!(sig(Some(false), false, false), Presence::Off(Why::ScreenSleep));
        assert_eq!(sig(Some(true), false, true), Presence::On(Why::App), "2");
        assert_eq!(sig(Some(true), true, true), Presence::Off(Why::FaceDown), "3");
        assert_eq!(sig(Some(true), true, false), Presence::On(Why::Game), "4");
        assert_eq!(sig(None, true, true), Presence::Unknown, "5");
        assert_eq!(Presence::Off(Why::ScreenSleep).line(), "off why=screen_sleep");
    }
}
