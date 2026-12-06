#!/bin/sh
set -e

DATABASE="/app/var/database.sqlite"
QUEUE_DATABASE="/app/var/queue.sqlite"

cd /app
mkdir -p /app/var/logs

# This is only needed for the dev server.
mkdir -p /app/static/_app/immutable

# The journal mode is a persistent property of the database file. Setting it
# here, before supervisord starts the workers, keeps those processes from
# racing to switch the journal mode as they boot. The backend initializes and
# migrates the schema automatically on startup.
sqlite3 $DATABASE "PRAGMA journal_mode = WAL;"
sqlite3 $QUEUE_DATABASE "PRAGMA journal_mode = WAL;"

exec /usr/bin/supervisord -nc /etc/supervisord.conf
