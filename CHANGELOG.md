# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Added
- **Track A Milestone 2 — Android Platform Core (`platforms/android`, `adon-cli` Packager, & CI):**
  - `platforms/android/rust` (`adon-android`): implemented platform-neutral `AndroidEngineHost` (tap vs inertial scroll fling disambiguation, `SafeAreaInsets` + IME resize, surface destroy/recreate preservation, live Python counter touch + `1080x2400@3x` offscreen Vulkan frame test) and `jni_bridge.rs` (`ANativeWindow` + `wgpu` + `Vello` + `TextureBlitter` + `queue.present`).
  - `platforms/android` Kotlin/Gradle Shell: added `AdonActivity.kt`, `AdonSurfaceView.kt` (`Choreographer`, `WindowInsetsCompat`), `AdonNative.kt`, and environment-variable release signing Gradle config.
  - `adon-cli` (`build.rs`, `doctor.rs`) & `python/adon`: added `adon build android` (`--stage-only`, mobile security audit banning DB drivers/`tkinter`, stripped `.pyc` `adon_app.zip` bundler + `.pyc` `SourcelessFileLoader`, customized `AndroidManifest.xml`), JDK 17+ / NDK / target checks in `adon doctor`, `scripts/setup-android.ps1`, and `.github/workflows/android.yml`.
- **Phase 1 Core Proof (Compiled Blueprint IR + Live Embedded `PyO3` Bridge + `adon run` + `counter-busy-python`):**
  - `adon-compiler`: added `ir.rs` (`CompiledScreen`, `CompiledNode`, `compile_screen`, `compile_project_screen`) resolving `:root` `$tokens`, selectors, `:hover`/`:pressed` overrides, `{expr}` templates, `widget_ids`, and event handlers.
  - `adon-engine`: split layout vs paint dirty tracking (`layout_version` + `LayoutCache`), added `enabled`/`opacity` support and centered `Button` text rendering, and added pure-Rust `Animator` / `SpringState` physics (`anim.rs`).
  - `python/adon/runtime` & `adon-runtime`: added safe zero-`eval` expression evaluator (`binding.py`), coalescing `ScreenHost`, `build_scene_tree`, and `PyO3` `LiveAppSession` (releasing the GIL while idle; `0.219 ms` avg tap latency).
  - `adon-cli`, `platforms/desktop` & `examples/counter-busy-python`: added `adon run`, `--app`, `--headless-app-png`, and `--bench-busy-python` (120 frames at `0.939 ms` avg with **0 dropped frames** during heavy Python worker execution).
- **Phase 0.7 Production GPU & Complex-Script Text Engine (`adon-engine` + `platforms/desktop`):**
  - `adon-engine` (`#![forbid(unsafe_code)]`): upgraded `SceneTree` (`Color`, `LinearGradient`, `Shadow`, `PaintStyle`, `FlexWrap`, `AlignItems`, `JustifyContent`, hover/pressed interaction states, scroll offsets, reverse-paint hit testing), added `TextEngine` (`parley 0.13` complex-script shaping + quantized layout cache), upgraded `taffy 0.7` layout with intrinsic text measurement, and implemented `WgpuVelloBackend` (`wgpu 30` + `vello 0.12` behind `gpu` feature + PNG offscreen readback).
  - `platforms/desktop` (`adon-desktop`, `#![forbid(unsafe_code)]`): added `winit 0.30` interactive GPU window (resize/HiDPI, hover/click hit testing, scroll wheel) and `--headless-png` showcase benchmark (405 nodes, 100 rounded cards, Latin + Tamil + Arabic + emoji: `3.913 ms` warm frame time on Vulkan; `10.56 MiB` release binary).
- **Phase 0 Rust Workspace & Core Crates:**
  - `adon-compiler`: `.adon` markup and `.adon.css` parser/validator with `<script>`/`<style>`/`!important`/`float` rejection, Levenshtein component suggestions, duplicate ID checks, and `Document::ids()`.
  - `adon-engine`: retained `SceneTree` (`RenderMode::Native | Custom | Adaptive`), `RenderBackend` trait, `taffy` flexbox layout, and dedicated `"adon-engine"` thread over `crossbeam-channel`.
  - `adon-runtime`: versioned `Patch` / `UiEvent` protocol and coalescing `PatchBatch` / `RuntimeBridge`.
  - `adon-cli`: `adon new`, `adon check` (including `--json` and `_layout*.adon` support), and Flutter-style `adon doctor`.
- **Phase 0 Python Runtime (`python/adon`):** thread-safe `Signal`, `state`, `computed`, `effect` (with stale-dependency cleanup), `batch`, `StateRegistry`, `@action` (`.running`, `.error`, `once`, `retry`, async `debounce`, `reraise`), `@store`, `Screen`, `AppLoop`, `run_in_thread`, and `adon.testing.mount`.
- **Examples & CI:** Added `examples/counter`, `examples/orders`, `scripts/check.ps1`/`.sh`, and `.github/workflows/ci.yml`.
- **Dual License:** Applied `MIT OR Apache-2.0` via `LICENSE-MIT` and `LICENSE-APACHE` (`ADR-0004`).
- **Locked Architecture Decisions (`ADR-0004`–`ADR-0008`):**
  - Standardized `.adon.css` extension for adon's styling dialect (`ADR-0004`).
  - Adopted mobile-first rollout (**Android → iOS + `adon Go` via `macos-latest` CI → Packages/Security/Tooling → Windows/Desktop → Web**) enabling zero-MacBook QR testing on Android and iPhone via **`adon Go`** (`ADR-0005`).
  - Locked top-3 headline strengths, strict opt-in telemetry (`ADON_TELEMETRY=1`), and core `adon mcp` / optional `adon-gen` AI tooling split (`ADR-0006`).
  - Adopted formal **Hybrid Component Contract** (`native` | `custom` | `adaptive` + MAUI-style swappable native handlers + KMP-style platform escape hatches) (`ADR-0007`).
  - Adopted **Flutter-style Official Site SDK Distribution** (`adon.dev/install`, `stable`/`beta`/`nightly` channels, `adon channel`/`upgrade`/`doctor`, lazy artifact caching, zero Rust required for app devs) (`ADR-0008`).
- **Competitive Analysis:** Added `docs/research/competitor-analysis.md` covering Flutter, React Native (New Architecture), .NET MAUI, and Kotlin/Compose Multiplatform alongside concrete resolution requirements.
- `plans/`: Comprehensive project planning folder including master plan, open questions worksheet (`O1`–`O13`), traceable requirements (`FR-*` / `NFR-*`), target repo structure, test strategy, risk register, reusable checklists, ADRs (`ADR-0001`–`ADR-0006`), living `STATUS.md`, and detailed Phase 0–7 execution plans.
- `docs/` & `mkdocs.yml`: Hostable MkDocs Material documentation site covering guides, architecture & concurrency, `adon Go` Mac-less mobile workflow, rendering/text/security, package system & provider contracts, planned CLI/toml/components/Python references, Redoc Registry OpenAPI 3.1 draft, `llms.txt`, and hosting instructions.
- `.github/workflows/docs.yml`: GitHub Pages strict build and deploy workflow.
- `rfcs/`: RFC process, template, and initial RFCs (`0001-four-file-model`, `0002-concurrency-model`, `0003-package-manifest-and-providers`).
- `ideas/`: Lightweight proposal folder with template and initial ideas (`visual-designer`, `server-driven-ui`, `prompt-to-screen`, `time-travel-debugging`).
- Project community foundations: `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `.gitignore`, `.editorconfig`, and `.gitattributes`.
