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

## Group B — Decide via Phase 0–3 Spikes & Prototyping

### O3 — Rendering backend: `wgpu` (Vello / custom) vs Skia (`skia-safe`) `[OPEN]`
- **Context:** Must support Android (Vulkan/GLES), iOS (Metal), Windows/Desktop (Vulkan/Metal/DX12), and Web (WebGPU/WebGL) with crisp text, shadows, rounded rects, and minimal binary bloat.
- **Options:**
  1. **`wgpu` + Vello (or custom `wgpu` 2D batcher) + `parley`/`cosmic-text`/`rustybuzz`** — 100% pure Rust, unified WebGPU/Metal/Vulkan/DX12, small binary footprint, clean WASM/iOS cross-compilation from CI.
  2. **`skia-safe` (Skia C++ bindings)** — Battle-tested 2D primitives & shadows; heavy C++ toolchain across Android/iOS/Windows/WASM and larger binary footprint.
- **Recommendation:** Run the **Phase 0 desktop spike** implementing identical test scenes (rounded rects, gradients, shadows, Tamil/Arabic/Latin text) on both and decide in **`ADR-0009`** using measured frame time, binary size, and mobile cross-compile complexity.
- **Decision:** _Pending Phase 0 Spike._

### O6 — Python embedding & free-threading strategy `[OPEN]`
- **Context:** Needs minimal mobile size (targeting 10–30 MB compressed overhead to verify), fast cold start, and clean ARM64 packaging on Android and iOS.
- **Options:**
  1. **Official CPython 3.13+ Android (PEP 738) & iOS (PEP 730) Tier-3 builds**, stripping unused stdlib and shipping `.pyc` bytecode; test `3.13t`/`3.14t` free-threaded builds in parallel CI.
  2. **BeeWare (`Python-Android` / `Python-Apple-support`) or Chaquopy** as fallback if official PEP 738/730 tooling lags on specific NDK/Xcode versions.
- **Recommendation:** Evaluate **Official CPython 3.13+/3.14 builds first**, keeping BeeWare's support scripts as reference/fallback, and support standard GIL + free-threaded (`3.14t`) cleanly in `adon-runtime`.
- **Decision:** _Pending Phase 3–4 Prototypes (floor 3.11+ on dev host confirmed)._

### O7 — State-preserving hot reload across `.py` edits `[OPEN]`
- **Context:** `.adon` and `.adon.css` hot reload cleanly via engine scene diffing; `.py` edits require preserving `@store` and `Screen` state across `adon run` → `adon Go` wire updates.
- **Options:**
  1. **Runtime-owned state cells:** `@store` and `Screen` reactive `state()` values live in a persistent runtime state map keyed by screen/store ID; reloading a `.py` module swaps class methods/handlers in place and re-binds reactive descriptors.
  2. **Full screen restart with serialized state snapshot** (simpler, drops transient closures/scroll state unless explicitly serialized).
- **Recommendation:** **Option 1** for method/UI edits with clean fallback to **Option 2** (explicit notice in overlay) when class schemas or `adon.toml` change structurally.
- **Decision:** _Pending Phase 2 Design._

---

## Group C — Decide Before Phases 5–6

### O8 — Package registry architecture `[OPEN]`
- **Options:**
  1. **Git-based sparse index + GitHub Releases / object storage tarballs** (near-zero hosting cost, easy mirror/audit).
  2. **Dedicated hosted service + PostgreSQL + S3/R2 + CDN** (rich search, stats, OIDC trusted publishing, higher ops burden).
- **Recommendation:** Start Phase 5 with a **sparse git/static JSON index** backed by OpenAPI (`docs/api/registry-openapi.yaml`), migrating cleanly to a dedicated hosted API before Phase 7 public launch.
- **Decision:** _Pending Phase 5 RFC-0003._

### O4 — Web strategy `[OPEN]`
- **Context:** Web is not simply another desktop OS; we must decide how Python application logic runs alongside our independent `wasm32` Rust rendering engine, balancing offline capability, initial download size, backend dependency, and browser security/input/accessibility integration:
  1. **Pyodide / WASM (local browser Python):** Offline-capable, zero backend required, local Python execution; larger initial client download.
  2. **Server-driven UI (remote Python over WebSocket):** Small client download, instant load; limited offline support, requires backend and active network.
  3. **Hybrid (both modes from the same `.adon` / `.py` app):** Consumer sites default to server-driven, while offline PWAs and `play.adon.dev` use Pyodide/WASM.
- **Recommendation:** Target **Option 3** long term, starting Phase 6 Web with whichever path gives fastest time-to-usable-app (likely Pyodide + aggressive stdlib trimming paired with the online Playground).
- **Decision:** _Pending Phase 6 ADR._

### O11 — Funding & sustainability `[OPEN]`
- **Options:**
  1. **Fiscal host (Open Collective / GitHub Sponsors) + optional paid cloud services (`adon build ios --cloud`, hosted team registries/CI caching).**
  2. **Pure volunteer / grants only** (risk of maintainer burnout as CI and registry bandwidth grow).
- **Recommendation:** **Option 1** — keep the framework, compiler, engine, CLI, `adon Go`, and core packages 100% open source and free forever; monetize optional cloud convenience infrastructure (cloud iOS builds, managed private registries) if needed to sustain CI runners and maintainers.
- **Decision:** _Pending Pre-Launch._
