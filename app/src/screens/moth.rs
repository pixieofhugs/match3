//! The moth tailor's cart (#913, part of #445), a place on the Map. Lanterns hang from a rose canopy: the outfits that
//! exist (the painted chibi in each) or, on the other tag, his records. Tapping a lantern is a plain try-on, or a 30 s
//! taste of a record (the game's music steps aside, see `listening`); neither magic nor a charge. Buying spends
//! starshine and bursts: a ribbon of moonlight thread spirals round her, or winds into the spinning record. He is
//! always here after the cart opens; stock changes every three nights.
//! Desktop testing: `SIGILS_SCREEN=moth SIGILS_MOTH=n` (n starshine), then `SIGILS_TAPS`; `SIGILS_DAY` moves the day.
use crate::frame::Kit;
use super::*;
use super::records::{disc, jacket, record, sleeve, sleeve_rect};
use super::wardrobe::OUTFITS;
use crate::chibi::{self, Act, Art};
use crate::ui::frame::{outline, rrect_points};
use crate::ui::light::{arc, dot, ease, light, line, ring};
use super::wardrobe::{STARS, THREADS};
use crate::ui::theme::CONSTELLATION_INK;
use crate::ui::local::Local;
use coven_meta::copy::Bumbleina;
use coven_meta::records::PLACES;
use coven_meta::shop::{self, Lack, OUTFIT_PRICE, RECORD_PRICE};
use coven_meta::Save;
use std::f32::consts::{PI, TAU};

use crate::ui::icon::CartRoom;

static ROOM: Local<CartRoom> = Local::new(CartRoom::DressUp);
static ROTATION: Local<Option<u64>> = Local::new(None);
static HOME: Local<usize> = Local::new(0);

/// The tag picked (outfits, records, decor, sets), the lantern being tried (an outfit's index or a record's track), the last buy
/// (when, which), when the tasted record began, and when a frame was last drawn (a gap means she came back in).
static TAB: Local<usize> = Local::new(0);
static TRY: Local<Option<usize>> = Local::new(None);
/// An outfit the wardrobe sent her for (see `open_on`).
static WANTED: Local<Option<usize>> = Local::new(None);
static BOUGHT: Local<Option<(f64, usize)>> = Local::new(None);
static TASTE: Local<Option<(usize, f64)>> = Local::new(None);
static SEEN: Local<f64> = Local::new(f64::NEG_INFINITY);
/// The set whose pretend checkout slip is open (#1379).
static SLIP: Local<Option<usize>> = Local::new(None);
/// Whether she has said her line for the last buy (an outfit's waits for the burst).
static SAID: Local<bool> = Local::new(true);

/// How long the thread takes to wind, and how long a record's taste plays, in seconds.
const BURST: f32 = 1.2;
const TASTE_S: f64 = 30.0;

// A buy's beats (#1377), s from the tap: shards leave the purse, she dims while the thread spirals, her stars bloom, the burst.
const SHARDS: usize = 9;
const FLIGHT: f32 = 0.4;
const STITCHED: f32 = 1.8;
const STARS_FADE: f32 = 0.5;
const STITCH_END: f32 = STITCHED + BURST;

/// Which beats are playing `t` s after an outfit is bought.
#[derive(Debug, PartialEq)]
struct Beats {
    shards: bool,
    dark: f32,
    thread: bool,
    stars: bool,
    burst: Option<f32>,
}

fn beats(t: f32) -> Beats {
    Beats {
        shards: (0.1..0.1 + 0.05 * (SHARDS - 1) as f32 + FLIGHT).contains(&t),
        dark: if t < 0.4 || t >= STITCHED { 0.0 } else { ease((t - 0.4) / 0.6) },
        thread: (0.4..STITCHED).contains(&t),
        stars: (0.8..STITCHED + STARS_FADE).contains(&t),
        burst: (STITCHED..STITCH_END).contains(&t).then(|| (t - STITCHED) / BURST),
    }
}

/// Shards that have left the purse by `t`; the purse shows what they have not taken yet.
fn shards_left(t: f32) -> usize {
    (0..SHARDS).filter(|&i| t >= 0.1 + 0.05 * i as f32).count()
}

/// Seconds since the last buy, or `STITCH_END` once calm pages skip the show.
fn buy_age(since: f64) -> f32 {
    if motion::reduced() { STITCH_END } else { (get_time() - since) as f32 }
}

/// The music track being tasted, until its 30 s are up or she leaves; main plays it in place of the game's music.
pub fn listening() -> Option<usize> {
    tasting(get_time()).map(|(track, _)| track)
}

fn tasting(now: f64) -> Option<(usize, f64)> {
    TASTE.get().filter(|&(_, since)| now - since < TASTE_S)
}

/// Puts outfit `i` on her, as the wardrobe does (the caller saves).
fn put_on(me: &mut Bumbleina, save: &mut Save, i: usize) {
    (me.worn, me.outfit) = (Some(i as u8), i as u8);
    save.meet(me.clone());
}

/// Buys outfit `i` and puts it on her (the caller saves).
fn buy_outfit(me: &mut Bumbleina, save: &mut Save, i: usize) -> Result<(), Lack> {
    save.buy_outfit(i as u8)?;
    put_on(me, save, i);
    Ok(())
}

/// A price tag or a button's label: `word`, then the starshine shard and the number, all centred on `c` as one measured group.
fn group(c: Vec2, word: &str, price: u32, pen: Pen, a: f32) {
    let (shard, gap) = (pen.size * 0.42, pen.size * 0.35);
    let num = price.to_string();
    let (word_w, num_w) = (if word.is_empty() { 0.0 } else { measure(pen, word) + gap }, measure(pen, &num));
    let mut x = c.x - (word_w + 2.0 * shard + gap + num_w) / 2.0;
    if !word.is_empty() {
        text_mid(pen, word, vec2(x, c.y), 0.0);
        x += word_w;
    }
    icon::shard(vec2(x + shard, c.y), shard, false, a);
    text_mid(pen, &num, vec2(x + 2.0 * shard + gap, c.y), 0.0);
}

/// One lantern's body in light about `c`: a hexagon between two caps, hung on its thread from the canopy.
fn lantern(jw: &Jewels, c: Vec2, top: f32, on: bool, m: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    jw.glow(c, 66.0 * m, fade(LAMP, if on { 0.34 } else { 0.1 }));
    let a = if on { 1.0 } else { 0.7 };
    light(&[vec2(c.x, top), p(0.0, -52.0)], 1.0, SILVER, 0.5, m);
    light(&[p(-23.0, -46.0), p(23.0, -46.0), p(34.0, -22.0), p(34.0, 22.0), p(23.0, 46.0), p(-23.0, 46.0), p(-34.0, 22.0), p(-34.0, -22.0), p(-23.0, -46.0)], 1.0, LAMP, a, m);
    for y in [-52.0, 52.0] {
        light(&[p(-18.0, y), p(18.0, y)], 1.0, LAMP, 0.7 * a, m);
    }
}

// Four sleeves fit across the cart with room for the rightmost disc to slide clear.
const SLEEVE_SCALE: f32 = 1.0;
const SLIDE_END: f32 = 0.28;
const DROP_END: f32 = 0.86;

/// The vinyl first clears the right edge of its sleeve, then falls onto the platter.
fn preview_pos(cover: Rect, platter: Vec2, age: f32, calm: bool) -> (Vec2, f32) {
    if calm || age >= DROP_END { return (platter, 1.0); }
    let start = vec2(cover.right() - cover.h * 0.175, cover.center().y);
    let free = vec2(cover.right() + cover.h * 0.46, start.y);
    if age < SLIDE_END { return (start.lerp(free, ease(age / SLIDE_END)), 0.0); }
    let t = ease((age - SLIDE_END) / (DROP_END - SLIDE_END));
    // Drift over to the player before descending past the moth’s speech cloud.
    (vec2(platter.x + (free.x - platter.x) * (1.0 - t).powi(4), free.y + (platter.y - free.y) * t * t), t)
}

/// The cart's own little record player, beside her: its platter, and the tasted record spinning on it.
fn cart_player(jw: &Jewels, k: &Mock, preview: Option<(usize, f32, Rect)>, now: f32) {
    let m = k.m;
    let r = k.r(24.0, 566.0, 84.0, 58.0);
    let pts = rrect_points(r, 10.0 * m);
    light(&pts.iter().copied().chain(pts.first().copied()).collect::<Vec<_>>(), 1.0, SILVER, 0.7, m);
    let (c, dr) = (vec2(r.x + 34.0 * m, r.center().y), 21.0 * m);
    light(&arc(c, dr, dr, 0.0, TAU, 20), 1.0, SILVER, 0.5, m);
    let landed = preview.is_some_and(|(track, age, cover)| {
        let (pos, progress) = preview_pos(cover, c, age, motion::reduced());
        let r = cover.h * 0.46 * (1.0 - progress) + dr * progress;
        let spin = if motion::reduced() { 0.0 } else { (age - DROP_END).max(0.0) * 1.8 };
        if progress < 1.0 { jw.glow(pos, r * 1.6, fade(LAMP, 0.2)); }
        disc(jw, pos, r, track, spin, m);
        let (_, _, pic, gem) = record(track);
        jacket(jw, cover, SLEEVE_SCALE, 1.0, (pic, gem), true, m);
        progress >= 1.0
    });
    light(&[vec2(r.right() - 12.0 * m, r.y + 8.0 * m), vec2(r.right() - 12.0 * m, r.center().y), c + vec2(dr * 0.9, -dr * 0.2)], 1.0, SILVER, 0.7, m);
    if landed {
        for j in 0..3 {
            let u = (now * 0.5 + j as f32 / 3.0) % 1.0;
            icon::draw(Icon::Music, vec2(r.center().x + (u * 7.0 + j as f32).sin() * 8.0 * m, r.y - 6.0 * m - 40.0 * m * u), 14.0 * m, fade(LAMP, (1.0 - u) * 0.8));
        }
    }
}

/// The buy's thread: from the moth's hand it spirals down round her (an outfit) or inward onto the record (a record), `age` s in.
fn thread(jw: &Jewels, k: &Mock, fig: Rect, record_at: Option<Vec2>, age: f32) {
    let (m, u) = (k.m, (age / BURST).clamp(0.0, 1.0));
    let from = k.p(325.0, 441.0);
    let mut pts = vec![from];
    pts.extend((0..=36).map(|i| {
        let f = i as f32 / 36.0;
        match record_at {
            Some(dc) => dc + Vec2::from_angle(f * 3.0 * TAU) * (44.0 * m * (1.0 - f) + 3.0 * m),
            None => vec2(fig.center().x + (f * 2.5 * TAU).cos() * fig.w * 0.36 * (0.5 + 0.5 * (f * PI).sin()), fig.y + fig.h * (0.1 + 0.85 * f)),
        }
    }));
    let at = record_at.unwrap_or_else(|| fig.center());
    jw.glow(at, 150.0 * m, fade(CREAM_GLOW, 0.5 * (u * PI).sin()));
    light(&pts, ease(u), CREAM, 1.0, m);
}

/// The buy's shards arc from the purse to his spool, one every 50 ms.
fn shards(jw: &Jewels, k: &Mock, t: f32) {
    let (from, to) = (k.p(336.0, 45.0), k.p(325.0, 441.0));
    for i in 0..SHARDS {
        let u = (t - 0.1 - 0.05 * i as f32) / FLIGHT;
        if (0.0..1.0).contains(&u) {
            let at = super::caves::pour_arc(from, to, u, k.m);
            jw.glow(at, 12.0 * k.m, fade(LAMP, 0.4));
            icon::shard(at, 7.0 * k.m, false, 1.0);
        }
    }
}

/// When star `i` blooms: the nine light in order from 0.8 s to 1.6 s.
fn when(i: usize) -> f32 {
    0.8 + 0.8 * i as f32 / (STARS.len() - 1) as f32
}

/// Her constellation inside `at`: the stars bloom where the thread passes, the threads between them draw, then all fade.
fn stars(jw: &Jewels, k: &Mock, at: Rect, t: f32) {
    let m = k.m;
    let gone = 1.0 - ease((t - STITCHED) / STARS_FADE);
    let p = |i: usize| vec2(at.x + STARS[i].0 * at.w, at.y + STARS[i].1 * at.h);
    for &(a, b) in &THREADS {
        let u = ease((t - when(a.max(b))) / 0.2);
        line(p(a), p(a).lerp(p(b), u), 1.5 * m, fade(CREAM, 0.8 * gone));
    }
    for i in 0..STARS.len() {
        let u = ease((t - when(i)) / 0.2) * gone;
        jw.glow(p(i), 12.0 * m * u, fade(CREAM_GLOW, 0.5));
        dot(p(i), 4.0 * m * u, fade(WHITE, u));
    }
}

/// The burst: cream light and one gold ring, `u` (0 to 1) through it, round `c`.
fn burst(jw: &Jewels, k: &Mock, c: Vec2, u: f32) {
    jw.glow(c, 170.0 * k.m * (0.4 + 0.6 * ease(u)), fade(CREAM_GLOW, 0.6 * (1.0 - u)));
    ring(c, (30.0 + 150.0 * ease(u)) * k.m, 3.0 * k.m, fade(LAMP, 1.0 - u));
}

/// Starts the cart clean on tag `tab`: nothing tried, bought or tasted.
fn reset(tab: usize) {
    TAB.set(tab);
    TRY.set(None);
    BOUGHT.set(None);
    TASTE.set(None);
}

/// At midnight on a stock change the preview, its purchase plate and any playing record leave together.
fn rotate(day: u64) -> u64 {
    let stock = shop::visit_no(day);
    if ROTATION.replace(Some(stock)) != Some(stock) { reset(TAB.get()); }
    stock
}

/// Centre the catalog when fewer than four items have finished art.
fn lantern_x(index: usize, count: usize) -> f32 {
    195.0 + (index as f32 - (count - 1) as f32 * 0.5) * 90.0
}

/// While nothing is tried, each lantern breathes a little light: that is where to tap.
fn beckon(jw: &Jewels, c: Vec2, m: f32) {
    if !motion::reduced() {
        jw.glow(c, 66.0 * m, fade(LAMP, 0.1 + 0.1 * (get_time() as f32 * 3.0).sin().abs()));
    }
}

/// Every lantern answers on its hanging item and price tag.
fn pick_lantern(k: &Mock, x: f32) -> bool {
    control::tap(k.r(x - 42.0, 214.0, 84.0, 148.0), None).tapped
}

/// The animal homes the decor stall offers: none until the Barn is built.
fn decor_homes(save: &Save) -> Vec<coven_meta::barn::Animal> {
    save.built_barn().map_or(vec![], |b| b.living(save.progress.level()).collect())
}

/// The same four decorations as the barn tray; try each in a specific stall before buying it there.
fn decor(kit: &Kit, k: &Mock, save: &mut Save, rotation: u64) {
    use coven_meta::barn::{Animal, Barn, Decor, DECOR_PRICE};
    let Kit { jw, store, .. } = *kit;
    let homes = decor_homes(save);
    let home = homes.get(HOME.get()).copied();
    let m = k.m;
    for i in 0..Decor::ALL.len() {
        let index = (i + (rotation % 4) as usize) % 4;
        let d = Decor::ALL[index];
        let x = lantern_x(i, 4);
        let c = k.p(x, 270.0);
        lantern(jw, c, k.p(0.0, 201.0).y, TRY.get() == Some(index), m);
        if TRY.get().is_none() { beckon(jw, c, m); }
        super::barn::decor::picture(d, c, 40.0 * m);
        if home.is_some_and(|a| save.barn.decor[a as usize][index]) {
            text(Style::Label.px(14.0 * m).tint(OK_GREEN), "yours", k.p(x, 338.0), 0.5);
        } else {
            group(k.p(x, 338.0), "", DECOR_PRICE, Style::Body.px(15.0 * m).tint(CREAM), 1.0);
        }
        if pick_lantern(k, x) {
            TRY.set(Some(index));
        }
    }
    if homes.len() > 1 {
        let names: Vec<_> = homes.iter().map(|a| a.name()).collect();
        if let Some(i) = control::tags(jw, k, 365.0, &names, HOME.get()) {
            HOME.set(i);
        }
    }
    let home = homes.get(HOME.get()).copied();
    let animal = home.unwrap_or(Animal::Hen);
    let selected = TRY.get().map(|i| Decor::ALL[i]);
    super::barn::preview_decor(jw, k, &save.barn, animal, selected);
    let panel = k.r(13.0, 689.0, 364.0, 143.0);
    sv(panel, 22.0 * m, m);
    let Some(d) = selected else {
        text(Style::Body.px(18.0 * m).tint(WHITE), "tap a lantern to dress a stall", k.p(195.0, 752.0), 0.5);
        return;
    };
    text(Style::Heading.px(22.0 * m).tint(WHITE), d.name(), k.p(195.0, 722.0), 0.5);
    let plate = k.r(75.0, 750.0, 240.0, 44.0);
    let Some(a) = home else {
        text(Style::Body.px(15.0 * m).tint(LABEL), "for when the barn wakes", plate.center(), 0.5);
        return;
    };
    if save.barn.decor[a as usize][d as usize] {
        text(Style::Body.px(15.0 * m).tint(OK_GREEN), "in the stall", plate.center(), 0.5);
    } else {
        let resp = Plate::new(plate, "", Gem::SUN).slop(8.0 * m).draw(jw);
        group(plate.center(), "buy", DECOR_PRICE, Style::Ribbon.px(16.0 * m).tint(WHITE), 1.0);
        if resp.tapped && Barn::buy_decor(save, a, d).is_ok() {
            store.write(save);
        } else if resp.tapped {
            super::jars::open("short");
        }
    }
}

/// The way round a locked outfit's refusal: the cart, once it is open.
pub(super) fn outfit_go(save: &Save, it: usize) -> Option<(&'static str, Event)> {
    (shop::cart_open(save) && set_sleeps(save, it).is_none()).then(|| {
        open_on(it);
        ("visit the cart", Event::OpenMoth)
    })
}

/// The next fresh entry opens on the outfits tab with `it` tried on (shortcut: an unused offer lingers until the next entry).
pub(super) fn open_on(it: usize) {
    WANTED.set(Some(it));
}

/// Why a set-only outfit can't be fetched yet: the cart's sets tab still sleeps (#1621).
fn set_sleeps(save: &Save, it: usize) -> Option<&'static str> {
    (it == shop::FIRST_LIGHT as usize).then(|| shop::tab_sleeps(save, 3)).flatten()
}

/// `outfit_hint` for outfit `it`: a set-only outfit shows its sleeping tab's line.
pub(super) fn outfit_hint_for(save: &Save, it: usize) -> &'static str {
    set_sleeps(save, it).unwrap_or_else(|| outfit_hint(save))
}

pub(super) fn outfit_hint(save: &Save) -> &'static str {
    if shop::cart_open(save) { "the moth tailor sells it: find his cart on the isle ✨" } else { "the moth tailor will bring it when his shop opens ✨" }
}

/// Android back closes a set's checkout slip. False when it was not open.
pub fn back() -> bool {
    let was = SLIP.replace(None).is_some();
    if was {
        super::jars::unhold();
    }
    was
}

/// The cart, with the starshine jars over it when they are open (#1378): the cart's taps sleep under them.
pub fn draw(kit: &Kit, me: &mut Bumbleina, save: &mut Save, day: u64) -> Option<Event> {
    let open = super::jars::is_open();
    let paying = super::starlight::paying();
    let slipping = SLIP.get();
    let ev = control::asleep(open || paying || slipping.is_some(), || cart(kit, me, save, day));
    if paying {
        super::starlight::checkout(kit, save);
    }
    if let Some(i) = slipping {
        set_checkout(kit, me, save, i);
    }
    if open {
        super::jars::draw(kit, save, Mock::new().p(336.0, 45.0));
    }
    ev
}

/// The tab she lands on: a set's outfit is sold on the sets tab; while that sleeps, the outfits tab sells it.
fn wanted_tab(save: &Save, it: Option<usize>) -> usize {
    if it.is_some_and(|it| shop::SETS.iter().any(|s| s.outfit as usize == it)) && shop::tab_sleeps(save, 3).is_none() { 3 } else { 0 }
}

fn cart(kit: &Kit, me: &mut Bumbleina, save: &mut Save, day: u64) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    if get_time() - SEEN.replace(get_time()) > 2.0 {
        ROOM.set(CartRoom::DressUp);
        HOME.set(0);
        reset(0); // she came in afresh
        back(); // a slip left open by another route shuts
        reset(wanted_tab(save, WANTED.get()));
        if let Some(it) = WANTED.get().filter(|it| shop::outfit_stock(shop::visit_no(day)).contains(it)) {
            TRY.set(Some(it));
        }
    }
    WANTED.set(None);
    let back = header(jw, &k, "the moth tailor", true, None);
    // the purse counts down as the buy's shards leave it
    let owed = match BOUGHT.get() {
        Some((since, _)) if TAB.get() < 2 => [OUTFIT_PRICE, RECORD_PRICE][TAB.get()] * (SHARDS - shards_left(buy_age(since))) as u32 / SHARDS as u32,
        _ => 0,
    };
    let balance = control::starshine_chip(jw, k.p(336.0, 45.0), m, save.starshine + owed, 0.0, 1.0);
    if control::tap(balance, None).tapped {
        super::jars::open("chip");
    }
    let rotation = rotate(day);
    for (i, room) in CartRoom::ALL.into_iter().enumerate() {
        let gem = if ROOM.get() == room { Gem::ROSE } else { Gem::VIOLET };
        let at = k.p(69.0 + i as f32 * 84.0, 101.0);
        if Locket::new(at, 21.0 * m, gem).label(room.name()).draw(jw, &|c| room.draw(c, m, SILVER_PALE)).tapped {
            ROOM.set(room);
            reset(0);
        }
    }
    if ROOM.get() == CartRoom::Well {
        super::well::draw(kit, &k, save);
        return back.then_some(Event::Back);
    }
    let waiting = match ROOM.get() {
        CartRoom::DressUp | CartRoom::Well => None,
        // no charm is shown before it unlocks (#1131): one quiet line till the first one wakes
        CartRoom::Charms if !save.satchel.unlocked.contains(&true) => Some("charms are coming"),
        CartRoom::Charms => return super::charms_room::draw(kit, &k, save, day, back),
        CartRoom::Starlight => return super::starlight::draw(kit, &k, save, day).or_else(|| back.then_some(Event::Back)),
    };
    if let Some(line) = waiting {
        super::barn::tailor(k.p(195.0, 436.0), 150.0 * m, 1.0);
        cloud(&k, k.r(88.0, 260.0, 214.0, 62.0), &[line], k.p(0.0, 277.0).y, k.p(190.0, 370.0));
        return back.then_some(Event::Back);
    }
    let scallops: Vec<Vec2> = (0..13).flat_map(|i| arc(k.p(15.0 + i as f32 * 30.0, 157.0), 15.0 * m, 7.0 * m, PI, 0.0, 8)).collect();
    light(&scallops, 1.0, PINK, 0.85, m);
    for (tab, label) in ["outfits", "records", "decor", "sets"].into_iter().enumerate() {
        let hook = k.p(lantern_x(tab, 4), 150.0);
        if control::Tag::new(hook, label, tab == TAB.get()).phase(tab as f32).draw(jw).tapped {
            reset(tab);
        }
    }
    let tab = TAB.get();
    if let Some(line) = shop::tab_sleeps(save, tab) {
        super::barn::tailor(k.p(195.0, 436.0), 150.0 * m, 1.0);
        cloud(&k, k.r(88.0, 260.0, 214.0, 62.0), &[line], k.p(0.0, 277.0).y, k.p(190.0, 370.0));
        return back.then_some(Event::Back);
    }
    if tab == 2 {
        decor(kit, &k, save, rotation);
        return back.then_some(Event::Back);
    }
    if tab == 3 {
        sets(kit, &k, save);
        return back.then_some(Event::Back);
    }
    let stock: Vec<usize> = if tab == 0 { shop::outfit_stock(rotation).to_vec() } else { shop::record_stock(rotation).to_vec() };
    let picked = TRY.get();
    let owns = |it: usize| if tab == 0 { save.owns_outfit(it as u8) } else { save.owns_record(it) };
    let taste = tasting(get_time());
    let mut preview = None;
    for (i, &it) in stock.iter().enumerate() {
        let (cx, on) = (lantern_x(i, stock.len()), picked == Some(it));
        let c = k.p(cx, 270.0);
        if tab == 0 {
            lantern(jw, c, k.p(0.0, 201.0).y, on, m);
            if picked.is_none() { beckon(jw, c, m); }
            chibi::draw_quiet(OUTFITS[it].1.unwrap_or_default(), Act::Create, k.r(cx - 27.0, 232.0, 54.0, 76.0), WHITE);
        } else {
            light(&[vec2(c.x, k.p(0.0, 201.0).y), c - vec2(0.0, 36.0 * m)], 1.0, SILVER, 0.5, m);
            jw.glow(c, 60.0 * m, fade(LAMP, if on { 0.3 } else { 0.08 }));
            let pocket = c - vec2(6.0 * m, 0.0);
            if let Some((_, since)) = taste.filter(|&(track, _)| track == it) {
                preview = Some((it, (get_time() - since) as f32, sleeve_rect(pocket, SLEEVE_SCALE, m)));
            } else {
                sleeve(jw, pocket, SLEEVE_SCALE, 1.0, it, on, m);
            }
        }
        let stitching = tab == 0 && BOUGHT.get().is_some_and(|(since, b)| b == it && buy_age(since) < STITCHED);
        if owns(it) && !stitching {
            text(Style::Label.px(14.0 * m).tint(OK_GREEN), "yours", k.p(cx, 338.0), 0.5);
        } else {
            group(k.p(cx, 338.0), "", if tab == 0 { OUTFIT_PRICE } else { RECORD_PRICE }, Style::Body.px(15.0 * m).tint(if on { WHITE } else { CREAM }), 1.0);
        }
        if tab == 1 {
            let place = shop::place_of(it);
            text(Style::Caption.px(12.0 * m).tint([GEMS[Gem::AMBER], GEMS[Gem::VIOLET], GEMS[Gem::SKY]][place]), &format!("for {}", PLACES[place]), k.p(cx, 357.0), 0.5);
        }
        if pick_lantern(&k, cx) {
            BOUGHT.set(None);
            if on {
                TRY.set(None);
                TASTE.set(None);
            } else {
                TRY.set(Some(it));
                TASTE.set((tab == 1).then(|| (it, get_time())));
            }
        }
    }

    // the stage: the moth with his one line, her in the outfit being tried (a plain swap, no magic), the cart's player
    let bought = BOUGHT.get().filter(|b| Some(b.1) == TRY.get());
    let trying = TRY.get().filter(|_| tab == 0);
    let line = match (bought, trying) {
        (Some((since, _)), _) if tab == 1 || buy_age(since) >= STITCHED => "there, perfect!",
        (Some(_), _) => "moonlight, freshly spun!",
        (_, Some(_)) => "oh, that suits you!",
        _ => "moonlight, freshly spun!",
    };
    super::barn::tailor(k.p(338.0, 490.0), 112.0 * m, 1.0);
    cloud(&k, k.r(215.0, 375.0, 163.0, 50.0), &[line], k.p(0.0, 386.0).y, k.p(310.0, 441.0));
    let fig = k.r(105.0, 408.0, 180.0, 262.0);
    for (dx, rx) in [(-34.0, 26.0), (0.0, 34.0), (34.0, 26.0)] {
        dotted(&arc(k.p(195.0 + dx, 676.0), rx * m, 8.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    let art = trying.and_then(|i| OUTFITS[i].1).unwrap_or_else(|| Art::worn(me));
    // an outfit buy dims her to her dark constellation, then she is the real thing again
    let stitch = bought.filter(|_| tab == 0).map(|(since, _)| buy_age(since)).map(|t| (t, beats(t)));
    let dim = stitch.as_ref().map_or(0.0, |(_, b)| b.dark);
    let at = chibi::draw_tinted(art, Act::Create, fig, Color::from_vec(WHITE.to_vec().lerp(CONSTELLATION_INK.to_vec(), dim)));
    if trying.is_some() && bought.is_none() {
        let (label, pen) = ("trying on", Style::Label.px(13.0 * m).tint(LAMP));
        let (w, c) = (measure(pen, label) + 22.0 * m, k.p(158.0, 396.0));
        outline(&rrect_points(Rect::new(c.x - w / 2.0, c.y - 11.0 * m, w, 22.0 * m), 11.0 * m), 1.4 * m, LAMP);
        text_mid(pen, label, c, 0.5);
    }
    if tab == 1 {
        cart_player(jw, &k, preview, now);
    }
    let face = vec2(fig.center().x, fig.y + fig.h * 0.28);
    if let (Some((since, _)), 1) = (bought, tab) {
        let (t, dc) = (buy_age(since), k.r(24.0, 566.0, 84.0, 58.0));
        if t < BURST { thread(jw, &k, fig, Some(vec2(dc.x + 34.0 * m, dc.center().y)), t); }
        if beats(t).shards { shards(jw, &k, t); }
    }
    if let Some((t, b)) = stitch {
        if b.shards { shards(jw, &k, t); }
        if b.thread { thread(jw, &k, fig, None, t - 0.4); }
        if b.stars { stars(jw, &k, at, t); }
        if let Some(u) = b.burst { burst(jw, &k, fig.center(), u); }
        if !SAID.get() && t >= STITCHED {
            SAID.set(true);
            speak("i love it!", face);
        }
    }

    // the panel
    let panel = k.r(13.0, 689.0, 364.0, 143.0);
    sv(panel, 22.0 * m, m);
    let mid = |y: f32| k.p(195.0, y);
    let (Some(it), None) = (TRY.get(), bought) else {
        match bought {
            Some((since, _)) if tab == 0 && buy_age(since) < STITCHED => {}
            Some((_, it)) => {
                let name = if tab == 0 { OUTFITS[it].0 } else { record(it).1 };
                text(Style::Heading.px(24.0 * m).tint(WHITE), &format!("{name}!"), mid(728.0), 0.5);
                text(Style::Label.px(14.0 * m).tint(LABEL), "spun from moonlight, just for you", mid(758.0), 0.5);
                text(Style::Label.px(14.0 * m).tint(LABEL), if tab == 0 { "it's waiting in your wardrobe" } else { "it's on your record player" }, mid(784.0), 0.5);
            }
            None => {
                text(Style::Body.px(18.0 * m).tint(WHITE), if tab == 0 { "tap a lantern to try it on" } else { "tap a record to hear it" }, mid(745.0), 0.5);
            }
        }
        return back.then_some(Event::Back);
    };
    let (name, desc, price) = if tab == 0 {
        (OUTFITS[it].0, ["for starry evenings", "comfy for garden days", "a coat fit for a prince"][it], OUTFIT_PRICE)
    } else {
        (record(it).1, ["for home", "for challenges", "for focus"][shop::place_of(it)], RECORD_PRICE)
    };
    text(Style::Heading.px(24.0 * m).tint(WHITE), name, mid(716.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(LABEL), desc, mid(738.0), 0.5);
    let plate = k.r(75.0, 750.0, 240.0, 44.0);
    let worn_now = tab == 0 && super::wardrobe::worn_index(me) == Some(it);
    if owns(it) && (tab == 1 || worn_now) {
        text(Style::Label.px(14.0 * m).tint(OK_GREEN), if tab == 1 { "it's on your record player" } else { "wearing \u{2728}" }, mid(772.0), 0.5);
    } else if owns(it) {
        if Plate::new(plate, "wear it", Gem::SUN).draw(jw).tapped {
            put_on(me, save, it);
            store.write(save);
        }
    } else {
        let short = save.starshine < price; // a short purse opens the jars instead of a buy
        let resp = Plate::new(plate, "", Gem::SUN).slop(8.0 * m).draw(jw);
        let (left, right) = control::plate_label_span(plate);
        let pen = Style::Ribbon.px(17.0 * plate.h / 52.0).tint(SILVER_PALE);
        group(vec2((left + right) / 2.0, plate.center().y), "buy", price, pen, 1.0);
        if resp.tapped && short {
            super::jars::open("short"); // the way to more starshine (#1433)
        } else if resp.tapped {
            let done = if tab == 0 { buy_outfit(me, save, it) } else { save.buy_record(it) };
            if done.is_ok() {
                BOUGHT.set(Some((get_time(), it)));
                SAID.set(tab == 1);
                if tab == 1 { speak("i love this one!", face); }
                store.write(save);
            }
        }
    }
    text(Style::Small.px(11.0 * m).tint(LABEL), if tab == 0 { "leave, and your own clothes come back" } else { "leave, and your music comes back" }, mid(814.0), 0.5);
    back.then_some(Event::Back)
}

/// A set's art on the slip, standing on `base` and `h` tall: her in its outfit, the record left, the decor right.
fn set_art(jw: &Jewels, i: usize, base: Vec2, h: f32, m: f32) {
    let s = &shop::SETS[i];
    chibi::draw_quiet(Art::outfit(s.outfit as usize).unwrap_or_default(), Act::Create, Rect::new(base.x - h * 0.3, base.y - h, h * 0.6, h), WHITE);
    for (j, &r) in s.records.iter().enumerate() {
        let off = j as f32 - (s.records.len() - 1) as f32 / 2.0;
        disc(jw, base + vec2(-h * (0.62 + 0.05 * off.abs()), -h * 0.4 + off * h * 0.3), h * 0.14, r, 0.0, m);
    }
    super::barn::decor::picture(s.decor, base + vec2(h * 0.62, -h * 0.55), h * 0.4);
}

/// The sets tab (#1379): three lanterns; the picked set on the stage (she wears it, the record floats left, the decor
/// hangs right) and its plate. Its checkout is the pretend slip; buying stitches the outfit and winds the record.
fn sets(kit: &Kit, k: &Mock, save: &Save) {
    let (jw, m, now) = (kit.jw, k.m, get_time() as f32);
    let owned = |i: usize| save.shop.sets.contains(&(i as u8));
    for (i, s) in shop::SETS.iter().enumerate() {
        let (cx, on) = (lantern_x(i, shop::SETS.len()), TRY.get().unwrap_or(0) == i);
        lantern(jw, k.p(cx, 270.0), k.p(0.0, 201.0).y, on, m);
        chibi::draw_quiet(Art::outfit(s.outfit as usize).unwrap_or_default(), Act::Create, k.r(cx - 27.0, 232.0, 54.0, 76.0), WHITE);
        text(Style::Label.px(14.0 * m).fit(s.name, 80.0 * m).tint(if on { WHITE } else { CREAM }), s.name, k.p(cx, 338.0), 0.5);
        if owned(i) {
            text(Style::Label.px(13.0 * m).tint(OK_GREEN), "yours", k.p(cx, 357.0), 0.5);
        } else {
            text(Style::Body.px(14.0 * m).tint(CREAM), "$0.99", k.p(cx, 357.0), 0.5);
            if s.once {
                super::starlight::rrect_tag(k.r(cx - 29.0, 372.0, 58.0, 20.0), m, "just once");
            }
        }
        if pick_lantern(k, cx) {
            BOUGHT.set(None);
            TRY.set(Some(i));
        }
    }
    let i = TRY.get().unwrap_or(0);
    let s = &shop::SETS[i];
    // the stage, no moth: her in the set's outfit (dark while the thread stitches it), the record left, the decor right
    let age = BOUGHT.get().filter(|b| b.1 == i).map(|(since, _)| buy_age(since));
    let b = age.map(beats);
    let fig = k.r(105.0, 408.0, 180.0, 262.0);
    for (dx, rx) in [(-34.0, 26.0), (0.0, 34.0), (34.0, 26.0)] {
        dotted(&arc(k.p(195.0 + dx, 676.0), rx * m, 8.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    let dim = b.as_ref().map_or(0.0, |b| b.dark);
    let at = chibi::draw_tinted(Art::outfit(s.outfit as usize).unwrap_or_default(), Act::Create, fig, Color::from_vec(WHITE.to_vec().lerp(CONSTELLATION_INK.to_vec(), dim)));
    let bob = if motion::reduced() { 0.0 } else { (now * 1.6).sin() * 4.0 * m };
    let n = s.records.len();
    let (rad, mut dc) = (if n > 1 { 26.0 } else { 34.0 } * m, k.p(62.0, 520.0));
    for (j, &r) in s.records.iter().enumerate() {
        let off = j as f32 - (n - 1) as f32 / 2.0; // a fan down the left edge
        let at = k.p(58.0 + 8.0 * off.abs(), 520.0 + off * 66.0) + vec2(0.0, bob);
        jw.glow(at, rad * 1.8, fade(LAMP, 0.2));
        disc(jw, at, rad, r, if motion::reduced() { 0.0 } else { now * 1.2 }, m);
        if off == 0.0 { dc = at; }
    }
    light(&[k.p(322.0, 395.0), k.p(322.0, 452.0)], 1.0, SILVER, 0.5, m);
    super::barn::decor::picture(s.decor, k.p(322.0, 478.0), 70.0 * m);
    if let (Some(t), Some(b)) = (age, b) {
        if t < BURST { thread(jw, k, fig, Some(dc), t); }
        if b.thread { thread(jw, k, fig, None, t - 0.4); }
        if b.stars { stars(jw, k, at, t); }
        if let Some(u) = b.burst { burst(jw, k, fig.center(), u); }
        if !SAID.get() && t >= STITCHED {
            SAID.set(true);
            speak("i love it!", vec2(fig.center().x, fig.y + fig.h * 0.28));
        }
    }
    let panel = k.r(13.0, 689.0, 364.0, 143.0);
    sv(panel, 22.0 * m, m);
    let mid = |y: f32| k.p(195.0, y);
    text(Style::Heading.px(24.0 * m).tint(WHITE), s.name, mid(716.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(LABEL), &format!("or light each piece with {STARSHINE_NAME}"), mid(738.0), 0.5);
    let plate = k.r(75.0, 750.0, 240.0, 44.0);
    if owned(i) {
        text(Style::Label.px(14.0 * m).tint(OK_GREEN), "all three are yours \u{2728}", plate.center(), 0.5);
    } else {
        if Plate::new(plate, "get it \u{b7} $0.99", Gem::SUN).draw(jw).tapped {
            SLIP.set(Some(i));
        }
        super::starlight::rrect_tag(k.r(262.0, 786.0, 62.0, 20.0), m, "pretend");
    }
}

/// A set's pretend checkout over the cart: hold the plate and the three pieces are hers, the outfit already on her.
fn set_checkout(kit: &Kit, me: &mut Bumbleina, save: &mut Save, i: usize) {
    let k = Mock::new();
    backdrop(SCRIM.with_alpha(0.97));
    match super::jars::slip(kit, &k, &super::jars::SET_ITEMS[i], &format!("{} set", shop::SETS[i].name), &|base, h| set_art(kit.jw, i, base, h, k.m)) {
        super::jars::Slip::Open => {}
        super::jars::Slip::Closed => { back(); }
        super::jars::Slip::Bought => {
            back();
            if save.buy_set(i).is_ok() {
                super::jars::grant(save, &super::jars::SET_ITEMS[i]);
                put_on(me, save, shop::SETS[i].outfit as usize);
                BOUGHT.set(Some((get_time(), i)));
                SAID.set(false);
                kit.store.write(save);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_outfit_routes_to_the_cart_only_while_it_is_open() {
        let _serial = crate::ui::local::serial();
        let open = Save { ladder: false, ..Save::default() };
        assert_eq!(outfit_go(&open, 1).map(|g| g.1), Some(Event::OpenMoth));
        assert!(outfit_go(&Save { ladder: true, ..Save::default() }, 1).is_none());
    }

    #[test]
    fn a_set_outfit_whose_tab_sleeps_gets_the_sleep_line_and_no_route() {
        let _serial = crate::ui::local::serial();
        use coven_meta::{research::Study, wake::Wake};
        let mut s = Save::fresh();
        s.woke.push(Wake::Cart);
        s.research.grant(Study::PatternBook);
        let it = shop::FIRST_LIGHT as usize;
        assert!(outfit_go(&s, it).is_none());
        assert_eq!(outfit_hint_for(&s, it), "once we've found all three rooms \u{2728}");
        assert!(outfit_go(&s, 1).is_some(), "a set outfit also sold alone still routes");
        assert_eq!((wanted_tab(&s, Some(1)), wanted_tab(&s, Some(it))), (0, 0), "sets sleep: outfits tab");
        s.research.grant(Study::RecordRoom);
        s.research.grant(Study::BarnPlans);
        assert!(outfit_go(&s, it).is_some());
        assert_eq!((wanted_tab(&s, Some(it)), wanted_tab(&s, None)), (3, 0));
    }

    #[test]
    fn no_barn_means_no_decor_homes() {
        let _serial = crate::ui::local::serial();
        let mut s = Save { ladder: true, ..Save::default() };
        s.progress.xp = coven_meta::xp::xp_for(coven_meta::barn::Animal::Hen.arrives());
        assert!(decor_homes(&s).is_empty(), "the hen has come but the Barn is unbuilt");
        s.research.grant(coven_meta::research::Study::BarnPlans);
        assert!(!decor_homes(&s).is_empty(), "a built Barn offers the hen's home");
    }
    use coven_meta::copy::Pronouns;

    #[test]
    fn the_title_outfit_is_the_art_her_title_wears() {
        let _serial = crate::ui::local::serial();
        for p in [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them()] {
            assert_eq!(Art::OUTFITS[shop::title_outfit(&p) as usize], Art::of(&p));
        }
        assert!(OUTFITS.iter().take(shop::OUTFITS).all(|o| o.1.is_some()), "everything he sells has art");
    }

    #[test]
    fn buying_an_outfit_spends_starshine_puts_it_on_her_and_a_short_buy_does_neither() {
        let _serial = crate::ui::local::serial();
        let (mut me, mut save) = (Bumbleina::default(), Save::new());
        assert_eq!(buy_outfit(&mut me, &mut save, 1), Err(Lack::Short(OUTFIT_PRICE)));
        assert_eq!((save.starshine, me.worn, save.owns_outfit(1)), (0, None, false));
        save.credit_starshine(OUTFIT_PRICE + 7);
        assert_eq!(buy_outfit(&mut me, &mut save, 1), Ok(()));
        assert_eq!((save.starshine, me.worn, save.owns_outfit(1)), (7, Some(1), true));
        assert_eq!(Art::worn(&me), Art::Neutral, "the wardrobe shows the overalls");
        assert_eq!(save.bumbleina.as_ref().and_then(|b| b.worn), Some(1), "and the save keeps it");
    }

    #[test]
    fn every_set_outfit_has_art_and_a_set_puts_it_on_her() {
        let _serial = crate::ui::local::serial();
        assert!(shop::SETS.iter().all(|s| OUTFITS[s.outfit as usize].1.is_some() && Art::outfit(s.outfit as usize).is_some()));
        let (mut me, mut save) = (Bumbleina::default(), Save::new());
        save.buy_set(0).unwrap();
        put_on(&mut me, &mut save, shop::FIRST_LIGHT as usize);
        assert_eq!((me.worn, Art::worn(&me)), (Some(shop::FIRST_LIGHT), Art::Girl));
    }

    #[test]
    fn the_disc_clears_its_sleeve_then_lands_at_the_spindle() {
        let _serial = crate::ui::local::serial();
        let platter = vec2(58.0, 595.0);
        for x in (0..4).map(|i| lantern_x(i, 4)) {
            let cover = sleeve_rect(vec2(x - 6.0, 270.0), SLEEVE_SCALE, 1.0);
            assert!(cover.contains(preview_pos(cover, platter, 0.0, false).0));
            let (free, progress) = preview_pos(cover, platter, SLIDE_END, false);
            assert!(free.x >= cover.right() + cover.h * 0.46 && free.y == cover.center().y && progress == 0.0);
            assert!(free.x + cover.h * 0.46 <= 390.0, "the sliding disc stays on screen");
            let (dropping, progress) = preview_pos(cover, platter, 0.6, false);
            assert!(dropping.y > free.y && dropping.y < platter.y && (0.0..1.0).contains(&progress));
            assert_eq!(preview_pos(cover, platter, DROP_END, false), (platter, 1.0));
            assert_eq!(preview_pos(cover, platter, 0.0, true), (platter, 1.0));
        }
    }

    #[test]
    fn the_flying_disc_stays_clear_of_the_moths_cloud() {
        let _serial = crate::ui::local::serial();
        let platter = vec2(58.0, 595.0);
        let (_, puffs) = crate::ui::voice::cloud_rim(Rect::new(215.0, 375.0, 163.0, 50.0));
        let puffs: Vec<_> = puffs.collect();
        for x in (0..4).map(|i| lantern_x(i, 4)) {
            let cover = sleeve_rect(vec2(x - 6.0, 270.0), SLEEVE_SCALE, 1.0);
            for step in 0..=100 {
                let (pos, progress) = preview_pos(cover, platter, DROP_END * step as f32 / 100.0, false);
                let r = cover.h * 0.46 * (1.0 - progress) + 21.0 * progress;
                for &(c, rp) in &puffs {
                    assert!(pos.distance(c) >= r + rp, "disc at {pos} (r {r}) hits a puff at {c}");
                }
            }
        }
    }

    #[test]
    fn changing_stock_clears_the_try_on_purchase_and_taste() {
        let _serial = crate::ui::local::serial();
        rotate(0);
        reset(1);
        let track = shop::record_stock(0)[0];
        TRY.set(Some(track));
        BOUGHT.set(Some((0.0, track)));
        TASTE.set(Some((track, 0.0)));
        rotate(2);
        assert_eq!(TRY.get(), Some(track));
        rotate(3);
        assert_eq!((TAB.get(), TRY.get(), BOUGHT.get(), TASTE.get()), (1, None, None, None));
    }

    #[test]
    fn the_buy_beats_run_on_their_clock() {
        let _serial = crate::ui::local::serial();
        let b = |t| beats(t);
        assert_eq!(b(0.0), Beats { shards: false, dark: 0.0, thread: false, stars: false, burst: None });
        assert!(!b(0.79).stars && b(0.81).stars);
        assert!(when(0) == 0.8 && (when(STARS.len() - 1) - 1.6).abs() < 1e-6 && (1..STARS.len()).all(|i| when(i) > when(i - 1)));
        assert!(b(0.5).shards && b(0.5).thread && b(0.5).dark > 0.0 && !b(0.5).stars);
        assert!(b(1.2).stars && b(1.2).thread && !b(1.2).shards && b(1.2).dark == 1.0);
        assert!(b(1.9).burst.is_some() && b(1.9).dark == 0.0 && !b(1.9).thread && b(1.9).stars, "stars fade through the burst");
        assert!(!b(2.4).stars && b(2.4).burst.is_some());
        assert_eq!(b(STITCH_END), b(0.0));
        assert_eq!((shards_left(0.0), shards_left(0.1), shards_left(0.15), shards_left(0.5)), (0, 1, 2, SHARDS));
    }

    #[test]
    fn a_taste_lasts_thirty_seconds() {
        let _serial = crate::ui::local::serial();
        TASTE.set(Some((12, 100.0)));
        assert_eq!(tasting(129.0), Some((12, 100.0)));
        assert_eq!(tasting(130.0), None, "the game's music comes back");
        TASTE.set(None);
    }
}
