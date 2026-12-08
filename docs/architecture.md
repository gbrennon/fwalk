# Architecture

Fwalk is a local-first CLI that stores instructions, specs, and plans in one
user-global SQLite database. It renders only documents selected by an explicitly
active profile.

## Layers

- `domain` owns document kinds, rendering values, profiles, and diagnostics.
- `application` owns ports and application-facing errors.
- `infrastructure` implements SQLite, filesystem, installer, repository, host,
  and proxy adapters.
- `presentation` owns Clap parsing and CLI output.
- The root package composes the layers and starts the binary.

Dependencies point inward. Domain has no adapter dependencies. Application
contracts do not mention SQLite, rusqlite, or filesystem path types. Presentation
uses application ports and domain values; it never imports infrastructure.

## Runtime flow

The CLI parses a command, resolves the global database location, and invokes an
application port. Infrastructure opens the database and maps adapter failures to
an application error or a fail-open rendering diagnostic.

Session-start support uses a host-neutral adapter. It validates the event, asks
the renderer for the active profile, and returns context without touching the
repository. Host protocol validation is required before claiming end-to-end
injection.

## Safety boundaries

- Profile membership is the only automatic selection mechanism.
- Rendering preserves profile order and category/title delimiters.
- Missing, locked, corrupt, or over-budget stores produce empty context and a
  diagnostic rather than partial context.
- Authoring commands modify only the global database and its configured data
  directory.
