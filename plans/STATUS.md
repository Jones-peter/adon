# adon Progress Status

> **Last updated:** 2026-11-28
> **Owner:** Jones Peter
> **Current Phase:** Phase 0 — Planning, Decisions & Foundation Setup

## Summary

The planning structure, hostable MkDocs Material documentation site, initial
RFCs, and `ideas/` are complete. **Group A decisions (O1, O2, O5, O9, O10, O12,
O13)** have been settled and locked in `ADR-0004` through `ADR-0006`:
- Dual `MIT OR Apache-2.0` license applied (`LICENSE-MIT`, `LICENSE-APACHE`)
- `.adon.css` chosen for app style files
- Mobile-first rollout order locked (**Android → iOS + `adon Go` via macOS CI → Packages/Security/Tooling → Windows/Desktop → Web**), solving Mac-less iOS development via **`adon Go`** (Expo Go-style QR companion app) and GitHub Actions `macos-latest` CI.

No Rust crates or Python runtime code have been scaffolded yet — ready to start
**Phase 0 implementation** whenever you give the go-ahead.

## Completed

- [x] Root project & community foundations (`README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `.gitignore`, `.editorconfig`, `.gitattributes`)
- [x] **Group A Decisions Locked (`2026-11-28`):** O1 (keep `adon`, PyPI/crates.io checked clear), O2 (`MIT OR Apache-2.0`), O5 (`.adon.css`), O9 (top-3 strengths), O10 (strict opt-in telemetry), O12 (Android → iOS + `adon Go` → Windows/Desktop → Web), O13 (core `adon mcp` / optional `adon-gen`)
- [x] License files committed (`LICENSE-MIT`, `LICENSE-APACHE`)
- [x] Architecture Decision Records `ADR-0001` through `ADR-0008` (incl. `ADR-0007` hybrid component contract & `ADR-0008` Flutter-style SDK distribution)
- [x] Competitive analysis (`docs/research/competitor-analysis.md`), hybrid component architecture (`docs/architecture/hybrid-components.md`), and Flutter-style SDK distribution plan (`plans/distribution-and-release-plan.md`, `docs/install/index.md`)
- [x] `plans/` master plan, requirements, repo structure, test strategy, risk register, checklists, and Phase 0–7 plans (updated to Mobile-First + `adon Go` order)
- [x] Initial RFCs (`0001`–`0003`) and `ideas/` proposals
- [x] Hostable MkDocs Material documentation site (`mkdocs.yml`, `docs/` incl. `adon Go`, hybrid components, competitor analysis, SDK install guide, Redoc OpenAPI draft, `llms.txt`, `.github/workflows/docs.yml`) built cleanly with `mkdocs build --strict`

## In Progress / Next Up

1. **Begin Phase 0 Implementation** (`plans/phases/phase-0-foundation.md`):
   - Initialize Rust Cargo workspace (`adon-compiler`, `adon-engine`, `adon-cli`, `adon-runtime`) and `python/adon/`
   - Implement `.adon` + `.adon.css` parser, `<script>`/`<style>` checks, `taffy` layout + engine thread, `adon new/check/doctor`, and Python reactive core (`state`, `computed`, `effect`, `batch`, `@action`, `@store`, `Screen`, `AppLoop`, `run_in_thread`)
   - Run the **O3 desktop renderer spike** (`wgpu`/Vello vs `skia-safe`) drawing rounded cards + Tamil/Latin/emoji text on Windows and lock the winner in **`ADR-0009`**

## Blockers / Decisions Needed

- **Ready for Phase 0 coding kickoff.** Remaining open questions (O3 renderer spike, O6 mobile Python embedding, O7 hot-reload internals, O8 registry backend, O4 web strategy, O11 cloud sustainability) belong to Phase 0–6 spikes and RFCs.

## Verification Log

- `mkdocs build --strict`: verified clean after all Group A updates (exit code `0`, zero warnings).
