# adon Progress Status

> **Last updated:** 2026-11-28
> **Owner:** Jones Peter
> **Current Phase:** Phase 0 — Core Foundation Implemented (Renderer Spike Pending)

## Summary

All **Group A, B, and C architectural decisions (`O1`–`O13`)** are locked in
`ADR-0001` through `ADR-0014`. The Phase 0 Rust workspace (`adon-compiler`,
`adon-engine`, `adon-runtime`, `adon-cli`), Python reactive runtime
(`python/adon`), example apps (`examples/counter`, `examples/orders`), and
hostable MkDocs Material docs site are built and verified locally. Only the
empirical Phase 0 GPU renderer spike (`0.7`) remains before moving into Phase 1.

## Completed

- [x] Root project & community foundations (`README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `.gitignore`, `.editorconfig`, `.gitattributes`)
- [x] **All Open Questions Locked (`O1`–`O13`, `2026-11-28`):** Recorded in `ADR-0001` through `ADR-0014`
- [x] `plans/` master plan, SDK distribution plan (`plans/distribution-and-release-plan.md`), requirements, repo structure, test strategy, risk register, checklists, and Phase 0–7 plans
- [x] Initial RFCs (`0001`–`0003`) and `ideas/` proposals
- [x] Hostable MkDocs Material documentation site (`mkdocs.yml`, `docs/`, Redoc OpenAPI draft, `llms.txt`, `.github/workflows/docs.yml`)
- [x] **Rust Workspace & CI Config:** `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`, `pyproject.toml`, `scripts/check.*`, `.github/workflows/ci.yml`
- [x] **`crates/adon-compiler`:** `.adon` & `.adon.css` parser/validator (`<script>`/`<style>`/`!important`/`float` rejection, Levenshtein component hints, `Document::ids()`) — 9 unit tests passing
- [x] **`crates/adon-engine` & `crates/adon-runtime`:** Retained `SceneTree` (`RenderMode`), `RenderBackend` trait, `taffy` flexbox layout, `"adon-engine"` thread, and coalescing `PatchBatch`/`RuntimeBridge` — 6 unit tests passing
- [x] **`crates/adon-cli` & `examples/`:** `adon new`, `adon check`, `adon doctor` + 3 CLI integration tests + `examples/counter` & `examples/orders` passing `adon check`
- [x] **`python/adon/` Runtime & Tests:** `Signal`, `state`, `computed`, `effect` (stale-dep cleanup), `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`, `adon.testing.mount` — 12 `pytest` tests passing

## In Progress / Next Up

1. **Phase 0.7 — Empirical `wgpu` + Vello vs `skia-safe` Desktop Renderer Spike (`ADR-0009` validation):**
   - Benchmark rounded cards, shadows, gradients, and Latin + Tamil + emoji text on the local Windows dev harness before Phase 1 scene implementation.

## Verification Log

- `cargo fmt --all --check`: passed
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: passed (0 warnings)
- `cargo test --workspace --offline`: 18 passed, 0 failed (`adon-compiler`: 9, `adon-engine`: 4, `adon-runtime`: 2, `adon-cli` integration: 3)
- `adon check examples/counter` & `examples/orders`: passed (`3 files, 0 errors` and `6 files, 0 errors`)
- `python -m pytest -v`: 12 passed, 0 failed
- `mkdocs build --strict`: passed (0 warnings)
