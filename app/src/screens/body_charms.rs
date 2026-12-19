//! Body charms on screen (#301): the garland row FocusRun and the break share, the "+1" that rises off a tapped one,
//! her cloud's line for it, and the editor Settings opens ("your charms").
use crate::frame::Kit;
use super::*;
use coven_meta::body_charm::{self, BodyCharm, Glyph, Part, MAX};
use coven_meta::Save;
use ui::control::{BodyLocket, Lit};

/// How long the "+1" rises, and how long her cloud keeps the charm's line.
const RISE_SECS: f64 = 1.4;
const SAID_SECS: f64 = 4.0;
const FULL: &str = "your garland is full! drag one off first";
/// Why a hook won't take a charm while the active journey still needs it (#1465).
const SAVED: &str = "this hook is saved for your journey ✨";

type Rise = (usize, Vec2, f64, String, bool);

/// The screen's own state, owned by main and handed in each frame (#1722). FocusRun, FocusDone and BreakOver share its
/// "+1" rises and her line, so they take it too.
pub struct BodyCharmsUi {
    /// The gains in the air: the gem, where it left, when, its label, and whether it flies into Main's crown (#1505) or rises.
    rises: Vec<Rise>,
    /// Her cloud's line for the last tap, and when.
    said: Option<([String; 2], f64)>,
    /// The editor's garland charm under a finger, and when the press began (a hold lifts it).
    held: Option<(usize, f64)>,
    /// The editor's new charm: its name, its mana, whether the name is being typed, its icon and its part of the day (#1471).
    draft: (String, usize, bool, Glyph, Option<Part>),
    /// Seconds until a held Backspace deletes again in the name field.
    repeat: f32,
}

impl Default for BodyCharmsUi {
    fn default() -> Self {
        Self { rises: Vec::new(), said: None, held: None, draft: (String::new(), 0, false, Glyph::Initial, None), repeat: 0.0 }
    }
}

/// Her cloud's two lines for a tap of `c`: a cheer, then what it paid ("♡" when `paid` is false).
pub fn cheer(c: &BodyCharm, paid: bool) -> [String; 2] {
    let first = match c.name.as_str() {
        "water" => "nice sip!".to_string(),
        "stretch" => "nice stretch!".into(),
        "breathe" => "ahh, deep breath~".into(),
        "walk" => "a lovely walk!".into(),
        "say hi" => "aww, hi!".into(),
        "kitchen" => "yum, snack time!".into(),
        "sunshine" => "sunny and warm!".into(),
        n => format!("yay, {n}!"),
    };
    [first, if paid { format!("+1 {} {MANA}", colour_name(c.gem)) } else { "♡".into() }]
}

/// Logs `c` for today, pays its +1, starts the "+1" rising from `at` and sets her line; saves.
pub fn log(ui: &mut BodyCharmsUi, save: &mut Save, store: &crate::store::Store, c: &BodyCharm, at: Vec2, now: u64) {
    let paid = save.log_charm(c, now, focus_done::local_offset(now), true);
    store.write(save);
    crate::log::log("body_charm", &format!("name={} gem={}", c.name.replace(' ', "_"), c.gem));
    ui.fly(c.gem as usize, at, if paid { "+1" } else { "♡" }.into(), 0.0, paid);
    ui.said = Some((cheer(c, paid), get_time()));
}

impl BodyCharmsUi {
    /// Starts `label` and the colour's gem from `at`, `delay` seconds from now. With `to_crown` it flies into the six-socket
    /// crown at the top of Main (#1505); else it rises.
    pub fn fly(&mut self, gem: usize, at: Vec2, label: String, delay: f64, to_crown: bool) {
        self.rises.push((gem % 6, at, get_time() + delay, label, to_crown));
    }

    /// Her line for the last tap, while it shows.
    pub fn said(&self) -> Option<[String; 2]> {
        self.said.as_ref().filter(|(_, at)| get_time() - at < SAID_SECS).map(|(l, _)| l.clone())
    }

    /// The gains in the air: the label in gold with the colour's rune and its light, either rising 70 px off a charm and fading
    /// (a "♡"), or flying into Main's crown, whose spot lights as each lands.
    pub fn rises(&mut self, jw: &Jewels, m: f32) {
        let (now, t) = (get_time(), get_time() as f32);
        self.rises.retain(|r| now - r.2 < RISE_SECS);
        let crown = Mock::new().p(main_screen::CROWN.0, main_screen::CROWN.1);
        for (gem, from, at, label, flies) in self.rises.iter().filter(|r| r.2 <= now).map(|(g, f, a, l, y)| (*g, *f, *a, l, *y)) {
            let u = ((now - at) / RISE_SECS) as f32;
            let p = if flies { from.lerp(crown, u * u) } else { from + vec2(0.0, -70.0 * m * (1.0 - (1.0 - u).powi(2))) };
            let a = if flies { (u * 8.0).min(1.0) * (1.0 - u * u * u) } else { (1.0 - u).min(u * 6.0).clamp(0.0, 1.0) };
            jw.glow(p, 22.0 * m, fade(LIGHT[gem], 0.5 * a));
            text(Style::BigNumber.px(20.0 * m).tint(fade(STAR_GOLD, a)), label, p + vec2(-12.0 * m, 7.0 * m), 0.5);
            jw.draw(gem as u8, p + vec2(12.0 * m, 0.0), 11.0 * m, t, 4600 + gem as u32, Pose { alpha: a, ..Default::default() });
            if flies && u > 0.7 {
                jw.glow(crown, 26.0 * m * (u - 0.7) / 0.3, fade(LIGHT[gem], 1.8 * (1.0 - u)));
            }
        }
    }

    /// Starts or stops typing the new charm's name; on Android that shows or hides the soft keyboard.
    fn type_name(&mut self, on: bool) {
        self.draft.2 = on;
        #[cfg(target_os = "android")]
        macroquad::miniquad::window::show_keyboard(on);
    }

    /// Stops typing (hides the soft keyboard), for any way out of the editor.
    pub fn stop_typing(&mut self) {
        if self.draft.2 {
            self.type_name(false);
        }
    }
}

/// `charms` hung from a garland across the screen at mock y `y` (sag 22, evenly spaced), each 46 below its hook.
/// `look(i)` lights charm `i`, `label(i)` captions it, `count(i)` badges it. The tapped one and its centre, if any.
pub fn row(jw: &Jewels, k: &Mock, y: f32, charms: &[BodyCharm], look: &dyn Fn(usize) -> Lit, label: &dyn Fn(usize) -> String, count: &dyn Fn(usize) -> u32) -> Option<(usize, Vec2)> {
    row_at(jw, k, y, false, charms, look, label, count)
}

/// Where charm `j` of `n` hangs in `row` at mock y `y`, without its sway.
pub fn charm_at(k: &Mock, y: f32, n: usize, j: usize) -> Vec2 {
    garland(k.p(30.0, y), k.p(360.0, y), 22.0 * k.m, 24, 4, k.m)((j as f32 + 0.5) / n as f32) + vec2(0.0, 46.0 * k.m)
}

/// `row`, and with `level` every charm (so every label) hangs at the same height, 46 under the garland's ends.
#[allow(clippy::too_many_arguments)]
pub fn row_at(jw: &Jewels, k: &Mock, y: f32, level: bool, charms: &[BodyCharm], look: &dyn Fn(usize) -> Lit, label: &dyn Fn(usize) -> String, count: &dyn Fn(usize) -> u32) -> Option<(usize, Vec2)> {
    let (m, t) = (k.m, get_time() as f32);
    let gp = garland(k.p(30.0, y), k.p(360.0, y), 22.0 * m, 24, 4, m);
    let mut hit = None;
    for (j, c) in charms.iter().enumerate() {
        let hook = gp((j as f32 + 0.5) / charms.len() as f32);
        let at = hook + vec2((t * 1.1 + j as f32).sin() * 1.5 * m, 46.0 * m);
        let at = if level { vec2(at.x, k.p(0.0, y + 46.0).y) } else { at };
        let l = label(j);
        let locket = BodyLocket::new(at, 24.0 * m, c).hook(hook).lit(look(j)).label(&l).count(count(j));
        // level rows (FocusRun) keep one line at the locket's own width: a second line would hit its "wandered" line
        let locket = if level { locket } else { locket.column(330.0 / charms.len() as f32 * m) };
        if locket.draw(jw).tapped {
            hit = Some((j, at));
        }
    }
    hit
}

/// "your charms" (#301), from Settings: her garland (hold one to move it, drag it off to take it down), the shelf of
/// more charms (a tap hangs it), and a card to write a new one with its mana.
/// `for_list`: opened from FocusSetup's tray, so a charm made here also goes on the break list.
pub fn draw(kit: &Kit, ui: &mut BodyCharmsUi, swish: &mut super::swish::SwishUi, save: &mut Save, for_list: bool) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time());
    let ev = header(jw, &k, "your charms", true, None).then_some(Event::Back);
    text(Style::Label.px(13.0 * m).tint(LABEL), "on your garland", k.p(195.0, 102.0), 0.5);
    let gp = garland(k.p(30.0, 120.0), k.p(360.0, 120.0), 22.0 * m, 24, 4, m);
    let spot = |j: usize| gp((j as f32 + 0.5) / MAX as f32);
    let garland_len = save.body_charms.garland.len();
    // a hold lifts a charm: it follows the finger, and lands on the hook nearest where it lets go, or comes off below
    let held = ui.held;
    let lifted = held.filter(|&(_, at)| now - at > 0.35).map(|(j, _)| j);
    if let Some((j, _)) = held.filter(|_| !sweep::finger_down()) {
        ui.held = None;
        let p = pointer();
        if lifted.is_some() && j < garland_len {
            let g = &mut save.body_charms.garland;
            if p.y > k.p(0.0, 232.0).y {
                if g.len() > 1 {
                    g.remove(j); // shortcut: the last charm stays, so the garland is never bare; ask if she wants it empty
                }
            } else {
                let to = (0..g.len()).min_by(|&a, &b| spot(a).distance(p).total_cmp(&spot(b).distance(p))).unwrap_or(j);
                let c = g.remove(j);
                g.insert(to, c);
            }
            store.write(save);
        }
    }
    for j in 0..MAX {
        let hook = spot(j);
        let at = hook + vec2(0.0, 46.0 * m);
        match save.body_charms.garland.get(j) {
            Some(c) if lifted == Some(j) => _ = BodyLocket::new(pointer(), 22.0 * m, c).lit(Lit::Suggested).label("").draw(jw),
            Some(c) => {
                if BodyLocket::new(at, 22.0 * m, c).hook(hook).column(52.0 * m).lit(Lit::Suggested).draw(jw).tapped {
                    ui.held = Some((j, now));
                }
            }
            None => {
                // an open hook: a dotted string and ring with a "+"
                dotted(&[hook, at - vec2(0.0, 22.0 * m)], 4.0 * m, 0.7 * m, fade(SILVER, 0.4));
                dotted_ring(&(0..40).map(|i| at + Vec2::from_angle(i as f32 * TAU / 40.0) * 22.0 * m).collect::<Vec<_>>(), 5.0 * m, 1.0 * m, fade(SILVER, 0.7));
                text_mid(Style::Heading.px(24.0 * m).tint(SILVER), "+", at, 0.5);
            }
        }
    }
    text(Style::Small.px(11.0 * m).tint(LABEL), "hold one to move it", k.p(195.0, 258.0), 0.5);

    text(Style::SectionLabel.px(13.0 * m).tint(SILVER), "more charms", k.p(40.0, 292.0), 0.0);
    // learned charms show as gold stars below, not on the shelf
    let more: Vec<_> = body_charm::shelf(&save.body_charms.garland).into_iter().filter(|c| save.body_charms.journeys.learned.iter().all(|l| l.name != c.name)).collect();
    let pitch = 358.0 / more.len().max(4) as f32;
    for (j, c) in more.iter().enumerate() {
        let at = k.p(16.0 + (j as f32 + 0.5) * pitch, 330.0);
        if BodyLocket::new(at, 20.0 * m, c).column(pitch * m).draw(jw).tapped {
            hang(save, store, c.clone(), false);
        }
    }

    // charms that became habits (#1085): small gold stars with their names; a tap brings one back onto the garland
    let learned = save.body_charms.journeys.learned.clone();
    if !learned.is_empty() {
        let more = learned.len().saturating_sub(5); // the newest five show; relearning one brings the next into view
        text(Style::Small.px(11.0 * m).tint(LABEL), &if more > 0 { format!("habits now · +{more}") } else { "habits now".into() }, k.p(40.0, 390.0), 0.0);
        for (j, c) in learned.iter().rev().take(5).enumerate() {
            let at = k.p(140.0 + 54.0 * j as f32, 388.0);
            jewel::sparkle(at, 9.0 * m, 0.0, STAR_GOLD);
            text(Style::Small.px(10.0 * m).fit(c.label(), 50.0 * m).tint(STAR_GOLD), c.label(), vec2(at.x, at.y + 15.0 * m), 0.5);
            if control::tap(Rect::new(at.x - 25.0 * m, at.y - 14.0 * m, 50.0 * m, 34.0 * m), None).tapped {
                if save.relearn(&c.name) {
                    store.write(save);
                } else if let Some(why) = hook_blocker(&save.body_charms, c) {
                    why_not(why);
                }
            }
        }
    }

    // a new charm: cream paper, her name for it on a dotted line, its mana, how it looks, and hang it
    let card = k.r(28.0, 410.0, 334.0, 300.0);
    draw_rectangle(card.x, card.y, card.w, card.h, fade(CREAM_PALE, 0.96));
    crate::stage::draw_rectangle_lines(card.x + 5.0 * m, card.y + 5.0 * m, card.w - 10.0 * m, card.h - 10.0 * m, 1.0 * m, fade(PLUM, 0.35));
    text(Style::Heading.px(17.0 * m).tint(PLUM), "a new charm", k.p(195.0, 436.0), 0.5);
    let hint = Style::Small.px(11.0 * m).tint(fade(PLUM, 0.75));
    text(hint, "name it", k.p(52.0, 466.0), 0.0);
    dotted(&[k.p(52.0, 500.0), k.p(338.0, 500.0)], 6.0 * m, 0.6 * m, fade(PLUM, 0.4));
    let (mut name, mut gem, typing, mut glyph, mut part) = ui.draft.clone();
    let pen = Style::Speech.px(18.0 * m).tint(INK);
    if typing && super::create::keys_into(&mut name, &mut ui.repeat, |t| t.chars().count() <= 18 && measure(pen, t) <= 270.0 * m) {
        ui.type_name(false);
    }
    text(pen, &name, k.p(56.0, 494.0), 0.0);
    let caret = k.p(56.0, 494.0) + vec2(measure(pen, &name) + 3.0 * m, 0.0);
    if TextField::new(k.r(44.0, 470.0, 302.0, 34.0), typing, caret, 18.0 * m).ink(INK).draw().tapped {
        ui.type_name(true);
    }
    text(hint, &format!("its {MANA}"), k.p(52.0, 528.0), 0.0);
    for g in 0..6 {
        let pick = if g == gem { State::Selected } else { State::Normal };
        if Locket::new(k.p(70.0 + 40.0 * g as f32, 558.0), 15.0 * m, g).ring(false).state(pick).draw(jw, &|c| jw.draw(g as u8, c, 9.0 * m, now as f32, 4700 + g as u32, Pose::default())).tapped {
            gem = g;
        }
    }
    // when its break list shows it: any time, mornings (5-11) or nights (7pm-2am)
    text(hint, "when", k.p(52.0, 602.0), 0.0);
    let when = [None, Some(Part::Morning), Some(Part::Night)];
    if let Some(i) = Segmented::new(k.r(100.0, 580.0, 240.0, 44.0), &["any time", "morning", "night"], when.iter().position(|w| *w == part).unwrap_or(0)).draw() {
        part = when[i];
    }
    text(hint, "looks like", k.p(52.0, 646.0), 0.0);
    let new = BodyCharm::new(name.trim(), glyph, gem as u8).at(part);
    _ = BodyLocket::new(k.p(80.0, 672.0), 22.0 * m, &new).lit(Lit::Suggested).label("").draw(jw);
    text(Style::Label.px(13.0 * m).tint(PLUM), "hang it", k.p(226.0, 676.0), 0.5);
    if Locket::new(k.p(286.0, 670.0), 26.0 * m, 0).ring(false).draw(jw, &|c| icon::draw(Icon::Tick, c, 22.0 * m, WHITE)).tapped && hang(save, store, new, for_list) {
        name.clear();
        (glyph, part) = (Glyph::Initial, None);
        ui.type_name(false);
    }
    // every icon on the tray below, a row to swipe; a tap picks one
    let none = Rect::new(0.0, 0.0, 0.0, 0.0);
    let pick = swish::tray(swish, jw, &k, 23, body_charm::ALL.len(), none, &|_| false, &|i, c, a, _| {
        if a > 0.0 {
            let on = body_charm::ALL[i] == glyph;
            if on {
                jw.glow(c, 34.0 * m, fade(WHITE, 0.5));
            }
            _ = BodyLocket::new(c, 22.0 * m, &BodyCharm::new("", body_charm::ALL[i], gem as u8)).lit(Lit::Suggested).draw(jw);
        }
    });
    glyph = pick.map_or(glyph, |i| body_charm::ALL[i]);
    (ui.draft.0, ui.draft.1, ui.draft.3, ui.draft.4) = (name, gem, glyph, part);
    ev
}

/// Why `c` can't take a hook now: the garland is full first, else the hook is saved for her journey.
fn hook_blocker(b: &body_charm::BodyCharms, c: &BodyCharm) -> Option<&'static str> {
    if b.garland.len() >= MAX {
        Some(FULL)
    } else {
        b.saved_hook(c).then_some(SAVED)
    }
}

/// Hangs `c` on the first open hook (and on the break list when `list`) and saves, or says why it can't.
fn hang(save: &mut Save, store: &crate::store::Store, c: BodyCharm, list: bool) -> bool {
    let why = if let Some(why) = hook_blocker(&save.body_charms, &c) {
        Some(why)
    } else if c.name.trim().is_empty() {
        Some("name it first~")
    } else if save.body_charms.garland.iter().any(|g| g.name == c.name) {
        Some("it's already on your garland!")
    } else {
        None
    };
    if let Some(why) = why {
        why_not(why);
        return false;
    }
    if !save.body_charms.make(c, list) {
        return false;
    }
    save.sync_shelf();
    store.write(save);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_garland_says_full_before_saved() {
        let mut b = body_charm::BodyCharms::default();
        let c = BodyCharm::new("x", Glyph::Initial, 0);
        b.garland = body_charm::shelf(&[]).into_iter().take(MAX).collect();
        assert!(b.saved_hook(&c), "the journey saves the hook too");
        assert_eq!(hook_blocker(&b, &c), Some(FULL));
    }

    #[test]
    fn her_line_names_the_mana_it_paid() {
        let d = body_charm::defaults();
        assert_eq!(cheer(&d[0], true), ["nice sip!".to_string(), format!("+1 sky {MANA}")]);
        assert_eq!(cheer(&BodyCharm::new("take my meds", Glyph::Initial, 0), true)[0], "yay, take my meds!");
        assert_eq!(cheer(&d[0], false)[1], "♡");
    }
}
