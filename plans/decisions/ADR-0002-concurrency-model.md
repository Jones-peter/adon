# ADR-0002: Separate Python Loop Thread and Rust Engine Thread

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L4, L9)
- **Related:** `rfcs/0002-concurrency-model.md`

## Context

UI frame drops occur whenever user application logic, network parsing, JSON
deserialization, or GC pauses execute on the UI/render thread. Simultaneously,
Python's ecosystem expects `async`/`await` ergonomics and thread-safe state updates.

## Decision

1. **Rust Engine Thread(s)** exclusively own the retained scene graph, incremental `taffy` layout, text shaping, scrolling physics, spring animations, and GPU rendering. Python never draws and never runs in the frame loop.
2. **Single Python `AppLoop` Thread** runs a dedicated `asyncio` event loop executing `Screen` lifecycle handlers and `@action` coroutines. Blocking calls are dispatched via `run_in_thread`.
3. **Message-Only Boundary:** Python sends coalesced UI patches to Rust and receives ordered events from Rust over owned message channels (`adon._adon`), never sharing `Arc<Mutex<_>>` or executing Python callbacks synchronously on the engine thread.

## Alternatives Considered

1. **Running Python on the UI frame thread:** Simple initially, but guarantees jank on any synchronous Python work.
2. **Multi-process engine + app split:** High IPC latency and unsupported/restricted on iOS and mobile targets.

## Consequences

- Smooth 60/120 Hz scrolling and animations remain decoupled from Python workload.
- Requires designing a compact, versioned patch/event schema and per-frame patch coalescing.
- Supports Python `3.13t`/`3.14t` free-threaded worker pools cleanly once ecosystem wheels mature.
