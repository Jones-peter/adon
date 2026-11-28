# Target Repository Structure & Crate Boundaries

This document defines where code, documentation, plans, `adon Go`, and
platform shells live as adon grows from Phase 0 through Phase 7.

---

## Top-Level Layout

```text
adon/
  Cargo.toml              Rust workspace manifest (added in Phase 0 implementation)
  pyproject.toml          Python package & maturin/ruff/mypy/pytest config (Phase 0 impl)
  LICENSE-MIT             MIT license (dual-licensed per ADR-0004)
  LICENSE-APACHE          Apache-2.0 license (dual-licensed per ADR-0004)
  mkdocs.yml              MkDocs Material documentation site config (active)
  README.md               Project overview and quick links (active)
  ROADMAP.md              Public 8-phase gate roadmap (active)
  CHANGELOG.md            Keep a Changelog history (active)
  CONTRIBUTING.md         Contribution guide & 7 architecture invariants (active)
  GOVERNANCE.md           Roles, RFC consensus, succession (active)
  SECURITY.md             Private vulnerability disclosure & scope (active)
  SUPPORT.md              Where to get help (active)
  MAINTAINERS.md          Maintainer roster (active)

  plans/                  Public planning hub: master plan, open questions, ADRs, phases (active)
  docs/                   Hostable documentation source & OpenAPI spec (active)
  rfcs/                   Formal design RFCs (active)
  ideas/                  Lightweight early proposals (active)

  crates/                 (Planned Phase 0+)
    adon-compiler/        .adon + .adon.css parser, validator, binding checker, .pyi stubs, binary emitter
    adon-engine/          Retained scene graph, taffy layout, renderer, text shaping, gestures, AccessKit
    adon-runtime/         PyO3 / mobile CPython bridge (`adon._adon`), channel framing, runtime entry points
    adon-cli/             `adon` CLI binary (new, check, doctor, run QR server, build, add, test, perf, audit, mcp)
    adon-lsp/             Language server powered by adon-compiler (Phase 5)
    adon-wasm/            WASM plugin sandbox host via wasmtime (Phase 5)

  python/                 (Planned Phase 0+)
    adon/                 Public Python package (`state`, `computed`, `effect`, `batch`, `@action`, `@store`, `Screen`, `runtime`, `testing`)
    tests/                Python pytest suite (reactivity, actions, concurrency, screen mount, providers)

  platforms/              (Planned Phase 0–6)
    desktop/              `winit` desktop host (Phase 0–1 fast local test harness; first-class product in Phase 6)
    android/              Kotlin + JNI/NDK `SurfaceView` shell (Phase 3)
    ios/                  Swift + `CAMetalLayer` shell built via `macos-latest` CI (Phase 4)
    adon-go/              Expo Go-style companion app projects for Android (Phase 3) & iOS (Phase 4)
    web/                  WASM + web host shell (Phase 6)

  packages/               Official packages: icon packs, UI kit, themes, auth, data adapters, `adon-gen` (Phase 5+)
  templates/              `adon new` project templates (Phase 2+)
  examples/               Sample & showcase apps checked on every CI run (Phase 0+)
  benchmarks/             Reproducible performance benchmark suite (Phase 1+)
  scripts/                Cross-platform dev setup & CI parity scripts (Phase 0+)
  .github/                CI (Linux/macOS/Windows + iOS `macos-latest`), docs, release workflows, templates

  .agents/                GITIGNORED private AI workspace rules/skills/prompts (never committed)
```

---

## Crate Dependency Graph (Strictly Acyclic)

To enforce the seven architecture invariants by construction:

```text
adon-cli ──────────▶ adon-compiler
    │                    ▲
    ▼                    │
adon-runtime ─────▶ adon-engine
    │                    ▲
    └──────▶ adon-wasm ──┘ (Phase 5)

adon-lsp ─────────▶ adon-compiler (Phase 5)
```

### Dependency Rules
1. **`adon-compiler`** MUST NOT depend on `adon-engine`, `pyo3`, or any window/GPU crate, and performs zero runtime engine calls.
2. **`adon-engine`** MUST NOT depend on `pyo3`, `python`, or `adon-compiler` directly (it consumes compiled layout/style IR or scene patches).
3. **`adon-runtime`** is the thin bridge connecting Python (`python/adon`) to `adon-engine` via owned message channels.
4. **No upward dependencies** — `adon-engine` and `adon-compiler` never know `adon-cli` or `adon-lsp` exist.

---

## Public vs. Private Agent Boundary (`[LOCKED L8]`)

- `plans/`, `docs/`, `rfcs/`, and `ideas/` are **public, contributor-facing** folders tracked in Git so contributors understand the roadmap, specs, and decisions.
- `.agents/` and `.agent/` (along with `AGENT.md`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursor/`) are **gitignored** in `.gitignore` and never referenced from public code, PRs, or public documentation.
