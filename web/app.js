const el = (id) => document.getElementById(id);

const state = {
  ready: false,
  customStats: null,
  activeTab: "workflow",
  paused: false,
  frameIndex: 0,
  urls: { dark: null, light: null },
  bytes: { darkGif: null, lightGif: null },
  renderSeq: 0,
  debounceTimer: null,
};

let worker = null;
let nextMsgId = 1;
const pendingCalls = new Map();

function callWorker(type, payload = {}) {
  return new Promise((resolve, reject) => {
    const id = nextMsgId++;
    pendingCalls.set(id, { resolve, reject });
    worker.postMessage({ id, type, payload });
  });
}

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
    palette: el("palette").value,
    weather: el("weather").value,
    framed: el("framed").checked,
    show_hud: el("hud").checked || hudText.length > 0,
    hud_text: hudText || null,
    enable_events: el("events").checked,
    scale: Number(el("scale").value) || 3,
  };
}

function syncUrlParams() {
  const params = new URLSearchParams();
  const setIf = (key, val, def) => {
    if (val && val !== def) params.set(key, val);
  };
  setIf("preset", el("preset").value, "rust-veteran");
  setIf("user", el("username").value.trim(), "");
  setIf("biome", el("biome").value, "auto");
  setIf("season", el("season").value, "auto");
  setIf("hemisphere", el("hemisphere").value, "north");
  setIf("class", el("hero-class").value, "auto");
  setIf("pet", el("pet").value, "auto");
  setIf("palette", el("palette").value, "default");
  setIf("weather", el("weather").value, "auto");
  setIf("scale", el("scale").value, "3");
  setIf("hud_text", el("hud-text").value.trim(), "");
  if (el("hud").checked) params.set("hud", "1");
  if (!el("framed").checked) params.set("framed", "0");
  if (!el("events").checked) params.set("events", "0");
  if (el("include-org-repos").checked) params.set("org", "1");

  const qs = params.toString();
  const nextUrl = qs ? `${window.location.pathname}?${qs}` : window.location.pathname;
  window.history.replaceState(null, "", nextUrl);
}

function applyUrlParams() {
  const params = new URLSearchParams(window.location.search);
  const setSelect = (id, key) => {
    const val = params.get(key);
    if (!val) return;
    const node = el(id);
    if ([...node.options].some((opt) => opt.value === val)) {
      node.value = val;
    }
  };
  setSelect("preset", "preset");
  setSelect("biome", "biome");
  setSelect("season", "season");
  setSelect("hemisphere", "hemisphere");
  setSelect("hero-class", "class");
  setSelect("pet", "pet");
  setSelect("palette", "palette");
  setSelect("weather", "weather");
  setSelect("scale", "scale");

  if (params.get("user")) el("username").value = params.get("user");
  if (params.get("date")) el("date").value = params.get("date");
  if (params.get("hud_text")) el("hud-text").value = params.get("hud_text");
  if (params.get("hud") === "1" || params.get("hud") === "true") el("hud").checked = true;
  if (params.get("framed") === "0" || params.get("framed") === "false") el("framed").checked = false;
  if (params.get("events") === "0" || params.get("events") === "false") el("events").checked = false;
  if (params.get("org") === "1" || params.get("org") === "true") el("include-org-repos").checked = true;
}

function syncSlidersFromStats(stats) {
  if (!stats) return;
  const setSlider = (sliderId, labelId, value, max) => {
    const clamped = Math.max(0, Math.min(max, Number(value) || 0));
    el(sliderId).value = String(clamped);
    el(labelId).textContent = String(clamped);
  };
  setSlider("stat-contribs", "val-contribs", stats.contributions_last_year, 4000);
  setSlider("stat-streak", "val-streak", stats.current_streak, 90);
  setSlider("stat-stars", "val-stars", stats.total_stars, 2000);
  setSlider("stat-age", "val-age", stats.account_age_years, 15);
  setSlider("stat-prs", "val-prs", stats.pr_count ?? 0, 60);
  setSlider("stat-reviews", "val-reviews", stats.review_count ?? 0, 80);
  setSlider("stat-rest", "val-rest", stats.days_since_last_contribution, 40);
}

async function ensureSandboxStats() {
  if (state.customStats) return state.customStats;
  const { statsJson } = await callWorker("presetStats", { preset: el("preset").value });
  state.customStats = JSON.parse(statsJson);
  return state.customStats;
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
  if (world.palette && world.palette !== "default") {
    pills.push(`palette: ${world.palette}`);
  }
  if (world.weather && world.weather !== "auto") {
    pills.push(`weather: ${world.weather}`);
  }
  if (world.has_quest_board) pills.push("trophy: quest-board");
  if (world.has_scroll_lectern) pills.push("trophy: scroll-lectern");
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

function collectActionOptionLines(indent) {
  const lines = [];
  const biome = el("biome").value;
  const season = el("season").value;
  const hemisphere = el("hemisphere").value;
  const heroClass = el("hero-class").value;
  const pet = el("pet").value;
  const palette = el("palette").value;
  const weather = el("weather").value;
  const scale = el("scale").value;
  const hud = el("hud").checked;
  const hudText = el("hud-text").value.trim();
  const framed = el("framed").checked;
  const events = el("events").checked;
  const includeOrg = el("include-org-repos").checked;

  if (biome !== "auto") lines.push(`${indent}biome: ${biome}`);
  if (season !== "auto") lines.push(`${indent}season: ${season}`);
  if (hemisphere !== "north") lines.push(`${indent}hemisphere: ${hemisphere}`);
  if (heroClass !== "auto") lines.push(`${indent}hero_class: ${heroClass}`);
  if (pet !== "auto") lines.push(`${indent}pet: ${pet}`);
  if (palette !== "default") lines.push(`${indent}palette: ${palette}`);
  if (weather !== "auto") lines.push(`${indent}weather: ${weather}`);
  if (includeOrg) lines.push(`${indent}include_org_repos: 'true'`);
  if (scale !== "3") lines.push(`${indent}scale: '${scale}'`);
  if (hud) lines.push(`${indent}hud: 'true'`);
  if (hudText) lines.push(`${indent}hud_text: ${JSON.stringify(hudText)}`);
  if (!framed) lines.push(`${indent}no_frame: 'true'`);
  if (!events) lines.push(`${indent}events: 'false'`);
  return lines;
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
    "      - uses: actions/checkout@v7",
    "      - uses: thimira20011/git-hearth@v1",
    "        with:",
    "          username: ${{ github.repository_owner }}",
    "          github_token: ${{ github.token }}",
    "          theme: both",
    "          format: gif",
    ...collectActionOptionLines("          "),
    "          commit: 'true'",
  ];
  return lines.join("\n");
}

function buildSplitWorkflowSnippet() {
  const lines = [
    "name: Update GitHub Campfire",
    "",
    "on:",
    "  schedule:",
    '    - cron: "25 0 * * *"',
    "  workflow_dispatch:",
    "",
    "permissions: {}",
    "",
    "jobs:",
    "  render:",
    "    runs-on: ubuntu-latest",
    "    permissions:",
    "      contents: read",
    "    steps:",
    "      - uses: thimira20011/git-hearth@v1",
    "        with:",
    "          username: ${{ github.repository_owner }}",
    "          github_token: ${{ github.token }}",
    "          theme: both",
    "          format: gif",
    "          output_dir: hearth",
    ...collectActionOptionLines("          "),
    "          commit: 'false'",
    "      - uses: actions/upload-artifact@v7",
    "        with:",
    "          name: hearth-assets",
    "          path: hearth/hearth-*.gif",
    "          retention-days: 1",
    "",
    "  publish:",
    "    needs: [render]",
    "    runs-on: ubuntu-latest",
    "    permissions:",
    "      contents: write",
    "    steps:",
    "      - uses: actions/checkout@v7",
    "      - uses: actions/download-artifact@v8",
    "        with:",
    "          name: hearth-assets",
    "          path: hearth",
    "      - shell: bash",
    "        run: |",
    "          set -euo pipefail",
    '          git config user.name "github-actions[bot]"',
    '          git config user.email "41898282+github-actions[bot]@users.noreply.github.com"',
    "          git add -- hearth/hearth-dark.gif hearth/hearth-light.gif",
    "          git diff --cached --quiet && exit 0",
    '          git commit -m "chore(hearth): update campfire scene"',
    "          git push origin HEAD",
  ];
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
  if (state.activeTab === "workflow") {
    el("snippet-code").textContent = buildWorkflowSnippet();
  } else if (state.activeTab === "split") {
    el("snippet-code").textContent = buildSplitWorkflowSnippet();
  } else {
    el("snippet-code").textContent = buildReadmeSnippet();
  }
}

function scheduleRender(delayMs = 0) {
  if (state.debounceTimer) clearTimeout(state.debounceTimer);
  if (delayMs <= 0) {
    updatePreviews();
  } else {
    state.debounceTimer = setTimeout(() => {
      state.debounceTimer = null;
      updatePreviews();
    }, delayMs);
  }
}

async function updatePreviews() {
  if (!state.ready) return;
  const seq = ++state.renderSeq;
  const t0 = performance.now();
  syncUrlParams();
  updateSnippet();

  try {
    const darkCfg = readConfig("dark");
    const lightCfg = readConfig("light");
    const result = await callWorker("renderBoth", {
      darkCfg,
      lightCfg,
      paused: state.paused,
      frameIndex: state.frameIndex,
    });
    if (seq !== state.renderSeq) return;

    const world = JSON.parse(result.worldJson);
    renderWorldPills(world);

    if (!state.paused) {
      state.bytes.darkGif = result.darkBytes;
      state.bytes.lightGif = result.lightBytes;
    }

    if (state.urls.dark) URL.revokeObjectURL(state.urls.dark);
    if (state.urls.light) URL.revokeObjectURL(state.urls.light);

    state.urls.dark = URL.createObjectURL(new Blob([result.darkBytes], { type: result.mime }));
    state.urls.light = URL.createObjectURL(new Blob([result.lightBytes], { type: result.mime }));

    el("preview-dark").src = state.urls.dark;
    el("preview-light").src = state.urls.light;
    el("dark-meta").textContent = `${result.formatLabel} · ${formatSize(result.darkBytes.length)}`;
    el("light-meta").textContent = `${result.formatLabel} · ${formatSize(result.lightBytes.length)}`;

    const elapsed = Math.round(performance.now() - t0);
    setStatus(
      state.paused
        ? `Inspecting frame ${state.frameIndex + 1}/24 (rendered in worker in ${elapsed} ms).`
        : `Rendered both themes in Web Worker in ${elapsed} ms.`,
    );
  } catch (err) {
    if (seq !== state.renderSeq) return;
    setStatus(`Render error: ${err.message || err}`, true);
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

async function exportAsset(theme, format) {
  if (!state.ready) return;
  if (format === "gif" && !state.paused) {
    const cached = theme === "dark" ? state.bytes.darkGif : state.bytes.lightGif;
    if (cached) {
      downloadBlob(cached, "image/gif", `hearth-${theme}.gif`);
      return;
    }
  }
  setStatus(`Encoding ${theme} ${format.toUpperCase()} in worker…`);
  try {
    const { bytes } = await callWorker("exportAsset", {
      cfg: readConfig(theme),
      format,
    });
    const mime = format === "gif" ? "image/gif" : "image/png";
    const ext = format === "apng" ? "apng" : format;
    downloadBlob(bytes, mime, `hearth-${theme}.${ext}`);
    setStatus(`Downloaded hearth-${theme}.${ext} (${formatSize(bytes.length)}).`);
  } catch (err) {
    setStatus(`Export failed: ${err.message || err}`, true);
  }
}

async function loadGitHubProfile() {
  const login = el("username").value.trim();
  if (!login) {
    state.customStats = null;
    await syncPresetSliders();
    scheduleRender(0);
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

    const { statsJson } = await callWorker("parseRest", {
      userJson,
      reposJson,
      eventsJson,
      login,
      refDate,
    });
    state.customStats = JSON.parse(statsJson);
    syncSlidersFromStats(state.customStats);
    scheduleRender(0);
  } catch (err) {
    setStatus(`Could not load @${login}: ${err.message || err}`, true);
  }
}

async function importStatsJsonFile(file) {
  try {
    const raw = await file.text();
    const parsed = JSON.parse(raw);
    const stats = parsed && typeof parsed === "object" && parsed.stats ? parsed.stats : parsed;
    if (!stats || typeof stats.username !== "string" || typeof stats.languages !== "object") {
      throw new Error("Expected git-hearth stats.json or raw GitHubStats JSON.");
    }
    if (parsed.reference_date && typeof parsed.reference_date === "object") {
      const y = String(parsed.reference_date.year).padStart(4, "0");
      const m = String(parsed.reference_date.month).padStart(2, "0");
      const d = String(parsed.reference_date.day).padStart(2, "0");
      el("date").value = `${y}-${m}-${d}`;
    }
    el("username").value = stats.username;
    state.customStats = stats;
    syncSlidersFromStats(stats);
    setStatus(`Loaded ${file.name} for @${stats.username}.`);
    scheduleRender(0);
  } catch (err) {
    setStatus(`Invalid stats.json: ${err.message || err}`, true);
  }
}

async function syncPresetSliders() {
  if (!state.ready) return;
  try {
    const { statsJson } = await callWorker("presetStats", { preset: el("preset").value });
    syncSlidersFromStats(JSON.parse(statsJson));
  } catch {
    // Non-fatal UI sync helper.
  }
}

function setActiveTab(tab) {
  state.activeTab = tab;
  el("tab-workflow").classList.toggle("active", tab === "workflow");
  el("tab-split").classList.toggle("active", tab === "split");
  el("tab-readme").classList.toggle("active", tab === "readme");
  updateSnippet();
}

async function main() {
  el("date").value = todayIso();
  applyUrlParams();

  worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
  worker.addEventListener("message", (event) => {
    const { id, ok, data, error } = event.data;
    const entry = pendingCalls.get(id);
    if (!entry) return;
    pendingCalls.delete(id);
    if (ok) entry.resolve(data);
    else entry.reject(new Error(error));
  });
  worker.addEventListener("error", (err) => {
    setStatus(`Worker error: ${err.message}`, true);
  });

  try {
    await callWorker("init");
    state.ready = true;
  } catch (err) {
    setStatus(
      `WASM bundle not built yet (${err.message || err}). Run: wasm-pack build crates/git-hearth-wasm --target web --out-dir ../../web/pkg`,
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
    "palette",
    "weather",
    "scale",
    "hud",
    "framed",
    "events",
    "include-org-repos",
  ]) {
    el(id).addEventListener("input", async () => {
      if (id === "preset") {
        state.customStats = null;
        await syncPresetSliders();
      }
      scheduleRender(0);
    });
  }

  el("hud-text").addEventListener("input", () => scheduleRender(150));

  const sliderBindings = [
    ["stat-contribs", "val-contribs", (s, v) => {
      s.contributions_last_year = v;
      s.total_contributions = Math.max(s.total_contributions, v);
    }],
    ["stat-streak", "val-streak", (s, v) => {
      s.current_streak = v;
      s.longest_streak = Math.max(s.longest_streak, v);
    }],
    ["stat-stars", "val-stars", (s, v) => { s.total_stars = v; }],
    ["stat-age", "val-age", (s, v) => { s.account_age_years = v; }],
    ["stat-prs", "val-prs", (s, v) => { s.pr_count = v; }],
    ["stat-reviews", "val-reviews", (s, v) => { s.review_count = v; }],
    ["stat-rest", "val-rest", (s, v) => {
      s.days_since_last_contribution = v;
      s.longest_gap_days = Math.max(s.longest_gap_days, v);
    }],
  ];

  for (const [sliderId, labelId, applyFn] of sliderBindings) {
    el(sliderId).addEventListener("input", async () => {
      const val = Number(el(sliderId).value) || 0;
      el(labelId).textContent = String(val);
      const stats = await ensureSandboxStats();
      applyFn(stats, val);
      scheduleRender(120);
    });
  }

  el("toggle-play").addEventListener("click", () => {
    state.paused = !state.paused;
    el("toggle-play").textContent = state.paused ? "Play" : "Pause";
    scheduleRender(0);
  });

  el("frame-slider").addEventListener("input", () => {
    state.frameIndex = Number(el("frame-slider").value) || 0;
    el("frame-label").textContent = `${state.frameIndex + 1}/24`;
    if (!state.paused) {
      state.paused = true;
      el("toggle-play").textContent = "Play";
    }
    scheduleRender(60);
  });

  el("load-github").addEventListener("click", loadGitHubProfile);
  el("username").addEventListener("keydown", (event) => {
    if (event.key === "Enter") loadGitHubProfile();
  });

  el("stats-file").addEventListener("change", (event) => {
    const file = event.target.files?.[0];
    if (file) importStatsJsonFile(file);
  });

  const panel = el("controls-panel");
  panel.addEventListener("dragover", (event) => {
    event.preventDefault();
    panel.classList.add("drag-over");
  });
  panel.addEventListener("dragleave", () => panel.classList.remove("drag-over"));
  panel.addEventListener("drop", (event) => {
    event.preventDefault();
    panel.classList.remove("drag-over");
    const file = event.dataTransfer?.files?.[0];
    if (file) importStatsJsonFile(file);
  });

  el("download-dark-gif").addEventListener("click", () => exportAsset("dark", "gif"));
  el("download-light-gif").addEventListener("click", () => exportAsset("light", "gif"));
  el("download-dark-apng").addEventListener("click", () => exportAsset("dark", "apng"));
  el("download-light-apng").addEventListener("click", () => exportAsset("light", "apng"));
  el("download-dark-png").addEventListener("click", () => exportAsset("dark", "png"));
  el("download-light-png").addEventListener("click", () => exportAsset("light", "png"));

  el("tab-workflow").addEventListener("click", () => setActiveTab("workflow"));
  el("tab-split").addEventListener("click", () => setActiveTab("split"));
  el("tab-readme").addEventListener("click", () => setActiveTab("readme"));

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

  el("share-link").addEventListener("click", async () => {
    syncUrlParams();
    try {
      await navigator.clipboard.writeText(window.location.href);
      el("share-link").textContent = "Link Copied!";
      setTimeout(() => {
        el("share-link").textContent = "Copy Share Link";
      }, 1500);
    } catch {
      setStatus("Clipboard copy blocked by browser.", true);
    }
  });

  await syncPresetSliders();
  if (el("username").value.trim()) {
    await loadGitHubProfile();
  } else {
    updatePreviews();
  }
}

main();
