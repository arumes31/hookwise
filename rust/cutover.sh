#!/bin/sh
# Cut a running HookWise deployment over from the Python image to the Rust image.
# Run from the deployment directory (where the compose file and .env live):
#   HOOKWISE_IMAGE=<new-image> sh rust/cutover.sh            (COMPOSE="docker compose -f ..." to pick a file)
# Steps (ADR-002, ADR-003, ADR-005):
#   1. regex gate, nothing stopped yet: every stored routing regex compiles under PCRE2 and every rule
#      gives the same result as the Python release on the endpoints' recent payloads;
#   2. stop the web app and beat, so no new webhook or job enters the Celery queue;
#   3. let the Python worker drain the queue (Celery list and unacked jobs), then stop it gracefully;
#   4. back up Postgres (and a Redis snapshot);
#   5. migrate with the new image (no-op at head), start the Rust services, wait for /health.
# Webhooks sent during steps 2-5 are refused (503/connection refused); senders retry.
# Any failure (or an interrupt) during steps 2-5 restarts the Python services.
set -eu
umask 077  # the backup and the regex sample hold secrets

NEW_IMAGE=${HOOKWISE_IMAGE:?set HOOKWISE_IMAGE to the Rust image}
export HOOKWISE_IMAGE="$NEW_IMAGE"
COMPOSE=${COMPOSE:-docker compose}
BACKUP_DIR=${BACKUP_DIR:-./cutover-backup}
DRAIN_TIMEOUT=${DRAIN_TIMEOUT:-900}
dump="(none yet)"

say() { printf '%s cutover: %s\n' "$(date -u +%H:%M:%S)" "$*"; }
redis_cli() { $COMPOSE exec -T redis sh -c 'redis-cli -a "$REDIS_PASSWORD" --no-auth-warning "$@"' -- "$@"; }
# True when no Celery job is waiting or held by a worker; an unreadable count (Redis error) is not empty.
queue_empty() {
  queued=$(redis_cli LLEN celery | tr -d '\r')
  unacked=$(redis_cli HLEN unacked | tr -d '\r')
  [ "$queued" = "0" ] && [ "$unacked" = "0" ]
}
rollback() {
  trap '' INT TERM HUP  # a second Ctrl-C must not interrupt the restart
  say "$1 Nothing was switched; restarting the Python services."
  # --no-deps: do not re-run the old migrate job (a refused schema would keep everything down).
  $COMPOSE up -d --no-recreate --no-deps hookwise-proxy hookwise-worker hookwise-beat \
    || say "restarting failed; start them by hand: $COMPOSE start hookwise-proxy hookwise-worker hookwise-beat"
  exit 1
}
manual_rollback() {
  say "To roll back: 1. $COMPOSE stop hookwise-proxy hookwise-worker hookwise-beat"
  say "  2. restore the state at the switch (later writes are lost): $COMPOSE exec -T postgres sh -c 'psql -U \"\$POSTGRES_USER\" -d \"\$POSTGRES_DB\" -c \"DROP SCHEMA public CASCADE; CREATE SCHEMA public;\"'"
  say "     then: $COMPOSE exec -T postgres sh -c 'psql -v ON_ERROR_STOP=1 -U \"\$POSTGRES_USER\" \"\$POSTGRES_DB\"' < $dump"
  say "  3. the previous compose file has no backend network; put the database and Redis back on the default one:"
  say "     docker network connect ${PROJECT}_default hookwise-db; docker network connect ${PROJECT}_default hookwise-redis"
  say "  4. start the previous release with its own compose file (this one runs Rust commands its image lacks):"
  say "     docker tag $OLD_IMAGE_ID $OLD_IMAGE; docker compose -f <previous compose file> up -d --no-deps --force-recreate hookwise-proxy hookwise-worker hookwise-beat"
}

# The running Python image, by ID: its tag may already name the new image (a pull or a .env edit).
old_proxy=$($COMPOSE ps -aq hookwise-proxy | head -n1)
[ -n "$old_proxy" ] || { say "no hookwise-proxy container found; run this from the deployment directory. Nothing changed."; exit 1; }
OLD_IMAGE=$(docker inspect -f '{{.Config.Image}}' "$old_proxy")
PROJECT=$(docker inspect -f '{{index .Config.Labels "com.docker.compose.project"}}' "$old_proxy")
OLD_IMAGE_ID=$(docker inspect -f '{{.Image}}' "$old_proxy")
OLD_RUN_IMAGE=hookwise-cutover-old:python
docker tag "$OLD_IMAGE_ID" "$OLD_RUN_IMAGE"

say "pulling $NEW_IMAGE"
docker pull "$NEW_IMAGE" || say "pull failed; using the local $NEW_IMAGE (a local build)"
NEW_IMAGE_ID=$(docker image inspect -f '{{.Id}}' "$NEW_IMAGE" 2>/dev/null || true)
if [ -z "$NEW_IMAGE_ID" ] || [ "$NEW_IMAGE_ID" = "$OLD_IMAGE_ID" ] \
  || ! docker run --rm "$NEW_IMAGE" hookwise --help >/dev/null 2>&1; then
  say "$NEW_IMAGE is missing, is the running Python image, or has no hookwise binary; pull or build the Rust release and run again. Nothing changed."
  exit 1
fi

# ADR-005 gate, before anything stops: every stored routing regex must compile under PCRE2, and
# evaluating each rule on the endpoints' recent payloads must give the same result as the
# Python release (its own code, run in the old image).
say "checking stored routing regexes under PCRE2 (ADR-005)"
# Without DATABASE_APP_USER: the migration below creates that role.
$COMPOSE run --rm -T --no-deps -e DATABASE_APP_USER= hookwise-migrate hookwise check-regexes \
  || { say "some stored regexes do not compile under PCRE2; rewrite them (listed above) and run again. Nothing changed."; exit 1; }
sample=$(mktemp)
trap 'rm -f "$sample"' EXIT  # holds patterns and payload values
HOOKWISE_IMAGE="$OLD_RUN_IMAGE" $COMPOSE run --rm -T --no-deps hookwise-migrate python - \
  < "$(dirname "$0")/cutover_regex_sample.py" > "$sample" \
  || { say "could not evaluate the rules with the Python release ($OLD_IMAGE, $OLD_IMAGE_ID). Nothing changed."; exit 1; }
$COMPOSE run --rm -T --no-deps hookwise-migrate hookwise check-regexes --compare < "$sample" \
  || { say "PCRE2 and the Python release disagree on the rules above; rewrite them and run again. Nothing changed."; exit 1; }
rm -f "$sample"

say "stopping the web app and the scheduler: no new work enters the queue"
# From here until the switch, an interrupted run restarts the Python services.
trap 'rollback "interrupted."' INT TERM HUP
$COMPOSE stop hookwise-proxy hookwise-beat || rollback "stopping the web app or the scheduler failed."

say "draining the Celery queue (timeout ${DRAIN_TIMEOUT}s)"
waited=0
while :; do
  queue_empty && break
  [ "$waited" -ge "$DRAIN_TIMEOUT" ] && rollback "queue not drained (queued=$queued unacked=$unacked)."
  sleep 5; waited=$((waited + 5))
done
say "queue drained; stopping the Python worker (warm shutdown: running tasks finish first)"
# Celery acks on receipt, so a task can still be running; SIGTERM makes it finish before exiting
# (hard limit 300 s by default, LLM tasks LLM_TIMEOUT + 30 = 930 s), and the timeout keeps compose from killing it early.
$COMPOSE stop -t "${WORKER_STOP_TIMEOUT:-960}" hookwise-worker || rollback "stopping the Python worker failed."
# A task that ran during the shutdown can queue new work (a retry with a countdown); the Rust
# worker never reads Celery messages, so that job would be lost.
queue_empty || rollback "the stopping worker left jobs in the queue (queued=$queued unacked=$unacked, e.g. a retry); run the script again once they are done."

mkdir -p "$BACKUP_DIR" || rollback "cannot create $BACKUP_DIR."
dump="$BACKUP_DIR/hookwise-$(date -u +%Y%m%dT%H%M%SZ).sql"
say "backing up the database to $dump"
$COMPOSE exec -T postgres sh -c 'pg_dump -U "$POSTGRES_USER" "$POSTGRES_DB"' > "$dump" \
  || rollback "the database backup failed."
[ -s "$dump" ] || rollback "the database backup $dump is empty."
redis_cli SAVE >/dev/null 2>&1 || say "warning: Redis SAVE failed (snapshot skipped)"

say "migrating the schema with the Rust image (no-op when already at head)"
$COMPOSE run --rm -T --no-deps hookwise-migrate hookwise migrate \
  || rollback "the Rust migration refused the database (see above); the backup is $dump."

say "starting the Rust services"
trap - INT TERM HUP  # recreating replaces the Python containers: no automatic rollback past this point
$COMPOSE up -d --no-build --force-recreate hookwise-proxy hookwise-worker hookwise-beat \
  || { say "starting the Rust services failed (see above); the Python containers may already be replaced."; manual_rollback; exit 1; }

say "waiting for /health"
for _ in $(seq 60); do
  if $COMPOSE exec -T hookwise-proxy hookwise healthcheck web 2>/dev/null; then say "done; backup in $dump"; exit 0; fi
  sleep 2
done
say "the Rust web app did not become healthy ($COMPOSE logs hookwise-proxy); the Rust worker and scheduler are running."
manual_rollback
exit 1
