import init, {
  parse_rest_stats_json,
  render_gif_bytes,
  render_png_bytes,
  resolve_world_json,
} from "./pkg/git_hearth_wasm.js";

const el = (id) => document.getElementById(id);

const state = {
  ready: false,
  customStats: null,
  activeTab: "workflow",
  urls: { dark: null, light: null },
  bytes: { darkGif: null, lightGif: null },
};

function todayIso() {
  return new Date().toISOString().slice(0, 10);
}

function setStatus(message, isError = false) {
  const node = el("status");
  node.textContent = message;
  node.classList.toggle("error", isError);
}

function formatSize(bytes) {
  return `${(bytes / 1024).toFixed(1)} KB`;
}

function readConfig(theme) {
  const optOrNull = (id) => {
    const val = el(id).value;
    return val === "auto" ? null : val;
  };
  const hudText = el("hud-text").value.trim();
  const username = el("username").value.trim();

  return {
    preset: state.customStats ? null : el("preset").value,
    username: username || null,
    stats: state.customStats,
    date: el("date").value || todayIso(),
    theme,
    biome: optOrNull("biome"),
    season: optOrNull("season"),
    hemisphere: el("hemisphere").value,
    hero_class: optOrNull("hero-class"),
    pet: optOrNull("pet"),
    framed: el("framed").checked,
    show_hud: el("hud").checked || hudText.length > 0,
    hud_text: hudText || null,
    enable_events: el("events").checked,
    scale: Number(el("scale").value) || 3,
  };
}

function renderWorldPills(world) {
  const pills = [
    `@${world.username}`,
    `Lv.${world.rpg_level}`,
    `class: ${world.hero_class}`,
    `pet: ${world.pet}`,
    `biome: ${world.biome}`,
    `season: ${world.season}`,
    `fire: ${world.fire_tier}`,
    `camp: ${world.camp_tier}`,
    `streak: ${world.current_streak}d`,
  ];
  if (world.special_event && world.special_event !== "none") {
    pills.push(`event: ${world.special_event}`);
  }
  const container = el("world-pills");
  container.replaceChildren(
    ...pills.map((label) => {
      const span = document.createElement("span");
      span.className = "pill";
      span.textContent = label;
      return span;
    }),
  );
}

function buildWorkflowSnippet() {
  const lines = [
    "name: Update GitHub Campfire",
    "",
    "on:",
    "  schedule:",
    '    - cron: "25 0 * * *"',
    "  workflow_dispatch:",
    "",
    "permissions:",
    "  contents: write",
    "",
    "jobs:",
    "  hearth:",
    "    runs-on: ubuntu-latest",
    "    steps:",
    "      - uses: actions/checkout@v4",
    "      - uses: thimira20011/git-hearth@v1",
    "        with:",
    "          username: ${{ github.repository_owner }}",
    "          github_token: ${{ github.token }}",
    "          theme: both",
    "          format: gif",
  ];

  const biome = el("biome").value;
  const season = el("season").value;
  const hemisphere = el("hemisphere").value;
  const heroClass = el("hero-class").value;
  const pet = el("pet").value;
  const scale = el("scale").value;
  const hud = el("hud").checked;
  const hudText = el("hud-text").value.trim();
  const framed = el("framed").checked;
  const events = el("events").checked;

  if (biome !== "auto") lines.push(`          biome: ${biome}`);
  if (season !== "auto") lines.push(`          season: ${season}`);
  if (hemisphere !== "north") lines.push(`          hemisphere: ${hemisphere}`);
  if (heroClass !== "auto") lines.push(`          hero_class: ${heroClass}`);
  if (pet !== "auto") lines.push(`          pet: ${pet}`);
  if (scale !== "3") lines.push(`          scale: '${scale}'`);
  if (hud) lines.push("          hud: 'true'");
  if (hudText) lines.push(`          hud_text: ${JSON.stringify(hudText)}`);
  if (!framed) lines.push("          no_frame: 'true'");
  if (!events) lines.push("          events: 'false'");

  lines.push("          commit: 'true'");
  return lines.join("\n");
}

function buildReadmeSnippet() {
  return [
    '<p align="center">',
    "  <picture>",
    '    <source media="(prefers-color-scheme: dark)" srcset="./hearth/hearth-dark.gif" />',
    '    <source media="(prefers-color-scheme: light)" srcset="./hearth/hearth-light.gif" />',
    '    <img alt="GitHub RPG Campfire by git-hearth" src="./hearth/hearth-dark.gif" width="100%" />',
    "  </picture>",
    "</p>",
  ].join("\n");
}

function updateSnippet() {
  el("snippet-code").textContent =
    state.activeTab === "workflow" ? buildWorkflowSnippet() : buildReadmeSnippet();
}

function updatePreviews() {
  if (!state.ready) return;
  const t0 = performance.now();
  try {
    const darkCfg = readConfig("dark");
    const lightCfg = readConfig("light");

    const world = JSON.parse(resolve_world_json(JSON.stringify(darkCfg)));
    renderWorldPills(world);

    const darkGif = render_gif_bytes(JSON.stringify(darkCfg));
    const lightGif = render_gif_bytes(JSON.stringify(lightCfg));

    state.bytes.darkGif = darkGif;
    state.bytes.lightGif = lightGif;

    if (state.urls.dark) URL.revokeObjectURL(state.urls.dark);
    if (state.urls.light) URL.revokeObjectURL(state.urls.light);

    state.urls.dark = URL.createObjectURL(new Blob([darkGif], { type: "image/gif" }));
    state.urls.light = URL.createObjectURL(new Blob([lightGif], { type: "image/gif" }));

    el("preview-dark").src = state.urls.dark;
    el("preview-light").src = state.urls.light;
    el("dark-meta").textContent = `GIF89a · ${formatSize(darkGif.length)}`;
    el("light-meta").textContent = `GIF89a · ${formatSize(lightGif.length)}`;

    updateSnippet();
    const elapsed = Math.round(performance.now() - t0);
    setStatus(`Rendered both themes locally in ${elapsed} ms.`);
  } catch (err) {
    setStatus(`Render error: ${err}`, true);
  }
}

function downloadBlob(bytes, mime, filename) {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function loadGitHubProfile() {
  const login = el("username").value.trim();
  if (!login) {
    state.customStats = null;
    updatePreviews();
    return;
  }
  setStatus(`Fetching public GitHub profile for @${login}…`);
  try {
    const encoded = encodeURIComponent(login);
    const [userRes, reposRes, eventsRes] = await Promise.all([
      fetch(`https://api.github.com/users/${encoded}`),
      fetch(`https://api.github.com/users/${encoded}/repos?per_page=100&type=owner&sort=updated`),
      fetch(`https://api.github.com/users/${encoded}/events/public?per_page=100`),
    ]);

    if (!userRes.ok) {
      throw new Error(`GitHub API returned HTTP ${userRes.status} for @${login}`);
    }
    const userJson = await userRes.text();
    const reposJson = reposRes.ok ? await reposRes.text() : "[]";
    const eventsJson = eventsRes.ok ? await eventsRes.text() : null;
    const refDate = el("date").value || todayIso();

    const parsed = parse_rest_stats_json(userJson, reposJson, eventsJson, login, refDate);
    state.customStats = JSON.parse(parsed);
    updatePreviews();
  } catch (err) {
    setStatus(`Could not load @${login}: ${err.message || err}`, true);
  }
}

async function main() {
  el("date").value = todayIso();

  try {
    await init();
    state.ready = true;
  } catch (err) {
    setStatus(
      `WASM bundle not built yet (${err}). Run: wasm-pack build crates/git-hearth-wasm --target web --out-dir ../../web/pkg`,
      true,
    );
    updateSnippet();
    return;
  }

  for (const id of [
    "preset",
    "biome",
    "season",
    "hemisphere",
    "date",
    "hero-class",
    "pet",
    "scale",
    "hud",
    "hud-text",
    "framed",
    "events",
  ]) {
    el(id).addEventListener("input", () => {
      if (id === "preset") {
        state.customStats = null;
      }
      updatePreviews();
    });
  }

  el("load-github").addEventListener("click", loadGitHubProfile);
  el("username").addEventListener("keydown", (event) => {
    if (event.key === "Enter") loadGitHubProfile();
  });

  el("download-dark-gif").addEventListener("click", () => {
    if (state.bytes.darkGif) downloadBlob(state.bytes.darkGif, "image/gif", "hearth-dark.gif");
  });
  el("download-light-gif").addEventListener("click", () => {
    if (state.bytes.lightGif) downloadBlob(state.bytes.lightGif, "image/gif", "hearth-light.gif");
  });
  el("download-dark-png").addEventListener("click", () => {
    const bytes = render_png_bytes(JSON.stringify(readConfig("dark")));
    downloadBlob(bytes, "image/png", "hearth-dark.png");
  });
  el("download-light-png").addEventListener("click", () => {
    const bytes = render_png_bytes(JSON.stringify(readConfig("light")));
    downloadBlob(bytes, "image/png", "hearth-light.png");
  });

  el("tab-workflow").addEventListener("click", () => {
    state.activeTab = "workflow";
    el("tab-workflow").classList.add("active");
    el("tab-readme").classList.remove("active");
    updateSnippet();
  });
  el("tab-readme").addEventListener("click", () => {
    state.activeTab = "readme";
    el("tab-readme").classList.add("active");
    el("tab-workflow").classList.remove("active");
    updateSnippet();
  });
  el("copy-snippet").addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(el("snippet-code").textContent);
      el("copy-snippet").textContent = "Copied!";
      setTimeout(() => {
        el("copy-snippet").textContent = "Copy";
      }, 1500);
    } catch {
      setStatus("Clipboard copy blocked by browser.", true);
    }
  });

  updatePreviews();
}

main();
