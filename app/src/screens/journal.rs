//! "Journal" (#395): her diary page, cream paper like the Reunion's. Her question in her hand, your answer on its ruled
//! lines; writing back pays one seed and XP and goes back to the garden, and once answered her thanks is written under it.
//! The earlier pages, the same paper, scroll below.
use crate::frame::Kit;
use crate::ui::motion;
use super::*;
use crate::ui::local::Local;
use crate::ui::{light, text::wrap_greedy};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::Save;

static TYPING: Local<bool> = Local::new(false);
/// Only set for a reply made on this visit. An old entry opens with dry ink.
static WRITTEN_AT: Local<Option<f64>> = Local::new(None);
/// How far the earlier pages are scrolled, in mockup px, and the pointer's last y while dragging them.
static SCROLL: Local<(f32, Option<f32>)> = Local::new((0.0, None));
/// The answer being typed; it waits here if the player leaves and comes back.
static DRAFT: Local<String> = Local::new(String::new());

/// Starts or stops typing; on Android that shows or hides the soft keyboard.
fn type_in(on: bool) {
    TYPING.with(|t| t.set(on));
    #[cfg(target_os = "android")]
    macroquad::miniquad::window::show_keyboard(on);
}

/// Clear the acknowledgement and hide the soft keyboard on every route out.
pub fn leave() {
    WRITTEN_AT.set(None);
    type_in(false);
}

/// Desktop testing: puts `text` on today's page as a draft, to shoot the Write back plate.
pub fn set_draft(text: String) {
    DRAFT.with(|d| *d.borrow_mut() = text);
}

/// Press the seed into a plum wax seal as the last line of ink dries.
fn seed_seal(jw: &Jewels, sd: Vec2, m: f32, answered: bool, elapsed: f32, calm: bool) {
    let reveal = if answered { light::ease((elapsed - 0.52) / 0.46) } else { 0.0 };
    let stamp = if calm { 0.0 } else { jewel::loop_env(reveal) };
    let r = (16.0 + 3.5 * stamp) * m;
    if reveal > 0.0 {
        let at = sd + vec2(0.0, m);
        light::dot(at + vec2(0.8, 1.6) * m, r, fade(DIARY_INK, 0.24 * reveal));
        light::dot(at, r, fade(DIARY_INK, reveal));
        light::ring(at, r - 2.0 * m, 1.0 * m, fade(TOKEN_GOLD, 0.88 * reveal));
    }
    jw.glow(sd, (26.0 + 8.0 * stamp) * m, fade(GEMS[3], 0.25 + 0.35 * reveal));
    icon::draw(Icon::Seeds, sd, (28.0 + 6.0 * reveal + 4.0 * stamp) * m, WHITE);
    if reveal < 1.0 {
        draw_circle(sd.x, sd.y, 16.0 * m, SEAL_SHEEN.with_alpha(0.45 * (1.0 - reveal)));
    }
    // One fine stroke from the written reply to the seal, gone when the wax sets.
    if !calm && (0.35..0.98).contains(&elapsed) {
        let head = light::ease((elapsed - 0.35) / 0.45);
        let tail = light::ease((elapsed - 0.55) / 0.43);
        let pen = |u: f32| sd + vec2(-102.0 + 87.0 * u, -3.0 + (u * std::f32::consts::TAU).sin() * 4.0) * m;
        let points: Vec<_> = (0..=12).map(|i| pen(tail + (head - tail) * i as f32 / 12.0)).collect();
        light::ink(&points, fade(DIARY_INK, 0.65 * (1.0 - tail)), m);
    }
}

/// A reply made this visit goes Back after 2.15 s, unless a new unlock's card is waiting on the page.
fn written_back_done(written_here: bool, elapsed: f32, news_empty: bool) -> bool {
    written_here && elapsed >= 2.15 && news_empty
}

/// `day` is today (6am to 6am).
pub fn draw(kit: &Kit, me: &Bumbleina, save: &mut Save, lines: &Lines, day: u64) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let mut k = Mock::new();
    let m = k.m;
    // parts (#357): the header, today's page, the answer's button, then each earlier page
    stage::part(0, k.r(0.0, 0.0, 390.0, 80.0));
    let mut ev = header(jw, &k, "journal", true, None).then_some(Event::Back);

    // today's page of the diary you share: her question in her hand, your answer on the ruled lines under it
    let elapsed = WRITTEN_AT.get().map_or(f32::INFINITY, |at| (get_time() - at) as f32);
    let calm = motion::reduced();
    let my_ink = INK;
    let question = wrap(Style::SpeechLarge.px(20.0 * m), &me.fill(lines.ask(day)), 270.0 * m);
    let dy = 30.0 * (question.len() as f32 - 2.0).max(0.0);
    // while typing, a question of 3+ lines slides the page up so Write back clears the keyboard (top about y 506) (#657)
    if TYPING.get() {
        k.o.y -= (dy - 18.0).max(0.0) * m;
    }
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let page = k.r(24.0, 84.0, 342.0, 312.0 + dy);
    stage::part(1, page);
    rrect_fill(Rect::new(page.x + 3.0 * m, page.y + 6.0 * m, page.w, page.h), 12.0 * m, |_| SHADOW.with_alpha(0.5));
    rrect_fill(page, 12.0 * m, |t| mix(PAPER_TOP, PAPER_FOOT, t));
    draw_line(page.x + 34.0 * m, page.y + 10.0 * m, page.x + 34.0 * m, page.bottom() - 10.0 * m, 1.2 * m, GLOW_PINK.with_alpha(0.45)); // the margin
    let mut ry = page.y + (142.0 + dy) * m;
    while ry < page.bottom() - 14.0 * m {
        draw_line(page.x + 14.0 * m, ry, page.right() - 14.0 * m, ry, 0.8 * m, DIARY_RULE);
        ry += 30.0 * m;
    }
    // the ribbon bookmark hanging over the top edge, its tail notched
    let bm = page.right() - 58.0 * m;
    draw_rectangle(bm, page.y - 6.0 * m, 14.0 * m, 46.0 * m, PINK);
    draw_triangle(vec2(bm, page.y + 40.0 * m), vec2(bm + 14.0 * m, page.y + 40.0 * m), vec2(bm + 7.0 * m, page.y + 33.0 * m), PAPER_TOP);
    text(Style::Caption.px(12.0 * m).tint(DIARY_LABEL), "today", vec2(page.x + 46.0 * m, page.y + 30.0 * m), 0.0);
    for (i, l) in question.iter().enumerate() {
        text(Style::SpeechLarge.px(20.0 * m).tint(DIARY_INK), l, vec2(page.x + 46.0 * m, page.y + (62.0 + 30.0 * i as f32) * m), 0.0);
    }
    // the writing area is the whole ruled part: no box, and all of it is the tap target
    let field = Rect::new(page.x + 40.0 * m, page.y + (86.0 + dy) * m, page.w - 56.0 * m, 126.0 * m); // down past the third row's baseline (197)
    let text_lines = |s: &str| wrap(Style::Body.px(16.0 * m), s, field.w - 10.0 * m);
    let draft_lines = |s: &str| wrap_greedy(Style::Body.px(16.0 * m), s, field.w - 10.0 * m); // no widow rule: it wobbles as she types (#921)
    let row_y = |i: usize| page.y + (137.0 + dy + 30.0 * i as f32) * m;

    // the seed this page pays, pressed into its corner: under a paper wash until you write back
    let answered = !save.can_answer(day);
    let sd = vec2(page.right() - 34.0 * m, page.bottom() - 30.0 * m);
    seed_seal(jw, sd, m, answered, elapsed, calm);
    text(Style::Label.px(13.0 * m).tint(fade(my_ink, 0.7)), "+1", vec2(sd.x - 26.0 * m, sd.y + 5.0 * m), 0.5);

    if answered {
        // answered (or a clock set back): your answer stays on the lines, and her thanks is written back under it
        let said = save.page(day).map_or("", |p| p.answer.as_str());
        for (i, l) in text_lines(said).iter().take(3).enumerate() {
            text(Style::Body.px(16.0 * m).tint(my_ink), l, vec2(field.x + 6.0 * m, row_y(i)), 0.0);
        }
        // Wrap the complete reply first so letters never jump between ruled lines.
        let thanks = wrap(Style::Speech.px(16.0 * m), &me.fill(lines.thanks(day)), 250.0 * m);
        let progress = light::ease(elapsed / 0.62);
        let count: usize = thanks.iter().take(2).map(|line| line.chars().count()).sum();
        let mut remaining = if calm { count } else { (count as f32 * progress).round() as usize };
        let ink = fade(DIARY_INK, if calm { progress } else { 1.0 });
        for (i, line) in thanks.iter().take(2).enumerate() {
            let end = line.char_indices().nth(remaining).map_or(line.len(), |(byte, _)| byte);
            text(Style::Speech.px(16.0 * m).tint(ink), &line[..end], vec2(field.x + 6.0 * m, row_y(3 + i)), 0.0);
            remaining = remaining.saturating_sub(line.chars().count());
        }
        // Keep a new unlock's card on the page. Reopening an old entry never starts an exit.
        if written_back_done(WRITTEN_AT.get().is_some(), elapsed, save.news().is_empty()) {
            ev = Some(Event::Back);
        }
    } else {
        let typing = TYPING.get();
        let draft = DRAFT.with(|d| {
            let mut d = d.borrow_mut();
            if typing {
                // up to three ruled lines
                if create::keys_into(&mut d, |t| draft_lines(t).len() <= 3) {
                    type_in(false);
                }
            } else {
                while get_char_pressed().is_some() {}
            }
            d.clone()
        });
        let shown = draft_lines(&draft);
        for (i, l) in shown.iter().enumerate() {
            text(Style::Body.px(16.0 * m).tint(my_ink), l, vec2(field.x + 6.0 * m, row_y(i)), 0.0);
        }
        if draft.is_empty() && !typing {
            text(Style::Body.px(16.0 * m).tint(fade(my_ink, 0.35)), "tap to write back", vec2(field.x + 6.0 * m, row_y(0)), 0.0);
        }
        let last = shown.last().map_or("", String::as_str);
        let space = if draft.ends_with(' ') { measure(Style::Body.px(16.0 * m), " ") } else { 0.0 };
        let caret = vec2(field.x + 8.0 * m + measure(Style::Body.px(16.0 * m), last) + space, row_y(shown.len().saturating_sub(1)));
        let field_tap = TextField::new(field, typing, caret, 16.0 * m).ink(my_ink).draw().tapped;
        let ready = !draft.trim().is_empty();
        let answer = k.r(36.0, 420.0 + dy, 318.0, 62.0);
        stage::part(2, answer);
        // the plate only appears once there's ink on the page
        let write = ready && Plate::new(answer, "write back", Gem::VIOLET).draw(jw).tapped;
        if field_tap {
            type_in(true);
        } else if write {
            if save.answer(lines, day, &draft).is_some() {
                store.write(save);
                DRAFT.with(|d| d.borrow_mut().clear());
                type_in(false);
                WRITTEN_AT.set(Some(get_time()));
            }
        } else if Link::new("not today", vec2(x(195.0), answer.bottom() + 22.0 * m), 14.0 * m, 0.5).draw().tapped {
            save.journal_declined = Some(day);
            store.write(save);
            ev = Some(Event::Back);
        } else if pressed() && typing {
            ui::control::claim_press();
            type_in(false);
        }
    }
    if ev.is_some() {
        type_in(false);
    }

    let card = answered && !save.news().is_empty();
    if card {
        let at = |v: f32| v + dy;
        let (label, go) = super::focus_done::level_up(save.news(), save.research.built(coven_meta::research::Study::BarnPlans), &k, k.r(50.0, at(414.0), 290.0, 0.0), k.p(195.0, at(380.0)));
        if Plate::new(k.r(36.0, at(520.0), 318.0, 62.0), &label, Gem::VIOLET).draw(jw).tapped {
            save.told_news();
            store.write(save);
            ev = go.or(Some(Event::Back));
        }
    }
    let (cx, top) = (x(195.0), y(if card { 600.0 } else if answered { 422.0 } else { 530.0 } + dy));
    stage::part(3, Rect::new(x(16.0), top - 10.0 * m, 358.0 * m, 20.0 * m));
    let lw = measure(Style::SectionLabel.px(14.0 * m), "earlier pages");
    text(Style::SectionLabel.px(14.0 * m).tint(LABEL), "earlier pages", vec2(cx, top + 5.0 * m), 0.5);
    draw_line(x(16.0), top, cx - lw / 2.0 - 10.0 * m, top, 1.0 * m, fade(SILVER, 0.5));
    draw_line(cx + lw / 2.0 + 10.0 * m, top, x(374.0), top, 1.0 * m, fade(SILVER, 0.5));
    let earlier: Vec<_> = save.journal.iter().rev().filter(|p| p.day != day).collect();
    if earlier.is_empty() {
        text(Style::Label.px(13.0 * m).tint(fade(LABEL, 0.7)), "no pages yet", vec2(cx, top + 36.0 * m), 0.5); // under the divider, wherever it sits
        return ev;
    }

    // the pages, newest first, as ruled notebook pages that scroll by wheel or drag
    let (area_top, area_bot) = (top + 16.0 * m, y(844.0).max(screen_height()));
    let iw = (358.0 - 16.0 - 22.0 - 14.0) * m; // card inner width less the 22 margin indent and a 14 right pad (#607)
    let pages: Vec<(Vec<String>, Vec<String>)> = earlier
        .iter()
        .map(|p| (wrap(Style::Speech.px(13.0 * m), &format!("{} · {}", p.date(), me.fill(&p.question)), iw), wrap(Style::Body.px(15.0 * m), &p.answer, iw)))
        .collect();
    let height = |p: &(Vec<String>, Vec<String>)| 20.0 + 26.0 * (p.0.len() + p.1.len()) as f32;
    let total: f32 = pages.iter().map(|p| height(p) + 10.0).sum();
    let (mut scroll, mut drag) = SCROLL.get();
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
    for (n, p) in pages.iter().enumerate() {
        let r = Rect::new(x(16.0), py, 358.0 * m, height(p) * m);
        stage::part(4 + n.min(3), r);
        py += r.h + 10.0 * m;
        // pages fade out as they scroll past the top of the list
        let a = ((r.y - area_top) / (20.0 * m) + 1.0).clamp(0.0, 1.0);
        if a == 0.0 || r.y > area_bot {
            continue;
        }
        // the same diary paper, inset, with its margin and ruled lines
        let r = Rect::new(r.x + 8.0 * m, r.y, r.w - 16.0 * m, r.h);
        rrect_fill(Rect::new(r.x + 2.0 * m, r.y + 4.0 * m, r.w, r.h), 10.0 * m, |_| SHADOW.with_alpha(0.45 * a));
        rrect_fill(r, 10.0 * m, |t| fade(mix(PAPER_TOP, PAPER_FOOT, t), a));
        let mut ry = r.y + 36.0 * m;
        while ry < r.bottom() - 4.0 * m {
            draw_line(r.x + 6.0 * m, ry + 5.0 * m, r.right() - 6.0 * m, ry + 5.0 * m, 0.8 * m, fade(DIARY_RULE, a));
            ry += 26.0 * m;
        }
        draw_line(r.x + 14.0 * m, r.y + 8.0 * m, r.x + 14.0 * m, r.bottom() - 8.0 * m, 1.2 * m, GLOW_PINK.with_alpha(0.45 * a));
        let mut ly = r.y + 28.0 * m;
        for l in &p.0 {
            text(Style::Speech.px(13.0 * m).tint(fade(DIARY_INK, a)), l, vec2(r.x + 22.0 * m, ly), 0.0);
            ly += 26.0 * m;
        }
        for l in &p.1 {
            text(Style::Body.px(15.0 * m).tint(fade(my_ink, a)), l, vec2(r.x + 22.0 * m, ly), 0.0);
            ly += 26.0 * m;
        }
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::written_back_done;

    #[test]
    fn write_back_holds_then_leaves() {
        let _serial = crate::ui::local::serial();
        assert!(!written_back_done(true, 2.14, true), "no Back before 2.15 s");
        assert!(written_back_done(true, 2.15, true), "Back after it");
        assert!(!written_back_done(true, 9.0, false), "held while news is waiting");
        assert!(!written_back_done(false, f32::INFINITY, true), "an old page never exits");
    }
}
