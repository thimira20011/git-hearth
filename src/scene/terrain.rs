//! L2, L3, and L8: Midground biome treeline, ground plane & clearing, and foreground vignette.

use crate::canvas::{Canvas, LayerTag};
use crate::model::{Biome, NATIVE_HEIGHT, NATIVE_WIDTH, Season, Theme, VeteranTier};
use crate::palette::Rgba8;
use crate::rng::SeededRng;

use super::{FIRE_BASE_Y, FIRE_CX, FrameCtx, HERO_X, HERO_Y, HORIZON_Y, PET_X, PET_Y};

pub(super) fn draw_treeline_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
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

pub(super) fn draw_ground_layer(canvas: &mut Canvas, ctx: &FrameCtx<'_>, root_rng: &SeededRng) {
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

pub(super) fn draw_foreground_vignette(
    canvas: &mut Canvas,
    ctx: &FrameCtx<'_>,
    root_rng: &SeededRng,
) {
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
