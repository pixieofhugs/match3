//! Design prototype for #656 (Molly 2026-12-13): a tap on an empty plot opens the seeds on the Garden page, in a seed
//! box where the ribbon was; her wish first, then seeds a found recipe is missing, then the rest. Drag a packet onto
//! the mound (a tap plants it as the fallback). Shots only, never merged. SIGILS_TRAY=1 turns it on,
//! SIGILS_TRAYDRAG=t (0..1) pins a drag of the first packet that far to the mound.
use super::*;
use coven_meta::garden::{Bud, Species};
use coven_meta::kitchen::{Dish, Ingredient, Kitchen, Lack};
use crate::plants::{Plants, Stage};
use coven_meta::Save;

thread_local! {
    static TEX: [Texture2D; 2] = [
        include_bytes!("../../art/garden/seed-box.png").as_slice(),
        include_bytes!("../../art/garden/seed-packet.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

pub fn on() -> bool {
    std::env::var("SIGILS_TRAY").is_ok()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Wish,
    Recipe,
    Plain,
}

/// The seeds held, in tray order: her wish, then seeds whose harvest a found recipe is missing, then the rest as held.
pub fn order(held: &[(Species, usize)], want: Option<Species>, book: &[Dish], lacks: impl Fn(Dish) -> Option<Lack>) -> Vec<(Species, usize, Mark)> {
    let recipe = |s: Species| book.iter().any(|&d| lacks(d) == Some(Lack::Ingredient(Ingredient::Plant(s))));
    let mut v: Vec<_> = held.iter().map(|&(s, n)| (s, n, if want == Some(s) { Mark::Wish } else if recipe(s) { Mark::Recipe } else { Mark::Plain })).collect();
    v.sort_by_key(|x| x.2 as u8); // stable: held order within each group
    v
}

/// The tray under the picker row, with the bed (the mound in the arch) as the drop target.
pub fn draw(jw: &Jewels, k: &Mock, save: &Save, art: [&Plants; 3], bed: Vec2, now: f32) {
    let m = k.m;
    let g = &save.garden;
    let seeds = order(&super::pot_sheet::held(g), save.want, &save.kitchen.book, |d| Kitchen::lacking(d, g, &save.barn));
    let drag = std::env::var("SIGILS_TRAYDRAG").ok().and_then(|v| v.parse::<f32>().ok());
    TEX.with(|tex| {
        let (bt, pt) = (&tex[0], &tex[1]);
        let bw = 368.0 * m;
        let bh = bw * bt.height() / bt.width() * 0.62; // a low box: the packets stand tall in it
        let tint = Color::new(0.86, 0.86, 0.92, 1.0); // its relit halo is quieter than the packets'
        let b0 = vec2(k.p(195.0, 0.0).x - bw / 2.0, k.p(0.0, 838.0).y - bh);
        let front = 0.36; // where the box's front board starts, as a fraction of its height
        draw_texture_ex(bt, b0.x, b0.y, tint, DrawTextureParams { dest_size: Some(vec2(bw, bh)), ..Default::default() });
        let (pw, ph) = (56.0 * m, 56.0 * m * pt.height() / pt.width());
        let slot = |i: usize| vec2(k.p(195.0 + (i as f32 - 2.0) * 66.0, 0.0).x, b0.y + bh * front + 20.0 * m); // a packet's foot
        for (i, &(s, n, mark)) in seeds.iter().take(5).enumerate() {
            let lifted = i == 0;
            let foot = slot(i) - vec2(0.0, if lifted { 16.0 } else { 0.0 } * m);
            if drag.is_some() && i == 0 {
                // its place stays as a soft gap while it's in the air
                continue;
            }
            packet(jw, pt, art, s, n, mark, foot, pw, ph, lifted, 0.0, m, now);
        }
        // the box front over the packets' feet
        let src = Rect::new(0.0, bt.height() * front, bt.width(), bt.height() * (1.0 - front));
        draw_texture_ex(bt, b0.x, b0.y + bh * front, tint, DrawTextureParams { dest_size: Some(vec2(bw, bh * (1.0 - front))), source: Some(src), ..Default::default() });
        if seeds.len() > 5 {
            // more seeds than fit: the box scrolls sideways; a little "+n" tag says so
            let c = vec2(b0.x + bw - 22.0 * m, b0.y + bh * front + 14.0 * m);
            let label = format!("+{}", seeds.len() - 5);
            draw_circle(c.x, c.y, 13.0 * m, PILL_DARK);
            draw_circle_lines(c.x, c.y, 13.0 * m, 1.2 * m, SILVER);
            text(Style::Caption.px(11.0 * m).tint(CREAM), &label, c + vec2(0.0, 4.0 * m), 0.5);
        }
        if seeds.is_empty() {
            text(Style::Caption.px(12.0 * m).tint(LABEL), "no seeds yet! a win finds one", vec2(k.p(195.0, 0.0).x, b0.y + bh * 0.2), 0.5);
        }
        // the drag: the packet rides an arc up to the mound, which lights to say "drop here"
        if let (Some(t), Some(&(s, n, mark))) = (drag, seeds.first()) {
            let from = slot(0) - vec2(0.0, ph * 0.5);
            let to = bed - vec2(0.0, 30.0 * m);
            let mid = (from + to) / 2.0 + vec2(-60.0, 0.0) * m;
            let at = |u: f32| from * (1.0 - u) * (1.0 - u) + mid * 2.0 * u * (1.0 - u) + to * u * u;
            dotted(&(0..=20).map(|i| at(i as f32 / 20.0 * t)).collect::<Vec<_>>(), 5.0 * m, 1.0 * m, fade(LIGHT[3], 0.6));
            let near = ((t - 0.6) / 0.4).clamp(0.0, 1.0);
            jw.glow(bed, (70.0 + 20.0 * near) * m, fade(GLOW_MINT_OR(), 0.25 + 0.35 * near));
            outline(&(0..=40).map(|i| bed + Vec2::from_angle(i as f32 * TAU / 40.0) * vec2(64.0, 24.0) * m).collect::<Vec<_>>(), 2.0 * m, fade(LIGHT[3], 0.5 + 0.5 * near));
            let p = at(t);
            packet(jw, pt, art, s, n, mark, p + vec2(0.0, ph * 0.6), pw * 1.25, ph * 1.25, true, -0.18 + 0.1 * t, m, now);
        }
    });
}

/// A little heart of radius `r` about `c`.
fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.5, c.y - r * 0.2, r * 0.6, col);
    draw_circle(c.x + r * 0.5, c.y - r * 0.2, r * 0.6, col);
    draw_triangle(c + vec2(-r * 1.08, 0.0), c + vec2(r * 1.08, 0.0), c + vec2(0.0, r * 1.05), col);
    draw_triangle(c + vec2(-r * 1.0, -r * 0.2), c + vec2(r * 1.0, -r * 0.2), c + vec2(0.0, r * 0.9), col);
}

#[allow(non_snake_case)]
fn GLOW_MINT_OR() -> Color {
    GEMS[3]
}

/// One seed packet standing at `foot` (bottom centre): the cream packet, the bloom in its window, a count, its mark.
#[allow(clippy::too_many_arguments)]
fn packet(jw: &Jewels, pt: &Texture2D, art: [&Plants; 3], s: Species, n: usize, mark: Mark, foot: Vec2, w: f32, h: f32, lifted: bool, rot: f32, m: f32, now: f32) {
    let top = foot - vec2(w / 2.0, h);
    if lifted {
        jw.glow(foot - vec2(0.0, h * 0.55), w * 1.3, fade(match mark { Mark::Wish => PINK, Mark::Recipe => GEMS[1], Mark::Plain => GEMS[3] }, 0.35));
    }
    draw_texture_ex(pt, top.x, top.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: rot, ..Default::default() });
    // the window holds the plant in bloom
    let seat = top + vec2(w * 0.5, h * 0.66);
    super::garden::grown(art, Bud::Plant(s), Stage::Bloom, seat, h * 0.42);
    if n > 1 {
        let c = top + vec2(w * 0.12, h * 0.1);
        draw_circle(c.x, c.y, 9.0 * m, PILL_DARK);
        text(Style::Caption.px(10.0 * m).tint(CREAM), &format!("{n}"), c + vec2(0.0, 3.5 * m), 0.5);
    }
    // its mark hangs on the packet's top right, on a little night disc so it reads at size
    let c = top + vec2(w * 0.92, h * 0.04);
    match mark {
        Mark::Wish => {
            jw.glow(c, 22.0 * m, fade(PINK, 0.8));
            draw_circle(c.x, c.y, 12.0 * m, PILL_DARK);
            draw_circle_lines(c.x, c.y, 12.0 * m, 1.5 * m, PETAL_PINK);
            heart(c, 7.0 * m, PETAL_PINK); // her wish heart
        }
        Mark::Recipe => {
            jw.glow(c, 20.0 * m, fade(GEMS[1], 0.7));
            draw_circle(c.x, c.y, 12.0 * m, PILL_DARK);
            draw_circle_lines(c.x, c.y, 12.0 * m, 1.5 * m, LIGHT[1]);
            // a recipe page: cream, three amber lines
            let r = Rect::new(c.x - 5.5 * m, c.y - 7.0 * m, 11.0 * m, 14.0 * m);
            draw_rectangle(r.x, r.y, r.w, r.h, CREAM);
            for i in 0..3 {
                let y = r.y + (4.0 + 3.5 * i as f32) * m;
                draw_line(r.x + 2.0 * m, y, r.right() - 2.0 * m, y, 1.0 * m, GEMS[1]);
            }
        }
        Mark::Plain => {}
    }
    let _ = now;
}

#[test]
fn order_puts_the_wish_then_recipe_seeds_first() {
    use Species::*;
    let held = [(Kale, 1), (Corn, 2), (Pumpkin, 1), (Tomato, 1)];
    let lacks = |d: Dish| if d == Dish::ALL[0] { Some(Lack::Ingredient(Ingredient::Plant(Corn))) } else { None };
    let got: Vec<_> = order(&held, Some(Pumpkin), &[Dish::ALL[0]], lacks).into_iter().map(|x| (x.0, x.2)).collect();
    assert_eq!(got, vec![(Pumpkin, Mark::Wish), (Corn, Mark::Recipe), (Kale, Mark::Plain), (Tomato, Mark::Plain)]);
}
