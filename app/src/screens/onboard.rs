//! First launch as a story (#603): a star falls from the Cloud Kingdom, you catch it, a starling hatches, you name them
//! and say who they are, and their first spell (three held breaths) pays the starter gift. Then level 1 opens.
//! One beat per `Screen::Onboard`; routes live in screen.rs, the words in `coven_meta::copy::onboard`.
use super::create::{field, type_in, typing, BLANKS, TITLES, TYPING};
use super::*;
use crate::chibi::{self, Act, Art};
use crate::screen::Beat;
use coven_meta::copy::{onboard as say, Bumbleina, Pronouns, GIFT_POKES};
use coven_meta::{Save, STARTER_GIFT};
use std::cell::Cell;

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

const FRESH: Story = Story { beat: None, since: 0.0, art: Art::Girl, swapped: -9.0, fill: 0.0, breaths: 0, held: false, breathed: -9.0, waiting: false };

thread_local! {
    static STORY: Cell<Story> = const { Cell::new(FRESH) };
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

/// A fallen star of radius `r`: a cream glow, a white glow, two turning sparkles and a white core.
fn star(jw: &Jewels, c: Vec2, r: f32, t: f32) {
    jw.glow(c, r * 4.0, fade(CREAM_GLOW, 0.55));
    jw.glow(c, r * 2.0, fade(WHITE, 0.6));
    jewel::sparkle(c, r * 1.6 * (0.9 + 0.1 * (t * 4.0).sin()), t * 20.0, WHITE);
    jewel::sparkle(c, r * 0.9, 45.0 + t * 20.0, fade(STAR_GOLD, 0.9));
    jw.glow(c, r * 0.7, WHITE);
}

/// `n` cream rays `len` long, turning slowly about `c`.
fn rays(c: Vec2, len: f32, n: usize, a: f32, t: f32) {
    for i in 0..n {
        let ang = i as f32 * TAU / n as f32 + t * 0.08;
        let (d, side) = (Vec2::from_angle(ang), Vec2::from_angle(ang + TAU / 4.0) * len * 0.06);
        draw_triangle(c + side, c - side, c + d * len * (0.8 + 0.2 * (t * 1.3 + i as f32).sin()), fade(CREAM_GLOW, a * 0.22));
    }
}

/// A line of the story under the action (Label 14), and its small dim hint.
fn whisper(k: &Mock, y: f32, s: &str) {
    text(Style::Label.px(14.0 * k.m).tint(LABEL), s, k.p(195.0, y), 0.5);
}
fn hint(k: &Mock, y: f32, s: &str) {
    text(Style::Small.px(12.0 * k.m).tint(DIM_VIOLET), s, k.p(195.0, y), 0.5);
}

/// Her cloud in `r` (mock px), its dots toward her face.
fn says(k: &Mock, r: (f32, f32, f32, f32), lines: &[&str], t: f32) {
    let say = k.r(r.0, r.1, r.2, r.3);
    cloud(k, say, lines, say.y + 20.0 * k.m, her_face().unwrap_or(say.center()), t);
}

pub fn draw(beat: Beat, me: &mut Bumbleina, save: &mut Save, store: &crate::store::Store, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, t, now) = (k.m, get_time() as f32, get_time());
    let mut st = STORY.get();
    if st.beat != Some(beat) {
        st = Story { beat: Some(beat), since: now, art: bee.art, waiting: beat == Beat::Cast && save.gifted, ..FRESH };
    }
    let age = (now - st.since) as f32;
    let mut ev = None;
    match beat {
        Beat::Sky => {
            // the Cloud Kingdom far up, the title, and one star slipping loose and drifting down to hover
            pic(0, k.p(300.0, 150.0), 90.0 * m, 0.55);
            pic(4, k.p(306.0, 104.0), 96.0 * m, 0.75);
            pic(0, k.p(70.0, 212.0), 70.0 * m, 0.35);
            text(Style::Small.px(12.0 * m).tint(LABEL), say::KINGDOM, k.p(290.0, 210.0), 0.5);
            jw.glow(k.p(195.0, 380.0), 150.0 * m, fade(GLOW_LAVENDER, 0.25));
            for (y, w) in [(372.0, say::GAME[0]), (418.0, say::GAME[1])] {
                text(Style::PopupTitle.px(40.0 * m).tint(TITLE), w, k.p(195.0, y), 0.5);
            }
            let path = |u: f32| k.p(300.0 - 150.0 * u, 140.0 + 470.0 * u * u);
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
            let c = k.p(195.0, 450.0);
            pic(0, c + vec2(0.0, 60.0 * m), 230.0 * m, 1.0);
            rays(c, 170.0 * m, 14, 0.8, t);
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
            let c = k.p(195.0, 470.0);
            rays(c, 260.0 * m, 18, 1.0, t);
            jw.glow(c, 220.0 * m, fade(CREAM_GLOW, 0.45));
            pic(0, k.p(195.0, 600.0), 260.0 * m, 1.0);
            let e = 1.0 - (1.0 - (age / 1.2).min(1.0)).powi(3);
            let r = k.r(95.0, 300.0, 200.0, 290.0);
            let s = 0.3 + 0.7 * e;
            let grown = Rect::new(r.center().x - r.w * s / 2.0, r.center().y - r.h * s / 2.0, r.w * s, r.h * s);
            chibi::draw_tinted(bee.art, Act::Create, grown, fade(mix(HALF_LIGHT, WHITE, e), (HALF_LIGHT.a + (1.0 - HALF_LIGHT.a) * e) * e));
            for i in 0..10 {
                let p = c + Vec2::from_angle(i as f32 * TAU / 10.0 + t * 0.4) * (150.0 + 12.0 * (t * 2.0 + i as f32).sin()) * m;
                jewel::sparkle(p, 6.0 * m, 0.0, fade(WHITE, 0.8 * e));
            }
            if e > 0.6 {
                says(&k, (110.0, 120.0, 190.0, 88.0), &say::HATCH, t);
            }
            if age > 1.2 && control::anywhere() {
                ev = Some(Event::Onward);
            }
        }
        Beat::Name => {
            typing(me);
            let typing_in = TYPING.with(Cell::get);
            chibi::draw(bee.art, Act::Create, k.r(20.0, 70.0, 160.0, 230.0));
            says(&k, (180.0, 96.0, 190.0, 92.0), &say::NAME, t);
            // her name tag, in the top half so the keyboard never covers it
            let card = k.r(55.0, 340.0, 280.0, 120.0);
            control::paper(jw, card, m);
            text(Style::Small.px(11.0 * m).tint(fade(PLUM, 0.7)), say::NAME_TAG, k.p(195.0, 372.0), 0.5);
            let (shown, ink) = if me.name.is_empty() { (BLANKS[0], fade(PLUM, 0.4)) } else { (me.name.as_str(), INK) };
            let pen = Style::Speech.px(30.0 * m).fit(shown, 250.0 * m);
            let at = k.p(195.0, 424.0);
            text(pen.tint(ink), shown, at, 0.5);
            dotted(&[k.p(75.0, 436.0), k.p(315.0, 436.0)], 6.0 * m, 0.6 * m, fade(PLUM, 0.4));
            let end = at.x + if me.name.is_empty() { -measure(pen, shown) / 2.0 } else { measure(pen, shown) / 2.0 };
            let hit = control::TextField::new(card, true, vec2(end + 4.0 * m, at.y), pen.size).ink(INK).draw().tapped;
            if hit {
                type_in(Some(0));
            }
            whisper(&k, 500.0, say::NAME_HINT);
            if Locket::new(k.p(195.0, 600.0), 34.0 * m, Gem::ROSE).label(say::NAME_OK).draw(jw, &|c| icon::draw(Icon::Tick, c, 28.0 * m, WHITE)).tapped {
                type_in(None);
                ev = Some(Event::Onward);
            } else if is_mouse_button_pressed(MouseButton::Left) && !hit && typing_in.is_some() {
                type_in(None);
            }
        }
        Beat::Who => ev = who(&k, &mut st, me, save, store, jw, bee, t, now),
        Beat::Breathe | Beat::Cast => {
            let c = k.p(195.0, 470.0);
            let cast = beat == Beat::Cast;
            if cast && save.starter_gift() {
                store.write(save);
            }
            let held = !cast && st.breaths < 3 && sweep::finger_down() && control::press_origin().is_some_and(|p| p.distance(c) < 90.0 * m);
            if held {
                st.fill = (st.fill + get_frame_time() / 4.0).min(1.0);
                st.held = true;
            } else if st.fill >= 1.0 {
                (st.breaths, st.fill, st.breathed) = (st.breaths + 1, 0.0, now);
            }
            let pop = (now - st.breathed) as f32;
            let n = if cast { 25 } else { lit(st.breaths) };
            if cast {
                rays(c, 230.0 * m, 16, 0.7, t);
            }
            spell(jw, c, 130.0 * m, 25, n, t, m);
            for i in lit(st.breaths.saturating_sub(1))..n {
                // the stars this breath lit, popping in as FocusRun's new star does
                if pop < 0.9 && !cast {
                    let p = c + Vec2::from_angle((i * 7 % 25) as f32 / 25.0 * TAU - TAU / 4.0) * 130.0 * m;
                    jw.glow(p, 30.0 * m * (1.0 - pop / 0.9), fade(STAR_BLUE, 0.8));
                    jewel::sparkle(p, (8.0 + 10.0 * (1.0 - pop / 0.9)) * m, pop * 90.0, WHITE);
                }
            }
            mana_orb(c, 64.0 * m, n as f32 / 25.0, t, if cast { 1.0 } else { (1.0 - pop / 1.4).max(0.0) }, m);
            let her = chibi::draw(bee.art, if cast { Act::StarterGift } else { Act::FocusRun }, k.r(8.0, 70.0, 140.0, 200.0));
            if cast {
                poke::at_with(me, her, &GIFT_POKES);
                if !bubble_up() {
                    says(&k, (160.0, 80.0, 212.0, 92.0), &say::CAST, t);
                }
                if st.waiting {
                    for (i, w) in say::WAITING.iter().enumerate() {
                        text(Style::Body.px(15.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), w, c + vec2(0.0, (-4.0 + 20.0 * i as f32) * m), 0.5);
                    }
                } else {
                    text(Style::BigNumber.px(36.0 * m).tint(WHITE).drop(Drop::Mana(2.0)), &STARTER_GIFT.to_string(), c + vec2(0.0, 8.0 * m), 0.5);
                    text(Style::Body.px(15.0 * m).tint(WHITE).drop(Drop::Mana(1.5)), say::MOVES, c + vec2(0.0, 30.0 * m), 0.5);
                }
                whisper(&k, 640.0, say::RATE);
                if Locket::new(k.p(195.0, 730.0), 36.0 * m, Gem::ROSE).label(say::GO).draw(jw, &|c| icon::draw(Icon::Play, c, 36.0 * m, WHITE)).tapped {
                    ev = Some(Event::OpenLevel);
                }
            } else {
                says(&k, (160.0, 80.0, 212.0, 92.0), &say::BREATHE, t);
                // the held breath: a gold ring filling round the orb, a sun glow, and three breath beads
                draw_arc(c.x, c.y, 64, 74.0 * m, -90.0, 4.0 * m, 360.0 * st.fill, fade(STAR_GOLD, 0.9));
                jw.glow(c, (90.0 + 40.0 * st.fill) * m, fade(GLOW_SUN, 0.25 * st.fill));
                let out = st.fill >= 1.0 || pop < 1.5;
                text(Style::Speech.px(17.0 * m).tint(SILVER), say::IN_OUT[out as usize], k.p(195.0, 650.0), 0.5);
                for i in 0..3 {
                    let full = i < st.breaths;
                    jewel::sparkle(k.p(175.0 + 20.0 * i as f32, 676.0), 7.0 * m, 0.0, if full { STAR_GOLD } else { fade(SILVER, 0.4) });
                }
                whisper(&k, 740.0, say::HOLD);
                if !st.held {
                    control::hand(c + vec2(18.0 * m, 26.0 * m), 34.0 * m);
                }
                if st.breaths >= 3 && pop > 1.0 {
                    ev = Some(Event::Onward);
                }
            }
        }
    }
    STORY.set(st);
    ev
}

/// Who: the pronoun and title tags on their garlands, her art following the pronouns live; the tick meets her.
#[allow(clippy::too_many_arguments)]
fn who(k: &Mock, st: &mut Story, me: &mut Bumbleina, save: &mut Save, store: &crate::store::Store, jw: &Jewels, bee: &bumbleina::Rig, t: f32, now: f64) -> Option<Event> {
    let m = k.m;
    typing(me);
    let typing_in = TYPING.with(Cell::get);
    let c = k.p(195.0, 250.0);
    jw.glow(c, 180.0 * m, fade(GLOW_LAVENDER, 0.35));
    if bee.art != st.art {
        (st.art, st.swapped) = (bee.art, now);
    }
    let u = ((now - st.swapped) / 0.4) as f32;
    if u < 1.0 {
        // the change: a ring of sparkles spinning out as the sprite swaps
        for i in 0..12 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + u * 1.6) * (60.0 + 88.0 * u) * m;
            jewel::sparkle(p, 8.0 * m * (1.0 - u), u * 80.0, fade(WHITE, 1.0 - u));
        }
    }
    chibi::draw(bee.art, Act::Create, k.r(105.0, 110.0, 180.0, 260.0));
    says(k, (196.0, 46.0, 182.0, 70.0), &[&me.cleaned().fill(say::WHO)], t);

    let presets = [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them()];
    let custom = !presets.contains(&me.pronouns) || matches!(typing_in, Some(1..=3));
    let names: Vec<String> = presets.iter().map(|p| format!("{}/{}", p.they, p.them)).collect();
    let words: Vec<&str> = names.iter().map(String::as_str).chain([say::CUSTOM]).collect();
    let on = if custom { 3 } else { presets.iter().position(|p| *p == me.pronouns).unwrap_or(3) };
    let mut hit = false;
    match control::tags(jw, k, 446.0, &words, on) {
        Some(i) if i < 3 => me.pronouns = presets[i].clone(),
        Some(_) if !custom => {
            me.pronouns = Pronouns::custom("", "", "", false);
            hit = true;
            type_in(Some(1));
        }
        _ => {}
    }
    if custom {
        // the custom they/them/their on a cream card like the name tag, above the garland so the keyboard leaves it be
        control::paper(jw, k.r(22.0, 368.0, 346.0, 64.0), m);
        let pen = Style::Body.px(15.0 * m);
        for (i, blank) in BLANKS.iter().enumerate().skip(1) {
            let r = k.r(30.0 + (i - 1) as f32 * 80.0, 374.0, 74.0, 52.0);
            let s = field(me, i).clone();
            let (shown, ink) = if s.is_empty() { (*blank, fade(PLUM, 0.4)) } else { (s.as_str(), INK) };
            let base = r.center().y + pen.mid();
            text(pen.tint(ink), shown, vec2(r.center().x, base), 0.5);
            dotted(&[vec2(r.x + 6.0 * m, base + 6.0 * m), vec2(r.right() - 6.0 * m, base + 6.0 * m)], 6.0 * m, 0.6 * m, fade(PLUM, 0.4));
            let caret = vec2(r.center().x + measure(pen, &s) / 2.0 + 2.0 * m, base);
            if control::TextField::new(r, typing_in == Some(i), caret, pen.size).ink(INK).draw().tapped {
                hit = true;
                type_in(Some(i));
            }
        }
        if Switch::new(k.r(270.0, 377.0, 90.0, 46.0), say::PLURAL, me.pronouns.plural).draw().tapped {
            me.pronouns.plural = !me.pronouns.plural;
        }
    } else {
        whisper(k, 420.0, say::PRONOUNS_ASK);
    }
    whisper(k, 556.0, say::TITLE_ASK);
    let on = TITLES.iter().position(|x| *x == me.title).unwrap_or(usize::MAX);
    if let Some(i) = control::tags(jw, k, 582.0, &say::TITLES, on) {
        me.title = TITLES[i];
    }
    text(Style::Small.px(11.0 * m).tint(LABEL), say::CLOTHES, k.p(195.0, 700.0), 0.5);
    if Locket::new(k.p(195.0, 760.0), 30.0 * m, Gem::ROSE).ring(false).draw(jw, &|c| icon::draw(Icon::Tick, c, 24.0 * m, WHITE)).tapped {
        type_in(None);
        *me = me.cleaned();
        save.meet(me.clone());
        store.write(save);
        return Some(Event::Meet);
    }
    if is_mouse_button_pressed(MouseButton::Left) && !hit && typing_in.is_some() {
        type_in(None);
    }
    None
}

#[test]
fn three_breaths_light_the_whole_circle() {
    assert_eq!([0, 1, 2, 3].map(lit), [0, 9, 17, 25]);
    assert_eq!(lit(4), 25);
}
