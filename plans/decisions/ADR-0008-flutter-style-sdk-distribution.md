# ADR-0008: Flutter-Style Official SDK Distribution & Release Channels

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L15)
- **Related:** `plans/distribution-and-release-plan.md`, `docs/install/index.md`

## Context

Python developers adopting adon want an installation experience as smooth as
Flutter's official website setup: copy one install command from our docs site,
run `adon doctor` to verify environment readiness, switch channels when needed,
and build mobile/desktop/web apps **without ever needing to install Rust,
`cargo`, or a C++ compiler** on their machine.

## Decision

1. **Official Prebuilt SDK Distribution (`adon.dev/install`):**
   - Publish prebuilt, signed SDK bundles (`.zip` for Windows, `.tar.xz` for macOS/Linux) plus one-line installers (`install.ps1` and `install.sh`) directly from our site and GitHub Releases CDN.
   - Package managers (`winget`, `brew`, `pipx`) serve strictly as secondary convenience mirrors wrapping the same signed releases.
2. **Zero Rust Toolchain Required for App Developers:**
   - Contributors building the framework compile Rust from source.
   - App developers receive prebuilt `adon` CLI/compiler/LSP binaries and **lazily downloaded, SHA-256 verified engine artifacts** per target (`~/.adon/cache/artifacts/`), keeping initial SDK download fast while never requiring `rustc` or `cargo` locally.
3. **Three Release Channels & Lifecycle Commands:**
   - Channels: **`stable`** (default), **`beta`**, and **`nightly`**, tracked by signed `releases.json` metadata.
   - Built-in CLI lifecycle commands: `adon channel`, `adon upgrade` (atomic with SHA-256 verification and automatic rollback), and `adon doctor` (Flutter-style `[✓]` / `[!]` environment verification).

## Alternatives Considered

- **`cargo install adon-cli` or `pip install` requiring local Rust compilation (`maturin`):** Rejected for app developers—fails on machines without MSVC Build Tools / Rust and violates the "< 5 minute first screen" North Star.
- **Monolithic 1 GB+ installer bundling every platform engine upfront:** Rejected in favor of lazy per-target artifact caching (matching Flutter's proven pattern).

## Consequences

- Requires a cross-platform CI release matrix (`windows-latest`, `ubuntu-latest`, `macos-latest`) signing CLI binaries, target engine artifacts, and `releases.json` on every release (`Phase 5–7`).
- Every new target or artifact added to `adon-engine` must support prebuilt distribution and `SHA-256` manifest verification.
