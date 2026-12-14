# Getting help

- **Something is broken:** open a [bug report](https://github.com/Thr4ad/RefillBar/issues/new?template=bug_report.yml).
- **An idea:** open a [feature request](https://github.com/Thr4ad/RefillBar/issues/new?template=feature_request.yml).
- **Support for another tool:** open a [provider request](https://github.com/Thr4ad/RefillBar/issues/new?template=provider_request.yml).
- **A security problem:** do not open an issue; follow [SECURITY.md](SECURITY.md).

RefillBar is maintained by one person in their spare time. Replies usually come within a few days.

## Before you report

1. Make sure you run the [latest release](https://github.com/Thr4ad/RefillBar/releases/latest).
2. Check that the tool works on its own in a terminal:
   - Codex: `codex --version`, and that you are signed in (`codex login status`).
   - Antigravity: `agy usage --json`.
   - Claude Code: send one message in a session; limits appear after the first response.
3. Click **Refresh** in the tray menu and wait a few seconds.

## What the card states mean

| State | Meaning |
|---|---|
| Not installed | The CLI was not found on your `PATH`. |
| Not connected | Claude Code's status line is not connected to RefillBar. |
| No data yet | The tool is there but has not reported limits yet. |
| Last known | Live data failed; these are the last values the tool wrote. The time shows how old they are. |
| Unavailable | The tool answered with an error. The card shows a short reason. |

Include the state, your operating system and the tool's version in a bug report. Never paste tokens, API keys or the contents of credential files.
