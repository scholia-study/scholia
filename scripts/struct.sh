#!/usr/bin/env bash
#
# Regenerate one corpus's derived struct JSON(s) from its curated markdown —
# the parser-side sibling of ingest.sh. Which genre parser a corpus uses (and
# whether it has a translation edition) is per-corpus knowledge, so it lives
# here as one case arm each.
#
# Usage: struct.sh <corpus> | struct.sh --list
set -euo pipefail

source "$(dirname "$0")/lib.sh"

corpus="${1:?usage: struct.sh <corpus> | struct.sh --list}"

if [ "$corpus" = "--list" ]; then
    printf '%s\n' "${SCHOLIA_CORPORA[@]}"
    exit 0
fi

if ! scholia_corpus_known "$corpus"; then
    echo "error: unknown corpus '$corpus' (expected: ${SCHOLIA_CORPORA[*]})" >&2
    exit 1
fi

case "$corpus" in
    kant0 | kant1 | kant2 | kant3 | kant4 | kant5 | hegel1)
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --translation
        ;;
    shakespeare1 | milton1)
        cargo run -p md_poetry_to_struct -- --corpus "$corpus"
        ;;
    ibsen1)
        cargo run -p md_drama_to_struct -- --corpus "$corpus"
        cargo run -p md_drama_to_struct -- --corpus "$corpus" --translation
        ;;
    hegel2)
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --translation
        ;;
    hegel3)
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --translation
        ;;
    hegel4)
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --translation
        ;;
    hobbes1)
        # English single-edition prose (two layers, no translation build).
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        ;;
    darwin1 | darwin2 | darwin3 | darwin4)
        # One curated layer: Darwin's spelling is already modern.
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --single
        ;;
    peirce1)
        # One curated layer: Peirce's English is already modern, so there is no
        # original-orthography layer to pair against.
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --single
        ;;
    plato1|plato25|plato26|plato27|plato28|plato29|plato35|aristotle1)
        # Single-layer Greek source (Burnet's or Bywater's constituted text has no
        # original-orthography companion) plus a parity-locked English
        # translation. The corpus flag puts the source build in single mode,
        # so no --single here — that flag would forbid the translation build.
        cargo run -p md_prose_to_struct -- --corpus "$corpus"
        cargo run -p md_prose_to_struct -- --corpus "$corpus" --translation
        ;;
    plato2|plato3|plato4|plato5|plato6|plato7|plato8|plato9|plato10|plato11|plato12|plato13|plato14|plato15|plato16|plato17|plato18|plato19|plato20|plato21|plato22|plato23|plato24|plato30|plato31|plato32|plato33|plato34|plato36)
        # Staged dialogues, so they go through the drama parser while plato1's
        # narrated Republic goes through the prose one. Same shape otherwise:
        # single-layer Greek source plus a parity-locked English translation.
        cargo run -p md_drama_to_struct -- --corpus "$corpus"
        cargo run -p md_drama_to_struct -- --corpus "$corpus" --translation
        ;;
    *)
        # Unreachable: membership in SCHOLIA_CORPORA is checked above. Hitting
        # this means the array and the case arms drifted apart.
        echo "error: corpus '$corpus' is in SCHOLIA_CORPORA but has no case arm in struct.sh" >&2
        exit 1
        ;;
esac
