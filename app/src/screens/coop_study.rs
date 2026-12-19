//! The Research screen (#577): the attic study. Sky starts a blueprint (the barn plans first, then any animal home or place,
//! #1545) through `meta::research`, and the paid focus minutes saved in the tube draw it. A learned place is built here.
use crate::frame::Kit;
use crate::ui::motion;
use super::*;
mod art;
use crate::ui::light::{ease, line};
use crate::ui::state::State;
use art::{attic, plan, tube, Paper};
use crate::ui::local::Local;
use coven_meta::{barn::{Animal, Barn, Stage}, garden::{Garden, SKY}, research::{self as rs, Lack, Research}, Save};

const PRICE: u32 = rs::COST;
const MINUTES: u32 = rs::STUDY_MIN;
const TRACE: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    Desk,
    Book,
    Barn,
}
/// The research room's one name (#1666): Isle label, meet plate and plaque all read these.
pub const STUDY_NAME: &str = "study";
pub const THE_STUDY_NAME: &str = "the study";

/// What the screen remembers between frames; the study itself lives in the save.
struct Study {
    room: Room,
    pick: Option<rs::Study>, // the scroll on the desk
    last_seen: f32, // credited minutes represented by the lines that were visible when the player left
    returned: f64,
    completed_at: Option<f64>,
    paid: f64,
    placed: f64,
    source: Vec2,
    page: usize, // the book's open page, an index into the learned plans
    seeded: bool, // this run has entered once: what the save already held is not traced again
    asked: Option<Animal>, // "build it" on an animal's home: the Barn opens on it next (#577)
}

impl Default for Study {
    fn default() -> Self {
        Self::NEW
    }
}

impl Study {
    const NEW: Self = Self {
        room: Room::Desk,
        pick: None,
        last_seen: 0.0,
        returned: -10.0,
        completed_at: None,
        paid: -10.0,
        placed: -10.0,
        source: Vec2::ZERO,
        page: 0,
        seeded: false,
        asked: None,
    };

    /// The minutes drawn at `now`: the trace from what she last saw to the saved `minutes`.
    fn drawn(&self, minutes: u32, now: f64, calm: bool) -> f32 {
        let t = if calm { 1.0 } else { ease((now - self.returned) as f32 / TRACE) };
        self.last_seen + (minutes as f32 - self.last_seen) * t
    }

    fn leave(&mut self, room: Room, minutes: u32, now: f64, calm: bool) {
        self.last_seen = self.drawn(minutes, now, calm);
        self.room = room;
    }
}

static STUDY: Local<Study> = Local::new(Study::NEW);

/// The saved minutes of `w`: the running tube's, or the whole of a learned blueprint.
fn saved_minutes(r: &rs::Research, w: Option<rs::Study>) -> u32 {
    match w {
        Some(w) if r.learned(w) => MINUTES,
        Some(w) => r.tubes.iter().find(|t| t.study == Some(w)).map_or(0, |t| t.done_min),
        None => 0,
    }
}

/// The study on the desk: the one running in tube 1, else the scroll she just placed.
fn subject(s: &Study, r: &rs::Research) -> Option<rs::Study> {
    r.tubes[0].study.or(s.pick)
}

/// The book page the desk's book opens on: the subject's, else the place the Build plate named (#1635), else the first.
fn book_page(save: &Save, who: Option<rs::Study>) -> usize {
    let at = |w: rs::Study| save.research.learned.iter().position(|&l| l == w);
    who.and_then(at).or_else(|| save.build_place().and_then(at)).unwrap_or(0)
}

/// The scrolls on the tray: every plan not learned yet, the ones she can study now first (the rest sleep behind the barn plans).
fn offered(r: &rs::Research, level: u32) -> Vec<rs::Study> {
    let mut v: Vec<_> = rs::Study::ALL.into_iter().filter(|&w| !r.learned(w) && !(w == rs::Study::Hive && !coven_meta::garden::Category::Flowers.unlocked(u32::MAX))).collect(); // no flower seed can be won yet, so the hive scroll could never start (#1344)
    v.sort_by_key(|&w| r.locked(w, level).is_some());
    v
}

/// Entering: a running study stays on the desk, so its done step shows even when it finished off this screen. Once
/// she has seen that done step the plan lives in the book and the desk is ready for the next scroll.
fn enter(s: &mut Study, r: &rs::Research) {
    if let Some(w) = r.tubes[0].study.or(r.fresh) {
        s.pick = Some(w);
    }
    if !std::mem::replace(&mut s.seeded, true) && r.fresh.is_none() {
        s.last_seen = saved_minutes(r, subject(s, r)) as f32;
    }
    if s.completed_at.is_some() && subject(s, r).is_some_and(|w| r.learned(w)) {
        (s.pick, s.last_seen, s.completed_at) = (None, 0.0, None);
    }
}

/// Sends an unpaid scroll back to the tray. True when it went; a paid study stays on the desk.
fn put_back(s: &mut Study, r: &rs::Research) -> bool {
    let unpaid = r.tubes[0].study.is_none() && s.pick.is_some_and(|w| !r.learned(w));
    if unpaid {
        s.pick = None;
    }
    unpaid
}

/// The book's page `i`: every learned plan in turn, each with its build plate until the home is built.
fn page(r: &rs::Research, i: usize) -> Option<rs::Study> {
    r.learned.get(i % r.learned.len().max(1)).copied()
}

pub fn title(w: rs::Study) -> &'static str {
    ["coop", "cow stall", "hive", "cloud pen", "barn", "caves", "wardrobe", "record room"][w as usize]
}

/// Whether `w` is built: an animal's home in the Barn (#448; the coop never is: Pip comes with the Barn), or a place here.
fn built(b: &Barn, r: &Research, w: rs::Study) -> bool {
    match w.animal() {
        Some(a) => w != rs::Study::Coop && b.stages[a as usize] != Stage::Empty,
        None => r.built(w),
    }
}

/// The build plate's label and mana for a learned `w`, and why it sleeps: a place shows its cost and the first colour she is short of.
fn build_plate(w: rs::Study, g: &Garden, r: &Research) -> (String, usize, Option<String>) {
    if w.animal().is_some_and(|a| a != Animal::Hen) && !r.built(rs::Study::BarnPlans) {
        return (format!("build the {}", title(w)), Gem::SUN, Some("build the barn first".into()));
    }
    let Some(&(gem, _)) = w.cost().first() else { return (format!("build the {}", title(w)), Gem::SUN, None) };
    let cost: Vec<_> = w.cost().iter().map(|&(c, n)| format!("{n} {}", colour_name(c))).collect();
    let short = w.cost().iter().find(|&&(c, n)| g.mana[c as usize] < n).map(|&(c, n)| needs_mana(n, c));
    (format!("build · {}", cost.join(" + ")), gem as usize, short)
}

/// "Build it" on a finished blueprint: a place is paid for here; the coop shows its footprint; the others open their home in the Barn.
fn build(s: &mut Study, save: &mut Save, w: rs::Study, minutes: u32, now: f64, calm: bool) -> Option<Event> {
    let Some(a) = w.animal() else {
        match save.research.build(w, &mut save.garden) {
            Ok(()) => sfx::play(sfx::POUR_MANA),
            Err(why) => why_not(&lack(why)),
        }
        return None;
    };
    if a == Animal::Hen {
        s.leave(Room::Barn, minutes, now, calm);
        return None;
    }
    s.leave(Room::Desk, minutes, now, calm);
    s.asked = Some(a);
    Some(Event::OpenBarn)
}

/// Map paid time onto architectural details. The first session completes the walls and the next adds the roof.
fn ink(minutes: f32, w: rs::Study) -> f32 {
    let (strokes, walls_n, roof_n) = (&plan(w).strokes[..], plan(w).walls, plan(w).roof);
    let lengths = |slice: &[(Vec2, Vec2)]| slice.iter().map(|(a, b)| ((*b - *a) * vec2(150.0, 124.0)).length()).sum::<f32>();
    let total = lengths(strokes);
    let walls = lengths(&strokes[..walls_n]) / total;
    let roof = lengths(&strokes[..roof_n]) / total;
    let mark = 0.022;
    if minutes <= 20.0 {
        mark + (walls - mark) * minutes / 20.0
    } else if minutes <= 32.0 {
        walls + (roof - walls) * (minutes - 20.0) / 12.0
    } else {
        roof + (1.0 - roof) * (minutes - 32.0) / 18.0
    }
}

fn completion_pulse(age: f32) -> f32 {
    ease(age / 0.14) * (1.0 - ease((age - 0.14) / 0.44))
}

fn scroll_icon(k: &Mock, c: Vec2, scale: f32, alpha: f32, w: rs::Study) {
    let r = 26.0 * k.m * scale;
    let roll = Rect::new(c.x - r * 0.78, c.y + 0.22 * r, r * 1.56, r * 0.40);
    draw_rectangle(roll.x, roll.y, roll.w, roll.h, fade(PARCHMENT, alpha));
    for x in [roll.x, roll.right()] {
        draw_ellipse(x, roll.center().y, r * 0.12, roll.h * 0.5, 0.0, fade(INK, alpha));
    }
    art::portrait(w, c - vec2(0.0, 0.12 * r), r * 1.27, alpha);
}

/// Why a study can't start, in her words.
fn lack(l: Lack) -> String {
    match l {
        Lack::Mana => needs_mana(PRICE, Gem::SKY as u8),
        Lack::Asleep | Lack::Busy | Lack::Running => "the tube is busy studying \u{2728}".into(),
        Lack::Learned => "this plan is already learned \u{2728}".into(),
        Lack::Plans => "the barn plans come first \u{2728}".into(),
        Lack::Blueprint => "learn its blueprint first \u{2728}".into(),
        Lack::Built => "it's built already \u{2728}".into(),
        Lack::Flowers => "needs flowers \u{2728}".into(),
    }
}

fn footprint(jw: &Jewels, k: &Mock, now: f32) {
    let r = k.r(52.0, 100.0, 286.0, 430.0);
    let pts = lancet_pts(r);
    place::hero_fill(r, &pts, |p| mix(WALL_TOP, WALL_LOW, (p.y - r.y) / r.h));
    let p = |x, y| k.p(x, y);
    // The moonlit barn floor anchors the footprint. The sky elevation has the same roof and round window as the sheet.
    for i in 0..7 {
        let x = 66.0 + 42.0 * i as f32;
        line(p(195.0 + (x - 195.0) * 0.60, 386.0), p(x, 526.0), 1.1 * k.m, fade(SILVER, 0.21));
    }
    for y in [388.0, 414.0, 450.0, 502.0] {
        line(p(57.0, y), p(333.0, y), k.m, fade(SILVER, 0.17));
    }
    let front = |v: Vec2| p(55.0 + v.x * 237.0, 200.0 + v.y * 275.0);
    let offset = vec2(43.0, -26.0) * k.m;
    let edge = |a, b| line(a, b, 2.3 * k.m, GEMS[Gem::SKY]);
    let bottom_l = front(vec2(0.22, 0.86));
    let bottom_r = front(vec2(0.78, 0.86));
    let apex = front(vec2(0.50, 0.18));
    let eave = front(vec2(0.84, 0.52)); // the front roof stroke's right end: gable(0.22, 0.78, 0.46, 0.18, 0.06) in art.rs
    jw.glow((bottom_l + bottom_r) * 0.5, 120.0 * k.m, fade(GEMS[Gem::SKY], 0.28));
    for (a, b) in [
        (bottom_l, bottom_l + offset),
        (bottom_r, bottom_r + offset),
        (bottom_l + offset, bottom_r + offset),
        (apex, apex + offset),
        (apex + offset, eave + offset),
        (eave, eave + offset),
        (front(vec2(0.78, 0.46)) + offset, bottom_r + offset),
    ] {
        edge(a, b);
    }
    for &(a, b) in &plan(rs::Study::Coop).strokes {
        edge(front(a), front(b));
    }
    place::hero_frame(jw, &pts, Gem::SKY, k.m, now);
}

/// The room a visit opens on: the desk, or the book page of a place she can pay for, the build plate under her finger
/// (#1635). A running study keeps the desk, and its book opens on that page (`book_page`).
fn arrive(s: &mut Study, save: &Save) {
    s.room = Room::Desk;
    enter(s, &save.research);
    if subject(s, &save.research).is_none() && save.build_place().is_some() {
        (s.room, s.page) = (Room::Book, book_page(save, None));
    }
}

pub fn visit(save: &Save, entering: bool) {
    STUDY.with_borrow_mut(|s| {
        if entering {
            s.returned = get_time();
            arrive(s, save);
        } else {
            if s.room == Room::Desk {
                s.last_seen = s.drawn(saved_minutes(&save.research, subject(s, &save.research)), get_time(), motion::reduced());
            }
            put_back(s, &save.research);
        }
    });
}

/// The home Research's "build it" asked the Barn to open on, once.
pub fn take_asked() -> Option<Animal> {
    STUDY.with_borrow_mut(|s| s.asked.take())
}

pub fn draw(kit: &Kit, swish: &mut super::swish::SwishUi, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    STUDY.with_borrow_mut(|s| draw_room(s, swish, save, store, jw))
}

fn draw_room(s: &mut Study, swish: &mut super::swish::SwishUi, save: &mut Save, store: &crate::store::Store, jw: &Jewels) -> Option<Event> {
    if !s.seeded {
        enter(s, &save.research); // opened without a visit (a desktop shot starts here)
    }
    let k = Mock::new();
    let mut out = None;
    let now = get_time();
    let calm = motion::reduced();
    let desk = k.r(136.0, 324.0, 150.0, 124.0);
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    let plate = |label: &str, gem, state| place::plate(jw, &k, label, gem, 2.0, state);
    let who = subject(s, &save.research);
    let minutes = saved_minutes(&save.research, who);
    let learned = who.is_some_and(|w| save.research.learned(w));
    let started = learned || save.research.tubes[0].study.is_some();
    let sky = save.garden.mana[SKY as usize];
    let name = match s.room {
        Room::Desk => THE_STUDY_NAME,
        Room::Book => "blueprints",
        Room::Barn => "the barn",
    };
    if header(jw, &k, name, true, (s.room == Room::Desk).then_some((Gem::SKY as u8, sky))) {
        if s.room == Room::Desk {
            // back first sends an unpaid scroll to the tray, then leaves
            return (!put_back(s, &save.research)).then_some(Event::Back);
        }
        s.room = Room::Desk;
        s.returned = now;
        return None;
    }

    match s.room {
        Room::Desk => {
            let elapsed = (now - s.paid) as f32;
            let poured = if calm { 1.0 } else { ease(elapsed / 0.55) };
            let shown = s.drawn(minutes, now, calm);
            let whole = learned && shown >= MINUTES as f32;
            let completion_age = whole.then(|| (now - *s.completed_at.get_or_insert(now)) as f32);
            if whole && save.research.fresh == who {
                save.research.fresh = None;
                store.write(save);
            }
            let pulse = if calm { 0.0 } else { completion_age.map_or(0.0, completion_pulse) };
            let first_mark = if calm { 1.0 } else { ease((elapsed - 0.37) / 0.27) };
            let progress = match who { Some(w) if started => ink(shown, w) * first_mark, _ => 0.0 };
            let fill = if started { poured * (1.0 - shown / MINUTES as f32) } else { 0.0 };
            let arriving = !calm && !started && who.is_some() && now - s.placed < 0.32;
            let paper = who.filter(|_| !arriving).map(|who| Paper {
                who,
                fraction: progress,
                previous: if elapsed < 0.64 { 0.0 } else { ink(s.last_seen, who) },
                pen: started && !calm && (first_mark < 1.0 || shown < minutes as f32),
                pulse,
            });
            attic(jw, &k, big, paper, [fill, 0.0], started && !whole && !calm, now as f32);
            if arriving {
                let u = ease((now - s.placed) as f32 / 0.32);
                scroll_icon(&k, s.source.lerp(desk.center(), u), 1.0 + 0.25 * u, 1.0, who.unwrap_or(rs::Study::Coop));
            }
            let level = save.progress.level();
            let avail = offered(&save.research, level);
            let tray = who.is_none();
            let message = if tray && avail.is_empty() {
                "every plan is learned! \u{2728}".into()
            } else if tray {
                "tap or swish a scroll onto the desk".into()
            } else if learned {
                "blueprint learned!".into()
            } else if started {
                format!("{} focused min to go", MINUTES - minutes)
            } else {
                format!("pour {} to begin", colour_name(Gem::SKY as u8))
            };
            place::plaque(big, who.map_or(THE_STUDY_NAME, title), &message, k.m);
            if tray && !avail.is_empty() {
                let area = k.r(20.0, 609.0, 348.0, 110.0);
                if let Some((i, from, _)) = swish::tray_at(swish, jw, &k, 43, avail.len(), area, big, false, &|i| save.research.locked(avail[i], level).is_none(), &|i, c, scale, held| {
                    if scale > 0.0 {
                        let locked = save.research.locked(avail[i], level);
                        scroll_icon(&k, c, if held { 1.28 } else { scale }, if locked.is_some() { 0.45 } else { 1.0 }, avail[i]);
                        if !held {
                            let name = if locked == Some(Lack::Flowers) { "needs flowers" } else { title(avail[i]) };
                            place::caption(c, 27.0 * k.m, name, true, 1.0, k.m);
                        }
                    }
                }) {
                    if let Some(why) = save.research.locked(avail[i], level) {
                        why_not(&lack(why));
                    } else {
                        s.pick = Some(avail[i]);
                        (s.last_seen, s.completed_at) = (0.0, None);
                        s.source = from;
                        s.placed = now;
                    }
                }
            } else if tray {
                // nothing left to study: only the book
                let book = k.p(238.0, 652.0);
                if Locket::new(book, 26.0 * k.m, Gem::SKY).lit(true).draw(jw, &|c| icon::draw(Icon::Journal, c, 25.0 * k.m, SILVER)).tapped {
                    s.page = 0;
                    s.leave(Room::Book, minutes, now, calm);
                }
                place::caption(book, 26.0 * k.m, &format!("blueprints · {}", save.research.learned.len()), false, 1.0, k.m);
            } else {
                let w = who.unwrap_or(rs::Study::Coop);
                let tc = k.p(64.0, 652.0);
                Locket::new(tc, 29.0 * k.m, Gem::SKY).lit(started).draw(jw, &|c| tube(jw, c, 38.0 * k.m, fill, false, k.m, now as f32));
                place::progress_ring(tc, 29.0 * k.m, Gem::SKY, minutes as f32 / MINUTES as f32, k.m);
                place::caption(tc, 29.0 * k.m, "tube 1", true, 1.0, k.m);
                place::sleeping(jw, k.p(151.0, 652.0), 25.0 * k.m, "level 5", true, "another tube lights at level 5! \u{2728}", k.m);
                let book = k.p(238.0, 652.0);
                // Let the last mark arrive in the book. The learned item and Build shortcut are usable immediately.
                let filed = completion_age.unwrap_or(f32::INFINITY) - 0.14;
                if learned && !calm && (0.0..0.38).contains(&filed) {
                    let u = ease(filed / 0.38);
                    let bead = desk.center().lerp(book, u) - vec2(28.0, 30.0) * k.m * (u * std::f32::consts::PI).sin();
                    jw.glow(bead, 23.0 * k.m, fade(GEMS[Gem::SKY], 0.8));
                    icon::draw(Icon::Sparkle, bead, 11.0 * k.m, CREAM);
                }
                let open =
                    Locket::new(book, 26.0 * k.m, Gem::SKY).lit(!save.research.learned.is_empty()).draw(jw, &|c| icon::draw(Icon::Journal, c, 25.0 * k.m, SILVER)).tapped;
                place::caption(book, 26.0 * k.m, &format!("blueprints · {}", save.research.learned.len()), false, 1.0, k.m);
                if open {
                    s.page = book_page(save, who);
                    s.leave(Room::Book, minutes, now, calm);
                } else if !started {
                    if plate(&format!("study · {PRICE} {}", colour_name(Gem::SKY as u8)), Gem::SKY, State::Normal) {
                        match save.research.start(0, w, &mut save.garden, save.progress.level()) {
                            Ok(()) => {
                                s.paid = now;
                                store.write(save);
                                sfx::play(sfx::POUR_MANA);
                            }
                            Err(why) => why_not(&lack(why)),
                        }
                    }
                } else if learned && !built(&save.barn, &save.research, w) {
                    let (label, gem, why) = build_plate(w, &save.garden, &save.research);
                    if plate(&label, gem, why.as_deref().map_or(State::Normal, |why| State::Disabled { why })) {
                        out = build(s, save, w, minutes, now, calm);
                        store.write(save);
                    }
                }
            }
        }
        Room::Book => {
            let pts = lancet_pts(big);
            place::hero_fill(big, &pts, |_| WALL_TOP);
            let pages = k.r(75.0, 264.0, 240.0, 143.0);
            draw_rectangle(pages.x, pages.y, pages.w, pages.h, PARCHMENT);
            line(k.p(192.0, 268.0), k.p(192.0, 403.0), 2.0 * k.m, BRASS);
            let pages_n = save.research.learned.len();
            let turn = |c| icon::draw(Icon::Chevron, c, 15.0 * k.m, SILVER);
            if pages_n > 1 && Locket::new(k.p(306.0, 398.0), 17.0 * k.m, Gem::SKY).draw(jw, &turn).tapped {
                s.page = (s.page + 1) % pages_n;
            }
            let page = page(&save.research, s.page);
            if let Some(w) = page {
                art::portrait(w, k.p(134.0, 327.0), 58.0 * k.m, 1.0);
                text(Style::Caption.px(16.0 * k.m).tint(INK), title(w), k.p(134.0, 375.0), 0.5);
                art::blueprint(jw, k.r(200.0, 285.0, 105.0, 95.0), Paper { who: w, fraction: 1.0, previous: 1.0, pen: false, pulse: 0.0 }, k.m);
            }
            place::hero_frame(jw, &pts, Gem::SKY, k.m, now as f32);
            let note = match page {
                None => "your learned plans will go here".to_string(),
                Some(w) if built(&save.barn, &save.research, w) => format!("{} · built", title(w)),
                Some(w) if pages_n > 1 => format!("{} · page {} of {pages_n}", title(w), s.page % pages_n + 1),
                Some(w) => format!("{} · learned", title(w)),
            };
            place::plaque(big, "blueprint book", &note, k.m);
            if let Some(w) = page.filter(|&w| !built(&save.barn, &save.research, w)) {
                let (label, gem, why) = build_plate(w, &save.garden, &save.research);
                if plate(&label, gem, why.as_deref().map_or(State::Normal, |why| State::Disabled { why })) {
                    out = build(s, save, w, saved_minutes(&save.research, Some(w)), now, calm);
                    store.write(save);
                }
            }
        }
        Room::Barn => {
            footprint(jw, &k, now as f32);
            place::plaque(big, "Pip's coop", "footprint ready · build a nest here", k.m);
            if plate(&format!("back to {THE_STUDY_NAME}"), Gem::SKY, State::Normal) {
                s.returned = now;
                s.room = Room::Desk;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn study_names_agree() {
        let _serial = crate::ui::local::serial();
        assert_eq!(super::THE_STUDY_NAME, format!("the {}", super::STUDY_NAME));
    }

    use super::*;
    #[test]
    fn the_build_plate_lands_on_the_place_it_named_with_or_without_a_running_study() {
        let _serial = crate::ui::local::serial();
        use rs::Study::*;
        let mut save = Save::new();
        save.research.learned = vec![BarnPlans, CavesMap];
        save.research.built = vec![BarnPlans];
        save.garden.mana[coven_meta::garden::PURPLE as usize] = 6;
        assert_eq!(save.build_place(), Some(CavesMap));
        let mut s = Study::NEW;
        arrive(&mut s, &save);
        assert!(s.room == Room::Book && s.page == 1, "no study running: straight to the caves page");
        save.research.tubes[0].study = Some(Coop);
        let mut s = Study::NEW;
        arrive(&mut s, &save);
        assert!(s.room == Room::Desk, "a running study keeps the desk");
        assert_eq!(book_page(&save, subject(&s, &save.research)), 1, "the book opens on the caves, not the barn");
    }

    #[test]
    fn the_trace_runs_from_what_she_saw_to_the_saved_minutes() {
        let _serial = crate::ui::local::serial();
        let mut s = Study { returned: 10.0, ..Default::default() };
        assert_eq!(s.drawn(20, 10.0, false), 0.0);
        assert_eq!(s.drawn(20, 11.0, false), 20.0);
        assert_eq!(s.drawn(20, 10.0, true), 20.0);
        s.leave(Room::Book, 20, 12.0, false);
        assert!(s.room == Room::Book && s.last_seen == 20.0);
        assert_eq!(ink(50.0, rs::Study::BarnPlans), 1.0);
    }

    #[test]
    fn the_saved_tube_and_the_book_give_the_minutes() {
        let _serial = crate::ui::local::serial();
        let mut r = rs::Research::default();
        let mut g = coven_meta::garden::Garden::default();
        assert_eq!(saved_minutes(&r, Some(rs::Study::BarnPlans)), 0);
        g.mana[SKY as usize] = PRICE;
        r.start(0, rs::Study::BarnPlans, &mut g, 3).unwrap();
        r.credit(20);
        assert_eq!(saved_minutes(&r, Some(rs::Study::BarnPlans)), 20);
        r.credit(MINUTES);
        assert_eq!((saved_minutes(&r, Some(rs::Study::BarnPlans)), r.learned.len()), (MINUTES, 1));
    }

    #[test]
    fn the_tray_offers_every_plan_not_yet_learned() {
        let _serial = crate::ui::local::serial();
        use rs::Study::*;
        let mut r = rs::Research::default();
        let v = offered(&r, 99);
        assert_eq!(v.len(), 7, "no hive scroll while no flower seed can be won");
        assert_eq!(v[0], BarnPlans, "the barn plans first");
        assert!(v[1..].iter().all(|&w| r.locked(w, 99) == Some(Lack::Plans)), "the rest sleep behind them");
        r.learned = vec![BarnPlans, Coop, Hive];
        assert_eq!(offered(&r, 99), [Stall, CloudPen, CavesMap, PatternBook, RecordRoom]);
    }

    #[test]
    fn every_plan_has_walls_inside_its_roof_inside_its_strokes() {
        let _serial = crate::ui::local::serial();
        for w in rs::Study::ALL {
            let p = plan(w);
            assert!(0 < p.walls && p.walls < p.roof && p.roof < p.strokes.len(), "{}", title(w));
            assert!(p.strokes.iter().all(|(a, b)| [a, b].iter().all(|v| (0.0..=1.0).contains(&v.x) && (0.0..=1.0).contains(&v.y))));
            assert_eq!(ink(50.0, w), 1.0);
        }
    }

    #[test]
    fn an_unpaid_scroll_goes_back_and_a_paid_one_stays() {
        let _serial = crate::ui::local::serial();
        let (mut r, mut g) = (rs::Research::default(), coven_meta::garden::Garden::default());
        let mut s = Study { pick: Some(rs::Study::Hive), ..Default::default() };
        assert!(put_back(&mut s, &r) && s.pick.is_none());
        s.pick = Some(rs::Study::BarnPlans);
        g.mana[SKY as usize] = PRICE;
        r.start(0, rs::Study::BarnPlans, &mut g, 3).unwrap();
        assert!(!put_back(&mut s, &r) && s.pick == Some(rs::Study::BarnPlans));
    }

    #[test]
    fn the_done_step_shows_once_then_the_book_offers_every_plan() {
        let _serial = crate::ui::local::serial();
        let (mut r, mut g) = (rs::Research::default(), coven_meta::garden::Garden::default());
        g.mana[SKY as usize] = PRICE;
        r.start(0, rs::Study::BarnPlans, &mut g, 3).unwrap();
        let mut s = Study::default();
        enter(&mut s, &r); // she looks in on the running study, then focus finishes it off this screen
        r.credit(MINUTES);
        enter(&mut s, &r);
        assert_eq!(subject(&s, &r), Some(rs::Study::BarnPlans), "the done desk shows on her return");
        s.completed_at = Some(1.0); // the desk drew it whole
        enter(&mut s, &r);
        assert_eq!(subject(&s, &r), None, "then the desk is ready for the next scroll");
        r.learned.push(rs::Study::Stall);
        assert_eq!((page(&r, 0), page(&r, 1), page(&r, 2)), (Some(rs::Study::BarnPlans), Some(rs::Study::Stall), Some(rs::Study::BarnPlans)));
        assert_eq!(page(&rs::Research::default(), 0), None);
    }

    #[test]
    fn a_study_finished_before_a_restart_still_shows_its_done_step() {
        let _serial = crate::ui::local::serial();
        let (mut r, mut g) = (rs::Research::default(), coven_meta::garden::Garden::default());
        g.mana[SKY as usize] = PRICE;
        r.start(0, rs::Study::BarnPlans, &mut g, 3).unwrap();
        r.credit(MINUTES);
        let mut s = Study::default(); // a fresh run: nothing remembered in memory
        enter(&mut s, &r);
        assert_eq!((subject(&s, &r), s.last_seen), (Some(rs::Study::BarnPlans), 0.0), "traced from blank, once");
        let mut s = Study::default();
        enter(&mut s, &rs::Research { learned: r.learned.clone(), ..Default::default() });
        assert_eq!(subject(&s, &r), None, "an already-seen plan is in the book, not on the desk");
    }

    #[test]
    fn the_first_visit_of_a_run_does_not_retrace_a_running_study() {
        let _serial = crate::ui::local::serial();
        let (mut r, mut g) = (rs::Research::default(), coven_meta::garden::Garden::default());
        g.mana[SKY as usize] = PRICE;
        r.start(0, rs::Study::BarnPlans, &mut g, 3).unwrap();
        r.credit(20);
        let mut s = Study::default();
        enter(&mut s, &r);
        assert_eq!(s.last_seen, 20.0);
        r.credit(10);
        enter(&mut s, &r);
        assert_eq!(s.last_seen, 20.0, "later visits trace the new minutes");
    }

    #[test]
    fn a_new_save_studies_the_coop_then_the_stall_and_builds_the_stall() {
        let _serial = crate::ui::local::serial();
        use coven_meta::barn::{Barn, COW_HAY, COW_SUN, SUN};
        let (mut r, mut g, mut b) = (Research { learned: vec![rs::Study::BarnPlans], ..Default::default() }, Garden::default(), Barn::default());
        let lv = Animal::Cow.arrives();
        for w in [rs::Study::Coop, rs::Study::Stall] {
            g.mana[SKY as usize] = PRICE;
            r.start(0, w, &mut g, lv).unwrap();
            r.credit(MINUTES);
        }
        assert!(r.learned(rs::Study::Stall) && !built(&b, &r, rs::Study::Stall));
        assert_eq!(b.project(&r), Some(Animal::Cow), "the Barn's project entry is the stall");
        assert!(build(&mut Study::default(), &mut Save::new(), rs::Study::Stall, MINUTES, 0.0, true) == Some(Event::OpenBarn));
        (g.hay, g.mana[SUN as usize]) = (COW_HAY, COW_SUN);
        b.pay(Animal::Cow, 0, &mut g, &r).unwrap();
        b.pay(Animal::Cow, 1, &mut g, &r).unwrap();
        assert!(built(&b, &r, rs::Study::Stall), "the book shows it built, with no build plate");
        b.credit(25, lv);
        assert!(b.move_in(Animal::Cow, "Clover"));
        assert!(b.living(lv).any(|a| a == Animal::Cow));
        assert!(!built(&b, &r, rs::Study::Coop), "the coop is never built: Pip comes with the Barn");
    }

    #[test]
    fn a_learned_place_is_built_here_and_its_plate_sleeps_while_short() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.research.learned = vec![rs::Study::BarnPlans, rs::Study::CavesMap];
        let (label, gem, why) = build_plate(rs::Study::CavesMap, &save.garden, &save.research);
        assert!(label.contains('6') && gem == coven_meta::garden::PURPLE as usize && why.is_some(), "{label}");
        save.garden.mana[coven_meta::garden::PURPLE as usize] = 6;
        assert_eq!(build_plate(rs::Study::CavesMap, &save.garden, &save.research).2, None);
        assert_eq!(save.research.build(rs::Study::CavesMap, &mut save.garden), Ok(())); // what `build` pays with
        assert!(build_plate(rs::Study::CavesMap, &save.garden, &save.research).2.is_some(), "spent");
        assert!(built(&save.barn, &save.research, rs::Study::CavesMap) && save.garden.mana[coven_meta::garden::PURPLE as usize] == 0);
        assert!(!built(&save.barn, &save.research, rs::Study::BarnPlans), "learned, not built");
    }

    #[test]
    fn an_animal_home_sleeps_until_the_barn_is_built() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.research.learned = vec![rs::Study::BarnPlans, rs::Study::Stall];
        let why = |s: &Save| build_plate(rs::Study::Stall, &s.garden, &s.research).2;
        assert_eq!(why(&save).as_deref(), Some("build the barn first"));
        save.research.built.push(rs::Study::BarnPlans);
        assert_ne!(why(&save).as_deref(), Some("build the barn first"));
    }

    #[test]
    fn completion_peaks_once_and_settles() {
        let _serial = crate::ui::local::serial();
        assert_eq!(completion_pulse(0.0), 0.0);
        assert_eq!(completion_pulse(0.14), 1.0);
        assert!(completion_pulse(0.3) < 1.0);
        assert_eq!(completion_pulse(0.60), 0.0);
        assert_eq!(completion_pulse(20.0), 0.0);
    }
}
