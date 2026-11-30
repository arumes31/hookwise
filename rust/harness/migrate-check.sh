#!/bin/sh
# ADR-006 proof: the Rust migrations (rust/core/migrations, src/migrate.rs) build exactly what Alembic builds.
#   (a) empty DB: flask db upgrade vs Rust upgrade, pg_dump --schema-only and every row identical
#   (b) Alembic to an older revision, seed rows the later migrations act on, then finish with Rust vs with Alembic
#   (c) Rust upgrade on a DB already at head changes nothing
# Run in the harness toolbox:
#   docker compose -p hw-migrate -f rust/harness/compose.yml run --rm -T toolbox sh rust/harness/migrate-check.sh
# Nothing is normalised in the schema dumps. Rows are compared sorted, with Fernet values decrypted (random IVs).
set -eu
cd /src
H=/src/rust/harness
export FLASK_APP=hookwise:create_app PGOPTIONS="-c client_min_messages=warning"
# create_app runs the RBAC schema bridge before migrating; only the scenarios that ask for it get it.
export RBAC_SCHEMA_BOOTSTRAP=false
URL="postgresql://$PGUSER:$PGPASSWORD@$PGHOST:5432"
OUT=$(mktemp -d)
(cd rust/core && cargo build -q --example migrate)
RUST_MIGRATE="${CARGO_TARGET_DIR:-/src/rust/core/target}/debug/examples/migrate"

fresh() { psql -q -d postgres -c "DROP DATABASE IF EXISTS $1" -c "CREATE DATABASE $1 ${2:+TEMPLATE $2}"; }
alembic() { DATABASE_URL="$URL/$1" flask db upgrade "$2" >"$OUT/alembic.log" 2>&1 || { cat "$OUT/alembic.log"; return 1; }; }
rust() { DATABASE_URL="$URL/$1" "$RUST_MIGRATE" >"$OUT/rust.log" 2>&1 || { cat "$OUT/rust.log"; return 1; }; }
revision() { psql -At -d "$1" -c "SELECT string_agg(version_num, ',' ORDER BY version_num) FROM alembic_version"; }
snapshot() {
	pg_dump --schema-only --no-owner --no-privileges --restrict-key=migratecheck -d "$1" >"$OUT/$2.schema"
	python3 -I "$H/migrate_check.py" rows "$1" >"$OUT/$2.rows"
}
same() { # label db_a db_b
	snapshot "$2" a
	snapshot "$3" b
	diff -u "$OUT/a.schema" "$OUT/b.schema" && diff -u "$OUT/a.rows" "$OUT/b.rows" || { echo "FAIL $1"; exit 1; }
	echo "ok   $1"
}

echo "(a) fresh database"
fresh mc_alembic && alembic mc_alembic head
fresh mc_rust && rust mc_rust
same "fresh: flask db upgrade == Rust upgrade" mc_alembic mc_rust

echo "(b) Alembic to a revision, seed, finish with Rust vs Alembic"
# revision:scenario[:bridge]. Each stops just before an inspector-based or data migration, or on one side of the fork.
for case in \
	8ed2564b4bb6:base \
	c2d3e4f5g6h7:precreated-user \
	4f9e6d8c9a3b:base \
	e7d4f6c5b2a1:base \
	28b844700e7a:stale-column \
	c4e5f6a7b8c9:partial-lifecycle \
	9a2d4f6e8b1c:lifecycle-rows \
	4bd1a6b2c3d4:endpoint-secrets \
	a6c1d9e2f4b7:otp-secrets \
	6b4e2d1f9a7c:entra-users:bridge \
	6b4e2d1f9a7c:entra-users-no-epoch:bridge \
	e4b7c1d9a2f6:mappings \
	c9a7b2e4d6f8:deliveries; do
	rev=${case%%:*} rest=${case#*:}
	scenario=${rest%%:*}
	fresh mc_base && alembic mc_base "$rev"
	if [ "${rest#*:}" = bridge ]; then
		DATABASE_URL="$URL/mc_base" RBAC_SCHEMA_BOOTSTRAP=true flask db current >/dev/null 2>&1
	fi
	python3 -I "$H/migrate_check.py" seed mc_base "$scenario"
	fresh mc_alembic mc_base && fresh mc_rust mc_base
	alembic mc_alembic head
	rust mc_rust
	same "from $(revision mc_base) ($scenario${rest#"$scenario"}): Alembic == Rust" mc_alembic mc_rust
done

# c8e3f1a2b5d6 refuses an OTP seed that is neither Fernet nor Base32: both tools fail and leave the database as it was.
fresh mc_base && alembic mc_base a6c1d9e2f4b7 && python3 -I "$H/migrate_check.py" seed mc_base bad-otp
fresh mc_alembic mc_base && fresh mc_rust mc_base
if alembic mc_alembic head >/dev/null || rust mc_rust >/dev/null; then echo "FAIL bad OTP seed was accepted"; exit 1; fi
grep -q "is not a valid legacy Base32 seed" "$OUT/rust.log" || { cat "$OUT/rust.log"; echo "FAIL Rust error"; exit 1; }
same "bad OTP seed: both refuse, both stay at $(revision mc_rust)" mc_alembic mc_rust

echo "(c) Rust upgrade at head is a no-op"
fresh mc_alembic && alembic mc_alembic head
fresh mc_rust && rust mc_rust
for db in mc_alembic mc_rust; do
	snapshot "$db" before
	rust "$db"
	snapshot "$db" after
	diff -u "$OUT/before.schema" "$OUT/after.schema" && diff -u "$OUT/before.rows" "$OUT/after.rows" || { echo "FAIL no-op $db"; exit 1; }
	echo "ok   $db at $(revision "$db"): unchanged"
done
DATABASE_URL="$URL/mc_rust" flask db current 2>/dev/null | grep -q "c7e9f1a3b5d7 (head)" || { echo "FAIL flask db current"; exit 1; }
echo "ok   flask db current on the Rust-migrated database: c7e9f1a3b5d7 (head)"

psql -q -d postgres -c "DROP DATABASE mc_base" -c "DROP DATABASE mc_alembic" -c "DROP DATABASE mc_rust"
echo "migrate-check: all checks passed"
