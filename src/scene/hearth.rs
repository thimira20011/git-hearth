//! L4, L5, and L6: Midground camp props, focal hearth/flames/hero/pet, and dynamic lighting pass.

use crate::canvas::{Canvas, LayerTag};
use crate::model::{FireTier, SpecialEvent, Theme, VeteranTier};
use crate::palette::{Rgba8, pet_palette};
use crate::rng::SeededRng;
use crate::sprites::{
    draw_anniversary_cake, draw_banner, draw_cooking_cauldron, draw_cooking_tripod_frame,
    draw_festive_tent_lights, draw_halloween_pumpkin, draw_hero, draw_lantern_post, draw_mossy_log,
    draw_pet, draw_quest_board, draw_runestone, draw_scroll_lectern, draw_shelter,
    draw_treasure_chest, draw_wayfarer_post, draw_weapon_rack,
};

use super::{
    CELESTIAL_X, FIRE_BASE_Y, FIRE_CX, FrameCtx, HERO_X, HERO_Y, PET_X, PET_Y, RIM_TARGETS,
};

/// Relative `(dx, dy)` offsets for the back 6 cobblestones of the elliptical fire ring (`rx = 16, ry = 5`).
const BACK_STONES: [(i32, i32); 6] = [(-15, -1), (-11, -3), (-4, -5), (4, -5), (11, -3), (15, -1)];
/// Relative `(dx, dy)` offsets for the front 6 cobblestones of the elliptical fire ring (`rx = 16, ry = 5`).
const FRONT_STONES: [(i32, i32); 6] = [(-16, 2), (-10, 4), (-3, 5), (3, 5), (10, 4), (16, 2)];

pub(super) fn draw_static_midground_props(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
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

    if world.veteran_tier == VeteranTier::Wayfarer {
        draw_wayfarer_post(canvas, 14, 82, &ctx.pal);
    }

    if world.has_weapon_rack {
        draw_weapon_rack(canvas, 244, 83, world.hero_class, &ctx.pal);
    }

    // Poetic weathered mossy log with red-cap mushrooms in foreground left (x = 30..57, base_y = 94)
    if world.has_mossy_log {
        draw_mossy_log(canvas, 30, 94, &ctx.pal);
    }

    // PR quest noticeboard & code-review scroll lectern in open right-foreground clearing
    if world.has_quest_board {
        draw_quest_board(canvas, 204, 95, &ctx.pal);
    }
    if world.has_scroll_lectern {
        draw_scroll_lectern(canvas, 228, 95, &ctx.pal);
    }
}

pub(super) fn draw_dynamic_midground_props(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) {
    let world = ctx.world;

    if world.special_event == SpecialEvent::WinterFestive {
        draw_festive_tent_lights(canvas, 50, 82, world.camp_tier, &ctx.pal, ctx.frame);
    }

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

    // Animated veteran props unlocked by GitHub account age (Lantern x = 14, Runestone x = 220)
    match world.veteran_tier {
        VeteranTier::Newcomer | VeteranTier::Wayfarer => {}
        VeteranTier::Adventurer => {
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

    // Treasure chest (Hearth+, x = 192..211)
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
}

pub(super) fn draw_midground_props(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    class_pal: &crate::palette::ClassPalette,
    secondary_accent: Rgba8,
) {
    draw_static_midground_props(canvas, ctx, secondary_accent);
    draw_dynamic_midground_props(canvas, ctx, class_pal, secondary_accent);
}

// ============================================================================
// L5: STONE FIRE RING, CROSSED LOGS, PROCEDURAL FLAMES, TRIPOD, HERO & PET
// ============================================================================

/// Renders the focal campfire pit, flames, tripod, `24x30` hero, and `18x15` companion pet.
/// Returns the approximate pixel Y coordinate of the top of the flame for smoke emission.
pub(super) fn draw_focal_hearth(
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

    // 2. Tall iron cooking tripod frame (legs & chain drawn behind bright flame core)
    if world.has_cooking_tripod {
        draw_cooking_tripod_frame(canvas, FIRE_CX, FIRE_BASE_Y, &ctx.pal);
    }

    // 3. Crossed charred oak firewood logs + pulsing molten ember bed
    draw_firewood_and_coals(canvas, ctx);

    // 4. Rich multi-tongue procedural pixel campfire flames (unobstructed blazing fire core)
    let flame_top_y = draw_campfire_flames(canvas, ctx);

    // 4b. Foreground cauldron silhouette, flame licks, and rising steam wisps cleanly over flames
    if world.has_cooking_tripod {
        draw_cooking_cauldron(canvas, FIRE_CX, FIRE_BASE_Y, &ctx.pal, ctx.frame);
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

    // 8. Optional seasonal / anniversary camp prop tucked near the clearing edge
    match world.special_event {
        SpecialEvent::Anniversary => {
            draw_anniversary_cake(canvas, 181, 90, &ctx.pal, ctx.frame);
        }
        SpecialEvent::Halloween => {
            draw_halloween_pumpkin(canvas, 181, 90, &ctx.pal, ctx.frame);
        }
        SpecialEvent::None | SpecialEvent::WinterFestive | SpecialEvent::NewYear => {}
    }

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

pub(super) fn draw_lighting_pass(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    // Quantized 3-state 16-bit campfire flicker (period 12 divides 24 cleanly).
    // Holding each state for 2-3 frames produces a natural warm pulse while dramatically reducing
    // per-frame Bayer dither churn and GIF delta size.
    const FLICKER_STEPS: [u8; 12] = [0, 0, 1, 1, 2, 2, 2, 1, 1, 0, 0, 1];
    let base_radius: f32 = match ctx.world.fire_tier {
        FireTier::Ember => 38.0,
        FireTier::Camp => 47.0,
        FireTier::Hearth => 56.0,
        FireTier::Blaze => 65.0,
        FireTier::Eternal => 74.0,
    };
    let state = FLICKER_STEPS[ctx.frame % 12];
    let (radius_delta, rim_mix): (f32, u8) = match state {
        0 => (-2.0, 156),
        1 => (0.0, 174),
        _ => (2.5, 192),
    };
    let radius = (base_radius + radius_delta).max(32.0);

    match ctx.theme {
        Theme::Dark => {
            // Generous Bayer-dithered radial hearth glow centered at (140, 77)
            canvas.apply_radial_firelight(FIRE_CX, 77, radius, 1.45, 5, 62);

            // Secondary warm lantern post glow at (18, 60) with r = 16 (unlocked at Adventurer)
            if ctx.world.veteran_tier >= VeteranTier::Adventurer {
                canvas.apply_radial_firelight(18, 60, 16.0, 1.15, 2, 54);
            }

            // Directional golden rim-light on hero, pet, shelter, props & flanking trees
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
