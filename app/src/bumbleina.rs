//! Bumbleina as a cut-out rig: one body image plus overlay layers drawn at fixed pixel offsets,
//! all drawn at one scale. Her body stands still (a whole-body bounce looked wrong); the face layers swap
//! and her two side curls sway as meshes pinned along their top and face-side edges. In the dress she can wave:
//! her right arm (screen-left) turns at the shoulder between the body and the sleeve cuff.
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

pub struct Rig {
    /// One body per outfit (dress, overalls, prince). All share the same head pixels, so every face layer fits every outfit.
    bodies: [Texture2D; 3],
    pub outfit: usize,
    /// Set by whoever drives her; nothing in the game sets it yet. Dev preview: SIGILS_FACE=wink|sleepy|surprised.
    pub expression: Expression,
    /// Side curls per outfit: [left, right]. Cut out by tools/art/split_hair.py at CURL_AT.
    curls: [[Texture2D; 2]; 3],
    /// Arm and sleeve cuff per outfit, both at ARM_AT; None where the arm is still part of the body art (#25).
    arms: [Option<(Texture2D, Texture2D)>; 3],
    eyes_closed: Layer,
    eyes_wink: Layer,
    eyes_sleepy: Layer,
    mouth_half: Layer,
    mouth_open: Layer,
    mouth_surprised: Layer,
}

/// Top-left of the arm and cuff layers, and the shoulder the arm turns on, in body pixels (tools/art/split_arm.py).
const ARM_AT: Vec2 = vec2(80.0, 370.0);
const SHOULDER: Vec2 = vec2(314.0, 396.0);
/// How long one wave lasts, in seconds.
pub const WAVE: f32 = 1.9;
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
        let tex = |b: &[u8]| Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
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
            curls: [
                [tex(include_bytes!("../art/bumbleina/curl-dress-l.png")), tex(include_bytes!("../art/bumbleina/curl-dress-r.png"))],
                [tex(include_bytes!("../art/bumbleina/curl-overalls-l.png")), tex(include_bytes!("../art/bumbleina/curl-overalls-r.png"))],
                [tex(include_bytes!("../art/bumbleina/curl-prince-l.png")), tex(include_bytes!("../art/bumbleina/curl-prince-r.png"))],
            ],
            arms: [
                Some((tex(include_bytes!("../art/bumbleina/arm-dress.png")), tex(include_bytes!("../art/bumbleina/cap-dress.png")))),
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

    /// Draws her standing with her feet at `feet`, `height` pixels tall. `t` is seconds;
    /// `wave` is seconds since she started waving (outside 0..WAVE her arm rests).
    pub fn draw(&self, feet: Vec2, height: f32, t: f32, talking: bool, wave: f32) {
        let o = self.outfit % self.bodies.len();
        let body = &self.bodies[o];
        let k = height / body.height();
        let to_screen = |p: Vec2| feet + (p - FEET) * k;
        let put = |tex: &Texture2D, at: Vec2| {
            let p = feet + (at - FEET) * k;
            draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams {
                dest_size: Some(vec2(tex.width(), tex.height()) * k),
                ..Default::default()
            });
        };
        put(body, Vec2::ZERO);
        if let Some((arm, cap)) = &self.arms[o] {
            let p = to_screen(ARM_AT);
            draw_texture_ex(arm, p.x, p.y, WHITE, DrawTextureParams {
                dest_size: Some(vec2(arm.width(), arm.height()) * k),
                rotation: wave_angle(wave),
                pivot: Some(to_screen(SHOULDER)),
                ..Default::default()
            });
            put(cap, ARM_AT);
        }
        for (side, curl) in self.curls[o].iter().enumerate() {
            draw_curl(curl, side, t, &to_screen);
        }
        let eyes = match self.expression {
            Expression::Wink => Some(&self.eyes_wink),
            Expression::Sleepy => Some(&self.eyes_sleepy),
            _ if blinking(t) => Some(&self.eyes_closed),
            _ => None,
        };
        let mouth = if talking {
            [None, Some(&self.mouth_half), Some(&self.mouth_open), Some(&self.mouth_half)][(t * 7.0) as usize % 4]
        } else if self.expression == Expression::Surprised {
            Some(&self.mouth_surprised)
        } else {
            None
        };
        for layer in eyes.into_iter().chain(mouth) {
            put(&layer.tex, layer.at);
        }
    }
}

/// One curl as a GRID×GRID mesh, each vertex pushed sideways by `sway`.
fn draw_curl(tex: &Texture2D, side: usize, t: f32, to_screen: &dyn Fn(Vec2) -> Vec2) {
    let size = vec2(tex.width(), tex.height());
    let mut vertices = Vec::with_capacity((GRID + 1) * (GRID + 1));
    for j in 0..=GRID {
        for i in 0..=GRID {
            let uv = vec2(i as f32, j as f32) / GRID as f32;
            let p = CURL_AT[side] + uv * size;
            let q = to_screen(p + vec2(sway(side, p, size, t), 0.0));
            vertices.push(Vertex::new(q.x, q.y, 0.0, uv.x, uv.y, WHITE));
        }
    }
    let row = GRID as u16 + 1;
    let mut indices = Vec::with_capacity(GRID * GRID * 6);
    for j in 0..GRID as u16 {
        for i in 0..GRID as u16 {
            let a = j * row + i;
            indices.extend_from_slice(&[a, a + 1, a + row, a + 1, a + row + 1, a + row]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: Some(tex.clone()) });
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

/// The arm's turn at `s` seconds into a wave, in radians, clockwise on screen (raises the hand): up, three
/// little side-to-side waggles, back down. 0 outside the wave.
fn wave_angle(s: f32) -> f32 {
    if !(0.0..WAVE).contains(&s) {
        return 0.0;
    }
    let up = crate::jewel::keys(s / WAVE, &[(0.0, 0.0), (0.18, 1.0), (0.82, 1.0), (1.0, 0.0)]);
    let waggle = (s * 2.5 * std::f32::consts::TAU).sin() * 0.17;
    up * (0.8 + waggle)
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

    #[test]
    fn wave_rests_outside_and_stays_in_reach() {
        for s in [-1.0, 0.0, WAVE, WAVE + 3.0] {
            assert_eq!(wave_angle(s), 0.0, "arm moved at {s}");
        }
        let turns: Vec<f32> = (0..190).map(|i| wave_angle(i as f32 * 0.01)).collect();
        assert!(turns.iter().all(|a| (0.0..=1.0).contains(a)), "arm left its range");
        assert!(turns.iter().any(|a| *a > 0.9), "hand never gets high");
    }

    #[test]
    fn blinks_once_per_window_and_briefly() {
        for n in 0..50u32 {
            let closed = (0..400).filter(|i| super::blinking(n as f32 * 4.0 + *i as f32 * 0.01)).count();
            assert!((10..=14).contains(&closed), "window {n}: {closed} closed frames");
        }
    }
}
