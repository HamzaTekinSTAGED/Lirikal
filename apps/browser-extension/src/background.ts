import {
  PROTOCOL_VERSION,
  isPlaybackSnapshot,
  type BrowserClientMessage,
  type PlaybackSnapshot,
} from "@music-lir/protocol";
import { browserApi, storageGet } from "./browser-api";

const DEFAULT_ENDPOINT = "ws://127.0.0.1:48731/ws";
let socket: WebSocket | undefined;
let reconnectTimer: ReturnType<typeof setTimeout> | undefined;
let reconnectDelay = 500;
let latestSnapshot: PlaybackSnapshot | undefined;

async function connect(): Promise<void> {
  if (socket?.readyState === WebSocket.OPEN || socket?.readyState === WebSocket.CONNECTING) {
    return;
  }

  const settings = await storageGet({ endpoint: DEFAULT_ENDPOINT, token: "", clientId: "" });
  if (!settings.token) {
    await browserApi.storage.local.set({ connectionStatus: "Pairing token required" });
    return;
  }
  if (!settings.clientId) {
    settings.clientId = crypto.randomUUID();
    await browserApi.storage.local.set({ clientId: settings.clientId });
  }

  socket = new WebSocket(settings.endpoint);
  socket.addEventListener("open", async () => {
    reconnectDelay = 500;
    const manifest = browserApi.runtime.getManifest();
    const hello: BrowserClientMessage = {
      version: PROTOCOL_VERSION,
      kind: "hello",
      token: settings.token,
      clientId: settings.clientId,
      extensionVersion: manifest.version,
    };
    socket?.send(JSON.stringify(hello));
    if (latestSnapshot) sendSnapshot(latestSnapshot);
    await browserApi.storage.local.set({ connectionStatus: "Connected" });
  });
  socket.addEventListener("close", () => {
    socket = undefined;
    void browserApi.storage.local.set({ connectionStatus: "Disconnected" });
    scheduleReconnect();
  });
  socket.addEventListener("error", () => socket?.close());
}

function scheduleReconnect(): void {
  if (reconnectTimer) clearTimeout(reconnectTimer);
  reconnectTimer = setTimeout(() => {
    reconnectDelay = Math.min(reconnectDelay * 2, 10_000);
    void connect();
  }, reconnectDelay);
}

function sendSnapshot(snapshot: PlaybackSnapshot): void {
  latestSnapshot = snapshot;
  if (socket?.readyState !== WebSocket.OPEN) {
    void connect();
    return;
  }
  const message: BrowserClientMessage = {
    version: PROTOCOL_VERSION,
    kind: "snapshot",
    snapshot,
  };
  socket.send(JSON.stringify(message));
}

browserApi.runtime.onMessage.addListener((message: unknown) => {
  if (
    message &&
    typeof message === "object" &&
    (message as { kind?: string }).kind === "playback-snapshot" &&
    isPlaybackSnapshot((message as { snapshot?: unknown }).snapshot)
  ) {
    sendSnapshot((message as { snapshot: PlaybackSnapshot }).snapshot);
  }
});

browserApi.storage.onChanged.addListener((changes) => {
  if (changes.token || changes.endpoint) {
    socket?.close();
    socket = undefined;
    void connect();
  }
});

void connect();

