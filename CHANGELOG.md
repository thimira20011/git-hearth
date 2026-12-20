# Changelog

All notable changes to `git-hearth` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2026-12-20

### Added
- **Lossless Animated PNG (`APNG`) Output (`--format apng|all` / `encode_apng`):** Zero-dependency lossless APNG encoder (`PLTE` + `tRNS` indexed when `<= 255` unique opaque colors across all frames, full `RGBA8` otherwise) with dirty-rectangle delta cropping, consecutive-frame delay coalescing, and `dark_apng` / `light_apng` Action outputs.
- **README Color-Scheme Palette Presets (`--palette` / `palette` Action input):** Harmonize your campfire with `catppuccin-mocha`, `tokyo-night`, `dracula`, `gruvbox`, or `nord` alongside the default GitHub Dark/Light palette.
- **Atmospheric Weather Overrides (`--weather` / `weather` Action input):** Seamless 24-frame `clear`, `rain` (slanted droplets + clearing ripples), `mist` (drifting Bayer-dithered woodland ribbons), and `meteor` (multi-streak shower) modes.
- **Contributed Org Repo Languages (`--include-org-repos` / `include_org_repos` Action input):** Blend language weights from `repositoriesContributedTo` in GraphQL without inflating personal star totals.
- **PR & Code Review Camp Trophies:** Automatically extracts `totalPullRequestContributions`, `totalPullRequestReviewContributions`, and `totalIssueContributions` from GraphQL (zero extra API requests), unlocking a wooden **Quest Noticeboard** (`20+` PRs) and carved oak **Scroll Lectern** (`30+` reviews).
- **Upgraded Interactive WASM Playground (`web/`):** Off-thread Web Worker rendering + debounced inputs, shareable URL query parameters (`Copy Share Link`), collapsible "What-If" RPG Stats Sandbox sliders, drag-and-drop `stats.json` import, Play/Pause + `1..24` frame scrubber, APNG downloads, and a Hardened Split Workflow snippet tab.
- **Cloudflare Worker Dynamic Endpoint Template (`examples/cloudflare-worker/`):** Optional edge-cached WASM Worker for zero-commit profile README embeds.
- **CI & Dependency Hygiene:** Added `.github/dependabot.yml` (Cargo + GitHub Actions), Rust `1.85` MSRV verification job in CI, and Node 24-native workflow actions across CI, Release, and Pages.

### Changed
- **Zero-Dependency Parallel Rendering (`std::thread::scope`):** Renders Dark/Light themes in `generate_assets` and all 9 presets in `git-hearth gallery` concurrently on native targets while preserving deterministic ordering and bit-exact outputs.
- **GIF Consecutive-Frame Delay Coalescing:** Identical consecutive GIF frames fold cleanly into the preceding frame's delay instead of emitting redundant `1×1` transparent frames.

### Fixed
- **Documentation & Live Playground Links:** Updated Quick Start workflow snippets in `README.md` from removed `@v1.0.0` to floating `@v1` and linked directly to the live GitHub Pages playground.

## [1.1.0] - 2026-12-04

### Added
- **Unified Language Registry (`src/languages.rs`):** Consolidated `HeroClass`, auto-`Biome`, and secondary banner/scarf accent colors into one source of truth, expanding coverage to `Haskell`, `Elixir`, `OCaml`, `Clojure`, `Erlang`, `Gleam`, `Ruby`, `PHP`, `Shell`/`Bash`/`PowerShell`, `Dockerfile`/`Nix`/`HCL`/`Terraform`, `Lua`, `GDScript`, `Astro`, `Odin`, `F#`, `Objective-C`, `Solidity`, and `SQL`.
- **Independent Companion Pet Override (`--pet` / `pet` Action input):** Pair any hero class with any of the 7 animated pets.
- **Hemisphere-Aware Seasons (`--hemisphere north|south`):** Accurate automatic calendar seasons for both Northern and Southern Hemispheres.
- **Offline Real-Stats Reload (`--from-stats-json <PATH>`):** Iterate locally on visual overrides using previously exported `--stats-json` files with zero API calls.
- **GitHub Enterprise Server Support (`--api-url` / `GITHUB_GRAPHQL_URL` / `api_url` Action input):** Target custom GraphQL endpoints directly.
- **Upgraded `3×5` Font & Light-Theme Parchment HUD (`--hud-text`):** Added `@`, `_`, `#`, `!`, `,`, `(`, `)`, `'` glyphs, a warm parchment RPG plaque for GitHub Light (`#ffffff`), and optional custom nameplate labels.
- **Deterministic Calendar & Anniversary Easter Eggs (`--no-events` / `events` Action input):** Subtle seasonal accents for GitHub account anniversaries (birthday cake), late October (jack-o'-lantern), late December (festive tent lights), and New Year (sky starbursts).
- **Rich Action Outputs & `stats_json` Input:** Export `hero_class`, `pet`, `biome`, `season`, `fire_tier`, `camp_tier`, `rpg_level`, `current_streak`, and `stats_json` from `action.yml`.
- **Interactive WASM Playground (`crates/git-hearth-wasm` + `web/` + `.github/workflows/pages.yml`):** Live zero-backend GitHub Pages playground powered by WebAssembly.
- **CLI `gallery` Subcommand:** Render all 9 built-in presets plus a combined Dark/Light `gallery.html` sheet.
- **Packaging & Release Automation:** Added `[package.metadata.binstall]` for `cargo-binstall`, automatic floating `v<major>` tag updates when releases are published, `shellcheck` linting on `action.yml`, composite Action CI smoke tests, and golden frame-checksum regression tests.

### Changed
- **Modularized Renderer & Sprites:** Split `src/sprites.rs` and `src/scene.rs` into focused submodules (`src/sprites/` and `src/scene/`) while preserving public API exports.
- **Distinct `Wayfarer` vs `Adventurer` Progression:** Added a wooden trail signpost + cairn for `Wayfarer` (`1–2y`) while reserving the wrought-iron lantern post and warm lantern glow for `Adventurer` (`3–5y`).
- **Cauldron & Steam Layering:** Split `draw_cooking_tripod_frame` and `draw_cooking_cauldron` to eliminate duplicated cauldron pixels and draw rising steam cleanly over tall flames.
- **Faster Rendering & Smaller Assets:** Cached static sky, horizon/terrain/props, and foreground layers across the 24 frames; quantized Dark-mode firelight flicker (3 discrete states) and 5 FPS aurora drift (~24–25% smaller Dark GIFs); enabled lossless indexed-color `PLTE` + `tRNS` PNG encoding (`Compression::High`, `Filter::NoFilter`) for scenes with `<= 255` unique colors; switched per-frame GIF index caching to `HashMap`.

### Fixed
- **GitHub API Resilience:** Added bounded exponential backoff retries (up to 3 attempts, respecting `Retry-After`) for transient `5xx` and network transport failures.
- **Multi-Year GraphQL Clamping:** Clamped multi-year contribution queries to `reference_date` so `--date` snapshots remain temporally accurate.
- **Unauthenticated REST Fallback:** Empty `events/public` responses now reflect dormancy rather than `0` days since last contribution, and the CLI logs a clear notice when running without `GITHUB_TOKEN`.
- **Windows Composite Action Safety:** Stripped trailing `\r` when parsing `Cargo.toml` version in `action.yml` and pushed explicitly with `git push origin HEAD`.

## [1.0.0] - 2026-12-03

- Initial Marketplace release with showcase gallery, prebuilt SHA-256 verified binaries across Linux/macOS/Windows, and hardened split-job workflow support.

## [0.2.0] - 2026-12-03

- Upgraded canvas to panoramic `280×104` (`840×312` at `3×`) with `24×30` hero sprites and `18×15` companion pets.

## [0.1.0] - 2026-12-03

- Initial pure-Rust deterministic 16-bit RPG campfire generator.
