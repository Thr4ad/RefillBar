import type { Language, MessageKey } from "./i18n";
import { translate } from "./i18n";
import type { Settings, Snapshot } from "./types";

const INTERVALS = [0, 1, 2, 5, 10, 15, 30, 60];

interface Props {
  snapshot: Snapshot;
  language: Language;
  busy: boolean;
  onSave: (settings: Settings) => void;
  onAutostart: (enabled: boolean) => void;
  onBridge: (connect: boolean) => void;
}

export function SettingsPanel({ snapshot, language, busy, onSave, onAutostart, onBridge }: Props) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const { settings, bridge } = snapshot;
  const update = (patch: Partial<Settings>) => onSave({ ...settings, ...patch });
  const bridgeLabel: Record<typeof bridge.state, MessageKey> = {
    connected: "bridgeConnected",
    available: "bridgeAvailable",
    occupied: "bridgeOccupied",
    unavailable: "bridgeUnavailable",
  };
  const select = "rounded border border-neutral-700 bg-neutral-800 px-2 py-1 text-xs text-neutral-100";

  return (
    <div className="space-y-1 rounded-lg border border-neutral-800 bg-neutral-900 p-3 text-xs text-neutral-300">
      <Row label={t("autoRefresh")}>
        <select className={select} value={settings.refreshMinutes} disabled={busy} onChange={event => update({ refreshMinutes: Number(event.target.value) })}>
          {INTERVALS.map(minutes => (
            <option key={minutes} value={minutes}>
              {minutes === 0 ? t("off") : t("minutes", { n: minutes })}
            </option>
          ))}
        </select>
      </Row>
      <Row label={t("language")}>
        <select className={select} value={settings.language} disabled={busy} onChange={event => update({ language: event.target.value as Settings["language"] })}>
          <option value="auto">{t("languageAuto")}</option>
          <option value="tr">Türkçe</option>
          <option value="en">English</option>
        </select>
      </Row>
      <Row label={t("notifications")} hint={t("notificationsHint", { n: settings.lowThreshold })}>
        <Toggle checked={settings.notifications} disabled={busy} label={t("notifications")} onChange={notifications => update({ notifications })} />
      </Row>
      <Row label={t("lowThreshold")}>
        <select className={select} value={settings.lowThreshold} disabled={busy} onChange={event => update({ lowThreshold: Number(event.target.value) })}>
          {[5, 10, 15, 20, 25].map(value => (
            <option key={value} value={value}>
              %{value}
            </option>
          ))}
        </select>
      </Row>
      <Row label={t("alwaysOnTop")}>
        <Toggle checked={settings.alwaysOnTop} disabled={busy} label={t("alwaysOnTop")} onChange={alwaysOnTop => update({ alwaysOnTop })} />
      </Row>
      <Row label={t("autostart")}>
        <Toggle checked={snapshot.autostart} disabled={busy} label={t("autostart")} onChange={onAutostart} />
      </Row>
      <Row label={t("claudeBridge")} hint={t(bridgeLabel[bridge.state])}>
        {bridge.state === "connected" && (
          <button type="button" disabled={busy} onClick={() => onBridge(false)} className="rounded border border-neutral-700 px-2 py-1 hover:bg-neutral-800 disabled:opacity-50">
            {t("disconnect")}
          </button>
        )}
        {bridge.state === "available" && (
          <button type="button" disabled={busy} onClick={() => onBridge(true)} className="rounded bg-sky-600 px-2 py-1 text-white hover:bg-sky-500 disabled:opacity-50">
            {t("connect")}
          </button>
        )}
      </Row>
      <p className="pt-2 text-center text-[11px] text-neutral-600">{t("privacy")}</p>
    </div>
  );
}

function Row({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex min-h-9 items-center justify-between gap-3 py-1">
      <div>
        <div className="text-neutral-200">{label}</div>
        {hint && <div className="text-[11px] text-neutral-500">{hint}</div>}
      </div>
      {children}
    </div>
  );
}

function Toggle({ checked, disabled, label, onChange }: { checked: boolean; disabled: boolean; label: string; onChange: (value: boolean) => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition-colors disabled:opacity-50 ${checked ? "bg-sky-600" : "bg-neutral-700"}`}
    >
      <span className={`absolute left-0.5 top-0.5 h-4 w-4 rounded-full bg-white shadow transition-transform ${checked ? "translate-x-4" : "translate-x-0"}`} />
    </button>
  );
}
