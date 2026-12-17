//! Each ability's own sign, painted by `paint`: what it does, drawn as things (a sword, a goblet, a totem, a crown of
//! lightning ...) in their materials, so that two of a class are told apart by their outline and not by colour alone.

use super::paint::{Art, Bg, C, Mat, Op, P, Part, V};
use crate::data::abilities::{Ab, Glyph};
use Op::{Add, Blend, Sub};

// ---------------------------------------------------------------- placing things

/// Where a thing is drawn: its own (0, 0) at `o`, turned by `a` degrees (clockwise), scaled by `s`, mirrored if `m` < 0.
/// Things are drawn upright in their own measure (-1..1, up is -y).
#[derive(Clone, Copy)]
struct Xf {
    o: V,
    a: f32,
    s: f32,
    m: f32,
}

impl Xf {
    fn at(x: f32, y: f32, a: f32, s: f32) -> Xf {
        Xf { o: (x, y), a, s, m: 1.0 }
    }
    /// A thing placed within this one.
    fn then(&self, c: Xf) -> Xf {
        Xf { o: self.p(c.o.0, c.o.1), a: self.a + self.m * c.a, s: self.s * c.s, m: self.m * c.m }
    }
    fn p(&self, x: f32, y: f32) -> V {
        let x = x * self.m;
        let (sn, cs) = self.a.to_radians().sin_cos();
        (self.o.0 + (x * cs - y * sn) * self.s, self.o.1 + (x * sn + y * cs) * self.s)
    }
    fn l(&self, v: f32) -> f32 {
        v * self.s
    }
    fn c(&self, x: f32, y: f32, r: f32) -> P {
        P::Circle(self.p(x, y), self.l(r))
    }
    fn e(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32) -> P {
        P::Ellipse(self.p(x, y), (self.l(rx), self.l(ry)), self.m * rot + self.a)
    }
    fn s(&self, ax: f32, ay: f32, bx: f32, by: f32, ra: f32, rb: f32) -> P {
        P::Seg(self.p(ax, ay), self.p(bx, by), self.l(ra), self.l(rb))
    }
    fn b(&self, x: f32, y: f32, hw: f32, hh: f32, r: f32, rot: f32) -> P {
        P::Box(self.p(x, y), (self.l(hw), self.l(hh)), self.l(r), self.m * rot + self.a)
    }
    #[allow(clippy::too_many_arguments)]
    fn arc(&self, x: f32, y: f32, r: f32, w0: f32, w1: f32, a0: f32, a1: f32) -> P {
        let (a0, a1, w0, w1) = if self.m < 0.0 { (180.0 - a1, 180.0 - a0, w1, w0) } else { (a0, a1, w0, w1) };
        P::Arc(self.p(x, y), self.l(r), self.l(w0), self.l(w1), a0 + self.a, a1 + self.a)
    }
    fn poly(&self, pts: &[V]) -> P {
        P::Poly(pts.iter().map(|&(x, y)| self.p(x, y)).collect())
    }
    /// Strokes from point to point, each (x, y, radius there).
    fn chain(&self, pts: &[(f32, f32, f32)]) -> Vec<(Op, P)> {
        pts.windows(2).map(|w| (Add, self.s(w[0].0, w[0].1, w[1].0, w[1].1, w[0].2, w[1].2))).collect()
    }
}

const I: Xf = Xf { o: (0.0, 0.0), a: 0.0, s: 1.0, m: 1.0 };

fn star_pts(c: V, ro: f32, ri: f32, n: u32, rot: f32) -> Vec<V> {
    (0..n * 2)
        .map(|i| {
            let a = (-90.0 + rot + i as f32 * 180.0 / n as f32).to_radians();
            let r = if i % 2 == 0 { ro } else { ri };
            (c.0 + a.cos() * r, c.1 + a.sin() * r)
        })
        .collect()
}

/// An uneven star: the points' lengths from `radii` in turn.
fn burst_pts(c: V, radii: &[f32], ri: f32, rot: f32) -> Vec<V> {
    let n = radii.len();
    (0..n * 2)
        .map(|i| {
            let a = (-90.0 + rot + i as f32 * 180.0 / n as f32).to_radians();
            let r = if i % 2 == 0 { radii[i / 2] } else { ri };
            (c.0 + a.cos() * r, c.1 + a.sin() * r)
        })
        .collect()
}

trait IntoParts {
    fn into_parts(self) -> Vec<Part>;
}
impl IntoParts for Part {
    fn into_parts(self) -> Vec<Part> {
        vec![self]
    }
}
impl IntoParts for Vec<Part> {
    fn into_parts(self) -> Vec<Part> {
        self
    }
}
macro_rules! parts {
    ($($e:expr),* $(,)?) => {{
        let mut v: Vec<Part> = Vec::new();
        $( v.extend(IntoParts::into_parts($e)); )*
        v
    }};
}

fn pt(m: Mat, sh: Vec<(Op, P)>) -> Part {
    Part::new(m, sh)
}

// ---------------------------------------------------------------- materials

const STEEL: Mat = Mat::solid([0.97, 0.98, 1.0], [0.64, 0.68, 0.77], [0.2, 0.22, 0.3], 0.08, 0.8);
const STEEL_DK: Mat = Mat::solid([0.55, 0.58, 0.66], [0.3, 0.32, 0.4], [0.1, 0.11, 0.16], 0.05, 0.3);
const IRON: Mat = Mat::solid([0.6, 0.62, 0.7], [0.26, 0.27, 0.33], [0.06, 0.06, 0.09], 0.16, 1.0);
const GOLD: Mat = Mat::solid([1.0, 0.94, 0.64], [0.9, 0.62, 0.2], [0.36, 0.18, 0.04], 0.07, 0.9);
const BRONZE: Mat = Mat::solid([0.98, 0.78, 0.52], [0.68, 0.42, 0.2], [0.24, 0.11, 0.04], 0.08, 0.6);
const WOOD: Mat = Mat::solid([0.92, 0.68, 0.42], [0.56, 0.34, 0.17], [0.2, 0.1, 0.04], 0.06, 0.15);
const WOOD_DK: Mat = Mat::solid([0.56, 0.38, 0.24], [0.33, 0.2, 0.1], [0.12, 0.06, 0.03], 0.05, 0.1);
const BARK: Mat = Mat::solid([0.78, 0.6, 0.4], [0.46, 0.31, 0.17], [0.16, 0.09, 0.04], 0.1, 0.1);
const LEATHER: Mat = Mat::solid([0.66, 0.42, 0.27], [0.4, 0.22, 0.12], [0.14, 0.06, 0.03], 0.05, 0.2);
const BONE: Mat = Mat::solid([1.0, 0.98, 0.9], [0.86, 0.8, 0.64], [0.38, 0.31, 0.2], 0.1, 0.3);
const STONE: Mat = Mat::solid([0.88, 0.86, 0.82], [0.54, 0.52, 0.52], [0.18, 0.17, 0.2], 0.08, 0.2);
const STONE_DK: Mat = Mat::solid([0.5, 0.46, 0.46], [0.27, 0.24, 0.25], [0.08, 0.07, 0.08], 0.08, 0.15);
const EARTH: Mat = Mat::solid([0.62, 0.47, 0.32], [0.36, 0.25, 0.15], [0.12, 0.08, 0.05], 0.08, 0.05);
const LEAF: Mat = Mat::solid([0.84, 1.0, 0.52], [0.36, 0.74, 0.21], [0.06, 0.28, 0.06], 0.1, 0.25);
const LEAF_DK: Mat = Mat::solid([0.42, 0.62, 0.22], [0.19, 0.4, 0.1], [0.05, 0.15, 0.03], 0.03, 0.0);
const VINE: Mat = Mat::solid([0.72, 0.82, 0.42], [0.36, 0.47, 0.16], [0.1, 0.15, 0.04], 0.06, 0.2);
const THORN: Mat = Mat::solid([0.98, 0.88, 0.72], [0.66, 0.44, 0.27], [0.22, 0.1, 0.05], 0.04, 0.3);
const BLOOD: Mat = Mat::solid([1.0, 0.52, 0.46], [0.8, 0.07, 0.11], [0.28, 0.0, 0.03], 0.1, 0.9);
const RED: Mat = Mat::solid([0.96, 0.42, 0.33], [0.68, 0.13, 0.1], [0.25, 0.03, 0.03], 0.06, 0.2);
const BLUE: Mat = Mat::solid([0.52, 0.68, 1.0], [0.19, 0.31, 0.72], [0.05, 0.08, 0.25], 0.06, 0.25);
const FEATHER: Mat = Mat::solid([1.0, 0.98, 0.95], [0.86, 0.83, 0.79], [0.4, 0.36, 0.34], 0.04, 0.1);
const ICE: Mat = Mat::solid([1.0, 1.0, 1.0], [0.64, 0.89, 1.0], [0.13, 0.4, 0.74], 0.1, 1.0);
const WATER: Mat = Mat::solid([0.9, 1.0, 1.0], [0.27, 0.69, 0.96], [0.04, 0.22, 0.52], 0.12, 1.0);
const FUR: Mat = Mat::solid([0.86, 0.64, 0.42], [0.52, 0.33, 0.18], [0.18, 0.1, 0.05], 0.1, 0.1);
const FUR_DK: Mat = Mat::solid([0.5, 0.38, 0.3], [0.26, 0.18, 0.13], [0.08, 0.05, 0.04], 0.08, 0.1);
const FUR_GREY: Mat = Mat::solid([0.9, 0.9, 0.95], [0.56, 0.56, 0.64], [0.17, 0.17, 0.23], 0.1, 0.15);
const WOOL: Mat = Mat::solid([1.0, 1.0, 1.0], [0.94, 0.88, 0.97], [0.52, 0.42, 0.62], 0.12, 0.2);
const PARCH: Mat = Mat::solid([1.0, 0.97, 0.86], [0.88, 0.78, 0.56], [0.42, 0.32, 0.18], 0.05, 0.1);
const SNAKE: Mat = Mat::solid([0.82, 1.0, 0.46], [0.32, 0.64, 0.19], [0.06, 0.22, 0.06], 0.1, 0.6);
const STORM: Mat = Mat::solid([0.78, 0.82, 0.94], [0.38, 0.42, 0.55], [0.12, 0.13, 0.2], 0.16, 0.1);
const DARK: Mat = Mat::solid([0.42, 0.28, 0.56], [0.16, 0.09, 0.25], [0.03, 0.02, 0.07], 0.1, 0.6);
const CRYSTAL: Mat = Mat::solid([1.0, 0.92, 1.0], [0.7, 0.46, 1.0], [0.25, 0.1, 0.55], 0.12, 1.0);
const SICK: Mat = Mat::solid([0.86, 1.0, 0.6], [0.46, 0.7, 0.2], [0.12, 0.25, 0.06], 0.12, 0.4);
const GLASS: Mat = Mat::solid([0.95, 0.96, 1.0], [0.46, 0.5, 0.7], [0.14, 0.14, 0.28], 0.1, 1.0);
const BLOSSOM: Mat = Mat::solid([1.0, 0.92, 0.96], [0.98, 0.58, 0.76], [0.55, 0.18, 0.38], 0.1, 0.4);
const GUM: Mat = Mat::solid([0.9, 0.45, 0.45], [0.55, 0.14, 0.18], [0.18, 0.03, 0.05], 0.06, 0.4);

const FIRE: Mat = Mat::light([1.0, 0.92, 0.55], [1.0, 0.5, 0.1], [0.72, 0.12, 0.02], 0.3, 0.22);
const FIRE_CORE: Mat = Mat::light([1.0, 1.0, 0.94], [1.0, 0.92, 0.5], [1.0, 0.64, 0.18], 0.14, 0.1);
const LAVA: Mat = Mat::light([1.0, 0.95, 0.6], [1.0, 0.55, 0.1], [0.82, 0.16, 0.02], 0.06, 0.12);
const ARCANE: Mat = Mat::light([1.0, 0.93, 1.0], [0.8, 0.48, 1.0], [0.42, 0.15, 0.78], 0.18, 0.22);
const FROST: Mat = Mat::light([1.0, 1.0, 1.0], [0.62, 0.9, 1.0], [0.22, 0.55, 0.95], 0.15, 0.2);
const SPARK: Mat = Mat::light([1.0, 1.0, 1.0], [0.72, 0.86, 1.0], [0.35, 0.5, 1.0], 0.06, 0.26);
const NATURE: Mat = Mat::light([0.96, 1.0, 0.8], [0.55, 1.0, 0.35], [0.12, 0.6, 0.15], 0.16, 0.22);
const SHADOW: Mat = Mat::light([0.95, 0.78, 1.0], [0.62, 0.28, 0.92], [0.2, 0.05, 0.38], 0.16, 0.22);
const HOLY: Mat = Mat::light([1.0, 1.0, 0.94], [1.0, 0.86, 0.45], [0.88, 0.52, 0.12], 0.14, 0.24);
const POISON: Mat = Mat::light([0.95, 1.0, 0.7], [0.6, 0.95, 0.2], [0.22, 0.5, 0.05], 0.16, 0.2);
const SPIRIT: Mat = Mat::light([0.94, 1.0, 1.0], [0.5, 0.95, 0.86], [0.12, 0.48, 0.55], 0.22, 0.2);
const GHOST: Mat = Mat::light([0.92, 1.0, 0.9], [0.45, 0.95, 0.6], [0.1, 0.45, 0.25], 0.14, 0.2);
const BLOODL: Mat = Mat::light([1.0, 0.78, 0.72], [0.95, 0.16, 0.18], [0.42, 0.0, 0.05], 0.12, 0.18);
const MOON: Mat = Mat::light([1.0, 1.0, 1.0], [0.8, 0.88, 1.0], [0.45, 0.55, 0.85], 0.2, 0.2);
const STAR: Mat = Mat::light([1.0, 1.0, 0.95], [1.0, 0.9, 0.55], [0.95, 0.6, 0.2], 0.12, 0.2);
const SHOCK: Mat = Mat::light([1.0, 1.0, 1.0], [1.0, 0.95, 0.75], [0.9, 0.7, 0.35], 0.06, 0.2);
const WIND: Mat = Mat::light([1.0, 1.0, 1.0], [0.85, 0.9, 0.96], [0.55, 0.62, 0.72], 0.03, 0.08);
const BLADE: Mat = Mat::light([1.0, 1.0, 1.0], [0.84, 0.9, 1.0], [0.5, 0.56, 0.72], 0.05, 0.14);
const CLAW: Mat = Mat::light([1.0, 1.0, 0.95], [1.0, 0.8, 0.55], [0.86, 0.42, 0.18], 0.06, 0.16);
const FOAM: Mat = Mat::light([1.0, 1.0, 1.0], [0.86, 0.97, 1.0], [0.5, 0.8, 0.96], 0.05, 0.1);
const EARTHL: Mat = Mat::light([1.0, 0.92, 0.62], [0.78, 0.57, 0.27], [0.42, 0.26, 0.1], 0.05, 0.14);

const H_PHYS: C = [0.95, 0.84, 0.62];
const H_FIRE: C = [1.0, 0.45, 0.1];
const H_FROST: C = [0.5, 0.85, 1.0];
const H_ARC: C = [0.68, 0.42, 1.0];
const H_NAT: C = [0.45, 0.95, 0.3];
const H_SHAD: C = [0.58, 0.24, 0.88];
const H_HOLY: C = [1.0, 0.82, 0.45];
const H_BLOOD: C = [0.92, 0.18, 0.16];
const H_WATER: C = [0.3, 0.7, 1.0];
const H_STORM: C = [0.5, 0.66, 1.0];
const H_SPIRIT: C = [0.4, 0.95, 0.85];
const H_POISON: C = [0.6, 1.0, 0.2];

// ---------------------------------------------------------------- things

/// Upright: the point at (0, -1), the pommel at (0, 0.95).
fn sword(x: Xf, blade: Mat) -> Vec<Part> {
    parts![
        pt(blade, vec![(Add, x.poly(&[(-0.155, 0.34), (-0.155, -0.58), (0.0, -1.0), (0.155, -0.58), (0.155, 0.34)]))]),
        Part::one(STEEL_DK, x.s(0.0, 0.26, 0.0, -0.6, 0.04, 0.014)).flat(),
        Part::one(LEATHER, x.s(0.0, 0.44, 0.0, 0.8, 0.08, 0.08)),
        pt(GOLD, vec![(Add, x.b(0.0, 0.38, 0.38, 0.075, 0.035, 0.0)), (Add, x.c(-0.4, 0.38, 0.1)), (Add, x.c(0.4, 0.38, 0.1))]),
        Part::one(GOLD, x.c(0.0, 0.88, 0.13)),
    ]
}

/// Upright: the head at (0, -1), the feathers at (0, 1).
fn arrow(x: Xf, head: Mat, fletch: Mat) -> Vec<Part> {
    parts![
        Part::one(WOOD, x.s(0.0, 0.92, 0.0, -0.6, 0.06, 0.06)),
        pt(fletch, vec![(Add, x.poly(&[(0.0, 0.4), (-0.26, 0.62), (-0.26, 1.0), (0.0, 0.82)])), (Add, x.poly(&[(0.0, 0.4), (0.26, 0.62), (0.26, 1.0), (0.0, 0.82)]))]),
        Part::one(head, x.poly(&[(0.0, -1.0), (-0.25, -0.5), (0.0, -0.62), (0.25, -0.5)])),
    ]
}

const BOLT: [V; 7] = [(0.2, -1.0), (-0.38, 0.1), (-0.04, 0.1), (-0.24, 1.0), (0.4, -0.22), (0.06, -0.22), (0.32, -1.0)];

fn bolt(x: Xf, m: Mat) -> Part {
    Part::one(m, x.poly(&BOLT))
}

/// Upright: the base at (0, 0.8), the tip at (0, -1).
fn flame(x: Xf, outer: Mat, inner: Mat) -> Vec<Part> {
    parts![
        pt(outer, vec![
            (Add, x.c(0.0, 0.32, 0.5)),
            (Blend(0.14), x.s(0.0, 0.15, 0.14, -0.42, 0.36, 0.18)),
            (Blend(0.06), x.s(0.14, -0.42, -0.02, -1.0, 0.18, 0.0)),
            (Blend(0.12), x.s(-0.28, 0.12, -0.46, -0.24, 0.2, 0.1)),
            (Blend(0.05), x.s(-0.46, -0.24, -0.36, -0.62, 0.1, 0.0)),
            (Blend(0.12), x.s(0.3, 0.1, 0.5, -0.14, 0.17, 0.08)),
            (Blend(0.05), x.s(0.5, -0.14, 0.44, -0.44, 0.08, 0.0)),
        ]),
        pt(inner, vec![(Add, x.c(0.0, 0.42, 0.28)), (Blend(0.1), x.s(0.0, 0.32, 0.08, -0.1, 0.22, 0.1)), (Blend(0.05), x.s(0.08, -0.1, 0.0, -0.48, 0.1, 0.0))]),
    ]
}

/// The point up at (0, -1), the round of it about (0, 0.3).
fn drop(x: Xf, m: Mat) -> Part {
    pt(m, vec![(Add, x.c(0.0, 0.3, 0.55)), (Blend(0.06), x.s(0.0, 0.25, 0.0, -0.98, 0.5, 0.0))])
}

fn leaf_pts(w: f32, bend: f32) -> Vec<V> {
    let n = 12;
    let mut right = Vec::new();
    let mut left = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let y = 0.82 - 1.78 * t;
        let ww = w * (std::f32::consts::PI * t).sin().max(0.0).powf(0.75) * (1.0 - 0.15 * t);
        let off = bend * (std::f32::consts::PI * t).sin();
        right.push((off + ww, y));
        left.push((off - ww, y));
    }
    left.reverse();
    right.extend(left.into_iter().skip(1).take(n - 1));
    right
}

/// The stalk at (0, 1), the tip at (0, -0.96).
fn leaf(x: Xf, m: Mat, rib: Mat) -> Vec<Part> {
    parts![
        Part::one(LEAF_DK, x.s(0.0, 0.78, 0.0, 1.0, 0.05, 0.04)),
        Part::one(m, x.poly(&leaf_pts(0.42, 0.06))),
        Part::one(rib, x.s(0.0, 0.76, 0.06, -0.7, 0.03, 0.008)).flat(),
    ]
}

fn skull_shape(x: Xf) -> Vec<(Op, P)> {
    let mut v = vec![
        (Add, x.c(0.0, -0.14, 0.6)),
        (Blend(0.12), x.b(0.0, 0.36, 0.34, 0.26, 0.1, 0.0)),
        (Sub, x.e(-0.25, 0.0, 0.17, 0.15, -12.0)),
        (Sub, x.e(0.25, 0.0, 0.17, 0.15, 12.0)),
        (Sub, x.poly(&[(0.0, 0.16), (-0.08, 0.33), (0.08, 0.33)])),
    ];
    for tx in [-0.15, -0.05, 0.05, 0.15] {
        v.push((Sub, x.b(tx, 0.58, 0.018, 0.12, 0.0, 0.0)));
    }
    v
}

fn skull(x: Xf, m: Mat) -> Part {
    pt(m, skull_shape(x))
}

fn heart(x: Xf, m: Mat) -> Part {
    pt(m, vec![(Add, x.c(-0.3, -0.2, 0.4)), (Add, x.c(0.3, -0.2, 0.4)), (Blend(0.05), x.poly(&[(-0.66, -0.02), (0.66, -0.02), (0.0, 0.84)]))])
}

/// A paw print, toes up.
fn paw(x: Xf, m: Mat, claws: Option<Mat>) -> Vec<Part> {
    let mut v = Vec::new();
    if let Some(cm) = claws {
        v.push(pt(cm, vec![
            (Add, x.s(-0.66, -0.26, -0.8, -0.52, 0.065, 0.0)),
            (Add, x.s(-0.25, -0.62, -0.29, -0.92, 0.065, 0.0)),
            (Add, x.s(0.25, -0.62, 0.29, -0.92, 0.065, 0.0)),
            (Add, x.s(0.66, -0.26, 0.8, -0.52, 0.065, 0.0)),
        ]));
    }
    v.push(pt(m, vec![
        (Add, x.c(0.0, 0.3, 0.33)),
        (Blend(0.12), x.c(-0.25, 0.42, 0.22)),
        (Blend(0.12), x.c(0.25, 0.42, 0.22)),
        (Add, x.e(-0.6, -0.1, 0.15, 0.2, -28.0)),
        (Add, x.e(-0.23, -0.44, 0.15, 0.21, -8.0)),
        (Add, x.e(0.23, -0.44, 0.15, 0.21, 8.0)),
        (Add, x.e(0.6, -0.1, 0.15, 0.2, 28.0)),
    ]));
    v
}

fn spark(x: f32, y: f32, s: f32, m: Mat) -> Part {
    Part::one(m.thin(s * 0.3).glow(s * 0.7), P::Poly(star_pts((x, y), s, s * 0.2, 4, 0.0)))
}

fn dot(x: f32, y: f32, r: f32, m: Mat) -> Part {
    Part::one(m.thin(r * 0.8).glow(r * 1.5), P::Circle((x, y), r))
}

fn cloud(x: Xf, m: Mat) -> Part {
    pt(m, vec![
        (Add, x.c(-0.42, 0.05, 0.3)),
        (Blend(0.1), x.c(-0.08, -0.2, 0.42)),
        (Blend(0.1), x.c(0.36, -0.06, 0.34)),
        (Blend(0.1), x.c(0.62, 0.14, 0.22)),
        (Blend(0.1), x.b(0.06, 0.2, 0.68, 0.16, 0.14, 0.0)),
    ])
}

/// A carved pole: its top at y -0.6, its foot at 0.93.
fn totem(x: Xf, wood: Mat) -> Vec<Part> {
    parts![
        pt(wood, vec![
            (Add, x.b(0.0, 0.12, 0.31, 0.72, 0.07, 0.0)),
            (Sub, x.e(-0.13, -0.3, 0.1, 0.05, -14.0)),
            (Sub, x.e(0.13, -0.3, 0.1, 0.05, 14.0)),
            (Sub, x.b(0.0, -0.1, 0.16, 0.045, 0.02, 0.0)),
            (Sub, x.e(-0.13, 0.34, 0.1, 0.05, 14.0)),
            (Sub, x.e(0.13, 0.34, 0.1, 0.05, -14.0)),
            (Sub, x.b(0.0, 0.55, 0.18, 0.06, 0.03, 0.0)),
        ]),
        pt(WOOD_DK, vec![(Add, x.b(0.0, 0.1, 0.37, 0.065, 0.03, 0.0)), (Add, x.b(0.0, 0.86, 0.42, 0.08, 0.03, 0.0))]),
    ]
}

const HEATER: [V; 7] = [(-0.62, -0.72), (0.62, -0.72), (0.6, 0.02), (0.4, 0.5), (0.0, 0.86), (-0.4, 0.5), (-0.6, 0.02)];

fn heater(x: Xf, rim: Mat, field: Mat) -> Vec<Part> {
    parts![Part::one(rim, x.poly(&HEATER)), Part::one(field, x.poly(&HEATER)).grown(-x.l(0.11)).flat()]
}

/// A wolf's head from the front.
fn wolf_front(x: Xf, m: Mat, eyes: Mat) -> Vec<Part> {
    parts![
        pt(m, vec![
            (Add, x.poly(&[
                (-0.52, -0.88), (-0.2, -0.44), (0.2, -0.44), (0.52, -0.88), (0.58, -0.3), (0.64, 0.04), (0.82, 0.26), (0.45, 0.3),
                (0.2, 0.7), (0.0, 0.82), (-0.2, 0.7), (-0.45, 0.3), (-0.82, 0.26), (-0.64, 0.04), (-0.58, -0.3),
            ])),
            (Sub, x.poly(&[(-0.44, -0.66), (-0.3, -0.4), (-0.46, -0.32)])),
            (Sub, x.poly(&[(0.44, -0.66), (0.3, -0.4), (0.46, -0.32)])),
            (Sub, x.e(-0.25, -0.05, 0.13, 0.065, 22.0)),
            (Sub, x.e(0.25, -0.05, 0.13, 0.065, -22.0)),
            (Sub, x.e(0.0, 0.6, 0.09, 0.06, 0.0)),
        ]),
        pt(eyes, vec![(Add, x.e(-0.25, -0.05, 0.1, 0.045, 22.0)), (Add, x.e(0.25, -0.05, 0.1, 0.045, -22.0))]),
    ]
}

/// A wolf's head from the side, looking right.
fn wolf_side(x: Xf, m: Mat) -> Part {
    pt(m, vec![
        (Add, x.poly(&[
            (-0.55, 0.78), (-0.62, 0.1), (-0.44, -0.34), (-0.36, -0.88), (-0.12, -0.44), (0.1, -0.36), (0.36, -0.16), (0.86, -0.02),
            (0.9, 0.12), (0.56, 0.22), (0.36, 0.36), (0.06, 0.46), (-0.1, 0.78),
        ])),
        (Sub, x.e(0.16, -0.14, 0.08, 0.035, 12.0)),
        (Sub, x.poly(&[(-0.34, -0.66), (-0.2, -0.42), (-0.36, -0.38)])),
    ])
}

/// A wolf's head from the side, looking right, its mouth open.
fn wolf_howl(x: Xf, m: Mat) -> Vec<Part> {
    parts![
        pt(m, vec![
            (Add, x.poly(&[
                (-0.6, 0.86), (-0.7, 0.56), (-0.6, 0.5), (-0.66, 0.2), (-0.55, -0.1), (-0.5, -0.42), (-0.42, -0.92), (-0.2, -0.46), (0.05, -0.38),
                (0.3, -0.26), (0.84, -0.14), (0.93, -0.05), (0.86, 0.04), (0.38, 0.06), (0.76, 0.26), (0.7, 0.32), (0.38, 0.36), (0.1, 0.44),
                (0.0, 0.62), (-0.08, 0.86),
            ])),
            (Sub, x.e(0.12, -0.18, 0.09, 0.04, 14.0)),
            (Sub, x.poly(&[(-0.38, -0.7), (-0.24, -0.46), (-0.4, -0.42)])),
        ]),
        Part::one(DARK, x.c(0.9, -0.05, 0.05)).flat(),
    ]
}

fn bear_front(x: Xf, fur: Mat, muzzle: Mat, dark: Mat) -> Vec<Part> {
    parts![
        pt(fur, vec![(Add, x.c(-0.44, -0.46, 0.2)), (Add, x.c(0.44, -0.46, 0.2)), (Blend(0.06), x.c(0.0, 0.0, 0.58)), (Blend(0.12), x.e(0.0, 0.3, 0.5, 0.36, 0.0))]),
        pt(dark, vec![(Add, x.c(-0.44, -0.46, 0.09)), (Add, x.c(0.44, -0.46, 0.09))]).flat(),
        Part::one(muzzle, x.e(0.0, 0.3, 0.28, 0.2, 0.0)),
        pt(dark, vec![(Add, x.e(0.0, 0.2, 0.11, 0.07, 0.0)), (Add, x.c(-0.22, -0.08, 0.065)), (Add, x.c(0.22, -0.08, 0.065))]).flat(),
    ]
}

fn tree(x: Xf, leaves: Mat) -> Vec<Part> {
    parts![
        pt(WOOD, vec![
            (Add, x.s(0.0, 0.86, 0.0, 0.05, 0.13, 0.08)),
            (Add, x.s(0.0, 0.3, -0.3, 0.0, 0.05, 0.03)),
            (Add, x.s(0.0, 0.2, 0.28, -0.05, 0.05, 0.03)),
            (Add, x.s(0.0, 0.8, -0.26, 0.93, 0.07, 0.02)),
            (Add, x.s(0.0, 0.8, 0.26, 0.93, 0.07, 0.02)),
        ]),
        pt(leaves, vec![(Add, x.c(0.0, -0.38, 0.42)), (Blend(0.08), x.c(-0.4, -0.1, 0.32)), (Blend(0.08), x.c(0.4, -0.1, 0.32)), (Blend(0.08), x.c(0.0, 0.02, 0.3))]),
    ]
}

/// A bone lying across, its knobs at x ±0.7.
fn bone(x: Xf, m: Mat) -> Part {
    pt(m, vec![
        (Add, x.s(-0.62, 0.0, 0.62, 0.0, 0.1, 0.1)),
        (Blend(0.05), x.c(-0.7, -0.12, 0.14)),
        (Blend(0.05), x.c(-0.7, 0.12, 0.14)),
        (Blend(0.05), x.c(0.7, -0.12, 0.14)),
        (Blend(0.05), x.c(0.7, 0.12, 0.14)),
    ])
}

fn chevron(x: Xf, m: Mat) -> Part {
    Part::one(m, x.poly(&[(-0.2, -0.5), (0.2, 0.0), (-0.2, 0.5), (-0.44, 0.5), (-0.04, 0.0), (-0.44, -0.5)]))
}

/// A slash: a long lens from a to b, `w` wide at its middle.
fn slash(a: V, b: V, w: f32, m: Mat) -> Part {
    let mid = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    pt(m, vec![(Add, P::Seg(a, mid, 0.0, w)), (Add, P::Seg(mid, b, w, 0.0))])
}

fn tombstone(x: Xf, m: Mat) -> Part {
    pt(m, vec![
        (Add, x.b(0.0, 0.2, 0.4, 0.5, 0.04, 0.0)),
        (Add, x.c(0.0, -0.3, 0.4)),
        (Sub, x.b(0.0, -0.12, 0.045, 0.3, 0.01, 0.0)),
        (Sub, x.b(0.0, -0.2, 0.2, 0.045, 0.01, 0.0)),
    ])
}

fn link(c: V, ang: f32, s: f32, m: Mat) -> Part {
    pt(m, vec![(Add, P::Ellipse(c, (0.13 * s, 0.075 * s), ang)), (Sub, P::Ellipse(c, (0.075 * s, 0.025 * s), ang))])
}

/// Things along a line from a to b (`n` of them, ends included).
fn along(a: V, b: V, n: usize) -> Vec<V> {
    (0..n).map(|i| i as f32 / (n - 1).max(1) as f32).map(|t| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)).collect()
}

// ---------------------------------------------------------------- the signs

/// The sign of an ability (none for those that are shown as a painting of their own).
pub fn art(ab: Ab) -> Option<Art> {
    use Ab::*;
    let (parts, halo, bg): (Vec<Part>, C, Bg) = match ab {
        // ------------------------------------------------ warrior
        HeroicStrike => (parts![sword(Xf::at(-0.06, 0.08, 45.0, 0.86), STEEL), spark(0.47, -0.45, 0.34, SHOCK), dot(0.47, -0.45, 0.07, SHOCK)], H_PHYS, Bg::Rays(8)),
        Charge => (
            parts![
                Part::one(WIND, P::Seg((-0.86, -0.3), (-0.3, -0.3), 0.0, 0.04)),
                Part::one(WIND, P::Seg((-0.86, 0.3), (-0.3, 0.3), 0.0, 0.04)),
                chevron(Xf::at(-0.5, 0.0, 0.0, 0.62), STEEL_DK),
                chevron(Xf::at(-0.1, 0.0, 0.0, 0.8), STEEL),
                chevron(Xf::at(0.36, 0.0, 0.0, 1.0), GOLD),
                spark(0.66, 0.0, 0.26, SHOCK),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        ThunderClap => {
            let x = Xf::at(0.0, -0.06, 0.0, 1.0);
            (
                parts![
                    pt(SHOCK.thin(0.04), vec![(Add, P::Ellipse((0.0, 0.5), (0.86, 0.26), 0.0)), (Sub, P::Ellipse((0.0, 0.5), (0.79, 0.21), 0.0))]),
                    pt(SHOCK.thin(0.05), vec![(Add, P::Ellipse((0.0, 0.5), (0.58, 0.17), 0.0)), (Sub, P::Ellipse((0.0, 0.5), (0.49, 0.12), 0.0))]),
                    Part::one(SHOCK, P::Poly(burst_pts((0.0, 0.42), &[0.3, 0.2, 0.36, 0.2, 0.3, 0.2], 0.1, 0.0))),
                    Part::one(WOOD, x.s(0.0, 0.2, 0.0, -0.86, 0.075, 0.065)),
                    Part::one(LEATHER, x.b(0.0, -0.62, 0.09, 0.17, 0.03, 0.0)),
                    Part::one(STEEL, x.b(0.0, 0.26, 0.5, 0.22, 0.06, 0.0)),
                    pt(GOLD, vec![(Add, x.b(-0.33, 0.26, 0.05, 0.23, 0.015, 0.0)), (Add, x.b(0.33, 0.26, 0.05, 0.23, 0.015, 0.0)), (Add, x.c(0.0, 0.26, 0.08))]),
                    Part::one(STONE, P::Poly(vec![(-0.66, 0.04), (-0.5, -0.06), (-0.48, 0.12)])),
                    Part::one(STONE, P::Poly(vec![(0.6, -0.02), (0.74, 0.08), (0.56, 0.12)])),
                    Part::one(STONE, P::Poly(vec![(-0.4, -0.36), (-0.3, -0.42), (-0.3, -0.28)])),
                ],
                [1.0, 0.86, 0.5],
                Bg::Rays(10),
            )
        }
        Enrage => {
            let x = Xf::at(0.0, 0.26, 0.0, 1.0);
            (
                parts![
                    flame(Xf::at(-0.36, -0.08, -20.0, 0.6), FIRE, FIRE_CORE),
                    flame(Xf::at(0.36, -0.08, 20.0, 0.6), FIRE, FIRE_CORE),
                    flame(Xf::at(0.0, -0.22, 0.0, 0.74), FIRE, FIRE_CORE),
                    Part::one(STEEL_DK, x.b(0.0, 0.46, 0.27, 0.1, 0.03, 0.0)),
                    pt(STEEL, vec![
                        (Add, x.b(0.0, 0.08, 0.34, 0.3, 0.13, 0.0)),
                        (Blend(0.04), x.c(-0.24, -0.16, 0.1)),
                        (Blend(0.04), x.c(-0.08, -0.2, 0.1)),
                        (Blend(0.04), x.c(0.08, -0.2, 0.1)),
                        (Blend(0.04), x.c(0.24, -0.16, 0.1)),
                    ]),
                    Part::one(STEEL, x.s(-0.3, 0.1, 0.1, 0.02, 0.09, 0.08)),
                ],
                H_FIRE,
                Bg::Rays(10),
            )
        }
        Cleave => {
            // a broad double-bitted axe, and the one wide flat sweep it makes (steel, not the arcane's violet)
            let x = Xf::at(0.1, 0.12, 35.0, 0.7);
            (
                parts![
                    Part::one(WIND.thin(0.02), P::Arc((-0.04, 0.18), 0.56, 0.0, 0.05, 150.0, 300.0)),
                    Part::one(BLADE.thin(0.05), P::Arc((-0.04, 0.18), 0.72, 0.0, 0.13, 140.0, 318.0)),
                    Part::one(WOOD, x.s(0.0, 0.95, 0.0, -0.8, 0.06, 0.055)),
                    Part::one(LEATHER, x.b(0.0, 0.68, 0.075, 0.16, 0.03, 0.0)),
                    pt(STEEL, vec![
                        (Add, x.poly(&[(0.05, -0.78), (0.55, -0.95), (0.7, -0.55), (0.55, -0.18), (0.05, -0.38)])),
                        (Add, x.poly(&[(-0.05, -0.78), (-0.55, -0.95), (-0.7, -0.55), (-0.55, -0.18), (-0.05, -0.38)])),
                    ]),
                    Part::one(STEEL_DK, x.b(0.0, -0.58, 0.09, 0.24, 0.03, 0.0)),
                    Part::one(GOLD, x.c(0.0, -0.58, 0.06)),
                    spark(-0.66, 0.06, 0.16, SHOCK),
                    dot(-0.5, -0.42, 0.04, SHOCK),
                ],
                H_PHYS,
                Bg::Rays(9),
            )
        }
        Whirlwind => {
            let mut v = Vec::new();
            for k in 0..3 {
                let a = k as f32 * 120.0;
                v.push(Part::one(WIND, P::Arc((0.0, 0.0), 0.8, 0.0, 0.035, a + 12.0, a + 84.0)));
                v.push(Part::one(STEEL, P::Arc((0.0, 0.0), 0.56, 0.15, 0.0, a, a + 100.0)));
                let (s, c) = a.to_radians().sin_cos();
                v.push(Part::one(LEATHER, P::Seg((0.0, 0.0), (c * 0.5, s * 0.5), 0.06, 0.06)));
                v.push(Part::one(GOLD, P::Seg((c * 0.38 - s * 0.14, s * 0.38 + c * 0.14), (c * 0.46 + s * 0.14, s * 0.46 - c * 0.14), 0.05, 0.05)));
            }
            v.push(Part::one(GOLD, P::Circle((0.0, 0.0), 0.15)));
            (v, H_PHYS, Bg::Rings)
        }
        ShieldWall => (
            parts![
                heater(Xf::at(-0.44, 0.06, -10.0, 0.46), STEEL, BLUE),
                heater(Xf::at(0.44, 0.06, 10.0, 0.46), STEEL, BLUE),
                heater(Xf::at(0.0, 0.0, 0.0, 0.66), STEEL, RED),
                pt(GOLD, vec![(Add, P::Circle((0.0, -0.08), 0.12)), (Add, P::Box((0.0, -0.08), (0.04, 0.3), 0.01, 0.0)), (Add, P::Box((0.0, -0.12), (0.24, 0.04), 0.01, 0.0))]),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        Execute => {
            let x = Xf::at(-0.12, 0.08, -12.0, 0.92);
            (
                parts![
                    Part::one(WOOD, x.s(0.0, 0.95, 0.0, -0.86, 0.055, 0.05)),
                    Part::one(LEATHER, x.b(0.0, 0.74, 0.075, 0.15, 0.03, 0.0)),
                    Part::one(STEEL, x.poly(&[(-0.04, -0.7), (-0.36, -0.5), (-0.04, -0.3)])),
                    Part::one(STEEL, x.poly(&[(0.04, -0.78), (0.3, -0.86), (0.52, -1.0), (0.64, -0.72), (0.68, -0.42), (0.62, -0.12), (0.5, 0.1), (0.3, -0.06), (0.04, -0.2)])),
                    Part::one(STEEL_DK, x.b(0.0, -0.5, 0.085, 0.26, 0.03, 0.0)),
                    Part::one(BLOODL.thin(0.03), x.s(0.62, -0.62, 0.66, -0.3, 0.035, 0.01)),
                    drop(Xf::at(0.56, 0.34, 0.0, 0.1), BLOOD),
                ],
                [0.95, 0.32, 0.25],
                Bg::Plain,
            )
        }
        HeroicLeap => (
            parts![
                pt(SHOCK.thin(0.04), vec![(Add, P::Ellipse((0.46, 0.54), (0.34, 0.12), 0.0)), (Sub, P::Ellipse((0.46, 0.54), (0.27, 0.08), 0.0))]),
                Part::one(SHOCK, P::Poly(burst_pts((0.46, 0.48), &[0.32, 0.2, 0.38, 0.2, 0.32], 0.1, 0.0))),
                Part::one(STONE, P::Poly(vec![(0.1, 0.36), (0.2, 0.28), (0.22, 0.42)])),
                Part::one(STONE, P::Poly(vec![(0.72, 0.22), (0.8, 0.3), (0.68, 0.34)])),
                Part::one(WIND, P::Arc((-0.06, 0.38), 0.76, 0.0, 0.03, 200.0, 250.0)),
                Part::one(GOLD, P::Arc((-0.06, 0.38), 0.6, 0.035, 0.12, 186.0, 328.0)),
                Part::one(GOLD, P::Poly(vec![(0.62, 0.38), (0.3, 0.16), (0.62, 0.02)])),
                Part::one(STEEL, P::Circle((-0.66, 0.34), 0.07)),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        EmberWrath => {
            let mut v = Vec::new();
            for (i, (fx, s, a)) in [(-0.5f32, 0.36f32, -16.0f32), (-0.25, 0.46, -7.0), (0.0, 0.58, 0.0), (0.25, 0.46, 7.0), (0.5, 0.36, 16.0)].into_iter().enumerate() {
                let y = if i == 2 { -0.02 } else { 0.06 };
                v.extend(flame(Xf::at(fx, y, a, s), FIRE, FIRE_CORE));
            }
            v.push(pt(GOLD, vec![(Add, P::Box((0.0, 0.36), (0.62, 0.15), 0.05, 0.0)), (Add, P::Box((0.0, 0.2), (0.56, 0.04), 0.02, 0.0))]));
            v.push(pt(BLOOD, vec![(Add, P::Circle((0.0, 0.36), 0.08)), (Add, P::Circle((-0.36, 0.37), 0.06)), (Add, P::Circle((0.36, 0.37), 0.06))]).flat());
            v.extend([dot(-0.3, -0.66, 0.035, FIRE), dot(0.36, -0.6, 0.03, FIRE), dot(0.1, -0.82, 0.025, FIRE)]);
            (v, H_FIRE, Bg::Rays(12))
        }
        MortalStrike => (
            parts![
                slash((-0.72, -0.4), (0.72, 0.4), 0.11, BLOODL),
                sword(Xf::at(0.0, -0.06, 180.0, 0.76), STEEL),
                drop(Xf::at(0.0, 0.82, 0.0, 0.075), BLOOD),
                drop(Xf::at(0.24, 0.58, 0.0, 0.07), BLOOD),
                drop(Xf::at(-0.3, 0.52, 0.0, 0.06), BLOOD),
            ],
            H_BLOOD,
            Bg::Plain,
        ),
        Bloodthirst => {
            let x = Xf::at(0.0, -0.02, 0.0, 1.0);
            (
                parts![
                    pt(GOLD, vec![
                        (Add, x.poly(&[(-0.5, -0.66), (0.5, -0.66), (0.44, -0.26), (0.22, 0.0), (0.07, 0.06), (-0.07, 0.06), (-0.22, 0.0), (-0.44, -0.26)])),
                        (Add, x.b(0.0, 0.34, 0.065, 0.3, 0.02, 0.0)),
                        (Add, x.e(0.0, 0.22, 0.13, 0.06, 0.0)),
                        (Add, x.e(0.0, 0.68, 0.38, 0.1, 0.0)),
                    ]),
                    pt(BLOOD, vec![(Add, x.e(0.0, -0.66, 0.5, 0.1, 0.0)), (Add, x.s(0.36, -0.64, 0.42, -0.3, 0.07, 0.04)), (Add, x.s(-0.3, -0.62, -0.36, -0.42, 0.06, 0.04))]),
                    pt(RED, vec![(Add, x.c(0.0, -0.32, 0.07)), (Add, x.c(-0.24, -0.4, 0.045)), (Add, x.c(0.24, -0.4, 0.045))]).flat(),
                    drop(Xf::at(0.5, 0.06, 0.0, 0.11), BLOOD),
                ],
                [0.95, 0.28, 0.14],
                Bg::Rays(8),
            )
        }
        ShieldSlam => (
            parts![
                Part::one(HOLY, P::Poly(star_pts((0.14, -0.12), 0.8, 0.42, 9, 10.0))),
                Part::one(WIND, P::Seg((-0.88, 0.1), (-0.52, 0.1), 0.0, 0.04)),
                Part::one(WIND, P::Seg((-0.84, 0.42), (-0.44, 0.36), 0.0, 0.04)),
                Part::one(STEEL, P::Ellipse((-0.06, 0.08), (0.54, 0.5), -20.0)),
                Part::one(BRONZE, P::Ellipse((-0.06, 0.08), (0.43, 0.39), -20.0)).flat(),
                pt(STEEL, vec![(Add, P::Circle((-0.06, 0.08), 0.13))]),
                pt(STEEL_DK, (0..8).map(|k| {
                    let a = (k as f32 * 45.0f32 + 20.0).to_radians();
                    (Add, P::Circle((-0.06 + a.cos() * 0.48, 0.08 + a.sin() * 0.44), 0.03))
                }).collect()).flat(),
            ],
            H_HOLY,
            Bg::Rays(9),
        ),
        Riposte => (
            parts![
                Part::one(WIND.thin(0.03), P::Arc((0.0, 0.1), 0.78, 0.0, 0.05, 200.0, 290.0)),
                sword(Xf::at(0.02, 0.06, -40.0, 0.74), STEEL_DK),
                sword(Xf::at(-0.02, 0.06, 40.0, 0.74), STEEL),
                spark(0.0, -0.18, 0.36, SHOCK),
                dot(-0.22, -0.36, 0.03, SHOCK),
                dot(0.24, -0.4, 0.025, SHOCK),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        BladeRush => (
            parts![
                Part::one(WIND, P::Seg((-0.86, -0.3), (-0.12, -0.3), 0.0, 0.035)),
                Part::one(WIND, P::Seg((-0.78, 0.3), (-0.04, 0.3), 0.0, 0.035)),
                Part::one(WIND, P::Seg((-0.62, -0.52), (-0.1, -0.52), 0.0, 0.025)),
                Part::one(WIND, P::Seg((-0.56, 0.52), (-0.02, 0.52), 0.0, 0.025)),
                sword(Xf::at(-0.04, 0.0, 90.0, 0.78), STEEL),
                spark(0.78, 0.0, 0.2, SHOCK),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        HundredCuts => (
            parts![
                slash((-0.72, -0.12), (0.5, -0.66), 0.07, BLADE),
                slash((-0.66, 0.3), (0.7, -0.3), 0.08, BLADE),
                slash((-0.48, 0.68), (0.72, 0.12), 0.07, BLADE),
                slash((-0.6, -0.5), (0.4, 0.72), 0.06, BLADE),
                slash((-0.1, -0.76), (0.74, 0.4), 0.05, BLADE),
                dot(0.0, 0.0, 0.05, SHOCK),
                dot(-0.3, 0.3, 0.03, SHOCK),
                dot(0.34, -0.28, 0.03, SHOCK),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        IronCall => {
            let pts: Vec<(f32, f32, f32)> = (0..=8)
                .map(|i| {
                    let t = i as f32 / 8.0;
                    let (p0, p1, p2) = ((-0.66f32, 0.5f32), (-0.2f32, -0.44f32), (0.36f32, -0.34f32));
                    let x = (1.0 - t).powi(2) * p0.0 + 2.0 * (1.0 - t) * t * p1.0 + t * t * p2.0;
                    let y = (1.0 - t).powi(2) * p0.1 + 2.0 * (1.0 - t) * t * p1.1 + t * t * p2.1;
                    (x, y, 0.05 + 0.2 * t.powf(1.6))
                })
                .collect();
            (
                parts![
                    Part::one(HOLY.thin(0.03), P::Arc((0.36, -0.34), 0.3, 0.04, 0.04, -60.0, 50.0)),
                    Part::one(HOLY.thin(0.03), P::Arc((0.36, -0.34), 0.44, 0.035, 0.035, -45.0, 40.0)),
                    pt(BONE, I.chain(&pts)),
                    pt(GOLD, vec![(Add, P::Seg((-0.38, -0.06), (-0.27, 0.02), 0.075, 0.075)), (Add, P::Seg((0.02, -0.4), (0.06, -0.28), 0.12, 0.12))]),
                    Part::one(DARK, P::Ellipse((0.36, -0.34), (0.08, 0.2), -10.0)).flat(),
                    Part::one(GOLD, P::Circle((-0.66, 0.5), 0.07)),
                ],
                H_HOLY,
                Bg::Plain,
            )
        }
        ShieldThrow => (
            parts![
                Part::one(WIND.thin(0.03), P::Arc((0.22, -0.06), 0.72, 0.0, 0.05, 110.0, 200.0)),
                Part::one(WIND.thin(0.03), P::Arc((0.22, -0.06), 0.86, 0.0, 0.035, 125.0, 185.0)),
                heater(Xf::at(0.2, -0.06, 28.0, 0.6), STEEL, BLUE),
                Part::one(GOLD, P::Circle((0.17, -0.1), 0.1)),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        IronBastion => (
            parts![
                Part::one(WOOD_DK, P::Seg((0.0, -0.6), (0.0, -0.92), 0.02, 0.02)),
                Part::one(GOLD, P::Poly(vec![(0.02, -0.9), (0.34, -0.82), (0.02, -0.72)])),
                pt(STONE, vec![
                    (Add, P::Box((0.0, 0.2), (0.36, 0.56), 0.02, 0.0)),
                    (Add, P::Box((0.0, -0.36), (0.46, 0.08), 0.02, 0.0)),
                    (Add, P::Box((-0.36, -0.5), (0.1, 0.1), 0.02, 0.0)),
                    (Add, P::Box((0.0, -0.5), (0.1, 0.1), 0.02, 0.0)),
                    (Add, P::Box((0.36, -0.5), (0.1, 0.1), 0.02, 0.0)),
                    (Sub, P::Circle((0.0, 0.5), 0.15)),
                    (Sub, P::Box((0.0, 0.66), (0.15, 0.12), 0.0, 0.0)),
                    (Sub, P::Box((0.0, -0.02), (0.04, 0.11), 0.02, 0.0)),
                    (Sub, P::Box((-0.18, 0.12), (0.18, 0.008), 0.0, 0.0)),
                    (Sub, P::Box((0.2, 0.3), (0.16, 0.008), 0.0, 0.0)),
                    (Sub, P::Box((-0.2, -0.16), (0.16, 0.008), 0.0, 0.0)),
                ]),
                Part::one(HOLY.thin(0.05), P::Box((0.0, -0.02), (0.035, 0.1), 0.02, 0.0)),
            ],
            H_HOLY,
            Bg::Rays(8),
        ),
        // ------------------------------------------------ mage
        FrostNova => {
            let mut v = vec![Part::one(FROST.thin(0.05), P::Arc((0.0, 0.0), 0.3, 0.045, 0.045, 0.0, 360.0)), dot(0.0, 0.0, 0.14, FROST)];
            for k in 0..8 {
                let len = if k % 2 == 0 { 0.86 } else { 0.64 };
                let x = Xf::at(0.0, 0.0, k as f32 * 45.0 + 22.5, len);
                v.push(Part::one(ICE, x.poly(&[(0.0, -1.0), (0.17, -0.62), (0.1, -0.38), (-0.1, -0.38), (-0.17, -0.62)])));
            }
            (v, H_FROST, Bg::Rings)
        }
        FireBlast => (
            parts![
                Part::one(FIRE, P::Poly(burst_pts((0.04, 0.06), &[0.84, 0.6, 0.78, 0.52, 0.88, 0.58, 0.74, 0.5, 0.8, 0.62, 0.7], 0.34, 8.0))),
                Part::one(FIRE_CORE, P::Poly(burst_pts((0.04, 0.06), &[0.46, 0.36, 0.5, 0.32, 0.44, 0.38, 0.48], 0.2, 20.0))),
                dot(-0.66, -0.42, 0.05, FIRE),
                dot(0.72, 0.46, 0.04, FIRE),
                dot(0.6, -0.66, 0.035, FIRE),
                dot(-0.5, 0.66, 0.03, FIRE),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        Polymorph => (
            parts![
                Part::one(ARCANE.thin(0.03), P::Arc((0.05, 0.05), 0.8, 0.0, 0.05, 190.0, 330.0)),
                pt(STEEL_DK, vec![
                    (Add, P::Seg((-0.1, 0.35), (-0.12, 0.7), 0.06, 0.05)),
                    (Add, P::Seg((0.1, 0.38), (0.1, 0.72), 0.06, 0.05)),
                    (Add, P::Seg((0.36, 0.32), (0.4, 0.68), 0.06, 0.05)),
                ]),
                pt(WOOL, vec![
                    (Add, P::Circle((0.1, 0.05), 0.38)),
                    (Blend(0.06), P::Circle((-0.18, -0.12), 0.24)),
                    (Blend(0.06), P::Circle((0.12, -0.24), 0.26)),
                    (Blend(0.06), P::Circle((0.42, -0.1), 0.24)),
                    (Blend(0.06), P::Circle((0.48, 0.16), 0.22)),
                    (Blend(0.06), P::Circle((0.18, 0.3), 0.24)),
                    (Blend(0.06), P::Circle((-0.16, 0.24), 0.22)),
                ]),
                pt(FUR_DK, vec![(Add, P::Ellipse((-0.42, -0.06), (0.19, 0.25), 28.0)), (Add, P::Ellipse((-0.36, -0.3), (0.13, 0.06), -30.0))]),
                dot(-0.48, -0.1, 0.035, ARCANE),
                spark(-0.58, -0.56, 0.18, ARCANE),
                spark(0.64, -0.56, 0.14, ARCANE),
                spark(0.7, 0.5, 0.12, ARCANE),
            ],
            H_ARC,
            Bg::Plain,
        ),
        Evocation => {
            // a crystal with the mana of the air drawn into it in blue streams from all round (no ring: at the size of a
            // button a ring made it Arkane Explosion's twin)
            let mana = Mat::light([0.95, 1.0, 1.0], [0.5, 0.76, 1.0], [0.15, 0.32, 0.9], 0.05, 0.22);
            let mut streams = Vec::new();
            for (k, a) in [200.0f32, 245.0, 295.0, 340.0, 30.0, 150.0].into_iter().enumerate() {
                let (sn, cs) = a.to_radians().sin_cos();
                let (r0, r1) = (0.86 - 0.04 * (k % 2) as f32, 0.46);
                streams.push((Add, P::Seg((cs * r0, 0.05 + sn * r0), (cs * r1, 0.05 + sn * r1), 0.0, 0.055)));
            }
            (
                parts![
                    pt(mana, streams),
                    Part::one(CRYSTAL, P::Poly(vec![(0.0, -0.66), (0.3, -0.28), (0.3, 0.38), (0.0, 0.76), (-0.3, 0.38), (-0.3, -0.28)])),
                    Part::one(Mat::solid([1.0, 1.0, 1.0], [0.88, 0.78, 1.0], [0.5, 0.32, 0.82], 0.05, 0.6), P::Poly(vec![(0.0, -0.66), (0.0, 0.76), (-0.3, 0.38), (-0.3, -0.28)])).flat(),
                    spark(0.0, -0.76, 0.18, mana),
                    dot(-0.56, -0.5, 0.04, mana),
                    dot(0.6, -0.36, 0.035, mana),
                    dot(0.5, 0.64, 0.03, mana),
                ],
                [0.4, 0.58, 1.0],
                Bg::Rays(6),
            )
        }
        Meteor => {
            let rock: Vec<V> = (0..9)
                .map(|i| {
                    let a = (i as f32 * 40.0f32).to_radians();
                    let r = [0.36, 0.3, 0.34, 0.28, 0.35, 0.31, 0.37, 0.29, 0.33][i];
                    (-0.28 + a.cos() * r, 0.3 + a.sin() * r)
                })
                .collect();
            (
                parts![
                    Part::one(FIRE, P::Seg((0.7, -0.66), (-0.2, 0.22), 0.02, 0.42)),
                    Part::one(FIRE_CORE, P::Seg((0.44, -0.42), (-0.2, 0.2), 0.0, 0.26)),
                    Part::one(STONE_DK, P::Poly(rock)),
                    pt(LAVA, vec![(Add, P::Seg((-0.44, 0.16), (-0.24, 0.3), 0.025, 0.02)), (Add, P::Seg((-0.24, 0.3), (-0.3, 0.52), 0.02, 0.015)), (Add, P::Seg((-0.1, 0.2), (-0.04, 0.42), 0.02, 0.012))]),
                    dot(0.4, -0.66, 0.04, FIRE),
                    dot(0.66, -0.36, 0.035, FIRE),
                ],
                H_FIRE,
                Bg::Plain,
            )
        }
        Pyroblast => {
            let mut v = Vec::new();
            for k in 0..3 {
                let a = k as f32 * 120.0;
                v.push(Part::one(FIRE.thin(0.08), P::Arc((0.0, 0.0), 0.56, 0.18, 0.0, a, a + 115.0)));
                v.push(Part::one(FIRE.thin(0.04), P::Arc((0.0, 0.0), 0.76, 0.08, 0.0, a + 50.0, a + 120.0)));
            }
            v.push(Part::one(FIRE, P::Circle((0.0, 0.0), 0.4)));
            v.push(Part::one(FIRE_CORE, P::Circle((0.0, 0.0), 0.22)));
            (v, H_FIRE, Bg::Rays(12))
        }
        ConeOfCold => {
            let mut fan = vec![(0.0, 0.8)];
            let mut spikes = Vec::new();
            for i in 0..=8 {
                let a = (238.0 + i as f32 * 8.0f32).to_radians();
                fan.push((a.cos() * 1.42, 0.8 + a.sin() * 1.42));
                if i % 2 == 0 {
                    let (s, c) = a.sin_cos();
                    let (px, py) = (c * 1.36, 0.8 + s * 1.36);
                    spikes.push((Add, P::Poly(vec![(px - s * 0.07, py + c * 0.07), (c * 1.62, 0.8 + s * 1.62), (px + s * 0.07, py - c * 0.07)])));
                }
            }
            (
                parts![
                    Part::one(FROST.thin(0.3), P::Poly(fan)),
                    pt(ICE, spikes),
                    spark(-0.2, -0.2, 0.14, FROST),
                    spark(0.24, 0.0, 0.12, FROST),
                    spark(0.02, -0.46, 0.1, FROST),
                ],
                H_FROST,
                Bg::Plain,
            )
        }
        ArcaneExplosion => (
            parts![
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, 0.0), 0.78, 0.04, 0.04, 0.0, 360.0)),
                Part::one(ARCANE.thin(0.05), P::Arc((0.0, 0.0), 0.56, 0.07, 0.07, 0.0, 360.0)),
                Part::one(ARCANE, P::Poly(star_pts((0.0, 0.0), 0.44, 0.14, 8, 0.0))),
                Part::one(Mat::light([1.0, 1.0, 1.0], [1.0, 0.85, 1.0], [0.85, 0.55, 1.0], 0.1, 0.1), P::Circle((0.0, 0.0), 0.12)),
            ],
            H_ARC,
            Bg::Rings,
        ),
        StarShards => {
            let mut v = Vec::new();
            for (x, y, s) in [(0.3f32, 0.32f32, 0.52f32), (-0.08, -0.06, 0.44), (-0.42, -0.42, 0.34)] {
                v.push(Part::one(ARCANE.thin(0.03), P::Seg((x - 0.35 * s / 0.42, y - 0.35 * s / 0.42), (x, y), 0.0, 0.08 * s / 0.42)));
                let xf = Xf::at(x, y, 135.0, s);
                v.push(Part::one(CRYSTAL, xf.poly(&[(0.0, -1.0), (0.3, 0.0), (0.0, 0.5), (-0.3, 0.0)])));
            }
            v.push(spark(0.62, -0.3, 0.12, ARCANE));
            v.push(spark(-0.5, 0.42, 0.1, ARCANE));
            (v, H_ARC, Bg::Plain)
        }
        StarBeam => (
            parts![
                pt(ARCANE, vec![(Add, P::Ellipse((0.0, 0.56), (0.56, 0.17), 0.0)), (Sub, P::Ellipse((0.0, 0.56), (0.42, 0.1), 0.0))]),
                Part::one(ARCANE.thin(0.12), P::Seg((0.0, -0.66), (0.0, 0.52), 0.1, 0.22)),
                Part::one(Mat::light([1.0, 1.0, 1.0], [1.0, 0.9, 1.0], [0.9, 0.6, 1.0], 0.04, 0.0), P::Seg((0.0, -0.6), (0.0, 0.52), 0.035, 0.08)),
                spark(0.0, -0.64, 0.34, STAR),
            ],
            H_ARC,
            Bg::Plain,
        ),
        BlackStar => (
            parts![
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, 0.0), 0.72, 0.0, 0.05, 30.0, 200.0)),
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, 0.0), 0.72, 0.0, 0.05, 210.0, 380.0)),
                Part::one(ARCANE.glow(0.3), P::Poly(star_pts((0.0, 0.0), 0.7, 0.3, 8, 0.0))).grown(0.05),
                Part::one(DARK, P::Poly(star_pts((0.0, 0.0), 0.7, 0.3, 8, 0.0))),
                dot(0.0, 0.0, 0.06, ARCANE),
            ],
            H_ARC,
            Bg::Plain,
        ),
        TimeLeap => (
            parts![
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, 0.0), 0.8, 0.06, 0.03, 200.0, 330.0)),
                Part::one(ARCANE, P::Poly(vec![(0.76, -0.4), (0.84, -0.12), (0.6, -0.2)])),
                pt(GLASS, vec![(Add, P::Poly(vec![(-0.3, -0.58), (0.3, -0.58), (0.05, 0.0), (-0.05, 0.0)])), (Add, P::Poly(vec![(-0.05, 0.0), (0.05, 0.0), (0.3, 0.58), (-0.3, 0.58)]))]),
                pt(HOLY.thin(0.04), vec![(Add, P::Poly(vec![(-0.26, 0.56), (0.26, 0.56), (0.0, 0.3)])), (Add, P::Poly(vec![(-0.16, -0.3), (0.16, -0.3), (0.0, -0.08)])), (Add, P::Seg((0.0, -0.1), (0.0, 0.4), 0.015, 0.015))]),
                pt(GOLD, vec![
                    (Add, P::Box((0.0, -0.64), (0.42, 0.06), 0.03, 0.0)),
                    (Add, P::Box((0.0, 0.64), (0.42, 0.06), 0.03, 0.0)),
                    (Add, P::Seg((-0.36, -0.62), (-0.36, 0.62), 0.035, 0.035)),
                    (Add, P::Seg((0.36, -0.62), (0.36, 0.62), 0.035, 0.035)),
                ]),
            ],
            H_ARC,
            Bg::Plain,
        ),
        Stasis => {
            let mut v = parts![
                pt(GOLD, vec![(Add, P::Circle((0.0, 0.0), 0.62)), (Sub, P::Circle((0.0, 0.0), 0.5))]),
                Part::one(PARCH, P::Circle((0.0, 0.0), 0.5)).flat(),
                pt(DARK, (0..12).map(|k| {
                    let a = (k as f32 * 30.0f32).to_radians();
                    (Add, P::Seg((a.cos() * 0.4, a.sin() * 0.4), (a.cos() * 0.46, a.sin() * 0.46), 0.018, 0.018))
                }).collect()).flat(),
                pt(DARK, vec![(Add, P::Seg((0.0, 0.0), (0.0, -0.34), 0.035, 0.02)), (Add, P::Seg((0.0, 0.0), (0.24, 0.1), 0.035, 0.02))]).flat(),
            ];
            for (a, b, ang) in [((-0.54f32, -0.54f32), (0.54f32, 0.54f32), 45.0f32), ((0.54, -0.54), (-0.54, 0.54), -45.0)] {
                for (i, c) in along(a, b, 7).into_iter().enumerate() {
                    v.push(link(c, if i % 2 == 0 { ang } else { ang + 90.0 }, if i % 2 == 0 { 1.35 } else { 1.1 }, STEEL));
                }
            }
            v.push(dot(0.0, 0.0, 0.05, ARCANE));
            (v, H_ARC, Bg::Plain)
        }
        TimeRift => {
            let gear = |x: f32, y: f32, s: f32| pt(GOLD, vec![(Add, P::Poly(star_pts((x, y), s, s * 0.74, 8, 0.0))), (Add, P::Circle((x, y), s * 0.78)), (Sub, P::Circle((x, y), s * 0.32))]);
            (
                parts![
                    Part::one(ARCANE.thin(0.22).glow(0.3), P::Poly(vec![
                        (0.0, -0.86), (0.12, -0.6), (0.06, -0.44), (0.22, -0.24), (0.13, -0.04), (0.28, 0.16), (0.15, 0.36), (0.2, 0.56), (0.0, 0.86),
                        (-0.12, 0.6), (-0.06, 0.42), (-0.22, 0.2), (-0.12, 0.0), (-0.26, -0.2), (-0.14, -0.4), (-0.18, -0.6),
                    ])),
                    gear(-0.52, -0.36, 0.17),
                    gear(0.54, 0.3, 0.14),
                    gear(0.46, -0.52, 0.1),
                    Part::one(GOLD, P::Seg((-0.62, 0.3), (-0.36, 0.52), 0.03, 0.015)),
                ],
                H_ARC,
                Bg::Plain,
            )
        }
        // ------------------------------------------------ ranger
        AimedShot => {
            let x = Xf::at(-0.04, 0.08, 45.0, 0.8);
            (
                parts![
                    pt(Mat::solid([1.0, 0.98, 0.9], [0.8, 0.76, 0.66], [0.4, 0.36, 0.3], 0.02, 0.1), vec![(Add, x.s(-0.71, 0.06, 0.0, 0.62, 0.014, 0.014)), (Add, x.s(0.71, 0.06, 0.0, 0.62, 0.014, 0.014))]),
                    pt(WOOD, vec![(Add, x.arc(0.0, 0.4, 0.78, 0.035, 0.08, 205.0, 270.0)), (Add, x.arc(0.0, 0.4, 0.78, 0.08, 0.035, 270.0, 335.0))]),
                    Part::one(LEATHER, x.b(0.0, -0.38, 0.06, 0.11, 0.02, 0.0)),
                    arrow(x.then(Xf::at(0.0, -0.12, 0.0, 0.84)), STEEL, RED),
                    spark(0.62, -0.62, 0.14, SHOCK),
                ],
                H_PHYS,
                Bg::Plain,
            )
        }
        QuickShot => (
            parts![
                Part::one(WIND, P::Seg((-0.88, -0.24), (-0.36, -0.24), 0.0, 0.04)),
                Part::one(WIND, P::Seg((-0.8, 0.24), (-0.28, 0.24), 0.0, 0.04)),
                Part::one(WIND, P::Seg((-0.7, -0.44), (-0.3, -0.44), 0.0, 0.02)),
                Part::one(WIND, P::Seg((-0.66, 0.44), (-0.26, 0.44), 0.0, 0.02)),
                arrow(Xf::at(0.04, 0.0, 90.0, 0.74), STEEL, FEATHER),
                spark(0.8, 0.0, 0.16, SHOCK),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        SerpentSting => {
            let body = [(-0.2, 0.8, 0.02), (0.3, 0.68, 0.07), (0.44, 0.42, 0.1), (0.18, 0.2, 0.12), (-0.26, 0.08, 0.12), (-0.38, -0.18, 0.11), (-0.16, -0.36, 0.1), (0.1, -0.42, 0.09)];
            (
                parts![
                    pt(SNAKE, I.chain(&body)),
                    pt(SNAKE, vec![(Add, P::Ellipse((0.26, -0.5), (0.22, 0.14), -22.0))]),
                    pt(BLOODL.thin(0.01), vec![(Add, P::Seg((0.46, -0.6), (0.62, -0.66), 0.012, 0.01)), (Add, P::Seg((0.62, -0.66), (0.7, -0.74), 0.01, 0.0)), (Add, P::Seg((0.62, -0.66), (0.72, -0.62), 0.01, 0.0))]),
                    pt(BONE, vec![(Add, P::Poly(vec![(0.36, -0.42), (0.42, -0.44), (0.42, -0.26)])), (Add, P::Poly(vec![(0.24, -0.38), (0.3, -0.4), (0.3, -0.24)]))]),
                    dot(0.22, -0.56, 0.035, Mat::light([1.0, 1.0, 0.8], [1.0, 0.85, 0.2], [0.7, 0.4, 0.0], 0.02, 0.05)),
                    drop(Xf::at(0.42, -0.06, 0.0, 0.11), POISON),
                    drop(Xf::at(0.36, 0.18, 0.0, 0.07), POISON),
                ],
                H_POISON,
                Bg::Plain,
            )
        }
        MultiShot => {
            let mut v = Vec::new();
            for a in [12.0f32, 45.0, 78.0] {
                let (s, c) = a.to_radians().sin_cos();
                let (tx, ty) = (-0.6, 0.6);
                v.extend(arrow(Xf::at(tx + s * 0.68, ty - c * 0.68, a, 0.68), STEEL, RED));
            }
            (v, H_PHYS, Bg::Rays(6))
        }
        EntanglingRoots => (
            parts![
                Part::one(EARTH, P::Ellipse((0.0, 0.7), (0.64, 0.19), 0.0)),
                pt(BARK, I.chain(&[(-0.36, 0.66, 0.13), (-0.52, 0.22, 0.1), (-0.44, -0.18, 0.07), (-0.18, -0.34, 0.05), (-0.04, -0.16, 0.03), (-0.14, -0.06, 0.015)])),
                pt(BARK, I.chain(&[(0.02, 0.62, 0.14), (0.12, 0.1, 0.1), (0.0, -0.34, 0.07), (0.14, -0.64, 0.05), (0.38, -0.6, 0.03), (0.36, -0.44, 0.015)])),
                pt(BARK, I.chain(&[(0.4, 0.64, 0.12), (0.58, 0.26, 0.09), (0.52, -0.08, 0.06), (0.3, -0.12, 0.035), (0.3, 0.04, 0.015)])),
                leaf(Xf::at(-0.62, -0.1, -60.0, 0.16), LEAF, LEAF_DK),
                leaf(Xf::at(0.24, 0.24, 70.0, 0.14), LEAF, LEAF_DK),
                leaf(Xf::at(-0.06, -0.5, -30.0, 0.13), LEAF, LEAF_DK),
            ],
            H_NAT,
            Bg::Plain,
        ),
        SpiritWolf => (wolf_front(Xf::at(0.0, 0.02, 0.0, 0.92), SPIRIT, Mat::light([1.0, 1.0, 1.0], [0.9, 1.0, 1.0], [0.6, 0.95, 0.9], 0.03, 0.12)), H_SPIRIT, Bg::Plain),
        Rejuvenation => (
            parts![
                Part::one(NATURE.thin(0.04), P::Arc((0.0, 0.04), 0.74, 0.05, 0.05, -70.0, 220.0)),
                Part::one(NATURE, P::Poly(vec![(-0.6, -0.56), (-0.36, -0.74), (-0.66, -0.82)])),
                leaf(Xf::at(0.0, 0.06, 25.0, 0.62), LEAF, LEAF_DK),
                spark(0.52, -0.5, 0.16, NATURE),
                spark(-0.5, 0.5, 0.12, NATURE),
            ],
            H_NAT,
            Bg::Plain,
        ),
        ThornVolley => {
            let vine: [(f32, f32, f32); 5] = [(-0.68, 0.54, 0.1), (-0.38, 0.28, 0.09), (-0.02, 0.04, 0.075), (0.3, -0.18, 0.06), (0.56, -0.38, 0.04)];
            let mut thorns = Vec::new();
            for (i, w) in vine.windows(2).enumerate() {
                let (mx, my) = ((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5);
                let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let l = (dx * dx + dy * dy).sqrt();
                let (nx, ny) = (-dy / l, dx / l);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let r = w[0].2;
                thorns.push((Add, P::Poly(vec![(mx - dx * 0.22, my - dy * 0.22), (mx + nx * side * (r + 0.2) + dx * 0.16, my + ny * side * (r + 0.2) + dy * 0.16), (mx + dx * 0.22, my + dy * 0.22)])));
            }
            (
                parts![
                    pt(THORN, thorns),
                    pt(VINE, I.chain(&vine)),
                    leaf(Xf::at(-0.42, 0.54, -130.0, 0.18), LEAF, LEAF_DK),
                    pt(WIND, vec![(Add, P::Seg((0.02, -0.5), (0.3, -0.64), 0.0, 0.03)), (Add, P::Seg((0.3, -0.04), (0.54, -0.16), 0.0, 0.03))]),
                    pt(THORN, vec![
                        (Add, P::Seg((0.28, -0.56), (0.56, -0.72), 0.075, 0.0)),
                        (Add, P::Seg((0.54, -0.08), (0.8, -0.22), 0.07, 0.0)),
                    ]),
                ],
                H_NAT,
                Bg::Plain,
            )
        }
        KillShot => (
            parts![
                arrow(Xf::at(0.0, 0.02, 50.0, 0.84), STEEL, RED),
                skull(Xf::at(-0.06, 0.06, -6.0, 0.6), BONE),
                pt(BLOODL.thin(0.03), vec![(Add, P::Circle((-0.2, 0.06), 0.05)), (Add, P::Circle((0.09, 0.03), 0.05))]),
            ],
            [0.92, 0.3, 0.25],
            Bg::Plain,
        ),
        WildStorm => {
            let mut v = Vec::new();
            for k in 0..5 {
                let a = k as f32 * 72.0 - 90.0;
                let (s, c) = a.to_radians().sin_cos();
                v.push(Part::one(NATURE.thin(0.03), P::Arc((0.0, 0.0), 0.34, 0.0, 0.04, a + 20.0, a + 110.0)));
                v.extend(leaf(Xf::at(c * 0.56, s * 0.56, a + 180.0 + 20.0, 0.3), LEAF, LEAF_DK));
            }
            v.push(Part::one(NATURE.thin(0.03), P::Arc((0.0, 0.0), 0.84, 0.0, 0.035, 200.0, 300.0)));
            v.push(Part::one(NATURE.thin(0.03), P::Arc((0.0, 0.0), 0.84, 0.0, 0.035, 20.0, 120.0)));
            v.push(dot(0.0, 0.0, 0.08, NATURE));
            (v, H_NAT, Bg::Plain)
        }
        PiercingShot => {
            let ring = |c: V| pt(SHOCK.thin(0.04), vec![(Add, P::Ellipse(c, (0.13, 0.4), -45.0)), (Sub, P::Ellipse(c, (0.06, 0.31), -45.0))]);
            (parts![arrow(Xf::at(0.0, 0.0, 45.0, 0.86), STEEL, FEATHER), ring((-0.3, 0.3)), ring((0.18, -0.18))], H_PHYS, Bg::Plain)
        }
        BestialWrath => (paw(Xf::at(0.0, 0.08, 0.0, 0.8), FUR_DK, Some(BLOODL.thin(0.04))), [1.0, 0.36, 0.14], Bg::Rays(10)),
        ExplosiveTrap => (
            parts![
                pt(LEATHER, I.chain(&[(0.3, -0.32, 0.04), (0.44, -0.52, 0.036), (0.36, -0.68, 0.03)])),
                Part::one(IRON, P::Circle((-0.06, 0.16), 0.58)),
                Part::one(IRON, P::Box((0.27, -0.24), (0.14, 0.1), 0.02, 40.0)),
                flame(Xf::at(-0.16, 0.28, 0.0, 0.22), FIRE, FIRE_CORE),
                spark(0.36, -0.68, 0.28, FIRE_CORE),
                dot(0.36, -0.68, 0.08, FIRE),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        CommandRend => {
            let fang = |m: f32| pt(BONE, Xf { o: (0.0, 0.0), a: 0.0, s: 1.0, m }.chain(&[(-0.4, -0.5, 0.17), (-0.44, -0.06, 0.13), (-0.36, 0.3, 0.07), (-0.18, 0.62, 0.0)]));
            (
                parts![
                    Part::one(FUR_DK, P::Box((0.0, -0.6), (0.68, 0.14), 0.1, 0.0)),
                    fang(1.0),
                    fang(-1.0),
                    pt(GUM, vec![(Add, P::Box((0.0, -0.5), (0.6, 0.05), 0.03, 0.0))]).flat(),
                    drop(Xf::at(-0.18, 0.74, 0.0, 0.08), BLOOD),
                    drop(Xf::at(0.18, 0.74, 0.0, 0.08), BLOOD),
                ],
                H_NAT,
                Bg::Plain,
            )
        }
        SpiritBear => (bear_front(Xf::at(0.0, 0.08, 0.0, 0.9), SPIRIT, Mat::light([1.0, 1.0, 1.0], [0.85, 1.0, 0.98], [0.6, 0.95, 0.9], 0.08, 0.0), DARK), H_SPIRIT, Bg::Plain),
        SpiritHerd => {
            let mut horns = Vec::new();
            for m in [-1.0f32, 1.0] {
                let x = Xf { o: (0.0, 0.0), a: 0.0, s: 1.0, m };
                horns.extend(x.chain(&[(0.14, -0.26, 0.05), (0.34, -0.5, 0.04), (0.5, -0.76, 0.03)]));
                horns.push((Add, x.s(0.28, -0.42, 0.62, -0.46, 0.035, 0.012)));
                horns.push((Add, x.s(0.42, -0.62, 0.7, -0.74, 0.03, 0.01)));
                horns.push((Add, x.s(0.36, -0.52, 0.3, -0.84, 0.03, 0.01)));
            }
            (
                parts![
                    pt(SPIRIT.thin(0.05), horns),
                    pt(SPIRIT, vec![
                        (Add, P::Poly(vec![(-0.24, -0.3), (0.24, -0.3), (0.3, -0.06), (0.14, 0.56), (0.0, 0.66), (-0.14, 0.56), (-0.3, -0.06)])),
                        (Add, P::Ellipse((-0.36, -0.14), (0.16, 0.07), -20.0)),
                        (Add, P::Ellipse((0.36, -0.14), (0.16, 0.07), 20.0)),
                    ]),
                    pt(DARK, vec![(Add, P::Circle((-0.12, -0.04), 0.045)), (Add, P::Circle((0.12, -0.04), 0.045)), (Add, P::Circle((0.0, 0.58), 0.05))]).flat(),
                ],
                H_SPIRIT,
                Bg::Plain,
            )
        }
        DeathMark => (
            parts![
                Part::one(SHADOW.thin(0.04), P::Arc((0.0, 0.0), 0.54, 0.055, 0.055, 0.0, 360.0)),
                Part::one(SHADOW.thin(0.03), P::Arc((0.0, 0.0), 0.28, 0.035, 0.035, 0.0, 360.0)),
                pt(SHADOW.thin(0.03), vec![
                    (Add, P::Seg((-0.84, 0.0), (-0.36, 0.0), 0.0, 0.05)),
                    (Add, P::Seg((0.84, 0.0), (0.36, 0.0), 0.0, 0.05)),
                    (Add, P::Seg((0.0, -0.84), (0.0, -0.36), 0.0, 0.05)),
                    (Add, P::Seg((0.0, 0.84), (0.0, 0.36), 0.0, 0.05)),
                ]),
                skull(Xf::at(0.0, 0.0, 0.0, 0.2), BONE),
                pt(BLOODL.thin(0.02), vec![(Add, P::Seg((-0.42, -0.42), (-0.3, -0.3), 0.03, 0.03)), (Add, P::Seg((0.42, 0.42), (0.3, 0.3), 0.03, 0.03)), (Add, P::Seg((0.42, -0.42), (0.3, -0.3), 0.03, 0.03)), (Add, P::Seg((-0.42, 0.42), (-0.3, 0.3), 0.03, 0.03))]),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        ShadowArrow => {
            let shade = Mat::solid([0.62, 0.48, 0.78], [0.24, 0.14, 0.34], [0.05, 0.02, 0.09], 0.05, 0.6);
            (
                parts![
                    pt(SHADOW.thin(0.05), I.chain(&[(-0.2, 0.2, 0.1), (-0.42, 0.34, 0.08), (-0.54, 0.56, 0.05), (-0.72, 0.6, 0.0)])),
                    pt(SHADOW.thin(0.04), I.chain(&[(-0.1, 0.3, 0.06), (-0.22, 0.56, 0.05), (-0.46, 0.74, 0.0)])),
                    pt(SHADOW.thin(0.04), I.chain(&[(-0.3, 0.1, 0.06), (-0.56, 0.16, 0.05), (-0.74, 0.38, 0.0)])),
                    arrow(Xf::at(0.06, -0.04, 45.0, 0.84), shade, shade),
                    Part::one(SHADOW.thin(0.03), P::Poly(vec![(0.65, -0.65), (0.42, -0.58), (0.58, -0.42)])),
                ],
                H_SHAD,
                Bg::Plain,
            )
        }
        Nightfall => (
            parts![
                pt(MOON, vec![(Add, P::Circle((0.02, -0.12), 0.52)), (Sub, P::Circle((0.28, -0.3), 0.46))]),
                spark(0.46, -0.04, 0.14, MOON),
                spark(0.56, -0.56, 0.1, MOON),
                spark(0.22, 0.24, 0.08, MOON),
                cloud(Xf::at(-0.02, 0.6, 0.0, 0.62), DARK),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        // ------------------------------------------------ shaman
        FlameShock => (
            parts![
                pt(FIRE.thin(0.04), vec![(Add, P::Ellipse((0.0, 0.58), (0.66, 0.18), 0.0)), (Sub, P::Ellipse((0.0, 0.58), (0.54, 0.11), 0.0))]),
                pt(FIRE.thin(0.03), vec![(Add, P::Ellipse((0.0, 0.56), (0.76, 0.24), 0.0)), (Sub, P::Ellipse((0.0, 0.56), (0.7, 0.2), 0.0))]),
                flame(Xf::at(0.0, -0.14, 0.0, 0.66), FIRE, FIRE_CORE),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        SearingTotem => (parts![flame(Xf::at(0.0, -0.58, 0.0, 0.42), FIRE, FIRE_CORE), totem(Xf::at(0.0, 0.16, 0.0, 0.72), WOOD)], H_FIRE, Bg::Plain),
        ChainLightning => {
            let zig = |a: V, b: V, seed: u32| -> Vec<(Op, P)> {
                let n = 6;
                let mut pts = vec![(a.0, a.1, 0.035)];
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    let j = crate::util::hash2(i as i32, seed as i32, 77) - 0.5;
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    pts.push((a.0 + dx * t - dy * j * 0.3, a.1 + dy * t + dx * j * 0.3, 0.035));
                }
                pts.push((b.0, b.1, 0.02));
                I.chain(&pts)
            };
            let (p0, p1, p2) = ((-0.52, 0.46), (0.04, -0.56), (0.54, 0.36));
            (
                parts![
                    pt(SPARK.thin(0.03), zig(p0, p1, 1)),
                    pt(SPARK.thin(0.03), zig(p1, p2, 2)),
                    dot(p0.0, p0.1, 0.15, SPARK),
                    dot(p1.0, p1.1, 0.17, SPARK),
                    dot(p2.0, p2.1, 0.15, SPARK),
                ],
                H_STORM,
                Bg::Plain,
            )
        }
        EarthbindTotem => (
            parts![
                pt(EARTHL, vec![(Add, P::Ellipse((0.0, 0.6), (0.76, 0.22), 0.0)), (Sub, P::Ellipse((0.0, 0.6), (0.7, 0.18), 0.0))]),
                pt(EARTHL, vec![(Add, P::Ellipse((0.0, 0.62), (0.6, 0.16), 0.0)), (Sub, P::Ellipse((0.0, 0.62), (0.53, 0.12), 0.0))]),
                pt(STONE, vec![
                    (Add, P::Box((0.0, 0.16), (0.32, 0.46), 0.1, 0.0)),
                    (Add, P::Box((0.0, -0.36), (0.42, 0.1), 0.05, 0.0)),
                    (Sub, P::Ellipse((-0.13, 0.02), (0.08, 0.045), -10.0)),
                    (Sub, P::Ellipse((0.13, 0.02), (0.08, 0.045), 10.0)),
                    (Sub, P::Box((0.0, 0.26), (0.15, 0.05), 0.02, 0.0)),
                ]),
                pt(EARTH, vec![(Add, P::Box((0.0, 0.6), (0.4, 0.08), 0.04, 0.0))]),
                pt(STONE_DK, vec![(Add, P::Poly(vec![(-0.3, -0.46), (0.0, -0.74), (0.3, -0.46)]))]),
            ],
            [0.75, 0.55, 0.28],
            Bg::Rings,
        ),
        HealingWave => (
            parts![
                pt(WATER, vec![
                    (Add, P::Poly(vec![
                        (-0.74, 0.6), (-0.62, 0.22), (-0.3, -0.24), (0.1, -0.5), (0.48, -0.48), (0.72, -0.26), (0.66, 0.02), (0.48, -0.12), (0.3, -0.08),
                        (0.22, 0.1), (0.32, 0.3), (0.58, 0.42), (0.74, 0.6),
                    ])),
                ]),
                pt(FOAM, vec![(Add, P::Arc((0.44, -0.18), 0.26, 0.02, 0.07, 170.0, 360.0))]),
                dot(0.74, -0.42, 0.035, FOAM),
                dot(0.6, -0.6, 0.03, FOAM),
                spark(-0.42, -0.52, 0.2, NATURE),
            ],
            H_WATER,
            Bg::Plain,
        ),
        HealingStreamTotem => (
            parts![
                Part::one(FOAM.thin(0.03), P::Arc((-0.3, -0.44), 0.3, 0.015, 0.05, 190.0, 350.0)),
                Part::one(FOAM.thin(0.03), P::Arc((0.3, -0.44), 0.3, 0.05, 0.015, 190.0, 350.0)),
                totem(Xf::at(0.0, 0.24, 0.0, 0.68), WOOD),
                drop(Xf::at(0.0, -0.64, 0.0, 0.14), WATER),
                dot(-0.62, -0.3, 0.035, FOAM),
                dot(0.62, -0.3, 0.035, FOAM),
                dot(-0.56, -0.1, 0.025, FOAM),
                dot(0.56, -0.1, 0.025, FOAM),
            ],
            H_WATER,
            Bg::Plain,
        ),
        Thunderstorm => (
            parts![
                pt(FOAM.thin(0.02), vec![
                    (Add, P::Seg((-0.56, 0.24), (-0.66, 0.5), 0.015, 0.015)),
                    (Add, P::Seg((0.0, 0.3), (-0.1, 0.56), 0.015, 0.015)),
                    (Add, P::Seg((0.5, 0.26), (0.4, 0.52), 0.015, 0.015)),
                ]),
                bolt(Xf::at(-0.26, 0.4, 12.0, 0.36), SPARK),
                bolt(Xf::at(0.26, 0.46, -8.0, 0.3), SPARK),
                cloud(Xf::at(-0.02, -0.22, 0.0, 0.74), STORM),
            ],
            H_STORM,
            Bg::Plain,
        ),
        GhostWolf => (
            parts![
                pt(SPIRIT.thin(0.05), I.chain(&[(-0.4, 0.4, 0.08), (-0.62, 0.52, 0.06), (-0.84, 0.44, 0.0)])),
                pt(SPIRIT.thin(0.05), I.chain(&[(-0.42, 0.0, 0.08), (-0.66, 0.06, 0.06), (-0.88, -0.04, 0.0)])),
                wolf_side(Xf::at(0.08, 0.0, 0.0, 0.84), SPIRIT),
                dot(0.21, -0.12, 0.03, Mat::light([1.0, 1.0, 1.0], [0.9, 1.0, 1.0], [0.7, 1.0, 1.0], 0.02, 0.06)),
            ],
            H_SPIRIT,
            Bg::Plain,
        ),
        FireElemental => (
            parts![
                pt(FIRE.thin(0.1), vec![(Add, P::Seg((-0.26, 0.26), (-0.62, 0.0), 0.13, 0.06)), (Add, P::Seg((-0.62, 0.0), (-0.66, -0.26), 0.06, 0.0))]),
                pt(FIRE.thin(0.1), vec![(Add, P::Seg((0.26, 0.26), (0.62, 0.0), 0.13, 0.06)), (Add, P::Seg((0.62, 0.0), (0.66, -0.26), 0.06, 0.0))]),
                flame(Xf::at(0.0, 0.0, 0.0, 0.86), FIRE, FIRE_CORE),
                pt(DARK, vec![
                    (Add, P::Poly(vec![(-0.24, 0.04), (-0.06, 0.12), (-0.2, 0.18)])),
                    (Add, P::Poly(vec![(0.24, 0.04), (0.06, 0.12), (0.2, 0.18)])),
                    (Add, P::Arc((0.0, 0.14), 0.2, 0.025, 0.025, 30.0, 150.0)),
                ]),
            ],
            H_FIRE,
            Bg::Rays(10),
        ),
        LavaBurst => (
            parts![
                Part::one(FIRE, P::Poly(burst_pts((0.0, -0.36), &[0.46, 0.3, 0.52, 0.34, 0.44], 0.2, -36.0))),
                Part::one(FIRE_CORE, P::Circle((0.0, -0.22), 0.16)),
                pt(STONE_DK, vec![(Add, P::Poly(vec![(-0.74, 0.66), (-0.24, -0.16), (0.24, -0.16), (0.74, 0.66)]))]),
                pt(LAVA, vec![
                    (Add, P::Box((0.0, -0.16), (0.24, 0.04), 0.02, 0.0)),
                    (Add, P::Seg((-0.14, -0.14), (-0.3, 0.3), 0.04, 0.02)),
                    (Add, P::Seg((-0.3, 0.3), (-0.26, 0.62), 0.02, 0.01)),
                    (Add, P::Seg((0.1, -0.14), (0.24, 0.2), 0.035, 0.015)),
                ]),
                dot(-0.5, -0.62, 0.06, LAVA),
                dot(0.56, -0.56, 0.05, LAVA),
                dot(0.3, -0.8, 0.04, LAVA),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        Stormstrike => {
            let x = Xf::at(-0.08, 0.08, 35.0, 0.8);
            (
                parts![
                    Part::one(WOOD, x.s(0.0, 0.92, 0.0, -0.44, 0.06, 0.055)),
                    Part::one(LEATHER, x.b(0.0, 0.7, 0.075, 0.14, 0.03, 0.0)),
                    Part::one(STEEL, x.b(0.0, -0.62, 0.44, 0.24, 0.06, 0.0)),
                    pt(GOLD, vec![(Add, x.b(-0.28, -0.62, 0.04, 0.25, 0.01, 0.0)), (Add, x.b(0.28, -0.62, 0.04, 0.25, 0.01, 0.0))]),
                    bolt(Xf::at(0.5, 0.24, 25.0, 0.34), SPARK),
                    bolt(Xf::at(-0.52, -0.5, -20.0, 0.22), SPARK),
                    spark(0.0, -0.84, 0.14, SPARK),
                ],
                H_STORM,
                Bg::Plain,
            )
        }
        Riptide => (
            parts![
                drop(Xf::at(0.0, 0.02, 0.0, 0.84), WATER),
                Part::one(FOAM.thin(0.03), P::Arc((0.0, 0.26), 0.28, 0.06, 0.008, 160.0, 470.0)),
                Part::one(FOAM.thin(0.02), P::Arc((0.0, 0.26), 0.12, 0.035, 0.008, 160.0, 420.0)),
            ],
            H_WATER,
            Bg::Plain,
        ),
        StormTotem => {
            let wing: [V; 8] = [(-0.14, -0.42), (-0.6, -0.78), (-0.56, -0.58), (-0.82, -0.6), (-0.6, -0.42), (-0.8, -0.34), (-0.5, -0.24), (-0.14, -0.2)];
            let right: Vec<V> = wing.iter().map(|&(x, y)| (-x, y)).collect();
            (
                parts![
                    totem(Xf::at(0.0, 0.28, 0.0, 0.62), WOOD),
                    pt(BLUE, vec![(Add, P::Poly(wing.to_vec())), (Add, P::Poly(right))]),
                    Part::one(GOLD, P::Poly(vec![(-0.12, -0.12), (0.12, -0.12), (0.0, 0.04)])),
                    bolt(Xf::at(0.0, -0.66, 0.0, 0.2), SPARK),
                ],
                H_STORM,
                Bg::Plain,
            )
        }
        BallLightning => {
            let mut v = vec![Part::one(SPARK.thin(0.03), P::Arc((0.0, 0.0), 0.62, 0.03, 0.03, 0.0, 360.0))];
            for k in 0..7 {
                let a = k as f32 * 51.4 + 10.0;
                let x = Xf::at(0.0, 0.0, a, 1.0);
                v.push(pt(SPARK.thin(0.025), x.chain(&[(0.0, -0.34, 0.035), (0.08, -0.5, 0.03), (-0.04, -0.62, 0.025), (0.05, -0.8, 0.0)])));
            }
            v.push(Part::one(SPARK.thin(0.2).glow(0.3), P::Circle((0.0, 0.0), 0.36)));
            v.push(dot(0.0, 0.0, 0.14, Mat::light([1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [0.85, 0.92, 1.0], 0.1, 0.0)));
            (v, H_STORM, Bg::Plain)
        }
        ThunderCrown => {
            let mut v = Vec::new();
            for (bx, s, a) in [(-0.46f32, 0.24f32, -14.0f32), (-0.23, 0.3, -6.0), (0.0, 0.38, 0.0), (0.23, 0.3, 6.0), (0.46, 0.24, 14.0)] {
                v.push(bolt(Xf::at(bx, 0.2 - s, a, s), SPARK));
            }
            v.push(pt(GOLD, vec![(Add, P::Box((0.0, 0.34), (0.6, 0.15), 0.05, 0.0)), (Add, P::Box((0.0, 0.18), (0.54, 0.04), 0.02, 0.0))]));
            v.push(pt(BLUE, vec![(Add, P::Circle((0.0, 0.35), 0.08)), (Add, P::Circle((-0.34, 0.36), 0.06)), (Add, P::Circle((0.34, 0.36), 0.06))]).flat());
            (v, H_STORM, Bg::Rays(12))
        }
        AncestorSpirit => (
            parts![
                pt(HOLY.thin(0.24), vec![
                    (Add, P::Circle((0.0, -0.36), 0.3)),
                    (Blend(0.1), P::Poly(vec![(-0.3, -0.32), (0.3, -0.32), (0.5, 0.46), (0.3, 0.38), (0.15, 0.66), (0.0, 0.46), (-0.15, 0.68), (-0.32, 0.38), (-0.52, 0.48)])),
                    (Blend(0.08), P::Seg((-0.3, -0.02), (-0.66, 0.16), 0.08, 0.03)),
                    (Blend(0.08), P::Seg((0.3, -0.02), (0.66, 0.16), 0.08, 0.03)),
                ]),
                pt(DARK, vec![(Add, P::Ellipse((-0.11, -0.36), (0.06, 0.08), 0.0)), (Add, P::Ellipse((0.11, -0.36), (0.06, 0.08), 0.0))]).flat(),
            ],
            H_HOLY,
            Bg::Rays(8),
        ),
        AncestralWard => (
            parts![
                Part::one(HOLY.thin(0.03), P::Arc((0.0, 0.0), 0.82, 0.03, 0.03, 0.0, 360.0)),
                pt(HOLY.thin(0.06), vec![(Add, P::Poly(vec![(-0.68, -0.5), (0.68, -0.5), (0.0, 0.76)])), (Sub, P::Poly(vec![(-0.44, -0.36), (0.44, -0.36), (0.0, 0.46)]))]),
                pt(HOLY.thin(0.03), vec![
                    (Add, P::Seg((0.0, -0.26), (0.0, 0.28), 0.045, 0.04)),
                    (Add, P::Seg((0.0, -0.1), (-0.17, -0.24), 0.035, 0.03)),
                    (Add, P::Seg((0.0, -0.1), (0.17, -0.24), 0.035, 0.03)),
                    (Add, P::Seg((0.0, 0.08), (-0.12, 0.18), 0.03, 0.025)),
                ]),
            ],
            H_HOLY,
            Bg::Plain,
        ),
        AncestralTide => {
            let wave = |y: f32, amp: f32, w: f32| -> Vec<(Op, P)> {
                let pts: Vec<(f32, f32, f32)> = (0..=10)
                    .map(|i| {
                        let t = i as f32 / 10.0;
                        let x = -0.78 + 1.56 * t;
                        (x, y + (t * std::f32::consts::TAU * 1.5).sin() * amp, w * (0.5 + 0.5 * (std::f32::consts::PI * t).sin()))
                    })
                    .collect();
                I.chain(&pts)
            };
            (
                parts![
                    pt(HOLY.thin(0.04), wave(0.16, 0.08, 0.06)),
                    pt(HOLY.thin(0.04), wave(0.4, 0.07, 0.055)),
                    pt(HOLY.thin(0.03), wave(0.62, 0.05, 0.045)),
                    pt(HOLY.thin(0.03), I.chain(&[(0.0, -0.3, 0.12), (-0.08, -0.06, 0.06), (0.04, 0.06, 0.0)])),
                    Part::one(HOLY.thin(0.16).glow(0.3), P::Circle((0.0, -0.42), 0.2)),
                ],
                H_HOLY,
                Bg::Plain,
            )
        }
        // ------------------------------------------------ druid
        Wrath => (
            parts![
                Part::one(NATURE.thin(0.1), P::Seg((-0.7, 0.7), (0.08, -0.08), 0.0, 0.2)),
                leaf(Xf::at(0.24, -0.24, 45.0, 0.5), NATURE.thin(0.14), Mat::light([1.0, 1.0, 1.0], [0.95, 1.0, 0.8], [0.7, 1.0, 0.5], 0.02, 0.0)),
                spark(0.52, -0.56, 0.16, NATURE),
                leaf(Xf::at(-0.46, 0.18, -30.0, 0.12), LEAF, LEAF_DK),
                leaf(Xf::at(-0.2, 0.54, 60.0, 0.1), LEAF, LEAF_DK),
            ],
            H_NAT,
            Bg::Plain,
        ),
        Moonfire => (
            parts![
                pt(MOON.thin(0.04), vec![(Add, P::Ellipse((0.0, 0.66), (0.52, 0.14), 0.0)), (Sub, P::Ellipse((0.0, 0.66), (0.4, 0.08), 0.0))]),
                Part::one(MOON.thin(0.14), P::Seg((0.0, -0.1), (0.0, 0.66), 0.12, 0.24)),
                pt(MOON, vec![(Add, P::Circle((0.0, -0.38), 0.4)), (Sub, P::Circle((0.2, -0.52), 0.36))]),
                spark(0.44, -0.2, 0.12, MOON),
            ],
            [0.56, 0.62, 1.0],
            Bg::Plain,
        ),
        Maul => (paw(Xf::at(0.0, 0.08, -12.0, 0.8), FUR, Some(BONE)), H_PHYS, Bg::Plain),
        Shred => {
            let talon = [(0.0, 0.64, 0.13), (0.02, 0.06, 0.11), (-0.08, -0.42, 0.065), (-0.3, -0.7, 0.0)];
            (
                parts![
                    slash((-0.8, 0.5), (0.3, -0.2), 0.06, BLOODL),
                    pt(BONE, Xf::at(-0.4, 0.14, -24.0, 0.74).chain(&talon)),
                    pt(BONE, Xf::at(0.02, 0.04, 0.0, 0.86).chain(&talon)),
                    pt(BONE, Xf::at(0.42, 0.14, 24.0, 0.74).chain(&talon)),
                    Part::one(FUR_DK, P::Box((0.0, 0.66), (0.62, 0.14), 0.12, 0.0)),
                ],
                H_PHYS,
                Bg::Plain,
            )
        }
        Entangle => {
            let vine = |ph: f32| -> Vec<(f32, f32, f32)> {
                (0..=10)
                    .map(|i| {
                        let t = i as f32 / 10.0;
                        (0.32 * (t * std::f32::consts::TAU * 1.1 + ph).sin(), 0.8 - 1.56 * t, 0.085 - 0.06 * t)
                    })
                    .collect()
            };
            (
                parts![
                    Part::one(EARTH, P::Ellipse((0.0, 0.78), (0.6, 0.14), 0.0)),
                    pt(VINE, I.chain(&vine(0.0))),
                    pt(BARK, I.chain(&vine(std::f32::consts::PI))),
                    leaf(Xf::at(0.34, -0.5, 40.0, 0.18), LEAF, LEAF_DK),
                    leaf(Xf::at(-0.36, -0.2, -50.0, 0.16), LEAF, LEAF_DK),
                    leaf(Xf::at(0.38, 0.22, 70.0, 0.14), LEAF, LEAF_DK),
                ],
                H_NAT,
                Bg::Plain,
            )
        }
        Swipe => (
            parts![
                Part::one(CLAW, P::Arc((-0.06, 0.12), 0.62, 0.0, 0.16, 160.0, 330.0)),
                Part::one(CLAW.thin(0.03), P::Arc((-0.06, 0.12), 0.4, 0.0, 0.05, 185.0, 320.0)),
                paw(Xf::at(0.5, -0.24, 60.0, 0.3), FUR, Some(BONE)),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        Starfire => (
            parts![
                Part::one(ARCANE, P::Seg((0.66, -0.62), (-0.16, 0.18), 0.02, 0.34)),
                Part::one(FIRE.thin(0.12), P::Seg((0.5, -0.48), (-0.16, 0.18), 0.0, 0.2)),
                Part::one(STAR.thin(0.16), P::Poly(star_pts((-0.22, 0.22), 0.46, 0.2, 5, -10.0))),
                spark(0.3, 0.42, 0.12, STAR),
            ],
            H_ARC,
            Bg::Plain,
        ),
        Barkskin => (
            parts![
                Part::one(BARK, P::Poly(HEATER.iter().map(|&(x, y)| (x * 0.72, y * 0.82 + 0.06)).collect())),
                pt(WOOD_DK, vec![
                    (Add, P::Seg((-0.22, -0.46), (-0.18, 0.5), 0.022, 0.012)),
                    (Add, P::Seg((0.0, -0.48), (0.04, 0.66), 0.022, 0.012)),
                    (Add, P::Seg((0.22, -0.46), (0.2, 0.36), 0.022, 0.012)),
                    (Add, P::Ellipse((-0.2, 0.0), (0.06, 0.1), 0.0)),
                ]).flat(),
                leaf(Xf::at(-0.4, -0.58, -40.0, 0.26), LEAF, LEAF_DK),
                leaf(Xf::at(-0.16, -0.66, 10.0, 0.2), LEAF, LEAF_DK),
            ],
            H_NAT,
            Bg::Plain,
        ),
        ForceOfNature => {
            let mut v = Vec::new();
            for k in 0..7 {
                let a = -90.0 + (k as f32 - 3.0) * 26.0;
                let (s, c) = a.to_radians().sin_cos();
                v.extend(leaf(Xf::at(c * 0.52, -0.06 + s * 0.52, a + 90.0, 0.24), LEAF, LEAF_DK));
            }
            v.extend(parts![
                pt(BARK, vec![(Add, P::Seg((-0.3, 0.1), (-0.72, -0.08), 0.06, 0.02)), (Add, P::Seg((0.3, 0.1), (0.72, -0.08), 0.06, 0.02))]),
                Part::one(BARK, P::Ellipse((0.0, 0.14), (0.4, 0.56), 0.0)),
                pt(WOOD_DK, vec![
                    (Add, P::Seg((-0.28, -0.08), (-0.06, 0.0), 0.04, 0.025)),
                    (Add, P::Seg((0.28, -0.08), (0.06, 0.0), 0.04, 0.025)),
                    (Add, P::Ellipse((0.0, 0.42), (0.14, 0.06), 0.0)),
                    (Add, P::Seg((0.0, 0.1), (0.0, 0.26), 0.035, 0.02)),
                ]).flat(),
                pt(NATURE.thin(0.03), vec![(Add, P::Circle((-0.15, 0.08), 0.06)), (Add, P::Circle((0.15, 0.08), 0.06))]),
            ]);
            (v, H_NAT, Bg::Plain)
        }
        Growl => (
            parts![
                Part::one(FUR_DK, P::Ellipse((0.0, 0.04), (0.78, 0.42), 0.0)),
                pt(CLAW.thin(0.05), vec![(Add, P::Ellipse((-0.32, 0.08), (0.24, 0.11), 16.0)), (Add, P::Ellipse((0.32, 0.08), (0.24, 0.11), -16.0))]),
                pt(DARK, vec![(Add, P::Ellipse((-0.31, 0.09), (0.035, 0.09), 0.0)), (Add, P::Ellipse((0.31, 0.09), (0.035, 0.09), 0.0))]),
                pt(FUR, vec![(Add, P::Seg((-0.62, -0.2), (-0.1, -0.04), 0.06, 0.04)), (Add, P::Seg((0.62, -0.2), (0.1, -0.04), 0.06, 0.04))]),
                Part::one(SHOCK.thin(0.03), P::Arc((0.0, 0.04), 0.82, 0.04, 0.04, 160.0, 200.0)),
                Part::one(SHOCK.thin(0.03), P::Arc((0.0, 0.04), 0.82, 0.04, 0.04, -20.0, 20.0)),
            ],
            [1.0, 0.52, 0.2],
            Bg::Plain,
        ),
        FrenziedRegeneration => (
            parts![
                Part::one(NATURE.thin(0.04), P::Arc((0.0, 0.04), 0.74, 0.05, 0.05, -60.0, 230.0)),
                Part::one(NATURE, P::Poly(vec![(-0.58, -0.52), (-0.38, -0.74), (-0.7, -0.76)])),
                heart(Xf::at(0.0, 0.04, 0.0, 0.58), BLOOD),
                pt(Mat::solid([0.5, 0.05, 0.08], [0.32, 0.02, 0.05], [0.12, 0.0, 0.02], 0.02, 0.0), vec![
                    (Add, P::Seg((-0.26, -0.24), (0.0, 0.24), 0.022, 0.012)),
                    (Add, P::Seg((-0.08, -0.3), (0.16, 0.12), 0.022, 0.012)),
                    (Add, P::Seg((0.1, -0.3), (0.3, 0.0), 0.022, 0.012)),
                ]).flat(),
            ],
            H_NAT,
            Bg::Plain,
        ),
        FeralCharge => (
            parts![
                Part::one(WIND, P::Seg((-0.9, -0.2), (-0.5, -0.2), 0.0, 0.04)),
                Part::one(WIND, P::Seg((-0.84, 0.16), (-0.5, 0.16), 0.0, 0.04)),
                pt(FUR, vec![
                    (Add, P::Ellipse((0.0, 0.0), (0.46, 0.2), -8.0)),
                    (Blend(0.08), P::Circle((0.5, -0.16), 0.18)),
                    (Add, P::Poly(vec![(0.4, -0.28), (0.46, -0.46), (0.56, -0.3)])),
                    (Blend(0.04), P::Ellipse((0.68, -0.1), (0.12, 0.08), 10.0)),
                    (Blend(0.05), P::Seg((0.3, 0.06), (0.84, 0.26), 0.08, 0.05)),
                    (Blend(0.05), P::Seg((0.2, 0.1), (0.7, 0.4), 0.07, 0.04)),
                    (Blend(0.05), P::Seg((-0.32, 0.08), (-0.78, 0.36), 0.09, 0.05)),
                    (Blend(0.05), P::Seg((-0.24, 0.12), (-0.6, 0.5), 0.08, 0.04)),
                    (Blend(0.04), P::Arc((-0.6, -0.2), 0.24, 0.05, 0.02, 0.0, 200.0)),
                ]),
                pt(DARK, vec![(Add, P::Circle((0.56, -0.18), 0.03))]).flat(),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        Dash => {
            let mut v = vec![
                Part::one(WIND, P::Seg((-0.8, 0.1), (-0.4, -0.2), 0.0, 0.025)),
                Part::one(WIND, P::Seg((-0.4, 0.8), (0.0, 0.5), 0.0, 0.025)),
            ];
            for (i, (x, y, s)) in [(-0.56f32, 0.62f32, 0.17f32), (-0.18, 0.4, 0.2), (0.12, 0.04, 0.23), (0.5, -0.24, 0.27)].into_iter().enumerate() {
                let off = if i % 2 == 0 { -0.08 } else { 0.08 };
                v.extend(paw(Xf::at(x + off, y + off, 45.0, s), NATURE.thin(0.06), None));
            }
            (v, H_NAT, Bg::Plain)
        }
        LeaveForm => {
            let cloak = Mat::solid([0.62, 0.78, 0.46], [0.3, 0.44, 0.2], [0.08, 0.14, 0.06], 0.1, 0.2);
            let mut v = parts![
                Part::one(WOOD, P::Seg((0.5, 0.82), (0.52, -0.5), 0.05, 0.045)),
                leaf(Xf::at(0.42, -0.62, -30.0, 0.18), LEAF, LEAF_DK),
                leaf(Xf::at(0.64, -0.58, 30.0, 0.16), LEAF, LEAF_DK),
                pt(cloak, vec![
                    (Add, P::Poly(vec![(-0.6, 0.8), (-0.52, 0.3), (-0.22, 0.08), (0.18, 0.08), (0.42, 0.3), (0.46, 0.8)])),
                    (Blend(0.08), P::Circle((-0.06, -0.2), 0.32)),
                    (Add, P::Poly(vec![(-0.32, -0.36), (-0.06, -0.7), (0.2, -0.36)])),
                ]),
                Part::one(DARK, P::Ellipse((-0.06, -0.13), (0.19, 0.23), 0.0)).flat(),
                pt(NATURE.thin(0.02), vec![(Add, P::Circle((-0.13, -0.15), 0.035)), (Add, P::Circle((0.01, -0.15), 0.035))]),
                Part::one(cloak, P::Seg((0.3, 0.3), (0.5, 0.06), 0.08, 0.06)),
            ];
            for k in 0..5 {
                let a = -160.0 + k as f32 * 35.0;
                let (s, c) = a.to_radians().sin_cos();
                v.extend(leaf(Xf::at(-0.06 + c * 0.38, -0.22 + s * 0.38, a + 90.0, 0.14), LEAF, LEAF_DK));
            }
            (v, H_NAT, Bg::Plain)
        }
        Starsurge => (
            parts![
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, -0.1), 0.6, 0.02, 0.08, 20.0, 90.0)),
                Part::one(ARCANE.thin(0.04), P::Arc((0.0, -0.1), 0.6, 0.08, 0.02, 90.0, 160.0)),
                Part::one(ARCANE.thin(0.03), P::Arc((0.0, -0.1), 0.8, 0.015, 0.05, 40.0, 90.0)),
                Part::one(ARCANE.thin(0.03), P::Arc((0.0, -0.1), 0.8, 0.05, 0.015, 90.0, 140.0)),
                Part::one(STAR.thin(0.1).glow(0.3), P::Poly(star_pts((0.0, -0.12), 0.62, 0.15, 4, 0.0))),
                spark(-0.46, -0.52, 0.12, STAR),
                spark(0.5, -0.48, 0.1, STAR),
            ],
            H_ARC,
            Bg::Rays(8),
        ),
        FerociousBite => {
            let upper = vec![(Add, P::Arc((0.0, 0.3), 0.66, 0.11, 0.11, 205.0, 335.0))];
            let lower = vec![(Add, P::Arc((0.0, -0.3), 0.66, 0.11, 0.11, 25.0, 155.0))];
            let mut teeth = Vec::new();
            for k in 0..5 {
                let a = 220.0 + k as f32 * 25.0;
                let (s, c) = a.to_radians().sin_cos();
                let big = if k == 0 || k == 4 { 1.5 } else { 1.0 };
                let (px, py) = (c * 0.56, 0.3 + s * 0.56);
                teeth.push((Add, P::Poly(vec![(px - s * 0.08 * big, py + c * 0.08 * big), (c * (0.56 - 0.2 * big), 0.3 + s * (0.56 - 0.2 * big)), (px + s * 0.08 * big, py - c * 0.08 * big)])));
                let a2 = 40.0 + k as f32 * 25.0;
                let (s2, c2) = a2.to_radians().sin_cos();
                let (qx, qy) = (c2 * 0.56, -0.3 + s2 * 0.56);
                teeth.push((Add, P::Poly(vec![(qx - s2 * 0.07 * big, qy + c2 * 0.07 * big), (c2 * (0.56 - 0.17 * big), -0.3 + s2 * (0.56 - 0.17 * big)), (qx + s2 * 0.07 * big, qy - c2 * 0.07 * big)])));
            }
            (parts![pt(BONE, teeth), pt(GUM, upper), pt(GUM, lower)], [0.92, 0.32, 0.2], Bg::Plain)
        }
        WildGrowth => (
            parts![
                Part::one(EARTH, P::Ellipse((0.0, 0.76), (0.5, 0.14), 0.0)),
                pt(VINE, I.chain(&[(0.0, 0.72, 0.07), (-0.1, 0.3, 0.06), (-0.34, -0.06, 0.045), (-0.52, -0.3, 0.03)])),
                pt(VINE, I.chain(&[(0.0, 0.72, 0.07), (0.04, 0.2, 0.06), (0.0, -0.3, 0.045), (0.04, -0.56, 0.03)])),
                pt(VINE, I.chain(&[(0.0, 0.72, 0.07), (0.12, 0.34, 0.06), (0.36, 0.0, 0.045), (0.56, -0.2, 0.03)])),
                leaf(Xf::at(-0.62, -0.42, -40.0, 0.2), LEAF, LEAF_DK),
                leaf(Xf::at(0.04, -0.72, 0.0, 0.22), LEAF, LEAF_DK),
                leaf(Xf::at(0.66, -0.32, 40.0, 0.2), LEAF, LEAF_DK),
                leaf(Xf::at(-0.3, 0.2, -70.0, 0.15), LEAF, LEAF_DK),
                leaf(Xf::at(0.3, 0.26, 70.0, 0.15), LEAF, LEAF_DK),
                spark(-0.2, -0.56, 0.1, NATURE),
                spark(0.3, -0.5, 0.08, NATURE),
            ],
            H_NAT,
            Bg::Rays(6),
        ),
        BloomGrove => {
            let mut v = tree(Xf::at(0.0, -0.02, 0.0, 0.86), LEAF);
            for (x, y) in [(-0.22f32, -0.6f32), (0.18, -0.42), (-0.4, -0.12), (0.4, -0.18), (0.0, -0.18), (-0.14, 0.06), (0.26, 0.06)] {
                v.push(pt(BLOSSOM, vec![(Add, P::Circle((x, y), 0.07))]).flat());
            }
            (v, [1.0, 0.62, 0.82], Bg::Plain)
        }
        Lifebloom => {
            let mut petals = Vec::new();
            for k in 0..5 {
                let a = k as f32 * 72.0 - 90.0;
                let (s, c) = a.to_radians().sin_cos();
                petals.push((Add, P::Ellipse((c * 0.3, -0.12 + s * 0.3), (0.26, 0.17), a)));
            }
            (
                parts![
                    Part::one(VINE, P::Seg((0.0, 0.2), (0.06, 0.86), 0.04, 0.035)),
                    leaf(Xf::at(-0.28, 0.58, -70.0, 0.24), LEAF, LEAF_DK),
                    leaf(Xf::at(0.34, 0.62, 70.0, 0.2), LEAF, LEAF_DK),
                    pt(BLOSSOM, petals),
                    Part::one(GOLD, P::Circle((0.0, -0.12), 0.14)),
                    spark(0.52, -0.6, 0.12, NATURE),
                ],
                H_NAT,
                Bg::Plain,
            )
        }
        GroveAwakening => (
            parts![
                Part::one(EARTH, P::Ellipse((0.0, 0.74), (0.58, 0.19), 0.0)),
                tree(Xf::at(-0.46, 0.2, 0.0, 0.42), LEAF),
                tree(Xf::at(0.46, 0.2, 0.0, 0.42), LEAF),
                tree(Xf::at(0.0, -0.04, 0.0, 0.56), LEAF),
                spark(-0.36, -0.56, 0.12, NATURE),
                spark(0.4, -0.5, 0.1, NATURE),
                spark(0.0, -0.84, 0.1, NATURE),
            ],
            H_NAT,
            Bg::Rays(10),
        ),
        PrimalRoar => (
            parts![
                Part::one(SHOCK.thin(0.03), P::Arc((0.0, 0.1), 0.82, 0.045, 0.045, 225.0, 315.0)),
                Part::one(SHOCK.thin(0.03), P::Arc((0.0, 0.1), 0.82, 0.04, 0.04, 140.0, 180.0)),
                Part::one(SHOCK.thin(0.03), P::Arc((0.0, 0.1), 0.82, 0.04, 0.04, 0.0, 40.0)),
                bear_front(Xf::at(0.0, 0.04, 0.0, 0.78), FUR, Mat::solid([1.0, 0.86, 0.66], [0.8, 0.6, 0.4], [0.34, 0.2, 0.1], 0.06, 0.1), DARK),
                Part::one(DARK, P::Ellipse((0.0, 0.34), (0.16, 0.12), 0.0)),
                pt(BONE, vec![(Add, P::Poly(vec![(-0.12, 0.24), (-0.06, 0.24), (-0.09, 0.34)])), (Add, P::Poly(vec![(0.12, 0.24), (0.06, 0.24), (0.09, 0.34)]))]),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        Pounce => (
            parts![
                slash((-0.62, -0.62), (0.3, 0.7), 0.08, CLAW),
                slash((-0.3, -0.7), (0.6, 0.6), 0.09, CLAW),
                slash((0.04, -0.72), (0.78, 0.34), 0.08, CLAW),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        PackCall => (
            parts![
                Part::one(MOON, P::Circle((0.52, -0.54), 0.2)),
                Part::one(SHOCK.thin(0.03), P::Arc((0.3, -0.28), 0.22, 0.03, 0.03, 225.0, 315.0)),
                Part::one(SHOCK.thin(0.03), P::Arc((0.3, -0.28), 0.36, 0.025, 0.025, 235.0, 305.0)),
                wolf_howl(Xf::at(-0.2, 0.22, -44.0, 0.7), FUR_GREY),
            ],
            [0.62, 0.7, 1.0],
            Bg::Plain,
        ),
        // ------------------------------------------------ necromancer
        ShadowBolt => (
            parts![
                pt(SHADOW.thin(0.06), I.chain(&[(0.2, -0.2, 0.2), (-0.12, 0.12, 0.13), (-0.4, 0.3, 0.08), (-0.76, 0.58, 0.0)])),
                pt(SHADOW.thin(0.04), I.chain(&[(0.1, -0.06, 0.1), (-0.22, 0.42, 0.06), (-0.5, 0.74, 0.0)])),
                pt(SHADOW.thin(0.04), I.chain(&[(0.06, -0.2, 0.1), (-0.4, -0.06, 0.06), (-0.7, 0.16, 0.0)])),
                Part::one(SHADOW.thin(0.12).glow(0.3), P::Circle((0.28, -0.28), 0.3)),
                Part::one(DARK, P::Circle((0.28, -0.28), 0.15)),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        Corruption => {
            let t1 = [(-0.34, 0.78, 0.12), (-0.5, 0.4, 0.1), (-0.3, 0.0, 0.08), (-0.46, -0.36, 0.05), (-0.3, -0.6, 0.03), (-0.14, -0.5, 0.0)];
            let t2 = [(0.04, 0.8, 0.13), (0.14, 0.3, 0.11), (-0.04, -0.14, 0.08), (0.12, -0.56, 0.05), (0.02, -0.82, 0.0)];
            let t3 = [(0.4, 0.76, 0.12), (0.56, 0.42, 0.09), (0.4, 0.06, 0.07), (0.58, -0.24, 0.04), (0.48, -0.44, 0.0)];
            let tend = Mat::solid([0.62, 0.42, 0.76], [0.26, 0.12, 0.38], [0.05, 0.02, 0.1], 0.08, 0.5);
            let rim = Mat::light([1.0, 0.86, 1.0], [0.78, 0.4, 1.0], [0.3, 0.08, 0.55], 0.1, 0.3);
            // (the sickness in them: a thread of poison green down each, so they read against the violet)
            let core = |t: &[(f32, f32, f32)]| -> Vec<(Op, P)> { I.chain(&t.iter().map(|&(x, y, r)| (x, y, r * 0.38)).collect::<Vec<_>>()) };
            (
                parts![
                    pt(rim, I.chain(&t1)).grown(0.03),
                    pt(rim, I.chain(&t2)).grown(0.03),
                    pt(rim, I.chain(&t3)).grown(0.03),
                    pt(tend, I.chain(&t1)),
                    pt(tend, I.chain(&t2)),
                    pt(tend, I.chain(&t3)),
                    pt(POISON.thin(0.02), core(&t1)),
                    pt(POISON.thin(0.02), core(&t2)),
                    pt(POISON.thin(0.02), core(&t3)),
                    drop(Xf::at(-0.2, 0.3, 180.0, 0.07), POISON),
                    drop(Xf::at(0.3, -0.1, 180.0, 0.06), POISON),
                ],
                [0.62, 0.3, 0.95],
                Bg::Plain,
            )
        }
        RaiseSkeleton => {
            let fingers = [((-0.2f32, 0.2f32), (-0.36f32, -0.16f32), (-0.48f32, -0.5f32)), ((-0.07, 0.16), (-0.13, -0.28), (-0.18, -0.66)), ((0.07, 0.16), (0.12, -0.28), (0.16, -0.68)), ((0.2, 0.2), (0.33, -0.14), (0.44, -0.48))];
            let mut f = Vec::new();
            for (a, b, c) in fingers {
                f.push((Add, P::Seg(a, b, 0.068, 0.058)));
                f.push((Add, P::Seg(b, c, 0.056, 0.04)));
                f.push((Add, P::Circle(b, 0.072)));
            }
            f.push((Add, P::Seg((0.2, 0.32), (0.44, 0.14), 0.068, 0.056)));
            f.push((Add, P::Seg((0.44, 0.14), (0.6, -0.06), 0.056, 0.04)));
            (
                parts![
                    Part::one(GHOST.glow(0.3), P::Ellipse((0.0, 0.0), (0.42, 0.62), 0.0)).grown(-0.2),
                    pt(BONE, f),
                    pt(BONE, vec![(Add, P::Box((0.0, 0.34), (0.27, 0.19), 0.08, 0.0)), (Add, P::Seg((-0.09, 0.5), (-0.09, 0.8), 0.065, 0.065)), (Add, P::Seg((0.09, 0.5), (0.09, 0.8), 0.065, 0.065))]),
                    pt(EARTH, vec![(Add, P::Ellipse((0.0, 0.74), (0.6, 0.17), 0.0)), (Add, P::Circle((-0.4, 0.64), 0.1)), (Add, P::Circle((0.34, 0.62), 0.08))]),
                ],
                H_SHAD,
                Bg::Plain,
            )
        }
        DrainLife => {
            let mut v = vec![Part::one(BLOODL.thin(0.04), P::Arc((0.6, 0.48), 0.92, 0.1, 0.02, 205.0, 268.0))];
            for (i, (x, y)) in [(-0.26f32, -0.2f32), (0.02, -0.4), (0.32, -0.5)].into_iter().enumerate() {
                v.push(drop(Xf::at(x, y, 60.0 + i as f32 * 15.0, 0.08), BLOOD));
            }
            v.push(heart(Xf::at(-0.3, 0.34, -10.0, 0.42), BLOOD));
            v.push(Part::one(SHADOW.thin(0.1).glow(0.26), P::Circle((0.56, -0.5), 0.18)));
            v.push(Part::one(DARK, P::Circle((0.56, -0.5), 0.08)));
            (v, H_SHAD, Bg::Plain)
        }
        BoneSpear => (
            parts![
                Part::one(GHOST.thin(0.05), P::Seg((-0.66, 0.66), (0.1, -0.1), 0.0, 0.12)),
                pt(BONE, vec![
                    (Add, P::Seg((-0.54, 0.54), (0.22, -0.22), 0.09, 0.08)),
                    (Blend(0.04), P::Circle((-0.62, 0.48), 0.12)),
                    (Blend(0.04), P::Circle((-0.48, 0.62), 0.12)),
                    (Add, P::Poly(vec![(0.08, -0.26), (0.28, -0.46), (0.66, -0.66), (0.46, -0.28), (0.26, -0.08)])),
                ]),
                pt(BONE, vec![(Add, P::Poly(vec![(0.06, -0.2), (-0.08, -0.38), (0.02, -0.14)])), (Add, P::Poly(vec![(0.2, -0.06), (0.38, 0.08), (0.14, -0.02)]))]),
            ],
            H_PHYS,
            Bg::Plain,
        ),
        Fear => (
            parts![
                Part::one(SHADOW.thin(0.2), P::Poly(burst_pts((0.0, -0.06), &[0.86, 0.66, 0.82, 0.62, 0.88, 0.64, 0.84, 0.6, 0.86, 0.66, 0.8, 0.62], 0.42, 0.0))),
                pt(BONE, {
                    let x = Xf::at(0.0, -0.1, 0.0, 0.66);
                    vec![
                        (Add, x.c(0.0, -0.14, 0.6)),
                        (Blend(0.1), x.b(0.0, 0.2, 0.36, 0.2, 0.1, 0.0)),
                        (Sub, x.e(-0.25, -0.02, 0.17, 0.2, -12.0)),
                        (Sub, x.e(0.25, -0.02, 0.17, 0.2, 12.0)),
                        (Sub, x.poly(&[(0.0, 0.16), (-0.08, 0.32), (0.08, 0.32)])),
                        (Sub, x.e(0.0, 0.48, 0.2, 0.22, 0.0)),
                        (Add, x.b(0.0, 0.84, 0.3, 0.12, 0.08, 0.0)),
                    ]
                }),
                pt(SHADOW.thin(0.02), vec![(Add, P::Circle((-0.165, -0.12), 0.05)), (Add, P::Circle((0.165, -0.12), 0.05))]),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        CorpseExplosion => {
            let mut v = vec![
                Part::one(GHOST, P::Poly(burst_pts((0.0, 0.04), &[0.7, 0.5, 0.66, 0.46, 0.72, 0.5, 0.64, 0.48, 0.7], 0.3, 12.0))),
                Part::one(SHADOW, P::Circle((0.0, 0.04), 0.2)),
            ];
            for (x, y, a) in [(-0.6f32, -0.5f32, 30.0f32), (0.62, -0.46, -40.0), (0.66, 0.44, 20.0), (-0.6, 0.5, -20.0), (0.0, -0.78, 90.0)] {
                v.push(bone(Xf::at(x, y, a, 0.2), BONE));
            }
            (v, H_SHAD, Bg::Plain)
        }
        BoneArmor => {
            let mut ribs = vec![(Add, P::Seg((0.0, -0.74), (0.0, 0.72), 0.055, 0.05)), (Add, P::Seg((-0.5, -0.66), (0.0, -0.58), 0.05, 0.04)), (Add, P::Seg((0.5, -0.66), (0.0, -0.58), 0.05, 0.04))];
            for (i, r) in [0.46f32, 0.5, 0.46, 0.38].into_iter().enumerate() {
                let y = -0.44 + i as f32 * 0.27;
                ribs.push((Add, P::Arc((0.0, y + r), r, 0.035, 0.06, 190.0, 270.0)));
                ribs.push((Add, P::Arc((0.0, y + r), r, 0.06, 0.035, 270.0, 350.0)));
            }
            (parts![Part::one(SHADOW.glow(0.3), P::Ellipse((0.0, 0.0), (0.4, 0.6), 0.0)).grown(-0.1), pt(BONE, ribs)], H_SHAD, Bg::Plain)
        }
        PlagueCloud => (
            parts![
                drop(Xf::at(-0.34, 0.52, 0.0, 0.1), POISON),
                drop(Xf::at(0.04, 0.66, 0.0, 0.12), POISON),
                drop(Xf::at(0.4, 0.5, 0.0, 0.09), POISON),
                pt(SICK, {
                    let x = Xf::at(-0.02, -0.08, 0.0, 0.8);
                    vec![
                        (Add, x.c(-0.42, 0.05, 0.3)),
                        (Blend(0.1), x.c(-0.08, -0.2, 0.42)),
                        (Blend(0.1), x.c(0.36, -0.06, 0.34)),
                        (Blend(0.1), x.c(0.62, 0.14, 0.22)),
                        (Blend(0.1), x.b(0.06, 0.2, 0.68, 0.16, 0.14, 0.0)),
                        (Sub, x.e(-0.2, -0.04, 0.1, 0.12, 0.0)),
                        (Sub, x.e(0.16, -0.04, 0.1, 0.12, 0.0)),
                        (Sub, x.poly(&[(-0.2, 0.2), (-0.1, 0.13), (0.0, 0.2), (0.1, 0.13), (0.2, 0.2), (0.1, 0.27), (0.0, 0.22), (-0.1, 0.27)])),
                    ]
                }),
            ],
            H_POISON,
            Bg::Plain,
        ),
        DeathPact => (
            parts![
                pt(PARCH, vec![(Add, P::Box((0.0, 0.0), (0.4, 0.56), 0.03, -8.0))]),
                pt(Mat::solid([0.96, 0.9, 0.74], [0.74, 0.62, 0.4], [0.3, 0.22, 0.1], 0.08, 0.2), vec![(Add, P::Ellipse((0.08, -0.56), (0.48, 0.1), -8.0)), (Add, P::Ellipse((-0.08, 0.56), (0.48, 0.1), -8.0))]),
                pt(DARK, (0..5).map(|i| {
                    let y = -0.34 + i as f32 * 0.14;
                    (Add, P::Seg((-0.26 + y * 0.14, y + 0.04), (0.2 + y * 0.14, y - 0.02), 0.014, 0.014))
                }).collect()).flat(),
                Part::one(BLOOD, P::Poly(star_pts((0.2, 0.34), 0.22, 0.17, 10, 0.0))),
                skull(Xf::at(0.2, 0.34, 0.0, 0.17), Mat::solid([0.6, 0.1, 0.12], [0.42, 0.04, 0.06], [0.2, 0.0, 0.02], 0.02, 0.0)).flat(),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        BoneGolem => {
            let mut horns = Vec::new();
            for m in [-1.0f32, 1.0] {
                let x = Xf { o: (0.0, 0.0), a: 0.0, s: 1.0, m };
                horns.extend(x.chain(&[(0.26, -0.3, 0.12), (0.54, -0.4, 0.09), (0.64, -0.6, 0.05), (0.5, -0.78, 0.0)]));
            }
            (
                parts![
                    pt(Mat::solid([0.7, 0.66, 0.6], [0.4, 0.36, 0.32], [0.12, 0.1, 0.1], 0.08, 0.4), horns),
                    skull(Xf::at(0.0, 0.1, 0.0, 0.68), BONE),
                    pt(GHOST.thin(0.03), vec![(Add, P::Circle((-0.17, 0.1), 0.06)), (Add, P::Circle((0.17, 0.1), 0.06))]),
                ],
                H_SHAD,
                Bg::Plain,
            )
        }
        SoulHarvest => (
            parts![
                pt(GHOST.thin(0.04), I.chain(&[(-0.5, 0.0, 0.07), (-0.62, 0.3, 0.05), (-0.5, 0.56, 0.0)])),
                pt(GHOST.thin(0.04), I.chain(&[(-0.2, 0.14, 0.06), (-0.28, 0.42, 0.04), (-0.16, 0.64, 0.0)])),
                Part::one(WOOD, P::Seg((-0.4, 0.84), (0.34, -0.62), 0.07, 0.06)),
                Part::one(STEEL, P::Arc((-0.1, 0.08), 0.68, 0.0, 0.2, 198.0, 300.0)),
                Part::one(STEEL_DK, P::Box((0.3, -0.56), (0.1, 0.12), 0.02, 28.0)),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        ArmyOfTheDead => (
            parts![
                Part::one(GHOST.thin(0.06).glow(0.3), P::Ellipse((0.0, 0.6), (0.66, 0.16), 0.0)),
                tombstone(Xf::at(-0.46, 0.08, -6.0, 0.56), STONE_DK),
                tombstone(Xf::at(0.46, 0.08, 6.0, 0.56), STONE_DK),
                tombstone(Xf::at(0.0, 0.12, 0.0, 0.74), STONE),
                Part::one(EARTH, P::Ellipse((0.0, 0.72), (0.66, 0.14), 0.0)),
                dot(-0.36, -0.56, 0.035, GHOST),
                dot(0.4, -0.5, 0.03, GHOST),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        BloodNova => {
            let mut v = vec![Part::one(BLOODL, P::Poly(star_pts((0.0, 0.0), 0.42, 0.16, 8, 22.5)))];
            for k in 0..8 {
                let a = k as f32 * 45.0;
                let (s, c) = (a - 90.0).to_radians().sin_cos();
                v.push(drop(Xf::at(c * 0.6, s * 0.6, a, 0.19), BLOOD));
            }
            v.push(Part::one(BLOOD, P::Circle((0.0, 0.0), 0.16)));
            (v, H_BLOOD, Bg::Rays(8))
        }
        BoneWall => {
            let mut spikes = Vec::new();
            for (x, h, w, lean) in [(-0.58f32, -0.24f32, 0.1f32, -0.06f32), (-0.3, -0.62, 0.13, -0.03), (0.0, -0.84, 0.15, 0.0), (0.3, -0.56, 0.13, 0.04), (0.58, -0.3, 0.1, 0.07)] {
                spikes.push((Add, P::Seg((x, 0.56), (x + lean, h), w, 0.0)));
            }
            (
                parts![
                    pt(BONE, spikes),
                    pt(STONE_DK, vec![(Add, P::Box((0.0, 0.62), (0.64, 0.1), 0.06, 0.0))]),
                    pt(GHOST.thin(0.02), vec![(Add, P::Circle((-0.3, 0.3), 0.03)), (Add, P::Circle((0.3, 0.32), 0.03))]),
                ],
                H_PHYS,
                Bg::Plain,
            )
        }
        BoneStorm => {
            let mut v = vec![
                Part::one(SHADOW.thin(0.04), P::Arc((0.0, 0.0), 0.36, 0.0, 0.06, 0.0, 300.0)),
                Part::one(SHADOW.thin(0.03), P::Arc((0.0, 0.0), 0.82, 0.0, 0.04, 100.0, 330.0)),
                dot(0.0, 0.0, 0.1, SHADOW),
            ];
            for k in 0..5 {
                let a = k as f32 * 72.0;
                let (s, c) = a.to_radians().sin_cos();
                v.push(bone(Xf::at(c * 0.58, s * 0.58, a + 90.0 + 25.0, 0.24), BONE));
            }
            (v, H_SHAD, Bg::Plain)
        }
        SoulCage => (
            parts![
                pt(SPIRIT.thin(0.14), vec![(Add, P::Circle((0.0, -0.02), 0.22)), (Blend(0.1), P::Seg((0.0, 0.1), (0.08, 0.5), 0.18, 0.0))]),
                pt(IRON, vec![
                    (Add, P::Arc((0.0, -0.14), 0.52, 0.045, 0.045, 180.0, 360.0)),
                    (Add, P::Seg((-0.52, -0.14), (-0.52, 0.62), 0.045, 0.045)),
                    (Add, P::Seg((-0.18, -0.64), (-0.18, 0.62), 0.04, 0.04)),
                    (Add, P::Seg((0.18, -0.64), (0.18, 0.62), 0.04, 0.04)),
                    (Add, P::Seg((0.52, -0.14), (0.52, 0.62), 0.045, 0.045)),
                    (Add, P::Box((0.0, 0.66), (0.6, 0.07), 0.03, 0.0)),
                    (Add, P::Box((0.0, 0.12), (0.56, 0.03), 0.01, 0.0)),
                ]),
                Part::one(IRON, P::Arc((0.0, -0.78), 0.1, 0.035, 0.035, 0.0, 360.0)),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        PlagueSeed => (
            parts![
                Part::one(SICK, P::Poly(star_pts((0.0, 0.02), 0.56, 0.4, 12, 0.0))),
                pt(POISON.thin(0.03), vec![(Add, P::Circle((-0.14, -0.12), 0.08)), (Add, P::Circle((0.18, 0.06), 0.07)), (Add, P::Circle((-0.04, 0.24), 0.06)), (Add, P::Circle((0.14, -0.24), 0.05))]),
                dot(-0.66, -0.4, 0.06, POISON),
                dot(0.66, -0.3, 0.05, POISON),
                dot(0.56, 0.56, 0.055, POISON),
                dot(-0.52, 0.6, 0.04, POISON),
            ],
            H_POISON,
            Bg::Plain,
        ),
        PlagueBurst => {
            let mut v = vec![pt(SICK, vec![(Add, P::Circle((0.0, 0.24), 0.46)), (Sub, P::Poly(vec![(-0.22, -0.3), (-0.12, -0.08), (0.0, -0.18), (0.12, -0.06), (0.24, -0.3)]))])];
            v.push(pt(Mat::solid([0.4, 0.5, 0.2], [0.24, 0.32, 0.1], [0.08, 0.12, 0.03], 0.03, 0.0), vec![(Add, P::Circle((-0.18, 0.36), 0.07)), (Add, P::Circle((0.2, 0.44), 0.05)), (Add, P::Circle((0.14, 0.16), 0.045))]).flat());
            for (k, l) in [0.0f32, 1.0, 2.0, 3.0, 4.0].into_iter().zip([0.36f32, 0.5, 0.58, 0.5, 0.36]) {
                let a = -150.0 + k * 30.0;
                let (s, c) = a.to_radians().sin_cos();
                v.push(Part::one(POISON.thin(0.04), P::Seg((c * 0.2, -0.06 + s * 0.2), (c * (0.2 + l), -0.06 + s * (0.2 + l)), 0.05, 0.0)));
                v.push(dot(c * (0.3 + l), -0.06 + s * (0.3 + l), 0.045, POISON));
            }
            (v, H_POISON, Bg::Plain)
        }
        GreatPlague => (
            parts![
                Part::one(POISON.thin(0.03), P::Arc((0.0, 0.0), 0.84, 0.03, 0.03, 0.0, 360.0)),
                Part::one(POISON.thin(0.06), P::Arc((0.0, -0.3), 0.3, 0.075, 0.075, 0.0, 360.0)),
                Part::one(POISON.thin(0.06), P::Arc((-0.27, 0.16), 0.3, 0.075, 0.075, 0.0, 360.0)),
                Part::one(POISON.thin(0.06), P::Arc((0.27, 0.16), 0.3, 0.075, 0.075, 0.0, 360.0)),
                Part::one(SICK, P::Circle((0.0, 0.0), 0.13)),
            ],
            H_POISON,
            Bg::Rings,
        ),
        // ------------------------------------------------ the classes' last abilities
        Shockwave => (
            parts![
                pt(EARTHL.thin(0.03), vec![
                    (Add, P::Seg((0.0, 0.56), (-0.62, 0.2), 0.05, 0.0)),
                    (Add, P::Seg((0.0, 0.56), (-0.36, -0.12), 0.045, 0.0)),
                    (Add, P::Seg((0.0, 0.56), (0.36, -0.12), 0.045, 0.0)),
                    (Add, P::Seg((0.0, 0.56), (0.62, 0.2), 0.05, 0.0)),
                ]),
                Part::one(EARTH, P::Box((0.0, 0.66), (0.66, 0.1), 0.05, 0.0)),
                sword(Xf::at(0.0, -0.02, 180.0, 0.66), STEEL),
                pt(STONE, vec![(Add, P::Poly(vec![(-0.66, -0.2), (-0.5, -0.34), (-0.44, -0.14)])), (Add, P::Poly(vec![(0.66, -0.2), (0.5, -0.36), (0.42, -0.16)])), (Add, P::Circle((-0.3, -0.5), 0.06)), (Add, P::Circle((0.32, -0.52), 0.05))]),
            ],
            H_PHYS,
            Bg::Rays(6),
        ),
        WarBanner => (
            parts![
                Part::one(WOOD, P::Seg((-0.44, 0.8), (-0.44, -0.72), 0.05, 0.05)),
                pt(RED, vec![(Add, P::Poly(vec![(-0.4, -0.7), (0.64, -0.62), (0.44, -0.32), (0.64, -0.02), (-0.4, -0.06)]))]),
                flame(Xf::at(0.08, -0.34, 0.0, 0.25), FIRE, FIRE_CORE),
                Part::one(GOLD, P::Circle((-0.44, -0.8), 0.08)),
                pt(GOLD, vec![(Add, P::Box((-0.44, 0.74), (0.14, 0.045), 0.02, 0.0))]),
            ],
            H_FIRE,
            Bg::Rays(10),
        ),
        FrostOrb => {
            let mut v = vec![Part::one(ICE, P::Circle((0.0, 0.0), 0.4)), Part::one(FROST.thin(0.03), P::Arc((0.0, 0.0), 0.58, 0.0, 0.05, 20.0, 300.0))];
            for k in 0..5 {
                let a = (k as f32 * 72.0 - 90.0).to_radians();
                let (s, c) = a.sin_cos();
                v.push(Part::one(ICE, P::Poly(vec![(c * 0.6, s * 0.6), (c * 0.7 - s * 0.06, s * 0.7 + c * 0.06), (c * 0.82, s * 0.82), (c * 0.7 + s * 0.06, s * 0.7 - c * 0.06)])));
            }
            v.push(spark(-0.12, -0.14, 0.18, FROST));
            (v, H_FROST, Bg::Rings)
        }
        FlameWall => (
            parts![
                Part::one(LAVA, P::Box((0.0, 0.62), (0.72, 0.08), 0.03, 0.0)),
                flame(Xf::at(-0.46, 0.16, 0.0, 0.4), FIRE, FIRE_CORE),
                flame(Xf::at(0.46, 0.16, 0.0, 0.4), FIRE, FIRE_CORE),
                flame(Xf::at(0.0, 0.06, 0.0, 0.54), FIRE, FIRE_CORE),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        Barrage => {
            let mut v = Vec::new();
            for (x, y) in [(-0.46, -0.16), (-0.12, -0.3), (0.22, -0.18), (0.5, -0.04), (-0.2, 0.22)] {
                v.extend(arrow(Xf::at(x, y, 200.0, 0.42), STEEL, FEATHER));
            }
            v.push(Part::one(EARTH, P::Box((0.0, 0.7), (0.6, 0.06), 0.03, 0.0)));
            (v, H_PHYS, Bg::Rays(8))
        }
        FalconStrike => (
            parts![
                Part::one(WIND.thin(0.03), P::Seg((-0.7, -0.58), (-0.2, -0.1), 0.0, 0.04)),
                Part::one(WIND.thin(0.03), P::Seg((-0.42, -0.72), (0.0, -0.3), 0.0, 0.035)),
                pt(FEATHER, vec![
                    (Add, P::Ellipse((0.1, 0.1), (0.14, 0.32), -35.0)),
                    (Add, P::Poly(vec![(0.0, 0.0), (-0.66, -0.18), (-0.5, 0.08), (-0.1, 0.18)])),
                    (Add, P::Poly(vec![(0.14, -0.06), (0.36, -0.62), (0.44, -0.4), (0.26, 0.04)])),
                    (Add, P::Circle((0.3, 0.36), 0.12)),
                ]),
                Part::one(GOLD, P::Poly(vec![(0.36, 0.42), (0.5, 0.56), (0.32, 0.5)])),
                dot(0.3, 0.34, 0.03, STAR),
            ],
            H_NAT,
            Bg::Rays(6),
        ),
        Earthquake => (
            parts![
                pt(EARTH, vec![(Add, P::Box((0.0, 0.42), (0.74, 0.22), 0.05, 0.0)), (Sub, P::Poly(vec![(-0.1, 0.2), (0.06, 0.4), (-0.04, 0.5), (0.1, 0.66), (-0.12, 0.5), (-0.02, 0.4)]))]),
                pt(STONE, vec![(Add, P::Poly(vec![(-0.5, -0.1), (-0.3, -0.28), (-0.2, -0.06)])), (Add, P::Poly(vec![(0.2, -0.3), (0.42, -0.44), (0.5, -0.18)])), (Add, P::Circle((0.0, -0.5), 0.08))]),
                Part::one(EARTHL.thin(0.02), P::Arc((0.0, 0.3), 0.66, 0.0, 0.03, 200.0, 340.0)),
            ],
            H_NAT,
            Bg::Rings,
        ),
        StoneTotem => (
            parts![
                totem(Xf::at(0.0, 0.0, 0.0, 0.78), STONE),
                Part::one(EARTHL.thin(0.03), P::Arc((0.0, 0.1), 0.78, 0.04, 0.04, 200.0, 340.0)),
                dot(-0.62, -0.3, 0.05, EARTHL),
                dot(0.62, -0.3, 0.05, EARTHL),
            ],
            H_NAT,
            Bg::Plain,
        ),
        Typhoon => (
            parts![
                Part::one(WIND.thin(0.04), P::Arc((0.0, 0.0), 0.62, 0.02, 0.08, 0.0, 290.0)),
                Part::one(WIND.thin(0.04), P::Arc((0.04, 0.02), 0.36, 0.02, 0.06, 90.0, 380.0)),
                leaf(Xf::at(-0.4, -0.3, -50.0, 0.26), LEAF, LEAF_DK),
                leaf(Xf::at(0.42, 0.34, 120.0, 0.24), LEAF, LEAF_DK),
                leaf(Xf::at(0.1, -0.02, 20.0, 0.18), LEAF, LEAF_DK),
            ],
            H_NAT,
            Bg::Rays(5),
        ),
        Tranquility => (
            parts![
                heart(Xf::at(0.0, 0.22, 0.0, 0.5), NATURE.thin(0.06)),
                leaf(Xf::at(-0.5, -0.36, -30.0, 0.24), LEAF, LEAF_DK),
                leaf(Xf::at(0.5, -0.4, 35.0, 0.24), LEAF, LEAF_DK),
                leaf(Xf::at(0.0, -0.6, 0.0, 0.22), LEAF, LEAF_DK),
                dot(-0.3, -0.06, 0.04, NATURE),
                dot(0.32, -0.1, 0.04, NATURE),
            ],
            H_NAT,
            Bg::Rings,
        ),
        DeathGrip => {
            let mut v: Vec<Part> = along((-0.52, 0.52), (-0.04, 0.04), 4).into_iter().enumerate().map(|(k, c)| link(c, -45.0 + if k % 2 == 0 { 0.0 } else { 90.0 }, 1.2, IRON)).collect();
            v.push(pt(BONE, vec![
                (Add, P::Circle((0.22, -0.18), 0.2)),
                (Add, P::Seg((0.1, -0.32), (0.04, -0.66), 0.045, 0.03)),
                (Add, P::Seg((0.24, -0.36), (0.26, -0.72), 0.045, 0.03)),
                (Add, P::Seg((0.36, -0.3), (0.5, -0.6), 0.04, 0.03)),
                (Add, P::Seg((0.4, -0.12), (0.62, -0.3), 0.04, 0.03)),
                (Add, P::Seg((0.12, -0.04), (0.0, 0.1), 0.06, 0.06)),
            ]));
            v.push(dot(0.22, -0.18, 0.06, GHOST));
            (v, H_SHAD, Bg::Plain)
        }
        LichForm => (
            parts![
                skull(Xf::at(0.0, 0.18, 0.0, 0.6), BONE),
                pt(ICE, vec![
                    (Add, P::Poly(vec![(-0.42, -0.24), (-0.28, -0.3), (-0.4, -0.66)])),
                    (Add, P::Poly(vec![(-0.12, -0.36), (0.12, -0.36), (0.0, -0.8)])),
                    (Add, P::Poly(vec![(0.42, -0.24), (0.28, -0.3), (0.4, -0.66)])),
                ]),
                dot(-0.15, 0.18, 0.06, FROST),
                dot(0.15, 0.18, 0.06, FROST),
            ],
            H_FROST,
            Bg::Rays(7),
        ),
        // ------------------------------------------------ the third ways
        RageBlow => (
            parts![
                Part::one(WOOD, P::Seg((-0.5, 0.66), (0.28, -0.44), 0.055, 0.05)),
                pt(STEEL, vec![(Add, P::Poly(vec![(0.06, -0.6), (0.3, -0.62), (0.68, -0.2), (0.5, 0.06), (0.34, -0.22)]))]),
                slash((-0.66, -0.3), (0.2, 0.62), 0.07, BLOODL.thin(0.04)),
                dot(0.46, 0.34, 0.05, BLOODL),
            ],
            H_BLOOD,
            Bg::Rays(9),
        ),
        BerserkerRage => (
            parts![
                flame(Xf::at(0.0, 0.02, 0.0, 0.84), BLOODL, FIRE_CORE),
                pt(IRON, vec![(Add, P::Circle((0.0, 0.34), 0.3)), (Sub, P::Box((0.0, 0.62), (0.4, 0.14), 0.0, 0.0))]),
                pt(BONE, vec![(Add, P::Poly(vec![(-0.26, 0.24), (-0.5, 0.0), (-0.6, -0.32), (-0.4, -0.06), (-0.2, 0.12)])), (Add, P::Poly(vec![(0.26, 0.24), (0.5, 0.0), (0.6, -0.32), (0.4, -0.06), (0.2, 0.12)]))]),
                dot(-0.1, 0.38, 0.035, BLOODL),
                dot(0.1, 0.38, 0.035, BLOODL),
            ],
            H_BLOOD,
            Bg::Rays(12),
        ),
        UnleashedStorm => {
            let mut v = vec![Part::one(WIND.thin(0.04), P::Arc((0.0, 0.0), 0.7, 0.0, 0.06, 0.0, 300.0)), Part::one(WIND.thin(0.03), P::Arc((0.0, 0.0), 0.5, 0.0, 0.04, 140.0, 420.0))];
            for k in 0..3 {
                let a = k as f32 * 120.0;
                let (s, c) = (a - 90.0).to_radians().sin_cos();
                v.extend(sword(Xf::at(c * 0.3, s * 0.3, a, 0.4), STEEL));
            }
            (v, H_PHYS, Bg::Rings)
        }
        VoidBolt => (
            parts![
                Part::one(SHADOW.thin(0.04), P::Seg((-0.66, 0.5), (-0.06, 0.04), 0.0, 0.08)),
                Part::one(SHADOW.thin(0.03), P::Seg((-0.4, 0.66), (0.04, 0.16), 0.0, 0.05)),
                Part::one(SHADOW.thin(0.05), P::Arc((0.16, -0.14), 0.42, 0.06, 0.06, 0.0, 360.0)),
                Part::one(DARK, P::Circle((0.16, -0.14), 0.3)),
                spark(0.16, -0.14, 0.14, SHADOW),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        AstralWeb => {
            let mut v = vec![Part::one(ARCANE.thin(0.02), P::Arc((0.0, 0.0), 0.68, 0.02, 0.02, 0.0, 360.0)), Part::one(ARCANE.thin(0.02), P::Arc((0.0, 0.0), 0.36, 0.02, 0.02, 0.0, 360.0))];
            let mut threads = Vec::new();
            for k in 0..6 {
                let (s, c) = (k as f32 * 60.0).to_radians().sin_cos();
                threads.push((Add, P::Seg((0.0, 0.0), (c * 0.72, s * 0.72), 0.02, 0.015)));
            }
            v.push(pt(ARCANE.thin(0.02), threads));
            for k in 0..3 {
                let (s, c) = (k as f32 * 120.0 + 30.0).to_radians().sin_cos();
                v.push(spark(c * 0.36, s * 0.36, 0.12, STAR));
            }
            v.push(dot(0.0, 0.0, 0.07, STAR));
            (v, H_ARC, Bg::Plain)
        }
        AstralAscension => (
            parts![
                pt(SHADOW.thin(0.1), vec![(Add, P::Circle((0.0, -0.34), 0.16)), (Blend(0.08), P::Poly(vec![(-0.3, 0.5), (0.3, 0.5), (0.12, -0.16), (-0.12, -0.16)]))]),
                chevron(Xf::at(-0.56, -0.1, -90.0, 0.4), ARCANE.thin(0.04)),
                chevron(Xf::at(0.56, -0.1, -90.0, 0.4), ARCANE.thin(0.04)),
                Part::one(ARCANE.thin(0.02), P::Arc((0.0, 0.56), 0.4, 0.03, 0.03, 0.0, 360.0)),
            ],
            H_SHAD,
            Bg::Rays(6),
        ),
        SpikeTrap => {
            let mut teeth = Vec::new();
            for k in 0..7 {
                let x = -0.54 + k as f32 * 0.18;
                teeth.push((Add, P::Poly(vec![(x - 0.07, 0.12), (x + 0.07, 0.12), (x, -0.22)])));
            }
            (
                parts![
                    pt(STEEL, teeth),
                    pt(IRON, vec![(Add, P::Arc((0.0, 0.12), 0.62, 0.06, 0.06, 0.0, 180.0)), (Add, P::Box((0.0, 0.14), (0.66, 0.05), 0.02, 0.0))]),
                    Part::one(IRON, P::Circle((0.0, 0.74), 0.07)),
                ],
                H_PHYS,
                Bg::Plain,
            )
        }
        FrostTrap => (
            parts![
                pt(IRON, vec![(Add, P::Ellipse((0.0, 0.46), (0.62, 0.2), 0.0)), (Sub, P::Ellipse((0.0, 0.46), (0.5, 0.12), 0.0))]),
                pt(ICE, vec![
                    (Add, P::Poly(vec![(-0.34, 0.44), (-0.16, 0.44), (-0.3, -0.2)])),
                    (Add, P::Poly(vec![(-0.1, 0.46), (0.1, 0.46), (0.0, -0.56)])),
                    (Add, P::Poly(vec![(0.16, 0.44), (0.34, 0.44), (0.3, -0.12)])),
                ]),
                spark(0.36, -0.46, 0.14, FROST),
                dot(-0.46, -0.3, 0.04, FROST),
            ],
            H_FROST,
            Bg::Plain,
        ),
        Minefield => (
            parts![
                Part::one(IRON, P::Circle((0.0, 0.18), 0.38)),
                Part::one(IRON, P::Box((0.0, -0.22), (0.1, 0.07), 0.02, 0.0)),
                Part::one(LEATHER, P::Seg((0.0, -0.28), (0.26, -0.52), 0.03, 0.025)),
                spark(0.32, -0.58, 0.2, FIRE),
                Part::one(IRON, P::Circle((-0.58, 0.5), 0.14)),
                Part::one(IRON, P::Circle((0.6, 0.52), 0.12)),
                Part::one(STEEL_DK, P::Circle((-0.12, 0.08), 0.08)).flat(),
            ],
            H_FIRE,
            Bg::Plain,
        ),
        FeralSpirits => (
            parts![
                wolf_side(Xf::at(0.28, 0.08, 0.0, 0.52), FROST.thin(0.1)),
                wolf_side(Xf { o: (-0.28, 0.08), a: 0.0, s: 0.52, m: -1.0 }, FROST.thin(0.1)),
                dot(0.0, -0.5, 0.05, FROST),
            ],
            H_FROST,
            Bg::Plain,
        ),
        SpiritWalk => (
            parts![
                pt(FROST.thin(0.06), vec![(Add, P::Ellipse((-0.4, 0.5), (0.1, 0.17), -20.0)), (Add, P::Ellipse((-0.08, 0.2), (0.1, 0.17), -20.0)), (Add, P::Ellipse((0.24, -0.1), (0.1, 0.17), -20.0))]),
                Part::one(WIND.thin(0.03), P::Arc((0.3, -0.36), 0.32, 0.0, 0.04, 150.0, 380.0)),
                Part::one(WIND.thin(0.03), P::Arc((-0.3, 0.1), 0.5, 0.0, 0.03, 200.0, 300.0)),
                dot(0.5, -0.5, 0.05, FROST),
            ],
            H_FROST,
            Bg::Rays(5),
        ),
        SpiritAlpha => (
            parts![wolf_howl(Xf::at(-0.04, 0.12, 0.0, 0.72), FROST.thin(0.1)), spark(0.5, -0.56, 0.2, MOON), dot(0.66, -0.2, 0.04, MOON)],
            H_FROST,
            Bg::Rings,
        ),
        MoonSickle => (
            parts![
                pt(MOON, vec![(Add, P::Circle((0.0, 0.0), 0.56)), (Sub, P::Circle((0.26, -0.14), 0.5))]),
                Part::one(WIND.thin(0.03), P::Seg((0.2, 0.44), (0.7, 0.44), 0.03, 0.0)),
                Part::one(WIND.thin(0.03), P::Seg((0.36, 0.26), (0.72, 0.2), 0.025, 0.0)),
                spark(0.42, -0.42, 0.14, STAR),
            ],
            H_ARC,
            Bg::Plain,
        ),
        MoonWell => (
            parts![
                Part::one(WATER, P::Ellipse((0.0, 0.52), (0.62, 0.18), 0.0)),
                pt(STONE_DK, vec![(Add, P::Ellipse((0.0, 0.52), (0.7, 0.24), 0.0)), (Sub, P::Ellipse((0.0, 0.52), (0.62, 0.18), 0.0))]),
                Part::one(MOON.thin(0.08), P::Box((0.0, 0.0), (0.12, 0.5), 0.06, 0.0)),
                pt(MOON, vec![(Add, P::Circle((0.0, -0.62), 0.18)), (Sub, P::Circle((0.08, -0.68), 0.15))]),
            ],
            H_ARC,
            Bg::Rays(6),
        ),
        Starfall => {
            let mut v = Vec::new();
            for (x, y, s) in [(0.34, 0.3, 0.22), (-0.3, 0.02, 0.17), (0.14, -0.4, 0.14)] {
                v.push(Part::one(STAR.thin(0.03), P::Seg((x - 0.42, y - 0.42), (x, y), 0.0, s * 0.3)));
                v.push(Part::one(STAR.thin(0.06), P::Poly(star_pts((x, y), s, s * 0.42, 5, 0.0))));
            }
            (v, H_ARC, Bg::Plain)
        }
        SoulRend => (
            parts![
                pt(SPIRIT.thin(0.1), vec![(Add, P::Circle((0.18, -0.24), 0.2)), (Blend(0.1), P::Seg((0.1, -0.1), (-0.3, 0.5), 0.16, 0.0))]),
                slash((-0.6, -0.56), (0.56, 0.5), 0.07, SHADOW.thin(0.04)),
                Part::one(CRYSTAL, P::Poly(vec![(-0.46, 0.0), (-0.36, -0.2), (-0.26, 0.0), (-0.36, 0.2)])),
                dot(0.12, -0.28, 0.03, DARK.thin(0.02)),
            ],
            H_SHAD,
            Bg::Plain,
        ),
        SoulBarrage => {
            let mut v = Vec::new();
            for (x, y, s) in [(0.42, -0.4, 0.16), (0.16, 0.06, 0.14), (-0.22, -0.3, 0.12), (0.5, 0.36, 0.1)] {
                v.push(pt(SPIRIT.thin(0.08), vec![(Add, P::Circle((x, y), s)), (Blend(0.08), P::Seg((x - s * 0.4, y + s * 0.4), (x - s * 3.2, y + s * 2.6), s * 0.8, 0.0))]));
            }
            v.push(Part::one(CRYSTAL, P::Poly(vec![(-0.6, 0.5), (-0.5, 0.3), (-0.4, 0.5), (-0.5, 0.7)])));
            (v, H_SHAD, Bg::Rays(7))
        }
        SoulForge => (
            parts![
                flame(Xf::at(0.0, -0.4, 0.0, 0.34), SPIRIT, FROST),
                pt(IRON, vec![
                    (Add, P::Box((0.06, 0.02), (0.44, 0.12), 0.03, 0.0)),
                    (Add, P::Poly(vec![(-0.38, -0.1), (-0.38, 0.14), (-0.74, -0.1)])),
                    (Add, P::Box((0.06, 0.3), (0.16, 0.18), 0.02, 0.0)),
                    (Add, P::Box((0.06, 0.56), (0.4, 0.09), 0.03, 0.0)),
                ]),
                dot(0.56, -0.26, 0.04, SPIRIT),
                dot(-0.5, -0.4, 0.035, SPIRIT),
            ],
            H_SHAD,
            Bg::Rays(8),
        ),
        // these are shown as their paintings (see `painted_medallion`)
        Fireball | Frostbolt | ArcaneMissiles | Blink | Flamestrike | IceBarrier | LightningBolt | EarthShock | Hurricane | Disengage | Regrowth => return None,
        RadiantLance | Judgment | Supernova | EarthenSpires | Upheaval | Fissure | FrostLance | GlacialCrown | AbsoluteZero | Phoenix | FirePortal | FireTornado | WindSlash | Cyclone | DustDevils | StormLance | VoltaicSnare | Thunderstrike | TidalLance | KrakenCrown | Tsunami | LavaGeyser | PyreCrown | CinderFall | AuroraVeil | VerdantGate | Aegis | ElectricSphere | Blizzard | StormFront | Rift | Singularity | BlackFlame | ToxicBloom | CorrosionCloud | PlagueSwarm => return None,
    };
    Some(Art { parts, over: Vec::new(), halo, bg, seed: ab as u32 * 7919 + 13 })
}

// ---------------------------------------------------------------- talents

/// What a talent's corner badge shows: what the talent does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Badge {
    /// more damage (of this colour's school)
    Up(C),
    Crit,
    Haste,
    Health,
    Cooldown,
    CastTime,
    Regen,
    Armor,
    Speed,
    /// something of its own (one of four runes)
    Rune(u32),
}

/// A talent's own sign: its glyph (shapes given in the glyphs' measure) drawn in light, in its school's colour.
pub fn glyph_sign(shape: Vec<(Op, P)>, color: C, seed: u32) -> Art {
    let hi = [0.6 + color[0] * 0.4, 0.6 + color[1] * 0.4, 0.6 + color[2] * 0.4];
    let lo = [color[0] * 0.42, color[1] * 0.42, color[2] * 0.42];
    let m = Mat::light(hi, color, lo, 0.07, 0.18);
    Art { parts: vec![Part::new(m, shape)], over: Vec::new(), halo: color, bg: Bg::Plain, seed }
}

/// The badge at the lower right, over the frame.
pub fn badge(b: Badge) -> Vec<Part> {
    let (cx, cy, r) = (0.9, 0.9, 0.42);
    let x = Xf::at(cx, cy, 0.0, r * 0.6);
    let sym: Vec<Part> = match b {
        Badge::Up(c) => {
            let lo = [c[0] * 0.5, c[1] * 0.5, c[2] * 0.5];
            vec![Part::one(Mat::light([1.0, 1.0, 1.0], c, lo, 0.05, 0.08), x.poly(&[(0.0, -0.95), (0.72, -0.08), (0.28, -0.08), (0.28, 0.85), (-0.28, 0.85), (-0.28, -0.08), (-0.72, -0.08)]))]
        }
        Badge::Crit => vec![Part::one(STAR.thin(0.05).glow(0.06), x.poly(&star_pts((0.0, 0.0), 1.0, 0.26, 4, 0.0)))],
        Badge::Haste => vec![Part::one(SPARK.thin(0.04).glow(0.06), x.poly(&BOLT))],
        Badge::Health => vec![heart(x.then(Xf::at(0.0, 0.05, 0.0, 1.05)), BLOODL.thin(0.06).glow(0.05))],
        Badge::Cooldown => vec![pt(FROST.thin(0.04).glow(0.05), vec![(Add, x.arc(0.0, 0.0, 0.74, 0.15, 0.15, 0.0, 360.0)), (Add, x.s(0.0, 0.0, 0.0, -0.5, 0.13, 0.1)), (Add, x.s(0.0, 0.0, 0.36, 0.16, 0.13, 0.1))])],
        Badge::CastTime => vec![pt(STAR.thin(0.04).glow(0.05), vec![
            (Add, x.poly(&[(-0.62, -0.9), (0.62, -0.9), (0.1, 0.0), (-0.1, 0.0)])),
            (Add, x.poly(&[(-0.1, 0.0), (0.1, 0.0), (0.62, 0.9), (-0.62, 0.9)])),
        ])],
        Badge::Regen => vec![drop(x.then(Xf::at(0.0, -0.05, 0.0, 0.95)), FROST.thin(0.06).glow(0.05))],
        Badge::Armor => vec![Part::one(STEEL, x.poly(&HEATER.iter().map(|&(px, py)| (px * 1.3, py * 1.1)).collect::<Vec<V>>()))],
        Badge::Speed => vec![chevron(x.then(Xf::at(-0.22, 0.0, 0.0, 1.5)), WIND.thin(0.05).glow(0.05)), chevron(x.then(Xf::at(0.36, 0.0, 0.0, 1.5)), WIND.thin(0.05).glow(0.05))],
        Badge::Rune(k) => {
            let w = 0.14;
            let strokes: Vec<(Op, P)> = match k % 4 {
                0 => vec![(Add, x.s(0.0, -0.9, 0.0, 0.9, w, w)), (Add, x.s(0.0, -0.1, -0.6, -0.8, w, w)), (Add, x.s(0.0, -0.1, 0.6, -0.8, w, w))],
                1 => vec![(Add, x.s(0.0, -0.9, 0.0, 0.9, w, w)), (Add, x.s(0.0, -0.9, 0.6, -0.4, w, w)), (Add, x.s(0.6, -0.4, 0.0, 0.1, w, w))],
                2 => vec![(Add, x.s(-0.5, -0.9, 0.5, -0.3, w, w)), (Add, x.s(0.5, -0.3, -0.5, 0.3, w, w)), (Add, x.s(-0.5, 0.3, 0.5, 0.9, w, w))],
                _ => vec![(Add, x.s(0.0, -0.9, 0.0, 0.9, w, w)), (Add, x.s(-0.6, -0.4, 0.0, -0.9, w, w)), (Add, x.s(0.6, -0.4, 0.0, -0.9, w, w))],
            };
            vec![pt(ARCANE.thin(0.05).glow(0.06), strokes)]
        }
    };
    let mut v = vec![Part::one(GOLD, P::Circle((cx, cy), r)), Part::one(DARK, P::Circle((cx, cy), r * 0.78)).flat()];
    v.extend(sym);
    v
}

/// Fuller outlines for the glyphs that are too plain to read as talents' signs (a skull that is a disc, a fist that is
/// a square): the things the abilities' signs are drawn with, as one shape. None: the glyph's own shapes serve.
pub fn glyph_motif(g: Glyph) -> Option<Vec<(Op, P)>> {
    let merge = |ps: Vec<Part>| -> Vec<(Op, P)> { ps.into_iter().flat_map(|p| p.sh.into_iter().enumerate().map(|(i, (op, s))| (if i == 0 { Add } else { op }, s))).collect() };
    Some(match g {
        Glyph::Skull => skull_shape(Xf::at(0.0, 0.04, 0.0, 0.8)),
        Glyph::Heart => heart(Xf::at(0.0, 0.0, 0.0, 0.8), STEEL).sh,
        Glyph::Sword => merge(sword(Xf::at(0.0, 0.02, 0.0, 0.82), STEEL)),
        Glyph::Shield => {
            let x = Xf::at(0.0, 0.0, 0.0, 0.8);
            vec![(Add, x.poly(&HEATER)), (Sub, x.poly(&[(-0.04, -0.6), (0.04, -0.6), (0.04, 0.7), (-0.04, 0.7)])), (Sub, x.poly(&[(-0.5, -0.24), (0.5, -0.24), (0.5, -0.16), (-0.5, -0.16)]))]
        }
        Glyph::Fist => {
            let x = Xf::at(0.0, 0.0, 0.0, 0.95);
            vec![
                (Add, x.b(0.0, 0.1, 0.34, 0.3, 0.13, 0.0)),
                (Blend(0.04), x.c(-0.24, -0.16, 0.1)),
                (Blend(0.04), x.c(-0.08, -0.2, 0.1)),
                (Blend(0.04), x.c(0.08, -0.2, 0.1)),
                (Blend(0.04), x.c(0.24, -0.16, 0.1)),
                (Sub, x.b(-0.16, -0.12, 0.015, 0.12, 0.0, 0.0)),
                (Sub, x.b(0.0, -0.14, 0.015, 0.12, 0.0, 0.0)),
                (Sub, x.b(0.16, -0.12, 0.015, 0.12, 0.0, 0.0)),
                (Sub, x.s(-0.34, 0.14, 0.12, 0.06, 0.03, 0.03)),
                (Add, x.b(0.0, 0.52, 0.27, 0.1, 0.03, 0.0)),
            ]
        }
        Glyph::Boot => {
            let x = Xf::at(-0.06, 0.06, 0.0, 0.8);
            vec![
                (Add, x.b(-0.12, -0.32, 0.24, 0.42, 0.1, 0.0)),
                (Add, x.c(-0.12, -0.74, 0.2)),
                (Add, x.poly(&[(-0.36, -0.02), (0.1, -0.04), (0.56, 0.12), (0.72, 0.36), (-0.36, 0.36)])),
                (Sub, x.b(-0.12, -0.04, 0.3, 0.025, 0.0, 0.0)),
                (Add, x.b(0.18, 0.44, 0.56, 0.06, 0.03, 0.0)),
            ]
        }
        _ => return None,
    })
}
