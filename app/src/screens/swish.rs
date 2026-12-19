//! The swish tray the House rooms share (#851, #852), on #656's pattern: items on a shelf along the bottom; press one
//! and swish up to lift it (`feed::carry_step`), let go over the target to use it, anywhere else and it floats home.
//! A tap uses it too. Desktop testing (numeric SIGILS_BANK only): SIGILS_SWISH="i@t" uses item i t seconds in.
use crate::dev::dev;
use super::*;
use crate::ui::light::{ease, light};
use std::f32::consts::PI;

#[derive(Clone, Copy)]
struct Carry {
    i: usize,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}

/// The tray's own state, owned by main and handed in each frame (#1722). Every room's tray shares it: only one is up at a time.
#[derive(Default)]
pub struct SwishUi {
    carry: Option<Carry>,
    /// A lifted item let go off the target: (item, where, when), floating home.
    home: Option<(usize, Vec2, f64)>,
    /// SIGILS_SWISH's item has been used.
    swished: bool,
    /// The tray's swipe row.
    pub(super) row: super::parts::ShelfState,
}

/// SIGILS_SWISH's item, once its second has come.
fn scripted(ui: &mut SwishUi) -> Option<usize> {
    static SIM: std::sync::OnceLock<Option<(usize, f64)>> = std::sync::OnceLock::new();
    let (i, t) = (*SIM.get_or_init(|| {
        let v = dev().swish.clone().filter(|_| crate::store::test_bank().is_some())?;
        let (i, t) = v.split_once('@')?;
        Some((i.parse().ok()?, t.parse().ok()?))
    }))?;
    (get_time() > t && !std::mem::replace(&mut ui.swished, true)).then_some(i)
}

/// The tray: `n` items drawn by `item(i, centre, scale or alpha, held)`; `lift(i)` says whether item i can be carried
/// (one that can't still answers a tap). `key` keeps the shelf's page. Returns the item used this frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn tray(ui: &mut SwishUi, jw: &Jewels, k: &Mock, key: u8, n: usize, target: Rect, lift: &dyn Fn(usize) -> bool, item: &dyn Fn(usize, Vec2, f32, bool)) -> Option<usize> {
    tray_at(ui, jw, k, key, n, k.r(9.0, 708.0, 372.0, 120.0), target, false, lift, item).map(|u| u.0)
}

/// Where the lifted item is this frame, for a place to light up under it.
pub(super) fn held(ui: &SwishUi, m: f32) -> Option<Vec2> {
    ui.carry.filter(|d| d.lifted).map(|d| d.at - vec2(0.0, 34.0 * m))
}

/// Sends item `i` floating home from `from`, for a use that was refused.
pub(super) fn float_home(ui: &mut SwishUi, i: usize, from: Vec2) {
    ui.home = Some((i, from, get_time()));
}

/// `tray` on a shelf of `area`, returning (item, where it was used from, lifted). With `any`, a lifted item let go anywhere is used (#656
/// plants wherever it is let go); without, only over `target`, and anywhere else it floats home.
#[allow(clippy::too_many_arguments)]
pub(super) fn tray_at(ui: &mut SwishUi, jw: &Jewels, k: &Mock, key: u8, n: usize, area: Rect, target: Rect, any: bool, lift: &dyn Fn(usize) -> bool, item: &dyn Fn(usize, Vec2, f32, bool)) -> Option<(usize, Vec2, bool)> {
    let m = k.m;
    // Leave room for the two-line outfit captions above the rail and the page beads below it.
    let rail_y = area.bottom() - 6.0 * m;
    light(&[vec2(area.x + 15.0 * m, rail_y), vec2(area.right() - 15.0 * m, rail_y)], 1.0, SILVER, 0.35, m);
    tray_rows(ui, jw, k, key, n, area, target, any, 1, (area.y + 44.0 * m, 0.0, 78.0 * m), lift, item, 0)
}

/// `tray_at`'s items on `rows` rows (item i in column i / rows, row i % rows), the top row at `y`: `(y, row gap, column pitch)`.
/// With more than one row it draws no page beads, so a panel can hold it. The columns scroll sideways.
#[allow(clippy::too_many_arguments)]
pub(super) fn tray_rows(ui: &mut SwishUi, jw: &Jewels, k: &Mock, key: u8, n: usize, area: Rect, target: Rect, any: bool, rows: usize, (y, gap, pitch): (f32, f32, f32), lift: &dyn Fn(usize) -> bool, item: &dyn Fn(usize, Vec2, f32, bool), follow: usize) -> Option<(usize, Vec2, bool)> {
    let m = k.m;
    let at = |shelf: &super::parts::Shelf, i: usize| vec2(shelf.x(i / rows), y + (i % rows) as f32 * gap);
    let shelf = super::parts::shelf(&mut ui.row, key, area, n.div_ceil(rows), pitch, follow / rows);
    shelf.clip();
    let (press, down, pos, made_up) = super::feed::hand(k);
    let mut carry = ui.carry.filter(|d| d.i < n);
    let home = ui.home;
    if let Some((i, ..)) = home.filter(|h| h.0 < n) {
        shelf.turn_to(&mut ui.row, i / rows);
    }
    let away = carry.filter(|d| d.lifted).map(|d| d.i).or(home.map(|h| h.0));
    let mut used = None;
    
    for i in 0..n {
        if !shelf.shown(i / rows) {
            continue;
        }
        let c = at(&shelf, i);
        item(i, c, if away == Some(i) { 0.0 } else { 1.0 }, false);
        let hit = if rows == 1 { Rect::new(c.x - 34.0 * m, c.y - 36.0 * m, 68.0 * m, 76.0 * m) } else { Rect::new(c.x - 34.0 * m, c.y - gap / 2.0, 68.0 * m, gap) };
        // a made-up press (SIGILS_CARRY) starts on the first item
        if press && carry.is_none() && (if made_up { i == 0 } else { hit.contains(pos) && area.contains(pos) }) {
            let from = if made_up { c } else { pos };
            carry = Some(Carry { i, from, at: from, lifted: false });
        }
        if shelf.tapped(hit) {
            used = Some((i, c, false));
        }
    }
    shelf.unclip();
    if rows == 1 {
        shelf.dots(jw, area.center().x, area.bottom() + 2.0 * m, m, get_time() as f32);
    }
    if let Some((i, from, t0)) = home {
        let u = ((get_time() - t0) / super::feed::FLOAT_HOME).min(1.0) as f32;
        if u >= 1.0 {
            ui.home = None;
        } else {
            item(i, from.lerp(at(&shelf, i), ease(u)) - vec2(0.0, 30.0 * m * (u * PI).sin()), 1.0, true);
        }
    }
    if let Some(mut d) = carry {
        if down {
            d.at = pos;
        }
        match super::feed::carry_cone(pos - d.from, m, if any { 0.5 } else { 1.0 }).filter(|_| !d.lifted && down) {
            Some(true) if lift(d.i) => {
                d.lifted = true;
                super::parts::shelf_cancel(&mut ui.row);
            }
            Some(_) => carry = None,
            None => {}
        }
        let held = d.at - vec2(0.0, 34.0 * m);
        let on = d.lifted && target.contains(held);
        let over = on || d.lifted && any;
        if carry.is_some() && d.lifted {
            jw.glow(target.center(), target.w * 0.6, fade(BUTTER, if on || any { 0.4 } else { 0.14 }));
            item(d.i, held, 1.35, true);
        }
        carry = carry.map(|_| d);
        if carry.is_some() && !down {
            carry = None;
            if over {
                used = Some((d.i, held, true));
            } else if d.lifted {
                ui.home = Some((d.i, held, get_time()));
            }
        }
    }
    ui.carry = carry;
    used.or_else(|| scripted(ui).map(|i| (i, at(&shelf, i), false))).filter(|u| u.0 < n)
}
