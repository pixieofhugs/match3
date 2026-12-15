//! Register the movable pieces against Molly's five original parcel drawings.
//! Each piece keeps the source canvas, so assembling them at rest reproduces the pick.
use super::*;
use std::cell::OnceCell;

struct Cut {
    pixels: &'static [u8],
    bow_end: usize,
    lid_end: usize,
    ribbon: (usize, usize),
    // Source-pixel rows along the loose tails: y, outer and inner distance from the knot.
    tails: &'static [(usize, f32, f32)],
    round: bool,
}

const CUTS: [Cut; 5] = [
    Cut {
        pixels: include_bytes!("../../../../art/luck/gift-pink.png"),
        bow_end: 82,
        lid_end: 150,
        ribbon: (144, 199),
        tails: &[(82, 31., 3.), (102, 38., 7.), (129, 43., 10.), (136, 39., 11.), (142, 25., 10.), (151, 14., 11.)],
        round: false,
    },
    Cut {
        pixels: include_bytes!("../../../../art/luck/gift-lavender.png"),
        bow_end: 80,
        lid_end: 147,
        ribbon: (147, 206),
        tails: &[(80, 29., 6.), (100, 28., 9.), (121, 29., 8.), (137, 33., 12.), (148, 36., 20.), (163, 42., 39.)],
        round: false,
    },
    Cut {
        pixels: include_bytes!("../../../../art/luck/gift-mint.png"),
        bow_end: 86,
        lid_end: 111,
        ribbon: (143, 184),
        tails: &[],
        round: true,
    },
    Cut {
        pixels: include_bytes!("../../../../art/luck/gift-mint-plain.png"),
        bow_end: 86,
        lid_end: 111,
        ribbon: (141, 182),
        tails: &[(86, 29., 6.), (103, 25., 8.), (122, 24., 9.), (145, 30., 11.), (151, 32., 15.), (162, 37., 33.)],
        round: true,
    },
    Cut {
        pixels: include_bytes!("../../../../art/luck/gift-cream.png"),
        bow_end: 81,
        lid_end: 149,
        ribbon: (149, 207),
        tails: &[],
        round: false,
    },
];

pub(super) struct Wrapping {
    body: Texture2D,
    lid: Texture2D,
    bow: Texture2D,
    ribbon: Texture2D,
    lip: f32,
}

thread_local! {
    static WRAPS: [OnceCell<Wrapping>; CUTS.len()] = const { [const { OnceCell::new() }; CUTS.len()] };
    static OVERALLS: OnceCell<Texture2D> = const { OnceCell::new() };
}

impl Wrapping {
    pub(super) const COUNT: usize = CUTS.len();
    pub(super) fn with(index: usize, f: impl FnOnce(&Self)) {
        WRAPS.with(|slots| f(slots[index].get_or_init(|| Self::cut(&CUTS[index]))));
    }

    fn cut(cut: &Cut) -> Self {
        let src = Image::from_file_with_format(cut.pixels, Some(ImageFormat::Png)).expect("gift wrapping");
        let (w, h) = (src.width(), src.height());
        let blank = Image::gen_image_color(src.width, src.height, BLANK);
        let (mut body, mut lid, mut bow, mut ribbon) = (blank.clone(), blank.clone(), blank.clone(), blank);
        for y in 0..h {
            let tail_width = cut.tails.windows(2).find(|pair| (pair[0].0..pair[1].0).contains(&y)).map(|pair| {
                let [(a, outer_a, inner_a), (b, outer_b, inner_b)] = [pair[0], pair[1]];
                let u = (y - a) as f32 / (b - a) as f32;
                (inner_a + u * (inner_b - inner_a))..=(outer_a + u * (outer_b - outer_a))
            });
            for x in 0..w {
                let i = y * w + x;
                let mut pixel = src.get_image_data()[i];
                // A round hatbox shows its top at the sides of the bow.
                let in_bow = if cut.round {
                    let inside_loop = (w / 12..w - w / 12).contains(&x);
                    inside_loop && y < cut.bow_end && !(pixel[1] > pixel[0] && pixel[1] > pixel[2])
                } else {
                    y < cut.bow_end && (w / 10..w - w / 10).contains(&x)
                };
                let in_tail = tail_width.as_ref().is_some_and(|span| span.contains(&(x as f32 - w as f32 * 0.5).abs()));
                let in_band = if cut.round {
                    (cut.ribbon.0..cut.ribbon.1).contains(&y)
                } else {
                    (cut.ribbon.0..cut.ribbon.1).contains(&x)
                };
                if in_bow || in_tail {
                    bow.get_image_data_mut()[i] = pixel;
                    if y < cut.bow_end && (!cut.round || y < w / 5) {
                        continue;
                    }
                    pixel = if in_band && !cut.round {
                        src.get_image_data()[(h / 2) * w + x]
                    } else {
                        src.get_image_data()[y * w + w / 3]
                    };
                }
                if in_band && y >= cut.bow_end {
                    ribbon.get_image_data_mut()[i] = pixel;
                    // Restore the paper behind the strip from the adjacent unprinted paper.
                    pixel = if cut.round {
                        src.get_image_data()[(cut.ribbon.1 + 2) * w + x]
                    } else {
                        src.get_image_data()[y * w + cut.ribbon.1 + 8]
                    };
                }
                if y < cut.lid_end {
                    lid.get_image_data_mut()[i] = pixel;
                } else {
                    body.get_image_data_mut()[i] = pixel;
                }
            }
        }
        Self {
            body: Texture2D::from_image(&body),
            bow: Texture2D::from_image(&bow),
            ribbon: Texture2D::from_image(&ribbon),
            lid: Texture2D::from_image(&lid),
            lip: cut.lid_end as f32 / h as f32,
        }
    }

    pub(super) fn mouth(&self, p: &Pose) -> Vec2 {
        p.at + vec2(0., (self.lip - 0.5) * self.body.height() / self.body.width() * p.w)
    }

    pub(super) fn draw(&self, p: &Pose, light: Color) {
        let lift = ease((p.open - 0.32) / 0.52);
        let tug = ease(p.open / 0.28);
        let peel = ease((p.open - 0.17) / 0.47);
        let fly = if p.calm { 0. } else { 1. };
        let layer = |tex: &Texture2D, dx: f32, dy: f32, angle: f32, sx: f32, sy: f32, alpha: f32| {
            let size = vec2(p.w * sx * (1. + p.squash), p.w * tex.height() / tex.width() * sy * (1. - p.squash));
            let at = p.at + vec2(dx, dy) * p.w;
            draw_texture_ex(
                tex,
                at.x - size.x / 2.,
                at.y - size.y / 2.,
                fade(WHITE, alpha * p.alpha),
                DrawTextureParams { dest_size: Some(size), rotation: angle + p.wob * 0.05, ..Default::default() },
            );
        };
        layer(&self.body, 0., 0., 0., 1., 1., 1.);
        if lift > 0. {
            let lip = self.mouth(p);
            draw_ellipse(lip.x, lip.y, p.w * 0.45, p.w * 0.065, 0., fade(PLUM, lift));
            let shine = ease((p.open - SPILL) / 0.24);
            for i in 1..=5 {
                let r = 1. - i as f32 * 0.12;
                draw_ellipse(lip.x, lip.y + p.w * 0.006, p.w * 0.44 * r, p.w * 0.05 * r, 0., fade(light, shine * 0.19));
            }
            draw_ellipse_lines(
                lip.x,
                lip.y,
                p.w * 0.45,
                p.w * 0.065,
                0.,
                p.w * 0.018,
                fade(mix(SILVER_PALE, light, ease((p.open - SPILL) / 0.3)), lift),
            );
        }
        layer(
            &self.lid,
            fly * 0.78 * lift,
            fly * (-0.90 * lift + 0.27 * lift * lift),
            fly * 1.65 * lift,
            1.,
            1.,
            1. - ease((p.open - 0.55) / 0.31),
        );
        layer(
            &self.ribbon,
            -fly * 0.64 * peel,
            -fly * 0.33 * peel,
            -fly * 1.28 * peel,
            1.,
            1. - fly * 0.40 * peel,
            1. - peel,
        );
        let slack = fly * 0.12 * (tug * TAU / 2.).sin();
        layer(
            &self.bow,
            -fly * 0.84 * peel,
            -fly * (0.10 * tug + 0.42 * peel),
            -fly * 1.12 * peel - p.wob * 0.025,
            1. + slack,
            1. - slack,
            1. - ease((p.open - 0.44) / 0.34),
        );
    }
}

pub(super) struct Pose {
    at: Vec2,
    w: f32,
    squash: f32,
    wob: f32,
    open: f32,
    calm: bool,
    alpha: f32,
}
impl Pose {
    pub(super) fn new(at: Vec2, w: f32, squash: f32, wob: f32, open: f32, calm: bool, alpha: f32) -> Self {
        Self { at, w, squash, wob, open, calm, alpha }
    }
}

/// Trace just the garment from the prototype overalls art, in the 300 × 438 reference frame.
/// Straps and bib are separate strips so the neckline stays open on its luminous hanger.
pub(super) fn outfit(jw: &Jewels, c: Vec2, m: f32, alpha: f32) {
    use crate::ui::light::{arc, light};
    let sc = 0.73 * m;
    let point = |x, y| c + vec2(x - 150., y - 183.) * sc;
    let shoulder = point(150., 88.);
    let mut hook = arc(shoulder - vec2(0., 7.) * m, 5. * m, 5. * m, std::f32::consts::PI, TAU, 12);
    hook.push(shoulder + vec2(0., 4.) * m);
    light(&hook, 1., SILVER_PALE, alpha, m);
    light(
        &[point(111., 115.), shoulder + vec2(0., 4.) * m, point(189., 115.), point(111., 115.)],
        1.,
        SILVER_PALE,
        alpha,
        m,
    );
    jw.glow(c, 78. * m, fade(PINK, 0.35 * alpha));
    OVERALLS.with(|slot| {
        let tex = slot.get_or_init(|| {
            Texture2D::from_file_with_format(
                include_bytes!("../../../../art/bumbleina/body-overalls.png"),
                Some(ImageFormat::Png),
            )
        });
        let mut mesh = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: Some(tex.clone()) };
        for strip in [
            &[(101., 129., 136.), (124., 131., 138.)][..],
            &[(102., 172., 181.), (124., 166., 174.)],
            &[
                (122., 132., 173.),
                (152., 124., 178.),
                (176., 120., 182.),
                (197., 115., 187.),
                (230., 110., 192.),
                (254., 103., 198.),
                (268., 104., 196.),
                (273., 122., 180.),
            ],
        ] {
            for (i, &(y, l, r)) in strip.iter().enumerate() {
                for x in [l, r] {
                    let p = point(x, y);
                    mesh.vertices.push(Vertex::new(p.x, p.y, 0., x / 300., y / 438., fade(WHITE, alpha)));
                }
                if i > 0 {
                    let n = mesh.vertices.len() as u16 - 4;
                    mesh.indices.extend([n, n + 1, n + 3, n, n + 3, n + 2]);
                }
            }
        }
        draw_mesh(&mesh);
    });
}
