# Trees of Yerevan: Backend

## Scope and Tech Stack

This directory contains the API, queue consumers and other backend code.

- The code is written in Rust 1.97.
- The web framework is Actix-Web.
- The database engine is SQLite.

## Architectural patterns

The API follows the Action-Domain-Responder model.

## Directory Structure

- src/actions: web actions. These extract input data from the request, pass it to the domain implementation, then convert the results back to the API response.
- src/cli: command line actions. These extract input data from the CLI arguments, pass it to the domain implementation, then present the results.
- src/domain: this is where the business logic lives, organized by domain.
- src/infra: infrastructure adapters. The code that talks to external services, like db, queue, file storage. Should not be interdependent, unless absolutely necessary.
- src/services: additional application logic which orchestrates domains. Does not have any domain specific knowledge.
- src/utils: common simple things with no dependencies.

## Coding Style

- Use the RequirePermission<> extractor to require certain permissions.
- Use macro-based routing (e.g., `#[get("/...")]`) for web actions.
- Action modules should define their router function (e.g., `pub fn tree_router(cfg: &mut ServiceConfig)`) in the `mod.rs` file, importing handlers from `actions.rs` via `pub use actions::*;`.

## Dependency Injection Pattern

The project uses an on-the-fly dependency injection system based on `Context` and `Injectable` traits.

### Core Traits

- `Context`: a trait implemented by `AppState` that provides access to core infrastructure (Database, Config, Queue, etc.).
- `Injectable`: a trait that services and repositories implement to define how they are constructed from a `Context`.
- `ContextExt`: provides the `.build::<T>()` method on any context to instantiate an `Injectable` type.

### Creating a New Service or Repository

1. Define your struct.
2. Implement `Injectable` for it.
3. Use `ctx.build::<OtherType>()?` to resolve dependencies that also implement `Injectable`.
4. Use `ctx.some_client()` or similar for core infrastructure dependencies provided by `Context`.

Example:

```rust
impl Injectable for MyService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            db: ctx.database(),
            repo: Arc::new(ctx.build::<MyRepository>()?),
            osm: Arc::new(ctx.build::<OsmClient>()?),
        })
    }
}
```

### Using Services in Actions

In Actix-Web handlers, use the `build` method on the `Data<AppState>`:

```rust
pub async fn my_action(state: Data<AppState>) -> Result<Json<...>> {
    let service = state.build::<MyService>()?;
    let result = service.do_something().await?;
    Ok(Json(result))
}
```

## Routing

All API resources live under `/api` (trees, alerts, files, upload, species, water, users, me, stats, streets, heatmap, comments, settings, duplicates, login, panoramas, export, app settings, instance). Join the existing `/api` scope and its router.

## API Specification

`docs/specs/OpenAPI.yaml` is the contract for the HTTP API. Update it before changing or adding endpoints, request payloads, query parameters, response shapes, status codes, or error payloads. NEVER change the API implementation to contradict the spec without first getting confirmation from the developer and updating `docs/specs/OpenAPI.yaml` accordingly.

## Permissions

- Declare a permission as a marker type implementing `Permission` in `src/services/app/require_permission.rs`, then gate the handler with `RequirePermission<P>`.
- A new permission needs a migration that inserts it into `permissions` and grants it in `role_permissions`, plus a matching `dev/seed-sqlite.sql` update.
- `admin` bypasses checks at runtime, but `/api/me` only reports explicitly granted permissions. Persist the `admin` grant too, or the UI will hide the feature from admins.

## Queue Commands

`docs/specs/AsyncAPI.yaml` is the contract for the queue. Update it before changing a command, its parameters, the envelope, or the retry semantics.

A queued command exists in three hand-maintained places, and the compiler does not cross-check them:

1. The message struct, its `encode()`, and the `QueueCommand` variant in `src/services/queue_consumer/schemas.rs`.
2. The string decode arm in `src/services/queue_encoder/mod.rs`.
3. The processing arm in `src/services/queue_consumer/service.rs`.

A missing decoder arm compiles cleanly. `QueueCommand::decode` returns `Ok(None)` for an unknown command and `Err` for a malformed payload; `process_message` logs both and returns `Ok`, so the consumer deletes the message. The message is lost permanently. When adding or changing a command, update all three places and add a decode test. The all-commands decode test must cover every variant.

## File Storage

- New uploads write `files` and `files_variants`, then link through `trees_files`, `chatbot_alerts_files`, or `water_source_files`. The legacy cleanup ([#313](https://github.com/umonkey/treemap/issues/313)) is done: `trees_images`, `uploads`, and `files_fallback` are gone. `chatbot_alerts_photos` is the only remaining legacy table, kept read-only for old alert photos.
- A file is listable when `status = 'ready'`, `is_visible = 1`, and `deleted_at IS NULL`. Attaching accepts `pending` and `processing` files.
- Keys are `files/{id}/original.{ext}`, `files/{id}/small.jpg`, and `files/{id}/large.jpg`. S3-compatible storage does not infer `Content-Type`: every service-side write must set it, and `CopyObject` must use `MetadataDirective::Replace` when the source metadata is wrong.
- The `original` object's `Content-Type` comes from the client's PUT. The ticket `content_type` only selects the key extension and the `files_variants` row.
- Processing is idempotent; re-enqueueing a file is safe.
- Operator reference: `docs/features/files/README.md`.

## Database Migrations

Schema changes are raw forward-only SQL files in `dev/migrations/` (for example `003-add-column.sql`), registered in `MIGRATIONS` in `src/infra/database/migrations.rs` and applied automatically on startup via SQLite `PRAGMA user_version` before the server or workers run. Do not put `BEGIN;` or `COMMIT;` inside migration files; the runner wraps each migration in an `IMMEDIATE` transaction. Feature-specific backfills remain separate, idempotent CLI commands such as `migrate-files`.

SQLite cannot change a column's nullability in place; rebuild the table (create new, copy, drop, rename, recreate indexes). The application never enables `PRAGMA foreign_keys`, so `DROP TABLE` does not cascade to child tables; do not enable it in a migration. `PRAGMA defer_foreign_keys` does not suppress `ON DELETE CASCADE`. Follow the `database-migrations` skill for the cross-service checklist.

`docs/specs/Database.dbml` is the contract. Update it before writing the migration; the migration, `dev/schema-sqlite.sql`, and the spec land together. NEVER make a schema change that conflicts with the spec.

## Useful commands

- `make build`: build the project (release mode).
- `make check`: run clippy with `-D warnings`, `cargo fmt --check`, `cargo check`, and the unit tests. This is the single verification gate; a separate `make test` is not required.
- `make format`: format the code.
- `make serve`: run the backend locally.
- `make test`: run unit tests.
- `make sqlite-seed`: install test data into a local SQLite database.

### CLI Commands

The binary also supports several CLI commands (run via `cargo run -- <command>`):

OpenStreetMap exchange lives in `services/osm-bot`; the backend keeps only the `osm:id` tag.

- `dispatch-queue`: run the queue consumer daemon.
- `scan-panoramas`: scan and calculate file sizes for panoramas.
- `serve`: run the web server.
- `storage-sync`: snapshot object storage inventory.
- `update-tree-address N`: update street address for a single tree.
- `update-tree-addresses`: update street address for all trees.
- `upload-files`: move local files to S3.
