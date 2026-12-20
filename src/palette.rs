//! Hue-shifted 16-bit color palettes, RGBA pixel operations, and Bayer 4x4 dithering.

use crate::model::{Biome, ColorPalette, HeroClass, PetKind, Season, Theme};

/// Compact 32-bit RGBA pixel value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rgba8 {
    /// Red channel intensity (`0..=255`).
    pub r: u8,
    /// Green channel intensity (`0..=255`).
    pub g: u8,
    /// Blue channel intensity (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0` for transparent exterior, `255` for opaque interior).
    pub a: u8,
}

impl Rgba8 {
    /// Fully transparent pixel (`0, 0, 0, 0`), mapped to GIF palette index `0`.
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    /// Constructs an opaque RGBA pixel.
    #[must_use]
    #[inline]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Constructs an opaque RGBA pixel from a `0xRRGGBB` hex integer with `a = 255`.
    #[must_use]
    #[inline]
    pub const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
            a: 255,
        }
    }

    /// Linearly blends `self` toward `target` by `t_255 / 255` using integer-exact rounding.
    #[must_use]
    #[inline]
    pub const fn lerp(self, target: Self, t_255: u8) -> Self {
        let weight = t_255 as u16;
        let inv = 255 - weight;
        let red = ((self.r as u16 * inv + target.r as u16 * weight + 127) / 255) as u8;
        let green = ((self.g as u16 * inv + target.g as u16 * weight + 127) / 255) as u8;
        let blue = ((self.b as u16 * inv + target.b as u16 * weight + 127) / 255) as u8;
        let alpha = ((self.a as u16 * inv + target.a as u16 * weight + 127) / 255) as u8;
        Self {
            r: red,
            g: green,
            b: blue,
            a: alpha,
        }
    }

    /// Applies discrete warm firelight tinting (`step` in `0..=5`) with hue shift toward gold.
    ///
    /// Values above `5` clamp to `5`. Transparent pixels and `step == 0` are returned unchanged.
    #[must_use]
    #[inline]
    pub const fn apply_warm_light(self, step: u8) -> Self {
        if self.is_transparent() || step == 0 {
            return self;
        }
        let (target, mix) = match step {
            1 => (Self::from_hex(0xE0_74_24), 42_u8),
            2 => (Self::from_hex(0xF2_8E_29), 78_u8),
            3 => (Self::from_hex(0xFF_A8_30), 116_u8),
            4 => (Self::from_hex(0xFF_C6_45), 156_u8),
            _ => (Self::from_hex(0xFF_E4_66), 196_u8),
        };
        let blended = self.lerp(target, mix);
        let red = if blended.r > self.r {
            blended.r
        } else {
            self.r
        };
        let green = if blended.g > self.g {
            blended.g
        } else {
            self.g
        };
        Self {
            r: red,
            g: green,
            b: blended.b,
            a: self.a,
        }
    }

    /// Returns `true` when the pixel has zero alpha (`a == 0`).
    #[must_use]
    #[inline]
    pub const fn is_transparent(self) -> bool {
        self.a == 0
    }
}

/// Ordered 4x4 Bayer threshold matrix (`0..16`) for authentic pixel-art dithering.
pub const BAYER_4X4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Returns `true` when fractional intensity `t` (`0.0..=1.0`) passes the Bayer 4x4 threshold at `(x, y)`.
#[must_use]
#[inline]
pub fn bayer_dither(x: usize, y: usize, t: f32) -> bool {
    if t <= 0.0 || t.is_nan() {
        return false;
    }
    if t >= 1.0 {
        return true;
    }
    let threshold = (f32::from(BAYER_4X4[y & 3][x & 3]) + 0.5) / 16.0;
    t >= threshold
}

/// Shared 8-step fire, ember, and coal ramp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirePalette {
    /// White-hot center and bright spark birth (`#FFFCE0`).
    pub core: Rgba8,
    /// Inner flame body and brightest rim-light (`#FFE762`).
    pub yellow: Rgba8,
    /// Mid flame and primary warm rim-light (`#FFB830`).
    pub gold: Rgba8,
    /// Outer flame tongue and ember trail (`#FF7A1A`).
    pub orange: Rgba8,
    /// Flame tips and cooling spark (`#E6481E`).
    pub crimson: Rgba8,
    /// Deep glowing embers inside logs (`#A82424`).
    pub coal_glow: Rgba8,
    /// Cooling ash-crust coal (`#5E1722`).
    pub coal_dark: Rgba8,
    /// Charred firewood outline (`#28111A`).
    pub char_wood: Rgba8,
}

const SHARED_FIRE: FirePalette = FirePalette {
    core: Rgba8::from_hex(0xFF_FC_E0),
    yellow: Rgba8::from_hex(0xFF_E7_62),
    gold: Rgba8::from_hex(0xFF_B8_30),
    orange: Rgba8::from_hex(0xFF_7A_1A),
    crimson: Rgba8::from_hex(0xE6_48_1E),
    coal_glow: Rgba8::from_hex(0xA8_24_24),
    coal_dark: Rgba8::from_hex(0x5E_17_22),
    char_wood: Rgba8::from_hex(0x28_11_1A),
};

/// Complete resolved palette for a `(Theme, Season, Biome)` combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScenePalette {
    /// Active visual theme (`Dark` or `Light`).
    pub theme: Theme,
    /// Four-stop sky dome ramp ordered from zenith to horizon.
    pub sky: [Rgba8; 4],
    /// Moon or dawn sun core color.
    pub celestial_core: Rgba8,
    /// Soft halo ring around the moon or rising sun.
    pub celestial_halo: Rgba8,
    /// Far parallax horizon ridge silhouette.
    pub mountain_far: Rgba8,
    /// Near parallax horizon ridge silhouette.
    pub mountain_near: Rgba8,
    /// Four-step foliage ramp ordered `[dark, mid, light, accent]`.
    pub foliage: [Rgba8; 4],
    /// Deep ground shadow and foreground tuft base.
    pub ground_shadow: Rgba8,
    /// Primary meadow, woodland, or snowfield ground color.
    pub ground_base: Rgba8,
    /// Sunlit or fire-warmed ground highlight.
    pub ground_lit: Rgba8,
    /// Compacted dark earth inside the clearing.
    pub dirt_dark: Rgba8,
    /// Warm earth and gravel around the hearth ring.
    pub dirt_lit: Rgba8,
    /// Deep stone shadow for boulders, ring cobbles, and ruins.
    pub stone_dark: Rgba8,
    /// Midtone stone body.
    pub stone_mid: Rgba8,
    /// Highlighted stone facet.
    pub stone_lit: Rgba8,
    /// Deep coastal ocean water color.
    pub water_dark: Rgba8,
    /// Mid-light coastal ocean water band.
    pub water_light: Rgba8,
    /// Sparkling horizontal ocean wave glint.
    pub water_glint: Rgba8,
    /// Deep shadow timber for trunks, logs, and chests.
    pub wood_dark: Rgba8,
    /// Midtone timber.
    pub wood_mid: Rgba8,
    /// Lit timber highlight.
    pub wood_light: Rgba8,
    /// Shaded tent cloth.
    pub canvas_dark: Rgba8,
    /// Midtone tent cloth.
    pub canvas_mid: Rgba8,
    /// Lit tent cloth highlight.
    pub canvas_light: Rgba8,
    /// Curling campfire smoke plume color.
    pub smoke_tint: Rgba8,
    /// Primary aurora curtain tint (or dawn cloud highlight in light theme).
    pub aurora_a: Rgba8,
    /// Secondary aurora curtain tint (or dawn cloud core in light theme).
    pub aurora_b: Rgba8,
    /// Etched runestone and arcane sigil glow.
    pub rune_glow: Rgba8,
    /// Seasonal weather particle color (petals, fireflies, leaves, snow, or mana).
    pub particle_season: Rgba8,
    /// Bright firefly core pixel.
    pub firefly_core: Rgba8,
    /// Soft outer firefly cross halo.
    pub firefly_glow: Rgba8,
    /// Outer 1px diorama border color.
    pub frame_outer: Rgba8,
    /// Inner top/left 1px diorama bevel highlight.
    pub frame_highlight: Rgba8,
    /// Shared 8-step campfire flame and ember ramp.
    pub fire: FirePalette,
}

/// Class-specific clothing, armor, weapon, and skin palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassPalette {
    /// Deep hue-shifted sprite outline color.
    pub outline: Rgba8,
    /// Lit hero skin tone.
    pub skin: Rgba8,
    /// Shaded hero skin tone.
    pub skin_shadow: Rgba8,
    /// Deep shadow shade of the primary class outfit.
    pub primary_dark: Rgba8,
    /// Midtone primary class cloak or armor color.
    pub primary_mid: Rgba8,
    /// Highlight shade of the primary class outfit.
    pub primary_light: Rgba8,
    /// Secondary trim, belt, or emblem color.
    pub trim: Rgba8,
    /// Weapon blade, buckle, or metallic plate color.
    pub metal: Rgba8,
    /// Signature class detail or magic accent color.
    pub detail: Rgba8,
}

/// Companion pet palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PetPalette {
    /// Deep hue-shifted sprite outline color.
    pub outline: Rgba8,
    /// Shaded pet body tone.
    pub body_dark: Rgba8,
    /// Primary pet body tone.
    pub body_mid: Rgba8,
    /// Highlight pet fur, feathers, or shell tone.
    pub body_light: Rgba8,
    /// Pet secondary accent (beak, claws, belly, or tail tip).
    pub accent: Rgba8,
    /// Expressive pet eye pixel color.
    pub eye: Rgba8,
}

/// Resolves the [`ScenePalette`] for `(theme, season, biome)` harmonized with an optional
/// README [`ColorPalette`] preset.
///
/// [`ColorPalette::Default`] returns [`scene_palette`] bit-for-bit unchanged.
#[must_use]
pub fn scene_palette_with_preset(
    theme: Theme,
    season: Season,
    biome: Biome,
    preset: ColorPalette,
) -> ScenePalette {
    let mut palette = scene_palette(theme, season, biome);
    if matches!(preset, ColorPalette::Default) {
        return palette;
    }

    match (preset, theme) {
        (ColorPalette::Default, _) => {}
        (ColorPalette::CatppuccinMocha, Theme::Dark) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x11_11_1B), 175),
                palette.sky[1].lerp(Rgba8::from_hex(0x18_18_25), 165),
                palette.sky[2].lerp(Rgba8::from_hex(0x1E_1E_2E), 155),
                palette.sky[3].lerp(Rgba8::from_hex(0x31_32_44), 145),
            ];
            palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x28_28_3D), 135);
            palette.mountain_near = palette.mountain_near.lerp(Rgba8::from_hex(0x36_37_4F), 130);
            palette.aurora_a = Rgba8::from_hex(0x94_E2_D5);
            palette.aurora_b = Rgba8::from_hex(0xCB_A6_F7);
            palette.rune_glow = Rgba8::from_hex(0xB4_BE_FE);
            palette.smoke_tint = Rgba8::from_hex(0x45_47_5A);
            palette.frame_outer = Rgba8::from_hex(0x31_32_44);
            palette.frame_highlight = Rgba8::from_hex(0x58_5B_70);
        }
        (ColorPalette::CatppuccinMocha, Theme::Light) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x89_B4_FA), 115),
                palette.sky[1].lerp(Rgba8::from_hex(0xB4_BE_FE), 110),
                palette.sky[2].lerp(Rgba8::from_hex(0xF5_E0_DC), 120),
                palette.sky[3].lerp(Rgba8::from_hex(0xEF_F1_F5), 125),
            ];
            palette.frame_outer = Rgba8::from_hex(0xAC_B0_BE);
            palette.frame_highlight = Rgba8::from_hex(0xEF_F1_F5);
            palette.rune_glow = Rgba8::from_hex(0x88_39_EF);
        }
        (ColorPalette::TokyoNight, Theme::Dark) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x16_16_1E), 185),
                palette.sky[1].lerp(Rgba8::from_hex(0x1A_1B_26), 175),
                palette.sky[2].lerp(Rgba8::from_hex(0x24_28_3B), 165),
                palette.sky[3].lerp(Rgba8::from_hex(0x34_3B_58), 150),
            ];
            palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x24_28_3B), 145);
            palette.mountain_near = palette.mountain_near.lerp(Rgba8::from_hex(0x2F_35_4D), 140);
            palette.aurora_a = Rgba8::from_hex(0x7D_CF_FF);
            palette.aurora_b = Rgba8::from_hex(0xBB_9A_F7);
            palette.rune_glow = Rgba8::from_hex(0x7A_A2_F7);
            palette.smoke_tint = Rgba8::from_hex(0x41_48_68);
            palette.frame_outer = Rgba8::from_hex(0x24_28_3B);
            palette.frame_highlight = Rgba8::from_hex(0x56_5F_89);
        }
        (ColorPalette::TokyoNight, Theme::Light) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x37_60_BF), 105),
                palette.sky[1].lerp(Rgba8::from_hex(0x7A_A2_F7), 105),
                palette.sky[2].lerp(Rgba8::from_hex(0xD5_D6_DB), 115),
                palette.sky[3].lerp(Rgba8::from_hex(0xE1_E2_E7), 120),
            ];
            palette.frame_outer = Rgba8::from_hex(0x96_99_A3);
            palette.frame_highlight = Rgba8::from_hex(0xE1_E2_E7);
            palette.rune_glow = Rgba8::from_hex(0x2E_7D_E9);
        }
        (ColorPalette::Dracula, Theme::Dark) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x1E_1F_29), 185),
                palette.sky[1].lerp(Rgba8::from_hex(0x28_2A_36), 175),
                palette.sky[2].lerp(Rgba8::from_hex(0x34_37_46), 165),
                palette.sky[3].lerp(Rgba8::from_hex(0x44_47_5A), 150),
            ];
            palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x31_33_45), 145);
            palette.mountain_near = palette.mountain_near.lerp(Rgba8::from_hex(0x3E_41_56), 140);
            palette.aurora_a = Rgba8::from_hex(0x8B_E9_FD);
            palette.aurora_b = Rgba8::from_hex(0xFF_79_C6);
            palette.rune_glow = Rgba8::from_hex(0xBD_93_F9);
            palette.smoke_tint = Rgba8::from_hex(0x62_72_A4);
            palette.frame_outer = Rgba8::from_hex(0x44_47_5A);
            palette.frame_highlight = Rgba8::from_hex(0x62_72_A4);
        }
        (ColorPalette::Dracula, Theme::Light) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x62_72_A4), 105),
                palette.sky[1].lerp(Rgba8::from_hex(0xBD_93_F9), 95),
                palette.sky[2].lerp(Rgba8::from_hex(0xF8_DC_EC), 115),
                palette.sky[3].lerp(Rgba8::from_hex(0xF8_F8_F2), 120),
            ];
            palette.frame_outer = Rgba8::from_hex(0x9A_9F_B8);
            palette.frame_highlight = Rgba8::from_hex(0xF8_F8_F2);
            palette.rune_glow = Rgba8::from_hex(0x95_80_FF);
        }
        (ColorPalette::Gruvbox, Theme::Dark) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x1D_20_21), 185),
                palette.sky[1].lerp(Rgba8::from_hex(0x28_28_28), 175),
                palette.sky[2].lerp(Rgba8::from_hex(0x3C_38_36), 165),
                palette.sky[3].lerp(Rgba8::from_hex(0x50_49_45), 145),
            ];
            palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x32_30_2F), 145);
            palette.mountain_near = palette.mountain_near.lerp(Rgba8::from_hex(0x45_40_3D), 140);
            palette.aurora_a = Rgba8::from_hex(0x8E_C0_7C);
            palette.aurora_b = Rgba8::from_hex(0xFA_BD_2F);
            palette.rune_glow = Rgba8::from_hex(0x83_A5_98);
            palette.smoke_tint = Rgba8::from_hex(0x66_5C_54);
            palette.frame_outer = Rgba8::from_hex(0x3C_38_36);
            palette.frame_highlight = Rgba8::from_hex(0x007C_6F64);
        }
        (ColorPalette::Gruvbox, Theme::Light) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x83_A5_98), 115),
                palette.sky[1].lerp(Rgba8::from_hex(0xD5_C4_A1), 115),
                palette.sky[2].lerp(Rgba8::from_hex(0xEB_DB_B2), 125),
                palette.sky[3].lerp(Rgba8::from_hex(0xFB_F1_C7), 130),
            ];
            palette.frame_outer = Rgba8::from_hex(0xA8_99_84);
            palette.frame_highlight = Rgba8::from_hex(0xFB_F1_C7);
            palette.rune_glow = Rgba8::from_hex(0x42_7B_58);
        }
        (ColorPalette::Nord, Theme::Dark) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x24_29_33), 185),
                palette.sky[1].lerp(Rgba8::from_hex(0x2E_34_40), 175),
                palette.sky[2].lerp(Rgba8::from_hex(0x3B_42_52), 165),
                palette.sky[3].lerp(Rgba8::from_hex(0x4C_56_6A), 145),
            ];
            palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x3B_42_52), 145);
            palette.mountain_near = palette.mountain_near.lerp(Rgba8::from_hex(0x43_4C_5E), 140);
            palette.aurora_a = Rgba8::from_hex(0x88_C0_D0);
            palette.aurora_b = Rgba8::from_hex(0xB4_8E_AD);
            palette.rune_glow = Rgba8::from_hex(0x8F_BC_BB);
            palette.smoke_tint = Rgba8::from_hex(0x4C_56_6A);
            palette.frame_outer = Rgba8::from_hex(0x3B_42_52);
            palette.frame_highlight = Rgba8::from_hex(0x61_6E_88);
        }
        (ColorPalette::Nord, Theme::Light) => {
            palette.sky = [
                palette.sky[0].lerp(Rgba8::from_hex(0x5E_81_AC), 115),
                palette.sky[1].lerp(Rgba8::from_hex(0x81_A1_C1), 115),
                palette.sky[2].lerp(Rgba8::from_hex(0xD8_DE_E9), 125),
                palette.sky[3].lerp(Rgba8::from_hex(0xEC_EF_F4), 130),
            ];
            palette.frame_outer = Rgba8::from_hex(0xA3_AE_C2);
            palette.frame_highlight = Rgba8::from_hex(0xEC_EF_F4);
            palette.rune_glow = Rgba8::from_hex(0x5E_81_AC);
        }
    }

    palette
}

/// Resolves the exact hue-shifted palette for `(theme, season, biome)`.
#[must_use]
pub fn scene_palette(theme: Theme, season: Season, biome: Biome) -> ScenePalette {
    let mut palette = match theme {
        Theme::Dark => dark_season_palette(season),
        Theme::Light => light_season_palette(season),
    };
    apply_biome_accents(&mut palette, biome);
    palette
}

const fn dark_season_palette(season: Season) -> ScenePalette {
    let wood_dark = Rgba8::from_hex(0x24_17_1E);
    let wood_mid = Rgba8::from_hex(0x4A_2F_29);
    let wood_light = Rgba8::from_hex(0x78_4F_3A);
    let canvas_dark = Rgba8::from_hex(0x3A_38_4A);
    let canvas_mid = Rgba8::from_hex(0x6E_64_66);
    let canvas_light = Rgba8::from_hex(0xB0_9E_88);
    let water_dark = Rgba8::from_hex(0x10_23_42);
    let water_light = Rgba8::from_hex(0x1B_3B_63);
    let water_glint = Rgba8::from_hex(0x82_B8_E0);
    let rune_glow = Rgba8::from_hex(0x4D_E8_E0);
    let firefly_core = Rgba8::from_hex(0xF7_FF_9E);
    let firefly_glow = Rgba8::from_hex(0x9E_E0_48);

    match season {
        Season::Spring => ScenePalette {
            theme: Theme::Dark,
            sky: [
                Rgba8::from_hex(0x0A_0F_1F),
                Rgba8::from_hex(0x11_1A_33),
                Rgba8::from_hex(0x1B_2A_4A),
                Rgba8::from_hex(0x28_3C_5E),
            ],
            celestial_core: Rgba8::from_hex(0xEE_F4_FF),
            celestial_halo: Rgba8::from_hex(0x6E_8A_B8),
            mountain_far: Rgba8::from_hex(0x14_21_38),
            mountain_near: Rgba8::from_hex(0x1B_2D_42),
            foliage: [
                Rgba8::from_hex(0x0D_1F_1D),
                Rgba8::from_hex(0x16_36_2B),
                Rgba8::from_hex(0x23_52_3B),
                Rgba8::from_hex(0x48_8C_54),
            ],
            ground_shadow: Rgba8::from_hex(0x0E_17_1D),
            ground_base: Rgba8::from_hex(0x18_29_27),
            ground_lit: Rgba8::from_hex(0x3A_47_36),
            dirt_dark: Rgba8::from_hex(0x21_1B_24),
            dirt_lit: Rgba8::from_hex(0x5E_3E_2E),
            stone_dark: Rgba8::from_hex(0x20_24_33),
            stone_mid: Rgba8::from_hex(0x3D_45_59),
            stone_lit: Rgba8::from_hex(0x7A_72_68),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0x3A_44_5C),
            aurora_a: Rgba8::from_hex(0x3C_E8_B5),
            aurora_b: Rgba8::from_hex(0x7A_5C_FF),
            rune_glow,
            particle_season: Rgba8::from_hex(0xF5_B8_C8),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0x1C_23_33),
            frame_highlight: Rgba8::from_hex(0x38_47_66),
            fire: SHARED_FIRE,
        },
        Season::Summer => ScenePalette {
            theme: Theme::Dark,
            sky: [
                Rgba8::from_hex(0x08_0D_1C),
                Rgba8::from_hex(0x10_1B_38),
                Rgba8::from_hex(0x1C_2E_52),
                Rgba8::from_hex(0x2C_43_66),
            ],
            celestial_core: Rgba8::from_hex(0xF5_F8_FF),
            celestial_halo: Rgba8::from_hex(0x68_88_BD),
            mountain_far: Rgba8::from_hex(0x12_20_3A),
            mountain_near: Rgba8::from_hex(0x19_2C_45),
            foliage: [
                Rgba8::from_hex(0x0A_1F_1A),
                Rgba8::from_hex(0x13_38_29),
                Rgba8::from_hex(0x1E_59_3B),
                Rgba8::from_hex(0x39_85_52),
            ],
            ground_shadow: Rgba8::from_hex(0x0C_17_1B),
            ground_base: Rgba8::from_hex(0x15_2B_24),
            ground_lit: Rgba8::from_hex(0x38_4A_34),
            dirt_dark: Rgba8::from_hex(0x21_1B_24),
            dirt_lit: Rgba8::from_hex(0x5E_3E_2E),
            stone_dark: Rgba8::from_hex(0x1E_24_33),
            stone_mid: Rgba8::from_hex(0x3B_45_59),
            stone_lit: Rgba8::from_hex(0x7A_72_68),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0x38_45_5E),
            aurora_a: Rgba8::from_hex(0x38_E8_B0),
            aurora_b: Rgba8::from_hex(0x80_63_FF),
            rune_glow,
            particle_season: Rgba8::from_hex(0xF5_FF_70),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0x1B_23_33),
            frame_highlight: Rgba8::from_hex(0x38_47_66),
            fire: SHARED_FIRE,
        },
        Season::Autumn => ScenePalette {
            theme: Theme::Dark,
            sky: [
                Rgba8::from_hex(0x12_0D_1F),
                Rgba8::from_hex(0x1F_16_33),
                Rgba8::from_hex(0x33_20_42),
                Rgba8::from_hex(0x4D_2C_4A),
            ],
            celestial_core: Rgba8::from_hex(0xFF_E8_B3),
            celestial_halo: Rgba8::from_hex(0x9E_73_66),
            mountain_far: Rgba8::from_hex(0x24_17_30),
            mountain_near: Rgba8::from_hex(0x30_1E_36),
            foliage: [
                Rgba8::from_hex(0x26_11_1A),
                Rgba8::from_hex(0x57_21_22),
                Rgba8::from_hex(0x99_3B_22),
                Rgba8::from_hex(0xD9_7E_2B),
            ],
            ground_shadow: Rgba8::from_hex(0x1C_11_19),
            ground_base: Rgba8::from_hex(0x2E_1C_21),
            ground_lit: Rgba8::from_hex(0x57_38_2B),
            dirt_dark: Rgba8::from_hex(0x29_1A_20),
            dirt_lit: Rgba8::from_hex(0x6B_42_2E),
            stone_dark: Rgba8::from_hex(0x29_21_30),
            stone_mid: Rgba8::from_hex(0x4A_3F_52),
            stone_lit: Rgba8::from_hex(0x85_6F_60),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0x4D_3D_52),
            aurora_a: Rgba8::from_hex(0x5C_E0_B8),
            aurora_b: Rgba8::from_hex(0xB8_5C_E6),
            rune_glow,
            particle_season: Rgba8::from_hex(0xE8_8B_2E),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0x29_1E_30),
            frame_highlight: Rgba8::from_hex(0x4D_39_57),
            fire: SHARED_FIRE,
        },
        Season::Winter => ScenePalette {
            theme: Theme::Dark,
            sky: [
                Rgba8::from_hex(0x07_0C_1A),
                Rgba8::from_hex(0x0E_19_30),
                Rgba8::from_hex(0x19_2B_4D),
                Rgba8::from_hex(0x2B_44_6E),
            ],
            celestial_core: Rgba8::from_hex(0xD9_F0_FF),
            celestial_halo: Rgba8::from_hex(0x64_8B_B8),
            mountain_far: Rgba8::from_hex(0x16_27_42),
            mountain_near: Rgba8::from_hex(0x22_3A_57),
            foliage: [
                Rgba8::from_hex(0x0C_18_24),
                Rgba8::from_hex(0x16_2C_3B),
                Rgba8::from_hex(0x25_45_54),
                Rgba8::from_hex(0xB8_D4_E8),
            ],
            ground_shadow: Rgba8::from_hex(0x13_20_33),
            ground_base: Rgba8::from_hex(0x26_3B_54),
            ground_lit: Rgba8::from_hex(0x56_6B_82),
            dirt_dark: Rgba8::from_hex(0x24_23_33),
            dirt_lit: Rgba8::from_hex(0x54_47_45),
            stone_dark: Rgba8::from_hex(0x22_2E_40),
            stone_mid: Rgba8::from_hex(0x46_5B_73),
            stone_lit: Rgba8::from_hex(0x8E_A4_B8),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0x46_58_73),
            aurora_a: Rgba8::from_hex(0x45_F0_C8),
            aurora_b: Rgba8::from_hex(0x8A_6C_FF),
            rune_glow,
            particle_season: Rgba8::from_hex(0xDC_EE_FF),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0x1D_2B_40),
            frame_highlight: Rgba8::from_hex(0x42_5C_80),
            fire: SHARED_FIRE,
        },
    }
}

const fn light_season_palette(season: Season) -> ScenePalette {
    let wood_dark = Rgba8::from_hex(0x47_2F_29);
    let wood_mid = Rgba8::from_hex(0x7A_50_3B);
    let wood_light = Rgba8::from_hex(0xB3_7C_54);
    let canvas_dark = Rgba8::from_hex(0x7E_73_6C);
    let canvas_mid = Rgba8::from_hex(0xBD_AE_9B);
    let canvas_light = Rgba8::from_hex(0xF0_E4_CE);
    let water_dark = Rgba8::from_hex(0x3B_7E_B0);
    let water_light = Rgba8::from_hex(0x6A_B0_D9);
    let water_glint = Rgba8::from_hex(0xFF_F5_CC);
    let rune_glow = Rgba8::from_hex(0x2A_B8_BA);
    let firefly_core = Rgba8::from_hex(0xFF_FA_B8);
    let firefly_glow = Rgba8::from_hex(0xE8_C8_58);

    match season {
        Season::Spring => ScenePalette {
            theme: Theme::Light,
            sky: [
                Rgba8::from_hex(0x6E_A8_D9),
                Rgba8::from_hex(0x9B_C8_E8),
                Rgba8::from_hex(0xF2_D2_A9),
                Rgba8::from_hex(0xFD_E6_B8),
            ],
            celestial_core: Rgba8::from_hex(0xFF_FD_F0),
            celestial_halo: Rgba8::from_hex(0xFF_E3_9E),
            mountain_far: Rgba8::from_hex(0x7F_9C_C2),
            mountain_near: Rgba8::from_hex(0x5A_7D_A1),
            foliage: [
                Rgba8::from_hex(0x0023_4A32),
                Rgba8::from_hex(0x3A_6E_43),
                Rgba8::from_hex(0x5E_99_54),
                Rgba8::from_hex(0x97_C9_6B),
            ],
            ground_shadow: Rgba8::from_hex(0x3B_63_45),
            ground_base: Rgba8::from_hex(0x5C_8F_56),
            ground_lit: Rgba8::from_hex(0x8F_BF_6B),
            dirt_dark: Rgba8::from_hex(0x6B_50_3E),
            dirt_lit: Rgba8::from_hex(0xA6_7D_5B),
            stone_dark: Rgba8::from_hex(0x54_5E_6E),
            stone_mid: Rgba8::from_hex(0x7D_88_99),
            stone_lit: Rgba8::from_hex(0xB5_BE_C9),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0xE8_E3_DC),
            aurora_a: Rgba8::from_hex(0xFF_E8_A3),
            aurora_b: Rgba8::from_hex(0xFF_FF_FF),
            rune_glow,
            particle_season: Rgba8::from_hex(0xFF_B7_C5),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0xC2_B5_A3),
            frame_highlight: Rgba8::from_hex(0xFF_F8_ED),
            fire: SHARED_FIRE,
        },
        Season::Summer => ScenePalette {
            theme: Theme::Light,
            sky: [
                Rgba8::from_hex(0x5C_9A_D6),
                Rgba8::from_hex(0x8B_C4_E6),
                Rgba8::from_hex(0xF5_C8_8B),
                Rgba8::from_hex(0xFF_E4_9E),
            ],
            celestial_core: Rgba8::from_hex(0xFF_FB_E0),
            celestial_halo: Rgba8::from_hex(0xFF_D9_80),
            mountain_far: Rgba8::from_hex(0x70_96_BF),
            mountain_near: Rgba8::from_hex(0x4E_7A_96),
            foliage: [
                Rgba8::from_hex(0x1B_42_2C),
                Rgba8::from_hex(0x2E_66_3E),
                Rgba8::from_hex(0x4D_8F_4D),
                Rgba8::from_hex(0x85_BD_5E),
            ],
            ground_shadow: Rgba8::from_hex(0x32_5E_3F),
            ground_base: Rgba8::from_hex(0x53_8A_4C),
            ground_lit: Rgba8::from_hex(0x85_B8_5A),
            dirt_dark: Rgba8::from_hex(0x6E_50_3B),
            dirt_lit: Rgba8::from_hex(0xAD_80_58),
            stone_dark: Rgba8::from_hex(0x52_5C_6B),
            stone_mid: Rgba8::from_hex(0x7A_86_96),
            stone_lit: Rgba8::from_hex(0xB5_BF_C9),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0xED_E7_DE),
            aurora_a: Rgba8::from_hex(0xFF_E3_94),
            aurora_b: Rgba8::from_hex(0xFF_FC_E6),
            rune_glow,
            particle_season: Rgba8::from_hex(0xFF_F5_A8),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0xC4_B3_9B),
            frame_highlight: Rgba8::from_hex(0xFF_F7_E6),
            fire: SHARED_FIRE,
        },
        Season::Autumn => ScenePalette {
            theme: Theme::Light,
            sky: [
                Rgba8::from_hex(0x6E_78_A8),
                Rgba8::from_hex(0xA8_89_A8),
                Rgba8::from_hex(0xE8_A3_78),
                Rgba8::from_hex(0xFB_D3_99),
            ],
            celestial_core: Rgba8::from_hex(0xFF_F5_D6),
            celestial_halo: Rgba8::from_hex(0xFF_BE_80),
            mountain_far: Rgba8::from_hex(0x91_7E_9E),
            mountain_near: Rgba8::from_hex(0x75_5E_7A),
            foliage: [
                Rgba8::from_hex(0x4A_20_24),
                Rgba8::from_hex(0x8A_33_24),
                Rgba8::from_hex(0xC7_58_26),
                Rgba8::from_hex(0xF0_B9_43),
            ],
            ground_shadow: Rgba8::from_hex(0x5E_46_38),
            ground_base: Rgba8::from_hex(0x8A_67_44),
            ground_lit: Rgba8::from_hex(0xBA_8C_50),
            dirt_dark: Rgba8::from_hex(0x6B_47_36),
            dirt_lit: Rgba8::from_hex(0xA6_71_4E),
            stone_dark: Rgba8::from_hex(0x5E_54_5E),
            stone_mid: Rgba8::from_hex(0x8A_7C_85),
            stone_lit: Rgba8::from_hex(0xBF_B0_B2),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0xE8_DB_D0),
            aurora_a: Rgba8::from_hex(0xFF_C7_8A),
            aurora_b: Rgba8::from_hex(0xFF_E8_C2),
            rune_glow,
            particle_season: Rgba8::from_hex(0xD9_59_26),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0xBD_A4_91),
            frame_highlight: Rgba8::from_hex(0xFF_F0_E0),
            fire: SHARED_FIRE,
        },
        Season::Winter => ScenePalette {
            theme: Theme::Light,
            sky: [
                Rgba8::from_hex(0x6E_8E_B8),
                Rgba8::from_hex(0xA3_BB_D6),
                Rgba8::from_hex(0xE6_C3_C0),
                Rgba8::from_hex(0xFC_E0_CC),
            ],
            celestial_core: Rgba8::from_hex(0xFF_F7_EB),
            celestial_halo: Rgba8::from_hex(0xFF_D4_BF),
            mountain_far: Rgba8::from_hex(0x8E_A7_C7),
            mountain_near: Rgba8::from_hex(0x71_8E_AE),
            foliage: [
                Rgba8::from_hex(0x1F_38_4A),
                Rgba8::from_hex(0x31_52_66),
                Rgba8::from_hex(0x4A_73_85),
                Rgba8::from_hex(0xEA_F5_FF),
            ],
            ground_shadow: Rgba8::from_hex(0x8E_AA_C7),
            ground_base: Rgba8::from_hex(0xC9_DF_F0),
            ground_lit: Rgba8::from_hex(0xF0_F8_FF),
            dirt_dark: Rgba8::from_hex(0x6E_62_5C),
            dirt_lit: Rgba8::from_hex(0x9E_8B_7E),
            stone_dark: Rgba8::from_hex(0x5C_6E_82),
            stone_mid: Rgba8::from_hex(0x8A_A0_B5),
            stone_lit: Rgba8::from_hex(0xC7_D8_E8),
            water_dark,
            water_light,
            water_glint,
            wood_dark,
            wood_mid,
            wood_light,
            canvas_dark,
            canvas_mid,
            canvas_light,
            smoke_tint: Rgba8::from_hex(0xE3_EC_F2),
            aurora_a: Rgba8::from_hex(0xFF_D6_C9),
            aurora_b: Rgba8::from_hex(0xFF_F2_EB),
            rune_glow,
            particle_season: Rgba8::from_hex(0xFF_FF_FF),
            firefly_core,
            firefly_glow,
            frame_outer: Rgba8::from_hex(0xB0_C2_D4),
            frame_highlight: Rgba8::from_hex(0xFF_FF_FF),
            fire: SHARED_FIRE,
        },
    }
}

fn apply_biome_accents(palette: &mut ScenePalette, biome: Biome) {
    match biome {
        Biome::ForestClearing => {}
        Biome::PineSnow => match palette.theme {
            Theme::Dark => {
                palette.foliage = [
                    Rgba8::from_hex(0x0B_1C_24),
                    Rgba8::from_hex(0x15_30_3B),
                    Rgba8::from_hex(0x24_4A_57),
                    Rgba8::from_hex(0xD6_EC_FA),
                ];
                palette.ground_shadow = Rgba8::from_hex(0x13_22_36);
                palette.ground_base = Rgba8::from_hex(0x29_40_5C);
                palette.ground_lit = Rgba8::from_hex(0x6A_84_9E);
                palette.stone_lit = Rgba8::from_hex(0x9C_B8_CC);
                palette.particle_season = Rgba8::from_hex(0xDC_EE_FF);
            }
            Theme::Light => {
                palette.foliage = [
                    Rgba8::from_hex(0x1D_3B_45),
                    Rgba8::from_hex(0x2F_57_63),
                    Rgba8::from_hex(0x4A_78_82),
                    Rgba8::from_hex(0xF4_FA_FF),
                ];
                palette.ground_shadow = Rgba8::from_hex(0x8A_A8_C7);
                palette.ground_base = Rgba8::from_hex(0xCD_E3_F2);
                palette.ground_lit = Rgba8::from_hex(0xF4_FA_FF);
                palette.stone_lit = Rgba8::from_hex(0xD6_E6_F2);
                palette.particle_season = Rgba8::from_hex(0xFF_FF_FF);
            }
        },
        Biome::AutumnWoods => match palette.theme {
            Theme::Dark => {
                palette.foliage = [
                    Rgba8::from_hex(0x2B_12_1A),
                    Rgba8::from_hex(0x6B_22_20),
                    Rgba8::from_hex(0x9E_2F_24),
                    Rgba8::from_hex(0xD6_69_24),
                ];
                palette.ground_base = palette.ground_base.lerp(Rgba8::from_hex(0x36_1E_1E), 140);
                palette.ground_lit = palette.ground_lit.lerp(Rgba8::from_hex(0x6B_3E_26), 140);
                palette.particle_season = Rgba8::from_hex(0xF0_B4_3C);
            }
            Theme::Light => {
                palette.foliage = [
                    Rgba8::from_hex(0x4D_1D_22),
                    Rgba8::from_hex(0x9E_2F_24),
                    Rgba8::from_hex(0xD6_69_24),
                    Rgba8::from_hex(0xF0_B4_3C),
                ];
                palette.ground_base = palette.ground_base.lerp(Rgba8::from_hex(0x8F_64_3E), 140);
                palette.ground_lit = palette.ground_lit.lerp(Rgba8::from_hex(0xC9_90_4A), 140);
                palette.particle_season = Rgba8::from_hex(0xD6_69_24);
            }
        },
        Biome::ArcaneRuins => match palette.theme {
            Theme::Dark => {
                palette.rune_glow = Rgba8::from_hex(0x4D_E8_E0);
                palette.aurora_a = Rgba8::from_hex(0x4D_E8_E0);
                palette.aurora_b = Rgba8::from_hex(0xB5_6B_FF);
                palette.particle_season = Rgba8::from_hex(0xB5_6B_FF);
                palette.stone_dark = Rgba8::from_hex(0x20_23_38);
                palette.stone_mid = Rgba8::from_hex(0x42_48_66);
                palette.stone_lit = Rgba8::from_hex(0x7E_85_A8);
                palette.mountain_far = palette.mountain_far.lerp(Rgba8::from_hex(0x1C_19_38), 110);
                palette.mountain_near =
                    palette.mountain_near.lerp(Rgba8::from_hex(0x27_23_47), 110);
            }
            Theme::Light => {
                palette.rune_glow = Rgba8::from_hex(0x4D_E8_E0);
                palette.aurora_a = Rgba8::from_hex(0x9E_F2_EE);
                palette.aurora_b = Rgba8::from_hex(0xC9_9E_FF);
                palette.particle_season = Rgba8::from_hex(0xB5_6B_FF);
                palette.stone_dark = Rgba8::from_hex(0x5B_5E_73);
                palette.stone_mid = Rgba8::from_hex(0x8A_8E_A6);
                palette.stone_lit = Rgba8::from_hex(0xC9_CC_DB);
            }
        },
        Biome::CoastalCliff => match palette.theme {
            Theme::Dark => {
                palette.water_dark = Rgba8::from_hex(0x10_23_42);
                palette.water_light = Rgba8::from_hex(0x1B_3B_63);
                palette.water_glint = Rgba8::from_hex(0x82_B8_E0);
                palette.stone_dark = Rgba8::from_hex(0x1D_26_36);
                palette.stone_mid = Rgba8::from_hex(0x3D_4A_5E);
            }
            Theme::Light => {
                palette.water_dark = Rgba8::from_hex(0x3B_7E_B0);
                palette.water_light = Rgba8::from_hex(0x6A_B0_D9);
                palette.water_glint = Rgba8::from_hex(0xFF_F5_CC);
                palette.stone_dark = Rgba8::from_hex(0x52_60_70);
                palette.stone_mid = Rgba8::from_hex(0x7D_8C_9E);
            }
        },
    }
}

/// Resolves the palette for a [`HeroClass`] adjusted subtly for `Dark` vs `Light` contrast.
#[must_use]
pub fn class_palette(hero_class: HeroClass, theme: Theme) -> ClassPalette {
    let (primary_mid, trim, detail) = match hero_class {
        HeroClass::ForgeKnight => (
            Rgba8::from_hex(0xC8_5A_28),
            Rgba8::from_hex(0xE8_82_3A),
            Rgba8::from_hex(0x4A_4E_5E),
        ),
        HeroClass::ArcaneMage => (
            Rgba8::from_hex(0x2B_5E_A8),
            Rgba8::from_hex(0xF2_C9_4C),
            Rgba8::from_hex(0x66_E8_FF),
        ),
        HeroClass::ShadowRanger => (
            Rgba8::from_hex(0x2D_47_39),
            Rgba8::from_hex(0xF0_C4_19),
            Rgba8::from_hex(0x7A_53_38),
        ),
        HeroClass::SkyArtificer => (
            Rgba8::from_hex(0x2A_A8_CC),
            Rgba8::from_hex(0xD9_A4_41),
            Rgba8::from_hex(0x7A_E4_F5),
        ),
        HeroClass::IronPaladin => (
            Rgba8::from_hex(0x8E_9E_B3),
            Rgba8::from_hex(0xC4_36_36),
            Rgba8::from_hex(0xDC_E6_F2),
        ),
        HeroClass::GuildCleric => (
            Rgba8::from_hex(0x7D_4B_A8),
            Rgba8::from_hex(0xE8_7A_3E),
            Rgba8::from_hex(0xFF_E0_66),
        ),
        HeroClass::WanderingBard => (
            Rgba8::from_hex(0x2E_8B_57),
            Rgba8::from_hex(0xD9_A4_41),
            Rgba8::from_hex(0xB8_6B_35),
        ),
    };

    match theme {
        Theme::Dark => ClassPalette {
            outline: Rgba8::from_hex(0x16_12_1F),
            skin: Rgba8::from_hex(0xF0_C2_98),
            skin_shadow: Rgba8::from_hex(0xB8_7D_5C),
            primary_dark: primary_mid.lerp(Rgba8::from_hex(0x16_12_26), 110),
            primary_mid,
            primary_light: primary_mid.lerp(Rgba8::from_hex(0xFF_E6_B8), 72),
            trim,
            metal: Rgba8::from_hex(0x9E_AE_C2),
            detail,
        },
        Theme::Light => ClassPalette {
            outline: Rgba8::from_hex(0x22_1B_29),
            skin: Rgba8::from_hex(0xF7_CF_A8),
            skin_shadow: Rgba8::from_hex(0xC9_8E_6B),
            primary_dark: primary_mid.lerp(Rgba8::from_hex(0x1F_1A_33), 92),
            primary_mid,
            primary_light: primary_mid.lerp(Rgba8::from_hex(0xFF_F4_D6), 86),
            trim,
            metal: Rgba8::from_hex(0xBC_CB_D9),
            detail,
        },
    }
}

/// Resolves the palette for a [`PetKind`] using `variant` (`0..=2` modulo 3) for [`PetKind::CampCat`] coats.
#[must_use]
pub fn pet_palette(pet: PetKind, variant: u8, theme: Theme) -> PetPalette {
    let (body_mid, body_light, accent, dark_eye, light_eye) = match pet {
        PetKind::FerrisCrab => (
            Rgba8::from_hex(0xE6_51_28),
            Rgba8::from_hex(0xFF_85_52),
            Rgba8::from_hex(0x8C_28_14),
            Rgba8::from_hex(0x16_12_1F),
            Rgba8::from_hex(0x16_12_1F),
        ),
        PetKind::Owl => (
            Rgba8::from_hex(0xD9_CF_C1),
            Rgba8::from_hex(0xF5_EF_E6),
            Rgba8::from_hex(0xFF_B8_30),
            Rgba8::from_hex(0xFF_C8_38),
            Rgba8::from_hex(0xE8_9B_24),
        ),
        PetKind::Fox => (
            Rgba8::from_hex(0xD9_5B_26),
            Rgba8::from_hex(0xF5_96_42),
            Rgba8::from_hex(0xFF_F2_DC),
            Rgba8::from_hex(0x18_14_22),
            Rgba8::from_hex(0x18_14_22),
        ),
        PetKind::Gopher => (
            Rgba8::from_hex(0x5C_D6_E8),
            Rgba8::from_hex(0xA8_EF_FA),
            Rgba8::from_hex(0xFF_FF_FF),
            Rgba8::from_hex(0x16_18_24),
            Rgba8::from_hex(0x16_18_24),
        ),
        PetKind::Wolf => (
            Rgba8::from_hex(0x69_75_85),
            Rgba8::from_hex(0x9D_A9_B8),
            Rgba8::from_hex(0xE3_EA_F2),
            Rgba8::from_hex(0xFF_D4_52),
            Rgba8::from_hex(0xD9_8F_24),
        ),
        PetKind::Falcon => (
            Rgba8::from_hex(0x58_63_75),
            Rgba8::from_hex(0xC9_B4_97),
            Rgba8::from_hex(0xF2_B8_30),
            Rgba8::from_hex(0x18_14_22),
            Rgba8::from_hex(0x18_14_22),
        ),
        PetKind::CampCat => match variant % 3 {
            0 => (
                Rgba8::from_hex(0xD9_8C_45),
                Rgba8::from_hex(0xF5_C7_8E),
                Rgba8::from_hex(0x78_E8_5A),
                Rgba8::from_hex(0x78_E8_5A),
                Rgba8::from_hex(0x4F_B8_3B),
            ),
            1 => (
                Rgba8::from_hex(0x38_3C_4F),
                Rgba8::from_hex(0xE6_EA_F0),
                Rgba8::from_hex(0xFF_E0_66),
                Rgba8::from_hex(0xFF_E0_66),
                Rgba8::from_hex(0xE6_B8_2E),
            ),
            _ => (
                Rgba8::from_hex(0xE8_D8_C3),
                Rgba8::from_hex(0xD9_78_3B),
                Rgba8::from_hex(0x5C_D6_A8),
                Rgba8::from_hex(0x5C_D6_A8),
                Rgba8::from_hex(0x3A_A8_7F),
            ),
        },
    };

    match theme {
        Theme::Dark => PetPalette {
            outline: Rgba8::from_hex(0x16_12_1F),
            body_dark: body_mid.lerp(Rgba8::from_hex(0x1A_14_26), 96),
            body_mid,
            body_light,
            accent,
            eye: dark_eye,
        },
        Theme::Light => PetPalette {
            outline: Rgba8::from_hex(0x22_1B_29),
            body_dark: body_mid.lerp(Rgba8::from_hex(0x24_1D_33), 80),
            body_mid,
            body_light,
            accent,
            eye: light_eye,
        },
    }
}

/// Resolves an accent color for a secondary GitHub language (used on banner trim and scarf).
#[must_use]
pub fn language_accent(language: Option<&str>, fallback: Rgba8) -> Rgba8 {
    language
        .and_then(crate::languages::lookup_language)
        .map_or(fallback, |spec| spec.accent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba8_constructors_and_transparency_behave_as_specified() {
        assert!(Rgba8::TRANSPARENT.is_transparent());
        assert_eq!(
            Rgba8::TRANSPARENT,
            Rgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 0
            }
        );

        let hex = Rgba8::from_hex(0xFF_B8_30);
        assert_eq!(hex, Rgba8::rgb(0xFF, 0xB8, 0x30));
        assert!(!hex.is_transparent());
        assert_eq!(hex.a, 255);
    }

    #[test]
    fn rgba8_lerp_endpoints_and_midpoint_are_exact() {
        let start = Rgba8::rgb(0, 100, 200);
        let end = Rgba8::rgb(255, 200, 0);

        assert_eq!(start.lerp(end, 0), start);
        assert_eq!(start.lerp(end, 255), end);
        assert_eq!(start.lerp(start, 127), start);

        let mid = Rgba8::rgb(0, 0, 0).lerp(Rgba8::rgb(255, 255, 255), 128);
        assert_eq!(mid, Rgba8::rgb(128, 128, 128));
    }

    #[test]
    fn warm_light_increases_warmth_monotonically_and_preserves_transparency() {
        assert_eq!(Rgba8::TRANSPARENT.apply_warm_light(5), Rgba8::TRANSPARENT);

        let dark_turf = Rgba8::from_hex(0x18_29_27);
        assert_eq!(dark_turf.apply_warm_light(0), dark_turf);

        let mut prev_red = dark_turf.r;
        for step in 1..=5 {
            let lit = dark_turf.apply_warm_light(step);
            assert_eq!(lit.a, 255);
            assert!(lit.r > prev_red);
            prev_red = lit.r;
        }
        assert_eq!(
            dark_turf.apply_warm_light(5),
            dark_turf.apply_warm_light(99)
        );
    }

    #[test]
    fn bayer_dither_matrix_is_complete_and_thresholds_match_density() {
        let mut seen = [false; 16];
        for row in BAYER_4X4 {
            for cell in row {
                assert!(cell < 16);
                seen[usize::from(cell)] = true;
            }
        }
        assert!(seen.iter().all(|&present| present));

        let mut count_half = 0_usize;
        let mut count_quarter = 0_usize;
        for py in 0..4 {
            for px in 0..4 {
                assert!(!bayer_dither(px, py, 0.0));
                assert!(!bayer_dither(px, py, -0.5));
                assert!(!bayer_dither(px, py, f32::NAN));
                assert!(bayer_dither(px, py, 1.0));
                assert!(bayer_dither(px, py, 1.5));
                if bayer_dither(px, py, 0.5) {
                    count_half += 1;
                }
                if bayer_dither(px, py, 0.25) {
                    count_quarter += 1;
                }
            }
        }
        assert_eq!(count_half, 8);
        assert_eq!(count_quarter, 4);
    }

    #[test]
    fn scene_palette_matches_curated_spec_values_and_biome_overrides() {
        let spring_dark = scene_palette(Theme::Dark, Season::Spring, Biome::ForestClearing);
        assert_eq!(spring_dark.sky[0], Rgba8::from_hex(0x0A_0F_1F));
        assert_eq!(spring_dark.sky[3], Rgba8::from_hex(0x28_3C_5E));
        assert_eq!(spring_dark.frame_outer, Rgba8::from_hex(0x1C_23_33));
        assert_eq!(spring_dark.fire.core, Rgba8::from_hex(0xFF_FC_E0));
        assert_eq!(spring_dark.fire.char_wood, Rgba8::from_hex(0x28_11_1A));

        let summer_light = scene_palette(Theme::Light, Season::Summer, Biome::ForestClearing);
        assert_eq!(summer_light.sky[0], Rgba8::from_hex(0x5C_9A_D6));
        assert_eq!(summer_light.smoke_tint, Rgba8::from_hex(0xED_E7_DE));
        assert_eq!(summer_light.frame_outer, Rgba8::from_hex(0xC4_B3_9B));

        let snow_dark = scene_palette(Theme::Dark, Season::Summer, Biome::PineSnow);
        assert_eq!(snow_dark.foliage[3], Rgba8::from_hex(0xD6_EC_FA));

        let snow_light = scene_palette(Theme::Light, Season::Summer, Biome::PineSnow);
        assert_eq!(snow_light.foliage[3], Rgba8::from_hex(0xF4_FA_FF));

        let ruins_dark = scene_palette(Theme::Dark, Season::Spring, Biome::ArcaneRuins);
        assert_eq!(ruins_dark.rune_glow, Rgba8::from_hex(0x4D_E8_E0));
        assert_eq!(ruins_dark.aurora_b, Rgba8::from_hex(0xB5_6B_FF));

        let coast_light = scene_palette(Theme::Light, Season::Spring, Biome::CoastalCliff);
        assert_eq!(coast_light.water_dark, Rgba8::from_hex(0x3B_7E_B0));
        assert_eq!(coast_light.water_light, Rgba8::from_hex(0x6A_B0_D9));
        assert_eq!(coast_light.water_glint, Rgba8::from_hex(0xFF_F5_CC));
    }

    #[test]
    fn all_hero_classes_and_pet_variants_resolve_distinct_palettes() {
        let classes = [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ];
        for hero in classes {
            let dark = class_palette(hero, Theme::Dark);
            let light = class_palette(hero, Theme::Light);
            assert_eq!(dark.primary_mid, light.primary_mid);
            assert_ne!(dark.outline, light.outline);
        }

        let cat_0 = pet_palette(PetKind::CampCat, 0, Theme::Dark);
        let cat_1 = pet_palette(PetKind::CampCat, 1, Theme::Dark);
        let cat_2 = pet_palette(PetKind::CampCat, 2, Theme::Dark);
        let cat_3 = pet_palette(PetKind::CampCat, 3, Theme::Dark);
        assert_ne!(cat_0.body_mid, cat_1.body_mid);
        assert_ne!(cat_1.body_mid, cat_2.body_mid);
        assert_eq!(cat_0, cat_3);
    }

    #[test]
    fn language_accent_is_case_insensitive_and_uses_fallback() {
        let fallback = Rgba8::from_hex(0x11_22_33);
        assert_eq!(language_accent(None, fallback), fallback);
        assert_eq!(language_accent(Some("UnknownLang"), fallback), fallback);
        assert_eq!(
            language_accent(Some("Rust"), fallback),
            language_accent(Some("  rust "), fallback)
        );
        assert_ne!(language_accent(Some("TypeScript"), fallback), fallback);
    }
}
