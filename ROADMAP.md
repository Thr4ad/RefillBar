# Roadmap

This is a plan, not a promise. Dates move when real bugs or user feedback come first. Milestones on GitHub track the details.

## v0.2.0: keep working when tools change

- **Updates:** check GitHub Releases for a new version and install it after you agree. Can be turned off.
- **Codex:** detect the installed CLI version, tell "not signed in", "CLI too old or too new" and "timed out" apart, and test against recorded responses from real Codex versions.
- **Notifications:** a separate threshold for the 5-hour and the weekly window.
- **Provider interface:** one small Rust trait for every provider, so adding a provider touches one file.
- **Releases:** checksums, GitHub build attestation and a software bill of materials (SBOM) for every file; beta tags before stable ones.

## v0.3.0: history

- Local usage history (stored only on your machine, with a retention setting).
- Better run-out estimates based on that history.
- Usage charts and JSON/CSV export.

## Later

- Light theme, high contrast and screen reader labels.
- Multi-monitor fixes (for example a window left on a disconnected screen).
- Package managers: WinGet, Scoop, AUR, a Homebrew tap.
- Windows code signing through SignPath Foundation.

## New providers

A provider is added only when its quota can be read through an official or documented local interface, without reading tokens, cookies or credential files. As of December 2026:

| Tool | Status |
|---|---|
| Cursor | No such interface found for individual plans. Not planned. |
| Gemini CLI | No non-interactive quota command found. Not planned until one exists. |
| GitHub Copilot | A documented billing API exists but needs a personal access token. Open for discussion, not planned. |

If you know an official way for one of these, open a provider request.
