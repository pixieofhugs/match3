//! "Main", the hub (#398, #406, from main.rs): the top bar, the way home, her and her thoughts, the journal and
//! the lockets round Play.
use crate::frame::Kit;
use super::*;
use coven_meta::wake::{self, Wake};

/// The castle's popover, on Main and on the Isle (#975, #983): one meaning for the castle, no count (its label has it).
pub(crate) fn way_home_lines() -> [String; 2] {
    ["the way home".to_string(), "each challenge you win is a step closer".to_string()]
}

/// Played minutes raise a dawn behind her, up to three fifths of the sky after two hours.
fn dawn(played: u32) {
    let (since, leaving) = ui::motion::arrival();
    let rise = if leaving { 1.0 } else { ui::light::ease(since / 0.7) };
    let (w, h) = (screen_width(), screen_height());
    let height = h * 0.6 * (played.min(120) as f32 / 120.0) * rise;
    if height <= 0.0 { return; }
    let edge = |t| {
        let e = ui::light::ease(t);
        (h - height * t, mix(DAWN_PEACH, DAWN_PINK, e).with_alpha(0.59 * (1.0 - e).powf(1.6)))
    };
    // Adjacent edges share vertex colours, so the fade stays continuous on every screen size.
    let mut bottom = edge(0.0);
    for i in 1..=12 {
        let top = edge(i as f32 / 12.0);
        quad(vec2(0.0, bottom.0), vec2(w, bottom.0), vec2(w, top.0), vec2(0.0, top.0), bottom.1, top.1);
        bottom = top;
    }
}

/// Main shows the player's level, move bank, kingdom progress (wins and total levels) and the level to play.
/// Tapping Bumbleina opens the wardrobe once it wakes on the Isle. Until then it makes her giggle.
/// Her wish and journal sit beside her. Focus, Isle and Charms orbit Play as they wake.
/// A new `wake` replaces her thoughts and marks its locket with a glow and guide hand. `ask` marks today's
/// unanswered question and `recall` brings back an old answer. A waiting `seal` opens from the Focus locket.
/// `isle_ready` marks an awake destination with something ready. The next `step` gives its locket a lantern glow.
/// The top bar has the mana crown: sockets for each colour with a job, filled toward its next spend; tap opens "your
/// mana" (#1505).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(kit: &Kit, level: usize, progress: coven_meta::xp::Progress, kingdom: (u32, usize), bank: u32, paused: bool, garden: &coven_meta::garden::Garden, isle_ready: bool, step: coven_meta::next::Step, ask: bool, recall: Option<(&str, &str)>, save: &coven_meta::Save, wish: &str, seal: bool, doing: coven_meta::next::Activity, wake: Option<Wake>, focus: Option<&screens::focus_run::Status>, journeys: &screens::journeys::JourneysUi) -> Option<Event> {
    let Kit { art, jw, bee, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    dawn(save.today.played_min());
    screens::journeys::main_sky(journeys, jw, &k, save, now);
    let mut ev = None;
    let woken = |w: Wake| wake::woken(save, w);
    let line = wake.and_then(Wake::line);
    let glow = |w: Wake, c: Vec2| if wake == Some(w) { jw.glow(c, 62.0 * m, fade(LAMP, 0.55)) };
    let point = |w: Wake, c: Vec2| if wake == Some(w) && save.tutorial { ui::control::hand(c + vec2(18.0, 26.0) * m, 34.0 * m) };
    // its parts arrive top to bottom (#357): the top bar, the sky and her, the journal, Play and the lockets round it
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
    let crown = k.p(CROWN.0, CROWN.1); // her mana balance (#1505): fills, no numbers
    let open = crown_open(save);
    for c in (0..6).filter(|&c| open[c]) {
        let at = crown + Vec2::from_angle(crate::crown_angle(c)) * CROWN_R * m;
        screens::hud::mana_socket(jw, at, CROWN_SOCKET_R * m, c, crown_fill(&save.garden.mana, &save.research, c), 0.0, m, now);
    }
    if open.contains(&true) && ui::control::tap(Rect::new(crown.x - 30.0 * m, crown.y - 26.0 * m, 60.0 * m, 52.0 * m), None).tapped {
        screens::popover(vec2(crown.x, below.y), &crown_lines(&save.garden.mana, &save.research, open), None);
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
        (Some(0), Some((c, level))) => screens::popover(vec2(c.x, c.y + 24.0 * m), &[format!("a new spell waits at Challenge {level} ✨")], None),
        (Some(_), _) => {
            screens::popover(vec2(k.p(195.0, 0.0).x, k.p(0.0, 112.0).y), &way_home_lines(), None);
        }
        _ => {}
    }

    // Bumbleina waves hello under the way home, in a soft moonlit glow.
    jw.glow(k.p(180.0, 312.0), 150.0 * m * (0.95 + 0.05 * (now * 1.2).sin()), fade(GLOW_PINK, 0.16));
    let her = k.r(MAIN_HER.0, MAIN_HER.1, MAIN_HER.2, MAIN_HER.3);
    let glass = match doing { // what is running, in her place's pose (#579)
        coven_meta::next::Activity::Idle => chibi::reaction::draw(bee, chibi::reaction::Reaction::Hello, her),
        coven_meta::next::Activity::Garden => chibi::draw(bee, chibi::Act::Garden, her),
        // whole beside her: the waist-cut Kitchen pose only fits inside the Kitchen (#1458)
        coven_meta::next::Activity::Kitchen => chibi::reaction::draw(bee, chibi::reaction::Reaction::Hello, her),
    };
    if doing == coven_meta::next::Activity::Kitchen {
        let (pc, s) = pot_at(her);
        super::kitchen::cooking_pot(jw, pc, s, get_time() as f32);
    }
    // The journal beside her takes its own taps.
    let jc = k.p(MAIN_JOURNAL.0, MAIN_JOURNAL.1);
    let journal = Rect::new(jc.x - 40.0 * m, jc.y - 45.0 * m, 80.0 * m, 100.0 * m);
    // Her wish note overlaps her sprite and takes its own taps.
    let next = screens::thoughts::next_line(save, player, |p| super::focus_done::unlock_name(coven_meta::xp::Unlock::Place(p), super::focus_done::Form::Sentence));
    let (journal_up, ask) = (woken(Wake::Journal), ask && woken(Wake::Journal));
    // a dish wish (#866) is a card of its own in the strip beside her, so her thoughts move under her, its line leading;
    // a wake line (#1132) outranks both: it is the one new thing this moment. Dishes wait for the kitchen (House).
    let dish = dish_card(save, line);
    let wish = her_wish(save, wish, dish);
    let card = dish.map(|d| screens::dish_wish::rect(screens::dish_wish::bubbles(save, d).len())).map(|r| k.r(r.x, r.y, r.w, r.h));
    let mut thoughts = match line {
        Some(line) => vec![line.to_string()],
        None => screens::thoughts::list(wish, screens::thoughts::plant_soon(garden) && woken(Wake::Garden), ask, next),
    };
    // under a dish card the recall has no bubble of its own, so it joins her thoughts (#1637)
    let (x, y, w, h) = if dish.is_some() { MAIN_NOTE_DISH } else { MAIN_NOTE };
    if let (Some(_), Some((_, answer))) = (dish, recall) {
        let r = k.r(x, y, w, h); // her words only, cut to the 4 lines the cloud clears the cart locket with
        thoughts.push(screens::thoughts::clip(answer, 4, |a| format!("from the journal: \"{a}\""), |t| screens::thoughts::wrap_in(r, t, k.m).len()));
    }
    let note = screens::thoughts::rect(&k, k.r(x, y, w, h), &thoughts);
    if !on_road && !journal.contains(pointer()) && !note.contains(pointer()) && !card.is_some_and(|c| c.contains(pointer())) {
        let answer = her_tap(save);
        if ui::control::tap(glass, answer.err()).tapped {
            ev = answer.ok();
        }
    }

    // Bumbleina's wish (#14), pointing to her face
    // her thoughts take turns (#661); a hint or why-not bubble takes over while it's up
    let face = screens::her_face().unwrap_or(glass.center());
    if let Some(d) = dish {
        ev = screens::dish_wish::draw(&k, save, d, art, face, now).or(ev);
    }
    let tapped_thought = screens::thoughts::draw(&k, note, face, &thoughts, now);
    if wish_tapped(tapped_thought, wish, line) && dish.is_some() {
        ev = wish_tap(save, dish); // the dish line answers as its card does
    } else if wish_tapped(tapped_thought, wish, line) {
        let step = save.crop_step();
        let (lines, go) = wish_card(save.want, step, screens::focus_setup::last_length(save));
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
    // now and then Bumbleina brings an old answer back up, in a speech bubble by her; under a dish card her note has its spot
    if let Some((line, _)) = recall.filter(|_| dish.is_none()) {
        let lines = wrap(Style::Speech.px(13.0 * m), line, 196.0 * m);
        let h = 30.0 + 19.0 * lines.len() as f32;
        let mut words = vec![(Style::Small, "from the journal", 11.0, LABEL, 20.0)];
        words.extend(lines.iter().enumerate().map(|(i, l)| (Style::Speech, l.as_str(), 13.0, BLUSH, 40.0 + 19.0 * i as f32)));
        screens::written(&k, k.r(RECALL_X, RECALL_BOTTOM - h, RECALL_W, h), 2.0, &words);
    }

    stage::part(3, k.r(8.0, 500.0, 374.0, 340.0));

    // Play and the smaller lockets on its orbit.
    let pc = k.p(MAIN_PLAY.x, MAIN_PLAY.y);
    let orbit: Vec<Vec2> = (0..120).map(|i| pc + Vec2::from_angle(i as f32 * TAU / 120.0 + now * 0.02) * MAIN_ORBIT * m).collect();
    dotted_ring(&orbit, 5.0 * m, 0.8 * m, fade(SILVER, 0.28));
    let [fc, isle, charms] = MAIN_LOCKETS.map(|a| pc + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT * m);
    let lr = 35.0 * m;
    if Locket::new(fc, lr, Gem::SKY).label("focus").draw(jw, &|c| icon::stars(icon::Stars::Focus, c, m)).tapped {
        ev = Some(Event::OpenFocus);
    }
    if coven_meta::shop::cart_open(save) {
        let cart = pc - vec2(0.0, MAIN_ORBIT * m);
        if Locket::new(cart, 26.0 * m, Gem::ROSE).label("shop").draw(jw, &|c| {
            for stroke in screens::house_map::strokes("moth tailor", c, 0.36 * m) {
                crate::ui::light::light(&stroke, 1.0, CREAM, 1.0, m);
            }
        }).tapped {
            ev = Some(Event::OpenMoth);
        }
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
    if woken(Wake::Garden) || woken(Wake::House) {
        if lights_isle(step) { lantern(isle); }
        for w in [Wake::Garden, Wake::House, Wake::Cart, Wake::Table, Wake::Study, Wake::Records, Wake::Wardrobe, Wake::Caves] { glow(w, isle); }
        if Locket::new(isle, lr, Gem::MINT).label("isle").draw(jw, &|c| icon::stars(icon::Stars::Map, c, m)).tapped {
            ev = Some(Event::OpenIsle);
        }
        for w in [Wake::Garden, Wake::House, Wake::Cart, Wake::Table, Wake::Study, Wake::Records, Wake::Wardrobe, Wake::Caves] { point(w, isle); }
        if isle_ready && step == Step::Play {
            screens::notify_dot(jw, isle + vec2(26.0, -26.0) * m, 9.0 * m, "", now);
        }
    }
    if woken(Wake::Charms) {
        // the journey (#1466): the active journey's picture, where her magic's orb was
        let journey = save.body_charms.journeys.active.or(save.body_charms.journeys.paused.first().copied()).map_or(coven_meta::body_charm::Journey::Body, |a| a.journey);
        glow(Wake::Charms, charms);
        if step == Step::See(Wake::Charms) { lantern(charms); } // the journeys wait on their own locket (#1633)
        if Locket::new(charms, lr, Gem::ROSE).label("journey").draw(jw, &|c| screens::journeys::icon(jw, &save.body_charms, journey, c, 34.0 * m, now)).tapped {
            ev = Some(Event::OpenCharms);
        }
        point(Wake::Charms, charms);
    }
    // Play: the same locket, bigger, holding the spell as its Door (#600); a pink halo marks it the main way in
    let pr = 62.0 * m;
    jw.glow(pc, (150.0 + 12.0 * (now * 1.4).sin()) * m, GLOW_PINK.with_alpha(0.22));
    // while a spell runs it rests, the star filling in its Door, and its label is the timer (#1459)
    let label = if focus.is_some() { String::new() } else { format!("play · Challenge {level}") };
    let play = Locket::new(pc, pr, Gem::VIOLET).dim(focus.is_some()).label(&label).draw(jw, &|c| match focus {
        Some(f) => screens::spell(jw, c, pr / 1.08, f.n, f.lit, screens::Spell::Lit, now, m),
        None => screens::spell(jw, c, pr / 1.08, 10, 0, screens::Spell::Door, now, m), // its outer ring on the locket's
    });
    if let Some(f) = focus {
        let hit = between_lockets(screens::focus_run::status_line(f, vec2(pc.x, pc.y + pr + 24.0 * m), 11.5 * m, m, isle_zone_x(isle.x, m)), isle.x, m);
        if play.tapped || ui::control::tap(hit, None).tapped {
            ev = Some(Event::OpenFocus);
        }
    } else if play.tapped {
        ev = Some(Event::OpenLevel);
    }
    ev
}

/// The left edge of the Isle locket's labelled tap zone (its 35 px ring, or its short label, plus 4: 39 px out).
fn isle_zone_x(isle_x: f32, m: f32) -> f32 {
    ui::control::labelled_zone(vec2(isle_x, 0.0), 35.0 * m, 0.0, m).x
}

/// The status line's tap box, trimmed to stop short of the Isle locket's zone so it never steals its taps.
/// The Focus locket's zone (y 529-645) sits above the line (y 708-756), so only the right edge needs it.
fn between_lockets(hit: Rect, isle_x: f32, m: f32) -> Rect {
    let r = hit.right().min(isle_zone_x(isle_x, m));
    Rect::new(hit.x, hit.y, (r - hit.x).max(0.0), hit.h)
}

/// The dish wish's card, if one shows: a wake line (#1132) outranks it, and dishes wait for the kitchen.
fn dish_card(save: &coven_meta::Save, line: Option<&str>) -> Option<coven_meta::kitchen::Dish> {
    save.dish_want.filter(|_| line.is_none() && wake::woken(save, Wake::House) && (!save.ladder || save.progress.level() >= coven_meta::kitchen::wakes())) // the House wakes before the kitchen (#1303)
}

/// A tap on her opens the wardrobe: only once the House has woken and its wardrobe is there (#1347).
fn her_tap(save: &coven_meta::Save) -> Result<Event, &'static str> {
    if screens::house_map::awake("wardrobe", save) {
        Ok(Event::OpenWardrobe)
    } else {
        Err("hehe, that tickles ✨")
    }
}

/// The top-bar crown's centre, mock px: the gains on FocusRun, FocusDone and the break fly here.
pub(crate) const CROWN: (f32, f32) = (205.0, 45.0);
/// The top-bar crown's ring and socket sizes, mock px.
const CROWN_R: f32 = 20.0;
const CROWN_SOCKET_R: f32 = 8.0;

/// How full colour `c`'s socket is: what she has toward its next spend (0 to 1). A learned, unbuilt place's build
/// cost (the cheapest, if several) is that spend (#1626).
fn crown_fill(mana: &[u32; 6], research: &coven_meta::research::Research, c: usize) -> f32 {
    use coven_meta::{barn::LIGHT_COST, garden::POUR, research::{Study, COST}};
    let build = Study::ALL.iter().filter(|&&s| research.learned(s) && !research.built(s)).flat_map(|s| s.cost()).filter(|&&(k, _)| k as usize == c).map(|&(_, n)| n).min();
    let next = build.unwrap_or([POUR, coven_meta::kitchen::fire_cost(1), LIGHT_COST, POUR, COST, POUR][c]);
    mana[c].min(next) as f32 / next as f32
}

/// Which colours show (#1131: hidden until woken), GEMS order: a colour shows once she can earn or spend it. Its place has
/// woken (amber the kitchen, sun the Barn, mint the garden, sky the study, violet the Caves), a learned blueprint's build
/// costs it, or the runes have woken (attune pours any colour).
fn crown_open(save: &coven_meta::Save) -> [bool; 6] {
    use coven_meta::research::Study;
    let woken = |w: Wake| wake::woken(save, w);
    let place = [false, woken(Wake::House), save.built_barn().is_some(), woken(Wake::Garden), woken(Wake::Study), save.caves_built()];
    let builds = |c: usize| Study::ALL.iter().any(|&s| save.research.learned(s) && s.cost().iter().any(|&(k, _)| k as usize == c));
    std::array::from_fn(|c| place[c] || woken(Wake::Runes) || builds(c))
}

/// The crown's popover: the balance per open colour with what it spends on today.
fn crown_lines(mana: &[u32; 6], research: &coven_meta::research::Research, open: [bool; 6]) -> Vec<String> {
    // sun says what it does today; switch to "feeds the animals" when #1532 lands
    let job = ["luck for gifts", "lights the kitchen fire", "lights a lantern", "waters and pours", "studies new places", "wakes the caves' nooks"];
    let mut lines = vec![format!("your {}", screens::MANA)];
    lines.extend((0..6).filter(|&c| open[c]).map(|c| format!("{} {} · {}", screens::colour_name(c as u8), mana[c], job[c])));
    let full = |c: usize| crown_fill(mana, research, c) >= 1.0;
    let rose_only = open[0] && !full(0) && (1..6).all(|c| !open[c] || full(c)); // the board pays no rose (#1610)
    lines.push(format!("{}a focus seal makes more ✨", if rose_only { "" } else { "a challenge or " }));
    lines
}

/// Her wish line among her thoughts: a crop wish waits for the garden, a dish wish for its card (#1488), so a dish line
/// never opens the crop card.
fn her_wish<'a>(save: &coven_meta::Save, wish: &'a str, dish: Option<coven_meta::kitchen::Dish>) -> &'a str {
    let shows = if save.dish_want.is_some() { dish.is_some() } else { wake::woken(save, Wake::Garden) };
    if shows { wish } else { "" }
}

/// What a tap on her wish line opens itself: a dish card's own event; None leaves it to the crop wish card.
fn wish_tap(save: &coven_meta::Save, dish: Option<coven_meta::kitchen::Dish>) -> Option<Event> {
    dish.map(|d| screens::dish_wish::cloud_event(save, d))
}

/// The cooking pot beside her (#1458): its centre and its px per Kitchen mock px, from her rect.
fn pot_at(her: Rect) -> (Vec2, f32) {
    let s = her.w * 0.28 / 63.0;
    (vec2(her.x + her.w * 0.9, her.bottom() - 36.0 * s), s)
}

/// The journal recall's bubble by her feet, mock px: its left, width and bottom (it grows up with its lines).
const RECALL_X: f32 = 20.0;
const RECALL_W: f32 = 218.0;
const RECALL_BOTTOM: f32 = 420.0;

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
/// Her thoughts' note while a dish card fills the strip right of her (#1488): under her, left of her cooking pot and the
/// card, over the shop.
pub(crate) const MAIN_NOTE_DISH: (f32, f32, f32, f32) = (100.0, 378.0, 126.0, 72.0);
/// The journal's centre on Main, mock px: right of her under her thoughts, clear of the road and the lockets.
pub(crate) const MAIN_JOURNAL: (f32, f32) = (332.0, 448.0);
/// Play's centre on Main, mock px, and the orbit round it that the small lockets sit on.
pub(crate) const MAIN_PLAY: Vec2 = vec2(195.0, 646.0);
pub(crate) const MAIN_ORBIT: f32 = 136.0;
/// Focus, Isle and Charms orbit Play, in degrees clockwise from the right.
pub(crate) const MAIN_LOCKETS: [f32; 3] = [210.0, 30.0, 330.0];

/// Her ask while the wish's seed waits on mana, in the shared "needs N colour mana" wording (#383, #1479).
pub(crate) fn plant_line(colour: u8, cost: u32) -> String {
    format!("the seed {}", screens::needs_mana(cost, colour))
}

/// The wish card (#236, #694): the wish, one line in her voice for the step you're on, and that step's button.
pub(crate) fn wish_card(want: Option<coven_meta::garden::Species>, step: coven_meta::want::WishStep, last_length: u32) -> (Vec<String>, Option<(&'static str, Event)>) {
    use coven_meta::want::WishStep::*;
    let Some(w) = want else { return (vec![], None) };
    let (n, cave) = (w.name(), w.grows_in_caves());
    let colour = if cave { coven_meta::garden::PURPLE } else { coven_meta::garden::GREEN };
    let (line, go) = match step {
        NoWish | Seed => (format!("can we win a challenge? i'd love a {n} seed ✨"), ("play", Event::OpenLevel)),
        Plant { mana: false } => (plant_line(colour, if cave { coven_meta::garden::POUR } else { w.rarity().pour() }), ("play", Event::OpenLevel)),
        Plant { mana: true } => (format!("can we plant the {n} seed? ✨"), ("plant it", if cave { Event::OpenCaves } else { Event::OpenPot })),
        Focus { left } => (if left <= last_length { "one more focus and it blooms! \u{2728}".into() } else { format!("{left} more focused minutes to bloom \u{2728}") }, ("start a focus", Event::OpenFocus)),
        Harvest(_) if cave => (format!("the {n} bloomed! can we pick it?"), ("harvest", Event::OpenCaves)),
        Harvest(pot) => (format!("the {n} bloomed! can we pick it?"), ("harvest", Event::OpenPotBloom(pot))),
        Feed => (format!("can i taste the {n}? ✨"), ("feed", Event::OpenFeed)),
        Cook => (format!("can we cook with the {n}? ✨"), ("cook", Event::OpenKitchen)),
        Collect => {
            debug_assert!(false, "crop_step never collects: dishes go through dish_wish");
            ("dinner is ready!".into(), ("collect", Event::OpenKitchen)) // harmless fallback in release
        }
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
        let cost = coven_meta::garden::Rarity::Moonkissed.pour();
        assert!(plant_line(coven_meta::garden::GREEN, cost).contains(&format!("needs {cost} {} {}", coven_meta::garden::GEM_NAMES[3], screens::MANA)));
    }

    #[test]
    fn every_wish_step_has_its_button_and_one_line() {
        let _serial = crate::ui::local::serial();
        let w = Some(Species::Corn);
        let cases = [
            (Seed, ("play", Event::OpenLevel), "corn seed"),
            (Plant { mana: false }, ("play", Event::OpenLevel), "needs 3"),
            (Plant { mana: true }, ("plant it", Event::OpenPot), "can we plant the corn seed?"),
            (Focus { left: 5 }, ("start a focus", Event::OpenFocus), "one more focus and it blooms"),
            (Harvest(2), ("harvest", Event::OpenPotBloom(2)), "the corn bloomed"),
            (Feed, ("feed", Event::OpenFeed), "can i taste the corn?"),
        ];
        for (step, go, says) in cases {
            let (lines, got) = wish_card(w, step, 5);
            assert_eq!(got, Some(go), "{step:?}");
            assert_eq!((lines.len(), lines[1].contains(says)), (2, true), "{step:?}: {lines:?}");
        }
        let (lines, go) = wish_card(Some(Species::Glowcap), Plant { mana: false }, 5);
        assert_eq!((go, lines[1].contains(screens::colour_name(coven_meta::garden::PURPLE))), (Some(("play", Event::OpenLevel)), true));
        assert_eq!(wish_card(Some(Species::Glowcap), Plant { mana: true }, 5).1, Some(("plant it", Event::OpenCaves)));
        assert_eq!(wish_card(Some(Species::Glowcap), Harvest(3), 5).1, Some(("harvest", Event::OpenCaves)));
        // a moonkissed wish asks for its own pour, not the flat one (#1548)
        let (lines, _) = wish_card(Some(Species::Tomato), Plant { mana: false }, 5);
        assert!(lines[1].contains(&format!("needs {} ", coven_meta::garden::Rarity::Moonkissed.pour())), "{lines:?}");
        assert_eq!(wish_card(None, NoWish, 5).1, None);
        assert_eq!(wish_card(w, Focus { left: 20 }, 5).0[1], "20 more focused minutes to bloom \u{2728}", "a 5-minute dial needs more than one focus");
    }

    #[test]
    fn plant_it_opens_the_garden_on_a_plot() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::{Garden, GREEN, POUR};
        let mut g = Garden { seeds: vec![Species::Pumpkin, Species::Glowcap, Species::Kale, Species::Pumpkin, Species::BokChoy], ..Default::default() };
        g.mana[GREEN as usize] = POUR;
        let want = Some(Species::BokChoy);
        let step = g.wish_step(&Default::default(), want);
        assert_eq!(wish_card(want, step, 5).1, Some(("plant it", Event::OpenPot)));
    }

    #[test]
    fn a_harvested_wish_cooks_until_the_table_wakes() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::fresh();
        s.woke.push(Wake::Garden);
        s.want = Some(Species::Corn);
        s.garden.food = vec![Species::Corn];
        assert_eq!(wish_card(s.want, s.crop_step(), 5).1, Some(("play", Event::OpenLevel)), "no kitchen yet: play, not cook (#1538)");
        s.woke.push(Wake::House);
        assert_eq!(wish_card(s.want, s.crop_step(), 5).1, Some(("cook", Event::OpenKitchen)), "no tea table yet");
        s.woke.push(Wake::Table);
        assert_eq!(wish_card(s.want, s.crop_step(), 5).1, Some(("feed", Event::OpenFeed)));
    }
}

/// Whether the held step lights the Isle's lantern: every step but Play and the journeys, which sit on the Charms locket.
fn lights_isle(step: coven_meta::next::Step) -> bool {
    !matches!(step, coven_meta::next::Step::Play | coven_meta::next::Step::See(Wake::Charms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journeys_light_the_charms_locket_not_the_isle() {
        let _serial = crate::ui::local::serial();
        use coven_meta::next::Step;
        assert!(!lights_isle(Step::See(Wake::Charms)) && !lights_isle(Step::Play));
        assert!(lights_isle(Step::See(Wake::Study)) && lights_isle(Step::Cook) && lights_isle(Step::Harvest(0)));
    }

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
    fn a_dish_card_keeps_her_words_and_its_line_taps_as_the_card() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        s.woke.extend([Wake::Garden, Wake::House]);
        let d = coven_meta::kitchen::Dish::BerryBowl;
        s.dish_want = Some(d);
        let dish = dish_card(&s, None);
        assert!(dish.is_some());
        let wish = her_wish(&s, "can we make berry bowl?", dish);
        let thoughts = screens::thoughts::list(wish, true, false, None);
        assert_eq!((thoughts[0].as_str(), thoughts.len()), ("can we make berry bowl?", 2), "her line leads, her other thoughts stay");
        assert!(wish_tapped(Some(0), wish, None));
        assert_eq!(wish_tap(&s, dish), Some(screens::dish_wish::cloud_event(&s, d)), "the card answers for the dish, not a crop popover");
        s.dish_want = None;
        assert_eq!((her_wish(&s, "corn", None), wish_tap(&s, None)), ("corn", None), "a crop wish opens its wish card");
    }

    #[test]
    fn a_dish_wish_before_its_card_has_no_line() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        (s.ladder, s.progress.xp) = (true, coven_meta::xp::xp_for(30));
        s.woke.push(Wake::Garden);
        s.dish_want = Some(coven_meta::kitchen::Dish::BerryBowl);
        let dish = dish_card(&s, None);
        assert!(dish.is_none(), "the House sleeps");
        let wish = her_wish(&s, "can we make berry bowl?", dish);
        assert!(!wish_tapped(Some(0), wish, None), "no dish line to open the crop card");
    }

    #[test]
    fn the_note_clears_the_dish_card_the_journal_the_shop_the_recall_and_the_pot() {
        let _serial = crate::ui::local::serial();
        use macroquad::prelude::{vec2, Rect};
        let (x, y, w, h) = MAIN_NOTE_DISH;
        let journal = Rect::new(MAIN_JOURNAL.0 - 40.0, MAIN_JOURNAL.1 - 45.0, 80.0, 100.0);
        let cart = MAIN_PLAY - vec2(0.0, MAIN_ORBIT);
        let shop = crate::ui::control::labelled_zone(cart, 26.0, 0.0, 1.0); // its ring and label's tap zone (r 26 + 4)
        let (pc, s) = pot_at(Rect::new(MAIN_HER.0, MAIN_HER.1, MAIN_HER.2, MAIN_HER.3));
        let pot = Rect::new(pc.x - 38.0 * s, pc.y - 16.0 * s, 76.0 * s, 56.0 * s); // handle to handle, the lid to the flames
        for lines in 1..=4 { // "i have a question for you in the journal!" wraps to 4
            let note = screens::thoughts::grow(Rect::new(x, y, w, h), lines, 1.0);
            for n in 0..=4 {
                assert!(!note.overlaps(&screens::dish_wish::rect(n)), "{lines}-line note under a {n}-bubble card");
            }
            assert!(!note.overlaps(&journal) && !note.overlaps(&shop) && !note.overlaps(&pot), "{lines}-line note: {note:?}");
            let recall = Rect::new(RECALL_X, RECALL_BOTTOM - 49.0, RECALL_W, 49.0); // one line: the recall waits under a dish card
            assert!(note.overlaps(&recall), "the recall has the note's spot, so main_screen::draw skips it under a dish card");
            assert!(note.x >= 0.0 && note.right() <= 390.0);
        }
    }

    #[test]
    fn a_dish_wish_has_her_words() {
        let _serial = crate::ui::local::serial();
        let lines = coven_meta::journal::Lines::parse(include_str!("../../../assets/bumbleina.txt")).unwrap();
        let mut s = coven_meta::Save::new();
        s.dish_want = Some(coven_meta::kitchen::Dish::BerryBowl);
        let said = screens::wish(&Default::default(), &lines, &s);
        assert!(said.contains("berry bowl"), "{said}");
    }

    #[test]
    fn the_crown_shows_the_balance_per_colour() {
        let _serial = crate::ui::local::serial();
        let mana = [0, 2, 2, 4, 5, 99];
        let fills: Vec<f32> = (0..6).map(|c| crown_fill(&mana, &Default::default(), c)).collect();
        assert_eq!(fills, [0.0, 1.0, 2.0 / 3.0, 1.0, 0.5, 1.0], "a socket is full once it can pay its next spend");
        let lines = crown_lines(&mana, &Default::default(), [true; 6]);
        assert_eq!(lines.len(), 8);
        assert!(lines[3].starts_with("sun 2 · ") && lines[5].starts_with("sky 5 · ") && lines[6].starts_with("violet 99 · "));
        assert_eq!(crown_lines(&mana, &Default::default(), [false, false, false, true, false, false]).len(), 3, "only open colours get a line");
        assert!(lines[7].contains("a challenge or"), "sun and sky are short too: the board helps");
        let only_rose = crown_lines(&[0, 2, 3, 4, 10, 99], &Default::default(), [true; 6]);
        assert_eq!(only_rose[7], "a focus seal makes more ✨", "only rose is short: the board pays no rose (#1610)");
    }

    #[test]
    fn a_learned_unbuilt_place_sets_the_sockets_goal() {
        let _serial = crate::ui::local::serial();
        use coven_meta::research::Study;
        let mut r = coven_meta::research::Research::default();
        r.learned.push(Study::BarnPlans); // learned, not built: 6 sun and 3 mint, not LIGHT_COST 3
        assert_eq!(crown_fill(&[0, 0, 3, 3, 0, 0], &r, 2), 0.5, "3 sun toward the 6-sun build");
        assert_eq!(crown_fill(&[0, 0, 3, 3, 0, 0], &r, 3), 1.0);
        r.built.push(Study::BarnPlans);
        assert_eq!(crown_fill(&[0, 0, 3, 0, 0, 0], &r, 2), 1.0, "built: back to the lantern's 3");
    }

    #[test]
    fn the_crown_waits_for_each_colour_to_wake() {
        let _serial = crate::ui::local::serial();
        use coven_meta::research::Study;
        let mut s = coven_meta::Save::fresh();
        assert_eq!(crown_open(&s), [false; 6], "a fresh save shows no crown");
        s.garden.mana = [5; 6];
        assert_eq!(crown_open(&s), [false; 6], "a first win's mana opens nothing before its place wakes");
        let mut want = [false; 6];
        for c in [3, 1, 4, 2, 5] {
            match c {
                2 => s.research.grant(Study::BarnPlans),
                5 => s.research.grant(Study::CavesMap),
                _ => s.woke.push([Wake::Moon, Wake::House, Wake::Moon, Wake::Garden, Wake::Study][c]),
            }
            want[c] = true;
            assert_eq!(crown_open(&s), want, "colour {c}'s socket appears with its place");
        }

        let mut s = coven_meta::Save::fresh();
        s.research.learned.push(Study::BarnPlans);
        assert!(crown_open(&s)[2] && s.built_barn().is_none(), "sun shows before the Barn build spends it");
        s.research.learned.push(Study::CavesMap);
        assert!(crown_open(&s)[5], "violet shows before the Caves build spends it");
        s.research.learned.push(Study::PatternBook);
        assert!(crown_open(&s)[0], "rose shows once a learned build costs it");
        s.woke.push(Wake::Runes);
        assert_eq!(crown_open(&s), [true; 6], "attune pours any colour once the runes wake");
    }

    #[test]
    fn her_tap_opens_the_wardrobe_only_once_the_house_wakes() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::fresh();
        assert_eq!(her_tap(&s), Err("hehe, that tickles ✨"));
        s.progress.xp = coven_meta::xp::xp_for(2);
        assert_eq!(her_tap(&s), Err("hehe, that tickles ✨"), "the House is still hidden");
        s.woke.push(Wake::House);
        assert_eq!(her_tap(&s), Err("hehe, that tickles ✨"), "the wardrobe is the last room");
        s.research.grant(coven_meta::research::Study::PatternBook); // studied and built (#1545), then its wake
        s.woke.push(Wake::Wardrobe);
        assert_eq!(her_tap(&s), Ok(Event::OpenWardrobe));
    }

    #[test]
    fn main_road_taps_cover_every_isle_and_miss_her() {
        let _serial = crate::ui::local::serial();
        use super::{ROAD_TAP_AT, ROAD_TAP_R};
        use macroquad::prelude::{vec2, Rect};
        let at = super::screens::road::road_at(vec2);
        // The four isle textures repeat along the road; check each one's own height.
        for i in 0..10 {
            let w = 44.0 - 1.4 * i as f32;
            let h = w * [139.0, 120.0, 136.0, 145.0][i % 4] / 160.0;
            for corner in [vec2(0.0, 0.0), vec2(w, 0.0), vec2(0.0, h), vec2(w, h)] {
                assert!((corner - vec2(w / 2.0, 0.62 * h)).length() <= ROAD_TAP_R[0], "isle {i} pokes out of its tap circle");
            }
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
    fn the_labelled_locket_zones_do_not_overlap() {
        let _serial = crate::ui::local::serial();
        use crate::ui::{control::labelled_zone, text::measure_offscreen};
        use macroquad::prelude::Vec2;
        let small = |s: &str| measure_offscreen(Style::CharmLabel, 14.0, s);
        let [focus, isle, journey] = MAIN_LOCKETS.map(|a| MAIN_PLAY + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT);
        let shop = MAIN_PLAY - vec2(0.0, MAIN_ORBIT);
        let zones = [
            labelled_zone(focus, 35.0, small("focus"), 1.0),
            labelled_zone(isle, 35.0, small("isle"), 1.0),
            labelled_zone(journey, 35.0, small("journey"), 1.0),
            labelled_zone(shop, 26.0, small("shop"), 1.0),
            labelled_zone(MAIN_PLAY, 62.0, measure_offscreen(Style::CharmLabel, 16.0, "play \u{b7} Challenge 100"), 1.0),
        ];
        assert_eq!((zones[0].w, zones[3].w), (78.0, 60.0), "39 and 30 px out");
        for (i, a) in zones.iter().enumerate() {
            for b in &zones[i + 1..] {
                assert!(!a.overlaps(b), "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn status_line_hit_clears_the_locket_zones() {
        let _serial = crate::ui::local::serial();
        use macroquad::prelude::{Rect, Vec2};
        let [_, isle, _] = MAIN_LOCKETS.map(|a| MAIN_PLAY + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT);
        // the widest line seen: x 105-285 mock, around Play's centre
        let hit = super::between_lockets(Rect::new(105.0, 708.0, 180.0, 48.0), isle.x, 1.0);
        assert!(hit.w > 100.0 && hit.x == 105.0, "{hit:?}");
        assert!(hit.right() <= super::isle_zone_x(isle.x, 1.0), "the line's box reaches a locket zone: {hit:?}");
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
