#!/usr/bin/env bash
#
# Print the content hash of the curated link files (assets/links/**/*.yaml):
# CI keys the bucket upload scholia-assets-auto/links/files@<hash> with it.
# Covers file bytes and repo-relative paths, like derived_hash.sh.
#
# Run from the repo root.
set -euo pipefail

files=$(find assets/links -name '*.yaml' | LC_ALL=C sort)
if [ -z "$files" ]; then
    echo "error: no link files under assets/links" >&2
    exit 1
fi

echo "$files" | xargs sha256sum | sha256sum | cut -c1-12
