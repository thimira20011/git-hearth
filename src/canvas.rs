//! Native pixel buffer, semantic entity mask, Bayer dithering fills, and rim-lighting primitives.

use crate::palette::{Rgba8, bayer_dither};

/// Semantic tag stored per pixel to drive accurate directional firelight rim-highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum LayerTag {
    /// Sky, distant horizon, ground plane, or unowned backdrop pixel.
    #[default]
    Background = 0,
    /// Midground or foreground tree foliage and trunk pixel.
    Tree = 1,
    /// Camp prop pixel (chest, banner, runestone, lantern, weapon rack, log, or stones).
    Prop = 2,
    /// Camp shelter or tent pixel.
    Tent = 3,
    /// Player hero sprite pixel.
    Hero = 4,
    /// Companion pet sprite pixel.
    Pet = 5,
    /// Campfire flame, molten coal, or bright light-source pixel.
    Fire = 6,
}

/// Fixed-dimension `RGBA8` pixel canvas with parallel semantic entity mask buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    width: u16,
    height: u16,
    pixels: Vec<Rgba8>,
    tags: Vec<LayerTag>,
}

impl Canvas {
    /// Allocates a transparent canvas of `width x height`.
    #[must_use]
    pub fn new(width: u16, height: u16) -> Self {
        let len = usize::from(width) * usize::from(height);
        Self {
            width,
            height,
            pixels: vec![Rgba8::TRANSPARENT; len],
            tags: vec![LayerTag::Background; len],
        }
    }

    /// Returns canvas width in pixels.
    #[must_use]
    #[inline]
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// Returns canvas height in pixels.
    #[must_use]
    #[inline]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// Borrows the raw pixel slice in row-major order (`len == width * height`).
    #[must_use]
    #[inline]
    pub fn pixels(&self) -> &[Rgba8] {
        &self.pixels
    }

    /// Borrows the layer tag slice in row-major order (`len == width * height`).
    #[must_use]
    #[inline]
    pub fn tags(&self) -> &[LayerTag] {
        &self.tags
    }

    /// Clears all pixels to `color` and resets all tags to [`LayerTag::Background`].
    pub fn clear(&mut self, color: Rgba8) {
        self.pixels.fill(color);
        self.tags.fill(LayerTag::Background);
    }

    /// Safe clipped pixel read returning `None` if `(x, y)` is out of bounds.
    #[must_use]
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Option<Rgba8> {
        self.index(x, y)
            .and_then(|idx| self.pixels.get(idx).copied())
    }

    /// Safe clipped tag read returning [`LayerTag::Background`] if `(x, y)` is out of bounds.
    #[must_use]
    #[inline]
    pub fn tag_at(&self, x: i32, y: i32) -> LayerTag {
        self.index(x, y)
            .and_then(|idx| self.tags.get(idx).copied())
            .unwrap_or(LayerTag::Background)
    }

    /// Safe clipped opaque pixel write with semantic layer tag (ignores transparent writes).
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, color: Rgba8, tag: LayerTag) {
        if color.is_transparent() {
            return;
        }
        if let Some(idx) = self.index(x, y) {
            if let Some(slot) = self.pixels.get_mut(idx) {
                *slot = Rgba8::rgb(color.r, color.g, color.b);
            }
            if let Some(tag_slot) = self.tags.get_mut(idx) {
                *tag_slot = tag;
            }
        }
    }

    /// Alpha-blends `color` over the existing pixel using integer weight `alpha_255` (`0..=255`).
    ///
    /// Interior pixels remain strictly opaque (`a = 255`) to prevent GIF alpha fringing.
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, color: Rgba8, alpha_255: u8) {
        if alpha_255 == 0 || color.is_transparent() {
            return;
        }
        if let Some(idx) = self.index(x, y) {
            if let Some(dst) = self.pixels.get_mut(idx) {
                let opaque_src = Rgba8::rgb(color.r, color.g, color.b);
                if dst.is_transparent() {
                    *dst = opaque_src;
                } else {
                    let mixed = dst.lerp(opaque_src, alpha_255);
                    *dst = Rgba8::rgb(mixed.r, mixed.g, mixed.b);
                }
            }
        }
    }

    /// Draws a filled rectangle clipped to canvas bounds.
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba8, tag: LayerTag) {
        if w <= 0 || h <= 0 || color.is_transparent() {
            return;
        }
        let x_start = x.max(0);
        let y_start = y.max(0);
        let x_end = x.saturating_add(w).min(i32::from(self.width));
        let y_end = y.saturating_add(h).min(i32::from(self.height));
        if x_start >= x_end || y_start >= y_end {
            return;
        }
        let opaque = Rgba8::rgb(color.r, color.g, color.b);
        let stride = usize::from(self.width);
        for py in y_start..y_end {
            let row_offset = (py as usize) * stride;
            let start = row_offset + (x_start as usize);
            let end = row_offset + (x_end as usize);
            if let Some(px_slice) = self.pixels.get_mut(start..end) {
                px_slice.fill(opaque);
            }
            if let Some(tag_slice) = self.tags.get_mut(start..end) {
                tag_slice.fill(tag);
            }
        }
    }

    /// Draws a filled ellipse centered at `(cx, cy)` with radii `(rx, ry)`.
    pub fn fill_ellipse(
        &mut self,
        cx: i32,
        cy: i32,
        rx: i32,
        ry: i32,
        color: Rgba8,
        tag: LayerTag,
    ) {
        if rx < 0 || ry < 0 || color.is_transparent() {
            return;
        }
        if rx == 0 && ry == 0 {
            self.set(cx, cy, color, tag);
            return;
        }
        if rx == 0 {
            self.fill_rect(
                cx,
                cy.saturating_sub(ry),
                1,
                ry.saturating_mul(2).saturating_add(1),
                color,
                tag,
            );
            return;
        }
        if ry == 0 {
            self.fill_rect(
                cx.saturating_sub(rx),
                cy,
                rx.saturating_mul(2).saturating_add(1),
                1,
                color,
                tag,
            );
            return;
        }

        let max_x = i32::from(self.width).saturating_sub(1);
        let max_y = i32::from(self.height).saturating_sub(1);
        if self.width == 0 || self.height == 0 {
            return;
        }

        let x_start = cx.saturating_sub(rx).max(0);
        let x_end = cx.saturating_add(rx).min(max_x);
        let y_start = cy.saturating_sub(ry).max(0);
        let y_end = cy.saturating_add(ry).min(max_y);
        if x_start > x_end || y_start > y_end {
            return;
        }

        let horiz_sq = i64::from(rx) * i64::from(rx);
        let vert_sq = i64::from(ry) * i64::from(ry);
        let limit = horiz_sq * vert_sq;
        let opaque = Rgba8::rgb(color.r, color.g, color.b);
        let stride = usize::from(self.width);

        for py in y_start..=y_end {
            let dy = i64::from(py) - i64::from(cy);
            let dy_term = dy * dy * horiz_sq;
            let row_offset = (py as usize) * stride;
            for px in x_start..=x_end {
                let dx = i64::from(px) - i64::from(cx);
                if dx * dx * vert_sq + dy_term <= limit {
                    let idx = row_offset + (px as usize);
                    if let Some(slot) = self.pixels.get_mut(idx) {
                        *slot = opaque;
                    }
                    if let Some(tag_slot) = self.tags.get_mut(idx) {
                        *tag_slot = tag;
                    }
                }
            }
        }
    }

    /// Draws a Bayer 4x4 dithered vertical gradient across `x0..x1` and `y0..y1` from `top` to `bottom`.
    pub fn fill_dithered_vband(
        &mut self,
        x0: i32,
        x1: i32,
        y0: i32,
        y1: i32,
        top: Rgba8,
        bottom: Rgba8,
    ) {
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let x_start = x0.max(0);
        let x_end = x1.min(i32::from(self.width));
        let y_start = y0.max(0);
        let y_end = y1.min(i32::from(self.height));
        if x_start >= x_end || y_start >= y_end {
            return;
        }
        let span = (y1 - y0).max(1) as f32;
        for py in y_start..y_end {
            let ratio = ((py - y0) as f32) / span;
            for px in x_start..x_end {
                let color = if bayer_dither(px as usize, py as usize, ratio) {
                    bottom
                } else {
                    top
                };
                self.set(px, py, color, LayerTag::Background);
            }
        }
    }

    /// Draws an integer Bresenham 1px pixel line between `(x0, y0)` and `(x1, y1)` inclusive.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba8, tag: LayerTag) {
        if color.is_transparent() {
            return;
        }
        let abs_dx = (i64::from(x1) - i64::from(x0)).abs();
        let neg_abs_dy = -(i64::from(y1) - i64::from(y0)).abs();
        let step_x: i64 = if x0 < x1 { 1 } else { -1 };
        let step_y: i64 = if y0 < y1 { 1 } else { -1 };
        let mut err = abs_dx + neg_abs_dy;
        let mut cur_x = i64::from(x0);
        let mut cur_y = i64::from(y0);
        let end_x = i64::from(x1);
        let end_y = i64::from(y1);

        loop {
            if let (Ok(px), Ok(py)) = (i32::try_from(cur_x), i32::try_from(cur_y)) {
                self.set(px, py, color, tag);
            }
            if cur_x == end_x && cur_y == end_y {
                break;
            }
            let doubled = 2 * err;
            if doubled >= neg_abs_dy {
                err += neg_abs_dy;
                cur_x += step_x;
            }
            if doubled <= abs_dx {
                err += abs_dx;
                cur_y += step_y;
            }
        }
    }

    /// Applies discrete 6-step Bayer-dithered radial warm firelight centered at `(cx, cy)`.
    ///
    /// Pixels on or below `ground_y_start` apply perspective vertical squash `y_squash`.
    /// Pixels tagged [`LayerTag::Fire`] and transparent pixels are left untouched.
    pub fn apply_radial_firelight(
        &mut self,
        cx: i32,
        cy: i32,
        radius: f32,
        y_squash: f32,
        strength_steps: u8,
        ground_y_start: i32,
    ) {
        let max_steps = strength_steps.min(5);
        if max_steps == 0
            || radius <= 0.0
            || !radius.is_finite()
            || self.width == 0
            || self.height == 0
        {
            return;
        }
        let eff_squash = if y_squash > 0.0 && y_squash.is_finite() {
            y_squash
        } else {
            1.0
        };
        let reach_x = radius.ceil() as i32;
        let reach_y = (radius / eff_squash.min(1.0)).ceil() as i32;
        let x_start = cx.saturating_sub(reach_x).max(0);
        let x_end = cx.saturating_add(reach_x).min(i32::from(self.width) - 1);
        let y_start = cy.saturating_sub(reach_y).max(0);
        let y_end = cy.saturating_add(reach_y).min(i32::from(self.height) - 1);
        if x_start > x_end || y_start > y_end {
            return;
        }

        let stride = usize::from(self.width);
        let max_steps_f = f32::from(max_steps);

        for py in y_start..=y_end {
            let raw_dy = (py - cy) as f32;
            let eff_dy = if py >= ground_y_start {
                raw_dy * eff_squash
            } else {
                raw_dy
            };
            let row_offset = (py as usize) * stride;

            for px in x_start..=x_end {
                let idx = row_offset + (px as usize);
                let Some(tag) = self.tags.get(idx).copied() else {
                    continue;
                };
                if tag == LayerTag::Fire {
                    continue;
                }
                let Some(pixel) = self.pixels.get_mut(idx) else {
                    continue;
                };
                if pixel.is_transparent() {
                    continue;
                }

                let dx = (px - cx) as f32;
                let dist = dx.hypot(eff_dy);
                if dist >= radius {
                    continue;
                }
                let linear = 1.0 - (dist / radius);
                let mut intensity = linear * (0.45 + 0.55 * linear);
                if py < ground_y_start && tag == LayerTag::Background {
                    intensity *= 0.5;
                }

                let scaled = (intensity * max_steps_f).clamp(0.0, max_steps_f);
                let base_step = scaled.floor() as u8;
                let frac = scaled - f32::from(base_step);
                let step = if base_step < max_steps && bayer_dither(px as usize, py as usize, frac)
                {
                    base_step + 1
                } else {
                    base_step
                };
                if step > 0 {
                    *pixel = pixel.apply_warm_light(step);
                }
            }
        }
    }

    /// Applies 1px directional rim-lighting onto silhouette edges facing `(light_x, light_y)`.
    pub fn apply_directional_rim_light(
        &mut self,
        light_x: i32,
        light_y: i32,
        max_radius: f32,
        rim_color: Rgba8,
        mix_255: u8,
        target_tags: &[LayerTag],
    ) {
        if mix_255 == 0
            || max_radius <= 0.0
            || !max_radius.is_finite()
            || rim_color.is_transparent()
            || target_tags.is_empty()
            || self.width == 0
            || self.height == 0
        {
            return;
        }
        let opaque_rim = Rgba8::rgb(rim_color.r, rim_color.g, rim_color.b);
        let half_mix = mix_255 / 2;
        let width_i32 = i32::from(self.width);
        let height_i32 = i32::from(self.height);
        let stride = usize::from(self.width);

        for py in 0..height_i32 {
            let row_offset = (py as usize) * stride;
            for px in 0..width_i32 {
                let idx = row_offset + (px as usize);
                let Some(tag) = self.tags.get(idx).copied() else {
                    continue;
                };
                if !target_tags.contains(&tag) {
                    continue;
                }
                let Some(cur_px) = self.pixels.get(idx).copied() else {
                    continue;
                };
                if cur_px.is_transparent() {
                    continue;
                }

                let vec_x = light_x - px;
                let vec_y = light_y - py;
                let dist = (vec_x as f32).hypot(vec_y as f32);
                if dist <= 0.0 || dist > max_radius {
                    continue;
                }

                let step_x = vec_x.signum();
                let step_y = vec_y.signum();
                let faces_edge = if vec_x.abs() >= vec_y.abs().saturating_mul(2) {
                    self.neighbor_differs(px + step_x, py, tag)
                } else if vec_y.abs() >= vec_x.abs().saturating_mul(2) {
                    self.neighbor_differs(px, py + step_y, tag)
                } else {
                    self.neighbor_differs(px + step_x, py, tag)
                        || self.neighbor_differs(px, py + step_y, tag)
                };
                if !faces_edge {
                    continue;
                }

                let factor = (1.0 - dist / max_radius).clamp(0.0, 1.0);
                let effective_mix = if factor >= 0.45 {
                    mix_255
                } else if factor >= 0.15 || bayer_dither(px as usize, py as usize, factor / 0.15) {
                    half_mix
                } else {
                    0
                };
                if effective_mix > 0 {
                    if let Some(slot) = self.pixels.get_mut(idx) {
                        let blended = cur_px.lerp(opaque_rim, effective_mix);
                        *slot = Rgba8::rgb(blended.r, blended.g, blended.b);
                    }
                }
            }
        }
    }

    /// Applies the rounded diorama corner transparency mask and 1px frame bevel.
    pub fn apply_rounded_frame(&mut self, outer: Rgba8, highlight: Rgba8) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let width_u16 = self.width;
        let height_u16 = self.height;
        let stride = usize::from(width_u16);
        let opaque_outer = Rgba8::rgb(outer.r, outer.g, outer.b);
        let opaque_highlight = Rgba8::rgb(highlight.r, highlight.g, highlight.b);

        for py in 0..height_u16 {
            let row_offset = usize::from(py) * stride;
            for px in 0..width_u16 {
                let idx = row_offset + usize::from(px);
                if is_corner_exterior(px, py, width_u16, height_u16) {
                    if let Some(slot) = self.pixels.get_mut(idx) {
                        *slot = Rgba8::TRANSPARENT;
                    }
                    if let Some(tag_slot) = self.tags.get_mut(idx) {
                        *tag_slot = LayerTag::Background;
                    }
                    continue;
                }
                if is_frame_border(px, py, width_u16, height_u16) {
                    if let Some(slot) = self.pixels.get_mut(idx) {
                        *slot = opaque_outer;
                    }
                    continue;
                }
                let below_top_border = py > 0
                    && py < height_u16 / 2
                    && is_frame_border(px, py - 1, width_u16, height_u16);
                let right_of_left_border = px > 0
                    && px < width_u16 / 2
                    && is_frame_border(px - 1, py, width_u16, height_u16);
                if below_top_border || right_of_left_border {
                    if let Some(slot) = self.pixels.get_mut(idx) {
                        if !slot.is_transparent() {
                            let blended = slot.lerp(opaque_highlight, 64);
                            *slot = Rgba8::rgb(blended.r, blended.g, blended.b);
                        }
                    }
                }
            }
        }
    }

    /// Copies every opaque pixel and its [`LayerTag`] from `overlay` onto `self`.
    ///
    /// Both canvases must share identical dimensions; mismatched overlays are ignored safely.
    pub fn blit_opaque_from(&mut self, overlay: &Self) {
        if self.width != overlay.width || self.height != overlay.height {
            return;
        }
        for ((dst_px, dst_tag), (&src_px, &src_tag)) in self
            .pixels
            .iter_mut()
            .zip(self.tags.iter_mut())
            .zip(overlay.pixels.iter().zip(overlay.tags.iter()))
        {
            if !src_px.is_transparent() {
                *dst_px = src_px;
                *dst_tag = src_tag;
            }
        }
    }

    /// Returns a nearest-neighbor upscaled RGBA byte buffer (`4 * w * scale * h * scale`).
    #[must_use]
    pub fn upscale_rgba_bytes(&self, scale: u8) -> Vec<u8> {
        let scale_usize = usize::from(scale);
        let src_w = usize::from(self.width);
        let src_h = usize::from(self.height);
        if scale_usize == 0 || src_w == 0 || src_h == 0 {
            return Vec::new();
        }
        let dst_row_bytes = src_w * scale_usize * 4;
        let mut out = Vec::with_capacity(dst_row_bytes * src_h * scale_usize);
        let mut row_buf = Vec::with_capacity(dst_row_bytes);

        for src_row in self.pixels.chunks_exact(src_w) {
            row_buf.clear();
            for &pixel in src_row {
                let bytes = [pixel.r, pixel.g, pixel.b, pixel.a];
                for _ in 0..scale_usize {
                    row_buf.extend_from_slice(&bytes);
                }
            }
            for _ in 0..scale_usize {
                out.extend_from_slice(&row_buf);
            }
        }
        out
    }

    #[inline]
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= i32::from(self.width) || y >= i32::from(self.height) {
            return None;
        }
        Some((y as usize) * usize::from(self.width) + (x as usize))
    }

    #[inline]
    fn neighbor_differs(&self, nx: i32, ny: i32, own_tag: LayerTag) -> bool {
        self.index(nx, ny)
            .and_then(|idx| self.tags.get(idx).copied())
            .is_some_and(|neighbor_tag| neighbor_tag != own_tag)
    }
}

#[inline]
const fn is_corner_exterior(x: u16, y: u16, width: u16, height: u16) -> bool {
    let from_right = width.saturating_sub(1).saturating_sub(x);
    let dist_x = if x < from_right { x } else { from_right };
    let from_bottom = height.saturating_sub(1).saturating_sub(y);
    let dist_y = if y < from_bottom { y } else { from_bottom };
    (dist_y == 0 && dist_x < 4)
        || (dist_y == 1 && dist_x < 2)
        || ((dist_y == 2 || dist_y == 3) && dist_x < 1)
}

#[inline]
const fn is_frame_border(x: u16, y: u16, width: u16, height: u16) -> bool {
    if is_corner_exterior(x, y, width, height) {
        return false;
    }
    if x == 0 || y == 0 || x == width.saturating_sub(1) || y == height.saturating_sub(1) {
        return true;
    }
    is_corner_exterior(x - 1, y, width, height)
        || is_corner_exterior(x + 1, y, width, height)
        || is_corner_exterior(x, y - 1, width, height)
        || is_corner_exterior(x, y + 1, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_clipped_ops_and_tags_ignore_out_of_bounds_and_transparent() {
        let mut canvas = Canvas::new(16, 12);
        assert_eq!(canvas.width(), 16);
        assert_eq!(canvas.height(), 12);
        assert_eq!(canvas.pixels().len(), 192);
        assert_eq!(canvas.tags().len(), 192);
        assert_eq!(canvas.get(-1, 0), None);
        assert_eq!(canvas.get(16, 0), None);
        assert_eq!(canvas.tag_at(-1, -1), LayerTag::Background);

        let hero_color = Rgba8::from_hex(0xC8_5A_28);
        canvas.set(4, 5, hero_color, LayerTag::Hero);
        assert_eq!(canvas.get(4, 5), Some(hero_color));
        assert_eq!(canvas.tag_at(4, 5), LayerTag::Hero);

        // Transparent write must not overwrite existing pixel or tag.
        canvas.set(4, 5, Rgba8::TRANSPARENT, LayerTag::Background);
        assert_eq!(canvas.get(4, 5), Some(hero_color));
        assert_eq!(canvas.tag_at(4, 5), LayerTag::Hero);

        // Out-of-bounds write must silently clip.
        canvas.set(-5, 99, hero_color, LayerTag::Hero);
        canvas.clear(Rgba8::from_hex(0x0A_0F_1F));
        assert_eq!(canvas.get(4, 5), Some(Rgba8::from_hex(0x0A_0F_1F)));
        assert_eq!(canvas.tag_at(4, 5), LayerTag::Background);
    }

    #[test]
    fn blend_fill_rect_ellipse_line_and_vband_produce_expected_pixels() {
        let mut canvas = Canvas::new(20, 20);
        let base = Rgba8::rgb(20, 40, 60);
        canvas.clear(base);

        canvas.blend(2, 2, Rgba8::rgb(220, 40, 60), 128);
        let blended = canvas.get(2, 2).expect("pixel within bounds");
        assert_eq!(blended.a, 255);
        assert!(blended.r > 110 && blended.r < 130);

        let rect_col = Rgba8::rgb(10, 200, 30);
        canvas.fill_rect(-2, 3, 6, 4, rect_col, LayerTag::Prop);
        assert_eq!(canvas.get(0, 3), Some(rect_col));
        assert_eq!(canvas.get(3, 6), Some(rect_col));
        assert_eq!(canvas.get(4, 3), Some(base));
        assert_eq!(canvas.tag_at(2, 4), LayerTag::Prop);

        let ellipse_col = Rgba8::rgb(240, 200, 50);
        canvas.fill_ellipse(10, 10, 3, 2, ellipse_col, LayerTag::Fire);
        assert_eq!(canvas.get(10, 10), Some(ellipse_col));
        assert_eq!(canvas.get(13, 10), Some(ellipse_col));
        assert_eq!(canvas.get(10, 12), Some(ellipse_col));
        assert_eq!(canvas.get(13, 12), Some(base));

        let line_col = Rgba8::rgb(255, 255, 255);
        canvas.draw_line(1, 18, 5, 14, line_col, LayerTag::Tent);
        for step in 0..=4 {
            assert_eq!(canvas.get(1 + step, 18 - step), Some(line_col));
            assert_eq!(canvas.tag_at(1 + step, 18 - step), LayerTag::Tent);
        }

        let top = Rgba8::rgb(10, 20, 30);
        let bottom = Rgba8::rgb(200, 210, 220);
        canvas.fill_dithered_vband(0, 20, 0, 8, top, bottom);
        // Row 0 has ratio 0.0 so every pixel must be `top`.
        for px in 0..20 {
            assert_eq!(canvas.get(px, 0), Some(top));
        }
        // Bottom row must contain `bottom` pixels.
        assert!((0..20).any(|px| canvas.get(px, 7) == Some(bottom)));
    }

    #[test]
    fn radial_firelight_warms_ground_and_skips_fire_tag() {
        let mut canvas = Canvas::new(280, 104);
        let ground = Rgba8::from_hex(0x18_29_27);
        let flame = Rgba8::from_hex(0xFF_FC_E0);
        canvas.clear(ground);
        canvas.set(140, 77, flame, LayerTag::Fire);

        canvas.apply_radial_firelight(140, 77, 64.0, 1.5, 5, 64);

        // Fire pixel itself must remain unchanged.
        assert_eq!(canvas.get(140, 77), Some(flame));
        // Adjacent ground pixel must be strongly warmed.
        let near = canvas.get(144, 77).expect("near pixel");
        assert!(near.r > ground.r + 80);
        // Distant corner pixel outside radius must remain unchanged.
        assert_eq!(canvas.get(0, 0), Some(ground));
        assert_eq!(canvas.get(279, 103), Some(ground));
    }

    #[test]
    fn directional_rim_light_highlights_only_light_facing_silhouette() {
        let mut canvas = Canvas::new(32, 24);
        let bg = Rgba8::from_hex(0x0A_0F_1F);
        let armor = Rgba8::from_hex(0x2B_5E_A8);
        let rim = Rgba8::from_hex(0xFF_B8_30);
        canvas.clear(bg);
        canvas.fill_rect(6, 8, 5, 6, armor, LayerTag::Hero);

        canvas.apply_directional_rim_light(24, 11, 28.0, rim, 180, &[LayerTag::Hero]);

        // Right edge (x = 10) faces the light at x = 24 and must be brightened toward gold.
        let right_edge = canvas.get(10, 10).expect("right edge");
        assert!(right_edge.r > armor.r + 60);
        // Left edge (x = 6) faces away from the light and must stay unchanged.
        assert_eq!(canvas.get(6, 10), Some(armor));
        // Interior pixel (x = 8) is not on a silhouette edge and must stay unchanged.
        assert_eq!(canvas.get(8, 10), Some(armor));
    }

    #[test]
    fn rounded_frame_matches_exact_corner_cutout_mask_on_280x104() {
        let mut canvas = Canvas::new(280, 104);
        let fill = Rgba8::from_hex(0x18_29_27);
        let outer = Rgba8::from_hex(0x1C_23_33);
        let highlight = Rgba8::from_hex(0x38_47_66);
        canvas.clear(fill);

        canvas.apply_rounded_frame(outer, highlight);

        // Exactly 8 transparent pixels per corner = 32 transparent pixels total.
        let transparent_count = canvas
            .pixels()
            .iter()
            .filter(|px| px.is_transparent())
            .count();
        assert_eq!(transparent_count, 32);

        // Verify top-left exact cutout coordinates and mirrors.
        for &(px, py) in &[
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (0, 1),
            (1, 1),
            (0, 2),
            (0, 3),
            (279, 0),
            (276, 0),
            (279, 103),
            (0, 103),
        ] {
            assert_eq!(canvas.get(px, py), Some(Rgba8::TRANSPARENT));
        }

        // Verify inner corner stair border pixels are `outer`.
        for &(px, py) in &[
            (4, 0),
            (3, 1),
            (2, 1),
            (1, 2),
            (1, 3),
            (0, 4),
            (275, 0),
            (278, 100),
        ] {
            assert_eq!(canvas.get(px, py), Some(outer));
        }

        // Top inner bevel pixel must be subtly highlighted while bottom-right interior is untouched.
        let top_inner = canvas.get(140, 1).expect("top inner pixel");
        assert_eq!(top_inner, fill.lerp(highlight, 64));
        assert_eq!(canvas.get(140, 102), Some(fill));
        assert_eq!(canvas.get(278, 52), Some(fill));
    }

    #[test]
    fn upscale_rgba_bytes_repeats_each_pixel_nearest_neighbor() {
        let mut canvas = Canvas::new(2, 2);
        let red = Rgba8::rgb(255, 0, 0);
        let blue = Rgba8::rgb(0, 0, 255);
        canvas.set(0, 0, red, LayerTag::Background);
        canvas.set(1, 1, blue, LayerTag::Background);

        let scaled = canvas.upscale_rgba_bytes(3);
        assert_eq!(scaled.len(), 2 * 3 * 2 * 3 * 4);

        // Top-left 3x3 block is red.
        for py in 0..3 {
            for px in 0..3 {
                let offset = (py * 6 + px) * 4;
                assert_eq!(&scaled[offset..offset + 4], &[255, 0, 0, 255]);
            }
        }
        // Top-right 3x3 block is transparent.
        let tr_offset = 3 * 4;
        assert_eq!(&scaled[tr_offset..tr_offset + 4], &[0, 0, 0, 0]);
        // Bottom-right 3x3 block is blue.
        let br_offset = (5 * 6 + 5) * 4;
        assert_eq!(&scaled[br_offset..br_offset + 4], &[0, 0, 255, 255]);

        assert_eq!(canvas.upscale_rgba_bytes(0), [] as [u8; 0]);
    }
}
