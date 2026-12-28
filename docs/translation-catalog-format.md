# Kalsit translation catalog format

Status: design proposal only. No downloader, signature verifier, model store, or catalog parser is implemented by this document.

## Design goals

- A small catalog owned by Kalsit, independent of the inference engine's internal package layout.
- No browser-vendor Remote Settings protocol and no JSON canonicalization rules.
- Publisher authenticity separated from per-file integrity.
- Bounded downloads and atomic activation.
- Model metadata carries its own license and attribution information.
- The runtime consumes an installed model by a stable model ID and revision, not by guessed filenames.

## Signed catalog bytes

The publisher distributes two files:

- `catalog.json`: UTF-8 JSON bytes.
- `catalog.sig.json`: detached signature envelope containing `key_id` and a base64-encoded Ed25519 signature over the exact bytes of `catalog.json`.

Verification order:

1. Bound the catalog and signature-envelope byte lengths.
2. Parse only the small signature envelope; reject unknown fields.
3. Find `key_id` in public keys pinned in the Kalsit application.
4. Verify the Ed25519 signature over the original, unmodified catalog bytes.
5. Only after successful verification, parse the catalog JSON and validate its schema and limits.

This intentionally signs the exact downloaded bytes. It does not require canonical JSON, key sorting, number normalization, or a Mozilla-style serialization protocol. The catalog must be published as stable bytes; whitespace or line-ending changes require a new signature.

Key rotation must be explicit: ship a new trusted key in a Kalsit release while the old key remains valid for a defined transition period. A catalog must never be allowed to introduce its own trusted public key.

## Proposed catalog structure

```json
{
  "schema": 1,
  "catalog_version": 1,
  "publisher": "Kalsit",
  "models": [
    {
      "id": "opus-mt-en-es",
      "revision": "1",
      "engine": "ctranslate2",
      "engine_compatibility": ">=4,<5",
      "source_language": "en",
      "target_language": "es",
      "license": "Apache-2.0",
      "attribution": "Helsinki-NLP OPUS-MT",
      "source_url": "https://example.invalid/model-source",
      "artifacts": [
        {
          "path": "model.bin",
          "url": "https://example.invalid/model.bin",
          "size": 123456,
          "sha256": "64-lowercase-hex-characters"
        }
      ]
    }
  ]
}
```

The example is illustrative only; its URLs and size are not real model metadata.

## Validation rules

- Reject unknown schema versions and unknown fields.
- Bound total catalog bytes, model count, artifact count, URL length, path length, and declared artifact sizes.
- Require unique model IDs and unique artifact paths within a model revision.
- Validate language tags and reject identical source and target languages.
- Require a non-empty license identifier and attribution text. Link to the exact upstream model card and license text in the real entry.
- Require HTTPS URLs without embedded credentials. Restrict redirects and revalidate every redirect destination; reject loopback, link-local, private-network, and other non-public destinations.
- Reject absolute paths, parent traversal, separators not allowed by the package format, duplicate paths, and symlinks.
- Download each artifact to a bounded temporary file, verify exact byte size and SHA-256, then activate the complete model revision atomically.
- Keep the last working revision until the replacement is fully verified and activated.
- Persist the highest accepted catalog version to make signed rollback attempts detectable. Recovery/reset behavior must be explicit and must not silently accept an older catalog.
- Treat SHA-256 as artifact integrity only. Publisher authenticity comes from the detached signature over the catalog.

## Model package boundary

The catalog describes files as opaque artifacts. It must not require generic filenames such as `model`, `lex`, or `vocab`. The selected engine adapter validates the package layout and compatibility after download. This keeps catalog and storage policy independent of CTranslate2, Marian, or a future alternative.

The initial implementation should prefer individually declared files over archive extraction. If an archive is later needed, extraction must enforce total uncompressed-size and file-count limits and reject symlinks, hard links, path traversal, and special files.

## Deferred until the inference proof of concept

Do not implement catalog networking or signature dependencies until the first model package format is known and the local engine proof of concept succeeds. The proof of concept should first establish exact artifact files, model size, tokenizer requirements, runtime compatibility, and license/redistribution terms.
