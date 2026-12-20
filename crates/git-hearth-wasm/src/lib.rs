//! WebAssembly bindings exposing `git-hearth` rendering and GIF/PNG encoding to the browser playground.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use git_hearth::encode::{encode_apng, encode_gif, encode_png};
use git_hearth::github::{mock_stats, parse_rest_fallback};
use git_hearth::model::{
    Biome, CampWorld, ColorPalette, DEFAULT_SCALE, FRAME_DELAY_CS, GitHubStats, Hemisphere,
    HeroClass, MockPreset, PetKind, Season, SimpleDate, Theme, WeatherOverride, WorldOverrides,
};
use git_hearth::scene::{render_animation, render_frame, render_static};

#[derive(Debug, Serialize)]
struct PresetSummary {
    slug: &'static str,
    description: &'static str,
}

#[derive(Debug, Deserialize)]
struct PlaygroundRequest {
    #[serde(default)]
    preset: Option<String>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    stats: Option<GitHubStats>,
    date: String,
    #[serde(default = "default_theme")]
    theme: Theme,
    #[serde(default)]
    biome: Option<Biome>,
    #[serde(default)]
    season: Option<Season>,
    #[serde(default)]
    hemisphere: Hemisphere,
    #[serde(default)]
    hero_class: Option<HeroClass>,
    #[serde(default)]
    pet: Option<PetKind>,
    #[serde(default)]
    palette: ColorPalette,
    #[serde(default)]
    weather: WeatherOverride,
    #[serde(default = "default_true")]
    framed: bool,
    #[serde(default)]
    show_hud: bool,
    #[serde(default)]
    hud_text: Option<String>,
    #[serde(default = "default_true")]
    enable_events: bool,
    #[serde(default = "default_scale")]
    scale: u8,
}

const fn default_theme() -> Theme {
    Theme::Dark
}

const fn default_true() -> bool {
    true
}

const fn default_scale() -> u8 {
    DEFAULT_SCALE
}

fn parse_world_and_request(request_json: &str) -> Result<(CampWorld, PlaygroundRequest), String> {
    let req: PlaygroundRequest =
        serde_json::from_str(request_json).map_err(|err| format!("invalid request json: {err}"))?;
    let reference_date: SimpleDate = req
        .date
        .parse()
        .map_err(|err| format!("invalid date '{}': {err}", req.date))?;

    let stats = if let Some(mut custom) = req.stats.clone() {
        if let Some(name) = req
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            name.clone_into(&mut custom.username);
        }
        custom
    } else {
        let preset_slug = req.preset.as_deref().unwrap_or("rust-veteran");
        let preset: MockPreset = preset_slug
            .parse()
            .map_err(|err| format!("invalid preset '{preset_slug}': {err}"))?;
        let user_override = req
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        mock_stats(preset, user_override)
    };

    let overrides = WorldOverrides {
        biome: req.biome,
        season: req.season,
        hemisphere: req.hemisphere,
        hero_class: req.hero_class,
        pet: req.pet,
        palette: req.palette,
        weather: req.weather,
        framed: req.framed,
        show_hud: req.show_hud,
        enable_events: req.enable_events,
    };

    let world = CampWorld::from_stats(&stats, reference_date, overrides)
        .with_hud_text(req.hud_text.clone());

    Ok((world, req))
}

fn render_gif_inner(request_json: &str) -> Result<Vec<u8>, String> {
    let (world, req) = parse_world_and_request(request_json)?;
    let frames = render_animation(&world, req.theme);
    let mut bytes = Vec::new();
    encode_gif(&frames, req.scale, FRAME_DELAY_CS, &mut bytes)
        .map_err(|err| format!("gif encoding failed: {err}"))?;
    Ok(bytes)
}

fn render_png_inner(request_json: &str) -> Result<Vec<u8>, String> {
    let (world, req) = parse_world_and_request(request_json)?;
    let frame = render_static(&world, req.theme);
    let mut bytes = Vec::new();
    encode_png(&frame, req.scale, &mut bytes)
        .map_err(|err| format!("png encoding failed: {err}"))?;
    Ok(bytes)
}

fn render_apng_inner(request_json: &str) -> Result<Vec<u8>, String> {
    let (world, req) = parse_world_and_request(request_json)?;
    let frames = render_animation(&world, req.theme);
    let mut bytes = Vec::new();
    encode_apng(&frames, req.scale, FRAME_DELAY_CS, &mut bytes)
        .map_err(|err| format!("apng encoding failed: {err}"))?;
    Ok(bytes)
}

fn render_frame_png_inner(request_json: &str, frame_index: usize) -> Result<Vec<u8>, String> {
    let (world, req) = parse_world_and_request(request_json)?;
    let frame = render_frame(&world, req.theme, frame_index);
    let mut bytes = Vec::new();
    encode_png(&frame, req.scale, &mut bytes)
        .map_err(|err| format!("png frame encoding failed: {err}"))?;
    Ok(bytes)
}

fn get_preset_stats_inner(preset_slug: &str) -> Result<String, String> {
    let preset: MockPreset = preset_slug
        .parse()
        .map_err(|err| format!("invalid preset '{preset_slug}': {err}"))?;
    let stats = mock_stats(preset, None);
    serde_json::to_string(&stats).map_err(|err| format!("stats serialization failed: {err}"))
}

fn resolve_world_inner(request_json: &str) -> Result<String, String> {
    let (world, _) = parse_world_and_request(request_json)?;
    serde_json::to_string(&world).map_err(|err| format!("world serialization failed: {err}"))
}

/// Returns all built-in mock presets as a JSON array of `{ slug, description }` objects.
#[wasm_bindgen]
#[must_use]
pub fn list_presets_json() -> String {
    let items: Vec<PresetSummary> = MockPreset::all()
        .iter()
        .map(|&preset| PresetSummary {
            slug: preset.slug(),
            description: preset.description(),
        })
        .collect();
    serde_json::to_string(&items).unwrap_or_else(|_| String::from("[]"))
}

/// Parses browser-fetched GitHub public REST payloads into normalized [`GitHubStats`] JSON.
///
/// # Errors
///
/// Returns a JS error string if the reference date or JSON payloads are malformed.
#[wasm_bindgen]
#[expect(
    clippy::needless_pass_by_value,
    reason = "wasm-bindgen ABI requires owned Option<String>"
)]
pub fn parse_rest_stats_json(
    user_json: &str,
    repos_json: &str,
    events_json: Option<String>,
    username: &str,
    reference_date: &str,
) -> Result<String, JsValue> {
    let date: SimpleDate = reference_date
        .parse()
        .map_err(|err| JsValue::from_str(&format!("invalid date: {err}")))?;
    let stats = parse_rest_fallback(
        user_json,
        repos_json,
        events_json.as_deref(),
        username,
        date,
    )
    .map_err(|err| JsValue::from_str(&err.to_string()))?;
    serde_json::to_string(&stats).map_err(|err| JsValue::from_str(&err.to_string()))
}

/// Resolves the deterministic [`CampWorld`] JSON for a playground request.
///
/// # Errors
///
/// Returns a JS error string if the request JSON or date is invalid.
#[wasm_bindgen]
pub fn resolve_world_json(request_json: &str) -> Result<String, JsValue> {
    resolve_world_inner(request_json).map_err(|err| JsValue::from_str(&err))
}

/// Renders an animated `GIF89a` campfire banner and returns the raw bytes.
///
/// # Errors
///
/// Returns a JS error string if the request is invalid or encoding fails.
#[wasm_bindgen]
pub fn render_gif_bytes(request_json: &str) -> Result<Vec<u8>, JsValue> {
    render_gif_inner(request_json).map_err(|err| JsValue::from_str(&err))
}

/// Renders a static lossless `PNG` hero frame and returns the raw bytes.
///
/// # Errors
///
/// Returns a JS error string if the request is invalid or encoding fails.
#[wasm_bindgen]
pub fn render_png_bytes(request_json: &str) -> Result<Vec<u8>, JsValue> {
    render_png_inner(request_json).map_err(|err| JsValue::from_str(&err))
}

/// Renders an infinitely looping lossless Animated PNG (`APNG`) and returns the raw bytes.
///
/// # Errors
///
/// Returns a JS error string if the request is invalid or encoding fails.
#[wasm_bindgen]
pub fn render_apng_bytes(request_json: &str) -> Result<Vec<u8>, JsValue> {
    render_apng_inner(request_json).map_err(|err| JsValue::from_str(&err))
}

/// Renders a single animation frame (`0..24`) as a lossless `PNG` for the playground frame scrubber.
///
/// # Errors
///
/// Returns a JS error string if the request is invalid or encoding fails.
#[wasm_bindgen]
pub fn render_frame_png_bytes(request_json: &str, frame_index: usize) -> Result<Vec<u8>, JsValue> {
    render_frame_png_inner(request_json, frame_index).map_err(|err| JsValue::from_str(&err))
}

/// Returns the raw [`GitHubStats`] JSON for a built-in mock preset (for initializing sandbox sliders).
///
/// # Errors
///
/// Returns a JS error string if `preset_slug` is unknown.
#[wasm_bindgen]
pub fn get_preset_stats_json(preset_slug: &str) -> Result<String, JsValue> {
    get_preset_stats_inner(preset_slug).map_err(|err| JsValue::from_str(&err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_helpers_render_valid_gif_png_and_world_json() {
        let req = r#"{
            "preset": "rust-veteran",
            "date": "2026-06-15",
            "theme": "dark",
            "pet": "camp-cat",
            "hemisphere": "south",
            "show_hud": true,
            "scale": 2
        }"#;

        let world_json = resolve_world_inner(req).expect("world resolves");
        assert!(world_json.contains("\"pet\":\"camp-cat\""));
        assert!(world_json.contains("\"season\":\"winter\""));

        let gif = render_gif_inner(req).expect("gif renders");
        assert!(gif.starts_with(b"GIF89a"));

        let png = render_png_inner(req).expect("png renders");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));

        let apng = render_apng_inner(req).expect("apng renders");
        assert!(apng.starts_with(b"\x89PNG\r\n\x1a\n"));

        let scrubbed = render_frame_png_inner(req, 12).expect("frame png renders");
        assert!(scrubbed.starts_with(b"\x89PNG\r\n\x1a\n"));

        let stats_json = get_preset_stats_inner("rust-veteran").expect("preset stats json");
        assert!(stats_json.contains("\"username\":\"ferris-forge\""));

        let presets = list_presets_json();
        assert!(presets.contains("rust-veteran"));
        assert!(presets.contains("eternal-legend"));
    }
}
