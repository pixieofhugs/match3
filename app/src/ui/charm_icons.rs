//! Design prototype (#848), never lands: 24 body charm icons drawn in light (the rune grammar: halo, mana line,
//! white core) on the charm locket. SIGILS_GALLERY=charms.
use crate::blockers::light_path;
use crate::jewel::{sparkle, Jewels, GEMS, LIGHT};
use crate::ui::text::{text, Drop, Style};
use crate::ui::theme::{fade, GALLERY_INK, SILVER};
use macroquad::prelude::*;
use std::f32::consts::PI;

type P = (f32, f32);

fn arc(c: P, r: f32, a0: f32, a1: f32) -> Vec<P> {
    let n = ((a1 - a0).abs() * r * 1.2).ceil().max(6.0) as usize;
    (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| (c.0 + r * a.cos(), c.1 + r * a.sin())).collect()
}
fn ell(c: P, rx: f32, ry: f32, tilt: f32) -> Vec<P> {
    let (ct, st) = (tilt.cos(), tilt.sin());
    (0..=32).map(|i| i as f32 * 2.0 * PI / 32.0).map(|a| (rx * a.cos(), ry * a.sin())).map(|(x, y)| (c.0 + x * ct - y * st, c.1 + x * st + y * ct)).collect()
}
fn deg(d: f32) -> f32 {
    d * PI / 180.0
}
fn cubic(a: P, b: P, c: P, d: P) -> Vec<P> {
    (0..=12).map(|i| i as f32 / 12.0).map(|t| {
        let u = 1.0 - t;
        let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
        (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
    }).collect()
}
/// A path of cubic segments from `s`: each is [c1, c2, end].
fn curves(s: P, segs: &[[P; 3]]) -> Vec<P> {
    let mut out = vec![s];
    let mut at = s;
    for g in segs {
        out.extend(cubic(at, g[0], g[1], g[2]).into_iter().skip(1));
        at = g[2];
    }
    out
}
fn heart(c: P, k: f32) -> Vec<P> {
    let q = |x: f32, y: f32| (c.0 + x * k, c.1 + y * k);
    curves(q(0.0, 5.0), &[[q(-6.0, 1.0), q(-5.5, -5.0), q(-2.5, -4.5)], [q(-1.0, -4.2), q(0.0, -3.0), q(0.0, -2.2)],
        [q(0.0, -3.0), q(1.0, -4.2), q(2.5, -4.5)], [q(5.5, -5.0), q(6.0, 1.0), q(0.0, 5.0)]])
}

/// The shapes of one icon in its 24-unit box, plus where its little star sparkles go.
fn shapes(i: usize) -> (Vec<Vec<P>>, Vec<P>) {
    let l = |v: &[P]| v.to_vec();
    match i {
        // water: a drop with a shine
        0 => {
            let mut d = vec![(12.0, 3.0)];
            d.extend(arc((12.0, 15.0), 6.0, -0.5, PI + 0.5));
            d.push((12.0, 3.0));
            (vec![d, arc((12.0, 15.0), 3.4, 0.15, 1.0)], vec![(18.5, 5.0)])
        }
        // stretch: arms up in a V
        1 => (vec![arc((12.0, 5.0), 2.5, 0.0, 2.0 * PI), l(&[(12.0, 8.2), (12.0, 15.5)]), l(&[(5.0, 2.5), (12.0, 10.0), (19.0, 2.5)]),
            l(&[(7.0, 21.5), (12.0, 15.5), (17.0, 21.5)])], vec![]),
        // breathe: three breezes, two curled
        2 => {
            let mut a = l(&[(3.0, 9.0), (15.0, 9.0)]);
            a.extend(arc((15.0, 6.5), 2.5, PI / 2.0, -PI));
            let mut c = l(&[(3.0, 17.0), (13.0, 17.0)]);
            c.extend(arc((13.0, 19.2), 2.2, -PI / 2.0, PI));
            (vec![a, l(&[(6.0, 13.0), (20.0, 13.0)]), c], vec![])
        }
        // walk: two footprints
        3 => {
            let foot = |c: P| {
                let mut s: Vec<Vec<P>> = vec![ell((c.0, c.1 + 1.0), 2.6, 3.9, 0.0)];
                s.extend([(-2.0, -4.6), (0.0, -5.5), (2.0, -4.6)].map(|(x, y)| arc((c.0 + x, c.1 + y), 0.7, 0.0, 2.0 * PI)));
                s
            };
            let mut s = foot((7.5, 16.0));
            s.extend(foot((16.5, 8.5)));
            (s, vec![])
        }
        // vitamins: a capsule
        4 => {
            let (d, n) = (vec2(1.0, -1.0).normalize(), vec2(1.0, 1.0).normalize());
            let c = vec2(12.0, 12.0);
            let r = 3.6;
            let a = c - d * 5.0;
            let b = c + d * 5.0;
            let ang = n.y.atan2(n.x);
            let mut cap: Vec<P> = arc((b.x, b.y), r, ang - PI, ang);
            cap.extend(arc((a.x, a.y), r, ang, ang + PI));
            cap.push(cap[0]);
            let (m1, m2) = (c + n * r, c - n * r);
            (vec![cap, l(&[(m1.x, m1.y), (m2.x, m2.y)])], vec![(19.5, 18.0)])
        }
        // eat something: an apple with a leaf
        5 => (vec![curves((12.0, 8.0), &[[(15.0, 5.5), (20.0, 7.0), (19.5, 13.0)], [(19.0, 18.0), (15.5, 21.0), (12.0, 20.0)],
                [(8.5, 21.0), (5.0, 18.0), (4.5, 13.0)], [(4.0, 7.0), (9.0, 5.5), (12.0, 8.0)]]),
            l(&[(12.0, 8.0), (13.0, 4.0)]),
            curves((13.0, 5.0), &[[(14.5, 2.5), (17.5, 2.8), (18.5, 3.8)], [(16.5, 6.0), (14.5, 6.0), (13.0, 5.0)]])], vec![]),
        // tea: a cup on a saucer, steam rising
        6 => {
            let steam = |x: f32| (0..=8).map(|j| (x + (j as f32 * 0.8).sin() * 0.9, 7.5 - j as f32 * 0.6)).collect::<Vec<P>>();
            (vec![l(&[(5.0, 10.0), (19.0, 10.0)]), curves((5.0, 10.0), &[[(5.0, 16.0), (8.0, 19.0), (12.0, 19.0)], [(16.0, 19.0), (19.0, 16.0), (19.0, 10.0)]]),
                arc((19.3, 13.0), 2.4, -PI / 2.0, PI / 2.0), l(&[(4.0, 21.0), (20.0, 21.0)]), steam(10.0), steam(14.0)], vec![])
        }
        // shower: a rose and its drops
        7 => {
            let mut head = arc((12.0, 10.0), 6.0, PI, 2.0 * PI);
            head.push((6.0, 10.0));
            (vec![head, l(&[(12.0, 4.0), (12.0, 2.0)]), l(&[(8.0, 13.0), (7.0, 15.5)]), l(&[(12.0, 13.0), (12.0, 15.8)]), l(&[(16.0, 13.0), (17.0, 15.5)]),
                l(&[(9.6, 18.0), (9.0, 20.5)]), l(&[(14.4, 18.0), (15.0, 20.5)])], vec![])
        }
        // teeth: a tooth with a sparkle
        8 => (vec![curves((7.0, 4.0), &[[(9.0, 3.0), (10.5, 4.5), (12.0, 4.5)], [(13.5, 4.5), (15.0, 3.0), (17.0, 4.0)], [(20.0, 5.5), (19.0, 10.0), (17.5, 12.0)],
            [(16.5, 14.0), (16.5, 20.0), (15.0, 20.5)], [(13.5, 21.0), (13.0, 15.0), (12.0, 15.0)], [(11.0, 15.0), (10.5, 21.0), (9.0, 20.5)],
            [(7.5, 20.0), (7.5, 14.0), (6.5, 12.0)], [(5.0, 10.0), (4.0, 5.5), (7.0, 4.0)]])], vec![(20.0, 3.0)]),
        // rest your eyes: a closed eye, lashes down, a little z
        9 => (vec![curves((4.0, 10.0), &[[(8.0, 15.0), (16.0, 15.0), (20.0, 10.0)]]), l(&[(7.0, 12.6), (5.5, 15.0)]), l(&[(12.0, 13.8), (12.0, 16.8)]),
            l(&[(17.0, 12.6), (18.5, 15.0)]), l(&[(16.0, 3.0), (20.0, 3.0), (16.0, 7.0), (20.0, 7.0)])], vec![]),
        // sunshine
        10 => {
            let mut s = vec![arc((12.0, 12.0), 4.5, 0.0, 2.0 * PI)];
            for j in 0..8 {
                let a = j as f32 * PI / 4.0;
                s.push(l(&[(12.0 + 7.0 * a.cos(), 12.0 + 7.0 * a.sin()), (12.0 + 9.5 * a.cos(), 12.0 + 9.5 * a.sin())]));
            }
            (s, vec![])
        }
        // go outside: a round tree on the ground
        11 => {
            let mut c = arc((7.5, 12.0), 4.0, deg(90.0), deg(250.0));
            c.extend(arc((12.0, 7.5), 5.0, deg(195.0), deg(345.0)));
            c.extend(arc((16.5, 12.0), 4.0, deg(290.0), deg(450.0)));
            c.push((7.5, 16.0));
            (vec![c, l(&[(12.0, 16.0), (12.0, 21.0)]), l(&[(12.0, 18.5), (14.5, 16.5)]), l(&[(5.0, 21.0), (19.0, 21.0)])], vec![(21.0, 4.0)])
        }
        // text a friend: a speech bubble with a heart
        12 => {
            let mut b = arc((7.0, 8.0), 4.0, PI, 1.5 * PI);
            b.extend(arc((17.0, 8.0), 4.0, 1.5 * PI, 2.0 * PI));
            b.extend(arc((17.0, 12.0), 4.0, 0.0, 0.5 * PI));
            b.extend(l(&[(12.0, 16.0), (7.5, 20.0), (8.5, 16.0)]));
            b.extend(arc((7.0, 12.0), 4.0, 0.5 * PI, PI));
            b.push(b[0]);
            (vec![b, heart((12.0, 10.3), 0.62)], vec![])
        }
        // hug someone: two arms round a heart
        13 => (vec![heart((12.0, 11.5), 0.85), arc((12.0, 11.5), 8.8, deg(205.0), deg(105.0)), arc((12.0, 11.5), 8.8, deg(-25.0), deg(75.0))], vec![]),
        // say hi: a smile and a wave
        14 => (vec![arc((10.5, 13.5), 7.0, 0.0, 2.0 * PI), arc((8.0, 12.0), 0.5, 0.0, 2.0 * PI), arc((13.0, 12.0), 0.5, 0.0, 2.0 * PI),
            arc((10.5, 14.0), 3.0, deg(30.0), deg(150.0)), arc((15.0, 9.0), 6.5, deg(-75.0), deg(-15.0)), arc((15.0, 9.0), 9.0, deg(-70.0), deg(-20.0))], vec![]),
        // pet a pet: a cat's face
        15 => {
            let mut h = l(&[(14.0, 6.5), (18.0, 3.0)]);
            h.push((18.06, 9.5));
            h.extend(arc((12.0, 13.0), 7.0, deg(-30.0), deg(210.0)).into_iter().skip(1));
            h.extend(l(&[(6.0, 3.0), (10.0, 6.5), (14.0, 6.5)]));
            (vec![h, arc((9.0, 12.0), 0.6, 0.0, 2.0 * PI), arc((15.0, 12.0), 0.6, 0.0, 2.0 * PI), l(&[(11.2, 14.5), (12.8, 14.5), (12.0, 15.5), (11.2, 14.5)]),
                l(&[(2.5, 14.0), (7.0, 14.8)]), l(&[(2.8, 17.0), (7.0, 16.0)]), l(&[(21.5, 14.0), (17.0, 14.8)]), l(&[(21.2, 17.0), (17.0, 16.0)])], vec![])
        }
        // be kind to yourself: a heart with sparkles
        16 => (vec![heart((11.0, 13.0), 1.25)], vec![(19.0, 4.5), (21.0, 9.0)]),
        // tidy one thing: a broom and sparkles
        17 => (vec![l(&[(20.5, 2.5), (12.0, 11.0)]), l(&[(9.5, 9.0), (14.0, 13.5)]), l(&[(9.5, 9.0), (3.0, 13.5), (10.5, 21.0), (14.0, 13.5)]),
            l(&[(11.0, 11.5), (6.0, 16.5)]), l(&[(12.6, 12.8), (8.2, 18.8)])], vec![(17.0, 18.5), (20.5, 13.5)]),
        // water the plants: a sprout
        18 => (vec![l(&[(12.0, 21.0), (12.0, 11.0)]), curves((12.0, 15.0), &[[(9.0, 15.0), (5.0, 13.0), (5.0, 9.0)], [(9.0, 9.0), (12.0, 11.0), (12.0, 15.0)]]),
            curves((12.0, 11.0), &[[(13.5, 7.0), (16.5, 5.0), (20.0, 5.0)], [(20.0, 9.0), (16.0, 12.0), (12.0, 11.0)]]), l(&[(6.0, 21.0), (18.0, 21.0)])], vec![]),
        // journal: an open book
        19 => (vec![curves((12.0, 7.0), &[[(9.0, 5.0), (6.0, 5.0), (3.0, 6.0)]]).into_iter().chain([(3.0, 18.0)])
                .chain(curves((3.0, 18.0), &[[(6.0, 17.0), (9.0, 17.0), (12.0, 19.0)]]).into_iter().skip(1)).collect(),
            curves((12.0, 7.0), &[[(15.0, 5.0), (18.0, 5.0), (21.0, 6.0)]]).into_iter().chain([(21.0, 18.0)])
                .chain(curves((21.0, 18.0), &[[(18.0, 17.0), (15.0, 17.0), (12.0, 19.0)]]).into_iter().skip(1)).collect(),
            l(&[(12.0, 7.0), (12.0, 19.0)]), l(&[(5.5, 10.0), (9.5, 10.0)]), l(&[(5.5, 13.0), (9.5, 13.0)])], vec![(16.5, 11.5)]),
        // music
        20 => (vec![l(&[(9.0, 18.0), (9.0, 5.0), (19.0, 3.0), (19.0, 16.0)]), arc((6.6, 18.0), 2.4, 0.0, 2.0 * PI), arc((16.6, 16.0), 2.4, 0.0, 2.0 * PI)], vec![]),
        // dance: a twirling figure
        21 => (vec![arc((14.0, 4.5), 2.4, 0.0, 2.0 * PI), l(&[(13.6, 7.2), (12.0, 14.0)]), l(&[(19.5, 4.0), (13.2, 9.0), (8.0, 7.0)]),
            l(&[(12.0, 14.0), (16.5, 21.0)]), l(&[(12.0, 14.0), (6.5, 17.5)]), arc((12.0, 12.0), 9.0, deg(160.0), deg(205.0)), arc((12.0, 12.0), 6.8, deg(165.0), deg(200.0))], vec![(20.5, 12.5)]),
        // just rest: a crescent moon and a star
        22 => {
            let mut m = arc((12.0, 12.0), 8.0, deg(70.0), deg(290.0));
            m.extend(arc((17.0, 12.0), 7.85, deg(253.3), deg(106.7)).into_iter().skip(1));
            (vec![m], vec![(18.0, 6.0)])
        }
        // kitchen: a cooking pot, lid on, steam curling out
        23 => {
            let steam = |x: f32| (0..=8).map(|j| (x + (j as f32 * 0.8).sin() * 0.8, 7.2 - j as f32 * 0.55)).collect::<Vec<P>>();
            (vec![curves((4.0, 12.0), &[[(4.0, 12.0), (4.5, 21.0), (8.0, 21.0)]]).into_iter().chain([(16.0, 21.0)])
                    .chain(curves((16.0, 21.0), &[[(19.5, 21.0), (20.0, 12.0), (20.0, 12.0)]]).into_iter().skip(1)).collect(),
                l(&[(3.0, 12.0), (21.0, 12.0)]), curves((5.0, 11.0), &[[(6.0, 8.0), (18.0, 8.0), (19.0, 11.0)]]), arc((12.0, 7.3), 1.1, 0.0, 2.0 * PI),
                l(&[(4.3, 14.0), (1.8, 14.0), (1.8, 16.0), (4.6, 16.0)]), l(&[(19.7, 14.0), (22.2, 14.0), (22.2, 16.0), (19.4, 16.0)]), steam(7.5), steam(16.5)], vec![])
        }
        // meditate: sitting cross-legged, hands on knees, a soft arc of light overhead
        24 => (vec![arc((12.0, 5.2), 2.4, 0.0, 2.0 * PI), l(&[(12.0, 7.8), (12.0, 15.0)]), l(&[(12.0, 9.8), (8.0, 12.2), (6.2, 15.8)]),
            l(&[(12.0, 9.8), (16.0, 12.2), (17.8, 15.8)]),
            curves((3.5, 18.0), &[[(6.5, 14.5), (10.5, 15.5), (12.0, 17.5)], [(13.5, 15.5), (17.5, 14.5), (20.5, 18.0)], [(16.0, 21.5), (8.0, 21.5), (3.5, 18.0)]])],
            vec![(19.0, 4.5)]),
        // read: a book with a star on its cover and a ribbon bookmark
        25 => (vec![l(&[(6.0, 3.0), (18.0, 3.0), (18.0, 20.0), (6.0, 20.0), (6.0, 3.0)]), l(&[(8.5, 3.0), (8.5, 20.0)]), l(&[(15.0, 20.0), (15.0, 23.0), (16.2, 22.0), (17.4, 23.0), (17.4, 20.0)])],
            vec![(13.3, 10.5)]),
        // bedtime: a bed, pillow and blanket, a little z
        26 => (vec![l(&[(3.0, 8.0), (3.0, 21.0)]), l(&[(3.0, 16.5), (21.0, 16.5), (21.0, 21.0)]), ell((6.8, 14.2), 2.4, 1.5, 0.0),
            curves((10.0, 16.5), &[[(10.0, 12.5), (13.0, 12.0), (21.0, 12.8)]]).into_iter().chain([(21.0, 16.5)]).collect(), l(&[(15.0, 3.0), (19.0, 3.0), (15.0, 7.0), (19.0, 7.0)])], vec![]),
        // call someone: a handset and its ring
        27 => (vec![[(8.0, 9.5), (10.0, 6.8), (6.5, 3.3)].to_vec().into_iter()
                .chain(curves((6.5, 3.3), &[[(3.0, 5.5), (2.5, 10.0), (6.5, 14.5)], [(10.0, 18.5), (15.0, 22.0), (18.5, 20.5)]]).into_iter().skip(1))
                .chain([(21.0, 18.0), (17.4, 14.2), (14.5, 16.0)])
                .chain(curves((14.5, 16.0), &[[(11.5, 14.5), (9.5, 12.5), (8.0, 9.5)]]).into_iter().skip(1)).collect(),
            arc((13.0, 11.0), 4.8, deg(-80.0), deg(-10.0)), arc((13.0, 11.0), 8.0, deg(-75.0), deg(-15.0))], vec![]),
        // gratitude: a five-point star
        28 => {
            let mut st: Vec<P> = (0..10).map(|j| {
                let (a, r) = (deg(-90.0 + j as f32 * 36.0), if j % 2 == 0 { 9.5 } else { 4.2 });
                (12.0 + r * a.cos(), 13.0 + r * a.sin())
            }).collect();
            st.push(st[0]);
            (vec![st], vec![])
        }
        // skincare: a pump bottle
        29 => {
            let mut b = arc((9.5, 13.0), 2.5, PI, 1.5 * PI);
            b.extend(arc((14.5, 13.0), 2.5, 1.5 * PI, 2.0 * PI));
            b.extend(arc((14.5, 18.5), 2.5, 0.0, 0.5 * PI));
            b.extend(arc((9.5, 18.5), 2.5, 0.5 * PI, PI));
            b.push(b[0]);
            (vec![b, l(&[(10.0, 10.5), (10.0, 8.0), (14.0, 8.0), (14.0, 10.5)]), l(&[(12.0, 8.0), (12.0, 5.0), (17.0, 5.0)]), l(&[(9.0, 5.0), (12.0, 5.0)])], vec![(19.5, 10.0)])
        }
        // laundry: a washing machine
        30 => {
            let mut b = arc((7.5, 6.5), 3.0, PI, 1.5 * PI);
            b.extend(arc((16.5, 6.5), 3.0, 1.5 * PI, 2.0 * PI));
            b.extend(arc((16.5, 18.0), 3.0, 0.0, 0.5 * PI));
            b.extend(arc((7.5, 18.0), 3.0, 0.5 * PI, PI));
            b.push(b[0]);
            (vec![b, arc((12.0, 13.5), 4.8, 0.0, 2.0 * PI), arc((12.0, 13.5), 2.6, deg(200.0), deg(340.0)), arc((7.5, 6.2), 0.6, 0.0, 2.0 * PI), arc((10.0, 6.2), 0.6, 0.0, 2.0 * PI)], vec![])
        }
        // dishes: a plate and soap bubbles
        31 => (vec![arc((10.5, 13.5), 7.5, 0.0, 2.0 * PI), arc((10.5, 13.5), 4.5, 0.0, 2.0 * PI), arc((19.0, 6.0), 1.6, 0.0, 2.0 * PI), arc((20.5, 10.5), 1.1, 0.0, 2.0 * PI),
            arc((15.5, 3.5), 1.0, 0.0, 2.0 * PI)], vec![]),
        // make art: a palette with paint dabs
        32 => (vec![curves((12.0, 4.0), &[[(18.0, 4.0), (21.0, 8.0), (21.0, 12.0)], [(21.0, 16.0), (17.0, 15.0), (15.5, 16.5)], [(14.0, 18.0), (15.5, 21.0), (11.0, 21.0)],
                [(6.0, 21.0), (3.0, 17.0), (3.0, 12.0)], [(3.0, 7.0), (7.0, 4.0), (12.0, 4.0)]]),
            arc((8.0, 9.5), 1.3, 0.0, 2.0 * PI), arc((12.5, 8.0), 1.3, 0.0, 2.0 * PI), arc((16.8, 9.5), 1.3, 0.0, 2.0 * PI), arc((7.2, 14.5), 1.3, 0.0, 2.0 * PI)], vec![]),
        // fresh air: an open arched window, a breeze coming in
        33 => {
            let mut w = vec![(4.0, 21.0)];
            w.extend(arc((12.0, 10.0), 8.0, PI, 2.0 * PI));
            w.extend([(20.0, 21.0), (4.0, 21.0)]);
            (vec![w, l(&[(12.0, 2.0), (12.0, 21.0)]), l(&[(4.0, 13.0), (20.0, 13.0)]), curves((6.0, 17.5), &[[(8.0, 15.5), (10.0, 19.5), (12.0, 17.5)], [(14.0, 15.5), (16.0, 19.5), (18.0, 17.5)]])],
                vec![(16.0, 7.5)])
        }
        // candle: a lit candle on its dish
        34 => (vec![l(&[(8.5, 20.5), (8.5, 11.0), (15.5, 11.0), (15.5, 20.5)]), l(&[(5.0, 20.5), (19.0, 20.5)]), l(&[(12.0, 11.0), (12.0, 9.2)]),
            curves((12.0, 2.5), &[[(15.0, 5.5), (14.8, 8.8), (12.0, 8.8)], [(9.2, 8.8), (9.0, 5.5), (12.0, 2.5)]]), l(&[(15.5, 11.0), (15.5, 13.5)])], vec![]),
        // pray: hands pressed together
        35 => {
            let hand = |sx: f32| curves((12.0, 3.5), &[[(12.0 + 2.6 * sx, 4.5), (12.0 + 4.0 * sx, 9.0), (12.0 + 4.0 * sx, 13.0)]]).into_iter()
                .chain([(12.0 + 7.0 * sx, 17.0), (12.0 + 4.5 * sx, 20.0), (12.0, 16.0)]).collect::<Vec<P>>();
            (vec![hand(1.0), hand(-1.0), l(&[(12.0, 3.5), (12.0, 16.0)])], vec![(19.0, 4.5)])
        }
        // yoga: warrior pose, arms wide, front knee bent
        36 => (vec![arc((12.0, 4.8), 2.4, 0.0, 2.0 * PI), l(&[(12.0, 7.4), (12.0, 13.5)]), l(&[(2.5, 9.5), (21.5, 9.5)]),
            l(&[(12.0, 13.5), (17.0, 15.5), (17.5, 21.5)]), l(&[(12.0, 13.5), (5.0, 21.5)]), l(&[(3.0, 21.5), (21.0, 21.5)])], vec![]),
        // learn: a pencil
        37 => {
            let (n, h) = (vec2(1.0, 1.0).normalize() * 2.3, |v: Vec2| (v.x, v.y));
            let (tip, a, e, b) = (vec2(4.5, 19.5), vec2(8.0, 16.0), vec2(15.5, 8.5), vec2(18.0, 6.0));
            (vec![vec![h(tip), h(a + n), h(b + n), h(b - n), h(a - n), h(tip)], l(&[h(a + n), h(a - n)]), l(&[h(e + n), h(e - n)])], vec![(19.5, 17.0)])
        }
        // veggies: a carrot and its leaves
        38 => (vec![curves((4.5, 20.5), &[[(8.0, 16.0), (11.0, 12.0), (13.0, 9.0)], [(14.5, 7.5), (17.0, 9.0), (15.5, 11.0)], [(12.0, 14.5), (8.0, 18.0), (4.5, 20.5)]]),
            l(&[(9.0, 15.0), (10.5, 16.0)]), l(&[(11.5, 11.8), (13.0, 12.8)]), l(&[(15.5, 8.0), (16.0, 2.5)]), l(&[(15.5, 8.0), (19.5, 4.0)]), l(&[(15.5, 8.0), (21.0, 7.5)])], vec![]),
        // phone down: a phone asleep, a moon on its screen
        39 => {
            let mut b = arc((9.5, 5.5), 2.5, PI, 1.5 * PI);
            b.extend(arc((14.5, 5.5), 2.5, 1.5 * PI, 2.0 * PI));
            b.extend(arc((14.5, 18.5), 2.5, 0.0, 0.5 * PI));
            b.extend(arc((9.5, 18.5), 2.5, 0.5 * PI, PI));
            b.push(b[0]);
            let mut m = arc((12.0, 12.0), 3.6, deg(60.0), deg(300.0));
            m.extend(arc((14.2, 12.0), 3.1, deg(237.0), deg(123.0)).into_iter().skip(1));
            (vec![b, m, l(&[(10.5, 19.0), (13.5, 19.0)])], vec![(20.0, 4.0)])
        }
        // bath: a tub, a tap and bubbles
        40 => (vec![l(&[(3.0, 12.0), (21.0, 12.0)]), curves((4.0, 12.0), &[[(4.0, 18.0), (6.0, 19.0), (9.0, 19.0)]]).into_iter().chain([(15.0, 19.0)])
                .chain(curves((15.0, 19.0), &[[(18.0, 19.0), (20.0, 18.0), (20.0, 12.0)]]).into_iter().skip(1)).collect(),
            l(&[(7.0, 19.0), (6.0, 21.5)]), l(&[(17.0, 19.0), (18.0, 21.5)]), l(&[(5.0, 12.0), (5.0, 5.5), (8.5, 5.5), (8.5, 7.0)]),
            arc((12.0, 9.0), 1.8, 0.0, 2.0 * PI), arc((15.8, 7.2), 1.3, 0.0, 2.0 * PI), arc((18.3, 9.8), 1.0, 0.0, 2.0 * PI)], vec![]),
        // yarn: a ball of yarn, its strand trailing off
        41 => (vec![arc((11.0, 11.5), 7.5, 0.0, 2.0 * PI), curves((5.0, 7.0), &[[(9.0, 8.5), (13.0, 13.5), (13.5, 18.8)]]), curves((8.0, 4.5), &[[(12.0, 6.0), (16.5, 10.5), (17.5, 15.0)]]),
            curves((4.0, 12.5), &[[(7.0, 13.0), (9.0, 15.5), (9.0, 18.5)]]), curves((16.5, 16.5), &[[(19.5, 18.0), (22.0, 20.0), (19.0, 22.0)]])], vec![]),
        // laugh: happy closed eyes and a big open smile
        42 => (vec![arc((12.0, 12.5), 8.5, 0.0, 2.0 * PI), l(&[(7.5, 11.0), (9.0, 9.3), (10.5, 11.0)]), l(&[(13.5, 11.0), (15.0, 9.3), (16.5, 11.0)]),
            l(&[(8.0, 14.0), (16.0, 14.0)]), curves((16.0, 14.0), &[[(16.0, 18.5), (8.0, 18.5), (8.0, 14.0)]])], vec![]),
        // write a letter: an envelope with a heart seal
        _ => (vec![l(&[(3.0, 6.0), (21.0, 6.0), (21.0, 19.0), (3.0, 19.0), (3.0, 6.0)]), l(&[(3.0, 6.0), (12.0, 13.0), (21.0, 6.0)]), heart((12.0, 14.2), 0.45)], vec![]),
    }
}

/// (label, mana gem) for each of the 24, in the order of `shapes`.
const SET: [(&str, usize); 44] = [
    ("water", 4), ("stretch", 2), ("breathe", 1), ("walk", 3), ("vitamins", 0), ("eat something", 1), ("tea", 1), ("shower", 4),
    ("teeth", 4), ("rest eyes", 5), ("sunshine", 2), ("go outside", 3), ("text a friend", 0), ("hug someone", 0), ("say hi", 2), ("pet a pet", 1),
    ("kind words", 0), ("tidy up", 5), ("plants", 3), ("journal", 5), ("music", 5), ("dance", 2), ("just rest", 5), ("kitchen", 1),
    ("meditate", 5), ("read", 4), ("bedtime", 5), ("call someone", 0), ("gratitude", 2), ("skincare", 0), ("laundry", 4), ("dishes", 4),
    ("make art", 1), ("fresh air", 3),
    ("candle", 1), ("pray", 2), ("yoga", 3), ("learn", 4), ("veggies", 1), ("phone down", 5), ("bath", 4), ("yarn", 0), ("laugh", 2), ("letter", 0),
];

/// One icon `s` px across about `c` in mana `gem`; `lit` false draws it idle (silver, no halo).
pub fn draw(i: usize, c: Vec2, s: f32, gem: usize, lit: bool) {
    let k = s / 24.0;
    let at = |p: P| c + (vec2(p.0, p.1) - 12.0) * k;
    let (paths, stars) = shapes(i);
    let (col, core) = if lit { (GEMS[gem], fade(WHITE, 0.95)) } else { (fade(SILVER, 0.75), fade(SILVER, 0.75)) };
    for p in paths {
        let pts: Vec<Vec2> = p.into_iter().map(at).collect();
        light_path(&pts, 1.5 * k, col, core);
    }
    for s in stars {
        sparkle(at(s), 4.2 * k, 0.0, if lit { LIGHT[gem] } else { fade(SILVER, 0.75) });
    }
}

/// The sheet: all 24 lit on their lockets with names, then the four defaults idle and lit at garland size.
pub fn sheet(jw: &Jewels, u: f32, first: usize) {
    let m = 540.0 / 390.0 * u;
    let w = screen_width();
    text(Style::Gallery.px(22.0 * m).tint(GALLERY_INK).drop(Drop::None), match first { 0 => "body charm icons · round 1", 24 => "body charm icons · ten more", _ => "body charm icons · and ten more" }, vec2(w / 2.0, 52.0 * m), 0.5);
    for (i, &(name, gem)) in SET.iter().enumerate().skip(first).take(24) {
        let (row, col) = ((i - first) / 4, (i - first) % 4);
        let c = vec2(w / 2.0 + (col as f32 - 1.5) * 88.0 * m, 120.0 * m + row as f32 * 96.0 * m);
        let r = 30.0 * m;
        crate::screens::locket(jw, c, r, m, 1.0, Some(LIGHT[gem]), false);
        draw(i, c, r * 1.4, gem, true);
        text(Style::Label.px(12.5 * m).tint(SILVER), name, vec2(c.x, c.y + r + 17.0 * m), 0.5);
    }
    // the garland size: water, stretch, breathe, walk, idle then lit
    for (j, i) in [0usize, 1, 2, 3].into_iter().enumerate() {
        for (lit, y) in [(false, 718.0), (true, 784.0)] {
            let c = vec2(w / 2.0 + (j as f32 - 1.5) * 64.0 * m, y * m);
            let r = 22.0 * m;
            crate::screens::locket(jw, c, r, m, if lit { 1.0 } else { 0.7 }, lit.then_some(LIGHT[SET[i].1]), false);
            draw(i, c, r * 1.15, SET[i].1, lit);
        }
    }
}
