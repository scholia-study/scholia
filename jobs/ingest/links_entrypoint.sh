#!/usr/bin/env bash
#
# Entrypoint for the links Job: pulls the curated link files from Hetzner
# Object Storage, then applies them with the shared scripts/links.sh and the
# baked-in link_import binary. Runs after the corpus Jobs, because links
# resolve against the imported sentences (see ADR 0016).
#
# Two pull modes, as in entrypoint.sh:
#   LINKS_HASH set   — scholia-assets-auto/links/files@<hash>, uploaded by CI
#                      (hash = scripts/links_hash.sh).
#   LINKS_HASH unset — scholia-assets/links, the manually mirrored bucket.
set -euo pipefail

cd /app
source /app/scripts/lib.sh
source /app/job_lib.sh

job_summary() {
    awk '/ inserted, / {
        files++; inserted += $2; updated += $4; unchanged += $6; removed += $8
    } END {
        printf "%d files: %d inserted, %d updated, %d unchanged, %d removed\n",
            files, inserted, updated, unchanged, removed
    }' "$1"
}
job_report links "${LINKS_HASH:-manual}"

scholia_rclone_config
if [ -n "${LINKS_HASH:-}" ]; then
    SRC="scholia:scholia-assets-auto/links/files@${LINKS_HASH}"
    wait_for_artifact "$SRC"
else
    SRC="scholia:scholia-assets/links"
fi

echo "Pulling link files from ${SRC}..."
rclone sync "$SRC" /app/assets/links --fast-list --transfers=8

LINK_IMPORT_BIN=/usr/local/bin/link_import bash /app/scripts/links.sh
