#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

ITERATIONS="${1:-30}"
case "$ITERATIONS" in
  ''|*[!0-9]*)
    echo "iterations must be a positive integer" >&2
    exit 2
    ;;
esac
if [ "$ITERATIONS" -lt 1 ] || [ "$ITERATIONS" -gt 1000 ]; then
  echo "iterations must be between 1 and 1000" >&2
  exit 2
fi

BINARY="target/release/kalsit-translation-ct2rs-poc"
if [ ! -x "$BINARY" ]; then
  echo "Missing executable: $BINARY (build the isolated POC first)" >&2
  exit 1
fi

RESULT_DIR="${RESULT_DIR:-results/$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$RESULT_DIR"

for direction in en-es es-en; do
  case "$direction" in
    en-es) model="models/opus-mt-en-es-ct2" ;;
    es-en) model="models/opus-mt-es-en-ct2" ;;
  esac

  for required in model.bin source.spm target.spm; do
    if [ ! -f "$model/$required" ]; then
      echo "Missing $model/$required; prepare and verify both model packages first" >&2
      exit 1
    fi
  done

  source_file="$RESULT_DIR/$direction-source.txt"
  reference_file="$RESULT_DIR/$direction-reference.txt"
  python3 prepare_corpus.py "corpus/$direction.tsv" "$source_file" "$reference_file"

  for compute_type in int8 float32; do
    for batch_size in 1 8 32; do
      prefix="$RESULT_DIR/$direction-$compute_type-b$batch_size"
      echo "Running $direction compute_type=$compute_type batch_size=$batch_size iterations=$ITERATIONS" >&2
      /usr/bin/time -v "$BINARY" "$model" "$source_file" "$ITERATIONS" "$batch_size" "$compute_type" \
        > "$prefix.txt" 2> "$prefix.log"
    done
  done
done

echo "Benchmark outputs and logs saved in $RESULT_DIR" >&2
