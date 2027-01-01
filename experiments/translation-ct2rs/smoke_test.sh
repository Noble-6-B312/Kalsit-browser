#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

BINARY="target/release/kalsit-translation-ct2rs-poc"
MODEL_DIR="${1:-}"
PHRASE="${2:-}"
COMPUTE_TYPE="${3:-default}"

if [ -z "$MODEL_DIR" ] || [ -z "$PHRASE" ]; then
  echo "Usage: bash smoke_test.sh <converted-model-directory> <one-sentence> [compute-type]" >&2
  echo "Example: bash smoke_test.sh models/opus-mt-en-es-ct2 'Hello, how are you?' default" >&2
  exit 2
fi

if [ ! -x "$BINARY" ]; then
  echo "Missing executable: $BINARY (build the isolated POC first)" >&2
  exit 1
fi

if [ ! -d "$MODEL_DIR" ]; then
  echo "Model directory does not exist: $MODEL_DIR" >&2
  exit 1
fi

INPUT_FILE="$(mktemp "${TMPDIR:-/tmp}/kalsit-translation-smoke.XXXXXX")"
trap 'rm -f "$INPUT_FILE"' EXIT
printf '%s\n' "$PHRASE" > "$INPUT_FILE"

echo "Smoke test: model=$MODEL_DIR compute_type=$COMPUTE_TYPE iterations=1 batch_size=1" >&2
"$BINARY" "$MODEL_DIR" "$INPUT_FILE" 1 1 "$COMPUTE_TYPE"
