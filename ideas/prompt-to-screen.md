# Prompt to screen

- Author: Jones Peter
- Date: 2026-11-28
- Status: open

## The idea

Describe a screen in plain words (for example `adon gen "login screen with OTP"`)
and generate idiomatic `.adon`, `.py`, and CSS files that reuse the project's
own design tokens and installed components.

## Why it would help

Dramatically accelerates prototyping and leverages adon's clean 4-file split,
JSON schemas, and `llms.txt` spec.

## Open questions

- Built-in CLI feature, official optional package, or exposed strictly via `adon mcp`?
- Local models vs user-configured API keys?
- How do we automatically validate generated files with `adon check` and tests?
