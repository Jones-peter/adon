# ADR-0009: Pure-Rust `wgpu` + Vello Rendering & `Parley`/`rustybuzz` Text

- **Status:** Accepted
- **Date:** 2026-11-28
- **Tag:** `[LOCKED]` (Master Plan L16; settles Open Question O3)
- **Related:** `docs/architecture/rendering-and-text.md`, `plans/phases/phase-0-foundation.md`

## Context

adon needs a GPU rendering backend spanning Android (Vulkan/GLES), iOS (Metal),
Windows/Desktop (Vulkan/DX12/Metal), and Web (WebGPU/WebGL2) without the C++
cross-compilation burden of Skia across Windows/macOS CI/Android/WASM.

## Decision

1. **Pure-Rust `wgpu` + `Vello` behind a `RenderBackend` trait:**
   - All GPU rendering sits behind an internal `RenderBackend` abstraction in
     `adon-engine`, keeping `SceneTree` and `taffy` layout decoupled from GPU
     implementation details.
   - Primary backend is **`wgpu` + `Vello`**, paired with a lightweight
     **fragment-shader fallback** for older mobile GPUs lacking reliable compute
     shader support.
2. **Complex-Script Text Shaping:**
   - Use **`Parley` + `rustybuzz`** (plus `cosmic-text` / `swash` evaluation)
     with glyph atlas caching and multi-script fallback fonts—validated from
     day one with Tamil, Devanagari, Arabic RTL, and emoji goldens.
3. **Empirical Phase 0 Verification:**
   - The Phase 0 desktop spike empirically measures frame time, shader compile
     cost, binary size, and Tamil/Latin/emoji rendering quality before Phase 1
     scene work begins.

## Alternatives Considered

- **`skia-safe` (C++ Skia bindings):** Battle-tested 2D API, but requires heavy
  C++ NDK/Xcode/MSVC/Emscripten builds and increases binary size across all
  targets.

## Consequences

- Pure-Rust Cargo build graph across desktop, Android, iOS (`macos-latest` CI),
  and `wasm32`.
- Requires testing Vello compute shaders vs fragment fallback on older Android
  GLES devices during Phase 3.
