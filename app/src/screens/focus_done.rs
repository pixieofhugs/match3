//! "FocusDone": the spell she finished and its last cast, one total, the break's moons, and Bumbleina's news of the buds.
use super::*;
use coven_meta::barn::Animal;
use coven_meta::focus::Phase;
use coven_meta::garden::Bud;
use coven_meta::xp::{self, Row, Unlock};
use coven_meta::{caves, kitchen, Save};
use std::cell::RefCell;
use ui::control::Lit;

thread_local! {
    /// The last settled session's news (#683), read by FocusDone.
    static NEWS: RefCell<Vec<(Place, String)>> = const { RefCell::new(Vec::new()) };
}

/// The places a focus session fills (#683): Kitchen (House), Caves and Barn (Map).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Kitchen,
    Caves,
    Barn,
}

impl Place {
    pub fn event(self) -> Event {
        [Event::OpenKitchen, Event::OpenCaves, Event::OpenBarn][self as usize]
    }

    /// Something waits there to collect, among the burners, nooks and animals its screen opens on.
    pub fn ready(self, s: &Save) -> bool {
        let lv = s.progress.level();
        match self {
            Place::Kitchen => (0..kitchen::burners(lv.max(kitchen::wakes()))).any(|i| s.kitchen.ready(i)),
            Place::Caves => (0..caves::NOOKS).any(|i| s.caves.ready(i)),
            Place::Barn => s.barn.first_ready(lv.max(Animal::Hen.arrives())).is_some(),
        }
    }
}

/// An unlock as the level-up card and the progress line name it.
pub fn unlock_name(u: Unlock) -> String {
    match u {
        Unlock::Pot => "a new pot".into(),
        Unlock::Colour(c) => format!("{} {}", coven_meta::garden::name(c), coven_meta::garden::MANA),
        Unlock::Seeds(n, _) => format!("{n} seeds"),
        Unlock::Place(p) => format!("the {p}"),
        Unlock::Animal(a) => format!("the {}", a.name()),
        Unlock::Burner => "a new burner".into(),
    }
}

/// The level-up card's words (#856): the first place that woke leads ("the kitchen woke!"), else the level; the rest of
/// the rows follow. With the place's event for its button, if a place woke.
pub fn level_up_words(news: &[Row]) -> (String, Vec<String>, Option<(Place, &'static str)>) {
    let place = news.iter().find_map(|r| match r.1 {
        Unlock::Place("kitchen") => Some((Place::Kitchen, "kitchen")),
        Unlock::Place("barn") => Some((Place::Barn, "barn")),
        Unlock::Place("caves") => Some((Place::Caves, "caves")),
        _ => None,
    });
    let title = match place {
        Some((_, p)) => format!("the {p} woke!"),
        None => format!("level {}!", news.last().map_or(1, |r| r.0)),
    };
    let rest = news.iter().filter(|r| place.is_none_or(|(_, p)| r.1 != Unlock::Place(p))).map(|r| unlock_name(r.1)).collect();
    (title, rest, place)
}

/// The level-up card (#856) in Bumbleina's cloud `r` (Speech, #827): what woke. Returns its button's label and event
/// ("yay!" and none when no place woke); the caller draws the button and marks the news told. A woken place's light
/// drawing (the House/Map art) sits at the end of the title row.
pub fn level_up(news: &[Row], k: &Mock, r: Rect, toward: Vec2) -> (String, Option<Event>) {
    let m = k.m;
    let (title, rest, place) = level_up_words(news);
    let mut lines = vec![title];
    if !rest.is_empty() {
        lines.extend(wrap(Style::Body.px(14.0 * m), &format!("& {}", rest.join(", ")), r.w - 40.0 * m).into_iter().take(2));
    }
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    let r = Rect::new(r.x, r.y, r.w, (40.0 + 19.0 * lines.len() as f32) * m);
    super::cloud(k, r, &words, r.y + 8.0 * m, toward);
    if let Some((_, p)) = place {
        let col = crate::ui::theme::mix(super::house_map::colour(p), PLUM, 0.45);
        for st in super::house_map::strokes(p, vec2(r.x + r.w - 30.0 * m, r.y + 16.0 * m), 0.3 * m) {
            crate::ui::light::ink(&st, col, m);
        }
    }
    (place.map_or("yay!".to_string(), |(_, p)| format!("open the {p}")), place.map(|(p, _)| p.event()))
}

/// The thin line to the next unlock (#856): "the barn in 50 more minutes", at one XP a focused minute.
pub fn next_line(save: &Save) -> Option<String> {
    let (lv, n) = xp::next_unlock(save.progress.level())?;
    let min = xp::xp_for(lv).saturating_sub(save.progress.xp).div_ceil(xp::XP_PER_MINUTE);
    Some(format!("{} in {min} more minute{}", unlock_name(n), if min == 1 { "" } else { "s" }))
}

/// What a session made ready, as Bumbleina tells it: one part per place (barn, kitchen, caves), the first new thing there.
pub fn news(before: &Save, after: &Save) -> Vec<(Place, String)> {
    let more = |n: usize| if n > 1 { " & more" } else { "" };
    let mut out = vec![];
    let laid: Vec<(Animal, u32)> = Animal::ALL.into_iter().map(|a| (a, after.barn.stall(a).basket.saturating_sub(before.barn.stall(a).basket))).filter(|&(_, n)| n > 0).collect();
    if let Some(&(a, n)) = laid.first() {
        let did = match a {
            Animal::Hen => format!("laid {n} egg{}", if n > 1 { "s" } else { "" }),
            Animal::Cow => "gave milk".into(),
            Animal::Bees => "made honey".into(),
            Animal::Sheep => "grew wool".into(),
        };
        out.push((Place::Barn, format!("{} {did}{}", super::barn::NAMES[a as usize], more(laid.len()))));
    }
    let cooked: Vec<kitchen::Dish> = (0..kitchen::MAX_BURNERS).filter(|&i| after.kitchen.ready(i) && !before.kitchen.ready(i)).filter_map(|i| after.kitchen.burners[i].dish).collect();
    if let Some(d) = cooked.first() {
        let are = if d.name().ends_with('s') { "are" } else { "is" };
        out.push((Place::Kitchen, format!("the {} {are} ready{}", d.name(), more(cooked.len()))));
    }
    let grew: Vec<Bud> = (0..caves::NOOKS).filter(|&i| after.caves.ready(i) && !before.caves.ready(i)).filter_map(|i| after.caves.nooks[i].bud).collect();
    if let Some(b) = grew.first() {
        let (name, did) = match *b {
            Bud::Crystal(c) => (crate::plants::CRYSTALS[c as usize], "grew"),
            Bud::Plant(p) => (p.name(), "popped up"),
        };
        let a = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
        out.push((Place::Caves, format!("{a} {name} {did}{}", more(grew.len()))));
    }
    out
}

/// Local UTC offset in seconds, for the 6am day start.
pub fn local_offset(now: u64) -> i32 {
    #[cfg(unix)]
    {
        // SAFETY: localtime_r only writes into the zeroed tm we hand it.
        let (t, mut tm) = (now as libc::time_t, unsafe { std::mem::zeroed::<libc::tm>() });
        if !unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return tm.tm_gmtoff as i32;
        }
    }
    0
}

/// Pays the session's one-time bonuses, blooms the buds and grants its XP once it's past its focus; true when the save changed.
pub fn settle(save: &mut Save, now: u64) -> bool {
    // clone only on the frame it settles: the same test `Rewards::settle` makes
    let due = save.focus.as_ref().is_some_and(|s| s.bonus.is_none() && (s.ended.is_some() || s.active_secs(now) >= s.focus_secs));
    let before = due.then(|| save.clone());
    let changed = save.settle(now, local_offset(now));
    if let Some(b) = before.filter(|_| changed) {
        NEWS.set(news(&b, save));
    }
    let idle = std::mem::take(&mut save.barn.idle_min);
    if idle > 0 {
        crate::log::log("barn_idle_minutes", &format!("min={idle}"));
    }
    changed
}

/// The news parts (their widths `w`, `dot` between them) laid in rows: whole parts fill a row of `avail`, then a second,
/// never a third (it would land on the garland, #746); with the scale that fits the widest row into `avail`.
fn news_rows(w: &[f32], dot: f32, avail: f32) -> (Vec<Vec<usize>>, f32) {
    let width = |r: &[usize]| r.iter().map(|&i| w[i]).sum::<f32>() + dot * r.len().saturating_sub(1) as f32;
    let mut rows: Vec<Vec<usize>> = vec![vec![]];
    for (i, &wi) in w.iter().enumerate() {
        let row = rows.last().unwrap();
        if !row.is_empty() && rows.len() < 2 && width(row) + dot + wi > avail {
            rows.push(vec![]);
        }
        rows.last_mut().unwrap().push(i);
    }
    let widest = rows.iter().map(|r| width(r)).fold(0.0, f32::max);
    (rows, (avail / widest).min(1.0))
}

/// The news's pen size: Speech's smallest step (15), so it never shrinks (a pen below the ladder snaps back up);
/// news that does not fit two rows loses parts instead.
const NEWS_PX: f32 = 15.0;
const NEWS_MIN_PX: f32 = 15.0;

/// The rect in `rs` nearest `p` (0 inside it), ties going to the nearer centre.
fn nearest(rs: impl Iterator<Item = Rect>, p: Vec2) -> Option<usize> {
    let off = |r: Rect| vec2((r.x - p.x).max(p.x - r.right()).max(0.0), (r.y - p.y).max(p.y - r.bottom()).max(0.0)).length();
    rs.map(|r| (off(r), r.center().distance(p))).enumerate().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|(i, _)| i)
}

/// The news parts that fit two rows at `NEWS_MIN_PX` or more (`w` measures a part at `NEWS_PX`): all of them, else
/// without "& more", else dropping the last part until they fit (Main's glow still shows that place).
/// The kept parts, their rows, and the scale from `NEWS_PX`.
fn news_fit(parts: &[&str], w: impl Fn(&str) -> f32, dot: f32, avail: f32) -> (Vec<String>, Vec<Vec<usize>>, f32) {
    let mut keep: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
    for tries in 0.. {
        let (rows, fit) = news_rows(&keep.iter().map(|s| w(s)).collect::<Vec<_>>(), dot, avail);
        if fit * NEWS_PX >= NEWS_MIN_PX || keep.len() <= 1 {
            return (keep, rows, fit);
        }
        if tries == 0 {
            keep = keep.iter().map(|s| s.trim_end_matches(" & more").to_string()).collect();
        } else {
            keep.pop();
        }
    }
    unreachable!()
}

/// The buds card's button: See when something bloomed, else Garden, never a road to an empty Bloom (#257).
fn buds_button(new: usize) -> (&'static str, Event) {
    if new > 0 { ("see", Event::OpenBloom) } else { ("garden", Event::Garden) }
}

/// The break begins (#301), once the cast has landed: the spell small with its moves, Bumbleina sending her off the
/// phone, her body charms (one suggested, a new one each break), "lay me face-down" and the break's moons. No Play,
/// Garden or Focus again here: the break is off the phone.
fn cue(save: &mut Save, store: &crate::store::Store, at: u64, total: u32, jw: &Jewels, bee: &bumbleina::Rig) {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let Some(s) = save.focus.as_ref() else { return };
    let n = (s.focus_secs / 60).max(1) as usize;
    let (brk, left) = (s.break_secs, (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at)));
    spell(jw, k.p(195.0, 128.0), 54.0 * m, n, n, Spell::Lit, t, m);
    text(Style::BigNumber.px(26.0 * m).tint(STAR_GOLD), &format!("+{total} moves"), k.p(195.0, 222.0), 0.5);
    chibi::draw(bee.art, chibi::Act::FocusDone, k.r(7.0, 260.0, 210.0, 210.0));
    let say = k.r(186.0, 256.0, 188.0, 108.0);
    let words = super::body_charms::said();
    let mut words: Vec<&str> = words.as_ref().map_or(vec!["come back to", "your body!"], |w| w.iter().map(String::as_str).collect());
    words.push("what sounds good?");
    cloud(&k, say, &words, say.y + 19.0 * m, her_face().unwrap_or(k.p(150.0, 300.0)));
    let off = local_offset(at);
    let charms = save.body_charms.garland.clone();
    let suggest = save.rewards.sessions as usize % charms.len().max(1); // a new one each break
    let done = |i: usize| save.body_charms.count(&charms[i].name, at, off);
    let look = |i: usize| if done(i) > 0 { Lit::Done } else if i == suggest { Lit::Suggested } else { Lit::Idle };
    if let Some((i, c)) = super::body_charms::row(jw, &k, 486.0, &charms, &look, &|i| charms[i].name.clone(), &done) {
        super::body_charms::log(save, store, &charms[i], c, at);
    }
    super::body_charms::rises(jw, m);
    icon::lay_down(k.p(195.0, 672.0), m, t);
    text(Style::Label.px(14.0 * m).tint(SILVER), "lay me face-down", k.p(195.0, 736.0), 0.5);
    waning_moons(k.p(195.0, 770.0), (brk / 60).clamp(1, 10) as usize, left, 26.0 * m, m);
    text(Style::Small.px(11.0 * m).tint(LABEL), &format!("your break · {} min", (brk / 60).max(1)), k.p(195.0, 800.0), 0.5);
}

pub fn draw(save: &mut Save, store: &crate::store::Store, at: u64, me: &coven_meta::copy::Bumbleina, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    // after the cast (#301): the break begins with the cue, and once it has run out, the welcome back
    let s = save.focus.as_ref().filter(|s| s.bonus.as_ref().is_some_and(|b| !b.roll_due)); // cast, or no seal to cast
    let b = s.and_then(|s| s.bonus.clone()).unwrap_or_default();
    if let Some(s) = s.filter(|_| b.roll.is_none() || super::last_cast::landed(get_time() as f32) >= 1.0) {
        if s.phase(at) == Phase::OnBreak {
            let total = s.paid_min + b.first_ever + b.first_day + b.comeback + b.roll.unwrap_or(0);
            cue(save, store, at, total, jw, bee);
            return None;
        }
        if s.break_over(at) && !s.welcomed {
            return Some(Event::Back); // FocusDone holds a due card; Back lands on it (screen::card)
        }
    }
    let told: Vec<(Place, String)> = NEWS.with_borrow(|n| n.iter().filter(|(p, _)| p.ready(save)).cloned().collect());
    let (leveled, next) = (save.news(), next_line(save));
    let Save { bank, focus, rewards, garden, .. } = save;
    let session = focus.as_ref();
    let b = session.and_then(|s| s.bonus.clone()).unwrap_or_default();
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let (mut ev, mut told_now) = (None, false);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    header(jw, &k, "all done!", false, None);

    // the break, as a row of moons that wane one a minute
    if let Some(s) = session.filter(|s| s.phase(at) == Phase::OnBreak) {
        let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at));
        waning_moons(k.p(195.0, 82.0), (s.break_secs / 60).clamp(1, 10) as usize, left, 22.0 * m, m);
        text(Style::Label.px(13.0 * m).tint(LABEL), &format!("break · {}:{:02}", left / 60, left % 60), vec2(cx, y(108.0)), 0.5);
    }

    // the hero: the spell she just cast, its gathered magic waiting in the centre for the last cast (none after an early finish or a mostly-wandered session, #128)
    let n = session.map_or(25, |s| (s.focus_secs / 60).max(1)) as usize;
    let mins = session.map_or(0, |s| s.paid_min);
    let pinned = std::env::var("SIGILS_SEALT").is_ok();
    let waiting = (b.roll_due && b.roll.is_none()) || pinned; // the seal not cast yet: dim runes, an empty orb
    spell(jw, k.p(195.0, 232.0), 92.0 * m, n, (mins as usize).min(n), if waiting { Spell::Unlit(None) } else { Spell::Lit }, now, m);
    let mut land = 1.0;
    if b.roll_due || b.roll.is_some() || pinned {
        let tap = super::last_cast::hero(jw, k.p(195.0, 232.0), 92.0 * m, k.p(195.0, 400.0), b.roll, now, m);
        if tap && b.roll.is_none() {
            if let Some(s) = focus.as_mut() {
                rewards.reveal(s, bank, &mut garden.mana); // rolls once and credits; the cast carries the amount down
            }
        }
        land = super::last_cast::landed(now);
    }

    // one number, then one quiet line that says where it came from; the roll joins them as the cast lands
    let roll = b.roll.unwrap_or(if pinned { 12 } else { 0 });
    let landing = (land * std::f32::consts::PI).sin();
    let total = mins + b.first_ever + b.first_day + b.comeback + (roll as f32 * land).round() as u32;
    if landing > 0.01 {
        jw.glow(vec2(cx, y(400.0)), 90.0 * m, fade(GLOW_SUN, 0.4 * landing));
    }
    let big = if mins > 0 { format!("+{total} moves · +{} XP", mins * xp::XP_PER_MINUTE) } else { format!("+{total} moves") }; // ~290px at the landing peak: fits
    text(Style::BigNumber.px(30.0 * m * (1.0 + 0.12 * landing)).tint(CREAM), &big, vec2(cx, y(410.0)), 0.5);
    let mut parts = vec![]; // bonuses only; the focused minutes are the bottom strip's (#845)
    if let Some(w) = focus.as_ref().map(|s| s.wandered_min).filter(|&w| w > 0) {
        parts.push(format!("{w} wandered"));
    }
    for (label, n) in [("first ever", b.first_ever), ("first today", b.first_day), ("welcome back", b.comeback), ("cast", if land > 0.0 { roll } else { 0 })] {
        if n > 0 {
            parts.push(format!("+{n} {label}"));
        }
    }
    let sigils = if pinned { coven_meta::bonus::sigil_mana(30) } else { b.sigils }; // pinned: a shot's stand-in, like the roll
    if land > 0.0 && sigils.iter().any(|&n| n > 0) {
        let lit = sigils.iter().filter(|&&n| n > 0).count();
        parts.push(format!("+{} {} each in {lit} colour{}", coven_meta::bonus::SIGIL_MANA, coven_meta::garden::MANA, if lit == 1 { "" } else { "s" }));
    }
    if !parts.is_empty() {
        let line = 13.0 * m * 1.2;
        text_box(Style::Label, &parts.join(" · "), Rect::new(cx - 179.0 * m, y(421.0), 358.0 * m, line), 0.5); // one line; shrinks, then wraps, rather than overflow
    }
    text(Style::Body.px(15.0 * m).tint(SILVER), &format!("bank {}", bank.moves), vec2(cx, y(450.0)), 0.5);
    if let Some(next) = &next {
        text(Style::Small.px(11.0 * m).tint(LABEL), next, vec2(cx, y(468.0)), 0.5);
    }

    // Bumbleina cheering; her cloud carries the buds' news, and opens Bloom when there is some
    chibi::draw(bee.art, chibi::Act::FocusDone, k.r(0.0, 480.0, 150.0, 167.0));
    super::poke::at(me, k.r(0.0, 480.0, 150.0, 167.0));
    let new = garden.blooms.iter().filter(|b| !b.seen).count();
    let say: [&str; 2] = match new {
        0 => ["break time!", "play with me?"],
        1 => ["a bud bloomed!", "come and see?"],
        _ => ["buds bloomed!", "come and see?"],
    };
    let cloud_r = k.r(166.0, 488.0, 190.0, 80.0);
    let face = super::her_face().unwrap_or(k.p(74.0, 520.0));
    // a level-up (#856) takes her cloud and the news row: what woke and a button in (one tap rect for both)
    let (tap_r, go) = if !leveled.is_empty() {
        let (label, go) = level_up(leveled, &k, k.r(158.0, 478.0, 216.0, 0.0), face);
        let btn = k.r(186.0, 568.0, 170.0, 28.0);
        Pill::primary(btn, &label).scale(0.7).paint();
        (Some(btn), go)
    } else {
        super::cloud(&k, cloud_r, &say, cloud_r.y + 22.0 * m, face);
        ((new > 0).then_some(cloud_r), Some(buds_button(new).1))
    };
    if tap_r.filter(|&r| tapped(r)).is_some() {
        (ev, told_now) = (go, !leveled.is_empty());
    }
    // under it, her news from the other places: each part opens its place, and drops off once collected
    if !told.is_empty() && leveled.is_empty() {
        let pen = Style::Speech.px(NEWS_PX * m);
        let parts: Vec<&str> = told.iter().map(|(_, t)| t.as_str()).collect();
        let (said, rows, _) = news_fit(&parts, |t| measure(pen, t), measure(pen, " · "), 236.0 * m);
        let dot = measure(pen, " · ");
        let widths: Vec<f32> = said.iter().map(|t| measure(pen, t)).collect();
        let mut hits = vec![];
        for (j, row) in rows.iter().enumerate() {
            let ly = y(578.0 + 14.0 * j as f32);
            let mut x = k.p(261.0, 0.0).x - (row.iter().map(|&i| widths[i]).sum::<f32>() + dot * (row.len() - 1) as f32) / 2.0;
            for (n, &i) in row.iter().enumerate() {
                let ((p, _), t, w) = (&told[i], &said[i], widths[i]);
                if n > 0 {
                    text(pen.tint(LABEL), " · ", vec2(x, ly), 0.0);
                    x += dot;
                }
                text(pen, t, vec2(x, ly), 0.0);
                hits.push((Rect::new(x - 4.0 * m, ly - 14.0 * m, w + 8.0 * m, 18.0 * m), p.event()));
                x += w;
            }
        }
        // the 44 px minimum makes neighbouring rows' rects overlap, so a tap goes only to the nearest part
        if let Some(i) = nearest(hits.iter().map(|h| h.0), pointer()) {
            if tapped(hits[i].0) {
                ev = Some(hits[i].1);
            }
        }
    }

    // Garden and Focus again hang as charms; Play is a plate
    let gp = garland(k.p(156.0, 600.0), k.p(374.0, 600.0), 12.0 * m, 10, 5, m);
    let found = super::attune_takes::find(jw, gp(0.8), m, get_time() as f32); // #449 prototype
    let (u0, u1) = if found { (0.1, 0.45) } else { (0.3, 0.72) };
    if Charm::new(CharmKind::Leaf, gp(u0), 26.0 * m, "garden").draw(jw).tapped {
        ev = Some(Event::Garden);
    }
    if Charm::new(CharmKind::Wand, gp(u1), 26.0 * m, "focus again").phase(1.7).draw(jw).tapped {
        ev = Some(Event::OpenFocus);
    }
    if Plate::new(k.r(36.0, 708.0, 318.0, 62.0), "play", Gem::VIOLET).draw(jw).tapped {

        ev = Some(Event::OpenLevel);
    }
    text(Style::Small.px(11.0 * m).tint(fade(LABEL, 0.8)), &super::stop_nudge::figures(&save.today), vec2(cx, y(800.0)), 0.5);
    if let (Some(Event::OpenFocus), Some(s)) = (ev, focus.as_mut()) {
        s.stop(at); // ends the break, which cancels its bell (#106)
    }
    if told_now || (ev.is_some() && !leveled.is_empty()) {
        save.told_news(); // shown, and acted on or left: no longer news
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_news_tap_opens_only_the_nearest_row() {
        let rows = [Rect::new(0.0, 564.0, 80.0, 18.0), Rect::new(0.0, 578.0, 80.0, 18.0)]; // 14 apart, as drawn
        assert_eq!(nearest(rows.into_iter(), vec2(40.0, 570.0)), Some(0));
        assert_eq!(nearest(rows.into_iter(), vec2(40.0, 590.0)), Some(1));
        assert_eq!(nearest(rows.into_iter(), vec2(40.0, 560.0)), Some(0), "above both: the top row");
    }
    use crate::screen::{next, Screen};

    #[test]
    fn a_level_up_names_the_place_first_and_every_other_row() {
        let mut s = Save::new();
        coven_meta::xp::grant_xp(&mut s, 60 + 25); // SIGILS_XP=60 and a 25-minute session: levels 2 and 3 at once
        let (title, rest, place) = level_up_words(s.news());
        assert_eq!((title.as_str(), place), ("the kitchen woke!", Some((Place::Kitchen, "kitchen"))));
        assert_eq!(rest, ["pumpkin seeds", "tomato seeds", "the barn", "the hen"]);
        assert_eq!(next(Screen::FocusDone, Place::Kitchen.event(), false).0, Screen::KitchenPlace);
        assert_eq!(next(Screen::Journal, Place::Kitchen.event(), false).0, Screen::KitchenPlace, "the journal's card opens it too");
        assert_eq!(next_line(&s).as_deref(), Some("violet mana in 65 more minutes"));
        let s = Save { progress: coven_meta::xp::Progress { xp: coven_meta::xp::xp_for(5), ..Default::default() }, told: 4, ..Save::new() };
        assert_eq!(level_up_words(s.news()).0, "level 5!", "no place woke");
    }

    #[test]
    fn no_buds_means_no_road_to_an_empty_bloom() {
        assert_eq!(buds_button(0), ("garden", Event::Garden));
        assert_eq!(next(Screen::FocusDone, Event::Garden, false).0, Screen::GardenPlace);
        assert_eq!(buds_button(2), ("see", Event::OpenBloom));
        assert_eq!(next(Screen::FocusDone, Event::OpenBloom, false).0, Screen::Bloom);
    }

    #[test]
    fn the_news_never_takes_a_third_row() {
        // the widest triple, at about 7.4px a character of 15px Speech
        let w = |t: &str| t.len() as f32 * 7.4;
        let (dot, avail) = (14.0, 236.0);
        let (said, rows, fit) = news_fit(&["the Hums made honey & more", "the dragonfruit bowl is ready", "a chanterelle popped up"], w, dot, avail);
        assert!(rows.len() <= 2, "{rows:?}");
        assert!(fit * NEWS_PX >= NEWS_MIN_PX, "readable: {}px", fit * NEWS_PX);
        assert_eq!(said[0], "the Hums made honey", "\"& more\" goes before a part does");
        assert_eq!(rows.concat(), (0..said.len()).collect::<Vec<_>>(), "the kept parts, in order");
        for r in &rows {
            assert!((r.iter().map(|&i| w(&said[i])).sum::<f32>() + dot * (r.len() - 1) as f32) * fit <= avail + 0.01);
        }
        assert_eq!(news_rows(&[60.0, 60.0], dot, avail), (vec![vec![0, 1]], 1.0), "short news stays one row, full size");
    }

    #[test]
    fn news_tells_what_the_session_made_ready_and_each_part_opens_its_place() {
        use coven_meta::garden::Crystal;
        let mut before = Save::new();
        before.progress.xp = coven_meta::xp::xp_for(29);
        before.barn.stalls[0].lit = 1;
        before.barn.stalls[1] = coven_meta::barn::Stall { lit: 0, done_min: 0, basket: 3 }; // milk already waiting: not news
        before.kitchen.burners[0].dish = Some(kitchen::Dish::Pancakes);
        before.caves.nooks[0].bud = Some(Bud::Crystal(Crystal::Amethyst));
        before.caves.nooks[1].bud = Some(Bud::Crystal(Crystal::Ruby));
        assert!(news(&before, &before).is_empty());
        let mut after = before.clone();
        after.barn.credit(50, 29);
        after.kitchen.credit(50);
        after.caves.credit(50);
        let told = news(&before, &after);
        assert_eq!(told, vec![(Place::Barn, "Pip laid 2 eggs".into()), (Place::Kitchen, "the pancakes are ready".into()), (Place::Caves, "an amethyst grew & more".into())]);
        for (p, _) in &told {
            assert!(p.ready(&after));
            assert_eq!(next(Screen::FocusDone, p.event(), false).0, [Screen::KitchenPlace, Screen::CavesPlace, Screen::BarnPlace][*p as usize]);
        }
        after.barn.collect(Animal::Hen);
        after.barn.collect(Animal::Cow);
        assert!(!Place::Barn.ready(&after), "collected: the news drops it and Main's glow goes out");
    }
}
