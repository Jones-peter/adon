# Visual designer

- Author: Jones Peter
- Date: 2026-11-28
- Status: open

## The idea

A two-way canvas where you drag and configure components and the `.adon` file
updates cleanly, and manual edits to `.adon` update the canvas immediately —
similar to Android Studio's layout editor, built specifically for adon.

## Why it would help

Because `.adon` files hold structure only (never Python logic), a visual tool
can read and write them losslessly without breaking code. Designers and
beginners can build screens visually and hand off idiomatic markup.

## Open questions

- Hosted inside the VS Code extension or shipped as a standalone desktop tool?
- How should mock/preview state be supplied for `{bindings}` at design time?
