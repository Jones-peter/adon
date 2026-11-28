# Security model

adon targets mobile devices and installs community packages, so security is
built into the manifest, compiler, runtime, and registry—not added later.

## Security-by-default principles

1. **Declared permissions & network allow-list (`adon.toml`):**
   Every sensitive capability (camera, location, secure storage) and every
   outbound network domain must be declared explicitly in `adon.toml` with a
   human-readable justification. Undeclared permissions or HTTP hosts **fail
   closed at runtime**.

   ```toml
   [permissions]
   camera = 'Scan order QR labels'

   [network]
   allow = ['api.example.com']
   ```

2. **Mobile apps never hold database credentials:**
   Direct PostgreSQL/MySQL drivers and database passwords do not belong inside
   mobile client bundles. Apps communicate through HTTP/API/auth backends (such
   as JsWeb, FastAPI, Django, or Supabase) using scoped tokens.

3. **Zero `eval` / `exec` on markup or server-driven UI:**
   `.adon` bindings (`{expr}`) are parsed by a restricted Rust expression parser.
   Future server-driven UI supports only allow-listed components and named
   actions—never arbitrary Python execution.

4. **Sandboxed third-party native plugins (`wasmtime`):**
   Third-party native extensions execute inside a WebAssembly (`wasmtime`)
   sandbox with explicit capability host functions and memory/CPU fuel limits.

5. **Supply-chain integrity:**
   - `adon.lock` pins exact versions and **SHA-256 hashes** for every package.
   - `adon add` displays permissions requested by a package; updates that add new
     permissions require explicit re-approval.
   - Registry releases require 2FA, publisher namespaces, and provenance signing,
     auditable locally with `adon audit`.

## Honest limits on client hardening

Release builds compile Python modules to `.pyc` bytecode and strip debug symbols
to reduce bundle size and startup latency. However, **client-side bytecode on a
user's device is never unbreakable**: sensitive business logic, admin rules, and
master API keys must always remain on your backend server.

## Reporting vulnerabilities

Follow our private disclosure policy in `SECURITY.md` (and see
[Security response](../maintainers/security-response.md)). Never file public
GitHub issues for security vulnerabilities.
