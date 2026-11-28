# Runs local checks matching CI.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Step($name, [scriptblock]$body) {
  Write-Host "`n==> $name"
  & $body
  if ($LASTEXITCODE -ne 0) { throw "Step failed: $name" }
}

Step 'Rust format'  { cargo fmt --all --check }
Step 'Rust lints'   { cargo clippy --workspace --all-targets -- -D warnings }
Step 'Rust tests'   { cargo test --workspace }
Step 'Python tests' { python -m pytest }
Step 'Examples'     {
  cargo run -q -p adon-cli -- check examples/counter
  if ($LASTEXITCODE -eq 0) { cargo run -q -p adon-cli -- check examples/orders }
}
Step 'Docs'         { mkdocs build --strict -q }
Write-Host "`nAll checks passed."
