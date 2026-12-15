//! Things that grow, as sprites in three stages: garden plants (green mana) rising out of a soil mound so they
//! sit on a pot, magic crystals (purple mana) sitting on a rock, and mushroom pals. Art comes from the local concept pipeline
//! (tools/art: stage_guide.sh, split_stages.py); colours are final, never tinted (design/plants.md).
use macroquad::prelude::*;
use crate::stage::{draw_texture_ex};

/// The 12 v1 species, in design/plants.md order (veggies, then fruits).
pub const SPECIES: [&str; 12] = [
    "kale", "corn", "edamame", "bok choy", "pumpkin", "tomato",
    "strawberry", "blueberry", "cherry", "peach", "watermelon", "dragonfruit",
];

/// The 6 magic crystals, grown with purple mana.
pub const CRYSTALS: [&str; 6] = ["amethyst", "ruby", "sapphire", "diamond", "opal", "emerald"];

/// The 6 mushroom pals (food, unlocked after v1), in design/plants.md order.
pub const MUSHROOMS: [&str; 6] = ["button", "enoki", "chanterelle", "morel", "toadstool", "glowcap"];

/// Growth stage; crystals use the same three (baby crystal, young, grown).
#[derive(Clone, Copy)]
pub enum Stage {
    Sprout = 0,
    Bud = 1,
    Bloom = 2,
}

pub struct Plants {
    /// [species][stage], indexed like SPECIES (or CRYSTALS, or MUSHROOMS) and Stage.
    tex: Vec<[Texture2D; 3]>,
}

macro_rules! stages {
    ($dir:literal, $name:literal) => {
        [
            include_bytes!(concat!("../art/", $dir, "/", $name, "-sprout.png")).as_slice(),
            include_bytes!(concat!("../art/", $dir, "/", $name, "-bud.png")).as_slice(),
            include_bytes!(concat!("../art/", $dir, "/", $name, "-bloom.png")).as_slice(),
        ]
    };
}

/// Decodes every PNG at once, one thread each (CPU only; GL uploads must stay on the main thread), in `files` order.
pub fn decode_all(files: &[&[u8]]) -> Vec<Image> {
    std::thread::scope(|s| {
        let jobs: Vec<_> = files.iter().map(|&b| s.spawn(move || Image::from_file_with_format(b, Some(ImageFormat::Png)).expect("bundled png"))).collect();
        jobs.into_iter().map(|j| j.join().expect("png decode")).collect()
    })
}

fn load(files: &[[&[u8]; 3]]) -> Plants {
    let mut images = decode_all(&files.iter().flatten().copied().collect::<Vec<_>>()).into_iter();
    Plants { tex: files.iter().map(|_| [(); 3].map(|_| Texture2D::from_image(&images.next().unwrap()))).collect() }
}

impl Plants {
    /// The garden plants, indexed like SPECIES.
    pub fn new() -> Plants {
        load(&[
            stages!("plants", "kale"), stages!("plants", "corn"), stages!("plants", "edamame"), stages!("plants", "bok_choy"),
            stages!("plants", "pumpkin"), stages!("plants", "tomato"), stages!("plants", "strawberry"), stages!("plants", "blueberry"),
            stages!("plants", "cherry"), stages!("plants", "peach"), stages!("plants", "watermelon"), stages!("plants", "dragonfruit"),
        ])
    }

    /// The magic crystals, indexed like CRYSTALS.
    pub fn crystals() -> Plants {
        load(&[
            stages!("crystals", "amethyst"), stages!("crystals", "ruby"), stages!("crystals", "sapphire"),
            stages!("crystals", "diamond"), stages!("crystals", "opal"), stages!("crystals", "emerald"),
        ])
    }

    /// The mushroom pals, indexed like MUSHROOMS.
    pub fn mushrooms() -> Plants {
        load(&[
            stages!("mushrooms", "button"), stages!("mushrooms", "enoki"), stages!("mushrooms", "chanterelle"),
            stages!("mushrooms", "morel"), stages!("mushrooms", "toadstool"), stages!("mushrooms", "glowcap"),
        ])
    }

    /// Width over height of `species`' bloom, so a caller can cap a wide bloom by its cell width.
    pub fn bloom_aspect(&self, species: usize) -> f32 {
        let t = &self.tex[species][Stage::Bloom as usize];
        t.width() / t.height()
    }

    /// Draws `species` at `stage`, its soil mound's bottom centre at `base`. `bloom_h` is how tall this species'
    /// bloom would be; every stage shares that scale, so a sprout keeps its size relative to the grown plant.
    pub fn draw(&self, species: usize, stage: Stage, base: Vec2, bloom_h: f32) {
        self.draw_in(species, stage, base, bloom_h, 0.0, Rect::new(-1e6, -1e6, 2e6, 2e6));
    }

    /// How big `stage` draws when the bloom is `bloom_h` tall.
    pub fn size_of(&self, species: usize, stage: Stage, bloom_h: f32) -> Vec2 {
        let set = &self.tex[species];
        vec2(set[stage as usize].width(), set[stage as usize].height()) * bloom_h / set[Stage::Bloom as usize].height()
    }

    /// `bloom_h`, shrunk if needed so the species' bloom is no wider than `max_w`.
    pub fn bloom_h_fit(&self, species: usize, bloom_h: f32, max_w: f32) -> f32 {
        let t = &self.tex[species][Stage::Bloom as usize];
        bloom_h.min(max_w * t.height() / t.width())
    }

    /// `draw`, but at least `min_w` wide, and only the part inside `keep` (screen px).
    pub fn draw_in(&self, species: usize, stage: Stage, base: Vec2, bloom_h: f32, min_w: f32, keep: Rect) {
        let set = &self.tex[species];
        let t = &set[stage as usize];
        let px = vec2(t.width(), t.height());
        let mut size = px * bloom_h / set[Stage::Bloom as usize].height();
        size *= (min_w / size.x).max(1.0);
        let at = Rect::new(base.x - size.x / 2.0, base.y - size.y, size.x, size.y);
        let Some((v, source)) = crop(at, keep, px) else { return };
        draw_texture_ex(t, v.x, v.y, WHITE, DrawTextureParams { dest_size: Some(v.size()), source: Some(source), ..Default::default() });
    }
}

/// The part of a texture `px` big, drawn at `at`, that falls inside `keep`: its screen rect and its source rect in texture px.
fn crop(at: Rect, keep: Rect, px: Vec2) -> Option<(Rect, Rect)> {
    let v = at.intersect(keep)?;
    Some((v, Rect::new((v.x - at.x) / at.w * px.x, (v.y - at.y) / at.h * px.y, v.w / at.w * px.x, v.h / at.h * px.y)))
}

#[cfg(test)]
mod crop_tests {
    use super::*;

    #[test]
    fn crop_cases() {
        let _serial = crate::ui::local::serial();
        let (at, px) = (Rect::new(10.0, 20.0, 40.0, 80.0), vec2(100.0, 200.0));
        let (v, src) = crop(at, Rect::new(-1e6, -1e6, 2e6, 2e6), px).unwrap();
        assert_eq!((v, src), (at, Rect::new(0.0, 0.0, 100.0, 200.0)));
        let (v, src) = crop(at, Rect::new(0.0, 0.0, 100.0, 60.0), px).unwrap();
        assert_eq!((v, src), (Rect::new(10.0, 20.0, 40.0, 40.0), Rect::new(0.0, 0.0, 100.0, 100.0)));
        assert!(crop(at, Rect::new(200.0, 200.0, 10.0, 10.0), px).is_none());
    }
}
