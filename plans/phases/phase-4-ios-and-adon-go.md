# Phase 4: iOS & `adon Go` (iOS via macOS CI — Zero MacBook Needed)

## Goal

Deliver full iOS support and the **`adon Go` iOS companion app** using
automated **GitHub Actions `macos-latest` CI** and cloud build pipelines—so
Windows and Linux developers can test live on real iPhones via QR scan and ship
signed `.ipa` builds without owning a MacBook.

## Exit Gate

1. **`adon Go` (iOS):** Built automatically on `macos-latest` CI, distributed via TestFlight/App Store; scanning the QR code from `adon run` on Windows hot-reloads the app live on a physical iPhone with state preserved.
2. **Automated CI Verification:** `macos-latest` CI compiles `adon-engine` + embedded CPython + Swift `CAMetalLayer` shell and passes automated iOS Simulator smoke tests (launch, tabs, interactive swipe-back, dark mode, offline store).
3. **`adon build ios --cloud`:** End-to-end cloud build pipeline compiles `.py` modules to static `.pyc` bytecode inside a signed standalone `.ipa` compliant with Apple App Store Guideline 3.3.2.

## Prerequisites

- Phase 3 exit gate passed (`adon run` QR dev protocol proven on Android).

## Workstreams & Tasks

### 4.1 Embedded CPython on iOS (`O6`, `macos-latest` CI)
- [ ] Integrate CPython on iOS via official PEP 730 builds / BeeWare `Python-Apple-support` (`aarch64-apple-ios` + `aarch64-apple-ios-sim` / `x86_64-apple-ios`, strictly interpreter-only, zero JIT, zero `fork`).
- [ ] Strip unused stdlib modules and compile `.py` to `.pyc` for standalone `.ipa` builds; record binary size & cold-start measurements.

### 4.2 iOS Platform Shell (`platforms/ios`, `adon-engine`)
- [ ] Build Swift + Objective-C/C++ shell hosting `CAMetalLayer` bound to `adon-engine` (Metal backend from `ADR-0009`), plus KMP-style gradual-adoption hook allowing existing Swift iOS apps to embed an adon screen.
- [ ] Wire iOS lifecycle, interactive edge swipe-back gesture (`on_back`), safe areas / Dynamic Island / notch insets, Dynamic Type scaling, haptics, Keychain (`persist='secure'`), and Universal Links (`[links]` → Associated Domains + `Info.plist` privacy strings from `adon.toml`).
- [ ] Add `macos-latest` GitHub Actions job running automated iOS Simulator smoke tests on PRs/main.

### 4.3 `adon Go` iOS Companion App (`platforms/adon-go`)
- [ ] Build the iOS target of **`adon Go`** on `macos-latest` CI (QR scanner, LAN/tunnel connection to `adon run` on Windows/Linux, live `.adon`/`.adon.css`/`.py` reload, error overlay).
- [ ] Configure TestFlight automated upload pipeline so Windows/Linux contributors and users install `adon Go` directly on physical iPhones with no Xcode required.
- [ ] Document App Store Guideline 3.3.2 separation clearly: `adon Go` is a developer testing sandbox, while standalone release apps never download dynamic Python code OTA.

### 4.4 `adon build ios` & `--cloud` Pipeline (`adon-cli`)
- [ ] Implement local macOS `adon build ios` AND design/implement `adon build ios --cloud` (dispatches project + encrypted CI signing credentials to remote macOS runners / GitHub Actions workflow and downloads signed `.ipa`).

## Requirements Covered

- `FR-021` (iOS swipe-back), `FR-022` (Universal Links), `FR-025` (`adon Go` iOS), `FR-026` (`build ios --cloud`), `FR-034`
- `NFR-001`, `NFR-004`, `NFR-008` (App Store 3.3.2), `NFR-013`

## Key Technical Risks

- **R-03:** No local MacBook, Apple code-signing certificate complexity, interpreter-only Python, and App Store Guideline 3.3.2. Mitigate completely via `macos-latest` CI simulator tests, TestFlight `adon Go`, and `--cloud` remote signing.

## Verification Criteria

- `macos-latest` CI simulator smoke test passes cleanly.
- Physical iPhone running `adon Go` connects to `adon run` on Windows via QR code and completes a 3-screen live-reload flow.
