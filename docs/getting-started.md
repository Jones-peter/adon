# Getting started

!!! note "Phase 0 Status"
    Right now, the repository contains the complete **architecture specifications,
    planning documents (`plans/`), RFCs (`rfcs/`), and this hostable documentation
    site (`docs/`)**. The `adon` CLI and `adon Go` workflows shown below describe
    the Phases 0–4 developer experience we are building.

## Preview or host these docs today

You can browse or serve this documentation site locally right now with Python
and MkDocs:

```bash
python -m pip install -r docs/requirements.txt
mkdocs serve            # live reload at http://127.0.0.1:8000
mkdocs build --strict   # verify zero warnings and output static site/
```

See [Hosting these docs](contributing/hosting-docs.md) for deploying `site/` to
GitHub Pages, Cloudflare Pages, Netlify, or Vercel.

---

## Target developer experience (Phases 0–4)

### 1. Create and validate a project

```bash
adon new myapp
cd myapp
adon check
```

`adon check` validates `.adon` markup, `.adon.css` tokens, and `adon.toml`,
catching typos or forbidden `<script>` tags with actionable compiler hints:

```text
screens/login.adon: error at 4:5: `Buton` is not a known component
  help: did you mean `Button`?
```

### 2. Write a Counter screen in paired files

=== "screens/index.adon"

    ```xml
    <Screen title='Counter'>
      <Column class='page center'>
        <Text id='label' class='title'>Count: {count}</Text>
        <Button id='inc' kind='primary' on_tap='increment'>
          Add one
        </Button>
      </Column>
    </Screen>
    ```

=== "screens/index.py"

    ```python
    from adon import Screen, action, state

    class Index(Screen):
        count = state(0)

        @action
        def increment(self) -> None:
            self.count += 1
    ```

=== "screens/index.adon.css"

    ```css
    .page {
      padding: 24;
      gap: 16;
    }
    ```

### 3. Scan QR in `adon Go` for live hot reload

```bash
adon run
```

Open **`adon Go`** on your Android phone or iPhone and scan the QR code printed
in the terminal. Saving `.adon`, `.adon.css`, or `.py` files updates the app in
under a second while keeping reactive `@store` and screen state intact—with zero
MacBook required for iPhone previewing.

## Next steps

- Review the Flutter-style [Install SDK](install/index.md) plan (zero local Rust required for app devs)
- Learn [The four files](concepts/four-files.md)
- Read [Hybrid components](architecture/hybrid-components.md) & [adon Go & Mac-less mobile workflow](architecture/adon-go-and-mobile-workflow.md)
- Read [State and actions](concepts/state-and-actions.md)
- Review [Roadmap](roadmap.md) and [Open decisions](open-decisions.md)
