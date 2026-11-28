# Contributing to adon

Thank you for helping build adon. This guide explains how the project works,
how to propose changes, and what to expect from review.

## Ways to contribute

You do not need to write Rust to help.

| You like to... | Start here |
| --- | --- |
| Improve docs | Edit `docs/`, test with `mkdocs build --strict`, then open a PR |
| Share a rough idea | Add a file to [`ideas/`](ideas/README.md) |
| Suggest or debate design | Open or comment on an RFC in [`rfcs/`](rfcs/README.md) |
| Design components or themes | Review `ideas/` and UI/UX specs in `docs/` |
| Fix a bug or build core | Look for issues labelled `good first issue` or `help wanted` once coding starts |
| Triage issues | See `docs/maintainers/triage.md` |

## Ground rules

1. Be kind and respectful.
2. Discuss before you build anything large. Open an issue or RFC first so nobody wastes weeks.
3. Keep pull requests small and focused: one change, one PR.
4. Every behaviour change needs a test. Every public change needs docs.
5. Security problems are reported privately. See [SECURITY.md](SECURITY.md).

## Architecture rules that every change must respect

These seven invariants keep adon fast, predictable, and safe. Reviews check them first.

1. **Python never draws and never sits in the frame loop.** Layout, painting,
   scrolling and animation live in the Rust engine.
2. **The Python and Rust sides talk only through messages** (small patches and
   events), never shared mutable state.
3. **One job per file kind.** `.adon` has structure only, `.py` has logic,
   `.adon.css` has style, `adon.toml` has setup. No `<script>` or `<style>` in `.adon`.
4. **Nothing blocks the Python event loop.** Blocking calls go through
   `run_in_thread`.
5. **Everything extensible is a package** that declares its permissions.
6. **Secure by default.** New capabilities must be declared in `adon.toml` and
   denied until declared.
7. **No `unsafe` Rust** outside dedicated FFI/platform glue modules, and each use
   needs a `// SAFETY:` comment reviewed by a maintainer.

## Target repository layout

```text
plans/              master plan, requirements, open questions, ADRs, phase plans
docs/               hostable MkDocs Material documentation site source
rfcs/               accepted and proposed design RFCs
ideas/              informal early ideas
crates/             (planned) Rust compiler, engine, runtime bridge, CLI, LSP, WASM host
python/adon/        (planned) Python runtime and public API
platforms/          (planned) adon-go (Android/iOS), android, ios, desktop, web
examples/           (planned) example apps validated by `adon check`
.github/            CI (incl. macos-latest iOS CI), docs deployment, issue/PR templates
```

## Making a change

1. **Find or open an issue** and say you are working on it.
2. **Fork** the repository and create a branch from `main`:
   `feat/short-name`, `fix/short-name`, `docs/short-name`, `chore/short-name`.
3. **Write the change with tests** (for docs changes, verify `mkdocs build --strict`).
4. **Commit** with [Conventional Commits](https://www.conventionalcommits.org):
   `feat(compiler): reject script tags`, `docs(routing): clarify guard redirects`.
   Sign off every commit (`git commit -s`) to certify the
   [Developer Certificate of Origin](https://developercertificate.org). There is
   no CLA.
5. **Open a pull request** linking the issue (`Closes #123`).
6. **Respond to review.** Maintainers squash on merge.

### Pull request checklist

- [ ] The PR does one thing and the title follows Conventional Commits
- [ ] Tests added or updated (or `mkdocs build --strict` verified for docs)
- [ ] Public API, CLI or file-format changes are documented in `docs/`
- [ ] `CHANGELOG.md` has an entry under `Unreleased` for user-visible changes
- [ ] New permissions, network access or `unsafe` are called out in the PR text
- [ ] Performance-sensitive code includes a benchmark or measured impact note
- [ ] Commits are signed off (`git commit -s`)

## Review process

- A maintainer aims to respond to new PRs within **3 working days**.
- We value kind, specific, actionable review comments. Prefix optional
  suggestions with `nit:`.

## RFCs for big changes

Open an RFC when a change affects any of these:

- `.adon` markup or `.adon.css` syntax
- the public Python API (`adon.*`)
- the Python and Rust message protocol
- the package manifest, registry protocol or permission model
- routing behaviour, CLI commands, or the security model

Copy `rfcs/0000-template.md` to `rfcs/0000-my-idea.md`, fill it in, and open a
PR. Discussion happens on the PR. See [rfcs/README.md](rfcs/README.md).

## The ideas folder

Not every idea is ready for an RFC, and that is fine. Add a short Markdown file
to [`ideas/`](ideas/README.md) using the template there. Maintainers review the
folder monthly and promote promising ideas to issues or RFCs.

## Security

Please do not open public issues for vulnerabilities. Follow
[SECURITY.md](SECURITY.md).

## Recognition

Every release lists contributors in the changelog. Sustained contributors are
invited to become reviewers and maintainers; see [GOVERNANCE.md](GOVERNANCE.md).
