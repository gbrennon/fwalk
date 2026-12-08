# Workflows

Local and Forgejo checks use the same strict shell scripts. Just recipes are
thin aliases; workflow YAML only selects events, setup, and script invocations.

## Local checks

Run focused checks while editing:

- `just fmt` checks rustfmt.
- `just rust-conventions` checks production Rust file shape and method spacing.
- `just markdown` checks Markdown line and size limits.
- `just test` runs the workspace tests.
- `just clippy` runs warnings-denied Clippy.
- `just quality` runs the complete local gate.

The Forgejo quality workflow runs these scripts on pushes to `main` and pull
requests. It also validates workflow syntax through `actionlint`.

## Test boundaries

Domain behavior tests stay inline in their implementation files. Application
tests live under `crates/application/tests` and mirror production paths; each
scenario creates its own fake outbound port. Infrastructure tests use temporary
real SQLite and filesystem fixtures. Root integration tests exercise the
assembled binary only.

## Review scope

The workspace refactor does not modify repository files at runtime and does not
claim host interception until the selected host's protocol and event ordering
are proven.
