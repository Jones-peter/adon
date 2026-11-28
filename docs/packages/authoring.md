# Writing a package

Every adon package is described by an **`adon-package.toml`** manifest at the
package root. Packages are scaffolded with `adon package new <name>` (Phase 5).

## Package layout

```text
adon-ui-calendar/
  adon-package.toml
  README.md
  components/
    calendar.adon
    calendar.adon.css
  python/
    adon_ui_calendar/
      __init__.py
  tests/
    test_calendar.py
```

## Example `adon-package.toml`

```toml
[package]
name = "adon-ui-calendar"
version = "0.1.0"
kind = "ui-kit"
description = "Accessible calendar and date-range picker for adon"
license = "MIT OR Apache-2.0"
adon = ">=0.2"
prefix = "kit"

[permissions]
# Empty for pure UI packages; device/network packages must declare explicitly:
# network = ["api.example.com"]

[compatibility]
# Type: pure-python | rust | android-native | ios-native | desktop-native | web-wasm | multi-platform
type = "pure-python"
platforms = ["android", "ios", "windows", "macos", "linux", "web"]
# Optional native-specific constraints:
# archs = ["arm64-v8a", "aarch64-apple-ios"]
# min_android_api = 24
# min_ios_version = "15.0"

[exports]
components = ["components/calendar.adon"]
styles = ["components/calendar.adon.css"]
python = "adon_ui_calendar"
```

## Rules for package authors

1. **Always respect prefix scoping:** Components are invoked as `<kit:Calendar />` so packages never shadow core tags like `<Button>` or collide with other packages.
2. **Never use raw colours or magic sizes:** Read semantic tokens (`$primary`, `$surface`, `$radius`) so your components adapt seamlessly to user themes and dark/high-contrast modes.
3. **Pass the provider contract suite:** Auth, data, storage, push, and payment packages must pass `adon-provider-tests` before publishing.
4. **No install-time code execution:** Packages are declarative manifests + assets + code; nothing runs during `adon add`.
5. **Account security:** Registry publishers require 2FA and release provenance signing.

See [Registry API](../api/index.md) for the planned package registry specification.
