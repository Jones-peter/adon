# Checklist: Cutting a Release

Follow for `v0.x.y` and `v1.x.y` releases once implementation releases begin:

- [ ] **Scope & Versioning:** Version bump matches SemVer (`0.x` breaking changes include migration notes; `1.x+` strictly SemVer).
- [ ] **Quality Gate:** Full CI green across Linux, macOS, Windows, and Python matrix (`3.11`–`3.14`).
- [ ] **Security & Dependency Audit:** `cargo deny check`, `pip-audit`, and `adon audit` pass with zero unaddressed advisories or unapproved licenses.
- [ ] **Performance Gate:** `adon perf` suite run in release mode; no unexplained > 10% regression vs previous release.
- [ ] **Docs & Changelog:** `CHANGELOG.md` and `docs/changelog.md` updated from `[Unreleased]` to `[vX.Y.Z]` with date and contributor credits; `mkdocs build --strict` passes.
- [ ] **Tag & Artifacts:** Annotated signed tag `vX.Y.Z` pushed only on explicit owner instruction; CLI/SDK archives (`.zip`/`.tar.xz`), lazy engine artifacts, `SHA256SUMS`, updated `releases.json` channel pointers, and provenance attested.
- [ ] **Post-Release Verification:** Clean-machine SDK install (`install.ps1`/`install.sh` → `adon doctor` → `adon new` → `adon check`) and `adon upgrade` verified against published release; docs site live on GitHub Pages.
