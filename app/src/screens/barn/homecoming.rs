//! Building a home (#448): a learned blueprint's ghost fills from the floor up as its materials are swished in, the
//! built home waits for the next paid focus, and the animal walks in on the first Barn visit after it and is named.
//! The save holds every step (`coven_meta::barn::Stage`); this only draws it and pays it.
use crate::store::Store;
use crate::ui::motion;
use super::*;
use crate::ui::light;
use coven_meta::barn::{Lack, Need, Stage};

mod blueprint;
mod visitor;
pub(super) use visitor::shimmer_texture;

const SURGE: f32 = 0.86;
/// Each home's name on its plaque and locket.
pub(super) const HOMES: [&str; 4] = ["coop", "cow stall", "hive", "cloud pen"];
/// The other two name chips; the first is the animal's default (`NAMES`).
const CHIPS: [[&str; 2]; 4] = [["Peep", "Button"], ["Biscuit", "Moonmilk"], ["Honeydew", "Buzzbean"], ["Cirrus", "Puffin"]];

/// The home's last word: "stall", "hive", "pen".
fn noun(a: Animal) -> &'static str {
    HOMES[a as usize].rsplit(' ').next().unwrap_or("home")
}

/// How far the build line has climbed: each material counts its share of the whole bill.
struct Build {
    paid: [bool; 2],
    weight: [u32; 2],
    from: f32,
    at: f32,
}
impl Build {
    /// `a`'s home with `paid` materials in; a home with one material has the second one paid and weightless.
    fn new(a: Animal, paid: [bool; 2]) -> Self {
        let needs = a.needs();
        let mut b = Self { paid: [0, 1].map(|i| paid[i] || i >= needs.len()), weight: [0, 1].map(|i| needs.get(i).map_or(0, |n| n.count())), from: 0., at: -9. };
        b.from = b.target();
        b
    }

    fn target(&self) -> f32 {
        let total: u32 = self.weight.iter().sum();
        let paid: u32 = self.paid.iter().zip(self.weight).filter(|(paid, _)| **paid).map(|(_, n)| n).sum();
        paid as f32 / total.max(1) as f32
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

/// What the Barn does after a frame of this view.
pub(crate) enum Next {
    Stay(Option<Event>),
    /// Back to the Barn's own row, on this animal if there is one.
    Leave(Option<Animal>),
}

pub(crate) struct Homecoming {
    animal: Option<Animal>,
    build: Build,
    visit: Visit,
    shimmer: bool,
}

/// How much of `a`'s bill is paid, for its locket's ring.
pub(crate) fn share(barn: &coven_meta::barn::Barn, a: Animal) -> f32 {
    Build::new(a, barn.paid[a as usize]).target()
}

/// Desktop testing (a SIGILS_BANK run): `SIGILS_BARN=build|fill|built|arrive` sets the save to that step of the cow stall,
/// so the saved-state screens can be shot. The animal whose view to open.
pub(crate) fn seed(save: &mut Save, step: &str) -> Option<Animal> {
    let a = Animal::Cow;
    if !["build", "fill", "built", "arrive", "shimmer", "shimmer-home"].contains(&step) {
        return None;
    }
    save.research.learned.push(a.study());
    (save.garden.hay, save.garden.mana[coven_meta::barn::SUN as usize]) = (7, 12);
    let pay = match step {
        "build" => 0,
        "fill" => 1,
        _ => 2,
    };
    for i in 0..pay {
        _ = save.barn.pay(a, i, &mut save.garden, &save.research);
    }
    if step != "build" && step != "fill" && step != "built" {
        save.barn.credit(1, save.progress.level());
    }
    save.barn.shimmer[a as usize] = step.starts_with("shimmer");
    if step == "shimmer-home" {
        save.barn.move_in(a, "");
    }
    Some(a)
}

impl Homecoming {
    pub(crate) fn new() -> Self {
        Self { animal: None, build: Build::new(Animal::Hen, [true; 2]), visit: Visit::Build, shimmer: false }
    }

    /// Starts the view of `a`'s home from where the save is.
    fn open(&mut self, save: &Save, a: Animal) {
        let stage = save.barn.stages[a as usize];
        self.animal = Some(a);
        self.shimmer = save.barn.shimmer[a as usize];
        self.build = Build::new(a, if stage == Stage::Empty { save.barn.paid[a as usize] } else { [true; 2] });
        self.visit = if stage == Stage::Due { Visit::Enter } else { Visit::Build };
    }

    /// Re-reads the save when the view shows another home, or still shows building after a focus made its animal due.
    fn sync(&mut self, save: &Save, a: Animal) {
        if self.animal != Some(a) || (save.barn.stages[a as usize] == Stage::Due && matches!(self.visit, Visit::Build)) {
            self.open(save, a);
        }
    }

    pub(crate) fn draw(&mut self, save: &mut Save, store: &Store, jw: &Jewels, a: Animal) -> Next {
        self.sync(save, a);
        if save.barn.stages[a as usize] == Stage::Home && !matches!(self.visit, Visit::Named(..)) {
            self.animal = None;
            return Next::Leave(Some(a));
        }
        let k = Mock::new();
        let (m, now, calm) = (k.m, get_time() as f32, motion::reduced());
        let needs = a.needs();
        let gem = needs.iter().find_map(|n| if let Need::Mana(c, _) = n { Some(*c) } else { None }).unwrap_or(SUN);
        let back = header(jw, &k, "the barn", true, Some((gem, save.garden.mana[gem as usize])));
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
        basket(r, a, 0, m);
        if age.is_none() {
            blueprint::draw(jw, r, &pts, &self.build, now, m, calm);
        }
        let gem_on = if age.is_some() || ready { SUN as usize } else { Gem::ROSE };
        place::hero_frame(jw, &pts, gem_on, m, now);
        let pending = age.is_none() && !ready;
        if pending && self.build.paid != [true; 2] {
            for (i, need) in needs.iter().enumerate() {
                let c = vec2(r.center().x + (i as f32 - (needs.len() - 1) as f32 / 2.) * 78. * m, r.bottom() - 72. * m);
                let alpha = if self.build.paid[i] { 0.45 } else { 1. };
                jw.glow(c, 32. * m, fade(BLUSH, alpha * 0.3));
                light::dot(c, 23. * m, fade(PLATE_EDGE, 0.95));
                light::ring(c, 23. * m, 1.5 * m, fade(if self.build.paid[i] { STAR_GOLD } else { BLUSH }, alpha));
                material(jw, *need, c, 25. * m, now);
                let count = if self.build.paid[i] { "\u{2713}".into() } else { format!("{}/{}", need.have(&save.garden).min(need.count()), need.count()) };
                text(Style::Caption.px(13. * m).tint(CREAM), &count, c + vec2(0., 39. * m), 0.5);
            }
        }
        let arrival = age.unwrap_or(0.);
        if matches!(self.visit, Visit::Walking(_)) && arrival >= visitor::LAND {
            let cloud_rect = k.r(72., 214., 127., 68.);
            let found = format!("the {}!", noun(a));
            let words = if self.shimmer { ["oh! they", "shimmer!"] } else { ["someone found", found.as_str()] };
            cloud(&k, cloud_rect, &words, cloud_rect.y + 12. * m, k.p(169., 351.));
        }
        let home = HOMES[a as usize];
        let names = [NAMES[a as usize], CHIPS[a as usize][0], CHIPS[a as usize][1]];
        match self.visit {
            Visit::Named(..) if self.shimmer => place::plaque(r, &format!("shimmer {}!", a.name()), "kept in your herbarium", m),
            Visit::Named(name, _) => place::plaque(r, name, "at home in the barn", m),
            Visit::Walking(start) if arrival >= visitor::NAMES_AT => {
                for (i, name) in names.into_iter().enumerate() {
                    let chip = k.r(31. + i as f32 * 111., 554., 105., 38.);
                    Pill::secondary(chip, name).paint();
                    if control::tap(chip, None).tapped && save.barn.move_in(a, name) {
                        store.write(save);
                        crate::log::log("barn_home", &format!("animal={} step=named", a.name()));
                        self.visit = Visit::Named(name, start);
                    }
                }
            }
            Visit::Walking(_) => place::plaque(r, "meadow door", "someone is on their way", m),
            _ if ready => place::plaque(r, home, "someone comes after your next focus", m),
            _ => place::plaque(r, home, &format!("swish the materials into the {}", noun(a)), m),
        }
        let mut leave = None;
        // the row: everyone living here, then this home's locket, then the meadow door
        let living: Vec<Animal> = save.barn.living(save.progress.level().max(Animal::Hen.arrives())).filter(|&b| b != a).collect();
        for (i, &b) in living.iter().enumerate() {
            let c = lockets(&k, i);
            let lit = save.barn.stall(b).lit > 0;
            let tap = Locket::new(c, 25. * m, if save.barn.shimmered(b) { Gem::VIOLET } else if lit { SUN as usize } else { 5 })
                .draw(jw, &|p| beast(b, save.barn.shimmered(b), p + vec2(0., 13. * m), 36. * m, 0., 0., 1.))
                .tapped;
            place::caption(c, 25. * m, super::name(&save.barn, b), false, 1., m);
            if tap {
                leave = Some(Some(b));
            }
        }
        let c = lockets(&k, living.len());
        Locket::new(c, 29. * m, if self.shimmer && age.is_some_and(|t| t >= visitor::LAND) { Gem::VIOLET } else { gem_on }).ring(true).draw(jw, &|p| {
            if age.is_some_and(|t| t >= visitor::LAND) {
                beast(a, self.shimmer, p + vec2(0., 16. * m), 39. * m, 0., 0., 1.);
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
        let meadow = lockets(&k, living.len() + 1);
        if ready || age.is_some() {
            let pulse = if calm { 0. } else { (now * 2.8).sin() * 0.10 };
            jw.glow(meadow, 52. * m, fade(STAR_GOLD, 0.40 + pulse));
        }
        door(jw, &k, meadow, 25. * m, now);
        let mut ev = None;
        match self.visit {
            Visit::Build if ready => {
                if place::plate(jw, &k, "start a focus", SUN as usize, 9., State::Normal) {
                    ev = Some(Event::OpenFocus);
                }
            }
            Visit::Build => {
                let paid = self.build.paid;
                let have = |i: usize| needs[i].have(&save.garden);
                let used = swish::tray(jw, &k, 46, needs.len(), r, &|i| !paid[i] && have(i) >= needs[i].count(), &|i, p, scale, held| {
                    if scale <= 0. {
                        return;
                    }
                    material(jw, needs[i], p, 30. * m * scale, now);
                    if !held {
                        text(
                            Style::Caption.px(13. * m).tint(if paid[i] { LABEL } else { CREAM }),
                            &format!("{} \u{b7} {}", label(needs[i]), have(i)),
                            p + vec2(0., 47. * m),
                            0.5,
                        );
                    }
                });
                if let Some(i) = used {
                    match save.barn.pay(a, i, &mut save.garden, &save.research) {
                        Ok(()) => {
                            self.build.pay(i, now);
                            store.write(save);
                            crate::log::log("barn_home", &format!("animal={} step=paid{i}", a.name()));
                        }
                        Err(Lack::Short) => why_not(&format!("the {} needs {} {} \u{2728}", noun(a), needs[i].count(), label(needs[i]))),
                        Err(_) => {}
                    }
                }
            }
            Visit::Named(..) if place::plate(jw, &k, "to the barn", SUN as usize, 9., State::Normal) => {
                self.animal = None;
                leave = Some(Some(a));
            }
            _ => {}
        }
        match leave {
            Some(to) => Next::Leave(to),
            None => Next::Stay(ev.or(back.then_some(Event::Back))),
        }
    }
}

/// A material's name on its bubble and the tray.
fn label(n: Need) -> &'static str {
    match n {
        Need::Hay(_) => "hay",
        Need::Mana(c, _) => colour_name(c),
        Need::Flowers(_) => "flowers",
    }
}

fn material(jw: &Jewels, need: Need, c: Vec2, size: f32, now: f32) {
    match need {
        Need::Mana(colour, _) => jw.draw(colour, c, size * 0.44, now, 0, Pose::default()),
        Need::Flowers(_) => {
            for i in 0..5 {
                let p = c + Vec2::from_angle(TAU * i as f32 / 5.) * size * 0.3;
                light::dot(p, size * 0.2, BLUSH);
            }
            light::dot(c, size * 0.17, STAR_GOLD);
        }
        Need::Hay(_) => {
            let r = Rect::new(c.x - size * 0.6, c.y - size * 0.38, size * 1.2, size * 0.76);
            rrect_fill(r, size * 0.14, |u| mix(BALE_TOP, BRASS, u));
            for x in [r.x + r.w * 0.25, r.x + r.w * 0.75] {
                light::line(vec2(x, r.y), vec2(x, r.bottom()), size * 0.065, BALE_BAND);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_built_home_seen_before_the_focus_walks_its_animal_in_after_it() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.barn.stages[Animal::Cow as usize] = Stage::Built;
        let mut h = Homecoming::new();
        h.sync(&save, Animal::Cow);
        assert!(matches!(h.visit, Visit::Build), "built and waiting: \"start a focus\"");
        save.barn.credit(25, save.progress.level());
        h.sync(&save, Animal::Cow);
        assert!(matches!(h.visit, Visit::Enter), "the focus came: the cow walks in without a restart");
    }

    #[test]
    fn a_shimmer_arrival_opens_as_a_shimmer_and_logs_once_named() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        assert_eq!(seed(&mut save, "shimmer"), Some(Animal::Cow));
        let mut h = Homecoming::new();
        h.sync(&save, Animal::Cow);
        assert!(h.shimmer && matches!(h.visit, Visit::Enter));
        assert!(!save.barn.shimmered(Animal::Cow));
        assert!(save.barn.move_in(Animal::Cow, "Clover") && save.barn.shimmered(Animal::Cow));
    }

    #[test]
    fn two_fast_swishes_continue_from_the_visible_line_and_pay_each_material_once() {
        let _serial = crate::ui::local::serial();
        let mut b = Build::new(Animal::Cow, [false; 2]);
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

    #[test]
    fn a_home_with_one_material_is_whole_when_it_is_paid() {
        let _serial = crate::ui::local::serial();
        let mut b = Build::new(Animal::Sheep, [false; 2]);
        assert_eq!((b.target(), b.paid), (0., [false, true]));
        b.pay(0, 1.);
        assert_eq!(b.target(), 1.);
        assert!(b.ready(2.));
    }

    #[test]
    fn a_half_paid_stall_opens_with_its_line_where_the_save_left_it() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        assert_eq!(seed(&mut save, "fill"), Some(Animal::Cow));
        assert_eq!(save.barn.paid[Animal::Cow as usize], [true, false]);
        assert_eq!(share(&save.barn, Animal::Cow), 5. / 11.);
        assert_eq!(seed(&mut Save::new(), "nonsense"), None);
    }
}
