# RFCs: how big changes are designed

An RFC (Request for Comments) is a short design document discussed in a pull
request before big architectural or public-contract work is built. It exists so
that major decisions are made in the open with their reasoning preserved.

## When you need one

Open an RFC for changes to: `.adon` markup or adon CSS syntax, the public Python
API (`adon.*`), the Python and Rust message protocol, the package manifest,
registry or permission model, routing conventions, CLI commands, or the security
model. If unsure, ask in an issue first.

## How it works

1. **Idea.** Optionally start with a file in `ideas/` or a Discussion.
2. **Draft.** Copy `0000-template.md` to `rfcs/0000-short-name.md` and fill it in.
   Keep it focused and include concrete examples of syntax or API.
3. **Pull request.** Open a PR titled `rfc: short name`. The PR number becomes
   the RFC number when it merges.
4. **Discussion.** Stays open for at least **10 days** once public.
5. **Decision.** Maintainers decide by consensus (see `GOVERNANCE.md`). Outcomes
   are **accepted**, **rejected** (merged with status `rejected` so reasoning is
   preserved), or **postponed**.
6. **Tracking.** Accepted RFCs receive a tracking issue with an implementation checklist.
7. **Changes later.** Clarifications are normal PRs. Meaningful changes to an
   accepted design need a new RFC that supersedes it.

## Status values

`draft`, `in-discussion`, `accepted`, `implemented`, `rejected`, `postponed`,
`superseded`.

## Index

| RFC | Title | Status |
| --- | --- | --- |
| [0001](0001-four-file-model.md) | The four-file app model | accepted |
| [0002](0002-concurrency-model.md) | Concurrency model: Python loop thread and engine threads | accepted |
| [0003](0003-package-manifest-and-providers.md) | Package manifest and provider interfaces | draft |
