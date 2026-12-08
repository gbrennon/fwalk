# Repository-Aware Agent Proxy

Navigation: [Design](repository-aware-agent-context-design.md) ·
[Core plan](repository-aware-agent-context-plan.md) ·
[Implementation plan](repository-aware-agent-proxy-plan.md) ·
[Host protocol](../HOST_PROTOCOL.md)

## Contract

`fwalk init -g` installs fwalk-owned `pi` and `omp` shims in a dedicated data
home bin directory. Each shim stores the absolute real executable path and
executes:

```text
fwalk proxy --agent <pi|omp> --real-executable <absolute-path> -- <original arguments>
```

The shim never replaces a pre-existing unrelated file. The installer adds one
marked PATH block to the shell startup file selected by `$SHELL`:

- Bash: `$HOME/.bashrc`
- Zsh: `$HOME/.zshrc`
- Other shells: `$HOME/.profile`

The block is idempotent and preserves unrelated startup content. The installer
also records the discovered executable paths and fwalk version in the fwalk
configuration directory.

## Context resolution

The proxy resolves the current Git root from its child working directory. It
uses the canonical Git root basename and absolute root path to look up one
explicit repository-to-profile mapping. It does not use the global active
profile as a fallback.

When a mapping renders non-empty context, the proxy writes the rendered text to
a private temporary file and appends:

```text
--append-system-prompt <temporary-file>
```

The child receives its original arguments, working directory, standard input,
standard output, standard error, and exit status. The temporary file is removed
when the child exits.

## Fail-open behavior

Repository lookup, database access, rendering, and prompt-file preparation are
best-effort. If any of those steps fails, fwalk reports a concise diagnostic and
launches the real executable unchanged. A missing real executable remains a
launch error because there is no child process to preserve.

An unlinked repository and a mapped profile whose rendered context is empty both
launch without `--append-system-prompt`. Context over the configured byte
budget is treated as empty and does not partially inject a prompt.

## Host boundary

This is a process-level launch proxy, not an HTTP provider proxy. RTK-style
process interception is supported because the shim controls the child command
line. A host session-start integration is not claimed unless the host exposes a
verified API that can mutate system context before the first repository tool.
See the [host protocol boundary](../HOST_PROTOCOL.md) for the evidence-based
limit of the session-start adapter.

## Manual fallback

If global installation is unsuitable, use the explicit flow:

```sh
fwalk link PROFILE
fwalk context render
```

A user can pass the rendered context through a host-specific prompt option when
the host provides one. The fwalk store and repository mappings remain local; no
provider network interception is required.
