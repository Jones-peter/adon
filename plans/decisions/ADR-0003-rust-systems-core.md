# ADR-0003: Rust Systems Core & Package-Based Extensibility

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L6, L7)
- **Related:** `rfcs/0003-package-manifest-and-providers.md`

## Context

adon needs a fast, memory-safe compiler, engine, CLI, LSP, and WASM sandbox
that cross-compiles reliably to Linux, macOS, Windows, Android, iOS, and WebAssembly,
plus a clean way to scale UI kits, icons, auth, and backend adapters without bloating
framework core.

## Decision

1. **Rust as primary systems language:** `adon-compiler`, `adon-engine`, `adon-runtime`, `adon-cli`, `adon-lsp`, and `adon-wasm` are written in Rust. C/C++ is used only where required by native SDK libraries or platform glue (e.g., Skia if selected in O3, CPython embed headers, Android/iOS platform shims).
2. **Unsafe discipline:** Core crates forbid `unsafe`; FFI/platform glue modules require `// SAFETY:` comments and review.
3. **Package-based extensibility:** Icons, UI kits, themes, auth providers, data adapters, and device plugins install uniformly via `adon add <pkg>` with declared permissions and stable provider protocols.

## Alternatives Considered

1. **C++ core engine:** Higher memory-safety bug surface and fragmented package/build tooling across desktop + WASM.
2. **Shipping auth/DB/UI kits inside core monolith:** Bloats binary size and forces lockstep framework upgrades for backend SDK updates.

## Consequences

- Single Cargo toolchain manages compiler, engine, CLI, LSP, and WASM host (`wasmtime`).
- Requires strict attention to crate cross-compilation (Android NDK, iOS targets, `wasm32`) when choosing dependencies.
- Requires stabilizing provider interfaces early in Phase 4 (`RFC-0003`).
