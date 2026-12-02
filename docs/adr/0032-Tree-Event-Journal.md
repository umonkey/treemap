# ADR 0032: Append-only Tree Event Journal

- Date: 2026-11-08
- Status: proposed
- Decision maker: project maintainers
- Related: ADR 0006 (Tree Observations and Revisioning), ADR 0010 (Metric Update Tracking), ADR 0020 (Chatbot Outbox Pattern), ADR 0034 (Immediate write transactions)
- Supersedes: none
- Superseded by: none

## Context

The goal is a complete and trustworthy change history for trees, a one-line-per-property history view, and a foundation that makes reverts possible later without implementing them now. The tree read model must stay a single indexed row per tree because spatial queries and filters target about one million trees.

Tree attribute history currently lives in the `trees_props` table. Every row is a single property write: which tree, which property, the new value as text, when, and by whom. Readers reconstruct a property's current value from the most recent row for that tree and property. The tree history view, the edit heatmap, and the per-user statistics all read it, and the per-metric update timestamps were backfilled from it.

The table records display history, not a trustworthy record of change. It is written beside the tree row rather than derived from the same action, and the two writes are independent.

- Atomicity: a tree update and its history entries are separate statements. A failure between them leaves the current state and the history inconsistent, and tree creation logs only a partial baseline because the diff omits fields whose default already matches the stored value.
- Typing: values are untyped text. Numbers are stored as text, a cleared field becomes an empty string, and there is no previous value. Readers must re-parse values per property name.
- Identity: property names are free text, and compound values are packed into a single string. The set of properties is implicit and typo-prone.
- Immutability: history is rewritten. Merging trees moves existing rows to another tree, and an earlier migration overwrote historical state values in place.
- Ordering: timestamps have second precision and history is ordered by timestamp alone, so two edits in the same second have no defined order.
- Concurrency: updates are read-modify-write with no version guard, so a concurrent edit can be lost while the log records only the survivor.
- Reads: the history endpoint returns the entire history for a tree and the client filters by property, although the heatmap and statistics scan the table by time.

## Decision

Adopt an append-only event journal as the authoritative record of tree mutations, and keep the tree row as a materialized projection written in the same transaction as the event that justifies it. The projection remains the only operational read model.

The journal records one event per logical action, not per database transaction and not per field. A request that changes height, species, and state produces one event with three field changes. Each change carries the previous and the new value and preserves the value type, so null, zero, and text remain distinguishable. A confirmation of an unchanged value is recorded as its own event, which keeps the confirmation workflow's history line. Actions spanning several trees, such as a merge, produce one event per tree linked by a shared correlation identifier.

Every event records the actor and the origin of the action, so people, bots, OSM synchronization, imports, merges, and command-line jobs are distinguishable instead of all appearing as ordinary user edits.

Each tree carries a revision, and every write presents the revision it read. A stale write fails as a conflict instead of silently overwriting another user's edit. All mutations go through one write operation that reads the current row, computes the change set, persists the projection, and appends the event atomically. The change set is exhaustive by construction, so a new tree field cannot be persisted without being journaled.

The journal is append-only at the storage level: updates and deletes are rejected rather than discouraged by convention.

History reads are flattened. A view expands an event into one line per field change, and the history endpoint filters and pages by change, so a page always has the requested number of lines instead of loading the whole tree history.

Write transactions begin immediate, as ADR 0034 requires, because the journal insert joins the projection write in the same transaction.

### Out of scope

- Revert and time travel, and their conflict experience. Storing previous values and a baseline is the only preparation required. A revert later appends a compensating event guarded by the revision.
- Event-sourcing any entity other than trees. Alerts, water sources, users, files, comments, and observations keep their current models. Observations keep their snapshot revisioning.
- Replaying the journal as the source of truth at startup. The projection is persistent and the journal is verified, not rebuilt on every boot.
- An admin-only rebuild command. The verifier is enough for the first release.

## Migration and reversibility

The schema change is additive: it creates the journal, adds the revision, and creates the indexes and the flattened view. No existing table is rewritten.

An idempotent command inserts one baseline event per existing tree with its current snapshot, so replay has a starting point. Existing property history becomes imported events marked as legacy, for display only, without previous values or a stream version.

The property history table becomes read-only and is dropped once no reader references it and the verifier has reported no drift in production for one release. The drop is irreversible; until it happens, the change can be abandoned by ignoring the journal.

A verification command folds events from the latest baseline and compares each field with the tree row, reporting drift per tree. It runs against the seed database in CI and periodically in production.

## Rejected alternatives

- Harden the property history table: add previous values, type tags, a fixed field set, a foreign key, an index, and transactions. This fixes typing and atomicity but keeps one row per field, with no action grouping, no baseline, no rebuild proof, and nowhere to record actor origin.
- Full event sourcing: rebuild every aggregate from events and treat the log as the only truth for all entities. The projection is still required for spatial and filtered tree queries, so the extra ceremony and migration risk buy nothing at this scale.
- One event table per entity: typed columns and foreign keys per entity, at the cost of duplicated write and read code, a union for a global activity feed, cross-table ordering, and duplicated retention policy. A generic stream table supports a new entity without a migration.
- Full-row snapshot per revision, as observations do: simple time travel and revert, but it duplicates long text fields, grows faster, and loses field-level attribution unless changes are diffed anyway.
- A normalized child table of changes from day one: indexable per field, but it doubles the write path and the consistency surface. It can be added later without changing the event envelope if field-level analytics become hot.

## Consequences

- Completeness: a tree change and its history are committed together or not at all, and the creation baseline includes every field.
- Concurrency: a stale write fails with a conflict instead of overwriting another user's edit.
- Trust: heatmap, per-user statistics, and the per-metric update timestamps derive from one action record instead of three independent conventions.
- Preparedness: previous values and a baseline mean a revert capability can be added later without a migration.
- Drift detection: the verifier catches any code path that writes trees outside the event path.
- Write cost: each edit adds one transaction and one JSON encode. The database is shared with the chatbot, so transactions must stay short and the existing WAL and busy-timeout settings preserved.
- Generic envelope: the database no longer enforces per-entity foreign keys or column types. Type safety moves to the application's event payload model, and the verifier checks for orphaned streams.
- Retention: old notes and address values live indefinitely, so account deletion and redaction need an explicit policy.
- History before the migration stays lossy. An earlier migration already destroyed some state values, and legacy rows have no previous value, so no replay can recover them.
- Scope: likes, view counters, files, and observations are not event-sourced. The journal must not become a log for high-volume telemetry or binary data.
- No revert interface, no time travel, and no cross-entity activity feed are delivered by this decision.
- New tree fields must extend the change model in the same change, which makes an unjournaled field a build failure rather than a silent gap.
- Every new writer, including sync jobs, imports, bots, and admin commands, must declare an actor kind and origin and use the single write operation. A direct write to the tree row is a defect, and the verifier is expected to catch it.
- New readers that need per-field attribution read the flattened history rather than infer change from the projection timestamps.
- A second entity that needs change history reuses the generic stream envelope. That is the point to confirm or revise it.
- The property history table is removed in a hard cutover. No new reader may be added to it during the transition.

## Follow-ups

- Decide the history endpoint's response compatibility before it changes: either keep the current shape backed by the flattened view or accept a breaking change with the client updated in the same release.
- Decide the conflict response and the client recovery path before the revision guard ships.
- Decide a deduplication key for retried sync and queue writes before OSM synchronization writes through the journal.
- Decide the retention and redaction policy for free-text values before account deletion or redaction is offered.

## Revisit criteria

Revisit and either accept or supersede this record when any of the following happens:

- revert or time travel becomes a product requirement.
- a second entity needs a change history, which is the point to confirm or revise the generic stream envelope.
- `trees_props` causes a concrete data-loss or inconsistency incident.
- edit volume or the journal size makes the flattened view or the verifier too slow.
- the deployment becomes multi-instance, which decides whether an instance identifier belongs in the envelope before the journal is large.

Until then, `trees_props` receives only correctness fixes and no expansion.
