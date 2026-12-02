#!/usr/bin/env bash
# Dump a SQLite database to a plain SQL file.
#
# Usage:
#   scripts/dump-sqlite.sh <path-to-sqlite-db> [output-path]
#   ALMONDS_DB_PATH=/path/to/db scripts/dump-sqlite.sh [output-path]
#
# If output-path is omitted, writes to $EXPORT_PATH (default: /tmp/exports).
# If output-path is a directory (existing or trailing slash), a timestamped
# file is created inside it; otherwise it is used as the exact file path.
set -euo pipefail

umask 077

DB_PATH="${1:-${ALMONDS_DB_PATH:-}}"
DEST="${2:-}"

if [[ -z "$DB_PATH" ]]; then
  echo "usage: $(basename "$0") <path-to-sqlite-db> [output-path]" >&2
  echo "   or: ALMONDS_DB_PATH=/path/to/db $(basename "$0") [output-path]" >&2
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

STAMP="$(date +%Y%m%d-%H%M%S)"
BASE="$(basename "$DB_PATH" .db)"
DEFAULT_DIR="${EXPORT_PATH:-/tmp/exports}"

if [[ -z "$DEST" ]]; then
  mkdir -p "$DEFAULT_DIR"
  OUT="$DEFAULT_DIR/${BASE}-${STAMP}.sql"
elif [[ -d "$DEST" || "$DEST" == */ ]]; then
  mkdir -p "$DEST"
  OUT="${DEST%/}/${BASE}-${STAMP}.sql"
else
  mkdir -p "$(dirname "$DEST")"
  OUT="$DEST"
fi

TMP="$(mktemp "${TMPDIR:-/tmp}/sqlite-dump.XXXXXX.db")"
PARTIAL="${OUT}.partial"

cleanup() {
  rm -f "$TMP" "$PARTIAL"
}
trap cleanup EXIT

# Snapshot first so the dump is consistent even with WAL / a running app.
sqlite3 -cmd ".timeout 5000" "$DB_PATH" ".backup '$TMP'"

sqlite3 "$TMP" .dump > "$PARTIAL"
mv "$PARTIAL" "$OUT"

echo "$OUT"
