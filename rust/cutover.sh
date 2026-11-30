#!/bin/sh
# Cut a running HookWise deployment over from the Python image to the Rust image.
# Run from the deployment directory (where docker-compose.yml and .env live):
#   sh rust/cutover.sh <new-image>        e.g. ghcr.io/arumes31/hookwise:rust
# Steps (ADR-002, ADR-003, ADR-005): stop intake of new background work, drain the Celery
# queue, back up the database, refuse unless the schema is at the head Rust knows and every
# stored routing regex compiles under PCRE2, then start the Rust services under the same names.
set -eu

NEW_IMAGE=${1:?usage: sh rust/cutover.sh <new-image>}
COMPOSE=${COMPOSE:-docker compose}
BACKUP_DIR=${BACKUP_DIR:-./cutover-backup}
DRAIN_TIMEOUT=${DRAIN_TIMEOUT:-900}

say() { printf '%s cutover: %s\n' "$(date -u +%H:%M:%S)" "$*"; }
redis_cli() { $COMPOSE exec -T redis sh -c 'redis-cli -a "$REDIS_PASSWORD" --no-auth-warning "$@"' -- "$@"; }

say "pulling $NEW_IMAGE"
docker pull "$NEW_IMAGE"

say "stopping the scheduler so no new periodic work is queued"
$COMPOSE stop hookwise-beat

say "draining the Celery queue (timeout ${DRAIN_TIMEOUT}s); the web app keeps accepting webhooks into the outbox"
waited=0
while :; do
  queued=$(redis_cli LLEN celery | tr -d '\r')
  unacked=$(redis_cli HLEN unacked | tr -d '\r')
  [ "${queued:-0}" = "0" ] && [ "${unacked:-0}" = "0" ] && break
  [ "$waited" -ge "$DRAIN_TIMEOUT" ] && { say "queue not drained (queued=$queued unacked=$unacked); aborting, Python stays live"; $COMPOSE start hookwise-beat; exit 1; }
  sleep 5; waited=$((waited + 5))
done

say "stopping the Python web app and worker"
$COMPOSE stop hookwise-proxy hookwise-worker

mkdir -p "$BACKUP_DIR"
dump="$BACKUP_DIR/hookwise-$(date -u +%Y%m%dT%H%M%SZ).sql"
say "backing up the database to $dump"
$COMPOSE exec -T postgres sh -c 'pg_dump -U "$POSTGRES_USER" "$POSTGRES_DB"' > "$dump"
redis_cli --rdb - > "$dump.redis.rdb" 2>/dev/null || say "warning: Redis snapshot skipped"

say "checking the schema revision"
if ! $COMPOSE run --rm -T --no-deps -e AUTO_DB_UPGRADE=false hookwise-migrate flask db current 2>/dev/null | grep -q '(head)'; then
  say "the database is not at the Alembic head of the Python release; run 'flask db upgrade' first. Nothing changed."
  $COMPOSE start hookwise-proxy hookwise-worker hookwise-beat
  exit 1
fi

say "checking stored routing regexes under PCRE2 (ADR-005)"
if ! HOOKWISE_IMAGE="$NEW_IMAGE" $COMPOSE run --rm -T --no-deps hookwise-migrate hookwise check-regexes; then
  say "some stored regexes do not compile under PCRE2; rewrite them (list above) and run again. Nothing changed."
  $COMPOSE start hookwise-proxy hookwise-worker hookwise-beat
  exit 1
fi

say "switching services to $NEW_IMAGE"
HOOKWISE_IMAGE="$NEW_IMAGE" $COMPOSE up -d --no-build hookwise-migrate hookwise-proxy hookwise-worker hookwise-beat

say "waiting for /health"
for _ in $(seq 60); do
  if $COMPOSE exec -T hookwise-proxy hookwise healthcheck web; then say "done; backup in $dump"; exit 0; fi
  sleep 2
done
say "the Rust web app did not become healthy; roll back with: restore $dump and start the previous image"
exit 1
