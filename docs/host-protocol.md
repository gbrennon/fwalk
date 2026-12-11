Navigation: [Design](repository-aware-agent-context-design.md) ·
[Core plan](repository-aware-agent-context-plan.md) ·
[Proxy plan](repository-aware-agent-proxy-plan.md) ·
[Proxy contract](repository-aware-agent-proxy.md)

# Host protocol boundary

`fwalk` exposes a host-neutral session-start seam through
`SessionStartContextAdapter`. It accepts a validated `HostSessionStartEvent`,
resolves the explicitly active profile, and returns a system-context payload
without reading or writing repository files. The event's current-working-directory
value is passed to `render_active_context_with_cwd`; `ApplicationService` currently
ignores that parameter and renders the active profile. This seam does not select
repository-specific documents.

The repository's local OMP evidence demonstrates appending text to a
`tool_result`, not injecting a system message at session start. The local Codex
configuration demonstrates command hooks, but does not establish a
stdin/stdout contract that delivers a system-context message before the first
repository tool. Therefore this release does **not** claim end-to-end host
interception.

The manual render/prompt path and the process proxy remain distinct from
session-start interception.

A concrete launcher or host adapter must validate these properties before being
wired in:

1. The host emits a session-start event before repository tools run.
2. The adapter can return a supported system/context message for that event.
3. The host applies the returned context before the first repository read.
4. Malformed events and rendering failures continue the session without partial
   context and expose a concise diagnostic through the host's diagnostic channel.

Until a host protocol passes that validation, use `fwalk context preview` or
`fwalk context render` and keep the application seam host-neutral.
