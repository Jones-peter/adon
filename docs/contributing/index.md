# Contributing to adon

Thank you for your interest in building adon. Whether you work on Rust engine
rendering, Python runtime ergonomics, compiler diagnostics, UI design tokens,
documentation, or testing—you are welcome here.

## How to help right now (Phase 0)

- **Review the architecture & open decisions:** Read [Open decisions](../open-decisions.md), [Architecture overview](../architecture/overview.md), and [Roadmap](../roadmap.md).
- **Improve documentation:** Edit pages in `docs/`, verify locally with `mkdocs build --strict`, and submit a PR.
- **Propose early ideas or formal RFCs:** See [RFC process](rfcs.md) or add a short note to `ideas/` in the repository.

## Seven architecture invariants (never break these)

Every pull request is reviewed against these core rules:

1. **Python never draws** and never enters the frame loop.
2. **Owned messages only** cross the Python↔Rust bridge (no `Arc<Mutex<_>>` or synchronous Python callbacks on the engine thread).
3. **One job per file kind** (`.adon`, `.py`, CSS, `adon.toml`).
4. **Nothing blocks `AppLoop`** (blocking calls use `run_in_thread`).
5. **Extensions are packages** declaring permissions.
6. **Capabilities fail closed** unless declared in `adon.toml`.
7. **Zero `unsafe` Rust** outside audited FFI/platform glue with `// SAFETY:` comments.

## Pull request basics

- Work on a focused branch (`feat/...`, `fix/...`, `docs/...`).
- Use [Conventional Commits](https://www.conventionalcommits.org) (`docs(routing): clarify guard flow`) and sign off commits (`git commit -s`) for DCO.
- Document public changes under `docs/` and summarize user-visible changes in `CHANGELOG.md`.
- Report security issues privately—see [Security response](../maintainers/security-response.md) and `SECURITY.md`.
