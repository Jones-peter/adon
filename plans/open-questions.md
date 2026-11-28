# Open Questions & Decision Worksheet

Every design, product, or governance question is tracked here. Group A
questions were settled in the **First Discussion Session (2026-11-28)** and
recorded in [`decisions/`](decisions/README.md). Remaining open questions belong
to Groups B and C.

---

## Group A — Decided & Locked (`2026-11-28`)

### O1 — Name clearance for `adon` `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** Keep **`adon`** (`L1`). Live registry checks confirmed **zero existing `adon` package on PyPI or crates.io**; `adon` is an existing user handle on npm (use `@adon-ui/*` or `adon-ui` if npm packages are ever needed). Formal trademark search remains on the Phase 7 pre-launch checklist (`plans/checklists/public-launch.md`).

### O2 — Open-source license `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Dual `MIT OR Apache-2.0`** (`L10`, `ADR-0004`). Applied via `LICENSE-MIT` and `LICENSE-APACHE`.

### O5 — Style file extension: `.css` vs `.adon.css` `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **`.adon.css`** (`L2`, `ADR-0004`). Unambiguously marks adon's CSS subset (`$tokens`, `@dark`, `@ios`, `@android`, `@web`) for editors, linters, and `adon-compiler`.

### O9 — Top-3 headline strengths `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** Focus first on:
  1. **Python end-to-end with a clean four-file model** (`.adon`, `.py`, `.adon.css`, `adon.toml`)
  2. **Sub-second state-preserving hot reload via `adon Go` QR companion app + actionable errors**
  3. **Secure-by-default permissions & signed packages**
  *(With AI-native tooling `llms.txt`/`adon mcp` and Tamil/Indic complex-script text as signature proof points — `L12`, `ADR-0005`.)*

### O10 — CLI / Dev telemetry policy `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Strict opt-in only** (`ADON_TELEMETRY=1`, disabled by default until public payload documentation exists — `L13`, `ADR-0006`).

### O12 — First-class platforms & rollout order `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Mobile-first rollout: Android → iOS (+ `adon Go` via macOS CI, zero MacBook needed) → Windows/Desktop → Web**, with all four first-class by v1.0 (`L11`, `ADR-0005`).
  - Phases 0–2 use a lightweight Windows dev window solely as a fast local engine test harness.
  - Phase 3 ships Android + **`adon Go` (Android APK)**.
  - Phase 4 ships iOS + **`adon Go` (iOS via GitHub Actions `macos-latest` CI & TestFlight)** + `adon build ios --cloud`, letting Windows/Linux developers test live on iPhones via QR scan without owning a MacBook.
  - Phase 5 ships packages, providers, security enforcement, and developer tooling (`LSP`, VS Code, `adon mcp`).
  - Phase 6 promotes **Windows/Desktop** to a first-class app product, followed by **Web**.

### O13 — AI tooling packaging `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** Core CLI ships **`llms.txt`, JSON schemas, structured fixes, and `adon mcp`** (zero API keys); LLM prompt-to-screen generation (**`adon gen`**) ships as an optional official package (**`adon-gen`**) (`L13`, `ADR-0006`).

---

## Group B — Decided & Locked (`2026-11-28`)

### O3 — Rendering backend: `wgpu` + Vello (with fragment fallback) `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** Pure-Rust **`wgpu` + `Vello`** behind a `RenderBackend` trait (with a lightweight fragment-shader fallback for older mobile GPUs) + **`Parley`/`rustybuzz`** complex-script text shaping (`L16`, `ADR-0009`). Still empirically benchmarked in the Phase 0 desktop spike before Phase 1 scene implementation.

### O6 — Python embedding & free-threading strategy `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** Official **CPython 3.13/3.14 Tier-3 mobile builds** (Android PEP 738 + iOS PEP 730) with stripped `.pyc` `stdlib.zip` (BeeWare scripts as fallback reference) + **Free-Threaded (`3.13t`/`3.14t`)** ready runtime (`L17`, `ADR-0010`). Track `concurrent.interpreters` for future plugin isolation.

### O7 — State-preserving hot reload across `.py` edits `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Runtime-owned immortal `StateRegistry` cells** + in-place method/handler hot-swap over `adon run` → `adon Go` WebSocket deltas, with clean single-screen reset fallback + toast when structural schemas change (`L18`, `ADR-0011`).

---

## Group C — Decided & Locked (`2026-11-28`)

### O8 — Package registry architecture `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Cargo-style Sparse HTTP Static Index** + immutable content-addressed CDN/R2 tarballs (`SHA-256` pinned in `adon.lock`) + **OIDC / Sigstore** trusted publishing (`L19`, `ADR-0012`).

### O4 — Web strategy `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **Dual-Mode Hybrid over our shared `Patch`/`UiEvent` protocol** (`L20`, `ADR-0013`) — supporting both **Server-Driven Thin Client** (`< 500 KB` initial load, Python on backend over WebSocket) and **WASM + Trimmed Pyodide Web Worker** (offline PWAs & `play.adon.dev`) from the same `.adon` / `.py` app.

### O11 — Funding & sustainability `[DECIDED / LOCKED]`
- **Decision (`2026-11-28`):** **100% Open-Source Core** (`MIT OR Apache-2.0` + Open Collective/Sponsors) + **Optional Expo EAS-style `adon Cloud`** (`adon build ios --cloud`, managed private registries, CI build cache) with zero paywalled core framework features (`L21`, `ADR-0014`).
