import type { PlaybackSnapshot } from "@music-lir/protocol";

export function parseClock(value: string | null | undefined): number | undefined {
  if (!value) return undefined;
  const parts = value
    .trim()
    .split(":")
    .map((part) => Number(part));
  if (parts.some(Number.isNaN) || parts.length < 2 || parts.length > 3) {
    return undefined;
  }
  return parts.reduce((total, part) => total * 60 + part, 0) * 1000;
}

function text(selector: string): string | undefined {
  const value = document.querySelector<HTMLElement>(selector)?.innerText.trim();
  return value || undefined;
}

function youtubeSnapshot(): PlaybackSnapshot | undefined {
  if (location.hostname !== "www.youtube.com" || location.pathname !== "/watch") {
    return undefined;
  }
  const video = document.querySelector<HTMLVideoElement>("video");
  if (!video || !Number.isFinite(video.duration)) return undefined;

  const title =
    document.querySelector<HTMLMetaElement>('meta[name="title"]')?.content ||
    document.title.replace(/\s+-\s+YouTube$/, "").trim();
  if (!title) return undefined;

  const id = new URL(location.href).searchParams.get("v") ?? undefined;
  return {
    source: "youtube",
    sourceTrackId: id,
    title,
    artist:
      text("ytd-video-owner-renderer #channel-name a") ??
      text("#owner #channel-name a"),
    durationMs: Math.max(0, Math.round(video.duration * 1000)),
    positionMs: Math.max(0, Math.round(video.currentTime * 1000)),
    playbackRate: video.playbackRate || 1,
    state: video.ended ? "stopped" : video.paused ? "paused" : "playing",
    capturedAtMs: Date.now(),
  };
}

function spotifySnapshot(): PlaybackSnapshot | undefined {
  if (location.hostname !== "open.spotify.com") return undefined;
  const title = text('[data-testid="context-item-link"]');
  if (!title) return undefined;

  const artists = Array.from(
    document.querySelectorAll<HTMLElement>('[data-testid="context-item-info-subtitles"] a'),
  )
    .map((node) => node.innerText.trim())
    .filter(Boolean)
    .join(", ");
  const position = parseClock(text('[data-testid="playback-position"]')) ?? 0;
  const duration = parseClock(text('[data-testid="playback-duration"]')) ?? 0;
  const playButton = document.querySelector<HTMLElement>(
    '[data-testid="control-button-playpause"]',
  );
  const label = playButton?.getAttribute("aria-label")?.toLowerCase() ?? "";

  return {
    source: "spotify_web",
    sourceTrackId: text('[data-testid="context-item-link"]') ?? title,
    title,
    artist: artists || undefined,
    durationMs: duration,
    positionMs: position,
    playbackRate: 1,
    state: label.includes("pause") ? "playing" : "paused",
    capturedAtMs: Date.now(),
  };
}

export function extractSnapshot(): PlaybackSnapshot | undefined {
  return youtubeSnapshot() ?? spotifySnapshot();
}

