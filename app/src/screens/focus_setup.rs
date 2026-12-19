//! "FocusSetup": wind the spell dial to the minutes to focus (5 to 60); Begin starts it at `now`.
use crate::frame::Kit;
use super::*;
use coven_meta::focus::{Preset, DEFAULT_PRESET};
use coven_meta::mood::Feeling;
use ui::icon;
use coven_meta::wake::{woken, Wake};
use coven_meta::{BellOffer, Save};
use ui::control::{BodyLocket, Lit};
use super::shelf_sheet;
use std::collections::HashMap;

/// Whether usage access (or, on FocusRun, the bell) is allowed, re-asked of the phone at most once a second
/// (each ask is a JNI call), so the card or link goes away soon after the player comes back from Settings.
pub struct Access {
    pub granted: bool,
    at: f64,
}

impl Access {
    pub fn new() -> Access {
        Access { granted: false, at: f64::NEG_INFINITY }
    }
    pub fn check(&mut self, now: f64, ask: impl FnOnce() -> bool) -> bool {
        if now - self.at >= 1.0 {
            (self.granted, self.at) = (ask(), now);
        }
        self.granted
    }
}

/// The usage-access card shows until access is granted.
pub fn show_card(access: bool) -> bool {
    !access
}

/// The dial's least length; a full turn is an hour.
const MIN_MINS: u32 = 5;
/// The first session's dial.
const FIRST_MINS: u32 = 10;

/// The minutes the dial is wound to when the finger sits `turn` of the way round (0 at the top, clockwise), one
/// minute a 6°. Past the top it stops at 60 or `MIN_MINS` instead of jumping round: `held` keeps that stop until
/// the finger comes back across the top the way it came, and the caller clears it when the finger lifts.
pub fn dial(old: u32, held: &mut Option<u32>, turn: f32) -> u32 {
    let new = (turn * 60.0).round() as u32;
    match *held {
        Some(MIN_MINS) if turn < 0.25 => *held = None,
        Some(60) if turn > 0.75 => *held = None,
        Some(h) => return h,
        None => {}
    }
    if old > 45 && new < 15 {
        *held = Some(60);
    } else if old < 15 && new > 45 {
        *held = Some(MIN_MINS);
    }
    held.unwrap_or(new.clamp(MIN_MINS, 60))
}

/// 0 at the top of the dial, going clockwise, for a finger `d` from its centre (y down).
fn turn_at(d: Vec2) -> f32 {
    (d.x.atan2(-d.y) / TAU).rem_euclid(1.0)
}

// The column under her, in mock px: dial, moons, ward, then the card (or seal link) and Begin. Their tap
// rects never overlap (tested).
const DIAL_Y: f32 = 355.0;
const MOONS_Y: f32 = 491.0;
const MODE_Y: f32 = 528.0;
const WARD_Y: f32 = 577.0;
/// Bumbleina at the top left, and the cloud to her right (x, y, w, h). The charm garland (#898) hangs under the ward.
pub const BEE: [f32; 4] = [-4.0, 63.0, 134.0, 165.0];
/// The mood faces (#1472): first x, pitch, y; the yes/no pills share the row (x, y, w, h).
const FACES: [f32; 3] = [205.0, 70.0, 88.0];
const SAY: [f32; 4] = [150.0, 72.0, 104.0, 30.0];
const CLOUD: [f32; 4] = [142.0, 112.0, 238.0, 46.0];
/// The cloud's (y, h) when it holds two lines: it ends above the spell pill at y 176.
const CLOUD_TWO: [f32; 2] = [108.0, 64.0];
/// The usage-access card (x, y, w, h); its whole face opens settings.
const CARD: [f32; 4] = [16.0, 690.0, 358.0, 72.0]; // clears the garland's labels (#1178)
/// The seal link's baseline, in the card's slot when the card is gone.
const SEAL_LINK_Y: f32 = 726.0;
const BEGIN: [f32; 4] = [36.0, 766.0, 318.0, 62.0];
// Before the Ward wakes (#1134) there is no mode, ward or card: the garland, the link and Begin close up under the moons.
const SIMPLE_LIST_Y: f32 = 552.0;
const SIMPLE_LINK_Y: f32 = 664.0;
const SIMPLE_BEGIN: [f32; 4] = [36.0, 704.0, 318.0, 62.0];

/// With the "we're doing" chip (#1304) the column under the dial makes room for it: each row moves down and the usage
/// card and Begin tighten (Begin still ends at 838).
const CHIP_LAY: Lay = Lay { moons: 479.0, chip: 509.0, mode: 554.0, ward: 603.0, list: 631.0, card: [16.0, 714.0, 358.0, 65.0], begin: [36.0, 783.0, 318.0, 55.0], link: 746.0 };
const CHIP_H: f32 = 38.0;
const CHIP_W: f32 = 190.0;

/// Where the rows under the dial sit (mock px): the moons, the chip (when it has woken), the mode pill, the ward row's
/// centre, the break list's string, the usage card and Begin (x, y, w, h), and the seal link's baseline.
#[derive(Clone, Copy)]
struct Lay {
    moons: f32,
    chip: f32,
    mode: f32,
    ward: f32,
    list: f32,
    card: [f32; 4],
    begin: [f32; 4],
    link: f32,
}

fn lay(simple: bool, chip: bool) -> Lay {
    match (simple, chip) {
        (true, _) => Lay { moons: MOONS_Y, chip: 0.0, mode: MODE_Y, ward: WARD_Y, list: SIMPLE_LIST_Y, card: CARD, begin: SIMPLE_BEGIN, link: SIMPLE_LINK_Y },
        (false, true) => CHIP_LAY,
        (false, false) => Lay { moons: MOONS_Y, chip: 0.0, mode: MODE_Y, ward: WARD_Y, list: LIST_Y, card: CARD, begin: BEGIN, link: SEAL_LINK_Y },
    }
}

// This session's break list (#898): a short garland under the ward, up to `PICKS` charms and an "add" slot, in mock px.
const LIST_Y: f32 = 606.0;
const LIST_SAG: f32 = 13.0;
const LIST_DROP: f32 = 26.0;
const LIST_PITCH: f32 = 66.0;
const LIST_R: f32 = 22.0;
/// The tray's top, over Begin and the card.
const TRAY_TOP: f32 = 688.0;

/// The screen's own state, owned by main and handed in each frame (#1722). What the dial keeps between visits is `FocusPick`.
pub struct FocusSetupUi {
    /// Whether the charm tray is up.
    tray: bool,
    /// The mana colour poured into the next session (#449).
    attune: Option<usize>,
    /// When the Ward's first visit began, so its toggle, ward and card fade in (#1134).
    ward_in: Option<f32>,
    /// The sockets lit last frame and when last drawn, and when each socket last popped.
    socks: Socks,
    /// Foreground seconds waited on the system's permission screens (see `bell_returned`).
    waited: f32,
    /// Seconds the winding dial has not yet spent on a minute (see `glide`).
    acc: f32,
    /// What Begin just paid from the old session's seal, until main hands it to FocusRun (`take_seal`, #1722).
    sealed: Option<Option<(u32, [u32; 6])>>,
}

impl Default for FocusSetupUi {
    fn default() -> Self {
        Self { tray: false, attune: None, ward_in: None, socks: (([false; 6], -9.0), [-9.0; 6]), waited: 0.0, acc: 0.0, sealed: None }
    }
}

impl FocusSetupUi {
    /// The seal a Begin paid this frame (`Some` once per Begin, its payout inside), for `focus_run::note_seal`.
    pub fn take_seal(&mut self) -> Option<Option<(u32, [u32; 6])>> {
        self.sealed.take()
    }
}

/// The dial's start of each draw: winds to a length BankEmpty's plates asked for (#1254).
fn take_want(bank: &mut super::bank_empty::BankEmptyUi, pick: &mut FocusPick) {
    if let Some(n) = super::bank_empty::take_want(bank) {
        pick.minutes = n.clamp(MIN_MINS, 60);
    }
}

/// How opaque the Ward's parts are `t` seconds into its first visit; calm pages show them whole.
fn ward_reveal(t: f32, reduced: bool) -> f32 {
    use crate::ui::motion;
    if reduced { 1.0 } else { motion::out(motion::win(t, 0.0, motion::WAKE_FADE)) }
}

/// What each colour leans a session toward (#440), in her words, by `GEM_NAMES` order.
const LEAN: [&str; 6] = ["a special gift", "a perfect dish", "golden eggs", "a shimmer bloom", "a bright idea", "a shimmer crystal"];
/// The same finds as plurals, for the runes' second line: "twice the perfect dishes".
const LEANS: [&str; 6] = ["special gifts", "perfect dishes", "golden eggs", "shimmer blooms", "bright ideas", "shimmer crystals"];

/// The colour poured, if the mana for it is still there.
fn attuned(ui: &FocusSetupUi, save: &Save) -> Option<usize> {
    ui.attune.filter(|&g| woken(save, Wake::Runes) && save.garden.mana[g] >= coven_meta::garden::POUR)
}

/// Where slot `j` of `slots` hangs (its hook, then its charm's centre), in mock px.
fn slot_at(j: usize, slots: usize, list_y: f32) -> (Vec2, Vec2) {
    let (w, u) = (LIST_PITCH * slots as f32, (j as f32 + 0.5) / slots as f32);
    let hook = vec2(195.0 - w / 2.0 + u * w, list_y + LIST_SAG * 4.0 * u * (1.0 - u));
    (hook, hook + vec2(0.0, LIST_DROP))
}

/// Slot `j` takes a tap-to-drop unless the face lifted a charm into it: `lift` would put that one back (#1575).
fn droppable(j: usize, felt: Option<Feeling>) -> bool {
    felt.is_none_or(|f| j >= coven_meta::mood::lift(vec![], f).len()) // lifted charms are always the first slots
}

/// A slot's tap rect at mock scale.
fn slot_hit(c: Vec2, m: f32) -> Rect {
    Rect::new(c.x - (LIST_R + 10.0) * m, c.y - (LIST_R + 10.0) * m, 2.0 * (LIST_R + 10.0) * m, 2.0 * (LIST_R + 10.0) * m)
}

/// The break list on its little garland, and the tray when it's up. Drawn last: the tray covers Begin, and the screen
/// above the garland dims under it. A tap on a hung charm takes it down, into the tray; "add" raises the tray; a tray
/// charm swished up onto the add slot (or tapped) hangs; "new" (always first) opens the charm maker. While the tray
/// is up it only picks, and `draw` ignores every tap underneath. Returns the maker's event.
#[allow(clippy::too_many_arguments)] // plus the screen's state (#1722)
fn break_list(ui: &mut FocusSetupUi, shelf: &mut shelf_sheet::ShelfSheetUi, swish: &mut super::swish::SwishUi, jw: &Jewels, k: &Mock, save: &mut Save, now: f32, list_y: f32, via_sheet: bool, felt: Option<Feeling>) -> Option<Event> {
    let (m, open) = (k.m, ui.tray);
    // the focus task is the session's own: it is no charm in this row (#1304)
    let task = save.shelf.task().map(|i| i.name.clone());
    let mut picks: Vec<_> = save.body_charms.picked().into_iter().filter(|c| Some(&c.name) != task.as_ref()).collect();
    if let Some(f) = felt {
        picks = coven_meta::mood::lift(picks, f); // #1472: this session's list, as the break will show it
    }
    let avail = save.body_charms.tray();
    let can_add = picks.len() < coven_meta::body_charm::PICKS && (!avail.is_empty() || via_sheet);
    let slots = picks.len() + usize::from(can_add);
    if open {
        draw_rectangle(0.0, 0.0, screen_width(), k.p(0.0, list_y - 12.0).y, fade(BLACK, 0.55));
    }
    let w = LIST_PITCH * slots as f32;
    _ = garland(k.p(195.0 - w / 2.0, list_y), k.p(195.0 + w / 2.0, list_y), LIST_SAG * m, 3 * slots, 4, m);
    let mut gone = None;
    for (j, c) in picks.iter().enumerate() {
        let (hook, at) = slot_at(j, slots, list_y);
        let at = k.p(at.x, at.y) + vec2((now * 1.1 + j as f32).sin() * 1.2 * m, 0.0);
        if BodyLocket::new(at, LIST_R * m, c).hook(k.p(hook.x, hook.y)).lit(Lit::Suggested).draw(jw).tapped && !open {
            if via_sheet {
                shelf_sheet::open(shelf, save); // the garland and the chip both open the shelf (#1304)
            } else if droppable(j, felt) {
                gone = Some((c.name.clone(), at));
            }
        }
    }
    if let Some((n, at)) = gone {
        // it falls into the tray, which comes up to catch it; the last one stays
        if save.body_charms.drop_pick(&n) {
            ui.tray = true;
            if let Some(i) = save.body_charms.tray().iter().position(|c| c.name == n) {
                swish::float_home(swish, i + 1, at);
            }
            return None;
        }
    }
    let mut add = None;
    if can_add {
        let (hook, c) = slot_at(picks.len(), slots, list_y);
        let (hook, c) = (k.p(hook.x, hook.y), k.p(c.x, c.y));
        if open {
            jw.glow(c, 36.0 * m, fade(LAMP, 0.4));
        }
        add = Some(slot_hit(c, m));
        if control::add_slot(c, LIST_R * m, hook, open).tapped {
            if via_sheet {
                shelf_sheet::open(shelf, save);
            } else {
                ui.tray = !open;
            }
        }
    }
    if !open {
        return None;
    }
    control::claim_press(); // the tray covers the page while raised
    // the tray: a panel rising from the bottom, two rows of the charms not picked yet, scrolling sideways
    let top = k.p(0.0, TRAY_TOP).y;
    let panel = Rect::new(10.0, top, screen_width() - 20.0, k.o.y + 844.0 * m - top + 40.0 * m);
    sv(panel, 24.0 * m, m);
    text(Style::Label.px(13.0 * m).tint(LABEL), "your charms", vec2(panel.x + 26.0 * m, top + 15.0 * m), 0.0);
    let target = add.unwrap_or_default();
    let mut ev = None;
    // item 0 is "new", a dotted locket; item i + 1 is `avail[i]`
    let used = swish::tray_rows(swish, jw, k, 24, avail.len() + 1, Rect::new(panel.x + 6.0 * m, top + 8.0 * m, panel.w - 12.0 * m, panel.h), target, false, 2, (k.p(0.0, 726.0).y, 74.0 * m, 80.0 * m), &|i| i > 0, &|i, c, a, _| {
        if a <= 0.0 {
            return;
        }
        if i == 0 {
            dotted_ring(&circle_pts(c, 22.0 * m, 40), 5.0 * m, 1.0 * m, fade(LAMP, 0.85));
            text_mid(Style::Heading.px(24.0 * m).tint(LAMP), "+", c, 0.5);
            text(Style::Label.px(12.5 * m).tint(LAMP), "new", vec2(c.x, c.y + 39.0 * m), 0.5);
        } else {
            _ = BodyLocket::new(c, 22.0 * m * a, &avail[i - 1]).lit(Lit::Suggested).draw(jw);
        }
    }, 0);
    match used {
        Some((0, _, _)) => ev = Some(Event::OpenBodyCharms),
        Some((i, _, _)) => _ = save.body_charms.add_pick(&avail[i - 1].name),
        None => {}
    }
    // the tray closes itself at the last pick, or on a tap outside it
    if used.is_some() && picks.len() + 1 >= coven_meta::body_charm::PICKS || control::anywhere() && pointer().y < top {
        ui.tray = false;
    }
    ev
}

/// The ward's tap rect for `n` lockets centred on (`cx`, `cy`): its ellipse.
fn ward_hit(cx: f32, cy: f32, n: usize, m: f32) -> Rect {
    let wr = vec2((n.max(1) as f32 - 1.0) * 19.0 * m + 36.0 * m, 26.0 * m);
    Rect::new(cx - wr.x, cy - wr.y, 2.0 * wr.x, 2.0 * wr.y)
}

/// Picks the mode; the first time she picks deep, the phone's own allow-list fills the empty one (#899).
pub fn set_deep(save: &mut Save, deep: bool) {
    save.deep = deep;
    if deep && save.allow.is_empty() {
        let own = std::iter::once(coven_meta::wander::SELF_PKG.to_string());
        save.allow = own.chain(crate::platform::default_allow()).map(|pkg| coven_meta::wander::App { pkg, on: true }).collect();
    }
}

/// The length she opens on: the last session's, or the default the first time (a tiny first win: 10 minutes, #1134).
pub fn last_length(save: &Save) -> u32 {
    let first = if save.rewards.sessions == 0 { FIRST_MINS } else { DEFAULT_PRESET.focus_min };
    save.focus.as_ref().map_or(first, |s| (s.focus_secs / 60) as u32).clamp(MIN_MINS, 60)
}

/// The ward row centred at mock y `cy`: one locket per app that's on (its initial in it), up to five and a "+n",
/// on a silver chain inside a breathing dotted ellipse. Returns its tap rect.
fn ward(jw: &Jewels, k: &Mock, apps: &[coven_meta::wander::App], deep: bool, labels: &HashMap<String, String>, cy: f32, now: f32) -> Rect {
    let m = k.m;
    let on: Vec<_> = apps.iter().filter(|a| a.on).collect();
    let n = on.len().min(6);
    let (gap, r) = (38.0 * m, 13.0 * m);
    let cx = k.p(195.0, 0.0).x;
    let half = (n.max(1) as f32 - 1.0) * gap / 2.0;
    let hit = ward_hit(cx, cy, n, m);
    let wr = vec2(hit.w / 2.0, 26.0 * m);
    let breathe = 0.4 + 0.15 * (now * 1.4).sin();
    let ring: Vec<Vec2> = (0..72).map(|i| vec2(cx, cy) + Vec2::from_angle(i as f32 * TAU / 72.0 + now * 0.05) * wr).collect();
    if deep {
        jw.glow(vec2(cx, cy), wr.x, LAMP.with_alpha(0.1));
        outline(&ring, 1.8 * m, fade(LAMP, 0.55 + breathe * 0.4));
    } else {
        dotted_ring(&ring, 5.0 * m, 1.0 * m, fade(SILVER, breathe));
        jw.glow(vec2(cx, cy), wr.x, GLOW_WREATH.with_alpha(0.12));
    }
    draw_line(cx - half - 22.0 * m, cy, cx + half + 22.0 * m, cy, 1.4 * m, fade(if deep { LAMP } else { SILVER }, 0.7)); // the chain
    for (i, x) in (0..n).map(|i| (i, cx - half + i as f32 * gap)) {
        let c = vec2(x, cy + (now * 1.2 + i as f32).sin() * 1.2 * m);
        locket(jw, c, r, m, 1.0, None, false);
        if deep {
            outline(&circle_pts(c, r, 28), 2.0 * m, LAMP);
            if on[i].pkg == coven_meta::wander::SELF_PKG {
                // our own locket: a light-line four-point star
                let star: Vec<Vec2> = (0..8).map(|j| c + Vec2::from_angle(j as f32 * TAU / 8.0) * r * if j % 2 == 0 { 0.62 } else { 0.22 }).collect();
                outline(&star, 1.5 * m, LAMP);
                continue;
            }
        }
        let s = if i == 5 && on.len() > 6 {
            format!("+{}", on.len() - 5)
        } else {
            apps::name(&on[i].pkg, labels).chars().next().map_or(String::new(), |ch| ch.to_uppercase().to_string())
        };
        text(Style::SectionLabel.px(13.0 * m).tint(if deep { LAMP } else { fade(SILVER, 0.85) }), &s, vec2(c.x, c.y + 5.0 * m), 0.5);
    }
    if n == 0 {
        jewel::sparkle(vec2(cx, cy), 9.0 * m, now * 20.0, fade(SILVER, 0.6)); // nothing warded yet: an empty ward
    }
    hit
}

const POP_SECS: f32 = 0.2;
/// ((sockets lit last frame, when last drawn), when each socket last popped)
type Socks = (([bool; 6], f32), [f32; 6]);

/// How many of the six rune sockets a spell of `n` minutes lights: one per five minutes.
fn sockets_lit(n: u32) -> usize {
    (n as usize / 5).min(6)
}

/// Begin remembers the selected attunement while her bell permission screens are open.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) enum BellGate {
    #[default]
    Idle,
    Offer(Option<usize>),
    System,
}

/// What the dial keeps between visits, held by the caller.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct FocusPick {
    /// Minutes wound.
    pub minutes: u32,
    pub(crate) bell: BellGate,
    /// The finger is on the dial.
    pub turning: bool,
    /// The stop held past the top.
    pub held: Option<u32>,
    /// A task's remembered length the dial is winding to (#1304); a turn of the dial drops it.
    pub glide: Option<u32>,
    /// The next session is the journey's setting-up spell (#1468).
    pub spell: bool,
    /// How full the vow's held breath is (#1467); letting go keeps it.
    pub vow: f32,
    /// Bumbleina's rune line was drawn this visit (#1568): leaving, Begin included, marks it seen.
    pub rune_said: bool,
    /// The mood ask was drawn this visit (#1575): it stays until she leaves, then not again today.
    pub mood_asked: bool,
}

impl FocusPick {
    pub(crate) fn from_save(save: &Save) -> Self {
        match save.bell_offer {
            Some(BellOffer::Waiting { minutes, spell, .. }) => Self { minutes, spell, bell: BellGate::System, ..Default::default() },
            // the first focus starts with the pill lit, so the drawn pill is what Begin does (#1683, #1699)
            _ if save.rewards.sessions == 0 && save.spell_offered() => Self { minutes: SPELL_MINS, spell: true, ..Default::default() },
            _ => Self { minutes: last_length(save), ..Default::default() },
        }
    }
}

/// `access`: usage access is granted. The shelf sheet (#1304) rides over the screen: while it is up nothing under it answers.
#[allow(clippy::too_many_arguments)]
pub fn draw(kit: &Kit, ui: &mut FocusSetupUi, bank: &mut super::bank_empty::BankEmptyUi, shelf: &mut shelf_sheet::ShelfSheetUi, swish: &mut super::swish::SwishUi, pick: &mut FocusPick, save: &mut Save, at: u64, access: bool, labels: &HashMap<String, String>) -> Option<Event> {
    let Kit { jw, bee, .. } = *kit;
    let bell = pick.bell;
    let ev = ui::control::asleep(bell != BellGate::Idle || shelf_sheet::is_open(shelf), || screen(ui, bank, shelf, swish, pick, save, at, access, labels, jw, bee));
    match bell {
        BellGate::Offer(pour) => {
            let k = Mock::new();
            backdrop(SCRIM.with_alpha(0.78));
            popup_frame(k.r(22.0, 345.0, 346.0, 150.0), k.m);
            text(Style::Label.px(16.0 * k.m).tint(SILVER), "can i ring you when it's time?", k.p(195.0, 390.0), 0.5);
            let allow = Plate::new(k.r(38.0, 420.0, 148.0, 50.0), "allow", Gem::SKY).draw(jw).tapped;
            let later = k.r(204.0, 420.0, 148.0, 50.0);
            Pill::secondary(later, "not now").paint();
            if allow {
                save.bell_offer = Some(BellOffer::Waiting { minutes: pick.minutes, attune: pour.map(|g| g as u8), day: coven_meta::bonus::day(at, super::focus_done::local_offset(at)), spell: pick.spell });
                pick.bell = BellGate::System;
            } else if ui::control::tap(later, None).tapped {
                return start_picked(ui, pick, save, at, pour);
            }
        }
        BellGate::System if bell_returned(ui, crate::platform::bell_permissions_returned(), crate::platform::bell_pending(), get_frame_time()) => return finish_bell_return(ui, pick, save, at),
        BellGate::System => {}
        BellGate::Idle => shelf_sheet::draw(shelf, swish, jw, save, pick),
    }
    ev
}

/// Foreground seconds the screen may wait on the system's permission screens before it takes them as returned.
const BELL_WAIT: f32 = 8.0;

/// Whether the bell's permission screens are done (#1457): the app says so, or it has been resumed with a screen still
/// owed (`pending`) for `BELL_WAIT` s of frames without the word (a lost callback), so FocusSetup can never stay asleep.
/// Frames while paused under a system dialog don't count. The wait starts fresh for the next gate.
fn bell_returned(ui: &mut FocusSetupUi, returned: bool, pending: bool, dt: f32) -> bool {
    let waited = ui.waited + if pending { dt.min(0.1) } else { 0.0 };
    let done = returned || waited >= BELL_WAIT;
    ui.waited = if done { 0.0 } else { waited };
    done
}

/// The winding dial: a task's remembered length is wound to a minute at a time (#1304).
fn glide(ui: &mut FocusSetupUi, pick: &mut FocusPick, dt: f32, reduced: bool) {
    let Some(to) = pick.glide else { return };
    if pick.turning || reduced {
        (pick.glide, pick.minutes) = (None, if pick.turning { pick.minutes } else { to });
        return;
    }
    let acc = ui.acc + dt;
    let steps = (acc / 0.012) as u32;
    ui.acc = acc - steps as f32 * 0.012;
    pick.minutes = if to > pick.minutes { (pick.minutes + steps).min(to) } else { pick.minutes.saturating_sub(steps).max(to) };
    if pick.minutes == to {
        pick.glide = None;
    }
}

/// The "we're doing" chip (#1304) at mock y `cy`: a small label over the task's name, its icon at the left, gold-lined
/// once a task is picked. A tap opens the shelf sheet.
fn chip(k: &Mock, save: &Save, cy: f32) -> bool {
    let m = k.m;
    let (r, task) = (k.r(195.0 - CHIP_W / 2.0, cy - CHIP_H / 2.0, CHIP_W, CHIP_H), save.shelf.task());
    sv(r, r.h / 2.0, m);
    if task.is_some() {
        outline(&rrect_points(r, r.h / 2.0), 1.8 * m, STAR_GOLD);
    }
    let ic = vec2(r.x + 25.0 * m, r.center().y);
    match task {
        Some(i) => icon::body(i.glyph, &i.name.chars().take(1).collect::<String>(), ic, 24.0 * m, STAR_GOLD, true),
        None => icon::draw(Icon::Focus, ic, 24.0 * m, WHITE),
    }
    let mid = r.center().x + 6.0 * m;
    text(Style::Small.px(10.0 * m).tint(LABEL), "we're doing", vec2(mid, r.y + 14.0 * m), 0.5);
    let name = task.map_or("just focus", |i| i.name.as_str());
    let pen = Style::Body.px(15.0 * m).tint(SILVER);
    text(pen.fit(name, 110.0 * m), name, vec2(mid, r.y + 30.0 * m), 0.5);
    icon::draw(Icon::Chevron, vec2(r.right() - 20.0 * m, r.center().y), 14.0 * m, fade(SILVER, 0.8));
    ui::control::tap(r, None).tapped
}

/// The setting-up spell's dial length.
const SPELL_MINS: u32 = 10;

/// The spell pill, in mock space.
const PILL: [f32; 4] = [150.0, 176.0, 226.0, 38.0];

/// A press on the spell pill itself, never in the dial's drag band where the two touch.
fn on_vow_pill(k: &Mock, p: Vec2) -> bool {
    k.r(PILL[0], PILL[1], PILL[2], PILL[3]).contains(p) && p.distance(k.p(195.0, DIAL_Y)) >= 104.0 * 1.45 * k.m
}

/// One frame of the vow's hold: it fills while held and makes the vow when full. True the frame it is made.
fn hold_vow(pick: &mut FocusPick, save: &mut Save, held: bool, dt: f32, day: u64) -> bool {
    pick.vow = sweep::fill_step(pick.vow, held, dt);
    let made = pick.vow >= 1.0 && save.vow_asked();
    if made {
        save.vow_body(day);
    }
    made
}

/// "your setting-up spell": a pill by Bumbleina, gold-lined and glowing once picked. True on a tap.
fn spell_pill(k: &Mock, jw: &Jewels, on: bool, t: f32, label: &str, fill: f32) -> bool {
    let (m, r) = (k.m, k.r(PILL[0], PILL[1], PILL[2], PILL[3]));
    if on {
        jw.glow(r.center(), 120.0 * m, fade(LAMP, 0.18 + 0.06 * (t * 2.0).sin()));
    }
    sv(r, r.h / 2.0, m);
    let rim = rrect_points(r, r.h / 2.0);
    outline(&rim, 1.8 * m, if on { STAR_GOLD } else { fade(SILVER, 0.5) });
    // the held breath: a gold ring fills round the pill
    crate::blockers::polyline(&rim[..((rim.len() as f32 * fill) as usize).min(rim.len())], 3.5 * m, STAR_GOLD);
    let pen = Style::Body.px(14.0 * m).tint(if on { STAR_GOLD } else { SILVER });
    text(pen, label, vec2(r.center().x + 8.0 * m, r.center().y + 5.0 * m), 0.5);
    for (j, dx) in [(0.0, 16.0), (1.7, 211.0)] {
        jewel::sparkle(vec2(r.x + dx * m, r.center().y + if j > 1.0 { -9.0 } else { 0.0 } * m), (5.0 + 1.5 * (t * 2.6 + j).sin()) * m, t * 25.0, if on { STAR_GOLD } else { fade(SILVER, 0.6) });
    }
    ui::control::tap(r, None).tapped
}

#[allow(clippy::too_many_arguments)] // plus the screen's state (#1722)
fn screen(ui: &mut FocusSetupUi, bank: &mut super::bank_empty::BankEmptyUi, shelf: &mut shelf_sheet::ShelfSheetUi, swish: &mut super::swish::SwishUi, pick: &mut FocusPick, save: &mut Save, at: u64, access: bool, labels: &HashMap<String, String>, jw: &Jewels, bee: crate::chibi::Art) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    if pick.bell == BellGate::Idle {
        take_want(bank, pick);
        glide(ui, pick, get_frame_time(), crate::ui::motion::reduced());
    }
    let go = pick.bell == BellGate::Idle && !ui.tray && !shelf_sheet::is_open(shelf); // the tray and the sheet cover Begin and the card: nothing under them answers
    let simple = !woken(save, Wake::Ward); // #1134: no gentle/deep, ward or usage card until the Ward wakes
    let chip_on = !simple && woken(save, Wake::Charms); // #1304: the task chip comes with the Charms locket
    let lay = lay(simple, chip_on);
    let says_ward = save.ladder && !simple && coven_meta::tutorial::due(save, "wake:ward"); // her one line, once
    let rune_line = runes_line(save); // #1460: the picker's first visit says what a poured colour is for
    let t0 = says_ward.then(|| ui.ward_in.unwrap_or(now));
    ui.ward_in = t0;
    let reveal = t0.map_or(1.0, |t0| ward_reveal(now - t0, crate::ui::motion::reduced()));
    let mut ev = (header(jw, &k, "focus", true, None) && go).then_some(Event::Back);
    // Bumbleina hovering at the top, her cloud under her
    chibi::draw(bee, chibi::Act::FocusSetup, k.r(BEE[0], BEE[1], BEE[2], BEE[3]));
    let pour = attuned(ui, save);
    let lean = pour.map(|g| format!("let's focus for {}!", LEAN[g]));
    // #1472: the mood check-in, once she has 3+ charms and has not answered; her line softens under a sad or tired pick
    let day = coven_meta::bonus::day(at, super::focus_done::local_offset(at));
    save.mood.stale(day);
    let asking = save.mood.asks(save.body_charms.garland.len(), day, pick.mood_asked) && !says_ward && rune_line.is_none();
    let felt = save.mood.leaning(day);
    let lines: Vec<&str> = match &rune_line {
        _ if says_ward => vec![coven_meta::copy::wake::WARD],
        Some(l) if pour.is_none() => {
            pick.rune_said = true;
            l.iter().map(String::as_str).collect()
        }
        _ if asking => vec!["want me to ask", "how you're feeling?"],
        _ if pour.is_none() && felt.and_then(Feeling::line).is_some() => vec![felt.and_then(Feeling::line).unwrap_or_default()],
        _ => vec![lean.as_deref().unwrap_or(if save.deep { "only the good stuff, okay?" } else { "let's focus together!" })],
    };
    let (cy, ch) = if lines.len() > 1 { (CLOUD_TWO[0], CLOUD_TWO[1]) } else { (CLOUD[1], CLOUD[3]) }; // two lines grow the cloud
    let cloud_r = k.r(CLOUD[0], cy, CLOUD[2], ch);
    super::cloud(&k, cloud_r, &lines, cloud_r.y + 12.0 * m, super::her_face().unwrap_or(k.p(60.0, 130.0)));
    if asking {
        pick.mood_asked = true;
        save.mood.asked_on(day);
        for (i, (label, yes)) in [("yes please", true), ("no thanks", false)].into_iter().enumerate() {
            let r = k.r(SAY[0] + i as f32 * (SAY[2] + 10.0), SAY[1], SAY[2], SAY[3]);
            Pill::secondary(r, label).paint();
            if ui::control::tap(r, None).tapped && go {
                save.mood.answer(yes);
            }
        }
    } else if save.mood.on == Some(true) && !says_ward {
        for (i, f) in [Feeling::Okay, Feeling::Tired, Feeling::Sad].into_iter().enumerate() {
            let c = k.p(FACES[0] + i as f32 * FACES[1], FACES[2]);
            let r = Rect::new(c.x - 26.0 * m, c.y - 26.0 * m, 52.0 * m, 52.0 * m);
            icon::mood_moon(jw, c, 16.0 * m, f, felt == Some(f), now + i as f32 * 1.7);
            if ui::control::tap(r, None).tapped && go {
                save.mood.pick(day, f);
            }
        }
    }

    // the spell to come, unlit: a full turn is an hour, one waiting star a minute clockwise from the top
    let (sc, rad) = (k.p(195.0, DIAL_Y), 104.0 * m);
    let d = pointer() - sc;
    // a drag starts only on a real press in the ring band (not a finger still down from the tap that opened this
    // screen); macroquad keeps the emulated mouse down after a cancelled touch, so no touches means lifted
    let down = is_mouse_button_down(MouseButton::Left) && (cfg!(not(target_os = "android")) || !touches().is_empty());
    let on_rune = woken(save, Wake::Runes) && (0..6).any(|i| (pointer() - parts::spell_rune_at(sc, rad, i)).length() < 26.0 * m);
    pick.turning = down && (pick.turning || pressed() && go && !on_rune && (0.55..1.45).contains(&(d.length() / rad)));
    if pick.turning {
        control::claim_press();
        pick.minutes = dial(pick.minutes, &mut pick.held, turn_at(d));
    } else {
        pick.held = None;
    }
    let n = pick.minutes;
    let p = preset(n);
    let lit = sockets_lit(n);
    ui.socks = sock_step(ui.socks, lit, now);
    let pop = ui.socks.1.map(|s| (1.0 - (now - s) / POP_SECS).max(0.0));
    parts::spell(jw, sc, rad, n as usize, 0, parts::Spell::Dial { socks: lit, pop }, now, m);
    if woken(save, Wake::Runes) {
        runes(ui, jw, save, sc, rad, go, now, m); // the attune picker waits for her first lucky moment (#1460)
    }
    // the break: one moon a minute, no words
    waning_moons(k.p(195.0, lay.moons), p.break_min as usize, p.break_min as u64 * 60, 20.0 * m, m);

    if chip_on && chip(&k, save, lay.chip) && go {
        shelf_sheet::open(shelf, save);
    }
    // the journey's setting-up spell (#1468), offered until it's done: it winds the dial to 10 and tells Begin
    if save.vow_asked() {
        // #1469: the first focus asks Body's vow, held like a journey's (#1467); it arms that focus as the setting-up spell
        let held = go && !pick.turning && sweep::finger_down() && control::press_origin().is_some_and(|p| on_vow_pill(&k, p));
        spell_pill(&k, jw, false, now, &if pick.vow > 0.0 { "keep holding...".to_string() } else { format!("hold: {}", coven_meta::body_charm::Journey::Body.vow()) }, pick.vow);
        if hold_vow(pick, save, held, get_frame_time(), day) {
            (pick.spell, pick.minutes, pick.glide) = (true, SPELL_MINS, None);
        }
    } else if save.spell_offered() {
        if spell_pill(&k, jw, pick.spell, now, "your setting-up spell", 0.0) && go {
            pick.spell = !pick.spell;
            if pick.spell {
                (pick.minutes, pick.glide) = (SPELL_MINS, None);
            }
        }
    } else {
        pick.spell = false;
    }
    if pick.spell || save.vow_asked() {
        // her one ask for the flip, and nothing after it: the flip is the start (#1469)
        let r = k.r(150.0, 218.0, 226.0, 20.0);
        text(Style::Handwriting.px(14.0 * m).tint(STAR_GOLD), "turn me over, i'll keep time \u{2728}", r.center(), 0.5);
    }
    crate::stage::layer(reveal);
    let live = go && reveal >= 1.0; // no taps while the Ward's parts are still fading in
    if !simple {
        let picked = control::two_way(&k, 195.0, lay.mode, ["gentle", "deep"], save.deep).filter(|_| live);
        // the ward: gentle keeps the listed apps out (silver lockets, dotted ring); deep lets only the listed in (gold, closed)
        let listed = if save.deep { &save.allow } else { &save.apps };
        let ward_hit = ward(jw, &k, listed, save.deep, labels, k.p(0.0, lay.ward).y, now);
        if let Some(d) = picked {
            set_deep(save, d);
        } else if tapped(ward_hit) && live {
            ev = Some(Event::OpenApps);
        }
    }
    let (link_y, begin, card_at) = (lay.link, lay.begin, lay.card);
    // between the ward and Begin: usage access, asked once, here, until it's granted; no popups and no reminders
    let card_up = !simple && show_card(access);
    if card_up {
        let card = k.r(card_at[0], card_at[1], card_at[2], card_at[3]);
        sv(card, 16.0 * m, m);
        let x = card.x + 18.0 * m;
        let tight = card_at[3] < 70.0; // under the task chip the card is 7 shorter
        let up = if tight { 6.0 } else { 0.0 };
        for (i, l) in ["to notice minutes in distraction apps,", "Android needs to give me usage access."].into_iter().enumerate() {
            text(Style::Label.px(13.0 * m).tint(SILVER), l, vec2(x, card.y + (22.0 - up + 17.0 * i as f32) * m), 0.0);
        }
        text(Style::Caption.px(12.0 * m).tint(LABEL), "until then, every minute pays", vec2(x, card.y + (63.0 - up - if tight { 3.0 } else { 0.0 }) * m), 0.0);
        Pill::secondary(k.r(240.0, card_at[1] + 44.0 - if tight { 8.0 } else { 0.0 }, 116.0, 24.0), "open settings").scale(0.8).paint(); // the whole card is the tap
        if tapped(card) && live {
            crate::platform::open_usage_settings();
        }
    }
    crate::stage::layer(1.0);
    if !card_up && save.roll_due() {
        // the seal link takes the card's place once it's gone; until then Begin still pays the seal
        // (the fonts have no sparkle glyph, so it's drawn after the words)
        let (x, y) = (k.p(195.0, 0.0).x, k.p(0.0, link_y).y);
        let seal = Link::new("your spell is waiting", vec2(x, y), 13.0 * m, 0.5);
        jewel::sparkle(vec2(seal.rect().right() + 2.0 * m, y - 6.0 * m), 9.0 * m, 0.0, CREAM);
        if seal.draw().tapped && go {
            ev = Some(Event::OpenSeal);
        }
    }

    let (label, gem) = pour.map_or(("begin".to_string(), Gem::SKY), |g| (format!("begin \u{b7} {}", coven_meta::garden::POUR), g));
    if Plate::new(k.r(begin[0], begin[1], begin[2], begin[3]), &label, gem).draw(jw).tapped && go {
        ev = request_begin(ui, pick, save, at, pour, true);
    }
    ev = break_list(ui, shelf, swish, jw, &k, save, now, lay.list, chip_on, felt).or(ev);
    if ev.is_some() {
        ui.tray = false;
        if says_ward {
            coven_meta::tutorial::seen(save, "wake:ward");
        }
        leave(pick, save);
    }
    ev
}

/// Her one line the first time the picker shows: what pouring the colour of her first lucky moment makes likelier.
fn runes_line(save: &Save) -> Option<[String; 2]> {
    let g = save.luck.first_lucky(!save.garden.shimmers.is_empty())? as usize;
    (save.ladder && woken(save, Wake::Runes) && coven_meta::tutorial::due(save, "wake:runes")).then(|| rune_words(g))
}

fn rune_words(g: usize) -> [String; 2] {
    [format!("a focus poured with {}", coven_meta::garden::name(g as u8)), format!("twice the {} \u{2728}", LEANS[g])]
}

/// The six runes as the picker (#449): unattuned ones breathe a faint ring, the poured one glows and the empty glass
/// takes its colour; a tap pours it, clears it, or switches. `taps` is false while the tray covers them.
#[allow(clippy::too_many_arguments)] // plus the screen's state (#1722)
fn runes(ui: &mut FocusSetupUi, jw: &Jewels, save: &Save, sc: Vec2, rad: f32, taps: bool, now: f32, m: f32) {
    let poured = attuned(ui, save);
    if let Some(g) = poured {
        jw.glow(sc, rad * 0.5, fade(GEMS[g], 0.85 + 0.1 * (now * 2.0).sin()));
    }
    for i in 0..6 {
        let p = parts::spell_rune_at(sc, rad, i);
        if poured == Some(i) {
            parts::attuned_rune(jw, p, i, m, now);
            crate::ui::icon::reward(jw, i, p + (p - sc).normalize_or_zero() * 50.0 * m, 17.0 * m, now);
        } else if poured.is_none() {
            let b = 0.5 + 0.5 * (now * 1.6 + i as f32 * 0.9).sin();
            outline(&circle_pts(p, (23.0 + 3.0 * b) * m, 32), 1.2 * m, fade(GEMS[i], 0.35 + 0.3 * b));
        }
        if !taps {
            continue;
        }
        let hit = Rect::new(p.x - 22.0 * m, p.y - 22.0 * m, 44.0 * m, 44.0 * m);
        let short = (save.garden.mana[i] < coven_meta::garden::POUR).then(|| needs_mana(coven_meta::garden::POUR, i as u8));
        if control::tap(hit, short.as_deref()).tapped {
            ui.attune = if poured == Some(i) { None } else { Some(i) };
        }
    }
}

/// The break is a fifth of the focus.
fn preset(n: u32) -> Preset {
    Preset { focus_min: n, break_min: (n / 5).max(1) }
}

fn next_offer(previous: Option<BellOffer>, day: u64) -> Option<BellOffer> {
    match previous {
        None => Some(BellOffer::First(day)),
        Some(BellOffer::First(first)) if day > first => Some(BellOffer::Finished),
        _ => None,
    }
}

/// `ask`: a missing bell permission may open the Allow / Not now sheet first. Feeling-down passes false: she has already walked away.
pub fn request_begin(ui: &mut FocusSetupUi, pick: &mut FocusPick, save: &mut Save, at: u64, pour: Option<usize>, ask: bool) -> Option<Event> {
    if pick.bell != BellGate::Idle || save.focus.as_ref().is_some_and(|s| s.play_locked(at)) {
        return None;
    }
    // #1469: the first focus is Body's setting-up spell however she begins it, pill or not
    if save.vow_asked() {
        save.vow_body(coven_meta::bonus::day(at, super::focus_done::local_offset(at)));
        pick.spell = true;
    }
    let day = coven_meta::bonus::day(at, super::focus_done::local_offset(at));
    if let Some(offer) = next_offer(save.bell_offer, day).filter(|_| ask && crate::platform::bell_permissions_missing()) {
        save.bell_offer = Some(offer);
        pick.bell = BellGate::Offer(pour);
        return None;
    }
    start_picked(ui, pick, save, at, pour)
}

/// A launch finding a `Waiting` offer from an earlier day drops it to `Finished`; true when `Waiting` is still today's.
pub fn waiting_is_fresh(save: &mut Save, day: u64) -> bool {
    match save.bell_offer {
        Some(BellOffer::Waiting { day: d, .. }) if d < day => { save.bell_offer = Some(BellOffer::Finished); false }
        Some(BellOffer::Waiting { .. }) => true,
        _ => false,
    }
}

/// Consume the persisted Begin only once, when Android returns to the foreground.
fn finish_bell_return(ui: &mut FocusSetupUi, pick: &mut FocusPick, save: &mut Save, at: u64) -> Option<Event> {
    let Some(BellOffer::Waiting { minutes, attune, .. }) = save.bell_offer else { return None };
    save.bell_offer = Some(BellOffer::Finished);
    pick.minutes = minutes;
    start_picked(ui, pick, save, at, attune.map(usize::from))
}

/// However she leaves (Begin, a tap away, system back): the rune line drawn is seen, and the mood ask is done for today.
pub fn leave(pick: &mut FocusPick, save: &mut Save) {
    pick.mood_asked = false;
    if std::mem::take(&mut pick.rune_said) {
        coven_meta::tutorial::seen(save, "wake:runes");
    }
}

fn start_picked(ui: &mut FocusSetupUi, pick: &mut FocusPick, save: &mut Save, at: u64, pour: Option<usize>) -> Option<Event> {
    leave(pick, save);
    pick.bell = BellGate::Idle;
    begin(ui, save, pick.minutes, at);
    if std::mem::take(&mut pick.spell) {
        save.begin_spell();
    }
    if let Some(g) = pour {
        save.attune(g as u8);
    }
    ui.attune = None;
    Some(Event::Begin)
}

/// Whether the phone's flip is listened for: face-down focus, Body's unasked vow, or the armed setting-up spell (#1469).
pub fn flip_listens(pick: &FocusPick, save: &Save) -> bool {
    save.facedown || save.vow_asked() || (pick.spell && save.spell_offered())
}

/// She turned the phone over: begins like Begin; a flip that begins the setting-up spell ticks its face-down job.
/// The spell is read before `request_begin` clears it and arms an unasked vow.
pub fn flip_begin(ui: &mut FocusSetupUi, pick: &mut FocusPick, save: &mut Save, at: u64) -> Option<Event> {
    let spell = pick.spell || save.vow_asked();
    let begin = request_begin(ui, pick, save, at, None, false);
    if spell {
        save.flipped_to_begin();
    }
    begin
}

/// Starts the picked session (Begin, or face-down). Pays an unbroken seal from the last session first; FocusRun shows the amount.
pub fn begin(ui: &mut FocusSetupUi, save: &mut Save, n: u32, at: u64) {
    save.set_day(coven_meta::bonus::day(at, super::focus_done::local_offset(at))); // the day may have turned since launch (#906)
    ui.sealed = Some(save.begin(at, preset(n)));
}

/// One frame of the socket pops: a socket that lights since last frame starts its pop at `now`, unless she just came
/// back to the screen (a gap over 0.5 s), when the sockets already lit stay quiet. Returns the new state.
fn sock_step((mut seen, mut start): Socks, lit: usize, now: f32) -> Socks {
    let fresh = now - seen.1 > 0.5;
    for i in 0..6 {
        if i < lit && !seen.0[i] && !fresh {
            start[i] = now;
        }
        seen.0[i] = i < lit;
    }
    seen.1 = now;
    (seen, start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lifted_slots_refuse_a_drop() {
        let mut save = Save::new();
        let mine: Vec<_> = save.body_charms.picked().into_iter().map(|c| c.name).collect();
        assert!(mine.len() >= 2);
        assert!((0..4).all(|j| droppable(j, Some(Feeling::Okay))), "Okay lifts nothing");
        for f in [Feeling::Sad, Feeling::Tired] {
            let row = coven_meta::mood::lift(save.body_charms.picked(), f);
            let n = coven_meta::mood::lift(vec![], f).len();
            assert!(n > 0 && (0..n).all(|j| !droppable(j, Some(f))), "{f:?}: lifted slots are only shown");
            let j = (n..row.len()).find(|&j| mine.contains(&row[j].name)).expect("one of her own picks hangs after the lifted ones");
            assert!(droppable(j, Some(f)));
            let mut s = save.clone();
            assert!(s.body_charms.drop_pick(&row[j].name));
            assert!(coven_meta::mood::lift(s.body_charms.picked(), f).iter().all(|c| c.name != row[j].name), "{f:?}: the drop sticks");
        }
        assert!(save.body_charms.drop_pick(&mine[0]), "Okay: her charm drops");
    }

    #[test]
    fn begin_with_the_spell_picked_makes_the_session_the_setting_up_spell() {
        let mut save = Save::new();
        save.body_charms.journeys.active = None;
        save.take_journey(coven_meta::body_charm::Journey::People, 5, Some("walk")).unwrap();
        let mut pick = FocusPick { minutes: SPELL_MINS, spell: true, ..Default::default() };
        request_begin(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000, None, false);
        assert_eq!(save.focus.as_ref().unwrap().spell, Some(0));
        assert!(!pick.spell, "Begin uses the pick up");
    }

    #[test]
    fn the_flip_listens_for_a_fresh_save_and_ticks_the_face_down_job() {
        let mut save = Save::new();
        save.facedown = false;
        let mut pick = FocusPick { minutes: SPELL_MINS, ..Default::default() };
        assert!(flip_listens(&pick, &save), "an unasked vow listens even with face-down off");
        assert!(flip_begin(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000).is_some());
        assert_eq!(save.focus.as_ref().unwrap().spell, Some(1 << 2), "the face-down job is bit 2");
        assert!(save.facedown);
        let (mut played, pick) = (Save::new(), FocusPick::default());
        played.facedown = false;
        played.rewards.sessions = 3;
        assert!(!flip_listens(&pick, &played), "a played save with it off stays silent");
    }

    #[test]
    fn a_pill_tapped_off_after_the_vow_starts_a_plain_focus() {
        let mut save = Save::new();
        save.vow_body(0);
        let mut pick = FocusPick::from_save(&save);
        assert!(pick.spell, "the first focus opens with the pill lit");
        pick.spell = false;
        start_picked(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000, None);
        assert_eq!(save.focus.as_ref().unwrap().spell, None);
    }

    #[test]
    fn a_kill_in_the_bell_dialogs_keeps_the_pill_as_she_left_it() {
        for lit in [true, false] {
            let mut save = Save::new();
            save.vow_body(0);
            save.bell_offer = Some(BellOffer::Waiting { minutes: SPELL_MINS, attune: None, day: 0, spell: lit });
            let mut pick = FocusPick::from_save(&Save::from_json(&save.to_json()).unwrap());
            start_picked(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000, None);
            assert_eq!(save.focus.as_ref().unwrap().spell.is_some(), lit);
        }
    }

    #[test]
    fn leaving_ends_the_mood_ask_for_the_day() {
        let (mut save, mut pick) = (Save::new(), FocusPick { mood_asked: true, ..Default::default() });
        save.mood.asked_on(7);
        assert!(save.mood.asks(99, 7, pick.mood_asked), "it stays up while she is here");
        leave(&mut pick, &mut save);
        assert!(!save.mood.asks(99, 7, pick.mood_asked), "a same-day return does not ask again (#1575)");
        assert!(save.mood.asks(99, 8, pick.mood_asked), "tomorrow may ask");
    }

    #[test]
    fn the_vow_needs_a_full_hold_and_letting_go_keeps_the_fill() {
        let (mut save, mut pick) = (Save::new(), FocusPick::default());
        assert!(save.vow_asked());
        assert!(!hold_vow(&mut pick, &mut save, true, sweep::HOLD_SECS / 2.0, 0), "half a hold is no vow");
        assert!(!hold_vow(&mut pick, &mut save, false, 9.0, 0), "letting go keeps the fill, makes nothing");
        assert!((pick.vow - 0.5).abs() < 1e-6);
        assert!(save.vow_asked());
        assert!(hold_vow(&mut pick, &mut save, true, sweep::HOLD_SECS / 2.0, 0));
        assert!(!save.vow_asked() && save.spell_offered());
    }

    #[test]
    fn a_fresh_save_that_taps_plain_begin_still_gets_bodys_setting_up_spell() {
        let mut save = Save::new();
        assert!(save.vow_asked());
        let mut pick = FocusPick { minutes: SPELL_MINS, ..Default::default() };
        request_begin(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000, None, false);
        assert!(save.body_charms.journeys.active.is_some_and(|a| a.vowed));
        assert_eq!(save.focus.as_ref().unwrap().spell, Some(0));
        assert!(!save.vow_asked());
    }

    #[test]
    fn a_second_bell_offer_waits_a_day_and_is_the_last_one() {
        let mut save = Save::new();
        save.bell_offer = next_offer(None, 42);
        let saved = Save::from_json(&save.to_json()).unwrap();
        assert_eq!(next_offer(saved.bell_offer, 42), None);
        assert_eq!(next_offer(saved.bell_offer, 41), None);
        save.bell_offer = next_offer(saved.bell_offer, 43);
        assert_eq!(save.bell_offer, Some(BellOffer::Finished));
        assert_eq!(next_offer(save.bell_offer, 45), None);
    }

    #[test]
    fn an_old_waiting_offer_is_dropped_not_started() {
        let mut save = Save::new();
        save.bell_offer = Some(BellOffer::Waiting { minutes: 35, attune: None, day: 5, spell: false });
        assert!(waiting_is_fresh(&mut save, 5));
        assert!(!waiting_is_fresh(&mut save, 6));
        assert_eq!(save.bell_offer, Some(BellOffer::Finished));
    }

    #[test]
    fn a_lost_bell_callback_times_out_on_foreground_time_only() {
        let mut ui = FocusSetupUi::default();
        assert!(bell_returned(&mut ui, true, false, 0.016), "the app's word is enough");
        assert!(!bell_returned(&mut ui, false, true, 5.0), "a long frame after being away counts as 0.1 s");
        let frames = (BELL_WAIT / 0.016) as usize;
        assert!((0..frames * 2).all(|_| !bell_returned(&mut ui, false, false, 0.016)), "paused under the system dialog never counts");
        assert!((0..frames - 10).all(|_| !bell_returned(&mut ui, false, true, 0.016)));
        assert!((0..20).any(|_| bell_returned(&mut ui, false, true, 0.016)), "8 s in front without the word lets go");
        assert!(!bell_returned(&mut ui, false, true, 0.016), "a let-go starts the next gate's wait fresh");
        assert!(bell_returned(&mut ui, true, false, 0.016) && !bell_returned(&mut ui, false, true, 0.016), "a return resets the wait");
    }

    #[test]
    fn returning_from_android_starts_the_saved_begin_once() {
        let mut save = Save::new();
        save.bell_offer = Some(BellOffer::Waiting { minutes: 35, attune: None, day: 0, spell: false });
        let mut restored = Save::from_json(&save.to_json()).unwrap();
        let mut pick = FocusPick::from_save(&restored);
        assert_eq!(pick.bell, BellGate::System);
        assert_eq!(finish_bell_return(&mut FocusSetupUi::default(), &mut pick, &mut restored, 100000), Some(Event::Begin));
        assert_eq!(restored.focus.as_ref().unwrap().focus_secs, 35 * 60);
        assert_eq!(finish_bell_return(&mut FocusSetupUi::default(), &mut pick, &mut restored, 100100), None);
        assert_eq!(restored.focus.as_ref().unwrap().start, 100000);
        assert_eq!(restored.bell_offer, Some(BellOffer::Finished));
    }

    #[test]
    fn every_rune_pours_now_that_gifts_and_golden_produce_roll() {
        let mut save = Save::new();
        save.garden.mana = [9; 6];
        assert!(!save.ladder && save.woke.is_empty(), "an old save pours with an empty `woke`");
        let mut ui = FocusSetupUi::default();
        let mut poured = |g| {
            ui.attune = Some(g);
            attuned(&ui, &save)
        };
        assert_eq!((poured(0), poured(1), poured(2), poured(5)), (Some(0), Some(1), Some(2), Some(5)));
    }

    #[test]
    fn nothing_pours_until_the_runes_wake() {
        let mut save = Save::new();
        save.garden.mana = [9; 6];
        save.ladder = true;
        let ui = FocusSetupUi { attune: Some(1), ..Default::default() }; // a pour left over from a picker she cannot see yet
        assert_eq!(attuned(&ui, &save), None, "no rune, no \u{b7} cost, no lean line before her first lucky moment");
        save.woke.push(Wake::Runes);
        assert_eq!(attuned(&ui, &save), Some(1));
    }

    #[test]
    fn the_runes_wake_after_the_first_lucky_moment_and_say_its_colour() {
        let mut save = Save::fresh();
        let day = 10;
        assert!(!coven_meta::wake::due(&save, Wake::Runes, day), "hidden before the first lucky moment");
        assert!(runes_line(&save).is_none());
        assert!(save.luck.roll_perfect(0), "a roll of 0 always lands");
        assert!(coven_meta::wake::due(&save, Wake::Runes, day));
        assert!(!woken(&save, Wake::Runes), "due is not woken: the ladder still hides the runes");
        save.woke.push(Wake::Runes);
        let line = runes_line(&save).unwrap().join(" ");
        assert!(line.contains(coven_meta::garden::name(1)) && line.contains(LEANS[1]));
        // shortcut: 7 px a char stands in for Speech at 14 px (fonts need a GL context; the widest hand averages 6.4); re-measure if a hand is swapped
        for w in (0..6).flat_map(rune_words) {
            assert!(w.chars().count() as f32 * 7.0 <= CLOUD[2] * 0.85, "{w:?} overflows the cloud");
        }
        const { assert!(CLOUD_TWO[0] + CLOUD_TWO[1] < 176.0, "the two-line cloud clears the spell pill") };
        coven_meta::tutorial::seen(&mut save, "wake:runes");
        assert!(runes_line(&save).is_none(), "said once");
    }

    #[test]
    fn begin_after_a_pour_marks_the_rune_line_seen() {
        let mut save = Save::fresh();
        assert!(save.luck.roll_perfect(0));
        save.woke.push(Wake::Runes);
        assert!(runes_line(&save).is_some());
        let mut pick = FocusPick { minutes: 25, rune_said: true, ..Default::default() };
        request_begin(&mut FocusSetupUi::default(), &mut pick, &mut save, 1_000_000, Some(1), false);
        assert!(runes_line(&save).is_none(), "the line drawn this visit is seen once she begins");
        assert!(!pick.rune_said);
    }

    #[test]
    fn the_vow_hold_takes_the_pill_and_never_the_dials_drag_band() {
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        assert!(on_vow_pill(&k, vec2(160.0, 195.0)), "the pill's left end (\"hold:\")");
        assert!(on_vow_pill(&k, vec2(370.0, 180.0)));
        assert!(!on_vow_pill(&k, vec2(240.0, 290.0)), "the dial's band under the pill");
        assert!(!on_vow_pill(&k, vec2(195.0, 212.0)), "the pill's corner inside the band");
    }

    #[test]
    fn the_wards_parts_fade_in_on_its_first_visit_and_stand_whole_when_calm() {
        assert_eq!(ward_reveal(0.0, false), 0.0);
        assert!((0.1..1.0).contains(&ward_reveal(crate::ui::motion::WAKE_FADE / 2.0, false)));
        assert_eq!(ward_reveal(crate::ui::motion::WAKE_FADE, false), 1.0);
        assert_eq!(ward_reveal(0.0, true), 1.0);
    }

    #[test]
    fn a_socket_pops_as_the_dial_lights_it_and_not_as_it_dims() {
        let s = sock_step((([false; 6], 0.0), [-9.0; 6]), sockets_lit(9), 0.1);
        let up = sock_step(sock_step(s, sockets_lit(9), 0.2), sockets_lit(10), 0.3);
        assert_eq!(up.1[1], 0.3);
        let down = sock_step(sock_step(up, sockets_lit(10), 0.4), sockets_lit(9), 0.5);
        assert_eq!(down.1[1], 0.3); // winding back sets no new start
    }

    #[test]
    fn coming_back_to_the_screen_pops_nothing() {
        let (_, start) = sock_step((([false; 6], 0.0), [-9.0; 6]), 5, 2.0);
        assert_eq!(start, [-9.0; 6]);
    }

    #[test]
    fn a_socket_lights_every_five_minutes() {
        assert_eq!([4, 5, 25, 60].map(sockets_lit), [0, 1, 5, 6]);
    }

    #[test]
    fn the_card_shows_until_access_is_granted() {
        assert!(show_card(false));
        assert!(!show_card(true));
    }

    #[test]
    fn the_dial_winds_a_minute_a_6_degrees_and_stops_at_the_top() {
        let d = |old, turn| dial(old, &mut None, turn);
        assert_eq!(d(25, 0.25), 15);
        assert_eq!(d(25, 40.0 / 60.0), 40);
        assert_eq!(d(10, 0.01), MIN_MINS);
        assert_eq!(d(58, 0.02), 60); // over the top from 58: held at an hour
        assert_eq!(d(6, 0.95), MIN_MINS); // back past the top from 6: held at the least
    }

    /// Winds the dial through the finger's `turns`, from `start` minutes.
    fn wind(start: u32, turns: [f32; 7]) -> Vec<u32> {
        let (mut n, mut held) = (start, None);
        turns.map(|t| { n = dial(n, &mut held, t); n }).to_vec()
    }

    #[test]
    fn winding_on_past_the_top_holds_the_stop() {
        assert_eq!(wind(50, [0.85, 0.95, 0.02, 0.10, 0.20, 0.26, 0.30]), [51, 57, 60, 60, 60, 60, 60]);
        assert_eq!(wind(6, [0.95, 0.9, 0.7, 0.4, 0.3, 0.26, 0.2]), [5, 5, 5, 5, 5, 5, 12]); // back the way it came: released
        assert_eq!(wind(50, [0.95, 0.02, 0.3, 0.5, 0.8, 0.85, 0.9]), [57, 60, 60, 60, 48, 51, 54]);
    }

    #[test]
    fn the_dial_turns_from_the_top_clockwise() {
        assert_eq!(turn_at(vec2(0.0, -1.0)), 0.0);
        assert!((turn_at(vec2(1.0, 0.0)) - 0.25).abs() < 1e-6);
        assert!((turn_at(vec2(-1.0, 0.0)) - 0.75).abs() < 1e-6);
    }

    #[test]
    fn the_ward_card_seal_link_and_begin_never_share_a_tap() {
        let r = |a: [f32; 4]| Rect::new(a[0], a[1], a[2], a[3]);
        let (card, begin) = (r(CARD), r(BEGIN));
        // the seal link's 44px rect, as wide as the column, in the card's slot
        let seal = control::link_hit(16.0, SEAL_LINK_Y, 13.0, 358.0, 1.0);
        // the mode pill's 44px tap, below the dial's drag band
        let pill = control::min_hit(Rect::new(195.0 - 72.5, MODE_Y - 10.5, 145.0, 21.0), control::MIN_HIT);
        assert!(pill.y >= DIAL_Y + 104.0 * 1.45, "the pill's tap reaches the dial's drag band");
        for n in 0..=6 {
            let ward = ward_hit(195.0, WARD_Y, n, 1.0);
            for (a, b) in [(ward, card), (ward, begin), (card, begin), (ward, seal), (seal, begin), (pill, card), (pill, ward)] {
                assert!(!a.overlaps(&b), "{a:?} overlaps {b:?} with {n} lockets");
            }
        }
        // the break list's slots (#898), at most 4, sit between the ward and the card, and the tray starts under them
        for slots in 1..=4 {
            let hits: Vec<Rect> = (0..slots).map(|j| slot_hit(slot_at(j, slots, LIST_Y).1, 1.0)).collect();
            for (i, h) in hits.iter().enumerate() {
                assert!(h.y > ward_hit(195.0, WARD_Y, 6, 1.0).bottom() && h.bottom() < CARD[1], "slot {i} of {slots}: {h:?}");
                assert!(!h.overlaps(&begin) && !h.overlaps(&card) && !h.overlaps(&seal) && !h.overlaps(&pill));
                assert!(hits[i + 1..].iter().all(|o| !h.overlaps(o)), "slots {slots}");
            }
        }
        assert!(ward_hit(195.0, WARD_Y, 0, 1.0).y > MOONS_Y + 7.0, "the ward sits under the moons");
        const { assert!(MOONS_Y - 7.0 > DIAL_Y + 104.0 + 11.0, "the moons sit under the dial's handle") };
        assert!(begin.bottom() <= 844.0);
    }

    #[test]
    fn under_the_chip_every_row_and_tap_still_clears_its_neighbour() {
        let l = lay(false, true);
        let r = |a: [f32; 4]| Rect::new(a[0], a[1], a[2], a[3]);
        let (card, begin) = (r(l.card), r(l.begin));
        let chip = control::min_hit(Rect::new(195.0 - CHIP_W / 2.0, l.chip - CHIP_H / 2.0, CHIP_W, CHIP_H), control::MIN_HIT);
        let pill = control::min_hit(Rect::new(195.0 - 72.5, l.mode - 10.5, 145.0, 21.0), control::MIN_HIT);
        let seal = control::link_hit(16.0, l.link, 13.0, 358.0, 1.0);
        assert!(l.moons - 7.0 > DIAL_Y + 104.0 + 11.0 - 1.0 && chip.y > l.moons + 7.0, "the moons sit between the dial and the chip");
        assert!(pill.y >= DIAL_Y + 104.0 * 1.45);
        for n in 0..=6 {
            let ward = ward_hit(195.0, l.ward, n, 1.0);
            for (a, b) in [(chip, pill), (pill, ward), (ward, card), (ward, begin), (card, begin), (chip, ward), (seal, begin)] {
                assert!(!a.overlaps(&b), "{a:?} overlaps {b:?} with {n} lockets");
            }
        }
        for slots in 1..=4 {
            for j in 0..slots {
                let h = slot_hit(slot_at(j, slots, l.list).1, 1.0);
                assert!(h.y > ward_hit(195.0, l.ward, 6, 1.0).bottom() && h.bottom() < l.card[1] && !h.overlaps(&begin) && !h.overlaps(&seal), "slot {j} of {slots}: {h:?}");
            }
        }
        assert!(begin.bottom() <= 844.0 && card.bottom() < begin.y);
    }

    #[test]
    fn a_task_winds_the_dial_and_a_turn_of_it_lets_go() {
        let mut p = FocusPick { minutes: 10, glide: Some(40), turning: true, ..Default::default() };
        glide(&mut FocusSetupUi::default(), &mut p, 0.016, false);
        assert_eq!((p.minutes, p.glide), (10, None), "her finger wins");
        p.glide = Some(40);
        p.turning = false;
        p.minutes = 10;
        glide(&mut FocusSetupUi::default(), &mut p, 0.125, false);
        assert!(p.minutes > 10 && p.minutes < 40 && p.glide == Some(40), "it winds a minute at a time");
        glide(&mut FocusSetupUi::default(), &mut p, 5.0, false);
        assert_eq!((p.minutes, p.glide), (40, None), "arrived");
    }

    #[test]
    fn the_first_session_opens_on_ten_minutes_and_the_simple_column_never_shares_a_tap() {
        let mut save = Save::new();
        assert_eq!(last_length(&save), 10);
        save.rewards.sessions = 1;
        assert_eq!(last_length(&save), DEFAULT_PRESET.focus_min);
        let begin = Rect::new(SIMPLE_BEGIN[0], SIMPLE_BEGIN[1], SIMPLE_BEGIN[2], SIMPLE_BEGIN[3]);
        let link = control::link_hit(16.0, SIMPLE_LINK_Y, 13.0, 358.0, 1.0);
        assert!(!link.overlaps(&begin) && begin.bottom() <= 844.0);
        for slots in 1..=4 {
            for j in 0..slots {
                let h = slot_hit(slot_at(j, slots, SIMPLE_LIST_Y).1, 1.0);
                assert!(h.y > MOONS_Y + 20.0 && !h.overlaps(&link) && !h.overlaps(&begin), "slot {j} of {slots}");
            }
        }
    }

    #[test]
    fn access_is_asked_at_most_once_a_second() {
        let mut a = super::Access::new();
        assert!(!a.check(0.0, || false));
        assert!(!a.check(0.5, || panic!("asked again within the second")));
        assert!(!a.check(1.0, || false)); // still shown, and still just this one card
        assert!(a.check(2.0, || true)); // granted: the card is gone
    }
}
