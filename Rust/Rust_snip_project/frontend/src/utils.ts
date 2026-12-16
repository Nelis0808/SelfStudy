// Small pure functions (same input -> same output, no side effects).
// Pure functions are the easiest code to test: see utils.test.ts.

import type { DayCount } from "./types";

/**
 * The backend only returns days that had clicks. A chart needs every day,
 * so this fills the gaps with 0 for the last `days` days (ending at `today`).
 * Days are calendar days in UTC, matching what the database stores.
 */
export function fillMissingDays(
  data: DayCount[],
  days: number,
  today: Date = new Date(),
): DayCount[] {
  const clicksByDay = new Map(data.map((d) => [d.day, d.clicks]));
  const result: DayCount[] = [];

  for (let offset = days - 1; offset >= 0; offset--) {
    const date = new Date(
      Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate() - offset),
    );
    const day = date.toISOString().slice(0, 10); // "YYYY-MM-DD"
    result.push({ day, clicks: clicksByDay.get(day) ?? 0 });
  }
  return result;
}

/** "2026-12-14 09:30:00" (UTC from the database) -> a readable local date and time. */
export function formatTimestamp(utcText: string): string {
  const date = new Date(utcText.replace(" ", "T") + "Z");
  return Number.isNaN(date.getTime()) ? utcText : date.toLocaleString();
}

/** "2026-12-14" -> "12-14" (short label under a chart bar). */
export function shortDay(day: string): string {
  return day.slice(5);
}

/** "https://www.example.com/a/b?c=1" -> "www.example.com", for compact display. */
export function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}
