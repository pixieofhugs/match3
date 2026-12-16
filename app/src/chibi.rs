//! Chibi Bumbleina (#599, #673): one sprite per page activity and art, hovering where the page's action is.
//! Her outfit picks the art (girl / neutral / boy): the wardrobe's pick (#851), else her title's. Screens never name a file:
//! they call `draw` with an `Act` and a rect, and the art main.rs passes (`bee`) says which of the three she wears.
//! Feed animates the lids and cheeks locally. The wings are baked into each sprite (#758).
pub(crate) mod feed;
pub(crate) mod reaction;
use coven_meta::copy::{Bumbleina, Pronouns};
use macroquad::prelude::*;
use std::{cell::RefCell, collections::HashMap};

use crate::stage::draw_texture_ex;

/// Which of the three arts she wears.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Art {
    #[default]
    Girl,
    Neutral,
    Boy,
}

impl Art {
    /// she/her is girl, he/him is boy; they/them or any custom set is neutral (Molly, 2026-12-12).
    pub fn of(p: &Pronouns) -> Art {
        if *p == Pronouns::she_her() {
            Art::Girl
        } else if *p == Pronouns::he_him() {
            Art::Boy
        } else {
            Art::Neutral
        }
    }

    /// The wardrobe's outfits in order (#851): star dress, overalls, prince coat.
    pub const OUTFITS: [Art; 3] = [Art::Girl, Art::Neutral, Art::Boy];

    /// The art of outfit `i`: the founder's "first light" wears the star dress's for now (placeholder for the art session, #1379).
    pub fn outfit(i: usize) -> Option<Art> {
        if i == coven_meta::shop::FIRST_LIGHT as usize { Some(Art::Girl) } else { Art::OUTFITS.get(i).copied() }
    }

    /// What she wears: the wardrobe's pick, or her title's outfit until she has picked one (#851).
    pub fn worn(b: &Bumbleina) -> Art {
        b.worn.and_then(|w| Art::outfit(w as usize)).unwrap_or_else(|| Art::of(&b.pronouns))
    }
}

/// What she is doing: the page she is on.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act {
    Main,
    FocusSetup,
    FocusRun,
    FocusDone,
    BreakOver,
    BankEmpty,
    OutOfMoves,
    Reunion,
    Feed,
    Bloom,
    Garden,
    /// Cut at the waist, to sink into the pot.
    Kitchen,
    Win,
    /// Head and shoulders.
    Settings,
    Create,
    StarterGift,
}

/// `$a` is the file name before the art, `$b` after it.
macro_rules! sprites {
    ($($act:ident => ($a:literal, $b:literal)),* $(,)?) => {
        /// Every act the macro lists, so `decode` and `warm` can't miss one.
        const ACTS: &[Act] = &[$(Act::$act),*];

        fn bytes(act: Act, art: Art) -> &'static [u8] {
            match (act, art) {
                $(
                    (Act::$act, Art::Girl) => include_bytes!(concat!("../art/bumbleina/chibi/", $a, "girl", $b, ".png")).as_slice(),
                    (Act::$act, Art::Neutral) => include_bytes!(concat!("../art/bumbleina/chibi/", $a, "neutral", $b, ".png")).as_slice(),
                    (Act::$act, Art::Boy) => include_bytes!(concat!("../art/bumbleina/chibi/", $a, "boy", $b, ".png")).as_slice(),
                )*
            }
        }
    };
}
sprites! {
    Main => ("main-", ""), FocusSetup => ("focus-setup-", ""), FocusRun => ("focus-run-", ""),
    FocusDone => ("focus-done-", ""), BreakOver => ("break-over-", ""), BankEmpty => ("bank-empty-", ""),
    OutOfMoves => ("out-of-moves-", ""), Reunion => ("reunion-", ""), Feed => ("feed-", ""), Bloom => ("bloom-", ""),
    Garden => ("garden-", ""), Kitchen => ("kitchen-", "-waist"), Win => ("win-", ""), Settings => ("settings-", ""),
    Create => ("create-", ""), StarterGift => ("starter-gift-", ""),
}

/// Decodes all of `art`'s sprites in `ACTS` order (CPU only, so any thread), for `warm`.
pub fn decode(art: Art) -> Vec<Image> {
    crate::plants::decode_all(&ACTS.iter().map(|&a| bytes(a, art)).collect::<Vec<_>>())
}

/// Uploads what `decode` made, so no page decodes a sprite on the frame it first draws it (#779).
pub fn warm(art: Art, images: Vec<Image>) {
    TEX.with(|c| c.borrow_mut().extend(ACTS.iter().copied().zip(images).map(|(a, i)| ((a, art), Texture2D::from_image(&i)))));
}

/// Decodes and uploads `art` now, unless it already is: for when the pronouns change.
pub fn preload(art: Art) {
    if !TEX.with(|c| c.borrow().contains_key(&(Act::Main, art))) {
        warm(art, decode(art));
    }
}

thread_local! {
    /// Each sprite, decoded ahead (`warm`) or on first use.
    static TEX: RefCell<HashMap<(Act, Art), Texture2D>> = RefCell::new(HashMap::new());
}

fn tex(act: Act, art: Art) -> Texture2D {
    TEX.with(|c| c.borrow_mut().entry((act, art)).or_insert_with(|| Texture2D::from_file_with_format(bytes(act, art), Some(ImageFormat::Png))).clone())
}

/// Where `draw` puts the sprite: as big as fits in `r` without changing its shape, centred, feet on `r`'s bottom.
pub fn fit(r: Rect, size: Vec2) -> Rect {
    let s = (r.w / size.x).min(r.h / size.y);
    let d = size * s;
    Rect::new(r.center().x - d.x / 2.0, r.bottom() - d.y, d.x, d.y)
}

/// Draws her doing `act` in `r`, still (parts-only motion waits for #758's wing layers), and tells the speech clouds
/// where her face is. Returns where she is.
pub fn draw(art: Art, act: Act, r: Rect) -> Rect {
    draw_tinted(art, act, r, WHITE)
}

/// `draw`, with the sprite's colour multiplied by `tint` (an alpha fades her in).
pub fn draw_tinted(art: Art, act: Act, r: Rect, tint: Color) -> Rect {
    let at = draw_quiet(art, act, r, tint);
    crate::screens::speaker(vec2(at.center().x, at.y + at.h * 0.28));
    at
}

/// The cook's sleeves and painted utensil travel around the bowl together.
pub(crate) fn stir(art: Art, frame: Rect, phase: Option<f32>) {
    // Hats occupy much of these drawings; point speech to the face below the brim.
    let speaker = |at: Rect| {
        let x = match art { Art::Girl => 0.43, Art::Boy => 0.48, Art::Neutral => 0.52 };
        crate::screens::speaker(at.point() + vec2(x * at.w, 0.69 * at.h));
    };
    let Some(phase) = phase else {
        speaker(draw_quiet(art, Act::Kitchen, frame, WHITE));
        return;
    };
    let tx = tex(Act::Kitchen, art);
    let at = fit(frame, tx.size());
    let travel = vec2(phase.cos() * at.w * 0.031, phase.sin() * at.h * 0.017);
    let mut mesh = Mesh { vertices: Vec::with_capacity(16), indices: Vec::with_capacity(54), texture: Some(tx) };
    // Full travel along the spoon and hands at the bottom left; the face and far wing stay pinned.
    for (row, (v, sleeve)) in [(0.0, 0.0), (0.66, 0.0), (0.84, 0.35), (1.0, 1.0)].into_iter().enumerate() {
        for (col, (u, hand)) in [(0.0, 1.0), (0.48, 1.0), (0.70, 0.0), (1.0, 0.0)].into_iter().enumerate() {
            let p = at.point() + vec2(u * at.w, v * at.h) + travel * (hand * sleeve);
            mesh.vertices.push(Vertex::new(p.x, p.y, 0.0, u, v, WHITE));
            if row > 0 && col > 0 {
                let i = (row * 4 + col) as u16;
                mesh.indices.extend_from_slice(&[i - 5, i - 4, i, i - 5, i, i - 1]);
            }
        }
    }
    crate::stage::draw_mesh(&mesh);
    speaker(at);
}

/// `draw_tinted` without telling the speech clouds where her face is: for a small copy of her that is not the speaker.
pub fn draw_quiet(art: Art, act: Act, r: Rect, tint: Color) -> Rect {
    let tx = tex(act, art);
    let at = fit(r, vec2(tx.width(), tx.height()));
    draw_texture_ex(&tx, at.x, at.y, tint, DrawTextureParams { dest_size: Some(vec2(at.w, at.h)), ..Default::default() });
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pronouns_pick_the_art() {
        let _serial = crate::ui::local::serial();
        assert_eq!(Art::of(&Pronouns::she_her()), Art::Girl);
        assert_eq!(Art::of(&Pronouns::he_him()), Art::Boy);
        assert_eq!(Art::of(&Pronouns::they_them()), Art::Neutral);
        assert_eq!(Art::of(&Pronouns::custom("xe", "xem", "xyr", false)), Art::Neutral);
    }

    #[test]
    fn the_wardrobe_dresses_her_and_leaves_her_pronouns() {
        let _serial = crate::ui::local::serial();
        let mut b = Bumbleina { pronouns: Pronouns::he_him(), ..Default::default() };
        assert_eq!(Art::worn(&b), Art::Boy, "never changed: the title's outfit");
        b.worn = Some(0);
        assert_eq!((Art::worn(&b), b.pronouns.clone()), (Art::Girl, Pronouns::he_him()));
        b.worn = Some(9);
        assert_eq!(Art::worn(&b), Art::Boy, "an unknown outfit falls back to the title's");
    }

    #[test]
    fn fit_keeps_the_shape_and_centres() {
        let _serial = crate::ui::local::serial();
        let f = fit(Rect::new(0.0, 0.0, 100.0, 100.0), vec2(300.0, 400.0));
        assert_eq!((f.w, f.h, f.x, f.y), (75.0, 100.0, 12.5, 0.0));
        let wide = fit(Rect::new(0.0, 0.0, 100.0, 100.0), vec2(400.0, 200.0));
        assert_eq!((wide.w, wide.h, wide.y), (100.0, 50.0, 50.0), "feet stay on the bottom");
    }
}
