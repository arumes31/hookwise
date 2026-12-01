#!/bin/sh
# Cut a running HookWise deployment over from the Python image to the Rust image.
# Run from the deployment directory (where the compose file and .env live):
#   HOOKWISE_IMAGE=<new-image> sh rust/cutover.sh            (COMPOSE="docker compose -f ..." to pick a file)
# Steps (ADR-002, ADR-003, ADR-005):
#   1. stop the web app, so no new webhook or job enters the Celery queue;
#   2. let the Python worker drain the queue (Celery list and unacked jobs), then stop worker and beat;
#   3. back up Postgres (and a Redis snapshot);
#   4. with the new image: verify every stored routing regex compiles under PCRE2, then migrate;
#   5. start the Rust services under the same names and wait for /health.
# Webhooks sent during steps 1-5 are refused (503/connection refused); senders retry.
set -eu

NEW_IMAGE=${HOOKWISE_IMAGE:?set HOOKWISE_IMAGE to the Rust image}
export HOOKWISE_IMAGE="$NEW_IMAGE"
COMPOSE=${COMPOSE:-docker compose}
BACKUP_DIR=${BACKUP_DIR:-./cutover-backup}
DRAIN_TIMEOUT=${DRAIN_TIMEOUT:-900}

say() { printf '%s cutover: %s\n' "$(date -u +%H:%M:%S)" "$*"; }
redis_cli() { $COMPOSE exec -T redis sh -c 'redis-cli -a "$REDIS_PASSWORD" --no-auth-warning "$@"' -- "$@"; }
rollback() {
  say "$1 Nothing was switched; restarting the Python services."
  $COMPOSE up -d --no-recreate hookwise-proxy hookwise-worker hookwise-beat >/dev/null 2>&1 || $COMPOSE start hookwise-proxy hookwise-worker hookwise-beat
  exit 1
}

docker image inspect "$NEW_IMAGE" >/dev/null 2>&1 || { say "pulling $NEW_IMAGE"; docker pull "$NEW_IMAGE"; }

say "stopping the web app and the scheduler: no new work enters the queue"
$COMPOSE stop hookwise-proxy hookwise-beat

say "draining the Celery queue (timeout ${DRAIN_TIMEOUT}s)"
waited=0
while :; do
  queued=$(redis_cli LLEN celery | tr -d '\r')
  unacked=$(redis_cli HLEN unacked | tr -d '\r')
  [ "${queued:-0}" = "0" ] && [ "${unacked:-0}" = "0" ] && break
  [ "$waited" -ge "$DRAIN_TIMEOUT" ] && rollback "queue not drained (queued=$queued unacked=$unacked)."
  sleep 5; waited=$((waited + 5))
done
say "queue drained; stopping the Python worker"
$COMPOSE stop hookwise-worker

mkdir -p "$BACKUP_DIR"
dump="$BACKUP_DIR/hookwise-$(date -u +%Y%m%dT%H%M%SZ).sql"
say "backing up the database to $dump"
$COMPOSE exec -T postgres sh -c 'pg_dump -U "$POSTGRES_USER" "$POSTGRES_DB"' > "$dump"
redis_cli SAVE >/dev/null 2>&1 || say "warning: Redis SAVE failed (snapshot skipped)"

say "checking stored routing regexes under PCRE2 (ADR-005)"
$COMPOSE run --rm -T --no-deps hookwise-migrate hookwise check-regexes \
  || rollback "some stored regexes do not compile under PCRE2; rewrite them (listed above) and run again."

say "migrating the schema with the Rust image (no-op when already at head)"
$COMPOSE run --rm -T --no-deps hookwise-migrate hookwise migrate \
  || rollback "the Rust migration refused the database (see above); the backup is $dump."

say "starting the Rust services"
$COMPOSE up -d --no-build --force-recreate hookwise-proxy hookwise-worker hookwise-beat

say "waiting for /health"
for _ in $(seq 60); do
  if $COMPOSE exec -T hookwise-proxy hookwise healthcheck web 2>/dev/null; then say "done; backup in $dump"; exit 0; fi
  sleep 2
done
say "the Rust web app did not become healthy. Roll back: restore $dump and start the previous image."
exit 1
