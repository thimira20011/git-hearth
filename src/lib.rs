//! `git-hearth` — Deterministic 16-bit Pixel Retro RPG Campfire generator for GitHub Profile READMEs.
//!
//! Renders a panoramic `280x104` native (`840x312` at `3x` default scale) seamlessly looping
//! 24-frame campfire header banner tuned for GitHub Dark (`#0d1117`) and GitHub Light (`#ffffff`).

#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

pub mod canvas;
pub mod encode;
pub mod error;
pub mod github;
pub mod languages;
pub mod model;
pub mod palette;
pub mod rng;
pub mod scene;
pub mod sprites;

#[doc(inline)]
pub use error::{HearthError, OutputFormat, Result};
#[doc(inline)]
pub use model::{
    AuroraLevel, Biome, CampTier, CampWorld, ColorPalette, FireTier, GitHubStats, Hemisphere,
    HeroClass, MockPreset, PetKind, Season, SimpleDate, SpecialEvent, Theme, VeteranTier,
    WeatherOverride, WorldOverrides,
};

/// Theme selection mode for high-level batch generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeSelection {
    /// Render only the dark starry-night theme (`#0d1117`).
    Dark,
    /// Render only the light golden-dawn theme (`#ffffff`).
    Light,
    /// Render both dark and light themes.
    Both,
}

impl ThemeSelection {
    /// Returns the concrete [`Theme`] list selected by this mode in deterministic order.
    #[must_use]
    pub const fn themes(self) -> &'static [Theme] {
        match self {
            Self::Dark => &[Theme::Dark],
            Self::Light => &[Theme::Light],
            Self::Both => &[Theme::Dark, Theme::Light],
        }
    }
}

/// Format selection mode for high-level batch generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatSelection {
    /// Render only animated `GIF89a` outputs.
    Gif,
    /// Render only static `PNG` hero frames.
    Png,
    /// Render only lossless animated `APNG` outputs.
    Apng,
    /// Render both animated `GIF89a` and static `PNG` outputs.
    Both,
    /// Render animated `GIF89a`, static `PNG`, and lossless animated `APNG` outputs.
    All,
}

impl FormatSelection {
    /// Returns `true` if animated `GIF89a` output is requested.
    #[must_use]
    pub const fn includes_gif(self) -> bool {
        matches!(self, Self::Gif | Self::Both | Self::All)
    }

    /// Returns `true` if static `PNG` output is requested.
    #[must_use]
    pub const fn includes_png(self) -> bool {
        matches!(self, Self::Png | Self::Both | Self::All)
    }

    /// Returns `true` if lossless animated `APNG` output is requested.
    #[must_use]
    pub const fn includes_apng(self) -> bool {
        matches!(self, Self::Apng | Self::All)
    }
}

/// End-to-end generation request consumed by [`generate_assets`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateRequest {
    /// Normalized GitHub profile metrics (live or mock).
    pub stats: GitHubStats,
    /// Explicit UTC calendar date used for deterministic season and age calculations.
    pub reference_date: SimpleDate,
    /// Optional manual biome, season, class, pet, frame, events, and HUD overrides.
    pub overrides: WorldOverrides,
    /// Optional custom HUD label (automatically enables HUD display when `Some` and non-empty).
    pub hud_text: Option<String>,
    /// Theme(s) to render.
    pub themes: ThemeSelection,
    /// Image format(s) to render.
    pub formats: FormatSelection,
    /// Nearest-neighbor integer upscale factor (`1..=4`; default `3` = `840x312`).
    pub scale: u8,
    /// Destination directory where generated files are written.
    pub output_dir: PathBuf,
    /// Filename prefix (`<prefix>-dark.gif`, `<prefix>-light.png`, etc.).
    pub prefix: String,
}

/// Metadata for a single generated output file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedArtifact {
    /// Theme used for this asset.
    pub theme: Theme,
    /// Image format written to disk.
    pub format: OutputFormat,
    /// Output filesystem path.
    pub path: PathBuf,
    /// Number of encoded bytes written.
    pub bytes: u64,
}

/// Summary returned by [`generate_assets`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateReport {
    /// Fully resolved deterministic [`CampWorld`] blueprint.
    pub world: CampWorld,
    /// Metadata for every rendered file written to disk.
    pub artifacts: Vec<GeneratedArtifact>,
}

/// Resolves [`CampWorld`], renders requested themes/formats, and writes all assets to disk.
///
/// # Errors
///
/// Returns an error if:
/// - `request.scale` is outside `1..=4` or `request.prefix` is empty/unsafe ([`HearthError::InvalidInput`])
/// - Output directories or files cannot be created or written ([`HearthError::Io`])
/// - `GIF89a` or `PNG` encoding fails ([`HearthError::Encode`])
pub fn generate_assets(request: &GenerateRequest) -> Result<GenerateReport> {
    if !(1..=4).contains(&request.scale) {
        return Err(HearthError::InvalidInput {
            field: "scale",
            reason: format!("must be between 1 and 4, got {}", request.scale),
        });
    }

    validate_prefix(&request.prefix)?;
    fs::create_dir_all(&request.output_dir)?;

    let world = CampWorld::from_stats(&request.stats, request.reference_date, request.overrides)
        .with_hud_text(request.hud_text.clone());
    let themes = request.themes.themes();
    let format_count = usize::from(request.formats.includes_gif())
        + usize::from(request.formats.includes_png())
        + usize::from(request.formats.includes_apng());
    let mut artifacts = Vec::with_capacity(themes.len() * format_count);

    #[cfg(not(target_arch = "wasm32"))]
    let theme_results: Vec<Result<Vec<GeneratedArtifact>>> = if themes.len() > 1 {
        std::thread::scope(|scope| {
            let handles: Vec<_> = themes
                .iter()
                .map(|&theme| {
                    let world_ref = &world;
                    scope.spawn(move || render_theme_artifacts(world_ref, request, theme))
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    handle.join().unwrap_or_else(|_| {
                        Err(HearthError::Encode {
                            format: OutputFormat::Gif,
                            message: String::from("theme rendering worker thread panicked"),
                        })
                    })
                })
                .collect()
        })
    } else {
        themes
            .iter()
            .map(|&theme| render_theme_artifacts(&world, request, theme))
            .collect()
    };

    #[cfg(target_arch = "wasm32")]
    let theme_results: Vec<Result<Vec<GeneratedArtifact>>> = themes
        .iter()
        .map(|&theme| render_theme_artifacts(&world, request, theme))
        .collect();

    for result in theme_results {
        artifacts.extend(result?);
    }

    Ok(GenerateReport { world, artifacts })
}

fn render_theme_artifacts(
    world: &CampWorld,
    request: &GenerateRequest,
    theme: Theme,
) -> Result<Vec<GeneratedArtifact>> {
    let theme_slug = match theme {
        Theme::Dark => "dark",
        Theme::Light => "light",
    };
    let mut artifacts = Vec::with_capacity(3);
    let need_animation = request.formats.includes_gif() || request.formats.includes_apng();

    if need_animation {
        let frames = scene::render_animation(world, theme);
        if request.formats.includes_gif() {
            let gif_path = request
                .output_dir
                .join(format!("{}-{theme_slug}.gif", request.prefix));
            let gif_bytes =
                encode::write_gif_file(&frames, request.scale, model::FRAME_DELAY_CS, &gif_path)?;
            artifacts.push(GeneratedArtifact {
                theme,
                format: OutputFormat::Gif,
                path: gif_path,
                bytes: gif_bytes,
            });
        }
        if request.formats.includes_png() {
            let hero_frame = frames.get(model::STATIC_HERO_FRAME);
            let png_path = request
                .output_dir
                .join(format!("{}-{theme_slug}.png", request.prefix));
            let png_bytes = if let Some(canvas) = hero_frame {
                encode::write_png_file(canvas, request.scale, &png_path)?
            } else {
                let canvas = scene::render_static(world, theme);
                encode::write_png_file(&canvas, request.scale, &png_path)?
            };
            artifacts.push(GeneratedArtifact {
                theme,
                format: OutputFormat::Png,
                path: png_path,
                bytes: png_bytes,
            });
        }
        if request.formats.includes_apng() {
            let apng_path = request
                .output_dir
                .join(format!("{}-{theme_slug}.apng", request.prefix));
            let apng_bytes =
                encode::write_apng_file(&frames, request.scale, model::FRAME_DELAY_CS, &apng_path)?;
            artifacts.push(GeneratedArtifact {
                theme,
                format: OutputFormat::Apng,
                path: apng_path,
                bytes: apng_bytes,
            });
        }
    } else if request.formats.includes_png() {
        let canvas = scene::render_static(world, theme);
        let png_path = request
            .output_dir
            .join(format!("{}-{theme_slug}.png", request.prefix));
        let png_bytes = encode::write_png_file(&canvas, request.scale, &png_path)?;
        artifacts.push(GeneratedArtifact {
            theme,
            format: OutputFormat::Png,
            path: png_path,
            bytes: png_bytes,
        });
    }

    Ok(artifacts)
}

/// Writes a standalone, zero-JavaScript `preview.html` showcasing the panoramic `280x104`
/// (`840x312` at `3x`) dark (`#0d1117`) and light (`#ffffff`) header banners.
///
/// Relative `<img src>` paths are computed from `output_path`'s parent directory when possible,
/// falling back to each artifact's filename.
///
/// # Errors
///
/// Returns [`HearthError::Io`] if creating parent directories or writing the HTML file fails.
pub fn write_preview_html(report: &GenerateReport, output_path: &Path) -> Result<u64> {
    if let Some(parent) = output_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let base_dir = output_path.parent();
    let html = render_preview_html(report, base_dir);
    fs::write(output_path, html.as_bytes())?;
    Ok(html.len() as u64)
}

/// Writes a standalone, zero-JavaScript `gallery.html` comparing multiple presets side-by-side
/// on GitHub Dark (`#0d1117`) and GitHub Light (`#ffffff`) backgrounds.
///
/// # Errors
///
/// Returns [`HearthError::Io`] if creating parent directories or writing the HTML file fails.
pub fn write_gallery_html(entries: &[(&str, &GenerateReport)], output_path: &Path) -> Result<u64> {
    if let Some(parent) = output_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let base_dir = output_path.parent();
    let mut html = String::with_capacity(8192);
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("  <meta charset=\"utf-8\" />\n");
    html.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n");
    html.push_str("  <title>git-hearth showcase gallery</title>\n");
    html.push_str("  <style>\n");
    html.push_str(PREVIEW_CSS);
    html.push_str("    .preset-section { max-width: 900px; margin: 0 auto 28px; display: flex; flex-direction: column; gap: 12px; }\n");
    html.push_str("    .preset-section h2 { margin: 0; font-size: 17px; }\n");
    html.push_str("  </style>\n</head>\n<body>\n");
    html.push_str("  <header>\n");
    html.push_str("    <h1>git-hearth showcase gallery</h1>\n");
    let _ = writeln!(
        html,
        "    <div class=\"meta\"><span class=\"pill\">{} presets</span></div>",
        entries.len()
    );
    html.push_str("  </header>\n  <main>\n");

    for &(label, report) in entries {
        let world = &report.world;
        let escaped_label = escape_html(label);
        let escaped_class = escape_html(world.hero_class.display_name());
        html.push_str("    <section class=\"preset-section\">\n");
        let _ = writeln!(html, "      <h2>{escaped_label}</h2>");
        html.push_str("      <div class=\"meta\">\n");
        let _ = writeln!(html, "        <span class=\"pill\">{escaped_class}</span>");
        let _ = writeln!(
            html,
            "        <span class=\"pill\">Pet: {}</span>",
            world.pet
        );
        let _ = writeln!(
            html,
            "        <span class=\"pill\">Biome: {}</span>",
            world.biome
        );
        let _ = writeln!(
            html,
            "        <span class=\"pill\">Season: {}</span>",
            world.season
        );
        let _ = writeln!(
            html,
            "        <span class=\"pill\">Fire: {}</span>",
            world.fire_tier
        );
        let _ = writeln!(
            html,
            "        <span class=\"pill\">Lv.{}</span>",
            world.rpg_level
        );
        html.push_str("      </div>\n");
        write_theme_panel(
            &mut html,
            "GitHub Dark (#0d1117)",
            "panel-dark",
            Theme::Dark,
            &report.artifacts,
            base_dir,
        );
        write_theme_panel(
            &mut html,
            "GitHub Light (#ffffff)",
            "panel-light",
            Theme::Light,
            &report.artifacts,
            base_dir,
        );
        html.push_str("    </section>\n");
    }

    html.push_str("  </main>\n</body>\n</html>\n");
    fs::write(output_path, html.as_bytes())?;
    Ok(html.len() as u64)
}

fn validate_prefix(prefix: &str) -> Result<()> {
    if prefix.is_empty() {
        return Err(HearthError::InvalidInput {
            field: "prefix",
            reason: "must not be empty".to_owned(),
        });
    }
    if prefix == "."
        || prefix == ".."
        || prefix.contains('/')
        || prefix.contains('\\')
        || prefix.contains('\0')
    {
        return Err(HearthError::InvalidInput {
            field: "prefix",
            reason: "must be a single filename prefix without path separators".to_owned(),
        });
    }
    Ok(())
}

const PREVIEW_CSS: &str = "\
    :root { font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; }\n\
    body { margin: 0; padding: 24px; background: #161b22; color: #e6edf3; }\n\
    header { max-width: 900px; margin: 0 auto 20px; }\n\
    h1 { margin: 0 0 8px; font-size: 20px; }\n\
    .meta { display: flex; flex-wrap: wrap; gap: 8px; font-size: 13px; }\n\
    .pill { background: #21262d; border: 1px solid #30363d; border-radius: 999px; padding: 3px 10px; }\n\
    .grid { max-width: 900px; margin: 0 auto; display: flex; flex-direction: column; gap: 20px; }\n\
    .panel { border-radius: 12px; padding: 20px; display: flex; flex-direction: column; gap: 16px; }\n\
    .panel-dark { background: #0d1117; color: #e6edf3; border: 1px solid #30363d; }\n\
    .panel-light { background: #ffffff; color: #1f2328; border: 1px solid #d0d7de; }\n\
    .panel h2 { margin: 0; font-size: 15px; display: flex; justify-content: space-between; }\n\
    .card { margin: 0; width: 100%; display: flex; flex-direction: column; align-items: center; gap: 8px; }\n\
    .card img { image-rendering: pixelated; width: 100%; max-width: 860px; height: auto; display: block; }\n\
    .caption { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; opacity: 0.8; }\n\
    .empty { font-size: 13px; opacity: 0.7; padding: 24px 0; text-align: center; }\n";

fn render_preview_html(report: &GenerateReport, base_dir: Option<&Path>) -> String {
    let world = &report.world;
    let escaped_user = escape_html(&world.username);
    let escaped_class = escape_html(world.hero_class.display_name());

    let mut html = String::with_capacity(4096);
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("  <meta charset=\"utf-8\" />\n");
    html.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n");
    let _ = writeln!(
        html,
        "  <title>git-hearth preview — @{escaped_user}</title>"
    );
    html.push_str("  <style>\n");
    html.push_str(PREVIEW_CSS);
    html.push_str("  </style>\n</head>\n<body>\n");

    html.push_str("  <header>\n");
    let _ = writeln!(
        html,
        "    <h1>git-hearth preview &middot; @{escaped_user}</h1>"
    );
    html.push_str("    <div class=\"meta\">\n");
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Class: {escaped_class}</span>"
    );
    let _ = writeln!(html, "      <span class=\"pill\">Pet: {}</span>", world.pet);
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Biome: {}</span>",
        world.biome
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Season: {}</span>",
        world.season
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Fire: {}</span>",
        world.fire_tier
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Camp: {}</span>",
        world.camp_tier
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Veteran: {}</span>",
        world.veteran_tier
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Lv.{}</span>",
        world.rpg_level
    );
    let _ = writeln!(
        html,
        "      <span class=\"pill\">Streak: {}d</span>",
        world.current_streak
    );
    html.push_str("    </div>\n  </header>\n");

    html.push_str("  <main class=\"grid\">\n");
    write_theme_panel(
        &mut html,
        "GitHub Dark (#0d1117)",
        "panel-dark",
        Theme::Dark,
        &report.artifacts,
        base_dir,
    );
    write_theme_panel(
        &mut html,
        "GitHub Light (#ffffff)",
        "panel-light",
        Theme::Light,
        &report.artifacts,
        base_dir,
    );
    html.push_str("  </main>\n</body>\n</html>\n");
    html
}

fn write_theme_panel(
    html: &mut String,
    title: &str,
    css_class: &str,
    theme: Theme,
    artifacts: &[GeneratedArtifact],
    base_dir: Option<&Path>,
) {
    let _ = writeln!(html, "    <section class=\"panel {css_class}\">");
    let _ = writeln!(html, "      <h2>{title}</h2>");

    let mut found_any = false;
    for artifact in artifacts {
        if artifact.theme != theme {
            continue;
        }
        found_any = true;
        let rel = relative_asset_src(&artifact.path, base_dir);
        let escaped_rel = escape_html(&rel);
        let format_label = match artifact.format {
            OutputFormat::Gif => "GIF89a",
            OutputFormat::Png => "PNG",
            OutputFormat::Apng => "APNG",
        };
        let size_label = format_byte_size(artifact.bytes);

        html.push_str("      <figure class=\"card\">\n");
        let _ = writeln!(
            html,
            "        <img src=\"{escaped_rel}\" alt=\"{escaped_rel}\" />"
        );
        let _ = writeln!(
            html,
            "        <figcaption class=\"caption\">{escaped_rel} &middot; {format_label} &middot; {size_label}</figcaption>"
        );
        html.push_str("      </figure>\n");
    }

    if !found_any {
        html.push_str("      <p class=\"empty\">Not generated in this run.</p>\n");
    }

    html.push_str("    </section>\n");
}

fn relative_asset_src(artifact_path: &Path, base_dir: Option<&Path>) -> String {
    if let Some(stripped) = base_dir.and_then(|dir| artifact_path.strip_prefix(dir).ok()) {
        return stripped.to_string_lossy().replace('\\', "/");
    }
    artifact_path.file_name().map_or_else(
        || artifact_path.to_string_lossy().replace('\\', "/"),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn format_byte_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else {
        let kb_whole = bytes / 1024;
        let kb_tenth = ((bytes % 1024) * 10) / 1024;
        format!("{kb_whole}.{kb_tenth} KB ({bytes} B)")
    }
}

fn escape_html(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

// Compile-time Send + Sync guard (api-types-send):
const fn assert_send_sync<T: Send + Sync>() {}
const _: () = {
    assert_send_sync::<HearthError>();
    assert_send_sync::<GitHubStats>();
    assert_send_sync::<CampWorld>();
    assert_send_sync::<GenerateRequest>();
    assert_send_sync::<GeneratedArtifact>();
    assert_send_sync::<GenerateReport>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_and_format_selection_helpers_match_variants() {
        assert_eq!(ThemeSelection::Dark.themes(), &[Theme::Dark]);
        assert_eq!(ThemeSelection::Light.themes(), &[Theme::Light]);
        assert_eq!(ThemeSelection::Both.themes(), &[Theme::Dark, Theme::Light]);

        assert!(FormatSelection::Gif.includes_gif());
        assert!(!FormatSelection::Gif.includes_png());
        assert!(!FormatSelection::Gif.includes_apng());
        assert!(!FormatSelection::Png.includes_gif());
        assert!(FormatSelection::Png.includes_png());
        assert!(!FormatSelection::Png.includes_apng());
        assert!(!FormatSelection::Apng.includes_gif());
        assert!(!FormatSelection::Apng.includes_png());
        assert!(FormatSelection::Apng.includes_apng());
        assert!(FormatSelection::Both.includes_gif());
        assert!(FormatSelection::Both.includes_png());
        assert!(!FormatSelection::Both.includes_apng());
        assert!(FormatSelection::All.includes_gif());
        assert!(FormatSelection::All.includes_png());
        assert!(FormatSelection::All.includes_apng());
    }

    #[test]
    fn validate_prefix_rejects_empty_and_path_traversal() {
        assert!(validate_prefix("hearth").is_ok());
        assert!(validate_prefix("my-camp_2026").is_ok());
        assert!(matches!(
            validate_prefix(""),
            Err(HearthError::InvalidInput {
                field: "prefix",
                ..
            })
        ));
        assert!(matches!(
            validate_prefix("../escape"),
            Err(HearthError::InvalidInput {
                field: "prefix",
                ..
            })
        ));
        assert!(matches!(
            validate_prefix("nested/name"),
            Err(HearthError::InvalidInput {
                field: "prefix",
                ..
            })
        ));
        assert!(matches!(
            validate_prefix("nested\\name"),
            Err(HearthError::InvalidInput {
                field: "prefix",
                ..
            })
        ));
    }

    #[test]
    fn generate_assets_rejects_out_of_range_scale() {
        let stats = github::mock_stats(MockPreset::Newcomer, None);
        let date = SimpleDate::new(2026, 6, 15).expect("valid static test date");
        let req = GenerateRequest {
            stats,
            reference_date: date,
            overrides: WorldOverrides::default(),
            hud_text: None,
            themes: ThemeSelection::Dark,
            formats: FormatSelection::Png,
            scale: 5,
            output_dir: PathBuf::from("."),
            prefix: "hearth".to_owned(),
        };

        assert!(matches!(
            generate_assets(&req),
            Err(HearthError::InvalidInput { field: "scale", .. })
        ));
    }

    #[test]
    fn escape_html_neutralizes_special_characters() {
        assert_eq!(
            escape_html("<script>\"a\" & 'b'</script>"),
            "&lt;script&gt;&quot;a&quot; &amp; &#39;b&#39;&lt;/script&gt;"
        );
    }

    #[test]
    fn preview_css_styles_widescreen_pixelated_banners() {
        assert!(PREVIEW_CSS.contains("max-width: 860px"));
        assert!(PREVIEW_CSS.contains("width: 100%"));
        assert!(PREVIEW_CSS.contains("image-rendering: pixelated"));
    }
}
