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
    if let Some(r) = platform::weather_poll() {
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
