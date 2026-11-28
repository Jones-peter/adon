# Issue triage & labels

Consistent triage keeps contributors unblocked and priorities visible.

## Label groups

| Group | Labels |
| --- | --- |
| **Type** | `bug`, `feature`, `docs`, `question`, `rfc`, `idea`, `roadmap` |
| **Area** | `area/compiler`, `area/engine`, `area/runtime`, `area/cli`, `area/packages`, `area/routing`, `area/ui`, `area/docs`, `area/ci` |
| **Platform** | `platform/android`, `platform/ios`, `platform/web`, `platform/desktop` |
| **Priority** | `p0-critical`, `p1-high`, `p2-normal`, `p3-low` |
| **Status** | `needs-triage`, `needs-info`, `confirmed`, `blocked`, `wontfix`, `duplicate` |
| **Community** | `good first issue`, `help wanted`, `security`, `breaking` |

## Triage workflow

1. New issues enter with `needs-triage`.
2. Within **3 working days**, a triager or maintainer verifies reproduction details, assigns `area/*`, `platform/*`, and priority, and moves status to `confirmed` or `needs-info`.
3. Usage questions move to GitHub Discussions (**Q&A**); early unrefined proposals move to `ideas/`.
4. Any report touching vulnerabilities is immediately hidden/moved to private security advisory flow (never left public).
5. `needs-info` issues close automatically after 14 days without reply and reopen immediately if the reporter responds.
