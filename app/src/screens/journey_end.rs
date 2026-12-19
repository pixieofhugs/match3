//! A journey's ending (#1470): on the next FocusDone break, its constellation completes star by star with lines of
//! light, stays gold, and Bumbleina says it is in her sky now. Main plays it settling into place later (#1480).
use super::journeys::{self, Figure, Mode};
use super::*;
use crate::frame::Kit;
use coven_meta::Save;
use coven_meta::body_charm::Journey;
use std::f32::consts::TAU;
use ui::control::{Link, Plate};

/// The ending's own state, owned by FocusDone's `FocusDoneUi` (#1722).
#[derive(Default)]
pub struct JourneyEndUi {
    /// When this showing began, and when it last drew: a gap in drawing (the break ran out, she left) starts the next showing afresh.
    pub(super) start: Option<(f64, f64)>,
}

/// When the showing began: `prev` is (start, last drawn); a gap over 0.5 s starts afresh at `now`.
fn showing_start(prev: Option<(f64, f64)>, now: f64) -> f64 {
    prev.filter(|&(_, last)| now - last < 0.5).map_or(now, |(s, _)| s)
}

/// When star `k` lights, in seconds in: the first waits a beat, then one every 0.8 s.
fn lights_at(k: usize) -> f32 {
    0.6 + 0.8 * k as f32
}
/// The last star is lit and the words and buttons may come.
const WHOLE: f32 = 4.0;

/// Her line for the completion: a first ending, or a walk again.
fn line(first: bool) -> [String; 2] {
    let end = format!("it's in your {} now", colour_name(coven_meta::garden::SKY)); // her word for the sky is a mana colour's
    [if first { "we did it, together!" } else { "we walked it again!" }.to_string(), end]
}

/// A tap on the plate (`taken`) or "not now" (`close`): the ending is over and its clock cleared; "not now" also rests
/// the offers; the plate opens the next journey's card.
fn answer(ui: &mut JourneyEndUi, journeys: &mut journeys::JourneysUi, save: &mut Save, taken: bool, close: bool, next: Option<Journey>, day: u64) -> Option<Event> {
    save.body_charms.journeys.ending = None;
    if close {
        save.body_charms.rest_offers(day); // "not now" answers today's offer too, so the cue doesn't ask again
    }
    ui.start = None;
    let n = next.filter(|_| taken)?;
    journeys::open_card(journeys, n);
    Some(Event::OpenCharms)
}

/// Draws the ending of `j` over the break (`again`: it was walked before). Done when she taps; the plate offers the
/// next open journey's card (`Event::OpenCharms`) once, "not now" closes and rests the offers for a week (a break that runs out clears the clock, in focus_done).
pub fn draw(kit: &Kit, ui: &mut JourneyEndUi, journeys: &mut journeys::JourneysUi, save: &mut Save, j: Journey, again: bool, day: u64) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    let (k, now) = (Mock::new(), get_time());
    let m = k.m;
    let start = showing_start(ui.start, now);
    ui.start = Some((start, now));
    let el = if motion::reduced() { 99.0 } else { (now - start) as f32 };
    let t = if motion::reduced() { 0.0 } else { now as f32 };
    let a = |from: f32| ((el - from) * 2.0).clamp(0.0, 1.0);
    text(Style::Heading.px(36.0 * m).fit(j.name(), 340.0 * m).tint(CREAM), j.name(), k.p(195.0, 74.0), 0.5);
    text(Style::Handwriting.px(17.0 * m).tint(fade(STAR_GOLD, a(WHOLE))), "learned by heart", k.p(195.0, 104.0), 0.5);
    let (w, h) = journeys::plan_size(j);
    let s = (230.0 / w).min(290.0 / h);
    let b = k.r(195.0 - w * s / 2.0, 275.0 - h * s / 2.0, w * s, h * s);
    let lit: [bool; 5] = std::array::from_fn(|i| el >= lights_at(i));
    let n = lit.iter().filter(|l| **l).count();
    // a halo behind the picture that breathes and swells as it fills
    jw.glow(b.center(), 150.0 * m, fade(GLOW_GOLD, (0.1 + 0.05 * n as f32) * (1.0 + 0.1 * (t * 1.4).sin())));
    let mode = if n == 5 && el > WHOLE { Mode::Done } else { Mode::Active };
    Figure { j, b, mode, lit, r: 8.0 * m, t, calm: motion::reduced(), dim: 1.0, labels: None }.draw(jw);
    // each star bursts as it joins; the last sends a ring of light across the picture
    for i in 0..5 {
        let q = (el - lights_at(i)) / 0.9;
        if (0.0..1.0).contains(&q) {
            let p = journeys::star_at(j, b, i);
            ui::light::ring(p, (10.0 + 40.0 * q) * m, 1.5 * m, fade(STAR_GOLD, 1.0 - q));
            for d in 0..8 {
                let ang = d as f32 * TAU / 8.0 + i as f32;
                ui::light::dot(p + Vec2::from_angle(ang) * (14.0 + 34.0 * q) * m, 2.2 * m * (1.0 - q), fade(WHITE, 1.0 - q));
            }
        }
    }
    let fin = (el - (lights_at(4) + 0.3)) / 1.6;
    if (0.0..1.0).contains(&fin) {
        ui::light::ring(b.center(), (30.0 + 260.0 * fin) * m, 2.5 * m, fade(STAR_GOLD, 0.7 * (1.0 - fin)));
    }
    for (i, (x, y)) in [(110.0, 150.0), (300.0, 330.0), (80.0, 420.0), (320.0, 190.0)].into_iter().enumerate() {
        let tw = 0.5 + 0.5 * (t * (1.2 + 0.4 * i as f32) + i as f32 * 2.0).sin();
        jewel::sparkle_keep(k.p(x, y), (4.0 + 2.0 * tw) * m, 0.0, fade(WHITE, 0.4 + 0.5 * tw));
    }
    // her words, once the picture is whole
    let al = a(WHOLE);
    if al > 0.0 {
        chibi::draw(bee, chibi::Act::FocusDone, k.r(100.0, 518.0, 190.0, 190.0));
        let say = k.r(80.0, 444.0, 230.0, 66.0);
        let words = line(!again);
        cloud(&k, say, &[&words[0], &words[1]], say.y + 6.0 * m, k.p(195.0, 540.0));
        text(Style::Body.px(13.0 * m).tint(fade(SILVER, al)), "your charms stay on your garland", k.p(195.0, 706.0), 0.5);
    }
    let next = save.body_charms.next_open(save.progress.level());
    let mut go = None;
    if el > WHOLE + 0.5 {
        let plate = k.r(50.0, 726.0, 290.0, 56.0);
        let label = if next.is_some() { "pick our next stars ✨" } else { "lovely!" };
        let taken = Plate::new(plate, label, 2).draw(jw).tapped;
        let close = next.is_some() && Link::new("not now", k.p(195.0, 810.0), 14.0 * m, 0.5).draw().tapped;
        if taken || close {
            go = answer(ui, journeys, save, taken, close, next, day);
            store.write(save);
        }
    }
    go
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_in_drawing_starts_the_showing_afresh() {
        assert_eq!(showing_start(Some((10.0, 12.0)), 12.016), 10.0);
        assert_eq!(showing_start(Some((10.0, 12.0)), 12.6), 12.6);
        assert_eq!(showing_start(None, 5.0), 5.0);
    }

    #[test]
    fn each_answer_ends_the_showing_once() {
        let j = Journey::Body;
        let ending = || {
            let mut save = Save::default();
            save.body_charms.journeys.ending = Some(j);
            (save, JourneyEndUi { start: Some((1.0, 2.0)) })
        };
        let (mut save, mut ui) = ending();
        assert!(matches!(answer(&mut ui, &mut Default::default(), &mut save, true, false, Some(j), 40), Some(Event::OpenCharms)), "pick our next stars");
        assert!(save.body_charms.journeys.ending.is_none() && ui.start.is_none());
        assert!(!save.body_charms.resting(40), "the plate leaves the offers be");
        let (mut save, mut ui) = ending();
        assert!(answer(&mut ui, &mut Default::default(), &mut save, false, true, Some(j), 40).is_none(), "not now just closes");
        assert!(save.body_charms.journeys.ending.is_none() && ui.start.is_none());
        assert!(save.body_charms.resting(40), "not now rests the offers");
        let (mut save, mut ui) = ending();
        assert!(answer(&mut ui, &mut Default::default(), &mut save, true, false, None, 40).is_none(), "lovely!");
        assert!(save.body_charms.journeys.ending.is_none() && ui.start.is_none());
    }
}
