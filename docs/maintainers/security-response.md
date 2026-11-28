# Security response checklist (maintainers)

Private vulnerability reports arrive via GitHub Private Security Advisories
(or the private security contact listed in `SECURITY.md`).

## SLA targets

| Milestone | Target Window |
| --- | --- |
| Acknowledge receipt to reporter | Within **3 working days** |
| Reproduce, confirm & assign severity | Within **10 working days** |
| Ship patch for high/critical issues | Within **30 days** (immediately if actively exploited) |
| Coordinated public disclosure & CVE/advisory | Within **90 days** max |

## Internal response steps

1. **Confirm & isolate:** Reproduce privately on a private security advisory fork; never push details to public issues, commit messages, or public branches before release.
2. **Assess blast radius:** Check compiler, engine FFI/WASM sandbox, `adon.toml` permission enforcement, and any published official packages.
3. **Prepare fix & regression test:** Verify the failing security test fails before the patch and passes after.
4. **Coordinate release:** Prepare patched CLI/runtime/package release and SHA-256 checksums, plus yank affected registry versions if supply-chain integrity is impacted.
5. **Publish advisory:** Credit reporter (with permission), publish mitigation steps, and update `CHANGELOG.md`.
