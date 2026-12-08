# Security Policy

## Scope and Supported Versions

Only the latest published release of QuotaDeck receives security updates. Older releases are not supported.

## Reporting a Vulnerability

Report security vulnerabilities privately through GitHub private vulnerability reporting on this repository:

1. Open the repository on GitHub.
2. Go to the **Security** tab.
3. Click **Report a vulnerability** and include reproduction steps and affected components.

Do not open public GitHub issues or pull requests for suspected security vulnerabilities.

## In Scope and Out of Scope

### In Scope

- Vulnerabilities in QuotaDeck's Rust backend or React frontend.
- Unsafe process invocation or argument handling when calling `codex`, `agy`, or `claude`.
- Unsafe local file reading or writing (`~/.claude/settings.json`, `%LOCALAPPDATA%\QuotaDeck\claude-rate-limits.json`, `settings.json`, and `~/.codex/sessions`).
- Tauri IPC command exposure or privilege issues.

### Out of Scope

- Vulnerabilities within the upstream third-party tools (`codex`, `agy`, `claude`) or their remote services.
- Issues present only in older releases of QuotaDeck.
- Windows SmartScreen warnings resulting from unsigned release installers.

## Data Handling Summary

- **No network access by QuotaDeck:** QuotaDeck runs locally, operates no backend, sends no telemetry, and makes no network requests itself. Network requests are performed solely by the official CLIs (`codex` and `agy`) or by Claude Code during normal user sessions.
- **No credential access:** QuotaDeck never reads OAuth tokens or credential files and never stores credentials.
- **Local storage only:**
  - `%LOCALAPPDATA%\QuotaDeck\claude-rate-limits.json` stores rate-limit numbers and reset times passed by Claude Code's status line command.
  - `settings.json` in the application config directory stores user preferences (refresh interval, alert threshold, language, startup preference).
  - `~/.codex/sessions` is read solely as a read-only fallback for the most recent rate-limit metadata logged by Codex.
  - `~/.claude/settings.json` is modified only when the user explicitly clicks **Connect** or **Disconnect**. Only the `statusLine` entry changes, no copy of the file is written, and a status line configured by another tool is never replaced or removed.
