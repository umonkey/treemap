# ADR 0032: Append-only Site History Journal

- Date: 2026-11-08
- Status: accepted (2026-12-02)
- Decision maker: project maintainers
- Related: ADR 0006 (Tree Observations and Revisioning), ADR 0010 (Metric Update Tracking), ADR 0015 (Multi-tenancy), ADR 0034 (Immediate write transactions)
- Supersedes: none
- Superseded by: none

## Context

The platform is sold to developers who need to show how a site's greening changed over time. The product claim is verifiable site history: for a defined set of entities and fields, the record of who changed what, when, and through which application is complete and attributable, and it can be checked against current state. The claim does not require the journal to be the source of truth for current state; the entity tables remain authoritative, and the journal is authoritative only for history.

Tree attribute history currently lives in the `trees_props` table. Every row is a single property write: which tree, which property, the new value as text, when, and by whom. Readers reconstruct a property's current value from the most recent row for that tree and property. The tree history view, the edit heatmap, and the per-user statistics all read it, and the per-metric update timestamps were backfilled from it.

The table records display history, not a trustworthy record of change. It is written beside the tree row rather than derived from the same action, and the two writes are independent.

- Atomicity: a tree update and its history entries are separate statements. A failure between them leaves the current state and the history inconsistent, and tree creation logs only a partial baseline because the diff omits fields whose default already matches the stored value.
- Typing: values are untyped text. Numbers are stored as text, a cleared field becomes an empty string, and there is no previous value. Readers must re-parse values per property name.
- Identity: property names are free text, and compound values are packed into a single string. The set of properties is implicit and typo-prone.
- Immutability: history is rewritten. Merging trees moves existing rows to another tree, and an earlier migration overwrote historical state values in place.
- Ordering: timestamps have second precision and history is ordered by timestamp alone, so two edits in the same second have no defined order.
- Concurrency: updates are read-modify-write with no version guard, so a concurrent edit can be lost while the log records only the survivor.
- Reads: the history endpoint returns the entire history for a tree and the client filters by property, although the heatmap and statistics scan the table by time.

The same problem will recur for every entity that needs history. Users and roles, water sources, panoramas, and future entities each carry their own lifecycle, and adding a history table per entity would duplicate the write path, the read path, and the retention rules. One generic record is the smaller and more consistent design.

## Decision

Adopt one generic append-only journal as the authoritative record of changes to tracked entities. The entity tables remain the operational read model and the source of truth for current state.

The journal records one event per logical action, not per database transaction and not per field. A request that changes height, species, and state produces one event with three field changes. Each change carries the previous and the new value and preserves the value type, so null, zero, and text remain distinguishable. A confirmation of an unchanged value is recorded as its own event, which keeps the confirmation workflow's history line. Actions spanning several entities, such as a merge, produce one event per entity linked by a shared correlation identifier.

Each event records the entity kind and id, the action, when it was recorded, the actor account id, the application that submitted the write, an optional correlation id, and the JSON change set. Each event also carries its own identifier from the same snowflake generator the entity tables already use, so it is unique across the backend, the CLI, and the daemons under exactly the assumption every other table makes. The actor is always a real user or service account; there is no separate actor kind, and human versus service is a property of the account. The source identifies the submitting application, currently `web`, `cli`, or `system`; it is a forensic label, not a security control. There is no origin channel, no schema version, no tenant identifier, and no cryptographic hash.

Events are ordered by recorded time, with the event identifier breaking ties. The identifier is deliberately not the ordering key: imported history is written long after it happened and therefore receives later identifiers, so ordering by identifier alone would place old changes after new ones. Time first keeps the sequence truthful, and the identifier makes it deterministic within a second, where the table being replaced had no tie-breaker at all.

The journal is append-only at the storage level: updates and deletes are rejected rather than discouraged by convention. This protects against accidental rewrites by migrations, cleanup scripts, or new code. It does not protect against anyone with direct database access, which is outside the threat model.

All mutations of a tracked entity go through one write operation that persists the entity row and appends the event in the same transaction. Write transactions begin immediate, as ADR 0034 requires. The journal has no public write, update, or delete endpoint; only the internal recorder appends to it.

A registry in code defines the tracked entities, their allowed fields, and their types. Writes reject unknown fields and wrong types. The legacy import is the single exception to unknown-field rejection: it records field names the registry does not know as display-only text, so old history stays visible. The registry is what keeps a generic table from becoming an untyped dumping ground, which is the main failure of the table it replaces. Field names and value encodings are a permanent contract: a tracked field is never renamed, never reused for another meaning, and never changes its encoding.

Merges do not rewrite history. The secondary entity keeps its own events, and the merge is recorded as an event on each affected entity, sharing a correlation id. Nothing is moved between streams.

History reads are flattened. A view expands an event into one line per field change, and the history endpoint filters and pages by change, so a page always has the requested number of lines instead of loading the whole history.

A drift verifier is planned but not implemented yet. It will fold events from the latest baseline and compare the tracked fields with the current row for each entity, reporting drift, which means a write bypassed the journal or a change was recorded incorrectly. Implementing the verifier, running it against the seed database in CI, and running it periodically in production are follow-ups.

### Tracked entities

- Trees: the tree registry defines the tracked fields. Counters, derived timestamps, and sync bookkeeping are excluded.
- Water sources: status, location, notes, and lifecycle.
- Panoramas: lifecycle and association, not processing internals.
- Users and roles: account lifecycle, role grants and revocations, and permission changes. Not email, name, or picture.
- Future entities reuse the same record and add a registry entry; no new history table.

Alerts, comments, and observations are out of scope for this phase. Alerts are written by the chatbot and need their own decision. Comments are already append-only. Observations already have snapshot revisioning, and duplicating them would create two histories with different fidelity.

### Out of scope

- Replaying the journal as the source of truth at startup. The tables are authoritative, and a verifier will check the journal against them instead of rebuilding on every boot.
- An admin-only rebuild command. A verifier will be enough for the first release.
- Revert and time travel. Storing previous values and a baseline is the preparation; a revert later appends a compensating event.
- Cryptographic tamper evidence. The threat model is application users, not database operators.
- The external sync application and OSM integration. All tracked writes in this phase originate from the web application and internal jobs.

## Migration and reversibility

The schema change is additive: it creates the journal, its indexes, and the flattened view. No existing table is rewritten.

The first baseline for trees is the creation event of every tree created after the cutover, together with the imported legacy rows. Folding starts from the registry defaults, so an explicit baseline event per existing tree is not required to reconstruct current state, and no baseline command ships in this change. Existing tree property rows become imported events, one per row, that preserve the original actor and recorded time and mark the importing CLI as the source; they carry no previous value and are for display only.

History for entities other than trees begins at the cutover. The platform must say so rather than imply that earlier changes are recoverable.

The legacy tree property table becomes read-only and is dropped once no reader references it and, once the verifier exists, it has reported no drift in production for one release. The drop is irreversible; until it happens, the change can be abandoned by ignoring the journal.

## Rejected alternatives

- Harden the existing tree property table: add previous values, type tags, a fixed field set, a foreign key, an index, and transactions. This fixes typing and atomicity but keeps one row per field, with no action grouping, no baseline, no cross-entity record, and no rebuild proof.
- One history table per entity: typed columns and foreign keys per entity, at the cost of duplicated write and read code, a union for a global feed, cross-table ordering, and duplicated retention policy. A generic stream table supports a new entity with a registry entry.
- Full event sourcing: rebuild every aggregate from events and treat the log as the only truth for all entities. The tables are still required for spatial and filtered queries, so the extra ceremony and migration risk buy nothing at this scale.
- Full-row snapshot per revision, as observations do: simple time travel and revert, but it duplicates long text fields, grows faster, and loses field-level attribution unless changes are diffed anyway.
- A normalized child table of changes from day one: indexable per field, but it doubles the write path and the consistency surface. It can be added later without changing the event envelope if field-level analytics become hot.
- A hash chain with an external anchor: strong evidence against database operators, but the threat model here is application users, and the chain would add write coupling and operational steps that the product does not yet need. It can be added only for future events; past events cannot be retroactively proven.

## Consequences

- Completeness: an entity change and its history are committed together or not at all; the creation event records the fields that differ from their defaults, and folding starts from the registry defaults.
- Attribution: every event records the actor account and the submitting application, so people, internal jobs, and future applications are distinguishable.
- Trust: heatmap, per-user statistics, and the per-metric update timestamps can derive from one action record instead of separate conventions.
- Merge safety: merging no longer rewrites the losing entity's history.
- Ordering: the identifier increases with time within one process and is unique but not strictly increasing between processes, so same-second events are deterministic without being a total order over real time. Chronology always comes from the recorded time.
- Drift detection: once implemented, the verifier will catch any code path that writes a tracked entity outside the journal.
- Write cost: each edit adds one transaction and one JSON encode. The database is shared with the chatbot, so transactions must stay short and the existing WAL and busy-timeout settings preserved.
- Registry maintenance: every new tracked field must be added to the registry in the same change. This is deliberate, but it is ongoing work.
- Generic envelope: the database no longer enforces per-entity foreign keys or column types. Type safety moves to the application registry, and the verifier will check for drift once implemented.
- No tamper evidence: the journal is append-only by convention and trigger, not cryptographically provable. Product language must not claim otherwise.
- No replay guarantee: the journal is history, not a rebuildable source of truth.
- Retention: old notes and address values live indefinitely, so account deletion and redaction need an explicit policy. Personal data is kept out of change payloads, actor names are resolved at read time, and actors are referenced by id.
- Actor display: a renamed account changes how old events read, and a deleted account needs a fallback label.
- History before the migration stays lossy for trees. An earlier migration already destroyed some state values, and legacy rows have no previous value.
- Scope: likes, view counters, files, and processing telemetry are not tracked. The journal must not become a log for high-volume noise.
- Deployment scope: the record assumes one database per customer. A shared database needs a tenant identifier before the table holds data.

## Follow-ups

- Implement the drift verifier and run it in CI and periodically in production. Not yet implemented.
- Add the baseline command that writes an explicit snapshot baseline per existing tracked entity. Not yet implemented.
- Decide the history endpoint's response compatibility before it changes: either keep the current shape backed by the flattened view or accept a breaking change with the client updated in the same release.
- Decide whether to add a revision guard. Without one, a concurrent edit is lost and the journal records only the survivor.
- Decide when the legacy tree property table is dropped: after one read-only release, or earlier once the verifier is clean.
- Decide the history and retention rules for alerts, comments, and observations.
- Decide the redaction policy for account deletion.
- Decide the display label for events whose actor account has been deleted.
- Revisit tamper evidence if a customer requires cryptographic proof.

## Revisit criteria

Revisit and either accept or supersede this record when any of the following happens:

- revert or time travel becomes a product requirement.
- a customer requires cryptographic tamper evidence or an external audit anchor.
- replaying the journal as the source of truth becomes a product requirement.
- a second application writes to the journal.
- tenants share one database.
- edit volume or the journal size makes the flattened view or the verifier too slow.

Until then, `trees_props` is read-only and receives no new writes.
