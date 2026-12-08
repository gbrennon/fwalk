# Fwalk Workspace Architecture Implementation Plan

> **For agentic workers:** Execute each task through the repository maintenance loop
> on `feat/workspace-architecture`; keep the open CLI PR and dirty project
> context worktree separate.

**Goal:** Make fwalk a root application package with four focused workspace
crates, script-backed Forgejo automation, one Rust struct per file, and concise
high-level documentation.

**Architecture:** The root `fwalk` package is the composition root. Domain owns
concepts, application owns use cases and ports, infrastructure implements
external adapters, and presentation owns the CLI. The root `src/main.rs`
assembles the four crates.

**Tech Stack:** Rust 2024, Cargo workspace, Clap, rusqlite, Forgejo Actions,
Bash scripts, Just, actionlint.

## Global Constraints

- The root package is named `fwalk` and owns the final `src/main.rs` entrypoint.
- Workspace members are `domain`, `application`, `infrastructure`, and `presentation`.
- Presentation owns all CLI parsing and command execution.
- Workflow YAML and local actions delegate behavior to versioned shell scripts.
- Each Rust source file contains at most one struct declaration.
- Maintained Markdown files stay below 200 lines and avoid wide tables.
- Preserve current user-visible behavior and the host-neutral interception seam.
- Do not modify the open CLI PR or dirty `feat/project-context-integration` worktree.

---

## Workspace and domain tasks

### Task 1: Create the root package and crate manifests

**Files:** root `Cargo.toml`, root `src/main.rs`, root `src/lib.rs`,
`crates/*/Cargo.toml`, crate module initializers.

- Convert the virtual manifest into the `fwalk` package plus workspace.
- Add four members with inward dependency direction.
- Keep root dependencies limited to the four workspace crates.
- Add minimal crate roots that compile before moving implementation types.
- Add root composition functions with explicit concrete dependencies.
- Run `cargo check --workspace` and commit the manifest/scaffold slice.

### Task 2: Move domain types into `crates/domain`

**Files:** `crates/domain/src/**/*.rs`, domain tests, imports in callers.

- Move document, profile, rendering, diagnostic, and domain error types.
- Move `ProjectIdentity` into a domain value-object file and define a
  domain-owned validation error; do not return infrastructure `StoreError`.
- Relocate identity cases to domain tests; keep persistence and rendering cases
  with the infrastructure implementation.
- Place each struct in a snake-case file named after its type.
- Keep domain free of filesystem, SQLite, Clap, and host dependencies.
- Preserve constructors, accessors, ordering, budget, and fail-open rules.
- Put domain behavior tests in `#[cfg(test)]` modules in the same implementation
  file; do not create a flattened domain test directory.
- Move or add focused domain tests and run the domain package tests.
- Run the Rust file-convention script on changed files and commit.

### Task 3: Move use cases and ports into `crates/application`

**Files:** `crates/application/src/**/*.rs`, application tests, root imports.

- Move renderer orchestration and session-start ports behind domain contracts.
- Keep application code independent of SQLite, filesystem paths, Clap, and host
  protocol details.
- Use explicit port traits for storage, profile selection, and context rendering.
- Define application-owned errors and storage/profile/project ports; no
  application signature may expose `StoreError` or infrastructure types.
- Keep `ContextRenderer` and `SessionStartContextPort` behavior while making
  their result types and failures application-owned.
- Put application tests under `crates/application/tests/` with paths mirroring
  the tested `src/` file and directory structure.
- Inject port dependencies as fixtures; each scenario constructs its own fake
  port fixture instead of using shared or global mocks.
- Run application tests and workspace compilation, then commit.

## Adapter and presentation tasks


### Task 4: Move adapters into `crates/infrastructure`

**Files:** `crates/infrastructure/src/**/*.rs`, infrastructure tests, manifests.

- Move SQLite storage, path resolution, repository identity, installer, host,
  and proxy adapters behind application ports.
- Keep adapter-specific errors and protocol validation in infrastructure.
- Split `StoreError` and `Store` into named infrastructure files; keep project
  profile mapping, link/unlink behavior, and independent project rendering.
- Relocate SQLite, path, host, proxy, installer, repository, and project
  tests to infrastructure; keep only assembled binary tests at the root.
- Preserve global path permissions, transactional writes, and fail-open behavior.
- Keep adapter tests using temporary fixtures and injected paths.
- Run infrastructure tests, then commit the adapter slice.

### Task 5: Move CLI into `crates/presentation` and compose from root

**Files:** `crates/presentation/src/**/*.rs`, CLI tests, root `src/main.rs` and
`src/lib.rs`.

- Move all Clap argument types, command routing, output formatting, and CLI
  execution into presentation.
- Make presentation depend on application and domain contracts, not SQLite.
- Remove the stale duplicate `cli_args.rs` `Cli`; retain one parser definition.
- Inject application ports/services into `CliRunner`; presentation must not
  import SQLite, `Store`, installer, proxy, or repository adapter types.
- Keep `cli_installation.rs` at the root because it exercises the assembled
  `CARGO_BIN_EXE_fwalk` binary.
- Make root `src/main.rs` construct infrastructure adapters, application
  services, and the presentation runner.
- Preserve command names, output formats, installer behavior, and exit codes.
- Run all CLI and integration tests, then commit.

## Automation and documentation tasks

### Task 6: Add script-backed workflows and actions

**Files:** `scripts/*.sh`, `.forgejo/workflows/*.yml`, `.forgejo/actions/**`,
`justfile`.

- Add strict-mode scripts for format, test, Clippy, workflow lint, Rust file
  conventions, and Markdown shape checks.
- Keep workflow YAML thin: checkout, setup, and invocation of scripts.
- Add local composite actions only for shared setup or repeated script calls.
- Make Just recipes call the same scripts used by Forgejo Actions.
- Run shell syntax checks and actionlint, then commit automation separately.

### Task 7: Write concise architecture documentation

**Files:** `docs/architecture.md`, `docs/workflows.md`, `docs/workspace.md`,
`docs/development.md`.

- Replace implementation-heavy descriptions with responsibilities, boundaries,
  dependency direction, runtime flow, and supported local commands.
- Keep each file below 200 lines and every line below the repository limit.
- Prefer paragraphs and bullets; use only narrow tables when necessary.
- Validate links, line counts, and Markdown shape, then commit docs separately.

### Task 8: Run the complete gate and open the Codeberg PR

- Run `cargo fmt --all -- --check`.
- Run `cargo test --workspace`.
- Run `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- Run `actionlint .forgejo/workflows/*.yml`.
- Run the Rust file-convention and Markdown-shape scripts.
- Verify the branch contains the current accepted base and has no unrelated
  changes, push it, and open a Codeberg PR with scope and validation.
- Wait for review and CI before merging; remove only the merged branch and its
  clean worktree after the post-merge checks reach a terminal state.
