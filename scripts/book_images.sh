#!/usr/bin/env bash
#
# Pictures shown inside a book's text. Git holds only the list
# (assets/<corpus>/curated/images.tsv); the files live in both media buckets,
# dev's and prod's, under books/<corpus>/. See ADR 0018.
#
# Usage:
#   book_images.sh add <corpus> <picture> <description> <source>
#       Convert a picture to WebP in assets/<corpus>/images/, list it, and
#       print the <img> tag. <description> is the short file name
#       (whitsunday-island), <source> says where the picture is from.
#   book_images.sh upload <corpus>
#       Upload the listed pictures to both media buckets. Run before merging.
#   book_images.sh check <corpus>
#       Fail unless every listed picture is in both media buckets. CI runs
#       this, so a forgotten upload never reaches a cluster.
#   book_images.sh local <corpus>
#       Copy the pictures to the local dev API's media folder, fetching any
#       that this machine lacks. ingest.sh runs this on local imports.
#
# File names carry the content hash, so nothing is ever overwritten, and
# nothing is ever deleted.
#
# Run from the repo root.
set -euo pipefail

source "$(dirname "$0")/lib.sh"

usage() {
    sed -n '/^# Usage:/,/^#$/p' "$0" >&2
    exit 64
}

command="${1:-}"
corpus="${2:-}"
[ -n "$command" ] && [ -n "$corpus" ] || usage
if ! scholia_corpus_known "$corpus"; then
    echo "error: unknown corpus '$corpus' (expected: ${SCHOLIA_CORPORA[*]})" >&2
    exit 1
fi

images="assets/$corpus/images"
list="assets/$corpus/curated/images.tsv"
media_buckets=(scholia-media-dev scholia-media)
public_url="https://fsn1.your-objectstorage.com/scholia-media-dev"

content_hash() {
    sha256sum "$1" | cut -c1-16
}

listed_files() {
    tail -n +2 "$list" | cut -f1
}

# Every listed file is present and is the picture its name says.
verify() {
    local file hash
    while read -r file; do
        if [ ! -f "$images/$file" ]; then
            echo "error: picture $file is missing from $images/." >&2
            exit 1
        fi
        hash="${file%.webp}"
        if [ "$(content_hash "$images/$file")" != "${hash##*.}" ]; then
            echo "error: $images/$file does not match the hash in its name." >&2
            exit 1
        fi
    done < <(listed_files)
}

case "$command" in
    add)
        [ $# -eq 5 ] || usage
        picture="$3" description="$4" origin="$5"
        if ! [[ "$description" =~ ^[a-z0-9]+(-[a-z0-9]+)*$ ]]; then
            echo "error: description must be lowercase words joined by hyphens" >&2
            exit 1
        fi
        mkdir -p "$images" "$(dirname "$list")"
        work="$(mktemp -d)"
        trap 'rm -rf "$work"' EXIT
        convert "$picture" -auto-orient -background white -flatten \
            -resize '2000x2000>' -strip "$work/picture.png"
        cwebp -quiet -q 85 "$work/picture.png" -o "$work/picture.webp"
        read -r width height < <(identify -format '%w %h\n' "$work/picture.png")
        file="$description.$(content_hash "$work/picture.webp").webp"
        bytes="$(stat -c %s "$work/picture.webp")"
        cp "$work/picture.webp" "$images/$file"
        [ -f "$list" ] ||
            printf 'file\twidth\theight\tbytes\tsource\n' > "$list"
        if ! listed_files | grep -qxF "$file"; then
            printf '%s\t%s\t%s\t%s\t%s\n' \
                "$file" "$width" "$height" "$bytes" "$origin" >> "$list"
        fi
        echo "<img src=\"/media/books/$corpus/$file\" alt=\"\" width=\"$width\" height=\"$height\" loading=\"lazy\">"
        ;;
    upload)
        if [ ! -f "$list" ]; then
            echo "error: $corpus has no pictures ($list not found)" >&2
            exit 1
        fi
        verify
        scholia_rclone_config
        for bucket in "${media_buckets[@]}"; do
            rclone copy "$images" "scholia:$bucket/books/$corpus" \
                --files-from <(listed_files) \
                --ignore-existing \
                --header-upload "Content-Type: image/webp" \
                --transfers=8
            echo "$(listed_files | wc -l) pictures of $corpus are in $bucket"
        done
        ;;
    check)
        [ -f "$list" ] || exit 0
        scholia_rclone_config
        status=0
        for bucket in "${media_buckets[@]}"; do
            # rclone fails on an empty prefix, which means nothing is uploaded.
            uploaded="$(rclone lsf "scholia:$bucket/books/$corpus" --files-only || true)"
            missing="$(listed_files | grep -vxF -f <(echo "$uploaded") || true)"
            if [ -n "$missing" ]; then
                echo "error: pictures of $corpus not found in $bucket:" >&2
                echo "$missing" >&2
                status=1
            fi
        done
        if [ "$status" -ne 0 ]; then
            echo "Upload them with: just images-upload $corpus" >&2
        fi
        exit "$status"
        ;;
    local)
        [ -f "$list" ] || exit 0
        mkdir -p "$images"
        while read -r file; do
            [ -f "$images/$file" ] ||
                curl -fsS -o "$images/$file" "$public_url/books/$corpus/$file" || true
        done < <(listed_files)
        verify
        dest="${MEDIA_LOCAL_DIR:-apps/api/.local/media}/books/$corpus"
        mkdir -p "$dest"
        while read -r file; do
            [ -f "$dest/$file" ] || cp "$images/$file" "$dest/"
        done < <(listed_files)
        echo "$(listed_files | wc -l) pictures of $corpus are in $dest"
        ;;
    *)
        usage
        ;;
esac
