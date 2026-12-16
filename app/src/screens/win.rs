//! "Win" (#363, #406, from main.rs): the spell cast, its stamps, the road home and Next level.
use crate::frame::Kit;
use crate::dev::dev;
use crate::ui::motion;
use super::*;
use crate::ui::local::Local;
use coven_meta::next::Step;

/// The spare sparks (one bonus mana per leftover move, #853) counting up from 0 as the last stamp lands.
pub(crate) fn win_reward(moves_left: u32, t: f32) -> f32 {
    (moves_left as f32 * motion::win(t, 1.2, 0.22)).round()
}

#[cfg(test)]
mod win_reward_tests {
    use super::win_reward;

    #[test]
    fn counts_up_only_after_the_last_stamp() {
        let _serial = crate::ui::local::serial();
        assert_eq!(win_reward(7, 1.2), 0.0);
        assert_eq!(win_reward(7, 1.42), 7.0);
        assert_eq!(win_reward(7, 3.0), 7.0);
    }
}

#[cfg(test)]
mod stamp_sound_tests {
    use super::stamps_crossed;

    #[test]
    fn each_stamp_rings_once_as_the_clock_passes_it() {
        let _serial = crate::ui::local::serial();
        let mut rang = Vec::new();
        let mut prev = 0.0;
        for f in 1..=120 {
            let t = f as f32 / 60.0;
            rang.extend(stamps_crossed(prev, t, 4));
            prev = t;
        }
        assert_eq!(rang, [0, 1, 2, 3]);
        assert!(stamps_crossed(0.5, 2.0, 4).len() == 4 && stamps_crossed(2.0, 2.1, 4).is_empty());
    }
}

/// "Win" (#363): the spell draws itself and goes off at `t` 0.45, what it made stamps into its socket, then the road
/// home, Next level, the plant and garden lockets and Bumbleina's wave. `levels` is how many there are.
pub(crate) fn draw(kit: &Kit, pl: &Play, board_unit: f32, (save, levels): (&coven_meta::Save, usize), paid: (Option<coven_meta::garden::Species>, [u32; 6])) -> Option<Event> {
    let Kit { art, jw, bee, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // before the Garden wakes only the spare sparks show and the plant locket waits: the seed and mana are still credited (#1136)
    let garden = coven_meta::wake::woken(save, coven_meta::wake::Wake::Garden);
    let paid = (paid.0.filter(|_| garden), paid.1);
    // the won seed as its sprout, for the "plant <crop>" locket
    let sprout = |s: coven_meta::garden::Species, at: Vec2, h: f32| screens::cup::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Sprout, at + vec2(0.0, h * 0.12), h);
    let t = win_pin().unwrap_or(pl.end_t);
    let (w, h) = (screen_width(), screen_height());
    let fade_in = (t / 0.35).min(1.0);
    backdrop(SCRIM_DEEP.with_alpha(0.88 * motion::out(motion::win(t, 0.0, 0.3))));
    let frame = k.r(14.0, 92.0, 362.0, 664.0);
    popup_frame(frame, m);
    stage::part(8, Rect::new(0.0, 0.0, w, h));
    let hud = Board::play(w, h, pl.game.w, pl.game.h).hud;
    let from = std::array::from_fn(|c| crown_socket(hud, 540.0 / 390.0 * board_unit, c));
    // reduced motion skips the gather and burst: the spell rests lit, its star full size
    win_cast(jw, from, k.p(195.0, 226.0), 96.0 * m, if motion::reduced() { 99.0 } else { t }, now, m);
    stage::part(1, k.r(60.0, 340.0, 270.0, 44.0));
    text(Style::PopupTitle, "spell cast!", k.p(195.0, 372.0), 0.5);
    if let Some(track) = pl.found_record {
        let name = screens::records::record(track).1;
        text(Style::Small.px(14.0 * m).tint(GLOW_GOLD), &format!("found a record · {name}"), k.p(195.0, 398.0), 0.5);
    }
    let loot = loot(paid, garden, pl.spare);
    let spare = !garden && pl.spare > 0;
    // a species without art keeps its rarity gem and the Seeds icon
    let seeded = paid.0.filter(|&s| screens::cup::has_art(coven_meta::garden::Bud::Plant(s)));
    let rang = stamps_crossed(STAMPED.replace(t), t, loot.len());
    for (j, (gem, label)) in loot.iter().enumerate() {
        let (x, pitch) = stamp_slot(j, loot.len(), paid.0.is_some(), spare);
        let p = k.p(x, 428.0);
        let r = 23.0_f32.min(pitch / 2.0 - 2.0) * m;
        let sc = r / (23.0 * m); // the seed packet and gem were drawn for the full ring
        stage::plain();
        if t >= 0.36 {
            draw_circle(p.x, p.y, r, fade(OUTLINE, 0.35));
            draw_circle_lines(p.x, p.y, r, 1.8 * m, fade(SILVER, 0.35));
        }
        // each stamps in (part 2 + j), then a gold ring and sparks mark its landing
        stage::part(2 + j, Rect::new(p.x - 40.0 * m, p.y - 30.0 * m, 80.0 * m, 80.0 * m));
        draw_circle(p.x, p.y, r, OUTLINE);
        match (j, seeded, gem) {
            (0, Some(s), Some(g)) => {
                draw_circle_lines(p.x, p.y, r, 2.6 * m, GEMS[*g as usize]);
                // a seed packet with the plant printed on its front, not the grown plant (#659)
                // drawn 4k up so its rounded corners stay inside the 23 px ring
                let k = 0.36 * m * sc;
                let q = p - vec2(0.0, 4.0 * k);
                screens::garden::packet(jw, art, q, k, s, 0.0);
                if pl.hard && s.rarity() as usize >= 2 {
                    screens::garden::shimmer(jw, p, r, now); // a hard win paid starlit or better (#885)
                }
            }
            _ => draw_circle_lines(p.x, p.y, r, 1.8 * m, SILVER),
        }
        match gem {
            Some(_) if j == 0 && seeded.is_some() => {}
            Some(g) => jw.draw(*g, p, 12.0 * m * sc, now, 4320 + j as u32, Pose::default()),
            None => icon::draw(Icon::Sparkle, p, 34.0 * m * sc, WHITE),
        }
        // par beaten (#1007): the seed's stamp gets a gold ring and a gold "bonus" above it
        if j == 0 && paid.0.is_some() && pl.bonus && t >= 0.72 {
            draw_arc(p.x, p.y, 48, r + 1.0 * m, 0.0, 2.0 * m, 360.0, GLOW_GOLD);
            text(Style::Small.px(11.0 * m).tint(GLOW_GOLD), "bonus", p - vec2(0.0, r + 11.0 * m), 0.5);
        }
        // the reward counts up from 0 as the last stamp lands
        let shown = if gem.is_none() { format!("+{} spare sparks", win_reward(pl.spare, t)) } else { label.clone() };
        let pen = Style::Label.tint(if gem.is_none() { CREAM } else { LABEL });
        for (i, (line, fitted)) in stamp_lines(&shown, pitch, m, pen, &|s| measure(pen, s)).into_iter().enumerate() {
            text(fitted, &line, p + vec2(0.0, (38.0 + 15.0 * i as f32) * m), 0.5);
        }
        stage::plain();
        let st = 0.72 + 0.16 * j as f32;
        let land = motion::win(t, st + 0.2, 0.3);
        if !motion::reduced() && land > 0.0 && land < 1.0 {
            let k = 1.8 * m * sc; // the mock's canvas px
            draw_circle_lines(p.x, p.y, (10.0 + 30.0 * land) * k, 2.0 * m, fade(GLOW_GOLD, 1.0 - land));
            for i in 0..6 {
                let q = p + Vec2::from_angle(i as f32 * TAU / 6.0) * (8.0 + 26.0 * motion::out(land)) * k;
                jewel::sparkle(q, 3.2 * (1.0 - land) * k, 0.0, fade(GLOW_GOLD, 1.0 - land));
            }
        }
        // the star sound as each stamp lands
        if !motion::reduced() && rang.contains(&j) {
            sfx::play("power-made-star");
        }
    }
    stage::part(6, k.r(56.0, 490.0, 278.0, 50.0));
    screens::cloud_road(jw, k.p(56.0, 0.0).x, k.p(286.0, 0.0).x, k.p(0.0, 512.0).y, m, save.progress.kingdom(levels), now);
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0));
    // 6 px below the spec's 560, so the road's count (baseline 543) isn't crowded by the plate (#366, #660)
    let next = k.r(36.0, 566.0, 318.0, 62.0);
    // an empty bank can't cast the next level, so focus is the main plate and "next challenge" a link under it (#981);
    // so is a place worth a visit (#904), though Win's own plant locket already offers planting
    let step = Some(save.win_step()).filter(|&s| s != Step::Plant).unwrap_or(Step::Play);
    let need = coven_meta::par::cost((pl.rec.level + 1) % levels + 1); // the next board's likely cost (#1325)
    let (plate, plate_ev) = main_plate(save.bank.moves, need, step);
    let displaced = plate_ev != Event::NextLevel;
    let next = Plate::new(next, plate, Gem::VIOLET).draw(jw);
    let later = displaced && Link::new("next challenge", k.p(350.0, 652.0), 13.0 * m, 1.0).draw().tapped;

    // plant: the won seed's sprout, mint; garden: the castle the way home leads to, rose
    let plant = paid.0.map_or("plant".to_string(), |s| format!("plant {}", s.name()));
    let sow = if paid.0.is_some_and(|s| s.grows_in_caves()) { Event::OpenCaves } else { Event::OpenPot };
    let gate = if paid.0.is_some_and(|s| s.grows_in_caves()) { None } else { plant_gate(&save.garden) };
    let lockets: Vec<_> = [(66.0, plant, sow), (326.0, "home".to_string(), Event::Back)].into_iter().filter(|l| garden || l.0 > 100.0).map(|(x, label, ev)| {
        let c = k.p(x, 700.0);
        let dead = gate.as_ref().filter(|_| x < 100.0);
        screens::locket(jw, c, 27.0 * m, m, 1.0, Some(if x < 100.0 { LIGHT[3] } else { PINK }), true);
        match (x < 100.0, seeded) {
            (true, Some(s)) => sprout(s, c, 95.0 * m),
            (true, None) => icon::draw(Icon::Seeds, c, 46.0 * m, WHITE),
            _ => screens::road::castle_icon(c, 42.0 * m),
        }
        if dead.is_some() {
            State::Disabled { why: "" }.paint(None, Shape::Round(c, 27.0 * m), m);
        }
        let label = dead.map_or(label, |(l, _)| l.clone());
        // a long name shrinks to fit between the card's sides, 12 mock px clear of the star border's line and glow
        let room = 2.0 * ((c.x - frame.x).min(frame.right() - c.x) - 12.0 * m);
        text(Style::CharmLabel.px(13.0 * m).fit(&label, room), &label, vec2(c.x, c.y + 46.0 * m), 0.5);
        (Rect::new(c.x - 34.0 * m, c.y - 30.0 * m, 68.0 * m, 78.0 * m), ev, dead.map(|(_, why)| why.clone()))
    }).collect();

    stage::part(8, Rect::new(0.0, 0.0, w, h));
    // Bumbleina and her cloud, centred as a pair between the lockets (#660): she fades in, waves, and says so
    let appear = ((t - 0.25) / 0.4).clamp(0.0, 1.0);
    chibi::draw_tinted(bee, chibi::Act::Win, k.r(78.0, 630.0, 136.0, 124.0), fade(WHITE, appear));
    if t > 1.2 {
        let say = k.r(190.0, 664.0, 104.0, 46.0);
        screens::cloud(&k, say, &["we did it!"], say.y + say.h / 2.0 - 11.0 * m, // one line, centred in the cloud
            screens::her_face().unwrap_or(k.p(318.0, 712.0)));
    }
    // stardust falling, each mote on its own speed and sway
    for i in 0..48u32 {
        let speed = 50.0 + jewel::hash(i, 1) * 90.0;
        let y = ((jewel::hash(i, 2) * h + (t * speed * m)) % (h + 40.0)) - 20.0;
        let x = jewel::hash(i, 3) * w + (now * (0.6 + jewel::hash(i, 4)) + i as f32).sin() * 13.0 * m;
        jw.glow(vec2(x, y), 6.5 * m, fade(GEMS[i as usize % 6], 0.6 * fade_in));
        jewel::sparkle(vec2(x, y), (2.0 + 3.0 * jewel::hash(i, 5)) * m, now * 90.0 + i as f32 * 20.0, WHITE.with_alpha(0.9 * fade_in));
    }
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0)); // taps wait for the button to land
    if next.tapped {
        return Some(plate_ev);
    }
    if later {
        return Some(Event::NextLevel);
    }
    lockets.into_iter().find(|(r, _, why)| control::tap(*r, why.as_deref()).tapped).map(|(_, e, _)| e)
}

/// Win's main plate: "next challenge", or with a bank under what the next level likely costs (`need`; Cast would only say
/// "out of moves", #981, #1325) BankEmpty's "focus together", or the place `step` leads to (#904).
pub(crate) fn main_plate(bank: u32, need: u32, step: Step) -> (&'static str, Event) {
    match (bank, step) {
        (b, _) if b == 0 || b < need => ("focus together", Event::OpenFocus),
        (_, Step::Play) => ("next challenge", Event::NextLevel),
        _ => screens::house_map::step_plate(step),
    }
}

/// What the won seed's locket says when the Garden couldn't plant it: its label and the line a tap answers, as
/// `garden::plant_in` words them. None when mint and an empty plot are both there (#963).
pub(crate) fn plant_gate(g: &coven_meta::garden::Garden) -> Option<(String, String)> {
    use coven_meta::garden::{GREEN, POUR};
    let mint = colour_name(GREEN);
    let have = g.mana[GREEN as usize];
    if have < POUR {
        return Some((format!("{} more {mint}", POUR - have), format!("we need more {mint} {MANA}! matching {mint} gems in a challenge makes it \u{2728}")));
    }
    g.free_pot().is_none().then(|| ("plots full".to_string(), "this plot is growing already \u{2728}".to_string()))
}

/// Centre and width of a stamp in mock px. The word labels keep their room while short mana counts share the rest.
fn stamp_slot(j: usize, n: usize, seed: bool, spare: bool) -> (f32, f32) {
    let counts = n - usize::from(seed) - usize::from(spare);
    let packet = if seed { 94.0 } else { 0.0 };
    let sparks = if spare { 78.0 } else { 0.0 };
    let count = 78.0_f32.min((330.0 - packet - sparks) / counts.max(1) as f32);
    let left = 195.0 - (packet + count * counts as f32 + sparks) / 2.0;
    if seed && j == 0 {
        (left + packet / 2.0, packet)
    } else if spare && j + 1 == n {
        (left + packet + count * counts as f32 + sparks / 2.0, sparks)
    } else {
        (left + packet + count * ((j - usize::from(seed)) as f32 + 0.5), count)
    }
}

/// The exact lines drawn below the ring, with two mock px clear of each slot edge.
fn stamp_lines(label: &str, pitch: f32, m: f32, pen: Pen, width: &dyn Fn(&str) -> f32) -> Vec<(String, Pen)> {
    let room = (pitch - 4.0) * m;
    if !label.contains(' ') {
        return vec![(label.to_owned(), pen.fit_with(room, width(label), m))]; // a mana count stays one number
    }
    crate::ui::text::wrap_by(label, room, width).into_iter().map(|line| (line, pen)).collect()
}

/// What it made: the seed as a seed packet in its rarity ring, then each paid mana colour once the Garden wakes; before
/// then the spare sparks (#853) stand alone, since the colour stamps that already hold them are hidden (#1136, #1448).
/// The spare stamp's label is empty: it counts up as it's drawn.
fn loot(paid: (Option<coven_meta::garden::Species>, [u32; 6]), garden: bool, spare: u32) -> Vec<(Option<u8>, String)> {
    let mut loot: Vec<(Option<u8>, String)> = Vec::new();
    if let Some(s) = paid.0 {
        loot.push((Some(screens::cup::RARITY_GEM[s.rarity() as usize]), format!("{} seed", s.name())));
    }
    if garden {
        loot.extend(mana_stamps(paid.1).into_iter().map(|(g, n)| (Some(g), format!("×{n}"))));
    } else if spare > 0 {
        loot.push((None, String::new()));
    }
    loot
}

/// The mana stamps: each paid colour with its own pay, biggest first (#979).
pub(crate) fn mana_stamps(base: [u32; 6]) -> Vec<(u8, u32)> {
    let mut v: Vec<(u8, u32)> = (0..6u8).map(|g| (g, base[g as usize])).filter(|&(_, n)| n > 0).collect();
    v.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    v
}

#[cfg(test)]
mod loot_tests {
    use super::*;
    use coven_meta::garden::{Garden, GREEN, POUR};

    #[test]
    fn spare_sparks_stamp_alone_only_before_the_garden_wakes() {
        let _serial = crate::ui::local::serial();
        let paid = (None, [3, 0, 2, 0, 0, 0]);
        assert_eq!(loot(paid, false, 4), [(None, String::new())]);
        assert!(loot(paid, true, 4).iter().all(|(g, _)| g.is_some()), "the colour stamps already hold the spares");
        assert!(loot(paid, false, 0).is_empty());
    }

    #[test]
    fn an_empty_bank_makes_focus_the_main_plate() {
        let _serial = crate::ui::local::serial();
        assert_eq!(main_plate(0, 0, Step::Harvest(0)), ("focus together", Event::OpenFocus));
        assert_eq!(main_plate(1, 0, Step::Play), ("next challenge", Event::NextLevel));
        assert_eq!(main_plate(5, 13, Step::Play), ("focus together", Event::OpenFocus), "a few moves can't finish the next level (#1325)");
        assert_eq!(main_plate(13, 13, Step::Play), ("next challenge", Event::NextLevel));
    }

    #[test]
    fn a_ready_bloom_makes_harvest_the_plate_only_on_the_third_win() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        s.garden.pots = vec![Some(coven_meta::garden::Bud::Plant(coven_meta::garden::Species::Daisy))];
        s.garden.blooms.push(coven_meta::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        s.wins_since_place = 2;
        assert_eq!(main_plate(5, 0, s.win_step()), ("next challenge", Event::NextLevel));
        s.wins_since_place = 3;
        assert_eq!(main_plate(5, 0, s.win_step()), ("harvest", Event::OpenPotBloom(0)));
    }

    #[test]
    fn the_drawn_stamp_labels_clear_the_frame_and_each_neighbour() {
        let _serial = crate::ui::local::serial();
        let pen = Style::Label.at_scale(1.0);
        let widths = std::cell::RefCell::new(std::collections::HashMap::new());
        let width = |s: &str| *widths.borrow_mut().entry(s.to_owned()).or_insert_with(|| crate::ui::text::measure_offscreen(Style::Label, 13.0, s));
        let seeds = coven_meta::garden::Species::ALL.iter().map(|s| Some(format!("{} seed", s.name())));
        for packet in std::iter::once(None).chain(seeds) {
            let seed = packet.is_some();
            for spare in [false, true] {
                for mana in 0..=6 {
                    let mut labels = Vec::new();
                    labels.extend(packet.as_deref());
                    labels.extend(["×120", "×99", "×85", "×51", "×23", "×19"].into_iter().take(mana));
                    if spare { labels.push("+99 spare sparks"); }
                    let mut previous = 14.0 + 12.0; // the frame's inset
                    for (j, s) in labels.iter().enumerate() {
                        let (x, pitch) = stamp_slot(j, labels.len(), seed, spare);
                        let lines = stamp_lines(s, pitch, 1.0, pen, &width);
                        assert!(lines.len() <= if s.starts_with('×') { 1 } else { 2 }, "label below its slot: {lines:?}");
                        let widest = lines.iter().map(|(line, fitted)| width(line) * fitted.size / pen.size).fold(0.0_f32, f32::max);
                        assert!(widest <= pitch - 4.0 + 0.01, "{s} leaves its slot");
                        if !s.starts_with('×') {
                            assert!(lines.iter().all(|(_, fitted)| fitted.size == pen.size), "{s} shrank below the label style");
                        }
                        let ring = 23.0_f32.min(pitch / 2.0 - 2.0) + if j == 0 && seed { 3.0 } else { 0.0 };
                        let extent = ring.max(widest / 2.0);
                        assert!(x - extent > previous, "label or ring touches its neighbour: {s} at {x}");
                        assert!(x + extent < 376.0 - 12.0, "{s} reaches the frame");
                        previous = x + extent;
                    }
                }
            }
        }
    }

    #[test]
    fn each_paid_colour_stamps_its_own_pay() {
        let _serial = crate::ui::local::serial();
        assert_eq!(mana_stamps([5, 3, 2, 2, 0, 0]), [(0, 5), (1, 3), (2, 2), (3, 2)]);
    }

    #[test]
    fn the_plant_locket_is_live_at_3_mint_with_a_plot_and_dead_otherwise() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![None], ..Garden::default() };
        g.mana[GREEN as usize] = POUR;
        assert!(plant_gate(&g).is_none());
        g.mana[GREEN as usize] = POUR - 1;
        assert_eq!(plant_gate(&g).unwrap().0, "1 more mint");
        g.mana[GREEN as usize] = POUR;
        g.pots = vec![Some(coven_meta::garden::Bud::Plant(coven_meta::garden::Species::Daisy))];
        assert_eq!(plant_gate(&g).unwrap().0, "plots full");
    }
}

/// Win's clock the frame before, for the stamp sounds.
static STAMPED: Local<f32> = Local::new(0.0);
/// The results whose stamp lands (0.92 + 0.16 s × j) between last frame's clock and this one's.
pub(crate) fn stamps_crossed(prev: f32, t: f32, n: usize) -> Vec<usize> {
    (0..n).filter(|&j| (prev < 0.72 + 0.16 * j as f32 + 0.2) && t >= 0.72 + 0.16 * j as f32 + 0.2).collect()
}
/// SIGILS_WIN_T pins Win's moment on a test bank, for shots.
pub(crate) fn win_pin() -> Option<f32> {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PIN.get_or_init(|| dev().win_t.clone().and_then(|v| v.parse().ok()).filter(|_| store::test_bank().is_some()))
}
/// The gather's clock: the prototype ran 2.15 s to the cast; Win's spell goes off at 0.45 s.
const GATHER: f32 = 2.15;
/// When each colour's light leaves the board, on the gather's clock: uneven, so it reads as gathering, not a loader.
const LEAVE: [f32; 6] = [0.4, 0.61, 0.77, 1.01, 1.14, 1.35];
const FLY: f32 = 0.7;

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(4)
}

/// Win's time on the cast's clock: the gather runs to `GATHER` by 0.45 s, then the burst follows at 1.4x.
fn cast_clock(t: f32) -> f32 {
    if t < 0.45 { t * GATHER / 0.45 } else { GATHER + (t - 0.45) * 1.4 }
}
const STAR_POP: &[(f32, f32)] = &[(0.0, 0.0), (0.55, 1.25), (0.8, 0.95), (1.0, 1.0)];

#[cfg(test)]
mod cast_clock_tests {
    use super::*;

    #[test]
    fn every_light_lands_before_the_cast_and_reduced_motion_rests_lit() {
        let _serial = crate::ui::local::serial();
        const { assert!(LEAVE[5] + FLY <= GATHER) };
        let t = cast_clock(99.0);
        assert_eq!(LEAVE.iter().filter(|&&s| t >= s + FLY).count(), 6);
        assert_eq!(keys(((t - GATHER) / 0.5).min(1.0), STAR_POP), 1.0);
    }
}

/// Win's spell cast (#660), `t` seconds in: six lights (one per colour) rise from `from` on the board into their
/// runes, the spell draws in, then casts once at 0.45 s: flash, halo, two rings, motes, the dial turning as it opens,
/// the soft rays, and the star drawn in light popping past full size and settling.
pub(crate) fn win_cast(jw: &Jewels, from: [Vec2; 6], c: Vec2, rad: f32, t: f32, now: f32, m: f32) {
    let t = cast_clock(t);
    let landed = LEAVE.iter().filter(|&&s| t >= s + FLY).count();
    let b = t - GATHER; // since the cast, on the burst's clock
    // wind-up: the spell draws in and holds; then pops past full and settles
    let squeeze = if b < 0.0 { ui::light::ease((t - (GATHER - 0.35)) / 0.35) } else { 0.0 };
    let pop = if b > 0.0 { keys((b / 0.7).min(1.0), &[(0.0, 0.0), (0.3, 1.0), (1.0, 0.0)]) } else { 0.0 };
    let r = rad * (1.0 - 0.06 * squeeze + 0.07 * pop);

    if b > 0.0 {
        ui::cast::soft_rays(c, rad * 0.6, 0.15 * ui::light::ease(b), now * TAU / 120.0, m);
        jw.glow(c, rad * (1.3 + 1.5 * ease_out(b / 1.6)), fade(CREAM_GLOW, 0.8 * (1.0 - ease_out(b / 1.3))));
        // the dial turns 55° into place as it opens, then stays as quiet ornament
        let e = ease_out(b / 1.6);
        let a = 0.95 * (b / 0.25).min(1.0) * (1.0 - 0.6 * ui::light::ease((b - 0.6) / 1.0));
        ui::cast::dial(c, rad * (1.1 + 0.16 * e), (-55.0 * (1.0 - e)).to_radians() + now * TAU / 200.0, a, m);
    }
    screens::spell(jw, c, r, 10, (landed * 10).div_ceil(6), screens::Spell::Lit, now, m); // rune i lights as light i lands
    // each rune's arrival: a swell of its colour and one sparkle
    for (i, &s) in LEAVE.iter().enumerate() {
        let land = t - s - FLY;
        if land > 0.0 && land < 0.7 {
            let k = 1.0 - land / 0.7;
            let p = screens::spell_rune_at(c, r, i);
            jw.glow(p, 46.0 * m * (0.5 + 0.5 * k), fade(GEMS[i], 0.75 * k));
            jewel::sparkle(p, 16.0 * m * k, 0.0, fade(WHITE, k));
        }
    }
    // the lights: one per colour, its cell flashing as it lifts off on a curve, trailing
    for (i, &s) in LEAVE.iter().enumerate() {
        let (u, p0) = ((t - s) / FLY, from[i]);
        if u > -0.25 && u < 0.2 {
            jw.glow(p0, 30.0 * m, fade(GEMS[i], 0.7 * (1.0 - (u.abs() / 0.25))));
        }
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let to = screens::spell_rune_at(c, r, i);
        let ctrl = vec2(p0.x + (to.x - p0.x) * 0.2 + if p0.x < c.x { -60.0 } else { 60.0 } * m, (p0.y + to.y) / 2.0);
        let q = |v: f32| p0.lerp(ctrl, v).lerp(ctrl.lerp(to, v), v);
        let v = motion::in_out(u);
        ui::cast::trail(q, v, GEMS[i], m);
        jw.glow(q(v), 20.0 * m, fade(GEMS[i], 0.8));
        jewel::sparkle(q(v), 8.0 * m, now * 120.0, WHITE);
    }
    if b > 0.0 {
        jw.glow(c, rad * 0.7, fade(WHITE, 0.95 * (1.0 - b / 0.35).max(0.0)));
        for (k, (delay, span)) in [(0.0, 1.1), (0.14, 1.35)].into_iter().enumerate() {
            let u = ease_out((b - delay) / span);
            if b > delay && u < 0.995 {
                ui::cast::shock_ring(c, rad * 1.05, rad * 2.5, u, (3.5 - k as f32) * m);
            }
        }
        // the motes it throws: each its own colour, slowing as they go
        let u = ease_out(b / 1.4);
        for i in (0..12u32).filter(|_| u < 0.99) {
            let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + 0.26) * rad * (0.85 + (0.9 + 0.35 * jewel::hash(i, 7)) * u);
            jw.glow(p, 12.0 * m, fade(GEMS[i as usize % 6], 0.75 * (1.0 - u)));
            jewel::sparkle(p, 6.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
        }
        let pop = keys((b / 0.5).min(1.0), STAR_POP);
        ui::cast::light_star(jw, c, 46.0 * m * pop, now);
    }
}
