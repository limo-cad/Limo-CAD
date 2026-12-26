//! Annie's model sheet in millimetres. X points to the horn, Y is up,
//! Z faces the learner. The profiles, bevels and paint are authored together.
//! Only the renderer worker builds meshes, once on first appearance.
use super::*;
use bevy::mesh::Indices;
use std::f32::consts::TAU;

type Paint = [f32; 4];
const CAST: Paint = [0.145, 0.137, 0.16, 0.49];
const EDGE: Paint = [0.30, 0.29, 0.31, 0.87];
const DARK: Paint = [0.058, 0.049, 0.055, 0.32];
const BOOT: Paint = [0.085, 0.078, 0.09, 0.39];
const PAD: Paint = [0.89, 0.167, 0.027, 0.17];
const INK: Paint = [0.016, 0.009, 0.008, 0.0];
const CREAM: Paint = [1.0, 0.82, 0.58, 0.0];
const WHITE: Paint = [1.45, 1.38, 1.21, 0.0];
const IRIS: Paint = [0.056, 0.021, 0.008, 0.0];

fn shade(c: Paint, a: f32) -> Paint {
    c.map(|v| v * a)
}

#[derive(Default)]
struct Surface {
    xyz: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    paint: Vec<Paint>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Surface {
    // Analytic surface samples with centred differences. The seam is duplicated
    // to preserve a full normal on either side of a rolled edge.
    fn patch(
        &mut self,
        cols: u32,
        rows: u32,
        colour: impl Fn(Vec3) -> Paint,
        f: impl Fn(f32, f32) -> Vec3,
    ) {
        let base = self.xyz.len() as u32;
        let stride = cols + 1;
        for j in 0..=rows {
            for i in 0..=cols {
                let u = i as f32 / cols as f32;
                let v = j as f32 / rows as f32;
                let p = f(u, v);
                let dx = 0.25 / cols as f32;
                let dy = 0.25 / rows as f32;
                let du = f(u + dx, v) - f(u - dx, v);
                let dv = f(u, v + dy) - f(u, v - dy);
                let n = du.cross(dv).try_normalize().unwrap_or(Vec3::Y);
                self.xyz.push(p.to_array());
                self.normals.push(n.to_array());
                self.paint.push(colour(p));
                self.uv.push([p.x + 0.48 * p.z, p.y - 0.66 * p.z]);
                if j < rows && i < cols {
                    let k = base + j * stride + i;
                    self.indices
                        .extend([k, k + 1, k + stride, k + 1, k + 1 + stride, k + stride]);
                }
            }
        }
    }

    fn egg(&mut self, p: Vec3, r: Vec3, paint: Paint) {
        self.patch(
            24,
            14,
            |_| paint,
            |u, v| {
                let (a, b) = (TAU * u).sin_cos();
                let (h, s) = ((v - 0.5) * (PI - 0.001)).sin_cos();
                p + r * Vec3::new(a * s, h, b * s)
            },
        );
    }

    // Rows give height, half width, half depth and horizontal offset. A dense
    // row at either end curls the highlight around a tiny rolled edge.
    fn loft(
        &mut self,
        origin: Vec3,
        power: f32,
        rows: &[[f32; 4]],
        colour: impl Fn(Vec3) -> Paint,
    ) {
        self.patch(64, (rows.len() - 1) as u32, colour, |u, v| {
            let t = (v * (rows.len() - 1) as f32).clamp(0., (rows.len() - 1) as f32);
            let i = (t as usize).min(rows.len() - 2);
            let [y, w, d, x] = Vec4::from_array(rows[i])
                .lerp(Vec4::from_array(rows[i + 1]), t - i as f32)
                .to_array();
            let (s, c) = ring(u, power);
            origin + Vec3::new(x + s * w, y, c * d)
        });
    }

    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, paint: Paint) {
        let axis = (b - a).normalize();
        let x = axis.any_orthonormal_vector();
        let z = x.cross(axis);
        let profile = [
            (0.0, 0.01),
            (0., 0.78),
            (0.04, 0.94),
            (0.12, 1.),
            (0.88, 1.),
            (0.96, 0.94),
            (1., 0.78),
            (1., 0.01),
        ];
        self.patch(
            24,
            7,
            |_| paint,
            |u, v| {
                let t = (7. * v).clamp(0., 7.);
                let i = (t as usize).min(6);
                let (y, w) = Vec2::from(profile[i])
                    .lerp(Vec2::from(profile[i + 1]), t - i as f32)
                    .into();
                let (s, c) = (TAU * u).sin_cos();
                a.lerp(b, y) + (x * s + z * c) * r * w
            },
        );
    }

    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.xyz)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.paint)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

fn ring(u: f32, power: f32) -> (f32, f32) {
    let (s, c) = (TAU * u).sin_cos();
    let k = (s.abs().powf(power) + c.abs().powf(power)).powf(-1. / power);
    (s * k, c * k)
}

fn casting(m: &mut Surface) {
    // The continuous cheek rolls into a waist, flares over the feet and carries
    // the square heel further out to the left than the root of the horn.
    // Height, left and right extents, half depth. Loft the horn into the
    // cheek in one skin so reflections can run across the entire crown.
    let profile = [
        [11., 0.1, 0.1, 0.1],
        [11., 39., 39., 19.],
        [11.4, 42., 42., 21.],
        [12., 43., 43., 22.],
        [12.9, 43.2, 43.2, 22.3],
        [13.8, 43., 43., 22.1],
        [14., 42.9, 42.9, 22.],
        [18.4, 39.8, 39.8, 20.9],
        [18.6, 39.7, 39.7, 20.8],
        [20., 38.5, 38.5, 20.5],
        [24., 35.1, 35.1, 19.],
        [29., 31., 31., 17.8],
        [34., 28., 28., 17.2],
        [39., 26., 26., 17.],
        [44., 25.5, 25.5, 17.3],
        [49., 26.1, 26.1, 18.],
        [54., 27.8, 27.8, 18.9],
        [59., 30.3, 30.9, 19.8],
        [64., 33., 34.9, 20.5],
        [69., 35.7, 41., 21.],
        [73., 38.2, 50., 21.3],
        [76., 42.6, 59., 21.6],
        [78., 47., 64., 21.8],
        [79., 49., 66.3, 22.],
        [80., 50., 68.5, 22.1],
        [82., 50.3, 72., 22.2],
        [86., 50.3, 76.8, 22.2],
        [90., 50.3, 80., 22.2],
        [92., 50.1, 81., 22.],
        [93.2, 49.3, 81.25, 21.6],
        [94., 48.3, 80.7, 21.],
        [94.4, 47.3, 79., 20.],
        [94.5, 45.9, 76., 19.],
        [94.5, 0.1, 0.1, 0.1],
    ];
    let rows = (profile.len() - 1) as u32;
    m.patch(
        104,
        rows,
        |p| {
            if (14.0..=18.5).contains(&p.y) {
                return PAD;
            }
            if p.y >= 93.1 || (12.0..=12.95).contains(&p.y) {
                return EDGE;
            }
            let occlusion = (0.72 + 0.28 * ((p.y - 43.) / 24.).abs().min(1.))
                * (1.
                    - 0.37
                        * (1. - ((p.x.abs() - 21.) / 11.).abs().min(1.))
                        * (1. - ((p.y - 43.) / 16.).abs().min(1.)));
            let under_eyes = 1.
                - 0.33
                    * (1. - ((p.x.abs() - 13.) / 14.).abs().min(1.))
                    * (1. - ((p.y - 59.) / 9.).abs().min(1.));
            shade(CAST, occlusion * under_eyes)
        },
        |u, v| {
            let t = (v * rows as f32).clamp(0., rows as f32);
            let i = (t as usize).min(rows as usize - 1);
            let [y, left, right, d] = Vec4::from_array(profile[i])
                .lerp(Vec4::from_array(profile[i + 1]), t - i as f32)
                .to_array();
            let horn = u.rem_euclid(1.) < 0.5;
            let power = if horn {
                5.6 - 3.13 * ease((y - 58.) / 24.)
            } else {
                5.6
            };
            let (s, c) = ring(u, power);
            Vec3::new(s * if horn { right } else { left }, y, d * c)
        },
    );
    for side in [-1., 1.] {
        let socket = Vec3::new(13.1 * side, 66.9, 19.6);
        m.egg(socket, Vec3::new(12.3, 12., 4.2), DARK);
        m.egg(socket + Vec3::Z * 1.1, Vec3::new(11.35, 10.85, 4.6), CREAM);
    }
}

fn brow(m: &mut Surface, side: f32) {
    m.patch(
        20,
        26,
        |_| DARK,
        |u, v| {
            let x = 2. * v - 1.;
            let (s, c) = ring(u, 3.4);
            let taper = (1. - x.powi(8)).max(0.001).sqrt();
            Vec3::new(
                x * 12.9,
                2.55 - 4.0 * x * x - side * 1.65 * x - s * 2.62 * taper,
                1.65 * c * taper - x * x * 1.1,
            )
        },
    );
}

fn lid(m: &mut Surface) {
    // Shell over the enamel. Its pivot is at the eye centre, so a blink
    // occludes the pupil and highlight instead of merely squashing them.
    m.patch(
        32,
        12,
        |_| BOOT,
        |u, v| {
            let (s, c) = ((u - 0.5) * 3.05).sin_cos();
            let (h, z) = (v * 1.98).sin_cos();
            Vec3::new(12.08 * s, 12.08 * c * h, c * z * 12.05)
        },
    );
    m.patch(
        12,
        32,
        |_| INK,
        |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            let (x, z) = ((v - 0.5) * 3.09).sin_cos();
            Vec3::new(12.31 * x, -s * 0.89, z * 12.1 + c * 0.75)
        },
    );
}

fn mouth(m: &mut Surface) {
    // Taper both ends into the cheek. Open about the upper seam for speech.
    m.patch(
        30,
        8,
        |_| INK,
        |u, v| {
            let x = 2. * u - 1.;
            let lip = 1. - x * x;
            Vec3::new(
                12.1 * x,
                -lip * (3.25 + (1. - v) * 4.35),
                0.72 + v * 0.44 - 0.34 * x * x,
            )
        },
    );
    m.patch(
        22,
        6,
        |_| [0.35, 0.056, 0.032, 0.],
        |u, v| {
            let x = 2. * u - 1.;
            Vec3::new(
                6.1 * x,
                -7.25 + 1.8 * x * x + 1.66 * v * (1. - x * x),
                1.09 - 0.12 * x * x,
            )
        },
    );
}

fn boot(m: &mut Surface) {
    m.loft(
        Vec3::ZERO,
        3.8,
        &[
            [0., 0.05, 0.05, 0.],
            [0., 11.5, 14., 0.],
            [0.6, 12.8, 15.4, 0.],
            [1.6, 13., 15.6, 0.],
            [5., 12.5, 15.2, 0.],
            [8.2, 11., 13., 0.],
            [9.5, 8.5, 10., 0.],
            [10., 0.05, 0.05, 0.],
        ],
        |p| if p.y < 1. { DARK } else { BOOT },
    );
    m.loft(
        Vec3::new(0., 0., 12.9),
        4.,
        &[
            [0.8, 8., 2., 0.],
            [1.2, 9., 3., 0.],
            [2., 9., 3.5, 0.],
            [5.1, 8.6, 3., 0.],
            [5.8, 7.6, 2.1, 0.],
            [5.8, 0.01, 0.01, 0.],
        ],
        |_| PAD,
    );
}

fn arm(m: &mut Surface, side: f32) {
    let x = Vec3::X * side;
    m.rod(-x * 5., x * 3., 7.9, DARK);
    m.rod(x * 2., x * 5., 6.6, EDGE);
    m.rod(x * 3., x * 16., 5.1, CAST);
    m.rod(x * 16. - Vec3::Z * 5.5, x * 16. + Vec3::Z * 5.5, 6., BOOT);
    m.rod(x * 16. + Vec3::Z * 5.2, x * 16. + Vec3::Z * 6.1, 3.15, EDGE);
    m.rod(x * 16. + Vec3::Z * 6., x * 16. + Vec3::Z * 6.3, 1.45, DARK);
}
fn mitt(m: &mut Surface, side: f32) {
    m.loft(
        Vec3::ZERO,
        3.1,
        &[
            [-8., 0.2, 0.2, 0.],
            [-7.6, 5.2, 4., 0.],
            [-6., 7., 6., 0.],
            [-3., 8., 6.4, 0.],
            [3., 8.4, 6., 0.],
            [6., 7., 5., 0.],
            [7., 5., 4., 0.],
            [7., 0.1, 0.1, 0.],
        ],
        |_| BOOT,
    );
    m.loft(
        Vec3::Z * 4.6,
        3.2,
        &[
            [-6.3, 4., 1., 0.],
            [-5.4, 6.3, 2., 0.],
            [-3., 6.9, 2.6, 0.],
            [3.6, 7., 2.5, 0.],
            [5., 5.8, 2., 0.],
            [5.4, 1., 0.25, 0.],
        ],
        |_| PAD,
    );
    let base = Vec3::new(-side * 6.6, 2., 2.9);
    m.egg(base, Vec3::new(3.65, 5.9, 3.8), BOOT);
    m.egg(base + Vec3::Z * 1.85, Vec3::new(3., 4.9, 2.95), PAD);
}

pub(super) struct Part {
    pub joint: usize,
    pub parent: Option<usize>,
    pub pivot: Vec3,
    pub mesh: Mesh,
}

pub(super) fn model() -> Vec<Part> {
    let mut parts = Vec::with_capacity(COUNT);
    let mut add = |joint, parent, pivot, m: Surface| {
        parts.push(Part {
            joint,
            parent,
            pivot,
            mesh: m.finish(),
        })
    };
    let mut body = Surface::default();
    casting(&mut body);
    add(BODY, None, Vec3::ZERO, body);
    for i in 0..2 {
        let side = sign(i);
        let x = Vec3::X * side;
        let mut foot = Surface::default();
        boot(&mut foot);
        add(FEET + i, None, x * 23. + Vec3::Z * 4., foot);
        let mut shin = Surface::default();
        shin.rod(Vec3::Y * 5., Vec3::Y * 15., 7.6, DARK);
        add(SHINS + i, None, x * 23., shin);
        let mut upper = Surface::default();
        arm(&mut upper, side);
        add(
            ARMS + i,
            Some(BODY),
            Vec3::new(24.5 * side, 45., 6.5),
            upper,
        );
        let mut lower = Surface::default();
        lower.rod(-Vec3::Y * 2., -Vec3::Y * 16., 5.3, CAST);
        lower.rod(-Vec3::Y * 11., -Vec3::Y * 15.6, 7., BOOT);
        lower.rod(-Vec3::Y * 14., -Vec3::Y * 15., 7.1, EDGE);
        add(ELBOWS + i, Some(ARMS + i), x * 16., lower);
        let mut hand = Surface::default();
        mitt(&mut hand, side);
        add(HANDS + i, Some(ELBOWS + i), Vec3::new(0., -21., 1.5), hand);
        let eye = Vec3::new(13.1 * side, 66.9, 20.7);
        let mut iris = Surface::default();
        iris.egg(Vec3::ZERO, Vec3::new(5.55, 7.92, 1.58), IRIS);
        iris.egg(Vec3::new(0.32, 1., 0.52), Vec3::new(4.4, 6.35, 1.25), INK);
        iris.egg(
            Vec3::new(1.17, 2.25, 1.88),
            Vec3::new(1.48, 1.78, 0.38),
            WHITE,
        );
        add(PUPILS + i, Some(BODY), eye + Vec3::Z * 4., iris);
        let mut shell = Surface::default();
        lid(&mut shell);
        add(LIDS + i, Some(BODY), eye, shell);
        let mut arch = Surface::default();
        brow(&mut arch, side);
        add(BROWS + i, Some(BODY), eye + Vec3::new(0., 14.5, 3.15), arch);
    }
    // A hinged pointer nests along the edge of the shop mitt when folded.
    let mut index = Surface::default();
    index.rod(Vec3::ZERO, -Vec3::Y * 12.5, 3.48, BOOT);
    index.rod(Vec3::Z * 1.24, -Vec3::Y * 12.5 + Vec3::Z * 1.24, 3., PAD);
    index.egg(Vec3::new(0., -12.5, 0.8), Vec3::splat(3.25), PAD);
    add(FINGER, Some(HANDS + 1), Vec3::new(3., -3., 1.), index);
    let mut lips = Surface::default();
    mouth(&mut lips);
    add(MOUTH, Some(BODY), Vec3::new(0., 52.6, 18.87), lips);
    parts
}

// A soft footprint on the invisible workbench. No depth-writing floor or
// shadow maps in the CAD scene. Two lobes ground the load-bearing pads.
pub(super) fn shadow() -> Mesh {
    let mut m = Surface::default();
    m.patch(
        40,
        24,
        |p| {
            let falloff = (p.x / 51.).powi(2) + (p.z / 27.).powi(2);
            let pad = ((p.x.abs() - 23.) / 17.).powi(2) + ((p.z - 4.) / 17.).powi(2);
            [
                0.008,
                0.005,
                0.01,
                (0.28 * (1. - falloff).max(0.) + 0.49 * (1. - pad).max(0.)).min(0.7),
            ]
        },
        |u, v| Vec3::new(110. * (u - 0.5), -0.12, 62. * (0.5 - v)),
    );
    m.finish()
}
