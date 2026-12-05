---
name: database-migrations
description: Checklist for changing the SQLite schema, adding migrations, permissions, or shared tables across the backend and chatbot. Use when editing services/backend/dev/migrations/**, services/backend/dev/schema-sqlite.sql, or a table the chatbot also reads.
---

# Database Migrations

## Contract

- Schema changes are raw, forward-only SQL files in `services/backend/dev/migrations/NNN-name.sql`, registered in `MIGRATIONS` in `services/backend/src/infra/database/migrations.rs` and applied automatically on startup via SQLite `PRAGMA user_version`.
- Do not put `BEGIN;` or `COMMIT;` inside migration `.sql` files; the runner executes each migration and updates `PRAGMA user_version` inside an `IMMEDIATE` transaction. Feature-specific backfills remain separate, idempotent CLI commands such as `migrate-files`.
- The backend and chatbot share one SQLite database. If a table is read by both (`chatbot_alerts`, `chatbot_alerts_photos`, `trees`, `instances`), update both services' models and repositories in the same change.

## SQLite constraints

- SQLite cannot change a column's nullability in place. Rebuild the table (create the new table, copy the rows, drop the old table, rename the new one, and recreate every index).
- The application never enables `PRAGMA foreign_keys`, so `DROP TABLE` does not cascade to child tables. Do not enable it in a migration. `PRAGMA defer_foreign_keys` does not suppress `ON DELETE CASCADE`.
- Keep `services/backend/dev/schema-sqlite.sql` in sync with the migrations as a readable snapshot.
- Tests execute the `MIGRATIONS` chain via `run_migrations` on a temporary SQLite database.
- `docs/specs/Database.dbml` is the contract. Update it first; then the migration, the schema snapshot, and the service code. Never let code diverge from the spec. The file documents the application database and the separate osm-bot database.

## Permissions

- Add the permission to `permissions`, grant it in `role_permissions`, and update `services/backend/dev/seed-sqlite.sql`.
- `admin` bypasses checks at runtime, but `/v1/me` only reports explicit grants. Persist the `admin` grant or the UI hides the feature from admins.

## Procedure

1. Write the migration and update the schema snapshot.
2. Update the backend domain model, repository, schemas, and service.
3. If the table is shared, update the chatbot model, repository, and any daemon that reads it.
4. Add or update the seed rows for permissions or fixtures.
5. Update the operator reference. Add an ADR only when the `adr` skill says the change qualifies; ask the operator when unsure.
6. Verify with `make -C services/backend check` and `make -C services/chatbot check`.
