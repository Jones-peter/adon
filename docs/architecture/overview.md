# Architecture overview

adon separates **authoring time**, **runtime application logic**, and **pixel
rendering** across cleanly isolated Rust crates and a thin Python runtime.

## Build & runtime pipeline

```mermaid
flowchart TB
  subgraph Build["Build Time (adon-compiler)"]
    A1[".adon Markup"] --> C["adon-compiler<br/>(Rust)"]
    A2[".adon.css + Tokens"] --> C
    A3["adon.toml"] --> C
    C --> B1["Binary Layout Tree + Style Table"]
    C --> B2[".pyi Typing Stubs & Route Table"]
  end

  subgraph Runtime["Run Time (Message-Only Boundary)"]
    PY["Python AppLoop Thread<br/>Screens · @store · @action · Workers"] -- "Coalesced UI Patches" --> BR["adon._adon<br/>(PyO3 / Native Bridge)"]
    BR --> EN["Rust Engine Thread<br/>Retained Scene · taffy · Text · Motion"]
    EN -- "Ordered UI & Lifecycle Events" --> BR
    BR --> PY
  end

  B1 --> EN
  EN --> GPU["GPU Surface + AccessKit Semantics"]
```

## Component responsibilities

| Component | Language | Owns | Strictly must NOT |
| --- | --- | --- | --- |
| `adon-compiler` | Rust | `.adon` & `.adon.css` parsing, diagnostics, binding expression checks, `.pyi` stub gen, binary tree emission | Perform engine I/O, import Python, or execute binding expressions |
| `adon-engine` | Rust | Retained scene tree, `taffy` incremental layout, GPU renderer, complex-script text shaping, gestures, spring animations, AccessKit | Import Python or hold Python object references |
| `adon-runtime` | Rust | Native bridge (`adon._adon`), patch/event channel serialization & framing | Hold application state or business rules |
| `adon-cli` | Rust | `new`, `check`, `doctor`, `run` QR server for `adon Go`, `build`, `add/publish`, `test`, `perf`, `audit`, `mcp` | Reimplement compiler logic outside `adon-compiler` |
| `adon-wasm` | Rust | `wasmtime` capability sandbox for third-party native plugins | Bypass `adon.toml` permission policy |
| `adon-lsp` | Rust | Language server for `.adon`, `.adon.css`, and handler navigation | Run app code |
| `python/adon` | Python | `state`, `computed`, `effect`, `batch`, `@action`, `@store`, `Screen`, router, `AppLoop`, `run_in_thread` | Draw pixels or run inside the frame loop |

## The seven architecture invariants

1. **Python never draws** and never enters the frame loop.
2. **Message-only boundary:** Python and Rust exchange owned patches and events—never `Arc<Mutex<_>>` shared across FFI or Python callbacks invoked synchronously from the engine thread.
3. **One job per file kind:** `.adon` (structure), `.py` (logic), `.adon.css` (style), `adon.toml` (config).
4. **Never block `AppLoop`:** Blocking operations use `run_in_thread`.
5. **Package-based extensibility:** Capabilities live in packages declaring permissions.
6. **Denied by default:** Permissions and outbound network hosts fail closed unless declared in `adon.toml`.
7. **Minimal, audited `unsafe`:** Core compiler, engine, and CLI crates forbid `unsafe`; FFI/platform glue uses `// SAFETY:` comments reviewed by maintainers.

See also [adon Go & Mac-less mobile workflow](adon-go-and-mobile-workflow.md).
