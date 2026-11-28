# ADR-0005: Mobile-First Rollout & `adon Go` Zero-MacBook Workflow

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L11, L12)
- **Related:** Open Questions O9 & O12, `docs/architecture/adon-go-and-mobile-workflow.md`

## Context

The primary goal of adon is mobile apps (**Android and iOS**) built in Python,
with a fast developer loop similar to **Expo Go**. At the same time, the founder
and many Python/Windows developers do **not** currently own a MacBook for local
Xcode builds or iOS Simulator testing, while still needing to test on real
iPhones and Android phones effortlessly.

## Decision

1. **Product Rollout Order (`Android → iOS → Windows/Desktop → Web`):**
   - **Phases 0–2:** Use a lightweight Windows desktop dev window purely as a fast
     local Rust engine test harness for the renderer spike, core proof, language
     compiler, ~20 mobile-first components, and `adon run` QR dev server.
   - **Phase 3:** **Android + `adon Go` (Android APK)** — real phone testing,
     offline storage/sync, `adon build android`.
   - **Phase 4:** **iOS + `adon Go` (iOS via GitHub Actions `macos-latest` CI)** —
     automated Xcode/Swift `CAMetalLayer` + CPython iOS builds, simulator smoke
     tests in CI, TestFlight/App Store distribution of `adon Go`, and
     `adon build ios --cloud`.
   - **Phase 5:** **Package System, Providers, Security Enforcement & Tooling**
     (LSP, VS Code extension, `adon mcp`, `adon test --a11y`, `adon perf`,
     `adon audit`, WASM sandbox).
   - **Phase 6:** **Windows/Desktop First-Class Product, then Web** — promote
     Desktop (native menus, system trays, installers) to a full first-class
     app target, followed by Web (WASM + O4 strategy).
   - **Phase 7:** **Launch** (visual designer, playground, templates, showcases,
     public benchmarks, v0.1).

2. **`adon Go` Zero-MacBook Testing Architecture:**
   - Developers run `adon run` on Windows or Linux, producing a LAN/tunnel dev
     stream and QR code.
   - Scanning the QR code with **`adon Go`** on Android or iPhone downloads the
     `.adon` / `.adon.css` / `.py` bundle over the wire into the pre-built
     embedded Rust engine + CPython sandbox for sub-second, state-preserving hot
     reload—requiring **zero MacBook** for day-to-day iOS UI/Python iteration.

3. **App Store Guideline 3.3.2 Compliance Split:**
   - **`adon Go`** is a dedicated developer companion app (explicitly permitted
     for developer testing workflows like Expo Go).
   - **Standalone production iOS apps** (`adon build ios --cloud`) compile `.py`
     modules to static `.pyc` bytecode inside a signed `.ipa` on cloud/CI
     `macos-latest` runners, never downloading executable Python code OTA in
     production store apps.

## Alternatives Considered

- **Shipping Desktop first as a consumer target before Android/iOS:** Rejected
  because mobile is adon's primary value proposition and `adon Go` lets mobile
  testing start immediately on real phones.
- **Requiring every iOS contributor to own a Mac:** Rejected; macOS CI runners
  handle building `adon Go` and standalone `.ipa` artifacts so Windows/Linux
  developers can build and test iOS apps on real iPhones via QR code.

## Consequences

- Phases 4, 5, and 6 are ordered around **Android → iOS + `adon Go` → Packages/Security/Tooling → Windows/Desktop → Web**.
- Requires designing a stable, versioned `adon run` ↔ `adon Go` dev-bundle protocol in Phase 2/3 and setting up `macos-latest` GitHub Actions workflows in Phase 4.
- Mobile C-extension wheel mismatches (`numpy`, etc.) must be caught by `adon doctor` because `adon Go` can only embed a curated native module set in its pre-built binary.
