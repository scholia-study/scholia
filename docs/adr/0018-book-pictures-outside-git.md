# 0018. Book pictures live outside git, named by their content

**Status**: Accepted
**Date**: 2026-12-20

## Context

Some books need their printed pictures: the woodcuts of Darwin's *Journal of
Researches* and *Descent of Man* are the first. Curated text is reviewed and
versioned in git, but git keeps every version of a binary file forever, and
more illustrated books are likely. Readers must never see a text that points
at a missing picture.

## Decision

1. **Git holds a list, not the files.** `assets/<corpus>/curated/images.tsv`
   records each picture's file name, size, and source. The files are in
   `assets/<corpus>/images/` (gitignored) and in both media buckets,
   `scholia-media-dev` and `scholia-media`, under `books/<corpus>/`.
2. **The name carries the content hash**: `<description>.<hash>.webp`. A
   changed picture has a new name, so the one-year media cache is never wrong.
   Published files are never overwritten or deleted.
3. **A picture is a `<figure>` with an `<img>`** whose `src` is
   `/media/books/<corpus>/<file>`. `alt` is our description. The
   `<figcaption>` holds only the printed caption.
4. **The build checks the text against the list.** `md_prose_to_struct` stops
   on a picture that is unlisted, undescribed, wrongly sized, or outside a
   figure, and on a listed picture that no text shows. It needs no image
   files, so CI needs none.
5. **Pictures are uploaded by hand before merging, straight to both media
   buckets** (`just images-upload <corpus>`). CI's `structs` job fails if a
   listed picture is missing from either bucket, so the text is never
   deployed without it. The ingest Jobs do not handle pictures.
6. **A local import copies the pictures** to the local media folder, and
   fetches any that the machine lacks from the dev bucket.

## Consequences

- If the upload is forgotten, the build after the merge fails and nothing
  from that merge reaches dev until the pictures are uploaded and the build
  is re-run.
- Pictures are publicly reachable on prod before their book is. A book whose
  pictures must stay private until release needs another arrangement.
- A git diff does not show the pictures. They are reviewed in the local
  reader.
- The two buckets back each other up. They also hold reader uploads, so
  nothing may mirror into them with deletion.
