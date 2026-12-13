//! The font family and its text styles (#401). Every string the game draws goes through here: a guard test
//! (`app/tests/text_only_in_kit.rs`) fails on a raw font call anywhere else, so changing a face is one `FAMILY` line.
//! A `Style` is a role (a title, a ribbon, a caption); it sets the face, the drop shadow, the colour and the size,
//! and a caller may override the last two with `.px(size)` and `.tint(colour)`.
use crate::stage::draw_text_ex;
use crate::ui::icon::{self, Icon};
use crate::ui::theme::*;
use macroquad::prelude::*;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Cinzel Decorative: titles, ribbons, big numbers.
    Display,
    /// Mystery Quest: everything else.
    Body,
    /// Pacifico: anything Bumbleina says or writes.
    Voice,
}

/// Each face's font file, in `Face` order. Changing a face is one line here.
const FAMILY: [&[u8]; 3] = [
    include_bytes!("../../fonts/CinzelDecorative-Bold.ttf"),
    include_bytes!("../../fonts/MysteryQuest-Regular.ttf"),
    include_bytes!("../../fonts/Pacifico.ttf"),
];

/// What centring needs from a face, read from the font when it loads.
#[derive(Clone, Copy)]
struct Metrics {
    /// The height of a capital, per px of font size.
    cap: f32,
}

thread_local! {
    static FONTS: RefCell<Vec<(Font, Metrics)>> = const { RefCell::new(Vec::new()) };
}

/// Loads the family. `body_swap` (desktop testing) loads the Body face from Pacifico's file, to see that every Body
/// string follows `FAMILY`.
pub fn load(body_swap: bool) {
    let fonts = (0..FAMILY.len())
        .map(|i| {
            let bytes = if body_swap && i == Face::Body as usize { FAMILY[Face::Voice as usize] } else { FAMILY[i] };
            // #647 prototype: SIGILS_FONT_{TITLE,BODY,VOICE}=<ttf path> try another face
            let env = ["SIGILS_FONT_TITLE", "SIGILS_FONT_BODY", "SIGILS_FONT_VOICE"][i];
            let file = std::env::var(env).ok().and_then(|p| std::fs::read(p).ok());
            let font = load_ttf_font_from_bytes(file.as_deref().unwrap_or(bytes)).expect("bundled font");
            let cap = measure_text("H", Some(&font), 100, 1.0).offset_y / 100.0;
            (font, Metrics { cap })
        })
        .collect();
    FONTS.with(|f| *f.borrow_mut() = fonts);
}

/// A drop shadow: a darker copy of the text drawn first, just below it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop {
    None,
    /// The `.title` drop: frame-outline dark, a twelfth of the size down.
    Night,
    /// Ribbon and pink-button text: `PINK_DROP`, this many mockup px down.
    Pink(f32),
    /// On light mana: `MANA_INK`, this many mockup px down.
    Mana(f32),
    /// A soft shadow down and a little right, at 60% of the text's alpha (the galleries', a pendant's mark).
    Soft,
}

/// The roles text plays. `spec` gives each its face, drop, colour and default size (mockup px).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    ScreenTitle,
    PopupTitle,
    /// A card's or an item's name in Cinzel, without the title's drop.
    Heading,
    SectionLabel,
    Label,
    Caption,
    /// Badges, counts and tiny labels under things.
    Small,
    Body,
    Button,
    ButtonSmall,
    Ribbon,
    Tab,
    CharmLabel,
    Speech,
    SpeechLarge,
    Number,
    BigNumber,
    /// The desktop galleries' and editor's labels.
    Gallery,
}

pub struct Spec {
    pub face: Face,
    pub drop: Drop,
    pub col: Color,
    pub size: f32,
}

impl Style {
    pub const ALL: [Style; 18] = [
        Style::ScreenTitle,
        Style::PopupTitle,
        Style::Heading,
        Style::SectionLabel,
        Style::Label,
        Style::Caption,
        Style::Small,
        Style::Body,
        Style::Button,
        Style::ButtonSmall,
        Style::Ribbon,
        Style::Tab,
        Style::CharmLabel,
        Style::Speech,
        Style::SpeechLarge,
        Style::Number,
        Style::BigNumber,
        Style::Gallery,
    ];
    pub const fn spec(self) -> Spec {
        use Face::*;
        let (face, drop, col, size) = match self {
            Style::ScreenTitle => (Display, Drop::Night, TITLE, 24.0),
            Style::PopupTitle => (Display, Drop::Night, TITLE, 32.0),
            Style::Heading => (Display, Drop::None, TITLE, 21.0),
            Style::SectionLabel => (Display, Drop::None, SILVER, 13.0),
            Style::Label => (Body, Drop::None, LABEL, 13.0),
            Style::Caption => (Body, Drop::None, LABEL, 12.0),
            Style::Small => (Body, Drop::None, LABEL, 11.0),
            Style::Body => (Body, Drop::None, SILVER, 14.0),
            Style::Button => (Display, Drop::Pink(2.0), WHITE, 18.0),
            Style::ButtonSmall => (Body, Drop::Pink(1.0), WHITE, 14.0),
            Style::Ribbon => (Display, Drop::Pink(2.0), WHITE, 20.0),
            Style::Tab => (Body, Drop::Pink(1.0), WHITE, 15.0),
            Style::CharmLabel => (Body, Drop::None, SILVER, 14.0),
            Style::Speech => (Voice, Drop::None, BLUSH, 14.0),
            Style::SpeechLarge => (Voice, Drop::None, BLUSH, 20.0),
            Style::Number => (Display, Drop::None, SILVER, 18.0),
            Style::BigNumber => (Display, Drop::None, CREAM, 30.0),
            Style::Gallery => (Body, Drop::Soft, LABEL, 14.0),
        };
        Spec { face, drop, col, size }
    }
    /// This style at `size` screen px.
    pub fn px(self, size: f32) -> Pen {
        Pen::from(self).px(size)
    }
    /// This style in `col`.
    pub fn tint(self, col: Color) -> Pen {
        Pen::from(self).tint(col)
    }
    /// This style, shrunk to fit `s` in `w`.
    pub fn fit(self, s: &str, w: f32) -> Pen {
        Pen::from(self).fit(s, w)
    }
}

/// A style ready to draw: its size in screen px and its colours.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pen {
    face: Face,
    pub size: f32,
    col: Color,
    drop: Drop,
    /// The drop's colour, when not the drop's own.
    drop_col: Option<Color>,
    /// Drawn lowercase (a Display pen moved to Body by the #647 rules).
    lower: bool,
}

/// #647 prototype (design-type only): the type rules. One ladder per face (mock px); Cinzel 13 (short caps labels) or 18+,
/// never under 13 (it becomes Mystery Quest), Mystery Quest never under 13, Pacifico 15 or 20. `down` snaps to the step at or below.
fn rule(face: Face, px: f32, down: bool) -> (Face, f32, bool) {
    let m = crate::Mock::new().m;
    let s = px / m;
    let snap = |steps: &[f32]| -> f32 {
        let f = if down { steps.iter().rev().find(|&&x| x <= s + 0.01).copied().unwrap_or(steps[0]) } else { *steps.iter().min_by(|a, b| (*a - s).abs().total_cmp(&(*b - s).abs())).unwrap() };
        f * m
    };
    match face {
        Face::Display if s < 12.5 => (Face::Body, snap(&[13.0, 15.0, 17.0]), true),
        Face::Display if s > 34.0 => (face, px, false),
        Face::Display => (face, snap(&[13.0, 18.0, 24.0, 32.0]), false),
        Face::Body if s > 19.0 => (face, px, false),
        Face::Body => (face, snap(&[13.0, 15.0, 17.0]), false),
        Face::Voice if s > 22.0 => (face, px, false),
        Face::Voice => (face, snap(&[15.0, 20.0]), false),
    }
}

impl From<Style> for Pen {
    fn from(s: Style) -> Pen {
        let sp = s.spec();
        let (face, size, lower) = rule(sp.face, sp.size * crate::Mock::new().m, false);
        Pen { face, size, col: sp.col, drop: sp.drop, drop_col: None, lower }
    }
}

impl Pen {
    pub fn px(self, size: f32) -> Pen {
        self.sized(size, false)
    }
    fn sized(self, size: f32, down: bool) -> Pen {
        let face = if self.lower { Face::Display } else { self.face };
        let (face, size, lower) = rule(face, size, down);
        Pen { face, size, lower, ..self }
    }
    pub fn tint(self, col: Color) -> Pen {
        Pen { col, ..self }
    }
    pub fn drop(self, drop: Drop) -> Pen {
        Pen { drop, ..self }
    }
    /// The drop in `col` (a ribbon darkening with its banner).
    pub fn drop_tint(self, col: Color) -> Pen {
        Pen { drop_col: Some(col), ..self }
    }
    /// Shrunk, never grown, so `s` fits `w` on one line.
    pub fn fit(self, s: &str, w: f32) -> Pen {
        self.sized(self.size.min(self.size * w / measure(self, s).max(1.0)), true)
    }
    /// How far the baseline sits below the line's middle, from the face's cap height.
    pub fn mid(self) -> f32 {
        FONTS.with(|f| f.borrow()[self.face as usize].1.cap) * self.size / 2.0
    }
}

/// The two symbols the faces lack, drawn instead: (char, advance per px of size).
const SYMBOLS: [(char, f32); 2] = [('\u{2728}', 1.1), ('\u{2713}', 0.6)];

fn symbol(c: char) -> Option<f32> {
    SYMBOLS.iter().find(|s| s.0 == c).map(|s| s.1)
}

/// `s` cut into runs of text and the symbols between them.
fn runs(s: &str) -> Vec<(&str, Option<char>)> {
    let mut out = vec![];
    let mut start = 0;
    for (i, c) in s.char_indices() {
        if symbol(c).is_some() {
            out.push((&s[start..i], Some(c)));
            start = i + c.len_utf8();
        }
    }
    out.push((&s[start..], None));
    out
}

fn raw_width(p: Pen, s: &str) -> f32 {
    FONTS.with(|f| measure_text(s, Some(&f.borrow()[p.face as usize].0), p.size as u16, 1.0).width)
}

/// The width of `s` in `p`.
pub fn measure(p: impl Into<Pen>, s: &str) -> f32 {
    let p = p.into();
    let low = if p.lower { s.to_lowercase() } else { String::new() };
    let s = if p.lower { low.as_str() } else { s };
    runs(s).iter().map(|&(t, c)| raw_width(p, t) + c.and_then(symbol).map_or(0.0, |a| a * p.size)).sum()
}

/// One line with its baseline at `at.y`, and its left edge (`align` 0), centre (0.5) or right edge (1) at `at.x`.
pub fn text(p: impl Into<Pen>, s: &str, at: Vec2, align: f32) {
    let p = p.into();
    let low = if p.lower { s.to_lowercase() } else { String::new() };
    let s = if p.lower { low.as_str() } else { s };
    let m = crate::Mock::new().m;
    let w = measure(p, s);
    let x = at.x + w * (0.5 - align) - w / 2.0;
    let under = |c: Color| p.drop_col.unwrap_or(c).with_alpha(p.drop_col.unwrap_or(c).a * p.col.a);
    match p.drop {
        Drop::None => {}
        Drop::Night => line(p, s, vec2(x, at.y + p.size / 12.0), under(OUTLINE)),
        Drop::Pink(dy) => line(p, s, vec2(x, at.y + dy * m), under(PINK_DROP)),
        Drop::Mana(dy) => line(p, s, vec2(x, at.y + dy * m), under(MANA_INK)),
        Drop::Soft => line(p, s, vec2(x + p.size * 0.03, at.y + p.size * 0.037), under(TEXT_SHADOW).with_alpha(0.6 * under(TEXT_SHADOW).a)),
    }
    line(p, s, vec2(x, at.y), p.col);
}

/// One line centred on `c` both ways (or `align`ed across), vertically by the face's cap height.
pub fn text_mid(p: impl Into<Pen>, s: &str, c: Vec2, align: f32) {
    let p = p.into();
    text(p, s, vec2(c.x, c.y + p.mid()), align);
}

/// `s` turned `deg` about `pivot`, its baseline-left at `local` (relative to `pivot`, before turning). No symbols.
pub fn text_turned(p: impl Into<Pen>, s: &str, pivot: Vec2, local: Vec2, deg: f32) {
    let p = p.into();
    let rot = deg.to_radians();
    let at = pivot + Vec2::from_angle(rot).rotate(local);
    FONTS.with(|f| {
        let f = f.borrow();
        draw_text_ex(s, at.x, at.y, TextParams { font: Some(&f[p.face as usize].0), font_size: p.size as u16, color: p.col, rotation: rot, ..Default::default() });
    });
}

/// The text and symbols of `s`, left edge at `at.x`, in one colour.
fn line(p: Pen, s: &str, at: Vec2, col: Color) {
    let mut x = at.x;
    FONTS.with(|f| {
        let f = f.borrow();
        let font = &f[p.face as usize].0;
        for (t, c) in runs(s) {
            if !t.is_empty() {
                // whole pixels: a thin "-" vanishes at some sub-pixel y (#81)
                draw_text_ex(t, x.round(), at.y.round(), TextParams { font: Some(font), font_size: p.size as u16, color: col, ..Default::default() });
                x += measure_text(t, Some(font), p.size as u16, 1.0).width;
            }
            if let Some(c) = c {
                let adv = symbol(c).unwrap_or(0.0) * p.size;
                draw_symbol(c, vec2(x + adv / 2.0, at.y), p.size, col);
                x += adv;
            }
        }
    });
}

/// ✨ is a sparkle and ✓ a stroked tick, centred at `c.x`, sitting on the baseline `c.y`.
fn draw_symbol(ch: char, c: Vec2, size: f32, col: Color) {
    if ch == '\u{2713}' {
        icon::draw(Icon::Tick, c - vec2(0.0, size / 3.0), size, col);
    } else {
        icon::draw(Icon::Sparkle, c - vec2(0.0, 0.3 * size), 1.1 * size, col);
    }
}

/// `s` broken into lines no wider than `w` at spaces; a word too long for a line is cut where it overflows.
pub fn wrap(p: impl Into<Pen>, s: &str, w: f32) -> Vec<String> {
    let p = p.into();
    wrap_by(s, w, &|t| measure(p, t))
}

pub(crate) fn wrap_by(s: &str, w: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let joined = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
        if width(&joined) <= w {
            *last = joined;
            continue;
        }
        if !last.is_empty() {
            lines.push(String::new());
        }
        for c in word.chars() {
            let last = lines.last_mut().unwrap();
            if !last.is_empty() && width(&format!("{last}{c}")) > w {
                lines.push(String::new());
            }
            lines.last_mut().unwrap().push(c);
        }
    }
    lines
}

/// `s` wrapped to `w`, shrinking 8% at a time (never below `min`) until it takes at most `max_lines`.
/// At `min` it stops shrinking and runs past `max_lines`. `width(s, size)` measures.
fn fit_lines(s: &str, w: f32, size: f32, min: f32, max_lines: usize, width: &dyn Fn(&str, f32) -> f32) -> (Vec<String>, f32) {
    let mut sz = size;
    loop {
        let lines = wrap_by(s, w, &|t| width(t, sz));
        if lines.len() <= max_lines || sz <= min {
            return (lines, sz);
        }
        sz = (sz * 0.92).max(min);
    }
}

/// `s` inside `r`, `align`ed across it, first baseline one size below its top, lines 1.2 sizes apart: it wraps
/// onto as many lines as fit, then shrinks to `max(size·0.75, 11 mockup px)`; below that it runs past the bottom
/// rather than go unreadable.
pub fn text_box(p: impl Into<Pen>, s: &str, r: Rect, align: f32) {
    let p = p.into();
    let max_lines = ((r.h / (p.size * 1.2)) as usize).max(1);
    let min = (p.size * 0.75).max(11.0 * crate::Mock::new().m);
    let (lines, sz) = fit_lines(s, r.w, p.size, min, max_lines, &|t, z| measure(p.px(z), t));
    for (i, l) in lines.iter().enumerate() {
        text(p.px(sz), l, vec2(r.x + r.w * align, r.y + sz + sz * 1.2 * i as f32), align);
    }
}

/// Caches the glyphs of every style at its size before any screen draws it, so a pop-up's first frame uploads no
/// atlas (#314). Sizes scale with the window, so call it every frame: it does the work again only when that changes.
pub fn warm() {
    thread_local! {
        static AT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
    }
    let (m, dpi) = (crate::Mock::new().m, miniquad::window::dpi_scale());
    if AT.replace((m, dpi)) == (m, dpi) {
        return;
    }
    let chars: Vec<char> = (' '..='~').chain(['·', '×']).collect();
    FONTS.with(|f| {
        let f = f.borrow();
        // pop-ups also draw at sizes no style has: Win's road count, Lose's gem run, a 6-goal LevelStart's ×n
        let extra = [(Face::Body, 10.0), (Face::Display, 15.0), (Face::Display, 17.0)];
        for (face, size) in Style::ALL.iter().map(|s| (s.spec().face, s.spec().size)).chain(extra) {
            let font = &f[face as usize].0;
            // the pixel size draw_text_ex rasterizes at: `as u16`, then macroquad's dpi ceil
            font.populate_font_cache(&chars, (((size * m) as u16) as f32 * dpi).ceil() as u16);
            // an unseen glyph uploads the atlas now, not on the first frame that draws this face
            draw_text_ex(".", 0.0, 0.0, TextParams { font: Some(font), font_size: (size * m) as u16, color: BLANK, ..Default::default() });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_lines_wraps_then_shrinks() {
        let w = |s: &str, z: f32| s.len() as f32 * z / 10.0; // 1 px per char at size 10
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 7.5, 2, &w);
        assert_eq!((l.len(), z), (2, 10.0)); // wraps at full size
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 5.0, 1, &w);
        assert_eq!(l.len(), 1); // one line: shrinks instead
        assert!(z < 10.0 && w(&l[0], z) <= 20.0);
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 9.0, 1, &w);
        assert_eq!(z, 9.0); // floor reached: stops shrinking
        assert!(l.len() > 1 && l.iter().all(|t| w(t, z) <= 20.0)); // wraps past max_lines, never overflows
        let (l, z) = fit_lines("bumbleinaaaaaaaaaaaaaaaaa sparkles", 20.0, 10.0, 9.0, 2, &w);
        assert_eq!((l.len(), z), (2, 10.0)); // a word too wide for the box is cut where it overflows
        assert!(l.iter().all(|t| w(t, z) <= 20.0));
    }

    #[test]
    fn symbols_split_out_of_runs() {
        assert_eq!(runs("hi"), vec![("hi", None)]);
        assert_eq!(runs("hi \u{2728}"), vec![("hi ", Some('\u{2728}')), ("", None)]);
        assert_eq!(runs("\u{2713}"), vec![("", Some('\u{2713}')), ("", None)]);
    }

    #[test]
    fn every_style_is_listed_once() {
        for (i, s) in Style::ALL.iter().enumerate() {
            assert!(!Style::ALL[..i].contains(s), "{s:?} twice");
        }
    }
}
