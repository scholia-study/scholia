#!/usr/bin/env python3
"""Give every curated link an id, the UUIDv7 that is its permanent identity
(ADR 0017). Run it after drafting links; link_import refuses an entry
without one. Existing ids are never touched.

The lines are inserted as text at the top of each entry, so hand-written
files keep their layout.

Usage: links_ids.py [--weights-from-type] [FILE...]
  With no files, every YAML under assets/links/internal and
  assets/links/external.
  --weights-from-type  also give each entry without a weight one taken from
                       its type (verbatim 2, paraphrase and allusion 1).
                       This is the backfill default; new links should be
                       weighed by hand: 1 passing, 2 substantive, 3 central.
"""

import glob
import os
import re
import sys
import time
import uuid

import yaml

TYPE_WEIGHT = {"verbatim": 2, "paraphrase": 1, "allusion": 1}


def uuid7() -> str:
    ms = time.time_ns() // 1_000_000
    rand = int.from_bytes(os.urandom(10), "big")
    value = (ms & (2**48 - 1)) << 80
    value |= 0x7 << 76
    value |= (rand >> 62 & 0xFFF) << 64
    value |= 0b10 << 62
    value |= rand & (2**62 - 1)
    return str(uuid.UUID(int=value))


def entry_starts(lines: list[str]) -> tuple[list[int], str]:
    """Line numbers where each item of `links:` begins, and its indentation."""
    top = next(i for i, line in enumerate(lines) if line.rstrip() == "links:")
    starts, indent = [], None
    for i in range(top + 1, len(lines)):
        m = re.match(r"^( *)- ", lines[i])
        if m and (indent is None or m.group(1) == indent):
            indent = m.group(1)
            starts.append(i)
    return starts, indent or ""


def fill(path: str, weights_from_type: bool) -> int:
    text = open(path, encoding="utf-8").read()
    links = (yaml.safe_load(text) or {}).get("links") or []
    lines = text.splitlines(keepends=True)
    starts, indent = entry_starts(lines)
    if len(starts) != len(links):
        sys.exit(f"{path}: found {len(starts)} entry lines for {len(links)} links")

    added = 0
    for link, start in sorted(zip(links, starts), key=lambda pair: -pair[1]):
        head = []
        if "id" not in link:
            head.append(f"id: {uuid7()}")
        if "weight" not in link and weights_from_type:
            head.append(f"weight: {TYPE_WEIGHT[link['type']]}")
        if not head:
            continue
        added += 1
        body = lines[start][len(indent) + 2 :]
        pad = indent + "  "
        if body.startswith("id:"):
            lines[start + 1 : start + 1] = [f"{pad}{key}\n" for key in head]
        else:
            lines[start : start + 1] = (
                [f"{indent}- {head[0]}\n"]
                + [f"{pad}{key}\n" for key in head[1:]]
                + [f"{pad}{body}"]
            )

    if added:
        updated = "".join(lines)
        after = yaml.safe_load(updated)["links"]
        strip = lambda link: {k: v for k, v in link.items() if k not in ("id", "weight")}
        if [strip(link) for link in after] != [strip(link) for link in links]:
            sys.exit(f"{path}: inserting ids changed the links; nothing written")
        with open(path, "w", encoding="utf-8") as f:
            f.write(updated)
    return added


def main() -> None:
    args = sys.argv[1:]
    weights_from_type = "--weights-from-type" in args
    files = [a for a in args if not a.startswith("--")] or sorted(
        glob.glob("assets/links/internal/*.yaml")
        + glob.glob("assets/links/external/*.yaml")
        + glob.glob("assets/links/external/*/*.yaml")
    )
    total = 0
    for path in files:
        added = fill(path, weights_from_type)
        if added:
            print(f"{path}: {added} link(s) filled")
        total += added
    print(f"{total} link(s) filled in {len(files)} file(s)")


if __name__ == "__main__":
    main()
