# Verification

Use the project's documented commands; never assume a language, tool, or target.

## Scope-local

- Choose the smallest command that proves the scope's change.
- Do not run a repository-wide formatter or the full gate inside a scope subagent.
- If the project has no scope-local command, use the closest fast check it documents, or report that none exists.

## Full gate

- Run the full gate serially after the last wave, from the repository root, for every changed component, before any LLM review and again after any fix pass.
- Execute in order: formatters, linters/typecheckers/builds, canonical test suites, then documented post-check invariants.
- Do not run heavyweight builds concurrently if they share a cache or lock.
- Do not add suppressions or bypass flags to force a pass.

## Results and failures

- Classify every command as `PASS` (`exit 0`), `FAIL` (`exit != 0`), or `UNAVAILABLE` (missing tool or environment limit, with reason). Never fabricate flags or treat a non-zero exit as unavailable.
- Fix the cause, not the check.
- Retry a blocked scope once with a corrected brief; abort immediately on a no-op diff or identical failure signature.
- Cap full-gate fix passes at 2; record an unresolved failure or unavailable mandatory full gate under `Blocked` and report it.
