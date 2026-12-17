//! "LevelStart" (#363, #406, from main.rs): the unlit spell, its goals, the charm garland and Cast.
use super::*;
use super::board::draw_piece;
use super::hud::{goal_items, satchel_badge};

/// Only items with a crystal in `CHARM_OF` may point at the bench, or the line promises what the Caves can't make.
pub(crate) fn used_up(k: usize) -> &'static str {
    if coven_meta::caves::CHARM_OF.contains(&k) { "all used up! the caves' charm bench makes more ✨" } else { "all used up! ✨" }
}

#[test]
pub(crate) fn used_up_names_the_bench_only_for_bench_made_items() {
    let _serial = crate::ui::local::serial();
    let star = NAMES.iter().position(|&n| n == "shooting star").unwrap();
    assert!(!used_up(star).contains("bench"));
    assert!(used_up(coven_meta::caves::CHARM_OF[0]).contains("bench"));
}

/// The popup's title: once she is home the boards come round again, and say so (#1039).
pub(crate) fn title(level: usize, replay: bool) -> String {
    if replay { format!("replay · Challenge {level}") } else { format!("Challenge {level}") }
}

#[test]
pub(crate) fn a_replayed_level_says_so() {
    let _serial = crate::ui::local::serial();
    let mut p = coven_meta::xp::Progress { reached: 100, ..Default::default() };
    assert_eq!(title(p.start(100) + 1, p.home(100)), "replay · Challenge 1");
    p.reached = 99;
    assert_eq!(title(p.start(100) + 1, p.home(100)), "Challenge 100");
}

/// The orb's caption: with an empty bank the level's limit isn't what gates play (#981).
pub(crate) fn moves_caption(bank: u32) -> &'static str {
    if bank == 0 { "bank 0" } else { "swaps left" }
}

/// The bank the orb is told: the gift level is free, so it never reads as an empty bank (#1009).
pub(crate) fn bank_shown(gift: bool, bank: u32) -> u32 {
    if gift { 1 } else { bank }
}

#[test]
pub(crate) fn the_gift_level_never_captions_bank_0() {
    let _serial = crate::ui::local::serial();
    assert_eq!(moves_caption(bank_shown(true, 0)), "swaps left");
    assert_eq!(moves_caption(bank_shown(false, 0)), "bank 0");
}

#[test]
pub(crate) fn an_empty_bank_captions_the_orb_bank_0() {
    let _serial = crate::ui::local::serial();
    assert_eq!((moves_caption(0), moves_caption(5)), ("bank 0", "swaps left"));
}

/// What the empty orb writes: the count and caption, unless the gold glass over it writes them (par, #1007), so they aren't drawn twice (#1613).
pub(crate) fn orb_words(par: Option<f32>, moves: u32, bank: u32) -> Option<(String, &'static str)> {
    par.is_none().then(|| (moves.to_string(), moves_caption(bank)))
}

#[test]
pub(crate) fn the_gold_orb_is_not_written_twice() {
    let _serial = crate::ui::local::serial();
    assert_eq!(orb_words(Some(0.5), 20, 5), None);
    assert_eq!(orb_words(None, 20, 5), Some(("20".into(), "swaps left")));
}

#[test]
pub(crate) fn the_orb_count_and_caption_do_not_collide() {
    let _serial = crate::ui::local::serial();
    use crate::ui::text::extent_offscreen;
    let rad = 96.0; // mock px; the unlit orb's number (0.33 rad at 0.08 below the centre) over its caption (0.115 rad at 0.25)
    let ((_, down), (up, _)) = (extent_offscreen(Style::BigNumber, 0.33 * rad), extent_offscreen(Style::Caption, 0.115 * rad));
    let overlap = (0.08 * rad + down) - (0.25 * rad - up);
    assert!(overlap <= 1.0, "the count's box runs {overlap} px into the caption's");
}

/// "LevelStart" (#363): no card, just the spell you are about to cast, unlit, its orb holding the level's moves,
/// what it needs, the satchel's charms hung from a garland, and the Cast plate.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(pl: &mut Play, level: usize, replay: bool, hard: bool, jw: &Jewels, satchel: &Satchel, bank: u32, garden: bool, b: &Board) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    // the popup's parts arrive in turn (#358): the frame, title, spell, each goal, the garland, the button
    let items = goal_items(pl, true);
    let bonus = (garden && screens::par_frac(level, pl.game.moves_left).is_some()) as usize; // the par bonus slot after the goals (#1007); its seed waits in the garden till it wakes (#1136)
    let g0 = 3 + items.len() + bonus;
    // each picked charm's piece glows on the dimmed board at the cell it will land on (#428)
    for &(i, _) in pl.charm_at.iter().flatten() {
        let (c, pulse) = (b.center(i), 0.5 + 0.5 * (now * 4.0).sin());
        // dimmer under the goal row and the garland, so a goal's "×n" stays readable
        let band = c.y + b.cs > k.p(0.0, 405.0).y && c.y - b.cs < k.p(0.0, 510.0).y;
        jw.glow(c, b.cs * (1.0 + 0.3 * pulse), fade(GLOW_SELECTED, (0.55 + 0.25 * pulse) * if band { 0.3 } else { 1.0 }));
        draw_piece(jw, pl.game.cells[i], c, b.cs * 0.34, fall(b, c, pl.game.cells.len()), now, pl.ids[i], Pose { scale: 1.0 + 0.07 * pulse, halo: 1.4, ..Default::default() });
    }
    let open: Vec<usize> = (0..CHARMS.len()).filter(|&i| satchel.unlocked[CHARMS[i]]).collect();
    let cut = if open.is_empty() { 90.0 } else { 0.0 }; // no garland: the card closes up under the goals
    popup_frame(k.r(14.0, 84.0, 362.0, 590.0 - cut), m);
    stage::part(1, k.r(60.0, 96.0, 270.0, 86.0));
    let close_tap = RoundButton::close(k.p(350.0, 118.0)).draw(jw).tapped;
    text(Style::PopupTitle, &title(level, replay), k.p(195.0, 132.0), 0.5);
    if hard {
        // "hard" is a warning, not a reward: a silver chip with the violet gem (gold means earned, #596)
        let (w, c) = (measure(Style::Label.px(13.0 * m), "hard") + 34.0 * m, k.p(195.0, 160.0));
        let r = Rect::new(c.x - w / 2.0, c.y - 12.0 * m, w, 24.0 * m);
        rrect_fill(r, 12.0 * m, |_| SILVER);
        let ink = INK;
        let t = vec2(r.x + 15.0 * m, c.y);
        draw_triangle(t + vec2(0.0, -6.0 * m), t + vec2(-6.0 * m, 5.0 * m), t + vec2(6.0 * m, 5.0 * m), GEMS[5]);
        text(Style::Label.px(13.0 * m).tint(ink), "hard", vec2(r.x + 24.0 * m + (w - 34.0 * m) / 2.0, c.y + 1.0 * m), 0.5);
    }
    // the one rarer-seed line (#1514): a hard level's, or the par bonus's condition (par is the moves to finish with spare, #1007)
    let line = if bonus == 1 { Some(par_line(level, hard)) } else { hard.then(|| "a rarer seed ✨".to_string()) };
    if let Some(line) = line {
        text(Style::Small.px(11.0 * m).tint(LABEL), &line, k.p(195.0, 188.0), 0.5);
    }
    let c = k.p(195.0, 290.0);
    stage::part(2, Rect::new(c.x - 100.0 * m, c.y - 100.0 * m, 200.0 * m, 200.0 * m));
    // above par the full orb's mana is gold (#1007): the glass drawn over the empty one, its count in white
    let par = screens::par_frac(level, pl.game.moves_left);
    // the gold glass writes the count itself, so the empty orb doesn't write it a second time underneath (#1613)
    let orb = orb_words(par, pl.game.moves_left, bank);
    screens::spell(jw, c, 96.0 * m, 10, 0, screens::Spell::Unlit(orb.as_ref().map(|(n, w)| (n.as_str(), *w))), now, m);
    if par.is_some() {
        let u = 96.0 * m / 150.0;
        screens::mana_orb(c, 74.0 * u, 1.0, now, 0.0, par, None, u);
        text(Style::BigNumber.px(0.253 * 96.0 * m).tint(WHITE).drop(Drop::Mana(2.0)), &pl.game.moves_left.to_string(), vec2(c.x, c.y + 0.04 * 96.0 * m), 0.5);
        text(Style::Body.px(0.113 * 96.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), moves_caption(bank), vec2(c.x, c.y + 0.227 * 96.0 * m), 0.5);
    }
    // what the spell needs: each goal's art and "×n" (brambles say "clear all" under theirs)
    let (n, step) = ((items.len() + bonus) as f32, fit_step(96.0, items.len() + bonus, GOAL_SPAN));
    let size = if items.len() > 5 { 15.0 } else { 20.0 };
    for (i, (icon, label)) in items.iter().enumerate() {
        let x = k.p(195.0 + (i as f32 - (n - 1.0) / 2.0) * step, 0.0).x;
        let g = vec2(x - 12.0 * m, k.p(0.0, 420.0).y);
        let at = vec2(x, k.p(0.0, 428.0).y);
        stage::goal(3 + i, Rect::new(at.x - 30.0 * m, at.y - 28.0 * m, 60.0 * m, 50.0 * m));
        goal_icon(jw, *icon, g, 15.0 * m, now, 4400 + i as u32);
        let ring = stage::ring();
        if label.parse::<u32>().is_ok() {
            text(Style::Number.px(size * m).tint(SILVER), &format!("×{label}"), vec2(x + 6.0 * m, k.p(0.0, 428.0).y), 0.0);
        } else {
            text(Style::Small.px(11.0 * m).tint(SILVER), label, vec2(g.x, k.p(0.0, 448.0).y), 0.5);
        }
        if ring > 0.0 {
            // the pop's ring, 6 to 28 canvas px and fading: outside the goal's pop scale, last since the next goal resets it
            stage::plain();
            stage::draw_poly_lines(at.x, at.y - 10.8 * m, 40, (6.0 + 22.0 * ring) * 1.8 * m, 0.0, 1.5 * m, fade(WHITE, 1.0 - ring));
        }
    }
    if bonus == 1 {
        let at = vec2(k.p(195.0 + (items.len() as f32 - (n - 1.0) / 2.0) * step, 0.0).x, k.p(0.0, 422.0).y);
        stage::goal(3 + items.len(), Rect::new(at.x - 30.0 * m, at.y - 28.0 * m, 60.0 * m, 70.0 * m));
        screens::par_bonus(jw, at, now, m);
    }
    // the satchel's charms hang from a garland: tap one to take it in (it glows gold); it is spent when Cast starts
    // only unlocked charms hang here, 0.3 of the garland apart around its middle; with none the string isn't drawn and the card closes up (#1136)
    stage::part(g0, k.r(60.0, 440.0, 270.0, 110.0));
    if !open.is_empty() {
        let gp = screens::garland(k.p(70.0, 462.0), k.p(320.0, 462.0), 12.0 * m, 10, 5, m);
        let slot = gp(0.5).x - gp(0.2).x - 16.0 * m; // the hooks sit 0.3 of the garland apart; 16 mock px of that stays empty between captions
        // one caption size for the row: what its widest caption needs to fit its slot
        let px = open.iter().map(|&i| Charm::item(CHARMS[i], vec2(0.0, 0.0), 27.0 * m).label_w(slot).label_size()).fold(f32::MAX, f32::min);
        for (n, &i) in open.iter().enumerate() {
            let ch = CHARMS[i];
            let (hook, r, phase) = (gp(0.5 + (n as f32 - (open.len() as f32 - 1.0) / 2.0) * 0.3), 27.0 * m, i as f32 * 0.85);
            // a resumed board: charms only drop onto a fresh one
            let why = if pl.touched { Some("charms join at the very start! try one on your next challenge ✨") } else { (satchel.uses[ch] == 0).then(|| used_up(ch)) };
            // taken in: the rose pick look, the same ring and glow as every other pick (#404)
            let state = match why {
                Some(why) => State::Disabled { why },
                None if pl.charms[i] => State::Selected,
                None => State::Normal,
            };
            let charm = Charm::item(ch, hook, r).label_px(px).phase(phase).state(state);
            let c = charm.centre();
            pl.charm_slot[i] = c;
            let tap = charm.draw(jw);
            satchel_badge(ch, c, r, satchel.uses[ch], now);
            if tap.tapped {
                pl.charms[i] = !pl.charms[i];
            }
        }
    }
    let cast = k.r(36.0, 588.0 - cut, 318.0, 62.0);
    stage::part(g0 + 1, cast);
    // a card that just closed onto this leaves Cast asleep for a moment, fading up, so a double-tap can't skip it (#458)
    let lit = cast_lit(now, pl.arrived);
    let cast_tap = Plate::new(cast, "cast!", Gem::SKY).lit(lit).draw(jw).tapped;
    stage::plain();
    draw_coins(pl, satchel, jw, now);
    if close_tap {
        Some(Event::Back)
    } else if cast_tap {
        Some(Event::StartLevel)
    } else {
        None
    }
}

/// The three free-use coins of the ItemUnlock card that just closed, flying into the item's slot: its garland
/// charm, or its pocket in the board's satchel (#458).
pub(crate) fn draw_coins(pl: &mut Play, satchel: &Satchel, jw: &Jewels, now: f32) {
    let Some((t0, item)) = pl.coins else { return };
    let k = Mock::new();
    let to = match CHARMS.iter().position(|&c| c == item) {
        Some(n) => pl.charm_slot[n],
        None => {
            let shown = pockets(satchel);
            slot(Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).tray, shown.iter().position(|&c| c == item).unwrap_or(0), shown.len())
        }
    };
    for s in 0..coven_meta::satchel::FREE_USES as usize {
        let u = ((now - t0 - s as f32 * 0.08) / COIN_FLIGHT).clamp(0.0, 1.0);
        if u >= 1.0 {
            continue;
        }
        let from = screens::intro::coin(&k, s);
        let e = u * u * (3.0 - 2.0 * u);
        let at = from.lerp(to, e) - vec2(0.0, (e * std::f32::consts::PI).sin() * 40.0 * k.m);
        let r = screens::intro::COIN_R * k.m * (1.0 - 0.5 * e);
        jw.glow(at, 30.0 * k.m, fade(GLOW_GOLD, 0.35));
        draw_circle(at.x, at.y, r, TOKEN_GOLD);
        draw_circle_lines(at.x, at.y, r, 2.0 * k.m, WHITE);
        jewel::sparkle(at, 16.0 * k.m * (1.0 - 0.5 * e), 0.0, WHITE);
    }
    if now - t0 > COIN_FLIGHT + 0.3 {
        pl.coins = None;
    }
}
/// Seconds a coin takes from the card to its slot.
pub(crate) const COIN_FLIGHT: f32 = 0.6;
/// How wide LevelStart's goal row may spread, centre to centre, in mock px.
pub(crate) const GOAL_SPAN: f32 = 290.0;

/// The par bonus's line (#1514): the moves to finish with spare, for a rarer seed (an even rarer one on a hard level, which already pays one).
fn par_line(level: usize, hard: bool) -> String {
    format!("win with {} moves left for {} rarer seed ✨", coven_meta::par::par(level), if hard { "an even" } else { "a" })
}

#[cfg(test)]
mod par_line_tests {
    use super::*;

    #[test]
    fn the_par_line_fits_the_popups_title_band() {
        let _serial = crate::ui::local::serial();
        let widest = (1..=100).filter(|&l| coven_meta::par::par(l) > 0).map(|l| crate::ui::text::measure_offscreen(Style::Small, 11.0, &par_line(l, true)) as i32).max().unwrap();
        assert!(widest <= 300, "{widest}px"); // the card is 362 wide; the check is without the sparkle glyph
    }
}
