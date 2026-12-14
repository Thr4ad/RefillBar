# Contributing to RefillBar

## Development Setup

### Prerequisites

- Rust (stable) and Node.js 20+
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system:
  - **Windows 10/11:** WebView2 (preinstalled on Windows 11) and the MSVC build tools.
  - **macOS:** Xcode Command Line Tools.
  - **Linux:** `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev patchelf` (Debian/Ubuntu names).

Install dependencies and start the app in development mode:

```sh
npm ci
npm run tauri dev
```

To build the installers for your system (`src-tauri/target/release/bundle/`):

```sh
npm run tauri build
```

### Project Layout

- `src-tauri/src/providers/{codex,antigravity,claude}.rs`: One module per provider; each returns a `ProviderReport`.
- `src-tauri/src/alerts.rs`: Pure notification evaluation rules.
- `src-tauri/src/settings.rs`: Settings loading and persistence.
- `src-tauri/src/lib.rs`: System tray, background refresh loop, and Tauri commands.
- `src/`: React + TypeScript + Tailwind CSS frontend.
- `src/i18n.ts`: English and Turkish translation dictionaries.

## Checks to Run Before Opening a PR

All of the following checks must pass before submitting a pull request:

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
```

If you changed provider integration logic and have the relevant CLIs installed and signed in locally, also verify against the live tools:

```sh
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

## Issues and labels

Every issue gets a type label and, where it applies, a provider and platform label:

| Group | Labels |
|---|---|
| Type | `bug`, `enhancement`, `security`, `documentation`, `regression` |
| Provider | `provider: codex`, `provider: claude`, `provider: antigravity`, `provider request` |
| Platform | `platform: windows`, `platform: macos`, `platform: linux` |
| Priority | `priority: critical`, `priority: high` (others have no priority label) |
| Help | `good first issue`, `help wanted` |

Milestones on GitHub group issues by the release they are planned for; see also [ROADMAP.md](ROADMAP.md).

## Pull Requests

- Work on a branch named after the change: `fix/codex-timeout`, `feat/per-window-thresholds`, `docs/support`.
- Link the issue the pull request solves. For a larger change, open or comment on an issue first so we can agree on the approach.
- Fill in the pull request template: problem, changes, test results, security and privacy impact, backward compatibility, screenshots for visible changes.
- CI must be green on Windows, macOS and Linux. Failing tests are fixed, never skipped.
- If an AI tool wrote or reviewed part of the change, say so in the pull request. An AI review does not replace a human review.
- The primary maintainer reviews and merges every pull request (see [MAINTAINERS.md](MAINTAINERS.md)).

## Releases

- Versions follow [Semantic Versioning](https://semver.org/). Every release gets a [CHANGELOG.md](CHANGELOG.md) entry; add yours under **Unreleased**.
- A tag like `v0.2.0-beta.1` builds a pre-release, `v0.2.0` a stable release. The Release workflow builds every file on GitHub-hosted runners and leaves a draft that the maintainer checks and publishes by hand.
- If a release breaks something, it is marked as a pre-release again and the problem is listed under known issues in its notes until a fixed version is out.

## Rules for Providers

When modifying a provider or adding a new one under `src-tauri/src/providers/`:

- Return a `ProviderReport` with an accurate `Status` (`Not installed`, `Not connected`, `No data yet`, or `Unavailable` when data cannot be retrieved). Do not estimate or guess remaining quota from token counts.
- Use only an official or documented local CLI/RPC interface.
- Never read OAuth tokens, cookies, or credential files, never store credentials, and never bypass authentication.
- Add unit tests using recorded fixture outputs covering normal responses, fallback paths, and error states.

## Translations

- All user-facing strings are stored in `src/i18n.ts` for both English and Turkish.
- Every key added or changed in one language must exist in both languages. A Vitest test verifies translation key parity.

## Commit Style

- Write small, focused commits that address one logical change at a time.
- Do not commit generated binaries, installers, or build artifacts.
