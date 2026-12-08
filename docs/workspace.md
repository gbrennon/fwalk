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

Clap command definitions, input handling, text or JSON output, and the runtime
composition root. It constructs infrastructure adapters and invokes application
ports through `CliRunner`.

### Root package

The root package contains only the binary entrypoint. `src/main.rs` calls
`presentation::run()` and owns no adapter construction or process error logic.

## Dependency direction

The root depends only on presentation. Presentation depends on infrastructure,
application, and domain. Infrastructure and application depend on domain;
infrastructure also implements application ports.
