# Open decisions

adon separates **locked architectural foundations** (see [Locked decisions](decisions/index.md))
from **open engineering and product questions** settled via prototypes, RFCs, or
pre-launch reviews. The complete decision worksheet lives in `plans/open-questions.md`.

## Settled across Groups A, B & C (`2026-11-28`)

All initial architectural questions (`O1`–`O13`) now have locked architectural
decisions recorded in [Locked decisions](decisions/index.md):

- **O1 — Name (`adon`):** Locked; PyPI and crates.io verified clear (`@adon-ui` for npm if needed); formal trademark check before Phase 7 launch.
- **O2 — License:** Dual **`MIT OR Apache-2.0`** (`ADR-0004`).
- **O5 — Style extension:** **`.adon.css`** (`ADR-0004`).
- **O9 — Top-3 headline strengths:** Python 4-file model + `adon Go` state-preserving hot reload & errors + secure signed packages (`ADR-0005`).
- **O10 — Telemetry:** Strict opt-in only (`ADON_TELEMETRY=1`, disabled by default — `ADR-0006`).
- **O12 — Platform rollout:** Mobile-first (**Android → iOS + `adon Go` via macOS CI → Windows/Desktop → Web**, all four first-class by v1.0 — `ADR-0005`).
- **O13 — AI tooling packaging:** Core CLI ships `llms.txt`, JSON schemas, and `adon mcp`; `adon gen` ships as optional package `adon-gen` (`ADR-0006`).
- **Hybrid component contract (`ADR-0007`):** Formal `native` | `custom` | `adaptive` modes, swappable native handlers, unified focus/IME/z-order/accessibility, and platform escape hatches.
- **Flutter-style SDK distribution (`ADR-0008`):** Prebuilt SDK bundles from our site (`adon.dev/install`), `stable`/`beta`/`nightly` channels, `adon upgrade`, `adon doctor`, and lazy artifact caching (zero Rust required for app devs).
- **O3 — GPU renderer (`ADR-0009`):** Pure-Rust **`wgpu` + `Vello`** behind a `RenderBackend` trait (with fragment-shader fallback) + **`Parley`/`rustybuzz`** complex-script text, empirically benchmarked in the Phase 0 desktop spike.
- **O6 — Mobile Python & free-threading (`ADR-0010`):** Official CPython Tier-3 mobile builds (`PEP 738`/`730`) + stripped `.pyc` `stdlib.zip` + `3.13t`/`3.14t` no-GIL ready runtime.
- **O7 — State-preserving hot reload (`ADR-0011`):** Runtime-owned immortal `StateRegistry` cells + in-place method hot-swap across `adon run` → `adon Go`.
- **O8 — Package registry (`ADR-0012`):** Cargo-style sparse HTTP static index + content-addressed CDN/R2 tarballs + OIDC/Sigstore publishing.
- **O4 — Web strategy (`ADR-0013`):** Dual-mode hybrid over `Patch`/`UiEvent` (**Server-Driven Thin Client** `< 500 KB` + **WASM/Pyodide Web Worker**).
- **O11 — Sustainability (`ADR-0014`):** 100% open-source core + Sponsors & optional Expo EAS-style `adon Cloud`.
