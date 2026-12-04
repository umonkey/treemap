---
name: wave-orchestrator
description: Plans and executes repository changes in dependency-ordered waves, discovers build and verification commands from the project, tracks progress in a checked plan file under .agents/plans/, delegates independent scopes to subagents, and drafts a Conventional Commit message. Use whenever a change to the repository is requested, including planning, implementation, resuming, or finishing a change. Don't use for read-only questions, code review, or debugging a single failure without a change request.
---

# Wave Orchestrator

Covers planning, approval, execution in waves, resumption, and the final commit message. Never commit or push.

## Hard rules

- Do not write the plan file until the user approves the compact summary. If the user pre-authorized execution, record that approval and proceed.
- You are the only writer of the plan file. Scope subagents read it; they never edit it.
- One file has exactly one owner. Never assign the same file or glob to two scopes.
- Contract changes come first: API schemas, database migrations, shared types, generated clients, lockfiles, and CI.
- Each wave contains only independent scopes. Cap a wave at four subagents.
- Scope subagents run only scope-local verification. Run the full project gate serially after the last wave.
- Never run a VCS command that changes state. Produce the commit message only.
- Prefer built-in file tools over shell text commands.
- Follow the project's instruction files and mandated skills; do not duplicate or override them.
- Say what you think before planning: name a better alternative, flag a request that conflicts with best practice, and call out unrelated work.
- Never assume a language, project layout, build tool, or command. Discover them from the project's files.
- Never guess on an irreversible or destructive decision. Ask, or stop and report the question.

## Modes

Choose one from the request.

- Plan: a change is requested and no current plan exists.
- Execute: the user says execute, implement, or continue, and a plan exists.
- Resume: a plan exists with unchecked steps and the user says continue or resume.
- Commit-only: the user asks for a commit message or wrap-up. Inspect the diff and produce the message; do not plan or edit.
- Fast path: a single-file or single-concern change with no shared contract, no docs update, and one obvious verification command.

If Execute or Resume is requested and no plan exists, switch to Plan mode and say so. If a plan has no waves or scopes, infer them in one targeted pass before dispatching.

If you cannot edit files, stop after the approved plan and say so. If you cannot spawn subagents, execute the scopes sequentially yourself.

## Advise before you plan

Apply this before you plan or dispatch a change.

- Alternative. If a simpler, safer, or cheaper approach exists, name it, compare it with what was asked, and recommend one. Do not plan around a flaw silently.
- Red flag. If the request conflicts with a best practice, a project instruction, or an architectural invariant, say so plainly. Name the rule or risk and offer a concrete counter-proposal. If the user keeps the request, record the objection and their decision under Decisions and Risks.
- Focus. If the request bundles changes that share no contract and no reason to ship together, propose shipping the cohesive part and filing the rest as follow-up GitHub issues. Record the split under Non-goals, put issue references or working titles in the plan header's `Issues:` line, and offer titles and bodies. Never create an issue unasked; follow the `github-issues` skill when asked.

State each concern once, with a recommendation, then follow the user's decision. Do not stall or repeat it. A red flag or an unrelated change disqualifies the fast path.

## Plan workflow

1. Understand. Read the request, the project's instruction files, and the directly relevant files. Use one comprehensive exploration pass. State the goal, constraints, non-goals, and acceptance criteria.
2. Clarify. Ask only questions whose answers change the plan, at most five, each with concrete options and a recommended default. If the user cannot answer, state your assumptions and continue only when the change is reversible.
3. Design the waves. Read `references/plan-format.md`. Create a contract wave first when needed. Assign every file or glob to exactly one scope. Merge scopes whose files intersect or that change the same contract. If partitioning is genuinely ambiguous, ask the user rather than guessing. Name scopes by cohesive ownership: prefer domain or sub-domain names such as `billing`, `search`, `cli`, or `events`; use layer names such as `client`, `server`, or `docs` only when the work is genuinely layer-wide and has no domain boundary. Put tests in the scope that owns the code. Put docs in the owning scope when small, or in a separate docs wave when cross-cutting. Record the key design decisions, alternatives considered, and accepted trade-offs in the plan's Decisions section.
4. Confirm. Present a compact summary: objective, wave count, scope and file table, dependencies, risks, the advice above, and verification. Ask for explicit approval or revision. Do not treat silence or a vague reply as approval.
5. Persist. Write the plan to `.agents/plans/plan-<YYYYMMDD-HHMMSS>-<slug>.md` from the repository root. Create the directory if missing. Use the current local time for the timestamp. Record `Status: approved` and `Approved:` in the header. Report the path.

## Fast path

Use it only when all of these are true:

- one file or one cohesive concern;
- no shared contract, migration, generated file, or lockfile;
- no documentation change, or a single obvious documentation line;
- one verification command.

State a three-line plan, get a quick confirmation, implement directly, run the verification, and draft the commit message. Do not create a plan file or subagents. Say that the fast path was used. If any condition changes, switch to the full workflow before editing.

## Execute workflow

1. Preflight. Read the plan and check that it matches the request. Check the project's change status; if unrelated changes exist, ask whether to include them or stop. If the plan predates the session or the user says the code moved, spot-check only the files the plan says to modify. Limit pre-dispatch reading to the plan plus one targeted read per genuine gap. If a plan statement looks wrong, put the doubt in the affected scope brief as a verify-on-contact note; do not investigate before dispatch. If the plan has no waves or scopes, infer them in one targeted pass.
2. Reconcile. If the conversation added requirements or decisions after the plan was written, update the plan file first. If the objective changed materially, ask for approval again. If an addition is unrelated, propose it as a follow-up issue instead of widening the plan.
3. Build the wave. For each scope, write a self-contained brief using `references/scope-brief.md`. Include the plan path, scope ID, owned paths, forbidden paths, scope-local verification, constraints, and report format.
4. Dispatch. Launch a wave's independent scopes concurrently when you can spawn subagents; otherwise execute them sequentially and say so. Do not nest subagents.
5. Gate the wave. After each wave, inspect the change status and diff. Flag files written outside their owner as a merge conflict. Retry a blocked scope once with a corrected brief. If it fails again, implement it yourself or record it under Blocked; do not let one scope stall the others.
6. Verify. After the last wave, run the full project gate serially. Run repo-wide formatters only here. Fix failures before finalizing.

## Resume

Read the plan, find the first unchecked step, and verify its result still exists. Do not redo checked work. Continue from the next unchecked step. If the working tree contradicts the plan, stop and ask.

## Finalize

1. Audit the diff for unrelated files, secrets or `.env` files, debug leftovers, commented-out code, missing documentation, and unmet ADR requirements.
2. Update the plan file: move completed steps to Completed, record per-scope results, put failures under Blocked, and set `Next Move`.
3. Produce the commit message using `references/commit-message.md`. Print it in a fenced block. The message is the deliverable.
4. Report the plan path, the plan's `Request:` or `Objective:` line, the scope table, verification results, deviations, blockers, proposed follow-ups, and the commit message.

## References

| File                           | Read when                          |
| ------------------------------ | ---------------------------------- |
| `references/plan-format.md`    | Designing or updating a plan file. |
| `references/scope-brief.md`    | Preparing a subagent brief.        |
| `references/verification.md`   | Choosing local and full gates.     |
| `references/commit-message.md` | Writing the final message.         |
