# OSM sync bot

Standalone service that keeps the application and OpenStreetMap in sync.

- **Pull** fetches every `natural=tree` node in a configured region or bbox from
  Overpass, mirrors it in the bot's own SQLite database, creates trees the app
  does not have yet, updates trees whose OSM node changed, and marks trees gone
  when their node disappeared.
- **Push** consumes the application journal and sends new trees, updates, and
  deletions to OSM through changesets. It skips its own writes, so pull results
  do not echo back.

The bot never connects to the application database. It reads and writes trees
only through `API_URL` and authenticates with a service token. The `osm:id` tag
in the app is display data; the node-to-tree mapping belongs to the bot and is
rebuilt from that tag on every start.

## Configuration and Secrets

All configuration and secrets are read from `<KEY>_FILE` (reads and trims the
referenced file) or `<KEY>` in the environment. Empty values are treated as
unset.

| Key                 | Required for `run` | Default              | Purpose                                              |
| ------------------- | ------------------ | -------------------- | ---------------------------------------------------- |
| `API_URL`           | yes                | —                    | Base URL of the application API                      |
| `SOURCE_REGION`     | one of             | —                    | Administrative region name for Overpass area query   |
| `SOURCE_BBOX`       | one of             | —                    | Sync area as `west,south,east,north` in degrees      |
| `OVERPASS_ENDPOINT` | yes                | —                    | Overpass API endpoint                                |
| `CONTACT`           | yes                | —                    | Contact information embedded in the OSM user agent   |
| `OSM_TOKEN`         | yes                | —                    | OAuth token for the OpenStreetMap API                |
| `APP_API_KEY`       | yes                | —                    | Service token for the application API                |
| `CHANGESET_SIZE`    | no                 | `100`                | Maximum number of OSM writes per push cycle          |
| `MIN_AGE`           | no                 | `3600`               | Minimum tree age in seconds before pushing to OSM    |
| `POLL_INTERVAL`     | no                 | `3600`               | Seconds between synchronisation cycles               |
| `DATABASE`          | no                 | `var/osm-bot.sqlite` | Path to the bot's own SQLite database                |
| `HASHTAG`           | no                 | —                    | Hashtag appended to every changeset comment          |
| `ACTIVITY`          | no                 | —                    | Activity link appended to every changeset comment    |

`status` only reads `DATABASE` and `POLL_INTERVAL`.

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
API_URL=http://localhost:8000 \
SOURCE_REGION=Yerevan \
OVERPASS_ENDPOINT=https://overpass-api.de/api/interpreter \
CONTACT=you@example.com \
OSM_TOKEN=... \
APP_API_KEY=... \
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
