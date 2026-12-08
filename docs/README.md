# Documentation

Start with the [root README](../README.md) for a short introduction, then
follow the [user guide](guide.md) for the complete first-use walkthrough.
This page is the map for deeper topics.

## Start here

- [User guide](guide.md) — install, configure, and use fwalk step by step.
- [Development](development.md) — local setup, common commands, and code boundaries.
- [Workflows](workflows.md) — local quality checks, tests, and review scope.
- [Automation](automation.md) — how scripts and Forgejo quality checks fit together.

## Understand the application

- [Workspace](workspace.md) — crate responsibilities and dependency direction.
- [Architecture](architecture.md) — runtime flow and safety boundaries.
- [Repository-aware agent context](repository-aware-agent-context-design.md) —
  explicit repository-to-profile context selection.
- [Repository-aware agent proxy](repository-aware-agent-proxy.md) — Pi/OMP
  launch behavior and fail-open rules.

## Design references

- [Workspace architecture design](workspace-architecture-design.md)
- [Repository-aware context design](repository-aware-agent-context-design.md)
- [Repository-aware proxy design](repository-aware-agent-proxy.md)

## Implementation plans

- [Workspace architecture plan](workspace-architecture-plan.md)
- [Repository-aware context plan](repository-aware-agent-context-plan.md)
- [Repository-aware proxy plan](repository-aware-agent-proxy-plan.md)

## Host boundary

- [Host protocol](../HOST_PROTOCOL.md) — verified limits of session-start integration.

## Reading order

1. Follow the [root tutorial](../README.md) and [user guide](guide.md).
2. Read [Workspace](workspace.md) and [Architecture](architecture.md).
3. Use [Development](development.md) and [Workflows](workflows.md) when changing code.
4. Read the design and plan documents for a specific subsystem.
