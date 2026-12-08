# fwalk

fwalk is a local-first context store for coding agents. It keeps reusable
instructions, specs, and plans in a user-global SQLite database and renders
explicit profiles for agent work.

## Start here

Follow the [user guide](docs/guide.md) for a complete walkthrough:

- install and initialize fwalk;
- add instructions, specs, and plans;
- create and activate a profile;
- preview and render context; and
- connect a repository to Pi or OMP.

## Documentation

- [Documentation index](docs/README.md) — browse all guides, architecture notes,
  designs, and implementation plans.
- [Development](docs/development.md) — local commands and code boundaries.
- [Workflows](docs/workflows.md) — quality checks and contribution boundaries.
- [Architecture](docs/architecture.md) — runtime flow and safety limits.

## Development

Run the repository quality gate from the root:

```sh
just quality
```
