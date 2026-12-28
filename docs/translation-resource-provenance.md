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

## Verifier implementation candidate: system OpenSSL

The first isolated verifier implementation now lives in `src/translation_signature.rs`; it uses the system OpenSSL library rather than NSS FFI or the full Application Services workspace. It is not yet connected to catalog retrieval, and it has not been compiled or tested. The reasons are practical and explicit:

- Mozilla's Rust verifier is an excellent behavioral reference, but its NSS wrapper is not packaged as a normal crates.io dependency and its build script expects a Mozilla-style NSS distribution plus `mozpkix`.
- OpenSSL provides mature certificate path validation, code-signing purpose checks, and ECDSA verification through a commonly maintained Rust binding. The implementation pins the Mozilla root, checks the leaf DNS SAN and P-384 key, bounds the PEM/message inputs, and converts the protocol's fixed-width raw signature into DER before SHA-384 verification.
- OpenSSL's built-in `codesign` purpose is available starting with OpenSSL 3.2. Debian 13 packages OpenSSL 3.5; the Rust binding uses the system library, so building requires the OpenSSL development package/headers (on Debian, `libssl-dev`) and pkg-config. Unsupported older systems must fail closed rather than quietly using TLS-server or unrestricted certificate purpose.
- OpenSSL is not byte-for-byte Gecko's verifier. The current module deliberately exposes a narrow, offline function and does not download certificates, construct canonical JSON, or touch the model store. Compatibility must be demonstrated with Mozilla production certificate-chain fixtures and adversarial tests before enabling downloads. In particular, verify the root pin, code-signing EKU/key usage, DNS SAN, validity interval, intermediate chain, and raw P-384 signature conversion independently.

The verifier exposes a narrow API that accepts a bounded PEM chain, the exact signature mode/value, and canonical JSON bytes; it adds Gecko's NUL-terminated content-signature prefix internally and returns success or a descriptive verification error. It performs no network access and writes nothing to the model store. Certificate-chain download, canonical collection assembly, signature validation, attachment download, decompression, and atomic installation remain separate stages.

## Implementation decision still required

Before enabling the resource pipeline, finish and validate these interfaces:

1. **Do not depend on the full Mozilla Application Services workspace.** Its `rc_crypto` implementation is the closest behavioral reference, but `nss-as` and `nss_sys` are workspace/path crates; `nss_sys` expects Mozilla's built NSS layout and links Mozilla's `mozpkix`. A system `libnss3` installation alone is not a drop-in replacement for that build.
2. **Use the system OpenSSL library as the current implementation candidate**, through the maintained Rust `openssl` crate, with a strict minimum of OpenSSL 3.2 if relying on its built-in `codesign` certificate purpose. OpenSSL exposes a dedicated code-signing purpose and chain verification; Debian 13's OpenSSL generation satisfies this floor. Do not silently fall back to `ANY` purpose on older systems. If supporting older OpenSSL becomes a requirement, implement and test an explicit code-signing EKU/key-usage policy rather than weakening verification.
3. Pin the Mozilla production root certificate in Kalsit's own trusted-root bundle and verify its DER SHA-256 before every signature verification and in tests. Build the chain using only that pinned root plus the intermediates supplied in `x5u`; do not add the operating system's general CA store. Validate the chain at the current time for code signing, then independently require the leaf DNS SAN to match `remote-settings.content-signature.mozilla.org`. Do not accept a matching Common Name as a substitute for SAN. Match Gecko's no-OCSP/no-CRL content-signature behavior unless Mozilla changes it.
4. Decode the `p384ecdsa` signature as URL-safe base64 raw `r || s` (96 bytes), convert it to ASN.1 DER for OpenSSL EVP verification, and verify SHA-384 over the exact canonical JSON after the verifier adds the `Content-Signature:\0` byte prefix. Reject other curves, algorithms, signature lengths, duplicate signature directives, malformed PEM, and empty signature metadata. Try each candidate signature independently during key rotation; accept only if one fully verifies.
5. Keep canonical serialization and signature verification separate and test them against Mozilla's own published source fixtures, including a production-root known-good certificate chain/signature vector and Firefox's canonical-serialization tests. The existing module currently has only input-boundary and pinned-root tests; it does not yet have a positive end-to-end signature fixture. The source has not been compiled, so its Rust/OpenSSL API integration still needs local verification. No live catalogue data is trusted until those tests pass.
6. A bounded Zstandard decompression interface must return both compressed and decompressed verification results and cannot expand beyond the configured per-file limit.

No model catalogue is trusted merely because it was fetched over HTTPS. No resource should reach the Worker until collection authenticity, attachment integrity, compatibility, and atomic installation have all succeeded.


## Canonical serializer candidate in Kalsit

The isolated implementation is in `src/translation_remote_settings.rs` and is exported from `src/lib.rs`. It builds the Gecko payload with the combined `bucket/collection` identity and string-valued `last_modified`. Its input contract is a complete, already-merged collection snapshot, not an incremental changeset.

The initial implementation's duplicate-ID rejection was superseded after inspecting Gecko's actual worker: Kalsit now uses stable sorting and removes deleted records and superseded duplicates, so the last record in a duplicate-ID run wins unless it is a tombstone. The canonical JSON writer recursively orders keys by UTF-16, applies Gecko's Unicode escaping, preserves negative zero, and uses `ryu-js` for ECMAScript number formatting. Do not enable serde_json's `preserve_order` feature; the writer sorts keys itself.

Focused unit tests cover the payload shape, record filtering, numeric/string IDs, Unicode, nested key ordering, negative zero, and ECMAScript number formatting. They have not been run, and the module has not been compiled. Byte-for-byte compatibility and a positive production-root signature fixture remain required before any catalogue is trusted or model download is enabled.


### Gecko canonicalization details confirmed against current Firefox source

The implementation was compared against the current Firefox source revision
`a9c532d999637e648da4022831fbab9105980cc1`:

- `services/settings/RemoteSettings.worker.mjs` sorts records by `id` using
  JavaScript's stable `Array.sort`, then removes a record when it is deleted
  **or** when the next sorted record has the same strictly-equal ID. This means
  the last record in a duplicate-ID run wins; if that last record is a
  tombstone, the ID is absent. It does not simply reject duplicate IDs.
- `toolkit/modules/CanonicalJSON.sys.mjs` recursively sorts object keys and
  escapes non-ASCII Unicode as lowercase hexadecimal code points. It also
  preserves negative zero as `-0`.
- Firefox's upstream worker tests explicitly cover a numeric ID and a string ID
  with the same visible value as distinct IDs.

Kalsit's serializer was updated to mirror these behaviors: stable ID sorting,
last-record-wins duplicate filtering, numeric/string ID distinction, recursive
key ordering, Unicode escapes, and negative-zero handling. Added unit tests
cover those cases. These tests remain unexecuted because this work has not been
compiled locally.

Mozilla also publishes signature-verification fixtures in
`services/settings/test/unit/test_remote_settings_signatures.js`, including
a known-good P-384 signature and a PEM chain. That fixture uses the special
`onecrl.content-signature.mozilla.org` signer and the XPCShell test trust root,
not the production `main` bucket signer/root pinned by Kalsit. It is useful
evidence for the protocol's raw P-384 signature encoding, but it must **not**
be fed to Kalsit's production verifier or treated as a production trust test.
A production-root positive fixture for
`remote-settings.content-signature.mozilla.org` is still required.

Primary upstream references:
- [Firefox Remote Settings worker at the inspected revision](https://github.com/mozilla-firefox/firefox/blob/a9c532d999637e648da4022831fbab9105980cc1/services/settings/RemoteSettings.worker.mjs)
- [Firefox CanonicalJSON implementation at the inspected revision](https://github.com/mozilla-firefox/firefox/blob/a9c532d999637e648da4022831fbab9105980cc1/toolkit/modules/CanonicalJSON.sys.mjs)
- [Firefox canonical worker tests at the inspected revision](https://github.com/mozilla-firefox/firefox/blob/a9c532d999637e648da4022831fbab9105980cc1/services/settings/test/unit/test_remote_settings_worker.js)
- [Firefox signature tests at the inspected revision](https://github.com/mozilla-firefox/firefox/blob/a9c532d999637e648da4022831fbab9105980cc1/services/settings/test/unit/test_remote_settings_signatures.js)


### ECMAScript number serialization hardening

A further comparison with Firefox's `CanonicalJSON.sys.mjs` showed that Rust's
ordinary `serde_json::Number::to_string()` is not a safe substitute for
JavaScript's number serialization. JavaScript parses JSON numbers as IEEE-754
binary64 and serializes them using ECMAScript Number-to-String rules; integer
precision can therefore be rounded, and exponent formatting can differ.

Kalsit now uses the small, pure-Rust `ryu-js` crate (Apache-2.0 OR Boost
Software License 1.0) for ECMAScript-compatible binary64 formatting. The
canonicalizer converts JSON numbers through `as_f64()`, retains Gecko's
explicit negative-zero behavior, and has regression coverage for integral
floats, values above 2^53, and exponent notation. Dependency and source changes
are committed, but no build or tests have been run.

The Mozilla Application Services source also contains a useful known-good
P-384 cryptographic fixture whose leaf SAN is
`remote-settings.content-signature.mozilla.org`. However, that fixture uses
the test Add-ons signing root (fingerprint begins
`3C:01:44:6A...`) and an old certificate chain that expired in 2024. It can
serve as a historical raw-signature/encoding reference only; it cannot validate
Kalsit's production-root trust path or be accepted by the production verifier.
A current production-root positive fixture is still outstanding.

References:
- [ryu-js documentation](https://docs.rs/ryu-js/latest/ryu_js/)
- [Mozilla Application Services content-signature implementation and test vector](https://github.com/mozilla/application-services/blob/main/components/support/rc_crypto/src/contentsignature.rs)
- [Firefox CanonicalJSON implementation](https://github.com/mozilla-firefox/firefox/blob/a9c532d999637e648da4022831fbab9105980cc1/toolkit/modules/CanonicalJSON.sys.mjs)


### Signature metadata and certificate-chain URL admission

Kalsit now has a bounded metadata parser in `src/translation_signature.rs`
that mirrors Firefox's candidate-selection behavior: it reads
`metadata.signatures`, accepts the omitted-mode legacy form as P-384,
skips unsupported or malformed entries, and retains valid candidates in
server order. It caps the array at eight entries and rejects signatures that
do not decode to exactly 96 raw P-384 bytes.

Unlike Firefox's generic `fetch(x5u)`, Kalsit is a native application and
must not turn untrusted metadata into an arbitrary network-fetch primitive.
The parser therefore admits only direct HTTPS URLs on
`content-signature-2.cdn.mozilla.net`, with the legacy `/chains/` or current
`/g/chains/` path shape, no credentials, non-default port, query, or fragment,
and a `.chain` suffix. The eventual HTTP client must still disable redirects,
require a successful response and `text/plain` content type, cap the body at
64 KiB, and pass the resulting PEM to the pinned-root verifier. URL admission
alone does not establish trust.

This work is preparation only: it does not fetch certificates, verify a live
catalogue, or enable model downloads. Unit tests were added for accepted and
rejected URL forms and signature metadata filtering; they have not been run.
