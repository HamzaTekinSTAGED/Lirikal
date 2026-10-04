import { describe, expect, it } from "vitest";
import { parseClock } from "../src/extract";

describe("parseClock", () => {
  it("parses short and long media clocks", () => {
    expect(parseClock("3:04")).toBe(184_000);
    expect(parseClock("1:02:03")).toBe(3_723_000);
  });

  it("rejects malformed clocks", () => {
    expect(parseClock("live")).toBeUndefined();
  });
});

