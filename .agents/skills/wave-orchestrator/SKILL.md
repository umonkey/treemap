---
name: wave-orchestrator
description: Plans and executes repository changes in dependency-ordered waves, discovers build and verification commands from the project, tracks progress in a checked plan file under .agents/plans/, delegates independent scopes to subagents, and drafts a Conventional Commit message. Use whenever a change to the repository is requested, including planning, implementation, resuming, or finishing a change. Don't use for read-only questions, code review, or debugging a single failure without a change request.
---

# Wave Orchestrator

Covers planning, approval, wave execution, deterministic gating, isolated review-fix loops, resumption, and the final commit message. Never commit or push.

## Hard rules

- Every change uses a written plan file (after approval) and subagent delegation; execute scopes sequentially yourself only when the runtime cannot spawn subagents.
- Write the plan file as a draft (`Status: awaiting approval`, no `Approved:` timestamp) before asking for sign-off. Do not begin `Execute` or edit source files until the user explicitly approves the plan (or explicitly waives approval in their prompt, not merely because the request is phrased imperatively).
- You are the only writer of the plan file. Subagents never edit it; checkpoint it after every wave and status transition.
- One file has exactly one owner. Never assign the same file or glob to two scopes in a wave.
- In a shared working tree (such as `inherit` subagent workspaces), concurrent scopes in the same wave must also have disjoint compilation units, build locks, and test databases; otherwise run them in isolated subagent workspaces (merging at the wave gate) or serialize them.
- Contract changes come first: database specs and migrations, API schemas, shared types, generated clients, lockfiles, and CI.
- Each wave contains only independent scopes. Cap a wave at four subagents.
- Scope subagents run only scope-local verification. Run the full deterministic project gate serially before any LLM review and again after any fix pass.
- Never run a VCS command that changes state (`commit`, `push`, `reset`, `checkout`, `restore`, `stash`). Revert unauthorized or broken partial file edits using built-in file tools from pre-wave file snapshots.
- Prefer built-in file tools over shell text commands.
- Follow the project's instruction files and mandated skills; do not duplicate or override them, and never add lint suppressions or bypass flags.
- Say what you think before planning: name a better alternative, flag a request that conflicts with best practice, and call out unrelated work.
- Never assume a language, project layout, build tool, or command. Discover them verbatim from the project's files.
- Never guess on an irreversible or destructive decision. Ask, or stop and report the question.

## Modes

Resolve the active plan first: use the path the user named; otherwise scan `.agents/plans/plan-*.md` for plans whose `Status` is neither `done` nor `cancelled`. If multiple active plans exist, list them and ask which to use.

- Plan: a change is requested and no active plan matches, an existing plan is `awaiting approval` (awaiting user decision to approve, revise, or cancel), or a `done` plan needs follow-up revisions requested by the user (append a new remediation wave and re-confirm).
- Execute: the user says execute, implement, or continue, and an `approved` plan exists.
- Resume: an active plan exists with `executing` or `blocked` status (or unchecked steps) and the user says continue or resume.
- Commit-only: the user asks for a commit message or wrap-up. Inspect `git status --porcelain` and `git diff HEAD` (excluding recorded baseline dirty paths) and produce the message; do not plan or edit.

If Execute or Resume is requested and no active plan exists, switch to Plan mode and say so. If a plan has no waves or scopes, infer them in one targeted pass and confirm before dispatching.

If you cannot edit files, stop after the approved plan and say so. If you cannot spawn subagents (or only read-only subagents exist), announce single-agent fallback mode and follow the fallback rules below.

## Advise before you plan

Apply this before you plan or dispatch a change. State each concern once with a recommendation, then follow the user's decision without stalling.

- Alternative. If a simpler, safer, or cheaper approach exists, name it, compare it with what was asked, and recommend one.
- Red flag. If the request conflicts with a best practice, a project instruction, or an architectural invariant, name the rule or risk and offer a concrete counter-proposal. If the user keeps the request, record the objection and decision under Decisions and Risks.
- Focus. If the request bundles changes that share no contract and no reason to ship together, propose shipping the cohesive part and tracking the rest as follow-up issues. Record the split under Non-goals, put issue references or working titles in the plan header's `Issues:` line, and offer titles and bodies. Never create an issue unasked; use the project's issue-tracking skill when present and requested.

## Plan workflow

1. Understand & discover gates. Read the request and the project's instruction files (including product scope/goals docs when mandated). If exploration spans more than three files or multiple services and a read-only subagent is available, delegate exploration to it with an output cap of 40 lines (`relevant_files` with line anchors, shared contracts, candidate gates, risks) instead of loading raw files into orchestrator context. Read `references/verification.md` and extract the exact deterministic commands per touched component in execution order: `format`, `lint`/`typecheck`, `test` (filtered scope-local and full suite), and documented post-check invariants.
2. Clarify. Ask only questions whose answers change the plan, at most five, each with concrete options and a recommended default. If the user cannot answer, state assumptions and continue only when reversible.
3. Design the waves. Read `references/plan-format.md`. Put contract changes in Wave 1. Assign every file or glob to exactly one scope; merge or serialize scopes that share files, contracts, or shared-worktree build locks. Name scopes by cohesive domain (`billing`, `alerts`, `osm`), using layer names only when genuinely layer-wide. Keep tests with owning code; put docs in the owning scope when small or a final docs wave when cross-cutting. Record `Base: <ref>@<head-sha>`, exact per-scope local gates, full gates, and design decisions. You may delegate drafting the wave plan to a read-only planner subagent; it returns the structured draft to you and never writes the plan file itself.
4. Persist draft. Write `.agents/plans/plan-<YYYYMMDD-HHMMSS>-<slug>.md` from the repository root (create the directory if missing) using current local time. Set `Status: awaiting approval` and omit `Approved:`.
5. Confirm. Present the plan path and a compact summary: objective, wave count, scope/file/gate table, dependencies, risks, advice, and full verification commands. Use interactive questioning tools when available (otherwise plain text) to ask for explicit approval, revision, or cancellation:
   - Approved (or explicitly waived up front): set `Status: approved` and `Approved: <timestamp>`, then proceed to `Execute`.
   - Revision requested: update the draft plan file in place and re-present the summary.
   - Rejected or cancelled: set `Status: cancelled` in the plan file and stop without editing source files.
   - Silence or vague reply: leave `Status: awaiting approval` and re-prompt concisely.

## Subagent I/O contracts

Never dump transcripts into briefs or reports. Keep every subagent report to at most 30 lines (these fields supersede looser wording in `references/scope-brief.md`):

- Scope brief (input): `plan_path`, `scope_id`, inlined step specs (`W<w>.S<s>.<k>`), `owned_paths`, `forbidden_paths`, `upstream_deviations`, `local_gate_cmd`, project skill paths to load.
- Scope report (output): `status` (`done | blocked`), `completed_steps` (IDs), `modified_paths`, `verification` (`{command, exit_code, status: PASS|FAIL|UNAVAILABLE, summary_or_first_error_max_15_lines}`), `deviations`, `blocker_reason`.
- Fix brief (input): `target_paths`, `forbidden_paths`, exact failing command + error excerpt or blocking review finding, `local_gate_cmd`. Output matches Scope report.
- Reviewer brief (input, fresh read-only subagent with zero builder/retry history): `objective`, `requirements`, `non_goals`, project rule paths, `changed_paths`, diff against `Base` (excluding baseline dirty paths), and `PASS` gate summary.
- Reviewer report (output): `verdict` (`pass | fail`), `blocking_findings` (`[{id, file, lines, defect, minimal_fix}]`), `advisory_notes` (non-blocking observations only).

## Execute workflow

1. Preflight & staleness check. Verify the plan matches the request. Inspect `git status --porcelain` and `HEAD` (or file state if non-VCS):
   - If unrelated dirty or untracked paths exist, ask whether to exclude them as recorded baseline paths, include them, or stop.
   - Compare `HEAD` to the plan's `Base` SHA. If `HEAD` moved or target files drifted, inspect `git diff <base-sha>..HEAD` across both owned paths and read-only contract dependencies before dispatch; never defer suspected staleness to concurrent subagents.
2. Reconcile. If requirements changed after persistence, update the plan first. If the objective changed materially, ask for approval again; if the user rejects the change, set `Status: cancelled` in the plan file (or revert to the prior approved scope per user choice) and stop.
3. Snapshot & build the wave. Set `Status: executing wave <N>/<M>` in the plan file. Read and cache pre-wave contents of the wave's owned paths so partial or unauthorized edits can be cleanly restored via file tools. Prepare each scope brief using `references/scope-brief.md` and the contract above.
4. Dispatch. Launch independent scopes concurrently (using isolated subagent workspaces when available and shared build locks exist, otherwise shared worktree only when compilation units are disjoint). In single-agent fallback mode, execute scopes serially and checkpoint the plan file after every scope. Do not nest subagents.
5. Gate & checkpoint the wave. Inspect `git status --porcelain` and `git diff` against the pre-wave snapshot:
   - Out-of-scope writes: restore any modified forbidden file from pre-wave content using built-in file tools (or stop and ask if uncaptured) and mark the offending scope attempt failed.
   - Empty diff / no-op: if a scope reports `done` with zero bytes changed on required steps, treat it as failed.
   - Verification status: require `PASS (exit 0)`. If `UNAVAILABLE`, verify no documented scope-local command exists (never accept fabricated flags); record the skip reason for full-gate coverage, except Wave 1 contracts which must compile/typecheck if a check exists.
   - Retry & partial failure: retry a failed/blocked scope at most once with a corrected brief. Abort immediately without retrying on a no-op fix or identical failure signature. If still blocked, restore broken half-edits via file tools when they break compilation, record the scope under `Blocked`, mark all transitive dependent scopes in later waves `Blocked (upstream: <scope-id>)`, and continue only genuinely independent scopes. Do not implement a twice-failed subagent scope yourself.
   - Checkpoint: check off (`[x]`) verified steps, update `Work State` and `Next Move`, and save the plan file before starting the next wave.
6. Full deterministic gate. If all required waves completed (or to validate independent completed scopes), run the full project gate serially from the repository root for every changed component in order:
   1. Repo/component formatters.
   2. Linters, typecheckers, and build checks.
   3. Canonical test suites.
   4. Project post-check invariants (such as lint-suppression checks or schema-spec parity).
   - If a mandatory full-gate command is `UNAVAILABLE` due to environment constraints, record it under `Blocked` and stop before emitting a shippable commit message.
   - If any command exits non-zero (`FAIL`), run at most **2** targeted fix passes via scoped fix subagents (or serially in fallback mode). Every fix pass must produce a non-empty diff, alter the failure signature, and re-run the entire full deterministic gate from step 1. On exhaustion or no-op fix, record under `Blocked` and stop.
7. Isolated review-fix loop. Run only after step 6 exits `0` across all checks:
   - Delegate review to a fresh read-only subagent using the Reviewer contract (in single-agent fallback, perform a cold review by reading `git status --porcelain` and `git diff` directly against the persisted plan's `Requirements` and project instruction files).
   - Check for correctness bugs, requirement/contract mismatches, leaked secrets or `.env` files, debug leftovers, commented-out code, missing mandated docs, and unmet architecture-decision rules defined by the project.
   - Gate strictly on `blocking_findings`; never trigger fixes for style, formatting, or `advisory_notes`.
   - Cap review-fix cycles at **2**: delegate fixes for `blocking_findings` to scoped fix subagents, abort on any no-op diff, **re-run step 6 (full deterministic gate) to exit `0`**, then re-review with a fresh read-only subagent. If `blocking_findings` remain after 2 cycles, record them under `Blocked` and stop.

## Resume

Resolve the active plan, compare `HEAD` against `Base` (reconciling upstream diffs as in Preflight), verify every checked (`[x]`) step's file artifacts still exist, and inspect the first unchecked (`[ ]`) step's owned paths for partial edits from an interrupted run (reconcile or restore clean pre-step state via file tools before dispatching). If unexpected modifications exist outside checked steps, recorded baseline paths, and the interrupted active scope, stop and ask. Continue from the first unchecked wave/scope.

## Finalize

1. Update the plan file: set `Status: done` (or `Status: blocked` if any scope, gate, or review check blocked), move completed steps to `Completed`, record per-scope verification exit codes, list any `Blocked` items, and set `Next Move`.
2. If `Status` is `blocked`, report the plan path, completed vs blocked scopes, failing command or blocking finding, and exact `Next Move`; do not emit a final commit message for a half-finished or unverified change unless the user explicitly asks for a partial draft.
3. When `Status` is `done`, produce the Conventional Commit message using `references/commit-message.md` (covering only plan changes, excluding recorded baseline dirty files) in a fenced block.
4. Report the plan path, `Request:`/`Objective:`, scope and gate results table, deviations, non-blocking `advisory_notes`, proposed follow-ups, and the commit message.

## References

| File                           | Read when                                               |
| ------------------------------ | ------------------------------------------------------- |
| `references/plan-format.md`    | Designing or checkpointing a plan file (`Plan` step 3). |
| `references/scope-brief.md`    | Preparing a subagent brief (`Execute` step 3).          |
| `references/verification.md`   | Extracting local and full gates (`Plan` step 1).        |
| `references/commit-message.md` | Writing the final message (`Finalize` step 3).          |
