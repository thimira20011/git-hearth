//! 10-layer deterministic pixel-art campfire scene & seamless `24`-frame panoramic renderer (`280x104`).

mod hearth;
mod horizon;
mod hud;
mod particles;
mod sky;
mod terrain;

use std::f32::consts::TAU;

use crate::canvas::{Canvas, LayerTag};
use crate::model::{
    Biome, CampWorld, FRAME_COUNT, NATIVE_HEIGHT, NATIVE_WIDTH, STATIC_HERO_FRAME, Theme,
};
use crate::palette::{ScenePalette, class_palette, language_accent, scene_palette_with_preset};
use crate::rng::SeededRng;

/// Campfire horizontal center in native `280x104` pixel space.
pub(super) const FIRE_CX: i32 = 140;
/// Campfire log bed baseline Y in native pixel space.
pub(super) const FIRE_BASE_Y: i32 = 83;
/// Hero sprite (`24x30`) top-left X (spans `96..=119`, feet at `y = 85`, facing right).
pub(super) const HERO_X: i32 = 96;
/// Hero sprite top-left Y.
pub(super) const HERO_Y: i32 = 56;
/// Companion pet sprite (`18x15`) top-left X (spans `164..=181`, feet at `y = 86`, facing left).
pub(super) const PET_X: i32 = 164;
/// Companion pet sprite top-left Y.
pub(super) const PET_Y: i32 = 72;
/// Celestial anchor X (moon in Dark theme, rising dawn sun in Light theme).
pub(super) const CELESTIAL_X: i32 = 228;
/// Ground horizon Y baseline dividing dramatic sky (`0..64`) from spacious clearing (`64..104`).
pub(super) const HORIZON_Y: i32 = 64;
/// Entity layers receiving directional silhouette rim-lighting.
pub(super) const RIM_TARGETS: [LayerTag; 5] = [
    LayerTag::Hero,
    LayerTag::Pet,
    LayerTag::Tent,
    LayerTag::Prop,
    LayerTag::Tree,
];

/// Shared immutable context passed across the 10 rendering layers for one frame.
pub(super) struct FrameCtx<'a> {
    pub(super) world: &'a CampWorld,
    pub(super) pal: ScenePalette,
    pub(super) theme: Theme,
    pub(super) frame: usize,
    pub(super) theta6: f32,
    pub(super) theta8: f32,
    pub(super) theta24: f32,
}

impl<'a> FrameCtx<'a> {
    fn new(world: &'a CampWorld, theme: Theme, frame_index: usize) -> Self {
        let frame = frame_index % FRAME_COUNT;
        let phase = frame as f32 / FRAME_COUNT as f32;
        Self {
            world,
            pal: scene_palette_with_preset(theme, world.season, world.biome, world.palette),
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
    sky::draw_sky_layer(&mut canvas, &ctx, &root_rng);

    // L1: Far parallax horizon (mountains, snow peaks, ruined viaduct, or coastal ocean + lighthouse)
    horizon::draw_horizon_layer(&mut canvas, &ctx, &root_rng);

    // L2: Midground biome treeline framing left & right edges with wide open central camp sky
    terrain::draw_treeline_layer(&mut canvas, &ctx, &root_rng);

    // L3: Ground plane, biome details, spacious central dirt clearing oval, and dawn shadows
    terrain::draw_ground_layer(&mut canvas, &ctx, &root_rng);

    // L4: Camp shelter, guild banner, veteran props, chest, weapon rack, mossy log
    let class_pal = class_palette(world.hero_class, theme);
    let secondary_accent = language_accent(world.secondary_language.as_deref(), class_pal.trim);
    hearth::draw_midground_props(&mut canvas, &ctx, &class_pal, secondary_accent);

    // L5: Back stones -> tripod -> crossed logs -> flames -> cauldron -> front stones -> hero & pet
    let flame_top_y =
        hearth::draw_focal_hearth(&mut canvas, &ctx, &root_rng, &class_pal, secondary_accent);

    // L6: Quantized radial firelight + directional silhouette rim-light pass
    hearth::draw_lighting_pass(&mut canvas, &ctx);

    // L7: Smoke plume, rising embers, fireflies, and seasonal/biome weather particles
    particles::draw_particle_layer(&mut canvas, &ctx, &root_rng, flame_top_y);

    // L8: Foreground silhouetted grass tufts, boulders, and storybook mushrooms
    terrain::draw_foreground_vignette(&mut canvas, &ctx, &root_rng);

    // L9: Optional retro 3x5 RPG HUD badge & static rounded transparent diorama card border
    if world.show_hud {
        hud::draw_hud_badge(&mut canvas, &ctx);
    }
    if world.framed {
        canvas.apply_rounded_frame(ctx.pal.frame_outer, ctx.pal.frame_highlight);
    }

    canvas
}

/// Renders all [`FRAME_COUNT`] (`24`) native frames in deterministic order,
/// caching static sky bands, horizon/terrain/props overlays, and foreground vignette once.
#[must_use]
pub fn render_animation(world: &CampWorld, theme: Theme) -> Vec<Canvas> {
    let root_rng = SeededRng::from_seed(world.seed);
    let pal = scene_palette_with_preset(theme, world.season, world.biome, world.palette);
    let class_pal = class_palette(world.hero_class, theme);
    let secondary_accent = language_accent(world.secondary_language.as_deref(), class_pal.trim);
    let base_ctx = FrameCtx::new(world, theme, 0);

    // Pre-render static L0 sky dome once.
    let mut static_sky = Canvas::new(NATIVE_WIDTH, NATIVE_HEIGHT);
    static_sky.clear(pal.sky[0]);
    sky::draw_sky_bands(&mut static_sky, &pal);

    // Pre-render static opaque L1 (non-coastal) + L2 + L3 + static L4 props once on transparent canvas.
    let mut static_midground = Canvas::new(NATIVE_WIDTH, NATIVE_HEIGHT);
    if world.biome != Biome::CoastalCliff {
        horizon::draw_horizon_layer(&mut static_midground, &base_ctx, &root_rng);
    }
    terrain::draw_treeline_layer(&mut static_midground, &base_ctx, &root_rng);
    terrain::draw_ground_layer(&mut static_midground, &base_ctx, &root_rng);
    hearth::draw_static_midground_props(&mut static_midground, &base_ctx, secondary_accent);

    // Pre-render static opaque L8 foreground vignette once on transparent canvas.
    let mut static_foreground = Canvas::new(NATIVE_WIDTH, NATIVE_HEIGHT);
    terrain::draw_foreground_vignette(&mut static_foreground, &base_ctx, &root_rng);

    let mut frames = Vec::with_capacity(FRAME_COUNT);
    for frame_idx in 0..FRAME_COUNT {
        let ctx = FrameCtx::new(world, theme, frame_idx);
        let mut canvas = static_sky.clone();

        sky::draw_sky_dynamic(&mut canvas, &ctx, &root_rng);
        if world.biome == Biome::CoastalCliff {
            horizon::draw_horizon_layer(&mut canvas, &ctx, &root_rng);
        }
        canvas.blit_opaque_from(&static_midground);

        hearth::draw_dynamic_midground_props(&mut canvas, &ctx, &class_pal, secondary_accent);
        let flame_top_y =
            hearth::draw_focal_hearth(&mut canvas, &ctx, &root_rng, &class_pal, secondary_accent);
        hearth::draw_lighting_pass(&mut canvas, &ctx);
        particles::draw_particle_layer(&mut canvas, &ctx, &root_rng, flame_top_y);
        canvas.blit_opaque_from(&static_foreground);

        if world.show_hud {
            hud::draw_hud_badge(&mut canvas, &ctx);
        }
        if world.framed {
            canvas.apply_rounded_frame(ctx.pal.frame_outer, ctx.pal.frame_highlight);
        }
        frames.push(canvas);
    }
    frames
}

/// Renders the photogenic hero still frame ([`STATIC_HERO_FRAME`]) for static PNG output.
#[must_use]
pub fn render_static(world: &CampWorld, theme: Theme) -> Canvas {
    render_frame(world, theme, STATIC_HERO_FRAME)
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
            account_created: None,
            contributions_last_year: 1_450,
            total_contributions: 6_200,
            current_streak: 34,
            longest_streak: 65,
            longest_gap_days: 18,
            days_since_last_contribution: 0,
            total_stars: 1_250,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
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
                ..WorldOverrides::default()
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

    #[test]
    fn wayfarer_and_adventurer_tiers_render_distinct_veteran_props() {
        let mut wayfarer = sample_world(Biome::ForestClearing, Season::Summer, true, false);
        wayfarer.veteran_tier = crate::model::VeteranTier::Wayfarer;
        let mut adventurer = wayfarer.clone();
        adventurer.veteran_tier = crate::model::VeteranTier::Adventurer;

        assert_ne!(
            render_static(&wayfarer, Theme::Dark),
            render_static(&adventurer, Theme::Dark),
            "Wayfarer signpost and Adventurer lantern post must differ visually"
        );
    }

    #[test]
    fn special_events_and_custom_light_hud_render_and_loop_seamlessly() {
        let base = sample_world(Biome::ForestClearing, Season::Autumn, true, true)
            .with_hud_text(Some("@FERRIS_GUILD #1!".to_owned()));
        let dark_hud = render_static(&base, Theme::Dark);
        let light_hud = render_static(&base, Theme::Light);
        assert_ne!(dark_hud, light_hud);

        for event in [
            crate::model::SpecialEvent::Anniversary,
            crate::model::SpecialEvent::Halloween,
            crate::model::SpecialEvent::WinterFestive,
            crate::model::SpecialEvent::NewYear,
        ] {
            let mut ev_world = base.clone();
            ev_world.special_event = event;
            let f0 = render_frame(&ev_world, Theme::Dark, 0);
            let fwrap = render_frame(&ev_world, Theme::Dark, FRAME_COUNT);
            assert_eq!(f0, fwrap, "event {event} must loop seamlessly");
            assert_ne!(
                f0,
                render_frame(&base, Theme::Dark, 0),
                "event {event} should render visible accent pixels"
            );
        }
    }

    #[test]
    fn cached_render_animation_matches_render_frame_bit_for_bit() {
        for biome in [
            Biome::ForestClearing,
            Biome::PineSnow,
            Biome::AutumnWoods,
            Biome::ArcaneRuins,
            Biome::CoastalCliff,
        ] {
            let world = sample_world(biome, Season::Winter, true, true);
            for theme in [Theme::Dark, Theme::Light] {
                let anim = render_animation(&world, theme);
                for frame_idx in [0, 4, 11, 19, 23] {
                    assert_eq!(
                        anim[frame_idx],
                        render_frame(&world, theme, frame_idx),
                        "cached render_animation diverged on {biome} {theme} frame {frame_idx}"
                    );
                }
            }
        }
    }

    #[test]
    fn palettes_weather_and_pr_review_trophies_render_distinctly_and_loop_seamlessly() {
        let base = sample_world(Biome::ForestClearing, Season::Summer, true, true);
        let base_dark = render_static(&base, Theme::Dark);

        for palette in [
            crate::model::ColorPalette::CatppuccinMocha,
            crate::model::ColorPalette::TokyoNight,
            crate::model::ColorPalette::Dracula,
            crate::model::ColorPalette::Gruvbox,
            crate::model::ColorPalette::Nord,
        ] {
            let mut themed = base.clone();
            themed.palette = palette;
            assert_ne!(
                render_static(&themed, Theme::Dark),
                base_dark,
                "palette {palette} should visibly tint the dark scene"
            );
            assert_eq!(
                render_frame(&themed, Theme::Dark, 0),
                render_frame(&themed, Theme::Dark, FRAME_COUNT),
                "palette {palette} must loop seamlessly"
            );
        }

        for weather in [
            crate::model::WeatherOverride::Clear,
            crate::model::WeatherOverride::Rain,
            crate::model::WeatherOverride::Mist,
            crate::model::WeatherOverride::Meteor,
        ] {
            let mut w = base.clone();
            w.weather = weather;
            let anim = render_animation(&w, Theme::Dark);
            assert_eq!(
                anim[0],
                render_frame(&w, Theme::Dark, FRAME_COUNT),
                "weather {weather} must loop seamlessly"
            );
            assert_eq!(
                anim[7],
                render_frame(&w, Theme::Dark, 7),
                "cached render_animation must match render_frame for weather {weather}"
            );
        }

        let mut trophies = base;
        trophies.has_quest_board = true;
        trophies.has_scroll_lectern = true;
        assert_ne!(
            render_static(&trophies, Theme::Dark),
            base_dark,
            "PR quest board and review scroll lectern must render visible camp props"
        );
    }
}
