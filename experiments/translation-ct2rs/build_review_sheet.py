#!/usr/bin/env python3
"""Build a human-review TSV; deliberately does not assign automatic quality scores."""

import csv
import sys
from collections import Counter
from pathlib import Path

EXPECTED_ROWS = 100
FIELDS = [
    "id",
    "category",
    "source",
    "reference",
    "hypothesis",
    "meaning_1_to_5",
    "fluency_1_to_5",
    "terminology_1_to_5",
    "numbers_names_preserved_yes_no",
    "review_notes",
]


def read_corpus(path: Path) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8", newline="") as handle:
        comment = handle.readline()
        if not comment.startswith("#"):
            raise ValueError("corpus must begin with its explanatory comment line")
        rows = list(csv.DictReader(handle, delimiter="\t"))

    if len(rows) != EXPECTED_ROWS:
        raise ValueError(f"expected {EXPECTED_ROWS} corpus rows, found {len(rows)}")
    required = {"id", "category", "source", "reference"}
    if not rows or not required.issubset(rows[0]):
        raise ValueError(f"corpus must contain columns: {', '.join(sorted(required))}")
    if len({row["id"] for row in rows}) != len(rows):
        raise ValueError("corpus contains duplicate IDs")
    return rows


def main() -> int:
    if len(sys.argv) != 4:
        print(
            f"Usage: {Path(sys.argv[0]).name} <corpus.tsv> <hypothesis.txt> <review.tsv>",
            file=sys.stderr,
        )
        return 2

    corpus_path, hypothesis_path, review_path = map(Path, sys.argv[1:])
    rows = read_corpus(corpus_path)
    hypotheses = hypothesis_path.read_text(encoding="utf-8").splitlines()
    if len(hypotheses) != len(rows):
        raise ValueError(
            f"expected {len(rows)} output lines, found {len(hypotheses)}; "
            "do not remove blank translation lines because they represent omissions"
        )

    category_counts = Counter(row["category"] for row in rows)
    with review_path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=FIELDS, delimiter="\t")
        writer.writeheader()
        for row, hypothesis in zip(rows, hypotheses):
            writer.writerow(
                {
                    "id": row["id"],
                    "category": row["category"],
                    "source": row["source"],
                    "reference": row["reference"],
                    "hypothesis": hypothesis,
                    "meaning_1_to_5": "",
                    "fluency_1_to_5": "",
                    "terminology_1_to_5": "",
                    "numbers_names_preserved_yes_no": "",
                    "review_notes": "",
                }
            )

    print(f"Created {review_path} with {len(rows)} aligned review rows.")
    for category, count in sorted(category_counts.items()):
        print(f"{category}: {count}")
    print("No automatic quality score was calculated; complete the review columns manually.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
