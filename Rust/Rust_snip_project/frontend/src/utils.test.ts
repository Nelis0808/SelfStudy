import { describe, expect, it } from "vitest";
import { fillMissingDays, hostOf, shortDay } from "./utils";

describe("fillMissingDays", () => {
  const today = new Date("2026-12-14T12:00:00Z");

  it("returns exactly `days` entries, oldest first, ending today", () => {
    const result = fillMissingDays([], 3, today);
    expect(result.map((d) => d.day)).toEqual(["2026-12-12", "2026-12-13", "2026-12-14"]);
  });

  it("fills gaps with zero and keeps real counts", () => {
    const result = fillMissingDays([{ day: "2026-12-13", clicks: 5 }], 3, today);
    expect(result.map((d) => d.clicks)).toEqual([0, 5, 0]);
  });

  it("works across a month boundary", () => {
    const result = fillMissingDays([], 3, new Date("2026-03-01T00:00:00Z"));
    expect(result[0].day).toBe("2026-02-27");
  });
});

describe("small helpers", () => {
  it("shortDay drops the year", () => {
    expect(shortDay("2026-12-14")).toBe("12-14");
  });

  it("hostOf extracts the host and survives bad input", () => {
    expect(hostOf("https://www.example.com/a?b=1")).toBe("www.example.com");
    expect(hostOf("not a url")).toBe("not a url");
  });
});
