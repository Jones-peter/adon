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

## Pending decisions

- **ADR-0009 (Phase 0 Spike):** GPU rendering backend (`wgpu`/Vello vs Skia) — see Open Question **O3** in [Open decisions](../open-decisions.md).

Big user-facing changes to syntax, public Python APIs, protocols, or package
contracts go through the public [RFC process](../contributing/rfcs.md).
