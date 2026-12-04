//! Sans-IO PNG and delta-compressed Global-Palette `GIF89a` encoders with nearest-neighbor scaling.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::canvas::{Canvas, LayerTag};
use crate::error::{HearthError, OutputFormat, Result};
use crate::palette::Rgba8;

const MAX_OPAQUE_COLORS: usize = 255;
const CORE_RESERVED_COLORS: usize = 192;
const TRANSPARENT_INDEX: u8 = 0;

/// Global GIF color table (index `0` is always transparent; `1..=255` opaque colors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalPalette {
    colors: Vec<Rgba8>,
    lookup: BTreeMap<(u8, u8, u8), u8>,
}

#[derive(Debug, Clone, Copy, Default)]
struct ColorStat {
    priority_weight: u64,
}

#[derive(Debug, Clone, Copy, Default)]
struct QuantBucket {
    sum_r: u64,
    sum_g: u64,
    sum_b: u64,
    total_weight: u64,
}

impl GlobalPalette {
    /// Builds a deterministic `<= 256`-color global palette across all `frames`.
    ///
    /// Preserves exact opaque colors when `<= 255` unique opaque colors exist across all frames;
    /// otherwise applies deterministic `RGB555` bucketed quantization weighted to preserve fire,
    /// hero, and pet hues. Index `0` is always reserved for [`Rgba8::TRANSPARENT`].
    #[must_use]
    pub fn from_frames(frames: &[Canvas]) -> Self {
        let mut stats: BTreeMap<(u8, u8, u8), ColorStat> = BTreeMap::new();
        for frame in frames {
            for (&pixel, &tag) in frame.pixels().iter().zip(frame.tags().iter()) {
                if pixel.is_transparent() {
                    continue;
                }
                let weight = tag_priority_weight(tag);
                let entry = stats.entry((pixel.r, pixel.g, pixel.b)).or_default();
                entry.priority_weight = entry.priority_weight.saturating_add(weight);
            }
        }

        let opaque_rgbs = if stats.len() <= MAX_OPAQUE_COLORS {
            let mut ranked: Vec<((u8, u8, u8), u64)> = stats
                .into_iter()
                .map(|(rgb, stat)| (rgb, stat.priority_weight))
                .collect();
            ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
            ranked.into_iter().map(|(rgb, _)| rgb).collect()
        } else {
            quantize_colors(&stats)
        };

        let mut colors = Vec::with_capacity(1 + opaque_rgbs.len());
        colors.push(Rgba8::TRANSPARENT);
        let mut lookup = BTreeMap::new();
        let mut seen = BTreeSet::new();

        for (red, green, blue) in opaque_rgbs {
            if colors.len() > MAX_OPAQUE_COLORS {
                break;
            }
            if seen.insert((red, green, blue)) {
                let idx = colors.len() as u8;
                colors.push(Rgba8::rgb(red, green, blue));
                lookup.insert((red, green, blue), idx);
            }
        }

        Self { colors, lookup }
    }

    /// Returns a flat `[r, g, b, ...]` byte buffer for the `gif` encoder.
    #[must_use]
    pub fn as_rgb_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.colors.len() * 3);
        for &color in &self.colors {
            bytes.push(color.r);
            bytes.push(color.g);
            bytes.push(color.b);
        }
        bytes
    }

    /// Maps an [`Rgba8`] pixel to its palette index (`0` for transparent).
    #[must_use]
    pub fn map_color(&self, color: Rgba8) -> u8 {
        if color.is_transparent() {
            return TRANSPARENT_INDEX;
        }
        if let Some(&idx) = self.lookup.get(&(color.r, color.g, color.b)) {
            return idx;
        }
        let mut best_idx = TRANSPARENT_INDEX;
        let mut best_dist = u32::MAX;
        for (offset, &candidate) in self.colors.iter().enumerate().skip(1) {
            let dist = perceptual_dist_sq(
                (color.r, color.g, color.b),
                (candidate.r, candidate.g, candidate.b),
            );
            if dist < best_dist {
                best_dist = dist;
                best_idx = offset as u8;
                if dist == 0 {
                    break;
                }
            }
        }
        best_idx
    }

    /// Returns the total number of palette entries (`1..=256`).
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Returns `true` if the palette contains no entries.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }
}

const fn tag_priority_weight(tag: LayerTag) -> u64 {
    match tag {
        LayerTag::Fire => 16,
        LayerTag::Hero | LayerTag::Pet => 12,
        LayerTag::Prop | LayerTag::Tent => 4,
        LayerTag::Tree | LayerTag::Background => 1,
    }
}

#[inline]
fn perceptual_dist_sq(first: (u8, u8, u8), second: (u8, u8, u8)) -> u32 {
    let dr = i32::from(first.0) - i32::from(second.0);
    let dg = i32::from(first.1) - i32::from(second.1);
    let db = i32::from(first.2) - i32::from(second.2);
    (2 * dr * dr + 4 * dg * dg + 3 * db * db) as u32
}

fn quantize_colors(stats: &BTreeMap<(u8, u8, u8), ColorStat>) -> Vec<(u8, u8, u8)> {
    let mut buckets: BTreeMap<(u8, u8, u8), QuantBucket> = BTreeMap::new();
    for (&(red, green, blue), &stat) in stats {
        let key = (red >> 3, green >> 3, blue >> 3);
        let weight = stat.priority_weight.max(1);
        let bucket = buckets.entry(key).or_default();
        bucket.sum_r = bucket
            .sum_r
            .saturating_add(u64::from(red).saturating_mul(weight));
        bucket.sum_g = bucket
            .sum_g
            .saturating_add(u64::from(green).saturating_mul(weight));
        bucket.sum_b = bucket
            .sum_b
            .saturating_add(u64::from(blue).saturating_mul(weight));
        bucket.total_weight = bucket.total_weight.saturating_add(weight);
    }

    let mut candidates: Vec<((u8, u8, u8), u64)> = buckets
        .into_values()
        .map(|bucket| {
            let divisor = bucket.total_weight.max(1);
            let half = divisor / 2;
            let avg_r = ((bucket.sum_r.saturating_add(half)) / divisor).min(255) as u8;
            let avg_g = ((bucket.sum_g.saturating_add(half)) / divisor).min(255) as u8;
            let avg_b = ((bucket.sum_b.saturating_add(half)) / divisor).min(255) as u8;
            ((avg_r, avg_g, avg_b), bucket.total_weight)
        })
        .collect();

    candidates.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    if candidates.len() <= MAX_OPAQUE_COLORS {
        return candidates.into_iter().map(|(rgb, _)| rgb).collect();
    }

    // Reserve top weighted colors so primary fire, actor, and sky tones stay exact,
    // then fill remaining slots via deterministic farthest-color selection to preserve rare accents.
    let mut selected: Vec<(u8, u8, u8)> = Vec::with_capacity(MAX_OPAQUE_COLORS);
    for &(rgb, _) in candidates.iter().take(CORE_RESERVED_COLORS) {
        selected.push(rgb);
    }

    let mut remaining: Vec<((u8, u8, u8), u64)> =
        candidates.into_iter().skip(CORE_RESERVED_COLORS).collect();
    let mut min_dists: Vec<u32> = remaining
        .iter()
        .map(|&(rgb, _)| {
            selected
                .iter()
                .map(|&chosen| perceptual_dist_sq(rgb, chosen))
                .min()
                .unwrap_or(u32::MAX)
        })
        .collect();

    while selected.len() < MAX_OPAQUE_COLORS && !remaining.is_empty() {
        let mut best_pos = 0_usize;
        let mut best_score = 0_u128;
        let mut best_rgb = (u8::MAX, u8::MAX, u8::MAX);

        for (pos, (&(rgb, weight), &dist)) in remaining.iter().zip(min_dists.iter()).enumerate() {
            let weight_factor = u128::from(weight.min(1_000_000)) + 16;
            let score = u128::from(dist) * weight_factor;
            if score > best_score || (score == best_score && rgb < best_rgb) {
                best_score = score;
                best_rgb = rgb;
                best_pos = pos;
            }
        }

        let (chosen_rgb, _) = remaining.swap_remove(best_pos);
        min_dists.swap_remove(best_pos);
        selected.push(chosen_rgb);

        for (&(rgb, _), dist_slot) in remaining.iter().zip(min_dists.iter_mut()) {
            let dist = perceptual_dist_sq(rgb, chosen_rgb);
            if dist < *dist_slot {
                *dist_slot = dist;
            }
        }
    }

    selected
}

fn validate_scale(scale: u8) -> Result<()> {
    if !(1..=4).contains(&scale) {
        return Err(HearthError::InvalidInput {
            field: "scale",
            reason: format!("scale must be in 1..=4, got {scale}"),
        });
    }
    Ok(())
}

/// Encodes a single [`Canvas`] scaled by `scale` (`1..=4`) as a lossless PNG into any [`Write`] sink.
///
/// Uses lossless indexed-color PNG (`PLTE` + `tRNS`, `NoFilter`, `Compression::High`) whenever the
/// frame contains at most 255 unique opaque colors, and falls back to `RGBA8` otherwise.
///
/// # Errors
///
/// Returns [`HearthError::InvalidInput`] if `scale` is outside `1..=4` or the canvas has zero
/// width or height, or [`HearthError::Encode`] if the underlying PNG encoder or writer fails.
pub fn encode_png<W: Write>(canvas: &Canvas, scale: u8, writer: W) -> Result<()> {
    validate_scale(scale)?;
    if canvas.width() == 0 || canvas.height() == 0 {
        return Err(HearthError::InvalidInput {
            field: "canvas",
            reason: String::from("canvas dimensions must be non-zero"),
        });
    }

    let export_width = u32::from(canvas.width()) * u32::from(scale);
    let export_height = u32::from(canvas.height()) * u32::from(scale);

    // Collect up to 255 unique opaque colors deterministically for lossless indexed PNG encoding.
    let mut unique_opaque: BTreeSet<(u8, u8, u8)> = BTreeSet::new();
    let mut overflow = false;
    for &pixel in canvas.pixels() {
        if pixel.is_transparent() {
            continue;
        }
        if unique_opaque.insert((pixel.r, pixel.g, pixel.b))
            && unique_opaque.len() > MAX_OPAQUE_COLORS
        {
            overflow = true;
            break;
        }
    }

    let mut encoder = png::Encoder::new(writer, export_width, export_height);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);

    if overflow {
        let rgba_bytes = canvas.upscale_rgba_bytes(scale);
        encoder.set_color(png::ColorType::Rgba);
        let mut png_writer = encoder.write_header().map_err(|err| HearthError::Encode {
            format: OutputFormat::Png,
            message: err.to_string(),
        })?;
        png_writer
            .write_image_data(&rgba_bytes)
            .map_err(|err| HearthError::Encode {
                format: OutputFormat::Png,
                message: err.to_string(),
            })?;
        png_writer.finish().map_err(|err| HearthError::Encode {
            format: OutputFormat::Png,
            message: err.to_string(),
        })?;
        return Ok(());
    }

    let mut palette_rgb = Vec::with_capacity((1 + unique_opaque.len()) * 3);
    palette_rgb.extend_from_slice(&[0, 0, 0]);
    let mut lookup: HashMap<(u8, u8, u8), u8> = HashMap::with_capacity(unique_opaque.len());
    for (idx_offset, (red, green, blue)) in unique_opaque.into_iter().enumerate() {
        let pal_idx = (idx_offset + 1) as u8;
        palette_rgb.extend_from_slice(&[red, green, blue]);
        lookup.insert((red, green, blue), pal_idx);
    }

    let native_w = usize::from(canvas.width());
    let native_h = usize::from(canvas.height());
    let scale_usize = usize::from(scale);
    let mut native_indices = Vec::with_capacity(native_w * native_h);
    for &pixel in canvas.pixels() {
        if pixel.is_transparent() {
            native_indices.push(TRANSPARENT_INDEX);
        } else {
            let idx = lookup
                .get(&(pixel.r, pixel.g, pixel.b))
                .copied()
                .unwrap_or(TRANSPARENT_INDEX);
            native_indices.push(idx);
        }
    }

    let mut row_buf = Vec::with_capacity(native_w * scale_usize);
    let mut export_indices = Vec::with_capacity(native_w * native_h * scale_usize * scale_usize);
    upscale_index_rect(
        &native_indices,
        native_w,
        scale_usize,
        &mut row_buf,
        &mut export_indices,
    );

    encoder.set_color(png::ColorType::Indexed);
    encoder.set_filter(png::Filter::NoFilter);
    encoder.set_palette(palette_rgb);
    encoder.set_trns(vec![0_u8]);

    let mut png_writer = encoder.write_header().map_err(|err| HearthError::Encode {
        format: OutputFormat::Png,
        message: err.to_string(),
    })?;
    png_writer
        .write_image_data(&export_indices)
        .map_err(|err| HearthError::Encode {
            format: OutputFormat::Png,
            message: err.to_string(),
        })?;
    png_writer.finish().map_err(|err| HearthError::Encode {
        format: OutputFormat::Png,
        message: err.to_string(),
    })?;
    Ok(())
}

/// Encodes animated `frames` scaled by `scale` (`1..=4`) into a looping `GIF89a` with a shared
/// global color table, transparent index `0`, [`gif::DisposalMethod::Keep`], and per-frame
/// dirty-rectangle delta cropping.
///
/// # Errors
///
/// Returns [`HearthError::InvalidInput`] if `scale` is outside `1..=4`, `frames` is empty,
/// any frame has zero or mismatched dimensions, or upscaled dimensions exceed `u16::MAX`.
/// Returns [`HearthError::Encode`] if the GIF encoder or underlying writer fails.
pub fn encode_gif<W: Write>(frames: &[Canvas], scale: u8, delay_cs: u16, writer: W) -> Result<()> {
    validate_scale(scale)?;
    let Some(first) = frames.first() else {
        return Err(HearthError::InvalidInput {
            field: "frames",
            reason: String::from("at least one frame is required"),
        });
    };
    let native_w = first.width();
    let native_h = first.height();
    if native_w == 0 || native_h == 0 {
        return Err(HearthError::InvalidInput {
            field: "frames",
            reason: String::from("frame dimensions must be non-zero"),
        });
    }
    for (idx, frame) in frames.iter().enumerate().skip(1) {
        if frame.width() != native_w || frame.height() != native_h {
            return Err(HearthError::InvalidInput {
                field: "frames",
                reason: format!(
                    "frame {idx} dimensions {}x{} do not match {}x{}",
                    frame.width(),
                    frame.height(),
                    native_w,
                    native_h
                ),
            });
        }
    }

    let scale_u16 = u16::from(scale);
    let export_w = native_w
        .checked_mul(scale_u16)
        .ok_or_else(|| HearthError::InvalidInput {
            field: "scale",
            reason: String::from("upscaled gif width exceeds 65535 pixels"),
        })?;
    let export_h = native_h
        .checked_mul(scale_u16)
        .ok_or_else(|| HearthError::InvalidInput {
            field: "scale",
            reason: String::from("upscaled gif height exceeds 65535 pixels"),
        })?;

    let palette = GlobalPalette::from_frames(frames);
    let mut gct_bytes = palette.as_rgb_bytes();
    let padded_entries = palette.len().max(2).next_power_of_two().min(256);
    gct_bytes.resize(padded_entries * 3, 0);

    let mut encoder = gif::Encoder::new(writer, export_w, export_h, &gct_bytes).map_err(|err| {
        HearthError::Encode {
            format: OutputFormat::Gif,
            message: err.to_string(),
        }
    })?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|err| HearthError::Encode {
            format: OutputFormat::Gif,
            message: err.to_string(),
        })?;

    let native_width = usize::from(native_w);
    let native_height = usize::from(native_h);
    let pixel_count = native_width * native_height;
    let scale_usize = usize::from(scale);

    let mut color_cache: HashMap<(u8, u8, u8), u8> = HashMap::with_capacity(512);
    let mut prev_indices = Vec::with_capacity(pixel_count);
    let mut cur_indices = Vec::with_capacity(pixel_count);
    let mut delta_native = Vec::with_capacity(pixel_count);
    let mut row_buf = Vec::with_capacity(native_width * scale_usize);
    let mut export_buf = Vec::with_capacity(pixel_count * scale_usize * scale_usize);

    // Frame 0: emit full canvas so the initial image and loop restarts refresh every interior pixel.
    map_frame_indices(first, &palette, &mut color_cache, &mut prev_indices);
    upscale_index_rect(
        &prev_indices,
        native_width,
        scale_usize,
        &mut row_buf,
        &mut export_buf,
    );
    let first_gif_frame = gif::Frame {
        delay: delay_cs,
        dispose: gif::DisposalMethod::Keep,
        transparent: Some(TRANSPARENT_INDEX),
        left: 0,
        top: 0,
        width: export_w,
        height: export_h,
        palette: None,
        buffer: Cow::Borrowed(&export_buf),
        ..gif::Frame::default()
    };
    encoder
        .write_frame(&first_gif_frame)
        .map_err(|err| HearthError::Encode {
            format: OutputFormat::Gif,
            message: err.to_string(),
        })?;

    // Frames 1..: crop to the exact dirty native bounding box and write transparent index 0 for unchanged pixels.
    for frame in frames.iter().skip(1) {
        map_frame_indices(frame, &palette, &mut color_cache, &mut cur_indices);
        let dirty = find_dirty_bounds(&prev_indices, &cur_indices, native_width, native_height);

        let (box_left, box_top, box_w, box_h) = if let Some((min_x, min_y, max_x, max_y)) = dirty {
            let bw = max_x - min_x + 1;
            let bh = max_y - min_y + 1;
            delta_native.clear();
            for py in min_y..=max_y {
                let start = py * native_width + min_x;
                let end = py * native_width + max_x;
                for (&prev, &cur) in prev_indices[start..=end]
                    .iter()
                    .zip(&cur_indices[start..=end])
                {
                    delta_native.push(if cur == prev { TRANSPARENT_INDEX } else { cur });
                }
            }
            (min_x, min_y, bw, bh)
        } else {
            // Identical frame: emit a 1x1 transparent no-op frame to preserve exact timing.
            delta_native.clear();
            delta_native.push(TRANSPARENT_INDEX);
            (0, 0, 1, 1)
        };

        upscale_index_rect(
            &delta_native,
            box_w,
            scale_usize,
            &mut row_buf,
            &mut export_buf,
        );

        let gif_frame = gif::Frame {
            delay: delay_cs,
            dispose: gif::DisposalMethod::Keep,
            transparent: Some(TRANSPARENT_INDEX),
            left: (box_left as u16) * scale_u16,
            top: (box_top as u16) * scale_u16,
            width: (box_w as u16) * scale_u16,
            height: (box_h as u16) * scale_u16,
            palette: None,
            buffer: Cow::Borrowed(&export_buf),
            ..gif::Frame::default()
        };
        encoder
            .write_frame(&gif_frame)
            .map_err(|err| HearthError::Encode {
                format: OutputFormat::Gif,
                message: err.to_string(),
            })?;

        std::mem::swap(&mut prev_indices, &mut cur_indices);
    }

    let _ = encoder.into_inner().map_err(|err| HearthError::Encode {
        format: OutputFormat::Gif,
        message: err.to_string(),
    })?;
    Ok(())
}

fn map_frame_indices(
    frame: &Canvas,
    palette: &GlobalPalette,
    cache: &mut HashMap<(u8, u8, u8), u8>,
    out: &mut Vec<u8>,
) {
    out.clear();
    for &pixel in frame.pixels() {
        if pixel.is_transparent() {
            out.push(TRANSPARENT_INDEX);
        } else {
            let key = (pixel.r, pixel.g, pixel.b);
            let idx = *cache.entry(key).or_insert_with(|| palette.map_color(pixel));
            out.push(idx);
        }
    }
}

fn find_dirty_bounds(
    prev: &[u8],
    cur: &[u8],
    width: usize,
    height: usize,
) -> Option<(usize, usize, usize, usize)> {
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for py in 0..height {
        let row_off = py * width;
        let prev_row = &prev[row_off..row_off + width];
        let cur_row = &cur[row_off..row_off + width];
        if prev_row == cur_row {
            continue;
        }
        for (px, (&prev_px, &cur_px)) in prev_row.iter().zip(cur_row.iter()).enumerate() {
            if prev_px != cur_px {
                if let Some((min_x, min_y, max_x, max_y)) = &mut bounds {
                    *min_x = (*min_x).min(px);
                    *min_y = (*min_y).min(py);
                    *max_x = (*max_x).max(px);
                    *max_y = (*max_y).max(py);
                } else {
                    bounds = Some((px, py, px, py));
                }
            }
        }
    }
    bounds
}

fn upscale_index_rect(
    native_indices: &[u8],
    native_width: usize,
    scale: usize,
    row_buf: &mut Vec<u8>,
    out: &mut Vec<u8>,
) {
    out.clear();
    if scale == 1 {
        out.extend_from_slice(native_indices);
        return;
    }
    for src_row in native_indices.chunks_exact(native_width) {
        row_buf.clear();
        for &idx in src_row {
            row_buf.extend(std::iter::repeat_n(idx, scale));
        }
        for _ in 0..scale {
            out.extend_from_slice(row_buf);
        }
    }
}

/// Buffered convenience wrapper encoding and writing a PNG file to `path`.
///
/// Returns the exact number of bytes written.
///
/// # Errors
///
/// Returns [`HearthError::InvalidInput`] or [`HearthError::Encode`] if PNG encoding fails, or
/// [`HearthError::Io`] if creating or writing `path` fails.
pub fn write_png_file(canvas: &Canvas, scale: u8, path: &Path) -> Result<u64> {
    let mut encoded = Vec::new();
    encode_png(canvas, scale, &mut encoded)?;
    write_buffered_bytes(path, &encoded)
}

/// Buffered convenience wrapper encoding and writing an animated GIF file to `path`.
///
/// Returns the exact number of bytes written.
///
/// # Errors
///
/// Returns [`HearthError::InvalidInput`] or [`HearthError::Encode`] if GIF encoding fails, or
/// [`HearthError::Io`] if creating or writing `path` fails.
pub fn write_gif_file(frames: &[Canvas], scale: u8, delay_cs: u16, path: &Path) -> Result<u64> {
    let mut encoded = Vec::new();
    encode_gif(frames, scale, delay_cs, &mut encoded)?;
    write_buffered_bytes(path, &encoded)
}

fn write_buffered_bytes(path: &Path, bytes: &[u8]) -> Result<u64> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(bytes)?;
    writer.flush()?;
    Ok(bytes.len() as u64)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::path::PathBuf;

    use super::*;

    struct TempFileGuard(PathBuf);

    impl Drop for TempFileGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn make_framed_animation() -> Vec<Canvas> {
        let bg = Rgba8::from_hex(0x0A_0F_1F);
        let outer = Rgba8::from_hex(0x1C_23_33);
        let highlight = Rgba8::from_hex(0x38_47_66);
        let fire_a = Rgba8::from_hex(0xFF_B8_30);
        let fire_b = Rgba8::from_hex(0xFF_FC_E0);

        let mut frames = Vec::new();
        for idx in 0..4 {
            let mut canvas = Canvas::new(24, 16);
            canvas.clear(bg);
            // Only a small central 4x4 fire region changes between frames.
            let flame = if idx % 2 == 0 { fire_a } else { fire_b };
            canvas.fill_rect(10, 6, 4, 4, flame, LayerTag::Fire);
            // Frame 3 intentionally matches frame 2 to exercise identical consecutive frames.
            if idx == 3 {
                canvas.fill_rect(10, 6, 4, 4, fire_a, LayerTag::Fire);
            }
            canvas.apply_rounded_frame(outer, highlight);
            frames.push(canvas);
        }
        frames
    }

    #[test]
    fn global_palette_exact_when_under_255_and_quantizes_when_over_255() {
        let mut small = Canvas::new(10, 10);
        let col_a = Rgba8::rgb(12, 34, 56);
        let col_b = Rgba8::rgb(200, 100, 50);
        small.set(0, 0, col_a, LayerTag::Background);
        small.set(1, 1, col_b, LayerTag::Fire);

        let exact = GlobalPalette::from_frames(&[small]);
        assert!(!exact.is_empty());
        assert_eq!(exact.len(), 3);
        assert_eq!(exact.as_rgb_bytes().len(), 9);
        assert_eq!(exact.map_color(Rgba8::TRANSPARENT), 0);
        assert_ne!(exact.map_color(col_a), 0);
        assert_ne!(exact.map_color(col_b), 0);
        assert_ne!(exact.map_color(col_a), exact.map_color(col_b));

        // Build a canvas with > 400 unique opaque colors plus a high-priority fire hue.
        let mut crowded = Canvas::new(32, 32);
        let fire_core = Rgba8::from_hex(0xFF_FC_E0);
        for py in 0..32_i32 {
            for px in 0..32_i32 {
                let red = ((px * 8) & 0xFF) as u8;
                let green = ((py * 8) & 0xFF) as u8;
                let blue = (((px + py) * 4) & 0xFF) as u8;
                crowded.set(px, py, Rgba8::rgb(red, green, blue), LayerTag::Background);
            }
        }
        for py in 0..4_i32 {
            for px in 0..4_i32 {
                crowded.set(px, py, fire_core, LayerTag::Fire);
            }
        }

        let quantized_a = GlobalPalette::from_frames(&[crowded.clone()]);
        let quantized_b = GlobalPalette::from_frames(&[crowded]);
        assert_eq!(quantized_a, quantized_b);
        assert!(quantized_a.len() <= 256);
        assert_eq!(quantized_a.map_color(Rgba8::TRANSPARENT), 0);
        let mapped_fire = quantized_a.map_color(fire_core);
        assert_ne!(mapped_fire, 0);
        let rgb_bytes = quantized_a.as_rgb_bytes();
        let offset = usize::from(mapped_fire) * 3;
        assert!(rgb_bytes[offset].abs_diff(fire_core.r) <= 8);
        assert!(rgb_bytes[offset + 1].abs_diff(fire_core.g) <= 8);
        assert!(rgb_bytes[offset + 2].abs_diff(fire_core.b) <= 8);
    }

    #[test]
    fn png_roundtrips_upscaled_rgba_and_validates_inputs() {
        let mut canvas = Canvas::new(16, 12);
        canvas.clear(Rgba8::from_hex(0x18_29_27));
        canvas.set(4, 3, Rgba8::from_hex(0xFF_B8_30), LayerTag::Fire);
        canvas.apply_rounded_frame(Rgba8::from_hex(0x1C_23_33), Rgba8::from_hex(0x38_47_66));

        let mut png_bytes = Vec::new();
        encode_png(&canvas, 2, &mut png_bytes).expect("valid png encoding");
        assert!(png_bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));

        let mut decoder = png::Decoder::new(Cursor::new(png_bytes.as_slice()));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().expect("valid png header");
        assert_eq!(reader.info().width, 32);
        assert_eq!(reader.info().height, 24);
        assert_eq!(reader.info().color_type, png::ColorType::Indexed);
        assert_eq!(reader.info().bit_depth, png::BitDepth::Eight);

        let expected = canvas.upscale_rgba_bytes(2);
        let mut out_buf = vec![0_u8; expected.len()];
        let out_info = reader.next_frame(&mut out_buf).expect("png frame data");
        assert_eq!(out_info.color_type, png::ColorType::Rgba);
        assert_eq!(&out_buf[..out_info.buffer_size()], expected.as_slice());

        // High-color canvas (> 255 unique opaque colors) falls back losslessly to RGBA8.
        let mut rich = Canvas::new(20, 20);
        for py in 0..20_i32 {
            for px in 0..20_i32 {
                rich.set(
                    px,
                    py,
                    Rgba8::rgb((px * 12) as u8, (py * 12) as u8, ((px + py) * 6) as u8),
                    LayerTag::Background,
                );
            }
        }
        let mut rich_png = Vec::new();
        encode_png(&rich, 1, &mut rich_png).expect("rich rgba png encoding");
        let rich_reader = png::Decoder::new(Cursor::new(rich_png.as_slice()))
            .read_info()
            .expect("valid rich png header");
        assert_eq!(rich_reader.info().color_type, png::ColorType::Rgba);

        // Invalid scale rejected cleanly.
        assert!(matches!(
            encode_png(&canvas, 0, Vec::new()),
            Err(HearthError::InvalidInput { field: "scale", .. })
        ));
        assert!(matches!(
            encode_png(&canvas, 5, Vec::new()),
            Err(HearthError::InvalidInput { field: "scale", .. })
        ));
        assert!(matches!(
            encode_png(&Canvas::new(0, 10), 2, Vec::new()),
            Err(HearthError::InvalidInput {
                field: "canvas",
                ..
            })
        ));
    }

    #[test]
    fn gif_delta_encoding_reconstructs_exact_frames_and_preserves_transparent_corners() {
        let frames = make_framed_animation();
        let scale = 2_u8;
        let delay = crate::model::FRAME_DELAY_CS;

        let mut gif_bytes = Vec::new();
        encode_gif(&frames, scale, delay, &mut gif_bytes).expect("valid gif encoding");
        assert!(gif_bytes.starts_with(b"GIF89a"));

        // Determinism check: encoding again yields identical bytes.
        let mut gif_bytes_second = Vec::new();
        encode_gif(&frames, scale, delay, &mut gif_bytes_second).expect("second gif encoding");
        assert_eq!(gif_bytes, gif_bytes_second);

        let mut decode_opts = gif::DecodeOptions::new();
        decode_opts.set_color_output(gif::ColorOutput::Indexed);
        let mut decoder = decode_opts
            .read_info(gif_bytes.as_slice())
            .expect("valid gif stream");
        assert_eq!(decoder.width(), 48);
        assert_eq!(decoder.height(), 32);
        assert_eq!(decoder.repeat(), gif::Repeat::Infinite);
        let gct = decoder
            .global_palette()
            .expect("shared global color table")
            .to_vec();

        let export_w = usize::from(decoder.width());
        let export_h = usize::from(decoder.height());
        let mut composited = vec![0_u8; export_w * export_h * 4];

        for (frame_idx, expected_canvas) in frames.iter().enumerate() {
            let gif_frame = decoder
                .read_next_frame()
                .expect("decode next frame")
                .expect("frame present");
            assert_eq!(gif_frame.delay, delay);
            assert_eq!(gif_frame.dispose, gif::DisposalMethod::Keep);
            assert_eq!(gif_frame.transparent, Some(0));
            assert!(gif_frame.palette.is_none());

            // Delta frames after frame 0 must be cropped smaller than full canvas.
            if frame_idx > 0 {
                assert!(gif_frame.width < 48);
                assert!(gif_frame.height < 32);
            }

            let fw = usize::from(gif_frame.width);
            let fleft = usize::from(gif_frame.left);
            let ftop = usize::from(gif_frame.top);
            for (buf_idx, &pal_idx) in gif_frame.buffer.iter().enumerate() {
                if Some(pal_idx) != gif_frame.transparent {
                    let px = fleft + (buf_idx % fw);
                    let py = ftop + (buf_idx / fw);
                    let dst = (py * export_w + px) * 4;
                    let col = usize::from(pal_idx) * 3;
                    composited[dst] = gct[col];
                    composited[dst + 1] = gct[col + 1];
                    composited[dst + 2] = gct[col + 2];
                    composited[dst + 3] = 255;
                }
            }

            let expected_rgba = expected_canvas.upscale_rgba_bytes(scale);
            assert_eq!(composited, expected_rgba);
        }
        assert!(decoder.read_next_frame().expect("eof check").is_none());
    }

    #[test]
    fn gif_validation_and_buffered_file_wrappers_work_cleanly() {
        let delay = crate::model::FRAME_DELAY_CS;
        assert!(matches!(
            encode_gif(&[], 3, delay, Vec::new()),
            Err(HearthError::InvalidInput {
                field: "frames",
                ..
            })
        ));

        let frames = make_framed_animation();
        assert!(matches!(
            encode_gif(&frames, 0, delay, Vec::new()),
            Err(HearthError::InvalidInput { field: "scale", .. })
        ));
        assert!(matches!(
            encode_gif(&frames, 5, delay, Vec::new()),
            Err(HearthError::InvalidInput { field: "scale", .. })
        ));

        let mismatched = [Canvas::new(16, 16), Canvas::new(16, 12)];
        assert!(matches!(
            encode_gif(&mismatched, 2, delay, Vec::new()),
            Err(HearthError::InvalidInput {
                field: "frames",
                ..
            })
        ));

        let pid = std::process::id();
        let png_guard =
            TempFileGuard(std::env::temp_dir().join(format!("git_hearth_test_{pid}.png")));
        let gif_guard =
            TempFileGuard(std::env::temp_dir().join(format!("git_hearth_test_{pid}.gif")));

        let png_len = write_png_file(&frames[0], 2, &png_guard.0).expect("write png file");
        let gif_len = write_gif_file(&frames, 2, delay, &gif_guard.0).expect("write gif file");
        assert!(png_len > 32);
        assert!(gif_len > 32);
        assert_eq!(
            std::fs::metadata(&png_guard.0).expect("png metadata").len(),
            png_len
        );
        assert_eq!(
            std::fs::metadata(&gif_guard.0).expect("gif metadata").len(),
            gif_len
        );
    }

    #[test]
    fn widescreen_280x104_3x_gif_and_png_encode_cleanly() {
        use crate::model::{DEFAULT_SCALE, FRAME_DELAY_CS, NATIVE_HEIGHT, NATIVE_WIDTH};

        let bg = Rgba8::from_hex(0x0A_0F_1F);
        let outer = Rgba8::from_hex(0x1C_23_33);
        let highlight = Rgba8::from_hex(0x38_47_66);
        let flame_a = Rgba8::from_hex(0xFF_B8_30);
        let flame_b = Rgba8::from_hex(0xFF_FC_E0);

        let mut frames = Vec::with_capacity(2);
        for idx in 0..2 {
            let mut canvas = Canvas::new(NATIVE_WIDTH, NATIVE_HEIGHT);
            canvas.clear(bg);
            let flame = if idx == 0 { flame_a } else { flame_b };
            canvas.fill_rect(134, 68, 12, 14, flame, LayerTag::Fire);
            canvas.apply_rounded_frame(outer, highlight);
            frames.push(canvas);
        }

        let palette = GlobalPalette::from_frames(&frames);
        assert!(palette.len() <= 256);

        let mut gif_bytes = Vec::new();
        encode_gif(&frames, DEFAULT_SCALE, FRAME_DELAY_CS, &mut gif_bytes)
            .expect("widescreen gif encoding");
        assert!(gif_bytes.starts_with(b"GIF89a"));

        let mut decode_opts = gif::DecodeOptions::new();
        decode_opts.set_color_output(gif::ColorOutput::Indexed);
        let mut decoder = decode_opts
            .read_info(gif_bytes.as_slice())
            .expect("valid widescreen gif stream");
        assert_eq!(decoder.width(), 840);
        assert_eq!(decoder.height(), 312);

        let first = decoder
            .read_next_frame()
            .expect("decode frame 0")
            .expect("frame 0 present");
        assert_eq!(first.width, 840);
        assert_eq!(first.height, 312);
        assert_eq!(first.delay, FRAME_DELAY_CS);

        let second = decoder
            .read_next_frame()
            .expect("decode frame 1")
            .expect("frame 1 present");
        assert_eq!(second.left, 134 * 3);
        assert_eq!(second.top, 68 * 3);
        assert_eq!(second.width, 12 * 3);
        assert_eq!(second.height, 14 * 3);
        assert_eq!(second.delay, FRAME_DELAY_CS);
        assert!(decoder.read_next_frame().expect("eof check").is_none());

        let mut png_bytes = Vec::new();
        encode_png(&frames[0], DEFAULT_SCALE, &mut png_bytes).expect("widescreen png encoding");
        let png_decoder = png::Decoder::new(Cursor::new(png_bytes.as_slice()));
        let png_reader = png_decoder
            .read_info()
            .expect("valid widescreen png header");
        assert_eq!(png_reader.info().width, 840);
        assert_eq!(png_reader.info().height, 312);
    }
}
