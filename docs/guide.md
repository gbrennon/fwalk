# User guide

This guide shows the normal fwalk workflow: store reusable context, select it
with a profile, inspect the rendered result, and connect a repository to Pi or
OMP.

Navigation: [README](../README.md) · [Documentation index](README.md)

## 1. Install and initialize

Install the binary from a checkout:

```sh
cargo install --path .
```

Create the global database:

```sh
fwalk init
```

The default database is `$XDG_DATA_HOME/gbrennon/fwalk.sqlite3`, or
`$HOME/.local/share/gbrennon/fwalk.sqlite3` when `XDG_DATA_HOME` is unset.
From a checkout, use `cargo run -- init` instead of `fwalk init`.

## 2. Add documents

Documents have a kind, slug, title, and body. The body can come from `--file`
or standard input. These examples do not create files in the repository:

```sh
printf '%s\n' 'Use American English and verify changes before reporting success.' \
  | fwalk document add \
      --kind instruction \
      --slug writing-rules \
      --title 'Writing rules'

printf '%s\n' 'Build a local-first context store with explicit profile selection.' \
  | fwalk document add \
      --kind spec \
      --slug fwalk-spec \
      --title 'fwalk product spec'

printf '%s\n' 'Implement storage first, then rendering, then host integration.' \
  | fwalk document add \
      --kind plan \
      --slug fwalk-plan \
      --title 'fwalk implementation plan'
```

Inspect records with:

```sh
fwalk document list
fwalk document show writing-rules
```

## 3. Create and activate a profile

A profile is the explicit ordered selection of documents that fwalk renders:

```sh
fwalk profile create default
fwalk profile add default writing-rules
fwalk profile add default fwalk-spec
fwalk profile add default fwalk-plan
fwalk profile activate default
```

Inspect profiles and memberships:

```sh
fwalk profile list
fwalk profile show default
```

A document outside the active profile is not rendered automatically.

## 4. Preview and render

Preview shows the selected profile and document count. Render prints the
complete delimited context:

```sh
fwalk context preview
fwalk context render
fwalk context render --format json
```

Use text when a host accepts a prompt string. Use JSON when another tool needs
document metadata, diagnostics, and the combined rendered text.

## 5. Connect a repository to an agent

Install fwalk-owned Pi and OMP shims once:

```sh
fwalk init -g
```

From the repository that should receive context, link it to a profile:

```sh
cd ~/repos/my-project
fwalk link default
fwalk links
```

Start the agent normally:

```sh
pi
# or
omp
```

The proxy resolves the current Git root, renders the linked profile, and passes
the result to the child agent. It preserves arguments, working directory,
standard streams, and exit status. If the repository is unlinked, rendering
fails, or the context exceeds its budget, the child still starts without
injected context and fwalk reports a diagnostic.

Remove the current repository mapping with:

```sh
fwalk unlink
```

The proxy is a process-level launch adapter, not an HTTP provider proxy. A
session-start integration is only claimed when the host exposes a verified
pre-tool context hook. See [Host protocol](../HOST_PROTOCOL.md).

## Useful commands

```text
fwalk document list
fwalk profile show NAME
fwalk context preview
fwalk context render --format json
fwalk links
fwalk --help
```

For development commands and repository conventions, see
[Development](development.md). For architecture and implementation details,
use the [documentation index](README.md).
