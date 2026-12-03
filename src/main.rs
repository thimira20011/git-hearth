//! Thin CLI entry point for `git-hearth`.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;

use git_hearth::model::DEFAULT_SCALE;
use git_hearth::{
    Biome, CampWorld, FormatSelection, GenerateReport, GenerateRequest, GeneratedArtifact,
    GitHubStats, HeroClass, MockPreset, OutputFormat, Season, SimpleDate, Theme, ThemeSelection,
    WorldOverrides, generate_assets, github, write_preview_html,
};

#[derive(Debug, Parser)]
#[command(
    name = "git-hearth",
    version,
    about = "Deterministic 16-bit pixel retro RPG campfire generator for GitHub Profile READMEs",
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Fetch GitHub stats (or use a mock preset) and render campfire assets.
    Generate(GenerateArgs),
    /// List built-in offline mock presets for previews and testing.
    Presets,
}

#[derive(Debug, Args)]
struct GenerateArgs {
    /// GitHub username to fetch and seed the campfire world (required unless `--mock` is set).
    #[arg(short = 'u', long = "user", value_name = "LOGIN")]
    user: Option<String>,

    /// GitHub PAT or Actions token for GraphQL contribution calendar access.
    #[arg(
        long,
        env = "GITHUB_TOKEN",
        hide_env_values = true,
        value_name = "TOKEN"
    )]
    token: Option<String>,

    /// Theme(s) to render.
    #[arg(long, value_enum, default_value_t = CliTheme::Both)]
    theme: CliTheme,

    /// Image format(s) to output.
    #[arg(long, value_enum, default_value_t = CliFormat::Both)]
    format: CliFormat,

    /// Biome selection or automatic top-language mapping.
    #[arg(long, value_enum, default_value_t = CliBiome::Auto)]
    biome: CliBiome,

    /// Season selection or automatic UTC calendar month.
    #[arg(long, value_enum, default_value_t = CliSeason::Auto)]
    season: CliSeason,

    /// Override hero class and paired companion pet.
    #[arg(long = "class", value_enum, default_value_t = CliHeroClass::Auto)]
    hero_class: CliHeroClass,

    /// Offline showcase preset bypassing GitHub API calls.
    #[arg(long, value_enum, value_name = "PRESET")]
    mock: Option<CliMockPreset>,

    /// Explicit reference date (`YYYY-MM-DD`) for deterministic CI and snapshots.
    #[arg(long, value_name = "YYYY-MM-DD")]
    date: Option<SimpleDate>,

    /// Nearest-neighbor integer upscale factor (`1..=4`; `3` = 840x312).
    #[arg(
        long,
        default_value_t = DEFAULT_SCALE,
        value_parser = clap::value_parser!(u8).range(1..=4),
        value_name = "N"
    )]
    scale: u8,

    /// Draw a subtle 3x5 retro RPG nameplate in the bottom-left corner.
    #[arg(long)]
    hud: bool,

    /// Disable the rounded transparent corner mask and 1px diorama border.
    #[arg(long = "no-frame")]
    no_frame: bool,

    /// Destination directory (created automatically if missing).
    #[arg(
        short = 'o',
        long = "output-dir",
        default_value = ".",
        value_name = "DIR"
    )]
    output_dir: PathBuf,

    /// Output filename prefix (`<prefix>-dark.gif`, etc.).
    #[arg(long, default_value = "hearth", value_name = "NAME")]
    prefix: String,

    /// Also write `<output-dir>/preview.html` showing dark and light outputs side by side.
    #[arg(long = "preview-html")]
    preview_html: bool,

    /// Write resolved `GitHubStats`, `CampWorld`, and artifact metadata as JSON.
    #[arg(long = "stats-json", value_name = "PATH")]
    stats_json: Option<PathBuf>,

    /// Print resolved world summary and encoded file sizes to `stderr`.
    #[arg(short = 'v', long)]
    verbose: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliTheme {
    Dark,
    Light,
    Both,
}

impl From<CliTheme> for ThemeSelection {
    fn from(value: CliTheme) -> Self {
        match value {
            CliTheme::Dark => Self::Dark,
            CliTheme::Light => Self::Light,
            CliTheme::Both => Self::Both,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliFormat {
    Gif,
    Png,
    Both,
}

impl From<CliFormat> for FormatSelection {
    fn from(value: CliFormat) -> Self {
        match value {
            CliFormat::Gif => Self::Gif,
            CliFormat::Png => Self::Png,
            CliFormat::Both => Self::Both,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliBiome {
    Auto,
    ForestClearing,
    PineSnow,
    AutumnWoods,
    ArcaneRuins,
    CoastalCliff,
}

impl From<CliBiome> for Option<Biome> {
    fn from(value: CliBiome) -> Self {
        match value {
            CliBiome::Auto => None,
            CliBiome::ForestClearing => Some(Biome::ForestClearing),
            CliBiome::PineSnow => Some(Biome::PineSnow),
            CliBiome::AutumnWoods => Some(Biome::AutumnWoods),
            CliBiome::ArcaneRuins => Some(Biome::ArcaneRuins),
            CliBiome::CoastalCliff => Some(Biome::CoastalCliff),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliSeason {
    Auto,
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl From<CliSeason> for Option<Season> {
    fn from(value: CliSeason) -> Self {
        match value {
            CliSeason::Auto => None,
            CliSeason::Spring => Some(Season::Spring),
            CliSeason::Summer => Some(Season::Summer),
            CliSeason::Autumn => Some(Season::Autumn),
            CliSeason::Winter => Some(Season::Winter),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliHeroClass {
    Auto,
    ForgeKnight,
    ArcaneMage,
    ShadowRanger,
    SkyArtificer,
    IronPaladin,
    GuildCleric,
    WanderingBard,
}

impl From<CliHeroClass> for Option<HeroClass> {
    fn from(value: CliHeroClass) -> Self {
        match value {
            CliHeroClass::Auto => None,
            CliHeroClass::ForgeKnight => Some(HeroClass::ForgeKnight),
            CliHeroClass::ArcaneMage => Some(HeroClass::ArcaneMage),
            CliHeroClass::ShadowRanger => Some(HeroClass::ShadowRanger),
            CliHeroClass::SkyArtificer => Some(HeroClass::SkyArtificer),
            CliHeroClass::IronPaladin => Some(HeroClass::IronPaladin),
            CliHeroClass::GuildCleric => Some(HeroClass::GuildCleric),
            CliHeroClass::WanderingBard => Some(HeroClass::WanderingBard),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliMockPreset {
    RustVeteran,
    PythonMage,
    JsRanger,
    GoArtificer,
    CppPaladin,
    JavaCleric,
    Newcomer,
    DormantBard,
    EternalLegend,
}

impl From<CliMockPreset> for MockPreset {
    fn from(value: CliMockPreset) -> Self {
        match value {
            CliMockPreset::RustVeteran => Self::RustVeteran,
            CliMockPreset::PythonMage => Self::PythonMage,
            CliMockPreset::JsRanger => Self::JsRanger,
            CliMockPreset::GoArtificer => Self::GoArtificer,
            CliMockPreset::CppPaladin => Self::CppPaladin,
            CliMockPreset::JavaCleric => Self::JavaCleric,
            CliMockPreset::Newcomer => Self::Newcomer,
            CliMockPreset::DormantBard => Self::DormantBard,
            CliMockPreset::EternalLegend => Self::EternalLegend,
        }
    }
}

#[derive(Debug, Serialize)]
struct ArtifactJson<'a> {
    theme: Theme,
    format: &'static str,
    path: String,
    bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct StatsJsonReport<'a> {
    reference_date: SimpleDate,
    stats: &'a GitHubStats,
    world: &'a CampWorld,
    artifacts: Vec<ArtifactJson<'a>>,
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Presets => {
            print_presets();
            Ok(())
        }
        Commands::Generate(args) => run_generate(args),
    }
}

fn print_presets() {
    for &preset in MockPreset::all() {
        println!("{:<16} {}", preset.slug(), preset.description());
    }
}

fn run_generate(args: GenerateArgs) -> Result<()> {
    let reference_date = args.date.unwrap_or_else(SimpleDate::today_utc);

    let stats = if let Some(preset) = args.mock {
        let user_override = args
            .user
            .as_deref()
            .map(str::trim)
            .filter(|login| !login.is_empty());
        github::mock_stats(preset.into(), user_override)
    } else {
        let Some(username) = args
            .user
            .as_deref()
            .map(str::trim)
            .filter(|login| !login.is_empty())
        else {
            bail!("either --user <LOGIN> or --mock <PRESET> must be provided");
        };
        let token = args
            .token
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        github::fetch_user_stats(username, token, reference_date)
            .with_context(|| format!("failed to fetch GitHub stats for '{username}'"))?
    };

    let request = GenerateRequest {
        stats,
        reference_date,
        overrides: WorldOverrides {
            biome: args.biome.into(),
            season: args.season.into(),
            hero_class: args.hero_class.into(),
            framed: !args.no_frame,
            show_hud: args.hud,
        },
        themes: args.theme.into(),
        formats: args.format.into(),
        scale: args.scale,
        output_dir: args.output_dir,
        prefix: args.prefix,
    };

    let report = generate_assets(&request).context("failed to generate campfire assets")?;

    let preview_path = if args.preview_html {
        let path = request.output_dir.join("preview.html");
        write_preview_html(&report, &path)
            .with_context(|| format!("failed to write preview HTML to {}", path.display()))?;
        Some(path)
    } else {
        None
    };

    if let Some(stats_path) = args.stats_json.as_deref() {
        write_stats_json(stats_path, reference_date, &request.stats, &report)
            .with_context(|| format!("failed to write stats JSON to {}", stats_path.display()))?;
    }

    if args.verbose {
        log_verbose_summary(
            &report,
            reference_date,
            preview_path.as_deref(),
            args.stats_json.as_deref(),
        );
    }

    Ok(())
}

fn write_stats_json(
    path: &Path,
    reference_date: SimpleDate,
    stats: &GitHubStats,
    report: &GenerateReport,
) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let artifacts = report.artifacts.iter().map(artifact_to_json).collect();
    let payload = StatsJsonReport {
        reference_date,
        stats,
        world: &report.world,
        artifacts,
    };

    let json = serde_json::to_string_pretty(&payload)?;
    fs::write(path, format!("{json}\n"))?;
    Ok(())
}

fn artifact_to_json(artifact: &GeneratedArtifact) -> ArtifactJson<'_> {
    let format = match artifact.format {
        OutputFormat::Gif => "gif",
        OutputFormat::Png => "png",
    };
    let filename = artifact.path.file_name().and_then(|name| name.to_str());
    ArtifactJson {
        theme: artifact.theme,
        format,
        path: artifact.path.to_string_lossy().into_owned(),
        bytes: artifact.bytes,
        filename,
    }
}

fn log_verbose_summary(
    report: &GenerateReport,
    reference_date: SimpleDate,
    preview_path: Option<&Path>,
    stats_json_path: Option<&Path>,
) {
    let world = &report.world;
    eprintln!(
        "git-hearth: @{} (seed=0x{:016x}, date={:04}-{:02}-{:02})",
        world.username, world.seed, reference_date.year, reference_date.month, reference_date.day
    );
    eprintln!(
        "  hero={} pet={} biome={} season={}",
        world.hero_class.display_name(),
        world.pet,
        world.biome,
        world.season
    );
    eprintln!(
        "  fire={} camp={} veteran={} lv={} streak={}d aurora={}",
        world.fire_tier,
        world.camp_tier,
        world.veteran_tier,
        world.rpg_level,
        world.current_streak,
        world.aurora
    );
    for artifact in &report.artifacts {
        let kb_whole = artifact.bytes / 1024;
        let kb_tenth = ((artifact.bytes % 1024) * 10) / 1024;
        eprintln!(
            "  wrote {} ({kb_whole}.{kb_tenth} KB / {} B)",
            artifact.path.display(),
            artifact.bytes
        );
    }
    if let Some(path) = preview_path {
        eprintln!("  wrote {}", path.display());
    }
    if let Some(path) = stats_json_path {
        eprintln!("  wrote {}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_presets_subcommand() {
        let cli = Cli::try_parse_from(["git-hearth", "presets"]).expect("presets parses");
        assert!(matches!(cli.command, Commands::Presets));
    }

    #[test]
    fn parses_full_generate_flags() {
        let cli = Cli::try_parse_from([
            "git-hearth",
            "generate",
            "--user",
            "octocat",
            "--theme",
            "dark",
            "--format",
            "gif",
            "--biome",
            "coastal-cliff",
            "--season",
            "winter",
            "--class",
            "forge-knight",
            "--mock",
            "rust-veteran",
            "--date",
            "2026-07-04",
            "--scale",
            "4",
            "--hud",
            "--no-frame",
            "--output-dir",
            "out",
            "--prefix",
            "camp",
            "--preview-html",
            "--stats-json",
            "out/stats.json",
            "--verbose",
        ])
        .expect("full generate command parses");

        let Commands::Generate(args) = cli.command else {
            panic!("expected generate subcommand");
        };
        assert_eq!(args.user.as_deref(), Some("octocat"));
        assert_eq!(args.theme, CliTheme::Dark);
        assert_eq!(args.format, CliFormat::Gif);
        assert_eq!(args.biome, CliBiome::CoastalCliff);
        assert_eq!(args.season, CliSeason::Winter);
        assert_eq!(args.hero_class, CliHeroClass::ForgeKnight);
        assert_eq!(args.mock, Some(CliMockPreset::RustVeteran));
        assert_eq!(
            args.date,
            Some(SimpleDate::new(2026, 7, 4).expect("valid test date"))
        );
        assert_eq!(args.scale, 4);
        assert!(args.hud);
        assert!(args.no_frame);
        assert_eq!(args.output_dir, PathBuf::from("out"));
        assert_eq!(args.prefix, "camp");
        assert!(args.preview_html);
        assert_eq!(args.stats_json, Some(PathBuf::from("out/stats.json")));
        assert!(args.verbose);
    }

    #[test]
    fn rejects_invalid_scale_flag() {
        let zero = Cli::try_parse_from([
            "git-hearth",
            "generate",
            "--mock",
            "newcomer",
            "--scale",
            "0",
        ]);
        let five = Cli::try_parse_from([
            "git-hearth",
            "generate",
            "--mock",
            "newcomer",
            "--scale",
            "5",
        ]);
        assert!(zero.is_err());
        assert!(five.is_err());
    }
}
