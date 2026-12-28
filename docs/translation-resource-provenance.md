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

The current Gecko worker sorts records by `id`, removes deleted records and superseded duplicate IDs, then canonical-JSON serializes an object with this shape: `{"collection":"<bucket>/<collection>","last_modified":"<timestamp-as-string>","data":[...]}`. The signed message is prefixed with the bytes `Content-Signature:\0`. The collection identity is one combined `bucket/collection` string; it is not a separate `bucket` property. Preserve Gecko's exact record filtering and canonical JSON behavior rather than assuming the older generic `{data,last_modified}` example in the protocol guide is sufficient.

The Application Services `remote_settings` crate is a separate Rust client, but its signature module is useful reference material: it builds the same combined `bucket/collection` identity, canonicalizes sorted records, prefixes `Content-Signature:\0`, and delegates certificate-chain validation to Mozilla's `rc_crypto`/NSS support. Its current crate also brings Viaduct, SQLite, UniFFI and several application-services support crates, while `rc_crypto`/`nss-as` are path-based Mozilla workspace crates rather than simple drop-in dependencies. In particular, the `nss_sys` build script expects an `NSS_DIR` containing `lib/` and `include/`, so it cannot be assumed to build against an ordinary Debian system installation without additional packaging/build integration. The `-v2` suffix on Firefox's translation collection names is a collection generation, not proof that a different HTTP API version or signature format is in use. Do not reject this Rust implementation based on that suffix; evaluate whether its small signature/canonicalization pieces can be reused independently and whether NSS can be integrated without importing the full application-services stack. The standalone older `remote-settings-client` repository is archived and should not be selected as a new dependency.

Sources:
- [Firefox signature validation](https://github.com/mozilla-firefox/firefox/blob/main/services/settings/RemoteSettingsClient.sys.mjs)
- [Firefox canonical serialization worker](https://github.com/mozilla-firefox/firefox/blob/main/services/settings/RemoteSettings.worker.mjs)
- [Application Services signature serialization](https://github.com/mozilla/application-services/blob/main/components/remote_settings/src/signatures.rs)
- [Application Services NSS-backed verifier](https://github.com/mozilla/application-services/blob/main/components/support/rc_crypto/src/contentsignature.rs)
- [Remote Settings client protocol and signature specification](https://remote-settings.readthedocs.io/en/main/client-specifications.html)

## Production trust root

Firefox's current source includes the production content-signature root at `security/manager/ssl/content-signature-prod.pem`. Its SHA-256 over the decoded DER certificate is:

`C8:A8:0E:9A:FA:EF:4E:21:9B:6F:B5:D7:A7:1D:0F:10:12:23:BA:C5:00:1A:C2:8F:9B:0D:43:DC:59:A1:06:DB`

This fingerprint was independently recomputed from the PEM currently in the Firefox repository and matches the production constant in Mozilla Application Services' Remote Settings client. Mozilla's Firefox verifier selects the compiled `ContentSignatureProdRoot`, not a user-editable preference. The expected leaf signer for the normal `main` bucket is `remote-settings.content-signature.mozilla.org`; the `onecrl` signer is reserved for security-state buckets.

Treat this as a pinned trust anchor, not as a value to fetch or update from the same remote catalogue being authenticated. Any future rotation must be reviewed against a new Firefox source revision and an independently verified certificate fingerprint.

Sources:
- [Firefox production root certificate](https://github.com/mozilla-firefox/firefox/blob/main/security/manager/ssl/content-signature-prod.pem)
- [Firefox compiled root selection](https://github.com/mozilla-firefox/firefox/blob/main/security/manager/ssl/AppTrustDomain.cpp)
- [Mozilla production root fingerprint](https://github.com/mozilla/application-services/blob/main/components/remote_settings/src/client.rs)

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

1. A small, independently auditable signature-verification component compatible with Firefox's **current Gecko collection-signature payload and production trust root**. Evaluate reusing Mozilla's NSS-backed `rc_crypto` verifier or a narrowly scoped equivalent; do not assume the root fingerprint or certificate-chain rules from an old sample are still current.
2. A bounded Zstandard decompression interface that returns both compressed and decompressed verification results and cannot expand beyond the configured per-file limit.

No model catalogue is trusted merely because it was fetched over HTTPS. No resource should reach the Worker until collection authenticity, attachment integrity, compatibility, and atomic installation have all succeeded.
