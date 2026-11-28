# Rendering, text shaping & accessibility

Because adon does not rely on WebViews, DOM bridges, or Flutter's Dart runtime,
the Rust engine owns the entire visual pipeline from layout to pixels to screen
readers.

## Retained scene & incremental layout

- **Arena-allocated scene tree:** Nodes live in compact contiguous vectors indexed
  by node ID rather than scattered heap pointers, reducing cache misses and
  eliminating per-frame allocations.
- **`taffy` Flexbox & Grid:** Only subtrees dirtied by incoming patches or window
  resizes are re-laid out.
- **Engine-owned physics & motion:** Scroll deceleration, overscroll/bounce,
  pull-to-refresh, and spring animations tick on the engine frame clock—never on
  Python timers.

## Renderer architecture (`ADR-0009`: `wgpu` + Vello)

`adon-engine` isolates all GPU drawing behind an internal **`RenderBackend`**
trait and targets **pure-Rust `wgpu` + `Vello`** (with a lightweight
fragment-shader fallback for older mobile GPUs lacking reliable compute shaders):

- **Pure-Rust cross-compilation:** Unified Metal (iOS/macOS), Vulkan/GLES
  (Android/Linux), DX12 (Windows), and WebGPU/WebGL2 (`wasm32`) builds without
  heavy C++ Skia toolchains.
- **Phase 0 empirical spike:** Benchmarks rounded cards, shadows, gradients,
  and Latin + Tamil + emoji text on our Windows dev harness to validate frame
  times, shader warmup cost, and binary footprint before Phase 1 scene work.

See [Hybrid components](hybrid-components.md) for how custom GPU primitives
interoperate cleanly with native OS views (`TextField`, `VideoPlayer`, `MapView`).

## Complex-script text as a headline strength

Many frameworks treat non-Latin scripts as an afterthought. adon makes
**complex-script shaping** a day-one test requirement:

- **Shaping & layout:** **`Parley` + `rustybuzz`** with glyph atlas caching and
  automatic multi-script font fallback.
- **First-class test coverage:** Every text layout and rendering milestone ships
  with automated golden tests for **Tamil**, **Devanagari**, **Arabic (RTL
  mirroring & bidi)**, mixed scripts, IME composition, and color emoji.

## Accessibility (`AccessKit`)

Accessibility is generated directly from the retained scene tree using
**`accesskit`**—never bolted on separately:

- Semantic roles, labels, values, live announcements, and keyboard tab order
- Minimum **44×44 logical px** touch targets (**48×48** on Android)
- Automatic respect for OS **Reduce Motion** and **Dynamic Type** scaling
- Automated checks via `adon test --a11y`
