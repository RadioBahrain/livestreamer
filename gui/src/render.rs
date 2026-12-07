//! Headless egui renderer.
//!
//! egui only produces draw lists (tessellated triangles, a font atlas and
//! clip rectangles). Normally a GPU back-end turns those into pixels. This
//! module rasterizes them in software with `tiny-skia`, which lets the
//! project render real screenshots of the interface on machines with no
//! display server — CI and documentation builds, for example.

use std::collections::HashMap;

use egui::epaint::Primitive;
use egui::{ClippedPrimitive, Color32, Context, ImageData, Pos2, RawInput, Rect, TextureId, Vec2};
use tiny_skia::Pixmap;

struct Atlas {
    size: [usize; 2],
    pixels: Vec<Color32>,
}

/// Render a UI into a pixmap. `run` is called once per pass with the context,
/// exactly like an application's frame callback.
pub fn render_ui(
    ctx: &Context,
    size: Vec2,
    pixels_per_point: f32,
    mut run: impl FnMut(&Context),
) -> Pixmap {
    let mut atlases: HashMap<TextureId, Atlas> = HashMap::new();
    let mut primitives: Vec<ClippedPrimitive> = Vec::new();

    ctx.set_pixels_per_point(pixels_per_point);

    // Two passes: the first one warms up fonts and widgets, so the second
    // one produces a layout identical to an interactive frame.
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let output = ctx.run(input, &mut run);
        apply_textures(&mut atlases, &output.textures_delta);
        primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
    }

    rasterize(&primitives, &atlases, size, pixels_per_point)
}

fn apply_textures(atlases: &mut HashMap<TextureId, Atlas>, delta: &egui::TexturesDelta) {
    for (id, image_delta) in &delta.set {
        let (size, pixels): ([usize; 2], Vec<Color32>) = match &image_delta.image {
            ImageData::Color(image) => (image.size, image.pixels.clone()),
            ImageData::Font(image) => (image.size, image.srgba_pixels(None).collect()),
        };

        match image_delta.pos {
            None => {
                atlases.insert(*id, Atlas { size, pixels });
            }
            Some([x, y]) => {
                if let Some(atlas) = atlases.get_mut(id) {
                    for row in 0..size[1] {
                        for col in 0..size[0] {
                            let (dx, dy) = (x + col, y + row);
                            if dx < atlas.size[0] && dy < atlas.size[1] {
                                atlas.pixels[dy * atlas.size[0] + dx] = pixels[row * size[0] + col];
                            }
                        }
                    }
                }
            }
        }
    }

    for id in &delta.free {
        atlases.remove(id);
    }
}

fn edge(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (c.x - a.x) * (b.y - a.y) - (c.y - a.y) * (b.x - a.x)
}

fn sample_alpha(atlas: &Atlas, uv: Pos2) -> f32 {
    let x = uv.x * atlas.size[0] as f32 - 0.5;
    let y = uv.y * atlas.size[1] as f32 - 0.5;

    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;

    let w = atlas.size[0] as isize;
    let h = atlas.size[1] as isize;

    let fetch = |xi: isize, yi: isize| -> f32 {
        let xi = xi.clamp(0, w - 1) as usize;
        let yi = yi.clamp(0, h - 1) as usize;
        atlas.pixels[yi * atlas.size[0] + xi].a() as f32 / 255.0
    };

    let (x0, y0) = (x0 as isize, y0 as isize);
    let top = fetch(x0, y0) * (1.0 - fx) + fetch(x0 + 1, y0) * fx;
    let bottom = fetch(x0, y0 + 1) * (1.0 - fx) + fetch(x0 + 1, y0 + 1) * fx;
    top * (1.0 - fy) + bottom * fy
}

fn rasterize(
    primitives: &[ClippedPrimitive],
    atlases: &HashMap<TextureId, Atlas>,
    size: Vec2,
    ppp: f32,
) -> Pixmap {
    let width = (size.x * ppp).round().max(1.0) as u32;
    let height = (size.y * ppp).round().max(1.0) as u32;

    let mut pixmap = Pixmap::new(width, height).expect("valid pixmap size");
    let data = pixmap.data_mut();

    for primitive in primitives {
        let Primitive::Mesh(mesh) = &primitive.primitive else {
            continue;
        };
        let Some(atlas) = atlases.get(&mesh.texture_id) else {
            continue;
        };

        let clip = primitive.clip_rect;
        let clip_x0 = ((clip.min.x * ppp).floor() as i32).max(0);
        let clip_y0 = ((clip.min.y * ppp).floor() as i32).max(0);
        let clip_x1 = ((clip.max.x * ppp).ceil() as i32).min(width as i32);
        let clip_y1 = ((clip.max.y * ppp).ceil() as i32).min(height as i32);
        if clip_x1 <= clip_x0 || clip_y1 <= clip_y0 {
            continue;
        }

        for triangle in mesh.indices.as_chunks::<3>().0 {
            let v = [
                &mesh.vertices[triangle[0] as usize],
                &mesh.vertices[triangle[1] as usize],
                &mesh.vertices[triangle[2] as usize],
            ];
            let p = [
                Pos2::new(v[0].pos.x * ppp, v[0].pos.y * ppp),
                Pos2::new(v[1].pos.x * ppp, v[1].pos.y * ppp),
                Pos2::new(v[2].pos.x * ppp, v[2].pos.y * ppp),
            ];

            let area = edge(p[0], p[1], p[2]);
            if area.abs() < 1e-5 {
                continue;
            }

            let min_x = p[0].x.min(p[1].x).min(p[2].x).floor() as i32;
            let max_x = p[0].x.max(p[1].x).max(p[2].x).ceil() as i32;
            let min_y = p[0].y.min(p[1].y).min(p[2].y).floor() as i32;
            let max_y = p[0].y.max(p[1].y).max(p[2].y).ceil() as i32;

            let x0 = min_x.clamp(clip_x0, clip_x1);
            let x1 = max_x.clamp(clip_x0, clip_x1);
            let y0 = min_y.clamp(clip_y0, clip_y1);
            let y1 = max_y.clamp(clip_y0, clip_y1);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }

            for y in y0..y1 {
                let py = y as f32 + 0.5;
                for x in x0..x1 {
                    let px = x as f32 + 0.5;
                    let point = Pos2::new(px, py);

                    let w0 = edge(p[1], p[2], point) / area;
                    let w1 = edge(p[2], p[0], point) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -0.0005 || w1 < -0.0005 || w2 < -0.0005 {
                        continue;
                    }

                    let uv = Pos2::new(
                        v[0].uv.x * w0 + v[1].uv.x * w1 + v[2].uv.x * w2,
                        v[0].uv.y * w0 + v[1].uv.y * w1 + v[2].uv.y * w2,
                    );
                    let coverage = sample_alpha(atlas, uv);
                    if coverage <= 0.0 {
                        continue;
                    }

                    let r = (v[0].color.r() as f32 * w0
                        + v[1].color.r() as f32 * w1
                        + v[2].color.r() as f32 * w2)
                        * coverage;
                    let g = (v[0].color.g() as f32 * w0
                        + v[1].color.g() as f32 * w1
                        + v[2].color.g() as f32 * w2)
                        * coverage;
                    let b = (v[0].color.b() as f32 * w0
                        + v[1].color.b() as f32 * w1
                        + v[2].color.b() as f32 * w2)
                        * coverage;
                    let a = (v[0].color.a() as f32 * w0
                        + v[1].color.a() as f32 * w1
                        + v[2].color.a() as f32 * w2)
                        * coverage;

                    let index = ((y as u32 * width + x as u32) * 4) as usize;
                    let inv = 1.0 - a / 255.0;
                    data[index] = (r + data[index] as f32 * inv).min(255.0) as u8;
                    data[index + 1] = (g + data[index + 1] as f32 * inv).min(255.0) as u8;
                    data[index + 2] = (b + data[index + 2] as f32 * inv).min(255.0) as u8;
                    data[index + 3] = (a + data[index + 3] as f32 * inv).min(255.0) as u8;
                }
            }
        }
    }

    pixmap
}
