# Phase 2: Language, Mobile-First Components, Routing & `adon run` Dev Server

> **Milestone Note (`[PROPOSED]`):** Passing Phase 2's exit gate is the target
> moment to open-source the codebase publicly with an honest **"pre-alpha"** label.

## Goal

Build the complete 4-file authoring experience: full `.adon` + `.adon.css`
compilers, typed `.pyi` stubs, file-based routing, ~20 accessible mobile-first
components with token themes, and the `adon run` hot-reload dev server (with
QR/bundle streaming protocol ready for `adon Go` in Phases 3–4).

## Exit Gate

1. Build a complete **three-screen mobile demo app** (e.g., Login → Orders List → Order Detail) using **only the four file kinds** (`.adon`, `.py`, `.adon.css`, `adon.toml`).
2. `adon run` hot-reloads `.adon`, `.adon.css`, and `.py` edits in under 1 second while preserving `@store` / screen state, displays an actionable in-app error overlay on syntax/runtime errors, and serves a live dev-bundle + QR code endpoint.
3. All ~20 base components pass [new-component checklist](../checklists/new-component.md) (light/dark/HC, AccessKit semantics, RTL, Tamil text, mobile touch targets).

## Prerequisites

- Phase 1 exit gate passed.
- Settle **O7** (hot reload state preservation mechanics) in design review.

## Workstreams & Tasks

### 2.1 Full Compiler & Typing Stubs (`adon-compiler`)
- [ ] Complete binding expression parser & type/safety validator (`{expr}`, mixed attribute strings, zero `eval`).
- [ ] Implement `<if>` / `<else>`, `<for each='...' as='...' key='...'>`, `<List>`, `<slot>`, `<Await>`, `<Component props='...'>`.
- [ ] Implement full `.adon.css` conditions (`@media`, `@dark`, `@ios`, `@android`, `@web`) and runtime token tables.
- [ ] Generate `.pyi` stubs (`self.ui.<id>`, component `props`, `routes.*`) and JSON schemas (`.adon`, `.adon.css`, `adon.toml`, component props).
- [ ] Benchmark `adon check` on a synthetic 200-file project (`< 200 ms` target) and 10,000-line parse linearity.

### 2.2 File-Based Routing (`adon-compiler`, `python/adon`)
- [ ] Scan `screens/` to generate the route table (`index.adon`, `[id].adon`, `(group)/`, `[...rest].adon`, `_layout.adon`, `_error.adon`).
- [ ] Implement router in Python: typed route params (`id: int`), `guard()` redirects, `<Stack>`, `<Tabs>`, `<Drawer>`, `<Split>` per-tab stack & scroll preservation, `go`/`replace`/`back`/`reset`/`pick`.
- [ ] Add URL parsing fuzz targets and guard-bypass negative tests.

### 2.3 Design System, Hybrid Component Contract & ~20 Mobile-First Components (`adon-engine`, `adon-compiler`)
- [ ] Implement the formal **Hybrid Component Contract** (`ADR-0007`: `native` | `custom` | `adaptive` modes + swappable native handler registration without changing `.adon` or Python APIs).
- [ ] Implement core design tokens (colour roles, type scale, spacing, radius, elevation, motion) with built-in Light, Dark, and High-Contrast themes.
- [ ] Implement unified AccessKit + native accessibility semantics, keyboard/focus traversal across custom and native nodes, IME/autofill alignment, z-order clipping, gesture arbitration, and minimum **44×44 / 48×48** touch targets.
- [ ] Implement ~20 core components: `Screen`, `Column`, `Row`, `Split`, `Stack`, `Tabs`, `Drawer`, `Text`, `Button`, `TextField`, `PasswordField`, `SearchField`, `Card`, `List` (virtualized), `Image` (async off-thread decode), `Switch`, `Checkbox`, `Dialog`, `Sheet`, `EmptyState`.
- [ ] Implement `list-10k` virtualized scroll benchmark.

### 2.4 `adon run` Dev Server, QR Protocol & Hot Reload (`adon-cli`, `python/adon`)
- [ ] Implement file watcher + incremental recompile + patch diffing for `.adon` and `.adon.css`.
- [ ] Implement runtime-owned state cell preservation for `.py` hot reload (`O7`).
- [ ] Implement versioned WebSocket/HTTP dev-bundle & QR code pairing server (ready for `adon Go` clients on LAN or tunnel) + interactive terminal menu (`a` Android, `i` iOS, `d` local harness, `p` multi-size preview, `r` reload, `R` reset, `l` logs, `q` quit).
- [ ] Build in-app error overlay showing file/line/hint.
- [ ] Fix reactive core limitations noted in Phase 0 (stale `effect` dependency cleanup, per-thread `batch`, reactive `set` support).

## Requirements Covered

- `FR-004`, `FR-005`, `FR-007`, `FR-011`, `FR-013`, `FR-020`, `FR-021`, `FR-022`, `FR-024`, `FR-029` (JSON schemas)
- `NFR-005`, `NFR-011`

## Verification Criteria

- 3-screen mobile showcase app runs cleanly on the local dev harness with live editing, routing, tabs, dark mode toggle, and `mypy` checking against generated `.pyi` stubs.
- `adon check`, fuzzers, and golden component tests pass in CI.
