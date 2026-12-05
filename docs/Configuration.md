# Configuration

The application is configured using a configuration file named `config.toml` and file-based secrets to set access tokens.
Please look in the example `services/backend/config.toml.dist` file for a list of available options and their meaning.
The application has built in sensible defaults and can run without a config file.
But normally you rename the file as `config.toml`, make edits and run the backend.

Sensitive data, such as S3 storage access keys, and the JWT secret, are read from file based secrets.
Those secrets are normally read from the `.secrets` directory, which can be changed in the config file.

A script to run the application with the config file and secrets mounted can look like this:

```sh
#!/bin/sh
mkdir -p var
docker run --detach -p 8002:8000 \
    --volume $PWD/var:/app/var \
    --volume $PWD/config.toml:/app/config.toml \
    --volume $PWD/.secrets:/app/.secrets \
    --env-file .env \
    --restart unless-stopped \
    --name treemap \
    ghcr.io/umonkey/treemap:latest
```

## Database setup

The database is read from an SQLite file `var/database.sqlite`.
(The name of this file can be changed in the config file.)

The backend automatically initializes an empty database and applies any pending schema migrations on startup using SQLite's `PRAGMA user_version`. You do not need to run `schema-sqlite.sql` or migration files manually.

## Secrets

API keys and tokens cannot be stored in the config file. Instead, they are read from the environment variables or files under `/run/secrets` with the same name. The backend supports the following secrets: FILES_KEY, FILES_SECRET, TURSO_TOKEN, JWT_SECRET, SMTP_HOST, SMTP_PORT, SMTP_USER, SMTP_SECRET, FROM_EMAIL, OPENROUTER_API_KEY.

`OPENROUTER_API_KEY` is optional and enables automated AI photo classification via OpenRouter. When unset, photo classification is skipped. The model can be overridden with `openrouter_model` in `config.toml` (defaults to `google/gemini-2.5-flash-lite`).

The OpenStreetMap sync service has its own two secrets; see [OpenStreetMap sync](#openstreetmap-sync) below.

When running the app in Fly.io, secrets must be set using the `fly secrets set K1=V K2=V` command.

## OpenStreetMap sync

The OpenStreetMap sync is a separate service with its own configuration file, `osm-bot.yaml`. The backend no longer reads OSM or Overpass settings, and it no longer reads OSM secrets; they belong to the sync service. The service reads the path in `OSM_BOT_CONFIG`, defaulting to `osm-bot.yaml` next to its working directory (`/app/osm-bot.yaml` in the image). A missing or unreadable file is a fatal startup error; there are no silent defaults for the whole file. Copy `services/osm-bot/osm-bot.yaml.dist` and adjust the area and contact for the deployment.

The supported keys are:

- `api_url`: base address of the application API. In compose the backend listens on port `8000` inside the network, so use `http://backend:8000`.
- `bbox`: area to synchronise as `[west, south, east, north]` in degrees.
- `overpass_endpoint`: Overpass API endpoint used for the inbound query.
- `changeset_size`: maximum number of OpenStreetMap writes per push cycle (optional, default `100`).
- `min_age`: seconds a tree must exist before it is pushed (optional, default `3600`).
- `poll_interval`: seconds between sync cycles (optional, default `3600`).
- `database`: the service's own SQLite file (optional, default `var/osm-bot.sqlite`). It must not point at the application database.
- `secrets_path`: directory holding the two secret files (optional, default `/run/secrets`).
- `contact`: contact information embedded in the OpenStreetMap user agent.
- `hashtag`: hashtag appended to every changeset comment (optional).
- `activity`: link to the documented organised editing activity (optional).

The service needs two secrets, read from the environment first and then from `<secrets_path>/<NAME>` or the lower-case file name:

- `OSM_TOKEN`: OAuth token for the deployment's OpenStreetMap account, with permission to create and edit nodes and changesets. In compose it is the `osm_token` secret, stored in `.secrets/osm_token.txt`.
- `APP_API_KEY`: service credential for the application API. In compose it is the `app_api_key` secret, stored in `.secrets/app_api_key.txt`.

### Service credential workflow

The service credential is minted from the backend CLI and printed once. Creating one without `--user` also creates a dedicated service account and grants it the `service` role, which allows tree creation, tree editing, tagging, and reading the change feed.

```sh
docker compose exec backend /app/bin/treemap create-api-token --name osm-bot
```

Copy the printed `tm_<id>_<secret>` value into `.secrets/app_api_key.txt`, then start or restart the sync service. The token cannot be recovered from the database; if it is lost, revoke it and mint a new one.

To revoke a token, pass its numeric id, which is the middle segment of the printed value:

```sh
docker compose exec backend /app/bin/treemap revoke-api-token <id>
```

Revocation takes effect on the next API request; the sync service does not need a restart, but it will stay unhealthy until it is given a valid token.

## Observability

Error reporting and tracing are optional and are configured with plain environment variables, not with files in the `.secrets` directory.
`SENTRY_DSN` holds the client key of the Sentry `backend` project and enables the integration; when it is unset, the application only writes logs as before.
`SENTRY_RELEASE` is the git commit SHA that tags the error reports; it is normally baked into the images at build time, so it is rarely set by hand.
`SENTRY_TRACES_SAMPLE_RATE` sets the share of API requests that are traced, as a number between 0.0 and 1.0 (default 1.0, every request is traced). Out-of-range values are ignored.
`SENTRY_METRICS` turns Application Metrics on or off (default on). Set it to `0` to stop sending request and queue metrics without a code change.

Metrics are sent for every request and every processed queue message, without sampling.
Each request reports `http.server.request.duration` with the route pattern, the method and the status code, and requests that take 5 seconds or longer also increment `http.server.request.slow`.
A route pattern is the registered one, such as `/api/trees/{id}/photos`, never the raw URL, so the number of series stays bounded.
The queue consumer reports `queue.message.processed`, `queue.message.duration`, `queue.message.wait` and `queue.message.retried`, tagged with the command name.
