# RefillBar

[![Latest release](https://img.shields.io/github/v/release/Thr4ad/RefillBar)](https://github.com/Thr4ad/RefillBar/releases/latest)
[![CI](https://github.com/Thr4ad/RefillBar/actions/workflows/ci.yml/badge.svg)](https://github.com/Thr4ad/RefillBar/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/github/license/Thr4ad/RefillBar)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-informational)

**See how much Codex, Claude Code and Antigravity quota you have left, without opening a usage page.**

Hitting a 5-hour or weekly limit in the middle of a task breaks your flow, and checking each tool's usage page isn't much better. RefillBar keeps the remaining %, reset countdowns and a pace-based run-out estimate in a small see-through widget in the corner of your screen.

<p align="center"><img src="docs/demo.gif" alt="RefillBar at 30% opacity over a code editor: the quota stays in view while the code behind it stays readable" width="640"></p>

<p align="center"><b><a href="https://github.com/Thr4ad/RefillBar/releases/latest">Download the latest release</a></b> for Windows, macOS or Linux<br><sub>For subscription plan limits (for example ChatGPT Plus/Pro for Codex, Claude Pro/Max). Needs the CLI of each tool you want to track (<code>codex</code>, <code>agy</code> or <code>claude</code>), already signed in. Pay-as-you-go API usage has no such limits to show.</sub></p>

- **Stays out of the way:** set the background to 30–100% opacity and shrink it to one line per tool; the code behind it stays readable.
- **Warns you early:** a tray / menu bar meter, plus notifications when a quota drops below your threshold and when it refills.
- **Keeps your setup:** one-click Claude Code connect, or **Connect alongside** to keep your own status line exactly as it is.
- **Private by design:** RefillBar makes no network requests itself, sends no telemetry and never reads tokens or credentials.
- **Small and free:** Windows (1.7 MB installer), macOS and Linux. MIT licensed.

<table>
  <tr>
    <td align="center"><img src="docs/screenshot-detailed.png" alt="Detailed view with reset countdowns and a run-out estimate" width="300"><br><sub>Detailed view</sub></td>
    <td align="center"><img src="docs/screenshot-compact.png" alt="Compact view with every tool side by side" width="300"><br><sub>Compact view</sub></td>
  </tr>
</table>

## Install

| System | File | Notes |
|---|---|---|
| Windows 10/11 (x64) | `RefillBar_<version>_x64-setup.exe` | Per-user install, no administrator rights. |
| macOS 10.15+ (Intel and Apple silicon) | `RefillBar_<version>_universal.dmg` | Drag RefillBar to Applications. It lives in the menu bar, not the Dock. |
| Linux (64-bit, with a system tray) | `.AppImage`, `.deb` or `.rpm` | The AppImage needs no install: `chmod +x` and run. |

Builds are not code-signed yet, so the first launch shows a warning:

- **Windows:** SmartScreen says "Windows protected your PC". Choose **More info** > **Run anyway**.
- **macOS 15 and later:** open RefillBar once, then go to **System Settings** > **Privacy & Security** and click **Open Anyway**. On macOS 14 and earlier, right-click RefillBar in Applications and choose **Open**. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/RefillBar.app`.

To check that a download is exactly what this repository's public workflow built, compare it with `SHA256SUMS.txt` on the release page, or (from v0.1.1) verify GitHub's build attestation:

```sh
gh attestation verify RefillBar_0.1.1_x64-setup.exe --repo Thr4ad/RefillBar
```

<details>
<summary>Uninstall</summary>

- **Windows:** Settings > Apps > RefillBar > Uninstall. The uninstaller first gives Claude Code its status line back.
- **macOS:** click **Disconnect** on the Claude Code card if connected, then move RefillBar from Applications to the Trash.
- **Linux:** click **Disconnect** if connected, then delete the AppImage or remove the `refillbar` package.

</details>

## How it works

RefillBar asks each tool's own CLI for the limits it reports, shows them in the widget and the tray, and notifies you at your threshold. It refreshes every 5 minutes by default (off, or 1 to 60 minutes) and on demand.

| Tool | Source | Notes |
| --- | --- | --- |
| Codex | `codex app-server` (`account/rateLimits/read`) | Uses your existing Codex sign-in. If it fails, shows the last values Codex wrote to `~/.codex/sessions`, labeled *Last known*. |
| Antigravity | `agy usage --json` | Each model group (for example Gemini models; Claude and GPT models) is shown separately. |
| Claude Code | Claude Code's status line | Pro, Max and Ultra plans. Updates while Claude Code is in use, after the first response in a session. |

- The run-out estimate projects the provider-reported percentage at your current pace and is always labeled as an estimate. RefillBar never guesses quota from token counts.
- When a tool can't report, the card says so plainly: *Not installed*, *Not connected*, *No data yet* or *Unavailable*.
- English and Turkish interface; optional start at login.

## Claude Code

Claude Code shares plan limits only with its status line command, so RefillBar connects there.

- **Connect** sets RefillBar as Claude Code's status line.
- **Connect alongside** is offered when you already have a status line: RefillBar reads the limits, then runs your status line with the same input, so Claude Code shows exactly what it showed before.
- **Disconnect** puts everything back as it was. On Windows, uninstalling does this for you.

<details>
<summary>What exactly changes</summary>

- Only the `statusLine` entry in `~/.claude/settings.json` is changed; every other setting and its order is kept. No copy of the file is made, because it may contain secrets. If Claude Code writes the file at the same moment, nothing is written.
- The command is the installed RefillBar program (or the AppImage file) followed by `--claude-statusline`. It keeps only `rate_limits` from the status line input (no session id, paths or model).
- With **Connect alongside**, your original entry is saved in RefillBar's settings folder and restored on **Disconnect**. A status line set by another tool is never overwritten.

</details>

## FAQ

**Why does Windows or macOS warn me?**
The builds aren't code-signed yet. They are built only by the public [release workflow](.github/workflows/release.yml) from tagged commits, you can verify them as shown in [Install](#install), and free signing through SignPath Foundation has been requested.

**Does it read my tokens or API keys?**
No. RefillBar never opens credential files. It runs the tools' own CLIs, which handle sign-in themselves, and stores only percentages, reset times and your preferences.

**What does it store, and does it send anything?**
RefillBar has no backend, sends no telemetry and makes no network requests itself; only the CLIs it runs talk to their own services. It keeps `settings.json` in its config folder and Claude Code's latest limits in `claude-rate-limits.json` (`%LOCALAPPDATA%\RefillBar`, `~/Library/Application Support/RefillBar` or `~/.local/share/RefillBar`).

**Does it use up my quota?**
No. It only asks for the limit numbers; it never sends prompts.

**Why does Claude Code show "No data yet"?**
Claude Code reports limits after the first response in a session. Send one message and the card fills in.

**Does it work with API keys?**
Pay-as-you-go API usage has no 5-hour or weekly plan limits, so there is nothing to show.

## Contributing

Bug reports, provider requests and translations are welcome in [Issues](https://github.com/Thr4ad/RefillBar/issues). See [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. If RefillBar saves you from a surprise limit, a star helps others find it.

<details>
<summary>Build from source</summary>

Requirements: Rust (stable), Node.js 20+, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system (WebView2 on Windows, Xcode Command Line Tools on macOS, WebKitGTK 4.1 and libayatana-appindicator on Linux).

```sh
npm ci
npm run tauri dev      # run
npm run tauri build    # installers in src-tauri/target/release/bundle/
```

Tests and checks:

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture   # against your real CLIs
```

</details>

<details>
<summary><b>Code signing policy</b></summary>

Release binaries are built only by the [Release workflow](.github/workflows/release.yml) on GitHub-hosted runners, from tagged commits of this repository. Every release is approved manually before it is published or signed. Windows signing through SignPath Foundation has been requested; current releases are not yet signed.

Team roles:

- Committers and approvers: [Thr4ad](https://github.com/Thr4ad)
- Reviewers: every pull request from outside the team is reviewed by a committer before it is merged.

Privacy: This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. RefillBar itself makes no network requests; it only starts the command-line tools you have installed (`codex`, `agy`, `claude`), which talk to their own services under their own privacy policies: [OpenAI](https://openai.com/policies/privacy-policy/), [Google](https://policies.google.com/privacy), [Anthropic](https://www.anthropic.com/legal/privacy).

System changes: RefillBar changes nothing outside its own folders unless you ask it to. **Connect** on the Claude Code card changes the `statusLine` entry in `~/.claude/settings.json` and **Disconnect** restores it; **Start at login** adds a login item and removing the tick removes it.

</details>

## License

[MIT](LICENSE). RefillBar is an independent project and is not affiliated with, endorsed by, or sponsored by OpenAI, Anthropic, or Google. All product names belong to their respective owners.
