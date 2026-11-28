- RFC: 0001
- Title: The four-file app model
- Author: Jones Peter
- Status: accepted
- Created: 2026-11-28
- Supersedes: none

# Summary

An adon app consists of four kinds of file only: `.py` for logic, `.adon` for
layout, `.adon.css` for style (locked via `ADR-0004`), and `adon.toml` for
setup. Each has exactly one job. A screen is a `.adon` file paired by filename
with a `.py` file inside `screens/`.

# Motivation

Android Studio separates layout (XML) from behaviour (Java or Kotlin), and
developers find that separation easy to learn, review, and tool. Single-file
components that mix markup, script, and style complicate visual designers,
static checks, and server-driven UI, and encourage placing business logic inside
templates.

# Guide-level explanation

```text
screens/login.adon        structure only
screens/login.py          class Login(Screen) with handlers
styles/global.adon.css    look and design tokens
adon.toml                 packages, permissions, network allow-list, build targets
```

Markup connects to Python in three clear ways: `id='email'` becomes
`self.ui.email`, `on_tap='sign_in'` invokes `self.sign_in()`, and `{error}`
reads `self.error`. `<script>` and `<style>` tags in `.adon` are compile errors.

# Reference-level explanation

- Pairing is by filename inside `screens/` (and optionally `components/` when a component needs Python behaviour).
- Bindings accept identifiers, attribute lookups, and simple expressions only — parsed by the compiler, never `eval`'d as Python.
- Routes derive from the folder structure of `screens/`.
- The compiler generates `.pyi` typing stubs from widget `id` attributes and route definitions so editors provide full autocomplete for `self.ui.*` and `routes.*`.
- Style files use `.adon.css` so IDEs and linters recognize adon's `$token` and `@android`/`@ios`/`@dark` dialect cleanly (`ADR-0004`).

# Drawbacks

Two files per screen instead of one. Small purely visual components would feel
heavy with two files, so components without logic require only the `.adon` file.

# Alternatives

Svelte or Vue single-file components. Rejected due to logic leakage into markup,
harder static analysis, and loss of strict structure/logic separation.

# Prior art

Android XML layouts + ViewBinding, SwiftUI previews, Expo Router / Next.js
file-based routing.

# Unresolved questions

- None (`.adon.css` style extension settled in `ADR-0004`).

# Implementation plan

- Phase 0: `.adon` + `.adon.css` parser, `<script>`/`<style>` rejection, unknown-component diagnostics, id extraction.
- Phase 2: Full binding expression checker, `.pyi` stub generation, screen pairing, file-based routing.
