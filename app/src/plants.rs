//! Garden plant sprites: each v1 species in three growth stages, each rising out of its own soil mound
//! so it can sit on a pot. Art comes from the local concept pipeline (tools/art: stage_guide.sh, split_stages.py);
//! colours are the natural ones, mana tinting comes later (design/plants.md).
use macroquad::prelude::*;

/// The 12 v1 species, in design/plants.md order (veggies, then fruits).
pub const SPECIES: [&str; 12] = [
    "kale", "corn", "edamame", "bok choy", "pumpkin", "tomato",
    "strawberry", "blueberry", "cherry", "peach", "watermelon", "dragonfruit",
];

#[derive(Clone, Copy)]
pub enum Stage {
    Sprout = 0,
    #[allow(dead_code)] // shown once pots grow (#9)
    Bud = 1,
    Bloom = 2,
}

pub struct Plants {
    /// [species][stage], indexed like SPECIES and Stage.
    tex: Vec<[Texture2D; 3]>,
}

macro_rules! stages {
    ($name:literal) => {
        [
            include_bytes!(concat!("../art/plants/", $name, "-sprout.png")).as_slice(),
            include_bytes!(concat!("../art/plants/", $name, "-bud.png")).as_slice(),
            include_bytes!(concat!("../art/plants/", $name, "-bloom.png")).as_slice(),
        ]
    };
}

impl Plants {
    pub fn new() -> Plants {
        let files = [
            stages!("kale"), stages!("corn"), stages!("edamame"), stages!("bok_choy"), stages!("pumpkin"), stages!("tomato"),
            stages!("strawberry"), stages!("blueberry"), stages!("cherry"), stages!("peach"), stages!("watermelon"), stages!("dragonfruit"),
        ];
        let tex = files.map(|s| s.map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png))));
        Plants { tex: tex.to_vec() }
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
