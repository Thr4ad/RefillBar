import { describe, expect, it } from "vitest";
import { duration, isOld, level, percent, runsOutIn, showGroupLabel, sortWindows } from "./format";
import { errorKey, messages, resolveLanguage, translate } from "./i18n";
import type { ProviderReport } from "./types";

const report = (name: string, labels: string[], observedAt: number | null = 100, fetchedAt = 100): ProviderReport => ({
  id: name.toLowerCase(),
  name,
  status: "ok",
  source: null,
  groups: labels.map(label => ({ label, windows: [] })),
  observedAt,
  fetchedAt,
  detail: null,
});

describe("formatting", () => {
  it("formats durations in both languages and never goes negative", () => {
    expect(duration(2 * 86_400 + 4 * 3600 + 59, "en")).toBe("2 d 4 h");
    expect(duration(3 * 3600 + 12 * 60, "tr")).toBe("3 sa 12 dk");
    expect(duration(45 * 60 + 30, "en")).toBe("45 min");
    expect(duration(40, "tr")).toBe("40 sn");
    expect(duration(-5, "en")).toBe("0 s");
  });

  it("floors percentages and clamps them", () => {
    expect(percent(99.9, "en")).toBe("99%");
    expect(percent(0.4, "en")).toBe("0%");
    expect(percent(140, "tr")).toBe("%100");
    expect(percent(81.2, "tr")).toBe("%81");
  });

  it("puts the 5-hour window before the weekly one", () => {
    expect(sortWindows([{ kind: "weekly" as const }, { kind: "other" as const }, { kind: "fiveHour" as const }]).map(w => w.kind)).toEqual(["fiveHour", "weekly", "other"]);
  });

  it("grades the remaining quota against the threshold", () => {
    expect(level(9.9, 10)).toBe("low");
    expect(level(20, 10)).toBe("warn");
    expect(level(30, 10)).toBe("good");
  });

  it("hides group labels that repeat the provider name", () => {
    expect(showGroupLabel(report("Codex", ["Codex"]), { label: "Codex", windows: [] })).toBe(false);
    expect(showGroupLabel(report("Claude Code", ["Claude"]), { label: "Claude", windows: [] })).toBe(false);
    const agy = report("Antigravity", ["Gemini Models", "Claude and GPT models"]);
    expect(showGroupLabel(agy, agy.groups[0])).toBe(true);
  });

  it("flags data older than the refresh", () => {
    expect(isOld(report("Codex", [], 100, 130))).toBe(false);
    expect(isOld(report("Codex", [], 100, 4000))).toBe(true);
    expect(isOld(report("Codex", [], null, 4000))).toBe(false);
  });
});

describe("pace forecast", () => {
  const hour = 3600;
  const window = (remainingPercent: number, resetsIn: number) => ({
    kind: "fiveHour" as const,
    windowMinutes: 300,
    remainingPercent,
    resetsAt: 10 * hour + resetsIn,
    resetPassed: false,
  });
  const now = 10 * hour;

  it("projects the run-out time from the average pace", () => {
    // 2 h into a 5 h window with 60% used: 30% per hour, 40% left lasts 80 min < 3 h to reset.
    expect(runsOutIn(window(40, 3 * hour), now)).toBe(80 * 60);
  });

  it("stays silent when the quota lasts until the reset", () => {
    expect(runsOutIn(window(80, 3 * hour), now)).toBeNull();
  });

  it("needs enough history and a usable window", () => {
    expect(runsOutIn(window(50, 5 * hour - 10 * 60), now)).toBeNull(); // only 10 min in
    expect(runsOutIn({ ...window(10, hour), windowMinutes: null }, now)).toBeNull();
    expect(runsOutIn({ ...window(10, hour), resetsAt: null }, now)).toBeNull();
    expect(runsOutIn({ ...window(10, hour), resetPassed: true }, now)).toBeNull();
    expect(runsOutIn(window(0, hour), now)).toBe(0);
  });
});

describe("translations", () => {
  it("has every key in both languages", () => {
    expect(Object.keys(messages.tr).sort()).toEqual(Object.keys(messages.en).sort());
    for (const value of Object.values(messages.tr)) expect(value.trim()).not.toBe("");
  });

  it("resolves the system language and fills placeholders", () => {
    expect(resolveLanguage("auto", "tr-TR")).toBe("tr");
    expect(resolveLanguage("auto", "de-DE")).toBe("en");
    expect(resolveLanguage("tr", "en-US")).toBe("tr");
    expect(translate("tr", "resetsIn", { time: "2 sa" })).toBe("2 sa sonra yenilenir");
    expect(translate("en", "minutes", { n: 5 })).toBe("5 min");
  });

  it("maps Rust error codes to messages", () => {
    expect(errorKey("bridgeOccupied")).toBe("bridgeOccupiedError");
    expect(errorKey("autostartFailed")).toBe("autostartFailed");
    expect(errorKey("something-else")).toBe("bridgeFailed");
  });
});
