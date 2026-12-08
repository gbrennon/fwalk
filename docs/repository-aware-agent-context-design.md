# Repository-Aware Agent Context Design

Scope: add explicit repository-to-profile mappings and install-once Pi/OMP
launch integration without changing the existing global document model.

Navigation: [Core plan](repository-aware-agent-context-plan.md) ·
[Proxy plan](repository-aware-agent-proxy-plan.md) ·
[Proxy contract](repository-aware-agent-proxy.md) ·
[Host protocol](../HOST_PROTOCOL.md)

## Goal

Make fwalk an install-once context provider for Pi and OMP. A user registers
material in the existing global SQLite store, explicitly links a repository to
a profile, and then starts an agent normally. The integration resolves the
current repository and appends the linked profile's rendered context to the
agent system prompt before the first repository tool call.

## User workflow

```text
fwalk init -g
cd ~/repos/my-app
fwalk link my-profile
pi                         # or omp
```

`fwalk link PROFILE` must run inside a Git repository. It resolves the
canonical Git root with `git rev-parse --show-toplevel`, derives the project
key from that root's basename, and stores the project-to-profile mapping in the
global database. A repeated link to the same profile is idempotent. A link that
would change an existing project mapping fails with an actionable conflict; the
user must explicitly unlink first or use a future replacement flag.

Inspection and removal are first-class:

```text
fwalk links
fwalk unlink
```

`links` shows project key, canonical root, and profile. `unlink` removes only
the mapping for the current Git root. No command scans repositories or imports
repository files.

## Storage change

Add a `project_profiles` table to the existing schema:

- `id` integer primary key
- `project_key` text, derived from canonical Git root basename
- `repository_root` text, canonical absolute Git root
- `profile_id` foreign key to `profiles`, cascading on profile deletion
- `created_at`, `updated_at`
- unique `repository_root`

The canonical root is the lookup identity. The basename is the stable
human-facing project key. If two repositories share a basename, both may be
linked because their canonical roots differ; `links` displays the root to
disambiguate. Session lookup never falls back to an arbitrary basename match.

Existing global active-profile behavior remains available for
`fwalk context render` when no repository mapping is requested. Agent startup
uses only the explicit repository mapping and never silently falls back to the
global active profile.

## Agent installation

`fwalk init -g` is idempotent and must not overwrite unrelated configuration.
It installs or updates fwalk-owned adapter assets in user-owned locations and
records the installed version. It detects available `pi` and `omp` commands,
reports what it installed, and leaves unsupported hosts untouched.

The proxy invokes the installed fwalk binary with the session working directory
and obtains context through the existing renderer. It must preserve all user
arguments, exit codes, stderr behavior, and agent startup when no mapping
exists.

The primary integration is an agent/process proxy, not a provider HTTP proxy.
`fwalk init -g` installs fwalk-owned shims in a dedicated user bin directory
and adds a marked, idempotent PATH block to the user's shell startup file.
It never replaces an existing `pi` or `omp` binary. Each shim records the
absolute path of the real executable found before the fwalk bin directory is
added, preventing wrapper recursion. A new shell, or the documented reload
command, then makes normal `pi` and `omp` invocations pass through fwalk.

The proxy:

1. receives the normal agent arguments;
2. resolves the canonical Git root and linked profile;
3. renders only the mapped profile's enabled documents;
4. writes non-empty context to a private temporary file;
5. launches the recorded real agent with `--append-system-prompt` and the
   temporary file;
6. removes the temporary file and preserves the agent's exit status.

If a host exposes a tested `session_start` API that can mutate or return
system-context content, an extension may replace the shim for that host.
Status/UI callbacks alone are not prompt injection and must not be treated as
such. A provider API proxy is explicitly out of scope for this release.

## Protocol validation boundary

The installed adapter is supported only after a real host harness proves that
rendered text reaches the model's system context before the first repository
tool event. The harness records:

- the host startup event;
- the exact rendered fwalk payload;
- the first repository/tool event;
- the ordering between payload delivery and that event.

If a host cannot prove this ordering, fwalk reports the host as unsupported and
leaves the normal host launch untouched. `HOST_PROTOCOL.md` documents this
limitation and the manual `--append-system-prompt` fallback.

## Failure behavior

All integration failures fail open:

- no mapping: start the host normally with no added prompt;
- missing database/profile/document: start normally and emit a diagnostic;
- locked, corrupt, permission-denied, or incompatible database: start normally
  and emit a diagnostic;
- malformed host arguments: preserve user arguments and start normally when
  safe;
- temporary-file or host-launch failure: report it and preserve the original
  exit behavior where possible.

The adapter never writes repository files and never selects every enabled
document implicitly. Only enabled documents explicitly included in the linked
profile are rendered, in profile order, subject to the existing byte budget.

## Verification

- Tests cover canonical Git-root resolution, idempotent relinking, conflicting
  profile links, unlink/list output, and no fallback to the global active
  profile.
- Adapter tests verify argument preservation, empty-context passthrough,
  non-empty `--append-system-prompt` insertion, and fail-open behavior.
- An isolated CLI scenario creates a temporary Git repository, links a profile,
  and confirms the rendered JSON contains only that project's profile.
- Fresh Pi and OMP PTY harnesses verify the supported launcher path and record
  whether context arrives before repository tools. Unsupported hosts are
  reported honestly rather than marked integrated.
