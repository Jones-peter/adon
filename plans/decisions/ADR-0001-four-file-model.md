# ADR-0001: Four-File App Separation

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L2, L3, L5; updated with `.adon.css` via `ADR-0004`)
- **Related:** `rfcs/0001-four-file-model.md`, `ADR-0004-license-and-style-dialect.md`

## Context

Python UI frameworks often fail either by forcing deeply nested widget trees in
Python code (hard to visualize, slow to refactor, poor designer tooling) or by
embedding logic inside HTML/JS/markup templates (poor type safety and blurry
boundaries).

## Decision

Every adon app uses strictly **four file kinds**:
1. `.adon` — XML-like layout structure only (`<script>` and `<style>` are compile errors).
2. `.py` — Screens, stores, reactive state, `@action` handlers, services (never builds UI widgets imperatively).
3. `.adon.css` — Design tokens, selectors, states, media/platform conditions (locked in `ADR-0004`).
4. `adon.toml` — Identity, targets, package dependencies, declared permissions, network host allow-list.

Screens pair `.adon` and `.py` by filename inside `screens/`, and URL routes
derive directly from the folder hierarchy.

## Alternatives Considered

1. **Python-only widget builders** (Flutter/Flet style): Harder to diff statically, mixes layout and business logic, harder to build lossless visual designers.
2. **Single-file components** (Svelte/Vue style mixing markup + Python + CSS): Tempts inline logic in markup and weakens static analysis.

## Consequences

- Compiler can emit deterministic layout/style trees, `.pyi` typing stubs (`self.ui.*`), and lossless two-way visual designer ASTs.
- Purely presentational components require only a `.adon` file; interactive screens require two files (`.adon` + `.py`), mitigated by `adon new` and IDE generators.
