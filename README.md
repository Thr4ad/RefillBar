# QuotaDeck

<p align="center"><img src="docs/demo.gif" alt="QuotaDeck widget: detailed view, compact view, one-line view and see-through mode" width="440"></p>

QuotaDeck is a Windows-first (Windows 10/11 x64) desktop application that displays remaining usage quota for Codex, Claude Code, and Antigravity. It is built with Tauri v2, Rust, React, TypeScript, and Tailwind CSS.

## Provider Support

| Provider | Support | Method and Notes |
| --- | --- | --- |
| Codex | Full | Queries the official `codex app-server` via JSON-RPC (`account/rateLimits/read`) using the existing Codex sign-in. If that fails, falls back to the last rate-limit values written to `~/.codex/sessions`, labeled `Last known` with their timestamp. |
| Antigravity | Full | Runs `agy usage --json` and displays each model group (for example, Gemini models; Claude and GPT models) separately. |
| Claude Code | Limited | Receives plan limits from Claude Code's status line command (Pro, Max, and Ultra plans, available after the first response in a session). Values update only while Claude Code is in use. API-key users have no plan limits to display. |

## Features

- Displays 5-hour window and weekly window remaining percentages, reset countdowns, data source, and data freshness for each provider.
- Reports missing state explicitly as `Not installed`, `Not connected`, `No data yet`, or `Unavailable` rather than estimating usage from token counts.
- Manual refresh and configurable automatic refresh (off, or 1 to 60 minutes; default 5 minutes).
- Desktop notifications when a quota window drops below a threshold (default 10%) and when a window refills.
- System tray integration: left-click toggles the window; context menu offers Show, Refresh, and Quit; closing the window hides it to the tray.
- Optional launch at Windows startup (starts minimized).
- English and Turkish user interface.

## Privacy

- Runs locally with no backend, no paid API, and no telemetry.
- QuotaDeck makes no network calls itself; only the underlying CLIs communicate with their respective services.
- Never reads OAuth tokens or credential files, and stores no credentials.
- Persists only rate-limit numbers, reset timestamps, and user preferences:
  - Claude Code bridge data: `%LOCALAPPDATA%\QuotaDeck\claude-rate-limits.json`
  - Application settings: `settings.json` in the application config directory
- Never estimates or guesses quota from local token counts.

## Install

### Requirements

- Windows 10 or Windows 11 (x64) with WebView2 (preinstalled on Windows 11).
- The CLI for each tool you want to track (`codex`, `agy`, `claude`) installed, signed in, and available on `PATH`.

### Setup

1. Download `QuotaDeck_<version>_x64-setup.exe` from GitHub Releases.
2. Run the NSIS installer. It performs a per-user installation and does not require administrator privileges.

Note: Windows SmartScreen may display a warning because release binaries are unsigned.

## Claude Code Connection

Claude Code exposes subscription plan rate limits only to its configured status line command (supported on Pro, Max, and Ultra plans after the first assistant response in a session; API-key usage has no plan limits).

- Click **Connect** in QuotaDeck to register QuotaDeck as Claude Code's status line command in `~/.claude/settings.json`.
- Already have a status line? Click **Connect alongside**: QuotaDeck reads the limits and then runs your status line with the same input, so Claude Code shows exactly what it showed before. Your original entry is kept and restored on **Disconnect** and when QuotaDeck is uninstalled.
- Only the `statusLine` entry is added; every other setting and its order is kept. No copy of the settings file is made, because it may contain secrets. If Claude Code changes the file at the same moment, nothing is written.
- The command is the installed `quotadeck.exe` path followed by `--claude-statusline`. It keeps only `rate_limits` from the status line input (no session id, paths or model) and prints a one-line summary.
- A status line set by another tool is never overwritten; it can only be chained as described above.
- Quota values update only while Claude Code is actively used.
- Click **Disconnect** to remove QuotaDeck's entry; settings not created by QuotaDeck are left unchanged.

## Build from Source

### Prerequisites

- Rust (stable toolchain)
- Node.js 20+
- WebView2 Runtime (preinstalled on Windows 11)

### Build and Run

```powershell
npm ci
npm run tauri dev
npm run tauri build
```

The NSIS installer is output to `src-tauri/target/release/bundle/nsis`.

### Tests and Linting

```powershell
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
```

To run optional ignored tests against real CLIs installed on the local machine:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

## License

Released under the MIT License.

## Disclaimer

QuotaDeck is an independent open-source project and is not affiliated with, endorsed by, or sponsored by OpenAI, Anthropic, or Google. All product names belong to their respective owners.
