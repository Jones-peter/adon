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

## Renderer evaluation (Phase 0 spike — Open Question O3)

In Phase 0, we benchmark two candidate 2D/GPU stacks side-by-side on our local
Windows harness using an identical test scene (100 rounded cards, shadows,
gradients, Latin + Tamil + emoji text) and evaluate Android/iOS CI buildability:

| Candidate | Key Strengths | Key Trade-offs |
| --- | --- | --- |
| **`wgpu` + Vello (or custom 2D batcher)** | 100% pure Rust, unified Metal/Vulkan/DX12/WebGPU/GL, small binary footprint, clean Android/iOS/WASM cross-builds | Newer 2D ecosystem for subtle filters/shadows; compute shaders need testing on older mobile GPUs |
| **`skia-safe` (Skia C++ bindings)** | Battle-tested 2D quality (used by Android, Chrome, Flutter), complete path/shadow/effect coverage | Heavy C++ cross-compilation across Android/iOS/Windows/WASM and larger binary footprint |

The measured winner will be recorded in **`ADR-0009`** before Phase 1 begins.
See [Hybrid components](hybrid-components.md) for how custom GPU primitives
interoperate cleanly with native OS views (`TextField`, `VideoPlayer`, `MapView`).

## Complex-script text as a headline strength

Many frameworks treat non-Latin scripts as an afterthought. adon makes
**complex-script shaping** a day-one test requirement:

- **Shaping & layout:** Evaluating `rustybuzz`, `parley`, and `cosmic-text` with
  glyph atlas caching and automatic multi-script font fallback.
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
