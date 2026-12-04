# Trees of Yerevan: OSM Sync Service

## Scope and Tech Stack

This directory contains the standalone OpenStreetMap sync service. It keeps the application and OpenStreetMap in step in both directions: it pulls tree nodes from Overpass into the app, and pushes app changes to the OSM API by consuming the application journal.

- Language: Rust 1.97 (pinned by the root `rust-toolchain.toml`).
- Runtime: Tokio.
- Database: libSQL / SQLite, owned by this service only.
- HTTP clients: `reqwest` for Overpass and the application API, `xml` for the OSM diff and changeset payloads.

The service never opens the application database. It talks to the app only through the authenticated public API and keeps its own rebuildable state. The isolation boundary is deliberate; do not add a direct database connection.

## Architecture & Directory Structure

- `src/config.rs`: loads and validates `osm-bot.yaml`.
- `src/secrets.rs`: reads `OSM_TOKEN` and `APP_API_KEY` from the environment or the secrets directory.
- `src/database.rs`: opens the local SQLite file, applies `dev/schema.sql`, and enables WAL.
- `src/domain/`: mirror rows, the node-to-tree mapping, the journal cursor, and pending changeset intents.
- `src/infra/overpass.rs`: Overpass query builder and retrying client.
- `src/infra/osm/`: OSM API client, changeset and node XML schemas.
- `src/infra/api/`: client for the application API, authenticated with the service credential.
- `src/services/bootstrap.rs`: rebuilds the mapping and push queue from the app on every start.
- `src/services/pull.rs`: inbound Overpass-to-app cycle.
- `src/services/push.rs`: outbound journal-to-OSM cycle and crash recovery.
- `src/cli/`: the `run` loop and the `status` healthcheck.
- `dev/schema.sql`: the bot database schema, applied idempotently at startup.

## CLI Commands

The binary (`/app/bin/osm-bot`) supports:

- `run`: run the sync loop; this is the default when no command is given.
- `run --once`: run one cycle and exit non-zero on failure.
- `run --pull-only`: skip the push phase.
- `run --push-only`: skip the pull phase.
- `run --dry-run`: log intended actions and skip OSM and app writes.
- `status`: exit 0 when the last successful cycle is recent, 1 otherwise. Used by the container healthcheck.

## Configuration

`OSM_BOT_CONFIG` selects the YAML file, defaulting to `/app/osm-bot.yaml` in the image. A missing file is fatal. The keys are `api_url`, `bbox` as `[west, south, east, north]`, `overpass_endpoint`, `changeset_size`, `min_age`, `poll_interval`, `database`, `secrets_path`, `contact`, `hashtag`, and `activity`. `services/osm-bot/osm-bot.yaml.dist` documents every key and default.

Two secrets are required for `run`: `OSM_TOKEN` and `APP_API_KEY`. In compose they arrive as the `osm_token` and `app_api_key` secrets under `/run/secrets`. The app credential is minted with the backend's `create-api-token` command and can be revoked with `revoke-api-token`; see `docs/Configuration.md`.

## Database Ownership

The bot database is disposable and rebuildable. It holds the OSM mirror, the node-to-tree mapping, the journal cursor, pending changesets and nodes, the push queue, and the last-success timestamp. Recovery from loss is a rebuild from Overpass plus the app's `osm:id` tag listing, so the volume is never backed up and must not share the application's `var` volume.

The app-side `osm:id` tag is display and rebuild data. The mapping is owned by the bot and repaired from `merged` journal entries.

`docs/specs/Database.dbml` (the OSM bot section) is the contract for this database. Update it before changing `dev/schema.sql` or any query. NEVER make a schema change that conflicts with the spec.

All bot tables use the `osm_` prefix. The code rename to those names is tracked in #333.

## Verification

- `make check`: clippy with `-D warnings`, `cargo fmt --check`, `cargo check`, and the unit tests.
- `make format`: format the Rust code.
- `make run`: run the sync loop locally.
- `make status`: run the healthcheck locally.

Tests never touch the network; the HTTP clients are exercised through pure helpers or injected base addresses. There are no lint suppressions in this crate.
