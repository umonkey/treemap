# Trees of Yerevan: Chatbot Service

## Scope and Tech Stack

This directory contains the Telegram chatbot service and its background workers.

- Language: Rust 1.97 (pinned by the root `rust-toolchain.toml`)
- Framework: [Teloxide](https://teloxide.dev/)
- Database: libSQL / SQLite (shared database with backend)
- Storage: S3 / DigitalOcean Spaces

## Architecture & Directory Structure

- `src/cli/`: command line action commands.
- `src/domains/`: domain models and data repositories.
  - `alert`: citizen feedback report records and eligibility evaluation.
  - `alert_photo`: uploaded photo records associated with alerts.
  - `outbox`: outbox message queue for reliable decoupled Telegram dispatch.
  - `tree`: tree data querying.
- `src/services/`: application business logic and execution loops.
  - `chatbot.rs`: interactive Telegram bot message REPL.
  - `dispatcher.rs`: decoupled background alert dispatcher daemon.
  - `outbox_dispatcher.rs`: outbox message consumer daemon with exponential retries.
  - `pinger.rs`: draft alert reminder pinger daemon.
  - `i18n.rs`: localization manager using Fluent (`locales/*.ftl`).
- `src/infra/`: infrastructure adapters.
  - `config.rs`: application configuration.
  - `database.rs`: libSQL connection client.
  - `s3.rs`: S3 object storage file client.
  - `secrets.rs`: file-based and environment-based secret loaders.
- `docker/rootfs/etc/supervisor.d/`: production supervisor process configurations (`chatbot.ini`, `dispatch-alerts.ini`, `dispatch-outbox.ini`, `dispatch-pings.ini`).

## Database Schema

Schema changes are owned by `services/backend/dev/migrations/`. When a shared table changes, follow the `database-migrations` skill and update the chatbot models, repositories, and daemons in the same change.

`docs/specs/Database.dbml` is the contract for the shared application database. Update it before changing a chatbot table, model, or repository. NEVER let a query rely on a column or table the spec does not describe.

## CLI Commands

The binary (`/app/bin/chatbot`) supports subcommands:

- `serve`: runs the interactive Telegram bot REPL.
- `dispatch-alerts`: runs the background alert dispatcher worker daemon.
- `dispatch-outbox`: runs the outbox queue worker daemon to deliver pending messages.
- `dispatch-pings`: runs the background draft alert pinger worker daemon.
- `send-test-alert`: sends a test alert message directly to all configured recipients via the Telegram client.

## Useful Commands

- `make check`: run clippy with `-D warnings`, `cargo fmt --check`, `cargo check`, and the test suite.
- `make format`: format Rust code with `cargo fmt`.
- `make serve`: run the chatbot locally.
- `make test`: run unit tests.

## Alert Lifecycle

- Alerts start with `status = 'draft'`.
- Alerts accumulate subsequent photos, location updates, and descriptions only while in `draft` status within a 10-minute window.
- When location, a non-empty description, and at least one photo are provided, the alert status automatically transitions to `new` and the alert is locked; further communication creates a new alert.
- The `dispatch-alerts` worker polls for alerts with `status = 'new'` and `reported_at IS NULL` and dispatches them immediately.
