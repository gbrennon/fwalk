# Development

Install Rust 2024 tooling, `just`, and `actionlint`. Work from the repository
root so Cargo resolves all workspace members.

## Common commands

Initialize the global store:

```text
cargo run -- init
```

Inspect or render selected context:

```text
cargo run -- context preview
cargo run -- context render --format json
```

Run a focused package check without the full gate:

```text
cargo check -p fwalk
cargo test -p application
cargo test -p infrastructure
```

Use `just quality` before submitting a change. It runs formatting, source and
Markdown convention checks, workflow validation, tests, and warnings-denied
Clippy through the same scripts used by Forgejo.

## Change boundaries

Keep one production struct or trait in each implementation file and leave a
blank line between adjacent method definitions. Keep adapters in infrastructure
and application contracts free of SQLite, rusqlite, and filesystem path types.
Do not add repository scanning or generated repository artifacts.
