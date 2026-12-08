export type Language = "en" | "tr";

const en = {
  refresh: "Refresh",
  refreshing: "Refreshing…",
  settings: "Settings",
  back: "Back",
  loading: "Reading quotas…",
  fiveHour: "5-hour",
  weekly: "Weekly",
  window: "Window",
  left: "left",
  resetsIn: "Resets in {time}",
  noActiveWindow: "No active window",
  resetUnknown: "Reset time not reported",
  resetPassed: "Refilled · waiting for new data",
  updated: "Updated {time}",
  dataAge: "Data from {time}",
  statusOk: "Live",
  statusStale: "Last known",
  statusNotInstalled: "Not installed",
  statusNotConnected: "Not connected",
  statusNoData: "No data yet",
  statusError: "Unavailable",
  sourceAppServer: "Codex app-server",
  sourceSessionLog: "Codex session log",
  sourceAgyUsage: "agy usage",
  sourceStatusLine: "Claude Code status line",
  notInstalledHint: "The command-line tool was not found on PATH.",
  errorHint: "Could not read the quota. Nothing is shown rather than a guess.",
  codexStaleHint: "Live read failed; showing the last values Codex saved.",
  claudeConnectHint:
    "Claude Code reports plan limits only to its status line. Connect QuotaDeck as the status line to read them. No token is accessed.",
  claudeNoDataHint: "Connected. Values appear after Claude Code answers once (Pro, Max and Ultra plans).",
  claudeOccupied: "Another status line is configured in Claude Code. QuotaDeck will not replace it.",
  connect: "Connect",
  disconnect: "Disconnect",
  autoRefresh: "Automatic refresh",
  off: "Off",
  minutes: "{n} min",
  language: "Language",
  languageAuto: "System",
  notifications: "Notifications",
  notificationsHint: "Below {n}% left and when a window refills",
  lowThreshold: "Low quota threshold",
  autostart: "Start with Windows",
  claudeBridge: "Claude Code status line",
  bridgeConnected: "Connected",
  bridgeAvailable: "Not connected",
  bridgeOccupied: "Used by another tool",
  bridgeUnavailable: "Claude Code not found",
  settingsNotSaved: "Settings could not be saved.",
  autostartFailed: "Start with Windows could not be changed.",
  bridgeFailed: "Claude Code settings could not be changed.",
  bridgeInvalidSettings: "Claude Code settings.json is not valid JSON; it was left untouched.",
  bridgeOccupiedError: "Another status line is configured; it was left untouched.",
  bridgeUnsafePath: "QuotaDeck is installed in a folder whose path cannot be used as a Claude Code command. Reinstall it in the default folder.",
  bridgeChanged: "Claude Code changed its settings at the same moment. Nothing was written; try again.",
  claudeStaleHint: "Claude Code sends limits only while it is in use. These are the last values it sent.",
  privacy: "Local only · no telemetry",
  justNow: "just now",
};

export type MessageKey = keyof typeof en;

const tr: Record<MessageKey, string> = {
  refresh: "Yenile",
  refreshing: "Yenileniyor…",
  settings: "Ayarlar",
  back: "Geri",
  loading: "Kotalar okunuyor…",
  fiveHour: "5 saatlik",
  weekly: "Haftalık",
  window: "Pencere",
  left: "kaldı",
  resetsIn: "{time} sonra yenilenir",
  noActiveWindow: "Aktif pencere yok",
  resetUnknown: "Yenilenme zamanı bildirilmedi",
  resetPassed: "Yenilendi · yeni veri bekleniyor",
  updated: "Güncellendi: {time}",
  dataAge: "Veri zamanı: {time}",
  statusOk: "Canlı",
  statusStale: "Son bilinen",
  statusNotInstalled: "Kurulu değil",
  statusNotConnected: "Bağlı değil",
  statusNoData: "Henüz veri yok",
  statusError: "Alınamadı",
  sourceAppServer: "Codex app-server",
  sourceSessionLog: "Codex oturum kaydı",
  sourceAgyUsage: "agy usage",
  sourceStatusLine: "Claude Code durum çubuğu",
  notInstalledHint: "Komut satırı aracı PATH üzerinde bulunamadı.",
  errorHint: "Kota okunamadı. Tahmin göstermek yerine boş bırakıldı.",
  codexStaleHint: "Canlı okuma başarısız; Codex'in kaydettiği son değerler gösteriliyor.",
  claudeConnectHint:
    "Claude Code plan limitlerini yalnız durum çubuğuna bildirir. Okumak için QuotaDeck'i durum çubuğu olarak bağlayın. Hiçbir token'a erişilmez.",
  claudeNoDataHint: "Bağlandı. Değerler Claude Code bir kez yanıt verdikten sonra görünür (Pro, Max ve Ultra planları).",
  claudeOccupied: "Claude Code'da başka bir durum çubuğu ayarlı. QuotaDeck onu değiştirmez.",
  connect: "Bağla",
  disconnect: "Bağlantıyı kes",
  autoRefresh: "Otomatik yenileme",
  off: "Kapalı",
  minutes: "{n} dk",
  language: "Dil",
  languageAuto: "Sistem",
  notifications: "Bildirimler",
  notificationsHint: "%{n} altına inince ve pencere yenilenince",
  lowThreshold: "Düşük kota eşiği",
  autostart: "Windows ile başlat",
  claudeBridge: "Claude Code durum çubuğu",
  bridgeConnected: "Bağlı",
  bridgeAvailable: "Bağlı değil",
  bridgeOccupied: "Başka bir araç kullanıyor",
  bridgeUnavailable: "Claude Code bulunamadı",
  settingsNotSaved: "Ayarlar kaydedilemedi.",
  autostartFailed: "Windows ile başlatma değiştirilemedi.",
  bridgeFailed: "Claude Code ayarları değiştirilemedi.",
  bridgeInvalidSettings: "Claude Code settings.json geçerli JSON değil; dokunulmadı.",
  bridgeOccupiedError: "Başka bir durum çubuğu ayarlı; dokunulmadı.",
  bridgeUnsafePath: "QuotaDeck'in kurulu olduğu klasör yolu Claude Code komutu olarak kullanılamıyor. Varsayılan klasöre yeniden kurun.",
  bridgeChanged: "Claude Code aynı anda ayarlarını değiştirdi. Hiçbir şey yazılmadı; yeniden deneyin.",
  claudeStaleHint: "Claude Code limitleri yalnız kullanılırken gönderir. Bunlar gönderdiği son değerler.",
  privacy: "Yalnız yerel · telemetri yok",
  justNow: "az önce",
};

export const messages: Record<Language, Record<MessageKey, string>> = { en, tr };

export function resolveLanguage(setting: "auto" | Language, browser: string | undefined): Language {
  if (setting !== "auto") return setting;
  return browser?.toLowerCase().startsWith("tr") ? "tr" : "en";
}

export function translate(language: Language, key: MessageKey, values: Record<string, string | number> = {}): string {
  return messages[language][key].replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? `{${name}}`));
}

/** Maps an error code returned by a Rust command to a message key. */
export function errorKey(code: string): MessageKey {
  if (code === "bridgeOccupied") return "bridgeOccupiedError";
  return code in en ? (code as MessageKey) : "bridgeFailed";
}
