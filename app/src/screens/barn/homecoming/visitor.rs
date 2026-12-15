//! The gait follows distance along the straw; each contact leaves its print in world space.
use super::*;

const DOOR: f32 = 0.44;
const WALK: f32 = 2.12;
pub(super) const LAND: f32 = DOOR + WALK;
pub(super) const NAMES_AT: f32 = LAND + 0.62;
const STEPS: usize = 8;

fn travel(age: f32) -> f32 {
    let u = ((age - DOOR) / WALK).clamp(0., 1.);
    // Keep a readable stride across the doorway, shorten the last two steps.
    1. - (1. - u) * (1. - u * 0.45)
}

fn path(foot: Vec2, m: f32, t: f32) -> Vec2 {
    foot + vec2(254. * (1. - t), -19. * (1. - t).powi(2)) * m
}

impl Homecoming {
    pub(super) fn visitor(&self, jw: &Jewels, r: Rect, age: f32, m: f32, calm: bool) {
        if age <= DOOR {
            return;
        }
        let foot = vec2(r.center().x - 22. * m, r.bottom() - 54. * m);
        let t = if calm { 1. } else { travel(age) };
        let p = path(foot, m, t);
        let who = self.animal.unwrap_or(Animal::Hen);
        let hen = who == Animal::Hen;
        let size = if hen { 145. } else { 190. };
        let alpha = if calm { ease((age - DOOR) / 0.42) } else { 1. };
        let w = size * m * (0.75 + 0.25 * t);
        let stride = t * STEPS as f32;
        let phase = stride * std::f32::consts::PI;
        let swing = if calm { 0. } else { phase.sin() };
        let joy = if calm {
            0.
        } else {
            let u = ((age - LAND) / 0.55).clamp(0., 1.);
            (u * TAU * 1.5).sin() * (1. - u).powi(2)
        };
        // The entrance is behind the arch's right upright. The sprite and its marks
        // only cross the straight section, below the shoulder of the arch.
        let dpi = screen_dpi_scale();
        let clip = (((r.x + 3. * m) * dpi) as i32, 0, ((r.w - 6. * m) * dpi) as i32, (screen_height() * dpi) as i32);
        unsafe { get_internal_gl() }.quad_gl.scissor(Some(clip));
        if !calm {
            for i in 1..STEPS {
                let distance = i as f32 / STEPS as f32;
                // Invert travel so a print and its planted foot share the same frame.
                let contact = DOOR + WALK * 2. * distance / (1.45 + (1.45_f32.powi(2) - 1.8 * distance).sqrt());
                let elapsed = age - contact;
                if (0.0..1.12).contains(&elapsed) {
                    let side = if i % 2 == 0 { -1. } else { 1. };
                    let at = path(foot, m, distance) + vec2(side * (if hen { 7. } else { 25. }), 2. + side * 2.) * m;
                    let ink = fade(BALE_BAND, 0.70 * (1. - ease(elapsed / 1.12)));
                    if hen {
                        for dx in [-3.6, 0., 3.6] {
                            light::line(at + vec2(1.6, 1.) * m, at + vec2(-3.2 + dx, -3. + 0.4 * dx) * m, 1.5 * m, ink);
                        }
                    } else {
                        for dx in [-2., 2.] {
                            draw_ellipse(at.x + dx * m, at.y, 1.7 * m, 3.4 * m, -24. + dx * 4., ink);
                        }
                    }
                }
            }
        }
        draw_ellipse(p.x, p.y - 1.2 * m, 0.35 * w, 0.045 * w, 0., fade(BLACK, 0.20 * alpha));
        let center = p - vec2(0., w * 0.46);
        if self.shimmer {
            jw.glow(center, w * 0.67, fade(GEMS[Gem::VIOLET], 0.43 * alpha));
        }
        let body = p - vec2(0., swing.abs() * (if hen { 4.8 } else { 3.9 }) * m);
        let draw = |tex: &Texture2D, keep: f32| posed(tex, keep, body, w, swing, joy, alpha);
        if self.shimmer {
            draw(&shimmer_art(who), if hen { 0.89 } else { 0.95 });
            for i in 0..11 {
                let theta = TAU * i as f32 / 11. + if calm { 0. } else { age * 0.47 };
                let star = center + vec2(theta.cos() * w * 0.50, theta.sin() * w * 0.39);
                let tw = if calm { 0.6 } else { 0.5 + 0.5 * (age * 2.7 + i as f32).sin() };
                icon::draw(Icon::Sparkle, star, (2.5 + 3. * tw) * m, fade(MOONLIT, alpha * (0.42 + 0.52 * tw)));
            }
        } else {
            ART.with(|art| draw(&art[who as usize], ANIMAL_GROUND[who as usize]));
        }
        unsafe { get_internal_gl() }.quad_gl.scissor(None);
    }
}

// The shimmer picks include a painted mound. The cow keeps its two pink hooves below its belly; the hive and sheep
// lose the green; the distant ground around them stays on the Barn floor.
pub(in crate::screens::barn) fn shimmer_texture(who: Animal) -> Texture2D {
    let bytes = [
        include_bytes!("../../../../art/barn/shimmer-hen.png").as_slice(),
        include_bytes!("../../../../art/barn/shimmer-cow.png").as_slice(),
        include_bytes!("../../../../art/barn/shimmer-hive.png").as_slice(),
        include_bytes!("../../../../art/barn/shimmer-sheep.png").as_slice(),
    ][who as usize];
    let mut img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("barn arrival art");
    let (w, h) = (img.width(), img.height());
    for (i, px) in img.get_image_data_mut().iter_mut().enumerate() {
        let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
        let green = px[1] as i16 > px[0] as i16 + 10 && px[1] as i16 > px[2] as i16 + 10;
        match who {
            Animal::Cow if y >= 0.842 => {
                let taper = ((y - 0.85) * 0.34).max(0.);
                let hoof = (0.28 + taper..0.415 - taper).contains(&x) || (0.585 + taper..0.725 - taper).contains(&x);
                if !hoof || green {
                    px[3] = 0;
                }
            }
            Animal::Bees | Animal::Sheep if y >= 0.78 && green => px[3] = 0,
            _ => {}
        }
    }
    Texture2D::from_image(&img)
}

/// A small mesh flexes the feet in opposition. The happy wiggle runs through
/// the head and wings, dropping to zero at the planted feet.
fn posed(tex: &Texture2D, keep: f32, foot: Vec2, w: f32, swing: f32, joy: f32, alpha: f32) {
    const COLS: usize = 12;
    const ROWS: usize = 12;
    let h = w * tex.height() * keep / tex.width();
    let mut mesh = Mesh {
        vertices: Vec::with_capacity((COLS + 1) * (ROWS + 1)),
        indices: Vec::with_capacity(6 * COLS * ROWS),
        texture: Some(tex.clone()),
    };
    for row in 0..=ROWS {
        let y = row as f32 / ROWS as f32;
        for col in 0..=COLS {
            let x = col as f32 / COLS as f32;
            let leg = ease((y - 0.70) / 0.30);
            let side = (2. * x - 1.) * 3.;
            let step = side.clamp(-1., 1.) * swing * leg;
            let upper = (1. - y).powi(2);
            let at = foot
                + vec2(
                    (x - 0.5) * w + w * (0.025 * step + 0.047 * joy * upper),
                    (y - 1.) * h - h * (0.041 * step.max(0.) + (x - 0.5) * 0.09 * joy * upper),
                );
            mesh.vertices.push(Vertex::new(at.x, at.y, 0., x, y * keep, fade(WHITE, alpha)));
            if row > 0 && col > 0 {
                let i = (row * (COLS + 1) + col) as u16;
                let a = i - (COLS + 2) as u16;
                mesh.indices.extend([a, a + 1, i, a, i, i - 1]);
            }
        }
    }
    draw_mesh(&mesh);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_lands_once_and_stays_planted_through_naming() {
        let _serial = crate::ui::local::serial();
        assert_eq!(travel(0.), 0.);
        assert!(travel(DOOR + 0.7) < travel(DOOR + 1.4));
        assert_eq!(travel(LAND), 1.);
        assert_eq!(travel(NAMES_AT + 10.), 1.);
    }
}
