<div align="center">

# git-hearth

**Turn your GitHub activity into a living 16-bit pixel RPG campfire for your Profile README.**

[![CI](https://img.shields.io/github/actions/workflow/status/thimira20011/git-hearth/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/thimira20011/git-hearth/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/thimira20011/git-hearth?style=flat-square&color=orange)](https://github.com/thimira20011/git-hearth/releases)
[![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](https://github.com/thimira20011/git-hearth/blob/main/LICENSE)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/hearth-dark.gif" />
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/hearth-light.gif" />
    <img alt="git-hearth panoramic 16-bit pixel RPG campfire banner" src="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/hearth-dark.gif" width="100%" />
  </picture>
</p>

*Deterministic, pure-Rust panoramic `840×312` pixel art — natively tuned for **GitHub Dark (`#0d1117`)** and **GitHub Light (`#ffffff`)**.*

</div>

---

## Showcase Gallery

Every GitHub account seeds a deterministic campfire scene shaped by your primary and secondary languages, contribution history, streaks, stars, account age, and calendar season.

<table width="100%">
  <tr>
    <td width="50%" align="center">
      <img src="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/rust-knight.gif" alt="Forge Knight and Ferris Crab in Autumn Woods" width="100%" />
      <br />
      <strong>Forge Knight + Ferris Crab</strong> · Autumn Woods
    </td>
    <td width="50%" align="center">
      <img src="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/python-mage.gif" alt="Arcane Mage and Owl in Arcane Ruins with HUD" width="100%" />
      <br />
      <strong>Arcane Mage + Owl</strong> · Arcane Ruins + <code>--hud</code>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/go-artificer-light.gif" alt="Sky Artificer and Gopher on Coastal Cliff at Dawn" width="100%" />
      <br />
      <strong>Sky Artificer + Gopher</strong> · Coastal Cliff Dawn
    </td>
    <td width="50%" align="center">
      <img src="https://raw.githubusercontent.com/thimira20011/git-hearth/main/assets/cpp-paladin.gif" alt="Iron Paladin and Wolf in Pine Snow Peaks" width="100%" />
      <br />
      <strong>Iron Paladin + Wolf</strong> · Pine Snow Peaks
    </td>
  </tr>
</table>

> **Zero `unsafe`, zero C/OpenSSL dependencies:** Native `280×104` pixel art upscaled `3×` nearest-neighbor to `840×312`, encoded as a seamless 24-frame (`2.40s` at 10 FPS) GIF89a with a shared global palette and dirty-rect delta compression. Prebuilt SHA-256 verified binaries run automatically in GitHub Actions on Linux, macOS, and Windows.

---

## Quick Start

Add a daily-updating campfire banner to your GitHub Profile repository (`<username>/<username>`) in two minutes.

### Step 1: Embed the Dual-Theme Banner in Your Profile `README.md`

```html
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./hearth/hearth-dark.gif" />
    <source media="(prefers-color-scheme: light)" srcset="./hearth/hearth-light.gif" />
    <img alt="GitHub RPG Campfire by git-hearth" src="./hearth/hearth-dark.gif" width="100%" />
  </picture>
</p>
```

### Step 2: Choose a GitHub Actions Workflow

Save either workflow below as `.github/workflows/hearth.yml` in your `<username>/<username>` repository, then trigger it once from the **Actions** tab.

#### Option A — Simple Single-Job Setup (`commit: 'true'`)

Compact all-in-one workflow that renders and commits updated campfire assets in a single job:

```yaml
name: Update GitHub Campfire

on:
  schedule:
    - cron: "25 0 * * *" # Daily shortly after UTC midnight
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

      - name: Generate and commit campfire
        uses: thimira20011/git-hearth@v1.0.0
        with:
          username: ${{ github.repository_owner }}
          github_token: ${{ github.token }}
          theme: both
          format: gif
          output_dir: hearth
          commit: 'true'
```

#### Option B — Hardened Least-Privilege Split Workflow (Recommended)

`git-hearth` defaults to `commit: 'false'` so rendering runs with read-only permissions (`contents: read`), while a separate `publish` job verifies `GIF89a` magic headers and file sizes before writing to the repository:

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
        uses: thimira20011/git-hearth@v1.0.0
        with:
          username: ${{ github.repository_owner }}
          github_token: ${{ github.token }}
          theme: both
          format: gif
          output_dir: hearth
          commit: 'false'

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

---

## How Your GitHub Activity Shapes the Camp

### Stats → World Progression

| GitHub Signal | Camp Visual Effect |
| --- | --- |
| **Contribution Score** (`max(last_year, total / 4)`) | Evolves fire through 5 tiers (`Ember` `<50` → `Camp` `50+` → `Hearth` `300+` → `Blaze` `1000+` → `Eternal` `2500+`) and shelter through 4 tiers (`Bedroll` → `Pup Tent` → `Adventurer Tent` → `Guild Pavilion`). Unlocks cooking tripod & treasure chest at `Hearth`, and open gleaming chest & weapon rack at `Blaze`. |
| **Commit Streaks** (current & longest) | Boosts flame height & rising embers; unlocks shooting stars (`7d` current / `21d` longest), glowing runestones (Veteran + `3d` streak), soft aurora (`14d` / `30d`), and vivid dual-band aurora (`30d` / `60d`). |
| **Repository Stars** (owned non-forks) | Unlocks golden star relic glints at `100+` stars and a grand diamond constellation in the night sky at `1,000+` stars. |
| **Account Age** | Progresses veteran monuments: `Newcomer` (`<1y`), `Wayfarer` (`1–2y`), `Adventurer` (`3–5y`, wrought-iron lantern post), `Veteran` (`6–9y`, carved runestone), and `Elder` (`10+y`, ornate lantern, ancient runestone & elder tree). |
| **Coding Breaks & Rest** | Tells a peaceful story instead of punishing breaks: mossy mushroom log (`14+d` gap), drifting memory leaves (`30+d` gap), cozy banked smoke (`7+d` since last commit), and seated resting hero (`21+d`). |
| **Primary & Secondary Languages** | Primary language selects your animated `24×30` hero class, `18×15` companion pet, and default biome; secondary language dyes your fluttering guild banner trim and scarf accent. |
| **Dual Themes** (`dark` / `light`) | **Dark (`#0d1117`):** Starry night sky with 4×4 Bayer dithering, quantized 6-step radial firelight, silhouette rim-lighting, fireflies, shooting stars, and aurora. **Light (`#ffffff`):** Golden sunrise sky, drifting cirrus clouds, curling campfire smoke, and warm morning highlights. |

### 7 Hero Classes & Companion Pets

| Primary Language | Hero Class (`hero_class`) | Companion Pet | Default Auto-Biome |
| --- | --- | --- | --- |
| Rust | **Forge Knight** (`forge-knight`) | Ferris Crab | Autumn Woods |
| Python, Jupyter, R, Julia | **Arcane Mage** (`arcane-mage`) | Owl | Arcane Ruins |
| JavaScript, TypeScript, HTML, CSS, SCSS, Vue, Svelte | **Shadow Ranger** (`shadow-ranger`) | Fox | Forest Clearing |
| Go | **Sky Artificer** (`sky-artificer`) | Gopher | Coastal Cliff |
| C, C++, Assembly, Zig, CUDA | **Iron Paladin** (`iron-paladin`) | Wolf | Pine Snow |
| Java, Kotlin, Scala, C#, Swift, Dart | **Guild Cleric** (`guild-cleric`) | Falcon | Autumn Woods |
| Default / Other | **Wandering Bard** (`wandering-bard`) | Camp Cat | Forest Clearing |

### 5 Biomes × 4 Seasons

| Biome (`biome`) | Atmospheric Landmarks | Auto-Mapped Languages |
| --- | --- | --- |
| **Forest Clearing** (`forest-clearing`) | Rolling hills, mossy granite boulders, oak & pine treeline | JS/TS/Web & default |
| **Pine Snow** (`pine-snow`) | Jagged snow-capped alpine peaks and frosted conifers | C, C++, Zig, Assembly, Shell, CUDA |
| **Autumn Woods** (`autumn-woods`) | Layered valley hills with crimson and golden maple canopies | Rust, Java, Kotlin, Scala, C# |
| **Arcane Ruins** (`arcane-ruins`) | Weathered monolithic arches, ancient flagstones, mana motes | Python, Haskell, Elixir, OCaml, Clojure, Julia, R |
| **Coastal Cliff** (`coastal-cliff`) | Highland cliff overlooking shimmering sea and a distant lighthouse | Go, Swift, Dart, Lua |

**Seasons (`season`):** Automatically derived from UTC calendar month — **Spring** (`Mar–May`, blossoms & fresh meadow), **Summer** (`Jun–Aug`, lush greens & fireflies), **Autumn** (`Sep–Nov`, amber foliage & drifting leaves), and **Winter** (`Dec–Feb`, frost, falling snow & crisp skies) — or override any biome/season manually.

---

## Action Inputs & Outputs

### Inputs

| Input | Default | Description |
| --- | --- | --- |
| `username` | `${{ github.repository_owner }}` | GitHub username to visualize |
| `github_token` | `${{ github.token }}` | GitHub token for GraphQL contribution calendar access |
| `theme` | `both` | Theme to render: `dark`, `light`, or `both` |
| `format` | `both` | Output format: `gif`, `png`, or `both` |
| `biome` | `auto` | `auto`, `forest-clearing`, `pine-snow`, `autumn-woods`, `arcane-ruins`, or `coastal-cliff` |
| `season` | `auto` | `auto`, `spring`, `summer`, `autumn`, or `winter` |
| `hero_class` | `auto` | `auto`, `forge-knight`, `arcane-mage`, `shadow-ranger`, `sky-artificer`, `iron-paladin`, `guild-cleric`, or `wandering-bard` |
| `scale` | `3` | Nearest-neighbor upscale factor (`1..4`; `3` = `840×312`) |
| `hud` | `false` | Draw subtle `3×5` retro RPG nameplate badge (`true`/`false`) |
| `no_frame` | `false` | Disable rounded transparent corner mask and 1px diorama border (`true`/`false`) |
| `output_dir` | `hearth` | Output directory inside the repository |
| `prefix` | `hearth` | Output filename prefix (`<prefix>-dark.gif`, etc.) |
| `commit` | `false` | Auto-commit and push changed assets (`true`/`false`; keep `false` for split render/publish jobs) |
| `commit_message` | `chore(hearth): update campfire scene` | Git commit message when `commit` is `true` |

### Outputs

| Output | Description |
| --- | --- |
| `dark_gif` | Path to generated dark-theme GIF (if rendered) |
| `dark_png` | Path to generated dark-theme PNG (if rendered) |
| `light_gif` | Path to generated light-theme GIF (if rendered) |
| `light_png` | Path to generated light-theme PNG (if rendered) |

---

## Local CLI Usage

Download a prebuilt binary from [GitHub Releases](https://github.com/thimira20011/git-hearth/releases) (Linux x64/ARM64 musl, macOS x64/ARM64, Windows x64) or build locally with Rust `1.85+`:

```bash
cargo build --release
```

List built-in offline showcase presets:

```bash
git-hearth presets
```

Render an offline mock scene with a side-by-side Dark/Light HTML preview:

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

### CLI Reference (`git-hearth generate`)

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
| `--no-frame` | `false` | Disable rounded transparent corners and 1px diorama border |
| `-o, --output-dir <DIR>` | `.` | Destination directory (created automatically if missing) |
| `--prefix <NAME>` | `hearth` | Output filename prefix |
| `--preview-html` | `false` | Write `<output-dir>/preview.html` comparing `#0d1117` & `#ffffff` |
| `--stats-json <PATH>` | `None` | Export resolved `GitHubStats`, `CampWorld`, and artifact metadata |
| `-v, --verbose` | `false` | Print resolved world summary and encoded byte sizes to `stderr` |

---

## Verification & Building from Source

Requires Rust `1.85+` (Edition 2024):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

---

## License

MIT License — Copyright (c) 2026 Thimira Niranjaya. See [LICENSE](https://github.com/thimira20011/git-hearth/blob/main/LICENSE).
