# ADR-0014: 100% Open-Source Core & Optional `adon Cloud` Sustainability

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L21; settles Open Question O11)
- **Related:** `plans/decisions/ADR-0005-mobile-first-rollout-and-adon-go.md`, `GOVERNANCE.md`

## Context

Running `adon build ios --cloud` macOS runners, global CDN mirrors for SDK
downloads, and package registry bandwidth incurs real infrastructure costs, while
the framework must remain genuinely free and open source forever.

## Decision

1. **100% Open-Source Core (`MIT OR Apache-2.0`):**
   - The compiler, Rust engine, Python runtime, `adon` CLI, `adon Go`, LSP, VS
     Code extension, `adon mcp`, local Android/iOS/Desktop/Web builds, and
     self-hosted registry protocols are 100% open source and free—zero core
     features behind a paywall.
2. **Community Sponsors + Optional `adon Cloud` (Expo EAS Model):**
   - Accept sponsorships transparently via Open Collective / GitHub Sponsors.
   - Offer optional paid convenience infrastructure (`adon Cloud`) for hosted
     macOS runners (`adon build ios --cloud`), team remote build caches, and
     private enterprise package registries to make infrastructure self-sustaining.

## Alternatives Considered

- **Pure volunteer funding:** Struggles to cover recurring macOS CI runner and
  CDN bills as adoption grows.

## Consequences

- Developers with a Mac or their own GitHub Actions runners can always run the
  exact same open-source build scripts for free; teams without Macs get turnkey
  `adon build ios --cloud`.
