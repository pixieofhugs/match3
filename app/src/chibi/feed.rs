//! The Feed portrait has a different face angle in each drawing. Landmarks in original
//! sprite pixels keep the bite, lash lines and cheeks registered at any phone size.
use super::*;
use crate::ui::local::Local;

/// One mesh kept across frames; a meal is ~182 vertices and 516 indices.
static MESH: Local<Mesh> = Local::new(Mesh {
    vertices: Vec::new(),
    indices: Vec::new(),
    texture: None,
});

struct Face {
    // Left and right eye centres, half sizes, and the rise across each eye.
    eyes: [(Vec2, Vec2, f32); 2],
    mouth: Vec2,
}

fn face(art: Art) -> Face {
    match art {
        Art::Girl => Face {
            eyes: [
                (vec2(105., 217.), vec2(23., 24.), -2.),
                (vec2(188., 204.), vec2(24., 23.), 3.),
            ],
            mouth: vec2(145., 244.),
        },
        Art::Neutral => Face {
            eyes: [
                (vec2(117., 190.), vec2(21., 26.), -3.),
                (vec2(195., 178.), vec2(27., 28.), 3.),
            ],
            mouth: vec2(156., 218.),
        },
        Art::Boy => Face {
            eyes: [
                (vec2(127., 160.), vec2(23., 24.), -3.),
                (vec2(204., 140.), vec2(25., 25.), 3.),
            ],
            mouth: vec2(174., 182.),
        },
    }
}

/// Cover the open eye from both lids, using a skin sample from beside the nose.
/// The upper lid takes most of the travel; the lower lid lifts into a smile.
fn eyelid(mesh: &mut Mesh, at: Rect, size: Vec2, eye: (Vec2, Vec2, f32), skin: Vec2, close: f32) {
    let (center, half, tilt) = eye;
    let uv = skin / size;
    let scale = at.w / size.x;
    for upper in [true, false] {
        let start = mesh.vertices.len() as u16;
        for col in 0..=20 {
            let x = col as f32 / 10. - 1.;
            let oval = (1. - x * x).max(0.).sqrt();
            let rim = if upper { -oval } else { oval };
            let lash = oval * (0.23 - 0.32 * oval);
            for y in [rim, rim + (lash - rim) * close] {
                let p = at.point() + (center + vec2(x * half.x, y * half.y + tilt * x)) * scale;
                mesh.vertices
                    .push(Vertex::new(p.x, p.y, 0., uv.x, uv.y, WHITE));
            }
            if col > 0 {
                let a = start + (col - 1) * 2;
                mesh.indices
                    .extend_from_slice(&[a, a + 1, a + 3, a, a + 3, a + 2]);
            }
        }
    }
}

/// The same mouth point drives the flying food, the bite and the light leaving for the heart.
pub(crate) fn draw(art: Art, frame: Rect, close: f32, chew: f32) -> Vec2 {
    let tx = tex(Act::Feed, art);
    let at = super::draw(art, Act::Feed, frame);
    let face = face(art);
    let scale = at.w / tx.width();
    let mouth = at.point() + face.mouth * scale;
    if close == 0. && chew == 0. {
        return mouth;
    }
    let mut mesh = MESH.borrow_mut();
    mesh.vertices.clear();
    mesh.indices.clear();
    mesh.texture = Some(tx.clone());
    for eye in face.eyes {
        eyelid(
            &mut mesh,
            at,
            tx.size(),
            eye,
            face.mouth - vec2(6., 11.),
            close,
        );
    }
    // A small off-centre chew. The edge of the cheek stays attached to the drawing.
    let center = mesh.vertices.len() as u16;
    let lip = mouth + vec2(6., -5.) * (chew * scale);
    mesh.vertices.push(Vertex::new(
        lip.x,
        lip.y,
        0.,
        face.mouth.x / tx.width(),
        face.mouth.y / tx.height(),
        WHITE,
    ));
    for i in 0..=12 {
        let v =
            face.mouth + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.) * vec2(20., 14.);
        let p = at.point() + v * scale;
        mesh.vertices.push(Vertex::new(
            p.x,
            p.y,
            0.,
            v.x / tx.width(),
            v.y / tx.height(),
            WHITE,
        ));
        if i > 0 {
            mesh.indices
                .extend_from_slice(&[center, center + i, center + i + 1]);
        }
    }
    crate::stage::draw_mesh(&mesh);
    drop(mesh);
    // Ink the creases as the lids meet.
    let ink = crate::ui::theme::INK.with_alpha(close * close);
    for (c, half, tilt) in face.eyes {
        let lash = |x: f32| {
            let y = (-0.20 + 0.44 * x * x) * half.y + tilt * x;
            at.point() + (c + vec2(x * half.x, y)) * scale
        };
        for i in 0..8 {
            let x = -0.86 + i as f32 * 0.215;
            let (a, b) = (lash(x), lash(x + 0.215));
            crate::ui::light::line(a, b, (2.2 + 2.5 * (1. - x.abs())) * scale, ink);
        }
    }
    mouth
}
