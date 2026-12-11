# fwalk

fwalk is a local-first context store and process broker for coding agents. It
keeps reusable instructions, specs, plans, and repository guidance in a
user-global SQLite database and renders explicit profiles for agent work.

## Start here

Follow the [user guide](docs/guide.md) for a complete walkthrough:

- install and initialize fwalk;
- add instructions, specs, plans, and repository guidance;
- create and activate a profile;
- preview and render context;
- launch an agent through `fwalk exec` without repository artifacts; and
- connect a repository to Pi or OMP.

## Documentation

- [Documentation index](docs/README.md) — browse all guides, architecture notes,
  designs, and implementation plans.
- [Development](docs/development.md) — local commands and code boundaries.
- [Workflows](docs/workflows.md) — quality checks and contribution boundaries.
- [Architecture](docs/architecture.md) — runtime flow and safety limits.

The machine-readable verifier is available with:

```sh
fwalk verify --json
```

It proves the isolated process-proxy contract without modifying a real
repository or host installation.

## Development

Run the repository quality gate from the root:

```sh
just quality
```
