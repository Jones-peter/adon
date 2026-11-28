# adon Progress Status

> **Last updated:** 2026-11-28
> **Owner:** Jones Peter
> **Current Phase:** **Track A Milestone 2 Complete (`platforms/android` + `adon build android`)** — Ready for Phase 2 / Live Device Testing

## Summary

All **Group A, B, and C architectural decisions (`O1`–`O13`)** are locked in
`ADR-0001` through `ADR-0014`. **Phase 0, Phase 1 Core Proof, and Track A Milestone 2 (Android Platform Core)** are complete:
- `adon-compiler` compiles `.adon` + `.adon.css` into `CompiledScreen` IR.
- `adon-runtime` (`PyO3`) bridges live `python/adon` reactive screens to `adon-engine` (`wgpu` + `Vello` + `Parley` + `LayoutCache` + `Animator`) at **`0.219 ms`** warm tap latency and **0 dropped frames** (`counter-busy-python`).
- `platforms/android` (`adon-android` JNI/Vulkan host + Kotlin/Gradle `SurfaceView` shell), `adon build android` (`.pyc` bytecode bundling, mobile safety audit, manifest/Gradle staging), upgraded `adon doctor`, `scripts/setup-android.ps1`, and `.github/workflows/android.yml` are built and verified.

## Completed

- [x] Root project & community foundations (`README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `.gitignore`, `.editorconfig`, `.gitattributes`)
- [x] **All Open Questions Locked (`O1`–`O13`, `2026-11-28`):** Recorded in `ADR-0001` through `ADR-0014`
- [x] `plans/` master plan, SDK distribution plan (`plans/distribution-and-release-plan.md`), requirements, repo structure, test strategy, risk register, checklists, and Phase 0–7 plans
- [x] Initial RFCs (`0001`–`0003`) and `ideas/` proposals
- [x] Hostable MkDocs Material documentation site (`mkdocs.yml`, `docs/`, Redoc OpenAPI draft, `llms.txt`, `.github/workflows/docs.yml`)
- [x] **Rust Workspace & CI Config:** `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`, `pyproject.toml`, `scripts/check.*`, `.github/workflows/ci.yml`
- [x] **`crates/adon-compiler`:** `.adon` & `.adon.css` parser/validator + `CompiledScreen` IR / `$token` / selector resolver (`ir.rs`) — 11 unit tests passing
- [x] **`crates/adon-engine` (`#![forbid(unsafe_code)]`):** Retained `SceneTree` (`version` vs `layout_version`, opacity/enabled, hit-testing), `TextEngine` (`parley 0.13`), `LayoutCache` (`taffy 0.7`), `Animator` springs, `WgpuVelloBackend` (`wgpu 30` + `vello 0.12`), and `"adon-engine"` thread — 12 unit tests passing
- [x] **`crates/adon-runtime`:** `build_scene_tree` blueprint converter, expanded `Patch` / `PatchBatch` coalescing, and live `PyO3` `LiveAppSession` (releasing GIL while idle) — 4 tests passing (incl. `168.5 µs` warm `examples/counter` round-trip)
- [x] **`platforms/desktop` & `crates/adon-cli`:** `adon new`, `adon check`, `adon run`, `adon build android`, upgraded `adon doctor`, `examples/counter`, `examples/counter-busy-python`, `examples/orders`, `adon-desktop` (`--app`, `--headless-app-png`, `--bench-busy-python`) — 6 CLI integration tests passing
- [x] **`platforms/android` (`adon-android` + Kotlin/Gradle Shell):** `AndroidEngineHost` (`1080x2400@3x` density, tap vs inertial scroll fling disambiguation, `SafeAreaInsets` + IME resize, surface destroy/recreate preservation, live Python counter touch + offscreen Vulkan GPU render), `jni_bridge.rs` (`ANativeWindow` + `TextureBlitter` + `queue.present`), `AdonActivity.kt` / `AdonSurfaceView.kt` (`Choreographer`, `WindowInsetsCompat`), `scripts/setup-android.ps1`, and `.github/workflows/android.yml` — 4 tests passing
- [x] **`python/adon/` Runtime & Tests:** `Signal`, `state`, `computed`, `effect` (stale-dep cleanup), `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`, safe zero-`eval` `resolve_expr` + coalescing `ScreenHost` (with `.py` / `.pyc` loader), `adon.testing.mount` — 16 `pytest` tests passing

## In Progress / Next Up

1. **Android Local/CI APK & PEP 738 CPython Bundle + Phase 2 (~20 Mobile-First Components, Routing, & `adon Go` QR Server):**
   - Run `scripts\setup-android.ps1` + install JDK 17+ / Android NDK locally (or trigger `.github/workflows/android.yml`) to produce the first installable `.apk` on phone/emulator.
   - Build Phase 2: full `.adon` / `.adon.css` directives (`<if>`, `<for>`, `@dark`), file-based routing, ~20 accessible hybrid components (`TextField` + IME, virtualized `List`, `Dialog`, `Sheet`, `Tabs`), and `adon run` QR hot-reload server for **`adon Go`**.

## Verification Log

- `cargo fmt --all --check`: passed
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: passed (0 warnings)
- `cargo test --workspace --all-features --offline`: 37 passed, 0 failed (`adon-compiler`: 11, `adon-engine`: 12, `adon-runtime`: 4, `adon-android`: 4, `adon-cli` integration: 6)
- `.\target\release\adon.exe doctor` & `.\target\release\adon.exe build android examples\counter --stage-only --out target\android_stage_counter`: passed (staged `dev.adon.examples.counter`, compiled screens & stripped `.pyc` bundle)
- `.\target\release\adon-desktop.exe --headless-png target\phase0_spike.png`: `3.913 ms` total (`1280x800`, 405 nodes, 458 glyph runs, `NVIDIA RTX A3000 Laptop GPU` / Vulkan); `10.56 MiB` release `.exe`
- `.\target\release\adon-desktop.exe --headless-app-png examples\counter target\phase1_counter.png --tap inc_btn`: `0.226 ms` tap patch latency, `"Count: 1"` rendered & visually verified
- `.\target\release\adon-desktop.exe --bench-busy-python examples\counter-busy-python`: `0.219 ms` avg tap latency, `1,000` mutations coalesced to `2` patches in `1.028 ms`, `0.939 ms` avg / `1.553 ms` max GPU frame across 120 frames, **0 dropped frames**, `114` `LayoutCache` hits / `7` misses
- `python -m pytest -q`: 16 passed, 0 failed
- `mkdocs build --strict -q`: passed (0 warnings)
