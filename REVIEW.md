# REVIEW.md

Review only the current diff (`git diff` plus untracked files) and `AGENTS.md` invariants.
Do not suggest rewrites of untouched code.

## Severity Rules

- **BLOCKING**: Must be fixed before commit. Triggers automated fix loop (max 2 rounds).
- **ADVISORY**: Include in final summary only; never triggers a fix loop.

## Blocking Checks

- **Correctness**: Edge cases, nil/error handling, state transitions, off-by-one or concurrency bugs.
- **Security**: Authz/authn gaps, injection, unsafe deserialization, secrets or PII in logs/diffs.
- **Performance**: Unbounded loops/allocations, N+1 queries, blocking I/O on request/hot paths.
- **Contracts & Data**: Schema/migration compatibility, wire-format changes, backwards compatibility.
- **Scope**: Changes unrelated to the task or deletions of existing safeguards without justification.

## Advisory Checks

- **Docs Sync**: Public APIs, CLI flags, or config keys changed without updating docs.
- **Test Gaps**: Missing regression tests for non-trivial branches.

## Output Format

For each finding: `[BLOCKING|ADVISORY] <path>:<line> - <concise defect> | Fix: <concrete action>`.
If no BLOCKING findings exist, end with `VERDICT: PASS`.
