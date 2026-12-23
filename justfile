# Scholia operational tasks — `just --list` to browse.

set shell := ["bash", "-uc"]

# list available recipes
default:
    @just --list --unsorted

# regenerate a corpus's struct JSON(s) from curated MD (see `just struct --list`); `plato-all` runs a whole family
[group("corpus")]
struct corpus:
    #!/usr/bin/env bash
    set -euo pipefail
    source scripts/lib.sh
    corpora=$(scholia_corpora_in {{ quote(corpus) }})
    for c in $corpora; do echo "==> struct $c"; bash scripts/struct.sh "$c"; done

# import a corpus's struct JSON(s) into Postgres; `plato-all` runs a whole family; flags reach the importer (e.g. --dry-run, --database-url …)
[group("corpus")]
db corpus *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    source scripts/lib.sh
    corpora=$(scholia_corpora_in {{ quote(corpus) }})
    for c in $corpora; do echo "==> db $c"; bash scripts/ingest.sh "$c" {{ flags }}; done

# convert a picture for a book's text, list it and print its <img> tag (description: short-file-name)
[group("corpus")]
image-add corpus picture description source:
    bash scripts/book_images.sh add {{ quote(corpus) }} {{ quote(picture) }} {{ quote(description) }} {{ quote(source) }}

# upload a book's pictures to both media buckets (dev + prod) — before merging text that shows them
[group("corpus")]
images-upload corpus:
    bash scripts/book_images.sh upload {{ corpus }}

# import all five Bible translations (KJV first — canonical)
[group("corpus")]
db-bible:
    bash scripts/db_bible.sh

# wipe the local DB, then re-import every corpus the manifest knows + bible
[group("corpus")]
db-reload:
    bash scripts/db_reset.sh
    for c in $(bash scripts/ingest.sh --list); do just db "$c"; done
    just db-bible
    just links

# apply the curated links (assets/links/internal/*.yaml, assets/links/external/<author>/*.yaml); flags reach link_import (e.g. --dry-run)
[group("corpus")]
links *flags:
    bash scripts/links.sh {{ flags }}

# give every curated link without an id its permanent UUIDv7 (run after drafting links; ADR 0017)
[group("corpus")]
links-ids *files:
    python3 scripts/links_ids.py {{ files }}

# mirror ./assets/ to the scholia-assets bucket; flags reach rclone (e.g. --dry-run)
[group("assets")]
assets-sync *flags:
    bash scripts/assets_sync.sh {{ flags }}

# (re)apply bucket lifecycle rules (idempotent; currently scholia-assets-auto)
[group("assets")]
assets-lifecycle:
    bash scripts/assets_lifecycle.sh

# (re)apply the scholia-backups retention rule (daily/ dumps expire at 60 days)
[group("assets")]
backups-lifecycle:
    bash scripts/backups_lifecycle.sh

# (re)apply the anonymous-read policy on the user-media buckets
[group("assets")]
media-bucket-policy:
    bash scripts/media_bucket_policy.sh

# kant1 OCR pre-curation stages (raw → lines → elements)
[group("assets")]
elem-kant1:
    cargo run -p kant1_ocr_to_lines
    cargo run -p kant1_lines_to_elements

# port-forward the dev cluster's Postgres to localhost:55432 (leave running)
[group("dev-cluster")]
dev-forward:
    KUBECONFIG=~/.kube/scholia-dev.yaml kubectl port-forward -n scholia svc/postgres 55432:5432

# run a command against the dev cluster DB (needs `just dev-forward` in another terminal)
[group("dev-cluster")]
dev-run *cmd:
    bash scripts/db_dev_run.sh {{ cmd }}

# confirmation-gated dev-cluster schema reset
[group("dev-cluster")]
dev-reset:
    bash scripts/db_dev_reset.sh

# dev-cluster reset, then re-import every corpus + bible through the forward
[group("dev-cluster")]
dev-reload:
    bash scripts/db_dev_reset.sh
    for c in $(bash scripts/ingest.sh --list); do bash scripts/db_dev_run.sh just db "$c"; done
    bash scripts/db_dev_run.sh just db-bible

# push a phone notification via ntfy (needs NTFY_URL in the env)
[group("dev-cluster")]
notify *msg:
    bash scripts/notify.sh {{ msg }}

# restore the DB from a daily backup — acts on your CURRENT kubectl context
# (set KUBECONFIG for dev/prod); flags: --dump <key|latest> --region --dry-run
[group("dev-cluster")]
db-restore *flags:
    bash scripts/db_restore.sh {{ flags }}

# port-forward the prod cluster's Postgres to localhost:54322 (leave running)
[group("prod-cluster")]
prod-forward:
    KUBECONFIG=~/.kube/scholia-prod.yaml kubectl port-forward -n scholia svc/postgres 54322:5432

# promote dev pins → prod overlay (dispatches the GitHub workflow)
[group("prod-cluster")]
promote:
    gh workflow run promote.yml
