//! 10-layer deterministic pixel-art campfire scene & seamless `24`-frame panoramic renderer (`280x104`).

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

/// Campfire horizontal center in native `280x104` pixel space.
const FIRE_CX: i32 = 140;
/// Campfire log bed baseline Y in native pixel space.
const FIRE_BASE_Y: i32 = 83;
/// Hero sprite (`24x30`) top-left X (spans `96..=119`, feet at `y = 85`, facing right).
const HERO_X: i32 = 96;
/// Hero sprite top-left Y.
const HERO_Y: i32 = 56;
/// Companion pet sprite (`18x15`) top-left X (spans `164..=181`, feet at `y = 86`, facing left).
const PET_X: i32 = 164;
/// Companion pet sprite top-left Y.
const PET_Y: i32 = 72;
/// Celestial anchor X (moon in Dark theme, rising dawn sun in Light theme).
const CELESTIAL_X: i32 = 228;
/// Ground horizon Y baseline dividing dramatic sky (`0..64`) from spacious clearing (`64..104`).
const HORIZON_Y: i32 = 64;
/// Relative `(dx, dy)` offsets for the back 6 cobblestones of the elliptical fire ring (`rx = 16, ry = 5`).
const BACK_STONES: [(i32, i32); 6] = [(-15, -1), (-11, -3), (-4, -5), (4, -5), (11, -3), (15, -1)];
/// Relative `(dx, dy)` offsets for the front 6 cobblestones of the elliptical fire ring (`rx = 16, ry = 5`).
const FRONT_STONES: [(i32, i32); 6] = [(-16, 2), (-10, 4), (-3, 5), (3, 5), (10, 4), (16, 2)];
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
    theta8: f32,
    theta24: f32,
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
            theta6: TAU * 4.0 * phase,
            theta8: TAU * 3.0 * phase,
            theta24: TAU * phase,
        }
    }
}

/// Renders a single native (`280x104`) frame `frame_index` (`0..FRAME_COUNT`) for `world` and `theme`.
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

    // L2: Midground biome treeline framing left & right edges with wide open central camp sky
    draw_treeline_layer(&mut canvas, &ctx, &root_rng);

    // L3: Ground plane, biome details, spacious central dirt clearing oval, and dawn shadows
    draw_ground_layer(&mut canvas, &ctx, &root_rng);

    // L4: Camp shelter, guild banner, veteran props, chest, weapon rack, mossy log
    let class_pal = class_palette(world.hero_class, theme);
    let secondary_accent = language_accent(world.secondary_language.as_deref(), class_pal.trim);
    draw_midground_props(&mut canvas, &ctx, &class_pal, secondary_accent);

    // L5: Back stones -> tripod -> crossed logs -> flames -> cauldron -> front stones -> hero & pet
    let flame_top_y = draw_focal_hearth(&mut canvas, &ctx, &root_rng, &class_pal, secondary_accent);

    // L6: Quantized radial firelight + directional silhouette rim-light pass
    draw_lighting_pass(&mut canvas, &ctx);

    // L7: Smoke plume, rising embers, fireflies, and seasonal/biome weather particles
    draw_particle_layer(&mut canvas, &ctx, &root_rng, flame_top_y);

    // L8: Foreground silhouetted grass tufts, boulders, and storybook mushrooms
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

/// Renders all [`FRAME_COUNT`] (`24`) native frames in deterministic order.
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
    canvas.fill_dithered_vband(0, width, 18, 38, sky[1], sky[2]);
    canvas.fill_dithered_vband(0, width, 38, HORIZON_Y + 1, sky[2], sky[3]);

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
    let ribbon_h: i32 = if vivid { 18 } else { 12 };

    for x in 16..264_i32 {
        let xf = x as f32;
        let edge_fade = {
            let norm = (xf - 16.0) / 248.0;
            (norm * std::f32::consts::PI).sin()
        };
        let wave = (xf * 0.042 + ctx.theta24).sin() * 3.8 + (xf * 0.088 - ctx.theta24).cos() * 2.2;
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
            let wave2 = (xf * 0.062 - ctx.theta24 + 1.4).sin() * 2.8;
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

// ============================================================================
// L2: MIDGROUND BIOME TREELINE & LANDMARKS (OPEN CENTRAL CAMP SKY 76..204)
// ============================================================================

fn draw_treeline_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("trees");
    let snowy = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;

    // Subtle distant low pine treeline tucked behind the central clearing (x = 74..202)
    for slot in 0..13_i32 {
        let tx = 75 + slot * 10 + rng.gen_range_i32(-2, 2);
        if ctx.world.biome == Biome::CoastalCliff && tx > 180 {
            continue;
        }
        let th = rng.gen_range_i32(7, 12);
        draw_pine_tree(canvas, tx, HORIZON_Y, th, ctx, snowy, LayerTag::Background);
    }

    // Elder gnarled landmark tree anchoring far left for 10+ year GitHub veterans
    if ctx.world.veteran_tier == VeteranTier::Elder {
        draw_broadleaf_tree(canvas, 10, 70, 30, ctx, snowy);
    }

    // Left woodland framing cluster (x = 0..70, keeping central camp sky wide open!)
    let left_slots = [8_i32, 20, 32, 44, 56, 66];
    for base_x in left_slots {
        let tx = base_x + rng.gen_range_i32(-2, 2);
        let ty = rng.gen_range_i32(63, 68);
        let height = rng.gen_range_i32(18, 28);
        draw_biome_tree(canvas, tx, ty, height, ctx, snowy, &mut rng);
    }

    // Right woodland framing cluster (x = 204..279) — kept sparse on CoastalCliff for ocean view
    let right_slots: &[i32] = if ctx.world.biome == Biome::CoastalCliff {
        &[206, 272]
    } else {
        &[208, 220, 234, 248, 262, 273]
    };
    for &base_x in right_slots {
        let tx = base_x + rng.gen_range_i32(-2, 2);
        let ty = rng.gen_range_i32(63, 68);
        let height = rng.gen_range_i32(17, 28);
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
            if rng.chance(0.46) {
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
    canvas.fill_rect(cx - 1, base_y - 5, 3, 6, pal.wood_dark, tag);
    canvas.set(cx, base_y - 4, pal.wood_mid, tag);
    canvas.set(cx, base_y - 2, pal.wood_mid, tag);

    let top_y = base_y - height;
    let light_on_right = match ctx.theme {
        Theme::Dark => cx < FIRE_CX,
        Theme::Light => true,
    };

    // Tiered conical pine boughs
    for dy in 0..(height - 4).max(4) {
        let py = top_y + dy;
        let tier_bump = (dy % 4) / 2;
        let half_w = 1 + (dy * 6) / height.max(1) + tier_bump;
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
    let trunk_h = (height / 2).max(7);
    canvas.fill_rect(
        cx - 2,
        base_y - trunk_h,
        5,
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
    canvas.set(cx + 3, base_y, pal.wood_dark, LayerTag::Tree);

    // Clustered multi-lobe pixel canopy
    let canopy_y = base_y - trunk_h - 3;
    let radius = (height / 3).clamp(6, 10);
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
    canvas.fill_rect(cx - 3, top_y, 6, height + 1, pal.stone_dark, LayerTag::Tree);
    canvas.fill_rect(cx - 2, top_y + 1, 4, height, pal.stone_mid, LayerTag::Tree);
    canvas.fill_rect(
        cx - 2,
        top_y + 1,
        1,
        height - 1,
        pal.stone_lit,
        LayerTag::Tree,
    );
    // Cracked uneven top & hanging moss
    canvas.set(cx + 2, top_y, pal.sky[3], LayerTag::Background);
    canvas.fill_rect(cx - 3, top_y + 3, 2, 4, pal.foliage[1], LayerTag::Tree);
    canvas.fill_rect(cx - 4, base_y - 1, 8, 2, pal.stone_dark, LayerTag::Tree);
}

// ============================================================================
// L3: GROUND PLANE, BIOME TEXTURE, HEARTH CLEARING & DAWN CAST SHADOWS
// ============================================================================

fn draw_ground_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("ground");
    let width = i32::from(NATIVE_WIDTH);
    let height = i32::from(NATIVE_HEIGHT);

    // Base ground fill transitioning via Bayer dithering into darker foreground shadow
    canvas.fill_rect(
        0,
        HORIZON_Y,
        width,
        15,
        ctx.pal.ground_base,
        LayerTag::Background,
    );
    canvas.fill_dithered_vband(
        0,
        width,
        HORIZON_Y + 15,
        height,
        ctx.pal.ground_base,
        ctx.pal.ground_shadow,
    );

    // Horizon edge (y = 63..66): smooth rolling snow drifts in Winter/PineSnow, soft meadow tips otherwise
    let snowy_ground = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;
    for x in 0..width {
        if snowy_ground {
            let xf = x as f32;
            let drift = ((xf * 0.045).sin() * 1.4 + (xf * 0.11).cos() * 0.7).round() as i32;
            let ridge_y = HORIZON_Y + drift;
            canvas.draw_line(
                x,
                ridge_y,
                x,
                HORIZON_Y + 2,
                ctx.pal.ground_base,
                LayerTag::Background,
            );
            canvas.set(x, ridge_y, ctx.pal.ground_lit, LayerTag::Background);
            if ridge_y < HORIZON_Y {
                canvas.set(x, ridge_y + 1, ctx.pal.ground_lit, LayerTag::Background);
            }
        } else {
            let wave = ((x as f32 * 0.06).sin() * 1.3).round() as i32;
            let tuft = rng.gen_range_i32(0, 1);
            let ridge_y = HORIZON_Y + wave - tuft;
            canvas.draw_line(
                x,
                ridge_y,
                x,
                HORIZON_Y + 2,
                ctx.pal.ground_base,
                LayerTag::Background,
            );
            if rng.chance(0.45) {
                canvas.set(x, ridge_y, ctx.pal.ground_lit, LayerTag::Background);
            }
        }
    }

    // Biome-specific ground micro-texture (grass blades, autumn leaves, arcane tiles, pebbles)
    for _ in 0..145 {
        let gx = rng.gen_range_i32(2, width - 3);
        let gy = rng.gen_range_i32(HORIZON_Y + 2, height - 4);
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

    // Arcane Ruins cracked limestone flagstones around the wide camp clearing
    if ctx.world.biome == Biome::ArcaneRuins {
        for &(fx, fy) in &[
            (68, 84),
            (92, 91),
            (132, 95),
            (176, 91),
            (206, 87),
            (236, 90),
        ] {
            canvas.fill_rect(fx, fy, 7, 3, ctx.pal.stone_dark, LayerTag::Background);
            canvas.fill_rect(fx + 1, fy, 5, 2, ctx.pal.stone_mid, LayerTag::Background);
        }
    }

    // Spacious central packed-earth campfire clearing ellipse centered at (140, 84), rx=46, ry=12
    canvas.fill_ellipse(
        FIRE_CX,
        FIRE_BASE_Y + 1,
        46,
        12,
        ctx.pal.dirt_dark,
        LayerTag::Background,
    );
    canvas.fill_ellipse(
        FIRE_CX,
        FIRE_BASE_Y + 1,
        36,
        8,
        ctx.pal.dirt_lit,
        LayerTag::Background,
    );
    // Subtle pebble speckles inside clearing
    for _ in 0..42 {
        let dx = rng.gen_range_i32(-36, 36);
        let dy = rng.gen_range_i32(-8, 8);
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

    // Soft cool cast shadows in Light (Golden Dawn) mode offset down-left from rising sun (228, 21)
    if ctx.theme == Theme::Light {
        let shadow_col = ctx.pal.ground_shadow;
        canvas.fill_ellipse(46, 83, 18, 3, shadow_col, LayerTag::Background);
        canvas.fill_ellipse(
            HERO_X + 10,
            HERO_Y + 30,
            9,
            2,
            shadow_col,
            LayerTag::Background,
        );
        canvas.fill_ellipse(
            PET_X + 7,
            PET_Y + 14,
            7,
            2,
            shadow_col,
            LayerTag::Background,
        );
        if ctx.world.has_treasure_chest {
            canvas.fill_ellipse(199, 85, 9, 2, shadow_col, LayerTag::Background);
        }
        if ctx.world.veteran_tier >= VeteranTier::Veteran {
            canvas.fill_ellipse(224, 84, 6, 2, shadow_col, LayerTag::Background);
        }
    }
}

// ============================================================================
// L4: MIDGROUND PROPS (GENEROUS PANORAMIC SPACING, ZERO OVERLAP)
// ============================================================================

fn draw_midground_props(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) {
    let world = ctx.world;

    // Camp shelter on left clearing flank (cx = 50, base_y = 82 -> spans x = 28..72 cleanly)
    draw_shelter(
        canvas,
        50,
        82,
        world.camp_tier,
        &ctx.pal,
        secondary_accent,
        world.fire_tier == FireTier::Eternal,
    );

    // Tall animated Guild Banner between shelter and hero (pole x = 80, pennant x = 82..92)
    draw_banner(
        canvas,
        80,
        82,
        class_pal.primary_mid,
        secondary_accent,
        world.has_star_relic || world.fire_tier == FireTier::Eternal,
        ctx.frame,
    );

    // Veteran props unlocked by GitHub account age (Lantern x = 14, Runestone x = 220)
    match world.veteran_tier {
        VeteranTier::Newcomer => {}
        VeteranTier::Wayfarer | VeteranTier::Adventurer => {
            draw_lantern_post(canvas, 14, 82, false, &ctx.pal, ctx.frame);
        }
        VeteranTier::Veteran => {
            draw_lantern_post(canvas, 14, 82, false, &ctx.pal, ctx.frame);
            draw_runestone(
                canvas,
                220,
                83,
                false,
                world.glowing_runes,
                &ctx.pal,
                ctx.frame,
            );
        }
        VeteranTier::Elder => {
            draw_lantern_post(canvas, 14, 82, true, &ctx.pal, ctx.frame);
            draw_runestone(
                canvas,
                220,
                83,
                true,
                world.glowing_runes,
                &ctx.pal,
                ctx.frame,
            );
        }
    }

    // Treasure chest (Hearth+, x = 192..211) & class weapon rack (Blaze+, x = 244..263)
    if world.has_treasure_chest {
        draw_treasure_chest(
            canvas,
            192,
            84,
            world.chest_open,
            world.has_star_relic,
            &ctx.pal,
            ctx.frame,
        );
    }
    if world.has_weapon_rack {
        draw_weapon_rack(canvas, 244, 83, world.hero_class, &ctx.pal);
    }

    // Poetic weathered mossy log with red-cap mushrooms in foreground left (x = 30..57, base_y = 94)
    if world.has_mossy_log {
        draw_mossy_log(canvas, 30, 94, &ctx.pal);
    }
}

// ============================================================================
// L5: STONE FIRE RING, CROSSED LOGS, PROCEDURAL FLAMES, TRIPOD, HERO & PET
// ============================================================================

/// Renders the focal campfire pit, flames, tripod, `24x30` hero, and `18x15` companion pet.
/// Returns the approximate pixel Y coordinate of the top of the flame for smoke emission.
fn draw_focal_hearth(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    root_rng: &SeededRng,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) -> i32 {
    let world = ctx.world;

    // 1. Back half of elliptical stone fire-ring (6 chunky stones behind logs & flames)
    for &(dx, dy) in &BACK_STONES {
        draw_fire_stone(canvas, FIRE_CX + dx, FIRE_BASE_Y + dy, ctx, false);
    }

    // 2. Tall iron cooking tripod & lifted cauldron (drawn behind bright flame core)
    if world.has_cooking_tripod {
        draw_cooking_tripod(canvas, FIRE_CX, FIRE_BASE_Y, &ctx.pal, ctx.frame);
    }

    // 3. Crossed charred oak firewood logs + pulsing molten ember bed
    draw_firewood_and_coals(canvas, ctx);

    // 4. Rich multi-tongue procedural pixel campfire flames (unobstructed blazing fire core)
    let flame_top_y = draw_campfire_flames(canvas, ctx);

    // 4b. Re-anchor lifted cauldron silhouette cleanly above the bright core (y = 60..66)
    //     with lively foreground flame licks kissing the cauldron underside
    if world.has_cooking_tripod {
        let pot_y = FIRE_BASE_Y - 29 + 6;
        canvas.fill_rect(FIRE_CX - 5, pot_y, 11, 1, ctx.pal.stone_lit, LayerTag::Prop);
        canvas.fill_rect(
            FIRE_CX - 4,
            pot_y + 1,
            9,
            4,
            ctx.pal.stone_dark,
            LayerTag::Prop,
        );
        canvas.fill_rect(
            FIRE_CX - 3,
            pot_y + 5,
            7,
            1,
            ctx.pal.fire.coal_glow,
            LayerTag::Prop,
        );
        canvas.fill_rect(
            FIRE_CX - 2,
            pot_y + 6,
            5,
            1,
            ctx.pal.fire.orange,
            LayerTag::Prop,
        );
        canvas.fill_rect(
            FIRE_CX - 3,
            pot_y + 1,
            1,
            3,
            ctx.pal.stone_mid,
            LayerTag::Prop,
        );

        let lick_shift = if (ctx.frame % 6) < 3 { -1 } else { 1 };
        canvas.set(
            FIRE_CX + lick_shift,
            pot_y + 6,
            ctx.pal.fire.gold,
            LayerTag::Fire,
        );
        canvas.set(
            FIRE_CX - lick_shift * 2,
            pot_y + 5,
            ctx.pal.fire.orange,
            LayerTag::Fire,
        );
    }

    // 5. Front half of elliptical stone fire-ring (6 chunky stones overlapping log base)
    for &(dx, dy) in &FRONT_STONES {
        draw_fire_stone(
            canvas,
            FIRE_CX + dx,
            FIRE_BASE_Y + dy,
            ctx,
            world.has_memory_leaves,
        );
    }

    // 6. Hero (24x30, left of hearth at x = 96..119, facing right toward fire)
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

    // 7. Companion pet (18x15, right of hearth at x = 164..181, facing left toward fire)
    let mut pet_rng = root_rng.fork("pet");
    let variant = pet_rng.gen_range_u32(3) as u8;
    let pet_pal = pet_palette(world.pet, variant, ctx.theme);
    draw_pet(canvas, PET_X, PET_Y, world.pet, &pet_pal, ctx.frame);

    flame_top_y
}

fn draw_fire_stone(canvas: &mut Canvas, cx: i32, cy: i32, ctx: &FrameCtx<'_>, mossy: bool) {
    let pal = &ctx.pal;
    // Chunky 6x4 shaded cobblestone with fire-lit bevel
    canvas.fill_rect(cx - 3, cy - 1, 6, 3, pal.stone_dark, LayerTag::Prop);
    canvas.fill_rect(cx - 2, cy - 2, 4, 1, pal.stone_dark, LayerTag::Prop);
    canvas.fill_rect(cx - 2, cy - 1, 4, 2, pal.stone_mid, LayerTag::Prop);
    canvas.fill_rect(cx - 1, cy - 1, 2, 1, pal.stone_lit, LayerTag::Prop);
    if mossy {
        canvas.set(cx + 1, cy + 1, pal.foliage[1], LayerTag::Prop);
    }
}

fn draw_firewood_and_coals(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let fire = &ctx.pal.fire;
    let pulse = (ctx.frame % 8) < 4;

    // Ash & glowing coal bed spanning inside the stone ring
    canvas.fill_ellipse(FIRE_CX, FIRE_BASE_Y, 12, 4, fire.char_wood, LayerTag::Fire);
    canvas.fill_ellipse(FIRE_CX, FIRE_BASE_Y, 9, 3, fire.coal_dark, LayerTag::Fire);

    // Crossed charred oak firewood logs (x = 129..151, y = 78..83)
    canvas.draw_line(
        FIRE_CX - 11,
        FIRE_BASE_Y + 2,
        FIRE_CX + 10,
        FIRE_BASE_Y - 3,
        fire.char_wood,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 11,
        FIRE_BASE_Y + 1,
        FIRE_CX + 10,
        FIRE_BASE_Y - 4,
        ctx.pal.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 10,
        FIRE_BASE_Y,
        FIRE_CX + 9,
        FIRE_BASE_Y - 5,
        ctx.pal.wood_mid,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 10,
        FIRE_BASE_Y - 3,
        FIRE_CX + 11,
        FIRE_BASE_Y + 2,
        fire.char_wood,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 10,
        FIRE_BASE_Y - 4,
        FIRE_CX + 11,
        FIRE_BASE_Y + 1,
        ctx.pal.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        FIRE_CX - 9,
        FIRE_BASE_Y - 5,
        FIRE_CX + 10,
        FIRE_BASE_Y,
        ctx.pal.wood_mid,
        LayerTag::Prop,
    );

    // Pulsing molten ember cracks along logs
    let glow_a = if pulse { fire.orange } else { fire.coal_glow };
    let glow_b = if pulse { fire.yellow } else { fire.orange };
    canvas.fill_rect(
        FIRE_CX - 6,
        FIRE_BASE_Y - 2,
        13,
        3,
        fire.coal_glow,
        LayerTag::Fire,
    );
    canvas.set(FIRE_CX - 5, FIRE_BASE_Y - 1, glow_a, LayerTag::Fire);
    canvas.set(FIRE_CX + 5, FIRE_BASE_Y - 1, glow_a, LayerTag::Fire);
    canvas.set(FIRE_CX - 3, FIRE_BASE_Y, glow_b, LayerTag::Fire);
    canvas.set(FIRE_CX + 3, FIRE_BASE_Y, glow_b, LayerTag::Fire);
    canvas.fill_rect(
        FIRE_CX - 1,
        FIRE_BASE_Y - 2,
        3,
        2,
        fire.gold,
        LayerTag::Fire,
    );
    canvas.set(FIRE_CX, FIRE_BASE_Y - 2, glow_b, LayerTag::Fire);
}

fn draw_campfire_flames(canvas: &mut Canvas, ctx: &FrameCtx<'_>) -> i32 {
    let fire = &ctx.pal.fire;
    let base_height: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 8.0,
        FireTier::Camp => 13.0,
        FireTier::Hearth => 17.5,
        FireTier::Blaze => 22.0,
        FireTier::Eternal => 26.0,
    };
    let mut max_h = (base_height + f32::from(ctx.world.flame_height_bonus)).min(28.0);
    if ctx.world.banked_hearth {
        max_h = (max_h * 0.72).max(7.0);
    }
    let base_half_w: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 5.0,
        FireTier::Camp => 6.6,
        FireTier::Hearth => 8.0,
        FireTier::Blaze => 9.2,
        FireTier::Eternal => 10.4,
    };

    let flame_base_y = FIRE_BASE_Y - 2; // y = 81
    let height_i = max_h.round() as i32;
    let top_y = flame_base_y - height_i - 2;

    // Multi-tongue dancing pixel flames (exact 24-frame harmonic periods 6 & 8)
    for dy in 0..=height_i {
        let py = flame_base_y - dy;
        let t = dy as f32 / max_h.max(1.0); // 0.0 at base -> 1.0 at tip

        let sway = ((t * 3.8 - ctx.theta6).sin() * 2.2 + (t * 2.2 + ctx.theta8).cos() * 1.1) * t;
        let half_w = (base_half_w * (1.0 - t * 0.88)
            + (ctx.theta6 + t * 4.5).sin() * 0.75 * (1.0 - t * 0.4))
            .max(0.5);

        let min_x = (FIRE_CX as f32 + sway - half_w).round() as i32;
        let max_x = (FIRE_CX as f32 + sway + half_w).round() as i32;

        for px in min_x..=max_x {
            let norm_x = ((px as f32 - (FIRE_CX as f32 + sway)) / half_w.max(0.5)).abs();
            // Radial heat score: vivid white-hot core -> yellow -> gold -> orange -> crimson tips
            let heat = 1.0 - (norm_x * 0.62 + t * 0.72);
            let color = if heat > 0.65 {
                fire.core
            } else if heat > 0.44 {
                fire.yellow
            } else if heat > 0.25 {
                fire.gold
            } else if heat > 0.08 {
                fire.orange
            } else {
                fire.crimson
            };
            canvas.set(px, py, color, LayerTag::Fire);
        }

        // Lively flanking side flame tongues for Camp tier and above
        if ctx.world.fire_tier >= FireTier::Camp && t < 0.74 {
            let side_t = t / 0.74;
            let left_cx =
                FIRE_CX as f32 - base_half_w * 0.58 + (ctx.theta8 + side_t * 3.2).sin() * 1.4;
            let right_cx =
                FIRE_CX as f32 + base_half_w * 0.58 + (ctx.theta6 - side_t * 3.2).cos() * 1.4;
            let side_col = if side_t < 0.34 {
                fire.gold
            } else if side_t < 0.68 {
                fire.orange
            } else {
                fire.crimson
            };
            let lx = left_cx.round() as i32;
            let rx = right_cx.round() as i32;
            canvas.set(lx, py, side_col, LayerTag::Fire);
            canvas.set(rx, py, side_col, LayerTag::Fire);
            if side_t < 0.45 {
                canvas.set(lx + 1, py, fire.gold, LayerTag::Fire);
                canvas.set(rx - 1, py, fire.gold, LayerTag::Fire);
            }
        }
    }

    // Leaping detached flame tip sparks (periods 6 & 8, exact divisors of 24)
    let leap_a = (ctx.frame % 6) as i32;
    let leap_b = ((ctx.frame + 3) % 8) as i32;
    if ctx.world.fire_tier >= FireTier::Camp {
        let sx = FIRE_CX + if leap_a < 3 { -2 } else { 2 };
        let sy = flame_base_y - height_i - 1 - (leap_a / 2);
        let col = if leap_a < 3 { fire.gold } else { fire.crimson };
        canvas.set(sx, sy, col, LayerTag::Fire);
    }
    if ctx.world.fire_tier >= FireTier::Blaze {
        let sx2 = FIRE_CX + if leap_b < 4 { 3 } else { -3 };
        let sy2 = flame_base_y - height_i - 2 - (leap_b / 2);
        canvas.set(sx2, sy2, fire.orange, LayerTag::Fire);
    }

    top_y
}

// ============================================================================
// L6: DYNAMIC QUANTIZED LIGHTING & DIRECTIONAL SILHOUETTE RIM-LIGHTING
// ============================================================================

fn draw_lighting_pass(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let base_radius: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 38.0,
        FireTier::Camp => 47.0,
        FireTier::Hearth => 56.0,
        FireTier::Blaze => 65.0,
        FireTier::Eternal => 74.0,
    };
    let flicker = ctx.theta6.sin() * 2.6 + (ctx.theta8 + 1.1).sin() * 1.5;
    let radius = (base_radius + flicker).max(32.0);

    match ctx.theme {
        Theme::Dark => {
            // Generous Bayer-dithered radial hearth glow centered at (140, 77)
            canvas.apply_radial_firelight(FIRE_CX, 77, radius, 1.45, 5, 62);

            // Secondary warm lantern post glow at (18, 60) with r = 16
            if ctx.world.veteran_tier >= VeteranTier::Wayfarer {
                canvas.apply_radial_firelight(18, 60, 16.0, 1.15, 2, 54);
            }

            // Directional golden rim-light on hero, pet, shelter, props & flanking trees
            let rim_mix = (172.0 + ctx.theta6.sin() * 18.0) as u8;
            canvas.apply_directional_rim_light(
                FIRE_CX,
                77,
                radius * 1.45,
                ctx.pal.fire.gold,
                rim_mix,
                &RIM_TARGETS,
            );
        }
        Theme::Light => {
            // Subtle warm coal glow tightly localized around the fire pit in morning light
            canvas.apply_radial_firelight(FIRE_CX, 80, (radius * 0.42).max(20.0), 1.55, 2, 66);
            // Crisp warm golden sunrise rim-light from rising dawn sun (228, 21)
            canvas.apply_directional_rim_light(
                CELESTIAL_X,
                21,
                250.0,
                ctx.pal.celestial_halo,
                105,
                &RIM_TARGETS,
            );
        }
    }
}

// ============================================================================
// L7: ATMOSPHERIC PARTICLES (SMOKE, EMBERS, FIREFLIES, WEATHER — EXACT 24 LOOP)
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

// ============================================================================
// L8: FOREGROUND FRAMING VIGNETTE (GRASS SILHOUETTES, ROCKS, MUSHROOMS/SNOW)
// ============================================================================

fn draw_foreground_vignette(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
    let mut rng = root_rng.fork("foreground");
    let width = i32::from(NATIVE_WIDTH);
    let height = i32::from(NATIVE_HEIGHT);
    let dark = ctx.pal.foliage[0];
    let mid = ctx.pal.foliage[1];
    let snowy = ctx.world.season == Season::Winter || ctx.world.biome == Biome::PineSnow;

    // Corner boulders framing bottom-left and bottom-right diorama edges
    canvas.fill_ellipse(
        11,
        height - 4,
        12,
        5,
        ctx.pal.stone_dark,
        LayerTag::Background,
    );
    canvas.fill_ellipse(
        10,
        height - 5,
        8,
        3,
        ctx.pal.stone_mid,
        LayerTag::Background,
    );
    canvas.fill_ellipse(
        width - 12,
        height - 4,
        12,
        5,
        ctx.pal.stone_dark,
        LayerTag::Background,
    );
    canvas.fill_ellipse(
        width - 13,
        height - 5,
        8,
        3,
        ctx.pal.stone_mid,
        LayerTag::Background,
    );

    // Silhouetted grass blades / snow mounds along bottom-left (2..56) & bottom-right (224..278)
    for x in (2..56).chain(224..(width - 2)) {
        if !rng.chance(0.55) {
            continue;
        }
        let blade_h = rng.gen_range_i32(3, 9);
        let lean = rng.gen_range_i32(-1, 1);
        let col = if snowy && rng.chance(0.45) {
            ctx.pal.foliage[3]
        } else if rng.chance(0.35) {
            mid
        } else {
            dark
        };
        canvas.draw_line(
            x,
            height - 1,
            x + lean,
            height - 1 - blade_h,
            col,
            LayerTag::Background,
        );
    }

    // Tiny storybook red-cap toadstools in ForestClearing foreground corners
    if ctx.world.biome == Biome::ForestClearing {
        let cap = Rgba8::rgb(214, 69, 58);
        let stem = Rgba8::rgb(232, 220, 198);
        for &(mx, my) in &[(18, height - 8), (23, height - 7), (254, height - 8)] {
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

    // Trim label length conservatively so it stays comfortably inside the panoramic frame
    let char_count = label.chars().count().min(62);
    let trimmed: String = label.chars().take(char_count).collect();
    let badge_w = (char_count as i32 * 4 + 6).min(i32::from(NATIVE_WIDTH) - 12);
    let bx = 6;
    let by = i32::from(NATIVE_HEIGHT) - 11;

    let bg = Rgba8::rgb(12, 14, 24);
    for py in by..(by + 8) {
        for px in bx..(bx + badge_w) {
            canvas.blend(px, py, bg, 188);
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
        let a = render_frame(&world, Theme::Dark, 5);
        let b = render_frame(&world, Theme::Dark, 5);
        assert_eq!(a, b);
        assert_eq!(a.width(), NATIVE_WIDTH);
        assert_eq!(a.height(), NATIVE_HEIGHT);
    }

    #[test]
    fn animation_loops_seamlessly_and_preserves_static_corner_mask() {
        let world = sample_world(Biome::CoastalCliff, Season::Winter, true, true);
        let frames = render_animation(&world, Theme::Dark);
        assert_eq!(frames.len(), FRAME_COUNT);

        // Seamless boundary: frame 0 equals wrapped frame FRAME_COUNT (24)
        let wrapped = render_frame(&world, Theme::Dark, FRAME_COUNT);
        assert_eq!(frames[0], wrapped);

        // Corner transparency mask MUST be identical across all frames (zero GIF loop artifacts)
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
        let center_idx = usize::from(NATIVE_WIDTH) * (usize::from(NATIVE_HEIGHT) / 2)
            + usize::from(NATIVE_WIDTH) / 2;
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
