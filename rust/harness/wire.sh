#!/bin/sh
# Wire every endpoint listed in wired/*.txt to hookwise-core (paths from research/url_map.tsv).
# Lines starting with "/" are raw axum routes (paths outside Flask's url_map, e.g. /socket.io/);
# a line "*" wires the catch-all, so unknown paths get the core's own 404/405.
# CRs are dropped: a Windows checkout gives the .txt files CRLF line endings.
set -e
cd /src
routes=$(cat rust/harness/wired/*.txt | tr -d '\r' | grep -v '^#' | grep -v '^[[:space:]]*$' | while read -r ep; do
  case "$ep" in
    /* | "*") echo "$ep" ;;
    *) awk -F'\t' -v ep="$ep" '$1 == ep { print $2 }' rust/research/url_map.tsv ;;
  esac
done | sed -E 's/<path:([a-z_]+)>/{*\1}/g; s/<(int:)?([a-z_]+)>/{\2}/g' | sort -u)
set -f  # no globbing from here on: the catch-all route "*" must reach wire as it is
args=$(printf '%s\n' "$routes" | sed 's/^/--route /' | tr '\n' ' ')
# shellcheck disable=SC2086
rust-anything app wire . rust/core $args --skip-gate --no-check
