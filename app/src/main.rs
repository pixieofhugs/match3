mod bumbleina;
mod jewel;
mod log;
mod screen;
use coven_core::{parse, win_rate, Cell, Game, Level, Power, Rng, Step, COLOR_NAMES};
use jewel::{keys, Dust, Jewels, Pose, GEMS, LIGHT as LIGHT_OF};
use macroquad::prelude::*;
use screen::{Effect, Event, Screen};
use std::collections::VecDeque;

const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
const NIGHT: Color = hex(0x1b1033);
const TILE: Color = hex(0x2c1d52);
const INK: Color = hex(0xfffdfa);
const PINK: Color = hex(0xec5f99);
const PRAISE: [&str; 5] = ["sweet", "lovely", "wonderful", "magical", "iconic"];

enum Phase {
    Swap(usize, usize),
    Bounce(usize, usize),
    /// cleared, power pieces going off, power pieces created
    Pop(Vec<usize>, Vec<(usize, Power)>, Vec<(usize, Cell)>),
    Fall(Step),
}
impl Phase {
    fn secs(&self) -> f32 {
        match self {
            Phase::Swap(..) => 0.12,
            Phase::Bounce(..) => 0.24,
            Phase::Pop(..) => 0.42, // wind-up, stretch, flare, pop
            Phase::Fall(_) => 0.22,
        }
    }
}

struct Play {
    game: Game,
    shown: Vec<Cell>,
    queue: VecDeque<Phase>,
    t: f32,
    press: Option<(usize, Vec2)>,
    praise: Option<(&'static str, f32)>,
    /// Per-cell jewel id, so a jewel keeps its own clocks as it falls.
    ids: Vec<u32>,
    next_id: u32,
    /// Seconds since each cell's jewel landed (for the landing squash).
    land: Vec<f32>,
    held: f32,
    dust: Vec<Dust>,
    /// Gauge per goal: motes arrived (shown fill eases toward it), total, pulse.
    filled: Vec<f32>,
    shown_fill: Vec<f32>,
    totals: Vec<f32>,
    pulse: Vec<f32>,
    /// Seconds the level-end screen has been showing.
    end_t: f32,
}
impl Play {
    fn new(level: &Level, level_no: usize, seed: u64) -> Play {
        log::log("start", &format!("level={level_no} seed={seed} moves={}", level.moves));
        let game = Game::new(level, seed);
        let n = game.cells.len();
        let g = game.goals.len();
        Play {
            shown: game.cells.clone(),
            totals: game.goals.iter().map(|x| x.1 as f32).collect(),
            game,
            queue: VecDeque::new(),
            t: 0.0,
            press: None,
            praise: None,
            ids: (0..n as u32).collect(),
            next_id: n as u32,
            land: vec![9.0; n],
            held: 0.0,
            dust: Vec::new(),
            filled: vec![0.0; g],
            shown_fill: vec![0.0; g],
            pulse: vec![0.0; g],
            end_t: 0.0,
        }
    }
}

/// Ids after a fall: fallers keep theirs, spawned jewels get fresh ones.
fn fall_ids(ids: &[u32], s: &Step, next: u32) -> Vec<u32> {
    let mut out = ids.to_vec();
    for &(from, to) in &s.falls {
        out[to] = ids[from];
    }
    for (k, &i) in s.spawned.iter().enumerate() {
        out[i] = next + k as u32;
    }
    out
}

/// The 540-unit-wide column everything is laid out in (centred on wide screens).
fn col_x(u: f32) -> f32 {
    screen_width() / 2.0 - 270.0 * u
}

/// Goal vials, stacked between the level and moves medallions.
fn gauge_rects(n: usize, u: f32) -> Vec<Rect> {
    let (x0, w, h, gap) = (col_x(u) + 140.0 * u, 260.0 * u, 26.0 * u, 12.0 * u);
    let top = 85.0 * u - (n as f32 * h + (n as f32 - 1.0) * gap) / 2.0;
    (0..n).map(|k| Rect::new(x0, top + k as f32 * (h + gap), w, h)).collect()
}
fn gauge_targets(pl: &Play, u: f32) -> Vec<Vec2> {
    gauge_rects(pl.totals.len(), u)
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let inner = r.w - r.h;
            vec2(r.x + r.h + inner * (pl.shown_fill[k] / pl.totals[k].max(1.0)).min(1.0), r.center().y)
        })
        .collect()
}

struct Board {
    o: Vec2,
    cs: f32,
    w: usize,
}
impl Board {
    fn fit(w: usize, h: usize, top: f32, bottom: f32) -> Board {
        let cs = (screen_width() * 0.94 / w as f32).min((screen_height() - top - bottom) / h as f32);
        let o = vec2((screen_width() - cs * w as f32) / 2.0, top + (screen_height() - top - bottom - cs * h as f32) / 2.0);
        Board { o, cs, w }
    }
    fn center(&self, i: usize) -> Vec2 {
        self.o + vec2((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5) * self.cs
    }
    fn at(&self, p: Vec2, h: usize) -> Option<usize> {
        let q = (p - self.o) / self.cs;
        (q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.w && (q.y as usize) < h).then(|| q.y as usize * self.w + q.x as usize)
    }
}

thread_local! {
    static FONT: std::cell::RefCell<Option<Font>> = const { std::cell::RefCell::new(None) };
}
fn text_c(s: &str, x: f32, y: f32, size: f32, col: Color) {
    FONT.with(|f| {
        let f = f.borrow();
        let d = measure_text(s, f.as_ref(), size as u16, 1.0);
        draw_text_ex(s, x - d.width / 2.0, y, TextParams { font: f.as_ref(), font_size: size as u16, color: col, ..Default::default() });
    });
}
/// Text with a soft dark shadow so it reads over glows.
fn text_s(s: &str, x: f32, y: f32, size: f32, col: Color) {
    text_c(s, x + size * 0.04, y + size * 0.06, size, Color::new(0.05, 0.0, 0.12, 0.6 * col.a));
    text_c(s, x, y, size, col);
}

fn draw_piece(jw: &Jewels, cell: Cell, p: Vec2, r: f32, now: f32, id: u32, pose: Pose) {
    match cell {
        Cell::Gem(g) => jw.draw(g, p, r, now, id, pose),
        Cell::Special(_, Power::Star) => jw.power(Power::Star, 0, p, r, now, id, pose),
        Cell::Special(g, k) => {
            jw.power(k, g, p, r, now, id, pose);
            jw.draw(g, p, r, now, id, pose);
        }
        _ => {}
    }
}

/// Left-to-right button row; returns true on the frame it's tapped.
struct Row {
    x: f32,
    y: f32,
    h: f32,
}
impl Row {
    fn btn(&mut self, w: f32, label: &str) -> bool {
        let r = Rect::new(self.x, self.y, w, self.h);
        self.x += w + self.h * 0.2;
        draw_rectangle(r.x, r.y, r.w, r.h, PINK);
        text_c(label, r.center().x, r.y + r.h * 0.68, r.h * 0.55, INK);
        is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into())
    }
    fn label(&mut self, w: f32, s: &str) {
        text_c(s, self.x + w / 2.0, self.y + self.h * 0.68, self.h * 0.55, INK);
        self.x += w + self.h * 0.2;
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

fn draw_tiles(b: &Board, cells: &[Cell]) {
    for (i, c) in cells.iter().enumerate() {
        if *c != Cell::Hole {
            let p = b.center(i) - Vec2::splat(b.cs * 0.48);
            draw_rectangle(p.x, p.y, b.cs * 0.96, b.cs * 0.96, TILE);
        }
    }
}

fn draw_play(pl: &Play, b: &Board, jw: &Jewels) {
    let r = b.cs * 0.34;
    let now = get_time() as f32;
    draw_tiles(b, &pl.shown);
    let u = (pl.t / pl.queue.front().map_or(1.0, |p| p.secs())).min(1.0);
    let t = ease(u);
    if let Some(Phase::Fall(s)) = pl.queue.front() {
        let ids = fall_ids(&pl.ids, s, pl.next_id);
        for (i, c) in s.after.iter().enumerate() {
            if c.is_piece() {
                let start = if let Some(&(from, _)) = s.falls.iter().find(|f| f.1 == i) {
                    b.center(from)
                } else if s.spawned.contains(&i) {
                    let n = s.spawned.iter().filter(|&&j| j % b.w == i % b.w).count();
                    b.center(i) - vec2(0.0, n as f32 * b.cs)
                } else {
                    b.center(i)
                };
                let moving = start != b.center(i);
                // falls accelerate (ease-in) and stretch while moving
                let pose = if moving { Pose { sx: 0.9, sy: 1.12, ..Default::default() } } else { Pose::default() };
                draw_piece(jw, *c, start.lerp(b.center(i), u * u), r, now, ids[i], pose);
            }
        }
        return;
    }
    for (i, c) in pl.shown.iter().enumerate() {
        if !c.is_piece() {
            continue;
        }
        let mut p = b.center(i);
        let mut pose = Pose::default();
        match pl.queue.front() {
            Some(Phase::Swap(a, bb)) | Some(Phase::Bounce(a, bb)) if i == *a || i == *bb => {
                let k = if matches!(pl.queue.front(), Some(Phase::Bounce(..))) { 0.5 - (t - 0.5).abs() } else { t };
                let other = if i == *a { *bb } else { *a };
                p = p.lerp(b.center(other), k);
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
                if pl.press.is_some_and(|(j, _)| j == i) {
                    // picked up: squat, hop, settle into a hover, then a little wiggle
                    let h = pl.held;
                    pose.dy = keys(h / 0.5, &[(0.0, 0.0), (0.15, 0.06), (0.45, -0.3), (0.7, -0.16), (1.0, -0.2)]);
                    pose.sx = keys(h / 0.5, &[(0.0, 1.0), (0.15, 1.16), (0.4, 0.88), (0.65, 1.05), (1.0, 1.0)]);
                    pose.sy = keys(h / 0.5, &[(0.0, 1.0), (0.15, 0.84), (0.4, 1.14), (0.65, 0.96), (1.0, 1.0)]);
                    pose.lean = keys(h / 0.9, &[(0.0, 0.0), (0.6, 0.0), (0.72, -6.0), (0.84, 5.0), (0.94, -2.0), (1.0, 0.0)]);
                    pose.halo = 1.5;
                } else if pl.land[i] < 0.32 {
                    let v = pl.land[i] / 0.32;
                    pose.sx = keys(v, &[(0.0, 1.2), (0.35, 0.92), (0.7, 1.03), (1.0, 1.0)]);
                    pose.sy = keys(v, &[(0.0, 0.78), (0.35, 1.1), (0.7, 0.98), (1.0, 1.0)]);
                }
            }
        }
        draw_piece(jw, *c, p, r, now, pl.ids[i], pose);
    }
    // power pieces going off
    if let Some(Phase::Pop(cleared, fired, _)) = pl.queue.front() {
        let fade = 1.0 - u;
        let (bw, bh) = (b.cs * b.w as f32, b.cs * pl.game.h as f32);
        for &(i, k) in fired {
            let c0 = b.center(i);
            let col = pl.shown[i].color().map_or(WHITE, |c| GEMS[c as usize]);
            let mut wide = col;
            wide.a = 0.45 * fade;
            let core = Color::new(1.0, 1.0, 1.0, fade);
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
                        draw_line(c0.x, c0.y, q.x, q.y, b.cs * 0.06, Color::new(1.0, 1.0, 1.0, 0.7 * fade));
                    }
                    jw.glow(c0, b.cs * 3.0 * reach, Color::new(1.0, 0.95, 1.0, 0.6 * fade));
                }
            }
        }
    }
}

fn step_play(pl: &mut Play, b: &Board, h: usize, u: f32) {
    let dt = get_frame_time();
    pl.land.iter_mut().for_each(|l| *l += dt);
    pl.pulse.iter_mut().for_each(|p| *p = (*p - dt * 3.0).max(0.0));
    pl.held = if pl.press.is_some() { pl.held + dt } else { 0.0 };
    let targets = gauge_targets(pl, u);
    for g in jewel::step_dust(&mut pl.dust, &targets, dt, u) {
        pl.filled[g] += 1.0 / 7.0; // 7 motes per jewel
        pl.pulse[g] = 1.0;
    }
    for k in 0..pl.filled.len() {
        pl.shown_fill[k] += (pl.filled[k] - pl.shown_fill[k]) * (dt * 10.0).min(1.0);
    }
    if let Some(phase) = pl.queue.front() {
        pl.t += dt;
        if pl.t >= phase.secs() {
            pl.t = 0.0;
            match pl.queue.pop_front().unwrap() {
                Phase::Swap(a, bb) => {
                    pl.shown.swap(a, bb);
                    pl.ids.swap(a, bb);
                }
                Phase::Pop(cleared, _, created) => {
                    for &i in &cleared {
                        if let Some(c) = pl.shown[i].color() {
                            // a goal colour's dust flies to its gauge (only as much as it still needs)
                            let goal = pl.game.goals.iter().position(|g| g.0 == c).filter(|&k| {
                                let owed = pl.filled[k] + pl.dust.iter().filter(|d| d.goal == Some(k)).count() as f32 / 7.0;
                                owed < pl.totals[k]
                            });
                            jewel::burst(b.center(i), b.cs * 0.34, GEMS[c as usize], goal, &mut pl.dust);
                        }
                        pl.shown[i] = Cell::Empty;
                    }
                    for (i, cell) in created {
                        pl.shown[i] = cell;
                        pl.land[i] = 0.0;
                    }
                }
                Phase::Fall(s) => {
                    pl.ids = fall_ids(&pl.ids, &s, pl.next_id);
                    pl.next_id += s.spawned.len() as u32;
                    s.falls.iter().map(|f| f.1).chain(s.spawned.iter().copied()).for_each(|i| pl.land[i] = 0.0);
                    pl.shown = s.after;
                }
                Phase::Bounce(..) => {}
            }
            if pl.queue.is_empty() {
                pl.shown = pl.game.cells.clone(); // picks up a re-deal
            }
        }
        return;
    }
    if pl.game.over() {
        return;
    }
    let m: Vec2 = mouse_position().into();
    if is_mouse_button_pressed(MouseButton::Left) {
        pl.press = b.at(m, h).map(|i| (i, m));
    }
    if !is_mouse_button_down(MouseButton::Left) {
        pl.press = None;
    }
    let Some((i, p0)) = pl.press else { return };
    let d = m - p0;
    if d.length() < b.cs * 0.3 {
        return;
    }
    pl.press = None;
    let (x, y, w) = (i % b.w, i / b.w, b.w);
    let j = match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
        (true, true, _) if x + 1 < w => i + 1,
        (true, false, _) if x > 0 => i - 1,
        (false, _, true) if y + 1 < h => i + w,
        (false, _, false) if y > 0 => i - w,
        _ => return,
    };
    match pl.game.swap(i, j) {
        Some(steps) => {
            log::log("swap", &format!("i={i} j={j} cascades={}", steps.len()));
            if steps.len() >= 2 {
                pl.praise = Some((PRAISE[(steps.len() - 2).min(4)], 1.0));
            }
            pl.queue.push_back(Phase::Swap(i, j));
            for s in steps {
                pl.queue.push_back(Phase::Pop(s.cleared.clone(), s.fired.clone(), s.created.clone()));
                pl.queue.push_back(Phase::Fall(s));
            }
        }
        None if pl.shown[i].is_piece() && pl.shown[j].is_piece() => pl.queue.push_back(Phase::Bounce(i, j)),
        None => {}
    }
}

const LAVENDER: Color = hex(0xc9b8ff);
use std::f32::consts::TAU;
const GOLD: Color = hex(0xffd85c);

fn draw_hud(pl: &mut Play, level_no: usize, u: f32, jw: &Jewels, b: &Board) {
    let now = get_time() as f32;
    let x0 = col_x(u);
    // the spellbook panel along the top
    let panel = Rect::new(x0 + 14.0 * u, 14.0 * u, 512.0 * u, 142.0 * u);
    draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::new(0.1, 0.05, 0.22, 0.85));
    jw.glow(panel.center(), panel.w * 0.45, Color::new(0.55, 0.35, 0.9, 0.18));
    jewel::silver_frame(panel, now, 1, 42.0 * u);

    // level: a pink moon-medallion
    let lv = vec2(x0 + 76.0 * u, 85.0 * u);
    jw.medallion(lv, 46.0 * u, PINK, now, 2, 0.0);
    text_s("level", lv.x, lv.y - 14.0 * u, 17.0 * u, Color::new(1.0, 0.8, 0.9, 0.9));
    text_s(&level_no.to_string(), lv.x, lv.y + 24.0 * u, 40.0 * u, INK);

    // moves: a gold sun-medallion that brightens and throbs when moves run low
    let mv = vec2(x0 + 464.0 * u, 85.0 * u);
    let left = pl.game.moves_left;
    let low = if left <= 5 { 0.5 + 0.5 * (now * 6.0).sin() } else { 0.0 };
    jw.medallion(mv, 46.0 * u * (1.0 + 0.05 * low), GOLD, now, 3, low);
    text_s("moves", mv.x, mv.y - 14.0 * u, 17.0 * u, Color::new(1.0, 0.95, 0.75, 0.9));
    text_s(&left.to_string(), mv.x, mv.y + 24.0 * u, 40.0 * u, INK);

    // goal vials: glass tubes that fill with stardust
    for (k, r) in gauge_rects(pl.totals.len(), u).iter().enumerate() {
        let c = pl.game.goals[k].0;
        let col = GEMS[c as usize];
        let h = r.h;
        let capsule = |x: f32, w: f32, inset: f32, cc: Color| {
            let rr = h / 2.0 - inset;
            if w <= 0.0 {
                return;
            }
            draw_circle(x + rr + inset, r.center().y, rr, cc);
            draw_rectangle(x + rr + inset, r.y + inset, (w - 2.0 * (rr + inset)).max(0.0), h - 2.0 * inset, cc);
            draw_circle(x + (w - rr - inset).max(rr + inset), r.center().y, rr, cc);
        };
        let glass = Color::new(0.07, 0.03, 0.15, 1.0);
        capsule(r.x, r.w, 0.0, glass);
        let f = (pl.shown_fill[k] / pl.totals[k].max(1.0)).min(1.0);
        let fw = h + (r.w - h) * f;
        if f > 0.0 {
            capsule(r.x, fw, 3.0 * u, col);
            let mut hi = LIGHT_OF[c as usize];
            hi.a = 0.6;
            draw_rectangle(r.x + h * 0.6, r.y + 5.0 * u, (fw - h * 1.2).max(0.0), 3.0 * u, hi);
            // little stars drifting in the liquid
            for s in 0..5 {
                let ph = (now * (0.07 + s as f32 * 0.013) + s as f32 * 0.37).fract();
                let x = r.x + h * 0.5 + ph * (fw - h);
                let y = r.center().y + (s as f32 * 1.7 + now * 1.3).sin() * h * 0.2;
                jewel::sparkle(vec2(x, y), 3.5 * u * (1.0 - (ph - 0.5).abs()), now * 60.0 + s as f32 * 30.0, Color::new(1.0, 1.0, 1.0, 0.8));
            }
        }
        if pl.pulse[k] > 0.0 {
            let mut g = col;
            g.a = 0.8 * pl.pulse[k];
            jw.glow(vec2(r.x + fw - h * 0.5, r.center().y), h * (1.0 + pl.pulse[k]), g);
        }
        // silver: quarter ticks with pearl studs, the bevelled rim, a pearl-and-curl finial
        for q in 1..4 {
            let x = r.x + h * 0.5 + (r.w - h) * q as f32 / 4.0;
            jewel::silver_line(vec2(x, r.y + 2.0 * u), vec2(x, r.bottom() - 2.0 * u), 1.4 * u);
            jewel::pearl(vec2(x, r.y), 2.6 * u);
        }
        let rr = h / 2.0;
        let rim: Vec<Vec2> = (0..=12)
            .map(|i| vec2(r.right() - rr, r.center().y) + Vec2::from_angle(-TAU / 4.0 + i as f32 * TAU / 24.0) * rr)
            .chain((0..=12).map(|i| vec2(r.x + rr, r.center().y) + Vec2::from_angle(TAU / 4.0 + i as f32 * TAU / 24.0) * rr))
            .collect();
        jewel::silver_path(&rim, 3.0 * u, true);
        jewel::curl(vec2(r.right() + 4.0 * u, r.y + 3.0 * u), h * 0.3, 1.0, 1.8 * u);
        jewel::curl(vec2(r.right() + 4.0 * u, r.bottom() - 3.0 * u), h * 0.3, -1.0, 1.8 * u);
        jewel::pearl(vec2(r.right() + 2.0 * u, r.center().y), 4.5 * u);
        let label = if f >= 1.0 { "full!".to_string() } else { format!("{} / {}", pl.shown_fill[k].round() as u32, pl.totals[k] as u32) };
        text_s(&label, r.x + r.w * 0.62, r.y + h * 0.74, h * 0.72, INK);
        // the goal's sigil in a pearl-ringed silver socket at the bar's start
        let sock = vec2(r.x - 2.0 * u, r.center().y);
        let sr = h * 0.82;
        draw_circle(sock.x, sock.y, sr, glass);
        jw.draw(c, sock, h * 0.55, now, 9000 + k as u32, Pose::default());
        jewel::silver_ring(sock, sr, 2.6 * u);
        for p in 0..8 {
            jewel::pearl(sock + Vec2::from_angle(p as f32 * TAU / 8.0) * sr, 2.4 * u);
        }
    }

    // a constellation border round the board
    let pad = 6.0 * u;
    let board = Rect::new(b.o.x - pad, b.o.y - pad, b.cs * b.w as f32 + 2.0 * pad, b.cs * pl.game.h as f32 + 2.0 * pad);
    jw.frame(board, LAVENDER, now, b.cs, 4);

    // the satchel: slots for magic items (not built yet, so they sit empty)
    let tray = Rect::new(x0 + 80.0 * u, screen_height() - 100.0 * u, 380.0 * u, 76.0 * u);
    draw_rectangle(tray.x, tray.y, tray.w, tray.h, Color::new(0.1, 0.05, 0.22, 0.85));
    jewel::silver_frame(tray, now, 5, 38.0 * u);
    text_s("satchel", tray.center().x, tray.y - 8.0 * u, 16.0 * u, Color::new(0.85, 0.8, 1.0, 0.85));
    for k in 0..4 {
        let at = vec2(tray.x + tray.w * (k as f32 + 0.5) / 4.0, tray.center().y);
        jw.medallion(at, 24.0 * u, LAVENDER, now, 10 + k, 0.0);
        text_c("+", at.x, at.y + 8.0 * u, 26.0 * u, Color::new(0.8, 0.75, 1.0, 0.35));
    }
    if let Some((word, life)) = &mut pl.praise {
        let w = screen_width();
        jw.glow(vec2(w / 2.0, screen_height() * 0.5 - 20.0 * u), 160.0 * u, Color::new(1.0, 0.5, 0.8, 0.35 * *life));
        text_s(word, w / 2.0, screen_height() * 0.5, 68.0 * u, Color::new(1.0, 0.88, 0.96, *life));
        *life -= get_frame_time() * 1.2;
        if *life <= 0.0 {
            pl.praise = None;
        }
    }
}

/// The level-end screen. Won: a burst of rainbow light, the wishing star in a pearl medallion,
/// a silver card that pops in with a bounce, and stardust falling. Lost: the same card, quieter.
fn draw_end(t: f32, won: bool, u: f32, jw: &Jewels, bee: &bumbleina::Rig) {
    let (w, h) = (screen_width(), screen_height());
    let now = get_time() as f32;
    let fade = (t / 0.35).min(1.0);
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.06, 0.02, 0.15, 0.78 * fade));
    let c = vec2(w / 2.0, h * 0.4);
    // pops in: wind up small, overshoot, settle
    let pop = keys(t / 0.6, &[(0.0, 0.0), (0.55, 1.12), (0.78, 0.96), (1.0, 1.0)]);
    if won {
        for i in 0..12 {
            let ang = now * 0.25 + i as f32 * TAU / 12.0;
            let mut col = GEMS[i % 6];
            col.a = 0.22 * fade;
            let len = 300.0 * u * pop;
            let tip = c + Vec2::from_angle(ang) * len;
            let side = Vec2::from_angle(ang + TAU / 4.0) * 26.0 * u * pop;
            draw_triangle(c, tip + side, tip - side, col);
        }
        jw.glow(c, 220.0 * u * pop, Color::new(1.0, 0.7, 0.9, 0.35 * fade));
    }
    // the card
    let card = Rect::new(w / 2.0 - 200.0 * u * pop, c.y + 40.0 * u, 400.0 * u * pop, 170.0 * u * pop);
    if pop > 0.05 {
        draw_rectangle(card.x, card.y, card.w, card.h, Color::new(0.11, 0.05, 0.24, 0.95));
        jw.glow(card.center(), card.w * 0.45, Color::new(0.6, 0.35, 0.9, 0.2));
        jewel::silver_frame(card, now, 7, 40.0 * u * pop);
    }
    let medal_c = if won { PINK } else { LAVENDER };
    jw.medallion(c, 70.0 * u * pop, medal_c, now, 8, if won { 0.6 } else { 0.0 });
    if won {
        jw.power(Power::Star, 0, c, 34.0 * u, now, 1, Pose { scale: pop, ..Default::default() });
    } else {
        // a sleepy moon: same crescent sigil as the rose piece, dimmed
        jw.draw(0, c, 40.0 * u, now, 3, Pose { scale: pop, alpha: 0.85, ..Default::default() });
    }
    // Bumbleina rises in beside the card and chatters for a moment
    let rise = keys(((t - 0.25) / 0.5).clamp(0.0, 1.0), &[(0.0, 1.0), (0.6, 0.12), (1.0, 0.0)]);
    bee.draw(vec2(w / 2.0 + 120.0 * u, h + 70.0 * u + rise * 420.0 * u), 470.0 * u, now, (0.5..1.7).contains(&t));
    let (title, hint) = if won { ("all done!", "tap for the next level") } else { ("out of moves", "tap to try again") };
    let ta = ((t - 0.3) / 0.3).clamp(0.0, 1.0);
    jw.glow(vec2(c.x, card.y + 72.0 * u), 150.0 * u, Color::new(1.0, 0.5, 0.8, 0.3 * ta));
    text_s(title, c.x, card.y + 88.0 * u, 54.0 * u, Color::new(1.0, 0.86, 0.95, ta));
    let ha = ((t - 0.8) / 0.4).clamp(0.0, 1.0) * (0.65 + 0.35 * (now * 3.0).sin());
    text_s(hint, c.x, card.y + 135.0 * u, 24.0 * u, Color::new(0.92, 0.9, 1.0, ha));
    if won {
        // stardust falling, each mote on its own speed and sway
        for i in 0..48u32 {
            let speed = 50.0 + jewel::hash(i, 1) * 90.0;
            let y = ((jewel::hash(i, 2) * h + (t * speed * u)) % (h + 40.0)) - 20.0;
            let x = jewel::hash(i, 3) * w + (now * (0.6 + jewel::hash(i, 4)) + i as f32).sin() * 18.0 * u;
            let mut col = GEMS[i as usize % 6];
            col.a = 0.6 * fade;
            jw.glow(vec2(x, y), 9.0 * u, col);
            jewel::sparkle(vec2(x, y), (3.0 + 4.0 * jewel::hash(i, 5)) * u, now * 90.0 + i as f32 * 20.0, Color::new(1.0, 1.0, 1.0, 0.9 * fade));
        }
    }
}

fn resize(l: &mut Level, w: usize, h: usize) {
    let cells = (0..w * h).map(|i| if i % w < l.w && i / w < l.h { l.cells[i / w * l.w + i % w] } else { Cell::Empty }).collect();
    (l.w, l.h, l.cells) = (w, h, cells);
}

/// Desktop-only level editor. Returns true when "play" is tapped.
fn editor(levels: &mut Vec<Level>, idx: &mut usize, rate: &mut Option<f64>, u: f32) -> bool {
    let rh = 34.0 * u;
    let rows = 6.0 + levels[*idx].goals.len() as f32;
    let b = Board::fit(levels[*idx].w, levels[*idx].h, 60.0 * u, rows * rh * 1.2 + 20.0 * u);
    let l = &mut levels[*idx];
    draw_tiles(&b, &l.cells);
    for (i, c) in l.cells.iter().enumerate() {
        if *c == Cell::Hole {
            text_c("x", b.center(i).x, b.center(i).y + 8.0 * u, 28.0 * u, TILE);
        }
    }
    let r = rate.get_or_insert_with(|| win_rate(l, 100));
    text_c(&format!("editing {:04}.txt   bot wins {:.0}%", *idx + 1, *r * 100.0), screen_width() / 2.0, 40.0 * u, 24.0 * u, PINK);
    let mut changed = false;
    if is_mouse_button_pressed(MouseButton::Left) {
        if let Some(i) = b.at(mouse_position().into(), l.h) {
            l.cells[i] = if l.cells[i] == Cell::Hole { Cell::Empty } else { Cell::Hole };
            changed = true;
        }
    }
    let mut y = screen_height() - rows * rh * 1.2;
    let row = |y: &mut f32| {
        let r = Row { x: 10.0 * u, y: *y, h: rh };
        *y += rh * 1.2;
        r
    };
    let (bw, lw) = (44.0 * u, 120.0 * u);
    let mut r = row(&mut y);
    r.label(lw, &format!("size {}x{}", l.w, l.h));
    let (w, h) = (l.w, l.h);
    if r.btn(bw, "w-") && w > 3 { resize(l, w - 1, h); changed = true; }
    if r.btn(bw, "w+") && w < 10 { resize(l, w + 1, h); changed = true; }
    if r.btn(bw, "h-") && h > 3 { resize(l, w, h - 1); changed = true; }
    if r.btn(bw, "h+") && h < 10 { resize(l, w, h + 1); changed = true; }
    let mut r = row(&mut y);
    r.label(lw, &format!("moves {}", l.moves));
    if r.btn(bw, "-") && l.moves > 1 { l.moves -= 1; changed = true; }
    if r.btn(bw, "+") { l.moves += 1; changed = true; }
    let mut r = row(&mut y);
    r.label(lw, &format!("colors {}", l.colors));
    if r.btn(bw, "-") && l.colors > 3 {
        l.colors -= 1;
        l.goals.retain(|g| g.0 < l.colors);
        if l.goals.is_empty() { l.goals.push((0, 10)); }
        changed = true;
    }
    if r.btn(bw, "+") && l.colors < 6 { l.colors += 1; changed = true; }
    let mut remove = None;
    let colors = l.colors;
    let single = l.goals.len() == 1;
    for (k, g) in l.goals.iter_mut().enumerate() {
        let mut r = row(&mut y);
        if r.btn(lw, &format!("goal {}", COLOR_NAMES[g.0 as usize])) { g.0 = (g.0 + 1) % colors; changed = true; }
        if r.btn(bw, "-") && g.1 > 1 { g.1 -= 1; changed = true; }
        r.label(bw, &g.1.to_string());
        if r.btn(bw, "+") { g.1 += 1; changed = true; }
        if !single && r.btn(bw, "x") { remove = Some(k); }
    }
    if let Some(k) = remove { l.goals.remove(k); changed = true; }
    let mut r = row(&mut y);
    if r.btn(lw, "+ goal") { l.goals.push((0, 10)); changed = true; }
    let mut r = row(&mut y);
    if r.btn(bw, "<") && *idx > 0 { *idx -= 1; changed = true; }
    if r.btn(bw, ">") && *idx + 1 < levels.len() { *idx += 1; changed = true; }
    if r.btn(lw, "new") {
        let mut fresh = levels[*idx].clone();
        fresh.cells.iter_mut().for_each(|c| *c = Cell::Empty);
        levels.push(fresh);
        *idx = levels.len() - 1;
        changed = true;
    }
    if r.btn(lw * 0.8, "save") {
        // shortcut: saving drops `//` comments from the file; keep notes elsewhere until comments matter.
        let path = format!("{}/../levels/{:04}.txt", env!("CARGO_MANIFEST_DIR"), *idx + 1);
        if let Err(e) = std::fs::write(&path, levels[*idx].to_text()) {
            eprintln!("save failed: {path}: {e}");
        }
    }
    let play = r.btn(lw * 0.8, "play");
    if changed {
        *rate = None;
    }
    play
}

fn conf() -> Conf {
    Conf { window_title: "Starshine Sigils".into(), window_width: 540, window_height: 960, high_dpi: true, sample_count: 4, ..Default::default() }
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
    log::log("open", "");
    if cfg!(target_os = "android") {
        std::thread::spawn(|| loop {
            if let Err(e) = log::upload(&log::path(), log::RECEIVER) {
                eprintln!("upload: {e}"); // offline or receiver down: the lines wait for the next try
            }
            std::thread::sleep(std::time::Duration::from_secs(300));
        });
    }
    let (mut stats, mut fingers) = (Vec::new(), 0);
    let mut star_rng = Rng::new(42);
    let stars: Vec<Vec2> = (0..70).map(|_| vec2(star_rng.below(1000) as f32, star_rng.below(1000) as f32) / 1000.0).collect();
    let mut seed = (miniquad::date::now() * 1000.0) as u64;
    let (mut idx, mut mode, mut rate) = (0, Screen::Play, None);
    let mut pl = Play::new(&levels[0], 1, seed);
    // desktop testing: SIGILS_END=win|lose opens on the level-end screen
    match std::env::var("SIGILS_END").as_deref() {
        Ok("win") => pl.game.goals.iter_mut().for_each(|g| g.1 = 0),
        Ok("lose") => pl.game.moves_left = 0,
        _ => {}
    }
    let jw = Jewels::new();
    let mut bee = bumbleina::Rig::new();
    if std::env::var("SIGILS_BEE").is_ok() {
        mode = Screen::Rig;
    }
    bee.outfit = std::env::var("SIGILS_BEE").ok().and_then(|o| o.parse().ok()).unwrap_or(0); // desktop testing: open on the rig preview
    let font = load_ttf_font_from_bytes(include_bytes!("../fonts/Fredoka.ttf")).expect("bundled font");
    FONT.with(|f| *f.borrow_mut() = Some(font));
    loop {
        let u = screen_width().min(screen_height() * 0.5625) / 540.0;
        clear_background(NIGHT);
        for s in &stars {
            draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, Color::new(1.0, 1.0, 1.0, 0.35));
        }
        let desktop = cfg!(not(target_os = "android"));
        let three = touches().len() >= 3 && fingers < 3; // a three-finger tap, edge-triggered
        fingers = touches().len();
        for (key, ev) in [(KeyCode::E, Event::ToggleEdit), (KeyCode::B, Event::ToggleRig), (KeyCode::S, Event::ToggleStats)] {
            if is_key_pressed(key) || (three && ev == Event::ToggleStats) {
                let (to, effects) = screen::next(mode, ev, desktop);
                mode = to;
                if effects.contains(&Effect::NewPlay) {
                    pl = Play::new(&levels[idx], idx + 1, seed);
                }
                if mode == Screen::Stats {
                    stats = log::summary(&std::fs::read_to_string(log::path()).unwrap_or_default(), log::now_ms());
                }
            }
        }
        if mode == Screen::Rig {
            // desktop preview of the Bumbleina rig: hold T to talk, O changes outfit
            let t = get_time() as f32;
            if is_key_pressed(KeyCode::O) {
                bee.outfit += 1;
            }
            bee.draw(vec2(screen_width() / 2.0, screen_height() * 0.92), screen_height() * 0.8, t, is_key_down(KeyCode::T));
            text_s("B: back   hold T: talk   O: outfit", screen_width() / 2.0, 40.0 * u, 26.0 * u, INK);
            shot();
            next_frame().await;
            continue;
        }
        if mode == Screen::Stats {
            for (k, line) in stats.iter().enumerate() {
                text_s(line, screen_width() / 2.0, (90.0 + 34.0 * k as f32) * u, 24.0 * u, INK);
            }
            next_frame().await;
            continue;
        }
        if mode == Screen::Edit {
            if editor(&mut levels, &mut idx, &mut rate, u) {
                mode = screen::next(mode, Event::EditorDone, desktop).0;
                pl = Play::new(&levels[idx], idx + 1, seed);
            }
            next_frame().await;
            continue;
        }
        if cfg!(not(target_os = "android")) && is_key_pressed(KeyCode::P) && pl.queue.is_empty() {
            // desktop test key: turn four pieces into one of each power piece
            let pieces: Vec<usize> = (0..pl.game.cells.len()).filter(|&i| pl.game.cells[i].is_piece()).collect();
            for (k, p) in [Power::Row, Power::Col, Power::Bomb, Power::Star].into_iter().enumerate() {
                let i = pieces[(k * 2 + 1) * pieces.len() / 9 + k];
                pl.game.cells[i] = Cell::Special(pl.game.cells[i].color().unwrap_or(0), p);
            }
            pl.shown = pl.game.cells.clone();
        }
        if cfg!(not(target_os = "android")) && pl.queue.is_empty() {
            // desktop test keys: W wins the level, L loses it
            if is_key_pressed(KeyCode::W) {
                pl.game.goals.iter_mut().for_each(|g| g.1 = 0);
            }
            if is_key_pressed(KeyCode::L) {
                pl.game.moves_left = 0;
            }
        }
        let h = pl.game.h;
        let b = Board::fit(pl.game.w, h, 180.0 * u, 125.0 * u);
        step_play(&mut pl, &b, h, u);
        draw_play(&pl, &b, &jw);
        draw_hud(&mut pl, idx + 1, u, &jw, &b);
        jewel::draw_dust(&pl.dust, u);
        if pl.queue.is_empty() && pl.dust.is_empty() && pl.game.over() {
            if pl.end_t == 0.0 {
                let left: u32 = pl.game.goals.iter().map(|g| g.1).sum();
                log::log("end", &format!("level={} won={} moves_left={} goals_left={left}", idx + 1, pl.game.won() as u8, pl.game.moves_left));
            }
            pl.end_t += get_frame_time();
            draw_end(pl.end_t, pl.game.won(), u, &jw, &bee);
            // ignore taps for a moment so the last swipe can't skip the celebration
            if pl.end_t > 0.7 && is_mouse_button_pressed(MouseButton::Left) {
                if pl.game.won() {
                    idx = (idx + 1) % levels.len();
                }
                seed = seed.wrapping_add(1);
                pl = Play::new(&levels[idx], idx + 1, seed);
            }
        }
        shot();
        next_frame().await;
    }
}

// miniquad's Android glue calls this symbol once the Activity is up.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

/// Desktop testing: SIGILS_SHOT=file.png saves a screenshot SIGILS_SHOT_AT seconds in (default 2.5), then quits.
fn shot() {
    let Ok(path) = std::env::var("SIGILS_SHOT") else { return };
    let at = std::env::var("SIGILS_SHOT_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(2.5);
    if get_time() > at {
        unsafe { get_internal_gl() }.flush(); // draws are batched; without this the read sees a stale buffer
        get_screen_data().export_png(&path);
        std::process::exit(0); // returning from main segfaults in macroquad's teardown
    }
}
