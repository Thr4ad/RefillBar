import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { errorKey, resolveLanguage, translate } from "./i18n";
import type { MessageKey } from "./i18n";
import { ProviderCard } from "./ProviderCard";
import { SettingsPanel } from "./SettingsPanel";
import type { Settings, Snapshot } from "./types";

const nowSeconds = () => Math.floor(Date.now() / 1000);

export default function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [now, setNow] = useState(nowSeconds);
  const [showSettings, setShowSettings] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<MessageKey | null>(null);

  const language = resolveLanguage(snapshot?.settings.language ?? "auto", navigator.language);
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);

  useEffect(() => {
    let stop: (() => void) | undefined;
    listen<Snapshot>("snapshot", event => setSnapshot(event.payload)).then(unlisten => (stop = unlisten));
    invoke<Snapshot>("get_snapshot").then(setSnapshot);
    return () => stop?.();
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

  return (
    <main className="flex h-full flex-col bg-neutral-950 text-neutral-100">
      <header className="flex items-center justify-between border-b border-neutral-800 px-3 py-2">
        <h1 className="text-sm font-semibold tracking-tight">QuotaDeck</h1>
        <div className="flex gap-1.5">
          {!showSettings && (
            <button
              type="button"
              onClick={() => invoke("refresh_now")}
              disabled={refreshing}
              className="rounded border border-neutral-700 px-2 py-1 text-xs text-neutral-200 hover:bg-neutral-800 disabled:opacity-50"
            >
              {refreshing ? t("refreshing") : t("refresh")}
            </button>
          )}
          <button
            type="button"
            onClick={() => setShowSettings(value => !value)}
            className="rounded border border-neutral-700 px-2 py-1 text-xs text-neutral-200 hover:bg-neutral-800"
          >
            {showSettings ? t("back") : t("settings")}
          </button>
        </div>
      </header>

      <div className="flex-1 space-y-2 overflow-y-auto p-2.5">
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
            onSave={(settings: Settings) => run("save_settings", { settings })}
            onAutostart={enabled => run("set_autostart", { enabled })}
            onBridge={connect => run(connect ? "claude_connect" : "claude_disconnect")}
          />
        ) : (
          snapshot.reports.map(report => (
            <ProviderCard
              key={report.id}
              report={report}
              language={language}
              now={now}
              threshold={snapshot.settings.lowThreshold}
              bridge={snapshot.bridge}
              busy={busy}
              onConnect={() => run("claude_connect")}
            />
          ))
        )}
      </div>

      <footer className="border-t border-neutral-800 px-3 py-1.5 text-center text-[11px] text-neutral-600">{t("privacy")}</footer>
    </main>
  );
}
