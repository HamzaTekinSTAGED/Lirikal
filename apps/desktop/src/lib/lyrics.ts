import type { LyricLine, LyricsDocument, PlaybackSnapshot } from "@music-lir/protocol";

export function estimatedPosition(snapshot: PlaybackSnapshot, nowMs = Date.now()): number {
  if (snapshot.state !== "playing") return snapshot.positionMs;
  const elapsed = Math.max(0, nowMs - snapshot.capturedAtMs);
  return Math.min(snapshot.durationMs || Number.MAX_SAFE_INTEGER, snapshot.positionMs + elapsed * snapshot.playbackRate);
}

export function activeLineIndex(lines: LyricLine[], positionMs: number): number {
  let low = 0;
  let high = lines.length - 1;
  let answer = -1;
  while (low <= high) {
    const middle = Math.floor((low + high) / 2);
    const start = lines[middle]?.startMs;
    if (start !== undefined && start <= positionMs) {
      answer = middle;
      low = middle + 1;
    } else {
      high = middle - 1;
    }
  }
  return answer;
}

export interface VisibleLine {
  key: string;
  text: string;
  distance: -2 | -1 | 0 | 1 | 2;
  active: boolean;
  placeholder: boolean;
}

export function fiveLineWindow(document: LyricsDocument, positionMs: number): VisibleLine[] {
  if (document.kind !== "synced") return [];
  const current = Math.max(0, activeLineIndex(document.lines, positionMs));
  return [-2, -1, 0, 1, 2].map((distance) => {
    const index = current + distance;
    const line = document.lines[index];
    return {
      key: `${index}:${line?.startMs ?? "blank"}`,
      text: line?.text ?? "",
      distance: distance as VisibleLine["distance"],
      active: distance === 0,
      placeholder: !line,
    };
  });
}

