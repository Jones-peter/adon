# Requirements Specification

Traceable functional (`FR-*`) and non-functional (`NFR-*`) requirements derived
from the Master Plan. Phase assignments follow the mobile-first rollout
(`ADR-0005`: Android → iOS + `adon Go` → Packages/Security/Tooling → Desktop → Web).

---

## Functional Requirements (`FR`)

### 1. Four-File Model, Compiler & Language
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-001 | Enforce strict four-file model: `.adon` (layout), `.py` (logic), `.adon.css` (style), `adon.toml` (config) | Phase 0–2 | Compiler unit & CLI `check` tests |
| FR-002 | Reject `<script>` and `<style>` tags inside `.adon` files with explicit line/column error and fix hint | Phase 0 | Compiler negative tests + diagnostic snapshots |
| FR-003 | Parse `.adon` markup into an AST with source spans and suggest close matches ("did you mean") for unknown components | Phase 0 | Compiler table tests |
| FR-004 | Parse `.adon.css` (`:root` `$tokens`, selectors, `:pressed/:hover/:focused/:disabled`, `@media`, `@dark`, `@ios`, `@android`, `@web`) and reject floats / `!important` | Phase 0–2 | CSS parser unit & diagnostic tests |
| FR-005 | Parse binding expressions (`{name}`, `{user.name}`, simple conditions) safely without executing Python `eval`/`exec` | Phase 2 | Expression parser tests + fuzzing |
| FR-006 | Emit compiled binary layout tree + style table from `.adon` and `.adon.css` | Phase 1–2 | Binary round-trip & golden tests |
| FR-007 | Generate `.pyi` typing stubs for `self.ui.<id>`, component `props`, and `routes.*` | Phase 2 | Stub generator snapshot tests + `mypy` check |

### 2. Rust Engine, Rendering, Text & Accessibility
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-008 | Run retained scene graph and incremental `taffy` flexbox/grid layout on dedicated Rust engine thread | Phase 0–1 | Layout table tests & engine thread shutdown tests |
| FR-009 | Render compiled UI trees via GPU backend (chosen in Phase 0 renderer spike `ADR-0009`) | Phase 1 | Local harness + golden screenshot diffs |
| FR-010 | Shape and render complex scripts (Tamil, Devanagari, Arabic RTL, emoji, font fallback) with glyph caching | Phase 1 | Complex-script shaping & golden rendering tests |
| FR-011 | Expose semantic tree via AccessKit (roles, labels, states, keyboard focus order) | Phase 2 | Semantics tree inspection & `adon test --a11y` |
| FR-012 | Execute spring animations, damage-region redraw, scroll physics, and gesture recognition inside Rust engine | Phase 1–2 | Frame trace & gesture simulation tests |
| FR-013 | Support ~20 built-in adaptive, token-styled mobile-first components (`Screen`, `Column`, `Row`, `Split`, `Text`, `Button`, `TextField`, `PasswordField`, `SearchField`, `Card`, `List`, `Image`, `Switch`, `Checkbox`, `Dialog`, `Sheet`, `Tabs`, `Stack`, `Drawer`, `EmptyState`) | Phase 2 | Component checklist + golden images (light/dark/HC) |

### 3. Python Runtime & Concurrency
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-014 | Provide reactive primitives (`state`, `computed`, `effect`, `batch`) and reactive `list`/`dict` containers safe across threads | Phase 0 | Multi-writer race & dependency cleanup tests |
| FR-015 | Provide `@action` decorator with `.running`, `.error`, `once`, `retry` (exponential backoff), async `debounce`, and `reraise` | Phase 0 | Sync/async/retry/debounce pytest suite |
| FR-016 | Provide `AppLoop` dedicated asyncio thread and `run_in_thread` helper without blocking UI or event loop | Phase 0 | Non-blocking worker & concurrent submit tests |
| FR-017 | Provide `Screen`, `@store(persist=...)`, and `adon.testing.mount` for headless screen tests | Phase 0–3 | Headless screen unit tests |
| FR-018 | Bridge Python runtime and Rust engine strictly via owned patch/event messages (`adon._adon`) | Phase 1 | PyO3 bridge integration & leak tests |
| FR-019 | Provide `resource()` cached async data helper and offline-first local DB + request sync queue | Phase 3 | Offline queue, retry & conflict hook tests |

### 4. Routing
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-020 | Derive route table automatically from `screens/` (`index.adon`, `[id].adon`, `(group)/`, `[...rest].adon`, `_layout.adon`, `_error.adon`) | Phase 2 | Route resolution table tests & URL fuzzing |
| FR-021 | Preserve per-tab navigation stacks and scroll positions; handle Android back and iOS swipe-back automatically | Phase 2–4 | Router stack state & back-intercept tests |
| FR-022 | Support typed route parameters, layout `guard()` redirects, and deep/universal link association generation from `adon.toml` | Phase 2–4 | Guard security tests (blocked route cannot render) |

### 5. CLI, `adon Go` Companion App & Tooling
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-023 | Provide `adon new`, `adon check`, and `adon doctor` (`--fix`, `--json`) | Phase 0–2 | CLI integration tests in temp dirs |
| FR-024 | Provide `adon run` dev server with QR pairing, LAN/tunnel stream, keyboard menu, multi-size preview, and sub-second state-preserving hot reload + error overlay | Phase 2–3 | End-to-end hot-reload timing & state test |
| FR-025 | Ship **`adon Go`** companion app (Android APK in Phase 3; iOS via macOS CI + TestFlight in Phase 4) for Mac-less live mobile testing via QR scan | Phase 3–4 | Real Android & iOS QR live-reload smoke tests |
| FR-026 | Provide `adon build <target>` (`android`, `ios` incl. `--cloud` via macOS CI, `desktop`, `web`) | Phase 3–6 | CI build pipelines per target |
| FR-027 | Provide `adon test` (with `--a11y`), `adon perf`, `adon audit`, and `adon fmt` | Phase 5 | CLI command tests & CI integration |
| FR-028 | Provide Rust language server (`adon-lsp`) and VS Code extension (diagnostics, `.adon.css` support, autocomplete, go-to-handler) | Phase 5 | LSP protocol integration tests |
| FR-029 | Publish `llms.txt`, JSON schemas (`.adon`, `.adon.css`, `adon.toml`, props), and `adon mcp` server in core CLI (optional `adon-gen` package per `ADR-0006`) | Phase 2 / 5 | Schema validation & MCP tool tests |

### 6. Packages, Providers, Security & Targets
| ID | Requirement | Target Phase | Verification |
| --- | --- | --- | --- |
| FR-030 | Support `adon-package.toml`, SHA-256 lockfile, and `adon add/remove/update/search/publish` | Phase 5 | Dependency resolver & tamper-rejection tests |
| FR-031 | Define and stabilize core provider protocols (`AuthProvider`, `DataAdapter`, `StorageProvider`, `PushProvider`, `PaymentProvider`) | Phase 5 | Published provider contract test suite |
| FR-032 | Enforce declared permissions & network host allow-lists in `adon.toml` at runtime for app and packages | Phase 5 | Negative tests asserting undeclared access raises/denies |
| FR-033 | Run untrusted third-party native plugin code inside a WASM (`wasmtime`) sandbox | Phase 5 | Sandbox escape attempt test suite |
| FR-034 | Ship Android, iOS (`macos-latest` CI), first-class Windows/Desktop, and Web shells plus visual designer & online playground | Phase 3–7 | Device/CI smoke tests & launch gate |
| FR-035 | Formal hybrid component contract (`native` \| `custom` \| `adaptive`) with MAUI-style swappable native handlers without altering `.adon`/`.py` public APIs | Phase 2 | Hybrid contract & custom-handler override tests |
| FR-036 | Unified hybrid composition across `native` and `custom` nodes (focus/keyboard traversal, IME/autofill, z-order clipping, gesture arbitration, unified `AccessKit` + OS accessibility) | Phase 2–4 | Hybrid focus, IME, z-order & `--a11y` tests |
| FR-037 | Typed multi-platform package compatibility metadata (`pure-python`, `rust`, `android-native`, `ios-native`, `desktop-native`, `web-wasm`, `multi-platform` with arch/min-OS/runtime floor) | Phase 5 | Package compatibility check & `adon add`/`doctor` rejection tests |
| FR-038 | Selective platform escape hatches and gradual embedding of individual adon screens inside existing native Android/iOS apps | Phase 3–4 | Native host embedding smoke tests |
| FR-039 | Flutter-style official site SDK distribution (`adon.dev/install` one-line installers + offline archives), `stable`/`beta`/`nightly` channels, `adon channel`/`upgrade`/`doctor`, and lazy-cached engine artifacts (zero Rust required for app devs) | Phase 5–7 | Clean-machine SDK install & upgrade rollback tests |
| FR-040 | Full desktop-native OS capabilities (menus, context menus, multi-window, multi-monitor, drag-and-drop, native file dialogs, global/local shortcuts, clipboard, system tray) | Phase 6 | Desktop multi-window & OS integration smoke tests |

---

## Non-Functional Requirements (`NFR`)

| ID | Category | Requirement (Targets Marked Until Measured) | Target Phase | Verification |
| --- | --- | --- | --- | --- |
| NFR-001 | Frame Performance | Target < 8 ms engine frame work (120 Hz capable) on mid-range mobile devices *(target to measure)* | Phase 1–4 | `adon perf` frame traces |
| NFR-002 | Isolation | Zero dropped frames in the counter benchmark while Python executes CPU/IO-busy handlers | Phase 1 | `counter-busy-python` benchmark |
| NFR-003 | Patch Latency | Target < 2 ms Python-to-engine latency for small UI patches *(target to measure)* | Phase 1 | Microbenchmark in CI |
| NFR-004 | Cold Start | Target ~1 s to first frame on mid-range mobile hardware *(target to measure)* | Phase 3–4 | Cold-start device trace |
| NFR-005 | Compiler Speed | `adon check` processes 200 files in < 200 ms; parser scales linearly $O(n)$ | Phase 2 | 10k-line parser benchmark |
| NFR-006 | Regression Gate | Tracked benchmarks fail CI on > 10% regression unless accepted via ADR | Phase 5 | `adon perf` baseline diff |
| NFR-007 | Memory Safety | `#![forbid(unsafe_code)]` in compiler, core engine, and CLI; FFI/glue `unsafe` requires `// SAFETY:` | Phase 0+ | Crate lints + PR review |
| NFR-008 | Security Default | Denied-by-default permissions & network hosts; no `eval`/`exec` on bindings or server-driven UI; App Store 3.3.2 compliance for standalone iOS builds | Phase 0–5 | Security test suite & fuzzing |
| NFR-009 | Supply Chain | Lockfile pins exact versions + SHA-256 hashes; `cargo deny` & `pip-audit` clean; signed packages | Phase 5 | `cargo deny`, `adon audit`, hash-mismatch tests |
| NFR-010 | Secret Hygiene | Mobile bundles never contain DB credentials; `.env` & signing keys never committed | Phase 0+ | Pre-commit `detect-private-key` + audit |
| NFR-011 | Accessibility | Minimum 44×44 logical px touch targets (48 on Android), screen-reader semantics, reduced motion | Phase 2 | Component checklist + `adon test --a11y` |
| NFR-012 | i18n & Scripts | Accurate shaping for Tamil, Devanagari, Arabic (RTL), and emoji; Unicode/space path safety on Windows/macOS/Linux | Phase 1+ | Shaping golden tests + cross-OS CI |
| NFR-013 | Cross-Platform CI | Linux, macOS (incl. iOS simulator/builds), and Windows Rust CI; Python 3.11–3.14 (+ `3.14t` free-threaded when ready) | Phase 0+ | GitHub Actions matrix |
| NFR-014 | Diagnostics Quality | Actionable error messages with file, line, column, human summary, and fix suggestion | Phase 0+ | Diagnostic snapshot tests |
| NFR-015 | Runtime Telemetry | Measure & track in release mode: Python startup, memory usage, Python↔Rust call/event overhead, async task & worker throughput, binary size, and mobile battery impact | Phase 1–4 | Release-mode `adon perf` suite |
