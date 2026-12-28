# Translation resource provenance and compatibility

Status: research baseline for the translation implementation. This document does not enable downloads or claim that translation is end-to-end functional.

## Important distinction: collection version vs API version

Firefox currently obtains translation resources through its existing Remote Settings client. The collection names are:

- `translations-wasm-v2`
- `translations-models-v2`

The suffix `-v2` identifies the collection/schema generation. It does **not** by itself mean that the HTTP API endpoint is Remote Settings API `/v2`. Firefox's current translation code still creates clients through the Gecko `RemoteSettings` service. Do not switch these collections to the newer Application Services `/v2` client without deliberately adapting its protocol and signature payload.

Sources:
- [Firefox TranslationsParent](https://github.com/mozilla-firefox/firefox/blob/main/toolkit/components/translations/actors/TranslationsParent.sys.mjs)
- [Firefox TranslationsUtils](https://github.com/mozilla-firefox/firefox/blob/main/toolkit/components/translations/TranslationsUtils.mjs)
- [Firefox RemoteSettingsClient](https://github.com/mozilla-firefox/firefox/blob/main/services/settings/RemoteSettingsClient.sys.mjs)
- [Remote Settings client specification](https://remote-settings.readthedocs.io/en/main/client-specifications.html)

## Engine/model compatibility

The current Firefox translation actor declares:

- Bergamot WASM major version: `4`.
- Model major version range: `3..=3`.
- WASM 4.x uses Zstandard-compressed WASM.
- Model 3.x attachments are Zstandard-compressed and are decompressed when loaded by the engine.

Firefox filters the WASM collection for `name = "bergamot-translator"`, then filters model records by supported major version. For each language pair and variant, it selects the model record's version and retains only files with that exact version. A downloader must not combine a model, lexicon, and vocabulary from different record versions.

The existing Kalsit worker/store implementation predates this resource format. It currently assumes uncompressed engine/model files and a fixed 3–6 file model set. It must not be connected to the current collections until the record schema, compression, and engine ABI are handled explicitly.

## Signature verification: use the protocol Firefox actually uses

Firefox's current `RemoteSettingsClient.sys.mjs` validates collection signatures before accepting updated records. Its process:

1. Requires a non-empty `metadata.signatures` array.
2. Accepts the `p384ecdsa` signature mode.
3. Fetches the certificate chain from each signature's `x5u`.
4. Canonically serializes the merged collection records with the bucket, collection, and timestamp.
5. Verifies the content signature against the expected signer and Mozilla's configured production trust root.
6. Tries the next signature during certificate/key rotation.

The canonical payload is built by Firefox's `RemoteSettingsWorker.canonicalStringify(bucket, collection, records, timestamp)`. A verifier that signs only `{data,last_modified}` or omits bucket/collection is not compatible with this current Firefox path.

The newer Application Services Remote Settings component is not a drop-in replacement for this legacy Gecko client. Its `/v2` API and canonical signature payload are different, and its current implementation pulls in a larger application-services stack (Viaduct, SQLite, UniFFI and support crates). The older standalone `remote-settings-client` repository is archived and should not be selected as a new dependency.

Sources:
- [Firefox signature validation](https://github.com/mozilla-firefox/firefox/blob/main/services/settings/RemoteSettingsClient.sys.mjs)
- [Firefox canonical serialization worker](https://github.com/mozilla-firefox/firefox/tree/main/services/settings)
- [Application Services Remote Settings client](https://github.com/mozilla/application-services/tree/main/components/remote_settings)
- [Remote Settings client protocol and signature specification](https://remote-settings.readthedocs.io/en/main/client-specifications.html)

## Attachment verification and decompression

For every attachment, validate the metadata and enforce strict bounds before allocating or writing:

- Download only from the Mozilla attachment base URL and a validated relative `attachment.location`.
- Verify the compressed attachment's advertised size and SHA-256 before decompression.
- Decompress Zstandard with a hard output-size ceiling; reject truncated, malformed, concatenated, or over-limit content according to the chosen decoder's API.
- Verify the decompressed size and SHA-256 when the record supplies `decompressedSize` and `decompressedHash`.
- Install only the complete verified set through the existing atomic generation store. Do not update the active pointer until every required file is verified.
- Keep the compressed and decompressed hashes distinct in code and diagnostics.

The Remote Settings specification explicitly requires attachment size/hash verification. Firefox's translation implementation additionally handles the Zstandard-compressed resource generation.

## Implementation decision still required

Before writing the verifier/downloader, settle these two interfaces:

1. A small, independently auditable signature-verification component compatible with Firefox's **current Gecko collection-signature payload and production trust root**. Do not reuse the archived client unchanged or assume the Application Services `/v2` payload matches.
2. A bounded Zstandard decompression interface that returns both compressed and decompressed verification results and cannot expand beyond the configured per-file limit.

No model catalogue is trusted merely because it was fetched over HTTPS. No resource should reach the Worker until collection authenticity, attachment integrity, compatibility, and atomic installation have all succeeded.
