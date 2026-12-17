//! UI kit 6 (#405): how the game talks. Three message kinds, each with one look:
//! - **Speech**, Bumbleina talking: always `cloud`, a pearly puff with thought dots toward `her_face()`, in
//!   `Style::Speech`. Her bubble (`why_not`, `speak`, `tell`, `toast`, `card`, `hint_once`) is that cloud too.
//! - **Explain**, the game explaining something: the `popover`, an `sv` card in `Style::Body` with an optional
//!   `Pill::secondary` go button.
//! - **Notice**, a status line: `notice`, one dark pill of silver words.
//!
//! The Notice rule: who says it picks the look. If it is in her voice (a reason a tap can't act, a hint, "reshuffle!"),
//! it is her Speech cloud, wherever it shows. If it is the game stating its own state ("saving is paused", the seal's
//! payout), it is a Notice pill, never a cloud. The praise word is a board effect, not a message. A guard test
//! (`app/tests/speech_only_in_voice.rs`) keeps `Style::Speech` text from growing outside this file.
use crate::*;
use crate::ui::local::Local;

/// A Notice (see the module doc): the game's own status line in `r`, one dark pill with silver words, no tail.
pub fn notice(r: Rect, line: &str, a: f32) {
    let m = Mock::new().m;
    rrect_fill(r, r.h / 2.0, |_| fade(PILL_DARK, a)); // the secondary pill: dark fill, silver stroke
    outline(&rrect_points(r, r.h / 2.0), 1.5 * m, fade(SILVER, a));
    text_mid(Style::Label.px(12.0 * m).fit(line, r.w - 20.0 * m).tint(fade(SILVER, a)), line, r.center(), 0.5);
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

static BUBBLE: Local<Option<Bubble>> = Local::new(None);

fn say(line: &str, at: Vec2, life: f32, go: Option<(&'static str, Event)>) {
    let b = Bubble { line: line.to_string(), at, since: get_time() as f32, fresh: true, life, go, btn: Rect::default() };
    BUBBLE.with(|w| *w.borrow_mut() = Some(b));
}

/// Every tap that can't act calls this with the reason, in Bumbleina's words: a bubble by the tap and a soft "nope".
pub fn why_not(reason: &str) {
    why_not_go(reason, None, "swap-back");
}

/// `why_not` with a button that offers the way round, e.g. ("start a focus", Event::OpenFocus), and the clip it plays.
pub fn why_not_go(reason: &str, go: Option<(&'static str, Event)>, clip: &str) {
    explain(reason, reason, go, clip);
}

/// The displayed line may include a player-chosen name. Only the game-authored reason goes to the log.
pub(crate) fn explain(reason: &str, log_reason: &str, go: Option<(&'static str, Event)>, clip: &str) {
    crate::ui::control::claim_press();
    crate::log::why_not(log_reason, go.map(|(_, event)| event));
    say(reason, pointer(), if go.is_some() { 5.0 } else { 3.0 }, go);
    sfx::play(clip); // "swap-back" is the board's own "that swap won't go"
}

/// Whether a hint or why-not bubble is up this frame: Bumbleina has one voice at a time, so her thought cloud (the wish first, then a tap or a rest moves it on, #661) waits.
pub fn bubble_up() -> bool {
    BUBBLE.with(|w| w.borrow().is_some())
}

/// A short line by `at` that never takes a tap: gone in about a second (#272).
pub fn toast(line: &str, at: Vec2) {
    say(line, at, 1.0, None);
}

/// A long-press card (#619): `line` in her bubble above `at`, kept up by being said again each frame, gone just after the lift.
pub fn card(line: &str, at: Vec2) {
    let mut cs = line.chars(); // the house voice is lowercase-first, whatever name the card was built from
    let line: String = cs.next().into_iter().flat_map(char::to_lowercase).chain(cs).collect();
    say(&line, at, 0.06, None);
}

/// Bumbleina says `line` by `at` (a tap on her, #234), with no "nope" sound.
pub fn speak(line: &str, at: Vec2) {
    say(line, at, 3.0, None);
}

/// A line to read, not a reason (a first meeting, #338): up as long as a hint, sooner gone at any tap.
pub fn tell(line: &str, at: Vec2) {
    say(line, at, 12.0, None);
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

static POP: Local<Option<Pop>> = Local::new(None);
static MARKED_GO: Local<bool> = Local::new(false);

/// Whether this frame's popover button was a marked card's (Main's wish card, #694); reading it clears it.
pub fn marked_go() -> bool {
    MARKED_GO.take()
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
    let m = k.m;
    let mut cell = POP.with(|w| w.borrow_mut().take())?;
    let tap = !cell.fresh && tap_now();
    if tap { crate::ui::control::claim_press(); }
    cell.fresh = false;
    if tap && !cell.rect.contains(pointer()) {
        return None; // closes; the tap still reached whatever is under it
    }
    let w = 230.0;
    let wrapped: Vec<Vec<String>> = cell.lines.iter().enumerate().map(|(i, l)| wrap(Style::Body.px(if i == 0 { 15.0 } else { 13.0 } * m), l, (w - 28.0) * m)).collect();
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
            let (size, col) = if i == 0 { (15.0, SILVER) } else if lit { (14.0, SILVER) } else if later { (13.0, fade(LABEL, 0.5)) } else { (13.0, LABEL) };
            if lit && n == 0 {
                draw_circle(r.x + 8.0 * m, y - 5.0 * m, 3.0 * m, PINK);
            } else if done && n == 0 {
                text(Style::Label.tint(SILVER), "\u{2713}", vec2(r.x + 8.0 * m, y), 0.5);
            }
            text(Style::Body.px(size * m).tint(col), l, vec2(r.x + 14.0 * m, y), 0.0);
            y += 19.0 * m;
        }
        y += 6.0 * m;
    }
    cell.rect = r;
    if let Some((label, go)) = cell.go {
        let b = Rect::new(r.x + 18.0 * m, r.bottom() - 44.0 * m, r.w - 36.0 * m, 30.0 * m);
        Pill::secondary(b, label).scale(0.7).paint();
        if tap && grow(b, 8.0 * m).contains(pointer()) {
            control::landed(b);
            MARKED_GO.set(cell.mark.is_some());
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
    if tap { crate::ui::control::claim_press(); }
    let lines = wrap(Style::Speech, &cell.line, 124.0 * m); // narrow, so it stays a puff (mock SpeechBubbleB)
    let widest = lines.iter().map(|l| measure(Style::Speech, l) / m).fold(0.0, f32::max);
    let pill = cell.go.map_or(0.0, |(label, _)| measure(Style::Button.px(12.6 * m), label) / m + 46.0);
    let w = (widest.max(pill) + 44.0).clamp(110.0, 230.0);
    let h = 58.0 + 19.0 * lines.len() as f32 + if cell.go.is_some() { 38.0 } else { 0.0 };
    // above the tap, or below it near the top; always inside the phone
    let local = (cell.at - k.o) / m;
    let top = if local.y - h - 26.0 > 20.0 { local.y - h - 26.0 } else { local.y + 30.0 };
    let r = k.r((local.x - w / 2.0).clamp(10.0, 380.0 - w), top.min(834.0 - h), w, h);
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    let text_top = r.y + 30.0 * m;
    cloud(&k, r, &words, text_top, her.unwrap_or(cell.at));
    let mut ev = None;
    if let Some((label, go)) = cell.go {
        let b = Rect::new(r.center().x - pill * m / 2.0, text_top + (19.0 * lines.len() as f32 + 6.0) * m, pill * m, 32.0 * m);
        cell.btn = grow(b, 8.0 * m); // 48 mockup px tall
        Pill::primary(b, label).scale(0.7).paint(); // the bubble takes its own tap
        if tap && cell.btn.contains(pointer()) {
            control::landed(b);
            ev = Some(go);
        }
    }
    if !tap {
        BUBBLE.with(|w| *w.borrow_mut() = Some(cell));
    }
    ev
}


static SPEAKER: Local<Option<Vec2>> = Local::new(None);

/// Her rig calls this as it draws: where her face is this frame, so a bubble's dots point at her (#256).
pub fn speaker(face: Vec2) {
    SPEAKER.with(|s| s.set(Some(face)));
}

/// Where her face is this frame, if she is on screen.
pub fn her_face() -> Option<Vec2> {
    SPEAKER.with(|s| s.get())
}

/// Bumbleina's speech bubble (#256, mock SpeechBubbleB): a pearly cloud puff filling `r`, two thought dots
/// from its edge toward `toward`, and `lines` centred in plum script from `text_top`.
pub fn cloud(k: &Mock, r: Rect, lines: &[&str], text_top: f32, toward: Vec2) {
    let m = k.m;
    cloud_shape(k, r, Some(toward));
    let c = r.center();
    for (i, l) in lines.iter().enumerate() {
        text(Style::Speech.px(14.0 * m).tint(PLUM), l, vec2(c.x, text_top + (14.0 + 19.0 * i as f32) * m), 0.5);
    }
}

/// `cloud` for one line of hers, wrapped to fit: `w` mock px wide from mock point (`x`, `y`), as tall as its lines.
pub fn cloud_line(k: &Mock, x: f32, y: f32, w: f32, line: &str, toward: Vec2) {
    let lines = wrap(Style::Speech.px(14.0 * k.m), line, (w - 36.0) * k.m);
    let r = k.r(x, y, w, 30.0 + 19.0 * lines.len() as f32);
    cloud(k, r, &lines.iter().map(String::as_str).collect::<Vec<_>>(), r.y + 10.0 * k.m, toward);
}

/// The core and scalloped outline shared by a thought and the puffs it releases.
pub(crate) fn cloud_rim(r: Rect) -> (Rect, impl Iterator<Item = (Vec2, f32)>) {
    let c = r.center();
    let rp = r.h * 0.28;
    let (a, b) = (r.w / 2.0 - rp, r.h / 2.0 - rp);
    let core = Rect::new(c.x - a, c.y - b, 2.0 * a, 2.0 * b);
    let n = (8.0 * (a / b / 1.7).max(1.0)).round() as usize;
    let puffs = (0..n).map(move |i| {
        let ang = std::f32::consts::PI + i as f32 * TAU / n as f32;
        (c + vec2(ang.cos() * a, ang.sin() * b), rp * [0.93, 0.97, 1.06, 0.93, 1.0, 0.97, 1.02, 0.93][i % 8])
    });
    (core, puffs)
}

/// The cloud itself and, given `toward`, its two thought dots (the words are `cloud`'s; `thoughts` fades its own).
pub(crate) fn cloud_shape(k: &Mock, r: Rect, toward: Option<Vec2>) {
    let m = k.m;
    let c = r.center();
    let rp = r.h * 0.28;
    let (core, rim) = cloud_rim(r);
    let mut puffs: Vec<_> = rim.collect();
    if let Some(toward) = toward {
        puffs.extend(thought_dots(c, vec2(r.w, r.h) / 2.0, toward, m));
    }
    for (grow_by, alpha) in [(6.0, 0.14), (3.0, 0.24)] {
        for &(p, rad) in &puffs {
            draw_circle(p.x, p.y, rad + grow_by * m, GLOW_LAVENDER.with_alpha(alpha));
        }
    }
    for (shrink, lift, col) in [(1.0, 0.0, PEARL), (0.86, 0.1, PEARL_HI)] {
        for &(p, rad) in &puffs {
            draw_circle(p.x, p.y - rad * lift, rad * shrink, col);
        }
        draw_rectangle(core.x, core.y - rp * lift, core.w, core.h, col);
    }
    draw_circle(c.x - core.w * 0.175, c.y - core.h * 0.35, rp * 0.7, WHITE.with_alpha(0.7)); // the pearly sheen
}

/// The two thought dots: just off the cloud (centre `c`, half-size `half`) toward `toward`, never past it.
fn thought_dots(c: Vec2, half: Vec2, toward: Vec2, m: f32) -> [(Vec2, f32); 2] {
    let dir = (toward - c).try_normalize().unwrap_or(vec2(-0.7, 0.7));
    let edge = c + dir / ((dir.x / half.x).powi(2) + (dir.y / half.y).powi(2)).sqrt();
    let room = ((toward - edge).dot(dir) / (34.0 * m)).clamp(0.4, 1.0);
    [(edge + dir * 12.0 * m * room, 7.0 * m), (edge + dir * 28.0 * m * room, 4.5 * m)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_eats_only_its_button() {
        let _serial = crate::ui::local::serial();
        let mut b = Bubble { line: String::new(), at: Vec2::ZERO, since: 0.0, fresh: false, life: 3.0, go: None, btn: Rect::new(10.0, 10.0, 50.0, 30.0) };
        assert!(!b.eats(vec2(20.0, 20.0)), "no button: every press passes through");
        b.go = Some(("go", Event::Garden));
        assert!(b.eats(vec2(20.0, 20.0)));
        assert!(!b.eats(vec2(200.0, 20.0)), "off the button passes through");
    }

    #[test]
    fn thought_dots_head_for_the_speaker() {
        let _serial = crate::ui::local::serial();
        let c = vec2(100.0, 100.0);
        let [(d1, r1), (d2, r2)] = thought_dots(c, vec2(60.0, 40.0), vec2(300.0, 100.0), 1.0);
        assert!(d1.x > 160.0 && d2.x > d1.x && r2 < r1, "off the right edge, the small dot further out");
        let [(d1, _), _] = thought_dots(c, vec2(60.0, 40.0), vec2(100.0, 400.0), 1.0);
        assert!(d1.y > 140.0 && (d1.x - 100.0).abs() < 1.0, "below the cloud for a tap below it");
    }

    #[test]
    fn popover_eats_its_card_only_once_shown() {
        let _serial = crate::ui::local::serial();
        let mut p = Pop { lines: vec![], at: Vec2::ZERO, fresh: false, go: None, rect: Rect::new(10.0, 10.0, 50.0, 30.0), mark: None };
        assert!(p.eats(vec2(20.0, 20.0)), "inside the card is eaten");
        assert!(!p.eats(vec2(200.0, 20.0)), "outside closes it and passes through");
        p.fresh = true;
        assert!(!p.eats(vec2(20.0, 20.0)), "a fresh popover is not eaten");
    }

    #[test]
    fn hold_bubble_survives_the_press() {
        let _serial = crate::ui::local::serial();
        let b = Bubble { line: "hi".into(), at: Vec2::ZERO, since: 0.0, fresh: false, life: 3.0, go: None, btn: Rect::default() };
        BUBBLE.with(|w| *w.borrow_mut() = Some(b));
        hold_bubble();
        assert!(BUBBLE.with(|w| w.borrow().as_ref().unwrap().fresh), "a held bubble ignores this frame's tap");
        hush();
        hold_bubble(); // no bubble: nothing to hold
        assert!(BUBBLE.with(|w| w.borrow().is_none()));
    }
}
