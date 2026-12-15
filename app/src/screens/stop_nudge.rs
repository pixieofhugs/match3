//! "I'm getting sleepy" (#107): after a long play stretch, a level end offers the garden. Drawn in place of
//! Win's or OutOfMoves' popup, so it never interrupts a level. Also the played/focused-today line.
use super::*;
use coven_meta::today::Today;

fn mins(n: u32) -> String {
    if n < 60 { format!("{n} min") } else { format!("{} h {} min", n / 60, n % 60) }
}

/// Said plainly, never as a score.
pub fn figures(t: &Today) -> String {
    format!("focused today {} · played today {}", mins(t.focused_min()), mins(t.played_min()))
}

/// Whether arriving at `to` raises the nudge. A due card (BreakOver) already asks her to stop, and its Garden
/// (`card` maps the GardenPlace a level end lands on) would turn the nudge's "Garden" into that card, so the nudge waits until no card is due.
pub fn shows(to: Screen, card: Option<Screen>, due: bool) -> bool {
    matches!(to, Screen::Win | Screen::OutOfMoves) && card.is_none() && due
}

/// The stage part its buttons live in: one part, so they wait for it to land.
pub const PART: usize = 1;

type Seed = Option<coven_meta::garden::Species>;

/// Her two lines: a win says so (#970), a loss keeps the plain sleepy one. `won` is None on a loss, else the won seed.
pub fn lines(won: Option<Seed>, awake: bool) -> [&'static str; 2] {
    match won {
        // before the Garden wakes the plate says "home", so she doesn't name a hidden place (#1168)
        Some(_) if !awake => ["we did it! i'm getting sleepy,", "let's go home?"],
        None if !awake => ["i'm getting sleepy,", "let's go home?"],
        Some(Some(_)) => ["we did it! i'm getting sleepy,", "let's go plant it?"],
        Some(None) => ["we did it! i'm getting sleepy,", "let's go look at the garden?"],
        None => ["i'm getting sleepy,", "let's go look at the garden?"],
    }
}

/// Where the nudge's button goes for a won seed, and the seed it may show: a seed that can't be planted
/// (gated garden) shows none, so the line says "look at the garden" and the button opens the Garden.
pub fn route(seed: Seed, gated: bool) -> (Seed, Event) {
    match seed {
        Some(s) if s.grows_in_caves() => (seed, Event::OpenCaves),
        Some(_) if !gated => (seed, Event::OpenPot),
        _ => (None, Event::Garden),
    }
}

/// The plate's word: where `route` sends a shown seed (the caves for a cave seed, else the garden).
fn place_label(won: Option<Seed>, awake: bool) -> &'static str {
    match won {
        _ if !awake => "home",
        Some(Some(s)) if s.grows_in_caves() => "caves",
        _ => "garden",
    }
}

/// Some(true) = the route's place, Some(false) = one more. `won` is None on a loss, else the won seed, shown as a small locket.
pub fn draw(jw: &Jewels, bee: crate::chibi::Art, won: Option<Seed>, awake: bool, art: [&plants::Plants; 3]) -> Option<bool> {
    let k = Mock::new();
    let m = k.m;
    backdrop(SCRIM_DEEP.with_alpha(0.85));
    sv(k.r(22.0, 200.0, 346.0, 440.0), 22.0 * m, m);
    let cx = k.p(195.0, 0.0).x;
    chibi::draw(bee, chibi::Act::OutOfMoves, k.r(110.0, 330.0, 170.0, 190.0)); // sleepy, hand to her cheek
    let say = k.r(70.0, 220.0, 250.0, 96.0);
    cloud(&k, say, &lines(won, awake), say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 383.0)));
    if let Some(Some(s)) = won {
        let c = k.p(296.0, 484.0);
        screens::locket(jw, c, 27.0 * m, m, 1.0, Some(LIGHT[3]), true);
        screens::cup::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Sprout, c + vec2(0.0, 95.0 * m * 0.12), 95.0 * m);
    }
    let place = Plate::new(k.r(40.0, 540.0, 310.0, 54.0), place_label(won, awake), Gem::VIOLET).draw(jw);
    let more = Link::new("one more", vec2(cx, k.p(0.0, 622.0).y), 15.0 * m, 0.5).draw();
    if place.tapped {
        return Some(true);
    }
    more.tapped.then_some(false)

}

/// Main's one small calm line, on the vanity top under the lockets.
pub fn main_line(t: &Today) {
    let k = Mock::new();
    text(Style::Caption.px(12.0 * k.m).tint(LABEL), &figures(t), vec2(k.p(195.0, 0.0).x, k.p(0.0, 836.0).y), 0.5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_due_card_holds_the_nudge_back() {
        let _serial = crate::ui::local::serial();
        assert!(shows(Screen::Win, None, true));
        assert!(shows(Screen::OutOfMoves, None, true));
        assert!(!shows(Screen::Win, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::OutOfMoves, Some(Screen::BreakOver), true));
        assert!(!shows(Screen::Win, None, false));
        assert!(!shows(Screen::Main, None, true));
    }

    #[test]
    fn a_win_and_a_loss_say_different_things() {
        let _serial = crate::ui::local::serial();
        let s = coven_meta::garden::Species::ALL[0];
        assert_ne!(lines(Some(Some(s)), true), lines(None, true));
        assert_ne!(lines(Some(None), true), lines(None, true));
        assert!(lines(None, false)[1].contains("home") && lines(Some(Some(s)), false)[1].contains("home"));
        assert_ne!(lines(Some(None), true), lines(Some(Some(s)), true));
    }

    #[test]
    fn a_seed_that_cannot_be_planted_sends_her_to_look() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::Species;
        let plant = Species::ALL.into_iter().find(|s| !s.grows_in_caves()).unwrap();
        let cave = Species::ALL.into_iter().find(|s| s.grows_in_caves()).unwrap();
        assert_eq!(route(Some(plant), false), (Some(plant), Event::OpenPot));
        assert_eq!(route(Some(plant), true), (None, Event::Garden));
        assert_eq!(route(Some(cave), true), (Some(cave), Event::OpenCaves));
        assert_eq!(route(None, false), (None, Event::Garden));
        assert_eq!(place_label(Some(Some(cave)), true), "caves");
        assert_eq!(place_label(Some(Some(plant)), true), "garden");
        assert_eq!(place_label(Some(None), true), "garden");
        assert_eq!(place_label(Some(Some(plant)), false), "home");
    }
}
