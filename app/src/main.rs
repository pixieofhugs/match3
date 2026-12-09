use coven_core::{parse, win_rate, Cell, Game, Level, Rng, Step, COLOR_NAMES};
use macroquad::prelude::*;
use std::collections::VecDeque;

const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}
const NIGHT: Color = hex(0x1b1033);
const TILE: Color = hex(0x2c1d52);
const INK: Color = hex(0xfffdfa);
const PINK: Color = hex(0xec5f99);
const GEMS: [Color; 6] = [hex(0xff6f91), hex(0xffa45c), hex(0xffd85c), hex(0x6fdc8c), hex(0x6cb8ff), hex(0xb98cff)];
/// (sides, rotation°, size): a different shape per color so color isn't the only cue. 0 sides = circle.
const SHAPES: [(u8, f32, f32); 6] = [(0, 0.0, 1.0), (4, 45.0, 1.15), (3, 30.0, 1.25), (6, 0.0, 1.05), (4, 0.0, 1.2), (5, -90.0, 1.1)];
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
            Phase::Pop(_) => 0.14,
            Phase::Fall(_) => 0.2,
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
}
impl Play {
    fn new(level: &Level, seed: u64) -> Play {
        let game = Game::new(level, seed);
        Play { shown: game.cells.clone(), game, queue: VecDeque::new(), t: 0.0, press: None, praise: None }
    }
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

fn gem(c: u8, p: Vec2, r: f32) {
    let (sides, rot, k) = SHAPES[c as usize];
    let col = GEMS[c as usize];
    if sides == 0 {
        draw_circle(p.x, p.y, r, col);
    } else {
        draw_poly(p.x, p.y, sides, r * k, rot, col);
    }
    draw_circle(p.x - r * 0.3, p.y - r * 0.3, r * 0.17, Color::new(1.0, 1.0, 1.0, 0.65));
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

fn draw_play(pl: &Play, b: &Board) {
    let r = b.cs * 0.36;
    draw_tiles(b, &pl.shown);
    let t = ease((pl.t / pl.queue.front().map_or(1.0, |p| p.secs())).min(1.0));
    if let Some(Phase::Fall(s)) = pl.queue.front() {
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
                gem(*g, start.lerp(b.center(i), t), r);
            }
        }
        return;
    }
    for (i, c) in pl.shown.iter().enumerate() {
        let Cell::Gem(g) = c else { continue };
        let (mut p, mut rr) = (b.center(i), r);
        match pl.queue.front() {
            Some(Phase::Swap(a, bb)) | Some(Phase::Bounce(a, bb)) if i == *a || i == *bb => {
                let k = if matches!(pl.queue.front(), Some(Phase::Bounce(..))) { 0.5 - (t - 0.5).abs() } else { t };
                let other = if i == *a { *bb } else { *a };
                p = p.lerp(b.center(other), k);
            }
            Some(Phase::Pop(cleared)) if cleared.contains(&i) => rr = r * (1.0 + 0.4 * t) * (1.0 - t),
            _ => {}
        }
        gem(*g, p, rr);
    }
}

fn step_play(pl: &mut Play, b: &Board, h: usize) {
    if let Some(phase) = pl.queue.front() {
        pl.t += get_frame_time();
        if pl.t >= phase.secs() {
            pl.t = 0.0;
            match pl.queue.pop_front().unwrap() {
                Phase::Swap(a, bb) => pl.shown.swap(a, bb),
                Phase::Pop(cleared) => cleared.iter().for_each(|&i| pl.shown[i] = Cell::Empty),
                Phase::Fall(s) => pl.shown = s.after,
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

fn draw_hud(pl: &mut Play, level_no: usize, u: f32) {
    let w = screen_width();
    text_c(&format!("level {level_no}"), w / 2.0, 44.0 * u, 26.0 * u, PINK);
    text_c(&format!("{} moves", pl.game.moves_left), w / 2.0, 84.0 * u, 36.0 * u, INK);
    let n = pl.game.goals.len() as f32;
    for (k, &(c, left)) in pl.game.goals.iter().enumerate() {
        let x = w / 2.0 + (k as f32 - (n - 1.0) / 2.0) * 110.0 * u;
        gem(c, vec2(x - 22.0 * u, 120.0 * u), 14.0 * u);
        draw_text(&if left == 0 { "done".into() } else { left.to_string() }, x - 2.0 * u, 130.0 * u, 30.0 * u, INK);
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
    Conf { window_title: "Starshine Sigils".into(), window_width: 540, window_height: 960, high_dpi: true, ..Default::default() }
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
        step_play(&mut pl, &b, h);
        draw_play(&pl, &b);
        draw_hud(&mut pl, idx + 1, u);
        if pl.queue.is_empty() && pl.game.over() {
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
