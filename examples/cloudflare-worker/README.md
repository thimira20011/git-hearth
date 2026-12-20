# Dynamic Edge Endpoint (Cloudflare Worker Template)

Prefer a dynamic URL in your GitHub Profile README without daily bot commits?
Because `git-hearth` compiles sans-IO to `wasm32-unknown-unknown`, you can deploy `crates/git-hearth-wasm` directly on Cloudflare Workers with edge caching.

## Quick Setup

1. Build the WASM bundle targeting bundlers:
   ```bash
   wasm-pack build ../../crates/git-hearth-wasm \
     --release \
     --target bundler \
     --out-dir ../../examples/cloudflare-worker/pkg
   ```
2. Preview locally or deploy with Wrangler:
   ```bash
   npx wrangler dev
   npx wrangler deploy
   ```
3. Embed in your GitHub Profile `README.md`:
   ```html
   <picture>
     <source media="(prefers-color-scheme: dark)" srcset="https://your-worker.workers.dev/?user=octocat&theme=dark&format=gif" />
     <source media="(prefers-color-scheme: light)" srcset="https://your-worker.workers.dev/?user=octocat&theme=light&format=gif" />
     <img alt="GitHub RPG Campfire" src="https://your-worker.workers.dev/?user=octocat&theme=dark&format=gif" width="100%" />
   </picture>
   ```

## Query Parameters

| Param | Default | Values |
| --- | --- | --- |
| `user` | `octocat` | GitHub username |
| `theme` | `dark` | `dark`, `light` |
| `format` | `gif` | `gif`, `apng`, `png` |
| `palette` | `default` | `default`, `catppuccin-mocha`, `tokyo-night`, `dracula`, `gruvbox`, `nord` |
| `weather` | `auto` | `auto`, `clear`, `rain`, `mist`, `meteor` |
| `biome` | `auto` | `auto`, `forest-clearing`, `pine-snow`, `autumn-woods`, `arcane-ruins`, `coastal-cliff` |
| `pet` | `auto` | `auto`, `ferris-crab`, `owl`, `fox`, `gopher`, `wolf`, `falcon`, `camp-cat` |
| `hud` | `false` | `true`, `false` |
| `scale` | `3` | `1..4` |

Set an optional `GITHUB_TOKEN` Worker secret (`wrangler secret put GITHUB_TOKEN`) to raise GitHub API rate limits.
