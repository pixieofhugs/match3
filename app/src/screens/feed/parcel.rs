//! The timed Feed parcel for #1057. The preview supplies the result that #447 will roll.
use crate::dev::dev;
use crate::ui::motion;
use super::super::place::ease;
use super::super::*;
use crate::ui::light;
use crate::ui::theme::PARCEL_GOLD as GOLD;
use coven_meta::copy::Bumbleina;

mod wrapping;
use wrapping::Wrapping;

const ARRIVE: f32 = 0.60;
const SPILL: f32 = 0.42; // seconds from the opening tap
const WOBBLE: f32 = 1.20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gift {
    One,
    Two,
    Rare,
    Handmade,
}

impl Gift {
    fn settle(self) -> f32 {
        match self {
            Self::One => 1.22,
            Self::Two => 1.54,
            Self::Rare => 1.48,
            Self::Handmade => 1.72,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Beat {
    Arrive,
    Wobble,
    Open,
    Burst(Gift),
    JackpotSting,
}

pub(crate) struct Preview {
    art: wrapping::Art,
    result: Gift,
    wrapping: usize,
    arrived: Option<f32>,
    opened: Option<f32>,
    previous: Option<f32>,
    dismissed: bool,
    first: bool,
}

impl Preview {
    pub(crate) fn from_env() -> Option<Self> {
        crate::store::test_bank()?;
        let result = match dev().luck.clone()?.as_str() {
            "parcel" | "one" => Gift::One,
            "two" => Gift::Two,
            "rare" => Gift::Rare,
            "jackpot" => Gift::Handmade,
            _ => return None,
        };
        Some(Self::new(result))
    }

    fn new(result: Gift) -> Self {
        Self {
            art: wrapping::Art::default(),
            result,
            wrapping: 0,
            arrived: None,
            opened: None,
            previous: None,
            dismissed: false,
            first: true,
        }
    }

    pub(crate) fn draw(&self, frame: Frame, jw: &Jewels, me: &Bumbleina) {
        frame.draw(jw, me, &self.art);
    }

    pub(crate) fn frame(&mut self, now: f32, k: &Mock, sound: impl FnMut(Beat)) -> Option<Frame> {
        if self.arrived.is_none() && crate::SHOWN.get().1 {
            return None;
        }
        let tap = crate::tap_now().then(pointer);
        let parcel = tap.is_some_and(|p| k.r(121., 463., 148., 165.).contains(p));
        let replay = tap.is_some_and(|p| k.r(317., 407., 54., 54.).contains(p));
        self.advance(now, tap.is_some(), parcel, replay, motion::reduced(), sound)
    }

    fn advance(
        &mut self,
        now: f32,
        tapped: bool,
        parcel: bool,
        replay: bool,
        calm: bool,
        mut sound: impl FnMut(Beat),
    ) -> Option<Frame> {
        if self.dismissed {
            if !replay {
                return None;
            }
            self.wrapping = (self.wrapping + 1) % Wrapping::COUNT;
            self.arrived = None;
            self.opened = None;
            self.previous = None;
            self.dismissed = false;
        }
        if self.arrived.is_none() {
            sound(Beat::Arrive);
        }
        let start = *self.arrived.get_or_insert(now);
        let age = now - start;
        let last = self.previous.replace(now).unwrap_or(now);
        if self.opened.is_none() && age >= ARRIVE {
            if parcel {
                self.opened = Some(now);
                self.first = false;
                sound(Beat::Open);
            } else if !calm && ((age - ARRIVE) / WOBBLE).floor() > ((last - start - ARRIVE) / WOBBLE).floor() {
                sound(Beat::Wobble);
            }
        }
        let open = self.opened.map(|t| now - t);
        if let Some(t) = self.opened {
            if last < t + SPILL && now >= t + SPILL {
                sound(Beat::Burst(self.result));
            }
            if self.result == Gift::Handmade && last < t + SPILL + 0.32 && now >= t + SPILL + 0.32 {
                sound(Beat::JackpotSting);
            }
            if tapped && now - t >= self.result.settle() {
                self.dismissed = true;
            }
        }
        Some(Frame { age, open, result: self.result, wrapping: self.wrapping, hint: self.first, calm })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Frame {
    age: f32,
    open: Option<f32>,
    result: Gift,
    wrapping: usize,
    hint: bool,
    calm: bool,
}

impl Frame {
    fn reveal(self) -> Option<(Gift, f32)> {
        self.open.filter(|&t| t >= SPILL).map(|t| (self.result, t - SPILL))
    }

    pub(crate) fn thought(self) -> &'static str {
        match self.reveal().map(|(gift, _)| gift) {
            None => "i made you|something!",
            Some(Gift::One) => "for your|next challenge!",
            Some(Gift::Two) => "two! i got|carried away",
            Some(Gift::Rare) => "ooh, a|shiny one!",
            Some(Gift::Handmade) => "i sewed this|just for you!!",
        }
    }

    pub(crate) fn blink(self) -> f32 {
        self.reveal().map_or(0., |(g, t)| {
            let hold = if g == Gift::Handmade { 0.45 } else { 0.18 };
            ease(t / 0.16) * (1. - ease((t - hold) / 0.24))
        })
    }

    fn draw(self, jw: &Jewels, me: &Bumbleina, art: &wrapping::Art) {
        let k = Mock::new();
        let m = k.m;
        let arrival = ease(self.age / ARRIVE);
        let veil = k.r(0., 318., 390., 530.);
        let revealed = self.reveal();
        let stars = revealed.filter(|(g, _)| *g == Gift::Handmade);
        let shade = stars.map_or(0., |(_, t)| ease(t / 0.42));
        draw_rectangle(
            veil.x,
            veil.y,
            veil.w,
            veil.h,
            fade(mix(NIGHT, PLATE_EDGE, shade), arrival * (0.90 + 0.09 * shade)),
        );
        if let Some((_, t)) = stars {
            for i in 0..52 {
                let pt = k.p(7. + 376. * jewel::hash(711, i), 326. + 508. * jewel::hash(713, i));
                let tw = if self.calm { 0.7 } else { 0.60 + 0.4 * (t * 1.9 + i as f32).sin() };
                if i % 7 == 0 {
                    glint(pt, (1.2 + 2.0 * tw) * m, fade(SILVER_PALE, shade * tw));
                } else {
                    light::dot(pt, (0.7 + tw) * m, fade(SILVER_PALE, shade * tw));
                }
            }
        }
        let age = self.age;
        let open = self.open.unwrap_or(0.);
        let t = revealed.map_or(0., |(_, t)| t);
        let color = if matches!(revealed, Some((Gift::Rare, _))) { GOLD } else { PINK };
        let settled = k.p(195., 546.);
        let center = if self.calm {
            settled
        } else {
            k.p(207., 202.).lerp(settled, arrival)
                + vec2(38. * (arrival * TAU / 2.).sin(), -40. * (age / 0.18).min(1.).sin() * (1. - arrival)) * m
        };
        let squash =
            if self.calm { 0. } else { keys(age, &[(0., 0.), (0.43, 0.), (0.49, 0.10), (0.55, -0.026), (ARRIVE, 0.)]) };
        let idle = (age - ARRIVE).max(0.) % WOBBLE;
        let wob = if self.calm || self.open.is_some() || age < ARRIVE {
            0.
        } else {
            (idle * 17.).sin() * (1. - ease(idle / 0.42))
        };
        let scale = if self.calm { 1. } else { 0.35 + 0.65 * arrival };
        let width = 126. * m * scale;
        jw.glow(center, width * 0.86, fade(PINK, 0.18 * arrival));
        let rig = wrapping::Pose::new(center, width, squash, wob, open, self.calm, arrival);
        let wrap = art.wrapping(self.wrapping);
        let lip = wrap.mouth(&rig);
        if revealed.is_some() {
            spill(jw, lip, color, t, m, self.calm, self.result == Gift::Rare);
            self.prize(jw, &k, lip, t, me, art);
        }
        wrap.draw(&rig, color);
        if self.open.is_none() && age >= ARRIVE {
            if !self.calm {
                for i in 0..3 {
                    let u = (age * 0.66 + i as f32 / 3.).fract();
                    let p = center + vec2((i as f32 - 1.) * (12. + 27. * u), -46. - 31. * u) * m;
                    glint(p, 3.2 * (u * TAU * 0.5).sin() * m, SILVER_PALE);
                }
            }
            if self.hint {
                let p = center + vec2(45., 34.) * m;
                let u = if self.calm { 0.35 } else { ((age - ARRIVE) / WOBBLE).fract() };
                light::ring(p, (8. + 13. * u) * m, 1.6 * m, fade(WHITE, 0.70 * (1. - u)));
                light::dot(p, 5. * m, fade(WHITE, 0.55));
            }
        }
    }

    fn prize(self, jw: &Jewels, k: &Mock, lip: Vec2, t: f32, me: &Bumbleina, art: &wrapping::Art) {
        let m = k.m;
        if self.result == Gift::Handmade {
            let u = ease(t / 0.93);
            let p = lip.lerp(k.p(195., 440.), if self.calm { 1. } else { u });
            art.outfit(jw, p, m, u);
        } else {
            let items: &[(usize, f32, f32)] = match self.result {
                Gift::Two => &[(2, 139., 0.), (4, 251., 0.34)],
                Gift::Rare => &[(5, 195., 0.)],
                _ => &[(0, 195., 0.)],
            };
            for &(item, x, delay) in items {
                if t < delay {
                    continue;
                }
                let time = t - delay;
                let u = ease(time / 0.65);
                let r = if self.result == Gift::Rare { 40. } else { 31. };
                let mut c = lip.lerp(k.p(x, 448.), if self.calm { 1. } else { u });
                let swing = if self.calm { 0. } else { (time * 10.).sin() * (-3.6 * time).exp() * 17. * u };
                c.x += swing * m;
                let radius = r * m * (0.5 + 0.5 * u);
                let hook = c - vec2(swing * m, radius + 16. * m);
                let ring = c - vec2(0., radius + 3. * m);
                light::line(hook, ring, 1.4 * m, fade(SILVER, u));
                light::ring(ring, 3. * m, 1.4 * m, fade(SILVER, u));
                if u > 0. {
                    jw.item(item, c, radius * if self.calm { u } else { 1. }, if self.calm { 0. } else { time });
                }
                text(
                    Style::CharmLabel.px(14. * m).tint(fade(SILVER_PALE, ease((time - 0.38) / 0.28))),
                    NAMES[item],
                    c + vec2(0., radius + 18. * m),
                    0.5,
                );
            }
            if self.result == Gift::Rare {
                let u = ease((t - 0.20) / 0.45);
                if u > 0. {
                    let c = k.p(195., 371.);
                    let w = 44. * m * if self.calm { 1. } else { u };
                    for side in [-1., 1.] {
                        let p = c + vec2(side * w, 0.);
                        draw_triangle(
                            p + vec2(-side * 5., -6.) * m,
                            p + vec2(side * 12., -1.) * m,
                            p + vec2(side * 8., 13.) * m,
                            fade(COIN_GOLD, u),
                        );
                    }
                    rrect_fill(Rect::new(c.x - w, c.y - 11. * m, 2. * w, 22. * m), 3. * m, |_| fade(GOLD, u));
                    text(
                        Style::Ribbon.px(16. * m).tint(fade(PLUM, ease((t - 0.40) / 0.21))),
                        "rare!",
                        c + vec2(0., 5. * m),
                        0.5,
                    );
                }
            }
        }
        let handmade = self.result == Gift::Handmade;
        let outfit_caption;
        let caption = if handmade {
            outfit_caption = me.fill("an outfit {they} sewed you");
            &outfit_caption
        } else {
            "into your satchel"
        };
        let opacity = ease((t - (self.result.settle() - SPILL - 0.35)) / 0.35);
        text(Style::Label.px(16. * m).tint(fade(CREAM, opacity)), caption, k.p(195., 658.), 0.5);
        if handmade {
            text(Style::Caption.px(13. * m).tint(fade(OK_GREEN, opacity)), "into your wardrobe", k.p(195., 680.), 0.5);
        }
    }
}

fn glint(p: Vec2, r: f32, color: Color) {
    for side in [-1., 1.] {
        draw_triangle(p - vec2(r * 0.24, 0.), p + vec2(r * 0.24, 0.), p + vec2(0., side * r), color);
        draw_triangle(p - vec2(0., r * 0.24), p + vec2(0., r * 0.24), p + vec2(side * r * 0.82, 0.), color);
    }
}

fn spill(jw: &Jewels, lip: Vec2, col: Color, t: f32, m: f32, calm: bool, rare: bool) {
    let u = ease(t / 0.42);
    let c = lip - vec2(0., 67. * m);
    // The folds overlap most in the middle. Feather the sides into the night
    // and flare briefly where the first light breaks through the lid.
    let flare = if calm { 0. } else { ease(t / 0.09) * (1. - ease((t - 0.09) / 0.32)) };
    for fold in 0..7 {
        let f = fold as f32 / 6.;
        let foot = (48. - 26. * f) * m;
        let top = (81. - 54. * f) * m;
        let high = lip - vec2(0., (115. + 45. * f) * u * m);
        super::super::quad(
            lip - vec2(foot, 0.),
            lip + vec2(foot, 0.),
            high + vec2(top, 0.),
            high - vec2(top, 0.),
            fade(col, (0.058 + flare * 0.05) * u),
            fade(col, 0.),
        );
    }
    jw.glow(lip, (34. + flare * 40.) * m, fade(col, u * 0.50 + flare * 0.35));
    jw.glow(c, (42. + 80. * u) * m, fade(col, u * 0.48));
    if calm {
        return;
    }
    if rare {
        for i in 0..12 {
            let a = i as f32 * TAU / 12. + t * 0.22;
            let (d, n) = (Vec2::from_angle(a), Vec2::from_angle(a + TAU / 4.));
            let end = c + d * 130. * m;
            super::super::quad(
                c + d * 30. * m,
                c + d * 32. * m,
                end + n * 9. * m,
                end - n * 9. * m,
                fade(col, 0.28 * u),
                fade(col, 0.),
            );
        }
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16. + jewel::hash(28, i) * 0.32;
        let travel = ease(t / (0.40 + 0.50 * jewel::hash(29, i)));
        let at = c + Vec2::from_angle(a) * (23. + 100. * travel) * m;
        let r = (1. - travel) * 7. + if rare { 2. } else { 0. };
        glint(at, r * u * m, fade(if i % 3 == 0 { WHITE } else { col }, u));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_is_private_until_spill_and_beats_fire_once_even_on_a_slow_frame() {
        let _serial = crate::ui::local::serial();
        for gift in [Gift::One, Gift::Two, Gift::Rare, Gift::Handmade] {
            let mut p = Preview::new(gift);
            let mut beats = Vec::new();
            let mut frame = |now, tap, hit| p.advance(now, tap, hit, false, false, |b| beats.push(b)).unwrap();
            assert!(frame(0., false, false).hint);
            assert!(frame(0.4, true, true).open.is_none());
            assert!(frame(0.7, true, false).open.is_none());
            assert_eq!(frame(1., true, true).thought(), "i made you|something!");
            assert!(frame(1.41, true, true).reveal().is_none());
            assert_eq!(frame(1.83, false, false).reveal().unwrap().0, gift);
            frame(1.94, false, false);
            let mut expected = vec![Beat::Arrive, Beat::Wobble, Beat::Open, Beat::Burst(gift)];
            if gift == Gift::Handmade {
                expected.push(Beat::JackpotSting);
            }
            assert_eq!(beats, expected);
        }
    }

    #[test]
    fn a_settled_gift_can_close_anywhere_and_replay_cycles_all_five_wrappings() {
        let _serial = crate::ui::local::serial();
        let mut p = Preview::new(Gift::Two);
        for i in 0..6 {
            let start = i as f32 * 4.;
            let mut frame = |offset, tap, hit, replay| {
                p.advance(start + offset, tap, hit, replay, true, |b| assert_ne!(b, Beat::Wobble))
            };
            let arrive = frame(0., i > 0, false, i > 0).unwrap();
            assert_eq!(arrive.wrapping, i % Wrapping::COUNT);
            assert_eq!(arrive.hint, i == 0);
            frame(0.8, true, true, false);
            frame(1.4, true, false, false);
            assert!(frame(2.6, true, false, false).is_some()); // swallow the closing tap
            assert!(frame(2.7, false, false, false).is_none());
        }
    }
}
