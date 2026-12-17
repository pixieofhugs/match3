//! ADR 0003 rule 8: every save a shipped build wrote still loads. One fixture per layout era in tests/saves/.
use coven_meta::{barn::Stage, garden::Species, garden::Bud, kitchen::Dish, research::Study, xp, Save};

fn load(name: &str) -> Save {
    let p = format!("{}/tests/saves/{name}/save.json", env!("CARGO_MANIFEST_DIR"));
    Save::from_json(&std::fs::read_to_string(&p).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn bank_only_save_gets_every_later_default() {
    let s = load("v1_bank_only");
    assert_eq!(s.bank.moves, 12);
    assert!(s.gifted && s.focus.is_none() && s.bumbleina.is_none());
    assert_eq!(s.garden.pots, [None, None, None]);
    assert_eq!(s.progress.level(), 1);
    assert!(s.want.is_some() && s.tutorial);
}

#[test]
fn rewards_era_save_keeps_its_counters() {
    let s = load("v1_rewards");
    assert_eq!((s.bank.moves, s.rewards.sessions, s.rewards.since_big), (31, 3, 2));
}

#[test]
fn garden_era_save_keeps_pots_and_opens_violet() {
    let s = load("v1_garden");
    assert_eq!((s.bank.moves, s.sounds), (44, [true, false, true]));
    assert_eq!(s.garden.pots[0], Some(Bud::Plant(Species::Kale)));
    assert!(s.progress.level() >= 2, "pouring violet before XP existed keeps it open");
}

#[test]
fn progress_era_save_seeds_reached_from_wins() {
    let s = load("v1_progress");
    assert_eq!((s.bank.moves, s.progress.xp, s.progress.wins, s.progress.reached), (58, 120, 4, 4));
    assert_eq!(s.progress.level(), 3, "120 XP on #855's curve");
}

#[test]
fn twelve_dish_era_save_keeps_its_dishes_and_gains_room_for_the_rest() {
    let s = load("v1_twelve_dishes");
    assert_eq!((s.kitchen.dishes[Dish::Punch as usize], s.kitchen.dishes.iter().sum::<u32>()), (1, 1));
    assert_eq!(s.kitchen.dishes.len(), Dish::ALL.len());
    assert!(s.kitchen.ready(1), "a dragonfruit bowl that was ready at 10 min stays ready");
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s);
}

#[test]
fn current_save_loads_and_round_trips() {
    let s = load("v1_current");
    assert_eq!((s.bank.moves, s.progress.level(), s.garden.pots[2]), (77, 5, Some(Bud::Plant(Species::Daisy))));
    assert!(s.calm && xp::xp_for(5) <= 400);
    assert!(s.news().is_empty(), "told up to her level");
    assert_eq!(s.journal_declined, None, "from before #973: never said not today");
    let run = s.run.as_ref().unwrap();
    assert_eq!((run.level, run.seed, run.charms, run.moves.len()), (13, 4242, [false, true, false], 2));
    assert!(run.gift, "the welcome-back level survives a kill");
    let f = s.focus.as_ref().unwrap();
    assert_eq!((f.awake.clone(), f.welcomed), (vec![(1781600, 1781660)], true));
    assert_eq!((s.kitchen.book.clone(), s.kitchen.left(0), s.kitchen.dishes[Dish::Punch as usize]), (vec![Dish::PumpkinSoup], Some(6), 1));
    assert_eq!((s.kitchen.revealed_crops.clone(), s.kitchen.revealed.clone()), (vec![Species::Corn], vec![Dish::CornMuffins]));
    assert_eq!((s.research.tubes[0].study, s.research.tubes[0].done_min, s.research.learned.clone()), (Some(Study::Hive), 12, vec![Study::Coop, Study::BarnPlans, Study::CavesMap, Study::PatternBook, Study::RecordRoom]));
    assert_eq!((s.barn.stages, s.barn.paid[2], s.barn.names[1].as_str(), s.garden.hay), ([Stage::Empty, Stage::Home, Stage::Built, Stage::Empty], [true, false], "Biscuit", 3));
    assert_eq!(Save::from_json(&s.to_json()), Ok(s.clone()));
    assert_ne!(s.luck, Default::default(), "the luck counters survive");
    assert_eq!(s.starshine, 12);
    // serde fills a missing field with its default, so the round trip alone can't tell a stale fixture: compare the JSON itself
    let fixture = std::fs::read_to_string(format!("{}/tests/saves/v1_current/save.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (old, new): (serde_json::Value, serde_json::Value) = (serde_json::from_str(&fixture).unwrap(), serde_json::from_str(&s.to_json()).unwrap());
    assert_eq!(old, new, "the Save layout changed: add a new fixture era");
}

#[test]
fn bowl25_era_save_loads_and_round_trips() {
    let s = load("v1_bowl25");
    assert_eq!(s.kitchen.dishes.len(), 46);
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s);
}

#[test]
fn a_save_from_before_journeys_has_body_active_and_no_days() {
    let s = load("v1_current");
    assert_eq!(s.body_charms.journeys, Default::default(), "from before #1085: Body active, nothing learned");
    assert!(s.body_charms.offer(1, 20_700).is_none(), "no logged days kept yet: no step is due");
    assert_eq!(s.body_charms.charm_for(coven_meta::body_charm::Journey::Body).unwrap().name, "eat something");
}

#[test]
fn no_reveals_era_save_has_revealed_no_recipes() {
    let s = load("v1_no_reveals");
    assert_eq!((s.bank.moves, s.kitchen.book.clone()), (77, vec![Dish::PumpkinSoup]), "from before #866's reveal: nothing is revealed yet");
    assert!(s.kitchen.revealed_crops.is_empty() && s.kitchen.revealed.is_empty());
}

#[test]
fn a_46_dish_save_keeps_a_part_cooked_dragonfruit_bowl() {
    // her phone's save (a097a9f, after #1129): 46 dishes, a bowl 15 min into its 25
    let s = load("v1_no_bowl25");
    assert_eq!((s.kitchen.dishes.len(), s.kitchen.burners[1].done_min), (46, 15));
    assert!(!s.kitchen.ready(1));
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s);
}

#[test]
fn no_dish_want_era_save_keeps_its_crop_wish() {
    let s = load("v1_no_dish_want");
    assert_eq!((s.bank.moves, s.dish_want, s.wish()), (77, None, Some(coven_meta::want::Want::Crop(Species::Peach))), "from before #866: she wishes for a crop");
}

#[test]
fn harvest_era_save_gets_an_empty_barn() {
    let s = load("v1_harvest");
    assert_eq!((s.bank.moves, s.progress.level()), (77, 5));
    assert!(s.barn.stalls.iter().all(|t| *t == Default::default()) && s.barn.pantry == [0; 4], "from before the Barn: an empty one");
}

#[test]
fn barn_era_save_gets_empty_caves() {
    let s = load("v1_barn");
    assert_eq!((s.bank.moves, s.garden.pots[2]), (77, Some(Bud::Plant(Species::Daisy))));
    assert_eq!(s.caves, Default::default(), "from before the Caves: empty nooks");
}

#[test]
fn caves_era_save_greets_every_animal_once() {
    let s = load("v1_caves");
    assert_eq!((s.bank.moves, s.barn.greeted), (77, [false; 4]), "from before the Barn's hellos: none said yet");
}

#[test]
fn greeted_era_save_gets_an_empty_kitchen() {
    let s = load("v1_greeted");
    assert_eq!((s.bank.moves, s.barn.greeted), (77, [false; 4]));
    assert_eq!(s.kitchen, coven_meta::kitchen::Kitchen::default(), "from before the Kitchen: no pots, no book, no dishes");
}

#[test]
fn kitchen_era_save_has_seen_no_recipes_yet() {
    let s = load("v1_kitchen");
    assert_eq!((s.kitchen.book.len(), s.kitchen.seen), (1, 0), "from before the book tags: the one recipe is new");
}

#[test]
fn regrow_era_save_still_loads_without_its_regrow_flags() {
    let s = load("v1_regrow");
    assert_eq!((s.bank.moves, s.garden.pots[2]), (77, Some(Bud::Plant(Species::Daisy))), "the old `harvested` list is just ignored (#532)");
}

#[test]
fn no_run_era_save_has_no_level_in_progress() {
    let s = load("v1_no_run");
    assert_eq!((s.bank.moves, s.run), (77, None), "from before #633: no board to resume");
}

#[test]
fn no_created_era_save_keeps_its_whole_log() {
    let s = load("v1_no_created");
    assert_eq!((s.bank.moves, s.created_ms), (77, 0), "from before #650: 0 means every logged event counts");
    assert!(Save::new().created_ms > 0, "a new save is stamped, so its stats start at zero");
}

#[test]
fn no_facedown_era_save_has_face_down_focus_off() {
    let s = load("v1_no_facedown");
    assert_eq!((s.bank.moves, s.facedown), (77, false), "from before #620: off");
}

#[test]
fn no_swiped_era_save_gets_the_swipe_hint_and_keeps_the_flag_once_set() {
    let mut s = load("v1_no_swiped");
    assert_eq!((s.bank.moves, s.swiped), (77, false), "from before #768: the hint plays");
    s.swiped = true;
    assert!(Save::from_json(&s.to_json()).unwrap().swiped, "once swept, never again");
}

#[test]
fn no_trial_era_save_pays_one_a_minute_until_the_trial_starts() {
    let mut s = load("v1_no_trial");
    assert_eq!((s.bank.moves, s.pay_rate, s.trial, s.focus.as_ref().unwrap().rate), (77, 10, None, 10), "from before #906");
    s.set_day(20800);
    assert_eq!(s.trial.unwrap().start_day, 20800, "it starts on the first launch");
}

#[test]
fn no_focus_modes_era_save_is_gentle_with_an_empty_allow_list() {
    let s = load("v1_no_focus_modes");
    assert!(!s.deep && s.allow.is_empty(), "from before #899: gentle, the phone's defaults fill the allow-list when deep is first picked");
}

#[test]
fn no_practice_nudged_era_save_has_had_no_nudges() {
    let s = load("v1_no_practice_nudged");
    assert_eq!((s.bank.moves, s.practice_nudged), (77, vec![]), "from before #883: nothing nudged yet");
}

#[test]
fn no_body_charms_era_save_starts_with_the_four_defaults() {
    let s = load("v1_no_body_charms");
    assert_eq!(s.bank.moves, 77);
    let mut b = s.body_charms.clone();
    b.owned.clear(); // the shelf's items, filled on load
    assert_eq!(b, Default::default(), "from before #301: the four defaults and nothing else");
    let names: Vec<_> = load("v1_current").body_charms.garland.into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["water", "take my meds"], "her own garland is kept");
}

#[test]
fn no_rooms_era_save_wears_her_titles_outfit() {
    let s = load("v1_no_rooms");
    let me = s.bumbleina.clone().unwrap();
    let mut dressed = s.clone();
    dressed.meet(coven_meta::copy::Bumbleina { worn: Some(1), ..me.clone() });
    let back = Save::from_json(&dressed.to_json()).unwrap().bumbleina.unwrap();
    assert_eq!((back.worn, back.pronouns), (Some(1), me.pronouns.clone()), "a change survives a restart, pronouns untouched");
    assert_eq!((s.bank.moves, me.title, me.worn), (77, coven_meta::copy::Title::Prince, None), "from before the wardrobe (#851): the title's outfit");
    assert_eq!(s.records, Default::default(), "from before the record player (#852): each place's old rotation");
    assert_eq!(load("v1_current").records.stack(coven_meta::records::FOCUS).to_vec(), [2, 8, 13], "her custom focus stack keeps its order and skips the retired track");
}

#[test]
fn no_gift_era_run_is_not_a_gift() {
    let s = load("v1_no_gift");
    assert!(!s.run.unwrap().gift, "from before the welcome-back level was saved");
    assert!(s.focus.is_none());
}

#[test]
fn no_told_era_save_hears_the_levels_the_new_curve_gave() {
    let s = load("v1_no_told");
    assert_eq!((s.progress.level(), s.told), (5, 3), "400 XP: level 3 on #12's curve, 5 on #855's");
    assert!(!s.news().is_empty() && s.news().iter().all(|r| r.0 == 4 || r.0 == 5), "only levels 4 and 5 are news");
}

#[test]
fn no_told_era_save_gets_the_pots_its_new_level_unlocked() {
    let s = load("v1_no_told"); // 3 pots on disk, 400 XP: level 5 on #855's curve, which has 4 pots
    assert_eq!(s.garden.pots.len(), xp::pots(5));
}

#[test]
fn no_told_era_save_with_purple_mana_keeps_violet_open() {
    let s = load("v1_no_told_purple"); // 80 XP is level 3 now, but it held purple mana
    assert_eq!(s.progress.xp, xp::xp_for(4), "violet opens at level 4");
}

#[test]
fn no_told_era_save_with_purple_mana_at_old_level_one_is_not_lifted() {
    let s = load("v1_no_told_purple_low"); // 30 XP, 2 purple mana from a sigil: violet was never open
    assert_eq!(s.progress.xp, 30);
    assert_eq!((s.told, s.progress.level()), (1, 2), "only the level 2 her 30 XP earned on the faster curve is news, not 3 and 4");
}

#[test]
fn no_wins_since_place_era_save_starts_at_zero() {
    let s = load("v1_no_wins_since_place");
    assert_eq!((s.bank.moves, s.wins_since_place), (77, 0), "from before #904");
}

#[test]
fn no_home_seen_era_save_has_not_seen_the_homecoming() {
    let s = load("v1_no_home_seen");
    assert_eq!((s.progress.reached, s.progress.home_seen), (6, false), "from before #1039: the card is still to come");
}

#[test]
fn no_research_era_save_gets_an_empty_study_and_its_places() {
    let s = load("v1_no_research");
    assert_eq!((s.bank.moves, s.research.tubes, s.research.fresh), (77, Default::default(), None), "from before #577");
    assert!(PLACES.iter().all(|&p| s.research.learned(p) && s.research.built(p)), "and from before #1545, past the old gates");
}

const PLACES: [Study; 4] = [Study::BarnPlans, Study::CavesMap, Study::PatternBook, Study::RecordRoom];

#[test]
fn no_built_era_save_keeps_the_places_its_level_or_wakes_had_opened() {
    let s = load("v1_no_built");
    assert!(s.progress.level() >= 4 && !s.ladder);
    assert!(PLACES.iter().all(|&p| s.research.learned(p) && s.research.built(p)), "from before #1545: level 5 had the Barn and the Caves, an old save every room");
    assert!(s.caves_awake() && s.research.learned(Study::Coop), "the map deals violet; her own blueprint stays");
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s, "migrated once");
    // a ladder save: only what its level or wakes had reached
    let fixture = std::fs::read_to_string(format!("{}/tests/saves/v1_no_built/save.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let at = |xp: u32, woke: &[&str]| {
        let mut v: serde_json::Value = serde_json::from_str(&fixture).unwrap();
        (v["ladder"], v["woke"], v["progress"]["xp"]) = (true.into(), woke.into(), xp.into());
        let s = Save::from_json(&v.to_string()).unwrap();
        PLACES.into_iter().filter(|&p| s.research.built(p)).collect::<Vec<_>>()
    };
    assert_eq!(at(xp::xp_for(2), &[]), [], "below both gates");
    assert_eq!(at(xp::xp_for(3), &[]), [Study::BarnPlans]);
    assert_eq!(at(xp::xp_for(4), &[]), [Study::BarnPlans, Study::CavesMap]);
    assert_eq!(at(xp::xp_for(2), &["caves", "records"]), [Study::CavesMap, Study::RecordRoom], "already awake");
}

#[test]
fn pre_ladder_save_has_every_wake_done() {
    use coven_meta::wake::{self, Moment, Wake};
    let mut s = load("v1_no_wins_since_place"); // no `ladder`: from before #1132
    assert!(!s.ladder && [Wake::Moon, Wake::Garden, Wake::Feed, Wake::Journal, Wake::House, Wake::Caves, Wake::Ward].iter().all(|&w| wake::woken(&s, w)));
    assert_eq!((wake::take(&mut s, Moment::Main, 99), wake::take(&mut s, Moment::FocusDone, 99)), (None, None));
}

#[test]
fn no_starshine_era_save_starts_with_none() {
    let s = load("v1_no_starshine");
    assert_eq!((s.bank.moves, s.starshine), (77, 0), "from before #444");
}

#[test]
fn no_luck_era_save_starts_with_fresh_pity() {
    let s = load("v1_no_luck");
    assert_eq!((s.bank.moves, &s.luck), (77, &Default::default()), "from before #447");
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s);
}

#[test]
fn no_homes_era_save_keeps_the_animals_its_level_had_and_grants_no_more() {
    let s = load("v1_no_homes");
    assert_eq!(s.progress.level(), 5);
    assert_eq!(s.barn.stages, [Stage::Empty, Stage::Home, Stage::Home, Stage::Empty], "from before #448: the cow and the bees came with levels 4 and 5, the sheep (6) is yet to be built");
    assert_eq!((s.barn.names.clone(), s.garden.hay), (Default::default(), 0));
    assert!(Dish::PumpkinSoup.open(s.progress.level(), s.built_barn(), s.caves_built()) && Dish::HoneyCornbread.open(s.progress.level(), s.built_barn(), s.caves_built()), "her recipes stay open");
    let mut later = s.clone();
    later.progress.xp = xp::xp_for(6);
    assert!(!later.barn.here(coven_meta::barn::Animal::Sheep, later.progress.level()), "a level never grants one");
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s, "saved once, it never moves animals in again");
}

#[test]
fn a_save_from_before_petting_has_nobody_loved() {
    let s = load("v1_no_loved");
    assert!(s.garden.loved_day.is_empty() && s.barn.stalls.iter().all(|t| t.loved_day == 0));
    assert!(s.garden.boosted_day.is_empty() && s.barn.stalls.iter().all(|t| t.boosted_day == 0));
    assert_eq!(Save::from_json(&s.to_json()).unwrap(), s);
}

#[test]
fn a_spent_loved_boost_survives_a_save_and_load() {
    let mut s = load("v1_current");
    s.barn.stalls[0].boosted_day = 7;
    s.garden.boosted_day = vec![0, 7];
    let back = Save::from_json(&s.to_json()).unwrap();
    assert_eq!((back.barn.stalls[0].boosted_day, back.garden.boosted_day.clone()), (7, vec![0, 7]));
}

#[test]
fn the_shelf_survives_a_round_trip() {
    let s = load("v1_current");
    let sh = &s.shelf;
    assert_eq!((sh.items.len(), sh.task().unwrap().name.as_str(), sh.minutes(5), sh.by_name("read").unwrap().hidden), (18, "tidy", Some(40), true));
    assert_eq!(sh.history.len(), 3);
    assert_eq!(Save::from_json(&s.to_json()).unwrap().shelf, s.shelf);
}

#[test]
fn a_save_from_before_the_shelf_gets_the_starters_and_keeps_its_own_charms() {
    let s = load("v1_no_shelf");
    let names: Vec<&str> = s.shelf.shown().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["stretch", "walk", "tidy", "laundry", "cook", "read", "make", "work", "meditate", "study", "socialize", "water", "take my meds"], "her garland charms stay shown; breathe is hidden");
    let pool = s.body_charms.pool();
    assert!(pool.iter().all(|c| s.shelf.by_name(&c.name).is_some()), "every break-list charm is on the shelf, extras hidden");
    let water = s.shelf.by_name("water").unwrap().id;
    assert!(s.shelf.task.is_none() && s.shelf.history.iter().all(|e| e.item == Some(water) && e.min == 1), "only today's taps carry over");
    assert_eq!(s.shelf.history.len(), 2, "water twice today");
    assert_eq!(s.focus.as_ref().unwrap().task, None);
}

#[test]
fn a_ten_starter_save_keeps_water_and_breathe_as_plain_items_and_gains_the_three_new_starters() {
    let s = load("v1_ten_starters");
    let sh = &s.shelf;
    let (water, breathe) = (sh.by_name("water").unwrap(), sh.by_name("breathe").unwrap());
    assert!(!water.starter && !water.hidden, "water hangs on her garland: a shown, deletable item");
    assert!(!breathe.starter && breathe.hidden, "breathe is off her garland: hidden");
    assert_eq!((sh.by_name("water").unwrap().id, sh.by_name("breathe").unwrap().id, sh.task), (1, 3, Some(5)), "ids and the task stay");
    assert_eq!(sh.history[2].item, Some(1), "her water tick still points at water");
    let ids = ["meditate", "study", "socialize"].map(|n| sh.by_name(n).map(|i| (i.id, i.starter)));
    assert_eq!(ids, [Some((11, true)), Some((12, true)), Some((13, true))]);
    assert_eq!(sh.by_name("take my meds").unwrap().id, 16, "the item that sat on id 11 moved");
    assert_eq!(Save::from_json(&s.to_json()).unwrap().shelf, s.shelf, "migrating twice changes nothing");
}

/// A #1309 save (ten starters, garland water, stretch and her own "Dance", a few ticks) after #1317's migration.
#[test]
fn a_1309_save_with_water_on_the_garland_keeps_it_shown_and_every_tick() {
    let p = format!("{}/tests/saves/v1_ten_starters/save.json", env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(p).unwrap().replace("take my meds", "Dance").replace(
        r#"{ "name": "water", "glyph": "Drop", "gem": 4 }, "#,
        r#"{ "name": "water", "glyph": "Drop", "gem": 4 }, { "name": "stretch", "glyph": "Stretch", "gem": 2 }, "#,
    );
    // the shelf's task sits on kitchen's id (13) and the running focus's on Dance's (11): both ids move, and both must follow
    let json = json.replace(r#""task": 5,"#, r#""task": 13,"#).replace(r#""focus": { "start""#, r#""focus": { "task": 11, "start""#);
    let json = json.replace(r#""name": "kitchen", "glyph": "Kettle", "gem": 1, "moving": false, "hidden": true"#, r#""name": "kitchen", "glyph": "Kettle", "gem": 1, "moving": false, "hidden": false"#);
    let json = json.replace(r#"{ "item": 1, "min": 1, "day": 20600 }]"#, r#"{ "item": 1, "min": 1, "day": 20600 }, { "item": 11, "min": 1, "day": 20600 }, { "item": 3, "min": 1, "day": 20600 }, { "item": 2, "min": 1, "day": 20600 }]"#);
    let mut s = Save::from_json(&json).unwrap();
    assert_eq!(s.body_charms.garland.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["water", "stretch", "Dance"]);
    let sh = &s.shelf;
    let water = sh.by_name("water").unwrap();
    assert!(!water.hidden && water.id == 1, "on her garland: water stays shown");
    assert!(sh.by_name("breathe").unwrap().hidden, "breathe isn't on her garland: hidden");
    let had = ["water", "stretch", "breathe", "walk", "tidy", "laundry", "cook", "read", "make", "work", "Dance", "say hi", "kitchen", "sunshine", "text a friend"];
    assert!(had.iter().all(|n| sh.by_name(n).is_some()), "nothing she had is lost");
    let ticks: Vec<Option<&str>> = sh.history.iter().map(|e| e.item.map(|id| sh.item(id).unwrap().name.as_str())).collect();
    assert_eq!(ticks, [Some("tidy"), None, Some("water"), Some("Dance"), Some("breathe"), Some("stretch")], "every tick still names its item");
    assert_eq!(sh.shown().count(), 13, "twelve and the kitchen the task sits on");
    assert_eq!(sh.task().map(|i| i.name.as_str()), Some("kitchen"), "the shelf's task follows its item's move");
    let run = s.focus.as_ref().unwrap().task.and_then(|t| sh.item(t)).map(|i| i.name.as_str());
    assert_eq!(run, Some("Dance"), "so does the running session's");
    assert!(s.shelf.add("plants", coven_meta::body_charm::Glyph::Sprout, 3, false), "room to add");
}

#[test]
fn ladder_save_that_woke_feed_gets_the_house_on_the_next_main_take() {
    use coven_meta::wake::{self, Moment, Wake};
    let mut s = load("v1_woke_feed");
    assert!(s.ladder && s.woke == [Wake::Moon, Wake::Garden, Wake::Feed]);
    assert_eq!(wake::take(&mut s, Moment::Main, 99), Some(Wake::House));
}

#[test]
fn a_task_settled_after_six_belongs_to_the_day_it_finished() {
    let mut save = Save::fresh();
    let task = save.shelf.shown().next().unwrap().id;
    assert!(save.shelf.set_task(Some(task)));
    let six = 40 * 86400 + 6 * 3600;
    let finish = six - 60;
    let settled = six + 60;
    let preset = coven_meta::focus::DEFAULT_PRESET;
    save.begin(finish - u64::from(preset.focus_min) * 60, preset);
    save.focus.as_mut().unwrap().recalc(settled, &mut save.bank, &[]);
    assert!(save.settle(settled, 0));
    let entry = save.shelf.history.last().unwrap();
    assert_eq!((entry.item, entry.min, entry.day), (Some(task), preset.focus_min, 39));
}

#[test]
fn a_save_from_before_wish_day_loads_with_none_so_its_wish_waits() {
    let s = load("v1_no_wish_day");
    assert_eq!(s.wish_day, None, "from before #1488: counts as today on the next open");
}

#[test]
fn a_save_from_before_collected_has_not_collected_a_dish() {
    let s = load("v1_no_collected");
    assert!(!s.kitchen.collected, "from before #1488: her next collected dish rolls her wish");
}
