//! The desktop level editor (#406, from main.rs).
use super::*;
use super::board::draw_tiles;

pub(crate) fn resize(l: &mut Level, w: usize, h: usize) {
    let inside = |i: usize| (i % w < l.w && i / w < l.h).then(|| i / w * l.w + i % w);
    let cells = (0..w * h).map(|i| inside(i).map_or(Cell::Empty, |j| l.cells[j])).collect();
    let tiles = (0..w * h).map(|i| inside(i).map_or('.', |j| l.tiles[j])).collect();
    if !l.frost.is_empty() {
        l.frost = (0..w * h).map(|i| inside(i).map_or(0, |j| l.frost[j])).collect();
    }
    (l.w, l.h, l.cells, l.tiles) = (w, h, cells, tiles);
}

/// Desktop-only level editor. Returns true when "play" is tapped.
pub(crate) fn draw(levels: &mut Vec<Level>, idx: &mut usize, rate: &mut Option<f64>, err: &mut Option<String>, u: f32, jw: &Jewels) -> bool {
    let rh = 34.0 * u;
    let rows = 6.0 + levels[*idx].goals.len() as f32;
    let b = Board::fit(levels[*idx].w, levels[*idx].h, 60.0 * u, rows * rh * 1.2 + 20.0 * u);
    let l = &mut levels[*idx];
    draw_tiles(&b, &l.cells);
    for (i, c) in l.cells.iter().enumerate() {
        if *c == Cell::Hole {
            text(Style::Body.px(28.0 * u).tint(TILE), "x", vec2(b.center(i).x, b.center(i).y + 8.0 * u), 0.5);
        } else {
            // tiles and blockers drawn here with the same art the play screen uses
            draw_tile(jw, l, i, b.center(i), b.cs * 0.5, get_time() as f32);
        }
    }
    let r = rate.get_or_insert_with(|| win_rate(l, 30));
    text(Style::PopupTitle.px(22.0 * u), &format!("editing {:04}.txt", *idx + 1), vec2(screen_width() / 2.0, 32.0 * u), 0.5);
    text(Style::Body.px(16.0 * u).tint(LABEL), &format!("bot wins {:.0}%", *r * 100.0), vec2(screen_width() / 2.0, 54.0 * u), 0.5);
    if let Some(e) = err.as_deref() {
        text(Style::Label.px(13.0 * u).tint(LABEL), &format!("not saved: {e}"), vec2(screen_width() / 2.0, 76.0 * u), 0.5);
    }
    let mut changed = false;
    if is_mouse_button_pressed(MouseButton::Left) {
        if let Some(i) = b.at(mouse_position().into(), l.h) {
            control::claim_press();
            l.cells[i] = if l.cells[i] == Cell::Hole { Cell::Empty } else { Cell::Hole };
            changed = true;
        }
    }
    let mut y = screen_height() - rows * rh * 1.2 - 6.0 * u;
    sv(Rect::new(8.0 * u, y - 6.0 * u, screen_width() - 16.0 * u, screen_height() - 4.0 * u - (y - 6.0 * u)), 16.0 * u, 0.77 * u);
    let row = |y: &mut f32| {
        let r = Row { x: 20.0 * u, y: *y, h: rh };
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
        if r.pill(lw, &format!("goal {}", COLOR_NAMES[g.0 as usize]), false, Some((jw, g.0))) { g.0 = (g.0 + 1) % colors; changed = true; }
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
        fresh.tiles.iter_mut().for_each(|c| *c = '.');
        (fresh.frost, fresh.blocker_goals, fresh.hard) = (Vec::new(), Vec::new(), false);
        levels.push(fresh);
        *idx = levels.len() - 1;
        changed = true;
    }
    if r.pill(lw * 0.8, "save", true, None) {
        // shortcut: saving drops `//` comments from the file; keep notes elsewhere until comments matter.
        let path = format!("{}/../levels/{:04}.txt", env!("CARGO_MANIFEST_DIR"), *idx + 1);
        *err = checked_text(&levels[*idx]).and_then(|t| std::fs::write(&path, t).map_err(|e| format!("{path}: {e}"))).err();
    }
    let play = r.pill(lw * 0.8, "play", true, None);
    if changed {
        *rate = None;
        *err = None;
    }
    play
}

/// The text to save, or why the game's loader would refuse it (a cut tower, a goal with nothing left).
pub(crate) fn checked_text(l: &Level) -> Result<String, String> {
    let text = l.to_text();
    parse(&text).map(|_| text)
}

/// One editor cell's blocker art: frost first (it lies under everything), then the tile itself.
pub(crate) fn draw_tile(jw: &Jewels, l: &Level, i: usize, c: Vec2, h: f32, t: f32) {
    let seed = i as u32 * 7 + 3;
    if let Some(&f) = l.frost.get(i).filter(|&&f| f > 0) {
        jw.frost(c, h, f, t, seed);
    }
    let (x, y) = (i % l.w, i / l.w);
    let left = (1..=x).take_while(|&k| l.tiles[i - k] == 'T').count();
    let above = (1..=y).take_while(|&k| l.tiles[i - k * l.w] == 'T').count();
    match l.tiles[i] {
        '1'..='3' => jw.cloud(c, h, l.tiles[i] as u8 - b'0', t, seed),
        '*' => jw.star_seed(c, h * 0.9, blockers::SEED_SHOWN, t, seed, 1.0),
        '&' => {
            jw.draw((seed % l.colors as u32) as u8, c, h * 0.68, t, seed, Pose::default());
            jw.ribbon(c, h, t, seed);
        }
        'x' => jw.stone(c, h, t, seed),
        'v' => jw.bramble(c, h, t, seed),
        // towers are 2x2; draw each from its top-left cell (even runs of T to the left and above)
        'T' if left % 2 == 0 && above % 2 == 0 => {
            jw.tower(c + Vec2::splat(h), h, 8, t, seed)
        }
        ch => {
            if let Some(ci) = "roygbp".find(ch) {
                jw.jar(c, h, ci, 0, t, seed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_refuses_a_cut_tower() {
        let _serial = crate::ui::local::serial();
        let mut l = parse("moves 5\ncolors 4\ngoal towers\ngrid\n*TT\n#TT\n").unwrap();
        assert!(checked_text(&l).is_ok());
        l.tiles[1] = '.';
        assert!(checked_text(&l).is_err());
    }
}
