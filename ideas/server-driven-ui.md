# Server-driven UI

- Author: Jones Peter
- Date: 2026-11-28
- Status: open

## The idea

A backend sends compiled or validated `.adon` markup as data and the app
renders it dynamically, letting teams ship layout experiments, promotions, or
urgent fixes without waiting for an app-store release.

## Why it would help

Allows fast iteration on dynamic flows while keeping native engine performance
and platform widgets.

## Open questions

- Which components and actions are explicitly allow-listed on the client?
- How do we guarantee strictly data-only payloads (never arbitrary Python) while
  staying compliant with Apple/Google store rules?
