//! The shape every place screen shares (the Garden #408, then the Barn #438): a header with the place's mana, a hero
//! arch in the house star frame, a name plaque under it, a picker row of gem lockets, a rising plate, and the pantry
//! locket where the place's goods land. Only the hero's contents and the moment differ between places.
use super::*;
use crate::ui::local::Local;

/// Smoothstep.
pub fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// 0 to an overshoot to 1 over `dur` from `t0`: things that pop in.
pub fn pop(t: f32, t0: f32, dur: f32) -> f32 {
    let u = ((t - t0) / dur).clamp(0.0, 1.0);
    if u <= 0.0 {
        return 0.0;
    }
    1.0 + 2.70158 * (u - 1.0).powi(3) + 1.70158 * (u - 1.0).powi(2)
}

/// A place's opening clock: when it opened (a launch straight into it counts as long ago, so it shows settled), the
/// desktop-shot holds on that opening (SIGILS_PAGE_T) and on its moment (SIGILS_*MOMENT).
pub struct PlaceClock {
    pub open: f64,
    pub held: Option<f32>,
    pub pinned: Option<f32>,
}

impl PlaceClock {
    pub const fn new() -> Self {
        Self { open: -9.0, held: None, pinned: None }
    }

    /// The place is opening now (or held `held` seconds in, for shots).
    pub fn open(&mut self, held: Option<f32>) {
        self.open = get_time();
        self.held = held;
    }

    /// Seconds since the place opened, for the lockets blooming in one by one and the plant popping in.
    pub fn elapsed(&self) -> f32 {
        self.held.unwrap_or_else(|| (get_time() - self.open) as f32)
    }

    /// Desktop testing: holds the moment `t` seconds in, to shoot it.
    pub fn pin(&mut self, t: f32) {
        self.pinned = Some(t);
    }
}

/// Fills the lancet `pts` of hero `r` with `colour_at` (a colour for each point of the arch), as a fan from the centre.
pub fn hero_fill(r: Rect, pts: &[Vec2], colour_at: impl Fn(Vec2) -> Color) {
    let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, colour_at(p));
    let mut vertices = vec![v(r.center())];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The house star frame along a lancet's `pts`, with a little gem of the place's mana at the apex. It never moves; on
/// a page change it threads itself round from the apex both ways (`stage::trace`).
pub fn hero_frame(jw: &Jewels, pts: &[Vec2], gem: usize, m: f32, now: f32) {
    let th = stage::trace();
    outline(pts, 9.0 * m, fade(OUTLINE, 0.9 * th));
    star_path(pts, m, 1.0, 4242, now, 0.0, th);
    let apex = pts[16]; // the lancet's tip
    jw.glow(apex, 16.0 * m, fade(LIGHT[gem], 0.7 * th));
    draw_poly(apex.x, apex.y + 2.0 * m, 3, 7.5 * m * th, -90.0, OUTLINE);
    draw_poly(apex.x, apex.y + 2.0 * m, 3, 6.0 * m * th, -90.0, GEMS[gem]);
}

/// The name plaque: a little painted board hung on the arch `r`'s foot, the name in her script, one line under it.
pub fn plaque(r: Rect, name: &str, line: &str, m: f32) {
    let pc = vec2(r.center().x, r.bottom() + 6.0 * m);
    let pw = measure(Style::Speech.px(17.0 * m), name) + 34.0 * m;
    let pr = Rect::new(pc.x - pw / 2.0, pc.y - 2.0 * m, pw, 30.0 * m);
    for dx in [-0.32, 0.32] {
        draw_line(pc.x + pw * dx, r.bottom() - 4.0 * m, pc.x + pw * dx, pr.y + 3.0 * m, 1.4 * m, SILVER_DEEP);
    }
    rrect_fill(Rect::new(pr.x - 2.0 * m, pr.y - 2.0 * m, pr.w + 4.0 * m, pr.h + 4.0 * m), 9.0 * m, |_| OUTLINE);
    rrect_fill(pr, 8.0 * m, |u| mix(PARCHMENT, SIGN_FOOT, u));
    draw_line(pr.x + 6.0 * m, pr.y + pr.h * 0.5, pr.x + 10.0 * m, pr.y + pr.h * 0.5, 1.0 * m, fade(SIGN_NAIL, 0.6));
    text(Style::Speech.px(17.0 * m).tint(PLUM), name, vec2(pc.x, pr.y + 21.0 * m), 0.5);
    text(Style::Caption.px(12.0 * m).tint(fade(LABEL, 0.9)), line, vec2(r.center().x, pr.bottom() + 20.0 * m), 0.5);
}

/// A picker locket's ring of progress: a dim track, and `f` (0..1) of it lit in `GEMS[gem]` with a spark at the tip.
pub fn progress_ring(c: Vec2, r: f32, gem: usize, f: f32, m: f32) {
    draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 1.2 * m, 360.0, fade(DIM_VIOLET, 0.6));
    if f > 0.0 {
        draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 2.6 * m, 360.0 * f.min(1.0), GEMS[gem]);
        let tip = c + Vec2::from_angle((-90.0 + 360.0 * f.min(1.0)).to_radians()) * (r + 5.0 * m);
        jewel::sparkle(tip, 5.0 * m, 0.0, fade(WHITE, 0.9));
    }
}

/// A sleeping slot in the picker: a crescent moon in a dim locket, captioned with when it wakes (`when`, "moon 6" in gold); a tap
/// says `why`.
pub fn sleeping(jw: &Jewels, c: Vec2, r: f32, when: &str, moon: bool, why: &str, m: f32) {
    locket(jw, c, r, m, 0.6, None, false);
    draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, 18.0 * m, BLANK);
    caption_in(c, r, when, if moon { fade(LAMP, 0.9) } else { fade(LABEL, 0.6) }, f32::INFINITY, m); // her moon is gold (#879)
    blocked(round_hit(c, r + 10.0 * m), why);
}

/// The opening (`get_time()`) whose first tap is logged: one `place_first_tap` per visit.
static FIRST_TAP: Local<f64> = Local::new(f64::NAN);

/// Logs `place_first_tap` on the first tap after the place opened at `open` (`get_time()`), once per visit (#734).
/// `was_locket` is 1 when the tap hit one of the picker's `lockets` (centre and drawn radius, hit as in `sleeping`).
pub fn first_tap(open: f64, lockets: impl IntoIterator<Item = (Vec2, f32)>, m: f32) {
    let on = |p| on_locket(p, lockets, m);
    if let Some(line) = first_tap_line(FIRST_TAP.get(), open, pressed().then(|| (get_time(), on(pointer())))) {
        FIRST_TAP.set(open);
        crate::log::log("place_first_tap", &line);
    }
}

fn on_locket(p: Vec2, lockets: impl IntoIterator<Item = (Vec2, f32)>, m: f32) -> bool {
    lockets.into_iter().any(|(c, r)| round_hit(c, r + 10.0 * m).contains(p))
}

/// The `place_first_tap` fields for a `tap` (when, whether on a locket) on the visit opened at `open`, unless `logged` it.
fn first_tap_line(logged: f64, open: f64, tap: Option<(f64, bool)>) -> Option<String> {
    let (at, locket) = tap.filter(|_| logged != open)?;
    Some(format!("secs={:.1} was_locket={}", at - open, locket as u8))
}

/// A picker locket's caption under it.
pub fn caption(c: Vec2, r: f32, s: &str, on: bool, dim: f32, m: f32) {
    caption_fit(c, r, s, on, dim, m, f32::INFINITY);
}

/// `caption` shrunk to fit `w` screen px, for a row of captions on a pitch.
pub fn caption_fit(c: Vec2, r: f32, s: &str, on: bool, dim: f32, m: f32, w: f32) {
    caption_in(c, r, s, fade(if on { SILVER } else { LABEL }, dim), w, m);
}

fn caption_in(c: Vec2, r: f32, s: &str, tint: Color, w: f32, m: f32) {
    text(Style::Caption.px(12.0 * m).fit(s, w).tint(tint), s, vec2(c.x, c.y + r + 22.0 * m), 0.5);
}

/// How far the ghost finger has glided (0..1) `e` seconds after the screen opened: a 1.2 s glide from 1.2 s, again every 4 s.
fn ghost_at(e: f32) -> Option<f32> {
    let u = (e - 1.2).max(-1.0) % 5.2 / 1.2;
    (0.0..1.0).contains(&u).then_some(u)
}

/// The ghost finger (#768): a soft `LAMP` trail gliding left to right across the ready lockets at `spots`, so a place
/// with no harvest button shows its sweep. Wordless; callers stop drawing it once the player has swept (`Save::swiped`).
pub fn ghost(jw: &Jewels, spots: &[Vec2], e: f32, m: f32, now: f32) {
    let Some(u) = ghost_at(e).filter(|_| !spots.is_empty()) else { return };
    let (a, b) = spots.iter().fold((spots[0], spots[0]), |(a, b), &p| (if p.x < a.x { p } else { a }, if p.x > b.x { p } else { b }));
    let (a, b) = if a.x == b.x { (a - vec2(30.0 * m, 0.0), b + vec2(30.0 * m, 0.0)) } else { (a, b) }; // one locket: glide across it
    let env = (u * std::f32::consts::PI).sin();
    // one bright head (a warm glow round a white core) and two sparkles trailing it, so it reads as light, not a smear
    let at = |t: f32, i: f32| a.lerp(b, ease(t.max(0.0))) + vec2(0.0, 4.0 * m * (now * 9.0 + i).sin());
    let q = at(u, 0.0);
    jw.glow(q, 36.0 * m, fade(LAMP, 0.85 * env));
    jw.glow(q, 9.0 * m, fade(WHITE, 0.95 * env));
    for i in 1..=2 {
        jewel::sparkle(at(u - i as f32 * 0.08, i as f32), (18.0 - i as f32 * 5.0) * m, now * 90.0, fade(WHITE, 0.8 * env));
    }
}

/// Item `i` of `n` on a stage that shows every one at once (the Garden's bed #1252, the Barn's floor #1263): its foot and
/// size, back row first, left to right. 3 make one row, 4 to 6 two, more three; each row back is 85% the size of the one in
/// front, `lift` mock px higher so its things show over the front row's heads, and staggered half a `pitch` when it would
/// sit straight behind. `base` is the middle of the rows' middles (the front row's middle when there is one row).
pub fn rows(n: usize, base: Vec2, m: f32, pitch: f32, lift: f32) -> Vec<(Vec2, f32)> {
    let rows = n.div_ceil(3).clamp(1, 3);
    let row_of = |row: usize| ((n + row) / rows, rows - 1 - row);
    let stagger = |row: usize| {
        let (count, back) = row_of(row);
        if back > 0 && count % 2 == (n + row + 1) / rows % 2 { pitch / 2.0 * if back % 2 == 1 { -1.0 } else { 1.0 } } else { 0.0 }
    };
    // the stagger is shared out so no row leans alone: 4 plots sit at -20 and +20, not -40 and 0
    let mean = (0..rows).map(stagger).sum::<f32>() / rows as f32;
    let mut spots = Vec::with_capacity(n);
    for row in 0..rows {
        let (count, back) = row_of(row);
        let sc = 0.85f32.powi(back as i32);
        let shift = stagger(row) - mean;
        spots.extend((0..count).map(|c| (base + vec2((c as f32 - (count - 1) as f32 / 2.0) * pitch * m + shift * m, -lift * m * back as f32), sc)));
    }
    spots
}

/// An item's tap and sweep box: `[x, y, w, h]` in mock px around its foot at full size, scaled with the item.
pub fn spot_box((c, sc): (Vec2, f32), m: f32, [x, y, w, h]: [f32; 4]) -> Rect {
    Rect::new(c.x + x * sc * m, c.y + y * sc * m, w * sc * m, h * sc * m)
}

/// The front-most item whose box holds `p`, each box cut off at the foot of the row behind it: the back row stands over
/// the front row's heads, so its baskets and bodies must answer for themselves (#1275). Callers filter the pick after.
pub fn spot_at(spots: &[(Vec2, f32)], p: Vec2, m: f32, rel: [f32; 4]) -> Option<usize> {
    (0..spots.len()).rev().find(|&i| {
        let behind = spots.iter().map(|s| s.0.y).filter(|&y| y < spots[i].0.y).fold(f32::NEG_INFINITY, f32::max);
        p.y >= behind && spot_box(spots[i], m, rel).contains(p)
    })
}

/// The bonus day it is now (6am to 6am, local): the day a pet counts for.
pub fn today() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    coven_meta::bonus::day(now, super::focus_done::local_offset(now))
}

/// Whether something last petted on bonus day `loved_day` is loved today (0 is never).
pub fn loved(loved_day: u64) -> bool {
    loved_day != 0 && loved_day == today()
}

/// The rub being watched (a press that began on something pettable), and whether this press already petted (so its lift is no tap).
static RUB: Local<Option<super::sweep::Rub>> = Local::new(None);
static PETTED: Local<bool> = Local::new(false);
/// Whether the finger was down last frame, to tell a new press.
static DOWN: Local<bool> = Local::new(false);
/// Whether `SIGILS_PET` has fired.
static DEV_PET: Local<bool> = Local::new(false);

/// One frame of watching for a rub (#1250): the item `over` the finger when a press that began on one has gone back and
/// forth twice. `cell` sizes the strokes (a tenth of it is a stroke). `sweeping`: this press already left its spot as a
/// sweep (`Sweep::sweeping`), so it is no rub.
pub fn rub(at: Vec2, down: bool, sweeping: bool, cell: f32, over: impl Fn(Vec2) -> Option<usize>) -> Option<usize> {
    if let Some(n) = crate::dev::dev().pet.as_deref().and_then(|s| s.parse().ok()).filter(|_| !DEV_PET.get() && get_time() > 11.8) {
        DEV_PET.set(true);
        return Some(n);
    }
    if down && !DOWN.replace(true) {
        PETTED.set(false);
        RUB.set(over(at).map(|_| super::sweep::Rub::new(at)));
    }
    if !down || sweeping {
        DOWN.set(down);
        RUB.set(None);
        return None;
    }
    let rubbed = RUB.with_borrow_mut(|r| r.as_mut().is_some_and(|r| r.feed(at, get_time(), cell * 0.1)));
    let i = over(at).filter(|_| rubbed);
    PETTED.set(PETTED.get() || i.is_some());
    i
}

/// Whether the press in progress has petted: its lift must not tap, and its sweep is dropped.
pub fn petted() -> bool {
    PETTED.get()
}

/// A pet's three to five hearts each rise and fade over this many seconds, `HEART_GAP` after the one before.
const PET_S: f64 = 0.8;
const HEART_GAP: f64 = 0.09;
/// A pet showing: when it began, the slot petted, where its hearts start, whether ticks are on and how many were sent.
struct PetFx {
    at: f64,
    key: usize,
    from: Vec2,
    buzz: bool,
    ticks: usize,
}
static PETS: Local<Vec<PetFx>> = Local::new(Vec::new());

/// Something was petted (#1250): its hearts rise from `at` and `key` (its slot) squashes. `buzz` is the haptics switch.
pub fn pet(key: usize, at: Vec2, buzz: bool) {
    PETS.with_borrow_mut(|v| v.push(PetFx { at: get_time(), key, from: at, buzz, ticks: 0 }));
}

fn hearts_of(key: usize, t0: f64) -> usize {
    3 + (jewel::hash(key as u32 + 1, t0 as u32) * 3.0) as usize % 3
}

/// `SIGILS_PET` freezes a pet 0.45 s in, so a shot catches every heart and the squash however slowly the window draws.
fn frozen() -> bool {
    crate::dev::dev().pet.is_some()
}

/// How far slot `key`'s own sprite is squashed now, 0 to 0.08: a quick press and ease back, none under reduced motion.
pub fn pet_squash(key: usize) -> f32 {
    if crate::ui::motion::reduced() {
        return 0.0;
    }
    PETS.with_borrow(|v| v.iter().filter(|p| p.key == key).map(|p| ((if frozen() { 0.45 } else { get_time() - p.at }) / 0.35).clamp(0.0, 1.0)).filter(|&u| u < 1.0).map(|u| (u as f32 * std::f32::consts::PI).sin() * 0.08).fold(0.0, f32::max))
}

/// Draws every pet's hearts, ticks the phone for each as it appears, and forgets pets that are done.
pub fn hearts(m: f32) {
    PETS.with_borrow_mut(|v| {
        v.retain(|p| frozen() || get_time() - p.at < PET_S + HEART_GAP * 5.0);
        for p in v.iter_mut() {
            let now = if frozen() { p.at + 0.45 } else { get_time() };
            let n = hearts_of(p.key, p.at);
            while p.ticks < n && now - p.at >= HEART_GAP * p.ticks as f64 {
                crate::platform::buzz(p.buzz, crate::platform::Buzz::Pet);
                p.ticks += 1;
            }
            for k in 0..n {
                let u = ((now - p.at - HEART_GAP * k as f64) / PET_S) as f32;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let rise = if crate::ui::motion::reduced() { 0.0 } else { u * 38.0 };
                let x = (jewel::hash(p.key as u32 + 7, k as u32) - 0.5) * 40.0 + (u * 9.0 + k as f32).sin() * 3.0;
                let c = p.from + vec2(x, -rise - 6.0) * m;
                let (r, a) = (7.0 * m * (0.7 + 0.3 * pop(u, 0.0, 0.25)), (1.0 - u * u * u));
                let col = fade(HEART_PINK, a);
                draw_ellipse(c.x - r * 0.5, c.y - r * 0.35, r * 0.62, r * 0.62, 0.0, col);
                draw_ellipse(c.x + r * 0.5, c.y - r * 0.35, r * 0.62, r * 0.62, 0.0, col);
                draw_triangle(vec2(c.x - r * 1.07, c.y - r * 0.1), vec2(c.x + r * 1.07, c.y - r * 0.1), vec2(c.x, c.y + r * 1.15), col);
            }
        }
    });
}

/// The plate at the bottom left, 20, 736, 252 by 52 (wide enough for "cook pumpkin soup again" at near full size), lit
/// in `gem`, the mana it spends, and rising into place from 0.4 s after the screen opened. Shown only when there is
/// something to do, in `state` (Normal, or Disabled when she cannot pay). True when tapped.
pub fn plate(jw: &Jewels, k: &Mock, label: &str, gem: usize, e: f32, state: State) -> bool {
    plate_w(jw, k, label, gem, e, 252.0, state)
}

/// `plate` at mock width `w`, drawn and tapped alike: the Garden keeps 206 to clear its herbarium locket (x 233).
pub fn plate_w(jw: &Jewels, k: &Mock, label: &str, gem: usize, e: f32, w: f32, state: State) -> bool {
    plate_at(jw, k, label, gem, e, 20.0, w, state)
}

/// `plate_w` from mock x `x`, for two plates side by side (the Caves' two uses of a crystal).
#[allow(clippy::too_many_arguments)]
pub fn plate_at(jw: &Jewels, k: &Mock, label: &str, gem: usize, e: f32, x: f32, w: f32, state: State) -> bool {
    let r = k.r(x, 736.0, w, 52.0);
    let rise = (1.0 - ease((e - 0.4) / 0.3)) * 40.0 * k.m;
    e > 0.4 && Plate::new(Rect::new(r.x, r.y + rise, r.w, r.h), label, gem).state(state).draw(jw).tapped
}

/// The hero press after a tap at `since` (`get_time()`): (scale, side shift in mock px). 0.96 for 80 ms, and when the
/// tap had nothing to do (`nothing`) a wiggle for 0.4 s.
pub fn press(since: f64, nothing: bool) -> (f32, f32) {
    let a = (get_time() - since) as f32;
    let s = if (0.0..0.08).contains(&a) { 0.96 } else { 1.0 };
    (s, if nothing && (0.0..0.4).contains(&a) { (a * 45.0).sin() * 5.0 * (1.0 - a / 0.4) } else { 0.0 })
}

/// The hero `r` as it is drawn: pressed down to 0.96 for 80 ms after a tap at `since` (`get_time()`), and, when that
/// tap had nothing to do (`nothing`), a small wiggle for 0.4 s.
pub fn pressed_hero(r: Rect, since: f64, nothing: bool) -> Rect {
    let (s, dx) = press(since, nothing);
    let dx = dx * r.w / 286.0;
    let c = r.center();
    Rect::new(c.x - r.w * s / 2.0 + dx, c.y - r.h * s / 2.0, r.w * s, r.h * s)
}

/// The pantry locket at `c` (radius 26 and swelling): `pic` draws a good inside (centre, width), `n` is how many it holds.
/// `landings` are the goods flying in, each as (seconds since it landed, whether it counts): it gulps, floats a "+1" and
/// bursts sparkles. True when tapped.
pub fn pantry_locket(jw: &Jewels, c: Vec2, n: u32, landings: &[(f32, bool)], m: f32, now: f32, pic: &dyn Fn(Vec2, f32)) -> bool {
    let gulp = landings.iter().map(|&(a, _)| (1.0 - (a / 0.18).abs()).max(0.0)).fold(0.0, f32::max);
    let r = (26.0 + 5.0 * gulp) * m;
    let tap = Locket::new(c, r, 1).ring(!landings.is_empty()).draw(jw, &|_| {}).tapped;
    pic(c + vec2(0.0, 2.0 * m), 15.0 * m * (1.0 + 0.15 * gulp));
    text(Style::Label.px(13.0 * m).tint(LABEL), &format!("pantry \u{b7} {n}"), vec2(c.x, c.y + r + 22.0 * m), 0.5);
    for (j, &(a, counts)) in landings.iter().enumerate() {
        let u = a / 0.7;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        if counts {
            text(Style::Body.px(16.0 * m).tint(fade(BUTTER, 1.0 - u)), "+1", vec2(c.x + 34.0 * m, c.y - (10.0 + 30.0 * u) * m), 0.5);
        }
        for i in 0..10 {
            let q = c + Vec2::from_angle(i as f32 * TAU / 10.0 + j as f32) * (r + 30.0 * m * ease(u));
            jewel::sparkle(q, 6.0 * m * (1.0 - u), now * 120.0, fade(WHITE, 1.0 - u));
        }
    }
    tap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ghost_finger_glides_for_1_2_s_then_again_every_4_s() {
        let _serial = crate::ui::local::serial();
        assert_eq!(ghost_at(0.5), None);
        assert_eq!(ghost_at(1.2), Some(0.0));
        assert!(ghost_at(1.8).is_some_and(|u| (u - 0.5).abs() < 1e-4));
        assert_eq!(ghost_at(3.0), None);
        assert!(ghost_at(7.0).is_some_and(|u| (u - 0.5).abs() < 1e-3), "the second pass, 5.2 s on");
    }

    #[test]
    fn the_first_tap_logs_once_a_visit() {
        let _serial = crate::ui::local::serial();
        assert_eq!(first_tap_line(f64::NAN, 10.0, None), None); // no tap yet
        assert_eq!(first_tap_line(f64::NAN, 10.0, Some((13.25, true))).as_deref(), Some("secs=3.2 was_locket=1"));
        assert_eq!(first_tap_line(10.0, 10.0, Some((14.0, false))), None); // this visit is already logged
        assert_eq!(first_tap_line(10.0, 20.0, Some((21.0, false))).as_deref(), Some("secs=1.0 was_locket=0")); // a new visit
    }

    #[test]
    fn a_tap_in_the_gap_between_lockets_is_not_a_locket_tap() {
        let _serial = crate::ui::local::serial();
        let cs = [(vec2(46.0, 648.0), 25.0), (vec2(120.0, 648.0), 25.0)];
        assert!(on_locket(vec2(120.0, 680.0), cs, 1.0));
        assert!(!on_locket(vec2(83.0, 648.0), cs, 1.0)); // midway, in the gap
        assert!(on_locket(vec2(120.0, 686.0), [(vec2(120.0, 648.0), 29.0)], 1.0)); // 38 off the chosen locket
        assert!(!on_locket(vec2(120.0, 686.0), cs, 1.0));
    }
}
