# Core components (planned)

Every built-in component shares four design guarantees:

1. **Token-driven styling:** Automatically adapts to Light, Dark, and High-Contrast themes.
2. **Accessible by default:** Emits `AccessKit` roles, labels, focus order, keyboard shortcuts, and minimum **44×44** (**48×48** Android) touch targets.
3. **Platform-native feel:** Respects host scroll physics, overscroll/bounce, safe areas, IME keyboards, and reduced motion.
4. **Complex-script ready:** Built on shaped text supporting Tamil, Devanagari, Arabic (RTL mirroring), and emoji.

## Phase 2 core ~20 component set

### Layout & navigation containers
| Component | Purpose |
| --- | --- |
| `<Screen title='...'>` | Root container for a route screen; manages title, safe area, and scroll/header integration |
| `<Column>` / `<Row>` | Flexbox vertical and horizontal layout containers (`taffy`) |
| `<Split>` | Responsive master-detail layout for tablets, foldables, and desktop |
| `<Stack>` | Push/pop screen navigation layout (`_layout.adon`) |
| `<Tabs>` / `<Tab to='...'>` | Bottom/rail tabbed navigation preserving per-tab stack and scroll state |
| `<Drawer>` | Slide-out or persistent side navigation drawer (`_layout.adon`) |

### Display & media
| Component | Purpose |
| --- | --- |
| `<Text>` | Shaped, multi-script text with dynamic type scaling |
| `<Image>` | Off-thread decoded raster and SVG images (`image`, `resvg`) |
| `<Card>` | Token-styled elevated or outlined surface container |
| `<List items='{x}' item='Card'>` | High-performance virtualized list with `<empty>` and pull-to-refresh (`on_refresh`) |
| `<EmptyState>` | Standard empty/no-results presentation |

### Inputs & interactive controls
| Component | Purpose |
| --- | --- |
| `<Button kind='primary|secondary|ghost'>` | Pressable action button with automatic `loading` spinner support |
| `<TextField>` | Single/multi-line text input with label, inline error, keyboard hint, and autofill |
| `<PasswordField>` | Masked text input with secure toggle and password manager autofill |
| `<SearchField>` | Search input with clear button and debounced `on_change` |
| `<Switch>` | Platform-appropriate boolean toggle |
| `<Checkbox>` | Accessible checkbox with label and indeterminate support |

### Overlays & declarative navigation
| Component | Purpose |
| --- | --- |
| `<Dialog>` | Accessible modal alert or confirmation dialog |
| `<Sheet>` | Native-feel draggable bottom sheet (mobile) / modal panel (desktop/web) |
| `<Link to='/path'>` | Declarative route navigation without Python glue |
