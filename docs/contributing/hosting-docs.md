# Hosting & previewing these docs

This documentation site is built with **MkDocs** and **Material for MkDocs**,
producing a pure static HTML/CSS/JS site in `site/` that can be hosted anywhere
with zero backend servers.

## Preview locally

```bash
python -m pip install -r docs/requirements.txt
mkdocs serve
```

Open `http://127.0.0.1:8000` in your browser. Edits inside `docs/` and
`mkdocs.yml` reload live.

## Build & verify strictly

Always run strict verification before committing documentation changes:

```bash
mkdocs build --strict
```

Strict mode fails immediately on any broken internal link, missing navigation
page, or invalid configuration. The static site output is written to `site/`.

---

## Hosting options

=== "GitHub Pages (pre-configured)"

    The repository includes `.github/workflows/docs.yml`, which automatically
    builds with `mkdocs build --strict` and deploys `site/` to GitHub Pages on
    every push to `main`.

    1. Push your repository to GitHub.
    2. Replace `OWNER` in `mkdocs.yml` (`site_url`, `repo_url`, `repo_name`) with your GitHub username or organization.
    3. Open **Settings → Pages** in your GitHub repository and set **Source** to **GitHub Actions**.
    4. Push to `main` (or trigger the **Docs** workflow manually via `workflow_dispatch`).

=== "Cloudflare Pages"

    - **Build command:** `pip install -r docs/requirements.txt && mkdocs build --strict`
    - **Build output directory:** `site`
    - **Environment variable:** `PYTHON_VERSION=3.12`

=== "Netlify"

    - **Build command:** `pip install -r docs/requirements.txt && mkdocs build --strict`
    - **Publish directory:** `site`

=== "Vercel / Any static web server"

    Run `mkdocs build --strict` in CI or locally and upload the generated
    `site/` directory to Vercel, S3/CloudFront, Nginx, or Caddy.
