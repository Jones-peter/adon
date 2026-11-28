# ADR-0013: Dual-Mode Hybrid Web Over Shared `Patch`/`UiEvent` Protocol

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L20; settles Open Question O4)
- **Related:** `plans/decisions/ADR-0002-concurrency-model.md`, `docs/research/competitor-analysis.md`

## Context

Web has fundamentally different constraints from mobile/desktop: consumer websites
require tiny initial downloads (`< 500 KB`) and instant SEO/first-paint, whereas
offline PWAs and our browser playground (`play.adon.dev`) need zero-backend
client-side Python execution.

## Decision

Leverage adon's existing message-only `Patch` / `UiEvent` boundary (`ADR-0002`)
to support **two Web execution modes** from the exact same `.adon`, `.adon.css`,
and `.py` application code:

1. **Server-Driven Thin Client (Default for Consumer Web):**
   - Browser downloads only the compact `wasm32` Rust engine (`< 500 KB`
     target); Python application logic executes on the server over WebSocket,
     streaming coalesced `Patch` deltas and receiving `UiEvent`s.
2. **WASM + Trimmed Pyodide Web Worker (Offline PWAs & `play.adon.dev`):**
   - Python executes locally inside a browser Web Worker running trimmed
     Pyodide/CPython-WASM, driving the `wasm32` Rust engine canvas/WebGPU
     surface with zero backend dependency.

## Alternatives Considered

- **Pyodide only:** Forces multi-megabyte runtime download on every web user.
- **Server-driven only:** Prevents offline web apps and serverless `play.adon.dev`.

## Consequences

- `adon build web --mode server|wasm` shares one `wasm32` engine and one user
  app codebase cleanly.
