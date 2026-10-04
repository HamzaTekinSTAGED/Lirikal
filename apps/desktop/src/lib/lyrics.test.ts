import { describe, expect, it } from "vitest";
import { activeLineIndex, estimatedPosition, fiveLineWindow } from "./lyrics";

describe("lyric timing", () => {
  const lines = [
    { text: "one", startMs: 1_000 },
    { text: "two", startMs: 2_500 },
    { text: "three", startMs: 5_000 },
  ];

  it("selects the last line at or before playback", () => {
    expect(activeLineIndex(lines, 999)).toBe(-1);
    expect(activeLineIndex(lines, 2_500)).toBe(1);
    expect(activeLineIndex(lines, 9_000)).toBe(2);
  });

  it("extrapolates only while playing", () => {
    const base = {
      source: "spotify" as const,
      title: "Song",
      durationMs: 20_000,
      positionMs: 5_000,
      playbackRate: 1,
      capturedAtMs: 10_000,
    };
    expect(estimatedPosition({ ...base, state: "playing" }, 11_000)).toBe(6_000);
    expect(estimatedPosition({ ...base, state: "paused" }, 11_000)).toBe(5_000);
  });

  it("always returns a centered five-line synchronized window", () => {
    const visible = fiveLineWindow(
      { provider: "lrclib", providerId: 1, kind: "synced", lines },
      2_600,
    );
    expect(visible).toHaveLength(5);
    expect(visible[2]?.text).toBe("two");
    expect(visible[2]?.active).toBe(true);
  });
});

