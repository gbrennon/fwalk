# fwalk Capability Verification Report

Date: 2026-12-11

## Verdict

The earlier audit was too broad when it suggested that the requested application
was not achievable. fwalk already had the core local-first SQLite store,
profiles, rendering, repository mappings, and process-proxy foundation. This
follow-up adds the missing broker contract and an agent-verifiable black-box
harness.

The verified product boundary is now:

- artifacts are instructions, specs, and plans stored in user-global SQLite;
- repository guidance that would otherwise live in `AGENTS.md` can be stored as
  an `instruction` artifact without modifying the repository;
- `fwalk exec` resolves an explicit profile or the current repository mapping;
- context is rendered deterministically and injected before the fake agent's
  first repository-tool event;
- child streams, numeric exit status, prompt cleanup, and repository
  immutability are verified in an isolated real-binary scenario.

Real Pi and OMP model-context injection remains unverified. The repository does
not claim that a prompt option accepted by a child CLI necessarily reaches the
model's internal system context.

## Artifact contract

An artifact has a kind, slug, title, body, enabled state, and profile membership
position. The existing kinds cover the requested material:

- `instruction`: repository or agent guidance, including content that would
  otherwise be maintained in `AGENTS.md`;
- `spec`: product or repository specification;
- `plan`: implementation or execution plan.

A profile is an explicit ordered artifact set. A repository mapping connects one
canonical Git root to one profile. A launch with `--profile NAME` selects that
profile directly. A launch without `--profile` selects only the exact current
repository mapping; it never falls back to the global active profile.

Rendering returns ordered document metadata, delimited text, and diagnostics.
Missing, invalid, locked, unavailable, or over-budget storage produces empty
context and a diagnostic rather than partial context. The broker never writes
artifact content into the repository.

## Agent-verifiable command

```sh
fwalk verify --json
```

The command creates temporary HOME, XDG data/config directories, a temporary Git
repository, a SQLite fixture, and a fake agent outside the repository. It invokes
the real fwalk binary through the canonical broker path:

```text
fwalk exec --profile project -- /bin/sh fake-agent.sh --model verification
```

The fake agent records startup, context receipt, first repository-tool event,
stdin, prompt contents, and stdout/stderr. The verifier runs the scenario twice
and emits stable JSON without temporary paths or timestamps. It checks:

- deterministic ordered artifact selection;
- selected context receipt before the first repository-tool event;
- stdin, stdout, and stderr preservation;
- numeric child exit status preservation;
- private prompt-file removal after child exit;
- no created, deleted, or modified repository paths.

The report includes `host_protocol: "fake_process_proxy"` and
`real_host_injection_proven: false` so agents can distinguish process-proxy
proof from real host/model integration proof.

## Follow-up implementation changes

The broker implementation now:

- adds `fwalk exec [--profile NAME] -- AGENT [ARGS...]`;
- routes context selection through `ApplicationService` with the child cwd;
- makes cwd-aware session rendering use repository mappings instead of silently
  selecting the global active profile;
- preserves diagnostics through proxy launch, including `project_unlinked`;
- adds `fwalk verify --json` and its isolated fake-agent harness;
- verifies temporary prompt cleanup and full filesystem repository immutability;
- documents the supported process boundary separately from real Pi/OMP support.

## Verified locally

The original audit verified the store, CLI CRUD, profiles, rendering, repository
mapping, installer fixture, and compatibility proxy path. This follow-up also
verified:

- application cwd-aware project rendering through the application port;
- explicit profile selection without global-profile fallback;
- canonical `fwalk exec` launch through a real fwalk subprocess;
- exact instruction/spec/plan ordering with disabled and global decoys excluded;
- context delivery before the fake agent's first repository-tool event;
- stdin, stdout, stderr, and numeric exit code `23`;
- prompt-file removal after the child exits;
- repository snapshot equality before and after launch;
- unlinked repository diagnostics without partial prompt injection.

## Final validation

The final feature worktree passed:

- `just quality`;
- application cwd-aware rendering tests;
- infrastructure proxy and project-mapping tests;
- `cargo test --test capability_verification`; and
- direct `cargo run --quiet -- verify --json`.

The direct verifier returned `status: "passed"`, child exit code `23`, ordered
events `startup -> context_received -> first_repository_tool`, no changed
repository paths, and all stream, cleanup, and selection checks set to `true`.

## Remaining limits

These claims remain intentionally unverified:

1. A real Pi or OMP executable accepts the generated prompt option.
2. The prompt reaches the model's system context rather than only the child CLI.
3. Context arrives before the first repository tool event in a real host.
4. A concrete Pi or OMP session-start transport exists in this repository.
5. Installer update/safety behavior is complete for every existing shim and
   startup-file encoding or permission case.
6. Signal termination semantics are preserved exactly; the CLI currently maps a
   signal-terminated child to exit code `1`.

The correct product statement is therefore: fwalk is a verifiable local artifact
store and process broker for agent context. Real host integration is a separate
adapter boundary that requires host-specific evidence before being advertised as
supported.
