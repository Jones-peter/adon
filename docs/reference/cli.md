# CLI reference

The `adon` command-line tool (implemented in `crates/adon-cli`) is the single
entry point for creating, checking, running, testing, auditing, and building apps.

!!! note "Roadmap availability"
    `new`, `check`, and `doctor` are Phase 0 deliverables; `run` arrives in
    Phase 2; `android` + `adon Go` in Phase 3; `ios --cloud` + iOS `adon Go` in
    Phase 4; `add/publish`, `test`, `perf`, `audit`, `fmt`, and `mcp` in Phase 5;
    and standalone `desktop`/`web` targets in Phase 6. Every command supports
    `--help` and `--json`.

## Command overview

| Command | Phase | Purpose |
| --- | --- | --- |
| `adon new <name>` | Phase 0 | Scaffold a new 4-file app project (optional `--template`) |
| `adon check [path]` | Phase 0 | Parse and validate `.adon`, `.adon.css`, `adon.toml`, and screen pairings (`< 200 ms` target for 200 files) |
| `adon doctor [--fix]` | Phase 0+ | Flutter-style check of SDK cache, Python, Android/iOS toolchains, and mobile wheel compatibility with `adon Go` |
| `adon channel [name]` | Phase 5 | View or switch SDK release channel (`stable`, `beta`, `nightly`) |
| `adon upgrade` | Phase 5 | Atomically download, `SHA-256`-verify, and upgrade the prebuilt SDK bundle |
| `adon run` | Phase 2–4 | Start dev server with QR code for **`adon Go` (Android & iOS)**, sub-second state-preserving hot reload, and interactive keyboard menu |
| `adon build <target>` | Phase 3–6 | Build release bundles for `android`, `ios` (incl. `--cloud` via macOS CI), `desktop`, or `web` |
| `adon add / remove / update` | Phase 5 | Install or update packages and verify `adon.lock` hashes & permissions |
| `adon package new / publish` | Phase 5 | Create and publish a signed package to the registry |
| `adon fmt` | Phase 5 | Canonical formatting for `.adon` and `.adon.css` |
| `adon test [--a11y]` | Phase 5 | Run Python, screen, and accessibility semantic checks |
| `adon perf` | Phase 5 | Run frame-time, patch-latency, and cold-start benchmarks against CI baselines |
| `adon audit` | Phase 5 | Check lockfile hashes, advisories, declared permissions, and secret hygiene |
| `adon mcp` | Phase 5 | Start Model Context Protocol server exposing project diagnostics, component catalog, and live previews |

## Interactive `adon run` keyboard shortcuts

When running `adon run`, the terminal provides a quick single-key control bar:

| Key | Action | Key | Action |
| --- | --- | --- | --- |
| `a` | Connect / launch Android (`adon Go`) | `R` | Full state reset + reload |
| `i` | Pair iOS (`adon Go` QR / TestFlight) | `m` | Toggle in-app dev menu |
| `d` | Launch local desktop dev harness | `l` | Stream filtered logs |
| `p` | Multi-size preview (phone/tablet/desktop) | `t` | Run tests |
| `r` | Hot reload | `s` | Run security `audit` |
| `q` | Quit dev server | | |
