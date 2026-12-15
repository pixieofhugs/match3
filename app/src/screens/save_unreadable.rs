//! "SaveUnreadable" (#1005): the save file is there but this build can't read it. One calm card, no new art.
use super::*;

/// Onward ("play without saving") goes to onboarding with saving paused; the file is never touched.
pub(crate) fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let m = k.m;
    backdrop(SCRIM_DEEP.with_alpha(0.85));
    sv(k.r(22.0, 250.0, 346.0, 320.0), 22.0 * m, m);
    stage::part(1, k.r(22.0, 250.0, 346.0, 320.0));
    text(Style::PopupTitle, "your save is safe", k.p(195.0, 316.0), 0.5);
    let pen = Style::Body.px(15.0 * m).tint(LABEL);
    for (i, line) in wrap(pen, "this version of the game can't open it. update the game and everything comes back", 270.0 * m).iter().enumerate() {
        text(pen, line, k.p(195.0, 372.0 + i as f32 * 24.0), 0.5);
    }
    Plate::new(k.r(40.0, 482.0, 310.0, 54.0), "play without saving", Gem::VIOLET).draw(jw).tapped.then_some(Event::Onward)
}
