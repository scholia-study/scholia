#!/usr/bin/env bash
#
# Apply every curated link file with link_import: passage links between two
# books (assets/links/internal/*.yaml), then references to external sources
# (assets/links/external/<author>/*.yaml, sources in assets/links/bibliography.yaml).
# Run after the corpora are imported: a file whose books are not all in the
# database is skipped, so this is safe on a partial shelf. A file that fails
# applies nothing; the others still run, and the script then exits non-zero.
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
failed=()
for file in assets/links/internal/*.yaml assets/links/external/*.yaml assets/links/external/*/*.yaml; do
    "$BIN" --input-file "$file" "$@" || failed+=("$file")
done

if [ "${#failed[@]}" -gt 0 ]; then
    echo "error: ${#failed[@]} link file(s) not applied:" >&2
    printf '  %s\n' "${failed[@]}" >&2
    exit 1
fi
