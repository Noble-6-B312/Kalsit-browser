# Translation inference proof of concept

Status: isolated proof of concept under `experiments/translation-ct2rs/`. `ct2rs` is present only in that disposable experiment; no engine, model, binding, or runtime dependency has been integrated into Kalsit's browser build. The native build, model conversion, and inference remain unverified.

## Decision being tested

Evaluate CTranslate2 through the Rust binding `ct2rs` as one possible local inference backend. This is not a commitment to use it permanently. The proof of concept must be removable without changing the page adapter or the browser UI.

## Initial target

- Desktop: Debian 13, x86-64.
- CPU baseline: SSE4.1; do not assume newer instruction sets without checking the actual runtime CPU flags.
- Candidate backend: oneDNN on x86-64, explicitly selected rather than accepting a wrapper's broad default feature set.
- Initial language pairs: English to Spanish and Spanish to English.
- Candidate model family: Helsinki-NLP OPUS-MT Marian models, subject to verifying each exact model revision, model card, tokenizer, and redistribution terms.
- Execution: local CPU inference only; no network provider and no LLM in this experiment.

## Gate 1 — Build and packaging viability

Before adding a dependency to the browser:

1. Pin `ct2rs = 0.12.0`. Its `ct2rs-sys` submodule points to
   `jkawamoto/CTranslate2` commit
   `46c1365bd48e06c60343c763fbe7d53ef33bd67d`; that source reports
   CTranslate2 **4.9.2** in `python/ctranslate2/version.py`.
2. Pin the model converter to `ctranslate2==4.9.2` as well. Do not use an
   unpinned `pip install --upgrade ctranslate2`: a newer converter may emit
   artifacts against a different engine version. CTranslate2 4.9.2 supports
   the converter's `--revision` option.
   However, do not rely on `--revision` alone when copying Marian tokenizer
   files: the 4.9.2 converter's tokenizer-loading and `copy_files` paths do
   not consistently propagate that revision. Download only the selected source
   checkpoint, config, and required tokenizer/vocabulary files from the
   immutable commit to a local directory first; do not fetch unused framework
   checkpoints. Convert from that local directory so weights, config, and
   SentencePiece files come from the same revision. Record SHA-256 hashes of
   the source and converted artifacts. Measure conversion peak RSS with
   `/usr/bin/time -v`, and process one language direction at a time.
   Run `experiments/translation-ct2rs/record_model_manifest.py` after
   conversion. It verifies that `source.spm` and `target.spm` in the
   converted package are byte-identical to the pinned snapshot and records
   SHA-256 hashes for the source metadata/tokenizers and converted `model.bin`.
3. Pin `onednn-src = 0.1.24` directly in the isolated POC. The binding's
   transitive requirement is a compatible-version range, not an exact pin.
   Keep the POC's generated `Cargo.lock` under version control so the full
   native dependency graph is reproducible.
4. The binding selects `onednn-src 0.1.24` through its `dnnl` feature.
   Inspect the resolved Cargo dependency graph and record the actual oneDNN
   source version built by that crate.
5. Explicitly enable `openmp-runtime-comp` on Linux. Verify that CMake uses
   `OPENMP_RUNTIME=COMP`, that the executable links `libgomp.so.1`, and
   that Debian's runtime package is sufficient without developer-only paths.
6. Build a separate throwaway proof-of-concept program with CMake and a C++17
   compiler available.
7. Explicitly enable only the intended x86 backend; confirm that MKL and CUDA
   are not pulled in accidentally. Record the native libraries required at
   runtime using `ldd` and `readelf -d`.
   CTranslate2 4.9.2 documents INT8 on x86-64 when built with Intel MKL or
   oneDNN. This POC deliberately selects oneDNN and excludes MKL, so INT8 is a
   valid candidate backend configuration; it is not yet a measured performance
   result. Do not assume INT8 is faster than FP32 for these Marian models.
   References pinned to the tested upstream version:
   [CTranslate2 4.9.2 quantization](https://github.com/OpenNMT/CTranslate2/blob/v4.9.2/docs/quantization.md)
   and
   [CTranslate2 4.9.2 hardware support](https://github.com/OpenNMT/CTranslate2/blob/v4.9.2/docs/hardware_support.md).
8. Record CTranslate2, oneDNN, converter, compiler, Rust toolchain, enabled
   features, and resulting native-library requirements.
9. Verify that the program can be packaged and launched on a clean Debian 13
   installation without developer-only environment variables.
10. Check model conversion output and tokenizer compatibility before choosing
    the final artifact list.
11. Preserve the resolved `Cargo.lock`, `cargo tree -e features`, verbose CMake
    build log, Rust/Cargo/CMake/C++ versions, Debian runtime package versions,
    `ldd` output, model revisions, and raw benchmark results as one test record.
12. Repeat the runtime test on a clean Debian 13 installation without custom
    `LD_LIBRARY_PATH`; a successful developer-machine build is not a packaging
    result.
13. Convert each immutable OPUS-MT snapshot to a PyTorch `safetensors`
    staging directory without loading `pytorch_model.bin`. The selected
    English-to-Spanish revision includes `flax_model.msgpack`; load it with
    `MarianMTModel.from_pretrained(..., from_flax=True)`. The selected
    Spanish-to-English revision includes `tf_model.h5` rather than a Flax
    checkpoint; load it with `from_tf=True`. Transformers documents both
    cross-framework loading paths. Check the source checkpoint SHA-256 against
    the published value before loading it; the helper requires that expected
    hash on the command line and records source hashes in its provenance file. Save each result with
    `safe_serialization=True`, request Transformers loading diagnostics, and
    reject missing, unexpected, or mismatched parameter keys before saving. Transformers 4.57.6 returns no structured `loading_info` for Flax, so the helper captures and rejects the Flax loader's explicit unused/newly-initialized-weight warnings and requires both positive completeness confirmations; TensorFlow returns structured diagnostics. The TensorFlow path also requires `tf-keras` from the same major.minor release series as TensorFlow and `TF_USE_LEGACY_KERAS=1`, set before importing TensorFlow, to avoid Keras 3 compatibility problems in this conversion stack.
    Verify the staging directory contains `.safetensors` and no `.bin`, and
    preserve the helper's `conversion-provenance.json`. See
    `experiments/translation-ct2rs/convert_checkpoint.py` and its README.
    These are conversion-time dependencies only. Never set
    `weights_only=False` to bypass a failed conversion.

    Keep the Python toolchains isolated: one virtual environment for Flax/JAX
    checkpoint conversion, one for TensorFlow/tf-keras checkpoint conversion,
    and one for the pinned CTranslate2 4.9.2 converter. Do not install both
    framework stacks into the same environment. After each environment has
    installed and completed its conversion successfully, preserve its own
    resolved `pip freeze` output; do not call an untested dependency set a
    reproducible lock. The exact commands and local ignore rules live in the
    experiment README.

Failure at this gate means do not add the binding to Kalsit's Cargo dependencies.

## Gate 2 — Functional translation

Use both directions, English↔Spanish. The initial original-text corpus is stored in
`experiments/translation-ct2rs/corpus/en-es.tsv` and
`experiments/translation-ct2rs/corpus/es-en.tsv`. Each file contains 100
paired entries: 20 everyday conversational sentences, 20 browser/UI terms,
20 technical instructions, 20 informational sentences, and 20 edge cases.
The TSV columns are `id`, `category`, `source`, and `reference`. The
line-based runner expects one sentence per line; multiline document behavior
must be evaluated separately when page-level translation is implemented.

These reference translations are carefully drafted starting points, not
independently certified or professionally reviewed ground truth. Before using
the corpus to make a final quality decision, have a fluent reviewer check both
directions for meaning, terminology, register, and acceptable alternatives.
Corrected references should be committed with the review noted; do not tune the
model against this small corpus and then present its score as an independent
evaluation.

The corpus covers the following categories, 20 entries each:

- Conversation: everyday requests, plans, and dialogue.
- Browser/UI: tabs, permissions, navigation, settings, and controls.
- Technical: validation, models, caching, security, and runtime behavior.
- Informational: general descriptive and explanatory sentences.
- Edge cases: punctuation, numbers, dates, names, paths, code tokens, and line breaks.

The set includes accents, inverted punctuation, apostrophes, quotes, numeric
formats, paths, code-like tokens, and terms that should remain unchanged. The
sentences are original examples prepared for this project rather than copied
from an external corpus. Record the project's chosen license and attribution
policy before redistributing the corpus. The helper
`experiments/translation-ct2rs/prepare_corpus.py` extracts aligned source and
reference files and checks the corpus structure. Avoid sending private browsing
content to any evaluation service.

Evaluate meaning, omissions, additions, terminology, fluency, and preservation
of numbers/names. Automated scores may supplement, but not replace, human
review. A single average score must not hide failures in one category or
direction.

The POC includes `experiments/translation-ct2rs/build_review_sheet.py` to
align each 100-line model output with its source and draft reference and create
a TSV for manual scoring. Review meaning, fluency, terminology, and preservation
of numbers/names separately, with notes for omissions and additions. The helper
does not calculate an automatic quality score; the references still require
independent fluent review. Keep the completed review sheets with the raw output
and environment record.

The isolated runner records explicit decoding settings (beam size 2, maximum
input 1,024 tokens, maximum output 256 tokens, minimum output 1 token, and
excludes EOS from returned text). These are controlled POC limits, not verified
copies of the upstream Hugging Face generation configuration. Inputs exceeding
the maximum are truncated by CTranslate2; future page translation must segment
long content rather than rely on this sentence-level runner.

### Upstream Marian generation defaults versus the controlled baseline

The immutable model revisions pinned in the experiment both include a
`generation_config.json` declaring `num_beams: 4`, `max_length: 512`,
`forced_eos_token_id: 0`, and a forbidden-token entry for the padding token.
The POC's current explicit settings (beam size 2, maximum input 1,024 tokens,
maximum output 256 tokens) are therefore a controlled baseline, not a
reproduction of the upstream Transformers generation behavior.

Do not equate Transformers' `max_length` directly with CTranslate2's
`max_decoding_length`: the former counts decoder sequence length including
special-token positions, and the conversion to generated-token limits must be
verified. Likewise, the forbidden padding-token sequence and forced-EOS
behavior need an explicit mapping review against the pinned CTranslate2 API.
The next comparison may add a separate beam-4 run, but must preserve the
existing baseline and record any unsupported differences. No parity claim is
valid until output behavior has been checked against the exact pinned model
revisions. Keep and hash each snapshot's `generation_config.json` as part of
the model provenance.

## Gate 3 — Performance and resource measurements

Record separately for each direction:

- Converted model and tokenizer disk size.
- Cold process startup and first-translation latency.
- Individual batch latency for batch sizes 1, 8, and 32. At batch size 1,
  each recorded batch is a single-sentence measurement.
- Full-corpus pass latency and throughput for each batch size.
- For each batch size, compare the same converted INT8 artifact loaded as
  `int8` and `float32`. The runner also exposes `int8_float32` for an explicit
  INT8-weight/FP32-compute comparison.
- Record the requested compute type in every run and preserve the complete
  stderr logs. Do not infer the effective backend from the converted file
  format alone; verify the CMake configuration and runtime logs as part of
  the build record.
- p50/p95 individual batch latency and full-corpus pass latency across repeated
  runs. Treat five pass samples as descriptive only; collect more iterations
  before drawing conclusions from pass p95.
- Peak resident memory after loading and during translation.
- CPU utilization and sustained throughput.
- Behavior under repeated requests and cancellation.

Run on battery and AC if practical, with the same power profile and no competing heavy workload. Report raw measurements and environment details; do not claim universal superiority from one laptop.

## Gate 4 — Integration boundary

Only after the previous gates pass, design the smallest engine adapter needed by Kalsit. Keep these concerns separate:

- Rust request/response validation in `translation.rs`.
- Page extraction and restoration in `translation_page.rs` plus `page-adapter.js`.
- Engine-specific model loading and tokenization behind the chosen backend.
- Signed catalog and verified installation, independent of engine filenames.

Do not introduce a generic asynchronous worker supervisor, multi-process architecture, or catalog downloader solely in anticipation of future engines. The first implementation should solve the measured single-engine use case cleanly.

## Exit criteria

Proceed to integration only when the exact binding and native packaging build reproducibly, both language directions work, model licensing is documented, tokenizer/model compatibility is confirmed, and the measured RAM/latency/quality trade-off is acceptable. Otherwise compare another small NMT backend rather than weakening the criteria.


**Compatibilidad Marian:** la POC utiliza un adaptador propio sobre SentencePiece. Codifica con `source.spm`, añade `</s>`, decodifica con `target.spm` y filtra `</s>`, `<pad>` y `<unk>` antes de reconstruir texto. No usar el decoder genérico de `ct2rs 0.12.0` sin este tratamiento: su implementación entrega directamente las piezas generadas a `decode_pieces`.
