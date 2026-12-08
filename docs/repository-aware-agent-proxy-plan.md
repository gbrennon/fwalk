# Agent Proxy Integration Plan

Navigation: [Design](repository-aware-agent-context-design.md) ·
[Core plan](repository-aware-agent-context-plan.md) ·
[Proxy contract](repository-aware-agent-proxy.md) · [Host protocol](../HOST_PROTOCOL.md)

**Goal:** Install an RTK-style process proxy so normal Pi and OMP launches
receive repository-linked fwalk context without manual prompt flags.

**Architecture:** `fwalk init -g` writes fwalk-owned shims in a dedicated user
bin directory and a marked PATH block. Each shim calls the hidden `fwalk proxy`
command with an absolute real-agent path. The proxy renders the exact mapping
for the current Git root, adds `--append-system-prompt` only when needed,
waits for the real child, cleans temporary state, and preserves exit behavior.
Provider HTTP proxying is out of scope.

**Tech Stack:** Rust 2024, clap, serde JSON, real subprocesses, POSIX shell
shims, and PTY/subprocess integration fixtures.

## Global Constraints

- Never overwrite an existing agent binary or unrelated shell configuration.
- Discover real executables before installing the shim directory in PATH.
- Store absolute real-agent paths to prevent wrapper recursion.
- Preserve arguments, working directory, stdin, stdout, stderr, and exit status.
- Fail open when mapping, rendering, temporary files, or installation fail.
- Remove private prompt files after child exit.
- One focused conventional commit per changed file.

---

## Task 1: Implement the proxy runtime

**Interfaces:**

- `AgentKind::{Pi, Omp}`
- `AgentProxy::launch(kind, real_executable, args, cwd) -> Result<ExitStatus, ProxyError>`
- hidden/internal `Command::Proxy`

- [x] Test mapped, unlinked, empty, over-budget, and missing-executable cases.
- [x] Resolve the exact repository mapping for `cwd`; do not use the global
  active profile.
- [x] For non-empty context, create a private temporary file and append
  `--append-system-prompt <file>` to the original arguments.
- [x] Wait for the child, remove the temporary file, and return its exact exit
  status.
- [x] On lookup, render, or file-preparation failure, print a concise diagnostic
  and launch the real executable unchanged.

## Task 2: Install safe global shims

**Interfaces:**

- `GlobalInstaller::install(home, data_home, config_home, fwalk_exe) -> InstallReport`
- `InstallReport { installed, skipped, shim_dir, reload_command }`
- `fwalk init -g` as a distinct clap option from plain `fwalk init`

- [x] Test temporary HOME, shell startup files, PATH, and fake `pi`/`omp`
  executables.
- [x] Resolve real agents from PATH while excluding the future shim directory.
- [x] Write shims under `$XDG_DATA_HOME/gbrennon/fwalk/bin` with restrictive
  permissions and never replace an existing binary.
- [x] Add exactly one marked PATH block selected by `$SHELL`; reruns are
  byte-identical and preserve unrelated startup content.
- [x] Record installed real paths and version in a fwalk-owned JSON file.
- [x] Report missing agents as skipped rather than errors.

## Task 3: Document the proxy contract

- [x] Document `fwalk init -g`, mapping commands, PATH reload, absolute
  executable discovery, fail-open behavior, and provider HTTP proxying being out
  of scope.
- [x] Explain the difference between process launch interception and host
  session-start context mutation.
- [x] State that host support requires proof of system-context mutation and
  pre-tool ordering.

## Task 4: End-to-end verification

- [x] Run formatting, workspace tests, and warnings-denied Clippy.
- [x] Use an isolated Git repository, database, linked profile, fake agents, and
  preserved child exit status for the proxy scenario.
- [ ] Run fresh Pi and OMP PTY sessions without manually passing
  `--append-system-prompt`. If a host cannot complete the proof, report it as
  unsupported while retaining the fail-open shim.
