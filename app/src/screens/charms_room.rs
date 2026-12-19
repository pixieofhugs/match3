//! The moth cart's charms room (#1382, part of #1256): "this week", a garland with three hooks, each holding a small
//! bundle of one satchel charm (`shop::week_stock`, `shop::BUNDLES`). A bought hook stays empty with a sleeping moon until
//! Monday; the charms fly into the satchel locket. It lives only in the cart: no loss screen or level ever offers it.
use super::*;
use crate::ui::frame::{outline, rrect_fill, rrect_points};
use crate::ui::icon::{self, Icon, Phase};
use crate::ui::light::{ease, light};
use coven_meta::shop::{self, Lack};
use coven_meta::Save;
use crate::frame::Kit;

/// The screen's own state, owned by main and handed in each frame (#1722).
#[derive(Default)]
pub struct CharmsRoomUi {
    /// The hook lit for buying.
    pick: usize,
    /// The last buy still flying to the satchel: (when, item, from).
    fly: Option<(f64, usize, Vec2)>,
}

const FLY_S: f32 = 0.9;
const CARD: (f32, f32, f32) = (92.0, 134.0, 323.0);
const SATCHEL: (f32, f32) = (338.0, 639.0);

/// The hook the plate is lit for: her pick, or the first one still hanging.
fn lit_hook(ui: &CharmsRoomUi, save: &Save, day: u64, hooks: usize) -> Option<usize> {
    let open = |h: &usize| *h < hooks && !save.hook_bought(day, *h);
    Some(ui.pick).filter(open).or_else(|| (0..hooks).find(open))
}

/// Hook `hook` of `hooks`, centred on the garland 110 apart (mock px).
fn hook_x(hook: usize, hooks: usize) -> f32 {
    195.0 + 110.0 * (hook as f32 - (hooks as f32 - 1.0) / 2.0)
}

/// Where each of `count` small charms sits on a card, relative to its middle (mock px).
const FAN: [(f32, f32); 3] = [(-15.0, -12.0), (15.0, -4.0), (-2.0, 16.0)];

pub fn draw(ui: &mut CharmsRoomUi, jars: &mut super::jars::JarsUi, kit: &Kit, k: &Mock, save: &mut Save, day: u64, back: bool) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let (m, now) = (k.m, get_time());
    let stock = shop::week_stock(shop::week_no(day), &save.satchel.unlocked);
    let lit = lit_hook(ui, save, day, stock.len());
    text(Style::Heading.px(30.0 * m).tint(WHITE), "this week", k.p(195.0, 190.0), 0.5);
    let sag = |x: f32| 260.0 - 30.0 * ((x - 195.0) / 180.0).powi(2);
    let garland: Vec<Vec2> = (0..=24).map(|i| 15.0 + 360.0 * i as f32 / 24.0).map(|x| k.p(x, sag(x))).collect();
    light(&garland, 1.0, SILVER_PALE, 0.9, m);
    for (hook, &item) in stock.iter().enumerate() {
        let (x, bought) = (hook_x(hook, stock.len()), save.hook_bought(day, hook));
        let (w, h, top) = CARD;
        let card = k.r(x - w / 2.0, top, w, h);
        light(&[k.p(x, sag(x)), k.p(x, top)], 1.0, SILVER, 0.6, m);
        if bought {
            // empty: a crescent moon asleep on the thread until Monday
            icon::draw(Icon::Moon(Phase::CRESCENT), k.p(x, top + 23.0 + 2.0 * (now as f32 * 1.1 + x).sin()), 40.0 * m, MOON_GLOW);
            continue;
        }
        let on = lit == Some(hook);
        if on {
            jw.glow(card.center(), 80.0 * m, fade(PINK, 0.25));
        }
        let rim = rrect_points(card, 14.0 * m);
        rrect_fill(card, 14.0 * m, |_| fade(NIGHT_FACE, 0.85));
        outline(&rim, 2.0 * m, if on { PINK } else { SILVER_PALE });
        let (count, price) = shop::BUNDLES[item];
        for &(dx, dy) in FAN.iter().take(count as usize) {
            jw.item(item, card.center() + vec2(dx, dy - 10.0) * m, 17.0 * m, now as f32);
        }
        text(Style::Label.px(15.0 * m).tint(CREAM), &format!("\u{d7}{count}"), vec2(card.right() - 10.0 * m, card.y + 17.0 * m), 1.0);
        let pen = Style::Body.px(15.0 * m).tint(if on { WHITE } else { CREAM });
        let num = price.to_string();
        let (shard, gap) = (pen.size * 0.42, pen.size * 0.35);
        let left = card.center().x - (2.0 * shard + gap + measure(pen, &num)) / 2.0;
        let y = card.bottom() - 20.0 * m;
        icon::shard(vec2(left + shard, y), shard, false, 1.0);
        text_mid(pen, &num, vec2(left + 2.0 * shard + gap, y), 0.0);
        if control::tap(card, None).tapped {
            ui.pick = hook;
        }
    }
    text(Style::Handwriting.px(13.0 * m).tint(LABEL), "the shelf fills again each monday", k.p(195.0, 555.0), 0.5);
    let locket = k.p(SATCHEL.0, SATCHEL.1);
    let pouch = |c: Vec2| {
        let p = |x: f32, y: f32| c + vec2(x, y) * m;
        crate::ui::light::ring(p(0.0, -8.0), 5.0 * m, 1.5 * m, SILVER_PALE);
        for (a, b) in [((-10.0, -4.0), (10.0, -4.0)), ((10.0, -4.0), (12.0, 9.0)), ((12.0, 9.0), (-12.0, 9.0)), ((-12.0, 9.0), (-10.0, -4.0))] {
            crate::ui::light::line(p(a.0, a.1), p(b.0, b.1), 1.6 * m, SILVER_PALE);
        }
        icon::shard(p(0.0, 3.0), 3.5 * m, false, 1.0);
    };
    Locket::new(locket, 25.0 * m, Gem::VIOLET).label("satchel").draw(jw, &pouch);
    if let Some((t0, item, from)) = ui.fly {
        let t = (now - t0) as f32 / FLY_S;
        if t < 1.0 {
            let e = ease(t);
            let at = from.lerp(locket, e) - vec2(0.0, (e * std::f32::consts::PI).sin() * 70.0 * m);
            jw.item(item, at, (26.0 - 10.0 * e) * m, now as f32);
        } else {
            ui.fly = None;
        }
    }
    if let Some(hook) = lit {
        let price = shop::BUNDLES[stock[hook]].1;
        let plate = k.r(19.0, 729.0, 352.0, 60.0);
        if Plate::new(plate, &format!("light it \u{b7} {price}"), Gem::SUN).draw(jw).tapped {
            match save.buy_hook(day, hook) {
                Err(Lack::Short(_)) => jars.open("short"), // the way to more starshine (#1433)
                Ok(item) => {
                    ui.fly = Some((now, item, k.p(hook_x(hook, stock.len()), CARD.2 + CARD.1 / 2.0)));
                    store.write(save);
                }
                Err(_) => {}
            }
        }
    }
    back.then_some(Event::Back)
}
