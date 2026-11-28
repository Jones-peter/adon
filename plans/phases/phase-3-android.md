# Phase 3: Android & `adon Go` (Android)

> **Status:** **Track A Milestone 2 COMPLETE (`2026-11-28`)** — `platforms/android` (`adon-android` JNI/Vulkan host + Kotlin/Gradle `SurfaceView` shell), `adon build android`, upgraded `adon doctor`, `scripts/setup-android.ps1`, and `.github/workflows/android.yml` are implemented and verified locally (`cargo test`: 4 `adon-android` tests incl. `1080x2400@3x` live Python touch + offscreen GPU frame; 6 CLI tests incl. `adon build android --stage-only`). Remaining for full APK/device sign-off: PEP 738 CPython Android binary packaging, offline/device modules (`3.4`), and `adon Go` QR companion (`3.3`).

## Goal

Deliver adon's first real mobile target: run apps natively on Android phones
and emulators with embedded CPython, Vulkan/GLES rendering, offline-first
storage + sync, initial device modules, `adon build android`, and the Expo Go-style
**`adon Go` Android companion app** for zero-cable QR hot reload from Windows/Linux.

## Exit Gate

1. A real multi-screen app runs smoothly on a physical Android phone and works **fully offline** (persisting state locally and syncing queued requests when connectivity returns).
2. **`adon Go` (Android APK):** Scanning the QR code printed by `adon run` on Windows loads and hot-reloads the user's `.adon` / `.adon.css` / `.py` app live on an Android phone in under 1 second while preserving state.
3. `adon build android` produces a signed standalone `.apk` / `.aab` on Windows, macOS, and Linux, and cold-start time + APK size are measured and logged in `benchmarks/`.

## Prerequisites

- [x] Phase 1 exit gate passed (`ADR-0009` + live `PyO3` bridge proven; Track A early Android shell prioritized ahead of Phase 2's full 20-component expansion).
- [x] Android NDK/SDK/JDK 17+/target toolchain validation added to `adon doctor` (`crates/adon-cli/src/doctor.rs`).

## Workstreams & Tasks

### 3.1 Embedded CPython on Android (`O6`)
- [ ] Evaluate official CPython 3.13+ Android Tier-3 builds (PEP 738) vs BeeWare `Python-Android` / Chaquopy. Record choice, binary size, and cold-start measurements in an ADR.
- [x] Compile app/runtime Python to stripped `.pyc` bytecode inside `adon_app.zip` (`.pyc` `SourcelessFileLoader` verified; stdlib stripping continues with PEP 738 archive).
- [ ] Publish supported ARM64 (`arm64-v8a`) and `x86_64` wheel matrix and make `adon doctor` warn/fail on unsupported C-extension dependencies.

### 3.2 Android Platform Shell (`platforms/android`, `adon-engine`, `adon-cli`)
- [x] Build Kotlin + JNI/NDK shell (`AdonActivity.kt`, `AdonSurfaceView.kt`, `AdonNative.kt`, `platforms/android/rust/`) hosting `SurfaceView` bound to `wgpu` Vulkan/GLES + `Vello` via `ANativeWindow`.
- [x] Wire Android lifecycle events (pause/resume/surface destroy-recreate, `1080x2400@3x` density scaling), tap vs inertial fling disambiguation (`TAP_SLOP_DP = 8.0`), system back gesture/button (`on_back_pressed`), IME soft-keyboard avoidance, and safe areas/cutouts (`SafeAreaInsets`).
- [x] Generate customized `AndroidManifest.xml` (mapped permissions & conditional `INTERNET`), `app_config.gradle.kts`, stripped `.pyc` `adon_app.zip` bytecode archive, and `app_bundle.json` from `adon.toml`.
- [x] Implement `adon build android` (`--stage-only`, `--apk`, `--aab`, `--release` signing via `ADON_ANDROID_KEYSTORE*` env vars only, and `.github/workflows/android.yml` CI APK workflow). *(Real phone / emulator APK installation & offline device modules continue alongside Phase 2.)*

### 3.3 `adon Go` Android Companion App (`platforms/adon-go`)
- [ ] Package pre-built `adon-engine` + embedded CPython + standard mobile packages into the `adon Go` Android APK.
- [ ] Add QR scanner, project switcher, LAN/tunnel connection to `adon run`, live state-preserving hot reload, and in-app error overlay / shake-to-dev-menu.
- [ ] Warn clearly when a user project imports a custom native wheel not bundled in `adon Go` (pointing to standalone dev build).

### 3.4 Offline-First Storage, HTTP, `resource()` & Initial Device Modules
- [ ] Implement `@store(persist='disk')` (local SQLite/KV) and `@store(persist='secure')` (Android Keystore-backed encrypted storage).
- [ ] Implement `adon.http.Http` client and `resource()` cached async loader with loading/error/pagination states.
- [ ] Implement offline request mutation queue + background sync + developer conflict-resolution hooks.
- [ ] Implement core `adon.device` APIs (`clipboard`, `haptics`, `network`, `share`, `camera`/`picker` gated by `adon.toml` permissions).
- [ ] Enforce **`[LOCKED]`** rule: zero direct Postgres/DB drivers or database credentials in client bundles.

## Requirements Covered

- `FR-017` (`persist='disk'/'secure'`), `FR-019`, `FR-021` (Android back), `FR-023` (`doctor`), `FR-024`, `FR-025` (`adon Go` Android), `FR-026` (`build android`), `FR-034`
- `NFR-001`, `NFR-004`, `NFR-010`

## Key Technical Risks

- **R-02:** Bundle size & cold start on mid-range Android devices — measure every change against cold-start Perfetto traces.
- **R-04:** Incompatible C-extension PyPI packages — catch early in `adon doctor` and `adon run`.

## Verification Criteria

- Android Emulator smoke test passes in CI (cold start, offline CRUD, `adon Go` QR bundle load, background/resume, rotation, back button).
- Physical mid-range Android device benchmark recorded honestly.
