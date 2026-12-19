//! "your stats" (#650): today's four numbers in a star-border panel, and a panel of level medallions under it.
//! `SIGILS_STATS=dev` swaps in the old text dump for desktop testing.
use super::*;
use crate::log::Stats;

/// The screen's own state, owned by main and handed in each frame (#1722).
#[derive(Default)]
pub struct StatsUi {
    /// How far the level grid is scrolled in mockup px, and the pointer's last y while dragging it.
    scroll: (f32, Option<f32>),
}

/// The level grid: `COLS` medallions a row, `PITCH` mockup px apart.
const COLS: usize = 5;
const PITCH: f32 = 64.0;

pub fn draw(ui: &mut StatsUi, s: &Stats, today: &coven_meta::today::Today, dev: bool, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    if dev {
        return dump(s, &k, jw);
    }
    let back = header(jw, &k, "your stats", true, None);

    let tiles = k.r(16.0, 100.0, 358.0, 170.0);
    sv(tiles, 18.0 * m, m);
    text(Style::SectionLabel.px(13.0 * m), "today", k.p(34.0, 124.0), 0.0);
    let cells = [(Icon::Focus, today.focused_min().to_string(), ["minutes", "focused"]), (Icon::PlayTime, today.played_min().to_string(), ["minutes", "played"]), (Icon::Play, s.won.to_string(), ["challenges", "won"]), (Icon::Cascade, s.best_today.to_string(), ["best", "cascade"])];
    let cell_w = tiles.w / cells.len() as f32;
    for (i, (icon, n, label)) in cells.into_iter().enumerate() {
        let cx = tiles.x + cell_w * (i as f32 + 0.5);
        icon::draw(icon, vec2(cx, tiles.y + 62.0 * m), 40.0 * m, WHITE);
        text(Style::BigNumber.px(30.0 * m).fit(&n, cell_w - 6.0 * m), &n, vec2(cx, tiles.y + 114.0 * m), 0.5);
        for (row, word) in label.iter().enumerate() {
            text(Style::Small.px(12.0 * m).tint(LABEL), word, vec2(cx, tiles.y + (137.0 + 15.0 * row as f32) * m), 0.5);
        }
    }

    let panel = k.r(16.0, 290.0, 358.0, 530.0);
    sv_calm(panel, 18.0 * m, m);
    text(Style::SectionLabel.px(13.0 * m), "challenges", k.p(34.0, 316.0), 0.0);
    let area = Rect::new(panel.x, panel.y + 40.0 * m, panel.w, panel.h - 52.0 * m);
    if s.levels.is_empty() {
        text(Style::Body.px(14.0 * m).tint(LABEL), "challenges you play will show up here ✨", vec2(panel.center().x, area.y + 50.0 * m), 0.5);
        return back.then_some(Event::Back);
    }
    let rows = s.levels.len().div_ceil(COLS) as f32;
    let (mut scroll, mut drag) = ui.scroll;
    let (_, wheel) = mouse_wheel();
    scroll -= wheel.clamp(-1.0, 1.0) * 40.0;
    let pointer = mouse_position().1;
    if is_mouse_button_pressed(MouseButton::Left) && area.contains(mouse_position().into()) {
        drag = Some(pointer);
    }
    if let (Some(last), true) = (drag, is_mouse_button_down(MouseButton::Left)) {
        scroll += (last - pointer) / m;
        drag = Some(pointer);
    } else {
        drag = None;
    }
    scroll = scroll.clamp(0.0, (rows * PITCH + 8.0 - area.h / m).max(0.0));
    ui.scroll = (scroll, drag);
    for (n, &(level, tries, wins)) in s.levels.iter().enumerate() {
        let c = vec2(area.x + (34.0 + (n % COLS) as f32 * 72.0) * m, area.y + (34.0 + (n / COLS) as f32 * PITCH - scroll) * m);
        let edge = ((c.y - area.y) / (20.0 * m)).min((area.bottom() - c.y) / (20.0 * m)).clamp(0.0, 1.0); // fades out as it leaves the panel
        if edge > 0.0 {
            medallion(c, 24.0 * m, level, tries, wins, edge, m, now);
        }
    }
    back.then_some(Event::Back)
}

/// A level number in a ring that fills with its win rate; a level she keeps losing is tinted rose.
#[allow(clippy::too_many_arguments)]
fn medallion(c: Vec2, r: f32, level: u64, tries: u32, wins: u32, a: f32, m: f32, now: f32) {
    let rate = wins as f32 / tries as f32;
    let hard = tries >= 3 && rate < 0.4;
    let ring = if hard { STRUGGLED } else { WIN_RING };
    draw_circle(c.x, c.y, r, fade(if hard { mix(PILL_DARK, STRUGGLED, 0.35) } else { PILL_DARK }, a));
    draw_circle_lines(c.x, c.y, r, 2.0 * m, fade(DIM_VIOLET, a));
    if rate > 0.0 {
        stage::draw_arc(c.x, c.y, 40, r, -90.0, 3.5 * m, rate * 360.0, fade(ring, a));
    }
    if wins > 0 && rate >= 1.0 {
        jewel::sparkle(c + vec2(r * 0.72, -r * 0.72), 6.0 * m * (0.8 + 0.2 * (now * 2.0 + level as f32).sin()), 45.0, fade(WHITE, a));
    }
    text_mid(Style::Number.px(16.0 * m).tint(fade(SILVER, a)), &level.to_string(), c, 0.5);
}

/// The old debug text dump, with the version line in a footer of its own and no line running into it.
fn dump(s: &Stats, k: &Mock, jw: &Jewels) -> Option<Event> {
    let u = screen_width().min(screen_height() * 0.5625) / 540.0;
    let foot = screen_height() - 50.0 * u;
    for (i, line) in s.dev.iter().enumerate() {
        let y = (90.0 + 34.0 * i as f32) * u;
        if y > foot - 30.0 * u {
            text(Style::Gallery.px(20.0 * u).tint(GALLERY_INK), "more...", vec2(screen_width() / 2.0, y), 0.5);
            break;
        }
        text(Style::Gallery.px(24.0 * u).tint(GALLERY_INK), line, vec2(screen_width() / 2.0, y), 0.5);
    }
    text(Style::Gallery.px(18.0 * u).tint(GALLERY_INK), option_env!("SIGILS_VERSION").unwrap_or("dev build"), vec2(screen_width() / 2.0, foot + 20.0 * u), 0.5);
    header(jw, k, "", true, None).then_some(Event::Back)
}
