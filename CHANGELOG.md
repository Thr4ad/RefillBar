# Changelog

All notable changes to RefillBar are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Community files: code of conduct, roadmap, maintainers, support, code owners, issue and pull request templates.

### Changed

- Contributing guide covers Windows, macOS and Linux.

## [0.1.0] - 2026-12-08

First public release for Windows, macOS and Linux.

### Added

- Codex quota from the official `codex app-server` (`account/rateLimits/read`), with the last values Codex wrote to `~/.codex/sessions` as a *Last known* fallback.
- Antigravity quota from `agy usage --json`, one group per model family.
- Claude Code quota through its status line, with **Connect alongside** to keep an existing status line and restore it on disconnect or uninstall.
- See-through widget: frameless, draggable, resizable, always on top, 30–100% background opacity, solid on hover; detailed, compact and single-line layouts.
- Tray and menu bar meter for the tightest 5-hour and weekly windows.
- Notifications when a quota drops below a threshold and when it refills.
- Pace-based run-out estimate, shown only with enough history and always labeled as an estimate.
- English and Turkish interface, start at login, remembered window position and size.

[Unreleased]: https://github.com/Thr4ad/RefillBar/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Thr4ad/RefillBar/releases/tag/v0.1.0
