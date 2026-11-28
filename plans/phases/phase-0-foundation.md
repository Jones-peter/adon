# Phase 0: Foundation & Renderer Spike

> **Status:** **Phase 0 COMPLETE (Exit Gate passed locally `2026-11-28`)** — production `wgpu` + `Vello` + `Parley` engine (`adon-engine`) and desktop GPU showcase (`adon-desktop`) built, tested, benchmarked, and visually verified.

## Goal

Establish the engineering foundation, cross-platform CI, minimal compiler/engine/CLI/Python
runtime skeletons, and validate the locked rendering stack (`wgpu` + `Vello` + `Parley` per `ADR-0009`)
on our local Windows dev harness before Phase 1 scene/bridge work begins.

## Exit Gate

1. [x] Local workspace checks pass cleanly (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`: **23 Rust tests passing**, `adon check` on examples, `pytest`: **12 Python tests passing**, `mkdocs build --strict`: 0 warnings). *(GitHub Actions Linux/macOS/Windows matrix & `cargo deny` verify on push.)*
2. [x] **GPU + Complex-Script Engine (`0.7`)** renders 100 shadowed/bordered rounded cards, linear gradient header, clipped `ScrollView`, and **Latin + Tamil + Arabic RTL + emoji** text cleanly at `1280x800` via pure-Rust `wgpu` + `Vello` + `Parley` (`3.913 ms` warm total frame time on `NVIDIA RTX A3000 Laptop GPU` / Vulkan).
3. [x] Quantitative measurements (frame time, binary size `10.56 MiB`, multi-script PNG inspection) recorded in **`ADR-0009`**.

## Prerequisites

- [x] Settle Group A Open Questions in [../open-questions.md](../open-questions.md) (**O1, O2, O5, O9, O10, O12, O13** locked `2026-11-28`).
- [x] Dual `MIT OR Apache-2.0` license files applied (`LICENSE-MIT`, `LICENSE-APACHE`).

## Workstreams & Tasks

### 0.1 Planning & Hostable Docs *(Completed)*
- [x] `plans/`, `docs/`, `rfcs/`, `ideas/`, `.github/workflows/docs.yml`, `mkdocs.yml` verified via `mkdocs build --strict`.

### 0.2 Workspace, Tooling & CI Setup
- [x] Initialize Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`) and `pyproject.toml` with `license = "MIT OR Apache-2.0"`.
- [x] Configure `.github/workflows/ci.yml`, `scripts/check.*`, `.vscode/*`, `.env.example`. *(Remaining community templates/labels/setup scripts added before public repo push.)*
- [ ] Verify `cargo deny` clean in CI.

### 0.3 Initial Compiler (`crates/adon-compiler`)
- [x] Implement `.adon` XML-like parser with line/column spans (`Document`, `Node`, `AttrValue`).
- [x] Reject `<script>` and `<style>` tags with actionable error messages and fix hints.
- [x] Validate known core components with Levenshtein "did you mean" suggestions; extract widget `id` attributes (`Document::ids`).
- [x] Implement initial **`.adon.css`** parser for `:root` `$tokens`, selectors, states, and banned feature checks (`!important`, floats).
- [x] Add comprehensive unit tests (9 passing tests covering valid, invalid, Tamil UTF-8, and malformed inputs). *(Add `proptest` fuzzing in next pass.)*

### 0.4 Initial Engine & Thread (`crates/adon-engine`)
- [x] Implement `taffy` flexbox layout integration with table-driven layout unit tests.
- [x] Implement dedicated engine thread (`thread.rs`) consuming owned `EngineCommand` messages over `crossbeam-channel` with deterministic shutdown tests, plus `RenderBackend` trait (`ADR-0009`).

### 0.5 CLI & Examples (`crates/adon-cli`, `examples/`)
- [x] Implement `adon new`, `adon check`, and `adon doctor` (with `--json` support).
- [x] Skip `.py` pairing requirement for `_layout*.adon` files.
- [x] Add `examples/counter` and `examples/orders` passing `adon check` (plus 3 CLI integration tests).

### 0.6 Python Runtime & Bridge Skeleton (`crates/adon-runtime`, `python/adon`)
- [x] Implement reactive core (`Signal`, `state`, `ComputedValue`/`computed`, `effect` with stale-dep cleanup, `batch`, `StateRegistry`, reactive `list`/`dict`) safe under 8-writer concurrent thread tests.
- [x] Implement `@action` (`BoundAction` with `.running`, `.error`, `once`, `retry`, async `debounce`, `reraise`), `@store(persist=...)`, `Screen`, `RecordingNavigator`, `adon.testing.mount`.
- [x] Implement dedicated asyncio thread `AppLoop` and `run_in_thread`.
- [x] Implement Rust message-channel bridge skeleton (`crates/adon-runtime` coalescing `PatchBatch` & `RuntimeBridge`; PyO3 bindings added in Phase 1).
- [x] Verify `pytest` suite (12 passing tests covering reactivity, actions, 8-writer races, `StateRegistry`, non-blocking `AppLoop`, and `mount`).

### 0.7 Production GPU & Complex-Script Text Engine (`ADR-0009`) *(Completed)*
- [x] Implement production pure-Rust `TextEngine` (`parley 0.13` + layout caching), text-measured `taffy 0.7` flex layout, and `WgpuVelloBackend` (`wgpu 30` + `vello 0.12`) behind `RenderBackend` (`crates/adon-engine`, `#![forbid(unsafe_code)]`).
- [x] Build `platforms/desktop` (`adon-desktop`, `winit 0.30`, `#![forbid(unsafe_code)]`) interactive GPU host + `--headless-png` showcase benchmark (405 nodes: gradient header, 100 rounded shadowed/bordered cards, Latin + Tamil + Arabic + emoji text).
- [x] Measure release binary size (`11,074,560` bytes / `10.56 MiB`), warm frame time (`0.948 ms` encode + `2.965 ms` GPU = `3.913 ms` total on Vulkan), visually inspect PNG output, and record results in **`ADR-0009`** (`skia-safe` C++ prototype omitted per locked `ADR-0009`).

## Requirements Covered

- `FR-001`, `FR-002`, `FR-003`, `FR-004`, `FR-008`, `FR-014`, `FR-015`, `FR-016`, `FR-017`, `FR-023`
- `NFR-007`, `NFR-010`, `NFR-013`, `NFR-014`

## Key Technical Risks

- **R-07:** Renderer selection has multi-year consequences; spike must evaluate mobile Android/iOS cross-compilation and complex-script text shaping honestly rather than desktop aesthetics alone.

## Verification Criteria

- Every Rust crate builds with `#![deny(warnings)]` and zero `unsafe` in `adon-compiler`, `adon-engine` core, and `adon-cli`.
- `scripts/check.sh` / `scripts/check.ps1` passes completely end-to-end.
