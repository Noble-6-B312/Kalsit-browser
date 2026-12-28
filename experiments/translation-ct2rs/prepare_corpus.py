#!/usr/bin/env python3
"""Extract source and reference columns from Kalsit's bilingual TSV corpus."""

import csv
import sys
from collections import Counter
from pathlib import Path

EXPECTED_CATEGORIES = {
    "conversation",
    "browser-ui",
    "technical",
    "informational",
    "edge-cases",
}
EXPECTED_PER_CATEGORY = 20
EXPECTED_ROWS = 100


def main() -> int:
    if len(sys.argv) != 4:
        print(
            f"Usage: {Path(sys.argv[0]).name} <corpus.tsv> <source.txt> <reference.txt>",
            file=sys.stderr,
        )
        return 2

    corpus_path, source_path, reference_path = map(Path, sys.argv[1:])
    with corpus_path.open("r", encoding="utf-8", newline="") as handle:
        first_line = handle.readline()
        if not first_line.startswith("#"):
            raise ValueError("corpus must begin with its explanatory comment line")
        rows = list(csv.DictReader(handle, delimiter="\t"))

    if len(rows) != EXPECTED_ROWS:
        raise ValueError(f"expected {EXPECTED_ROWS} rows, found {len(rows)}")

    counts = Counter(row["category"] for row in rows)
    if set(counts) != EXPECTED_CATEGORIES or any(
        counts[name] != EXPECTED_PER_CATEGORY for name in EXPECTED_CATEGORIES
    ):
        raise ValueError(f"unexpected category distribution: {dict(counts)}")

    ids = [row["id"] for row in rows]
    if len(set(ids)) != len(ids):
        raise ValueError("corpus contains duplicate IDs")

    sources = []
    references = []
    for row in rows:
        source = row["source"]
        reference = row["reference"]
        if not source.strip() or not reference.strip():
            raise ValueError(f"empty source or reference in {row['id']}")
        if "\n" in source or "\r" in source or "\n" in reference or "\r" in reference:
            raise ValueError(f"multiline entry is not supported by the line-based runner: {row['id']}")
        sources.append(source)
        references.append(reference)

    source_path.write_text("\n".join(sources) + "\n", encoding="utf-8")
    reference_path.write_text("\n".join(references) + "\n", encoding="utf-8")
    print(f"Prepared {len(rows)} aligned source/reference lines.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
