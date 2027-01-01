# Kalsit translation architecture

Status: architecture direction agreed; no inference engine or end-to-end translation flow is currently implemented.

## Goals

- Own the translation user experience and resource lifecycle in Kalsit.
- Support selected text first, then complete pages, then dynamic page content.
- Prefer local/offline inference after language resources are installed.
- Keep page extraction, inference, and model management separate.
- Keep the inference engine replaceable behind a narrow Rust interface.
- Do not reproduce another browser's internal catalog, signature, synchronization, or distribution protocol.

## Current code after the legacy bridge removal

- `translation.rs`: engine-independent request types, language tags, bounded batches, and pending-request tracking. It contains no engine runtime or process protocol.
- `translation_page.rs` and `assets/translation/page-adapter.js`: bounded DOM text extraction, text-node replacement, restoration, and document-session validation. The adapter is not injected during normal browsing; it is retained for explicit installation when a user-triggered translation flow is implemented. The coordinator is not connected to an inference engine yet.
- The former `translation_store.rs` has been removed because its fixed `model`/`lex`/`vocab` package layout was tied to the previous engine format. A replacement store should be designed around the selected engine's actual package metadata, not guessed in advance.
- The former `translation_host.rs`, `translation_assets.rs`, `translation_router.rs`, `host.js`, `host.html`, and `worker.js` have been removed. The old hidden WebView/Worker bridge is not part of the current design.

## Engine evaluation candidate

CTranslate2 with Rust bindings is a candidate for a small, measurable proof of concept, not an approved permanent dependency. Evaluate:

- Rust binding maintenance and compatibility with the project's Rust toolchain.
- Native C++ build and packaging requirements on Debian.
- CPU backend performance, memory use, startup cost, and concurrency.
- Availability and quality of the selected language-pair models.
- Model conversion reproducibility and per-model redistribution terms.

Start with one language pair and a representative local test set. Measure actual model size, peak resident memory, CPU use, startup, latency, and translation quality before choosing thresholds or expanding language coverage.

## Catalog and model distribution

Kalsit should define its own small, versioned catalog. Each model entry should record at least:

- Stable model and language-pair identifiers.
- Exact model version and file list.
- Download locations and expected byte sizes.
- SHA-256 hashes.
- Model license and required attribution.
- Publisher/signature metadata authenticated using a Kalsit-controlled trust mechanism.

Downloads must be bounded, verified before activation, installed atomically, and retain the previous working generation until the new one is complete. Never treat HTTPS or a checksum delivered beside an unauthenticated catalog as proof of publisher authenticity.

The current model store is not yet suitable as the final implementation: its package-file allowlist is tied to the previous model layout. Redesign its package description only after the first engine/model format is selected.

## Security and privacy

- Never insert translated content as HTML; update text nodes only.
- Exclude password fields, editable controls, and sensitive form content.
- Bound extracted text, batch sizes, queued requests, model sizes, and decompression output.
- Cancel stale work on navigation and never apply a response to a different document generation.
- Keep page content untrusted and do not expose privileged native APIs to page scripts.
- Prefer local inference; any future online provider must be explicitly opt-in and explain that page text leaves the device.

## Scope boundary

Do not implement a remote provider, large language model, multi-process engine supervisor, or full catalog downloader until the small local inference proof of concept establishes that the chosen engine is viable. Avoid recreating browser-vendor infrastructure.


## Current candidate research (December 2026)

The current `ct2rs` documentation identifies version 0.12.0. Building its native bindings from source requires CMake and a C++ compiler. It supports explicit backend features, including oneDNN (`dnnl`), MKL, OpenBLAS, and Ruy; the default crate feature is Ruy. The platform wrapper selects a broader Linux feature set that includes both oneDNN and MKL, so it should not be adopted blindly if Kalsit wants to avoid an MKL dependency. The tokenizer feature for SentencePiece is available separately.

For x86-64, CTranslate2's documented CPU baseline is SSE4.1. Its documented INT8 CPU path requires the MKL or oneDNN backend on x86-64; Ruy is the documented INT8 backend for ARM64. This makes an explicit oneDNN-only x86 proof of concept worth testing, not a performance guarantee.

The Helsinki-NLP `opus-mt-en-es` and `opus-mt-es-en` model pages currently declare Apache-2.0. The English-to-Spanish repository page reports 938 MB for the full repository; this includes source-framework artifacts and is not the expected size of a converted, quantized CTranslate2 package. Measure the converted package rather than using the repository size as the installed-model estimate.

These findings do not approve `ct2rs` or OPUS-MT for permanent integration. Before adding a Cargo dependency, verify the exact crate feature graph, native packaging and notices, model conversion output, SentencePiece compatibility, and quality on the planned English-Spanish test set.


## Catalog specification

The proposed independent catalog format, detached-signature flow, validation limits, and model-package boundary are documented in [translation-catalog-format.md](translation-catalog-format.md). This is a design specification only; no downloader, signature verifier, or replacement model store has been implemented.
