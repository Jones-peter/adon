# adon

**Build fast, beautiful Android, iOS, Windows/Desktop and web apps in Python.**

<span class="adon-badge">Phase 0 · Architecture & Planning</span>

adon is an open-source cross-platform app framework (dual-licensed **MIT OR
Apache-2.0**) that separates an app into four clean file kinds—just like Android
Studio separates XML layouts from Java or Kotlin—while compiling layout and
painting into a dedicated **Rust engine** that runs independently of Python.

| File | Job | Never contains |
| --- | --- | --- |
| `.adon` | Layout structure of a screen or component | `<script>`, `<style>`, arbitrary Python |
| `.py` | Screens, reactive state, `@action` handlers, `@store` rules | Imperative UI widget construction |
| `.adon.css` | Design tokens, visual styles, interaction states, platform rules | Application logic or event handlers |
| `adon.toml` | App identity, target platforms, packages, permissions, network allow-list | Application secrets or DB passwords |

!!! info "Current Project Status"
    adon is in **Phase 0 (Planning & Decisions)**. Core Group A decisions are
    locked (`MIT OR Apache-2.0`, `.adon.css`, mobile-first rollout with
    **`adon Go`** for Mac-less iOS/Android QR testing), and core Rust/Python
    implementation starts next. See [Roadmap](roadmap.md) and
    [Locked decisions](decisions/index.md).

## How Python and Rust work together

```mermaid
flowchart LR
  M[".adon + .adon.css<br/>(Build Time)"] --> C["adon-compiler<br/>(Rust)"]
  C --> T["Binary Layout Tree<br/>+ Style Table + .pyi Stubs"]
  P["Python Loop Thread<br/>Screen / @store / @action"] -- "Coalesced UI Patches" --> E["Rust Engine Thread<br/>Scene / taffy / Text / Spring Motion"]
  E -- "Ordered Input Events" --> P
  E --> G["GPU Surface<br/>Vulkan / Metal / GLES / DX12 / WebGPU"]
```

Python handles state, async API calls, and business rules on its own asyncio
loop thread (`AppLoop`). The Rust engine owns layout, complex-script text
shaping, scroll physics, animations, and GPU rendering on its own threads—so
Python never blocks a frame.

## What makes adon different

- **Three concepts to start:** A screen (`Screen`), reactive `state`, and `@action` handlers across four clean file kinds.
- **Instant phone testing with `adon Go`:** Scan a QR code from `adon run` on Windows or Linux to hot-reload live on **Android and iPhone**—without needing a MacBook for daily iOS iteration.
- **Native feel & complex-script text:** Designed from day one for 60/120 Hz spring physics, AccessKit accessibility, and accurate shaping of **Tamil, Devanagari, Arabic (RTL), and emoji**.
- **AI-native by design:** Built for both humans and coding assistants via [`llms.txt`](llms.txt), JSON schemas, structured compiler fix hints, and `adon mcp`.
- **Secure by default:** Permissions and outbound network domains must be declared in `adon.toml`; third-party native plugins run inside a WASM sandbox.

## Where to go next

- **Want the SDK setup?** Preview the Flutter-style [Install SDK](install/index.md) guide.
- **New to the design?** Start with [The four files](concepts/four-files.md) and [Getting started](getting-started.md).
- **Mobile without a MacBook?** Read [adon Go & Mac-less mobile workflow](architecture/adon-go-and-mobile-workflow.md).
- **Reviewing architecture?** Read [Architecture overview](architecture/overview.md), [Hybrid components](architecture/hybrid-components.md), [Concurrency & speed](architecture/concurrency.md), and [Competitor analysis](research/competitor-analysis.md).
- **Deploying these docs?** Follow [Hosting these docs](contributing/hosting-docs.md).
