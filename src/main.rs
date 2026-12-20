//! Thin CLI entry point for `git-hearth`.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

use git_hearth::model::DEFAULT_SCALE;
use git_hearth::{
    Biome, CampWorld, ColorPalette, FormatSelection, GenerateReport, GenerateRequest,
    GeneratedArtifact, GitHubStats, Hemisphere, HeroClass, MockPreset, PetKind, Season, SimpleDate,
    Theme, ThemeSelection, WeatherOverride, WorldOverrides, generate_assets, github,
    write_gallery_html, write_preview_html,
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
    Generate(Box<GenerateArgs>),
    /// Render all 9 built-in presets plus a combined Dark/Light `gallery.html` sheet.
    Gallery(GalleryArgs),
    /// List built-in offline mock presets for previews and testing.
    Presets,
}

#[derive(Debug, Args)]
struct GalleryArgs {
    /// Destination directory where all preset assets and `gallery.html` are written.
    #[arg(
        short = 'o',
        long = "output-dir",
        default_value = "gallery",
        value_name = "DIR"
    )]
    output_dir: PathBuf,

    /// Theme(s) to render for each preset.
    #[arg(long, value_enum, default_value_t = CliTheme::Both)]
    theme: CliTheme,

    /// Image format(s) to render for each preset.
    #[arg(long, value_enum, default_value_t = CliFormat::Gif)]
    format: CliFormat,

    /// Explicit reference date (`YYYY-MM-DD`) for deterministic gallery snapshots.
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

    /// Draw the 3x5 retro RPG nameplate on every gallery card.
    #[arg(long)]
    hud: bool,

    /// Color-scheme palette preset harmonized over every gallery card.
    #[arg(long, value_enum, default_value_t = CliPalette::Default)]
    palette: CliPalette,

    /// Atmospheric weather override applied to every gallery card.
    #[arg(long, value_enum, default_value_t = CliWeather::Auto)]
    weather: CliWeather,

    /// Disable the rounded transparent corner mask and 1px diorama border.
    #[arg(long = "no-frame")]
    no_frame: bool,

    /// Disable deterministic seasonal and GitHub-anniversary Easter eggs.
    #[arg(long = "no-events")]
    no_events: bool,

    /// Print per-preset asset sizes to `stderr`.
    #[arg(short = 'v', long)]
    verbose: bool,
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

    /// Custom GitHub GraphQL API endpoint (for GitHub Enterprise Server).
    #[arg(long = "api-url", env = "GITHUB_GRAPHQL_URL", value_name = "URL")]
    api_url: Option<String>,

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

    /// Geographic hemisphere used when `--season auto` derives calendar season.
    #[arg(long, value_enum, default_value_t = CliHemisphere::North)]
    hemisphere: CliHemisphere,

    /// Override hero class (and its default companion pet unless `--pet` is also set).
    #[arg(long = "class", value_enum, default_value_t = CliHeroClass::Auto)]
    hero_class: CliHeroClass,

    /// Override companion pet independently of hero class.
    #[arg(long, value_enum, default_value_t = CliPet::Auto)]
    pet: CliPet,

    /// Optional README color-scheme palette preset.
    #[arg(long, value_enum, default_value_t = CliPalette::Default)]
    palette: CliPalette,

    /// Optional atmospheric weather override (`auto`, `clear`, `rain`, `mist`, `meteor`).
    #[arg(long, value_enum, default_value_t = CliWeather::Auto)]
    weather: CliWeather,

    /// Blend languages from contributed organization and external repositories (GraphQL only).
    #[arg(long = "include-org-repos")]
    include_org_repos: bool,

    /// Offline showcase preset bypassing GitHub API calls.
    #[arg(long, value_enum, value_name = "PRESET")]
    mock: Option<CliMockPreset>,

    /// Load previously exported `--stats-json` (or raw `GitHubStats`) offline without API calls.
    #[arg(long = "from-stats-json", value_name = "PATH", conflicts_with = "mock")]
    from_stats_json: Option<PathBuf>,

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

    /// Custom text for the 3x5 retro RPG nameplate (implies `--hud`).
    #[arg(long = "hud-text", value_name = "TEXT")]
    hud_text: Option<String>,

    /// Disable the rounded transparent corner mask and 1px diorama border.
    #[arg(long = "no-frame")]
    no_frame: bool,

    /// Disable deterministic seasonal and GitHub-anniversary Easter eggs.
    #[arg(long = "no-events")]
    no_events: bool,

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
    Apng,
    Both,
    All,
}

impl From<CliFormat> for FormatSelection {
    fn from(value: CliFormat) -> Self {
        match value {
            CliFormat::Gif => Self::Gif,
            CliFormat::Png => Self::Png,
            CliFormat::Apng => Self::Apng,
            CliFormat::Both => Self::Both,
            CliFormat::All => Self::All,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliPalette {
    Default,
    CatppuccinMocha,
    TokyoNight,
    Dracula,
    Gruvbox,
    Nord,
}

impl From<CliPalette> for ColorPalette {
    fn from(value: CliPalette) -> Self {
        match value {
            CliPalette::Default => Self::Default,
            CliPalette::CatppuccinMocha => Self::CatppuccinMocha,
            CliPalette::TokyoNight => Self::TokyoNight,
            CliPalette::Dracula => Self::Dracula,
            CliPalette::Gruvbox => Self::Gruvbox,
            CliPalette::Nord => Self::Nord,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliWeather {
    Auto,
    Clear,
    Rain,
    Mist,
    Meteor,
}

impl From<CliWeather> for WeatherOverride {
    fn from(value: CliWeather) -> Self {
        match value {
            CliWeather::Auto => Self::Auto,
            CliWeather::Clear => Self::Clear,
            CliWeather::Rain => Self::Rain,
            CliWeather::Mist => Self::Mist,
            CliWeather::Meteor => Self::Meteor,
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
enum CliHemisphere {
    North,
    South,
}

impl From<CliHemisphere> for Hemisphere {
    fn from(value: CliHemisphere) -> Self {
        match value {
            CliHemisphere::North => Self::North,
            CliHemisphere::South => Self::South,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliPet {
    Auto,
    FerrisCrab,
    Owl,
    Fox,
    Gopher,
    Wolf,
    Falcon,
    CampCat,
}

impl From<CliPet> for Option<PetKind> {
    fn from(value: CliPet) -> Self {
        match value {
            CliPet::Auto => None,
            CliPet::FerrisCrab => Some(PetKind::FerrisCrab),
            CliPet::Owl => Some(PetKind::Owl),
            CliPet::Fox => Some(PetKind::Fox),
            CliPet::Gopher => Some(PetKind::Gopher),
            CliPet::Wolf => Some(PetKind::Wolf),
            CliPet::Falcon => Some(PetKind::Falcon),
            CliPet::CampCat => Some(PetKind::CampCat),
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
        Commands::Generate(args) => run_generate(*args),
        Commands::Gallery(args) => run_gallery(&args),
    }
}

fn run_gallery(args: &GalleryArgs) -> Result<()> {
    let reference_date = args.date.unwrap_or_else(SimpleDate::today_utc);
    let themes: ThemeSelection = args.theme.into();
    let formats: FormatSelection = args.format.into();
    let palette: ColorPalette = args.palette.into();
    let weather: WeatherOverride = args.weather.into();

    fs::create_dir_all(&args.output_dir).with_context(|| {
        format!(
            "failed to create gallery output directory {}",
            args.output_dir.display()
        )
    })?;

    let presets = MockPreset::all();
    let results: Vec<Result<(&'static str, GenerateReport)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = presets
            .iter()
            .map(|&preset| {
                let output_dir = args.output_dir.clone();
                let scale = args.scale;
                let framed = !args.no_frame;
                let show_hud = args.hud;
                let enable_events = !args.no_events;
                scope.spawn(move || {
                    let stats = github::mock_stats(preset, None);
                    let request = GenerateRequest {
                        stats,
                        reference_date,
                        overrides: WorldOverrides {
                            palette,
                            weather,
                            framed,
                            show_hud,
                            enable_events,
                            ..WorldOverrides::default()
                        },
                        hud_text: None,
                        themes,
                        formats,
                        scale,
                        output_dir,
                        prefix: preset.slug().to_owned(),
                    };
                    let report = generate_assets(&request).with_context(|| {
                        format!("failed to render gallery preset '{}'", preset.slug())
                    })?;
                    Ok((preset.slug(), report))
                })
            })
            .collect();

        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("gallery rendering worker panicked")))
            })
            .collect()
    });

    let mut rendered: Vec<(&'static str, GenerateReport)> = Vec::with_capacity(presets.len());
    for item in results {
        let (slug, report) = item?;
        if args.verbose {
            log_verbose_summary(&report, reference_date, None, None);
        }
        rendered.push((slug, report));
    }

    let entries: Vec<(&str, &GenerateReport)> = rendered
        .iter()
        .map(|(slug, report)| (*slug, report))
        .collect();
    let gallery_path = args.output_dir.join("gallery.html");
    write_gallery_html(&entries, &gallery_path)
        .with_context(|| format!("failed to write gallery HTML to {}", gallery_path.display()))?;
    if args.verbose {
        eprintln!("  wrote {}", gallery_path.display());
    }
    Ok(())
}

fn print_presets() {
    for &preset in MockPreset::all() {
        println!("{:<16} {}", preset.slug(), preset.description());
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum StatsJsonInput {
    Report {
        #[serde(default)]
        reference_date: Option<SimpleDate>,
        stats: GitHubStats,
    },
    Raw(GitHubStats),
}

fn load_stats_from_json(path: &Path) -> Result<(GitHubStats, Option<SimpleDate>)> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read stats JSON from {}", path.display()))?;
    let parsed: StatsJsonInput = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse stats JSON from {}", path.display()))?;
    match parsed {
        StatsJsonInput::Report {
            reference_date,
            stats,
        } => Ok((stats, reference_date)),
        StatsJsonInput::Raw(stats) => Ok((stats, None)),
    }
}

fn run_generate(args: GenerateArgs) -> Result<()> {
    let user_override = args
        .user
        .as_deref()
        .map(str::trim)
        .filter(|login| !login.is_empty());

    let (stats, reference_date) = if let Some(preset) = args.mock {
        let reference_date = args.date.unwrap_or_else(SimpleDate::today_utc);
        (
            github::mock_stats(preset.into(), user_override),
            reference_date,
        )
    } else if let Some(stats_path) = args.from_stats_json.as_deref() {
        let (mut stats, file_date) = load_stats_from_json(stats_path)?;
        if let Some(name) = user_override {
            name.clone_into(&mut stats.username);
        }
        let reference_date = args
            .date
            .or(file_date)
            .unwrap_or_else(SimpleDate::today_utc);
        (stats, reference_date)
    } else {
        let Some(username) = user_override else {
            bail!(
                "one of --user <LOGIN>, --mock <PRESET>, or --from-stats-json <PATH> must be provided"
            );
        };
        let reference_date = args.date.unwrap_or_else(SimpleDate::today_utc);
        let token = args
            .token
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if token.is_none() {
            eprintln!(
                "notice: no --token / GITHUB_TOKEN provided; using public REST fallback (estimated stats — set GITHUB_TOKEN for full GraphQL contribution history)"
            );
        }
        let stats = github::fetch_user_stats_with_options(
            username,
            token,
            github::FetchOptions {
                graphql_endpoint: args.api_url.as_deref(),
                include_org_repos: args.include_org_repos,
            },
            reference_date,
        )
        .with_context(|| format!("failed to fetch GitHub stats for '{username}'"))?;
        (stats, reference_date)
    };

    let request = GenerateRequest {
        stats,
        reference_date,
        overrides: WorldOverrides {
            biome: args.biome.into(),
            season: args.season.into(),
            hemisphere: args.hemisphere.into(),
            hero_class: args.hero_class.into(),
            pet: args.pet.into(),
            palette: args.palette.into(),
            weather: args.weather.into(),
            framed: !args.no_frame,
            show_hud: args.hud,
            enable_events: !args.no_events,
        },
        hud_text: args.hud_text,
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
    let format = artifact.format.as_str();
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

        let gallery = Cli::try_parse_from([
            "git-hearth",
            "gallery",
            "--output-dir",
            "out-gal",
            "--date",
            "2026-06-15",
            "--scale",
            "2",
            "--hud",
        ])
        .expect("gallery parses");
        assert!(matches!(gallery.command, Commands::Gallery(_)));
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
            "all",
            "--biome",
            "coastal-cliff",
            "--season",
            "winter",
            "--hemisphere",
            "south",
            "--class",
            "forge-knight",
            "--pet",
            "camp-cat",
            "--palette",
            "tokyo-night",
            "--weather",
            "rain",
            "--include-org-repos",
            "--mock",
            "rust-veteran",
            "--api-url",
            "https://ghe.example.com/api/graphql",
            "--date",
            "2026-07-04",
            "--scale",
            "4",
            "--hud",
            "--hud-text",
            "@OCTOCAT",
            "--no-frame",
            "--no-events",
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
        assert_eq!(args.format, CliFormat::All);
        assert_eq!(args.biome, CliBiome::CoastalCliff);
        assert_eq!(args.season, CliSeason::Winter);
        assert_eq!(args.hemisphere, CliHemisphere::South);
        assert_eq!(args.hero_class, CliHeroClass::ForgeKnight);
        assert_eq!(args.pet, CliPet::CampCat);
        assert_eq!(args.palette, CliPalette::TokyoNight);
        assert_eq!(args.weather, CliWeather::Rain);
        assert!(args.include_org_repos);
        assert_eq!(args.mock, Some(CliMockPreset::RustVeteran));
        assert_eq!(
            args.api_url.as_deref(),
            Some("https://ghe.example.com/api/graphql")
        );
        assert_eq!(
            args.date,
            Some(SimpleDate::new(2026, 7, 4).expect("valid test date"))
        );
        assert_eq!(args.scale, 4);
        assert!(args.hud);
        assert_eq!(args.hud_text.as_deref(), Some("@OCTOCAT"));
        assert!(args.no_frame);
        assert!(args.no_events);
        assert_eq!(args.output_dir, PathBuf::from("out"));
        assert_eq!(args.prefix, "camp");
        assert!(args.preview_html);
        assert_eq!(args.stats_json, Some(PathBuf::from("out/stats.json")));
        assert!(args.verbose);
    }

    #[test]
    fn parses_from_stats_json_flag_and_rejects_mock_conflict() {
        let ok = Cli::try_parse_from([
            "git-hearth",
            "generate",
            "--from-stats-json",
            "hearth/stats.json",
        ]);
        assert!(ok.is_ok());

        let conflict = Cli::try_parse_from([
            "git-hearth",
            "generate",
            "--mock",
            "newcomer",
            "--from-stats-json",
            "hearth/stats.json",
        ]);
        assert!(conflict.is_err());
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
