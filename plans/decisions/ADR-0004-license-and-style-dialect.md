# ADR-0004: Dual MIT / Apache-2.0 License & `.adon.css` Style Extension

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L2, L10)
- **Related:** Open Questions O2 & O5, `rfcs/0001-four-file-model.md`

## Context

Before scaffolding Cargo crates, Python packages, and compiler file matchers,
we needed two foundational choices locked:
1. **O2 (License):** An open-source license providing clear patent protection
   for contributors and mobile/enterprise users while staying idiomatic in the
   Rust ecosystem.
2. **O5 (Style extension):** Whether adon's subset CSS (featuring `$tokens`,
   `@dark`, `@ios`, `@android`, `@web`, and excluding floats/`!important`) uses
   `.css` or `.adon.css`.

## Decision

1. **Dual License (`MIT OR Apache-2.0`):** All project code, compiler, engine,
   CLI, runtime, and official documentation/examples are dual-licensed under
   `MIT` (`LICENSE-MIT`) or `Apache-2.0` (`LICENSE-APACHE`), at the user's
   option.
2. **`.adon.css` Style File Extension:** All adon app and component style files
   use the **`.adon.css`** extension (e.g. `styles/global.adon.css`,
   `screens/login.adon.css`, `components/calendar.adon.css`).

## Alternatives Considered

- **Apache-2.0 only / MIT only / MPL-2.0:** Rejected because dual `MIT OR Apache-2.0`
  is the Rust ecosystem standard (matching `taffy`, `wgpu`, `tokio`, `pyo3`),
  providing Apache-2.0 patent protection with maximum license compatibility.
- **Plain `.css` extension:** Rejected because standard web CSS linters,
  IDEs, and browser bundlers treat `.css` as full CSS and report false errors
  on `$tokens`, logical pixel units without `px`, and platform at-rules.

## Consequences

- `Cargo.toml` and `pyproject.toml` declare `license = "MIT OR Apache-2.0"`.
- `adon-compiler`, `adon check`, `adon-lsp`, and editor extensions match
  `*.adon.css` unambiguously without interfering with any web CSS files outside
  an adon app (such as `docs/stylesheets/extra.css`).
