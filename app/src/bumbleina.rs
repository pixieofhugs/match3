//! Bumbleina as a cut-out rig: a bald body per outfit, face layers, then a hair piece on top, all drawn
//! at one scale. Every hair piece owns the top of her head (skull, forehead, ears), so any hair fits any
//! outfit. Her body stands still (a whole-body bounce looked wrong); the face layers swap and the bob's
//! two side curls sway as meshes pinned along their top and face-side edges. In the dress she can wave (#25):
//! her right arm (screen-left) is a two-bone mesh (shoulder, elbow) with the hand in its own slot, and the big
//! pose change is a swap to a second drawing (`armup`), not a far rotation of the first.
//! Art comes from the art pipeline (design/bumbleina-rig.md); layers are pixel-aligned to the body images.
use macroquad::prelude::*;

/// An overlay layer and where its top-left sits on the body images, in body pixels.
struct Layer {
    tex: Texture2D,
    at: Vec2,
}

/// Her face: wink and sleepy replace the eyes (no blinking); talking still drives the mouth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Expression {
    #[default]
    Neutral,
    Wink,
    Sleepy,
    Surprised,
}

/// The tap reaction (#234), face swaps only, as (start, end, face) in seconds since the tap. A small "oh!" first
/// (anticipation), then the wink she settles into, then her rest face. The body, hands and curls never move for it.
const REACT: [(f32, f32, Expression); 2] = [(0.0, 0.3, Expression::Surprised), (0.3, 1.0, Expression::Wink)];

thread_local! {
    static POKED: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// Starts (or restarts) the tap reaction at time `now`.
pub fn poke(now: f32) {
    POKED.set(Some(now));
}

/// The face the reaction wants `age` seconds after the tap, if it is still going.
fn reaction(age: f32) -> Option<Expression> {
    REACT.iter().find(|r| (r.0..r.1).contains(&age)).map(|r| r.2)
}

pub struct Rig {
    /// One body per outfit (dress, overalls, prince), bald with the top of the head left empty. All share
    /// the same face pixels, so every face layer fits every outfit.
    bodies: [Texture2D; 3],
    pub outfit: usize,
    /// Set by whoever drives her; nothing in the game sets it yet. Dev preview: SIGILS_FACE=wink|sleepy|surprised.
    pub expression: Expression,
    /// Hair pieces (bob, short, long, wavy), full body-sized images.
    hairs: [Texture2D; 4],
    pub hair: usize,
    /// The bob's side curls per outfit: [left, right]. Cut out by tools/art/split_hair.py at CURL_AT.
    curls: [[Texture2D; 2]; 3],
    /// Wave drawings per outfit; None where the arm is still part of the body art (#25: dress only so far).
    arms: [Option<Arm>; 3],
    eyes_closed: Layer,
    eyes_wink: Layer,
    eyes_sleepy: Layer,
    mouth_half: Layer,
    mouth_open: Layer,
    mouth_surprised: Layer,
}

/// The wave's drawings, cut by tools/art/split_arm.py (rest arm, cuff) and tools/art/wave_art.py (the rest).
struct Arm {
    /// The arm as first drawn, closed hand, at ARM_AT.
    rest: Texture2D,
    /// The sleeve cuff, cut from the uncut art at ARM_AT and drawn over whichever arm shows.
    cuff: Texture2D,
    /// Raised arm, forearm up, hand cut off at the wrist, at UP_AT.
    up: Texture2D,
    /// Open hand palm out, and the same hand tilted outward for the ends of a swing, both at HAND_AT.
    hand: Texture2D,
    hand_tilt: Texture2D,
}

const ARM_AT: Vec2 = vec2(80.0, 370.0);
const UP_AT: Vec2 = vec2(112.0, 200.0);
const HAND_AT: Vec2 = vec2(156.0, 236.0);
/// The joints in each drawing, in body pixels: shoulder, elbow, wrist.
const SHOULDER: Vec2 = vec2(314.0, 396.0);
const REST_BONES: [Vec2; 3] = [SHOULDER, vec2(238.0, 464.0), vec2(170.0, 503.0)];
const UP_BONES: [Vec2; 3] = [SHOULDER, vec2(218.0, 410.0), vec2(212.0, 338.0)];
/// Half-width of the elbow's smoothstep blend between the bones, in body pixels.
const ELBOW_BLEND: f32 = 14.0;
/// Mesh cells per arm drawing side; ~11 body px each keeps one mesh well under macroquad's 5000-index batch.
const ARM_GRID: usize = 24;
/// How long one wave lasts, in seconds.
pub const WAVE: f32 = 2.0;
/// The hard cuts between drawings, mid-move where the arm is fastest (Live2D pose switching).
const SWAP_UP: f32 = 0.22;
const SWAP_DOWN: f32 = 1.55;
/// The hand trails the forearm by this long (breaking of joints).
const HAND_LAG: f32 = 0.08;

/// The wave's timing table, in seconds and degrees (clockwise on screen), smoothstep between keys so each key is an
/// ease in and out. Upper-arm and forearm angles are bends from the drawing on show, so each drawing gets its own
/// track and only matters while it shows. Tuned by eye from design/animation-research.md.
const REST_UPPER: &[(f32, f32)] = &[
    (0.0, 0.0),
    (0.15, 0.0),  // anticipation: the upper arm waits
    (0.30, 20.0), // swap: rising fast through SWAP_UP
    (1.45, 20.0), // (hidden while armup shows)
    (1.75, 0.0),  // lower: eases home after SWAP_DOWN
];
const REST_FORE: &[(f32, f32)] = &[
    (0.0, 0.0),
    (0.15, -5.0), // anticipation: the forearm dips
    (0.30, 25.0), // swap: flicking up through SWAP_UP
    (1.45, 25.0), // (hidden while armup shows)
    (1.75, 0.0),  // lower: slow-in to rest
];
const UP_UPPER: &[(f32, f32)] = &[
    (0.14, -15.0), // swap: arrives from below
    (0.30, 3.0),   // settle up: overshoot
    (0.42, 0.0),   // settle up: back to the drawing
    (1.45, 0.0),   // wave: the upper arm holds still
    (1.65, -20.0), // lower: dropping fast through SWAP_DOWN
];
const UP_FORE: &[(f32, f32)] = &[
    (0.14, -25.0),  // swap: the forearm swings up from outside
    (0.30, 8.0),    // settle up: overshoots vertical toward her head
    (0.45, 0.0),    // settle up: comes back (follow-through)
    (0.575, -18.0), // wave 1 out
    (0.825, 18.0),  // wave 1 in
    (1.075, -18.0), // wave 2 out
    (1.325, 18.0),  // wave 2 in
    (1.45, 0.0),    // wave ends upright
    (1.65, -25.0),  // lower: falling fast through SWAP_DOWN
];
/// Forearm angle past which the hand shows its tilted drawing: the outward end of each swing.
const TILT_AT: f32 = -14.0;
/// Extra curl sway after the arm drops (follow-through): seconds into the wave, multiplier on top of SWAY.
const CURL_KICK: &[(f32, f32)] = &[(1.5, 0.0), (1.62, 1.6), (2.0, 0.0)];

/// Her feet in body pixels: where `draw` anchors her.
const FEET: Vec2 = vec2(416.0, 1200.0);
/// Top-left of each curl layer, and the x where it meets her face (pinned), in body pixels.
const CURL_AT: [Vec2; 2] = [vec2(262.0, 180.0), vec2(452.0, 180.0)];
const CURL_FACE_X: [f32; 2] = [350.0, 498.0];
/// How far the curl tips swing, in body pixels.
const SWAY: f32 = 6.0;
/// Mesh cells per side; plenty for a smooth bend on a ~130px curl.
const GRID: usize = 8;

impl Rig {
    pub fn new() -> Rig {
        let files: [&[u8]; 24] = [
            include_bytes!("../art/bumbleina/body-dress.png"),
            include_bytes!("../art/bumbleina/body-overalls.png"),
            include_bytes!("../art/bumbleina/body-prince.png"),
            include_bytes!("../art/bumbleina/hair-bob.png"),
            include_bytes!("../art/bumbleina/hair-short.png"),
            include_bytes!("../art/bumbleina/hair-long.png"),
            include_bytes!("../art/bumbleina/hair-wavy.png"),
            include_bytes!("../art/bumbleina/curl-dress-l.png"),
            include_bytes!("../art/bumbleina/curl-dress-r.png"),
            include_bytes!("../art/bumbleina/curl-overalls-l.png"),
            include_bytes!("../art/bumbleina/curl-overalls-r.png"),
            include_bytes!("../art/bumbleina/curl-prince-l.png"),
            include_bytes!("../art/bumbleina/curl-prince-r.png"),
            include_bytes!("../art/bumbleina/arm-dress.png"),
            include_bytes!("../art/bumbleina/cap-dress.png"),
            include_bytes!("../art/bumbleina/armup-dress.png"),
            include_bytes!("../art/bumbleina/hand-dress.png"),
            include_bytes!("../art/bumbleina/handtilt-dress.png"),
            include_bytes!("../art/bumbleina/eyes-closed.png"),
            include_bytes!("../art/bumbleina/eyes-wink.png"),
            include_bytes!("../art/bumbleina/eyes-sleepy.png"),
            include_bytes!("../art/bumbleina/mouth-half.png"),
            include_bytes!("../art/bumbleina/mouth-open.png"),
            include_bytes!("../art/bumbleina/mouth-surprised.png"),
        ];
        let images = crate::plants::decode_all(&files);
        let tex = |b: &[u8]| Texture2D::from_image(&images[files.iter().position(|f| *f == b).expect("in files")]);
        let eyes = |tex| Layer { tex, at: vec2(346.0, 158.0) };
        let mouth = |tex| Layer { tex, at: vec2(393.0, 215.0) };
        Rig {
            bodies: [
                tex(include_bytes!("../art/bumbleina/body-dress.png")),
                tex(include_bytes!("../art/bumbleina/body-overalls.png")),
                tex(include_bytes!("../art/bumbleina/body-prince.png")),
            ],
            outfit: 0,
            expression: match std::env::var("SIGILS_FACE").as_deref() {
                Ok("wink") => Expression::Wink,
                Ok("sleepy") => Expression::Sleepy,
                Ok("surprised") => Expression::Surprised,
                _ => Expression::Neutral,
            },
            hairs: [
                tex(include_bytes!("../art/bumbleina/hair-bob.png")),
                tex(include_bytes!("../art/bumbleina/hair-short.png")),
                tex(include_bytes!("../art/bumbleina/hair-long.png")),
                tex(include_bytes!("../art/bumbleina/hair-wavy.png")),
            ],
            hair: 0,
            curls: [
                [tex(include_bytes!("../art/bumbleina/curl-dress-l.png")), tex(include_bytes!("../art/bumbleina/curl-dress-r.png"))],
                [tex(include_bytes!("../art/bumbleina/curl-overalls-l.png")), tex(include_bytes!("../art/bumbleina/curl-overalls-r.png"))],
                [tex(include_bytes!("../art/bumbleina/curl-prince-l.png")), tex(include_bytes!("../art/bumbleina/curl-prince-r.png"))],
            ],
            arms: [
                Some(Arm {
                    rest: tex(include_bytes!("../art/bumbleina/arm-dress.png")),
                    cuff: tex(include_bytes!("../art/bumbleina/cap-dress.png")),
                    up: tex(include_bytes!("../art/bumbleina/armup-dress.png")),
                    hand: tex(include_bytes!("../art/bumbleina/hand-dress.png")),
                    hand_tilt: tex(include_bytes!("../art/bumbleina/handtilt-dress.png")),
                }),
                None,
                None,
            ],
            eyes_closed: eyes(tex(include_bytes!("../art/bumbleina/eyes-closed.png"))),
            eyes_wink: eyes(tex(include_bytes!("../art/bumbleina/eyes-wink.png"))),
            eyes_sleepy: eyes(tex(include_bytes!("../art/bumbleina/eyes-sleepy.png"))),
            mouth_half: mouth(tex(include_bytes!("../art/bumbleina/mouth-half.png"))),
            mouth_open: mouth(tex(include_bytes!("../art/bumbleina/mouth-open.png"))),
            mouth_surprised: mouth(tex(include_bytes!("../art/bumbleina/mouth-surprised.png"))),
        }
    }

    /// Draws her standing with her feet at `feet`, `height` pixels tall. `t` is seconds.
    pub fn draw(&self, feet: Vec2, height: f32, t: f32, talking: bool) {
        self.draw_waving(feet, height, t, talking, -1.0);
    }

    /// `draw`, plus a wave `wave` seconds in (outside 0..WAVE her arm rests). Only outfits with arm art wave.
    pub fn draw_waving(&self, feet: Vec2, height: f32, t: f32, talking: bool, wave: f32) {
        let o = self.outfit % self.bodies.len();
        let body = &self.bodies[o];
        let k = height / body.height();
        let to_screen = |p: Vec2| feet + (p - FEET) * k;
        crate::screens::speaker(feet - vec2(0.0, height * 0.72)); // her face, for bubble dots
        let put = |tex: &Texture2D, at: Vec2| {
            let p = feet + (at - FEET) * k;
            draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams {
                dest_size: Some(vec2(tex.width(), tex.height()) * k),
                ..Default::default()
            });
        };
        put(body, body_offset(wave));
        let waving = self.arms[o].is_some() && (0.0..WAVE).contains(&wave);
        if let Some(arm) = &self.arms[o] {
            let p = pose(wave);
            if p.up {
                draw_skinned(&arm.up, UP_AT, ARM_GRID, &|q| to_screen(bend(q, UP_BONES, p.upper, p.fore)));
                let hand = if p.tilt { &arm.hand_tilt } else { &arm.hand };
                let wrist = UP_BONES[2];
                draw_skinned(hand, HAND_AT, 6, &|q| to_screen(forearm(turn(q, wrist, p.hand), UP_BONES, p.upper, p.fore)));
            } else {
                draw_skinned(&arm.rest, ARM_AT, ARM_GRID, &|q| to_screen(bend(q, REST_BONES, p.upper, p.fore)));
            }
            put(&arm.cuff, ARM_AT);
        }
        let face = POKED.get().and_then(|at| reaction(t - at)).unwrap_or(self.expression);
        let eyes = match face {
            Expression::Wink => Some(&self.eyes_wink),
            Expression::Sleepy => Some(&self.eyes_sleepy),
            _ if blinking(t) => Some(&self.eyes_closed),
            _ => None,
        };
        let mouth = if talking {
            [None, Some(&self.mouth_half), Some(&self.mouth_open), Some(&self.mouth_half)][(t * 7.0) as usize % 4]
        } else if face == Expression::Surprised {
            Some(&self.mouth_surprised)
        } else if waving && (0.04..1.75).contains(&wave) {
            Some(&self.mouth_open) // anticipation: she smiles open-mouthed as the arm starts up
        } else {
            None
        };
        for layer in eyes.into_iter().chain(mouth) {
            put(&layer.tex, layer.at);
        }
        let h = self.hair % self.hairs.len();
        put(&self.hairs[h], body_offset(wave));
        if h == 0 {
            let kick = if waving { track(wave, CURL_KICK) } else { 0.0 };
            for (side, curl) in self.curls[o].iter().enumerate() {
                draw_curl(curl, side, t, kick, &to_screen);
            }
        }
    }
}

/// One curl as a GRID×GRID mesh, each vertex pushed sideways by `sway`.
fn draw_curl(tex: &Texture2D, side: usize, t: f32, kick: f32, to_screen: &dyn Fn(Vec2) -> Vec2) {
    let size = vec2(tex.width(), tex.height());
    draw_skinned(tex, CURL_AT[side], GRID, &|p| to_screen(p + vec2(sway(side, p, size, t) * (1.0 + kick), 0.0)));
}

/// Where the wave's arm is `s` seconds in: which drawing shows, and the bends (degrees) from that drawing.
#[derive(Debug, PartialEq)]
struct Pose {
    up: bool,
    upper: f32,
    fore: f32,
    /// The hand's turn on the forearm, and whether it shows its tilted drawing.
    hand: f32,
    tilt: bool,
}

/// Body offset `s` seconds into a wave. Always zero: only the arm moves (acceptance check 4).
fn body_offset(_s: f32) -> Vec2 {
    Vec2::ZERO
}

fn pose(s: f32) -> Pose {
    if !(0.0..WAVE).contains(&s) {
        return Pose { up: false, upper: 0.0, fore: 0.0, hand: 0.0, tilt: false };
    }
    if !(SWAP_UP..SWAP_DOWN).contains(&s) {
        return Pose { up: false, upper: track(s, REST_UPPER), fore: track(s, REST_FORE), hand: 0.0, tilt: false };
    }
    let fore = track(s, UP_FORE);
    // breaking of joints: the hand is where the forearm was HAND_LAG ago, damped to a few degrees
    let hand = ((track(s - HAND_LAG, UP_FORE) - fore) * 0.4).clamp(-8.0, 8.0);
    let tilt = fore < TILT_AT && (0.45..1.45).contains(&s);
    Pose { up: true, upper: track(s, UP_UPPER), fore, hand, tilt }
}

/// A timing track at `s` seconds: smoothstep between keys (slow in, slow out), held flat past either end.
fn track(s: f32, keys: &[(f32, f32)]) -> f32 {
    if s <= keys[0].0 {
        return keys[0].1;
    }
    for w in keys.windows(2) {
        let ((a, va), (b, vb)) = (w[0], w[1]);
        if s <= b {
            let u = (s - a) / (b - a);
            return va + (vb - va) * u * u * (3.0 - 2.0 * u);
        }
    }
    keys[keys.len() - 1].1
}

/// Turns `p` by `deg` clockwise on screen about `c`.
fn turn(p: Vec2, c: Vec2, deg: f32) -> Vec2 {
    c + Vec2::from_angle(deg.to_radians()).rotate(p - c)
}

/// A point carried fully by the forearm: the upper arm turns `upper` on the shoulder, then the forearm `fore` on the elbow.
fn forearm(p: Vec2, [shoulder, elbow, _]: [Vec2; 3], upper: f32, fore: f32) -> Vec2 {
    turn(turn(p, shoulder, upper), turn(elbow, shoulder, upper), fore)
}

/// Two-bone skinning of drawing point `p`: weight 0 rides the upper arm, 1 the forearm, blended by a smoothstep
/// across the line that splits the elbow's angle, so the bend has no seam and works for straight and bent drawings.
fn bend(p: Vec2, bones: [Vec2; 3], upper: f32, fore: f32) -> Vec2 {
    let [shoulder, elbow, wrist] = bones;
    let across = ((wrist - elbow).normalize() - (shoulder - elbow).normalize()).normalize();
    let u = (((p - elbow).dot(across) + ELBOW_BLEND) / (2.0 * ELBOW_BLEND)).clamp(0.0, 1.0);
    let w = u * u * (3.0 - 2.0 * u);
    turn(p, shoulder, upper).lerp(forearm(p, bones, upper, fore), w)
}

/// A texture at `at` (body px) as a grid×grid mesh, each vertex placed by `place` (body px in, screen px out).
fn draw_skinned(tex: &Texture2D, at: Vec2, grid: usize, place: &dyn Fn(Vec2) -> Vec2) {
    let (vertices, indices) = grid_mesh(at, vec2(tex.width(), tex.height()), grid, place);
    draw_mesh(&Mesh { vertices, indices, texture: Some(tex.clone()) });
}

fn grid_mesh(at: Vec2, size: Vec2, grid: usize, place: &dyn Fn(Vec2) -> Vec2) -> (Vec<Vertex>, Vec<u16>) {
    let mut vertices = Vec::with_capacity((grid + 1) * (grid + 1));
    for j in 0..=grid {
        for i in 0..=grid {
            let uv = vec2(i as f32, j as f32) / grid as f32;
            let q = place(at + uv * size);
            vertices.push(Vertex::new(q.x, q.y, 0.0, uv.x, uv.y, WHITE));
        }
    }
    let row = grid as u16 + 1;
    let mut indices = Vec::with_capacity(grid * grid * 6);
    for j in 0..grid as u16 {
        for i in 0..grid as u16 {
            let a = j * row + i;
            indices.extend_from_slice(&[a, a + 1, a + row, a + 1, a + row + 1, a + row]);
        }
    }
    (vertices, indices)
}

/// Sideways offset of body point `p` on a curl: zero along the top edge and at the face, growing toward
/// the outer tips. Both curls drift the same way, the right a beat behind, like one breeze.
fn sway(side: usize, p: Vec2, size: Vec2, t: f32) -> f32 {
    let down = ((p.y - CURL_AT[side].y) / size.y).clamp(0.0, 1.0);
    let face = CURL_FACE_X[side];
    let outer = if side == 0 { CURL_AT[side].x } else { CURL_AT[side].x + size.x };
    let out = ((p.x - face) / (outer - face)).clamp(0.0, 1.0);
    let w = t * 1.7 - side as f32 * 0.5;
    SWAY * down * down * (0.35 + 0.65 * out) * (w.sin() + 0.3 * (w * 2.3).sin()) / 1.3 * pinned(side, p)
}

/// 0 on the face-side strip above her chin, where the curl's cut edge meets hair that stays still.
fn pinned(side: usize, p: Vec2) -> f32 {
    let into_face = if side == 0 { p.x - (CURL_FACE_X[0] - 12.0) } else { CURL_FACE_X[1] + 12.0 - p.x };
    if p.y < 262.0 { (1.0 - into_face / 12.0).clamp(0.0, 1.0) } else { 1.0 }
}

/// A short blink somewhere in every 4-second window, at a hashed spot so the rhythm never feels mechanical.
fn blinking(t: f32) -> bool {
    let n = (t / 4.0) as u32;
    let start = n as f32 * 4.0 + 0.5 + 3.0 * crate::jewel::hash(n, 77);
    (0.0..0.13).contains(&(t - start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curls_stay_pinned_where_they_meet_still_hair() {
        let size = |side: usize| vec2(if side == 0 { 130.0 } else { 148.0 }, 126.0);
        for t in [0.0, 0.7, 1.9, 5.3] {
            for side in 0..2 {
                let top = CURL_AT[side] + vec2(40.0, 0.0);
                assert_eq!(sway(side, top, size(side), t), 0.0, "top edge moved");
                let at_face = vec2(CURL_FACE_X[side], 240.0);
                assert_eq!(sway(side, at_face, size(side), t), 0.0, "face edge moved");
                let tip = vec2(if side == 0 { 280.0 } else { 580.0 }, 290.0);
                assert!(sway(side, tip, size(side), t).abs() <= SWAY, "tip swings too far");
            }
        }
        let tip = vec2(280.0, 290.0);
        let swing = (0..100).map(|i| sway(0, tip, size(0), i as f32 * 0.05)).fold(0f32, |m, v| m.max(v.abs()));
        assert!(swing > SWAY * 0.5, "tip barely moves: {swing}");
    }

    const TABLES: [&[(f32, f32)]; 5] = [REST_UPPER, REST_FORE, UP_UPPER, UP_FORE, CURL_KICK];
    /// Every frame of a wave at 60 fps, and a little either side.
    fn frames() -> impl Iterator<Item = f32> {
        (-6..=126).map(|f| f as f32 / 60.0)
    }

    #[test]
    fn body_stays_still_every_frame() {
        assert!(frames().all(|s| body_offset(s) == Vec2::ZERO));
    }

    #[test]
    fn wave_timing_tables_run_forward_and_bends_stay_small() {
        for keys in TABLES {
            assert!(keys.windows(2).all(|w| w[0].0 < w[1].0), "keys out of order: {keys:?}");
        }
        for keys in &TABLES[..4] {
            assert!(keys.iter().all(|k| k.1.abs() <= 25.0), "a bone turns past 25 deg from its drawing: {keys:?}");
        }
        const { assert!(ARM_GRID * ARM_GRID * 6 < 5000, "arm mesh overflows one macroquad batch") };
    }

    #[test]
    fn wave_starts_and_ends_at_rest() {
        let rest = Pose { up: false, upper: 0.0, fore: 0.0, hand: 0.0, tilt: false };
        for s in [-1.0, 0.0, 1.76, 1.99, WAVE, WAVE + 3.0] {
            assert_eq!(pose(s), rest, "arm not at rest at {s}");
        }
        assert_eq!(track(WAVE, CURL_KICK), 0.0);
        let (vertices, _) = grid_mesh(ARM_AT, vec2(265.0, 190.0), ARM_GRID, &|p| bend(p, REST_BONES, 0.0, 0.0));
        let (still, _) = grid_mesh(ARM_AT, vec2(265.0, 190.0), ARM_GRID, &|p| p);
        assert!(vertices.iter().zip(&still).all(|(a, b)| a.position.distance(b.position) < 1e-3), "rest mesh moved");
    }

    #[test]
    fn wave_raises_an_open_hand_and_swings_it_on_the_elbow() {
        let up: Vec<Pose> = frames().map(pose).collect();
        assert!(up.iter().any(|p| p.up), "never swaps to the raised drawing");
        let swings = up.iter().filter(|p| p.up).map(|p| p.fore);
        let (lo, hi) = swings.fold((0f32, 0f32), |(lo, hi), f| (lo.min(f), hi.max(f)));
        assert!(lo < -15.0 && hi > 15.0, "forearm swing {lo}..{hi}");
        // the upper arm holds still while the forearm waves
        assert!(frames().filter(|s| (0.45..1.45).contains(s)).all(|s| pose(s).upper == 0.0));
        assert!(up.iter().any(|p| p.hand.abs() > 3.0), "hand never trails the forearm");
        let tilts = up.windows(2).filter(|w| w[1].tilt && !w[0].tilt).count();
        assert_eq!(tilts, 2, "the tilted hand shows once per swing out");
        // the arm never leaves her shoulder
        for s in frames() {
            let p = pose(s);
            let bones = if p.up { UP_BONES } else { REST_BONES };
            assert!(bend(SHOULDER, bones, p.upper, p.fore).distance(SHOULDER) < 1e-3, "shoulder moved at {s}");
        }
    }

    #[test]
    fn bent_arm_mesh_never_folds() {
        let near_bone = |c: Vec2, [a, b, w]: [Vec2; 3]| {
            let seg = |p: Vec2, q: Vec2| c.distance(p + (q - p) * ((c - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0));
            seg(a, b).min(seg(b, w)) < 24.0
        };
        let area = |v: &[Vertex], t: &[u16]| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| v[i as usize].position.truncate());
            (b - a).perp_dot(c - a)
        };
        for s in frames() {
            let p = pose(s);
            let (at, size, bones) = if p.up { (UP_AT, vec2(256.0, 256.0), UP_BONES) } else { (ARM_AT, vec2(265.0, 190.0), REST_BONES) };
            let (still, idx) = grid_mesh(at, size, ARM_GRID, &|q| q);
            let (bent, _) = grid_mesh(at, size, ARM_GRID, &|q| bend(q, bones, p.upper, p.fore));
            for tri in idx.chunks(3) {
                let c = tri.iter().map(|&i| still[i as usize].position.truncate()).sum::<Vec2>() / 3.0;
                if near_bone(c, bones) {
                    assert!(area(&bent, tri) * area(&still, tri) > 0.0, "triangle flipped at {s}s near {c}");
                }
            }
        }
    }

    #[test]
    fn reaction_runs_about_a_second_in_order_then_rests() {
        assert_eq!(REACT[0].0, 0.0);
        assert!(REACT.windows(2).all(|w| w[0].0 < w[0].1 && w[0].1 == w[1].0), "beats must be back to back");
        assert!((0.8..=1.2).contains(&REACT[1].1));
        assert_eq!(reaction(0.1), Some(Expression::Surprised));
        assert_eq!(reaction(0.6), Some(Expression::Wink));
        assert_eq!(reaction(1.0), None);
        assert_eq!(reaction(-0.1), None);
    }

    #[test]
    fn blinks_once_per_window_and_briefly() {
        for n in 0..50u32 {
            let closed = (0..400).filter(|i| super::blinking(n as f32 * 4.0 + *i as f32 * 0.01)).count();
            assert!((10..=14).contains(&closed), "window {n}: {closed} closed frames");
        }
    }

    #[test]
    fn dress_at_rest_is_the_uncut_picture() {
        let png = |b: &[u8]| Image::from_file_with_format(b, Some(ImageFormat::Png)).unwrap();
        let mut rest = png(include_bytes!("../art/bumbleina/body-dress.png"));
        let orig = png(include_bytes!("../art/bumbleina/body-dress.noarm-orig.png"));
        assert_eq!((rest.width, rest.height), (orig.width, orig.height));
        for layer in [png(include_bytes!("../art/bumbleina/arm-dress.png")), png(include_bytes!("../art/bumbleina/cap-dress.png"))] {
            let (ox, oy) = (ARM_AT.x as usize, ARM_AT.y as usize);
            for y in 0..layer.height as usize {
                for x in 0..layer.width as usize {
                    let s = &layer.bytes[(y * layer.width as usize + x) * 4..][..4];
                    let i = ((oy + y) * rest.width as usize + ox + x) * 4;
                    let d = &mut rest.bytes[i..i + 4];
                    // straight-alpha "over", as the game blends
                    let (sa, da) = (s[3] as f32 / 255.0, d[3] as f32 / 255.0);
                    let oa = sa + da * (1.0 - sa);
                    for c in 0..3 {
                        let v = if oa > 0.0 { (s[c] as f32 * sa + d[c] as f32 * da * (1.0 - sa)) / oa } else { 0.0 };
                        d[c] = v.round() as u8;
                    }
                    d[3] = (oa * 255.0).round() as u8;
                }
            }
        }
        // colour under alpha 0 never shows, so compare premultiplied; rows above the arm are the bald head, which
        // the hair piece owns, while noarm-orig still has the bob
        let pm = |p: &[u8]| [0, 1, 2].map(|c| p[c] as i32 * p[3] as i32 / 255).into_iter().chain([p[3] as i32]);
        let from = ARM_AT.y as usize * rest.width as usize * 4;
        let worst = rest.bytes[from..].chunks(4).zip(orig.bytes[from..].chunks(4)).flat_map(|(a, b)| pm(a).zip(pm(b)).map(|(a, b)| (a - b).abs())).max();
        assert!(worst <= Some(2), "rest composite is off the uncut body by {worst:?}");
    }
}
