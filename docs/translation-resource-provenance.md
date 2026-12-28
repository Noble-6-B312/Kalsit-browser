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
- `translation_page.rs` and `assets/translation/page-adapter.js`: bounded DOM text extraction, text-node replacement, restoration, and document-session validation. The adapter is currently installed after page loads, but no inference engine or complete user-triggered translation flow is connected. The page coordinator is not yet wired to an engine.
- `translation_store.rs`: atomic model-generation storage with SHA-256 integrity checks. Important limitation: its accepted file names and required file combinations still reflect the legacy model package layout. Do not treat it as a format-neutral store or feed it a different engine's model package until redesigned.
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
