#!/usr/bin/env python3
"""Convert a pinned Marian Flax or TensorFlow checkpoint to PyTorch safetensors without loading .bin."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import logging
import os
import shutil
import sys
from pathlib import Path


TOKENIZER_FILES = (
    "source.spm",
    "target.spm",
    "vocab.json",
    "tokenizer_config.json",
    "special_tokens_map.json",
    "added_tokens.json",
)


def package_version(name: str) -> str | None:
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return None


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Load Marian weights from a selected Flax/TensorFlow checkpoint (not pytorch_model.bin), "
            "then save a PyTorch safetensors checkpoint for CTranslate2."
        )
    )
    parser.add_argument("snapshot_dir", type=Path, help="Immutable local Hugging Face snapshot")
    parser.add_argument("output_dir", type=Path, help="New output directory; must not already exist")
    parser.add_argument("--model-id", required=True, help="Upstream model ID for provenance")
    parser.add_argument("--revision", required=True, help="Full immutable upstream commit revision")
    parser.add_argument(
        "--expected-source-sha256",
        required=True,
        help="Expected SHA-256 of the selected source checkpoint file",
    )
    parser.add_argument(
        "--source-format",
        required=True,
        choices=("flax", "tensorflow"),
        help="Explicit source checkpoint format; never inferred from the available .bin file",
    )
    args = parser.parse_args()

    snapshot = args.snapshot_dir.resolve()
    output = args.output_dir.resolve()

    if not snapshot.is_dir():
        parser.error(f"snapshot directory does not exist: {snapshot}")
    if output.exists():
        parser.error(f"output path already exists; refusing to overwrite: {output}")

    weight_file = "flax_model.msgpack" if args.source_format == "flax" else "tf_model.h5"
    required = ("config.json", weight_file, "source.spm", "target.spm", "vocab.json")
    missing = [name for name in required if not (snapshot / name).is_file()]
    if missing:
        parser.error("snapshot is missing required files: " + ", ".join(missing))

    expected_hash = args.expected_source_sha256.lower()
    if len(expected_hash) != 64 or any(char not in "0123456789abcdef" for char in expected_hash):
        parser.error("--expected-source-sha256 must be a 64-character hexadecimal SHA-256")
    actual_hash = sha256(snapshot / weight_file)
    if actual_hash != expected_hash:
        parser.error(
            f"source checkpoint SHA-256 mismatch for {weight_file}: "
            f"expected {expected_hash}, got {actual_hash}"
        )

    if args.source_format == "tensorflow":
        # Transformers 4.57.6's TF model bridge expects the legacy tf-keras
        # package when running with TensorFlow releases that bundle Keras 3.
        os.environ.setdefault("TF_USE_LEGACY_KERAS", "1")
        if os.environ.get("TF_USE_LEGACY_KERAS") not in ("1", "true", "True"):
            parser.error(
                "TensorFlow conversion requires TF_USE_LEGACY_KERAS=1; "
                "set it before starting this script"
            )

    try:
        import torch
        from safetensors import safe_open
        from transformers import MarianMTModel, __version__ as transformers_version
    except Exception as exc:
        print(
            "Missing or unusable conversion dependencies. Install compatible "
            "PyTorch, Transformers, the selected Flax/JAX or TensorFlow stack, and safetensors. "
            f"Import failed: {type(exc).__name__}: {exc}",
            file=sys.stderr,
        )
        return 2

    try:
        config = json.loads((snapshot / "config.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        parser.error(f"cannot read snapshot config.json: {exc}")

    if config.get("model_type") != "marian":
        parser.error(f"expected model_type='marian', got {config.get('model_type')!r}")

    if args.source_format == "flax" and not package_version("flax"):
        parser.error("Flax source selected but the 'flax' package is not installed")
    if args.source_format == "tensorflow":
        if not package_version("tensorflow"):
            parser.error("TensorFlow source selected but the 'tensorflow' package is not installed")
        tf_version = package_version("tensorflow")
        tf_keras_version = package_version("tf-keras")
        if not tf_keras_version:
            parser.error(
                "TensorFlow conversion requires the matching 'tf-keras' package "
                "with TF_USE_LEGACY_KERAS=1"
            )
        if tf_version.split(".")[:2] != tf_keras_version.split(".")[:2]:
            parser.error(
                "TensorFlow and tf-keras must use the same major.minor release series; "
                f"found tensorflow={tf_version}, tf-keras={tf_keras_version}"
            )

    print(
        f"Loading {args.source_format} checkpoint explicitly; "
        "pytorch_model.bin will not be selected."
    )
    print(f"Transformers: {transformers_version}; PyTorch: {torch.__version__}")

    # Transformers 4.57.6 returns no loading_info for Flax. Capture the
    # version-pinned loader's warnings so partial Flax mappings are rejected.
    flax_logger = logging.getLogger("transformers.modeling_flax_pytorch_utils")
    flax_warning_records: list[str] = []

    class FlaxWarningCapture(logging.Handler):
        def emit(self, record: logging.LogRecord) -> None:
            if record.levelno >= logging.WARNING:
                flax_warning_records.append(record.getMessage())

    warning_capture = FlaxWarningCapture()
    if args.source_format == "flax":
        flax_logger.addHandler(warning_capture)

    try:
        model, loading_info = MarianMTModel.from_pretrained(
            str(snapshot),
            from_flax=args.source_format == "flax",
            from_tf=args.source_format == "tensorflow",
            local_files_only=True,
            output_loading_info=True,
        )
    except Exception as exc:
        print(
            "Checkpoint-to-PyTorch loading failed. No unsafe .bin fallback will be attempted. "
            f"{type(exc).__name__}: {exc}",
            file=sys.stderr,
        )
        return 1
    finally:
        if args.source_format == "flax":
            flax_logger.removeHandler(warning_capture)

    # Flax's private conversion path returns loading_info=None in this
    # Transformers release; TensorFlow returns the structured dictionary.
    loading_info = loading_info or {}
    loading_problems = {
        key: loading_info.get(key, [])
        for key in ("missing_keys", "unexpected_keys", "mismatched_keys", "error_msgs")
        if loading_info.get(key)
    }
    if args.source_format == "flax":
        suspicious_flax_warnings = [
            message
            for message in flax_warning_records
            if "were not used when initializing the PyTorch model" in message
            or "were not initialized from the Flax model and are newly initialized" in message
        ]
        if suspicious_flax_warnings:
            loading_problems["flax_mapping_warnings"] = suspicious_flax_warnings

        # Require both positive completeness messages as well. If Transformers
        # changes its diagnostics or emits no mapping result, fail closed.
        source_weights_confirmed = any(
            "All Flax model weights were used when initializing" in message
            for message in flax_warning_records
        )
        target_weights_confirmed = any(
            "All the weights of" in message
            and "were initialized from the Flax model" in message
            for message in flax_warning_records
        )
        if not source_weights_confirmed or not target_weights_confirmed:
            loading_problems["flax_mapping_confirmation_missing"] = {
                "all_source_weights_used": source_weights_confirmed,
                "all_target_weights_initialized": target_weights_confirmed,
                "captured_warnings": flax_warning_records,
            }

    if loading_problems:
        print(
            "The source checkpoint did not map cleanly to MarianMTModel; "
            "refusing to save a potentially incomplete conversion:",
            file=sys.stderr,
        )
        print(json.dumps(loading_problems, ensure_ascii=False, indent=2), file=sys.stderr)
        return 1

    output.mkdir(parents=True)
    try:
        model.save_pretrained(output, safe_serialization=True)
        for filename in TOKENIZER_FILES:
            source = snapshot / filename
            if source.is_file():
                shutil.copy2(source, output / filename)

        safe_files = sorted(output.glob("*.safetensors"))
        if not safe_files:
            raise RuntimeError("save_pretrained did not produce any .safetensors file")
        if any(output.glob("*.bin*")):
            raise RuntimeError("unexpected PyTorch .bin artifact found in safe output directory")

        tensor_count = 0
        for safe_file in safe_files:
            with safe_open(str(safe_file), framework="pt", device="cpu") as handle:
                tensor_count += len(handle.keys())
        if tensor_count == 0:
            raise RuntimeError("safetensors checkpoint contains no tensors")

        for filename in ("source.spm", "target.spm", "vocab.json"):
            if not (output / filename).is_file():
                raise RuntimeError(f"tokenizer file was not copied: {filename}")
            if (snapshot / filename).read_bytes() != (output / filename).read_bytes():
                raise RuntimeError(f"copied tokenizer file differs from snapshot: {filename}")

        provenance = {
            "model_id": args.model_id,
            "revision": args.revision,
            "source_weights": weight_file,
            "source_weight_sha256": sha256(snapshot / weight_file),
            "source_tokenizer_sha256": {
                filename: sha256(snapshot / filename)
                for filename in ("source.spm", "target.spm", "vocab.json")
            },
            "source_format": args.source_format,
            "source_pytorch_bin_used": False,
            "output_format": "safetensors",
            "transformers_version": transformers_version,
            "pytorch_version": torch.__version__,
            "safetensors_version": package_version("safetensors"),
            "flax_version": package_version("flax"),
            "jax_version": package_version("jax"),
            "tensorflow_version": package_version("tensorflow"),
            "tf_keras_version": package_version("tf-keras"),
            "tf_use_legacy_keras": os.environ.get("TF_USE_LEGACY_KERAS"),
            "safetensors_files": [path.name for path in safe_files],
            "tensor_count": tensor_count,
            "loading_info": {
                "missing_keys": loading_info.get("missing_keys", []),
                "unexpected_keys": loading_info.get("unexpected_keys", []),
                "mismatched_keys": loading_info.get("mismatched_keys", []),
                "error_msgs": loading_info.get("error_msgs", []),
                "flax_warnings": flax_warning_records,
            },
            "tokenizer_files_copied": [
                filename for filename in TOKENIZER_FILES if (output / filename).is_file()
            ],
        }
        (output / "conversion-provenance.json").write_text(
            json.dumps(provenance, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
    except Exception:
        shutil.rmtree(output, ignore_errors=True)
        raise

    print(f"Converted checkpoint saved safely to: {output}")
    print(f"Safetensors files: {len(safe_files)}; tensors: {tensor_count}")
    print("No PyTorch .bin checkpoint was loaded or written.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
