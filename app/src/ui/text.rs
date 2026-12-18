//! The font family and its text styles (#401). Every string the game draws goes through here: a guard test
//! (`app/tests/text_only_in_kit.rs`) fails on a raw font call anywhere else, so changing a face is one `FAMILY` line.
//! A `Style` is a role (a title, a plate, a caption); it sets the face, the drop shadow, the colour and the size,
//! and a caller may override the last two with `.px(size)` and `.tint(colour)`.
use crate::stage::draw_text_ex;
use crate::ui::local::Local;
use crate::ui::icon::{self, Icon};
use crate::ui::theme::*;
use macroquad::prelude::*;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Mystery Quest: the world naming things. Titles, plates, ribbons, section labels, big numbers.
    Display,
    /// Grandstander 500: the game talking. Everything else on the dark UI, lowercase.
    Body,
    /// Her handwriting, the player's pick (`set_hand`): only on paper or in her cloud (#647).
    Voice,
}

/// Each face's font file: Display, Body, then the hands in pick order (the save's `hand`; 0, Schoolbell, is the
/// default). Changing a face is one line here.
const FAMILY: [&[u8]; 5] = [
    include_bytes!("../../fonts/MysteryQuest-Regular.ttf"),
    include_bytes!("../../fonts/Grandstander-Medium.ttf"),
    include_bytes!("../../fonts/Schoolbell-Regular.ttf"),
    include_bytes!("../../fonts/HiMelody-Regular.ttf"),
    include_bytes!("../../fonts/GochiHand-Regular.ttf"),
];
/// How many hands she can write in.
pub const HANDS: usize = FAMILY.len() - 2;
/// Pacifico's x-height per px, which the hands are scaled to match so no caller changed its sizes (#647).
const PACIFICO_X: f32 = 0.47;

/// What a face needs beyond its file, read from the font when it loads.
#[derive(Clone, Copy)]
struct Metrics {
    /// The height of a capital, per px of font size.
    cap: f32,
    /// Drawn at this times its size (a hand, to Pacifico's x-height; 1 for the others).
    scale: f32,
}

/// The hand `Face::Voice` writes in.
static HAND: Local<usize> = Local::new(0);
thread_local! {
    static FONTS: RefCell<Vec<(Font, Metrics)>> = const { RefCell::new(Vec::new()) };
}

/// Loads the family. `body_swap` (desktop testing) loads the Body face from the first hand's file, to see that every
/// Body string follows `FAMILY`.
pub fn load(body_swap: bool) {
    let fonts = (0..FAMILY.len())
        .map(|i| {
            let bytes = if body_swap && i == Face::Body as usize { FAMILY[2] } else { FAMILY[i] };
            let font = load_ttf_font_from_bytes(bytes).expect("bundled font");
            let at = |c: &str| measure_text(c, Some(&font), 100, 1.0).offset_y / 100.0;
            let scale = if i >= 2 { PACIFICO_X / at("x") } else { 1.0 };
            let cap = at("H") * scale;
            (font, Metrics { cap, scale })
        })
        .collect();
    FONTS.with(|f| *f.borrow_mut() = fonts);
}

/// Her handwriting from now on: the save's `hand` (0..HANDS).
pub fn set_hand(i: usize) {
    HAND.set(i.min(HANDS - 1));
}

/// A drop shadow: a darker copy of the text drawn first, just below it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop {
    None,
    /// The `.title` drop: frame-outline dark, a twelfth of the size down.
    Night,
    /// Ribbon and pink-button text: `PINK_DROP`, this many mockup px down.
    Pink(f32),
    /// Dark ink around lettering over moving mana. Its lower edge sits this many mockup pixels down.
    Mana(f32),
    /// A soft shadow down and a little right, at 60% of the text's alpha (the galleries', a pendant's mark).
    Soft,
}

/// The roles text plays. `spec` gives each its face, drop, colour and default size (mockup px).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    ScreenTitle,
    PopupTitle,
    /// A card's or an item's name in Display (Mystery Quest), without the title's drop.
    Heading,
    SectionLabel,
    Label,
    Caption,
    /// Badges, counts and tiny labels under things.
    Small,
    Body,
    Button,
    Ribbon,
    Tab,
    CharmLabel,
    /// A written note or packet label in the player’s chosen hand.
    Handwriting,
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
    #[cfg(test)]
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
        Style::Ribbon,
        Style::Tab,
        Style::CharmLabel,
        Style::Handwriting,
        Style::Speech,
        Style::SpeechLarge,
        Style::Number,
        Style::BigNumber,
        Style::Gallery,
    ];
    /// Its default size is a step on its face's ladder (`LADDER`).
    pub const fn spec(self) -> Spec {
        use Face::*;
        let (face, drop, col, size) = match self {
            Style::ScreenTitle => (Display, Drop::Night, TITLE, 24.0),
            Style::PopupTitle => (Display, Drop::Night, TITLE, 32.0),
            Style::Heading => (Display, Drop::None, TITLE, 18.0),
            Style::SectionLabel => (Display, Drop::None, SILVER, 13.0),
            Style::Label => (Body, Drop::None, LABEL, 13.0),
            Style::Caption => (Body, Drop::None, LABEL, 13.0),
            Style::Small => (Body, Drop::None, LABEL, 13.0),
            Style::Body => (Body, Drop::None, SILVER, 13.0),
            Style::Button => (Display, Drop::Pink(2.0), WHITE, 18.0),
            Style::Ribbon => (Display, Drop::Pink(2.0), WHITE, 18.0),
            Style::Tab => (Body, Drop::Pink(1.0), WHITE, 15.0),
            Style::CharmLabel => (Body, Drop::None, SILVER, 13.0),
            Style::Handwriting => (Voice, Drop::None, LABEL, 15.0),
            Style::Speech => (Voice, Drop::None, BLUSH, 15.0),
            Style::SpeechLarge => (Voice, Drop::None, BLUSH, 20.0),
            Style::Number => (Display, Drop::None, SILVER, 18.0),
            Style::BigNumber => (Display, Drop::None, CREAM, 32.0),
            Style::Gallery => (Body, Drop::Soft, LABEL, 13.0),
        };
        Spec { face, drop, col, size }
    }
    /// This style's default pen at the given mock scale.
    pub(crate) fn at_scale(self, m: f32) -> Pen {
        let sp = self.spec();
        let (face, size, lower) = rule(sp.face, sp.size * m, false, m);
        Pen { face, size, col: sp.col, drop: sp.drop, drop_col: None, lower, hand: None }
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
    /// Drawn lowercase: a Display pen sized under Display's smallest step, so it moved to Body.
    lower: bool,
    /// A Voice pen's hand when not the picked one (the handwriting picker's tags).
    hand: Option<usize>,
}

/// Each face's sizes in mock px (#647), smallest first: a `.px()` snaps to the nearest, `fit` steps down them, and
/// nothing goes below the first. Display under its smallest becomes Body, lowercase; sizes past the last step plus a
/// little (the big numbers) are drawn as asked.
const LADDER: [(&[f32], f32); 3] = [(&[13.0, 18.0, 24.0, 32.0], 34.0), (&[13.0, 15.0, 17.0], 19.0), (&[15.0, 20.0], 22.0)];

/// `px` (screen px) on `face`'s ladder: the nearest step, or with `down` the step at or below it. Returns the face
/// (Display may become Body), the size, and whether to draw it lowercase.
fn rule(face: Face, px: f32, down: bool, m: f32) -> (Face, f32, bool) {
    let s = px / m;
    let (steps, past) = LADDER[face as usize];
    if s > past {
        return (face, px, false);
    }
    if face == Face::Display && s < 12.5 {
        let (f, z, _) = rule(Face::Body, px, down, m);
        return (f, z, true);
    }
    (face, snap(steps, s, down) * m, false)
}

/// `s` on `steps`: the nearest (a tie takes the smaller), or with `down` the one at or below it, never under the first.
fn snap(steps: &[f32], s: f32, down: bool) -> f32 {
    if down {
        steps.iter().rev().find(|&&x| x <= s + 0.01).copied().unwrap_or(steps[0])
    } else {
        *steps.iter().min_by(|a, b| (*a - s).abs().total_cmp(&(*b - s).abs())).unwrap()
    }
}

impl From<Style> for Pen {
    fn from(s: Style) -> Pen {
        s.at_scale(crate::Mock::new().m)
    }
}

impl Pen {
    /// At `size` screen px, snapped to the face's nearest step.
    pub fn px(self, size: f32) -> Pen {
        self.sized(size, false)
    }
    fn sized(self, size: f32, down: bool) -> Pen {
        self.sized_at(size, down, crate::Mock::new().m)
    }
    fn sized_at(self, size: f32, down: bool, m: f32) -> Pen {
        let face = if self.lower { Face::Display } else { self.face };
        let (face, size, lower) = rule(face, size, down, m);
        Pen { face, size, lower, ..self }
    }
    /// A Voice pen in hand `i`, whatever she picked.
    pub fn hand(self, i: usize) -> Pen {
        Pen { hand: Some(i.min(HANDS - 1)), ..self }
    }
    /// Its font's index in `FONTS`.
    fn slot(self) -> usize {
        match self.face {
            Face::Voice => 2 + self.hand.unwrap_or_else(|| HAND.get()),
            f => f as usize,
        }
    }
    /// The font size to rasterize at: the size, times a hand's scale.
    fn font_px(self) -> u16 {
        (self.size * FONTS.with(|f| f.borrow()[self.slot()].1.scale)) as u16
    }
    pub fn tint(self, col: Color) -> Pen {
        Pen { col, ..self }
    }
    pub fn drop(self, drop: Drop) -> Pen {
        Pen { drop, ..self }
    }
    /// The drop in `col` (a label darkening with its banner).
    pub fn drop_tint(self, col: Color) -> Pen {
        Pen { drop_col: Some(col), ..self }
    }
    /// Shrunk down the ladder, never grown, so `s` fits `w` on one line. Past the ladder's smallest step it shrinks freely.
    pub fn fit(self, s: &str, w: f32) -> Pen {
        self.fit_with(w, measure(self, s), crate::Mock::new().m)
    }
    /// `fit` with the width `measured` at `self.size` and the mock scale `m` given, so a test needs no window.
    pub(crate) fn fit_with(self, w: f32, measured: f32, m: f32) -> Pen {
        let want = fit_want(self.size, w, measured);
        let stepped = self.sized_at(want, true, m);
        Pen { size: fit_size(want, stepped.size), ..stepped }
    }
    /// How far the baseline sits below the line's middle, from the face's cap height.
    pub fn mid(self) -> f32 {
        FONTS.with(|f| f.borrow()[self.slot()].1.cap) * self.size / 2.0
    }
}

/// The size that makes text `measured` wide at `size` fit `w`, never above `size`.
fn fit_want(size: f32, w: f32, measured: f32) -> f32 {
    size.min(size * w / measured.max(1.0))
}

/// The ladder's `step` for `want`, unless it is the floor sitting above `want`: then `want` itself.
fn fit_size(want: f32, step: f32) -> f32 {
    step.min(want)
}

/// The symbols the faces lack, drawn instead: (char, advance per px of size).
const SYMBOLS: [(char, f32); 3] = [('\u{2728}', 1.1), ('\u{2713}', 0.6), ('\u{2661}', 0.8)];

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

/// The font that draws `c` for a pen in `slot`: its own, or Schoolbell when `has` says it lacks `c`.
fn slot_for(slot: usize, c: char, has: &dyn Fn(char) -> bool) -> usize {
    if slot == 2 || c.is_control() || has(c) { slot } else { 2 }
}

/// `s` cut into pieces by the font that draws each: `p`'s, or Schoolbell (slot 2) for a character `p`'s lacks (Hi
/// Melody has no é or ñ, #842). Each piece comes with its font size.
fn pieces(p: Pen, s: &str) -> Vec<(&str, usize, u16)> {
    FONTS.with(|f| {
        let f = f.borrow();
        split(s, &|c| slot_for(p.slot(), c, &|c| f[p.slot()].0.has_glyph(c)), &|slot| (p.size * f[slot].1.scale) as u16)
    })
}

/// `s` cut into runs of one font each, by the `slot_of` each character draws in, with `px` giving a slot's size.
fn split<'a>(s: &'a str, slot_of: &dyn Fn(char) -> usize, px: &dyn Fn(usize) -> u16) -> Vec<(&'a str, usize, u16)> {
    let mut out: Vec<(&str, usize, u16)> = vec![];
    let mut start = 0;
    for (i, c) in s.char_indices() {
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(last) if last.1 == slot_of(c) => last.0 = &s[start..end],
            _ => {
                start = i;
                out.push((&s[i..end], slot_of(c), px(slot_of(c))));
            }
        }
    }
    out
}

fn raw_width(p: Pen, s: &str) -> f32 {
    let pieces = pieces(p, s);
    FONTS.with(|f| pieces.iter().map(|&(t, slot, z)| measure_text(t, Some(&f.borrow()[slot].0), z, 1.0).width).sum())
}

/// `s` as `p` draws it: lowercase when the pen is.
fn cased(p: Pen, s: &str) -> std::borrow::Cow<'_, str> {
    if p.lower { s.to_lowercase().into() } else { s.into() }
}

/// The width of `s` in `p`.
pub fn measure(p: impl Into<Pen>, s: &str) -> f32 {
    let p = p.into();
    let s = &*cased(p, s);
    runs(s).iter().map(|&(t, c)| raw_width(p, t) + c.and_then(symbol).map_or(0.0, |a| a * p.size)).sum()
}

/// `measure` for tests, which have no window to load the fonts or read the screen from: `st` at `size` px on a 1.0 mock, advances straight from the font file (no symbol glyphs).
#[cfg(test)]
pub(crate) fn measure_offscreen(st: Style, size: f32, s: &str) -> f32 {
    let sp = st.spec();
    let (face, size, lower) = rule(sp.face, size, false, 1.0);
    let p = Pen { face, size, col: sp.col, drop: sp.drop, drop_col: None, lower, hand: None };
    let font = fontdue::Font::from_bytes(FAMILY[p.slot()], fontdue::FontSettings::default()).unwrap();
    cased(p, s).chars().map(|c| font.metrics(c, p.size).advance_width).sum()
}

/// The box `st` at `size` px (1.0 mock) fills about its baseline, as the text lint draws it: (cap height above, a quarter of the size below).
#[cfg(test)]
pub(crate) fn extent_offscreen(st: Style, size: f32) -> (f32, f32) {
    let sp = st.spec();
    let (face, size, lower) = rule(sp.face, size, false, 1.0);
    let p = Pen { face, size, col: sp.col, drop: sp.drop, drop_col: None, lower, hand: None };
    let font = fontdue::Font::from_bytes(FAMILY[p.slot()], fontdue::FontSettings::default()).unwrap();
    (font.metrics('H', p.size).height as f32, p.size * 0.25)
}

/// One line with its baseline at `at.y`, and its left edge (`align` 0), centre (0.5) or right edge (1) at `at.x`.
pub fn text(p: impl Into<Pen>, s: &str, at: Vec2, align: f32) {
    let p = p.into();
    let s = &*cased(p, s);
    let m = crate::Mock::new().m;
    let w = measure(p, s);
    let x = at.x + w * (0.5 - align) - w / 2.0;
    if lint_on() {
        lint_record(p, s, vec2(x, at.y), w, 0.0);
    }
    let under = |c: Color| p.drop_col.unwrap_or(c).with_alpha(p.drop_col.unwrap_or(c).a * p.col.a);
    match p.drop {
        Drop::None => {}
        Drop::Night => line(p, s, vec2(x, at.y + p.size / 12.0), under(OUTLINE)),
        Drop::Pink(dy) => line(p, s, vec2(x, at.y + dy * m), under(PINK_DROP)),
        Drop::Mana(dy) => {
            let ink = under(MANA_INK);
            let edge = dy * m * 0.72;
            for offset in [vec2(-edge, 0.0), vec2(edge, 0.0), vec2(0.0, -edge), vec2(0.0, dy * m)] {
                line(p, s, vec2(x, at.y) + offset, ink);
            }
        }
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
    let s = &*cased(p, s);
    let dir = Vec2::from_angle(rot);
    let mut x = 0.0;
    if lint_on() {
        lint_record(p, s, pivot + dir.rotate(local), measure(p, s), rot);
    }
    FONTS.with(|f| {
        let f = f.borrow();
        for (t, slot, z) in pieces(p, s) {
            let font = &f[slot].0;
            let at = pivot + dir.rotate(local) + dir * x;
            draw_text_ex(t, at.x, at.y, TextParams { font: Some(font), font_size: z, color: p.col, rotation: rot, ..Default::default() });
            x += measure_text(t, Some(font), z, 1.0).width;
        }
    });
}

/// The text and symbols of `s`, left edge at `at.x`, in one colour.
fn line(p: Pen, s: &str, at: Vec2, col: Color) {
    let mut x = at.x;
    FONTS.with(|f| {
        let f = f.borrow();
        for (t, c) in runs(s) {
            for (t, slot, z) in pieces(p, t) {
                let font = &f[slot].0;
                // whole pixels: a thin "-" vanishes at some sub-pixel y (#81)
                draw_text_ex(t, x.round(), at.y.round(), TextParams { font: Some(font), font_size: z, color: col, ..Default::default() });
                x += measure_text(t, Some(font), z, 1.0).width;
            }
            if let Some(c) = c {
                let adv = symbol(c).unwrap_or(0.0) * p.size;
                draw_symbol(c, vec2(x + adv / 2.0, at.y), p.size, col);
                x += adv;
            }
        }
    });
}

// Text lint (#1520): with SIGILS_TEXT_LINT set, every drawn string's rect is kept for the frame; a shot dumps them and reports clashes.
fn lint_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::dev::dev().text_lint.is_some())
}

static TEXT_RECTS: Local<Vec<(Rect, String)>> = Local::new(Vec::new());

/// The bounding box of a string `w` wide with its baseline-left at `at`, `up` above the baseline and `down` below, turned `rot` radians.
fn lint_box(at: Vec2, w: f32, up: f32, down: f32, rot: f32) -> Rect {
    let d = Vec2::from_angle(rot);
    let corners = [vec2(0.0, -up), vec2(w, -up), vec2(0.0, down), vec2(w, down)].map(|c| at + d.rotate(c));
    let lo = corners.iter().fold(corners[0], |a, &c| a.min(c));
    let hi = corners.iter().fold(corners[0], |a, &c| a.max(c));
    Rect::new(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y)
}

/// Keeps the box of `s` with its baseline-left at `at`, `w` wide, turned `rot` radians (its bounding box).
fn lint_record(p: Pen, s: &str, at: Vec2, w: f32, rot: f32) {
    if p.col.a < 0.3 || s.trim().is_empty() {
        return;
    }
    let r = lint_box(at, w, FONTS.with(|f| f.borrow()[p.slot()].1.cap) * p.size, p.size * 0.25, rot);
    TEXT_RECTS.borrow_mut().push((r, s.to_string()));
}

/// Call once a frame, after the frame is drawn and before the next: forgets this frame's rects.
pub fn lint_new_frame() {
    if lint_on() {
        TEXT_RECTS.borrow_mut().clear();
    }
}

/// Call when a shot is saved at `shot`: writes the frame's rects beside it (`<shot>.rects.tsv`) and prints the findings to stderr.
pub fn lint_report(shot: &str) {
    if !lint_on() {
        return;
    }
    let rects = TEXT_RECTS.borrow().clone();
    let tsv: String = rects.iter().map(|(r, s)| format!("{:.1}\t{:.1}\t{:.1}\t{:.1}\t{s}\n", r.x, r.y, r.w, r.h)).collect();
    let _ = std::fs::write(format!("{shot}.rects.tsv"), tsv);
    let name = std::path::Path::new(shot).file_stem().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    for f in lint_findings(&rects, vec2(screen_width(), screen_height())) {
        eprintln!("text_lint screen={name} {f}");
    }
}

/// Overlap that is not worth a report, and the margin text keeps from the screen edge (px).
const LINT_SLACK: f32 = 2.0;
const LINT_MARGIN: f32 = 4.0;

/// The clashes among `rects`: text over other text by more than `LINT_SLACK` in both axes, and text past the screen's left or right `LINT_MARGIN`.
pub(crate) fn lint_findings(rects: &[(Rect, String)], screen: Vec2) -> Vec<String> {
    let mut out = Vec::new();
    for (i, (a, an)) in rects.iter().enumerate() {
        for (b, bn) in &rects[i + 1..] {
            let (ox, oy) = (a.right().min(b.right()) - a.x.max(b.x), a.bottom().min(b.bottom()) - a.y.max(b.y));
            if ox > LINT_SLACK && oy > LINT_SLACK {
                out.push(format!("a=\"{an}\" b=\"{bn}\" px={:.0}", ox.min(oy)));
            }
        }
        // left and right only: a scroll area clips text at the top and bottom on purpose (#1520)
        let past = (LINT_MARGIN - a.x).max(a.right() - (screen.x - LINT_MARGIN));
        if past > 0.0 {
            out.push(format!("a=\"{an}\" b=edge px={past:.0}"));
        }
    }
    out
}

/// ✨ is a sparkle, ✓ a stroked tick and ♡ a little heart, centred at `c.x`, sitting on the baseline `c.y`.
fn draw_symbol(ch: char, c: Vec2, size: f32, col: Color) {
    if ch == '\u{2661}' {
        let (r, c) = (0.26 * size, c - vec2(0.0, 0.42 * size));
        crate::stage::draw_ellipse(c.x - r * 0.5, c.y - r * 0.35, r * 0.62, r * 0.62, 0.0, col);
        crate::stage::draw_ellipse(c.x + r * 0.5, c.y - r * 0.35, r * 0.62, r * 0.62, 0.0, col);
        crate::stage::draw_triangle(vec2(c.x - r * 1.07, c.y - r * 0.1), vec2(c.x + r * 1.07, c.y - r * 0.1), vec2(c.x, c.y + r * 1.15), col);
    } else if ch == '\u{2713}' {
        icon::draw(Icon::Tick, c - vec2(0.0, size / 3.0), size, col);
    } else {
        icon::draw(Icon::Sparkle, c - vec2(0.0, 0.3 * size), 1.1 * size, col);
    }
}

/// `s` broken into lines no wider than `w` at spaces; a word too long for a line is cut where it overflows.
pub fn wrap(p: impl Into<Pen>, s: &str, w: f32) -> Vec<String> {
    let p = p.into();
    let width = |t: &str| measure(p, t);
    no_widow(wrap_by(s, w, &width), w, &width)
}

/// `wrap` without the widow rule, for a live draft: the line above would wobble as she types (#921).
pub fn wrap_greedy(p: impl Into<Pen>, s: &str, w: f32) -> Vec<String> {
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

/// A lone word on the last line takes the line above's last word with it, when the pair still fits.
pub(crate) fn no_widow(mut lines: Vec<String>, w: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    if let [.., prev, last] = &mut lines[..] {
        if !last.contains(' ') {
            if let Some((rest, tail)) = prev.rsplit_once(' ') {
                let joined = format!("{tail} {last}");
                if width(&joined) <= w {
                    (*prev, *last) = (rest.to_string(), joined);
                }
            }
        }
    }
    lines
}

/// `s` wrapped to `w`, shrinking 8% at a time (never below `min`) until it takes at most `max_lines`.
/// At `min` it stops shrinking and runs past `max_lines`. `width(s, size)` measures.
fn fit_lines(s: &str, w: f32, size: f32, min: f32, max_lines: usize, width: &dyn Fn(&str, f32) -> f32) -> (Vec<String>, f32) {
    let mut sz = size;
    loop {
        let width = |t: &str| width(t, sz);
        let lines = no_widow(wrap_by(s, w, &width), w, &width);
        if lines.len() <= max_lines || sz <= min {
            return (lines, sz);
        }
        sz = (sz * 0.92).max(min);
    }
}

/// The smallest mock px a wrapped caption shrinks to: under the ladder's floor, still readable.
const WRAP_FLOOR: f32 = 10.0;

/// `s` on at most `max_lines` lines of `w`, every word kept whole, in the pen to draw it with: shrunk down the ladder,
/// then past its floor to `WRAP_FLOOR`, sized directly as `Pen::fit_with` does. None when it can't, so the caller fits it on one line instead.
pub(crate) fn wrap_whole(p: Pen, s: &str, w: f32, max_lines: usize) -> Option<(Vec<String>, Pen)> {
    wrap_whole_with(p, s, w, max_lines, crate::Mock::new().m, &|t| measure(p, t))
}

/// `wrap_whole` with `measured(t)` (the width of `t` at `p.size`) and the mock scale `m` given, so a test needs no window.
pub(crate) fn wrap_whole_with(p: Pen, s: &str, w: f32, max_lines: usize, m: f32, measured: &dyn Fn(&str) -> f32) -> Option<(Vec<String>, Pen)> {
    let (lines, z) = fit_whole(s, w, p.size, WRAP_FLOOR * m, max_lines, &|t, z| measured(t) * z / p.size)?;
    let stepped = p.sized_at(z, true, m);
    Some((lines, Pen { size: fit_size(z, stepped.size), ..stepped }))
}

fn fit_whole(s: &str, w: f32, size: f32, min: f32, max_lines: usize, width: &dyn Fn(&str, f32) -> f32) -> Option<(Vec<String>, f32)> {
    let (lines, sz) = fit_lines(s, w, size, min, max_lines, width);
    // a word cut mid-way shows up as an extra space in the join
    (lines.len() <= max_lines && lines.join(" ") == s.split_whitespace().collect::<Vec<_>>().join(" ")).then_some((lines, sz))
}

/// `s` inside `r`, `align`ed across it, first baseline one size below its top, lines 1.2 sizes apart: it wraps
/// onto as many lines as fit, then shrinks down the face's ladder to its smallest step; below that it runs past the
/// bottom rather than go unreadable.
pub fn text_box(p: impl Into<Pen>, s: &str, r: Rect, align: f32) {
    let p = p.into();
    let max_lines = ((r.h / (p.size * 1.2)) as usize).max(1);
    let min = LADDER[p.face as usize].0[0] * crate::Mock::new().m;
    let (lines, sz) = fit_lines(s, r.w, p.size, min, max_lines, &|t, z| measure(p.px(z), t));
    for (i, l) in lines.iter().enumerate() {
        text(p.px(sz), l, vec2(r.x + r.w * align, r.y + sz + sz * 1.2 * i as f32), align);
    }
}

/// Caches the glyphs of every face at every step of its ladder before any screen draws it, so a pop-up's first frame
/// uploads no atlas (#314). Sizes scale with the window and the hand can change, so call it every frame: it does the
/// work again only when one does.
pub fn warm() {
    static AT: Local<(f32, f32, usize)> = Local::new((0.0, 0.0, 0));
    let (m, dpi) = (crate::Mock::new().m, miniquad::window::dpi_scale());
    let at = (m, dpi, HAND.get());
    if AT.replace(at) == at {
        return;
    }
    let chars: Vec<char> = (' '..='~').chain(['·', '×']).collect();
    for (face, (steps, _)) in [Face::Display, Face::Body, Face::Voice].into_iter().zip(LADDER) {
        for z in steps {
            let p = Pen { face, size: z * m, col: BLANK, drop: Drop::None, drop_col: None, lower: false, hand: None };
            let px = p.font_px();
            FONTS.with(|f| {
                let font = &f.borrow()[p.slot()].0;
                // the pixel size draw_text_ex rasterizes at: `as u16`, then macroquad's dpi ceil
                font.populate_font_cache(&chars, (px as f32 * dpi).ceil() as u16);
                // an unseen glyph uploads the atlas now, not on the first frame that draws this face
                draw_text_ex(".", 0.0, 0.0, TextParams { font: Some(font), font_size: px, color: BLANK, ..Default::default() });
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_lines_wraps_then_shrinks() {
        let _serial = crate::ui::local::serial();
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
    fn fit_whole_caps_lines_and_keeps_words() {
        let _serial = crate::ui::local::serial();
        let w = |s: &str, z: f32| s.len() as f32 * z / 10.0; // 1 px per char at size 10
        let (l, z) = fit_whole("eaten in the last 3 hours?", 10.0, 10.0, 5.0, 2, &w).unwrap();
        assert!(l.len() <= 2 && z < 10.0); // three lines at full size: shrinks to two
        assert_eq!(l.join(" "), "eaten in the last 3 hours?"); // every word kept
        assert!(fit_whole("eaten in the last 3 hours?", 10.0, 10.0, 9.0, 2, &w).is_none()); // floor too high: no dropped words
        assert!(fit_whole("eat something", 6.0, 10.0, 9.0, 2, &w).is_none()); // "something" would be cut mid-word
        assert_eq!(fit_whole("eat something", 9.0, 10.0, 9.0, 2, &w).unwrap().0, ["eat", "something"]);
    }

    #[test]
    fn charm_captions_wrap_below_the_ladder_floor() {
        let _serial = crate::ui::local::serial();
        let font = fontdue::Font::from_bytes(FAMILY[Face::Body as usize], fontdue::FontSettings::default()).unwrap();
        let pen = Style::Label.at_scale(1.0); // the locket caption's pen: already at Body's floor
        let measured = |s: &str| s.chars().map(|c| font.metrics(c, pen.size).advance_width).sum::<f32>();
        // break-over at 4-6 charms, the editor garland's 52 column, FocusDone's row at 6 charms (BodyLocket keeps 2 px a side)
        for (s, col) in [("ate in the last 3h?", 330.0 / 4.0), ("ate in the last 3h?", 330.0 / 5.0), ("ate in the last 3h?", 330.0 / 6.0), ("open the curtains", 52.0), ("drink a big glass", 52.0), ("eat something", 330.0 / 6.0)] {
            let (lines, p) = wrap_whole_with(pen, s, col - 2.0, 2, 1.0, &measured).unwrap_or_else(|| panic!("{s} at {col}"));
            assert!(lines.len() <= 2 && p.size >= WRAP_FLOOR, "{s} at {col}: {lines:?} at {}", p.size);
            assert!(lines.iter().all(|l| measured(l) * p.size / pen.size <= col - 2.0 + 0.01), "{s} at {col}");
        }
    }

    #[test]
    fn fit_shrinks_below_the_ladder_floor() {
        let _serial = crate::ui::local::serial();
        let font = fontdue::Font::from_bytes(FAMILY[Face::Body as usize], fontdue::FontSettings::default()).unwrap();
        let width = |s: &str, z: f32| s.chars().map(|c| font.metrics(c, z).advance_width).sum::<f32>();
        let s = "plant venus flytrap";
        let pen = Pen { face: Face::Body, size: 15.0, col: BLANK, drop: Drop::None, drop_col: None, lower: false, hand: None };
        let fitted = pen.fit_with(80.0, width(s, pen.size), 1.0);
        assert!(fitted.size < LADDER[Face::Body as usize].0[0], "shrinks past the ladder floor");
        assert!(width(s, fitted.size) <= 80.01);
        assert_eq!(pen.fit_with(500.0, width(s, pen.size), 1.0).size, 15.0); // room to spare: no change
    }

    #[test]
    fn a_last_line_never_ends_on_a_lone_word() {
        let _serial = crate::ui::local::serial();
        let w = |s: &str| s.len() as f32;
        let wrap = |s, n| no_widow(wrap_by(s, n, &w), n, &w);
        assert_eq!(wrap("unclench your jaw~ there we go", 22.0), ["unclench your jaw~", "there we go"]);
        assert_eq!(wrap("aaaa bbbb cccc", 9.0), ["aaaa", "bbbb cccc"]);
        assert_eq!(wrap_by("aaaa bbbb cccc", 9.0, &w), ["aaaa bbbb", "cccc"]); // the live draft keeps the greedy wrap
        assert_eq!(wrap("aaaa bbbbbbbb", 9.0), ["aaaa", "bbbbbbbb"]); // the pair would not fit
        assert_eq!(wrap("aaaa bbbb", 9.0), ["aaaa bbbb"]);
    }

    #[test]
    fn pieces_split_where_the_font_changes() {
        let _serial = crate::ui::local::serial();
        let slot_of = |c: char| if c == '\u{e9}' { 2 } else { 3 };
        let px = |s: usize| s as u16 * 10;
        assert_eq!(split("Zo\u{e9}", &slot_of, &px), [("Zo", 3, 30), ("\u{e9}", 2, 20)]);
        assert_eq!(split("Zo\u{e9}ba", &slot_of, &px).len(), 3);
        assert_eq!(split("Zoe", &slot_of, &px), [("Zoe", 3, 30)]);
    }

    #[test]
    fn missing_letters_fall_back_to_the_default_hand() {
        let _serial = crate::ui::local::serial();
        let faces: Vec<_> = FAMILY.iter().map(|b| fontdue::Font::from_bytes(*b, fontdue::FontSettings::default()).unwrap()).collect();
        for hand in 2..FAMILY.len() {
            for c in "Zo\u{e9} I\u{f1}aki \u{c5}nne".chars() {
                let slot = slot_for(hand, c, &|c| faces[hand].lookup_glyph_index(c) != 0);
                assert!(c == ' ' || faces[slot].lookup_glyph_index(c) != 0, "hand {hand}: {c:?}");
            }
        }
    }

    #[test]
    fn symbols_split_out_of_runs() {
        let _serial = crate::ui::local::serial();
        assert_eq!(runs("hi"), vec![("hi", None)]);
        assert_eq!(runs("hi \u{2728}"), vec![("hi ", Some('\u{2728}')), ("", None)]);
        assert_eq!(runs("\u{2713}"), vec![("", Some('\u{2713}')), ("", None)]);
    }

    #[test]
    fn sizes_snap_to_the_ladder() {
        let _serial = crate::ui::local::serial();
        let steps = LADDER[Face::Body as usize].0;
        assert_eq!(snap(steps, 14.0, false), 13.0); // a tie takes the smaller
        assert_eq!(snap(steps, 16.2, false), 17.0);
        assert_eq!(snap(steps, 16.9, true), 15.0); // fit steps down
        assert_eq!(snap(steps, 9.0, true), 13.0); // never under the minimum
        for st in Style::ALL {
            let sp = st.spec();
            assert!(LADDER[sp.face as usize].0.contains(&sp.size), "{st:?} {} is off its ladder", sp.size);
        }
    }

    #[test]
    fn every_style_is_listed_once() {
        let _serial = crate::ui::local::serial();
        for (i, s) in Style::ALL.iter().enumerate() {
            assert!(!Style::ALL[..i].contains(s), "{s:?} twice");
        }
    }

    #[test]
    fn lint_finds_overlap_and_edge() {
        let _serial = crate::ui::local::serial();
        let r = |x, y, w, h, n: &str| (Rect::new(x, y, w, h), n.to_string());
        let screen = vec2(360.0, 800.0);
        let ok = [r(10.0, 100.0, 50.0, 12.0, "a"), r(60.0, 100.0, 50.0, 12.0, "b"), r(10.0, 111.0, 50.0, 12.0, "c")];
        assert!(lint_findings(&ok, screen).is_empty()); // touching, and 1 px of slack, are fine
        let hit = [r(10.0, 100.0, 50.0, 12.0, "a"), r(40.0, 104.0, 50.0, 12.0, "b")];
        assert_eq!(lint_findings(&hit, screen), ["a=\"a\" b=\"b\" px=8"]);
        let edge = [r(320.0, 100.0, 38.0, 12.0, "10013")];
        assert_eq!(lint_findings(&edge, screen), ["a=\"10013\" b=edge px=2"]);
        let scrolled = [r(10.0, 790.0, 50.0, 12.0, "later page"), r(10.0, -6.0, 50.0, 12.0, "earlier page")];
        assert!(lint_findings(&scrolled, screen).is_empty()); // a scroll area's clipped rows are not spills
    }

    #[test]
    fn lint_box_is_cap_height_up_and_a_quarter_down_straight_and_turned() {
        let _serial = crate::ui::local::serial();
        let near = |r: Rect, v: [f32; 4]| assert!([r.x, r.y, r.w, r.h].iter().zip(v).all(|(a, b)| (a - b).abs() < 1e-3), "{r:?} vs {v:?}");
        near(lint_box(vec2(10.0, 100.0), 50.0, 8.0, 3.0, 0.0), [10.0, 92.0, 50.0, 11.0]);
        near(lint_box(vec2(10.0, 100.0), 50.0, 8.0, 3.0, std::f32::consts::FRAC_PI_2), [7.0, 100.0, 11.0, 50.0]); // down the page: the box swings left
    }
}
