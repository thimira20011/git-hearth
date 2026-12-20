//! L7: Atmospheric particles (smoke plume, rising embers, fireflies, and seasonal weather).

use std::f32::consts::TAU;

use crate::canvas::{Canvas, LayerTag};
use crate::model::{
    Biome, FRAME_COUNT, FireTier, NATIVE_HEIGHT, NATIVE_WIDTH, Season, Theme, WeatherOverride,
};
use crate::palette::{Rgba8, bayer_dither};
use crate::rng::SeededRng;

use super::{FIRE_BASE_Y, FIRE_CX, FrameCtx};

pub(super) fn draw_particle_layer(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    root_rng: &SeededRng,
    flame_top_y: i32,
) {
    let mut rng = root_rng.fork("particles");

    draw_smoke_plume(canvas, ctx, &mut rng, flame_top_y);
    draw_rising_embers(canvas, ctx, &mut rng);

    if ctx.theme == Theme::Dark
        && ctx.world.firefly_count > 0
        && ctx.world.season != Season::Winter
        && ctx.world.biome != Biome::PineSnow
    {
        draw_fireflies(canvas, ctx, &mut rng);
    }

    draw_weather_particles(canvas, ctx, &mut rng);
}

fn draw_smoke_plume(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    rng: &mut SeededRng,
    flame_top_y: i32,
) {
    let base_puffs: usize = match ctx.theme {
        Theme::Dark => 7,
        Theme::Light => 11,
    };
    let puff_count = base_puffs + if ctx.world.banked_hearth { 3 } else { 0 };
    let wind_dir: f32 = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let rise_span = (flame_top_y - 6).max(20) as f32;

    // Period 12 divides FRAME_COUNT = 24 seamlessly (2 continuous smoke cycles)
    for idx in 0..puff_count {
        let phase_off = (idx * 12) / puff_count.max(1);
        let swirl_seed = rng.next_f32() * TAU;
        let t = ((ctx.frame + phase_off) % 12) as f32 / 12.0;

        let py = (flame_top_y as f32 - 2.0 - t * rise_span).round() as i32;
        let px =
            (FIRE_CX as f32 + (t * TAU + swirl_seed).sin() * (2.0 + t * 2.8) + wind_dir * t * 12.0)
                .round() as i32;

        // Smooth fade-in and fade-out envelope (0 at t=0 and t=1 -> zero loop pop)
        let env = (t * std::f32::consts::PI).sin();
        let base_alpha: f32 = match ctx.theme {
            Theme::Dark => 95.0,
            Theme::Light => 155.0,
        };
        let alpha = (env * base_alpha) as u8;
        if alpha < 18 {
            continue;
        }

        let puff_w = if t > 0.35 && t < 0.85 { 3 } else { 2 };
        let puff_h = if t > 0.45 && t < 0.8 { 2 } else { 1 };
        for dy in 0..puff_h {
            for dx in 0..puff_w {
                let cx = px + dx;
                let cy = py + dy;
                if cx >= 0 && cy >= 0 && bayer_dither(cx as usize, cy as usize, env * 0.85) {
                    canvas.blend(cx, cy, ctx.pal.smoke_tint, alpha);
                }
            }
        }
    }
}

fn draw_rising_embers(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let count = usize::from(ctx.world.ember_count);
    let period = if ctx.world.fire_tier == FireTier::Eternal {
        24_usize
    } else {
        12_usize
    };

    for _ in 0..count {
        let start_dx = rng.gen_range_i32(-7, 7);
        let phase_off = rng.gen_range_usize(period);
        let max_rise = rng.gen_range_i32(26, 52) as f32;
        let drift = (rng.next_f32() - 0.5) * 18.0;
        let spiral_phase = rng.next_f32() * TAU;

        let t = ((ctx.frame + phase_off) % period) as f32 / period as f32;
        if t < 0.04 || t > 0.94 {
            continue;
        }

        let ex =
            (FIRE_CX as f32 + start_dx as f32 + drift * t + (t * TAU + spiral_phase).sin() * 2.8)
                .round() as i32;
        let ey = (FIRE_BASE_Y as f32 - 6.0 - t * max_rise).round() as i32;

        let color = if t < 0.22 {
            ctx.pal.fire.core
        } else if t < 0.48 {
            ctx.pal.fire.yellow
        } else if t < 0.74 {
            ctx.pal.fire.orange
        } else {
            ctx.pal.fire.crimson
        };
        canvas.set(ex, ey, color, LayerTag::Fire);
    }
}

fn draw_fireflies(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let count = usize::from(ctx.world.firefly_count);
    for idx in 0..count {
        // Place fireflies gracefully across left and right panoramic woodland wings
        let on_left = idx % 2 == 0;
        let base_x = if on_left {
            rng.gen_range_i32(14, 86)
        } else {
            rng.gen_range_i32(194, 266)
        };
        let base_y = rng.gen_range_i32(50, 86);
        let amp_x = 3.5 + rng.next_f32() * 5.0;
        let amp_y = 2.0 + rng.next_f32() * 3.5;
        let phi_x = rng.next_f32() * TAU;
        let phi_y = rng.next_f32() * TAU;
        let glow_off = rng.gen_range_usize(8);

        // Seamless figure-8 Lissajous orbit (exact 24-frame period)
        let fx = (base_x as f32 + (ctx.theta24 + phi_x).sin() * amp_x).round() as i32;
        let fy = (base_y as f32 + (2.0 * ctx.theta24 + phi_y).sin() * amp_y).round() as i32;

        let pulse = (ctx.frame + glow_off) % 8;
        if pulse < 4 {
            canvas.set(fx, fy, ctx.pal.firefly_core, LayerTag::Fire);
            if pulse == 1 || pulse == 2 {
                canvas.blend(fx - 1, fy, ctx.pal.firefly_glow, 125);
                canvas.blend(fx + 1, fy, ctx.pal.firefly_glow, 125);
                canvas.blend(fx, fy - 1, ctx.pal.firefly_glow, 125);
                canvas.blend(fx, fy + 1, ctx.pal.firefly_glow, 125);
            }
        } else {
            canvas.blend(fx, fy, ctx.pal.firefly_glow, 95);
        }
    }
}

fn draw_weather_particles(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let w = i32::from(NATIVE_WIDTH);
    let h = i32::from(NATIVE_HEIGHT);

    match ctx.world.weather {
        WeatherOverride::Clear => return,
        WeatherOverride::Rain => {
            draw_rain_weather(canvas, ctx, rng, w, h);
            return;
        }
        WeatherOverride::Mist => {
            draw_mist_weather(canvas, ctx, w);
            return;
        }
        WeatherOverride::Auto | WeatherOverride::Meteor => {}
    }

    // 1. Snowfall (Winter season or PineSnow biome) — exact seamless 24-frame vertical tile wrap
    if ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow {
        let snow_col = Rgba8::rgb(236, 246, 255);
        let half_h = h / 2;
        for idx in 0..24_usize {
            let start_x = rng.gen_range_i32(0, w - 1);
            let sway_phase = rng.next_f32() * TAU;
            let big = idx % 4 == 0;
            let sway = ((ctx.theta24 + sway_phase).sin() * 2.8).round() as i32;
            let px = (start_x + sway).rem_euclid(w);

            if big {
                let start_y = rng.gen_range_i32(0, h - 1);
                let dy = ((ctx.frame * h as usize) / FRAME_COUNT) as i32;
                let py = (start_y + dy).rem_euclid(h);
                canvas.blend(px, py, snow_col, 225);
                canvas.blend(px + 1, py, snow_col, 130);
            } else {
                let start_y = rng.gen_range_i32(0, half_h - 1);
                let dy = ((ctx.frame * half_h as usize) / FRAME_COUNT) as i32;
                let py_top = (start_y + dy).rem_euclid(half_h);
                canvas.blend(px, py_top, snow_col, 170);
                canvas.blend(px, py_top + half_h, snow_col, 170);
            }
        }
    }

    // 2. Drifting autumn / memory leaves — exact 24-frame wrap
    if ctx.world.season == Season::Autumn
        || ctx.world.biome == Biome::AutumnWoods
        || ctx.world.has_memory_leaves
    {
        let leaf_colors = [
            Rgba8::rgb(217, 89, 38),
            Rgba8::rgb(232, 139, 46),
            Rgba8::rgb(240, 185, 67),
        ];
        for idx in 0..18_usize {
            let start_x = rng.gen_range_i32(4, w - 5);
            let start_y = rng.gen_range_i32(0, h - 1);
            let sway_phase = rng.next_f32() * TAU;
            let dy = ((ctx.frame * h as usize) / FRAME_COUNT) as i32;
            let sway = ((ctx.theta24 + sway_phase).sin() * 5.0).round() as i32;
            let px = (start_x + sway).rem_euclid(w);
            let py = (start_y + dy).rem_euclid(h);
            let col = leaf_colors[idx % leaf_colors.len()];
            canvas.set(px, py, col, LayerTag::Prop);
            if idx % 3 == 0 {
                canvas.set(px + 1, py, col, LayerTag::Prop);
            }
        }
    } else if ctx.world.season == Season::Spring && ctx.world.biome != Biome::PineSnow {
        // Gentle drifting spring petals — exact seamless half-height tile + breeze sway
        let half_h = h / 2;
        for _ in 0..11_usize {
            let start_x = rng.gen_range_i32(0, w - 1);
            let start_y = rng.gen_range_i32(0, half_h - 1);
            let phase = rng.next_f32() * TAU;
            let dy = ((ctx.frame * half_h as usize) / FRAME_COUNT) as i32;
            let sway = ((ctx.theta24 + phase).sin() * 6.0).round() as i32;
            let px = (start_x + sway).rem_euclid(w);
            let py_top = (start_y + dy).rem_euclid(half_h);
            canvas.blend(px, py_top, ctx.pal.particle_season, 185);
            canvas.blend(px, py_top + half_h, ctx.pal.particle_season, 185);
        }
    }

    // 3. Ascending cyan/violet mana motes in ArcaneRuins biome (span 48 = 2px/frame over 24 frames)
    if ctx.world.biome == Biome::ArcaneRuins {
        let span = 48_usize;
        for idx in 0..14_usize {
            let base_x = rng.gen_range_i32(14, w - 15);
            let start_off = rng.gen_range_usize(span);
            let step = (ctx.frame * span) / FRAME_COUNT;
            let local_y = (start_off + span - (step % span)) % span;
            let py = 30 + local_y as i32;
            let px = base_x + ((ctx.theta24 + idx as f32).sin() * 2.5).round() as i32;
            let col = if idx % 2 == 0 {
                ctx.pal.rune_glow
            } else {
                ctx.pal.aurora_b
            };
            canvas.blend(px, py, col, 175);
        }
    }
}

fn draw_rain_weather(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng, w: i32, h: i32) {
    let rain_col = match ctx.theme {
        Theme::Dark => ctx.pal.water_glint.lerp(Rgba8::rgb(175, 212, 245), 140),
        Theme::Light => ctx.pal.water_light.lerp(Rgba8::rgb(120, 155, 190), 120),
    };
    let splash_col = match ctx.theme {
        Theme::Dark => Rgba8::rgb(205, 232, 255),
        Theme::Light => Rgba8::rgb(240, 248, 255),
    };

    // Seamless 12-frame rainfall streaks (period 12 divides FRAME_COUNT = 24 twice)
    let tile_h = 48_i32;
    let step_y = ((ctx.frame % 12) * tile_h as usize / 12) as i32;
    for _ in 0..34_usize {
        let base_x = rng.gen_range_i32(0, w - 1);
        let base_y = rng.gen_range_i32(0, tile_h - 1);
        let streak_len = 3_i32;
        for rep in 0..3_i32 {
            let head_y = ((base_y + step_y) % tile_h) + rep * tile_h;
            if head_y >= h {
                continue;
            }
            let head_x = (base_x - step_y / 3).rem_euclid(w);
            for s in 0..streak_len {
                let px = (head_x + s / 2).rem_euclid(w);
                let py = head_y - s;
                if py >= 0 && py < h {
                    canvas.blend(px, py, rain_col, (185 - s * 40).max(55) as u8);
                }
            }
        }
    }

    // Subtle puddle splash rings on the clearing ground (period 8 divides 24)
    for idx in 0..10_usize {
        let sx = rng.gen_range_i32(18, w - 19);
        let sy = rng.gen_range_i32(82, h - 6);
        let phase = (ctx.frame + idx * 3) % 8;
        if phase == 0 {
            canvas.blend(sx, sy, splash_col, 190);
        } else if phase == 1 {
            canvas.blend(sx - 1, sy, splash_col, 145);
            canvas.blend(sx + 1, sy, splash_col, 145);
            canvas.blend(sx, sy - 1, splash_col, 120);
        } else if phase == 2 {
            canvas.blend(sx - 2, sy, splash_col, 95);
            canvas.blend(sx + 2, sy, splash_col, 95);
        }
    }
}

fn draw_mist_weather(canvas: &mut Canvas, ctx: &FrameCtx<'_>, w: i32) {
    let mist_col = match ctx.theme {
        Theme::Dark => ctx.pal.smoke_tint.lerp(Rgba8::rgb(172, 194, 218), 115),
        Theme::Light => Rgba8::rgb(245, 247, 250),
    };
    let alpha = match ctx.theme {
        Theme::Dark => 86_u8,
        Theme::Light => 122_u8,
    };

    // Two smoothly drifting Bayer-dithered low mist ribbons over horizon & clearing (exact 24-frame period)
    for py in 62..94_i32 {
        let v_center = (py as f32 - 78.0).abs() / 16.0;
        let v_env = (1.0 - v_center).clamp(0.0, 1.0);
        if v_env <= 0.05 {
            continue;
        }
        for px in 0..w {
            let xf = px as f32;
            let wave_a = (xf * 0.045 - ctx.theta24).sin();
            let wave_b = (xf * 0.028 + ctx.theta24 + py as f32 * 0.22).cos();
            let density = v_env * (0.34 + 0.28 * wave_a + 0.16 * wave_b);
            if density > 0.18 && bayer_dither(px as usize, py as usize, density * 0.72) {
                canvas.blend(px, py, mist_col, alpha);
            }
        }
    }
}
