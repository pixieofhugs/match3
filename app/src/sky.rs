//! The weather nudge's app side (#1473): the once-a-day forecast, the one-time ask, the Settings switch.
//! Free now; a paid candidate for commercial mode (Open-Meteo's free API is non-commercial only).
use crate::platform;
use crate::store::Store;
use crate::ui::local::Local;
use coven_meta::body_charm::Glyph;
use coven_meta::weather::is_nice;
use coven_meta::{bonus, Save};

/// A forecast is in flight, so a slow phone isn't asked twice.
static FETCHING: Local<bool> = Local::new(false);

/// Daytime, local: when Bumbleina may ask about the sky.
const DAY_HOURS: std::ops::Range<u64> = 8..18;

/// Once a frame: sets whether today is nice, starts the day's forecast when due, files it when it lands, and turns the
/// nudge back off if the OS location prompt was refused.
pub fn tick(save: &mut Save, store: &Store, now: u64, off: i32) {
    let day = bonus::day(now, off);
    save.body_charms.sunny = save.weather.nice_today(day);
    if !save.weather.on || platform::location_asking() {
        return;
    }
    if !platform::location_granted() {
        save.weather.on = false; // denied: the nudge stays off until Settings turns it on
        store.write(save);
        return;
    }
    if save.weather.fetch_due(day) && !FETCHING.replace(true) {
        platform::weather_fetch();
    }
    if let Some(r) = FETCHING.get().then(platform::weather_poll).flatten() {
        FETCHING.set(false);
        let nice = r.split_once(',').and_then(|(t, p)| Some(is_nice(t.parse().ok()?, p.parse().ok()?))).unwrap_or(false);
        save.weather.record(day, nice);
        store.write(save);
        save.body_charms.sunny = save.weather.nice_today(day);
    }
}

/// Bumbleina asks once: "go outside" is on this session's break list, it is daytime, and she hasn't asked before.
pub fn ask_due(save: &Save, now: u64, off: i32) -> bool {
    let hour = (now as i64 + off as i64).rem_euclid(86_400) as u64 / 3600;
    !save.weather.asked && DAY_HOURS.contains(&hour) && save.session_charms(now, off).iter().any(|c| c.glyph == Glyph::Sun)
}

/// The yes / not now answer, and Settings' switch. Yes (or on) asks the OS for coarse location.
pub fn answer(save: &mut Save, store: &Store, yes: bool) {
    save.weather.asked = true;
    save.weather.on = yes;
    if yes && !platform::location_granted() {
        platform::request_location();
    }
    store.write(save);
}

#[cfg(test)]
mod tests {
    use super::*;

    // 12:00 UTC on some day, so the offset alone moves the local hour
    const NOON: u64 = 20_000 * 86_400 + 12 * 3600;

    fn with_sun() -> Save {
        let mut save = Save::new();
        save.body_charms.garland = vec![coven_meta::body_charm::BodyCharm::new("go outside", Glyph::Sun, 2)];
        save
    }

    #[test]
    fn she_asks_only_in_the_local_daytime_with_go_outside_listed_and_never_twice() {
        let _serial = crate::ui::local::serial();
        let mut save = with_sun();
        let at = |h: i64, m: i64, off: i32| (NOON as i64 - 12 * 3600 + h * 3600 + m * 60 - off as i64) as u64;
        for off in [3600 * 5, -3600 * 7] {
            assert!(!ask_due(&save, at(7, 59, off), off));
            assert!(ask_due(&save, at(8, 0, off), off));
            assert!(ask_due(&save, at(17, 59, off), off));
            assert!(!ask_due(&save, at(18, 0, off), off));
        }
        save.body_charms.garland.clear();
        assert!(!ask_due(&save, NOON, 0), "no Sun glyph on the session list");
        save = with_sun();
        save.weather.asked = true;
        assert!(!ask_due(&save, NOON, 0));
    }

    #[test]
    fn tick_fetches_only_while_the_nudge_is_on() {
        let _serial = crate::ui::local::serial();
        let store = Store::open_in(None).0;
        let mut save = Save::new();
        FETCHING.set(false);
        save.weather.on = false;
        tick(&mut save, &store, NOON, 0);
        assert!(!FETCHING.get() && platform::weather_poll().is_none(), "off: no fetch");
        save.weather.on = true;
        tick(&mut save, &store, NOON, 0);
        assert!(!FETCHING.get() && !save.weather.fetch_due(bonus::day(NOON, 0)), "on: the day's call is made and filed");
    }

    #[test]
    fn a_refused_prompt_turns_the_nudge_off_and_a_prompt_in_view_waits() {
        let _serial = crate::ui::local::serial();
        let store = Store::open_in(None).0;
        let mut save = Save::new();
        FETCHING.set(false);
        save.weather.on = true;
        platform::FAKE_ASKING.set(true);
        tick(&mut save, &store, NOON, 0);
        assert!(save.weather.on && !FETCHING.get(), "prompt up: no fetch, no verdict on the answer yet");
        platform::FAKE_ASKING.set(false);
        platform::FAKE_LOCATION.set(Some(false));
        tick(&mut save, &store, NOON, 0);
        platform::FAKE_LOCATION.set(None);
        assert!(!save.weather.on && !FETCHING.get(), "refused: off, no fetch");
    }
}
