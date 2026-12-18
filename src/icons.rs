//! Painted medallion icons for abilities, items and talents.
//!
//! Every ability has a sign of its own. A few are shown as paintings: the spell medallions are from Small Magic by
//! Patch (version 2.2.1, MIT licence; see CREDITS.md), each used for one ability only. All others are painted here
//! (`spells` says what each shows, `paint` paints it) in the same frame, the bronze rune ring with its leaves taken
//! from one of those medallions: a dark painted ground with the element's glow in it, and the sign over it as things
//! in their materials, lit from the upper left. A talent shows the ability it teaches or betters, or its own glyph
//! drawn in light, with a badge for what it does (`talent_image`). Items' simpler signs (`paint`, below) are drawn in light.

use crate::data::abilities::Glyph;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const SIZE: u32 = 160;

mod paint;
#[cfg(test)]
mod sheet;
mod spells;

#[derive(Clone, Copy)]
enum Prim {
    Circle(f32, f32, f32),
    Ring(f32, f32, f32, f32),
    Line(f32, f32, f32, f32, f32),
    Tri(f32, f32, f32, f32, f32, f32),
    Star(f32, f32, f32, f32, u32),
    Rect(f32, f32, f32, f32),
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (pax, pay) = (px - ax, py - ay);
    let (bax, bay) = (bx - ax, by - ay);
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-6)).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}

fn sd_tri(px: f32, py: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let cross = |o: (f32, f32), p: (f32, f32), q: (f32, f32)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
    let p = (px, py);
    let d1 = cross(a, b, p);
    let d2 = cross(b, c, p);
    let d3 = cross(c, a, p);
    let inside = (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0);
    let e = sd_segment(px, py, a.0, a.1, b.0, b.1)
        .min(sd_segment(px, py, b.0, b.1, c.0, c.1))
        .min(sd_segment(px, py, c.0, c.1, a.0, a.1));
    if inside { -e } else { e }
}

fn sd_star(px: f32, py: f32, cx: f32, cy: f32, r_out: f32, r_in: f32, n: u32) -> f32 {
    let mut pts = Vec::with_capacity((n * 2) as usize);
    for i in 0..n * 2 {
        let a = i as f32 / (n * 2) as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let r = if i % 2 == 0 { r_out } else { r_in };
        pts.push((cx + a.cos() * r, cy + a.sin() * r));
    }
    let mut d = f32::MAX;
    for i in 0..pts.len() {
        let t = sd_tri(px, py, (cx, cy), pts[i], pts[(i + 1) % pts.len()]);
        d = d.min(t);
    }
    d
}

fn prim_sd(p: &Prim, x: f32, y: f32) -> f32 {
    match *p {
        Prim::Circle(cx, cy, r) => ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r,
        Prim::Ring(cx, cy, r, w) => (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r).abs() - w,
        Prim::Line(ax, ay, bx, by, w) => sd_segment(x, y, ax, ay, bx, by) - w,
        Prim::Tri(ax, ay, bx, by, cx, cy) => sd_tri(x, y, (ax, ay), (bx, by), (cx, cy)),
        Prim::Star(cx, cy, ro, ri, n) => sd_star(x, y, cx, cy, ro, ri, n),
        Prim::Rect(cx, cy, hw, hh) => {
            let dx = (x - cx).abs() - hw;
            let dy = (y - cy).abs() - hh;
            dx.max(dy).min(0.0) + (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt()
        }
    }
}

fn glyph_prims(g: Glyph) -> Vec<Prim> {
    use Prim::*;
    match g {
        Glyph::Flame => vec![
            Tri(-0.32, 0.25, 0.32, 0.25, 0.05, -0.62),
            Circle(0.0, 0.25, 0.32),
            Tri(-0.3, 0.1, -0.05, 0.1, -0.32, -0.35),
            Tri(0.1, 0.1, 0.32, 0.1, 0.3, -0.3),
        ],
        Glyph::Snowflake => {
            let mut v = Vec::new();
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::PI / 3.0;
                let (s, c) = a.sin_cos();
                v.push(Line(0.0, 0.0, c * 0.6, s * 0.6, 0.06));
                v.push(Line(c * 0.35, s * 0.35, c * 0.35 + (a + 0.8).cos() * 0.18, s * 0.35 + (a + 0.8).sin() * 0.18, 0.045));
                v.push(Line(c * 0.35, s * 0.35, c * 0.35 + (a - 0.8).cos() * 0.18, s * 0.35 + (a - 0.8).sin() * 0.18, 0.045));
            }
            v
        }
        Glyph::Star => vec![Star(0.0, 0.0, 0.62, 0.22, 4), Circle(0.0, 0.0, 0.12)],
        Glyph::Burst => vec![Star(0.0, 0.0, 0.66, 0.3, 8), Circle(0.0, 0.0, 0.22)],
        Glyph::Bolt => vec![Tri(0.15, -0.65, -0.3, 0.08, 0.05, 0.08), Tri(-0.05, -0.08, 0.3, -0.08, -0.15, 0.65)],
        Glyph::Arrow => vec![Line(-0.5, 0.5, 0.4, -0.4, 0.06), Tri(0.55, -0.55, 0.18, -0.4, 0.4, -0.18), Line(-0.5, 0.5, -0.62, 0.3, 0.05), Line(-0.5, 0.5, -0.3, 0.62, 0.05)],
        Glyph::Arrows => vec![
            Line(-0.55, 0.35, 0.3, -0.5, 0.05), Tri(0.42, -0.62, 0.12, -0.48, 0.28, -0.32),
            Line(-0.35, 0.55, 0.5, -0.3, 0.05), Tri(0.62, -0.42, 0.32, -0.28, 0.48, -0.12),
        ],
        Glyph::Sword => vec![Tri(0.0, -0.7, -0.1, 0.25, 0.1, 0.25), Rect(0.0, 0.0, 0.07, 0.25), Rect(0.0, 0.3, 0.3, 0.06), Rect(0.0, 0.48, 0.06, 0.14), Circle(0.0, 0.64, 0.08)],
        Glyph::Swords => vec![
            Line(-0.45, 0.45, 0.45, -0.45, 0.07), Line(0.45, 0.45, -0.45, -0.45, 0.07),
            Line(-0.55, 0.25, -0.25, 0.55, 0.06), Line(0.55, 0.25, 0.25, 0.55, 0.06),
        ],
        Glyph::Shield => vec![Tri(-0.48, -0.45, 0.48, -0.45, 0.0, 0.66), Rect(0.0, -0.32, 0.48, 0.18)],
        Glyph::Swirl => vec![Ring(0.0, 0.0, 0.5, 0.07), Ring(0.1, -0.05, 0.28, 0.06), Circle(0.15, -0.08, 0.1), Tri(0.5, 0.0, 0.62, 0.25, 0.3, 0.2)],
        Glyph::Leaf => vec![Circle(0.0, 0.0, 0.42), Tri(-0.3, -0.25, 0.3, -0.25, 0.0, -0.7), Line(0.0, 0.62, 0.0, -0.4, 0.05)],
        Glyph::Skull => vec![Circle(0.0, -0.12, 0.45), Rect(0.0, 0.32, 0.25, 0.16)],
        Glyph::Heart => vec![Circle(-0.22, -0.12, 0.28), Circle(0.22, -0.12, 0.28), Tri(-0.48, 0.0, 0.48, 0.0, 0.0, 0.58)],
        Glyph::Ring => vec![Ring(0.0, 0.0, 0.45, 0.1)],
        Glyph::Meteor => vec![Circle(0.25, 0.25, 0.28), Tri(0.05, 0.05, 0.45, 0.45, -0.6, -0.6), Line(-0.2, 0.45, -0.6, 0.1, 0.04)],
        Glyph::Sheep => vec![Circle(0.0, 0.05, 0.4), Circle(-0.3, -0.12, 0.25), Circle(0.3, -0.12, 0.25), Circle(0.45, 0.2, 0.18), Rect(-0.2, 0.5, 0.05, 0.12), Rect(0.2, 0.5, 0.05, 0.12)],
        Glyph::Paw => vec![Circle(0.0, 0.2, 0.3), Circle(-0.35, -0.2, 0.13), Circle(-0.12, -0.42, 0.13), Circle(0.12, -0.42, 0.13), Circle(0.35, -0.2, 0.13)],
        Glyph::Boot => vec![Rect(-0.1, -0.15, 0.2, 0.42), Rect(0.12, 0.38, 0.42, 0.15)],
        Glyph::Eye => vec![Ring(0.0, 0.0, 0.48, 0.06), Circle(0.0, 0.0, 0.2)],
        Glyph::Drop => vec![Circle(0.0, 0.2, 0.36), Tri(-0.33, 0.1, 0.33, 0.1, 0.0, -0.62)],
        Glyph::Fist => vec![Rect(0.0, 0.05, 0.38, 0.32), Rect(-0.18, -0.35, 0.18, 0.12), Rect(0.18, -0.35, 0.18, 0.12)],
        Glyph::Crown => vec![Rect(0.0, 0.3, 0.5, 0.14), Tri(-0.5, 0.2, -0.2, 0.2, -0.45, -0.45), Tri(-0.18, 0.2, 0.18, 0.2, 0.0, -0.6), Tri(0.2, 0.2, 0.5, 0.2, 0.45, -0.45)],
        Glyph::Trap => vec![Ring(0.0, 0.0, 0.45, 0.06), Line(-0.45, 0.0, 0.45, 0.0, 0.05), Tri(-0.4, -0.05, -0.2, -0.05, -0.3, -0.4), Tri(-0.1, -0.05, 0.1, -0.05, 0.0, -0.45), Tri(0.2, -0.05, 0.4, -0.05, 0.3, -0.4)],
        Glyph::Potion => vec![Circle(0.0, 0.2, 0.38), Rect(0.0, -0.32, 0.12, 0.2), Rect(0.0, -0.55, 0.18, 0.06)],
        Glyph::Coin => vec![Ring(0.0, 0.0, 0.45, 0.08), Rect(0.0, 0.0, 0.06, 0.28)],
        Glyph::Rune => vec![Line(0.0, -0.55, 0.0, 0.55, 0.06), Line(0.0, -0.2, 0.35, -0.5, 0.05), Line(0.0, 0.1, -0.35, -0.2, 0.05), Ring(0.0, 0.0, 0.62, 0.03)],
        Glyph::Helm => vec![Circle(0.0, 0.0, 0.45), Rect(0.0, 0.25, 0.45, 0.2), Rect(0.0, 0.05, 0.06, 0.3)],
        Glyph::Chest => vec![Rect(0.0, 0.05, 0.36, 0.5), Rect(-0.42, -0.25, 0.14, 0.22), Rect(0.42, -0.25, 0.14, 0.22)],
        Glyph::Gem => vec![Tri(-0.45, -0.1, 0.45, -0.1, 0.0, 0.6), Rect(0.0, -0.25, 0.3, 0.15), Tri(-0.45, -0.1, -0.3, -0.4, -0.3, -0.1), Tri(0.45, -0.1, 0.3, -0.4, 0.3, -0.1)],
        Glyph::Staff => vec![Line(-0.45, 0.6, 0.3, -0.3, 0.06), Circle(0.38, -0.4, 0.17), Ring(0.38, -0.4, 0.28, 0.04)],
        Glyph::Crossbow => vec![Line(-0.5, 0.0, 0.5, 0.0, 0.05), Line(0.0, -0.55, 0.0, 0.55, 0.06), Line(-0.5, 0.0, 0.0, 0.5, 0.03), Line(0.5, 0.0, 0.0, 0.5, 0.03)],
        Glyph::Book => vec![Rect(-0.24, 0.0, 0.24, 0.45), Rect(0.24, 0.0, 0.24, 0.45)],
        Glyph::Hands => vec![Rect(0.0, 0.15, 0.32, 0.35), Rect(-0.22, -0.32, 0.08, 0.18), Rect(0.0, -0.36, 0.08, 0.2), Rect(0.22, -0.32, 0.08, 0.18), Rect(-0.4, 0.05, 0.08, 0.18)],
        Glyph::Legs => vec![Rect(-0.18, 0.08, 0.14, 0.52), Rect(0.18, 0.08, 0.14, 0.52), Rect(0.0, -0.42, 0.34, 0.1)],
        Glyph::Shoulder => vec![Circle(-0.32, 0.0, 0.3), Circle(0.32, 0.0, 0.3), Rect(0.0, 0.25, 0.6, 0.1)],
        Glyph::Ring2 => vec![Ring(0.0, 0.12, 0.36, 0.08), Tri(-0.16, -0.28, 0.16, -0.28, 0.0, -0.56)],
        Glyph::Amulet => vec![Ring(0.0, -0.2, 0.42, 0.04), Circle(0.0, 0.35, 0.2), Star(0.0, 0.35, 0.3, 0.12, 4)],
        Glyph::Scroll => vec![Rect(0.0, 0.0, 0.32, 0.45), Circle(0.0, -0.45, 0.12), Circle(0.0, 0.45, 0.12)],
        Glyph::Bag => vec![Circle(0.0, 0.18, 0.42), Rect(0.0, -0.3, 0.2, 0.12), Line(-0.2, -0.42, 0.2, -0.42, 0.05)],
        Glyph::Feather => vec![Line(-0.45, 0.55, 0.35, -0.45, 0.04), Tri(-0.2, 0.25, 0.42, -0.55, 0.1, 0.25), Tri(-0.3, 0.3, -0.3, -0.2, 0.3, -0.4)],
        Glyph::Horse => vec![Circle(0.1, 0.1, 0.36), Rect(-0.3, -0.25, 0.14, 0.32), Circle(-0.4, -0.48, 0.18)],
        Glyph::Hearth => vec![Tri(-0.5, 0.0, 0.5, 0.0, 0.0, -0.55), Rect(0.0, 0.3, 0.38, 0.3), Circle(0.0, 0.32, 0.12)],
        Glyph::Food => vec![Circle(0.0, 0.1, 0.42), Rect(0.0, -0.32, 0.45, 0.1)],
        Glyph::Bone => vec![Line(-0.4, 0.4, 0.4, -0.4, 0.08), Circle(-0.48, 0.32, 0.1), Circle(-0.32, 0.48, 0.1), Circle(0.48, -0.32, 0.1), Circle(0.32, -0.48, 0.1)],
        Glyph::Web => vec![Ring(0.0, 0.0, 0.2, 0.03), Ring(0.0, 0.0, 0.42, 0.03), Line(-0.6, 0.0, 0.6, 0.0, 0.03), Line(0.0, -0.6, 0.0, 0.6, 0.03), Line(-0.42, -0.42, 0.42, 0.42, 0.03), Line(0.42, -0.42, -0.42, 0.42, 0.03)],
        Glyph::Mushroom => vec![Circle(0.0, -0.05, 0.48), Rect(0.0, 0.32, 0.14, 0.28)],
        Glyph::Herb => vec![Line(0.0, 0.6, 0.0, -0.2, 0.05), Circle(-0.2, -0.2, 0.18), Circle(0.2, -0.2, 0.18), Circle(0.0, -0.42, 0.18)],
        // ---- the specialisations' abilities
        Glyph::Parry => {
            // a blade turned aside under an arc of steel
            let mut v = vec![Line(-0.45, 0.55, 0.38, -0.42, 0.06), Tri(0.52, -0.56, 0.26, -0.44, 0.42, -0.28), Line(-0.58, 0.3, -0.25, 0.62, 0.05)];
            for k in 0..9 {
                let a = (200.0 + k as f32 * 17.5f32).to_radians();
                v.push(Circle(a.cos() * 0.62, a.sin() * 0.62, 0.055 - (k as f32 - 4.0).abs() * 0.006));
            }
            v
        }
        Glyph::Rush => vec![
            Tri(0.66, 0.0, 0.18, -0.1, 0.18, 0.1), Rect(-0.02, 0.0, 0.22, 0.055), Rect(-0.26, 0.0, 0.04, 0.2), Rect(-0.4, 0.0, 0.1, 0.04),
            Line(-0.72, -0.32, -0.28, -0.32, 0.03), Line(-0.62, 0.32, -0.18, 0.32, 0.03), Line(-0.5, -0.52, -0.12, -0.52, 0.025), Line(-0.44, 0.52, -0.06, 0.52, 0.025),
        ],
        Glyph::Cuts => vec![
            Tri(-0.62, 0.05, 0.55, -0.42, -0.55, 0.14), Tri(-0.58, 0.38, 0.6, -0.1, -0.5, 0.47), Tri(-0.5, 0.68, 0.62, 0.22, -0.44, 0.76),
        ],
        Glyph::Horn => vec![
            Tri(-0.62, -0.02, -0.55, 0.16, 0.34, -0.36), Circle(-0.6, 0.07, 0.1), Ring(0.4, -0.38, 0.17, 0.06), Circle(0.4, -0.38, 0.08),
            Line(0.18, 0.08, 0.3, 0.28, 0.03), Line(0.32, 0.02, 0.52, 0.18, 0.03), Line(0.6, -0.08, 0.72, 0.12, 0.03),
        ],
        Glyph::ShieldThrow => vec![
            Tri(-0.06, -0.32, 0.62, -0.32, 0.28, 0.5), Rect(0.28, -0.24, 0.34, 0.1),
            Line(-0.72, -0.18, -0.24, -0.18, 0.035), Line(-0.66, 0.08, -0.2, 0.08, 0.035), Line(-0.56, 0.32, -0.16, 0.32, 0.03),
        ],
        Glyph::Tower => vec![
            Rect(0.0, 0.18, 0.34, 0.44), Rect(-0.26, -0.36, 0.09, 0.12), Rect(0.0, -0.36, 0.09, 0.12), Rect(0.26, -0.36, 0.09, 0.12), Rect(0.0, -0.22, 0.4, 0.05),
        ],
        Glyph::Stars => vec![
            Star(-0.34, -0.36, 0.3, 0.1, 4), Star(0.12, 0.02, 0.25, 0.09, 4), Star(0.46, 0.4, 0.2, 0.07, 4),
            Line(-0.6, -0.62, -0.42, -0.44, 0.025), Line(-0.18, -0.24, -0.02, -0.08, 0.025), Line(0.26, 0.16, 0.38, 0.28, 0.025),
        ],
        Glyph::Beam => vec![Rect(0.0, -0.12, 0.1, 0.5), Star(0.0, -0.58, 0.2, 0.07, 4), Ring(0.0, 0.48, 0.34, 0.05), Circle(0.0, 0.48, 0.12)],
        Glyph::Vortex => vec![
            Ring(0.0, 0.0, 0.56, 0.035), Ring(0.04, -0.03, 0.38, 0.05), Ring(0.06, -0.05, 0.2, 0.06), Circle(0.07, -0.06, 0.08),
            Tri(0.56, 0.0, 0.7, 0.2, 0.4, 0.16), Tri(-0.34, 0.05, -0.44, -0.16, -0.22, -0.1),
        ],
        Glyph::Hourglass => vec![
            Tri(-0.38, -0.52, 0.38, -0.52, 0.0, -0.02), Tri(-0.38, 0.52, 0.38, 0.52, 0.0, 0.02), Rect(0.0, -0.6, 0.48, 0.06), Rect(0.0, 0.6, 0.48, 0.06),
            Line(-0.44, -0.6, -0.44, 0.6, 0.03), Line(0.44, -0.6, 0.44, 0.6, 0.03),
        ],
        Glyph::Shackle => vec![
            Ring(0.0, -0.12, 0.38, 0.06), Line(0.0, -0.12, 0.0, -0.38, 0.04), Line(0.0, -0.12, 0.2, -0.02, 0.04),
            Ring(-0.3, 0.42, 0.13, 0.045), Ring(0.0, 0.5, 0.13, 0.045), Ring(0.3, 0.42, 0.13, 0.045),
        ],
        Glyph::Clock => vec![
            Ring(0.0, 0.0, 0.5, 0.06), Line(0.0, 0.0, 0.0, -0.34, 0.045), Line(0.0, 0.0, 0.24, 0.12, 0.045),
            Line(-0.66, -0.52, -0.22, -0.12, 0.03), Line(-0.22, -0.12, -0.06, 0.26, 0.03), Line(-0.06, 0.26, 0.38, 0.6, 0.03),
        ],
        Glyph::Fang => vec![
            Tri(-0.46, -0.42, -0.1, -0.42, -0.3, 0.52), Tri(0.1, -0.42, 0.46, -0.42, 0.3, 0.52), Rect(0.0, -0.5, 0.56, 0.09),
            Tri(-0.06, -0.42, 0.06, -0.42, 0.0, -0.1),
        ],
        Glyph::Bear => vec![
            Circle(0.0, 0.06, 0.42), Circle(-0.36, -0.36, 0.16), Circle(0.36, -0.36, 0.16), Rect(0.0, 0.34, 0.2, 0.14),
        ],
        Glyph::Antlers => {
            let mut v = vec![Circle(0.0, 0.34, 0.2), Tri(-0.12, 0.44, 0.12, 0.44, 0.0, 0.66)];
            for side in [-1.0f32, 1.0] {
                v.extend([
                    Line(side * 0.1, 0.22, side * 0.36, -0.42, 0.045),
                    Line(side * 0.22, -0.08, side * 0.58, -0.18, 0.035),
                    Line(side * 0.3, -0.28, side * 0.22, -0.62, 0.035),
                    Line(side * 0.36, -0.42, side * 0.6, -0.56, 0.03),
                ]);
            }
            v
        }
        Glyph::Target => vec![
            Ring(0.0, 0.0, 0.42, 0.05), Ring(0.0, 0.0, 0.2, 0.035), Circle(0.0, 0.0, 0.06),
            Line(-0.68, 0.0, -0.26, 0.0, 0.04), Line(0.26, 0.0, 0.68, 0.0, 0.04), Line(0.0, -0.68, 0.0, -0.26, 0.04), Line(0.0, 0.26, 0.0, 0.68, 0.04),
        ],
        Glyph::TwinArrow => vec![
            Line(-0.55, 0.45, 0.32, -0.42, 0.06), Tri(0.5, -0.6, 0.12, -0.46, 0.36, -0.22),
            Line(-0.3, 0.62, 0.42, -0.1, 0.025), Tri(0.6, -0.28, 0.32, -0.18, 0.5, 0.0),
            Line(-0.55, 0.45, -0.66, 0.25, 0.04), Line(-0.55, 0.45, -0.35, 0.56, 0.04),
        ],
        Glyph::Moon => {
            let mut v = vec![Star(0.42, -0.42, 0.16, 0.05, 4), Star(0.52, 0.2, 0.1, 0.035, 4)];
            for k in 0..11 {
                let t = k as f32 / 10.0;
                let a = (110.0 + t * 140.0f32).to_radians();
                v.push(Circle(0.12 + a.cos() * 0.4, a.sin() * 0.4, 0.06 + 0.16 * (1.0 - (t * 2.0 - 1.0).abs())));
            }
            v
        }
        Glyph::Totem => vec![
            Rect(0.0, 0.12, 0.14, 0.56), Rect(0.0, -0.22, 0.28, 0.1), Rect(0.0, 0.16, 0.24, 0.07),
            Tri(-0.5, -0.5, -0.16, -0.32, -0.16, -0.14), Tri(0.5, -0.5, 0.16, -0.32, 0.16, -0.14), Circle(0.0, -0.52, 0.12),
        ],
        Glyph::Orb => {
            let mut v = vec![Circle(0.0, 0.0, 0.28), Ring(0.0, 0.0, 0.38, 0.025)];
            for k in 0..7 {
                let a = k as f32 / 7.0 * std::f32::consts::TAU + 0.3;
                let (s, c) = a.sin_cos();
                v.push(Line(c * 0.44, s * 0.44, c * 0.64 + s * 0.08, s * 0.64 - c * 0.08, 0.03));
            }
            v
        }
        Glyph::Cloud => vec![
            Circle(-0.28, -0.16, 0.24), Circle(0.06, -0.3, 0.3), Circle(0.36, -0.1, 0.22), Rect(0.04, -0.02, 0.5, 0.12),
            Tri(0.08, 0.14, -0.18, 0.44, 0.02, 0.42), Tri(-0.02, 0.38, 0.16, 0.38, -0.12, 0.7),
        ],
        Glyph::Spirit => vec![
            Circle(0.0, -0.22, 0.34), Rect(0.0, 0.12, 0.34, 0.3),
            Tri(-0.34, 0.4, -0.12, 0.4, -0.3, 0.66), Tri(-0.1, 0.4, 0.12, 0.4, 0.0, 0.62), Tri(0.12, 0.4, 0.34, 0.4, 0.3, 0.66),
        ],
        Glyph::Ward => vec![
            Line(-0.5, -0.45, 0.5, -0.45, 0.05), Line(-0.5, -0.45, 0.0, 0.66, 0.05), Line(0.5, -0.45, 0.0, 0.66, 0.05),
            Line(0.0, -0.3, 0.0, 0.3, 0.045), Line(-0.2, -0.12, 0.2, -0.12, 0.04), Circle(0.0, 0.08, 0.08),
        ],
        Glyph::Wave => vec![
            Line(-0.66, 0.42, -0.32, 0.22, 0.05), Line(-0.32, 0.22, 0.0, 0.42, 0.05), Line(0.0, 0.42, 0.32, 0.22, 0.05), Line(0.32, 0.22, 0.66, 0.42, 0.05),
            Ring(0.08, -0.16, 0.3, 0.055), Circle(0.2, -0.1, 0.09), Tri(-0.22, -0.12, -0.42, 0.18, -0.14, 0.12),
        ],
        Glyph::Tree => vec![
            Circle(0.0, -0.26, 0.36), Circle(-0.3, -0.02, 0.24), Circle(0.3, -0.02, 0.24), Rect(0.0, 0.38, 0.08, 0.26), Rect(0.0, 0.62, 0.36, 0.04),
        ],
        Glyph::Flower => {
            let mut v = vec![Circle(0.0, 0.0, 0.13)];
            for k in 0..5 {
                let a = k as f32 / 5.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                v.push(Circle(a.cos() * 0.32, a.sin() * 0.32, 0.2));
            }
            v
        }
        Glyph::Sprout => vec![
            Line(0.0, 0.6, 0.0, -0.05, 0.05), Circle(-0.24, -0.08, 0.17), Tri(-0.04, -0.05, -0.44, -0.12, -0.3, 0.06),
            Circle(0.24, -0.3, 0.2), Tri(0.04, -0.15, 0.4, -0.42, 0.42, -0.16), Rect(0.0, 0.6, 0.46, 0.05), Ring(0.0, 0.6, 0.62, 0.02),
        ],
        Glyph::Roar => vec![
            Tri(-0.6, -0.42, 0.5, -0.18, -0.6, -0.04), Tri(-0.6, 0.1, 0.42, 0.3, -0.6, 0.38),
            Tri(0.1, -0.24, 0.22, -0.22, 0.14, -0.08), Tri(0.06, 0.24, 0.18, 0.26, 0.14, 0.12),
            Line(0.52, -0.08, 0.64, 0.06, 0.03), Line(0.6, -0.28, 0.74, -0.14, 0.03), Line(0.58, 0.16, 0.7, 0.3, 0.03),
        ],
        Glyph::Claw => vec![
            Tri(-0.5, -0.6, -0.38, -0.62, -0.18, 0.58), Tri(-0.12, -0.66, 0.0, -0.66, 0.12, 0.62), Tri(0.26, -0.6, 0.38, -0.58, 0.44, 0.52),
        ],
        Glyph::Howl => vec![
            Circle(0.42, -0.48, 0.16), Tri(-0.5, 0.62, 0.12, 0.62, 0.06, -0.08), Tri(-0.12, -0.02, 0.36, -0.3, 0.12, 0.16),
            Tri(-0.08, -0.06, 0.04, -0.4, 0.1, -0.02), Line(0.3, -0.12, 0.5, -0.2, 0.025),
        ],
        Glyph::Spikes => vec![
            Tri(-0.64, 0.5, -0.42, 0.5, -0.54, -0.28), Tri(-0.3, 0.5, -0.06, 0.5, -0.18, -0.58), Tri(0.06, 0.5, 0.3, 0.5, 0.18, -0.42),
            Tri(0.4, 0.5, 0.62, 0.5, 0.52, -0.2), Rect(0.0, 0.56, 0.66, 0.06),
        ],
        Glyph::Orbit => {
            let mut v = vec![Circle(0.0, 0.0, 0.16), Ring(0.0, 0.0, 0.46, 0.025)];
            for k in 0..3 {
                let a = k as f32 / 3.0 * std::f32::consts::TAU;
                let (s, c) = a.sin_cos();
                let (x, y) = (c * 0.46, s * 0.46);
                v.extend([Line(x - s * 0.14, y + c * 0.14, x + s * 0.14, y - c * 0.14, 0.04), Circle(x - s * 0.16, y + c * 0.16, 0.06), Circle(x + s * 0.16, y - c * 0.16, 0.06)]);
            }
            v
        }
        Glyph::Cage => vec![
            Rect(-0.36, 0.04, 0.035, 0.46), Rect(-0.12, 0.0, 0.035, 0.52), Rect(0.12, 0.0, 0.035, 0.52), Rect(0.36, 0.04, 0.035, 0.46),
            Rect(0.0, -0.5, 0.42, 0.05), Rect(0.0, 0.54, 0.46, 0.05), Circle(0.0, -0.62, 0.08),
        ],
        Glyph::Spore => {
            let mut v = vec![Star(0.0, 0.0, 0.42, 0.24, 9), Circle(0.0, 0.0, 0.22)];
            for (x, y, r) in [(-0.52, -0.42, 0.07), (0.56, -0.3, 0.06), (0.46, 0.5, 0.075), (-0.44, 0.52, 0.055)] {
                v.push(Circle(x, y, r));
            }
            v
        }
        Glyph::Boil => vec![
            Star(0.0, 0.08, 0.5, 0.24, 6), Circle(0.0, 0.08, 0.2), Circle(-0.5, -0.5, 0.08), Circle(0.52, -0.46, 0.07), Circle(0.54, 0.56, 0.06), Circle(-0.56, 0.5, 0.05),
            Tri(-0.06, -0.52, 0.06, -0.52, 0.0, -0.7),
        ],
        Glyph::Plague => vec![
            Ring(0.0, -0.22, 0.25, 0.055), Ring(-0.22, 0.16, 0.25, 0.055), Ring(0.22, 0.16, 0.25, 0.055), Circle(0.0, 0.03, 0.09), Ring(0.0, 0.03, 0.58, 0.025),
        ],
        // (the classes' last abilities)
        Glyph::Quake => vec![
            Rect(0.0, 0.42, 0.62, 0.06), Line(-0.5, 0.36, -0.2, 0.0, 0.04), Line(-0.2, 0.0, 0.05, 0.22, 0.04), Line(0.05, 0.22, 0.3, -0.18, 0.04), Line(0.3, -0.18, 0.52, 0.36, 0.04),
            Tri(-0.42, -0.2, -0.26, -0.2, -0.34, -0.42), Tri(0.1, -0.36, 0.26, -0.36, 0.18, -0.6), Circle(-0.05, -0.42, 0.07),
        ],
        Glyph::Banner => vec![
            Line(-0.36, 0.64, -0.36, -0.62, 0.045), Circle(-0.36, -0.64, 0.07), Rect(0.06, -0.3, 0.38, 0.26),
            Tri(-0.32, -0.04, 0.44, -0.04, 0.06, 0.26), Star(0.06, -0.32, 0.16, 0.07, 5),
        ],
        Glyph::Falcon => vec![
            Circle(0.0, -0.16, 0.14), Tri(-0.12, -0.08, 0.12, -0.08, 0.0, 0.5), Tri(-0.06, -0.12, -0.66, -0.42, -0.5, 0.06),
            Tri(0.06, -0.12, 0.66, -0.42, 0.5, 0.06), Tri(0.08, -0.22, 0.22, -0.16, 0.1, -0.1), Tri(-0.14, 0.42, 0.14, 0.42, 0.0, 0.66),
        ],
        Glyph::Lich => vec![
            Circle(0.0, 0.0, 0.34), Rect(0.0, 0.34, 0.2, 0.12), Circle(-0.13, -0.02, 0.08), Circle(0.13, -0.02, 0.08),
            Tri(-0.36, -0.28, -0.22, -0.3, -0.3, -0.62), Tri(-0.1, -0.34, 0.1, -0.34, 0.0, -0.7), Tri(0.22, -0.3, 0.36, -0.28, 0.3, -0.62),
        ],
        // (the third ways')
        Glyph::Axe => vec![
            Line(-0.45, 0.62, 0.3, -0.42, 0.05), Tri(0.06, -0.62, 0.6, -0.2, 0.34, -0.24), Tri(0.06, -0.62, 0.22, -0.4, 0.34, -0.24), Circle(0.44, -0.42, 0.2),
        ],
        Glyph::Rage => vec![
            Circle(0.0, 0.1, 0.32), Tri(-0.3, -0.05, -0.12, -0.12, -0.42, -0.6), Tri(0.3, -0.05, 0.12, -0.12, 0.42, -0.6),
            Tri(-0.2, 0.02, -0.04, 0.08, -0.2, 0.12), Tri(0.2, 0.02, 0.04, 0.08, 0.2, 0.12), Rect(0.0, 0.3, 0.14, 0.04), Ring(0.0, 0.1, 0.58, 0.03),
        ],
        Glyph::Tornado => vec![
            Rect(0.0, -0.5, 0.52, 0.06), Rect(0.06, -0.28, 0.4, 0.055), Rect(0.0, -0.06, 0.3, 0.05), Rect(0.08, 0.15, 0.2, 0.045), Rect(0.02, 0.34, 0.12, 0.04),
            Circle(0.0, 0.52, 0.06),
        ],
        Glyph::Void => vec![Ring(0.0, 0.0, 0.5, 0.05), Ring(0.0, 0.0, 0.3, 0.04), Circle(0.0, 0.0, 0.12), Line(-0.62, 0.0, -0.36, 0.0, 0.035), Line(0.36, 0.0, 0.62, 0.0, 0.035), Line(0.0, -0.62, 0.0, -0.36, 0.035)],
        Glyph::Weave => {
            let mut v = vec![Ring(0.0, 0.0, 0.52, 0.03)];
            for k in 0..4 {
                let a = k as f32 / 4.0 * std::f32::consts::PI;
                let (s, c) = a.sin_cos();
                v.push(Line(-c * 0.52, -s * 0.52, c * 0.52, s * 0.52, 0.028));
            }
            for (x, y) in [(0.0, -0.3), (0.3, 0.0), (0.0, 0.3), (-0.3, 0.0)] {
                v.push(Star(x, y, 0.1, 0.04, 4));
            }
            v
        }
        Glyph::Ascend => vec![
            Tri(-0.3, -0.18, 0.3, -0.18, 0.0, -0.66), Rect(0.0, 0.08, 0.08, 0.3), Line(-0.48, 0.5, -0.18, 0.2, 0.035), Line(0.48, 0.5, 0.18, 0.2, 0.035), Ring(0.0, 0.5, 0.32, 0.03),
        ],
        Glyph::Caltrop => vec![
            Tri(-0.1, 0.1, 0.1, 0.1, 0.0, -0.62), Tri(-0.06, -0.06, 0.06, 0.1, -0.6, 0.42), Tri(0.06, -0.06, -0.06, 0.1, 0.6, 0.42), Circle(0.0, 0.05, 0.12), Rect(0.0, 0.52, 0.6, 0.04),
        ],
        Glyph::IceTrap => vec![
            Ring(0.0, 0.18, 0.44, 0.05), Line(-0.44, 0.18, 0.44, 0.18, 0.04), Tri(-0.3, 0.12, -0.14, 0.12, -0.22, -0.4), Tri(-0.08, 0.12, 0.08, 0.12, 0.0, -0.62), Tri(0.14, 0.12, 0.3, 0.12, 0.22, -0.4),
        ],
        Glyph::Mine => vec![Circle(0.0, 0.14, 0.34), Rect(0.0, -0.22, 0.08, 0.12), Line(0.0, -0.34, 0.28, -0.56, 0.03), Star(0.32, -0.6, 0.12, 0.05, 6), Rect(0.0, 0.52, 0.5, 0.05)],
        Glyph::WolfSpirit => vec![
            Tri(-0.3, -0.1, 0.3, -0.1, 0.0, 0.5), Tri(-0.32, -0.08, -0.14, -0.14, -0.3, -0.5), Tri(0.32, -0.08, 0.14, -0.14, 0.3, -0.5),
            Circle(-0.12, 0.04, 0.05), Circle(0.12, 0.04, 0.05), Ring(0.0, 0.05, 0.6, 0.03),
        ],
        Glyph::Veil => vec![
            Circle(0.0, -0.3, 0.2), Tri(-0.36, 0.5, 0.36, 0.5, 0.0, -0.2), Line(-0.5, 0.62, -0.3, 0.3, 0.03), Line(0.5, 0.62, 0.3, 0.3, 0.03), Line(-0.58, -0.1, -0.4, 0.2, 0.025), Line(0.58, -0.1, 0.4, 0.2, 0.025),
        ],
        Glyph::Alpha => vec![
            Tri(-0.34, -0.18, 0.34, -0.18, 0.0, 0.44), Tri(-0.36, -0.16, -0.16, -0.22, -0.34, -0.6), Tri(0.36, -0.16, 0.16, -0.22, 0.34, -0.6),
            Star(0.0, -0.36, 0.14, 0.06, 5), Rect(0.0, 0.54, 0.4, 0.05),
        ],
        Glyph::Crescent => vec![Ring(-0.06, 0.0, 0.42, 0.11), Circle(0.24, -0.06, 0.38), Star(0.4, -0.4, 0.12, 0.05, 4)],
        Glyph::Well => vec![Rect(0.0, 0.34, 0.42, 0.18), Line(-0.36, 0.16, -0.36, -0.4, 0.035), Line(0.36, 0.16, 0.36, -0.4, 0.035), Line(-0.46, -0.4, 0.46, -0.4, 0.04), Circle(0.0, -0.06, 0.1), Star(0.0, -0.06, 0.2, 0.06, 4)],
        Glyph::Comet => vec![Star(0.28, 0.28, 0.24, 0.1, 5), Line(0.14, 0.14, -0.5, -0.5, 0.04), Line(0.3, 0.06, -0.24, -0.6, 0.025), Line(0.06, 0.3, -0.6, -0.24, 0.025)],
        Glyph::Shard => vec![Tri(0.0, -0.66, 0.24, -0.1, -0.24, -0.1), Tri(0.24, -0.1, -0.24, -0.1, 0.0, 0.62), Line(0.0, -0.66, 0.0, 0.62, 0.02), Circle(-0.42, 0.3, 0.06), Circle(0.44, -0.36, 0.05)],
        Glyph::Souls => vec![
            Circle(-0.26, -0.18, 0.16), Tri(-0.42, -0.14, -0.1, -0.14, -0.3, 0.5), Circle(0.26, -0.3, 0.16), Tri(0.1, -0.26, 0.42, -0.26, 0.34, 0.36), Circle(0.0, 0.18, 0.1),
        ],
        Glyph::Anvil => vec![Rect(0.0, -0.08, 0.36, 0.12), Tri(-0.36, -0.2, -0.36, 0.04, -0.66, -0.2), Rect(0.0, 0.16, 0.14, 0.14), Rect(0.0, 0.38, 0.34, 0.08), Star(0.0, -0.44, 0.18, 0.07, 6)],
    }
}

fn mask_for(prims: &[Prim], x: f32, y: f32) -> f32 {
    let mut d = f32::MAX;
    for p in prims {
        d = d.min(prim_sd(p, x, y));
    }
    d
}

fn decode_png(bytes: &[u8]) -> Image {
    Image::from_buffer(
        bytes,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("bundled medallion")
}

fn frame() -> &'static [u8] {
    static FRAME: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    FRAME.get_or_init(|| {
        let img = decode_png(include_bytes!("../assets/ui/medallions/frame.png"));
        let mut d = img.data.unwrap_or_default();
        d.resize((SIZE * SIZE * 4) as usize, 0);
        d
    })
}

/// The abilities shown as a painting of their own (each painting for one ability only).
pub fn painted_medallion(ab: crate::data::abilities::Ab) -> Option<&'static [u8]> {
    use crate::data::abilities::Ab::*;
    Some(match ab {
        Fireball => include_bytes!("../assets/ui/medallions/fire.png"),
        Frostbolt => include_bytes!("../assets/ui/medallions/frost.png"),
        ArcaneMissiles => include_bytes!("../assets/ui/medallions/arcane.png"),
        Flamestrike => include_bytes!("../assets/ui/medallions/sun.png"),
        Blink => include_bytes!("../assets/ui/medallions/dash.png"),
        IceBarrier => include_bytes!("../assets/ui/medallions/ward.png"),
        EarthShock => include_bytes!("../assets/ui/medallions/wall.png"),
        LightningBolt => include_bytes!("../assets/ui/medallions/lightning.png"),
        Hurricane => include_bytes!("../assets/ui/medallions/tornado.png"),
        Disengage => include_bytes!("../assets/ui/medallions/wind.png"),
        Regrowth => include_bytes!("../assets/ui/medallions/sprout.png"),
        // the ascents': the spell effects on Patch they are made after, as their makers showed them (see CREDITS.md)
        RadiantLance => include_bytes!("../assets/ui/medallions/asc/radiant_lance.png"),
        Judgment => include_bytes!("../assets/ui/medallions/asc/judgment.png"),
        Supernova => include_bytes!("../assets/ui/medallions/asc/supernova.png"),
        EarthenSpires => include_bytes!("../assets/ui/medallions/asc/earthen_spires.png"),
        Upheaval => include_bytes!("../assets/ui/medallions/asc/upheaval.png"),
        Fissure => include_bytes!("../assets/ui/medallions/asc/fissure.png"),
        FrostLance => include_bytes!("../assets/ui/medallions/asc/frost_lance.png"),
        GlacialCrown => include_bytes!("../assets/ui/medallions/asc/glacial_crown.png"),
        AbsoluteZero => include_bytes!("../assets/ui/medallions/asc/absolute_zero.png"),
        Phoenix => include_bytes!("../assets/ui/medallions/asc/phoenix.png"),
        FirePortal => include_bytes!("../assets/ui/medallions/asc/fire_portal.png"),
        FireTornado => include_bytes!("../assets/ui/medallions/asc/fire_tornado.png"),
        WindSlash => include_bytes!("../assets/ui/medallions/asc/wind_slash.png"),
        Cyclone => include_bytes!("../assets/ui/medallions/asc/cyclone.png"),
        DustDevils => include_bytes!("../assets/ui/medallions/asc/dust_devils.png"),
        StormLance => include_bytes!("../assets/ui/medallions/asc/storm_lance.png"),
        VoltaicSnare => include_bytes!("../assets/ui/medallions/asc/voltaic_snare.png"),
        Thunderstrike => include_bytes!("../assets/ui/medallions/asc/thunderstrike.png"),
        TidalLance => include_bytes!("../assets/ui/medallions/asc/tidal_lance.png"),
        KrakenCrown => include_bytes!("../assets/ui/medallions/asc/kraken_crown.png"),
        Tsunami => include_bytes!("../assets/ui/medallions/asc/tsunami.png"),
        LavaGeyser => include_bytes!("../assets/ui/medallions/asc/lava_geyser.png"),
        PyreCrown => include_bytes!("../assets/ui/medallions/asc/pyre_crown.png"),
        CinderFall => include_bytes!("../assets/ui/medallions/asc/cinder_fall.png"),
        AuroraVeil => include_bytes!("../assets/ui/medallions/asc/aurora_veil.png"),
        VerdantGate => include_bytes!("../assets/ui/medallions/asc/verdant_gate.png"),
        Aegis => include_bytes!("../assets/ui/medallions/asc/aegis.png"),
        ElectricSphere => include_bytes!("../assets/ui/medallions/asc/electric_sphere.png"),
        Blizzard => include_bytes!("../assets/ui/medallions/asc/blizzard.png"),
        StormFront => include_bytes!("../assets/ui/medallions/asc/storm_front.png"),
        Rift => include_bytes!("../assets/ui/medallions/asc/rift.png"),
        Singularity => include_bytes!("../assets/ui/medallions/asc/singularity.png"),
        BlackFlame => include_bytes!("../assets/ui/medallions/asc/black_flame.png"),
        ToxicBloom => include_bytes!("../assets/ui/medallions/asc/toxic_bloom.png"),
        CorrosionCloud => include_bytes!("../assets/ui/medallions/asc/corrosion_cloud.png"),
        PlagueSwarm => include_bytes!("../assets/ui/medallions/asc/plague_swarm.png"),
        _ => return None,
    })
}

fn grey(data: &mut [u8]) {
    for p in data.chunks_mut(4) {
        let l = (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) * 0.55;
        p[0] = l as u8;
        p[1] = l as u8;
        p[2] = (l * 1.05).min(255.0) as u8;
    }
}

fn hash(i: i32, j: i32, s: u32) -> f32 {
    crate::util::hash2(i, j, s)
}

/// Paint an icon image.
pub fn paint(glyph: Glyph, color: Color, locked: bool) -> Image {
    let col = color.to_srgba();
    let prims = glyph_prims(glyph);
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];
    let px = 2.0 / SIZE as f32;
    let deep = Srgba::hex("120c26").unwrap();
    let violet = Srgba::hex("3a2c5e").unwrap();
    let parch = Srgba::hex("fff4dc").unwrap();
    let fr = frame();
    let seed = glyph as u32 * 31 + 7;
    for j in 0..SIZE {
        for i in 0..SIZE {
            let x = (i as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let y = (j as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let r = (x * x + y * y).sqrt();
            // the painted ground: dark, lighter up and to the left, in strokes of a broad brush
            let su = x * 0.8 + y * 0.6;
            let sv = -x * 0.6 + y * 0.8;
            let stroke = crate::util::value_noise(su * 3.0 + 10.0, sv * 9.0, seed) * 0.6 + crate::util::value_noise(su * 7.0, sv * 18.0 + 3.0, seed + 1) * 0.4;
            let lift = ((-x - y) * 0.35 + 0.5).clamp(0.0, 1.0) * 0.55 + stroke * 0.45;
            let mut c = Srgba::new(
                deep.red + (violet.red - deep.red) * lift,
                deep.green + (violet.green - deep.green) * lift,
                deep.blue + (violet.blue - deep.blue) * lift,
                1.0,
            );
            // the element's glow behind the sign
            let g = (1.0 - (r / 0.62)).clamp(0.0, 1.0).powf(1.6) * (0.75 + 0.25 * stroke);
            c.red += (col.red * 0.85 - c.red) * g * 0.8;
            c.green += (col.green * 0.85 - c.green) * g * 0.8;
            c.blue += (col.blue * 0.85 - c.blue) * g * 0.8;
            // a few motes of light
            let (ci, cj) = ((x * 14.0).floor() as i32, (y * 14.0).floor() as i32);
            if hash(ci, cj, seed + 5) > 0.93 {
                let mx = (ci as f32 + 0.5 + (hash(ci, cj, seed + 6) - 0.5) * 0.6) / 14.0;
                let my = (cj as f32 + 0.5 + (hash(ci, cj, seed + 7) - 0.5) * 0.6) / 14.0;
                let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
                let a = (1.0 - d / 0.012).clamp(0.0, 1.0) * 0.8;
                c.red += (0.9 + col.red * 0.1 - c.red) * a;
                c.green += (0.9 + col.green * 0.1 - c.green) * a;
                c.blue += (0.95 - c.blue) * a;
            }
            // the sign, drawn in light: a glow of its element round it, white-hot at its middle
            let gs = 0.5;
            let d = mask_for(&prims, x / gs, y / gs) * gs;
            let glow = (1.0 - (d / 0.13)).clamp(0.0, 1.0).powi(2) * 0.7;
            c.red += col.red * glow;
            c.green += col.green * glow;
            c.blue += col.blue * glow;
            let a = (0.5 - d / px).clamp(0.0, 1.0);
            let inner = (-d / 0.05).clamp(0.0, 1.0);
            let top = 0.86 + 0.14 * (1.0 - (y + 1.0) * 0.5);
            let tint_k = 0.45 * (1.0 - inner);
            let fill = Srgba::new(
                (parch.red * (1.0 - tint_k) + col.red * tint_k) * top,
                (parch.green * (1.0 - tint_k) + col.green * tint_k) * top,
                (parch.blue * (1.0 - tint_k) + col.blue * tint_k) * top,
                1.0,
            );
            c.red += (fill.red - c.red) * a;
            c.green += (fill.green - c.green) * a;
            c.blue += (fill.blue - c.blue) * a;
            // inside the frame's ring only
            let disc = (0.5 - (r - 0.645) / px).clamp(0.0, 1.0);
            let idx = ((j * SIZE + i) * 4) as usize;
            let fa = fr[idx + 3] as f32 / 255.0;
            let out = [
                c.red.clamp(0.0, 1.0) * (1.0 - fa) + fr[idx] as f32 / 255.0 * fa,
                c.green.clamp(0.0, 1.0) * (1.0 - fa) + fr[idx + 1] as f32 / 255.0 * fa,
                c.blue.clamp(0.0, 1.0) * (1.0 - fa) + fr[idx + 2] as f32 / 255.0 * fa,
            ];
            let alpha = (disc * (1.0 - fa) + fa).clamp(0.0, 1.0);
            data[idx] = (out[0] * 255.0) as u8;
            data[idx + 1] = (out[1] * 255.0) as u8;
            data[idx + 2] = (out[2] * 255.0) as u8;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    if locked {
        grey(&mut data);
    }
    let mut img = Image::new(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

fn image(data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::linear();
    img
}

/// An ability's icon: its painting, or its own sign painted in the same frame.
pub fn ability_image(d: &crate::data::abilities::AbilityDef, locked: bool) -> Image {
    let mut img = match painted_medallion(d.id) {
        Some(bytes) => decode_png(bytes),
        None => {
            let art = spells::art(d.id).expect("every ability without a painting has a sign");
            image(paint::render(&art, SIZE, frame()))
        }
    };
    if locked {
        if let Some(data) = img.data.as_mut() {
            grey(data);
        }
    }
    img
}

/// A glyph's shapes in the painter's measure (`k` times the glyph's own).
fn glyph_shape(g: Glyph, k: f32) -> Vec<(paint::Op, paint::P)> {
    use paint::P;
    glyph_prims(g)
        .into_iter()
        .map(|p| {
            let s = match p {
                Prim::Circle(x, y, r) => P::Circle((x * k, y * k), r * k),
                Prim::Ring(x, y, r, w) => P::Arc((x * k, y * k), r * k, w * k, w * k, 0.0, 360.0),
                Prim::Line(ax, ay, bx, by, w) => P::Seg((ax * k, ay * k), (bx * k, by * k), w * k, w * k),
                Prim::Tri(ax, ay, bx, by, cx, cy) => P::Poly(vec![(ax * k, ay * k), (bx * k, by * k), (cx * k, cy * k)]),
                Prim::Star(cx, cy, ro, ri, n) => P::Poly(
                    (0..n * 2)
                        .map(|i| {
                            let a = i as f32 / (n * 2) as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                            let r = if i % 2 == 0 { ro } else { ri };
                            ((cx + a.cos() * r) * k, (cy + a.sin() * r) * k)
                        })
                        .collect(),
                ),
                Prim::Rect(cx, cy, hw, hh) => P::Box((cx * k, cy * k), (hw * k, hh * k), 0.0, 0.0),
            };
            (paint::Op::Add, s)
        })
        .collect()
}

/// A talent's icon. One that teaches an ability shows that ability's; one that betters an ability shows it with a
/// badge for what it betters (a clock: its cooldown, an hourglass: its cast, an arrow: its damage); the others show
/// their own sign in light with a badge for what they do.
pub fn talent_image(t: &crate::data::talents::TalentDef, locked: bool) -> Image {
    use crate::data::talents::TalentEffect::*;
    use spells::Badge;
    let (ab, badge) = match t.effect {
        Grants(ab) => return ability_image(crate::data::abilities::def(ab), locked),
        Cooldown(ab, _) => (Some(ab), Badge::Cooldown),
        CastTime(ab, _) => (Some(ab), Badge::CastTime),
        AbilityDamage(ab, _) => (Some(ab), Badge::Up(rgb(t.school.color()))),
        Refund(ab, _) | Gain(ab, _) => (Some(ab), Badge::Regen),
        Mend(ab, _) => (Some(ab), Badge::Health),
        SchoolDamage(school, _) => (None, Badge::Up(rgb(school.color()))),
        AllDamage(_) => (None, Badge::Up([1.0, 0.78, 0.3])),
        Crit(_) => (None, Badge::Crit),
        Haste(_) => (None, Badge::Haste),
        Health(_) => (None, Badge::Health),
        Regen(_) => (None, Badge::Regen),
        Armor(_) => (None, Badge::Armor),
        Speed(_) => (None, Badge::Speed),
        Flag(f) => (None, Badge::Rune(format!("{f:?}").bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)))),
    };
    let seed = t.id.bytes().fold(11u32, |h, b| h.wrapping_mul(131).wrapping_add(b as u32));
    let over = spells::badge(badge);
    let mut img = match ab {
        Some(ab) => match painted_medallion(ab) {
            Some(bytes) => {
                let mut img = decode_png(bytes);
                let size = img.texture_descriptor.size.width;
                if let Some(data) = img.data.as_mut() {
                    paint::overlay(&over, size, data, seed);
                }
                img
            }
            None => {
                let mut art = spells::art(ab).expect("every ability without a painting has a sign");
                art.over = over;
                image(paint::render(&art, SIZE, frame()))
            }
        },
        None => {
            let shape = spells::glyph_motif(t.glyph).unwrap_or_else(|| glyph_shape(t.glyph, 1.05));
            let mut art = spells::glyph_sign(shape, rgb(t.school.color()), seed);
            art.over = over;
            image(paint::render(&art, SIZE, frame()))
        }
    };
    if locked {
        if let Some(data) = img.data.as_mut() {
            grey(data);
        }
    }
    img
}

fn rgb(c: Color) -> [f32; 3] {
    let s = c.to_srgba();
    [s.red, s.green, s.blue]
}

#[cfg(test)]
mod tests {
    use crate::data::abilities::ABILITIES;

    /// The talents of a tree (the class's three, each way's) all look their own.
    #[test]
    fn talents_of_a_tree_look_their_own() {
        use crate::data::talents::{TalentDef, TALENTS};
        use std::hash::{Hash, Hasher};
        let mut trees: Vec<Vec<&TalentDef>> = Vec::new();
        for class in crate::data::Class::ALL {
            for tree in 0..3 {
                trees.push(TALENTS.iter().filter(|t| t.class == class && t.tree == tree).collect());
            }
            for way in crate::data::specs::of_class(class) {
                trees.push(crate::data::specs::spec_talents(way).collect());
            }
            for way in crate::data::ascents::of_class(class) {
                trees.push(crate::data::ascents::asc_talents(way).collect());
            }
        }
        for tree in trees {
            let mut seen: Vec<(u64, &str)> = Vec::new();
            for t in tree {
                let img = super::talent_image(t, false);
                let mut h = std::collections::hash_map::DefaultHasher::new();
                img.data.as_deref().unwrap_or(&[]).hash(&mut h);
                let h = h.finish();
                if let Some((_, o)) = seen.iter().find(|(x, _)| *x == h) {
                    panic!("talents {} and {o} look the same", t.id);
                }
                seen.push((h, t.id));
            }
        }
    }

    /// A sheet of the talents' icons, tree by tree (`EMBERDAWN_TALENT_SHEET=<png> cargo test --lib talent_contact_sheet -- --ignored`).
    #[test]
    #[ignore]
    fn talent_contact_sheet() {
        let path = std::env::var("EMBERDAWN_TALENT_SHEET").unwrap_or_else(|_| "target/talent_icons.png".into());
        super::sheet::write_talents(&path, |t| super::talent_image(t, false));
    }

    /// A contact sheet of all abilities' icons (`EMBERDAWN_ICON_SHEET=<png> cargo test --lib ability_contact_sheet -- --ignored`).
    #[test]
    #[ignore]
    fn ability_contact_sheet() {
        let path = std::env::var("EMBERDAWN_ICON_SHEET").unwrap_or_else(|_| "target/ability_icons.png".into());
        super::sheet::write(&path, |d| super::ability_image(d, false));
    }

    /// No two abilities show the same icon: no painting is used twice, every other ability has a sign of its own, and
    /// the images all differ.
    #[test]
    fn every_ability_has_its_own_icon() {
        use std::hash::{Hash, Hasher};
        let mut paintings: Vec<(*const u8, crate::data::abilities::Ab)> = Vec::new();
        let mut signs: Vec<(super::paint::Art, crate::data::abilities::Ab)> = Vec::new();
        let mut images: Vec<(u64, crate::data::abilities::Ab)> = Vec::new();
        for d in ABILITIES {
            match super::painted_medallion(d.id) {
                Some(bytes) => {
                    assert!(super::spells::art(d.id).is_none(), "{:?} has a painting and a sign", d.id);
                    if let Some((_, o)) = paintings.iter().find(|(p, _)| *p == bytes.as_ptr()) {
                        panic!("{:?} and {:?} show the same painting", d.id, o);
                    }
                    paintings.push((bytes.as_ptr(), d.id));
                }
                None => {
                    let art = super::spells::art(d.id).unwrap_or_else(|| panic!("{:?} has no sign", d.id));
                    assert!(art.parts.len() >= 2, "{:?}: a sign of one thing alone", d.id);
                    let mut plain = art.clone();
                    plain.seed = 0;
                    if let Some((_, o)) = signs.iter().find(|(a, _)| *a == plain) {
                        panic!("{:?} and {:?} have the same sign", d.id, o);
                    }
                    signs.push((plain, d.id));
                }
            }
            let img = super::ability_image(d, false);
            let mut h = std::collections::hash_map::DefaultHasher::new();
            img.data.as_deref().unwrap_or(&[]).hash(&mut h);
            let h = h.finish();
            if let Some((_, o)) = images.iter().find(|(x, _)| *x == h) {
                panic!("{:?} and {:?} look the same", d.id, o);
            }
            images.push((h, d.id));
        }
    }

    /// Each sign stays inside its frame: nothing painted beyond the disc, where the frame's ring would cut it off.
    #[test]
    fn signs_stay_inside_the_frame() {
        let mut out = Vec::new();
        for d in ABILITIES {
            let Some(art) = super::spells::art(d.id) else { continue };
            for (k, part) in art.parts.iter().enumerate() {
                if let Some(i) = (0..72).find(|i| {
                    let a = (*i as f32 * 5.0).to_radians();
                    part.d((a.cos() * 1.02, a.sin() * 1.02)) <= 0.0
                }) {
                    out.push(format!("{:?}: part {k} reaches the frame at {}°", d.id, i * 5));
                }
            }
        }
        assert!(out.is_empty(), "{}", out.join("; "));
    }
}

#[derive(Resource, Default)]
pub struct Icons {
    map: HashMap<(Glyph, u32, bool), Handle<Image>>,
    abilities: HashMap<(crate::data::abilities::Ab, bool), Handle<Image>>,
    talents: HashMap<(&'static str, bool), Handle<Image>>,
}

impl Icons {
    pub fn get(&mut self, images: &mut Assets<Image>, glyph: Glyph, color: Color, locked: bool) -> Handle<Image> {
        let s = color.to_srgba();
        let key = ((s.red * 255.0) as u32) << 16 | ((s.green * 255.0) as u32) << 8 | (s.blue * 255.0) as u32;
        self.map
            .entry((glyph, key, locked))
            .or_insert_with(|| images.add(paint(glyph, color, locked)))
            .clone()
    }

    /// A buff's or debuff's icon: that of the ability of the same name where there is one (so that Kampfrausch on the
    /// bar and Kampfrausch over the health bar look alike), else its own sign.
    pub fn aura(&mut self, images: &mut Assets<Image>, name: &str, glyph: Glyph, color: Color) -> Handle<Image> {
        match crate::data::abilities::ABILITIES.iter().find(|d| d.name == name) {
            Some(d) => self.ability(images, d, false),
            None => self.get(images, glyph, color, false),
        }
    }

    /// A talent's icon (see `talent_image`), painted once.
    pub fn talent(&mut self, images: &mut Assets<Image>, t: &crate::data::talents::TalentDef, locked: bool) -> Handle<Image> {
        self.talents.entry((t.id, locked)).or_insert_with(|| images.add(talent_image(t, locked))).clone()
    }

    /// An ability's icon (see `ability_image`), painted once.
    pub fn ability(&mut self, images: &mut Assets<Image>, d: &crate::data::abilities::AbilityDef, locked: bool) -> Handle<Image> {
        self.abilities.entry((d.id, locked)).or_insert_with(|| images.add(ability_image(d, locked))).clone()
    }
}
