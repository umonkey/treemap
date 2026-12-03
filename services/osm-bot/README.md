# OSM sync bot

Standalone service that keeps the application and OpenStreetMap in sync.

- **Pull** fetches every `natural=tree` node in a configured bbox from Overpass,
  mirrors it in the bot's own SQLite database, creates trees the app does not
  have yet, updates trees whose OSM node changed, and marks trees gone when
  their node disappeared.
- **Push** consumes the application journal and sends new trees, updates, and
  deletions to OSM through changesets. It skips its own writes, so pull results
  do not echo back.

The bot never connects to the application database. It reads and writes trees
only through `api_url` and authenticates with a service token. The `osm:id` tag
in the app is display data; the node-to-tree mapping belongs to the bot and is
rebuilt from that tag on every start.

## Configuration

The service reads `osm-bot.yaml` from `OSM_BOT_CONFIG`, defaulting to the file
next to the working directory (`/app/osm-bot.yaml` in the image). A missing file
is fatal. `osm-bot.yaml.dist` lists every key with its default.

The YAML file itself is required; a missing or unreadable file is a startup
error, never a silent fallback.

## Secrets

Two secrets are required for `run`, and neither is needed for `status`:

| Name          | Purpose                                       |
| ------------- | --------------------------------------------- |
| `OSM_TOKEN`   | OAuth token for the OpenStreetMap API         |
| `APP_API_KEY` | Service token for the application API         |

Each is read from the environment first, then from `<secrets_path>/<NAME>`,
then from `<secrets_path>/<name>`.

## Run modes

```
osm-bot                      # same as `osm-bot run`
osm-bot run --once           # a single cycle
osm-bot run --pull-only      # skip push
osm-bot run --push-only      # skip pull
osm-bot run --dry-run        # log intended actions, skip OSM and app writes
osm-bot status               # healthcheck
```

`run` bootstraps the mapping and push queue from the app, then loops every
`poll_interval` seconds. `--once` exits non-zero when the cycle fails; the loop
keeps running and logs failures, leaving `last_success_at` untouched.

A failed pull never advances `last_success_at` or the journal cursor.

## Healthcheck

`osm-bot status` exits 0 when `last_success_at` is within
`max(2 * poll_interval, 600)` seconds, and 1 otherwise. Status opens the
database only if it already exists, so a healthcheck never creates one.

## Local development

```
cp osm-bot.yaml.dist osm-bot.yaml
cargo run -- run --once --dry-run
```

The bot's database is rebuildable; deleting `var/osm-bot.sqlite` costs one
recovery cycle, not data.

## Verification

```
make check
```

Runs clippy with `-D warnings`, `cargo fmt --check`, `cargo check`, and the unit
tests. Tests never touch the network.
