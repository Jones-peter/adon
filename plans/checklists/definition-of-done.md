# Checklist: Definition of Done

Every pull request or feature slice must satisfy all applicable items before
being marked complete:

- [ ] **Scope & Plan:** Matches an agreed slice or issue; architectural/syntax/API changes have an accepted RFC or ADR.
- [ ] **Builds Cross-Platform:** Compiles cleanly on Linux, macOS, and Windows (or explicitly notes target-specific scope).
- [ ] **Tests Added & Green:** Unit, integration, concurrency, or docs checks added for new behaviour (and regression test added for bugs). All checks pass locally.
- [ ] **Lint & Types Clean:**
  - Docs: `mkdocs build --strict` exits 0 with zero warnings.
  - Rust *(once crates exist)*: `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass; zero new `unwrap`/`expect` in non-test code; any `unsafe` is inside FFI/glue with `// SAFETY:`.
  - Python *(once code exists)*: `ruff check`, `ruff format --check`, and `mypy --strict` pass.
- [ ] **Invariants Respected:** None of the seven architecture invariants are violated.
- [ ] **Diagnostics Quality:** Errors report file, line, column, clear cause, and actionable suggestion.
- [ ] **Docs & Changelog Updated:** Public API, CLI, or format changes documented in `docs/`; user-visible changes added to `CHANGELOG.md` under `[Unreleased]`; `examples/` pass `adon check`.
- [ ] **Performance & Security Checked:** Hot-path changes include benchmark evidence; permissions/network/secrets impact reviewed.
- [ ] **Status Updated:** `plans/STATUS.md` updated at end of session; `.agents/` remains strictly gitignored and unreferenced.
