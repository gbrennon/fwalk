# Repository-Aware Agent Proxy

Navigation: [Design](repository-aware-agent-context-design.md) ·
[Core plan](repository-aware-agent-context-plan.md) ·
[Implementation plan](repository-aware-agent-proxy-plan.md) ·
[Host protocol](host-protocol.md)

## Artifact and launch contract

fwalk stores instructions, specs, plans, and repository guidance in a user-global
SQLite database. An `instruction` artifact can contain content that would
otherwise be maintained in a repository `AGENTS.md`; fwalk does not copy that
content into the repository.

The canonical launch command is:

```text
fwalk exec [--profile NAME] -- AGENT [ARGS...]
```

The hidden compatibility command used by installed shims is:

```text
fwalk proxy --agent <pi|omp> --real-executable <absolute-path> -- <original arguments>
```

With an explicit profile, the broker renders only that profile. Without one, it
resolves the child working directory's canonical Git root and renders only the
profile linked to that root. It never falls back to the global active profile.

## Context resolution

The application service resolves the child cwd and repository identity before
calling the storage port. Rendering selects only enabled documents explicitly
included in the selected profile, in profile order, subject to the configured
byte budget. A repository without a mapping produces a `project_unlinked`
diagnostic and an empty context.

When a mapping or profile renders non-empty context, the proxy writes the
rendered text to a private temporary file and appends:

```text
--append-system-prompt <temporary-file>
```

The child receives its original arguments, working directory, standard input,
standard output, standard error, and numeric exit status. The temporary file is
removed when the child exits. Diagnostics are emitted separately and are never
included as partial prompt content.

## Fail-open behavior

Repository lookup, database access, rendering, and prompt-file preparation are
best-effort. If context cannot be prepared, fwalk emits a diagnostic and
launches the real executable unchanged. A missing real executable remains a
launch error because there is no child process to preserve.

An unlinked repository and a profile whose rendered context is empty launch
without `--append-system-prompt`. Context over the configured byte budget is
treated as empty and does not partially inject a prompt.

## Agent-verifiable boundary

Run:

```text
fwalk verify --json
```

The verifier uses temporary HOME/XDG directories, an isolated Git repository,
a SQLite fixture, and a fake agent. It invokes the real fwalk binary through
both an explicit-profile `exec` launch and a repository-mapped `exec` launch.
The report proves deterministic artifact selection, context receipt before the
fake agent's first repository-tool event, stream forwarding, numeric exit
status, prompt cleanup, and repository immutability.

The report identifies this as `fake_process_proxy` and sets
`real_host_injection_proven` to `false`. This is deliberate: the verifier proves
the fwalk process boundary, not that a real Pi or OMP model applies the payload
to its internal system context.

## Host boundary

This is a process-level launch proxy, not an HTTP provider proxy. A host
session-start integration is supported only after a host-specific harness proves
that rendered text reaches the host's system context before the first
repository-tool event. Status callbacks, UI hooks, and unconnected library
adapters do not count as prompt injection.
