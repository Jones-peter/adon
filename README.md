# adon

**Build fast, beautiful Android, iOS, Windows/Desktop and web apps in Python.**

adon is an open-source cross-platform app framework. You write logic in Python,
layout in `.adon` markup, style in `.adon.css`, and a Rust engine draws every pixel.

> **Status: Phase 0 (Foundation in progress).**
> Architectural decisions (`ADR-0001`–`ADR-0014`), the initial Rust workspace
> (`adon-compiler`, `adon-engine`, `adon-runtime`, `adon-cli`), the Python
> reactive runtime (`python/adon`), example apps, and hostable docs (`docs/`)
> exist and pass tests locally. GPU rendering, `adon Go`, mobile targets, and
> the package registry follow the [ROADMAP.md](ROADMAP.md).

## The idea in 30 seconds

An adon app is four kinds of file, like Android Studio's XML plus Java split:

| File | Job |
| --- | --- |
| `.adon` | Layout: the structure of a screen or component |
| `.py` | Logic: screens, stores, services |
| `.adon.css` | Style: look, design tokens, themes, motion |
| `adon.toml` | Setup: identity, packages, permissions, network allow-list, build |

`screens/login.adon`

```xml
<Screen title='Sign in'>
  <Column class='page'>
    <TextField id='email' label='Email' keyboard='email' />
    <PasswordField id='password' label='Password' />
    <Text class='error' visible='{error}'>{error}</Text>
    <Button id='sign_in' kind='primary' on_tap='sign_in'>Sign in</Button>
  </Column>
</Screen>
```

`screens/login.py`

```python
from adon import Screen, action, state
from adon.auth import auth

class Login(Screen):
    error = state('')

    @action(once=True)
    async def sign_in(self):
        try:
            await auth.sign_in(
                email=self.ui.email.text,
                password=self.ui.password.text,
            )
            self.go('/')
        except auth.Error as e:
            self.error = str(e)
```

The folder structure is the routing table (`screens/orders/[id].adon` is
`/orders/:id`), and packages install like npm (`adon add adon-auth-supabase`).

## Mobile-First & `adon Go` (No MacBook Needed for Daily iOS Testing)

adon prioritizes **Android and iOS first**, followed by **Windows/Desktop** and
**Web**:

- Run `adon run` on Windows or Linux to start the dev server and print a QR code.
- Scan the QR code with **`adon Go`** (our Expo Go-style companion app for
  Android and iPhone) to get sub-second, state-preserving hot reload over Wi-Fi.
- GitHub Actions `macos-latest` CI builds `adon Go` for iOS (TestFlight) and
  powers `adon build ios --cloud`, so Windows/Linux developers can test on real
  iPhones and ship signed `.ipa` builds without owning a MacBook.

See [docs/architecture/adon-go-and-mobile-workflow.md](docs/architecture/adon-go-and-mobile-workflow.md)
for the full architecture.

## Why another framework

| Goal | How adon does it |
| --- | --- |
| Fast like native & Flutter | Python never draws. A Rust engine owns layout, painting and animation on its own thread, and Python sends small patches. |
| Easy like Android XML | One job per file. No state-management library to pick. Reactivity is automatic. |
| Instant phone preview | `adon Go` hot-reloads `.adon`, `.adon.css`, and `.py` over QR code on Android and iOS without local Xcode. |
| Python end to end | Backend developers build apps with the language they already use, and share models with a JsWeb, FastAPI or Django backend. |
| Secure by default | Permissions and network access are declared in `adon.toml` and enforced at runtime. Third-party native plugins run sandboxed in WASM. |
| An ecosystem | Icons, UI kits, themes, auth and database adapters are packages installed with one command. |

## Try what exists locally today

Requirements: Rust (stable), Python 3.11+, git.

```bash
cargo test --workspace            # run all Rust compiler, engine, runtime & CLI tests
python -m pytest                  # run the Python reactive & runtime tests
cargo run -q -p adon-cli -- check examples/counter
cargo run -q -p adon-cli -- check examples/orders
cargo run -q -p adon-cli -- doctor

# Preview or verify the documentation site:
python -m pip install -r docs/requirements.txt
mkdocs serve            # live preview at http://127.0.0.1:8000
mkdocs build --strict   # verify zero broken links and generate static site/
```

See [docs/contributing/hosting-docs.md](docs/contributing/hosting-docs.md) for
deploying to GitHub Pages, Cloudflare Pages, Netlify, or Vercel.

## Repository map

| Path | Status | What lives here |
| --- | --- | --- |
| `plans/` | Active | Master plan, SDK distribution plan, open questions, requirements, ADRs (`ADR-0001`–`0014`), checklists, Phase 0–7 plans |
| `docs/` | Active | Hostable documentation site (SDK install guide, hybrid components, competitor analysis, Redoc Registry API draft) |
| `rfcs/` | Active | Design proposals for major changes (`0001`–`0003`) |
| `ideas/` | Active | Early, informal ideas not yet ready for RFCs |
| `.github/workflows/` | Active | Rust/Python CI and GitHub Pages docs deployment |
| `crates/` | Phase 0 (Active) | `adon-compiler`, `adon-engine`, `adon-runtime`, `adon-cli` (`adon-lsp`, `adon-wasm` in Phase 5) |
| `python/adon/` | Phase 0 (Active) | Python runtime: `state`, `computed`, `effect`, `batch`, `StateRegistry`, `@action`, `@store`, `Screen`, `AppLoop` |
| `examples/` | Phase 0 (Active) | `counter` and `orders` sample apps passing `adon check` |
| `platforms/` | Planned (Phase 3–6) | `adon-go` (Android & iOS), `android`, `ios`, `desktop`, `web` |

## Contributing

We welcome design feedback, documentation improvements, ideas, and code once
Phase 0 implementation opens. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and
review [plans/00-master-plan.md](plans/00-master-plan.md). Big changes go
through the [RFC process](rfcs/README.md), and half-formed thoughts belong in
[`ideas/`](ideas/README.md). Everyone is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at
your option. Contributions are accepted under the same terms.
