# Agent Proxy Integration Plan

Navigation: [Design](repository-aware-agent-context-design.md) ·
[Core plan](repository-aware-agent-context-plan.md) ·
[Proxy contract](repository-aware-agent-proxy.md) · [Host protocol](host-protocol.md)

**Goal:** Provide an RTK-style process broker so repository-linked fwalk context
reaches an agent without dirtying the repository with specs, plans, or
instructions.

**Architecture:** `fwalk exec [--profile NAME] -- AGENT [ARGS...]` is the
canonical broker path. Without `--profile`, the broker resolves the exact
current Git-root mapping and never falls back to the global active profile.
`fwalk init -g` installs fwalk-owned Pi and OMP shims that use the same hidden
proxy path for compatibility. Provider HTTP proxying is out of scope.

**Tech Stack:** Rust 2024, clap, serde JSON, real subprocesses, POSIX shell
shims, and isolated subprocess verification fixtures.


## Global Constraints

- Never overwrite an existing agent binary or unrelated shell configuration.
- Discover real executables before installing the shim directory in PATH.
- Store absolute real-agent paths to prevent wrapper recursion.
- Preserve arguments, working directory, stdin, stdout, stderr, and exit status.
- Fail open when mapping, rendering, temporary files, or installation fail.
- Remove private prompt files after child exit.
- One focused conventional commit per changed file.

---

## Task 1: Implement the broker runtime

**Interfaces:**

- `ApplicationService::render_agent_context(database, profile, budget, cwd)`
- `AgentProxy::launch(real_executable, args, cwd, rendered_context)`
- public `Command::Exec`
- hidden/internal `Command::Proxy`

- [x] Test mapped, explicit-profile, unlinked, empty, over-budget, and
  missing-executable cases.
- [x] Resolve the exact repository mapping for `cwd` when no profile is given;
  do not use the global active profile.
- [x] For non-empty context, create a private temporary file and append
  `--append-system-prompt <file>` to the original arguments.
- [x] Wait for the child, remove the temporary file, and preserve numeric exit
  status and standard streams.
- [x] Preserve diagnostics separately from the prompt and fail open when
  context cannot be rendered.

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
- [x] Add `fwalk verify --json` with temporary XDG paths, a fake agent, and
  stable machine-readable checks.
- [x] Verify explicit-profile and repository-mapped `fwalk exec` launches,
  deterministic selection, first-tool ordering, stream forwarding, numeric
  exit status, prompt cleanup, and repository immutability.
- [ ] Run fresh Pi and OMP PTY sessions without manually passing
  `--append-system-prompt`. If a host cannot complete the proof, report it as
  unsupported while retaining the fail-open shim.
