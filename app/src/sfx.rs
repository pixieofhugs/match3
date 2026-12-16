//! Sound effects by name, so any screen can play one without threading handles around.
//! Clips are Molly's picks (design/sfx.md); `app/audio/LICENCES.md` says where they came from.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use crate::ui::local::Local;
use std::cell::RefCell;
use std::collections::HashMap;

macro_rules! clips {
    ($($n:literal),* $(,)?) => { [$(($n, include_bytes!(concat!("../audio/", $n, ".ogg")) as &[u8])),*] };
}

pub const POUR_MANA: &str = "pour-mana";
pub const PET_PLANT: &str = "pet-plant";

const CLIPS: [(&str, &[u8]); 46] = clips!(
    "swap-1", "swap-2", "swap-back", "pop-0", "pop-1", "pop-2", "pop-3", "pop-4", "reshuffle",
    "praise-sweet", "praise-lovely", "praise-wonderful", "praise-magical", "praise-iconic",
    "power-made-clearer-1", "power-made-clearer-2", "power-made-clearer-4", "power-made-bomb", "power-made-star", "clearer-fires", "bomb-fires", "star-fires",
    "combo-clearer-clearer", "combo-clearer-bomb", "combo-bomb-bomb", "combo-star-any", "combo-star-star",
    "level-start", "last-moves", "bank-empty", "win-stinger", "out-of-moves",
    "focus-start", "focus-complete", "ui-tap", "ui-back", "popup-open", "popup-close",
    "create-confirm", "starter-gift", "reunion", "bloom-reveal", "land",
    "pour-mana", "plant-not-ready", "tap-reaction",
);

/// Clips the sound agent has not made yet (#1250's pet sounds): asking for one is silent, not an error.
const PENDING: [&str; 4] = ["pet-hen", "pet-cow", "pet-bee", PET_PLANT];

static ON: Local<bool> = Local::new(true);
thread_local! {
    static SOUNDS: RefCell<HashMap<&'static str, Sound>> = RefCell::default();
}

pub async fn load() {
    for (name, bytes) in CLIPS {
        let s = load_sound_from_bytes(bytes).await.expect("bundled sfx");
        SOUNDS.with(|m| m.borrow_mut().insert(name, s));
    }
}

/// The Sound effects switch; the loop sets it every frame.
pub fn set_on(on: bool) {
    ON.with(|o| o.set(on));
}

/// Counts every sfx request, played or muted (for the ghost player).
pub static PLAYED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn play(name: &str) {
    PLAYED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if !ON.get() {
        return;
    }
    SOUNDS.with(|m| match m.borrow().get(name) {
        Some(s) => play_sound(s, PlaySoundParams { looped: false, volume: 0.8 }),
        None => debug_assert!(PENDING.contains(&name), "no sfx {name}"),
    });
}
