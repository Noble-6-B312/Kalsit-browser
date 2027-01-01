#!/usr/bin/env python3
"""Convert a pinned Marian Flax or TensorFlow checkpoint to PyTorch safetensors without loading .bin."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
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


# MarianMTModel entries that are aliases of model.shared and not stored in checkpoints.
TIED_ALIASES = (
    "model.encoder.embed_tokens.weight",
    "model.decoder.embed_tokens.weight",
    "lm_head.weight",
)
POSITION_KEYS = (
    "model.encoder.embed_positions.weight",
    "model.decoder.embed_positions.weight",
)


def sinusoidal_positions(rows: int, dim: int):
    """Marian's fixed positions: all sines in the first half, cosines in the second."""
    import numpy as np

    angles = np.array(
        [[pos / np.power(10000, 2 * (j // 2) / dim) for j in range(dim)] for pos in range(rows)]
    )
    split = (dim + 1) // 2
    table = np.zeros((rows, dim), dtype=np.float32)
    table[:, :split] = np.sin(angles[:, 0::2])
    table[:, split:] = np.cos(angles[:, 1::2])
    return table


def read_flax_tensors(path: Path) -> dict:
    """Read the msgpack independently of Transformers, using PyTorch names and layouts."""
    import numpy as np
    from flax.serialization import msgpack_restore
    from flax.traverse_util import flatten_dict

    tensors = {}
    for key, value in flatten_dict(msgpack_restore(path.read_bytes())).items():
        value = np.asarray(value)
        leaf = key[-1]
        if leaf == "kernel":
            if value.ndim != 2:
                raise ValueError(f"unsupported kernel rank for {key}: {value.ndim}")
            leaf, value = "weight", value.T
        elif leaf in ("embedding", "scale"):
            leaf = "weight"
        name = ".".join((*key[:-1], leaf))
        if value.dtype != np.float32:
            raise ValueError(f"unsupported dtype for {name}: {value.dtype}")
        if name in tensors:
            raise ValueError(f"two Flax tensors map to {name}")
        tensors[name] = value
    return tensors


def read_tf_tensors(path: Path) -> dict:
    """Read the HDF5 independently of Transformers, using PyTorch names and layouts.

    Unrecognised names raise, so an unexpected file layout cannot be half-verified.
    """
    import h5py
    import numpy as np

    datasets = {}

    def collect(name, item):
        if isinstance(item, h5py.Dataset):
            datasets[name] = np.asarray(item)

    with h5py.File(path, "r") as handle:
        handle.visititems(collect)

    tensors = {}
    for h5_name, value in datasets.items():
        parts = h5_name.split(":")[0].replace("_._", ".").split("/")
        leaf = parts[-1]
        roots = [i for i, part in enumerate(parts) if part in ("encoder", "decoder")]
        if leaf == "final_logits_bias":
            name = "final_logits_bias"
        elif leaf == "weight" and parts[-3:-1] == ["model.shared", "model.shared"]:
            name = "model.shared.weight"
        elif leaf == "embeddings" and len(parts) > 1 and parts[-2] in ("shared", "model.shared"):
            name = "model.shared.weight"
        elif roots:
            if leaf == "kernel":
                value, leaf = value.T, "weight"
            elif leaf in ("embeddings", "gamma"):
                leaf = "weight"
            elif leaf == "beta":
                leaf = "bias"
            name = ".".join(("model", *parts[roots[0]:-1], leaf))
        else:
            raise ValueError(f"unrecognised TensorFlow weight: {h5_name}")
        if value.dtype != np.float32:
            raise ValueError(f"unsupported dtype for {name}: {value.dtype}")
        if name in tensors:
            if name == "final_logits_bias" and np.array_equal(tensors[name], value):
                continue
            raise ValueError(f"two TensorFlow tensors map to {name}")
        tensors[name] = value
    return tensors


def verify_state(state: dict, source: dict, config) -> None:
    """Raise unless every tensor in state is accounted for, bit for bit."""
    import numpy as np

    if not config.share_encoder_decoder_embeddings or not config.tie_word_embeddings:
        raise ValueError("only Marian checkpoints with fully shared embeddings are supported")

    expected = dict(source)
    for name in TIED_ALIASES:
        if name in expected:
            raise ValueError(f"checkpoint unexpectedly stores a tied alias: {name}")
        expected[name] = source["model.shared.weight"]
    positions = sinusoidal_positions(config.max_position_embeddings, config.d_model)
    for name in POSITION_KEYS:
        # TensorFlow files store positions; Flax files do not. save_pretrained omits
        # them, so stored values must match what a reload will recompute.
        if name in expected and not (
            expected[name].shape == positions.shape
            and np.allclose(expected[name], positions, rtol=0, atol=1e-6)
        ):
            raise ValueError(f"stored positions are not Marian sinusoids: {name}")
        expected.setdefault(name, positions)

    missing = sorted(set(expected) - set(state))
    extra = sorted(set(state) - set(expected))
    if missing or extra:
        raise ValueError(f"key mismatch; absent from model: {missing}; without a source: {extra}")

    for name, reference in expected.items():
        tensor = state[name]
        if tensor.is_meta:
            raise ValueError(f"tensor was never materialized: {name}")
        actual = tensor.detach().cpu().numpy()
        if actual.shape != reference.shape or actual.dtype != reference.dtype:
            raise ValueError(f"shape or dtype differs: {name}")
        if name in POSITION_KEYS:
            # NumPy and Torch sin/cos conversion may differ in the last float32 bit.
            equal = np.allclose(actual, reference, rtol=0, atol=1e-6)
        else:
            equal = actual.tobytes() == reference.tobytes()
        if not equal:
            raise ValueError(f"values differ from the source: {name}")


def load_flax_model(snapshot: Path, weight_file: str):
    """Build a fully initialized CPU model, then copy the Flax weights into it.

    Transformers 4.57.6 from_pretrained(from_flax=True) builds the model on the
    meta device, where the Flax copy is a silent no-op, and ignores
    low_cpu_mem_usage. The plain constructor allocates real tensors and computes
    the fixed positional embeddings.
    """
    from transformers import MarianConfig, MarianMTModel
    from transformers.modeling_flax_pytorch_utils import load_flax_checkpoint_in_pytorch_model

    config = MarianConfig.from_pretrained(str(snapshot), local_files_only=True)
    model = MarianMTModel(config)
    model = load_flax_checkpoint_in_pytorch_model(model, str(snapshot / weight_file))
    model.tie_weights()
    model.eval()
    # generation_config.json is normally attached by from_pretrained.
    if (snapshot / "generation_config.json").is_file():
        from transformers import GenerationConfig

        model.generation_config = GenerationConfig.from_pretrained(
            str(snapshot), local_files_only=True
        )
    return model


def load_tf_model(snapshot: Path, weight_file: str):
    """Same construction as load_flax_model, using the TensorFlow weight bridge."""
    from transformers import MarianConfig, MarianMTModel
    from transformers.modeling_tf_pytorch_utils import load_tf2_checkpoint_in_pytorch_model

    config = MarianConfig.from_pretrained(str(snapshot), local_files_only=True)
    model = MarianMTModel(config)
    model = load_tf2_checkpoint_in_pytorch_model(
        model, str(snapshot / weight_file), allow_missing_keys=True
    )
    # The TF bridge only visits parameters, so it leaves this buffer at zero.
    import torch

    bias = read_tf_tensors(snapshot / weight_file)["final_logits_bias"]
    with torch.no_grad():
        model.final_logits_bias.copy_(torch.from_numpy(bias))
    model.tie_weights()
    model.eval()
    if (snapshot / "generation_config.json").is_file():
        from transformers import GenerationConfig

        model.generation_config = GenerationConfig.from_pretrained(
            str(snapshot), local_files_only=True
        )
    return model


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

    try:
        if args.source_format == "flax":
            model = load_flax_model(snapshot, weight_file)
            source_tensors = read_flax_tensors(snapshot / weight_file)
        else:
            model = load_tf_model(snapshot, weight_file)
            source_tensors = read_tf_tensors(snapshot / weight_file)
        verify_state(model.state_dict(), source_tensors, model.config)
        print(
            "Source weights verified tensor by tensor. Transformers may list tied aliases "
            "and positions as 'newly initialized' above; those were checked too."
        )
    except Exception as exc:
        print(
            "Checkpoint loading or verification failed; nothing was saved. "
            "No unsafe .bin fallback will be attempted. "
            f"{type(exc).__name__}: {exc}",
            file=sys.stderr,
        )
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

        # Verify the files on disk the way CTranslate2 will read them. Tied
        # aliases and fixed positions are omitted on save and rebuilt on load.
        reloaded = MarianMTModel.from_pretrained(
            str(output), local_files_only=True, use_safetensors=True
        )
        verify_state(reloaded.state_dict(), source_tensors, reloaded.config)
        del reloaded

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
            "safetensors_sha256": {path.name: sha256(path) for path in safe_files},
            "tensor_count": tensor_count,
            "verification": {
                "method": "tensor comparison against source checkpoint, before and after reload",
                "source_tensor_count": len(source_tensors),
                "tied_aliases": list(TIED_ALIASES),
                "fixed_positions": list(POSITION_KEYS),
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
