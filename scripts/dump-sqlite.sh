#!/usr/bin/env bash
# Dump a SQLite database to a gzipped SQL file.
#
# Usage:
#   scripts/dump-sqlite.sh <path-to-sqlite-db>
#   ALMONDS_DB_PATH=/path/to/db scripts/dump-sqlite.sh
#
# Output goes to $EXPORT_PATH (default: /tmp/exports).
set -euo pipefail

umask 077

DB_PATH="${1:-${ALMONDS_DB_PATH:-}}"

if [[ -z "$DB_PATH" ]]; then
  echo "usage: $(basename "$0") <path-to-sqlite-db>" >&2
  echo "   or: ALMONDS_DB_PATH=/path/to/db $(basename "$0")" >&2
  exit 1
fi

if ! command -v sqlite3 >/dev/null 2>&1; then
  echo "error: sqlite3 is required but not installed" >&2
  exit 1
fi

if [[ ! -f "$DB_PATH" ]]; then
  echo "error: database not found: $DB_PATH" >&2
  exit 1
fi

OUT_DIR="${EXPORT_PATH:-/tmp/exports}"
mkdir -p "$OUT_DIR"

STAMP="$(date +%Y%m%d-%H%M%S)"
BASE="$(basename "$DB_PATH" .db)"
OUT="$OUT_DIR/${BASE}-${STAMP}.sql.gz"

TMP="$(mktemp "${TMPDIR:-/tmp}/sqlite-dump.XXXXXX.db")"
PARTIAL="${OUT}.partial"

cleanup() {
  rm -f "$TMP" "$PARTIAL"
}
trap cleanup EXIT

# Snapshot first so the dump is consistent even with WAL / a running app.
sqlite3 -cmd ".timeout 5000" "$DB_PATH" ".backup '$TMP'"

sqlite3 "$TMP" .dump | gzip -c > "$PARTIAL"
mv "$PARTIAL" "$OUT"

echo "$OUT"
