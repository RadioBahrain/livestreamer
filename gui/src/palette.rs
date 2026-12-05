//! Palette quantization and PNG encoding for the documentation screenshots.
//!
//! The renderer produces 32-bit RGBA. Saving that directly gives ~1 MB per
//! image, so the screenshots are reduced to an 8-bit indexed palette first —
//! the same shape of file the docs have always used. Doing the conversion
//! here (rather than with an external tool such as Pillow) is what makes the
//! documented command reproduce the committed PNGs byte for byte: the binary
//! is the only encoder involved, and every step below is deterministic.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use tiny_skia::Pixmap;

/// Palette entries written per image.
pub const PALETTE_SIZE: usize = 256;

/// An 8-bit indexed image, ready to be encoded as a PNG.
pub struct IndexedImage {
    pub width: u32,
    pub height: u32,
    /// RGB triples, at most [`PALETTE_SIZE`] of them.
    pub palette: Vec<[u8; 3]>,
    /// One palette index per pixel, row-major.
    pub indices: Vec<u8>,
}

impl IndexedImage {
    /// Encode as a PNG with the given palette.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_depth(png::BitDepth::Eight);
            // Palette data has no use for row filters, and maximum deflate
            // keeps these documentation images small.
            encoder.set_filter(png::FilterType::NoFilter);
            encoder.set_compression(png::Compression::Best);
            encoder.set_palette(
                self.palette
                    .iter()
                    .flat_map(|rgb| rgb.iter().copied())
                    .collect::<Vec<u8>>(),
            );
            let mut writer = encoder.write_header().expect("write png header");
            writer
                .write_image_data(&self.indices)
                .expect("write png data");
        }
        out
    }
}

/// Reduce a pixmap to an indexed image with a median-cut palette.
pub fn quantize(pixmap: &Pixmap) -> IndexedImage {
    // Collect the distinct colours, sorted so the result does not depend on
    // the order the rasterizer happened to visit pixels in.
    let mut counts: HashMap<[u8; 3], u32> = HashMap::new();
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        *counts
            .entry([color.red(), color.green(), color.blue()])
            .or_insert(0) += 1;
    }

    let mut colors: Vec<([u8; 3], u32)> = counts.into_iter().collect();
    colors.sort_unstable();

    let palette = median_cut(&mut colors);

    // Map every distinct colour once, then reuse the answer for every pixel.
    let mut cache: HashMap<[u8; 3], u8> = HashMap::with_capacity(colors.len());
    let mut indices = Vec::with_capacity(pixmap.pixels().len());
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        let key = [color.red(), color.green(), color.blue()];
        let index = match cache.get(&key) {
            Some(index) => *index,
            None => {
                let index = nearest(&palette, key);
                cache.insert(key, index);
                index
            }
        };
        indices.push(index);
    }

    IndexedImage {
        width: pixmap.width(),
        height: pixmap.height(),
        palette,
        indices,
    }
}

/// Quantize `pixmap` and write it to `path` as a palette PNG.
pub fn save(pixmap: &Pixmap, path: &Path) -> io::Result<usize> {
    let bytes = quantize(pixmap).encode();
    std::fs::write(path, &bytes)?;
    Ok(bytes.len())
}

/// Median-cut the sorted colour table into at most [`PALETTE_SIZE`] boxes and
/// return one averaged colour per box.
fn median_cut(colors: &mut [([u8; 3], u32)]) -> Vec<[u8; 3]> {
    if colors.is_empty() {
        return vec![[0, 0, 0]];
    }

    // Each box is a half-open range into `colors`.
    let mut boxes: Vec<(usize, usize)> = vec![(0, colors.len())];

    while boxes.len() < PALETTE_SIZE {
        // Split the box that covers the most pixels, preferring a larger
        // colour spread when two boxes cover the same number of pixels.
        let mut chosen: Option<(usize, u64, u8)> = None;
        for (i, &(start, end)) in boxes.iter().enumerate() {
            if end - start < 2 {
                continue;
            }
            let population: u64 = colors[start..end].iter().map(|(_, n)| *n as u64).sum();
            let spread = spread(&colors[start..end]);
            let score = population * (spread as u64 + 1);
            if chosen.map_or(true, |(_, best, _)| score > best) {
                chosen = Some((i, score, spread));
            }
        }

        let Some((i, _, _)) = chosen else {
            break;
        };
        let (start, end) = boxes[i];

        let channel = widest_channel(&colors[start..end]);
        let slice = &mut colors[start..end];
        slice.sort_unstable_by_key(|(color, _)| (color[channel], color[0], color[1], color[2]));

        let total: u64 = slice.iter().map(|(_, n)| *n as u64).sum();
        let mut accumulated = 0u64;
        let mut split = start + 1;
        for (offset, (_, count)) in slice.iter().enumerate() {
            accumulated += *count as u64;
            if accumulated * 2 >= total {
                split = start + offset + 1;
                break;
            }
        }
        let split = split.clamp(start + 1, end - 1);

        boxes[i] = (start, split);
        boxes.push((split, end));
    }

    boxes
        .iter()
        .map(|&(start, end)| average(&colors[start..end]))
        .collect()
}

/// Largest per-channel range in a box, as a single number for scoring.
fn spread(colors: &[([u8; 3], u32)]) -> u8 {
    let mut low = [255u8; 3];
    let mut high = [0u8; 3];
    for (color, _) in colors {
        for channel in 0..3 {
            low[channel] = low[channel].min(color[channel]);
            high[channel] = high[channel].max(color[channel]);
        }
    }
    (0..3)
        .map(|channel| high[channel] - low[channel])
        .max()
        .unwrap_or(0)
}

/// Channel with the widest range in a box, used as the split axis.
fn widest_channel(colors: &[([u8; 3], u32)]) -> usize {
    let mut low = [255u8; 3];
    let mut high = [0u8; 3];
    for (color, _) in colors {
        for channel in 0..3 {
            low[channel] = low[channel].min(color[channel]);
            high[channel] = high[channel].max(color[channel]);
        }
    }
    let mut widest = 0;
    for channel in 1..3 {
        if high[channel] - low[channel] > high[widest] - low[widest] {
            widest = channel;
        }
    }
    widest
}

/// Pixel-count weighted average colour of a box.
fn average(colors: &[([u8; 3], u32)]) -> [u8; 3] {
    let mut sums = [0u64; 3];
    let mut total = 0u64;
    for (color, count) in colors {
        for channel in 0..3 {
            sums[channel] += color[channel] as u64 * *count as u64;
        }
        total += *count as u64;
    }
    if total == 0 {
        return [0, 0, 0];
    }
    [
        (sums[0] / total) as u8,
        (sums[1] / total) as u8,
        (sums[2] / total) as u8,
    ]
}

/// Index of the palette entry closest to `color`. Ties keep the lower index.
fn nearest(palette: &[[u8; 3]], color: [u8; 3]) -> u8 {
    let mut best = 0usize;
    let mut best_distance = u32::MAX;
    for (index, entry) in palette.iter().enumerate() {
        let dr = entry[0] as i32 - color[0] as i32;
        let dg = entry[1] as i32 - color[1] as i32;
        let db = entry[2] as i32 - color[2] as i32;
        let distance = (dr * dr + dg * dg + db * db) as u32;
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    best as u8
}
