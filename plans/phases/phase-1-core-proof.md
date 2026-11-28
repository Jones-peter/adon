# Phase 1: Core Proof (GPU Engine + Live Python Bridge)

## Goal

Prove the core adon architecture end-to-end using a fast local Windows dev
harness (`winit`): the Rust engine draws a compiled `.adon` + `.adon.css` screen
using the GPU backend chosen in `ADR-0009`, while Python handlers update
reactive state without ever stalling the engine frame loop.

## Exit Gate

1. Local Windows harness renders a compiled Counter app from `.adon` + `.adon.css` + `.py` using GPU acceleration and shaped text.
2. **Counter-busy-Python benchmark passes:** while a Python handler/worker runs continuous work, scrolling/animations on the Rust engine stay smooth with **0 dropped frames**.
3. Measured patch latency (`< 2 ms` target) and frame time (`< 8 ms` target) recorded.

## Prerequisites

- Phase 0 exit gate passed (`ADR-0009` renderer decision locked).

## Workstreams & Tasks

### 1.1 Retained Scene Graph & Incremental Layout (`adon-engine`)
- [ ] Define retained `SceneTree` (arena/index-based nodes to avoid pointer chasing and per-frame allocations).
- [ ] Implement dirty-subtree marking so small patches only re-layout affected nodes via `taffy`.
- [ ] Implement damage-region tracking and frame-clock spring animation loop in Rust.

### 1.2 GPU Renderer & Complex-Script Text (`adon-engine`, `platforms/desktop`)
- [ ] Implement production renderer backend selected in `ADR-0009` inside the local `winit` dev harness.
- [ ] Integrate text shaping (`rustybuzz` / `cosmic-text` / `parley`), glyph atlas caching, and fallback fonts.
- [ ] Add visual golden tests for rounded borders, shadows, clipping, Latin, **Tamil**, **Devanagari**, **Arabic (RTL)**, and emoji.

### 1.3 Patch & Event Protocol (`adon-engine` ↔ `adon-runtime` ↔ `python/adon`)
- [ ] Design versioned `Patch` and `UiEvent` schemas (node create/update/remove, style updates, tap/input/scroll events).
- [ ] Implement per-frame patch coalescing so rapid state mutations (`patch-storm`) coalesce before layout/paint.
- [ ] Connect `python/adon` reactive observers (`effect`/`Screen` binding engine) to send patches via `adon._adon` and dispatch incoming `UiEvent`s to `AppLoop.call_soon`.
- [ ] Add bridge leak, shutdown, and ordering integration tests plus pure-Python fake bridge tests.

### 1.4 Compiler Binary Output (`adon-compiler`)
- [ ] Emit initial binary layout tree + `.adon.css` style table artifact consumed by `adon-engine`.

### 1.5 Benchmarks & Runtime Telemetry (`benchmarks/`)
- [ ] Implement `counter-busy-python`, `patch-storm` (1,000 mutations in one handler), and `layout-deep` benchmarks using `criterion` and frame tracing.
- [ ] Measure release-mode runtime baselines (`NFR-015`): Python startup time, memory consumption, Python→Rust call overhead, Rust→Python event overhead, async scheduling latency, and worker pool throughput.

## Requirements Covered

- `FR-006`, `FR-008`, `FR-009`, `FR-010`, `FR-012`, `FR-018`
- `NFR-001`, `NFR-002`, `NFR-003`, `NFR-012`

## Key Technical Risks

- **R-06:** Subtle complex-script text layout/fallback bugs and glyph atlas pressure; mitigate with golden tests from day one.
- **Serialization overhead:** Keep patch structs small and binary-framed to satisfy `< 2 ms` patch latency target.

## Verification Criteria

- Headless/GPU golden tests pass in CI.
- `counter-busy-python` demonstrates continuous 60/120 Hz frame pacing during heavy Python async/worker activity.
