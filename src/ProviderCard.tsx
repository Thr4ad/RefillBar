import { clock, duration, isOld, level, percent, runsOutIn, showGroupLabel, sortWindows } from "./format";
import type { Language, MessageKey } from "./i18n";
import { translate } from "./i18n";
import type { BridgeState, ProviderReport, QuotaWindow, Status } from "./types";

const statusKey: Record<Status, MessageKey> = {
  ok: "statusOk",
  stale: "statusStale",
  notInstalled: "statusNotInstalled",
  notConnected: "statusNotConnected",
  noData: "statusNoData",
  error: "statusError",
};

const statusTone: Record<Status, string> = {
  ok: "bg-emerald-500/15 text-emerald-300",
  stale: "bg-amber-500/15 text-amber-300",
  notInstalled: "bg-neutral-700/50 text-neutral-400",
  notConnected: "bg-sky-500/15 text-sky-300",
  noData: "bg-neutral-700/50 text-neutral-300",
  error: "bg-red-500/15 text-red-300",
};

const sourceKey: Record<string, MessageKey> = {
  "app-server": "sourceAppServer",
  "session-log": "sourceSessionLog",
  "agy-usage": "sourceAgyUsage",
  "status-line": "sourceStatusLine",
};

const barTone = { good: "bg-emerald-500", warn: "bg-amber-400", low: "bg-red-500" } as const;

interface Props {
  report: ProviderReport;
  language: Language;
  now: number;
  threshold: number;
  bridge: BridgeState;
  busy: boolean;
  onConnect: (chain: boolean) => void;
}

export function ProviderCard({ report, language, now, threshold, bridge, busy, onConnect }: Props) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const hint = cardHint(report, bridge.state);
  return (
    <section className="card rounded-lg border border-neutral-800/70 px-3 py-2.5" aria-label={report.name}>
      <header className="flex items-center justify-between gap-2">
        <h2 className="text-sm font-semibold text-neutral-100">{report.name}</h2>
        <span className={`rounded px-1.5 py-0.5 text-[11px] font-medium ${statusTone[report.status]}`}>{t(statusKey[report.status])}</span>
      </header>

      {report.groups.map(group => (
        <div key={group.label} className="mt-2">
          {showGroupLabel(report, group) && <div className="mb-1 text-[11px] font-medium text-neutral-500">{group.label}</div>}
          <div className="space-y-2">
            {sortWindows(group.windows).map(window => (
              <WindowRow key={window.kind + String(window.windowMinutes)} window={window} language={language} now={now} threshold={threshold} />
            ))}
          </div>
        </div>
      ))}

      {hint && <p className="mt-2 text-xs leading-snug text-neutral-400">{t(hint)}</p>}
      {report.status === "notConnected" && (bridge.state === "available" || bridge.state === "occupied") && (
        <button
          type="button"
          onClick={() => onConnect(bridge.state === "occupied")}
          disabled={busy}
          className="mt-2 rounded bg-sky-600 px-2.5 py-1 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-50"
        >
          {bridge.state === "occupied" ? t("chain") : t("connect")}
        </button>
      )}
      {report.detail && report.status !== "ok" && <p className="mt-1 truncate text-[11px] text-neutral-500" title={report.detail}>{report.detail}</p>}

      {report.groups.length > 0 && (
        <footer className="mt-2 flex items-center justify-between gap-2 text-[11px] text-neutral-500">
          <span>{report.source ? t(sourceKey[report.source] ?? "sourceAppServer") : null}</span>
          <span>
            {report.observedAt !== null && isOld(report)
              ? t("dataAge", { time: clock(report.observedAt, now, language) })
              : t("updated", { time: clock(report.fetchedAt, now, language) })}
          </span>
        </footer>
      )}
    </section>
  );
}

function cardHint(report: ProviderReport, bridge: BridgeState["state"]): MessageKey | null {
  switch (report.status) {
    case "notInstalled":
      return report.id === "claude" ? "bridgeUnavailable" : "notInstalledHint";
    case "notConnected":
      return bridge === "occupied" ? "claudeChainHint" : "claudeConnectHint";
    case "noData":
      return report.id === "claude" ? "claudeNoDataHint" : null;
    case "error":
      return "errorHint";
    case "stale":
      return report.id === "codex" ? "codexStaleHint" : report.id === "claude" ? "claudeStaleHint" : null;
    default:
      return null;
  }
}

function WindowRow({ window, language, now, threshold }: { window: QuotaWindow; language: Language; now: number; threshold: number }) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const name = window.kind === "fiveHour" ? t("fiveHour") : window.kind === "weekly" ? t("weekly") : t("window");
  // A passed reset means the shown value is outdated: hide the number rather than imply it is current.
  const passed = window.resetPassed || (window.resetsAt !== null && window.resetsAt <= now);
  const tone = barTone[level(window.remainingPercent, threshold)];
  const runOut = passed ? null : runsOutIn(window, now);
  const reset = passed
    ? t("resetPassed")
    : window.resetsAt === null
      ? window.remainingPercent >= 100
        ? t("noActiveWindow")
        : t("resetUnknown")
      : t("resetsIn", { time: duration(window.resetsAt - now, language) });
  return (
    <div>
      <div className="flex items-baseline justify-between text-xs">
        <span className="text-neutral-300">{name}</span>
        <span className="tabular-nums text-neutral-100">
          {passed ? "—" : <>{percent(window.remainingPercent, language)} <span className="text-neutral-500">{t("left")}</span></>}
        </span>
      </div>
      <div
        className="mt-1 h-1.5 overflow-hidden rounded-full bg-neutral-800"
        role="progressbar"
        aria-label={name}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={passed ? undefined : Math.floor(window.remainingPercent)}
      >
        {!passed && <div className={`h-full ${tone}`} style={{ width: `${Math.max(0, Math.min(100, window.remainingPercent))}%` }} />}
      </div>
      <div className="mt-0.5 text-[11px] tabular-nums text-neutral-500">{reset}</div>
      {runOut !== null && <div className="text-[11px] tabular-nums text-amber-300">{t("runsOut", { time: duration(runOut, language) })}</div>}
    </div>
  );
}
