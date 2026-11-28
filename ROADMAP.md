# Roadmap

Each phase ends at a **gate**: a working, demonstrable result that proves the
phase before the next one starts. Dates are intentionally absent; gates matter
more than dates. Rollout is **mobile-first**: Android → iOS (+ `adon Go` via
macOS CI) → Packages/Security/Tooling → Windows/Desktop → Web.

| Phase | Deliverable | Gate | Status |
| --- | --- | --- | --- |
| [Phase 0: Foundation](plans/phases/phase-0-foundation.md) | Planning, docs site, CI, ADRs, **renderer spike (`wgpu`/Vello vs Skia)** on local Windows harness, initial compiler/layout/engine-thread/CLI/Python skeletons | CI green on Linux, macOS and Windows; both renderers draw rounded rects + Tamil/Latin text; `ADR-0009` decided | In progress (Planning, Docs & Decisions complete) |
| [Phase 1: Core proof](plans/phases/phase-1-core-proof.md) | Local dev harness GPU rendering of compiled `.adon` + `.adon.css`, retained scene, incremental layout, live Python↔Rust bridge | Counter app stays smooth (0 dropped frames) while Python handles heavy/async events | Planned |
| [Phase 2: Language, mobile UI & `adon run`](plans/phases/phase-2-language-and-cli.md) | Full `.adon` + `.adon.css` compilers, `.pyi` stubs, ~20 mobile-first components, file routing, `adon run` QR dev server | Three-screen mobile app built from only the four file kinds; QR bundle stream ready | Planned |
| [Phase 3: Android + `adon Go`](plans/phases/phase-3-android.md) | Embedded CPython, Kotlin shell, offline local DB + sync, `adon build android`, **`adon Go` Android APK** | Real app runs offline on an Android phone + scans QR from Windows `adon run` via `adon Go` | Planned |
| [Phase 4: iOS + `adon Go` (macOS CI)](plans/phases/phase-4-ios-and-adon-go.md) | `macos-latest` CI builds, Swift `CAMetalLayer`, **`adon Go` iOS (TestFlight)**, `adon build ios --cloud`, Universal Links | Real iPhone hot-reloads via `adon Go` QR scan from Windows (zero MacBook) + CI simulator smoke tests green | Planned |
| [Phase 5: Packages, security & tooling](plans/phases/phase-5-packages-security-tooling.md) | `adon-package.toml`, SHA-256 lockfile, registry, stable provider contracts, official packs, runtime permissions, WASM sandbox, `adon test/perf/audit`, LSP, VS Code, `adon mcp` | Outside dev publishes a package; undeclared permission/network blocked; LSP & `adon mcp` green | Planned |
| [Phase 6: Windows/Desktop, then Web](plans/phases/phase-6-desktop-and-web.md) | First-class Windows/macOS/Linux Desktop product (menus, trays, installers), followed by Web (`wasm32` + O4 Python strategy) | Same showcase app runs first-class on Android, iOS, Windows/Desktop, and Web | Planned |
| [Phase 7: Launch](plans/phases/phase-7-launch.md) | Visual designer, browser playground (`play.adon.dev`), 6+ templates, 3+ showcase apps, public benchmarks, localized docs, v0.1 release | All items in [public-launch checklist](plans/checklists/public-launch.md) complete | Planned |

## Locked & open decisions

- **Locked in Group A (`2026-11-28`):** Name `adon` (`O1` — PyPI/crates.io checked clear), Dual `MIT OR Apache-2.0` (`O2`), `.adon.css` (`O5`), Top-3 headline strengths (`O9`), Strict opt-in telemetry (`O10`), Mobile-first + `adon Go` Mac-less rollout (`O12`), Core `adon mcp` + optional `adon-gen` (`O13`).
- **Remaining spikes & RFCs:** See [plans/open-questions.md](plans/open-questions.md) (`O3` renderer spike, `O6` mobile Python embedding, `O7` hot-reload internals, `O8` registry backend, `O4` web strategy, `O11` cloud build sustainability).
