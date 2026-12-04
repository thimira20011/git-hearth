//! Widescreen camp shelter sprites (`Bedroll`, `PupTent`, `AdventurerTent`, `GuildPavilion`).

use crate::canvas::{Canvas, LayerTag};
use crate::model::CampTier;
use crate::palette::{Rgba8, ScenePalette};

/// Draws the camp shelter (`Bedroll`, `PupTent`, `AdventurerTent`, or `GuildPavilion`)
/// anchored with bottom baseline at `base_y` and horizontal center at `cx`.
pub fn draw_shelter(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    tier: CampTier,
    palette: &ScenePalette,
    accent: Rgba8,
    gold_crest: bool,
) {
    let outline = palette.fire.char_wood;
    let interior_dark = palette.ground_shadow.lerp(palette.fire.char_wood, 155);
    let interior_warm = interior_dark.lerp(palette.fire.orange, 88);

    match tier {
        CampTier::Bedroll => {
            // Spacious rolled woolen bedroll + leaning travel pack (28x10)
            let left = cx - 14;
            let top = base_y - 8;
            // Travel pack leaning behind left pillow end
            canvas.fill_rect(left, top - 2, 7, 9, outline, LayerTag::Tent);
            canvas.fill_rect(left + 1, top - 1, 5, 7, palette.wood_mid, LayerTag::Tent);
            canvas.fill_rect(left + 1, top - 1, 5, 2, palette.wood_light, LayerTag::Tent);
            canvas.fill_rect(left + 3, top + 1, 1, 2, palette.fire.gold, LayerTag::Tent);
            // Groundsheet mat
            canvas.fill_rect(
                left + 5,
                base_y - 2,
                23,
                2,
                palette.canvas_dark,
                LayerTag::Tent,
            );
            // Thick quilted woolen blanket
            canvas.fill_rect(left + 6, top + 1, 21, 6, outline, LayerTag::Tent);
            canvas.fill_rect(left + 7, top + 2, 19, 4, accent, LayerTag::Tent);
            canvas.fill_rect(
                left + 7,
                top + 2,
                19,
                1,
                accent.lerp(palette.canvas_light, 90),
                LayerTag::Tent,
            );
            canvas.fill_rect(
                left + 7,
                top + 5,
                19,
                1,
                accent.lerp(outline, 95),
                LayerTag::Tent,
            );
            // Rolled canvas pillow bolster
            canvas.fill_rect(left + 6, top, 6, 7, outline, LayerTag::Tent);
            canvas.fill_rect(left + 7, top + 1, 4, 5, palette.canvas_mid, LayerTag::Tent);
            canvas.fill_rect(
                left + 8,
                top + 1,
                2,
                3,
                palette.canvas_light,
                LayerTag::Tent,
            );
            // Leather bedroll straps
            canvas.fill_rect(left + 14, top + 2, 1, 4, palette.wood_dark, LayerTag::Tent);
            canvas.fill_rect(left + 21, top + 2, 1, 4, palette.wood_dark, LayerTag::Tent);
            canvas.draw_line(left, base_y, left + 27, base_y, outline, LayerTag::Tent);
        }
        CampTier::PupTent => {
            // Spacious pitched A-frame canvas tent (38x22)
            let height = 21;
            let half_w = 18;
            // Wooden ridge pole tip
            canvas.fill_rect(
                cx,
                base_y - height - 3,
                2,
                4,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.set(cx, base_y - height - 3, palette.wood_light, LayerTag::Tent);
            for dy in 0..=height {
                let row_y = base_y - height + dy;
                let span = (dy * half_w) / height;
                for dx in -span..=0 {
                    let shade = if dx == -span {
                        outline
                    } else if dx < -(span * 2) / 3 {
                        palette.canvas_dark
                    } else if dx == -span / 2 {
                        palette.canvas_dark.lerp(palette.canvas_mid, 110)
                    } else {
                        palette.canvas_mid
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
                for dx in 1..=span {
                    let shade = if dx == span {
                        outline
                    } else if dx > span - 4 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid.lerp(palette.canvas_light, 85)
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
            }
            // Decorative accent trim near base hem
            canvas.draw_line(
                cx - 15,
                base_y - 3,
                cx + 15,
                base_y - 3,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx - 16,
                base_y - 2,
                cx + 16,
                base_y - 2,
                accent,
                LayerTag::Tent,
            );
            // Open triangular tent doorway with warm hearth-lit interior
            let door_h = 12;
            for dy in 0..door_h {
                let row_y = base_y - door_h + 1 + dy;
                let dw = 1 + (dy * 5) / door_h;
                for dx in -dw..=dw {
                    let col = if dx > 0 && dy > 4 {
                        interior_warm
                    } else {
                        interior_dark
                    };
                    canvas.set(cx + 3 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Door flap accent edges
            canvas.draw_line(
                cx + 3,
                base_y - door_h,
                cx + 9,
                base_y,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + 2,
                base_y - door_h,
                cx - 3,
                base_y,
                outline,
                LayerTag::Tent,
            );
            // Guy ropes & stakes
            canvas.draw_line(
                cx - half_w,
                base_y - 3,
                cx - half_w - 3,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + half_w,
                base_y - 3,
                cx + half_w + 3,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx - half_w - 3,
                base_y - 1,
                1,
                2,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + half_w + 3,
                base_y - 1,
                1,
                2,
                palette.wood_mid,
                LayerTag::Tent,
            );
        }
        CampTier::AdventurerTent => {
            // Reinforced 3/4 ridge-beam RPG tent (44x25, spans cx-22..=cx+22)
            let height = 24;
            let top_y = base_y - height;
            for dy in 0..=height {
                let row_y = top_y + dy;
                let left_x = cx - 11 - (dy * 10) / height;
                let right_x = cx + 8 + (dy * 13) / height;
                let ridge_x = cx + 6;
                for px in left_x..=right_x {
                    let color = if px == left_x || px == right_x || dy == 0 {
                        outline
                    } else if px < ridge_x - 5 {
                        palette.canvas_dark
                    } else if px < ridge_x {
                        palette.canvas_mid
                    } else if px > right_x - 4 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid.lerp(palette.canvas_light, 115)
                    };
                    canvas.set(px, row_y, color, LayerTag::Tent);
                }
            }
            // Sturdy timber ridge pole & front gable post
            canvas.fill_rect(cx - 11, top_y + 1, 20, 2, palette.wood_mid, LayerTag::Tent);
            canvas.draw_line(
                cx - 11,
                top_y + 1,
                cx + 8,
                top_y + 1,
                palette.wood_light,
                LayerTag::Tent,
            );
            canvas.fill_rect(cx + 7, top_y - 2, 2, 3, palette.wood_mid, LayerTag::Tent);
            // Decorative language-accent trim band
            canvas.draw_line(
                cx - 19,
                base_y - 4,
                cx + 19,
                base_y - 4,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx - 19,
                base_y - 3,
                cx + 19,
                base_y - 3,
                accent,
                LayerTag::Tent,
            );
            // Welcoming open doorway with warm interior accent
            let door_h = 14;
            for dy in 0..door_h {
                let row_y = base_y - door_h + 1 + dy;
                let dw = 2 + (dy * 5) / door_h;
                for dx in -dw..=dw {
                    let col = if dy > 7 && dx > -1 {
                        interior_warm
                    } else {
                        interior_dark
                    };
                    canvas.set(cx + 7 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Rolled back doorway flaps + wooden front ridge beam
            canvas.draw_line(
                cx + 7,
                base_y - door_h,
                cx + 14,
                base_y,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(cx + 6, base_y - door_h, cx, base_y, outline, LayerTag::Tent);
            // Guy lines & wooden stakes
            canvas.draw_line(
                cx - 20,
                base_y - 3,
                cx - 22,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + 20,
                base_y - 3,
                cx + 22,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx - 22,
                base_y - 1,
                1,
                2,
                palette.wood_light,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + 22,
                base_y - 1,
                1,
                2,
                palette.wood_light,
                LayerTag::Tent,
            );
        }
        CampTier::GuildPavilion => {
            // Grand peaked royal guild pavilion (44x30, spans cx-22..=cx+22)
            let roof_h = 14;
            let wall_h = 15;
            let wall_top = base_y - wall_h;
            let apex_y = wall_top - roof_h;

            // Finial spear pole & glowing gold/silver finial orb
            canvas.fill_rect(cx, apex_y - 5, 2, 5, palette.wood_mid, LayerTag::Tent);
            let finial_col = if gold_crest {
                palette.fire.yellow
            } else {
                palette.stone_lit
            };
            canvas.fill_rect(cx - 1, apex_y - 5, 4, 2, finial_col, LayerTag::Tent);
            canvas.set(cx, apex_y - 6, palette.fire.core, LayerTag::Tent);
            canvas.set(cx + 1, apex_y - 6, palette.fire.core, LayerTag::Tent);

            // Sweeping striped peaked pavilion canopy (half-width 21)
            for dy in 0..=roof_h {
                let row_y = apex_y + dy;
                let span = 2 + (dy * 19) / roof_h;
                for dx in -span..=span {
                    let stripe = ((dx + span) / 4) % 2 == 1;
                    let color = if dx == -span || dx == span {
                        outline
                    } else if stripe {
                        if dx < -4 {
                            accent.lerp(outline, 90)
                        } else {
                            accent
                        }
                    } else if dx < -5 {
                        palette.canvas_dark
                    } else if dx < 5 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Pavilion vertical draped walls (half-width 19)
            for dy in 0..=wall_h {
                let row_y = wall_top + dy;
                for dx in -19..=19 {
                    let color = if dx == -19 || dx == 19 {
                        outline
                    } else if dx < -6 {
                        palette.canvas_dark
                    } else if dx < 5 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Scalloped valance trim with gold tassels
            for dx in -20..=20 {
                let drop = i32::from((dx + 20) % 4 < 2);
                canvas.set(cx + dx, wall_top, outline, LayerTag::Tent);
                canvas.set(cx + dx, wall_top + 1, accent, LayerTag::Tent);
                canvas.set(cx + dx, wall_top + 2 + drop, accent, LayerTag::Tent);
                if gold_crest && (dx + 20) % 4 == 1 {
                    canvas.set(cx + dx, wall_top + 2, palette.fire.gold, LayerTag::Tent);
                }
            }

            // Grand draped entrance facing right toward campfire with warm interior glow
            canvas.fill_rect(cx + 2, base_y - 12, 11, 13, interior_dark, LayerTag::Tent);
            canvas.fill_rect(cx + 5, base_y - 9, 7, 10, interior_warm, LayerTag::Tent);
            canvas.fill_rect(cx + 2, base_y - 12, 1, 13, accent, LayerTag::Tent);
            canvas.fill_rect(cx + 12, base_y - 12, 1, 13, accent, LayerTag::Tent);
            // Wooden corner poles & base line
            canvas.fill_rect(
                cx - 19,
                wall_top + 2,
                1,
                wall_h - 1,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + 19,
                wall_top + 2,
                1,
                wall_h - 1,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.draw_line(cx - 21, base_y, cx + 21, base_y, outline, LayerTag::Tent);

            // Golden heraldic crest medallion on canopy peak
            if gold_crest {
                canvas.fill_rect(cx - 2, apex_y + 6, 5, 4, palette.fire.gold, LayerTag::Tent);
                canvas.fill_rect(
                    cx - 1,
                    apex_y + 7,
                    3,
                    2,
                    palette.fire.yellow,
                    LayerTag::Tent,
                );
                canvas.set(cx, apex_y + 7, palette.fire.core, LayerTag::Tent);
            }
        }
    }
}
