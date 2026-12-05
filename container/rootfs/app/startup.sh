#!/bin/sh
set -e

DATABASE="/app/var/database.sqlite"

cd /app
mkdir -p /app/var/logs

# This is only needed for the dev server.
mkdir -p /app/static/_app/immutable

# The backend initializes and migrates the schema automatically on startup.
sqlite3 $DATABASE "PRAGMA journal_mode = WAL;"

exec /usr/bin/supervisord -nc /etc/supervisord.conf
