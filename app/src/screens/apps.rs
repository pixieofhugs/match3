//! "Distraction apps" (`design/ui/screens/Apps.png`): the block-list, or in deep mode (#899) the allow-list, under a
//! gentle | deep pill. Switch an app off, remove it, or add one from the apps recently in front (`recent`, read
//! from the usage log when the screen opens).
use super::*;
use coven_meta::{wander::App, Save};
use crate::ui::local::Local;
use std::collections::HashMap;

/// How far the lists are scrolled, in mockup px, and the pointer's last y while dragging them.
static SCROLL: Local<(f32, Option<f32>)> = Local::new((0.0, None));
/// The scrolling area, in mockup px: under the pill and above the pinned footer line.
const TOP: f32 = 120.0;
const BOT: f32 = 760.0;

/// Start the next visit at the top.
pub fn leave() {
    SCROLL.set((0.0, None));
}

/// Whether screen y `y` is inside the scrolling list band.
fn in_list(k: &Mock, y: f32) -> bool {
    (k.p(0.0, TOP).y..k.p(0.0, BOT).y).contains(&y)
}

/// A tap on `r` (a row at mock y `ry`) that waits for the lift and began inside the list: a press on the pill or the
/// footer never reaches a half-hidden row. A press resting long enough to be a hold still counts, so a slow tap acts.
fn tap(k: &Mock, r: Rect, ry: f32) -> bool {
    let began = control::press_origin().is_some_and(|p| in_list(k, p.y));
    began && (TOP..BOT).contains(&(ry + 23.0)) && {
        let h = control::hold_or_tap(r);
        h.tapped || h.held
    }
}

/// How far `kept` + `recent` rows can scroll, in mock px: the last row's bottom ends above `BOT`.
fn scroll_max(kept: usize, recent: usize) -> f32 {
    let mut bottom = 150.0 + kept as f32 * 46.0 + 22.0;
    if recent > 0 {
        bottom += 25.0 + recent as f32 * 46.0;
    }
    (bottom + 20.0 - BOT).max(0.0)
}

/// The page's colour over `[y0, y1]` mock px, going from opacity `a0` to `a1`.
fn veil(k: &Mock, y0: f32, y1: f32, a0: f32, a1: f32) {
    const N: usize = 8;
    let (top, h) = (k.p(0.0, y0).y, (k.p(0.0, y1).y - k.p(0.0, y0).y) / N as f32);
    for i in 0..N {
        let a = a0 + (a1 - a0) * (i as f32 + 0.5) / N as f32;
        draw_rectangle(0.0, top + i as f32 * h, screen_width(), h + 1.0, fade(NIGHT, a));
    }
}

/// True when the list changed, so the save needs writing.
pub fn draw(save: &mut Save, recent: &[String], labels: &HashMap<String, String>, jw: &Jewels) -> (Option<Event>, bool) {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let deep = save.deep;
    let ev = header(jw, &k, if deep { "allowed apps" } else { "distraction apps" }, true, None).then_some(Event::Back);
    let mut changed = false;
    if let Some(d) = control::two_way(&k, 195.0, 100.0, ["gentle", "deep"], deep) {
        super::focus_setup::set_deep(save, d);
        changed = true;
    }
    let apps = if save.deep { &mut save.allow } else { &mut save.apps };

    // everything under the pill is one column, scrolled by wheel or drag
    let add: Vec<&String> = recent.iter().filter(|p| !apps.iter().any(|a| &a.pkg == *p)).collect();
    let max = scroll_max(apps.len(), add.len());
    let (mut scroll, mut drag) = SCROLL.get();
    scroll -= mouse_wheel().1.clamp(-1.0, 1.0) * 40.0;
    let pointer = mouse_position().1;
    if is_mouse_button_pressed(MouseButton::Left) {
        drag = in_list(&k, pointer).then_some(pointer);
    }
    if let (Some(last), true) = (drag, is_mouse_button_down(MouseButton::Left)) {
        scroll += (last - pointer) / m;
        drag = Some(pointer);
    } else {
        drag = None;
    }
    scroll = scroll.clamp(0.0, max);
    SCROLL.set((scroll, drag));
    // a panel as far as it shows
    let panel = |y: f32, h: f32, calm: bool| {
        let (t, b) = (y.max(TOP - 9.0), (y + h).min(BOT + 46.0));
        if b > t {
            let r = k.r(16.0, t, 358.0, b - t);
            if calm { sv_calm(r, 18.0 * m, m) } else { sv(r, 18.0 * m, m) }
        }
    };

    let row = |i: usize, y0: f32| (y0 + i as f32 * 46.0, k.p(0.0, y0 + i as f32 * 46.0 + 28.0).y);
    // long names shrink to fit beside the switch; the package name when the phone gave no label
    let label = |p: &str, y: f32| {
        let s = &name(p, labels);
        text(Style::Body.fit(s, 222.0 * m), s, vec2(k.p(30.0, 0.0).x, y), 0.0)
    };
    // a section title as in Settings: a small gem, then the words
    let head = |gem: u8, title: &str, y: f32| {
        jw.draw(gem, k.p(28.0, y + 8.0), 5.0 * m, now, 4800 + gem as u32, Pose::default());
        text(Style::SectionLabel.px(13.0 * m).tint(SILVER), title, vec2(k.p(38.0, 0.0).x, k.p(0.0, y + 13.0).y), 0.0);
    };
    let mut y0 = 150.0 - scroll;
    if !apps.is_empty() {
        head(4, if deep { "Only these keep you paid" } else { "While you focus" }, y0 - 25.0);
        panel(y0, apps.len() as f32 * 46.0, false);
    }
    let mut gone = None;
    for (i, a) in apps.iter_mut().enumerate() {
        let (ry, ty) = row(i, y0);
        if ry + 46.0 < TOP || ry > BOT {
            continue;
        }
        if i > 0 {
            dotted(&[k.p(20.0, ry), k.p(370.0, ry)], 4.0 * m, 0.6 * m, fade(SILVER, 0.3));
        }
        label(&a.pkg, ty);
        // a gem socket you light: a lit sky gem keeps the app out of your focus
        let gc = k.p(290.0, ry + 23.0);
        let sw = Rect::new(gc.x - 16.0 * m, gc.y - 16.0 * m, 32.0 * m, 32.0 * m);
        Toggle::glow(jw, gc, 14.0 * m, a.on, Gem::SKY, i as f32);
        draw_circle(gc.x, gc.y, 14.0 * m, Toggle::face(a.on, Gem::SKY));

        draw_circle_lines(gc.x, gc.y, 14.0 * m, 1.6 * m, fade(SILVER, if a.on { 1.0 } else { 0.45 }));
        jw.draw(4, gc, 7.0 * m, now, 4900 + i as u32, Pose { alpha: if a.on { 1.0 } else { 0.3 }, ..Default::default() });
        icon::draw(Icon::Close, k.p(344.0, ry + 23.0), 16.0 * m, LABEL);
        if tap(&k, grow(sw, 8.0 * m), ry) && !changed {
            a.on = !a.on;
            changed = true;
        } else if tap(&k, k.r(322.0, ry, 52.0, 46.0), ry) {
            gone = Some(i);
        }
    }
    if let Some(i) = gone {
        apps.remove(i);
        changed = true;
    }

    y0 += apps.len() as f32 * 46.0 + 22.0;
    if !add.is_empty() {
        head(5, "Recently used", y0);
        y0 += 25.0;
        panel(y0, add.len() as f32 * 46.0, !apps.is_empty());
    }
    for (i, p) in add.into_iter().enumerate() {
        let (ry, ty) = row(i, y0);
        if ry + 46.0 < TOP || ry > BOT {
            continue;
        }
        if i > 0 {
            dotted(&[k.p(20.0, ry), k.p(370.0, ry)], 4.0 * m, 0.6 * m, fade(SILVER, 0.3));
        }
        label(p, ty);
        text(Style::Body.px(14.0 * m).tint(BLUSH), "+ add", vec2(k.p(360.0, 0.0).x, ty), 1.0);
        if tap(&k, k.r(16.0, ry, 358.0, 46.0), ry) && !changed {
            apps.push(App { pkg: p.clone(), on: true });
            changed = true;
        }
    }
    // the page's colour over the list's ends, so no row text sits under the pill or the footer line
    veil(&k, 111.0, TOP, 1.0, 1.0);
    veil(&k, TOP, TOP + 20.0, (scroll / 20.0).min(1.0), 0.0);
    veil(&k, BOT - 40.0, BOT, 0.0, ((max - scroll) / 20.0).clamp(0.0, 1.0));
    veil(&k, BOT, BOT + 46.0, 1.0, 1.0);
    text(Style::Body.px(15.0 * m).tint(BLUSH), if deep { "everything else waits till you're done" } else { "every other minute is still yours to keep" }, vec2(k.p(195.0, 0.0).x, k.p(0.0, 790.0).y), 0.5);
    (ev, changed)
}

/// An app's name: the phone's label, else `nice_name`.
pub fn name(pkg: &str, labels: &HashMap<String, String>) -> String {
    labels.get(pkg).cloned().unwrap_or_else(|| nice_name(pkg))
}

/// A readable name when the phone gives no label: the package's last part that isn't filler, capitalised
/// ("com.reddit.frontpage" → "Reddit").
fn nice_name(pkg: &str) -> String {
    const FILLER: [&str; 8] = ["com", "org", "tv", "dev", "android", "mobile", "frontpage", "app"];
    if pkg == "dev.jdtech.jellyfin" {
        return "Findroid".into(); // its package reads as Jellyfin, the other client in the seed list
    }
    let part = pkg.split('.').rev().find(|p| !FILLER.contains(p)).unwrap_or(pkg);
    let mut c = part.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn package_names_read_as_names() {
        let _serial = crate::ui::local::serial();
        assert_eq!(super::nice_name("com.reddit.frontpage"), "Reddit");
        assert_eq!(super::nice_name("com.google.android.youtube"), "Youtube");
        assert_eq!(super::nice_name("org.jellyfin.mobile"), "Jellyfin");
        assert_eq!(super::nice_name("dev.jdtech.jellyfin"), "Findroid");
        assert_eq!(super::nice_name("com.android.app"), "Com.android.app"); // all filler: the package as it is
    }

    #[test]
    fn only_presses_inside_the_list_reach_a_row() {
        let _serial = crate::ui::local::serial();
        let k = crate::ui::frame::Mock { o: macroquad::math::vec2(0.0, 10.0), m: 2.0 };
        assert!(!super::in_list(&k, 10.0 + 110.0 * 2.0)); // the pill's lower half, over a half-hidden row
        assert!(super::in_list(&k, 10.0 + 400.0 * 2.0));
        assert!(!super::in_list(&k, 10.0 + 780.0 * 2.0)); // the pinned footer
    }

    #[test]
    fn a_press_outside_the_list_never_taps_a_row() {
        let _serial = crate::ui::local::serial();
        let k = crate::ui::frame::Mock { o: macroquad::math::vec2(0.0, 10.0), m: 2.0 };
        let row = macroquad::math::Rect::new(0.0, 0.0, 800.0, 2000.0); // under every press below, so only the origin check can refuse
        let press = |y: f32| {
            crate::ui::control::hold_frame(macroquad::math::vec2(100.0, 10.0 + y * 2.0), true, false, 0.0, 2.0);
            super::tap(&k, row, 300.0)
        };
        assert!(!press(110.0)); // over the pill
        assert!(!press(780.0)); // over the footer
    }

    #[test]
    fn the_last_row_scrolls_clear_of_the_footer() {
        let _serial = crate::ui::local::serial();
        assert_eq!(super::scroll_max(3, 0), 0.0); // short lists don't scroll
        for (kept, recent) in [(10, 0), (10, 6), (0, 20)] {
            let bottom = 150.0 + kept as f32 * 46.0 + 22.0 + if recent > 0 { 25.0 + recent as f32 * 46.0 } else { 0.0 };
            assert!(bottom - super::scroll_max(kept, recent) < super::BOT);
        }
    }

    #[test]
    fn a_label_wins_over_the_package_name() {
        let _serial = crate::ui::local::serial();
        let l = std::collections::HashMap::from([("com.reddit.frontpage".to_string(), "Reddit!".to_string())]);
        assert_eq!(super::name("com.reddit.frontpage", &l), "Reddit!");
        assert_eq!(super::name("org.jellyfin.mobile", &l), "Jellyfin");
    }
}
