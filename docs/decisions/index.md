# Locked architecture decisions (ADRs)

Key foundational decisions are recorded as Architecture Decision Records (ADRs)
so contributors know *what* is fixed, *why* it was chosen, and *what trade-offs*
were accepted.

## Locked foundation decisions

| ADR | Decision | Key Consequence |
| --- | --- | --- |
| **ADR-0001** | **Four-file app separation** (`.adon` layout, `.py` logic, `.adon.css` style, `adon.toml` setup) | Enables static `.pyi` stub generation, strict validation, and lossless two-way visual designer support; rejects `<script>` / `<style>` in markup. |
| **ADR-0002** | **Separate Python `AppLoop` thread and Rust engine thread via owned messages** | Guarantees Python never blocks frame rendering; requires compact, coalesced patch/event channels and `run_in_thread` for blocking work. |
| **ADR-0003** | **Rust systems core + package-based extensibility** | Compiler, engine, CLI, LSP, and WASM sandbox share one memory-safe Cargo toolchain; extensions install uniformly via `adon add` with declared permissions. |
| **ADR-0004** | **Dual `MIT OR Apache-2.0` license & `.adon.css` style extension** | Standard Rust dual-licensing with patent protection; `.adon.css` avoids false warnings in standard web CSS tooling. |
| **ADR-0005** | **Mobile-first rollout (`Android → iOS + adon Go via macOS CI → Windows/Desktop → Web`)** | Enables Windows/Linux devs to live-test iOS & Android via QR code in `adon Go` without owning a MacBook; standalone `.ipa` builds use static `.pyc` via `--cloud`. |
| **ADR-0006** | **Strict opt-in telemetry & core `adon mcp` / optional `adon-gen` AI tooling** | Telemetry disabled by default (`ADON_TELEMETRY=1`); core CLI stays lightweight with zero LLM keys while supporting AI agents natively. |
| **ADR-0007** | **Formal hybrid component contract (`native` \| `custom` \| `adaptive`)** | Enables MAUI-style swappable native handlers, unified focus/IME/z-order/accessibility, and KMP-style platform escape hatches + gradual embedding. |
| **ADR-0008** | **Flutter-style official site SDK distribution & release channels** | App devs install prebuilt SDKs from `adon.dev/install` (`stable`/`beta`/`nightly`, `adon upgrade`, `adon doctor`) with zero Rust toolchain required. |
| **ADR-0009** | **Pure-Rust `wgpu` + `Vello` behind `RenderBackend` trait + `Parley`/`rustybuzz` text** | Single pure-Rust GPU backend across desktop/mobile/WASM with fragment fallback and day-one complex-script shaping (validated via Phase 0 spike). |
| **ADR-0010** | **Official CPython Tier-3 mobile builds (PEP 738/730) & free-threaded (`3.13t`/`3.14t`) readiness** | Strips unused stdlib into `.pyc` `stdlib.zip` and keeps reactive core ready for parallel no-GIL worker pools. |
| **ADR-0011** | **Immortal `StateRegistry` cells + in-place hot-swap** | Preserves `Screen` and `@store` reactive state across `adon run` → `adon Go` live reloads with safe reset fallback on schema breaks. |
| **ADR-0012** | **Cargo-style sparse HTTP registry + OIDC/Sigstore publishing** | Sub-100ms installs, mirrorable static index, `SHA-256` pinned tarballs, and keyless OIDC provenance. |
| **ADR-0013** | **Dual-mode hybrid Web (`Server-Driven` + `WASM/Pyodide Web Worker`)** | Consumer web loads `< 500 KB` over WebSocket `Patch`/`UiEvent`, while offline PWAs and `play.adon.dev` run Python locally in a Web Worker. |
| **ADR-0014** | **100% open-source core + Sponsors & optional `adon Cloud`** | Keeps the entire framework free (`MIT OR Apache-2.0`) while making hosted macOS iOS runners and team registries self-sustaining. |

Big user-facing changes to syntax, public Python APIs, protocols, or package
contracts go through the public [RFC process](../contributing/rfcs.md).
