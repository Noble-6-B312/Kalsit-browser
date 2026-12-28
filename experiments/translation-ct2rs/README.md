# CTranslate2 / ct2rs isolated proof of concept

This is a disposable experiment, not part of Kalsit's browser build. It does not
modify the root `Cargo.toml`, browser UI, page adapter, or translation protocol.

## Why it is isolated

The Rust wrapper `ct2rs 0.12.0` builds and links CTranslate2 through CMake and
C++ by default. Its default feature set enables Ruy and all tokenizer
implementations. This experiment disables those defaults and explicitly selects
SentencePiece and oneDNN for CPU inference. It does not enable MKL, CUDA, or
network model downloading.

The `dnnl` feature uses `onednn-src`; on Linux the wrapper's build script
selects the GNU OpenMP runtime unless another OpenMP runtime is configured.
A C++17 compiler, CMake, and the normal native build tools are therefore
required. The actual native build and clean-machine packaging still need to be
verified locally.

## Prepare a converted Marian model

Model conversion is a separate preparation step and requires Python tooling.
For English to Spanish, use the exact model revision and license recorded in
the model's Hugging Face model card. Example command:

```bash
python -m pip install --upgrade ctranslate2 transformers sentencepiece
ct2-transformers-converter \
  --model Helsinki-NLP/opus-mt-en-es \
  --output_dir models/opus-mt-en-es-ct2 \
  --quantization int8 \
  --copy_files source.spm target.spm
```

For Spanish to English, repeat with
`Helsinki-NLP/opus-mt-es-en` and a separate output directory.

Do not assume that a model name alone fixes its revision. Before redistributing
either artifact, record the exact upstream revision, model card, tokenizer
files, license text, attribution requirements, conversion command, and SHA-256
hashes. Confirm that the converted directory contains `model.bin`,
`source.spm`, and `target.spm`.

## Build and run

From this directory:

```bash
cargo run --release -- models/opus-mt-en-es-ct2 input.txt
```

Use one input sentence per line. The program writes one translated sentence per
line. No browser content is uploaded; inference is local after the model is
prepared.

## Evaluation still required

This scaffold is not a benchmark and has not been compiled or run. Evaluate both
directions with the corpus and measurements in
`docs/translation-engine-poc.md`: quality, model size, cold startup, warm
latency, p50/p95, memory, CPU use, batch sizes, cancellation/repeated requests,
and packaging on a clean Debian 13 installation.

Do not add this dependency to Kalsit's root manifest unless the proof of
concept passes the documented gates. If oneDNN packaging is too heavy or
fragile, compare another backend rather than silently falling back to MKL.
