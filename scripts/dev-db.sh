#!/usr/bin/env bash
# Start (idempotent) a local Postgres 16 for dev/test via podman.
set -euo pipefail

NAME=kemanaduit-db
DB=kemanaduit

# Older checkouts created `cashtracker-db` (user/db `cashtracker`); keep using it if present.
if ! podman container exists "$NAME" && podman container exists cashtracker-db; then
  NAME=cashtracker-db
  DB=cashtracker
fi

if ! podman container exists "$NAME"; then
  podman run -d --name "$NAME" \
    -e POSTGRES_USER="$DB" \
    -e POSTGRES_PASSWORD="$DB" \
    -e POSTGRES_DB="$DB" \
    -p 5432:5432 \
    -v kemanaduit-pgdata:/var/lib/postgresql/data \
    docker.io/library/postgres:16
elif [ "$(podman inspect -f '{{.State.Running}}' "$NAME")" != "true" ]; then
  podman start "$NAME"
fi

for _ in $(seq 1 30); do
  if podman exec "$NAME" pg_isready -U "$DB" -d "$DB" >/dev/null 2>&1; then
    echo "postgres ready on localhost:5432 (container $NAME, db $DB)"
    exit 0
  fi
  sleep 1
done
echo "postgres did not become ready" >&2
exit 1
