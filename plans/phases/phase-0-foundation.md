# Phase 0: Foundation & Renderer Spike

> **Status:** Planning, Docs & Group A Decisions complete; ready for Phase 0 code kickoff.

## Goal

Establish the engineering foundation, cross-platform CI, minimal compiler/engine/CLI/Python
runtime skeletons, and settle the rendering backend (`wgpu`/Vello vs Skia) on
our local Windows dev harness before Phase 1 rendering begins.

## Exit Gate

1. CI passes on **Linux, macOS, and Windows** (Rust `fmt`, `clippy`, `test`, `adon check` on examples) and Python (`ruff`, `mypy`, `pytest`).
2. **Renderer spike** draws rounded rectangles, shadows/gradients, and complex-script text (**Tamil + Latin + Arabic/emoji**) on desktop in both `wgpu`/Vello and Skia prototypes.
3. Quantitative comparison (frame time, binary size, mobile Android/iOS cross-compile feasibility, text quality) recorded in **`ADR-0009`**.

## Prerequisites

- [x] Settle Group A Open Questions in [../open-questions.md](../open-questions.md) (**O1, O2, O5, O9, O10, O12, O13** locked `2026-11-28`).
- [x] Dual `MIT OR Apache-2.0` license files applied (`LICENSE-MIT`, `LICENSE-APACHE`).

## Workstreams & Tasks

### 0.1 Planning & Hostable Docs *(Completed)*
- [x] `plans/`, `docs/`, `rfcs/`, `ideas/`, `.github/workflows/docs.yml`, `mkdocs.yml` verified via `mkdocs build --strict`.

### 0.2 Workspace, Tooling & CI Setup
- [ ] Initialize Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`) and `pyproject.toml` with `license = "MIT OR Apache-2.0"`.
- [ ] Configure `.github/workflows/ci.yml`, `release.yml`, `labels.yml`, `stale.yml`, issue/PR templates, `CODEOWNERS`, `scripts/setup.*`, `scripts/check.*`, `.pre-commit-config.yaml`.
- [ ] Verify `cargo deny` clean across all initial dependencies.

### 0.3 Initial Compiler (`crates/adon-compiler`)
- [ ] Implement `.adon` XML-like parser with line/column spans (`Document`, `Node`, `AttrValue`).
- [ ] Reject `<script>` and `<style>` tags with actionable error messages and fix hints.
- [ ] Validate known core components with Levenshtein "did you mean" suggestions; extract widget `id` attributes (`Document::ids`).
- [ ] Implement initial **`.adon.css`** parser for `:root` `$tokens`, selectors, states, and banned feature checks (`!important`, floats).
- [ ] Add table tests + `proptest` ensuring arbitrary input never panics.

### 0.4 Initial Engine & Thread (`crates/adon-engine`)
- [ ] Implement `taffy` flexbox layout integration with table-driven layout unit tests.
- [ ] Implement dedicated engine thread (`thread.rs`) consuming owned `EngineCommand` messages over `crossbeam-channel` with deterministic shutdown tests.

### 0.5 CLI & Examples (`crates/adon-cli`, `examples/`)
- [ ] Implement `adon new`, `adon check`, and `adon doctor`.
- [ ] Skip `.py` pairing requirement for `_layout*.adon` files.
- [ ] Add `examples/counter` and `examples/orders` passing `adon check` in CI.

### 0.6 Python Runtime & PyO3 Skeleton (`crates/adon-runtime`, `python/adon`)
- [ ] Implement reactive core (`Signal`, `state`, `ComputedValue`/`computed`, `effect`, `batch`, reactive `list`/`dict`) safe under multi-writer thread tests.
- [ ] Implement `@action` (`BoundAction` with `.running`, `.error`, `once`, `retry`, async `debounce`, `reraise`), `@store(persist=...)`, `Screen`, `RecordingNavigator`, `adon.testing.mount`.
- [ ] Implement dedicated asyncio thread `AppLoop` and `run_in_thread`.
- [ ] Wire `crates/adon-runtime` PyO3 skeleton (`adon._adon.version()`).
- [ ] Verify pytest suite (reactivity, actions, 8-writer races, non-blocking `AppLoop`, `mount`).

### 0.7 Renderer Spike (`O3`: `wgpu`/Vello vs Skia → `ADR-0009`)
- [ ] Build small standalone spike comparing `wgpu` (+ Vello / custom 2D batcher + `parley`/`cosmic-text`/`rustybuzz`) vs `skia-safe` on the Windows dev harness.
- [ ] Render identical scene: 100 rounded cards, shadows, gradients, Latin + **Tamil** + emoji text.
- [ ] Measure debug/release build time, binary size impact, frame time, and **Android + iOS CI cross-compilation feasibility**; decide in **`ADR-0009`**.

## Requirements Covered

- `FR-001`, `FR-002`, `FR-003`, `FR-004`, `FR-008`, `FR-014`, `FR-015`, `FR-016`, `FR-017`, `FR-023`
- `NFR-007`, `NFR-010`, `NFR-013`, `NFR-014`

## Key Technical Risks

- **R-07:** Renderer selection has multi-year consequences; spike must evaluate mobile Android/iOS cross-compilation and complex-script text shaping honestly rather than desktop aesthetics alone.

## Verification Criteria

- Every Rust crate builds with `#![deny(warnings)]` and zero `unsafe` in `adon-compiler`, `adon-engine` core, and `adon-cli`.
- `scripts/check.sh` / `scripts/check.ps1` passes completely end-to-end.
