# Security policy

adon targets mobile, web, and desktop devices and installs third-party
packages, so security is a first-class design requirement.

## Reporting a vulnerability

**Please do not open a public issue.** Use GitHub's private reporting:
go to the repository's **Security** tab, then **Report a vulnerability**. If you
cannot, email `security@REPLACE_ME.example` (replace placeholder before launch).

Include what you found, how to reproduce it, the affected version, and the
impact you expect. A minimal proof of concept helps.

## Response targets

| Step | Target |
| --- | --- |
| Acknowledge your report | within 3 working days |
| Confirm and assess severity | within 10 working days |
| Ship a fix for high-severity issues | within 30 days (sooner if actively exploited) |
| Publish an advisory and credit you | with the fix, if you want credit |

We ask for **90 days** of coordinated disclosure at most.

## Supported versions

| Version | Supported |
| --- | --- |
| `main` (pre-alpha) | Fixes land here first |
| Latest release (once published) | Yes |
| Older `0.x` releases | No, upgrade to latest |

After 1.0, the latest minor of the current and previous major will receive fixes.

## Scope

In scope: the compiler, engine, CLI, Python runtime, native bridge, build
tooling, the package manager and registry protocol, the permission model, and
official packages.

Of special interest:

- sandbox or permission bypass (a package using a capability or domain it did not declare)
- package install/update tampering (typosquatting, dependency confusion, hash mismatch bypass)
- code execution through crafted `.adon`, `.css`, or `adon.toml` files
- leaks of secrets, credentials, or user data
- memory-safety problems in `unsafe` Rust or FFI code

Out of scope: vulnerabilities in third-party packages not maintained by this
project (report to their authors), denial of service requiring unrealistic
resources, and issues requiring a rooted or jailbroken device.

## Safe harbour

If you act in good faith, avoid privacy violations and service disruption, and
give us reasonable time to fix the issue, we will not pursue legal action and
will work with you to resolve it.

## For maintainers

See `docs/maintainers/security-response.md` for the internal response checklist.
