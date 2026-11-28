# `adon.toml` reference

`adon.toml` lives at the root of every adon project and configures app identity,
targets, dependencies, providers, declared permissions, network allow-lists, and
deep links.

## Complete annotated example

```toml
[app]
name = "Orders"
id = "com.example.orders"
version = "0.1.0"
targets = ["android", "ios", "web", "desktop"]

[packages]
adon-icons-lucide = "^1.2"
adon-auth-supabase = "^0.4"

[auth]
provider = "adon-auth-supabase"

[data]
adapter = "adon-data-http"

[permissions]
# Every capability is denied until declared with a user-facing reason
# (used to generate Android/iOS privacy strings).
camera = "Scan package QR codes at delivery"
notifications = "Notify drivers when new orders arrive"

[network]
# Outbound domains permitted at runtime (all others fail closed).
allow = ["api.example.com", "auth.example.com"]

[links]
# Generates Android App Links and iOS Associated Domains automatically.
scheme = "orders"
domains = ["orders.example.com"]

[build]
min_android_api = 24
min_ios_version = "15.0"
```

## Validation rules

- **Fail-closed security:** Omitting `[permissions]` or `[network].allow` denies sensitive capabilities and outbound requests by default.
- **No secrets:** API secrets, signing passwords, and database credentials must never appear in `adon.toml`. Use backend tokens or CI environment variables for release signing.
- **Reason strings required:** Permission entries require non-empty explanation strings so mobile store privacy manifests are generated accurately.
