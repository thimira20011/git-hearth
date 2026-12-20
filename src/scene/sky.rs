//! L0: Sky dome gradient, aurora borealis, starfield, constellation, moon/sun, clouds, and meteors.

use crate::canvas::{Canvas, LayerTag};
use crate::model::{AuroraLevel, NATIVE_WIDTH, SpecialEvent, Theme, WeatherOverride};
use crate::palette::{Rgba8, bayer_dither};
use crate::rng::SeededRng;

use super::{CELESTIAL_X, FrameCtx, HORIZON_Y};

pub(super) fn draw_sky_bands(canvas: &mut Canvas, pal: &crate::palette::ScenePalette) {
    let width = i32::from(NATIVE_WIDTH);
    let sky = pal.sky;
    canvas.fill_dithered_vband(0, width, 0, 18, sky[0], sky[1]);
    canvas.fill_dithered_vband(0, width, 18, 38, sky[1], sky[2]);
    canvas.fill_dithered_vband(0, width, 38, HORIZON_Y + 1, sky[2], sky[3]);
}

pub(super) fn draw_sky_dynamic(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut sky_rng = root_rng.fork("sky");

    match ctx.theme {
        Theme::Dark => {
            if ctx.world.aurora != AuroraLevel::None {
                draw_aurora(canvas, ctx);
            }
            draw_starfield(canvas, ctx, &mut sky_rng);
            if ctx.world.has_grand_constellation {
                draw_grand_constellation(canvas, ctx);
            }
            draw_moon(canvas, ctx, &mut sky_rng);
            if ctx.world.weather == WeatherOverride::Meteor {
                draw_meteor_shower(canvas, ctx);
            } else if ctx.world.has_shooting_star {
                draw_shooting_star(canvas, ctx);
            }
            if ctx.world.special_event == SpecialEvent::NewYear {
                draw_new_year_fireworks(canvas, ctx);
            }
        }
        Theme::Light => {
            draw_dawn_sun(canvas, ctx);
            draw_morning_clouds(canvas, ctx, &mut sky_rng);
        }
    }
}

pub(super) fn draw_sky_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    draw_sky_bands(canvas, &ctx.pal);
    draw_sky_dynamic(canvas, ctx, root_rng);
}

fn draw_new_year_fireworks(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // Two staggered 12-frame starbursts (period 12 divides 24 cleanly) in open upper-center sky
    let bursts: [(i32, i32, usize, Rgba8); 2] = [
        (112, 16, 0, ctx.pal.fire.yellow),
        (170, 14, 6, ctx.pal.aurora_a),
    ];
    let dirs: [(i32, i32); 8] = [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];

    for (cx, cy, offset, accent) in bursts {
        let step = (ctx.frame + offset) % 12;
        if step == 0 {
            canvas.set(cx, cy, ctx.pal.fire.core, LayerTag::Fire);
        } else if (1..=6).contains(&step) {
            let radius = step as i32;
            let fade = if step <= 3 { 220 } else { 130 };
            for &(dx, dy) in &dirs {
                let scale = if dx != 0 && dy != 0 {
                    (radius * 3) / 4
                } else {
                    radius
                };
                let px = cx + dx * scale;
                let py = cy + dy * scale;
                let col = if step <= 2 { ctx.pal.fire.core } else { accent };
                canvas.blend(px, py, col, fade);
            }
        }
    }
}

fn draw_aurora(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let vivid = ctx.world.aurora == AuroraLevel::Vivid;
    let ribbon_h: i32 = if vivid { 18 } else { 12 };
    // Advance aurora phase on 2-frame steps (12 smooth states over 24 frames = 5 FPS silky drift)
    // to reduce 10Hz Bayer dither shimmer and cut dark-theme GIF delta overhead.
    let aurora_theta =
        std::f32::consts::TAU * ((ctx.frame / 2) as f32) / ((crate::model::FRAME_COUNT / 2) as f32);

    for x in 16..264_i32 {
        let xf = x as f32;
        let edge_fade = {
            let norm = (xf - 16.0) / 248.0;
            (norm * std::f32::consts::PI).sin()
        };
        let wave =
            (xf * 0.042 + aurora_theta).sin() * 3.8 + (xf * 0.088 - aurora_theta).cos() * 2.2;
        let base_y = (18.0 + wave).round() as i32;

        for dy in 0..ribbon_h {
            let py = base_y - dy;
            if !(2..36).contains(&py) {
                continue;
            }
            let v_frac = dy as f32 / ribbon_h as f32;
            let density = edge_fade * (1.0 - v_frac) * if vivid { 0.85 } else { 0.62 };
            if bayer_dither(x as usize, py as usize, density) {
                let color = if v_frac < 0.45 {
                    ctx.pal.aurora_a
                } else {
                    ctx.pal
                        .aurora_a
                        .lerp(ctx.pal.aurora_b, ((v_frac - 0.45) * 380.0).min(255.0) as u8)
                };
                canvas.blend(x, py, color, if vivid { 135 } else { 100 });
            }
        }

        // Secondary high violet curtain for Vivid aurora
        if vivid {
            let wave2 = (xf * 0.062 - aurora_theta + 1.4).sin() * 2.8;
            let base2 = (12.0 + wave2).round() as i32;
            for dy in 0..8_i32 {
                let py = base2 - dy;
                if !(2..28).contains(&py) {
                    continue;
                }
                let density = edge_fade * (1.0 - dy as f32 / 8.0) * 0.52;
                if bayer_dither(x as usize, py as usize, density) {
                    canvas.blend(x, py, ctx.pal.aurora_b, 95);
                }
            }
        }
    }
}

fn draw_starfield(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let star_count = 58 + rng.gen_range_usize(16);
    let periods = [8_usize, 12_usize, 24_usize];

    for _ in 0..star_count {
        let sx = rng.gen_range_i32(4, i32::from(NATIVE_WIDTH) - 5);
        let sy = rng.gen_range_i32(3, 46);
        let period = periods[rng.gen_range_usize(periods.len())];
        let phase_off = rng.gen_range_usize(period);
        let bright_star = rng.chance(0.28);

        // Keep stars clear of the moon halo disk
        let dx = sx - CELESTIAL_X;
        let dy = sy - 17;
        if dx * dx + dy * dy <= 121 {
            continue;
        }

        let step = (ctx.frame + phase_off) % period;
        let peak = step == 0 || step == 1;
        let mid = step == 2 || step == period - 1;

        if bright_star && peak {
            canvas.set(sx, sy, ctx.pal.celestial_core, LayerTag::Background);
            canvas.blend(sx - 1, sy, ctx.pal.celestial_halo, 160);
            canvas.blend(sx + 1, sy, ctx.pal.celestial_halo, 160);
            canvas.blend(sx, sy - 1, ctx.pal.celestial_halo, 160);
            canvas.blend(sx, sy + 1, ctx.pal.celestial_halo, 160);
        } else if bright_star || mid {
            canvas.blend(
                sx,
                sy,
                ctx.pal.celestial_core,
                if bright_star { 205 } else { 160 },
            );
        } else {
            canvas.blend(sx, sy, ctx.pal.celestial_halo, 115);
        }
    }
}

fn draw_grand_constellation(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // 7-star luminous hearth-diamond constellation in upper-left sky for 1,000+ star legends
    const STARS: [(i32, i32); 7] = [
        (48, 7),
        (57, 12),
        (48, 19),
        (39, 12),
        (48, 13),
        (32, 9),
        (64, 9),
    ];
    let pulse = (ctx.frame % 12) < 5;
    for &(sx, sy) in &STARS {
        canvas.set(sx, sy, ctx.pal.fire.yellow, LayerTag::Background);
        if pulse {
            canvas.blend(sx - 1, sy, ctx.pal.fire.gold, 135);
            canvas.blend(sx + 1, sy, ctx.pal.fire.gold, 135);
            canvas.blend(sx, sy - 1, ctx.pal.fire.gold, 135);
            canvas.blend(sx, sy + 1, ctx.pal.fire.gold, 135);
        }
    }
}

fn draw_moon(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let mx = CELESTIAL_X;
    let my = 17;
    let moon_phase = rng.gen_range_u32(3); // 0 = crescent, 1 = gibbous, 2 = full

    // Soft Bayer-dithered outer lunar halo (r = 11)
    for dy in -11..=11_i32 {
        for dx in -11..=11_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 121 && d2 > 34 {
                let px = mx + dx;
                let py = my + dy;
                let t = 1.0 - (d2 as f32).sqrt() / 11.5;
                if px >= 0 && py >= 0 && bayer_dither(px as usize, py as usize, t * 0.72) {
                    canvas.blend(px, py, ctx.pal.celestial_halo, 112);
                }
            }
        }
    }

    // Crisp moon disk (r = 6)
    for dy in -6..=6_i32 {
        for dx in -6..=6_i32 {
            if dx * dx + dy * dy <= 34 {
                let in_bite = match moon_phase {
                    0 => (dx - 3) * (dx - 3) + (dy + 1) * (dy + 1) <= 22,
                    1 => (dx - 5) * (dx - 5) + (dy + 1) * (dy + 1) <= 18,
                    _ => false,
                };
                if in_bite {
                    continue;
                }
                let crater =
                    (dx == -2 && dy == 1) || (dx == 1 && dy == 2) || (dx == -1 && dy == -2);
                let col = if crater {
                    ctx.pal.celestial_core.lerp(ctx.pal.celestial_halo, 72)
                } else {
                    ctx.pal.celestial_core
                };
                canvas.set(mx + dx, my + dy, col, LayerTag::Background);
            }
        }
    }
}

fn draw_shooting_star(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // Active for 8 crisp frames (6..=13), absent elsewhere -> exact seamless 24-frame loop
    if !(6..=13).contains(&ctx.frame) {
        return;
    }
    let step = (ctx.frame - 6) as i32;
    let hx = 74 + step * 11;
    let hy = 6 + step * 2;
    canvas.set(hx, hy, ctx.pal.fire.core, LayerTag::Background);
    for tail in 1..=7_i32 {
        let tx = hx - tail * 2;
        let ty = hy - (tail * 2) / 3;
        let alpha = (215 - tail * 26).max(30) as u8;
        canvas.blend(tx, ty, ctx.pal.celestial_core, alpha);
    }
}

fn draw_meteor_shower(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // Three staggered seamless 8-frame meteor streaks across the 24-frame cycle
    const STREAKS: [(usize, i32, i32, i32); 3] = [(0, 42, 5, 11), (8, 118, 4, 10), (16, 174, 8, 9)];
    for (start_frame, x0, y0, dx_step) in STREAKS {
        let local =
            (ctx.frame + crate::model::FRAME_COUNT - start_frame) % crate::model::FRAME_COUNT;
        if local < 8 {
            let step = local as i32;
            let hx = x0 + step * dx_step;
            let hy = y0 + step * 2;
            canvas.set(hx, hy, ctx.pal.fire.core, LayerTag::Background);
            for tail in 1..=7_i32 {
                let tx = hx - tail * 2;
                let ty = hy - (tail * 2) / 3;
                let alpha = (225 - tail * 27).max(32) as u8;
                let col = if tail <= 2 {
                    ctx.pal.fire.yellow
                } else {
                    ctx.pal.celestial_core
                };
                canvas.blend(tx, ty, col, alpha);
            }
        }
    }
}

fn draw_dawn_sun(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let sx = CELESTIAL_X;
    let sy = 21;

    // Warm Bayer-dithered golden morning sun aura (r = 22)
    for dy in -22..=22_i32 {
        for dx in -22..=22_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 484 && d2 > 49 {
                let px = sx + dx;
                let py = sy + dy;
                let t = 1.0 - (d2 as f32).sqrt() / 22.5;
                if px >= 0 && py >= 0 && bayer_dither(px as usize, py as usize, t * 0.85) {
                    canvas.blend(px, py, ctx.pal.celestial_halo, 128);
                }
            }
        }
    }

    // Crisp sun disk (r = 7)
    canvas.fill_ellipse(sx, sy, 7, 7, ctx.pal.celestial_halo, LayerTag::Background);
    canvas.fill_ellipse(sx, sy, 6, 6, ctx.pal.celestial_core, LayerTag::Background);
}

fn draw_morning_clouds(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let cloud_top = Rgba8::rgb(255, 250, 240);
    let cloud_base = ctx.pal.celestial_halo.lerp(cloud_top, 120);

    for idx in 0..7_i32 {
        let base_x = 12 + idx * 38 + rng.gen_range_i32(-8, 8);
        let base_y = 9 + rng.gen_range_i32(0, 19);
        let width = rng.gen_range_i32(16, 28);
        let phase = idx as f32 * 1.15;
        let drift = (ctx.theta24 + phase).sin() * 2.0;
        let cx = base_x + drift.round() as i32;

        // Avoid obscuring the rising sun core
        if (cx + width / 2 - CELESTIAL_X).abs() < 16 && (base_y - 21).abs() < 10 {
            continue;
        }

        // Layered horizontal pixel cloud puffs with warm golden bottom edge
        canvas.fill_rect(cx, base_y + 2, width, 2, cloud_base, LayerTag::Background);
        canvas.fill_rect(
            cx + 2,
            base_y,
            width - 4,
            3,
            cloud_top,
            LayerTag::Background,
        );
        canvas.fill_rect(
            cx + 6,
            base_y - 2,
            (width - 12).max(5),
            2,
            cloud_top,
            LayerTag::Background,
        );
    }
}
