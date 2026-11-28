# ADR-0011: Immortal `StateRegistry` Hot Reload Architecture

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L18; settles Open Question O7)
- **Related:** `docs/architecture/adon-go-and-mobile-workflow.md`, `plans/phases/phase-2-language-and-cli.md`

## Context

During `adon run` → `adon Go` development, saving `.adon`, `.adon.css`, or
`.py` files must update the running app on Android, iPhone, or desktop in under
a second without forcing the user to re-login or lose form/tab state.

## Decision

1. **Runtime-Owned Immortal `StateRegistry` Cells:**
   - Reactive `state()` values for `Screen` and `@store` instances are stored in
     a persistent runtime `StateRegistry` keyed by module/class/field identity
     rather than living solely on ephemeral Python module globals.
2. **In-Place Method & Handler Hot-Swap:**
   - `.adon` and `.adon.css` edits stream binary diffs directly to `adon-engine`.
   - `.py` edits re-import updated functions/methods in place and re-bind live
     `Screen` / `@store` instances to their preserved `StateRegistry` cells.
3. **Safe Schema-Break Fallback:**
   - When structural class changes occur (e.g., removed fields, incompatible
     types, or `adon.toml` permission changes), the runtime cleanly resets only
     the affected screen (or restarts when native config changed) and displays a
     non-blocking toast explaining why.

## Alternatives Considered

- **Full screen restart + JSON state snapshot:** Simpler, but drops transient
  scroll positions, in-flight closures, and nested tab history.

## Consequences

- `python/adon/reactive.py` implements `StateRegistry` as a first-class core
  primitive from Phase 0.
- `adon run` transmits lightweight module deltas over its LAN/tunnel WebSocket.
