# RefillBar

**See how much Codex, Claude Code and Antigravity quota you have left, without opening a usage page.**

Hitting a 5-hour or weekly limit in the middle of a task breaks your flow, and checking each tool's usage page isn't much better. RefillBar keeps the remaining %, reset countdowns and a pace-based run-out estimate in a small see-through widget in the corner of your screen.

<p align="center"><img src="docs/demo.gif" alt="RefillBar at 30% opacity over a code editor: the quota stays in view while the code behind it stays readable" width="640"></p>

- **Stays out of the way:** set the background to 30–100% opacity and shrink it to one line per tool; the code behind it stays readable.
- **Warns you early:** a tray / menu bar meter, plus notifications when a quota drops below your threshold and when it refills.
- **Keeps your setup:** one-click Claude Code connect, or **Connect alongside** to keep your own status line exactly as it is.
- **Private by design:** RefillBar makes no network requests itself, sends no telemetry and never reads tokens or credentials.
- **Small and free:** Windows (1.7 MB installer), macOS and Linux. MIT licensed.

**[Download v0.1.0](https://github.com/Thr4ad/RefillBar/releases/latest)** for Windows, macOS or Linux. Builds are not code-signed yet; see [Install](#install) for the first-launch warning.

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
- Optional launch at login (starts minimized).
- English and Turkish user interface.

## Privacy

- Runs locally with no backend, no paid API, and no telemetry.
- RefillBar makes no network calls itself; only the underlying CLIs communicate with their respective services.
- Never reads OAuth tokens or credential files, and stores no credentials.
- Persists only rate-limit numbers, reset timestamps, and user preferences:
  - Claude Code bridge data: `claude-rate-limits.json` in `%LOCALAPPDATA%\RefillBar` (Windows), `~/Library/Application Support/RefillBar` (macOS) or `~/.local/share/RefillBar` (Linux)
  - Application settings: `settings.json` in the application config directory
- Never estimates or guesses quota from local token counts.

## Install

### Requirements

- Windows 10/11 (x64), macOS 10.15 or later (Intel and Apple silicon), or a 64-bit Linux desktop with a system tray.
- The CLI for each tool you want to track (`codex`, `agy`, `claude`) installed, signed in, and available on `PATH`.

### Setup

Download the file for your system from [GitHub Releases](https://github.com/Thr4ad/RefillBar/releases):

| System | File | Notes |
|---|---|---|
| Windows | `RefillBar_<version>_x64-setup.exe` | Per-user install, no administrator rights. |
| macOS | `RefillBar_<version>_universal.dmg` | Drag RefillBar to Applications. It lives in the menu bar, not the Dock. |
| Linux | `.AppImage`, `.deb` or `.rpm` | The AppImage needs no install: `chmod +x` and run. |

Release binaries are not code-signed yet:

- **Windows:** SmartScreen may show "Windows protected your PC". Choose **More info** > **Run anyway**.
- **macOS:** the first time, right-click RefillBar in Applications and choose **Open**. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/RefillBar.app`.

### Uninstall

- **Windows:** Settings > Apps > RefillBar > Uninstall (or `uninstall.exe` in `%LOCALAPPDATA%\RefillBar`). The uninstaller first gives Claude Code its status line back.
- **macOS:** click **Disconnect** on the Claude Code card if connected, then move RefillBar from Applications to the Trash.
- **Linux:** click **Disconnect** if connected, then delete the AppImage or remove the `refillbar` package.

## Claude Code Connection

Claude Code exposes subscription plan rate limits only to its configured status line command (supported on Pro, Max, and Ultra plans after the first assistant response in a session; API-key usage has no plan limits).

- Click **Connect** in RefillBar to register RefillBar as Claude Code's status line command in `~/.claude/settings.json`.
- Already have a status line? Click **Connect alongside**: RefillBar reads the limits and then runs your status line with the same input, so Claude Code shows exactly what it showed before. Your original entry is kept and restored on **Disconnect** and when RefillBar is uninstalled on Windows. On macOS and Linux, click **Disconnect** before deleting the app.
- Only the `statusLine` entry is added; every other setting and its order is kept. No copy of the settings file is made, because it may contain secrets. If Claude Code changes the file at the same moment, nothing is written.
- The command is the installed RefillBar program (or the AppImage file) followed by `--claude-statusline`. It keeps only `rate_limits` from the status line input (no session id, paths or model) and prints a one-line summary.
- A status line set by another tool is never overwritten; it can only be chained as described above.
- Quota values update only while Claude Code is actively used.
- Click **Disconnect** to remove RefillBar's entry; settings not created by RefillBar are left unchanged.

## Build from Source

### Prerequisites

- Rust (stable toolchain)
- Node.js 20+
- Windows: WebView2 Runtime (preinstalled on Windows 11)
- macOS: Xcode Command Line Tools
- Linux: the [Tauri system packages](https://v2.tauri.app/start/prerequisites/#linux) (WebKitGTK 4.1, libayatana-appindicator)

### Build and Run

```powershell
npm ci
npm run tauri dev
npm run tauri build
```

Installers are written to `src-tauri/target/release/bundle/` (NSIS on Windows, app and DMG on macOS, AppImage, deb and rpm on Linux).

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

## Code signing policy

Release binaries are built only by the [Release workflow](.github/workflows/release.yml) on GitHub-hosted runners, from tagged commits of this repository. Every release is approved manually before it is published or signed. Windows signing through SignPath Foundation has been requested; current releases are not yet signed.

Team roles:

- Committers and approvers: [Thr4ad](https://github.com/Thr4ad)
- Reviewers: every pull request from outside the team is reviewed by a committer before it is merged.

Privacy: This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. RefillBar itself makes no network requests; it only starts the command-line tools you have installed (`codex`, `agy`, `claude`), which talk to their own services under their own privacy policies: [OpenAI](https://openai.com/policies/privacy-policy/), [Google](https://policies.google.com/privacy), [Anthropic](https://www.anthropic.com/legal/privacy).

System changes: RefillBar changes nothing outside its own folders unless you ask it to. **Connect** on the Claude Code card adds one `statusLine` entry to `~/.claude/settings.json` and **Disconnect** removes it; **Start at login** adds a login item and removing the tick removes it.

## License

Released under the MIT License.

## Disclaimer

RefillBar is an independent open-source project and is not affiliated with, endorsed by, or sponsored by OpenAI, Anthropic, or Google. All product names belong to their respective owners.
