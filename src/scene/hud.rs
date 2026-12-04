//! L9: Optional retro `3x5` RPG HUD nameplate badge.

use crate::canvas::{Canvas, LayerTag};
use crate::model::{NATIVE_HEIGHT, NATIVE_WIDTH, Theme};
use crate::palette::Rgba8;
use crate::sprites::draw_pixel_text;

use super::FrameCtx;

pub(super) fn draw_hud_badge(canvas: &mut Canvas, ctx: &FrameCtx<'_>) {
    let world = ctx.world;
    let label = if let Some(custom) = world.hud_text.as_deref().filter(|s| !s.is_empty()) {
        custom.to_owned()
    } else if world.current_streak > 0 {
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

    match ctx.theme {
        Theme::Dark => {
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
        Theme::Light => {
            // Warm parchment RPG plaque tuned for crisp legibility on GitHub Light (#ffffff)
            let parchment = Rgba8::rgb(248, 239, 218);
            for py in by..(by + 8) {
                for px in bx..(bx + badge_w) {
                    canvas.blend(px, py, parchment, 228);
                }
            }
            canvas.draw_line(
                bx,
                by,
                bx + badge_w - 1,
                by,
                ctx.pal.wood_mid,
                LayerTag::Background,
            );
            canvas.draw_line(
                bx,
                by + 7,
                bx + badge_w - 1,
                by + 7,
                ctx.pal.wood_dark,
                LayerTag::Background,
            );
            draw_pixel_text(
                canvas,
                bx + 3,
                by + 2,
                &trimmed,
                Rgba8::rgb(42, 29, 24),
                Some(Rgba8::rgb(255, 250, 236)),
                LayerTag::Background,
            );
        }
    }
}
