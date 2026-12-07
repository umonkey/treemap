# Configuration

All Rust services (`backend`, `chatbot`, `osm-bot`) are configured through environment variables and optional `<KEY>_FILE` pointers. There are no `config.toml`, `osm-bot.yaml`, or `/run/secrets` directory mounts.

For any supported key `<KEY>`, lookup checks `<KEY>_FILE` first: if set and non-empty, the referenced file is read and trimmed. Otherwise, `<KEY>` is read from the environment and trimmed. Empty or whitespace-only values are treated as unset, so empty Compose placeholders fall back to defaults.

In Docker Compose deployments, each service loads its configuration from a dedicated env file:

- `secrets/backend.env` for `backend`
- `secrets/chatbot.env` for `chatbot`
- `secrets/osm-bot.env` for `osm-bot`

A standalone container run for the backend looks like this:

```sh
#!/bin/sh
mkdir -p var
docker run --detach -p 8002:8000 \
    --volume $PWD/var:/app/var \
    --env-file secrets/backend.env \
    --restart unless-stopped \
    --name treemap \
    ghcr.io/umonkey/treemap:latest
```

When running the app in Fly.io, set values using `fly secrets set K1=V K2=V`.

## Database setup

By default, the backend stores its SQLite files under `DATA_DIR` (default `var`): `var/database.sqlite` for application data (overridable via `SQLITE_PATH`) and `var/queue.sqlite` for the local queue. To use Turso/libSQL instead for application data, set `DATABASE`, `TURSO_URL`, and `TURSO_TOKEN`.

The backend automatically initializes an empty database and applies any pending schema migrations on startup using SQLite's `PRAGMA user_version`. You do not need to run `schema-sqlite.sql` or migration files manually.

## Backend variables

The backend supports the following keys (all also accept `<KEY>_FILE`):

- `SERVER_ADDR`: bind address for the HTTP server (default `0.0.0.0`)
- `SERVER_PORT`: listen port for the HTTP server (default `8000`)
- `WORKERS`: number of HTTP worker threads (default `1`)
- `PAYLOAD_SIZE`: maximum request payload size in bytes (default `50485760`)
- `WEBSITE_URL`: public frontend URL used in links and emails (default `http://localhost:5173`)
- `APP_CONTACT`: contact URL sent in external HTTP user agents (default `https://github.com/umonkey/treemap`)
- `BOT_USER_ID`: numeric user ID for automated bot actions (default `0`)
- `DATABASE`: database backend selector (`sqlite` or `turso`)
- `DATA_DIR`: directory for local SQLite files (`database.sqlite` and `queue.sqlite`, default `var`)
- `SQLITE_PATH`: path to the local SQLite database file (default `${DATA_DIR}/database.sqlite`)
- `TURSO_URL`: libSQL/Turso database URL
- `TURSO_TOKEN`: libSQL/Turso authentication token
- `JWT_SECRET`: signing secret for authentication tokens
- `FILE_STORAGE`: storage backend selector
- `FILE_FOLDER`: local folder path when using local file storage
- `FILES_BUCKET`: S3 bucket name for uploaded files (default `files`)
- `FILES_REGION`: S3 region for uploaded files (default `us-east-1`)
- `FILES_ENDPOINT`: S3-compatible endpoint URL
- `FILES_KEY`: S3 access key ID
- `FILES_SECRET`: S3 secret access key
- `FILES_BASE_URL`: public base URL for serving files (default `https://treemap.am/files/`)
- `BACKUP_BUCKET`: S3 bucket name for backups (default `backups`)
- `PANORAMAS_BUCKET`: S3 bucket name for processed panoramas (default `treemap-panoramas`)
- `PANORAMAS_SOURCES_BUCKET`: S3 bucket name for panorama sources (default `treemap-panoramas-source`)
- `SMTP_HOST`: SMTP server hostname
- `SMTP_PORT`: SMTP server port (default `587`)
- `SMTP_USER`: SMTP username
- `SMTP_SECRET`: SMTP password
- `FROM_EMAIL`: sender address for outgoing email (default `noreply@treemap.am`)
- `OPENROUTER_API_KEY`: optional OpenRouter API key for automated AI photo classification and voice entry; when unset, classification is skipped and voice entry is unavailable
- `OPENROUTER_PHOTO_MODEL`: vision model identifier on OpenRouter for automated AI photo classification (default `deepseek/deepseek-v4.1-flash-1017`)
- `OPENROUTER_TRANSCRIPTION_MODEL`: speech-to-text model identifier on OpenRouter for voice entry (default `google/gemini-3.5-transcribe`)
- `OPENROUTER_INTERPRETATION_MODEL`: chat model identifier on OpenRouter for extracting tree commands from a voice transcript (default `google/gemini-3.5-flash`); models that require reasoning are used at their lowest supported reasoning effort
- `AWS_KEY`: AWS access key ID for Batch/CloudWatch
- `AWS_REGION`: AWS region for Batch/CloudWatch
- `AWS_SECRET`: AWS secret access key for Batch/CloudWatch
- `BATCH_JOB_QUEUE`: AWS Batch job queue name (default `treemap-transcode`)
- `BATCH_LOG_GROUP`: CloudWatch log group for Batch jobs
- `SQS_KEY`: SQS access key ID
- `SQS_SECRET`: SQS secret access key
- `SQS_URL`: SQS queue URL

## Chatbot variables

The chatbot reads its settings from `secrets/chatbot.env` (with Compose overrides where configured) and supports the following keys:

- `CHATBOT_TOKEN`: Telegram bot token
- `CHATBOT_DATABASE`: path to the shared SQLite database
- `FILES_REGION`: S3 region
- `FILES_ENDPOINT`: S3-compatible endpoint URL
- `FILES_BUCKET`: S3 bucket name
- `FILES_KEY`: S3 access key ID
- `FILES_SECRET`: S3 secret access key
- `FILES_BASE_URL`: public base URL for serving files
- `WEBSITE_URL`: public frontend URL
- `REPORT_RECIPIENTS`: comma-separated list of recipient IDs for scheduled reports

## OpenStreetMap sync

The OpenStreetMap sync service (`osm-bot`) is a separate service configured via `secrets/osm-bot.env` (or `<KEY>_FILE` / environment variables). It supports the following keys:

- `API_URL`: base address of the application API; in Compose the backend listens on port `8000` inside the network, so use `http://backend:8000`
- `BBOX`: area to synchronise as four comma-separated numbers `west,south,east,north` in degrees
- `OVERPASS_ENDPOINT`: Overpass API endpoint used for the inbound query
- `CHANGESET_SIZE`: maximum number of OpenStreetMap writes per push cycle (optional, default `100`)
- `MIN_AGE`: seconds a tree must exist before it is pushed (optional, default `3600`)
- `POLL_INTERVAL`: seconds between sync cycles (optional, default `3600`)
- `DATABASE`: the service's own SQLite file (optional, default `var/osm-bot.sqlite`); it must not point at the application database
- `CONTACT`: contact information embedded in the OpenStreetMap user agent
- `HASHTAG`: hashtag appended to every changeset comment (optional)
- `ACTIVITY`: link to the documented organised editing activity (optional)
- `OSM_TOKEN`: OAuth token for the deployment's OpenStreetMap account, with permission to create and edit nodes and changesets
- `APP_API_KEY`: service credential for the application API

### Service credential workflow

The service credential is minted from the backend CLI and printed once. Creating one without `--user` also creates a dedicated service account and grants it the `service` role, which allows tree creation, tree editing, tagging, and reading the change feed.

```sh
docker compose exec backend /app/bin/treemap create-api-token --name osm-bot
```

Set `APP_API_KEY=<printed-token>` in `secrets/osm-bot.env`, then start or restart the sync service. The token cannot be recovered from the database; if it is lost, revoke it and mint a new one.

To revoke a token, pass its numeric id, which is the middle segment of the printed value (`tm_<id>_<secret>`):

```sh
docker compose exec backend /app/bin/treemap revoke-api-token <id>
```

Revocation takes effect on the next API request; the sync service does not need a restart, but it will stay unhealthy until it is given a valid token.

## Observability

Error reporting and tracing are optional and are configured with plain environment variables.

- `SENTRY_DSN`: client key of the Sentry `backend` project; when unset, the application only writes logs
- `SENTRY_RELEASE`: git commit SHA that tags error reports; normally baked into the images at build time
- `SENTRY_TRACES_SAMPLE_RATE`: share of API requests that are traced, as a number between `0.0` and `1.0` (default `1.0`); out-of-range values are ignored
- `SENTRY_METRICS`: turns Application Metrics on or off (default on); set to `0` to stop sending request and queue metrics without a code change

Metrics are sent for every request and every processed queue message, without sampling.
Each request reports `http.server.request.duration` with the route pattern, the method and the status code, and requests that take 5 seconds or longer also increment `http.server.request.slow`.
A route pattern is the registered one, such as `/api/trees/{id}/photos`, never the raw URL, so the number of series stays bounded.
The queue consumer reports `queue.message.processed`, `queue.message.duration`, `queue.message.wait` and `queue.message.retried`, tagged with the command name.
