import type { Language } from "./i18n";
import type { ProviderReport, QuotaGroup, QuotaWindow } from "./types";

/** "2 d 4 h", "3 h 12 min", "45 min", "40 s". Never negative. */
export function duration(seconds: number, language: Language): string {
  const total = Math.max(0, Math.floor(seconds));
  const days = Math.floor(total / 86_400);
  const hours = Math.floor((total % 86_400) / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const units = language === "tr" ? { d: "g", h: "sa", m: "dk", s: "sn" } : { d: "d", h: "h", m: "min", s: "s" };
  if (days > 0) return `${days} ${units.d} ${hours} ${units.h}`;
  if (hours > 0) return `${hours} ${units.h} ${minutes} ${units.m}`;
  if (minutes > 0) return `${minutes} ${units.m}`;
  return `${total % 60} ${units.s}`;
}

/** Clock time for today, date and time otherwise. */
export function clock(unix: number, now: number, language: Language): string {
  const date = new Date(unix * 1000);
  const locale = language === "tr" ? "tr-TR" : "en-GB";
  const sameDay = new Date(now * 1000).toDateString() === date.toDateString();
  return sameDay
    ? date.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })
    : date.toLocaleString(locale, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
}

export function percent(value: number, language: Language): string {
  // Floor, so "1%" is never shown when less than 1% is left.
  const whole = Math.floor(Math.max(0, Math.min(100, value)));
  return language === "tr" ? `%${whole}` : `${whole}%`;
}

const windowOrder = { fiveHour: 0, weekly: 1, other: 2 } as const;

/** 5-hour first, then weekly, whatever order the provider reported. */
export function sortWindows<T extends { kind: keyof typeof windowOrder }>(windows: T[]): T[] {
  return [...windows].sort((a, b) => windowOrder[a.kind] - windowOrder[b.kind]);
}

export type Level = "good" | "warn" | "low";

export function level(remaining: number, threshold: number): Level {
  if (remaining < threshold) return "low";
  if (remaining < Math.max(threshold * 3, 30)) return "warn";
  return "good";
}

/** A group label is shown only when it adds information beyond the provider name. */
export function showGroupLabel(report: ProviderReport, group: QuotaGroup): boolean {
  if (report.groups.length > 1) return true;
  const label = group.label.toLowerCase();
  return !report.name.toLowerCase().includes(label) && !label.includes(report.name.toLowerCase());
}

/** True when the data is older than the refresh that produced it, by more than a minute. */
export function isOld(report: ProviderReport): boolean {
  return report.observedAt !== null && report.fetchedAt - report.observedAt > 60;
}

/**
 * Seconds until the window runs out if use continues at the average pace since the window opened,
 * or null when it would last until the reset. This is a projection, never shown as a measured value.
 * Needs a known window length, a future reset and enough elapsed time (5% of the window, at least
 * 15 minutes) for the pace to mean anything.
 */
export function runsOutIn(window: QuotaWindow, now: number): number | null {
  if (window.windowMinutes === null || window.resetsAt === null || window.resetPassed) return null;
  const length = window.windowMinutes * 60;
  const untilReset = window.resetsAt - now;
  const elapsed = length - untilReset;
  const used = 100 - window.remainingPercent;
  if (untilReset <= 0 || untilReset > length || elapsed < Math.max(length * 0.05, 15 * 60) || used <= 0) return null;
  if (window.remainingPercent <= 0) return 0;
  const seconds = (window.remainingPercent / used) * elapsed;
  return seconds < untilReset ? Math.floor(seconds) : null;
}
