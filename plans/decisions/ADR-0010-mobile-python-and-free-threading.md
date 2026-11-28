# ADR-0010: Official Mobile CPython & Free-Threaded (`3.13t`/`3.14t`) Readiness

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L17; settles Open Question O6)
- **Related:** `plans/decisions/ADR-0002-concurrency-model.md`, `docs/architecture/concurrency.md`

## Context

Running Python on Android and iOS requires minimal APK/IPA bundle bloat, fast
cold start, clean ARM64 packaging, compliance with iOS no-JIT / no-`fork` rules,
and forward compatibility with free-threaded (no-GIL) CPython.

## Decision

1. **Official CPython Tier-3 Mobile Distributions:**
   - Target official CPython 3.13/3.14 **Android (PEP 738)** and **iOS
     (PEP 730)** builds as primary runtime distributions, keeping BeeWare's
     mobile build scripts as fallback reference if NDK/Xcode tooling lags.
2. **Stripped Bytecode Bundle (`stdlib.zip`):**
   - Strip unused stdlib modules (`tkinter`, `idlelib`, `test`, etc.) and ship
     precompiled `.pyc` bytecode inside release builds to minimize mobile
     storage and import time.
3. **Free-Threaded (`3.13t` / `3.14t`) Ready Runtime:**
   - `python/adon` reactive primitives (`Signal`, `ComputedValue`, `batch`) and
     `adon-runtime` avoid GIL assumptions so CPU-bound `run_in_thread` workers
     scale in parallel on free-threaded builds.
   - Track `concurrent.interpreters` (Python 3.14+) for future plugin isolation.

## Alternatives Considered

- **Chaquopy (Android) + GIL-only 3.12:** Adds proprietary/Gradle-coupled
  packaging differences between Android and iOS.

## Consequences

- `adon doctor` and `adon build` must explicitly inspect C-extension dependencies
  against the supported mobile ARM64 wheel matrix.
