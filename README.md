# git-hearth

[![CI](https://github.com/thimira20011/git-hearth/actions/workflows/ci.yml/badge.svg)](https://github.com/thimira20011/git-hearth/actions/workflows/ci.yml)
[![Release](https://github.com/thimira20011/git-hearth/actions/workflows/release.yml/badge.svg)](https://github.com/thimira20011/git-hearth/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-orange.svg)](LICENSE)

**A deterministic, pure-Rust 16-bit Pixel Retro RPG Campfire generator for GitHub Profile READMEs.**

Every GitHub account gets a unique, seamlessly looping panoramic pixel-art campfire header banner seeded by username and shaped by real contribution history, programming languages, streaks, stars, account age, and calendar seasons — tuned natively for both **GitHub Dark (`#0d1117`)** and **GitHub Light (`#ffffff`)**.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./hearth/hearth-dark.gif" />
    <source media="(prefers-color-scheme: light)" srcset="./hearth/hearth-light.gif" />
    <img alt="GitHub RPG Campfire by git-hearth" src="./hearth/hearth-dark.gif" width="100%" />
  </picture>
</p>

---

## Features

- **7 Language-Derived RPG Hero Classes + Animated Pets:** Your top programming language chooses an animated `24×30` hero and `18×15` companion beside the fire, while your secondary language dyes your fluttering guild banner trim and scarf.
- **5 Dynamic Biomes × 4 Seasons:** Automatic biome selection from your language family (`Forest Clearing`, `Pine Snow`, `Autumn Woods`, `Arcane Ruins`, `Coastal Cliff`) blended with meteorological seasons (`Spring`, `Summer`, `Autumn`, `Winter`) — or override any of them manually.
- **Dual Native-Blending Themes:**
  - **Dark (`hearth-dark.gif` / `.png`):** Starry night dome with 4×4 Bayer dithering, quantized 6-step radial firelight, directional silhouette rim-lighting, twinkling stars, fireflies, shooting stars, and aurora borealis on `#0d1117`.
  - **Light (`hearth-light.gif` / `.png`):** Golden dawn sky with rising sun, drifting cirrus clouds, warm morning highlights, cozy curling smoke, and soft ground shadows on `#ffffff`.
- **Living Contribution Progression:**
  - **Contribution Volume:** Evolves your flame through 5 tiers (`Ember` → `Camp` → `Hearth` → `Blaze` → `Eternal`) and camp shelter through 4 tiers (`Bedroll` → `Pup Tent` → `Adventurer Tent` → `Guild Pavilion`), unlocking a steaming cooking tripod, treasure chest, and class weapon rack.
  - **Streaks & Stars:** Active and longest streaks unlock glowing runestones, shooting stars, and soft/vivid aurora curtains; starred repositories add golden relic glints and constellations.
  - **Account Age & Inactivity Story:** Veteran accounts earn wrought-iron lantern posts and carved runestones; long coding breaks add a poetic mossy mushroom log and a peaceful seated resting pose by banked coals.
- **Pure Rust, Deterministic & Compact:** Zero `unsafe`, zero C/OpenSSL dependencies, panoramic `280×104` native pixel art upscaled `3×` nearest-neighbor to `840×312`, seamless 24-frame (`2.40s` at 10 FPS) GIF89a with shared global palette and dirty-rect delta compression (`< 900 KB` budget).

### RPG Classes & Companion Pets

| Primary Language | Hero Class | Companion Pet | Default Auto-Biome |
| --- | --- | --- | --- |
| Rust | **Forge Knight** | Ferris Crab | Autumn Woods |
| Python, Jupyter, R, Julia | **Arcane Mage** | Owl | Arcane Ruins |
| JavaScript, TypeScript, HTML, CSS, Vue, Svelte | **Shadow Ranger** | Fox | Forest Clearing |
| Go | **Sky Artificer** | Gopher | Coastal Cliff |
| C, C++, Assembly, Zig, CUDA | **Iron Paladin** | Wolf | Pine Snow |
| Java, Kotlin, Scala, C#, Swift, Dart | **Guild Cleric** | Falcon | Autumn Woods |
| Default / Other | **Wandering Bard** | Camp Cat | Forest Clearing |

---

## Add to Your GitHub Profile README

### 1. Embed Full-Width Dual-Theme Header Banner in `README.md`

Place this `<picture>` snippet at the top of your GitHub Profile `README.md` so the panoramic `840×312` campfire spans the full README width and switches seamlessly between Dark and Light themes:

```html
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./hearth/hearth-dark.gif" />
    <source media="(prefers-color-scheme: light)" srcset="./hearth/hearth-light.gif" />
    <img alt="GitHub RPG Campfire by git-hearth" src="./hearth/hearth-dark.gif" width="100%" />
  </picture>
</p>
```

### 2. Recommended: Least-Privilege Split `render` / `publish` Workflow

`git-hearth` defaults to `commit: "false"` so rendering runs with read-only permissions and publishing happens in a separate job that validates `GIF89a` headers and byte sizes before committing:

```yaml
name: Update GitHub Campfire

on:
  schedule:
    - cron: "25 0 * * *" # Daily shortly after UTC midnight
  workflow_dispatch:
  push:
    branches: ["main"]
    paths:
      - ".github/workflows/hearth.yml"

permissions: {}

concurrency:
  group: git-hearth
  cancel-in-progress: true

jobs:
  render:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - name: Generate campfire assets
        uses: thimira20011/git-hearth@v0.2.0
        with:
          username: ${{ github.repository_owner }}
          github_token: ${{ github.token }}
          theme: both
          format: gif
          output_dir: hearth
          commit: "false"

      - name: Upload rendered assets
        uses: actions/upload-artifact@v4
        with:
          name: hearth-assets
          path: |
            hearth/hearth-dark.gif
            hearth/hearth-light.gif
          retention-days: 1
          if-no-files-found: error

  publish:
    needs: [render]
    runs-on: ubuntu-latest
    permissions:
      contents: write
    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Download rendered assets
        uses: actions/download-artifact@v4
        with:
          name: hearth-assets
          path: staged-hearth

      - name: Verify GIF89a headers and install
        shell: bash
        run: |
          set -euo pipefail
          mkdir -p hearth
          for name in hearth-dark.gif hearth-light.gif; do
            src="staged-hearth/${name}"
            test -f "$src" && test ! -L "$src"
            head -c 6 "$src" | grep -qx 'GIF89a'
            bytes="$(wc -c < "$src" | tr -d '[:space:]')"
            test "$bytes" -gt 0 && test "$bytes" -le 5000000
            install -m 644 "$src" "hearth/${name}"
          done

      - name: Commit updated campfire
        shell: bash
        run: |
          set -euo pipefail
          git config user.name "github-actions[bot]"
          git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
          git add -- hearth/hearth-dark.gif hearth/hearth-light.gif
          if git diff --cached --quiet; then
            echo "No changes to commit."
            exit 0
          fi
          git commit -m "chore(hearth): update campfire scene"
          git push origin HEAD:main
```

### 3. Quickstart: Simple Single-Job Workflow

Prefer a compact setup? Pass `commit: "true"` and grant `contents: write`:

```yaml
name: Update GitHub Campfire

on:
  schedule:
    - cron: "25 0 * * *"
  workflow_dispatch:

permissions:
  contents: write

concurrency:
  group: git-hearth
  cancel-in-progress: true

jobs:
  hearth:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: thimira20011/git-hearth@v0.2.0
        with:
          theme: both
          format: both
          output_dir: hearth
          commit: "true"
```

### Action Inputs & Outputs

| Input | Default | Description |
| --- | --- | --- |
| `username` | `${{ github.repository_owner }}` | GitHub username to visualize |
| `github_token` | `${{ github.token }}` | Token for GitHub GraphQL API |
| `theme` | `both` | `dark`, `light`, or `both` |
| `format` | `both` | `gif`, `png`, or `both` |
| `biome` | `auto` | `auto`, `forest-clearing`, `pine-snow`, `autumn-woods`, `arcane-ruins`, `coastal-cliff` |
| `season` | `auto` | `auto`, `spring`, `summer`, `autumn`, `winter` |
| `hero_class` | `auto` | `auto`, `forge-knight`, `arcane-mage`, `shadow-ranger`, `sky-artificer`, `iron-paladin`, `guild-cleric`, `wandering-bard` |
| `scale` | `3` | Nearest-neighbor upscale factor (`1..4`; `3` = `840×312`) |
| `hud` | `false` | Draw subtle `3×5` pixel RPG nameplate badge |
| `no_frame` | `false` | Disable rounded transparent corner mask and 1px border |
| `output_dir` | `hearth` | Destination folder inside the repository |
| `prefix` | `hearth` | Output filename prefix |
| `commit` | `false` | Auto-commit and push changed assets (`true`/`false`) |
| `commit_message` | `chore(hearth): update campfire scene` | Commit message when `commit` is `true` |

Outputs: `dark_gif`, `dark_png`, `light_gif`, `light_png`.

---

## CLI Usage

Build from source (requires Rust `1.85+`):

```bash
cargo build --release
```

List offline showcase presets:

```bash
git-hearth presets
```

Render an offline mock scene with a Dark/Light HTML preview:

```bash
git-hearth generate \
  --mock rust-veteran \
  --date 2026-06-15 \
  --hud \
  --preview-html \
  --output-dir preview \
  --verbose
```

Render your live GitHub profile campfire:

```bash
GITHUB_TOKEN=ghp_your_token git-hearth generate \
  --user thimira20011 \
  --theme both \
  --format both \
  --output-dir hearth \
  --stats-json hearth/stats.json \
  --verbose
```

### Key CLI Flags (`git-hearth generate`)

| Flag | Default | Description |
| --- | --- | --- |
| `-u, --user <LOGIN>` | required unless `--mock` | GitHub login used to fetch stats and seed the world |
| `--token <TOKEN>` | `env: GITHUB_TOKEN` | GitHub PAT or Actions token for GraphQL API |
| `--theme <THEME>` | `both` | `dark`, `light`, or `both` |
| `--format <FMT>` | `both` | `gif`, `png`, or `both` |
| `--biome <BIOME>` | `auto` | Override biome or auto-derive from primary language |
| `--season <SEASON>` | `auto` | Override season or auto-derive from UTC month |
| `--class <CLASS>` | `auto` | Override hero class & companion pet |
| `--mock <PRESET>` | `None` | Offline preset (`rust-veteran`, `python-mage`, `js-ranger`, `go-artificer`, `cpp-paladin`, `java-cleric`, `newcomer`, `dormant-bard`, `eternal-legend`) |
| `--date <YYYY-MM-DD>` | today (UTC) | Explicit reference date for deterministic CI/snapshots |
| `--scale <N>` | `3` | Nearest-neighbor upscale factor (`1..=4`; `3` = `840×312`) |
| `--hud` | `false` | Enable `3×5` retro RPG nameplate in bottom-left corner |
| `--no-frame` | `false` | Disable rounded transparent corners and diorama border |
| `-o, --output-dir <DIR>` | `.` | Destination directory |
| `--prefix <NAME>` | `hearth` | Output filename prefix |
| `--preview-html` | `false` | Write `<output-dir>/preview.html` comparing `#0d1117` & `#ffffff` |
| `--stats-json <PATH>` | `None` | Export resolved `GitHubStats`, `CampWorld`, and artifact metadata |
| `-v, --verbose` | `false` | Print resolved world summary and encoded byte sizes to `stderr` |

---

## Development & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

---

## License

MIT License — Copyright (c) 2026 Thimira Niranjaya. See [LICENSE](LICENSE).
