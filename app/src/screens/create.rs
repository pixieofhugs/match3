//! "Create": name, title (which sets her pronouns), outfit and handwriting, from Settings. First launch meets her in the story (onboard.rs),
//! which types with the helpers here. `me` is the draft; Save meets her (`Save::meet`).
use crate::frame::Kit;
use super::*;
use coven_meta::copy::{Bumbleina, Title};
use coven_meta::Save;

/// The screen's own state, owned by main and handed in each frame (#1722). Onboard's Who beat types with it too.
#[derive(Default)]
pub struct CreateUi {
    /// The field being typed in: 0 the name.
    pub(super) typing: Option<usize>,
    /// Seconds until a held Backspace deletes again.
    repeat: f32,
}

pub(super) const TITLES: [Title; 4] = [Title::Princess, Title::Prince, Title::Royal, Title::None];
pub(super) const BLANK: &str = "Bumbleina";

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

/// Starts or stops typing; on Android that shows or hides the soft keyboard.
pub(super) fn type_in(ui: &mut CreateUi, f: Option<usize>) {
    ui.typing = f;
    #[cfg(target_os = "android")]
    macroquad::miniquad::window::show_keyboard(f.is_some());
}

/// Types the keys pressed this frame into the open field, or drops them when none is open.
pub(super) fn typing(ui: &mut CreateUi, me: &mut Bumbleina) {
    if ui.typing.is_none() {
        while get_char_pressed().is_some() {}
        return;
    }
    let m = Mock::new().m;
    let fits = |t: &str| t.chars().count() <= 16 && measure(Style::Body.px(17.0 * m), t) <= 316.0 * m;
    if keys_into(&mut me.name, &mut ui.repeat, fits) {
        type_in(ui, None);
    }
}

/// Types this frame's keys into `s`, keeping each character `fits` allows; a held Backspace repeats, `repeat` the seconds to its next delete. True on Enter.
pub(super) fn keys_into(s: &mut String, repeat: &mut f32, fits: impl Fn(&str) -> bool) -> bool {
    while let Some(c) = get_char_pressed() {
        if !c.is_control() && fits(&format!("{s}{c}")) {
            s.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        pop_glyph(s);
        *repeat = 0.4;
    } else if is_key_down(KeyCode::Backspace) {
        let t = *repeat - get_frame_time();
        if t <= 0.0 {
            pop_glyph(s);
        }
        *repeat = if t <= 0.0 { 0.05 } else { t };
    }
    is_key_pressed(KeyCode::Enter)
}

/// The first meet picks any outfit freely (#913); after that only what she owns, the rest from the moth tailor.
fn can_pick(save: &Save, i: u8) -> bool {
    save.bumbleina.is_none() || save.owns_outfit(i)
}

#[test]
fn reopened_create_cannot_grant_an_unowned_outfit() {
    let mut save = Save::new();
    assert!((0..3).all(|i| can_pick(&save, i)), "the first meet picks freely");
    save.meet(Bumbleina { worn: Some(1), ..Default::default() });
    assert_eq!([0, 1, 2].map(|i| can_pick(&save, i)), [false, true, false]);
    save.meet(Bumbleina { worn: Some(2), ..Default::default() }); // even if a draft slipped through
    assert!(!save.owns_outfit(2), "wearing is not owning");
}

pub fn draw(kit: &Kit, ui: &mut CreateUi, me: &mut Bumbleina, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    typing(ui, me);
    let typing_in = ui.typing;
    let mut ev = None;
    let mut hit_field = false;

    if header(jw, &k, "your starling", true, None) {
        type_in(ui, None);
        ev = Some(Event::Back);
    }
    arch(jw, k.r(133.0, 78.0, 124.0, 180.0), m);
    chibi::draw(bee, chibi::Act::Create, k.r(133.0, 88.0, 124.0, 166.0));

    // the name box: empty shows its blank faded, the open one has a blinking caret
    let mut name_field = |me: &Bumbleina, r: Rect| {
        let pen = Style::Body.px(17.0 * m);
        let (shown, col) = if me.name.is_empty() { (BLANK, fade(LABEL, 0.6)) } else { (me.name.as_str(), WHITE) };
        let cx = r.x + 18.0 * m;
        let base = r.center().y + pen.mid();
        let field = TextField::new(r, typing_in == Some(0), vec2(cx + measure(pen, &me.name) + 2.0 * m, base), pen.size).boxed(14.0 * m);
        field.back();
        text(pen.tint(col), shown, vec2(cx, base), 0.0);
        let hit = field.draw().tapped;
        if hit {
            type_in(ui, Some(0));
        }
        hit
    };

    text(Style::Label.px(13.0 * m).tint(LABEL), &me.cleaned().fill("{their} name"), vec2(x(16.0), y(282.0)), 0.0);
    hit_field |= name_field(me, k.r(16.0, 294.0, 358.0, 48.0));

    // the title is the pronoun pick (#809): her art follows it until an outfit is worn
    text(Style::Label.px(13.0 * m).tint(LABEL), "title", vec2(x(16.0), y(366.0)), 0.0);
    let on = TITLES.iter().position(|t| *t == me.title).unwrap_or(usize::MAX);
    if let Some(i) = Segmented::new(k.r(16.0, 376.0, 358.0, 56.0), &["princess", "prince", "royal", "none"], on).draw() {
        (me.title, me.pronouns) = (TITLES[i], TITLES[i].pronouns());
    }

    text(Style::Label.px(13.0 * m).tint(LABEL), "outfit", vec2(x(16.0), y(454.0)), 0.0);
    for (i, (gem, label)) in [(0u8, "star dress"), (3, "overalls"), (4, "prince coat")].into_iter().enumerate() {
        let card = |r: Rect, _on: bool| {
            sv(r, 16.0 * m, m);
            jw.draw(gem, vec2(r.center().x, r.y + 24.0 * m), 9.0 * m, now, 5500 + i as u32, Pose::default());
            text(Style::Label.px(13.0 * m).tint(SILVER), label, vec2(r.center().x, r.y + 52.0 * m), 0.5);
        };
        let tile = Tile::new(k.r(16.0 + i as f32 * 123.3, 464.0, 111.3, 70.0), me.outfit as usize == i);
        let tile = if can_pick(save, i as u8) { tile } else { tile.state(State::Disabled { why: super::moth::outfit_hint(save) }) };
        if tile.draw(jw, &card).tapped {
            (me.worn, me.outfit) = (Some(i as u8), i as u8); // the chibi art comes from `chibi::Art::worn(&me)`
        }
    }

    // her handwriting (#647): each tag says hello in its own hand; her lines follow the pick live
    text(Style::Label.px(13.0 * m).tint(LABEL), "handwriting", vec2(x(16.0), y(556.0)), 0.0);
    // a short fixed sample: her name is in the field above, and a long one would overlap the tags
    if let Some(i) = control::hand_tags(jw, &k, 568.0, &["hi!"; crate::ui::text::HANDS], me.hand as usize) {
        me.hand = i as u8;
    }

    if Plate::new(k.r(16.0, 772.0, 358.0, 56.0), "save", Gem::VIOLET).draw(jw).tapped {
        type_in(ui, None);
        *me = me.cleaned();
        save.meet(me.clone());
        *me = save.bumbleina.clone().unwrap_or_default(); // the draft takes what meet kept (her starter outfit)
        store.write(save);
        ev = Some(Event::Meet);
    } else if is_mouse_button_pressed(MouseButton::Left) && !hit_field && typing_in.is_some() {
        control::claim_press();
        type_in(ui, None);
    }
    ev
}
