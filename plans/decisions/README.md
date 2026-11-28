# Architecture Decision Records (ADRs)

Short, immutable records of important technical decisions and their trade-offs.
When a decision changes, create a new ADR that supersedes the old one rather than
rewriting history.

## How ADRs relate to RFCs
- **RFCs (`rfcs/`):** Public design proposals for user-facing syntax, public APIs, protocols, and package standards.
- **ADRs (`plans/decisions/`):** Engineering records of foundational architecture and technology choices (e.g., licensing, platform rollout, renderer selection, thread model). Public summaries are published in `docs/decisions/index.md`.

## Index

| ID | Title | Status | Master Plan Link |
| --- | --- | --- | --- |
| [ADR-0001](ADR-0001-four-file-model.md) | Four-file app separation (`.py`, `.adon`, `.adon.css`, `adon.toml`) | Accepted (`[LOCKED]`) | L2, L3, L5 |
| [ADR-0002](ADR-0002-concurrency-model.md) | Separate Python loop thread and Rust engine thread via messages | Accepted (`[LOCKED]`) | L4, L9 |
| [ADR-0003](ADR-0003-rust-systems-core.md) | Rust core engine/compiler + package-based extensibility | Accepted (`[LOCKED]`) | L6, L7 |
| [ADR-0004](ADR-0004-license-and-style-dialect.md) | Dual `MIT OR Apache-2.0` license & `.adon.css` style extension | Accepted (`[LOCKED]`) | L2, L10 (O2, O5) |
| [ADR-0005](ADR-0005-mobile-first-rollout-and-adon-go.md) | Mobile-first rollout (Android → iOS → Desktop → Web) & `adon Go` Mac-less workflow | Accepted (`[LOCKED]`) | L11, L12 (O9, O12) |
| [ADR-0006](ADR-0006-telemetry-and-ai-tooling.md) | Strict opt-in telemetry & core `adon mcp` / optional `adon-gen` split | Accepted (`[LOCKED]`) | L13 (O10, O13) |
| [ADR-0007](ADR-0007-hybrid-component-contract.md) | Formal hybrid component contract (`native` \| `custom` \| `adaptive`) & escape hatches | Accepted (`[LOCKED]`) | L14 |
| [ADR-0008](ADR-0008-flutter-style-sdk-distribution.md) | Flutter-style site SDK distribution, release channels & lazy artifact cache | Accepted (`[LOCKED]`) | L15 |
| [ADR-0009](ADR-0009-wgpu-vello-render-backend.md) | Pure-Rust `wgpu` + `Vello` behind `RenderBackend` trait + `Parley`/`rustybuzz` text | Accepted (`[LOCKED]`) | L16 (O3) |
| [ADR-0010](ADR-0010-mobile-python-and-free-threading.md) | Official CPython Tier-3 mobile builds (PEP 738/730), stripped `.pyc` & `3.13t`/`3.14t` readiness | Accepted (`[LOCKED]`) | L17 (O6) |
| [ADR-0011](ADR-0011-state-registry-hot-reload.md) | Immortal `StateRegistry` cells + in-place method hot-swap across `adon run` → `adon Go` | Accepted (`[LOCKED]`) | L18 (O7) |
| [ADR-0012](ADR-0012-sparse-registry-and-oidc-publishing.md) | Cargo-style sparse HTTP index, immutable CDN tarballs & OIDC/Sigstore publishing | Accepted (`[LOCKED]`) | L19 (O8) |
| [ADR-0013](ADR-0013-dual-mode-hybrid-web.md) | Dual-mode hybrid Web (`Server-Driven Thin Client` + `WASM/Pyodide Web Worker`) | Accepted (`[LOCKED]`) | L20 (O4) |
| [ADR-0014](ADR-0014-open-source-core-and-adon-cloud.md) | 100% open-source core + Sponsors & optional `adon Cloud` sustainability | Accepted (`[LOCKED]`) | L21 (O11) |
