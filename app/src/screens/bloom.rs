//! "Bloom": a bloomed bud's reveal. Blooms still to be revealed come first, in pot order; otherwise it shows the pot
//! tapped on Main. A rare seed (dewy and up) is revealed first as a glowing packet. Harvest goes on to Feed; keep is for shimmers.
use super::*;
use crate::plants::{Plants, Stage, CRYSTALS};
use crate::store::Store;
use coven_meta::bloom::COLLECTIBLES;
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
pub fn draw(pick: &mut (usize, bool), save: &mut Save, store: &Store, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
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
        ribbon(k.r(60.0, 56.0, 270.0, 40.0), "A Rare Seed", 15.0 * m, m);
        heading(rarity.name(), vec2(cx, y(146.0)), 36.0 * m, 0.5);
        text_in(BODY, "something special is sprouting", cx, y(185.0), 13.0 * m, LBL);
        let c = k.p(195.0, 360.0);
        let pulse = 1.0 + 0.04 * (now * 3.0).sin();
        jw.glow(c, 190.0 * m * pulse, fade(jewel::GEMS[gem as usize], 0.45));
        packet(jw, c, 1.6 * m * pulse, gem, now);
        twinkle(jw, k.p(110.0, 260.0), 30.0 * m, now, 0.0);
        twinkle(jw, k.p(290.0, 450.0), 22.0 * m, now, 0.9);
        let open = k.r(24.0, 638.0, 342.0, 56.0);
        pill_button(open, "Open the packet", true, m, now);
        if tapped(open) || tapped(k.r(115.0, 240.0, 160.0, 240.0)) {
            pick.1 = true;
            sfx::play("bloom-reveal");
        }
        return None;
    }

    let title = match bud {
        Bud::Plant(s) => s.name().to_string(),
        Bud::Crystal(c) => CRYSTALS[c as usize].to_string(),
    };
    let ribbon_text = if b.shimmer { "A Shimmer!" } else if b.new { "New \u{b7} Herbarium" } else { "Bloom" };
    ribbon(k.r(60.0, 56.0, 270.0, 40.0), ribbon_text, 15.0 * m, m);
    let title: String = title.split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ");
    heading(&title, vec2(cx, y(146.0)), 36.0 * m, 0.5);
    let kind = match species {
        Some(s) => format!("{} \u{b7} {}", rarity.name(), KINDS[s.info().1 as usize]),
        None => "magic crystal".to_string(),
    };
    text_in(BODY, &kind, cx, y(185.0), 13.0 * m, LBL);

    let c = k.p(195.0, 330.0);
    sv(k.r(79.0, 214.0, 232.0, 232.0), 116.0 * m, m);
    jw.glow(c - vec2(0.0, 23.0 * m), 160.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    super::pot_sheet::draw_stage(art, bud, Stage::Bloom, k.p(195.0, 420.0), 170.0 * m);
    if b.shimmer {
        shimmer(jw, k.p(195.0, 320.0), 70.0 * m, now);
    }
    twinkle(jw, k.p(88.0, 250.0), 30.0 * m, now, 0.0);
    twinkle(jw, k.p(293.0, 409.0), 22.0 * m, now, 0.9);

    let found = format!("{} / {COLLECTIBLES} found", g.found());
    let line = match (species, b.shimmer) {
        (None, _) => format!("crystals grow for magic \u{b7} {found}"),
        (Some(_), true) => format!("it shimmers! \u{b7} {found}"),
        (Some(_), false) => format!("no shimmer this time \u{b7} {found}"),
    };
    let lw = text_w(BODY, &line, 13.0 * m);
    jw.draw(4, vec2(cx - lw / 2.0 - 4.0 * m, y(473.0)), 7.0 * m, now, 4800, Pose::default());
    text_in(BODY, &line, cx + 9.0 * m, y(478.0), 13.0 * m, LBL);
    text_in(SCRIPT, LINES[b.pot % LINES.len()], cx, y(520.0), 17.0 * m, BLUSH);

    let (harvest, keep) = (k.r(24.0, 638.0, 342.0, 56.0), k.r(24.0, 708.0, 342.0, 48.0));
    pill_button(harvest, if species.is_some() { "Harvest \u{b7} +1 Food" } else { "Harvest" }, true, m, now);
    pill_button(keep, "keep as decoration \u{b7} shimmer only", false, m, now);
    let can_keep = b.shimmer && species.is_some();
    if !can_keep {
        dim(keep, m);
        blocked(keep, if species.is_some() { "only a shimmer can stay as decoration ✨" } else { "crystals go to the magic, not the shelf ✨" });
    }
    text_in(BODY, "leave it in the cup", cx, y(799.0), 16.0 * m, BLUSH);
    let took = if tapped(harvest) {
        save.garden.harvest(b.pot).map(|_| Event::OpenFeed)
    } else if can_keep && tapped(keep) {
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
    if !tapped(k.r(100.0, 770.0, 190.0, 44.0)) {
        return None;
    }
    // revealed: the next one still waiting shows in its place, else back to the garden
    save.garden.blooms[at].seen = true;
    store.write(save);
    pick.1 = false;
    save.garden.blooms.iter().all(|b| b.seen).then_some(Event::Back)
}

/// A seed packet centred on `c`, `s` per mockup px: a paper pouch with a folded top and its rarity's gem.
fn packet(jw: &Jewels, c: Vec2, s: f32, gem: u8, now: f32) {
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
