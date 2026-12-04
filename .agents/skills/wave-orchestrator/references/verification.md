# Verification

Use the project's documented commands; never assume a language, tool, or target.

## Scope-local

- Choose the smallest command that proves the scope's change.
- Do not run a repository-wide formatter or the full gate inside a scope subagent.
- If the project has no scope-local command, use the closest fast check it documents, or report that none exists.

## Full gate

- Run the full gate serially after the last wave, from the repository root, for every changed component.
- Run repository-wide formatters only here.
- Do not run heavyweight builds concurrently if they share a cache or lock.
- Do not add suppressions or bypass flags to force a pass.

## Failures

- Fix the cause, not the check.
- Retry a blocked scope once with a corrected brief.
- Record an unresolved failure under `Blocked` and report it.
