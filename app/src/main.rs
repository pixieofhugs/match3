mod jewel;
use coven_core::{parse, win_rate, Cell, Game, Level, Rng, Step, COLOR_NAMES};
use jewel::{keys, Dust, Jewels, Pose, GEMS};
use macroquad::prelude::*;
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
    Pop(Vec<usize>),
    Fall(Step),
}
impl Phase {
    fn secs(&self) -> f32 {
        match self {
            Phase::Swap(..) => 0.12,
            Phase::Bounce(..) => 0.24,
            Phase::Pop(_) => 0.42, // wind-up, stretch, flare, pop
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
}
impl Play {
    fn new(level: &Level, seed: u64) -> Play {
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

/// Where each goal's gauge fill currently ends (dust flies here).
fn gauge_rects(n: usize, u: f32) -> Vec<Rect> {
    let half = (screen_width() * 0.42).min(250.0 * u);
    let (x0, x1, gap) = (screen_width() / 2.0 - half, screen_width() / 2.0 + half, 14.0 * u);
    let w = (x1 - x0 - gap * (n as f32 - 1.0)) / n as f32;
    (0..n).map(|k| Rect::new(x0 + k as f32 * (w + gap), 108.0 * u, w, 22.0 * u)).collect()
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

#[derive(PartialEq)]
enum Mode {
    Play,
    Edit,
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

fn text_c(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let d = measure_text(s, None, size as u16, 1.0);
    draw_text(s, x - d.width / 2.0, y, size, col);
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
            if let Cell::Gem(g) = c {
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
                jw.draw(*g, start.lerp(b.center(i), u * u), r, now, ids[i], pose);
            }
        }
        return;
    }
    for (i, c) in pl.shown.iter().enumerate() {
        let Cell::Gem(g) = c else { continue };
        let mut p = b.center(i);
        let mut pose = Pose::default();
        match pl.queue.front() {
            Some(Phase::Swap(a, bb)) | Some(Phase::Bounce(a, bb)) if i == *a || i == *bb => {
                let k = if matches!(pl.queue.front(), Some(Phase::Bounce(..))) { 0.5 - (t - 0.5).abs() } else { t };
                let other = if i == *a { *bb } else { *a };
                p = p.lerp(b.center(other), k);
            }
            Some(Phase::Pop(cleared)) if cleared.contains(&i) => {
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
                if pl.press.map_or(false, |(j, _)| j == i) {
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
        jw.draw(*g, p, r, now, pl.ids[i], pose);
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
                Phase::Pop(cleared) => {
                    for &i in &cleared {
                        if let Cell::Gem(c) = pl.shown[i] {
                            // a goal colour's dust flies to its gauge (only as much as it still needs)
                            let goal = pl.game.goals.iter().position(|g| g.0 == c).filter(|&k| {
                                let owed = pl.filled[k] + pl.dust.iter().filter(|d| d.goal == Some(k)).count() as f32 / 7.0;
                                owed < pl.totals[k]
                            });
                            jewel::burst(b.center(i), b.cs * 0.34, GEMS[c as usize], goal, &mut pl.dust);
                        }
                        pl.shown[i] = Cell::Empty;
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
            if steps.len() >= 2 {
                pl.praise = Some((PRAISE[(steps.len() - 2).min(4)], 1.0));
            }
            pl.queue.push_back(Phase::Swap(i, j));
            for s in steps {
                pl.queue.push_back(Phase::Pop(s.cleared.clone()));
                pl.queue.push_back(Phase::Fall(s));
            }
        }
        None if matches!((pl.shown[i], pl.shown[j]), (Cell::Gem(_), Cell::Gem(_))) => pl.queue.push_back(Phase::Bounce(i, j)),
        None => {}
    }
}

fn draw_hud(pl: &mut Play, level_no: usize, u: f32, jw: &Jewels) {
    let w = screen_width();
    text_c(&format!("level {level_no}"), w / 2.0, 40.0 * u, 26.0 * u, PINK);
    text_c(&format!("{} moves", pl.game.moves_left), w / 2.0, 80.0 * u, 36.0 * u, INK);
    let now = get_time() as f32;
    for (k, r) in gauge_rects(pl.totals.len(), u).iter().enumerate() {
        let c = pl.game.goals[k].0;
        let col = GEMS[c as usize];
        draw_rectangle(r.x + r.h * 0.5, r.y, r.w - r.h * 0.5, r.h, TILE);
        let f = (pl.shown_fill[k] / pl.totals[k].max(1.0)).min(1.0);
        let fw = (r.w - r.h) * f;
        draw_rectangle(r.x + r.h, r.y + 2.0 * u, fw, r.h - 4.0 * u, col);
        draw_rectangle(r.x + r.h, r.y + 3.0 * u, fw, r.h * 0.25, Color::new(1.0, 1.0, 1.0, 0.3));
        if pl.pulse[k] > 0.0 {
            let mut g = col;
            g.a = 0.8 * pl.pulse[k];
            jw.glow(vec2(r.x + r.h + fw, r.center().y), r.h * (1.0 + pl.pulse[k]), g);
        }
        let label = if f >= 1.0 { "full!".to_string() } else { format!("{}/{}", pl.shown_fill[k].round() as u32, pl.totals[k] as u32) };
        text_c(&label, r.x + r.w * 0.6, r.y + r.h * 0.78, r.h * 0.9, INK);
        jw.draw(c, vec2(r.x + r.h * 0.5, r.center().y), r.h * 0.6, now, 9000 + k as u32, Pose::default());
    }
    if let Some((word, life)) = &mut pl.praise {
        text_c(word, w / 2.0, screen_height() * 0.5, 64.0 * u, Color::new(1.0, 0.85, 0.95, *life));
        *life -= get_frame_time() * 1.2;
        if *life <= 0.0 {
            pl.praise = None;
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
    let mut star_rng = Rng::new(42);
    let stars: Vec<Vec2> = (0..70).map(|_| vec2(star_rng.below(1000) as f32, star_rng.below(1000) as f32) / 1000.0).collect();
    let mut seed = (miniquad::date::now() * 1000.0) as u64;
    let (mut idx, mut mode, mut rate) = (0, Mode::Play, None);
    let mut pl = Play::new(&levels[0], seed);
    let jw = Jewels::new();
    loop {
        let u = screen_width().min(screen_height() * 0.5625) / 540.0;
        clear_background(NIGHT);
        for s in &stars {
            draw_circle(s.x * screen_width(), s.y * screen_height(), 1.5 * u, Color::new(1.0, 1.0, 1.0, 0.35));
        }
        if cfg!(not(target_os = "android")) && is_key_pressed(KeyCode::E) {
            mode = if mode == Mode::Play { Mode::Edit } else { Mode::Play };
            if mode == Mode::Play {
                pl = Play::new(&levels[idx], seed);
            }
        }
        if mode == Mode::Edit {
            if editor(&mut levels, &mut idx, &mut rate, u) {
                mode = Mode::Play;
                pl = Play::new(&levels[idx], seed);
            }
            next_frame().await;
            continue;
        }
        let h = pl.game.h;
        let b = Board::fit(pl.game.w, h, 150.0 * u, 30.0 * u);
        step_play(&mut pl, &b, h, u);
        draw_play(&pl, &b, &jw);
        draw_hud(&mut pl, idx + 1, u, &jw);
        jewel::draw_dust(&pl.dust, u);
        if pl.queue.is_empty() && pl.dust.is_empty() && pl.game.over() {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.1, 0.05, 0.2, 0.75));
            let (title, hint) = if pl.game.won() { ("all done!", "tap for the next level") } else { ("out of moves", "tap to try again") };
            text_c(title, screen_width() / 2.0, screen_height() * 0.45, 64.0 * u, PINK);
            text_c(hint, screen_width() / 2.0, screen_height() * 0.45 + 50.0 * u, 28.0 * u, INK);
            if is_mouse_button_pressed(MouseButton::Left) {
                if pl.game.won() {
                    idx = (idx + 1) % levels.len();
                }
                seed = seed.wrapping_add(1);
                pl = Play::new(&levels[idx], seed);
            }
        }
        next_frame().await;
    }
}
