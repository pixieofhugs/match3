//! "FocusRun": the spell circle, one star lit per focused minute. Also the session's clock, which runs on every
//! screen (peeking at the garden keeps the session going, though only the circle pays) and Main's way back.
use crate::frame::Kit;
use super::*;
use crate::ui::local::Local;
use std::sync::atomic::{AtomicUsize, Ordering};
use coven_meta::focus::{self, Phase, Session};
use coven_meta::presence::{presence, Presence, Sig};
use coven_meta::{wander, Save};
use ui::control::Lit;

/// Said plainly, never as a failure (PRODUCT §6).
pub fn wandered(n: u32) -> String {
    format!("{n} minute{} wandered", if n == 1 { "" } else { "s" })
}

static SEAL: Local<Option<(u32, [u32; 6], f64)>> = Local::new(None);
const SEAL_SECS: f64 = 5.0;
const SEAL_FADE: f64 = 0.6; // the pill fades out over its last this-many seconds

/// What Begin just paid from the old session's seal; FocusRun's top pill shows it for a few seconds.
/// Its sigil mana flies from the pill into Main's crown (#1505).
pub fn note_seal(charms_ui: &mut super::body_charms::BodyCharmsUi, paid: Option<(u32, [u32; 6])>) {
    LAST_CARE.store(usize::MAX, Ordering::Relaxed); // a new session logs its first care line again
    SEAL.set(paid.map(|(n, mana)| (n, mana, get_time())));
    if let Some((_, mana)) = paid {
        let from = Mock::new().p(280.0, 62.0); // under the pill, not over its words (#1628)
        for (i, (g, n)) in win::mana_stamps(mana).into_iter().enumerate() {
            charms_ui.fly(g as usize, from, format!("+{n}"), 0.6 + 0.15 * i as f64, true); // after the pill's first read
        }
    }
}

/// The top pill's text and alpha: the seal's payout for `SEAL_SECS` after it was noted, fading out at the end. It names
/// the mana colours when two or fewer, else counts them.
fn seal_line(seal: Option<(u32, [u32; 6], f64)>, now: f64) -> Option<(String, f32)> {
    let a = |at: f64| ((SEAL_SECS - (now - at)) / SEAL_FADE).min(1.0) as f32;
    seal.filter(|&(.., at)| now - at < SEAL_SECS).map(|(n, mana, at)| {
        let stamps = win::mana_stamps(mana);
        let names: Vec<String> = stamps.iter().map(|&(g, k)| format!("+{k} {}", colour_name(g))).collect();
        let mana = match stamps.len() {
            0 => String::new(),
            1 | 2 => format!(" · {}", names.join(" ")),
            k => format!(" · +{MANA} in {k} colours"),
        };
        (format!("+{n} moves{mana} from your last cast"), a(at))
    })
}

/// The session clock and pay loop. `now` is whole real seconds, and is all that's stored. Desktop's F key runs the
/// session's active time 60× faster from the moment it's pressed (press again for 1×), by moving its start back (#70).
#[derive(Clone)]
pub struct Clock {
    pub now: u64,
    real0: f64,
    scale: f64,
    /// Fast-forwarded seconds not yet moved into the session's start.
    skip: f64,
    /// `now` at the previous tick, to spot a long background gap.
    last: u64,
    /// The previous frame's wall time, for the return check after a long background gap (#488).
    pub prev: u64,
    saved: Option<Session>,
    /// The bells as armed.
    bells: (Option<u64>, Option<u64>),
    phase: Option<Phase>,
    /// Set when the focus runs out by itself, wherever the player is; main.rs routes it to FocusDone (or BreakOver) and clears it there (#70).
    pub ran_out: bool,
    /// Set when the break runs out by itself in front of her (#903); main.rs rings the bell and clears it.
    pub break_out: bool,
    /// Whether the app is in front, from macroquad's minimize and restore events (Android's pause and resume).
    front: Front,
    sub: usize,
    /// The phone lies face down (#301): main.rs sets it from the accelerometer while a break runs; the break counts then.
    pub down: bool,
    /// The phone woke mid-break after the cast (#301): the nightlight shows instead of any screen until the break is done.
    pub woke: bool,
    /// The screen is interactive this frame and last frame: read once per frame, since it is a JNI call.
    pub awake: bool,
    was_awake: bool,
}

#[derive(Clone)]
struct Front(bool);

impl miniquad::EventHandler for Front {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.0 = false;
    }
    fn window_restored_event(&mut self) {
        self.0 = true;
    }
}

impl Clock {
    pub fn new() -> Clock {
        let r = miniquad::date::now();
        let sub = utils::register_input_subscriber();
        Clock { now: r as u64, real0: r, scale: 1.0, skip: 0.0, last: r as u64, prev: r as u64, saved: None, bells: (None, None), phase: None, ran_out: false, break_out: false, front: Front(true), sub, down: false, woke: false, awake: true, was_awake: true }
    }

    /// A relaunch: the dead process's gap since `t` (the save's last wall time seen) is a background gap, so the next tick judges it (#1022).
    pub fn resume_from(&mut self, t: u64) {
        self.last = t.min(self.now);
    }

    /// Re-anchors the wall-time fields to the real clock (the ghost restores a snapshot's past, which would read as a long background gap).
    pub fn rebase(&mut self) {
        let r = miniquad::date::now();
        (self.real0, self.now, self.last) = (r, r as u64, r as u64);
    }

    /// The game is in front, from macroquad's minimize and restore events.
    pub fn front(&self) -> bool {
        self.front.0
    }

    /// Once a frame, and once at launch: reads the dev key and pays what the clock says. `circle` is FocusRun on
    /// screen: while the game is in front only it pays (#105). True when the session changed, so the save needs writing.
    pub fn tick(&mut self, save: &mut Save, desktop: bool, circle: bool) -> bool {
        let real = miniquad::date::now();
        (self.was_awake, self.awake) = (self.awake, crate::platform::screen_interactive());
        if desktop && is_key_pressed(KeyCode::F) {
            self.scale = if self.scale == 1.0 { 60.0 } else { 1.0 };
        }
        let (dt, last) = (real - self.real0, self.last);
        (self.real0, self.now, self.last) = (real, real as u64, real as u64);
        self.prev = last;
        utils::repeat_all_miniquad_input(&mut self.front, self.sub);
        let ward = coven_meta::wake::woken(save, coven_meta::wake::Wake::Ward); // before it wakes nothing is guarded (#1134)
        if let Some(s) = save.focus.as_mut() {
            if self.now < last {
                s.shift_back(last - self.now); // the clock was set back: keep the minutes already earned (#496)
            }
            if self.scale > 1.0 && !s.is_paused() && s.ended.is_none() {
                self.skip += dt * (self.scale - 1.0);
                let whole = self.skip as u64;
                (s.start, self.skip) = (s.start.saturating_sub(whole), self.skip - whole as f64);
            }
            if focus::backgrounded(last, self.now) {
                s.close_away(last); // no frame ran while backgrounded, so close the span where the last one did (#105)
                // the gap is filled from the OS screen log before any frame logic: screen on in another app isn't rest (#301, #1645)
                let (a, b) = focus::screen_window(last, self.now);
                let log = crate::platform::screen_log(a, b);
                let unknown = |s: &focus::Session| s.spans.iter().filter(|x| x.2 == Presence::Unknown).count();
                let before = unknown(s);
                s.fill_gap(last, self.now, log.as_deref(), self.was_awake);
                if unknown(s) > before {
                    crate::log::log("presence", &Presence::Unknown.line()); // generous, and always said
                }
            }
            s.look(self.now, looking(self.front.0, circle, self.down));
            // the break counts only off the phone; picking it back up after the cast wakes the nightlight (#301)
            let opened = s.note(self.now, presence(Sig { screen: Some(self.awake), game_front: self.front.0, face_down: self.down }));
            let cast = s.bonus.as_ref().is_some_and(|b| !b.roll_due);
            self.woke = s.phase(self.now) == Phase::OnBreak && (self.woke || opened && cast);
            // the usage log only when a finished minute needs judging: once a minute, and on coming back
            let (from, to) = (s.start * 1000, self.now * 1000);
            let blocked = match s.unjudged(self.now) {
                0 => vec![],
                _ => {
                    wander::blocked(&crate::platform::foreground_log(from, to), guard(ward, s.deep, &save.apps, &save.allow), from, to)
                }
            };
            let due = s.recalc(self.now, &mut save.bank, &blocked);
            save.today.focused(self.now, super::focus_done::local_offset(self.now), due);
            let phase = s.phase(self.now);
            self.ran_out |= focus::ran_out(self.phase, phase, s.ended.is_some());
            self.break_out |= self.phase == Some(Phase::OnBreak) && phase == Phase::Done && s.ended.is_none() && !focus::backgrounded(last, self.now);
            self.phase = Some(phase);
        }
        // the phone's bells at the focus's end and the break's end (#106)
        let bells = save.focus.as_ref().map_or((None, None), |s| s.bells(self.now));
        // awake on the break the end moves every second, and a lock stops the frames: re-arm on every move so a stale bell is at most a second early
        for (brk, was, is) in [(false, &mut self.bells.0, bells.0), (true, &mut self.bells.1, bells.1)] {
            if *was != is {
                is.map_or_else(|| crate::platform::cancel_bell(brk), |at| crate::platform::schedule_bell(at, brk));
                *was = is;
            }
        }
        let dirty = save.focus != self.saved;
        if dirty {
            self.saved = save.focus.clone();
        }
        dirty
    }

    pub fn play_locked(&self, save: &Save) -> bool {
        save.focus.as_ref().is_some_and(|s| s.play_locked(self.now))
    }
}

/// Which apps cost a minute: none before the Ward wakes (#1134), else the deep allow list or the gentle block list.
fn guard<'a>(ward: bool, deep: bool, apps: &'a [wander::App], allow: &'a [wander::App]) -> wander::Mode<'a> {
    if !ward { wander::Mode::Block(&[]) } else if deep { wander::Mode::Allow(allow) } else { wander::Mode::Block(apps) }
}

/// Bumbleina's real-life nudges, kind and never naggy; the cloud alternates them with the spell lines.
const CARE: [&str; 9] = [
    "sip some water with me?",
    "roll your shoulders, i'll do it too~",
    "how are your eyes? look at something far away",
    "stand up and stretch? i'll guard the spell",
    "is your tummy rumbly? snack time maybe",
    "say hi to someone you love?",
    "unclench your jaw~ there we go",
    "deep breath in... and out",
    "check on the kitchen? i'll keep the circle warm",
];
/// The body charm each `CARE` line asks for ("" for none), by its name.
const CARE_CHARM: [&str; 9] = ["water", "stretch", "", "stretch", "kitchen", "say hi", "breathe", "breathe", "kitchen"];
const LINE_SECS: u64 = 90;
/// The widest a line runs inside the FocusRun cloud, and the most rows it holds before it crowds the garland.
const CLOUD_TEXT_W: f32 = 162.0; // 0.78 of the cloud rect (208): the puff body inside its rim (#850)
const CLOUD_ROWS: usize = 3;
/// ✨ not ☀️: the fonts have no sun, and ✨ is drawn as a symbol.
const SKY_ASK: &str = "can i peek at the weather where you are? then i'll tell you when it's sunny ✨";

/// What she says as the spell builds, one per fifth of the session.
fn spell_lines() -> [String; 5] {
    ["here we go, the circle's waking!", "ooh, a spark! keep going", "the circle is humming!", &format!("i can feel the {MANA} rising!"), "so close, nearly a spell!"]
        .map(String::from)
}
static LAST_CARE: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The cloud's line for the session clock: spell and care alternate every 90 s. Also gives the care line's id.
/// `start` is the session's start time: it shifts which care line comes first, so every line shows across sessions.
fn pick_line(active_secs: u64, start: u64, spell: &str) -> (&str, Option<usize>) {
    let slot = active_secs / LINE_SECS;
    if slot.is_multiple_of(2) {
        return (spell, None);
    }
    let id = (slot / 2 + start / (2 * LINE_SECS)) as usize % CARE.len();
    (CARE[id], Some(id))
}

/// `name` cut with a "..." until it measures within `w`, so a wide name never runs over the orb's rim.
fn cut_to(name: &str, width: impl Fn(&str) -> f32, w: f32) -> String {
    if width(name) <= w {
        return name.to_string();
    }
    let chars: Vec<char> = name.chars().collect();
    let cut = |n: usize| format!("{}...", chars[..n].iter().collect::<String>().trim_end());
    (0..chars.len()).rev().map(cut).find(|c| width(c) <= w).unwrap_or_else(|| "...".into())
}

/// The session's task under the orb's minutes: its icon and name (cut short if she typed a long one).
fn task_in_orb(t: &coven_meta::shelf::Item, c: Vec2, rad: f32) {
    let pen = Style::Body.px(0.09 * rad).tint(WHITE).drop(Drop::Mana(1.5));
    let (ic, gap) = (TASK_IC * rad, TASK_GAP * rad);
    let name = cut_to(&t.name, |s| measure(pen, s), task_room(rad));
    let w = ic + gap + measure(pen, &name);
    let y = c.y + TASK_Y * rad;
    icon::body(t.glyph, &name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), vec2(c.x - w / 2.0 + ic / 2.0, y), ic, WHITE, true);
    text(pen, &name, vec2(c.x - w / 2.0 + ic + gap, y + 0.03 * rad), 0.0);
}

/// The task row's centre below the orb's centre, in circle radii (clock 0.02, "+N moves" 0.19, task here).
const TASK_Y: f32 = 0.31;
/// The task row's icon size and the gap after it, in circle radii.
const TASK_IC: f32 = 0.11;
const TASK_GAP: f32 = 0.04;
/// Where the row's bottom edge sits below the orb's centre, in circle radii.
const TASK_BOTTOM: f32 = TASK_Y + 0.055;

/// Room for the name: the orb's chord at the row's bottom edge, less the icon, gap and a margin.
fn task_room(rad: f32) -> f32 {
    let orb_r = parts::SPELL_ORB / 150.0 * rad;
    2.0 * (orb_r.powi(2) - (TASK_BOTTOM * rad).powi(2)).sqrt() - (TASK_IC + TASK_GAP + 0.04) * rad
}

fn clock_text(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// What a running spell shows off the circle (#1459, #1477): Main's resting Play and every other screen's pill read it.
pub struct Status {
    pub say: String,
    /// The minutes are not growing: she is off the circle with the phone face up (or paused), so the moon dims.
    pub waiting: bool,
    pub n: usize,
    pub lit: usize,
}

/// `None` unless a spell is running (play locked).
pub fn status(save: &Save, now: u64) -> Option<Status> {
    let s = save.focus.as_ref().filter(|s| s.play_locked(now))?;
    let (say, waiting) = if s.is_paused() {
        ("focus paused · back".to_string(), true)
    } else if s.away_since.is_some() {
        ("focus waiting · back".to_string(), true)
    } else {
        (format!("focusing · {}", clock_text(s.focus_secs.saturating_sub(s.active_secs(now)))), false)
    };
    Some(Status { say, waiting, n: s.stars(), lit: s.lit_stars(now) })
}

/// The status line centred on `at`, shifted left if it would end past `max_right`: a moon (dim while waiting), the words,
/// a chevron. Returns its tap box.
pub fn status_line(st: &Status, at: Vec2, px: f32, m: f32, max_right: f32) -> Rect {
    let pen = Style::Label.px(px);
    let (ic, gap) = (px * 0.95, 6.0 * m);
    let w = ic + gap + measure(pen, &st.say) + gap + ic;
    let x = (at.x - w / 2.0).min(max_right - w);
    let (moon, ink) = if st.waiting { (MOON_GLOW.with_alpha(0.35), SILVER.with_alpha(0.7)) } else { (MOON_GLOW, SILVER) };
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), vec2(x + ic / 2.0, at.y), ic, moon);
    text(pen.tint(ink), &st.say, vec2(x + ic + gap, at.y + 4.5 * m), 0.0);
    icon::draw(Icon::Chevron, vec2(x + w - ic / 2.0, at.y), ic, ink);
    grow(Rect::new(x, at.y - 16.0 * m, w, 32.0 * m), 8.0 * m)
}

/// Every screen but Main and the focus pages: while a spell runs, a pill at the top says what it is doing, and a tap goes back to it.
pub fn pill(save: &Save, mode: Screen, now: u64) -> Option<Event> {
    // an allowlist (screen.rs's EndEarly arm, less Main and FocusRun): a paused spell stays Focusing, so Reunion and the rest are reachable mid-spell
    if !matches!(mode, Screen::Settings | Screen::BodyCharms | Screen::Apps { .. } | Screen::Isle | Screen::GardenPlace | Screen::BarnPlace | Screen::CavesPlace | Screen::KitchenPlace | Screen::Wardrobe | Screen::Records | Screen::Research | Screen::MothCart | Screen::Feed | Screen::Herbarium | Screen::Journal | Screen::Charms) {
        return None;
    }
    let st = status(save, now)?;
    let k = Mock::new();
    let r = k.r(105.0, 1.0, 180.0, 22.0);
    sv(r, 11.0 * k.m, k.m);
    ui::control::tap(status_line(&st, r.center(), 11.0 * k.m, k.m, f32::INFINITY), None).tapped.then_some(Event::ResumeFocus)
}

/// First wander ever (#1477): after this many seconds away she says, once, how the spell grows.
pub const WANDER_SECS: u64 = 20;
const WANDER_ID: &str = "focus:wander";
pub const WANDER_LINE: &str = "the spell only grows while you're with it (or the phone's face-down) ✨";

/// True the first time she has been away `WANDER_SECS`; marks it told, so never again.
pub fn first_wander(save: &mut Save, now: u64) -> bool {
    let away = save.focus.as_ref().and_then(|s| s.away_since).is_some_and(|a| now.saturating_sub(a) >= WANDER_SECS);
    let told = save.hints.iter().any(|h| h == WANDER_ID);
    if away && !told {
        coven_meta::tutorial::seen(save, WANDER_ID);
    }
    away && !told
}

pub fn draw(kit: &Kit, charms_ui: &mut super::body_charms::BodyCharmsUi, save: &mut Save, now: u64, bell_on: bool, me: &coven_meta::copy::Bumbleina) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    let Some(s) = save.focus.as_ref() else { return Some(Event::Back) };
    if s.phase(now) != Phase::Focusing {
        return Some(Event::EndEarly); // the focus ran out: on to the totals and the break
    }
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let (n, lit) = (s.stars(), s.lit_stars(now));
    let f = lit as f32 / n as f32;

    jw.glow(k.p(195.0, 300.0), 280.0 * m, GLOW_DAWN.with_alpha(0.05 + 0.3 * f));
    let spots = [[40., 150.], [330., 200.], [60., 440.], [320., 470.], [24., 300.], [350., 330.], [90., 96.], [290., 104.], [180., 560.], [30., 520.]];
    for (i, [x, y]) in spots.iter().take((f * spots.len() as f32).round() as usize).enumerate() {
        twinkle(jw, k.p(*x, *y), (12.0 + (i % 3) as f32 * 5.0) * m, t, i as f32 * 0.37);
    }
    // the header's back is the peek at the garden: the session keeps running (#594)
    let mut ev = header(jw, &k, "", true, None).then_some(Event::Back);
    if let Some((line, a)) = seal_line(SEAL.get(), get_time()) {
        notice(k.r(184.0, 21.0, 194.0, 32.0), &line, a);
    }
    text(Style::Small.px(11.0 * m).tint(LABEL), "t h e   m a g i c   i s", vec2(k.p(195.0, 0.0).x, k.p(0.0, 77.0).y), 0.5);
    let stage = ["a tiny spark", "glimmering", "glowing", "shining bright", "radiant!"][((f * 5.0) as usize).min(4)];
    jw.glow(k.p(195.0, 96.0), 70.0 * m, GLOW_SUN.with_alpha(0.25 + 0.4 * f));
    text(Style::Heading.px(24.0 * m).tint(SILVER), stage, vec2(k.p(195.0, 0.0).x, k.p(0.0, 105.0).y), 0.5);

    // the circle: rings, one distinct star node per minute, woven as they light; the six gems; the focus-mana orb
    let c = k.p(195.0, 300.0);
    let age = minute_age(lit, get_time()); // seconds since the newest star lit: each minute is a little moment
    let (clock, paid) = (clock_text(s.focus_secs.saturating_sub(s.active_secs(now))), format!("+{} moves", coven_meta::focus::moves_for(s.paid_min, s.rate)));
    let attune = s.attune.map(usize::from);
    spell(jw, c, 150.0 * m, n, lit, Spell::Charging { age, orb: Some((&clock, &paid)), tint: attune }, t, m);
    let goals = parts::spell_goals(save.goal_minutes(), coven_meta::focus::stars_per_min((s.focus_secs / 60) as usize), n);
    parts::spell_goal_marks(jw, c, 150.0 * m, n, lit, age, &goals, t, m);
    if let Some(t) = s.task.and_then(|id| save.shelf.item(id)) {
        task_in_orb(t, c, 150.0 * m);
    }
    if let Some(g) = attune {
        parts::attuned_rune(jw, spell_rune_at(c, 150.0 * m, g), g, m, t);
    }

    // Bumbleina reading her glowing spell book, and what she says in her cloud: a tapped body charm's line, or the spell's and care lines
    let figure = k.r(19.0, 470.0, 130.0, 130.0);
    chibi::draw(bee, chibi::Act::FocusRun, figure);
    super::poke::at_with(me, figure, &coven_meta::copy::FOCUS_POKES);
    let says = spell_lines();
    let spell = &says[((f * 5.0) as usize).min(4)];
    let (paused, cheer) = (s.is_paused(), charms_ui.said());
    let mut asked = None; // the care line showing, if one is
    let say = if paused {
        "resting a moment~".to_string()
    } else if let Some([a, b]) = &cheer {
        format!("{a} {b}")
    } else {
        let task = s.task.and_then(|id| save.shelf.item(id));
        let mine = task.and_then(|t| coven_meta::task_lines::say(t, s.start, s.focus_secs, s.active_secs(now)));
        let (line, care) = match mine {
            Some(l) => (l, None),
            None => pick_line(s.active_secs(now), s.start, spell),
        };
        asked = care;
        if let Some(id) = care.filter(|&i| LAST_CARE.swap(i, Ordering::Relaxed) != i) {
            crate::log::log("care", &format!("line={id}")); // once per showing; analytics can join it to pauses
        }
        line.to_string()
    };
    let pen = Style::Speech.px(14.0 * m);
    let mut lines = match &cheer {
        Some(two) if !paused => two.to_vec(),
        _ => wrap(pen, &say, CLOUD_TEXT_W * m),
    };
    lines.truncate(CLOUD_ROWS); // the test keeps every line inside this
    let r = k.r(160.0, 478.0, 208.0, 70.0_f32.max(25.0 + 19.0 * lines.len() as f32));
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    // the weather nudge's one ask (#1473), where "go outside" hangs: a longer cloud and yes / not now
    let slip = s.spell.is_some() && save.body_charms.journeys.active.is_some(); // the slip takes the cloud's place only when it is drawn
    let ask = !paused && cheer.is_none() && !slip && !bubble_up() && crate::sky::ask_due(save, now, super::focus_done::local_offset(now));
    let mut sky = None;
    if ask {
        let r = k.r(160.0, 436.0, 208.0, 108.0);
        let lines = wrap(pen, SKY_ASK, CLOUD_TEXT_W * m);
        cloud(&k, r, &lines.iter().map(String::as_str).collect::<Vec<_>>(), r.y + 15.0 * m, her_face().unwrap_or(k.p(80.0, 520.0)));
        for (x, label, yes) in [(172.0, "yes", true), (272.0, "not now", false)] {
            let pill = k.r(x, 552.0, 92.0, 36.0);
            if yes { Pill::primary(pill, label) } else { Pill::secondary(pill, label) }.scale(0.8).paint();
            if control::tap(pill, None).tapped {
                sky = Some(yes);
            }
        }
    } else if !bubble_up() && !slip {
        cloud(&k, r, &words, r.y + 15.0 * m, her_face().unwrap_or(k.p(80.0, 520.0)));
    }

    // her body charms on the garland (#301): a tap logs one and pays its +1; the one her care line asks for glows
    let off = super::focus_done::local_offset(now);
    let charms = save.session_charms(now, off);
    let just = cheer.as_ref().map(|c| c[0].clone());
    let look = |i: usize| {
        let c = &charms[i];
        if just.as_ref().is_some_and(|j| *j == super::body_charms::cheer(c, true)[0]) {
            Lit::Done
        } else if !paused && asked.is_some_and(|id| CARE_CHARM[id] == c.name) {
            Lit::Suggested
        } else {
            Lit::Idle
        }
    };
    let count = |i: usize| save.body_charms.count(&charms[i].name, now, off);
    let tapped = super::body_charms::row_at(jw, &k, 616.0, true, &charms, &look, &|i| charms[i].label().to_string(), &count);
    if let Some(yes) = sky {
        crate::sky::answer(save, store, yes);
    }
    spell_slip(jw, &k, save);
    let Some(s) = save.focus.as_mut() else { return ev };
    // pause / resume and end early: round lockets like Main's
    let pause = Locket::new(k.p(118.0, 752.0), 30.0 * m, Gem::SKY).label(if paused { "resume" } else { "pause" });
    let bars = |c: Vec2| {
        if paused {
            icon::draw(Icon::Play, c, 34.0 * m, WHITE);
        } else {
            for dx in [-5.5, 5.5] {
                draw_rectangle(c.x + (dx - 3.0) * m, c.y - 10.0 * m, 6.0 * m, 20.0 * m, WHITE);
            }
        }
    };
    if pause.draw(jw, &bars).tapped {
        if paused {
            s.resume(now);
        } else {
            s.pause(now);
        }
    }
    let end = Locket::new(k.p(272.0, 752.0), 30.0 * m, Gem::VIOLET).label("end early").draw(jw, &|c| icon::draw(Icon::Sparkle, c, 26.0 * m, WHITE)).tapped;
    if end {
        ev = Some(Event::EndEarly);
    }
    if s.wandered_min > 0 {
        // inside the mock, a clear gap under the charm labels and above the pause and end-early lockets, in the pill's moon-dim look
        let at = k.p(195.0, 716.0);
        icon::draw(Icon::Moon(icon::Phase::CRESCENT), vec2(at.x - 70.0 * m, at.y), 12.0 * m, MOON_GLOW.with_alpha(0.35));
        text(Style::Label.px(13.0 * m).tint(SILVER.with_alpha(0.7)), &wandered(s.wandered_min), vec2(at.x - 56.0 * m, at.y + 4.5 * m), 0.0);
    }
    if !bell_on && Link::new("bell is off · turn on", k.p(195.0, 842.0), 13.0 * m, 0.5).draw().tapped {

        crate::platform::open_notification_settings();
    }
    if end {
        if let Some(g) = save.end_early(now) {
            why_not(&format!("+{} {} back ✨", coven_meta::garden::POUR, colour_name(g)));
            charms_ui.fly(g as usize, k.p(272.0, 752.0), format!("+{}", coven_meta::garden::POUR), 0.0, true);
        }
    }
    if let Some((i, c)) = tapped {
        super::body_charms::log(charms_ui, save, store, &charms[i], c, now);
    }
    charms_ui.rises(jw, m);
    ev
}

static LIT: Local<(usize, f64)> = Local::new((usize::MAX, 0.0));

static COMET: Local<(i64, usize)> = Local::new((-1, 0));

/// The star count the comet runs for: frozen at each wrap, so a new star never makes it jump mid-run. A shorter session (fewer stars) takes over at once, so the comet never runs over unlit stars.
pub(super) fn comet_lit(t: f32, lit: usize) -> usize {
    let run = (t / 12.0) as i64;
    let (r, l) = COMET.get();
    if r != run || l < 2 || lit < l {
        COMET.set((run, lit));
    }
    COMET.get().1
}

/// Comet position along the path (in stars) and its brightness at time `t`; it fades at both ends of the run.
pub(super) fn comet(t: f32, lit: usize) -> (f32, f32) {
    let u = (t / 12.0).fract();
    (u * (lit - 1) as f32, jewel::loop_env(u))
}

/// Seconds since `lit` last went up. The first open of the app doesn't count as a new star (nor does a smaller `lit`), so it doesn't replay the moment; re-entering this screen later does not reset it.
fn minute_age(lit: usize, now: f64) -> f32 {
    let (was, _) = LIT.get();
    if lit != was {
        LIT.set((lit, if was == usize::MAX || lit < was { now - 10.0 } else { now }));
    }
    (now - LIT.get().1) as f32
}

/// What `tick` passes `Session::look`: in front, off the circle, and not face down (face down is never looking, #1030).
fn looking(front: bool, circle: bool, down: bool) -> bool {
    front && !circle && !down
}

/// 0→1 with a small overshoot, for the new star's pop.
pub(super) fn back_out(x: f32) -> f32 {
    let x = x - 1.0;
    1.0 + 2.7 * x * x * x + 1.7 * x * x
}

#[cfg(test)]
mod status_tests {
    use super::*;

    fn run(away: bool) -> Save {
        let mut save = Save::fresh();
        let mut s = Session::start(1_000_000, coven_meta::focus::DEFAULT_PRESET);
        s.away_since = away.then_some(1_000_100);
        save.focus = Some(s);
        save
    }

    #[test]
    fn the_pill_says_focusing_with_the_phone_down_and_waiting_once_she_wanders() {
        let _serial = crate::ui::local::serial();
        let (a, b) = (status(&run(false), 1_000_120).unwrap(), status(&run(true), 1_000_120).unwrap());
        assert!(a.say.starts_with("focusing · ") && !a.waiting);
        assert_eq!((b.say.as_str(), b.waiting), ("focus waiting · back", true));
    }

    #[test]
    fn the_pill_stays_off_screens_a_spell_never_runs_over() {
        let _serial = crate::ui::local::serial();
        let save = run(false);
        for s in [Screen::Reunion, Screen::Home, Screen::Create, Screen::Onboard(crate::screen::Beat::Sky)] {
            assert!(pill(&save, s, 1_000_120).is_none());
        }
    }

    #[test]
    fn the_first_wander_line_fires_once_after_twenty_seconds() {
        let _serial = crate::ui::local::serial();
        let mut save = run(true);
        assert!(!first_wander(&mut save, 1_000_110), "not yet");
        assert!(first_wander(&mut save, 1_000_125));
        assert!(!first_wander(&mut save, 1_000_200), "never again");
    }
}

#[cfg(test)]
mod seal_line_tests {
    use super::{seal_line, CARE_CHARM};

    #[test]
    fn every_care_charm_is_a_real_body_charm() {
        let _serial = crate::ui::local::serial();
        let known: Vec<String> = coven_meta::body_charm::defaults().into_iter().chain(coven_meta::body_charm::shelf(&[])).map(|c| c.name).collect();
        assert!(CARE_CHARM.iter().all(|n| n.is_empty() || known.iter().any(|k| k == n)));
    }

    #[test]
    fn seal_shows_for_five_seconds_then_fades() {
        let _serial = crate::ui::local::serial();
        let seal = (40, [2, 2, 0, 0, 0, 0], 10.0);
        assert_eq!(seal_line(Some(seal), 11.0), Some(("+40 moves · +2 rose +2 amber from your last cast".to_string(), 1.0)));
        assert_eq!(seal_line(Some((40, [2; 6], 10.0)), 11.0).unwrap().0, "+40 moves · +mana in 6 colours from your last cast".replace("+mana", &format!("+{}", super::MANA)));
        let (_, a) = seal_line(Some(seal), 14.7).unwrap();
        assert!((a - 0.5).abs() < 1e-3);
        assert_eq!(seal_line(Some(seal), 15.0), None);
        assert_eq!(seal_line(None, 0.0), None);
    }
}

#[cfg(test)]
mod minute_age_tests {
    use super::minute_age;

    #[test]
    fn only_a_new_star_is_a_moment() {
        let _serial = crate::ui::local::serial();
        assert!(minute_age(5, 100.0) >= 10.0); // opening the screen doesn't replay the last star
        assert_eq!(minute_age(6, 200.0), 0.0); // a star lit just now
        assert_eq!(minute_age(6, 201.5), 1.5);
        assert!(minute_age(4, 300.0) >= 10.0); // a new session's fewer stars aren't a moment either
    }
}

#[cfg(test)]
mod comet_tests {
    use super::*;
    #[test]
    fn comet_fades_across_the_wrap() {
        let _serial = crate::ui::local::serial();
        let at = |u: f64| comet(36.0 + 12.0 * u as f32, 5).1;
        assert!((at(0.99) - at(0.0)).abs() < 0.05 && (at(0.01) - at(0.0)).abs() < 0.05);
    }
}

#[cfg(test)]
mod comet_lit_tests {
    use super::comet_lit;

    #[test]
    fn a_new_star_waits_for_the_wrap_but_a_shorter_session_does_not() {
        let _serial = crate::ui::local::serial();
        assert_eq!(comet_lit(1.0, 5), 5);
        assert_eq!(comet_lit(2.0, 6), 5, "a new star never makes the comet jump mid-run");
        assert_eq!(comet_lit(13.0, 6), 6, "it takes the new star at the wrap");
        assert_eq!(comet_lit(14.0, 3), 3, "a shorter session started mid-run drops at once");
    }
}

#[cfg(test)]
mod pick_line_tests {
    use super::*;

    #[test]
    fn spell_and_care_alternate_every_90s() {
        let _serial = crate::ui::local::serial();
        assert_eq!(pick_line(0, 0, "s"), ("s", None));
        assert_eq!(pick_line(89, 0, "s"), ("s", None));
        assert_eq!(pick_line(90, 0, "s"), (CARE[0], Some(0)));
        assert_eq!(pick_line(179, 0, "s"), (CARE[0], Some(0)), "stable within a slot");
        assert_eq!(pick_line(180, 0, "s"), ("s", None));
        assert_eq!(pick_line(270, 0, "s"), (CARE[1], Some(1)));
        assert_eq!(pick_line(90 * (2 * CARE.len() as u64 + 1), 0, "s").1, Some(0), "the list wraps");
    }

    #[test]
    fn a_later_start_begins_on_another_care_line() {
        let _serial = crate::ui::local::serial();
        assert_eq!(pick_line(90, 360, "s").1, Some(2), "a start 360 s later skips two lines");
        assert_eq!(pick_line(90, 360, "s"), pick_line(90, 360, "x"), "same session, same line");
        let first: std::collections::HashSet<_> = (0..CARE.len() as u64).map(|i| pick_line(90, i * 180, "s").1).collect();
        assert_eq!(first.len(), CARE.len(), "every line gets a turn as the first");
    }
}

#[cfg(test)]
mod cloud_rows_tests {
    use super::*;

    #[test]
    fn every_line_fits_the_cloud() {
        let _serial = crate::ui::local::serial();
        // shortcut: 8 px a char stands in for Speech at 15 px (real fonts need a GL context). Measured from the font files: the widest hand, Hi Melody, runs 6.9 px a char on average and 7.8 on its widest line; re-measure if a hand is swapped
        let width = |t: &str| t.chars().count() as f32 * 8.0;
        for line in CARE.iter().map(|s| s.to_string()).chain(spell_lines()).chain(["resting a moment~".into()]).chain(coven_meta::task_lines::all().map(String::from))
        {
            let rows = crate::ui::text::wrap_by(&line, CLOUD_TEXT_W, &width);
            assert!(rows.len() <= CLOUD_ROWS, "{line:?} takes {} rows", rows.len());
        }
    }

    #[test]
    fn a_wide_task_name_is_cut_inside_the_orb() {
        let _serial = crate::ui::local::serial();
        let width = |t: &str| t.chars().count() as f32 * 7.0; // shortcut: flat advance stands in for the font (no window in tests)
        assert_eq!(cut_to("walk", width, 60.0), "walk");
        for name in ["WWWWWWWWWW", "Feed_the_dragons_now", "a b c d e f g h i j"] {
            let cut = cut_to(name, width, 60.0);
            assert!(width(&cut) <= 60.0 && cut.ends_with("..."), "{cut:?}");
        }
        let rad = 150.0;
        let orb_r = parts::SPELL_ORB / 150.0 * rad;
        assert!(TASK_BOTTOM * rad <= orb_r - 0.04 * rad, "row bottom clears the glass");
        // a short name like "laundry" fits whole at the test's flat 7 px/char
        assert!(task_room(rad) >= "laundry".len() as f32 * 7.0, "{}", task_room(rad));
    }
}

#[cfg(test)]
mod looking_tests {
    use super::looking;
    use coven_meta::focus::Session;

    #[test]
    fn face_down_in_front_while_focusing_opens_no_away_span() {
        let _serial = crate::ui::local::serial();
        let mut s = Session::start(1_000_000, coven_meta::focus::DEFAULT_PRESET);
        s.look(1_000_060, looking(true, false, true));
        assert_eq!(s.away_since, None);
        s.look(1_000_120, looking(true, false, false));
        assert_eq!(s.away_since, Some(1_000_120), "face up on Main is wandering");
    }
}

#[cfg(test)]
mod guard_tests {
    use super::guard;
    use coven_meta::wander::{blocked as wander_blocked, seed};

    #[test]
    fn before_the_ward_wakes_a_seeded_apps_foreground_is_not_blocked() {
        let _serial = crate::ui::local::serial();
        let apps = seed();
        let ward = coven_meta::wake::woken(&coven_meta::Save::fresh(), coven_meta::wake::Wake::Ward); // a ladder save, Ward unwoken
        assert!(!ward);
        let log = format!("1000 + {}/.A\n5000 - {}/.A\n", apps[0].pkg, apps[0].pkg);
        assert_eq!(wander_blocked(&log, guard(ward, false, &apps, &[]), 0, 6000), vec![], "no ward: nothing guarded, gentle or deep");
        assert_eq!(wander_blocked(&log, guard(ward, true, &apps, &[]), 0, 6000), vec![]);
        assert_eq!(wander_blocked(&log, guard(true, false, &apps, &[]), 0, 6000), vec![(1000, 5000)], "woken: the listed app costs");
    }
}

/// Star motes in flight (#1468): where a ticked job's checkbox was, and when.
static MOTES: Local<Vec<(Vec2, f64)>> = Local::new(Vec::new());
const MOTE_SECS: f64 = 1.2;

/// The setting-up spell's checklist (#1468): the active journey's setup jobs on a slip of paper under the circle. A tap
/// ticks one and a star mote flies up to star 2 of the journey's figure; unticked jobs are fine, the session's end lights star 2.
/// #1469 hook: the face-down job (the journey's last) is where "turn me over" would tick itself.
fn spell_slip(jw: &Jewels, k: &Mock, save: &mut Save) {
    let (m, t) = (k.m, get_time() as f32);
    let (Some(mask), Some(a)) = (save.focus.as_ref().and_then(|s| s.spell), save.body_charms.journeys.active) else { return };
    let jobs = a.journey.setup();
    // the journey's figure in the sky above the slip; the mote flies to its star 2 (the spell's star)
    let (fc, fsize) = (k.p(322.0, 128.0), 56.0 * m);
    super::journeys::icon(jw, &save.body_charms, a.journey, fc, fsize, t);
    let (w, h) = super::journeys::plan_size(a.journey);
    let s = fsize / w.max(h);
    let top = super::journeys::star_at(a.journey, Rect::new(fc.x - w * s / 2.0, fc.y - h * s / 2.0, w * s, h * s), 1);
    let r = k.r(152.0, 462.0, 224.0, 142.0);
    jw.glow(r.center(), 130.0 * m, fade(LAMP, 0.10 + 0.04 * (t * 1.3).sin()));
    rrect_fill(r, 10.0 * m, |_| mix(CREAM_PALE, DIM_VIOLET, 0.1));
    outline(&rrect_points(r, 10.0 * m), 1.6 * m, fade(STAR_GOLD, 0.75 + 0.2 * (t * 2.1).sin()));
    text(Style::Handwriting.px(15.0 * m).tint(PLUM), "little jobs, just once", vec2(r.center().x, r.y + 21.0 * m), 0.5);
    let pitch = ((r.h - 34.0 * m) / jobs.len() as f32).min(36.0 * m);
    let mut new_mask = mask;
    for (i, job) in jobs.iter().enumerate() {
        let row = Rect::new(r.x + 4.0 * m, r.y + 32.0 * m + i as f32 * pitch, r.w - 8.0 * m, pitch);
        let (c, done) = (vec2(r.x + 20.0 * m, row.center().y), mask & (1 << i) != 0);
        if done {
            jw.glow(c, 15.0 * m, fade(STAR_GOLD, 0.5));
            rrect_fill(Rect::new(c.x - 8.5 * m, c.y - 8.5 * m, 17.0 * m, 17.0 * m), 8.5 * m, |_| STAR_GOLD);
            jewel::sparkle(c, 5.0 * m, 0.0, WHITE);
        } else {
            outline(&circle_pts(c, 8.5 * m, 24), 1.6 * m, fade(PLUM, 0.7));
        }
        let pen = Style::Handwriting.px(13.0 * m).tint(if done { fade(PLUM, 0.6) } else { INK });
        let pen = pen.fit(job, r.w - 50.0 * m);
        let x = r.x + 36.0 * m;
        text(pen, job, vec2(x, c.y + 4.5 * m), 0.0);
        if done {
            let w = measure(pen, job);
            rrect_fill(Rect::new(x, c.y, w, 1.4 * m), 0.7 * m, |_| fade(PLUM, 0.6));
        }
        if ui::control::tap(row, None).tapped {
            new_mask ^= 1 << i;
            if new_mask & (1 << i) != 0 {
                MOTES.with_borrow_mut(|v| v.push((c, get_time())));
            }
        }
    }
    if new_mask != mask {
        if let Some(s) = save.focus.as_mut() {
            s.spell = Some(new_mask);
        }
    }
    let secs = |at: f64| ((get_time() - at) / MOTE_SECS) as f32;
    MOTES.with_borrow_mut(|v| v.retain(|&(_, at)| secs(at) < 1.0));
    MOTES.with_borrow(|v| {
        for &(from, at) in v {
            let u = secs(at);
            // a curl up the left side to the star; a little trail lags behind the mote
            let at_u = |u: f32| {
                let (e, bend) = (1.0 - (1.0 - u).powi(2), (u * std::f32::consts::PI).sin() * -90.0 * m);
                from.lerp(top, e) + vec2(bend, 0.0)
            };
            for j in 0..5 {
                let v = (u - 0.06 * j as f32).max(0.0);
                jewel::sparkle(at_u(v), (9.0 - j as f32 * 1.4) * m, v * 180.0, fade(STAR_GOLD, 0.95 - 0.17 * j as f32));
            }
            jw.glow(at_u(u), 18.0 * m, fade(LAMP, 0.5));
            // a burst where it leaves, and where it lands
            for (p, b) in [(from, u / 0.35), (top, (u - 0.8) / 0.2)] {
                if (0.0..1.0).contains(&b) {
                    for d in 0..6 {
                        let a = d as f32 * TAU / 6.0 + 0.4;
                        jewel::sparkle(p + vec2(a.cos(), a.sin()) * (6.0 + 22.0 * b) * m, 5.0 * m * (1.0 - b), 0.0, fade(WHITE, 1.0 - b));
                    }
                }
            }
        }
    });
    // the next star breathes
    jewel::sparkle(vec2(r.right() - 6.0 * m, r.y + 5.0 * m), (6.0 + 1.5 * (t * 2.4).sin()) * m, t * 20.0, STAR_GOLD);
}
