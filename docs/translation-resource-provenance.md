# Kalsit translation architecture

Status: direction agreed; engine selection and runtime integration remain experimental.

## Goals

- Own the translation user experience and resource lifecycle in Kalsit.
- Support selected text first, then complete pages, then dynamic page content.
- Prefer local/offline inference after language resources are installed.
- Keep page extraction, translation inference, and model management separate.
- Treat translation engines as replaceable implementations behind a narrow Rust interface.
- Do not reproduce another browser's internal catalog, signature, synchronization, or distribution protocol.

## Reusable components

- `translation_page.rs` and `assets/translation/page-adapter.js`: bounded DOM text extraction, safe text-node replacement, and restoration of original text.
- `translation_store.rs`: bounded model-set installation, SHA-256 integrity checks, and atomic activation of immutable model generations. Hashes establish file integrity, not publisher authenticity; a future Kalsit catalog must authenticate metadata independently.
- `translation.rs`: request validation and bounded batch protocol. Engine-specific payload structures still need to be replaced with a generic engine contract.
- `translation_router.rs`: per-tab request ownership and stale-response protection. Its event types should be decoupled from the current worker protocol when the runtime is redesigned.

## Components pending redesign

- `translation_host.rs`, `assets/translation/host.js`, and `assets/translation/host.html`: current isolated WebView/Worker bridge. Reassess whether it remains useful if inference runs in a separate native process.
- `translation_assets.rs`: currently registers a private WebKit URI scheme and serves the legacy worker/runtime assets. Retain only the security and resource-serving behavior that remains necessary after the engine decision.
- `assets/translation/worker.js`: legacy engine-specific worker; do not extend it as the basis for a new engine until the runtime architecture is chosen.

## Engine evaluation candidate

CTranslate2 with Rust bindings is a candidate for a small, measurable proof of concept, not yet an approved permanent dependency. Evaluate:

- Rust binding maintenance and compatibility with the project's Rust toolchain.
- Native C++ build and packaging requirements on Debian.
- CPU backend performance, memory use, startup cost, and concurrency.
- Availability and quality of the selected language-pair models.
- Model conversion reproducibility and per-model redistribution terms.

Start with one language pair and a representative local test set. Measure actual model size, peak resident memory, CPU use, latency, and translation quality before choosing thresholds or expanding language coverage.

## Catalog and model distribution

Kalsit should define its own small, versioned catalog. Each model entry should record at least:

- Stable model and language-pair identifiers.
- Exact model version and file list.
- Download locations and expected byte sizes.
- SHA-256 hashes.
- Model license and required attribution.
- Publisher/signature metadata authenticated using a Kalsit-controlled trust mechanism.

Downloads must be bounded, verified before activation, installed atomically, and retain the previous working generation until the new one is complete. Never treat HTTPS or a checksum delivered beside an unauthenticated catalog as proof of publisher authenticity.

## Security and privacy

- Never insert translated content as HTML; update text nodes only.
- Exclude password fields, editable controls, and sensitive form content.
- Bound extracted text, batch sizes, queued requests, model sizes, and decompression output.
- Cancel stale work on navigation and never apply a response to a different document generation.
- Keep page content untrusted and do not expose privileged native APIs to page scripts.
- Prefer local inference; any future online provider must be explicitly opt-in and explain that page text leaves the device.

## Scope boundary

Do not implement a remote provider, large language model, multi-process engine supervisor, or full catalog downloader until the small local inference proof of concept establishes that the chosen engine is viable. Avoid recreating browser-vendor infrastructure.
