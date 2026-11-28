# Competitive Analysis & Engineering Lessons

> **Purpose:** This document captures objective observations of leading
> cross-platform frameworks (**Flutter**, **React Native**, **.NET MAUI**, and
> **Kotlin / Compose Multiplatform**) separately from adon's locked architecture
> decisions (`plans/decisions/`). Every observation separates **existing
> advantages**, **known trade-offs**, and **concrete opportunities for adon**—without
> inventing unmeasured benchmark claims.

---

## 1. Flutter (Google)

### Advantages worth learning from
| Feature | Why it is valuable for adon |
| --- | --- |
| **Widget composition** | Small, reusable, composable UI building blocks |
| **Declarative UI** | UI automatically reflects reactive state changes |
| **Hot reload & DevTools** | Sub-second feedback plus memory, CPU, frame, and layout inspection |
| **Custom rendering & animations** | Consistent visual appearance and smooth 60/120 Hz transitions |
| **Accessibility semantics** | Explicit semantics tree so screen readers understand custom UI |
| **Platform channels & adaptive layouts** | Structured native integration and responsive multi-screen layouts |
| **Official site SDK distribution** | Single prebuilt SDK install (`flutter doctor`, channels, `flutter upgrade`, lazy artifact caching) with zero C++ compilation required for app devs |

### Limitations & adon opportunities
| Flutter trade-off | Opportunity for adon |
| --- | --- |
| Custom rendering is the default rather than native OS controls | Formal **hybrid `native` \| `custom` \| `adaptive` component contract** (`ADR-0007`) |
| Runtime & engine add to app bundle size | Modular engine + feature-level stripping & `.pyc` tree shaking |
| Platform integrations can require boilerplate channels | Unified cross-platform plugin/provider contracts + compatibility metadata |
| Custom UI needs deliberate accessibility wiring | Accessibility-first semantics (`AccessKit` + native bridges) + `adon test --a11y` |
| Native platform views introduce z-order/composition complexity | Explicitly engineered hybrid focus, IME, z-order, and gesture arbitration |
| Web output diverges from ordinary DOM expectations | Dedicated, deliberately scoped Web strategy (Open Question `O4`) |
| Deeply nested Dart widget trees + state library choices add learning curve | Simple 4-file split (`.adon`, `.py`, `.adon.css`, `adon.toml`) + built-in reactivity |

**Lesson adopted:** Adopt Flutter's component composition, animation ownership,
DevTools, state-preserving hot reload, and **official site SDK installer /
`doctor` / channels model** (`ADR-0008`) without copying its Dart-only tree.

---

## 2. React Native (Meta)

> **Important technical note:** Modern React Native has moved beyond its legacy
> asynchronous JSON bridge. Its **New Architecture** uses **JSI** (direct C++
> host bindings), the **Fabric** renderer, and **TurboModules**. adon's
> comparisons and benchmarks target modern New Architecture baselines—never the
> deprecated legacy bridge.

### Advantages worth learning from
| Feature | Why it is valuable for adon |
| --- | --- |
| **Component-based architecture & Flexbox** | Familiar mental model and responsive layout (`taffy` in adon) |
| **Fast Refresh** | Preserves component/application state across edits |
| **JSI / Fabric / TurboModules** | Low-overhead runtime-to-native interoperability & lazy module loading |
| **Native components** | Real platform controls where OS feel matters most |
| **TypeScript tooling** | Editor autocomplete and static type checking (matched in adon via `.pyi` generated stubs & `adon-lsp`) |
| **Expo Go workflow** | Instant QR preview on phones without local Xcode/Android Studio (matched in adon via **`adon Go`**) |

### Limitations & adon opportunities
| React Native trade-off | Opportunity for adon |
| --- | --- |
| JS runtime overhead on app threads if abused | Keep Python strictly off the frame loop; measure Python↔Rust call/event latency |
| Native modules require fragmented per-OS glue and manual upgrades | Standard cross-platform plugin contract + typed compatibility metadata + `adon doctor` checks |
| Mixing native and custom-rendered UI lacks a single contract | Unified hybrid component contract (`native` \| `custom` \| `adaptive`) |
| React hooks/memoization/re-render rules add mental overhead | Automatic fine-grained signals (`state`, `@computed`, `@action`) |
| Desktop and Web rely heavily on community/third-party add-ons | Official 6-target architecture (`Android`, `iOS`, `Windows`, `macOS`, `Linux`, `Web`) |

---

## 3. .NET MAUI (Microsoft)

### Advantages worth learning from
| Feature | Why it is valuable for adon |
| --- | --- |
| **Native Handlers architecture** | Maps abstract framework controls cleanly to native platform views and lets developers customize or swap a handler without rewriting the public component API |
| **Single-project structure & shared resources** | Unified manifest, assets, icons, and target configuration (`adon.toml`) |
| **Unified device APIs & dependency injection** | Clean cross-platform sensors/clipboard/storage and testable stores/providers |
| **Hot reload & custom Graphics API** | Fast iteration plus custom canvas/drawing alongside native controls |

### Limitations & adon opportunities
| .NET MAUI trade-off | Opportunity for adon |
| --- | --- |
| Requires learning .NET, C#, and XAML ecosystems | Python-first ergonomics with clean `.adon` + `.adon.css` |
| Official MAUI targets omit Linux desktop and general Web UI | First-class Linux desktop and Web targets in Phase 6 |
| Native handler customization requires deep platform-specific boilerplate | Clean Python/Rust handler override hooks preserving `.adon` markup unchanged |
| Debug vs release performance can diverge sharply | Automated release-mode `adon perf` benchmarks in CI |

**Lesson adopted:** Incorporate **MAUI-style swappable native handlers** into
adon's hybrid component contract (`ADR-0007`).

---

## 4. Kotlin Multiplatform & Compose Multiplatform (JetBrains)

### Advantages worth learning from
| Feature | Why it is valuable for adon |
| --- | --- |
| **Selective code sharing** | Developers choose what to share and can drop to platform-specific code cleanly |
| **Optional native UI & gradual adoption** | Embed shared screens/logic inside existing native apps rather than all-or-nothing rewrites |
| **Coroutines & Flow** | Clean structured concurrency (matched by Python `asyncio` + `AppLoop` + `run_in_thread`) |
| **Strong IDE tooling** | Instant completion, navigation, and multi-target checks |

### Limitations & adon opportunities
| KMP / Compose trade-off | Opportunity for adon |
| --- | --- |
| Gradle multiplatform source sets and Swift/Kotlin interop add configuration complexity | Convention-based 4-file project layout + `adon Go` zero-MacBook QR testing |
| Libraries may support only a subset of targets silently | Explicit package compatibility metadata (`platforms`, `archs`, `min_os`) enforced by `adon add`/`doctor` |
| Compose for Web (Wasm) maturity differs from mobile/desktop | Explicit Web strategy ADR (`O4`) comparing Pyodide/WASM vs server-driven modes |

---

## 5. Combined Takeaways & Top 8 Engineering Priorities

| Capability | Reference Benchmark | How adon Resolves & Combines Them |
| --- | --- | --- |
| **Hybrid UI** | Flutter + MAUI + RN | Formal `native` \| `custom` \| `adaptive` component contract + swappable native handlers (`ADR-0007`) |
| **Runtime efficiency** | RN JSI + Flutter engine | Dedicated Rust frame loop; explicit CI measurements for Python startup, RAM, patch/event latency, async/worker throughput, bundle size, and battery |
| **Package compatibility** | KMP + RN + Cargo | Typed package kinds (`pure-python`, `rust`, `android-native`, `ios-native`, `desktop-native`, `web-wasm`, `multi-platform`) with arch & OS compatibility metadata |
| **Mobile Dev Loop** | Expo Go + Flutter | `adon Go` QR companion app on Android & iOS (built via `macos-latest` CI so Windows devs need zero MacBook) + state-preserving hot reload |
| **SDK Installation** | Flutter site SDK | Prebuilt SDK downloads from `adon.dev/install` with `stable`/`beta`/`nightly` channels, `adon upgrade`, `adon doctor`, and lazy artifact cache (`ADR-0008`) |
| **Accessibility** | All four | Unified `AccessKit` + native accessibility semantics, keyboard traversal, focus/IME parity, high contrast, reduced motion, dynamic type |
| **Desktop parity** | KMP Desktop + native | Dedicated desktop OS APIs (menus, context menus, multi-window, multi-monitor, drag-and-drop, native file dialogs, shortcuts, clipboard, tray) |
| **Platform escape hatches** | KMP + MAUI | Platform rules in `.adon.css`, platform modules, and embedding adon inside existing native Android/iOS apps |

### Priority order inside adon's roadmap
1. **Hybrid component contract** (Phase 2)
2. **Python/Rust bridge performance & runtime telemetry** (Phase 1)
3. **Typed multi-platform package compatibility & security** (Phase 5)
4. **Cross-platform hybrid accessibility** (Phase 2–4)
5. **Desktop-specific OS APIs** (Phase 6)
6. **Deliberate Web execution strategy (`O4`)** (Phase 6)
7. **Native/custom focus, IME & z-order management** (Phase 2–4)
8. **Memory, cold-start & binary size optimization** (Phase 3–4)

!!! note "Honesty on competitive claims"
    Capabilities listed here are **design targets and architectural differentiators**,
    not claimed performance victories. adon will only claim speed or size
    advantages once backed by reproducible, published benchmarks in Phase 7.

## Official Reference Documentation

- [Flutter Architectural Overview](https://docs.flutter.dev/resources/architectural-overview)
- [React Native New Architecture](https://reactnative.dev/architecture/landing-page)
- [.NET MAUI Overview](https://learn.microsoft.com/en-us/dotnet/maui/what-is-maui)
- [.NET MAUI Handlers](https://learn.microsoft.com/en-us/dotnet/maui/user-interface/handlers/)
- [Kotlin Multiplatform Overview](https://kotlinlang.org/docs/multiplatform/kmp-overview.html)
- [Compose Multiplatform Architecture](https://kotlinlang.org/docs/multiplatform/compose-multiplatform-and-jetpack-compose.html)
