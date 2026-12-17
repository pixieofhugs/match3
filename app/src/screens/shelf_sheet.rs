//! The shelf sheet (#1304), over FocusSetup: "what are we doing?". One list of items (`Shelf`); a long hold on one makes
//! it the focus, a quick tap hangs it on (or takes it off) this session's break list as a charm (blue tick). A pencil
//! turns on edit mode (the tiles wiggle, a tap opens the edit card). Shown habits can be the focus too.
//! Tapping one explains that she has learned it. The sheet closes on a swipe down or the "done" plate.
//! The first open plays a ghost hand through both gestures, once.
use super::*;
use crate::ui::local::Local;
use crate::ui::motion;
use coven_meta::body_charm::{self, Glyph};
use coven_meta::shelf::CAP;
use coven_meta::tutorial;
use coven_meta::Save;
use focus_setup::FocusPick;
use ui::control::{self, HoldTap, Locket, Pill, Plate};

const RISE: f32 = 0.35;
const FALL: f32 = 0.22;
const COLS: usize = 5; // five across keeps a full shelf (CAP 16) to four rows, under the dial
const TILE_R: f32 = 29.0;
const ROW: f32 = 98.0;
/// The tile pitch in mock px: a tile's hit box and label are never wider, so neighbours never overlap.
const PITCH: f32 = 374.0 / COLS as f32;
/// The most grid rows the panel shows; more scroll, a row at a time ("more"), so it never climbs over Bumbleina.
const ROWS: usize = 4;
const HEAD: f32 = 78.0;
const FOOT: f32 = 78.0;
/// The ghost hand's whole show, in seconds, and the step ids that mark it and the captions seen.
const SHOW: f32 = 5.0;
const TUT: &str = "shelf:tut";
const OPENS: [&str; 3] = ["shelf:open1", "shelf:open2", "shelf:open3"];
const FOCUS_CAP: &str = "hold: our focus";
const CHARM_CAP: &str = "tap: along the way";

/// The edit card's draft: an item (`id`) or a new one.
#[derive(Clone)]
struct Draft {
    id: Option<u32>,
    name: String,
    glyph: Glyph,
    moving: bool,
    hidden: bool,
    typing: bool,
}

struct Sheet {
    /// When it opened, and when it began to close.
    at: Option<f32>,
    shut: Option<f32>,
    edit: bool,
    card: Option<Draft>,
    /// The item that shook when it could not join the break list, and when.
    shake: Option<(u32, f32)>,
    /// Gold sparkles from a made focus: where, when.
    sparks: Vec<(Vec2, f32)>,
    /// When the ghost hand's show began (it may be in the future while the sheet rises).
    tut: Option<f32>,
    captions: bool,
    dirty: bool,
    /// The first grid row showing, when the shelf is taller than `ROWS`.
    scroll: usize,
    /// Hidden items that were on the break list this open: their tiles stay until it closes, so a mis-tap can be undone.
    kept: Vec<u32>,
}

static SHEET: Local<Sheet> = Local::new(Sheet { at: None, shut: None, edit: false, card: None, shake: None, sparks: Vec::new(), tut: None, captions: false, dirty: false, scroll: 0, kept: vec![] });

/// Log mode (#1452), BreakOver's "something else": a tick logs the item as a charm instead of picking it. Whether it is
/// on, and the name ticked (or newly written) that `take_logged` has yet to hand over.
static LOG: Local<(bool, Option<String>)> = Local::new((false, None));

/// Whether the sheet is up (FocusSetup answers nothing under it).
pub fn is_open() -> bool {
    SHEET.with_borrow(|s| s.at.is_some())
}

/// Whether anything on the shelf changed since the last call: the caller writes the save.
pub fn take_dirty() -> bool {
    SHEET.with_borrow_mut(|s| std::mem::take(&mut s.dirty))
}

/// Raises the sheet. The first time, the ghost hand shows both gestures; the captions stay on for the first three opens.
pub fn open(save: &mut Save) {
    control::swallow_press();
    save.sync_shelf();
    let opens = OPENS.iter().filter(|o| save.hints.iter().any(|h| h == *o)).count();
    if let Some(o) = OPENS.get(opens) {
        save.hints.push(o.to_string());
    }
    let now = get_time() as f32;
    let show = tutorial::due(save, TUT) && ["tidy", "stretch"].iter().all(|n| save.shelf.by_name(n).is_some_and(|i| !i.hidden));
    SHEET.set(Sheet { at: Some(now), shut: None, edit: false, card: None, shake: None, sparks: vec![], tut: show.then_some(now + RISE + 0.3), captions: opens < OPENS.len(), dirty: false, scroll: 0, kept: vec![] });
}

/// Raises the sheet in log mode: no focus, no ghost hand, no captions. The first tick or new item closes it.
pub fn open_log(save: &mut Save) {
    control::swallow_press();
    save.sync_shelf();
    SHEET.set(Sheet { at: Some(get_time() as f32), shut: None, edit: false, card: None, shake: None, sparks: vec![], tut: None, captions: false, dirty: false, scroll: 0, kept: vec![] });
    LOG.set((true, None));
}

/// The charm she logged from the sheet in log mode, once: a shelf item's own charm, else one made from the item.
pub fn take_logged(save: &Save) -> Option<body_charm::BodyCharm> {
    let name = LOG.with_borrow_mut(|l| l.1.take())?;
    let item = save.shelf.by_name(&name)?;
    Some(save.body_charms.pool().into_iter().find(|c| c.name == name).unwrap_or_else(|| body_charm::BodyCharm::new(&name, item.glyph, item.gem)))
}

/// Android's back: the edit card first, then the sheet. False when the sheet isn't up, so back goes on to the screen.
pub fn back(save: &mut Save) -> bool {
    if !is_open() {
        return false;
    }
    if SHEET.with_borrow(|s| s.card.is_some()) {
        SHEET.with_borrow_mut(|s| s.card = None);
        stop_typing();
    } else {
        close(save);
    }
    true
}

/// Puts the sheet away at once: FocusSetup was left (a face-down Begin) with it up.
pub fn reset() {
    SHEET.with_borrow_mut(|s| (s.at, s.shut, s.card) = (None, None, None));
    LOG.set((false, None));
    stop_typing();
}

fn close(save: &mut Save) {
    save.sync_shelf();
    SHEET.with_borrow_mut(|s| {
        s.shut.get_or_insert(get_time() as f32);
        s.card = None;
    });
    stop_typing();
}

/// Whether the Android keyboard is up (kept on every platform, so tests can see it).
static KEYBOARD: Local<bool> = Local::new(false);

fn type_name(on: bool) {
    KEYBOARD.set(on);
    SHEET.with_borrow_mut(|s| s.card.iter_mut().for_each(|c| c.typing = on));
    #[cfg(target_os = "android")]
    macroquad::miniquad::window::show_keyboard(on);
}

/// Hides the keyboard. Every exit clears the card first, so this can't ask the card whether it was typing.
fn stop_typing() {
    type_name(false);
}

/// One tile: just focus, an item (`true`: hidden, drawn dim, while editing or while it is still on the break list), or the "add" slot.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tile {
    Plain,
    Item(u32, bool),
    Add,
}

fn tiles(save: &Save, edit: bool, kept: &[u32]) -> Vec<Tile> {
    let mut v = vec![Tile::Plain];
    v.extend(save.shelf.shown().map(|i| Tile::Item(i.id, false)));
    // a hidden item still on the break list keeps its tile, or nothing could take it off
    let picked: Vec<String> = save.body_charms.picked().into_iter().map(|c| c.name).collect();
    v.extend(save.shelf.items.iter().filter(|i| i.hidden && (edit || picked.contains(&i.name) || kept.contains(&i.id))).map(|i| Tile::Item(i.id, true)));
    if save.shelf.shown().count() < CAP {
        v.push(Tile::Add);
    }
    v
}

/// The sheet's height in mock px for `n` tiles.
fn height(n: usize) -> f32 {
    HEAD + n.div_ceil(COLS).min(ROWS) as f32 * ROW + FOOT
}

/// How far the grid can scroll, in rows, for `n` tiles.
fn max_scroll(n: usize) -> usize {
    n.div_ceil(COLS).saturating_sub(ROWS)
}

/// Whether tile `i` is in the rows showing from row `scroll`.
fn showing(i: usize, scroll: usize) -> bool {
    (scroll..scroll + ROWS).contains(&(i / COLS))
}

/// Tile `i`'s centre in mock px, for a sheet of `n` tiles scrolled to row `scroll`.
fn centre(i: usize, n: usize, scroll: usize) -> Vec2 {
    let top = 844.0 - height(n);
    vec2(8.0 + 374.0 * ((i % COLS) as f32 + 0.5) / COLS as f32, top + HEAD + (i / COLS) as f32 * ROW - scroll as f32 * ROW + TILE_R)
}

/// The arc of a ring from the top, `frac` of the way round clockwise.
fn arc(c: Vec2, r: f32, frac: f32) -> Vec<Vec2> {
    let n = (48.0 * frac).ceil().max(2.0) as usize;
    (0..=n).map(|i| c + Vec2::from_angle(-TAU / 4.0 + frac * TAU * i as f32 / n as f32) * r).collect()
}

/// What one tile shows this frame.
struct Look<'a> {
    glyph: Option<Glyph>,
    name: &'a str,
    focus: bool,
    charm: bool,
    dim: bool,
    /// The hold ring's fill, 0 to 1.
    fill: f32,
    caption: Option<&'a str>,
}

fn tile(jw: &Jewels, c: Vec2, m: f32, now: f32, l: &Look) {
    let r = TILE_R * m;
    let a = if l.dim { 0.4 } else { 1.0 };
    let glow = (l.focus || l.fill > 0.0).then_some(STAR_GOLD);
    if l.fill > 0.0 || l.focus {
        jw.glow(c, r * 1.9, fade(STAR_GOLD, 0.25 + 0.2 * l.fill + 0.05 * (now * 3.0).sin()));
    }
    screens::locket(jw, c, r, m, a, glow, false);
    let col = if l.focus { STAR_GOLD } else { fade(SILVER, 0.95 * a) };
    match l.glyph {
        Some(g) => icon::body(g, &l.name.chars().take(1).collect::<String>(), c, r * 1.15, col, l.focus || l.charm),
        None => icon::draw(Icon::Focus, c, r * 1.1, col), // "just focus"
    }
    if l.focus {
        outline(&circle_pts(c, r + 4.0 * m, 56), 2.6 * m, STAR_GOLD);
    }
    if l.fill > 0.0 {
        outline(&arc(c, r + 4.0 * m, l.fill), 3.6 * m, fade(STAR_GOLD, 0.95));
    }
    if l.charm {
        let b = c + vec2(r * 0.72, -r * 0.72);
        icon::badge(b, 9.5 * m, STAR_BLUE, (WHITE, 1.5 * m), |b| icon::draw(Icon::Tick, b, 12.0 * m, OUTLINE));
    }
    let base = c + vec2(0.0, r + 17.0 * m);
    let pen = Style::Label.px(12.5 * m).tint(fade(SILVER, a));
    text(pen.fit(l.name, PITCH * 0.94 * m), l.name, base, 0.5);
    let sub = if l.focus && l.glyph.is_some() { Some(("our focus", STAR_GOLD)) } else { l.caption.map(|c| (c, LABEL)) };
    if let Some((s, col)) = sub {
        text(Style::Small.px(10.0 * m).tint(col).fit(s, PITCH * 0.97 * m), s, base + vec2(0.0, 13.0 * m), 0.5);
    }
}

/// Gold sparkles leaving a made focus: eight flying out and fading over 0.7 s.
fn burst(sparks: &mut Vec<(Vec2, f32)>, m: f32, now: f32) {
    sparks.retain(|&(_, t)| now - t < 0.7);
    for &(c, t) in sparks.iter() {
        let u = (now - t) / 0.7;
        for i in 0..8 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 8.0 + 0.4) * (14.0 + 46.0 * motion::out(u)) * m;
            jewel::sparkle(p, 9.0 * m * (1.0 - u), now * 40.0, fade(STAR_GOLD, 1.0 - u));
        }
    }
}

/// The item's gem in `LIGHT`/gem order.
fn gem_of(save: &Save, id: u32) -> usize {
    save.shelf.item(id).map_or(0, |i| i.gem as usize % 6)
}

/// Draws the sheet if it is up, and answers its taps and holds. `pick` is FocusSetup's dial (a made focus winds it).
pub fn draw(jw: &Jewels, save: &mut Save, pick: &mut FocusPick) {
    let Some(at) = SHEET.with_borrow(|s| s.at) else { return };
    control::claim_press(); // the raised sheet owns input until it closes
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let (shut, edit, tut0) = SHEET.with_borrow(|s| (s.shut, s.edit, s.tut));
    let u = match shut {
        Some(s0) => 1.0 - ((now - s0) / FALL).min(1.0),
        None => ((now - at) / RISE).clamp(0.0, 1.0),
    };
    let log = LOG.with_borrow(|l| l.0);
    if shut.is_some() && u <= 0.0 {
        LOG.with_borrow_mut(|l| l.0 = false);
        return SHEET.set(Sheet { at: None, shut: None, edit: false, card: None, shake: None, sparks: vec![], tut: None, captions: false, dirty: SHEET.with_borrow(|s| s.dirty), scroll: 0, kept: vec![] });
    }
    let e = motion::out(u);
    let picked_hidden: Vec<u32> = tiles(save, false, &[]).into_iter().filter_map(|t| if let Tile::Item(id, true) = t { Some(id) } else { None }).collect();
    SHEET.with_borrow_mut(|s| {
        for id in picked_hidden {
            if !s.kept.contains(&id) {
                s.kept.push(id);
            }
        }
    });
    let mut all = tiles(save, edit, &SHEET.with_borrow(|s| s.kept.clone()));
    if log {
        all.retain(|t| *t != Tile::Plain); // no "just focus" here: it is a place to log, not to pick
    }
    let scroll = SHEET.with_borrow_mut(|s| { s.scroll = s.scroll.min(max_scroll(all.len())); s.scroll });
    let h = height(all.len());
    let slide = (1.0 - e) * (h + 24.0) * m;
    let panel = k.r(8.0, 844.0 - h, 374.0, h + 40.0);
    let panel = Rect::new(panel.x, panel.y + slide, panel.w, panel.h);
    let (w, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, sh, fade(BLACK, 0.6 * e));
    rrect_fill(panel, 24.0 * m, |_| PLATE_DEEP);
    sv(panel, 24.0 * m, m);
    let mid = panel.x + panel.w / 2.0;
    draw_rectangle(mid - 20.0 * m, panel.y + 9.0 * m, 40.0 * m, 4.0 * m, fade(SILVER, 0.5)); // the pull handle
    text(Style::Heading.px(22.0 * m).tint(SILVER), if edit { "which one?" } else if log { "what else did you do?" } else { "what are we doing?" }, vec2(mid, panel.y + 48.0 * m), 0.5);

    // the ghost hand's show, or the live sheet
    let tut = tut0.map(|t0| now - t0).filter(|t| *t < SHOW);
    let waiting = tut0.is_some_and(|t0| now < t0) && shut.is_none();
    let live = shut.is_none() && e >= 1.0 && !waiting && SHEET.with_borrow(|s| s.card.is_none());
    if tut0.is_some() && tut.is_none() && !waiting {
        SHEET.with_borrow_mut(|s| s.tut = None);
        tutorial::seen(save, TUT);
        SHEET.with_borrow_mut(|s| s.dirty = true);
    }
    let skip = (tut.is_some() || waiting) && now - at > 0.05 && control::any_tap(); // not the press that opened it
    if skip {
        control::swallow_press();
        SHEET.with_borrow_mut(|s| s.tut = None);
        tutorial::seen(save, TUT);
        SHEET.with_borrow_mut(|s| s.dirty = true);
    }
    let live = live && tut.is_none() && !skip;

    let (shake, captions) = SHEET.with_borrow(|s| (s.shake, s.captions));
    let task = save.shelf.task;
    let picks: Vec<String> = save.body_charms.picked().into_iter().map(|c| c.name).collect();
    // the ghost's tap always ends on a tick: one tap hangs stretch on, or (already on) off at 2.9 s and on again at 3.4 s
    let once = !picks.iter().any(|p| p == "stretch");
    let mut act: Option<(usize, HoldTap)> = None;
    for (i, t) in all.iter().enumerate() {
        if !showing(i, scroll) {
            continue;
        }
        let base = centre(i, all.len(), scroll);
        let mut c = k.p(base.x, base.y) + vec2(0.0, slide);
        if edit && !matches!(t, Tile::Plain | Tile::Add) {
            c += vec2((now * 14.0 + i as f32 * 1.7).sin() * 1.7 * m, (now * 11.0 + i as f32).cos() * 1.0 * m);
        }
        if let Tile::Item(id, _) = t {
            if let Some((_, t0)) = shake.filter(|(sid, t0)| sid == id && now - t0 < 0.5) {
                c.x += (now * 70.0).sin() * 5.0 * m * (1.0 - (now - t0) / 0.5);
            }
        }
        let hit = Rect::new(c.x - PITCH / 2.0 * m, c.y - 36.0 * m, PITCH * m, 96.0 * m);
        let res = if live { control::hold_or_tap(hit) } else { HoldTap::default() };
        // what the ghost hand is doing on this tile, if anything
        let ghost = |name: &str| matches!(t, Tile::Item(id, _) if save.shelf.item(*id).is_some_and(|i| i.name == name));
        let (mut fill, mut focus, mut charm, mut caption) = (res.fill, false, false, None);
        let (name, glyph);
        match t {
            Tile::Plain => {
                (name, glyph) = ("just focus", None);
                focus = task.is_none() && !edit && tut.is_none_or(|gt| gt < 1.6);
            }
            Tile::Item(id, hid) => {
                if *hid && !edit {
                    (fill, caption) = (0.0, Some("hidden")); // it can't be the focus: no ring, only the tick to undo
                }
                if log {
                    fill = 0.0; // a hold makes no focus here
                }
                let it = save.shelf.item(*id);
                name = it.map_or("", |i| i.name.as_str());
                glyph = it.map(|i| i.glyph);
                focus = !log && task == Some(*id);
                charm = !log && !focus && picks.iter().any(|p| p == name); // the focus is no charm in the break row (#1356)
            }
            Tile::Add => (name, glyph) = ("add", None),
        }
        if (captions || tut.is_some()) && task.is_none() && !edit { // a made task or the edit card has outgrown the hints
            if name == "tidy" {
                caption = Some(FOCUS_CAP);
            } else if name == "stretch" {
                caption = Some(CHARM_CAP);
            }
        }
        if let Some(gt) = tut {
            if ghost("tidy") {
                fill = fill.max(((gt - 1.0) / 0.5).clamp(0.0, 1.0));
                focus |= gt > 1.6;
                if gt > 1.6 && gt < 1.7 {
                    SHEET.with_borrow_mut(|s| s.sparks.push((c, now)));
                }
            }
            if ghost("stretch") {
                charm = if once { gt > 3.0 } else { !(2.9..3.4).contains(&gt) };
            }
        }
        if matches!(t, Tile::Add) {
            dotted_ring(&circle_pts(c, TILE_R * m, 40), 5.0 * m, 1.0 * m, fade(SILVER, 0.8));
            text_mid(Style::Heading.px(26.0 * m).tint(SILVER), "+", c, 0.5);
            text(Style::Label.px(12.5 * m).tint(SILVER), "add", c + vec2(0.0, (TILE_R + 17.0) * m), 0.5);
        } else {
            let dim = matches!(t, Tile::Item(_, true));
            tile(jw, c, m, now, &Look { glyph, name, focus, charm, dim, fill, caption: caption.filter(|_| !focus) });
            if edit && matches!(t, Tile::Item(..)) {
                let b = c + vec2(-TILE_R * 0.72, -TILE_R * 0.72) * m;
                icon::badge(b, 9.0 * m, PILL_DARK, (LAMP, 1.3 * m), |b| icon::body(Glyph::Pencil, "", b, 12.0 * m, LAMP, false));
            }
        }
        if res.held || res.tapped {
            act = Some((i, res));
        }
    }

    // the ghost hand: holds tidy, lifts, taps stretch
    if let Some(gt) = tut {
        let spot = |n: &str| all.iter().position(|t| matches!(t, Tile::Item(id, _) if save.shelf.item(*id).is_some_and(|i| i.name == n))).filter(|&i| showing(i, scroll)).map(|i| { let b = centre(i, all.len(), scroll); k.p(b.x, b.y) + vec2(0.0, slide) });
        if let (Some(tidy), Some(water)) = (spot("tidy"), spot("stretch")) {
            let away = vec2(56.0, 70.0) * m;
            let tip = if gt < 0.7 {
                (tidy + away).lerp(tidy, motion::out(gt / 0.7))
            } else if gt < 2.0 {
                tidy
            } else if gt < 2.6 {
                tidy.lerp(water, motion::out((gt - 2.0) / 0.6))
            } else {
                water
            };
            let down = if once { 2.85 } else if gt < 3.15 { 2.75 } else { 3.25 };
            let press = if (down..down + 0.25).contains(&gt) { 1.0 - (gt - down).min(0.12) / 0.12 * 0.1 } else { 1.0 };
            let fade_out = ((SHOW - gt) / 0.5).clamp(0.0, 1.0);
            crate::stage::layer(fade_out);
            control::hand(tip, 40.0 * m * press);
            crate::stage::layer(1.0);
        }
    }
    // the pencil, and what a press did
    let pc = k.p(350.0, 844.0 - h + 34.0) + vec2(0.0, slide);
    let pencil = Locket::new(pc, 16.0 * m, 4).ring(false).state(if edit { ui::state::State::Selected } else { ui::state::State::Normal });
    if live && pencil.draw(jw, &|c| icon::body(Glyph::Pencil, "", c, 22.0 * m, WHITE, edit)).tapped {
        SHEET.with_borrow_mut(|s| s.edit = !edit);
    } else if !live {
        pencil.draw(jw, &|c| icon::body(Glyph::Pencil, "", c, 22.0 * m, WHITE, edit));
    }
    // taller than the panel: "more" brings up the next row, and at the end goes back to the top
    if live && max_scroll(all.len()) > 0 {
        let more = k.r(16.0, 844.0 - h + 20.0, 74.0, 30.0);
        Pill::secondary(more, if scroll >= max_scroll(all.len()) { "top" } else { "more" }).scale(0.8).paint();
        if control::tap(more, None).tapped {
            SHEET.with_borrow_mut(|s| s.scroll = if scroll >= max_scroll(all.len()) { 0 } else { scroll + 1 });
        }
    }
    if let Some((i, res)) = act {
        let b = centre(i, all.len(), scroll);
        press(save, pick, all[i], k.p(b.x, b.y), res, edit, m);
    }

    SHEET.with_borrow_mut(|s| burst(&mut s.sparks, m, now));

    // done: the plate that closes it
    let done = Plate::new(k.r(95.0, 844.0 - 62.0, 200.0, 50.0), "done", Gem::LOCKED).draw(jw);
    let done = done.tapped && live;
    if shut.is_none() && (done || (live && (outside_tap(&k, 844.0 - h, false, Rect::default()) || control::pulled_down(panel, 60.0)))) {
        close(save);
    }
    if SHEET.with_borrow(|s| s.card.is_some()) {
        card(jw, &k, save);
    }
}

/// A hold or a tap on tile `t`.
fn press(save: &mut Save, pick: &mut FocusPick, t: Tile, c: Vec2, res: HoldTap, edit: bool, m: f32) {
    let now = get_time() as f32;
    let mut dirty = false;
    match t {
        Tile::Add if res.tapped => open_card(None, save),
        Tile::Plain if !edit && (res.held || res.tapped) => {
            dirty = save.shelf.set_task(None);
            if res.held {
                SHEET.with_borrow_mut(|s| s.sparks.push((c, now)));
                crate::platform::buzz(save.sounds[2], crate::platform::Buzz::LongPress);
            }
        }
        Tile::Item(id, _) if edit && res.tapped => open_card(Some(id), save),
        Tile::Item(id, _) if res.tapped && !edit && LOG.with_borrow(|l| l.0) => {
            let name = save.shelf.item(id).map(|i| i.name.clone());
            LOG.with_borrow_mut(|l| l.1 = name);
            close(save);
        }
        Tile::Item(id, _) if res.held && !edit && !LOG.with_borrow(|l| l.0) => {
            if save.shelf.set_task(Some(id)) {
                let name = save.shelf.item(id).map(|i| i.name.clone()).unwrap_or_default();
                save.body_charms.make_task(&name); // the task is no charm in the break row (#1356)
                pick.glide = save.shelf.minutes(id).filter(|&n| n != pick.minutes);
                SHEET.with_borrow_mut(|s| s.sparks.push((c, now)));
                crate::platform::buzz(save.sounds[2], crate::platform::Buzz::LongPress);
                dirty = true;
            }
        }
        Tile::Item(id, _) if res.tapped && !edit => {
            let Some(item) = save.shelf.item(id) else { return };
            let name = &item.name;
            let refuse = |line| {
                SHEET.with_borrow_mut(|s| s.shake = Some((id, now)));
                speak(line, c - vec2(0.0, 70.0 * m));
                crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Invalid);
            };
            if save.body_charms.pool().iter().all(|charm| &charm.name != name) {
                refuse(coven_meta::copy::shelf::HABIT);
            } else if save.shelf.task != Some(id) {
                if save.body_charms.picked().iter().any(|charm| &charm.name == name) {
                    dirty = save.body_charms.drop_pick(name);
                    if !dirty { why_not("one charm stays along the way~"); }
                } else if save.body_charms.add_pick(name) {
                    dirty = true;
                } else {
                    refuse(coven_meta::copy::shelf::PLENTY);
                }
            }
        }
        _ => {}
    }
    if dirty {
        SHEET.with_borrow_mut(|s| s.dirty = true);
    }
}

fn open_card(id: Option<u32>, save: &Save) {
    let d = match id.and_then(|i| save.shelf.item(i)) {
        Some(i) => Draft { id: Some(i.id), name: i.name.clone(), glyph: i.glyph, moving: i.moving, hidden: i.hidden, typing: false },
        None => Draft { id: None, name: String::new(), glyph: Glyph::Star, moving: false, hidden: false, typing: false },
    };
    SHEET.with_borrow_mut(|s| s.card = Some(d));
}

/// "keep it": saves the draft; true once it took. A new item in log mode is the one she logged (it pays like the rest) and the sheet closes.
fn keep_card(save: &mut Save, d: &Draft, name: &str) -> bool {
    let ok = match d.id {
        Some(id) => {
            let named = save.shelf.item(id).is_some_and(|i| i.name == name) || save.rename_item(id, name);
            named && save.shelf.set_glyph(id, d.glyph) && save.shelf.set_moving(id, d.moving)
        }
        None => save.shelf.add(name, d.glyph, (save.shelf.items.len() % 6) as u8, d.moving),
    };
    if ok {
        save.sync_shelf();
        if d.id.is_none() && LOG.with_borrow(|l| l.0) {
            LOG.with_borrow_mut(|l| l.1 = Some(name.to_string()));
            close(save);
        }
        SHEET.with_borrow_mut(|s| (s.dirty, s.card) = (true, None));
    }
    ok
}

/// The edit card: a name, an icon, "moving", and hide / delete; "save" keeps it.
fn card(jw: &Jewels, k: &Mock, save: &mut Save) {
    let (m, now) = (k.m, get_time() as f32);
    let Some(mut d) = SHEET.with_borrow(|s| s.card.clone()) else { return };
    let (w, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, sh, fade(BLACK, 0.45));
    let r = k.r(20.0, 150.0, 350.0, 520.0);
    rrect_fill(r, 24.0 * m, |_| PLATE_DEEP);
    sv(r, 24.0 * m, m);
    let mid = r.x + r.w / 2.0;
    text(Style::Heading.px(21.0 * m).tint(SILVER), if d.id.is_some() { "make it yours" } else { "a new one" }, vec2(mid, r.y + 40.0 * m), 0.5);
    let hint = Style::Small.px(11.0 * m).tint(LABEL);
    text(hint, "name", vec2(r.x + 26.0 * m, r.y + 72.0 * m), 0.0);
    let pen = Style::Body.px(17.0 * m).tint(SILVER);
    if d.typing && super::create::keys_into(&mut d.name, |t| t.chars().count() <= 14 && measure(pen, t) <= 250.0 * m) {
        d.typing = false;
        #[cfg(target_os = "android")]
        macroquad::miniquad::window::show_keyboard(false);
    }
    let field = k.r(36.0, 232.0, 318.0, 38.0);
    let base = vec2(field.x + 14.0 * m, field.y + 26.0 * m);
    let tf = control::TextField::new(field, d.typing, base + vec2(measure(pen, &d.name) + 3.0 * m, 0.0), 17.0 * m).boxed(14.0 * m);
    tf.back();
    text(pen, &d.name, base, 0.0);
    if tf.draw().tapped {
        d.typing = true;
        #[cfg(target_os = "android")]
        macroquad::miniquad::window::show_keyboard(true);
    }
    // the icon: a swipeable two-row shelf, the picked one lit
    text(hint, "icon", vec2(r.x + 26.0 * m, r.y + 136.0 * m), 0.0);
    let area = k.r(26.0, 296.0, 338.0, 150.0);
    let gem = d.id.map_or(0, |i| gem_of(save, i));
    let none = Rect::new(0.0, 0.0, 0.0, 0.0);
    let used = swish::tray_rows(jw, k, 26, body_charm::ALL.len(), area, none, false, 2, (area.y + 26.0 * m, 64.0 * m, 62.0 * m), &|_| false, &|i, c, a, _| {
        if a > 0.0 {
            let on = body_charm::ALL[i] == d.glyph;
            if on {
                jw.glow(c, 30.0 * m, fade(WHITE, 0.5));
            }
            screens::locket(jw, c, 21.0 * m, m, 1.0, on.then_some(LIGHT[gem]), false);
            icon::body(body_charm::ALL[i], "", c, 26.0 * m, if on { STAR_GOLD } else { SILVER }, on);
        }
    }, body_charm::ALL.iter().position(|g| *g == d.glyph).unwrap_or(0)); // opens on the page holding the current pick
    if let Some((i, _, _)) = used {
        d.glyph = body_charm::ALL[i];
    }
    // moving: a task she does on her feet skips face-down
    let moving = if d.moving { Pill::primary(k.r(36.0, 458.0, 150.0, 34.0), "moving") } else { Pill::secondary(k.r(36.0, 458.0, 150.0, 34.0), "moving") };
    moving.paint();
    if control::tap(k.r(36.0, 458.0, 150.0, 34.0), None).tapped {
        d.moving = !d.moving;
    }
    if let Some(id) = d.id {
        let (lab, why) = if d.hidden { ("show", "") } else { ("hide", "") };
        let _ = why;
        Pill::secondary(k.r(204.0, 458.0, 150.0, 34.0), lab).paint();
        if control::tap(k.r(204.0, 458.0, 150.0, 34.0), None).tapped {
            if save.shelf.set_hidden(id, !d.hidden) {
                SHEET.with_borrow_mut(|s| (s.dirty, s.card) = (true, None));
                save.sync_shelf();
                return stop_typing();
            }
            why_not("the shelf is full! hide one first");
        }
        let starter = save.shelf.item(id).is_some_and(|i| i.starter);
        if !starter {
            text(Style::Small.px(11.0 * m).tint(LABEL), "your own: it can go", vec2(r.x + 26.0 * m, r.y + 413.0 * m), 0.0);
            let del = k.r(238.0, 504.0, 116.0, 30.0);
            Pill::secondary(del, "delete").scale(0.8).paint();
            if control::tap(del, None).tapped {
                save.remove_item(id);
                save.sync_shelf();
                SHEET.with_borrow_mut(|s| (s.dirty, s.card) = (true, None));
                return stop_typing();
            }
        }
    }
    let keep = Plate::new(k.r(36.0, 606.0, 318.0, 50.0), "keep it", Gem::LOCKED).draw(jw);
    let outside = outside_tap(k, 150.0, false, Rect::default());
    if keep.tapped {
        let name = d.name.trim().to_string();
        if keep_card(save, &d, &name) {
            return stop_typing();
        }
        why_not(if name.is_empty() { "name it first~" } else if d.id.is_none() && save.shelf.shown().count() >= CAP { "the shelf is full! hide one first" } else { "another one has that name!" });
    } else if outside {
        SHEET.with_borrow_mut(|s| s.card = None);
        return stop_typing();
    }
    let _ = now;
    SHEET.with_borrow_mut(|s| s.card = Some(d));
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::body_charm::PICKS;

    #[test]
    fn the_sheet_fits_a_full_shelf_under_the_dial() {
        let _serial = crate::ui::local::serial();
        // a full shelf, just focus and every hidden pick: more than four rows, which scroll
        for n in [CAP + 2, CAP + 1 + PICKS, CAP + 1 + PICKS + 10] {
            assert!(844.0 - height(n) > 260.0, "{n} tiles: four rows at most leave Bumbleina showing");
            for scroll in 0..=max_scroll(n) {
                for i in (0..n).filter(|&i| showing(i, scroll)) {
                    let c = centre(i, n, scroll);
                    assert!(c.x > 8.0 + TILE_R && c.x < 382.0 - TILE_R);
                    assert!(c.y - TILE_R > 844.0 - height(n) + HEAD - 1.0, "tile {i} is under the heading");
                    assert!(c.y + TILE_R + 30.0 < 844.0 - FOOT + 12.0, "tile {i}'s label clears the done plate");
                }
            }
        }
        assert_eq!(max_scroll(CAP + 1 + PICKS), 1);
    }

    #[test]
    fn tiles_are_just_focus_the_shown_items_and_add_until_the_shelf_is_full() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        let t = tiles(&save, false, &[]);
        let shown = save.shelf.shown().count();
        assert_eq!((t.len(), t[0], *t.last().unwrap()), (shown + 2, Tile::Plain, Tile::Add));
        let id = save.shelf.by_name("work").unwrap().id;
        save.shelf.set_hidden(id, true);
        assert_eq!(tiles(&save, false, &[]).len(), shown + 1);
        let hidden = save.shelf.items.iter().filter(|i| i.hidden).count();
        assert_eq!(tiles(&save, true, &[]).len(), shown + 1 + hidden, "editing shows the hidden ones too");
        for n in 0.. {
            if save.shelf.shown().count() == CAP {
                break;
            }
            assert!(save.shelf.add(&format!("new {n}"), Glyph::Star, 0, false));
        }
        assert!(!tiles(&save, false, &[]).contains(&Tile::Add), "a full shelf: no add");
    }

    #[test]
    fn a_hidden_item_on_the_break_list_keeps_its_tile() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.sync_shelf();
        let name = save.body_charms.picked()[0].name.clone();
        let id = save.shelf.by_name(&name).unwrap().id;
        save.shelf.set_hidden(id, false);
        save.shelf.set_hidden(id, true);
        assert!(tiles(&save, false, &[]).contains(&Tile::Item(id, true)), "{name} is picked, so it can still be un-ticked");
        let other = save.shelf.by_name("read").unwrap().id;
        save.shelf.set_hidden(other, true);
        assert!(!tiles(&save, false, &[]).iter().any(|t| matches!(t, Tile::Item(i, _) if *i == other)), "an unpicked hidden one stays off");
        assert!(tiles(&save, false, &[other]).iter().any(|t| matches!(t, Tile::Item(i, _) if *i == other)), "unless it was picked a moment ago");
    }

    #[test]
    fn every_way_out_of_the_edit_card_drops_the_keyboard() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016"); // a fixed clock, so no GL context is needed
        let mut save = Save::new();
        open_card(None, &save);
        type_name(true);
        assert!(KEYBOARD.get() && SHEET.with_borrow(|s| s.card.as_ref().is_some_and(|c| c.typing)));
        SHEET.with_borrow_mut(|s| s.card = None); // what hide, delete, keep and the dim outside all do first
        stop_typing();
        assert!(!KEYBOARD.get());
        type_name(true);
        close(&mut save);
        assert!(!KEYBOARD.get(), "and so does closing the sheet");
    }

    #[test]
    fn a_shown_learned_charm_can_be_the_focus_and_explains_its_tap() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016");
        let mut save = Save::new();
        save.sync_shelf();
        let water = save.body_charms.garland.remove(0);
        save.body_charms.journeys.learned.push(water);
        save.sync_shelf();
        let id = save.shelf.by_name("water").unwrap().id;
        let tile = Tile::Item(id, false);
        for edit in [false, true] {
            assert!(tiles(&save, edit, &[]).contains(&tile), "shown water should be on the shelf");
        }

        let mut pick = FocusPick::default();
        let tap = HoldTap { tapped: true, ..Default::default() };
        let hold = HoldTap { held: true, ..Default::default() };
        for full in [false, true] {
            if full {
                let extra = save.body_charms.tray()[0].name.clone();
                assert!(save.body_charms.add_pick(&extra));
            }
            let before = save.body_charms.picked();
            assert_eq!(before.len() == PICKS, full);
            ui::voice::hush();
            press(&mut save, &mut pick, tile, Vec2::ZERO, tap, false, 1.0);
            assert_eq!(ui::voice::bubble_line().as_deref(), Some(coven_meta::copy::shelf::HABIT));
            assert_eq!(save.body_charms.picked(), before);
            assert_eq!(save.shelf.task, None);
        }
        let cook = save.shelf.by_name("cook").unwrap().id;
        press(&mut save, &mut pick, Tile::Item(cook, false), Vec2::ZERO, tap, false, 1.0);
        assert_eq!(ui::voice::bubble_line().as_deref(), Some(coven_meta::copy::shelf::PLENTY), "a fifth eligible charm still gets the full-list hint");
        press(&mut save, &mut pick, tile, Vec2::ZERO, hold, false, 1.0);
        assert_eq!(save.shelf.task, Some(id));
        assert!(save.body_charms.picked().iter().all(|c| c.name != "water"));
        ui::voice::hush();
        press(&mut save, &mut pick, tile, Vec2::ZERO, tap, false, 1.0);
        assert_eq!(ui::voice::bubble_line().as_deref(), Some(coven_meta::copy::shelf::HABIT));
        assert_eq!(save.shelf.task, Some(id));

        save.shelf.set_hidden(id, true);
        assert!(!tiles(&save, false, &[]).iter().any(|t| matches!(t, Tile::Item(i, _) if *i == id)));
        let hidden = Tile::Item(id, true);
        assert!(tiles(&save, true, &[]).contains(&hidden));
        press(&mut save, &mut pick, hidden, Vec2::ZERO, tap, true, 1.0);
        assert!(SHEET.with_borrow(|s| s.card.as_ref().is_some_and(|c| c.id == Some(id) && c.hidden)));
        reset();
        ui::voice::hush();
    }

    #[test]
    fn a_ticked_shelf_item_logs_once_and_the_sheet_closes_over_break_over() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016");
        let mut save = Save::new();
        open_log(&mut save);
        assert!(is_open());
        let id = save.shelf.by_name("tidy").unwrap().id;
        press(&mut save, &mut FocusPick::default(), Tile::Item(id, false), Vec2::ZERO, HoldTap { tapped: true, ..Default::default() }, false, 1.0);
        assert!(SHEET.with_borrow(|s| s.shut.is_some()), "the sheet closes and BreakOver is what shows");
        assert!(save.body_charms.picked().iter().all(|c| c.name != "tidy"), "nothing is picked: it is only logged");
        let c = take_logged(&save).expect("the tick is waiting");
        assert_eq!(c.name, "tidy");
        assert!(take_logged(&save).is_none(), "handed over once");
        save.log_charm(&c, 1000, 0, true);
        assert_eq!(save.body_charms.count("tidy", 1000, 0), 1);
        reset();
    }

    #[test]
    fn a_learned_habit_ticked_in_log_mode_is_handed_over_by_name() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016");
        let mut save = Save::new();
        let id = save.shelf.add("juggle", body_charm::Glyph::Star, 0, false).then(|| save.shelf.by_name("juggle").unwrap().id).unwrap();
        save.body_charms.journeys.learned.push(body_charm::BodyCharm::new("juggle", body_charm::Glyph::Star, 0));
        open_log(&mut save);
        press(&mut save, &mut FocusPick::default(), Tile::Item(id, false), Vec2::ZERO, HoldTap { tapped: true, ..Default::default() }, false, 1.0);
        assert_eq!(take_logged(&save).map(|c| c.name), Some("juggle".into()), "not in pool(): made from the item");
        reset();
    }

    #[test]
    fn a_new_item_kept_in_log_mode_is_handed_over_by_name() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016");
        let mut save = Save::new();
        let draft = Draft { id: None, name: "hop".into(), glyph: body_charm::Glyph::Star, moving: false, hidden: false, typing: false };
        open_log(&mut save);
        assert!(keep_card(&mut save, &draft, "hop"));
        assert!(SHEET.with_borrow(|s| s.shut.is_some()), "the sheet closes over BreakOver");
        let c = take_logged(&save).expect("the new item is waiting");
        assert_eq!(c.name, "hop");
        assert!(take_logged(&save).is_none(), "handed over once");
        reset();
        // the normal sheet adds it without logging anything
        open(&mut save);
        let plain = Draft { name: "skip".into(), ..draft };
        assert!(keep_card(&mut save, &plain, "skip"));
        assert!(take_logged(&save).is_none());
        assert!(!keep_card(&mut save, &plain, "skip"), "a repeat name is refused");
        reset();
    }

    #[test]
    fn the_ring_arc_runs_clockwise_from_the_top() {
        let _serial = crate::ui::local::serial();
        let a = arc(Vec2::ZERO, 10.0, 0.25);
        assert!((a[0] - vec2(0.0, -10.0)).length() < 1e-3 && (a[a.len() - 1] - vec2(10.0, 0.0)).length() < 1e-3);
    }
}
