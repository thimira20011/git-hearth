//! 10-layer deterministic pixel-art campfire scene & seamless `36`-frame animation renderer.

use std::f32::consts::TAU;

use crate::canvas::{Canvas, LayerTag};
use crate::model::{
    AuroraLevel, Biome, CampWorld, FRAME_COUNT, FireTier, NATIVE_HEIGHT, NATIVE_WIDTH,
    STATIC_HERO_FRAME, Season, Theme, VeteranTier,
};
use crate::palette::{
    Rgba8, ScenePalette, bayer_dither, class_palette, language_accent, pet_palette, scene_palette,
};
use crate::rng::SeededRng;
use crate::sprites::{
    draw_banner, draw_cooking_tripod, draw_hero, draw_lantern_post, draw_mossy_log, draw_pet,
    draw_pixel_text, draw_runestone, draw_shelter, draw_treasure_chest, draw_weapon_rack,
};

/// Campfire horizontal center in native `160x96` pixel space.
const FIRE_CX: i32 = 80;
/// Campfire log bed baseline Y in native pixel space.
const FIRE_BASE_Y: i32 = 74;
/// Hero sprite top-left X (feet stand at `y = 78`, facing right toward fire).
const HERO_X: i32 = 48;
/// Hero sprite top-left Y.
const HERO_Y: i32 = 58;
/// Companion pet sprite top-left X (facing left toward fire).
const PET_X: i32 = 97;
/// Companion pet sprite top-left Y.
const PET_Y: i32 = 69;
/// Celestial anchor X (moon in Dark theme, rising sun in Light theme).
const CELESTIAL_X: i32 = 126;
/// Relative `(dx, dy)` offsets for the back half of the stone fire ring.
const BACK_STONES: [(i32, i32); 5] = [(-9, -2), (-5, -3), (0, -4), (5, -3), (9, -2)];
/// Relative `(dx, dy)` offsets for the front half of the stone fire ring.
const FRONT_STONES: [(i32, i32); 5] = [(-10, 1), (-6, 3), (0, 4), (6, 3), (10, 1)];
/// Entity layers receiving directional silhouette rim-lighting.
const RIM_TARGETS: [LayerTag; 5] = [
    LayerTag::Hero,
    LayerTag::Pet,
    LayerTag::Tent,
    LayerTag::Prop,
    LayerTag::Tree,
];

/// Shared immutable context passed across the 10 rendering layers for one frame.
struct FrameCtx<'a> {
    world: &'a CampWorld,
    pal: ScenePalette,
    theme: Theme,
    frame: usize,
    theta6: f32,
    theta9: f32,
    theta36: f32,
}

impl<'a> FrameCtx<'a> {
    fn new(world: &'a CampWorld, theme: Theme, frame_index: usize) -> Self {
        let frame = frame_index % FRAME_COUNT;
        let phase = frame as f32 / FRAME_COUNT as f32;
        Self {
            world,
            pal: scene_palette(theme, world.season, world.biome),
            theme,
            frame,
            theta6: TAU * 6.0 * phase,
            theta9: TAU * 4.0 * phase,
            theta36: TAU * phase,
        }
    }
}

/// Renders a single native (`160x96`) frame `frame_index` (`0..FRAME_COUNT`) for `world` and `theme`.
#[must_use]
pub fn render_frame(world: &CampWorld, theme: Theme, frame_index: usize) -> Canvas {
    let ctx = FrameCtx::new(world, theme, frame_index);
    let root_rng = SeededRng::from_seed(world.seed);

    let mut canvas = Canvas::new(NATIVE_WIDTH, NATIVE_HEIGHT);
    canvas.clear(ctx.pal.sky[0]);

    // L0: Bayer-dithered sky dome, stars/moon/aurora/shooting-star or sunrise/clouds
    draw_sky_layer(&mut canvas, &ctx, &root_rng);

    // L1: Far parallax horizon (mountains, snow peaks, ruined viaduct, or coastal ocean + lighthouse)
    draw_horizon_layer(&mut canvas, &ctx, &root_rng);

    // L2: Midground biome treeline framing left & right edges with open sky clearing
    draw_treeline_layer(&mut canvas, &ctx, &root_rng);

    // L3: Ground plane, biome details, central dirt clearing oval, and dawn shadows
    draw_ground_layer(&mut canvas, &ctx, &root_rng);

    // L4: Camp shelter, guild banner, veteran props, chest, weapon rack, mossy log
    let class_pal = class_palette(world.hero_class, theme);
    let secondary_accent = language_accent(world.secondary_language.as_deref(), class_pal.trim);
    draw_midground_props(&mut canvas, &ctx, &class_pal, secondary_accent);

    // L5: Back stones -> crossed logs -> campfire flames -> tripod -> front stones -> hero & pet
    let flame_top_y = draw_focal_hearth(&mut canvas, &ctx, &root_rng, &class_pal, secondary_accent);

    // L6: Quantized radial firelight + directional silhouette rim-light pass
    draw_lighting_pass(&mut canvas, &ctx);

    // L7: Smoke plume, rising embers, fireflies, and seasonal/biome weather particles
    draw_particle_layer(&mut canvas, &ctx, &root_rng, flame_top_y);

    // L8: Foreground silhouetted grass tufts, boulders, mushrooms/snowbanks
    draw_foreground_vignette(&mut canvas, &ctx, &root_rng);

    // L9: Optional retro 3x5 RPG HUD badge & static rounded transparent diorama card border
    if world.show_hud {
        draw_hud_badge(&mut canvas, &ctx);
    }
    if world.framed {
        canvas.apply_rounded_frame(ctx.pal.frame_outer, ctx.pal.frame_highlight);
    }

    canvas
}

/// Renders all [`FRAME_COUNT`] (`36`) native frames in deterministic order.
#[must_use]
pub fn render_animation(world: &CampWorld, theme: Theme) -> Vec<Canvas> {
    let mut frames = Vec::with_capacity(FRAME_COUNT);
    for frame_idx in 0..FRAME_COUNT {
        frames.push(render_frame(world, theme, frame_idx));
    }
    frames
}

/// Renders the photogenic hero still frame ([`STATIC_HERO_FRAME`]) for static PNG output.
#[must_use]
pub fn render_static(world: &CampWorld, theme: Theme) -> Canvas {
    render_frame(world, theme, STATIC_HERO_FRAME)
}

// ============================================================================
// L0: SKY DOME, AURORA, STARS, MOON / SUN, CLOUDS & SHOOTING STAR
// ============================================================================

fn draw_sky_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let width = i32::from(NATIVE_WIDTH);
    let sky = ctx.pal.sky;
    canvas.fill_dithered_vband(0, width, 0, 18, sky[0], sky[1]);
    canvas.fill_dithered_vband(0, width, 18, 36, sky[1], sky[2]);
    canvas.fill_dithered_vband(0, width, 36, 60, sky[2], sky[3]);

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
            if ctx.world.has_shooting_star {
                draw_shooting_star(canvas, ctx);
            }
        }
        Theme::Light => {
            draw_dawn_sun(canvas, ctx);
            draw_morning_clouds(canvas, ctx, &mut sky_rng);
        }
    }
}

fn draw_aurora(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let vivid = ctx.world.aurora == AuroraLevel::Vivid;
    let ribbon_h: i32 = if vivid { 16 } else { 11 };

    for x in 10..150_i32 {
        let xf = x as f32;
        let edge_fade = {
            let norm = (xf - 10.0) / 140.0;
            (norm * std::f32::consts::PI).sin()
        };
        let wave = (xf * 0.065 + ctx.theta36).sin() * 3.5 + (xf * 0.13 - ctx.theta36).cos() * 2.0;
        let base_y = (16.0 + wave).round() as i32;

        for dy in 0..ribbon_h {
            let py = base_y - dy;
            if !(2..34).contains(&py) {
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
            let wave2 = (xf * 0.09 - ctx.theta36 + 1.4).sin() * 2.5;
            let base2 = (11.0 + wave2).round() as i32;
            for dy in 0..7_i32 {
                let py = base2 - dy;
                if !(2..26).contains(&py) {
                    continue;
                }
                let density = edge_fade * (1.0 - dy as f32 / 7.0) * 0.52;
                if bayer_dither(x as usize, py as usize, density) {
                    canvas.blend(x, py, ctx.pal.aurora_b, 95);
                }
            }
        }
    }
}

fn draw_starfield(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let star_count = 36 + rng.gen_range_usize(12);
    let periods = [12_usize, 18_usize, 36_usize];

    for _ in 0..star_count {
        let sx = rng.gen_range_i32(4, 155);
        let sy = rng.gen_range_i32(3, 42);
        let period = periods[rng.gen_range_usize(periods.len())];
        let phase_off = rng.gen_range_usize(period);
        let bright_star = rng.chance(0.28);

        // Keep stars clear of the moon halo disk
        let dx = sx - CELESTIAL_X;
        let dy = sy - 16;
        if dx * dx + dy * dy <= 81 {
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
    // 5-star diamond hearth-constellation in upper-left sky for 1,000+ star accounts
    const STARS: [(i32, i32); 5] = [(26, 8), (33, 12), (26, 17), (19, 12), (26, 12)];
    let pulse = (ctx.frame % 12) < 5;
    for &(sx, sy) in &STARS {
        canvas.set(sx, sy, ctx.pal.fire.yellow, LayerTag::Background);
        if pulse {
            canvas.blend(sx - 1, sy, ctx.pal.fire.gold, 130);
            canvas.blend(sx + 1, sy, ctx.pal.fire.gold, 130);
            canvas.blend(sx, sy - 1, ctx.pal.fire.gold, 130);
            canvas.blend(sx, sy + 1, ctx.pal.fire.gold, 130);
        }
    }
}

fn draw_moon(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let mx = CELESTIAL_X;
    let my = 16;
    let moon_phase = rng.gen_range_u32(3); // 0 = crescent, 1 = gibbous, 2 = full

    // Soft Bayer-dithered outer lunar halo
    for dy in -9..=9_i32 {
        for dx in -9..=9_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 81 && d2 > 22 {
                let px = mx + dx;
                let py = my + dy;
                let t = 1.0 - (d2 as f32).sqrt() / 9.5;
                if px >= 0 && py >= 0 && bayer_dither(px as usize, py as usize, t * 0.7) {
                    canvas.blend(px, py, ctx.pal.celestial_halo, 110);
                }
            }
        }
    }

    // Crisp moon disk (r = 5)
    for dy in -5..=5_i32 {
        for dx in -5..=5_i32 {
            if dx * dx + dy * dy <= 23 {
                // Crescent / gibbous shadow bite shifted upper-right
                let in_bite = match moon_phase {
                    0 => (dx - 2) * (dx - 2) + (dy + 1) * (dy + 1) <= 15,
                    1 => (dx - 4) * (dx - 4) + (dy + 1) * (dy + 1) <= 12,
                    _ => false,
                };
                if in_bite {
                    continue;
                }
                let crater = (dx == -1 && dy == 1) || (dx == 1 && dy == 2);
                let col = if crater {
                    ctx.pal.celestial_core.lerp(ctx.pal.celestial_halo, 70)
                } else {
                    ctx.pal.celestial_core
                };
                canvas.set(mx + dx, my + dy, col, LayerTag::Background);
            }
        }
    }
}

fn draw_shooting_star(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // Active for 8 crisp frames (8..=15), absent elsewhere -> exact seamless 36-frame loop
    if !(8..=15).contains(&ctx.frame) {
        return;
    }
    let step = (ctx.frame - 8) as i32;
    let hx = 34 + step * 7;
    let hy = 7 + step * 2;
    canvas.set(hx, hy, ctx.pal.fire.core, LayerTag::Background);
    for tail in 1..=6_i32 {
        let tx = hx - tail * 2;
        let ty = hy - (tail * 2) / 3;
        let alpha = (210 - tail * 30).max(30) as u8;
        canvas.blend(tx, ty, ctx.pal.celestial_core, alpha);
    }
}

fn draw_dawn_sun(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let sx = CELESTIAL_X;
    let sy = 20;

    // Warm Bayer-dithered golden morning sun aura
    for dy in -18..=18_i32 {
        for dx in -18..=18_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 324 && d2 > 36 {
                let px = sx + dx;
                let py = sy + dy;
                let t = 1.0 - (d2 as f32).sqrt() / 18.5;
                if px >= 0 && py >= 0 && bayer_dither(px as usize, py as usize, t * 0.85) {
                    canvas.blend(px, py, ctx.pal.celestial_halo, 125);
                }
            }
        }
    }

    // Crisp sun disk (r = 6)
    canvas.fill_ellipse(sx, sy, 6, 6, ctx.pal.celestial_halo, LayerTag::Background);
    canvas.fill_ellipse(sx, sy, 5, 5, ctx.pal.celestial_core, LayerTag::Background);
}

fn draw_morning_clouds(canvas: &mut Canvas, ctx: &FrameCtx<'_>, rng: &mut SeededRng) {
    let cloud_top = Rgba8::rgb(255, 250, 240);
    let cloud_base = ctx.pal.celestial_halo.lerp(cloud_top, 120);

    for idx in 0..5_i32 {
        let base_x = 12 + idx * 31 + rng.gen_range_i32(-6, 6);
        let base_y = 10 + rng.gen_range_i32(0, 18);
        let width = rng.gen_range_i32(12, 22);
        let phase = idx as f32 * 1.3;
        let drift = (ctx.theta36 + phase).sin() * 1.6;
        let cx = base_x + drift.round() as i32;

        // Avoid obscuring the rising sun core
        if (cx - CELESTIAL_X).abs() < 12 && (base_y - 20).abs() < 8 {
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
            cx + 5,
            base_y - 1,
            (width - 10).max(4),
            2,
            cloud_top,
            LayerTag::Background,
        );
    }
}

// ============================================================================
// L1: FAR PARALLAX HORIZON (MOUNTAINS / SNOW PEAKS / RUINS / COASTAL OCEAN)
// ============================================================================

fn draw_horizon_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("horizon");
    let phase_a = rng.next_f32() * TAU;
    let phase_b = rng.next_f32() * TAU;
    let width = i32::from(NATIVE_WIDTH);

    match ctx.world.biome {
        Biome::ForestClearing | Biome::AutumnWoods => {
            // Soft rolling twin-ridge mountains
            for x in 0..width {
                let xf = x as f32;
                let far_y =
                    (43.0 + (xf * 0.045 + phase_a).sin() * 6.5 + (xf * 0.11 + phase_b).cos() * 2.5)
                        .round() as i32;
                canvas.draw_line(x, far_y, x, 61, ctx.pal.mountain_far, LayerTag::Background);

                let near_y = (50.0 + (xf * 0.06 + phase_b).sin() * 4.5 + (xf * 0.14).cos() * 1.8)
                    .round() as i32;
                canvas.draw_line(
                    x,
                    near_y,
                    x,
                    61,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
            }
        }
        Biome::PineSnow => {
            // Sharp dramatic jagged alpine peaks with snow-lit ridges
            let peaks = [
                (22 + rng.gen_range_i32(-6, 6), 27),
                (58 + rng.gen_range_i32(-6, 6), 31),
                (96 + rng.gen_range_i32(-6, 6), 29),
                (136 + rng.gen_range_i32(-6, 6), 26),
            ];
            for x in 0..width {
                let mut far_y = 58_i32;
                let mut lit_side = false;
                for &(px, py) in &peaks {
                    let candidate = py + ((x - px).abs() * 7) / 10;
                    if candidate < far_y {
                        far_y = candidate;
                        lit_side = x >= px;
                    }
                }
                for y in far_y..61 {
                    let is_snow_cap = y - far_y < 6 && (lit_side || (y - far_y) < 3);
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
            // Distant craggy hills + silhouetted ruined viaduct arches and broken obelisks
            for x in 0..width {
                let xf = x as f32;
                let ridge_y = (46.0 + (xf * 0.05 + phase_a).sin() * 5.0).round() as i32;
                canvas.draw_line(
                    x,
                    ridge_y,
                    x,
                    61,
                    ctx.pal.mountain_far,
                    LayerTag::Background,
                );
            }
            // Ruined stone viaduct bridge on left-center horizon (x = 24..64)
            let deck_y = 43;
            canvas.fill_rect(
                24,
                deck_y,
                38,
                3,
                ctx.pal.mountain_near,
                LayerTag::Background,
            );
            // Broken notch in viaduct deck
            canvas.fill_rect(41, deck_y, 6, 2, ctx.pal.sky[2], LayerTag::Background);
            for pillar_x in [25, 36, 48, 59] {
                canvas.fill_rect(
                    pillar_x,
                    deck_y + 2,
                    4,
                    16,
                    ctx.pal.mountain_near,
                    LayerTag::Background,
                );
            }
            // Distant monolith spire on right ridge (x = 114)
            canvas.fill_rect(114, 34, 5, 24, ctx.pal.mountain_near, LayerTag::Background);
            canvas.fill_rect(115, 31, 3, 3, ctx.pal.mountain_near, LayerTag::Background);
            canvas.set(116, 37, ctx.pal.rune_glow, LayerTag::Background);
        }
        Biome::CoastalCliff => {
            // Left coastal headland mountains tapering toward open sea on right (x = 96..160)
            for x in 0..108_i32 {
                let xf = x as f32;
                let taper = if x > 76 { (x - 76) / 2 } else { 0 };
                let ridge_y = (42.0 + (xf * 0.055 + phase_a).sin() * 5.0).round() as i32 + taper;
                if ridge_y < 61 {
                    canvas.draw_line(
                        x,
                        ridge_y,
                        x,
                        61,
                        ctx.pal.mountain_far,
                        LayerTag::Background,
                    );
                }
            }
            // Pixel ocean band on right horizon (x = 94..160, y = 47..63)
            canvas.fill_dithered_vband(94, width, 47, 55, ctx.pal.water_dark, ctx.pal.water_light);
            canvas.fill_rect(
                94,
                55,
                width - 94,
                8,
                ctx.pal.water_dark,
                LayerTag::Background,
            );
            // Animated horizontal ocean wave glints (periods 6 & 9)
            for wave_idx in 0..14_i32 {
                let wx = 98 + ((wave_idx * 17 + rng.gen_range_i32(0, 9)) % 56);
                let wy = 49 + (wave_idx % 5) * 2;
                let period = if wave_idx % 2 == 0 { 6 } else { 9 };
                let active = (ctx.frame + wave_idx as usize) % period < 3;
                if active {
                    canvas.fill_rect(wx, wy, 3, 1, ctx.pal.water_glint, LayerTag::Background);
                }
            }
            // Distant rocky sea stack + white/red coastal lighthouse at (142, 37..49)
            canvas.fill_ellipse(143, 49, 6, 3, ctx.pal.mountain_near, LayerTag::Background);
            canvas.fill_rect(
                141,
                39,
                4,
                9,
                Rgba8::rgb(220, 226, 232),
                LayerTag::Background,
            );
            canvas.fill_rect(141, 41, 4, 2, Rgba8::rgb(196, 62, 54), LayerTag::Background);
            canvas.fill_rect(141, 45, 4, 2, Rgba8::rgb(196, 62, 54), LayerTag::Background);
            canvas.fill_rect(142, 37, 2, 2, ctx.pal.fire.yellow, LayerTag::Background);
            // Pulsing lighthouse beacon beam (period 18)
            let beam_phase = ctx.frame % 18;
            if (2..=7).contains(&beam_phase) {
                let beam_len = if beam_phase == 4 || beam_phase == 5 {
                    11
                } else {
                    6
                };
                for step in 1..=beam_len {
                    let alpha = (180 - step * 14).max(35) as u8;
                    canvas.blend(141 - step, 38 - step / 4, ctx.pal.fire.yellow, alpha);
                }
            } else if (11..=15).contains(&beam_phase) {
                for step in 1..=7 {
                    let alpha = (170 - step * 18).max(35) as u8;
                    canvas.blend(144 + step, 38 - step / 4, ctx.pal.fire.yellow, alpha);
                }
            }
        }
    }
}

// ============================================================================
// L2: MIDGROUND BIOME TREELINE & LANDMARKS
// ============================================================================

fn draw_treeline_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("trees");
    let snowy = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;

    // Distant small treeline silhouette tucked behind the central clearing (y = 58..61)
    for slot in 0..9_i32 {
        let tx = 44 + slot * 9 + rng.gen_range_i32(-2, 2);
        if ctx.world.biome == Biome::CoastalCliff && tx > 98 {
            continue;
        }
        let th = rng.gen_range_i32(7, 12);
        draw_pine_tree(canvas, tx, 60, th, ctx, snowy, LayerTag::Background);
    }

    // Elder gnarled landmark tree anchoring far left for 10+ year GitHub veterans
    if ctx.world.veteran_tier == VeteranTier::Elder {
        draw_broadleaf_tree(canvas, 7, 67, 26, ctx, snowy);
    }

    // Left woodland cluster (x = 4..44)
    let left_slots = [6_i32, 16, 26, 36, 43];
    for base_x in left_slots {
        let tx = base_x + rng.gen_range_i32(-2, 2);
        let ty = rng.gen_range_i32(60, 64);
        let height = rng.gen_range_i32(15, 24);
        draw_biome_tree(canvas, tx, ty, height, ctx, snowy, &mut rng);
    }

    // Right woodland cluster (x = 116..156) — kept sparse on CoastalCliff to open sea view
    let right_slots: &[i32] = if ctx.world.biome == Biome::CoastalCliff {
        &[118, 152]
    } else {
        &[118, 128, 138, 148, 155]
    };
    for &base_x in right_slots {
        let tx = base_x + rng.gen_range_i32(-2, 2);
        let ty = rng.gen_range_i32(60, 65);
        let height = rng.gen_range_i32(14, 23);
        draw_biome_tree(canvas, tx, ty, height, ctx, snowy, &mut rng);
    }
}

fn draw_biome_tree(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    height: i32,
    ctx: &FrameCtx<'_>,
    snowy: bool,
    rng: &mut SeededRng,
) {
    match ctx.world.biome {
        Biome::PineSnow => draw_pine_tree(canvas, cx, base_y, height, ctx, true, LayerTag::Tree),
        Biome::AutumnWoods => {
            if rng.chance(0.68) {
                draw_broadleaf_tree(canvas, cx, base_y, height, ctx, snowy);
            } else {
                draw_pine_tree(canvas, cx, base_y, height, ctx, snowy, LayerTag::Tree);
            }
        }
        Biome::ArcaneRuins => {
            if rng.chance(0.32) {
                draw_ruined_column(canvas, cx, base_y, (height * 3) / 4, ctx);
            } else {
                draw_pine_tree(canvas, cx, base_y, height, ctx, snowy, LayerTag::Tree);
            }
        }
        Biome::ForestClearing => {
            if rng.chance(0.45) {
                draw_broadleaf_tree(canvas, cx, base_y, height, ctx, snowy);
            } else {
                draw_pine_tree(canvas, cx, base_y, height, ctx, snowy, LayerTag::Tree);
            }
        }
        Biome::CoastalCliff => {
            draw_pine_tree(canvas, cx, base_y, height, ctx, snowy, LayerTag::Tree);
        }
    }
}

fn draw_pine_tree(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    height: i32,
    ctx: &FrameCtx<'_>,
    snowy: bool,
    tag: LayerTag,
) {
    let pal = &ctx.pal;
    // Trunk
    canvas.fill_rect(cx - 1, base_y - 4, 2, 5, pal.wood_dark, tag);
    canvas.set(cx, base_y - 3, pal.wood_mid, tag);

    let top_y = base_y - height;
    let light_on_right = match ctx.theme {
        Theme::Dark => cx < FIRE_CX,
        Theme::Light => true,
    };

    // Tiered conical pine boughs
    for dy in 0..(height - 3).max(4) {
        let py = top_y + dy;
        let tier_bump = (dy % 4) / 2;
        let half_w = 1 + (dy * 5) / height.max(1) + tier_bump;
        for dx in -half_w..=half_w {
            let on_lit = if light_on_right { dx > 0 } else { dx < 0 };
            let is_snow_edge = snowy && (dy % 4 == 0) && dx.abs() <= half_w;
            let color = if is_snow_edge {
                pal.foliage[3]
            } else if on_lit && dx.abs() >= (half_w - 1).max(1) {
                pal.foliage[2]
            } else if dx == 0 || on_lit {
                pal.foliage[1]
            } else {
                pal.foliage[0]
            };
            canvas.set(cx + dx, py, color, tag);
        }
    }
}

fn draw_broadleaf_tree(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    height: i32,
    ctx: &FrameCtx<'_>,
    snowy: bool,
) {
    let pal = &ctx.pal;
    // Sturdy bark trunk with flared roots
    let trunk_h = (height / 2).max(6);
    canvas.fill_rect(
        cx - 2,
        base_y - trunk_h,
        4,
        trunk_h + 1,
        pal.wood_dark,
        LayerTag::Tree,
    );
    canvas.fill_rect(
        cx - 1,
        base_y - trunk_h,
        2,
        trunk_h,
        pal.wood_mid,
        LayerTag::Tree,
    );
    canvas.set(cx - 3, base_y, pal.wood_dark, LayerTag::Tree);
    canvas.set(cx + 2, base_y, pal.wood_dark, LayerTag::Tree);

    // Clustered multi-lobe pixel canopy
    let canopy_y = base_y - trunk_h - 3;
    let radius = (height / 3).clamp(5, 9);
    let lit_dx = match ctx.theme {
        Theme::Dark => {
            if cx < FIRE_CX {
                2
            } else {
                -2
            }
        }
        Theme::Light => 2,
    };

    canvas.fill_ellipse(
        cx,
        canopy_y + 1,
        radius + 1,
        radius - 1,
        pal.foliage[0],
        LayerTag::Tree,
    );
    canvas.fill_ellipse(
        cx - 3,
        canopy_y - 1,
        radius - 1,
        radius - 2,
        pal.foliage[1],
        LayerTag::Tree,
    );
    canvas.fill_ellipse(
        cx + 3,
        canopy_y - 1,
        radius - 1,
        radius - 2,
        pal.foliage[1],
        LayerTag::Tree,
    );
    canvas.fill_ellipse(
        cx,
        canopy_y - 3,
        radius - 1,
        radius - 2,
        pal.foliage[2],
        LayerTag::Tree,
    );
    if snowy {
        // Natural curved snow-crust cap hugging only the top crown arc (2-3px thick + dithered edge)
        let snow_col = match ctx.theme {
            Theme::Dark => Rgba8::rgb(214, 234, 248),
            Theme::Light => Rgba8::rgb(244, 250, 255),
        };
        let top_cy = canopy_y - 3;
        let cap_half_w = (radius - 1).max(3);
        let cap_height = (radius - 2).max(2);
        for dx in (1 - cap_half_w)..cap_half_w {
            let norm = dx as f32 / cap_half_w as f32;
            let arc_h = ((1.0 - norm * norm).max(0.0).sqrt() * cap_height as f32).round() as i32;
            let crown_y = top_cy - arc_h;
            let px = cx + dx;
            canvas.set(px, crown_y, snow_col, LayerTag::Tree);
            canvas.set(px, crown_y + 1, snow_col, LayerTag::Tree);
            if dx.abs() <= cap_half_w - 2 && (px + crown_y).rem_euclid(2) == 0 {
                canvas.set(px, crown_y + 2, snow_col, LayerTag::Tree);
            }
        }
    } else {
        canvas.fill_ellipse(
            cx + lit_dx,
            canopy_y - 3,
            (radius - 2).max(2),
            (radius - 4).max(2),
            pal.foliage[3],
            LayerTag::Tree,
        );
    }
}

fn draw_ruined_column(canvas: &mut Canvas, cx: i32, base_y: i32, height: i32, ctx: &FrameCtx<'_>) {
    let pal = &ctx.pal;
    let top_y = base_y - height;
    // Broken stone pillar
    canvas.fill_rect(cx - 2, top_y, 5, height + 1, pal.stone_dark, LayerTag::Tree);
    canvas.fill_rect(cx - 1, top_y + 1, 3, height, pal.stone_mid, LayerTag::Tree);
    canvas.fill_rect(
        cx - 1,
        top_y + 1,
        1,
        height - 1,
        pal.stone_lit,
        LayerTag::Tree,
    );
    // Cracked uneven top & hanging moss
    canvas.set(cx + 2, top_y, pal.sky[3], LayerTag::Background);
    canvas.fill_rect(cx - 2, top_y + 3, 2, 3, pal.foliage[1], LayerTag::Tree);
    canvas.fill_rect(cx - 3, base_y - 1, 7, 2, pal.stone_dark, LayerTag::Tree);
}

// ============================================================================
// L3: GROUND PLANE, BIOME TEXTURE, HEARTH CLEARING & DAWN CAST SHADOWS
// ============================================================================

fn draw_ground_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("ground");
    let width = i32::from(NATIVE_WIDTH);
    let height = i32::from(NATIVE_HEIGHT);

    // Base ground fill transitioning via Bayer dithering into darker foreground shadow
    canvas.fill_rect(0, 60, width, 14, ctx.pal.ground_base, LayerTag::Background);
    canvas.fill_dithered_vband(
        0,
        width,
        74,
        height,
        ctx.pal.ground_base,
        ctx.pal.ground_shadow,
    );

    // Horizon edge: gentle rolling snow drifts in winter/PineSnow, soft 1px meadow tips otherwise
    let snowy_ground = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;
    for x in 0..width {
        if snowy_ground {
            let xf = x as f32;
            let drift = ((xf * 0.055).sin() * 1.3 + (xf * 0.13).cos() * 0.6).round() as i32;
            let ridge_y = 60 + drift;
            canvas.draw_line(x, ridge_y, x, 62, ctx.pal.ground_base, LayerTag::Background);
            canvas.set(x, ridge_y, ctx.pal.ground_lit, LayerTag::Background);
            if ridge_y <= 59 {
                canvas.set(x, ridge_y + 1, ctx.pal.ground_lit, LayerTag::Background);
            }
        } else {
            let wave = ((x as f32 * 0.08).sin() * 1.4).round() as i32;
            let tuft = rng.gen_range_i32(0, 1);
            let ridge_y = 60 + wave - tuft;
            canvas.draw_line(x, ridge_y, x, 62, ctx.pal.ground_base, LayerTag::Background);
            if rng.chance(0.45) {
                canvas.set(x, ridge_y, ctx.pal.ground_lit, LayerTag::Background);
            }
        }
    }

    // Biome-specific ground micro-texture (grass blades, autumn leaves, arcane tiles, pebbles)
    for _ in 0..85 {
        let gx = rng.gen_range_i32(2, 157);
        let gy = rng.gen_range_i32(62, 92);
        let color = if ctx.world.biome == Biome::ArcaneRuins && rng.chance(0.32) {
            ctx.pal.stone_dark
        } else if (ctx.world.season == Season::Autumn
            || ctx.world.biome == Biome::AutumnWoods
            || ctx.world.has_memory_leaves)
            && rng.chance(0.28)
        {
            ctx.pal.particle_season
        } else if rng.chance(0.5) {
            ctx.pal.ground_lit
        } else {
            ctx.pal.ground_shadow
        };
        canvas.set(gx, gy, color, LayerTag::Background);
        if rng.chance(0.35) {
            canvas.set(gx + 1, gy, color, LayerTag::Background);
        }
    }

    // Arcane Ruins cracked limestone flagstones around the camp clearing
    if ctx.world.biome == Biome::ArcaneRuins {
        for &(fx, fy) in &[(40, 74), (56, 80), (96, 81), (118, 76), (72, 83)] {
            canvas.fill_rect(fx, fy, 6, 3, ctx.pal.stone_dark, LayerTag::Background);
            canvas.fill_rect(fx + 1, fy, 4, 2, ctx.pal.stone_mid, LayerTag::Background);
        }
    }

    // Central packed-earth campfire clearing ellipse
    canvas.fill_ellipse(
        FIRE_CX,
        FIRE_BASE_Y + 1,
        30,
        10,
        ctx.pal.dirt_dark,
        LayerTag::Background,
    );
    canvas.fill_ellipse(
        FIRE_CX,
        FIRE_BASE_Y + 1,
        24,
        7,
        ctx.pal.dirt_lit,
        LayerTag::Background,
    );
    // Subtle pebble speckles inside clearing
    for _ in 0..24 {
        let dx = rng.gen_range_i32(-22, 22);
        let dy = rng.gen_range_i32(-6, 6);
        let col = if rng.chance(0.5) {
            ctx.pal.dirt_dark
        } else {
            ctx.pal.stone_mid
        };
        canvas.set(
            FIRE_CX + dx,
            FIRE_BASE_Y + 1 + dy,
            col,
            LayerTag::Background,
        );
    }

    // Soft cool cast shadows in Light (Golden Dawn) mode offset down-left from rising sun (126, 20)
    if ctx.theme == Theme::Light {
        let shadow_col = ctx.pal.ground_shadow;
        canvas.fill_ellipse(24, 73, 12, 3, shadow_col, LayerTag::Background);
        canvas.fill_ellipse(
            HERO_X + 6,
            HERO_Y + 20,
            6,
            2,
            shadow_col,
            LayerTag::Background,
        );
        canvas.fill_ellipse(PET_X + 4, PET_Y + 9, 5, 2, shadow_col, LayerTag::Background);
        if ctx.world.has_treasure_chest {
            canvas.fill_ellipse(116, 76, 7, 2, shadow_col, LayerTag::Background);
        }
    }
}

// ============================================================================
// L4: MIDGROUND PROPS (SHELTER, BANNER, VETERAN PROPS, CHEST, WEAPON RACK, LOG)
// ============================================================================

fn draw_midground_props(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) {
    let world = ctx.world;

    // Camp shelter on left clearing flank (cx = 26 -> GuildPavilion spans x = 12..40 cleanly)
    draw_shelter(
        canvas,
        26,
        72,
        world.camp_tier,
        &ctx.pal,
        secondary_accent,
        world.fire_tier == FireTier::Eternal,
    );

    // Animated fluttering Guild Banner beside shelter (pole x = 41, pennant elevated above hero)
    draw_banner(
        canvas,
        41,
        73,
        class_pal.primary_mid,
        secondary_accent,
        world.has_star_relic || world.fire_tier == FireTier::Eternal,
        ctx.frame,
    );

    // Veteran props unlocked by GitHub account age (lantern at x = 6 clears pavilion edge)
    match world.veteran_tier {
        VeteranTier::Newcomer => {}
        VeteranTier::Wayfarer | VeteranTier::Adventurer => {
            draw_lantern_post(canvas, 6, 74, false, &ctx.pal, ctx.frame);
        }
        VeteranTier::Veteran => {
            draw_lantern_post(canvas, 6, 74, false, &ctx.pal, ctx.frame);
            draw_runestone(
                canvas,
                126,
                73,
                false,
                world.glowing_runes,
                &ctx.pal,
                ctx.frame,
            );
        }
        VeteranTier::Elder => {
            draw_lantern_post(canvas, 6, 74, true, &ctx.pal, ctx.frame);
            draw_runestone(
                canvas,
                126,
                73,
                true,
                world.glowing_runes,
                &ctx.pal,
                ctx.frame,
            );
        }
    }

    // Treasure chest (Hearth+) & class weapon rack (Blaze+)
    if world.has_treasure_chest {
        draw_treasure_chest(
            canvas,
            111,
            75,
            world.chest_open,
            world.has_star_relic,
            &ctx.pal,
            ctx.frame,
        );
    }
    if world.has_weapon_rack {
        draw_weapon_rack(canvas, 143, 75, world.hero_class, &ctx.pal);
    }

    // Poetic mossy log for inactivity gaps >= 14 days
    if world.has_mossy_log {
        draw_mossy_log(canvas, 17, 82, &ctx.pal);
    }
}

// ============================================================================
// L5: STONE FIRE RING, CROSSED LOGS, PROCEDURAL FLAMES, TRIPOD, HERO & PET
// ============================================================================

/// Renders the focal campfire pit, flames, tripod, hero, and companion pet.
/// Returns the approximate pixel Y coordinate of the top of the flame for smoke emission.
fn draw_focal_hearth(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    root_rng: &SeededRng,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) -> i32 {
    let world = ctx.world;

    // 1. Back half of stone fire-ring (behind logs & flames)
    for &(dx, dy) in &BACK_STONES {
        draw_fire_stone(canvas, FIRE_CX + dx, FIRE_BASE_Y + dy, ctx, false);
    }

    // 2. Back tripod legs & high hanging kettle (drawn behind bright flame licks for clean core)
    if world.has_cooking_tripod {
        draw_cooking_tripod(canvas, FIRE_CX, FIRE_BASE_Y + 1, &ctx.pal, ctx.frame);
    }

    // 3. Crossed firewood logs + pulsing molten ember bed
    draw_firewood_and_coals(canvas, ctx);

    // 4. Multi-tongue procedural pixel campfire flames (unobstructed blazing fire core)
    let flame_top_y = draw_campfire_flames(canvas, ctx);

    // 4b. Re-anchor kettle silhouette cleanly above the core with subtle foreground flame licks
    if world.has_cooking_tripod {
        let pot_y = FIRE_BASE_Y + 1 - 24 + 4;
        canvas.fill_rect(FIRE_CX - 4, pot_y, 9, 1, ctx.pal.stone_mid, LayerTag::Prop);
        canvas.fill_rect(
            FIRE_CX - 3,
            pot_y + 1,
            7,
            3,
            ctx.pal.stone_dark,
            LayerTag::Prop,
        );
        canvas.fill_rect(
            FIRE_CX - 2,
            pot_y + 4,
            5,
            1,
            ctx.pal.fire.coal_glow,
            LayerTag::Prop,
        );
        canvas.set(FIRE_CX - 2, pot_y + 1, ctx.pal.stone_mid, LayerTag::Prop);
        // Lively foreground orange/gold tongues licking up around the kettle bottom
        let lick_shift = if (ctx.frame % 6) < 3 { -1 } else { 1 };
        canvas.set(
            FIRE_CX + lick_shift,
            pot_y + 4,
            ctx.pal.fire.gold,
            LayerTag::Fire,
        );
        canvas.set(
            FIRE_CX - lick_shift * 2,
            pot_y + 3,
            ctx.pal.fire.orange,
            LayerTag::Fire,
        );
    }

    // 5. Front half of stone fire-ring (overlaps log base for true 3D fire pit depth)
    for &(dx, dy) in &FRONT_STONES {
        draw_fire_stone(
            canvas,
            FIRE_CX + dx,
            FIRE_BASE_Y + dy,
            ctx,
            world.has_memory_leaves,
        );
    }

    // 6. Hero (left of hearth, facing right)
    draw_hero(
        canvas,
        HERO_X,
        HERO_Y,
        world.hero_class,
        class_pal,
        secondary_accent,
        ctx.frame,
        world.hero_resting,
    );

    // 7. Companion pet (right of hearth, facing left)
    let mut pet_rng = root_rng.fork("pet");
    let variant = pet_rng.gen_range_u32(3) as u8;
    let pet_pal = pet_palette(world.pet, variant, ctx.theme);
    draw_pet(canvas, PET_X, PET_Y, world.pet, &pet_pal, ctx.frame);

    flame_top_y
}

fn draw_fire_stone(canvas: &mut Canvas, cx: i32, cy: i32, ctx: &FrameCtx<'_>, mossy: bool) {
    let pal = &ctx.pal;
    canvas.fill_rect(cx - 2, cy - 1, 5, 3, pal.stone_dark, LayerTag::Prop);
    canvas.fill_rect(cx - 1, cy - 1, 3, 2, pal.stone_mid, LayerTag::Prop);
    canvas.set(cx - 1, cy - 1, pal.stone_lit, LayerTag::Prop);
    if mossy {
        canvas.set(cx + 1, cy + 1, pal.foliage[1], LayerTag::Prop);
    }
}

fn draw_firewood_and_coals(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let fire = &ctx.pal.fire;
    let pulse = (ctx.frame % 9) < 5;

    // Ash & glowing coal bed inside pit
    canvas.fill_ellipse(FIRE_CX, FIRE_BASE_Y, 8, 3, fire.char_wood, LayerTag::Fire);
    canvas.fill_ellipse(FIRE_CX, FIRE_BASE_Y, 6, 2, fire.coal_dark, LayerTag::Fire);

    // Crossed charred firewood logs
    canvas.draw_line(
        FIRE_CX - 7,
        FIRE_BASE_Y + 2,
        FIRE_CX + 6,
        FIRE_BASE_Y - 2,
        fire.char_wood,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 7,
        FIRE_BASE_Y + 1,
        FIRE_CX + 6,
        FIRE_BASE_Y - 3,
        ctx.pal.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 6,
        FIRE_BASE_Y - 2,
        FIRE_CX + 7,
        FIRE_BASE_Y + 2,
        fire.char_wood,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 6,
        FIRE_BASE_Y - 3,
        FIRE_CX + 7,
        FIRE_BASE_Y + 1,
        ctx.pal.wood_dark,
        LayerTag::Prop,
    );

    // Pulsing hot ember cracks along logs
    let glow_a = if pulse { fire.orange } else { fire.coal_glow };
    let glow_b = if pulse { fire.yellow } else { fire.orange };
    canvas.fill_rect(
        FIRE_CX - 4,
        FIRE_BASE_Y - 1,
        9,
        2,
        fire.coal_glow,
        LayerTag::Fire,
    );
    canvas.set(FIRE_CX - 3, FIRE_BASE_Y, glow_a, LayerTag::Fire);
    canvas.set(FIRE_CX + 3, FIRE_BASE_Y, glow_a, LayerTag::Fire);
    canvas.set(FIRE_CX, FIRE_BASE_Y - 1, glow_b, LayerTag::Fire);
    canvas.set(FIRE_CX - 1, FIRE_BASE_Y, fire.gold, LayerTag::Fire);
    canvas.set(FIRE_CX + 1, FIRE_BASE_Y, glow_b, LayerTag::Fire);
}

fn draw_campfire_flames(canvas: &mut Canvas, ctx: &FrameCtx<'_>) -> i32 {
    let fire = &ctx.pal.fire;
    let base_height: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 6.0,
        FireTier::Camp => 10.0,
        FireTier::Hearth => 14.0,
        FireTier::Blaze => 18.0,
        FireTier::Eternal => 22.0,
    };
    let mut max_h = base_height + f32::from(ctx.world.flame_height_bonus);
    if ctx.world.banked_hearth {
        max_h = (max_h * 0.75).max(5.0);
    }
    let base_half_w: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 4.2,
        FireTier::Camp => 5.5,
        FireTier::Hearth => 6.6,
        FireTier::Blaze => 7.6,
        FireTier::Eternal => 8.8,
    };

    let height_i = max_h.round() as i32;
    let top_y = FIRE_BASE_Y - height_i - 2;

    // 3 overlapping dancing flame lobes (center main, left lick, right lick)
    for dy in 0..=height_i {
        let py = FIRE_BASE_Y - 1 - dy;
        let t = dy as f32 / max_h.max(1.0); // 0.0 at base -> 1.0 at tip

        // Periodic multi-harmonic sway (divides FRAME_COUNT = 36 seamlessly)
        let sway = ((t * 3.8 - ctx.theta6).sin() * 1.9 + (t * 2.1 + ctx.theta9).cos() * 0.9) * t;
        let half_w = (base_half_w * (1.0 - t * 0.88)
            + (ctx.theta6 + t * 4.5).sin() * 0.65 * (1.0 - t * 0.4))
            .max(0.5);

        let min_x = (FIRE_CX as f32 + sway - half_w).round() as i32;
        let max_x = (FIRE_CX as f32 + sway + half_w).round() as i32;

        for px in min_x..=max_x {
            let norm_x = ((px as f32 - (FIRE_CX as f32 + sway)) / half_w.max(0.5)).abs();
            // Radial heat score: hottest at center base, cooler toward outer edge & tall tips
            let heat = 1.0 - (norm_x * 0.62 + t * 0.72);
            let color = if heat > 0.66 {
                fire.core
            } else if heat > 0.45 {
                fire.yellow
            } else if heat > 0.26 {
                fire.gold
            } else if heat > 0.08 {
                fire.orange
            } else {
                fire.crimson
            };
            canvas.set(px, py, color, LayerTag::Fire);
        }

        // Side dancing tongues for Camp tier and above
        if ctx.world.fire_tier >= FireTier::Camp && t < 0.72 {
            let side_t = t / 0.72;
            let left_cx =
                FIRE_CX as f32 - base_half_w * 0.55 + (ctx.theta9 + side_t * 3.0).sin() * 1.2;
            let right_cx =
                FIRE_CX as f32 + base_half_w * 0.55 + (ctx.theta6 - side_t * 3.0).cos() * 1.2;
            let side_col = if side_t < 0.35 {
                fire.gold
            } else if side_t < 0.7 {
                fire.orange
            } else {
                fire.crimson
            };
            canvas.set(left_cx.round() as i32, py, side_col, LayerTag::Fire);
            canvas.set(right_cx.round() as i32, py, side_col, LayerTag::Fire);
        }
    }

    // Leaping detached flame tip sparks (period 6 & 9)
    let leap_a = (ctx.frame % 6) as i32;
    let leap_b = ((ctx.frame + 3) % 9) as i32;
    if ctx.world.fire_tier >= FireTier::Camp {
        let sx = FIRE_CX + if leap_a < 3 { -1 } else { 1 };
        let sy = FIRE_BASE_Y - height_i - 1 - (leap_a / 2);
        let col = if leap_a < 3 { fire.gold } else { fire.crimson };
        canvas.set(sx, sy, col, LayerTag::Fire);
    }
    if ctx.world.fire_tier >= FireTier::Blaze {
        let sx2 = FIRE_CX + if leap_b < 4 { 2 } else { -2 };
        let sy2 = FIRE_BASE_Y - height_i - 2 - (leap_b / 2);
        canvas.set(sx2, sy2, fire.orange, LayerTag::Fire);
    }

    top_y
}

// ============================================================================
// L6: DYNAMIC QUANTIZED LIGHTING & DIRECTIONAL SILHOUETTE RIM-LIGHTING
// ============================================================================

fn draw_lighting_pass(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let base_radius: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 26.0,
        FireTier::Camp => 34.0,
        FireTier::Hearth => 42.0,
        FireTier::Blaze => 50.0,
        FireTier::Eternal => 58.0,
    };
    let flicker = ctx.theta6.sin() * 2.2 + (ctx.theta9 + 1.1).sin() * 1.3;
    let radius = (base_radius + flicker).max(20.0);

    match ctx.theme {
        Theme::Dark => {
            // Primary warm Bayer-dithered radial hearth glow on ground & lower camp
            canvas.apply_radial_firelight(FIRE_CX, FIRE_BASE_Y - 5, radius, 1.55, 5, 56);

            // Secondary warm lantern glow when veteran lantern post is unlocked
            if ctx.world.veteran_tier >= VeteranTier::Wayfarer {
                canvas.apply_radial_firelight(10, 56, 13.5, 1.15, 2, 46);
            }

            // Directional golden rim-light on all hero/pet/tent/prop/tree edges facing the fire
            let rim_mix = (165.0 + ctx.theta6.sin() * 18.0) as u8;
            canvas.apply_directional_rim_light(
                FIRE_CX,
                FIRE_BASE_Y - 6,
                radius * 1.28,
                ctx.pal.fire.gold,
                rim_mix,
                &RIM_TARGETS,
            );
        }
        Theme::Light => {
            // Subtle warm coal glow tightly localized around the fire pit in morning light
            canvas.apply_radial_firelight(
                FIRE_CX,
                FIRE_BASE_Y - 2,
                (radius * 0.42).max(16.0),
                1.6,
                2,
                62,
            );
            // Crisp warm golden sunrise rim-light from the rising dawn sun (126, 20)
            canvas.apply_directional_rim_light(
                CELESTIAL_X,
                20,
                150.0,
                ctx.pal.celestial_halo,
                105,
                &RIM_TARGETS,
            );
        }
    }
}

// ============================================================================
// L7: ATMOSPHERIC PARTICLES (SMOKE, EMBERS, FIREFLIES, WEATHER — EXACT LOOPS)
// ============================================================================

fn draw_particle_layer(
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
        Theme::Dark => 6,
        Theme::Light => 10,
    };
    let puff_count = base_puffs + if ctx.world.banked_hearth { 3 } else { 0 };
    let wind_dir: f32 = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let rise_span = (flame_top_y - 6).max(18) as f32;

    for idx in 0..puff_count {
        let phase_off = (idx * 18) / puff_count.max(1);
        let swirl_seed = rng.next_f32() * TAU;
        let t = ((ctx.frame + phase_off) % 18) as f32 / 18.0;

        let py = (flame_top_y as f32 - 2.0 - t * rise_span).round() as i32;
        let px =
            (FIRE_CX as f32 + (t * TAU + swirl_seed).sin() * (1.8 + t * 2.4) + wind_dir * t * 9.0)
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
        36_usize
    } else {
        18_usize
    };

    for _ in 0..count {
        let start_dx = rng.gen_range_i32(-5, 5);
        let phase_off = rng.gen_range_usize(period);
        let max_rise = rng.gen_range_i32(22, 46) as f32;
        let drift = (rng.next_f32() - 0.5) * 14.0;
        let spiral_phase = rng.next_f32() * TAU;

        let t = ((ctx.frame + phase_off) % period) as f32 / period as f32;
        // Skip very first/last micro-step so sparks emerge organically inside flame
        if t < 0.04 || t > 0.94 {
            continue;
        }

        let ex =
            (FIRE_CX as f32 + start_dx as f32 + drift * t + (t * TAU + spiral_phase).sin() * 2.5)
                .round() as i32;
        let ey = (FIRE_BASE_Y as f32 - 5.0 - t * max_rise).round() as i32;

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
        // Place fireflies gracefully on left and right meadow wings
        let on_left = idx % 2 == 0;
        let base_x = if on_left {
            rng.gen_range_i32(12, 52)
        } else {
            rng.gen_range_i32(106, 148)
        };
        let base_y = rng.gen_range_i32(48, 76);
        let amp_x = 3.0 + rng.next_f32() * 4.5;
        let amp_y = 2.0 + rng.next_f32() * 3.0;
        let phi_x = rng.next_f32() * TAU;
        let phi_y = rng.next_f32() * TAU;
        let glow_off = rng.gen_range_usize(12);

        // Seamless figure-8 Lissajous orbit (exact 36-frame period)
        let fx = (base_x as f32 + (ctx.theta36 + phi_x).sin() * amp_x).round() as i32;
        let fy = (base_y as f32 + (2.0 * ctx.theta36 + phi_y).sin() * amp_y).round() as i32;

        let pulse = (ctx.frame + glow_off) % 12;
        if pulse < 6 {
            canvas.set(fx, fy, ctx.pal.firefly_core, LayerTag::Fire);
            if (1..=4).contains(&pulse) {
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

    // 1. Snowfall (Winter season or PineSnow biome) — exact seamless 36-frame vertical tile wrap
    if ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow {
        let snow_col = Rgba8::rgb(236, 246, 255);
        let half_h = h / 2;
        for idx in 0..16_usize {
            let start_x = rng.gen_range_i32(0, w - 1);
            let sway_phase = rng.next_f32() * TAU;
            let big = idx % 4 == 0;
            let sway = ((ctx.theta36 + sway_phase).sin() * 2.5).round() as i32;
            let px = (start_x + sway).rem_euclid(w);

            if big {
                // Full-height seamless fall: travels exactly `h` pixels in `FRAME_COUNT` frames
                let start_y = rng.gen_range_i32(0, h - 1);
                let dy = ((ctx.frame * h as usize) / FRAME_COUNT) as i32;
                let py = (start_y + dy).rem_euclid(h);
                canvas.blend(px, py, snow_col, 225);
                canvas.blend(px + 1, py, snow_col, 130);
            } else {
                // Half-speed tiled seamless fall: vertically paired `half_h` apart so mid-screen wrap is continuous
                let start_y = rng.gen_range_i32(0, half_h - 1);
                let dy = ((ctx.frame * half_h as usize) / FRAME_COUNT) as i32;
                let py_top = (start_y + dy).rem_euclid(half_h);
                canvas.blend(px, py_top, snow_col, 170);
                canvas.blend(px, py_top + half_h, snow_col, 170);
            }
        }
    }

    // 2. Drifting autumn / memory leaves — exact 36-frame wrap
    if ctx.world.season == Season::Autumn
        || ctx.world.biome == Biome::AutumnWoods
        || ctx.world.has_memory_leaves
    {
        let leaf_colors = [
            Rgba8::rgb(217, 89, 38),
            Rgba8::rgb(232, 139, 46),
            Rgba8::rgb(240, 185, 67),
        ];
        for idx in 0..12_usize {
            let start_x = rng.gen_range_i32(4, w - 5);
            let start_y = rng.gen_range_i32(0, h - 1);
            let sway_phase = rng.next_f32() * TAU;
            let dy = ((ctx.frame * h as usize) / FRAME_COUNT) as i32;
            let sway = ((ctx.theta36 + sway_phase).sin() * 4.5).round() as i32;
            let px = (start_x + sway).rem_euclid(w);
            let py = (start_y + dy).rem_euclid(h);
            let col = leaf_colors[idx % leaf_colors.len()];
            canvas.set(px, py, col, LayerTag::Prop);
            if idx % 3 == 0 {
                canvas.set(px + 1, py, col, LayerTag::Prop);
            }
        }
    } else if ctx.world.season == Season::Spring && ctx.world.biome != Biome::PineSnow {
        // Gentle drifting spring petals / pollen seeds — exact seamless half-height tile + breeze sway
        let half_h = h / 2;
        for _ in 0..7_usize {
            let start_x = rng.gen_range_i32(0, w - 1);
            let start_y = rng.gen_range_i32(0, half_h - 1);
            let phase = rng.next_f32() * TAU;
            let dy = ((ctx.frame * half_h as usize) / FRAME_COUNT) as i32;
            let sway = ((ctx.theta36 + phase).sin() * 5.5).round() as i32;
            let px = (start_x + sway).rem_euclid(w);
            let py_top = (start_y + dy).rem_euclid(half_h);
            canvas.blend(px, py_top, ctx.pal.particle_season, 185);
            canvas.blend(px, py_top + half_h, ctx.pal.particle_season, 185);
        }
    }

    // 3. Ascending cyan/violet mana motes in ArcaneRuins biome
    if ctx.world.biome == Biome::ArcaneRuins {
        let span = 48_usize;
        for idx in 0..9_usize {
            let base_x = rng.gen_range_i32(12, w - 13);
            let start_off = rng.gen_range_usize(span);
            let step = (ctx.frame * span) / FRAME_COUNT;
            let local_y = (start_off + span - (step % span)) % span;
            let py = 28 + local_y as i32;
            let px = base_x + ((ctx.theta36 + idx as f32).sin() * 2.0).round() as i32;
            let col = if idx % 2 == 0 {
                ctx.pal.rune_glow
            } else {
                ctx.pal.aurora_b
            };
            canvas.blend(px, py, col, 175);
        }
    }
}

// ============================================================================
// L8: FOREGROUND FRAMING VIGNETTE (GRASS SILHOUETTES, ROCKS, MUSHROOMS/SNOW)
// ============================================================================

fn draw_foreground_vignette(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("foreground");
    let dark = ctx.pal.foliage[0];
    let mid = ctx.pal.foliage[1];
    let snowy = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;

    // Corner boulders framing bottom-left and bottom-right diorama edges
    canvas.fill_ellipse(8, 92, 9, 4, ctx.pal.stone_dark, LayerTag::Background);
    canvas.fill_ellipse(7, 91, 6, 2, ctx.pal.stone_mid, LayerTag::Background);
    canvas.fill_ellipse(151, 92, 9, 4, ctx.pal.stone_dark, LayerTag::Background);
    canvas.fill_ellipse(150, 91, 6, 2, ctx.pal.stone_mid, LayerTag::Background);

    // Silhouetted grass blades / snow mounds along bottom-left (0..36) & bottom-right (124..160)
    for x in (2..36).chain(124..158) {
        if !rng.chance(0.55) {
            continue;
        }
        let blade_h = rng.gen_range_i32(3, 8);
        let lean = rng.gen_range_i32(-1, 1);
        let col = if snowy && rng.chance(0.45) {
            ctx.pal.foliage[3]
        } else if rng.chance(0.35) {
            mid
        } else {
            dark
        };
        canvas.draw_line(x, 95, x + lean, 95 - blade_h, col, LayerTag::Background);
    }

    // Tiny storybook red-cap toadstools in ForestClearing foreground corner
    if ctx.world.biome == Biome::ForestClearing {
        let cap = Rgba8::rgb(214, 69, 58);
        let stem = Rgba8::rgb(232, 220, 198);
        for &(mx, my) in &[(19, 89), (23, 90)] {
            canvas.fill_rect(mx, my, 3, 2, cap, LayerTag::Background);
            canvas.set(mx + 1, my, Rgba8::rgb(255, 245, 230), LayerTag::Background);
            canvas.fill_rect(mx + 1, my + 2, 1, 2, stem, LayerTag::Background);
        }
    }
}

// ============================================================================
// L9: OPTIONAL RETRO RPG HUD NAMEPLATE (--hud)
// ============================================================================

fn draw_hud_badge(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let world = ctx.world;
    let label = if world.current_streak > 0 {
        format!(
            "LV.{} {} · {}D",
            world.rpg_level,
            world.hero_class.display_name(),
            world.current_streak
        )
    } else {
        format!("LV.{} {}", world.rpg_level, world.hero_class.display_name())
    };

    // Trim label length conservatively so it stays well inside the rounded card frame
    let char_count = label.chars().count().min(34);
    let trimmed: String = label.chars().take(char_count).collect();
    let badge_w = (char_count as i32 * 4 + 5).min(148);
    let bx = 5;
    let by = 85;

    let bg = Rgba8::rgb(12, 14, 24);
    for py in by..(by + 8) {
        for px in bx..(bx + badge_w) {
            canvas.blend(px, py, bg, 185);
        }
    }
    canvas.draw_line(
        bx,
        by,
        bx + badge_w - 1,
        by,
        ctx.pal.fire.gold,
        LayerTag::Background,
    );

    draw_pixel_text(
        canvas,
        bx + 3,
        by + 2,
        &trimmed,
        Rgba8::rgb(247, 234, 208),
        Some(Rgba8::rgb(16, 12, 20)),
        LayerTag::Background,
    );
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::model::{
        Biome, CampWorld, FRAME_COUNT, GitHubStats, HeroClass, NATIVE_HEIGHT, NATIVE_WIDTH, Season,
        SimpleDate, Theme, WorldOverrides,
    };
    use crate::scene::{render_animation, render_frame, render_static};

    fn sample_world(biome: Biome, season: Season, framed: bool, show_hud: bool) -> CampWorld {
        let mut languages = BTreeMap::new();
        languages.insert("Rust".to_owned(), 500_000);
        languages.insert("Python".to_owned(), 120_000);
        let stats = GitHubStats {
            username: "ferris-dev".to_owned(),
            account_age_years: 8,
            contributions_last_year: 1_450,
            total_contributions: 6_200,
            current_streak: 34,
            longest_streak: 65,
            longest_gap_days: 18,
            days_since_last_contribution: 0,
            total_stars: 1_250,
            languages,
        };
        let date = SimpleDate::new(2026, 10, 15).unwrap_or(SimpleDate {
            year: 2026,
            month: 10,
            day: 15,
        });
        CampWorld::from_stats(
            &stats,
            date,
            WorldOverrides {
                biome: Some(biome),
                season: Some(season),
                hero_class: Some(HeroClass::ForgeKnight),
                framed,
                show_hud,
            },
        )
    }

    #[test]
    fn render_frame_is_bit_exact_deterministic() {
        let world = sample_world(Biome::AutumnWoods, Season::Autumn, true, false);
        let a = render_frame(&world, Theme::Dark, 7);
        let b = render_frame(&world, Theme::Dark, 7);
        assert_eq!(a, b);
        assert_eq!(a.width(), NATIVE_WIDTH);
        assert_eq!(a.height(), NATIVE_HEIGHT);
    }

    #[test]
    fn animation_loops_seamlessly_and_preserves_static_corner_mask() {
        let world = sample_world(Biome::CoastalCliff, Season::Winter, true, true);
        let frames = render_animation(&world, Theme::Dark);
        assert_eq!(frames.len(), FRAME_COUNT);

        // Seamless boundary: frame 0 equals wrapped frame FRAME_COUNT
        let wrapped = render_frame(&world, Theme::Dark, FRAME_COUNT);
        assert_eq!(frames[0], wrapped);

        // Corner transparency mask MUST be identical across all 36 frames (zero GIF loop artifacts)
        let mask0: Vec<bool> = frames[0]
            .pixels()
            .iter()
            .copied()
            .map(crate::palette::Rgba8::is_transparent)
            .collect();
        assert!(
            mask0[0],
            "top-left corner should be transparent when framed"
        );
        let center_idx = usize::from(NATIVE_WIDTH) * 48 + 80;
        assert!(!mask0[center_idx], "interior pixels must be opaque");

        for (idx, frame) in frames.iter().enumerate() {
            let mask: Vec<bool> = frame
                .pixels()
                .iter()
                .copied()
                .map(crate::palette::Rgba8::is_transparent)
                .collect();
            assert_eq!(mask, mask0, "transparency mask drifted on frame {idx}");
        }
    }

    #[test]
    fn all_biomes_seasons_and_themes_render_distinct_non_empty_frames() {
        let biomes = [
            Biome::ForestClearing,
            Biome::PineSnow,
            Biome::AutumnWoods,
            Biome::ArcaneRuins,
            Biome::CoastalCliff,
        ];
        let seasons = [
            Season::Spring,
            Season::Summer,
            Season::Autumn,
            Season::Winter,
        ];

        for biome in biomes {
            for season in seasons {
                let world = sample_world(biome, season, true, false);
                let dark = render_static(&world, Theme::Dark);
                let light = render_static(&world, Theme::Light);
                assert_ne!(dark, light, "dark and light themes must differ");
                assert!(dark.pixels().iter().any(|p| !p.is_transparent()));
                assert!(light.pixels().iter().any(|p| !p.is_transparent()));
            }
        }
    }
}
