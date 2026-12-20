#!/usr/bin/env bash
#
# Point the overlay's links Job at a link-file hash. The Job's name also covers
# every corpus hash in the overlay, so the links are applied again whenever a
# text changes: a replaced book loses its links, and a renumbered one must be
# checked against the fingerprints.
#
# Run after the corpus Jobs are bumped.
#
# Usage: links_job_bump.sh <ingest-jobs dir> <links hash>
set -euo pipefail

dir="${1:?usage: links_job_bump.sh <ingest-jobs dir> <links hash>}"
links_hash="${2:?usage: links_job_bump.sh <ingest-jobs dir> <links hash>}"
manifest="$dir/ingest-links.yaml"

corpus_hashes=$(grep -h -A1 'name: DERIVED_HASH' "$dir"/ingest-*.yaml | grep 'value:' | LC_ALL=C sort)
job_hash=$(printf '%s\n%s\n' "$links_hash" "$corpus_hashes" | sha256sum | cut -c1-12)

perl -0777 -pi -e "
    s{(name: ingest-links-)\S+}{\${1}$job_hash}g;
    s{(- name: LINKS_HASH\n\s+value: ).*}{\${1}\"$links_hash\"};
" "$manifest"
echo "ingest-links -> $job_hash (files@$links_hash)"
