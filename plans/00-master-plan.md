# Master Plan: adon Cross-Platform App Framework

> **Status:** Living Blueprint v0.4 (Phase 0 — Group A Decisions Locked)
> **Owner:** Jones Peter
> **Last updated:** 2026-11-28

---

## 0. How this plan works

This document is a **living discussion base, not an immutable contract**.

- **`[LOCKED]`** — Confirmed by the owner. Never alter without explicit approval and a superseding ADR in `plans/decisions/`.
- **`[PROPOSED]`** — Current best engineering direction. Challenge it, refine it, or propose alternatives with explicit trade-offs.
- **`[OPEN]`** — Undecided. Tracked in [open-questions.md](open-questions.md) with 2–3 concrete options and a recommendation.
- **Strict honesty:** Never invent benchmark claims or ship targets as accomplished facts. Performance targets remain unverified targets until measured on real builds and devices.

---

## 1. Mission & North Star

**Mission `[LOCKED]`:** adon lets anyone build fast, beautiful Android, iOS,
Windows/Desktop, and Web apps in **Python**, with a clean four-file separation
and an engine that does not depend on Flutter, React Native, or an embedded
browser.

**North Star `[PROPOSED]`:** *A developer with only Python knowledge (on Windows,
Linux, or macOS—even without owning a MacBook) scans a QR code with `adon Go`,
sees their app hot-reload live on Android and iPhone, and ships a native-feeling
app.*

**What "next-gen" means for adon `[PROPOSED]`:**
- Fewer concepts than Flutter or React Native (learnable in 3 core ideas: `Screen`, reactive `state`, `@action`).
- Expo Go-style instant mobile iteration via **`adon Go`** across Android and iOS—without requiring a MacBook for daily iOS UI/logic testing.
- AI-native by design (`llms.txt`, JSON schemas, `adon mcp`, structured diagnostics).
- Secure by default (declared permissions, network allow-list, WASM plugin sandbox, signed packages).
- Same Python language and shared models from backend (JsWeb/FastAPI/Django) to mobile app.
- Complex-script and Indic text shaping (Tamil, Devanagari, Arabic) treated as a headline capability from day one.

---

## 2. Locked Decisions

| # | Decision | Status | ADR / RFC |
| --- | --- | --- | --- |
| L1 | Name: **adon** (PyPI & crates.io checked clear; npm uses `@adon-ui` if needed; formal trademark check before Phase 7 launch) | LOCKED | — |
| L2 | Four file kinds only: `.py` logic, `.adon` markup, **`.adon.css`** style, `adon.toml` setup | LOCKED | ADR-0001, ADR-0004, RFC-0001 |
| L3 | No `<script>` or `<style>` blocks in `.adon` markup. Markup is pure layout, like Android XML | LOCKED | ADR-0001, RFC-0001 |
| L4 | Python never draws or runs inside the frame loop. Rust engine owns layout, paint, scroll, and animation | LOCKED | ADR-0002, RFC-0002 |
| L5 | Screen = `.adon` + `.py` paired by file name; routes derive from the `screens/` folder | LOCKED | ADR-0001, RFC-0001 |
| L6 | Rust is the primary systems language; C++ only where third-party libraries or platform glue require it | LOCKED | ADR-0003 |
| L7 | Everything extensible is a package installed consistently (`adon add <pkg>`) | LOCKED | ADR-0003, RFC-0003 |
| L8 | Open-source, contributor-friendly repository; private AI agent folder (`.agents/`) excluded via `.gitignore` | LOCKED | — |
| L9 | Async and multi-threaded runtime: dedicated Python asyncio loop thread, Rust engine thread(s), and worker pool | LOCKED | ADR-0002, RFC-0002 |
| L10 | License: **Dual `MIT OR Apache-2.0`** | LOCKED | ADR-0004 |
| L11 | Mobile-first rollout: **Android → iOS (+ `adon Go` via macOS CI, zero MacBook required) → Windows/Desktop → Web**; all 4 first-class by v1.0 | LOCKED | ADR-0005 |
| L12 | Top-3 headline strengths: (1) Python 4-file model, (2) Sub-second state-preserving hot reload via `adon Go` + great errors, (3) Secure permissions & signed packages | LOCKED | ADR-0005 |
| L13 | Strict opt-in telemetry only (`ADON_TELEMETRY=1`); core CLI ships `llms.txt`, JSON schemas, and `adon mcp`, while `adon gen` ships as optional package `adon-gen` | LOCKED | ADR-0006 |
| L14 | Formal hybrid component contract (`native` \| `custom` \| `adaptive`), MAUI-style swappable native handlers, and KMP-style selective platform escape hatches + gradual native embedding | LOCKED | ADR-0007 |
| L15 | Flutter-style official site SDK distribution (`adon.dev/install`), `stable`/`beta`/`nightly` channels, `adon channel`/`upgrade`/`doctor`, and lazy-cached prebuilt engine artifacts (zero Rust required for app devs) | LOCKED | ADR-0008 |
| L16 | Pure-Rust `wgpu` + `Vello` behind `RenderBackend` trait (with fragment fallback) + `Parley`/`rustybuzz` text shaping (empirically benchmarked in Phase 0 spike) | LOCKED | ADR-0009 |
| L17 | Official CPython 3.13/3.14 Tier-3 mobile builds (PEP 738/730) + stripped `.pyc` `stdlib.zip` + Free-Threaded (`3.13t`/`3.14t`) ready runtime | LOCKED | ADR-0010 |
| L18 | Runtime-owned immortal `StateRegistry` cells + in-place method hot-swap across `adon run` → `adon Go` | LOCKED | ADR-0011 |
| L19 | Cargo-style Sparse HTTP Static Index + immutable CDN/R2 tarballs + OIDC/Sigstore trusted publishing | LOCKED | ADR-0012 |
| L20 | Dual-mode hybrid Web over `Patch`/`UiEvent`: Server-Driven Thin Client (`<500 KB`) + WASM/Pyodide Web Worker | LOCKED | ADR-0013 |
| L21 | 100% Open-Source Core + Community Sponsors + Optional `adon Cloud` (`adon build ios --cloud`, private registries, cache) | LOCKED | ADR-0014 |

---

## 3. Core Principles & Architecture Invariants

### Core Principles
1. **One job per file.** Markup holds no logic; Python holds no layout; `.adon.css` holds no behaviour.
2. **Beautiful by default.** A plain `<Button>` looks refined out of the box using design tokens.
3. **Convention over configuration.** Folder structure and filenames replace boilerplate routing tables and widget registries.
4. **Small to learn.** Every new concept must justify itself before adding syntax or decorators.
5. **Errors are UX.** Every compiler and runtime diagnostic names file, line, column, cause, and a suggested fix.
6. **Secure and honest.** Never claim unbreakable protection; never embed database or secret credentials in mobile apps.
7. **Measure everything.** Performance budgets and automated tests from the first engine prototype.
8. **Reuse proven foundations.** `taffy`, `wgpu`/Skia, `rustybuzz`/`cosmic-text`/`parley`, `accesskit`, `winit`, `pyo3`, `wasmtime`.

### The Seven Invariants (checked in every PR)
1. Python never draws and never sits in the frame loop.
2. Python and Rust communicate strictly through owned messages (patches & events), never shared mutable state.
3. Strict four-file separation (`.adon`, `.py`, `.adon.css`, `adon.toml`).
4. Nothing blocks the Python `AppLoop` event loop; blocking calls go through `run_in_thread`.
5. Every extension is a package declaring its permissions.
6. Capabilities and network hosts are denied until declared in `adon.toml`.
7. No `unsafe` Rust outside dedicated FFI/platform glue modules, and every `unsafe` block carries a reviewed `// SAFETY:` comment.

---

## 4. Architecture Summary

```text
Build time:  .adon + .adon.css  ──(adon-compiler in Rust)──▶  binary layout tree + style table + .pyi stubs

Run time:    Python loop thread (Screen, @store, @action, asyncio, worker pool)
                  │  coalesced UI patches ▲
                  ▼  ordered input events │  (message channels via adon._adon)
             Rust engine thread(s) (retained scene, taffy layout, text shaping, animation, AccessKit)
                  │
                  ▼
             GPU Surface (Vulkan / Metal / GLES / DX12 / WebGPU)
```

Detailed crate boundaries and `adon Go` Mac-less mobile workflows live in
[repo-structure.md](repo-structure.md),
[distribution-and-release-plan.md](distribution-and-release-plan.md),
`docs/architecture/hybrid-components.md`,
`docs/architecture/adon-go-and-mobile-workflow.md`, and
`docs/research/competitor-analysis.md`.

---

## 5. Differentiators `[PROPOSED]`

1. **Developer Experience & `adon Go`:** 5-minute first screen (`adon new` → `adon run` → scan QR in **`adon Go`** on Android/iPhone), state-preserving hot reload in under 1 second, zero-MacBook iOS live preview + `--cloud` CI builds, actionable in-app error overlay, `adon doctor --fix`, generated `.pyi` typing stubs (`self.ui.*`, `routes.*`), multi-size live preview, time-travel state debugging.
2. **AI-Native Framework `[LOCKED L13]`:** Machine-readable `llms.txt` + spec, JSON Schemas (`.adon`, `.adon.css`, `adon.toml`, component props), `adon mcp` tool server in core CLI, structured "suggested fix" compiler diagnostics, and optional `adon-gen` prompt-to-screen package.
3. **UI/UX & Text Excellence:** Token-driven light/dark/high-contrast themes, native mobile scroll/haptics/back gestures/safe areas, 120 fps-capable engine-driven spring motion, first-class Tamil/Devanagari/Arabic text shaping & fallback, AccessKit semantics + `adon test --a11y`.
4. **Offline-First & Full-Stack Python:** Local DB + sync queue with conflict hooks, shared Python models from JsWeb/FastAPI/Django backends, stable provider interfaces (`AuthProvider`, `DataAdapter`, `StorageProvider`, `PushProvider`, `PaymentProvider`). **`[LOCKED]`** Mobile apps never store direct DB credentials.
5. **Security & Trust:** Declared permissions + network allow-list enforced at runtime, WASM (`wasmtime`) sandbox for third-party native plugins, SHA-256 lockfiles, signed packages + provenance, `adon audit`, data-only server-driven UI.
6. **Performance & Runtime Telemetry:** CI-enforced release-mode budgets (`adon perf`) measuring Python startup time, memory consumption, Python↔Rust call/event latency, async task & worker throughput, app binary size, battery impact, `< 8 ms` engine frame work, and `0` dropped frames while Python runs busy tasks *(targets to measure, not claims)*.
7. **Flutter-Style Official Site Distribution:** App developers install a prebuilt SDK directly from `adon.dev/install` (`stable`/`beta`/`nightly`, `adon upgrade`, `adon doctor`) with lazy-cached engine artifacts and zero local Rust installation required ([distribution-and-release-plan.md](distribution-and-release-plan.md)).

---

## 6. Focus Strategy & Viral Adoption

### Top-3 Headline Strengths `[LOCKED L12]`
1. **Python end-to-end with a dead-simple four-file model (`.adon`, `.py`, `.adon.css`, `adon.toml`).**
2. **Sub-second state-preserving hot reload via `adon Go` QR companion app + best-in-class errors.**
3. **Secure-by-default permissions & a trustworthy signed package ecosystem.**

*(Signature proof points: AI-native `llms.txt`/`adon mcp`, Tamil/Indic complex-script text, and offline-first sync.)*

### Adoption Pillars
- **First impression:** **`adon Go`** (scan QR, live on phone in seconds with zero Xcode/Android Studio friction), online playground (`play.adon.dev`), 60-second state-preserving hot-reload demo, 6+ runnable templates.
- **Proof:** Reproducible benchmark repository comparing startup, frame time, memory, and bundle size honestly against Flutter and React Native; 3+ real open-source showcase apps.
- **Ecosystem flywheel:** Strong official packs first (2 icon sets, UI kit, 3 themes, auth, data adapters, push, payments), `adon package new` in < 1 hour, stable provider contracts from first public release.
- **Community & trust:** RFCs + `ideas/`, localized docs (Tamil, Hindi, Spanish, Portuguese), honest "pre-alpha" / "alpha" labels, transparent governance and strict opt-in telemetry.

---

## 7. Gate-Driven Roadmap (Mobile-First Order `[LOCKED L11]`)

Every phase ends at an objective exit gate before the next begins:

| Phase | Scope Summary | Exit Gate | Plan |
| --- | --- | --- | --- |
| **0** | Planning, CI, docs site, ADRs, **renderer spike (`wgpu`/Vello vs Skia)** on local Windows harness, initial compiler/engine/CLI/Python skeletons | CI green on 3 OSes; both renderers draw rounded rects + Tamil/Latin text; `ADR-0009` decided | [phase-0](phases/phase-0-foundation.md) |
| **1** | Desktop dev harness GPU rendering of compiled `.adon`, retained scene, incremental layout, live Python↔Rust bridge | Counter app stays smooth (0 dropped frames) while Python runs busy handlers | [phase-1](phases/phase-1-core-proof.md) |
| **2** | Full `.adon` + `.adon.css` compilers, `.pyi` stubs, ~20 mobile-first components, file routing, `adon run` QR dev server | Three-screen mobile app built strictly with 4 file kinds; QR bundle stream ready *(candidate public pre-alpha)* | [phase-2](phases/phase-2-language-and-cli.md) |
| **3** | **Android + `adon Go` (Android APK):** embedded CPython, Kotlin shell, offline local DB + sync, `Http`, `adon build android` | Real app runs offline on an Android phone + scans QR from Windows `adon run` via `adon Go` | [phase-3](phases/phase-3-android.md) |
| **4** | **iOS + `adon Go` (iOS via macOS CI — Zero MacBook Needed):** `macos-latest` CI, Swift `CAMetalLayer`, TestFlight `adon Go`, `adon build ios --cloud`, Universal Links | Real iPhone scans QR from Windows `adon run` via `adon Go` + standalone `.ipa` passes CI simulator smoke tests | [phase-4](phases/phase-4-ios-and-adon-go.md) |
| **5** | **Packages, Providers, Security & Tooling:** `adon-package.toml`, lockfile, registry, official packs, runtime permissions, WASM sandbox, `adon test/perf/audit`, LSP, VS Code, `adon mcp` | Outside dev publishes a package; undeclared permission/network access blocked; LSP & `adon mcp` green | [phase-5](phases/phase-5-packages-security-tooling.md) |
| **6** | **Windows/Desktop First-Class Product, then Web:** native desktop windowing/menus/trays/installers, followed by Web (`wasm32` + O4 Python strategy) | Same showcase app runs first-class on Android, iOS, Windows/Desktop, and Web | [phase-6](phases/phase-6-desktop-and-web.md) |
| **7** | **Launch:** Visual designer, browser playground (`play.adon.dev`), 6+ templates, 3+ showcases, public benchmarks, localized docs, v0.1 | All items in [public-launch checklist](checklists/public-launch.md) complete | [phase-7](phases/phase-7-launch.md) |
