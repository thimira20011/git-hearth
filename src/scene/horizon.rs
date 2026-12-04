//! L1: Far parallax horizon (mountains, snow peaks, ruined viaduct, or coastal ocean + lighthouse).

use std::f32::consts::TAU;

use crate::canvas::{Canvas, LayerTag};
use crate::model::{Biome, NATIVE_WIDTH};
use crate::palette::Rgba8;
use crate::rng::SeededRng;

use super::{FrameCtx, HORIZON_Y};

pub(super) fn draw_horizon_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("horizon");
    let phase_a = rng.next_f32() * TAU;
    let phase_b = rng.next_f32() * TAU;
    let width = i32::from(NATIVE_WIDTH);

    match ctx.world.biome {
        Biome::ForestClearing | Biome::AutumnWoods => {
            // Sweeping twin-ridge valley mountains spanning 280px
            for x in 0..width {
                let xf = x as f32;
                let far_y = (45.0
                    + (xf * 0.032 + phase_a).sin() * 7.5
                    + (xf * 0.085 + phase_b).cos() * 2.8)
                    .round() as i32;
                canvas.draw_line(
                    x,
                    far_y,
                    x,
                    HORIZON_Y + 1,
                    ctx.pal.mountain_far,
                    LayerTag::Background,
                );

                let near_y = (53.0 + (xf * 0.044 + phase_b).sin() * 5.0 + (xf * 0.11).cos() * 2.0)
                    .round() as i32;
                canvas.draw_line(
                    x,
                    near_y,
                    x,
                    HORIZON_Y + 1,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
            }
        }
        Biome::PineSnow => {
            // Six dramatic jagged alpine snow peaks across the panoramic horizon
            let peaks = [
                (22 + rng.gen_range_i32(-6, 6), 27),
                (70 + rng.gen_range_i32(-6, 6), 31),
                (118 + rng.gen_range_i32(-6, 6), 33),
                (168 + rng.gen_range_i32(-6, 6), 32),
                (216 + rng.gen_range_i32(-6, 6), 29),
                (260 + rng.gen_range_i32(-6, 6), 26),
            ];
            for x in 0..width {
                let mut far_y = HORIZON_Y - 2;
                let mut lit_side = false;
                for &(px, py) in &peaks {
                    let candidate = py + ((x - px).abs() * 7) / 11;
                    if candidate < far_y {
                        far_y = candidate;
                        lit_side = x >= px;
                    }
                }
                for y in far_y..=(HORIZON_Y + 1) {
                    let is_snow_cap = y - far_y < 7 && (lit_side || (y - far_y) < 3);
                    let col = if is_snow_cap {
                        ctx.pal.foliage[3]
                    } else if lit_side {
                        ctx.pal.mountain_near
                    } else {
                        ctx.pal.mountain_far
                    };
                    canvas.set(x, y, col, LayerTag::Background);
                }
            }
        }
        Biome::ArcaneRuins => {
            // Distant craggy hills + silhouetted ruined viaduct arches and twin rune obelisks
            for x in 0..width {
                let xf = x as f32;
                let ridge_y = (48.0 + (xf * 0.036 + phase_a).sin() * 5.5).round() as i32;
                canvas.draw_line(
                    x,
                    ridge_y,
                    x,
                    HORIZON_Y + 1,
                    ctx.pal.mountain_far,
                    LayerTag::Background,
                );
            }
            // Ruined stone viaduct bridge on left-center horizon (x = 34..108)
            let deck_y = 44;
            canvas.fill_rect(
                34,
                deck_y,
                74,
                3,
                ctx.pal.mountain_near,
                LayerTag::Background,
            );
            // Broken weathered notch in the viaduct deck
            canvas.fill_rect(66, deck_y, 9, 3, ctx.pal.sky[2], LayerTag::Background);
            for pillar_x in [36, 51, 64, 77, 92, 103] {
                canvas.fill_rect(
                    pillar_x,
                    deck_y + 2,
                    5,
                    19,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
            }
            // Distant glowing monolith spires on right ridge
            for &(sx, top_y) in &[(194, 34), (248, 38)] {
                canvas.fill_rect(
                    sx,
                    top_y + 3,
                    6,
                    63 - top_y,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
                canvas.fill_rect(
                    sx + 1,
                    top_y,
                    4,
                    3,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
                canvas.set(sx + 2, top_y + 6, ctx.pal.rune_glow, LayerTag::Background);
                canvas.set(sx + 3, top_y + 9, ctx.pal.rune_glow, LayerTag::Background);
            }
        }
        Biome::CoastalCliff => {
            // Left coastal headland mountains tapering gracefully down toward open sea (x = 184..280)
            for x in 0..196_i32 {
                let xf = x as f32;
                let taper = if x > 144 { (x - 144) / 2 } else { 0 };
                let ridge_y = (43.0 + (xf * 0.038 + phase_a).sin() * 5.5).round() as i32 + taper;
                if ridge_y <= HORIZON_Y {
                    canvas.draw_line(
                        x,
                        ridge_y,
                        x,
                        HORIZON_Y + 1,
                        ctx.pal.mountain_far,
                        LayerTag::Background,
                    );
                }
            }
            // Wide sparkling ocean band on right panoramic vista (x = 184..280, y = 49..65)
            canvas.fill_dithered_vband(184, width, 49, 57, ctx.pal.water_dark, ctx.pal.water_light);
            canvas.fill_rect(
                184,
                57,
                width - 184,
                9,
                ctx.pal.water_dark,
                LayerTag::Background,
            );
            // Animated horizontal ocean wave glints (periods 6 & 8, exact divisors of 24)
            for wave_idx in 0..22_i32 {
                let wx = 186 + ((wave_idx * 19 + rng.gen_range_i32(0, 11)) % 88);
                let wy = 51 + (wave_idx % 6) * 2;
                let period = if wave_idx % 2 == 0 { 6 } else { 8 };
                let active = (ctx.frame + wave_idx as usize) % period < 3;
                if active {
                    let glint_w = if wave_idx % 3 == 0 { 4 } else { 3 };
                    canvas.fill_rect(
                        wx,
                        wy,
                        glint_w,
                        1,
                        ctx.pal.water_glint,
                        LayerTag::Background,
                    );
                }
            }
            // Larger detailed red-and-white coastal lighthouse on rocky sea stack (cx = 250)
            draw_coastal_lighthouse(canvas, 250, ctx);
        }
    }
}

fn draw_coastal_lighthouse(canvas: &mut Canvas, lx: i32, ctx: &FrameCtx<'_>) {
    // Rocky island sea stack anchored on ocean horizon
    canvas.fill_ellipse(lx, 51, 10, 4, ctx.pal.mountain_near, LayerTag::Background);
    canvas.fill_ellipse(lx - 1, 50, 7, 2, ctx.pal.stone_mid, LayerTag::Background);

    let white = Rgba8::rgb(232, 236, 242);
    let white_shade = Rgba8::rgb(176, 186, 202);
    let red = Rgba8::rgb(204, 62, 54);
    let red_shade = Rgba8::rgb(142, 42, 42);
    let iron = ctx.pal.stone_dark;

    // Tapered red-and-white striped lighthouse tower (y = 33..=50)
    for dy in 0..=17_i32 {
        let py = 33 + dy;
        let half_w = if dy < 6 { 3 } else { 4 };
        let is_red = (dy / 3) % 2 == 1;
        for dx in -half_w..=half_w {
            let shaded = dx >= half_w - 1;
            let col = if is_red {
                if shaded { red_shade } else { red }
            } else if shaded {
                white_shade
            } else {
                white
            };
            canvas.set(lx + dx, py, col, LayerTag::Background);
        }
    }
    // Tiny warm glowing tower window
    canvas.fill_rect(lx - 1, 41, 2, 2, ctx.pal.fire.gold, LayerTag::Background);

    // Iron observation gallery deck + lantern glass housing + red cupola dome
    canvas.fill_rect(lx - 5, 32, 11, 2, iron, LayerTag::Background);
    canvas.fill_rect(lx - 3, 28, 7, 4, iron, LayerTag::Background);
    canvas.fill_rect(lx - 2, 29, 5, 3, ctx.pal.fire.yellow, LayerTag::Fire);
    canvas.fill_rect(lx - 1, 29, 3, 2, ctx.pal.fire.core, LayerTag::Fire);
    canvas.fill_rect(lx - 3, 27, 7, 1, red, LayerTag::Background);
    canvas.fill_rect(lx - 2, 26, 5, 1, red, LayerTag::Background);
    canvas.fill_rect(lx - 1, 25, 3, 1, red_shade, LayerTag::Background);

    // Sweeping golden lighthouse beacon beam (period 12 -> 2 clean sweeps per 24-frame loop)
    let beam_phase = ctx.frame % 12;
    if (1..=5).contains(&beam_phase) {
        let beam_len: i32 = match beam_phase {
            3 => 24,
            2 | 4 => 18,
            _ => 11,
        };
        for step in 1..=beam_len {
            let half_spread = 1 + step / 7;
            let alpha = (175 - step * 6).max(28) as u8;
            let base_y = 30 - step / 5;
            for sy in -half_spread..=half_spread {
                canvas.blend(lx - 2 - step, base_y + sy, ctx.pal.fire.yellow, alpha);
            }
        }
    } else if (7..=10).contains(&beam_phase) {
        let beam_len: i32 = if beam_phase == 8 || beam_phase == 9 {
            20
        } else {
            12
        };
        for step in 1..=beam_len {
            let half_spread = 1 + step / 8;
            let alpha = (165 - step * 7).max(28) as u8;
            let base_y = 30 - step / 5;
            for sy in -half_spread..=half_spread {
                canvas.blend(lx + 2 + step, base_y + sy, ctx.pal.fire.yellow, alpha);
            }
        }
    }
}
