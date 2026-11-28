# `plans/`: adon Project Planning & Architecture Hub

This folder is the living planning and decision hub for building **adon**.
It sits alongside the hostable documentation site (`docs/`), formal design
proposals (`rfcs/`), and early explorations (`ideas/`).

## Directory map

| Path | Purpose |
| --- | --- |
| [STATUS.md](STATUS.md) | Current phase, completed milestones, active blockers, and next actions (updated every session) |
| [00-master-plan.md](00-master-plan.md) | Master platform blueprint: mission, locked decisions, principles, differentiators, strategy |
| [open-questions.md](open-questions.md) | Decision worksheet for open questions O1–O13 with options, trade-offs, and recommendations |
| [requirements.md](requirements.md) | Traceable functional (`FR-*`) and non-functional (`NFR-*`) requirements |
| [repo-structure.md](repo-structure.md) | Target monorepo layout, crate dependency rules, and private vs public boundaries |
| [test-strategy.md](test-strategy.md) | Test pyramid, per-layer test matrix, concurrency/perf gates, and CI plan |
| [risk-register.md](risk-register.md) | Known technical, platform, ecosystem, and operational risks with mitigations |
| [distribution-and-release-plan.md](distribution-and-release-plan.md) | Flutter-style SDK site installers, release channels (`stable`/`beta`/`nightly`), and lazy artifact cache |
| `phases/` | Gate-driven execution plans for Phases 0 through 7 |
| `checklists/` | Reusable checklists for Definition of Done, new components, PR review, release, and public launch |
| `decisions/` | Architecture Decision Records (ADRs) capturing locked technical choices |

## Tag legend

Every architectural statement in `plans/` carries one of three explicit tags:

- **`[LOCKED]`** — Confirmed by the owner; never alter silently without explicit approval and a superseding ADR.
- **`[PROPOSED]`** — Current recommended direction; open to challenge, refinement, or alternatives with trade-offs.
- **`[OPEN]`** — Undecided; tracked in [open-questions.md](open-questions.md) with 2–3 concrete options before implementation.

## Session workflow

1. Start every session by reading [STATUS.md](STATUS.md) and [00-master-plan.md](00-master-plan.md).
2. When an open question is decided, update [open-questions.md](open-questions.md), record a short ADR in `decisions/`, and update any affected RFC or doc page.
3. End every session by updating [STATUS.md](STATUS.md) with what changed, what was verified, and what comes next.
