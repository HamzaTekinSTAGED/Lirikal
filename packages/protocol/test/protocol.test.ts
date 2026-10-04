import { describe, expect, it } from "vitest";
import { isPlaybackSnapshot } from "../src/index";

describe("isPlaybackSnapshot", () => {
  it("accepts a valid browser snapshot", () => {
    expect(
      isPlaybackSnapshot({
        source: "youtube",
        title: "Artist - Song",
        durationMs: 200_000,
        positionMs: 12_000,
        playbackRate: 1,
        state: "playing",
        capturedAtMs: Date.now(),
      }),
    ).toBe(true);
  });

  it("rejects invalid rates and sources", () => {
    expect(
      isPlaybackSnapshot({
        source: "unknown",
        title: "Song",
        durationMs: 1,
        positionMs: 0,
        playbackRate: 0,
        state: "playing",
        capturedAtMs: 1,
      }),
    ).toBe(false);
  });
});

