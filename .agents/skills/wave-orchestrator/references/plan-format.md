# Plan format

Write one file per plan at `.agents/plans/plan-<YYYYMMDD-HHMMSS>-<slug>.md` from the repository root. Use a lowercase kebab-case slug of at most 40 characters. Create the directory if it is missing.

## Header

> Plan-ID: plan-20261204-153012-example-change
> Generated: 2026-12-04T15:30:12Z
> Request: original request text
> Status: awaiting approval | approved | executing wave 1/3 | blocked | done | cancelled
> Approved: 2026-12-04T15:32:00Z
> Base: <base-ref>@<sha>
> Issues: <issue references or follow-up titles>

Use these sections in order.

## Objective

One paragraph describing the change and why.

## Requirements

- Requirement with acceptance criteria.

## Decisions

- Chosen approach and why.
- Alternative considered and why it was rejected.
- Recommended alternative and why it was not chosen, when the user overrode it.
- Trade-off accepted.

## Non-goals

- Work that is explicitly out of scope.
- Work split out as follow-up issues, with numbers or working titles.

## Waves

The wave and scope names below are examples. Use as many waves and scopes as the change needs.

### Wave one — contract

| Scope      | Owns                         | Depends on | Gate                                      |
| ---------- | ---------------------------- | ---------- | ----------------------------------------- |
| `contract` | `path/to/shared/contract/**` | none       | the project's gate for the contract scope |

#### Scope `contract`

- [ ] W1.S1.1 — In `path/to/file`, change `Symbol` to accept the new value; done when the contract test passes.
- [ ] W1.S1.2 — Update the shared schema or migration in `path/to/schema`; done when every consumer can use it.
- Acceptance: the contract is usable by every consumer scope.
- Verification: the project's documented contract check.

### Wave two — consumers

| Scope        | Owns                    | Depends on | Gate                              |
| ------------ | ----------------------- | ---------- | --------------------------------- |
| `consumer-a` | `path/to/consumer-a/**` | `contract` | the project's gate for this scope |
| `consumer-b` | `path/to/consumer-b/**` | `contract` | the project's gate for this scope |

#### Scope `consumer-a`

- [ ] W2.S1.1 — In `path/to/consumer-a/file`, use the new contract; done when the existing test covers it.
- Acceptance: the consumer works against the contract.
- Verification: the project's documented check for this scope.

#### Scope `consumer-b`

- [ ] W2.S2.1 — In `path/to/consumer-b/file`, use the new contract; done when the existing test covers it.
- Acceptance: the consumer works against the contract.
- Verification: the project's documented check for this scope.

### Wave three — docs

| Scope  | Owns                | Depends on                 | Gate                             |
| ------ | ------------------- | -------------------------- | -------------------------------- |
| `docs` | `docs/path/to/page` | `consumer-a`, `consumer-b` | the project's documentation gate |

#### Scope `docs`

- [ ] W3.S1.1 — Update `docs/path/to/page`; done when the page describes the shipped behavior.
- Acceptance: the docs match the shipped behavior.
- Verification: the project's documented documentation check.

## Work State

- Completed: none.
- Active: none.
- Blocked: none.

## Next Move

First unchecked step.

## Risks and Rollback

- Risk and mitigation, or the rollback path.

## Relevant Files

- `path` with the key symbol, export, or line range and why it matters.

## Commit Intent

- User-visible change, one line.

## Important Context

Assumptions, decisions, and constraints that the executor needs.

## Checkbox rules

- Put checkboxes at step level only.
- Derive scope and wave status from the steps; do not duplicate checkboxes for scopes and waves.
- Use stable IDs in the form `W<wave>.S<scope>.<step>`.
- Every step names the file, the symbol or line anchor, the change, and the done condition.
- Every scope lists owned paths, dependencies, verification, and acceptance.
- The orchestrator updates the plan; scope subagents never write it.
