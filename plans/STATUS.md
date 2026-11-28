# adon Progress Status

> **Last updated:** 2026-11-28
> **Owner:** Jones Peter
> **Current Phase:** **Phase 0 Complete** — Ready for Phase 1 Core Proof

## Summary

All **Group A, B, and C architectural decisions (`O1`–`O13`)** are locked in
`ADR-0001` through `ADR-0014`. **Phase 0 Foundation is complete**: the Rust
workspace (`adon-compiler`, `adon-engine` w/ pure-Rust `wgpu` + `Vello` +
`Parley` GPU/text engine, `adon-runtime`, `adon-cli`, `adon-desktop`), Python
reactive runtime (`python/adon`), example apps (`examples/counter`,
`examples/orders`), and hostable MkDocs Material docs site are built, tested,
benchmarked, and visually verified locally.

## Completed

- [x] Root project & community foundations (`README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `.gitignore`, `.editorconfig`, `.gitattributes`)
- [x] **All Open Questions Locked (`O1`–`O13`, `2026-11-28`):** Recorded in `ADR-0001` through `ADR-0014`
- [x] `plans/` master plan, SDK distribution plan (`plans/distribution-and-release-plan.md`), requirements, repo structure, test strategy, risk register, checklists, and Phase 0–7 plans
- [x] Initial RFCs (`0001`–`0003`) and `ideas/` proposals
- [x] Hostable MkDocs Material documentation site (`mkdocs.yml`, `docs/`, Redoc OpenAPI draft, `llms.txt`, `.github/workflows/docs.yml`)
- [x] **Rust Workspace & CI Config:** `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `deny.toml`, `pyproject.toml`, `scripts/check.*`, `.github/workflows/ci.yml`
- [x] **`crates/adon-compiler`:** `.adon` & `.adon.css` parser/validator (`<script>`/`<style>`/`!important`/`float` rejection, Levenshtein component hints, `Document::ids()`) — 9 unit tests passing
- [x] **`crates/adon-engine` (`#![forbid(unsafe_code)]`):** Retained `SceneTree` (gradients, shadows, borders, hover/pressed state, scroll offsets, reverse-paint `hit_test`), `TextEngine` (`parley 0.13`), `taffy 0.7` text-measured flexbox layout, `WgpuVelloBackend` (`wgpu 30` + `vello 0.12`), and `"adon-engine"` thread — 9 unit tests passing (including offscreen GPU RGBA render)
- [x] **`platforms/desktop` (`adon-desktop`, `#![forbid(unsafe_code)]`):** `winit 0.30` interactive GPU window (hover/click hit-testing, scroll wheel, resize/HiDPI) + `--headless-png` showcase benchmark (`1280x800`, 405 nodes, 458 glyph runs: `0.948 ms` encode + `2.965 ms` GPU = `3.913 ms` total on `NVIDIA RTX A3000 Laptop GPU` / Vulkan; `10.56 MiB` release `.exe`)
- [x] **`crates/adon-runtime`:** Versioned `Patch` / `UiEvent` protocol and coalescing `PatchBatch` / `RuntimeBridge` — 2 unit tests passing
- [x] **`crates/adon-cli` & `examples/`:** `adon new`, `adon check`, `adon doctor` + 3 CLI integration tests + `examples/counter` & `examples/orders` passing `adon check`
- [x] **`python/adon/` Runtime & Tests:** `Signal`, `state`, `computed`, `effect` (stale-dep cleanup), `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`, `adon.testing.mount` — 12 `pytest` tests passing

## In Progress / Next Up

1. **Phase 1 — Core Proof (`examples/counter` + `counter-busy-python`):**
   - Wire PyO3 bindings (`adon-runtime` <-> `python/adon`), compile `.adon` + `.adon.css` to live `SceneTree` diffs, connect `adon run` to `adon-desktop`, and prove UI smoothness under heavy Python CPU/async work (`counter-busy-python`).

## Verification Log

- `cargo fmt --all --check`: passed
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: passed (0 warnings)
- `cargo test --workspace --all-features --offline`: 23 passed, 0 failed (`adon-compiler`: 9, `adon-engine`: 9, `adon-runtime`: 2, `adon-cli` integration: 3)
- `.\target\release\adon-desktop.exe --headless-png target\phase0_spike.png`: `3.913 ms` total (`0.948 ms` encode, `2.965 ms` GPU render) on `NVIDIA RTX A3000 Laptop GPU` (Vulkan); `11,074,560` bytes (`10.56 MiB`); PNG visually verified
- `python -m pytest -q`: 12 passed, 0 failed
- `mkdocs build --strict -q`: passed (0 warnings)
