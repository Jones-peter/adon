# ADR-0012: Cargo-Style Sparse HTTP Registry & OIDC Publishing

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L19; settles Open Question O8)
- **Related:** `rfcs/0003-package-manifest-and-providers.md`, `docs/api/registry-openapi.yaml`

## Context

Opening an npm/Cargo-like package ecosystem in Phase 5 requires fast,
tamper-evident installs, low operational overhead, mirrorability for enterprise
teams, and zero reliance on long-lived static publish tokens.

## Decision

1. **Sparse HTTP Static Index + Content-Addressed Tarballs:**
   - Follow Cargo's sparse registry architecture: static JSON/index files served
     over CDN/object storage (`R2` / GitHub Releases / S3) for sub-100ms
     dependency resolution without maintaining a heavy stateful search DB
     required for installs.
   - All package tarballs are immutable, content-addressed, and pinned by
     `SHA-256` hash in `adon.lock`.
2. **OIDC / Sigstore Provenance Publishing:**
   - Publishers authenticate via 2FA and CI **OIDC / Sigstore** trusted
     publishing rather than long-lived API keys, producing verifiable build
     provenance alongside `docs/api/registry-openapi.yaml`.

## Alternatives Considered

- **Full custom PostgreSQL + API server from day one:** Higher hosting cost and
  ops burden before ecosystem scale demands it; search API (`GET /packages`)
  can layer cleanly on top of the static index later.

## Consequences

- Near-zero registry operating cost, trivial corporate mirroring, and strong
  supply-chain integrity checked by `adon audit`.
