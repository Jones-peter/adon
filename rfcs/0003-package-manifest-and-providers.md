- RFC: 0003
- Title: Package manifest and provider interfaces
- Author: Jones Peter
- Status: draft
- Created: 2026-11-28
- Supersedes: none

# Summary

Define `adon-package.toml`, the SHA-256 lockfile, package kinds, the permission
declaration model, and the core provider interfaces (`AuthProvider`,
`DataAdapter`, `StorageProvider`, `PushProvider`, `PaymentProvider`) so icon
packs, UI kits, themes, and backend adapters install with one command.

# Motivation

A trustworthy ecosystem determines whether an app framework thrives. Manifest
fields, lockfile semantics, permission enforcement, and provider protocols are
public contracts that third-party authors depend on from day one, so they must
be designed carefully before opening the registry.

# Guide-level explanation

```bash
adon add adon-auth-supabase
```

```toml
[auth]
provider = 'adon-auth-supabase'
```

App screens use `from adon.auth import auth` and work identically across
providers without rewriting UI code.

# Reference-level explanation

To be completed during Phase 4 design review:
- `adon-package.toml` fields (name, semver, kind, supported adon floor, component prefixes, permissions, network allow-list).
- Lockfile format pinning exact versions and SHA-256 tar/wheel hashes.
- Registry OpenAPI contract (drafted in `docs/api/registry-openapi.yaml`).
- Runtime permission checks & re-approval flow when package updates request new permissions.
- WASM sandbox (`wasmtime`) for third-party native code.
- Provider contract test suite published so every third-party provider can verify compliance.

# Drawbacks

Operating a package registry adds ongoing operational, moderation, and
supply-chain security responsibilities.

# Alternatives

- Git-only dependencies initially (possible Phase 4 stepping stone).
- Reusing PyPI directly for Python code plus a separate asset index.

# Prior art

npm, Cargo (`crates.io` git + sparse index), Expo config plugins, Flutter
`pub.dev`, Android permission manifest model.

# Unresolved questions

- Registry hosting & architecture (Open Question O8: git-based index first vs full hosted service).
- Scoped namespace policies (`@org/pkg` vs reserved prefixes) to limit typosquatting.
- Handling Python dependencies lacking mobile ARM builds (`adon doctor` enforcement).

# Implementation plan

Phase 4 in the roadmap (after Phase 0–3 core framework and Android foundation).
