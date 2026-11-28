# Governance

adon is an open-source project run in public. This document describes how
decisions are made and how contributors grow into maintainers.

## Roles

| Role | What they do | How to get it |
| --- | --- | --- |
| **Contributor** | Anyone who opens an issue, PR, idea or review | Just start |
| **Triager** | Labels and answers issues, closes duplicates; no merge rights | Ask after helpful issue interactions |
| **Reviewer** | Reviews PRs in an area and may approve them | Sustained quality contributions in that area, nominated by a maintainer |
| **Maintainer** | Merges PRs, cuts releases, owns areas | Nominated by a maintainer, approved by maintainer consensus |
| **Project lead** | Final say when maintainers cannot agree, sets direction, holds release keys | Founder initially; see [Succession](#succession) |

Current maintainers are listed in [MAINTAINERS.md](MAINTAINERS.md).

## Decision making

1. **Small changes** (bug fixes, docs, refactors): one maintainer approval.
2. **Normal features:** discussed in an issue, approved by two maintainers (once the maintainer team grows beyond the founder).
3. **Big changes** (see the RFC list in [CONTRIBUTING.md](CONTRIBUTING.md)): need an accepted RFC.
   - An RFC is open for comment for at least **10 days**.
   - Maintainers aim for **consensus**. If consensus is not reached after discussion, maintainers vote and a simple majority decides; the project lead breaks ties.
   - Accepted RFCs are merged into `rfcs/` and tracked by an issue.
4. **Security fixes** may be developed privately and merged without public discussion, then disclosed responsibly.

## API stability

- Before 1.0: minor versions (`0.x`) may break APIs. Breaking changes need an RFC or a changelog migration note.
- From 1.0: strict Semantic Versioning. Deprecations last at least two minor releases before removal.
- The package manifest format, provider interfaces (auth, data, storage) and the permission model are treated as **public contracts** from the first public release because third-party packages depend on them.

## Becoming a maintainer

Maintainers look for a track record of merged work, helpful and kind reviews,
sound judgement on trade-offs, and care for the seven architecture invariants. A
maintainer opens a private nomination; existing maintainers discuss for 7 days;
absence of objection means approval.

Maintainers inactive for 6 months move to **Emeritus** with thanks and are
welcome back at any time.

## Money and trademarks

If the project receives funding, it is held transparently (for example through
a fiscal host) and spending decisions follow this governance process. Official
names and logos identify official releases; forks should use another name.

## Succession

If the project lead steps down or is unreachable for 90 days, maintainers elect
a new lead by majority vote. Release keys and registry credentials are held by
at least two maintainers once the team scales so the project never depends on one
person.

## Changing this document

By pull request, approved by a majority of maintainers after at least 10 days
of discussion.
