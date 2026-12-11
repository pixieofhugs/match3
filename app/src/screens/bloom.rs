//! "Bloom": a bloomed bud's reveal. Blooms still to be revealed come first, in pot order; otherwise it shows the pot
//! tapped on Main. A rare seed (dewy and up) is revealed first as a glowing packet. Harvest goes on to Feed; keep is for shimmers.
use super::*;
use crate::plants::{Plants, Stage, CRYSTALS};
use crate::store::Store;
use coven_meta::garden::{Bud, Rarity};
use coven_meta::Save;

const KINDS: [&str; 5] = ["veggie", "fruit", "mushroom", "flower", "carnivorous plant"];
const LINES: [&str; 4] = ["\u{201c}it grew! can I taste it?\u{201d}", "\u{201c}look how pretty it is!\u{201d}", "\u{201c}you grew this with your focus!\u{201d}", "\u{201c}it smells like starlight\u{201d}"];

/// The shimmer: a soft glow and four sparkles circling `c`, `r` out. Drawn over a shimmer bloom anywhere it shows.
pub fn shimmer(jw: &Jewels, c: Vec2, r: f32, now: f32) {
    jw.glow(c, r * 1.6, Color::new(1.0, 0.95, 0.75, 0.35 + 0.1 * (now * 2.0).sin()));
    for i in 0..4 {
        let a = now * 0.7 + i as f32 * TAU / 4.0;
        twinkle(jw, c + vec2(a.cos(), a.sin() * 0.8) * r, r * (0.45 + 0.15 * (i % 2) as f32), now, i as f32 * 0.65);
    }
}

/// `pick` is (the pot tapped on Main, the rare packet opened), kept by the caller.
pub fn draw(pick: &mut (usize, bool), save: &mut Save, store: &Store, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let g = &save.garden;
    let at = g.blooms.iter().position(|b| !b.seen).or_else(|| g.blooms.iter().position(|b| b.pot == pick.0));
    let Some((at, b, bud)) = at.and_then(|i| Some((i, g.blooms[i], g.pots[g.blooms[i].pot]?))) else { return empty(&save.garden, jw) };
    let species = match bud {
        Bud::Plant(s) => Some(s),
        Bud::Crystal(_) => None,
    };
    let rarity = species.map_or(Rarity::Common, |s| s.rarity());
    rays(k.p(195.0, 330.0), 40.0 * m, 320.0 * m, now);

    // a rare seed's own reveal: the packet glows in its rarity's gem, then opens on the bloom
    if !b.seen && rarity != Rarity::Common && !pick.1 {
        let gem = super::pot_sheet::RARITY_GEM[rarity as usize];
        heading(&format!("a {} seed!", rarity.name().to_lowercase()), vec2(cx, y(100.0)), 32.0 * m, 0.5);
        let c = k.p(195.0, 340.0);
        let pulse = 1.0 + 0.04 * (now * 3.0).sin();
        jw.glow(c, 190.0 * m * pulse, fade(jewel::GEMS[gem as usize], 0.45));
        packet(jw, c, 1.9 * m * pulse, gem, now);
        twinkle(jw, k.p(100.0, 240.0), 30.0 * m, now, 0.0);
        twinkle(jw, k.p(300.0, 470.0), 22.0 * m, now, 0.9);
        // the packet is sealed: break the seal, as on Focus done
        if super::focus_done::wax_seal(jw, k.p(195.0, 560.0), 28.0 * m, None, now, m) || tapped(k.r(115.0, 220.0, 160.0, 240.0)) {
            pick.1 = true;
            sfx::play("bloom-reveal");
        }
        return None;
    }


    let title = match bud {
        Bud::Plant(s) => s.name().to_string(),
        Bud::Crystal(c) => CRYSTALS[c as usize].to_string(),
    };
    let title: String = title.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ");
    heading(&title, vec2(cx, y(84.0)), 34.0 * m, 0.5);
    let kind = match species {
        Some(s) => format!("{} \u{b7} {}", rarity.name(), KINDS[s.info().1 as usize]),
        None => "magic crystal".to_string(),
    };
    text_in(BODY, &kind, cx, y(112.0), 13.0 * m, LBL);

    // the hero: it grew on a little cloud isle of its own, a ring of light turning behind it
    let c = k.p(195.0, 300.0);
    jw.glow(c, 170.0 * m, Color::new(0.79, 0.72, 1.0, 0.35));
    let turn = now * TAU / 90.0;
    dotted(&(0..96).map(|i| c + Vec2::from_angle(i as f32 * TAU / 96.0 + turn) * 128.0 * m).collect::<Vec<_>>(), 6.0 * m, 0.9 * m, fade(SV, 0.5));
    draw_circle_lines(c.x, c.y, 136.0 * m, 1.2 * m, fade(SV, 0.4));
    let isle = k.p(195.0, 392.0);
    for (dx, dy, r) in [(-62.0, 6.0, 30.0), (62.0, 6.0, 30.0), (-30.0, -4.0, 38.0), (30.0, -4.0, 38.0), (0.0, 4.0, 42.0)] {
        draw_circle(isle.x + dx * m, isle.y + dy * m, (r + 3.0) * m, SV); // its silver rim
    }
    for (dx, dy, r) in [(-62.0, 6.0, 30.0), (62.0, 6.0, 30.0), (-30.0, -4.0, 38.0), (30.0, -4.0, 38.0), (0.0, 4.0, 42.0)] {
        draw_circle(isle.x + dx * m, isle.y + dy * m, r * m, hex(0xfff6ec));
    }
    super::pot_sheet::draw_stage(art, bud, Stage::Bloom, isle - vec2(0.0, 10.0 * m), 190.0 * m);
    if b.shimmer {
        shimmer(jw, k.p(195.0, 290.0), 80.0 * m, now);
    }
    if b.new {
        // a gold sticker: new for your herbarium
        let st = k.p(306.0, 176.0);
        jw.glow(st, 36.0 * m, fade(GOLD, 0.6));
        jewel::sparkle(st, 22.0 * m * (0.92 + 0.08 * (now * 2.4).sin()), 0.2, hex(0xffe39a));
        text_in(SCRIPT, "new!", st.x + 4.0 * m, st.y + 34.0 * m, 18.0 * m, hex(0xffe39a));
    }

    // she's proud of it, in her mirror and her cloud
    super::focus_run::mirror(jw, bee, &k, now, k.r(16.0, 470.0, 112.0, 180.0));
    let say = k.r(140.0, 482.0, 226.0, 76.0);
    let line = LINES[b.pot % LINES.len()].trim_matches(['\u{201c}', '\u{201d}']);
    cloud(&k, say, &[line], say.y + 22.0 * m, her_face().unwrap_or(k.p(72.0, 510.0)), now);

    // leave it, or (a shimmer only) keep it on the shelf, hang as charms; Harvest is the ribbon
    use super::focus_run::{charm, Charm};
    let can_keep = b.shimmer && species.is_some();
    let gp = crate::garland(k.p(156.0, 590.0), k.p(374.0, 590.0), m);
    let leave = charm(jw, gp(if can_keep { 0.3 } else { 0.5 }), 24.0 * m, "leave it", Charm::Leaf, m, now, 0.0);
    let keep = can_keep.then(|| charm(jw, gp(0.72), 24.0 * m, "keep it", Charm::Wand, m, now, 1.7));
    let harvest = k.r(36.0, 704.0, 318.0, 62.0);
    jw.glow(harvest.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    crate::ribbon_btn(harvest, if species.is_some() { "Harvest \u{b7} +1 food" } else { "Harvest" }, m, now);
    let took = if tapped(harvest) {
        save.garden.harvest(b.pot).map(|_| Event::OpenFeed)
    } else if keep.is_some_and(tapped) {
        save.garden.keep(b.pot).map(|_| Event::Back)
    } else {
        None
    };
    if let Some(ev) = took {
        store.write(save);
        pick.1 = false;
        // another bloom still waiting to be revealed shows next
        return save.garden.blooms.iter().all(|b| b.seen).then_some(ev);
    }
    if !tapped(leave) {
        return None;
    }
    // revealed: the next one still waiting shows in its place, else back to the garden
    save.garden.blooms[at].seen = true;
    store.write(save);
    pick.1 = false;
    save.garden.blooms.iter().all(|b| b.seen).then_some(Event::Back)
}

/// A seed packet centred on `c`, `s` per mockup px: a paper pouch with a folded top and its rarity's gem.
pub(crate) fn packet(jw: &Jewels, c: Vec2, s: f32, gem: u8, now: f32) {
    let body = Rect::new(c.x - 40.0 * s, c.y - 46.0 * s, 80.0 * s, 100.0 * s);
    rrect_fill(grow(body, 3.0 * s), 12.0 * s, |_| FRAME);
    rrect_fill(body, 10.0 * s, |t| mix(hex(0xfff6e6), hex(0xf0d9c0), t));
    let flap = Rect::new(body.x, body.y, body.w, 22.0 * s);
    rrect_fill(flap, 8.0 * s, |t| mix(jewel::LIGHT[gem as usize], jewel::GEMS[gem as usize], t));
    for i in 0..8 {
        let x = body.x + (i as f32 + 0.5) * body.w / 8.0;
        draw_triangle(vec2(x - 5.0 * s, flap.bottom()), vec2(x + 5.0 * s, flap.bottom()), vec2(x, flap.bottom() + 5.0 * s), jewel::GEMS[gem as usize]);
    }
    jw.draw(gem, vec2(c.x, c.y + 14.0 * s), 16.0 * s, now, 4900, Pose::default());
    outline(&rrect_points(body, 10.0 * s), 2.0 * s, SV);
}

/// No bloom to show: an empty cup. Says why, and offers the way forward (#258).
fn empty(g: &coven_meta::garden::Garden, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let (can_plant, why) = match (g.free_pot().is_some(), g.seeds.is_empty()) {
        (false, _) => (false, "every cup is growing \u{b7} buds bloom after a focus"),
        (true, true) => (false, "your cups are empty \u{b7} win a level to find seeds"),
        (true, false) => (true, "your cups are empty: plant a seed to grow one"),
    };
    rays(k.p(195.0, 330.0), 40.0 * m, 320.0 * m, now);
    ribbon(k.r(60.0, 56.0, 270.0, 40.0), "Bloom", 15.0 * m, m);
    heading("nothing yet", vec2(cx, y(146.0)), 32.0 * m, 0.5);
    text_fit(BODY, why, k.r(40.0, 166.0, 310.0, 34.0), 13.0 * m, m, LBL);
    let c = k.p(195.0, 330.0);
    sv(k.r(79.0, 214.0, 232.0, 232.0), 116.0 * m, m);
    jw.glow(c - vec2(0.0, 23.0 * m), 160.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    text_in(BODY, "an empty cup", c.x, c.y + 5.0 * m, 13.0 * m, fade(LBL, 0.7));
    twinkle(jw, k.p(88.0, 250.0), 30.0 * m, now, 0.0);
    twinkle(jw, k.p(293.0, 409.0), 22.0 * m, now, 0.9);
    let plant = k.r(24.0, 638.0, 342.0, 56.0);
    pill_button(plant, "Plant a seed", true, m, now);
    if !can_plant {
        dim(plant, m);
        blocked(plant, if g.seeds.is_empty() { "win a level to find seeds \u{2728}" } else { "every cup is growing \u{2728}" });
    }
    text_in(BODY, "back to the garden", cx, y(799.0), 16.0 * m, BLUSH);
    if can_plant && tapped(plant) {
        return Some(Event::OpenPot);
    }
    tapped(k.r(100.0, 770.0, 190.0, 44.0)).then_some(Event::Back)
}
