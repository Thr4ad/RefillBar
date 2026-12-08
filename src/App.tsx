import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { CompactCard, MiniRow } from "./CompactCard";
import { errorKey, resolveLanguage, translate } from "./i18n";
import type { MessageKey } from "./i18n";
import { ProviderCard } from "./ProviderCard";
import { SettingsPanel } from "./SettingsPanel";
import type { Settings, Snapshot } from "./types";

const nowSeconds = () => Math.floor(Date.now() / 1000);

/** Below this size the widget switches to the dense layout. */
const isCompact = () => window.innerWidth < 300 || window.innerHeight < 400;
/** Below this height only one line per provider fits. */
const isMini = () => window.innerHeight < 180;

export default function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [now, setNow] = useState(nowSeconds);
  const [showSettings, setShowSettings] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<MessageKey | null>(null);
  const [compact, setCompact] = useState(isCompact);
  const [mini, setMini] = useState(isMini);
  const [previewOpacity, setPreviewOpacity] = useState<number | null>(null);

  const language = resolveLanguage(snapshot?.settings.language ?? "auto", navigator.language);
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);

  useEffect(() => {
    let stop: (() => void) | undefined;
    listen<Snapshot>("snapshot", event => setSnapshot(event.payload)).then(unlisten => (stop = unlisten));
    invoke<Snapshot>("get_snapshot").then(setSnapshot);
    const resize = () => {
      setCompact(isCompact());
      setMini(isMini());
    };
    window.addEventListener("resize", resize);
    return () => {
      stop?.();
      window.removeEventListener("resize", resize);
    };
  }, []);

  useEffect(() => {
    document.documentElement.lang = language;
    invoke("set_language", { language });
  }, [language]);

  // Countdowns tick once a second, and only while the window is visible.
  useEffect(() => {
    const tick = () => document.visibilityState === "visible" && setNow(nowSeconds());
    const timer = window.setInterval(tick, 1000);
    document.addEventListener("visibilitychange", tick);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", tick);
    };
  }, []);

  const run = useCallback(async (command: string, args?: Record<string, unknown>) => {
    setBusy(true);
    setError(null);
    try {
      setSnapshot(await invoke<Snapshot>(command, args));
    } catch (code) {
      setError(errorKey(String(code)));
    } finally {
      setBusy(false);
    }
  }, []);

  const refreshing = snapshot?.refreshing ?? true;
  const pinned = snapshot?.settings.alwaysOnTop ?? true;
  const save = (settings: Settings) => run("save_settings", { settings });
  const Card = compact ? CompactCard : ProviderCard;
  const opacity = (previewOpacity ?? snapshot?.settings.opacity ?? 100) / 100;
  // Cards sit on the surface, so they fade a little less to stay legible.
  const surfaceStyle = { "--surface": opacity, "--card": Math.min(1, opacity + 0.15) } as React.CSSProperties;

  return (
    <main
      className="widget surface flex h-full flex-col overflow-hidden rounded-lg border border-neutral-700/60 text-neutral-100"
      style={surfaceStyle}
      // While settings are open the pointer is over the widget; keep the chosen opacity visible.
      data-solid-hover={String(Boolean(snapshot?.settings.solidOnHover) && !showSettings)}
    >
      {/* The whole bar drags the widget; only elements carrying the attribute start a drag. */}
      <header data-tauri-drag-region className="flex h-6 shrink-0 cursor-move items-center gap-px border-b border-neutral-800/70 pl-2 pr-0.5">
        <h1 data-tauri-drag-region className="mr-auto truncate text-[11px] font-semibold tracking-tight text-neutral-400">
          QuotaDeck
        </h1>
        {!showSettings && (
          <IconButton label={refreshing ? t("refreshing") : t("refresh")} disabled={refreshing} spin={refreshing} onClick={() => invoke("refresh_now")}>
            <path d="M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3h-3" />
          </IconButton>
        )}
        {snapshot && (
          <IconButton label={pinned ? t("unpin") : t("pin")} active={pinned} disabled={busy} onClick={() => save({ ...snapshot.settings, alwaysOnTop: !pinned })}>
            <path d="M6 2.5h4M7 2.5v4L4.5 9h7L9 6.5v-4M8 9v4.5" />
          </IconButton>
        )}
        <IconButton label={showSettings ? t("back") : t("settings")} active={showSettings} onClick={() => setShowSettings(value => !value)}>
          {showSettings ? (
            <path d="M10 3.5 5.5 8l4.5 4.5" />
          ) : (
            <>
              <circle cx="8" cy="8" r="2" />
              <path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4" />
            </>
          )}
        </IconButton>
        <IconButton label={t("hide")} onClick={() => invoke("hide_window")}>
          <path d="M4 4l8 8M12 4l-8 8" />
        </IconButton>
      </header>

      <div className={`flex-1 overflow-y-auto ${compact ? "space-y-1 p-1" : "space-y-2 p-2"}`}>
        {error && (
          <p role="alert" className="rounded border border-red-900 bg-red-950/50 px-2 py-1.5 text-xs text-red-200">
            {t(error)}
          </p>
        )}
        {!snapshot || (snapshot.reports.length === 0 && refreshing) ? (
          <p className="p-4 text-center text-xs text-neutral-500">{t("loading")}</p>
        ) : showSettings ? (
          <SettingsPanel
            snapshot={snapshot}
            language={language}
            busy={busy}
            onSave={save}
            onAutostart={enabled => run("set_autostart", { enabled })}
            onBridge={(connect, chain) => (connect ? run("claude_connect", { chain }) : run("claude_disconnect"))}
            onPreviewOpacity={setPreviewOpacity}
          />
        ) : mini ? (
          snapshot.reports.map(report => (
            <MiniRow key={report.id} report={report} language={language} now={now} threshold={snapshot.settings.lowThreshold} />
          ))
        ) : (
          snapshot.reports.map(report => (
            <Card
              key={report.id}
              report={report}
              language={language}
              now={now}
              threshold={snapshot.settings.lowThreshold}
              bridge={snapshot.bridge}
              busy={busy}
              onConnect={chain => run("claude_connect", { chain })}
            />
          ))
        )}
      </div>
    </main>
  );
}

function IconButton({
  label,
  active = false,
  disabled = false,
  spin = false,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  disabled?: boolean;
  spin?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={active}
      disabled={disabled}
      onClick={onClick}
      className={`grid h-5 w-5 shrink-0 cursor-default place-items-center rounded hover:bg-neutral-800 disabled:opacity-40 ${active ? "text-sky-400" : "text-neutral-400"}`}
    >
      <svg viewBox="0 0 16 16" className={`h-3 w-3 ${spin ? "animate-spin" : ""}`} fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        {children}
      </svg>
    </button>
  );
}
