//! Playable #1062/#1063 motion study. A test bank supplies the two material payments
//! and the first visit after focus until #448 supplies those events from the save.
use crate::dev::dev;
use crate::ui::motion;
use super::*;
use crate::ui::light;
use std::cell::OnceCell;

mod blueprint;
mod visitor;

const SURGE: f32 = 0.86;
const MATERIALS: [u32; 2] = [5, 6];

#[derive(Default)]
struct Build {
    paid: [bool; 2],
    from: f32,
    at: f32,
}
impl Build {
    fn target(&self) -> f32 {
        let total: u32 = MATERIALS.iter().sum();
        let paid: u32 = self.paid.iter().zip(MATERIALS).filter(|(paid, _)| **paid).map(|(_, n)| n).sum();
        paid as f32 / total as f32
    }

    fn progress(&self, now: f32) -> f32 {
        self.from + (self.target() - self.from) * ease((now - self.at) / SURGE)
    }

    fn pay(&mut self, i: usize, now: f32) {
        if !self.paid[i] {
            self.from = self.progress(now);
            self.at = now;
            self.paid[i] = true;
        }
    }
    fn ready(&self, now: f32) -> bool {
        self.paid == [true; 2] && now >= self.at + SURGE
    }
}

enum Visit {
    Build,
    Enter,
    Walking(f32),
    Named(&'static str, f32),
}

pub(crate) struct Preview {
    build: Build,
    visit: Visit,
    animal: Animal,
    shimmer: bool,
    rare_art: OnceCell<Texture2D>,
}

impl Preview {
    pub(crate) fn from_env() -> Option<Self> {
        crate::store::test_bank()?;
        let (visit, animal, shimmer) = match dev().barn.clone()?.as_str() {
            "build" => (Visit::Build, Animal::Cow, false),
            "build-shimmer" => (Visit::Build, Animal::Cow, true),
            "arrive" => (Visit::Enter, Animal::Cow, false),
            "shimmer" => (Visit::Enter, Animal::Cow, true),
            "arrive-hen" => (Visit::Enter, Animal::Hen, false),
            "shimmer-hen" => (Visit::Enter, Animal::Hen, true),
            _ => return None,
        };
        Some(Self { build: Build::default(), visit, animal, shimmer, rare_art: OnceCell::new() })
    }

    pub(crate) fn draw(&mut self, jw: &Jewels) -> Option<Event> {
        let k = Mock::new();
        let (m, now, calm) = (k.m, get_time() as f32, motion::reduced());
        let counter = 12 - if self.build.paid[1] { MATERIALS[1] } else { 0 };
        let back = header(jw, &k, "the barn", true, Some((SUN, counter)));
        lights(&k, now);
        let r = k.r(52., 100., 286., 430.);
        let pts = lancet_pts(r);
        if matches!(self.visit, Visit::Enter) {
            self.visit = Visit::Walking(now);
        }
        let age = match self.visit {
            Visit::Walking(t) => Some(now - t),
            Visit::Named(_, t) => Some(now - t),
            _ => None,
        };
        let ready = self.build.ready(now);
        stall_back(jw, &pts, r, 0., age.is_some(), None, m, now);
        if let Some(age) = age {
            self.visitor(jw, r, age, m, calm);
        }
        basket(r, self.animal, 0, m);
        if age.is_none() {
            blueprint::draw(jw, r, &pts, &self.build, now, m, calm);
        }
        let gem = if age.is_some() || ready { SUN as usize } else { Gem::ROSE };
        place::hero_frame(jw, &pts, gem, m, now);
        let pending = age.is_none() && !ready;
        if pending && self.build.paid != [true; 2] {
            for i in 0..2 {
                let c = vec2(r.center().x + (i as f32 * 2. - 1.) * 39. * m, r.bottom() - 72. * m);
                let alpha = if self.build.paid[i] { 0.45 } else { 1. };
                jw.glow(c, 32. * m, fade(BLUSH, alpha * 0.3));
                light::dot(c, 23. * m, fade(PLATE_EDGE, 0.95));
                light::ring(c, 23. * m, 1.5 * m, fade(if self.build.paid[i] { STAR_GOLD } else { BLUSH }, alpha));
                material(jw, i, c, 25. * m, now);
                let count = if self.build.paid[i] { "\u{2713}".into() } else { format!("0/{}", MATERIALS[i]) };
                text(Style::Caption.px(13. * m).tint(CREAM), &count, c + vec2(0., 39. * m), 0.5);
            }
        }
        let arrival = age.unwrap_or(0.);
        if matches!(self.visit, Visit::Walking(_)) && arrival >= visitor::LAND {
            let cloud_rect = k.r(72., 214., 127., 68.);
            cloud(&k, cloud_rect, &["someone found", "the stall!"], cloud_rect.y + 12. * m, k.p(169., 351.));
        }
        let home = if self.animal == Animal::Hen { "hen house" } else { "cow stall" };
        let names =
            if self.animal == Animal::Hen { ["Pip", "Peep", "Button"] } else { ["Clover", "Biscuit", "Moonmilk"] };
        match self.visit {
            Visit::Named(name, _) => place::plaque(r, name, "at home in the barn", m),
            Visit::Walking(start) if arrival >= visitor::NAMES_AT => {
                for (i, name) in names.into_iter().enumerate() {
                    let chip = k.r(31. + i as f32 * 111., 554., 105., 38.);
                    Pill::secondary(chip, name).paint();
                    if control::tap(chip, None).tapped {
                        self.visit = Visit::Named(name, start);
                    }
                }
            }
            Visit::Walking(_) => place::plaque(r, "meadow door", "someone is on their way", m),
            _ if ready => place::plaque(r, home, "someone comes after your next focus", m),
            _ => place::plaque(r, home, "swish the materials into the stall", m),
        }
        let c = lockets(&k, 0);
        Locket::new(c, 25. * m, SUN as usize)
            .draw(jw, &|p| beast(Animal::Hen, p + vec2(0., 13. * m), 36. * m, 0., 0., 1.));
        place::caption(c, 25. * m, "Pip", false, 1., m);
        let c = lockets(&k, 1);
        Locket::new(c, 29. * m, gem).ring(true).draw(jw, &|p| {
            if age.is_some_and(|t| t >= visitor::LAND) {
                beast(self.animal, p + vec2(0., 16. * m), 39. * m, 0., 0., 1.);
            } else {
                icon::draw(if ready { Icon::Moon(icon::Phase::CRESCENT) } else { Icon::Journal }, p, 22. * m, CREAM);
            }
        });
        if pending {
            place::progress_ring(c, 29. * m, Gem::ROSE, self.build.progress(now), m);
        }
        place::caption(
            c,
            29. * m,
            match self.visit {
                Visit::Named(n, _) => n,
                _ if ready && age.is_none() => "after focus",
                _ => home,
            },
            true,
            1.,
            m,
        );
        let meadow = lockets(&k, 2);
        if ready || age.is_some() {
            let pulse = if calm { 0. } else { (now * 2.8).sin() * 0.10 };
            jw.glow(meadow, 52. * m, fade(STAR_GOLD, 0.40 + pulse));
        }
        door(jw, &k, meadow, 25. * m, now);
        match self.visit {
            Visit::Build if ready => {
                if place::plate(jw, &k, "preview next barn visit", SUN as usize, 9., State::Normal) {
                    self.visit = Visit::Enter;
                }
            }
            Visit::Build => {
                let paid = self.build.paid;
                let used = swish::tray(jw, &k, 46, 2, r, &|i| !paid[i], &|i, p, scale, held| {
                    if scale <= 0. {
                        return;
                    }
                    material(jw, i, p, 30. * m * scale, now);
                    if !held {
                        let count = if i == 0 {
                            if paid[0] {
                                2
                            } else {
                                7
                            }
                        } else {
                            counter
                        };
                        let label = if i == 0 { "hay" } else { colour_name(SUN) };
                        text(
                            Style::Caption.px(13. * m).tint(if paid[i] { LABEL } else { CREAM }),
                            &format!("{label} · {count}"),
                            p + vec2(0., 47. * m),
                            0.5,
                        );
                    }
                });
                if let Some(i) = used {
                    self.build.pay(i, now);
                }
            }
            Visit::Named(_, _) if place::plate(jw, &k, "replay arrival", SUN as usize, 9., State::Normal) => {
                self.visit = Visit::Enter;
            }
            _ => {}
        }
        back.then_some(Event::Back)
    }
}

fn material(jw: &Jewels, i: usize, c: Vec2, size: f32, now: f32) {
    if i == 1 {
        jw.draw(SUN, c, size * 0.44, now, 0, Pose::default());
    } else {
        let r = Rect::new(c.x - size * 0.6, c.y - size * 0.38, size * 1.2, size * 0.76);
        rrect_fill(r, size * 0.14, |u| mix(BALE_TOP, BRASS, u));
        for x in [r.x + r.w * 0.25, r.x + r.w * 0.75] {
            light::line(vec2(x, r.y), vec2(x, r.bottom()), size * 0.065, BALE_BAND);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_fast_swishes_continue_from_the_visible_line_and_pay_each_material_once() {
        let _serial = crate::ui::local::serial();
        let mut b = Build::default();
        b.pay(1, 1.);
        let visible = b.progress(1.22);
        assert!(visible > 0. && visible < 6. / 11.);
        b.pay(0, 1.22);
        assert_eq!(visible, b.progress(1.22));
        b.pay(1, 1.55);
        assert_eq!(b.at, 1.22);
        assert_eq!(b.target(), 1.);
        assert!(!b.ready(2.0));
        assert!(b.ready(2.10));
    }
}
