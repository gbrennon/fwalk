# Fwalk Workspace Architecture Design
Scope: Reshape the fwalk workspace, automation, source-file conventions, and docs.

## Goal

Restructure fwalk as a root application package with focused workspace crates,
script-backed Forgejo automation, one Rust struct per file, and concise
high-level architecture documentation.

## Workspace shape

The repository root becomes the `fwalk` package and the final composition root.
Its `src/main.rs` starts the application and depends on the workspace members:

- `crates/domain`: document, profile, rendering, and domain error concepts.
- `crates/application`: use cases and inbound/outbound ports.
- `crates/infrastructure`: SQLite, filesystem, installer, host, and proxy
  adapters implementing application ports.
- `crates/presentation`: CLI parsing, command execution, and output rendering.

The root package depends on all four members. Presentation owns the CLI; the
root package only composes the application and starts it. Dependency direction
points toward domain concepts and contracts.

## Automation

Forgejo workflows will cover pull requests and pushes to `main`. Workflow YAML
will remain a thin event and job description. Reusable local actions may set up
Rust and invoke checks, but behavior and command sequencing will live in
versioned `scripts/*.sh` files.

The same scripts will be callable from local Just recipes. The initial checks
are formatting, workspace tests, warnings-denied Clippy, workflow linting, Rust
file conventions, and documentation shape validation.

## Source conventions

Each Rust source file contains at most one struct declaration. A struct file is
named after its type in snake case. Module initializer files declare modules and
re-export symbols; implementation logic belongs in named sibling files.

The refactor preserves public behavior and existing host-neutral boundaries.
Moving a type changes its module path, not its domain semantics. Tests follow
the crate boundary they exercise, with assembled behavior covered by root or
integration tests.

## Documentation conventions

Architecture documents describe responsibilities, dependency direction,
contracts, and major runtime flow. They do not enumerate implementation details
or reproduce source code.

Each maintained Markdown document is fewer than 200 lines. Documents use short
headings, paragraphs, and bullet lists. Tables are avoided unless a narrow table
is clearer than prose; wide multi-column layouts are not used.

The initial documentation set is:

- `docs/architecture.md`: layers, dependency direction, and boundaries.
- `docs/workflows.md`: local and Forgejo validation flow.
- `docs/workspace.md`: crate responsibilities and composition.
- `docs/development.md`: concise setup and common commands.

## Verification

The refactor is accepted only when the following pass from the repository root:

```text
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
actionlint .forgejo/workflows/*.yml
scripts/check_rust_file_conventions.sh <Rust files>
scripts/check_markdown_conventions.sh <Markdown files>
```

The Codeberg pull request must contain the scope, exclusions, and validation
results. The existing CLI pull request and the dirty project-context worktree
remain separate from this work.
