# Automation

The repository keeps validation behavior in executable scripts under
`scripts/`. Forgejo workflows and Just recipes only invoke those scripts.

The quality gate covers formatting, Rust source conventions, Markdown shape,
workflow syntax, workspace tests, and warnings-denied Clippy. Running a script
locally produces the same command sequence used by CI.

Scripts use strict shell mode and fail on missing tools or failed checks. The
workflow uses the repository checkout and a labeled Forgejo runner; it does not
embed alternate implementations of the local checks.
