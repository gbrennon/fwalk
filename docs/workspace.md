# Workspace

The repository is one root package and four workspace members.

## Crates

### `domain`

Pure values and rules shared by the application: document kinds, summaries,
profiles, project identity, rendering budgets, rendered context, and diagnostics.

### `application`

Stable contracts for CLI actions, context rendering, and session-start context.
Errors describe application failures without exposing storage-driver details.

### `infrastructure`

Adapters for the global SQLite store, project identity lookup, agent proxy,
installer, and host-neutral session-start response. Adapter errors stay here.

### `presentation`

Clap command definitions, input handling, and text or JSON output. This crate
consumes ports and does not construct infrastructure adapters.

### Root package

`src/lib.rs` is the composition entrypoint. It creates concrete infrastructure
adapters, injects them into the application service, passes that service to the
presentation runner, and owns process exit handling. `src/main.rs` only calls
`fwalk::run()`.

## Dependency direction

The root depends on all members. Infrastructure and presentation depend on
application and domain. Application depends on domain. Domain depends only on
its serialization library.
