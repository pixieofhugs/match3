//! The board itself (#406, from main.rs): its tiles, blockers, pieces in flight and their effects. The HUD round it is `hud.rs`.
use crate::ui::motion;
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_piece(jw: &Jewels, cell: Cell, p: Vec2, r: f32, fall: f32, now: f32, id: u32, pose: Pose) {
    match cell {
        Cell::Gem(g) => jw.draw(g, p, r, now, id, pose),
        Cell::Special(_, Power::Star) => jw.power(Power::Star, 0, p, r, now, id, pose),
        Cell::Special(g, k) => {
            jw.power(k, g, p, r, now, id, pose);
            jw.draw(g, p, r, now, id, pose);
        }
        Cell::Seed => jw.star_seed(p, r * 1.3, fall, now, id, pose.alpha),
        Cell::Ribbon(g) => {
            jw.draw(g, p, r, now, id, pose);
            jw.ribbon(p, r * 1.15, now, id);
        }
        _ => {}
    }
}

/// Refill gems start rows above the board (#1338): invisible with their centre on or above the top edge,
/// fully there once it reaches the top row's own centre, so nothing hangs over the HUD.
fn fall_visibility(centre_below_top: f32, cs: f32) -> Option<f32> {
    (centre_below_top > 0.0).then(|| (centre_below_top / (0.5 * cs)).min(1.0))
}

pub(crate) fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Sample one jewel on its way toward its neighbour. Reversing the endpoints gives
/// the other jewel the opposite side of the arc, in either swipe direction.
fn swipe_pose(from: Vec2, to: Vec2, u: f32, rejected: bool, calm: bool) -> (Vec2, Pose) {
    let axis = to - from;
    let mut pose = Pose::default();
    if calm {
        let travel = if rejected { 0.12 * jewel::loop_env(u) } else { ease(u) };
        return (from + axis * travel, pose);
    }

    let (at, stretch) = if rejected {
        // Meet rim to rim, compress on contact, then spring just past home and settle.
        let travel = keys(u, &[(0.0, 0.0), (0.33, 0.24), (0.43, 0.24), (0.77, -0.045), (1.0, 0.0)]);
        let strain = keys(u, &[(0.0, 0.0), (0.2, 0.07), (0.39, -0.18), (0.64, 0.09), (1.0, 0.0)]);
        (from + axis * travel, strain)
    } else {
        // An exchange takes only 120 ms. Give the runes room to pass at the midpoint.
        let travel = ease(u);
        let arc = 4.0 * travel * (1.0 - travel);
        let side = vec2(axis.y, -axis.x);
        (from + axis * travel + side * (0.32 * arc), 0.10 * arc)
    };
    let along = 1.0 + stretch;
    (pose.sx, pose.sy) = if axis.x != 0.0 { (along, along.recip()) } else { (along.recip(), along) };
    (at, pose)
}

/// The held rim touches the cell boundary, flattens against it, and springs home.
fn wall_pose(bump: BlockedSwipe, cs: f32, calm: bool) -> (Vec2, Pose) {
    let u = (bump.elapsed / BlockedSwipe::DURATION).clamp(0.0, 1.0);
    let mut pose = Pose { idle: false, ..Default::default() };
    let travel = keys(u, &[(0.0, 0.0), (0.31, 0.235), (0.42, 0.235), (0.76, -0.036), (1.0, 0.0)]);
    if calm {
        return (bump.axis * cs * travel.max(0.0) * 0.3, pose);
    }
    let squash = keys(u, &[(0.0, 1.0), (0.20, 1.07), (0.36, 0.82), (0.46, 0.85), (0.68, 1.06), (1.0, 1.0)]);
    (pose.sx, pose.sy) = if bump.axis.x != 0.0 { (squash, squash.recip()) } else { (squash.recip(), squash) };
    pose.lean = (bump.axis.x - bump.axis.y) * keys(u, &[(0.0, 0.0), (0.31, 13.0), (0.46, 10.0), (0.76, -3.0), (1.0, 0.0)]);
    (bump.axis * cs * travel, pose)
}

/// The leading rune tips first. Its neighbour answers a beat later, on the
/// other side of the same path that a real swap will take.
fn hint_lean(phase: f32, second: bool) -> f32 {
    let t = (phase - if second { 0.10 } else { 0.0 }) / 0.74;
    keys(t, &[(0.0, 0.0), (0.15, -0.15), (0.47, 1.0), (0.59, 1.0), (0.87, -0.06), (1.0, 0.0)])
}

pub(crate) fn draw_tiles(b: &Board, cells: &[Cell]) {
    for (i, c) in cells.iter().enumerate() {
        if *c != Cell::Hole {
            let p = b.center(i) - Vec2::splat(b.cs * 0.48);
            draw_rectangle(p.x, p.y, b.cs * 0.96, b.cs * 0.96, TILE);
        }
    }
}

pub(crate) fn draw(pl: &Play, b: &Board, jw: &Jewels) {
    let r = b.cs * 0.34;
    let now = get_time() as f32;
    let shake = if motion::reduced() { Vec2::ZERO } else { vec2((now * 91.0).sin(), (now * 73.0).cos()) * pl.shake };
    let b = &Board { o: b.o + shake, cs: b.cs, w: b.w };
    draw_tiles(b, &pl.shown);
    draw_blockers(pl, b, jw, now);
    let u = (pl.t / pl.queue.front().map_or(1.0, |p| p.secs())).min(1.0);
    if let Some(Phase::Fall(s, paths)) = pl.queue.front() {
        let ids = fall_ids(&pl.ids, s, pl.next_id);
        for (i, c) in s.after.iter().enumerate() {
            if drawn(*c) {
                let (offset, mut pose) = gravity::sample(paths.offsets[i], pl.t, paths.shuffle, motion::reduced());
                let at = b.center(i) + offset * b.cs;
                let Some(fade) = fall_visibility(at.y - b.o.y, b.cs) else { continue };
                pose.alpha *= fade;
                draw_piece(jw, *c, at, r, fall(b, at, s.after.len()), now, ids[i], pose);
            }
        }
        return;
    }
    // The hint clock starts when the idle threshold is crossed. Leave three
    // quiet seconds between gestures so the player can make the swap.
    let hint = pl.hint.map(|(a, z)| (a, z, (pl.idle - pl.hint_after).max(0.0) % 3.9));
    if let Some((a, z, phase)) = hint {
        let (from, to) = (b.center(a), b.center(z));
        if motion::reduced() {
            for p in [from, to] {
                draw_circle_lines(p.x, p.y, b.cs * 0.4, b.cs * 0.03, CHARGE_RING.with_alpha(0.53));
            }
        } else if phase < 0.84 {
            // A glint crosses the gap just as the second rune answers.
            let light = jewel::loop_env(phase / 0.84);
            let head = ease((phase / 0.67).min(1.0));
            crate::ui::light::line(from, to, b.cs * 0.038, CHARGE_RING.with_alpha(light * 0.7));
            crate::ui::light::line(from.lerp(to, (head - 0.18).max(0.0)), from.lerp(to, head), b.cs * 0.052, WHITE.with_alpha(light));
        }
    }
    // the finale's cut to its settled board crossfades: the cut-off pieces fade out as the settled ones fade in (#1513)
    let faded = pl.fin.as_ref().and_then(|f| f.faded.as_ref()).map(|(old, t0)| (old, ((now - t0) / crate::FINALE_FADE).min(1.0))).filter(|f| f.1 < 1.0);
    for (i, c) in pl.shown.iter().enumerate() {
        let fade_in = match faded {
            Some((old, k)) if old[i] != *c => {
                if drawn(old[i]) {
                    let p = b.center(i);
                    draw_piece(jw, old[i], p, r, fall(b, p, pl.shown.len()), now, pl.ids[i], Pose { alpha: 1.0 - k, ..Pose::default() });
                }
                k
            }
            _ => 1.0,
        };
        // a charm's pendant is still dropping onto this cell: its piece blooms out of it at 0.55 (#761)
        let blooming = pl.fx.iter().any(|&(fx, at, t0)| at == i && matches!(fx, effects::Fx::Charm { .. }) && (now - t0) / fx.secs() < 0.55);
        if !drawn(*c) || blooming {
            continue;
        }
        let mut p = b.center(i);
        let mut pose = Pose::default();
        match pl.queue.front() {
            Some(Phase::Swap(a, bb)) | Some(Phase::Bounce(a, bb)) if i == *a || i == *bb => {
                let other = if i == *a { *bb } else { *a };
                let rejected = matches!(pl.queue.front(), Some(Phase::Bounce(..)));
                (p, pose) = swipe_pose(p, b.center(other), u, rejected, motion::reduced());
            }
            Some(Phase::Pop(cleared, ..)) if cleared.contains(&i) => {
                // squat (wind-up), stretch up, flare white, pop
                pose = Pose {
                    sx: keys(u, &[(0.0, 1.0), (0.35, 1.2), (0.55, 0.84), (0.7, 1.04), (1.0, 1.04)]),
                    sy: keys(u, &[(0.0, 1.0), (0.35, 0.8), (0.55, 1.2), (0.7, 1.0), (1.0, 1.0)]),
                    dy: keys(u, &[(0.0, 0.0), (0.35, 0.0), (0.55, -0.22), (1.0, -0.28)]),
                    white: keys(u, &[(0.0, 0.0), (0.5, 0.0), (0.8, 0.9), (1.0, 1.0)]),
                    scale: keys(u, &[(0.0, 1.0), (0.82, 1.25), (1.0, 0.3)]),
                    alpha: keys(u, &[(0.0, 1.0), (0.85, 1.0), (1.0, 0.0)]),
                    halo: keys(u, &[(0.0, 1.0), (0.8, 2.0), (1.0, 2.4)]),
                    lean: 0.0,
                    idle: false,
                };
            }
            _ => {
                if let Some(bump) = pl.blocked_swipe.filter(|bump| bump.cell == i && pl.queue.is_empty()) {
                    let (offset, recoiling) = wall_pose(bump, b.cs, motion::reduced());
                    p += offset;
                    pose = recoiling;
                } else if pl.press.is_some_and(|(j, _)| j == i) && c.is_piece() {
                    // picked up: squat, hop, settle into a hover, then a little wiggle
                    let h = pl.held;
                    pose.dy = keys(h / 0.5, &[(0.0, 0.0), (0.15, 0.06), (0.45, -0.3), (0.7, -0.16), (1.0, -0.2)]);
                    pose.sx = keys(h / 0.5, &[(0.0, 1.0), (0.15, 1.16), (0.4, 0.88), (0.65, 1.05), (1.0, 1.0)]);
                    pose.sy = keys(h / 0.5, &[(0.0, 1.0), (0.15, 0.84), (0.4, 1.14), (0.65, 0.96), (1.0, 1.0)]);
                    pose.lean = keys(h / 0.9, &[(0.0, 0.0), (0.6, 0.0), (0.72, -6.0), (0.84, 5.0), (0.94, -2.0), (1.0, 0.0)]);
                    pose.halo = 1.5;
                } else if pl.land[i].age < 0.32 {
                    pose = pl.land[i].pose(motion::reduced());
                } else if pl.pulsing.contains(&pl.ids[i]) {
                    let k = 0.5 + 0.5 * (now * 4.0).sin();
                    (pose.scale, pose.halo) = (1.0 + 0.07 * k, 1.3 + 0.6 * k);
                    jw.glow(p, b.cs * (0.8 + 0.3 * k), fade(GLOW_SELECTED, 0.35 + 0.25 * k));
                }
            }
        }
        if let Some((a, z, phase)) = hint.filter(|&(a, z, phase)| (i == a || i == z) && phase < 0.84 && !motion::reduced()) {
            let axis = b.center(if i == a { z } else { a }) - p;
            let lean = hint_lean(phase, i == z);
            p += (axis * 0.17 + vec2(axis.y, -axis.x) * 0.045) * lean;
            let stretch = 1.0 + 0.085 * lean;
            let (sx, sy) = if axis.x != 0.0 { (stretch, stretch.recip()) } else { (stretch.recip(), stretch) };
            pose.sx *= sx;
            pose.sy *= sy;
            pose.lean += (axis.x / b.cs) * 9.0 * lean;
            pose.halo += 0.55 * lean.max(0.0);
        }
        pose.alpha *= fade_in;
        draw_piece(jw, *c, p, r, fall(b, p, pl.shown.len()), now, pl.ids[i], pose);
    }
    // power pieces going off
    if let Some(Phase::Pop(cleared, fired, ..)) = pl.queue.front() {
        let fade = 1.0 - u;
        let (bw, bh) = (b.cs * b.w as f32, b.cs * pl.game.h as f32);
        for &(i, k) in fired {
            let c0 = b.center(i);
            let col = pl.shown[i].color().map_or(WHITE, |c| GEMS[c as usize]);
            let mut wide = col;
            wide.a = 0.45 * fade;
            let core = WHITE.with_alpha(fade);
            let reach = (u * 2.5).min(1.0);
            match k {
                Power::Row | Power::Col => {
                    let (a, z) = if k == Power::Row {
                        (vec2(c0.x - (c0.x - b.o.x) * reach, c0.y), vec2(c0.x + (b.o.x + bw - c0.x) * reach, c0.y))
                    } else {
                        (vec2(c0.x, c0.y - (c0.y - b.o.y) * reach), vec2(c0.x, c0.y + (b.o.y + bh - c0.y) * reach))
                    };
                    draw_line(a.x, a.y, z.x, z.y, b.cs * 0.7, wide);
                    draw_line(a.x, a.y, z.x, z.y, b.cs * 0.16, core);
                    for e in [a, z] {
                        jewel::sparkle(e, b.cs * 0.45, now * 300.0, core);
                    }
                }
                Power::Bomb => {
                    jw.glow(c0, b.cs * 2.2 * reach, wide);
                    draw_circle_lines(c0.x, c0.y, b.cs * 1.7 * ease(u), b.cs * 0.12 * fade, core);
                }
                Power::Star => {
                    for &j in cleared {
                        let q = c0.lerp(b.center(j), reach);
                        draw_line(c0.x, c0.y, q.x, q.y, b.cs * 0.06, WHITE.with_alpha(0.7 * fade));
                    }
                    jw.glow(c0, b.cs * 3.0 * reach, BOLT_GLOW.with_alpha(0.6 * fade));
                }
            }
        }
    }
}

/// Frost under the pieces, and clouds, jars, stones, brambles and towers in their cells, as currently shown.
pub(crate) fn draw_blockers(pl: &Play, b: &Board, jw: &Jewels, now: f32) {
    for i in 0..pl.shown.len() {
        let (c, h, seed) = (b.center(i), b.cs * 0.5, i as u32 * 7 + 3);
        if pl.frost[i] > 0 {
            jw.frost(c, h, pl.frost[i], now, seed);
        }
        if let Cell::Cloud(n) = pl.shown[i] {
            jw.cloud(c, h, n, now, seed);
        }
        match pl.shown[i] {
            Cell::Stone => jw.stone(c, h, now, seed),
            Cell::Bramble => jw.bramble(c, h, now, seed),
            // a tower is drawn once, from its top-left cell, over its 2x2 block
            Cell::Tower(n, 0) => {
                let hit = pl.tower_hits.iter().find(|(at, _)| *at == i).map(|(_, hit)| *hit);
                jw.struck_tower(c + Vec2::splat(h), h, n, now, seed, hit);
            }
            _ => {}
        }
        if let Cell::Jar(ci, n) = pl.shown[i] {
            jw.jar(c, h, ci as usize, n, now, seed);
            // the charge, in a corner badge (6 bursts it)
            let at = c + vec2(0.68, 0.68) * h;
            draw_circle(at.x, at.y, 0.3 * h, SOCKET_DARK.with_alpha(0.9));
            draw_circle_lines(at.x, at.y, 0.3 * h, 0.05 * h, GEMS[ci as usize]);
            text(Style::Caption.px(0.48 * h).tint(WHITE), &n.to_string(), vec2(at.x, at.y + 0.17 * h), 0.5);
        }
    }
}

pub(crate) fn fx(pl: &Play, b: &Board, jw: &Jewels) {
    let now = get_time() as f32;
    for &(fx, i, t0) in &pl.fx {
        // a tower's effect sits on the middle of its 2x2 block, from its top-left cell
        let c = b.center(i) + if matches!(fx, effects::Fx::Tower { .. }) { Vec2::splat(b.cs * 0.5) } else { Vec2::ZERO };
        jw.effect(fx, c, b.cs * 0.5, (now - t0) / fx.secs(), i as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swipe_paths_preserve_the_exchange_and_rejection_in_each_direction() {
        let _serial = crate::ui::local::serial();
        let from = vec2(40.0, 64.0);
        for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let to = from + axis * 32.0;
            for calm in [false, true] {
                for rejected in [false, true] {
                    assert_eq!(swipe_pose(from, to, 0.0, rejected, calm).0, from);
                    let (end, pose) = swipe_pose(from, to, 1.0, rejected, calm);
                    assert_eq!(end, if rejected { from } else { to });
                    assert_eq!((pose.sx, pose.sy), (1.0, 1.0));
                }
            }
            for frame in 0..=24 {
                let u = frame as f32 / 24.0;
                let at = |from, to, rejected| swipe_pose(from, to, u, rejected, false).0;
                assert!(at(from, to, false).distance(at(to, from, false)) > 16.0);
                assert!((at(to, from, true) - at(from, to, true)).dot(axis) > 16.0);
                let (quiet, pose) = swipe_pose(from, to, u, true, true);
                assert!((quiet - from).length() < 4.0);
                assert_eq!((pose.sx, pose.sy), (1.0, 1.0));
            }
        }
    }

    #[test]
    fn no_refill_gem_shows_above_the_board_top() {
        let _serial = crate::ui::local::serial();
        let (w, cs) = (3, 64.0);
        let mut step = Step { after: vec![coven_core::Cell::Empty; 9], ..Default::default() };
        step.spawned = vec![0, 3, 6, 1];
        step.falls = vec![(2, 8)];
        // drop_seeds makes the topmost spawn a seed; it starts highest, so draw must skip it there
        step.after[0] = coven_core::Cell::Seed;
        let ps = gravity::paths(&step, w);
        for i in 0..9 {
            for frame in 0..=30 {
                let (off, _) = gravity::sample(ps.offsets[i], frame as f32 * 0.01, ps.shuffle, false);
                let y = ((i / w) as f32 + 0.5 + off.y) * cs;
                let a = fall_visibility(y, cs);
                assert_eq!(a.is_some(), y > 0.0, "cell {i} frame {frame}: drawn at y {y}");
                if frame == 30 {
                    assert_eq!(a, Some(1.0), "settled gems are opaque");
                }
            }
        }
        let (seed_start, _) = gravity::sample(ps.offsets[0], 0.0, ps.shuffle, false);
        assert_eq!(step.after[0], coven_core::Cell::Seed);
        assert_eq!(fall_visibility((0.5 + seed_start.y) * cs, cs), None, "the seed starts hidden, so draw skips it");
        assert_eq!(fall_visibility(0.0, cs), None);
        assert_eq!(fall_visibility(0.25 * cs, cs), Some(0.5));
    }
}
