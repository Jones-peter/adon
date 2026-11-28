# Roadmap: phases & exit gates

Each phase ends at an objective **exit gate**—a working, measurable result
that proves the foundation before the next phase starts. Rollout follows a
**mobile-first order (`ADR-0005`)**: Android → iOS (+ `adon Go` via macOS CI) →
Packages/Security/Tooling → Windows/Desktop → Web.

| Phase | Deliverable | Exit Gate | Status |
| --- | --- | --- | --- |
| **0 · Foundation** | Planning hub, hostable docs, CI across 3 OSes, ADRs, **renderer spike (`wgpu`/Vello vs Skia)** on local Windows harness, initial compiler/layout/engine-thread/CLI/Python skeletons | CI green; both renderers draw rounded rects + Tamil/Latin text; `ADR-0009` decided | In progress (Planning, Docs & Decisions complete) |
| **1 · Core proof** | Local dev harness GPU rendering of compiled `.adon` + `.adon.css`, retained scene, incremental `taffy` layout, live patch/event bridge | Counter app renders smoothly with **0 dropped frames** while Python handles heavy/async events | Planned |
| **2 · Language, mobile UI & `adon run`** | Complete `.adon` + `.adon.css` compilers, `.pyi` stubs, ~20 accessible mobile-first components, file-based routing, `adon run` QR dev server | Three-screen mobile app built strictly from the 4 file kinds; QR bundle stream ready *(candidate public pre-alpha)* | Planned |
| **3 · Android + `adon Go`** | Embedded CPython, Kotlin `SurfaceView` shell, `adon build android`, offline storage + sync, **`adon Go` Android APK** | Real multi-screen app runs offline on an Android phone + scans QR from Windows `adon run` via `adon Go` | Planned |
| **4 · iOS + `adon Go` (macOS CI)** | `macos-latest` CI builds, Swift `CAMetalLayer`, **`adon Go` iOS (TestFlight)**, `adon build ios --cloud`, Universal Links | Real iPhone hot-reloads via `adon Go` QR scan from Windows (zero MacBook) + CI simulator smoke tests pass | Planned |
| **5 · Packages, security & tooling** | `adon-package.toml`, SHA-256 lockfile, registry, stable provider contracts, official packs, runtime permissions, WASM sandbox, `adon test --a11y`, `adon perf`, `adon audit`, LSP, VS Code, `adon mcp` | Outside dev publishes a package; undeclared permission/network access blocked; LSP & `adon mcp` green | Planned |
| **6 · Windows/Desktop, then Web** | First-class Windows/macOS/Linux Desktop apps (menus, trays, installers), followed by Web (`wasm32` + O4 Python strategy) | Same showcase app runs first-class on Android, iOS, Windows/Desktop, and Web | Planned |
| **7 · Public v0.1 launch** | Two-way visual designer, browser playground (`play.adon.dev`), 6+ templates, 3+ showcase apps, public benchmarks, localized docs | Full public launch checklist complete | Planned |

Detailed task checklists for every phase live in `plans/phases/` in the repository.
