import init, {
  get_preset_stats_json,
  parse_rest_stats_json,
  render_apng_bytes,
  render_frame_png_bytes,
  render_gif_bytes,
  render_png_bytes,
  resolve_world_json,
} from "./pkg/git_hearth_wasm.js";

let ready = false;

async function ensureInit() {
  if (!ready) {
    await init();
    ready = true;
  }
}

self.addEventListener("message", async (event) => {
  const { id, type, payload } = event.data;
  try {
    await ensureInit();

    if (type === "init") {
      self.postMessage({ id, ok: true });
      return;
    }

    if (type === "presetStats") {
      const statsJson = get_preset_stats_json(payload.preset);
      self.postMessage({ id, ok: true, data: { statsJson } });
      return;
    }

    if (type === "parseRest") {
      const statsJson = parse_rest_stats_json(
        payload.userJson,
        payload.reposJson,
        payload.eventsJson,
        payload.login,
        payload.refDate,
      );
      self.postMessage({ id, ok: true, data: { statsJson } });
      return;
    }

    if (type === "renderBoth") {
      const darkReq = JSON.stringify(payload.darkCfg);
      const lightReq = JSON.stringify(payload.lightCfg);
      const worldJson = resolve_world_json(darkReq);

      let darkBytes;
      let lightBytes;
      let mime;
      let formatLabel;

      if (payload.paused) {
        const frameIndex = payload.frameIndex ?? 0;
        darkBytes = render_frame_png_bytes(darkReq, frameIndex);
        lightBytes = render_frame_png_bytes(lightReq, frameIndex);
        mime = "image/png";
        formatLabel = `Frame ${frameIndex + 1}/24 · PNG`;
      } else {
        darkBytes = render_gif_bytes(darkReq);
        lightBytes = render_gif_bytes(lightReq);
        mime = "image/gif";
        formatLabel = "GIF89a";
      }

      self.postMessage(
        {
          id,
          ok: true,
          data: {
            worldJson,
            darkBytes,
            lightBytes,
            mime,
            formatLabel,
          },
        },
        [darkBytes.buffer, lightBytes.buffer],
      );
      return;
    }

    if (type === "exportAsset") {
      const reqStr = JSON.stringify(payload.cfg);
      let bytes;
      if (payload.format === "gif") {
        bytes = render_gif_bytes(reqStr);
      } else if (payload.format === "apng") {
        bytes = render_apng_bytes(reqStr);
      } else {
        bytes = render_png_bytes(reqStr);
      }
      self.postMessage({ id, ok: true, data: { bytes } }, [bytes.buffer]);
      return;
    }

    throw new Error(`Unknown worker action: ${type}`);
  } catch (err) {
    self.postMessage({
      id,
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    });
  }
});
