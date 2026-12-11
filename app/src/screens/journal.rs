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

    // DESIGN PROTOTYPE (journal): today's page of the diary you share. Her question in her hand, yours under it
    let (paper0, paper1, rule, her_ink, my_ink) = (hex(0xfffaf0), hex(0xf6e8f4), Color::new(0.75, 0.6, 0.85, 0.35), hex(0x7a2e62), hex(0x2a1a5a));
    let question = wrap(SCRIPT, &me.fill(lines.ask(day)), 20.0 * m, 290.0 * m);
    let dy = 30.0 * (question.len() as f32 - 2.0).max(0.0);
    let page = k.r(24.0, 84.0, 342.0, 312.0 + dy);
    rrect_fill(Rect::new(page.x + 3.0 * m, page.y + 6.0 * m, page.w, page.h), 12.0 * m, |_| Color::new(0.05, 0.02, 0.12, 0.5));
    rrect_fill(page, 12.0 * m, |t| mix(paper0, paper1, t));
    draw_line(page.x + 34.0 * m, page.y + 10.0 * m, page.x + 34.0 * m, page.bottom() - 10.0 * m, 1.2 * m, Color::new(0.94, 0.5, 0.68, 0.45)); // the margin
    let mut ry = page.y + 142.0 * m + dy * m;
    while ry < page.bottom() - 14.0 * m {
        draw_line(page.x + 14.0 * m, ry, page.right() - 14.0 * m, ry, 0.8 * m, rule);
        ry += 30.0 * m;
    }
    // the ribbon bookmark hanging over the top edge
    let bm = page.x + page.w - 58.0 * m;
    draw_rectangle(bm, page.y - 6.0 * m, 14.0 * m, 46.0 * m, hex(0xf07fae));
    draw_triangle(vec2(bm, page.y + 40.0 * m), vec2(bm + 14.0 * m, page.y + 40.0 * m), vec2(bm + 7.0 * m, page.y + 33.0 * m), paper1);
    text_a(BODY, "today", page.x + 46.0 * m, page.y + 30.0 * m, 12.0 * m, hex(0x9a6fb0), 0.0);
    for (i, l) in question.iter().enumerate() {
        text_a(SCRIPT, l, page.x + 46.0 * m, page.y + 62.0 * m + 30.0 * m * i as f32, 20.0 * m, her_ink, 0.0);
    }
    let field = Rect::new(page.x + 40.0 * m, page.y + 86.0 * m + dy * m, page.w - 56.0 * m, 92.0 * m);
    // the seed this page pays, pressed into its corner
    let sd = vec2(page.right() - 34.0 * m, page.bottom() - 30.0 * m);
    let answered = !save.can_answer(day);
    jw.glow(sd, 26.0 * m, fade(GEMS[3], if answered { 0.6 } else { 0.25 }));
    icons::sigil_icon(jw, Icon::Seeds, sd, 28.0 * m);
    if !answered {
        draw_circle(sd.x, sd.y, 16.0 * m, Color::new(1.0, 0.98, 0.94, 0.45));
    }
    text_in(BODY, "+1", sd.x - 26.0 * m, sd.y + 5.0 * m, 13.0 * m, fade(my_ink, 0.7));
    let answer = k.r(36.0, 420.0 + dy, 318.0, 62.0);
    let text_lines = |s: &str| wrap(BODY, s, 16.0 * m, field.w - 10.0 * m);
    let row_y = |i: usize| page.y + 137.0 * m + dy * m + 30.0 * m * i as f32;
    let _ = (x, y);

    if !save.can_answer(day) {
        // answered (or a clock set back): the answer stays in its box, and Bumbleina's thanks sits where the button was
        let said = save.page(day).map_or("", |p| p.answer.as_str());
        for (i, l) in text_lines(said).iter().take(3).enumerate() {
            text_a(BODY, l, field.x + 6.0 * m, row_y(i), 16.0 * m, my_ink, 0.0);
        }
        // her thanks, written back under your answer
        for (i, l) in wrap(SCRIPT, &me.fill(lines.thanks(day)), 16.0 * m, 250.0 * m).iter().take(2).enumerate() {
            text_a(SCRIPT, l, field.x + 6.0 * m, row_y(3 + i), 16.0 * m, her_ink, 0.0);
        }
    } else {
        let typing = TYPING.with(Cell::get);
        let draft = DRAFT.with(|d| {
            let mut d = d.borrow_mut();
            if let (true, Ok(v)) = (d.is_empty(), std::env::var("SIGILS_DRAFT")) { *d = v; } // DESIGN PROTOTYPE hook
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
            text_a(BODY, l, field.x + 6.0 * m, row_y(i), 16.0 * m, my_ink, 0.0);
        }
        if draft.is_empty() && !typing {
            text_a(BODY, "tap to write back", field.x + 6.0 * m, row_y(0), 16.0 * m, fade(my_ink, 0.35), 0.0);
        }
        if typing {
            if (now * 2.0).fract() < 0.5 {
                let last = shown.last().map_or("", String::as_str);
                let space = if draft.ends_with(' ') { text_w(BODY, " ", 15.0 * m) } else { 0.0 };
                let cx = field.x + 8.0 * m + text_w(BODY, last, 16.0 * m) + space;
                let cy = row_y(shown.len().saturating_sub(1));
                draw_line(cx, cy - 14.0 * m, cx, cy + 3.0 * m, 1.5 * m, my_ink);
            }
        }
        let ready = !draft.trim().is_empty();
        // the ribbon only appears once there's ink on the page: no greyed-out ribbon (dim()'s pill plate reads as a glitch on it)
        if ready {
            crate::ribbon_btn(jw, answer, "Write back", m, now);
        }
        if tapped(field) {
            type_in(true);
        } else if ready && tapped(answer) {
            if save.answer(lines, day, &draft).is_some() {
                store.write(save);
                DRAFT.with(|d| d.borrow_mut().clear());
            }
            ev = Some(Event::Back);
        } else if tapped(link("not today", k.p(195.0, 0.0).x, answer.bottom() + 22.0 * m, 14.0 * m, m, 0.5)) {
            ev = Some(Event::Back);
        } else if pressed() && typing {
            type_in(false);
        }
    }
    if ev.is_some() {
        type_in(false);
    }

    let (cx, top) = (x(195.0), y(if save.can_answer(day) { 530.0 } else { 422.0 } + dy));
    let lw = text_w(DECO, "earlier pages", 14.0 * m);
    text_in(DECO, "earlier pages", cx, top + 5.0 * m, 14.0 * m, LBL);
    draw_line(x(16.0), top, cx - lw / 2.0 - 10.0 * m, top, 1.0 * m, fade(SV, 0.5));
    draw_line(cx + lw / 2.0 + 10.0 * m, top, x(374.0), top, 1.0 * m, fade(SV, 0.5));
    let earlier: Vec<_> = save.journal.iter().rev().filter(|p| p.day != day).collect();
    if earlier.is_empty() {
        text_in(BODY, "no pages yet", cx, top + 36.0 * m, 13.0 * m, fade(LBL, 0.7)); // under the divider, wherever it sits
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
        let r = Rect::new(r.x + 8.0 * m, r.y, r.w - 16.0 * m, r.h);
        rrect_fill(Rect::new(r.x + 2.0 * m, r.y + 4.0 * m, r.w, r.h), 10.0 * m, |_| Color::new(0.05, 0.02, 0.12, 0.45 * a));
        rrect_fill(r, 10.0 * m, |t| fade(mix(hex(0xfffaf0), hex(0xf6e8f4), t), a));
        let mut ry = r.y + 36.0 * m;
        while ry < r.bottom() - 4.0 * m {
            draw_line(r.x + 6.0 * m, ry + 5.0 * m, r.right() - 6.0 * m, ry + 5.0 * m, 0.8 * m, Color::new(0.75, 0.6, 0.85, 0.35 * a));
            ry += 26.0 * m;
        }
        draw_line(r.x + 14.0 * m, r.y + 8.0 * m, r.x + 14.0 * m, r.bottom() - 8.0 * m, 1.2 * m, Color::new(0.94, 0.5, 0.68, 0.45 * a));
        let mut ly = r.y + 28.0 * m;
        for l in &p.0 {
            text_a(SCRIPT, l, r.x + 22.0 * m, ly, 13.0 * m, fade(hex(0x7a2e62), a), 0.0);
            ly += 26.0 * m;
        }
        for l in &p.1 {
            text_a(BODY, l, r.x + 22.0 * m, ly, 15.0 * m, fade(hex(0x2a1a5a), a), 0.0);
            ly += 26.0 * m;
        }
    }
    ev
}
