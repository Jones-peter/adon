# Phase 6: Windows / Desktop First-Class Product, Then Web

## Goal

Promote Desktop (starting with **Windows**, alongside macOS and Linux) from an
internal dev harness to a polished first-class app target, and then deliver
Web support (`wasm32` engine + chosen Python strategy from `O4`) so one
codebase runs everywhere.

## Exit Gate

1. Same showcase app runs cleanly with platform-native polish on **Android, iOS, Windows/Desktop (plus macOS/Linux), and Web**.
2. `adon build desktop` produces native installers/executables (Windows `.exe`/MSIX, macOS `.app`/`.dmg` via CI, Linux AppImage/tarball) with multi-window, menu bar, tray, and keyboard shortcut support.
3. `adon build web` produces a deployable web bundle supporting real browser URLs, History API refresh-safe routing, and responsive layout.

## Prerequisites

- Phase 5 exit gate passed.
- Settle **O4** (Web strategy: Pyodide vs server-driven vs both) in an ADR before starting `6.2`.

## Workstreams & Tasks

### 6.1 Windows & Desktop First-Class Target (`platforms/desktop`, `adon-engine`, `adon-cli`)
- [ ] Add desktop-grade OS features to the `winit` shell (`FR-040`): native menus & context menus, multi-window & multi-monitor management, drag-and-drop, native file dialogs, global/local keyboard shortcuts, clipboard integration, system tray, and `persist='secure'` via Windows Credential Manager / OS keyring.
- [ ] Support adaptive `<Split>` master-detail and `@media` desktop breakpoints cleanly.
- [ ] Implement `adon build desktop` packaging installers for Windows, macOS (CI), and Linux.

### 6.2 Web Target (`platforms/web`, `adon-engine`, `adon-cli`, `O4`)
- [ ] Compile `adon-engine` to `wasm32` targeting WebGPU with clean WebGL2 fallback.
- [ ] Integrate Python execution strategy chosen in **O4** (trimmed Pyodide bundle, server-driven WebSocket thin client, or hybrid).
- [ ] Wire browser URL routing, History API (`popstate`), refresh-safe routes, responsive layout, keyboard/screen-reader accessibility, and initial download budget tracking.

## Requirements Covered

- `FR-020`, `FR-022`, `FR-026` (`build desktop`, `build web`), `FR-034`
- `NFR-001`, `NFR-011`, `NFR-013`

## Key Technical Risks

- **R-05:** Web initial download budget under Pyodide vs backend requirement in server-driven mode. Measure and publish bundle sizes transparently.

## Verification Criteria

- Windows, Linux, macOS desktop build smoke tests pass in CI.
- Playwright Web smoke test verifies navigation, History API refresh, dark mode, and responsive layout.
