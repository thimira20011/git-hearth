//! Unified language metadata registry mapping GitHub languages to hero class, biome, and accent color.

use crate::model::{Biome, HeroClass};
use crate::palette::Rgba8;

/// Resolved RPG theme metadata for a recognized GitHub programming language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageSpec {
    /// RPG hero class associated with this language.
    pub hero_class: HeroClass,
    /// Default automatic biome associated with this language.
    pub biome: Biome,
    /// Accent color used on the guild banner trim and hero scarf.
    pub accent: Rgba8,
}

/// Looks up canonical RPG metadata for a GitHub language name (case-insensitive, trimmed).
///
/// Returns `None` for unrecognized or empty language strings so callers can apply their own
/// fallback defaults cleanly.
#[must_use]
pub fn lookup_language(language: &str) -> Option<LanguageSpec> {
    let trimmed = language.trim();
    if trimmed.is_empty() {
        return None;
    }

    let (hero_class, biome, hex) = match trimmed.to_ascii_lowercase().as_str() {
        // Forge Knights (systems / forge / smart contracts)
        "rust" => (HeroClass::ForgeKnight, Biome::AutumnWoods, 0xDE_62_2C),
        "solidity" => (HeroClass::ForgeKnight, Biome::ArcaneRuins, 0x6E_7C_B8),

        // Arcane Mages (scientific / functional / ML)
        "python" | "jupyter" | "jupyter notebook" => {
            (HeroClass::ArcaneMage, Biome::ArcaneRuins, 0x3E_7C_C2)
        }
        "julia" => (HeroClass::ArcaneMage, Biome::ArcaneRuins, 0x95_58_B2),
        "r" => (HeroClass::ArcaneMage, Biome::ArcaneRuins, 0x4A_86_D9),
        "haskell" | "elixir" | "ocaml" | "clojure" | "erlang" => {
            (HeroClass::ArcaneMage, Biome::ArcaneRuins, 0x8C_5C_D6)
        }
        "gleam" => (HeroClass::ArcaneMage, Biome::ArcaneRuins, 0xFF_AF_F3),

        // Shadow Rangers (web / frontend / scripting)
        "typescript" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0x31_78_C6),
        "javascript" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0xF0_D1_42),
        "html" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0xE3_4C_26),
        "css" | "scss" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0x66_33_99),
        "vue" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0x41_B8_83),
        "svelte" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0xFF_3E_00),
        "astro" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0xFF_5D_01),
        "gdscript" => (HeroClass::ShadowRanger, Biome::ForestClearing, 0x47_8C_BF),
        "lua" => (HeroClass::ShadowRanger, Biome::CoastalCliff, 0x36_B5_D9),

        // Sky Artificers (Go / cloud / DevOps / infrastructure / shell)
        "go" | "golang" => (HeroClass::SkyArtificer, Biome::CoastalCliff, 0x2A_A8_CC),
        "shell" | "bash" | "powershell" => (HeroClass::SkyArtificer, Biome::PineSnow, 0x68_D6_6B),
        "dockerfile" | "nix" | "hcl" | "terraform" => {
            (HeroClass::SkyArtificer, Biome::CoastalCliff, 0x52_B8_E8)
        }

        // Iron Paladins (low-level native & GPU systems)
        "c" | "assembly" | "cuda" => (HeroClass::IronPaladin, Biome::PineSnow, 0x7E_8F_A6),
        "c++" | "cpp" => (HeroClass::IronPaladin, Biome::PineSnow, 0xF3_4B_7D),
        "zig" => (HeroClass::IronPaladin, Biome::PineSnow, 0xF7_A4_1D),
        "odin" => (HeroClass::IronPaladin, Biome::PineSnow, 0x60_98_D4),

        // Guild Clerics (JVM / .NET / Apple / mobile / data)
        "java" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0xE0_7B_39),
        "kotlin" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0x9E_6B_FF),
        "scala" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0xDC_32_2F),
        "c#" | "csharp" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0x3A_A8_56),
        "f#" | "fsharp" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0xB8_45_FC),
        "swift" => (HeroClass::GuildCleric, Biome::CoastalCliff, 0xFA_6E_46),
        "dart" => (HeroClass::GuildCleric, Biome::CoastalCliff, 0x36_B5_D9),
        "objective-c" => (HeroClass::GuildCleric, Biome::CoastalCliff, 0x43_8E_FF),
        "sql" => (HeroClass::GuildCleric, Biome::AutumnWoods, 0xE3_8C_00),

        // Wandering Bards (expressive scripting & classic web)
        "ruby" => (HeroClass::WanderingBard, Biome::ForestClearing, 0xCC_34_2D),
        "php" => (HeroClass::WanderingBard, Biome::ForestClearing, 0x77_7B_B4),
        _ => return None,
    };

    Some(LanguageSpec {
        hero_class,
        biome,
        accent: Rgba8::from_hex(hex),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_language_is_case_insensitive_and_consistent() {
        let rust = lookup_language("  RUST ").expect("rust recognized");
        assert_eq!(rust.hero_class, HeroClass::ForgeKnight);
        assert_eq!(rust.biome, Biome::AutumnWoods);
        assert_eq!(rust.accent, Rgba8::from_hex(0xDE_62_2C));

        let haskell = lookup_language("Haskell").expect("haskell recognized");
        assert_eq!(haskell.hero_class, HeroClass::ArcaneMage);
        assert_eq!(haskell.biome, Biome::ArcaneRuins);

        let nix = lookup_language("Nix").expect("nix recognized");
        assert_eq!(nix.hero_class, HeroClass::SkyArtificer);
        assert_eq!(nix.biome, Biome::CoastalCliff);

        assert_eq!(lookup_language(""), None);
        assert_eq!(lookup_language("TotallyMadeUpLang"), None);
    }
}
