#!/usr/bin/env bash
#
# Import one corpus's struct JSON(s) into Postgres — THE per-corpus ingest
# manifest. Every struct-importer corpus is one case below; local dev
# (`just db <corpus>`) and the ingest job image both run this script, so a
# corpus can never exist locally but be missing from the deploy path.
#
# Usage: ingest.sh <corpus> [importer flags...]
#   e.g. ingest.sh kant1 --dry-run
#        ingest.sh ibsen1 --database-url postgres://…/scratch
#
# Source-language editions import first: a translation import looks the source
# book up by slug to thread sentence + node alignments.
#
# The job image sets STRUCT_TO_DB_BIN (binary baked in); locally the importer
# is cargo-built. Bible is NOT here — it has its own importer + fetch flow
# (scripts/db_bible.sh).
#
# Run from the repo root (or /app in the job image). Requires structs to be
# built first: `just struct <corpus>` (locally) or the bucket sync (job).
set -euo pipefail

source "$(dirname "$0")/lib.sh"

corpus="${1:?usage: ingest.sh <corpus> [importer flags...] | ingest.sh --list}"
shift

# The corpus roster, one per line — `just db-reload` iterates this.
if [ "$corpus" = "--list" ]; then
    printf '%s\n' "${SCHOLIA_CORPORA[@]}"
    exit 0
fi

if ! scholia_corpus_known "$corpus"; then
    echo "error: unknown corpus '$corpus' (expected: ${SCHOLIA_CORPORA[*]})" >&2
    exit 1
fi

# A `--` separator may arrive literally (pnpm-style forwarding); drop a
# leading one so flags reach the importer.
if [ "${1:-}" = "--" ]; then shift; fi

if [ -n "${STRUCT_TO_DB_BIN:-}" ]; then
    BIN="$STRUCT_TO_DB_BIN"
else
    cargo build -p struct_to_db --release
    BIN=target/release/struct_to_db
    # On the clusters the pictures are already in the media bucket (ADR 0018).
    if [[ " $* " != *" --dry-run "* ]]; then
        bash "$(dirname "$0")/book_images.sh" local "$corpus"
    fi
fi

case "$corpus" in
    kant0)
        "$BIN" --input-file assets/kant0/derived/output.json "$@"
        "$BIN" --input-file assets/kant0/derived/translation_output.json \
               --source-book-slug kritik-der-reinen-vernunft-a "$@"
        ;;
    kant1)
        "$BIN" --input-file assets/kant1/derived/output.json "$@"
        "$BIN" --input-file assets/kant1/derived/translation_output.json \
               --source-book-slug kritik-der-reinen-vernunft-b "$@"
        ;;
    kant2)
        "$BIN" --input-file assets/kant2/derived/output.json "$@"
        "$BIN" --input-file assets/kant2/derived/translation_output.json \
               --source-book-slug kritik-der-praktischen-vernunft "$@"
        ;;
    kant3)
        "$BIN" --input-file assets/kant3/derived/output.json "$@"
        "$BIN" --input-file assets/kant3/derived/translation_output.json \
               --source-book-slug kritik-der-urteilskraft "$@"
        ;;
    kant4)
        "$BIN" --input-file assets/kant4/derived/output.json "$@"
        "$BIN" --input-file assets/kant4/derived/translation_output.json \
               --source-book-slug grundlegung-zur-metaphysik-der-sitten "$@"
        ;;
    kant5)
        "$BIN" --input-file assets/kant5/derived/output.json "$@"
        "$BIN" --input-file assets/kant5/derived/translation_output.json \
               --source-book-slug die-religion-innerhalb-der-grenzen-der-blossen-vernunft "$@"
        ;;
    hegel1)
        "$BIN" --input-file assets/hegel1/derived/output.json "$@"
        "$BIN" --input-file assets/hegel1/derived/translation_output.json \
               --source-book-slug phaenomenologie-des-geistes "$@"
        ;;
    hegel2)
        "$BIN" --input-file assets/hegel2/derived/output.json "$@"
        "$BIN" --input-file assets/hegel2/derived/translation_output.json \
               --source-book-slug wissenschaft-der-logik "$@"
        ;;
    hegel3)
        "$BIN" --input-file assets/hegel3/derived/output.json "$@"
        "$BIN" --input-file assets/hegel3/derived/translation_output.json \
               --source-book-slug das-seyn-1812 "$@"
        ;;
    hegel4)
        "$BIN" --input-file assets/hegel4/derived/output.json "$@"
        "$BIN" --input-file assets/hegel4/derived/translation_output.json \
               --source-book-slug enzyklopaedie-der-philosophischen-wissenschaften "$@"
        ;;
    shakespeare1)
        "$BIN" --input-file assets/shakespeare1/derived/output.json "$@"
        ;;
    milton1)
        "$BIN" --input-file assets/milton1/derived/output.json "$@"
        ;;
    ibsen1)
        "$BIN" --input-file assets/ibsen1/derived/output.json "$@"
        "$BIN" --input-file assets/ibsen1/derived/translation_output.json \
               --source-book-slug keiser-og-galileer "$@"
        ;;
    hobbes1)
        "$BIN" --input-file assets/hobbes1/derived/output.json "$@"
        ;;
    darwin1 | darwin2 | darwin3 | darwin4)
        "$BIN" --input-file "assets/$corpus/derived/output.json" "$@"
        ;;
    peirce1)
        # A growing selection: papers may be inserted mid-volume (see the
        # spaced position numbers in common::peirce1::filenames), so the
        # reconciler's insertion pre-alignment is enabled for this book only.
        "$BIN" --input-file assets/peirce1/derived/output.json --allow-insertion "$@"
        ;;
    plato1)
        "$BIN" --input-file assets/plato1/derived/output.json "$@"
        "$BIN" --input-file assets/plato1/derived/translation_output.json \
               --source-book-slug politeia "$@"
        ;;
    plato2)
        "$BIN" --input-file assets/plato2/derived/output.json "$@"
        "$BIN" --input-file assets/plato2/derived/translation_output.json \
               --source-book-slug gorgias-grc "$@"
        ;;
    *)
        # Unreachable: membership in SCHOLIA_CORPORA is checked above. Hitting
        # this means the array and the case arms drifted apart.
        echo "error: corpus '$corpus' is in SCHOLIA_CORPORA but has no case arm in ingest.sh" >&2
        exit 1
        ;;
esac
