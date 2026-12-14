//! The board's HUD (#406, from main.rs): the level's spell with its goal sockets, pause, the bank, the
//! constellation border, the satchel and the praise word. The goals' counts live here too.
use super::*;

/// A satchel item in its slot; dimmed when none are left. Draw its `satchel_badge` after any ring round it.
pub(crate) fn satchel_item(jw: &Jewels, k: usize, at: Vec2, r: f32, uses: u32, now: f32) {
    jw.item(k, at, r, now);
    if uses == 0 {
        draw_circle(at.x, at.y, r, SHADOW.with_alpha(0.6));
    }
}

/// The uses left as a small star-border token on the slot's ring, 45 degrees down-right: a dark gap, a silver ring, a panel fill, a cream digit.
pub(crate) fn satchel_badge(k: usize, at: Vec2, r: f32, uses: u32, now: f32) {
    let bc = at + Vec2::from_angle(0.785) * r * 1.05 + vec2(0.0, (now * 2.0 + k as f32).sin() * 1.5 * r / 26.0); // badges bob 3px
    let t = 0.4 * r;
    draw_circle(bc.x, bc.y, t + 0.08 * r, OUTLINE);
    draw_circle(bc.x, bc.y, t, PANEL);
    jewel::silver_ring(bc, t, 0.09 * r);
    text(Style::Number.px(0.62 * r).tint(CREAM), &uses.to_string(), vec2(bc.x, bc.y + 0.02 * r), 0.5);
}

/// A tutorial card's title and rule as a long-press card (#619): what a blocker is and how it goes.
pub(crate) fn intro_card(id: &str) -> Option<String> {
    tutorial::INTROS.iter().find(|i| i.id == id).map(|i| {
        let mut r = i.rule.chars(); // the house voice is lowercase after the colon too
        format!("{}: {}{} ✨", i.title(), r.next().into_iter().flat_map(char::to_lowercase).collect::<String>(), r.as_str())
    })
}
/// What a goal's blocker is (its card), or that it is cleared.
pub(crate) fn blocker_goal_card(name: &str, done: bool) -> String {
    let id = match name {
        "clouds" => "element:cloud",
        "seeds" => "element:seeds",
        "ribbons" => "element:ribbon",
        "jars" => "element:jar",
        "stones" => "element:stone",
        "brambles" => "element:bramble",
        "towers" => "element:tower",
        _ => "element:frost",
    };
    let card = intro_card(id).unwrap_or_default();
    if done { format!("all {name} cleared ✨") } else { card }
}
/// The long-press card for the blocker on board cell `i`, if there is one.
pub(crate) fn blocker_card(pl: &Play, i: usize) -> Option<String> {
    let id = screens::intro::element_at(&pl.shown, &pl.frost, i)?;
    intro_card(id)
}

/// A HUD button's tap: dead (and silent) while a popup covers the board (#467).
pub(crate) fn hud_tap(live: bool, r: Rect) -> bool {
    live && tapped(r)
}

/// Returns true on the frame the pause button is tapped.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(pl: &mut Play, level_no: usize, bank: u32, u: f32, jw: &Jewels, b: &Board, satchel: &Satchel, live: bool) -> bool {
    let now = get_time() as f32;
    let m = 540.0 / 390.0 * u;
    let PlayLayout { hud, tray, .. } = Board::play(screen_width(), screen_height(), b.w, pl.game.h);
    let mk = |x: f32, y: f32| hud + vec2(x, y) * m;

    // the level's spell (#393), its rings as on LevelStart, lighting up as she gathers its runes
    let (sc, rad) = (mk(SPELL.0, SPELL.1), SPELL.2 * m);
    jw.glow(sc, 95.0 * m, fade(LAVENDER, 0.18));
    draw_circle(sc.x, sc.y, rad, fade(SLOT_SHADE, 0.85));
    draw_circle_lines(sc.x, sc.y, 61.6 * m, 1.0 * m, fade(SILVER, 0.45));
    let turn = now * TAU / 240.0;
    for i in 0..90 {
        let p = sc + Vec2::from_angle(i as f32 * TAU / 90.0 + turn) * 48.0 * m;
        draw_circle(p.x, p.y, 0.8 * m, fade(SILVER, 0.45));
    }
    draw_circle_lines(sc.x, sc.y, rad, 1.4 * m, fade(SILVER, 0.3));
    // every goal owns the arc from its socket clockwise to the next, lit from the socket as it fills
    let goals = goal_counts(pl);
    let n = goals.len();
    let span = TAU / n.max(1) as f32;
    let arc = |a0: f32, sweep: f32, w: f32, c: Color| draw_arc(sc.x, sc.y, 96, rad - w / 2.0, a0.to_degrees(), w, sweep.to_degrees(), c);
    let mut shown = Vec::with_capacity(n);
    for (k, &(g, left, total)) in goals.iter().enumerate() {
        let (col, f, left) = match g {
            GoalIcon::Gem(c) => {
                let f = (pl.shown_fill[k] / pl.totals[k].max(1.0)).min(1.0);
                (GEMS[c as usize], f, (pl.totals[k] - pl.shown_fill[k].round()).max(0.0) as u32)
            }
            _ => (LAVENDER, 1.0 - left.min(total) as f32 / total.max(1) as f32, left),
        };
        let a0 = socket_angle(k, n);
        if f > 0.0 {
            arc(a0, span * f, 5.0 * m, fade(col, 0.35));
            arc(a0, span * f, 2.6 * m, col);
            arc(a0, span * f, 0.9 * m, WHITE);
        }
        if f > 0.0 && f < 1.0 {
            let tip = sc + Vec2::from_angle(a0 + span * f) * rad;
            jw.glow(tip, 14.0 * m, fade(col, 0.8));
            jewel::sparkle(tip, 5.0 * m, now * 90.0, WHITE);
        }
        shown.push((col, f, left));
    }
    // sockets after every arc, so no arc paints over a socket's rim or icon
    for (k, &(g, ..)) in goals.iter().enumerate() {
        let (col, f, left) = shown[k];
        let p = socket_at(hud, m, k, n);
        let done = f >= 1.0;
        if done || pl.pulse.get(k).is_some_and(|&p| p > 0.0) {
            jw.glow(p, 30.0 * m, fade(col, 0.8));
        }
        draw_circle(p.x, p.y, 17.0 * m, OUTLINE);
        jewel::silver_ring(p, 17.0 * m, 1.8 * m);
        goal_icon(jw, g, p - vec2(0.0, 2.0 * m), 9.5 * m, now, 9000 + k as u32);
        // what is left, on a cream tag over the socket's lower edge; a tick once it is done
        if live {
            let card = match g {
                GoalIcon::Gem(c) => format!("{} gems: {} ✨", coven_meta::garden::name(c), if done { "all gathered".to_string() } else { format!("match {left} more") }),
                GoalIcon::Blocker(name) => blocker_goal_card(name, done),
            };
            control::hold(round_hit(p, 20.0 * m), &card); // a tap on a goal does nothing; a hold says what it asks
        }
        let tag = if done { "\u{2713}".to_string() } else { left.to_string() };
        let tw = measure(Style::Caption.px(12.0 * m), &tag).max(14.0 * m) + 10.0 * m;
        let tr = Rect::new(p.x - tw / 2.0, p.y + 9.0 * m, tw, 15.0 * m);
        rrect_fill(tr, 7.5 * m, |_| SILVER);
        text(Style::Caption.px(12.0 * m).tint(INK), &tag, vec2(p.x, tr.y + 11.5 * m), 0.5);
    }
    // the moves: the mana in the spell's orb, draining one cast at a time; it throbs rose when they run low
    let left = pl.game.moves_left;
    let low = if left <= 5 { 0.5 + 0.5 * (now * 6.0).sin() } else { 0.0 };
    if low > 0.0 {
        jw.glow(sc, 40.0 * m, fade(PINK, 0.6 * low));
    }
    screens::mana_orb(sc, 25.0 * m, left as f32 / pl.moves.max(1) as f32, now, low, 0.55 * m);
    text(Style::Body.px(26.0 * m).tint(CREAM_PALE), &left.to_string(), vec2(sc.x, sc.y + 6.0 * m), 0.5); // Body face: the moves count reads plainer than Display
    text(Style::Caption.px(9.5 * m).tint(SILVER), "moves", vec2(sc.x, sc.y + 18.0 * m), 0.5);

    // pause: the moon the board sleeps under (the Pause popup, #363)
    let pz = mk(40.0, 62.0);
    draw_circle(pz.x, pz.y, 24.0 * m, OUTLINE);
    jewel::silver_ring(pz, 24.0 * m, 1.8 * m);
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), pz, 24.0 * m, MOON_GLOW);
    let pause = hud_tap(live, round_hit(pz, 40.0 * u));
    text(Style::SectionLabel.px(14.0 * m).tint(SILVER), &format!("Level {level_no}"), vec2(pz.x, mk(0.0, 108.0).y), 0.5);
    // the bank: the little moves orb (its own sky glow is in the icon)
    let bz = mk(350.0, 62.0);
    icon::draw(Icon::Moves, bz, 34.0 * m, WHITE);
    text(Style::Number.px(18.0 * m).tint(SILVER), &bank.to_string(), vec2(bz.x, mk(0.0, 104.0).y), 0.5);
    text(Style::Small.px(11.0 * m).tint(LABEL), "in the bank", vec2(bz.x, mk(0.0, 119.0).y), 0.5);

    // a constellation border round the board; its moons are where new runes fall from, so only columns that drop runes get one
    let pad = 6.0 * u;
    let board = Rect::new(b.o.x - pad, b.o.y - pad, b.cs * b.w as f32 + 2.0 * pad, b.cs * pl.game.h as f32 + 2.0 * pad);
    let moons: Vec<(f32, f32)> = (0..b.w)
        .filter(|&x| (0..pl.game.h).any(|y| pl.shown[y * b.w + x] != Cell::Hole))
        .map(|x| (b.o.x + (x as f32 + 0.5) * b.cs, (1.0 - (now - pl.dropped[x]) / 0.35).max(0.0)))
        .collect();
    jw.frame(board, LAVENDER, now, b.cs, 4, &moons);
    // a hold on a blocker says what it is (#619); the press still swipes as before
    if let Some(i) = live.then(control::press_origin).flatten().and_then(|p| b.at(p, pl.game.h)) {
        if let Some(card) = blocker_card(pl, i) {
            let cell = Rect::new(b.center(i).x - b.cs / 2.0, b.center(i).y - b.cs / 2.0, b.cs, b.cs);
            control::hold(cell, &card);
        }
    }

    // the satchel: a velvet pouch, its flap folded back, the in-level items resting in stitched pockets
    let body = Rect::new(tray.x, tray.y + 6.0 * m, tray.w, tray.h);
    let (velvet, nap) = (VELVET, mix(VELVET, VELVET_NAP, 0.45));
    rrect_fill(body, 22.0 * m, |t| if t < 0.35 { nap } else { velvet });
    let stitch = rrect_points(grow(body, -5.0 * m), 17.0 * m);
    let mut on = true;
    for i in 0..stitch.len() {
        let (a, c) = (stitch[i], stitch[(i + 1) % stitch.len()]);
        let segs = (a.distance(c) / (3.5 * m)).ceil().max(1.0) as usize;
        for j in 0..segs {
            let (q0, q1) = (a.lerp(c, j as f32 / segs as f32), a.lerp(c, (j + 1) as f32 / segs as f32));
            if on {
                draw_line(q0.x, q0.y, q1.x, q1.y, 1.2 * m, fade(LAVENDER, 0.7));
            }
            on = !on;
        }
    }
    let fc = vec2(body.center().x, body.y);
    let flap = |t: f32| fc + vec2((t - 0.5) * 120.0 * m, -(1.0 - (2.0 * t - 1.0).powi(2)) * 16.0 * m);
    for i in 0..24 {
        let (p0, p1) = (flap(i as f32 / 24.0), flap((i + 1) as f32 / 24.0));
        draw_triangle(fc, p0, p1, VELVET_FOLD);
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.6 * m, fade(SILVER, 0.7));
    }
    let clasp = fc - vec2(0.0, 6.0 * m);
    jw.glow(clasp, 16.0 * m, fade(SILVER, 0.5));
    jewel::sparkle(clasp, 9.0 * m, 0.0, WHITE);
    for (s, &k) in IN_LEVEL.iter().enumerate() {
        let at = slot(tray, s);
        draw_circle(at.x, at.y, 25.0 * m, VELVET_HOLLOW);
        draw_circle_lines(at.x, at.y, 25.0 * m, 1.0 * m, fade(LAVENDER, 0.35));
        if satchel.unlocked[k] {
            satchel_item(jw, k, at, 19.0 * m, satchel.uses[k], now);
            if pl.armed == Some(k) {
                State::Selected.paint(Some(jw), Shape::Round(at, 22.0 * m), m); // armed: it waits for the board tap; the rose pick look
            }
            satchel_badge(k, at, 19.0 * m, satchel.uses[k], now);
            continue;
        }
        State::Locked { why: "", at_level: Some(UNLOCK_AT[k]) }.paint(Some(jw), Shape::Round(at, 25.0 * m), m); // the one Locked look, as on LevelStart
    }
    // praise waits for the chain to finish, then sits in the gap between the board and the satchel, or above the satchel's flap when there is no gap
    if let Some((word, life)) = pl.praise.as_mut().filter(|_| pl.queue.is_empty()) {
        if *life >= 1.0 {
            sfx::play(&format!("praise-{word}")); // first frame the word shows
        }
        let (top, bottom) = (board.bottom() + 4.0 * u, tray.y - 26.0 * u);
        // a board wider than 9:16 fills the height and leaves no gap, so the word sits above the satchel's flap
        let roomy = (bottom - top) * 0.75 >= 28.0 * u;
        let size = if roomy { (42.0 * u).min((bottom - top) * 0.75) } else { 28.0 * u };
        let at = vec2(screen_width() / 2.0, if roomy { (top + bottom) / 2.0 } else { tray.y - 16.0 * u - size * 0.3 });
        if matches!(*word, "magical" | "iconic") {
            jw.glow(board.center(), board.w.max(board.h), fade(PINK, 0.16 * *life)); // a soft glow over the settled board on the top two tiers (#662)
        }
        jw.glow(at, size, fade(PINK, 0.5 * *life));
        text(Style::Body.px(size).tint(fade(BLUSH, *life)), &format!("{word}!"), vec2(at.x, at.y + size * 0.3), 0.5);
        *life -= get_frame_time() * 0.8;
        if *life <= 0.0 {
            pl.praise = None;
        }
    }
    pause
}

/// Every goal of the level as (art, left, total): colours first, then blockers, counted on the board as shown.
pub(crate) fn goal_counts(pl: &Play) -> Vec<(GoalIcon, u32, u32)> {
    let colours = pl.game.goals.iter().zip(&pl.totals).map(|(&(c, left), &total)| (GoalIcon::Gem(c), left.min(total as u32), total as u32));
    let blockers = pl.deal.iter().map(|&(g, total)| {
        // towers and jars count objects, not hits and charges; brambles grow, so their left can pass the deal's
        let (left, total) = match g {
            "seeds" => (pl.game.seed_goal.saturating_sub(pl.seeds), total),
            "ribbons" => (tied(&pl.shown, 0), total),
            "jars" => (tied(&pl.shown, 1), pl.tied[1]),
            "stones" => (tied(&pl.shown, 2), total),
            "brambles" => (tied(&pl.shown, 3), total),
            "towers" => (tied(&pl.shown, 4), pl.tied[4]),
            "clouds" => (pl.shown.iter().map(|c| if let Cell::Cloud(n) = c { *n as u32 } else { 0 }).sum(), total),
            "frost" => (pl.frost.iter().map(|&f| f as u32).sum(), total),
            _ => (pl.game.blocker_left(g), total),
        };
        (GoalIcon::Blocker(g), left, total)
    });
    colours.chain(blockers).collect()
}
/// Every goal of the level as (art, label). `start` labels each with what is left (brambles "clear all");
/// otherwise with "done/total" since the deal (brambles grow, so what is left).
pub(crate) fn goal_items(pl: &Play, start: bool) -> Vec<(GoalIcon, String)> {
    goal_counts(pl)
        .into_iter()
        .map(|(g, left, total)| {
            let label = match g {
                GoalIcon::Blocker("brambles") if start => "clear all".to_string(),
                GoalIcon::Blocker("brambles") => format!("{left} left"),
                _ if start => left.to_string(),
                _ => format!("{}/{total}", total - left.min(total)),
            };
            (g, label)
        })
        .collect()
}

#[cfg(test)]
mod hold_card_tests {
    #[test]
    fn blocker_card_is_lowercase_after_the_colon() {
        assert_eq!(super::intro_card("element:cloud").unwrap(), "Gloom cloud: make a match right beside it and it puffs away. ✨");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::level_start::GOAL_SPAN;

    #[test]
    fn hud_taps_are_dead_and_silent_under_a_popup() {
        use super::{hud_tap, FAKE, TICK};
        use macroquad::prelude::{vec2, Rect};
        FAKE.set(Some(vec2(30.0, 165.0)));
        let moon = Rect::new(0.0, 140.0, 60.0, 60.0);
        assert!(!hud_tap(false, moon));
        assert!(!TICK.get(), "a dead button must not click");
        FAKE.set(None);
    }

    #[test]
    fn goal_row_lists_every_goal_line_of_every_level() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        for i in 1..=coven_meta::xp::KINGDOM_LEVELS as usize {
            let level = parse(&std::fs::read_to_string(format!("{dir}/{i:04}.txt")).unwrap()).unwrap();
            let pl = Play::new(&level, i, 1);
            let want: Vec<GoalIcon> = level.goals.iter().map(|g| GoalIcon::Gem(g.0)).chain(level.blocker_goals.iter().map(|g| GoalIcon::Blocker(g.0))).collect();
            for start in [true, false] {
                let got: Vec<GoalIcon> = goal_items(&pl, start).into_iter().map(|g| g.0).collect();
                assert_eq!(got, want, "level {i}");
            }
        }
    }

    #[test]
    fn start_labels_name_what_is_left() {
        let label = |i: usize, g: &str| {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
            let level = parse(&std::fs::read_to_string(format!("{dir}/{i:04}.txt")).unwrap()).unwrap();
            let pl = Play::new(&level, i, 1);
            goal_items(&pl, true).into_iter().find(|x| x.0 == GoalIcon::Blocker(g.to_string().leak())).unwrap().1
        };
        assert_eq!(label(17, "frost"), "9");
        assert_eq!(label(64, "brambles"), "clear all");
        assert_eq!(label(31, "seeds"), "2");
        // towers and jars count objects, as the HUD does: level 49's jars, level 100's towers
        assert_eq!(label(49, "jars"), "2");
        assert_eq!(label(100, "towers"), "3");
    }

    #[test]
    fn goal_rows_fit_level_100() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
        let level = parse(&std::fs::read_to_string(format!("{dir}/0100.txt")).unwrap()).unwrap();
        let n = goal_items(&Play::new(&level, 100, 1), true).len();
        assert_eq!(n, 6);
        // LevelStart: the last "×n" (from 6 past its centre, ~28 wide in Display 15) stays 16 inside the 390 phone,
        // and each gem (15 round, 12 left of centre) clears its neighbour's "×n"
        let step = fit_step(96.0, n, GOAL_SPAN);
        assert!(step * (n - 1) as f32 / 2.0 + 6.0 + 28.0 <= 195.0 - 16.0);
        assert!(step - 12.0 - 15.0 >= 6.0 + 28.0 - 4.0);
        assert_eq!(fit_step(96.0, 1, GOAL_SPAN), 96.0);
        // Pause/Lose/HUD lines: the review's 414 px Pause line comes down to the 300 px it may use; short lines keep their size
        assert_eq!(414.0 * shrink_to(414.0, 300.0), 300.0);
        assert_eq!(shrink_to(250.0, 300.0), 1.0);
    }
}
