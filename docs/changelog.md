# Changelog

All notable changes are recorded here using
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) conventions and
[Semantic Versioning](https://semver.org).

## Unreleased

### Added
- **Android Platform Core (`platforms/android`, `adon build android`, & CI):**
  - Added pure-Rust `AndroidEngineHost` (`adon-android`, handling `1080x2400@3x` density, tap vs scroll fling momentum, safe-area/IME insets, and surface destroy/recreate preservation) and Android `ANativeWindow` + `wgpu`/`Vello` JNI bridge alongside `AdonActivity.kt` / `AdonSurfaceView.kt`.
  - Added `adon build android` (mobile DB/desktop import safety audit, compiled `app_bundle.json`, stripped `.pyc` bytecode `adon_app.zip`, customized `AndroidManifest.xml`, and `--stage-only` support), JDK 17+ / NDK checks in `adon doctor`, `scripts/setup-android.ps1`, and `.github/workflows/android.yml`.
- **Phase 1 Core Proof (Live Compiler → GPU → Embedded Python Bridge & `adon run`):**
  - Compiled `.adon` + `.adon.css` blueprint IR (`ir.rs`) with `$token` resolution, `{expr}` bindings, and event maps rendered through `adon-engine` (`LayoutCache`, `Animator` springs, opacity/enabled controls).
  - Added safe zero-`eval` `ScreenHost` + `PyO3` `LiveAppSession` (`0.219 ms` warm tap latency, `1,000`-mutation batch coalescing in `1.028 ms`, and **0 dropped GPU frames** at `0.939 ms` avg during heavy Python worker activity in `examples/counter-busy-python`).
  - Added `adon run` CLI command launching apps interactively in `adon-desktop`.
- **Phase 0.7 GPU & Complex-Script Engine (`adon-engine` + `adon-desktop`):**
  - Added pure-Rust `TextEngine` (`parley 0.13` shaping & layout cache), `taffy` text-measured flex layout, rich scene paint primitives (solid/linear-gradient fills, drop shadows, borders, scroll offsets, reverse-paint `hit_test`), and `WgpuVelloBackend` (`wgpu 30` + `vello 0.12`).
  - Added `platforms/desktop` (`adon-desktop`) interactive GPU window (`winit 0.30`) and `--headless-png` showcase benchmark (`3.913 ms` warm total frame time for 100 cards + multi-script text on Vulkan).
- **Phase 0 Rust & Python Foundation:**
  - `adon-compiler`: `.adon` & `.adon.css` parser/validator with `<script>`/`<style>`/`!important`/`float` rejection and "did you mean" diagnostics.
  - `adon-engine` & `adon-runtime`: `taffy` layout, retained `SceneTree` (`RenderMode`), `RenderBackend` trait, dedicated engine thread, and coalescing `PatchBatch` bridge.
  - `adon-cli`: `adon new`, `adon check`, `adon doctor`, and example apps `counter` and `orders`.
  - `python/adon`: thread-safe `state`, `computed`, `effect`, `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`, and `adon.testing.mount`.
- **Dual License (`ADR-0004`):** Applied `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`).
- **Architecture & Distribution Decisions (`ADR-0004`–`ADR-0008`):**
  - Standardized **`.adon.css`** as adon's style file extension (`ADR-0004`).
  - Locked mobile-first rollout (**Android → iOS + `adon Go` via macOS CI → Packages/Security/Tooling → Windows/Desktop → Web**) enabling zero-MacBook QR previewing on Android and iPhone via **`adon Go`** (`ADR-0005`).
  - Locked top-3 headline strengths, strict opt-in telemetry (`ADON_TELEMETRY=1`), and core `adon mcp` / optional `adon-gen` packaging (`ADR-0006`).
  - Adopted formal **Hybrid Component Contract** (`native` | `custom` | `adaptive` + swappable native handlers + platform escape hatches) (`ADR-0007`).
  - Adopted **Flutter-style Official Site SDK Distribution** (`adon.dev/install`, `stable`/`beta`/`nightly` channels, `adon upgrade`, `adon doctor`, lazy artifact cache, zero Rust needed for app devs) (`ADR-0008`).
- **Competitive Research:** Added `docs/research/competitor-analysis.md` comparing Flutter, React Native (New Architecture), .NET MAUI, and Kotlin/Compose Multiplatform with concrete resolution plans.
- **Planning hub (`plans/`):** Master blueprint, open questions decision worksheet (`O1`–`O13`), traceable requirements (`FR-*` / `NFR-*`), target repo & crate structure, test strategy, risk register, reusable checklists, ADRs (`ADR-0001`–`ADR-0006`), and Phase 0–7 execution plans.
- **Hostable documentation site (`docs/` & `mkdocs.yml`):** Complete MkDocs Material site covering guides, architecture & concurrency, `adon Go` Mac-less mobile workflow, rendering & complex-script text, security model, package authoring & provider contracts, planned CLI/toml/components/Python references, Redoc Registry OpenAPI 3.1 draft, `llms.txt`, and hosting instructions.
- **GitHub Pages Docs CI:** Strict `mkdocs build --strict` check and deploy workflow.
- **RFCs & Ideas:** Public RFC process (`0001`–`0003`) and initial `ideas/` proposals.
- **Community & Governance Foundations:** `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, and `MAINTAINERS.md`.
