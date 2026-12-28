#!/usr/bin/env python3
"""Verify copied Marian SentencePiece files and record artifact SHA-256 hashes."""

import hashlib
import json
import sys
from pathlib import Path

TOKENIZER_FILES = ("source.spm", "target.spm")
SOURCE_METADATA_FILES = ("config.json", "generation_config.json", "source.spm", "target.spm")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    if len(sys.argv) != 7:
        print(
            f"Usage: {Path(sys.argv[0]).name} <model-id> <revision> "
            "<converter-version> <snapshot-dir> <converted-dir> <manifest.json>",
            file=sys.stderr,
        )
        return 2

    model_id, revision, converter_version = sys.argv[1:4]
    snapshot_dir, converted_dir, manifest_path = map(Path, sys.argv[4:])

    source_hashes = {}
    for filename in SOURCE_METADATA_FILES:
        path = snapshot_dir / filename
        if not path.is_file():
            raise ValueError(f"snapshot is missing {filename}: {path}")
        source_hashes[filename] = sha256(path)

    converted_hashes = {}
    for filename in ("model.bin", "config.json", *TOKENIZER_FILES):
        path = converted_dir / filename
        if not path.is_file():
            raise ValueError(f"converted model is missing {filename}: {path}")
        converted_hashes[filename] = sha256(path)

    for filename in TOKENIZER_FILES:
        if source_hashes[filename] != converted_hashes[filename]:
            raise ValueError(
                f"{filename} differs between pinned snapshot and converted model"
            )

    manifest = {
        "model_id": model_id,
        "revision": revision,
        "converter_version": converter_version,
        "source_snapshot": {
            filename: {"sha256": digest}
            for filename, digest in sorted(source_hashes.items())
        },
        "converted_model": {
            filename: {"sha256": digest}
            for filename, digest in sorted(converted_hashes.items())
        },
        "verification": {
            "sentencepiece_files_match_snapshot": True,
            "model_bin_present": True,
        },
    }

    if manifest_path.exists():
        raise FileExistsError(
            f"refusing to overwrite existing model manifest: {manifest_path}"
        )

    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"Verified tokenizer files and wrote manifest: {manifest_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
