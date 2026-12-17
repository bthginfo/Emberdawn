//! The spell icons' painter. A sign is made of parts; each part is a shape given by its distance (circles, tapered
//! strokes, arcs, boxes, polygons, joined, cut and blended) and painted in a material: a lit solid (steel, gold, bone,
//! wood, leaves ...) gets a rounded, lit edge, a highlight and a dark line round it and casts a soft shadow; a light
//! (fire, frost, arcane, lightning ...) is white-hot inside, its colour at its edge, and glows. Under it all the dark
//! painted ground of the medallions with the glow of the spell's element, and over it the medallions' bronze frame.

use crate::util::value_noise;

pub type V = (f32, f32);
pub type C = [f32; 3];

/// A shape, in the sign's own measure: the painted disc inside the frame is the unit circle, y downward.
#[derive(Clone, Debug, PartialEq)]
pub enum P {
    Circle(V, f32),
    /// centre, radii, turn (degrees)
    Ellipse(V, V, f32),
    /// a stroke from a to b, radius ra at a and rb at b
    Seg(V, V, f32, f32),
    /// centre, radius, half-width at the start and at the end, from and to (degrees, clockwise as y is downward)
    Arc(V, f32, f32, f32, f32, f32),
    /// centre, half-size, corner radius, turn (degrees)
    Box(V, V, f32, f32),
    Poly(Vec<V>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Add,
    Sub,
    /// added with a soft seam of this width
    Blend(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    pub hi: C,
    pub mid: C,
    pub lo: C,
    /// a light rather than a lit solid
    pub light: bool,
    /// a solid's rounded edge, or how deep a light's white core lies
    pub bevel: f32,
    /// a solid's highlight, or how far a light glows
    pub spec: f32,
}

impl Mat {
    pub const fn solid(hi: C, mid: C, lo: C, bevel: f32, spec: f32) -> Mat {
        Mat { hi, mid, lo, light: false, bevel, spec }
    }
    pub const fn light(hi: C, mid: C, lo: C, core: f32, glow: f32) -> Mat {
        Mat { hi, mid, lo, light: true, bevel: core, spec: glow }
    }
    /// The same with a narrower edge (for thin strokes, so that they are lit or white-hot all the same).
    pub const fn thin(mut self, b: f32) -> Mat {
        self.bevel = b;
        self
    }
    pub const fn glow(mut self, g: f32) -> Mat {
        self.spec = g;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub sh: Vec<(Op, P)>,
    pub mat: Mat,
    /// grown outward by this much (negative: drawn in)
    pub grow: f32,
    pub shadow: bool,
}

impl Part {
    pub fn new(mat: Mat, sh: Vec<(Op, P)>) -> Part {
        Part { sh, mat, grow: 0.0, shadow: !mat.light }
    }
    pub fn one(mat: Mat, p: P) -> Part {
        Part::new(mat, vec![(Op::Add, p)])
    }
    /// No shadow under it (an inlay, a groove).
    pub fn flat(mut self) -> Part {
        self.shadow = false;
        self
    }
    pub fn grown(mut self, g: f32) -> Part {
        self.grow = g;
        self
    }
    pub fn d(&self, p: V) -> f32 {
        let mut d = f32::MAX;
        for (i, (op, s)) in self.sh.iter().enumerate() {
            let e = s.d(p);
            d = if i == 0 {
                e
            } else {
                match *op {
                    Op::Add => d.min(e),
                    Op::Sub => d.max(-e),
                    Op::Blend(k) => smin(d, e, k),
                }
            };
        }
        d - self.grow
    }
}

/// A backdrop drawn faintly in the glow behind the sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bg {
    Plain,
    Rays(u32),
    Rings,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub parts: Vec<Part>,
    /// drawn over the frame (a talent's corner badge)
    pub over: Vec<Part>,
    /// the colour of the glow behind the sign
    pub halo: C,
    pub bg: Bg,
    pub seed: u32,
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn len(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn rot(p: V, c: V, deg: f32) -> V {
    let (s, co) = (-deg).to_radians().sin_cos();
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (x * co - y * s, x * s + y * co)
}

fn sd_capsule(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 {
    let (px, py) = (p.0 - a.0, p.1 - a.1);
    let (bx, by) = (b.0 - a.0, b.1 - a.1);
    let h = bx * bx + by * by;
    if h < 1e-8 {
        return len(px, py) - ra.max(rb);
    }
    if (ra - rb).abs() < 1e-4 {
        let t = ((px * bx + py * by) / h).clamp(0.0, 1.0);
        return len(px - bx * t, py - by * t) - ra;
    }
    let qx = ((px * by - py * bx) / h).abs();
    let qy = (px * bx + py * by) / h;
    let b = ra - rb;
    let cx = (h - b * b).max(1e-8).sqrt();
    let cy = b;
    let k = cx * qy - cy * qx;
    let m = cx * qx + cy * qy;
    let n = qx * qx + qy * qy;
    if k < 0.0 {
        (h * n).sqrt() - ra
    } else if k > cx {
        (h * (n + 1.0 - 2.0 * qy)).max(0.0).sqrt() - rb
    } else {
        m - ra
    }
}

fn sd_poly(p: V, v: &[V]) -> f32 {
    let n = v.len();
    if n < 3 {
        return f32::MAX;
    }
    let mut d = (p.0 - v[0].0).powi(2) + (p.1 - v[0].1).powi(2);
    let mut s = 1.0;
    let mut j = n - 1;
    for i in 0..n {
        let (ex, ey) = (v[j].0 - v[i].0, v[j].1 - v[i].1);
        let (wx, wy) = (p.0 - v[i].0, p.1 - v[i].1);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
        let (bx, by) = (wx - ex * t, wy - ey * t);
        d = d.min(bx * bx + by * by);
        let c1 = p.1 >= v[i].1;
        let c2 = p.1 < v[j].1;
        let c3 = ex * wy > ey * wx;
        if (c1 && c2 && c3) || (!c1 && !c2 && !c3) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

impl P {
    pub fn d(&self, p: V) -> f32 {
        match self {
            P::Circle(c, r) => len(p.0 - c.0, p.1 - c.1) - r,
            P::Ellipse(c, r, a) => {
                let (x, y) = rot(p, *c, *a);
                let k0 = len(x / r.0, y / r.1);
                let k1 = len(x / (r.0 * r.0), y / (r.1 * r.1));
                if k1 < 1e-6 { -r.0.min(r.1) } else { k0 * (k0 - 1.0) / k1 }
            }
            P::Seg(a, b, ra, rb) => sd_capsule(p, *a, *b, *ra, *rb),
            P::Arc(c, r, w0, w1, a0, a1) => {
                let (x, y) = (p.0 - c.0, p.1 - c.1);
                let span = (a1 - a0).clamp(0.0, 360.0);
                let rel = (y.atan2(x).to_degrees() - a0).rem_euclid(360.0);
                if rel <= span {
                    let t = if span > 0.0 { rel / span } else { 0.0 };
                    (len(x, y) - r).abs() - (w0 + (w1 - w0) * t)
                } else {
                    let (s0, c0) = a0.to_radians().sin_cos();
                    let (s1, c1) = a1.to_radians().sin_cos();
                    (len(x - c0 * r, y - s0 * r) - w0).min(len(x - c1 * r, y - s1 * r) - w1)
                }
            }
            P::Box(c, h, r, a) => {
                let (x, y) = rot(p, *c, *a);
                let qx = x.abs() - h.0 + r;
                let qy = y.abs() - h.1 + r;
                len(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - r
            }
            P::Poly(v) => sd_poly(p, v),
        }
    }
}

/// The painted disc's radius in the image's measure (-1..1); the frame's ring lies just outside it.
const DISC: f32 = 0.62;
/// The light falls from the upper left, toward the viewer.
const LIGHT: (f32, f32, f32) = (-0.437, -0.616, 0.656);
const HALF: (f32, f32, f32) = (-0.24, -0.338, 0.91);
/// How far down and to the right a solid's shadow falls.
const SHADOW: V = (0.035, 0.05);

fn mix(a: C, b: C, t: f32) -> C {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn ramp(m: &Mat, t: f32) -> C {
    if t < 0.5 { mix(m.lo, m.mid, t * 2.0) } else { mix(m.mid, m.hi, (t - 0.5) * 2.0) }
}

fn screen(c: C, add: C) -> C {
    [1.0 - (1.0 - c[0]) * (1.0 - add[0].min(1.0)), 1.0 - (1.0 - c[1]) * (1.0 - add[1].min(1.0)), 1.0 - (1.0 - c[2]) * (1.0 - add[2].min(1.0))]
}

/// The colour of a part at a point inside it (`d` its distance there, `pm` a pixel in the sign's measure).
fn shade(part: &Part, p: V, d: f32, pm: f32, seed: u32) -> C {
    let m = &part.mat;
    // the brush: strokes along the diagonal
    let (su, sv) = (p.0 * 0.8 + p.1 * 0.6, -p.0 * 0.6 + p.1 * 0.8);
    let grain = value_noise(su * 5.0 + 3.0, sv * 16.0, seed + 11) * 0.65 + value_noise(su * 11.0, sv * 30.0 + 7.0, seed + 12) * 0.35;
    if m.light {
        let t = smoothstep(0.0, m.bevel.max(pm * 1.5), -d);
        let c = ramp(m, (t * 0.92 + 0.08 + (grain - 0.5) * 0.12).clamp(0.0, 1.0));
        return c;
    }
    let h = smoothstep(0.0, m.bevel.max(pm * 1.5), -d);
    let (mut nx, mut ny) = (0.0, 0.0);
    if h < 0.999 {
        let e = pm * 0.6;
        let gx = (part.d((p.0 + e, p.1)) - d) / e;
        let gy = (part.d((p.0, p.1 + e)) - d) / e;
        let gl = len(gx, gy).max(1e-4);
        let s = (1.0 - h) * 1.7;
        nx = gx / gl * s;
        ny = gy / gl * s;
    }
    let nl = (nx * nx + ny * ny + 1.0).sqrt();
    let lam = (nx * LIGHT.0 + ny * LIGHT.1 + LIGHT.2) / nl;
    let t = (lam * 0.95 + 0.02 - p.1 * 0.14 + (grain - 0.5) * 0.16).clamp(0.0, 1.0);
    let mut c = ramp(m, t);
    let sp = ((nx * HALF.0 + ny * HALF.1 + HALF.2) / nl).max(0.0).powf(26.0) * m.spec;
    c = mix(c, [1.0, 1.0, 1.0], sp.min(1.0) * 0.85);
    // the dark line round it
    let rim = smoothstep(pm * 0.2, pm * 1.8, -d);
    let ink = 0.32 + 0.68 * rim;
    [c[0] * ink, c[1] * ink, c[2] * ink]
}

fn hash(i: i32, j: i32, s: u32) -> f32 {
    crate::util::hash2(i, j, s)
}

/// The ground: dark, lighter up and to the left, in strokes of a broad brush, with the element's glow in its middle.
fn ground(x: f32, y: f32, r: f32, art: &Art) -> C {
    let seed = art.seed;
    let deep = [0.07, 0.047, 0.15];
    let violet = [0.227, 0.172, 0.368];
    let su = x * 0.8 + y * 0.6;
    let sv = -x * 0.6 + y * 0.8;
    let stroke = value_noise(su * 3.0 + 10.0, sv * 9.0, seed) * 0.6 + value_noise(su * 7.0, sv * 18.0 + 3.0, seed + 1) * 0.4;
    let lift = ((-x - y) * 0.35 + 0.5).clamp(0.0, 1.0) * 0.55 + stroke * 0.45;
    let mut c = mix(deep, violet, lift);
    // a little of the element in the ground itself
    c = mix(c, [art.halo[0] * 0.3, art.halo[1] * 0.3, art.halo[2] * 0.3], 0.18);
    let k = r / DISC;
    let g = (1.0 - k / 1.05).clamp(0.0, 1.0).powf(1.5) * (0.7 + 0.3 * stroke);
    c = mix(c, [art.halo[0] * 0.8, art.halo[1] * 0.8, art.halo[2] * 0.8], g * 0.62);
    match art.bg {
        Bg::Plain => {}
        Bg::Rays(n) => {
            let a = y.atan2(x) + 0.3;
            let ray = (0.5 + 0.5 * (a * n as f32).cos()).powf(5.0) * (1.0 - k).clamp(0.0, 1.0) * (0.6 + 0.4 * stroke);
            c = screen(c, [art.halo[0] * ray * 0.32, art.halo[1] * ray * 0.32, art.halo[2] * ray * 0.32]);
        }
        Bg::Rings => {
            let ring = (0.5 + 0.5 * (k * 22.0).cos()).powf(6.0) * (1.0 - k).clamp(0.0, 1.0) * stroke;
            c = screen(c, [art.halo[0] * ring * 0.3, art.halo[1] * ring * 0.3, art.halo[2] * ring * 0.3]);
        }
    }
    // a few motes of light
    let (ci, cj) = ((x * 14.0).floor() as i32, (y * 14.0).floor() as i32);
    if hash(ci, cj, seed + 5) > 0.93 {
        let mx = (ci as f32 + 0.5 + (hash(ci, cj, seed + 6) - 0.5) * 0.6) / 14.0;
        let my = (cj as f32 + 0.5 + (hash(ci, cj, seed + 7) - 0.5) * 0.6) / 14.0;
        let d = len(x - mx, y - my);
        let a = (1.0 - d / 0.012).clamp(0.0, 1.0) * 0.7;
        c = mix(c, mix([0.95, 0.95, 0.98], art.halo, 0.25), a);
    }
    c
}

/// Pixels in a cell of the coarse map.
const CELL: usize = 8;

/// A coarse map of each part's distance, and how far from it a part still shows (its glow, its shadow), so that
/// pixels far from a part do not ask it.
fn coarse_map(parts: &[Part], size: u32) -> (Vec<Vec<f32>>, Vec<f32>) {
    let n = size as usize;
    let pm = 2.0 / size as f32 / DISC;
    let cells = n.div_ceil(CELL);
    let half_diag = (CELL as f32 * 0.5 * std::f32::consts::SQRT_2) * pm;
    let coarse = parts
        .iter()
        .map(|part| {
            let mut v = vec![0.0; cells * cells];
            for cj in 0..cells {
                for ci in 0..cells {
                    let x = ((ci * CELL) as f32 + CELL as f32 * 0.5) / size as f32 * 2.0 - 1.0;
                    let y = ((cj * CELL) as f32 + CELL as f32 * 0.5) / size as f32 * 2.0 - 1.0;
                    v[cj * cells + ci] = part.d((x / DISC, y / DISC));
                }
            }
            v
        })
        .collect();
    let reach = parts
        .iter()
        .map(|p| if p.mat.light { p.mat.spec.max(0.02) } else if p.shadow { len(SHADOW.0, SHADOW.1) + 0.09 } else { 0.0 } + half_diag + pm * 2.0)
        .collect();
    (coarse, reach)
}

/// Paint `parts` over a finished square RGBA image of `size` pixels (straight alpha), in the same measure as the signs:
/// what lies over the frame or beyond it, such as a talent's badge.
pub fn overlay(parts: &[Part], size: u32, data: &mut [u8], seed: u32) {
    if parts.is_empty() {
        return;
    }
    let n = size as usize;
    let px = 2.0 / size as f32;
    let pm = px / DISC;
    let cells = n.div_ceil(CELL);
    let (coarse, reach) = coarse_map(parts, size);
    for j in 0..n {
        for i in 0..n {
            let cell = (j / CELL) * cells + i / CELL;
            if (0..parts.len()).all(|k| coarse[k][cell] > reach[k]) {
                continue;
            }
            let idx = (j * n + i) * 4;
            let x = (i as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let y = (j as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let p = (x / DISC, y / DISC);
            let mut a = data[idx + 3] as f32 / 255.0;
            let mut c = [data[idx] as f32 / 255.0, data[idx + 1] as f32 / 255.0, data[idx + 2] as f32 / 255.0];
            for (k, part) in parts.iter().enumerate() {
                if coarse[k][cell] > reach[k] {
                    continue;
                }
                let d = part.d(p);
                let m = &part.mat;
                if m.light {
                    if d > 0.0 && m.spec > 0.0 && a > 0.0 {
                        let g = (1.0 - d / m.spec).clamp(0.0, 1.0);
                        let g = g * g * 0.8;
                        c = screen(c, [m.mid[0] * g, m.mid[1] * g, m.mid[2] * g]);
                    }
                } else if part.shadow {
                    let ds = part.d((p.0 - SHADOW.0, p.1 - SHADOW.1));
                    let sa = (1.0 - smoothstep(-0.02, 0.09, ds)) * 0.55;
                    if sa > 0.0 && d > -pm {
                        // (a shadow on the empty corner darkens it as much as it shows)
                        let na = a + sa * (1.0 - a);
                        c = [c[0] * a * (1.0 - sa) / na.max(1e-4), c[1] * a * (1.0 - sa) / na.max(1e-4), c[2] * a * (1.0 - sa) / na.max(1e-4)];
                        a = na;
                    }
                }
                let cov = (0.5 - d / pm).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let col = shade(part, p, d, pm, seed);
                    let na = a + cov * (1.0 - a);
                    c = [
                        (c[0] * a * (1.0 - cov) + col[0] * cov) / na,
                        (c[1] * a * (1.0 - cov) + col[1] * cov) / na,
                        (c[2] * a * (1.0 - cov) + col[2] * cov) / na,
                    ];
                    a = na;
                }
            }
            data[idx] = (c[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            data[idx + 1] = (c[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            data[idx + 2] = (c[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            data[idx + 3] = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

/// Paint `art` into a square RGBA image of `size` pixels, the frame (`frame`, same size) laid over it.
pub fn render(art: &Art, size: u32, frame: &[u8]) -> Vec<u8> {
    let n = size as usize;
    let px = 2.0 / size as f32;
    let pm = px / DISC;
    let cells = n.div_ceil(CELL);
    let (coarse, reach) = coarse_map(&art.parts, size);
    let mut data = vec![0u8; n * n * 4];
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let y = (j as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = len(x, y);
            let idx = (j * n + i) * 4;
            let disc = (0.5 - (r - 0.645) / px).clamp(0.0, 1.0);
            let fa = frame.get(idx + 3).copied().unwrap_or(0) as f32 / 255.0;
            if disc <= 0.0 && fa <= 0.0 {
                continue;
            }
            let mut c = ground(x, y, r, art);
            let p = (x / DISC, y / DISC);
            let cell = (j / CELL) * cells + i / CELL;
            for (k, part) in art.parts.iter().enumerate() {
                if coarse[k][cell] > reach[k] {
                    continue;
                }
                let d = part.d(p);
                let m = &part.mat;
                if m.light {
                    if d > 0.0 && m.spec > 0.0 {
                        let g = (1.0 - d / m.spec).clamp(0.0, 1.0);
                        let g = g * g * 0.8;
                        c = screen(c, [m.mid[0] * g, m.mid[1] * g, m.mid[2] * g]);
                    }
                } else if part.shadow {
                    let ds = part.d((p.0 - SHADOW.0, p.1 - SHADOW.1));
                    let sa = (1.0 - smoothstep(-0.02, 0.09, ds)) * 0.55;
                    if sa > 0.0 && d > -pm {
                        c = [c[0] * (1.0 - sa), c[1] * (1.0 - sa), c[2] * (1.0 - sa)];
                    }
                }
                let cov = (0.5 - d / pm).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let col = shade(part, p, d, pm, art.seed);
                    c = mix(c, col, cov);
                }
            }
            // the ring's inner shade
            let v = smoothstep(0.5, 0.645, r) * 0.38;
            c = [c[0] * (1.0 - v), c[1] * (1.0 - v), c[2] * (1.0 - v)];
            let f = [frame.get(idx).copied().unwrap_or(0) as f32 / 255.0, frame.get(idx + 1).copied().unwrap_or(0) as f32 / 255.0, frame.get(idx + 2).copied().unwrap_or(0) as f32 / 255.0];
            let out = [
                c[0].clamp(0.0, 1.0) * (1.0 - fa) + f[0] * fa,
                c[1].clamp(0.0, 1.0) * (1.0 - fa) + f[1] * fa,
                c[2].clamp(0.0, 1.0) * (1.0 - fa) + f[2] * fa,
            ];
            let alpha = (disc * (1.0 - fa) + fa).clamp(0.0, 1.0);
            data[idx] = (out[0] * 255.0 + 0.5) as u8;
            data[idx + 1] = (out[1] * 255.0 + 0.5) as u8;
            data[idx + 2] = (out[2] * 255.0 + 0.5) as u8;
            data[idx + 3] = (alpha * 255.0 + 0.5) as u8;
        }
    }
    overlay(&art.over, size, &mut data, art.seed);
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_measure_their_distance() {
        assert!((P::Circle((0.0, 0.0), 0.5).d((1.0, 0.0)) - 0.5).abs() < 1e-5);
        assert!(P::Poly(vec![(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]).d((0.0, 0.0)) < -0.49);
        assert!((P::Poly(vec![(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]).d((1.0, 0.0)) - 0.5).abs() < 1e-5);
        assert!((P::Seg((0.0, 0.0), (1.0, 0.0), 0.1, 0.1).d((0.5, 0.3)) - 0.2).abs() < 1e-5);
        assert!(P::Seg((0.0, 0.0), (1.0, 0.0), 0.3, 0.05).d((0.0, 0.0)) < -0.29);
        assert!((P::Box((0.0, 0.0), (0.5, 0.25), 0.0, 0.0).d((1.0, 0.0)) - 0.5).abs() < 1e-5);
        assert!(P::Arc((0.0, 0.0), 0.5, 0.05, 0.05, 0.0, 90.0).d((0.0, 0.5)) < 0.0);
        assert!(P::Arc((0.0, 0.0), 0.5, 0.05, 0.05, 0.0, 90.0).d((0.0, -0.5)) > 0.3);
    }
}
