# Open decisions

adon separates **locked architectural foundations** (see [Locked decisions](decisions/index.md))
from **open engineering and product questions** settled via prototypes, RFCs, or
pre-launch reviews. The complete decision worksheet lives in `plans/open-questions.md`.

## Settled in Group A (`2026-11-28`)

- **O1 — Name (`adon`):** Locked; PyPI and crates.io verified clear (`@adon-ui` for npm if needed); formal trademark check before Phase 7 launch.
- **O2 — License:** Dual **`MIT OR Apache-2.0`** (`ADR-0004`).
- **O5 — Style extension:** **`.adon.css`** (`ADR-0004`).
- **O9 — Top-3 headline strengths:** Python 4-file model + `adon Go` state-preserving hot reload & errors + secure signed packages (`ADR-0005`).
- **O10 — Telemetry:** Strict opt-in only (`ADON_TELEMETRY=1`, disabled by default — `ADR-0006`).
- **O12 — Platform rollout:** Mobile-first (**Android → iOS + `adon Go` via macOS CI → Windows/Desktop → Web**, all four first-class by v1.0 — `ADR-0005`).
- **O13 — AI tooling packaging:** Core CLI ships `llms.txt`, JSON schemas, and `adon mcp`; `adon gen` ships as optional package `adon-gen` (`ADR-0006`).
- **Hybrid component contract (`ADR-0007`):** Formal `native` | `custom` | `adaptive` modes, swappable native handlers, unified focus/IME/z-order/accessibility, and platform escape hatches.
- **Flutter-style SDK distribution (`ADR-0008`):** Prebuilt SDK bundles from our site (`adon.dev/install`), `stable`/`beta`/`nightly` channels, `adon upgrade`, `adon doctor`, and lazy artifact caching (zero Rust required for app devs).

## Remaining open questions (Phases 0–6 spikes & RFCs)

| ID | Topic | Settled By |
| --- | --- | --- |
| **O3** | GPU renderer: `wgpu` (+ Vello/batcher) vs Skia (`skia-safe`) | Phase 0 desktop spike → `ADR-0009` |
| **O6** | Mobile Python embedding & free-threading (`3.13t`/`3.14t`) | Phases 0–4 prototypes & measurements |
| **O7** | State-preserving `.py` hot reload mechanics across `adon run` → `adon Go` | Phase 2 design review |
| **O8** | Package registry hosting: sparse git index vs hosted service | Phase 5 `RFC-0003` |
| **O4** | Web Python strategy: Pyodide vs server-driven UI vs both | Phase 6 ADR |
| **O11** | Sustainability & cloud build hosting (`adon build ios --cloud`) | Pre-launch governance review |
