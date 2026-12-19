//! "BreakOver" (#106): the break ran out, so Bumbleina offers, gently, play or focus again. An end-of-level card
//! (`screen::card`): it never interrupts a level, and shows once: play or focus again. No mockup yet; it follows Reunion.
//! Before that, once a break (#301): "welcome back!", what she did on it, and the welcome-back spell, a free level.
//! Also the nightlight, for a phone woken mid-break.
use crate::frame::Kit;
use super::*;
use crate::ui::local::Local;
use coven_meta::body_charm;
use coven_meta::focus::Phase;
use coven_meta::Save;
use ui::control::Lit;

/// The chip after "rested" (#1452): opens the shelf to log something that is not on the garland.
const ELSE: &str = "something else";

/// What she answered on this welcome back, by name, and the session it was for (its start).
static ANSWERS: Local<(u64, Vec<String>)> = Local::new((0, Vec::new()));

/// Whether the nightlight shows (#301): the phone woke after the cast with the break still running.
pub fn resting(save: &Save, now: u64, woke: bool) -> bool {
    woke && save.focus.as_ref().is_some_and(|s| s.phase(now) == Phase::OnBreak)
}

/// The nightlight (#301), drawn instead of any screen while `resting`: a moon that fills as the break does, Bumbleina
/// asleep, the moons that wait while the phone is awake, and one quiet way out. No board.
pub fn rest(save: &mut Save, now: u64, bee: crate::chibi::Art) {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let Some(s) = save.focus.as_mut() else { return };
    let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(now));
    icon::rest_moon(k.p(195.0, 330.0), 118.0 * m, s.rested_fraction(now), m);
    chibi::draw(bee, chibi::Act::BreakOver, k.r(65.0, 270.0, 170.0, 170.0));
    for j in 0..3 {
        let u = (t * 0.35 + j as f32 / 3.0).fract();
        let p = k.p(232.0 + 18.0 * u + 8.0 * j as f32, 240.0 - 50.0 * u - 6.0 * j as f32);
        text(Style::Body.px((13.0 + 2.0 * j as f32) * m).tint(fade(SILVER, 1.0 - u)), "z", p, 0.5);
    }
    let say = k.r(100.0, 46.0, 190.0, 86.0);
    cloud(&k, say, &["shh... still resting", "lay me back down"], say.y + 19.0 * m, her_face().unwrap_or(k.p(180.0, 260.0)));
    waning_moons(k.p(195.0, 520.0), (s.break_secs / 60).clamp(1, 10) as usize, left, 30.0 * m, m);
    text(Style::Label.px(13.0 * m).tint(LABEL), "the moons wait while i'm awake", k.p(195.0, 556.0), 0.5);
    icon::lay_down(k.p(195.0, 650.0), m, t);
    text(Style::Small.px(12.0 * m).tint(DIM_VIOLET), "i'm back early", k.p(195.0, 790.0), 0.5);
    if control::tap(Link::new("i'm back early", k.p(195.0, 790.0), 12.0 * m, 0.5).rect(), None).tapped {
        s.end_break(now); // the break is done: FocusDone or Main hands on to the welcome back
    }
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(SCRIM, 0.28));
}

/// Her cloud once she has answered: up to two of them, "yay, water / and a walk!".
fn yay(said: &[String]) -> [String; 2] {
    let first = format!("yay, {}", said[0]);
    match said.get(1) {
        Some(b) => [first, format!("and {b}!")],
        None => [format!("{first}!"), String::new()],
    }
}

/// How an answer reads in her cloud: a walk, a stretch, water, a rest; a charm she wrote as it is.
fn as_said(name: &str) -> String {
    match name {
        "walk" | "stretch" => format!("a {name}"),
        "just rest" => "a rest".into(),
        n => n.into(),
    }
}

/// What her cloud asks on coming back: "did you breathe?". A charm she wrote has no verb to bend, so "did you get to laundry?".
fn ask(name: &str) -> String {
    match name {
        "water" => "did you drink water?".into(),
        "stretch" | "breathe" | "walk" => format!("did you {name}?"),
        n => format!("did you get to {n}?"),
    }
}

/// The house back button and system back on both pages (#1031): ends the session so `due` goes quiet and `screen::card`
/// can't bounce her back; the welcome-back spell, a gift, is forgone. Runs in the draw, before main reads `card`.
fn leave(shelf: &mut super::shelf_sheet::ShelfSheetUi, save: &mut Save, store: &crate::store::Store, now: u64, jw: &Jewels) -> Option<Event> {
    if super::shelf_sheet::is_open(shelf) {
        return None; // the sheet owns back (frame.rs) and the screen under it answers nothing
    }
    let tapped = RoundButton::back(Mock::new().p(40.0, 45.0)).draw(jw).tapped;
    if !tapped && !is_key_pressed(KeyCode::Back) {
        return None;
    }
    end(shelf, save, now);
    store.write(save);
    Some(Event::Back)
}

fn end(shelf: &mut super::shelf_sheet::ShelfSheetUi, save: &mut Save, now: u64) {
    super::shelf_sheet::reset(shelf); // not open on the next visit
    if let Some(s) = save.focus.as_mut() {
        s.stop(now);
    }
    welcomed(save); // a skipped welcome still ends the break's lessons (#1040)
}

/// Back from the break (#301): what did you do? Her charms in the past tense and "just rest"; each tap pays as on the
/// garland, and none is needed. The welcome-back spell opens the next level free. `gift` says that level is free.
#[allow(clippy::too_many_arguments)]
fn welcome(charms_ui: &mut super::body_charms::BodyCharmsUi, shelf: &mut super::shelf_sheet::ShelfSheetUi, swish: &mut super::swish::SwishUi, save: &mut Save, store: &crate::store::Store, now: u64, gift: &mut bool, jw: &Jewels, bee: crate::chibi::Art) -> Option<Event> {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    if let Some(ev) = leave(shelf, save, store, now, jw) {
        return Some(ev);
    }
    let session = save.focus.as_ref()?;
    icon::rest_moon(k.p(293.0, 253.0), 44.0 * m, session.rested_fraction(now), m);
    let start = session.start;
    ANSWERS.with_borrow_mut(|a| if a.0 != start { *a = (start, vec![]) });
    let said: Vec<String> = ANSWERS.with_borrow(|a| a.1.clone());
    let mut charms = save.session_charms(now, super::focus_done::local_offset(now));
    let suggested = charms.get(save.rewards.sessions as usize % charms.len().max(1)).map_or("water".into(), |c| c.name.clone());
    charms.push(body_charm::rest());
    charms.push(body_charm::BodyCharm::new(ELSE, body_charm::Glyph::Star, coven_meta::garden::PURPLE)); // #1452: always one, last
    chibi::draw(bee, chibi::Act::Reunion, k.r(3.0, 100.0, 230.0, 230.0));
    let say = k.r(190.0, 66.0, 186.0, 108.0);
    let lines = if said.is_empty() { ["welcome back!".to_string(), ask(&suggested)] } else { yay(&said) };
    let mut words: Vec<&str> = lines.iter().map(String::as_str).filter(|l| !l.is_empty()).collect();
    words.push("what did you do?");
    cloud(&k, say, &words, say.y + 20.0 * m, her_face().unwrap_or(k.p(150.0, 160.0)));
    let done = |i: usize| said.iter().any(|n| as_said(&charms[i].name) == *n);
    let look = |i: usize| if done(i) { Lit::Done } else { Lit::Idle };
    let past = |i: usize| match charms[i].name.as_str() {
        ELSE => ELSE.to_string(),
        "just rest" => "rested".to_string(),
        _ => charms[i].past().to_string(),
    };
    let hit = ui::control::asleep(super::shelf_sheet::is_open(shelf), || super::body_charms::row(jw, &k, 398.0, &charms, &look, &past, &|_| 0));
    if let Some((i, c)) = hit {
        if charms[i].name == ELSE {
            super::shelf_sheet::open_log(shelf, save);
        } else if !done(i) {
            if charms[i].name != "just rest" {
                super::body_charms::log(charms_ui, save, store, &charms[i], c, now); // "just rest" pays nothing
            }
            ANSWERS.with_borrow_mut(|a| a.1.push(as_said(&charms[i].name)));
        }
    }
    if let Some(c) = super::shelf_sheet::take_logged(shelf, save) {
        if log_learned(save, &c, now) {
            store.write(save);
        } else {
            super::body_charms::log(charms_ui, save, store, &c, k.p(195.0, 440.0), now); // a shelf item pays like any charm
        }
        ANSWERS.with_borrow_mut(|a| a.1.push(as_said(&c.name)));
    }
    charms_ui.rises(jw, m);
    // the welcome-back spell: a gift, not from the bank; gold once she has answered
    let (pc, r, answered) = (k.p(195.0, 640.0), 46.0 * m, !said.is_empty());
    let face = |c: Vec2| {
        locket(jw, c, r, m, 1.0, Some(if answered { STAR_GOLD } else { LIGHT[0] }), true);
        if answered {
            let u = (t / 2.4).fract();
            jw.glow(c, r * (1.0 + 0.4 * u) * 1.2, fade(STAR_GOLD, 0.5 * (1.0 - u))); // the gold ripple
        }
        icon::draw(Icon::Play, c, 64.0 * m, WHITE);
    };
    face(pc);
    let tap = !super::shelf_sheet::is_open(shelf) && control::tap(Rect::new(pc.x - r, pc.y - r, 2.0 * r, 2.0 * r), None).tapped;
    text(Style::Label.px(15.0 * m).tint(if answered { STAR_GOLD } else { SILVER }), "welcome-back spell", k.p(195.0, 716.0), 0.5);
    text(Style::Small.px(11.5 * m).tint(LABEL), "a gift · no moves spent", k.p(195.0, 738.0), 0.5);
    super::shelf_sheet::draw(shelf, swish, jw, save, &mut Default::default());
    if super::shelf_sheet::take_dirty(shelf) {
        store.write(save);
    }
    if tap {
        end(shelf, save, now); // the spell is her play choice: stop the session so `due()` stays quiet for the gift level (#1329)
        store.write(save);
        *gift = true;
        return Some(Event::OpenLevel);
    }
    None
}

/// She is welcomed back, one per break; the break's lessons end here too, since a relaunch after the break skips FocusDone (#902).
fn welcomed(save: &mut Save) {
    if let Some(s) = save.focus.as_mut() {
        s.welcomed = true;
    }
    super::focus_done::taught(save);
}

/// The card is due once the break has run out, unless the sealed bonus is waiting to be tapped. Both its choices stop the session.
pub fn due(save: &Save, now: u64) -> Option<Screen> {
    (!save.roll_due() && save.focus.as_ref().is_some_and(|s| s.break_over(now))).then_some(Screen::BreakOver)
}

/// The big plate follows `next_step` like Focus Done's (#1447): its label and event, gem and her cloud's two lines.
fn big(save: &Save, step: coven_meta::next::Step) -> (String, Event, usize, [&'static str; 2]) {
    use coven_meta::next::Step::*;
    let (label, ev) = house_map::step_plate(save, step);
    match step {
        Play => (label, ev, Gem::ROSE, ["break's done!", "play time ✨"]),
        Kitchen => (label, ev, Gem::AMBER, ["break's done!", "dinner's waiting ✨"]),
        Harvest(_) => (label, ev, Gem::MINT, ["break's done!", "a bloom is ready ✨"]),
        Plant => (label, ev, Gem::MINT, ["break's done!", "seeds to plant ✨"]),
        Feed => (label, ev, Gem::ROSE, ["break's done!", "i'm hungry ✨"]),
        Barn | Caves | See(_) | Light | Sow | Study | Build => (label, ev, Gem::MINT, ["break's done!", "something's waiting ✨"]),
        Cook => (label, ev, Gem::AMBER, ["break's done!", "something's waiting ✨"]),
    }
}

pub fn draw(kit: &Kit, charms_ui: &mut super::body_charms::BodyCharmsUi, shelf: &mut super::shelf_sheet::ShelfSheetUi, swish: &mut super::swish::SwishUi, save: &mut Save, now: u64, gift: &mut bool) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    if save.focus.as_ref().is_some_and(|s| !s.welcomed) {
        return welcome(charms_ui, shelf, swish, save, store, now, gift, jw, bee);
    }
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    if let Some(ev) = leave(shelf, save, store, now, jw) {
        return Some(ev);
    }
    // she waves you back in the middle, her cloud floating above her
    chibi::draw(bee, chibi::Act::BreakOver, k.r(65.0, 95.0, 260.0, 200.0));
    let say = k.r(100.0, 19.0, 190.0, 84.0);
    let step = house_map::held(save, false, None);
    let (label, go, gem, lines) = big(save, step);
    cloud(&k, say, &lines, say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 200.0)));

    // a fresh spell, unlit, a soft sparkle breathing in its orb
    let c = k.p(195.0, 500.0);
    spell(jw, c, 76.0 * m, 10, 0, Spell::Unlit(None), t, m);
    jewel::sparkle(c, 16.0 * m * (0.8 + 0.2 * (t * 2.0).sin()), 0.0, fade(WHITE, 0.8));

    let plate = k.r(36.0, 614.0, 318.0, 62.0);
    // the plate takes a little slop above, where three taps landed and missed (#1447)
    let play = Plate::new(plate, &label, gem).slop(8.0 * m).draw(jw).tapped;
    // "focus again" is a locket
    let lc = k.p(195.0, 734.0);
    locket(jw, lc, 27.0 * m, m, 1.0, Some(LIGHT[0]), true);
    icon::draw(Icon::Focus, lc, 46.0 * m, WHITE);
    text(Style::Label.px(13.0 * m).tint(SILVER), "focus again", vec2(lc.x, lc.y + 46.0 * m), 0.5);
    let again = tapped(Rect::new(lc.x - 50.0 * m, lc.y - 30.0 * m, 100.0 * m, 82.0 * m));
    if play || again {
        // ends the finished session for good, so the break bell and this card stay quiet
        if let Some(s) = save.focus.as_mut() {
            s.stop(now);
        }
        return Some(if play { go } else { Event::OpenFocus });
    }
    None
}

/// A learned habit ticked from the shelf logs but stays unpaid, as the sheet's own tap does (#1607). False if `c` isn't one.
fn log_learned(save: &mut Save, c: &body_charm::BodyCharm, now: u64) -> bool {
    let learned = save.body_charms.journeys.learned.iter().any(|l| l.name == c.name);
    if learned {
        save.log_charm(c, now, super::focus_done::local_offset(now), false);
    }
    learned
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::bonus::Bonus;
    use coven_meta::focus::{Preset, Session};

    #[test]
    fn a_learned_habit_logs_unpaid_and_a_plain_one_is_left_to_the_payer() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        let walk = body_charm::BodyCharm::new("walk", body_charm::Glyph::Star, 0);
        save.body_charms.journeys.learned.push(walk.clone());
        let mana = save.garden.mana;
        assert!(log_learned(&mut save, &walk, 1000));
        assert_eq!((save.body_charms.count("walk", 1000, super::focus_done::local_offset(1000)), save.garden.mana), (1, mana));
        assert!(!log_learned(&mut save, &body_charm::BodyCharm::new("tidy", body_charm::Glyph::Star, 0), 1000));
    }

    #[test]
    fn her_cloud_names_up_to_two_answers() {
        let _serial = crate::ui::local::serial();
        assert_eq!(yay(&[as_said("water"), as_said("walk")]), ["yay, water".to_string(), "and a walk!".to_string()]);
        assert_eq!(yay(&[as_said("just rest")]), ["yay, a rest!".to_string(), String::new()]);
    }

    #[test]
    fn her_cloud_asks_a_real_question() {
        let _serial = crate::ui::local::serial();
        let asks: Vec<String> = ["water", "stretch", "breathe", "walk", "laundry"].iter().map(|n| ask(n)).collect();
        assert_eq!(asks, ["did you drink water?", "did you stretch?", "did you breathe?", "did you walk?", "did you get to laundry?"]);
    }

    #[test]
    fn an_unbroken_seal_keeps_the_card_away() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        let mut s = Session::start(1000, Preset { focus_min: 1, break_min: 1 });
        save.focus = Some(s.clone());
        assert_eq!(due(&save, 1000 + 120), Some(Screen::BreakOver));
        s.bonus = Some(Bonus { first_ever: 0, first_day: 0, comeback: 0, roll_due: true, roll: None, sigils: [0; 6], seed: None });
        save.focus = Some(s);
        assert_eq!(due(&save, 1000 + 120), None);
    }

    #[test]
    fn back_goes_home_and_the_card_stays_gone() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.focus = Some(Session::start(1000, Preset { focus_min: 1, break_min: 1 }));
        assert_eq!(due(&save, 1000 + 120), Some(Screen::BreakOver));
        assert!(coven_meta::tutorial::due(&save, "focus:break"));
        end(&mut Default::default(), &mut save, 1000 + 120); // what `leave` does on the tap or system back, before main reads `card`
        let due = due(&save, 1000 + 120);
        assert_eq!(due, None);
        let to = screen::route(Screen::BreakOver, Event::Back, false, false, false).0;
        assert_eq!(screen::card(to, due), Screen::Main);
        assert!(screen::moves(Screen::BreakOver, to, due, &[]));
        assert!(save.focus.as_ref().is_some_and(|s| s.welcomed));
        assert!(["focus:break", "focus:buzz"].iter().all(|id| !coven_meta::tutorial::due(&save, id)));
    }

    #[test]
    fn the_welcome_ends_the_break_lessons() {
        let _serial = crate::ui::local::serial();
        // relaunched after a face-down break: FocusDone never drew, so the welcome must mark them (#902)
        let mut save = Save::new();
        save.focus = Some(Session::start(1000, Preset { focus_min: 1, break_min: 1 }));
        welcomed(&mut save);
        assert!(save.focus.as_ref().is_some_and(|s| s.welcomed));
        assert!(["focus:break", "focus:buzz"].iter().all(|id| !coven_meta::tutorial::due(&save, id)));
    }

    #[test]
    fn the_welcome_spell_stops_the_session_so_the_level_opens() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.focus = Some(Session::start(1000, Preset { focus_min: 1, break_min: 1 }));
        assert_eq!(due(&save, 1000 + 120), Some(Screen::BreakOver));
        end(&mut Default::default(), &mut save, 1000 + 120); // the spell's tap (#1329)
        assert_eq!(due(&save, 1000 + 120), None);
        assert_eq!(crate::screen::next(Screen::BreakOver, Event::OpenLevel, false).0, Screen::LevelStart);
    }

    #[test]
    fn play_or_focus_again_ends_the_card_for_good() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.focus = Some(Session::start(1000, Preset { focus_min: 1, break_min: 1 }));
        assert_eq!(due(&save, 1000 + 120), Some(Screen::BreakOver));
        save.focus.as_mut().unwrap().stop(1000 + 120); // what both choices do
        assert_eq!(due(&save, 1000 + 120), None);
        assert_eq!(due(&save, 1000 + 3000), None, "not due after her levels either");
    }

    #[test]
    fn the_big_plate_follows_the_next_step() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        assert_eq!((big(&save, save.next_step(None)).0, big(&save, save.next_step(None)).1), ("play for sky".to_string(), Event::OpenLevel), "a study waits on sky: EARN names it (#1633)");
        assert_eq!(crate::screen::next(Screen::BreakOver, big(&save, save.next_step(None)).1, false).0, Screen::LevelStart);
        save.progress.reached = 200;
        save.garden.pots = vec![Some(coven_meta::garden::Bud::Plant(coven_meta::garden::Species::Daisy))];
        save.garden.blooms.push(coven_meta::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        let step = save.next_step(None);
        assert!(matches!(step, coven_meta::next::Step::Harvest(_)), "{step:?}");
        let (label, ev, ..) = big(&save, step);
        assert_eq!(label, "harvest");
        assert_eq!(crate::screen::next(Screen::BreakOver, ev, false).0, Screen::GardenPlace);
    }

    #[test]
    fn every_next_step_leaves_break_over() {
        let _serial = crate::ui::local::serial();
        use coven_meta::next::Step::*;
        for s in [Play, Kitchen, Harvest(0), Plant, Feed, Barn, Caves, See(coven_meta::wake::Wake::House), Cook, Light, Sow, Study, Build] {
            let ev = crate::screens::house_map::step_plate(&Save::new(), s).1;
            assert_ne!(crate::screen::next(Screen::BreakOver, ev, false).0, Screen::BreakOver, "{s:?}");
        }
    }
}
