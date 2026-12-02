---
name: adr
description: When to write an architecture decision record (ADR) under docs/adr/, and how to structure it. Use before creating an ADR, or when a plan or review proposes one.
---

# Architecture Decision Records

An ADR is an immutable record of one architectural choice, written for whoever inherits the repository. It is not a design document, a plan, or a place to narrate the discussion that produced it.

## Write an ADR only when

- The decision changes a contract shared by more than one feature or service: an API schema, a shared database table, a queue message, or an auth model.
- The change is hard or costly to reverse: a data migration that drops or rewrites data, a storage or hosting move, or a public API break.
- An obvious alternative is deliberately rejected and future maintainers would otherwise re-litigate it.

## Do not write an ADR for

- Isolated operator or admin tools, scripts, or read-only snapshots that no other feature depends on.
- Additive schema changes that do not change the behavior of an existing feature.
- Routine feature work, bug fixes, refactors, dependency bumps, or documentation.
- Recording a plan's decisions. Keep those in the plan or in code comments.

## Record structure

Required sections are the title, metadata, context, decision, consequences, and revisit criteria. Use the remaining sections only when the decision calls for them, and keep the order below.

- Title: `ADR NNNN: <decision in a phrase>`, naming the choice rather than the problem.
- Metadata block: date, status, decision maker, related records, supersedes, superseded by.
- Context: the forces, constraints, and concrete problem. State the goal before the detail so a newcomer understands why a choice is needed.
- Decision: one choice in active voice and present tense, with its boundary. Add an out-of-scope subsection when the boundary is not obvious.
- Migration and reversibility: only when the decision changes stored data. State whether the change is additive, where the rollback point is, and which step is irreversible.
- Alternatives considered: each genuine alternative with the reason it lost.
- Consequences: benefits, costs, and accepted risks, each labelled so the reader can scan. Record future obligations here rather than in a separate section.
- Follow-ups: open questions the decision leaves unresolved, each with a trigger or an owner. Omit when there are none.
- Revisit criteria: the conditions that reopen or replace the record.

## Metadata

- Date: ISO 8601, the date the record is written.
- Status: `proposed`, `accepted`, `rejected`, or `superseded`. Status describes the decision lifecycle, not implementation progress. An accepted decision may stay unimplemented for a long time; a proposed one may already have a prototype.
- Decision maker: the person or group accountable for the choice.
- Related: earlier records the decision depends on or refines.
- Supersedes: the record this one replaces, or `none`.
- Superseded by: the later record that replaces this one, or `none`. Only the superseding record changes this field, and both records are updated in the same change.
- Use the same fields in every new record. A metadata convention that exists in one file is worse than no convention.

## Lifecycle

- A proposed record is a direction awaiting a decision. It may be edited freely.
- An accepted record is immutable except for its status. Corrections and changed decisions go into a new record that supersedes it.
- A rejected record stays in place to prevent re-litigation.
- Never delete a record. Supersede it.

## What not to include

- File paths, class or function names, constant names, SQL blocks, or schema sketches.
- Implementation steps, task lists, estimates, migration runbooks, or acceptance tests.
- Meeting narrative, review comments, or a changelog of drafts.
- More than one decision.
- Self-referential commentary about the document or the writing process.
- Vague aspiration with no choice actually made.
- Placeholder sections without an owner or a trigger.
- Duplicated sections under different names.
- Restated requirements that drift from their source.
- Statements that will be false within a release. Put volatile detail in the plan or the code.

## Procedure

- When a change might qualify but you are not certain, ask the operator before creating a file under `docs/adr/`.
- If an ADR is not warranted, do not create a placeholder, stub, or empty file.
- Number files as `NNNN-Title.md` with the next free number.
- Write the record in present tense and active voice.
- Follow the markdown skill for formatting, and run `make format-docs` after editing a record.
