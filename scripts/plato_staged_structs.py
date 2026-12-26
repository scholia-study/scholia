"""The sentences of a Greek corpus (Plato's dialogues, Aristotle), as the importer
will see them.

Shared by the terminology and leakage gates. Every call parses the curated
markdown afresh with the corpus's own parser into a temporary file, so a gate can
neither split text differently from the import nor score a stale build. The
whole edition has to parse: a half-written translation cannot be scored.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

PROSE_AND_VERSE = ("paragraph", "verse")

# Told by a narrator, so without speaker lines, and parsed as prose.
NARRATED = {"plato25", "plato26", "plato27", "plato28", "plato29", "plato35"}
PROSE = NARRATED | {"aristotle1"}


def parse_edition(corpus, translation=False):
    """The `toc_nodes` of one edition. Run from the repo root."""
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "struct.json"
        parser = "md_prose_to_struct" if corpus in PROSE else "md_drama_to_struct"
        cmd = ["cargo", "run", "-q", "-p", parser, "--",
               "--corpus", corpus, "--output-file", str(out)]
        if translation:
            cmd.append("--translation")
        run = subprocess.run(cmd, capture_output=True, text=True)
        if run.returncode:
            edition = "translation" if translation else "Greek"
            sys.exit(f"FAIL — the {edition} of {corpus} does not parse:\n"
                     f"{run.stderr.strip()}")
        return json.loads(out.read_text(encoding="utf-8"))["toc_nodes"]


def text_blocks(node):
    """The blocks a translator writes: no headings, no speaker lines."""
    return [b for b in node["content_blocks"]
            if b["block_type"] in PROSE_AND_VERSE]
