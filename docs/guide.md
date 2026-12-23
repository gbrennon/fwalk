# User guide

This guide shows the normal fwalk workflow: store reusable agent context, select
it with a profile, inspect the rendered result, and launch an agent without
writing specs, plans, or repository guidance into the repository.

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

printf '%s\n' 'Implement storage first, then rendering, then broker verification.' \
  | fwalk document add \
      --kind plan \
      --slug fwalk-plan \
      --title 'fwalk implementation plan'
```

Use `instruction` for repository guidance that would otherwise live in an
`AGENTS.md` file. fwalk stores the content in SQLite rather than copying or
modifying repository files.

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

## 5. Launch an agent through the broker

The canonical, host-neutral broker command is `fwalk exec`. It accepts an
optional explicit profile, then the real executable and its arguments after
`--`:

```sh
fwalk exec --profile default -- pi --model local
fwalk exec --profile default -- omp --project my-project
```

When `--profile` is omitted, fwalk resolves the current Git repository and uses
only that repository's explicit `fwalk link PROFILE` mapping. It never falls
back to the global active profile for a repository launch:

```sh
cd ~/repos/my-project
fwalk link default
fwalk exec -- pi
```

The broker renders enabled profile documents in order, writes non-empty context
to a private temporary prompt file, appends the host's prompt option, and
launches the child with its original working directory, standard streams, and
numeric exit status. Diagnostics are emitted separately from the prompt. A
missing mapping, unavailable database, render failure, or over-budget context
starts the child without partial context.

The broker never writes artifacts into the repository. `fwalk verify --json`
executes an isolated fake-agent scenario and reports the machine-readable proof
for selection, ordering, stream forwarding, exit status, prompt cleanup, and
repository immutability:

```sh
fwalk verify --json
```

That verifier proves the fwalk process-proxy boundary. It does not prove that a
real Pi or OMP model applies the payload to its internal system context.

## 6. Optional Pi and OMP shims

Install fwalk-owned Pi and OMP shims once:

```sh
fwalk init -g
```

After installation, start a new shell or reload the startup file using the
command printed by fwalk. From a linked repository, normal `pi` or `omp`
invocations use the process proxy. The real host integration remains subject to
the same boundary as `fwalk exec`; see [Host protocol](host-protocol.md).

Remove the current repository mapping with:

```sh
fwalk unlink
```

The proxy is a process-level launch adapter, not an HTTP provider proxy. A
session-start integration is only claimed when a real host harness verifies
context delivery before the first repository tool event.

## Useful commands

```text
fwalk document list
fwalk profile show NAME
fwalk context preview
fwalk context render --format json
fwalk links
fwalk exec --profile NAME -- AGENT [ARGS...]
fwalk verify --json
fwalk --help
```

For development commands and repository conventions, see
[Development](development.md). For architecture and implementation details,
use the [documentation index](README.md).
