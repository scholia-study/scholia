# The content pipeline, end to end

How a text travels from curated markdown to the reader: first the
**crates** (the narrow waist — what transforms what), then the
**deploy flow** (CI/CD — what triggers what). Companion prose:
`docs/adr/0006-ingest-pipeline-narrow-waist.md` (why the waist),
`docs/adr/0007-auto-ingest-content-hash-gitops.md` (why the deploy
flow looks like this, and its rejected alternatives),
`infra/argo/README.md` (day-to-day ops).

Scope notes, valid throughout:

- **Bible is the exception** — its own importer + fetch flow
  (`scripts/db_bible.sh`, `jobs/ingest-bible`), manual kubectl only,
  KJV seeds canonical verse counts first. It sits outside the waist
  and does not ride the auto-ingest flow.
- **Prod (when it exists)** repeats the cluster half from its own
  overlay; its ingest Job manifests move only by *promotion* — copying
  `overlays/dev/ingest-jobs/` into the prod overlay — never by CI
  bump. Same bucket artifacts, byte-identical.

## The crates — one waist, one importer

Every text flows through one midpoint — the **struct JSON**
(`text_struct`), the pipeline's *narrow waist*. Above the waist: one
parser per **genre**. Below it: exactly one of everything. A
**corpus** crosses the waist as data (a `common::<corpus>` module + a
`corpus.rs` builder arm + a `scripts/ingest.sh` entry), never as code.
See ADR 0006.

```
  PRE-CURATION (run once per corpus, output is human-reviewed into curated MD)
  ─────────────────────────────────────────────────────────────────────────
  kant1_ocr_to_lines → kant1_lines_to_elements → kant1_elements_to_md   (Kant OCR)
  ibsen1_xml_to_md                                                      (HIS TEI)
  kant0_tei_to_md                                                       (DTA TEI, kant1-aligned)
  hobbes1_tei_to_md                                                     (EEBO-TCP TEI)
  plato1_tei_to_md · plato_staged_tei_to_md                             (Perseus EpiDoc TEI)

                    assets/<corpus>/curated/  (tracked, human-edited MD)
                                 │
  PARSERS (curated MD → struct JSON; one crate per GENRE, corpus = config)
  ─────────────────────────────────────────────────────────────────────────
  md_prose_to_struct    --corpus kant0|kant1|     annotated prose: footnotes,
                          kant2|kant3|kant4|        margin notes, figures, dual
                          kant5|hegel1|hegel2|      page systems. --translation
                          hegel3|hegel4|hobbes1|    = 1:1 locked edition;
                          darwin1|darwin2|darwin3|
                          darwin4|peirce1|plato1|
                          plato25|plato26|plato27|
                          plato28|plato29|plato35|
                          aristotle1
                          [--translation|--single]  --single = one curated
                                                    layer, no orthography pair
  md_poetry_to_struct   --corpus shakespeare1|milton1  verse: line-per-sentence,
                                                    indent levels
  md_drama_to_struct    --corpus ibsen1|plato2|     drama: @ speaker / @stage /
                          …|plato24|                | verse / {{{ N }}} pages.
                          plato30|…|plato34|        The plato corpora add the
                          plato36                   Greek splitter + Stephanus
                        [--translation]             markers
                                 │
                                 ▼
  THE WAIST ────────── text_struct ──────────────────────────────────────────
                       model  — the one struct-JSON schema (superset:
                                footnotes, margin notes, indent, NodeSource, …)
                       html   — curated-markdown → HTML helpers
                       parse  — front matter, dir scan, marker resolution
                                 │
                     assets/<corpus>/derived/output.json
                     (+ translation_output.json)   — gitignored, regenerable
                                 │
  IMPORTER (struct JSON → Postgres; exactly one)
  ─────────────────────────────────────────────────────────────────────────
  struct_to_db          fresh insert · reconcile-in-place (sentence UUIDs +
                        anchored quotations survive edits) · translation mode
                        (--source-book-slug, sentence-locked 1:1, footnote-aware)
                                 │
                              Postgres

  OUTSIDE THE WAIST (deliberately — see ADR 0006 for the revisit triggers)
  ─────────────────────────────────────────────────────────────────────────
  bible_to_db           raw bible-api JSON → Postgres directly; own reconcile
                        orchestrator; verse-ref alignment via
                        cross_translation_alignments (not sentence-locked)

  SHARED INFRA (both sides of the waist)
  ─────────────────────────────────────────────────────────────────────────
  common                sentence splitters (de/en/grc/structural) · per-corpus
                        data modules (kant0..5, hegel1..4, hobbes1,
                        darwin1, darwin2, darwin3, darwin4, peirce1, plato1..36, aristotle1, shakespeare1, milton1,
                        ibsen1) · drama (the shared drama node shape) ·
                        textmatch · epub tooling
  reconcile             align / deps / hash / keys / orchestrate — the
                        in-place re-import toolkit (struct_to_db + bible_to_db)
  dataduct              pg connect options · cache purge · system user
```

The same map as a rendered diagram:

```mermaid
flowchart TB
    subgraph pre ["pre-curation (run once per corpus)"]
        direction LR
        ocr["kant1_ocr_to_lines"] --> lines["kant1_lines_to_elements"] --> elem["kant1_elements_to_md"]
        tei["ibsen1_xml_to_md<br/>kant0_tei_to_md"]
        greek["plato1_tei_to_md<br/>plato_staged_tei_to_md<br/>aristotle_tei_to_md"]
    end

    curated[("assets/&lt;corpus&gt;/curated/<br/>human-reviewed MD — tracked")]
    pre -. "reviewed by a human" .-> curated

    subgraph parsers ["genre parsers (corpus = config)"]
        direction LR
        prose["md_prose_to_struct<br/>--corpus kant0|kant1|kant2|kant3|kant4|kant5|hegel1|hegel2|hegel3|hegel4|hobbes1|darwin1|darwin2|darwin3|darwin4|peirce1|plato1|plato25|plato26|plato27|plato28|plato29|plato35|aristotle1"]
        poetry["md_poetry_to_struct<br/>--corpus shakespeare1|milton1"]
        drama["md_drama_to_struct<br/>--corpus ibsen1|plato2|…|plato24|plato30|…|plato34|plato36"]
    end

    curated --> parsers

    waist["text_struct — THE WAIST<br/>model · html · parse"]
    parsers --> waist

    derived[("assets/&lt;corpus&gt;/derived/output.json<br/>(+ translation_output.json) — gitignored")]
    waist --> derived

    importer["struct_to_db<br/>fresh insert · reconcile-in-place · translation mode"]
    derived --> importer

    pg[(Postgres)]
    importer --> pg

    bibleapi[("bible-api JSON<br/>assets/bible/")] --> bible["bible_to_db<br/>own reconcile · cross_translation_alignments"]
    bible --> pg

    subgraph infra ["shared infra"]
        direction LR
        common["common<br/>sentences · corpus data"]
        reconcile["reconcile<br/>align/deps/hash/orchestrate"]
        dataduct["dataduct<br/>pg · cache · seed"]
    end

    common -.-> parsers
    reconcile -.-> importer
    reconcile -.-> bible
    dataduct -.-> importer
    dataduct -.-> bible

    style waist fill:#f9e79f,stroke:#b7950b,stroke-width:2px
    style bible fill:#fadbd8,stroke:#943126
```

Adding a text of an existing genre (**the new-text test**): curated MD + one
`common::<corpus>` module + one builder arm in the genre parser's `corpus.rs`
+ one word in `scripts/lib.sh` `SCHOLIA_CORPORA` with its case arms in
`scripts/{ingest,struct}.sh` + two thin k8s Job manifests — the manual escape
hatch (`infra/k8s/jobs/`) and the Argo-managed auto-ingest Job
(`overlays/dev/ingest-jobs/`), the only per-corpus deploy artifacts, both on
the same shared image. Zero new crates, Dockerfiles, CI filters, or
front-door entries — `just db <corpus>` / `just struct <corpus>`
parameterize, `just db-reload` iterates `ingest.sh --list`, and CI's
`structs` job iterates `struct.sh --list`. A genuinely new *genre capability*
(a new block type, a new annotation kind) lands once in `text_struct` +
`struct_to_db`, and every genre inherits it.

## Pictures in a book's text

The text says which picture stands where; the files travel outside git and
outside the waist (ADR 0018).

```
  just image-add <corpus> …
      ├──► assets/<corpus>/curated/images.tsv   tracked: name, size, source
      └──► assets/<corpus>/images/<description>.<hash>.webp   gitignored
                 │
                 │  just images-upload <corpus>, by hand before merging
                 ▼
           scholia-media-dev + scholia-media, under books/<corpus>/
                 │
                 ▼
           /media/books/<corpus>/<file>   nginx; in local dev the API,
                                          from its media folder

  curated MD  <figure><img src="/media/books/…"></figure>
      └──► md_prose_to_struct checks every <img> against images.tsv
           (needs no picture files) ──► figure block in the struct JSON
```

CI's `structs` job runs `scripts/book_images.sh check <corpus>` and fails if a
listed picture is missing from either bucket, so no text is deployed without
its pictures. The ingest Jobs never touch pictures; a local `just db <corpus>`
copies them to the local media folder.

## The deploy flow — merge to reader

The crate pipeline above runs identically in CI (the `structs` job)
and locally (`just struct`). What follows is how a merge to `main`
carries its output into the cluster.

```
  assets/<corpus>/curated/**  or  parser crates
      │  merge to main
      ▼
CI — .github/workflows/build.yml  (one workflow, one final commit)
      changes ───► build: image matrix ─────────► GHCR images main-<sha>
      (filters)    (api web proxy ingest…)              │
          │                                             │
          └──► structs (unconditional, every run):      │
               scripts/struct.sh <corpus>  ──►  derived JSON (the waist)
               scripts/book_images.sh check <corpus>  (pictures uploaded?)
               scripts/derived_hash.sh <corpus> ──► <hash12>
               upload if absent ──► scholia-assets-auto/<corpus>/derived@<hash>
               assets/links/ ─────► scholia-assets-auto/links/files@<hash>
                                                        │
      bump (joins build + structs, convergent):         │
        one commit to infra/k8s/overlays/dev — image newTags +
        ingest-jobs/*.yaml (name: ingest-<corpus>-<hash12>, DERIVED_HASH)
      │
      │  git write-back to main [skip ci]
      ▼
ARGO (dev cluster, app scholia-dev; prune + selfHeal)
      wave 0: postgres, api (init container: api migrate), web, proxy
      wave 1: Job ingest-<corpus>-<hash12>
              new name = new resource → Argo creates it, prunes the old
              (kills a still-running predecessor; safe — one tx per edition)
      wave 2: Job ingest-links-<hash12>, once every wave 1 Job succeeded
              pulls scholia-assets-auto/links/files@<hash> → scripts/links.sh
              (<hash12> covers the link files and all corpus hashes)
      │
      ▼
JOB POD (image ghcr.io/…/scholia-ingest:main, CORPUS env)
      entrypoint: rclone pull scholia-assets-auto/<corpus>/derived@<hash>
      scripts/ingest.sh <corpus>:
        struct_to_db  --input-file …/output.json              (source edition)
        struct_to_db  --input-file …/translation_output.json  \
                      --source-book-slug <slug>               (translation)
      reconcile in place: sentence UUIDs + anchored quotations survive;
      aborts on ambiguous rewrites (sim < 0.90) → red Job → app Degraded
      │
      ├──► Postgres (books, toc_nodes, content_blocks, sentences, …)
      └──► cache purge (CACHE_PURGE_URL → proxy) ──► reader serves new text

MANUAL LANES (escape hatches, all still live)
  local:    just struct <corpus>  →  just db <corpus>          (local Postgres)
  bucket:   just assets-sync      →  scholia-assets            (manual mirror)
  cluster:  kubectl create -f infra/k8s/jobs/ingest-<corpus>.yaml
            (no DERIVED_HASH → entrypoint pulls scholia-assets instead)
  CI:       workflow_dispatch — inputs: images=false (structs-only),
            corpora=<subset>; also the recovery path when a
            derived@<hash> hits the auto bucket's 30-day expiry
```

The same flow as a rendered diagram:

```mermaid
flowchart TD
    TRIG(["merge to main / workflow_dispatch"])

    subgraph ci["CI — build.yml"]
        CHANGES["changes<br/>path filters → image matrix"]
        BUILD["build<br/>docker images"]
        STRUCTS["structs — unconditional<br/>struct.sh → derived JSON<br/>derived_hash.sh → hash12"]
        BUMP["bump — convergent join<br/>ONE commit: image tags +<br/>ingest Job names/hashes"]
        CHANGES --> BUILD --> BUMP
        STRUCTS --> BUMP
    end

    TRIG --> CHANGES
    TRIG --> STRUCTS

    GHCR[("GHCR<br/>scholia-* images")]
    AUTO[("scholia-assets-auto<br/>&lt;corpus&gt;/derived@&lt;hash&gt;<br/>immutable, 30-day expiry")]
    BUILD -->|"push main-&lt;sha&gt;"| GHCR
    STRUCTS -->|"upload if absent"| AUTO

    OVERLAY["infra/k8s/overlays/dev<br/>newTags + ingest-jobs/*.yaml"]
    BUMP -->|"write-back to main<br/>[skip ci]"| OVERLAY

    subgraph cluster["Dev cluster — ArgoCD scholia-dev (prune + selfHeal)"]
        ARGO["Argo sync"]
        W0["wave 0: postgres, api<br/>(init: api migrate), web, proxy"]
        JOB["wave 1: Job<br/>ingest-&lt;corpus&gt;-&lt;hash12&gt;<br/>new name = new Job, old pruned"]
        ENTRY["entrypoint<br/>pull derived@&lt;hash&gt;"]
        IMPORT["ingest.sh → struct_to_db<br/>source edition, then translation<br/>reconcile in place"]
        PG[("Postgres")]
        PURGE["proxy cache purge"]
        LINKS["wave 2: Job<br/>ingest-links-&lt;hash12&gt;<br/>links.sh → link_import"]
        ARGO --> W0 --> JOB --> ENTRY --> IMPORT
        JOB -->|"all succeeded"| LINKS --> PG
        IMPORT --> PG
        IMPORT --> PURGE
    end

    OVERLAY --> ARGO
    GHCR -.->|image pulls| ARGO
    AUTO -.-> ENTRY
    PURGE --> READER(["reader serves new text"])
    IMPORT -.->|"reconcile abort (sim &lt; 0.90)<br/>red Job → app Degraded"| DEGRADED(["fix lands as two passes"])

    subgraph manual["Manual escape hatches"]
        LOCAL["just struct + just db<br/>(local Postgres)"]
        MIRROR[("scholia-assets<br/>manual mirror, just assets-sync")]
        KUBECTL["kubectl create -f infra/k8s/jobs/…<br/>no DERIVED_HASH → pulls manual mirror"]
        MIRROR -.-> KUBECTL
    end
```
