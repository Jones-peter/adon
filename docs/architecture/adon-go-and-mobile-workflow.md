# `adon Go` & Mac-less mobile workflow

Building cross-platform apps should never require owning a MacBook on day one
just to preview UI and Python logic on an iPhone, nor waiting through slow
Gradle/Xcode rebuilds for every screen tweak.

adon solves this with **mobile-first staging (`ADR-0005`)** and an Expo Go-style
companion app called **`adon Go`**.

## How `adon Go` works

1. On your Windows, Linux, or macOS computer, run **`adon run`**.
2. `adon-cli` compiles `.adon` + `.adon.css`, starts a local LAN/tunnel dev
   server, and prints a **QR code** in your terminal.
3. Open **`adon Go`** on your Android phone or iPhone and scan the QR code.
4. `adon Go` already embeds the compiled **Rust engine + CPython runtime +
   core mobile components**, so it downloads only your app's `.adon` layout
   trees, `.adon.css` styles, and `.py` modules—hot-reloading edits in under a
   second while keeping reactive `@store` and screen state intact.

```mermaid
flowchart LR
  DEV["Developer PC (Windows / Linux / macOS)<br/>adon run (QR Dev Server)"] -- "LAN / Encrypted Tunnel<br/>.adon + .adon.css + .py deltas" --> AND["adon Go (Android APK)<br/>Real Android Phone"]
  DEV -- "LAN / Encrypted Tunnel<br/>.adon + .adon.css + .py deltas" --> IOS["adon Go (iOS TestFlight)<br/>Real iPhone (No MacBook Needed)"]
  CI["GitHub Actions (macos-latest CI)<br/>Automated Xcode + CPython iOS Build"] -- "Builds & Tests" --> SIM["iOS Simulator Smoke Suite"]
  CI -- "Publishes Companion App" --> IOS
  CI -- "adon build ios --cloud" --> IPA["Signed Standalone .ipa<br/>Static .pyc Bytecode (3.3.2 Compliant)"]
```

## Zero-MacBook iOS strategy

| Task | How it works without a local MacBook |
| --- | --- |
| **Daily UI & Python testing on real iPhone** | Run `adon run` on Windows, scan QR with **`adon Go` (iOS via TestFlight / App Store)**. Zero Xcode required. |
| **Building & updating `adon Go` itself** | **GitHub Actions `macos-latest`** runners cross-compile `adon-engine`, CPython iOS (PEP 730 / `Python-Apple-support`), and Swift `CAMetalLayer`, run iOS Simulator smoke tests, and upload to TestFlight. |
| **Shipping your standalone production `.ipa`** | Run **`adon build ios --cloud`**, which packages your app + static compiled `.pyc` bytecode on remote macOS runners using CI signing secrets and returns a signed `.ipa`. |

## Apple App Store Guideline 3.3.2 compliance

Apple restricts standalone consumer apps from downloading executable code that
changes an app's primary purpose:

- **`adon Go`** is explicitly a **developer testing sandbox** (analogous to Expo Go)
  used during development against `adon run`.
- **Standalone release apps** built with `adon build ios` / `--cloud` bundle all
  Python code statically as pre-compiled `.pyc` bytecode inside the `.ipa` and
  never download executable Python code over the air.

## When a custom dev build is needed

If your project adds custom Rust/C native plugins or C-extension PyPI packages
not compiled into the standard `adon Go` binary, `adon doctor` and `adon run`
warn clearly so you can build a custom dev client for Android (`adon build android --dev`)
or iOS (`adon build ios --cloud --dev`).
