const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);
let current = null;

function status(text) { $("status").textContent = text; }

function renderDestinations(destinations, keysPresent) {
  const box = $("destinations");
  box.innerHTML = "";
  destinations.forEach((d, i) => {
    const div = document.createElement("div");
    div.className = "destination";
    div.innerHTML =
      `<label><input type="checkbox" id="dest-enabled-${i}"> <strong></strong></label>` +
      `<label>Server <input type="text" id="dest-server-${i}" size="38"></label>` +
      `<label>Stream key <input type="password" id="dest-key-${i}" size="28"> ` +
      `<button type="button" id="dest-savekey-${i}">Save key</button></label>`;
    div.querySelector("strong").textContent = d.name;
    box.appendChild(div);
    $(`dest-enabled-${i}`).checked = d.enabled;
    $(`dest-server-${i}`).value = d.server;
    $(`dest-key-${i}`).placeholder = keysPresent.includes(d.name) ? "key saved (enter to replace)" : "no key saved";
    $(`dest-savekey-${i}`).addEventListener("click", async () => {
      try {
        await invoke("set_stream_key", { destination: d.name, key: $(`dest-key-${i}`).value });
        $(`dest-key-${i}`).value = "";
        status(`Stream key for ${d.name} saved (encrypted).`);
        await load(false);
      } catch (e) { status(`Key save failed: ${e}`); }
    });
  });
}

function readDestinations() {
  return current.destinations.map((d, i) => ({
    name: d.name,
    kind: d.kind,
    server: $(`dest-server-${i}`)?.value.trim() ?? d.server,
    enabled: $(`dest-enabled-${i}`)?.checked ?? d.enabled,
  }));
}

function readSettings() {
  const [w, h] = $("resolution").value.split("x").map(Number);
  return {
    ...current,
    obs_path: $("obs_path").value.trim(),
    bitrate_kbps: Number($("bitrate_kbps").value),
    encoder: $("encoder").value,
    base_width: w, base_height: h,
    fps: Number($("fps").value),
    starting_text: $("starting_text").value,
    brb_text: $("brb_text").value,
    ending_text: $("ending_text").value,
    destinations: readDestinations(),
  };
}

async function refreshObsStatus() {
  const path = await invoke("detect_obs_path");
  $("obs-status").textContent = path ? `OBS engine found: ${path}` : "OBS engine not found - set the path above.";
  const up = await invoke("obs_websocket_reachable");
  $("ws-status").textContent = up ? "OBS status: running (obs-websocket reachable)" : "OBS status: not running";
}

async function load(first = true) {
  current = await invoke("get_settings");
  $("obs_path").value = current.obs_path;
  $("bitrate_kbps").value = current.bitrate_kbps;
  $("encoder").value = current.encoder;
  $("resolution").value = `${current.base_width}x${current.base_height}`;
  $("fps").value = current.fps;
  $("starting_text").value = current.starting_text;
  $("brb_text").value = current.brb_text;
  $("ending_text").value = current.ending_text;
  renderDestinations(current.destinations, await invoke("stream_keys_present"));
  if (first) await refreshObsStatus();
}

async function saveAll(markWizardDone = false) {
  const s = readSettings();
  if (markWizardDone) s.wizard_done = true;
  await invoke("save_settings", { settings: s });
  current = s;
}

$("save").addEventListener("click", async () => {
  try { await saveAll(true); status("Saved."); } catch (e) { status(`Save failed: ${e}`); }
});

$("generate").addEventListener("click", async () => {
  try {
    await saveAll(true);
    const files = await invoke("generate_config");
    status(`OBS setup generated (${files.length} files). First enabled destination with a key becomes the stream service.`);
  } catch (e) { status(`Generate failed: ${e}`); }
});

$("launch").addEventListener("click", async () => {
  try { await saveAll(true); await invoke("launch_obs", { startStreaming: false }); status("OBS launched."); }
  catch (e) { status(`Launch failed: ${e}`); }
  setTimeout(refreshObsStatus, 4000);
});

$("golive").addEventListener("click", async () => {
  try {
    await saveAll(true);
    await invoke("launch_obs", { startStreaming: true });
    status("OBS launched with streaming autostart. Confirm in OBS that you are live before sharing the link.");
  } catch (e) { status(`Go Live failed: ${e}`); }
  setTimeout(refreshObsStatus, 4000);
});

async function refreshStreamStatus() {
  try {
    const st = await invoke("obs_stream_status");
    $("stream-status").textContent = st.outputActive
      ? `Stream: LIVE (${Math.round((st.outputDuration || 0) / 1000)}s, ${st.outputSkippedFrames ?? 0} skipped frames)`
      : "Stream: not live";
  } catch (e) {
    $("stream-status").textContent = `Stream: unavailable (${e})`;
  }
}

$("ws-refresh").addEventListener("click", refreshStreamStatus);
$("ws-start").addEventListener("click", async () => {
  try { await invoke("obs_start_stream"); status("Stream started via OBS."); } catch (e) { status(`Start failed: ${e}`); }
  setTimeout(refreshStreamStatus, 2000);
});
$("ws-stop").addEventListener("click", async () => {
  try { await invoke("obs_stop_stream"); status("Stream stopped."); } catch (e) { status(`Stop failed: ${e}`); }
  setTimeout(refreshStreamStatus, 2000);
});
$("ws-scene").addEventListener("click", async () => {
  try { await invoke("obs_set_scene", { sceneName: $("scene").value }); status(`Scene: ${$("scene").value}`); }
  catch (e) { status(`Scene switch failed: ${e}`); }
});

load().catch((e) => status(`Load failed: ${e}`));
