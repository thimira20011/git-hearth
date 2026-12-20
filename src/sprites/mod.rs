//! Compile-time 16-bit pixel sprites (`24x30` heroes, `18x15` pets, shelters, props, and `3x5` font).

mod font;
mod heroes;
mod pets;
mod props;
mod shelters;

use crate::canvas::{Canvas, LayerTag};
use crate::palette::Rgba8;

pub use font::draw_pixel_text;
pub use heroes::draw_hero;
pub use pets::draw_pet;
pub use props::{
    draw_anniversary_cake, draw_banner, draw_cooking_cauldron, draw_cooking_tripod,
    draw_cooking_tripod_frame, draw_festive_tent_lights, draw_halloween_pumpkin, draw_lantern_post,
    draw_mossy_log, draw_quest_board, draw_runestone, draw_scroll_lectern, draw_treasure_chest,
    draw_wayfarer_post, draw_weapon_rack,
};
pub use shelters::draw_shelter;

/// Compile-time invariant ensuring every ASCII sprite row matches its exact expected width.
pub(super) const fn assert_grid_width<const H: usize>(rows: &[&str; H], expected_w: usize) {
    let mut idx = 0;
    while idx < H {
        assert!(rows[idx].len() == expected_w);
        idx += 1;
    }
}

/// Blits a compact ASCII sprite grid onto `canvas` at top-left `(origin_x, origin_y)`.
pub(super) fn blit_grid<F>(
    canvas: &mut Canvas,
    origin_x: i32,
    origin_y: i32,
    rows: &[&str],
    tag: LayerTag,
    mut resolve: F,
) where
    F: FnMut(u8) -> Option<Rgba8>,
{
    for (row_idx, row) in rows.iter().enumerate() {
        let py = origin_y + row_idx as i32;
        for (col_idx, byte) in row.bytes().enumerate() {
            if byte == b'.' || byte == b' ' {
                continue;
            }
            if let Some(color) = resolve(byte) {
                canvas.set(origin_x + col_idx as i32, py, color, tag);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::canvas::{Canvas, LayerTag};
    use crate::model::{Biome, CampTier, FRAME_COUNT, HeroClass, PetKind, Season, Theme};
    use crate::palette::{Rgba8, class_palette, pet_palette, scene_palette};

    use super::heroes::{HERO_H, HERO_W, hero_grid};
    use super::pets::{
        PET_CAT_A, PET_CAT_B, PET_FALCON_A, PET_FALCON_B, PET_FERRIS_A, PET_FERRIS_B, PET_FOX_A,
        PET_FOX_B, PET_GOPHER_A, PET_GOPHER_B, PET_H, PET_OWL_A, PET_OWL_B, PET_W, PET_WOLF_A,
        PET_WOLF_B,
    };
    use super::{
        draw_banner, draw_cooking_tripod, draw_hero, draw_lantern_post, draw_mossy_log, draw_pet,
        draw_pixel_text, draw_runestone, draw_shelter, draw_treasure_chest, draw_weapon_rack,
    };
    #[test]
    fn all_hero_grids_are_exact_24x30() {
        let classes = [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ];
        for class in classes {
            let grid = hero_grid(class);
            assert_eq!(grid.len(), HERO_H);
            for (idx, row) in grid.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    HERO_W,
                    "class {class:?} row {idx} width mismatch"
                );
            }
        }
    }

    #[test]
    fn all_pet_grids_are_exact_18x15() {
        let grids = [
            &PET_FERRIS_A,
            &PET_FERRIS_B,
            &PET_OWL_A,
            &PET_OWL_B,
            &PET_FOX_A,
            &PET_FOX_B,
            &PET_GOPHER_A,
            &PET_GOPHER_B,
            &PET_WOLF_A,
            &PET_WOLF_B,
            &PET_FALCON_A,
            &PET_FALCON_B,
            &PET_CAT_A,
            &PET_CAT_B,
        ];
        for (grid_idx, grid) in grids.iter().enumerate() {
            assert_eq!(grid.len(), PET_H);
            for (row_idx, row) in grid.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    PET_W,
                    "pet grid {grid_idx} row {row_idx} width mismatch"
                );
            }
        }
    }

    #[test]
    fn heroes_and_pets_draw_tagged_opaque_pixels() {
        let classes = [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ];
        let accent = Rgba8::rgb(240, 180, 50);

        for class in classes {
            let mut canvas = Canvas::new(48, 48);
            let pal = class_palette(class, Theme::Dark);
            draw_hero(&mut canvas, 10, 10, class, &pal, accent, 0, false);
            let hero_px = canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Hero)
                .count();
            assert!(
                hero_px >= 180,
                "class {class:?} drew too few pixels: {hero_px}"
            );

            let mut rest_canvas = Canvas::new(48, 48);
            draw_hero(&mut rest_canvas, 10, 10, class, &pal, accent, 19, true);
            assert!(rest_canvas.tags().contains(&LayerTag::Hero));

            let pet = class.default_pet();
            let mut pet_canvas = Canvas::new(36, 36);
            let pet_pal = pet_palette(pet, 0, Theme::Dark);
            draw_pet(&mut pet_canvas, 8, 8, pet, &pet_pal, 0);
            let pet_px = pet_canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Pet)
                .count();
            assert!(pet_px >= 80, "pet {pet:?} drew too few pixels: {pet_px}");
        }
    }

    #[test]
    fn hero_and_pet_animations_loop_seamlessly_at_frame_count() {
        let pal = class_palette(HeroClass::ArcaneMage, Theme::Dark);
        let accent = Rgba8::rgb(120, 200, 255);
        let mut h0 = Canvas::new(40, 44);
        let mut h_wrap = Canvas::new(40, 44);
        draw_hero(&mut h0, 8, 6, HeroClass::ArcaneMage, &pal, accent, 0, false);
        draw_hero(
            &mut h_wrap,
            8,
            6,
            HeroClass::ArcaneMage,
            &pal,
            accent,
            FRAME_COUNT,
            false,
        );
        assert_eq!(h0, h_wrap);

        let pet_pal = pet_palette(PetKind::Fox, 0, Theme::Dark);
        let mut p0 = Canvas::new(32, 32);
        let mut p_wrap = Canvas::new(32, 32);
        draw_pet(&mut p0, 6, 6, PetKind::Fox, &pet_pal, 0);
        draw_pet(&mut p_wrap, 6, 6, PetKind::Fox, &pet_pal, FRAME_COUNT);
        assert_eq!(p0, p_wrap);
    }

    #[test]
    fn props_shelters_and_pixel_font_render_without_panics() {
        let pal = scene_palette(Theme::Dark, Season::Autumn, Biome::AutumnWoods);
        let accent = Rgba8::rgb(230, 120, 40);
        for tier in [
            CampTier::Bedroll,
            CampTier::PupTent,
            CampTier::AdventurerTent,
            CampTier::GuildPavilion,
        ] {
            let mut canvas = Canvas::new(280, 104);
            draw_shelter(&mut canvas, 50, 82, tier, &pal, accent, true);
            assert!(canvas.tags().contains(&LayerTag::Tent));
        }

        let mut canvas = Canvas::new(280, 104);
        draw_banner(&mut canvas, 80, 82, accent, pal.fire.gold, true, 3);
        draw_treasure_chest(&mut canvas, 192, 84, true, true, &pal, 1);
        draw_weapon_rack(&mut canvas, 244, 83, HeroClass::ForgeKnight, &pal);
        draw_lantern_post(&mut canvas, 14, 82, true, &pal, 4);
        draw_runestone(&mut canvas, 220, 83, true, true, &pal, 6);
        draw_mossy_log(&mut canvas, 30, 94, &pal);
        draw_cooking_tripod(&mut canvas, 140, 83, &pal, 2);
        draw_pixel_text(
            &mut canvas,
            8,
            94,
            "LV.12 FORGE KNIGHT · 42D",
            Rgba8::rgb(247, 234, 208),
            Some(Rgba8::rgb(18, 14, 24)),
            LayerTag::Prop,
        );
        assert!(canvas.tags().contains(&LayerTag::Prop));
    }
}
