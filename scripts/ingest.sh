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
    plato3)
        "$BIN" --input-file assets/plato3/derived/output.json "$@"
        "$BIN" --input-file assets/plato3/derived/translation_output.json \
               --source-book-slug euthyphro-grc "$@"
        ;;
    plato4)
        "$BIN" --input-file assets/plato4/derived/output.json "$@"
        "$BIN" --input-file assets/plato4/derived/translation_output.json \
               --source-book-slug crito-grc "$@"
        ;;
    plato5)
        "$BIN" --input-file assets/plato5/derived/output.json "$@"
        "$BIN" --input-file assets/plato5/derived/translation_output.json \
               --source-book-slug meno-grc "$@"
        ;;
    plato6)
        "$BIN" --input-file assets/plato6/derived/output.json "$@"
        "$BIN" --input-file assets/plato6/derived/translation_output.json \
               --source-book-slug ion-grc "$@"
        ;;
    plato7)
        "$BIN" --input-file assets/plato7/derived/output.json "$@"
        "$BIN" --input-file assets/plato7/derived/translation_output.json \
               --source-book-slug laches-grc "$@"
        ;;
    plato8)
        "$BIN" --input-file assets/plato8/derived/output.json "$@"
        "$BIN" --input-file assets/plato8/derived/translation_output.json \
               --source-book-slug phaedrus-grc "$@"
        ;;
    plato9)
        "$BIN" --input-file assets/plato9/derived/output.json "$@"
        "$BIN" --input-file assets/plato9/derived/translation_output.json \
               --source-book-slug cratylus-grc "$@"
        ;;
    plato10)
        "$BIN" --input-file assets/plato10/derived/output.json "$@"
        "$BIN" --input-file assets/plato10/derived/translation_output.json \
               --source-book-slug theaetetus-grc "$@"
        ;;
    plato11)
        "$BIN" --input-file assets/plato11/derived/output.json "$@"
        "$BIN" --input-file assets/plato11/derived/translation_output.json \
               --source-book-slug sophist-grc "$@"
        ;;
    plato12)
        "$BIN" --input-file assets/plato12/derived/output.json "$@"
        "$BIN" --input-file assets/plato12/derived/translation_output.json \
               --source-book-slug statesman-grc "$@"
        ;;
    plato13)
        "$BIN" --input-file assets/plato13/derived/output.json "$@"
        "$BIN" --input-file assets/plato13/derived/translation_output.json \
               --source-book-slug philebus-grc "$@"
        ;;
    plato14)
        "$BIN" --input-file assets/plato14/derived/output.json "$@"
        "$BIN" --input-file assets/plato14/derived/translation_output.json \
               --source-book-slug alcibiades-1-grc "$@"
        ;;
    plato15)
        "$BIN" --input-file assets/plato15/derived/output.json "$@"
        "$BIN" --input-file assets/plato15/derived/translation_output.json \
               --source-book-slug alcibiades-2-grc "$@"
        ;;
    plato16)
        "$BIN" --input-file assets/plato16/derived/output.json "$@"
        "$BIN" --input-file assets/plato16/derived/translation_output.json \
               --source-book-slug hipparchus-grc "$@"
        ;;
    plato17)
        "$BIN" --input-file assets/plato17/derived/output.json "$@"
        "$BIN" --input-file assets/plato17/derived/translation_output.json \
               --source-book-slug theages-grc "$@"
        ;;
    plato18)
        "$BIN" --input-file assets/plato18/derived/output.json "$@"
        "$BIN" --input-file assets/plato18/derived/translation_output.json \
               --source-book-slug greater-hippias-grc "$@"
        ;;
    plato19)
        "$BIN" --input-file assets/plato19/derived/output.json "$@"
        "$BIN" --input-file assets/plato19/derived/translation_output.json \
               --source-book-slug lesser-hippias-grc "$@"
        ;;
    plato20)
        "$BIN" --input-file assets/plato20/derived/output.json "$@"
        "$BIN" --input-file assets/plato20/derived/translation_output.json \
               --source-book-slug menexenus-grc "$@"
        ;;
    plato21)
        "$BIN" --input-file assets/plato21/derived/output.json "$@"
        "$BIN" --input-file assets/plato21/derived/translation_output.json \
               --source-book-slug cleitophon-grc "$@"
        ;;
    plato22)
        "$BIN" --input-file assets/plato22/derived/output.json "$@"
        "$BIN" --input-file assets/plato22/derived/translation_output.json \
               --source-book-slug minos-grc "$@"
        ;;
    plato23)
        "$BIN" --input-file assets/plato23/derived/output.json "$@"
        "$BIN" --input-file assets/plato23/derived/translation_output.json \
               --source-book-slug epinomis-grc "$@"
        ;;
    plato24)
        "$BIN" --input-file assets/plato24/derived/output.json "$@"
        "$BIN" --input-file assets/plato24/derived/translation_output.json \
               --source-book-slug critias-grc "$@"
        ;;
    plato25)
        "$BIN" --input-file assets/plato25/derived/output.json "$@"
        "$BIN" --input-file assets/plato25/derived/translation_output.json \
               --source-book-slug charmides-grc "$@"
        ;;
    plato26)
        "$BIN" --input-file assets/plato26/derived/output.json "$@"
        "$BIN" --input-file assets/plato26/derived/translation_output.json \
               --source-book-slug lysis-grc "$@"
        ;;
    plato27)
        "$BIN" --input-file assets/plato27/derived/output.json "$@"
        "$BIN" --input-file assets/plato27/derived/translation_output.json \
               --source-book-slug parmenides-grc "$@"
        ;;
    plato28)
        "$BIN" --input-file assets/plato28/derived/output.json "$@"
        "$BIN" --input-file assets/plato28/derived/translation_output.json \
               --source-book-slug apology-grc "$@"
        ;;
    plato29)
        "$BIN" --input-file assets/plato29/derived/output.json "$@"
        "$BIN" --input-file assets/plato29/derived/translation_output.json \
               --source-book-slug lovers-grc "$@"
        ;;
    plato30)
        "$BIN" --input-file assets/plato30/derived/output.json "$@"
        "$BIN" --input-file assets/plato30/derived/translation_output.json \
               --source-book-slug timaeus-grc "$@"
        ;;
    plato31)
        "$BIN" --input-file assets/plato31/derived/output.json "$@"
        "$BIN" --input-file assets/plato31/derived/translation_output.json \
               --source-book-slug symposium-grc "$@"
        ;;
    plato32)
        "$BIN" --input-file assets/plato32/derived/output.json "$@"
        "$BIN" --input-file assets/plato32/derived/translation_output.json \
               --source-book-slug phaedo-grc "$@"
        ;;
    plato33)
        "$BIN" --input-file assets/plato33/derived/output.json "$@"
        "$BIN" --input-file assets/plato33/derived/translation_output.json \
               --source-book-slug protagoras-grc "$@"
        ;;
    plato34)
        "$BIN" --input-file assets/plato34/derived/output.json "$@"
        "$BIN" --input-file assets/plato34/derived/translation_output.json \
               --source-book-slug euthydemus-grc "$@"
        ;;
    plato35)
        "$BIN" --input-file assets/plato35/derived/output.json "$@"
        "$BIN" --input-file assets/plato35/derived/translation_output.json \
               --source-book-slug plato-letters-grc "$@"
        ;;
    plato36)
        "$BIN" --input-file assets/plato36/derived/output.json "$@"
        "$BIN" --input-file assets/plato36/derived/translation_output.json \
               --source-book-slug laws-grc "$@"
        ;;
    aristotle1)
        "$BIN" --input-file assets/aristotle1/derived/output.json "$@"
        "$BIN" --input-file assets/aristotle1/derived/translation_output.json \
               --source-book-slug ethika-nikomacheia "$@"
        ;;
    *)
        # Unreachable: membership in SCHOLIA_CORPORA is checked above. Hitting
        # this means the array and the case arms drifted apart.
        echo "error: corpus '$corpus' is in SCHOLIA_CORPORA but has no case arm in ingest.sh" >&2
        exit 1
        ;;
esac
