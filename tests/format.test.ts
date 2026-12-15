import { expect, test } from "vitest";
import { formatDate, formatDuration, formatSize } from "../src/format";

test("durations under an hour show minutes and seconds", () => {
  expect(formatDuration(0)).toBe("0:00");
  expect(formatDuration(65)).toBe("1:05");
  expect(formatDuration(3599.9)).toBe("59:59");
});

test("durations from an hour up show hours", () => {
  expect(formatDuration(3600)).toBe("1:00:00");
  expect(formatDuration(3723)).toBe("1:02:03");
});

test("a negative duration counts as zero", () => {
  expect(formatDuration(-5)).toBe("0:00");
});

test("model sizes switch to gigabytes at 1000 MB", () => {
  expect(formatSize(77)).toBe("77 MB");
  expect(formatSize(999)).toBe("999 MB");
  expect(formatSize(1000)).toBe("1.0 GB");
  expect(formatSize(1533)).toBe("1.5 GB");
  expect(formatSize(3095)).toBe("3.1 GB");
});

test("dates follow the interface language", () => {
  const noon = new Date(2026, 0, 5, 12, 30).getTime();
  expect(formatDate(noon, "tr")).toBe("5 Oca 2026 12:30");
  expect(formatDate(noon, "en")).toBe("Jan 5, 2026, 12:30 PM");
});
