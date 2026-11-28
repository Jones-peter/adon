# Checklist: Public Launch Readiness (Phase 7 Gate)

Tracking checklist from Master Plan Section 12 — every box must be checked
before removing the "pre-alpha" label for public v0.1 launch:

- [ ] **Name Cleared (O1):** PyPI, npm, crates.io, GitHub org, app stores, and trademark search completed.
- [ ] **License Applied (O2):** Chosen license files committed across root and workspace manifests.
- [ ] **Security & Governance Live:** `SECURITY.md` advisory channel, `GOVERNANCE.md`, `CODE_OF_CONDUCT.md`, and `MAINTAINERS.md` active with real contact details (zero `REPLACE_ME` placeholders).
- [ ] **Docs & SDK Install Site Live:** Published at production URL with quick start, Flutter-style SDK download/installers (`install.ps1`, `install.sh`, `.zip`/`.tar.xz`, `SHA256SUMS`, verified `releases.json` channels), tutorials, architecture, API reference, and component gallery.
- [ ] **Browser Playground Live:** `play.adon.dev` allows trying `.adon` + Python in browser with shareable links.
- [ ] **Templates & Showcases:** 6+ starter templates (login, onboarding, dashboard, chat, store, settings) and 3+ real open-source showcase apps passing `adon check` & tests.
- [ ] **Official Packages Signed:** Icon packs (2+), UI kit, themes (3+), auth providers, data adapters published with SHA-256 hashes and provenance.
- [ ] **Honest Public Benchmarks:** Reproducible benchmark repo comparing startup, frame time, memory, and bundle size against Flutter & React Native.
- [ ] **Known Limitations Page:** Honest documentation of current gaps and unsupported scenarios.
- [ ] **Contributor & Community Ramp:** Working < 15-minute setup scripts, `good first issue` backlog, RFC process, Discussions/Discord active.
- [ ] **Telemetry Policy Finalized (O10):** Either disabled completely or strictly opt-in and fully documented.
