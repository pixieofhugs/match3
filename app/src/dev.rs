//! Every `SIGILS_*` desktop-testing knob, in one place (#1105). Nothing else reads the environment for them (`tests/env_only_in_dev.rs`).
//! They are parsed once, and only on a test run (a numeric `SIGILS_BANK`, whose save is memory-only); otherwise `Dev::default()`
//! has every knob unset, so a stray variable can never change what a real save shows. Each value is the raw string; the code
//! that uses a knob parses it. A screen's own doc comment says more about the knobs it uses; this is the list.

use crate::screen::{self, Screen};
use crate::screens;
use std::sync::OnceLock;

macro_rules! knobs {
    ($($(#[$doc:meta])* $f:ident = $env:literal,)*) => {
        #[derive(Default)]
        pub struct Dev {
            /// `SIGILS_BANK=n`: a memory-only save with exactly n moves, which turns the rest of these on. A path or any
            /// other non-number is not a test run (it falls back to the real save), and a test run is silent (#273).
            pub bank: Option<u32>,
            $($(#[$doc])* pub $f: Option<String>,)*
        }

        impl Dev {
            fn load() -> Dev {
                let bank = std::env::var("SIGILS_BANK").ok().and_then(|v| parse_bank(&v));
                if bank.is_none() {
                    return Dev::default();
                }
                Dev { bank, $($f: std::env::var($env).ok(),)* }
            }
        }
    };
}

knobs! {
    /// `SIGILS_ANSWERED=text` writes that answer on today's journal page.
    answered = "SIGILS_ANSWERED",
    /// `SIGILS_ATTUNE=amber` attunes the focus session in play to that gem colour.
    attune = "SIGILS_ATTUNE",
    /// `SIGILS_AWAY=1` makes this launch a return after 4 days; `seen` skips its reunion.
    away = "SIGILS_AWAY",
    /// `SIGILS_BARN=n` lights every awake animal's lantern and credits n focus minutes; `build|fill|built|arrive|shimmer|shimmer-home` sets the cow stall to that step and opens it; `golden|egg|hatch|shimmer-chick` sets the hen to that golden-egg step; `decor|decor-all` shows the hen's starshine decor tray (60 starshine) or the stall with all four placed.
    barn = "SIGILS_BARN",
    /// `SIGILS_ANIMALS=hen:full,cow:lit,bees:dark` homes those animals (hen, cow, bees, cloud-sheep) in the Barn, each `dark` (the default), `lit` or `full` (lit with a full basket), to shoot its stalls.
    animals = "SIGILS_ANIMALS",
    /// `SIGILS_HERB=n` opens the herbarium on tab n (4 is the barn's page).
    herb = "SIGILS_HERB",
    /// `SIGILS_BLOOM=r` fills the free pots and blooms them all with roll r (0 shimmers).
    bloom = "SIGILS_BLOOM",
    /// `SIGILS_BODY_SWAP=1` loads the Body face from the first handwriting.
    body_swap = "SIGILS_BODY_SWAP",
    /// `SIGILS_WEATHER=nice|rain` is the fake forecast (#1473) and turns the sky peek on, already asked.
    weather = "SIGILS_WEATHER",
    /// `SIGILS_BREAK=cue|rest[:seconds]|back` starts a 15+3 session at the break, cast, or run out.
    r#break = "SIGILS_BREAK",
    /// `SIGILS_BTNOFF=1` draws every button plate unavailable.
    btnoff = "SIGILS_BTNOFF",
    /// `SIGILS_CARRY="x,y@t0,t1"` presses the picked bowl at t0 s, drags to mockup point (x, y) and lets go at t1.
    carry = "SIGILS_CARRY",
    /// `SIGILS_CAVES=n` fills every cave nook, wakes the satchel and credits n focus minutes. `diamond` gives the forge a ripe diamond.
    caves = "SIGILS_CAVES",
    /// `SIGILS_CLEARED=a,b,c,..` the gems cleared per colour, with `SIGILS_END`.
    cleared = "SIGILS_CLEARED",
    /// `SIGILS_COLLECT=ms` holds the Barn's collect moment that many ms in.
    collect = "SIGILS_COLLECT",
    /// `SIGILS_CHARMS=1` fills the shelf's last 7 days (#1306); `2` also walks the move journey two stars, `3` seeds the sky (Body done, People active), `4` the same with none active, `5` the same plus soft nights just ended (its completion on FocusDone's break), `6` Body and Mornings done, People active, `7` a morning and a night charm on the garland (#1471), `8` water, walk, go outside, stretch (#1473).
    charms = "SIGILS_CHARMS",
    /// `SIGILS_FEEL=1` (with `SIGILS_SCREEN=main`) is Main as she arrives from the board after earned play: the day's "how did play feel?" check-in (#1453).
    feel = "SIGILS_FEEL",
    /// `SIGILS_MOOD=1` is the check-in on and unpicked (#1472), `2` with sad picked, `3` with tired; unset leaves it unasked.
    mood = "SIGILS_MOOD",
    /// `SIGILS_NOSPARK=1` (design prototype) hides loose sparkles; stars that mean something stay lit.
    nospark = "SIGILS_NOSPARK",
    /// `SIGILS_DAY=n` moves today n days on, to reach a recall day.
    day = "SIGILS_DAY",
    /// `SIGILS_DEAL=n` is the board seed of a `SIGILS_STEP` run (default 1).
    deal = "SIGILS_DEAL",
    /// `SIGILS_DISHES=1` puts a shortcake x2, a dragonfruit bowl and a punch in the dish store.
    dishes = "SIGILS_DISHES",
    /// `SIGILS_DISH_WISH=kale_salad` wishes for that dish, with 10 minutes grown in each pot.
    dish_wish = "SIGILS_DISH_WISH",
    /// `SIGILS_DRAFT=text` leaves that text as today's unsent journal draft.
    draft = "SIGILS_DRAFT",
    /// `SIGILS_DRAG="x0,y0>x1,y1@t0,t1"` drags a made-up finger; `/` joins several.
    drag = "SIGILS_DRAG",
    /// `SIGILS_EDIT=n` opens the editor on level n.
    edit = "SIGILS_EDIT",
    /// `SIGILS_END=win|lose` opens on the board as the level ends.
    end = "SIGILS_END",
    /// `SIGILS_EXIT_T=s` stops any exit at s seconds in, to shoot a popup mid-fade.
    exit_t = "SIGILS_EXIT_T",
    /// `SIGILS_FEED=n` harvests every bloom and sets the energy to n.
    feed = "SIGILS_FEED",
    /// `SIGILS_TASK=tidy` gives the `SIGILS_FOCUS_MIN` session that shelf item as its task; a name not on the shelf is added as her own.
    task = "SIGILS_TASK",
    /// `SIGILS_FOCUS_MIN=14` starts the default session that many minutes ago.
    focus_min = "SIGILS_FOCUS_MIN",
    /// `SIGILS_FOCUS_LEN=5` makes the `SIGILS_FOCUS_MIN` session that many minutes long (default 25).
    focus_len = "SIGILS_FOCUS_LEN",
    /// `SIGILS_FOUND=1` gives the attuned session its find.
    found = "SIGILS_FOUND",
    /// `SIGILS_FRAMES=out.tsv` walks every screen through its real transitions, logs each frame to out, then quits (`tools/perf/guard.sh`).
    frames = "SIGILS_FRAMES",
    /// `SIGILS_FX_T=s` pins the gallery's effects clock at s seconds.
    fx_t = "SIGILS_FX_T",
    /// `SIGILS_GALLERY=1|fx|controls|controls2|icons|spell|runes` opens a preview gallery.
    gallery = "SIGILS_GALLERY",
    /// `SIGILS_GARDEN=n` pays n made-up wins, then pours a plant.
    garden = "SIGILS_GARDEN",
    /// `SIGILS_GEMS=n` adds n mana of every colour.
    gems = "SIGILS_GEMS",
    /// `SIGILS_GHOST=out.tsv` taps a grid over the opening screen, resetting after each tap (`tools/ghost`).
    ghost = "SIGILS_GHOST",
    /// `SIGILS_HAND=n` writes her lines in handwriting n.
    hand = "SIGILS_HAND",
    /// `SIGILS_HARVEST=ms` holds the Garden's harvest moment that many ms in.
    harvest = "SIGILS_HARVEST",
    /// `SIGILS_HE=1` makes Bumbleina he/him.
    he = "SIGILS_HE",
    /// `SIGILS_JOURNAL=n` writes n made-up earlier journal pages.
    journal = "SIGILS_JOURNAL",
    /// `SIGILS_KBOOK=1` opens the Kitchen's recipe book.
    kbook = "SIGILS_KBOOK",
    /// `SIGILS_KINDS=n` holds the first n species as seeds and as food.
    kinds = "SIGILS_KINDS",
    /// `SIGILS_KITCHEN=n` stocks the pantry, sets two burners and credits n focus minutes.
    kitchen = "SIGILS_KITCHEN",
    /// `SIGILS_KMIX=milk,pumpkin,corn` (with `SIGILS_KITCHEN`) makes burner 1 the fallback dish of those (a confounding concoction unless most are fruit, veggies or mushrooms).
    kmix = "SIGILS_KMIX",
    /// `SIGILS_KMOMENT=ms` holds the Kitchen's dinner (or cooking) moment that many ms in.
    kmoment = "SIGILS_KMOMENT",
    /// `SIGILS_KSEL=corn,milk` opens setting a pot on the third burner with those picks.
    ksel = "SIGILS_KSEL",
    /// `SIGILS_LADDER=1` starts from `Save::fresh()` so the wake ladder shows from the bottom.
    ladder = "SIGILS_LADDER",
    /// `SIGILS_LEVEL=n` plays level n (with `SIGILS_SCREEN=play`).
    level = "SIGILS_LEVEL",
    /// `SIGILS_LUCK=parcel|one|two|rare|jackpot` previews Feed's parcel gift.
    luck = "SIGILS_LUCK",
    /// `SIGILS_MAGIC=ms` holds the Caves' crystal magic moment that many ms in.
    magic = "SIGILS_MAGIC",
    /// `SIGILS_MELT=ms` holds the Caves' melt into mana that many ms in (with `SIGILS_CAVES`).
    melt = "SIGILS_MELT",
    /// `SIGILS_MINT=n` adds n mint mana.
    mint = "SIGILS_MINT",
    /// `SIGILS_MOTH=n` gives n starshine, for the moth tailor's cart (`SIGILS_SCREEN=moth`; `SIGILS_DAY=3` advances his stock).
    moth = "SIGILS_MOTH",
    /// `SIGILS_STARLIGHT=n` lights the season's path with n paid focus minutes (`SIGILS_SCREEN=moth`, then tap the starlight locket).
    starlight = "SIGILS_STARLIGHT",
    /// `SIGILS_MOVES=n` leaves n moves on the board.
    moves = "SIGILS_MOVES",
    /// `SIGILS_NO_ACCESS=1` shows the permission cards, which desktop otherwise counts as granted.
    no_access = "SIGILS_NO_ACCESS",
    /// `SIGILS_NO_BELL=1` previews the pre-Begin bell consent sheet on a memory-only desktop run.
    no_bell = "SIGILS_NO_BELL",
    /// `SIGILS_PAGE_T=s` holds a screen's arrival at s seconds in.
    page_t = "SIGILS_PAGE_T",
    /// `SIGILS_PAUSED=1` marks saving paused, to shoot Main's notice.
    paused = "SIGILS_PAUSED",
    /// `SIGILS_PET=n` pets the Barn's stall or the Garden's plot n (one that exists) 11.8 s in, and freezes its hearts and squash 0.45 s in, for a shot at 12 s (#1250).
    pet = "SIGILS_PET",
    /// `SIGILS_PLANTS=1|2|3|4` previews every plant, crystal, mushroom, or the garden teacups.
    plants = "SIGILS_PLANTS",
    /// `SIGILS_PLANT_T=ms` holds every planting that many ms in.
    plant_t = "SIGILS_PLANT_T",
    /// `SIGILS_POTS=pumpkin,bok_choy` plants those species in the open pots, in order (more names than pots add pots).
    pots = "SIGILS_POTS",
    /// `SIGILS_POUR=n` adds n sky mana.
    pour = "SIGILS_POUR",
    /// `SIGILS_REVEAL=ms` holds the first-harvest recipe reveal that many ms in.
    reveal = "SIGILS_REVEAL",
    /// `SIGILS_ROLE=0|1|2` picks Records' home, levels or focus place.
    role = "SIGILS_ROLE",
    /// `SIGILS_SCREEN=name` opens on that screen (or a first-launch beat by name).
    screen = "SIGILS_SCREEN",
    /// `SIGILS_SEAL=1` starts a full session an hour ago, so its seal waits unbroken.
    seal = "SIGILS_SEAL",
    /// `SIGILS_SEALT=s` pins the last cast s seconds in.
    sealt = "SIGILS_SEALT",
    /// `SIGILS_SEED=bok_choy` is the seed a won level shows.
    seed = "SIGILS_SEED",
    /// `SIGILS_SEEN=1` marks every bloom seen: no unseen-bloom sticker and no "come and see" offer (a species' first bloom keeps its sticker).
    seen = "SIGILS_SEEN",
    /// `SIGILS_SHOT=file.png` (or `a.png@4,b.png@9`) saves a screenshot, then quits.
    shot = "SIGILS_SHOT",
    /// `SIGILS_SHOT_AT=s` is when a lone `SIGILS_SHOT` is taken (default 2.5).
    shot_at = "SIGILS_SHOT_AT",
    /// `SIGILS_TEXT_LINT=1` keeps every drawn string's rect and, when a shot is saved, writes them beside it and reports overlaps and edge spills (#1520).
    text_lint = "SIGILS_TEXT_LINT",
    /// `SIGILS_STATS=dev` opens on the play stats, as the old text dump.
    stats = "SIGILS_STATS",
    /// `SIGILS_STUDY=n` runs the coop study with n focus minutes done (50 learns it).
    study = "SIGILS_STUDY",
    /// `SIGILS_STUDY_OF=stall|hive|cloudpen` studies another plan than the coop.
    study_of = "SIGILS_STUDY_OF",
    /// `SIGILS_SWISH="i@t"` uses tray item i t seconds in.
    swish = "SIGILS_SWISH",
    /// `SIGILS_TAPS="x,y@t;..."` taps mockup point (x, y) once, t seconds in, in order.
    taps = "SIGILS_TAPS",
    /// `SIGILS_THEY=1` makes Bumbleina they/them.
    they = "SIGILS_THEY",
    /// `SIGILS_TOLD=1` marks the level-ups so far as told.
    told = "SIGILS_TOLD",
    /// `SIGILS_TUTORIAL=off` switches the tutorial off.
    tutorial = "SIGILS_TUTORIAL",
    /// `SIGILS_WANT=bok_choy` makes that her wish.
    want = "SIGILS_WANT",
    /// `SIGILS_WARD=1` has the Ward wake come out.
    ward = "SIGILS_WARD",
    /// `SIGILS_WATER=1` makes the garland water-only, like a new save.
    water = "SIGILS_WATER",
    /// `SIGILS_WINS=n` sets the furthest level won (and opens the satchel items it unlocks).
    wins = "SIGILS_WINS",
    /// `SIGILS_WIN_T=s` pins Win's moment at s seconds.
    win_t = "SIGILS_WIN_T",
    /// `SIGILS_WOKE=moon,garden` sets the wakes that have come out (with `SIGILS_LADDER`).
    woke = "SIGILS_WOKE",
    /// `SIGILS_XP=n` grants n XP.
    xp = "SIGILS_XP",
}

/// Every `SIGILS_*` knob that changes the save or a screen's pinned state, applied once before the first frame (#1104).
/// Each is a no-op without a numeric `SIGILS_BANK`, so a real save is never touched. Returns the seed a won level shows.
#[allow(clippy::too_many_arguments)] // one &mut per screen state (#1107)
pub fn seed_save(save: &mut coven_meta::Save, test_run: bool, now: u64, lines: &coven_meta::journal::Lines, today: &dyn Fn(u64) -> u64, kitchen: &mut screens::kitchen::KitchenUi, garden: &mut screens::garden::GardenUi, caves: &mut screens::caves::CavesUi, barn: &mut screens::barn::BarnUi, reveal: &mut screens::recipe_reveal::RecipeRevealUi, feel_ui: &mut screens::feel::FeelUi) -> Option<coven_meta::garden::Species> {
    // desktop testing (with SIGILS_BANK): SIGILS_XP=n grants n XP, SIGILS_WINS=n sets the furthest level won
    let num = |v: &Option<String>| v.as_deref().and_then(|v| v.parse::<u32>().ok()).filter(|_| test_run);
    if let Some(n) = num(&dev().xp) {
        coven_meta::xp::grant_xp(save, n);
    }
    if num(&dev().water).is_some() {
        save.body_charms.garland.truncate(1); // desktop testing: SIGILS_WATER=1 is a water-only garland, like a new save
    }
    if num(&dev().feel).is_some() {
        screens::feel::on_move(feel_ui, Screen::Pause, Screen::Main, true);
    }
    if let Some(n) = num(&dev().mood) {
        use coven_meta::mood::Feeling;
        let day = coven_meta::bonus::day(now, crate::screens::focus_done::local_offset(now));
        save.mood.answer(true);
        if let Some(f) = [None, Some(Feeling::Sad), Some(Feeling::Tired)].get(n as usize - 1).copied().flatten() {
            save.mood.pick(day, f);
        }
    }
    if num(&dev().told).is_some() {
        save.told_news(); // desktop testing: SIGILS_TOLD=1 marks the level-ups so far as told, to shoot FocusDone without one
    }
    if let Some(v) = dev().woke.clone().filter(|_| test_run) {
        save.woke = coven_meta::wake::ORDER.into_iter().filter(|w| v.split(',').any(|n| format!("{w:?}").eq_ignore_ascii_case(n.trim()))).collect(); // desktop testing: SIGILS_WOKE=moon,garden with SIGILS_LADDER=1
        if save.woke.contains(&coven_meta::wake::Wake::Runes) {
            save.luck.first = Some(coven_meta::garden::AMBER); // the lucky moment that woke them: a perfect dish
        }
    }
    // desktop testing: SIGILS_WEATHER=nice|rain (#1473) is the fake forecast and turns the sky peek on, already asked
    if dev().weather.is_some() {
        (save.weather.asked, save.weather.on) = (true, true);
    }
    if let Some(n) = num(&dev().charms) {
        // desktop testing: a busy week on the Charms page (#1306): sessions on some tasks, ticks on some charms
        let d = coven_meta::bonus::day(now, crate::screens::focus_done::local_offset(now));
        save.sync_shelf();
        for (name, min, days) in [("tidy", 25, 3), ("cook", 40, 2), ("read", 15, 4), ("laundry", 20, 1), ("stretch", 1, 5), ("walk", 1, 3), ("water", 1, 6)] {
            let id = save.shelf.by_name(name).map(|i| i.id);
            (0..days).for_each(|k| save.shelf.record_session(id, min, d - k * 2 % 7));
        }
        if n == 7 {
            // 7: a break list with a morning and a night charm (#1471); shoot with TZ set to pick the hour
            use coven_meta::body_charm::{BodyCharm, Glyph, Part};
            save.body_charms.garland = vec![BodyCharm::new("water", Glyph::Drop, 4), BodyCharm::new("after I wake: water", Glyph::Bottle, 4).at(Some(Part::Morning)), BodyCharm::new("before bed: phone down", Glyph::PhoneDown, 5).at(Some(Part::Night)), BodyCharm::new("stretch", Glyph::Stretch, 2)];
        } else if n == 8 {
            // 8: a garland with "go outside" for the weather nudge (#1473); shoot with TZ=UTC for daytime and SIGILS_WEATHER=nice|rain
            use coven_meta::body_charm::{BodyCharm, Glyph};
            save.body_charms.garland = vec![BodyCharm::new("water", Glyph::Drop, 4), BodyCharm::new("walk", Glyph::Steps, 3), BodyCharm::new("go outside", Glyph::Sun, 2), BodyCharm::new("stretch", Glyph::Stretch, 2)];
        } else if n >= 3 {
            // the sky: Body done, People walked two stars (4: none active), the rest open (SIGILS_XP=300 for level 5)
            save.body_charms.garland.truncate(2); // room for a whole journey
            let js = &mut save.body_charms.journeys;
            js.done.push((coven_meta::body_charm::Journey::Body, 1));
            if n == 5 {
                // 5: soft nights just ended, its completion waits on FocusDone's break (#1470)
                use coven_meta::body_charm::Journey::Nights;
                js.done.push((Nights, 1));
                (js.ending, js.pending_settle) = (Some(Nights), Some(Nights));
            }
            if n == 6 {
                js.done.push((coven_meta::body_charm::Journey::Mornings, 1)); // 6: two done, People active: Main's sky (#1480)
            }
            js.active = (n == 3 || n == 6).then_some(coven_meta::body_charm::Active { journey: coven_meta::body_charm::Journey::People, charms_joined: 1, spell_done: true, last_step_day: d, vowed: true });
        } else if n >= 2 {
            save.body_charms.pause();
            (0..2).for_each(|_| drop(save.body_charms.take(coven_meta::body_charm::Journey::Move, d, None)));
            save.sync_shelf();
        }
    }
    if num(&dev().ward).is_some() {
        save.woke.push(coven_meta::wake::Wake::Ward); // desktop testing: the Ward wake has come out (#1134)
    }
    if let Some(n) = num(&dev().wins) {
        save.progress.reached = n;
        save.satchel.unlock(n + 1); // desktop testing: SIGILS_WINS opens the satchel items those levels unlock
    }
    save.tutorial &= !(test_run && dev().tutorial.as_deref() == Some("off")); // desktop testing: the tutorial switched off
    // desktop testing (with SIGILS_BANK): SIGILS_MINT=n adds n mint mana, so a shot run can plant from a fresh save
    save.garden.mana[coven_meta::garden::GREEN as usize] += num(&dev().mint).unwrap_or(0);
    save.garden.mana[coven_meta::garden::SKY as usize] += num(&dev().pour).unwrap_or(0);
    // SIGILS_STUDY=n: the coop study is running with n focus minutes done; the whole 50 learns it (#577)
    if let Some(n) = num(&dev().study) {
        // SIGILS_STUDY_OF=stall|hive|cloudpen picks another plan than the coop
        let of = dev().study_of.clone().and_then(|v| coven_meta::research::Study::ALL.into_iter().find(|s| format!("{s:?}").to_lowercase() == v));
        save.research.tubes[0] = coven_meta::research::Tube { study: of.or(Some(coven_meta::research::Study::Coop)), done_min: 0 };
        save.research.credit(n);
    }
    // desktop testing (with SIGILS_BANK, so no real save changes): SIGILS_GARDEN=n pays n made-up wins, then pours a plant
    if let Some(n) = dev().garden.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        (0..n).for_each(|r| _ = save.garden.win_purse(&coven_meta::garden::Purse::from_level([4, 2, 3, 6, 1, 4], save.lowest_colour()), r, save.progress.level(), save.caves_built(), false, false));
        save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level());
    }
    // desktop testing (with SIGILS_BANK): SIGILS_POTS=pumpkin,bok_choy plants those species in the open pots, in order
    if let Some(v) = dev().pots.clone().filter(|_| test_run) {
        let named: Vec<_> = v.split(',').filter_map(|n| coven_meta::garden::Species::from_slug(n.trim())).collect();
        save.garden.pots.resize(save.garden.pots.len().max(named.len()), None); // more names than pots: the bed grows, to shoot a bigger one
        save.garden.pots.iter_mut().zip(named).for_each(|(p, s)| *p = Some(coven_meta::garden::Bud::Plant(s)));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_DISH_WISH=kale_salad wishes for that dish, with 10 minutes grown in each pot (#866)
    save.dish_want = dev().dish_wish.clone().filter(|_| test_run).and_then(|n| coven_meta::kitchen::Dish::NAMED.into_iter().find(|d| d.name() == n.replace('_', " "))).or(save.dish_want);
    if save.dish_want.is_some() && test_run {
        save.garden.grown = vec![10; 3];
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEED=bok_choy is the seed a won level shows
    let test_seed = dev().seed.clone().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::from_slug(&n));
    if let Some(s) = test_seed {
        save.garden.seeds.insert(0, s);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KINDS=n holds the first n species as seeds and as food, to shoot the swipe shelf
    if let Some(n) = num(&dev().kinds).filter(|_| test_run) {
        let kinds = &coven_meta::garden::Species::ALL[..(n as usize).min(coven_meta::garden::Species::ALL.len())];
        (save.garden.seeds, save.garden.food) = (kinds.to_vec(), kinds.to_vec());
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_HARVEST=ms holds the Garden's harvest moment that many ms in
    if let Some(ms) = num(&dev().harvest).filter(|_| test_run) {
        garden.pin_moment(&mut save.garden, ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_SCREEN=garden): SIGILS_REVEAL=ms holds the first-harvest recipe reveal that many ms in (#866)
    if let Some(ms) = num(&dev().reveal) {
        let s = coven_meta::garden::Species::Corn;
        if let Some(d) = coven_meta::kitchen::Kitchen::default().reveal_for(s, save.progress.level(), save.built_barn(), save.caves_built(), |_| false) {
            screens::recipe_reveal::pin(reveal, ms as f32 / 1000.0, s, d);
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BARN=n lights every awake animal's lantern (adding the sun it costs)
    // and credits n focus minutes; SIGILS_COLLECT=ms holds the Barn's collect moment that many ms in
    if let Some(n) = num(&dev().barn) {
        use coven_meta::barn::{LIGHT_COST, SUN};
        let level = save.progress.level();
        for a in save.barn.living(level).collect::<Vec<_>>() {
            save.garden.mana[SUN as usize] += LIGHT_COST;
            save.barn.light(a, &mut save.garden.mana, level);
        }
        save.barn.credit(n, level);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_ANIMALS=hen:full,cow:lit,bees homes those animals, lit and with a full basket as asked (#1263)
    if let Some(v) = dev().animals.clone().filter(|_| test_run) {
        use coven_meta::barn::{Animal, Stage, LIGHT_COST, SUN};
        let level = save.progress.level().max(Animal::Hen.arrives());
        for (name, state) in v.split(',').map(|e| e.split_once(':').unwrap_or((e, "dark"))) {
            let Some(a) = Animal::ALL.into_iter().find(|a| a.name() == name.trim()) else { continue };
            save.barn.stages[a as usize] = Stage::Home;
            save.barn.greeted[a as usize] = true;
            if state != "dark" {
                save.garden.mana[SUN as usize] += LIGHT_COST;
                save.barn.light(a, &mut save.garden.mana, level);
            }
            if state == "full" {
                save.barn.stalls[a as usize].basket = a.basket();
            }
        }
    }
    if let Some(v) = dev().barn.as_deref().filter(|_| test_run) {
        screens::barn::seed_golden(barn, save, v); // SIGILS_BARN=golden|egg|hatch|shimmer-chick
    }
    // SIGILS_BARN=build|fill|built|arrive sets the cow stall to that saved step and opens its view
    if let Some(a) = dev().barn.clone().filter(|_| test_run).and_then(|v| screens::barn::homecoming::seed(save, &v)) {
        barn.show_home(a);
    }
    if let Some(ms) = num(&dev().collect).filter(|_| test_run) {
        barn.pin_moment(save, ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_CAVES=n fills every nook (adding the violet and mushroom seeds it
    // costs), credits n focus minutes and wakes the satchel so the bench has its charms; SIGILS_MAGIC=ms holds the
    // crystal's magic moment that many ms in
    if let Some(n) = num(&dev().caves) {
        use coven_meta::garden::{Species, POUR, PURPLE};
        let level = save.progress.level();
        save.satchel.unlocked.fill(true); // open every mould without filling the bench with free unlock gifts
        for i in 0..coven_meta::caves::NOOKS {
            save.garden.mana[PURPLE as usize] += POUR;
            save.garden.seeds.push([Species::Glowcap, Species::Button, Species::Chanterelle][i % 3]);
            save.caves.plant(i, &mut save.garden, i as u64, level, &save.satchel.unlocked);
        }
        save.caves.credit(n);
    }
    if test_run && dev().caves.as_deref() == Some("diamond") {
        save.caves.receive(coven_meta::garden::Crystal::Diamond);
    }
    if let Some(ms) = num(&dev().magic) {
        caves.pin_moment(ms as f32 / 1000.0);
    }
    if let Some(n) = num(&dev().moth) {
        save.starshine = n;
    }
    if let Some(n) = num(&dev().starlight) {
        save.starlight_credit(n, today(now));
    }
    if let Some(ms) = num(&dev().melt) {
        caves.pin_moment(ms as f32 / 1000.0);
        caves.pin_melt(save);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_KITCHEN=n stocks the pantry and amber, sets pumpkin soup and shortcake
    // on the first two burners and credits n focus minutes; SIGILS_KSEL=corn,milk opens setting a pot on the third with
    // those picks; SIGILS_KBOOK=1 opens the recipe book; SIGILS_KMOMENT=ms holds the dinner (or, setting a pot, the
    // cooking) moment that many ms in;
    // with SIGILS_KITCHEN the book also holds soup, shortcake, chowder, berry bowl and garden fritters
    if let Some(n) = num(&dev().kitchen) {
        use coven_meta::{garden::Species::*, kitchen::*};
        save.garden.food.extend([Pumpkin, Strawberry, Corn, Corn, Kale, Tomato, Edamame, Peach, Blueberry, Cherry]);
        save.barn.pantry = [4, 4, 2, 0];
        save.garden.mana[AMBER as usize] += 4;
        let level = save.progress.level();
        for (i, d) in [Dish::PumpkinSoup, Dish::Shortcake].into_iter().enumerate() {
            save.kitchen.set(i, d, &mut save.garden, &mut save.barn, level);
        }
        save.kitchen.credit(n);
        for d in [Dish::PumpkinSoup, Dish::Shortcake, Dish::CornChowder, Dish::BerryBowl, Dish::GardenFritters] {
            if !save.kitchen.book.contains(&d) {
                save.kitchen.book.push(d);
            }
        }
        if let Some(v) = dev().kmix.clone() {
            let all: Vec<Ingredient> = Dish::ALL.iter().flat_map(|d| d.ingredients()).copied().collect();
            let mut mix = [None; 3];
            for (slot, name) in mix.iter_mut().zip(v.split(',')) {
                *slot = all.iter().copied().find(|i| i.name() == name.trim().replace('_', " "));
            }
            let d = Dish::of(&mix.iter().flatten().copied().collect::<Vec<_>>()).unwrap_or(Dish::CozyMess);
            save.kitchen.burners[0] = Burner { dish: Some(d), done_min: d.minutes(), mix };
        } // found; corn chowder is cookable from this pantry, the other two are not
    }
    // desktop testing (with SIGILS_BANK): SIGILS_DISHES=1 puts a shortcake x2, a dragonfruit bowl and a punch in the dish store
    if num(&dev().dishes).is_some() {
        use coven_meta::kitchen::Dish;
        for (d, n) in [(Dish::Shortcake, 2), (Dish::DragonfruitBowl, 1), (Dish::Punch, 1)] {
            save.kitchen.dishes[d as usize] = n;
        }
    }
    if let Some(v) = dev().ksel.clone().filter(|_| test_run) {
        use coven_meta::kitchen::{Dish, Ingredient};
        let all: Vec<Ingredient> = Dish::ALL.iter().flat_map(|d| d.ingredients()).copied().collect();
        let mut picks = [None; 3];
        for (slot, name) in picks.iter_mut().zip(v.split(',')) {
            *slot = all.iter().copied().find(|i| i.name() == name.trim().replace('_', " "));
        }
        kitchen.pin_set(2, picks);
    }
    if num(&dev().kbook).is_some() {
        kitchen.pin_book();
    }
    if let Some(ms) = num(&dev().kmoment) {
        kitchen.pin_moment(ms as f32 / 1000.0);
    }
    // desktop testing (with SIGILS_GARDEN): SIGILS_BLOOM=r fills the free pots and blooms them all with roll r (0 shimmers)
    if let Some(r) = dev().bloom.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        while save.garden.pour(save.garden.seeds.first().copied(), coven_meta::garden::GREEN, 0, save.progress.level()).is_some() {}
        save.garden.bloom(coven_meta::garden::BLOOM_MIN, || r);
        if dev().seen.is_some() {
            save.garden.blooms.iter_mut().for_each(|b| b.seen = true); // no unseen-bloom sticker, no "come and see" offer (a species' first bloom keeps its sticker)
        }
    }
    if let Some(n) = dev().journal.clone().and_then(|v| v.parse::<u64>().ok()).filter(|_| test_run) {
        let said = ["soup night with friends", "grey and drizzly, cozy though", "the bakery jingle, again", "a long walk by the river with my headphones and nowhere to be"];
        for d in (1..=n).rev().map(|k| today(now) - k) {
            save.journal.push(coven_meta::journal::Page { day: d, question: lines.ask(d).into(), answer: said[d as usize % said.len()].into() });
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_ANSWERED=text writes back on today's page, SIGILS_DRAFT=text leaves it as a draft
    if let Some(v) = dev().answered.clone().filter(|_| test_run) {
        save.answer(lines, today(now), &v);
    }
    if let Some(v) = dev().draft.clone().filter(|_| test_run) {
        save.journal_draft = v;
    }
    // desktop testing (with SIGILS_BLOOM): SIGILS_FEED=n harvests every bloom and sets the energy to n
    if let Some(n) = num(&dev().feed) {
        (0..save.garden.pots.len()).for_each(|p| _ = save.garden.harvest(p));
        save.garden.energy = n % coven_meta::energy::FULL;
    }
    // desktop testing (with SIGILS_BANK): SIGILS_SEAL=1 starts a full session an hour ago, so its seal waits unbroken
    if test_run && dev().seal.is_some() {
        save.focus = Some(coven_meta::focus::Session::start(now - 3600, coven_meta::focus::PRESETS[0]));
    }
    // desktop testing (with SIGILS_BANK): SIGILS_BREAK=cue starts a 15+3 session whose break just began (tap the circle to
    // cast); rest has it cast, so the launch wakes the nightlight; back has the break run out, for the welcome back (#301).
    // The hidden shots workspace draws in fits, which reads as the phone put down and picked up, so cue never wakes.
    if let Some(v) = dev().r#break.clone().filter(|_| test_run) {
        let rested = v.strip_prefix("rest:").and_then(|n| n.parse::<u64>().ok()).unwrap_or(50).min(180);
        let ago = if v == "back" { 18 * 60 + 30 } else { 15 * 60 + 10 + rested };
        let mut s = coven_meta::focus::Session::start(now - ago, coven_meta::focus::PRESETS[0]);
        s.spans.push((now - 20, now - 10, coven_meta::presence::Presence::On(coven_meta::presence::Why::Game))); // ten seconds of the break spent awake
        s.recalc(now, &mut save.bank, &[]);
        save.focus = Some(s);
        screens::focus_done::settle(save, now);
        if v != "cue" {
            let (rewards, s) = (&mut save.rewards, save.focus.as_mut().expect("just set"));
            rewards.reveal(s, &mut save.bank, &mut save.garden.mana);
        }
    }
    // desktop testing (with SIGILS_BANK): SIGILS_FOCUS_MIN=14 starts the default session 14 minutes ago, to shoot the circle part-lit (14.9 lights a star 6s in)
    if let Some(n) = dev().focus_min.clone().filter(|_| test_run).and_then(|n| n.parse::<f64>().ok()) {
        save.focus = Some(coven_meta::focus::Session::start(now - (n * 60.0) as u64, coven_meta::focus::Preset { focus_min: num(&dev().focus_len).unwrap_or(25), break_min: 5 }));
    }
    if let (Some(name), Some(s)) = (dev().task.clone().filter(|_| test_run), save.focus.as_mut()) {
        if save.shelf.by_name(&name).is_none() {
            save.shelf.add(&name, coven_meta::body_charm::Glyph::Initial, 2, false);
        }
        s.task = save.shelf.by_name(&name).map(|i| i.id);
    }
    // desktop testing (with SIGILS_BANK): SIGILS_GEMS=n adds n mana of every colour; SIGILS_ATTUNE=amber attunes the session
    // in play, and SIGILS_FOUND=1 gives it its find, to shoot attuned focus (#449)
    if let Some(n) = num(&dev().gems) {
        save.garden.mana.iter_mut().for_each(|m| *m += n);
    }
    if let (Some(g), Some(s)) = (dev().attune.clone().filter(|_| test_run).and_then(|v| coven_meta::garden::GEM_NAMES.iter().position(|n| *n == v)), save.focus.as_mut()) {
        s.attune = Some(g as u8);
        s.found = dev().found.is_some().then_some(if g as u8 == coven_meta::garden::SKY { coven_meta::focus::Find::Study } else { coven_meta::focus::Find::Bloom });
    }
    // desktop testing (with SIGILS_BANK): SIGILS_WANT=bok_choy makes that her wish, to shoot the wish card's steps
    if let Some(s) = dev().want.clone().filter(|_| test_run).and_then(|n| coven_meta::garden::Species::from_slug(&n)) {
        save.want = Some(s);
    }
    test_seed
}

/// Desktop testing (needs a numeric SIGILS_BANK): `SIGILS_LEVEL=n` plays level n (with SIGILS_SCREEN=play).
pub fn pick_level(levels: usize, test_run: bool) -> Option<usize> {
    dev().level.clone().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels).contains(&n)).filter(|_| test_run)
}

/// Desktop testing (with SIGILS_BANK): `SIGILS_AWAY=1` makes this launch a return after 4 days; `SIGILS_AWAY=seen` skips its reunion, to shoot the cloud-bunny.
pub fn away(save: &mut coven_meta::Save, now: u64, test_run: bool) {
    if let Some(v) = dev().away.clone().filter(|_| test_run) {
        save.meet(Default::default());
        save.rewards.last_open = Some(now - 4 * 86_400);
        save.open(now, crate::screens::focus_done::local_offset(now));
        save.reunion.due = v != "seen";
    }
}

/// Desktop testing: `SIGILS_SCREEN` opens on a screen. `first` is where a real launch would open, for no knob or one that needs a test bank.
pub fn pick_mode(test_run: bool, first: Screen) -> Screen {
    match dev().screen.as_deref() {
        Some("main") => Screen::Main,
        Some("levelstart") => Screen::LevelStart,
        Some("saveunreadable") if test_run => Screen::SaveUnreadable, // only on a test bank: its "play without saving" must never reach a real save
        Some("play") => Screen::Play,
        Some("pause") => Screen::Pause,
        Some("settings") => Screen::Settings,
        Some("bodycharms") => Screen::BodyCharms,
        Some("focussetup") => Screen::FocusSetup,
        Some("apps") => Screen::Apps { from_settings: false },
        Some("focusrun") => Screen::FocusRun,
        Some("focusdone") => Screen::FocusDone,
        Some("feed") => Screen::Feed,
        Some("herbarium") => Screen::Herbarium,
        Some("garden") => Screen::GardenPlace,
        Some("barn") => Screen::BarnPlace,
        Some("caves") => Screen::CavesPlace,
        Some("kitchen") => Screen::KitchenPlace,
        Some("isle" | "house" | "map") => Screen::Isle,
        // SIGILS_SWISH="i@t" uses tray item i t seconds in (#851)
        Some("wardrobe") => Screen::Wardrobe,
        Some("research") => Screen::Research, // SIGILS_STUDY=n starts the coop with n focus minutes done (50 learns it), SIGILS_POUR=n adds sky
        Some("records") => Screen::Records, // SIGILS_ROLE=0|1|2 picks home, levels or focus (#852)
        Some("moth") => Screen::MothCart, // SIGILS_MOTH=n gives n starshine
        Some("journal") => Screen::Journal,
        Some("charms") => Screen::Charms, // SIGILS_CHARMS=1 a busy week, 2 also a journey walked (with SIGILS_XP)
        // these open bare; SIGILS_AWAY=1 shows a real return's Reunion
        Some("reunion") => Screen::Reunion,
        Some("create") if test_run => Screen::Create, // these write the save: only on a test bank
        Some("bankempty") => Screen::BankEmpty,
        Some("breakover") => Screen::BreakOver,
        Some("home") => Screen::Home, // with SIGILS_WINS=100 (#1039)
        Some("edit") if test_run => Screen::Edit,
        // a first-launch beat by name (sky, fall, hatch, name, who, breathe, cast, loop), with a fresh SIGILS_BANK save
        Some(b) if test_run && screen::Beat::ALL.iter().any(|x| format!("{x:?}").eq_ignore_ascii_case(b)) => {
            Screen::Onboard(screen::Beat::ALL.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(b)).unwrap_or(screen::Beat::Sky))
        }
        _ => first,
    }
}

/// `SIGILS_MOVES=n` leaves n moves on the board: shots of the finale, the stamps and the orb against par.
/// `SIGILS_END=win|lose` (needs a numeric `SIGILS_BANK`) opens on the board as it ends.
pub fn end_board(pl: &mut crate::Play, mode: &mut Screen, test_run: bool) {
    if let Some(n) = dev().moves.clone().and_then(|v| v.parse().ok()).filter(|_| test_run) {
        pl.game.moves_left = n;
    }
    match end_hook(test_run, dev().end.clone()) {
        Some(true) => {
            pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            pl.game.clear_blocker_goals(); // clouds, frost and the rest, so Win shots work at any level
            pl.deal.clear(); // and the HUD's goal counts with them
            // SIGILS_CLEARED=a,b,c,.. the gems cleared per colour: shots of the finale and the stamps
            for (c, n) in dev().cleared.iter().flat_map(|v| v.split(',')).enumerate().take(6) {
                pl.game.cleared[c] = n.parse().unwrap_or(0);
            }
            *mode = Screen::Play;
        }
        Some(false) => {
            (pl.game.moves_left, *mode) = (0, Screen::Play);
        }
        None => {}
    }
}

/// SIGILS_END: Some(true) win, Some(false) lose; the payout lands in the save, so only on a test bank
pub fn end_hook(test_run: bool, val: Option<String>) -> Option<bool> {
    match val.as_deref() {
        Some("win") if test_run => Some(true),
        Some("lose") if test_run => Some(false),
        _ => None,
    }
}

/// BankEmpty needs an empty bank, or BankRefilled leaves it at once; only a SIGILS_BANK save, never the real one
pub fn empty_bank_for_bankempty(mode: Screen, save: &mut coven_meta::Save, test_run: bool) {
    if mode == Screen::BankEmpty && test_run {
        save.bank.moves = 0;
    }
}

/// Desktop testing (with SIGILS_BANK): `SIGILS_THEY=1` / `SIGILS_HE=1` make Bumbleina they/them or he/him, to shoot copy that fills
/// pronouns and the boy art; `SIGILS_HAND=n` writes her lines in hand n (#647), to shoot each handwriting.
pub fn tweak_me(me: &mut coven_meta::copy::Bumbleina, save: &mut coven_meta::Save, test_run: bool) {
    if test_run && dev().they.is_some() {
        me.pronouns = coven_meta::copy::Pronouns::they_them();
        save.bumbleina = Some(me.clone());
    }
    if let Some(n) = dev().hand.clone().and_then(|n| n.parse().ok()).filter(|_| test_run) {
        me.hand = n;
        save.bumbleina = Some(me.clone());
    }
    if test_run && dev().he.is_some() {
        me.pronouns = coven_meta::copy::Pronouns::he_him();
        save.bumbleina = Some(me.clone());
    }
}

/// Desktop testing: `SIGILS_EDIT=n` opens the editor on level n, `SIGILS_STATS` the play stats, `SIGILS_GALLERY` the board-element gallery.
pub fn open_on(levels: usize, test_run: bool, mode: &mut Screen, idx: &mut usize, stats: &mut crate::log::Stats, save: &coven_meta::Save, now: u64) {
    if let Some(n) = dev().edit.clone().and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=levels).contains(&n)).filter(|_| test_run) {
        (*mode, *idx) = (Screen::Edit, n - 1);
    }
    if dev().stats.is_some() {
        *mode = Screen::Stats { from_settings: false };
        *stats = crate::log::summary(&crate::log::read_all(&crate::log::path()), crate::log::now_ms(), save.created_ms, screens::focus_done::local_offset(now));
    }
    if dev().gallery.is_some() {
        *mode = Screen::Gallery;
    }
}

fn parse_bank(v: &str) -> Option<u32> {
    v.parse().ok()
}

/// The knobs, read once. Unset everywhere but a test run.
pub fn dev() -> &'static Dev {
    static DEV: OnceLock<Dev> = OnceLock::new();
    DEV.get_or_init(Dev::load)
}

/// `SIGILS_STEP=secs` runs the clock a fixed step per frame, so two shot runs draw the same frames (#329). Read apart from
/// `dev()` because the unit tests set it with no bank; outside them it still needs a test run. A unit-test build has no GL
/// context, so it defaults to 0.016 (cached once, so no test can see `None` by running first, #1656).
pub fn step() -> Option<f64> {
    static STEP: OnceLock<Option<f64>> = OnceLock::new();
    *STEP.get_or_init(|| std::env::var("SIGILS_STEP").ok().filter(|_| cfg!(test) || dev().bank.is_some()).and_then(|s| s.parse().ok()).or(cfg!(test).then_some(0.016)))
}

/// Level `n` from the shipped `levels/` folder, for tests.
#[cfg(test)]
pub fn level(n: usize) -> coven_core::Level {
    let path = format!("{}/../levels/{n:04}.txt", env!("CARGO_MANIFEST_DIR"));
    coven_core::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Draw the selected plant, crystal, mushroom or cup preview.
pub fn plant_preview(show_plants: usize, u: f32, jw: &crate::Jewels, art: [&crate::plants::Plants; 3]) {
    use crate::*;
    let [plants, mushrooms, crystals] = art;
    if show_plants == 4 {
        use coven_meta::garden::{Bud, Species, GREEN};
        use plants::Stage::*;
        use screens::cup::Cup;
        let k = Mock::new();
        let mint = GEMS[GREEN as usize];
        let rows = [Bud::Plant(Species::Pumpkin), Bud::Plant(Species::BokChoy), Bud::Plant(Species::Strawberry)];
        let ends = [(mint, Cup::Empty, "empty"), (mint, Cup::Seeded, "seeded"), (SILVER, Cup::Locked, "locked")];
        for (r, (bud, (glow, end, word))) in rows.into_iter().zip(ends).enumerate() {
            let y = 230.0 + r as f32 * 170.0;
            let cups = [(Cup::Plant(bud, Sprout), "sprout"), (Cup::Plant(bud, Bud), "bud"), (Cup::Plant(bud, Bloom), "bloom"), (end, word)];
            for (j, (what, label)) in cups.into_iter().enumerate() {
                let x = 50.0 + j as f32 * 96.67;
                let glow = if j < 3 { screens::cup::bud_glow(bud) } else { glow };
                screens::cup::cup(jw, art, k.p(x, y), 0.85 * k.m, glow, what);
                text(Style::Caption.px(12.0 * k.m).tint(LABEL), label, vec2(k.p(x, 0.0).x, k.p(0.0, y + 16.0).y), 0.5);
            }
        }
        text(Style::Gallery.px(26.0 * u).tint(GALLERY_INK), "K: back", vec2(screen_width() / 2.0, 40.0 * u), 0.5);
    } else {
        let (set, names) = match show_plants {
            1 => (plants, &plants::SPECIES[..]),
            2 => (crystals, &plants::CRYSTALS[..]),
            _ => (mushrooms, &plants::MUSHROOMS[..]),
        };
        let (cw, ch) = (screen_width() / 3.0, (screen_height() - 80.0 * u) / 4.0);
        for (i, name) in names.iter().enumerate() {
            let o = vec2((i % 3) as f32 * cw, 80.0 * u + (i / 3) as f32 * ch);
            let bloom_h = (ch * 0.55).min(cw * 0.33 / set.bloom_aspect(i)); // a wide bloom must stay in its third of the cell
            for (j, st) in [plants::Stage::Sprout, plants::Stage::Bud, plants::Stage::Bloom].into_iter().enumerate() {
                set.draw(i, st, o + vec2(cw * (0.17 + 0.33 * j as f32), ch * 0.8), bloom_h);
            }
            text(Style::Gallery.px(22.0 * u).tint(GALLERY_INK), name, vec2(o.x + cw / 2.0, o.y + ch * 0.95), 0.5);
        }
        text(Style::Gallery.px(26.0 * u).tint(GALLERY_INK), ["K: crystals", "K: mushrooms", "K: cups"][show_plants - 1], vec2(screen_width() / 2.0, 40.0 * u), 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_numeric_sigils_bank_is_a_test_run() {
        let _serial = crate::ui::local::serial();
        assert_eq!(parse_bank("50"), Some(50));
        assert_eq!(parse_bank("/tmp/save"), None);
        assert_eq!(parse_bank(""), None);
    }
}
