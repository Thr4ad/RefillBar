import type { Language, MessageKey } from "./i18n";
import { translate } from "./i18n";
import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";
import type { Settings, Snapshot } from "./types";

const INTERVALS = [0, 1, 2, 5, 10, 15, 30, 60];

interface Props {
  snapshot: Snapshot;
  language: Language;
  busy: boolean;
  onSave: (settings: Settings) => void;
  onAutostart: (enabled: boolean) => void;
  onBridge: (connect: boolean, chain: boolean) => void;
  /** Live opacity while the slider moves; null when it is released. */
  onPreviewOpacity: (opacity: number | null) => void;
}

export function SettingsPanel({ snapshot, language, busy, onSave, onAutostart, onBridge, onPreviewOpacity }: Props) {
  const [opacity, setOpacity] = useState<number | null>(null);
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    getVersion().then(setVersion, () => setVersion(null));
  }, []);
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const { settings, bridge } = snapshot;
  const update = (patch: Partial<Settings>) => onSave({ ...settings, ...patch });
  // The slider previews live and saves once, when it is released.
  const commitOpacity = () => {
    if (opacity !== null && opacity !== settings.opacity) update({ opacity });
    setOpacity(null);
    onPreviewOpacity(null);
  };
  const bridgeLabel: Record<typeof bridge.state, MessageKey> = {
    connected: "bridgeConnected",
    available: "bridgeAvailable",
    occupied: "bridgeOccupied",
    unavailable: "bridgeUnavailable",
  };
  const select = "rounded border border-neutral-700 bg-neutral-800 px-2 py-1 text-xs text-neutral-100";

  return (
    <div className="card space-y-1 rounded-lg border border-neutral-800/70 p-3 text-xs text-neutral-300">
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
      <Row label={t("opacity")} hint={t("opacityHint")}>
        <div className="flex items-center gap-2">
          <input
            type="range"
            min={30}
            max={100}
            step={5}
            value={opacity ?? settings.opacity}
            disabled={busy}
            aria-label={t("opacity")}
            className="w-24 accent-sky-500"
            onChange={event => {
              const value = Number(event.target.value);
              setOpacity(value);
              onPreviewOpacity(value);
            }}
            onPointerUp={() => commitOpacity()}
            onKeyUp={() => commitOpacity()}
            onBlur={() => commitOpacity()}
          />
          <span className="w-9 text-right tabular-nums text-neutral-400">{language === "tr" ? `%${opacity ?? settings.opacity}` : `${opacity ?? settings.opacity}%`}</span>
        </div>
      </Row>
      <Row label={t("solidOnHover")} hint={t("solidOnHoverHint")}>
        <Toggle checked={settings.solidOnHover} disabled={busy} label={t("solidOnHover")} onChange={solidOnHover => update({ solidOnHover })} />
      </Row>
      <Row label={t("autostart")}>
        <Toggle checked={snapshot.autostart} disabled={busy} label={t("autostart")} onChange={onAutostart} />
      </Row>
      <Row label={t("claudeBridge")} hint={bridge.state === "connected" && bridge.chained ? t("bridgeConnectedChained") : t(bridgeLabel[bridge.state])}>
        {bridge.state === "connected" && (
          <button type="button" disabled={busy} onClick={() => onBridge(false, false)} className="rounded border border-neutral-700 px-2 py-1 hover:bg-neutral-800 disabled:opacity-50">
            {t("disconnect")}
          </button>
        )}
        {(bridge.state === "available" || bridge.state === "occupied") && (
          <button type="button" disabled={busy} title={bridge.state === "occupied" ? t("claudeChainHint") : undefined} onClick={() => onBridge(true, bridge.state === "occupied")} className="rounded bg-sky-600 px-2 py-1 text-white hover:bg-sky-500 disabled:opacity-50">
            {bridge.state === "occupied" ? t("chain") : t("connect")}
          </button>
        )}
      </Row>
      <p className="pt-2 text-center text-[11px] text-neutral-600">{t("privacy")}</p>
      {version && <p className="text-center text-[11px] text-neutral-600">RefillBar {version}</p>}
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
