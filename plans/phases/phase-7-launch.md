# Phase 7: Visual Designer, Playground, Showcases & Public v0.1 Launch

## Goal

Polish the end-to-end developer onboarding experience, launch interactive tooling
and proof points (two-way visual designer, browser playground, templates,
showcase apps, honest public benchmarks), localize docs, and complete every
item on the public launch checklist for **adon v0.1**.

## Exit Gate

Every item in [`../checklists/public-launch.md`](../checklists/public-launch.md)
is verified and checked off, with zero unverified claims and zero `REPLACE_ME`
placeholders remaining.

## Prerequisites

- Phase 6 exit gate passed.
- Complete **O1** formal trademark clearance, confirm **O10** public telemetry docs (if opt-in enabled), and **O11** sustainability/cloud hosting plan.

## Workstreams & Tasks

### 7.1 Two-Way Visual Designer
- [ ] Build lossless `.adon` ↔ visual canvas editor (hosted in VS Code extension or standalone desktop shell) leveraging `adon-compiler` AST spans and mock preview bindings.

### 7.2 Browser Playground (`play.adon.dev`)
- [ ] Launch zero-install web playground letting developers edit `.adon`, `.py`, and `.adon.css` side-by-side and share live URLs.

### 7.3 Starter Templates & Real Showcase Apps (`templates/`, `examples/`)
- [ ] Ship **6+ templates**: `login`, `onboarding`, `dashboard`, `chat`, `store`, `settings` (each runnable in one command and tested via `adon Go`).
- [ ] Build **3+ complete open-source showcase apps** demonstrating offline sync, shared backend models (e.g., JsWeb/FastAPI), Tamil/Indic/RTL UI, and official provider packages.

### 7.4 Honest Public Benchmarks (`benchmarks/`)
- [ ] Publish fully reproducible benchmark repository & methodology comparing adon against Flutter and React Native on cold start, frame pacing (`counter-busy-python`, `list-10k`), RAM, and release app size — reporting losses honestly alongside wins.

### 7.5 Documentation, Localization & Launch Polish
- [ ] Expand docs site with interactive component gallery, "Build X in Y minutes" tutorials, honest **Known Limitations** page, and community translations (starting with Tamil, Hindi, Spanish, Portuguese).
- [ ] Produce 60-second state-preserving `adon Go` hot-reload demo video/GIF and verify <= 5-minute time-to-first-screen onboarding on a clean machine.
- [ ] Complete security review, legal trademark clearance, signing keys, Flutter-style site installers (`install.ps1`, `install.sh`, `.zip`/`.tar.xz`, signed `releases.json` channels), and release train (`v0.1.0`).

## Requirements Covered

- `FR-034`, plus full end-to-end validation of `FR-001`..`FR-034` and `NFR-001`..`NFR-014`.

## Verification Criteria

- Clean-machine CI/manual timing confirms <= 5-minute time-to-first-app onboarding.
- All launch checklist items audited and signed off by maintainers.
