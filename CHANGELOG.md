# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Added
- **Dual License:** Applied `MIT OR Apache-2.0` via `LICENSE-MIT` and `LICENSE-APACHE` (`ADR-0004`).
- **Locked Architecture Decisions (`ADR-0004`–`ADR-0008`):**
  - Standardized `.adon.css` extension for adon's styling dialect (`ADR-0004`).
  - Adopted mobile-first rollout (**Android → iOS + `adon Go` via `macos-latest` CI → Packages/Security/Tooling → Windows/Desktop → Web**) enabling zero-MacBook QR testing on Android and iPhone via **`adon Go`** (`ADR-0005`).
  - Locked top-3 headline strengths, strict opt-in telemetry (`ADON_TELEMETRY=1`), and core `adon mcp` / optional `adon-gen` AI tooling split (`ADR-0006`).
  - Adopted formal **Hybrid Component Contract** (`native` | `custom` | `adaptive` + MAUI-style swappable native handlers + KMP-style platform escape hatches) (`ADR-0007`).
  - Adopted **Flutter-style Official Site SDK Distribution** (`adon.dev/install`, `stable`/`beta`/`nightly` channels, `adon channel`/`upgrade`/`doctor`, lazy artifact caching, zero Rust required for app devs) (`ADR-0008`).
- **Competitive Analysis:** Added `docs/research/competitor-analysis.md` covering Flutter, React Native (New Architecture), .NET MAUI, and Kotlin/Compose Multiplatform alongside concrete resolution requirements.
- `plans/`: Comprehensive project planning folder including master plan, open questions worksheet (`O1`–`O13`), traceable requirements (`FR-*` / `NFR-*`), target repo structure, test strategy, risk register, reusable checklists, ADRs (`ADR-0001`–`ADR-0006`), living `STATUS.md`, and detailed Phase 0–7 execution plans.
- `docs/` & `mkdocs.yml`: Hostable MkDocs Material documentation site covering guides, architecture & concurrency, `adon Go` Mac-less mobile workflow, rendering/text/security, package system & provider contracts, planned CLI/toml/components/Python references, Redoc Registry OpenAPI 3.1 draft, `llms.txt`, and hosting instructions.
- `.github/workflows/docs.yml`: GitHub Pages strict build and deploy workflow.
- `rfcs/`: RFC process, template, and initial RFCs (`0001-four-file-model`, `0002-concurrency-model`, `0003-package-manifest-and-providers`).
- `ideas/`: Lightweight proposal folder with template and initial ideas (`visual-designer`, `server-driven-ui`, `prompt-to-screen`, `time-travel-debugging`).
- Project community foundations: `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `MAINTAINERS.md`, `.gitignore`, `.editorconfig`, and `.gitattributes`.
