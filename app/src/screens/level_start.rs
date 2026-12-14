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
    let star = NAMES.iter().position(|&n| n == "shooting star").unwrap();
    assert!(!used_up(star).contains("bench"));
    assert!(used_up(coven_meta::caves::CHARM_OF[0]).contains("bench"));
}

/// "LevelStart" (#363): no card, just the spell you are about to cast, unlit, its orb holding the level's moves,
/// what it needs, the satchel's charms hung from a garland, and the Cast plate.
pub(crate) fn draw(pl: &mut Play, level: usize, hard: bool, jw: &Jewels, satchel: &Satchel, b: &Board) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    // the popup's parts arrive in turn (#358): the frame, title, spell, each goal, the garland, the button
    let items = goal_items(pl, true);
    let g0 = 3 + items.len();
    // each picked charm's piece glows on the dimmed board at the cell it will land on (#428)
    // #858 prototype: a kinder sky's gifts glow where she tucked them, like picked charms
    for i in screens::par_takes::GIFTS.with(|g| g.borrow().clone()) {
        let (c, pulse) = (b.center(i), 0.5 + 0.5 * (now * 3.0).sin());
        jw.glow(c, b.cs * (1.0 + 0.3 * pulse), fade(Color::new(1.0, 0.72, 0.6, 1.0), 0.55 + 0.25 * pulse));
        if screens::par_takes::kind_clouds() {
            // where a cloud was: a faint ghost of it drifting off, and a sparkle
            jw.cloud(c + vec2(b.cs * 0.25, -b.cs * (0.3 + 0.1 * pulse)), b.cs * 0.3, 1, now, 900 + i as u32);
            jewel::sparkle(c + vec2(-b.cs * 0.3, -b.cs * 0.3), b.cs * 0.18 * pulse, 0.0, WHITE);
        }
        draw_piece(jw, pl.game.cells[i], c, b.cs * 0.34, fall(b, c, pl.game.cells.len()), now, pl.ids[i], Pose { scale: 1.0 + 0.07 * pulse, halo: 1.4, ..Default::default() });
    }
    for &(i, _) in pl.charm_at.iter().flatten() {
        let (c, pulse) = (b.center(i), 0.5 + 0.5 * (now * 4.0).sin());
        // dimmer under the goal row and the garland, so a goal's "×n" stays readable
        let band = c.y + b.cs > k.p(0.0, 405.0).y && c.y - b.cs < k.p(0.0, 510.0).y;
        jw.glow(c, b.cs * (1.0 + 0.3 * pulse), fade(GLOW_SELECTED, (0.55 + 0.25 * pulse) * if band { 0.3 } else { 1.0 }));
        draw_piece(jw, pl.game.cells[i], c, b.cs * 0.34, fall(b, c, pl.game.cells.len()), now, pl.ids[i], Pose { scale: 1.0 + 0.07 * pulse, halo: 1.4, ..Default::default() });
    }
    popup_frame(k.r(14.0, 84.0, 362.0, 590.0), m);
    stage::part(1, k.r(60.0, 96.0, 270.0, 86.0));
    let close_tap = RoundButton::close(k.p(350.0, 118.0)).draw(jw).tapped;
    text(Style::PopupTitle, &format!("level {level}"), k.p(195.0, 132.0), 0.5);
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
    let c = k.p(195.0, 290.0);
    stage::part(2, Rect::new(c.x - 100.0 * m, c.y - 100.0 * m, 200.0 * m, 200.0 * m));
    screens::spell(jw, c, 96.0 * m, 10, 0, screens::Spell::Unlit(Some((&pl.game.moves_left.to_string(), "moves"))), now, m);
    // #858 prototype: par as a tide mark on the orb (a) or a chip under the title (b); the kinder sky's chip
    let par = screens::par_takes::par(level);
    match screens::par_takes::take() {
        Some('g') => {
            // the orb full of this level's mana, gold above par
            let r = 74.0 * 96.0 / 150.0 * m;
            screens::parts::ORB_PAR.with(|p| p.set(Some(par as f32 / pl.game.moves_left.max(1) as f32)));
            screens::mana_orb(c, r, 1.0, now, 0.0, 96.0 * m / 150.0);
            text(Style::BigNumber.px(0.253 * 96.0 * m).tint(WHITE).drop(Drop::Mana(2.0)), &pl.game.moves_left.to_string(), vec2(c.x, c.y + 0.04 * 96.0 * m), 0.5);
            text(Style::Body.px(0.113 * 96.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), "moves", vec2(c.x, c.y + 0.227 * 96.0 * m), 0.5);
        }
        Some('r') => screens::par_takes::ring(jw, c, 96.0 * 1.15 * m, 1.0, now, m),
        Some('a') => screens::par_takes::tide(jw, c, 74.0 * 96.0 / 150.0 * m, par as f32 / pl.game.moves_left.max(1) as f32, true, now, m),
        Some('b') => screens::par_takes::chip(jw, k.p(195.0, if hard { 188.0 } else { 162.0 }), par, now, m),
        _ => {}
    }
    // what the spell needs: each goal's art and "×n" (brambles say "clear all" under theirs)
    let extra = matches!(screens::par_takes::take(), Some('r' | 'g')) as usize; // #858 prototype: the bonus slot
    let (n, step) = ((items.len() + extra) as f32, fit_step(96.0, items.len() + extra, GOAL_SPAN));
    if extra == 1 {
        let x = k.p(195.0 + (items.len() as f32 - (n - 1.0) / 2.0) * step, 0.0).x;
        screens::par_takes::bonus(jw, vec2(x, k.p(0.0, 422.0).y), now, m);
    }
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
    // the satchel's charms hang from a garland: tap one to take it in (it glows gold); it is spent when Cast starts
    stage::part(g0, k.r(60.0, 440.0, 270.0, 110.0));
    let gp = screens::garland(k.p(70.0, 462.0), k.p(320.0, 462.0), 12.0 * m, 10, 5, m);
    for (i, &ch) in CHARMS.iter().enumerate() {
        let (hook, r, phase) = (gp(0.2 + 0.3 * i as f32), 27.0 * m, i as f32 * 0.85);
        if !satchel.unlocked[ch] {
            let why = format!("this charm is napping till level {} ✨", UNLOCK_AT[ch]);
            let charm = Charm::new(CharmKind::Slot, hook, r, "").phase(phase).state(State::Locked { why: &why, at_level: Some(UNLOCK_AT[ch]) });
            pl.charm_slot[i] = charm.centre();
            charm.draw(jw);
            continue;
        }
        // a resumed board: charms only drop onto a fresh one
        let why = if pl.touched { Some("charms join at the very start! try one on your next level ✨") } else { (satchel.uses[ch] == 0).then(|| used_up(ch)) };
        // taken in: the rose pick look, the same ring and glow as every other pick (#404)
        let state = match why {
            Some(why) => State::Disabled { why },
            None if pl.charms[i] => State::Selected,
            None => State::Normal,
        };
        let slot = gp(0.5).x - gp(0.2).x - 6.0 * m; // the hooks sit 0.3 of the garland apart
        let charm = Charm::item(ch, hook, r).label_w(slot).phase(phase).state(state);
        let c = charm.centre();
        pl.charm_slot[i] = c;
        let tap = charm.draw(jw);
        satchel_badge(ch, c, r, satchel.uses[ch], now);
        if tap.tapped {
            pl.charms[i] = !pl.charms[i];
        }
    }
    let cast = k.r(36.0, 588.0, 318.0, 62.0);
    stage::part(g0 + 1, cast);
    // a card that just closed onto this leaves Cast asleep for a moment, fading up, so a double-tap can't skip it (#458)
    let lit = cast_lit(now, pl.arrived);
    let cast_tap = Plate::new(cast, "cast!", Gem::SKY).lit(lit).draw(jw).tapped;
    stage::plain();
    draw_coins(pl, jw, now);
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
pub(crate) fn draw_coins(pl: &mut Play, jw: &Jewels, now: f32) {
    let Some((t0, item)) = pl.coins else { return };
    let k = Mock::new();
    let to = match CHARMS.iter().position(|&c| c == item) {
        Some(n) => pl.charm_slot[n],
        None => slot(Board::play(screen_width(), screen_height(), pl.game.w, pl.game.h).tray, IN_LEVEL.iter().position(|&c| c == item).unwrap_or(0)),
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
