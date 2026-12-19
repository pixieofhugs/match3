//! First launch as a story (#603): a star falls from the Cloud Kingdom, you catch it, a starling hatches, you name them
//! and say who they are, and their first spell (three held breaths) pays the starter gift. The three-picture loop leads into Challenge 1.
//! One beat per `Screen::Onboard`; routes live in screen.rs, the words in `coven_meta::copy::onboard`.
use crate::frame::Kit;
use super::create::{type_in, typing, CreateUi, BLANK, TITLES};
use super::*;
use crate::chibi::{self, Act, Art};
use crate::screen::Beat;
use coven_meta::copy::{onboard as say, Bumbleina, GIFT_POKES};
use coven_meta::{Save, STARTER_GIFT};

/// What the beat on screen remembers: when it began, her art (to spot a swap), and the first spell's breaths.
#[derive(Clone, Copy)]
struct Story {
    beat: Option<Beat>,
    since: f64,
    art: Art,
    swapped: f64,
    /// The breath being held, 0 to 1 over 4 s; letting go early keeps it.
    fill: f32,
    breaths: usize,
    held: bool,
    breathed: f64,
    /// Cast opened on a save whose gift was paid long ago (one from before Create): nothing new to show.
    waiting: bool,
}

const FRESH: Story = Story { beat: None, since: 0.0, art: Art::Girl, swapped: crate::ui::state::NEVER, fill: 0.0, breaths: 0, held: false, breathed: crate::ui::state::NEVER, waiting: false };

/// The screen's own state, owned by main and handed in each frame (#1722).
pub struct OnboardUi {
    story: Story,
}

impl Default for OnboardUi {
    fn default() -> Self {
        Self { story: FRESH }
    }
}

/// Stars the circle has lit after `breaths` breaths: about a third each.
fn lit(breaths: usize) -> usize {
    (breaths.min(3) * 25).div_ceil(3)
}

/// The Cloud Kingdom's art (the road's textures: 0 the lantern isle, 4 the castle), centred on `c`, `w` wide.
fn pic(i: usize, c: Vec2, w: f32, a: f32) {
    ROAD_TEX.with(|t| {
        let tx = &t[i];
        let h = w * tx.height() / tx.width();
        draw_texture_ex(tx, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The left shoulder of the landing cloud, clear of the painted star-lantern on the right.
const FOOT: (f32, f32) = (177.0, 530.0);

fn landing_cloud(k: &Mock) {
    pic(0, k.p(224.0, 564.0), 246.0 * k.m, 1.0);
}

/// A fallen star of radius `r`: a cream glow, a white glow, two turning sparkles and a white core.
fn star(jw: &Jewels, c: Vec2, r: f32, t: f32) {
    jw.glow(c, r * 4.0, fade(CREAM_GLOW, 0.55));
    jw.glow(c, r * 2.0, fade(WHITE, 0.6));
    jewel::sparkle(c, r * 1.6 * (0.9 + 0.1 * (t * 4.0).sin()), t * 20.0, WHITE);
    jewel::sparkle(c, r * 0.9, 45.0 + t * 20.0, fade(STAR_GOLD, 0.9));
    jw.glow(c, r * 0.7, WHITE);
}

/// A line of the story under the action (Label 14), and its small dim hint.
fn whisper(k: &Mock, y: f32, s: &str) {
    text(Style::Label.px(14.0 * k.m).tint(LABEL), s, k.p(195.0, y), 0.5);
}
fn hint(k: &Mock, y: f32, s: &str) {
    text(Style::Small.px(12.0 * k.m).tint(DIM_VIOLET), s, k.p(195.0, y), 0.5);
}

/// Her cloud in `r` (mock px), its dots toward her face.
fn says(k: &Mock, r: (f32, f32, f32, f32), lines: &[&str]) {
    let say = k.r(r.0, r.1, r.2, r.3);
    cloud(k, say, lines, say.y + 20.0 * k.m, her_face().unwrap_or(say.center()));
}

/// The three parts of a day, lit in turn. The pictures stay in place while the light travels.
fn play_loop(k: &Mock, jw: &Jewels, bee: Art, age: f32) {
    use coven_meta::body_charm::Glyph;
    let m = k.m;
    let calm = motion::reduced();
    let center = k.p(195.0, 390.0);
    let point = |turn: f32| center + Vec2::from_angle((turn - 0.25) * TAU) * (124.0 * m);
    let nodes = [point(0.0), point(1.0 / 3.0), point(2.0 / 3.0)];
    let active = ((age / 2.0) as usize).min(2);
    ui::light::ring(center, 124.0 * m, 1.6 * m, fade(SILVER, 0.5));
    // Keep the reading order visible even when the player turns motion off.
    for turn in [1.0 / 6.0, 0.5, 5.0 / 6.0] {
        let tip = point(turn);
        let tangent = (tip - center).normalize().perp();
        let tail = tip - tangent * 9.0 * m;
        let wing = tangent.perp() * 4.0 * m;
        ui::light::light(&[tail - wing, tip, tail + wing], 1.0, SILVER, 0.8, m);
    }
    if !calm {
        let dot = point((age / 6.0).min(1.0));
        jw.glow(dot, 12.0 * m, STAR_GOLD);
    }
    for (i, at) in nodes.iter().copied().enumerate() {
        ui::light::dot(at, 52.0 * m, PLATE_DEEP);
        let ring = if calm || i == active { STAR_GOLD } else { DIM_VIOLET };
        ui::light::ring(at, 52.0 * m, 2.0 * m, ring);
        let cap = say::LOOP[i];
        text(Style::Label.px(14.0 * m).fit(cap, 155.0 * m).tint(SILVER), cap, at + vec2(0.0, 77.0 * m), 0.5);
    }
    // The blue piece and rose piece swap; the middle row becomes a match.
    let swap = if calm { 1.0 } else { ui::light::ease((age - 0.25) / 0.65) };
    for (i, gem) in [2, 0, 3, 0, 4, 0, 3, 1, 5].into_iter().enumerate() {
        let dy = match i { 1 => swap, 4 => -swap, _ => 0.0 };
        let p = nodes[0] + vec2((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0 + dy) * 23.0 * m;
        jw.draw(gem, p, 9.5 * m, 0.0, i as u32, jewel::Pose { idle: false, ..Default::default() });
    }
    let fill = if calm { 1.0 } else { 0.18 + 0.82 * ui::light::ease((age - 2.0) / 1.8) };
    mana_orb(nodes[1], 29.0 * m, fill, if calm { 0.0 } else { age }, 0.0, None, Some(Gem::SKY), m);
    let at = nodes[2];
    chibi::draw(bee, Act::BreakOver, Rect::new(at.x - 40.0 * m, at.y - 40.0 * m, 74.0 * m, 84.0 * m));
    icon::body(Glyph::Stretch, "", at + vec2(30.0, -25.0) * m, 22.0 * m, LIGHT[Gem::SUN], true);
}

pub fn draw(kit: &Kit, ui: &mut OnboardUi, create: &mut CreateUi, pokes: &mut poke::PokeUi, beat: Beat, me: &mut Bumbleina, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    let k = Mock::new();
    let (m, t, now) = (k.m, get_time() as f32, get_time());
    let mut st = ui.story;
    if st.beat != Some(beat) {
        st = Story { beat: Some(beat), since: now, art: bee, waiting: beat == Beat::Cast && save.gifted, ..FRESH };
    }
    let age = (now - st.since) as f32;
    let mut ev = None;
    match beat {
        Beat::Sky => {
            // the Cloud Kingdom far up, the title, and one star slipping loose and drifting down to hover
            pic(4, k.p(306.0, 104.0), 96.0 * m, 0.75);
            pic(0, k.p(70.0, 212.0), 70.0 * m, 0.35);
            text(Style::Small.px(12.0 * m).tint(LABEL), say::KINGDOM, k.p(284.0, 187.0), 0.5);
            jw.glow(k.p(195.0, 380.0), 150.0 * m, fade(GLOW_LAVENDER, 0.25));
            for (y, w) in [(372.0, say::GAME[0]), (418.0, say::GAME[1])] {
                text(Style::PopupTitle.px(40.0 * m).tint(TITLE), w, k.p(195.0, y), 0.5);
            }
            // Sweep out from the castle before descending, clear of its caption.
            let (from, turn, end) = (k.p(265.0, 146.0), k.p(82.0, 146.0), k.p(162.0, 610.0));
            let path = |u: f32| from.lerp(turn, u).lerp(turn.lerp(end, u), u);
            let e = (age / 3.0).min(1.0);
            let u = 0.9 * (1.0 - (1.0 - e).powi(2)) + 0.004 * (t * 1.5).sin() * e;
            for j in 0..18 {
                let v = j as f32 / 18.0 * u;
                jw.glow(path(v), 8.0 * m * v, fade(STAR_GOLD, 0.5 * v));
                jewel::sparkle(path(v), (1.2 + 2.6 * v) * m, 45.0, fade(STAR_GOLD, 0.45 + 0.5 * v));
            }
            star(jw, path(u), 11.0 * m, t);
            if control::Beckon::new(path(u), 22.0 * m).draw().tapped {
                ev = Some(Event::Onward);
            }
            whisper(&k, 760.0, say::SKY[0]);
            hint(&k, 786.0, say::SKY[1]);
        }
        Beat::Fall => {
            // it landed on a little cloud, cracked with light
            pic(4, k.p(306.0, 90.0), 70.0 * m, 0.4);
            let c = k.p(FOOT.0, FOOT.1 - 16.0);
            cream_rays(c, 170.0 * m, 14, 0.8, t);
            landing_cloud(&k);
            star(jw, c, 30.0 * m, t);
            for (a, l) in [(-0.5f32, 26.0f32), (0.9, 20.0), (2.4, 24.0), (3.8, 18.0)] {
                let (d, w) = (Vec2::from_angle(a), Vec2::from_angle(a + TAU / 4.0) * m);
                draw_triangle(c + d * 8.0 * m + w, c + d * 8.0 * m - w, c + d * l * m, fade(STAR_GOLD, 0.9)); // a crack
            }
            if control::Beckon::new(c, 46.0 * m).draw().tapped {
                ev = Some(Event::Onward);
            }
            whisper(&k, 700.0, say::FALL[0]);
            hint(&k, 726.0, say::FALL[1]);
        }
        Beat::Hatch => {
            // a starling unfolds out of the light, still half light, settling to white
            let foot = k.p(FOOT.0, FOOT.1);
            let c = foot - vec2(0.0, 102.0 * m);
            let e = 1.0 - (1.0 - (age / 1.2).min(1.0)).powi(3);
            let light = (foot - vec2(0.0, 16.0 * m)).lerp(c, e);
            cream_rays(light, (170.0 + 90.0 * e) * m, 18, 1.0, t);
            jw.glow(light, 220.0 * m, fade(CREAM_GLOW, 0.45));
            landing_cloud(&k);
            if e < 1.0 {
                star(jw, foot - vec2(0.0, 16.0 * m), 30.0 * m * (1.0 - e), t);
            }
            let s = if motion::reduced() { 1.0 } else { 0.3 + 0.7 * e };
            let size = vec2(200.0, 290.0) * m * s;
            let grown = Rect::new(foot.x - size.x / 2.0, foot.y - size.y, size.x, size.y);
            chibi::draw_tinted(bee, Act::Create, grown, fade(mix(HALF_LIGHT, WHITE, e), (HALF_LIGHT.a + (1.0 - HALF_LIGHT.a) * e) * e));
            for i in 0..10 {
                let p = c + Vec2::from_angle(i as f32 * TAU / 10.0 + t * 0.4) * (150.0 + 12.0 * (t * 2.0 + i as f32).sin()) * m;
                jewel::sparkle(p, 6.0 * m, 0.0, fade(WHITE, 0.8 * e));
            }
            if e > 0.6 {
                says(&k, (110.0, 120.0, 190.0, 88.0), &say::HATCH);
            }
            if age > 1.2 && control::anywhere() {
                ev = Some(Event::Onward);
            }
        }
        Beat::Name => {
            typing(create, me);
            let typing_in = create.typing;
            chibi::draw(bee, Act::Create, k.r(20.0, 70.0, 160.0, 230.0));
            says(&k, (180.0, 96.0, 190.0, 92.0), &say::NAME);
            // her name tag, in the top half so the keyboard never covers it
            let card = k.r(55.0, 340.0, 280.0, 120.0);
            control::paper(jw, card, m);
            text(Style::Small.px(11.0 * m).tint(fade(PLUM, 0.7)), say::NAME_TAG, k.p(195.0, 372.0), 0.5);
            let (shown, ink) = if me.name.is_empty() { (BLANK, fade(PLUM, 0.4)) } else { (me.name.as_str(), INK) };
            let pen = Style::Speech.px(30.0 * m).fit(shown, 250.0 * m);
            let at = k.p(195.0, 424.0);
            text(pen.tint(ink), shown, at, 0.5);
            dotted(&[k.p(75.0, 436.0), k.p(315.0, 436.0)], 6.0 * m, 0.6 * m, fade(PLUM, 0.4));
            let end = at.x + if me.name.is_empty() { -measure(pen, shown) / 2.0 } else { measure(pen, shown) / 2.0 };
            let hit = control::TextField::new(card, true, vec2(end + 4.0 * m, at.y), pen.size).ink(INK).draw().tapped;
            if hit {
                type_in(create, Some(0));
            }
            whisper(&k, 500.0, say::NAME_HINT);
            if Locket::new(k.p(195.0, 600.0), 34.0 * m, Gem::ROSE).label(say::NAME_OK).draw(jw, &|c| icon::draw(Icon::Tick, c, 28.0 * m, WHITE)).tapped {
                type_in(create, None);
                ev = Some(Event::Onward);
            } else if is_mouse_button_pressed(MouseButton::Left) && !hit && typing_in.is_some() {
                control::claim_press();
                type_in(create, None);
            }
        }
        Beat::Loop => {
            play_loop(&k, jw, bee, age);
            if (age > 1.2 && control::anywhere()) || age >= 6.0 {
                ev = Some(Event::OpenLevel);
            }
        }
        Beat::Who => ev = who(kit, &k, &mut st, me, save, now),
        Beat::Breathe | Beat::Cast => {
            let c = k.p(195.0, 470.0);
            let cast = beat == Beat::Cast;
            if cast && (save.starter_gift() || !save.loop_pending) {
                save.loop_pending = true;
                store.write(save);
            }
            let held = !cast && st.breaths < 3 && sweep::held_on(c, 90.0 * m);
            if held {
                st.fill = sweep::fill_step(st.fill, true, get_frame_time());
                st.held = true;
            } else if st.fill >= 1.0 {
                (st.breaths, st.fill, st.breathed) = (st.breaths + 1, 0.0, now);
            }
            let pop = (now - st.breathed) as f32;
            let breath = if cast { 0.5 - 0.5 * (t * TAU / 2.0).cos() } else { 0.0 }; // the orb waits: 2 s period
            let n = if cast { 25 } else { lit(st.breaths) };
            if cast {
                cream_rays(c, 230.0 * m, 16, 0.55 + 0.15 * breath, t);
            }
            spell(jw, c, 130.0 * m * (1.0 + 0.04 * breath), 25, n, if cast { Spell::Lit } else { Spell::Charging { age: pop, orb: None, tint: None } }, t, m);
            let her = chibi::draw(bee, if cast { Act::StarterGift } else { Act::FocusRun }, k.r(8.0, 70.0, 140.0, 200.0));
            if cast {
                poke::at_with(pokes, me, her, &GIFT_POKES);
                if !bubble_up() {
                    says(&k, (160.0, 80.0, 212.0, 92.0), &say::CAST);
                }
                if st.waiting {
                    for (i, w) in say::WAITING.iter().enumerate() {
                        text(Style::Body.px(15.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), w, c + vec2(0.0, (-4.0 + 20.0 * i as f32) * m), 0.5);
                    }
                } else {
                    text(Style::BigNumber.px(36.0 * m).tint(WHITE).drop(Drop::Mana(2.0)), &STARTER_GIFT.to_string(), c + vec2(0.0, 8.0 * m), 0.5);
                    text(Style::Body.px(15.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), say::MOVES, c + vec2(0.0, 30.0 * m), 0.5);
                }
                text(Style::Body.px(16.0 * m).tint(WHITE), say::GO, k.p(195.0, 640.0), 0.5);
                if control::tap(Rect::new(c.x - 130.0 * m, c.y - 130.0 * m, 260.0 * m, 260.0 * m), None).tapped {
                    ev = Some(Event::Onward);
                }
                if age > 1.5 {
                    control::hand(c + vec2(40.0 * m, 44.0 * m), 34.0 * m); // 59 m from c: inside the 64 m glass
                }
            } else {
                says(&k, (160.0, 80.0, 212.0, 92.0), &say::BREATHE);
                // the held breath: a gold ring filling round the orb, a sun glow, and three breath beads
                draw_arc(c.x, c.y, 64, 74.0 * m, -90.0, 4.0 * m, 360.0 * st.fill, fade(STAR_GOLD, 0.9));
                jw.glow(c, (90.0 + 40.0 * st.fill) * m, fade(GLOW_SUN, 0.25 * st.fill));
                let out = st.fill >= 1.0 || pop < 1.5;
                text(Style::Body.px(17.0 * m).tint(SILVER), say::IN_OUT[out as usize], k.p(195.0, 650.0), 0.5);
                for i in 0..3 {
                    let full = i < st.breaths;
                    jewel::sparkle(k.p(175.0 + 20.0 * i as f32, 676.0), 7.0 * m, 0.0, if full { STAR_GOLD } else { fade(SILVER, 0.4) });
                }
                if !st.held && st.breaths == 0 {
                    whisper(&k, 740.0, say::HOLD);
                }
                if !st.held {
                    control::hand(c + vec2(40.0 * m, 44.0 * m), 34.0 * m); // 59 m from c: inside the 64 m glass
                }
                if st.breaths >= 3 && pop > 1.0 {
                    ev = Some(Event::Onward);
                }
            }
        }
    }
    ui.story = st;
    if store.paused() {
        notice(k.r(69.0, 806.0, 252.0, 19.0), "saving is paused", 1.0);
    }
    ev
}

/// Who: the title tags on their garland, her art following the title's pronouns live; the tick meets her.
fn who(kit: &Kit, k: &Mock, st: &mut Story, me: &mut Bumbleina, save: &mut Save, now: f64) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    let m = k.m;
    let c = k.p(195.0, 250.0);
    jw.glow(c, 180.0 * m, fade(GLOW_LAVENDER, 0.35));
    if bee != st.art {
        (st.art, st.swapped) = (bee, now);
    }
    let u = ((now - st.swapped) / 0.4) as f32;
    if u < 1.0 {
        // the change: a ring of sparkles spinning out as the sprite swaps
        for i in 0..12 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + u * 1.6) * (60.0 + 88.0 * u) * m;
            jewel::sparkle(p, 8.0 * m * (1.0 - u), u * 80.0, fade(WHITE, 1.0 - u));
        }
    }
    chibi::draw(bee, Act::Create, k.r(105.0, 110.0, 180.0, 260.0));
    says(k, (196.0, 46.0, 182.0, 70.0), &[&me.cleaned().fill(say::WHO)]);

    whisper(k, 420.0, say::TITLE_ASK);
    let on = TITLES.iter().position(|x| *x == me.title).unwrap_or(usize::MAX);
    // the title is the pronoun pick (#809); her outfit is frozen at first meet
    if let Some(i) = control::tags(jw, k, 446.0, &say::TITLES, on) {
        (me.title, me.pronouns) = (TITLES[i], TITLES[i].pronouns());
    }
    if Locket::new(k.p(195.0, 760.0), 30.0 * m, Gem::ROSE).ring(false).draw(jw, &|c| icon::draw(Icon::Tick, c, 24.0 * m, WHITE)).tapped {
        *me = me.cleaned();
        save.meet(me.clone());
        *me = save.bumbleina.clone().unwrap_or_default(); // the draft takes what meet kept (her starter outfit)
        store.write(save);
        return Some(Event::Meet);
    }
    None
}

#[test]
fn three_breaths_light_the_whole_circle() {
    assert_eq!([0, 1, 2, 3].map(lit), [0, 9, 17, 25]);
    assert_eq!(lit(4), 25);
}
