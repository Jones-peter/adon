# Time-travel debugging

- Author: Jones Peter
- Date: 2026-11-28
- Status: open

## The idea

Record reactive state transitions and dispatched `@action` events in dev mode so
developers can scrub backward and forward through history in the dev menu and
replay the exact UI state at any step.

## Why it would help

Eliminates guesswork when diagnosing subtle multi-step form, navigation, or
async race bugs.

## Open questions

- Memory overhead of recording snapshots or diffs of reactive state?
- How to represent non-idempotent side effects (network calls) during replay?
- Ensuring sensitive values (passwords, tokens) are redacted from recordings.
