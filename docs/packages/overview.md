# The package ecosystem

Everything extensible in adon—icon packs, UI kits, themes, authentication
providers, data adapters, push notifications, payments, and device plugins—is a
package installed with one command:

```bash
adon add adon-icons-lucide
adon add adon-auth-supabase
```

## Package kinds

| Kind | What it provides |
| --- | --- |
| `icon-pack` | Vector icon libraries usable via `<icons:Home />` |
| `ui-kit` | Composed, theme-aware components (`<kit:Calendar />`) |
| `theme` | Complete token palettes and typography presets |
| `auth-provider` | Pluggable authentication implementing `AuthProvider` |
| `data-adapter` | Typed API, offline-sync, or backend adapters (`DataAdapter`) |
| `service` | Analytics, logging, crash reporting |
| `device-plugin` | Native/WASM hardware integrations |
| `template` | `adon new --template` app starters |
| `tool` | Developer CLI extensions (e.g., codegen, Figma token import) |

## Trust & integrity guarantees

- **`adon.lock` SHA-256 verification:** Every package version and tarball/wheel hash is pinned in `adon.lock` and verified on install.
- **Explicit permission review:** Installing a package prints all requested permissions and network domains. Updates that request *new* permissions halt for explicit user approval.
- **Mobile compatibility checks:** `adon doctor` and `adon add` warn early if a transitive Python dependency lacks Android/iOS ARM builds.
- **WASM sandboxing:** Third-party native code runs inside `wasmtime` with explicit capability boundaries unless audited and approved.

## Planned official launch packages

1. Two icon packs (`adon-icons-lucide`, `adon-icons-material`)
2. Core UI kit (`adon-ui-kit`) + three official themes
3. Auth & data adapters (`adon-auth-supabase`, `adon-auth-oauth`, `adon-data-http`, `adon-data-supabase`)
4. Push & payment adapters (`adon-push`, `adon-payments`)

See [Provider contracts](providers.md) and [Writing a package](authoring.md).
