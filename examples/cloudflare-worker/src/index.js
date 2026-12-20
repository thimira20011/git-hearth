import {
  parse_rest_stats_json,
  render_apng_bytes,
  render_gif_bytes,
  render_png_bytes,
} from "../pkg/git_hearth_wasm.js";

const CACHE_TTL_SECONDS = 3600;

function githubHeaders(token) {
  const headers = {
    Accept: "application/vnd.github+json",
    "User-Agent": "git-hearth-worker/1.2.0",
    "X-GitHub-Api-Version": "2022-11-28",
  };
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }
  return headers;
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    const cache = caches.default;
    const cached = await cache.match(request);
    if (cached) return cached;

    const user = (url.searchParams.get("user") || "").trim();
    if (!user || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(user)) {
      return new Response("Invalid or missing ?user= parameter", { status: 400 });
    }

    const theme = url.searchParams.get("theme") === "light" ? "light" : "dark";
    const format = url.searchParams.get("format") || "gif";
    const scale = Math.min(4, Math.max(1, Number(url.searchParams.get("scale")) || 3));
    const refDate = new Date().toISOString().slice(0, 10);

    const headers = githubHeaders(env?.GITHUB_TOKEN);
    const encoded = encodeURIComponent(user);
    const [userRes, reposRes, eventsRes] = await Promise.all([
      fetch(`https://api.github.com/users/${encoded}`, { headers }),
      fetch(`https://api.github.com/users/${encoded}/repos?per_page=100&type=owner&sort=updated`, {
        headers,
      }),
      fetch(`https://api.github.com/users/${encoded}/events/public?per_page=100`, { headers }),
    ]);

    if (!userRes.ok) {
      return new Response(`GitHub API error: HTTP ${userRes.status}`, { status: userRes.status });
    }

    const statsJson = parse_rest_stats_json(
      await userRes.text(),
      reposRes.ok ? await reposRes.text() : "[]",
      eventsRes.ok ? await eventsRes.text() : null,
      user,
      refDate,
    );

    const payload = JSON.stringify({
      stats: JSON.parse(statsJson),
      date: refDate,
      theme,
      biome: url.searchParams.get("biome") || null,
      season: url.searchParams.get("season") || null,
      hemisphere: url.searchParams.get("hemisphere") || "north",
      hero_class: url.searchParams.get("class") || null,
      pet: url.searchParams.get("pet") || null,
      palette: url.searchParams.get("palette") || "default",
      weather: url.searchParams.get("weather") || "auto",
      show_hud: url.searchParams.get("hud") === "true" || url.searchParams.get("hud") === "1",
      hud_text: url.searchParams.get("hud_text") || null,
      framed: url.searchParams.get("framed") !== "false",
      enable_events: url.searchParams.get("events") !== "false",
      scale,
    });

    let bytes;
    let contentType;
    if (format === "png") {
      bytes = render_png_bytes(payload);
      contentType = "image/png";
    } else if (format === "apng") {
      bytes = render_apng_bytes(payload);
      contentType = "image/apng";
    } else {
      bytes = render_gif_bytes(payload);
      contentType = "image/gif";
    }

    const response = new Response(bytes, {
      headers: {
        "Content-Type": contentType,
        "Cache-Control": `public, max-age=${CACHE_TTL_SECONDS}`,
      },
    });
    ctx.waitUntil(cache.put(request, response.clone()));
    return response;
  },
};
