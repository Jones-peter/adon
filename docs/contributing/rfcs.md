# RFC process

Major changes to public contracts go through an **RFC (Request for Comments)**
in the `rfcs/` folder so design trade-offs are debated openly before code lands.

## When an RFC is required

- `.adon` markup or adon CSS syntax changes
- Public Python API (`adon.*`) additions or breaking changes
- Python↔Rust message protocol changes
- Package manifest (`adon-package.toml`), registry API, or provider interfaces
- File-based routing rules, CLI top-level commands, or security/permission semantics

## Workflow

1. Optionally start informally in `ideas/` or Discussions.
2. Copy `rfcs/0000-template.md` and open a PR titled `rfc: short-name`.
3. Public comment period lasts at least **10 days**.
4. Maintainers record consensus (**accepted**, **rejected**, or **postponed**).
5. Accepted RFCs receive a tracking checklist issue.

## Current RFCs

| RFC | Title | Status |
| --- | --- | --- |
| **0001** | The four-file app model | Accepted |
| **0002** | Concurrency model: Python loop thread and engine threads | Accepted |
| **0003** | Package manifest and provider interfaces | Draft |
