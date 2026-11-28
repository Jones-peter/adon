# ADR-0006: Strict Opt-In Telemetry & AI Tooling Packaging

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L13)
- **Related:** Open Questions O10 & O13

## Context

Two product packaging decisions affect developer trust and CLI binary bloat:
1. **O10 (Telemetry):** Whether `adon` collects anonymous CLI usage metrics.
2. **O13 (AI Tooling):** How `llms.txt`, JSON schemas, `adon mcp`, and `adon gen`
   prompt-to-screen generation are packaged.

## Decision

1. **Strict Opt-In Telemetry Only (`O10`):** Telemetry is **disabled by default**
   (`0` network calls on install or run). Any future anonymous session metrics
   require explicit opt-in (`ADON_TELEMETRY=1` or explicit prompt consent) and
   a public payload schema document before activation.
2. **Core Specs & MCP in CLI; LLM Codegen as Optional Package (`O13`):**
   - Core CLI & docs ship **`llms.txt`**, **JSON Schemas** (`.adon`,
     `.adon.css`, `adon.toml`, component props), structured compiler fix hints,
     and **`adon mcp`** with zero LLM API keys or provider SDK dependencies.
   - Prompt-to-screen generation (**`adon gen`**) ships as an optional official
     tool package (**`adon-gen`**) installed via `adon add adon-gen` when desired.

## Alternatives Considered

- **Opt-out telemetry:** Rejected due to developer trust concerns.
- **Bundling LLM SDKs into core `adon-cli`:** Rejected to keep CLI binary size,
  compile times, and security surface minimal.

## Consequences

- `adon-cli` has zero unexpected outbound telemetry traffic and zero LLM vendor
  dependencies.
- Any coding agent (Antigravity, Cursor, Claude Code, etc.) works out of the box
  with `adon mcp` and `llms.txt`.
