//! Things that grow, as sprites in three stages: garden plants (green mana) rising out of a soil mound so they
//! sit on a pot, magic crystals (purple mana) sitting on a rock, and mushroom pals. Art comes from the local concept pipeline
//! (tools/art: stage_guide.sh, split_stages.py); colours are final, never tinted (design/plants.md).
use macroquad::prelude::*;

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

fn load(files: &[[&[u8]; 3]]) -> Plants {
    Plants { tex: files.iter().map(|s| s.map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)))).collect() }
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
        let set = &self.tex[species];
        let k = bloom_h / set[Stage::Bloom as usize].height();
        let t = &set[stage as usize];
        let size = vec2(t.width(), t.height()) * k;
        draw_texture_ex(t, base.x - size.x / 2.0, base.y - size.y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
    }
}
