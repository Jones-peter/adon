# Concurrency and speed

Frame drops in mobile and cross-platform apps almost always happen when
application code executes on the UI thread. adon eliminates that failure mode
by construction.

## Thread architecture

| Thread | Owner | Responsibilities |
| --- | --- | --- |
| **Engine / Render Thread** | Rust | Retained scene graph, incremental `taffy` layout, text shaping, scroll physics, spring animations, GPU command submission |
| **Python `AppLoop` Thread** | Python | Single dedicated `asyncio` event loop executing `Screen` lifecycle methods, `@action` coroutines, and reactive dispatch |
| **Python Worker Pool** | Python | Executes blocking synchronous calls via `await run_in_thread(fn)` |
| **Rust I/O Pool** | Rust | Off-thread image decoding, font loading, asset reads, and engine-level I/O |
| **Platform Thread** | Native OS | OS window events, touch/IME input, mobile lifecycle hooks |

## Request & interaction sequence

```mermaid
sequenceDiagram
  participant User as Platform Input
  participant Engine as Rust Engine Thread
  participant Loop as Python AppLoop
  participant Worker as Worker Thread

  User->>Engine: Tap button (immediate visual press state at 120 Hz)
  Engine->>Loop: UiEvent::Tap("sign_in")
  Loop->>Loop: @action sets sign_in.running = True
  Loop->>Engine: Coalesced UI Patch (spinner visible)
  Loop->>Worker: await run_in_thread(blocking_work)
  Note over Engine: Scroll & spring animations continue at full frame rate
  Worker-->>Loop: Result returned
  Loop->>Loop: Update state / stop spinner
  Loop->>Engine: Coalesced UI Patch (final state)
  Engine->>User: Render damaged region
```

## Design rules across threads

1. **Owned message channels:** Python sends versioned UI patches and receives
   ordered UI events via channels (`crossbeam-channel` on the Rust side). No
   locks are held while invoking user callbacks.
2. **Per-frame patch coalescing:** If a single `@action` mutates 1,000 reactive
   fields inside a loop or `batch()`, the runtime coalesces updates into a
   compact frame delta rather than spamming the engine.
3. **Free-threaded Python readiness (`3.13t` / `3.14t`):** Reactive `Signal` and
   `ComputedValue` primitives are written with fine-grained thread safety so
   CPU-heavy worker pools run in true parallel on free-threaded CPython builds,
   while still keeping heavy pixel/math hot loops in Rust.
4. **Deterministic shutdown:** Every background thread (`AppLoop` and `adon-engine`)
   has an explicit owner that signals stop and joins with bounded cleanup.

## Performance targets & runtime telemetry (to be measured, not claims)

| Metric | Target / Measurement | Verification method |
| --- | --- | --- |
| Engine frame work | `< 8 ms` (120 Hz capable) on mid-range mobile | Frame trace spans (`patch`, `layout`, `paint`, `present`) |
| Busy-Python isolation | `0` dropped frames during `counter-busy-python` | Automated frame pacing benchmark |
| Python↔Rust patch/event latency | `< 2 ms` for small UI updates & ordered events | Microbenchmark across `adon._adon` |
| Python startup, RAM & binary size | Measure and track per target (`android`, `ios`, `desktop`, `web`) | Release-mode `adon perf` + size report |
| Async scheduling & worker pool | Track task latency & parallel worker throughput | `AppLoop` + `run_in_thread` stress benchmark |
| Mobile battery impact | Measure idle & active scroll power draw | Device profiling on real phones |
| Cold start to first frame | `~1 s` on mid-range Android | Release-build startup trace |
| `adon check` speed | `< 200 ms` on 200 `.adon`/`.adon.css` files | CLI benchmark in CI |

Tracked benchmarks are designed to run in **release mode** and gate CI once
Phase 1–4 measurements land, failing on `> 10%` regressions unless explicitly
accepted via ADR.
