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
| _ADR-0009_ | _Renderer backend (`wgpu`/Vello vs Skia)_ | _Pending Phase 0 Spike_ | O3 |
