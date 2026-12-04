# Contributing to `git-hearth`

Thank you for your interest in contributing to `git-hearth`! Every contribution—from new language mappings and pixel-art pets to bug fixes and docs—is welcome.

## Development Setup

`git-hearth` targets **Rust 1.85+** (Edition 2024) with `#![forbid(unsafe_code)]` and strict Clippy lints (`pedantic`, `correctness = deny`).

```bash
# Format check
cargo fmt --all -- --check

# Lint entire workspace (CLI + WASM bindings)
cargo clippy --workspace --all-targets -- -D warnings

# Run all unit & integration tests
cargo test --workspace --all-targets
cargo test --lib --no-default-features

# Optional: verify WebAssembly build
rustup target add wasm32-unknown-unknown
cargo check -p git-hearth-wasm --target wasm32-unknown-unknown
```

To visually inspect all 9 showcase presets locally on GitHub Dark (`#0d1117`) and GitHub Light (`#ffffff`):

```bash
cargo run -- gallery --date 2026-06-15 --output-dir gallery --verbose
# Open gallery/gallery.html in your browser
```

## Architecture Overview

- `src/languages.rs` — Single registry mapping GitHub language names to `(HeroClass, Biome, accent Rgba8)`.
- `src/model.rs` — Domain enums, `GitHubStats`, `WorldOverrides`, `CampWorld`, and deterministic calendar/event rules.
- `src/palette.rs` — Hue-shifted 16-bit Dark & Light palettes, warm firelight ramp, and 4×4 Bayer dithering.
- `src/canvas.rs` — Native `280×104` `RGBA8` pixel buffer with per-pixel `LayerTag` for directional rim-lighting.
- `src/sprites/` — Compile-time checked ASCII sprite grids (`heroes.rs`, `pets.rs`), shelters (`shelters.rs`), props (`props.rs`), and `3×5` bitmap font (`font.rs`).
- `src/scene/` — 10-layer seamless 24-frame renderer with static-layer caching (`mod.rs`, `sky.rs`, `horizon.rs`, `terrain.rs`, `hearth.rs`, `particles.rs`, `hud.rs`).
- `src/encode.rs` — Sans-IO lossless indexed/RGBA PNG encoder and delta-compressed global-palette `GIF89a` encoder.
- `src/github.rs` — GraphQL v4 + public REST fallback client with retry/backoff and offline fixtures.
- `crates/git-hearth-wasm/` + `web/` — WebAssembly bindings and static GitHub Pages interactive playground.

## Adding a Language Mapping

All language mappings live in [`src/languages.rs`](src/languages.rs). Add an entry in `lookup_language` returning `(HeroClass, Biome, 0xRR_GG_BB)` and add a unit test confirming case-insensitive resolution.

## Pixel-Art & Animation Guidelines

1. **Seamless 24-frame loops:** Every animation period MUST evenly divide `FRAME_COUNT` (`24`) — valid periods are `2`, `3`, `4`, `6`, `8`, `12`, and `24`. Frame `24` must equal Frame `0` pixel-for-pixel.
2. **Hero grids (`24×30` in `src/sprites/heroes.rs`):**
   - Verified at compile time via `assert_grid_width`.
   - Rows `0..20` breathe (`+1px` on exhale); rows `20..30` remain grounded.
   - Glyphs: `.` transparent, `o` outline, `s`/`k` skin/shadow, `d`/`m`/`l` primary dark/mid/light, `t`/`T` trim, `g`/`G` metal, `x`/`X` class detail, `c`/`C` secondary-language scarf accent, `h`/`u` hair/leather, `w` white, `f` flame gold, `e`/`i` blinking eyes, `b` boots.
3. **Pet grids (`18×15` in `src/sprites/pets.rs`):**
   - Two pose frames (`_A`, `_B`) facing left toward the campfire.
   - Glyphs: `.` transparent, `o` outline, `d`/`m`/`l` body dark/mid/light, `a` accent, `w` white, `p` pink, `u`/`U` perch wood, `e`/`E` blinking eyes.
4. **Determinism & no `unsafe`:** Never use `HashMap` iteration order for output layout, never introduce `unsafe`, and always verify `gate1`–`gate6` in `tests/integration.rs`.
