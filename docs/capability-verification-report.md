# fwalk Capability Verification Report

Date: 2026-12-10

## Paths

- Main repository: `/home/gbrennon/Documents/repos/gbrennon/ai/fwalk`
- Audit worktree: `/home/gbrennon/Documents/repos/gbrennon/ai/fwalk/.worktrees/`
  `docs-capability-verification`
- This report: `docs/capability-verification-report.md` in the audit worktree

## Verdict

fwalk's core local-first store, CLI, profiles, rendering, repository mappings, and
process-proxy mechanics work in isolated verification. The Pi and OMP integrations
are not proven end to end: the repository has no real Pi/OMP PTY harness, no concrete
host session-start transport, and no evidence that context arrives before a real
repository tool event.

Several documentation claims are broader than the implementation. The highest-risk
gaps are silently discarded proxy diagnostics, installer update and safety behavior,
and stale architecture and implementation-plan descriptions.

## How verification was delegated

Three read-only agents audited independent surfaces in parallel:

- Pi audit: installer, Pi shim, proxy behavior, and Pi-specific claims.
- OMP audit: OMP shim, host-session-start claims, and OMP-specific limits.
- Core audit: CLI, SQLite store, profiles, rendering, repository mappings, and
  architecture documentation.

I independently read the documentation navigation from `README.md`, ran the local
quality and focused tests, and executed an isolated real-binary CLI scenario with
fake agents and temporary XDG directories.

## Executable verification

Passed in the audit worktree:

- `just quality`
- `cargo test -p infrastructure --tests`
- `cargo test --test cli_installation`
- `cargo run -- --help`
- An isolated CLI scenario covering initialization, XDG storage, document input from
  files and stdin, document listing/show/update/enable/disable/delete, profiles,
  activation, preview, text and JSON rendering, Git repository linking/listing/
  unlinking, global shim installation, and proxy execution.

The isolated scenario verified that both fake `pi` and fake `omp` shims:

- received mapped context through `--append-system-prompt`;
- preserved the child working directory;
- preserved a child exit code of 23; and
- launched without prompt injection after unlinking the repository.

No real user database, shell startup file, repository, Pi installation, or OMP
installation was modified.

## Capability findings

### Verified locally

- `fwalk init` creates the global SQLite store and its schema.
- XDG path resolution uses `$XDG_DATA_HOME/gbrennon/fwalk.sqlite3`, with the
  documented home-directory fallback.
- Document kinds are instruction, spec, and plan.
- Document add accepts `--file` and stdin input.
- Document add, show, list, update, enable, disable, and delete are wired.
- Profiles preserve membership order and support create, add, remove, list, show,
  and activate.
- Context preview, text rendering, and JSON rendering are wired.
- Rendering emits category/title delimiters and respects the byte budget.
- Missing, locked, incompatible, and over-budget stores return empty context with
  diagnostics in the tested store paths.
- Git repository roots are canonicalized for link, links, and unlink.
- Same-root same-profile linking is idempotent; conflicting profiles fail.
- Repository-aware rendering uses the explicit project mapping and does not fall
  back to the global active profile.
- `fwalk init -g` creates fwalk-owned Pi and OMP shims in isolated fake-agent tests.
- The proxy resolves the child Git root, writes a temporary prompt for non-empty
  mapped context, appends `--append-system-prompt`, and preserves normal numeric
  child exit codes in the tested path.
- Empty, unlinked, and over-budget project context do not partially inject prompts.
- The host adapter is a host-neutral library seam that returns structured responses
  and fails open for malformed events or render errors.
- `cwd` is forwarded to the renderer, while the current `ApplicationService`
  implementation ignores it. The host protocol document describes this accurately.
- The implementation is a process proxy, not an HTTP provider proxy.

### Partial or contradicted

- **Proxy diagnostics:** The guide and context design promise diagnostics for
  unlinked or over-budget proxy launches. Unlinked project rendering returns empty
  diagnostics, and `AgentProxy` passes only `context.text()` to its prompt writer.
  An isolated over-budget proxy run therefore launched unchanged without stderr
  diagnostics.
- **Installer updates:** The design says fwalk-owned assets are installed or
  updated. Existing managed shims are returned unchanged, so a newly discovered
  real executable path is not written into an existing shim.
- **Installer safety:** Agent discovery checks `is_file()` but not executable
  permissions. Invalid UTF-8 in an existing startup file can also be replaced by an
  empty string before the PATH block is written.
- **Unsupported hosts:** No host detection or reporting path exists. Installation
  skips missing agents, but still creates fwalk-owned data and manifest state, so
  “unsupported hosts are left untouched” is too broad.
- **Shell reload:** `fwalk init -g` writes a PATH block and prints a reload command,
  but the user guide tells users to run `pi` or `omp` immediately without explicitly
  saying to start a new shell or reload the startup file.
- **Exit status:** Numeric child codes are preserved, but the CLI converts a
  signal-terminated child into exit code 1 rather than preserving signal semantics.
- **Streams and cleanup:** Child streams are inherited by `Command::status()`, and
  `NamedTempFile` provides cleanup by scope, but focused tests do not prove stdin,
  stdout, stderr, or prompt-file deletion.
- **Preview wording:** `context preview` prints the summary and the complete rendered
  context because the text output path always prints `rendered.text()`. The guide
  describes preview as only profile and document-count output.
- **Architecture docs:** `docs/architecture.md` says presentation never imports
  infrastructure, but `composition_root.rs`, `cli_runner.rs`, the installer handler,
  and proxy handler do import infrastructure.
- **Historical workspace docs:** The workspace design and plan describe root
  `src/main.rs` composing all layers. Current `src/main.rs` only calls
  `presentation::run()`, and presentation owns composition.
- **Context plan:** The plan claims `ProjectIdentity::from_root` returns
  `StoreError`; current code returns `ProjectIdentityError`. It also marks migration,
  list-order, profile-delete cascade, and real-binary mapping tests complete even
  though those claims are not all represented by current APIs or tests.

## Unverified host capabilities

The following claims remain unverified and must not be described as working Pi/OMP
integration:

1. A real Pi or OMP executable accepts the generated prompt option.
2. The prompt reaches the model's system context rather than merely the child CLI.
3. Context arrives before the first repository tool event.
4. A concrete Pi or OMP session-start event transport exists.
5. Unsupported hosts are detected and reported through a host integration.
6. The local OMP `tool_result` and Codex hook evidence cited by the host protocol
   document is reproducible from this repository.

The source wires `SessionStartContextAdapter` as an exported infrastructure type,
but the composition root does not connect it to Pi, OMP, a PTY harness, stdin/stdout
protocol, or an HTTP adapter.

## Recommended priorities

1. Correct or implement proxy diagnostics for unlinked, over-budget, and render
   failure paths.
2. Make managed-shim updates, executable discovery, and startup-file preservation
   match the documented safety contract.
3. Add real Pi and OMP PTY harnesses that record startup, payload, and first-tool
   ordering before claiming host integration.
4. Correct the architecture, workspace-plan, context-plan, preview, and shell-reload
   documentation claims.
5. Add focused tests for permissions, unreadable databases, signal exits, stream
   inheritance, and temporary prompt-file cleanup.

## Final assessment

The local store and proxy foundation is operational and well covered by isolated
fake-agent tests. The product is not yet verified as a transparent Pi/OMP context
provider. The documentation should preserve that boundary and narrow the claims
listed above until real host harnesses and the missing safety behavior exist.
