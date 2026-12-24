#!/usr/bin/env bash
# Start (idempotent) a local Postgres 16 for dev/test via podman.
set -euo pipefail

NAME=cashtracker-db

if ! podman container exists "$NAME"; then
  podman run -d --name "$NAME" \
    -e POSTGRES_USER=cashtracker \
    -e POSTGRES_PASSWORD=cashtracker \
    -e POSTGRES_DB=cashtracker \
    -p 5432:5432 \
    -v cashtracker-pgdata:/var/lib/postgresql/data \
    docker.io/library/postgres:16
elif [ "$(podman inspect -f '{{.State.Running}}' "$NAME")" != "true" ]; then
  podman start "$NAME"
fi

for _ in $(seq 1 30); do
  if podman exec "$NAME" pg_isready -U cashtracker -d cashtracker >/dev/null 2>&1; then
    echo "postgres ready on localhost:5432"
    exit 0
  fi
  sleep 1
done
echo "postgres did not become ready" >&2
exit 1
