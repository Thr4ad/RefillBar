import { duration, level, percent, showGroupLabel, sortWindows } from "./format";
import type { Language, MessageKey } from "./i18n";
import { translate } from "./i18n";
import type { BridgeState, ProviderReport, QuotaWindow, Status } from "./types";

const dot: Record<Status, string> = {
  ok: "bg-emerald-400",
  stale: "bg-amber-400",
  notInstalled: "bg-neutral-600",
  notConnected: "bg-sky-400",
  noData: "bg-neutral-500",
  error: "bg-red-400",
};

const statusKey: Record<Status, MessageKey> = {
  ok: "statusOk",
  stale: "statusStale",
  notInstalled: "statusNotInstalled",
  notConnected: "statusNotConnected",
  noData: "statusNoData",
  error: "statusError",
};

const barTone = { good: "bg-emerald-500", warn: "bg-amber-400", low: "bg-red-500" } as const;

interface Props {
  report: ProviderReport;
  language: Language;
  now: number;
  threshold: number;
  bridge: BridgeState;
  busy: boolean;
  onConnect: () => void;
}

/** Dense view for a small widget: one line per quota group, the two windows side by side. */
export function CompactCard({ report, language, now, threshold, bridge, busy, onConnect }: Props) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  return (
    <section className="rounded-md bg-neutral-900 px-2 py-1.5" aria-label={report.name}>
      <header className="flex items-center gap-1.5 text-xs">
        <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${dot[report.status]}`} title={t(statusKey[report.status])} />
        <span className="truncate font-semibold text-neutral-100">{report.name}</span>
        {report.groups.length === 0 && !(report.status === "notConnected" && bridge.state === "available") && (
          <span className="ml-auto truncate text-[11px] text-neutral-500">{t(statusKey[report.status])}</span>
        )}
        {report.status === "notConnected" && bridge.state === "available" && (
          <button type="button" disabled={busy} onClick={onConnect} className="ml-auto shrink-0 rounded bg-sky-600 px-1.5 text-[11px] text-white hover:bg-sky-500 disabled:opacity-50">
            {t("connect")}
          </button>
        )}
      </header>
      {report.groups.map(group => (
        <div key={group.label} className="mt-1">
          {showGroupLabel(report, group) && <div className="truncate text-[10px] text-neutral-500">{group.label}</div>}
          <div className="grid grid-cols-2 gap-2">
            {sortWindows(group.windows).map(window => (
              <Meter key={window.kind + String(window.windowMinutes)} window={window} language={language} now={now} threshold={threshold} />
            ))}
          </div>
        </div>
      ))}
    </section>
  );
}

function Meter({ window, language, now, threshold }: { window: QuotaWindow; language: Language; now: number; threshold: number }) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const name = window.kind === "fiveHour" ? t("fiveHourShort") : window.kind === "weekly" ? t("weeklyShort") : t("windowShort");
  const passed = window.resetPassed || (window.resetsAt !== null && window.resetsAt <= now);
  const reset = passed ? t("resetPassed") : window.resetsAt === null ? "" : duration(window.resetsAt - now, language);
  return (
    <div className="min-w-0" title={reset ? `${name}: ${reset}` : name}>
      <div className="flex items-baseline justify-between gap-1 text-[11px] tabular-nums">
        <span className="text-neutral-400">{name}</span>
        <span className="font-medium text-neutral-100">{passed ? "—" : percent(window.remainingPercent, language)}</span>
      </div>
      <div className="mt-0.5 h-1 overflow-hidden rounded-full bg-neutral-800">
        {!passed && (
          <div
            className={`h-full ${barTone[level(window.remainingPercent, threshold)]}`}
            style={{ width: `${Math.max(0, Math.min(100, window.remainingPercent))}%` }}
          />
        )}
      </div>
      <div className="truncate text-[10px] tabular-nums text-neutral-500">{reset || " "}</div>
    </div>
  );
}
