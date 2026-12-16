//! What one frame does, split out of `main()` (#1104): `draw_screen` draws the current screen and collects its events,
//! `apply_effects` routes them and lands the effects.

use super::*;

/// The loop's state that `draw_screen` reads or writes, borrowed from `main()` for one frame.
pub struct Draw<'a> {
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
    pub store: &'a store::Store,
    pub clock: &'a mut screens::focus_run::Clock,
    pub me: &'a mut coven_meta::copy::Bumbleina,
    pub bee: &'a mut chibi::Art,
    pub lines: &'a coven_meta::journal::Lines,
    pub jw: &'a Jewels,
    pub plants: &'a plants::Plants,
    pub crystals: &'a plants::Plants,
    pub mushrooms: &'a plants::Plants,
    pub from: &'a [Screen],
    pub stats: &'a log::Stats,
    pub fx_page: &'a mut bool,
    pub controls_page: Option<usize>,
    pub icon_page: bool,
    pub spell_page: bool,
    pub runes_page: bool,
    pub access: &'a mut screens::focus_setup::Access,
    pub exact: &'a mut screens::focus_setup::Access,
    pub bell: &'a mut screens::focus_setup::Access,
    pub recent: &'a [String],
    pub labels: &'a std::collections::HashMap<String, String>,
    pub focus_pick: &'a mut screens::focus_setup::FocusPick,
    pub face_down: &'a mut platform::FaceDown,
    pub gift_preview: &'a mut Option<screens::feed::parcel::Preview>,
    pub feed_pick: &'a mut screens::feed::FeedPick,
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
    let Draw { mode, u, keys, shown, switches, seed, test_seed, drifted, fresh, today, flow, levels, idx: idx_r, rate, save_err, save, store, clock, me, bee: bee_r, lines, jw, plants, crystals, mushrooms, from, stats, fx_page: fx_r, controls_page, icon_page, spell_page, runes_page, access, exact, bell, recent, labels, focus_pick, face_down, gift_preview, feed_pick, barn_home, herb, gift: gift_r, gift_restarts: restarts_r, nudge: nudge_r, paid: paid_r, pl } = f;
    let (mut idx, mut gift, mut gift_restarts, mut nudge, mut paid, mut fx_page, mut bee) = (*idx_r, *gift_r, *restarts_r, *nudge_r, *paid_r, *fx_r, *bee_r);
    let art = chibi::Art::worn(me); // the wardrobe's pick, else her title's (Create's draft included)
    // the wardrobe draws its own outfits, so a change there decodes her new sprites on the way out, not mid-door (#851)
    if art != bee && !matches!(mode, Screen::Wardrobe | Screen::MothCart) {
        chibi::preload(art);
        bee = art;
    }
    match mode {
        // the phone woke mid-break: the nightlight, whatever screen is under it (#301)
        _ if screens::break_over::resting(save, clock.now, clock.woke) => screens::break_over::rest(save, clock.now, bee),
        Screen::BodyCharms => evs.extend(screens::body_charms::draw(save, store, jw, from.last() == Some(&Screen::FocusSetup))),
        Screen::Stats { .. } => {
            evs.extend(screens::stats::draw(stats, save.today.played_min(), dev().stats.as_deref() == Some("dev"), jw));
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
                me.fill(lines.recall(today)).replace("{answer}", &short)
            });
            let ask = save.can_answer(today) && save.journal_declined != Some(today);
            let ev = screens::main_screen::draw(idx + 1, save.progress, save.progress.kingdom(levels.len()), save.bank.moves, store.paused(), &save.garden, &save.caves, screens::house_map::outside_ready(save), save.next_step(), ask, recall.as_deref(), save, [plants, mushrooms, crystals], &screens::wish(me, lines, save), &me.cleaned(), save.roll_due(), jw, bee, save.doing(), fresh.filter(|f| get_time() - f.1 < WAKE_SECS).map(|f| f.0));
            screens::stop_nudge::main_line(&save.today);
            screens::reunion::bunny(save.reunion.mess);
            evs.extend(screens::focus_run::on_main(save, clock.now).or(ev));
        }
        Screen::Settings => {
            let (on, mut teach, mut calm, mut facedown) = ((if save.deep { &save.allow } else { &save.apps }).iter().filter(|a| a.on).count(), save.tutorial, save.calm, save.facedown);
            evs.extend(screens::settings::draw(&mut save.sounds, &mut teach, &mut calm, &mut facedown, save.deep, &me.name, on, save.body_charms.garland.len(), access.check(get_time(), platform::has_usage_access), jw, bee));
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
        }
        Screen::FocusSetup => {
            let deep = save.deep;
            let granted = access.check(get_time(), platform::has_usage_access);
            let ask_exact = exact.check(get_time(), platform::exact_alarm_ask);
            let ev = screens::focus_setup::draw(focus_pick, save, clock.now, (granted, ask_exact), labels, jw, bee);
            if save.deep != deep {
                store.write(save); // the mode and its first allow-list survive a kill before Begin
            }
            // face-down focus (#620): starts the picked session like Begin; never pauses or stops one
            if face_down.poll(save.facedown, ev.is_some() || drifted, get_time()) {
                face_down.stop();
                let n = focus_pick.minutes;
                screens::focus_setup::begin(save, n, clock.now);
                platform::buzz(save.sounds[2], platform::Buzz::Fire);
                evs.push(Event::Begin);
            }
            evs.extend(ev);
            screens::poke::at_with(me, { let b = screens::focus_setup::BEE; Mock::new().r(b[0], b[1], b[2], b[3]) }, &coven_meta::copy::FOCUS_POKES); // focus lines, not the garden's (#338)
        }
        Screen::Apps { .. } => {
            let (ev, changed) = screens::apps::draw(save, recent, labels, jw);
            if changed {
                store.write(save);
            }
            evs.extend(ev)
        }
        Screen::FocusRun => {
            let bell_on = bell.check(get_time(), platform::notifications_allowed);
            evs.extend(screens::focus_run::draw(save, store, clock.now, bell_on, jw, bee))
        }
        Screen::FocusDone => {
            evs.extend(screens::focus_done::draw(save, store, clock.now, me, jw, bee, [plants, mushrooms, crystals], fresh.is_some()));
        }
        Screen::Feed => {
            let gift = gift_preview.as_mut().and_then(|p| p.frame(get_time() as f32, &Mock::new(), |_| {}));
            // Hold Feed's controls, including bowl drags, through the dismissal press.
            let shown = SHOWN.get();
            if gift.is_some() { SHOWN.set((shown.0, true)); }
            evs.extend(control::asleep(gift.is_some(), || screens::feed::draw(
                feed_pick, save, store, me, lines, jw, bee, [plants, mushrooms, crystals], gift,
            )));
            SHOWN.set(shown);
            if let (Some(preview), Some(frame)) = (&gift_preview, gift) { preview.draw(frame, jw, me); }
        }
        Screen::GardenPlace => evs.extend(screens::garden::draw(save, store, jw, bee, [plants, mushrooms, crystals])),
        Screen::BarnPlace => {
            evs.extend(screens::barn::draw(save, store, jw, barn_home));
        }
        Screen::CavesPlace => evs.extend(screens::caves::draw(save, store, jw, [plants, mushrooms, crystals])),
        Screen::Research => evs.extend(screens::coop_study::draw(save, store, jw)),
        Screen::House => evs.extend(screens::house_map::draw(screens::house_map::Which::House, save, jw, today(clock.now))),
        Screen::Map => evs.extend(screens::house_map::draw(screens::house_map::Which::Map, save, jw, today(clock.now))),
        Screen::MothCart => evs.extend(screens::moth::draw(me, save, store, jw, today(clock.now))),
        Screen::Wardrobe => evs.extend(screens::wardrobe::draw(me, save, store, jw)),
        Screen::Records => evs.extend(screens::records::draw(save, store, jw)),
        Screen::KitchenPlace => evs.extend(screens::kitchen::draw(save, store, jw, bee, [plants, mushrooms, crystals])),
        Screen::Herbarium => evs.extend(screens::herbarium::draw(herb, &save.garden, &save.barn, save.progress.level(), jw, [plants, mushrooms, crystals])),
        Screen::Journal => {
            let today = today(clock.now);
            evs.extend(screens::journal::draw(me, save, store, lines, today, jw))
        }
        Screen::Reunion => evs.extend(screens::reunion::draw(me, save, store, jw, bee)),
        Screen::Create => {
            evs.extend(screens::create::draw(me, save, store, jw, bee));
            screens::poke::at(me, Mock::new().r(103.0, 88.0, 184.0, 166.0));
        }
        Screen::Onboard(beat) => evs.extend(screens::onboard::draw(beat, me, save, store, jw, bee)),
        Screen::Home => evs.extend(screens::home::draw(save, store, jw, bee)),
        Screen::SaveUnreadable => evs.extend(screens::save_unreadable::draw(jw)),
        Screen::BreakOver => {
            let was = gift;
            evs.extend(screens::break_over::draw(save, store, clock.now, &mut gift, jw, bee));
            if gift && !was {
                gift_restarts = 0;
            }
            screens::poke::at(me, Mock::new().r(65.0, 95.0, 260.0, 200.0));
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
                step_play(pl, &b, h, u, &save.satchel, save.tutorial);
                let sparks = std::mem::take(&mut pl.spark_mana);
                for (m, spark) in save.garden.mana.iter_mut().zip(sparks) {
                    *m = m.saturating_add(spark); // the finale's sparks pay as they are thrown (#1247)
                }
                if sparks.iter().any(|&s| s > 0) {
                    store.write(save); // pay_end's write came before them, and a kill would lose them
                }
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
            if screens::hud::draw(pl, idx + 1, save.bank.moves, u, jw, &b, &save.satchel, live) {
                evs.push(Event::OpenPause);
            }
            // On the finishing move, give the last mark time to land before the end card covers the spell.
            if live && !screens::hud::finishing_goal(pl, get_time() as f32) {
                if let Some(first) = end_due(pl) {
                    if first {
                        let left = pl.game.goal_left();
                        log::log("end", &format!("level={} won={} moves_left={} par={} goals_left={left}", idx + 1, pl.game.won() as u8, if pl.game.won() { pl.spare } else { pl.game.moves_left }, coven_meta::par::par(idx + 1)));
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
                match screens::stop_nudge::draw(jw, bee) {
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
                Screen::Win => screens::win::draw(pl, &b, (save, levels.len()), paid, [plants, mushrooms, crystals], jw, bee),
                Screen::OutOfMoves => screens::lose::draw(pl, paid.1, jw, bee),
                Screen::BankEmpty => screens::bank_empty::draw(jw, bee, save),
                _ => None,
            });
            if mode == Screen::BankEmpty && !nudge {
                screens::poke::at(me, Mock::new().r(10.0, 169.0, 166.0, 167.0)); // her in screens::bank_empty
            }
        }
    }
    if save.sounds != switches {
        store.write(save);
    }
    stage::end(jw, flow.going.is_some());
    stage::layer(shown.alpha); // end reset it; the bubble fades with the popup it sits over
    evs.extend(screens::bubble()); // over the screen, in its pose and under its veil
    stage::layer(1.0); // unpose's veil must not fade with the popup, or the board flashes
    unpose(shown);
    (*idx_r, *gift_r, *restarts_r, *nudge_r, *paid_r, *fx_r, *bee_r) = (idx, gift, gift_restarts, nudge, paid, fx_page, bee);
    evs
}
