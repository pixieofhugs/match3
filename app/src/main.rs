mod blockers;
mod dev;
mod chibi;
mod effects;
mod frame;
mod gravity;
mod jewel;
mod log;
mod platform;
mod play;
mod plants;
mod screen;
mod screens;
mod sky;
mod sfx;
mod stage;
mod store;
mod tour;
mod ui;
use dev::{dev, step};
use play::*;
use ui::motion;
use coven_core::{parse, win_rate, Cell, Game, Level, Power, Rng, Step, COLOR_NAMES};
use crate::ui::local::Local;
use coven_meta::satchel::{Satchel, CHARMS, IN_LEVEL, NAMES, UNLOCK_AT};
use coven_meta::records::{self, Records};
use coven_meta::tutorial;
use ui::icon::{self, Gem, Icon, MOON_GLOW};
use ui::state::{Shape, State};
use ui::control::{self, blocked, header, lockets, round_hit, tapped, Charm, CharmKind, Link, Locket, Pill, Plate, RoundButton, Segmented, Tail, TextField, Tile, Toggle};
use jewel::{draw_circle, draw_circle_lines, keys, Dust, Jewels, Pose, GEMS, LIGHT};
use macroquad::audio;
use macroquad::prelude::*;
use screen::{Effect, Event, Screen};
// the page change's drawing: these shadow the prelude's, so a part's arrival applies to everything drawn in it (#357)
use stage::{draw_arc, draw_ellipse, draw_ellipse_lines, draw_line, draw_mesh, draw_poly, draw_poly_lines, draw_rectangle, draw_texture_ex, draw_triangle};
use std::collections::VecDeque;
use ui::text::{measure, text, text_box, text_mid, wrap, Drop, Pen, Style};
use ui::theme::*;
use ui::frame::*;
use ui::goal::*;
// explicit, so it wins over the macroquad prelude's PINK
use ui::theme::PINK;

/// How long Main shows a newly woken thing's line (#1132).
/// The current screen transition (#90): how backdrops fade, and whether taps are held.
static SHOWN: Local<(motion::Shown, bool)> = Local::new((motion::SETTLED, false));
/// A button's tick waits for the end of the frame, so a bigger sound for the same press can replace it (#250).
static TICK: Local<bool> = Local::new(false);
/// A press that counts as a tap: none while a screen is coming in or going out, or on Bumbleina's bubble.
fn pressed() -> bool {
    tap_now() && !screens::bubble_eats()
}
/// A press while no screen is moving, whatever it lands on.
fn tap_now() -> bool {
    press_edge() && stage::live()
}
/// A press while no screen is moving, before any part's liveness (the hold tracker's: a part says live as it draws).
fn press_edge() -> bool {
    (is_mouse_button_pressed(MouseButton::Left) || FAKE.get().is_some() || TOUCHED.get()) && !SHOWN.get().1
}
/// A full-screen dim layer, faded with the transition and never scaled by it.
fn backdrop(c: Color) {
    crate::ui::text::lint_new_frame(); // what was drawn so far is hidden under it, so the text lint drops it
    push_camera_state();
    set_default_camera();
    // raw: the scrim fades by its own `scrim`, not also by the popup layer's alpha
    stage::draw_rectangle_raw(0.0, 0.0, screen_width(), screen_height(), fade(c, SHOWN.get().0.scrim));
    pop_camera_state();
}
/// Draws what follows in the transition's pose; `unpose` puts the camera back and adds the veil.
fn pose(s: motion::Shown) {
    let (w, h) = (screen_width(), screen_height());
    let z = 2.0 * s.scale;
    set_camera(&Camera2D { target: vec2(w, h) / 2.0, zoom: vec2(z / w, z / h), offset: vec2(0.0, -2.0 * s.rise), ..Default::default() });
}
fn unpose(s: motion::Shown) {
    set_default_camera();
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, fade(NIGHT, s.veil));
}

/// An editor pill's tap: its exact rect. The kit's 44 px minimum would overlap the editor's tight rows and fire two pills.
fn pill_hit(r: Rect, p: Vec2) -> bool {
    r.contains(p)
}

/// Left-to-right button row; returns true on the frame it's tapped.
struct Row {
    x: f32,
    y: f32,
    h: f32,
}
impl Row {
    /// A pill button: secondary (dark, silver) or `primary` pink; `gem` puts that gem's sigil at its left.
    fn pill(&mut self, w: f32, label: &str, primary: bool, gem: Option<(&Jewels, u8)>) -> bool {
        let r = Rect::new(self.x, self.y, w, self.h);
        self.x += w + self.h * 0.2;
        let (m, now) = (self.h / 44.0, get_time() as f32);
        let pill = if primary { Pill::primary(r, "") } else { Pill::secondary(r, "") };
        pill.scale(m / Mock::new().m).paint(); // the editor sizes by its own unit
        let hit = pressed() && pill_hit(r, pointer());
        if hit {
            control::landed(r);
        }
        let pen = if primary { Style::Heading.tint(WHITE) } else { Style::Body.tint(SILVER) };
        let shift = if gem.is_some() { r.h * 0.3 } else { 0.0 };
        text_mid(pen.px(r.h * 0.5), label, r.center() + vec2(shift, 0.0), 0.5);
        if let Some((jw, g)) = gem {
            jw.draw(g, vec2(r.x + r.h * 0.6, r.center().y), r.h * 0.3, now, 0, Pose::default());
        }
        hit
    }
    fn btn(&mut self, w: f32, label: &str) -> bool {
        self.pill(w, label, false, None)
    }
    fn label(&mut self, w: f32, s: &str) {
        text(Style::Body.px(self.h * 0.55).tint(LABEL), s, vec2(self.x + w / 2.0, self.y + self.h * 0.68), 0.5);
        self.x += w + self.h * 0.2;
    }
}



use std::f32::consts::TAU;


fn conf() -> Conf {
    // a SIGILS_FRAMES run turns vsync off, so a frame's time is what it costs, not the wait for the display; a SIGILS_STEP run too, since a hidden window gets few vsyncs
    // Android sleeps the loop until a frame is asked for, so a backgrounded game idles at 0% CPU (#997)
    let platform = miniquad::conf::Platform { swap_interval: (dev().frames.is_some() || step().is_some()).then_some(0), blocking_event_loop: cfg!(target_os = "android"), ..Default::default() };
    Conf { window_title: "Starshine Sigils".into(), window_width: 540, window_height: 960, high_dpi: true, sample_count: 4, platform, ..Default::default() }
}

fn dealt(l: &Level, n: usize, seed: u64, save: &coven_meta::Save) -> Play {
    Play { hint_after: hint_after(n, &save.progress), low: save.lowest_colour(), ..Play::dealt(l, n, seed, coven_meta::caves::palette(n - 1, l.colors, l.needs(4), save.caves_awake())) }
}

#[macroquad::main(conf)]
async fn main() {
    // shortcut: levels are read from this source checkout on desktop; fine while the only dev machine is this one.
    set_pc_assets_folder(concat!(env!("CARGO_MANIFEST_DIR"), "/../levels"));
    let mut levels = Vec::new();
    while let Ok(text) = load_string(&format!("{:04}.txt", levels.len() + 1)).await {
        match parse(&text) {
            Ok(l) => levels.push(l),
            Err(e) => panic!("level {:04}.txt: {e}", levels.len() + 1),
        }
    }
    assert!(!levels.is_empty(), "no levels found");
    log::install_panic_hook();
    log::log("open", "");
    log::log_exits(&platform::new_exits());
    if let Some(addr) = log::RECEIVER.filter(|a| cfg!(target_os = "android") && !a.is_empty()) {
        std::thread::spawn(move || loop {
            if let Err(e) = log::upload(&log::path(), addr) {
                eprintln!("upload: {e}"); // offline or receiver down: the lines wait for the next try
            }
            std::thread::sleep(std::time::Duration::from_secs(300));
        });
    }
    let (mut stats, mut fingers) = (log::Stats::default(), 0);
    let mut star_rng = Rng::new(42);
    let stars: Vec<Vec2> = (0..70).map(|_| vec2(star_rng.below(1000) as f32, star_rng.below(1000) as f32) / 1000.0).collect();
    // a night sky with a sparkle up before the art loads, so the window never sits blank
    let u = screen_width().min(screen_height() * 0.5625) / 540.0;
    clear_background(NIGHT);
    for s in &stars {
        draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, WHITE.with_alpha(0.35));
    }
    jewel::sparkle(vec2(screen_width(), screen_height()) / 2.0, 14.0 * u, 0.0, WHITE.with_alpha(0.9));
    next_frame().await;
    let mut seed = if step().is_some() { dev().deal.clone().and_then(|n| n.parse().ok()).unwrap_or(1) } else { (miniquad::date::now() * 1000.0) as u64 }; // a SIGILS_STEP run deals the same board (SIGILS_DEAL=n picks which)
    let (store, mut save) = store::Store::open();
    // the debug blocks below change the save, so they only run on a memory-only SIGILS_BANK save
    let test_run = store::test_bank().is_some();
    let (mut idx, mut rate, mut save_err) = (save.progress.start(levels.len()), None, None);
    let mut pl = dealt(&levels[idx], idx + 1, seed, &save);
    if let Some(n) = dev::pick_level(levels.len(), test_run) {
        (idx, pl) = (n - 1, dealt(&levels[n - 1], n, seed, &save));
    }
    // a level left mid-play when the app was killed comes back as it was, under Pause (#633); one that can't replay is dropped
    let resumed = match save.run.take().filter(|r| r.level < levels.len()).and_then(|r| Play::resume(&levels[r.level], &r, &save)) {
        Some(p) => {
            (idx, seed, save.run) = (p.rec.level, p.rec.seed, Some(p.rec.clone()));
            pl = p;
            true
        }
        None => false,
    };
    let mut clock = screens::focus_run::Clock::new();
    dev::away(&mut save, clock.now, test_run);
    // a clock set back while the app was killed: last_open is the last wall time seen, so shift the session back against it (#507)
    launch_shift(&mut save, clock.now);
    let was_open = save.rewards.last_open; // before open moves it
    save.open(clock.now, screens::focus_done::local_offset(clock.now)); // seeds the roll, flags a return (and its reunion) after 3+ days away
    // the hidden pay-rate trial (#906): today's arm, and yesterday's numbers once per bonus day, kept out of desktop test runs
    let mut noted_day = 0;
    note_day(&mut save, clock.now, test_run, &mut noted_day);
    if let (Some(t), true) = (was_open, save.focus.as_ref().is_some_and(|s| s.ended.is_none())) {
        clock.resume_from(t); // the dead process's gap gets close_away + the screen log (#1022)
    }
    clock.tick(&mut save, false, true);
    let settled = screens::focus_done::settle(&mut save, clock.now);
    store.write(&save); // pay what the clock says since the last run (touch always changes the save)
    let mut from: Vec<Screen> = vec![]; // the screens that opened this one, nearest last (a place, Pause, BankEmpty), so closing returns there
    let mut fresh: Option<(coven_meta::wake::Wake, f64)> = None; // the wake this visit introduced (#1132) and when; Main shows its line for WAKE_SECS
    let mut nudge = false; // the stop nudge (#107) is up over Win or OutOfMoves
    let mut access = screens::focus_setup::Access::new();
    let mut recent = Vec::new(); // apps recently in front, read when the block-list opens
    let mut labels = std::collections::HashMap::new(); // their names, read with them
    let mut bell = screens::focus_setup::Access::new();
    // SIGILS_SCREEN opens on a screen (dev.rs); a real launch opens where she left off
    let first = match screen::first(store.unreadable, save.bumbleina.is_some(), save.gifted, save.loop_pending, save.focus.as_ref().map(|s| s.phase(clock.now)), save.roll_due()) {
        _ if !store.unreadable && screens::focus_setup::waiting_is_fresh(&mut save, coven_meta::bonus::day(clock.now, screens::focus_done::local_offset(clock.now))) => Screen::FocusSetup,
        Screen::Main if resumed => Screen::Pause, // a moment over the board before it plays on
        first => first,
    };
    let mut mode = dev::pick_mode(test_run, first);
    dev::end_board(&mut pl, &mut mode, test_run);
    dev::empty_bank_for_bankempty(mode, &mut save, test_run);
    // screen-local picks: the focus dial (minutes, finger on it), the herbarium [tab, row], and Bumbleina (Create's draft while it's open)
    let mut face_down = platform::FaceDown::default();
    let (mut touch0, mut drifted, mut missed_logged) = (None::<Vec2>, false, false); // a touch that drifts is a scroll, not fabric (#1030)
    let (mut focus_pick, mut herb) = (screens::focus_setup::FocusPick::from_save(&save), [dev().herb.as_deref().and_then(|v| v.parse().ok()).unwrap_or(0), 0]);
    let mut garden_since = 0; // when the Garden last opened, for the time to the next FocusSetup
    let mut gift_preview = screens::feed::parcel::Preview::from_env();
    let mut barn = screens::barn::BarnUi::default();
    let mut barn_home = screens::barn::homecoming::Homecoming::new();
    // the Feed screen's pick (FeedPick)
    let mut feed_pick = screens::feed::FeedPick::default();
    let mut feed_ui = screens::feed::FeedUi::default();
    let mut kitchen = screens::kitchen::KitchenUi::default();
    let mut garden = screens::garden::GardenUi::default();
    let mut place = screens::place::PlaceUi::default();
    let mut caves = screens::caves::CavesUi::default();
    let mut moth = screens::moth::MothUi::default();
    let mut jars = screens::jars::JarsUi::default();
    let mut journal = screens::journal::JournalUi::default();
    let mut journeys = screens::journeys::JourneysUi::default();
    let mut charms = screens::charms::CharmsUi::default();
    let mut starlight = screens::starlight::StarlightUi::default();
    let mut reveal = screens::recipe_reveal::RecipeRevealUi::default();
    let mut records_ui = screens::records::RecordsUi::default();
    let mut shelf = screens::shelf_sheet::ShelfSheetUi::default();
    let mut swish = screens::swish::SwishUi::default();
    let mut apps_ui = screens::apps::AppsUi::default();
    let mut bank_ui = screens::bank_empty::BankEmptyUi::default();
    let mut over = screens::break_over::BreakOverUi::default();
    let mut room = screens::charms_room::CharmsRoomUi::default();
    let mut study = screens::coop_study::CoopStudyUi::default();
    let mut create = screens::create::CreateUi::default();
    let mut feel_ui = screens::feel::FeelUi::default();
    let mut house = screens::house_map::HouseMapUi::default();
    let mut onboard = screens::onboard::OnboardUi::default();
    let mut poke = screens::poke::PokeUi::default();
    let mut reunion = screens::reunion::ReunionUi::default();
    let mut settings = screens::settings::SettingsUi::default();
    let mut stats_ui = screens::stats::StatsUi::default();
    let mut thoughts = screens::thoughts::ThoughtsUi::default();
    let mut wardrobe = screens::wardrobe::WardrobeUi::default();
    let mut well = screens::well::WellUi::default();
    let mut win_ui = screens::win::WinUi::default();
    let mut charms_ui = screens::body_charms::BodyCharmsUi::default();
    let mut run_ui = screens::focus_run::FocusRunUi::default();
    let mut focus_ui = screens::focus_setup::FocusSetupUi::default();
    let mut focus_done = screens::focus_done::FocusDoneUi::default();
    let mut life = log::Life::new(settled);
        let mut gift_restarts = 0u8; // free "start over"s this gift has used
    let mut gift = pl.rec.gift; // (a resumed run keeps it) that level is the break's welcome-back spell: free, no move drawn from the bank (#301)
    let mut me = save.bumbleina.clone().unwrap_or_default();
    dev::tweak_me(&mut me, &mut save, test_run);
    // the daily questions and Bumbleina's lines; a bad line stops the build's first run, naming the line
    let lines = coven_meta::journal::Lines::parse(include_str!("../../assets/bumbleina.txt")).unwrap_or_else(|e| panic!("assets/bumbleina.txt {e}"));
    let art = std::thread::spawn(|| plants::decode_all(&screens::SCENE_PNG)); // the scenes decode beside the plants
    let her = chibi::Art::worn(&me);
    let sprites = std::thread::spawn(move || chibi::decode(her)); // and her sprites (#779)
    let plants = plants::Plants::new();
    let crystals = plants::Plants::crystals();
    let mushrooms = plants::Plants::mushrooms();
    let art = art.join().expect("art decode");
    screens::set_scenes(&art);
    chibi::warm(her, sprites.join().expect("sprite decode"));
    // what the last level paid into the garden
    let mut paid: (Option<coven_meta::garden::Species>, [u32; 6]) = (None, [0; 6]);
    let shift = dev().day.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run).unwrap_or(0);
    let today = |now: u64| coven_meta::today::day(now, screens::focus_done::local_offset(now)) + shift;
    let test_seed = dev::seed_save(&mut save, test_run, clock.now, &lines, &today, &mut kitchen, &mut garden, &mut caves, &mut barn, &mut reveal, &mut feel_ui);
    let stay_awake = test_run && dev().r#break.as_deref() == Some("cue");
    // desktop testing: K (or SIGILS_PLANTS=1|2|3|4) previews every plant, then every crystal, then every mushroom, in their three stages, then the garden teacups
    let mut show_plants: usize = dev().plants.clone().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) % 5;
    let plant_art = [&plants, &mushrooms, &crystals];
    let jw = Jewels::new();
    let mut bee = chibi::Art::default(); // the art the pages draw; follows `worn` below
    dev::open_on(levels.len(), test_run, &mut mode, &mut idx, &mut stats, &save, clock.now);
    // desktop testing: F in the gallery (or SIGILS_GALLERY=fx) flips to the break and use effects
    let mut fx_page = dev().gallery.as_deref() == Some("fx");
    let controls_page = ["controls", "controls2"].iter().position(|n| dev().gallery.as_deref() == Some(*n)); // the kit's controls in every state (#404)
    let icon_page = dev().gallery.as_deref() == Some("icons"); // the UI's sigil icons (#218)
    let spell_page = dev().gallery.as_deref() == Some("spell"); // the spell in every state (#600)
    let runes_page = dev().gallery.as_deref() == Some("runes"); // the twenty record runes (#922)
    // desktop testing (with SIGILS_BANK): SIGILS_BODY_SWAP=1 loads the Body face from the first hand, to see every Body string follow it
    ui::text::load(test_run && dev().body_swap.is_some());
    let mut music: [Option<audio::Sound>; TRACKS.len()] = Default::default(); // decoded on first need (#344)
    let mut playing = None;
    let mut turns = Turns::default();
    sfx::load().await;
    let over_board = |s: Screen| matches!(s, Screen::LevelStart | Screen::Play | Screen::Pause | Screen::Win | Screen::OutOfMoves | Screen::BankEmpty);
    // screen transitions (#90)
    let mut flow = screen::Flow::new();
    let mut visit = log::Visit::new(mode, get_time());
    // ghost player: SIGILS_GHOST=out.tsv taps a grid over the opening screen, resetting after each tap
    let mut ghost = tour::Ghost::from_env(test_run, mode, &save, tour::Picks { feed: feed_pick, focus: focus_pick, herb, me: me.clone() });
    let mut tour = tour::Tour::from_env(test_run);
    loop {
        if let Some(t) = tour.as_mut() {
            t.frame(mode, &mut flow, &mut save, clock.now);
        }
        fake_taps();
        ui::text::set_hand(me.hand as usize); // Create's picks show live; leaving Create unsaved puts it back
        ui::text::warm();
        if let Some(g) = ghost.as_mut() {
            g.tick(tour::GhostFrame { mode: &mut mode, flow: &mut flow, save: &mut save, pl: &mut pl, idx: &mut idx, seed: &mut seed, clock: &mut clock, nudge: &mut nudge, paid: &mut paid, feed: &mut feed_pick, kitchen: &mut kitchen, focus: &mut focus_pick, herb: &mut herb, me: &mut me });
        }
        control::hold_frame(pointer(), press_edge() && !screens::bubble_eats(), screens::sweep::finger_down(), get_time(), Mock::new().m);
        if control::card_opened() {
            platform::buzz(save.sounds[2], platform::Buzz::LongPress);
        }
        let u = screen_width().min(screen_height() * 0.5625) / 540.0;
        draw_sky(&stars, u);
        let desktop = cfg!(not(target_os = "android"));
        let three = touches().len() >= 3 && fingers < 3; // a three-finger tap, edge-triggered
        fingers = touches().len();
        // every route goes through screen::route, then screen::card; drawing only reports taps
        let mut evs = Vec::new();
        let switches = save.sounds; // music, sound, buzz from Pause and Settings
        sfx::set_on(switches[1] && !test_run); // test runs are silent (#273)
        for (key, ev) in [(KeyCode::E, Event::ToggleEdit), (KeyCode::S, Event::ToggleStats), (KeyCode::A, Event::ToggleGallery)] {
            if is_key_pressed(key) || (three && ev == Event::ToggleStats) {
                evs.push(ev);
            }
        }
        // the letter test keys stay off where letters are typed
        let keys = desktop && test_run && !matches!(mode, Screen::Create | Screen::Onboard(_) | Screen::Journal);
        if frame::tick_clock(frame::Tick { mode, keys, test_run, stay_awake, noted_day: &mut noted_day, save: &mut save, store: &store, clock: &mut clock }) {
            evs.push(Event::EndEarly);
        }
        if keys && is_key_pressed(KeyCode::G) {
            // desktop test key: grant 10 moves
            save.bank.credit(10);
            store.write(&save);
        }
        if keys && is_key_pressed(KeyCode::K) {
            show_plants = (show_plants + 1) % 5;
        }
        if show_plants > 0 {
            dev::plant_preview(show_plants, u, &jw, plant_art);
            shot();
            next_frame().await;
            continue;
        }
        let shown = frame::begin_stage(mode, &flow, save.calm, over_board(mode));
        // a sheet's pick is mid-edit only on the visit it was tapped, however the sheet was left (#281)
        feed_pick.tapped = screens::feed::mid_edit(&feed_pick, matches!(mode, Screen::Feed));
        let on_break = frame::watch_face_down(frame::Watch { mode, save: &save, clock: &mut clock, face_down: &mut face_down, life: &mut life, touch0: &mut touch0, drifted: &mut drifted, missed_logged: &mut missed_logged });
        sky::tick(&mut save, &store, clock.now, screens::focus_done::local_offset(clock.now));
        ui::control::set_glow(save.body_charms.glow_names()); // the journey's charms light wherever a locket hangs (#1470)
        let art = chibi::Art::worn(&me); // the wardrobe's pick, else her title's (Create's draft included)
        // the wardrobe draws its own outfits, so a change there decodes her new sprites on the way out, not mid-door (#851)
        if art != bee && !matches!(mode, Screen::Wardrobe | Screen::MothCart) {
            chibi::preload(art);
            bee = art;
        }
        let kit = frame::Kit { jw: &jw, store: &store, art: plant_art, bee };
        evs = frame::draw_screen(
            frame::Draw {
                mode, u, keys, shown, switches, seed, test_seed, drifted, fresh, today: &today, flow: &flow,
                levels: &mut levels, idx: &mut idx, rate: &mut rate, save_err: &mut save_err,
                save: &mut save, kit: &kit, clock: &mut clock, me: &mut me, lines: &lines, from: &from, stats: &stats,
                fx_page: &mut fx_page, controls_page, icon_page, spell_page, runes_page,
                access: &mut access, bell: &mut bell, recent: &recent, labels: &labels,
                focus_pick: &mut focus_pick, face_down: &mut face_down, gift_preview: &mut gift_preview,
                feed_pick: &mut feed_pick, feed_ui: &mut feed_ui, kitchen: &mut kitchen, garden: &mut garden, place: &mut place, caves: &mut caves, barn: &mut barn, moth: &mut moth, jars: &mut jars, journal: &mut journal, journeys: &mut journeys, charms: &mut charms, starlight: &mut starlight, reveal: &mut reveal, records_ui: &mut records_ui, shelf: &mut shelf, swish: &mut swish, apps_ui: &mut apps_ui, bank_ui: &mut bank_ui, over: &mut over, room: &mut room, study: &mut study, create: &mut create, feel_ui: &mut feel_ui, house: &mut house, onboard: &mut onboard, poke: &mut poke, reunion: &mut reunion, settings: &mut settings, stats_ui: &mut stats_ui, thoughts: &mut thoughts, wardrobe: &mut wardrobe, well: &mut well, win_ui: &mut win_ui, charms_ui: &mut charms_ui, run_ui: &mut run_ui, focus_ui: &mut focus_ui, focus_done: &mut focus_done, barn_home: &mut barn_home, herb: &mut herb,
                gift: &mut gift, gift_restarts: &mut gift_restarts, nudge: &mut nudge, paid: &mut paid, pl: &mut pl,
            },
            evs,
        );
        frame::apply_effects(
            frame::Apply { desktop, on_break, paid_seed: paid.0, mode: &mut mode, idx: &mut idx, seed: &mut seed, gift: &mut gift, gift_restarts: &mut gift_restarts, nudge: &mut nudge, garden_since: &mut garden_since, fresh: &mut fresh, flow: &mut flow, from: &mut from, recent: &mut recent, labels: &mut labels, stats: &mut stats, me: &mut me, focus_pick: &mut focus_pick, kitchen: &mut kitchen, garden: &mut garden, caves: &mut caves, barn: &mut barn, moth: &mut moth, jars: &mut jars, journal: &mut journal, journeys: &mut journeys, charms: &mut charms, starlight: &mut starlight, shelf: &mut shelf, apps_ui: &mut apps_ui, study: &mut study, feel_ui: &mut feel_ui, house: &mut house, settings: &mut settings, charms_ui: &mut charms_ui, pl: &mut pl, save: &mut save, store: &store, clock: &clock, levels: &levels, playing: &mut playing, music: &mut music },
            evs,
        )
        .await;
        if let Some(fields) = visit.enter(mode, get_time()) {
            control::claim_press();
            log::log("screen", &fields);
        }
        if flow.busy(mode) {
            control::claim_press();
        }
        if let Some(at) = control::unclaimed_tap() {
            let k = Mock::new();
            if let Some(fields) = visit.dead_tap((at - k.o) / k.m, get_time()) {
                log::log("dead_tap", &fields);
            }
        }
        frame::music(frame::Music { mode, board: over_board(mode), test_run, idx, save: &save, flow: &flow, levels: &levels, playing: &mut playing, music: &mut music, turns: &mut turns, moth: &moth, records_ui: &records_ui }).await;
        if TICK.replace(false) {
            sfx::play("ui-tap");
        }
        shot();
        if let Some(t) = tour.as_mut() {
            t.submit();
        }
        next_frame().await;
        if let Some(t) = tour.as_mut() {
            t.resume();
        }
    }
}

fn draw_sky(stars: &[Vec2], u: f32) {
    clear_background(NIGHT);
    screens::plate();
    for s in stars {
        draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, WHITE.with_alpha(0.35));
    }
}

/// A cascade wave's gems vanishing: the pop climbs with the wave, and new power pieces form.
fn pop_sounds(wave: usize, created: &[(usize, Cell)]) {
    sfx::play(&format!("pop-{}", wave.min(4)));
    for &(_, c) in created {
        if let Cell::Special(_, p) = c {
            let clearer = ["power-made-clearer-1", "power-made-clearer-2", "power-made-clearer-4"][macroquad::rand::gen_range(0, 3)]; // three harp takes, Molly 2026-12-10
            sfx::play([clearer, "power-made-bomb", "power-made-star"][power_kind(p)]);
        }
    }
}

fn power_kind(p: Power) -> usize {
    match p {
        Power::Row | Power::Col => 0,
        Power::Bomb => 1,
        Power::Star => 2,
    }
}

/// Clip names for the power pieces that fire at a Pop's impact.
fn fire_names(fired: &[(usize, Power)]) -> Vec<&'static str> {
    let mut kinds: Vec<usize> = fired.iter().map(|f| power_kind(f.1)).collect();
    kinds.sort();
    kinds.dedup();
    // shortcut: two power pieces in one wave count as a combo, swapped together or chained; split them if Molly hears it wrong
    match (fired.len() >= 2, kinds.as_slice()) {
        (true, [.., 2]) if kinds.len() == 1 => vec!["combo-star-star"],
        (true, [.., 2]) => vec!["combo-star-any"],
        (true, [0, 1]) => vec!["combo-clearer-bomb"],
        (true, [1]) => vec!["combo-bomb-bomb"],
        (true, [0]) => vec!["combo-clearer-clearer"],
        _ => kinds.iter().map(|&k| ["clearer-fires", "bomb-fires", "star-fires"][k]).collect(),
    }
}

/// The sounds one press makes: the button's tick (if it ticked) and the route's own clip.
/// Back, open and close are click-plus-whoosh already, so they drop the tick; level start keeps it.
fn press_sounds(ticked: bool, routed: Option<&str>) -> Vec<&str> {
    let drops = matches!(routed, Some("ui-back" | "popup-open" | "popup-close"));
    ticked.then_some("ui-tap").filter(|_| !drops).into_iter().chain(routed).collect()
}

/// Sounds for taps and board moments that lead somewhere; plain buttons already tick in `tapped`.
fn event_sound(ev: &Event) -> Option<&'static str> {
    use Event::*;
    Some(match ev {
        OpenLevel | StartLevel => "level-start",
        NextLevel | TryAgain => "popup-open", // its own clip, so Play keeps level-start to itself (#91)
        Back | Garden => "ui-back",
        OpenPause | OpenSettings | OpenPot | OpenFeed | OpenHerbarium | OpenJournal | OpenCharms | OpenGarden | OpenIsle => "popup-open",
        Resume => "popup-close",
        Begin => "focus-start",
        Meet => "create-confirm",
        LevelWon => "win-stinger",
        LevelLost => "out-of-moves",
        BankRanOut => "bank-empty",
        _ => return None,
    })
}

/// Sounds for arriving on a screen, whatever led there.
fn screen_sound(from: Screen, to: Screen) {
    match (from, to) {
        (_, Screen::Onboard(screen::Beat::Cast)) => sfx::play("starter-gift"),
        (_, Screen::Reunion) => sfx::play("reunion"),
        _ => {}
    }
}

// miniquad's Android glue calls this symbol once the Activity is up.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

static FRAMES: Local<u64> = Local::new(0);
/// SIGILS_STEP (dev.rs) runs the clock a fixed step per frame, so two shot runs can be pixel-diffed (#329). These shadow the prelude's for everything that draws.
fn get_time() -> f64 {
    step().map_or_else(macroquad::time::get_time, |s| FRAMES.get() as f64 * s)
}
fn get_frame_time() -> f32 {
    step().map_or_else(macroquad::time::get_frame_time, |s| s as f32)
}
async fn next_frame() {
    FRAMES.set(FRAMES.get() + 1);
    ui::text::lint_new_frame();
    miniquad::window::schedule_update(); // blocking_event_loop: keep frames flowing while visible
    macroquad::window::next_frame().await
}

/// Desktop testing: SIGILS_SHOT=file.png saves a screenshot SIGILS_SHOT_AT seconds in (default 2.5), then quits.
/// SIGILS_SHOT="a.png@4,b.png@9" saves each at its own time and quits after the last.
fn shot() {
    static TAKEN: Local<usize> = Local::new(0);
    static SHOTS: std::sync::OnceLock<Vec<(String, f64)>> = std::sync::OnceLock::new();
    let shots = SHOTS.get_or_init(|| {
        let Some(v) = dev().shot.clone() else { return Vec::new() };
        let at = dev().shot_at.clone().and_then(|s| s.parse().ok()).unwrap_or(2.5);
        v.split(',').map(|s| s.split_once('@').map_or((s.to_string(), at), |(p, t)| (p.to_string(), t.parse().unwrap_or(at)))).collect()
    });
    let n = TAKEN.get();
    let Some((path, t)) = shots.get(n) else { return };
    let t = *t;
    if get_time() > t {
        unsafe { get_internal_gl() }.flush(); // draws are batched; without this the read sees a stale buffer
        let mut img = get_screen_data();
        img.bytes.chunks_mut(4).for_each(|p| p[3] = 255); // translucent scrims leave alpha < 1, which viewers show grey (#26)
        img.export_png(path);
        ui::text::lint_report(path);
        TAKEN.set(n + 1);
        // returning from main segfaults in macroquad's teardown; a ghost run exits once its taps are done
        if n + 1 == shots.len() && dev().ghost.is_none() {
            std::process::exit(0);
        }
    }
}

/// A clock set back while the app was closed: a session started after the last wall time seen moves back with it (#507, #526).
fn launch_shift(save: &mut coven_meta::Save, now: u64) {
    if let (Some(s), Some(t)) = (save.focus.as_mut(), save.rewards.last_open.filter(|&t| t > now)) {
        s.shift_back(t - now);
    }
}

/// `last_open` follows the clock about once a minute, so only a real absence counts as one (#504). True when it moved.
fn refresh_last_open(save: &mut coven_meta::Save, now: u64) -> bool {
    let due = save.rewards.last_open.is_none_or(|t| now.abs_diff(t) >= 60);
    if due {
        save.rewards.last_open = Some(now);
    }
    due
}

/// Desktop testing (numeric SIGILS_BANK only): SIGILS_PAGE_T=s holds the screen that follows a page change at s seconds
/// into that change (0.2 s of the old screen's exit, then its arrival), so shots can catch the stars (#357).
fn page_pin() -> Option<f32> {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PIN.get_or_init(|| dev().page_t.clone().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()))
}

/// This frame's made-up tap, in screen px (SIGILS_TAPS).
static FAKE: Local<Option<Vec2>> = Local::new(None);
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_TAPS="x,y@t;..." taps mockup point (x, y) once, t seconds in,
/// in order, so shot runs can show what a tap does. Call once a frame.
fn fake_taps() {
    static DONE: Local<usize> = Local::new(0);
    fake_drag();
    FAKE.set(None);
    static TAPS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(v) = TAPS.get_or_init(|| dev().taps.clone().filter(|_| store::test_bank().is_some())) else { return };
    let n = DONE.get();
    let next = v.split(';').nth(n).and_then(|s| {
        let (xy, t) = s.split_once('@')?;
        let (x, y) = xy.split_once(',')?;
        Some((x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?, t.trim().parse::<f64>().ok()?))
    });
    if let Some((x, y, _)) = next.filter(|n| get_time() > n.2) {
        FAKE.set(Some(Mock::new().p(x, y)));
        DONE.set(n + 1);
    }
}
/// Where SIGILS_DRAG's finger is this frame (None when it isn't down), and whether this is the frame it touched down.
static HELD: Local<Option<Vec2>> = Local::new(None);
static TOUCHED: Local<bool> = Local::new(false);
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_DRAG="x0,y0>x1,y1@t0,t1" presses mockup point (x0, y0) at t0 seconds
/// in, drags it in a line to (x1, y1) and lifts it at t1; `/` joins several drags. Call once a frame.
fn fake_drag() {
    static DRAG: std::sync::OnceLock<Vec<[f32; 6]>> = std::sync::OnceLock::new();
    let drags = DRAG.get_or_init(|| {
        let v = dev().drag.clone().filter(|_| store::test_bank().is_some()).unwrap_or_default();
        let one = |d: &str| -> Option<[f32; 6]> { d.split(|c| ",>@".contains(c)).map(|s| s.trim().parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok() };
        v.split('/').filter_map(one).collect()
    });
    let was = HELD.get().is_some();
    let now = get_time() as f32;
    let held = drags.iter().find(|d| (d[4]..=d[5]).contains(&now)).map(|d| Mock::new().p(d[0], d[1]).lerp(Mock::new().p(d[2], d[3]), (now - d[4]) / (d[5] - d[4]).max(1e-3)));
    HELD.set(held);
    TOUCHED.set(held.is_some() && !was);
}
/// Desktop testing (numeric SIGILS_BANK only): SIGILS_EXIT_T=s stops any exit at s seconds in, to shoot a popup mid-fade.
/// Returns the frame time to step by, cut short so a slow hidden window can't skip past s.
fn exit_dt(flow: &screen::Flow, dt: f32) -> f32 {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let pin = *PIN.get_or_init(|| dev().exit_t.clone().filter(|_| store::test_bank().is_some()).and_then(|v| v.parse().ok()));
    match pin {
        Some(p) if flow.going.is_some() => dt.min((p - flow.since).max(0.0)),
        _ => dt,
    }
}
/// Where the pointer is: the mouse or finger, or a SIGILS_TAPS tap or SIGILS_DRAG finger.
fn pointer() -> Vec2 {
    FAKE.get().or(HELD.get()).unwrap_or(mouse_position().into())
}

/// The log name and bundled bytes come from the same filename. Indices are persisted in saves.
macro_rules! recording {
    ($name:literal) => { Some(($name, include_bytes!(concat!("../audio/", $name, ".ogg")))) };
}

const TRACKS: [Option<(&str, &[u8])>; 24] = [
    recording!("music-home"),
    recording!("music-board"),
    recording!("music-focus"),
    recording!("music-home-2"),
    None, // slot 4 was removed; later save IDs stay stable
    recording!("music-board-3"),
    recording!("music-board-4"),
    None, // slot 7 was removed; later save IDs stay stable
    recording!("music-focus-2"),
    None, // slot 9 was removed; later save IDs stay stable
    recording!("music-home-choir"),
    recording!("music-home-storybook-1"),
    recording!("music-home-storybook-2"),
    recording!("music-home-cloudkingdom"),
    recording!("music-home-rainyday-1"),
    recording!("music-home-rainyday-2"),
    recording!("music-home-starrynight-1"),
    recording!("music-home-starrynight-2"),
    None, // slot 18 was removed; later save IDs stay stable
    recording!("music-board-7"),
    recording!("music-board-8"),
    None, // slot 21 was removed; later save IDs stay stable
    recording!("music-hard-2"),
    recording!("music-home-fairyball"),
];

/// The decoded sound for a slot, decoding it on first use. Desktop decode is synchronous and blocks the frame.
async fn track(cache: &mut [Option<audio::Sound>; TRACKS.len()], slot: usize) -> &audio::Sound {
    if cache[slot].is_none() {
        cache[slot] = Some(audio::load_sound_from_bytes(TRACKS[slot].expect("active recording").1).await.expect("bundled music"));
    }
    cache[slot].as_ref().unwrap()
}

use coven_meta::records::BOSS_SLOTS as HARD_SLOTS;
// home, board and focus play each place's record stack (#852, `coven_meta::records`); the boss tracks stay fixed

/// How many tracks each role has started, so the next start takes the next one.
#[derive(Default)]
struct Turns {
    home: usize,
    board: usize,
    focus: usize,
    hard: usize,
}

/// The track a role's next fresh start takes.
fn up_next(slots: &[usize], turn: usize) -> usize {
    slots[turn % slots.len()]
}

/// Keeps a track of this role already playing; a fresh start takes the next one in turn.
fn rotate(slots: &[usize], playing: Option<usize>, turn: &mut usize) -> usize {
    if let Some(p) = playing.filter(|p| slots.contains(p)) {
        p
    } else {
        *turn += 1;
        up_next(slots, *turn - 1)
    }
}

/// Which music slot to play: the next focus track on the focus timer, the next board track (a boss track on a
/// hard level), or the next home track, each from its place's stack in `r`.
fn music_slot(focus: bool, board: bool, hard: bool, playing: Option<usize>, t: &mut Turns, r: &Records) -> usize {
    if focus {
        rotate(&r.stack(records::FOCUS), playing, &mut t.focus)
    } else if board && hard {
        rotate(&HARD_SLOTS, playing, &mut t.hard)
    } else if board {
        rotate(&r.stack(records::LEVELS), playing, &mut t.board)
    } else {
        rotate(&r.stack(records::HOME), playing, &mut t.home)
    }
}

/// The tracks worth holding decoded, in the order to decode them: the next focus track on the focus screens, the next
/// board track (`hard` is the level that opens next: the next one, on Win) and the next home track. Anything else is
/// evicted. A board or the focus timer never decodes (a synchronous decode would freeze play), except on Win.
fn next_slots(mode: Screen, hard: bool, t: &Turns, r: &Records) -> Vec<usize> {
    let next_board = if hard { up_next(&HARD_SLOTS, t.hard) } else { up_next(&r.stack(records::LEVELS), t.board) };
    let focus = matches!(mode, Screen::FocusSetup | Screen::FocusRun).then_some(up_next(&r.stack(records::FOCUS), t.focus));
    focus.into_iter().chain([next_board, up_next(&r.stack(records::HOME), t.home)]).collect()
}

/// Opening the ward from Settings wakes it (#1134). True when that woke it, so the save needs writing.
fn wake_ward_from_settings(save: &mut coven_meta::Save, to: Screen) -> bool {
    let wakes = matches!(to, Screen::Apps { from_settings: true }) && !coven_meta::wake::woken(save, coven_meta::wake::Wake::Ward);
    if wakes {
        save.woke.push(coven_meta::wake::Wake::Ward);
    }
    wakes
}

/// Screens that reset the Win plate's place counter: the places, and Win's harvest/feed plates (#904).
fn visits_place(to: Screen) -> bool {
    matches!(to, Screen::GardenPlace | Screen::KitchenPlace | Screen::BarnPlace | Screen::CavesPlace | Screen::Feed | Screen::Isle | Screen::Research)
}


/// Whether a SIGILS_DRAG finger is down this frame.
pub(crate) fn drag_held() -> bool {
    HELD.get().is_some()
}

#[cfg(test)]
mod tests {
    #[test]
    fn settings_apps_wakes_the_ward_once_and_the_garland_path_does_not() {
        let _serial = crate::ui::local::serial();
        use super::{wake_ward_from_settings as wake, Screen};
        use coven_meta::wake::{woken, Wake};
        let mut s = coven_meta::Save::fresh();
        assert!(!woken(&s, Wake::Ward));
        assert!(!wake(&mut s, Screen::Apps { from_settings: false }) && !woken(&s, Wake::Ward));
        assert!(wake(&mut s, Screen::Apps { from_settings: true }) && woken(&s, Wake::Ward));
        assert!(!wake(&mut s, Screen::Apps { from_settings: true }), "already woken: nothing to save");
        assert_eq!(s.woke.iter().filter(|&&w| w == Wake::Ward).count(), 1);
    }
    #[test]
    fn harvest_and_feed_count_as_a_place_visit() {
        let _serial = crate::ui::local::serial();
        use super::{visits_place, Screen};
        assert!(visits_place(Screen::Feed) && visits_place(Screen::GardenPlace));
        assert!(!visits_place(Screen::Main) && !visits_place(Screen::Play));
    }
    #[test]
    fn an_editor_click_fires_one_pill() {
        let _serial = crate::ui::local::serial();
        use macroquad::prelude::{vec2, Rect};
        let (h, w) = (34.0, 44.0); // the editor's pills, on Row's 0.2h gap and a 1.2h row pitch
        let pills = [Rect::new(0.0, 0.0, w, h), Rect::new(w + 0.2 * h, 0.0, w, h), Rect::new(0.0, 1.2 * h, w, h)];
        for p in [vec2(w + 0.1 * h, 10.0), vec2(w - 1.0, 10.0), vec2(10.0, 1.1 * h), vec2(10.0, h + 1.0)] {
            assert!(pills.iter().filter(|&&r| super::pill_hit(r, p)).count() <= 1, "{p}");
        }
    }

    #[test]
    fn next_slots_are_what_comes_next() {
        let _serial = crate::ui::local::serial();
        use super::{Screen::*, Turns};
        let n = |mode, hard, t: &Turns| super::next_slots(mode, hard, t, &Default::default());
        let t = |home, board, focus, hard| Turns { home, board, focus, hard };
        assert_eq!(n(Main, false, &t(1, 1, 0, 0)), [5, 3], "next board track first, then the next home track");
        assert_eq!(n(Main, true, &t(1, 1, 0, 0)), [22, 3], "a hard level opens next: its boss track");
        assert_eq!(n(Main, true, &t(1, 1, 0, 1)), [22, 3], "every hard challenge uses the keeper");
        assert_eq!(n(FocusSetup, false, &t(1, 1, 1, 0)), [8, 5, 3], "the next focus track is ready before the timer starts");
        assert_eq!(n(Win, false, &t(1, 1, 0, 0)), [5, 3], "Win's next level has its track ready");
    }

    #[test]
    fn active_roles_have_bundled_audio_and_the_removed_slot_stays_reserved() {
        let _serial = crate::ui::local::serial();
        use coven_meta::records::{BOARD_SLOTS, FOCUS_SLOTS, HOME_SLOTS};
        let roles: Vec<usize> = [&HARD_SLOTS[..], &FOCUS_SLOTS, &HOME_SLOTS, &BOARD_SLOTS].concat();
        let mut sorted = roles.clone();
        sorted.sort();
        assert_eq!(sorted, (0..TRACKS.len()).filter(|s| !records::RETIRED.contains(s) && *s != records::BOARD_8).collect::<Vec<_>>());
        let gone: Vec<usize> = (0..TRACKS.len()).filter(|&s| TRACKS[s].is_none()).collect();
        assert_eq!(gone, records::RETIRED, "a retired slot has no bytes, and only a retired slot has none");
        assert!(TRACKS.iter().flatten().all(|(_, bytes)| bytes.starts_with(b"OggS")));
    }

    #[test]
    fn save_slot_count_matches_bundled_music() {
        let _serial = crate::ui::local::serial();
        assert_eq!(coven_meta::records::TRACK_COUNT, TRACKS.len());
        assert_eq!(coven_meta::records::BOSS_SLOTS, HARD_SLOTS);
    }

    #[test]
    fn a_playing_board_track_survives_every_call() {
        let _serial = crate::ui::local::serial();
        let (mut turn, slots) = (0, [1, 5, 6]);
        for _ in 0..5 {
            assert_eq!(rotate(&slots, Some(5), &mut turn), 5);
        }
        assert_eq!(turn, 0, "keeping a track takes no turn");
    }

    #[test]
    fn every_role_rotates_and_keeps_what_plays() {
        let _serial = crate::ui::local::serial();
        let mut t = super::Turns::default();
        let mut m = |focus, board, hard, p| super::music_slot(focus, board, hard, p, &mut t, &Default::default());
        assert_eq!(m(false, false, false, None), 0);
        assert_eq!(m(false, false, false, Some(0)), 0, "keeps what plays");
        assert_eq!(m(false, true, false, Some(0)), 1, "first board is the original");
        assert_eq!(m(false, true, false, Some(1)), 1, "a board track already playing is kept");
        assert_eq!(m(false, true, true, Some(1)), 22, "hard level boards get the first boss track");
        assert_eq!(m(false, true, true, Some(22)), 22, "a boss track already playing is kept");
        assert_eq!(m(false, false, false, Some(4)), 3);
        assert_eq!(m(false, true, true, Some(3)), 22, "each hard level uses the keeper");
        assert_eq!(m(false, true, true, Some(3)), 22, "boss tracks wrap");
        assert_eq!(m(true, false, false, Some(3)), 2, "first focus is the original");
        assert_eq!(m(true, false, false, Some(2)), 2);
        assert_eq!(m(false, true, false, Some(2)), 5);
        assert_eq!(m(true, false, false, Some(5)), 8, "the next focus session takes the next focus track");
        let boards: Vec<usize> = (0..8).map(|_| m(false, true, false, None)).collect();
        assert_eq!(boards, [6, 19, 1, 5, 6, 19, 1, 5], "boards walk every board track, then wrap");
        let homes: Vec<usize> = (0..10).map(|_| m(false, false, false, None)).collect();
        assert_eq!(homes, [10, 11, 12, 13, 14, 15, 16, 17, 23, 0], "home walks every home track, then wraps");
        let mut t = super::Turns::default();
        let mut m = |p| super::music_slot(false, true, false, p, &mut t, &Default::default());
        let mut playing = Some(m(None));
        assert_eq!(playing, Some(1));
        playing.take_if(|p| coven_meta::records::BOARD_SLOTS.contains(p)); // Win -> Next level, as the NewLevel effect does
        assert_eq!(m(playing), 5, "Win then Next takes the next board track");
        let mut r = coven_meta::records::Records::default();
        r.add(coven_meta::records::FOCUS, 13);
        let mut t = super::Turns { focus: 2, ..Default::default() };
        assert_eq!(super::music_slot(true, false, false, None, &mut t, &r), 13, "a record added to focus takes its turn (#852)");
    }
    use super::*;

    #[test]
    fn a_press_makes_one_click() {
        let _serial = crate::ui::local::serial();
        assert_eq!(press_sounds(true, None), ["ui-tap"]);
        assert_eq!(press_sounds(false, None), [] as [&str; 0]);
        for s in ["ui-back", "popup-open", "popup-close"] {
            assert_eq!(press_sounds(true, Some(s)), [s]);
        }
        assert_eq!(press_sounds(true, Some("level-start")), ["ui-tap", "level-start"]);
    }

    #[test]
    fn a_session_survives_a_clock_set_back_while_closed() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::{Phase, Session, DEFAULT_PRESET};
        let t = 1_700_000_000;
        let mut save = coven_meta::Save::new();
        save.focus = Some(Session::start(t, DEFAULT_PRESET));
        save.rewards.last_open = Some(t + 600); // seen 10 minutes in, then killed
        let now = t - 3600; // the clock was set back an hour
        super::launch_shift(&mut save, now);
        let s = save.focus.as_ref().unwrap();
        assert_eq!((s.phase(now), s.active_secs(now)), (Phase::Focusing, 600));
        assert_eq!(s.phase(now + DEFAULT_PRESET.focus_min as u64 * 60 - 600), Phase::OnBreak, "play unlocks when the time is up");
        // 300 s ahead moves start back 300 s; a past last_open leaves it alone
        let mut save = coven_meta::Save::new();
        save.focus = Some(Session::start(t, DEFAULT_PRESET));
        save.rewards.last_open = Some(t + 300);
        super::launch_shift(&mut save, t);
        assert_eq!(save.focus.as_ref().unwrap().start, t - 300);
        save.rewards.last_open = Some(t - 5);
        super::launch_shift(&mut save, t);
        assert_eq!(save.focus.as_ref().unwrap().start, t - 300);
    }

    #[test]
    fn last_open_refreshes_at_60_seconds_not_59() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        save.rewards.last_open = Some(1000);
        assert!(!super::refresh_last_open(&mut save, 1059));
        assert_eq!(save.rewards.last_open, Some(1000));
        assert!(super::refresh_last_open(&mut save, 1060));
        assert_eq!(save.rewards.last_open, Some(1060));
    }

    #[test]
    fn bankempty_only_empties_a_test_bank() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::new();
        save.bank.moves = 7;
        // SIGILS_BANK=yes is not a test run: the real save keeps its moves
        dev::empty_bank_for_bankempty(Screen::BankEmpty, &mut save, false);
        assert_eq!(save.bank.moves, 7);
        dev::empty_bank_for_bankempty(Screen::Main, &mut save, true);
        assert_eq!(save.bank.moves, 7);
        dev::empty_bank_for_bankempty(Screen::BankEmpty, &mut save, true);
        assert_eq!(save.bank.moves, 0);
    }

    #[test]
    fn sigils_end_does_nothing_without_a_test_bank() {
        let _serial = crate::ui::local::serial();
        assert_eq!(dev::end_hook(false, Some("win".into())), None);
        assert_eq!(dev::end_hook(false, Some("lose".into())), None);
        assert_eq!(dev::end_hook(true, Some("win".into())), Some(true));
        assert_eq!(dev::end_hook(true, Some("lose".into())), Some(false));
        assert_eq!(dev::end_hook(true, Some("x".into())), None);
    }

    #[test]
    fn kingdom_levels_matches_the_level_files() {
        let _serial = crate::ui::local::serial();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let n = (1..).take_while(|i| std::path::Path::new(&format!("{dir}/{i:04}.txt")).exists()).count();
        assert_eq!(n as u32, coven_meta::xp::KINGDOM_LEVELS, "raise KINGDOM_LEVELS when levels are added");
    }

    #[test]
    fn locked_play_is_silent_and_combos_name_one_clip() {
        let _serial = crate::ui::local::serial();
        let locked = screen::route(Screen::Main, Event::OpenLevel, true, true, false);
        assert!(!screen::moves(Screen::Main, locked.0, None, &locked.1));
        assert!(screen::moves(Screen::Main, Screen::Main, None, &[Effect::NewLevel]));
        // a due BreakOver turns "play" back into BreakOver: no move, so no sound
        assert!(!screen::moves(Screen::BreakOver, Screen::LevelStart, Some(Screen::BreakOver), &[]));
        assert_eq!(fire_names(&[(0, Power::Bomb), (1, Power::Bomb)]), ["combo-bomb-bomb"]);
        assert_eq!(fire_names(&[(0, Power::Star)]), ["star-fires"]);
    }

}
