export const PROTOCOL_VERSION = 1 as const;

export type PlaybackSource = "spotify" | "spotify_web" | "youtube";
export type PlaybackState = "playing" | "paused" | "stopped";

export interface PlaybackSnapshot {
  source: PlaybackSource;
  sourceTrackId?: string;
  title: string;
  artist?: string;
  album?: string;
  durationMs: number;
  positionMs: number;
  playbackRate: number;
  state: PlaybackState;
  capturedAtMs: number;
}

export interface LyricLine {
  text: string;
  startMs?: number;
  endMs?: number;
}

export interface LyricsDocument {
  provider: "lrclib";
  providerId: number;
  kind: "synced" | "plain" | "instrumental";
  lines: LyricLine[];
}

export interface BrowserHelloMessage {
  version: typeof PROTOCOL_VERSION;
  kind: "hello";
  token: string;
  clientId: string;
  extensionVersion: string;
}

export interface BrowserSnapshotMessage {
  version: typeof PROTOCOL_VERSION;
  kind: "snapshot";
  snapshot: PlaybackSnapshot;
}

export interface BrowserStatusMessage {
  version: typeof PROTOCOL_VERSION;
  kind: "status";
  connected: boolean;
  message: string;
}

export type BrowserClientMessage = BrowserHelloMessage | BrowserSnapshotMessage;
export type BrowserServerMessage = BrowserStatusMessage;

export function isPlaybackSnapshot(value: unknown): value is PlaybackSnapshot {
  if (!value || typeof value !== "object") return false;
  const item = value as Record<string, unknown>;
  return (
    ["spotify", "spotify_web", "youtube"].includes(String(item.source)) &&
    typeof item.title === "string" &&
    item.title.trim().length > 0 &&
    typeof item.durationMs === "number" &&
    Number.isFinite(item.durationMs) &&
    item.durationMs >= 0 &&
    typeof item.positionMs === "number" &&
    Number.isFinite(item.positionMs) &&
    item.positionMs >= 0 &&
    typeof item.playbackRate === "number" &&
    Number.isFinite(item.playbackRate) &&
    item.playbackRate > 0 &&
    ["playing", "paused", "stopped"].includes(String(item.state)) &&
    typeof item.capturedAtMs === "number" &&
    Number.isFinite(item.capturedAtMs)
  );
}

