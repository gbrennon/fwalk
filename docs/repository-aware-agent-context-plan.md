# Repository-Aware Context Core Plan

Navigation: [Design](repository-aware-agent-context-design.md) ·
[Proxy plan](repository-aware-agent-proxy-plan.md) ·
[Proxy contract](repository-aware-agent-proxy.md) · [Host protocol](../HOST_PROTOCOL.md)

**Goal:** Persist explicit Git-repository-to-profile mappings and expose them
through `fwalk link`, `fwalk links`, and `fwalk unlink`.

**Architecture:** Keep project identity pure, put Git subprocess resolution in a
repository adapter, and persist mappings in the existing SQLite adapter. The
CLI resolves the current Git root and never chooses content from an implicit
global active profile.

**Tech Stack:** Rust 2024, clap derive, rusqlite, serde, and real Git
subprocesses in integration tests.

## Global Constraints

- Database path remains `$XDG_DATA_HOME/gbrennon/fwalk.sqlite3`, otherwise
  `$HOME/.local/share/gbrennon/fwalk.sqlite3`.
- The mapping command is top-level `fwalk link PROFILE`.
- Identity is the canonical Git root path; its basename is the project key.
- Same-root/same-profile linking is idempotent.
- Same-root/different-profile linking is an actionable conflict.
- Agent startup never falls back to the global active profile.
- One focused conventional commit per changed file.

---

## Core tasks

### Task 1: Define project identity

**Interfaces:**

- `ProjectIdentity::from_root(PathBuf) -> Result<Self, StoreError>`
- fields `project_key: String` and `repository_root: PathBuf`

- [x] Write tests for `/work/my-app` → key `my-app`, trailing separators,
  empty roots, and empty basenames.
- [x] Implement pure validation using `Path::file_name`; do not execute Git here.
- [x] Run the focused identity tests.

### Task 2: Add and migrate the SQLite mapping table

**Interfaces:**

- `Store::link_project(&ProjectIdentity, &str) -> Result<(), StoreError>`
- `Store::list_project_links() -> Result<Vec<(String, PathBuf, String)>, StoreError>`
- `Store::unlink_project(&Path) -> Result<(), StoreError>`
- `Store::profile_for_project(&Path) -> Result<Option<String>, StoreError>`

- [x] Add tests for idempotent linking, profile conflict, list order, unlink,
  and profile-delete cascade.
- [x] Add an additive migration test for an existing v1 database without the
  `project_profiles` table.
- [x] Create `project_profiles` with a unique repository root, timestamps,
  foreign-key cascade, and a root index.
- [x] Implement linking transactionally and sort list output by key then root.
- [x] Run the focused mapping and migration tests.

### Task 3: Resolve the current Git repository

**Interfaces:**

- `GitRepositoryIdentityResolver::new(cwd: impl AsRef<Path>)`
- `current() -> Result<ProjectIdentity, StoreError>`

- [x] Test root resolution from a nested directory and non-Git errors.
- [x] Resolve the root with `git -C <cwd> rev-parse --show-toplevel`, trim one
  path, canonicalize it, and construct `ProjectIdentity`.
- [x] Map missing Git, nonzero status, invalid UTF-8, and canonicalization
  failures to concise errors.

### Task 4: Add top-level mapping commands

- [x] Add a real-binary scenario in an isolated Git repository with an isolated
  database. Verify link, idempotent relink, conflict, list, and unlink.
- [x] Add `Command::Link`, `Command::Links`, and `Command::Unlink`.
- [x] Resolve current Git identity, open the database, dispatch store methods,
  and print stable output.
- [x] Keep existing context-render behavior unchanged.

### Task 5: Core verification

- [x] Run formatting, workspace tests, and warnings-denied Clippy.
- [x] Verify an unlinked enabled document stays absent from repository-aware
  rendering even when a global active profile exists.

## Companion plan

The agent/process proxy and global installation work are defined in
`docs/repository-aware-agent-proxy-plan.md`.
