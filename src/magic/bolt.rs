//! Lightning, as it is seen (after Small Magic's `stroke.js`). A stroke is a real path through the air, not a picture
//! of one: it breaks its way from where it comes to where it strikes, never straight for long and never the same way
//! twice, and forks leave it on the way and die out. It strikes, gutters, strikes again down the same path (the path
//! keeps its big turns and changes its small ones), and what is left of it thins and goes. Whoever it strikes has
//! arcs of it crawling over them for a moment, and it runs out along the ground from where it earths.
//!
//! Every strand of it is a line with a width: white-hot down its middle, its colour round that, drawn toward the eye
//! and never thinner than can be seen, however far off. All of it is one mesh, written again each frame there is any.

use super::{MagicFx, MagicMeshes, Verts};
use crate::world::terrain::Terrain;
use bevy::prelude::*;

const LASTS: f32 = 0.4;
const WIDE: f32 = 0.3;

/// How bright a stroke is, so long after it was cast: it strikes, gutters, strikes again fainter, and what is left goes.
pub fn glare(t: f32) -> f32 {
    if t < 0.055 {
        1.7
    } else if t < 0.09 {
        0.3
    } else if t < 0.15 {
        1.15
    } else if t < 0.185 {
        0.25
    } else if t < LASTS {
        0.75 * (1.0 - (t - 0.185) / (LASTS - 0.185)).powf(1.5)
    } else {
        0.0
    }
}

fn strike_of(t: f32) -> i32 {
    if t < 0.09 {
        0
    } else if t < 0.185 {
        1
    } else {
        2
    }
}

/// Numbers that come the same again from the same seed: what a stroke keeps from one strike to the next.
#[derive(Clone)]
struct R(u32);

impl R {
    fn new(seed: u32) -> Self {
        R(seed.wrapping_mul(2654435761))
    }
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64 / 4294967296.0) as f32
    }
}

/// A broken path from one place to another: each stretch of it is halved and its middle thrown aside, by less each
/// time. Its big turns come from `coarse`, its small ones (from the `split`th halving on) from `fine`.
#[allow(clippy::too_many_arguments)]
fn jag(a: Vec3, b: Vec3, levels: u32, amp: f32, coarse: &mut R, mut fine: Option<&mut R>, split: u32, flat: f32) -> Vec<Vec3> {
    let n = (1usize << levels) + 1;
    let mut out = vec![Vec3::ZERO; n];
    out[0] = a;
    out[n - 1] = b;
    let mut step = n - 1;
    let mut level = 0;
    let mut k = amp;
    while step > 1 {
        let half = step >> 1;
        let mut i = half;
        while i < n - 1 {
            let r: &mut R = if level < split { &mut *coarse } else { fine.as_deref_mut().unwrap_or(&mut *coarse) };
            let mid = (out[i - half] + out[i + half]) * 0.5;
            let (x, y, z) = (r.f() * 2.0 - 1.0, r.f() * 2.0 - 1.0, r.f() * 2.0 - 1.0);
            out[i] = mid + Vec3::new(x * k, y * k * flat, z * k);
            i += step;
        }
        step >>= 1;
        level += 1;
        k *= 0.66;
    }
    out
}

#[derive(Clone)]
pub struct Strand {
    pts: Vec<Vec3>,
    w: (f32, f32),
    p: (f32, f32),
    /// bright in its middle, gone at its ends
    bow: bool,
    /// (a blade's sweep) which way across it lies at each point, and how wide, instead of turned to the eye
    sides: Option<Vec<Vec3>>,
}

fn strand(pts: Vec<Vec3>, w: (f32, f32), p: (f32, f32), bow: bool) -> Strand {
    Strand { pts, w, p, bow, sides: None }
}

#[derive(Clone, Debug)]
pub enum StrokeKind {
    /// from one place to another
    Bolt { a: Vec3, b: Vec3 },
    /// arcs over a body: round `at`, `r` out, from `low` to `high` above it
    Crawl { at: Vec3, r: f32, low: f32, high: f32, many: u32 },
    /// runs out along the ground from `at`
    Earth { at: Vec3, far: f32, many: u32 },
    /// the sweep of a blade: round `at`, `r` out, in the plane of `x` and `y`, from angle `a0` to `a1`, `wide` across,
    /// taking `sweep` seconds to go its length
    Slash { at: Vec3, x: Vec3, y: Vec3, r: f32, a0: f32, a1: f32, wide: f32, sweep: f32 },
}

#[derive(Clone)]
pub struct Stroke {
    pub kind: StrokeKind,
    pub seed: u32,
    pub t: f32,
    pub lasts: f32,
    pub col: Vec3,
    /// seconds before it comes
    pub delay: f32,
    struck: i32,
    strands: Vec<Strand>,
}

impl Stroke {
    pub fn new(kind: StrokeKind, col: Vec3, seed: u32) -> Self {
        let lasts = match kind {
            StrokeKind::Bolt { .. } => LASTS,
            StrokeKind::Crawl { .. } => 0.5,
            StrokeKind::Earth { .. } => 0.42,
            StrokeKind::Slash { sweep, .. } => sweep + 0.26,
        };
        Self { kind, seed, t: 0.0, lasts, col, delay: 0.0, struck: -1, strands: Vec::new() }
    }
    pub fn after(mut self, secs: f32) -> Self {
        self.delay = secs;
        self
    }
    pub fn lasting(mut self, secs: f32) -> Self {
        self.lasts = secs;
        self
    }
}

impl MagicFx {
    /// A stroke of lightning, or arcs of it, or its running out along the ground.
    pub fn stroke(&mut self, s: Stroke) {
        if self.strokes.len() < 48 {
            self.strokes.push(s);
        }
    }
    /// The sweep of a blade round `at` (a chest), toward `facing`: `r` out, `tilt` from the level (radians: + comes
    /// down from the right), over `arc` radians either side, `wide` across, in `col`, taking `sweep` seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn slash(&mut self, at: Vec3, facing: Vec3, r: f32, tilt: f32, arc: f32, wide: f32, col: Vec3, sweep: f32) {
        let f = facing.with_y(0.0).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(f).normalize_or(Vec3::X);
        let y = (side * tilt.cos() + Vec3::Y * tilt.sin()).normalize();
        let seed = self.g.u();
        self.stroke(Stroke::new(StrokeKind::Slash { at, x: f, y, r, a0: arc, a1: -arc, wide, sweep }, col, seed));
    }
    /// Lightning from `a` to `b`, with all that goes with it where it strikes.
    pub fn lightning(&mut self, a: Vec3, b: Vec3, col: Vec3, delay: f32, earth: bool) {
        let seed = self.g.u();
        self.stroke(Stroke::new(StrokeKind::Bolt { a, b }, col, seed).after(delay));
        if earth {
            self.stroke(Stroke::new(StrokeKind::Earth { at: b, far: 2.6, many: 6 }, col, seed ^ 0x55).after(delay + 0.02));
        }
    }
}

fn lift(pts: &mut [Vec3], terrain: Option<&Terrain>) {
    let Some(t) = terrain else { return };
    for p in pts.iter_mut() {
        if p.x < 1200.0 {
            let g = t.height(p.x, p.z) + 0.05;
            if p.y < g {
                p.y = g;
            }
        }
    }
}

fn strike(s: &mut Stroke, terrain: Option<&Terrain>) {
    let StrokeKind::Bolt { a, b } = s.kind else { return };
    let l = a.distance(b);
    let levels = if l > 9.0 { 6 } else if l > 3.5 { 5 } else { 4 };
    let amp = (l * 0.055).clamp(0.12, 0.8);
    let mut fine = R::new(s.seed.wrapping_mul(7).wrapping_add(s.struck as u32 * 131 + 1));
    let thin = if s.struck == 2 { 0.65 } else { 1.0 };
    let mut pts = jag(a, b, levels, amp, &mut R::new(s.seed), Some(&mut fine), 3, 0.8);
    // (it does not go straight there: it leaves rising and to one side, and comes round and down on what it strikes)
    let t = (b - a).normalize_or(Vec3::NEG_Y);
    let mut br = R::new(s.seed.wrapping_add(5));
    let bow = (l * 0.075).clamp(0.25, 0.95);
    let mut p = t.cross(Vec3::Y).normalize_or(Vec3::X) * (br.f() * 2.4 - 1.2) + Vec3::Y * 0.8;
    p = (p - t * p.dot(t)).normalize_or(Vec3::X);
    let n = pts.len();
    for (i, q) in pts.iter_mut().enumerate().take(n - 1).skip(1) {
        let k = (std::f32::consts::PI * (i as f32 / (n - 1) as f32).powf(0.65)).sin() * bow;
        *q += p * k;
    }
    lift(&mut pts, terrain);
    let trunk = pts.clone();
    s.strands = vec![strand(pts, (WIDE * thin, WIDE * thin), (1.0, 1.0), false)];
    let forks = if s.struck == 0 { 3 + (l / 5.0).floor().min(3.0) as u32 } else { (2 - s.struck + 1).max(0) as u32 };
    for k in 0..forks {
        let mut r = R::new(s.seed.wrapping_add(1000 + k * 17));
        let i = ((n - 1) as f32 * (0.22 + 0.6 * r.f())) as usize;
        let far = (l * (0.1 + 0.16 * r.f())).clamp(0.7, 4.2);
        let lean = 0.45 + 0.55 * r.f();
        // (it leaves the trunk at an angle, going on the way the stroke goes, and rather up than down)
        let mut pp = Vec3::new(r.f() * 2.0 - 1.0, r.f() * 1.6 - 0.5, r.f() * 2.0 - 1.0);
        pp = (pp - t * pp.dot(t)).normalize_or(Vec3::X);
        let fa = trunk[i];
        let fb = fa + t * lean.cos() * far + pp * lean.sin() * far;
        let mut fork = jag(fa, fb, 4, far * 0.13, &mut r, Some(&mut fine), 2, 0.8);
        lift(&mut fork, terrain);
        // (and a fork of its own, now and then)
        if s.struck == 0 && r.f() < 0.5 {
            let j = 5 + (r.f() * 6.0) as usize;
            let short = far * (0.3 + 0.3 * r.f());
            let ta = fork[j.min(fork.len() - 1)];
            let tp = Vec3::new(r.f() * 2.0 - 1.0, r.f() * 1.4 - 0.4, r.f() * 2.0 - 1.0).normalize_or(Vec3::Y);
            let tb = ta + t * short * 0.6 + tp * short * 0.8;
            let mut twig = jag(ta, tb, 3, short * 0.14, &mut r, Some(&mut fine), 1, 0.8);
            lift(&mut twig, terrain);
            s.strands.push(strand(twig, (WIDE * 0.35, WIDE * 0.18), (0.4, 0.0), false));
        }
        s.strands.push(strand(fork, (WIDE * 0.6 * thin, WIDE * 0.22), (0.62, 0.0), false));
    }
}

fn sweep(s: &mut Stroke) {
    let StrokeKind::Slash { at, x, y, r, a0, a1, wide, .. } = s.kind else { return };
    let n = 24;
    let mut pts = Vec::with_capacity(n + 1);
    let mut sides = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let a = a0 + (a1 - a0) * k;
        let d = x * a.cos() + y * a.sin();
        // (broadest a little past its middle, a point at each end)
        let w = wide * (std::f32::consts::PI * k.powf(0.8)).sin().max(0.0).powf(0.7);
        pts.push(at + d * (r - w * 0.5));
        sides.push(d * w * 0.5);
    }
    s.strands = vec![Strand { pts, w: (1.0, 1.0), p: (1.0, 1.0), bow: false, sides: Some(sides) }];
}

fn crawl_over(s: &mut Stroke) {
    let StrokeKind::Crawl { at, r: rad, low, high, many } = s.kind else { return };
    let mut r = R::new(s.seed.wrapping_add(s.struck as u32 * 53));
    let left = 1.0 - s.t / s.lasts;
    s.strands.clear();
    let count = (many as f32 * (0.4 + 0.6 * left)).ceil() as u32;
    for _ in 0..count {
        let a0 = r.f() * std::f32::consts::TAU;
        let a1 = a0 + (0.7 + 1.5 * r.f()) * if r.f() < 0.5 { -1.0 } else { 1.0 };
        let y0 = low + (high - low) * r.f();
        let y1 = (y0 + (r.f() * 2.0 - 1.0) * (high - low) * 0.7).clamp(low, high);
        let pa = at + Vec3::new(a0.cos() * rad, y0, a0.sin() * rad);
        let pb = at + Vec3::new(a1.cos() * rad, y1, a1.sin() * rad);
        let wide = (rad * 0.3).min(0.075);
        let mut pts = jag(pa, pb, 3, rad * 0.42, &mut r, None, 0, 1.0);
        // (it keeps to their outside: no part of it through the middle of them)
        let n = pts.len();
        for q in pts.iter_mut().take(n - 1).skip(1) {
            let d = Vec2::new(q.x - at.x, q.z - at.z);
            let len = d.length().max(1e-3);
            let out = len.max(rad * 0.92) / len;
            q.x = at.x + d.x * out;
            q.z = at.z + d.y * out;
        }
        s.strands.push(strand(pts, (wide, wide), (1.0, 1.0), true));
    }
}

fn earth(s: &mut Stroke, terrain: Option<&Terrain>) {
    let StrokeKind::Earth { at, far, many } = s.kind else { return };
    let mut r = R::new(s.seed.wrapping_add(s.struck as u32 * 71));
    let mut fr = R::new(s.seed);
    let grown = (0.45 + 0.3 * s.struck as f32).min(1.0);
    s.strands.clear();
    for k in 0..many {
        let a = (k as f32 + fr.f()) / many as f32 * std::f32::consts::TAU;
        let d = far * (0.55 + 0.45 * fr.f()) * grown;
        let pb = at + Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        let mut pts = jag(at, pb, 3, d * 0.2, &mut r, None, 0, 0.0);
        for q in pts.iter_mut() {
            let g = terrain.filter(|_| q.x < 1200.0).map(|t| t.height(q.x, q.z)).unwrap_or(at.y);
            q.y = g + 0.07 + 0.1 * r.f();
        }
        s.strands.push(strand(pts, (0.1, 0.04), (0.85, 0.0), false));
    }
}

pub fn tick_strokes(time: Res<Time>, mut fx: ResMut<MagicFx>, terrain: Option<Res<Terrain>>) {
    let dt = time.delta_secs();
    let terrain = terrain.as_deref();
    fx.strokes.retain_mut(|s| {
        if s.delay > 0.0 {
            s.delay -= dt;
            return true;
        }
        s.t += dt;
        if s.t >= s.lasts {
            return false;
        }
        let struck = match s.kind {
            StrokeKind::Bolt { .. } => strike_of(s.t),
            StrokeKind::Slash { .. } => 0,
            // (the arcs over a body come new several times over as long as it lasts)
            _ => (s.t / 0.07) as i32,
        };
        if struck != s.struck {
            s.struck = struck;
            match s.kind {
                StrokeKind::Bolt { .. } => strike(s, terrain),
                StrokeKind::Crawl { .. } => crawl_over(s),
                StrokeKind::Earth { .. } => earth(s, terrain),
                StrokeKind::Slash { .. } => sweep(s),
            }
        }
        true
    });
}

#[derive(Default)]
pub struct BoltScratch(Verts);

pub fn write_strokes(
    mut fx: ResMut<MagicFx>,
    mm: Option<Res<MagicMeshes>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vis: Query<&mut Visibility>,
    cams: Query<&GlobalTransform, (With<Camera3d>, Without<crate::coop::CoopCam>)>,
    mut scratch: Local<BoltScratch>,
    mut rng: Local<u32>,
) {
    let Some(mm) = mm else { return };
    let Ok(mut v) = vis.get_mut(mm.bolts.0) else { return };
    let eye = cams.iter().next().map(|c| c.translation()).unwrap_or(Vec3::ZERO);
    let out = &mut scratch.0;
    out.clear();
    for s in fx.strokes.iter().filter(|s| s.delay <= 0.0) {
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let flicker = (*rng >> 8) as f32 / 16777216.0;
        let (power, kind, head) = match s.kind {
            StrokeKind::Bolt { .. } => (glare(s.t) * (0.9 + 0.2 * flicker), 0.0, 0.0),
            StrokeKind::Slash { sweep, .. } => ((1.0 - s.t / s.lasts).max(0.0).powf(0.8), 2.0, (s.t / sweep.max(1e-3)).min(1.0) * 1.04),
            _ => ((1.0 - s.t / s.lasts).max(0.0).powf(0.7) * (0.6 + 0.8 * flicker), 0.0, 0.0),
        };
        if power <= 0.01 {
            continue;
        }
        for st in &s.strands {
            let n = st.pts.len();
            if n < 2 {
                continue;
            }
            let len: f32 = st.pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            let base = out.pos.len() as u32;
            for i in 0..n {
                let u = i as f32 / (n - 1) as f32;
                let p = st.pts[i];
                let to_eye = eye - p;
                let (side, w) = if let Some(sd) = &st.sides {
                    (sd[i], 1.0)
                } else {
                    let tan = (st.pts[(i + 1).min(n - 1)] - st.pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
                    (tan.cross(to_eye).normalize_or(Vec3::X), (st.w.0 + (st.w.1 - st.w.0) * u).max(to_eye.length() * 0.0022))
                };
                let mut pw = power * (st.p.0 + (st.p.1 - st.p.0) * u);
                if st.bow {
                    pw *= (std::f32::consts::PI * u).sin();
                }
                let a = [s.col.x, s.col.y, s.col.z, pw];
                let b = [kind, len, (s.seed % 97) as f32, head];
                out.pos.push((p + side * w).to_array());
                out.uv.push([-1.0, u]);
                out.a.push(a);
                out.b.push(b);
                out.pos.push((p - side * w).to_array());
                out.uv.push([1.0, u]);
                out.a.push(a);
                out.b.push(b);
            }
            for i in 0..(n as u32 - 1) {
                let k = base + i * 2;
                out.idx.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
        }
    }
    // the lines bolts draw behind them in flight
    for (pts, col, wide) in fx.tracers.drain(..) {
        let n = pts.len();
        if n < 2 {
            continue;
        }
        let len: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
        let base = out.pos.len() as u32;
        for (i, p) in pts.iter().enumerate() {
            let u = i as f32 / (n - 1) as f32;
            let tan = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            let to_eye = eye - *p;
            let side = tan.cross(to_eye).normalize_or(Vec3::X);
            let w = (wide * (0.35 + 0.65 * u)).max(to_eye.length() * 0.0018);
            let a = [col.x, col.y, col.z, 1.0];
            let b = [3.0, len, 0.0, 0.0];
            out.pos.push((*p + side * w).to_array());
            out.uv.push([-1.0, u]);
            out.a.push(a);
            out.b.push(b);
            out.pos.push((*p - side * w).to_array());
            out.uv.push([1.0, u]);
            out.a.push(a);
            out.b.push(b);
        }
        for i in 0..(n as u32 - 1) {
            let k = base + i * 2;
            out.idx.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    if out.idx.is_empty() && fx.warm > 0 {
        super::speck(out, false);
    }
    if out.idx.is_empty() {
        if *v != Visibility::Hidden {
            *v = Visibility::Hidden;
        }
        return;
    }
    if let Some(mut mesh) = meshes.get_mut(&mm.bolts.1) {
        out.write(&mut mesh, &mut v);
    }
}
