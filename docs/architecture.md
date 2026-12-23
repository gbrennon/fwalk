# Architecture

fwalk is a local-first CLI that stores instructions, specs, plans, and repository
guidance in one user-global SQLite database. It renders only documents selected
by an explicitly named profile or an explicit repository-to-profile mapping.
The repository remains untouched by artifact authoring and agent launch.

## Layers

- `domain` owns document kinds, rendering values, profiles, and diagnostics.
- `application` owns storage and repository-identity ports plus cwd-aware agent
  context selection.
- `infrastructure` implements SQLite, filesystem, installer, repository, host,
  proxy, and isolated capability-verification adapters.
- `presentation` owns Clap parsing, command dispatch, and CLI output.
- The root package composes the layers and starts the binary.

The current CLI composition root wires concrete infrastructure adapters from the
presentation crate. The architecture contract is enforced at application ports;
the documentation does not claim that presentation is free of all concrete
adapter imports.

## Runtime flow

The canonical broker flow is:

```text
fwalk exec [--profile NAME] -- AGENT [ARGS...]
  -> resolve cwd and repository mapping through ApplicationService
  -> render the selected profile through StoragePort
  -> write non-empty context to a private temporary file
  -> launch AGENT with --append-system-prompt and the original arguments
```

With no explicit profile, a repository launch uses only its canonical Git-root
mapping. The global active profile is not a fallback. `fwalk proxy` remains the
hidden compatibility command used by installed Pi and OMP shims.

`fwalk verify --json` creates an isolated temporary database and Git repository,
launches the real fwalk binary against a fake agent, and emits a stable JSON
report. The report proves artifact selection, delivery before the fake agent's
first repository-tool event, stream forwarding, numeric exit status, prompt-file
cleanup, and repository immutability. It explicitly marks real Pi/OMP model
injection as unproven.

## Safety boundaries

- Profile membership is the only automatic document selection mechanism.
- Rendering preserves profile order and category/title delimiters.
- Missing, locked, corrupt, or over-budget stores produce empty context and a
  diagnostic rather than partial context.
- Unlinked repository launches produce a `project_unlinked` diagnostic and start
  without injected context.
- Authoring commands modify only the global database and its configured data
  directory.
- The broker does not write specs, plans, instructions, or prompt files into the
  current repository.
- Real host session-start support requires a host-specific harness that proves
  delivery into system context before the first repository tool event.
