# CTranslate2 / ct2rs isolated proof of concept

This is a disposable experiment, not part of Kalsit's browser build. It does not
modify the root `Cargo.toml`, browser UI, page adapter, or translation protocol.

## Why it is isolated

The Rust wrapper `ct2rs 0.12.0` builds and links CTranslate2 through CMake and
C++ by default. Its default feature set enables Ruy and all tokenizer
implementations. This experiment disables those defaults and explicitly selects
SentencePiece, oneDNN, and the GNU OpenMP runtime for Linux CPU inference. It
does not enable MKL, CUDA, or network model downloading.

The `dnnl` feature uses `onednn-src`. The transitive requirement in
`ct2rs-sys 0.12.0` is a compatible-version range, so this POC pins
`onednn-src = 0.1.24` directly to prevent a later 0.1.x release from silently
changing the native build. The direct dependency enables the crate's `inference`
feature; its build script selects `ONEDNN_ENABLE_WORKLOAD=INFERENCE` when that
feature is active. Keep the generated `Cargo.lock` with this experiment when
first built, and review it before updating any native dependency.

The binding's build script otherwise infers GNU OpenMP automatically on Linux
when oneDNN is enabled. This POC selects `openmp-runtime-comp` explicitly:
CMake receives `OPENMP_RUNTIME=COMP` and the binary links `libgomp`.
On Debian, the runtime package is normally `libgomp1`; verify the actual
binary with `ldd` rather than assuming the dependency is satisfied.

A C++17 compiler, CMake 3.24 or newer, and the normal native build tools are required. Debian 13 ships CMake 3.31.6, which meets the upstream CTranslate2 4.9.2 minimum. Limit native build parallelism on machines with constrained RAM; `ct2rs-sys` exposes this as `CMAKE_PARALLEL`. The
binding builds CTranslate2 statically, but this does not make the complete
executable independent of system runtime libraries.

The native CTranslate2 source is pinned by the `ct2rs 0.12.0` repository's
submodule to commit
`46c1365bd48e06c60343c763fbe7d53ef33bd67d`, whose
`python/ctranslate2/version.py` reports **4.9.2**. The POC must use converter
version **4.9.2** too; do not install the newest converter automatically.
This avoids an unverified model-format mismatch between conversion and
inference. The pinned CMake configuration explicitly disables MKL and enables
oneDNN through the selected Cargo feature.

The actual native build, safe model conversion, and clean-machine packaging still need to be verified
locally.

## Prepare a converted Marian model

Model conversion is a separate preparation step and requires Python tooling.
The following upstream revisions were checked on 2026-12-28. Both model cards
declare Apache-2.0. Pin the full revision when downloading each snapshot;
do not rely on the converter's `--revision` option to pin copied tokenizer files:

- English to Spanish:
  `Helsinki-NLP/opus-mt-en-es` at
  `5bc4493d463cf000c1f0b50f8d56886a392ed4ab`
  ([model card](https://huggingface.co/Helsinki-NLP/opus-mt-en-es)).
- Spanish to English:
  `Helsinki-NLP/opus-mt-es-en` at
  `c96e2c5399ebfae4fc43d9669556b9afa74bb69`
  ([model card](https://huggingface.co/Helsinki-NLP/opus-mt-es-en)).

Download the required files from each immutable model revision to a local
directory first. Do not download every framework checkpoint in the repository:
this POC needs only the selected Flax or TensorFlow checkpoint, `config.json`,
and the tokenizer/vocabulary files. This is important for reproducibility:
in CTranslate2 4.9.2 the converter's
`revision` argument is used for model loading, but the tokenizer-loading and
`copy_files` paths do not consistently receive that revision. Passing a
repository ID plus `--revision` alone can therefore mix model weights and
SentencePiece files from different revisions.

Keep the three Python tasks in separate virtual environments. The Flax and
TensorFlow frameworks are needed only to convert their respective source
checkpoints into PyTorch Safetensors; CTranslate2's converter is a later,
separate step. This avoids installing JAX/Flax and TensorFlow together or
bringing either framework into the CTranslate2 conversion environment.

The commands below pin the known Transformers and CTranslate2 baselines. They
intentionally do not claim a fully reproducible lock yet: transitive packages
and framework versions must be recorded only after each environment installs
and the corresponding conversion succeeds. Do not run `pip freeze` from a
shared/global environment.

Create the isolated environments:

```bash
python3 -m venv .venv-flax
python3 -m venv .venv-tensorflow
python3 -m venv .venv-ct2
```

Install only the dependencies required by each step:

```bash
# English -> Spanish: Flax checkpoint to PyTorch Safetensors
.venv-flax/bin/python -m pip install --upgrade pip
.venv-flax/bin/python -m pip install \
  "transformers[torch]==4.57.6" "jax[cpu]" flax scipy \
  safetensors sentencepiece huggingface_hub

# Spanish -> English: TensorFlow checkpoint to PyTorch Safetensors
.venv-tensorflow/bin/python -m pip install --upgrade pip
.venv-tensorflow/bin/python -m pip install \
  "transformers[torch]==4.57.6" tensorflow tf-keras \
  safetensors sentencepiece huggingface_hub

# PyTorch Safetensors staging directory -> CTranslate2 model.bin
.venv-ct2/bin/python -m pip install --upgrade pip
.venv-ct2/bin/python -m pip install \
  "ctranslate2==4.9.2" "transformers[torch]==4.57.6" \
  safetensors sentencepiece
```

Use the `hf` executable inside the matching virtual environment. The `--include`
patterns deliberately exclude the unused PyTorch and alternate-framework
checkpoints, which would otherwise be downloaded as part of each full model
repository. The two selected source checkpoints are about 310 MB and 313 MB;
the complete repository snapshots are larger because they contain several
framework copies of the same model ([en-es files](https://huggingface.co/Helsinki-NLP/opus-mt-en-es/tree/5bc4493d463cf000c1f0b50f8d56886a392ed4ab),
[es-en files](https://huggingface.co/Helsinki-NLP/opus-mt-es-en/tree/c96e2c5399ebfae4fc43d9669556b9afa74bb69)).
After downloading and checking a snapshot, run its checkpoint helper with
the matching interpreter. Process one direction at a time if memory or disk
space is constrained; do not run both framework conversions concurrently.

Run `ct2-transformers-converter` from the CTranslate2 environment, for example
with `.venv-ct2/bin/ct2-transformers-converter`.

For the TensorFlow direction, the helper selects the legacy `tf-keras` bridge
before importing Transformers and requires `TF_USE_LEGACY_KERAS=1`. TensorFlow
2.16 and newer default to Keras 3; legacy mode requires installing `tf-keras`
and setting this variable before TensorFlow is imported. The helper sets it
for its own fresh process unless the environment explicitly sets a conflicting
value. Keep `tensorflow` and `tf-keras` on the same major.minor release
series.

The handoff into CTranslate2 is compatible with this staging format in the
pinned versions: CTranslate2 4.9.2's Transformers converter selects the
`MarianMTModel` loader and calls the model class's `from_pretrained()`
method. Transformers 4.57.6 prefers a local `model.safetensors` checkpoint
when one is present and `use_safetensors` has not been disabled. The staging
directory intentionally contains no PyTorch `.bin` weights, so that loader
cannot fall back to the unsafe legacy checkpoint. CTranslate2 then writes its
own optimized `model.bin` format; that file is not a PyTorch pickle and is
expected by the Rust runtime.

Do not confuse the open CTranslate2 issue about emitting a Safetensors file
instead of CTranslate2's own binary model format with reading a Safetensors
checkpoint as input. Those are different formats and different conversion
directions. The POC uses Safetensors only as a safe intermediate between
framework conversion and CTranslate2.

The source format is selected explicitly per model. English-to-Spanish uses `flax_model.msgpack` with `from_flax=True`; Spanish-to-English uses `tf_model.h5` with `from_tf=True`. Both paths save a PyTorch checkpoint using `safe_serialization=True`. The helper checks the source checkpoint against the published SHA-256 before loading it. It does not load `pytorch_model.bin`, does not set `weights_only=False`, and has no unsafe fallback. It does not use `from_pretrained(from_flax=True)` or `from_tf=True`: in Transformers 4.57.6 those paths build the model on the meta device, so copying the weights is a no-op, and `low_cpu_mem_usage` is ignored. The helper builds `MarianMTModel(config)` on CPU, applies the Transformers weight bridge, and copies `final_logits_bias` for TensorFlow (the TF bridge skips buffers). It then reads the source file independently and compares every tensor, before saving and again after reloading the safetensors. Only the three shared-embedding aliases and the fixed sinusoidal positions may be absent from the source; any other difference aborts without saving. Transformers may still print a 'newly initialized' warning for those entries. This avoids the legacy pickle deserialization failure encountered with the original `.bin` checkpoint and prevents a partial cross-framework load from being treated as a valid conversion. JAX/Flax, TensorFlow, and tf-keras are conversion-time dependencies only; they are not part of Kalsit's runtime.

Fetch only the exact checkpoint and required configuration/tokenizer files:

```bash
.venv-flax/bin/hf download Helsinki-NLP/opus-mt-en-es \
  --revision 5bc4493d463cf000c1f0b50f8d56886a392ed4ab \
  --local-dir upstream/opus-mt-en-es \
  --include config.json generation_config.json flax_model.msgpack source.spm target.spm vocab.json tokenizer_config.json special_tokens_map.json added_tokens.json

.venv-tensorflow/bin/hf download Helsinki-NLP/opus-mt-es-en \
  --revision c96e2c5399ebfae4fc43d9669556b9afa74bb69 \
  --local-dir upstream/opus-mt-es-en \
  --include config.json generation_config.json tf_model.h5 source.spm target.spm vocab.json tokenizer_config.json special_tokens_map.json added_tokens.json
```

First create a PyTorch `safetensors` staging directory from each pinned non-PyTorch checkpoint. The source format differs by direction:

- English-to-Spanish: `flax_model.msgpack` (`--source-format flax`).
- Spanish-to-English: `tf_model.h5` (`--source-format tensorflow`).

```bash
/usr/bin/time -v .venv-flax/bin/python convert_checkpoint.py \
  upstream/opus-mt-en-es staging/opus-mt-en-es-safe \
  --model-id Helsinki-NLP/opus-mt-en-es \
  --revision 5bc4493d463cf000c1f0b50f8d56886a392ed4ab \
  --source-format flax \
  --expected-source-sha256 14b5e0865da9b6764e18b637e7c7e34b04be927dc41a1ba97bff23962c2f5857

/usr/bin/time -v .venv-tensorflow/bin/python convert_checkpoint.py \
  upstream/opus-mt-es-en staging/opus-mt-es-en-safe \
  --model-id Helsinki-NLP/opus-mt-es-en \
  --revision c96e2c5399ebfae4fc43d9669556b9afa74bb69 \
  --source-format tensorflow \
  --expected-source-sha256 9a1bab8c96a2d60c3c88c82b98e61af23e6fbb74d5a0aa3927bcf110132b86ba
```

Inspect each `conversion-provenance.json` and confirm that the output contains
only `.safetensors` model weights (no `.bin`). The helper also checks that
the copied SentencePiece and vocabulary files match the immutable snapshot.
It refuses to overwrite an existing staging directory.

Then convert those safe local staging directories with CTranslate2 4.9.2:

```bash
.venv-ct2/bin/ct2-transformers-converter \
  --model staging/opus-mt-en-es-safe \
  --output_dir models/opus-mt-en-es-ct2 \
  --quantization int8 \
  --copy_files source.spm target.spm

.venv-ct2/bin/ct2-transformers-converter \
  --model staging/opus-mt-es-en-safe \
  --output_dir models/opus-mt-es-en-ct2 \
  --quantization int8 \
  --copy_files source.spm target.spm
```

After both conversions succeed and the installed package versions have been
checked, preserve one resolved environment record for each toolchain:

```bash
.venv-flax/bin/python -m pip freeze > flax-conversion-requirements.lock.txt
.venv-tensorflow/bin/python -m pip freeze > tensorflow-conversion-requirements.lock.txt
.venv-ct2/bin/python -m pip freeze > ct2-conversion-requirements.lock.txt
```

These lock snapshots are local experiment records, not files to commit before
the corresponding installation and conversion has been validated. Keep the
three records with the experiment results; review platform-specific packages
before attempting to reuse them on another machine.

Do not use the original `pytorch_model.bin` as a fallback. If either format-specific conversion
fails, stop and investigate the dependency/version mismatch; never bypass
PyTorch's restricted loading by setting `weights_only=False` merely to make
the conversion continue.
The model snapshots should remain read-only after download. Record the exact
revision, model card, tokenizer files, license text, attribution requirements,
conversion command, converter version, and SHA-256 hashes for at least
`config.json`, `source.spm`, `target.spm`, and the converted `model.bin`.
Confirm that each converted directory contains `model.bin`, `config.json`,
`source.spm`, and `target.spm`.

Generate a manifest for each converted direction. The helper verifies that
the converted SentencePiece files are byte-for-byte identical to the pinned
snapshot, then records SHA-256 hashes for the snapshot metadata (including
`generation_config.json`), tokenizers, and converted model artifacts:

```bash
python3 record_model_manifest.py \
  Helsinki-NLP/opus-mt-en-es \
  5bc4493d463cf000c1f0b50f8d56886a392ed4ab \
  4.9.2 upstream/opus-mt-en-es models/opus-mt-en-es-ct2 \
  models/opus-mt-en-es-ct2/manifest.json

python3 record_model_manifest.py \
  Helsinki-NLP/opus-mt-es-en \
  c96e2c5399ebfae4fc43d9669556b9afa74bb69 \
  4.9.2 upstream/opus-mt-es-en models/opus-mt-es-en-ct2 \
  models/opus-mt-es-en-ct2/manifest.json
```

The manifest is provenance evidence, not a cryptographic signature and not
proof that the upstream model is trustworthy. The helper refuses to overwrite
an existing manifest; remove or archive it deliberately before regenerating.
Keep the snapshot revision and license review alongside it.

Preserve the checkpoint-conversion provenance beside the final CTranslate2
artifact after both conversions succeed:

```bash
cp staging/opus-mt-en-es-safe/conversion-provenance.json \
  models/opus-mt-en-es-ct2/conversion-provenance.json
cp staging/opus-mt-es-en-safe/conversion-provenance.json \
  models/opus-mt-es-en-ct2/conversion-provenance.json
```

Only after the model manifest exists and both provenance files have been
checked should you consider removing the large source snapshots and
Safetensors staging directories to reclaim disk space. Keep the final model
directories, manifests, provenance files, environment records, and benchmark
logs. If you remove the source snapshots, a later rebuild must download the
same immutable revisions again. Do not delete the source snapshot before
`record_model_manifest.py` has compared the tokenizer files.

CTranslate2 documents MarianMT conversion and the `--copy_files` option.
The runner uses a Marian-specific adapter over the `sentencepiece` crate.
It encodes with `source.spm`, appends the required `</s>` source terminator,
decodes with `target.spm`, and removes Marian control tokens (`</s>`, `<pad>`,
`<unk>`) before SentencePiece reconstruction. This is intentional: the
generic `ct2rs 0.12.0` SentencePiece decoder passes generated special tokens
straight to `decode_pieces`, whereas Marian examples discard those control
tokens before decoding. The runner therefore uses `Translator::with_tokenizer`
instead of the generic auto-tokenizer. It accepts plain input sentences, not
pre-tokenized pieces.

The repository sizes shown by Hugging Face include multiple framework
checkpoints and are not the size of the converted INT8 package. The filtered
download above avoids those unused weights, but conversion still creates a
Safetensors staging copy and a separate CTranslate2 artifact. Check available
space before starting (`df -h .`) and record actual peak RAM with `/usr/bin/time
-v` around each conversion; no memory or disk budget is claimed until measured
on the target Debian machine. Convert one direction at a time and retain the
source snapshot until its provenance and model manifest have been checked.
Measure the actual output directories. Before redistributing either artifact,
preserve the exact upstream revision, model card, tokenizer files, license
text, attribution requirements, conversion command, converter version, and
SHA-256 hashes.

## Build, inspect, and run

From this directory, build once, then inspect the executable's runtime
dependencies before running the fixtures:

```bash
# Debian build tools (libgomp1 is also needed at runtime if ldd reports it)
sudo apt install build-essential cmake git libgomp1 time
cmake --version  # must be >= 3.24

# Keep the C++ build modest on a laptop; increase only if RAM allows.
CMAKE_PARALLEL=2 cargo build --release

# Inspect dynamic dependencies; investigate every "not found" entry.
ldd target/release/kalsit-translation-ct2rs-poc
readelf -d target/release/kalsit-translation-ct2rs-poc | grep NEEDED

# Expected shared runtime dependencies must be available on a clean Debian install.
# Do not bundle glibc; record the actual libstdc++/libgcc/libgomp requirements.

# English -> Spanish
/usr/bin/time -v target/release/kalsit-translation-ct2rs-poc \
  models/opus-mt-en-es-ct2 fixtures/smoke-en.txt

# Spanish -> English
/usr/bin/time -v target/release/kalsit-translation-ct2rs-poc \
  models/opus-mt-es-en-ct2 fixtures/smoke-es.txt

# Record converted model sizes separately
du -sh models/opus-mt-en-es-ct2 models/opus-mt-es-en-ct2
```

The pinned model revisions also contain a `generation_config.json`. At the
exact revisions used above, both declare `num_beams: 4`, `max_length: 512`,
`forced_eos_token_id: 0`, and a `bad_words_ids` entry for the model's
padding token. The POC deliberately still uses beam size 2 and a 256-token
output cap for its first resource/quality baseline; these are **not**
generation-parity settings. The model configuration's 512-token maximum
includes decoder-side special-token accounting in Transformers, so do not
assume it maps one-to-one to CTranslate2's `max_decoding_length`.

The next quality comparison should add a separate parity-oriented run with
beam size 4 and a carefully mapped output limit, while recording any options
that CTranslate2 cannot represent exactly (including the upstream forbidden
token sequence and forced-EOS behavior). Do not replace the controlled
baseline or claim exact Transformers parity until those mappings are verified
against the pinned CTranslate2 version. Preserve the original generation
configuration files in the immutable source snapshots and record their hashes
alongside the model provenance.

The runner accepts optional `iterations`, `batch-size`, and `compute-type`
arguments, in that order. Defaults are 5 measured passes, batch size 8, and
the model's saved compute type. Supported compute types are `default`,
`auto`, `int8`, `int8_float32`, and `float32`. Each pass translates the
entire input file in chunks of the selected batch size. It prints the first
pass's translations once and reports model-load time, first-pass time, p50/p95
individual batch latency, p50/p95 full-corpus pass latency, average batch
latency, average time per sentence, and throughput to stderr.

For a controlled CPU comparison, use the same converted INT8 model directory
for every run. This isolates the runtime compute type from differences in
model conversion. Example with the 100-sentence corpus:

The complete matrix can be run after both model packages are prepared. The runner checks for `/usr/bin/time` before starting:

```bash
bash run_benchmarks.sh 30
```

This runs both directions, compute types `int8` and `float32`, and batch
sizes 1, 8, and 32, with 30 measured corpus passes per configuration. It
stores each translation output and complete stderr/`time -v` log under a
timestamped `results/` directory. It refuses to reuse an existing result
directory, so previous benchmark outputs cannot be silently overwritten.
Generated models, snapshots, safe staging directories, build output,
and benchmark results are excluded by this directory's `.gitignore`; the
resolved `Cargo.lock` is intentionally not ignored.

```bash
python3 prepare_corpus.py corpus/en-es.tsv /tmp/en-es-source.txt /tmp/en-es-reference.txt

# INT8 compute, single sentence per batch
/usr/bin/time -v target/release/kalsit-translation-ct2rs-poc \
  models/opus-mt-en-es-ct2 /tmp/en-es-source.txt 5 1 int8 \
  > /tmp/en-es-int8-b1.txt 2> /tmp/en-es-int8-b1.stats

# Same INT8 artifact explicitly loaded using FP32 compute, same batch size
/usr/bin/time -v target/release/kalsit-translation-ct2rs-poc \
  models/opus-mt-en-es-ct2 /tmp/en-es-source.txt 5 1 float32 \
  > /tmp/en-es-fp32-b1.txt 2> /tmp/en-es-fp32-b1.stats

# Repeat at batch sizes 8 and 32; repeat both compute types and directions.
```

Do not compare a separately converted FP32 model to an INT8 model and attribute
all differences to runtime compute type: conversion can change both storage
and precision. Loading the same INT8 artifact as `int8` versus `float32` is a
cleaner runtime comparison because it isolates the runtime conversion choice. The runner enables CTranslate2 INFO logging
before model load; preserve stderr and check its `Selected compute type` line
to see the effective type chosen by the engine. Record both stdout and stderr
for every run.

The benchmark records both complete corpus-pass times and individual batch
times. With batch size 1, each batch sample represents one sentence; with
batch sizes 8 and 32, it represents that many sentences (except the final
partial batch). Repeat each configuration several times after warm-up, and
compare batch p50/p95, full-corpus pass p50/p95, throughput, model-load time,
and maximum RSS from `/usr/bin/time -v`. The p95 uses nearest-rank over the
collected batches and passes. Five corpus repetitions give only five pass
samples, so pass p95 is descriptive rather than a stable percentile. Increase
iterations for a more meaningful pass-time distribution, using the same
iteration count across configurations.
Run the already-built binary rather than `cargo run` when measuring, so
compilation time is not included.

After a successful local run, repeat it in a clean Debian 13 environment that
has only the declared runtime packages (including `libgomp1`, if `ldd`
shows `libgomp.so.1`) and no custom `LD_LIBRARY_PATH`. Record the exact
package versions. Do not claim portable packaging from a successful build on
the development machine alone. Preserve `Cargo.lock`, `dependency-features.txt`,
`build-release.log`, `ldd` output, model revision metadata, and the benchmark
results together. If the build log does not show the expected oneDNN and
OpenMP CMake options, treat the run as invalid until the configuration is
understood.

Each fixture contains ten short, original sentences covering conversation,
browser/UI terminology, dates, numbers, punctuation, and accents. They are
smoke inputs only, not the 100-sentence quality corpus described in
`docs/translation-engine-poc.md`, and they do not include authoritative
reference translations.

Use one input sentence per line. The program writes one translated sentence per
line. No browser content is uploaded; inference is local after the model is
prepared.

## Run the 100-pair evaluation corpus

The original bilingual corpus is in `corpus/en-es.tsv` and `corpus/es-en.tsv`.
Each file has 100 aligned source/reference pairs across five categories.
The reference translations are draft baselines and require independent fluent
human review before they can be treated as authoritative quality targets.

The standard-library helper validates the row count, category balance, unique
IDs, and one-line-per-entry format, then writes aligned source and reference
text files:

```bash
python3 prepare_corpus.py corpus/en-es.tsv /tmp/en-es-source.txt /tmp/en-es-reference.txt
python3 prepare_corpus.py corpus/es-en.tsv /tmp/es-en-source.txt /tmp/es-en-reference.txt
```

Run the model with the generated source files and save output separately:

```bash
target/release/kalsit-translation-ct2rs-poc models/opus-mt-en-es-ct2 /tmp/en-es-source.txt > /tmp/en-es-output.txt 2> /tmp/en-es-stats.txt
target/release/kalsit-translation-ct2rs-poc models/opus-mt-es-en-ct2 /tmp/es-en-source.txt > /tmp/es-en-output.txt 2> /tmp/es-en-stats.txt
```

Check that each output contains exactly 100 non-empty lines, then review it
against the matching reference file by category. Do not use exact string
equality as the sole quality criterion: valid translations can differ in
wording. Record omissions, additions, terminology errors, number/name changes,
and meaning changes separately. Keep the raw outputs and review notes with the
benchmark record; do not upload private browsing text to external evaluation
services.

Create a human-review sheet for each direction:

```bash
python3 build_review_sheet.py corpus/en-es.tsv /tmp/en-es-output.txt /tmp/en-es-review.tsv
python3 build_review_sheet.py corpus/es-en.tsv /tmp/es-en-output.txt /tmp/es-en-review.tsv
```

Open the resulting TSV in a spreadsheet editor. Rate meaning, fluency, and
terminology from 1 (unacceptable) to 5 (excellent), mark whether numbers and
names were preserved, and add concise notes for omissions, additions, or
meaning changes. Review every sentence; do not infer quality from a single
aggregate score. The script checks that all 100 output lines are present and
keeps blank output lines visible as possible omissions. It intentionally does
not calculate BLEU, exact-match accuracy, or another automatic quality score:
those would be misleading for this small corpus without validated references
and a carefully selected metric.

## Decoding settings

The runner now passes explicit CTranslate2 `TranslationOptions`: beam size 2,
maximum input length 1,024 tokens, maximum output length 256 tokens, minimum
output length 1, and no returned EOS token. These settings make the current
POC repeatable; they are not asserted to match each model revision's original
Hugging Face `generation_config.json`. The maximum lengths are safety/evaluation
limits: CTranslate2 truncates inputs above the configured maximum, and outputs
cannot exceed the decoding limit. Page translation must therefore segment long
content and must not silently send whole pages through this sentence runner.
The effective settings are printed in the stats line.

## Evaluation still required

This scaffold is not a benchmark and has not been compiled or run. The Marian adapter has a unit test for control-token filtering, but the actual SentencePiece/model round trip still requires local model artifacts. Evaluate both
directions with the corpus and measurements in
`docs/translation-engine-poc.md`: quality, model size, cold startup, warm
latency, p50/p95, memory, CPU, batch sizes, cancellation/repeated requests,
and packaging on a clean Debian 13 installation.

Do not add this dependency to Kalsit's root manifest unless the proof of
concept passes the documented gates. If oneDNN packaging is too heavy or
fragile, compare another backend rather than silently falling back to MKL.