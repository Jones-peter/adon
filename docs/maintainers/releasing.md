# Releasing adon

Releases follow [Semantic Versioning](https://semver.org):

- **Pre-1.0 (`0.x`):** Minor versions may contain breaking changes, always documented with clear migration notes in `CHANGELOG.md`.
- **1.0+:** Strict SemVer; deprecations remain supported for at least two minor releases.

## Release checklist

1. Confirm CI passes across **Linux, macOS, Windows**, and supported Python versions.
2. Run dependency and security audits (`cargo deny check`, `pip-audit`, `adon audit`).
3. Verify `adon perf` benchmarks show no unexplained `> 10%` regressions.
4. Move `[Unreleased]` entries in `CHANGELOG.md` and [Changelog](../changelog.md) under the new version heading with release date and contributor credits.
5. Verify `mkdocs build --strict` builds cleanly.
6. Create and push an annotated tag (`vX.Y.Z`)—only when authorized by the project lead—to trigger `.github/workflows/release.yml` artifact builds, SHA-256 checksums, and provenance generation.
7. Run a clean-machine smoke check (`adon new` → `adon check`) against the published release artifact.
