- RFC: 0002
- Title: Concurrency model: Python loop thread and engine threads
- Author: Jones Peter
- Status: accepted
- Created: 2026-11-28
- Supersedes: none

# Summary

Python runs on one dedicated thread with an asyncio event loop (`AppLoop`). The
Rust engine owns scene management, layout, text shaping, scrolling, animation,
and rendering on its own threads. The two sides communicate strictly via owned
messages (patches and events). Blocking work in Python goes to worker threads,
and CPU-heavy work goes to Rust.

# Motivation

Frame drops and jank in cross-platform frameworks commonly come from user code
executing on the UI thread. Removing Python from the frame loop by construction
guarantees smooth 60/120 Hz scrolling and animations even while Python executes
network calls or heavy handlers.

# Guide-level explanation

Developers write `async def` `@action` methods and use
`await run_in_thread(fn)` for blocking work. Reactive state may be read and
mutated safely from any thread without blocking the UI frame loop.

# Reference-level explanation

- **Single Python loop thread:** UI event handlers and `@action` coroutines run on `AppLoop`.
- **Engine thread(s):** Own the retained scene tree, incremental `taffy` layout, animation clock, and GPU surface.
- **Message channels:** Bounded/coalesced UI patches flow Python → Rust per frame; ordered input/lifecycle events flow Rust → Python. No `Arc<Mutex<_>>` shared across the FFI boundary.
- **Thread-safe reactivity:** Reactive signals notify observers safely across threads; `batch()` groups multiple mutations.
- **Free-threaded Python:** Design explicitly supports Python 3.13t/3.14t worker-thread parallelism without relying on the GIL.

# Drawbacks

Cross-boundary message passing introduces serialization overhead, mitigated by
small binary patches, per-frame patch coalescing, and zero-copy or compact framing.

# Alternatives

- Run Python directly on the UI thread (rejected: any slow handler drops frames).
- Multi-process isolation (rejected: unsupported or prohibitively heavy on mobile targets).

# Prior art

Flutter isolates/raster thread split, React Native New Architecture (JSI/Fabric),
Android main-thread vs worker rules.

# Unresolved questions

- Exact binary patch encoding format (custom compact binary vs MessagePack).
- Backpressure policy on patch storm overflow.
- Role of Python sub-interpreters (`concurrent.interpreters`) for plugin isolation.

# Implementation plan

- Phase 0: `AppLoop` + `run_in_thread` + thread-safe reactive core; Rust engine thread skeleton with message channel.
- Phase 1: Live patch & event protocol over `adon._adon` verified by the counter-with-busy-Python benchmark.
