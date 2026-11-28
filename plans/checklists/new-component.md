# Checklist: New Built-In UI Component

Use this checklist before shipping any built-in component in `adon-engine` / `adon-compiler`:

- [ ] **Design Tokens Only:** Uses semantic colour, type, spacing, radius, elevation, and motion tokens — zero hard-coded colours or pixel magic numbers.
- [ ] **Theme Coverage:** Verified in Light, Dark, and High-Contrast themes.
- [ ] **Interactive States:** Handles `default`, `hover` (desktop/web), `pressed`, `focused` (visible focus ring), `disabled`, `loading`, and `error` where applicable.
- [ ] **Touch Targets & Sizing:** Interactive hit area meets minimum **44×44** logical px (48×48 on Android); responds gracefully to dynamic type scaling.
- [ ] **Platform Feel:** Follows host platform conventions (scroll physics, haptics hook, keyboard/IME behavior).
- [ ] **Accessibility (`AccessKit`):** Emits accurate role, label, value/state, keyboard navigation order, and screen-reader announcements; passes `adon test --a11y`.
- [ ] **Motion & Reduced Motion:** Uses engine spring/token transitions and includes an explicit `reduce_motion` path.
- [ ] **Internationalization & Scripts:** Correct under Right-to-Left (Arabic) mirroring and complex-script shaping (Tamil, Devanagari).
- [ ] **Compiler Schema & Stubs:** Component name, allowed props, types, and slots registered in `adon-compiler` JSON schema and `.pyi` stub generator.
- [ ] **Visual Goldens & Docs:** Golden image tests captured for core states/themes; component props and examples added to `docs/reference/components.md` and gallery.
