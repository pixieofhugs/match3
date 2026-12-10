//! "Distraction apps": the block-list (no mockup; Settings' rows). Switch an app off, remove it,
//! or add one from the apps recently in front (`recent`, read from the usage log when the screen opens).
use super::*;
use coven_meta::wander::App;

/// True when the list changed, so the save needs writing.
pub fn draw(apps: &mut Vec<App>, recent: &[String], jw: &Jewels) -> (Option<Event>, bool) {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let ev = header(&k, "Distraction apps").then_some(Event::Back);
    text_a(BODY, "minutes with one of these in front don't pay", k.p(16.0, 0.0).x, k.p(0.0, 96.0).y, 13.0 * m, LBL, 0.0);
    let mut changed = false;

    let row = |i: usize, y0: f32| (y0 + i as f32 * 46.0, k.p(0.0, y0 + i as f32 * 46.0 + 28.0).y);
    // long package names shrink to fit beside the switch
    let label = |s: &str, y: f32| text_a(BODY, s, k.p(30.0, 0.0).x, y, (14.0 * m).min(222.0 * m * 14.0 / text_w(BODY, s, 14.0).max(1.0)), SV, 0.0);
    let mut y0 = 112.0;
    if !apps.is_empty() {
        sv(k.r(16.0, y0, 358.0, apps.len() as f32 * 46.0), 18.0 * m, m);
        twinkle(jw, k.p(374.0, y0), 20.0 * m, now, 0.0);
    }
    let mut gone = None;
    for (i, a) in apps.iter_mut().enumerate() {
        let (ry, ty) = row(i, y0);
        if i > 0 {
            dotted(&[k.p(20.0, ry), k.p(370.0, ry)], 4.0 * m, 0.6 * m, fade(SV, 0.3));
        }
        label(&a.pkg, ty);
        let sw = k.r(262.0, ry + 9.0, 50.0, 28.0);
        switch(sw, a.on, m);
        text_in(BODY, "×", k.p(344.0, 0.0).x, ty, 22.0 * m, LBL);
        if tapped(grow(sw, 8.0 * m)) {
            a.on = !a.on;
            changed = true;
        } else if tapped(k.r(322.0, ry, 52.0, 46.0)) {
            gone = Some(i);
        }
    }
    if let Some(i) = gone {
        apps.remove(i);
        changed = true;
    }

    // shortcut: no scrolling, so only as many recent apps as fit; add one when the list grows past that
    y0 += apps.len() as f32 * 46.0 + 22.0;
    let add: Vec<&String> = recent.iter().filter(|p| !apps.iter().any(|a| &a.pkg == *p)).take(((780.0 - y0 - 25.0) / 46.0).max(0.0) as usize).collect();
    if !add.is_empty() {
        text_a(DECO, "Recently used", k.p(28.0, 0.0).x, k.p(0.0, y0 + 13.0).y, 13.0 * m, SV, 0.0);
        y0 += 25.0;
        sv(k.r(16.0, y0, 358.0, add.len() as f32 * 46.0), 18.0 * m, m);
    }
    for (i, p) in add.into_iter().enumerate() {
        let (ry, ty) = row(i, y0);
        if i > 0 {
            dotted(&[k.p(20.0, ry), k.p(370.0, ry)], 4.0 * m, 0.6 * m, fade(SV, 0.3));
        }
        label(p, ty);
        text_a(BODY, "+ add", k.p(360.0, 0.0).x, ty, 14.0 * m, BLUSH, 1.0);
        if tapped(k.r(16.0, ry, 358.0, 46.0)) && !changed {
            apps.push(App { pkg: p.clone(), on: true });
            changed = true;
        }
    }
    (ev, changed)
}
