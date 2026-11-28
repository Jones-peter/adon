# Flutter-Style SDK Distribution & Site Release Plan

> **Related:** `plans/decisions/ADR-0008-flutter-style-sdk-distribution.md`, `docs/install/index.md`
> **Tag:** `[LOCKED]` (Master Plan L15)

## 1. Core Goal: Zero Rust Toolchain for App Developers

Just like **Flutter** ships a single SDK archive from its own site so app
developers never compile the C++ engine from source, **adon** separates
**framework contributors** (who build Rust crates from source) from **app
developers** (who install the prebuilt SDK from our site and write only Python,
`.adon`, `.adon.css`, and `adon.toml`).

- **App developers need:** the `adon` SDK installed from `adon.dev/install` + Python 3.11+ (or bundled runtime). **Zero `rustc`, `cargo`, or C++ build tools required.**
- **Framework contributors need:** Rust stable, Python 3.11+, git.

---

## 2. Official Site Installers & Archives (`adon.dev/install`)

Our documentation site hosts first-party install instructions, one-line
installers, and downloadable `.zip` / `.tar.xz` archives with verified
`SHA-256` checksums:

### Primary Installation (Our Site)
- **Windows (PowerShell):**
  ```powershell
  irm https://adon.dev/install.ps1 | iex
  ```
- **macOS & Linux (Bash/Zsh):**
  ```bash
  curl -fsSL https://adon.dev/install.sh | sh
  ```
- **Manual Offline Archives:**
  - `adon-sdk-vX.Y.Z-windows-x86_64.zip`
  - `adon-sdk-vX.Y.Z-macos-arm64.tar.xz` / `x86_64.tar.xz`
  - `adon-sdk-vX.Y.Z-linux-x86_64.tar.xz` / `aarch64.tar.xz`
  - Accompanied by signed `SHA256SUMS` and `SHA256SUMS.sig`.

### Secondary Package-Manager Mirrors (Optional Convenience)
- Windows: `winget install adon.sdk`
- macOS / Linux: `brew install adon-ui/tap/adon`
- Python CLI wrapper: `pipx install adon-cli` (pulls or locates the active SDK cache cleanly)

---

## 3. SDK Directory Layout & Lazy Artifact Caching

Inspired directly by Flutter's `flutter/bin/cache/artifacts/`, the installed SDK
stays small at download time and fetches target engine artifacts lazily on
first build/use:

```text
~/.adon/                                # (or %LOCALAPPDATA%\adon\sdk on Windows)
  bin/
    adon(.exe)                          # Prebuilt CLI + compiler + LSP binary
  runtime/
    python/                             # Pure Python runtime, testing helpers, templates
  schemas/
    llms.txt                            # Machine-readable AI spec & component JSON schemas
  cache/
    artifacts/                          # Lazily downloaded & SHA-256 verified on demand:
      android-arm64/                    # Prebuilt adon-engine.so + embedded CPython Android bundle
      ios-arm64/                        # Metadata & stubs (remote --cloud / macOS CI handles .ipa)
      windows-x86_64/                   # Desktop engine binary
      web-wasm32/                       # WASM engine + Web runtime bundle
  channels/
    active.json                         # Tracks active channel + installed commit/version
```

**Why lazy caching matters:** A Python developer building Android apps never
downloads WebAssembly or desktop packaging artifacts until they actually run
`adon build web` or `adon build desktop`.

---

## 4. Release Channels & `releases.json`

Mirroring Flutter's channel model, adon publishes three release channels driven
by a signed JSON index (`https://dl.adon.dev/releases.json` backed by GitHub
Releases + CDN):

| Channel | Stability | Audience | Cadence |
| --- | --- | --- | --- |
| **`stable`** *(default)* | Signed SemVer releases passing full CI + mobile smoke + `adon perf` gates | Production app teams | Scheduled milestones & security patches |
| **`beta`** | Feature-frozen release candidates soaking before `stable` promotion | Early adopters testing upcoming features | Pre-release milestones |
| **`nightly`** | Automated signed builds from `main` | Contributors & framework testers | Daily (when `main` advances) |

### Channel Schema (`releases.json` draft)
```json
{
  "base_url": "https://dl.adon.dev/releases",
  "channels": {
    "stable": "0.1.0",
    "beta": "0.2.0-beta.1",
    "nightly": "0.2.0-nightly.20261128"
  },
  "releases": [
    {
      "version": "0.1.0",
      "channel": "stable",
      "release_date": "2026-12-01T00:00:00Z",
      "archive": "adon-sdk-v0.1.0-windows-x86_64.zip",
      "sha256": "...",
      "platform": "windows-x86_64"
    }
  ]
}
```

---

## 5. CLI SDK Lifecycle Commands

| Command | Behaviour |
| --- | --- |
| `adon channel` | Lists current channel (`* stable`, `beta`, `nightly`) |
| `adon channel <name>` | Switches channel and pulls latest verified channel manifest |
| `adon upgrade` | Downloads new SDK archive + artifact manifest, verifies `SHA-256`, swaps atomically, and rolls back automatically on error |
| `adon doctor` | Flutter-style diagnostic checklist inspecting Python, SDK cache, Android SDK/ADB, `adon Go` connectivity, optional macOS/Xcode or `--cloud` status, and desktop/web toolchains |

Example `adon doctor` target UX:

```text
Doctor summary (to see all details, run adon doctor -v):
[✓] adon SDK (Channel stable, 0.1.0, on Microsoft Windows 11)
[✓] Python runtime (3.13.7)
[✓] Android toolchain (Android SDK 35, ADB connected)
[!] iOS local Xcode (unavailable on Windows — use `adon Go` via QR or `adon build ios --cloud`)
[✓] adon Go companion protocol (LAN + tunnel ready)
```

---

## 6. CI Release Pipeline Plan

1. **Tag / Trigger:** Maintainer pushes signed tag `vX.Y.Z` (`stable`/`beta`) or nightly cron runs.
2. **Cross-Platform Matrix:**
   - `windows-latest` → `x86_64-pc-windows-msvc` + `aarch64-pc-windows-msvc`
   - `ubuntu-latest` → `x86_64-unknown-linux-gnu` + `aarch64-unknown-linux-gnu`
   - `macos-latest` → `aarch64-apple-darwin` + `x86_64-apple-darwin` + Android/iOS engine artifacts
3. **Verification Gate:** `cargo test`, `pytest`, `adon check` on examples, `adon perf`, `cargo deny`, `pip-audit`, and `mkdocs build --strict` must all pass before publishing.
4. **Sign & Publish:** Generate `SHA256SUMS`, attest build provenance, upload archives to GitHub Releases + CDN, update `releases.json`, and redeploy `docs/` with updated install links.
