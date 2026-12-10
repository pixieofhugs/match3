//! "Journal": today's question, the answer box and the earlier pages, which scroll. Answering pays one seed and XP
//! and goes back to the garden; once answered, today's card shows the answer and Bumbleina's thanks.
use super::*;
use crate::store::Store;
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::Save;
use std::cell::{Cell, RefCell};

thread_local! {
    /// The answer being typed; it waits here if the player leaves and comes back.
    static DRAFT: RefCell<String> = const { RefCell::new(String::new()) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
    /// How far the earlier pages are scrolled, in mockup px, and the pointer's last y while dragging them.
    static SCROLL: Cell<(f32, Option<f32>)> = const { Cell::new((0.0, None)) };
}

/// Starts or stops typing; on Android that shows or hides the soft keyboard.
fn type_in(on: bool) {
    TYPING.with(|t| t.set(on));
    #[cfg(target_os = "android")]
    macroquad::miniquad::window::show_keyboard(on);
}

/// Stops typing (hides the soft keyboard), for any way out of the Journal.
pub fn stop_typing() {
    type_in(false);
}

/// `s` broken into lines no wider than `w`, at spaces (a word too long for a line is cut where it overflows).
pub fn wrap(face: usize, s: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let joined = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
        if text_w(face, &joined, size) <= w {
            *last = joined;
            continue;
        }
        if !last.is_empty() {
            lines.push(String::new());
        }
        for c in word.chars() {
            let last = lines.last_mut().unwrap();
            if !last.is_empty() && text_w(face, &format!("{last}{c}"), size) > w {
                lines.push(String::new());
            }
            lines.last_mut().unwrap().push(c);
        }
    }
    lines
}

/// `day` is today (6am to 6am).
pub fn draw(me: &Bumbleina, save: &mut Save, store: &Store, lines: &Lines, day: u64, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let mut ev = header(&k, "Journal").then_some(Event::Back);

    // today's card: the question wraps, and the box, button and skip move down with it
    let question = wrap(SCRIPT, &me.fill(lines.ask(day)), 20.0 * m, 300.0 * m);
    let dy = 29.0 * (question.len() as f32 - 2.0).max(0.0);
    sv(k.r(16.0, 78.0, 358.0, 296.0 + dy), 22.0 * m, m);
    twinkle(jw, k.p(374.0, 78.0), 24.0 * m, now, 0.0);
    let spine = k.r(22.0, 88.0, 10.0, 276.0 + dy);
    rrect_fill(spine, 5.0 * m, |_| hex(0xd9d2f5));
    draw_rectangle(spine.center().x - 1.5 * m, spine.y + 5.0 * m, 3.0 * m, spine.h - 10.0 * m, WHITE);
    jw.draw(5, k.p(54.0, 102.0), 5.5 * m, now, 5300, Pose::default());
    text_a(BODY, &me.fill("today {name} asks"), x(68.0), y(107.0), 13.0 * m, LBL, 0.0);
    for (i, l) in question.iter().enumerate() {
        text_a(SCRIPT, l, x(46.0), y(144.0 + 29.0 * i as f32), 20.0 * m, BLUSH, 0.0);
    }
    text_a(BODY, "your answer", x(48.0), y(201.0 + dy), 13.0 * m, LBL, 0.0);
    let field = k.r(46.0, 214.0 + dy, 310.0, 78.0);
    rrect_fill(field, 12.0 * m, |_| Color::new(0.043, 0.027, 0.125, 0.8));
    outline(&rrect_points(field, 12.0 * m), 1.5 * m, if !save.can_answer(day) { fade(SV, 0.5) } else { SV });
    let text_lines = |s: &str| wrap(BODY, s, 15.0 * m, field.w - 22.0 * m);
    let answer = k.r(48.0, 310.0 + dy, 262.0, 46.0);

    if !save.can_answer(day) {
        // answered (or a clock set back): the answer stays in its box, and Bumbleina's thanks sits where the button was
        let said = save.page(day).map_or("", |p| p.answer.as_str());
        for (i, l) in text_lines(said).iter().take(3).enumerate() {
            text_a(BODY, l, field.x + 11.0 * m, field.y + 26.0 * m + 22.0 * m * i as f32, 15.0 * m, WHITE, 0.0);
        }
        for (i, l) in wrap(SCRIPT, &me.fill(lines.thanks(day)), 15.0 * m, 300.0 * m).iter().take(2).enumerate() {
            text_a(SCRIPT, l, x(48.0), y(326.0 + dy + 22.0 * i as f32), 15.0 * m, BLUSH, 0.0);
        }
    } else {
        let typing = TYPING.with(Cell::get);
        let draft = DRAFT.with(|d| {
            let mut d = d.borrow_mut();
            if typing {
                // up to three lines in the box
                if create::keys_into(&mut d, |t| text_lines(t).len() <= 3) {
                    type_in(false);
                }
            } else {
                while get_char_pressed().is_some() {}
            }
            d.clone()
        });
        let shown = text_lines(&draft);
        for (i, l) in shown.iter().enumerate() {
            text_a(BODY, l, field.x + 11.0 * m, field.y + 26.0 * m + 22.0 * m * i as f32, 15.0 * m, WHITE, 0.0);
        }
        if draft.is_empty() && !typing {
            text_a(BODY, "tap to write", field.x + 11.0 * m, field.y + 26.0 * m, 15.0 * m, fade(LBL, 0.6), 0.0);
        }
        if typing {
            outline(&rrect_points(grow(field, 4.5 * m), 16.5 * m), 1.5 * m, hex(0xf2d36b));
            if (now * 2.0).fract() < 0.5 {
                let last = shown.last().map_or("", String::as_str);
                let space = if draft.ends_with(' ') { text_w(BODY, " ", 15.0 * m) } else { 0.0 };
                let cx = field.x + 13.0 * m + text_w(BODY, last, 15.0 * m) + space;
                let cy = field.y + 26.0 * m + 22.0 * m * (shown.len() as f32 - 1.0);
                draw_line(cx, cy - 13.0 * m, cx, cy + 3.0 * m, 1.5 * m, WHITE);
            }
        }
        let ready = !draft.trim().is_empty();
        pill_button(answer, "Answer · +1 seed", true, m * 0.85, now);
        if !ready {
            dim(answer, m);
            blocked(answer, "write me a little something first ✨");
        }
        if tapped(field) {
            type_in(true);
        } else if ready && tapped(answer) {
            if save.answer(lines, day, &draft).is_some() {
                store.write(save);
                DRAFT.with(|d| d.borrow_mut().clear());
            }
            ev = Some(Event::Back);
        } else if tapped(link("skip", x(326.0), y(338.0 + dy), 15.0 * m, m, 0.0)) {
            ev = Some(Event::Back);
        } else if pressed() && typing {
            type_in(false);
        }
    }
    if ev.is_some() {
        type_in(false);
    }

    let (cx, top) = (x(195.0), y(398.0 + dy));
    let lw = text_w(DECO, "earlier pages", 14.0 * m);
    text_in(DECO, "earlier pages", cx, top + 5.0 * m, 14.0 * m, LBL);
    draw_line(x(16.0), top, cx - lw / 2.0 - 10.0 * m, top, 1.0 * m, fade(SV, 0.5));
    draw_line(cx + lw / 2.0 + 10.0 * m, top, x(374.0), top, 1.0 * m, fade(SV, 0.5));
    let earlier: Vec<_> = save.journal.iter().rev().filter(|p| p.day != day).collect();
    if earlier.is_empty() {
        text_in(BODY, "no pages yet", cx, y(440.0 + dy), 13.0 * m, fade(LBL, 0.7));
        return ev;
    }

    // the pages, newest first, as ruled notebook pages that scroll by wheel or drag
    let (area_top, area_bot) = (top + 16.0 * m, y(844.0).max(screen_height()));
    let pages: Vec<(Vec<String>, Vec<String>)> = earlier
        .iter()
        .map(|p| (wrap(SCRIPT, &format!("{} · {}", p.date(), me.fill(&p.question)), 13.0 * m, 322.0 * m), wrap(BODY, &p.answer, 15.0 * m, 322.0 * m)))
        .collect();
    let height = |p: &(Vec<String>, Vec<String>)| 20.0 + 26.0 * (p.0.len() + p.1.len()) as f32;
    let total: f32 = pages.iter().map(|p| height(p) + 10.0).sum();
    let (mut scroll, mut drag) = SCROLL.with(Cell::get);
    let (_, wheel) = mouse_wheel();
    scroll -= wheel.clamp(-1.0, 1.0) * 40.0;
    let pointer = mouse_position().1;
    if is_mouse_button_pressed(MouseButton::Left) && pointer > area_top {
        drag = Some(pointer);
    }
    if let (Some(last), true) = (drag, is_mouse_button_down(MouseButton::Left)) {
        scroll += (last - pointer) / m;
        drag = Some(pointer);
    } else {
        drag = None;
    }
    scroll = scroll.clamp(0.0, (total - (area_bot - area_top) / m).max(0.0));
    SCROLL.with(|s| s.set((scroll, drag)));

    let mut py = area_top + 4.0 * m - scroll * m;
    for p in &pages {
        let r = Rect::new(x(16.0), py, 358.0 * m, height(p) * m);
        py += r.h + 10.0 * m;
        // pages fade out as they scroll past the top of the list
        let a = ((r.y - area_top) / (20.0 * m) + 1.0).clamp(0.0, 1.0);
        if a == 0.0 || r.y > area_bot {
            continue;
        }
        rrect_fill(r, 10.0 * m, |_| Color::new(0.118, 0.078, 0.282, 0.92 * a));
        let mut ry = r.y + 36.0 * m;
        while ry < r.bottom() - 4.0 * m {
            draw_line(r.x + 4.0 * m, ry, r.right() - 4.0 * m, ry, 1.0 * m, fade(SV, 0.12 * a));
            ry += 26.0 * m;
        }
        outline(&rrect_points(r, 10.0 * m), 1.0 * m, fade(SV, 0.35 * a));
        draw_line(r.x + 10.0 * m, r.y + 8.0 * m, r.x + 10.0 * m, r.bottom() - 8.0 * m, 1.5 * m, fade(ROSE, 0.5 * a));
        let mut ly = r.y + 28.0 * m;
        for l in &p.0 {
            text_a(SCRIPT, l, r.x + 22.0 * m, ly, 13.0 * m, fade(BLUSH, a), 0.0);
            ly += 26.0 * m;
        }
        for l in &p.1 {
            text_a(BODY, l, r.x + 22.0 * m, ly, 15.0 * m, fade(SV, a), 0.0);
            ly += 26.0 * m;
        }
    }
    ev
}
