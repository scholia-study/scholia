#!/usr/bin/env bash
#
# Apply every curated passage-link file (assets/links/internal/*.yaml) with link_import.
# Run after the corpora are imported: a file whose two books are not both in
# the database is skipped, so this is safe on a partial shelf.
#
# Usage: links.sh [importer flags...]
#   e.g. links.sh --dry-run
#        links.sh --database-url postgres://…/scratch
#
# The job image sets LINK_IMPORT_BIN (binary baked in); locally the importer
# is cargo-built.
set -euo pipefail

if [ "${1:-}" = "--" ]; then shift; fi

if [ -n "${LINK_IMPORT_BIN:-}" ]; then
    BIN="$LINK_IMPORT_BIN"
else
    cargo build -p link_import --release
    BIN=target/release/link_import
fi

shopt -s nullglob
for file in assets/links/internal/*.yaml; do
    "$BIN" --input-file "$file" "$@"
done
