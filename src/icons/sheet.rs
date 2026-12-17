//! A contact sheet of every ability's icon, by class, with its name under it (a developer's check that they all look
//! their own: `EMBERWAKE_ICON_SHEET=<out.png> cargo test --lib ability_contact_sheet -- --ignored`).

use crate::data::Class;
use crate::data::abilities::ABILITIES;

const CELL_W: u32 = 208;
const ICON: u32 = 160;
const TEXT: u32 = 2;
const LINE_H: u32 = 9 * TEXT;
const CELL_H: u32 = ICON + 8 + LINE_H * 3 + 8;
const COLS: u32 = 10;
const HEAD_H: u32 = 30;

/// A 5x7 bitmap font for the labels (capitals, a few signs; umlauts are written out).
fn glyph5x7(c: char) -> [u8; 7] {
    match c {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        _ => [0; 7],
    }
}

fn plain(s: &str) -> String {
    s.to_uppercase().replace('Ä', "AE").replace('Ö', "OE").replace('Ü', "UE").replace('ß', "SS").replace("ẞ", "SS")
}

struct Sheet {
    w: u32,
    h: u32,
    px: Vec<u8>,
}

impl Sheet {
    fn put(&mut self, x: i64, y: i64, c: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        let a = c[3];
        for k in 0..3 {
            self.px[i + k] = (self.px[i + k] as f32 * (1.0 - a) + c[k] * 255.0 * a) as u8;
        }
        self.px[i + 3] = 255;
    }

    fn text(&mut self, x: u32, y: u32, s: &str, col: [f32; 4]) {
        for (n, ch) in s.chars().enumerate() {
            let g = glyph5x7(ch);
            for (row, bits) in g.iter().enumerate() {
                for bit in 0..5 {
                    if bits & (0x10 >> bit) != 0 {
                        for sy in 0..TEXT {
                            for sx in 0..TEXT {
                                self.put((x + n as u32 * 6 * TEXT + bit * TEXT + sx) as i64, (y + row as u32 * TEXT + sy) as i64, col);
                            }
                        }
                    }
                }
            }
        }
    }

    /// An RGBA image drawn at `size`, bilinear.
    fn image(&mut self, x: u32, y: u32, size: u32, data: &[u8], w: u32, h: u32) {
        for j in 0..size {
            for i in 0..size {
                let u = ((i as f32 + 0.5) / size as f32 * w as f32 - 0.5).clamp(0.0, w as f32 - 1.0);
                let v = ((j as f32 + 0.5) / size as f32 * h as f32 - 0.5).clamp(0.0, h as f32 - 1.0);
                let (x0, y0) = (u.floor() as u32, v.floor() as u32);
                let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
                let (fx, fy) = (u - x0 as f32, v - y0 as f32);
                let at = |xx: u32, yy: u32, k: usize| data[((yy * w + xx) * 4) as usize + k] as f32 / 255.0;
                let mut c = [0.0f32; 4];
                // (premultiplied, so the edges do not darken)
                let mut a = 0.0;
                for (xx, yy, wt) in [(x0, y0, (1.0 - fx) * (1.0 - fy)), (x1, y0, fx * (1.0 - fy)), (x0, y1, (1.0 - fx) * fy), (x1, y1, fx * fy)] {
                    let al = at(xx, yy, 3);
                    for (k, ck) in c.iter_mut().enumerate().take(3) {
                        *ck += at(xx, yy, k) * al * wt;
                    }
                    a += al * wt;
                }
                if a > 0.0 {
                    c = [c[0] / a, c[1] / a, c[2] / a, a];
                    self.put((x + i) as i64, (y + j) as i64, c);
                }
            }
        }
    }
}

fn wrap(name: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in plain(name).split(' ') {
        match lines.last_mut() {
            Some(l) if l.len() + 1 + word.len() <= max => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// Every ability's icon (as `icon` paints it), a block of them for each class, written to `path` as PNG.
pub fn write(path: &str, icon: impl Fn(&crate::data::abilities::AbilityDef) -> bevy::image::Image) {
    let mut rows = 0;
    for class in Class::ALL {
        let n = ABILITIES.iter().filter(|d| d.class == class).count() as u32;
        rows += n.div_ceil(COLS);
    }
    let w = COLS * CELL_W + 16;
    let h = rows * CELL_H + Class::ALL.len() as u32 * HEAD_H + 16;
    let mut s = Sheet { w, h, px: vec![0; (w * h * 4) as usize] };
    for p in s.px.chunks_mut(4) {
        p.copy_from_slice(&[28, 26, 34, 255]);
    }
    let mut y = 8;
    let max = ((CELL_W - 8) / (6 * TEXT)) as usize;
    for class in Class::ALL {
        s.text(12, y + 6, &plain(class.name()), [1.0, 0.85, 0.5, 1.0]);
        y += HEAD_H;
        for (k, d) in ABILITIES.iter().filter(|d| d.class == class).enumerate() {
            let (cx, cy) = (8 + (k as u32 % COLS) * CELL_W, y + (k as u32 / COLS) * CELL_H);
            let img = icon(d);
            let size = img.texture_descriptor.size;
            s.image(cx + (CELL_W - ICON) / 2, cy, ICON, img.data.as_deref().unwrap_or(&[]), size.width, size.height);
            for (l, line) in wrap(d.name, max).iter().take(3).enumerate() {
                let tw = line.len() as u32 * 6 * TEXT;
                s.text(cx + (CELL_W.saturating_sub(tw)) / 2, cy + ICON + 6 + l as u32 * LINE_H, line, [0.95, 0.92, 0.85, 1.0]);
            }
        }
        let n = ABILITIES.iter().filter(|d| d.class == class).count() as u32;
        y += n.div_ceil(COLS) * CELL_H;
    }
    let out = bevy::image::Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        s.px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    );
    out.try_into_dynamic().expect("sheet image").save(path).expect("write sheet");
}

/// Every talent's icon (as `icon` paints it), a row for each tree (the class's three, then its ways'), written to `path`.
pub fn write_talents(path: &str, icon: impl Fn(&crate::data::talents::TalentDef) -> bevy::image::Image) {
    use crate::data::talents::{TalentDef, TALENTS};
    let mut trees: Vec<(String, Vec<&TalentDef>)> = Vec::new();
    for class in Class::ALL {
        for tree in 0..3 {
            let mut v: Vec<&TalentDef> = TALENTS.iter().filter(|t| t.class == class && t.tree == tree).collect();
            v.sort_by_key(|t| (t.row, t.col));
            trees.push((format!("{} {}", class.name(), tree + 1), v));
        }
        for way in crate::data::specs::of_class(class) {
            let mut v: Vec<&TalentDef> = crate::data::specs::spec_talents(way).collect();
            v.sort_by_key(|t| (t.row, t.col));
            trees.push((way.def().name.to_string(), v));
        }
    }
    const T: u32 = 96;
    let cols = trees.iter().map(|(_, v)| v.len() as u32).max().unwrap_or(1);
    let w = 230 + cols * (T + 6);
    let h = trees.len() as u32 * (T + 6) + 8;
    let mut s = Sheet { w, h, px: vec![0; (w * h * 4) as usize] };
    for p in s.px.chunks_mut(4) {
        p.copy_from_slice(&[28, 26, 34, 255]);
    }
    for (r, (name, list)) in trees.iter().enumerate() {
        let y = 4 + r as u32 * (T + 6);
        s.text(8, y + T / 2 - 7, &plain(name), [1.0, 0.85, 0.5, 1.0]);
        for (k, t) in list.iter().enumerate() {
            let img = icon(t);
            let size = img.texture_descriptor.size;
            s.image(230 + k as u32 * (T + 6), y, T, img.data.as_deref().unwrap_or(&[]), size.width, size.height);
        }
    }
    let out = bevy::image::Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        s.px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    );
    out.try_into_dynamic().expect("sheet image").save(path).expect("write sheet");
}
