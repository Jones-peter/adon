# Install the adon SDK

Like Flutter, **adon** is distributed directly from our site as a prebuilt SDK
bundle with built-in channels (`stable`, `beta`, `nightly`), lazy target
artifact caching, and `adon doctor` environment checks.

**App developers never need Rust, `cargo`, or C++ build tools installed** to
build adon apps—only the adon SDK and Python 3.11+. *(Only framework
contributors compiling `adon-engine` from source need Rust.)*

!!! info "Phase 0 Status Notice"
    Prebuilt SDK archives and `https://adon.dev/install.*` URLs go live with
    our public SDK releases (`ADR-0008`). Right now, the repository is in Phase 0
    (planning & architecture docs). You can preview this documentation site
    locally today with `mkdocs serve`.

---

## 1. Install the SDK

=== "Windows (PowerShell)"

    Run the official installer from PowerShell:

    ```powershell
    irm https://adon.dev/install.ps1 | iex
    ```

    **Manual zip install (offline / corporate environments):**

    1. Download `adon-sdk-vX.Y.Z-windows-x86_64.zip` and verify its `SHA-256` checksum against `SHA256SUMS`.
    2. Extract to `%LOCALAPPDATA%\adon\sdk` (avoid paths requiring admin rights or containing spaces).
    3. Add `%LOCALAPPDATA%\adon\sdk\bin` to your User `PATH`.

    *Secondary mirror:* `winget install adon.sdk`

=== "macOS"

    Run the official installer:

    ```bash
    curl -fsSL https://adon.dev/install.sh | sh
    ```

    **Manual archive install:**

    1. Download `adon-sdk-vX.Y.Z-macos-arm64.tar.xz` (Apple Silicon) or `x86_64.tar.xz`.
    2. Verify `SHA-256` against `SHA256SUMS` and extract to `~/adon/sdk`.
    3. Add `export PATH="$HOME/adon/sdk/bin:$PATH"` to `~/.zshrc`.

    *Secondary mirror:* `brew install adon-ui/tap/adon`

=== "Linux"

    Run the official installer:

    ```bash
    curl -fsSL https://adon.dev/install.sh | sh
    ```

    **Manual archive install:**

    1. Download `adon-sdk-vX.Y.Z-linux-x86_64.tar.xz` (or `aarch64.tar.xz`).
    2. Verify `SHA-256` against `SHA256SUMS` and extract to `~/.local/share/adon/sdk`.
    3. Add `export PATH="$HOME/.local/share/adon/sdk/bin:$PATH"` to your shell rc file.

---

## 2. Verify your setup (`adon doctor`)

Run `adon doctor` to check Python, cached SDK artifacts, mobile devices, and
platform toolchains:

```bash
adon doctor
```

Example output on Windows:

```text
Doctor summary (to see all details, run adon doctor -v):
[✓] adon SDK (Channel stable, 0.1.0, on Microsoft Windows 11)
[✓] Python runtime (3.13.7)
[✓] Android toolchain (Android SDK 35, ADB connected)
[!] iOS local Xcode (not installed on Windows — use `adon Go` via QR or `adon build ios --cloud`)
[✓] adon Go companion protocol (LAN + tunnel ready)
```

---

## 3. Target setup

=== "Android + adon Go"

    - **Fastest path:** Install **`adon Go`** on your Android phone, run `adon run`, and scan the QR code—zero Android Studio wait for day-to-day UI/Python changes.
    - **Standalone `.apk` / `.aab` builds:** Run `adon doctor --fix` or install Android SDK Command-Line Tools when ready to run `adon build android`.

=== "iOS (No MacBook Needed)"

    - **Live iPhone testing from Windows or Linux:** Install **`adon Go`** from TestFlight / App Store on your iPhone, run `adon run`, and scan the QR code.
    - **Standalone `.ipa` builds:** Run `adon build ios --cloud` to build and sign static `.pyc` release bundles via remote macOS CI runners. See [adon Go & Mac-less mobile workflow](../architecture/adon-go-and-mobile-workflow.md).

=== "Windows / Desktop & Web"

    - Engine artifacts for Windows/macOS/Linux Desktop and WebAssembly (`wasm32`) download lazily and verify against `SHA-256` the first time you run `adon build desktop` or `adon build web`.

---

## 4. Release channels & upgrades

| Command | Action |
| --- | --- |
| `adon channel` | Show active release channel (`stable`, `beta`, `nightly`) |
| `adon channel beta` | Switch to the `beta` channel |
| `adon upgrade` | Atomically download, `SHA-256`-verify, and apply the latest SDK build on the active channel |
