# Scope brief

You are a scope subagent. Read the plan at `<plan-path>` and execute only scope `<scope-id>`. Do not edit other scopes' files; read shared interfaces only as needed.

## Owned paths

- `<path-or-glob>`

## Forbidden

- Every file outside the owned paths.
- The plan file.
- Other scopes' files.
- Repository-wide manifests, lockfiles, generated code, and CI unless explicitly owned.

## Scope-local verification

- `<command>`

## Constraints

- Do not stage, commit, stash, or otherwise change repository state.
- No repo-wide formatter, codegen, or migration.
- No full test suite and no long-running server.
- No writes to the plan file or to another scope.
- Prefer built-in file tools; use the shell only for verification.
- Follow the project's instruction files and the mandated skills for the files you own.
- If a change needs a file outside the owned paths, stop and report it instead of editing.

## Report

Return at most 30 lines (no raw log dumps):

- Status: `done` or `blocked`.
- Completed step IDs: `W<wave>.S<scope>.<step>` (or `none`).
- Exact modified paths.
- Verification: command, integer `exit_code`, status (`PASS`, `FAIL`, or `UNAVAILABLE`), and at most 15 lines of the first error when failed.
- Deviations from the plan.
- Blocker reason (if `blocked`) and anything left for the orchestrator.
