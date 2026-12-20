//! End-to-end integration tests implementing all six verification gates for `git-hearth`.

use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use git_hearth::encode::{GlobalPalette, encode_gif, encode_png};
use git_hearth::github::{
    GraphqlTransport, compute_calendar_metrics, fetch_user_stats_with_transport, mock_stats,
    parse_graphql_response,
};
use git_hearth::model::{
    DEFAULT_SCALE, FRAME_COUNT, FRAME_DELAY_CS, NATIVE_HEIGHT, NATIVE_WIDTH, STATIC_HERO_FRAME,
};
use git_hearth::rng::fnv1a_64;
use git_hearth::scene::{render_animation, render_frame, render_static};
use git_hearth::{
    CampWorld, FormatSelection, GenerateRequest, GitHubStats, HearthError, HeroClass, MockPreset,
    OutputFormat, Result, SimpleDate, Theme, ThemeSelection, WorldOverrides, generate_assets,
    write_preview_html,
};

const GIF89A_HEADER: &[u8; 6] = b"GIF89a";
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const GIF_SIZE_BUDGET_BYTES: usize = 900_000;

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

/// RAII temporary directory guard ensuring automatic cleanup even if a test panics.
struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(label: &str) -> Self {
        let id = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("git-hearth-it-{label}-{pid}-{id}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("failed to create temp test directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Returns `true` for native `(x, y)` coordinates outside the rounded diorama corner cutout.
const fn is_rounded_corner_exterior(x: u16, y: u16) -> bool {
    let dx = if x < NATIVE_WIDTH - 1 - x {
        x
    } else {
        NATIVE_WIDTH - 1 - x
    };
    let dy = if y < NATIVE_HEIGHT - 1 - y {
        y
    } else {
        NATIVE_HEIGHT - 1 - y
    };
    (dy == 0 && dx < 4) || (dy == 1 && dx < 2) || ((dy == 2 || dy == 3) && dx < 1)
}

fn sample_graphql_fixture() -> &'static str {
    r#"{
      "data": {
        "user": {
          "login": "thimira20011",
          "createdAt": "2021-01-10T00:00:00Z",
          "contributionsCollection": {
            "contributionCalendar": {
              "totalContributions": 23,
              "weeks": [
                {
                  "contributionDays": [
                    { "date": "2026-03-27", "contributionCount": 2 },
                    { "date": "2026-03-28", "contributionCount": 3 },
                    { "date": "2026-03-29", "contributionCount": 1 },
                    { "date": "2026-03-30", "contributionCount": 4 },
                    { "date": "2026-03-31", "contributionCount": 2 },
                    { "date": "2026-04-01", "contributionCount": 0 },
                    { "date": "2026-04-02", "contributionCount": 0 }
                  ]
                },
                {
                  "contributionDays": [
                    { "date": "2026-04-03", "contributionCount": 0 },
                    { "date": "2026-04-04", "contributionCount": 0 },
                    { "date": "2026-04-05", "contributionCount": 0 },
                    { "date": "2026-04-06", "contributionCount": 0 },
                    { "date": "2026-04-07", "contributionCount": 0 },
                    { "date": "2026-04-08", "contributionCount": 0 },
                    { "date": "2026-04-09", "contributionCount": 0 }
                  ]
                },
                {
                  "contributionDays": [
                    { "date": "2026-04-10", "contributionCount": 1 },
                    { "date": "2026-04-11", "contributionCount": 0 },
                    { "date": "2026-04-12", "contributionCount": 2 },
                    { "date": "2026-04-13", "contributionCount": 5 },
                    { "date": "2026-04-14", "contributionCount": 3 },
                    { "date": "2026-04-15", "contributionCount": 0 }
                  ]
                }
              ]
            }
          },
          "repositories": {
            "nodes": [
              {
                "stargazerCount": 80,
                "languages": {
                  "edges": [
                    { "size": 40000, "node": { "name": "Rust" } },
                    { "size": 10000, "node": { "name": "Shell" } }
                  ]
                }
              },
              {
                "stargazerCount": 45,
                "languages": {
                  "edges": [
                    { "size": 25000, "node": { "name": "Rust" } },
                    { "size": 15000, "node": { "name": "Python" } }
                  ]
                }
              }
            ]
          }
        }
      }
    }"#
}

struct StubTransport<F>(F);

impl<F> GraphqlTransport for StubTransport<F>
where
    F: Fn(&str, &serde_json::Value) -> Result<String>,
{
    fn execute(&self, query: &str, variables: &serde_json::Value) -> Result<String> {
        (self.0)(query, variables)
    }
}

/// Gate 1: Bit-exact determinism across repeated renders and username case normalization.
#[test]
fn gate1_bit_exact_determinism_for_png_and_gif() {
    let date = SimpleDate::new(2026, 6, 15).expect("valid date");
    let stats_a = mock_stats(MockPreset::RustVeteran, Some("Thimira20011"));
    let stats_b = mock_stats(MockPreset::RustVeteran, Some("  thimira20011 "));
    let overrides = WorldOverrides::default();

    let world_a = CampWorld::from_stats(&stats_a, date, overrides);
    let world_b = CampWorld::from_stats(&stats_b, date, overrides);
    assert_eq!(world_a.seed, world_b.seed);

    for theme in [Theme::Dark, Theme::Light] {
        let frames_1 = render_animation(&world_a, theme);
        let frames_2 = render_animation(&world_a, theme);
        assert_eq!(frames_1, frames_2);

        let mut gif_1 = Vec::new();
        let mut gif_2 = Vec::new();
        encode_gif(&frames_1, DEFAULT_SCALE, FRAME_DELAY_CS, &mut gif_1)
            .expect("first GIF encode succeeds");
        encode_gif(&frames_2, DEFAULT_SCALE, FRAME_DELAY_CS, &mut gif_2)
            .expect("second GIF encode succeeds");
        assert_eq!(gif_1, gif_2, "GIF encoding must be bit-exact for {theme:?}");

        let static_1 = render_static(&world_a, theme);
        let static_2 = render_static(&world_a, theme);
        assert_eq!(static_1, static_2);

        let mut png_1 = Vec::new();
        let mut png_2 = Vec::new();
        encode_png(&static_1, DEFAULT_SCALE, &mut png_1).expect("first PNG encode succeeds");
        encode_png(&static_2, DEFAULT_SCALE, &mut png_2).expect("second PNG encode succeeds");
        assert_eq!(png_1, png_2, "PNG encoding must be bit-exact for {theme:?}");

        let frames_norm = render_animation(&world_b, theme);
        assert_eq!(
            frames_1, frames_norm,
            "case/whitespace normalized username should render identical frames"
        );
    }
}

/// Gate 2: Seamless loop boundary and full `GIF89a` + `PNG` decode roundtrip preserving
/// exact rounded-corner transparency across every frame.
#[test]
fn gate2_seamless_loop_and_gif_png_decode_roundtrip_preserve_transparency() {
    let date = SimpleDate::new(2026, 10, 20).expect("valid date");
    let stats = mock_stats(MockPreset::EternalLegend, Some("legend"));
    let world = CampWorld::from_stats(&stats, date, WorldOverrides::default());
    assert!(
        world.framed,
        "WorldOverrides::default() must enable framing"
    );

    let scale = DEFAULT_SCALE;
    let expected_width = NATIVE_WIDTH * u16::from(scale);
    let expected_height = NATIVE_HEIGHT * u16::from(scale);
    assert_eq!(NATIVE_WIDTH, 280);
    assert_eq!(NATIVE_HEIGHT, 104);
    assert_eq!(FRAME_COUNT, 24);
    assert_eq!(expected_width, 840);
    assert_eq!(expected_height, 312);

    for theme in [Theme::Dark, Theme::Light] {
        let frames = render_animation(&world, theme);
        assert_eq!(frames.len(), FRAME_COUNT);
        assert_eq!(frames[0].width(), NATIVE_WIDTH);
        assert_eq!(frames[0].height(), NATIVE_HEIGHT);

        // Seamless loop boundary invariant: frame(FRAME_COUNT) == frame(0).
        let frame_0 = render_frame(&world, theme, 0);
        let frame_wrap = render_frame(&world, theme, FRAME_COUNT);
        assert_eq!(frames[0], frame_0);
        assert_eq!(
            frame_0, frame_wrap,
            "loop boundary frame({FRAME_COUNT}) must equal frame(0) pixel-for-pixel for {theme:?}"
        );
        assert_eq!(frames[STATIC_HERO_FRAME], render_static(&world, theme));

        // PNG decode roundtrip (expand indexed PLTE+tRNS or RGBA8 to exact upscaled RGBA bytes).
        let mut png_bytes = Vec::new();
        encode_png(&frames[STATIC_HERO_FRAME], scale, &mut png_bytes).expect("PNG encode succeeds");
        let mut decoder = png::Decoder::new(Cursor::new(&png_bytes));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().expect("PNG header decodes");
        let mut decoded_png = vec![0_u8; reader.output_buffer_size().expect("buffer size")];
        let info = reader
            .next_frame(&mut decoded_png)
            .expect("PNG frame decodes");
        assert_eq!(info.width, u32::from(expected_width));
        assert_eq!(info.height, u32::from(expected_height));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert_eq!(
            &decoded_png[..info.buffer_size()],
            frames[STATIC_HERO_FRAME]
                .upscale_rgba_bytes(scale)
                .as_slice()
        );

        // GIF89a decode roundtrip with full disposal compositing.
        let palette = GlobalPalette::from_frames(&frames);
        let palette_rgb = palette.as_rgb_bytes();
        let mut gif_bytes = Vec::new();
        encode_gif(&frames, scale, FRAME_DELAY_CS, &mut gif_bytes).expect("GIF encode succeeds");

        let mut decode_opts = gif::DecodeOptions::new();
        decode_opts.set_color_output(gif::ColorOutput::RGBA);
        let mut gif_decoder = decode_opts
            .read_info(Cursor::new(&gif_bytes))
            .expect("GIF header decodes");
        assert_eq!(gif_decoder.width(), expected_width);
        assert_eq!(gif_decoder.height(), expected_height);

        let screen_width = usize::from(expected_width);
        let screen_height = usize::from(expected_height);
        let mut composite = vec![0_u8; screen_width * screen_height * 4];
        let mut decoded_count = 0_usize;

        while let Some(gif_frame) = gif_decoder.read_next_frame().expect("GIF frame decodes") {
            let prev_snapshot = if gif_frame.dispose == gif::DisposalMethod::Previous {
                Some(composite.clone())
            } else {
                None
            };

            let left = usize::from(gif_frame.left);
            let top = usize::from(gif_frame.top);
            let frame_width = usize::from(gif_frame.width);
            let frame_height = usize::from(gif_frame.height);

            for fy in 0..frame_height {
                for fx in 0..frame_width {
                    let src_idx = (fy * frame_width + fx) * 4;
                    let rgba = &gif_frame.buffer[src_idx..src_idx + 4];
                    if rgba[3] > 0 {
                        let dst_idx = ((top + fy) * screen_width + (left + fx)) * 4;
                        composite[dst_idx..dst_idx + 4].copy_from_slice(rgba);
                    }
                }
            }

            for _ in 0..usize::from(gif_frame.delay / FRAME_DELAY_CS) {
                let native_canvas = &frames[decoded_count];
                let scale_usize = usize::from(scale);

                for ny in 0..NATIVE_HEIGHT {
                    for nx in 0..NATIVE_WIDTH {
                        let native_px = native_canvas
                            .get(i32::from(nx), i32::from(ny))
                            .expect("in-bounds native pixel");
                        let is_exterior = is_rounded_corner_exterior(nx, ny);
                        assert_eq!(
                            native_px.is_transparent(),
                            is_exterior,
                            "native transparency mismatch at ({nx},{ny}) frame {decoded_count}"
                        );

                        let expected_rgba = if is_exterior {
                            [0_u8, 0, 0, 0]
                        } else {
                            let idx = usize::from(palette.map_color(native_px));
                            assert!(
                                idx > 0,
                                "opaque interior pixel mapped to transparent slot 0"
                            );
                            [
                                palette_rgb[idx * 3],
                                palette_rgb[idx * 3 + 1],
                                palette_rgb[idx * 3 + 2],
                                255,
                            ]
                        };

                        for sy in 0..scale_usize {
                            for sx in 0..scale_usize {
                                let gx = usize::from(nx) * scale_usize + sx;
                                let gy = usize::from(ny) * scale_usize + sy;
                                let idx = (gy * screen_width + gx) * 4;
                                let actual = &composite[idx..idx + 4];
                                assert_eq!(
                                    actual, &expected_rgba,
                                    "GIF mismatch at ({gx},{gy}) f={decoded_count} {theme:?}"
                                );
                            }
                        }
                    }
                }
                decoded_count += 1;
            }

            match gif_frame.dispose {
                gif::DisposalMethod::Background => {
                    for fy in 0..frame_height {
                        for fx in 0..frame_width {
                            let dst_idx = ((top + fy) * screen_width + (left + fx)) * 4;
                            composite[dst_idx..dst_idx + 4].fill(0);
                        }
                    }
                }
                gif::DisposalMethod::Previous => {
                    if let Some(prev) = prev_snapshot {
                        composite = prev;
                    }
                }
                gif::DisposalMethod::Any | gif::DisposalMethod::Keep => {}
            }
        }

        assert_eq!(decoded_count, FRAME_COUNT);
    }

    // Also verify `--no-frame` keeps corner pixels opaque.
    let unframed_world = CampWorld::from_stats(
        &stats,
        date,
        WorldOverrides {
            framed: false,
            ..WorldOverrides::default()
        },
    );
    let unframed_canvas = render_static(&unframed_world, Theme::Dark);
    let corner = unframed_canvas.get(0, 0).expect("corner in bounds");
    assert!(
        !corner.is_transparent(),
        "unframed scene corner (0,0) must be opaque"
    );
}

/// Gate 3: Palette count <= 256, GIF size < 900 KB, and valid headers across all 9 mock presets.
#[test]
fn gate3_all_mock_presets_respect_palette_and_size_budgets() {
    let date = SimpleDate::new(2026, 6, 15).expect("valid date");
    let presets = MockPreset::all();
    assert_eq!(presets.len(), 9, "expected all 9 showcase mock presets");

    for &preset in presets {
        let stats = mock_stats(preset, None);
        let world = CampWorld::from_stats(&stats, date, WorldOverrides::default());

        for theme in [Theme::Dark, Theme::Light] {
            let frames = render_animation(&world, theme);
            assert_eq!(frames.len(), FRAME_COUNT);
            assert_eq!(frames[0].width(), NATIVE_WIDTH);
            assert_eq!(frames[0].height(), NATIVE_HEIGHT);

            let palette = GlobalPalette::from_frames(&frames);
            assert!(
                palette.len() >= 2,
                "palette must contain transparent slot plus opaque colors"
            );
            assert!(
                palette.len() <= 256,
                "palette exceeded 256 entries for {} ({theme:?}): {}",
                preset.slug(),
                palette.len()
            );

            let mut gif_bytes = Vec::new();
            encode_gif(&frames, DEFAULT_SCALE, FRAME_DELAY_CS, &mut gif_bytes)
                .expect("GIF encode succeeds");
            assert!(
                gif_bytes.starts_with(GIF89A_HEADER),
                "missing GIF89a header for {} ({theme:?})",
                preset.slug()
            );
            assert_eq!(
                gif_bytes.last().copied(),
                Some(0x3B),
                "missing GIF trailer for {} ({theme:?})",
                preset.slug()
            );
            assert!(
                gif_bytes.len() < GIF_SIZE_BUDGET_BYTES,
                "GIF exceeded 900 KB budget for {} ({theme:?}): {} bytes",
                preset.slug(),
                gif_bytes.len()
            );

            let mut png_bytes = Vec::new();
            encode_png(&frames[STATIC_HERO_FRAME], DEFAULT_SCALE, &mut png_bytes)
                .expect("PNG encode succeeds");
            assert!(
                png_bytes.starts_with(PNG_SIGNATURE),
                "missing PNG signature for {} ({theme:?})",
                preset.slug()
            );
        }
    }
}

/// Gate 4: Offline GitHub GraphQL parser, streak grace-day logic, gap computation,
/// `BTreeMap` tie-breaking, and typed error variants.
#[test]
fn gate4_offline_graphql_parser_and_calendar_metrics() {
    let reference_date = SimpleDate::new(2026, 4, 15).expect("valid date");
    let fixture = sample_graphql_fixture();

    let stats = parse_graphql_response(fixture, "thimira20011", reference_date)
        .expect("fixture GraphQL payload parses cleanly");

    assert_eq!(stats.username, "thimira20011");
    assert_eq!(stats.account_age_years, 5);
    assert_eq!(stats.contributions_last_year, 23);
    assert!(stats.total_contributions >= stats.contributions_last_year);
    assert_eq!(stats.current_streak, 3, "grace day (today=0, yesterday>0)");
    assert_eq!(stats.longest_streak, 5);
    assert_eq!(stats.longest_gap_days, 9);
    assert_eq!(stats.days_since_last_contribution, 1);
    assert_eq!(stats.total_stars, 125);
    assert!(stats.languages.contains_key("Rust"));
    assert!(stats.languages.contains_key("Python"));

    let world = CampWorld::from_stats(&stats, reference_date, WorldOverrides::default());
    assert_eq!(world.primary_language.as_deref(), Some("Rust"));
    assert_eq!(world.secondary_language.as_deref(), Some("Python"));
    assert_eq!(world.hero_class, HeroClass::ForgeKnight);

    // Direct calendar metric verification (grace-day vs active-today).
    let d1 = SimpleDate::new(2026, 4, 13).expect("valid date");
    let d2 = SimpleDate::new(2026, 4, 14).expect("valid date");
    let d3 = SimpleDate::new(2026, 4, 15).expect("valid date");
    let grace = compute_calendar_metrics(&[(d1, 2), (d2, 4), (d3, 0)], d3);
    assert_eq!(grace.current_streak, 2);
    assert_eq!(grace.longest_streak, 2);
    assert_eq!(grace.days_since_last_contribution, 1);

    let active_today = compute_calendar_metrics(&[(d1, 2), (d2, 4), (d3, 1)], d3);
    assert_eq!(active_today.current_streak, 3);
    assert_eq!(active_today.days_since_last_contribution, 0);

    // Deterministic lexicographical tie-breaking on equal language scores in BTreeMap.
    let tied_stats = GitHubStats {
        username: "tie-breaker".to_owned(),
        account_age_years: 2,
        account_created: None,
        contributions_last_year: 150,
        total_contributions: 300,
        current_streak: 4,
        longest_streak: 10,
        longest_gap_days: 5,
        days_since_last_contribution: 0,
        total_stars: 12,
        pr_count: 0,
        review_count: 0,
        issue_count: 0,
        languages: BTreeMap::from([("Rust".to_owned(), 5_000), ("Go".to_owned(), 5_000)]),
    };
    let tied_world_a =
        CampWorld::from_stats(&tied_stats, reference_date, WorldOverrides::default());
    let tied_world_b =
        CampWorld::from_stats(&tied_stats, reference_date, WorldOverrides::default());
    assert_eq!(tied_world_a, tied_world_b);
    assert_eq!(
        tied_world_a.primary_language.as_deref(),
        Some("Go"),
        "lexicographical tie-break prefers 'Go' before 'Rust'"
    );
    assert_eq!(tied_world_a.secondary_language.as_deref(), Some("Rust"));
}

#[test]
fn gate4_typed_github_error_variants_from_parser_and_transport() {
    let reference_date = SimpleDate::new(2026, 4, 15).expect("valid date");

    // UserNotFound from GraphQL null user / NOT_FOUND error payload.
    let not_found_json = r#"{
        "data": { "user": null },
        "errors": [{ "type": "NOT_FOUND", "message": "Could not resolve to a User with the login of 'ghost-nobody'." }]
    }"#;
    let err = parse_graphql_response(not_found_json, "ghost-nobody", reference_date)
        .expect_err("null user must error");
    assert!(
        matches!(err, HearthError::UserNotFound { .. }),
        "expected UserNotFound, got {err:?}"
    );

    // Malformed JSON maps to GitHubApi error.
    let bad_json_err = parse_graphql_response("{ not json", "octocat", reference_date)
        .expect_err("malformed JSON must error");
    assert!(
        matches!(bad_json_err, HearthError::GitHubApi { .. }),
        "expected GitHubApi, got {bad_json_err:?}"
    );

    // Mock GraphqlTransport happy path + typed error propagation.
    let fixture = sample_graphql_fixture();
    let ok_transport =
        StubTransport(|_query: &str, _vars: &serde_json::Value| Ok(fixture.to_owned()));
    let fetched = fetch_user_stats_with_transport(&ok_transport, "thimira20011", reference_date)
        .expect("stub transport succeeds");
    assert_eq!(fetched.username, "thimira20011");

    let rate_limited_transport = StubTransport(|_query: &str, _vars: &serde_json::Value| {
        Err(HearthError::RateLimited {
            reset_epoch: Some(1_776_000_000),
        })
    });
    let rl_err =
        fetch_user_stats_with_transport(&rate_limited_transport, "octocat", reference_date)
            .expect_err("rate limit must propagate");
    assert!(matches!(
        rl_err,
        HearthError::RateLimited {
            reset_epoch: Some(1_776_000_000)
        }
    ));

    let unauthorized_transport = StubTransport(|_query: &str, _vars: &serde_json::Value| {
        Err(HearthError::Unauthorized {
            message: "bad credentials".to_owned(),
        })
    });
    let unauth_err =
        fetch_user_stats_with_transport(&unauthorized_transport, "octocat", reference_date)
            .expect_err("unauthorized must propagate");
    assert!(matches!(unauth_err, HearthError::Unauthorized { .. }));
}

/// Gate 5: End-to-end `generate_assets` and `write_preview_html` execution in a temp directory.
#[test]
fn gate5_end_to_end_generate_assets_and_preview_html() {
    let temp = TempDirGuard::new("e2e");
    let out_dir = temp.path().join("hearth");
    let date = SimpleDate::new(2026, 6, 15).expect("valid date");

    let request = GenerateRequest {
        stats: mock_stats(MockPreset::PythonMage, Some("merlin")),
        reference_date: date,
        overrides: WorldOverrides {
            show_hud: true,
            ..WorldOverrides::default()
        },
        hud_text: None,
        themes: ThemeSelection::Both,
        formats: FormatSelection::Both,
        scale: DEFAULT_SCALE,
        output_dir: out_dir.clone(),
        prefix: "hearth".to_owned(),
    };

    let report = generate_assets(&request).expect("generate_assets succeeds");
    assert_eq!(report.world.username, "merlin");
    assert_eq!(report.world.hero_class, HeroClass::ArcaneMage);
    assert!(report.world.show_hud);
    assert_eq!(report.artifacts.len(), 4);

    let expected_files = [
        (Theme::Dark, OutputFormat::Gif, "hearth-dark.gif"),
        (Theme::Dark, OutputFormat::Png, "hearth-dark.png"),
        (Theme::Light, OutputFormat::Gif, "hearth-light.gif"),
        (Theme::Light, OutputFormat::Png, "hearth-light.png"),
    ];

    for (theme, format, filename) in expected_files {
        let artifact = report
            .artifacts
            .iter()
            .find(|item| item.theme == theme && item.format == format)
            .expect("expected generated artifact");
        assert_eq!(artifact.path, out_dir.join(filename));
        let disk_bytes = fs::read(&artifact.path).expect("generated asset readable on disk");
        assert_eq!(disk_bytes.len() as u64, artifact.bytes);
        assert!(artifact.bytes > 0);
        match format {
            OutputFormat::Gif => {
                assert!(disk_bytes.starts_with(GIF89A_HEADER));
                assert!(disk_bytes.len() < GIF_SIZE_BUDGET_BYTES);
            }
            OutputFormat::Png | OutputFormat::Apng => {
                assert!(disk_bytes.starts_with(PNG_SIGNATURE));
            }
        }
    }

    let preview_path = out_dir.join("preview.html");
    let html_bytes = write_preview_html(&report, &preview_path).expect("preview HTML writes");
    let html = fs::read_to_string(&preview_path).expect("preview HTML readable");
    assert_eq!(html.len() as u64, html_bytes);
    assert!(html.contains("#0d1117"));
    assert!(html.contains("#ffffff"));
    assert!(html.contains("max-width: 860px"));
    assert!(html.contains("width: 100%"));
    assert!(html.contains("image-rendering: pixelated"));
    assert!(html.contains("hearth-dark.gif"));
    assert!(html.contains("hearth-light.gif"));
    assert!(html.contains("hearth-dark.png"));
    assert!(html.contains("hearth-light.png"));
    assert!(!html.contains("<script"));
}

/// Gate 6: Golden frame checksums lock in visual regressions for key presets.
#[test]
fn gate6_golden_frame_checksums_detect_unintended_visual_drift() {
    let date = SimpleDate::new(2026, 6, 15).expect("valid date");
    let cases = [
        (
            MockPreset::RustVeteran,
            Theme::Dark,
            0x7601_8c12_78ff_cce8_u64,
        ),
        (
            MockPreset::RustVeteran,
            Theme::Light,
            0x71c7_3126_f380_e0a5_u64,
        ),
        (
            MockPreset::PythonMage,
            Theme::Dark,
            0xe5ca_7e34_fbb2_d5fd_u64,
        ),
        (
            MockPreset::PythonMage,
            Theme::Light,
            0x6b12_ba18_1030_fe6c_u64,
        ),
        (
            MockPreset::GoArtificer,
            Theme::Dark,
            0x03b1_cc37_6161_a27d_u64,
        ),
        (
            MockPreset::GoArtificer,
            Theme::Light,
            0x42e0_5064_c5e8_ab51_u64,
        ),
        (
            MockPreset::DormantBard,
            Theme::Dark,
            0xb4d2_8664_3722_9db6_u64,
        ),
        (
            MockPreset::DormantBard,
            Theme::Light,
            0x5eda_5258_6cfe_8a78_u64,
        ),
    ];

    let mut mismatches = Vec::new();
    for (preset, theme, expected_hash) in cases {
        let stats = mock_stats(preset, None);
        let world = CampWorld::from_stats(&stats, date, WorldOverrides::default());
        let frame = render_static(&world, theme);
        let rgba = frame.upscale_rgba_bytes(1);
        let actual_hash = fnv1a_64(&rgba);
        if actual_hash != expected_hash {
            mismatches.push(format!(
                "  ({}, {:?}): expected 0x{expected_hash:016x}, got 0x{actual_hash:016x}",
                preset.slug(),
                theme
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "golden checksum drift detected:\n{}",
        mismatches.join("\n")
    );
}
