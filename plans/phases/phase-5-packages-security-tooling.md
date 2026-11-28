# Phase 5: Package Ecosystem, Security Enforcement & Developer Tooling

## Goal

Ship the npm/Cargo-like package system, stable provider interfaces, official
launch packages, runtime permission & network allow-list enforcement, WASM
sandbox for third-party native plugins, `adon test/perf/audit`, `adon-lsp`,
VS Code extension, and `adon mcp`.

## Exit Gate

1. An outside developer (or isolated clean test persona following public docs) creates, publishes, and installs a working package (`adon package new` → publish → `adon add`) without maintainer assistance.
2. Automated security tests prove **any app or package attempting an undeclared permission or undeclared network host is blocked at runtime**, and third-party WASM plugins cannot escape their sandbox.
3. `adon perf` CI regression gates, `adon-lsp`, VS Code extension, and `adon mcp` run cleanly on real multi-screen apps.

## Prerequisites

- Phase 4 exit gate passed.
- Accept `RFC-0003` (`Package manifest and provider interfaces`) and settle **O8** (registry architecture).

## Workstreams & Tasks

### 5.1 Manifest, Lockfile, Registry & Provider Contracts (`adon-compiler`, `adon-cli`, `packages/`)
- [ ] Implement `adon-package.toml` parser/validator in Rust (with `cargo fuzz`) including typed compatibility metadata (`pure-python`, `rust`, `android-native`, `ios-native`, `desktop-native`, `web-wasm`, `multi-platform`, target archs, min OS versions, runtime range), `adon.lock` SHA-256 verification, and `adon add/remove/update/search/publish`.
- [ ] Teach `adon-compiler` to resolve package component prefixes (`<kit:Calendar />`) and scoped assets/styles without core tag shadowing.
- [ ] Implement registry (`O8`) matching `docs/api/registry-openapi.yaml`, requiring 2FA, publisher namespaces, release signing/provenance, and permission-expansion re-approval prompts.
- [ ] Freeze public `Protocol` contracts (`AuthProvider`, `DataAdapter`, `StorageProvider`, `PushProvider`, `PaymentProvider`) + reusable `adon-provider-tests` suite.
- [ ] Ship initial official packages: 2 icon packs (`adon-icons-lucide`, `adon-icons-material`), `adon-ui-kit`, 3 themes, auth & data adapters (`adon-auth-supabase`, `adon-auth-oauth`, `adon-data-http`, `adon-data-supabase`), push/payment scaffolds, and optional `adon-gen` (`ADR-0006`).

### 5.2 Runtime Permission Enforcement & WASM Sandbox (`crates/adon-wasm`, `adon-engine`, `adon-runtime`)
- [ ] Compile `[permissions]` and `[network].allow` from `adon.toml` into an immutable fail-closed runtime policy checked on every network call, storage access, and device API.
- [ ] Embed `wasmtime` in `adon-wasm` to run third-party native plugin modules with capability host functions, memory limits, and CPU fuel limits; add sandbox-escape test suite.
- [ ] Support data-only server-driven UI loader (`allow-listed` components and actions only; zero Python code execution).

### 5.3 Testing, Audit, SDK Channels, LSP, VS Code & `adon mcp` (`adon-cli`, `crates/adon-lsp`)
- [ ] Implement `adon audit` (lockfile hashes, RustSec/PyPI advisories, permission summary, secret scan), `adon test --a11y`, `adon perf` (> 10% regression failure gate), and `adon fmt`.
- [ ] Implement Flutter-style SDK lifecycle commands (`adon channel`, `adon upgrade` with atomic SHA-256 rollback, and lazy artifact caching per `ADR-0008`).
- [ ] Build `adon-lsp` (diagnostics for `.adon` + `.adon.css`, component/token/`id` completion, go-to-definition for `on_tap` handlers) + VS Code extension + multi-size preview.
- [ ] Implement `adon mcp` server in core CLI (`ADR-0006`) + publish JSON schemas and `llms.txt` integration.

## Requirements Covered

- `FR-011`, `FR-027`, `FR-028`, `FR-029`, `FR-030`, `FR-031`, `FR-032`, `FR-033`
- `NFR-006`, `NFR-008`, `NFR-009`, `NFR-011`

## Key Technical Risks

- **R-08 / R-09 / R-10:** Registry cold start, supply-chain security, and premature provider breakage. Mitigate via contract tests, SHA-256 lockfiles, WASM sandboxing, and strong official packages first.

## Verification Criteria

- Security tests prove fail-closed network/permission denial and WASM containment.
- Outside-author package flow, LSP integration tests, and `adon mcp` tool tests pass in CI.
