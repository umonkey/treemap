# ADR 0035: Standalone OSM Sync Service

- Date: 2026-12-02
- Status: accepted
- Decision maker: project maintainers
- Related: ADR 0032 (Append-only Site History Journal), ADR 0034 (Immediate write transactions)
- Supersedes: none
- Superseded by: none

## Context

OpenStreetMap synchronisation grew inside the application. Its clients, mirror table, sync columns, CLI commands, cron entries, configuration, and health probe live next to the tree domain, and the pull and push jobs scan application tables directly. This couples the application schema to one external community database, makes deployments of the app depend on OSM configuration, and blocks multi-tenant use because OSM sync state is global while the rest of the product is per-instance.

We need OSM to remain a first-class integration without letting it influence the application's schema or availability. The application must keep working, and stay deployable, when OSM is unavailable, unconfigured, or intentionally disabled. The sync job must also be restartable without duplicating nodes, which is the one operation OpenStreetMap does not make idempotent.

## Decision

OpenStreetMap synchronisation runs as a separate service that owns a disposable database and exchanges data with the application only through its public, authenticated API.

The service boundary is deployment-wide. One instance synchronises one bounding box, configured by the deployment, replacing the per-instance enablement flags: OSM is not a tenant feature. The service is built and shipped from its own image, with its own configuration file, secrets, and healthcheck, and is started only when an operator enables its deployment profile.

The bot authenticates as a service user through a revocable, hashed API token. It holds only the permissions it needs: create and edit trees, write tags, and read the journal. No long-lived user session or shared database credential is involved.

The application provides two generic contracts instead of OSM-specific endpoints:

- A cursor-based change feed over the append-only journal. Each entry carries the entity, the action, the actor, an occurrence position, and the field changes. The actor is required so the bot can ignore its own writes, and the changes are required so a merge can be repaired.
- Request idempotency for tree creation. A client-supplied key covers the whole creation request, and a replay returns the stored response instead of creating a second tree.

Data ownership splits along the same line:

- The application owns trees, their attributes, their states, and the tree-to-node tag used for display and debugging.
- The bot owns the node mirror, the node-to-tree mapping, the journal position, and pending write intents. None of this is backed up; it is rebuilt from Overpass and the tag listing.
- Tag writes are not journaled. The bot treats the tag as a derived display copy and repairs its own mapping from merge entries rather than relying on tag events.

## Out of scope

The decision does not change how the application serves maps, history, or exports. It does not make the bot a generic integration framework, and it does not move the rich per-tree metadata (notes, photos, observations) into OpenStreetMap.

## Migration and reversibility

The change is additive until the application stops creating nodes and the OSM columns are dropped. The reversible point is the deployment of the new service with the old cron jobs disabled: the full application schema and the old commands still exist, so the previous process can be re-enabled.

Removing the sync columns and the global mirror table from the application database is irreversible after the backup window closes, because the historical OSM version and sync timestamps cannot be reconstructed for trees that are later deleted from OSM. That subtraction is therefore a separate, later step gated on a successful cutover and a verified database backup. The bot's own database is not part of this promise: it may be deleted at any time.

## Alternatives considered

- Keep OSM inside the application and run it as a second process from the same image. Rejected: it preserves the schema, configuration, UI, and health coupling that motivated the change, without gaining isolation.
- Share a library crate for the OSM clients. Rejected: each service in this repository builds independently, and a shared crate would keep the removed coupling alive in a new form. The clients are small and were ported.
- Authenticate the bot with a long-lived user session. Rejected: sessions cannot be revoked and would carry a person's identity forever. A hashed service token is revocable and auditable.
- Reuse the offset-paginated updated-trees listing as the change feed. Rejected: it cannot report deletions or merges, exposes no actor, and is unscoped, so the bot would either miss work or repeat it.
- Use a unique tree tag as the create guard. Rejected: it prevents duplicate tags, not duplicate trees, because a retried creation returns before the tag is written.

## Consequences

Benefits:

- The application no longer needs OSM configuration, credentials, cron entries, or a health probe, and can be deployed without OpenStreetMap at all.
- The bot's failures are isolated. A broken sync marks the bot unhealthy without affecting the API, and a rebuilt bot database costs one recovery cycle.
- Node creation is crash-safe: an intent is persisted before the request and repaired from the changeset, so a restart cannot create a second node.

Costs and accepted risks:

- Two services and two databases must be deployed, configured, and monitored instead of one.
- The bot cannot clear an application field, because the update contract treats a missing value as "no change". Removing a tag from OSM therefore does not remove it in the app. This is documented as a known limitation.
- The change feed's ordering depends on writers appending journal rows inside the application's immediate write transaction. A future write path outside that transaction could create cursor gaps.
- The bot must be granted a service role and token through an operator command; there is no self-service enrollment.

Future obligations:

- Keep the journal actor and changes in the feed; the bot's echo suppression and merge repair depend on both.
- Treat the idempotency record and the created trees as one unit inside the same write transaction.
- Do not attach the bot's database volume to backups or to the application's volume.

## Follow-ups

- Decide whether the update contract should accept explicit field clearing, so that removed OSM values can propagate. Trigger: the first operator complaint about stale attributes after an OSM edit.
- Add a retention job for idempotency records once their growth becomes measurable. Trigger: table size or write latency.

## Revisit criteria

Reopen this record if the application ever exposes a second writer that appends journal rows, if multi-tenant deployments need per-tenant OSM configuration, or if OpenStreetMap changes its changeset or node creation semantics in a way that makes persisted-intent recovery unreliable.
