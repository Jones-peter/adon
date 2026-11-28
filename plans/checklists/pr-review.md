# Checklist: Pull Request Review

Reviewers check these items in order on every PR:

## 1. Seven Architecture Invariants
- [ ] Python does zero drawing and never enters the frame loop.
- [ ] Python↔Rust communication uses owned messages only (no `Arc<Mutex<_>>` across bridge, no Python callbacks on engine thread).
- [ ] Strict four-file separation respected (no `<script>`/`<style>` in `.adon`, no widget building in `.py`).
- [ ] No blocking I/O or CPU-heavy synchronous calls on the Python `AppLoop`.
- [ ] Extensible capabilities go through packages with declared permissions.
- [ ] New capabilities/hosts fail closed unless declared in `adon.toml`.
- [ ] Zero `unsafe` outside dedicated FFI/glue modules, each justified with `// SAFETY:`.

## 2. Correctness, Tests & Tooling
- [ ] PR solves one focused problem; commit messages follow Conventional Commits with `Signed-off-by:`.
- [ ] Tests fail without the fix/feature and cover edge cases (empty, invalid, concurrent).
- [ ] `mkdocs build --strict` passes for doc edits; Rust/Python lints and tests pass for code edits.
- [ ] No new dependencies added without license check (compatible with project license) and maintenance review.

## 3. Security, Performance & UX
- [ ] Untrusted inputs (`.adon`, CSS, TOML, URLs, packages) validated cleanly without panics or `eval`/`exec`.
- [ ] No secrets, tokens, or DB credentials in code, tests, or examples.
- [ ] No private `.agents/` files or references leaked into committed files or PR description.
