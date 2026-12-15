//! The hand and iris positions are in the original 348 px wide drawings.
//! Move their ink locally so a cuff stays joined and an eye stays inside its lashes.
use super::*;

pub(crate) enum Reaction {
    Hello,
    WelcomeBack,
    LookUp,
}

struct Detail {
    center: Vec2,
    radius: Vec2,
    travel: Vec2,
}

impl Detail {
    fn new(x: f32, y: f32, rx: f32, ry: f32, dx: f32, dy: f32) -> Self {
        Self {
            center: vec2(x, y),
            radius: vec2(rx, ry),
            travel: vec2(dx, dy),
        }
    }

    fn offset(&self, p: Vec2) -> Vec2 {
        let r = ((p - self.center) / self.radius).length();
        // The middle moves together. Feather the motion to zero at the cuff or lid.
        let t = ((1. - r) / 0.72).clamp(0., 1.);
        self.travel * (t * t * (3. - 2. * t))
    }
}

impl Reaction {
    fn act(&self) -> Act {
        match self {
            Self::Hello => Act::Main,
            Self::WelcomeBack => Act::Reunion,
            Self::LookUp => Act::OutOfMoves,
        }
    }

    fn details(&self, art: Art) -> (Detail, Option<Detail>) {
        let d = Detail::new;
        match (self, art) {
            (Self::Hello, Art::Girl) => (d(87., 224., 42., 39., -17., -10.), None),
            (Self::Hello, Art::Neutral) => (d(299., 185., 47., 50., -18., -14.), None),
            (Self::Hello, Art::Boy) => (d(242., 257., 42., 41., 16., -14.), None),
            (Self::WelcomeBack, Art::Girl) => (
                d(104., 203., 35., 31., -9., -12.),
                Some(d(262., 228., 39., 36., 10., -16.)),
            ),
            (Self::WelcomeBack, Art::Neutral) => (
                d(70., 224., 49., 41., -12., -17.),
                Some(d(243., 237., 35., 32., 10., -11.)),
            ),
            (Self::WelcomeBack, Art::Boy) => (
                d(85., 228., 36., 35., -10., -13.),
                Some(d(262., 278., 40., 38., 11., -16.)),
            ),
            (Self::LookUp, Art::Girl) => (
                d(101., 138., 12., 14., 4., -4.),
                Some(d(142., 134., 13., 15., 4., -5.)),
            ),
            (Self::LookUp, Art::Neutral) => (
                d(112., 159., 15., 20., 5., -6.),
                Some(d(176., 145., 19., 20., 6., -6.)),
            ),
            (Self::LookUp, Art::Boy) => (
                d(109., 169., 13., 18., 5., -5.),
                Some(d(171., 157., 17., 19., 6., -6.)),
            ),
        }
    }

    fn pose(&self, t: f32) -> (f32, f32) {
        let ease = |a: f32, b: f32| {
            let x = ((t - a) / (b - a)).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        match self {
            Self::Hello => {
                let wrist = ease(0.38, 0.65) - 1.65 * ease(0.65, 0.91) + 1.47 * ease(0.91, 1.13)
                    - 1.00 * ease(1.13, 1.42)
                    + 0.18 * ease(1.42, 1.67);
                (wrist, ease(0.32, 0.68) - ease(1.09, 1.68))
            }
            Self::WelcomeBack => {
                let reach = -0.23 * ease(0.32, 0.49) + 1.23 * ease(0.49, 0.81)
                    - 1.15 * ease(1.02, 1.43)
                    + 0.15 * ease(1.43, 1.72);
                (reach, ease(0.40, 0.84) - ease(1., 1.70))
            }
            Self::LookUp => (
                ease(0.70, 0.91) - ease(1.84, 2.10),
                ease(0.76, 1.08) - ease(1.89, 2.30),
            ),
        }
    }
}

/// Mesh lines are dense only across the moving details. The rest of the sprite
/// follows the lean as a rigid drawing.
fn cuts(edge: f32, center: f32, radius: f32, other: Option<(f32, f32)>) -> Vec<f32> {
    let mut lines = vec![0., edge];
    for (c, r) in std::iter::once((center, radius)).chain(other) {
        for i in -5..=5 {
            lines.push((c + r * i as f32 / 5.).clamp(0., edge));
        }
    }
    lines.sort_by(f32::total_cmp);
    lines.dedup();
    lines
}

pub(crate) fn draw(art: Art, reaction: Reaction, frame: Rect) -> Rect {
    let (t, leaving) = crate::ui::motion::arrival();
    let act = reaction.act();
    if leaving || crate::ui::motion::reduced() || !(0.32..2.30).contains(&t) {
        return super::draw(art, act, frame);
    }
    let (gesture, lean) = reaction.pose(t);
    let tx = tex(act, art);
    let size = tx.size();
    let at = fit(frame, size);
    let (a, b) = reaction.details(art);
    let xs = cuts(
        size.x,
        a.center.x,
        a.radius.x,
        b.as_ref().map(|d| (d.center.x, d.radius.x)),
    );
    let ys = cuts(
        size.y,
        a.center.y,
        a.radius.y,
        b.as_ref().map(|d| (d.center.y, d.radius.y)),
    );
    let (angle, lift) = match reaction {
        Reaction::Hello => (if art == Art::Girl { -0.045 } else { 0.045 }, -6.),
        Reaction::WelcomeBack => (-0.048, -13.),
        Reaction::LookUp => (0.067, -4.),
    };
    let pivot = size * vec2(0.5, 0.72);
    let rot = Vec2::from_angle(angle * lean);
    let transform = |p: Vec2| {
        at.point() + (pivot + rot.rotate(p - pivot) + vec2(0., lift * lean)) * (at.w / size.x)
    };
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(xs.len() * ys.len()),
        indices: Vec::with_capacity((xs.len() - 1) * (ys.len() - 1) * 6),
        texture: Some(tx),
    };
    for (row, &y) in ys.iter().enumerate() {
        for (col, &x) in xs.iter().enumerate() {
            let p = vec2(x, y);
            let q = transform(
                p + (a.offset(p) + b.as_ref().map_or(Vec2::ZERO, |d| d.offset(p))) * gesture,
            );
            mesh.vertices
                .push(Vertex::new(q.x, q.y, 0., x / size.x, y / size.y, WHITE));
            if row > 0 && col > 0 {
                let i = (row * xs.len() + col) as u16;
                let top = i - xs.len() as u16;
                mesh.indices
                    .extend_from_slice(&[top - 1, top, i, top - 1, i, i - 1]);
            }
        }
    }
    crate::stage::draw_mesh(&mesh);
    crate::screens::speaker(transform(size * vec2(0.5, 0.28)));
    at
}
