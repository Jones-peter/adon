# adon Progress Status

> **Last updated:** 2026-11-28
> **Owner:** Jones Peter
> **Current Phase:** **Phase 1 Complete** — Ready for Track A Milestone 2 (Android Shell + Embedded CPython ARM64 Proof)

## Summary

All **Group A, B, and C architectural decisions (`O1`–`O13`)** are locked in
`ADR-0001` through `ADR-0014`. **Phase 0 Foundation and Phase 1 Core Proof are
complete**: `adon-compiler` compiles `.adon` + `.adon.css` into a typed UI
blueprint IR, `adon-runtime` (`PyO3`) bridges live `python/adon` reactive
screens to the pure-Rust `adon-engine` GPU renderer (`wgpu` + `Vello` + `Parley`
+ `LayoutCache` + `Animator`), and `adon run` launches real apps in `adon-desktop`
with **`0.219 ms`** warm tap latency and **0 dropped GPU frames** during heavy
Python work (`examples/counter-busy-python`).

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
- [x] **`platforms/desktop` & `crates/adon-cli`:** `adon new`, `adon check`, `adon run`, `adon doctor`, `examples/counter`, `examples/counter-busy-python`, `examples/orders`, `adon-desktop` (`--app`, `--headless-app-png`, `--bench-busy-python`) — 4 CLI integration tests passing
- [x] **`python/adon/` Runtime & Tests:** `Signal`, `state`, `computed`, `effect`, `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`, safe zero-`eval` `resolve_expr` + coalescing `ScreenHost`, `adon.testing.mount` — 16 `pytest` tests passing

## In Progress / Next Up

1. **Track A Milestone 2 — Early Android Shell Proof (`platforms/android` + Embedded CPython ARM64):**
   - Check & install NDK/JDK/Android Rust targets in `adon doctor`.
   - Build Kotlin + JNI `SurfaceView` shell feeding `ANativeWindow` directly to `WgpuVelloBackend` + embedded CPython 3.13+ Android (PEP 738) so `examples/counter` runs natively on a real Android phone/emulator before expanding the full Phase 2 component library.

## Verification Log

- `cargo fmt --all --check`: passed
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: passed (0 warnings)
- `cargo test --workspace --all-features --offline`: 31 passed, 0 failed (`adon-compiler`: 11, `adon-engine`: 12, `adon-runtime`: 4, `adon-cli` integration: 4)
- `.\target\release\adon-desktop.exe --headless-png target\phase0_spike.png`: `3.913 ms` total (`1280x800`, 405 nodes, 458 glyph runs, `NVIDIA RTX A3000 Laptop GPU` / Vulkan); `10.56 MiB` release `.exe`
- `.\target\release\adon-desktop.exe --headless-app-png examples\counter target\phase1_counter.png --tap inc_btn`: `0.226 ms` tap patch latency, `"Count: 1"` rendered & visually verified
- `.\target\release\adon-desktop.exe --bench-busy-python examples\counter-busy-python`: `0.219 ms` avg tap latency, `1,000` mutations coalesced to `2` patches in `1.028 ms`, `0.939 ms` avg / `1.553 ms` max GPU frame across 120 frames, **0 dropped frames**, `114` `LayoutCache` hits / `7` misses
- `python -m pytest -q`: 16 passed, 0 failed
- `mkdocs build --strict -q`: passed (0 warnings)
