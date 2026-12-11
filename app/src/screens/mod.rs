//! The Focus, Home, Care and First-run screens, one module each (design/ui/README.md).
//! Each `draw` paints its screen to the mockup and returns the tap it saw; routes live in `screen.rs`.
//! Pieces only these screens share live here; the older ones stay in main.rs.
use crate::*;

pub mod apps;
pub mod bloom;
pub mod break_over;
pub mod create;
pub mod feed;
pub mod focus_done;
pub mod focus_run;
pub mod focus_setup;
mod parts;
pub use parts::*;
pub mod herbarium;
pub mod intro;
pub mod journal;
pub mod poke;
pub mod pot_sheet;
pub mod reunion;
pub mod starter_gift;
pub mod stop_nudge;

const TITLE: Color = hex(0xf4f1ff);
const CREAM: Color = hex(0xfff6c8);
/// The six gems' names, in GEMS order.
pub const GEM_NAMES: [&str; 6] = ["rose", "amber", "sun", "mint", "sky", "violet"];

/// A filled quad whose near edge `a`–`b` is `ca` and far edge `c`–`d` is `cd` (corners in order a, b, c, d).
fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, ca: Color, cd: Color) {
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    draw_mesh(&Mesh { vertices: vec![v(a, ca), v(b, ca), v(c, cd), v(d, cd)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// The spec's plate: a radial gradient centred 36% down, out to the farthest corner (CSS `circle` default).
pub fn plate() {
    let (w, h) = (screen_width(), screen_height());
    let c = vec2(w / 2.0, h * 0.36);
    let far = vec2(w / 2.0, h * 0.64).length();
    let stops = [(0.0, hex(0x33206e)), (0.42, hex(0x1e1448)), (0.75, hex(0x120b2c)), (1.0, hex(0x0b0720))];
    let n = 48;
    for s in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (s[0], s[1]);
        for i in 0..n {
            let (a, b) = (Vec2::from_angle(i as f32 * TAU / n as f32), Vec2::from_angle((i + 1) as f32 * TAU / n as f32));
            quad(c + a * far * t0, c + b * far * t0, c + b * far * t1, c + a * far * t1, c0, c1);
        }
    }
}

/// A back button and a page title, as on Settings. Returns true when back is tapped.
fn header(k: &Mock, title: &str) -> bool {
    let m = k.m;
    let back = k.p(40.0, 38.0);
    icon_btn(back, 24.0 * m, m);
    glyph(Glyph::Back, back, 22.0 * m, SV);
    heading(title, k.p(80.0, 47.0), 24.0 * m, 0.0);
    tapped(round_hit(back, 24.0 * m))
}

/// A `.title`: Cinzel, with a dark drop 2px down.
pub fn heading(s: &str, at: Vec2, size: f32, align: f32) {
    text_a(DECO, s, at.x, at.y + size / 12.0, size, FRAME, align);
    text_a(DECO, s, at.x, at.y, size, TITLE, align);
}

/// Text whose baseline-left sits at `local` (relative to `pivot`, before turning), turned `deg` about `pivot`.
fn text_turned(face: usize, s: &str, pivot: Vec2, local: Vec2, size: f32, col: Color, deg: f32) {
    let rot = deg.to_radians();
    let at = pivot + Vec2::from_angle(rot).rotate(local);
    FONTS.with(|f| {
        let f = f.borrow();
        draw_text_ex(s, at.x, at.y, TextParams { font: f.get(face), font_size: size as u16, color: col, rotation: rot, ..Default::default() });
    });
}

/// An `.sv` panel turned `deg` about its centre (speech bubbles and the wish card).
fn sv_turned(r: Rect, rad: f32, m: f32, deg: f32) {
    let (c, rot) = (r.center(), Vec2::from_angle(deg.to_radians()));
    let turn = |pts: Vec<Vec2>| -> Vec<Vec2> { pts.into_iter().map(|p| c + rot.rotate(p - c)).collect() };
    let fill = |pts: &[Vec2], col: Color| {
        for i in 0..pts.len() {
            draw_triangle(c, pts[i], pts[(i + 1) % pts.len()], col);
        }
    };
    fill(&turn(rrect_points(r, rad)), Color::new(0.118, 0.078, 0.282, 1.0));
    star_edge(r, rad, m, true, deg);
}

/// The wish card and Bumbleina's speech bubbles: a turned frame holding left-aligned lines.
/// `lines` are (face, text, size, colour, baseline below the top), in mockup px.
pub fn note(k: &Mock, r: Rect, deg: f32, lines: &[(usize, &str, f32, Color, f32)]) {
    let m = k.m;
    sv_turned(r, 16.0 * m, m, deg);
    for &(face, s, size, col, dy) in lines {
        text_turned(face, s, r.center(), vec2(-r.w / 2.0 + 11.0 * m, -r.h / 2.0 + dy * m), size * m, col, deg);
    }
}

/// Bumbleina's want (#14) in her words, from assets/bumbleina.txt.
pub fn wish(me: &coven_meta::copy::Bumbleina, lines: &coven_meta::journal::Lines, save: &coven_meta::Save) -> String {
    save.want.map(|w| me.fill(&lines.want(w))).unwrap_or_default()
}

/// The "a wish" card at mockup (14, `top`), `w` wide: the wish wrapped in script, growing down to fit.
pub fn wish_note(k: &Mock, top: f32, w: f32, wish: &str) -> Rect {
    let lines = journal::wrap(SCRIPT, wish, 16.0 * k.m, (w - 22.0) * k.m);
    let mut words = vec![(BODY, "a wish", 11.0, LBL, 22.0)];
    words.extend(lines.iter().enumerate().map(|(i, l)| (SCRIPT, l.as_str(), 16.0, BLUSH, 44.0 + 20.0 * i as f32)));
    let r = k.r(14.0, top, w, 32.0 + 20.0 * lines.len() as f32);
    note(k, r, -3.0, &words);
    r
}

/// Bumbleina's bubble (#230): why a tap can't act, or a first-time hint, near where it was asked for.
struct Bubble {
    line: String,
    at: Vec2,
    since: f32,
    /// Raised this frame: the tap that raised it is not a tap on it.
    fresh: bool,
    /// How long it stays up, in seconds.
    life: f32,
    /// A button offering the way round, and the event it sends.
    go: Option<(&'static str, Event)>,
    /// Where its button drew last frame (the only part of it that takes a tap).
    btn: Rect,
}

impl Bubble {
    /// A shown bubble takes a press only on its `go` button; any other press passes through and closes it.
    fn eats(&self, p: Vec2) -> bool {
        !self.fresh && self.go.is_some() && self.btn.contains(p)
    }
}

thread_local! {
    static BUBBLE: std::cell::RefCell<Option<Bubble>> = const { std::cell::RefCell::new(None) };
}

fn say(line: &str, at: Vec2, life: f32, go: Option<(&'static str, Event)>) {
    let b = Bubble { line: line.to_string(), at, since: get_time() as f32, fresh: true, life, go, btn: Rect::default() };
    BUBBLE.with(|w| *w.borrow_mut() = Some(b));
}

/// Every tap that can't act calls this with the reason, in Bumbleina's words: a bubble by the tap and a soft "nope".
pub fn why_not(reason: &str) {
    why_not_go(reason, None, "swap-back");
}

/// `why_not` with a button that offers the way round, e.g. ("Start a focus", Event::OpenFocus), and the clip it plays.
pub fn why_not_go(reason: &str, go: Option<(&'static str, Event)>, clip: &str) {
    say(reason, pointer(), if go.is_some() { 5.0 } else { 3.0 }, go);
    sfx::play(clip); // "swap-back" is the board's own "that swap won't go"
}

/// Whether a hint or why-not bubble is up this frame: Bumbleina has one voice at a time, so her wish cloud waits.
pub fn bubble_up() -> bool {
    BUBBLE.with(|w| w.borrow().is_some())
}

/// A short line by `at` that never takes a tap: gone in about a second (#272).
pub fn toast(line: &str, at: Vec2) {
    say(line, at, 1.0, None);
}

/// Bumbleina says `line` by `at` (a tap on her, #234), with no "nope" sound.
pub fn speak(line: &str, at: Vec2) {
    say(line, at, 3.0, None);
}

/// A tap on `r` that can't act: says `reason`. True when it was tapped.
pub fn blocked(r: Rect, reason: &str) -> bool {
    let hit = pressed() && r.contains(pointer());
    if hit {
        why_not(reason);
    }
    hit
}

/// A first-time rule hint at `at`: a tutorial step (#297), shown once while the tutorial is on, never over another bubble.
/// True when it showed, so the caller writes the save.
pub fn hint_once(save: &mut coven_meta::Save, id: &str, line: &str, at: Vec2) -> bool {
    if BUBBLE.with(|w| w.borrow().is_some()) || !coven_meta::tutorial::due(save, id) {
        return false;
    }
    coven_meta::tutorial::seen(save, id);
    say(line, at, 12.0, None); // long enough to read; any tap takes it down sooner
    true
}

/// Whether this frame's press lands on a bubble's go button, or anywhere on a popover card, shown before this frame (it takes the tap).
pub fn bubble_eats() -> bool {
    let p = pointer();
    BUBBLE.with(|w| w.borrow().as_ref().is_some_and(|b| b.eats(p)))
        || POP.with(|w| w.borrow().as_ref().is_some_and(|b| b.eats(p)))
}

/// Keeps the bubble up through this frame's press (a tap on her inside the line's cooldown, #234).
pub fn hold_bubble() {
    BUBBLE.with(|w| w.borrow_mut().as_mut().map(|b| b.fresh = true));
}

/// The bubble's line, or "popover", if one is up (for the ghost player).
pub fn bubble_line() -> Option<String> {
    BUBBLE.with(|w| w.borrow().as_ref().map(|b| b.line.clone())).or_else(|| POP.with(|w| w.borrow().is_some().then(|| "popover".to_string())))
}

/// Takes the bubble and popover down (the screen changed).
pub fn hush() {
    BUBBLE.with(|w| *w.borrow_mut() = None);
    POP.with(|w| *w.borrow_mut() = None);
}

impl Pop {
    /// A shown popover takes a press anywhere on its card; a press outside closes it and passes through.
    fn eats(&self, p: Vec2) -> bool {
        !self.fresh && self.rect.contains(p)
    }
}

/// A popover (#235): a framed card of lines under an anchor, with an optional button. It stays until a tap
/// outside it, and that tap is not eaten; opening another replaces it.
struct Pop {
    lines: Vec<String>,
    at: Vec2,
    fresh: bool,
    go: Option<(&'static str, Event)>,
    rect: Rect,
    /// A line to light up: the step a card says you are on.
    mark: Option<usize>,
}

thread_local! {
    static POP: std::cell::RefCell<Option<Pop>> = const { std::cell::RefCell::new(None) };
}

/// Opens a popover hanging from `at` (screen px; below it, or above it when `at` is low on screen): `lines[0]` is its title, `go` an optional button.
pub fn popover(at: Vec2, lines: &[String], go: Option<(&'static str, Event)>) {
    popover_marked(at, lines, go, None);
}

/// `popover` with line `mark` lit: bright, with a pink dot beside it; lines before it get a tick, lines after it dim.
pub fn popover_marked(at: Vec2, lines: &[String], go: Option<(&'static str, Event)>, mark: Option<usize>) {
    POP.with(|w| *w.borrow_mut() = Some(Pop { lines: lines.to_vec(), at, fresh: true, go, rect: Rect::default(), mark }));
}

/// Draws the popover; returns its button's event when tapped.
fn draw_popover() -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut cell = POP.with(|w| w.borrow_mut().take())?;
    let tap = !cell.fresh && tap_now();
    cell.fresh = false;
    if tap && !cell.rect.contains(pointer()) {
        return None; // closes; the tap still reached whatever is under it
    }
    let w = 230.0;
    // the BODY font has no sparkle glyph: a trailing " ✨" is drawn as a sparkle, as `speech` does
    let sparkly: Vec<bool> = cell.lines.iter().map(|l| l.ends_with(" ✨")).collect();
    let wrapped: Vec<Vec<String>> = cell.lines.iter().enumerate().map(|(i, l)| journal::wrap(BODY, l.strip_suffix(" ✨").unwrap_or(l), if i == 0 { 15.0 } else { 13.0 } * m, (w - 28.0) * m)).collect();
    let rows: usize = wrapped.iter().map(Vec::len).sum();
    let h = 24.0 + 19.0 * rows as f32 + 6.0 * wrapped.len() as f32 + if cell.go.is_some() { 46.0 } else { 0.0 };
    let local = (cell.at - k.o) / m;
    let top = if local.y > 420.0 { local.y - h } else { local.y }; // low anchors open upwards
    let r = k.r((local.x - w / 2.0).clamp(10.0, 380.0 - w), top.clamp(10.0, 834.0 - h), w, h);
    sv(r, 16.0 * m, m);
    let mut y = r.y + 26.0 * m;
    for (i, block) in wrapped.iter().enumerate() {
        let lit = cell.mark == Some(i);
        let (done, later) = (i > 0 && cell.mark.is_some_and(|k| i < k), i > 0 && cell.mark.is_some_and(|k| i > k));
        for (n, l) in block.iter().enumerate() {
            let (size, col) = if i == 0 { (15.0, SV) } else if lit { (14.0, SV) } else if later { (13.0, fade(LBL, 0.5)) } else { (13.0, LBL) };
            if lit && n == 0 {
                draw_circle(r.x + 8.0 * m, y - 5.0 * m, 3.0 * m, hex(0xf07fae));
            } else if done && n == 0 {
                let c = vec2(r.x + 8.0 * m, y - 5.0 * m); // a tick drawn as strokes: the font has none
                draw_line(c.x - 3.5 * m, c.y, c.x - 1.0 * m, c.y + 2.5 * m, 1.6 * m, SV);
                draw_line(c.x - 1.0 * m, c.y + 2.5 * m, c.x + 3.5 * m, c.y - 3.0 * m, 1.6 * m, SV);
            }
            text_a(BODY, l, r.x + 14.0 * m, y, size * m, col, 0.0);
            if sparkly[i] && n + 1 == block.len() {
                jewel::sparkle(vec2(r.x + 14.0 * m + text_w(BODY, l, size * m) + 9.0 * m, y - 4.0 * m), 7.0 * m, 0.0, col);
            }
            y += 19.0 * m;
        }
        y += 6.0 * m;
    }
    cell.rect = r;
    if let Some((label, go)) = cell.go {
        let b = Rect::new(r.x + 18.0 * m, r.bottom() - 44.0 * m, r.w - 36.0 * m, 30.0 * m);
        pill_button(b, label, true, m * 0.7, now);
        if tap && grow(b, 8.0 * m).contains(pointer()) {
            TICK.set(true);
            return Some(go);
        }
    }
    POP.with(|w| *w.borrow_mut() = Some(cell));
    None
}

/// Draws the popover and the bubble over everything; call once a frame after the screen. Returns a button's event
/// when tapped.
pub fn bubble() -> Option<Event> {
    let pop = draw_popover();
    speech().or(pop)
}

/// A tap anywhere, or its time running out, takes the bubble down.
fn speech() -> Option<Event> {
    let her = SPEAKER.with(|s| s.take()); // set by her rig this frame, so cleared every frame
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut cell = BUBBLE.with(|w| w.borrow_mut().take())?;
    let tap = !cell.fresh && tap_now();
    cell.fresh = false;
    if now - cell.since > cell.life {
        return None;
    }
    let (line, sparkly) = match cell.line.strip_suffix(" ✨") {
        Some(l) => (l, true),
        None => (cell.line.as_str(), false),
    };
    let lines = journal::wrap(SCRIPT, line, 14.0 * m, 124.0 * m); // narrow, so it stays a puff (mock SpeechBubbleB)
    let widest = lines.iter().map(|l| text_w(SCRIPT, l, 14.0 * m) / m).fold(0.0, f32::max) + if sparkly { 18.0 } else { 0.0 };
    let pill = cell.go.map_or(0.0, |(label, _)| text_w(BOLD, label, 14.0 * m) / m + 36.0);
    let w = (widest.max(pill) + 44.0).clamp(110.0, 230.0);
    let h = 58.0 + 19.0 * lines.len() as f32 + if cell.go.is_some() { 38.0 } else { 0.0 };
    // above the tap, or below it near the top; always inside the phone
    let local = (cell.at - k.o) / m;
    let top = if local.y - h - 26.0 > 20.0 { local.y - h - 26.0 } else { local.y + 30.0 };
    let r = k.r((local.x - w / 2.0).clamp(10.0, 380.0 - w), top.min(834.0 - h), w, h);
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    let text_top = r.y + 30.0 * m;
    cloud(&k, r, &words, text_top, her.unwrap_or(cell.at), now);
    if sparkly {
        // the fonts have no ✨, so it is drawn after the last line
        let last = lines.last().map_or("", String::as_str);
        let at = vec2(r.center().x + text_w(SCRIPT, last, 14.0 * m) / 2.0 + 10.0 * m, text_top + (9.0 + 19.0 * (lines.len() - 1) as f32) * m);
        jewel::sparkle(at, 8.0 * m, 0.0, PINK);
    }
    let mut ev = None;
    if let Some((label, go)) = cell.go {
        let b = Rect::new(r.center().x - pill * m / 2.0, text_top + (19.0 * lines.len() as f32 + 6.0) * m, pill * m, 32.0 * m);
        cell.btn = grow(b, 8.0 * m); // 48 mockup px tall
        go_pill(b, label, m);
        if tap && cell.btn.contains(pointer()) {
            TICK.set(true);
            ev = Some(go);
        }
    }
    if !tap {
        BUBBLE.with(|w| *w.borrow_mut() = Some(cell));
    }
    ev
}

const PLUM: Color = hex(0x7a2a62);
const PINK: Color = hex(0xf7a0c6);

thread_local! {
    static SPEAKER: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
}

/// Her rig calls this as it draws: where her face is this frame, so a bubble's dots point at her (#256).
pub fn speaker(face: Vec2) {
    SPEAKER.with(|s| s.set(Some(face)));
}

/// Where her face is this frame, if she is on screen.
pub fn her_face() -> Option<Vec2> {
    SPEAKER.with(|s| s.get())
}

/// Bumbleina's speech bubble (#256, mock SpeechBubbleB): a pearly cloud puff filling `r`, two thought dots
/// from its edge toward `toward`, a pink sparkle on its corner, and `lines` centred in plum script from `text_top`.
pub fn cloud(k: &Mock, r: Rect, lines: &[&str], text_top: f32, toward: Vec2, now: f32) {
    let m = k.m;
    let c = r.center();
    let rp = r.h * 0.28;
    let (a, b) = (r.w / 2.0 - rp, r.h / 2.0 - rp);
    // the mock's eight puffs, with more along the top and bottom as the cloud widens
    let n = (8.0 * (a / b / 1.7).max(1.0)).round() as usize;
    let mut puffs: Vec<(Vec2, f32)> = (0..n)
        .map(|i| {
            let ang = std::f32::consts::PI + i as f32 * TAU / n as f32; // from the left, round over the top
            (c + vec2(ang.cos() * a, ang.sin() * b), rp * [0.93, 0.97, 1.06, 0.93, 1.0, 0.97, 1.02, 0.93][i % 8])
        })
        .collect();
    puffs.extend(thought_dots(c, vec2(r.w, r.h) / 2.0, toward, m));
    let core = Rect::new(c.x - a, c.y - b, 2.0 * a, 2.0 * b);
    for (grow_by, alpha) in [(6.0, 0.14), (3.0, 0.24)] {
        for &(p, rad) in &puffs {
            draw_circle(p.x, p.y, rad + grow_by * m, Color::new(0.79, 0.72, 1.0, alpha));
        }
    }
    for (shrink, lift, col) in [(1.0, 0.0, hex(0xead9fb)), (0.86, 0.1, hex(0xfbf3ff))] {
        for &(p, rad) in &puffs {
            draw_circle(p.x, p.y - rad * lift, rad * shrink, col);
        }
        draw_rectangle(core.x, core.y - rp * lift, core.w, core.h, col);
    }
    draw_circle(c.x - a * 0.35, c.y - b * 0.7, rp * 0.7, Color::new(1.0, 1.0, 1.0, 0.7)); // the pearly sheen
    for (i, l) in lines.iter().enumerate() {
        text_in(SCRIPT, l, c.x, text_top + (14.0 + 19.0 * i as f32) * m, 14.0 * m, PLUM);
    }
    let corner = vec2(r.right() - 8.0 * m, r.y + 6.0 * m);
    let a = 0.725 + 0.275 * (now * TAU / 2.6).sin();
    jewel::sparkle(corner, 12.5 * m, 0.0, fade(WHITE, a));
    jewel::sparkle(corner, 10.0 * m, 0.0, fade(PINK, a));
    draw_circle(corner.x, corner.y, 2.4 * m, fade(PINK, a)); // `sparkle` leaves its heart open
}

/// The two thought dots: just off the cloud (centre `c`, half-size `half`) toward `toward`, never past it.
fn thought_dots(c: Vec2, half: Vec2, toward: Vec2, m: f32) -> [(Vec2, f32); 2] {
    let dir = (toward - c).try_normalize().unwrap_or(vec2(-0.7, 0.7));
    let edge = c + dir / ((dir.x / half.x).powi(2) + (dir.y / half.y).powi(2)).sqrt();
    let room = ((toward - edge).dot(dir) / (34.0 * m)).clamp(0.4, 1.0);
    [(edge + dir * 12.0 * m * room, 7.0 * m), (edge + dir * 28.0 * m * room, 4.5 * m)]
}

/// The pink pill inside a bubble (mock SpeechBubbleB): white rim, a pink lip, Fredoka.
fn go_pill(b: Rect, label: &str, m: f32) {
    let rad = b.h / 2.0;
    rrect_fill(Rect::new(b.x, b.y + 2.0 * m, b.w, b.h), rad, |_| hex(0xc94b85));
    rrect_fill(b, rad, |t| if t < 0.45 { mix(PINK, hex(0xf07fae), t / 0.45) } else { mix(hex(0xf07fae), hex(0xc94b85), (t - 0.45) / 0.55) });
    outline(&rrect_points(b, rad), 2.0 * m, WHITE);
    let c = b.center();
    text_in(BOLD, label, c.x, c.y + 6.0 * m, 14.0 * m, hex(0x7a1e4a));
    text_in(BOLD, label, c.x, c.y + 5.0 * m, 14.0 * m, WHITE);
}

/// Bumbleina's arched picture frame: a `.sv` with a round top and a lavender glow inside.
fn arch(jw: &Jewels, r: Rect, m: f32) {
    sv(r, r.w / 2.0, m);
    jw.glow(vec2(r.center().x, r.y + r.h * 0.35), r.w * 0.75, Color::new(0.79, 0.72, 1.0, 0.3));
}

/// Light rays turning about `at` once every 60s (Bloom, StarterGift).
fn rays(at: Vec2, width: f32, len: f32, now: f32) {
    for i in 0..9 {
        let a = (i as f32 * 40.0).to_radians() + now * TAU / 60.0;
        let (d, n) = (Vec2::from_angle(a + TAU / 4.0), Vec2::from_angle(a) * width / 2.0);
        quad(at - n, at + n, at + n + d * len, at - n + d * len, Color::new(0.91, 0.89, 1.0, 0.22), Color::new(0.91, 0.89, 1.0, 0.0));
    }
}

/// A bottom sheet whose top edge is at mockup y `top`; it runs past the bottom so only its top corners show.
fn sheet(k: &Mock, top: f32) {
    sv(k.r(0.0, top, 390.0, 900.0 - top), 28.0 * k.m, k.m);
}

/// A tap on the dimmed area above a sheet whose top edge is `top` (mockup px) closes it like the ×, unless something
/// is mid-edit (a half-done pick). `pressed()` is false while the sheet slides in, so the opening tap can't close it.
/// That leans on `tap_now()` in main.rs holding taps while `SHOWN.get().1` (a transition is busy); change one, check the other.
/// Taps in `keep` (screen px, e.g. Bumbleina's poke area) don't count.
fn outside_tap(k: &Mock, top: f32, mid_edit: bool, keep: Rect) -> bool {
    !mid_edit && pressed() && outside(pointer(), k.p(0.0, top).y, keep)
}

fn outside(p: Vec2, sheet_y: f32, keep: Rect) -> bool {
    p.y < sheet_y && !keep.contains(p)
}

/// An empty slot: a dark rounded box with a dotted silver edge and a faint word in the middle.
fn slot(r: Rect, rad: f32, m: f32, word: &str) {
    rrect_fill(r, rad, |_| Color::new(0.08, 0.047, 0.19, 0.7));
    dotted(&rrect_points(r, rad), 4.0 * m, 0.8 * m, fade(SV, 0.5));
    text_in(BODY, word, r.center().x, r.center().y + 4.5 * m, 13.0 * m, fade(LBL, 0.7));
}

/// Underlined pink link text. Returns the rect it answers taps in.
fn link(s: &str, x: f32, y: f32, size: f32, m: f32, align: f32) -> Rect {
    let w = text_w(BODY, s, size);
    let x0 = x - w * align;
    text_a(BODY, s, x0, y, size, BLUSH, 0.0);
    draw_line(x0, y + 3.0 * m, x0 + w, y + 3.0 * m, 1.0 * m, BLUSH);
    link_hit(x0, y, size, w, m)
}

/// A link's tap rect: text size + 24 tall, but never under 44 mockup px, centred on the text.
fn link_hit(x0: f32, y: f32, size: f32, w: f32, m: f32) -> Rect {
    let h = (size + 24.0 * m).max(44.0 * m);
    let mid = y - size / 2.0;
    Rect::new(x0 - 8.0 * m, mid - h / 2.0, w + 16.0 * m, h)
}

/// A teacup (`.cup`) whose saucer bottom is at `base`, `s` mockup px per cup unit (1 = the spec's 52px bowl).
/// `tea` fills it with a glowing mana colour.
fn teacup(jw: &Jewels, base: Vec2, s: f32, tea: Option<Color>) {
    let bowl = Rect::new(base.x - 26.0 * s, base.y - 38.0 * s, 52.0 * s, 30.0 * s);
    draw_circle_lines(bowl.right() + 1.0 * s, bowl.y + 10.5 * s, 6.0 * s, 2.0 * s, hex(0xd9d2f5));
    rrect_fill(bowl, 15.0 * s, |t| mix(hex(0xf4f1ff), hex(0xb9b0e0), t));
    draw_rectangle(bowl.x, bowl.y, bowl.w, 10.0 * s, hex(0xf4f1ff));
    if let Some(c) = tea {
        jw.glow(vec2(base.x, bowl.y), 20.0 * s, fade(c, 0.6));
        draw_ellipse(base.x, bowl.y, 20.0 * s, 6.0 * s, 0.0, c);
    }
    rrect_fill(Rect::new(base.x - 34.0 * s, base.y - 9.0 * s, 68.0 * s, 9.0 * s), 4.5 * s, |_| hex(0xd9d2f5));
}

/// The selected pill's fill, top to bottom; white text on the lightest stop is at least 4.5:1 (tested).
const TAB_TOP: Color = hex(0xc24680);
const TAB_BOT: Color = hex(0xa8356f);

/// A tab or segment pill: pink when `on`, otherwise dark with a soft silver edge; `a` dims a locked one.
fn tab(r: Rect, label: &str, on: bool, m: f32, a: f32) {
    let rad = r.h / 2.0;
    if on {
        rrect_fill(r, rad, |t| mix(TAB_TOP, TAB_BOT, t));
        outline(&rrect_points(r, rad), 2.0 * m, WHITE);
        text_in(BODY, label, r.center().x, r.center().y + 7.5 * m, 15.0 * m, hex(0x7a1e4a)); // the mockup's 0 1px 0 text shadow
        text_in(BODY, label, r.center().x, r.center().y + 6.5 * m, 15.0 * m, WHITE);
    } else {
        text_in(BODY, label, r.center().x, r.center().y + 6.5 * m, 15.0 * m, fade(LBL, a));
    }
}

/// Word-wraps `s` to `max_w` at `size`, shrinking 8% at a time (never below `min`) until `max_lines` fit.
/// At `min` it stops shrinking and wraps past `max_lines`; only a single over-long word can overflow. `width(s, size)` measures.
fn fit_lines(s: &str, max_w: f32, size: f32, min: f32, max_lines: usize, width: impl Fn(&str, f32) -> f32) -> (Vec<String>, f32) {
    let mut sz = size;
    loop {
        let mut lines: Vec<String> = vec![];
        for word in s.split_whitespace() {
            match lines.last_mut() {
                Some(l) if width(&format!("{l} {word}"), sz) <= max_w => {
                    l.push(' ');
                    l.push_str(word);
                }
                _ => lines.push(word.to_string()),
            }
        }
        let wide = lines.iter().any(|l| width(l, sz) > max_w); // a single word too long for the box
        if (lines.len() <= max_lines && !wide) || sz <= min {
            return (lines, sz);
        }
        sz = (sz * 0.92).max(min);
    }
}

/// Left-aligned text inside `r`: wraps onto more lines, then shrinks to `max(size*0.75, 11*m)`;
/// below that it wraps past the rect's height instead of going unreadable.
fn text_fit(face: usize, s: &str, r: Rect, size: f32, m: f32, col: Color) {
    let max_lines = ((r.h / (size * 1.2)) as usize).max(1);
    let (lines, sz) = FONTS.with(|f| {
        let f = f.borrow();
        fit_lines(s, r.w, size, (size * 0.75).max(11.0 * m), max_lines, |t, z| measure_text(t, f.get(face), z as u16, 1.0).width)
    });
    for (i, l) in lines.iter().enumerate() {
        text_a(face, l, r.x, r.y + sz + sz * 1.2 * i as f32, sz, col, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_is_the_dimmed_area_minus_keep() {
        let none = Rect::default();
        assert!(outside(vec2(10.0, 99.0), 100.0, none));
        assert!(!outside(vec2(10.0, 100.0), 100.0, none));
        let her = Rect::new(135.0, 46.0, 120.0, 50.0); // a tap on her pokes, never closes (#278)
        assert!(!outside(vec2(195.0, 70.0), 100.0, her));
        assert!(outside(vec2(20.0, 70.0), 100.0, her));
    }

    #[test]
    fn link_hit_rects_are_44_mockup_px_tall() {
        for m in [0.8, 1.0, 2.0] {
            for size in [13.0, 15.0, 17.0] {
                let r = link_hit(10.0, 100.0, size * m, 80.0, m);
                assert!(r.h >= 44.0 * m - 1e-3, "{} < {}", r.h, 44.0 * m);
                assert!((r.center().y - (100.0 - size * m / 2.0)).abs() < 1e-3, "centred on the text");
            }
        }
    }

    #[test]
    fn bubble_eats_only_its_button() {
        let mut b = Bubble { line: String::new(), at: Vec2::ZERO, since: 0.0, fresh: false, life: 3.0, go: None, btn: Rect::new(10.0, 10.0, 50.0, 30.0) };
        assert!(!b.eats(vec2(20.0, 20.0)), "no button: every press passes through");
        b.go = Some(("Go", Event::Garden));
        assert!(b.eats(vec2(20.0, 20.0)));
        assert!(!b.eats(vec2(200.0, 20.0)), "off the button passes through");
    }

    #[test]
    fn thought_dots_head_for_the_speaker() {
        let c = vec2(100.0, 100.0);
        let [(d1, r1), (d2, r2)] = thought_dots(c, vec2(60.0, 40.0), vec2(300.0, 100.0), 1.0);
        assert!(d1.x > 160.0 && d2.x > d1.x && r2 < r1, "off the right edge, the small dot further out");
        let [(d1, _), _] = thought_dots(c, vec2(60.0, 40.0), vec2(100.0, 400.0), 1.0);
        assert!(d1.y > 140.0 && (d1.x - 100.0).abs() < 1.0, "below the cloud for a tap below it");
    }

    #[test]
    fn popover_eats_its_card_only_once_shown() {
        let mut p = Pop { lines: vec![], at: Vec2::ZERO, fresh: false, go: None, rect: Rect::new(10.0, 10.0, 50.0, 30.0), mark: None };
        assert!(p.eats(vec2(20.0, 20.0)), "inside the card is eaten");
        assert!(!p.eats(vec2(200.0, 20.0)), "outside closes it and passes through");
        p.fresh = true;
        assert!(!p.eats(vec2(20.0, 20.0)), "a fresh popover is not eaten");
    }

    #[test]
    fn hold_bubble_survives_the_press() {
        let b = Bubble { line: "hi".into(), at: Vec2::ZERO, since: 0.0, fresh: false, life: 3.0, go: None, btn: Rect::default() };
        BUBBLE.with(|w| *w.borrow_mut() = Some(b));
        hold_bubble();
        assert!(BUBBLE.with(|w| w.borrow().as_ref().unwrap().fresh), "a held bubble ignores this frame's tap");
        hush();
        hold_bubble(); // no bubble: nothing to hold
        assert!(BUBBLE.with(|w| w.borrow().is_none()));
    }

    /// WCAG contrast ratio of two opaque colours.
    fn contrast(a: Color, b: Color) -> f32 {
        let lum = |c: Color| {
            let f = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn selected_pill_text_is_readable() {
        assert!(contrast(WHITE, TAB_TOP) >= 4.5, "{}", contrast(WHITE, TAB_TOP));
        assert!(contrast(WHITE, TAB_BOT) >= 4.5);
    }

    #[test]
    fn fit_lines_wraps_then_shrinks() {
        let w = |s: &str, z: f32| s.len() as f32 * z / 10.0; // 1 px per char at size 10
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 7.5, 2, w);
        assert_eq!((l.len(), z), (2, 10.0)); // wraps at full size
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 5.0, 1, w);
        assert_eq!(l.len(), 1); // one line: shrinks instead
        assert!(z < 10.0 && w(&l[0], z) <= 20.0);
        let (l, z) = fit_lines("pour mana in a pot to grow one", 20.0, 10.0, 9.0, 1, w);
        assert_eq!(z, 9.0); // floor reached: stops shrinking
        assert!(l.len() > 1 && l.iter().all(|t| w(t, z) <= 20.0)); // wraps past max_lines, never overflows
        let (l, z) = fit_lines("bumbleinaaaaaaaaaaaaaaaaa sparkles", 20.0, 10.0, 9.0, 2, w);
        assert_eq!((l.len(), z), (2, 9.0)); // a word too wide even at the floor stays on its own line
        assert!(w(&l[0], z) > 20.0 && w(&l[1], z) <= 20.0);
    }
}
