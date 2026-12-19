//! What one frame does, split out of `main()` (#1104): `draw_screen` draws the current screen and collects its events,
//! `apply_effects` routes them and lands the effects.

use super::*;

/// Shared read-only resources for a screen draw. Plant art is ordered plant, mushroom, crystal.
pub struct Kit<'a> {
    pub jw: &'a Jewels,
    pub store: &'a store::Store,
    pub art: [&'a plants::Plants; 3],
    pub bee: chibi::Art,
}

pub fn begin_stage(mode: Screen, flow: &screen::Flow, calm: bool, over_board: bool) -> motion::Shown {
    motion::set_reduced(calm);
    let shown = flow.shown(mode);
    SHOWN.set((shown, flow.busy(mode)));
    let stars = mode.motion() == motion::Motion::Stars;
    stage::begin(stars, flow.since, flow.going.is_some(), page_pin());
    if mode.motion() == motion::Motion::Popup {
        stage::popup(flow.since, flow.going.is_some(), page_pin());
    } else if mode == Screen::Win {
        stage::popup(screens::win::win_pin().filter(|_| flow.going.is_none()).unwrap_or(flow.since), flow.going.is_some(), None);
        stage::win();
    }
    if stars {
        stage::part(0, Rect::new(0.0, 0.0, screen_width(), screen_height())); // a screen that declares no parts is one
    }
    if !over_board {
        pose(shown);
    }
    shown
}

/// The loop's state that `draw_screen` reads or writes, borrowed from `main()` for one frame.
pub struct Draw<'a> {
    pub kit: &'a Kit<'a>,
    pub mode: Screen,
    pub u: f32,
    pub keys: bool,
    pub shown: motion::Shown,
    pub switches: [bool; 3],
    pub seed: u64,
    pub test_seed: Option<coven_meta::garden::Species>,
    pub drifted: bool,
    pub fresh: Option<(coven_meta::wake::Wake, f64)>,
    pub today: &'a dyn Fn(u64) -> u64,
    pub flow: &'a screen::Flow,
    pub levels: &'a mut Vec<Level>,
    pub idx: &'a mut usize,
    pub rate: &'a mut Option<f64>,
    pub save_err: &'a mut Option<String>,
    pub save: &'a mut coven_meta::Save,
    pub clock: &'a mut screens::focus_run::Clock,
    pub me: &'a mut coven_meta::copy::Bumbleina,
    pub lines: &'a coven_meta::journal::Lines,
    pub from: &'a [Screen],
    pub stats: &'a log::Stats,
    pub fx_page: &'a mut bool,
    pub controls_page: Option<usize>,
    pub icon_page: bool,
    pub spell_page: bool,
    pub runes_page: bool,
    pub access: &'a mut screens::focus_setup::Access,
    pub bell: &'a mut screens::focus_setup::Access,
    pub recent: &'a [String],
    pub labels: &'a std::collections::HashMap<String, String>,
    pub focus_pick: &'a mut screens::focus_setup::FocusPick,
    pub face_down: &'a mut platform::FaceDown,
    pub gift_preview: &'a mut Option<screens::feed::parcel::Preview>,
    pub feed_pick: &'a mut screens::feed::FeedPick,
    pub feed_ui: &'a mut screens::feed::FeedUi,
    pub kitchen: &'a mut screens::kitchen::KitchenUi,
    pub garden: &'a mut screens::garden::GardenUi,
    pub place: &'a mut screens::place::PlaceUi,
    pub caves: &'a mut screens::caves::CavesUi,
    pub barn: &'a mut screens::barn::BarnUi,
    pub moth: &'a mut screens::moth::MothUi,
    pub jars: &'a mut screens::jars::JarsUi,
    pub journal: &'a mut screens::journal::JournalUi,
    pub journeys: &'a mut screens::journeys::JourneysUi,
    pub charms: &'a mut screens::charms::CharmsUi,
    pub starlight: &'a mut screens::starlight::StarlightUi,
    pub reveal: &'a mut screens::recipe_reveal::RecipeRevealUi,
    pub records_ui: &'a mut screens::records::RecordsUi,
    pub shelf: &'a mut screens::shelf_sheet::ShelfSheetUi,
    pub swish: &'a mut screens::swish::SwishUi,
    pub apps_ui: &'a mut screens::apps::AppsUi,
    pub bank_ui: &'a mut screens::bank_empty::BankEmptyUi,
    pub over: &'a mut screens::break_over::BreakOverUi,
    pub room: &'a mut screens::charms_room::CharmsRoomUi,
    pub study: &'a mut screens::coop_study::CoopStudyUi,
    pub create: &'a mut screens::create::CreateUi,
    pub feel_ui: &'a mut screens::feel::FeelUi,
    pub house: &'a mut screens::house_map::HouseMapUi,
    pub onboard: &'a mut screens::onboard::OnboardUi,
    pub poke: &'a mut screens::poke::PokeUi,
    pub reunion: &'a mut screens::reunion::ReunionUi,
    pub settings: &'a mut screens::settings::SettingsUi,
    pub stats_ui: &'a mut screens::stats::StatsUi,
    pub thoughts: &'a mut screens::thoughts::ThoughtsUi,
    pub wardrobe: &'a mut screens::wardrobe::WardrobeUi,
    pub well: &'a mut screens::well::WellUi,
    pub win_ui: &'a mut screens::win::WinUi,
    pub charms_ui: &'a mut screens::body_charms::BodyCharmsUi,
    pub run_ui: &'a mut screens::focus_run::FocusRunUi,
    pub focus_ui: &'a mut screens::focus_setup::FocusSetupUi,
    pub focus_done: &'a mut screens::focus_done::FocusDoneUi,
    pub barn_home: &'a mut screens::barn::homecoming::Homecoming,
    pub herb: &'a mut [usize; 2],
    pub gift: &'a mut bool,
    pub gift_restarts: &'a mut u8,
    pub nudge: &'a mut bool,
    pub paid: &'a mut (Option<coven_meta::garden::Species>, [u32; 6]),
    pub pl: &'a mut Play,
}

/// The screen under `mode` (and its popups), drawn; the events it reports come back after those already in `evs`.
pub fn draw_screen(f: Draw, mut evs: Vec<Event>) -> Vec<Event> {
    let Draw {
        mode, u, keys, shown, switches, seed, test_seed, drifted, fresh, today, flow,
        levels, idx: idx_r, rate, save_err, save, kit, clock, me, lines, from, stats,
        fx_page: fx_r, controls_page, icon_page, spell_page, runes_page, access, bell, recent, labels,
        focus_pick, face_down, gift_preview, feed_pick, feed_ui, kitchen, garden, place, caves, barn, moth, jars, journal, journeys, charms, starlight, reveal, records_ui, shelf, swish, apps_ui, bank_ui, over, room, study, create, feel_ui, house, onboard, poke, reunion, settings, stats_ui, thoughts, wardrobe, well, win_ui, charms_ui, run_ui, focus_ui, focus_done, barn_home, herb,
        gift: gift_r, gift_restarts: restarts_r, nudge: nudge_r, paid: paid_r, pl,
    } = f;
    let (mut idx, mut gift, mut gift_restarts, mut nudge, mut paid, mut fx_page) = (*idx_r, *gift_r, *restarts_r, *nudge_r, *paid_r, *fx_r);
    let Kit { jw, store, bee, .. } = *kit;
    match mode {
        // the phone woke mid-break: the nightlight, whatever screen is under it (#301)
        _ if screens::break_over::resting(save, clock.now, clock.woke) => screens::break_over::rest(save, clock.now, bee),
        Screen::BodyCharms => evs.extend(screens::body_charms::draw(kit, charms_ui, swish, save, from.last() == Some(&Screen::FocusSetup))),
        Screen::Stats { .. } => {
            evs.extend(screens::stats::draw(stats_ui, stats, &save.today, dev().stats.as_deref() == Some("dev"), jw));
        }
        Screen::Gallery => {
            fx_page ^= is_key_pressed(KeyCode::F);
            if let Some(page) = controls_page {
                control::gallery(jw, page);
            } else if icon_page {
                icon::sheet(u);
            } else if spell_page {
                screens::spell_sheet(jw);
            } else if runes_page {
                screens::gallery::runes(jw);
            } else if fx_page {
                screens::gallery::fx(jw, u);
            } else {
                screens::gallery::draw(jw, u);
            }
        }
        Screen::Edit => {
            if screens::editor::draw(levels, &mut idx, rate, save_err, u, jw) {
                evs.push(Event::EditorDone);
            }
        }
        Screen::Main => {
            let today = today(clock.now);
            let recall = coven_meta::journal::recall(&save.journal, today).map(|p| {
                let short: String = if p.answer.chars().count() > 40 { p.answer.chars().take(38).chain("...".chars()).collect() } else { p.answer.clone() };
                (me.fill(lines.recall(today)).replace("{answer}", &short), short)
            });
            let ask = save.can_answer(today) && save.journal_declined != Some(today);
            screens::journeys::begin_settle(journeys, &mut save.body_charms.journeys, get_time() as f32);
            // the exit check-in's cloud (#1453) takes the taps under it before Main does: nothing on Main answers through it
            let feel = screens::feel::on_main(feel_ui, save, clock.now);
            let ev = ui::control::asleep(feel.is_some_and(|r| r.contains(pointer())), || screens::main_screen::draw(kit, idx + 1, save.progress, save.progress.kingdom(levels.len()), save.bank.moves, store.paused(), &save.garden, screens::house_map::isle_ready(save), screens::house_map::held(house, save, false, Some(clock.now)), ask, recall.as_ref().map(|(l, a)| (l.as_str(), a.as_str())), save, &screens::wish(me, lines, save), save.roll_due(), save.doing(), fresh.filter(|f| get_time() - f.1 < WAKE_SECS).map(|f| f.0), screens::focus_run::status(save, clock.now).as_ref(), journeys, thoughts));
            screens::reunion::bunny(save.reunion.mess);
            if let Some(cloud) = feel {
                screens::feel::draw(feel_ui, &Mock::new(), kit.jw, kit.store, save, cloud, clock.now);
            }
            evs.extend(ev);
        }
        Screen::Settings => {
            let (mut sky, on, mut teach, mut calm, mut facedown, mut mood) = (save.weather.on, (if save.deep { &save.allow } else { &save.apps }).iter().filter(|a| a.on).count(), save.tutorial, save.calm, save.facedown, save.mood.on == Some(true));
            evs.extend(screens::settings::draw(kit, settings, &mut save.sounds, &mut teach, &mut calm, &mut facedown, &mut mood, &mut sky, save.deep, &me.name, on, save.body_charms.garland.len(), access.check(get_time(), platform::has_usage_access)));
            if teach != save.tutorial {
                tutorial::set(save, teach);
                store.write(save);
            }
            if calm != save.calm {
                save.calm = calm;
                store.write(save);
            }
            if facedown != save.facedown {
                save.facedown = facedown;
                store.write(save);
            }
            if mood != (save.mood.on == Some(true)) {
                save.mood.answer(mood);
                store.write(save);
            }
            if sky != save.weather.on {
                crate::sky::answer(save, store, sky); // the OS location prompt follows a switch on
            }
        }
        Screen::FocusSetup => {
            let deep = save.deep;
            let granted = access.check(get_time(), platform::has_usage_access);
            let (bell_offer, mood) = (save.bell_offer, save.mood.clone());
            let ev = screens::focus_setup::draw(kit, focus_ui, bank_ui, shelf, swish, focus_pick, save, clock.now, granted, labels);
            if let Some(paid) = focus_ui.take_seal() {
                run_ui.note_seal(charms_ui, paid); // Begin paid the old seal: FocusRun's pill shows it
            }
            if save.mood != mood {
                store.write(save); // her answer and her pick survive a kill before Begin (#1472)
            }
            if save.deep != deep {
                store.write(save); // the mode and its first allow-list survive a kill before Begin
            }
            // face-down focus (#620): starts the picked session like Begin; never pauses or stops one
            if screens::shelf_sheet::take_dirty(shelf) {
                store.write(save); // the shelf's task, charms and edits survive a kill before Begin (#1304)
            }
            // a moving task (tidy, laundry, cook, or any marked moving) can't be face-down
            let moving = save.shelf.task.is_some_and(|t| save.shelf.moving(t));
            // the armed setting-up spell listens for the flip even with face-down focus off: the flip is its job (#1469)
            let listens = screens::focus_setup::flip_listens(focus_pick, save);
            if face_down.poll(listens && !moving && focus_pick.bell == screens::focus_setup::BellGate::Idle, ev.is_some() || drifted, get_time()) {
                face_down.stop();
                let begin = screens::focus_setup::flip_begin(focus_ui, focus_pick, save, clock.now);
                if let Some(paid) = focus_ui.take_seal() {
                    run_ui.note_seal(charms_ui, paid);
                }
                screens::shelf_sheet::reset(shelf); // it must not be open on the next visit
                platform::buzz(save.sounds[2], platform::Buzz::Fire);
                evs.extend(begin);
            }
            if bell_offer != save.bell_offer {
                store.write(save); // persist Begin before handing off to the system dialogs
                if matches!(save.bell_offer, Some(coven_meta::BellOffer::Waiting { .. })) {
                    platform::request_bell_permissions();
                }
            }
            evs.extend(ev);
            if focus_pick.bell == screens::focus_setup::BellGate::Idle {
                screens::poke::at_with(poke, me, { let b = screens::focus_setup::BEE; Mock::new().r(b[0], b[1], b[2], b[3]) }, &coven_meta::copy::FOCUS_POKES);
            }
        }
        Screen::Apps { .. } => {
            let (ev, changed) = screens::apps::draw(apps_ui, save, recent, labels, jw);
            if changed {
                store.write(save);
            }
            evs.extend(ev)
        }
        Screen::FocusRun => {
            let bell_on = bell.check(get_time(), platform::notifications_allowed);
            evs.extend(screens::focus_run::draw(kit, run_ui, charms_ui, poke, save, clock.now, bell_on, me))
        }
        Screen::FocusDone => {
            evs.extend(screens::focus_done::draw(focus_done, charms_ui, journeys, house, poke, kit, save, clock.now, me, fresh.is_some()));
        }
        Screen::Feed => {
            let gift = gift_preview.as_mut().and_then(|p| p.frame(get_time() as f32, &Mock::new(), |_| {}));
            // Hold Feed's controls, including bowl drags, through the dismissal press.
            let shown = SHOWN.get();
            if gift.is_some() { SHOWN.set((shown.0, true)); }
            evs.extend(control::asleep(gift.is_some(), || screens::feed::draw(kit, feed_ui, poke, feed_pick, save, me, lines, gift)));
            SHOWN.set(shown);
            if let (Some(preview), Some(frame)) = (&gift_preview, gift) { preview.draw(frame, jw, me); }
        }
        Screen::GardenPlace => evs.extend(screens::garden::draw(kit, garden, place, reveal, swish, save)),
        Screen::BarnPlace => {
            evs.extend(screens::barn::draw(kit, barn, jars, swish, place, save, barn_home));
        }
        Screen::CavesPlace => evs.extend(screens::caves::draw(kit, caves, reveal, swish, save)),
        Screen::Research => evs.extend(screens::coop_study::draw(kit, study, swish, save)),
        Screen::Isle => evs.extend(screens::house_map::draw(house, save, jw)),
        Screen::MothCart => evs.extend(screens::moth::draw(kit, moth, jars, starlight, room, well, me, save, today(clock.now), screens::wardrobe::take_fetch(wardrobe))),
        Screen::Wardrobe => evs.extend(screens::wardrobe::draw(kit, wardrobe, me, swish, save)),
        Screen::Records => evs.extend(screens::records::draw(kit, records_ui, swish, save)),
        Screen::KitchenPlace => evs.extend(screens::kitchen::draw(kit, kitchen, save, clock.now)),
        Screen::Herbarium => evs.extend(screens::herbarium::draw(kit, herb, &save.garden, &save.barn, save.research.learned(coven_meta::research::Study::BarnPlans), save.progress.level())),
        Screen::Journal => {
            let today = today(clock.now);
            evs.extend(screens::journal::draw(kit, journal, me, save, lines, today))
        }
        Screen::Charms => evs.extend(screens::charms::draw(kit, charms, journeys, save, clock.now)),
        Screen::Reunion => evs.extend(screens::reunion::draw(kit, reunion, poke, me, save)),
        Screen::Create => {
            evs.extend(screens::create::draw(kit, create, me, save));
            screens::poke::at(poke, me, Mock::new().r(103.0, 88.0, 184.0, 166.0));
        }
        Screen::Onboard(beat) => evs.extend(screens::onboard::draw(kit, onboard, create, poke, beat, me, save)),
        Screen::Home => evs.extend(screens::home::draw(kit, save)),
        Screen::SaveUnreadable => evs.extend(screens::save_unreadable::draw(jw)),
        Screen::BreakOver => {
            let was = gift;
            evs.extend(screens::break_over::draw(kit, over, house, charms_ui, shelf, swish, save, clock.now, &mut gift));
            if gift && !was {
                gift_restarts = 0;
            }
            screens::poke::at(poke, me, Mock::new().r(65.0, 95.0, 260.0, 200.0));
        }
        _ => {
            // the board, under whichever popup is open; it only moves while it's the Play screen
            let live = mode == Screen::Play;
            if keys && live && is_key_pressed(KeyCode::P) && pl.queue.is_empty() {
                // desktop test key: turn four pieces into one of each power piece
                let pieces: Vec<usize> = (0..pl.game.cells.len()).filter(|&i| pl.game.cells[i].is_piece()).collect();
                for (k, p) in [Power::Row, Power::Col, Power::Bomb, Power::Star].into_iter().enumerate() {
                    let i = pieces[(k * 2 + 1) * pieces.len() / 9 + k];
                    pl.game.cells[i] = Cell::Special(pl.game.cells[i].color().unwrap_or(0), p);
                }
                pl.shown = pl.game.cells.clone();
            }
            if keys && live && pl.queue.is_empty() {
                // desktop test keys: W wins the level, L loses it
                if is_key_pressed(KeyCode::W) {
                    pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
                }
                if is_key_pressed(KeyCode::L) {
                    pl.game.moves_left = 0;
                }
            }
            let h = pl.game.h;
            let b = Board::play(screen_width(), screen_height(), pl.game.w, h).board;
            pl.frozen = save.bank.is_empty() && !gift;
            pl.rec.gift = gift; // saved with the run, so a kill mid-gift resumes free
            pl.buzz = save.sounds[2];
            if save.satchel.unlock(idx as u32 + 1) {
                store.write(save); // an item's unlock level: its 3 free uses
            }
            if live {
                let before = pl.landed.mana();
                step_play(pl, &b, h, u, &save.satchel, save.tutorial);
                crown_pulses(&mut pl.pouch_pulse, before, pl.landed.mana(), get_frame_time());
                if swipe_dismisses_intro(pl, save) {
                    store.write(save); // the swap is the card's okay (#427)
                }
                if pl.touched {
                    if let Some(n) = pl.lesson.take() {
                        tutorial::seen(save, &tutorial::charm(CHARMS[n]));
                    }
                }
                if let Some(k) = pl.used.take() {
                    save.satchel.spend(k);
                    save.run = Some(pl.rec.clone());
                    store.write(save);
                }
                if std::mem::take(&mut pl.swapped) {
                    if !gift {
                        save.today.spend(); // an earned move, for the day's play check-in on the way out (#1453)
                    }
                    draw_swap(&mut save.bank, gift); // every legal swap draws one move; illegal swaps never set `swapped`
                    save.run = Some(pl.rec.clone()); // the same write, so a resumed run never draws its moves again
                    // two takes of the same kerplunk, picked at random so swaps don't sound stamped
                    sfx::play(["swap-1", "swap-2"][macroquad::rand::gen_range(0, 2)]);
                    practice_nudge(pl, save, idx as u32 + 1);
                    store.write(save);
                }
                if gift && pl.game.won() && !pl.credited {
                    pl.game.moves_left = 0; // a gift level spent no moves, so it refunds none (#301)
                }
                if let Some(p) = pay_end(pl, save, idx, seed) {
                    paid = (test_seed.or(p.0), p.1);
                    store.write(save);
                }
                if save.bank.is_empty() && !gift && pl.queue.is_empty() && !pl.over() {
                    evs.push(Event::BankRanOut);
                }
            }
            if mode == Screen::BankEmpty && !save.bank.is_empty() {
                evs.push(Event::BankRefilled);
            }
            if mode == Screen::LevelStart {
                // a due ElementIntro owns the guide, so a charm lesson waits for a level without one
                let intro = tutorial::intro(idx as u32 + 1).is_some_and(|it| tutorial::due(save, it.id));
                sync_charms(pl, CHARMS.map(|c| !intro && tutorial::due(save, &tutorial::charm(c))));
            }
            screens::board::draw(pl, &b, jw);
            screens::board::fx(pl, &b, jw);
            if screens::hud::draw(pl, idx + 1, save.bank.moves, u, jw, &b, &save.satchel, live, mode != Screen::LevelStart) {
                evs.push(Event::OpenPause);
            }
            // On the finishing move, give the last mark time to land before the end card covers the spell.
            if live && !screens::hud::finishing_goal(pl, get_time() as f32) {
                if let Some(first) = end_due(pl) {
                    if first {
                        log::log("end", &end_fields(pl, idx + 1, ""));
                        pl.end_t = 0.0;
                        if pl.game.won() {
                            platform::buzz(pl.buzz, platform::Buzz::Win);
                        }
                        gift = false;
                    }
                    evs.push(if pl.game.won() { Event::LevelWon } else { Event::LevelLost });
                }
            }
            jewel::draw_dust(&pl.dust, u);
            // #1610: the first time a rose gem pays another colour, Bumbleina says so, once
            if pl.wilded && screens::hint_once(save, "rosewild", "my heart goes where you need it ♡", vec2(screen_width() / 2.0, screen_height() * 0.3)) {
                store.write(save);
            }
            if let Some(g) = pl.guide.filter(|_| live) {
                screens::intro::guide(&b, g);
            }
            if let Some(it) = pl.intro.filter(|_| live) {
                screens::intro::element(it, &b, &pl.game, pl.guide, jw, bee);
            }
            if matches!(mode, Screen::Win | Screen::OutOfMoves) {
                pl.end_t += get_frame_time();
            }
            pose(shown);
            stage::layer(shown.alpha); // the popup layer fades as one, ended by stage::end
            if nudge {
                stage::part(screens::stop_nudge::PART, Rect::new(0.0, 0.0, screen_width(), screen_height())); // one part, so its buttons wait for it to land
                match screens::stop_nudge::draw(kit) {
                    Some(true) => evs.push(Event::OpenFocus),
                    Some(false) => nudge = false,
                    None => {}
                }
            }
            evs.extend(match mode {
                _ if nudge => None,
                // ItemUnlock comes first on an item's unlock level, while the tutorial has it due
                Screen::LevelStart => match (0..UNLOCK_AT.len()).find(|&k| UNLOCK_AT[k] == idx as u32 + 1).filter(|&k| tutorial::due(save, &tutorial::item(k))) {
                    Some(k) => {
                        stage::part(1, Rect::new(0.0, 0.0, screen_width(), screen_height())); // one part: it fades in and out whole
                        if screens::intro::item(k, jw, bee) {
                            tutorial::seen(save, &tutorial::item(k));
                            (pl.arrived, pl.coins) = (get_time() as f32, Some((get_time() as f32, k)));
                            // a new charm comes already picked, so its first Cast shows what it does (#428)
                            if let Some(n) = CHARMS.iter().position(|&c| c == k) {
                                pl.charms[n] = !pl.touched;
                            }
                            store.write(save);
                        }
                        None
                    }
                    None => {
                        let ev = screens::level_start::draw(pl, idx + 1, save.progress.home(levels.len()), levels[idx].hard, jw, &save.satchel, screens::level_start::bank_shown(gift, save.bank.moves), coven_meta::wake::woken(save, coven_meta::wake::Wake::Garden), &b);
                        charm_hint(pl, idx as u32 + 1, save, store, jw);
                        ev
                    }
                },
                Screen::Pause => screens::pause::draw(&mut save.sounds, gift && gift_restarts > 0, jw),
                Screen::Win => screens::win::draw(kit, win_ui, house, pl, u, (save, levels.len()), paid, clock.now),
                Screen::OutOfMoves => screens::lose::draw(kit, pl, paid.1, save.garden.has_visited()),
                Screen::BankEmpty => screens::bank_empty::draw(kit, bank_ui, feel_ui, save, clock.now),
                _ => None,
            });
            if mode == Screen::BankEmpty && !nudge {
                screens::poke::at(poke, me, Mock::new().r(10.0, 169.0, 166.0, 167.0)); // her in screens::bank_empty
            }
        }
    }
    if save.sounds != switches {
        store.write(save);
    }
    evs.extend(screens::focus_run::pill(save, mode, clock.now));
    if screens::focus_run::first_wander(save, clock.now) {
        store.write(save);
        screens::tell(screens::focus_run::WANDER_LINE, crate::ui::voice::her_face().unwrap_or(Mock::new().p(195.0, 300.0)));
    }
    stage::end(jw, flow.going.is_some());
    stage::layer(shown.alpha); // end reset it; the bubble fades with the popup it sits over
    evs.extend(screens::bubble()); // over the screen, in its pose and under its veil
    stage::layer(1.0); // unpose's veil must not fade with the popup, or the board flashes
    unpose(shown);
    (*idx_r, *gift_r, *restarts_r, *nudge_r, *paid_r, *fx_r) = (idx, gift, gift_restarts, nudge, paid, fx_page);
    evs
}

/// The loop's state that `apply_effects` reads or writes, borrowed from `main()` for one frame.
pub struct Apply<'a> {
    pub desktop: bool,
    pub on_break: bool,
    pub paid_seed: Option<coven_meta::garden::Species>,
    pub mode: &'a mut Screen,
    pub idx: &'a mut usize,
    pub seed: &'a mut u64,
    pub gift: &'a mut bool,
    pub gift_restarts: &'a mut u8,
    pub nudge: &'a mut bool,
    pub garden_since: &'a mut u64,
    pub fresh: &'a mut Option<(coven_meta::wake::Wake, f64)>,
    pub flow: &'a mut screen::Flow,
    pub from: &'a mut Vec<Screen>,
    pub recent: &'a mut Vec<String>,
    pub labels: &'a mut std::collections::HashMap<String, String>,
    pub stats: &'a mut log::Stats,
    pub me: &'a mut coven_meta::copy::Bumbleina,
    pub focus_pick: &'a mut screens::focus_setup::FocusPick,
    pub kitchen: &'a mut screens::kitchen::KitchenUi,
    pub garden: &'a mut screens::garden::GardenUi,
    pub caves: &'a mut screens::caves::CavesUi,
    pub barn: &'a mut screens::barn::BarnUi,
    pub moth: &'a mut screens::moth::MothUi,
    pub jars: &'a mut screens::jars::JarsUi,
    pub journal: &'a mut screens::journal::JournalUi,
    pub journeys: &'a mut screens::journeys::JourneysUi,
    pub charms: &'a mut screens::charms::CharmsUi,
    pub starlight: &'a mut screens::starlight::StarlightUi,
    pub shelf: &'a mut screens::shelf_sheet::ShelfSheetUi,
    pub apps_ui: &'a mut screens::apps::AppsUi,
    pub study: &'a mut screens::coop_study::CoopStudyUi,
    pub feel_ui: &'a mut screens::feel::FeelUi,
    pub house: &'a mut screens::house_map::HouseMapUi,
    pub settings: &'a mut screens::settings::SettingsUi,
    pub charms_ui: &'a mut screens::body_charms::BodyCharmsUi,
    pub pl: &'a mut Play,
    pub save: &'a mut coven_meta::Save,
    pub store: &'a store::Store,
    pub clock: &'a screens::focus_run::Clock,
    pub levels: &'a [Level],
    pub playing: &'a mut Option<usize>,
    pub music: &'a mut [Option<audio::Sound>; TRACKS.len()],
}

/// The `end` line's fields; `gave_up` is empty for a won or lost board, else ` gave_up=restart` (#1327).
fn end_fields(pl: &Play, level: usize, gave_up: &str) -> String {
    let (won, left) = (pl.game.won(), pl.game.goal_left());
    format!("level={level} won={} moves_left={} par={} goals_left={left}{gave_up}", won as u8, if won { pl.spare } else { pl.game.moves_left }, coven_meta::par::par(level))
}

/// Retires the old board and deals its replacement. A live board discarded by Pause → Restart logs one end.
fn redeal(effect: Effect, from: Screen, pl: &mut Play, save: &mut coven_meta::Save, next: impl FnOnce(&coven_meta::Save) -> Play, log: impl FnOnce(&str, &str)) {
    if effect == Effect::NewPlay && from == Screen::Pause && pl.start.is_none() && !pl.ended {
        log("end", &end_fields(pl, pl.rec.level + 1, " gave_up=restart"));
    }
    return_charms(pl, &mut save.satchel, pl.game.won());
    save.run = None;
    *pl = next(save);
}

/// Routes this frame's events through `screen::route` and `flow`, then lands the effects of the screen change.
pub async fn apply_effects(f: Apply<'_>, mut evs: Vec<Event>) {
    let Apply { desktop, on_break, paid_seed, mode: mode_r, idx: idx_r, seed: seed_r, gift: gift_r, gift_restarts: restarts_r, nudge: nudge_r, garden_since: since_r, fresh: fresh_r, flow, from, recent, labels, stats, me, focus_pick, kitchen, garden, caves, barn, moth, jars, journal, journeys, charms, starlight, shelf, apps_ui, study, feel_ui, house, settings, charms_ui, pl, save, store, clock, levels, playing, music } = f;
    let (mut mode, mut idx, mut seed, mut gift, mut gift_restarts, mut nudge, mut garden_since, mut fresh) = (*mode_r, *idx_r, *seed_r, *gift_r, *restarts_r, *nudge_r, *since_r, *fresh_r);
    let card = screens::break_over::due(save, clock.now).or(save.reunion.due.then_some(Screen::Reunion)).or(screens::home::due(save, levels.len()));
    let locked = clock.play_locked(save);
    let resting = on_break && screen::shuts_on_break(mode);
    if evs.contains(&Event::OpenLevel) && (locked || resting) {
        // route keeps the screen; say why
        screens::why_not(if locked { "focus first, then we play on your break! ✨" } else { "rest first, then we play! ✨" });
    }
    // step calls route for each event until one routes, so only that one may sound
    let route = |ev| {
        let sound = event_sound(&ev);
        let (to, effects) = screen::route(mode, ev, desktop, locked, resting);
        let to = screens::garden::back_to(from, mode, to);
        if screen::moves(mode, to, card, &effects) {
            if !press_sounds(true, sound).contains(&"ui-tap") {
                TICK.set(false); // one click, never a double
            }
            sound.into_iter().for_each(sfx::play);
        }
        (to, effects)
    };
    // route is Fn, so the plot is picked here; "come and see" shows the first bloom
    if let Some(pot) = evs.iter().find_map(|e| if let Event::OpenPotBloom(p) = *e { Some(p) } else { None }) {
        garden.show(&save.garden, Some(pot));
    } else if evs.contains(&Event::OpenBloom) {
        garden.show(&save.garden, None);
    }
    // planting opens the Garden's seed tray on an empty plot (#656): Win's won seed first, else the seed the plate names (#1690)
    if evs.contains(&Event::OpenPot) {
        garden.plant_next(if mode == Screen::Win { paid_seed } else { save.plant_seed() });
    }
    // the wish card's button: its Plant opens the tray with the wished seed first (#694, #656)
    if screens::marked_go() {
        let step = save.crop_step();
        let go = format!("{step:?}").split([' ', '(']).next().unwrap_or_default().to_lowercase(); // seed, plant, focus, harvest, feed
        log::log("wish_card", &format!("go={go}"));
    }
    if is_key_pressed(KeyCode::Back) && !(matches!(mode, Screen::FocusSetup | Screen::BreakOver) && screens::shelf_sheet::back(shelf, save)) && !(matches!(mode, Screen::MothCart | Screen::BarnPlace) && jars.back()) && !(mode == Screen::MothCart && (screens::starlight::back(starlight, jars) || moth.back(jars))) && !(mode == Screen::Settings && screens::settings::back(settings)) { // the shelf sheet's card, then the sheet, go first; the jars' slip, then the jars
        evs.extend(screen::system_back(mode)); // Android's back gesture or button; after the Play block, so a level ending this frame wins
    }
    flow.garden_busy = garden.busy();
    if flow.going.is_none() {
        flow.took_plate = screens::house_map::plate_tapped(house, save, &evs); // a tap that doesn't move the screen is forgotten next frame
    }
    if let Some((to, effects)) = flow.step(mode, exit_dt(flow, get_frame_time()), evs, card, route) {
        land_gift(&mut gift, &mut gift_restarts, mode, &effects); // any other new board is never the gift
        for e in effects {
            if e == Effect::NewLevel {
                idx = (idx + 1) % levels.len();
                // A single record can keep looping across the win. A larger stack advances on the next challenge.
                let stack = save.records.stack(records::LEVELS);
                if let Some(p) = playing.take_if(|p| stack.len() > 1 && stack.contains(p)) {
                    audio::stop_sound(track(music, p).await);
                }
            }
            seed = seed.wrapping_add(1);
            redeal(e, mode, pl, save, |s| dealt(&levels[idx], idx + 1, seed, s), log::log);
            store.write(save);
        }
        let named = |s: &Screen| matches!(s, Screen::Apps { .. } | Screen::FocusSetup); // the screens that show app names
        let is_apps = |s: &Screen| matches!(s, Screen::Apps { .. });
        if is_apps(&to) && !is_apps(&mode) {
            let now_ms = clock.now * 1000;
            *recent = coven_meta::wander::recent(&platform::foreground_log(now_ms.saturating_sub(86_400_000), now_ms)); // FocusSetup never reads `recent` (#989)
        }
        if named(&to) && (!named(&mode) || is_apps(&to) && !is_apps(&mode)) {
            for p in recent.iter().chain(save.apps.iter().map(|a| &a.pkg)) {
                labels.entry(p.clone()).or_insert_with(|| platform::app_label(p));
            }
        }
        if named(&mode) && !named(&to) {
            (*recent, *labels) = (Vec::new(), Default::default()); // a day of app history needn't outlive the screen
        }
        if matches!(to, Screen::Stats { .. }) && !matches!(mode, Screen::Stats { .. }) {
            *stats = log::summary(&log::read_all(&log::path()), log::now_ms(), save.created_ms, screens::focus_done::local_offset(clock.now));
        }
        if mode == Screen::Create && to != mode {
            // leaving Create drops an unsaved draft
            *me = save.bumbleina.clone().unwrap_or_default();
        }
        if screen::gift_ends(mode, to, pl.touched, from) {
            gift = false;
        }
        if mode == Screen::Play && to != mode {
            // however Play is left (HUD pause, back gesture, level end), the hint must not wait behind it or return on Resume
            pl.idle = 0.0;
            pl.hint = None;
        }
        left_focus_setup(mode, to, focus_pick, save);
        if mode == Screen::Journal && to != mode {
            screens::journal::leave(journal);
        }
        if is_apps(&mode) && !is_apps(&to) {
            screens::apps::leave(apps_ui);
        }
        if mode == Screen::Settings && to == Screen::Charms {
            charms.show_charms_tab(); // one editor: the journey screen's charms tab
        }
        if mode == Screen::Charms && to != mode {
            screens::charms::leave(charms, to, journeys);
        }
        if mode == Screen::BodyCharms && to != mode {
            charms_ui.stop_typing();
            if to != Screen::Charms {
                charms.show_journeys_tab(); // only Charms' own "add a charm" comes back to the tab it left (#1530)
            }
        }
        if let Some(wakes) = garden_arrival(save, mode, to, clock.now) {
            if !wakes.is_empty() {
                for w in wakes {
                    log::log("wake", &format!("{w:?}"));
                }
                store.write(save);
            }
            if from.last() != Some(&Screen::GardenPlace) {
                garden.open();
                log::log("nav", &format!("garden_reached_from={mode:?}"));
                garden_since = clock.now;
            }
        }
        if to == Screen::FocusSetup && mode == Screen::GardenPlace {
            log::log("nav", &format!("focus_from_garden_secs={}", clock.now.saturating_sub(garden_since)));
        }
        *from = screens::garden::opened_from(from, mode, to);
        if to != mode && (mode == Screen::Research || to == Screen::Research) {
            screens::coop_study::visit(study, save, to == Screen::Research);
        }
        jars.arrive(mode, to);
        starlight.arrive(mode, to);
        if to == Screen::BarnPlace && mode != to {
            barn.open(page_pin(), { let lv = save.progress.level().max(coven_meta::barn::Animal::Hen.arrives()); save.barn.first_ready(lv).or_else(|| save.barn.first_dark(lv)) }, save.barn.due(), screens::coop_study::take_asked(study));
        }
        if to == Screen::CavesPlace && mode != to {
            caves.open(page_pin());
        }
        if to == Screen::Feed && mode != to {
            log::log("feed_open", &format!("food_held={}", screens::feed::food_held(save)));
        }
        if to == Screen::KitchenPlace && mode != to {
            kitchen.open(save, page_pin());
        }
        if to != mode {
            screens::hush();
            if to == Screen::FocusDone && clock.ran_out {
                sfx::play("focus-complete"); // however it ran out, from any screen; End early stays quiet
                platform::buzz(save.sounds[2], platform::Buzz::Bell);
            }
            screen_sound(mode, to);
        }
        if to == Screen::BankEmpty && mode != Screen::BankEmpty {
            log::log("bank_empty", ""); // the trial's "one more turn" pressure (#906)
        }
        if to == Screen::Play && mode != Screen::Play {
            pl.wait_lift = true;
            if let Some(start) = pl.start.take() {
                log::log("start", &start);
            }
        }
        if to == Screen::LevelStart && mode != Screen::LevelStart {
            if finish_loop(save, mode) {
                store.write(save);
            }
            pl.arrived = get_time() as f32; // whatever closed onto it, a quick second tap must not Cast
        }
        if to == Screen::Play && mode == Screen::LevelStart {
            // the picked charms (already on their cells) are spent and fly in; a charm's first board
            // (tutorial on) was placed where one swap fires it best, and the guide points at that swap (#428)
            let teach = cast_charms(pl, &mut save.satchel, get_time() as f32).map(|(n, swap)| {
                pl.lesson = Some(n); // marked seen at the first swap, so a kill before it keeps the guide (#746)
                swap
            });
            start_intro(pl, save, idx as u32 + 1, teach);
            square_guide(pl, save, idx as u32 + 1);
            save.run = Some(cast_run(pl, &levels[idx], gift)); // the cast charms are spent: keep their board
            store.write(save);
        }
        nudge = screens::stop_nudge::shows(to, card, save.today.nudge_due()); // the one call site
        if nudge {
            save.today.mark_nudged();
            store.write(save);
        }
        screens::feel::on_move(feel_ui, mode, to, screens::feel::earned(save));
        if to != mode && (to == Screen::Main || (to == Screen::FocusDone && save.news().is_empty())) {
            let moment = if to == Screen::Main { coven_meta::wake::Moment::Main } else { coven_meta::wake::Moment::FocusDone };
            fresh = coven_meta::wake::take(save, moment, coven_meta::bonus::day(clock.now, screens::focus_done::local_offset(clock.now))).map(|w| (w, get_time()));
            if let Some((w, _)) = fresh {
                log::log("wake", &format!("{w:?}"));
                store.write(save);
            }
        }
        if to == Screen::Win && mode != Screen::Win && save.news().is_empty() {
            let day = coven_meta::bonus::day(clock.now, screens::focus_done::local_offset(clock.now));
            if let Some(w) = coven_meta::wake::take(save, coven_meta::wake::Moment::Win, day) {
                log::log("wake", &format!("{w:?}"));
                store.write(save);
            }
        }
        if to != mode && change_plate(house, save, mode, to, std::mem::take(&mut flow.took_plate)) {
            store.write(save);
        }
        if visits_place(to) {
            save.wins_since_place = 0; // she visited a place (#904)
        }
        if wake_ward_from_settings(save, to) {
            store.write(save);
        }
        mode = to;
    }

    (*mode_r, *idx_r, *seed_r, *gift_r, *restarts_r, *nudge_r, *since_r, *fresh_r) = (mode, idx, seed, gift, gift_restarts, nudge, garden_since, fresh);
}

/// Leaving `mode` for `to` (#1633): the step its big plate held counts as a chore when taken, and leaving a plate twice a day
/// rests its kind; entering a place's door meets it (the journeys are met on the Charms page). True when the save changed.
fn change_plate(house: &mut screens::house_map::HouseMapUi, save: &mut coven_meta::Save, mode: Screen, to: Screen, took: bool) -> bool {
    let mut changed = false;
    if let Some(step) = screens::house_map::release(house).filter(|&s| s != coven_meta::next::Step::Play) {
        if took {
            save.chore_taken(step);
        } else if matches!(mode, Screen::Win | Screen::FocusDone | Screen::BreakOver) && !(mode == Screen::FocusDone && to == Screen::BreakOver) {
            // FocusDone only reaches BreakOver when the break ends, and the break had no plate to take
            save.today.skip(step.kind());
        }
        changed = true;
        if mode == Screen::Main && to == Screen::Isle && step.hub() == Some(coven_meta::next::Hub::Isle) {
            screens::house_map::show(house, step); // the lantern leads to the step's room: the Isle holds it
        }
    }
    if let Some(w) = screens::house_map::door(to) {
        coven_meta::wake::meet(save, w);
        changed = true;
    }
    changed
}

/// A real Garden transition can reach the potting screen before its first Main reveal.
fn garden_arrival(save: &mut coven_meta::Save, from: Screen, to: Screen, now: u64) -> Option<&[coven_meta::wake::Wake]> {
    (from != to && to == Screen::GardenPlace).then(|| {
        let day = coven_meta::bonus::day(now, screens::focus_done::local_offset(now));
        coven_meta::wake::enter_garden(save, day)
    })
}

/// Leaving the first-run loop page for the board spends its one-time flag; true when it did.
fn finish_loop(save: &mut coven_meta::Save, from: Screen) -> bool {
    let done = from == Screen::Onboard(screen::Beat::Loop) && save.loop_pending;
    if done {
        save.loop_pending = false;
    }
    done
}

#[cfg(test)]
mod loop_tests {
    use super::*;

    #[test]
    fn leaving_a_plate_counts_the_step_it_showed() {
        use coven_meta::{garden::{self, Species}, next::Step, wake::Wake};
        use screens::house_map::{show, HouseMapUi};
        let mut h = HouseMapUi::default();
        // a Win holding Plant: the plate shows "next challenge" (Plant is Win's own locket), so leaving skips nothing
        let mut s = coven_meta::Save::new();
        s.garden.mana[garden::GREEN as usize] = garden::POUR * 4;
        s.garden.seeds = vec![Species::Kale];
        s.garden.pots = vec![None];
        s.want = Some(Species::Kale);
        s.wins_since_place = 3;
        s.bank.moves = 99;
        assert_eq!(s.win_step(), Step::Plant);
        for _ in 0..2 {
            assert_eq!(screens::win::plate_step(&mut h, &s, 10, 0), Step::Play);
            change_plate(&mut h, &mut s, Screen::Win, Screen::LevelStart, false);
        }
        assert!(!s.today.skipped(Step::Plant.kind()), "a step she never saw is no skip");
        // the plate held Cook: leaving for the next board twice rests it; taking it is a chore
        for _ in 0..2 {
            show(&mut h, Step::Cook);
            change_plate(&mut h, &mut s, Screen::Win, Screen::LevelStart, false);
        }
        assert!(s.today.skipped(Step::Cook.kind()));
        show(&mut h, Step::Kitchen);
        let took = screens::house_map::plate_tapped(&h, &s, &[screen::Event::OpenKitchen]);
        change_plate(&mut h, &mut s, Screen::Win, Screen::KitchenPlace, took);
        assert_eq!(s.chores_in_row, 1);
        assert!(!s.today.skipped(Step::Kitchen.kind()));
        // FocusDone showing a woken place in the held Barn's stead holds Play: off to the break counts nothing
        for _ in 0..2 {
            show(&mut h, Step::Barn);
            show(&mut h, Step::Play);
            change_plate(&mut h, &mut s, Screen::FocusDone, Screen::BreakOver, false);
        }
        assert!(!s.today.skipped(Step::Barn.kind()));
        // the break ending lands on BreakOver: the plate held at arrival (under the seal) is no skip
        for _ in 0..2 {
            show(&mut h, Step::Barn);
            change_plate(&mut h, &mut s, Screen::FocusDone, Screen::BreakOver, false);
        }
        assert!(!s.today.skipped(Step::Barn.kind()));
        // leaving a live FocusDone plate some other way (home) still counts
        for _ in 0..2 {
            show(&mut h, Step::Barn);
            change_plate(&mut h, &mut s, Screen::FocusDone, Screen::Main, false);
        }
        assert!(s.today.skipped(Step::Barn.kind()) && s.chores_in_row == 1);
        // the Isle holds nothing; its kitchen door meets the House
        s.met.clear();
        s.woke.push(Wake::House);
        assert!(change_plate(&mut h, &mut s, Screen::Isle, Screen::KitchenPlace, false));
        assert!(s.met.contains(&Wake::House));
    }

    #[test]
    fn the_lantern_route_and_a_due_card_still_count_the_tapped_plate() {
        use coven_meta::next::Step;
        use screens::house_map::{plate_tapped, show, HouseMapUi};
        use screen::Event;
        let mut h = HouseMapUi::default();
        let mut s = coven_meta::Save::new();
        // Main holds Cook and lights the Isle: the lantern counts nothing, the Isle holds Cook, its kitchen door counts one
        show(&mut h, Step::Cook);
        let took = plate_tapped(&h, &s, &[Event::OpenIsle]);
        change_plate(&mut h, &mut s, Screen::Main, Screen::Isle, took);
        assert_eq!(s.chores_in_row, 0);
        let took = plate_tapped(&h, &s, &[Event::OpenKitchen]);
        change_plate(&mut h, &mut s, Screen::Isle, Screen::KitchenPlace, took);
        assert_eq!(s.chores_in_row, 1);
        // Win's harvest tapped as the break runs out lands on BreakOver: a chore, no skip
        show(&mut h, Step::Harvest(0));
        let took = plate_tapped(&h, &s, &[Event::OpenPotBloom(0)]);
        change_plate(&mut h, &mut s, Screen::Win, Screen::BreakOver, took);
        assert_eq!(s.chores_in_row, 2);
        assert!(!s.today.skipped(Step::Harvest(0).kind()));
    }

    #[test]
    fn leaving_the_loop_page_clears_loop_pending_once() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::fresh();
        save.loop_pending = true;
        assert!(!finish_loop(&mut save, Screen::Main));
        assert!(save.loop_pending);
        assert!(finish_loop(&mut save, Screen::Onboard(screen::Beat::Loop)));
        assert!(!save.loop_pending);
        assert!(!finish_loop(&mut save, Screen::Onboard(screen::Beat::Loop)));
    }
}

#[cfg(test)]
mod garden_entry_tests {
    use super::*;
    use coven_meta::wake::{self, Moment, Wake};

    #[test]
    fn system_back_from_focus_setup_ends_the_mood_ask_and_sees_the_runes() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::fresh();
        let mut pick = screens::focus_setup::FocusPick { mood_asked: true, rune_said: true, ..Default::default() };
        let (to, _) = screen::route(Screen::FocusSetup, screen::system_back(Screen::FocusSetup).unwrap(), false, false, false);
        assert_ne!(to, Screen::FocusSetup);
        left_focus_setup(Screen::FocusSetup, to, &mut pick, &mut save);
        assert!(!pick.mood_asked);
        assert!(!coven_meta::tutorial::due(&save, "wake:runes"), "the rune line drawn counts as seen");
    }

    #[test]
    fn first_loss_garden_arrival_wakes_before_the_next_main_visit() {
        let _serial = crate::ui::local::serial();
        let mut save = coven_meta::Save::fresh();
        let from = Screen::OutOfMoves;
        let (to, _) = screen::next(from, screen::Event::Garden, false);
        let now = 5 * 86400;
        let day = coven_meta::bonus::day(now, screens::focus_done::local_offset(now));
        assert_eq!(garden_arrival(&mut save, from, to, now).unwrap(), [Wake::Moon, Wake::Garden]);
        let mut save = coven_meta::Save::from_json(&save.to_json()).unwrap();
        assert_eq!(save.moon_day, Some(day));
        assert!(garden_arrival(&mut save, Screen::FocusSetup, to, now).unwrap().is_empty());
        assert!(garden_arrival(&mut save, to, Screen::Main, now).is_none());
        save.garden.hay = 1;
        save.progress.wins = wake::WINS_PER_WAKE; // the House waits for 3 wins or a spell after the Garden (#1441)
        assert_eq!(wake::take(&mut save, Moment::Main, day), Some(Wake::House));
    }
}

/// The loop's state that `tick_clock` moves, borrowed from `main()` for one frame.
pub struct Tick<'a> {
    pub mode: Screen,
    pub keys: bool,
    pub test_run: bool,
    pub stay_awake: bool,
    pub noted_day: &'a mut u64,
    pub save: &'a mut coven_meta::Save,
    pub store: &'a store::Store,
    pub clock: &'a mut screens::focus_run::Clock,
}

/// Runs the clocks (today's play, the focus session, the away/return bookkeeping) and the bell; true when the session ran out and wants `EndEarly`.
pub fn tick_clock(t: Tick<'_>) -> bool {
    let Tick { mode, keys, test_run, stay_awake, noted_day, save, store, clock } = t;
    let played = save.today.tick(clock.now, screens::focus_done::local_offset(clock.now), mode == Screen::Play);
    if clock.tick(save, keys, mode == Screen::FocusRun) | screens::focus_done::settle(save, clock.now) | played {
        store.write(save);
    }
    clock.woke &= !stay_awake;
    if coven_meta::focus::backgrounded(clock.prev, clock.now) {
        note_day(save, clock.now, test_run, noted_day);
    }
    // coming back after days away: the return gift and Reunion, as at launch (#488); the card line below routes `reunion.due`
    if resume_return(save, clock.prev, clock.now) {
        store.write(save);
    }
    // last_open follows the clock about once a minute, so only a real absence counts as one (#504)
    if refresh_last_open(save, clock.now) {
        store.write(save);
    }
    clock.ran_out = screen::keep_ran_out(clock.ran_out, mode);
    platform::bell_tick(get_time());
    if std::mem::take(&mut clock.break_out) {
        sfx::play("focus-complete"); // until a break-over take exists (#903)
        platform::buzz(save.sounds[2], platform::Buzz::Bell);
    }
    clock.ran_out
}

/// The loop's state the face-down watch reads or writes, borrowed from `main()` for one frame.
pub struct Watch<'a> {
    pub mode: Screen,
    pub save: &'a coven_meta::Save,
    pub clock: &'a mut screens::focus_run::Clock,
    pub face_down: &'a mut platform::FaceDown,
    pub life: &'a mut log::Life,
    pub touch0: &'a mut Option<Vec2>,
    pub drifted: &'a mut bool,
    pub missed_logged: &'a mut bool,
}

/// However FocusSetup is left, system back too, the mood ask stays once a day (#1575).
fn left_focus_setup(mode: Screen, to: Screen, pick: &mut screens::focus_setup::FocusPick, save: &mut coven_meta::Save) {
    if mode == Screen::FocusSetup && to != mode {
        screens::focus_setup::leave(pick, save);
    }
}

/// The accelerometer runs on FocusSetup (#726), and the whole session, cast or not: face down, the break counts (#301, #1030). Returns whether she is on the break.
pub fn watch_face_down(w: Watch<'_>) -> bool {
    let Watch { mode, save, clock, face_down, life, touch0, drifted, missed_logged } = w;
    let on_break = save.focus.as_ref().is_some_and(|s| s.phase(clock.now) == coven_meta::focus::Phase::OnBreak);
    let in_session = save.focus.as_ref().is_some_and(|s| s.phase(clock.now) != coven_meta::focus::Phase::Done);
    let touching = screens::sweep::finger_down();
    let p = pointer();
    let began = touching && touch0.is_none(); // a tap counts as moving even if it drifts under 12 px (#1030)
    *drifted = touching && (*drifted || p.distance(*touch0.get_or_insert(p)) > 12.0 * Mock::new().m);
    *touch0 = touch0.filter(|_| touching);
    if in_session && mode != Screen::FocusSetup {
        clock.down = face_down.poll(true, *drifted || began, get_time());
        if on_break && !*missed_logged && face_down.missed(get_time()) {
            *missed_logged = true; // once per break
            let cast = save.focus.as_ref().and_then(|s| s.bonus.as_ref()).is_some_and(|b| !b.roll_due);
            log::log("face_down_missed", &format!("cast={}", u8::from(cast)));
        }
    } else if mode != Screen::FocusSetup {
        (clock.down, _) = (false, face_down.stop());
        *missed_logged = false;
    }
    for (ev, fields) in life.step(save.focus.as_ref(), clock.now, clock.down, coven_meta::focus::backgrounded(clock.prev, clock.now), touching, save.session_charms(clock.now, screens::focus_done::local_offset(clock.now)).len(), clock.awake) {
        log::log(ev, &fields);
    }
    if in_session && mode != Screen::FocusSetup {
        // the one answer to "is she on the phone?" (#1645): one line per transition
        let p = coven_meta::presence::presence(coven_meta::presence::Sig { screen: Some(clock.awake), game_front: clock.front(), face_down: clock.down });
        if let Some(line) = life.presence(p) {
            log::log("presence", &line);
        }
    }
    on_break
}

/// The loop's state the music reads or writes, borrowed from `main()` for one frame.
pub struct Music<'a> {
    pub mode: Screen,
    pub board: bool,
    pub test_run: bool,
    pub idx: usize,
    pub save: &'a coven_meta::Save,
    pub flow: &'a screen::Flow,
    pub levels: &'a [Level],
    pub playing: &'a mut Option<usize>,
    pub music: &'a mut [Option<audio::Sound>; TRACKS.len()],
    pub turns: &'a mut Turns,
    pub moth: &'a screens::moth::MothUi,
    pub records_ui: &'a screens::records::RecordsUi,
}

/// Picks the track this screen wants, swaps to it, warms the next one and drops the ones no longer needed.
pub async fn music(m: Music<'_>) {
    let Music { mode, board, test_run, idx, save, flow, levels, playing: playing_r, music, turns, moth, records_ui } = m;
    let mut playing = *playing_r;
    let music_on = save.sounds[0] && !test_run;
    let taste = moth.listening().filter(|_| mode == Screen::MothCart); // a record's 30 s taste at the moth tailor (#913)
    let want = music_on.then(|| match mode {
        Screen::Records => screens::records::platter(records_ui, &save.records), // the room plays the record on its platter (#852)
        _ => taste.unwrap_or_else(|| music_slot(mode == Screen::FocusRun, board, board && levels[idx].hard, playing, turns, &save.records)),
    });
    if want != playing {
        if let Some(p) = playing {
            audio::stop_sound(track(music, p).await);
        }
        if let Some(w) = want {
            audio::play_sound(track(music, w).await, audio::PlaySoundParams { looped: true, volume: if test_run { 0.0 } else if mode == Screen::FocusRun { 0.45 } else { 0.6 } });
        }
        let name = want.map_or(String::from("-"), |w| format!("{w} file={}", TRACKS[w].expect("active recording").0));
        log::log("music", &format!("slot={name} screen={mode:?}"));
        playing = want;
    } else if music_on && !flow.busy(mode) && (!board || mode == Screen::Win) && mode != Screen::FocusRun {
        if let Some(&next) = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, turns, &save.records).iter().find(|&&s| music[s].is_none()) {
            track(music, next).await;
        }
    }
    // keep only what plays or is next, so RSS stays near launch instead of climbing to every track decoded
    let keep = next_slots(mode, levels[(idx + (mode == Screen::Win) as usize) % levels.len()].hard, turns, &save.records);
    for (s, t) in music.iter_mut().enumerate() {
        if playing != Some(s) && !keep.contains(&s) {
            *t = None;
        }
    }
    *playing_r = playing;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_live_board_discarded_by_restart_logs_an_end() {
        let _serial = crate::ui::local::serial();
        use {Event::*, Screen::*};
        let level = crate::dev::level(1);
        for (from, event, started, ended, logs_end) in [
            (Pause, Restart, true, false, true), (Pause, Restart, false, false, false),
            (Pause, Restart, true, true, false), (OutOfMoves, TryAgain, true, true, false),
            (Pause, Back, true, false, false), (BankEmpty, Back, true, false, false),
        ] {
            let mut pl = crate::Play::new(&level, 1, 1);
            if started { pl.start = None; }
            pl.ended = ended;
            let mut save = coven_meta::Save::new();
            save.run = Some(pl.rec.clone());
            let mut lines = Vec::new();
            let (to, effects) = screen::route(from, event, false, false, false);
            for e in effects {
                redeal(e, from, &mut pl, &mut save, |_| crate::Play::new(&level, 1, 2),
                    |name, fields| lines.push(format!("{name} {fields}")));
            }
            if logs_end {
                assert_eq!(lines.len(), 1);
                assert!(lines[0].starts_with("end level=1 won=0 moves_left=") && lines[0].ends_with(" gave_up=restart"), "{}", lines[0]);
            } else {
                assert!(lines.is_empty(), "{from:?} {event:?}: {lines:?}");
            }
            if event == Back {
                assert_eq!((to, pl.rec.seed, save.run.is_some()), (Main, 1, true));
            } else {
                assert_eq!((to, pl.rec.seed, save.run.is_some()), (LevelStart, 2, false));
            }
        }
    }
}
