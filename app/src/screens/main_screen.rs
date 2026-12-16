//! "Main", the hub (#398, #406, from main.rs): the top bar, the way home, her and her thoughts, the journal and
//! the lockets round Play.
use super::*;
use coven_meta::wake::{self, Wake};

/// The castle's popover, on Main and on the Map (#975, #983): one meaning for the castle, no count (its label has it).
pub(crate) fn way_home_lines() -> [String; 2] {
    ["the way home".to_string(), "each level you win is a step closer".to_string()]
}

/// "Main" from the UI spec: the hub and start screen (#398). Real state: the player level, the move bank, kingdom
/// progress (`kingdom` is levels won and levels there are) and the level to play. Her chibi (a tap opens the House wardrobe once it is there, else she giggles),
/// her wish, the journal on its own place, and Play in the middle of four lockets on one orbit: Focus,
/// Feed, the House and the Map (#578; the places live in those two).
/// `wake`: the wake (#1132) just introduced; its line replaces her thoughts and a glow and the guide hand mark its locket. `save`: only what has woken is drawn (#1133), each locket in its fixed place. `ask` is today's question still waiting; `recall` is an old answer brought back up. `seal`: a finished session's seal is
/// unbroken, so a gem on the Focus locket opens it (#259). `map_ready`: something waits at a place outside (#592). `step`: the locket of the place next_step leads to breathes a lantern glow (#904).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(level: usize, progress: coven_meta::xp::Progress, kingdom: (u32, usize), bank: u32, paused: bool, garden: &coven_meta::garden::Garden, caves: &coven_meta::caves::Caves, map_ready: bool, step: coven_meta::next::Step, ask: bool, recall: Option<&str>, save: &coven_meta::Save, art: [&crate::plants::Plants; 3], wish: &str, me: &coven_meta::copy::Bumbleina, seal: bool, jw: &Jewels, bee: crate::chibi::Art, doing: coven_meta::next::Activity, wake: Option<Wake>) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    let woken = |w: Wake| wake::woken(save, w);
    let line = wake.and_then(Wake::line);
    let glow = |w: Wake, c: Vec2| if wake == Some(w) { jw.glow(c, 62.0 * m, fade(LAMP, 0.55)) };
    let point = |w: Wake, c: Vec2| if wake == Some(w) && save.tutorial { ui::control::hand(c + vec2(18.0, 26.0) * m, 34.0 * m) };
    // its parts arrive top to bottom (#357): the top bar, the sky and her, the journal, the lockets on the vanity top
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    // top bar: her moon locket, move bank, settings
    let (lk, player) = (k.p(45.0, 45.0), progress.level());
    let below = vec2(0.0, k.p(0.0, 80.0).y); // popovers hang under the bar
    if woken(Wake::Moon) {
        glow(Wake::Moon, lk);
        draw_circle(lk.x, lk.y, 21.0 * m, SILVER_DEEP);
        ui::moon::draw(lk, 17.0 * m, screens::focus_done::moon_line(&progress).0); // her moon waxes toward the next (#879)
        ui::light::ring(lk, 21.0 * m, 1.5 * m, WHITE);
        let bead = lk + vec2(15.0, 15.0) * m;
        ui::light::dot(bead, 9.0 * m, MOON_NIGHT);
        ui::light::ring(bead, 9.0 * m, 1.5 * m, LAMP);
        text(Style::Number.px(12.0 * m).tint(LAMP), &player.to_string(), vec2(bead.x, bead.y + 4.0 * m), 0.5);
        if tapped(round_hit(lk, 24.0 * m)) {
            let to_go = coven_meta::xp::xp_for(player + 1) - progress.xp;
            screens::popover(lk * vec2(1.0, 0.0) + below, &[format!("level {player}"), format!("full in {} more focus minutes", to_go.div_ceil(coven_meta::xp::XP_PER_MINUTE))], None);
        }
        point(Wake::Moon, lk);
    }
    let x = k.p(80.0, 0.0).x;
    icon::draw(Icon::Moves, vec2(x + 11.0 * m, lk.y), 24.0 * m, WHITE);
    text(Style::Body.px(17.0 * m).tint(SILVER), &bank.to_string(), vec2(x + 28.0 * m, lk.y + 6.0 * m), 0.0);
    let chip = Rect::new(x - 6.0 * m, k.p(0.0, 22.0).y, 28.0 * m + measure(Style::Body.px(17.0 * m), &bank.to_string()) + 12.0 * m, 46.0 * m);
    if tapped(chip) {
        screens::popover(vec2(chip.center().x, below.y), &["your move bank".to_string(), "1 focused minute = 1 move".to_string()], Some(("start a focus", Event::OpenFocus)));
    }
    let gear = k.p(344.0, 45.0);
    icon::draw(Icon::Settings, gear, 40.0 * m, WHITE);
    if tapped(round_hit(gear, 26.0 * m)) {
        ev = Some(Event::OpenSettings);
    }

    stage::part(2, k.r(8.0, 400.0, 374.0, 400.0));
    if paused {
        screens::notice(k.r(69.0, 786.0, 252.0, 19.0), "saving is paused", 1.0); // under the lockets' names
    }

    // the way home: cloud isles climb the sky and arc over her to the castle
    stage::part(1, k.r(0.0, 84.0, 390.0, 340.0));
    let orb = screens::road::way_home(&k, jw, now, kingdom);
    let at = screens::road::road_at(|x, y| k.p(x, y));
    let circles = road_circles(&at, orb.map(|o| o.0), m);
    let hit = circles.iter().position(|&(c, r)| tapped(round_hit(c, r)));
    let on_road = hit.is_some();
    match (hit, orb) {
        (Some(0), Some((c, level))) => screens::popover(vec2(c.x, c.y + 24.0 * m), &[format!("a new spell waits at level {level} ✨")], None),
        (Some(_), _) => {
            screens::popover(vec2(k.p(195.0, 0.0).x, k.p(0.0, 112.0).y), &way_home_lines(), None);
        }
        _ => {}
    }

    // Bumbleina waves hello where the way home arcs over her, on a soft moonlit glow, no ground; the wardrobe opens from her once it is sewn
    jw.glow(k.p(180.0, 312.0), 150.0 * m * (0.95 + 0.05 * (now * 1.2).sin()), fade(GLOW_PINK, 0.16));
    let her = k.r(MAIN_HER.0, MAIN_HER.1, MAIN_HER.2, MAIN_HER.3);
    let glass = match doing { // what is running, in her place's pose (#579)
        coven_meta::next::Activity::Idle => chibi::reaction::draw(bee, chibi::reaction::Reaction::Hello, her),
        coven_meta::next::Activity::Garden => chibi::draw(bee, chibi::Act::Garden, her),
        coven_meta::next::Activity::Kitchen => {
            // her pose is cut at the waist, to sink into the Kitchen's pot, its rim on her crop line
            super::kitchen::pot_body(vec2(her.center().x, her.bottom()), her.w * 0.7, her.h * 0.2, m);
            chibi::draw(bee, chibi::Act::Kitchen, her)
        }
    };
    // the journal has its own place beside her; a tap on it opens the journal, not the wardrobe line
    let jc = k.p(MAIN_JOURNAL.0, MAIN_JOURNAL.1);
    let journal = Rect::new(jc.x - 40.0 * m, jc.y - 45.0 * m, 80.0 * m, 100.0 * m);
    // her thoughts' note overlaps her wide sprite; a tap there opens the wish, not the wardrobe line
    let next = screens::thoughts::next_hint(save, player).map(|(at, name)| (at, super::focus_done::unlock_name(coven_meta::xp::Unlock::Place(name), super::focus_done::Form::Sentence)));
    let wish = if woken(Wake::Garden) { wish } else { "" }; // her wish waits for the garden
    let (journal_up, ask) = (woken(Wake::Journal), ask && woken(Wake::Journal));
    // a dish wish (#866) is a card of its own in the strip beside her, so her rotating thoughts give way to it;
    // a wake line (#1132) outranks both: it is the one new thing this moment. Dishes wait for the kitchen (House).
    let dish = dish_card(save, line);
    let card = dish.map(|d| screens::dish_wish::rect(screens::dish_wish::bubbles(save, d).len())).map(|r| k.r(r.x, r.y, r.w, r.h));
    let thoughts = match (line, dish) {
        (Some(line), _) => vec![line.to_string()],
        (None, Some(_)) => vec![],
        (None, None) => screens::thoughts::list(wish, screens::thoughts::plant_soon(garden) && woken(Wake::Garden), ask, next),
    };
    let note = screens::thoughts::rect(&k, k.r(MAIN_NOTE.0, MAIN_NOTE.1, MAIN_NOTE.2, MAIN_NOTE.3), &thoughts);
    if !on_road && !journal.contains(pointer()) && !note.contains(pointer()) && !card.is_some_and(|c| c.contains(pointer())) {
        // her clothes are in the House's wardrobe once it is there; before that she only giggles, no mention of one (#1347)
        let wardrobe = wardrobe_open(save);
        if ui::control::tap(glass, (!wardrobe).then_some("hehe, that tickles ✨")).tapped {
            ev = Some(Event::OpenWardrobe);
        }
    }

    // Bumbleina's wish (#14), pointing to her face
    // her thoughts take turns (#661); a hint or why-not bubble takes over while it's up
    let face = screens::her_face().unwrap_or(glass.center());
    if let Some(d) = dish {
        ev = screens::dish_wish::draw(&k, save, d, art, face, now).or(ev);
    }
    let tapped_thought = screens::thoughts::draw(&k, note, face, &thoughts, now);
    if wish_tapped(tapped_thought, wish, line) {
        let step = garden.wish_step(caves, save.want);
        let (lines, go) = wish_card(save.want, step, me);
        screens::popover_marked(vec2(note.center().x, note.bottom()), &lines, go, Some(1)); // her one line, lit
    }
    // the journal: her diary, tilted; while today's question waits, a pink glow behind it and the "?" gem on its corner
    if journal_up {
        stage::part(2, journal);
        glow(Wake::Journal, jc);
        screens::SCENE_TEX.with(|tex| {
            let Some(t) = tex.get().map(|t| &t[0]) else { return };
            let h = 66.0 * m;
            let w = h * t.width() / t.height();
            if ask {
                jw.glow(jc, 52.0 * m, fade(GLOW_PINK, 0.3 + 0.06 * (now * 2.0).sin()));
            }
            draw_texture_ex(t, jc.x - w / 2.0, jc.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: -0.12, ..Default::default() });
            if ask {
                screens::notify_dot(jw, jc + vec2(w * 0.42, -h * 0.42), 9.5 * m, "?", now);
            }
            text(Style::CharmLabel.px(14.0 * m).tint(SILVER), "journal", vec2(jc.x, jc.y + h / 2.0 + 18.0 * m), 0.5);
        });
        point(Wake::Journal, jc);
        if tapped(journal) {
            ev = Some(Event::OpenJournal);
        }
    }
    // now and then Bumbleina brings an old answer back up, in a speech bubble by her
    if let Some(line) = recall {
        let lines = wrap(Style::Speech.px(13.0 * m), line, 196.0 * m);
        let h = 30.0 + 19.0 * lines.len() as f32;
        let mut words = vec![(Style::Small, "from the journal", 11.0, LABEL, 20.0)];
        words.extend(lines.iter().enumerate().map(|(i, l)| (Style::Speech, l.as_str(), 13.0, BLUSH, 40.0 + 19.0 * i as f32)));
        screens::written(&k, k.r(20.0, 420.0 - h, 218.0, h), 2.0, &words);
    }

    stage::part(3, k.r(8.0, 500.0, 374.0, 340.0));

    // the vanity top, and over it the Play locket with Focus, the House and the Map on one orbit round it
    let ty = 812.0;
    let (t0, t1) = (k.p(8.0, ty), k.p(382.0, ty));
    jw.glow((t0 + t1) / 2.0, 200.0 * m, GLOW_LAVENDER.with_alpha(0.1));
    draw_rectangle(t0.x, t0.y, t1.x - t0.x, 10.0 * m, TAG_INK);
    draw_rectangle(t0.x, t0.y + 10.0 * m, t1.x - t0.x, k.p(0.0, 900.0).y - t0.y, NIGHT_FACE);
    jewel::silver_line(t0, t1, 3.0 * m);
    jewel::silver_line(k.p(8.0, ty + 10.0), k.p(382.0, ty + 10.0), 1.0 * m);

    let pc = k.p(MAIN_PLAY.x, MAIN_PLAY.y);
    let orbit: Vec<Vec2> = (0..120).map(|i| pc + Vec2::from_angle(i as f32 * TAU / 120.0 + now * 0.02) * MAIN_ORBIT * m).collect();
    dotted_ring(&orbit, 5.0 * m, 0.8 * m, fade(SILVER, 0.28));
    let [fc, house, map, charms] = MAIN_LOCKETS.map(|a| pc + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT * m);
    let lr = 35.0 * m;
    if Locket::new(fc, lr, Gem::SKY).label("focus").draw(jw, &|c| icon::stars(icon::Stars::Focus, c, m)).tapped {
        ev = Some(Event::OpenFocus);
    }
    if seal {
        // a finished session's seal waits: its gem sits on the locket, and wins the tap (#259)
        let c = fc + vec2(26.0, -26.0) * m;
        screens::notify_dot(jw, c, 9.0 * m, "", now);
        if tapped(round_hit(c, 24.0 * m)) {
            ev = Some(Event::OpenSeal);
        }
    }
    use coven_meta::next::Step;
    let lantern = |c: Vec2| jw.glow(c, (62.0 + 6.0 * (now * 2.2).sin()) * m, fade(LAMP, 0.55));
    match step {
        Step::Play => {}
        Step::Feed | Step::Kitchen if woken(Wake::House) => lantern(house),
        Step::Feed | Step::Kitchen => {}
        _ if woken(Wake::Garden) => lantern(map),
        _ => {}
    }
    if woken(Wake::House) {
        glow(Wake::House, house);
        if Locket::new(house, lr, Gem::AMBER).bright().label("house").draw(jw, &|c| icon::stars(icon::Stars::House, c, m)).tapped {
            ev = Some(Event::OpenHouse);
        }
        point(Wake::House, house);
    }
    if woken(Wake::Garden) {
        glow(Wake::Garden, map);
        glow(Wake::Caves, map);
        if Locket::new(map, lr, Gem::MINT).label("map").draw(jw, &|c| icon::stars(icon::Stars::Map, c, m)).tapped {
            ev = Some(Event::OpenMap);
        }
        point(Wake::Garden, map);
        point(Wake::Caves, map);
    }
    if woken(Wake::Charms) {
        // her magic (#1306): a little orb of this week's light, where Feed's locket was
        glow(Wake::Charms, charms);
        if Locket::new(charms, lr, Gem::ROSE).label("charms").draw(jw, &|c| screens::mana_orb(c, 15.0 * m, 0.55, now, 0.0, Some(0.3), Some(Gem::VIOLET), m)).tapped {
            ev = Some(Event::OpenCharms);
        }
        point(Wake::Charms, charms);
    }
    if woken(Wake::Garden) && map_ready && matches!(step, Step::Play | Step::Feed | Step::Kitchen) {
        screens::notify_dot(jw, map + vec2(26.0, -26.0) * m, 9.0 * m, "", now); // the places outside have something ready (#592)
    }
    // Play: the same locket, bigger, holding the spell as its Door (#600); a pink halo marks it the main way in
    let pr = 62.0 * m;
    jw.glow(pc, (150.0 + 12.0 * (now * 1.4).sin()) * m, GLOW_PINK.with_alpha(0.22));
    if Locket::new(pc, pr, Gem::VIOLET).label(&format!("play · {level}")).draw(jw, &|c| {
        screens::spell(jw, c, pr / 1.08, 10, 0, screens::Spell::Door, now, m); // its outer ring on the locket's
    }).tapped {
        ev = Some(Event::OpenLevel);
    }
    ev
}

/// The dish wish's card, if one shows: a wake line (#1132) outranks it, and dishes wait for the kitchen.
fn dish_card(save: &coven_meta::Save, line: Option<&str>) -> Option<coven_meta::kitchen::Dish> {
    save.dish_want.filter(|_| line.is_none() && wake::woken(save, Wake::House) && (!save.ladder || save.progress.level() >= coven_meta::kitchen::wakes())) // the House wakes before the kitchen (#1303)
}

/// A tap on her opens the wardrobe: only once the House has woken and its wardrobe is there (#1347).
fn wardrobe_open(save: &coven_meta::Save) -> bool {
    wake::woken(save, Wake::House) && screens::house_map::shown("wardrobe", save)
}

/// Her wish line was tapped (not while a wake line stands in for her thoughts).
fn wish_tapped(tapped: Option<usize>, wish: &str, line: Option<&str>) -> bool {
    tapped == Some(0) && !wish.is_empty() && line.is_none()
}

/// Main's way-home tap circles, in mock px about each `road_at` point: the isles (0), then the castle (1), which is
/// drawn 30,22 to its right and below. They follow the road's bend, clear of her.
pub(crate) const ROAD_TAP_AT: [Vec2; 2] = [Vec2::ZERO, vec2(30.0, 10.0)];
pub(crate) const ROAD_TAP_R: [f32; 2] = [34.0, 40.0];
/// The road's tap circles on Main, first tapped wins: the sealed orb's first (#868), since it floats inside the isles'
/// squares, then the isles' and the castle's.
pub(crate) fn road_circles(at: &[Vec2; 11], orb: Option<Vec2>, m: f32) -> Vec<(Vec2, f32)> {
    orb.map(|c| (c, (screens::road::ORB_R + 4.0) * m)).into_iter().chain((0..=10).map(|i| (at[i] + ROAD_TAP_AT[i / 10] * m, ROAD_TAP_R[i / 10] * m))).collect()
}
/// Where she floats on Main (mock px x, y, w, h): her sprite is fitted into it, feet on its bottom, so she is 268 tall
/// about (180, 312).
pub(crate) const MAIN_HER: (f32, f32, f32, f32) = (80.0, 178.0, 200.0, 268.0);
/// Her thoughts' note on Main (mock px x, y, w, h); it wins taps where it overlaps her.
pub(crate) const MAIN_NOTE: (f32, f32, f32, f32) = (260.0, 300.0, 126.0, 72.0);
/// The journal's centre on Main, mock px: right of her under her thoughts, clear of the road and the lockets.
pub(crate) const MAIN_JOURNAL: (f32, f32) = (332.0, 448.0);
/// Play's centre on Main, mock px, and the orbit round it that the four small lockets sit on.
pub(crate) const MAIN_PLAY: Vec2 = vec2(195.0, 646.0);
pub(crate) const MAIN_ORBIT: f32 = 136.0;
/// Focus, the House, the Map and Charms (#1306) on the orbit, degrees (y down): 30° above and below level.
pub(crate) const MAIN_LOCKETS: [f32; 4] = [210.0, 150.0, 30.0, 330.0];

/// Her ask while the wish's seed waits on mana; the colour and resource words come in from the name table (#383).
pub(crate) fn plant_line(colour: &str, mana: &str) -> String {
    format!("we need {} {colour} {mana} to plant it! a level makes more ✨", coven_meta::garden::POUR)
}

/// The wish card (#236, #694): the wish, one line in her voice for the step you're on, and that step's button.
pub(crate) fn wish_card(want: Option<coven_meta::garden::Species>, step: coven_meta::want::WishStep, me: &coven_meta::copy::Bumbleina) -> (Vec<String>, Option<(&'static str, Event)>) {
    use coven_meta::want::WishStep::*;
    let Some(w) = want.filter(|_| step != NoWish) else { return (vec!["no wish yet".into(), me.fill("{they} will make a wish when you next open the garden ✨")], None) };
    let (n, cave) = (w.name(), w.grows_in_caves());
    let colour = screens::colour_name(if cave { coven_meta::garden::PURPLE } else { coven_meta::garden::GREEN });
    let (line, go) = match step {
        NoWish | Seed => (format!("can we win a level? i'd love a {n} seed ✨"), ("play", Event::OpenLevel)),
        Plant { mana: false } => (plant_line(colour, screens::MANA), ("play", Event::OpenLevel)),
        Plant { mana: true } => (format!("can we plant the {n} seed? ✨"), ("plant it", if cave { Event::OpenCaves } else { Event::OpenPot })),
        Focus => ("it needs one more focus to bloom!".into(), ("start a focus", Event::OpenFocus)),
        Harvest(_) if cave => (format!("the {n} bloomed! can we pick it?"), ("harvest", Event::OpenCaves)),
        Harvest(pot) => (format!("the {n} bloomed! can we pick it?"), ("harvest", Event::OpenPotBloom(pot))),
        Feed => (format!("can i taste the {n}? ✨"), ("feed", Event::OpenFeed)),
        Cook => (format!("can we cook with the {n}? ✨"), ("cook", Event::OpenKitchen)),
        Collect => ("dinner is ready!".into(), ("collect", Event::OpenKitchen)),
    };
    (vec![format!("my wish: {n}"), line], Some(go))
}

#[cfg(test)]
mod wish_card_tests {
    use super::*;
    use coven_meta::{garden::Species, want::WishStep::*};

    #[test]
    fn the_plant_line_follows_the_name_table() {
        let _serial = crate::ui::local::serial();
        assert_eq!(plant_line("moss", "energy"), "we need 3 moss energy to plant it! a level makes more ✨");
        assert!(plant_line(screens::colour_name(coven_meta::garden::GREEN), screens::MANA).contains(&format!("3 {} {}", coven_meta::garden::GEM_NAMES[3], screens::MANA)));
    }

    #[test]
    fn every_wish_step_has_its_button_and_one_line() {
        let _serial = crate::ui::local::serial();
        let w = Some(Species::Corn);
        let me = coven_meta::copy::Bumbleina::default();
        let cases = [
            (Seed, ("play", Event::OpenLevel), "corn seed"),
            (Plant { mana: false }, ("play", Event::OpenLevel), "we need 3"),
            (Plant { mana: true }, ("plant it", Event::OpenPot), "can we plant the corn seed?"),
            (Focus, ("start a focus", Event::OpenFocus), "one more focus to bloom"),
            (Harvest(2), ("harvest", Event::OpenPotBloom(2)), "the corn bloomed"),
            (Feed, ("feed", Event::OpenFeed), "can i taste the corn?"),
        ];
        for (step, go, says) in cases {
            let (lines, got) = wish_card(w, step, &me);
            assert_eq!(got, Some(go), "{step:?}");
            assert_eq!((lines.len(), lines[1].contains(says)), (2, true), "{step:?}: {lines:?}");
        }
        let (lines, go) = wish_card(Some(Species::Glowcap), Plant { mana: false }, &me);
        assert_eq!((go, lines[1].contains(screens::colour_name(coven_meta::garden::PURPLE))), (Some(("play", Event::OpenLevel)), true));
        assert_eq!(wish_card(Some(Species::Glowcap), Plant { mana: true }, &me).1, Some(("plant it", Event::OpenCaves)));
        assert_eq!(wish_card(Some(Species::Glowcap), Harvest(3), &me).1, Some(("harvest", Event::OpenCaves)));
        assert_eq!(wish_card(w, NoWish, &me).1, None);
        assert_eq!(wish_card(None, NoWish, &me).1, None);
    }

    #[test]
    fn plant_it_opens_the_garden_on_a_plot() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::{Garden, GREEN, POUR};
        let mut g = Garden { seeds: vec![Species::Pumpkin, Species::Glowcap, Species::Kale, Species::Pumpkin, Species::BokChoy], ..Default::default() };
        g.mana[GREEN as usize] = POUR;
        let want = Some(Species::BokChoy);
        let step = g.wish_step(&Default::default(), want);
        assert_eq!(wish_card(want, step, &coven_meta::copy::Bumbleina::default()).1, Some(("plant it", Event::OpenPot)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wake_line_outranks_the_dish_card_and_the_wish_tap() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        s.progress.xp = coven_meta::xp::xp_for(30);
        s.dish_want = Some(coven_meta::kitchen::Dish::BerryBowl);
        s.ladder = true;
        assert!(dish_card(&s, None).is_none(), "the card waits for Wake::House");
        s.woke.push(Wake::House);
        assert!(dish_card(&s, None).is_some() && wish_tapped(Some(0), "corn", None));
        let line = Some("a new thing");
        assert!(dish_card(&s, line).is_none() && !wish_tapped(Some(0), "corn", line));
    }

    #[test]
    fn her_tap_opens_the_wardrobe_only_once_the_house_wakes() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        s.ladder = true;
        s.progress.xp = coven_meta::xp::xp_for(2);
        assert!(super::screens::house_map::shown("wardrobe", &s), "level 2 has the wardrobe's level");
        assert!(!wardrobe_open(&s), "the House is still hidden: she giggles");
        s.woke.push(Wake::House);
        assert!(wardrobe_open(&s));
    }

    #[test]
    fn main_road_taps_cover_every_isle_and_miss_her() {
        let _serial = crate::ui::local::serial();
        use super::{ROAD_TAP_AT, ROAD_TAP_R};
        use macroquad::prelude::{vec2, Rect};
        let at = super::screens::road::road_at(vec2);
        // each isle as drawn: (44 − 1.4i) px wide, 139/160 as tall at most, from c − (w/2, 0.62h); it must sit inside its circle
        for (i, &c) in at.iter().enumerate().take(10) {
            let (w, h) = (44.0 - 1.4 * i as f32, (44.0 - 1.4 * i as f32) * 139.0 / 160.0);
            for corner in [vec2(0.0, 0.0), vec2(w, 0.0), vec2(0.0, h), vec2(w, h)] {
                assert!((corner - vec2(w / 2.0, 0.62 * h)).length() <= ROAD_TAP_R[0], "isle {i} pokes out of its tap circle");
            }
            let _ = c;
        }
        // she (her box on Main, mock px) answers the poke line, so no road circle may reach into her: her head (the
        // box's middle 70%) and, from a quarter down, her wings and body (the whole width); the top corners are empty
        let (x, y, w, h) = MAIN_HER;
        for her in [Rect::new(x + 0.15 * w, y, 0.7 * w, h), Rect::new(x, y + 0.25 * h, w, 0.75 * h)] {
            for (i, &c) in at.iter().enumerate() {
                let p = c + ROAD_TAP_AT[i / 10];
                let nearest = vec2(p.x.clamp(her.x, her.right()), p.y.clamp(her.y, her.bottom()));
                assert!((nearest - p).length() >= ROAD_TAP_R[i / 10], "road circle {i} overlaps her");
            }
        }
        // the sealed orb's drawn disc (#868) stays off her too, at every lit
        for lit in 0..=6usize {
            let o = super::screens::road::orb_at(at[lit.saturating_sub(1)], lit, 1.0);
            for her in [Rect::new(x + 0.15 * w, y, 0.7 * w, h), Rect::new(x, y + 0.25 * h, w, 0.75 * h)] {
                let nearest = vec2(o.x.clamp(her.x, her.right()), o.y.clamp(her.y, her.bottom()));
                assert!((nearest - o).length() >= super::screens::road::ORB_R, "the orb at lit {lit} overlaps her");
            }
            let head = Rect::new(x + 0.15 * w, y, 0.7 * w, h); // not her wing box: at lits 2-4 the label must pass under her wing's empty corner
            assert!(!head.overlaps(&super::screens::road::orb_label(o, 1.0, lit)), "the orb's label at lit {lit} runs under her head");
        }
        // her girl art is ~200 wide, so her tap rect reaches into the note's left edge; draw skips her line there
        let note = Rect::new(super::MAIN_NOTE.0, super::MAIN_NOTE.1, super::MAIN_NOTE.2, super::MAIN_NOTE.3);
        assert!(Rect::new(x, y, w, h).overlaps(&note), "she no longer overlaps the note; drop the note skip in draw");
        assert!(note.contains(vec2(270.0, 330.0)), "the overlap strip must be the note's");
    }

    #[test]
    fn the_sealed_orb_answers_its_own_tap() {
        let _serial = crate::ui::local::serial();
        use macroquad::prelude::vec2;
        let at = super::screens::road::road_at(vec2);
        for lit in 0..=6usize {
            let orb = super::screens::road::orb_at(at[lit.saturating_sub(1)], lit, 1.0);
            let circles = road_circles(&at, Some(orb), 1.0);
            let first = circles.iter().position(|&(c, r)| (orb - c).abs().max_element() <= r); // the square each answers in
            assert_eq!(first, Some(0), "lit {lit}: the orb's centre opens the road, not the orb");
            let (_, r) = circles[0];
            for (i, &c) in at.iter().enumerate().take(10) {
                assert!((orb - c).abs().max_element() > r, "lit {lit}: the orb's square covers isle {i}'s tap centre");
            }
        }
    }

    #[test]
    fn main_journal_misses_the_road_and_the_lockets() {
        let _serial = crate::ui::local::serial();
        use super::{MAIN_JOURNAL, MAIN_LOCKETS, MAIN_ORBIT, MAIN_PLAY, ROAD_TAP_AT, ROAD_TAP_R};
        use macroquad::prelude::{vec2, Rect, Vec2};
        // the journal's tap rect as drawn
        let page = Rect::new(MAIN_JOURNAL.0 - 40.0, MAIN_JOURNAL.1 - 45.0, 80.0, 100.0);
        assert!(page.y >= super::MAIN_NOTE.1 + super::MAIN_NOTE.3, "the journal reaches up into her thoughts' note");
        for (i, &c) in super::screens::road::road_at(vec2).iter().enumerate() {
            let p = c + ROAD_TAP_AT[i / 10];
            let nearest = vec2(p.x.clamp(page.x, page.right()), p.y.clamp(page.y, page.bottom()));
            assert!((nearest - p).length() >= ROAD_TAP_R[i / 10], "road circle {i} overlaps the journal");
        }
        // each small locket answers taps 10 px past its radius of 35
        for a in MAIN_LOCKETS {
            let c = MAIN_PLAY + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT;
            let nearest = vec2(c.x.clamp(page.x, page.right()), c.y.clamp(page.y, page.bottom()));
            assert!((nearest - c).length() >= 45.0, "the journal overlaps the locket at {a}°");
        }
    }
}
