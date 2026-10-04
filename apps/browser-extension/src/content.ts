import { browserApi } from "./browser-api";
import { extractSnapshot } from "./extract";

let lastPayload = "";

function publish(force = false): void {
  const snapshot = extractSnapshot();
  if (!snapshot) return;
  const stablePayload = JSON.stringify({ ...snapshot, capturedAtMs: 0, positionMs: 0 });
  if (!force && snapshot.state !== "playing" && stablePayload === lastPayload) return;
  lastPayload = stablePayload;
  void browserApi.runtime.sendMessage({ kind: "playback-snapshot", snapshot });
}

for (const eventName of ["play", "pause", "seeked", "ratechange", "loadedmetadata"]) {
  document.addEventListener(eventName, () => publish(true), true);
}

document.addEventListener("click", () => window.setTimeout(() => publish(true), 50), true);
// Immediate media events handle normal controls; this heartbeat only corrects drift and catches
// site updates that do not dispatch a media event.
setInterval(() => publish(false), 1_000);
publish(true);
