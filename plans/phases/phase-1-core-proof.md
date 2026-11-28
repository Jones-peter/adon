# Phase 1: Core Proof (GPU Engine + Live Python Bridge)

> **Status:** **Phase 1 Exit Gate PASSED locally (`2026-11-28`)** — compiled `.adon` + `.adon.css` screens run live on `wgpu` + `Vello` + `Parley` backed by embedded `PyO3` `python/adon` with zero dropped frames under heavy Python CPU load.

## Goal

Prove the core adon architecture end-to-end using a fast local Windows dev
harness (`winit`): the Rust engine draws a compiled `.adon` + `.adon.css` screen
using the GPU backend chosen in `ADR-0009`, while Python handlers update
reactive state without ever stalling the engine frame loop.

## Exit Gate

1. [x] Local Windows harness (`adon run examples/counter` / `adon-desktop --app`) renders a compiled Counter app from `.adon` + `.adon.css` + `.py` using GPU acceleration and shaped text (verified with `target/phase1_counter.png` after live tap → `"Count: 1"`).
2. [x] **Counter-busy-Python benchmark passes:** while a Python worker runs heavy off-loop CPU work via `run_in_thread`, 120 animated GPU frames render at **`0.939 ms` avg / `1.553 ms` max** with **0 dropped frames (`> 16.67 ms`)**.
3. [x] Measured warm tap patch latency (**`0.219 ms` avg / `0.369 ms` max**, well under `< 2 ms` target) and frame time (**`0.939 ms` avg**, well under `< 8 ms` target) recorded below.

## Prerequisites

- [x] Phase 0 exit gate passed (`ADR-0009` renderer decision locked).

## Workstreams & Tasks

### 1.1 Retained Scene Graph & Incremental Layout (`adon-engine`)
- [x] Define retained `SceneTree` (`version`, `layout_version`, paint vs layout dirty split, opacity/enabled, `widget_id` lookup).
- [x] Implement `LayoutCache` skipping `taffy` relayout completely on paint-only mutations and animation ticks (`114` hits / `7` misses across 120 animated frames).
- [x] Implement pure-Rust `SpringConfig`, `SpringState`, and `Animator` frame-clock loop (`crates/adon-engine/src/anim.rs`).

### 1.2 GPU Renderer & Complex-Script Text (`adon-engine`, `platforms/desktop`)
- [x] Implement production `wgpu` + `Vello` backend (`ADR-0009`) inside the `winit` desktop harness (`--app`, `--headless-app-png`, `--bench-busy-python`).
- [x] Integrate `Parley` text shaping + quantized layout cache with multi-script Latin, **Tamil**, **Arabic RTL**, and emoji rendering (`target/phase0_spike.png`, `gpu.rs` offscreen test). *(Devanagari + multi-theme visual goldens expand in Phase 2.)*

### 1.3 Patch & Event Protocol (`adon-engine` ↔ `adon-runtime` ↔ `python/adon`)
- [x] Design versioned `Patch` (`SetText`, `SetVisible`, `SetEnabled`, `SetOpacity`, `Navigate`) and `UiEvent` schemas.
- [x] Implement per-frame patch coalescing in both `ScreenHost` and `PatchBatch` (`1,000` mutations in one handler coalesce to `2` final widget patches in `1.028 ms`).
- [x] Connect `python/adon` reactive observers (`ScreenHost`, safe zero-`eval` `resolve_expr`) to Rust via `PyO3` (`LiveAppSession`, GIL released during idle wait) and dispatch `UiEvent`s to `AppLoop`.
- [x] Add round-trip bridge tests (`live_examples_counter_round_trip_via_embedded_python` + `test_host_binding.py`).

### 1.4 Compiler Blueprint Output (`adon-compiler`)
- [x] Emit serializable `CompiledScreen` / `CompiledNode` IR (`crates/adon-compiler/src/ir.rs`) with resolved `$tokens`, base/`:hover`/`:pressed` rules, text `{expr}` template parts, `widget_ids`, and event maps consumed by `adon-runtime::build_scene_tree`.

### 1.5 Empirical Phase 1 Exit Gate Results (`2026-11-28`, Windows Vulkan `NVIDIA RTX A3000 Laptop GPU`)
- [x] **`examples/counter-busy-python` Benchmark (`adon-desktop --bench-busy-python`):**
  - Warm tap patch latency: **`0.219 ms` avg** (`0.369 ms` max; `cargo test` release-free debug ping `168.5 µs` warm).
  - `patch-storm` (`1,000` state mutations inside `with batch():`): coalesced to **`2` patches** in **`1.028 ms`**.
  - 120 animated GPU frames during off-loop Python CPU work: **`0.939 ms` avg**, **`1.117 ms` p95**, **`1.553 ms` max**, **0 dropped frames (`> 16.67 ms`)**, **`114` `LayoutCache` hits / `7` misses**.

## Requirements Covered

- `FR-006`, `FR-008`, `FR-009`, `FR-010`, `FR-012`, `FR-018`
- `NFR-001`, `NFR-002`, `NFR-003`, `NFR-012`

## Key Technical Risks

- **R-06:** Subtle complex-script text layout/fallback bugs and glyph atlas pressure; mitigate with golden tests from day one.
- **Serialization overhead:** Keep patch structs small and binary-framed to satisfy `< 2 ms` patch latency target.

## Verification Criteria

- Headless/GPU golden tests pass in CI.
- `counter-busy-python` demonstrates continuous 60/120 Hz frame pacing during heavy Python async/worker activity.
