# Hybrid component contract (`native` | `custom` | `adaptive`)

One of the hardest problems in cross-platform frameworks is balancing
**pixel-consistent custom rendering** (like Flutter) with **genuine native OS
controls** (like React Native and .NET MAUI). adon resolves this with an
explicit **Hybrid Component Contract (`ADR-0007`)**.

## Three rendering modes per component

Every built-in and package UI component declares which modes it supports:

| Mode | Behaviour | Best suited for |
| --- | --- | --- |
| **`custom`** | Rendered directly by `adon-engine` (`taffy` + GPU pipeline) | Cards, badges, custom layouts, charts, virtualized lists, animated containers |
| **`native`** | Backed by a host platform widget (`EditText`, `UITextField`, `AVPlayerView`, `MapView`) hosted cleanly in the scene | Rich text inputs/IME/autofill, video players, maps, OS web/payment sheets |
| **`adaptive`** *(default)* | Selects `custom` or `native` per platform and context while keeping one `.adon` & `.py` API | `Button`, `TextField`, `ScrollView`, `Dialog`, `Sheet`, `Switch` |

### Example component mode mapping

| Component | `native` mode | `custom` mode |
| --- | --- | --- |
| `<Button>` | Native OS button surface | Rust GPU-rendered token button |
| `<TextField>` | Native OS text control (full IME, autofill, spellcheck) | Custom Rust-shaped text editor |
| `<ScrollView>` / `<List>` | Native scroll container | Rust GPU virtualized scroll with platform physics |
| `<Chart>` | Native chart wrapper | Custom GPU data visualization |
| `<VideoPlayer>` | Native media player | Native media surface embedded inside custom GPU UI |

## Swappable native handlers (inspired by .NET MAUI)

Components separate their **public `.adon` / `.py` interface** from their
**platform handler**:

- Markup (`<TextField id='email' keyboard='email' />`) and Python
  (`self.ui.email.text`) never change when a handler is customized or swapped.
- Authors and packages can register custom or platform-specific handlers (e.g.,
  swapping a native map or camera preview handler on Android vs iOS) without
  forking core components.

## Mandatory hybrid composition invariants

Mixing native platform views with GPU-rendered widgets breaks in naive engines.
adon enforces five composition guarantees across hybrid subtrees:

1. **Unified focus & keyboard traversal:** `Tab` / `Shift+Tab` and DPAD/screen-reader
   focus move seamlessly between `custom` Rust nodes and hosted `native` views.
2. **IME & selection fidelity:** Soft-keyboard avoidance, cursor rect updates,
   copy/paste menus, and password-manager autofill work without clipping or lag.
3. **Deterministic z-order & clipping:** Custom overlays (`<Dialog>`, `<Sheet>`,
   tooltips) render and intercept pointer events cleanly above native surfaces.
4. **Gesture arbitration:** Parent scroll views, interactive swipe-back, and
   embedded native surfaces (such as maps) coordinate touch ownership cleanly.
5. **Unified accessibility tree:** Both `AccessKit` nodes (for `custom` views)
   and native OS views export into one coherent semantics tree for TalkBack,
   VoiceOver, and Narrator, verified by `adon test --a11y`.

## Selective platform escape hatches & gradual adoption

Inspired by Kotlin Multiplatform:

- **Platform rules without fighting core:** Use `@android`, `@ios`, `@desktop`,
  and `@web` in `.adon.css`, or platform-specific service modules behind a shared
  Python interface—never forcing every screen detail to be identical when native
  conventions differ.
- **Gradual adoption:** Existing native Android (Kotlin) and iOS (Swift) apps
  can embed individual adon screens cleanly without an all-or-nothing rewrite.
