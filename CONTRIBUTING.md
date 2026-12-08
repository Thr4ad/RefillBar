# Contributing to QuotaDeck

## Development Setup

### Prerequisites

- Windows 10/11 (x64) with WebView2 (preinstalled on Windows 11)
- Rust (stable)
- Node.js 20+

Install dependencies and start the app in development mode:

```powershell
npm ci
npm run tauri dev
```

To build a release installer (`src-tauri/target/release/bundle/nsis`):

```powershell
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

```powershell
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
```

If you changed provider integration logic and have the relevant CLIs installed and signed in locally, also verify against the live tools:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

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
