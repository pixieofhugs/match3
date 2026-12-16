//! Every UI colour, named by role (#329, #400): change a role here and every screen follows.
//! Gem colours stay in `jewel.rs`; the art modules keep their own art colours.
//! A guard test (`app/tests/no_inline_colours.rs`) keeps colour literals out of the screens.
//! Float twins of a hex (`ART_OUTLINE`, `PANEL`, `GLOW_LAVENDER`) are not the same bytes, so they keep their own names until a look change merges them.
//!
//! Colour jobs (#596). Silver is the default: titles, UI text, rims, idle controls. Rose (`SELECTED`) is a pick, and
//! pink is the action. Violet is locked or soon. Gold is EARNED: moves gained, gifts, lit stars, the reward stamps on
//! Win, Reunion's "+20 MOVES" (`SUN_GOLD`, `STAR_GOLD`, `GLOW_GOLD`, `TOKEN_GOLD`, `COIN_GOLD`, `LAMP`). A new use of gold must be a reward;
//! anything else picks silver, rose or violet. The sun gem keeps its own colour. Warm whites (`CREAM`, `CREAM_PALE`, `CREAM_GLOW`) are not gold: free for numbers and paper.
use macroquad::prelude::{Color, Vec2};

pub const fn hex(h: u32) -> Color {
    Color::new(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0)
}

pub fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0)
}

/// The one light direction (unit, upper left): sigil, locket and glass reflections all lean this way.
pub const MOONLIGHT: Vec2 = Vec2::new(-0.6, -0.8);

/// Night glass lit by its mana colour, with a pale reflection from the upper left.
pub fn mana_glass(gem: usize, tint: f32, reflection: f32) -> Color {
    let body = mix(NIGHT_FACE, crate::jewel::GEMS[gem], tint);
    mix(body, crate::jewel::LIGHT[gem], reflection)
}

// Night ground and panels
pub const NIGHT: Color = hex(0x1b1033);
pub const TILE: Color = hex(0x2c1d52);
pub const PLATE_GLOW: Color = hex(0x33206e);
pub const PILL_DARK: Color = hex(0x1e1448);
/// The two-way pill's trough and its picked half (#899).
pub const TWO_WAY_TROUGH: Color = hex(0x2a2160);
pub const TWO_WAY_PICKED: Color = hex(0x3b2f86);
pub const PLATE_DEEP: Color = hex(0x120b2c);
pub const PLATE_EDGE: Color = hex(0x0b0720);
pub const PANEL: Color = Color::new(0.118, 0.078, 0.282, 1.0);
/// A charm's or locket's night face.
pub const NIGHT_FACE: Color = hex(0x1a1040);
pub const TAG_INK: Color = hex(0x2a1d5e);
pub const NIGHT_DISC: Color = hex(0x241a55);
pub const SLOT_SHADE: Color = hex(0x120a2b);
pub const SOCKET_OFF: Color = hex(0x1a1240);
pub const SOCKET: Color = hex(0x3a2f78);
pub const SOCKET_DARK: Color = Color::new(0.1, 0.05, 0.22, 1.0);

// Scrims and shadows
pub const SCRIM: Color = Color::new(0.03, 0.015, 0.08, 1.0);
pub const SCRIM_DEEP: Color = Color::new(0.06, 0.02, 0.15, 1.0);
pub const SCRIM_INTRO: Color = Color::new(0.04, 0.02, 0.1, 1.0);
pub const SHADOW: Color = Color::new(0.05, 0.02, 0.12, 1.0);
pub const SHADOW_DEEP: Color = Color::new(0.03, 0.01, 0.08, 1.0);
pub const TEXT_SHADOW: Color = Color::new(0.05, 0.0, 0.12, 1.0);
pub const HALO_DARK: Color = Color::new(0.07, 0.04, 0.17, 1.0);

// Outline and silver: the default for titles, UI text and rims
pub const OUTLINE: Color = hex(0x160d33);
pub const ART_OUTLINE: Color = Color::new(0.086, 0.051, 0.2, 1.0);
pub const SILVER: Color = hex(0xe8e3ff);
/// Silver from dark to pale: an orb's rim, a mirror's rim, a charm's rim. TITLE is the brightest silver.
pub const SILVER_DEEP: Color = hex(0xa99fd6);
pub const SILVER_MID: Color = hex(0xb9b0e0);
pub const SILVER_PALE: Color = hex(0xd9d2f5);
pub const SILVER_LINE: Color = Color::new(0.91, 0.89, 1.0, 1.0);
/// An unlit star or socket's inner ring.
pub const DIM_VIOLET: Color = hex(0x6b5fa8);
pub const LOCKED_TINT: Color = Color::new(0.36, 0.33, 0.62, 1.0);

// Text
pub const TITLE: Color = hex(0xf4f1ff);
/// The mood moons' (#1472) face ink, nightcap and rain.
pub const MOON_INK: Color = hex(0x8a6a3a);
pub const NIGHTCAP: Color = hex(0x8f7ae0);
pub const RAIN: Color = hex(0x8fd0ff);
pub const LABEL: Color = hex(0xc9c0ee);
pub const GALLERY_INK: Color = hex(0xfffdfa);
pub const INK: Color = hex(0x2a1a5a);
pub const DEV_NOTE: Color = Color::new(0.79, 0.75, 0.93, 1.0);

// Lavender and glows
pub const LAVENDER: Color = hex(0xc9b8ff);
pub const GLOW_LAVENDER: Color = Color::new(0.79, 0.72, 1.0, 1.0);
pub const GLOW_WIN: Color = Color::new(0.8, 0.75, 1.0, 1.0);
pub const GLOW_STAR: Color = Color::new(0.85, 0.82, 1.0, 1.0);
pub const GLOW_POPUP: Color = Color::new(0.27, 0.14, 0.43, 1.0);
pub const GLOW_WREATH: Color = Color::new(0.6, 0.5, 1.0, 1.0);
pub const STAR_PALE: Color = hex(0xf2eeff);

// Pink: the action colour; rose (`SELECTED`) is the pick
pub const PINK_HI: Color = hex(0xf7a0c6);
pub const PINK: Color = hex(0xf07fae);
pub const PINK_LO: Color = hex(0xc94b85);
pub const PINK_DROP: Color = hex(0x7a1e4a);
pub const BLUSH: Color = hex(0xffd0e3);
pub const GLOW_PINK: Color = Color::new(0.94, 0.5, 0.68, 1.0);
/// The glow under a Selected control (`ui/state.rs`).
pub const GLOW_SELECTED: Color = Color::new(0.95, 0.5, 0.7, 1.0);
pub const PLUM: Color = hex(0x7a2a62);

// Warm whites: numbers and paper, free to use (a minutes dial, Win's "+n", an open place's name). Not gold.
pub const CREAM: Color = hex(0xfff6c8);
pub const CREAM_PALE: Color = hex(0xfff6dc);
pub const CREAM_GLOW: Color = Color::new(1.0, 0.96, 0.8, 1.0);
/// A just-hatched starling, still half light (#603): her sprite tinted pale before she settles to white.
pub const HALF_LIGHT: Color = Color::new(1.0, 0.97, 1.0, 0.92);
pub const MOON_PALE: Color = Color::new(1.0, 0.965, 0.81, 1.0);

// Golds: EARNED only (moves gained, gifts, lit stars, reward stamps). Never a title, a pick or a plain chip.
pub const GLOW_GOLD: Color = crate::jewel::GEMS[2];
pub const PARCEL_GOLD: Color = hex(0xffd166);
pub const STAR_GOLD: Color = hex(0xffe39a);
pub const SUN_GOLD: Color = hex(0xf2d36b);
pub const TOKEN_GOLD: Color = hex(0xf6dc8a);
pub const COIN_GOLD: Color = hex(0xf2c96b);
pub const GLOW_WARM: Color = Color::new(1.0, 0.95, 0.75, 1.0);
pub const CHARGE_RING: Color = Color::new(1.0, 0.95, 0.6, 1.0);
pub const BOLT_GLOW: Color = Color::new(1.0, 0.95, 1.0, 1.0);
pub const ROAD_SPARK: Color = hex(0xfff6d8);
pub const ROAD_NEXT: Color = Color::new(0.62, 0.58, 0.88, 1.0);
pub const ROAD_AHEAD: Color = Color::new(0.4, 0.37, 0.7, 1.0);

// Mana and the orb
/// Focus mana (sky): the orb's glass, the mana from deep to bright, and the ink that drops behind text on it.
pub const ORB_GLASS: Color = hex(0x10163a);
pub const MANA_DEEP: Color = hex(0x1d3f8f);
pub const MANA_MID: Color = hex(0x4f9be8);
/// Par gold (#1007): the mana above par in the moves orb, honey at the boundary to bright at the surface.
pub const PAR_GOLD_DEEP: Color = hex(0xdc8c29);
pub const PAR_GOLD_HI: Color = hex(0xffd673);
pub const MANA_INK: Color = hex(0x0f1a3d);
pub const GLOW_MANA: Color = Color::new(0.55, 0.78, 1.0, 1.0);
/// The wardrobe (#851): a door's solid panel, and an outfit not hers yet drawn as a dark silhouette under its
/// constellation (#445).
pub const DOOR_FACE: Color = Color::new(0.13, 0.1, 0.32, 0.97);
/// The record player (#852): a record's vinyl.
pub const VINYL: Color = Color::new(0.05, 0.04, 0.12, 1.0);
pub const CONSTELLATION_INK: Color = Color::new(0.09, 0.07, 0.26, 0.92);
pub const SPARK_BLUE: Color = Color::new(0.75, 0.88, 1.0, 1.0);
pub const STAR_BLUE: Color = Color::new(0.72, 0.82, 1.0, 1.0);
pub const ORB_HALO: Color = Color::new(0.8, 0.92, 1.0, 1.0);
pub const DAWN_PEACH: Color = hex(0xffaf8c);
pub const DAWN_PINK: Color = hex(0xeb87c8);
pub const GLOW_DAWN: Color = Color::new(0.95, 0.7, 0.55, 1.0);
pub const GLOW_SUN: Color = Color::new(0.95, 0.83, 0.42, 1.0);

// Paper: diary, herbarium, journal
pub const PAPER_TOP: Color = hex(0xfffaf0);
pub const PAPER_FOOT: Color = hex(0xf6e8f4);
pub const BOOK_FOOT: Color = hex(0xf3e6f2);
pub const DIARY_LABEL: Color = hex(0x9a6fb0);
pub const DIARY_INK: Color = hex(0x7a2e62);
pub const DIARY_LINE: Color = Color::new(0.75, 0.6, 0.85, 1.0);
pub const SEAL_SHEEN: Color = Color::new(1.0, 0.98, 0.94, 1.0);
pub const SPECIMEN_TOP: Color = hex(0xfdf3e3);
pub const SPECIMEN_FOOT: Color = hex(0xf2e2d4);
/// The ring round a Selected control: rose, the pick colour (`ui/state.rs`). A pick is not an earning, so never gold.
pub const SELECTED: Color = hex(0xe0609a);
pub const UNFOUND_SHADE: Color = hex(0x2a1f55);
pub const PENCIL: Color = Color::new(0.6, 0.45, 0.6, 1.0);
pub const PENCIL_DIM: Color = Color::new(0.55, 0.4, 0.6, 1.0);
pub const TAPE: Color = Color::new(1.0, 0.75, 0.86, 1.0);

// The satchel
pub const VELVET: Color = hex(0x3b1f66);
pub const VELVET_NAP: Color = hex(0x5a3590);
pub const VELVET_FOLD: Color = hex(0x4a2a7c);
pub const VELVET_HOLLOW: Color = hex(0x26113f);

// Charms and the pendant
pub const PENDANT_RIM: Color = hex(0x7a1d47);
pub const PENDANT: Color = hex(0xc93a76);
pub const PENDANT_FACET_DARK: Color = hex(0x9e2a5c);
pub const PENDANT_FACET: Color = hex(0xb8316c);
pub const HEART_PINK: Color = hex(0xff8fbb);
pub const PENDANT_FACET_LIT: Color = hex(0xffa9c9);
pub const PENDANT_TABLE: Color = hex(0xf2669f);
pub const PENDANT_MARK: Color = Color::new(0.48, 0.07, 0.25, 1.0);
pub const THREAD_PINK: Color = hex(0xffd6e6);
pub const PEARL: Color = hex(0xead9fb);
pub const PEARL_HI: Color = hex(0xfbf3ff);

// Feed and Bumbleina's cloud
pub const GLOW_FEED: Color = Color::new(1.0, 0.8, 0.92, 1.0);
pub const GLOW_HEART: Color = Color::new(1.0, 0.85, 0.92, 1.0);
pub const GLOW_MOUTH: Color = Color::new(1.0, 0.75, 0.85, 1.0);
pub const GLOW_TREAT: Color = Color::new(1.0, 0.85, 0.6, 1.0);
pub const CHEEK: Color = Color::new(1.0, 0.6, 0.75, 1.0);
pub const FLUFF: Color = hex(0xfbf8ff);
pub const FLUFF_PINK: Color = hex(0xf6b8d2);
pub const FLUFF_INK: Color = hex(0x3b2a5c);

// Cups, tins and pots
pub const CUP_LOCKED: Color = hex(0x2e2556);
pub const CUP_LIT: Color = hex(0xc8bff0);
pub const CUP_SHADE: Color = hex(0xb3a8e2);
pub const CUP_RIM_LOCKED: Color = hex(0x4a3f78);
pub const CUP_SOIL: Color = hex(0x6b4a3a);
pub const SHEET_INK: Color = hex(0x3a2a6e);
pub const CLOUD_DRY: Color = hex(0x9c94c4);
pub const JAR_TOP: Color = hex(0xfff6e6);
pub const JAR_FOOT: Color = hex(0xf0d9c0);

// Place signs and lights
pub const PARCHMENT: Color = hex(0xf6e6cc);
pub const SIGN_FOOT: Color = hex(0xe2c9a4);
pub const SIGN_NAIL: Color = hex(0xc9a06a);
pub const OK_GREEN: Color = hex(0x9fe6c0);
pub const MOONLIT: Color = hex(0xe9e2ff);
pub const LAMP: Color = hex(0xffd98a);
pub const BUTTER: Color = hex(0xfff2b0);
pub const HONEY: Color = hex(0xffc94a);

// Garden
pub const SKY_TOP: Color = hex(0x18124a);
pub const SKY_LOW: Color = hex(0x34307e);
pub const SKY_MOONLIT: Color = hex(0x4c4aa0);
pub const MOON_FACE: Color = hex(0xfff3c4);
/// Her moon (#879, `ui/moon.rs`): the lit part's core and lilac edge, the unlit night and its faint rim.
pub const MOON_CORE: Color = hex(0xfffbe8);
pub const MOON_EDGE: Color = hex(0xc9a8ff);
pub const MOON_NIGHT: Color = hex(0x2a2266);
pub const MOON_RIM: Color = hex(0xece6ff);
pub const ISLE_FAR: Color = hex(0x4a4596);
pub const ISLE_GRASS_FAR: Color = hex(0x3c6f6a);
pub const CASTLE_FAR: Color = hex(0x5a54a8);
pub const CASTLE_ROOF_FAR: Color = hex(0x8a7fd0);
pub const WINDOW_LIT: Color = hex(0xffe59a);
pub const MIST: Color = hex(0xc9c0f0);
pub const CLOUD_SHADE: Color = hex(0xb9b0ea);
pub const CLOUD_TOP: Color = hex(0xf1eeff);
pub const PICKET: Color = hex(0xe8dcc8);
pub const PICKET_SHADE: Color = hex(0xb9a98e);
pub const GRASS_DEEP: Color = hex(0x3f8a52);
pub const GRASS: Color = hex(0x67bf6e);
pub const TUFT: Color = hex(0x8ed98a);
pub const SOIL_DEEP: Color = hex(0x4a3026);
pub const SOIL: Color = hex(0x6b4636);
pub const SOIL_HI: Color = hex(0x8a5c45);
pub const ROCK: Color = hex(0x6c6596);
pub const ROCK_HI: Color = hex(0x8a84b0);
pub const PETAL_WHITE: Color = hex(0xfff6fb);
pub const PETAL_PINK: Color = hex(0xffb3cf);
pub const FIREFLY_GLOW: Color = hex(0xd6ff9a);
pub const FIREFLY: Color = hex(0xf4ffd0);
pub const DROPLET: Color = hex(0xbff7d0);
pub const TIN_MINT: Color = hex(0x9fe0cc);
pub const BRASS: Color = hex(0xc99a48);
pub const LEAF: Color = hex(0x7fd88f);
pub const LEAF_PALE: Color = hex(0xb6eca0);
pub const LEAF_PALER: Color = hex(0xc8f2a8);
pub const TAG_FRUIT: Color = hex(0xff8f7a);
pub const TAG_MUSHROOM: Color = hex(0xe6d8c0);
pub const TAG_VEG: Color = hex(0x9bdc8c);
pub const TAG_CRYSTAL: Color = hex(0xb9a6ff);

// Barn
pub const HAY: Color = hex(0xb8894a);
pub const HAY_HI: Color = hex(0xe5bd6c);
pub const STRAW_GLINT: Color = hex(0xfbe3a0);
pub const WALL_TOP: Color = hex(0x3a2244);
pub const WALL_LOW: Color = hex(0x1d1030);
pub const WALL_WARM: Color = hex(0x7a4a4e);
pub const PLANK_LINE: Color = hex(0x140a22);
pub const WINDOW_FRAME: Color = hex(0x2a1633);
pub const BLUEPRINT_PAPER: Color = hex(0x1c214c);
pub const WINDOW_NIGHT: Color = hex(0x2b3f86);
pub const WINDOW_BAR: Color = hex(0x4a2c3c);
pub const WINDOW_RIM: Color = hex(0x5a3446);
pub const BALE_TOP: Color = hex(0xf2cf7a);
pub const BALE_STRAW: Color = hex(0xa8743e);
pub const BALE_BAND: Color = hex(0x8c5a3a);
pub const LAMP_GLASS: Color = hex(0xffe9b0);
pub const LAMP_GLASS_DARK: Color = hex(0x3b2d5c);
pub const FLAME: Color = hex(0xff9a3c);
pub const EMBER: Color = hex(0xfff2c8);
pub const PAIL_DARK: Color = hex(0xb07a42);
pub const PAIL: Color = hex(0xe2b070);
pub const PAIL_STAVE: Color = hex(0x8c5a30);
pub const PAIL_RIM: Color = hex(0xd9a66a);
pub const PICTURE_GLOW: Color = hex(0xbfd8ff);
pub const PICTURE_SKY: Color = hex(0x2e4a7a);
pub const PICTURE_HILL: Color = hex(0x6fae7c);
pub const PICTURE_PATH: Color = hex(0xe9e0c8);
pub const BARN_RED: Color = hex(0xb5525a);
pub const MILK: Color = hex(0xfffdf6);
pub const COAT_CREAM: Color = hex(0xfff4e0);

// Caves
pub const STARSHINE: Color = hex(0xffe9a8);
/// The starshine shard's cut facets and rim (#444); its fill is `LAMP`.
pub const SHARD_FACET: Color = hex(0xfff6d8);
pub const SHARD_RIM: Color = hex(0xfffdfa);
pub const MINT_GLOW: Color = hex(0xb5ffe8);
pub const CRYSTAL_CLEAR: Color = hex(0xe8f4ff);
pub const CRYSTAL_PINK: Color = hex(0xffc9ec);
pub const PLANT_GLOW: Color = hex(0x9ff0d8);
pub const CAVE_TOP: Color = hex(0x100b22);
pub const CAVE_LOW: Color = hex(0x1c1538);
pub const CAVE_LIT: Color = hex(0x2e2458);
pub const CAVE_ARC: Color = hex(0x3a2f66);
pub const CAVE_SHELF: Color = hex(0x2a2256);
pub const CAVE_EDGE: Color = hex(0x5a4f96);
pub const STALACTITE: Color = hex(0x2f2660);
pub const STALACTITE_LIT: Color = hex(0x3b3172);
pub const DRIP: Color = hex(0xd8e8ff);
pub const FLOOR_FRONT: Color = hex(0x1a1433);
pub const FLOOR_BACK: Color = hex(0x251d48);
pub const POOL: Color = hex(0x2c4596);
pub const STALAGMITE: Color = hex(0x2c2352);
pub const LEDGE_SIDE: Color = hex(0x3a3366);
pub const LEDGE_HI: Color = hex(0x7c75a8);
pub const MOSS: Color = hex(0x3f9e86);
pub const MOSS_HI: Color = hex(0x6fd3b0);
pub const CAVE_MOUTH: Color = hex(0x07041a);

pub const DIARY_RULE: Color = DIARY_LINE.with_alpha(0.35);

// Kitchen
pub const FIRE: Color = crate::jewel::GEMS[1];
pub const KITCHEN_TILE_TOP: Color = hex(0x2a1840);
pub const KITCHEN_TILE_LOW: Color = hex(0x3a2048);
pub const KITCHEN_TILE_WARM: Color = hex(0x7a3f4e);
pub const GROUT: Color = hex(0x4c2f5e);
pub const HERB_SAGE: Color = hex(0x6fbf73);
pub const HERB_LAVENDER: Color = hex(0xb98cff);
pub const HERB_TIE: Color = hex(0xc93a76);
pub const SHELF_WOOD: Color = hex(0x8c5a3a);
pub const JAR_LID: Color = hex(0xe8dcc8);
pub const STOVE_TOP: Color = hex(0x3a3366);
pub const STOVE_LOW: Color = hex(0x241f48);
pub const BRASS_HI: Color = hex(0xe2b070);
pub const BRASS_LO: Color = hex(0xa8743e);
pub const OVEN_DARK: Color = hex(0x2a1426);
pub const COPPER_DARK: Color = hex(0x9a4f3a);
pub const COPPER: Color = hex(0xe08a5a);
pub const COPPER_RIM: Color = hex(0xf2a878);
/// A crop's own colour on a plate or book row (kitchen::crop_colour), so no dish draws two of its plants alike (#1130).
pub const CROP_TOMATO: Color = hex(0xe8503a);
pub const CROP_STRAWBERRY: Color = hex(0xe8365d);
pub const CROP_CHANTERELLE: Color = hex(0xf2b84b);
pub const CROP_MOREL: Color = hex(0xa8845c);
pub const CROP_ENOKI: Color = hex(0xfff7e0);
pub const CROP_TOADSTOOL: Color = hex(0xc2455e);
pub const CROP_GLOWCAP: Color = hex(0x8fe3d0);
pub const COPPER_HANDLE: Color = hex(0xe2a070);
pub const COPPER_SMALL: Color = hex(0xc9744a);
pub const LID: Color = hex(0xd98a5a);
pub const LID_TOP: Color = hex(0xe8a070);
pub const POT_EMPTY: Color = hex(0x3a2a50);
pub const BOOK_COVER: Color = hex(0x8a3f8f);
pub const BOOK_COVER_DEEP: Color = hex(0x5a2a6e);
pub const BOOK_BOARD: Color = hex(0x7a347f);
pub const BOOK_BOARD_DEEP: Color = hex(0x43205a);
pub const BOOK_SPINE: Color = hex(0x3a1a4a);
pub const PAGE_TOP: Color = hex(0xfbf1df);
pub const PAGE_FOOT: Color = hex(0xf1e0c4);
pub const PAGE_EDGE: Color = hex(0xd9c29e);
pub const RECIPE_SHADOW: Color = hex(0x3a2850);
pub const RECIPE_NOTE: Color = hex(0x6a4a7a);
/// Each dish's soup in the pot, in `Dish::ALL` order.
pub const SOUP: [Color; 12] = [
    crate::jewel::GEMS[1], crate::jewel::GEMS[2], hex(0xffd46a), hex(0xf2c27a), hex(0xffc4d8), hex(0xffb88a),
    hex(0x9bdc8c), hex(0xb08a6a), hex(0xf6d9a0), hex(0x9ff0b0), hex(0xd98ad8), hex(0xff8fa0),
];

// Stats medallions (#650)
/// The win-rate ring around a level's number.
pub const WIN_RING: Color = hex(0xffb38a);
/// A level she keeps losing: its ring and the tint behind its number.
pub const STRUGGLED: Color = hex(0x5f8f9a);

// Take A's desk and sky-lit tracing paper (#577).
pub const STUDY_PAPER: Color = hex(0x1c214d);
pub const STUDY_GRID: Color = Color::new(0.30, 0.34, 0.62, 0.35);
pub const STUDY_RAFTERS: Color = hex(0x291a42);
pub const STUDY_WALL: Color = hex(0x3d244d);
pub const STUDY_DESK: Color = hex(0x5c383d);
pub const STUDY_DESK_RIM: Color = hex(0x80524d);
