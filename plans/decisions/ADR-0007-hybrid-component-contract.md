# ADR-0007: Formal Hybrid Component Contract & Platform Escape Hatches

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L14)
- **Related:** `docs/architecture/hybrid-components.md`, `docs/research/competitor-analysis.md`

## Context

Competitive analysis across **Flutter**, **React Native (New Architecture: JSI,
Fabric, TurboModules)**, **.NET MAUI**, and **Kotlin/Compose Multiplatform**
highlights two recurring industry trade-offs:
1. Pure custom-rendered engines (Flutter) struggle when native OS controls
   (`TextField` IME/autofill, `VideoPlayer`, `MapView`, system pickers) are
   needed, or when platform views clash with z-order/focus/accessibility.
2. Pure native-wrapped frameworks without swappable handlers or clear escape
   hatches force messy forks or lock developers out of platform-specific APIs.

## Decision

1. **Formal Three-Mode Component Contract (`native` | `custom` | `adaptive`):**
   Every core and package UI component explicitly declares its supported
   rendering modes in the engine/compiler schema:
   - **`custom`:** Rendered directly by the Rust GPU engine (`taffy` + GPU renderer).
   - **`native`:** Backed by a platform-native OS view/widget (e.g., Android `EditText` / iOS `UITextField`, native `VideoPlayer`, `MapView`).
   - **`adaptive`:** Selects `native` or `custom` automatically per platform and component requirements (e.g., native platform pickers & video surfaces, Rust-rendered cards/buttons/virtualized lists).

2. **MAUI-Style Swappable Native Handlers:**
   Components separate their **public `.adon` / `.py` contract** (props, reactive
   events, styles) from their **platform handler implementation**. Component
   authors and app teams can replace or customize a platform's native handler
   without altering `.adon` markup or Python screen code.

3. **Mandatory Hybrid Interoperability Invariants:**
   Every component blending `native` and `custom` rendering MUST implement and
   pass automated tests for:
   - Unified **keyboard & focus traversal** across custom and native nodes
   - Native **IME, autofill, and text selection** integration
   - Deterministic **z-order & clipping** when custom overlays (`Dialog`, `Sheet`, tooltips) sit above native views
   - **Gesture arbitration** (nested scrolling / swipe-back vs custom gestures)
   - Unified **accessibility semantics** bridging `AccessKit` and native OS screen-reader trees (`TalkBack`, `VoiceOver`, `Narrator`)

4. **KMP-Style Selective Platform Escape Hatches & Gradual Adoption:**
   - Apps can provide explicit platform overrides (`@android`, `@ios`, `@desktop`, `@web` in `.adon.css`, plus typed platform modules in Python/Rust) without fighting the framework.
   - `adon-engine` + `adon-runtime` support embedding an adon screen inside an existing native Android (Kotlin) or iOS (Swift) host app for gradual adoption.

## Alternatives Considered

- **Custom rendering only (100% Flutter model):** Rejected because native text input, autofill, video, maps, and system pickers feel noticeably better and comply faster with OS accessibility/IME quirks when native handlers are supported cleanly.
- **Native widgets only:** Rejected because cross-platform layout fidelity, 120 Hz custom animations, and unified `.adon.css` styling depend on the Rust engine.

## Consequences

- `adon-engine` must track a unified focus, z-order, and accessibility tree across both Rust-drawn primitives and hosted platform views.
- Component checklists (`plans/checklists/new-component.md`) verify hybrid focus, IME, z-order, and accessibility before shipping.
