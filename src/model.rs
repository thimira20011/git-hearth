//! Domain models and deterministic GitHub stats -> campfire world mapping.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{HearthError, Result};
use crate::rng::seed_from_username;

/// Native panoramic canvas width in pixels.
pub const NATIVE_WIDTH: u16 = 280;
/// Native panoramic canvas height in pixels.
pub const NATIVE_HEIGHT: u16 = 104;
/// Number of frames in a full seamless animation cycle.
pub const FRAME_COUNT: usize = 24;
/// GIF frame delay in centiseconds (10 cs = 100 ms = 10 FPS, 2.40s seamless loop).
pub const FRAME_DELAY_CS: u16 = 10;
/// Default frame index exported for static PNG output.
pub const STATIC_HERO_FRAME: usize = 4;
/// Default integer nearest-neighbor upscale factor (`840x312`).
pub const DEFAULT_SCALE: u8 = 3;

/// Pure-std calendar date (Gregorian) with zero external date-crate coupling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SimpleDate {
    /// Four-digit calendar year (e.g. `2026`).
    pub year: i32,
    /// Month in `1..=12`.
    pub month: u8,
    /// Day in `1..=31`.
    pub day: u8,
}

impl SimpleDate {
    /// Validates and constructs a [`SimpleDate`].
    ///
    /// # Errors
    ///
    /// Returns [`HearthError::InvalidInput`] if `year` is outside `1..=9999`,
    /// `month` is outside `1..=12`, or `day` is invalid for the given month/year.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self> {
        if !(1..=9999).contains(&year) {
            return Err(HearthError::InvalidInput {
                field: "date",
                reason: format!("year {year} must be between 1 and 9999"),
            });
        }
        if !(1..=12).contains(&month) {
            return Err(HearthError::InvalidInput {
                field: "date",
                reason: format!("month {month} must be between 1 and 12"),
            });
        }
        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(HearthError::InvalidInput {
                field: "date",
                reason: format!("day {day} is out of range for {year:04}-{month:02}"),
            });
        }
        Ok(Self { year, month, day })
    }

    /// Parses `"YYYY-MM-DD"` or the date prefix of an RFC 3339 timestamp
    /// (`"YYYY-MM-DDTHH:MM:SSZ"`).
    ///
    /// # Errors
    ///
    /// Returns [`HearthError::InvalidInput`] if the prefix does not match
    /// `YYYY-MM-DD` or represents an invalid calendar date.
    pub fn parse_iso_prefix(input: &str) -> Result<Self> {
        let trimmed = input.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(HearthError::InvalidInput {
                field: "date",
                reason: format!("expected YYYY-MM-DD date format, got '{trimmed}'"),
            });
        }
        if bytes.len() > 10 && !matches!(bytes[10], b'T' | b't' | b' ') {
            return Err(HearthError::InvalidInput {
                field: "date",
                reason: format!("unexpected trailing characters in date '{trimmed}'"),
            });
        }

        let year = parse_ascii_digits(&bytes[0..4]).ok_or_else(|| HearthError::InvalidInput {
            field: "date",
            reason: format!("invalid year in date '{trimmed}'"),
        })?;
        let month = parse_ascii_digits(&bytes[5..7]).ok_or_else(|| HearthError::InvalidInput {
            field: "date",
            reason: format!("invalid month in date '{trimmed}'"),
        })?;
        let day = parse_ascii_digits(&bytes[8..10]).ok_or_else(|| HearthError::InvalidInput {
            field: "date",
            reason: format!("invalid day in date '{trimmed}'"),
        })?;

        Self::new(year as i32, month as u8, day as u8)
    }

    /// Returns the current UTC calendar date derived from [`SystemTime`].
    #[must_use]
    pub fn today_utc() -> Self {
        const SECS_PER_DAY: u64 = 86_400;
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => {
                let days = (duration.as_secs() / SECS_PER_DAY) as i64;
                Self::from_epoch_days(days)
            }
            Err(err) => {
                let secs = err.duration().as_secs();
                let full_days = (secs / SECS_PER_DAY) as i64;
                let partial = i64::from(secs % SECS_PER_DAY != 0);
                Self::from_epoch_days(-full_days - partial)
            }
        }
    }

    /// Converts to days since Unix epoch (`1970-01-01`) via Howard Hinnant's
    /// `days_from_civil`.
    #[must_use]
    pub const fn to_epoch_days(self) -> i64 {
        let y = (self.year as i64) - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = (y - era * 400) as u64;
        let m = self.month as u64;
        let d = self.day as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + (doe as i64) - 719_468
    }

    /// Converts days since Unix epoch back to [`SimpleDate`] via `civil_from_days`.
    #[must_use]
    pub const fn from_epoch_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
        Self {
            year,
            month: m as u8,
            day: d as u8,
        }
    }

    /// Whole calendar days elapsed from `earlier` to `self` (saturated to `0` if negative).
    #[must_use]
    pub const fn days_since(self, earlier: Self) -> u32 {
        let diff = self.to_epoch_days() - earlier.to_epoch_days();
        if diff <= 0 {
            0
        } else if diff > u32::MAX as i64 {
            u32::MAX
        } else {
            diff as u32
        }
    }

    /// Completed full years elapsed from `earlier` to `self`.
    #[must_use]
    pub const fn full_years_since(self, earlier: Self) -> u32 {
        if self.year < earlier.year {
            return 0;
        }
        let mut years = (self.year as i64) - (earlier.year as i64);
        if self.month < earlier.month || (self.month == earlier.month && self.day < earlier.day) {
            years -= 1;
        }
        if years <= 0 {
            0
        } else if years > u32::MAX as i64 {
            u32::MAX
        } else {
            years as u32
        }
    }

    /// Derives meteorological northern-hemisphere season from month.
    #[must_use]
    pub const fn season(self) -> Season {
        self.season_for(Hemisphere::North)
    }

    /// Derives meteorological season from month for the given [`Hemisphere`].
    #[must_use]
    pub const fn season_for(self, hemisphere: Hemisphere) -> Season {
        let northern = match self.month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        };
        match hemisphere {
            Hemisphere::North => northern,
            Hemisphere::South => match northern {
                Season::Spring => Season::Autumn,
                Season::Summer => Season::Winter,
                Season::Autumn => Season::Spring,
                Season::Winter => Season::Summer,
            },
        }
    }
}

impl FromStr for SimpleDate {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Self::parse_iso_prefix(s)
    }
}

impl fmt::Display for SimpleDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn parse_ascii_digits(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut acc = 0_u32;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc.checked_mul(10)?.checked_add(u32::from(b - b'0'))?;
    }
    Some(acc)
}

/// Visual theme tuned for GitHub Dark or Light README backgrounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    /// Starry night campfire with radial firelight and rim-light (GitHub Dark `#0d1117`).
    Dark,
    /// Golden dawn / morning meadow campfire with warm sunrise and smoke (GitHub Light `#ffffff`).
    Light,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dark => f.write_str("dark"),
            Self::Light => f.write_str("light"),
        }
    }
}

impl FromStr for Theme {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(Self::Dark),
            "light" => Ok(Self::Light),
            other => Err(HearthError::InvalidInput {
                field: "theme",
                reason: format!("unknown theme '{other}' (expected dark or light)"),
            }),
        }
    }
}

/// Geographic hemisphere used when deriving automatic calendar seasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hemisphere {
    /// Northern hemisphere (default: Mar–May Spring, Jun–Aug Summer, Sep–Nov Autumn, Dec–Feb Winter).
    #[default]
    North,
    /// Southern hemisphere (Mar–May Autumn, Jun–Aug Winter, Sep–Nov Spring, Dec–Feb Summer).
    South,
}

impl fmt::Display for Hemisphere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::North => f.write_str("north"),
            Self::South => f.write_str("south"),
        }
    }
}

impl FromStr for Hemisphere {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "north" | "northern" | "n" => Ok(Self::North),
            "south" | "southern" | "s" => Ok(Self::South),
            other => Err(HearthError::InvalidInput {
                field: "hemisphere",
                reason: format!("unknown hemisphere '{other}' (expected north or south)"),
            }),
        }
    }
}

/// Optional deterministic calendar or account-anniversary visual accent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum SpecialEvent {
    /// Regular camp day with no special event prop.
    #[default]
    None,
    /// User's GitHub account creation anniversary (pixel birthday cake & candle).
    Anniversary,
    /// Late October autumn harvest (Oct 25–31 glowing jack-o'-lantern).
    Halloween,
    /// Late December winter hearth (Dec 20–30 warm festive tent lights).
    WinterFestive,
    /// New Year transition (Dec 31 – Jan 1 celebratory sky bursts).
    NewYear,
}

impl fmt::Display for SpecialEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => f.write_str("none"),
            Self::Anniversary => f.write_str("anniversary"),
            Self::Halloween => f.write_str("halloween"),
            Self::WinterFestive => f.write_str("winter-festive"),
            Self::NewYear => f.write_str("new-year"),
        }
    }
}

/// Four meteorological seasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Season {
    /// March through May (blossoms and fresh meadow palette).
    Spring,
    /// June through August (lush greens and fireflies).
    Summer,
    /// September through November (amber foliage and drifting leaves).
    Autumn,
    /// December through February (frost, snow, and crisp sky).
    Winter,
}

impl fmt::Display for Season {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spring => f.write_str("spring"),
            Self::Summer => f.write_str("summer"),
            Self::Autumn => f.write_str("autumn"),
            Self::Winter => f.write_str("winter"),
        }
    }
}

impl FromStr for Season {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "spring" => Ok(Self::Spring),
            "summer" => Ok(Self::Summer),
            "autumn" => Ok(Self::Autumn),
            "winter" => Ok(Self::Winter),
            other => Err(HearthError::InvalidInput {
                field: "season",
                reason: format!(
                    "unknown season '{other}' (expected spring, summer, autumn, or winter)"
                ),
            }),
        }
    }
}

/// Five atmospheric campfire biomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Biome {
    /// Rolling hills, mossy granite boulders, and oak/pine treeline.
    ForestClearing,
    /// Jagged snow-capped alpine peaks and frosted conifers.
    PineSnow,
    /// Layered valley hills with crimson and golden maple canopies.
    AutumnWoods,
    /// Weathered monolithic arches, ancient flagstones, and arcane mana motes.
    ArcaneRuins,
    /// Highland cliff overlooking shimmering sea water and a distant lighthouse.
    CoastalCliff,
}

impl fmt::Display for Biome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForestClearing => f.write_str("forest-clearing"),
            Self::PineSnow => f.write_str("pine-snow"),
            Self::AutumnWoods => f.write_str("autumn-woods"),
            Self::ArcaneRuins => f.write_str("arcane-ruins"),
            Self::CoastalCliff => f.write_str("coastal-cliff"),
        }
    }
}

impl FromStr for Biome {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "forest-clearing" => Ok(Self::ForestClearing),
            "pine-snow" => Ok(Self::PineSnow),
            "autumn-woods" => Ok(Self::AutumnWoods),
            "arcane-ruins" => Ok(Self::ArcaneRuins),
            "coastal-cliff" => Ok(Self::CoastalCliff),
            other => Err(HearthError::InvalidInput {
                field: "biome",
                reason: format!(
                    "unknown biome '{other}' (expected forest-clearing, pine-snow, autumn-woods, arcane-ruins, or coastal-cliff)"
                ),
            }),
        }
    }
}

/// Language-derived retro RPG hero classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum HeroClass {
    /// Rust champion clad in burnished copper armor.
    ForgeKnight,
    /// Python / scientific computing spellcaster in cobalt robes.
    ArcaneMage,
    /// `JavaScript` / `TypeScript` / web scout in forest cloak.
    ShadowRanger,
    /// Go cloud engineer in cerulean tinkerer gear.
    SkyArtificer,
    /// C / C++ / systems vanguard in steel plate.
    IronPaladin,
    /// Java / Kotlin / JVM / mobile guild warden in amethyst mantle.
    GuildCleric,
    /// Polyglot traveler and storyteller for all other languages.
    WanderingBard,
}

impl HeroClass {
    /// Human-readable RPG class title (e.g. `"FORGE KNIGHT"`).
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::ForgeKnight => "FORGE KNIGHT",
            Self::ArcaneMage => "ARCANE MAGE",
            Self::ShadowRanger => "SHADOW RANGER",
            Self::SkyArtificer => "SKY ARTIFICER",
            Self::IronPaladin => "IRON PALADIN",
            Self::GuildCleric => "GUILD CLERIC",
            Self::WanderingBard => "WANDERING BARD",
        }
    }

    /// Companion pet paired with this class.
    #[must_use]
    pub const fn default_pet(self) -> PetKind {
        match self {
            Self::ForgeKnight => PetKind::FerrisCrab,
            Self::ArcaneMage => PetKind::Owl,
            Self::ShadowRanger => PetKind::Fox,
            Self::SkyArtificer => PetKind::Gopher,
            Self::IronPaladin => PetKind::Wolf,
            Self::GuildCleric => PetKind::Falcon,
            Self::WanderingBard => PetKind::CampCat,
        }
    }

    /// Maps a GitHub language name (case-insensitive) to its hero class.
    #[must_use]
    pub fn from_language(language: &str) -> Self {
        crate::languages::lookup_language(language)
            .map_or(Self::WanderingBard, |spec| spec.hero_class)
    }
}

impl fmt::Display for HeroClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForgeKnight => f.write_str("forge-knight"),
            Self::ArcaneMage => f.write_str("arcane-mage"),
            Self::ShadowRanger => f.write_str("shadow-ranger"),
            Self::SkyArtificer => f.write_str("sky-artificer"),
            Self::IronPaladin => f.write_str("iron-paladin"),
            Self::GuildCleric => f.write_str("guild-cleric"),
            Self::WanderingBard => f.write_str("wandering-bard"),
        }
    }
}

impl FromStr for HeroClass {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "forge-knight" => Ok(Self::ForgeKnight),
            "arcane-mage" => Ok(Self::ArcaneMage),
            "shadow-ranger" => Ok(Self::ShadowRanger),
            "sky-artificer" => Ok(Self::SkyArtificer),
            "iron-paladin" => Ok(Self::IronPaladin),
            "guild-cleric" => Ok(Self::GuildCleric),
            "wandering-bard" => Ok(Self::WanderingBard),
            other => Err(HearthError::InvalidInput {
                field: "class",
                reason: format!(
                    "unknown hero class '{other}' (expected forge-knight, arcane-mage, shadow-ranger, sky-artificer, iron-paladin, guild-cleric, or wandering-bard)"
                ),
            }),
        }
    }
}

/// Tiny animated campfire companion pets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum PetKind {
    /// Plucky scarlet crab companion of the [`HeroClass::ForgeKnight`].
    FerrisCrab,
    /// Blinking horned owl companion of the [`HeroClass::ArcaneMage`].
    Owl,
    /// Amber-tailed fox companion of the [`HeroClass::ShadowRanger`].
    Fox,
    /// Cheerful sky-blue gopher companion of the [`HeroClass::SkyArtificer`].
    Gopher,
    /// Silver-coated timber wolf companion of the [`HeroClass::IronPaladin`].
    Wolf,
    /// Sharp-eyed perched falcon companion of the [`HeroClass::GuildCleric`].
    Falcon,
    /// Cozy hearth cat companion of the [`HeroClass::WanderingBard`].
    CampCat,
}

impl fmt::Display for PetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FerrisCrab => f.write_str("ferris-crab"),
            Self::Owl => f.write_str("owl"),
            Self::Fox => f.write_str("fox"),
            Self::Gopher => f.write_str("gopher"),
            Self::Wolf => f.write_str("wolf"),
            Self::Falcon => f.write_str("falcon"),
            Self::CampCat => f.write_str("camp-cat"),
        }
    }
}

impl FromStr for PetKind {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ferris-crab" => Ok(Self::FerrisCrab),
            "owl" => Ok(Self::Owl),
            "fox" => Ok(Self::Fox),
            "gopher" => Ok(Self::Gopher),
            "wolf" => Ok(Self::Wolf),
            "falcon" => Ok(Self::Falcon),
            "camp-cat" => Ok(Self::CampCat),
            other => Err(HearthError::InvalidInput {
                field: "pet",
                reason: format!(
                    "unknown pet '{other}' (expected ferris-crab, owl, fox, gopher, wolf, falcon, or camp-cat)"
                ),
            }),
        }
    }
}

/// Campfire flame intensity tier derived from contribution volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FireTier {
    /// Small glowing kindling (`score < 50`).
    Ember,
    /// Warm traveler campfire (`score 50..=299`).
    Camp,
    /// Lively hearth fire with cooking tripod (`score 300..=999`).
    Hearth,
    /// Roaring guild blaze (`score 1000..=2499`).
    Blaze,
    /// Towering multi-tongue eternal flame (`score >= 2500`).
    Eternal,
}

impl fmt::Display for FireTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ember => f.write_str("ember"),
            Self::Camp => f.write_str("camp"),
            Self::Hearth => f.write_str("hearth"),
            Self::Blaze => f.write_str("blaze"),
            Self::Eternal => f.write_str("eternal"),
        }
    }
}

/// Camp shelter progression tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CampTier {
    /// Rolled wool bedroll beside the embers.
    Bedroll,
    /// Compact A-frame traveler pup tent.
    PupTent,
    /// Sturdy canvas adventurer tent.
    AdventurerTent,
    /// Grand peaked guild pavilion.
    GuildPavilion,
}

impl fmt::Display for CampTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bedroll => f.write_str("bedroll"),
            Self::PupTent => f.write_str("pup-tent"),
            Self::AdventurerTent => f.write_str("adventurer-tent"),
            Self::GuildPavilion => f.write_str("guild-pavilion"),
        }
    }
}

/// Account-age veteran landmark progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VeteranTier {
    /// Under 1 year on GitHub.
    Newcomer,
    /// 1 to 2 years on GitHub (wooden trail signpost & cairn).
    Wayfarer,
    /// 3 to 5 years on GitHub (wrought-iron lantern post).
    Adventurer,
    /// 6 to 9 years on GitHub (lantern post + carved runestone).
    Veteran,
    /// 10+ years on GitHub (ornate lantern, ancient runestone, elder tree).
    Elder,
}

impl fmt::Display for VeteranTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Newcomer => f.write_str("newcomer"),
            Self::Wayfarer => f.write_str("wayfarer"),
            Self::Adventurer => f.write_str("adventurer"),
            Self::Veteran => f.write_str("veteran"),
            Self::Elder => f.write_str("elder"),
        }
    }
}

/// Aurora intensity unlocked by high commit streaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuroraLevel {
    /// No aurora curtain.
    None,
    /// Gentle single-ribbon aurora (`current_streak >= 14 || longest_streak >= 30`).
    Soft,
    /// Vivid dual-band aurora (`current_streak >= 30 || longest_streak >= 60`).
    Vivid,
}

impl fmt::Display for AuroraLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => f.write_str("none"),
            Self::Soft => f.write_str("soft"),
            Self::Vivid => f.write_str("vivid"),
        }
    }
}

/// Optional README color-scheme palette preset harmonized over the base scene palette.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorPalette {
    /// Default GitHub Dark (`#0d1117`) / GitHub Light (`#ffffff`) palette.
    #[default]
    Default,
    /// Catppuccin Mocha / Latte pastel palette.
    CatppuccinMocha,
    /// Tokyo Night / Day deep indigo & cyan palette.
    TokyoNight,
    /// Dracula twilight violet & neon accent palette.
    Dracula,
    /// Gruvbox warm retro amber & moss palette.
    Gruvbox,
    /// Nord arctic slate & frost palette.
    Nord,
}

impl fmt::Display for ColorPalette {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default => f.write_str("default"),
            Self::CatppuccinMocha => f.write_str("catppuccin-mocha"),
            Self::TokyoNight => f.write_str("tokyo-night"),
            Self::Dracula => f.write_str("dracula"),
            Self::Gruvbox => f.write_str("gruvbox"),
            Self::Nord => f.write_str("nord"),
        }
    }
}

impl FromStr for ColorPalette {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" | "auto" | "github" => Ok(Self::Default),
            "catppuccin-mocha" | "catppuccin" => Ok(Self::CatppuccinMocha),
            "tokyo-night" | "tokyonight" => Ok(Self::TokyoNight),
            "dracula" => Ok(Self::Dracula),
            "gruvbox" => Ok(Self::Gruvbox),
            "nord" => Ok(Self::Nord),
            other => Err(HearthError::InvalidInput {
                field: "palette",
                reason: format!(
                    "expected default, catppuccin-mocha, tokyo-night, dracula, gruvbox, or nord, got '{other}'"
                ),
            }),
        }
    }
}

/// Optional atmospheric weather override layered seamlessly over the 24-frame loop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeatherOverride {
    /// Automatic seasonal and biome weather (default).
    #[default]
    Auto,
    /// Clear crisp sky without seasonal precipitation particles.
    Clear,
    /// Gentle slanted pixel rainfall with clearing splash ripples.
    Rain,
    /// Drifting low-lying Bayer-dithered woodland mist across the clearing.
    Mist,
    /// Multi-streak celestial meteor shower in dark scenes (enhanced starlight).
    Meteor,
}

impl fmt::Display for WeatherOverride {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Clear => f.write_str("clear"),
            Self::Rain => f.write_str("rain"),
            Self::Mist => f.write_str("mist"),
            Self::Meteor => f.write_str("meteor"),
        }
    }
}

impl FromStr for WeatherOverride {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "clear" => Ok(Self::Clear),
            "rain" => Ok(Self::Rain),
            "mist" => Ok(Self::Mist),
            "meteor" => Ok(Self::Meteor),
            other => Err(HearthError::InvalidInput {
                field: "weather",
                reason: format!("expected auto, clear, rain, mist, or meteor, got '{other}'"),
            }),
        }
    }
}

/// Offline showcase presets for `--mock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum MockPreset {
    /// Seasoned Rust Forge Knight with Ferris crab, guild pavilion, and glowing runes.
    RustVeteran,
    /// Python Arcane Mage with owl amidst arcane ruins and soft aurora.
    PythonMage,
    /// `TypeScript`/`JavaScript` Shadow Ranger with fox in a forest clearing.
    JsRanger,
    /// Go Sky Artificer with gopher overlooking a coastal cliff lighthouse.
    GoArtificer,
    /// C++ Iron Paladin with timber wolf in alpine pine snow.
    CppPaladin,
    /// Kotlin/Java Guild Cleric with perched falcon in autumn woods.
    JavaCleric,
    /// First-year newcomer camped on a bedroll beside warm kindling embers.
    Newcomer,
    /// Resting Wandering Bard with camp cat, mossy log, memory leaves, and banked hearth.
    DormantBard,
    /// 12-year Elder Forge Knight with eternal flame, vivid aurora, and grand constellation.
    EternalLegend,
}

const ALL_MOCK_PRESETS: [MockPreset; 9] = [
    MockPreset::RustVeteran,
    MockPreset::PythonMage,
    MockPreset::JsRanger,
    MockPreset::GoArtificer,
    MockPreset::CppPaladin,
    MockPreset::JavaCleric,
    MockPreset::Newcomer,
    MockPreset::DormantBard,
    MockPreset::EternalLegend,
];

impl MockPreset {
    /// Returns all available mock presets in stable order.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &ALL_MOCK_PRESETS
    }

    /// Short human description for `git-hearth presets`.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::RustVeteran => {
                "7y Rust Forge Knight + Ferris crab, blazing guild pavilion, glowing runes"
            }
            Self::PythonMage => {
                "5y Python Arcane Mage + owl, arcane ruins hearth, soft streak aurora"
            }
            Self::JsRanger => {
                "4y TypeScript Shadow Ranger + fox, forest clearing hearth, shooting star"
            }
            Self::GoArtificer => {
                "6y Go Sky Artificer + gopher, coastal cliff lighthouse, veteran runestone"
            }
            Self::CppPaladin => {
                "9y C++ Iron Paladin + wolf, alpine pine snow blaze, guild weapon rack"
            }
            Self::JavaCleric => {
                "5y Kotlin/Java Guild Cleric + falcon, autumn woods adventurer camp"
            }
            Self::Newcomer => "First-year newcomer with bedroll, small kindling ember, fresh camp",
            Self::DormantBard => {
                "4y resting Wandering Bard + camp cat, mossy log, memory leaves, banked smoke"
            }
            Self::EternalLegend => {
                "12y Elder legend with eternal flame, vivid aurora, grand star constellation"
            }
        }
    }

    /// Deterministic CLI slug (e.g. `"rust-veteran"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::RustVeteran => "rust-veteran",
            Self::PythonMage => "python-mage",
            Self::JsRanger => "js-ranger",
            Self::GoArtificer => "go-artificer",
            Self::CppPaladin => "cpp-paladin",
            Self::JavaCleric => "java-cleric",
            Self::Newcomer => "newcomer",
            Self::DormantBard => "dormant-bard",
            Self::EternalLegend => "eternal-legend",
        }
    }
}

impl fmt::Display for MockPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

impl FromStr for MockPreset {
    type Err = HearthError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "rust-veteran" => Ok(Self::RustVeteran),
            "python-mage" => Ok(Self::PythonMage),
            "js-ranger" => Ok(Self::JsRanger),
            "go-artificer" => Ok(Self::GoArtificer),
            "cpp-paladin" => Ok(Self::CppPaladin),
            "java-cleric" => Ok(Self::JavaCleric),
            "newcomer" => Ok(Self::Newcomer),
            "dormant-bard" => Ok(Self::DormantBard),
            "eternal-legend" => Ok(Self::EternalLegend),
            other => Err(HearthError::InvalidInput {
                field: "mock",
                reason: format!("unknown mock preset '{other}'"),
            }),
        }
    }
}

/// Normalized GitHub user metrics fetched from GraphQL/REST or mock presets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubStats {
    /// Canonical GitHub login.
    pub username: String,
    /// Full years since account creation.
    pub account_age_years: u32,
    /// Optional UTC account creation date used for deterministic GitHub anniversary accents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_created: Option<SimpleDate>,
    /// Total contributions over the trailing 365 days.
    pub contributions_last_year: u32,
    /// Cumulative multi-year contributions (at least `contributions_last_year`).
    pub total_contributions: u32,
    /// Consecutive active days ending today or yesterday.
    pub current_streak: u32,
    /// Longest consecutive active-day run in the trailing year.
    pub longest_streak: u32,
    /// Longest consecutive zero-contribution gap inside the trailing year.
    pub longest_gap_days: u32,
    /// Days elapsed since the most recent contribution day.
    pub days_since_last_contribution: u32,
    /// Total stargazers across owned non-fork repositories.
    pub total_stars: u32,
    /// Pull requests opened over the trailing year (unlocks camp quest noticeboard at `>= 20`).
    #[serde(default)]
    pub pr_count: u32,
    /// Pull request reviews submitted over the trailing year (unlocks scroll lectern at `>= 30`).
    #[serde(default)]
    pub review_count: u32,
    /// Issues opened over the trailing year.
    #[serde(default)]
    pub issue_count: u32,
    /// Language byte/damped weights stored in a deterministic sorted [`BTreeMap`].
    pub languages: BTreeMap<String, u64>,
}

/// Optional manual overrides applied when resolving a [`CampWorld`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldOverrides {
    /// Force a specific biome instead of language-auto derivation.
    pub biome: Option<Biome>,
    /// Force a specific season instead of calendar-auto derivation.
    pub season: Option<Season>,
    /// Hemisphere used for automatic calendar season derivation (default [`Hemisphere::North`]).
    pub hemisphere: Hemisphere,
    /// Force a specific hero class (and its paired pet unless `pet` is also set).
    pub hero_class: Option<HeroClass>,
    /// Force a specific companion pet independently of hero class.
    pub pet: Option<PetKind>,
    /// Optional color-scheme palette preset harmonized over the base scene palette.
    pub palette: ColorPalette,
    /// Optional atmospheric weather override (`Auto`, `Clear`, `Rain`, `Mist`, `Meteor`).
    pub weather: WeatherOverride,
    /// Enable rounded pixel-art diorama frame border (default `true`).
    pub framed: bool,
    /// Enable subtle bottom-left 3x5 pixel RPG nameplate badge (default `false`).
    pub show_hud: bool,
    /// Enable deterministic seasonal & account-anniversary Easter eggs (default `true`).
    pub enable_events: bool,
}

impl Default for WorldOverrides {
    fn default() -> Self {
        Self {
            biome: None,
            season: None,
            hemisphere: Hemisphere::North,
            hero_class: None,
            pet: None,
            palette: ColorPalette::Default,
            weather: WeatherOverride::Auto,
            framed: true,
            show_hud: false,
            enable_events: true,
        }
    }
}

/// Fully resolved deterministic blueprint consumed by the pixel renderer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampWorld {
    /// Display username.
    pub username: String,
    /// Deterministic 64-bit world seed.
    pub seed: u64,
    /// Resolved RPG hero class.
    pub hero_class: HeroClass,
    /// Resolved companion pet.
    pub pet: PetKind,
    /// Primary language name (if any).
    pub primary_language: Option<String>,
    /// Secondary language name (if any) used for banner/scarf accents.
    pub secondary_language: Option<String>,
    /// Resolved biome atmosphere.
    pub biome: Biome,
    /// Resolved calendar or overridden season.
    pub season: Season,
    /// Resolved campfire flame tier.
    pub fire_tier: FireTier,
    /// Resolved shelter progression tier.
    pub camp_tier: CampTier,
    /// Resolved veteran monument tier.
    pub veteran_tier: VeteranTier,
    /// Extra flame height pixels (`0..=4`) from current streak.
    pub flame_height_bonus: u8,
    /// Number of active rising ember particles (`4..=22`).
    pub ember_count: u8,
    /// Number of glowing fireflies in dark non-winter scenes (`0..=10`).
    pub firefly_count: u8,
    /// Aurora borealis intensity in dark mode.
    pub aurora: AuroraLevel,
    /// Whether a periodic shooting star crosses the dark night sky.
    pub has_shooting_star: bool,
    /// Whether runestone carvings pulse with active streak energy.
    pub glowing_runes: bool,
    /// Whether the cooking tripod and cauldron hang over the fire.
    pub has_cooking_tripod: bool,
    /// Whether the treasure chest is present (`false` for `Ember`/`Camp`).
    pub has_treasure_chest: bool,
    /// Whether the treasure chest is open and gleaming (`Blaze`/`Eternal`).
    pub chest_open: bool,
    /// Whether extra gold star/relic sparkle appears (`total_stars >= 100`).
    pub has_star_relic: bool,
    /// Whether a grand constellation diamond appears (`total_stars >= 1000`).
    pub has_grand_constellation: bool,
    /// Whether a class weapon/tool rack stands near camp (`Blaze`/`Eternal`).
    pub has_weapon_rack: bool,
    /// Whether a weathered mossy log appears (`longest_gap_days >= 14`).
    pub has_mossy_log: bool,
    /// Whether drifting autumn/memory leaves appear (`longest_gap_days >= 30`).
    pub has_memory_leaves: bool,
    /// Whether fire is in cozy banked-smoke resting state (`days_since_last_contribution >= 7`).
    pub banked_hearth: bool,
    /// Whether hero is seated in peaceful resting posture (`days_since_last_contribution >= 21`).
    pub hero_resting: bool,
    /// Current streak shown in optional HUD badge.
    pub current_streak: u32,
    /// Approximate RPG level derived from contributions + age (`1..=99`).
    pub rpg_level: u8,
    /// Rounded diorama border enabled.
    pub framed: bool,
    /// Optional 3x5 pixel RPG nameplate badge enabled.
    pub show_hud: bool,
    /// Optional custom HUD label overriding the default `LV.X CLASS · YD` nameplate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hud_text: Option<String>,
    /// Resolved seasonal or account-anniversary visual accent.
    #[serde(default)]
    pub special_event: SpecialEvent,
    /// Active README color-scheme palette preset.
    #[serde(default)]
    pub palette: ColorPalette,
    /// Active atmospheric weather mode.
    #[serde(default)]
    pub weather: WeatherOverride,
    /// Whether the wooden PR quest noticeboard stands in camp (`pr_count >= 20`).
    #[serde(default)]
    pub has_quest_board: bool,
    /// Whether the oak code-review scroll lectern stands in camp (`review_count >= 30`).
    #[serde(default)]
    pub has_scroll_lectern: bool,
}

impl CampWorld {
    /// Sets an optional custom HUD label (trimmed; non-empty values also enable `show_hud`).
    #[must_use]
    pub fn with_hud_text(mut self, text: Option<String>) -> Self {
        let cleaned = text.and_then(|raw| {
            let trimmed = raw.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        });
        if cleaned.is_some() {
            self.show_hud = true;
        }
        self.hud_text = cleaned;
        self
    }

    /// Deterministically resolves all campfire visual traits from GitHub stats,
    /// date, and overrides.
    #[must_use]
    pub fn from_stats(
        stats: &GitHubStats,
        reference_date: SimpleDate,
        overrides: WorldOverrides,
    ) -> Self {
        let seed = seed_from_username(&stats.username);

        let mut ranked_languages: Vec<(&str, u64)> = stats
            .languages
            .iter()
            .filter(|&(_, &weight)| weight > 0)
            .map(|(name, &weight)| (name.as_str(), weight))
            .collect();
        ranked_languages.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

        let primary_language = ranked_languages.first().map(|(name, _)| (*name).to_owned());
        let secondary_language = ranked_languages.get(1).map(|(name, _)| (*name).to_owned());

        let hero_class = overrides.hero_class.unwrap_or_else(|| {
            primary_language
                .as_deref()
                .map_or(HeroClass::WanderingBard, HeroClass::from_language)
        });
        let pet = overrides.pet.unwrap_or_else(|| hero_class.default_pet());

        let biome = overrides.biome.unwrap_or_else(|| {
            primary_language
                .as_deref()
                .map_or(Biome::ForestClearing, auto_biome_for_language)
        });
        let season = overrides
            .season
            .unwrap_or_else(|| reference_date.season_for(overrides.hemisphere));

        let score = stats
            .contributions_last_year
            .max(stats.total_contributions / 4);
        let (fire_tier, camp_tier) = match score {
            0..=49 => (FireTier::Ember, CampTier::Bedroll),
            50..=299 => (FireTier::Camp, CampTier::PupTent),
            300..=999 => (FireTier::Hearth, CampTier::AdventurerTent),
            1_000..=2_499 => (FireTier::Blaze, CampTier::GuildPavilion),
            _ => (FireTier::Eternal, CampTier::GuildPavilion),
        };

        let veteran_tier = match stats.account_age_years {
            0 => VeteranTier::Newcomer,
            1..=2 => VeteranTier::Wayfarer,
            3..=5 => VeteranTier::Adventurer,
            6..=9 => VeteranTier::Veteran,
            _ => VeteranTier::Elder,
        };

        let flame_height_bonus = (stats.current_streak / 7).min(4) as u8;

        let base_embers: u32 = match fire_tier {
            FireTier::Ember => 4,
            FireTier::Camp => 6,
            FireTier::Hearth => 8,
            FireTier::Blaze => 10,
            FireTier::Eternal => 12,
        };
        let streak_embers = (stats.current_streak / 3).min(10);
        let ember_count = base_embers.saturating_add(streak_embers).clamp(4, 22) as u8;

        let firefly_count = if season == Season::Winter {
            0
        } else {
            3_u32.saturating_add(stats.current_streak / 10).min(10) as u8
        };

        let aurora = if stats.current_streak >= 30 || stats.longest_streak >= 60 {
            AuroraLevel::Vivid
        } else if stats.current_streak >= 14 || stats.longest_streak >= 30 {
            AuroraLevel::Soft
        } else {
            AuroraLevel::None
        };

        let has_shooting_star = stats.current_streak >= 7 || stats.longest_streak >= 21;
        let glowing_runes = veteran_tier >= VeteranTier::Veteran && stats.current_streak >= 3;
        let has_cooking_tripod = fire_tier >= FireTier::Hearth;
        let has_treasure_chest = fire_tier >= FireTier::Hearth;
        let chest_open = fire_tier >= FireTier::Blaze;
        let has_star_relic = stats.total_stars >= 100;
        let has_grand_constellation = stats.total_stars >= 1_000;
        let has_weapon_rack = fire_tier >= FireTier::Blaze;
        let has_mossy_log = stats.longest_gap_days >= 14;
        let has_memory_leaves = stats.longest_gap_days >= 30;
        let banked_hearth = stats.days_since_last_contribution >= 7;
        let hero_resting = stats.days_since_last_contribution >= 21;

        let effective_contribs =
            u64::from(stats.total_contributions.max(stats.contributions_last_year));
        let xp = effective_contribs
            .saturating_add(u64::from(stats.account_age_years).saturating_mul(120))
            .saturating_add(u64::from(stats.total_stars.min(5_000)) / 2)
            .saturating_add(u64::from(stats.longest_streak).saturating_mul(5));
        let raw_level = 1_u32.saturating_add(((xp as f64).sqrt() * 0.75) as u32);
        let rpg_level = raw_level.clamp(1, 99) as u8;

        let has_quest_board = stats.pr_count >= 20;
        let has_scroll_lectern = stats.review_count >= 30;

        let special_event = if overrides.enable_events {
            resolve_special_event(reference_date, stats.account_created)
        } else {
            SpecialEvent::None
        };

        Self {
            username: stats.username.clone(),
            seed,
            hero_class,
            pet,
            primary_language,
            secondary_language,
            biome,
            season,
            fire_tier,
            camp_tier,
            veteran_tier,
            flame_height_bonus,
            ember_count,
            firefly_count,
            aurora,
            has_shooting_star,
            glowing_runes,
            has_cooking_tripod,
            has_treasure_chest,
            chest_open,
            has_star_relic,
            has_grand_constellation,
            has_weapon_rack,
            has_mossy_log,
            has_memory_leaves,
            banked_hearth,
            hero_resting,
            current_streak: stats.current_streak,
            rpg_level,
            framed: overrides.framed,
            show_hud: overrides.show_hud,
            hud_text: None,
            special_event,
            palette: overrides.palette,
            weather: overrides.weather,
            has_quest_board,
            has_scroll_lectern,
        }
    }
}

/// Resolves deterministic calendar or GitHub-anniversary special event accents.
#[must_use]
pub const fn resolve_special_event(
    reference_date: SimpleDate,
    account_created: Option<SimpleDate>,
) -> SpecialEvent {
    if let Some(created) = account_created {
        if reference_date.year > created.year {
            let exact_match =
                reference_date.month == created.month && reference_date.day == created.day;
            let leap_fallback = created.month == 2
                && created.day == 29
                && !is_leap_year(reference_date.year)
                && reference_date.month == 2
                && reference_date.day == 28;
            if exact_match || leap_fallback {
                return SpecialEvent::Anniversary;
            }
        }
    }

    match (reference_date.month, reference_date.day) {
        (12, 31) | (1, 1) => SpecialEvent::NewYear,
        (12, 20..=30) => SpecialEvent::WinterFestive,
        (10, 25..=31) => SpecialEvent::Halloween,
        _ => SpecialEvent::None,
    }
}

/// Maps a language name (case-insensitive) to its default auto-biome.
#[must_use]
pub fn auto_biome_for_language(language: &str) -> Biome {
    crate::languages::lookup_language(language).map_or(Biome::ForestClearing, |spec| spec.biome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_stats() -> GitHubStats {
        let mut languages = BTreeMap::new();
        languages.insert("Rust".to_owned(), 50_000);
        languages.insert("Python".to_owned(), 12_000);
        GitHubStats {
            username: "ferris".to_owned(),
            account_age_years: 7,
            account_created: None,
            contributions_last_year: 1_250,
            total_contributions: 4_800,
            current_streak: 21,
            longest_streak: 42,
            longest_gap_days: 15,
            days_since_last_contribution: 0,
            total_stars: 350,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages,
        }
    }

    #[test]
    fn panoramic_canvas_constants_match_v02_spec() {
        assert_eq!(NATIVE_WIDTH, 280);
        assert_eq!(NATIVE_HEIGHT, 104);
        assert_eq!(FRAME_COUNT, 24);
        assert_eq!(FRAME_DELAY_CS, 10);
        assert_eq!(STATIC_HERO_FRAME, 4);
        assert_eq!(DEFAULT_SCALE, 3);
        assert_eq!(u32::from(NATIVE_WIDTH) * u32::from(DEFAULT_SCALE), 840);
        assert_eq!(u32::from(NATIVE_HEIGHT) * u32::from(DEFAULT_SCALE), 312);
    }

    #[test]
    fn world_overrides_default_enables_frame_and_disables_hud() {
        let defaults = WorldOverrides::default();
        assert_eq!(defaults.biome, None);
        assert_eq!(defaults.season, None);
        assert_eq!(defaults.hero_class, None);
        assert!(defaults.framed);
        assert!(!defaults.show_hud);
    }

    #[test]
    fn simple_date_epoch_roundtrip_and_leap_years() {
        let dates = [
            (1970, 1, 1, 0),
            (2000, 2, 29, 11_016),
            (2000, 3, 1, 11_017),
            (2024, 2, 29, 19_782),
            (2026, 4, 15, 20_558),
        ];

        for (y, m, d, expected_epoch) in dates {
            let date = SimpleDate::new(y, m, d).expect("valid date");
            assert_eq!(date.to_epoch_days(), expected_epoch);
            assert_eq!(SimpleDate::from_epoch_days(expected_epoch), date);
            assert_eq!(date.to_string(), format!("{y:04}-{m:02}-{d:02}"));
            assert_eq!(date.to_string().parse::<SimpleDate>().ok(), Some(date));
        }

        // Non-leap years reject Feb 29; century non-leap 1900 rejects Feb 29.
        assert!(SimpleDate::new(2023, 2, 29).is_err());
        assert!(SimpleDate::new(1900, 2, 29).is_err());
        assert!(SimpleDate::new(2024, 13, 1).is_err());
        assert!(SimpleDate::new(2024, 4, 31).is_err());
    }

    #[test]
    fn simple_date_parse_iso_prefix_handles_rfc3339_and_errors() {
        let parsed = SimpleDate::parse_iso_prefix("2026-07-04T18:22:10Z").expect("valid rfc3339");
        assert_eq!(parsed, SimpleDate::new(2026, 7, 4).expect("valid"));

        assert!(SimpleDate::parse_iso_prefix("2026-07-04").is_ok());
        assert!(SimpleDate::parse_iso_prefix("2026-07-04extra").is_err());
        assert!(SimpleDate::parse_iso_prefix("short").is_err());
        assert!(SimpleDate::parse_iso_prefix("2026/07/04").is_err());
        assert!(SimpleDate::parse_iso_prefix("🦀🦀🦀🦀-01-01").is_err());
    }

    #[test]
    fn simple_date_days_and_full_years_since() {
        let start = SimpleDate::new(2020, 5, 10).expect("valid");
        let before_birthday = SimpleDate::new(2026, 5, 9).expect("valid");
        let on_birthday = SimpleDate::new(2026, 5, 10).expect("valid");

        assert_eq!(before_birthday.full_years_since(start), 5);
        assert_eq!(on_birthday.full_years_since(start), 6);
        assert_eq!(start.full_years_since(on_birthday), 0);
        assert_eq!(on_birthday.days_since(before_birthday), 1);
        assert_eq!(before_birthday.days_since(on_birthday), 0);
    }

    #[test]
    fn simple_date_season_mapping_covers_all_months() {
        for month in 1..=12 {
            let d = SimpleDate::new(2026, month, 15).expect("valid");
            let expected = match month {
                3..=5 => Season::Spring,
                6..=8 => Season::Summer,
                9..=11 => Season::Autumn,
                _ => Season::Winter,
            };
            assert_eq!(d.season(), expected);
        }
    }

    #[test]
    fn enum_display_and_from_str_roundtrip() {
        for theme in [Theme::Dark, Theme::Light] {
            assert_eq!(theme.to_string().parse::<Theme>().ok(), Some(theme));
        }
        for season in [
            Season::Spring,
            Season::Summer,
            Season::Autumn,
            Season::Winter,
        ] {
            assert_eq!(season.to_string().parse::<Season>().ok(), Some(season));
        }
        for biome in [
            Biome::ForestClearing,
            Biome::PineSnow,
            Biome::AutumnWoods,
            Biome::ArcaneRuins,
            Biome::CoastalCliff,
        ] {
            assert_eq!(biome.to_string().parse::<Biome>().ok(), Some(biome));
        }
        for class in [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ] {
            assert_eq!(class.to_string().parse::<HeroClass>().ok(), Some(class));
        }
        for pet in [
            PetKind::FerrisCrab,
            PetKind::Owl,
            PetKind::Fox,
            PetKind::Gopher,
            PetKind::Wolf,
            PetKind::Falcon,
            PetKind::CampCat,
        ] {
            assert_eq!(pet.to_string().parse::<PetKind>().ok(), Some(pet));
        }
        for &preset in MockPreset::all() {
            assert_eq!(preset.to_string(), preset.slug());
            assert_eq!(preset.slug().parse::<MockPreset>().ok(), Some(preset));
            assert_ne!(preset.description(), "");
        }
        assert_eq!(MockPreset::all().len(), 9);
        assert!("bogus".parse::<Theme>().is_err());
        assert!("bogus".parse::<Season>().is_err());
        assert!("bogus".parse::<Biome>().is_err());
        assert!("bogus".parse::<HeroClass>().is_err());
        assert!("bogus".parse::<PetKind>().is_err());
        assert!("bogus".parse::<MockPreset>().is_err());
    }

    #[test]
    fn language_to_class_and_biome_mapping() {
        assert_eq!(HeroClass::from_language("Rust"), HeroClass::ForgeKnight);
        assert_eq!(
            HeroClass::from_language("Jupyter Notebook"),
            HeroClass::ArcaneMage
        );
        assert_eq!(
            HeroClass::from_language("TypeScript"),
            HeroClass::ShadowRanger
        );
        assert_eq!(HeroClass::from_language("Go"), HeroClass::SkyArtificer);
        assert_eq!(HeroClass::from_language("C++"), HeroClass::IronPaladin);
        assert_eq!(HeroClass::from_language("Kotlin"), HeroClass::GuildCleric);
        assert_eq!(HeroClass::from_language("Ruby"), HeroClass::WanderingBard);

        assert_eq!(auto_biome_for_language("Rust"), Biome::AutumnWoods);
        assert_eq!(auto_biome_for_language("Python"), Biome::ArcaneRuins);
        assert_eq!(auto_biome_for_language("C++"), Biome::PineSnow);
        assert_eq!(auto_biome_for_language("Go"), Biome::CoastalCliff);
        assert_eq!(auto_biome_for_language("TypeScript"), Biome::ForestClearing);
    }

    #[test]
    fn camp_world_resolves_tiers_ties_and_overrides() {
        let stats = sample_stats();
        let summer = SimpleDate::new(2026, 7, 15).expect("valid");
        let world = CampWorld::from_stats(&stats, summer, WorldOverrides::default());

        assert_eq!(world.hero_class, HeroClass::ForgeKnight);
        assert_eq!(world.pet, PetKind::FerrisCrab);
        assert_eq!(world.primary_language.as_deref(), Some("Rust"));
        assert_eq!(world.secondary_language.as_deref(), Some("Python"));
        assert_eq!(world.biome, Biome::AutumnWoods);
        assert_eq!(world.season, Season::Summer);
        assert_eq!(world.fire_tier, FireTier::Blaze);
        assert_eq!(world.camp_tier, CampTier::GuildPavilion);
        assert_eq!(world.veteran_tier, VeteranTier::Veteran);
        assert_eq!(world.flame_height_bonus, 3);
        assert_eq!(world.aurora, AuroraLevel::Soft);
        assert!(world.has_shooting_star);
        assert!(world.glowing_runes);
        assert!(world.has_cooking_tripod);
        assert!(world.has_treasure_chest);
        assert!(world.chest_open);
        assert!(world.has_star_relic);
        assert!(!world.has_grand_constellation);
        assert!(world.has_weapon_rack);
        assert!(world.has_mossy_log);
        assert!(!world.has_memory_leaves);
        assert!(!world.banked_hearth);
        assert!(!world.hero_resting);
        assert!(world.framed);
        assert!(!world.show_hud);
        assert!((1..=99).contains(&world.rpg_level));
        assert!((4..=22).contains(&world.ember_count));
        assert!((3..=10).contains(&world.firefly_count));

        // Winter disables fireflies and overrides apply cleanly.
        let overrides = WorldOverrides {
            biome: Some(Biome::CoastalCliff),
            season: Some(Season::Winter),
            hemisphere: Hemisphere::North,
            hero_class: Some(HeroClass::ArcaneMage),
            pet: Some(PetKind::CampCat),
            palette: ColorPalette::TokyoNight,
            weather: WeatherOverride::Rain,
            framed: false,
            show_hud: true,
            enable_events: false,
        };
        let overridden = CampWorld::from_stats(&stats, summer, overrides);
        assert_eq!(overridden.biome, Biome::CoastalCliff);
        assert_eq!(overridden.season, Season::Winter);
        assert_eq!(overridden.hero_class, HeroClass::ArcaneMage);
        assert_eq!(overridden.pet, PetKind::CampCat);
        assert_eq!(overridden.palette, ColorPalette::TokyoNight);
        assert_eq!(overridden.weather, WeatherOverride::Rain);
        assert_eq!(overridden.firefly_count, 0);
        assert!(!overridden.framed);
        assert!(overridden.show_hud);

        // Southern hemisphere flips June into Winter automatically.
        let south_world = CampWorld::from_stats(
            &stats,
            summer,
            WorldOverrides {
                hemisphere: Hemisphere::South,
                ..WorldOverrides::default()
            },
        );
        assert_eq!(south_world.season, Season::Winter);
        assert_eq!(south_world.firefly_count, 0);

        // Special events resolve deterministically and respect enable_events toggle.
        let anniv_date = SimpleDate::new(2026, 3, 10).expect("valid");
        let mut anniv_stats = stats.clone();
        anniv_stats.account_created = Some(SimpleDate::new(2020, 3, 10).expect("valid"));
        let anniv_world =
            CampWorld::from_stats(&anniv_stats, anniv_date, WorldOverrides::default());
        assert_eq!(anniv_world.special_event, SpecialEvent::Anniversary);

        let halloween = CampWorld::from_stats(
            &stats,
            SimpleDate::new(2026, 10, 31).expect("valid"),
            WorldOverrides::default(),
        );
        assert_eq!(halloween.special_event, SpecialEvent::Halloween);

        let festive = CampWorld::from_stats(
            &stats,
            SimpleDate::new(2026, 12, 24).expect("valid"),
            WorldOverrides::default(),
        );
        assert_eq!(festive.special_event, SpecialEvent::WinterFestive);

        let new_year = CampWorld::from_stats(
            &stats,
            SimpleDate::new(2026, 1, 1).expect("valid"),
            WorldOverrides::default(),
        );
        assert_eq!(new_year.special_event, SpecialEvent::NewYear);

        let disabled = CampWorld::from_stats(
            &stats,
            SimpleDate::new(2026, 10, 31).expect("valid"),
            WorldOverrides {
                enable_events: false,
                ..WorldOverrides::default()
            },
        );
        assert_eq!(disabled.special_event, SpecialEvent::None);
    }

    #[test]
    fn camp_world_breaks_language_ties_lexicographically() {
        let mut stats = sample_stats();
        stats.languages.clear();
        stats.languages.insert("Rust".to_owned(), 10_000);
        stats.languages.insert("Go".to_owned(), 10_000);

        let date = SimpleDate::new(2026, 4, 1).expect("valid");
        let world = CampWorld::from_stats(&stats, date, WorldOverrides::default());

        assert_eq!(world.primary_language.as_deref(), Some("Go"));
        assert_eq!(world.secondary_language.as_deref(), Some("Rust"));
        assert_eq!(world.hero_class, HeroClass::SkyArtificer);
    }

    #[test]
    fn camp_world_handles_inactivity_and_eternal_thresholds() {
        let date = SimpleDate::new(2026, 10, 1).expect("valid");

        let dormant = GitHubStats {
            username: "sleeper".to_owned(),
            account_age_years: 1,
            account_created: None,
            contributions_last_year: 20,
            total_contributions: 20,
            current_streak: 0,
            longest_streak: 3,
            longest_gap_days: 45,
            days_since_last_contribution: 25,
            total_stars: 0,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: BTreeMap::new(),
        };
        let w_dormant = CampWorld::from_stats(&dormant, date, WorldOverrides::default());
        assert_eq!(w_dormant.fire_tier, FireTier::Ember);
        assert_eq!(w_dormant.camp_tier, CampTier::Bedroll);
        assert_eq!(w_dormant.veteran_tier, VeteranTier::Wayfarer);
        assert_eq!(w_dormant.aurora, AuroraLevel::None);
        assert!(w_dormant.has_mossy_log);
        assert!(w_dormant.has_memory_leaves);
        assert!(w_dormant.banked_hearth);
        assert!(w_dormant.hero_resting);
        assert!(!w_dormant.has_treasure_chest);

        let legend = GitHubStats {
            username: "elder".to_owned(),
            account_age_years: 12,
            account_created: None,
            contributions_last_year: 3_000,
            total_contributions: 15_000,
            current_streak: 35,
            longest_streak: 90,
            longest_gap_days: 4,
            days_since_last_contribution: 0,
            total_stars: 1_500,
            pr_count: 25,
            review_count: 35,
            issue_count: 10,
            languages: BTreeMap::new(),
        };
        let w_legend = CampWorld::from_stats(&legend, date, WorldOverrides::default());
        assert!(w_legend.has_quest_board);
        assert!(w_legend.has_scroll_lectern);
        assert_eq!(w_legend.fire_tier, FireTier::Eternal);
        assert_eq!(w_legend.camp_tier, CampTier::GuildPavilion);
        assert_eq!(w_legend.veteran_tier, VeteranTier::Elder);
        assert_eq!(w_legend.aurora, AuroraLevel::Vivid);
        assert_eq!(w_legend.flame_height_bonus, 4);
        assert_eq!(w_legend.ember_count, 22);
        assert!(w_legend.glowing_runes);
        assert!(w_legend.has_grand_constellation);
    }
}
