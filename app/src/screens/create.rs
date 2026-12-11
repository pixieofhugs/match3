//! "Create": name, pronouns, title, hair and outfit, on first run or from Settings (`editing`).
//! `me` is the draft; Meet saves it to `save`, paying the starter gift the first time only.
use super::*;
use coven_meta::copy::{Bumbleina, Pronouns, Title};
use coven_meta::Save;
use std::cell::Cell;

thread_local! {
    /// The field being typed in: 0 name, 1-3 custom they/them/their.
    static TYPING: Cell<Option<usize>> = const { Cell::new(None) };
}
const TITLES: [Title; 4] = [Title::Princess, Title::Prince, Title::Royal, Title::None];
const BLANKS: [&str; 4] = ["Bumbleina", "they", "them", "their"];
thread_local! {
    /// Seconds until a held Backspace deletes again.
    static REPEAT: Cell<f32> = const { Cell::new(0.0) };
}

/// Deletes one whole character: joiners, variation selectors, skin tones, keycaps, tags and combining marks go with it, and a flag takes both its letters.
// shortcut: a flag is paired from the right, so an odd run of regional indicators splits wrongly; fine for typed names.
fn pop_glyph(s: &mut String) {
    let ri = |c: char| matches!(c, '\u{1f1e6}'..='\u{1f1ff}');
    while let Some(c) = s.pop() {
        if ri(c) {
            if s.chars().rev().take_while(|&c| ri(c)).count() % 2 == 1 {
                s.pop();
            }
            break;
        }
        let tail = matches!(c, '\u{fe0f}' | '\u{200d}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{20e3}' | '\u{e0020}'..='\u{e007f}' | '\u{300}'..='\u{36f}' | '\u{20d0}'..='\u{20ff}');
        if !tail && !s.ends_with('\u{200d}') {
            break;
        }
    }
}

#[test]
fn backspace_deletes_whole_glyphs() {
    for (src, left) in [
        ("a👍🏽", "a"),
        ("a❤️", "a"),
        ("a👨‍👩‍👧", "a"),
        ("a🇺🇸", "a"),
        ("a1️⃣", "a"),
        ("ae\u{301}", "a"),
        ("a🏴\u{e0067}\u{e0062}\u{e007f}", "a"),
        ("ab", "a"),
    ] {
        let mut t = src.to_string();
        pop_glyph(&mut t);
        assert_eq!(t, left, "{src:?}");
    }
}

fn field(me: &mut Bumbleina, i: usize) -> &mut String {
    match i {
        0 => &mut me.name,
        1 => &mut me.pronouns.they,
        2 => &mut me.pronouns.them,
        _ => &mut me.pronouns.their,
    }
}

/// Starts or stops typing; on Android that shows or hides the soft keyboard.
fn type_in(f: Option<usize>) {
    TYPING.with(|t| t.set(f));
    #[cfg(target_os = "android")]
    macroquad::miniquad::window::show_keyboard(f.is_some());
}

/// Types the keys pressed this frame into the open field, or drops them when none is open.
fn typing(me: &mut Bumbleina) {
    let Some(f) = TYPING.with(Cell::get) else {
        while get_char_pressed().is_some() {}
        return;
    };
    let m = Mock::new().m;
    // name: inside the box; a pronoun: 8 characters
    let fits = |t: &str| t.chars().count() <= 16 && if f == 0 { text_w(SCRIPT, t, 19.0 * m) <= 316.0 * m } else { t.chars().count() <= 8 };
    if keys_into(field(me, f), fits) {
        type_in(None);
    }
}

/// Types this frame's keys into `s`, keeping each character `fits` allows; a held Backspace repeats. True on Enter.
pub(super) fn keys_into(s: &mut String, fits: impl Fn(&str) -> bool) -> bool {
    while let Some(c) = get_char_pressed() {
        if !c.is_control() && fits(&format!("{s}{c}")) {
            s.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        pop_glyph(s);
        REPEAT.with(|r| r.set(0.4));
    } else if is_key_down(KeyCode::Backspace) {
        let t = REPEAT.with(Cell::get) - get_frame_time();
        if t <= 0.0 {
            pop_glyph(s);
        }
        REPEAT.with(|r| r.set(if t <= 0.0 { 0.05 } else { t }));
    }
    is_key_pressed(KeyCode::Enter)
}

pub fn draw(me: &mut Bumbleina, editing: bool, save: &mut Save, store: &crate::store::Store, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    typing(me);
    let typing_in = TYPING.with(Cell::get);
    let mut ev = None;
    let mut hit_field = false;

    if editing {
        let back = k.p(40.0, 38.0);
        icon_btn(back, 24.0 * m, m);
        glyph(Glyph::Back, back, 22.0 * m, SV);
        if tapped(round_hit(back, 24.0 * m)) {
            type_in(None);
            ev = Some(Event::Back);
        }
    }
    // step 1 of 3: full moon, half, new (first run only)
    let my = y(22.0);
    for (i, lit) in [1.0, 0.5, 0.0].into_iter().enumerate().filter(|_| !editing) {
        let c = vec2(x(139.0 + 56.0 * i as f32), my);
        if lit == 1.0 {
            jw.glow(c, 14.0 * m, fade(LAVENDER, 0.8));
            draw_circle(c.x, c.y, 7.0 * m, TITLE);
        } else if lit == 0.5 {
            draw_rectangle(c.x - 6.0 * m, c.y - 4.0 * m, 6.0 * m, 8.0 * m, TITLE);
            draw_circle(c.x - 2.0 * m, c.y, 5.0 * m, TITLE);
        }
        draw_circle_lines(c.x, c.y, 6.25 * m, 1.5 * m, SV);
        if i < 2 {
            draw_line(c.x + 17.0 * m, my, c.x + 39.0 * m, my, 1.5 * m, fade(SV, 0.5));
        }
    }
    heading(if editing { "your star child" } else { "a star child appears" }, k.p(195.0, 60.0), 22.0 * m, 0.5);
    arch(jw, k.r(133.0, 78.0, 124.0, 180.0), m);
    bee.draw(k.p(195.0, 254.0), 166.0 * m, now, false);
    twinkle(jw, k.p(132.0, 110.0), 24.0 * m, now, 0.0);
    twinkle(jw, k.p(266.0, 206.0), 16.0 * m, now, 1.0);

    // a text box; empty shows its blank faded, the open one has a blinking caret
    let text_box = |me: &mut Bumbleina, i: usize, r: Rect, face: usize, size: f32, rad: f32| {
        sv(r, rad * m, m);
        let s = field(me, i).clone();
        let (shown, col) = if s.is_empty() { (BLANKS[i], fade(LBL, 0.6)) } else { (s.as_str(), WHITE) };
        let (cx, align) = if i == 0 { (r.x + 18.0 * m, 0.0) } else { (r.center().x, 0.5) };
        let base = r.center().y + size * 0.35 * m;
        text_a(face, shown, cx, base, size * m, col, align);
        if typing_in == Some(i) {
            outline(&rrect_points(grow(r, 4.5 * m), (rad + 4.5) * m), 1.5 * m, hex(0xf2d36b));
            if (now * 2.0).fract() < 0.5 {
                let end = cx + text_w(face, &s, size * m) * (1.0 - align);
                draw_line(end + 2.0 * m, base - size * 0.8 * m, end + 2.0 * m, base + 3.0 * m, 1.5 * m, WHITE);
            }
        }
        let hit = tapped(r);
        if hit {
            type_in(Some(i));
        }
        hit
    };

    text_a(BODY, &me.cleaned().fill("{their} name"), x(16.0), y(282.0), 13.0 * m, LBL, 0.0);
    hit_field |= text_box(me, 0, k.r(16.0, 294.0, 358.0, 48.0), SCRIPT, 19.0, 14.0);

    // pronouns: three presets or a custom set (typed they/them/their plus a plural switch), which moves the rows below down
    let presets = [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them()];
    let custom = !presets.contains(&me.pronouns) || matches!(typing_in, Some(1..=3));
    text_a(BODY, "pronouns", x(16.0), y(366.0), 13.0 * m, LBL, 0.0);
    sv(k.r(16.0, 376.0, 358.0, 56.0), 28.0 * m, m);
    let on = if custom { 3 } else { presets.iter().position(|p| *p == me.pronouns).unwrap_or(3) };
    for (i, opt) in presets.iter().map(|p| p.they.as_str()).chain(["custom"]).enumerate() {
        let r = k.r(20.0 + i as f32 * 88.5, 384.0, 84.5, 40.0);
        tab(r, opt, i == on, m, 1.0);
        if tapped(r) {
            if i < 3 {
                me.pronouns = presets[i].clone();
            } else if !custom {
                me.pronouns = Pronouns::custom("", "", "", false);
                hit_field = true;
                type_in(Some(1));
            }
        }
    }
    let dy = if custom { 56.0 } else { 0.0 };
    if custom {
        for i in 1..4 {
            hit_field |= text_box(me, i, k.r(16.0 + (i - 1) as f32 * 90.5, 444.0, 84.5, 42.0), BODY, 15.0, 21.0);
        }
        let r = k.r(287.5, 444.0, 86.5, 42.0);
        sv(r, 21.0 * m, m);
        tab(grow(r, -3.0 * m), "plural", me.pronouns.plural, m, 1.0);
        if tapped(r) {
            me.pronouns.plural = !me.pronouns.plural;
        }
    }

    text_a(BODY, "title", x(16.0), y(454.0 + dy), 13.0 * m, LBL, 0.0);
    sv(k.r(16.0, 464.0 + dy, 358.0, 56.0), 28.0 * m, m);
    for (i, opt) in ["Princess", "Prince", "Royal", "none"].into_iter().enumerate() {
        let r = k.r(20.0 + i as f32 * 88.5, 472.0 + dy, 84.5, 40.0);
        tab(r, opt, me.title == TITLES[i], m, 1.0);
        if tapped(r) {
            me.title = TITLES[i];
        }
    }

    text_a(BODY, "outfit", x(16.0), y(542.0 + dy), 13.0 * m, LBL, 0.0);
    for (i, (gem, label)) in [(0u8, "star dress"), (3, "overalls"), (4, "prince coat")].into_iter().enumerate() {
        let r = k.r(16.0 + i as f32 * 123.3, 552.0 + dy, 111.3, 70.0);
        let on = me.outfit as usize == i;
        if on {
            jw.glow(r.center(), 80.0 * m, fade(hex(0xf2d36b), 0.35));
        }
        sv(r, 16.0 * m, m);
        if on {
            outline(&rrect_points(grow(r, 4.5 * m), 20.5 * m), 1.5 * m, hex(0xf2d36b));
        }
        jw.draw(gem, vec2(r.center().x, r.y + 24.0 * m), 9.0 * m, now, 5500 + i as u32, Pose::default());
        text_in(BODY, label, r.center().x, r.y + 52.0 * m, 13.0 * m, SV);
        if tapped(r) {
            me.outfit = i as u8; // main.rs dresses the rig from this
        }
    }

    // hair: the index is saved, but there is one hairstyle in the art so far
    text_a(BODY, "hair", x(16.0), y(644.0 + dy), 13.0 * m, LBL, 0.0);
    text_a(BODY, "art coming soon", x(374.0), y(644.0 + dy), 13.0 * m, fade(LBL, 0.6), 1.0);
    sv(k.r(16.0, 654.0 + dy, 358.0, 52.0), 26.0 * m, m);
    for i in 0..3 {
        let r = k.r(20.0 + i as f32 * 118.0, 660.0 + dy, 114.0, 40.0);
        tab(r, &format!("style {}", i + 1), me.hairstyle as usize == i, m, 1.0);
        if tapped(r) {
            me.hairstyle = i as u8;
        }
    }

    let meet = k.r(16.0, 772.0, 358.0, 56.0);
    pill_button(meet, "", true, m, now);
    let label = me.cleaned().fill(if editing { "Save" } else { "Meet {title} {name}" });
    let size = (18.0 * m).min(18.0 * m * (meet.w - 48.0 * m) / text_w(DECO, &label, 18.0 * m)); // shrink to fit the pill
    let c = meet.center();
    text_in(DECO, &label, c.x, c.y + size * 0.4 + 2.0 * m, size, hex(0x7a1e4a));
    text_in(DECO, &label, c.x, c.y + size * 0.4, size, WHITE);
    if tapped(meet) {
        type_in(None);
        *me = me.cleaned();
        let gift = save.meet(me.clone());
        store.write(save);
        ev = Some(Event::Meet { gift });
    } else if is_mouse_button_pressed(MouseButton::Left) && !hit_field && typing_in.is_some() {
        type_in(None);
    }
    ev
}
