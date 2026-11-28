# Risk Register

Honest assessment of technical, ecosystem, and operational risks, reviewed at
every phase gate.

| ID | Risk | Likelihood | Impact | Owner | Mitigation & Trigger |
| --- | --- | --- | --- | --- | --- |
| R-01 | **Multi-year scope creep** before a usable release | High | Critical | Project Lead | Strict phase exit gates; locked top-3 headline strengths (`O9`); keep every slice small and shippable. |
| R-02 | **Mobile Python bundle size & cold start** (10–30 MB overhead, ~1s target) | High | High | Runtime + Mobile | Strip unused stdlib modules, ship `.pyc` bytecode, lazy-import screens, measure APK/IPA size and cold-start trace in Phase 3–4 CI on real mid-range devices. |
| R-03 | **No local MacBook + iOS constraints** (no JIT, no `fork`, Xcode required for `.ipa`, App Store 3.3.2 on downloaded code) | High | High | Mobile + CI | Run iOS builds/Simulator tests on GitHub Actions `macos-latest` CI; ship **`adon Go` (iOS TestFlight)** for instant Mac-less QR testing on physical iPhones; keep standalone `.ipa` builds strictly static `.pyc` via `adon build ios --cloud` for 3.3.2 compliance. |
| R-04 | **Native Python wheels (`numpy`, `pillow`, etc.)** lack Android/iOS ARM64 builds or aren't bundled in `adon Go` | Medium | High | CLI + Runtime | Maintain an explicit supported mobile wheel matrix; `adon doctor` and `adon run` warn clearly when an app imports native modules requiring a custom dev build instead of `adon Go`. |
| R-05 | **Web strategy trade-off** (Pyodide download size vs server-driven backend requirement) | Medium | Medium | Architecture | Settle in Phase 6 ADR (`O4`) with prototype measurements before committing web build pipeline. |
| R-06 | **Complex-script text & accessibility** are deeper than rendering shapes | High | High | Engine | Reuse proven libraries (`rustybuzz`/`cosmic-text`/`parley`, `accesskit`); include Tamil, Devanagari, Arabic RTL, and screen-reader tests from Phase 1. |
| R-07 | **Renderer choice (`wgpu` vs Skia)** leads to C++ build pain or missing 2D features | Medium | High | Engine | Run Phase 0 side-by-side desktop spike with quantitative measurements before committing in `ADR-0009`. |
| R-08 | **Empty package registry** attracts no third-party authors | Medium | Medium | Ecosystem | Ship high-value official packages first (icons, UI kit, themes, auth, data), great `adon package new` templates, and clear docs before public registry launch. |
| R-09 | **Supply-chain or sandbox compromise** in third-party packages | Medium | Critical | Security | Lockfile SHA-256 verification, runtime permission + network allow-lists, `wasmtime` WASM sandbox for native code, 2FA + provenance signing before opening registry. |
| R-10 | **Breaking provider interfaces** fractures ecosystem after packages exist | Medium | High | Architecture | Treat `AuthProvider`, `DataAdapter`, etc. as public contracts (`RFC-0003`) with published contract test suites before external adoption. |
| R-11 | **Solo founder burnout** | Medium | High | Governance | Public governance (`GOVERNANCE.md`), early co-maintainers via `CODEOWNERS`, scoped roadmap, realistic public milestones. |
| R-12 | **Name/trademark conflict on `adon`** | Low–Med | Medium | Project Lead | PyPI & crates.io checked clear (`2026-11-28`); complete formal trademark check before Phase 7 public launch. |
| R-13 | **Hybrid `native`/`custom` view composition** causes focus, IME, z-order, or accessibility mismatches | High | High | Engine | Enforce formal `ADR-0007` hybrid contract from Phase 2 with automated focus, IME, z-order, and `--a11y` verification across custom + native controls. |
