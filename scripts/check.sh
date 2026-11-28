#!/usr/bin/env bash
# Runs local checks matching CI.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { echo; echo "==> $*"; }

step "Rust format";  cargo fmt --all --check
step "Rust lints";   cargo clippy --workspace --all-targets -- -D warnings
step "Rust tests";   cargo test --workspace
step "Python tests"; python3 -m pytest
step "Examples";     cargo run -q -p adon-cli -- check examples/counter && cargo run -q -p adon-cli -- check examples/orders
step "Docs";         mkdocs build --strict -q
echo; echo "All checks passed."
