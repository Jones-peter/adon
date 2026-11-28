# Test & Quality Strategy

Every behaviour change ships with automated tests. No phase gate passes without
green verification across all targeted platforms.

---

## Test Pyramid

1. **Fast Unit & Property Tests (run in seconds on every edit)**
   - Rust `adon-compiler`: `.adon` + `.adon.css` parser valid/invalid tables, diagnostic snapshot tests (file/line/col/hint), `<script>`/`<style>` bans, `proptest` ensuring arbitrary bytes never panic.
   - Rust `adon-engine`: `taffy` flexbox layout tables, scene patch application, engine-thread command ordering & deterministic shutdown (`thread.rs`).
   - Python `python/tests`: reactive `state`, `computed`, `effect`, `batch`, `@action` (`once`, `retry`, `debounce`, `reraise`), `Screen`, `@store`, `AppLoop`, `run_in_thread`.
2. **Concurrency, Race & Fuzz Tests**
   - Multi-writer reactive tests (e.g., 8+ concurrent writer threads mutating shared signals + verifying exact convergence).
   - `AppLoop` non-blocking verification (blocking work in `run_in_thread` leaves event loop responsive).
   - `cargo fuzz` targets on `.adon` markup, `.adon.css`, `adon.toml`, `adon-package.toml`, and URL route parsing (Phase 2+).
3. **Visual, Text & Accessibility Golden Tests (Phase 1+)**
   - Headless/GPU golden image comparisons with platform-specific pixel tolerances across light, dark, and high-contrast themes.
   - Complex-script text shaping goldens: **Tamil**, **Devanagari**, **Arabic (RTL)**, mixed scripts, emoji, and font fallback.
   - `adon test --a11y`: verify semantic role, label, focus order, and minimum 44×44 / 48×48 touch targets.
4. **Integration, `adon Go` & Bridge Boundary Tests**
   - `adon._adon` bridge tests: patch coalescing, event delivery, shutdown without leaked threads or memory growth.
   - `adon run` ↔ **`adon Go`** dev-bundle protocol tests: QR payload validation, state-preserving reload, error overlay rendering, fallback on schema changes.
   - CLI end-to-end integration tests running `adon new`, `adon check`, `adon doctor` in fresh temp directories (including paths with spaces and Unicode on Windows/macOS/Linux).
   - Example apps (`examples/*`) must always pass `adon check`.
5. **Security, Package & Contract Tests (Phase 5)**
   - Lockfile SHA-256 hash mismatch rejection.
   - Permission & network allow-list violation tests asserting undeclared capabilities fail closed.
   - WASM sandbox escape test suite.
   - Published provider contract tests (`AuthProvider`, `DataAdapter`, etc.).
6. **Performance Regression Gates (Phase 1+)**
   - `counter-busy-python`: 0 dropped engine frames while Python burns CPU / async tasks.
   - `patch-storm`: 1,000 rapid state mutations coalesced cleanly per frame.
   - `layout-deep` & `list-10k` virtualized scroll benchmarks.
   - `adon check` speed on 200-file synthetic app (< 200 ms target) + 10k-line linear parse check.
   - CI fails if tracked metrics regress > 10% without an ADR exception.
7. **Documentation Gates (Active Now)**
   - `mkdocs build --strict` must pass with zero warnings or broken links on every docs PR.
   - Future CI step: execute Python and `.adon` snippets embedded in `docs/` so examples never rot.

---

## CI Matrix Plan

| Workflow | OS / Versions | Checks |
| --- | --- | --- |
| **Docs** *(active)* | Ubuntu, Python 3.12 | `mkdocs build --strict` + GitHub Pages deploy |
| **Rust** *(Phase 0 impl)* | Ubuntu, macOS, Windows (stable) | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `adon check` on examples |
| **Python** *(Phase 0 impl)* | Ubuntu (Python 3.11, 3.12, 3.13, 3.14; add `3.14t` free-threaded once ready) | `ruff check`, `ruff format --check`, `mypy --strict`, `pytest` |
| **Native Bridge** *(Phase 0 impl)* | Ubuntu, Python 3.12 | `maturin develop`, `python -c "from adon import _adon"` + bridge tests |
| **Security & DCO** *(Phase 0 impl)* | Ubuntu | `cargo deny check`, `pip-audit`, DCO `Signed-off-by` verification on PR commits |
| **Android Smoke** *(Phase 3+)* | Ubuntu Android Emulator (API floor) | Cold start, offline CRUD, `adon Go` bundle load, background/resume, back button |
| **iOS CI & `adon Go`** *(Phase 4+)* | **`macos-latest` GitHub Actions** (iOS Simulator) | Cross-compile `adon-engine` + CPython iOS, `CAMetalLayer` simulator smoke test, TestFlight `adon Go` build & `--cloud` pipeline |
