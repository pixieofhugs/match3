//! Bumbleina as a cut-out rig: one body image plus overlay layers drawn at fixed pixel offsets,
//! all drawn at one scale. She stands still; only the overlay layers animate (a whole-body bounce looked wrong).
//! Art comes from the art pipeline (design/bumbleina-rig.md); layers are pixel-aligned to the body images.
use macroquad::prelude::*;

/// An overlay layer and where its top-left sits on the body images, in body pixels.
struct Layer {
    tex: Texture2D,
    at: Vec2,
}

pub struct Rig {
    /// One body per outfit (dress, overalls, prince). All share the same head pixels, so every face layer fits every outfit.
    bodies: [Texture2D; 3],
    pub outfit: usize,
    eyes_closed: Layer,
    mouth_open: Layer,
}

/// Her feet in body pixels: where `draw` anchors her.
const FEET: Vec2 = vec2(416.0, 1200.0);

impl Rig {
    pub fn new() -> Rig {
        let tex = |b: &[u8]| Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
        Rig {
            bodies: [
                tex(include_bytes!("../art/bumbleina/body-dress.png")),
                tex(include_bytes!("../art/bumbleina/body-overalls.png")),
                tex(include_bytes!("../art/bumbleina/body-prince.png")),
            ],
            outfit: 0,
            eyes_closed: Layer { tex: tex(include_bytes!("../art/bumbleina/eyes-closed.png")), at: vec2(346.0, 158.0) },
            mouth_open: Layer { tex: tex(include_bytes!("../art/bumbleina/mouth-open.png")), at: vec2(393.0, 215.0) },
        }
    }

    /// Draws her standing with her feet at `feet`, `height` pixels tall. `t` is seconds.
    pub fn draw(&self, feet: Vec2, height: f32, t: f32, talking: bool) {
        let body = &self.bodies[self.outfit % self.bodies.len()];
        let k = height / body.height();
        let put = |tex: &Texture2D, at: Vec2| {
            let p = feet + (at - FEET) * k;
            draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams {
                dest_size: Some(vec2(tex.width(), tex.height()) * k),
                ..Default::default()
            });
        };
        put(body, Vec2::ZERO);
        if blinking(t) {
            put(&self.eyes_closed.tex, self.eyes_closed.at);
        }
        if talking && ((t * 7.0) as u32).is_multiple_of(2) {
            put(&self.mouth_open.tex, self.mouth_open.at);
        }
    }
}

/// A short blink somewhere in every 4-second window, at a hashed spot so the rhythm never feels mechanical.
fn blinking(t: f32) -> bool {
    let n = (t / 4.0) as u32;
    let start = n as f32 * 4.0 + 0.5 + 3.0 * crate::jewel::hash(n, 77);
    (0.0..0.13).contains(&(t - start))
}

#[cfg(test)]
mod tests {
    #[test]
    fn blinks_once_per_window_and_briefly() {
        for n in 0..50u32 {
            let closed = (0..400).filter(|i| super::blinking(n as f32 * 4.0 + *i as f32 * 0.01)).count();
            assert!((10..=14).contains(&closed), "window {n}: {closed} closed frames");
        }
    }
}
